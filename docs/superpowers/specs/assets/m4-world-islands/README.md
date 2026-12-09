# M4 reference: the JVM island and arena art (subset)

Part of the Designer's M4 reference `m4-world-islands` (M4 plan, Task 1),
approved by the owner on 2026-12-09. Copied here with the first code PR
that uses it (M4 Task 9, the island art). The full reference (every M4
screen: dock, destination panel, world map, crossing, arrival, masters,
arena battle, minimap) stays in the design folder; later M4 tasks copy
what they use.

Approved only for what the spec cites (section 11 and 6.3): where a
picture here and the spec disagree, the spec wins.

| file | what it is |
|---|---|
| `m4-art.js` | the reference's drawing code: floors (soil, stone, shore foam), the 11 new object kinds, the building variants, the biome tints. The client ports the parts it uses to Rust (`crates/client/src/render/topdown/`); it is not loaded by the game. It also holds the world map's drawing (M4 Task 11), which reads outlines from a file not copied here. |
| `sheet-m4-world-islands.png` | the art sheet: boat frames, brazier frames, floors, objects, the 4 drying floors, the building variants, the biome tints, the master markers and the per-track palette. Cut above the world-map section: world-map pictures are drawn from OpenStreetMap data (ODbL) and need its credit, which belongs with Task 11. |
| `island-overview.png` | the whole JVM island (48x36 tiles) at 1x, with the masters' spots |
| `desktop-1000x800-island.png`, `desktop-1000x800-island-night.png` | the island on a computer, by day and by night |
| `desktop-1000x800-arena.png`, `desktop-1000x800-arena-night.png` | the boss arena, by day and by night |
| `phone-390x844-island.png`, `phone-390x844-arena.png` | the island and the arena on a phone |

Key rules of the art (from the reference's notes):
- pixel art drawn by code on 32x32 tiles, shown at a whole zoom (spec 11);
- the boat bobs 1 px in 4 frames, a brazier's flames move 1 px in 3
  frames, the roaster's smoke climbs in 3 frames;
- a drying floor has no variant in the map: the client picks one of its 4
  drawings from its tile position;
- each map line's `h=` is the drawing's measured rise above its footprint
  (boat 38, roaster shed 38 with its smoke, port sign 19, JVM arena 4);
- genre conventions only: no logo, no mascot, nothing copied from a game.
