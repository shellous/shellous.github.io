---
title: Text and images
description: Fonts, shaping and the glyph atlas; image decoding, scaling and memory.
---

## Text

`shellous-text` is built on [`swash`](https://docs.rs/swash), a pure-Rust font engine.

- **Fonts you load.** There is no system font lookup. `Font` is a cheap `Rc` handle; loading only checks the font's table directory, and glyphs are parsed when first used. The default font is per thread.
- **Shaping.** Each line is shaped with the font's kerning (`kern` and GPOS) and standard ligatures. `\n` starts a new line; there is no wrapping. Glyphs are positioned in buffer pixels, and the measured size is reported in logical pixels.
- **Atlas.** Glyphs are rasterized as 8-bit coverage, unhinted, into one shared 1024×1024 atlas per thread with shelf packing and 1 px padding. The cache is keyed by font, glyph and pixel size. When the atlas fills up, it is reset and refilled with what is on screen.

A loaded font's bytes stay in memory while the `Font` is alive, so in a small shell the font file can be a large part of the footprint. A font covering only the scripts you show keeps it small. The examples use Violet Sans Regular (43 KB).

## Images

`shellous-image` decodes files into premultiplied RGBA at the size they are shown and hands the pixels to the renderer.

- **Decode at display size.** `Image::open_scaled(path, size, fit)` reads the header first, so sizes are checked before any pixels are allocated. Then each format takes its cheapest way down:
  - **JPEG** needed at half its size or less is decoded at reduced IDCT scale (1/2, 1/4 or 1/8) by `jpeg-decoder`, so a thumbnail of an 18 MP photo decodes about 0.3 MP instead of 18.
  - **PNG** is scaled row by row as it decodes, so the full-size image is never held: a 24 MP PNG shown as a thumbnail needs a few hundred KB instead of 96 MB.
  - **WebP**, interlaced PNG and CMYK JPEG are decoded at full size, then scaled down.
- **One downscaler.** All formats scale the same way: each output pixel is the exact mean of the source area it covers, computed one source row at a time in integer math. No format aliases or comes out softer than another, and an 18 MP photo scales to a thumbnail in about 20 ms (release build).
- **EXIF orientation** is applied after scaling, where turning the image is cheaper.
- **Thumbnail cache.** [`thumbnail_file`](/ui/images/#thumbnails-of-big-files) reads and writes the freedesktop thumbnail cache (`shellous_image::thumbnails`), so big files are decoded in full only once.
- **Limits:** 16384 px per side and 256 MiB per decode.
- **GPU upload.** An `Image` is a handle into a registry. The renderer uploads the pixels the first time the image is drawn, then frees the CPU copy. When the last handle is dropped, the texture is freed on the next draw.
- **Off the loop.** The crate starts no threads. [`image_file`](/ui/images/#showing-a-file) reads files on the I/O pool and decodes them on the CPU pool of [`shellous::task`](/reactivity/tasks/); `resource`, `spawn_io` and `spawn_blocking` do the same for other uses. `Image` is `Send`.

Together, a shown wallpaper is held as a texture at its monitor's resolution, with no CPU copy kept by shellous: a 4K file on a 1080p screen takes 8 MB of texture memory instead of 33 MB. A thumbnail grid of `thumbnail_file` views decodes only what is near the screen, on-screen thumbnails first, and after the first run mostly from the cache.

Without the `decode` feature of `shellous-image` (the facade always enables it), images come from raw pixels only (`Image::from_rgba`).
