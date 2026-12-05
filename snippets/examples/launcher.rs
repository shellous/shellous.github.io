use shellous::{
    App, KeyboardInteractivity, Keysym, Layer, LayerConfig, Rgba, Size, column, each, fill, memo, signal, text,
};

fn main() -> Result<(), shellous::Error> {
    let open = signal(false);
    let apps = ["firefox", "foot", "nautilus", "pavucontrol"];

    App::new()?
        .surface_when(
            open,
            || {
                LayerConfig::builder("launcher")
                    .layer(Layer::Overlay)
                    .size(Size::new(480, 320))
                    .keyboard_interactivity(KeyboardInteractivity::Exclusive)
            },
            move || {
                // Created on every open, gone on close: each open starts empty.
                let query = signal(String::new());
                let matches = memo(move || {
                    query.with(|q| apps.iter().filter(|a| a.contains(q.as_str())).map(|a| a.to_string()).collect::<Vec<_>>())
                });
                column()
                    .padding(16)
                    .gap(8)
                    .background(Rgba::hex(0x1e1e2eff))
                    .radius(16)
                    .on_key(move |key| {
                        if !key.is_down() {
                            return false;
                        }
                        match key.keysym {
                            Keysym::Escape => open.set(false),
                            Keysym::BackSpace => query.update(|q| {
                                q.pop();
                            }),
                            Keysym::Return => {
                                if let Some(app) = matches.with_untracked(|m| m.first().cloned()) {
                                    let _ = std::process::Command::new(app).spawn();
                                }
                                open.set(false);
                            }
                            _ => match &key.text {
                                Some(t) => query.update(|q| q.push_str(t)),
                                None => return false,
                            },
                        }
                        true
                    })
                    .child(text(move || format!("> {}", query.get())).font_size(18))
                    .child(
                        column()
                            .height(fill())
                            .gap(4)
                            .child(each(matches, |name| name.clone(), |name| text(move || name.get()).font_size(14))),
                    )
            },
        )
        .action("launcher", "Open or close the launcher", move |_| open.update(|o| *o = !*o))
        .run()?;
    Ok(())
}
