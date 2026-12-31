// @section shellous_wayland
pub use shellous_types::{
    KeyEvent, KeyState, Keysym, Modifiers, Rect, Rgba, Size,
};

// @section shellous_wayland::IntoSurfaceConfig
pub trait IntoSurfaceConfig {
    fn into_surface_config(self) -> Result<SurfaceConfig, WaylandError>;
}

// @section shellous_wayland::KeyboardInteractivity
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardInteractivity {
    None,
    Exclusive,
    OnDemand,
}

// @section shellous_wayland::Layer
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Layer {
    Background,
    Bottom,
    Top,
    Overlay,
}

// @section shellous_wayland::LayerAnchor
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerAnchor(_);
impl LayerAnchor {
    pub const NONE: Self;
    pub const TOP: Self;
    pub const BOTTOM: Self;
    pub const LEFT: Self;
    pub const RIGHT: Self;
    pub const HORIZONTAL: Self;
    pub const VERTICAL: Self;
    pub fn contains(self, other: Self) -> bool;
}
impl BitOr for LayerAnchor {}

// @section shellous_wayland::LayerConfig
pub struct LayerConfig { .. }
impl LayerConfig {
    pub fn builder(namespace: impl Into<String>) -> LayerConfigBuilder;
}
impl IntoSurfaceConfig for LayerConfig {}

// @section shellous_wayland::LayerConfigBuilder
pub struct LayerConfigBuilder(_);
impl LayerConfigBuilder {
    pub fn layer(self, layer: Layer) -> Self;
    pub fn anchor(self, anchor: LayerAnchor) -> Self;
    pub fn size(self, size: Size) -> Self;
    pub fn margin(self, margin: Margin) -> Self;
    pub fn exclusive_zone(self, exclusive_zone: i32) -> Self;
    pub fn keyboard_interactivity(self, keyboard: KeyboardInteractivity) -> Self;
    pub fn output(self, output: Option<OutputId>) -> Self;
    pub fn build(self) -> Result<LayerConfig, WaylandError>;
}
impl IntoSurfaceConfig for LayerConfigBuilder {}

// @section shellous_wayland::Margin
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Margin { .. }
impl Margin {
    pub fn new(top: i32, right: i32, bottom: i32, left: i32) -> Self;
    pub fn uniform(value: i32) -> Self;
}

// @section shellous_wayland::SurfaceConfig
pub enum SurfaceConfig {
    Layer(LayerConfig),
    Toplevel(ToplevelConfig),
}
impl From<LayerConfig> for SurfaceConfig {}
impl From<ToplevelConfig> for SurfaceConfig {}
impl IntoSurfaceConfig for SurfaceConfig {}

// @section shellous_wayland::ToplevelConfig
pub struct ToplevelConfig { .. }
impl ToplevelConfig {
    pub fn builder() -> ToplevelConfigBuilder;
}
impl IntoSurfaceConfig for ToplevelConfig {}

// @section shellous_wayland::ToplevelConfigBuilder
pub struct ToplevelConfigBuilder(_);
impl ToplevelConfigBuilder {
    pub fn title(self, title: impl Into<String>) -> Self;
    pub fn app_id(self, app_id: impl Into<String>) -> Self;
    pub fn min_size(self, width: i32, height: i32) -> Self;
    pub fn max_size(self, width: i32, height: i32) -> Self;
    pub fn build(self) -> Result<ToplevelConfig, WaylandError>;
}
impl IntoSurfaceConfig for ToplevelConfigBuilder {}

