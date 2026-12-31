---
title: Input
description: Clicks, mouse buttons, dragging, hover, cursors, keyboard, scrolling, visibility, and scrolling containers.
---

Handlers are attached to elements. Pointer input is routed to the node under the pointer. Keys go to the focused surface's view.

## Clicks and hover

```rust
pub fn on_click(self, f: impl Fn() + 'static) -> Self
pub fn on_hover(self, f: impl Fn(bool) + 'static) -> Self
```

- **`on_click`** is called on a left click: the button pressed and released over the node, without dragging in between. If a child with its own handler took the click, the parent is not called.
- **`on_hover`** is called with `true` when the pointer enters the node and `false` when it leaves. Entering a child keeps the parent hovered.

```rust
use shellous::{Animate, Rgba, motion, rect, signal};

let hovered = signal(false);
rect()
    .size(80, 24)
    .radius(8)
    .background((move || if hovered.get() { Rgba::hex(0x45475aff) } else { Rgba::hex(0x313244ff) }).animate(motion::FAST))
    .on_hover(move |h| hovered.set(h))
    .on_click(move || println!("clicked"));
```

:::note[Changed in 0.5]
`on_click` used to fire when the button went down. It now fires on release, like most toolkits: moving off a button before letting go cancels the click. For something that must react the moment the button goes down, use [`on_press`](#press-drag-and-release).
:::

## Mouse buttons and double clicks

```rust
pub fn on_button(self, f: impl Fn(&ClickEvent) -> bool + 'static) -> Self
```

`on_button` is the full form of `on_click`: it is called for a click with **any** button. Return `true` when the click was used. Otherwise it goes on to the node's parent, then its parent, and so on. So a right click on a pill that only has `on_click` still reaches a tray menu on the row around it.

`ClickEvent { pointer, count }`:
- `pointer.button` is a `MouseButton`: `Left`, `Right`, `Middle`, `Back`, `Forward`, or `Other(code)` with the Linux input event code.
- `pointer.x` and `pointer.y` are relative to the node's top-left corner (as drawn, including `translate_*`).
- `count` is 1 for a single click, 2 for a double click, 3 for a triple click, and so on. Clicks count up when they are on the same node with the same button, at most 400 ms apart and at most 4 px apart.

A node has one click handler: `on_click` and `on_button` replace each other, so use `on_button` when a node needs both left and other clicks.

```rust include="snippets/mouse_buttons.rs"
```

## Press, drag and release

```rust
pub fn on_press(self, f: impl Fn(&PressEvent) -> bool + 'static) -> Self
pub fn on_drag(self, f: impl Fn(&DragEvent) + 'static) -> Self
pub fn on_release(self, f: impl Fn(&PressEvent) + 'static) -> Self
pub fn on_pointer_move(self, f: impl Fn(&PointerMove) + 'static) -> Self
```

When a button goes down, it goes to the deepest node under the pointer that wants it: one whose `on_press` returns `true`, or one with `on_click`, `on_button`, `on_drag` or `on_release`. That node **takes the pointer** until the button comes up. It gets every drag event and the release, even when the pointer is outside it or off the surface.

- **`on_press`** is called when the button goes down. Return `false` to let the press go on to the parent.
- **`on_drag`** is called on every move while the button is held, once the pointer has moved 3 px from where it was pressed (so a shaky click stays a click). `DragEvent { pointer, dx, dy }` gives the node-local position and the movement since the last event. The first event includes those first 3 px, so nothing jumps.
- **`on_release`** is called when the button comes up, wherever the pointer is. It is also called if the compositor ends the grab early (the pointer leaves the surface while the button is held), so a slider never sticks.
- **`on_pointer_move`** is called with the node-local position (`PointerMove { x, y }`) whenever the pointer moves over the node with no button held. Every node under the pointer gets it, deepest first.

One button is followed at a time: other buttons are ignored until the first one is released. While a button is held, hover stays where it was and catches up on release, so dragging across other nodes does not light them up.

```rust include="snippets/slider.rs"
```

## Cursor

```rust
pub fn cursor<M>(self, v: impl IntoBind<CursorShape, M>) -> Self
```

The cursor shown while the pointer is over the node: `Default`, `Pointer` (a hand, for clickable things), `Text`, `Grab`, `Grabbing`, `EwResize`, `NsResize`, `NotAllowed` or `Wait`. Children without a cursor of their own show their parent's. While a button is held, the cursor of the node that took the press stays, wherever the pointer goes.

The cursor is drawn by the compositor through `wp_cursor_shape_v1`, so no cursor theme is loaded. Without that protocol, the cursor is left as it is.

The shape is sent when the pointer moves or a button changes. A cursor bound to a signal (as in the slider above) updates on the next pointer event, not while the pointer is perfectly still.

## Keyboard

```rust
pub fn on_key(self, f: impl Fn(&KeyEvent) -> bool + 'static) -> Self
```

Called with keys typed while the surface has keyboard focus. Focus depends on the surface's [`KeyboardInteractivity`](/concepts/surfaces/#keyboard-interactivity). Return `true` when the key was used: it then goes no further. Keys reach handlers children first, later siblings before earlier ones, and the root last.

Presses, repeats and releases all arrive, and most handlers act on `is_down()` (pressed or repeated) only. Key repeat is done by shellous at the rate and delay the compositor asks for.

```rust
use shellous::{Keysym, row, signal};

let selected = signal(0usize);
let grid = row().on_key(move |key| {
    if !key.is_down() {
        return false;
    }
    match key.keysym {
        Keysym::Left | Keysym::h => selected.update(|i| *i = i.saturating_sub(1)),
        Keysym::Right | Keysym::l => selected.update(|i| *i += 1),
        _ => return false,
    }
    true
});
```

`KeyEvent` has these fields:

| Field | Type | |
| --- | --- | --- |
| `keysym` | `Keysym` | The xkb keysym, such as `Keysym::Return`, `Keysym::a`, `Keysym::Escape` |
| `code` | `u32` | The evdev key code |
| `text` | `Option<String>` | Text the key types, for text input |
| `modifiers` | `Modifiers` | `shift`, `ctrl`, `alt`, `logo`, `caps_lock`, `num_lock` |
| `state` | `KeyState` | `Pressed`, `Repeated` or `Released` |
| `repeats` | `bool` | Whether this key repeats when held |

Without `libxkbcommon` on the system, keys still arrive, with `Keysym::NoSymbol` and no text.

## Scroll wheel and touchpad

```rust
pub fn on_scroll(self, f: impl Fn(&ScrollEvent) -> bool + 'static) -> Self
```

Called when the wheel or touchpad scrolls over the node, before anything inside a scrolling ancestor moves. Return `true` when used. Deeper nodes get it first.

`ScrollEvent { dx, dy, wheel }`: positive `dy` scrolls down and positive `dx` scrolls right. A mouse wheel moves 15 units per notch (`wheel: true`); a touchpad reports logical pixels of finger motion.

```rust include="snippets/scroll_volume.rs"
```

## Scrolling

```rust
pub fn scroll_y(content: impl View) -> Scroll
pub fn scroll_x(content: impl View) -> Scroll
pub fn scroll_xy(content: impl View) -> Scroll
pub fn scroll_into_view<M>(self, when: impl IntoBind<bool, M>) -> Self  // on Element
```

`scroll_y(content)` wraps `content` in a `Scroll`: a box that shows part of it, scrolled vertically by the wheel and touchpad. Changes glide to the new position, and touchpad flings continue with kinetic scrolling. `scroll_x` scrolls sideways (and also takes the vertical wheel), `scroll_xy` both ways. The content is clipped to the box and keeps its natural size on the scrolling axis; on the other axis it is stretched to the box.

A `Scroll` has a box's size, `padding`, `grow`, `align_self`, paint (`background`, `radius`, `border`, `opacity`), translation and `enter`/`exit` looks. Layout and input handlers go on the content.

**Give a scroll box a height** (`fill()`, `pct`, pixels). On the axis it scrolls, its content takes no room, so a long list never makes the box or its parent grow. Nested scroll boxes hand the wheel outward once they reach an end. Scrolling only moves the content's quads: no layout and no reactive work, and content scrolled out of view costs nothing to draw.

```rust include="snippets/scrolling.rs"
```

`scroll_into_view(when)` moves the nearest scroll box whenever `when` turns true. It moves as little as needed and keeps the box's padding as a margin.

To scroll from code, create a `ScrollHandle` (owned like a signal, `Copy`) and give it to one scroll box with `.handle(h)`. `h.to_y(y)` and `h.to_x(x)` glide to an offset in logical pixels from the start, `h.by(dx, dy)` moves relative to where it is heading. Offsets are kept within range.

## Visibility

```rust
pub fn on_visible(self, f: impl Fn(Visible) + 'static) -> Self
```

Called with where the node is relative to what can be seen, after the frame that changed any of its fields, and once after the first frame. `Visible { near, on_screen, size }`:

- `near` is true when the node is on screen or within half the visible area of it. It turns false only past twice that distance, so scrolling back and forth near the edge does not flip it.
- `on_screen` is true when the node is at least partly inside the visible area and the surface. It implies `near`. Use it to load what can be seen before what is only close.
- `size` is the node's size in **buffer pixels** (layout size times surface scale): the size to decode an image at to show it sharply.

The visible area is the clipping or scrolling box around the node, intersected with every clipping box above it and with the surface. Inside a scroll box that is itself scrolled out of view, nothing is on screen.

Each call adds a handler; all of them run, in the order they were added. Watching a view that already watches itself, such as an [`image_file`](/ui/images/#showing-a-file), leaves what it does alone.

This makes it possible to load content only while it is near the visible area, at the size it is shown:

```rust
use shellous::{Size, image, signal};

let wanted = signal(None::<Size>);
// `set_if_changed`: a call for a field this ignores (`on_screen`) leaves
// `wanted`, and whatever follows it, alone.
let thumb = image(None).size(224, 126).on_visible(move |v| {
    wanted.set_if_changed(v.near.then_some(v.size));
});
// A worker decodes the file at `wanted` while it is `Some`, and the
// image is dropped (freeing it) when it turns `None`.
```

For image files, [`image_file`](/ui/images/#showing-a-file) does exactly this, with on-screen views first.
