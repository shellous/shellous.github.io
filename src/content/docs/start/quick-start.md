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
shellous = { git = "https://github.com/shellous/shellous" }
```

## 2. Pick a font

shellous never looks up system fonts: you load font files or bytes yourself. That keeps startup free of file lookups and makes sure the font is exactly the one you chose. Copy any `.otf` or `.ttf` into `assets/` and embed it:

```rust
static FONT: &[u8] = include_bytes!("../assets/Inter-Regular.otf");
```

Text without a font is not drawn (shellous logs a warning), so set a default font before building views.

## 3. Write the bar

```rust title="src/main.rs"
use std::error::Error;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use shellous::calloop::timer::{TimeoutAction, Timer};
use shellous::{
    Align, Animate, App, Font, Layer, LayerAnchor, LayerConfig, Rgba, Size, motion, rect, row,
    set_default_font, signal, spacer, text,
};

static FONT: &[u8] = include_bytes!("../assets/Inter-Regular.otf");

const BASE: Rgba = Rgba::hex(0x1e1e2eff);
const TEXT: Rgba = Rgba::hex(0xcdd6f4ff);
const ACCENT: Rgba = Rgba::hex(0x89b4faff);

/// `HH:MM` (UTC, to stay dependency-free) and the time until the next minute.
fn clock_now() -> (String, Duration) {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let (h, m) = ((secs / 3600) % 24, (secs / 60) % 60);
    (format!("{h:02}:{m:02}"), Duration::from_secs(60 - secs % 60))
}

fn main() -> Result<(), Box<dyn Error>> {
    shellous::logging::init();
    set_default_font(Font::from_static(FONT)?);

    let (now, until_next) = clock_now();
    let clock = signal(now);

    let app = App::new()?.per_output(
        // One layer surface per monitor, glued to the top edge.
        |_output| {
            LayerConfig::builder("my-bar")
                .layer(Layer::Top)
                .anchor(LayerAnchor::HORIZONTAL | LayerAnchor::TOP)
                .size(Size::new(0, 32))
                .exclusive_zone(32)
        },
        // The view: built once per monitor.
        move |_output| {
            let hovered = signal(false);
            row()
                .padding((12, 0))
                .gap(12)
                .align(Align::Center)
                .background(BASE)
                .child(text("my-bar").font_size(13).color(TEXT))
                .child(spacer())
                .child(text(clock).font_size(13).color(TEXT))
                .child(
                    rect()
                        .size((move || if hovered.get() { 36 } else { 20 }).spring(), 20)
                        .radius(10)
                        .background((move || if hovered.get() { ACCENT } else { TEXT }).animate(motion::FAST))
                        .on_hover(move |h| hovered.set(h)),
                )
        },
    );

    // Wakes once a minute, on the minute: no polling.
    app.insert_source(Timer::from_duration(until_next), move |_, _, _, _| {
        let (now, until_next) = clock_now();
        clock.set(now);
        TimeoutAction::ToDuration(until_next)
    })?;

    app.run()?;
    Ok(())
}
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
