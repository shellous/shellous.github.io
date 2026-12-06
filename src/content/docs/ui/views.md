---
title: Views
description: The builder functions that describe a surface, and how a view becomes a retained tree.
---

A **view** describes what a surface shows. It is written with builder functions: `row()`, `text("hi")`, `rect().size(20, 20)`. A view runs **once**: it builds a retained tree of nodes and is consumed. After that, changes are written into the nodes through the signals, memos and closures bound to their props. Nothing is rebuilt.

```rust
use shellous::{Align, Rgba, rect, row, text};

let bar = row()
    .height(32)
    .padding((8, 4))
    .gap(8)
    .align(Align::Center)
    .background(Rgba::hex(0x1e1e2eff))
    .child(rect().size(24, 24).radius(6).background(Rgba::hex(0xf38ba8ff)))
    .child(text("hello").font_size(13));
```

## Builders

| Function | What it builds |
| --- | --- |
| `row()` | Lays children out left to right. |
| `column()` | Lays children out top to bottom. |
| `zstack()` | Overlays children in the same box, later ones on top. Each child is placed with `align` on both axes (default: stretched to fill). |
| `rect()` | A plain box with a background, border and size. Children go top to bottom as in a `column`. |
| `fillet(corner, radius)` | A concave corner piece: a `radius`-sized square, filled except for a quarter circle. Only `background` paints it. |
| `spacer()` | `rect().grow(1)`: takes up the free main-axis space. |
| `text(content)` | A line of text; `\n` starts a new line. There is no wrapping. |
| `image(src)` | An `Option<Image>`. Covers its box by default. Without a size, it takes the image's pixel size. |

These all return an `Element`, which has the [layout](/ui/layout/), [styling](/ui/styling/) and [input](/ui/input/) setters. Children are added with `.child(view)` or `.children(iter)`:

```rust
use shellous::{column, text};

let list = column().gap(4).children(["one", "two", "three"].map(text));
```

The dynamic views [`show`, `either`, `keyed` and `each`](/ui/dynamic/) add and remove children over time. They add no box of their own: in layout, their children count as children of the enclosing container.

## The `View` trait

```rust
pub trait View: 'static {
    fn build(self, cx: &mut BuildCx) -> NodeId;
}
```

`Element` and `Dynamic` implement it, and so does **any `FnOnce() -> impl View`**. Split a shell into plain functions that return `impl View`:

```rust
use shellous::{Align, Element, Rgba, View, row, text};

fn panel() -> Element {
    row().height(32).padding((10, 0)).gap(8).align(Align::Center).background(Rgba::hex(0x1e1e2eff))
}

fn clock(time: shellous::Signal<String>) -> impl View {
    panel().child(text(time).font_size(13))
}
```

:::tip[Functions that create state]
When a view function creates signals or memos, it matters which reactive scope runs it. `Shell::mount(id, bar)` passes the function itself, and the shell calls it inside the surface's scope. Its state is then disposed with the surface. `per_output`, `surface_when` and the dynamic views (`show`, `either`, `keyed`, `each`) call your closure inside the scope that owns it.
:::

## Prop values

Every setter accepts a plain value, a `Signal`, `ReadSignal` or `Memo`, or a closure. Each form keeps only what it needs:

```rust
use shellous::{Animate, Rgba, rect, signal, text};

let count = signal(0);
let hovered = signal(false);

text("static");                                   // written once, nothing kept
text(move || format!("{} new", count.get()));     // one effect, reruns when `count` changes
rect().width(40);                                 // plain value
rect().width((move || if hovered.get() { 40 } else { 20 }).spring()); // animated closure
```

See [Props and binding](/reactivity/props/) for the full cost model, and [Animation](/animation/transitions/) for `.spring()` and `.animate()`.

## Update cost

Changes fall into two classes, cheapest first:

1. **Transforms** (`opacity`, `translate_x`, `translate_y`) and **paint** (`background`, `radius`, `border_*`, text `color`, image `fit`) patch that node's quads in place.
2. **Layout** (`width`, `height`, `padding`, `gap`, `grow`, `align`, `justify`, text content and size, structure) re-measures along the path to the root, then rebuilds the display list.

Damage is computed per node. The renderer repaints the region covering the damaged nodes and sends the damaged rectangles to the compositor (see [Rendering](/architecture/rendering/)). Layout, painting and damage reuse buffers kept on the tree, so a steady-state frame does not allocate in the tree.
