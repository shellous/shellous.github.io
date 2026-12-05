fn main() {
    // docs:start
    use shellous::{row, signal, text};

    let volume = signal(50i32);
    let widget = row()
        .on_scroll(move |s| {
            volume.update(|v| *v = (*v - s.dy.signum() as i32 * 5).clamp(0, 100));
            true
        })
        .child(text(move || format!("{}%", volume.get())));
    // docs:end
    let _ = widget;
}
