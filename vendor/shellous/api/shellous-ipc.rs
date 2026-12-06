// @section shellous_ipc
pub const MAX_REQUEST: usize;
pub const MAX_REPLY: usize;
pub fn is_valid_name(name: &str) -> bool;
pub fn validate_name(name: &str) -> Result<(), IpcError>;
pub fn socket_dir() -> Result<PathBuf, IpcError>;
pub fn socket_path(app_id: &str) -> Result<PathBuf, IpcError>;
pub fn default_app_id() -> String;

// @section shellous_ipc::Server
pub struct Server { .. }
impl Server {
    pub fn bind<D: 'static>(handle: &LoopHandle<'static, D>, path: &Path, handler: impl FnMut(Request, &mut D) -> Reply + 'static) -> Result<Self, IpcError>;
    pub fn path(&self) -> &Path;
}
impl Drop for Server {}

// @section shellous_ipc::IpcError
#[derive(Debug, Error, Display, From)]
pub enum IpcError {
    NoRuntimeDir,
    InvalidName(String),
    Taken(String),
    Io(Error),
    Protocol(String),
}

// @section shellous_ipc::Request
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Run { action: String, args: Vec<String> },
    List,
}
impl Request {
    pub fn encode(&self) -> Vec<u8>;
    pub fn decode(bytes: &[u8]) -> Result<Self, IpcError>;
}

// @section shellous_ipc::Reply
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Ok(String),
    Unknown,
    Error(String),
}
impl Reply {
    pub fn encode(&self) -> Vec<u8>;
    pub fn decode(bytes: &[u8]) -> Result<Self, IpcError>;
}

// @section shellous_ipc::client
pub fn running() -> Result<Vec<RunningShell>, IpcError>;
pub fn running_in(dir: &Path) -> Vec<RunningShell>;
pub fn request(path: &Path, request: &Request) -> Result<Reply, IpcError>;
pub fn cli(args: impl IntoIterator<Item = OsString>) -> ExitCode;

// @section shellous_ipc::client::RunningShell
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningShell {
    pub app_id: String,
    pub path: PathBuf,
}
