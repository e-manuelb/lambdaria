# 038. Click-to-walk takes a greedy step each tile

- **Status:** Accepted. Decided by the owner 2026-12-07.
- **Date:** 2026-12-07
- **Supersedes:** [ADR 036](036-walk-stays-on-its-line.md)
- **Changes:** spec 6.4, "Paths"

## Context

After ADR 036 the owner still felt early detours: a click planned the
whole shortest path at once, and a shortest path can leave the line
toward the click well before it reaches the obstacle, since going round
early or late costs the same. The owner wants
click-to-walk to feel like the click-to-walk of classic social games
(the genre's convention, nothing copied from one game): the character
heads for the click and only steps aside when something is right in
front of it.

## Decision

No whole path is decided at the click. The walk is worked out one tile at
a time by `walk::next_step` in `crates/shared/src/walk.rs`:

1. **Greedy step.** From the current tile, step onto the free neighbour
   (eight directions, never cutting a wall's corner) with the smallest
   octile distance to the target (straight 10, diagonal 14), if it is
   strictly closer than the current tile. Ties go to the neighbour
   closest to the straight line from the walk's origin to the target
   (a whole-number cross product), then to a fixed order: down, left,
   right, up, then the diagonals down-left, down-right, up-left,
   up-right. That order passes an obstacle on its lower side, in front
   of it on screen.
2. **Detour.** When no step is strictly closer, an obstacle is in the
   way: search a cheapest walk to the target from this tile, with the A*
   of `path::find_path` (octile length, then fewest turns, then
   "diagonal first"), and follow it. The sidestep therefore happens next
   to the obstacle.
3. **Back to greedy** only on a tile whose distance to the target is
   strictly less than where the detour started *and* from which a greedy
   step is free (the "best distance so far" rule of Bug-style planners).

What follows from it:

- On open floor the walk is "diagonal until lined up, then straight", one
  bend at most, and as short as the shortest walk. The first step always
  goes toward the click when any step can.
- **It always ends.** Every greedy step gets strictly closer; a detour
  ends on the target or on a tile strictly closer than where it started.
  So the distances where detours start keep shrinking and no pocket (a
  U-shaped wall, a basin) can trap the walk in a loop. Tests: `u_trap_terminates`,
  `fountain_terminates`, and `bounded_steps_on_every_plaza_pair`, which
  walks every pair of plaza tiles (about a million) in CI's release step.
- **Unreachable targets** are refused as before ("can't go there"):
  `walk::walk_path` gives `None` where `find_path` did.

## Consequences

- **Longer walks in pockets.** Walking up to an obstacle before going
  round it can cost more than the shortest walk. On the plaza the worst
  pair costs 33 tiles more (from the top edge down to the beach behind
  the fence). Where that makes a walk longer than `MAX_PATH` (64 steps)
  while the shortest walk fits (10 pairs of about a million),
  `walk_path` falls back to the shortest walk, so no click that worked
  before is refused.
- **The server stays the judge.** The server plans the walk at the click
  with `walk_path` from the tile it has the player on, and sends it in
  `Walk` as before; the client predicts it with the same function from
  the same tile. Both are deterministic (whole numbers only), so they
  agree tile by tile (test `server_and_client_agree_step_by_step`).
  Re-routes are unchanged: a new click mid-walk plans afresh from the
  tile reached.
- **No protocol change.** `MoveTo` still carries only the target and
  `Walk` the whole path. During a deploy, a client on the old rule
  predicts the old path; when the server's `Walk` differs, the client
  drops its guess and walks the server's path from where it is drawn
  (test `old_prediction_gives_way_to_the_server_walk`).
- **Unchanged:** step timing (ADR 032), the walk to a seat (it plans the
  walk to the stand tile with the same function), keyboard steps, and
  no corner cutting.
- **`find_path` stays** for detours and for the rare fallback. Its
  `off_line` tie-break from ADR 036 is gone: the greedy step now keeps
  the walk on its line. Detour searches use the exact length to the
  target from every tile (one Dijkstra sweep per walk, worked out at the
  first detour) as the A* estimate, so each search looks only along
  cheapest walks.
- **Cost** (`walk_benchmark`, release build, one laptop): the slowest
  click walk on the plaza takes about 85 µs and the slowest single step
  about 70 µs, well under the 1 ms budget.
