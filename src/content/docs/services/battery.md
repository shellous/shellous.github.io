---
title: Battery
description: Charge, charging state, charger and time left, read from sysfs and woken by kernel uevents, without UPower or D-Bus.
---

The battery service reads `/sys/class/power_supply` directly, without a daemon (UPower) or D-Bus. Kernel uevents wake the loop when a charger is plugged in or a battery reports a change. Firmware does not always report every percent, so a slow timer (once a minute by default) reads the level too. Each wakeup reads a few small files and writes only the signals whose value changed.

It needs the `battery` feature, which is on by default.

```rust
use shellous::{App, BatteryService, text};

let app = App::new()?;
let battery = app.service(BatteryService::default())?;
let label = text(move || format!("{}%", battery.percent().get()));
```

## Handle

```rust
impl Battery {
    pub fn present(&self) -> ReadSignal<bool>;
    pub fn percent(&self) -> ReadSignal<u8>;
    pub fn status(&self) -> ReadSignal<Status>; // shellous::battery::Status
    pub fn on_ac(&self) -> ReadSignal<bool>;
    pub fn time_left(&self) -> ReadSignal<Option<Duration>>;
}
```

| Signal | |
| --- | --- |
| `present()` | The machine has a battery (laptops: true; desktops: false). A machine without a battery is not an error. |
| `percent()` | Charge, 0–100, all batteries together. |
| `status()` | `Charging`, `Discharging`, `Full` (on the charger), `NotCharging` (on the charger but held below 100 %) or `Unknown`. |
| `on_ac()` | A charger (mains, USB-C) is connected. |
| `time_left()` | Until empty while discharging, until full while charging, to the minute. `None` when idle or unknown. |

## Configuration

```rust
use std::time::Duration;

BatteryService::default()
    .refresh(Some(Duration::from_secs(30))) // `None`: uevents only, no timer
    .sysfs_root("/sys/class/power_supply");  // for tests
```

## Implementation

- Every entry under the root is read through its `uevent` file. Device-scoped supplies (mice, keyboards, phones) are skipped. Batteries with `PRESENT=0` are ignored. Any other supply that is online sets `on_ac`.
- Energy (`ENERGY_*`, `POWER_NOW`) is preferred. Charge (`CHARGE_*`, `CURRENT_NOW`) times voltage is the fallback, and `CAPACITY` is used when neither is available. Several batteries are combined, weighted by energy, as UPower does.
- Combined status priority: charging, then discharging, then all full, then not charging, then unknown.
- `time_left` is rounded to the minute and kept only between 1 minute and 48 hours.
- Uevents come from a netlink `KOBJECT_UEVENT` socket (the kernel's multicast group). Where netlink is refused (some containers and sandboxes), the service logs a warning and relies on the timer alone.

## Example: a gauge

From the [bar example](/examples/bar/): green while charging or full, blue when held from charging (a charge limit), red when low, hidden on machines without a battery.

```rust include="examples/bar.rs" item="fn battery"
```
