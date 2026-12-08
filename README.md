# shellous.github.io

The website of [shellous](https://github.com/shellous/shellous): a landing page, the documentation and examples. It is built with [Astro](https://astro.build), [Starlight](https://starlight.astro.build) and [Svelte 5](https://svelte.dev), and is fully static. The API reference is on [docs.rs](https://docs.rs/shellous).

## Requirements

[Nix](https://nixos.org) with flakes enabled. The dev shell (`flake.nix`) provides Node.js 22, pnpm, and Rust with `pkg-config` and `wayland` for checking the code snippets. Nothing is installed system-wide.

## Run locally

```sh
nix develop          # or `direnv allow` (uses .envrc)
pnpm install
pnpm dev             # http://localhost:4321, live reload
```

## Build

```sh
pnpm build                                # -> dist/ (no network needed)
pnpm check:snippets                       # compile the code snippets
pnpm preview                              # serve dist/ at http://localhost:4321
```

Without entering the shell first: `nix develop --command pnpm build`.

| Script | Does |
| --- | --- |
| `pnpm sync` | Refresh `vendor/shellous` from a shellous release (manual; see below) |
| `pnpm dev` | Astro dev server |
| `pnpm build` | Build the site into `dist/` |
| `pnpm check:snippets` | `cargo check` every file in `snippets/examples/` against the vendored shellous version |
| `pnpm preview` | Serve `dist/` |

## Content from shellous

The site documents the shellous release **vendored in `vendor/shellous/`**, which is committed. The build reads only that copy and never contacts crates.io, so a new shellous release cannot change or break the site on its own.

```text
vendor/shellous/shellous.json   version, features, usage text, modules, crate list
vendor/shellous/examples/*.rs   the example sources (bar.rs, wallpaper.rs, clipboard.rs)
vendor/shellous/src/lib.rs      the facade's lib.rs (landing page example, modules)
vendor/shellous/api/*.rs        every crate's public API as declarations (the cheatsheet)
```

**Updating to a new release** is a deliberate step:

```sh
pnpm sync                                 # latest crates.io release
SHELLOUS_VERSION=0.2.0 pnpm sync          # or a specific release
SHELLOUS_SRC=../shellous pnpm sync        # or a local, unreleased workspace (don't commit this one)
git diff vendor/                          # review what changed
pnpm check:snippets && pnpm build         # fix any snippet or excerpt anchor that broke
git commit -am "docs: shellous X.Y.Z"
```

Filled in from the vendored copy at build time:

| What | Where it comes from |
| --- | --- |
| Version numbers (`{{version}}`, `{{req}}` in Markdown) | The vendored release |
| Full sources and excerpts on the example pages | `examples/bar.rs`, `examples/wallpaper.rs`, `examples/clipboard.rs` of the vendored crate |
| Cargo features table | `[features]` of shellous's `Cargo.toml` and the comment above each feature |
| Crate tables (API page, landing page) | Each crate's Cargo `description` |
| Facade modules (API page) | `pub mod` / `pub use … as …` in shellous's `src/lib.rs` |
| `shellous msg` usage text | `USAGE` in `shellous-ipc/src/client.rs` |
| Landing page quick start | The first example in shellous's `src/lib.rs` docs |
| Cheatsheet (`/cheatsheet/`) | Every public item of every crate, from rustdoc's JSON output |

In Markdown, that looks like this (`src/plugins/markdown-shellous.mjs` has the full list):

````md
```rust include="examples/bar.rs" item="fn workspace"
```
```rust include="examples/wallpaper.rs" from="match key.keysym {"
```
```rust include="snippets/launcher.rs"
```
<!-- shellous:features -->
````

Excerpts are found by item name or by text anchors, not line numbers. If one disappears after a `pnpm sync`, the build fails and names the page, locally, before anything is committed.

**Snippets.** Longer code samples in the guides live in `snippets/examples/*.rs`, are included into the pages from there, and are compiled by `pnpm check:snippets` against exactly the vendored version (`shellous = "=X.Y.Z"`), in CI before every deploy. The font they embed is in `snippets/assets/`. `// docs:start name` … `// docs:end` marks the part of a file a page shows. `snippets/examples/fragments.rs` collects small one-liners from the guides: it is only compiled, not included.

**Cheatsheet.** `pnpm sync` runs rustdoc with JSON output on each crate (`RUSTC_BOOTSTRAP=1` lets the stable toolchain do that) and `scripts/api-sheet.mjs` turns it into Rust declarations without bodies or docs, one file per crate in `vendor/shellous/api/`. Because rustdoc sees macro-expanded code, macro-generated methods are included. API changes show up in `git diff vendor/`. `src/pages/cheatsheet.astro` renders the files, one box per type, trait and module, split at their `// @section` lines. Modules listed in `collapse` in `scripts/sync-shellous.mjs` (the generated GL bindings) show as one line.

**Still manual:** the prose, short inline code in the text, and the small code strings on the landing page (`src/pages/index.astro`, `src/components/BarDemo.svelte`). The Cargo `description` of each crate shows on the landing page and the API page, so keep those in good shape in shellous.

## Layout

```text
flake.nix                      dev shell (node, pnpm, cargo, wayland)
astro.config.mjs               Starlight config, sidebar, code theme
vendor/shellous/              the documented shellous content (committed; refreshed by `pnpm sync`)
scripts/sync-shellous.mjs      `pnpm sync`: refreshes vendor/shellous from crates.io or a local workspace
scripts/snippet-crate.mjs      writes the crate `pnpm check:snippets` compiles
scripts/api-sheet.mjs          rustdoc JSON -> declarations, for the cheatsheet
src/plugins/                   reads vendor/shellous and fills the Markdown
snippets/examples/             compile-checked code samples included by the docs
src/pages/index.astro          landing page
src/components/                BarDemo.svelte (the one client-side island), Features.svelte (static)
src/content/docs/              documentation (Markdown)
src/styles/                    theme tokens (light/dark) and fonts
public/fonts/                  Violet Sans (SIL Open Font License 1.1)
.github/workflows/deploy.yml   GitHub Pages deployment
```

## Deployment

`.github/workflows/deploy.yml` checks the snippets, builds and deploys:

on every push to `main` and on manual runs. Nothing outside this repository triggers or affects a deploy.

One-time setup on GitHub:

1. Create the repository `shellous/shellous.github.io` and push this repository to it.
2. **Settings → Pages → Build and deployment → Source: GitHub Actions.**

### Releasing shellous

1. `cargo publish` the crates.
2. In this repository: `pnpm sync`, fix whatever `pnpm check:snippets` / `pnpm build` report, commit and push.

## Licenses

Website content: MIT, like shellous. Violet Sans is © The Violet Sans Project Authors, used under the SIL Open Font License 1.1 (`public/fonts/VioletSans-LICENSE.txt`).
