---
title: Installation
description: Toolchain, system libraries, the crate and its features.
---

## Requirements

- **Rust 1.88 or newer.** The workspace uses edition 2024 and let-chains. No `rust-version` is declared yet, so use a current stable toolchain.
- **A Wayland compositor with `zwlr_layer_shell_v1`** for bars and panels (Hyprland, Sway, river, niri, Wayfire, labwc and most wlroots-based compositors). `xdg_wm_base` is used for plain windows.
- **System libraries:**

| Library | How it is used | Required |
| --- | --- | --- |
| `libwayland-client` | Linked at build time (`wayland-backend` with `client_system`). `pkg-config` must find it. | yes |
| `libEGL.so.1` (glvnd) + a Mesa or NVIDIA driver | Loaded at runtime with `dlopen`. glvnd then loads the vendor driver. | yes |
| `libxkbcommon.so.0` | Loaded at runtime with `dlopen` for keymaps. Without it, keys still arrive with their evdev code only (`Keysym::NoSymbol`, no text). | optional |

On Debian or Ubuntu that is `libwayland-dev libegl1 libxkbcommon0 pkg-config`. On Arch it is `wayland libglvnd libxkbcommon pkgconf`. On Fedora it is `wayland-devel libglvnd-egl libxkbcommon pkgconf-pkg-config`.

## Add the crate

shellous is on [crates.io](https://crates.io/crates/shellous). Add it with `cargo add shellous`, or by hand:

```toml title="Cargo.toml"
[package]
name = "my-shell"
version = "0.1.0"
edition = "2024"

[dependencies]
shellous = "0.1"
```

To follow unreleased changes on `main`, depend on git instead:

```toml
shellous = { git = "https://github.com/shellous/shellous" }
```

Pin a revision with `rev = "<commit>"` to keep such builds reproducible.

### Cargo features

| Feature | Default | What it adds |
| --- | --- | --- |
| `logging` | yes | Ready-made log output through `shellous::logging::init()`. Turn it off to install your own `tracing` subscriber. |
| `battery` | yes | The [battery service](/services/battery/) (`BatteryService`): sysfs plus kernel uevents. |
| `hyprland` | yes | The Hyprland backend of the [compositor service](/services/compositor/), and [actions](/ipc/actions/) offered as Hyprland global shortcuts. Without it, actions still work through `shellous msg` on every compositor. |

A minimal build without the extras:

```toml
shellous = { version = "0.1", default-features = false }
```

### The `shellous` command

Actions are triggered with the `shellous` command line tool from the `shellous-ipc` crate. Install it once:

```sh
cargo install shellous-ipc
```

This installs a binary named `shellous`. See [The shellous command](/ipc/cli/).

## Nix

The shellous repository has a flake with a development shell. A project using shellous needs the same inputs. `libEGL` and `libxkbcommon` are loaded with `dlopen`, so they must be on the library path:

```nix title="flake.nix"
{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = {nixpkgs, ...}: let
    system = "x86_64-linux";
    pkgs = import nixpkgs {inherit system;};
  in {
    devShells.${system}.default = pkgs.mkShell {
      nativeBuildInputs = with pkgs; [pkg-config];
      buildInputs = with pkgs; [wayland libglvnd libxkbcommon];
      packages = with pkgs; [rustc cargo clippy rustfmt];
      # libEGL.so.1 (glvnd) and libxkbcommon.so.0 are dlopen'ed at runtime.
      # glvnd then loads the vendor driver (mesa/nvidia) from /run/opengl-driver.
      LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [wayland libglvnd libxkbcommon]);
    };
  };
}
```

## Logging

With the `logging` feature, call `shellous::logging::init()` first thing in `main`. The `SHELLOUS_LOG` environment variable picks levels in the usual `tracing` filter syntax:

```sh
SHELLOUS_LOG=debug cargo run
SHELLOUS_LOG=info,shellous_wayland=trace cargo run
SHELLOUS_LOG=off cargo run
```

## Run the examples

The repository has two complete examples:

```sh
git clone https://github.com/shellous/shellous
cd shellous
cargo run --example bar        # a bar on every monitor
cargo run --example wallpaper  # wallpapers from ~/wallpapers and a picker
```

They are walked through in [Examples](/examples/bar/).

:::tip[Hybrid laptops]
On machines with an integrated and a discrete GPU, shellous picks the EGL vendor of the GPU the compositor renders on, so the NVIDIA driver is not mapped into a shell that renders on the iGPU. It does this by setting `__EGL_VENDOR_LIBRARY_FILENAMES` in `App::new`, so create the `App` before starting other threads. If you set `__EGL_VENDOR_LIBRARY_FILENAMES` or `__EGL_VENDOR_LIBRARY_DIRS` yourself, shellous leaves them alone.
:::

:::note[Logging macros in examples]
Some snippets in these docs, like the bundled examples, log with `tracing::info!` and `tracing::warn!`. shellous logs through [`tracing`](https://docs.rs/tracing) but does not re-export it, so add `tracing = "0.1"` to your dependencies to use the macros yourself.
:::
