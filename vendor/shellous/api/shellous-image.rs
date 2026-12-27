// @section shellous_image
pub const MAX_DECODE_BYTES: u64;
pub const MAX_SIDE: u32;
pub const MAX_ID: u32;

// @section shellous_image::Fit
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Fit {
    Cover,
    Contain,
    Fill,
}

// @section shellous_image::ImageError
#[derive(Debug, Error, Display, From)]
pub enum ImageError {
    Io(Error),
    Decode(ImageError),
    InvalidSize { width: u32, height: u32 },
    TooLarge { width: u32, height: u32 },
    PixelCount { expected: usize, got: usize },
}

// @section shellous_image::Image
#[derive(Clone)]
pub struct Image(_);
impl Image {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ImageError>;
    pub fn open_scaled(path: impl AsRef<Path>, target: Size, fit: Fit) -> Result<Self, ImageError>;
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ImageError>;
    pub fn from_bytes_scaled(bytes: &[u8], target: Size, fit: Fit) -> Result<Self, ImageError>;
}
impl Image {
    pub fn from_rgba(size: Size, pixels: Vec<u8>) -> Result<Self, ImageError>;
    pub fn size(&self) -> Size;
    pub fn width(&self) -> u32;
    pub fn height(&self) -> u32;
    pub fn id(&self) -> u32;
}
impl PartialEq for Image {}
impl Eq for Image {}
impl Debug for Image {}

// @section shellous_image::Pixels
#[derive(Debug)]
pub struct Pixels {
    pub size: Size,
    pub data: Vec<u8>,
}

// @section shellous_image::upload
pub fn take(id: u32) -> Option<Pixels>;
pub fn has_freed() -> bool;
pub fn take_freed(out: &mut Vec<u32>);

// @section shellous_image::thumbnails
pub fn lookup(path: &Path, target: Size, fit: Fit) -> Option<Vec<u8>>;
pub fn create(path: &Path, bytes: &[u8], modified: SystemTime, target: Size, fit: Fit) -> Result<Image, ImageError>;
