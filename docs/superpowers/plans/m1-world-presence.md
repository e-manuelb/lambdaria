# M1 · World and Presence Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev bot, and the QA bot validates them.

**Goal:** the lobby plaza drawn in 32×32 tiles with the layer of life. A guest walks by click, tap or keyboard. Two browsers on staging see each other walking.

**Architecture:**
- **`shared`:**
  - gains the map format and the plaza map data;
  - gains A* pathfinding;
  - gains protocol v2 with presence and movement messages.
  
  It stays pure.
- **`server`:**
  - gains a plaza room as a Tokio task, with an `mpsc` inbox and a broadcast to its members;
  - validates every move with the `shared` pathfinding, which makes the server the judge;
  - caps the plaza at 50 and opens "Plaza 2" when it is full.
- **`client`:**
  - draws the tiles and characters by code on the canvas, caches them and animates them;
  - reads click, tap and keyboard input;
  - interpolates other players along the paths the server sends.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections 6.2, 6.4, 8.1 (guests), 11, 12.1–12.4 and 13 (M1 row). Visual references are in `docs/superpowers/specs/assets/`: `cena-32x32.html` for the tiles and the layer of life, and `proporcoes-personagens.html` option A for the characters.

## Global Constraints

- **Carried over from M0:**
  - the `shared` purity rule;
  - English in the repository;
  - teaching comments `// Book ch. N (topic): ...`;
  - no hardcoded visible text, with Fluent keys in `pt` and `en`;
  - no secrets or personal data;
  - the signature style;
  - the Co-Authored-By trailer.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci`.
  - Tasks that change the deploy also need the staging deploy green.
- **The server is the judge.**
  - The client never moves a character the server has not accepted, except for the local prediction that Task 7 describes.
  - The server never trusts client coordinates without checking them against the map.
- **Visual rules (spec 11, and the owner's rule from R0):**
  - Everything is drawn by code. No image files for tiles or sprites, and no art packs.
  - Characters are "A · Compact", about 22×28 px, fitting in one tile. The rejected 32×48 characters with irises and mouths must never appear.
  - If anything drawn contradicts spec 11, fix it or ask. Never cover it with a caption.
- **ADRs in the same PR as the decision.** M1 adds:
  - 009, the map format;
  - 010, rooms as Tokio tasks;
  - 011, the movement model (server-validated paths);
  - 012, guest identity.
- **Size budget:**
  - The PR body states the release `.wasm` size (gzip).
  - If it grows more than 30% over M0's 157 KB gzip, the PR explains why.
- **Guests only.**
  - No login or database yet; accounts come in M2.
  - A guest gets a random, safe display name chosen from a fixed list in both languages, such as "Guest Fox 42". Players cannot type names in M1.

## Review Focus

1. **Invalid moves.** These are all rejected, and the player is corrected to the last valid position:
   - a destination outside the map or on a blocked tile;
   - a keyboard segment that jumps more than one tile or crosses a wall;
   - a flood of moves above the rate limit.
   
   The server never panics on any of them.
2. **Join, leave and reconnect.**
   - A closed tab removes the player from everyone's view within 2 s.
   - A reconnect gets a fresh snapshot, with no ghost characters.
3. **Plaza cap.** The 51st guest lands in "Plaza 2". Each plaza only sees its own members (area of interest).
4. **Two browsers on staging.** Each sees the other walk smoothly along the same path, on desktop and on a phone.
5. **Visual fidelity.** QA compares screenshots with `cena-32x32.png` and `proporcoes-personagens.png` option A: tiles, the layer of life, character proportions and names above players.
6. **Performance on a phone.**
   - The canvas keeps a steady frame rate with 20 characters on screen. Measure it with the browser's performance tool and put the numbers in the PR.
   - There is no work per frame for tiles that don't change, because they are cached.

---

### Task 1: Map format and the plaza map (shared)

**Files:**
- Create `crates/shared/src/map.rs`.
- Create `crates/shared/maps/plaza.txt` (the text map) and `crates/shared/maps/plaza.legend` (the legend), or one file with both. Pick one, and record the choice in ADR 009.
- Create `docs/adr/009-text-map-format.md`.

**Interfaces:**
- `pub struct TilePos { pub x: u16, pub y: u16 }`
- `pub enum Tile { Grass, Path, Cobble, Water, Wall, Roof, Door, Dock, Bench, Board, ... }`. Each variant has `fn walkable(&self) -> bool`.
- `pub struct Map { width: u16, height: u16, tiles: Vec<Tile>, spawn: TilePos }`, with:
  - `Map::parse(text: &str) -> Result<Map, MapError>`;
  - `fn tile(&self, p: TilePos) -> Option<Tile>`;
  - `fn is_walkable(&self, p: TilePos) -> bool`.
- `pub fn plaza() -> &'static Map`, which embeds the plaza with `include_str!` and parses it once with `std::sync::OnceLock`.
- **The plaza content (spec 6.2):**
  - the dock;
  - the Duel Arena entrance, as decoration only in M1;
  - the notice board;
  - benches;
  - two study-room doors, as decoration only;
  - grass, paths and cobblestones;
  - water at one edge.
  
  It is about 40×30 tiles. The layout follows the spirit of the Atlas `RPG.regiao` text maps: one character per tile, plus a legend.

