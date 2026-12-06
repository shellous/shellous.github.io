---
title: Surfaces
description: Layer surfaces for bars, panels, wallpapers and overlays; toplevel windows; how they are configured and validated.
---

A surface is a rectangle the compositor shows. shellous creates two kinds:

- **Layer surfaces** (`zwlr_layer_shell_v1`) sit on one of four z-layers, anchored to screen edges. They are used for bars, panels, docks, wallpapers, notifications, launchers and lock screens.
- **Toplevel windows** (`xdg_toplevel`) are ordinary application windows, managed and decorated by the compositor.

Both are described by a config. `per_output`, `surface_when` and `Shell::create_surface` accept a config or its builder.

## Layer surfaces

```rust
use shellous::{KeyboardInteractivity, Layer, LayerAnchor, LayerConfig, Margin, Size};

let bar = LayerConfig::builder("my-bar")      // namespace: compositors match rules on it
    .layer(Layer::Top)
    .anchor(LayerAnchor::HORIZONTAL | LayerAnchor::TOP)
    .size(Size::new(0, 32))                   // 0 = stretch between the anchored edges
    .margin(Margin::new(8, 8, 0, 8))          // top, right, bottom, left
    .exclusive_zone(32)                       // reserve 32 px: windows tile below
    .keyboard_interactivity(KeyboardInteractivity::None);
```

| Builder method | Default | Meaning |
| --- | --- | --- |
| `layer(Layer)` | `Layer::Top` | `Background`, `Bottom`, `Top` or `Overlay`, from back to front |
| `anchor(LayerAnchor)` | `LayerAnchor::NONE` | Edges to attach to: `TOP`, `BOTTOM`, `LEFT`, `RIGHT`, combined with `\|`. `HORIZONTAL` is `LEFT \| RIGHT` and `VERTICAL` is `TOP \| BOTTOM`. No anchor centres the surface. |
| `size(Size)` | `Size::ZERO` | Logical pixels. A zero side stretches between the anchored edges. |
| `margin(Margin)` | `0` | `Margin::new(top, right, bottom, left)` or `Margin::uniform(v)`. Positive values move the surface inward from the anchor edge. |
| `exclusive_zone(i32)` | `0` | Pixels reserved at the anchored edge. `0` overlaps other surfaces but respects their zones; `-1` ignores everyone's zones (a wallpaper behind the whole screen, bars included). |
| `keyboard_interactivity(..)` | `None` | See below. |
| `output(Option<OutputId>)` | `None` | Which monitor. `per_output` sets it for you; `None` lets the compositor choose, normally the focused output. |

`build()` validates the config and returns `Result<LayerConfig, WaylandError>`. **A zero width requires anchoring to both left and right, and a zero height requires anchoring to both top and bottom.** You rarely call `build()` yourself: `per_output` and `surface_when` accept the builder and build it when the surface is created.

### Keyboard interactivity

| Value | Use |
| --- | --- |
| `KeyboardInteractivity::None` | Never receives keyboard focus (bars, overlays). |
| `KeyboardInteractivity::Exclusive` | Grabs the keyboard while mapped (lock screens, launchers, pickers). |
| `KeyboardInteractivity::OnDemand` | Focus on click, like a normal window. Needs layer-shell v4 or later; with an older compositor, creating the surface fails with `ProtocolTooOld`. |

Keys reach the view's [`on_key`](/ui/input/#keyboard) handlers while the surface has focus.

### Common recipes

```rust
// Top bar on every monitor.
LayerConfig::builder("bar")
    .layer(Layer::Top)
    .anchor(LayerAnchor::HORIZONTAL | LayerAnchor::TOP)
    .size(Size::new(0, 32))
    .exclusive_zone(32);

// Wallpaper: fills the screen, behind everything, takes no input focus.
LayerConfig::builder("wallpaper")
    .layer(Layer::Background)
    .anchor(LayerAnchor::HORIZONTAL | LayerAnchor::VERTICAL)
    .exclusive_zone(-1)
    .keyboard_interactivity(KeyboardInteractivity::None);

// Centred launcher that takes the keyboard while open.
LayerConfig::builder("launcher")
    .layer(Layer::Overlay)
    .size(Size::new(640, 400))
    .keyboard_interactivity(KeyboardInteractivity::Exclusive);

// Left dock, 56 px wide, full height.
LayerConfig::builder("dock")
    .anchor(LayerAnchor::VERTICAL | LayerAnchor::LEFT)
    .size(Size::new(56, 0))
    .exclusive_zone(56);
```

## Toplevel windows

```rust
use shellous::ToplevelConfig;

let settings = ToplevelConfig::builder()
    .title("Shell settings")
    .app_id("my-shell-settings")
    .min_size(480, 320)
    .max_size(1200, 900);
```

Negative sizes are rejected by `build()`. Windows need the compositor's `xdg_wm_base`; without it, creating one fails.

## Scale, size and regions

- **Fractional scaling.** When the compositor offers `wp_viewporter`, every surface gets a viewport whose destination is its logical size, and with `wp_fractional_scale_v1` also a fractional scale (in 120ths). Buffers are allocated at `size × scale`, rounded, so one buffer pixel maps to one output pixel at scales such as 125 % or 150 %. Without these protocols, the integer `preferred_buffer_scale` is used.
- **Input region.** With a mounted view, input is taken only where the view paints or handles the pointer. The `bar` example uses this: its surface is taller than its exclusive zone, so rounded "fillets" can hang below the bar, yet clicks there still reach the windows.
- **Opaque region.** It follows the root background. An opaque wallpaper lets the compositor skip whatever is behind it.
- **Closing.** If the compositor closes a layer surface (its output went away, for example), `per_output` destroys its copy and `surface_when` sets its `open` signal to `false`.

:::note
Popups attached to a parent (`xdg_popup`) are not supported yet. Menus and dropdowns can be built as layer surfaces with [`surface_when`](/concepts/app/#surface_when).
:::
