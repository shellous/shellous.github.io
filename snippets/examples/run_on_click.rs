// docs:start
use shellous::{Rgba, rect, text};

fn terminal_button() -> shellous::Element {
    rect()
        .padding((10, 4))
        .radius(8)
        .background(Rgba::hex(0x313244ff))
        .on_click(|| {
            if let Err(error) = std::process::Command::new("foot").spawn() {
                eprintln!("cannot start the terminal: {error}");
            }
        })
        .child(text("terminal").font_size(12))
}
// docs:end

fn main() {
    let _ = terminal_button();
}