- [ ] **Step 1: Failing tests.**
  - `parse_small_map`: a 3×2 text map gives the expected tiles and spawn.
  - `unknown_symbol_is_error`.
  - `ragged_rows_are_error`.
  - `plaza_spawn_is_walkable`.
  - `plaza_is_connected`: every walkable tile is reachable from spawn. This is a flood fill, and it catches unreachable corners.
- [ ] **Step 2: Implement.** Teaching comments go at the `enum Tile` (ch. 6), the `Result` parsing (ch. 9), the `Vec` indexing (ch. 8) and the `OnceLock` (ch. 16).
- [ ] **Step 3: Verify.** Run the tests and the purity check.
- [ ] **Step 4: Commit.** `feat(shared): text map format and the lobby plaza`

**Rust Book:** ch. 5, 6, 8, 9, 16 (`OnceLock`).

### Task 2: A* pathfinding (shared)

**Files:**
- Create `crates/shared/src/path.rs`.

**Interfaces:**
- `pub fn find_path(map: &Map, from: TilePos, to: TilePos, max_len: usize) -> Option<Vec<TilePos>>`:
  - 4-directional;
  - deterministic tie-breaking, so the server and the client compute the same path;
  - the path excludes `from` and includes `to`;
  - it returns `None` if the target is blocked, out of bounds or unreachable within `max_len`.
- `pub fn is_valid_step(map: &Map, from: TilePos, to: TilePos) -> bool`: true for one orthogonal tile onto a walkable tile.

- [ ] **Step 1: Failing tests.**
  - `straight_line`.
  - `around_a_wall`.
  - `blocked_target_is_none`.
  - `unreachable_is_none`.
  - `max_len_is_respected`.
  - `deterministic`: the same input gives the same path on 100 calls.
  - `plaza_every_pair_sample`: about 200 random walkable pairs on the plaza all have a path. Use a seeded RNG, dev-dependency only.
- [ ] **Step 2: Implement** with `BinaryHeap` and a `Reverse` ordering, plus a `Vec` for came-from and cost.
- [ ] **Step 3: Benchmark note.** Measure the worst plaza path in a test with `std::time::Instant` and put the number in the PR. It must stay under 1 ms on CI hardware.
- [ ] **Step 4: Commit.** `feat(shared): deterministic A* pathfinding`

**Rust Book:** ch. 8 (collections), ch. 10 (traits: `Ord` for the heap), ch. 13 (iterators and closures), ch. 4 (borrowing `&Map`).

