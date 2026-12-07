# 024. Top-down 2D view: the Atlas look, refined

- **Status:** Accepted
- **Date:** 2026-12-04
- **Supersedes:** [ADR 018](018-isometric-view.md)

## Context

M1.5 shipped the isometric view of ADR 018: 64×32 diamond tiles, multi-tile
solids with left, right and top faces, a depth order by footprint boxes and
characters in four diagonal facings. It works, but every new building,
piece of furniture, boss and island costs three faces, a height and a careful
depth check, and most review findings of M1.5 were about depth, glows and
overlapping names. Nine tracks with their own islands are still ahead.

The owner compared the isometric village with a top-down prototype of the
same open plaza and study room, drawn in the Atlas style with a refined,
square-headed character in eight facings
(`docs/superpowers/specs/assets/top-down-village.html`), and chose the
top-down one.

## Decision

- **Top-down 2D view with 32×32 tiles,** drawn natively at 32 px and shown at
  a whole-number zoom (about 17 tiles across on a computer, 11 on a phone;
  see the 2026-12-07 update below).
- **Objects keep their footprints** (ADR 019): a building is a roof of tile
  rows over a front wall, and may rise above its footprint on screen, never
  below or beside it. The object layer's height becomes how far the drawing
  rises above the footprint.
- **Depth by screen height:** objects sort by the bottom edge of their
  footprint, characters by their feet; seated characters get a fixed offset
  against their seat's backrest.
- **Characters:** the Atlas character refined: square 18×15 head, dot eyes
  with a highlight, about 28×44 px with outline, in eight facings (front,
  back, side, front three-quarter and back three-quarter drawn; the other
  three mirrored), a 4-frame walk with rigid arms of equal length, seated
  front and back, wave.
- **Movement on screen:** the facing follows the step (diagonal steps use the
  three-quarter facings); among shortest paths the one with fewest turns
  wins (since 2026-12-07 a click walk takes a greedy step each tile and
  searches a path only for a detour, see
  [ADR 038](038-greedy-click-walk.md), which replaces
  [ADR 036](036-walk-stays-on-its-line.md)); held keys chain steps; a
  blocked diagonal slides along the free axis; diagonal steps advance both
  axes by the same screen pixels.
- **Camera** placed on whole screen pixels, from the same rounded position as
  the player.
- Alternatives: keep the isometric view (lost: cost per object and per
  island, and more depth bugs to review); the original 16×16 Atlas look
  (lost: too little room for faces, poses and the layer of life); full 3D
  (lost: far more work and a heavier `.wasm`).

## Consequences

- **What changes:** the client's drawing layer of M1.5: projection and depth
  (`render/iso.rs`, `render/depth.rs`), floors and objects
  (`render/tiles.rs`, `render/solid.rs`, `render/props.rs`) and the character
  sprites (`render/sprite.rs`); camera, click mapping, the layer of life and
  the minimap change their coordinates but not their logic. Planned as M1.6.
- **What stays:** server, protocol, the map format with its object layer,
  doors and seats (ADRs 019 and 020), interiors as rooms, chat, accounts,
  content, i18n and the HUD.
- Each new object is one front drawing instead of three faces, so islands and
  bosses in M4 and the tracks get cheaper.
- Characters cost five drawings per pose instead of two; keep them in
  reusable pieces (head, torso, arm, leg) and cache the sprites.
- Rule: nothing is drawn below or beside its footprint; only roofs, canopies,
  lamp heads, shelves and effects rise above it.
- Rule: the camera and the characters sit on whole screen pixels from the same
  rounded position; no easing.
- The isometric reference pages stay in `docs/superpowers/specs/assets/` as
  history.
- **Update (2026-12-07):** the zoom thinks in how big a tile looks, not in
  how many tiles fit across. Owner feedback: the camera was too close on large
  and Retina screens, because a fixed count of 17 tiles turned every extra
  device pixel into a bigger zoom (a 1280 × 612 window at dpr 2 ran at zoom 5,
  80 CSS px a tile). Now, on a computer (700 CSS px or wider), a tile looks
  about 48 CSS px (`zoom = round(dpr · 48 / 32)`), lowered so at least 10
  tiles fit down and raised so at most 40 (the plaza's width) fit across; on a
  phone a tile is 32 CSS px (`zoom = round(dpr)`, as before). Inside a room the
  zoom is raised until the room with its walls fills the screen. The zoom stays
  a whole number (`topdown::pick_zoom`, `topdown::room_zoom`).

## Links

- Spec sections 6.4, 11, 12.4 and 13 (M1.6), owner decision of 2026-12-04.
- Prototype: `docs/superpowers/specs/assets/top-down-village.html`;
  screenshots in `docs/images/top-down/`.
- Superseded: [ADR 018](018-isometric-view.md).
