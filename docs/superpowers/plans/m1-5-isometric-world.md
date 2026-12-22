# M1.5 · Isometric World Implementation Plan

> **Status:** Approved by the owner on 2026-12-04.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev and Designer bots; the QA bot validates function, and the Designer bot reviews every PR that changes anything visible (spec section 15).

**Goal:** the plaza redrawn in the isometric style of spec section 11, as an open map larger than the screen, with one building you can walk into (a study room). Guests have the new characters: four diagonal facings, the 4-frame walk, sitting and gestures. Everything M1 delivered (movement, presence, the plaza cap, two browsers seeing each other) keeps working on staging.

**Architecture:**
- **`shared`:**
  - the map format gains an object layer: multi-tile solids with a footprint, a height and a walkable flag, door tiles, and links from doors to interiors;
  - the plaza map becomes an open map larger than the screen, plus one interior map (the study room);
  - protocol messages for entering and leaving an interior, sitting and gestures.
  
  It stays pure.
- **`server`:**
  - each interior is its own room task (ADR 010), with its own cap and broadcast;
  - the server is the judge of doors and seats: a player enters an interior only from the door tile, and sits only on a seat tile.
- **`client`:**
  - isometric projection, footprint depth order and culling, as pure tested helpers;
  - the floor drawn once per scene into an offscreen canvas, static objects cached per object, only characters and animated objects redrawn each frame;
  - the new characters, the layer of life in isometric form, the camera locked to whole pixels, and a minimap.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections 6.2, 6.3 (open map plus interiors), 6.4 (eight directions on the grid, diagonal facings on screen), 8.1 (guests), 11, 12.1–12.4 and 13 (M1.5 row). ADRs 009, 010, 011 and 018.

**Visual references** in `docs/superpowers/specs/assets/`: `iso-village.html` (open map, interior, characters) and `iso-java-island.html` (only for the shared pieces: tiles, solids, characters; islands, masters and bosses come in M4). Screenshots in `docs/images/isometric/`. The top-down references `cena-32x32.html` and `proporcoes-personagens.html` are history only.

**References still missing** are drawn first by the Designer (Tasks 1–3), approved by the owner, and only then implemented. The Designer drafts in `~/OpenBot/Shared/lambdaria-design/briefs/<slug>/`; once approved, the reference is committed to `docs/superpowers/specs/assets/` (HTML) and `docs/images/isometric/` (PNG) in the first code PR that uses it, and that PR cites it.

## Global Constraints

