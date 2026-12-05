---
title: Actions
description: Named actions a running shell offers to the outside world. Users bind keys to them in their compositor's config.
---

A shell never watches global input and never picks a key. Instead it offers **actions** by name, such as `wallpapers` or `launcher`. Users bind keys to them in their compositor's own config, which works on every compositor.

```rust
use shellous::{App, signal};

let launcher = signal(false);
App::new()?
    .action("launcher", "Open or close the launcher", move |_| launcher.update(|open| *open = !*open))
    .run()?;
```

## `App::action`

```rust
pub fn action(self, name: &str, description: &str, f: impl FnMut(&[String]) + 'static) -> Self
```

Offers an action: `f` runs when it is triggered, with the arguments given. Signal writes in `f` are batched, and opening or closing a [`surface_when`](/concepts/app/#surface_when) surface from it works as it does from a handler.

Actions are reached two ways:

- **On every compositor**, through the [`shellous` command](/ipc/cli/). `shellous msg launcher` runs `launcher` in each running shell that offers it, and `shellous msg volume up` passes `["up"]`.
- **Where the compositor has global shortcuts** (Hyprland, with the `hyprland` feature), each action is also registered as one, named `<app-id>:<action>` and described by `description`. No process is started per key press. Pressing runs `f` with no arguments; releasing does nothing.

Names are 1–64 characters from `A-Z a-z 0-9 . _ -`, starting with a letter or digit. `action` **panics** if a name is invalid or added twice. Newlines and tabs in descriptions are replaced by spaces.

## Arguments

Arguments after the action name are passed to `f` as strings, so one action can do several things:

```rust
.action("wallpapers", "Open or close the wallpaper picker", move |args| {
    match args.first().map(String::as_str) {
        Some("next") => step(current, 1),
        Some("prev") => step(current, -1),
        _ => picker_open.update(|open| *open = !*open),
    }
})
```

```sh
shellous msg wallpapers        # toggle the picker
shellous msg wallpapers next   # next wallpaper, no picker
```

## The app id

```rust
pub fn app_id(self, app_id: impl Into<String>) -> Self
```

Names the shell for `shellous msg -i <app-id>` and for Hyprland's `<app-id>:<action>`. It defaults to the executable's name (or `shellous` if that is not a valid name). It follows the same naming rules as actions, and `app_id` panics on an invalid one.

Two running shells cannot share an app id. The second one logs a warning and offers no actions: no socket and no global shortcuts. This also tells you whether a shell of that name is already running.

## Binding keys

```text
# Hyprland (hyprland.conf)      bind = SUPER, W, exec, shellous msg wallpapers
# Hyprland (Lua config)         hl.bind("SUPER + W", hl.dsp.exec_cmd("shellous msg wallpapers"))
# Hyprland, global shortcut     bind = SUPER, W, global, wallpaper:wallpapers
# Sway, river                   bindsym $mod+w exec shellous msg wallpapers
# niri                          Mod+W { spawn "shellous" "msg" "wallpapers"; }
```

On Hyprland, the `global` form calls into the running shell directly, with no process started per press.

## How it works

`App::run` binds a Unix socket at `$XDG_RUNTIME_DIR/shellous/<WAYLAND_DISPLAY>/<app-id>.sock`, but only if at least one action exists. A key bound in a compositor reaches the shells of that compositor session only. See [Protocol](/ipc/protocol/) for the wire format.
