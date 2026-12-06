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
pnpm build                                # -> dist/
pnpm check:snippets                       # compile the code snippets
SHELLOUS_SRC=../shellous pnpm build       # document a local, unreleased shellous
SHELLOUS_VERSION=0.1.0 pnpm build         # document a specific release
pnpm preview                              # serve dist/ at http://localhost:4321
```

Without entering the shell first: `nix develop --command pnpm build`.

| Script | Does |
| --- | --- |
| `pnpm sync` | Resolve the shellous source and write `.cache/shellous.json` (the other scripts run it first) |
| `pnpm dev` | Astro dev server (resolves shellous only if `.cache/shellous.json` is missing; `pnpm sync` refreshes it) |
| `pnpm build` | Build the site into `dist/` |
| `pnpm check:snippets` | `cargo check` every file in `snippets/examples/` against the same shellous |
| `pnpm preview` | Serve `dist/` |

## Content from shellous

The site documents the **latest shellous release on crates.io**. `scripts/shellous-src.mjs` asks crates.io for it, lets cargo download it, and records where everything is in `.cache/shellous.json`. Set `SHELLOUS_SRC` to a local workspace to preview docs for unreleased changes, or `SHELLOUS_VERSION` to pin a release.

Filled in from that source at build time, so they never need editing:

| What | Where it comes from |
| --- | --- |
| Version numbers (`{{version}}`, `{{req}}` in Markdown) | The resolved release |
| Full sources and excerpts on the example pages | `examples/bar.rs`, `examples/wallpaper.rs` of the published crate |
| Cargo features table | `[features]` of shellous's `Cargo.toml` and the comment above each feature |
| Crate tables (API page, landing page) | Each crate's Cargo `description` |
| Facade modules (API page) | `pub mod` / `pub use … as …` in shellous's `src/lib.rs` |
| `shellous msg` usage text | `USAGE` in `shellous-ipc/src/client.rs` |
| Landing page quick start | The first example in shellous's `src/lib.rs` docs |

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

Excerpts are found by item name or by text anchors, not line numbers. If one disappears from the source, the build fails and names the page.

**Snippets.** Longer code samples in the guides live in `snippets/examples/*.rs`, are included into the pages from there, and are compiled by `pnpm check:snippets` against the documented release, in CI before every deploy. A breaking API change therefore stops the deploy instead of publishing code that no longer compiles. `// docs:start name` … `// docs:end` marks the part of a file a page shows. `snippets/examples/fragments.rs` collects small one-liners from the guides: it is only compiled, not included.

**Still manual:** the prose, short inline code in the text, and the small code strings on the landing page (`src/pages/index.astro`, `src/components/BarDemo.svelte`). The Cargo `description` of each crate shows on the landing page and the API page, so keep those in good shape in shellous.

## Layout

```text
flake.nix                      dev shell (node, pnpm, cargo, wayland)
astro.config.mjs               Starlight config, sidebar, code theme
scripts/shellous-src.mjs       resolves the documented shellous (crates.io or local)
src/plugins/                   reads that source and fills the Markdown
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

- on every push to `main`, and on manual runs;
- when shellous sends a `repository_dispatch` of type `shellous-released`;
- weekly, as a safety net.

One-time setup on GitHub:

1. Create the repository `shellous/shellous.github.io` and push this repository to it.
2. **Settings → Pages → Build and deployment → Source: GitHub Actions.**
3. In shellous, commit `.github/workflows/notify-site.yml`. Create a fine-grained personal access token with access to `shellous/shellous.github.io` and **Contents: Read and write**, and store it in the shellous repository as the Actions secret `SITE_DISPATCH_TOKEN`.

### Releasing shellous

1. `cargo publish` the crates.
2. Push a tag `vX.Y.Z`.

The notify workflow waits until crates.io has that version, then triggers a deploy. The site then shows the new version, example sources, features and crates. If a snippet no longer compiles, the deploy stops and the Actions log names the file to fix.

## Licenses

Website content: MIT, like shellous. Violet Sans is © The Violet Sans Project Authors, used under the SIL Open Font License 1.1 (`public/fonts/VioletSans-LICENSE.txt`).
