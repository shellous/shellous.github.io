fn main() -> Result<(), Box<dyn std::error::Error>> {
    // docs:start
    use shellous::ipc::{Reply, Request, client, socket_path};

    let path = socket_path("wallpaper")?;
    let reply = client::request(&path, &Request::Run { action: "wallpapers".into(), args: vec!["next".into()] })?;
    assert_eq!(reply, Reply::Ok(String::new()));

    for shell in client::running()? {
        println!("{} at {}", shell.app_id, shell.path.display());
    }
    // docs:end
    Ok(())
}
