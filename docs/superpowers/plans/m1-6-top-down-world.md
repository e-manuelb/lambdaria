# M1.6 · Top-down World Implementation Plan

> **Status:** Approved by the owner on 2026-12-06.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev and Designer bots; the QA bot validates function, and the Designer bot reviews every PR that changes anything visible (spec section 15).

**Goal:** the same open plaza and study room, redrawn in the top-down 2D view of spec section 11 and ADR 024: 32×32 tiles at a whole-number zoom, depth by screen height, the square-headed characters in eight facings with walk, sit and wave, the layer of life and night, and the movement rules of spec 6.4. Server, protocol and map format stay as they are. Everything M1, M1.5 and M2 delivered keeps working on staging.

**Architecture:**
- **`shared`:**
  - A* keeps the octile cost and adds a small cost per change of direction, so among equally short paths the one with the fewest turns wins (spec 6.4). The server uses the same code, so other players see the same paths.
  - The map **format** does not change (ADRs 009 and 019). Only map **data** may change: each object's `h=` becomes how far its drawing rises above the footprint (ADR 024), and the layout adjustments approved in Task 2.
  - The object layer's `facing=` values keep their names and are read top-down: `se` → right (+x), `sw` → down (+y), `ne` → up (−y), `nw` → left (−x). These are the same grid directions the isometric view drew diagonally.
- **`server`:** no change beyond the shared path rule and the map data.
- **`client`:**
  - top-down projection, zoom, depth by screen height, culling and camera, as pure tested helpers;
  - floors and objects drawn from one front drawing each, with the floor cached per scene and static objects cached per object;
  - the new characters in reusable pieces (head, torso, arm, leg), cached per look × facing × frame;
  - keyboard and click input on the grid as seen from above;
  - the layer of life and night redone for the top-down palette.
- **Switch-over:** the new renderer is built behind the URL flag `?view=topdown` (Tasks 4–8) while staging stays isometric by default. Task 9 makes top-down the default and deletes the isometric drawing code. This keeps staging usable between tasks and makes each step easy to undo.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections 6.2, 6.3, 6.4, 8.2 (speech bubbles), 11, 12.4 and 13 (M1.6 row). ADRs 009, 010, 011, 019, 020 and 024.

**Visual references** in `docs/superpowers/specs/assets/`: `top-down-village.html` (open plaza, study room, characters in every pose, night) and `speech-bubbles.html` (style E). Screenshots in `docs/images/top-down/`. The isometric pages (`iso-village.html`, `plaza-objects.html`, `map-layout.html`) are history; their object list and layout data still apply.

**References still missing** are drawn first by the Designer (Tasks 1 and 2): the top-down drawing of every object kind the maps use, and the plaza and study room laid out from the current map files. The Designer drafts in `~/OpenBot/Shared/lambdaria-design/briefs/<slug>/`. Once approved, the reference is committed to `docs/superpowers/specs/assets/` (HTML) and `docs/images/top-down/` (PNG) in the first code PR that uses it, and that PR cites it.

## Global Constraints

