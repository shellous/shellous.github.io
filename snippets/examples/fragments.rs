//! Small fragments from the guide pages. They are not included into the docs;
//! this file only checks that the APIs they use still exist.
#![allow(unused)]
use std::time::Duration;
use shellous::*;

const BASE: Rgba = Rgba::hex(0x1e1e2eff);
const DIM: Rgba = BASE.with_alpha(0.8);
const SURFACE: Rgba = Rgba::hex(0x313244ff);
const SLIDE: Transition = Transition::tween(Duration::from_millis(280), Easing::OutBack);

#[derive(Clone, PartialEq)]
struct Notification { id: u32, summary: String }

fn panel() -> Element {
    row().height(32).padding((10, 0)).gap(8).align(Align::Center).background(Rgba::hex(0x1e1e2eff))
}
fn clock(time: shellous::Signal<String>) -> impl View {
    panel().child(text(time).font_size(13))
}

fn by_hand() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new()?;
    let id = app.shell().create_surface(
        LayerConfig::builder("panel").layer(Layer::Top).anchor(LayerAnchor::VERTICAL | LayerAnchor::LEFT).size(Size::new(48, 0)).build()?,
    )?;
    app.shell().mount(id, || column().background(Rgba::hex(0x1e1e2eff)))?;
    let settings = ToplevelConfig::builder().title("Shell settings").app_id("my-shell-settings").min_size(480, 320).max_size(1200, 900);
    let bar = LayerConfig::builder("my-bar").layer(Layer::Top).anchor(LayerAnchor::HORIZONTAL | LayerAnchor::TOP)
        .size(Size::new(0, 32)).margin(Margin::new(8, 8, 0, 8)).exclusive_zone(32).keyboard_interactivity(KeyboardInteractivity::None);
    app.run()?;
    Ok(())
}

fn views() {
    let mid = Rgba::new(0.5, 0.5, 0.5, 1.0);
    let blend = Rgba::BLACK.lerp(Rgba::WHITE, 0.25);
    let list = column().gap(4).children(["one", "two", "three"].map(text));
    let count = signal(0);
    let hovered = signal(false);
    text("static");
    text(move || format!("{} new", count.get()));
    rect().width(40);
    rect().width((move || if hovered.get() { 40 } else { 20 }).spring());
    row().width(fill()).child(rect().width(pct(30))).child(rect().width(fill())).child(rect().width(48));
    row().child(text("left")).child(spacer()).child(text("right"));
    row().justify(Justify::SpaceBetween).align(Align::Center).child(text("workspaces")).child(text("12:30")).child(text("battery"));
    zstack().size(40, 40).child(text("icon")).child(text("3").align_self((Align::End, Align::Start)));
    rect().size(120, 32).background(Rgba::hex(0x1e1e2eff)).radius(Corners::bottom(14.0)).border(1.5, Rgba::hex(0x45475aff));
    let size_signal = signal(Length::Px(3.0));
    let wide = signal(true);
    rect().width(20); rect().width(20.5); rect().width(pct(50.0)); rect().width(size_signal);
    rect().width(move || if wide.get() { 40 } else { 20 });
    rect().width(move || 20);
    let visible = signal(true); let open = signal(true);
    rect().opacity((move || if visible.get() { 1.0 } else { 0.0 }).tween(200));
    rect().translate_y((move || if open.get() { 0.0 } else { -40.0 }).spring_with(Spring::bouncy()));
    let outline = move || if hovered.get() { 2.0 } else { 0.0 };
    let outline_color = move || if hovered.get() { BASE } else { SURFACE };
    rect().border(outline.tween(120), outline_color.tween(120));
    row().width(fit().animate(motion::NORMAL));
    rect().size(80, 24).radius(8)
        .background((move || if hovered.get() { Rgba::hex(0x45475aff) } else { Rgba::hex(0x313244ff) }).animate(motion::FAST))
        .on_hover(move |h| hovered.set(h)).on_click(move || println!("clicked"));
    let muted = signal(false); let volume = signal(3);
    either(muted, || text("muted"), move || text(move || format!("{}%", volume.get())));
    let notifications = signal(Vec::<Notification>::new());
    each(notifications, |n| n.id, |n| {
        row().padding(12).background(SURFACE).radius(10)
            .child(text(move || n.with(|n| n.summary.clone())))
            .enter(look().opacity(0.0).translate_y(-12.0), motion::NORMAL)
            .exit(look().opacity(0.0), motion::FAST)
    });
}

