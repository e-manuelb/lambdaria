# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
The project has no releases yet; entries are grouped by delivery (see the
[roadmap](docs/superpowers/plans/2026-12-03-roadmap.md)).

## Unreleased

### M3 · Lessons

#### Added

- Lessons reach the game: `lambdaria-server import --content <dir>` checks
  `content/` and writes it into PostgreSQL as a version, and the server
  serves the outline, each master's lesson and the techniques from memory
  (ADR 029).
- The Lessons catalog, the master dialogue and the lesson IDE with notes,
  panels and a "Run" terminal in the client.
- Contributor docs for lessons: how to run the game locally with lessons
  only (the quiz stays in the private `lambdaria-quiz` repository), how to
  play a change to a lesson, how content reaches the game, and the rule that
  content ids are never renamed.

### M1 · World and presence

#### Added

- A text map format with a legend, and the lobby plaza map, in
  `lambdaria-shared` (ADR 009) (#19).
- Deterministic A* path finding and a one-step move check in
  `lambdaria-shared`, used by both the server and the client (#20).
- Protocol 2 with presence and movement messages (`Welcome`, `Joined`,
  `Left`, `MoveTo`, `Step`, `Walk`, `Corrected`) and the movement model in
  ADR 011. The server accepts the movement messages and ignores them until
  the plaza room exists. A tab still running the M0 client gets a
  protocol-1 notice and asks for a reload, and the client now asks for a
  reload on any frame from a newer protocol (#21).
- The plaza on the server: each guest joins a plaza room with a random
  name and look, sees the others come, walk and leave, and has every move
  checked against the map. Plazas hold 50 guests and open "Plaza 2" when
  full; movement is rate-limited (ADR 010, ADR 012) (#23).

#### Fixed

- The map parser ignores trailing spaces after `legend` and `map` and
  whitespace-only lines after the last row (#20).
- The staging deploy checks `/health` against the protocol version of the
  commit it deploys, instead of a fixed 1 (#22).

### C0 · Atlas conversion

#### Added

- The `lambdaria-content` crate: the lesson format, the checks (format,
  PT/EN parity, length limits, "only asks what was taught before"), `stats`,
  `pair` and `run-examples`, with ADRs 013 to 017.
- The 128 masters of the shared core and the Java track, in Portuguese and
  English, in `content/`: 13 islands, 624 chapters and 381 techniques.
  They were converted from the Atlas RPG by its author. Questions, traps,
  incidents and bosses (1,488 chapter questions, 494 incident questions,
  207 traps, 17 bosses) live in the private quiz repository, so answers
  are never published (ADR 004).
- CI: the `content` workflow runs every Java example with a real JDK and
  compares it with its recorded output, in PT and EN; the main CI runs
  the content check.
- A manual test for content changes: `docs/manual-tests/c0-content.md`.

### R0 · Public repository

#### Added

- R0 in the roadmap (#9) and the R0 plan (#12).
- Architecture decision records for the decisions taken so far, in
  `docs/adr/` (#13).
- A README for public visitors, with the staging link and concept art (#14).
- `CONTRIBUTING.md`, `SECURITY.md`, this changelog, a pull request template
  and `AGENTS.md` (#15).
- A favicon: the grass tile, written from the same code as the canvas (#17).

#### Changed

- The README concept scene shows the compact characters chosen in the
  design spec (#16).
- Staging: the hashed client files are cached as `immutable` and the page as
  `no-cache`; Caddy no longer sends a `Via` header; the server image's base
  images are pinned by digest (#17).

#### Fixed

- The staging deploy validates the Caddy configuration and the origin
  certificate before installing them, so a bad pair no longer crash-loops
  Caddy (#11).
- Staging no longer publishes Trunk's `.trunk-lock`. The deploy installs a new
  certificate and key as one pair, putting the previous pair back if that
  fails, and reports a clear error if the new `compose.yml` has no Caddy
  image (#17).

## M0 · Foundation

### Added

- Cargo workspace with the `shared`, `server` and `client` crates, licenses
  and a first README (#1).
- Versioned JSON protocol with ping and pong in `lambdaria-shared` (#2).
- Server: `/health` and a WebSocket that answers ping with pong and closes
  clients on another protocol version (#3).
- Client: Leptos app that shows the live connection status in Portuguese or
  English and draws a placeholder grass tile on a canvas (#4).
- CI: format, clippy (native and wasm32), tests, the shared crate purity
  check, the client release build and the `.wasm` size report (#5).
- Staging deploy: the server image for `linux/arm64` on an OCI VM behind
  Cloudflare and Caddy, and the client on a static-assets Worker, after every
  green `ci` run on `main` (#10).

### Changed

- Hosting moved from Hetzner to an OCI Always Free ARM64 VM in the spec (#7).
- The staging client is served from a static-assets Worker instead of
  Cloudflare Pages in the spec (#8).
