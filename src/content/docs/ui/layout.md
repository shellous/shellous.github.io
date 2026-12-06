---
title: Layout
description: Rows, columns and z-stacks with fixed, fill, fraction and fit sizes; padding, gap, grow, align and justify.
---

Layout is a flexbox-like engine. Containers are rows, columns and z-stacks (overlapping children). Children are sized with fixed, fill, fraction or fit-to-content lengths, and placed with padding, gap, align and justify. All lengths are **logical pixels**; shellous scales them to the surface's buffer.

## Sizes: `Length`

```rust
pub enum Length {
    Fit,            // sized to content (the default)
    Px(f32),        // logical pixels
    Fill(f32),      // share of the parent's free main-axis space, by weight; fills the cross axis
    Fraction(f32),  // fraction of the parent's content box, 0.0..=1.0
}
```

Setters take numbers directly, plus three helpers:

| Write | Means |
| --- | --- |
| `.width(120)` / `.width(120.5)` | `Length::Px` |
| `.width(pct(50))` | `Length::Fraction(0.5)`: half the parent's content box |
| `.width(fill())` | `Length::Fill(1.0)`: all free space |
| `.width(fit())` | `Length::Fit`, the default |
| `.size(w, h)` | width and height at once |

```rust
use shellous::{fill, pct, rect, row};

row()
    .width(fill())
    .child(rect().width(pct(30)))      // 30% of the row
    .child(rect().width(fill()))       // the rest
    .child(rect().width(48));          // fixed
```

`grow(f32)` gives a node a share of the parent's free main-axis space while its own size on that axis is `Fit`. `spacer()` is `rect().grow(1)`, the usual way to push things apart:

```rust
use shellous::{row, spacer, text};

row().child(text("left")).child(spacer()).child(text("right"));
```

## Spacing

| Setter | Takes |
| --- | --- |
| `padding(..)` | Space inside the box: one number for all sides, `(x, y)`, or `(left, top, right, bottom)`. Also an `Insets` (`Insets::all`, `symmetric`, `x`, `y`, `left`, `top`, `right`, `bottom`, `new`). |
| `gap(f32)` | Space between children. |

## Alignment

| Setter | Effect |
| --- | --- |
| `align(Align)` | Cross-axis alignment of children (both axes in a `zstack`): `Start`, `Center`, `End` or `Stretch` (the default; children sized to content fill the cross axis). |
| `justify(Justify)` | Main-axis distribution: `Start` (default), `Center`, `End`, `SpaceBetween`, `SpaceAround`, `SpaceEvenly`. |
| `align_self(..)` | Where this node sits in its parent, overriding the parent's `align`: an `Align` for both axes, or `(x, y)`. In a row only `y` applies, in a column only `x`, in a zstack both. |

```rust
use shellous::{Align, Justify, row, text, zstack};

// Three groups: left, centre, right.
row().justify(Justify::SpaceBetween).align(Align::Center)
    .child(text("workspaces"))
    .child(text("12:30"))
    .child(text("battery"));

// A badge in the top-right corner of a zstack.
zstack()
    .size(40, 40)
    .child(text("icon"))
    .child(text("3").align_self((Align::End, Align::Start)));
```

## Overflow, clipping and scrolling

While a box is narrower than its content, the content sticks out. Add `.clip()` to cut it, and pick the side it sticks out on with `justify` (`End` puts the overflow past the start). Clipping is rectangular: rounded corners do not clip. Clipped-out parts take no clicks, and children entirely outside the clip produce no quads.

```rust
use shellous::{Animate, Justify, fit, motion, row, signal, text};

// A panel on the right edge whose text grows leftward, animating to each new width.
let title = signal(String::from("editor"));
let panel = row().width(fit().animate(motion::NORMAL)).justify(Justify::End).clip().child(text(title));
```

Scrolling boxes are covered in [Input](/ui/input/#scrolling).

## Layout and animation

Pixel widths and heights, `gap` and `grow` can be [animated](/animation/transitions/). An animated `fit()` animates the box to each new content size (a new text, a child added or removed) while the children keep their own size. `pct` and `fill` jump. `padding`, `align`, `justify` and `align_self` do not animate.