- **Carried over from M0 and M1:**
  - the `shared` purity rule;
  - English in the repository;
  - teaching comments `// Book ch. N (topic): ...`;
  - no hardcoded visible text, with Fluent keys in `pt` and `en`;
  - no secrets or personal data;
  - the Co-Authored-By trailer;
  - guests only: no login or database yet.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci`.
  - Tasks that change the deploy also need the staging deploy green.
  - **Visual tasks** (marked "Visual" below: anything that changes what is seen, such as canvas, sprites, tiles, animation, screen layout, colours or on-screen text) also need **"Designer approved the PR head"**, on the same SHA as QA's approval. The PR carries screenshots (desktop and phone) for the Designer.
  - Designer tasks are done when the owner approves the reference.
- **The server is the judge.** M1's rules stand. Door transfers, seats and gestures are checked on the server; the client never shows a player inside an interior or seated before the server accepts it.
- **M1 must keep working.** Every M1 Review Focus item still passes at the end of M1.5 (invalid moves, join/leave/reconnect, plaza cap, two browsers). The manual checklist `docs/manual-tests/m1-presence.md` is updated, not dropped.
- **Visual rules (spec 11, ADR 018):**
  - Everything is drawn by code. No image files for tiles, objects or sprites, and no art packs.
  - **Authorship (owner rule):** only conventions of the isometric genre (diamond tiles, characters facing the tile diagonals, rooms you walk into). Never copy any specific game's characters, heads, eyes, palette or interface.
  - Tiles are 2:1 diamonds of 64×32 px at 1:1, with no upscaling.
  - Every object stands exactly on the tiles of its footprint; nothing is drawn outside it except roofs, canopies and effects above it.
  - Depth order uses footprints (topological sort, numeric key only as tie-breaker), never a single sort key.
  - The camera is locked to whole pixels.
  - Characters are about 40×66 px with Lambdaria's own face (round head, dot eyes with a white and a highlight, blush, small smile, dark outline). The M1 "A · Compact" sprite is removed from the code at the end of M1.5.
  - If anything drawn contradicts spec 11, fix it or ask. Never cover it with a caption.
- **ADRs in the same PR as the decision.** M1.5 adds (013–017 are taken by C0, 018 by the isometric view):
  - 019, the map object layer (footprints, heights, doors, interior links), superseding the parts of ADR 009 it changes;
  - 020, interiors as rooms and the door transfer.
- **Size budget:**
  - The PR body states the release `.wasm` size (gzip).
  - If it grows more than 30% over M1's final size (the size stated in the last M1 PR), the PR explains why.
- **Keyboard on an isometric screen (approved by the owner with the plan):** the arrow keys and WASD move along the screen. Up is grid (−1, −1), Right is grid (+1, −1), Down is grid (+1, +1), Left is grid (−1, +1); two keys together give the straight grid steps. The grid rules of 6.4 (no corner cutting, diagonal steps) do not change.
- **M1 backlog folded in:** board rows 9 (overlapping names), 19 (night light and props) and 27 (a `Vec` per frame in `World::drawn`) are about the top-down renderer that M1.5 replaces. Each is either solved in the new renderer or closed as obsolete in the PR that replaces the code.

## Review Focus

1. **Depth order.** A character walking around, in front of and behind every building and large object on the plaza is never drawn behind something in front of it, nor in front of something behind it. QA walks the full perimeter of the largest building and of one 1×N object.
2. **Click and tap mapping.** A click or tap on any visible tile, including tiles partly covered by a building, sends the walk to the tile the projection math gives (spec 12.4). Clicking a covered tile never targets the building's tile behind it.
3. **Doors.**
   - Walking onto the study room's door loads the interior; leaving through the interior's door puts the player on the tile in front of the outside door.
   - Other players see the player leave the plaza and appear in the interior, within 2 s.
   - A forged "enter" message from a tile that is not the door is rejected and the player is corrected; the server never panics.
   - A reconnect while inside lands the player in the plaza with a fresh snapshot and no ghost in the interior.
4. **Characters.** Four facings (two mirrored), the 4-frame walk with the rules of spec 11 (arms the same length in every frame, opposite swing, 1 px bob), blinking, standing, sitting front and back, wave and dance, every look combination. Two browsers see each other's sits and gestures.
5. **Visual fidelity (Designer).** The Designer compares screenshots of the plaza (desktop and phone) and the interior with `docs/images/isometric/village-desktop.png`, `village-phone.png` and `academy-interior.png`: tiles, solids, the layer of life, night, character proportions, names; and with the references approved in Tasks 1–3. And checks the authorship rule.
6. **Performance on a phone.** Steady frame rate with 20 characters on screen on the open map; numbers in the PR. No per-frame work for the floor or static objects (cached), and only objects in view are sorted and drawn.

---

### Task 1: Plaza object sheet with footprints and heights (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m1-5-plaza-objects/` (an HTML prototype drawn by code, plus PNGs).

**Behavior:**
- Every object the open plaza and the study room use, drawn on its footprint diamonds at 64×32 px, 1:1: each building of `iso-village.html` (the study room among them, with its door), trees, lamps, the fountain, benches, fences, signs; inside, desks, chairs and shelves.
- For each object: kind name, footprint (w × h tiles), height in pixels, walkable or solid, door tiles (if any) and seat tiles with their facing.
- The footprint grid is shown under each object, so it is visible that nothing is drawn outside it except roofs, canopies and effects above it (spec 11).
- One table (in the HTML) with the same data, ready to become the object list of Task 4.
- Authorship rule (spec 11): genre conventions only.

- [ ] **Step 1: Draw the sheet and the table.**
- [ ] **Step 2: The Tech Lead takes it to the owner; revise until approved.**

**Done when:** the owner approves the sheet.

### Task 2: Open plaza and study room in the map format, with the object layer and doors (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m1-5-map-layout/`.

