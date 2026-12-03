# 011. Movement model

- **Status:** Accepted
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
  first). The client snaps to `pos` and drops its predicted steps. The
  others never see the refused move.
- **Presence:** `Welcome` (the full room snapshot) on joining, then
  `Joined` and `Left` as others come and go.
- **Room names** travel as a kind and a number (`RoomName`). The kind is
  an enum (`RoomKind`) written as its Fluent key, for example `room-plaza`
  and 2; the client builds "Plaza 2" or "Praça 2". An unknown key fails to
  decode.
- **Looks** (`Look`) are palette indexes and switches, set once by the
  server: hair style, hair colour, skin tone and shirt colour, plus cap,
  glasses and beard, which combine as in the "A · Compact" reference
  (spec 11). Choosing the full shape now avoids a protocol bump when the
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
    (`m0_tab_is_told_to_reload` in `crates/server/tests/ws.rs`).
- Rejected:
  - The client sends its position: it would let a modified client teleport.
  - The server streams positions every tick: more traffic, and a walk the
    client already knows how to draw from the path.
  - Corrections broadcast to the whole room: others only ever see accepted
    moves, so they have nothing to correct.

## Consequences

- **Rule (Task 4):** the server validates every move from the position it
  stores for that player, never from anything the client sends.
  `is_valid_step` does not check `from`, so the caller must pass that
  stored position.
- **Rule (Task 4):** `MoveTo` to the tile the player already stands on is a
  no-op: no empty `Walk` and no `Corrected`.
- **Rule:** a `Walk` path never has more than `MAX_PATH` tiles, and a name
  never more than `MAX_NAME_CHARS` (24) characters.
- **Rule:** the server sends no display text for rooms, only keys and
  numbers.
- **Rule:** the client checks every `Look` index against its palettes and
  falls back to a default; an index out of range must never panic.
- **Rule:** the client ignores frames for an older protocol version and
  asks for a reload on a newer one.
- Until the plaza room exists (M1 Task 4), the server accepts `MoveTo` and
  `Step` and ignores them.
- Code: `crates/shared/src/protocol.rs` (messages and limits),
  `crates/shared/src/path.rs` (`find_path`, `is_valid_step`),
  `crates/server/src/ws.rs` (`M0_RELOAD_NOTICE`) and
  `crates/client/src/net.rs` (`Session::on_text`).

## Links

- Spec, sections 6.4, 9, 12.2 and 12.3.
- M1 plan, Tasks 3 and 4 (`docs/superpowers/plans/m1-world-presence.md`).
- ADR 002 (JSON envelope protocol), ADR 009 (text map format).
