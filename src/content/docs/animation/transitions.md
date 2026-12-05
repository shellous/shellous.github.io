---
title: Springs and tweens
description: Make any number, color, radius or pixel length animated where it is defined.
---

In shellous, a value is made animated **where it is defined**, together with its timing. There are no animation controllers, timelines or keyframes: the prop just moves to each new target instead of jumping.

```rust
use shellous::{Animate, Rgba, animated, motion, rect, signal};

let active = signal(false);
let pill = rect()
    .width((move || if active.get() { 36 } else { 20 }).spring())
    .background(animated(move || if active.get() { Rgba::WHITE } else { Rgba::BLACK }, motion::FAST));
```

Animation is presentation state. The source is bound like any other prop and only sets the **target**. The in-between values live in the tree, are stepped once per frame and written straight into the node, with no signal writes and no effects. Reading the source in code gives the target. The first value applies instantly.

## Making a value animated

The `Animate` trait is implemented for everything (plain values, signals, memos, closures):

| Method | Transition |
| --- | --- |
| `.spring()` | `Spring::snappy()` |
| `.spring_with(spring)` | A custom `Spring` |
| `.tween(millis)` | An ease-out tween of `millis` milliseconds |
| `.animate(transition)` | Any `Transition`, such as a `motion` preset |

The free function `animated(source, transition)` does the same thing.

```rust
use shellous::{Animate, Spring, motion};

rect().opacity((move || if visible.get() { 1.0 } else { 0.0 }).tween(200));
rect().translate_y((move || if open.get() { 0.0 } else { -40.0 }).spring_with(Spring::bouncy()));
rect().border(outline.tween(120), outline_color.tween(120));
row().width(fit().animate(motion::NORMAL)); // glide to each new content width
```

## Presets: `motion`

| Preset | Transition | For |
| --- | --- | --- |
| `motion::FAST` | 120 ms tween, ease-out | Hover, press |
| `motion::NORMAL` | 200 ms tween, ease-out | Most transitions |
| `motion::SLOW` | 350 ms tween, ease-in-out | Panels sliding in |
| `motion::SPRING` | `Spring::snappy()` | Interruptible motion |

## Springs

```rust
pub struct Spring { pub stiffness: f32, pub damping: f32, pub mass: f32 }
```

Springs are **interruptible**: retargeting mid-flight keeps the current velocity, so a pill that is still growing turns around smoothly when the pointer leaves. `Spring::new(stiffness, damping)` sets the mass to 1.0.

| Preset | `stiffness`, `damping` | Feel |
| --- | --- | --- |
| `Spring::snappy()` | 500, 42 | Fast, no visible overshoot; settles in about 0.25 s |
| `Spring::gentle()` | 120, 22 | Settles in about 0.6 s |
| `Spring::bouncy()` | 300, 14 | Overshoots and wobbles a little |

Springs are integrated in 1/240 s substeps for stability at any refresh rate.

## Tweens and easing

`Transition::tween(duration, easing)` moves over a fixed duration. A tween that is retargeted restarts from its current value.

| `Easing` | |
| --- | --- |
| `Linear` | Constant speed |
| `EaseIn` | Cubic, accelerating |
| `EaseOut` | Cubic, decelerating; the default and the usual choice for UI responses |
| `EaseInOut` | Cubic, both |
| `OutBack` | Ease-out with a slight overshoot |

```rust
use std::time::Duration;
use shellous::{Easing, Transition};

const SLIDE: Transition = Transition::tween(Duration::from_millis(280), Easing::OutBack);
```

## What can animate

Types that interpolate: `f32`, `Rgba`, `Corners` and `Length` (pixel lengths only). The animatable props are:

| Kind | Props |
| --- | --- |
| Transform | `opacity`, `translate_x`, `translate_y` |
| Paint | `background`, `radius`, `border_width`, `border_color`, text `color` |
| Layout | `width`, `height`, `gap`, `grow`, `font_size` |

Colors fade in from transparent when the prop had no value before. `padding`, `align`, `justify` and `align_self` do not animate. For `width` and `height`, an animated `fit()` glides to each new content size, while `pct` and `fill` jump.

**Transforms and paint are the cheapest to animate:** each frame patches one node's quads. Layout props re-lay out the node's ancestors every frame. That is fine for a pill or a panel, but prefer `translate_*` for movement.

## Frames and idle

A surface requests frames from the compositor only while something on it animates. When every animation has settled, it stops asking and the process goes back to sleep. Each frame advances by at most 64 ms, so a surface that stalled (an output turned off, say) does not jump when it resumes.
