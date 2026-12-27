---
title: "Example: wallpapers"
description: A walk through examples/wallpaper.rs, with a wallpaper on every monitor and a keyboard-driven thumbnail picker.
---

`examples/wallpaper.rs` shows a wallpaper from `~/wallpapers` on every monitor, plus a picker with a scrolling thumbnail grid to change it. It demonstrates `surface_when`, actions, keyboard navigation and `image_file`, which decodes every image in the background at the size it is shown.

```sh
cargo run --example wallpaper
```

The shell does not choose keys or watch global input. Bind a key to its `wallpapers` action:

```text
Hyprland   hl.bind("SUPER + W", hl.dsp.global("wallpaper:wallpapers"))
any        bind the key to run `shellous msg wallpapers`
```

In the picker, arrows or `h/j/k/l` move the selection, `Home`/`End` (`g`/`G`) jump to the ends, `Enter` or a click applies, and `Escape`, `q` or the key again closes. Scripts can switch without the picker with `shellous msg wallpapers next` (or `prev`). The choice is kept in `$XDG_STATE_HOME/shellous/wallpaper`.

## `main`

```rust include="examples/wallpaper.rs" from="App::new()?"
```

- `current: Signal<Option<PathBuf>>` and `picker_open: Signal<bool>` are created in `main`, so they survive the picker closing.
- The picker exists **only while open**. `surface_when` builds it on open and destroys the view, the surface and its GPU buffer on close.
- The action toggles the picker, or steps through wallpapers when given `next` or `prev`.

## Wallpaper

```rust include="examples/wallpaper.rs" item="fn wallpaper"
```

- [`image_file`](/ui/images/#showing-a-file) follows `current`. It reads and decodes the file in the background at the surface's size **in buffer pixels**, scale and rotation included, and again whenever the path or the size changes. The previous wallpaper stays up until the next is ready.
- A 4K file on a 1080p monitor is decoded directly to 1080p: 8 MB of RGBA instead of 33 MB, and the CPU copy is freed once it is uploaded.
- The black background makes the root opaque, so the compositor can skip what is behind it.

## Picker

The picker builds a header and puts the grid of rows in a scroll box that fills the rest of the panel:

```rust include="examples/wallpaper.rs" from="let rows: Vec<_> = rows.collect();" to=".child(scroll_y("
```

Its root handles the keyboard. Since the surface has `KeyboardInteractivity::Exclusive`, every key comes here while the picker is open:

```rust include="examples/wallpaper.rs" from="match key.keysym {"
```

The view closes its own surface by writing `open.set(false)`. The change applies after the handler returns.

## Thumbnails

```rust include="examples/wallpaper.rs" item="fn cell"
```

Each thumbnail is a [`thumbnail_file`](/ui/images/#thumbnails-of-big-files): after the first time, it loads from the shared thumbnail cache, so even big photos show at once. Like `image_file`, it decodes only while it is on screen or near it, at its buffer size, with the cells on screen ahead of the ones only near. Scrolled far away, the image is dropped, freeing its texture. `scroll_into_view(is_selected)` keeps the keyboard selection visible.

The outline is a tweened border (`.border(outline.tween(120), outline_color.tween(120))`), and the wallpaper in use gets a green dot.

## Full source

<details>
<summary><code>examples/wallpaper.rs</code></summary>

```rust include="examples/wallpaper.rs"
```

</details>
