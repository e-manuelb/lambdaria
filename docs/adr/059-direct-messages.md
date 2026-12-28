# 059. Direct messages between friends

- **Status:** Accepted
- **Date:** 2026-12-25

## Context

M5 lets friends write to each other (spec 8.2, decision F9). Unlike room
chat, a direct message has one reader, who may be offline, and nobody else
sees it being written. It must obey the same safety rules as the chat, stay
closed to anyone outside the two accounts and never slow the game down.

## Decision

- **Friends only, checked in the transaction that acts.** The client names a
  friend by the handle of the friendship. Sending and reporting take
  `friends::lock_pair` and read the friendship again, so a removal or a block
  under way wins. A handle that is unknown, malformed or somebody else's gets
  one answer.
- **A conversation starts with the friendship.** History and unread counts
  show what was written since `friendships.since` and in the last 30 days.
  Removing or blocking hides it from both, and a new friendship starts empty.
  The hourly purge deletes the rows after 30 days.
- **The chat's own rules.** The same `ChatText` checks, word filter, wait for
  new accounts, chat mute and ban. One rate limit is shared with room chat.
- **The server pushes a summary, not the text.** `DirectUnread` lists, per
  friend, how many messages wait and the latest id, at most once per second.
  The client asks for the history. The read mark is a column of the message.
- **A mute hides at read time.** The muted friend's messages are not shown or
  counted, and the sender is not told. Unmuting shows them again.
- **Reports name one message of the friend.** The report copies it and the 20
  before it in that conversation, both sides, into the report's own table,
  with the place `direct`. The 10 reports per hour are shared with rooms.
  Moderators never read the message table.
- **The export holds the messages the account sent**, with the recipient's
  name. Deleting an account deletes its messages, sent and received.
- **The connection loop never waits for the database**, as for friendship:
  a task per connection with bounded queues.

## Consequences

- A message cannot be reported after the friend is removed or blocked. The
  client must offer to report before (M5 Task 11).
- Deleting an account also removes what it received from the other side's
  history. A report made before keeps its copy.
- The text is stored in clear, as room chat is.
- The moderation panel has no label for the place `direct` yet and shows its
  generic one.
- A rule a contributor must respect: every query that shows messages goes
  through the friendship, its `since`, the 30 days and the reader's mutes.
- Code: migration `0024_direct_messages.sql`, `crates/server/src/direct.rs`,
  `direct_link.rs`, `safety::report_direct`, `crates/shared/src/direct.rs`.

## Links

- Spec sections 8.2, 8.3 and 9; `docs/superpowers/plans/m5-friendship.md`,
  Task 10.
- ADRs 020, 025, 027, 028, 055.
