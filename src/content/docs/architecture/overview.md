---
title: Architecture overview
description: The crates that make up shellous, what each one owns, and how a change travels from a signal to the screen.
---

shellous is a Cargo workspace of small crates. The `shellous` facade re-exports what a shell needs, and each layer below it can be used on its own.

```text
                          shellous   (facade: App, Shell, tasks, actions)
                              │
   ┌──────────┬───────────┬───┴──────┬─────────────┬────────────┬────────┐
   ui      wayland       gfx     compositor      battery       ipc    service
   │          │           │          │              │
   ├ reactive └ types     ├ image    ├ reactive     ├ reactive
   ├ gfx                  └ types    └ service      └ service
   ├ text ── types
   └ image ─ types
```

| Crate | Owns |
| --- | --- |
| `shellous` | `App`, `Shell`, `Frame`: the event loop, surfaces, drawing, the worker pool (`task`), actions and logging. Re-exports the rest. |
| `shellous-reactive` | Signals, memos, effects, owners, observers: the single-threaded reactive graph. Depends only on `slotmap`. |
| `shellous-ui` | Views, the retained node tree, layout, animation, hit testing and damage. |
| `shellous-wayland` | The Wayland client: registry, layer and xdg surfaces, outputs, seats, pointer and keyboard, fractional scale, calloop integration. |
| `shellous-gfx` | EGL + OpenGL ES 3.0: one context for all surfaces, the instanced quad renderer, damage-aware presenting. |
| `shellous-text` | Font loading, shaping and the glyph atlas, on `swash`. |
| `shellous-image` | Image handles, decoding and downscaling, VRAM-only storage. |
| `shellous-types` | Shared value types: `Rgba`, `Size`, `Rect`, `Corner`, `KeyEvent`, `Modifiers`. |
| `shellous-service` | The `Service` trait. |
| `shellous-compositor` | The compositor service and its Hyprland backend. |
| `shellous-battery` | The battery service. |
| `shellous-ipc` | The action socket, its protocol, and the `shellous` command. |

## Three layers of UI

`shellous-ui` separates three things:

1. **Views** describe the UI with builders. They run once and are consumed.
2. **Nodes** are the retained tree the views build. Props are stored as plain values and updated in place.
3. **Primitives** are the quads a frame draws. They are kept between frames and patched per node.

## From a signal write to pixels

Take the bar's clock, `text(clock)`, when the minute timer fires:

1. **Source.** The calloop timer wakes the loop. Its callback runs inside a `batch` and calls `clock.set(..)`.
2. **Reactive flush.** When the batch ends, the signal's subscribers run. `text(clock)` has a fixed subscription, so it is one call, which writes the new string into the text node.
3. **Invalidation.** Text content is a layout prop. The node is re-measured, then its ancestors up to the root, and the display list is rebuilt. A paint-only change (say, a color) would patch only that node's quads.
4. **Damage.** The tree compares old and new primitives per node, and collects the changed rectangles.
5. **Draw.** After the iteration's sources, the loop draws each dirty surface that is not waiting for a frame callback. With `EGL_EXT_buffer_age`, only the area that changed since the back buffer was last shown is repainted, under a scissor ([Rendering](/architecture/rendering/#damage)). All quads are drawn in one instanced draw call.
6. **Present.** `eglSwapBuffersWithDamage` tells the compositor exactly which pixels changed, so it recomposites only those.
7. **Sleep.** Nothing animates, so no frame callback is requested. The loop blocks until the next event.

## Threads

There is one main thread. It runs the loop, the reactive graph, layout and all GL work; the GPU context is `!Send` by design. The only other threads are the [worker pool](/reactivity/tasks/#the-worker-pool), which exists only while there is work. Services use file descriptors and timers in the main loop rather than threads.

## What stays idle

| Wakeup | Why |
| --- | --- |
| Compositor events | Configure, input, output changes, frame callbacks while animating |
| Service sockets | Hyprland's event stream, kernel uevents |
| Timers you add | A clock on the minute, a battery recheck once a minute |
| Worker results | A decoded image arriving |

Nothing else: no polling, no idle frames, no timeouts in `App::run`.

Read on: [Rendering](/architecture/rendering/), [Wayland](/architecture/wayland/), [Text and images](/architecture/text-and-images/).
