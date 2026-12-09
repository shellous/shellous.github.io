---
title: Signals
description: Reactive state that views, memos and effects subscribe to automatically.
---

shellous state is held in a fine-grained reactive graph. **Signals** hold state, **memos** derive and cache it, **effects** react to it, and **observers** let non-`'static` code like the renderer subscribe. A change reruns only the effects that read the changed value; a memo whose recomputed value is equal stops the change there. There is no view rebuild and no diffing.

```rust
use shellous::{effect, memo, signal};

let workspace = signal(1);
let label = memo(move || format!("ws {}", workspace.get()));
effect(move || println!("{}", label.get())); // prints "ws 1"
workspace.set(2);                              // prints "ws 2"
workspace.set(2);                              // label unchanged: prints nothing
```

## Creating and reading

```rust
pub fn signal<T: 'static>(value: T) -> Signal<T>
```

A `Signal<T>` is `Copy`, so closures capture it by value, without `Rc` or explicit `.clone()` calls. **Reading inside an effect, memo or bound closure subscribes it.**

| Method | |
| --- | --- |
| `get()` | Clone of the value, tracked. Needs `T: Clone`. |
| `with(\|v\| ..)` | Borrow the value, tracked. Use it for large values: `names.with(\|n\| n.len())`. |
| `get_untracked()`, `with_untracked(..)` | Read without subscribing. |

Writing the same signal inside its own `with` closure panics, because the value is borrowed.

## Writing

| Method | |
| --- | --- |
| `set(value)` | Replace and notify subscribers, **even if the value is equal**. |
| `set_if_changed(value) -> bool` | Notify only if the new value differs (`T: PartialEq`). Returns whether it changed. |
| `update(\|v\| ..)` | Mutate in place, then notify: `count.update(\|n\| *n += 1)`. |
| `toggle()` | Flip a `Signal<bool>` and notify. |

```rust
let open = signal(false);
open.toggle();                // open
open.set_if_changed(true);    // no-op if already open
```

Writes from event sources, actions, task callbacks and input handlers are **batched** by shellous: each effect runs at most once per wakeup, however many signals it reads changed.

## Read-only handles

`signal.read_only()` (or `ReadSignal::from(signal)`) gives a `ReadSignal<T>`: the same reads, no writes. Services hand out `ReadSignal`s, so only the service writes its state. Each `each` item view receives its item as a `ReadSignal`.

## Plain values: `StoredValue`

A `StoredValue<T>` is a signal without the reactivity: a `Copy` handle to a value that closures share, which is never tracked and notifies nobody. Use it for data that never drives an update but is not `Copy` itself, such as a list read once when a view is built, or a connection a service keeps behind its handle.

```rust
use shellous::StoredValue;

let files = StoredValue::new(vec!["a.jpg".to_owned(), "b.jpg".to_owned()]);
let count = files.with(Vec::len);             // borrow
let on_click = move || println!("{:?}", files.get()); // clone (T: Clone)
```

Like a signal, it belongs to the current owner and is disposed with it.

## Subscribing without an effect

```rust
pub fn subscribe(&self, f: impl FnMut(&T) + 'static) -> Binding
```

`subscribe` calls `f` with the value now and after every change, untracked. It is cheaper than an effect that reads the signal: the dependency is fixed, so a change is one call with no dependency bookkeeping. `Signal`, `ReadSignal` and `Memo` all have it. This is what a prop bound directly to a signal uses internally.

## Lifetime

Signals belong to the reactive **owner** that was current when they were created: a view, an `each` item, an effect run. They are disposed with it. A signal created at the top of `main` has no owner and lives for the whole program. Create state shared between surfaces there, such as a clock or a selection that must survive a popup closing.

`is_alive()` tells whether a signal still exists, and `dispose()` removes it early. **Reading or writing a disposed signal panics.** See [Ownership](/reactivity/ownership/).

## Threading

The reactive graph is single-threaded: each thread has its own graph, and handles are `!Send`. Work on other threads goes through [tasks](/reactivity/tasks/), whose results are delivered back on the loop thread, where they can write signals.
