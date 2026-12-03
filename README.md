# Lambdaria

**Learn programming in a multiplayer pixel-art RPG, written in Rust end to end.**

[![ci](https://github.com/e-manuelb/lambdaria/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/e-manuelb/lambdaria/actions/workflows/ci.yml)
[![Code: MIT OR Apache-2.0](https://img.shields.io/badge/code-MIT%20OR%20Apache--2.0-blue)](#licenses)
[![Lessons: CC BY-SA 4.0](https://img.shields.io/badge/lessons-CC%20BY--SA%204.0-lightgrey)](content/LICENSE)

## What it is

Lambdaria is an open-source browser RPG for learning programming. When it is
built, masters on islands will teach lessons, and players will study together,
chat and face each other in quiz duels. The server, the shared code (the
protocol today, the game rules later) and the browser client (compiled to
WebAssembly) are all written in Rust, and the code is meant to be read as
study material.

## Status

**Pre-alpha: nothing is playable yet.** What works today:

- a Rust server with a `/health` endpoint and a WebSocket that speaks a
  versioned JSON protocol (ping and pong);
- a Leptos client that connects to it, shows the connection status in
  Portuguese or English and draws one placeholder tile on a canvas;
- CI on every pull request, and an automatic deploy of `main` to staging.

Live staging build: **<https://staging.lambdaria.dev>**

![The staging build: the title, "Connected (protocol 1)" and a grass tile on a canvas](docs/images/staging.png)

## Concept art

These images are **concept art from the design spec**, not in-game
screenshots. Their labels are in Portuguese, the language they were drawn in.

![Concept art: a village island with houses, a crop field, a path and players](docs/images/concept-scene.png)

*Concept: an island scene, drawn by code in 32×32 tiles, with the compact
characters chosen in the design spec (section 11).*

![Concept art: the world map, with a shared core island and one archipelago per language](docs/images/concept-world-map.png)

*Concept: the world map, with the shared core in the middle and one
archipelago per programming language.*

## Planned features

None of these exist yet; they are **planned** in the
[design spec](docs/superpowers/specs/2026-12-03-lambdaria-design.md) and
delivered plan by plan ([roadmap](docs/superpowers/plans/2026-12-03-roadmap.md)).

- **A shared world** (planned): a lobby plaza, islands with masters who teach,
  click-to-move with path finding, and boat trips from the core to each
  archipelago
  (spec section 6).
- **Tracks** (planned): a shared core (HTTP, data, Git, architecture,
  algorithms and more) plus one track per language: Java, Kotlin, Rust, Go,
  Python, JavaScript/TypeScript, C#, C/C++, PHP and Swift (spec section 7).
- **Social play** (planned): GitHub login, chat, friends, quiz duels, studying
  together and group boss battles (spec section 8).
- **Languages** (planned): Portuguese and English at launch, Spanish later
  (spec section 10).

## Run it locally

You need [rustup](https://rustup.rs). The pinned toolchain in
`rust-toolchain.toml` installs itself, with the `wasm32-unknown-unknown`
target, the first time you run `cargo`.

```sh
cargo run -p lambdaria-server   # listens on 0.0.0.0:8080 (all interfaces)
curl http://127.0.0.1:8080/health
```

In a second terminal, run the client with [Trunk](https://trunkrs.dev). It
connects to the local server by default:

```sh
cargo install --locked trunk --version 0.22.2
cd crates/client && trunk serve   # then open http://127.0.0.1:8081
```

Run the main checks CI runs before opening a pull request (CI also runs
clippy for the client on `wasm32-unknown-unknown`, the shared crate purity
check and a release build of the client; see `.github/workflows/ci.yml`):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

## Architecture

| Piece | Path | What it is | Decision |
|---|---|---|---|
| Shared | `crates/shared` | Protocol types used by both sides; game rules and path finding are planned | [ADR 001](docs/adr/001-cargo-workspace-three-crates.md), [ADR 002](docs/adr/002-json-envelope-protocol.md) |
| Server | `crates/server` | Axum and Tokio: `/health` and the WebSocket; designed to judge every result | [ADR 002](docs/adr/002-json-envelope-protocol.md), [ADR 005](docs/adr/005-oci-arm64-server.md) |
| Client | `crates/client` | Leptos and a canvas, compiled to WebAssembly with Trunk | [ADR 008](docs/adr/008-web-first-leptos-client.md), [ADR 007](docs/adr/007-static-assets-worker-client.md) |
| Content | `content/` | Lessons under CC BY-SA 4.0 (files planned); assessment lives in a private repository | [ADR 003](docs/adr/003-content-in-git-imported-to-postgres.md), [ADR 004](docs/adr/004-assessment-in-private-repo.md) |
| Deploy | `deploy/staging`, `.github/workflows` | Staging on an ARM64 VM behind Cloudflare, client on a static-assets Worker | [ADR 005](docs/adr/005-oci-arm64-server.md), [ADR 006](docs/adr/006-cloudflare-only-ingress.md), [ADR 007](docs/adr/007-static-assets-worker-client.md) |

All decisions are indexed in [`docs/adr/`](docs/adr/README.md). Deploy details
are in [`docs/deploy.md`](docs/deploy.md).

## Contributing

Issues and pull requests are welcome: start with
[CONTRIBUTING.md](CONTRIBUTING.md) for setup, the checks CI runs and the
conventions. Everything in the repository is in English, and all art is drawn
by code: no third-party game art, names or assets.

Found a vulnerability? Report it privately as described in
[SECURITY.md](SECURITY.md), not in a public issue.

## Licenses

- Code: dual-licensed under either [MIT](LICENSE-MIT) or
  [Apache-2.0](LICENSE-APACHE), at your option.
- Lessons in `content/`: [CC BY-SA 4.0](content/LICENSE).

Unless you state otherwise, any contribution you intentionally submit for
inclusion in this project, as defined in the Apache-2.0 license, is
dual-licensed as above, without any additional terms or conditions.
