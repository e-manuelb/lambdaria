# M4 · World Map and Tracks Implementation Plan

> **Status:** Approved by the owner on 2026-12-09, including every open-question recommendation (questions 1–13). Designer reference: `m4-world-islands`.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev and Designer bots; the QA bot validates function, and the Designer bot reviews every PR that changes anything visible (spec section 15).

**Goal:** lessons are reached by walking. From the lobby plaza the player walks to the pier, clicks the boat, picks a destination on the dock panel (the core or any track's archipelago, which is how tracks are chosen and switched), watches a crossing of a few seconds that hides the loading, and arrives at an island as a place: an open map larger than the screen, with masters standing as NPCs (yellow "!" and a gold name tag) whose click walks there and opens the M3 master dialogue, and a boss arena behind a door, whose floor mark opens the M3 battle screen. The Java track's JVM island and its arena come first, drawn to the Designer's reference; the other islands use one generic layout until their own maps are drawn (open question 12). The island has a minimap. The HUD "Lessons" button stays as a shortcut to everything. The server decides who may sail where and who may open the arena door, with the M3 progress rules and the guest rule (guests play only the first island of each track). Four M3 server gaps are closed on the way. Everything M1, M1.6, M2 and M3 delivered keeps working on staging.

**Architecture:**
- **`shared`** (stays pure):
  - the map format grows (ADR 019 note): the floor `stone`, 11 object kinds from the reference, sailing points (`to=dock`), arena flags (`boss`, `fight`, with no boss id in the map), and NPC spots (`npc master …`, `npc ferryman …`), which hold no content id: the k-th master spot of an island hosts the island's k-th master in content order;
  - the built-in map set gains `island_jvm` and `arena_jvm` (later `island_generic` and `arena_generic`);
  - `world.rs` (new): `Place { Plaza, Island(IslandRef), Arena(IslandRef) }`, the map each place uses, and the pure rule `may_enter(outline, progress, visitor, place) -> Result<(), Barred>` built on `progress::open_islands`, `guest_may_play` and `boss_available`. The server judges with it; the client draws locks with it;
  - protocol additions (version stays 2): `ClientMsg::Sail { to }`; `ServerMsg::SailRefused`, `DoorRefused`, `IslandOpened`; `RoomKind::Island` and `RoomKind::Arena`; `RoomName.place`; `BossOver.boss`; the boss, review and progress fields of the M3 gaps.
- **`server`:**
  - islands and arenas are **rooms of a plaza instance**, as interiors are (ADR 020): opened on the first entry, keyed by place, counted in the plaza's cap of 50, dropped with the plaza. Plaza 1 (PT) has its own JVM island; Plaza 2 has another;
  - `Sail` is a door transfer whose target the player picks: accepted only on a sailing point's front tile with the walk over, and only to a place `may_enter` allows; the arena door is a door gated by the same rule;
  - a reconnect always lands in the plaza (ADR 020 unchanged).
- **`client`:**
  - the new floors and objects drawn by code (`render/topdown/`), the dock and its destination panel (Leptos) with the world map (canvas), the crossing and arrival, masters on the island map opening the existing dialogue, the arena opening the existing battle screen, and a 4:3 island minimap;
  - a `?map=<id>` debug view (debug builds only) to draw any map without a server, for screenshots;
  - visited islands kept in localStorage for display only (spec 12.1).
- **No deploy change and no migration:** the chat's room key is text (`chat::room_key`), so island rooms need no schema change. Content is untouched.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections 6.1 (world map, boats, quick return, track identity, minimap), 6.2 (the dock in the plaza), 6.3 (islands as open maps with interiors), 6.4 (clicking a master walks there and opens the lesson), 6.6 (unlocking, free movement between tracks, guests), 7.2 (choose and switch tracks, take several), 8.1 (guests), 11 (style, masters' gold tag and "!", bosses in an arena interior, minimap), 12.1 and 12.4 (client storage, content on demand, the `.wasm` ceiling) and 13 (M4 row). ADRs 009, 010, 019, 020, 021, 024, 029, 030, 031, 033, 035, 037, 038 and 039.

