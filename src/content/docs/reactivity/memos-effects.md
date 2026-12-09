---
title: Memos and effects
description: Derived values that recompute only when needed, and side effects that rerun when their inputs change.
---

## Memos

```rust
pub fn memo<T: PartialEq + 'static>(f: impl FnMut() -> T + 'static) -> Memo<T>
```

A memo is a cached derived value. It is computed lazily on first read, then recomputed only when a source changed **and** something reads it. If the new value equals the old one, subscribers do not rerun.

This equality check is the main use of memos: it stops a change from propagating further. For example, a memo of `workspaces.len()` keeps a counter widget still when only window titles change.

```rust
use shellous::battery::Status;
use shellous::{memo, text};

// Only crossing a threshold or a status change recolors.
let color = memo(move || match status.get() {
    Status::Charging | Status::Full => GREEN,
    Status::NotCharging => ACCENT,
    _ if percent.get() <= 15 => RED,
    _ => TEXT,
});
```

A memo has the same reads as a signal: `get`, `with`, their untracked forms, and `subscribe`. `f` should only read signals; writing signals inside a memo is not supported. A memo that reads itself panics with a dependency-cycle message.

### Per-item memos

In lists, give each item a memo of exactly what it needs. With one memo per pill, a change to the active workspace updates only the two pills whose state flipped:

```rust
fn workspace(ws: ReadSignal<Workspace>, active: Memo<Option<WorkspaceId>>, wm: Compositor) -> impl View {
    let id = ws.with_untracked(|w| w.id);
    // Only the pills whose active state flips update when `active` changes.
    let is_active = memo(move || active.get() == Some(id));
    // ...
}
```

## Effects

```rust
pub fn effect(f: impl FnMut() + 'static) -> Effect
```

Runs `f` now, then again whenever a signal or memo it read changes. Dependencies are collected again on every run, so only the signals read in the last run count. Nodes and cleanups created inside `f` belong to that run and are disposed before the next one.

Effects connect reactive state to code outside the graph. Inside shellous, they write node props; in application code, they write files, log, or talk to other processes.

```rust
use shellous::{effect, on_cleanup};

effect(move || {
    let path = current.get();
    save_state(&path);                      // runs on every change of `current`
    on_cleanup(|| tracing::debug!("next")); // runs before the next run, or on disposal
});
```

An effect that writes one of its own dependencies reruns until the value stops changing; there is no iteration limit, so writes that never converge loop indefinitely. The first run happens inside a batch, so writes made by the first run queue reruns instead of re-entering the effect. `Effect::dispose()` stops it early.

## Update propagation

Updates are **push-pull** and glitch-free. A write marks direct subscribers dirty and everything further down as "check". During a flush, a memo recomputes only if one of its own sources changed, and an unchanged memo does not dirty its subscribers. Each node runs at most once per change, and never sees a half-updated state:

```rust
let a = signal(1);
let b = memo(move || a.get() + 1);
let c = memo(move || a.get() * 2);
effect(move || log.borrow_mut().push((b.get(), c.get())));
a.set(10);
// log == [(2, 2), (11, 20)]: never (11, 2)
```

## When to use which

| Need | Use |
| --- | --- |
| Show derived state in a prop | A closure: `text(move \|\| format!(..))` |
| Share an expensive or frequently-read derivation | `memo` |
| Stop downstream work when a derivation does not change | `memo` |
| Do something outside the UI when state changes | `effect` |
| React to exactly one signal, cheaply | `signal.subscribe(..)` |
