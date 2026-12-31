// @section shellous_types
pub use key::Keysym;

// @section shellous_types::Rgba
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}
impl Rgba {
    pub const TRANSPARENT: Self;
    pub const BLACK: Self;
    pub const WHITE: Self;
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self;
    pub const fn hex(rgba: u32) -> Self;
    pub const fn with_alpha(self, a: f32) -> Self;
    pub fn premultiplied(self) -> Self;
    pub fn lerp(self, other: Self, t: f32) -> Self;
}

// @section shellous_types::CursorShape
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorShape {
    Default,
    Pointer,
    Text,
    Grab,
    Grabbing,
    EwResize,
    NsResize,
    NotAllowed,
    Wait,
}

// @section shellous_types::Corner
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomRight,
    BottomLeft,
}

// @section shellous_types::Rect
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}
impl Rect {
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self;
    pub const fn from_size(size: Size) -> Self;
}

// @section shellous_types::Size
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}
impl Size {
    pub const ZERO: Self;
    pub const fn new(width: u32, height: u32) -> Self;
    pub const fn is_empty(self) -> bool;
}

// @section shellous_types::KeyEvent
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEvent {
    pub keysym: Keysym,
    pub code: u32,
    pub text: Option<String>,
    pub modifiers: Modifiers,
    pub state: KeyState,
    pub repeats: bool,
}
impl KeyEvent {
    pub fn is_down(&self) -> bool;
}

// @section shellous_types::KeyState
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyState {
    Pressed,
    Repeated,
    Released,
}

// @section shellous_types::Modifiers
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub logo: bool,
    pub caps_lock: bool,
    pub num_lock: bool,
}