**Behavior:**
- The open plaza laid out tile by tile, larger than a desktop screen, with the lobby plaza in the centre and the objects of Task 1 placed on it; the study room interior the same way.
- Drawn twice: as the isometric scene (desktop and phone screenshots), and as the proposed text map (ADR 009 grid plus an object layer: kind, origin tile, footprint, height, walkable, doors, door → interior link and outside tile in front, seats with facing). The text form is a proposal for Task 4; the Dev may adjust the syntax, not the layout.
- Marks the player spawn tile and the door path both ways (outside door → interior entry tile; interior door → tile in front of the outside door).

- [ ] **Step 1: Draw the layout and the text map.**
- [ ] **Step 2: The Tech Lead takes it to the owner; revise until approved.**

**Done when:** the owner approves the layout.

### Task 3: On-screen pieces: minimap, gesture buttons, door fade, names (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m1-5-hud/`.

**Behavior:**
- The minimap in the corner (size, colours, player and other-player dots), the wave and dance buttons, the short fade on a door transfer, and players' names when two players share or neighbour a tile (board row 9), at desktop and phone sizes (360×800 and 375×667).
- Lambdaria's own look, consistent with spec 11; labels are placeholders for Fluent keys.

- [ ] **Step 1: Draw the pieces.**
- [ ] **Step 2: The Tech Lead takes it to the owner; revise until approved.**

**Done when:** the owner approves the pieces.

### Task 4: Map object layer and the open plaza (shared)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: the layout and text map approved in Task 2, the objects of Task 1.

**Files:**
- Modify `crates/shared/src/map.rs`; the plaza map files; add the study room interior map.
- Create `docs/adr/019-map-object-layer.md`; update `docs/adr/README.md`.

**Behavior:**
- The text map format (ADR 009) gains an object layer: each object has a kind, an origin tile, a footprint (w × h tiles), a height in pixels, a walkable flag, and optional door tiles; a door links to an interior map id and to the outside tile in front of it.
- Validation at load (tested): footprints inside the map, no two solid footprints overlapping, every door on its object's footprint edge with a walkable tile in front, every link pointing to an existing interior.
- The pathfinding grid is built from floor tiles plus object footprints (blocking unless walkable), so A* and the server's checks need no other change.
- The plaza becomes an open map larger than a desktop screen, laid out as approved in Task 2 (the lobby plaza in the centre, buildings around it, one of them the study room with a door), with the objects, footprints, heights, doors and seats of Task 1. The approved references are committed in this PR (see Visual references).
- One interior map: the study room, as approved in Task 2, with chairs marked as seat tiles facing a direction.

- [ ] **Step 1: Failing tests.** `footprint_blocks_its_tiles`, `walkable_object_does_not_block`, `overlapping_solids_rejected`, `door_must_face_walkable_tile`, `door_link_must_exist`, `plaza_and_interior_load`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(shared): map object layer, open plaza and study room`

**Rust Book:** ch. 5 (structs), ch. 6 (enums for object kinds), ch. 8 (collections), ch. 9 (load errors as `Result`).

### Task 5: Interiors as rooms, doors, seats and gestures (shared protocol, server)

**Not visual** (shared protocol and server): QA only.

**Files:**
- Modify `crates/shared/src/protocol.rs`, the server's room code and `crates/server/tests/it/ws.rs`.
- Create `docs/adr/020-interiors-as-rooms.md`; update `docs/adr/README.md`.

**Behavior:**
- Each interior is its own room task (ADR 010) with its own cap and broadcast; the plaza and the interior only see their own members (area of interest).
- **Door transfer:** the client asks to use a door; the server accepts only if the player stands on that door tile (after its validated walk), removes the player from the current room (others get `Left`), adds them to the target room (others get `Joined`, the player gets a fresh snapshot) at the linked tile.
- **Seats:** the client asks to sit on a seat tile; the server accepts only on a free seat tile adjacent to or under the player and broadcasts the pose with the seat's facing. Any move stands the player up.
- **Gestures:** wave and dance, broadcast to the room, rate-limited like moves.
- Protocol versioning follows ADR 002 and ADR 011: the PR states whether the new messages bump the version, and the hello check keeps rejecting mismatched clients with a clear message.
- A reconnect always lands in the plaza with a fresh snapshot.

- [ ] **Step 1: Failing tests (server `ws.rs`).** `door_from_door_tile_moves_room`, `door_from_other_tile_rejected`, `others_see_left_and_joined_on_door`, `leaving_interior_lands_in_front_of_door`, `sit_only_on_free_seat`, `move_stands_up`, `gesture_rate_limited`, `reconnect_lands_in_plaza`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): interiors as rooms, doors, seats and gestures`