- **Carried over from M0–M2:**
  - the `shared` purity rule;
  - English in the repository;
  - teaching comments `// Book ch. N (topic): ...`;
  - no hardcoded visible text, with Fluent keys in `pt` and `en`;
  - no secrets or personal data;
  - the Co-Authored-By trailer;
  - protocol v2 is additive only. M1.6 needs no protocol change; if one seems needed, stop and ask the Tech Lead.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci`.
  - **Visual tasks** (marked "Visual" below) also need **"Designer approved the PR head"**, on the same SHA as QA's approval. The PR carries screenshots (desktop 1000×800 and phone 360×800, day and night) next to the reference.
  - Designer tasks are done when the owner approves the reference. While the Tech Lead's night mode applies, the Tech Lead approves provisionally.
- **The server is the judge.** Nothing in M1.6 moves a rule from the server to the client.
- **Nothing that works breaks.** Every Review Focus item of M1 and M1.5, and the M2 checklist (`docs/manual-tests/m2-accounts-chat.md`, parts A and B), still pass at the end of M1.6. Chat panel, bubbles, typing dots, player card, menus, toasts and the HUD keep their behavior. Only their anchor points move to the new sprites.
- **Visual rules (spec 11, ADR 024):**
  - Everything is drawn by code. No image files for tiles, objects or sprites, and no art packs.
  - **Authorship (owner rule):** only conventions of top-down pixel RPGs (square tiles from above, roof plus front wall, eight facings). Never copy any specific game's characters, heads, eyes, palette or interface.
  - Tiles are 32×32, drawn natively at 32 px and shown at a whole-number zoom: about 17 tiles across on a computer, about 11 on a phone. Never smooth-scaled.
  - Nothing is drawn below or beside its footprint. Only roofs, canopies, lamp heads, shelves and effects rise above it.
  - Depth: lower on the screen is in front. Objects sort by the bottom edge of their footprint, characters by their feet, ties by x and then a stable id. One sort key, no topological sort.
  - Camera and characters sit on whole screen pixels, from the same rounded position. No easing.
  - Characters are about 28×44 px with the square 18×15 head of spec 11. The isometric characters are removed from the code in Task 9.
  - If anything drawn contradicts spec 11, fix it or ask. Never cover it with a caption.
- **Keyboard on a top-down screen:** the arrow keys and WASD follow the grid again. Up is (0, −1), Right is (+1, 0), Down is (0, +1), Left is (−1, 0), and two keys give a diagonal. This replaces the screen-aligned mapping of the M1.5 plan. The rules of spec 6.4 (no corner cutting, chained steps, sliding diagonals) apply.
- **ADRs:** none new. ADR 024 already holds the decision. Task 3 adds a short "Top-down reading" note to ADR 019 (what `h=` and `facing=` mean top-down) and updates the ADR index line for 018 if it does not say "superseded".
- **Size budget:**
  - Each PR states the release `.wasm` size (gzip).
  - While both renderers live in the build (Tasks 4–8), growth is expected; each PR states it.
  - **Task 9 ends at or below M2's final size, 469,189 B gzip**, after deleting the isometric code and trimming the build. Board row 269 (+77% against M1.5) is closed there, either solved or with the reasons written in the PR.
- **Board backlog folded in:** rows that are about the isometric renderer (for example 145, 254 and 278) are either solved in the new renderer or closed as obsolete in Task 9, each with the PR link.

## Review Focus

1. **Depth order.** A character walking around every building, tree, lamp, the fountain, benches and fences is drawn behind what stands lower on the screen and in front of what stands higher. Seated characters sort correctly against a bench whose backrest is behind them and a chair whose backrest faces the camera. QA walks the full perimeter of the largest building and of one 1×N object.
2. **Footprints.** No object is drawn below or beside its footprint (Designer checks screenshots with the footprint overlay of `?debug`, or an equivalent).
3. **Click and tap mapping.** A click or tap on any visible tile, including tiles partly covered by a roof or a canopy, sends the walk to the tile under the pointer by the projection. A click on a player still opens the player card (M2 Task 17).
4. **Movement (spec 6.4).**
   - Click paths go diagonally until lined up, then straight, with the fewest turns.
   - Two held keys walk diagonally. Holding a key chains steps with no standing frame between them.
   - A diagonal blocked by a wall or object slides along the free axis.
   - During a diagonal step both axes advance by the same screen pixels in each frame (no staircase).
   - The character faces the step: front, back, side, or a three-quarter facing on diagonals.
5. **Characters.** Eight facings (five drawn, three mirrored), the 4-frame walk with the rules of spec 11 (rigid arms of equal length, opposite swing, 1 px higher on passing frames), blinking, standing, seated front and back, wave, and every look. Two browsers see each other's walks, sits and waves.
6. **Doors and rooms.** Entering and leaving the study room works both ways, with the fade, as in M1.5. Board row 270's fix (never landing on a door tile) still holds.
7. **Social layer.** Names never overlap. Bubbles (style E), typing dots, the muted and blocked states, and the blocked-tile marker are drawn on top of objects and anchored to the new sprites, on desktop and phone.
8. **Visual fidelity (Designer).** Plaza (desktop and phone, day and night) and study room compared with `docs/images/top-down/plaza-desktop-day.png`, `plaza-desktop-night.png`, `plaza-phone.png`, `study-room.png` and `characters.png`, and with the references approved in Tasks 1–2. The Designer also checks the authorship rule.
9. **Performance on a phone.** Steady frame rate with 20 characters on screen; numbers in the PR. No per-frame work for the floor or static objects (cached), and only what is in view is sorted and drawn.

---

### Task 1: Top-down object sheet (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m1-6-objects/` (an HTML prototype drawn by code, plus PNGs).

