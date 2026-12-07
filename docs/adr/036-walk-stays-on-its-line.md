# 036. A walk keeps its line and sidesteps at the obstacle

- **Status:** Superseded by [ADR 038](038-greedy-click-walk.md)
  (2026-12-07). Approved by the Tech Lead from the owner's feedback,
  2026-12-07.
- **Date:** 2026-12-07
- **Changes:** spec 6.4, "Paths"; the "fewest turns" tie-break of
  [ADR 024](024-top-down-view.md) now comes after the rule below.

## Context

The owner, 2026-12-07: "The speed fix worked, but the walk still looks
unnatural. When there's an obstacle on the way, e.g. a chair at the end of
a straight line, the character adjusts its route at the start and comes
back to the line at the end. A person walks straight toward the obstacle,
sidesteps it when they reach it, and goes back to the line they were on."

`path::find_path` is an A* whose cost is compared field by field
(`derive(Ord)` on `Cost`): first the octile length, then the number of
turns, then the straight steps taken before the target is lined up
("diagonal first, then straight"). With a chair at the end of a row, many
walks are equally short. The one with the fewest turns leaves the row
diagonally at the very first step, walks the next row and comes back
diagonally at the end: two turns. Sidestepping at the chair takes four.
So the turns rule, and "diagonal first" after it, pushed every detour to
the start of the walk.

## Decision

A new rule goes between the length and the turns: among the shortest walks,
keep the one that strays least from the **plain walk**.

- **The plain walk** is the walk `find_path` takes from `from` to `to` on
  an empty floor: diagonally until lined up with the target (the
  `corner`), then straight. It is a polyline of at most two legs
  (`PlainWalk` in `crates/shared/src/path.rs`).
- **The measure** (`Cost::off_line`) is the sum, over every tile the walk
  steps on, of that tile's distance to the plain walk: the Chebyshev
  distance (larger of the x and y gaps) from the tile's centre to the
  nearer leg, counted in half tiles so it is a whole number. The distance
  to the straight leg is the distance to an axis-aligned segment; the
  distance to the diagonal leg is found in closed form (`twice_to_diagonal`).
  Both are O(1) per tile.
- **The order** is now: octile length, `off_line`, turns, early straight
  steps, then the existing deterministic ordering of the open set.

Why it works:

- On open floor the plain walk strays by 0 and no other shortest walk does,
  so it wins unchanged: one bend at most, "diagonal until lined up, then
  straight".
- With an obstacle, every tile spent off the line costs, so the walk keeps
  the line up to the obstacle, goes round it as tightly as the
  no-corner-cutting rule allows, and is back on the line at the first tile
  it can be. Because a diagonal never cuts the corner of an obstacle, the
  sidestep round a one-tile obstacle covers the three tiles beside it:
  the tile before, the obstacle's own column, and the tile after.
- The measure depends only on the tile, so a walk's cost is a plain sum per
  step and A* stays exact with an estimate of 0 for it. The length still
  comes first, so no walk gets longer (tested against Dijkstra's search on
  test maps and the plaza).
- It is integer arithmetic on `u16`/`i32`, so the native server and the
  WebAssembly client compute the same walk.

Which side: when an obstacle can be passed on either side at the same cost,
the tie is broken by the open set's fixed ordering. Where the two detours
meet again, the state whose heading comes first in `Dir` keeps its walk;
upward steps come before downward ones and leftward before rightward. In
practice a walk along a row passes in front of the obstacle (the lower side
on the screen, so the walker is never hidden behind it), and a walk along a
column passes on its right. It is the same on every run and every machine.

## Why not the plain straight line

Measuring the distance to the straight segment from `from` to `to` makes an
open-floor walk to an off-axis target zigzag: interleaving diagonal and
straight steps (a Bresenham line) hugs that segment better than one bend
does, so it would win. The owner asked for "diagonal until lined up, then
straight" on 2026-12-04; measuring against the plain walk keeps it.

## Alternatives considered

- **The straight line plus "diagonal first" only when the straight walk is
  free:** two cases instead of one rule, and the "free" check would need its
  own walk along the line; the plain walk covers both cases with one measure.
- **A weight per turn instead of a separate field:** any weight trades
  length against shape somewhere; separate fields compared in order never
  make a walk longer.
- **Smoothing the path after A*:** a second pass that both sides would
  have to run the same way, and it cannot move the detour without
  re-searching.

## Consequences

- Walks round obstacles change shape (same length, more turns, near the
  obstacle). Open-floor walks do not change.
- **Mixed versions during a deploy:** the server plans every click walk
  (`ClientMsg::MoveTo` carries only the target) and sends it in `Walk`. A
  client still on the old rule predicts the old shape; when the server's
  `Walk` differs from the prediction, the client drops its guess and walks
  the server's path from where it is drawn (`Prediction::on_walk`, test
  `old_prediction_gives_way_to_the_server_walk` in
  `crates/client/src/world.rs`). No protocol change.
- **Cost:** one O(1) distance per step tried. On the plaza
  (`plaza_worst_path_benchmark`, release build, one laptop run each) the
  most expensive walk went from about 156 µs to about 184–200 µs per
  search, well under the 1 ms budget.
