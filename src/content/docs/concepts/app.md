---
title: App and the event loop
description: App owns the loop, the compositor connection, the GPU and your state. Surfaces, sources, services and run.
---

`App` is where every shell starts. It owns the [calloop](https://docs.rs/calloop) event loop, the Wayland connection, the GPU (one EGL context shared by every surface) and, optionally, your own state `D`.

```rust
pub struct App<D: 'static = ()>
```

Each loop iteration goes in two steps. First, sources update state: Wayland events, timers, service sockets, worker results. Signal writes in a source are batched, so each effect runs once. Then dirty surfaces are drawn. A surface is dirty after a configure or scale change, after `Shell::request_redraw`, when a signal its last draw read has changed, or while something on it animates. When nothing is dirty and no source is ready, the process sleeps.

## Creating an app

```rust
impl App {
    pub fn new() -> Result<Self, Error>;
}
impl<D: 'static> App<D> {
    pub fn with_data(data: D) -> Result<Self, Error>;
}
```

`App::new()` is for shells that keep their state in signals, which is the normal case. `App::with_data(data)` also owns a `D`. `on_event`, `on_draw` and `insert_source` callbacks receive it as `&mut D`, and `run` returns it. Use it for state that should not be reactive, such as GL handles or large, fast-changing buffers. Changes to `D` are not tracked, so call `Shell::request_redraw` yourself.

:::caution
Create the `App` before starting other threads. On hybrid-GPU systems it selects the EGL vendor through an environment variable.
:::

## Surfaces

### `per_output`

```rust
pub fn per_output<V: View>(
    self,
    config: impl Fn(&OutputInfo) -> LayerConfigBuilder + 'static,
    view: impl Fn(ReadSignal<OutputInfo>) -> V + 'static,
) -> Self
```

Gives every output (monitor) its own layer surface showing `view`. When an output appears, a surface is created from `config` (its output is set for you) and `view` is mounted. The view gets the output's info as a signal, which follows mode and scale changes. When the output goes away, or the compositor closes the surface, both are destroyed.

Call it once per kind of surface. A bar and a wallpaper on every output are two calls:

```rust
App::new()?
    .per_output(|_| wallpaper_config(), move |output| wallpaper(output, current))
    .per_output(|_| bar_config(), move |output| bar(output, clock))
    .run()?;
```

`OutputInfo` has the fields `name` (such as `Some("DP-1")`), `description`, `position`, `physical_size`, `mode` (`OutputMode { width, height, refresh }`) and the integer `scale`. The [compositor service](/services/compositor/) names outputs the same way, so `name` is how a bar finds the workspaces on its own monitor:

```rust
let output = output.with_untracked(|o| o.name.clone().unwrap_or_default());
```

### `surface_when`

```rust
pub fn surface_when<C: IntoSurfaceConfig, V: View>(
    self,
    open: Signal<bool>,
    config: impl Fn() -> C + 'static,
    view: impl Fn() -> V + 'static,
) -> Self
```

A surface that exists while `open` is true: launchers, popups, switchers, menus. When `open` turns true, a surface is created from `config` and `view` is built on it. When it turns false, the view is disposed (its signals, effects and background tasks with it) and the surface and its GPU buffer are destroyed, so **a closed popup costs no memory**. Anything that should outlive a close, like a selection, belongs in signals created outside `view`.

Anything can open or close it by writing `open`: a click or key handler (the view can close its own surface), a timer, a service, an [action](/ipc/actions/). The change takes effect after the current handler returns. If the compositor closes the surface, `open` is set to false.

`config` runs on every open, so it can pick the output at that point. A layer surface without an output goes where the compositor puts new surfaces, normally the focused output. Use `KeyboardInteractivity::Exclusive` for a popup that takes the keyboard while open; focus returns to the previous window when it closes.

```rust
use shellous::{App, KeyboardInteractivity, Keysym, Layer, LayerConfig, Rgba, Size, rect, signal};

let open = signal(false);
App::new()?
    .surface_when(
        open,
        || {
            // No anchor: centred. A layer surface needs a size unless anchored on both sides.
            LayerConfig::builder("popup")
                .layer(Layer::Overlay)
                .size(Size::new(400, 300))
                .keyboard_interactivity(KeyboardInteractivity::Exclusive)
        },
        move || {
            rect().size(400, 300).background(Rgba::hex(0x1e1e2eff)).on_key(move |key| {
                let close = key.is_down() && key.keysym == Keysym::Escape;
                if close {
                    open.set(false);
                }
                close
            })
        },
    )
    .action("popup", "Open or close the popup", move |_| open.update(|o| *o = !*o))
    .run()?;
```

### By hand

For full control, create and mount surfaces yourself through `Shell`, from `App::shell()` or inside any callback:

```rust
let mut app = App::new()?;
let id = app.shell().create_surface(
    LayerConfig::builder("panel").layer(Layer::Top).anchor(LayerAnchor::VERTICAL | LayerAnchor::LEFT).size(Size::new(48, 0)).build()?,
)?;
app.shell().mount(id, || column().background(Rgba::hex(0x1e1e2eff)))?;
app.run()?;
```

| `Shell` method | What it does |
| --- | --- |
| `create_surface(config)` | Creates a layer surface or window. It is drawn once the compositor configures it. |
| `mount(id, view)` | Shows `view` on surface `id`, replacing any view mounted before. |
| `unmount(id)` | Removes the mounted view. |
| `destroy_surface(id)` | Destroys a surface and its GPU buffer. |
| `request_redraw(id)` | Draws `id` again on the next iteration. Not needed for signal changes. |
| `surfaces()` | Surfaces created through this shell that still exist. |
| `wayland()` / `wayland_mut()` | The compositor connection: regions, outputs, surface state. |
| `gpu()` | The GPU, for custom GL work outside `Frame`. |
| `stop()` | Stops `App::run` after the current iteration. |

When a view is mounted, the surface's **input region follows what the view paints** or handles the pointer in. Clicks on transparent parts reach the surface below, so a surface can be taller than its exclusive zone (for decorations hanging below a bar) without blocking clicks there. The **opaque region follows the view's root background**, so the compositor can skip what is behind an opaque surface.

## Event sources

```rust
pub fn insert_source<S, F>(&self, source: S, callback: F) -> Result<RegistrationToken, Error>
where
    S: EventSource + 'static,
    F: FnMut(S::Event, &mut S::Metadata, &mut Shell, &mut D) -> S::Ret + 'static;
```

Adds any calloop source to the loop: a timer, a channel, a file descriptor, a socket. Signal writes inside `callback` are batched. A timer that fires on each minute boundary:

```rust
use shellous::calloop::timer::{TimeoutAction, Timer};

app.insert_source(Timer::from_duration(until_next_minute), move |_, _, _, _| {
    let (now, until_next) = clock_now();
    clock.set(now);
    TimeoutAction::ToDuration(until_next)
})?;
```

For CPU-heavy or blocking work (decoding, big files), use [tasks](/reactivity/tasks/) instead. They run on worker threads and deliver results back to the loop.

## Services

```rust
pub fn service<S: Service>(&mut self, service: S) -> Result<S::Handle, Error>
```

Starts a [service](/services/overview/) and returns its handle: signals that stay live while the app runs, plus the service's requests. The service reads its current state immediately, so views built afterwards show real values on the first frame. Each service type starts once: later calls return the same handle and ignore the new value's settings.

```rust
let mut app = App::new()?;
let wm = app.service(CompositorService)?;
let battery = app.service(BatteryService::default())?;
let title = move || wm.active_window().with(|w| w.as_ref().map(|w| w.title.clone()).unwrap_or_default());
let _label = text(title);
let _level = text(move || format!("{}%", battery.percent().get()));
```

## Actions

`App::action(name, description, f)` offers a named action that users can bind keys to, and `App::app_id(id)` names the shell. See [Actions](/ipc/actions/).

## Low-level hooks

```rust
pub fn on_event(self, f: impl FnMut(&mut Shell, &mut D, WaylandEvent) -> Result<(), BoxError> + 'static) -> Self;
pub fn on_draw(self, f: impl FnMut(&mut Frame<'_>, &mut D) -> Result<(), BoxError> + 'static) -> Self;
```

- **`on_event`** is called for every `WaylandEvent` (outputs, seats, pointer, keyboard, surface configure and frame events), after the shell has handled its own part. Errors are logged.
- **`on_draw`** draws one surface with raw GLES 3.0, on top of the mounted view. `Frame` gives `id()`, `size()` (logical), `buffer_size()`, `scale()`, `clear(color)`, `gl()` (the raw `Gles2` functions) and `animate()`, which asks for another frame. Signals read while drawing are tracked: when one changes, the surface is drawn again. While `on_draw` is set, the view is redrawn in full every frame and nothing is marked opaque.

## Running

```rust
pub fn run(self) -> Result<D, Error>;
```

Runs until `Shell::stop`. It blocks while there is nothing to do: no timeout, no polling. It returns your `D` when it stops.

`Error` has the variants `Wayland`, `Gfx`, `Loop`, `Service { name, source }` and `SurfaceNotFound`.
