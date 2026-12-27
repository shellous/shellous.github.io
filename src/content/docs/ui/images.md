---
title: Images
description: Decoding JPEG, PNG and WebP at display size on a worker thread, and uploading the pixels to a GPU texture.
---

An `Image` is a cheap handle to pixels in premultiplied RGBA. The renderer uploads them to a texture the first time the image is drawn, then frees the CPU copy, so a drawn image is held only as a GPU texture. The texture is freed when the last handle is dropped, and one texture serves every surface that shows the image. `Image` is `Send`, so it can be decoded on another thread.

## Loading

| Constructor | |
| --- | --- |
| `Image::open(path)` | Decode a file at full size. |
| `Image::open_scaled(path, target: Size, fit: Fit)` | Decode and downscale to `target` (buffer pixels). |
| `Image::from_bytes(&[u8])` | Decode from memory. |
| `Image::from_bytes_scaled(bytes, target, fit)` | Decode from memory and downscale. |
| `Image::from_rgba(size, Vec<u8>)` | Raw RGBA pixels. |

Formats are JPEG, PNG and WebP, detected from the file contents. EXIF orientation is applied. Each side is limited to 16384 pixels, and a decode is limited to 256 MiB (64 megapixels of RGBA). `width()`, `height()` and `size()` give the decoded size.

**Decode images at the size they are shown.** `open_scaled` reads the header first. A JPEG needed at half its size or less is decoded at reduced IDCT scale (1/2, 1/4 or 1/8), which skips most of the full-size decode, and the remainder is downscaled with area averaging. Images are never scaled up. As RGBA, a 4K wallpaper decoded for a 1080p monitor takes 8 MB instead of 33 MB.

## Showing

```rust
pub fn image<M>(src: impl IntoBind<Option<Image>, M>) -> Element
```

`image(src)` takes an `Option<Image>` (or a signal or closure giving one). Without a size, it takes the image's pixel size. `.fit(..)` picks how it fills its box:

| `Fit` | |
| --- | --- |
| `Fit::Cover` (default) | Fill the box, cropping overflow |
| `Fit::Contain` | Fit inside the box, letterboxed |
| `Fit::Fill` | Stretch to the box |

Images take the box's `radius`, so rounded thumbnails need no mask.

`Image::open` and the other constructors decode on the calling thread. Called in a view, they block every surface until they finish.

## Showing a file

```rust
pub fn image_file<M>(path: impl IntoProp<Option<PathBuf>, M>) -> Element
```

An image view that loads its file in the background. It returns an ordinary image element, styled like `image`: size, `fit`, radius, border.

```rust
use std::path::PathBuf;
use shellous::{image_file, signal};

let wallpaper = signal(Some(PathBuf::from("wall.jpg")));
let view = image_file(wallpaper).size(320, 180).radius(12);
let thumb = image_file(Some(PathBuf::from("a.png"))).size(224, 126);
```

- **At the size it is shown.** It decodes to cover its box in buffer pixels, so it stays sharp at any scale with any `fit`. Without a size, the view takes the image's own size, decoded in full.
- **Only while on screen or near it.** Scrolled far away, the image is freed, and it loads again when it comes back. Views on screen load before views that are only near, even when they come on screen while waiting.
- **Off the loop.** The file is read on the [I/O pool](/reactivity/tasks/#worker-pools) and decoded on the CPU pool, so a slow disk never holds up decoding. Its tasks are cancelled with the view.
- **No flashing.** When `path` changes, the current image stays up until the next one is ready. `None`, or a file that cannot be read or decoded (logged as a warning), shows nothing.

`path` is an `Option<PathBuf>`, a signal or memo of one, or a closure. A long grid of `image_file` thumbnails therefore decodes only what is around the visible rows. The [wallpaper example](/examples/wallpaper/) is built this way.

Each view decodes its own copy: two views of the same file decode it twice.

## Thumbnails of big files

```rust
pub fn thumbnail_file<M>(path: impl IntoProp<Option<PathBuf>, M>) -> Element
```

An `image_file` that goes through the [freedesktop thumbnail cache](https://specifications.freedesktop.org/thumbnail-spec/latest/) (`$XDG_CACHE_HOME/thumbnails`, by default `~/.cache/thumbnails`), the one file managers such as Nautilus, Thunar and Dolphin share. Use it for grids of photos or wallpapers:

```rust
let thumb = thumbnail_file(Some(PathBuf::from("photo.jpg"))).size(224, 126).radius(8);
```

- **The first time** a file is shown, it is decoded as usual, and a thumbnail of it is saved at the smallest of the spec's sizes (128, 256, 512 or 1024 px) that shows it sharply in the view's box.
- **From then on**, and for files a file manager already made thumbnails of, the thumbnail is decoded instead. A 30 MB photo shows in milliseconds rather than the half second or more it takes to read through all of it.
- **Kept fresh.** A thumbnail is valid while the file's modification time is the one it was made from, so an edited file gets a new one.
- **Skipped when it would not help.** Boxes over 1024 px, and files not much bigger than their thumbnail, load like `image_file`. A thumbnail that cannot be saved is logged, not an error.

The cache is also available without views, as `shellous_image::thumbnails::{lookup, create}`. Both block, so call them on a worker.

## Decoding off the loop

For the decoded `Image` itself, to show it in several places or to read its size, decode it on a worker with [`resource`](/reactivity/tasks/#resource). The result arrives as a signal, and the previous image stays up until the new one is ready:

```rust
use shellous::{Fit, Image, Size, image, signal, task::resource};

let path = signal(String::from("wall.jpg"));
// Decodes again whenever `path` changes; shows the last image meanwhile.
let picture = resource(move || path.get(), |path| Image::open_scaled(path, Size::new(320, 180), Fit::Cover).ok());
let view = image(move || picture.get().flatten()).size(320, 180);
```

With [`on_visible`](/ui/input/#visibility) for the size and [`resource_with`](/reactivity/tasks/#resource) for the priority, this is what `image_file` does for you.

For bytes already in memory, such as an image from the [clipboard](/services/clipboard/), decode with `Image::from_bytes_scaled` the same way. The [clipboard example](/examples/clipboard/#thumbnails) does so for its thumbnails.
