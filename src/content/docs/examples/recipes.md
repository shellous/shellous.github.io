---
title: Recipes
description: Short, complete patterns for common shell features.
---

Every recipe on this page compiles against the current shellous API. Colors and sizes are only placeholders.

## A launcher bound to a key

A centred panel that opens from an action, takes the keyboard, filters a list as you type, and closes on `Escape` or `Enter`.

```rust
use shellous::{
    App, KeyboardInteractivity, Keysym, Layer, LayerConfig, Rgba, Size, column, each, fill, memo, signal, text,
};

fn main() -> Result<(), shellous::Error> {
    let open = signal(false);
    let apps = ["firefox", "foot", "nautilus", "pavucontrol"];

    App::new()?
        .surface_when(
            open,
            || {
                LayerConfig::builder("launcher")
                    .layer(Layer::Overlay)
                    .size(Size::new(480, 320))
                    .keyboard_interactivity(KeyboardInteractivity::Exclusive)
            },
            move || {
                // Created on every open, gone on close: each open starts empty.
                let query = signal(String::new());
                let matches = memo(move || {
                    query.with(|q| apps.iter().filter(|a| a.contains(q.as_str())).map(|a| a.to_string()).collect::<Vec<_>>())
                });
                column()
                    .padding(16)
                    .gap(8)
                    .background(Rgba::hex(0x1e1e2eff))
                    .radius(16)
                    .on_key(move |key| {
                        if !key.is_down() {
                            return false;
                        }
                        match key.keysym {
                            Keysym::Escape => open.set(false),
                            Keysym::BackSpace => query.update(|q| {
                                q.pop();
                            }),
                            Keysym::Return => {
                                if let Some(app) = matches.with_untracked(|m| m.first().cloned()) {
                                    let _ = std::process::Command::new(app).spawn();
                                }
                                open.set(false);
                            }
                            _ => match &key.text {
                                Some(t) => query.update(|q| q.push_str(t)),
                                None => return false,
                            },
                        }
                        true
                    })
                    .child(text(move || format!("> {}", query.get())).font_size(18))
                    .child(
                        column()
                            .height(fill())
                            .gap(4)
                            .child(each(matches, |name| name.clone(), |name| text(move || name.get()).font_size(14))),
                    )
            },
        )
        .action("launcher", "Open or close the launcher", move |_| open.update(|o| *o = !*o))
        .run()?;
    Ok(())
}
```

```text
bind = SUPER, Space, exec, shellous msg launcher
```

## Run a command on click

`Command::spawn` returns immediately, so it is fine to call from a handler. Never wait on the child in a handler.

```rust
use shellous::{Rgba, rect, text};

fn terminal_button() -> shellous::Element {
    rect()
        .padding((10, 4))
        .radius(8)
        .background(Rgba::hex(0x313244ff))
        .on_click(|| {
            if let Err(error) = std::process::Command::new("foot").spawn() {
                eprintln!("cannot start the terminal: {error}");
            }
        })
        .child(text("terminal").font_size(12))
}
```

## Poll a file without blocking the loop

Some values are only available by reading a file, such as the load average. Use a timer for the schedule and a task for the read, so a slow filesystem never stalls drawing. `set_if_changed` keeps the text still when the value is the same.

```rust
use std::time::Duration;

use shellous::calloop::timer::{TimeoutAction, Timer};
use shellous::{App, ReadSignal, signal, spawn_blocking};

fn load_average(app: &App) -> Result<ReadSignal<String>, shellous::Error> {
    let load = signal(String::new());
    app.insert_source(Timer::immediate(), move |_, _, _, _| {
        spawn_blocking(
            || std::fs::read_to_string("/proc/loadavg").ok().and_then(|s| s.split_whitespace().next().map(str::to_owned)),
            move |value| {
                if let Some(value) = value {
                    load.set_if_changed(value);
                }
            },
        );
        TimeoutAction::ToDuration(Duration::from_secs(5))
    })?;
    Ok(load.read_only())
}
```

Use it in a view with `text(load)`.

## Show the monitor's name and scale

`per_output` views receive the output's info as a signal that follows changes:

```rust
use shellous::{OutputInfo, ReadSignal, View, row, text};

fn output_label(output: ReadSignal<OutputInfo>) -> impl View {
    row().child(text(move || {
        output.with(|o| format!("{} @{}x", o.name.as_deref().unwrap_or("?"), o.scale))
    }))
}
```

## Reveal details on hover

Hovering a widget slides extra text in; leaving fades it out. Both directions are interruptible.

```rust
use shellous::{Align, look, motion, row, show, signal, text};

fn battery_label(percent: shellous::ReadSignal<u8>) -> shellous::Element {
    let hovered = signal(false);
    row()
        .gap(6)
        .align(Align::Center)
        .on_hover(move |h| hovered.set(h))
        .child(text(move || format!("{}%", percent.get())))
        .child(show(hovered, || {
            text("on battery")
                .font_size(11)
                .enter(look().opacity(0.0).translate_x(-6.0), motion::NORMAL)
                .exit(look().opacity(0.0), motion::FAST)
        }))
}
```

## Volume on the scroll wheel

```rust
use shellous::{row, signal, text};

let volume = signal(50i32);
let widget = row()
    .on_scroll(move |s| {
        volume.update(|v| *v = (*v - s.dy.signum() as i32 * 5).clamp(0, 100));
        true
    })
    .child(text(move || format!("{}%", volume.get())));
```

## Your own service

See [Writing a service](/services/overview/#writing-a-service) for a complete service that fits `App::service`.
