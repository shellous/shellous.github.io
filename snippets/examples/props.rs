fn main() {
    // docs:start
    use shellous::reactive::{IntoProp, Prop};
    use shellous::signal;

    fn width<M>(w: impl IntoProp<u32, M>) -> Prop<u32> { w.into_prop() }

    let n = signal(3);
    assert!(width(10).is_static());
    assert_eq!(width(n).get(), 3);
    assert_eq!(width(move || n.get() * 2).get(), 6);
    // docs:end
}
