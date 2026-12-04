# 025. Room chat: messages, limits, waiting period and retention

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

M2 adds chat to the rooms (spec 8.1, 8.2 and 9). The server is the judge:
it must refuse guests, new accounts inside their waiting period, floods and
invalid text, whatever the client shows. A room is a task that must never
wait (ADR 010), but a message has to be stored before anyone hears it, so a
report (M2 Task 12) can point at it. Messages are personal data: they are
kept 30 days and never logged. The client of M1.5 is still running in open
tabs when the server is deployed.

## Decision

- **Room chat only, no backlog.** A message goes to the members of the
  sender's room (a plaza instance, or one of its interiors), the sender
  included, as `ServerMsg::Said { id, msg, text, at }`. A player only sees
  messages sent after they joined. A Portuguese plaza never hears an English
  one, since they are different rooms (ADR 021).
- **The connection does the waiting, the room only broadcasts.** The
  connection task checks, in this order, the access, the limit and the
  text, then inserts the row into `messages` (getting its id and time), and
  only then sends `Command::Say` to its room. The room broadcasts `Said`
  with `try_send`, like every other message (ADR 010). A message the
  database did not take is heard by nobody.
- **Access** (`ChatAccess`): sent right after every `Welcome`, and again when
  it changes. `Guest` for guests and signed-in accounts without a finished
  profile (they read but cannot write); `NewAccount { opens_at }` until
  `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS` (default 86 400, 24 h) after the
  account's `profile_done_at`; `Open` otherwise. When the wait ends while
  the player is connected, the server sends `ChatAccess::Open` on its own.
  Staging sets the wait to 0, since only allowlisted test accounts sign in
  there (M2 plan choice 16).
- **Text** (`ChatText::parse`, in `shared`, so the client can check early):
  control characters removed, whitespace trimmed and runs collapsed to one
  space, 1 to 200 characters counted as `char`s.
- **Limit:** a token bucket per account, shared by all of its connections:
  5 messages per 10 s. Over it the sender gets
  `ChatRefused { SlowDown { retry_after_secs } }`, the seconds until the
  next token, rounded up. A message refused for its text takes no token. A
  connection whose messages keep being refused (any reason, with no calm
  second in between) for 5 s is closed with 1008, as for moves.
- **Refusals** (`ChatRefused`, to the sender only): `Guest`,
  `NewAccount { opens_at }`, `SlowDown { retry_after_secs }`, `Invalid`.
  Nothing refused is stored or reaches anyone else.
- **Storage and retention:** table `messages` (migration `0003_messages`,
  expand-only as ADR 022 requires): id, room key (`plaza:pt:1`,
  `study:en:2`), account id with `ON DELETE CASCADE`, text, `created_at`. A
  server task (`tokio::time::interval`) deletes messages older than 30 days
  once an hour, and once at startup; it runs only with a database.
- **Logs:** counts only. Each connection that chatted logs, when it ends,
  `chat counts` with how many messages it sent and how many were refused per
  reason; the purge logs how many rows it deleted. Never the text, a name,
  a login, a room key or an account id.
- **Protocol stays at version 2, additions only** (as ADR 020 and 021):
  `ClientMsg::Say`, `ServerMsg::Said`, `ServerMsg::ChatAccess` and
  `ServerMsg::ChatRefused` are new message types. An M1.5 client decodes an
  unknown type as malformed and ignores the frame (`Session::on_text` in
  `crates/client/src/net.rs`), so it keeps working without chat; an old
  server answers a `Say` with `Error { BadMessage }` and keeps the
  connection.

Alternatives that lost:

- The room storing the message: it would await the database, and every
  member of the room would wait with it (against ADR 010).
- Broadcasting first and storing after: a report could point at a message
  that was never stored.
- A limit per connection: a second tab would double it.
- Refusing the message on a database error with a new reason: the plan's
  four reasons are kept; the failure is logged and the message dropped.

## Consequences

- A contributor must never log a message's text, and never call the
  database from a room task: anything that awaits goes in the connection.
- Every change to `messages` is expand-only within M2; mute and block
  (Task 11) filter on delivery in the room, reports (Task 12) copy rows by
  `MessageId`.
- The code: `crates/shared/src/chat.rs` (text rules, access and refusal
  enums), `crates/server/src/chat.rs` (store, wait, purge),
  `crates/server/src/limit.rs` (`ChatBuckets`, `Flood`),
  `crates/server/src/ws.rs` (`Session::on_say`), `crates/server/src/room.rs`
  (`Command::Say`), `crates/server/migrations/0003_messages.sql`.

## Links

- Spec sections 8.1, 8.2, 9 and 12.3.
- M2 plan (`docs/superpowers/plans/m2-accounts-chat.md`), Task 9 and choices
  14 to 16.
- ADR 010 (rooms as tasks), ADR 020 (protocol additions), ADR 021 (plazas per
  language), ADR 022 (migrations), ADR 023 (accounts).
