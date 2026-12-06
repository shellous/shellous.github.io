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

## Decoding off the loop

Decoding is CPU-bound, so do it on a worker with [`resource`](/reactivity/tasks/#resource). The result arrives as a signal, and the previous image stays up until the new one is ready:

```rust
use shellous::{Fit, Image, Size, image, signal, task::resource};

let path = signal(String::from("wall.jpg"));
// Decodes again whenever `path` changes; shows the last image meanwhile.
let picture = resource(move || path.get(), |path| Image::open_scaled(path, Size::new(320, 180), Fit::Cover).ok());
let view = image(move || picture.get().flatten()).size(320, 180);
```

Combined with [`on_visible`](/ui/input/#visibility), a long grid of thumbnails decodes only what is on screen or near it, at its buffer size, and frees what scrolls far away. The [wallpaper example](/examples/wallpaper/) uses this pattern.
