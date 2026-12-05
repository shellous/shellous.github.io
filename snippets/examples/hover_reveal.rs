// docs:start
use shellous::{Align, look, motion, row, show, signal, text};

fn battery_label(percent: shellous::ReadSignal<u8>) -> shellous::Element {
    let hovered = signal(false);
    row()
        .gap(6)
        .align(Align::Center)
        .on_hover(move |h| hovered.set(h))
        .child(text(move || format!("{}%", percent.get())))
        .child(show(hovered, || {
            text("on battery")
                .font_size(11)
                .enter(look().opacity(0.0).translate_x(-6.0), motion::NORMAL)
                .exit(look().opacity(0.0), motion::FAST)
        }))
}
// docs:end

fn main() {
    let _ = battery_label(shellous::signal(5u8).read_only());
}
