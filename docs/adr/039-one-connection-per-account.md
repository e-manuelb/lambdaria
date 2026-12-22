# 039. One live connection per account; the newest wins

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

On staging the owner signed in to the same GitHub account in two tabs and
got two `e-manuelb` characters side by side in the plaza (board row 425).
One account is one person, so it must be one character in the world. Until
now the server let an account open any number of game connections: each
joined its plaza, and only the chat bucket, the hidden lists and the
deletion (ADR 025, 027, 028) were shared by account. The study session
and the boss fight (ADR 030, 033) live in each connection's task, so two
connections also meant two fights or chapters going on at once.

## Decision

- **One seat per account, and the newest connection takes it.** The
  plaza directory (`Rooms`) keeps one seat per account: the map
  `account id -> holder`, behind the same kind of `std` mutex as the
  plazas. A new connection of a signed-in account takes the seat before
  it reads anything for its `Welcome` (mutes, progress); taking it tells
  the holder, through a `oneshot` channel, to end with
  `Ended::Replaced`. The swap happens under one lock, so connections
  racing to open end with exactly one of them live.
- **Seat numbers.** Each seat has a number. A connection that ends frees
  the seat only if it still holds its own number, so an old connection
  ending late never frees a newer one's. This replaces the list of
  closers per account of ADR 028: an account deleted now ends its one
  connection with `Ended::Deleted` (still code 1000, "account deleted"),
  and a session read before the deletion is still told at once.
- **The close.** The old connection closes with code **4001** and the
  reason **`replaced`** (`CLOSE_NO_RECONNECT` and `CLOSE_REASON_REPLACED`
  in `crates/shared/src/protocol.rs`). Its membership drops, so the room
  sends the usual `Left` to everyone: no ghost. The new connection joins
  as any other. For a moment, until the old task runs, both characters can
  be in the room; the `Left` follows at once.
- **Old clients.** 4001 is the code every client since M0 treats as "do
  not reconnect" (ADR 002, 011). An old client (the `main` client before
  this change) knows only the code: it stops, shows "The game was updated.
  Please reload the page." and never reconnects, so two old tabs cannot
  knock each other out in a loop; reloading gets the new client. A new
  code (4002) would have made old clients reconnect after 1 s and take
  the seat back, forever, between two old tabs. No new `ServerMsg` is
  needed, so the protocol version stays 2.
- **New clients.** The client tells a takeover from the other 4001s (a
  version mismatch, or since M9 a ban) by the reason:
  `replaced` gives `ConnStatus::Replaced`, which never reconnects by
  itself and shows a notice over the game, "You signed in from another
  window or device. This one was disconnected." with a "Play here"
  button. The button opens one new connection, which takes the seat
  back; the other tab then gets the notice. The notice reuses the entry
  card, banner and primary button; no new look.
- **Sessions in progress end, unsaved.** A chapter, review or boss fight
  going on in the old connection is dropped with it, not moved. Nothing is
  saved before `ChapterDone`, `ReviewDone` or a victory, so what was saved
  stays, and the player starts the chapter or fight again on the new
  connection. Moving it would make the session shared state between two
  tasks (a lock or a channel per session, against ADR 030's "plain data
  owned by one task"), and the new tab's screen would not know about it.
- **No late frame is played.** `select!` picks among ready branches at
  random, so a frame and the seat's news may be ready together. The frame
  branch checks the seat first (`Seat::ended_now`); a frame read after
  the takeover is never judged. So the old tab can never finish (and be
  rewarded for) a chapter or fight after the takeover. A frame already
  being judged when the takeover comes finishes first: that is one
  finish, on the old tab, and the saves are idempotent anyway (chapters
  only grow, a boss victory is stored once, a review once per due date).
- **Guests are not affected.** A guest has no identity across
  connections (ADR 012): each tab is its own guest. A guest receipt
  (ADR 031) can be sent on any number of guest connections at once, since
  receipts are bearer proofs, not single-use; that only copies first-island
  progress the guest already earned into each connection, and the claim
  into an account is idempotent. There is nothing to clone, so no rule.

Alternatives that lost:

- Refusing the new connection while the old one lives: a closed laptop
  or a dropped phone would lock the account out until the old connection
  times out (120 s, ADR 010).
- Moving the study session or fight to the new connection: see above.
- A new `ServerMsg` before the close: the close reason already says it,
  and old clients would drop the message anyway.

## Consequences

- Rule: a connection of a signed-in account must take its seat
  (`Rooms::take_seat`) before it reads anything for its `Welcome`, and
  must not free a seat it no longer holds.
- Rule: a client must not reconnect by itself after code 4001, whatever
  the reason.
- Two tabs of one account can no longer race on one review on the same
  server; `progress::save_review` still guards the save, and the review
  tests run the two tabs on two servers sharing the database.
- The chat limit, mutes and blocks stay per account across a takeover:
  the new connection does not get fresh tokens and starts with the stored
  lists.
- Code: `crates/server/src/rooms.rs` (`Seat`, `Ended`, `take_seat`,
  `close_account`), `crates/server/src/ws.rs` (`handle`, `Session::end`),
  `crates/shared/src/protocol.rs` (the close constants),
  `crates/client/src/net.rs` (`ConnStatus::Replaced`, `on_close`,
  `play_here`), `crates/client/src/ui/replaced.rs`, tests in
  `crates/server/tests/it/takeover.rs`.

## Links

- Board row 425; spec 8.1 and 12.3.
- ADR 002 and 011 (close code 4001), 010 (rooms and timeouts), 012
  (guests), 023 (sessions), 028 (deletion closes connections), 030, 031
  and 033 (study, reviews and receipts, boss fights).
