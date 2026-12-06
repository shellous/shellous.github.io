// @section shellous_gfx
pub use shellous_types::{Rect, Rgba, Size};
pub mod gl { .. }

// @section shellous_gfx::GfxError
#[derive(Debug, Error, Display, From)]
pub enum GfxError {
    LoadEgl(String),
    Egl { call: &'static str, source: Error },
    NoConfig,
    UnsupportedPlatform,
    Handle(HandleError),
    InvalidSize { width: u32, height: u32 },
    Shader(String),
}

// @section shellous_gfx::Gpu
pub struct Gpu { .. }
impl Gpu {
    pub unsafe fn new(display: &impl HasDisplayHandle) -> Result<Self, GfxError>;
    pub unsafe fn with_options(display: &impl HasDisplayHandle, options: GpuOptions) -> Result<Self, GfxError>;
    pub unsafe fn create_surface(&self, window: &impl HasWindowHandle, size: Size) -> Result<GpuSurface, GfxError>;
    pub fn gl(&self) -> &Gles2;
    pub fn make_current(&self, surface: &GpuSurface) -> Result<(), GfxError>;
    pub fn set_scissor(&self, surface: &GpuSurface, rect: Option<Rect>) -> Result<(), GfxError>;
    pub fn clear(&self, surface: &GpuSurface, color: Rgba) -> Result<(), GfxError>;
    pub fn draw_quads(&self, surface: &GpuSurface, quads: &[Quad], atlas: Option<AtlasUpload<'_>>) -> Result<(), GfxError>;
    pub fn free_dropped_images(&self, surface: &GpuSurface) -> Result<(), GfxError>;
    pub fn buffer_age(&self, surface: &GpuSurface) -> Result<u32, GfxError>;
    pub fn present(&self, surface: &GpuSurface) -> Result<(), GfxError>;
    pub fn present_with_damage(&self, surface: &GpuSurface, damage: &[Rect]) -> Result<(), GfxError>;
}

// @section shellous_gfx::GpuOptions
#[derive(Debug, Clone, Default)]
pub struct GpuOptions {
    pub main_device: Option<u64>,
    pub load_all_vendors: bool,
}

// @section shellous_gfx::GpuSurface
pub struct GpuSurface { .. }
impl GpuSurface {
    pub fn size(&self) -> Size;
    pub fn resize(&mut self, size: Size) -> Result<(), GfxError>;
}
impl Drop for GpuSurface {}

// @section shellous_gfx::AtlasUpload
#[derive(Debug, Clone, Copy)]
pub struct AtlasUpload<'a> {
    pub size: u32,
    pub pixels: &'a [u8],
    pub dirty: Rect,
}

// @section shellous_gfx::Quad
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Quad {
    pub rect: [f32; 4],
    pub color: [f32; 4],
    pub border_color: [f32; 4],
    pub border_width: f32,
    pub data: [f32; 4],
    pub kind: u32,
    pub clip: [f32; 4],
}
impl Quad {
    pub const RECT: u32;
    pub const GLYPH: u32;
    pub const FILLET: u32;
    pub const IMAGE: u32;
    pub fn image(rect: [f32; 4], uv: [f32; 4], image: u32, opacity: f32) -> Self;
    pub fn base_kind(&self) -> u32;
    pub fn image_id(&self) -> Option<u32>;
    pub fn new(x: f32, y: f32, width: f32, height: f32, color: Rgba) -> Self;
    pub fn glyph(rect: [f32; 4], uv: [f32; 4], color: Rgba) -> Self;
    pub fn fillet(x: f32, y: f32, width: f32, height: f32, color: Rgba, filled: Corner) -> Self;
    pub fn radius(self, radius: f32) -> Self;
    pub fn radii(self, radii: [f32; 4]) -> Self;
    pub fn border(self, width: f32, color: Rgba) -> Self;
    pub fn clipped(self, clip: [f32; 4]) -> Option<Self>;
    pub fn with_opacity(self, opacity: f32) -> Self;
}
