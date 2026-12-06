---
title: Rendering
description: EGL and OpenGL ES 3.0, one instanced draw call of SDF quads, damage-aware presenting, and GPU vendor selection.
---

`shellous-gfx` draws on Wayland surfaces with **EGL and OpenGL ES 3.0**. One `Gpu` (an EGL display and context) serves every surface; each surface gets a `wl_egl_window`. The context is single-threaded (`Gpu` is `!Send`): all GL work happens on the event loop thread.

## Quads

Everything a view shows is an **instanced quad**: an 88-byte `#[repr(C)]` record with a rectangle, colors, border, clip rectangle and a kind. There are four kinds, all drawn by the same shader:

| Kind | Drawn as |
| --- | --- |
| `RECT` | A rounded rectangle with an optional border. The fragment shader computes the signed distance to the rounded box (one radius per corner) and anti-aliases the edge at the buffer's resolution, including fractional scales, without tessellation. |
| `GLYPH` | A coverage lookup in the glyph atlas. |
| `FILLET` | A square minus a quarter circle: a concave corner. |
| `IMAGE` | A texture clipped to a rounded box. |

The geometry is a 4-vertex triangle strip drawn with `glDrawArraysInstanced`. The display list is drawn in order with one draw call, split only where the bound image texture changes. Per-quad clip rectangles are tested in the fragment shader, so clipping needs no stencil and no extra passes. Colors are premultiplied and blended with `ONE, ONE_MINUS_SRC_ALPHA`.

The glyph atlas is a single `R8` texture updated with dirty sub-rectangle uploads. Images are `RGBA8` textures uploaded on first draw, after which their CPU copy is freed.

## Damage

- **Per node.** Each node keeps a hash and bounding box of what it drew in the last frame. Nodes whose output changed, and removed nodes, report their old and new bounds as damage. Above 8 rectangles in one frame, they are merged into one.
- **Buffer age.** With `EGL_EXT_buffer_age`, shellous knows which earlier frame the back buffer still holds. Each surface keeps the damage of its last 4 presented frames, and repaints what changed since that frame: this frame's damage plus that of the frames the buffer missed, as one bounding rectangle. The repaint is limited with a scissor (`Gpu::set_scissor`), so fragments outside it are not shaded. Because the region is a single rectangle, two small changes far apart also repaint the area between them.
- **Full redraws.** The whole buffer is drawn when its age is unknown (0, or no extension), when it is older than the kept history, after a resize or scale change (the tree reports full damage), and on every frame while an `on_draw` callback is set, since it may paint anywhere.
- **Sub-pixel animation frames.** When an animation moved nothing by a whole pixel, the frame is presented to keep frame callbacks coming, but nothing is drawn if the back buffer is already current.
- **Present with damage.** `eglSwapBuffersWithDamageKHR` (or `EXT`) passes the damaged rectangles to the compositor, which can limit recomposition to them. Without the extension, or when there is no damage list, the whole surface is reported as damaged.
- **Opaque and input regions** are sent only when they change.

## Frame pacing

Vsync through `eglSwapInterval` is disabled; frames are paced by `wl_surface.frame` callbacks instead. A surface asks for a frame callback only while something on it animates, or when an `on_draw` callback calls `Frame::animate()`. A shell with no running animations requests no frame callbacks, so frame pacing does not wake it.

## Custom drawing

`App::on_draw` hands you a `Frame` with the surface's GL context current. `frame.gl()` gives the raw GLES 3.0 functions, drawn on top of the mounted view. Signals read while drawing are tracked, so a change redraws that surface. See [App](/concepts/app/#low-level-hooks).

## GPU selection on hybrid systems

glvnd loads every installed EGL vendor. On a hybrid laptop, that maps the whole NVIDIA driver (about 100 MB RSS) into a shell that only renders on the integrated GPU, and can wake the discrete GPU.

To avoid this, shellous asks the compositor which device it renders on (the `main_device` of `zwp_linux_dmabuf_v1`), reads that device's kernel driver from `/sys/dev/char/<major>:<minor>/device/driver`, and points glvnd at only the matching vendor library (`libEGL_nvidia` for `nvidia`, `libEGL_mesa` otherwise) through `__EGL_VENDOR_LIBRARY_FILENAMES`. The vendor JSON is looked up in `/run/opengl-driver/share/glvnd/egl_vendor.d` (NixOS) first, then `/etc`, `/usr/share`, `/usr/local/share` and `$XDG_DATA_DIRS`.

This happens in `App::new`, which is why the `App` should be created before other threads start. If you set `__EGL_VENDOR_LIBRARY_FILENAMES` or `__EGL_VENDOR_LIBRARY_DIRS` yourself, shellous leaves the choice to you.

Release builds request `EGL_KHR_create_context_no_error` when available, which skips GL error checking in the driver.
