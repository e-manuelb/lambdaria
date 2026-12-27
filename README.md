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

**Pre-alpha: the lessons play; quizzes are not public.** What works today:

- a lobby plaza seen from above, larger than the screen, drawn by code in
  32×32 tiles shown at a whole-number zoom, with a study room you walk into
  through its door;
- guests (no sign-in needed) who see each other walk, sit on benches and chairs,
  wave and dance, by click, tap or keyboard; the server judges every move;
- a Rust server (Axum and Tokio) with `/health` and a WebSocket that speaks a
  versioned JSON protocol, and a Leptos client compiled to WebAssembly, in
  Portuguese or English;
- GitHub sign-in (an allowlist during testing) with a first-login profile
  (name, language, track), and one plaza per language;
- chat with speech bubbles over the players and a typing indicator, a word
  filter in Portuguese and English and a rate limit (guests read but cannot
  write), plus mute, block and report;
- data export and account deletion from the profile, chat messages
  deleted after 30 days, and privacy policy and terms pages;
- lessons: the masters of the core and language tracks, in Portuguese and
  English, are imported into PostgreSQL on deploy and served to the game.
  You open the Lessons catalog, talk to a master and study chapter by
  chapter in a pixel-art IDE with notes, side panels and a "Run" terminal
  ([how to run it with lessons](CONTRIBUTING.md#run-the-game-with-lessons)).
  The questions, traps and bosses are in a private repository, so a local
  game is lessons only;
- the Workshop of build mode: players with an account solve short Python
  exercises and run their visible tests in the browser; nothing is sent to
  the server ([how to add one](docs/build-mode.md#add-a-workshop-exercise));
- CI on every pull request, and an automatic deploy of `main` to staging.

Live staging build: **<https://staging.lambdaria.dev>**

![The game seen from above: the lobby plaza with its fountain, benches, lamps, trees and houses, square-headed players with their names, the chat panel, the minimap and the wave and dance buttons](docs/images/top-down/task9/plaza-desktop-day.png)

*In-game screenshot (M1.6, desktop, a local debug build with demo guests):
the lobby plaza in the top-down view of spec section 11 and
[ADR 024](docs/adr/024-top-down-view.md).*

## Concept art

These images are **concept art from the design spec**, not in-game
screenshots. Their labels are in Portuguese, the language they were drawn in.

![Concept art: a village island with houses, a crop field, a path and players](docs/images/concept-scene.png)

*Concept: an early island scene, drawn by code in the top-down 32×32 style
that M1 shipped. After an isometric detour in M1.5
([ADR 018](docs/adr/018-isometric-view.md)), the game is back to a refined
top-down 32×32 view since M1.6 (spec section 11,
[ADR 024](docs/adr/024-top-down-view.md)), as in the screenshot above.*

![Concept art: the world map, with a shared core island and one archipelago per language](docs/images/concept-world-map.png)

*Concept: the world map, with the shared core in the middle and one
archipelago per programming language.*

## Planned features

Lessons are real (see Status); the rest of this list is **planned** in the
[design spec](docs/superpowers/specs/2026-12-03-lambdaria-design.md) and
delivered plan by plan ([roadmap](docs/superpowers/plans/2026-12-03-roadmap.md)).

- **A shared world** (partly real): the lobby plaza with click-to-move, a
  dock with a world map, boat trips to each island, islands you walk on with
  their masters standing on them, an island minimap and the boss arena exist
  (M4; spec section 6); the Lessons catalog still opens everything. Only the
  Java track's first island has its own map; every other island is played on
  a generic island and arena tinted by its track (see
  [docs/maps.md](docs/maps.md)). Quiz duels, friends and study groups are
  planned.
- **Tracks** (partly real): the shared core (HTTP, data, Git, architecture,
  algorithms and more) and the Java track are lessons today; Rust, Kotlin,
  Python, JavaScript/TypeScript, Go, Ruby, C#, C/C++ and PHP are
  planned (Swift moved to after v1, 2026-12-14) (spec section 7).
- **Build mode** (partly real): the Workshop has Python exercises (see
  Status). Projects built stage by stage in a repository of your own, and
  incidents to fix in them, are open for the Rust track, from the
  [Rust template](https://github.com/lambdaria/lambdaria-project-rust); no
  other track has a project yet
  ([contributor guide](docs/build-mode.md),
  [spec](docs/superpowers/specs/2026-12-13-build-mode-design.md)).
- **Social play** (planned): friends, quiz duels, studying together and group
  boss battles (spec section 8). GitHub login, chat, mute, block and report
  are already real (see Status).
- **Languages** (planned): Portuguese and English at launch, Spanish later
  (spec section 10).

## Run it locally

To play with the lessons (the usual way), follow
[Run the game with lessons](CONTRIBUTING.md#run-the-game-with-lessons). The
short version, without lessons:

You need [rustup](https://rustup.rs). The toolchain set in
`rust-toolchain.toml` installs itself, with the `wasm32-unknown-unknown`
target, the first time you run `cargo`.

```sh
# The page the local client is served from (trunk serve, below). Without it
# the server refuses the browser's WebSocket (403), so even guests can't play.
export LAMBDARIA_CLIENT_ORIGIN=http://127.0.0.1:8081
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

The database tests need a PostgreSQL through `DATABASE_URL`; without it
they fail. A local one, bound to `127.0.0.1` with a published throwaway
password (local only):

```sh
docker compose -f deploy/dev/compose.yml up -d
export DATABASE_URL=postgres://lambdaria:lambdaria-dev@127.0.0.1:5432/lambdaria
cargo test --workspace
```

With `DATABASE_URL` set, `cargo run -p lambdaria-server` also uses that
database (it applies the migrations at startup); without it the server runs
guests only and `/health` reports `"db":"off"`.

To sign in locally without GitHub, build the server with the `dev-login`
feature (never in the release image) and allow the fake users with
`LAMBDARIA_LOGIN_ALLOWLIST=*` (unset means nobody signs in); then open
`http://127.0.0.1:8080/auth/dev?login=alice` in the browser. See
CONTRIBUTING.md and [ADR 023](docs/adr/023-accounts-sessions-github-login.md).

## Architecture

| Piece | Path | What it is | Decision |
|---|---|---|---|
| Shared | `crates/shared` | Protocol types used by both sides; game rules and path finding are planned | [ADR 001](docs/adr/001-cargo-workspace-three-crates.md), [ADR 002](docs/adr/002-json-envelope-protocol.md) |
| Server | `crates/server` | Axum and Tokio: `/health`, the WebSocket and the content routes, PostgreSQL through sqlx, sessions, the content `import`; designed to judge every result | [ADR 002](docs/adr/002-json-envelope-protocol.md), [ADR 005](docs/adr/005-oci-arm64-server.md), [ADR 022](docs/adr/022-postgresql-and-migrations.md), [ADR 023](docs/adr/023-accounts-sessions-github-login.md), [ADR 029](docs/adr/029-content-import-and-store.md) |
| Client | `crates/client` | Leptos and a canvas, compiled to WebAssembly with Trunk | [ADR 008](docs/adr/008-web-first-leptos-client.md), [ADR 007](docs/adr/007-static-assets-worker-client.md) |
| Content | `content/` | Lessons under CC BY-SA 4.0, imported into PostgreSQL by `lambdaria-server import`; assessment lives in a private repository | [ADR 003](docs/adr/003-content-in-git-imported-to-postgres.md), [ADR 004](docs/adr/004-assessment-in-private-repo.md) |
| Deploy | `deploy/staging`, `.github/workflows` | Staging on an ARM64 VM behind Cloudflare, client on a static-assets Worker | [ADR 005](docs/adr/005-oci-arm64-server.md), [ADR 006](docs/adr/006-cloudflare-only-ingress.md), [ADR 007](docs/adr/007-static-assets-worker-client.md) |

All decisions are indexed in [`docs/adr/`](docs/adr/README.md). Deploy details
are in [`docs/deploy.md`](docs/deploy.md). What the project
keeps about people is in [`docs/privacy/records.md`](docs/privacy/records.md),
and the incident runbook in [`docs/privacy/incident.md`](docs/privacy/incident.md).

## Contributing

Issues and pull requests are welcome: start with
[CONTRIBUTING.md](CONTRIBUTING.md) for setup, the checks CI runs and the
conventions. Everything in the repository is in English, and all art is drawn
by code: no third-party game art, names or assets. The one exception is the
interface's open fonts (see Licenses).

Found a vulnerability? Report it privately as described in
[SECURITY.md](SECURITY.md), not in a public issue.

## Licenses

- Code: dual-licensed under either [MIT](LICENSE-MIT) or
  [Apache-2.0](LICENSE-APACHE), at your option.
- Lessons in `content/`: [CC BY-SA 4.0](content/LICENSE).
- World map outlines: derived from [OpenStreetMap](https://www.openstreetmap.org/copyright)
  data, © OpenStreetMap contributors, available under the
  [Open Database License (ODbL) 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
  They live in `crates/client/src/render/worldmap_outlines.rs`, generated by
  `tools/worldmap/bake.mjs` from the coastlines of the approved design
  reference, and the game shows the credit under the map.
- Fonts in `crates/client/fonts/`: [SIL Open Font License 1.1](https://openfontlicense.org),
  with each font's licence beside it. "Lambdaria Mono" is a renamed subset of
  Share Tech Mono. `tools/fonts/subset.sh` makes the files.

Unless you state otherwise, any contribution you intentionally submit for
inclusion in this project, as defined in the Apache-2.0 license, is
dual-licensed as above, without any additional terms or conditions.
