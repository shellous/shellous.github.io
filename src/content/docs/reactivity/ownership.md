---
title: Ownership and batching
description: Owners dispose reactive nodes as a unit; batch, untrack, on_cleanup and Observer.
---

Every signal, memo, effect and subscription belongs to the **owner** that was current when it was created. Disposing an owner disposes all of it and runs its cleanups. shellous creates owners for you: one per mounted view, per `show`/`either`/`keyed` branch, per `each` item and per effect run. State created by a view is therefore disposed when that part of the UI goes away.

## `create_root` and `Owner`

```rust
pub fn create_root<R>(f: impl FnOnce() -> R) -> (R, Owner)
```

Runs `f` inside a new owner, nested in the current one if there is one. The returned owner can be disposed on its own, and is disposed with its parent. Without a current owner, it lives until disposed.

```rust
use shellous::{create_root, effect, on_cleanup, signal};

let s = signal(0);
let ((), owner) = create_root(|| {
    effect(move || {
        s.get();
        on_cleanup(|| println!("cleanup"));   // before each rerun, and on dispose
    });
});
s.set(1);          // effect reruns; its previous cleanup runs first
owner.dispose();   // last cleanup runs; the effect is gone
s.set(2);          // nothing happens
```

| `Owner` method | |
| --- | --- |
| `Owner::current()` | The current owner, if any. |
| `run_in(f)` | Run `f` with this owner current, so what it creates belongs here. |
| `dispose()` | Dispose everything this owner owns, running cleanups. |
| `is_alive()` | Whether it still exists. |

## `detached`

```rust
pub fn detached<R>(f: impl FnOnce() -> R) -> R
```

Runs `f` with **no** owner: what it creates is not disposed with the current scope, and lives until disposed by hand, normally as long as the process. Services use it for their state, so a handle stays valid however deep in a view the service was started. `create_root` is not a substitute: called inside a view, its root nests in the view's owner and is disposed with it.

```rust
use shellous::{create_root, detached, signal};

let ((kept, scoped), owner) = create_root(|| (detached(|| signal(1)), signal(2)));
owner.dispose();
assert!(kept.is_alive());    // not owned by `owner`
assert!(!scoped.is_alive());
```

## `on_cleanup`

```rust
pub fn on_cleanup(f: impl FnOnce() + 'static) -> bool
```

Runs `f` when the current owner reruns or is disposed. Without an owner, `f` would never run, so it is dropped and this returns `false`.

## `batch`

```rust
pub fn batch<R>(f: impl FnOnce() -> R) -> R
```

Defers effects until `f` returns, so many writes cause one rerun each:

```rust
use shellous::batch;

batch(|| (1..=100).for_each(|i| s.set(i)));
// a subscriber of `s` ran once for the whole batch
```

You rarely need it: shellous already batches writes made in event sources, input handlers, actions and task callbacks.

## `untrack`

```rust
pub fn untrack<R>(f: impl FnOnce() -> R) -> R
```

Runs `f` without subscribing to what it reads. Inside an effect, `untrack(|| a.get())` reads `a` without rerunning when it changes. `get_untracked()` and `with_untracked()` do the same for a single read.

## `Observer`

```rust
impl Observer {
    pub fn new(on_change: impl Fn() + 'static) -> Self;
    pub fn track<R>(&self, f: impl FnOnce() -> R) -> R;
    pub fn dispose(self);
}
```

An `Observer` records the signals read inside `track` and calls its callback when one of them changes. Unlike an effect, the tracked code is not rerun. This is how non-`'static` work joins the graph: shellous draws a surface inside `track`, and the callback schedules a redraw. The callback runs at most once per change, after memos have settled, and only if a value that was read changed. Observers are not owned by the current owner: call `dispose` when done.

## Profiling

`shellous::reactive::graph_stats()` returns a snapshot of the current thread's graph: counts of `signals`, `memos`, `effects`, `observers`, `bindings` and `roots`, and `runs`, the number of memo, effect and binding runs since the thread started. Use it in tests that check what a feature costs.