// @section shellous_wayland::WaylandError
#[derive(Debug, Error, Display, From)]
pub enum WaylandError {
    Connect(ConnectError),
    Dispatch(DispatchError),
    Bind(BindError),
    Global(GlobalError),
    Io(Error),
    SurfaceNotFound(SurfaceId),
    UnsupportedProtocol(&'static str),
    ProtocolTooOld { protocol: &'static str, required: u32, found: u32 },
    UnknownOutput(OutputId),
    Backend(WaylandError),
    InvalidSurfaceConfig { role: &'static str, field: &'static str, value: String, reason: &'static str },
}

// @section shellous_wayland::Keymap
#[derive(Debug, Clone)]
pub struct Keymap {
    pub fd: Arc<OwnedFd>,
    pub size: u32,
}

// @section shellous_wayland::ScrollSource
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollSource {
    Wheel,
    Finger,
    Continuous,
}

// @section shellous_wayland::WaylandEvent
#[derive(Debug, Clone)]
pub enum WaylandEvent {
    SeatAdded { id: SeatId, info: SeatInfo },
    SeatChanged { id: SeatId, info: SeatInfo },
    SeatRemoved { id: SeatId },
    OutputAdded { id: OutputId, info: OutputInfo },
    OutputChanged { id: OutputId, info: OutputInfo },
    OutputRemoved { id: OutputId },
    SurfaceConfigured { id: SurfaceId, size: Size },
    SurfaceScaleChanged { id: SurfaceId, scale: f64 },
    SurfaceCloseRequested { id: SurfaceId },
    GlobalShortcut { app_id: String, id: String, pressed: bool },
    SurfaceFrameReady { id: SurfaceId, time: u32 },
    PointerEnter { seat: SeatId, surface: SurfaceId, x: f64, y: f64 },
    PointerLeave { seat: SeatId, surface: SurfaceId },
    PointerMotion { seat: SeatId, surface: SurfaceId, x: f64, y: f64, time: u32 },
    PointerButton { seat: SeatId, surface: SurfaceId, button: u32, pressed: bool, time: u32 },
    PointerScroll { seat: SeatId, surface: SurfaceId, dx: f64, dy: f64, source: ScrollSource, stop: bool, time: u32 },
    KeyboardKeymap { seat: SeatId, keymap: Keymap },
    KeyboardEnter { seat: SeatId, surface: SurfaceId },
    KeyboardLeave { seat: SeatId, surface: SurfaceId },
    Key { seat: SeatId, surface: SurfaceId, key: KeyEvent, time: u32 },
    KeyboardModifiers { seat: SeatId, depressed: u32, latched: u32, locked: u32, group: u32, modifiers: Modifiers },
    KeyboardRepeat { seat: SeatId, rate: i32, delay: i32 },
}

// @section shellous_wayland::OutputId
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OutputId(_);
impl Display for OutputId {}

// @section shellous_wayland::OutputInfo
#[derive(Debug, Clone, PartialEq)]
pub struct OutputInfo {
    pub name: Option<String>,
    pub description: Option<String>,
    pub position: Option<(i32, i32)>,
    pub physical_size: Option<(i32, i32)>,
    pub mode: Option<OutputMode>,
    pub scale: i32,
}
impl Default for OutputInfo {}

// @section shellous_wayland::OutputMode
#[derive(Debug, Clone, PartialEq)]
pub struct OutputMode {
    pub width: i32,
    pub height: i32,
    pub refresh: i32,
}

// @section shellous_wayland::SeatId
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SeatId(_);
impl Display for SeatId {}

// @section shellous_wayland::SeatInfo
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeatInfo {
    pub name: Option<String>,
    pub pointer: bool,
    pub keyboard: bool,
    pub touch: bool,
}

// @section shellous_wayland::WaylandSource
pub struct WaylandSource { .. }
impl EventSource for WaylandSource {}

// @section shellous_wayland::Surface
pub struct Surface { .. }
impl Surface {
    pub fn state(&self) -> &SurfaceState;
    pub fn size(&self) -> Size;
    pub fn preferred_scale(&self) -> f64;
    pub fn buffer_size(&self) -> Size;
    pub fn frame_pending(&self) -> bool;
}
impl HasWindowHandle for Surface {}

// @section shellous_wayland::SurfaceId
#[derive(Copy, Clone, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct SurfaceId(_);
impl From<KeyData> for SurfaceId {}
impl Key for SurfaceId {}

// @section shellous_wayland::SurfaceState
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceState {
    Unconfigured,
    AwaitingConfigure,
    Configured,
    Closed,
}

// @section shellous_wayland::Wayland
pub struct Wayland { .. }
impl Wayland {
    pub fn connect() -> Result<Self, WaylandError>;
    pub fn event_source(&self) -> WaylandSource;
    pub fn read_and_dispatch(&mut self) -> Result<usize, WaylandError>;
    pub fn flush(&self) -> Result<(), WaylandError>;
    pub fn next_event(&mut self) -> Option<WaylandEvent>;
    pub fn main_device(&self) -> Option<u64>;
    pub fn create_surface(&mut self, config: impl Into<SurfaceConfig>) -> Result<SurfaceId, WaylandError>;
    pub fn destroy_surface(&mut self, id: SurfaceId) -> Result<(), WaylandError>;
    pub fn surface(&self, id: SurfaceId) -> Option<&Surface>;
    pub fn request_frame(&mut self, id: SurfaceId) -> Result<bool, WaylandError>;
    pub fn commit(&self, id: SurfaceId) -> Result<(), WaylandError>;
    pub fn set_opaque_region(&self, id: SurfaceId, rects: Option<&[Rect]>) -> Result<(), WaylandError>;
    pub fn set_input_region(&self, id: SurfaceId, rects: Option<&[Rect]>) -> Result<(), WaylandError>;
    pub fn set_cursor(&self, id: SurfaceId, shape: CursorShape);
    pub fn outputs(&self) -> impl Iterator<Item = (OutputId, &OutputInfo)>;
    pub fn supports_global_shortcuts(&self) -> bool;
    pub fn register_global_shortcut(&mut self, app_id: &str, id: &str, description: &str) -> bool;
}
impl HasDisplayHandle for Wayland {}