**Behavior:**
- Every `ObjectKind` in `crates/shared/src/map/object.rs`, drawn top-down at 32 px per tile, in the style of `top-down-village.html`:
  - buildings (study room, café, library, arena, small house and its variants): roof of tile rows over a front wall with windows, a door and a stone base;
  - tree, lamp post, fountain, bench, fence, flower bed, signpost, notice board;
  - inside: interior door, study desk, computer desk, wooden chair, office chair, sofa, study table, bookshelf, TV stand, potted plant, floor lamp, rug, blackboard, window and poster.
- For each object: kind name, footprint (w × h tiles, as in the current map files), **rise above the footprint in px** (the new `h=`), walkable or solid, door tiles and seat tiles with their top-down facing.
- The footprint grid is shown under each object, so it is visible that nothing is drawn below or beside it.
- One table (in the HTML) with the same data, ready to become the `h=` values of Task 3.
- Day and night versions of objects that light up (windows, lamps, floor lamp).
- Authorship rule (spec 11): genre conventions only.

- [ ] **Step 1: Draw the sheet and the table.**
- [ ] **Step 2: The Tech Lead takes it to the owner; revise until approved.**

**Done when:** the owner (or, in night mode, the Tech Lead provisionally) approves the sheet.

### Task 2: Plaza and study room, top-down, from the current maps (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m1-6-maps/`.

**Behavior:**
- The plaza (`crates/shared/maps/plaza.map`, 40×40) and the study room (`study_room.map`, 9×8) drawn top-down with the objects of Task 1, at desktop and phone sizes, day and night.
- **The layout stays as it is.** Propose **data-only** changes, within the current format, where the top-down view needs them, with each change listed and explained. Two known cases:
  - **Interior walls:** in the isometric view the study room has walls on the north and west edges only, and the door, blackboard and window sit on them. Top-down needs a top wall with a visible face and thin side and bottom walls. Propose where the walls are drawn and whether the door and the wall-mounted objects move (for example the door to the bottom wall, as in the reference).
  - **Benches facing left or right:** spec 11 draws seated characters facing front and back only. Recommended: change the plaza's bench seats to face up or down (as in the reference), so no side-seated pose is needed. If you prefer side poses instead, draw them.
- The gesture "dance" (protocol and buttons from M1.5) has no top-down drawing. Draw a simple top-down dance in the same pieces as the wave, or recommend dropping its button.
- Mark the spawn tile and the door path both ways.

- [ ] **Step 1: Draw both maps and the list of data changes.**
- [ ] **Step 2: The Tech Lead takes it to the owner; revise until approved.**

**Done when:** the owner (or, in night mode, the Tech Lead provisionally) approves the maps and the data changes.

### Task 3: Fewest-turn paths and top-down map data (shared)

**Not visual** (nothing changes on screen yet): QA only.

**Files:**
- Modify `crates/shared/src/path.rs` (and its tests), `crates/shared/maps/plaza.map`, `crates/shared/maps/study_room.map`, the server tests that name tiles or seats if the data moves, `docs/adr/019-map-object-layer.md` (the note), `docs/adr/README.md` if needed.

**Behavior:**
- A* keeps the octile cost (straight 10, diagonal 14) and adds a small cost per change of direction, smaller than the gap between two path lengths, so it never makes a path longer. Among equally short paths, the one with the fewest turns wins (spec 6.4). Paths stay deterministic.
- The maps get the `h=` values of Task 1 and the data changes approved in Task 2. Map validation (ADR 019) still passes. Doors, links, seats and the spawn are checked by the existing load tests.
- The ADR 019 note says what `h=` and `facing=` mean in the top-down view (see Architecture).

