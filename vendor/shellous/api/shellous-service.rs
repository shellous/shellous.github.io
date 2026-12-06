// @section shellous_service::Service
pub trait Service: 'static {
    type Handle: Clone + 'static;
    type Error: Error + 'static;
    const NAME: &'static str;
    fn start<D: 'static>(self, handle: &LoopHandle<'static, D>) -> Result<Self::Handle, Self::Error>;
}
