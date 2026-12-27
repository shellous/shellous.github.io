---
title: Timers
description: Run a closure after a delay or on a fixed period, cancelled with the view that created it.
---

`shellous::timer` schedules closures on the event loop: `timeout` runs one once after a delay, `interval` runs one every period. Both are in the prelude.

Like a [task](/reactivity/tasks/), a timer belongs to the reactive scope that created it: a view, an `each` item, an effect run. When that scope is disposed or reruns, the timer is cancelled. Its callback runs in that same scope, so what it creates is cleaned up with it, and its signal writes are batched: views update once per call.

While no timer is due, timers cost nothing. The loop sleeps until the next deadline, with no polling.

## `timeout`

```rust
pub fn timeout(delay: Duration, f: impl FnOnce() + 'static) -> Timeout
```

Runs `f` once, `delay` from now, on the loop thread. An on-screen display that hides itself after two seconds:

```rust
use std::time::Duration;
use shellous::prelude::*;

fn osd(level: ReadSignal<u8>) -> impl View {
    let shown = signal(true);
    // Hides after 2 s. If the OSD is disposed first, this never runs.
    timeout(Duration::from_secs(2), move || shown.set(false));
    show(shown, move || text(move || format!("{}%", level.get())))
}
```

## `interval`

```rust
pub fn interval(period: Duration, f: impl FnMut() + 'static) -> Timeout
```

Runs `f` every `period`, starting one `period` from now, until it is cancelled.

- **No drift.** Ticks follow a fixed schedule (start + n × period), however long `f` takes.
- **No bursts.** If the loop was held up past one or more ticks (a long frame, a suspend), those ticks are skipped: `f` runs once, and the next tick is the next one on the schedule.
- A zero `period` panics, because the loop would never sleep.

The [poll a file](/examples/recipes/#poll-a-file-without-blocking-the-loop) recipe reads `/proc/loadavg` on an interval.

## A clock on the minute

An interval keeps the rhythm of its first tick. A clock should instead wake when the wall clock's minute changes, even after the system clock was set or the machine resumed from suspend. For a delay that changes from tick to tick, call `timeout` again from its own callback:

```rust include="examples/bar.rs" item="fn tick"
```

This is not recursion: `tick` schedules the next call and returns, and the loop makes that call a minute later. The [bar example](/examples/bar/#clock) and the [quick start](/start/quick-start/) are built this way.

## `Timeout`

Both functions return a `Timeout` handle. It is `Clone`, and dropping it does **not** cancel the timer. The timer's scope does that, or `cancel`:

| Method | |
| --- | --- |
| `cancel()` | Stops the timer. Its callback never runs again, and it is dropped (with what it captured) right away, or as soon as the call running now returns. Does nothing once it has finished. |
| `is_pending()` | `false` once a timeout has run or the timer was cancelled. |

A timer created outside any scope, for example at the top of `main`, runs until it is cancelled.

## Which loop

Timers run on the loop of the [`App`](/concepts/app/), so **create the `App` first**. A timer created on a thread with no shellous loop panics, which includes one created before `App::new`. Signals can be created earlier; only the timer has to wait:

```rust
let clock = signal(now);    // fine before App::new
let app = App::new()?;
tick(clock, until_next);    // after: the loop now exists
```

For a calloop loop of your own, without `App`, call `shellous::timer::install(&handle)` once on its thread.

For other sources (channels, file descriptors, sockets), use [`App::insert_source`](/concepts/app/#event-sources). [Services](/services/overview/), which take any calloop loop's handle, add calloop timers to that handle directly.
