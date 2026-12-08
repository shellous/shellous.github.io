---
title: Services
description: Services expose system state as signals, driven by event sources in the shell's event loop.
---

A **service** watches a part of the system (the compositor, the battery, the clipboard, audio, the network) and exposes it to the shell as signals. shellous includes three: the [compositor service](/services/compositor/), the [battery service](/services/battery/) and the [clipboard service](/services/clipboard/). Other services implement the `Service` trait.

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

`App::service` starts the service and returns its **handle**: signals and request methods, usually `Copy`, so it can be moved into any number of views. The service reads its current state immediately, so the first frame shows current values. Each service type starts once: later calls return the same handle.

A service may fail to start, for example the compositor service on a compositor without a backend. Make it optional and keep going:

```rust
let wm = app.service(CompositorService).inspect_err(|error| tracing::warn!(%error, "no compositor")).ok();
```

## Conventions

The built-in services follow these conventions, which keep the cost of each additional service low. They are not enforced by the trait:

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

This service reports whether a file exists, re-checking every few seconds. A service for state the system reports through events would watch a file descriptor, such as inotify, a netlink socket or a D-Bus connection, instead of using a timer. The structure is the same:

```rust include="snippets/service.rs" region="service"
```

Use it like the built-in ones:

```rust include="snippets/service.rs" region="usage"
```

Without the `shellous` facade, call `Service::start` with your own calloop loop's handle. The built-in services work the same way in any calloop program.
