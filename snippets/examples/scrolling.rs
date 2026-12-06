fn main() {
    // docs:start
    use shellous::{ScrollHandle, column, fill, rect, scroll_y, signal, text};

    let list = scroll_y(column().gap(4).children((0..100).map(|i| text(format!("item {i}")))))
        .height(fill());

    // Keyboard selection that keeps the selected row on screen.
    let selected = signal(0usize);
    let rows = scroll_y(column().children(
        (0..100).map(move |i| rect().height(40).scroll_into_view(move || selected.get() == i)),
    ))
    .height(fill());

    // Jumping from code: a handle, given to one scroll box.
    let top = ScrollHandle::new();
    let log = scroll_y(column()).height(fill()).handle(top);
    top.to_y(0.0); // e.g. from a key handler
    // docs:end
    let _ = (list, rows, log);
}
