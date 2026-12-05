---
title: The shellous command
description: shellous msg runs actions in running shells; shellous list shows them.
---

The `shellous` binary (from the `shellous-ipc` crate) is how scripts and key bindings talk to running shells. Install it with:

```sh
cargo install shellous-ipc
```

## Usage

<!-- shellous:usage -->

### `shellous msg`

Sends the action to **every** running shell in this Wayland session that offers it. Shells that do not know the action are skipped silently, as are dead sockets left by crashed shells. `-i <app-id>` (or `--instance`) targets one shell.

```sh
shellous msg launcher
shellous msg volume up
shellous msg -i bar reload
```

### `shellous list`

Prints each running shell's app id, then its actions and their descriptions:

```text
$ shellous list
wallpaper
  wallpapers           Open or close the wallpaper picker
```

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Done |
| `1` | Nothing ran, or a shell failed |
| `2` | Bad usage |

Errors name the problem, for example: `no running shell offers action 'x' (see `shellous list`)` or `no running shell with app id 'x'`.

## In your own binary

The command line is a library function, so your shell's own binary can offer the same commands:

```rust include="snippets/cli.rs"
```
