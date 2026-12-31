---
title: "Example: a bar"
description: A walk through examples/bar.rs, with workspaces, window title, clock and battery on every monitor.
---

`examples/bar.rs` is a top bar: one per monitor, with workspaces, the focused window's title, a clock and a battery gauge. It is about 300 lines and uses most of the public API.

```sh
cargo run --example bar
SHELLOUS_LOG=debug cargo run --example bar   # more output
```

The surface itself is transparent. Three dark panels hang from the screen's top edge (left, centre, right), each with round bottom corners and fillets curving its sides into the top edge. Between events, the process is blocked in the event loop. It wakes for compositor events (including pointer input), kernel power-supply events, the minute timer and the battery recheck (once a minute).

## `main`

```rust include="examples/bar.rs" from="fn main()" to="// update clock"
```

- The font is embedded with `include_bytes!`, so there is no file lookup at startup.
- Both services are **optional**: on a compositor without a backend, the bar still shows the clock and battery.
- `clock` is created in `main`, outside any view, so it is shared by every monitor's bar and lives for the whole program. `tick` starts its timer after `App::new`, because timers run on the app's loop (see [Clock](#clock)).

```rust include="examples/bar.rs" from="app.per_output(" to=".run()?;"
```

The surface is `R` pixels taller than its exclusive zone. The extra strip holds the fillets that round the screen's top corners. Because the [input region follows what the view paints](/concepts/surfaces/#scale-size-and-regions), clicks on the transparent parts of that strip reach the windows below.

## Workspaces list

```rust include="examples/bar.rs" item="fn workspaces"
```

Each bar shows the workspaces on its own monitor. `active_workspace_on` follows that monitor's active workspace. The list is a keyed [`each`](/ui/dynamic/#each), so when a workspace appears or goes away, the other pills keep their nodes and their animation state.

```rust include="examples/bar.rs" item="fn workspace"
```

- `is_active` is a **per-pill memo**. Switching workspace changes `active`, but only the two pills whose `is_active` flips update their props.
- The width **springs** between 20 and 36 px, and the background and text colors cross-fade over 200 ms. Pressing a pill switches workspace: it uses `on_press`, so it reacts as the button goes down instead of on release. The pill animates once the compositor confirms.
- A red dot marks workspaces with a fullscreen window: `show(fullscreen, || rect()...)`, layered on the pill with a `zstack`.

## Window title

```rust include="examples/bar.rs" item="fn title"
```

The right panel has `.width(fit().animate(motion::NORMAL)).justify(Justify::End).clip()`. When the title changes, the old text fades out and the new one fades in, while the panel animates to the new width. It grows leftward, and while it is narrower than the new title, the title is cut on the left.

## Clock

```rust include="examples/bar.rs" item="fn tick"
```

Each tick sets the clock and schedules the next one with [`timeout`](/reactivity/timers/), computing the delay from the wall clock. The bar wakes once a minute, on the minute, and stays on it after the system clock changes or the machine resumes from suspend, which a fixed `interval` would not.

`text(clock)` binds the text directly to the signal: a fixed subscription, no effect. When the timer sets it, that text node and its ancestors are re-measured and the changed region is repainted.

## Battery indicator

The gauge's color is a memo over status and percent: green while charging or full, blue when held from charging (a charge limit), red at 15 % or below. It changes only when the status changes or the charge crosses 15 %, not on every percent. The fill width is `pct(percent)`. The whole widget is inside `show(battery.present(), ...)`, so desktops show nothing. See [Battery](/services/battery/#example-a-gauge).

## Full source

<details>
<summary><code>examples/bar.rs</code></summary>

```rust include="examples/bar.rs"
```

</details>