### Task 3: Protocol v2, presence and movement (shared)

**Files:**
- Modify `crates/shared/src/protocol.rs`.
- Create `docs/adr/011-movement-model.md`.

**Interfaces:**
- `PROTOCOL_VERSION = 2`. A v1 client gets the reload message: an open M0 tab through a protocol-1 notice the server sends after the Hello (removed in M2), and from now on the client reloads on any frame from a newer version (ADR 011).
- `pub struct PlayerId(pub u32)`, and `pub struct PlayerView { id, name: String, look: Look, pos: TilePos }`.
- `pub struct Look { hair: u8, hair_color: u8, skin: u8, shirt: u8, cap: bool, glasses: bool, beard: bool }`. The `u8` fields index the looks and palettes of spec 11, below counts kept as consts on `Look`; the extras combine.
- `ClientMsg` adds:
  - `MoveTo { to: TilePos }` for click or tap;
  - `Step { to: TilePos, seq: u32 }` for the keyboard, one tile.
- `ServerMsg` adds:
  - `Welcome { you: PlayerId, room: RoomName, players: Vec<PlayerView> }`, the full snapshot sent on join;
  - `Joined { player: PlayerView }`;
  - `Left { id: PlayerId }`;
  - `Walk { id: PlayerId, path: Vec<TilePos> }`;
  - `Corrected { pos: TilePos, seq: u32 }`, sent only to the mover.
- Room names are Fluent keys plus a number: `RoomName { key: RoomKind, n }`, where `RoomKind::Plaza` is written as `room-plaza`. Never send display text.
- **Limits:**
  - a path longer than `MAX_PATH = 64` is rejected;
  - names are at most 24 chars.

