---
title: Dynamic views
description: show, either, keyed and each add and remove parts of the tree as state changes.
---

Most of a view is static structure with reactive props. When the **structure** itself depends on state, use one of the four dynamic views. Each builds its content inside its own reactive scope, and disposes that scope (signals, effects, tasks) when the content goes away.

A dynamic view adds no box of its own: in layout, its children count as children of the enclosing container.

## `show`

```rust
pub fn show<M, V: View>(when: impl IntoBind<bool, M>, view: impl Fn() -> V + 'static) -> Dynamic
```

Shows `view` while `when` is true. The view is built when `when` turns true and disposed, with everything it created, when it turns false.

```rust
use shellous::{Rgba, rect, show, memo};

// A red dot while the workspace has a fullscreen window.
let fullscreen = memo(move || ws.with(|w| w.fullscreen));
show(fullscreen, || rect().size(6, 6).radius(3).background(Rgba::hex(0xf38ba8ff)));
```

## `either`

```rust
pub fn either<M, A: View, B: View>(
    when: impl IntoBind<bool, M>,
    then: impl Fn() -> A + 'static,
    otherwise: impl Fn() -> B + 'static,
) -> Dynamic
```

Shows `then` while `when` is true and `otherwise` while it is false. Only the active branch exists; switching disposes the other.

```rust
use shellous::{either, text};

either(muted, || text("muted"), move || text(move || format!("{}%", volume.get())));
```

## `keyed`

```rust
pub fn keyed<T, M, V>(value: impl IntoBind<Option<T>, M>, view: impl Fn(T) -> V + 'static) -> Dynamic
where T: Clone + PartialEq + 'static, V: View
```

Shows `view(value)` while `value` is `Some`, and builds it again (in a new scope, disposing the old one) each time the value changes. Nothing is shown while it is `None`. With [enter and exit](/animation/enter-exit/) transitions, each new value cross-fades with the old one:

```rust
use shellous::{keyed, look, motion, row, signal, text};

let title = signal(Some(String::from("editor")));
let panel = row().child(keyed(title, |t| {
    text(t).enter(look().opacity(0.0), motion::NORMAL).exit(look().opacity(0.0), motion::FAST)
}));
```

## `each`

```rust
pub fn each<T, K, V, M>(
    items: impl IntoBind<Vec<T>, M>,
    key: impl Fn(&T) -> K + 'static,
    item: impl Fn(ReadSignal<T>) -> V + 'static,
) -> Dynamic
where T: Clone + PartialEq + 'static, K: Eq + Hash + 'static, V: View
```

One view per item, matched across updates by `key`. When `items` changes:

- items whose key is still present **keep their nodes and scope**: they are only moved, and their animations continue;
- new keys are built;
- removed keys are disposed (or [leave](/animation/enter-exit/) with their exit transition).

Each item view gets its item as a `ReadSignal`, updated in place when an item with the same key changes.

```rust
use shellous::{each, row, signal, text};

let workspaces = signal(vec![(1, "web"), (2, "code")]);
let list = row().child(each(workspaces, |ws| ws.0, |ws| text(move || ws.get().1)));
```

In the [bar example](/examples/bar/), workspaces are a keyed `each`. When a workspace appears or goes away, the other pills keep their nodes and their spring state.

## Choosing

| Need | Use |
| --- | --- |
| Something present or absent | `show` |
| One of two things | `either` |
| A view for the current value, rebuilt when it changes | `keyed` |
| A list | `each` |
| A prop that changes (text, color, size) | No dynamic view: bind the prop to a closure |

Rebuilding creates a new scope and new nodes and lays them out. When only a prop changes, bind that prop instead of rebuilding with `keyed`.
