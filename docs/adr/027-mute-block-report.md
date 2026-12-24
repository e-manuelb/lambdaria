# 027. Mute, block and report

- **Status:** Accepted, amended by [048](048-moderation-evidence-retention.md)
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
  account registers a channel of capacity 1. After a stored change the
  server tells every connection of the acting account, and for a block or
  unblock also every connection of the other account; each one reads its
  list again and sends `SetHides`. After an error only the acting account is
  told, since most likely nothing changed for the other one. If the commit
  may have been stored all the same, a task looks for the change, with pauses
  that double from 3 seconds, and tells everyone once it is there. It gives up
  after 5 looks that found nothing (a minute and a half) or 8 in all, when the
  database does not answer (13 minutes). At most 32 such tasks run at once.
  Giving up is logged, without ids: the other account then learns of the change
  only at the next one or the next visit. A full channel already has a reload
  waiting, so a change that is told is never lost. A connection registers
  before its first read, so a change made while it joins still reaches it.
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

Added by M2 Task 12.

- **Protocol (version 2, additions only):** `ClientMsg::Report { id, msg,
  details, also_mute }` names the player by their `PlayerId` in the
  sender's room and maybe one of their messages by its `MessageId`.
  `msg` and `details` may be `null` or left out. The server answers
  `ServerMsg::Reported` (the client's "Report sent" toast) or
  `ChatRefused`, reusing the chat's reasons rather than adding new ones:
  - `Guest` when a guest reports: the reason chat already gives guests,
    who have no account to report from (and no report button);
  - `SlowDown { retry_after_secs }` over the limit, with the time until
    the oldest report counted leaves the hour;
  - `Invalid` for anything else: a target that is a guest, not in the
    sender's room (a forged id), or the sender's own account; a message
    that is not the target's in that room, or does not exist; details over
    300 characters.
- **Accounts only, both sides.** A guest cannot be reported: guests
  cannot write, so there is nothing of theirs to report; a mute is enough.
  A new account still waiting to chat (ADR 025) may report.
- **Details** follow the chat's text rules (`text::clean_line`, shared by
  `ChatText` and `ReportDetails`), up to 300 characters. Blank details
  are no details. Filtered words are masked before storing, as chat masks
  them (ADR 025): moderators still see the reported line in the context
  copy, and nothing unmasked is stored that chat would not store.
- **Storage:** migration `0006_reports.sql`, expand-only (ADR 022).
  `reports` holds reporter, reported, the reporter's room, the message id,
  the details and `status` (`open`; the moderation panel of M9 reads it).
  The context copy is a child table, `report_messages` (message id,
  author, text, time), filled by one `INSERT ... SELECT` from `messages`
  in the same transaction as the report, so no text passes through the
  server. A child table rather than a JSON column: deleting an account
  deletes its own lines from every copy through `ON DELETE CASCADE`
  (Task 13), and sqlx needs no JSON feature. Both account columns of
  `reports` cascade too. (Changed by ADR 028: since migration 0007,
  deleting an account sets `reports.reported_id` and its lines'
  `report_messages.account_id` to NULL instead, so reports about it
  survive until their purge.) The message ids carry no foreign key, since the
  purge may delete a message before a report that copied it.
- **The context:** with a message, that message and up to 20 messages
  before it in the same room, sent in the 30 minutes before it. Without a
  message, the room's 20 latest messages of the last 30 minutes, from
  everyone, since a report is about behavior in a conversation. Messages
  of other rooms never enter it.
- **`also_mute`** stores the same mute as `ClientMsg::Mute` (`safety::apply`)
  and tells every tab of the reporter, after `Reported` is sent. A refused
  report mutes nothing.
- **Limit:** 10 reports per account in a rolling hour, counted in the
  database, so it holds across tabs and reconnects. The count and the
  insert run in one transaction that first locks the reporter's account
  row, so two tabs cannot both pass. Reports also count as moves for the
  connection's rate limit.
- **Retention:** reports are deleted by the hourly retention job, with
  their copy. At first all went after 30 days.
  *Amended 2026-12-22 by [ADR 048](048-moderation-evidence-retention.md):*
  a report has a period by its outcome, and a held one stays until it is
  released ([ADR 054](054-held-reports-encrypted.md)).
- **Logs:** never the details, the copied text, names or ids. A database
  error logs a fixed text (`ReportError`'s `Display`), as a constraint
  error could quote the details; the client then gets no answer, and its
  report window says by itself that it could not send.

## Reading the lists at join fails closed

If the account's mutes and blocks cannot be read when a connection
joins, the server closes it with WebSocket code 1011 (server error)
before it enters any room, and logs a fixed text with no account data;
the client reconnects. Joining with an empty list would deliver chat and
gestures from players the account muted or blocked, so a database error
must not do that. A failed or too slow reload after a change ends the
connection in the same way: the last list would still deliver a player
who was just muted or blocked.

## Consequences

- **Rule:** anything that delivers one player's content to others (chat,
  gestures, and later friend requests or duel invites) must go through the
  room's hide check or the `blocks` table, never through a client flag.
- **Rule:** a new message from a player to the room uses
  `Room::broadcast_from`, not `broadcast`.
- Unmuting or unblocking takes a `PlayerId` in the same room, so a player
  who left cannot be unblocked yet; the account menu's list (Task 18) will
  need a way to name them.
- Reports answer with `ChatRefused` too, so the report dialog (Task 17)
  reads the answer that follows its own `Report` rather than any refusal.
- The code: `crates/shared/src/protocol.rs` (messages),
  `crates/shared/src/report.rs` (`ReportDetails`),
  `crates/server/src/safety.rs` (`Who`, queries, `Watchers`, `report`),
  `crates/server/src/room.rs` (`Member::hides`, `broadcast_from`,
  `send_hidden`), `crates/server/src/rooms.rs` (the door carries the set),
  `crates/server/src/ws.rs` (`Session::on_hide`, `reload_hides`,
  `on_report`), `crates/server/src/retention.rs` (deletion),
  `crates/server/migrations/0005_mutes_blocks.sql`,
  `crates/server/migrations/0006_reports.sql`.

## Links

- Spec sections 8.2 and 9.
- M2 plan (`docs/superpowers/plans/m2-accounts-chat.md`), Tasks 11 and 12.
- ADR 010 (rooms as tasks), ADR 020 (door transfer and the outbox), ADR 022
  (migrations), ADR 025 (chat), ADR 026 (identities).
