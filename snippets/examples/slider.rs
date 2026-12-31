// docs:start
use shellous::prelude::*;

const WIDTH: f32 = 120.0;

/// A volume slider: press anywhere on the track to jump there, then drag.
fn slider(volume: Signal<f32>) -> Element {
    let set = move |x: f32| volume.set((x / WIDTH).clamp(0.0, 1.0));
    let dragging = signal(false);
    zstack()
        .size(WIDTH, 8)
        .align(Align::Start)
        .radius(4)
        .background(Rgba::hex(0x313244ff))
        .cursor(move || if dragging.get() { CursorShape::Grabbing } else { CursorShape::Grab })
        .on_press(move |e| {
            if e.pointer.button != MouseButton::Left {
                return false;
            }
            dragging.set(true);
            set(e.pointer.x);
            true // take the pointer: drag and release come here, even outside
        })
        .on_drag(move |e| set(e.pointer.x))
        .on_release(move |_| dragging.set(false))
        .child(
            rect()
                .width(move || volume.get() * WIDTH)
                .radius(4)
                .background(Rgba::hex(0x89b4faff)),
        )
}
// docs:end

fn main() {
    let _ = slider(signal(0.5));
}
