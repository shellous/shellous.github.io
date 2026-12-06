---
title: Recipes
description: Short, complete patterns for common shell features.
---

The recipes on this page are compiled against the documented shellous release before every deploy. Colors and sizes are placeholders.

## A launcher bound to a key

A centred panel that opens from an action, takes the keyboard, filters a list as you type, and closes on `Escape` or `Enter`.

```rust include="snippets/launcher.rs"
```

```lua title="Hyprland"
hl.bind("SUPER + Space", hl.dsp.exec_cmd("shellous msg launcher"))
```

## Run a command on click

`Command::spawn` returns immediately, so it can be called from a handler. Do not wait on the child in a handler: that blocks the event loop.

```rust include="snippets/run_on_click.rs"
```

## Poll a file without blocking the loop

Some values are only available by reading a file, such as the load average. Use a timer for the schedule and a task for the read, so a slow read does not block drawing. `set_if_changed` notifies only when the value differs.

```rust include="snippets/poll_file.rs"
```

Use it in a view with `text(load)`.

## Show the monitor's name and scale

`per_output` views receive the output's info as a signal that follows changes:

```rust include="snippets/output_label.rs"
```

## Reveal details on hover

Hovering a widget slides extra text in; leaving fades it out. Both directions are interruptible.

```rust include="snippets/hover_reveal.rs"
```

## Volume on the scroll wheel

```rust include="snippets/scroll_volume.rs"
```

## Custom service

See [Writing a service](/services/overview/#writing-a-service) for a complete service that fits `App::service`.