fn font() -> Result<(), FontError> {
    static UI_FONT: &[u8] = include_bytes!("../assets/VioletSans-Regular.otf");
    set_default_font(Font::from_static(UI_FONT)?);
    let mono = Font::from_path("/x.ttf")?;
    let code = text("fn main()").font(&mono);
    Ok(())
}

fn reactive() {
    let open = signal(false);
    open.toggle();
    let ((kept, scoped), root) = create_root(|| (detached(|| signal(1)), signal(2)));
    root.dispose();
    assert!(kept.is_alive() && !scoped.is_alive());
    let files = StoredValue::new(vec!["a.jpg".to_owned()]);
    let n = files.with(Vec::len);
    let on_click = move || println!("{:?}", files.get());
    let status: Option<shellous::battery::Status> = None;
    let entry: Option<shellous::clipboard::Entry> = None;
    let ws: Option<shellous::compositor::WorkspaceId> = None;
    open.set_if_changed(true);
    let current = signal(String::new());
    effect(move || {
        let path = current.get();
        on_cleanup(|| eprintln!("next"));
    });
    let s = signal(0);
    let ((), owner) = create_root(|| {
        effect(move || { s.get(); on_cleanup(|| println!("cleanup")); });
    });
    s.set(1); owner.dispose(); s.set(2);
    batch(|| (1..=100).for_each(|i| s.set(i)));
    let lines = signal(0usize);
    spawn_blocking(
        || std::fs::read_to_string("/var/log/big.log").map(|s| s.lines().count()).unwrap_or(0),
        move |n| lines.set(n),
    );
    let st = shellous::reactive::graph_stats();
    let _ = (st.signals, st.runs);
}

fn wm_title(wm: Compositor) -> impl View {
    let window = wm.active_window();
    let title = memo(move || window.with(|w| w.as_ref().map(|w| w.title.clone()).filter(|t| !t.is_empty())));
    keyed(title, |title| {
        text(title).font_size(12).enter(look().opacity(0.0), motion::SLOW).exit(look().opacity(0.0), motion::FAST)
    })
}

fn tasks_and_images() {
    use std::path::PathBuf;
    use shellous::task::{Priority, resource_with, tune_allocator};
    tune_allocator(false);
    spawn_io(
        || std::fs::read("wall.jpg"),
        |bytes| {
            let Ok(bytes) = bytes else { return };
            spawn_blocking(move || Image::from_bytes_scaled(&bytes, Size::new(1920, 1080), Fit::Cover), |image| {
                let _ = image;
            });
        },
    );
    let wallpaper = signal(Some(PathBuf::from("wall.jpg")));
    let view = image_file(wallpaper).size(320, 180).radius(12);
    let thumb = image_file(Some(PathBuf::from("a.png"))).size(224, 126);
    let cached = thumbnail_file(Some(PathBuf::from("photo.jpg"))).size(224, 126).radius(8);
    let seen = signal(None::<Visible>);
    let picture = resource_with(
        move || if seen.get().is_some_and(|v| v.on_screen) { Priority::Normal } else { Priority::Low },
        move || seen.get().filter(|v| v.near).map(|v| v.size),
        |size| size.and_then(|size| Image::open_scaled("a.png", size, Fit::Cover).ok()),
    );
    let wanted = signal(None::<Size>);
    let watched = image(None).size(224, 126).on_visible(move |v| {
        wanted.set_if_changed(v.near.then_some(v.size));
    });
    let task = spawn_blocking(|| (), |()| {});
    task.set_priority(Priority::High);
    let _ = (task.is_pending(), Priority::default());
}

fn osd(level: ReadSignal<u8>) -> impl View {
    let shown = signal(true);
    timeout(Duration::from_secs(2), move || shown.set(false));
    show(shown, move || text(move || format!("{}%", level.get())))
}

fn timers() {
    let ticks = signal(0u32);
    let every: Timeout = interval(Duration::from_secs(5), move || ticks.update(|n| *n += 1));
    let _ = every.is_pending();
    every.cancel();
}

fn battery_cfg() { let _ = BatteryService::default().refresh(Some(Duration::from_secs(30))).sysfs_root("/sys/class/power_supply"); }

fn main() {}
