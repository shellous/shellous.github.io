// @section shellous_reactive
pub fn graph_stats() -> GraphStats;
pub fn effect(f: impl FnMut() + 'static) -> Effect;
pub fn memo<T: PartialEq + 'static>(f: impl FnMut() -> T + 'static) -> Memo<T>;
pub fn batch<R>(f: impl FnOnce() -> R) -> R;
pub fn create_root<R>(f: impl FnOnce() -> R) -> (R, Owner);
pub fn detached<R>(f: impl FnOnce() -> R) -> R;
pub fn on_cleanup(f: impl FnOnce() + 'static) -> bool;
pub fn untrack<R>(f: impl FnOnce() -> R) -> R;
pub fn signal<T: 'static>(value: T) -> Signal<T>;

// @section shellous_reactive::Binding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding { .. }
impl Binding {
    pub fn dispose(self);
    pub fn is_alive(&self) -> bool;
}

// @section shellous_reactive::GraphStats
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GraphStats {
    pub signals: usize,
    pub memos: usize,
    pub effects: usize,
    pub observers: usize,
    pub bindings: usize,
    pub roots: usize,
    pub runs: u64,
}

// @section shellous_reactive::Effect
#[derive(Debug, Clone, Copy)]
pub struct Effect { .. }
impl Effect {
    pub fn dispose(self);
    pub fn is_alive(&self) -> bool;
}

// @section shellous_reactive::Memo
pub struct Memo<T: 'static> { .. }
impl<T: 'static> Memo<T> {
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R;
    pub fn with_untracked<R>(&self, f: impl FnOnce(&T) -> R) -> R;
    pub fn get(&self) -> T where T: Clone;
    pub fn get_untracked(&self) -> T where T: Clone;
    pub fn subscribe(&self, f: impl FnMut(&T) + 'static) -> Binding;
    pub fn is_alive(&self) -> bool;
    pub fn dispose(self);
}
impl<T: 'static> Clone for Memo<T> {}
impl<T: 'static> Copy for Memo<T> {}
impl<T: 'static> Debug for Memo<T> {}

// @section shellous_reactive::Observer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observer { .. }
impl Observer {
    pub fn new(on_change: impl Fn() + 'static) -> Self;
    pub fn track<R>(&self, f: impl FnOnce() -> R) -> R;
    pub fn dispose(self);
    pub fn is_alive(&self) -> bool;
}

// @section shellous_reactive::Owner
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner { .. }
impl Owner {
    pub fn current() -> Option<Self>;
    pub fn run_in<R>(&self, f: impl FnOnce() -> R) -> R;
    pub fn dispose(self);
    pub fn is_alive(&self) -> bool;
}

// @section shellous_reactive::IntoProp
pub trait IntoProp<T: 'static, M> {
    fn into_prop(self) -> Prop<T>;
}

// @section shellous_reactive::Prop
pub enum Prop<T: 'static> {
    Static(T),
    Dynamic(Rc<dyn Fn() -> T>),
}
impl<T: 'static> Prop<T> {
    pub fn get(&self) -> T where T: Clone;
    pub fn map<U: 'static>(self, f: impl Fn(T) -> U + 'static) -> Prop<U>;
    pub fn is_static(&self) -> bool;
    pub fn bind(self, apply: impl FnMut(T) + 'static) -> Option<Effect>;
}
impl<T: Clone + 'static> Clone for Prop<T> {}
impl<T: Debug + 'static> Debug for Prop<T> {}

// @section shellous_reactive::ReadSignal
pub struct ReadSignal<T: 'static> { .. }
impl<T: 'static> ReadSignal<T> {
    pub fn subscribe(&self, f: impl FnMut(&T) + 'static) -> Binding;
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R;
    pub fn with_untracked<R>(&self, f: impl FnOnce(&T) -> R) -> R;
    pub fn get(&self) -> T where T: Clone;
    pub fn get_untracked(&self) -> T where T: Clone;
    pub fn is_alive(&self) -> bool;
}
impl<T: 'static> Clone for ReadSignal<T> {}
impl<T: 'static> Copy for ReadSignal<T> {}
impl<T: 'static> Debug for ReadSignal<T> {}
impl<T: 'static> From<Signal<T>> for ReadSignal<T> {}

// @section shellous_reactive::Signal
pub struct Signal<T: 'static> { .. }
impl<T: 'static> Signal<T> {
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R;
    pub fn with_untracked<R>(&self, f: impl FnOnce(&T) -> R) -> R;
    pub fn get(&self) -> T where T: Clone;
    pub fn get_untracked(&self) -> T where T: Clone;
    pub fn set(&self, value: T);
    pub fn set_if_changed(&self, value: T) -> bool where T: PartialEq;
    pub fn update(&self, f: impl FnOnce(&mut T));
    pub fn subscribe(&self, f: impl FnMut(&T) + 'static) -> Binding;
    pub fn read_only(&self) -> ReadSignal<T>;
    pub fn is_alive(&self) -> bool;
    pub fn dispose(self);
}
impl Signal<bool> {
    pub fn toggle(&self);
}
impl<T: 'static> Clone for Signal<T> {}
impl<T: 'static> Copy for Signal<T> {}
impl<T: 'static> Debug for Signal<T> {}

// @section shellous_reactive::StoredValue
pub struct StoredValue<T: 'static>(_);
impl<T: 'static> StoredValue<T> {
    pub fn new(value: T) -> Self;
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R;
    pub fn get(&self) -> T where T: Clone;
    pub fn is_alive(&self) -> bool;
}
impl<T: 'static> Clone for StoredValue<T> {}
impl<T: 'static> Copy for StoredValue<T> {}
impl<T: 'static> Debug for StoredValue<T> {}
