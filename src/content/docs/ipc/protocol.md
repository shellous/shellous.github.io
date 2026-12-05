---
title: Protocol
description: Socket paths and the wire format of the shellous IPC, and the Server and client APIs.
---

The IPC is deliberately small: a Unix socket per shell, one request per connection, NUL-separated fields. Anything that can open a Unix socket can talk to a shell, without the `shellous` command.

## Sockets

Each shell listens on:

```text
$XDG_RUNTIME_DIR/shellous/<display>/<app-id>.sock
```

`<display>` is the shell's `WAYLAND_DISPLAY` (default `wayland-0`, with `/` replaced by `_`), so a key bound in a compositor reaches the shells of that compositor session only. The directory is created with mode `0700`. An empty or unset `XDG_RUNTIME_DIR` is an error: there is nowhere to put the socket.

When a shell starts and a live server already answers on its path, the app id is taken. A stale socket file left by a crash is replaced.

## Wire format

The client writes NUL-separated fields, then shuts down its writing side. The server answers and closes the connection.

| Request | Bytes | Reply |
| --- | --- | --- |
| Run an action | `run␀<action>[␀<arg>…]` | `ok\n` followed by the action's output (empty for now), or `unknown\n` |
| List actions | `list` | `ok\n` followed by one `<action>\t<description>\n` line per action |

Any other failure replies `error: <message>\n`. Requests must be UTF-8 and at most 64 KiB (`MAX_REQUEST`). Clients read at most 1 MiB of reply (`MAX_REPLY`). A server serves at most 16 connections at once.

From a shell script, with `socat`:

```sh
sock="$XDG_RUNTIME_DIR/shellous/$WAYLAND_DISPLAY/wallpaper.sock"
printf 'run\0wallpapers\0next' | socat - "UNIX-CONNECT:$sock"
```

## Library API

`shellous::ipc` (the `shellous-ipc` crate) has both sides. The client and the command need nothing but `std`. The server needs the `server` feature, which the `shellous` facade enables.

```rust
use shellous::ipc::{Reply, Request, client, socket_path};

let path = socket_path("wallpaper")?;
let reply = client::request(&path, &Request::Run { action: "wallpapers".into(), args: vec!["next".into()] })?;
assert_eq!(reply, Reply::Ok(String::new()));

for shell in client::running()? {
    println!("{} at {}", shell.app_id, shell.path.display());
}
```

| Item | |
| --- | --- |
| `Request::{Run { action, args }, List}` | With `encode()` and `decode(bytes)` |
| `Reply::{Ok(String), Unknown, Error(String)}` | With `encode()` and `decode(bytes)` |
| `socket_dir()`, `socket_path(app_id)` | Where sockets live |
| `default_app_id()` | The executable's name if valid, else `"shellous"` |
| `is_valid_name(name)`, `validate_name(name)` | 1–64 of `A-Z a-z 0-9 . _ -`, starting with a letter or digit |
| `client::request(path, &request)` | Blocking, with 2 s timeouts |
| `client::running()`, `client::running_in(dir)` | Socket files found, sorted by app id; may include dead sockets |
| `client::cli(args)` | The `shellous` command line |
| `Server::bind(handle, path, handler)` | Listens on a calloop loop; `handler: FnMut(Request, &mut D) -> Reply`. Dropping the server removes the socket. |

`App` uses `Server` internally for [actions](/ipc/actions/). You only need it directly outside `App`, in any calloop program.

`IpcError` covers `NoRuntimeDir`, `InvalidName`, `Taken` (another shell with that app id is running), `Io` and `Protocol`.
