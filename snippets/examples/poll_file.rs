// docs:start
use std::time::Duration;

use shellous::{ReadSignal, Signal, interval, signal, spawn_blocking};

fn read_load(load: Signal<String>) {
    spawn_blocking(
        || std::fs::read_to_string("/proc/loadavg").ok().and_then(|s| s.split_whitespace().next().map(str::to_owned)),
        move |value| {
            if let Some(value) = value {
                load.set_if_changed(value);
            }
        },
    );
}

/// Call after `App::new`: timers run on the app's loop.
fn load_average() -> ReadSignal<String> {
    let load = signal(String::new());
    read_load(load); // now, then every 5 s
    interval(Duration::from_secs(5), move || read_load(load));
    load.read_only()
}
// docs:end

fn main() -> Result<(), shellous::Error> {
    let _app = shellous::App::new()?;
    let load = load_average();
    let _ = shellous::text(load);
    Ok(())
}
