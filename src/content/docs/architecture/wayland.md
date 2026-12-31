---
title: Wayland integration
description: The protocols shellous binds, how the connection joins the calloop loop, scaling and input.
---

`shellous-wayland` is the Wayland client layer: layer surfaces and windows, outputs, seats and input, driven from a calloop loop. It is built on `wayland-client` and links the system `libwayland-client`, so EGL can share the connection.

## Protocols

| Protocol | Version | Required | Used for |
| --- | --- | --- | --- |
| `wl_compositor` | 1–7 | yes | Surfaces |
| `zwlr_layer_shell_v1` | 1–5 | for layer surfaces | Bars, panels, overlays. Without it, those cannot be created. |
| `xdg_wm_base` | 1–7 | for windows | Toplevel windows |
| `wp_viewporter` | 1 | no | Fractional scaling |
| `wp_fractional_scale_manager_v1` | 1 | no | Fractional scale factors; otherwise integer scale |
| `xdg_activation_v1` | 1 | no | Focus requests |
| `wp_cursor_shape_manager_v1` | 1 | no | Cursor shapes (`.cursor(..)` on a node), drawn by the compositor, so no cursor theme is loaded; without it, the cursor is left as it is |
| `zwp_linux_dmabuf_v1` | 4–5 | no | Only to learn the compositor's GPU (`main_device`), with one roundtrip |
| `wl_seat` (v7), `wl_pointer`, `wl_keyboard` | | hot-plugged | Input |
| `wl_output` | up to 4 | hot-plugged | Monitors; v4 adds `name` and `description` |
| `hyprland_global_shortcuts_manager_v1` | 1 | `hyprland` feature | Actions as Hyprland global shortcuts |

Optional protocols that are missing are logged once, with what is lost. Touch input is bound but not yet surfaced to views.

The [clipboard service](/services/clipboard/) opens a Wayland connection of its own and binds `ext_data_control_manager_v1` (v1), or `zwlr_data_control_manager_v1` (v1–2) when the compositor lacks it, with a `wl_seat`. It is independent of this layer.

## Event loop

`WaylandSource` is a calloop event source. It fires when the socket is readable, when events are already queued in libwayland (for example after EGL read the socket during `eglSwapBuffers`), or when translated events are waiting. Before the loop blocks, the source flushes outgoing requests. `App` inserts it for you. With `shellous-wayland` alone, the pattern is:

```rust
handle.insert_source(app.wayland.event_source(), |(), _, app: &mut App| {
    app.wayland.read_and_dispatch()?;
    while let Some(event) = app.wayland.next_event() { app.handle(event); }
    Ok(())
})?;
```

Protocol events are translated into one `WaylandEvent` enum: seats, outputs, surface configure, scale, close and frame events, pointer enter, leave, motion, button and scroll (one pointer frame, 15 units per wheel notch), keyboard keymap, enter, leave, key, modifiers and repeat info, and global shortcuts. `App::on_event` receives every one.

## Scale

Scale is tracked in 120ths, as `wp_fractional_scale_v1` reports it. Each surface's buffer is `size × scale`, rounded, and a viewport maps it back to the logical size. Without fractional scaling, the integer `preferred_buffer_scale` of `wl_surface` v6 is the fallback. All UI lengths are logical pixels; boxes are snapped to buffer pixels and text is rasterized at the buffer scale.

## Keyboard

Keymaps are compiled with libxkbcommon from the file descriptor the compositor sends. libxkbcommon is loaded at runtime with `dlopen`, and is optional. Without it, keys arrive with their evdev code only. The seat is bound below version 10, so the compositor sends no repeat events: shellous repeats held keys itself, at the rate and delay the compositor asks for (25 per second after 600 ms until it says otherwise).

## Raw window handles

`Wayland` implements `HasDisplayHandle`, and surfaces implement `HasWindowHandle`, so other renderers (Vulkan, for instance) can use the connection.
