---
title: Clipboard
description: A clipboard history as a signal, recorded through the data-control protocol, and copying an entry back. No daemon, no polling.
---

The clipboard service records what is copied, by any client, and keeps it as a signal, newest first. It can put any entry back on the clipboard. It talks to the compositor directly, through the data-control protocol, on a Wayland connection of its own: no daemon (`wl-paste --watch`, cliphist), no polling. The compositor announces every new clipboard, and the data is read through a pipe as it arrives, without blocking the loop.

It needs the `clipboard` feature, which is on by default.

```rust
use shellous::{App, ClipboardService, text};

let app = App::new()?;
let clipboard = app.service(ClipboardService::default())?;
let latest = text(move || {
    clipboard.history().with(|h| h.first().and_then(|e| e.text()).unwrap_or("").to_owned())
});
```

**Compositor support.** `ext-data-control-v1` is used where the compositor has it, and `zwlr_data_control_manager_v1` otherwise: Hyprland, Sway, niri, river, labwc, Wayfire and other wlroots-based compositors. Without either, starting the service returns `ClipboardError::Unsupported`; make it optional as with any [service](/services/overview/#using-a-service).

## Handle

```rust
impl Clipboard {
    pub fn history(&self) -> ReadSignal<Vec<Entry>>;
    pub fn copy(&self, id: EntryId);
    pub fn remove(&self, id: EntryId);
    pub fn clear(&self);
}
```

| | |
| --- | --- |
| `history()` | Everything recorded, newest first. Changes when something is copied (by any client), and on `copy`, `remove` and `clear`. |
| `copy(id)` | Puts the entry back on the clipboard, ready to paste, and moves it to the top. Nothing happens if it is gone. |
| `remove(id)` | Forgets the entry. What is on the clipboard stays there. |
| `clear()` | Forgets every entry. What is on the clipboard stays there. |

`Clipboard` is `Copy`, so closures can capture it freely.

## Entries

The entry types are in the `clipboard` module:

```rust
use shellous::clipboard::{Content, Entry, EntryId};

impl Entry {
    pub fn id(&self) -> EntryId;
    pub fn content(&self) -> &Content;
    pub fn text(&self) -> Option<&str>;
}

pub enum Content {
    Text(Arc<str>),
    Image { mime: Arc<str>, bytes: Arc<[u8]> },
}
```

An entry's id and content never change; only its place in the list does. That makes the id a good key for [`each`](/ui/dynamic/#each): rows keep their nodes while entries move. The content is shared (`Arc`), so cloning an entry or the whole list is cheap. `Content` also has `text()`, `image()`, `mime()` and `len()` (in bytes).

Image bytes are kept as copied (PNG, JPEG or WebP), not decoded. Decode them for display with `Image::from_bytes_scaled` in a [`resource`](/reactivity/tasks/#resource), at the size shown, as the [example](/examples/clipboard/#thumbnails) does.

## What is recorded

- **Text**, as UTF-8 (invalid bytes are replaced), and **images** (PNG, JPEG, WebP). When a copy offers both, as a browser copying an image does, the image is recorded. Copies offering neither, such as files only, are skipped, as is text that is only whitespace.
- **Not secrets.** Password managers (KeePassXC, KDE's) mark what they copy with `x-kde-passwordManagerHint`, and such copies are skipped.
- **Not its own copies.** What `copy` puts on the clipboard carries a marker type, so it is not recorded a second time.
- **The same content twice** is one entry, moved to the top, keeping its id.
- **Within limits**: 50 entries and 64 MiB in all by default, dropping the oldest first (the newest always stays). A single copy over 16 MiB is skipped.
- **In memory only.** Nothing is written to disk; the history ends with the process.

Only the clipboard is recorded, not the primary selection (the highlighted text pasted with a middle click).

## Configuration

```rust
ClipboardService::default()
    .max_entries(100)                 // default 50, at least 1
    .max_entry_bytes(4 << 20)         // biggest copy recorded; default 16 MiB
    .max_total_bytes(32 << 20)        // all entries together; default 64 MiB
    .images(false);                   // text only; default true
```

With images off, an image copied together with a text version records the text.

## Implementation

- The service opens its own Wayland connection, so it needs nothing from the shell's surfaces and works the same in any calloop program. Its socket is one more source in the loop.
- On a new clipboard, it picks the type to read (an image if offered and enabled, else the best text type, including the X11 names that Xwayland clients offer), opens a pipe and asks the owner to write into it.
- Every transfer is non-blocking: data is read or written in 64 KiB pieces whenever the pipe is ready, stops at the size limit, and gives up after 5 seconds. A slow, hung or hostile client cannot stall the shell. A copy that finishes reading late still lands in its place by the time it was copied.
- For `copy`, the service becomes the clipboard's owner and writes the entry's bytes to each client that pastes, the same way.
- As usual on Wayland, the clipboard belongs to the client that set it: when that client exits, the clipboard empties. The history keeps the entry, and `copy` puts it back. The service does not take over the clipboard on its own, which would also undo password managers clearing it.

## Example: a history popup

[`examples/clipboard.rs`](/examples/clipboard/) shows the history in a popup bound to a key, with keyboard navigation, image thumbnails and Enter to copy.
