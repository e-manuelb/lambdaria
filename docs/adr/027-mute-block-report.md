# 027. Mute, block and report

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

M2 lets players chat (ADR 025), so they also need to stop hearing someone
(spec 8.2 and 9). The server is the judge: a modified client must get
nothing from a player who blocked it, so filtering cannot live in the
client. A room is a task that never awaits (ADR 010), but mutes and blocks
of accounts are stored in the database. Players move between rooms through
doors (ADR 020), and one account can be open on several tabs at once.
Account ids are personal data and never reach clients or logs.

## Decision

- **Protocol (version 2, additions only, as ADR 020 and 025):**
  `ClientMsg::Mute { id }`, `Unmute { id }`, `Block { id }`,
  `Unblock { id }`, naming a player by their `PlayerId` in the sender's
  room; the server finds the account behind it. `ServerMsg::Hidden { ids }`
  lists, sorted, the players in the room this connection does not hear. It
  follows every `Welcome` (after `ChatAccess`), comes again after every
  change, and goes to members already in a room when someone they do not
  hear walks in.
- **Who is who (`safety::Who`):** an account (`Account(id)`, the same on
  every device) or a guest (`Guest(PlayerId)`, this connection only).
- **Mute between accounts:** stored in `mutes` (muter, muted). The muter's
  connections stop getting the muted account's `Said` and `Gesture`; the
  muted player still hears the muter. Unmute deletes the row.
- **Block:** accounts only, stored in `blocks` (blocker, blocked). Hides
  chat and gestures both ways. M5 and M6 will also use it to refuse friend
  requests and duel invites. Unblock deletes the row.
- **Guests:** a guest's mute, and any mute of a guest player, is kept in the
  connection only (`Hides::local` in `ws.rs`) and is gone on reload: there
  is no account to store it against.
- **Refusals are silent.** A block or unblock with a guest on either side,
  an id that is not in the sender's room, and the sender's own account are
  ignored with no answer and no `Hidden`. No existing refusal fits
  (`ChatRefused` is about a chat message, and its reasons would mislead the
  client), and the client has no button for these cases (guests have no
  block button), so only a modified client ever sends them.
- **Filtering on delivery, in the room.** Each room member carries `who`
  and `hides`, the set of `Who` it does not hear. `Said` and `Gesture` go
  only to members whose `hides` lacks the sender (`Room::broadcast_from`).
  Presence and movement are not filtered.
- **The connection does the waiting.** It asks the room who a `PlayerId` is
  (`Command::Identify`, a oneshot answer), writes the database, then hands
  the room the new set (`Command::SetHides`); the room answers with
  `Hidden`. A connection's set is the account's stored list (muted,
  blocked, and blocked by) plus its local mutes.
- **Every tab updates (`safety::Watchers`).** Each live connection of an
  account registers a channel of capacity 1. After a stored change, the
  server tells every connection of the acting account, and for a block or
  unblock also every connection of the other account; each one reads its
  list again and sends `SetHides`. A full channel already has a reload
  waiting, so changes are never lost. A connection registers before its
  first read, so a change made while it joins still reaches it.
- **Doors:** `who` and `hides` travel in the `Exit`, like the outbox
  (ADR 020), and come with the `Join` into the next room.
- **Storage:** migration `0005_mutes_blocks.sql`, expand-only (ADR 022):
  two new tables, both columns referencing `accounts (id)` with
  `ON DELETE CASCADE`, so deleting an account deletes its mutes and blocks
  in both directions. A row cannot name the same account twice.
- **Mutes and blocks count as moves** for the connection's rate limit.
- **Logs:** no ids. A database error logs a fixed text only, since a
  constraint error can quote row values.

Alternatives that lost:

- Filtering in the client: a modified client would still get everything.
- The room reading the database: it would await (against ADR 010).
- Hiding blockers from the blocked side's `Hidden`: it keeps a block less
  visible, but the plan defines `Hidden` as everyone the connection does
  not hear, and a blocked player stops getting the blocker's lines anyway.
  Left for the owner to revisit with the client UI (Tasks 14 to 18).

## Reports

See M2 Task 12, which completes this section.

## Consequences

- **Rule:** anything that delivers one player's content to others (chat,
  gestures, and later friend requests or duel invites) must go through the
  room's hide check or the `blocks` table, never through a client flag.
- **Rule:** a new message from a player to the room uses
  `Room::broadcast_from`, not `broadcast`.
- Unmuting or unblocking takes a `PlayerId` in the same room, so a player
  who left cannot be unblocked yet; the account menu's list (Task 18) will
  need a way to name them.
- The code: `crates/shared/src/protocol.rs` (messages),
  `crates/server/src/safety.rs` (`Who`, queries, `Watchers`),
  `crates/server/src/room.rs` (`Member::hides`, `broadcast_from`,
  `send_hidden`), `crates/server/src/rooms.rs` (the door carries the set),
  `crates/server/src/ws.rs` (`Session::on_hide`, `reload_hides`),
  `crates/server/migrations/0005_mutes_blocks.sql`.

## Links

- Spec sections 8.2 and 9.
- M2 plan (`docs/superpowers/plans/m2-accounts-chat.md`), Tasks 11 and 12.
- ADR 010 (rooms as tasks), ADR 020 (door transfer and the outbox), ADR 022
  (migrations), ADR 025 (chat), ADR 026 (identities).
