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
  *Amended 2026-12-24:* a task beside the connection's loop does the insert
  (`Lines` in `ws.rs`), so a slow database no longer holds up the player's
  steps. A connection stores one message at a time, in the order they were
  sent, and at most one burst of the limit (5) waits behind it; one more is
  refused with `not_sent`. While the connection lasts, every message still gets
  one answer. A mute found meanwhile refuses all that wait, and a message
  whose player is in another room once it is stored is refused with
  `not_sent` and heard in neither room (one who is back by then is heard).
  After the player leaves, what is on its way has 2 seconds to be heard;
  when the server closes the connection, it has none.
- **Access** (`ChatAccess`): sent right after every `Welcome`, and again when
  it changes. `Guest` for guests, banned accounts (M9) and signed-in
  accounts without a finished profile (they read but cannot write); `NewAccount { opens_at }` until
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
  once an hour, and once at startup; it runs only with a database. Since M9
  it is the retention job of [ADR 048](048-moderation-evidence-retention.md).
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
  *Amended 2026-12-23:* the sender could not know that nobody heard them,
  so the message is now refused with `not_sent`. It does not count towards
  the flood close, as the fault is not the player's.

## Consequences

- A contributor must never log a message's text, and never call the
  database from a room task: anything that awaits goes in the connection, or
  in a task of its own when the player should not wait for it.
- Every change to `messages` is expand-only within M2; mute and block
  (Task 11) filter on delivery in the room, reports (Task 12) copy rows by
  `MessageId`.
- The code: `crates/shared/src/chat.rs` (text rules, access and refusal
  enums), `crates/server/src/chat.rs` (store, wait),
  `crates/server/src/retention.rs` (deletion),
  `crates/server/src/limit.rs` (`ChatBuckets`, `Flood`),
  `crates/server/src/ws.rs` (`Session::on_say`), `crates/server/src/room.rs`
  (`Command::Say`), `crates/server/migrations/0003_messages.sql`.

## Note, 2026-12-07: the lesson half of the wait (M3 Task 13)

Spec 9 asks for "24 h and 1 completed lesson"; M2 built only the time.
The owner settled the spec's open question 2 on 2026-12-07: the lesson
is **one finished chapter** (any chapter, required or extra, of any
master).

- **Access.** A new account may write once the time has passed **and**
  it has finished a chapter. `ChatAccess` says what is missing:
  `NewAccount { opens_at, needs_lesson }` while the time runs (with
  `needs_lesson: true` when the chapter is missing too), `NeedsLesson`
  once only the chapter is missing, `Open` when both are done. A refused
  message gets `ChatRefused { NewAccount { opens_at } }` while the time
  runs, and the new `ChatRefused { NeedsLesson }` after.
- **When it changes.** The connection reads both halves when it opens.
  When the time ends it sends the new access (`NeedsLesson` or `Open`),
  not always `Open` as before. When a chapter is saved on the connection,
  the access follows the chapter's `Progress` frame, so the client is
  unlocked without a reconnect. Another tab of the same account keeps
  the lock until it reconnects.
- **Already chatted.** An account with a stored message counts as done,
  so the staging test accounts that chatted in M2 are not locked out.
  Messages are purged after 30 days; an account whose last message is
  older and that never finished a chapter is asked for one, like a new
  account.
- **Switch.** `LAMBDARIA_NEW_ACCOUNT_NEEDS_LESSON` (unset, empty or `1`:
  on; `0`: off; documented in `docs/deploy.md`). Staging keeps the time
  at 0 and the lesson half on, unless the owner asks otherwise.
- **Older clients, protocol still at version 2.** `needs_lesson` has
  `#[serde(default)]`, and none of the chat enums denies unknown fields:
  an older client reads `NewAccount` with the extra field as the plain
  wait, and a newer client reads an older server's `NewAccount` as
  `needs_lesson: false`. `NeedsLesson` (access or refusal) does not decode
  in an older client: `Session::on_text` drops the frame, as for any
  unknown message, and the connection stays. That client keeps the field
  as it was, so a message it sends then is refused with a frame it
  cannot read and simply goes nowhere. The on-screen texts for the new
  state come with M3 Task 18.

## Links

- Spec sections 8.1, 8.2, 9 and 12.3.
- M3 plan (`docs/superpowers/plans/m3-lessons.md`), Task 13.
- M2 plan (`docs/superpowers/plans/m2-accounts-chat.md`), Task 9 and choices
  14 to 16.
- ADR 010 (rooms as tasks), ADR 020 (protocol additions), ADR 021 (plazas per
  language), ADR 022 (migrations), ADR 023 (accounts).
