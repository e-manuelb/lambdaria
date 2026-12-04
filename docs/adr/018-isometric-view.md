# 018. Isometric view with open maps and interiors

- **Status:** Superseded by [ADR 024](024-top-down-view.md) (2026-12-04)
- **Date:** 2026-12-04

## Context

M1 shipped the plaza in the top-down 32×32 style with "A · Compact"
characters (section 11). The owner wants a game that feels like a place where
people meet: a large map to walk around, buildings to walk into, and
characters that read well when they sit and talk. Prototypes of an isometric
village, an interior, the Java island and four bosses were built and approved
(`docs/superpowers/specs/assets/iso-village.html`, `iso-java-island.html`).

## Decision

- **Isometric rendering, 2:1 diamonds of 64×32 px, at 1:1.** The world stays a
  tile grid: server, protocol, A* and the text maps do not change their
  model, only the client's projection.
- **Open maps plus interiors.** Each island and the plaza is one map larger
  than the screen; a door tile loads an interior, a small room map. Each
  interior is its own room on the server (ADR 010).
- **Multi-tile solids with footprints** for buildings and furniture, ordered
  for drawing by a topological sort of footprints (a box A is behind B when
  `A.x1 ≤ B.x0` or `A.y1 ≤ B.y0`), with a numeric key as the tie-breaker.
- **Characters of about 40×66 px at the scenery's pixel scale,** four diagonal
  facings (two drawn, two mirrored), the 4-frame walk and poses of section 11.
- Alternatives: keep top-down 32×32 (lost: it reads as a board, not a place);
  full 3D (lost: far more work and a heavier `.wasm` for a look the owner did
  not ask for); copying a specific isometric game's look (rejected: authorship
  and trademark risk; only genre conventions are used).

## Consequences

- M1's visual layer is redrawn in M1.5; movement, presence and the server
  stay as they are.
- The text map format (ADR 009) needs an object layer: solids with footprint,
  height and door tiles, and links from door tiles to interiors. This is
  planned in M1.5's plan and may supersede part of ADR 009.
- Rule: every object occupies exactly the tiles of its footprint and blocks
  them unless marked walkable; nothing is drawn outside its footprint except
  roofs, canopies and effects above it.
- Rule: the camera is locked to whole pixels, and the depth order uses
  footprints; neither may be replaced by a single sort key.
- Each object's art takes more work than a 32×32 tile. Keep the drawing code
  in reusable pieces (prism, face decal, roof, tree, character) in the client
  crate, and watch the `.wasm` size in CI.
- The depth sort is quadratic in visible items; keep culling to the view.

## Links

- Spec sections 6.3, 6.4, 11, 12.4 and 13 (M1.5), owner decision of
  2026-12-04.
- Prototypes: `docs/superpowers/specs/assets/iso-village.html`,
  `docs/superpowers/specs/assets/iso-java-island.html`.
