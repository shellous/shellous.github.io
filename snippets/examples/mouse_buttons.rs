fn main() {
    // docs:start
    use shellous::{MouseButton, row, signal, text};

    let muted = signal(false);
    let maximized = signal(false);
    let widget = row()
        .on_button(move |e| match e.pointer.button {
            MouseButton::Middle => {
                muted.toggle();
                true
            }
            MouseButton::Left if e.count == 2 => {
                maximized.toggle();
                true
            }
            // Anything else goes on to the parent.
            _ => false,
        })
        .child(text(move || if muted.get() { "muted" } else { "volume" }));
    // docs:end
    let _ = widget;
}
