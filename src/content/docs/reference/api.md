---
title: API reference
description: Rustdoc for every shellous crate, on docs.rs.
---

The complete API is documented with Rustdoc on [docs.rs](https://docs.rs/shellous), built for every release. This site documents shellous {{version}}. Start with the facade crate: it re-exports everything a shell normally needs, and its docs.rs page lists every re-export.

<a class="api-cta" href="https://docs.rs/shellous/{{version}}/shellous/">Open the <code>shellous</code> docs on docs.rs →</a>

For every public signature on one page, without the docs, see the [cheatsheet](/cheatsheet/).

## Crates

<!-- shellous:crates -->

## Prelude

`use shellous::prelude::*;` imports what writing a shell usually needs: the app, surfaces, views and their layout, paint and animation types, signals and memos, input and background tasks. Lower-level items (the `Ui` driver, raw Wayland events, reactive internals) stay at the crate root and in its modules, and names that often clash with other crates (`Error`, `Rect`) are left out.

## Modules

Items that the facade does not re-export at the top level are reachable through its modules:

<!-- shellous:modules -->
