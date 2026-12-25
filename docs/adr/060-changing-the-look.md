# 060. A player may change their look

- **Status:** Accepted
- **Date:** 2026-12-25

## Context

ADR 011 had the server draw a look once and never change it. M5 lets a
player choose it on the first-login screen and change it later. The server
still has to check it, and the others in the room should see the change
without reconnecting.

## Decision

- A look is chosen in `POST /me/profile` (optional `look`, only for the
  first profile; without it the server draws one) and changed with
  `POST /me/look {look}`. This replaces "set once by the server" in ADR 011;
  the rest of that ADR stands.
- The server accepts only a JSON object whose indexes are below the counts
  in `Look` (`Look::in_range`); anything else is 400 `look` and writes
  nothing.
- One change per account every 5 seconds (`Settings::look_change_wait`,
  429 `slow_down`), counted over all of its sessions, in memory.
- After the write, the route sends `Notice::Look` to the account's
  connection, which reads the stored look and gives it to its room. The room
  sends `ServerMsg::LookChanged { id, look }` to everyone in it. A new
  connection reads the look again once it holds the seat.
- Rejected:
  - A `ClientMsg` over the WebSocket: the profile screen has no connection
    yet, and the other account actions are routes.
  - The look inside the notice: two changes could arrive out of order, while
    a read gives what the database holds.
  - A column with the time of the last change: the limit only protects the
    server and the room from noise, which does not justify a migration.

## Consequences

- **Rule:** nothing but `POST /me/look` changes a stored look, so the limit
  cannot be bypassed.
- A restart forgets the limit, and each server process would count alone.
- A mute or a block does not hide a look change, as it does not hide the
  player.
- An older client drops `LookChanged` and shows the old look until it joins
  a room again (ADR 020).
- Code: `crates/server/src/auth/look.rs`, `crates/server/src/ws.rs`
  (`reload_look`), `crates/server/src/room.rs` (`Command::SetLook`),
  `crates/shared/src/protocol.rs`.

## Links

- M5 plan, Task 1 (`docs/superpowers/plans/m5-friendship.md`).
- ADR 011 (movement model), ADR 020 (additive protocol), ADR 039 (one
  connection per account).
