---
title: "Example: clipboard history"
description: A walk through examples/clipboard.rs, a popup listing what was copied, text and images, to copy something again.
---

`examples/clipboard.rs` records what is copied with the [clipboard service](/services/clipboard/) and shows the history in a popup, newest first: text as one line, images as thumbnails. It demonstrates a service handle in views, `surface_when`, a keyed `each` over a changing list, keyboard navigation and decoding images from memory in the background.

```sh
cargo run --example clipboard
```

The shell does not choose keys or watch global input. Bind a key to its `clipboard` action:

```text
Hyprland   hl.bind("SUPER + V", hl.dsp.global("clipboard:clipboard"))
any        bind the key to run `shellous msg clipboard`
```

In the popup, arrows or `j`/`k` move the selection, `Home`/`End` (`g`/`G`) jump to the ends, `Enter` or a click copies the entry and closes, `Delete` (or `x`) forgets the selected entry, and `Escape`, `q` or the key again closes. Paste as usual afterwards. `shellous msg clipboard clear` forgets everything.

## `main`

```rust include="examples/clipboard.rs" from="let mut app = App::new()?;"
```

- The service starts with the app and records from then on, whether the popup is open or not. Its handle, `clipboard`, is `Copy`, so the popup and the action both capture it.
- The popup exists **only while open**: `surface_when` builds it on open and destroys the view, the surface and its GPU buffer on close.
- With no anchor the layer surface is centred, and with no output it opens on the focused monitor. `KeyboardInteractivity::Exclusive` sends every key to it while open.

## Popup

```rust include="examples/clipboard.rs" item="fn popup"
```

- The rows are a keyed `each` over `history`, keyed by entry id. When something is copied, the new row is built and the others keep their nodes; when an entry moves to the top, its row moves with it.
- `selected` is an index. An effect keeps it on an entry when entries go away (`Delete`, or the oldest dropped at the limit).
- The key handler reads with `get_untracked`: it runs on input, not in a reactive scope.
- Copying writes `open.set(false)` after `clipboard.copy(id)`: the popup closes and the entry is on the clipboard, ready to paste into the window that gets the focus back.

## Rows

```rust include="examples/clipboard.rs" item="fn row_view"
```

- An entry's content never changes, so it is read once, untracked. Only the row's place is reactive: `index` is a memo of its position, and `is_selected` a memo over that and `selected`, so moving the selection updates only the two rows whose state flips.
- The highlight is a tweened background, with an accent border on the selected row. `scroll_into_view(is_selected)` keeps the keyboard selection visible.

## Thumbnails

```rust include="examples/clipboard.rs" item="fn thumbnail"
```

Image entries hold the bytes as copied. `on_visible` reports the thumbnail's size in buffer pixels while it is near the visible rows, and `resource` decodes the bytes on a worker at that size whenever it changes. Scrolled far away, `wanted` becomes `None`, the image is dropped and its texture freed. This is what [`image_file`](/ui/images/#showing-a-file) does for files, written out for bytes in memory.

## Full source

<details>
<summary><code>examples/clipboard.rs</code></summary>

```rust include="examples/clipboard.rs"
```

</details>
