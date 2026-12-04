# 009. Text map format

- **Status:** Accepted; partly superseded by [019](019-map-object-layer.md)
  (objects, optional spawn, map sets)
- **Date:** 2026-12-03

## Context

The game needs maps that the server (to judge moves) and the client (to draw)
read the same way. The Atlas RPG's islands are text maps (`RPG.regiao`: a grid
of one character per tile plus a legend), and M1 starts with the lobby plaza.
Maps should be easy to review in a pull request and to edit by hand.

## Decision

- **One text file per map**, holding both the legend and the grid, in
  `crates/shared/maps/<name>.map`. The first map is `plaza.map`.
- The file has two sections, each started by a line with only its name:
  - `legend`: one line per symbol, `<symbol> <tile>` or
    `<symbol> <tile> spawn`. `<tile>` is a `Tile` name in snake_case
    (`grass`, `cobble`, `arena_gate`, …). Exactly one map tile must use a
    `spawn` symbol; that tile is the given type and is where new players
    appear.
  - `map`: the grid, one line per row, one character per tile. Every row has
    the same length.
- Lines starting with `#` and blank lines are comments before and inside the
  legend. Trailing spaces after `legend` and `map`, and whitespace-only lines
  after the last row, are ignored. In the grid every character is a tile, so `#` is not used as a tile
  symbol.
- `lambdaria_shared::map::Map::parse` reads the format and returns a typed
  `MapError` for every problem (unknown symbol or tile, ragged row, no or
  several spawns, missing section). The plaza is built into the binary with
  `include_str!` and parsed once (`map::plaza()`).
- A legend per file, not one global legend, follows the Atlas: each region can
  pick its own symbols.
- Rejected:
  - Two files (`plaza.txt` and `plaza.legend`): two files that must change
    together.
  - A binary or JSON format: hard to read and review.
  - Tiled (`.tmx`): a tool and a format the project does not need.

## Consequences

- **Rule:** a map change is a text diff in `crates/shared/maps/`, reviewed
  like code. The tests in `crates/shared/src/map.rs` must keep passing; for
  the plaza they check that spawn is walkable, that every walkable tile is
  reachable from spawn, and that the spec 6.2 elements are present.
- **Rule:** the map says only what is where. Colours and detail belong to the
  client's renderer, which picks them per tile type and region.
- Adding a tile type means a new `Tile` variant, its `walkable` answer and its
  legend name; the compiler points at every `match` to update. The
  `walkable_table` test pins the answer for every variant.
- The doors and the arena gate are not walkable in M1: they are decoration
  until rooms and duels exist.
- The plaza (40×30) has the dock, the Duel Arena entrance and two study-room
  doors (decoration only in M1), the notice board, benches, grass, paths,
  cobblestones, and water along the bottom edge.
- Code: `crates/shared/src/map.rs`, `crates/shared/maps/plaza.map`.

## Links

- Spec, sections 6.2, 6.3 and 12.1.
- M1 plan, Task 1 (`docs/superpowers/plans/m1-world-presence.md`).
