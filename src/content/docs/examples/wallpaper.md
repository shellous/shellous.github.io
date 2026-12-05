---
title: "Example: wallpapers"
description: A walk through examples/wallpaper.rs, with a wallpaper on every monitor and a keyboard-driven thumbnail picker.
---

`examples/wallpaper.rs` shows a wallpaper from `~/wallpapers` on every monitor, plus a picker with a scrolling thumbnail grid to change it. It demonstrates `surface_when`, actions, keyboard navigation, `resource` and `on_visible`, with careful memory use.

```sh
cargo run --example wallpaper
```

The shell picks no key and never watches global input. Bind a key to its `wallpapers` action:

```text
Hyprland   hl.bind("SUPER + W", hl.dsp.global("wallpaper:wallpapers"))
any        bind the key to run `shellous msg wallpapers`
```

In the picker, arrows or `h/j/k/l` move the selection, `Home`/`End` (`g`/`G`) jump to the ends, `Enter` or a click applies, and `Escape`, `q` or the key again closes. Scripts can switch without the picker with `shellous msg wallpapers next` (or `prev`). The choice is kept in `$XDG_STATE_HOME/shellous/wallpaper`.

## `main`: two surface sets and an action

```rust include="examples/wallpaper.rs" from="App::new()?"
```

- `current: Signal<Option<PathBuf>>` and `picker_open: Signal<bool>` are created in `main`, so they survive the picker closing.
- The picker exists **only while open**. `surface_when` builds it on open and destroys the view, the surface and its GPU buffer on close.
- The action toggles the picker, or steps through wallpapers when given `next` or `prev`.

## The wallpaper: decoded at the monitor's resolution

```rust include="examples/wallpaper.rs" item="fn wallpaper"
```

- `on_visible` reports the surface's size **in buffer pixels**, with scale and rotation included.
- [`resource`](/reactivity/tasks/#resource) decodes on a worker whenever the path or the size changes. The previous wallpaper stays up until the next is ready.
- A 4K file on a 1080p monitor is decoded straight to 1080p: 8 MB instead of 33 MB, and nothing stays in RAM once it is uploaded.
- The black background makes the root opaque, so the compositor can skip what is behind it.

## The picker: keys, scrolling, selection

The picker builds a header and a grid of rows inside a scrolling column:

```rust include="examples/wallpaper.rs" from=".scroll_y(offset)" to=".scroll_y(offset)"
```

Its root handles the keyboard. Since the surface has `KeyboardInteractivity::Exclusive`, every key comes here while the picker is open:

```rust include="examples/wallpaper.rs" from="match key.keysym {"
```

The view closes its own surface by writing `open.set(false)`. The change applies after the handler returns.

## Thumbnails: only what can be seen

```rust include="examples/wallpaper.rs" item="fn cell"
```

Each cell decodes its thumbnail only while it is on screen or near it (`v.near`), at the exact size it is shown. Scrolled far away, `wanted` turns `None`: the resource yields `None` and the image is dropped, freeing its texture. `scroll_into_view(is_selected)` keeps the keyboard selection visible.

The outline is a tweened border (`.border(outline.tween(120), outline_color.tween(120))`), and the wallpaper in use gets a green dot.

## Full source

<details>
<summary><code>examples/wallpaper.rs</code></summary>

```rust include="examples/wallpaper.rs"
```

</details>