**Visual references:**
- **Existing and approved:** `docs/superpowers/specs/assets/top-down-village.html` (the world look, characters, the master's gold name tag and "!"), the M1.6 references (`top-down-maps.html`, `top-down-objects.html`), and the M3 references `m3-lessons-ide`, `m3-backpack-review` and `m3-boss-battle` (dialogue, reviews, battle screen, boss figures).
- **Drawn for M4, approved for planning, final approval in Task 1:** `~/OpenBot/Shared/lambdaria-design/briefs/m4-world-islands/` (`world.html` with every screen, `maps/island_jvm.map`, `maps/arena_jvm.map`, `maps/plaza_dock.diff`, `keys.md` with 45 new keys of which 44 are for the game, and 55 shots in `shots/`). Once approved it is committed to `docs/superpowers/specs/assets/m4-world-islands/` (HTML and JS) and `docs/images/m4/` (PNG) in the first code PR that uses it (Task 9), and that PR cites it.
- The world map's layout follows the spec's `assets/mapa-mundi.png` (core in the middle, one archipelago per track). Each track's biome is drawn by rule from spec 6.1; **no official language logos or mascots, nothing copied from a specific game**.

## Global Constraints

- **Starts after M3** (Task 23 merged as `a39ac4a`) and builds on the top-down client of M1.6. The C1 content workstream (Rust track) keeps running in parallel; it touches `content/` only.
- **Carried over from M0–M3:**
  - the `shared` purity rule (no `tokio`, `sqlx`, `axum`, `web-sys`, `js-sys`, `leptos`; CI's purity check);
  - English in the repository; PT text only in content and in `pt` Fluent files;
  - teaching comments `// Book ch. N (topic): ...`;
  - no hardcoded visible text: UI strings are Fluent keys in `crates/client/locales/{pt,en}/main.ftl` (the 44 game keys of the reference's `keys.md`; `ref-option` is reference-only and is not added); island, track, master and boss names come from the content, in the player's language;
  - no secrets or personal data in code, logs, CI output, commits or PRs;
  - the Co-Authored-By trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and no AI attribution in titles, bodies or comments;
  - **protocol v2, additive only** (ADR 020's rule): new messages, new enum variants an old client skips, new fields with `#[serde(default)]` left out of the JSON when empty. If a task finds it needs an incompatible change, it stops and asks the Tech Lead.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (with `DATABASE_URL`, as in CI), `trunk build --release` and `ci`, including the content check and the release-mode walk termination test (ADR 038) for every new map.
  - **Visual tasks** (marked "Visual" below) also need **"Designer approved the PR head"**, on the same SHA as QA's approval. The PR carries screenshots (desktop 1000×800, phones 360×800 and 390×844, PT and EN, and night where the reference has it) next to the matching shots of the reference.
  - Lean review (owner, 2026-12-07) applies only to fixes that fit its rule; none of the tasks below fits it, since each touches `shared`, the server, or a new look.
  - Designer tasks are done when the reference is approved by the owner.
- **The server is the judge.** Which place a player may sail to, whether the arena door opens, the guest rule and every lock are decided on the server with `shared::world::may_enter`, whatever the client shows. The client uses the same function only to draw locks. A forged `Sail` or a door used from the wrong tile changes nothing.
- **Answers never reach the client before the player answers (ADR 004, spec 7.3).** M4 adds boss lines, counters and ticket fields to the boss messages (Task 3): none of them is an answer, and the right technique or option still travels only in `BossResult`. Maps hold no content ids and nothing from `lambdaria-quiz`.
- **Guests** sail only to the first island of each track and of the core (today `core/networking`, `java/jvm`, `rust/fundamentals`), and open those islands' arenas. Everything else is refused with `SignInToPlay`.
- **No migration in M4.** If a task finds it needs one, it is expand-only and the task asks the Tech Lead first.
- **Budget:** nothing new costs money. No new service, no new dependency expected in any crate. If a client task wants a crate, it asks first.
- **Size ceiling (ADR 037):** the release `.wasm` is about **635 KB gzip** at the start of M4; its ceiling is **1,048,576 B gzip** (`gzip -9c dist/*.wasm | wc -c` after `trunk build --release`). Every client PR states the number and the change since `main`; a jump over 30 KB is explained in the PR. The new art is drawn by code and cached, as in M1.6; the world map is drawn from rules, not stored. A PR that would cross the ceiling explains what it tried and waits for the Tech Lead.
- **ADRs in the same PR as the decision.** M4 adds **ADR 040, "Places, sailing and gated doors"** (Task 6, completed by Task 7). It adds dated notes to ADR 019 (map grammar, Task 5), ADR 020 (islands and arenas as rooms of a plaza, Task 7), ADR 031 (`IslandOpened` and the progress push after a claim, Task 2) and ADR 033 (the boss messages, Task 3).
- **Genre conventions only:** a pier, a boat, a ferryman, a world map with routes, an arena with braziers. Nothing copied from a specific game; no official language logos or mascots in biomes, banners, flags or icons.

## Review Focus

1. **The server is the judge.** Each is refused with the right reason and changes nothing: a `Sail` away from a sailing point, mid-walk, to a locked island, by a guest to a second island, to an unknown island; the arena door with masters missing; a guest at an arena of a second island; a flood of `Sail` (rate limit, then 1008).
2. **Places and rooms.** Sailing from Plaza 1 lands on Plaza 1's island; islands and arenas count in the plaza's cap of 50; a player who sails back lands at the plaza's dock; a reconnect lands in the plaza; chat said on an island reaches only that island.
3. **Walking to lessons.** Plaza → pier → boat → crossing → island → master → dialogue → chapter works for a guest and an account, PT and EN, desktop and phone; the "Lessons" button still opens the catalog anywhere.
4. **The arena.** The door says what is missing and stays shut; once open, the floor mark starts the island's next boss in the existing battle screen; beating every boss sends `IslandOpened`, and the dock panel shows the next island open without a reload.
5. **No answer leaks.** A WebSocket capture of a fight shows the right technique only in `BossResult`; maps and the new HTTP-free world data hold nothing from the quiz.
6. **Nothing that works breaks.** The M1, M1.6, M2 and M3 checklists (`docs/manual-tests/m1-presence.md`, `m1-6-top-down.md`, `m2-accounts-chat.md` parts A and B, `m3-lessons.md`) still pass; old tabs open during a deploy keep working in the plaza.
7. **Visual fidelity (Designer).** Dock, panel, world map, crossing, arrival, island, masters, arena and minimap match the Task 1 reference, desktop and phone, PT and EN, day and night.
8. **Size and speed.** The `.wasm` within the ceiling (ADR 037); an island's first frame on a mid-range phone within the crossing time.

---

### Task 1: Final M4 reference (Designer)

**Owner:** Designer. **Output:** the same folder, `~/OpenBot/Shared/lambdaria-design/briefs/m4-world-islands/`, revised.

**Behavior:**
- Apply the owner's answers to the open questions below (each changes the reference only where it says so).
- **Master spots:** one outdoor spot for each of the JVM island's 14 masters (open question 8), written as `npc master <x>,<y> facing=<f>` lines in content order; the island grows only if they do not fit at 48×36.
- **The arena's two bosses** in sequence on one dais (open question 9): what the dais shows before, between and after them.
- **Map grammar as the code will read it:** no boss ids in maps (`dais … boss`, `floor_mark … fight` as flags); NPC spots as `npc` lines, not comments; the island's study room door closed in M4 (no `to=`), since the study room's door leads back to the plaza.
- **The generic island and arena** (open question 12): one layout with at least 25 master spots (Algorithms has 25), a dock, an arena door, drawn with a neutral palette that each track's biome tints; the shots of one core island (Networking) and one track island (Rust fundamentals).
- **The minimap's door colour**, distinct from the master gold (remaining defect).
- Fix the remaining defects that are cheap: the drying floors' texture and variation by seed, the JS/TS and Go labels on the world map.
- The Designer's own list of defects, and the `m4-check` summary from `tools/shoot.mjs`.

- [ ] **Step 1: Revise the screens, maps, shots and key table.**
- [ ] **Step 2: The Tech Lead takes it to the owner, one decision at a time; revise until approved.**

**Done when:** the owner approves the reference, and its folder holds the HTML, the final `island_jvm.map`, `arena_jvm.map`, `plaza_dock.diff`, the generic maps (if open question 12 is accepted), the shots and the key table.

**Rust Book:** none (design).

### Task 2: Island opened, the boss in `BossOver`, and progress after a claim (shared, server)

**Not visual:** QA only. M3 gaps (board row 442), needed by M4's dock panel and arena.

**Files:**
- Modify `crates/shared/src/protocol.rs`, `crates/shared/src/progress.rs` (a pure `newly_opened(outline, before, after) -> BTreeSet<IslandRef>`), `crates/server/src/boss.rs`, `crates/server/src/auth/routes.rs` (claim), `crates/server/src/rooms.rs` (a notice to the seat holder); tests in `crates/server/tests/it/boss.rs`, `receipts.rs`; a dated note in `docs/adr/031-progress-unlocking-review-receipts.md`.

**Interfaces:**
- `ServerMsg::IslandOpened { island: IslandRef }`, one per island a victory opened, after the `Progress` frame (guests: after `BossOver`).
- `BossOver` gains `boss: Option<BossId>` (`#[serde(default)]`; the server always fills it).

**Behavior:**
- A re-fought boss opens nothing and sends no `IslandOpened`.
- After `POST /me/progress/claim` merges receipts, the account's live connection (the seat holder of ADR 039) gets a fresh `Progress` frame, and `IslandOpened` for islands the claim opened. No live connection: nothing to send.

- [ ] **Step 1: Failing tests.** `newly_opened_lists_only_new_islands`, `island_opened_after_last_boss`, `no_island_opened_on_refight`, `guest_victory_sends_island_opened`, `boss_over_names_the_boss`, `boss_over_without_boss_still_decodes`, `claim_pushes_progress_to_live_connection`, `claim_without_connection_is_fine`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): island opened notice, boss id on BossOver, progress after a claim`

**Done when:** the tests pass; locally a dev-login account beating the second JVM boss gets `IslandOpened { java/spring }`, and a guest's claim updates a signed-in tab without a reload.

**Rust Book:** ch. 8 (`BTreeSet` difference), ch. 6 (an `Option` field added without breaking old clients), ch. 16 (a message to another task over a channel).

### Task 3: Complete boss messages: lines, counters, ticket fields, code options (shared, server)

**Not visual:** QA only (the client shows them in Task 15). M3 gap (board row 442).

**Files:**
- Modify `crates/shared/src/study.rs` (`BossView`, `BossLines`), `crates/shared/src/protocol.rs`, `crates/content/src/view.rs` or the assessment builder (wherever the boss's lines and ticket fields are read; the Dev checks the quiz format of ADR 015), `crates/server/src/boss.rs`; tests in `crates/server/tests/it/boss.rs`; a dated note in `docs/adr/033-solo-boss-battle.md`.

**Interfaces:**
- `BossStarted` gains `lines: Option<BossLines { start, phase2, defeat, victory }>` in the player's language.
- `BossRefused::Locked` answers carry the boss's `locked` line when the boss exists (`line: Option<String>` on `BossRefused`).
- `BossTurn` gains `n: u8, of: u8, phase: u8` (item n of the current phase's queue, counted as the Atlas does).
- `BossView::Attack` gains `ticket: Option<TicketView>` with the ticket header fields the content has (for `format = ticket`).
- Phase 2 `Choice` gains `code: bool` (options are code, drawn monospaced) with `lang` when they are.
- If the assessment builder changes, `BUNDLE_FORMAT_VERSION` is bumped (ADR 029's rule).

**Behavior:**
- Lines, counters and ticket fields are not answers; they may be sent before an answer. The right technique or option stays only in `BossResult`.
- Logs: counts only, as before.

- [ ] **Step 1: Failing tests.** `boss_started_has_lines_in_player_language`, `locked_refusal_has_locked_line`, `turn_counts_items_per_phase`, `ticket_attack_has_header_fields`, `code_options_flagged`, `no_key_in_any_frame_before_answer` (the M3 capture test, extended), `old_client_frames_still_decode`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): boss lines, counters, ticket fields and code options`

**Done when:** the tests pass; a local capture of a `jvm-golem` fight against the real quiz shows the lines and counters and passes Review Focus 5.

**Rust Book:** ch. 5 (structs as wire shapes), ch. 6 (`Option` fields), ch. 11.

### Task 4: Review details: how late, and which chapters slipped (shared, server, client)

**Visual** (texts in the backpack's reviews tab and the review's ending). Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `m3-backpack-review` (already approved). M3 gap (board row 442). **Not on the critical path:** if M4 runs long, this task moves to the next plan.

**Files:**
- Modify `crates/shared/src/progress.rs` / `study.rs`, `crates/server/src/progress.rs`, `study.rs`; `crates/client/src/ui/backpack.rs`, `ui/review.rs`, both `main.ftl` (keys already in the M3 reference); tests in `crates/server/tests/it/review.rs` and the client's unit tests.

**Interfaces:**
- `ProgressView` gains `reviews_late: BTreeMap<MasterId, u16>` (days late, 0 = due today; `#[serde(default)]`); `reviews_due` stays for older clients.
- In a review, `QuestionResult` gains `chapter: Option<u8>`; `ReviewDone` gains `missed: Vec<u8>` (chapters with a wrong answer).

**Behavior:**
- The reviews tab says "due today" or "N days late"; the failed review's ending lists the chapters to study again, each opening the master dialogue at that chapter.

- [ ] **Step 1: Failing tests.** `reviews_late_counts_utc_days` (paused clock), `review_question_result_names_chapter`, `review_done_lists_missed_chapters`, `reviews_tab_late_text`, `failed_ending_lists_chapters`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Reviews tab and both endings, desktop and phone, PT and EN.
- [ ] **Step 4: Commit.** `feat: how late each review is and which chapters slipped`

**Done when:** the tests pass; locally, with the shortened review day (`LAMBDARIA_REVIEW_DAY_SECS`), a master two "days" late says so, and a failed review lists its chapters; size in the PR.

**Rust Book:** ch. 8 (`BTreeMap`), ch. 6, ch. 11 (time in tests).

### Task 5: Map grammar and the JVM island and arena maps (shared)

**Not visual:** QA only. The new maps are loaded but not reachable yet; `plaza.map` does not change in this task. Starts after Task 1 is approved.

**Files:**
- Modify `crates/shared/src/map.rs` (`Tile::Stone`), `crates/shared/src/map/object.rs` (11 kinds, sailing points, `boss` and `fight` flags, `npc` spots), `crates/shared/src/map/tests.rs`; create `crates/shared/maps/island_jvm.map`, `arena_jvm.map` (from Task 1); a dated note in `docs/adr/019-map-object-layer.md`.

**Interfaces:**
- `Tile::Stone` (walkable, legend name `stone`).
- `ObjectKind`: `CoffeeBush`, `SackPile`, `Barrel`, `PortSign`, `DryingFloor`, `Boat`, `Brazier`, `Dais`, `FloorMark`, `WallBanner`, `RoasterShed` (names as in the reference).
- `to=dock` on an object with a `front` tile marks a **sailing point** (`Map::sailing_point_at(front)`); it is not a door link.
- `Npc { role: Master | Ferryman, at, facing }` from `npc <role> <x>,<y> facing=<f>` lines in `objects`; `Map::master_spots()` in file order. NPCs do not block.
- `dais … boss` and `floor_mark … fight` are flags (`Map::fight_mark()`).
- `map::ISLAND_JVM`, `map::ARENA_JVM` in `maps()`.

**Behavior:**
- Load checks (typed errors): a sailing point's front is walkable and beside its footprint; NPC spots walkable and not inside a footprint; an arena has exactly one fight mark and one boss dais; every map without a spawn is entered by a door; every map with a spawn other than the plaza has a sailing point.
- The island's study room door has no link in M4 (Task 1).

- [ ] **Step 1: Failing tests.** `stone_in_walkable_table`, `new_kinds_round_trip_names`, `island_jvm_every_walkable_reaches_spawn`, `arena_and_island_doors_link_both_ways`, `sailing_point_parses_and_is_not_a_door`, `npc_spots_in_file_order`, `npc_spot_inside_footprint_is_an_error`, `arena_needs_one_fight_mark`, `bounded_steps_on_every_island_pair` (release step, ADR 038), `plaza_map_unchanged`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(shared): island map grammar and the JVM island and arena`

**Done when:** the tests pass; `cargo tree -p lambdaria-shared` is unchanged; the client still builds (new kinds draw nothing until Task 9, and no reachable map uses them).

**Rust Book:** ch. 6 (new enum variants and the `match`es the compiler points at), ch. 8 (strings while parsing), ch. 9 (typed load errors), ch. 11.

### Task 6: Places and who may enter them (shared) and ADR 040

**Not visual:** QA only.

**Files:**
- Create `crates/shared/src/world.rs`; modify `crates/shared/src/protocol.rs`, `crates/shared/src/lib.rs`; create `docs/adr/040-places-sailing-gated-doors.md`; update `docs/adr/README.md`.

**Interfaces:**
- `Place { Plaza, Island(IslandRef), Arena(IslandRef) }` (serde-tagged); `map_of(&Place) -> Option<&'static str>` (`java/jvm` → `island_jvm` / `arena_jvm`; other islands → the generic maps after Task 17, `None` before).
- `Visitor { Guest, Account }`; `may_enter(&Outline, &Progress, Visitor, &Place) -> Result<(), Barred>` with `Barred { Locked(Missing), SignInToPlay, NoMap, UnknownIsland }`:
  - plaza: always;
  - island: in the outline, has a map, in `open_islands`, and for guests `guest_may_play`;
  - arena: its island may be entered, and at least one of its bosses is available (`boss_available`) or beaten; otherwise `Locked` with what is missing (masters left), which the door shows.
- `next_boss(&Outline, &Progress, &IslandRef) -> Option<BossId>`: the first unbeaten boss in content order; when all are beaten, the last (fought again).
- Protocol: `RoomKind::Island` (`room-island`) and `RoomKind::Arena` (`room-arena`); `RoomName.place: Option<IslandRef>` (`#[serde(default)]`, left out for the plaza and the study room); `ClientMsg::Sail { to: Place }`; `ServerMsg::SailRefused { reason: SailRefusal }` (`Barred` reasons plus `NotAtDock`, `SlowDown`); `ServerMsg::DoorRefused { reason: Barred }`.

**Behavior:**
- Pure and table-tested; no server change yet (the server never sends the new messages until Task 7).
- **ADR 040:** places, islands and arenas as rooms of a plaza instance, sailing as a door whose target the player picks, the gated arena door, why masters are client-side NPCs (static, content order, nothing to judge until a chapter starts), why maps hold no content ids, guests' places, reconnect lands in the plaza, and why the "Lessons" shortcut keeps starting chapters and bosses anywhere (M3 rules unchanged).

- [ ] **Step 1: Failing tests.** `plaza_always_enterable`, `first_island_of_each_track_enterable`, `locked_island_reports_missing_boss`, `guest_only_first_islands`, `island_without_map_is_no_map`, `arena_needs_an_available_or_beaten_boss`, `arena_reports_masters_left`, `next_boss_in_content_order_then_last`, `room_name_without_place_decodes`, `unknown_room_kind_is_skipped_by_old_decoder`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(shared): places and the rule for entering them (ADR 040)`

**Done when:** the tests pass; CI's purity check passes.

**Rust Book:** ch. 6 (`Place` and `Barred` with `match`), ch. 9 (`Result` with a reason), ch. 13 (iterator chains over the outline), ch. 11 (table-driven tests).

### Task 7: Island and arena rooms, sailing and the gated arena door (server)

**Not visual:** QA only (WebSocket test client). Tests use a fixture plaza with a dock (`crates/server/tests/fixtures/plaza-dock.map`); the real plaza gets its boat in Task 10.

**Files:**
- Modify `crates/server/src/rooms.rs` (places per plaza instance), `room.rs` (`Command::Sail`, gated `UseDoor`), `ws.rs` (`Sail`, the access check with the connection's progress), `chat.rs` (`room_key` with the place, e.g. `island:java/jvm:pt:1`), `limit.rs`; tests in `crates/server/tests/it/world.rs`; dated note in `docs/adr/020-interiors-as-rooms.md`; complete ADR 040.

**Behavior:**
- **Rooms.** A plaza instance keeps its places in a `BTreeMap<Place, Interior>`; an island or arena room opens on its first entry, speaks the plaza's language, counts in the plaza's cap, and is dropped with the plaza (ADR 020's rules).
- **Sailing.** The connection checks `may_enter` with its progress (the account's, or the guest's from its receipts); if barred, `SailRefused { reason }`. Otherwise the room checks that the player stands on a sailing point's front tile with the walk over (`STEP_EARLY_SLACK_MS`, as for doors); if not, `SailRefused { NotAtDock }` and `Corrected`. Accepted: `Left` in the old room, `Join` in the target at its spawn (islands) or the plaza's dock front tile (sailing back), and a fresh `Welcome`. The outbox moves with the player, as through a door.
- **The arena door.** `UseDoor` on a door whose link targets an arena map carries the connection's allowed arena (`may_enter` for `Arena(island)`); barred: `DoorRefused { reason }` and `Corrected`. The arena's way out returns to the island door's front tile.
- **Unchanged:** `StartChapter` and `StartBoss` keep M3's rules, wherever the player stands (the "Lessons" shortcut).
- **Rate limit:** `Sail` uses the movement bucket. **Logs:** counts only (sails, refusals by reason, places open).
- **Reconnect** lands in the plaza.

- [ ] **Step 1: Failing tests.** `sail_from_dock_reaches_island_spawn`, `sail_away_from_dock_is_refused`, `sail_mid_walk_is_refused`, `guest_sails_only_to_first_islands`, `locked_island_refused_with_missing`, `sail_back_lands_on_plaza_dock`, `places_count_in_plaza_cap`, `island_of_plaza_2_is_its_own_room`, `arena_door_refused_until_masters_done`, `arena_door_opens_for_guest_on_jvm`, `arena_exit_returns_to_island_door`, `places_dropped_with_plaza`, `reconnect_lands_in_plaza`, `chat_on_island_stays_on_island`, `start_boss_still_works_from_plaza`, `sail_flood_closes_with_1008`, `world_logs_have_no_ids`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): islands and arenas as rooms, sailing and the arena door`

**Done when:** the tests pass; the staging deploy is green and old tabs keep playing in the plaza; locally a WebSocket script sails a guest to `java/jvm`, enters the arena and comes back, and is refused for `java/spring`.

**Rust Book:** ch. 8 (`BTreeMap` keyed by an enum), ch. 9, ch. 16 (oneshot replies between tasks), ch. 17 (the `select!` loop of the connection).

### Task 8: Sailing to a track sets the player's track (server, client)

**Not visual:** QA only. Only if open question 13 is accepted; otherwise it leaves the plan.

**Files:**
- Modify `crates/server/src/ws.rs` (after an accepted `Sail`), `crates/server/src/auth/profile.rs` (or wherever `/me`'s track is written); `crates/client/src/api.rs`; tests in `crates/server/tests/it/world.rs`.

**Behavior:**
- An accepted `Sail` to an island of a language track (not the core) sets the account's track to it, with no migration (the M2 column). `/me` and the next chapter's code variants follow (M3 choice 13, ADR 035). The core leaves it unchanged. Guests: nothing stored on the server.
- The dock panel's "Your track" tabs (Task 10) are the account's track plus every track with progress.

- [ ] **Step 1: Failing tests.** `sail_to_track_island_sets_track`, `sail_to_core_keeps_track`, `guest_sail_stores_nothing`, `variant_follows_new_track_next_chapter`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): sailing to a track's archipelago switches the player's track`

**Done when:** the tests pass; locally an account sails to `rust/fundamentals`, and a core chapter then shows the Rust variant.

**Rust Book:** ch. 6, ch. 17 (an async write after the transfer).

### Task 9: Island art: floors, objects and building variants (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`sheet-m4-world-islands.png`, `island-overview.png`, the island and arena shots).

**Files:**
- Modify `crates/client/src/render/topdown/floors.rs` (soil, stone, foam on west, east and south shores), `objects.rs`, `buildings.rs` (variants `arena:jvm`, `study_room:clay`, `house_small:clay`, `house_small:clay_dark`), `night.rs` (braziers, roaster window), `palette.rs`; create `render/topdown/island.rs` if `objects.rs` grows too long; modify `crates/client/src/debug.rs` (`?map=<id>`: any map of the set drawn around a client-side player, no server); copy the reference into `docs/superpowers/specs/assets/m4-world-islands/` and `docs/images/m4/`.

**Behavior:**
- The 11 kinds drawn by code, cached once per object (the boat 4 frames, braziers 3, the roaster's smoke 3, stepped as the layer of life); drying floors vary by seed; nothing drawn below or beside its footprint; measured heights match each map's `h=`.

- [ ] **Step 1: Failing tests.** `every_object_kind_has_a_drawing`, `drawings_inside_footprint_and_height`, `stone_and_soil_drawn`, `foam_on_three_shores`, `animation_frame_counts`, `drying_floor_varies_by_seed`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** `?map=island_jvm` and `?map=arena_jvm`, day and night, desktop and phones, next to the reference.
- [ ] **Step 4: Commit.** `feat(client): draw the JVM island and arena floors and objects`

**Done when:** the tests pass; the plaza looks the same as before (M1.6 checklist screenshots); size in the PR.

**Rust Book:** ch. 5 and 6 (one drawing per kind with `match`), ch. 13 (closures for the pixel loops).

### Task 10: The dock and the destination panel (client, plaza map)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`dock`, `dock-picker`, `dock-picker-guest`, `dock-picker-other`, `dock-picker-en`, phones).

**Files:**
- Modify `crates/shared/maps/plaza.map` (the reference's `plaza_dock.diff`: boat, port sign, barrel, ferryman spot); create `crates/client/src/ui/dock.rs`, `crates/client/src/visited.rs` (pure; localStorage through `storage.rs`); modify `scene.rs` (clicking the boat walks to its front tile, then opens the panel), `render/names.rs` (the ferryman's blue NPC tag), `net.rs` (`Sail`, `SailRefused`), `app.rs`, both `main.ftl`.

**Behavior:**
- The boat is the click or tap target, with the hint "Click/Tap the boat to travel"; walking onto its front tile also opens the panel.
- **Panel:** tabs for the core, "Your track" ones (star badge on phones, text kept for screen readers), and "Other tracks"; each island with its state from `shared::world::may_enter` and the `Progress` frame: visited with "Quick return", open, locked ("Beat the boss of …"), guests' "Sign in with GitHub", and "N more islands coming soon" up to the 8-island curriculum; the footer with the destination, "About a 4 s crossing" and "Set sail" (disabled on a locked pick). Phone: full screen, fixed footer, tabs on one line at 360 px, 48 px tall.
- The world map pane is left out (list full width) until Task 11.
- Visited islands are stored in `lambdaria.visited.v1` (display only; the server ignores it).
- `IslandOpened` (Task 2) refreshes the panel and shows the M3 "island opened" notice.

- [ ] **Step 1: Failing tests.** `tabs_core_then_own_then_other`, `island_states_from_progress`, `guest_sees_sign_in_beyond_first`, `planned_count_to_eight`, `sail_disabled_on_locked_pick`, `visited_round_trip_and_cap`, `boat_click_walks_then_opens_panel`, `every_new_key_in_pt_and_en`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Dock day and night, the panel for an account, a guest and "Other tracks", desktop and phones, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): the plaza dock and the destination panel`

**Done when:** the tests pass; locally, "Set sail" to the JVM island is accepted by the server (the crossing comes in Task 12; until then the island appears at once) and a locked pick is refused with its reason; size in the PR.

**Rust Book:** ch. 8, ch. 13 (closures in Leptos handlers), ch. 9 (storage errors are not fatal).

### Task 11: The world map (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`world-map`, `world-map-en`, the panel's map pane, "See the whole map").

**Files:**
- Create `crates/client/src/render/worldmap.rs` (pure layout and drawing rules), modify `ui/dock.rs`, both `main.ftl`.

**Behavior:**
- The core in the middle, one archipelago per track, routes as dotted lines; each track's biome from a rule (spec 6.1), with no logos; island shapes from a fixed seed.
- States: visited (flag), "You are here" (small boat), open, the **next** locked island per archipelago with a padlock, the ones further on as faded silhouettes ("Further on"), planned as dotted outlines ("Coming soon"); the selected track highlighted; labels never overlap.
- Drawn once per language and progress, cached; in the panel's pane and full screen.

- [ ] **Step 1: Failing tests.** `layout_is_deterministic`, `one_padlock_per_archipelago`, `further_islands_are_silhouettes`, `every_track_has_a_biome_rule`, `labels_do_not_overlap`, `you_are_here_follows_place`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Desktop and phone, PT and EN, an account with Java progress and a guest.
- [ ] **Step 4: Commit.** `feat(client): the world map in the dock panel`

**Done when:** the tests pass; size in the PR (the map is drawn from rules: no image data).

**Rust Book:** ch. 5, ch. 8 (`Vec` of shapes), ch. 13.

### Task 12: Crossing, arrival and the way back (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`crossing`, `arrival`, `arrival-en`, phones).

**Files:**
- Create `crates/client/src/crossing.rs` (pure, like `door.rs`); modify `scene.rs`, `app.rs`, `hud.rs`, both `main.ftl`.

**Behavior:**
- "Set sail" sends `Sail` and starts the crossing at once: the boat bobbing 1 px in steps over moving sea, the top band "Heading to …" with progress, for `CROSSING_MS` (4,000 ms, one constant; open question 6). The server's `Welcome` for the island is held until the crossing ends; meanwhile the island's floor and object caches are built and the outline is fetched if missing (the crossing hides the loading, spec 6.1). `prefers-reduced-motion`: a still boat, same duration.
- A `SailRefused` during the crossing ends it and reopens the panel with the reason.
- **Arrival:** the band "JVM Island · Java track" in the HUD layer, top centre, about 3 s (phone: below the minimap row).
- **Way back:** the island's boat opens the same panel (the plaza and every island), with the same crossing.
- A disconnect during the crossing reconnects into the plaza, as always.

- [ ] **Step 1: Failing tests.** `crossing_lasts_at_least_crossing_ms`, `welcome_held_until_crossing_ends`, `refusal_ends_crossing_and_reopens_panel`, `arrival_band_text_and_timeout`, `reduced_motion_is_still`, `disconnect_mid_crossing_lands_in_plaza`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Crossing and arrival, desktop and phones, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): the boat crossing and the arrival on an island`

**Done when:** the tests pass; on staging a guest sails plaza → JVM → plaza in PT and EN; size in the PR.

**Rust Book:** ch. 6 (the crossing's states), ch. 17 (a fetch while the animation runs).

### Task 13: Masters on the island (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`island`, `master`, `master-walk`, `island-overview-markers`).

**Files:**
- Create `crates/client/src/masters.rs` (pure: spots to masters); modify `scene.rs`, `render/names.rs` (gold tag), `render/topdown/` (the "!" 6×13 px with a 1 px outline and a stepped 1 px bob; the green check of a finished master, open question 4; the M3 blue "?" when a review is due), `ui/dialogue.rs` (opened from the map), `input.rs`.

**Behavior:**
- The island's masters (outline, content order) stand on the map's master spots in order, drawn with their `npc_look` colours (`ui/npc.rs`). A master without a spot (more masters than spots) stays in the catalog only, and a console warning names the island.
- Marker: "!" with a new lesson, the check when done, "?" when a review is due (the "?" wins over the others).
- Clicking or tapping a master walks to the tile in front of it (the ADR 038 walk to that tile) and opens the existing master dialogue when the walk ends; a click elsewhere cancels it. Keyboard: walking onto the tile in front and pressing Enter does the same.
- Names never hide under the HUD (the reference's camera rule).

- [ ] **Step 1: Failing tests.** `masters_fill_spots_in_content_order`, `master_without_spot_is_catalog_only`, `marker_new_done_or_review`, `click_master_walks_then_opens_dialogue`, `other_click_cancels_dialogue`, `enter_in_front_opens_dialogue`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Island with masters in each state, the walk and the dialogue, desktop and phones, PT and EN, night.
- [ ] **Step 4: Commit.** `feat(client): masters stand on the island and open their lessons`

**Done when:** the tests pass; locally a guest walks to Mestre Nonato's spot on the JVM island and plays a chapter from the dialogue; size in the PR.

**Rust Book:** ch. 8 (`zip` of spots and masters), ch. 13, ch. 6.

### Task 14: The arena (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`arena-door`, `arena-door-open`, `arena`, `arena-night`, `arena-battle`, phones).

**Files:**
- Create `crates/client/src/arena.rs` (pure: door state, next boss, mark); modify `scene.rs`, `render/boss.rs` (the figure standing on the dais), `ui/battle.rs` (opened from the mark), `door.rs` (`DoorRefused` notice), both `main.ftl`.

**Behavior:**
- **The door:** shut with "N masters left" (from `shared::world::may_enter`, display only), "Enter the arena" when open; the server's `DoorRefused` shows its reason.
- **Inside:** stone floor, banners, braziers, the island's next boss (`next_boss`) on the dais in its M3 figure, and the hint "Step on the mark to face the boss". Stepping onto (or clicking) the floor mark sends `StartBoss` for that boss and opens the existing battle screen; "Back" returns to the arena.
- After a victory the dais shows the next boss; when both are beaten, the last one, to fight again; `IslandOpened` shows the M3 notice.
- The catalog's boss entries still start fights from anywhere.

- [ ] **Step 1: Failing tests.** `door_state_from_rule`, `door_refused_shows_reason`, `dais_shows_next_boss`, `mark_starts_next_boss`, `back_returns_to_arena`, `both_beaten_shows_last`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Door shut and open, the arena day and night, the battle opened from the mark, desktop and phones, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): the JVM boss arena`

**Done when:** the tests pass; locally a guest with the JVM masters done enters, beats `jvm-golem` from the mark, then sees `jvm-null-pointer` on the dais; size in the PR.

**Rust Book:** ch. 6, ch. 13.

### Task 15: The battle screen shows lines, counters, tickets and code options (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `m3-boss-battle` (already approved). Starts after Task 3.

**Files:**
- Modify `crates/client/src/ui/battle.rs`, `study/battle.rs`, both `main.ftl` (keys from the M3 reference, if any are missing).

**Behavior:**
- The boss's `start`, `phase2`, `defeat`, `victory` lines and the `locked` line in the text box; "Attack n of N" / "Question n of N"; the ticket card header; phase 2 options as code when flagged.

- [ ] **Step 1: Failing tests.** `lines_shown_at_each_moment`, `counter_text`, `ticket_header_fields`, `code_options_monospaced`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Each moment, desktop and phone, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): boss lines, counters, tickets and code options`

**Done when:** the tests pass; size in the PR.

**Rust Book:** ch. 6, ch. 8.

### Task 16: The island minimap (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`minimap`, `minimap-en`, `hud`, `hud-minimap-rule`).

**Files:**
- Modify `crates/client/src/render/topdown/minimap.rs`, `app.rs`, both `main.ftl`.

**Behavior:**
- A 4:3 panel (144×108 desktop, 96×72 phone; open question 3) for every place, plaza included, with the same whole-pixels-per-tile rule; your dot, others' dots, masters (gold "!" dot, green when done), doors in the Task 1 colour, the dock boat; the place's name below ("JVM Island", "Arena · JVM Island", "Lambda Plaza"). Friends come with M5.

- [ ] **Step 1: Failing tests.** `panel_is_four_by_three`, `whole_pixels_per_tile_on_phone_island`, `master_dots_new_and_done`, `door_colour_differs_from_master`, `place_label_for_each_place`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Plaza, island and arena, desktop and phones, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): the island minimap`

**Done when:** the tests pass; size in the PR.

**Rust Book:** ch. 3 (integer arithmetic), ch. 11.

### Task 17: The generic island and arena for every other island (shared, client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (generic layout). Only if open question 12 is accepted.

**Files:**
- Create `crates/shared/maps/island_generic.map`, `arena_generic.map`; modify `crates/shared/src/world.rs` (`map_of` for every other island), `crates/client/src/render/topdown/palette.rs` (a biome tint per track and for the core); tests in `crates/shared/src/map/tests.rs` and `crates/server/tests/it/world.rs`.

**Behavior:**
- Every island in the outline without its own map uses the generic island and arena, tinted by its track's biome (spec 6.1, no logos). The room is still per island (`Place` carries the island), so two generic islands never share a room.
- A test over the real `content/` checks every island has at least as many master spots as masters (so a C-track PR that adds a master past the spots fails CI and calls for a map).

- [ ] **Step 1: Failing tests.** `generic_maps_load_and_reach_spawn`, `every_island_has_a_map`, `spots_cover_every_island_masters` (real content), `generic_rooms_are_per_island`, `biome_tint_per_track`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Networking and Rust fundamentals islands and arenas, desktop and phones, PT and EN.
- [ ] **Step 4: Commit.** `feat: a generic island and arena for islands without their own map`

**Done when:** the tests pass; locally a guest sails to `core/networking`, studies with a master there and fights `harbor-timeout` from its arena; size in the PR.

**Rust Book:** ch. 6, ch. 8.

### Task 18: Docs for contributors and the spec updates (docs)

**Not visual:** QA only.

**Files:**
- Create `docs/maps.md` (how to add an island map: grammar, master spots, sailing points, arenas, the checks); update `CONTRIBUTING.md`, `README.md` "planned features", `AGENTS.md` (layout), `CHANGELOG.md`; the spec (6.1 quick return, 11 the finished-master check and the ferryman's tag, as the owner decides); `docs/superpowers/plans/2026-12-03-roadmap.md` (M4 row).

**Behavior:**
- A contributor can add a master spot or a new island map following `docs/maps.md`, and the checks say what is wrong.

- [ ] **Step 1: Write; QA adds a spot to a scratch copy following the steps.**
- [ ] **Step 2: Commit.** `docs: island maps and the M4 spec updates`

**Done when:** QA's run of the steps works and the PR lists it.

**Rust Book:** none.

### Task 19: Staging check and the M4 checklist

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: all references above, on staging.

**Owner action (optional, 5 minutes):** on staging, walk from the plaza to the JVM island, talk to a master, and enter the arena. QA covers the rest, so M4 can close without it.

**Files:**
- Create `docs/manual-tests/m4-world-map-tracks.md` and link it from `m3-lessons.md`.

**Behavior:**
- **QA, locally:** Review Focus 1–5 with two accounts and a guest, including forged `Sail` frames, the capture of a fight from the arena, and the cap with a shrunk `Settings`.
- **QA, on staging:** a guest in PT and EN: plaza → dock → panel → crossing → JVM island → master → chapter → arena (locked, then open with the masters done via the test path) → boss from the mark → back to the plaza; Spring refused with "Sign in"; the "Lessons" button still opens everything; the M1, M1.6, M2 and M3 checklists still pass; the `.wasm` size (gzip -9) against 635 KB and the ceiling; the time from "Set sail" to the island's first frame on a phone.
- **Rollback rehearsal:** re-run the previous green deploy, check the plaza and a lesson, then re-run the latest.

- [ ] **Step 1: Write the checklist; run the local part.**
- [ ] **Step 2: Run the staging part.**
- [ ] **Step 3: Record results, numbers and screenshots in the PR.**
- [ ] **Step 4: Commit.** `docs: M4 manual checklist and staging results`

**Done when:** every item passes on the recorded SHA, the Designer approves the staging screenshots, and the `.wasm` is within the ceiling.

**Rust Book:** none new; the PR's study note recaps M4's chapters (enums for places and refusals, `BTreeMap` keyed by an enum, pure rules shared by server and client, messages between tasks, state machines driven by time).

---

## Order and parallel work

- **Start at once, in parallel:** Task 1 (Designer, waits on the owner's answers) and the server line's first part, Tasks 2 → 3 (no map needed). Task 4 can run in any gap; it is off the critical path.
- **Server line:** 2 → 3 → 5 (after Task 1 is approved) → 6 → 7 → 8 (if open question 13 is accepted).
- **Client line:** 9 (after 5) → 10 (after 7 and 9; it puts the boat on the real plaza) → 11 → 12 → 13 → 14 → 15 (after 3) → 16 → 17 (after 1's generic layout, if open question 12 is accepted).
- **Close:** 18, then 19.
- **Content workstream:** C1 (Rust) keeps going; from Task 17 on, a C1 PR that adds a master past the generic island's spots fails CI, which is the signal to add spots.

## Choices made where the spec is silent (for owner review)

Each is the simplest and easiest to undo.

1. **Islands and arenas are rooms of a plaza instance,** like the study room (ADR 020): they share the plaza's cap of 50 and its language. Plaza 1 and Plaza 2 have separate JVM islands. A separate cap per island would need a reservation across rooms.
2. **Masters are client-side NPCs** on spots in the map, filled in content order; the server knows no NPCs, since nothing is judged until a chapter starts. Maps hold no master or boss ids, so content can add masters without a map change, as long as there are spots.
3. **The "Lessons" button and the catalog keep starting chapters and bosses from anywhere** (owner requirement 4); the server's rules for `StartChapter` and `StartBoss` do not change. Walking is the main way, not the only one.
4. **The server checks where you sail, not where you study:** `Sail` and the arena door use `may_enter` (open island, guest rule, an available boss for the arena).
5. **A reconnect lands in the plaza,** as today; the island is one crossing away.
6. **The crossing starts at once and the server moves the player at once;** the client holds the island's `Welcome` until the crossing ends. Players on the island may see you arrive a few seconds before you see them.
7. **Quick return** = sailing from any dock straight to any island you may enter; "visited" is only a flag in the browser (no new table). The server ignores it.
8. **The island's study room and houses stay closed in M4,** because the study room's door leads back to the plaza; interiors per island come when an island needs one.
9. **Two bosses, one arena,** in content order; after both, the last one is fought again (open question 9).
10. **No boss ids in maps:** the arena's boss comes from the outline (`next_boss`), so the generic arena works for any island.
11. **The track tabs on the dock** are the core, the account's track plus every track with progress, and "Other tracks". Guests see every track's first island.
12. **M3 gaps:** island opened, boss id, progress after a claim and the boss message fields go early in M4 (Tasks 2, 3, 15) because the dock, the arena and the battle use them; the review details (Task 4) ride along but may slip to the next plan.
13. **Protocol stays at version 2;** every message and field is an addition, and old tabs never sail.
14. **No migration:** the chat's room key is text and gains the place.

## Open questions for the owner

One at a time, each with the Tech Lead's recommendation. Questions 1–11 are the Designer's (`LEIA.md`); 12 and 13 are the Tech Lead's.

1. **World map only at the dock, or also a "Map" button on the HUD?** Recommendation: only at the dock for now; the HUD stays as in M3, and a button is easy to add later.
2. **Quick return: only to visited islands? From any dock?** Recommendation: from any dock, to any island you may enter; "visited" is only a flag in the browser, no server state.
3. **Island minimap 4:3 (144×108 / 96×72) or keep 2:1 with 1 px per tile on phones?** Recommendation: 4:3, for every place; it is client-only and easy to undo.
4. **The green check over a finished master (instead of "!") goes into spec section 11?** Recommendation: yes, one line in section 11.
5. **Guests: see islands beyond the first as locked with "Sign in with GitHub", or not see them?** Recommendation: see them locked with "Sign in" (as the reference and the M3 catalog do); it shows what an account gets.
6. **Crossing of about 4 s: fine, or skippable?** Recommendation: keep about 4 s, not skippable, as one constant that is easy to shorten; it hides the loading.
7. **Spring in the Java archipelago, or its own?** Recommendation: in the Java archipelago, as the content has it (Java's island 2).
8. **JVM has 14 masters and the drawn island 4 spots: masters inside buildings, or the island grows?** Recommendation: all masters outdoors; the Designer adds 10 spots, growing the island only if they do not fit.
9. **Two bosses per island and one arena: both in the same arena, in sequence?** Recommendation: yes, one after the other on the same dais, in content order.
10. **Ferryman's tag: NPC blue (as drawn) or another style?** Recommendation: NPC blue, so only masters wear gold.
11. **`stone` as a new tile, or the arena floor as a variant of `cobble`?** Recommendation: a new `Tile::Stone` (one variant; floor variants do not exist in the map format).
12. **Islands without their own map (the other 10 core islands, Spring, the Rust islands): one generic layout now, or catalog-only until each is drawn?** Recommendation: one generic island and arena tinted by the track's biome (Task 17), so every lesson is reachable on foot; own maps come with each track's plan.
13. **Does sailing to a track's archipelago switch the player's track (the code variant shown in core lessons)?** Recommendation: yes, the last language archipelago sailed to becomes the account's track (Task 8); the core leaves it unchanged. It is one server write and easy to undo.
