# 011. Movement model

- **Status:** Accepted; the look of the characters is superseded in part by
  [018](018-isometric-view.md) and [060](060-changing-the-look.md)
- **Date:** 2026-12-03

## Context

From M1, players walk around the plaza and see each other move. The spec says
the server decides positions and paths (section 9), and that a click sends
only the destination while the keyboard sends short segments the server
validates (section 6.4). A client must not be able to place its character on
a wall or jump across the map. The movement must still feel immediate on a
click, a tap or a key press.

## Decision

- **The server owns every position.** The client never sends where it is,
  only where it wants to go. Protocol 2 has two movement messages:
  - **Click or tap: `MoveTo { to }`.** The client sends only the
    destination. The server plans the path with `path::find_path` from the
    position it has stored, at most `MAX_PATH` (64) steps, and broadcasts
    `Walk { id, path }` to the room. Server and client run the same
    deterministic A*, so the client can start walking its own path at once.
  - **Keyboard: `Step { to, seq }`, one tile.** The server checks it with
    `path::is_valid_step` and broadcasts a one-tile `Walk`. `seq` counts the
    client's steps, so the client can move first and match the answer to
    the step it predicted.
- **`Corrected { pos, seq }` goes only to the mover**, when a move is
  refused: a blocked or off-map destination, no path within `MAX_PATH`, or
  a step that skips a tile or crosses a wall. `pos` is where the server
  says the player is, and `seq` is the last `Step` it handled (0 before the
  first). The client drops its predicted steps and gets back to `pos` (see
  "A refused move mid-walk" below for how). The others never see the
  refused move.
- **Presence:** `Welcome` (the full room snapshot) on joining, then
  `Joined` and `Left` as others come and go.
- **Room names** travel as a kind and a number (`RoomName`). The kind is
  an enum (`RoomKind`) written as its Fluent key, for example `room-plaza`
  and 2; the client builds "Plaza 2" or "Praça 2". An unknown key fails to
  decode.
- **Looks** (`Look`) are palette indexes and switches, set once by the
  server: hair style, hair colour, skin tone and shirt colour, plus cap,
  glasses and beard, which combine as in the "A · Compact" reference
  (spec 11). Superseded in part by ADR 018 (M1.5): the same fields now
  dress the isometric characters of about 40×66 px; "A · Compact" is
  gone from the code. Choosing the full shape now avoids a protocol bump when the
  renderer arrives.
- **Old tabs after the bump to protocol 2.** The M0 client only sends a
  frame after it decodes a Hello of its own version, so it would ignore the
  v2 Hello and wait forever. Two fixes:
  - From now on, the client asks for a reload as soon as any server frame
    has a newer version, so the next bump needs no help from the server.
  - Until then, right after the Hello the server also sends a hand-written
    protocol-1 `Error { protocol_mismatch }`. The M0 client decodes it and
    asks for a reload; current clients ignore frames for older versions.
    **Remove this notice in M2**, together with its test
    (`m0_tab_is_told_to_reload` in `crates/server/tests/it/ws.rs`).
- Rejected:
  - The client sends its position: it would let a modified client teleport.
  - The server streams positions every tick: more traffic, and a walk the
    client already knows how to draw from the path.
  - Corrections broadcast to the whole room: others only ever see accepted
    moves, so they have nothing to correct.

## Consequences

- **Rule (Task 4):** the server validates every move from the position it
  stores for that player (since the M1 polish, the tile reached by time;
  see below), never from anything the client sends.
  `is_valid_step` does not check `from`, so the caller must pass that
  stored position.
- **Rule (Task 4):** `MoveTo` to the tile the player already stands on is a
  no-op: no empty `Walk` and no `Corrected`.
