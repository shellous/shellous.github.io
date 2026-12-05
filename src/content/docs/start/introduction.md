---
title: Introduction
description: What shellous is, what it is for, and the ideas it is built on.
---

**shellous** is a Rust framework for building Wayland shells: bars, panels, docks, launchers, wallpapers, overlays and popups. It talks to the compositor directly (layer-shell), draws with the GPU (EGL and OpenGL ES 3.0), and describes the UI with small builder functions bound to fine-grained reactive state.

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

## Design goals

**An idle shell never wakes up.** `App::run` blocks while there is nothing to do: no timeout, no polling. A static surface asks for no frames, so the compositor never wakes the process. Services wake on file descriptors (compositor sockets, kernel uevents), and a timer runs only for what the system does not report.

**Views are built once.** A view function runs a single time and produces a retained tree of nodes. After that, a change to a signal updates exactly the props bound to it. There is no virtual DOM, no rebuild and no diffing.

**Each change costs what it touches.** Transforms (`opacity`, `translate_*`) and paint (`background`, `radius`, `border_*`, text `color`) patch that node's quads in place. Layout props (`width`, `padding`, `gap`, text content) re-measure along the path to the root. Damage is tracked per node, and only the changed pixels are presented to the compositor.

**Animation stays out of the reactive graph.** A value says how it moves where it is defined, with `(move || ...).spring()` or `.animate(motion::NORMAL)`. The in-between frames are stepped inside the tree and written straight into the node, with no signal writes and no effects.

**Memory is a feature.** Images are decoded at the size they are shown, and the CPU copy is freed once it is uploaded to the GPU. A closed popup's surface, view and buffers are destroyed. Worker threads start when work arrives and exit after a few idle seconds.

**Compositor-neutral.** Layer surfaces work on every wlroots-style compositor. The shell never watches global input or picks keys: it offers named [actions](/ipc/actions/), and the user binds keys to them in their compositor's config. Hyprland integrations (a compositor service and global shortcuts) are an optional feature.

## What you get

| Area | What shellous provides |
| --- | --- |
| Surfaces | Layer surfaces per output, on-demand popups, plain toplevel windows |
| UI | `row`, `column`, `zstack`, `rect`, `fillet`, `text`, `image`, `show`, `either`, `keyed`, `each` |
| Layout | A small flexbox-like engine: fixed, fill, fraction and fit sizes, padding, gap, align, justify |
| Reactivity | `signal`, `memo`, `effect`, owners and cleanups, batching, glitch-free updates |
| Animation | Springs and tweens on any number, color, radius or pixel length; enter/exit transitions |
| Input | Click, hover, keyboard (xkb), wheel and kinetic touchpad scrolling, visibility |
| Work | `spawn_blocking` and `resource` on a small worker pool, cancelled with their scope |
| Services | Compositor (Hyprland built in) and battery (sysfs + uevents) as signals |
| IPC | A Unix socket per shell and the `shellous msg` / `shellous list` command |

## How it is organised

`shellous` is a facade crate that re-exports everything you normally need. It sits on smaller crates you can also use alone: `shellous-reactive`, `shellous-ui`, `shellous-wayland`, `shellous-gfx`, `shellous-text`, `shellous-image`, `shellous-service`, `shellous-compositor`, `shellous-battery` and `shellous-ipc`. See [Architecture](/architecture/overview/) for how they fit together.

:::note[Project status]
shellous is at version {{version}}, on [crates.io](https://crates.io/crates/shellous) (see [Installation](/start/installation/)). Expect breaking changes between 0.x releases. Popups attached to a parent surface (`xdg_popup`) are not supported yet; use [`surface_when`](/concepts/app/#surface_when) with a layer surface instead.
:::

## Next steps

- [Install](/start/installation/) the toolchain and system libraries.
- Build [your first bar](/start/quick-start/).
- Read [Core concepts](/concepts/app/) to understand `App` and surfaces.
