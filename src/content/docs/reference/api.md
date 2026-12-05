---
title: API reference
description: Rustdoc for every shellous crate, generated from the source on each deploy.
---

The complete API is documented with Rustdoc, generated from the shellous source every time this site is deployed. Start with the facade crate: it re-exports everything a shell normally needs.

<a class="api-cta" href="/api/shellous/index.html">Open the <code>shellous</code> Rustdoc →</a>

## Crates

| Crate | Rustdoc | Contents |
| --- | --- | --- |
| `shellous` | [shellous](/api/shellous/index.html) | `App`, `Shell`, `Frame`, tasks, actions, logging; re-exports |
| `shellous-reactive` | [shellous_reactive](/api/shellous_reactive/index.html) | `Signal`, `Memo`, `effect`, `Owner`, `Observer`, `Prop` |
| `shellous-ui` | [shellous_ui](/api/shellous_ui/index.html) | Views, `Element`, layout and style types, animation |
| `shellous-wayland` | [shellous_wayland](/api/shellous_wayland/index.html) | `Wayland`, surface configs, `WaylandEvent`, outputs, input |
| `shellous-gfx` | [shellous_gfx](/api/shellous_gfx/index.html) | `Gpu`, `GpuSurface`, `Quad` |
| `shellous-text` | [shellous_text](/api/shellous_text/index.html) | `Font`, `TextLayout`, the glyph atlas |
| `shellous-image` | [shellous_image](/api/shellous_image/index.html) | `Image`, `Fit`, decoding |
| `shellous-types` | [shellous_types](/api/shellous_types/index.html) | `Rgba`, `Size`, `Rect`, `KeyEvent`, `Modifiers` |
| `shellous-service` | [shellous_service](/api/shellous_service/index.html) | The `Service` trait |
| `shellous-compositor` | [shellous_compositor](/api/shellous_compositor/index.html) | `Compositor`, `CompositorService`, `Backend`, `Store`, Hyprland |
| `shellous-battery` | [shellous_battery](/api/shellous_battery/index.html) | `Battery`, `BatteryService` |
| `shellous-ipc` | [shellous_ipc](/api/shellous_ipc/index.html) | `Request`, `Reply`, `Server`, `client` |

## What the facade exports

`use shellous::...` covers the common items directly:

- **App:** `App`, `Shell`, `Frame`, `Error`, `BoxError`, `Task`, `spawn_blocking`, `resource`
- **Reactivity:** `signal`, `memo`, `effect`, `batch`, `untrack`, `create_root`, `on_cleanup`, `Signal`, `ReadSignal`, `Memo`, `Effect`, `Binding`, `Observer`, `Owner`
- **Views:** `row`, `column`, `zstack`, `rect`, `fillet`, `spacer`, `text`, `image`, `show`, `either`, `keyed`, `each`, `Element`, `Dynamic`, `View`, `Ui`
- **Style:** `Rgba`, `Length`, `pct`, `fill`, `fit`, `Insets`, `Corners`, `Corner`, `Align`, `AlignSelf`, `Justify`, `Font`, `FontError`, `set_default_font`, `Image`, `Fit`, `ImageError`
- **Animation:** `Animate`, `Animated`, `animated`, `Transition`, `Spring`, `Easing`, `motion`, `Look`, `look`
- **Input:** `KeyEvent`, `KeyState`, `Keysym`, `Modifiers`, `ScrollEvent`, `ScrollSource`, `Visible`
- **Surfaces:** `LayerConfig`, `LayerConfigBuilder`, `Layer`, `LayerAnchor`, `Margin`, `KeyboardInteractivity`, `ToplevelConfig`, `ToplevelConfigBuilder`, `SurfaceConfig`, `IntoSurfaceConfig`, `SurfaceId`, `OutputId`, `OutputInfo`, `SeatId`, `Size`, `Rect`, `WaylandEvent`, `Damage`
- **Services:** `Service`, `Compositor`, `CompositorService`, `Monitor`, `Window`, `Workspace`, `WorkspaceId`, `Battery`, `BatteryService`, `BatteryStatus`

Everything else is reachable through the crate modules: `shellous::reactive`, `shellous::ui`, `shellous::wayland`, `shellous::gfx`, `shellous::compositor`, `shellous::battery`, `shellous::service`, `shellous::ipc`, `shellous::task`, `shellous::calloop`.

:::note[Local builds]
The Rustdoc pages are produced by `pnpm build` (or `pnpm build:api`) and are not served by `pnpm dev`. See the repository README.
:::
