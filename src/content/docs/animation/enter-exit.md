---
title: Enter and exit
description: Animate nodes as they appear and disappear in show, either, keyed and each.
---

Nodes created by [`show`, `either`, `keyed` and `each`](/ui/dynamic/) can **arrive** from a look and **leave** to one.

```rust
pub fn enter(self, look: Look, transition: impl Into<Transition>) -> Self
pub fn exit(self, look: Look, transition: impl Into<Transition>) -> Self
```

- **`enter`**: the node's first frame shows `look`, then it animates to its own values with `transition`.
- **`exit`**: when removed, it animates to `look`, then goes away. While leaving, it takes no input and no room (its siblings move at once) and stays drawn where it was.

Put them on the node the dynamic view builds (its outermost element).

```rust
use shellous::{look, motion, text};

// Fades and slides in from 8 px to the right; fades out in place.
let label = text("saved")
    .enter(look().opacity(0.0).translate_x(8.0), motion::NORMAL)
    .exit(look().opacity(0.0), motion::FAST);
```

## `Look`

`look()` starts an empty look. Props it does not name keep their own value.

| Method | |
| --- | --- |
| `opacity(f32)` | |
| `translate_x(f32)`, `translate_y(f32)` | |
| `background(Rgba)` | |
| `radius(..)` | |
| `border_width(f32)`, `border_color(Rgba)` | |
| `color(Rgba)` | Text color |

A look has **paint props only**, so arriving and leaving never move other nodes.

## Cross-fading values

With `keyed`, each new value builds a new node and the old one leaves. With both enter and exit, the old and new text cross-fade:

```rust
use shellous::{keyed, look, motion, memo};

// The focused window's title. A new title cross-fades with the old one;
// no window, no title.
let window = wm.active_window();
let title = memo(move || window.with(|w| w.as_ref().map(|w| w.title.clone()).filter(|t| !t.is_empty())));
keyed(title, |title| {
    text(title)
        .font_size(12)
        .enter(look().opacity(0.0), motion::SLOW)
        .exit(look().opacity(0.0), motion::FAST)
})
```

Put it in a panel whose width is `fit().animate(motion::NORMAL)` and the panel also glides to the new title's width. This is exactly how the [bar example](/examples/bar/) shows the window title.

## Lists

In an `each`, new items enter and removed items exit, while the items that stay keep their nodes:

```rust
each(notifications, |n| n.id, |n| {
    row()
        .padding(12)
        .background(SURFACE)
        .radius(10)
        .child(text(move || n.with(|n| n.summary.clone())))
        .enter(look().opacity(0.0).translate_y(-12.0), motion::NORMAL)
        .exit(look().opacity(0.0), motion::FAST)
})
```
