// @section shellous
pub use calloop;
pub use shellous_battery as battery;
pub use shellous_clipboard as clipboard;
pub use shellous_compositor as compositor;
pub use shellous_gfx as gfx;
pub use shellous_ipc as ipc;
pub use shellous_reactive as reactive;
pub use shellous_service as service;
pub use shellous_ui as ui;
pub use shellous_wayland as wayland;
pub use shellous_battery::{Battery, BatteryService};
pub use shellous_clipboard::{Clipboard, ClipboardService};
pub use shellous_compositor::{Compositor, CompositorService};
pub use shellous_image::{Fit, Image, ImageError};
pub use shellous_reactive::{
    Binding, Effect, Memo, Observer, Owner, ReadSignal, Signal,
    StoredValue, batch, create_root, detached, effect, memo,
    on_cleanup, signal, untrack,
};
pub use shellous_service::Service;
pub use shellous_ui::{
    Align, AlignSelf, Animate, Animated, ClickEvent, Corner,
    Corners, CursorShape, Damage, DragEvent, Dynamic, Easing,
    Element, Font, FontError, Insets, IntoBind, Justify, Length,
    Look, MouseButton, PointerEvent, PointerMove, PressEvent,
    Scroll, ScrollEvent, ScrollHandle, Spring, Transition, Ui,
    View, Visible, animated, column, each, either, fill, fillet,
    fit, image, keyed, look, motion, pct, rect, row, scroll_x,
    scroll_xy, scroll_y, set_default_font, show, spacer, text,
    zstack,
};
pub use shellous_wayland::{
    IntoSurfaceConfig, KeyEvent, KeyState,
    KeyboardInteractivity, Keysym, Layer, LayerAnchor,
    LayerConfig, LayerConfigBuilder, Margin, Modifiers,
    OutputId, OutputInfo, Rect, Rgba, ScrollSource, SeatId,
    Size, SurfaceConfig, SurfaceId, ToplevelConfig,
    ToplevelConfigBuilder, WaylandEvent,
};
pub type BoxError = Box<dyn Error>;
pub fn image_file<M>(path: impl IntoProp<Option<PathBuf>, M>) -> Element;
pub fn thumbnail_file<M>(path: impl IntoProp<Option<PathBuf>, M>) -> Element;
pub fn resource<S, T>(source: impl Fn() -> S + 'static, work: impl Fn(S) -> T + Send + Sync + 'static) -> ReadSignal<Option<T>> where S: PartialEq + Clone + Send + 'static, T: Send + 'static;
pub fn resource_with<S, T>(priority: impl Fn() -> Priority + 'static, source: impl Fn() -> S + 'static, work: impl Fn(S) -> T + Send + Sync + 'static) -> ReadSignal<Option<T>> where S: PartialEq + Clone + Send + 'static, T: Send + 'static;
pub fn spawn_blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static, done: impl FnOnce(T) + 'static) -> Task;
pub fn spawn_io<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static, done: impl FnOnce(T) + 'static) -> Task;
pub fn interval(period: Duration, f: impl FnMut() + 'static) -> Timeout;
pub fn timeout(delay: Duration, f: impl FnOnce() + 'static) -> Timeout;

// @section shellous::App
pub struct App<D: 'static = ()> { .. }
impl App {
    pub fn new() -> Result<Self, Error>;
}
impl<D: 'static> App<D> {
    pub fn with_data(data: D) -> Result<Self, Error>;
    pub fn on_event(self, f: impl FnMut(&mut Shell, &mut D, WaylandEvent) -> Result<(), BoxError> + 'static) -> Self;
    pub fn per_output<V: View>(self, config: impl Fn(&OutputInfo) -> LayerConfigBuilder + 'static, view: impl Fn(ReadSignal<OutputInfo>) -> V + 'static) -> Self;
    pub fn surface_when<C: IntoSurfaceConfig, V: View>(self, open: Signal<bool>, config: impl Fn() -> C + 'static, view: impl Fn() -> V + 'static) -> Self;
    pub fn action(self, name: &str, description: &str, f: impl FnMut(&[String]) + 'static) -> Self;
    pub fn app_id(self, app_id: impl Into<String>) -> Self;
    pub fn on_draw(self, f: impl FnMut(&mut Frame<'_>, &mut D) -> Result<(), BoxError> + 'static) -> Self;
    pub fn insert_source<S, F>(&self, source: S, callback: F) -> Result<RegistrationToken, Error> where S: EventSource + 'static, F: FnMut(S::Event, &mut S::Metadata, &mut Shell, &mut D) -> S::Ret + 'static;
    pub fn service<S: Service>(&self, service: S) -> Result<S::Handle, Error>;
    pub fn shell(&mut self) -> &mut Shell;
    pub fn data(&mut self) -> &mut D;
    pub fn run(self) -> Result<D, Error>;
}

// @section shellous::Frame
pub struct Frame<'a> { .. }
impl Frame<'_> {
    pub fn id(&self) -> SurfaceId;
    pub fn size(&self) -> Size;
    pub fn buffer_size(&self) -> Size;
    pub fn scale(&self) -> f64;
    pub fn clear(&self, color: Rgba) -> Result<(), GfxError>;
    pub fn gl(&self) -> &Gles2;
    pub fn animate(&mut self);
}

// @section shellous::Shell
pub struct Shell { .. }
impl Shell {
    pub fn create_surface(&mut self, config: impl Into<SurfaceConfig>) -> Result<SurfaceId, Error>;
    pub fn mount(&mut self, id: SurfaceId, view: impl View) -> Result<(), Error>;
    pub fn unmount(&mut self, id: SurfaceId);
    pub fn destroy_surface(&mut self, id: SurfaceId) -> Result<(), Error>;
    pub fn request_redraw(&mut self, id: SurfaceId);
    pub fn surfaces(&self) -> impl Iterator<Item = SurfaceId> + '_;
    pub fn wayland(&self) -> &Wayland;
    pub fn wayland_mut(&mut self) -> &mut Wayland;
    pub fn gpu(&self) -> &Gpu;
    pub fn stop(&self);
}

// @section shellous::Error
#[derive(Debug, Error, Display, From)]
pub enum Error {
    Wayland(WaylandError),
    Gfx(GfxError),
    Loop(Error),
    Service { name: &'static str, source: BoxError },
    SurfaceNotFound(SurfaceId),
}

// @section shellous::Priority
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    Low = 0,
    Normal = 1,
    High = 2,
}

// @section shellous::Task
#[derive(Clone)]
pub struct Task { .. }
impl Task {
    pub fn cancel(&self);
    pub fn is_pending(&self) -> bool;
    pub fn set_priority(&self, priority: Priority);
}
impl Debug for Task {}

// @section shellous::Timeout
#[derive(Clone)]
pub struct Timeout(_);
impl Timeout {
    pub fn cancel(&self);
    pub fn is_pending(&self) -> bool;
}
impl Debug for Timeout {}

// @section shellous::logging
pub const ENV_VAR: &str;
pub fn init();
pub fn init_with_default(default: LevelFilter);

// @section shellous::task
pub fn tune_allocator(on: bool);
pub fn install<D: 'static>(handle: &LoopHandle<'static, D>) -> Result<(), Error>;

// @section shellous::timer
pub fn install<D: 'static>(handle: &LoopHandle<'static, D>);

// @section shellous::prelude
pub use crate::{
    Align, AlignSelf, Animate, Animated, App, ClickEvent,
    Corner, Corners, CursorShape, DragEvent, Easing, Element,
    Fit, Font, Image, Insets, IntoBind, Justify, KeyEvent,
    KeyState, KeyboardInteractivity, Keysym, Layer, LayerAnchor,
    LayerConfig, Length, Look, Margin, Memo, Modifiers,
    MouseButton, OutputInfo, PointerEvent, PointerMove,
    PressEvent, Priority, ReadSignal, Rgba, Scroll, ScrollEvent,
    ScrollHandle, Signal, Size, Spring, StoredValue, Task,
    Timeout, ToplevelConfig, Transition, View, Visible,
    animated, batch, column, each, effect, either, fill, fillet,
    fit, image, image_file, interval, keyed, look, memo, motion,
    on_cleanup, pct, rect, resource, resource_with, row,
    scroll_x, scroll_xy, scroll_y, set_default_font, show,
    signal, spacer, spawn_blocking, spawn_io, text,
    thumbnail_file, timeout, untrack, zstack,
};
