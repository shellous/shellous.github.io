use std::error::Error;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use shellous::calloop::timer::{TimeoutAction, Timer};
use shellous::{
    Align, Animate, App, Font, Layer, LayerAnchor, LayerConfig, Rgba, Size, motion, rect, row,
    set_default_font, signal, spacer, text,
};

// docs:start font
static FONT: &[u8] = include_bytes!("../assets/VioletSans-Regular.otf");
// docs:end

const BASE: Rgba = Rgba::hex(0x1e1e2eff);
const TEXT: Rgba = Rgba::hex(0xcdd6f4ff);
const ACCENT: Rgba = Rgba::hex(0x89b4faff);

/// `HH:MM` (UTC, to stay dependency-free) and the time until the next minute.
fn clock_now() -> (String, Duration) {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let (h, m) = ((secs / 3600) % 24, (secs / 60) % 60);
    (format!("{h:02}:{m:02}"), Duration::from_secs(60 - secs % 60))
}

fn main() -> Result<(), Box<dyn Error>> {
    shellous::logging::init();
    set_default_font(Font::from_static(FONT)?);

    let (now, until_next) = clock_now();
    let clock = signal(now);

    let app = App::new()?.per_output(
        // One layer surface per monitor, glued to the top edge.
        |_output| {
            LayerConfig::builder("my-bar")
                .layer(Layer::Top)
                .anchor(LayerAnchor::HORIZONTAL | LayerAnchor::TOP)
                .size(Size::new(0, 32))
                .exclusive_zone(32)
        },
        // The view: built once per monitor.
        move |_output| {
            let hovered = signal(false);
            row()
                .padding((12, 0))
                .gap(12)
                .align(Align::Center)
                .background(BASE)
                .child(text("my-bar").font_size(13).color(TEXT))
                .child(spacer())
                .child(text(clock).font_size(13).color(TEXT))
                .child(
                    rect()
                        .size((move || if hovered.get() { 36 } else { 20 }).spring(), 20)
                        .radius(10)
                        .background((move || if hovered.get() { ACCENT } else { TEXT }).animate(motion::FAST))
                        .on_hover(move |h| hovered.set(h)),
                )
        },
    );

    // Wakes once a minute, on the minute: no polling.
    app.insert_source(Timer::from_duration(until_next), move |_, _, _, _| {
        let (now, until_next) = clock_now();
        clock.set(now);
        TimeoutAction::ToDuration(until_next)
    })?;

    app.run()?;
    Ok(())
}
