# 019. Map object layer: footprints, heights, doors and interior links

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

ADR 018 moves the world to an isometric view with open maps and interiors.
Buildings, trees and furniture are no longer one tile each: they stand on
several tiles, rise to different heights, and a door leads into a room. The
text map of ADR 009 only has one tile type per character, with walls, roofs
and benches as tile types. The server judges moves on the map, so the new
objects must block tiles in the same pathfinding grid both sides use.

## Decision

- **Supersedes these parts of ADR 009:** the grid holds floors only;
  buildings, trees, benches and furniture move to an object layer; a map
  may have no spawn; maps are loaded and checked as a set. Everything else in
  ADR 009 stands (one text file per map, a legend per file, comments).
- **An optional third section, `objects`,** after the grid, one object per
  line (comments with `#`):
  `<kind> <x>,<y> <w>x<h> h=<px> <solid|walk|seat> [variant=<v>]
  [facing=<se|sw|ne|nw>] [porch=<y>] [wall=<w|n>]
  [door=<x>,<y> front=<x>,<y> [to=<map>:<x>,<y>]] [seats=<x>,<y>:<facing>;...]`.
  - `kind` is an `ObjectKind` from the approved object sheet; `<x>,<y>` is
    the footprint's back corner and `<w>x<h>` its size in tiles; `h` is the
    top's height above the floor in pixels.
  - `solid` and `seat` block the footprint; `walk` does not (a rug, a wall
    piece). A building's `porch` row stays walkable, and its door is on it.
  - A door is a footprint tile; `front` is the walkable tile right beside
    it, outside the footprint. `to` links it to another map's tile; no `to`
    means a closed door.
  - `wall` marks a piece hanging on a room's west or north wall.
- **Checked at load**, each a typed `MapError` or `LoadError`: footprints
  inside the map, no two blocking footprints overlapping, seats on their
  footprint, every door on its footprint with its front beside it and
  outside, door and front walkable, spawn not blocked, every link to an
  existing map and a walkable tile there, and every map without a spawn
  entered by some door.
- **Spawn:** at most one per file. Top-level maps (the plaza) have one;
  interiors have none, since players arrive through a door's link.
- **Pathfinding grid:** built once at load from the floors plus every
  blocking footprint (`Map::is_walkable`). A* and the server's step checks
  read only that, so they did not change.
- **Built-in set:** `map::maps()` loads `plaza` (40 × 40 open plaza) and
  `study_room` (9 × 8) with `include_str!`; `map::plaza()` is the plaza.
- The syntax follows the Designer's proposal of Task 2, with `door=… ->
  map:x,y front=…` written as plain `key=value` pairs (`to=map:x,y`).
- Rejected: objects as more tile types in the grid (cannot express
  multi-tile footprints, heights or links); a separate objects file per map
  (two files that must change together, as ADR 009 already rejected); JSON
  or Tiled (hard to review, an extra tool).

## Consequences

- **Rule:** a new object kind is an `ObjectKind` variant and a row in its
  name table; the compiler points at every `match` to update. The kind must
  first be on an approved object sheet.
- **Rule:** the map says what is where and what blocks; colours, shapes and
  labels (building names are Fluent keys, not part of the object) belong to
  the client.
- Until the client drew objects, `render/stand_in.rs` showed each footprint
  with the nearest M1 tile. Since M1.5 Task 7 the client draws every object
  itself (`render/solid.rs`, `render/props.rs`) and the stand-ins are gone;
  the M1 tile types other than floors are still in `Tile`, unused by the
  maps and by the client.
- The room's rule tests in `crates/server/src/room.rs` run on the M1 plaza
  kept as a fixture (`crates/server/tests/fixtures/m1-plaza.map`); the
  WebSocket tests in `crates/server/tests/it/plaza.rs` run on the real plaza.
- Doors are data only here: entering an interior, seats and the second room
  come with ADR 020.
- Code: `crates/shared/src/map.rs`, `crates/shared/src/map/object.rs`,
  `crates/shared/maps/plaza.map`, `crates/shared/maps/study_room.map`.

## Notes

- **2026-12-09, the island grammar (M4 Task 5):** the format grows for the
  islands and their arenas, drawn to the approved `m4-world-islands`
  reference. Everything above still holds.
  - The floor `stone` (walkable), for the arena.
  - Eleven object kinds: `coffee_bush`, `sack_pile`, `barrel`,
    `port_sign`, `drying_floor`, `boat`, `roaster_shed`, `brazier`, `dais`,
    `floor_mark` and `wall_banner`.
  - **Sailing points:** `front=<x>,<y> to=dock` on an object with no
    `door=` (the island's boat). It is not a door link: standing on the
    front tile lets a player sail (the dock panel picks where), so
    `Map::sailing_point_at(front)` finds it and `Map::door_at` does not.
    The front must be walkable and right beside the footprint.
  - **Arena flags:** the bare words `boss` (only on a `dais`) and `fight`
    (only on a `floor_mark`). They hold no boss id: the island's bosses
    come from the content, in order. A map with either flag needs exactly
    one of each, and a walkable fight mark (`Map::fight_mark()`).
  - **NPC spots:** `npc <master|ferryman> <x>,<y>
    facing=<down|up|left|right>` lines in `objects`. They hold no content
    id: the k-th master spot (`Map::master_spots()`, file order) hosts the
    island's k-th master in content order. NPCs do not block; a spot is
    walkable, outside every footprint, alone on its tile, and its front tile
    (one step towards `facing`, where a click walks to) is walkable.
  - **Set rules:** besides "every map without a spawn is entered by a
    door", every map with a spawn other than the plaza has a sailing point
    (`LoadError::NoSailingPoint`). A door without `to=` stays a closed
    door: the island's study room door has no link in M4.
  - The built-in set gains `island_jvm` (48 × 36) and `arena_jvm`
    (11 × 9), linked both ways by the arena door; neither is reachable
    until the dock (M4 Task 10). The click walk's bounded-steps test (ADR
    038) runs on both in CI's release step
    (`map::tests::bounded_steps_on_every_island_pair`).

## Links

- Spec sections 6.2, 6.3, 6.4, 11 and 12.1; ADR 009, 010, 011 and 018.
- M1.5 plan, Tasks 1, 2 and 4 (`docs/superpowers/plans/m1-5-isometric-world.md`).
- Approved references: `docs/superpowers/specs/assets/plaza-objects.html`
  (object sheet, Task 1) and `docs/superpowers/specs/assets/map-layout.html`
  with `map-layout.js` (layout, Task 2); screenshots in
  `docs/images/isometric/plaza-objects-*.png` and
  `docs/images/isometric/map-layout-*.png`.
