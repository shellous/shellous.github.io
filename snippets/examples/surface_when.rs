fn main() -> Result<(), shellous::Error> {
    // docs:start
    use shellous::{App, KeyboardInteractivity, Keysym, Layer, LayerConfig, Rgba, Size, rect, signal};

    let open = signal(false);
    App::new()?
        .surface_when(
            open,
            || {
                // No anchor: centred. A layer surface needs a size unless anchored on both sides.
                LayerConfig::builder("popup")
                    .layer(Layer::Overlay)
                    .size(Size::new(400, 300))
                    .keyboard_interactivity(KeyboardInteractivity::Exclusive)
            },
            move || {
                rect().size(400, 300).background(Rgba::hex(0x1e1e2eff)).on_key(move |key| {
                    let close = key.is_down() && key.keysym == Keysym::Escape;
                    if close {
                        open.set(false);
                    }
                    close
                })
            },
        )
        .action("popup", "Open or close the popup", move |_| open.update(|o| *o = !*o))
        .run()?;
    // docs:end
    Ok(())
}
