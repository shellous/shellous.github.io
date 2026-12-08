// @section shellous_clipboard::Content
#[derive(Clone, PartialEq, Eq)]
pub enum Content {
    Text(Arc<str>),
    Image { mime: Arc<str>, bytes: Arc<[u8]> },
}
impl Content {
    pub fn text(&self) -> Option<&str>;
    pub fn image(&self) -> Option<&Arc<[u8]>>;
    pub fn mime(&self) -> &str;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
impl Debug for Content {}

// @section shellous_clipboard::Entry
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry { .. }
impl Entry {
    pub fn id(&self) -> EntryId;
    pub fn content(&self) -> &Content;
    pub fn text(&self) -> Option<&str>;
}

// @section shellous_clipboard::EntryId
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(_);

// @section shellous_clipboard::ClipboardError
#[derive(Debug, Error, Display, From)]
pub enum ClipboardError {
    Connect(ConnectError),
    Wayland(String),
    NoSeat,
    Unsupported,
    Loop(Error),
}

// @section shellous_clipboard::ClipboardService
#[derive(Debug, Clone)]
pub struct ClipboardService { .. }
impl ClipboardService {
    pub fn max_entries(self, n: usize) -> Self;
    pub fn max_entry_bytes(self, bytes: usize) -> Self;
    pub fn max_total_bytes(self, bytes: usize) -> Self;
    pub fn images(self, on: bool) -> Self;
}
impl Default for ClipboardService {}
impl Service for ClipboardService {}

// @section shellous_clipboard::Clipboard
#[derive(Clone, Copy)]
pub struct Clipboard { .. }
impl Clipboard {
    pub fn history(&self) -> ReadSignal<Vec<Entry>>;
    pub fn copy(&self, id: EntryId);
    pub fn remove(&self, id: EntryId);
    pub fn clear(&self);
}
impl Debug for Clipboard {}
