// @section shellous_text
pub const ATLAS_SIZE: u32;
pub fn with_atlas<R>(f: impl FnOnce(&mut GlyphAtlas) -> R) -> R;
pub fn default_font() -> Option<Font>;
pub fn set_default_font(font: Font);

// @section shellous_text::AtlasEntry
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtlasEntry {
    pub uv: [f32; 4],
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

// @section shellous_text::AtlasFull
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtlasFull;

// @section shellous_text::GlyphAtlas
pub struct GlyphAtlas { .. }
impl GlyphAtlas {
    pub fn new(size: u32) -> Self;
    pub fn glyph(&mut self, font: &Font, glyph: u16, px: f32) -> Result<Option<AtlasEntry>, AtlasFull>;
    pub fn reset(&mut self);
    pub fn generation(&self) -> u64;
    pub fn take_dirty(&mut self) -> Option<Rect>;
    pub fn size(&self) -> u32;
    pub fn pixels(&self) -> &[u8];
    pub fn rasterized(&self) -> u64;
}

// @section shellous_text::Font
#[derive(Clone)]
pub struct Font { .. }
impl Font {
    pub fn from_static(bytes: &'static [u8]) -> Result<Self, FontError>;
    pub fn from_bytes(bytes: impl Into<Vec<u8>>) -> Result<Self, FontError>;
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, FontError>;
    pub fn id(&self) -> u32;
    pub fn glyph_index(&self, c: char) -> u16;
}
impl PartialEq for Font {}
impl Eq for Font {}
impl Debug for Font {}

// @section shellous_text::FontError
#[derive(Debug)]
pub enum FontError {
    Io(Error),
    Parse(&'static str),
}
impl Display for FontError {}
impl Error for FontError {}
impl From<Error> for FontError {}

// @section shellous_text::PlacedGlyph
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedGlyph {
    pub glyph: u16,
    pub x: f32,
    pub y: f32,
}

// @section shellous_text::TextLayout
#[derive(Debug, Clone)]
pub struct TextLayout { .. }
impl TextLayout {
    pub fn new(text: &str, font: &Font, size: f32, scale: f32) -> Self;
    pub fn width(&self) -> f32;
    pub fn height(&self) -> f32;
    pub fn glyphs(&self) -> &[PlacedGlyph];
    pub fn font(&self) -> &Font;
    pub fn px(&self) -> f32;
}
