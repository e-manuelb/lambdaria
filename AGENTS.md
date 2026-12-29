# AGENTS.md

Guidance for AI coding agents working on this repository. Human
contributors: see [CONTRIBUTING.md](CONTRIBUTING.md), which this file
summarizes.

## Project

Lambdaria is a pre-alpha browser RPG for learning programming, in Rust end
to end. Read the [design spec](docs/superpowers/specs/2026-12-03-lambdaria-design.md)
and the [ADRs](docs/adr/README.md) before changing architecture. Anything
not on `main` yet is planned, not built: do not describe it as existing.

## Layout

| Path | Crate | Notes |
|---|---|---|
| `crates/shared` | `lambdaria-shared` | Protocol types (`src/protocol.rs`), used by server and client |
| `crates/server` | `lambdaria-server` | Axum and Tokio: `/health`, the WebSocket, the content routes, and the `import` subcommand; depends on `lambdaria-content` (the importer builds the lesson views with it, ADR 029) |
| `crates/client` | `lambdaria-client` | Leptos (CSR) and a canvas, built to WebAssembly with Trunk |
| `crates/content` | `lambdaria-content` | Content tool: checks the lessons and the private quiz repository, counts, and runs the Java examples (ADR 013) |
| `content/` | — | Lessons for the core track and the language tracks in PT and EN, CC BY-SA 4.0 (ADR 014) |
| `content/<track>/workshop/`, `content/<track>/project.toml`, `content/project/incidents/` | — | Build mode content: workshop exercises, a track's project file (Rust only; the template is its own repository, [`lambdaria/lambdaria-project-rust`](https://github.com/lambdaria/lambdaria-project-rust), ADR 042) and the incident stories. See [docs/build-mode.md](docs/build-mode.md) |
| `crates/shared/maps/` | — | The text maps: plaza, study room, the JVM island and arena, the generic island and arena. Parsed by `crates/shared/src/map.rs` and `map/object.rs`; places and who may enter them are in `src/world.rs`. How to add a spot or a map: [docs/maps.md](docs/maps.md) |
| `tools/atlas`, `tools/content`, `tools/dev`, `tools/runtimes`, `tools/worldmap` | — | The one-shot Atlas exporter and leak check, the glossary coverage check, local dev helpers, the fetch and checks of the self-hosted workshop runtime (`tools/runtimes`, ADR 043), and the bake of the world map's outlines (`tools/worldmap/bake.mjs`, see [docs/maps.md](docs/maps.md#the-world-map-outlines-toolsworldmap)) |
| `deploy/staging`, `.github/workflows` | — | Staging deploy and CI |

**Purity rule:** `lambdaria-shared` must not depend on `tokio`, `sqlx`,
`axum`, `web-sys`, `js-sys` or `leptos`. CI fails if it does
([ADR 001](docs/adr/001-cargo-workspace-three-crates.md)).

**Protocol:** messages are the `ClientMsg` and `ServerMsg` enums in
`lambdaria-shared`, inside a `{"v", "msg"}` envelope. Bump
`PROTOCOL_VERSION` on any incompatible change
([ADR 002](docs/adr/002-json-envelope-protocol.md)).

## Checks to run before a pull request

The same commands CI runs (`.github/workflows/ci.yml`); the exact purity
check script is in [CONTRIBUTING.md](CONTRIBUTING.md#checks):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy -p lambdaria-client --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace
cargo tree -p lambdaria-shared -e normal   # purity: must not list the crates above
(cd crates/client && trunk build --release)
```

## Conventions

- **English only** in code, comments, docs, commits and pull requests. The
  one exception is translations, such as `crates/client/locales/pt/main.ftl`.
- **Teaching comments:** the code is study material. Where a Rust Book
  concept appears, add a short comment in the form
  `// Book ch. N (topic): ...`, for example
  `// Book ch. 6 (enums): ...`. Do not comment the obvious.
- **No hard-coded text:** every visible string is a Fluent key in
  `crates/client/locales/<lang>/main.ftl`, or in `panel.ftl` beside it when
  only the moderation panel shows it (`project.ftl` for the project panel,
  `group.ftl` for the windows of a group).
  Portuguese (`pt`) and English (`en`) must have the same keys; the
  `locales_have_same_keys` test checks it.
- **The server is the judge:** never trust the client for answers, scores,
  positions or permissions. Answers never reach the client
  ([ADR 004](docs/adr/004-assessment-in-private-repo.md)).
- **No third-party art:** all art is pixel art drawn by code. The only
  exception is the interface's open fonts
  ([ADR 052](docs/adr/052-self-hosted-fonts.md)).
- **Visible changes:** a pull request that changes anything visible is
  reviewed against [spec section 11](docs/superpowers/specs/2026-12-03-lambdaria-design.md#11-visual-style-owner)
  and its references; include screenshots in the pull request.
- **Dependencies:** explain each new one in the pull request; for the
  client, mention its `.wasm` size cost.
- **Decisions:** a change that takes an architecture decision adds an ADR
  in the same pull request.
- **Commits:** Conventional Commits (`feat(server): ...`, `docs: ...`). A
  `Co-Authored-By:` trailer for an AI assistant is allowed in commit
  messages; do not add AI attribution ("Generated with ...", session links)
  to pull request titles, descriptions or comments.

## Secrets and personal data

- Never put secrets, tokens, passwords, IP addresses, account IDs or
  personal e-mail addresses in code, commits, logs or CI output.
- Secrets come only from environment variables and GitHub secrets, referred
  to by name.
- Report vulnerabilities as described in [SECURITY.md](SECURITY.md).
