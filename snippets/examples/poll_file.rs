// docs:start
use std::time::Duration;

use shellous::calloop::timer::{TimeoutAction, Timer};
use shellous::{App, ReadSignal, signal, spawn_blocking};

fn load_average(app: &App) -> Result<ReadSignal<String>, shellous::Error> {
    let load = signal(String::new());
    app.insert_source(Timer::immediate(), move |_, _, _, _| {
        spawn_blocking(
            || std::fs::read_to_string("/proc/loadavg").ok().and_then(|s| s.split_whitespace().next().map(str::to_owned)),
            move |value| {
                if let Some(value) = value {
                    load.set_if_changed(value);
                }
            },
        );
        TimeoutAction::ToDuration(Duration::from_secs(5))
    })?;
    Ok(load.read_only())
}
// docs:end

fn main() -> Result<(), shellous::Error> {
    let app = App::new()?;
    let load = load_average(&app)?;
    let _ = shellous::text(load);
    Ok(())
}
