# 008. Web-first Leptos client

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

The game mixes long, selectable text (lessons, chat, menus) with a drawn
world (map, characters, battles). It must be Rust, load quickly, work on
phones, and be easy to share as a link.

## Decision

- **Web first.** The invite is a link and updates are instant. A desktop app
  with Tauri, reusing the client, comes later.
- **Leptos with client-side rendering** (`leptos` with the `csr` feature)
  renders the HTML interface. The map, characters and battles are drawn in
  Rust on a `<canvas>`, in code, as in the Atlas RPG.
- The client is compiled to WebAssembly and built with Trunk.
- Rejected: Bevy (weak for long text, heavy on phones), a TypeScript client
  (everything written twice), and Dioxus or Yew (similar, with less material).

## Consequences

- **Rule:** keep the initial download light. CI reports the `.wasm` size on
  every run, and a new client dependency must say in its pull request what
  it adds to that size.
- **Rule:** reach browser APIs through a thin layer (today `web-sys` calls in
  `crates/client/src/net.rs` and `scene.rs`), so a Tauri app stays possible.
- **Rule:** every visible text comes from a Fluent key in
  `crates/client/locales/` (PT and EN), never hard-coded.
- Code: `crates/client/src/app.rs` (Leptos), `scene.rs` (canvas) and
  `crates/client/Trunk.toml`.

## Links

- Spec, sections 5 and 12.4.
- PR #4 (client) and PR #5 (CI, `.wasm` size report).
