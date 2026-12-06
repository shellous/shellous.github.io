---
title: Styling
description: Colors, backgrounds, corner radii, borders, transforms, fillets and fonts.
---

## Colors

`Rgba` is a color with straight (not premultiplied) alpha and sRGB-encoded channels. Blending happens in sRGB space.

```rust
use shellous::Rgba;

const BASE: Rgba = Rgba::hex(0x1e1e2eff);        // 0xRRGGBBAA, usable in const
const DIM: Rgba = BASE.with_alpha(0.8);
let mid = Rgba::new(0.5, 0.5, 0.5, 1.0);       // channels 0.0..=1.0
let blend = Rgba::BLACK.lerp(Rgba::WHITE, 0.25);
```

`Rgba::TRANSPARENT`, `Rgba::BLACK` and `Rgba::WHITE` are predefined.

## Paint props

| Setter | Type | Notes |
| --- | --- | --- |
| `background(..)` | `Rgba` | Fills the box (and paints a `fillet`). |
| `radius(..)` | `Corners` | One number for all corners, `(top_left, top_right, bottom_right, bottom_left)`, or a `Corners`. Each is clamped to half the shorter side. |
| `border_width(..)` | `f32` | Drawn inside the box. |
| `border_color(..)` | `Rgba` | |
| `border(width, color)` | | Both at once. |
| `opacity(..)` | `f32` | `0.0..=1.0`, for this node and its children. |
| `translate_x(..)`, `translate_y(..)` | `f32` | Offset after layout. Siblings do not move. |

Paint and transform changes patch only the node's quads (and its children's, for `opacity` and `translate_*`) without a layout pass, which makes them the cheapest props to change or [animate](/animation/transitions/).

```rust
use shellous::{Corners, Rgba, rect};

rect()
    .size(120, 32)
    .background(Rgba::hex(0x1e1e2eff))
    .radius(Corners::bottom(14.0))          // round bottom corners only
    .border(1.5, Rgba::hex(0x45475aff));
```

`Corners` has constructors for common shapes: `Corners::all(r)`, `top(r)`, `bottom(r)`, `left(r)`, `right(r)`, `top_left(r)`, `top_right(r)`, `bottom_right(r)`, `bottom_left(r)` and `new(tl, tr, br, bl)`.

Every rounded rectangle is drawn from its signed distance in the fragment shader, with one radius per corner. Edges are anti-aliased at the buffer's resolution, including fractional scales, without tessellation.

## Fillets

`fillet(corner, radius)` is a `radius`-sized square, filled except for a quarter circle. Placed against a panel, it continues the panel's edge into the next one with a concave curve, for example where a bar panel meets the screen's top edge:

```rust
use shellous::{Align, Corner, Corners, Rgba, fillet, row};

let bg = Rgba::hex(0x1e1e2eff);
// A panel with a round bottom-right corner whose top edge continues to the right in a curve.
row()
    .align(Align::Start)
    .child(row().size(120, 32).background(bg).radius(Corners::bottom_right(14.0)))
    .child(fillet(Corner::TopLeft, 14).background(bg));
```

`Corner` is `TopLeft`, `TopRight`, `BottomRight` or `BottomLeft`: the corner that is filled.

## Text

| Setter | Notes |
| --- | --- |
| `font(&Font)` | Font for this text. Without one, the thread's default font is used. Not reactive. |
| `font_size(..)` | Logical pixels, default 14. A change relayouts. |
| `color(..)` | Default white. A change only repaints. |

Text is shaped with the font's kerning (`kern` and GPOS) and standard ligatures. `\n` starts a new line; there is no automatic wrapping.

## Fonts

shellous does **not look up system fonts**. You load font files or bytes yourself, so startup does no font discovery and the font drawn is the one you loaded. Fonts are parsed lazily: loading only checks the font's table directory.

```rust
use shellous::{Font, set_default_font, text};

// Built into the binary.
static UI_FONT: &[u8] = include_bytes!("../assets/VioletSans-Regular.otf");
set_default_font(Font::from_static(UI_FONT)?);

// Or loaded at runtime.
let mono = Font::from_path("/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf")?;
let code = text("fn main()").font(&mono);
```

| Constructor | Source |
| --- | --- |
| `Font::from_static(&'static [u8])` | `include_bytes!`, no copy |
| `Font::from_bytes(impl Into<Vec<u8>>)` | Owned bytes |
| `Font::from_path(impl AsRef<Path>)` | A file |

All three return `Result<Font, FontError>` (`Io` or `Parse`). Only face index 0 of a collection is used. `set_default_font` applies **per thread**; shells run their UI on one thread, so call it once at the start of `main`. Text without any font is not drawn, and a warning is logged.

:::tip[Memory]
A loaded font's bytes stay in memory while the `Font` is alive, so in a small shell the font file can be a large part of the footprint. A font covering only the scripts you show keeps it small: the examples use Violet Sans Regular, which is 43 KB.
:::
