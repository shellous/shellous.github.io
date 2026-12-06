// @section shellous_battery::Status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Status {
    Charging,
    Discharging,
    Full,
    NotCharging,
    Unknown,
}

// @section shellous_battery::BatteryError
#[derive(Debug, Error, Display)]
pub enum BatteryError {
    Loop(Error),
}

// @section shellous_battery::BatteryService
#[derive(Debug, Clone)]
pub struct BatteryService { .. }
impl BatteryService {
    pub fn refresh(self, every: Option<Duration>) -> Self;
    pub fn sysfs_root(self, root: impl Into<PathBuf>) -> Self;
}
impl Default for BatteryService {}
impl Service for BatteryService {}

// @section shellous_battery::Battery
#[derive(Debug, Clone, Copy)]
pub struct Battery { .. }
impl Battery {
    pub fn present(&self) -> ReadSignal<bool>;
    pub fn percent(&self) -> ReadSignal<u8>;
    pub fn status(&self) -> ReadSignal<Status>;
    pub fn on_ac(&self) -> ReadSignal<bool>;
    pub fn time_left(&self) -> ReadSignal<Option<Duration>>;
}
