---
title: Introduction
description: What shellous is, what it provides, and how it is designed.
---

**shellous** is a framework for building Wayland shells in Rust: bars, panels, docks, launchers, wallpapers, overlays and popups. It talks to the compositor directly (layer-shell), draws with the GPU (EGL and OpenGL ES 3.0), and describes the UI with builder functions bound to fine-grained reactive state.

```rust
use shellous::{Align, App, Layer, LayerAnchor, LayerConfig, Rgba, Size, row, text};

fn main() -> Result<(), shellous::Error> {
    App::new()?
        .per_output(
            |_| {
                LayerConfig::builder("bar")
                    .layer(Layer::Top)
                    .anchor(LayerAnchor::HORIZONTAL | LayerAnchor::TOP)
                    .size(Size::new(0, 32))
                    .exclusive_zone(32)
            },
            |_output| row().padding((8, 4)).align(Align::Center).background(Rgba::hex(0x1e1e2eff)).child(text("hello")),
        )
        .run()?;
    Ok(())
}
```

## Design

**Event-driven loop.** `App::run` blocks in the event loop with no timeout and no polling. A surface that is not animating requests no frame callbacks, so the compositor has no reason to wake the process. Services add file descriptors (compositor sockets, kernel uevents) to the same loop, and use a timer only for state the system does not report through events.

**Retained views.** A view function runs once and produces a retained tree of nodes. After that, a change to a signal updates the props bound to it. There is no virtual DOM, no rebuild and no diffing.

**Work proportional to the change.** Transforms (`opacity`, `translate_*`) and paint (`background`, `radius`, `border_*`, text `color`) patch that node's quads in place. Layout props (`width`, `padding`, `gap`, text content) re-measure along the path to the root. Damage is tracked per node; the renderer repaints the changed region and reports it to the compositor (see [Rendering](/architecture/rendering/) for when it falls back to a full repaint).

**Animation outside the reactive graph.** A value declares how it moves where it is defined, with `(move || ...).spring()` or `.animate(motion::NORMAL)`. Intermediate frames are stepped inside the tree and written directly into the node, with no signal writes and no effects.

**Resource release.** Images are decoded at the size they are shown, and the CPU copy is freed once it is uploaded to the GPU. A closed popup's surface, view and buffers are destroyed. Worker threads start when work arrives and exit after 5 idle seconds.

**Compositor support.** Shell surfaces use the `wlr-layer-shell` protocol, which Hyprland, Sway, river, niri, Wayfire, labwc and most wlroots-based compositors implement. The shell does not watch global input or choose keys: it offers named [actions](/ipc/actions/), and the user binds keys to them in the compositor's config. Hyprland integration (a compositor service backend and global shortcuts) is an optional feature.

## Features

| Area | Provided |
| --- | --- |
| Surfaces | Layer surfaces per output, surfaces that exist while a signal is true, toplevel windows |
| UI | `row`, `column`, `zstack`, `rect`, `fillet`, `text`, `image`, `image_file`, `thumbnail_file`, `show`, `either`, `keyed`, `each` |
| Layout | A flexbox-like engine: fixed, fill, fraction and fit sizes, padding, gap, align, justify |
| Reactivity | `signal`, `memo`, `effect`, owners and cleanups, batching, glitch-free updates |
| Animation | Springs and tweens on numbers, colors, radii and pixel lengths; enter and exit transitions |
| Input | Clicks with any button and double clicks, press, drag and release, hover, per-node cursors, keyboard (xkb), wheel and kinetic touchpad scrolling, visibility callbacks |
| Background work | `spawn_blocking`, `spawn_io` and `resource` on CPU and I/O worker pools, with priorities, cancelled with their scope; `timeout` and `interval` timers, cancelled the same way |
| Services | Compositor (Hyprland backend built in), battery (sysfs + uevents) and clipboard history (data-control) as signals |
| IPC | A Unix socket per shell and the `shellous msg` / `shellous list` commands |

## Crates

`shellous` is a facade crate that re-exports the public API of the workspace crates. Each of them can also be used on its own: `shellous-reactive`, `shellous-ui`, `shellous-wayland`, `shellous-gfx`, `shellous-text`, `shellous-image`, `shellous-service`, `shellous-compositor`, `shellous-battery`, `shellous-clipboard` and `shellous-ipc`. See [Architecture](/architecture/overview/) for how they fit together.

:::note[Project status]
shellous is at version {{version}}, on [crates.io](https://crates.io/crates/shellous) (see [Installation](/start/installation/)). Expect breaking changes between 0.x releases. Popups attached to a parent surface (`xdg_popup`) are not supported yet; use [`surface_when`](/concepts/app/#surface_when) with a layer surface instead.
:::

## Next steps

- [Install](/start/installation/) the toolchain and system libraries.
- Build [a first bar](/start/quick-start/).
- Read [Core concepts](/concepts/app/) for `App` and surfaces.
