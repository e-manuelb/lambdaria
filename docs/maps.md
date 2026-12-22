# Island maps

How to add a master spot or a whole island map. Every island of the game is
an open, top-down map written as text and built into the binary. This page
says what the files contain, which checks run, and what their messages mean.

Related decisions: [ADR 009](adr/009-text-map-format.md) (the text format),
[ADR 019](adr/019-map-object-layer.md) (the object layer) and
[ADR 040](adr/040-places-sailing-gated-doors.md) (places, sailing and the
arena door). The map code is `crates/shared/src/map.rs` and
`crates/shared/src/map/object.rs`; the maps are in `crates/shared/maps/`.

## What there is

| File | Map id | What it is |
|---|---|---|
| `plaza.map` | `plaza` | The lobby plaza, with the dock |
| `study_room.map` | `study_room` | The study room behind the Rust Academy's door |
| `island_jvm.map`, `arena_jvm.map` | `island_jvm`, `arena_jvm` | The Java track's first island (`java/jvm`) and its boss arena |
| `island_generic.map`, `arena_generic.map` | `island_generic`, `arena_generic` | The generic island and arena (M4 Task 17) |

`world::map_of` (`crates/shared/src/world.rs`) says which map a place is
played on. Only `java/jvm` has its own island and arena; **every other island
is played on the generic island and its arena**, tinted by its track's biome
(the core counts as one biome; objects with `variant=biome` take the tint on
the client). Each island is still a room of its own: two islands on the
generic map never share players, because the room is keyed by the island, not
by the map.

Maps are loaded together by `maps()` in `crates/shared/src/map.rs`
(`include_str!`, so a map is part of the binary). If any map is wrong, `maps()`
panics with `the built-in maps are invalid: ...`, and so does every test that
touches the maps. The message names the map, then the place: a spot or
object error gives its tile as (x, y); a line that does not parse (`bad
object line`, `bad legend line`) is quoted as written, with no line number;
a grid row of the wrong length gives its row number.

## The map file

A map file has three sections, in this order. Lines starting with `#` and
blank lines are comments; they are allowed before `legend`, inside the
legend and inside `objects`, but not inside the grid.

```text
# a comment
legend
. grass
~ water
= planks
@ sand spawn
map
~~~~~
~...~
~.@.~
objects
tree 2,1 1x1 h=23 solid variant=pine
npc master 1,2 facing=down
```

### `legend`

One line per symbol: `<symbol> <tile> [spawn]`. A symbol is one character.
The floors the maps use are `grass`, `flowers`, `path`, `cobble`, `water`,
`planks`, `sand`, `soil` and `stone`; all but `water` can be walked on.
Mark at most one symbol `spawn`: it is where arriving players appear (the
boat drops them there). Islands have a spawn; interiors and arenas do not,
because players come in through a door.

### `map`

The grid, one row per line, one symbol per tile, from the top-left corner:
`x` counts columns and `y` counts rows, both from 0. Every row must have
the same length. The island maps are 48 x 36 tiles; the arenas are 11 x 9.

### `objects`

Everything standing on the floor: buildings, trees, benches, the boat, the
dais. One line each:

```text
<kind> <x>,<y> <w>x<h> h=<px> <solid|walk|seat> [options]
```

- `<x>,<y>` is the back corner of the footprint and `<w>x<h>` its size in
  tiles. `h=` is how far the top rises above the floor, in pixels (the
  client uses it for depth).
- `solid` blocks every tile of the footprint; `walk` does not (rugs, banners,
  the floor mark); `seat` blocks, and the object has `seats=`.
