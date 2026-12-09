---
title: Compositor
description: Workspaces, monitors and the focused window as signals, plus workspace switching. Hyprland is built in.
---

The compositor service exposes the compositor's state as signals: workspaces, monitors and the focused window. It also carries out requests like switching workspace. `Compositor` holds the state and is the same for every compositor. A **backend** fills it in and carries out requests, and `CompositorService` picks the backend for the running compositor.

Hyprland is built in, behind the `hyprland` feature (on by default). On other compositors, starting the service returns `CompositorError::Unsupported`. A shell can make the service optional; layer surfaces, input and actions do not depend on it.

```rust
use shellous::{App, CompositorService};

let app = App::new()?;
let wm = app.service(CompositorService)?;
let active = wm.active_workspace();
```

## Handle

```rust
impl Compositor {
    pub fn workspaces(&self) -> ReadSignal<Vec<Workspace>>;
    pub fn monitors(&self) -> ReadSignal<Vec<Monitor>>;
    pub fn active_window(&self) -> ReadSignal<Option<Window>>;
    pub fn active_workspace(&self) -> Memo<Option<WorkspaceId>>;
    pub fn active_workspace_on(&self, output: impl Into<String>) -> Memo<Option<WorkspaceId>>;
    pub fn focus_workspace(&self, id: WorkspaceId);
    pub fn backend_name(&self) -> &'static str;
}
```

| Method | |
| --- | --- |
| `workspaces()` | Regular workspaces, sorted by id. Special workspaces (such as Hyprland's scratchpads) are left out. |
| `monitors()` | Outputs with their active workspace and focus. |
| `active_window()` | The focused window, if any. |
| `active_workspace()` | The focused output's active workspace. A memo owned by the current scope: make one per view, not per item. |
| `active_workspace_on(output)` | The active workspace on a named output, for [`per_output`](/concepts/app/#per_output) bars. |
| `focus_workspace(id)` | Switches to `id`, creating it if needed. Failures are logged; the state changes when the compositor confirms. |

The data types are in the `compositor` module (`use shellous::compositor::{Workspace, WorkspaceId};`):

```rust
pub type WorkspaceId = i64;

pub struct Workspace {
    pub id: WorkspaceId,
    pub name: String,
    pub monitor: Option<String>, // the output it is on, by name (matches OutputInfo::name)
    pub windows: u32,            // number of windows on it
    pub fullscreen: bool,        // whether one of its windows is fullscreen
}

pub struct Monitor { pub name: String, pub active_workspace: WorkspaceId, pub focused: bool }

pub struct Window {
    pub address: u64,  // compositor-specific window handle
    pub class: String, // application id (Wayland app_id, X11 class)
    pub title: String,
}
```

## Workspaces on one monitor

A bar per monitor shows that monitor's workspaces. A memo filters the list, and is recomputed only when the compositor's workspace list changes:

```rust
fn workspaces(wm: Compositor, output: String) -> impl View {
    let active = wm.active_workspace_on(output.clone());
    let all = wm.workspaces();
    // Recomputed only when the compositor's list changes (rarely).
    let here = memo(move || {
        all.with(|ws| ws.iter().filter(|w| w.monitor.as_deref() == Some(output.as_str())).cloned().collect::<Vec<_>>())
    });
    row()
        .gap(4)
        .align(Align::Center)
        .child(each(here, |w| w.id, move |w| workspace(w, active, wm)))
}
```

See the [bar example](/examples/bar/) for the `workspace` pill.

## Hyprland backend

The backend is used when `HYPRLAND_INSTANCE_SIGNATURE` is set. It finds Hyprland's sockets in `$XDG_RUNTIME_DIR/hypr/<signature>/` (Hyprland 0.40+), falling back to `/tmp/hypr/<signature>/`.

- **Startup:** one JSON snapshot each of workspaces, monitors and the focused window, over the request socket.
- **Then:** the `socket2` event stream, read in the calloop loop when it is readable. Frequent events (workspace switch, focus, title) update state directly from the event line. Structural ones (workspace created, window opened, output added) refetch the affected list once per batch of lines.
- **Dispatch:** Lua syntax (`hl.dsp.focus({workspace = N})`) on Hyprland 0.57+, the old syntax (`workspace N`) before. Which one works is detected on first use.

The backend uses no threads and does not poll: the service wakes only when Hyprland sends an event. Snapshots, refetches and dispatches use the request socket synchronously on the loop thread, with a 500 ms timeout. If Hyprland closes the event socket, the backend logs a warning and the compositor state stays as it was.

| Hyprland events | Effect |
| --- | --- |
| `workspacev2`, `focusedmonv2` | Active workspace and focused monitor |
| `activewindow`, `activewindowv2`, `windowtitlev2` | Focused window class, title, address |
| `createworkspacev2`, `destroyworkspacev2`, `renameworkspace`, `openwindow`, `closewindow`, `movewindowv2`, `fullscreen` | Refetch workspaces |
| `moveworkspacev2`, `monitoraddedv2`, `monitorremovedv2`, `monitorremoved` | Refetch workspaces and monitors |

## Writing a backend

Other compositors can be supported with a custom backend. `Compositor::new(backend)` returns the handle and a `Store`, which the backend writes to. Each `Store` method notifies only when the value changes:

```rust
// shellous::compositor::Backend
pub trait Backend {
    fn name(&self) -> &'static str;
    fn focus_workspace(&self, id: WorkspaceId) -> Result<(), CompositorError>;
}
```

```rust
use shellous::compositor::{Compositor, Store};

let (compositor, store): (Compositor, Store) = Compositor::new(MyBackend::connect()?);
store.set_workspaces(initial_workspaces);
store.set_monitors(initial_monitors);
// ...then, from your event source in the loop:
store.set_active_workspace(id);
store.set_active_window(Some(window));
```

`Store` also has `set_focused_monitor`, `set_active_window_info`, `set_active_window_address` and `set_window_title`. Wrap the result in your own `Service` (see [Writing a service](/services/overview/#writing-a-service)) to start it with `App::service`.