**Rust Book:** ch. 6 (message enums), ch. 16 (channels between room tasks), ch. 17 (async).

### Task 6: Isometric projection, depth order and culling (client, pure)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: spec 12.4 and ADR 018; the plaza must still be visible and walkable.

**Files:**
- Create `crates/client/src/render/iso.rs` and `crates/client/src/render/depth.rs`; rewrite `camera.rs`.

**Behavior:**
- Projection and inverse exactly as spec 12.4: tile (x, y) has its top corner at `(ox + (x − y)·32, oy + (x + y)·16)`; a click maps back with `a = (mx − ox)/32`, `b = (my − oy)/16`, tile = `(⌊(a + b)/2⌋, ⌊(b − a)/2⌋)`.
- Depth: drawables (objects and characters) carry a footprint box; A is behind B when `A.x1 ≤ B.x0` or `A.y1 ≤ B.y0`; topological sort with a numeric tie-breaker (ADR 018). A walking character uses the box of the tiles it is between.
- Culling to the view before sorting.
- Camera follows the player, clamped to the map's projected bounds, rounded to whole pixels every frame.
- All of it free of `web-sys` and unit-tested.

- [ ] **Step 1: Failing tests.** `tile_to_screen_matches_spec`, `screen_to_tile_round_trip` (every pixel of a diamond maps to its tile), `character_beside_building_sorts_in_front`, `character_behind_building_sorts_behind`, `long_object_against_character_both_sides`, `sort_is_stable_with_tie_breaker`, `culling_drops_offscreen`, `camera_is_whole_pixels`, `camera_clamps_to_bounds`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(client): isometric projection, footprint depth order and camera`

**Rust Book:** ch. 5, ch. 8, ch. 10 (a `Drawable` trait), ch. 11 (tests).

### Task 7: Floors, solids and the scene cache (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `village-desktop.png`, `village-phone.png`, the sheet of Task 1.

**Files:**
- Rewrite `render/tiles.rs`, `render/cache.rs`, `render/palette.rs`; create `render/solid.rs` (prism, roof slope, flat roof with parapet, face decals: windows, doors, signs) and `render/props.rs` (trees, lamps, fountain, benches, fences); `scene.rs`.

**Behavior:**
- Floors per region from spec 11: grass with tufts, cobblestones, planks, sand, water with foam, field soil with furrows; deterministic variants by hash.
- Solids: left face, right face and top each with its own shade, a dark outline and a light front edge; roofs with tile rows.
- The static floor is drawn once per scene into an offscreen canvas (and again when night changes); each static object is cached once; only characters and animated objects are redrawn each frame.
- Port the look of `iso-village.html` for the plaza's buildings and props, in reusable pieces (ADR 018), each region's palette in one place.
- Minimap in the corner: floors and solids in flat colours, the player's dot, other players' dots.

- [ ] **Step 1: Failing tests (pure parts).** `tile_variant_is_deterministic`, `solid_faces_have_distinct_shades`, `object_draw_bounds_inside_footprint_plus_height`, `minimap_scale_fits_corner`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Plaza screenshots at desktop and phone sizes next to `village-desktop.png` and `village-phone.png`, attached to the PR.
- [ ] **Step 4: Commit.** `feat(client): isometric floors, solids, scene cache and minimap`

**Rust Book:** ch. 7 (modules), ch. 10 (traits), ch. 13 (closures), ch. 15 (`Rc`/`RefCell` for the cache, if used).

### Task 8: The new characters (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `walk-frames.png` and the characters of `iso-village.html`.

**Files:**
- Rewrite `render/sprite.rs`; modify `world.rs`.

**Behavior:**
- Port the characters of `iso-village.html` (spec 11): about 40×66 px; four facings along the tile diagonals, front-right and back-right drawn, the left ones mirrored; eyes with a white and a pupil looking toward the facing; random blinks.
- Walk in 4 frames: step, passing, other step, passing; arms the same length in every frame, swinging opposite to the legs, the forearm 1 px past the sleeve; the body 1 px lower on steps.
- Poses: standing with feet together, seated front and back, wave, dance.
- Looks: short, long, bun and bald hair; cap, glasses, beard; skin tones; a `Look` index out of range falls back to a default and never panics.
- Facing from the grid step (spec 6.4): a step along a grid diagonal keeps the previous facing's front/back and left/right where the step does not decide it.
- Names above players, readable on a phone, and not hidden when two players share or neighbour a tile (board row 9).
- Each look × facing × frame drawn once into the cache.
- Remove the "A · Compact" sprite code.

- [ ] **Step 1: Failing tests.** `facing_from_each_of_eight_steps`, `diagonal_step_keeps_undecided_axis`, `mirrored_facings_flip_drawn_ones`, `walk_frame_cycle`, `bob_lower_on_steps`, `blink_interval_bounded`, `out_of_range_look_falls_back`, `names_do_not_overlap_on_shared_tile`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Close-ups of every facing, walk frame and pose next to `walk-frames.png`; confirm that no "A · Compact" character remains.
- [ ] **Step 4: Commit.** `feat(client): isometric characters with four facings, walk, sit and gestures`

**Rust Book:** ch. 5, 6, 8, 13.

### Task 9: Input, doors, seats and gestures (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: the pieces approved in Task 3.

**Files:**
- Modify `input.rs`, `net.rs`, `world.rs`, `app.rs`; Fluent keys in `locales/pt` and `locales/en`.

**Behavior:**
- Click and tap use the inverse projection of Task 6; a tap on a building's face targets the floor tile under the pointer per the projection, not the building.
- Keyboard as in Global Constraints (screen-aligned arrows and WASD), with M1's local prediction and the server correction unchanged.
- Walking onto a door sends the door request; the client shows a short fade while the server moves it, then draws the new room from the snapshot.
- Clicking a free chair walks next to it and sits; any move stands up.
- Wave and dance from two small buttons (and keys), with Fluent labels.

- [ ] **Step 1: Failing tests (pure parts).** `arrow_keys_map_to_screen_aligned_grid_steps`, `two_keys_give_straight_grid_step`, `tap_on_building_face_targets_floor_tile`, `click_on_chair_plans_walk_then_sit`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(client): isometric input, doors, seats and gestures`