- [ ] **Step 1: Failing tests.** Round-trip and pinned wire-format tests for each new message, and `v1_is_mismatch`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(shared): protocol v2 with presence and movement`

**Rust Book:** ch. 5 (structs, newtype), ch. 6 (enums), ch. 10 (derive traits).

### Task 4: Plaza room on the server

**Files:**
- Create `crates/server/src/room.rs` (the room task) and `crates/server/src/rooms.rs` (the directory of plaza instances).
- Modify `ws.rs`.
- Test in `crates/server/tests/plaza.rs`.
- Create `docs/adr/010-rooms-as-tasks.md` and `docs/adr/012-guest-identity.md`.

**Behavior:**
- **A room is a Tokio task** that owns its state: members and positions. It receives commands over an `mpsc` channel (join, leave, move, step). Each member has its own bounded outgoing channel.
  - **Slow clients:** if a member's channel is full, that member is disconnected. The room never blocks.
- **Join:**
  - The new guest gets a random name and look.
  - They are placed at spawn, or the nearest free walkable tile.
  - They receive `Welcome` with the snapshot, and the others receive `Joined`.
- **`MoveTo`:**
  - The server runs `find_path` from the player's current tile.
  - **Valid:** it updates the position to the destination and broadcasts `Walk` to the room.
  - **Invalid:** it sends `Corrected` to the mover only.
- **`Step`:**
  - `is_valid_step` from the current tile.
  - **Valid:** it broadcasts a one-tile `Walk`.
  - **Invalid:** it sends `Corrected` with the same `seq`.
- **Rate limit:**
  - at most 10 movement messages per second per connection, with a token bucket;
  - excess messages are dropped and counted;
  - after 5 s over the limit, the server closes with a policy code. Document the code in ADR 010.
- **Leave:**
  - triggers on socket close or error;
  - broadcasts `Left` within 2 s.
- **Plaza cap of 50:**
  - the directory routes a new guest to the first plaza instance with room, or creates the next one;
  - an empty instance above #1 is dropped after 60 s.
- **Logs:** never log names, positions or message contents at info. Counts only.

- [ ] **Step 1: Failing integration tests.** Two or more `tokio-tungstenite` clients:
  - `two_guests_see_each_other`;
  - `move_to_broadcasts_walk`;
  - `blocked_destination_is_corrected`;
  - `step_through_wall_is_corrected`;
  - `teleport_step_is_corrected`;
  - `rate_limit_drops_then_closes`;
  - `leave_is_broadcast`;
  - `fifty_first_goes_to_plaza_2`, which uses a test-only small cap;
  - `plazas_are_isolated`;
  - `slow_client_is_dropped_not_blocking`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Verify.** Run the tests five times in a row with no flakes. Run clippy.
- [ ] **Step 4: Commit.** `feat(server): plaza room with presence, validated movement and instances`

**Rust Book:** ch. 16 (channels, `Send`), ch. 17 (async tasks and `select!`), ch. 8 (`HashMap`), ch. 15 (`Arc`), ch. 9.

### Task 5: Tile renderer (client)

**Files:**
- Create `crates/client/src/render/` with:
  - `tiles.rs`, which draws each `Tile` by code at 32×32;
  - `cache.rs`, an offscreen canvas per tile variant;
  - `camera.rs`.
- Replace the M0 placeholder in `scene.rs`.

**Behavior:**
- **Port the look of `cena-32x32.html` to Rust:**
  - grass with tufts;
  - cobblestones with volume and moss;
  - roof tiles drawn one by one;
  - windows with flower boxes;
  - plank doors;
  - contact shadows next to walls;
  - grass creeping over path edges.
  
  Keep each region's palette in one place.
- **Caching:** each tile variant is drawn once into an offscreen canvas and then blitted.
- **The canvas:**
  - it fills the viewport;
  - it scales by an integer factor with `image-rendering: pixelated`;
  - the camera follows the player and is clamped to the map edges.
- **Pure helpers stay free of `web-sys` and are unit-tested:** the variant choice (for example, which tuft pattern per position, deterministic by hash) and the camera math.

- [ ] **Step 1: Failing tests.**
  - `camera_clamps_to_edges`;
  - `screen_to_tile_round_trip`;
  - `tile_variant_is_deterministic`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Take a screenshot of the plaza at desktop and phone sizes, next to `cena-32x32.png`, and attach both to the PR.
- [ ] **Step 4: Commit.** `feat(client): 32x32 tile renderer with cache and camera`

**Rust Book:** ch. 7 (modules), ch. 10 (traits for drawables), ch. 13 (closures), ch. 15 (`Rc`/`RefCell` for the cache, if used).

### Task 6: Characters and other players (client)

**Files:**
- Create `crates/client/src/render/sprite.rs`, the "A · Compact" character drawn by code, and `crates/client/src/world.rs`, the client-side view of the room.

**Behavior:**
- **Port the option A character from `proporcoes-personagens.html`:**
  - about 22×28 px;
  - round head, dot eyes with a highlight, blush;
  - dark outline and top light;
  - a 4-step walk with a bob, facing 4 directions.
- **Looks:**
  - hair: short, long, bun or bald, in one of the hair colours (the beard uses it too);
  - extras that combine: cap, glasses and beard;
  - skin tones and shirt colours, as in spec 11.
  - A `Look` index out of range falls back to a default and never panics (ADR 011).
  
  Each look × frame is drawn once into the cache.
- **Names:** the name is drawn above each player, readable on a phone.
- **Walking:** `Walk` paths are animated at a constant speed of 4 tiles per second. A new `Walk` for the same player replaces the old one from the player's current interpolated position.
- **`Joined` and `Left`:** a player appears or disappears with a short fade.
- **Pure, tested logic:** the interpolation of position along a path over time, and the frame choice.

- [ ] **Step 1: Failing tests.**
  - `interpolates_along_path`;
  - `finishes_at_destination`;
  - `replacing_walk_starts_from_current_pos`;
  - `frame_cycles_every_n_ms`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.**
  - Take a close-up screenshot next to option A of `proporcoes-personagens.png`.
  - Confirm that no 32×48 or iris-and-mouth character exists anywhere.
- [ ] **Step 4: Commit.** `feat(client): compact characters, names and walking`

**Rust Book:** ch. 5, 6, 8, 13.

### Task 7: Input — click, tap and keyboard (client)

**Files:**
- Create `crates/client/src/input.rs`.
- Modify `net.rs` and `world.rs`.

**Behavior:**
- **Click or tap on a tile:**
  - The client computes the path with `shared::find_path` and shows a small target marker.
  - It sends `MoveTo` and starts walking at once (local prediction).
  - If the server's `Walk` for the player matches, nothing changes. If it doesn't match, or a `Corrected` arrives, the client snaps to the server's path or position.
- **Clicking a blocked tile:** a short "can't go there" marker, and nothing is sent.
- **Keyboard (arrows and WASD):**
  - one `Step` per tile while the key is held, at the walk speed;
  - each `Step` carries an increasing `seq`;
  - a `Corrected { pos, seq }` is the server's state as of `seq`, the last `Step` it handled (also when it refuses a `MoveTo`): the client snaps to `pos` and drops every predicted step.
- **Phones:**
  - tap to move;
  - no D-pad (spec 6.4);
  - no page scroll or zoom while playing on the canvas.
- **Pure, tested logic:** the key-to-direction mapping, the `seq` handling, and the reconcile decision (keep, snap to path, or snap to position).

- [ ] **Step 1: Failing tests.**
  - `wasd_and_arrows_map_to_directions`;
  - `reconcile_keeps_matching_walk`;
  - `reconcile_snaps_on_corrected`;
  - `seq_is_monotonic`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Manual check.** Run a local server and two browsers. Click across the plaza, walk into walls with the keyboard, and tap on a phone emulator.
- [ ] **Step 4: Commit.** `feat(client): click, tap and keyboard movement with server reconciliation`

**Rust Book:** ch. 6 (`match`), ch. 8, ch. 13.

### Task 8: The layer of life (client)

**Files:**
- Create `crates/client/src/render/life.rs`.

**Behavior:**
- **Port the ambient effects from `cena-32x32.html`:**
  - chimney smoke, butterflies, falling leaves, a jumping fish, birds;
  - cloud shadows drifting over the map;
  - water ripples and shore foam;
  - barrels and pots beside houses (these are static decorations).
- **Night:** lamp and window light at night, following the browser's local clock. Night runs from 19:00 to 06:00, and a soft fade marks the change.
- **Budget:** at most about 40 small particles on screen, with no allocation per frame (reuse a fixed pool). The effects pause when the tab is hidden.
- **Pure, tested logic:**
  - the particle pool;
  - deterministic spawn from a seed;
  - the day-or-night factor from the hour.

- [ ] **Step 1: Failing tests.**
  - `pool_never_grows`;
  - `night_factor_by_hour`;
  - `spawn_is_seeded`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Measure.** Record the frame rate on a mid-range phone profile, with 20 bots walking, using a debug-only spawn flag on a local server. Put the numbers and the `.wasm` gzip size in the PR.
- [ ] **Step 4: Commit.** `feat(client): layer of life and night lights`

**Rust Book:** ch. 8, ch. 13, ch. 3 (arithmetic for easing).

### Task 9: Staging and the two-browser check

**Files:**
- Modify `docs/deploy.md` only if something changes.
- Create `docs/manual-tests/m1-presence.md`, a short checklist that QA reruns at each later delivery.

**Behavior:**
- **The deploy carries protocol v2.** The deploy order (server first, then client) already exists. Confirm that an open v1 tab shows the reload message after the deploy.

- [ ] **Step 1:** Write the manual test checklist. It covers:
  - the two-browser walk;
  - phone tap;
  - keyboard into walls;
  - closing a tab;
  - reconnecting after a server restart;
  - the 51st guest, with the test cap shown in the server logs only on a local run;
  - the visual comparison.
- [ ] **Step 2: Verify after merge and deploy.**
  - On https://staging.lambdaria.dev, open two different browsers or devices. Each sees the other's guest name and walk.
  - The phone checks pass.
  - `/health` reports protocol 2.
- [ ] **Step 3: Commit.** `docs: M1 manual presence checklist`

### Task 10: Eight-direction movement (shared, server, client)

Spec 6.4 "Eight directions" and 11 (8 facings), added by the owner on 2026-12-03.

**Files:**
- Modify `crates/shared/src/path.rs`, `crates/client/src/input.rs`, `crates/client/src/render/sprite.rs`, `crates/client/src/render/cache.rs` and `crates/client/src/world.rs`.
- Server: `crates/server/src/room.rs` already validates steps through `shared::path::is_valid_step` and plans click paths with `find_path`, so it only gains the tests below.
- Update `docs/adr/011-movement-model.md` with the diagonal rules.

**Interfaces:**
- `find_path` becomes 8-directional:
  - octile cost (straight 10, diagonal 14) and an octile heuristic;
  - no corner cutting: a diagonal neighbour is used only if both orthogonal tiles beside it are walkable;
  - tie-breaking stays deterministic, so the server and the client still compute the same path;
  - `max_len` still counts steps, not cost.
- `is_valid_step` accepts one orthogonal or one diagonal tile onto a walkable tile, with the same corner rule.
- **No protocol bump:** `Step { to, seq }` and `Walk` already carry tile positions. Deploy order stays server first, then client.

**Behavior:**
- **Timing:** a diagonal step takes the same time as a straight one (the existing `STEP_MS`); rate limits do not change.
- **Keyboard:** two held direction keys give a diagonal; opposite keys cancel out; releasing one key of a diagonal keeps walking in the other direction. A diagonal blocked by the corner rule does not slide along the wall: the character only turns to face it.
- **Facings:** `Facing` gains `UpLeft`, `UpRight`, `DownLeft`, `DownRight`. The four diagonal facings are drawn by code in the "A · Compact" style (same outline, light, 4-step walk with a bob). The cache sizes double: 50 looks × 8 facings × 4 frames.
- **Other players:** the facing comes from each path segment, so diagonals face correctly.

- [ ] **Step 1: Failing tests.**
  - shared: `diagonal_line`, `no_corner_cutting`, `prefers_straight_when_equal`, `deterministic` (rerun with 8 directions), `plaza_every_pair_sample` (rerun), `is_valid_step_diagonal`, `is_valid_step_refuses_corner_cut`;
  - server: `diagonal_step_is_accepted`, `corner_cut_step_is_corrected`;
  - client: `two_keys_map_to_diagonal`, `opposite_keys_cancel`, `facing_from_diagonal_segment`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Benchmark note.** The worst plaza path stays under 1 ms on CI hardware; put the number in the PR.
- [ ] **Step 4: Visual check.** A close-up screenshot of the 8 facings × 4 frames next to option A of `proporcoes-personagens.png`, plus a plaza screenshot of a diagonal walk.
- [ ] **Step 5: Manual checklist.** Add diagonal click, two-key diagonal and a corner-cut attempt to `docs/manual-tests/m1-presence.md`, then rerun it on staging after merge and deploy.
- [ ] **Step 6: Commit.** `feat: eight-direction movement with diagonal facings`

**Rust Book:** ch. 6 (`match` on the new `Facing` variants), ch. 8 (collections in A*), ch. 10 (traits: `Ord` for the heap), ch. 11 (tests).

---

**ADRs added in M1:** 009 (map format), 010 (rooms as tasks), 011 (movement model) and 012 (guest identity).

**Owner actions:** none expected. M1 needs no new accounts, secrets or spending.

**Open choices left to the Dev, and recorded in an ADR:**
- the exact plaza size and layout, within the spec 6.2 list;
- the text map file layout;
- the guest-name word list;
- the rate-limit close code.
