// docs:start
use shellous::{OutputInfo, ReadSignal, View, row, text};

fn output_label(output: ReadSignal<OutputInfo>) -> impl View {
    row().child(text(move || {
        output.with(|o| format!("{} @{}x", o.name.as_deref().unwrap_or("?"), o.scale))
    }))
}
// docs:end

fn main() {
    let _ = output_label;
}
