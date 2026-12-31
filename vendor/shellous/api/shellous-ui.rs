// @section shellous_ui
pub use shellous_image::{Fit, Image, ImageError};
pub use shellous_text::{Font, FontError, set_default_font};
pub use shellous_types::{
    Corner, CursorShape, KeyEvent, KeyState, Keysym, Modifiers,
};
pub fn animated<S>(source: S, transition: impl Into<Transition>) -> Animated<S>;
pub fn look() -> Look;
pub fn fill() -> Length;
pub fn fit() -> Length;
pub fn pct(percent: impl Convert<f32>) -> Length;
pub fn column() -> Element;
pub fn each<T, K, V, M>(items: impl IntoBind<Vec<T>, M>, key: impl Fn(&T) -> K + 'static, item: impl Fn(ReadSignal<T>) -> V + 'static) -> Dynamic where T: Clone + PartialEq + 'static, K: Eq + Hash + 'static, V: View;
pub fn either<M, A: View, B: View>(when: impl IntoBind<bool, M>, then: impl Fn() -> A + 'static, otherwise: impl Fn() -> B + 'static) -> Dynamic;
pub fn fillet(filled: Corner, radius: impl Convert<f32>) -> Element;
pub fn image<M>(src: impl IntoBind<Option<Image>, M>) -> Element;
pub fn keyed<T, M, V>(value: impl IntoBind<Option<T>, M>, view: impl Fn(T) -> V + 'static) -> Dynamic where T: Clone + PartialEq + 'static, V: View;
pub fn rect() -> Element;
pub fn row() -> Element;
pub fn scroll_x(content: impl View) -> Scroll;
pub fn scroll_xy(content: impl View) -> Scroll;
pub fn scroll_y(content: impl View) -> Scroll;
pub fn show<M, V: View>(when: impl IntoBind<bool, M>, view: impl Fn() -> V + 'static) -> Dynamic;
pub fn spacer() -> Element;
pub fn text<M>(content: impl IntoBind<String, M>) -> Element;
pub fn zstack() -> Element;

// @section shellous_ui::Animate
pub trait Animate: Sized {
    fn animate(self, transition: impl Into<Transition>) -> Animated<Self>;
    fn spring(self) -> Animated<Self>;
    fn spring_with(self, spring: Spring) -> Animated<Self>;
    fn tween(self, millis: u64) -> Animated<Self>;
}
impl<S> Animate for S {}

// @section shellous_ui::Animated
#[derive(Debug, Clone, Copy)]
pub struct Animated<S> { .. }

// @section shellous_ui::Easing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Easing {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    OutBack,
}
impl Easing {
    pub fn apply(self, t: f32) -> f32;
}

// @section shellous_ui::Interpolate
pub trait Interpolate: Copy + PartialEq + 'static {
    fn to_vec4(self) -> Option<[f32; 4]>;
    fn from_vec4(v: [f32; 4]) -> Self;
    fn fade_from(_target: Self) -> Option<Self>;
}
impl Interpolate for f32 {}
impl Interpolate for Rgba {}

// @section shellous_ui::Look
#[derive(Clone, Default)]
pub struct Look { .. }
impl Look {
    pub fn opacity(self, v: impl Convert<f32>) -> Self;
    pub fn translate_x(self, v: impl Convert<f32>) -> Self;
    pub fn translate_y(self, v: impl Convert<f32>) -> Self;
    pub fn background(self, v: Rgba) -> Self;
    pub fn radius(self, v: impl Convert<Corners>) -> Self;
    pub fn border_width(self, v: impl Convert<f32>) -> Self;
    pub fn border_color(self, v: Rgba) -> Self;
    pub fn color(self, v: Rgba) -> Self;
}

// @section shellous_ui::Spring
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}
impl Spring {
    pub const fn new(stiffness: f32, damping: f32) -> Self;
    pub const fn snappy() -> Self;
    pub const fn gentle() -> Self;
    pub const fn bouncy() -> Self;
}

// @section shellous_ui::Transition
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transition {
    Tween { duration: Duration, easing: Easing },
    Spring(Spring),
}
impl Transition {
    pub const fn tween(duration: Duration, easing: Easing) -> Self;
}
impl From<Spring> for Transition {}

