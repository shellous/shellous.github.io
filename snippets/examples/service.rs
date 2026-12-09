// docs:start service
use std::path::PathBuf;
use std::time::Duration;

use shellous::calloop::LoopHandle;
use shellous::calloop::timer::{TimeoutAction, Timer};
use shellous::{ReadSignal, Service, Signal, batch, detached, signal};

/// What to watch.
pub struct FileWatch {
    pub path: PathBuf,
    pub every: Duration,
}

/// What the shell keeps.
#[derive(Clone, Copy)]
pub struct File {
    exists: Signal<bool>,
}

impl File {
    pub fn exists(&self) -> ReadSignal<bool> {
        self.exists.read_only()
    }
}

impl Service for FileWatch {
    type Handle = File;
    type Error = shellous::calloop::Error;
    const NAME: &'static str = "file-watch";

    fn start<D: 'static>(self, handle: &LoopHandle<'static, D>) -> Result<File, Self::Error> {
        // State lives as long as the process: owned by no scope, even when
        // the service is started from inside a view.
        let exists = detached(|| signal(self.path.exists()));
        let file = File { exists };

        let (path, every) = (self.path, self.every);
        handle
            .insert_source(Timer::from_duration(every), move |_, _, _| {
                // Write only when the value changed, batched per wakeup.
                batch(|| exists.set_if_changed(path.exists()));
                TimeoutAction::ToDuration(every)
            })
            .map_err(|e| e.error)?;
        Ok(file)
    }
}
// docs:end

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use shellous::{App, Rgba, rect, show};
    let app = App::new()?;
    // docs:start usage
    let file = app.service(FileWatch { path: "/tmp/flag".into(), every: Duration::from_secs(5) })?;
    let dot = show(file.exists(), || rect().size(8, 8).radius(4).background(Rgba::hex(0xa6e3a1ff)));
    // docs:end
    let _ = dot;
    Ok(())
}