- [ ] **Step 1: Failing tests.** `fewest_turns_among_equal_paths` (diagonal until lined up, then straight), `turn_cost_never_lengthens_path`, `path_is_deterministic`, plus the existing `plaza_and_interior_load` with the new data.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(shared): fewest-turn paths and top-down map data`

**Rust Book:** ch. 8 (collections in A*), ch. 11 (tests), ch. 6 (`match` on directions).

### Task 4: Top-down projection, zoom, depth and camera (client, pure)

**Not visual** (pure helpers behind the flag; staging unchanged): QA only.

**Files:**
- Create `crates/client/src/render/topdown.rs` (projection, inverse, zoom) and `crates/client/src/render/order.rs` (depth by screen height, culling); add a top-down mode to `camera.rs`; read the `?view=topdown` flag in `app.rs` (or where `?debug` is read).

**Behavior:**
- Tile (x, y) has its top-left corner at world pixel `(32·x, 32·y)`; screen = `(world − camera) · zoom`. The inverse gives the tile under any screen pixel.
- Zoom is a whole number chosen from the viewport so about 17 tiles fit across on a computer and about 11 on a phone, never below 1.
- Depth key: an object's footprint bottom edge, a character's feet, a seated character's seat bottom edge plus or minus a fixed offset by the seat's backrest (spec 11); ties by x, then a stable id. Culling to the view before sorting.
- Camera follows the player, clamped to the map's bounds. Camera and characters come from the same rounded position, in whole screen pixels.
- All of it free of `web-sys` and unit-tested. The flag only chooses the mode; nothing is drawn by it yet.

- [ ] **Step 1: Failing tests.** `tile_to_screen_round_trip` (every pixel of a tile maps back to it), `zoom_targets_17_and_11_tiles`, `zoom_never_below_one`, `lower_on_screen_sorts_in_front`, `character_behind_building_sorts_behind`, `seated_against_backrest_offset`, `ties_break_by_x_then_id`, `culling_drops_offscreen`, `camera_and_player_share_rounding`, `camera_clamps_to_bounds`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(client): top-down projection, zoom, depth order and camera`

**Rust Book:** ch. 5 (structs), ch. 10 (a `Drawable` trait, if used), ch. 11 (tests).

### Task 5: Floors, objects, scene cache and minimap, top-down (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `plaza-desktop-day.png`, `plaza-phone.png`, `study-room.png`, the sheet of Task 1 and the maps of Task 2. Screenshots taken with `?view=topdown`.

**Files:**
- Create `render/topdown/floors.rs` and `render/topdown/objects.rs` (or extend `tiles.rs` and `props.rs` with a top-down path); update `palette.rs`, `cache.rs`, `minimap.rs` and `scene.rs`.

**Behavior:**
- Floors of spec 11: grass with tufts and the odd flower, cobblestones in offset rows, dirt paths with pebbles, sand, planks, water with glints and foam along the shore. Grass creeps over the edges of paths and cobbles. Variants are deterministic by hash.
- Every object kind as drawn in Task 1: one front drawing per object, light from the top left, a soft shadow, nothing below or beside the footprint.
- Interior walls as approved in Task 2.
- The static floor is drawn once per scene into an offscreen canvas (and again when night changes). Each static object is cached once. Only characters and animated objects are redrawn each frame.
- The minimap uses the top-down layout: floors and objects in flat colours, the player's dot, other players' dots.
- Characters keep the isometric sprites in this task (they move to top-down in Task 6). That is expected behind the flag.

- [ ] **Step 1: Failing tests (pure parts).** `tile_variant_is_deterministic`, `object_draw_bounds_inside_footprint_plus_rise`, `grass_edge_mask_is_deterministic`, `minimap_scale_fits_corner`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Plaza and study room screenshots, desktop and phone, next to the references.
- [ ] **Step 4: Commit.** `feat(client): top-down floors, objects, scene cache and minimap`

**Rust Book:** ch. 7 (modules), ch. 13 (closures), ch. 15 (`Rc`/`RefCell` for the cache, if used).

### Task 6: The square-headed characters in eight facings (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `characters.png` and the characters of `top-down-village.html`; the dance of Task 2.

**Files:**
- Create `render/topdown/sprite.rs` (pieces: head, torso, arm, leg); modify `world.rs`, `render/names.rs` and `render/bubble_layout.rs` (anchors).

