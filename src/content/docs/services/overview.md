---
title: Services
description: Watch part of the system and show it to the shell as signals, with no threads and no polling.
---

A **service** watches a part of the system (the compositor, the battery, audio, the network) and shows it to the shell as signals. shellous ships two: the [compositor service](/services/compositor/) and the [battery service](/services/battery/). Writing your own is a small trait.

## Using a service

```rust
use shellous::{App, BatteryService, CompositorService, text};

let mut app = App::new()?;
let wm = app.service(CompositorService)?;
let battery = app.service(BatteryService::default())?;

let title = move || wm.active_window().with(|w| w.as_ref().map(|w| w.title.clone()).unwrap_or_default());
let _label = text(title);
let _level = text(move || format!("{}%", battery.percent().get()));
```

`App::service` starts the service and returns its **handle**: signals and request methods, usually `Copy`, cheap to move into any number of views. The service reads its current state immediately, so the first frame already shows real values. Each service type starts once: later calls return the same handle.

A service may fail to start, for example the compositor service on a compositor without a backend. Make it optional and keep going:

```rust
let wm = app.service(CompositorService).inspect_err(|error| tracing::warn!(%error, "no compositor")).ok();
```

## The rules services follow

So that a shell with many services stays cheap:

- **No threads.** Sources are file descriptors or timers in the shell's calloop loop.
- **No polling where the system notifies.** Wake on events; use a timer only for what the system does not report.
- **Write a signal only when its value changed**, and batch the writes of one wakeup, so views update once.

## The `Service` trait

```rust
pub trait Service: 'static {
    /// What the shell keeps: signals and request methods. Usually `Copy`.
    type Handle: Clone + 'static;
    /// Why the service could not start.
    type Error: std::error::Error + 'static;
    /// Short name, for logs and errors.
    const NAME: &'static str;
    /// Reads the initial state and inserts the service's event sources into
    /// `handle`'s loop. The handle's signals stay live while the loop runs.
    fn start<D: 'static>(self, handle: &LoopHandle<'static, D>) -> Result<Self::Handle, Self::Error>;
}
```

Source callbacks must not need the loop's data `D`: services are independent of the shell's state. A service is a value describing what to watch, and `start` is called once.

## Writing a service

This service reports whether a file exists, re-checking every few seconds. A real service would watch a file descriptor, such as inotify, a netlink socket or a D-Bus connection, instead of using a timer. The structure is the same:

```rust
use std::path::PathBuf;
use std::time::Duration;

use shellous::calloop::LoopHandle;
use shellous::calloop::timer::{TimeoutAction, Timer};
use shellous::{ReadSignal, Service, Signal, batch, create_root, signal};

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
        // State lives as long as the process: a root with no owner to dispose it.
        let (exists, _) = create_root(|| signal(self.path.exists()));
        let file = File { exists };

        let (path, every) = (self.path, self.every);
        handle
            .insert_source(Timer::from_duration(every), move |_, _, _| {
                // Write only on a real change, batched per wakeup.
                batch(|| exists.set_if_changed(path.exists()));
                TimeoutAction::ToDuration(every)
            })
            .map_err(|e| e.error)?;
        Ok(file)
    }
}
```

Use it like the built-in ones:

```rust
let file = app.service(FileWatch { path: "/tmp/flag".into(), every: Duration::from_secs(5) })?;
let dot = show(file.exists(), || rect().size(8, 8).radius(4).background(Rgba::hex(0xa6e3a1ff)));
```

Without the `shellous` facade, call `Service::start` with your own calloop loop's handle. The built-in services work the same way in any calloop program.
