# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
The project has no releases yet; entries are grouped by delivery (see the
[roadmap](docs/superpowers/plans/2026-12-03-roadmap.md)).

## Unreleased

### M5 · Friendship

#### Added

- The appearance editor, on the first sign-in and in the profile: hair, skin,
  shirt and extras, with a preview that turns and walks. A new look shows at
  once to everyone in the room.

### C5 · Go track

#### Added

- The content of the Go track in PT and EN: 8 islands, 31 masters, 155
  chapters and 8 bosses, and the Go variants of the core masters with Java
  code. The staging check is pending
  ([manual test](docs/manual-tests/c5-go-track.md)).

### C4 · JavaScript and TypeScript track

#### Added

- The content of the JS/TS track in PT and EN: 8 islands, 31 masters, 155
  chapters and 8 bosses, and the JS/TS variants of the core masters with Java
  code. The staging check is pending
  ([manual test](docs/manual-tests/c4-js-ts-track.md)).

### C3 · Python track

#### Added

- The content of the Python track in PT and EN: 8 islands, 31 masters, 155
  chapters and 8 bosses, and the Python variants of the core masters with Java
  code. The staging check is pending
  ([manual test](docs/manual-tests/c3-python-track.md)).

### C2 · Kotlin track

#### Added

- The content of the Kotlin track in PT and EN: 8 islands, 31 masters, 155
  chapters and 8 bosses, and the Kotlin variants of the core masters with Java
  code. The staging check is pending
  ([manual test](docs/manual-tests/c2-kotlin-track.md)).

### M4.6 · Interface refresh

#### Added

- Colours for Light and Night, following the sky, and three open fonts served
  from our own origin (ADRs 051 and 052). The screens still have their old
  look and change one at a time.

#### Fixed

- A choice question that comes with code now shows it, between the question
  and its options, in lessons, reviews and boss battles. In a boss battle,
  options are drawn as code only when one of them has a line break.

### M4.5 · Build mode

#### Added

- Build mode design: the spec, ADRs 041 to 045 and the plan (#245, #264).
  Its shared shapes and rules (#280), the project file with its stage map
  (#281), and its tables, with data export and account deletion (#282).
- Workshop: the exercise format and the public route (#313), the first
  Python exercises (#322), the Python runtime served from our own origin
  (#294), a Web Worker that runs the tests with a time limit (#299) and the
  Workshop panel (#340). Contributor guide in `docs/build-mode.md`.
- Project: linking a repository and reading its CI (#284), the project screen
  (#290), insignias and project XP (#291), and the Rust template with its nine
  stages (#285, #286, #287, #288, #289).
- Project open for the Rust track: the template is published as
  `lambdaria/lambdaria-project-rust` (tag `v1`), which replaces the copy kept
  in this repository, and `content/rust/project.toml` maps its stages to
  islands.
- On call, which needs a linked project: incidents as labeled issues (#302,
  #314), the catalog stories, suites and CI jobs (#308), the on-call list
  (#310), a limit on the size of the issue link (#309) and a one-line summary
  per incident (#318).
- Privacy policy and legal checklist for build mode (#292, #295).

### M4 · World map and tracks

#### Added

- Islands you can walk on: a text map grammar for island objects, master
  spots, sailing points and arena flags, and the Java track's first island
  with its boss arena (#177). How to add a spot or a map:
  `docs/maps.md`.
- Places and the rule for entering them (`world::may_enter`), recorded in
  ADR 040 (#178). On the server, islands and arenas are rooms of a plaza,
  sailing is judged there, and the arena door is gated (#179). Sailing to a
  language track's island makes it the account's track (#180).
- The client: the island art (#181), the plaza dock and its destination
  panel (#182), the world map in the panel (#185), the boat crossing and the
  arrival (#188), masters standing on the island and opening their lessons
  (#193), the boss arena (#256), the island minimap (#269) and the battle
  screen with boss lines, counters, tickets and code options (#261).
  Quick return is sailing from any dock to any island you may enter; which
  islands you visited is only a flag in your browser. A finished master
  shows a green check instead of the "!", and the ferryman's name tag is
  blue, so only masters wear gold.
- A generic island and arena, tinted by the track's biome, for every island
  without its own map, so every lesson is reachable on foot (#270). A
  content change that adds a master past its spots fails CI and calls for
  the island's own map.
- The protocol and server pieces M4 needed: the "island opened" notice, the
  boss id on `BossOver` and progress after a claim (#173), the boss lines,
  counters and ticket fields (#175), and how late each review is and which
  chapters slipped (#176).
- `tools/worldmap/bake.mjs`, which bakes the world map's outlines from the
  design reference.

#### Changed

- The world map's core has 12 islands, one more rim piece (#271).

#### Fixed

- A tap on the door you stand on asks for it again (#272), and quiz options
  and explanations show inline code (#273).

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