**Behavior:**
- The character of spec 11: square 18×15 head, dot eyes with a white highlight, blush, a small mouth, a short body and a closed dark outline; about 28×44 px with the outline, standing on one tile.
- Eight facings: front, back, side, front three-quarter and back three-quarter drawn, the other three mirrored. In three-quarter views the face (or the back of the head) shifts toward the facing, the far arm is 2 px wide and the far leg one shade darker. Arms keep the same length.
- Walk in 4 frames (step, passing, other step, passing), rigid arms of equal length swinging opposite to the legs, the body 1 px higher on passing frames, no standing frame between steps.
- Poses: standing with feet together, seated front and seated back, wave (raised arm moving, shoulder in place), and the dance approved in Task 2.
- Looks: short, long, bun and bald hair; cap, glasses, beard, dress; skin tones. A `Look` index out of range falls back to a default and never panics.
- Random blinks.
- Names, bubbles, typing dots, the muted and blocked states and the master's gold tag and "!" anchor to the new sprite. Names never overlap.
- Each look × facing × frame is drawn once into the cache.

- [ ] **Step 1: Failing tests.** `facing_from_each_of_eight_steps`, `mirrored_facings_flip_drawn_ones`, `walk_frame_cycle`, `body_higher_on_passing_frames`, `arms_same_length_every_frame`, `blink_interval_bounded`, `out_of_range_look_falls_back`, `names_do_not_overlap_on_shared_tile`, `bubble_anchor_above_new_sprite`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Close-ups of every facing, walk frame and pose next to `characters.png`; plaza screenshots with names and bubbles.
- [ ] **Step 4: Commit.** `feat(client): top-down characters with eight facings, walk, sit and wave`

**Rust Book:** ch. 5, ch. 6 (`match` on facing and pose), ch. 8, ch. 13.

### Task 7: Input and movement on screen, top-down (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: spec 6.4 and the movement of `top-down-village.html`.

**Files:**
- Modify `input.rs`, `world.rs`, `scene.rs`, `door.rs` as needed.

**Behavior:**
- Click and tap use the inverse projection of Task 4. A tap on a roof or canopy targets the floor tile under the pointer. A tap on a player opens the player card, as in M2.
- Keyboard as in Global Constraints (grid-aligned), with M1's local prediction and the server correction unchanged.
- Held keys chain steps with no standing frame between them. Opposite keys cancel out.
- A diagonal blocked by a wall or object (corner cutting included) slides along the free axis. If both axes are blocked, the character only turns to face it.
- During a diagonal step both axes advance by the same screen pixels in the same frame.
- The facing follows each step (Task 6); diagonal steps use the three-quarter facings.
- Doors and seats behave as in M1.5 and M2 (the fade, sit on click, any move stands up). Board row 270's guard stays.