// @section shellous_ui::Bind
pub struct Bind<T: 'static> { .. }

// @section shellous_ui::Convert
pub trait Convert<T>: 'static {
    fn convert(self) -> T;
}
impl<T: 'static> Convert<T> for T {}
impl Convert<Length> for f32 {}
impl Convert<Corners> for f32 {}
impl Convert<Insets> for f32 {}
impl Convert<Length> for f64 {}
impl Convert<Corners> for f64 {}
impl Convert<Insets> for f64 {}
impl Convert<Length> for i32 {}
impl Convert<Corners> for i32 {}
impl Convert<Insets> for i32 {}
impl Convert<Length> for u32 {}
impl Convert<Corners> for u32 {}
impl Convert<Insets> for u32 {}
impl Convert<f32> for f64 {}
impl Convert<f32> for i32 {}
impl Convert<f32> for u32 {}
impl Convert<f32> for u8 {}
impl Convert<f32> for u16 {}
impl Convert<f32> for i16 {}
impl Convert<Option<Image>> for Image {}
impl Convert<String> for &'static str {}
impl<A: Convert<f32>, B: Convert<f32>> Convert<Insets> for (A, B) {}
impl<A: Convert<f32>, B: Convert<f32>, C: Convert<f32>, D: Convert<f32>> Convert<Insets> for (A, B, C, D) {}
impl<A: Convert<f32>, B: Convert<f32>, C: Convert<f32>, D: Convert<f32>> Convert<Corners> for (A, B, C, D) {}
impl Convert<AlignSelf> for (Align, Align) {}

// @section shellous_ui::IntoBind
pub trait IntoBind<T, M> {
    fn into_bind(self) -> Bind<T>;
}

// @section shellous_ui::Align
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    Start,
    Center,
    End,
    Stretch,
}
impl Convert<AlignSelf> for Align {}

// @section shellous_ui::AlignSelf
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlignSelf {
    pub x: Align,
    pub y: Align,
}

// @section shellous_ui::Corners
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Corners {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}
impl Corners {
    pub const ZERO: Self;
    pub const fn new(top_left: f32, top_right: f32, bottom_right: f32, bottom_left: f32) -> Self;
    pub const fn all(r: f32) -> Self;
    pub const fn top_left(r: f32) -> Self;
    pub const fn top_right(r: f32) -> Self;
    pub const fn bottom_right(r: f32) -> Self;
    pub const fn bottom_left(r: f32) -> Self;
    pub const fn top(r: f32) -> Self;
    pub const fn bottom(r: f32) -> Self;
    pub const fn left(r: f32) -> Self;
    pub const fn right(r: f32) -> Self;
    pub const fn to_array(self) -> [f32; 4];
    pub const fn from_array([top_left, top_right, bottom_right, bottom_left]: [f32; 4]) -> Self;
    pub fn is_square(self) -> bool;
}
impl Interpolate for Corners {}

// @section shellous_ui::Insets
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Insets {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
impl Insets {
    pub const ZERO: Self;
    pub const fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self;
    pub const fn all(v: f32) -> Self;
    pub const fn symmetric(x: f32, y: f32) -> Self;
    pub const fn x(v: f32) -> Self;
    pub const fn y(v: f32) -> Self;
    pub const fn left(v: f32) -> Self;
    pub const fn top(v: f32) -> Self;
    pub const fn right(v: f32) -> Self;
    pub const fn bottom(v: f32) -> Self;
}

// @section shellous_ui::Justify
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Justify {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

// @section shellous_ui::Length
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Length {
    Fit,
    Px(f32),
    Fill(f32),
    Fraction(f32),
}
impl Interpolate for Length {}

// @section shellous_ui::ClickEvent
#[derive(Debug)]
pub struct ClickEvent {
    pub pointer: PointerEvent,
    pub count: u32,
}

// @section shellous_ui::Damage
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Damage<'a> {
    None,
    Partial(&'a [Rect]),
    Full,
}

// @section shellous_ui::DragEvent
#[derive(Debug)]
pub struct DragEvent {
    pub pointer: PointerEvent,
    pub dx: f32,
    pub dy: f32,
}

// @section shellous_ui::MouseButton
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u32),
}

