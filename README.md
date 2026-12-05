# shellous.github.io

The website of [shellous](https://github.com/shellous/shellous): a landing page, the documentation, examples and the Rustdoc API reference. It is built with [Astro](https://astro.build), [Starlight](https://starlight.astro.build) and [Svelte 5](https://svelte.dev), and is fully static.

## Requirements

- [Nix](https://nixos.org) with flakes enabled. The dev shell (`flake.nix`) provides Node.js 22, pnpm, and Rust with `pkg-config` and `wayland` for the API reference. Nothing is installed system-wide.
- The shellous Rust workspace next to this repository (`../shellous`), or anywhere you point `SHELLOUS_SRC` to. It is only needed for the API reference.

## Run locally

```sh
nix develop          # or `direnv allow` (uses .envrc)
pnpm install
pnpm dev             # http://localhost:4321, live reload
```

`pnpm dev` serves the landing page and docs. The Rustdoc reference under `/api/` is produced only by a build.

## Build

```sh
pnpm build                          # site + Rustdoc  ->  dist/
SKIP_API=1 pnpm build               # site only (no Rust needed)
SHELLOUS_SRC=/path/to/shellous pnpm build
pnpm preview                        # serve dist/ at http://localhost:4321
```

Without entering the shell first: `nix develop --command pnpm build`.

| Script | Does |
| --- | --- |
| `pnpm dev` | Astro dev server |
| `pnpm build` | `astro build`, then `scripts/build-api.mjs` |
| `pnpm build:site` | `astro build` only |
| `pnpm build:api` | `cargo doc --no-deps --workspace --lib` on `$SHELLOUS_SRC`, copied to `dist/api/` (run after `build:site`) |
| `pnpm preview` | Serve `dist/` |

## Layout

```text
flake.nix                   dev shell (node, pnpm, cargo, wayland)
astro.config.mjs            Starlight config, sidebar, code theme
src/pages/index.astro       landing page
src/components/             BarDemo.svelte (the one client-side island), Features.svelte (static)
src/content/docs/           documentation (Markdown)
src/styles/                 theme tokens (light/dark) and fonts
public/fonts/               Satoshi (ITF Free Font License)
scripts/build-api.mjs       Rustdoc build
.github/workflows/deploy.yml  GitHub Pages deployment
```

Code examples in the docs are written against the shellous source. Snippets that are not copied from it verbatim have been compile-checked against it. When the shellous API changes, check `src/content/docs/` too.

## Deployment

`.github/workflows/deploy.yml` builds and deploys on every push to `main`, on manual runs, and on a `repository_dispatch` event of type `shellous-updated`. It checks out `shellous/shellous` for the API reference and runs everything through `nix develop`.

One-time setup on GitHub:

1. Create the repository `shellous/shellous.github.io` and push this repository to it.
2. **Settings → Pages → Build and deployment → Source: GitHub Actions.**
3. If `shellous/shellous` is private, add a secret `SHELLOUS_READ_TOKEN` (a fine-grained token with read access to its contents).

To rebuild the docs when shellous changes, the shellous repository can send:

```sh
gh api repos/shellous/shellous.github.io/dispatches -f event_type=shellous-updated
```

## Licenses

Website content: MIT, like shellous. Satoshi is © Indian Type Foundry, used under the ITF Free Font License (`public/fonts/Satoshi-LICENSE.txt`).