- [ ] **Step 1: Failing tests (pure parts).** `arrow_keys_map_to_grid_steps`, `two_keys_give_diagonal`, `opposite_keys_cancel`, `blocked_diagonal_slides_along_free_axis`, `fully_blocked_diagonal_only_faces`, `held_key_chains_without_idle_frame`, `diagonal_advances_equal_pixels`, `tap_on_roof_targets_floor_tile`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(client): top-down input, chained steps and sliding diagonals`

**Rust Book:** ch. 6 (`match` on input), ch. 13 (closures for handlers).

### Task 8: The layer of life and night, top-down (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `top-down-village.html` day and night, `plaza-desktop-night.png`.

**Files:**
- Modify `render/life.rs`, `render/life/night.rs`, `render/life/pool.rs` (top-down path).

**Behavior:**
- Chimney smoke, trees swaying one pixel at a time, fountain jets and ripples, water glints, butterflies by day and fireflies at night, lamps and windows that light up at night with stepped glows (spec 11).
- Night as today (centred on the hour, the fade), redone for the top-down palette, without turning cream walls blue.
- No allocation per frame in the drawn list. Animated objects in view only.

- [ ] **Step 1: Failing tests (pure parts).** `night_factor_curve`, `lights_on_only_at_night`, `animated_culled_offscreen`, `sway_moves_whole_pixels`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Day and night screenshots of the plaza and the study room, next to the references.
- [ ] **Step 4: Commit.** `feat(client): top-down layer of life and night`

**Rust Book:** ch. 8, ch. 13 (iterators), ch. 15.

### Task 9: Switch to top-down and remove the isometric drawing (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: all references above.

**Files:**
- Make top-down the default and drop the `?view=topdown` flag; delete `render/iso.rs`, `render/depth.rs`, `render/solid.rs`, the isometric paths of `tiles.rs`, `props.rs`, `sprite.rs`, `life*` and the screen-aligned key mapping; update `README.md` screenshots if it shows in-game images; `docs/superpowers/plans/2026-12-03-roadmap.md` (M1.6 row).

**Behavior:**
- Staging draws the top-down world by default. No isometric drawing code remains (`git grep -n -i iso crates/client/src` shows only history comments, if any).
- The release `.wasm` ends at or below M2's final 469,189 B gzip. Use the cheap wins first: dead code from the isometric renderer, `wasm-opt -Oz` in the release build if not already on, `opt-level = "z"` / `lto` / `codegen-units = 1` for the client release profile if not set, and large embedded data checked. The PR lists the size before and after each step. Board row 269 is closed with these numbers.
- Isometric-only board rows (for example 145, 254, 278) are closed as solved or obsolete, with the PR link.

- [ ] **Step 1: Failing tests.** `default_view_is_top_down`; existing tests stay green after the deletions.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Full set of screenshots (plaza and study room, desktop and phone, day and night, PT and EN UI) without the flag.
- [ ] **Step 4: Commit.** `feat(client): top-down view by default, remove the isometric renderer`

**Rust Book:** ch. 7 (modules: what removing a module touches), ch. 14 (Cargo release profiles).

### Task 10: Staging, the two-browser check and the checklist

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: all references above, on staging.

**Files:**
- Create `docs/manual-tests/m1-6-top-down.md` and link it from `m1-presence.md`, `m1-5-isometric.md` (marked as history for the drawing) and `m2-accounts-chat.md`.

**Behavior:**
- On staging, two browsers (desktop and phone) see each other walk on the open plaza, enter and leave the study room, sit and wave, chat with bubbles.
- Run the M1 and M1.5 checklists (behavior items), the M2 checklist parts A and B, and the M1.6 Review Focus 1–9.
- Performance numbers on a phone with 20 characters; release `.wasm` size (gzip) against M2's.
- No owner action is needed. The owner gets screenshots in the Tech Lead's summary.

- [ ] **Step 1: Write the checklist; run it locally and on staging.**
- [ ] **Step 2: Record results, numbers and screenshots in the PR.**
- [ ] **Step 3: Commit.** `docs: M1.6 manual checklist and staging results`

**Rust Book:** none new; the PR's study note recaps the chapters used in M1.6.

---

## Order and parallel work

- Tasks 1 and 2 (Designer) start first. Tasks 3 and 4 do not need their approval to start: Task 3's path rule and Task 4 are independent of the drawings. Task 3 adds the map data once Tasks 1–2 are approved; it may land the path rule first and the data in a small follow-up.
- Tasks 5–8 follow in order, each behind the flag. Task 9 switches over, Task 10 closes the milestone.
- C0 (Atlas conversion, translations with Sonnet subagents) runs in the Dev's waiting time, as before.

## Choices made where the spec is silent (for owner review)

Each is the simplest and easiest to undo; the owner approved them with the plan on 2026-12-06.

1. **Feature flag `?view=topdown`** until Task 9, so staging stays isometric and usable between tasks, as the spec says ("until M1.6 goes in, staging stays isometric").
2. **Map format untouched; `facing=` names kept** and read as grid directions (`se` right, `sw` down, `ne` up, `nw` left), so no server, protocol or format change.
3. **Benches face up or down only** (recommended in Task 2), so spec 11's two seated poses suffice.
4. **Interior walls** drawn as a frame around the room map; the Designer decides in Task 2 whether the door and the wall-mounted objects move.
5. **Dance** kept if the Designer draws a simple top-down version; otherwise its button goes away (protocol message kept, additive rule).
6. **Size target:** Task 9 ends at or below M2's final size (469,189 B gzip), which also settles board row 269.
7. **Fewest-turn rule in `shared`,** so the server and the client agree on click paths.