// @section shellous_ui::NodeId
#[derive(Copy, Clone, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct NodeId(_);
impl From<KeyData> for NodeId {}
impl Key for NodeId {}

// @section shellous_ui::PointerEvent
#[derive(Debug)]
pub struct PointerEvent {
    pub button: MouseButton,
    pub x: f32,
    pub y: f32,
}

// @section shellous_ui::PointerMove
#[derive(Debug)]
pub struct PointerMove {
    pub x: f32,
    pub y: f32,
}

// @section shellous_ui::PressEvent
#[derive(Debug)]
pub struct PressEvent {
    pub pointer: PointerEvent,
}

// @section shellous_ui::ScrollEvent
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollEvent {
    pub dx: f32,
    pub dy: f32,
    pub wheel: bool,
}

// @section shellous_ui::UiStats
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiStats {
    pub layouts: u64,
    pub measured: u64,
    pub arranged: u64,
    pub rebuilds: u64,
    pub patches: u64,
    pub invalidations: u64,
    pub input_changes: u64,
    pub quads: usize,
}

// @section shellous_ui::Visible
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visible {
    pub near: bool,
    pub on_screen: bool,
    pub size: Size,
}

// @section shellous_ui::Ui
pub struct Ui { .. }
impl Ui {
    pub fn new(view: impl View) -> Self;
    pub fn on_invalidate(&mut self, f: impl Fn() + 'static);
    pub fn paint<R>(&mut self, size: Size, scale: f64, draw: impl FnOnce(&[Quad], Damage<'_>, Option<AtlasUpload<'_>>) -> R) -> R;
    pub fn paint_at<R>(&mut self, now: Instant, size: Size, scale: f64, draw: impl FnOnce(&[Quad], Damage<'_>, Option<AtlasUpload<'_>>) -> R) -> R;
    pub fn scroll(&mut self, dx: f64, dy: f64, wheel: bool, time: u32) -> bool;
    pub fn scroll_end(&mut self, time: u32) -> bool;
    pub fn is_animating(&self) -> bool;
    pub fn is_opaque(&self) -> bool;
    pub fn refresh_hover(&mut self);
    pub fn pointer_move(&mut self, x: f64, y: f64);
    pub fn pointer_leave(&mut self);
    pub fn pointer_button(&mut self, code: u32, pressed: bool, time: u32) -> bool;
    pub fn cursor_changed(&mut self) -> Option<CursorShape>;
    pub fn key(&mut self, key: &KeyEvent) -> bool;
    pub fn input_region_changed(&mut self) -> Option<&[Rect]>;
    pub fn stats(&self) -> UiStats;
}
impl Drop for Ui {}

// @section shellous_ui::BuildCx
#[derive(Clone)]
pub struct BuildCx { .. }

// @section shellous_ui::Dynamic
pub struct Dynamic { .. }
impl View for Dynamic {}

// @section shellous_ui::Element
pub struct Element { .. }
impl Element {
    pub fn width<M>(self, v: impl IntoBind<Length, M>) -> Self;
    pub fn height<M>(self, v: impl IntoBind<Length, M>) -> Self;
    pub fn padding<M>(self, v: impl IntoBind<Insets, M>) -> Self;
    pub fn gap<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn grow<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn align<M>(self, v: impl IntoBind<Align, M>) -> Self;
    pub fn align_self<M>(self, v: impl IntoBind<AlignSelf, M>) -> Self;
    pub fn justify<M>(self, v: impl IntoBind<Justify, M>) -> Self;
    pub fn size<MW, MH>(self, width: impl IntoBind<Length, MW>, height: impl IntoBind<Length, MH>) -> Self;
    pub fn background<M>(self, v: impl IntoBind<Rgba, M>) -> Self;
    pub fn radius<M>(self, v: impl IntoBind<Corners, M>) -> Self;
    pub fn border_width<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn border_color<M>(self, v: impl IntoBind<Rgba, M>) -> Self;
    pub fn border<MW, MC>(self, width: impl IntoBind<f32, MW>, color: impl IntoBind<Rgba, MC>) -> Self;
    pub fn opacity<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn translate_x<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn translate_y<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn font(self, font: &Font) -> Self;
    pub fn font_size<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn color<M>(self, v: impl IntoBind<Rgba, M>) -> Self;
    pub fn fit<M>(self, v: impl IntoBind<Fit, M>) -> Self;
    pub fn cursor<M>(self, v: impl IntoBind<CursorShape, M>) -> Self;
    pub fn on_click(self, f: impl Fn() + 'static) -> Self;
    pub fn on_button(self, f: impl Fn(&ClickEvent) -> bool + 'static) -> Self;
    pub fn on_press(self, f: impl Fn(&PressEvent) -> bool + 'static) -> Self;
    pub fn on_release(self, f: impl Fn(&PressEvent) + 'static) -> Self;
    pub fn on_drag(self, f: impl Fn(&DragEvent) + 'static) -> Self;
    pub fn on_pointer_move(self, f: impl Fn(&PointerMove) + 'static) -> Self;
    pub fn on_hover(self, f: impl Fn(bool) + 'static) -> Self;
    pub fn on_key(self, f: impl Fn(&KeyEvent) -> bool + 'static) -> Self;
    pub fn on_scroll(self, f: impl Fn(&ScrollEvent) -> bool + 'static) -> Self;
    pub fn on_visible(self, f: impl Fn(Visible) + 'static) -> Self;
    pub fn clip(self) -> Self;
    pub fn scroll_into_view<M>(self, when: impl IntoBind<bool, M>) -> Self;
    pub fn enter(self, look: Look, transition: impl Into<Transition>) -> Self;
    pub fn exit(self, look: Look, transition: impl Into<Transition>) -> Self;
    pub fn child(self, view: impl View) -> Self;
    pub fn children<V: View>(self, views: impl IntoIterator<Item = V>) -> Self;
}
impl View for Element {}

// @section shellous_ui::Scroll
pub struct Scroll { .. }
impl Scroll {
    pub fn width<M>(self, v: impl IntoBind<Length, M>) -> Self;
    pub fn height<M>(self, v: impl IntoBind<Length, M>) -> Self;
    pub fn padding<M>(self, v: impl IntoBind<Insets, M>) -> Self;
    pub fn grow<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn align_self<M>(self, v: impl IntoBind<AlignSelf, M>) -> Self;
    pub fn background<M>(self, v: impl IntoBind<Rgba, M>) -> Self;
    pub fn radius<M>(self, v: impl IntoBind<Corners, M>) -> Self;
    pub fn border_width<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn border_color<M>(self, v: impl IntoBind<Rgba, M>) -> Self;
    pub fn opacity<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn translate_x<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn translate_y<M>(self, v: impl IntoBind<f32, M>) -> Self;
    pub fn size<MW, MH>(self, width: impl IntoBind<Length, MW>, height: impl IntoBind<Length, MH>) -> Self;
    pub fn border<MW, MC>(self, width: impl IntoBind<f32, MW>, color: impl IntoBind<Rgba, MC>) -> Self;
    pub fn handle(self, handle: ScrollHandle) -> Self;
    pub fn enter(self, look: Look, transition: impl Into<Transition>) -> Self;
    pub fn exit(self, look: Look, transition: impl Into<Transition>) -> Self;
}
impl View for Scroll {}

// @section shellous_ui::ScrollHandle
#[derive(Clone, Copy)]
pub struct ScrollHandle { .. }
impl ScrollHandle {
    pub fn new() -> Self;
    pub fn to_y(&self, y: f32);
    pub fn to_x(&self, x: f32);
    pub fn by(&self, dx: f32, dy: f32);
}
impl Default for ScrollHandle {}

// @section shellous_ui::View
pub trait View: 'static {
    fn build(self, cx: &mut BuildCx) -> NodeId;
}
impl<F, V> View for F where F: FnOnce() -> V + 'static, V: View {}

// @section shellous_ui::motion
pub const FAST: Transition;
pub const NORMAL: Transition;
pub const SLOW: Transition;
pub const SPRING: Transition;