- The kinds are listed in `KIND_NAMES` in `object.rs` (`tree`, `house_small`,
  `boat`, `dais`, ...). A new look needs the kind in that list and a drawing
  in the client, which is a visual change: see the Art section of
  [CONTRIBUTING.md](../CONTRIBUTING.md#art).
- Options: `variant=<v>` (a look picked by the renderer, `biome` on the
  generic island), `facing=<se|sw|ne|nw>`, `porch=<y>` (the building row
  that can be walked on), `wall=<w|n>`, `seats=<x>,<y>:<f>;...`, and the
  ones below.

**Doors.** `door=<x>,<y> front=<x>,<y> to=<map>:<x>,<y>`: the door tile is
on the footprint, the front tile is right outside it, and `to=` says where
the door leads (a map id and the tile players appear on there). A door
without `to=` is closed. The island's arena door and the arena's way back
must lead to each other:

```text
building_arena 20,3 8x6 h=4 solid variant=biome porch=8 door=23,8 front=23,9 to=arena_generic:5,7
door_interior 5,8 1x1 h=0 walk door=5,8 front=5,7 to=island_generic:23,9
```

**Sailing points.** `front=<x>,<y> to=dock` on an object (the boat) makes
it a sailing point, not a door: standing on its front tile (or tapping the
boat) opens the dock panel, where the player picks any island they may
enter. The front tile must be right beside the footprint and walkable. Every
map that has a spawn, other than the plaza, needs one, or nobody could leave.

```text
boat 25,33 4x2 h=38 solid variant=ferry front=24,33 to=dock
```

**Arena flags.** An arena has exactly one `dais` with the flag `boss` (the
island's next boss stands on it) and one `floor_mark` with the flag `fight`
(stepping on it starts that boss), and a player must be able to stand on the
mark:

```text
dais 4,1 3x2 h=0 solid boss
floor_mark 5,3 1x1 h=0 walk fight
```

**NPC spots.** `npc <master|ferryman> <x>,<y> facing=<down|up|left|right>`.
An NPC does not block (players may walk through it), it has no content id,
and the tile one step towards `facing` is its front tile, where a click on it
walks to. A spot must be on a tile a player can stand on, outside every
object's footprint, with a walkable front tile, and alone on its tile.
`npc ferryman` stands beside the boat.

## Master spots: the k-th spot is the k-th master

Maps hold **no master or boss ids**. The island's masters come from the
content, in order (the island's `island.toml` and its `NN-` master folders),
and the k-th `npc master` line of the island's map is where the k-th master
stands. An island with n masters uses the first n spots. Likewise the
arena's boss comes from the outline, so one arena works for any island.

This is why the generic island numbers its 29 spots from the dock up to the
arena: a small island still has masters near the boat. The JVM island has 15.

Spot order is part of the game: reordering the `npc master` lines moves the
masters. Add new spots at the end of the list unless you mean to move them.

### When the content has more masters than spots

A content change that adds masters to an island may need more spots than its
map has. The check below fails, and the pull request is blocked until you do
one of two things:

- add spots to the map the island uses (for the generic island that map
  serves every island, so check the others still look right), or
- give the island its own map (recipe below).

## The checks

| What | Where | Command |
|---|---|---|
| The format and every rule of a map (footprints, doors, sailing points, NPC spots, arena flags) | `Map::parse` in `crates/shared/src/map.rs` | any `cargo test -p lambdaria-shared`; `maps()` loads them all |
| The links between maps (a door leads to a map that exists and to a tile you can stand on, every interior has a way in, every island has a boat) | `MapSet::load` | the same tests |
| The JVM and generic maps load, every walkable tile reaches the spawn or the arena door, the doors lead to each other, the spot counts | `crates/shared/src/map/tests.rs` | `cargo test -p lambdaria-shared map::` |
| Every island of the real `content/` has a map, and enough master spots for its masters | `every_island_has_a_map` and `spots_cover_every_island_masters` in `crates/server/tests/it/world.rs` | `cargo test -p lambdaria-server --test it world::spots_cover_every_island_masters` (and `every_island_has_a_map`); they read `content/` and need no database |
| The click walk on every pair of tiles of every island and arena (slow, release build) | `map::tests::bounded_steps_on_every_island_pair`, the "Walk property (every island pair)" step of `.github/workflows/ci.yml` | `cargo test --release -p lambdaria-shared --lib -- --ignored --exact map::tests::bounded_steps_on_every_island_pair` |

CI runs all of them (`cargo test --workspace` and the walk-property step).
The tests in `crates/server/tests/it/world.rs` that play over the WebSocket need
`DATABASE_URL` (see "Database tests" in [CONTRIBUTING.md](../CONTRIBUTING.md#database-tests)),
but the two checks above do not.

### Messages

A map error reads `map "<id>": <what>`. The ones you are most likely to meet:

| Message | Cause |
|---|---|
| `bad object line: "<line>"` | The line does not follow the object format: a missing `h=` or `solid`/`walk`/`seat`, an unknown option, a `door=` without `front=`. |
| `unknown object kind "<name>"` | The kind is not in `KIND_NAMES`. |
| `npc spot (x, y) is on the <kind>` | The spot is inside an object's footprint. |
| `nobody can stand on npc spot (x, y)` | The spot is on water or on a blocking object. |
| `nobody can stand in front of npc spot (x, y)` | The tile the NPC faces is blocked (or off the map). |
| `two npc spots on (x, y)` | Two spots share a tile. |
| `<kind> at (x, y) does not fit on the map` | The footprint reaches past the grid. |
| `<a> and <b> both stand on (x, y)` | Two blocking objects overlap. |
| `the front (x, y) of door (x, y) is not beside it, outside the footprint` | A door's `front=` is not the tile right outside it. |
| `the sailing front (x, y) is not beside the <kind>` | The boat's `front=` is not next to it. |
| `an arena needs one fight mark and one boss dais, found N and M` | The arena flags are missing or repeated. |
| `row N has A tiles, expected B` | A grid row has the wrong length. |
| `symbol 'c' at (x, y) is not in the legend` | A grid character has no legend line. |
| `map "<id>" has a spawn but no sailing point` | An island without a boat. |
| `map "<id>" has no spawn and no door leads into it` | An interior nobody can reach. |
| `map "<from>": door (x, y) leads to "<to>", which does not exist` | A `to=` names an unknown map id. |
| `islands with more masters than spots (give them their own map):` then `<island>: <n> masters, <m> spots on <map id>` | The content has more masters than spots. |

## When it goes wrong: examples

Each of these was run on the generic island with the change shown, then
undone.

**A spot on a tree.** The last spot line became `npc master 5,4 facing=down`
(there is a `tree` at 5,4):

```text
the built-in maps are invalid: map "island_generic": npc spot (5, 4) is on the tree
```

**A spot on water.** `npc master 1,1 facing=down`:

```text
the built-in maps are invalid: map "island_generic": nobody can stand on npc spot (1, 1)
```

**A bad option.** `npc master 26,10 looking=down`:

```text
the built-in maps are invalid: map "island_generic": bad object line: "npc master 26,10 looking=down"
```

**Fewer spots than masters.** Six `npc master` lines removed (23 left; the
core's Algorithms island has 25 masters):

```text
islands with more masters than spots (give them their own map):
core/algorithms: 25 masters, 23 spots on island_generic
```

That message is `spots_cover_every_island_masters` in
`crates/server/tests/it/world.rs`. In `crates/shared`, the fixed-count test
`generic_maps_load_and_reach_spawn` (`crates/shared/src/map/tests.rs`)
fails too, on its pinned count (`left: 23`, `right: 29`).

## Recipe: add a master spot

You add one when an island has more masters than spots, or when an island's
own map needs another master.

1. Open the map the island is played on (`map_of` in `world.rs`; the generic
   island unless it is `java/jvm`).
2. Pick a free tile in the grid, on a floor players can walk on, outside
   every object's footprint, with a walkable tile one step towards `facing`.
   Find the tile in the `map` section: row `y`, column `x`, counted from 0.
3. Add the line **at the end** of the `npc master` lines:
   `npc master <x>,<y> facing=down`.
4. If you changed `island_generic.map`, update the count pinned in
   `generic_maps_load_and_reach_spawn` (`crates/shared/src/map/tests.rs`):
   only the `29` in `assert_eq!(spots.len(), 29)` changes. The other spot
   asserts (`spots[0]` and `spots[28]`) still hold, because a spot added at
   the end does not move the earlier ones.
5. Run:

   ```sh
   cargo test -p lambdaria-shared map::
   cargo test -p lambdaria-server --test it world::spots_cover_every_island_masters
   ```

6. Check the island in the game (the client draws the master on the spot)
   and the walk property (the last row of the table above) before the pull
   request.

Run on the generic island with `npc master 30,22 facing=down` added after
the last spot: `map::` passes except `generic_maps_load_and_reach_spawn`,
which fails on the pinned count (`left: 30`, `right: 29`) until step 4, and
`spots_cover_every_island_masters` passes (`test result: ok. 1 passed`).

## Recipe: add a new island map

Do this when an island needs its own drawing (the generic island is not
enough, or it has more masters than the generic island's 29 spots). The
Designer draws a reference first for anything visual; see the Art section of
[CONTRIBUTING.md](../CONTRIBUTING.md#art).

1. Copy `island_generic.map` and `arena_generic.map` to
   `island_<name>.map` and `arena_<name>.map` and edit them. Keep a spawn,
   a boat with `to=dock` (and its `npc ferryman`), a building with the arena
   door, and the master spots. In the arena, the `door_interior` leads back
   to the island and the island's arena door leads in (`to=` on both).
2. Register them in `crates/shared/src/map.rs`: a `pub const ISLAND_<NAME>`
   and `ARENA_<NAME>`, and two lines in the `MapSet::load` list of `maps()`.
3. Point the island at them in `map_of` (`crates/shared/src/world.rs`): add
   an arm for the island's track and id above the `_` arm, in both the
   `Place::Island` and the `Place::Arena` match, as `java/jvm` has.
4. Add the map to the list in `bounded_steps_on_every_island_pair` and write
   a test like `island_jvm_every_walkable_reaches_spawn` (loads, every
   walkable tile reaches the spawn, the doors lead to each other).
5. Run the checks in the table above. The two content tests find the new map
   through `map_of`, so they count its spots against the island's masters.

## The world map outlines: `tools/worldmap`

The world map in the dock panel is drawn from outlines baked into Rust:
`crates/client/src/render/worldmap_outlines.rs` (do not edit it by hand).
`tools/worldmap/bake.mjs` writes it from the Designer's reference
`m4-world-islands`: it loads the reference in headless Chrome, takes the
finished 480 x 320 layout (the islands, the shallows, the links and the boat
routes) and writes it as polygons on the map grid. It has nothing to do with
the island maps above.

```sh
node tools/worldmap/bake.mjs <path to the full m4-world-islands folder>
git diff --exit-code crates/client/src/render/worldmap_outlines.rs
```

- The argument is required. The folder must be the full reference (it has
  `world.html`, `m4-geo.js` and `m4-art.js`). The copy in
  `docs/superpowers/specs/assets/m4-world-islands/` holds only `m4-art.js`
  and the images, so it cannot run the bake; ask the maintainers for the
  full folder. `m4-art.js` there is kept in step with it.
- It needs Node 22 or newer and Google Chrome (the macOS path is the
  default; set `CHROME=<path>` elsewhere).
- Run it again only when the reference changes (for example a new core
  island adds a rim piece, so `CORE_PIECES` changes), then commit the result
  with the reference. With an unchanged reference the output is identical, and
  `git diff --exit-code` as above prints nothing.
- CI does not run the bake or this diff; the check is yours, before the pull
  request.
