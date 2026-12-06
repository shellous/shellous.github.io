// @section shellous_compositor
pub type WorkspaceId = i64;

// @section shellous_compositor::Backend
pub trait Backend {
    fn name(&self) -> &'static str;
    fn focus_workspace(&self, id: WorkspaceId) -> Result<(), CompositorError>;
}

// @section shellous_compositor::Compositor
#[derive(Clone, Copy)]
pub struct Compositor { .. }
impl Compositor {
    pub fn new(backend: impl Backend + 'static) -> (Self, Store);
    pub fn workspaces(&self) -> ReadSignal<Vec<Workspace>>;
    pub fn monitors(&self) -> ReadSignal<Vec<Monitor>>;
    pub fn active_window(&self) -> ReadSignal<Option<Window>>;
    pub fn active_workspace(&self) -> Memo<Option<WorkspaceId>>;
    pub fn active_workspace_on(&self, output: impl Into<String>) -> Memo<Option<WorkspaceId>>;
    pub fn focus_workspace(&self, id: WorkspaceId);
    pub fn backend_name(&self) -> &'static str;
}
impl Debug for Compositor {}

// @section shellous_compositor::Monitor
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub name: String,
    pub active_workspace: WorkspaceId,
    pub focused: bool,
}

// @section shellous_compositor::Store
#[derive(Clone, Copy)]
pub struct Store(_);
impl Store {
    pub fn set_workspaces(&self, workspaces: Vec<Workspace>);
    pub fn set_monitors(&self, monitors: Vec<Monitor>);
    pub fn set_active_workspace(&self, id: WorkspaceId);
    pub fn set_focused_monitor(&self, name: &str, workspace: Option<WorkspaceId>);
    pub fn set_active_window(&self, window: Option<Window>);
    pub fn set_active_window_info(&self, class: &str, title: &str);
    pub fn set_active_window_address(&self, address: Option<u64>);
    pub fn set_window_title(&self, address: u64, title: &str);
}

// @section shellous_compositor::Window
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub address: u64,
    pub class: String,
    pub title: String,
}

// @section shellous_compositor::Workspace
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub name: String,
    pub monitor: Option<String>,
    pub windows: u32,
    pub fullscreen: bool,
}

// @section shellous_compositor::CompositorError
#[derive(Debug, Error, Display, From)]
pub enum CompositorError {
    Unsupported,
    NotRunning,
    Io(Error),
    Protocol(String),
    Dispatch(String),
    Loop(Error),
}

// @section shellous_compositor::CompositorService
#[derive(Debug, Clone, Copy, Default)]
pub struct CompositorService;
impl Service for CompositorService {}

// @section shellous_compositor::hyprland
pub fn detected() -> bool;
pub fn connect() -> Result<(Compositor, HyprlandSource), CompositorError>;

// @section shellous_compositor::hyprland::HyprlandSource
pub struct HyprlandSource { .. }
impl EventSource for HyprlandSource {}
