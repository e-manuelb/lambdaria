# 020. Interiors as rooms and the door transfer

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

ADR 019 put doors, links and seats in the maps, as data only. M1.5 lets
players walk into the study room, sit and make gestures (spec 6.3 and 11).
The server is the judge (spec 12.3): a modified client must not enter a
room from across the map, sit on a seat it is not next to, or flood the
room with gestures. Rooms are Tokio tasks that own their state (ADR 010),
and each client only hears about its own room (spec 12.2).

## Decision

- **Each interior is its own room task,** with its own members and
  broadcast. Interiors belong to a plaza: Plaza 2's study room is "Study
  room 2" (`RoomKind::StudyRoom`, Fluent key `room-study`), opened by the
  directory when the first guest goes in and dropped with its plaza.
- **Cap:** the plaza cap (50) counts a plaza together with its interiors,
  so an interior never holds more than its plaza's cap, and a guest coming
  back out always fits. Rejected: a separate interior cap, which would need
  a reservation across two rooms before the door, and could leave a guest
  locked out of their own plaza. **Deviation from the plan:** the M1.5 plan
  (Task 5) says each interior has "its own cap"; this shared count replaces
  that wording. Approved provisionally by the Tech Lead on 2026-12-04,
  pending the owner's review.
- **Door transfer (`ClientMsg::UseDoor`, no fields).** The connection sends
  `Command::UseDoor` with a oneshot reply. The room accepts only if the
  tile it has the player on is a door with a link (`Map::door_at`) and their
  walk there is over (up to `STEP_EARLY_SLACK_MS` early, as for a key step).
  It removes the member, tells the others `Left`, and replies with an
  `Exit`: name, look, the member's outbox sender and the link. The directory
  (`Rooms::go_through`) sends `Join` to the target room at the link's tile,
  so the others there get `Joined` and the player a fresh `Welcome`. The
  outbox moves with the player, so the connection keeps one queue.
  Anything else is refused with `Corrected`; the player stays. Leaving the
  study room lands on the plaza tile in front of the outside door, because
  the room's door links there (checked in the map tests).
- **Seats (`ClientMsg::Sit { at }`).** Accepted only on a seat tile
  (`Map::seat_at`) no one else sits on, next to the player's tile
  (diagonals count) or under it, once their walk is over. The room
  broadcasts `Sat { id, seat }` with the seat's facing. `PlayerView::pos`
  stays the tile the player sat down from; `PlayerView::seat` says where
  they sit. Any accepted move, or a click on their own tile, stands them up:
  the room broadcasts `Stood { id }` before the `Walk`. A refused move leaves
  them seated. Rejected: moving the player onto the seat tile. Seats block
  walking, and a player standing up on the far side of a chair in a fence
  would have used it as a gate.
- **Gestures (`ClientMsg::Gesture { gesture }`, wave or dance)** are
  broadcast to the room, the sender included, as `ServerMsg::Gesture`. They
  have their own token bucket per connection, 2 a second
  (`Settings::gestures_per_second`), with the same drop-then-close rule as
  moves. Doors and seats go through the movement bucket.
- **Reconnect:** a new connection always joins a plaza with a fresh
  snapshot. The old connection's `Membership` leaves the room it is in when
  dropped, so nobody stays behind in the interior.
- **No protocol bump: still version 2.** Every change is an addition: new
  client messages that M1 clients never send, new server messages that an
  M1 client fails to decode and skips (`Session::on_text` ignores frames it
  cannot read), a new `RoomKind` that only reaches a client after a door it
  cannot use, and `PlayerView::seat`, left out of the JSON while standing
  and ignored as an unknown field by an M1 client. Open tabs keep working
  after the server deploys, and the hello check is unchanged. Rejected:
  bumping to 3, which would force every open tab to reload for no gain.
- **`spawn_of` never panics** (board row 69): on a map without a spawn it
  gives the first walkable tile. Interiors are always joined with the tile
  their door leads to.

## Consequences

- **Rule:** the room decides doors and seats from the position it stores,
  never from a tile the client names; `UseDoor` carries no tile on purpose.
- **Rule:** a new interior needs a `RoomKind` variant (with `pt` and `en`
  names) and a line in `RoomKind::of_map`; a door whose map has no room
  kind is refused.
- **Rule:** a client draws a player inside an interior, seated, or in a
  gesture only after the server's `Welcome`, `Sat` or `Gesture`.
- A seated player in an M1 client is drawn standing on `pos`; the client
  learns seats and gestures in M1.5 Tasks 8 and 9, and the interior map in
  Task 9. Until then the client never sends the new messages.
- Code: `crates/shared/src/protocol.rs` (messages), `crates/shared/src/map.rs`
  (`seat_at`, `door_at`, `spawn_of`), `crates/server/src/room.rs`
  (`use_door`, `sit`, `stand_up`), `crates/server/src/rooms.rs`
  (`go_through`, `Membership::use_door`), `crates/server/src/ws.rs`;
  tests in `crates/server/tests/it/ws.rs`.

## Notes

- **2026-12-09, islands and arenas are rooms of a plaza (M4 Task 7,
  ADR 040):** a plaza instance keeps its islands and arenas next to its
  interiors, in a `BTreeMap<Place, Interior>` (`crates/server/src/rooms.rs`).
  Each is its own room task, opened on the first entry, speaking its
  plaza's language, counted in the plaza's cap of 50 and dropped with the
  plaza, exactly as this ADR rules for the study room: Plaza 2's JVM island
  is not Plaza 1's. A `Sail` is a door transfer whose target the player
  picks: the same `Exit`, `Left`, `Join` and fresh `Welcome`, with the
  outbox moving along, accepted only on a sailing point's front tile with
  the walk over (`STEP_EARLY_SLACK_MS`). An `Exit` now carries a
  `Destination` (room kind, island, landing tile) instead of the door's
  `Link`: a boat lands on the island's spawn, or back on the plaza's dock.
  The arena door is an ordinary door here, plus a gate the connection
  judges. Doors and sails share the movement bucket; a reconnect still
  joins the plaza. The chat's room key names the island
  (`island:java/jvm:pt:1`), so chat on an island stays there.

## Links

- Spec sections 6.2, 6.3, 6.4, 11, 12.2 and 12.3.
- M1.5 plan, Task 5 (`docs/superpowers/plans/m1-5-isometric-world.md`).
- ADR 002 (protocol versioning), 010 (rooms as tasks), 011 (movement
  model), 012 (guest identity), 019 (map object layer).
