---
title: Architecture overview
description: The crates that make up shellous, what each one owns, and how a change travels from a signal to the screen.
---

shellous is a Cargo workspace of several crates. The `shellous` facade re-exports what a shell needs, and each crate below it can be used on its own.

```text
                                    shellous   (facade: App, Shell, tasks, actions)
                                          │
   ┌──────────┬──────────┬─────────┬──────┴──────┬───────────┬────────────┬───────┐
   ui         wayland    gfx       compositor    battery     clipboard    ipc     service
   │          │          │         │             │           │
   ├ reactive └ types    ├ image   ├ reactive    ├ reactive  ├ reactive
   ├ gfx                 └ types   └ service     └ service   └ service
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
| `shellous-image` | Image handles, decoding and downscaling, and handing pixels to the renderer for upload. |
| `shellous-types` | Shared value types: `Rgba`, `Size`, `Rect`, `Corner`, `KeyEvent`, `Modifiers`. |
| `shellous-service` | The `Service` trait. |
| `shellous-compositor` | The compositor service and its Hyprland backend. |
| `shellous-battery` | The battery service. |
| `shellous-clipboard` | The clipboard history service, on its own Wayland connection. |
| `shellous-ipc` | The action socket, its protocol, and the `shellous` command. |

## UI layers

`shellous-ui` separates three things:

1. **Views** describe the UI with builders. They run once and are consumed.
2. **Nodes** are the retained tree the views build. Props are stored as plain values and updated in place.
3. **Primitives** are the quads a frame draws. They are kept between frames and patched per node.

## Update path

The path of a change, using the bar's clock, `text(clock)`, when the minute timer fires:

1. **Source.** The clock's [`timeout`](/reactivity/timers/) wakes the loop. Its callback runs inside a `batch`, calls `clock.set(..)` and schedules the next minute.
2. **Reactive flush.** When the batch ends, the signal's subscribers run. `text(clock)` has a fixed subscription, so it is one call, which writes the new string into the text node.
3. **Invalidation.** Text content is a layout prop. The node is re-measured, then its ancestors up to the root, and the display list is rebuilt. A paint-only change (say, a color) would patch only that node's quads.
4. **Damage.** The tree compares old and new primitives per node, and collects the changed rectangles.
5. **Draw.** After the iteration's sources, the loop draws each dirty surface that is not waiting for a frame callback. With `EGL_EXT_buffer_age`, the bounding rectangle of everything that changed since the back buffer was last shown is repainted under a scissor; without it, the whole surface is repainted ([Rendering](/architecture/rendering/#damage)). All quads are drawn in one instanced draw call.
6. **Present.** `eglSwapBuffersWithDamageKHR`/`EXT` passes the damaged rectangles to the compositor, which can limit recomposition to them. Without the extension, the whole surface is reported as damaged.
7. **Idle.** Nothing animates, so no frame callback is requested. The loop blocks until the next event.

## Threads

There is one main thread. It runs the loop, the reactive graph, layout and all GL work; the GPU context is `!Send`. The only other threads shellous starts are those of the two [worker pools](/reactivity/tasks/#worker-pools) (CPU and I/O), which exit after 5 idle seconds. Services use file descriptors and timers in the main loop rather than threads. The GL driver may start threads of its own.

## Wakeups

The loop wakes only for these sources:

| Wakeup | Why |
| --- | --- |
| Compositor events | Configure, input, output changes, frame callbacks while animating |
| Service sockets | Hyprland's event stream, kernel uevents, the clipboard service's Wayland connection and its transfer pipes |
| Timers | Added with [`timeout` and `interval`](/reactivity/timers/) (a clock on the minute), by services (the battery refresh, once a minute by default; the clipboard's transfer timeouts), and key repeat while a key is held |
| Worker results | A decoded image arriving |

`App::run` uses no timeout, does not poll, and requests no frames for surfaces that are not animating.

Read on: [Rendering](/architecture/rendering/), [Wayland](/architecture/wayland/), [Text and images](/architecture/text-and-images/).
