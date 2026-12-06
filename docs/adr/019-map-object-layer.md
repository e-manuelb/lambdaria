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
  WebSocket tests in `crates/server/tests/plaza.rs` run on the real plaza.
- Doors are data only here: entering an interior, seats and the second room
  come with ADR 020.
- Code: `crates/shared/src/map.rs`, `crates/shared/src/map/object.rs`,
  `crates/shared/maps/plaza.map`, `crates/shared/maps/study_room.map`.

## Top-down reading

ADR 024 replaces the isometric view with a top-down one. The format does
not change; two fields are read differently (M1.6 Task 3):

- `h=` is how far the drawing rises above the footprint, in pixels, at
  32 px per tile: the part of the picture drawn above the footprint's top
  edge. `h=0` means nothing is drawn above the footprint.
- `facing=` keeps its four names and reads top-down: `se` → right (+x),
  `sw` → down (+y), `ne` → up (−y), `nw` → left (−x). Seats face `sw`
  (front) or `ne` (back) only, since spec 11 draws seated characters from
  the front and the back.
- A `door_interior` with no `wall=` on a room's last row is a door on the
  bottom wall (the study room's, since M1.6). `wall=n` pieces hang on the
  top wall face; `wall=w` stays valid but no map uses it.

## Links

- Spec sections 6.2, 6.3, 6.4, 11 and 12.1; ADR 009, 010, 011, 018 and 024.
- M1.5 plan, Tasks 1, 2 and 4 (`docs/superpowers/plans/m1-5-isometric-world.md`).
- Approved references: `docs/superpowers/specs/assets/plaza-objects.html`
  (object sheet, Task 1) and `docs/superpowers/specs/assets/map-layout.html`
  with `map-layout.js` (layout, Task 2); screenshots in
  `docs/images/isometric/plaza-objects-*.png` and
  `docs/images/isometric/map-layout-*.png`.
