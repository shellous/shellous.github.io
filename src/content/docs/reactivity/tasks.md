---
title: Tasks
description: Run CPU-bound or blocking work on worker threads and get the result back as a signal.
---

The event loop thread draws every surface, so anything slow there (decoding an image, reading a large file, hashing) blocks input and drawing on every surface until it finishes. `shellous::task` moves such work to worker threads and hands the result back to the loop thread, where it can touch signals.

To show an image file, [`image_file`](/ui/images/#showing-a-file) does all of this in one call.

## `spawn_blocking`

```rust
pub fn spawn_blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) + 'static,
) -> Task
```

Runs `work` on a thread of the CPU pool, then `done(result)` on the loop thread, inside a batch. A panic in `work` is logged and `done` is not called.

```rust
use shellous::{signal, spawn_blocking};

let lines = signal(0usize);
spawn_blocking(
    || std::fs::read_to_string("/var/log/big.log").map(|s| s.lines().count()).unwrap_or(0),
    move |n| lines.set(n),
);
```

`spawn_blocking` must be called on a thread with a shellous loop: create the `App` first.

## `spawn_io`

```rust
pub fn spawn_io<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) + 'static,
) -> Task
```

The same, on the I/O pool: for work that spends its time waiting (reading files, sockets, child processes) rather than computing. A read stalled on a slow disk or a dead network mount then holds up only other I/O, never decoding. Keep the CPU part out of it: read the bytes with `spawn_io`, and decode them with `spawn_blocking` from `done`.

```rust
use shellous::{Fit, Image, Size, spawn_blocking, spawn_io};

spawn_io(
    || std::fs::read("wall.jpg"),
    |bytes| {
        let Ok(bytes) = bytes else { return };
        spawn_blocking(move || Image::from_bytes_scaled(&bytes, Size::new(1920, 1080), Fit::Cover), |image| {
            // show `image`
        });
    },
);
```

## `Task`

Both return a `Task`:

| | |
| --- | --- |
| `cancel()` | The result is never delivered. If the work has not started, it never runs: the closure is dropped right away, with what it captured. Work already running finishes and its result is dropped. |
| `is_pending()` | Still queued or running. |
| `set_priority(Priority)` | Moves the waiting job in its pool's queue (see [Priority](#priority)). No effect once it has started. |

Use a `Task` on the loop thread that spawned it.

## `resource`

```rust
pub fn resource<S, T>(
    source: impl Fn() -> S + 'static,
    work: impl Fn(S) -> T + Send + Sync + 'static,
) -> ReadSignal<Option<T>>
where S: PartialEq + Clone + Send + 'static, T: Send + 'static
```

A signal that follows a reactive source. `source` is tracked like a memo. Whenever its value changes, `work(value)` runs on the CPU pool. The returned signal is `None` until the first result arrives, and **keeps its last result until the new one is ready**. Stale results, from a source value that has since changed, are dropped, and stale jobs that have not started never run.

```rust
use shellous::{Fit, Image, Size, image, signal, task::resource};

let path = signal(String::from("wall.jpg"));
// Decodes again whenever `path` changes; shows the last image meanwhile.
let picture = resource(move || path.get(), |path| Image::open_scaled(path, Size::new(320, 180), Fit::Cover).ok());
let view = image(move || picture.get().flatten()).size(320, 180);
```

`resource_with(priority, source, work)` is the same with its jobs queued at `priority()`, which is tracked too: a change moves the waiting job without starting it over.

## Priority

| `Priority` | |
| --- | --- |
| `High` | Something the user just asked for. |
| `Normal` (default) | What `spawn_blocking`, `spawn_io` and `resource` use. |
| `Low` | Work that can wait, such as thumbnails near the visible area but not on it. |

Each pool runs its queued jobs highest priority first, and within a priority in the order they got it. Priority is strict: a job waits as long as a job of a higher priority is queued on its pool, so keep `Low` for work that is fine to wait. Jobs already running are never interrupted.

## Cancellation

A task belongs to the reactive scope that spawned it: a view, an `each` item, an effect run. When that scope is disposed or reruns, the task is cancelled. If it has not started, it never runs; if it has, its result is never delivered.

`done` runs in that same scope, so whatever it creates belongs there too. A task spawned from `done`, like the decode in the `spawn_io` example above, is cancelled with the scope that spawned the first one.

The [wallpaper picker](/examples/wallpaper/) relies on this: closing it disposes the view, which cancels every thumbnail read and decode still in the queue.

## Worker pools

There are two pools, shared by the whole process. Their threads start when work arrives and exit after 5 idle seconds, so an idle shell has no worker threads.

| Pool | Used by | Threads | Thread name |
| --- | --- | --- | --- |
| CPU | `spawn_blocking`, `resource` | at most 4 (bounded by `available_parallelism`) | `shellous-worker` |
| I/O | `spawn_io` | at most 8 (they mostly wait) | `shellous-io` |

Queue operations take constant time, so spawning or cancelling stays cheap for the loop thread even with thousands of jobs queued.

## Memory and glibc

On glibc, when the first task is spawned, shellous sets a fixed `M_MMAP_THRESHOLD` of 1 MiB with `mallopt`, so allocations of that size or larger, such as decode buffers, are served by `mmap` and returned to the system when freed. In one measurement, 150 thumbnail decodes left 220–270 MB behind without it and 13–18 MB with it.

The setting is process-wide. It is skipped when the environment already sets the threshold (`MALLOC_MMAP_THRESHOLD_`, or `glibc.malloc.mmap_threshold` in `GLIBC_TUNABLES`), and a program can turn it off before spawning its first task:

```rust
shellous::task::tune_allocator(false);
```

Turn it off if your program tunes malloc itself, or makes many short-lived allocations just over 1 MiB, which then each pay for a mapping. A later call has no effect and logs a warning.

## Other ways to wait

- **A delay or a period:** [`timeout` and `interval`](/reactivity/timers/), cancelled with their scope like tasks.
- **Channels, file descriptors, sockets:** [`App::insert_source`](/concepts/app/#event-sources) with any calloop source.
- **System state:** a [service](/services/overview/), which wakes on the system's own notifications.