- **Rule (M1 polish): a re-route starts from the tile reached by time.**
  For each member the room keeps the last walk it accepted: the tile it
  starts from, its path and the start time (`tokio::time::Instant`).
  Nothing ticks it; when a move arrives, the room works out the tile:
  - **Current tile:** the walker takes `floor(elapsed × 4)` whole steps
    along the path (`TILES_PER_SEC` = 4, shared with the client's
    animation), and stands on the tile it has just entered: the start tile
    before the first step, the last tile once done
    (`path::steps_walked` and `path::tile_after`).
  - **`MoveTo` mid-walk** is planned from the current tile, the last whole
    tile reached. The walker is drawn up to just under one tile past it (the
    part of the step in progress, less than 250 ms of walking), so the new
    walk may step back by up to that much: clients walk it smoothly from
    where they draw the walker, through that tile's neighbour, with no
    jump. This is intended: the server only counts tiles the walker has
    fully reached, so a re-route never credits ground not yet walked, and
    the step back is the price, at most one tile, once per re-route.
    A `MoveTo` to the current tile or to the destination of the walk in
    progress is a no-op.
  - **`Step`** is checked from the current tile, except on the last step
    of a walk (or after it), where it is checked from the destination. Key
    steps are sent one walking step apart, so this lets a held key's steps
    chain however the network delays them.
  - **Walking speed is enforced (fixes 2026-12-03).** A `Step` checked from
    the destination is accepted only once the walker reaches it at
    4 tiles a second, less `STEP_EARLY_SLACK_MS` (100 ms, in
    `shared/protocol.rs`) for animation-frame timing and network jitter;
    sooner, it is refused with `Corrected`. An early step starts when the
    walk before it ends, not when it arrives, so the slack lets a walker be
    ahead of the clock by at most 100 ms once, never walk faster. For the
    same reason a new walk, from a click or from a key step mid-walk,
    never starts before the start of the walk in progress
    (`Member::earliest_start`): a walk that has not started yet is still
    on its first tile, and anything that cuts it starts from there, when
    it would have started. The client sends a held key's steps 250 ms
    apart on a steady beat, but a step sent more than `STEP_CATCH_UP_MS`
    (20 ms) late restarts the beat instead of catching up, so the next step
    never reaches the server before the slack allows, even with 80 ms of
    jitter. Without this, a forged client sending
    one-tile steps faster than 4 a second had every one accepted, up to
    the 10 a second rate limit.
  - **A refused move mid-walk** leaves the walk going on: `Corrected.pos`
    is the destination of that walk, where the server will have the
    player, not where the player is now. The client, on a `Corrected`:
    - keeps its walk untouched if it already ends at `pos` (the server's
      walk, drawn exactly as the others draw it);
    - otherwise walks straight back to `pos` from where it draws you, if
      that is within `SNAP_TILES` (1.5 tiles, in `world.rs`): a refused
      key step, at most one tile off plus timing;
    - otherwise, out of sync, snaps to `pos` at once.
  - `PlayerView.pos` (what `Welcome` and `Joined` show) stays the
    destination, as before.
  - **The client predicts with the same rule:** it plans a click from
    `World::your_tile`, the same tile by the same count, and walks the new
    path from where it draws you. If the server's `Walk` differs because
    of timing, the client walks the server's path from where it draws you.
- **Rule (M1 Task 10): eight directions** (spec 6.4, owner, 2026-12-03).
  - **A step** is one tile up, down, left or right, or one tile
    diagonally, onto a walkable tile (`path::is_valid_step`).
  - **No corner cutting:** a diagonal step is valid only when both
    orthogonal tiles beside it are walkable, so nobody slips through the
    tip of a wall. The server refuses a corner-cutting `Step` with
    `Corrected`, like a step into a wall.
  - **Paths:** `find_path` is an 8-direction A* with the octile cost
    (straight 10, diagonal 14) and the octile distance as its heuristic,
    so click paths go straight where they can instead of zigzagging.
    Diagonal neighbours obey the corner rule. Ties break the same way on
    every machine (lowest estimate, then the tile closest to the target,
    then the lowest position), so server and client still plan the same
    path.
  - **`max_len` counts steps, not cost:** the search finds the cheapest
    walk and refuses it when it has more than `max_len` steps
    (`MAX_PATH`).
  - **Timing:** a diagonal step takes the same time as a straight one, 250
    ms (`TILES_PER_SEC`); rate limits do not change. The client times a
    walk by steps, the larger of a segment's two distances, not by its
    length, so it draws diagonal steps at the server's pace.
  - **Keyboard:** the held keys add up per axis: two keys at right angles
    give a diagonal, opposite keys cancel out, and releasing one key of a
    diagonal keeps walking in the other direction. A diagonal refused by
    the corner rule does not slide along the wall: the character only
    turns to face it (`input::plan_step`).
  - **Facings:** the 8 directions of `Facing`; other players face each
    path segment's direction.
  - **No protocol bump:** `Step { to, seq }` and `Walk` already carry
    tile positions. Deploy order stays server first, then client.
- **Update (2026-12-04, M2 Task 2):** the M0 reload notice is gone. The
  server no longer sends the protocol-1 `Error { protocol_mismatch }` after
  the Hello, and the test `m0_tab_is_told_to_reload` was removed with it;
  `no_v1_notice_after_hello` checks that the Welcome follows the Hello.
  The protocol stays 2; the Hello check and close code `4001` are unchanged.
- **Rule:** a `Walk` path never has more than `MAX_PATH` tiles, and a name
  never more than `MAX_NAME_CHARS` (24) characters. The client cuts a
  longer path after `MAX_PATH` tiles and a longer name after
  `MAX_NAME_CHARS` characters (at a character boundary), so a bad server
  cannot break it.
- **Rule:** the server sends no display text for rooms, only keys and
  numbers.
- **Rule:** the client checks every `Look` index against its palettes and
  falls back to a default; an index out of range must never panic.
- **Rule:** the client ignores frames for an older protocol version and
  asks for a reload on a newer one.
- Code: `crates/shared/src/protocol.rs` (messages and limits),
  `crates/shared/src/path.rs` (`find_path`, `is_valid_step`,
  `steps_walked`, `tile_after`), `crates/server/src/room.rs` (`Walk`),
  `crates/server/src/ws.rs` (`M0_RELOAD_NOTICE`, removed in M2) and
  `crates/client/src/net.rs` (`Session::on_text`); for the eight
  directions, `crates/client/src/input.rs` (`Keys::heading`, `plan_step`)
  and `crates/client/src/world.rs` (`facing_between`).

## Links

- Spec, sections 6.4, 9, 12.2 and 12.3.
- M1 plan, Tasks 3, 4 and 10 (`docs/superpowers/plans/m1-world-presence.md`).
- ADR 002 (JSON envelope protocol), ADR 009 (text map format).
