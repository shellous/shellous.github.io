---
title: Tasks
description: Run CPU-bound or blocking work on worker threads and get the result back as a signal.
---

The event loop thread draws every surface, so anything slow there (decoding an image, reading a large file, hashing) blocks input and drawing on every surface until it finishes. `shellous::task` moves such work to a worker pool and hands the result back to the loop thread, where it can touch signals.

## `spawn_blocking`

```rust
pub fn spawn_blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) + 'static,
) -> Task
```

Runs `work` on a worker thread, then `done(result)` on the loop thread, inside a batch. A panic in `work` is logged and `done` is not called.

```rust
use shellous::{signal, spawn_blocking};

let lines = signal(0usize);
spawn_blocking(
    || std::fs::read_to_string("/var/log/big.log").map(|s| s.lines().count()).unwrap_or(0),
    move |n| lines.set(n),
);
```

`Task::cancel()` cancels it and `Task::is_pending()` tells whether it is still queued or running. `spawn_blocking` must be called on a thread with a shellous loop: create the `App` first.

## `resource`

```rust
pub fn resource<S, T>(
    source: impl Fn() -> S + 'static,
    work: impl Fn(S) -> T + Send + Sync + 'static,
) -> ReadSignal<Option<T>>
where S: PartialEq + Clone + Send + 'static, T: Send + 'static
```

A signal that follows a reactive source. `source` is tracked like a memo. Whenever its value changes, `work(value)` runs on a worker. The returned signal is `None` until the first result arrives, and **keeps its last result until the new one is ready**. Stale results, from a source value that has since changed, are dropped.

```rust
use shellous::{Fit, Image, Size, image, signal, task::resource};

let path = signal(String::from("wall.jpg"));
// Decodes again whenever `path` changes; shows the last image meanwhile.
let picture = resource(move || path.get(), |path| Image::open_scaled(path, Size::new(320, 180), Fit::Cover).ok());
let view = image(move || picture.get().flatten()).size(320, 180);
```

## Cancellation

A task belongs to the reactive scope that spawned it: a view, an `each` item, an effect run. When that scope is disposed or reruns, the task is cancelled. If it has not started, it never runs; if it has, its result is never delivered.

The [wallpaper picker](/examples/wallpaper/) relies on this: closing it disposes the view, which cancels every thumbnail decode still in the queue.

## Worker pool

Workers are a pool shared by the whole process: at most 4 threads (bounded by `available_parallelism`), started when work arrives and exiting after 5 idle seconds, so an idle shell has no worker threads. Jobs run in the order they were spawned. Threads are named `shellous-worker`.

On glibc, the pool sets a fixed `M_MMAP_THRESHOLD` of 1 MiB with `mallopt` (a process-wide setting), so allocations of that size or larger, such as decode buffers, are served by `mmap` and returned to the system when freed. In one measurement, 150 thumbnail decodes left 220–270 MB behind before this change and 13–18 MB after.

## Other ways to wait

- **Timers, channels, file descriptors:** [`App::insert_source`](/concepts/app/#event-sources) with any calloop source.
- **System state:** a [service](/services/overview/), which wakes on the system's own notifications.