**Rust Book:** ch. 6 (`match` on input), ch. 13 (closures for handlers).

### Task 10: The layer of life and night, isometric (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `iso-village.html` day and night, `academy-interior.png`.

**Files:**
- Rewrite `render/life.rs`, `render/life/night.rs`, `render/life/pool.rs`.

**Behavior:**
- Chimney smoke, swaying trees, fountain jets, water sparkles, lamps and windows that light up at night, glows around light sources, as in `iso-village.html`.
- Night as in M1 (centred on the hour, the fade), redone for the new palette, without turning cream walls blue (board row 19).
- No allocation per frame in the drawn list (board row 27).
- Animated objects in view only.

- [ ] **Step 1: Failing tests (pure parts).** `night_factor_curve`, `lights_on_only_at_night`, `animated_culled_offscreen`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Day and night screenshots of the plaza and the interior, next to the references.
- [ ] **Step 4: Commit.** `feat(client): isometric layer of life and night`

**Rust Book:** ch. 8, ch. 13 (iterators), ch. 15.

### Task 11: Staging, the two-browser check and the checklist

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: all references above, on staging.

**Files:**
- Update `docs/manual-tests/m1-presence.md` (or add `m1-5-isometric.md` and link both); README screenshots if the README shows in-game images.

**Behavior:**
- Deploy to staging; two browsers (desktop and phone) see each other walk on the open plaza, enter and leave the study room, sit and wave.
- Run the whole M1 checklist again, plus the M1.5 items (Review Focus 1–6).
- Performance numbers on a phone with 20 characters; release `.wasm` size (gzip) against M1's.
- Close board rows 9, 19 and 27 as solved or obsolete, with the PR link.

- [ ] **Step 1: Deploy and run both checklists.**
- [ ] **Step 2: Record results, numbers and screenshots in the PR.**
- [ ] **Step 3: Commit.** `docs: M1.5 manual checklist and staging results`

**Rust Book:** none new; the PR's study note recaps the chapters used in M1.5.
