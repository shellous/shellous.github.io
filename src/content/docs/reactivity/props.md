---
title: Props and binding
description: What a setter accepts, and what each kind of value costs.
---

Every element setter takes `impl IntoBind<T, M>`. That can be a plain value, a signal or memo, a closure, or any of those wrapped with [`animated`](/animation/transitions/). The target type `T` is fixed by the setter, so all of these infer:

```rust
rect().width(20);
rect().width(20.5);
rect().width(pct(50.0));
rect().width(size_signal);
rect().width(move || if wide.get() { 40 } else { 20 });
rect().width((move || if wide.get() { 40 } else { 20 }).spring());
```

## The cost model

**The kind of value decides the cost:**

| You pass | What happens | Cost |
| --- | --- | --- |
| A plain value | Written into the node once. Nothing is kept. | Zero after build |
| A `Signal`, `ReadSignal` or `Memo` | One fixed subscription; no dependency tracking. | One call per change |
| A closure | One effect, rerun when what it reads changes. | Dependency tracking per run |
| Any of these, `animated` | The source sets the target; the tree steps the in-between frames. | No reactive work per frame |

So prefer passing a signal or memo directly (`text(clock)`) over wrapping it in a closure (`text(move || clock.get())`). Use a closure when you transform or combine values.

## Conversions

Setters convert common types for you:

| Into | From |
| --- | --- |
| `Length` | `f32`, `f64`, `i32`, `u32` (as `Length::Px`), or `pct(..)`, `fill()`, `fit()` |
| `f32` | `f64`, `i32`, `u32`, `u8`, `u16`, `i16` |
| `Corners` | a number (all corners), `(tl, tr, br, bl)` |
| `Insets` | a number (all sides), `(x, y)`, `(left, top, right, bottom)` |
| `AlignSelf` | an `Align` (both axes) or `(Align, Align)` |
| `String` | `&'static str` |
| `Option<Image>` | `Image` |

The conversion applies to the values a signal or closure produces as well: `rect().width(move || 20)` works because `i32` converts into `Length`.

## `Prop` for your own components

For your own reusable components, `shellous::reactive` has the same idea in a reusable form: `Prop<T>`, which is either `Static(T)` or `Dynamic(Rc<dyn Fn() -> T>)`, and `IntoProp<T, M>`, implemented for plain values, closures, signals, read signals and memos.

```rust
use shellous::reactive::{IntoProp, Prop};
use shellous::signal;

fn width<M>(w: impl IntoProp<u32, M>) -> Prop<u32> { w.into_prop() }

let n = signal(3);
assert!(width(10).is_static());
assert_eq!(width(n).get(), 3);
assert_eq!(width(move || n.get() * 2).get(), 6);
```

`Prop::get()` is tracked when dynamic, `map(f)` transforms it, and `bind(apply)` calls `apply` once for a static prop (returning `None`) or creates an effect for a dynamic one.
