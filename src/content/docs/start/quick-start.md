---
title: Quick start
description: Build a top bar with a live clock and a hover animation, step by step.
---

This page builds a small bar: one per monitor, with a title, a clock that updates on the minute, and a button that springs when hovered. It uses the same pieces as the full [`bar` example](/examples/bar/).

## 1. Create the project

```sh
cargo new my-bar
cd my-bar
```

```toml title="Cargo.toml"
[dependencies]
shellous = "{{req}}"
```

## 2. Pick a font

shellous never looks up system fonts: you load font files or bytes yourself. That keeps startup free of file lookups and makes sure the font is exactly the one you chose. Copy any `.otf` or `.ttf` into `assets/` (this page uses Violet Sans, the font of the shellous examples) and embed it:

```rust include="snippets/quickstart.rs" region="font"
```

Text without a font is not drawn (shellous logs a warning), so set a default font before building views.

## 3. Write the bar

```rust title="src/main.rs" include="snippets/quickstart.rs"
```

## 4. Run it

```sh
cargo run
```

A bar appears at the top of every monitor and reserves 32 pixels, so windows tile below it. Hover the pill on the right: its width springs and its color fades.

## What just happened

- **`App::new()`** connected to the compositor, set up the GPU and created the event loop.
- **`per_output`** creates one layer surface for every monitor, now and when monitors are plugged in later. When a monitor goes away, its bar is destroyed.
- **The view closure runs once per monitor.** `row()`, `text()` and `rect()` describe a tree that is built once and then kept.
- **`text(clock)`** binds the text to a signal. When the timer calls `clock.set(..)`, only that text node is laid out again and only its pixels are redrawn.
- **`(move || ...).spring()`** makes the width an animated value. The closure says what the width should be, and the spring moves there. The frames in between never touch the reactive graph.
- **`insert_source`** adds a calloop timer to the loop. Between ticks, and without pointer input, the process sleeps.

## Next steps

- [App and the event loop](/concepts/app/): `per_output`, `surface_when`, sources and services.
- [Views](/ui/views/) and [layout](/ui/layout/): everything the builders can do.
- [Signals](/reactivity/signals/): how state flows into views.
- [Actions](/ipc/actions/): open a launcher from a key binding.
