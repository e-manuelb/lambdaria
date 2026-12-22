# 010. Rooms as Tokio tasks

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

From M1 the server keeps shared state: who is in the plaza and where each
guest stands. Many connections change it at once, and one slow or hostile
connection must not stall the others. The spec asks for rooms as Tokio
tasks (section 12.3), a cap of 50 per plaza (section 6.2) and rate limits
per connection (section 12.3).

## Decision

- **A room is a Tokio task that owns its state** (`crates/server/src/room.rs`).
  Nothing else can touch its members or positions. Connections send it
  `Command`s (join, leave, move, step) through an `mpsc` inbox, and it
  handles them one at a time, so there are no locks around the game state.
- **Each member has a bounded outbox** (64 messages). The room sends with
  `try_send`, which never waits. A full outbox means the member can't keep
  up: the room drops them, tells the others `Left`, and closes their outbox.
  A closed outbox is not slowness: that connection already ended, and its
  `Leave` is on the way.
  The connection then closes the socket with **1013 (try again later)**, and
  the browser reconnects as usual. The room never blocks for anyone.
- **The inbox is unbounded.** Its senders are bounded instead: a connection
  sends one join, one leave and only the moves its rate limit allows.
  Because of that, leaving never fails or waits, even from `Drop`.
- **The plaza directory** (`rooms.rs`) puts a new guest in the first plaza
  with fewer than 50 members, or opens the lowest free number ("Plaza 2").
  An empty plaza above #1 is dropped after 60 s, unless someone joins in
  the meantime. Dropping its inbox ends the room task.
- **Rate limit** (`limit.rs`): a token bucket per connection for movement
  messages, 10 per second with a burst of 10. Excess messages are dropped and
  counted. A connection that keeps being dropped for 5 s, with no calm second
  in between, is closed with **1008 (policy violation)**, the standard code
  for "this client broke the rules".
- **Timeouts:** a connection that sends no frame for 120 s is closed with
  **1001 (going away)**. The client pings every 20 s. Browsers run the
  timers of a tab hidden for a while only once a minute (Chrome's intensive
  throttling), so 120 s keeps background tabs connected while a dead or
  stuck connection still goes. Only frames from the client reset this
  deadline; messages from the room don't, so a silent guest is closed even
  in a busy plaza and stops counting toward the cap. A write that takes
  over 10 s gives the connection up.
- **A room task that ended** (it can only panic) is forgotten by the
  directory on the next join, so new guests open a working plaza.
- **Leaving:** the connection's `Membership` sends `Leave` when it is
  dropped, however the connection ends, so `Left` reaches the room at once.
- **Logs:** counts only (members, plazas, dropped messages), never names,
  positions or message contents.
- Rejected:
  - A shared `Mutex<HashMap>` of positions: every connection would lock it
    to move, and a slow broadcast would hold the lock.
  - `tokio::sync::broadcast` for the room's messages: one slow receiver
    lags and loses messages silently, instead of being dropped visibly;
    `Corrected` also goes to one member only.
  - A custom close code (4002) for the rate limit: 1008 already means it,
    and the client treats every code except 4001 the same way.

## Consequences

- **Rule:** game state lives inside its room task. Code outside a room
  sends commands; it never reads or writes members directly.
- **Rule:** a room never awaits on a member. Anything it sends to a
  member uses `try_send`.
- **Rule:** every movement message passes the connection's rate limit
  before it reaches a room.
- Connection churn is not limited yet: every open and close sends a join
  and a leave through the inbox and a broadcast to up to 49 members. A
  limit per IP, or at the ingress, can come when it is needed.
- The room's logic is synchronous (`Room::handle`), so unit tests drive it
  without a runtime; the integration tests in `crates/server/tests/it/plaza.rs`
  cover it over real WebSockets.
- `Settings` holds every limit and timing above; tests shrink them (cap 2,
  a 500 ms close) to show each rule quickly.
- Code: `crates/server/src/room.rs`, `rooms.rs`, `limit.rs`, `ws.rs`.

## Links

- Spec, sections 6.2 and 12.3.
- M1 plan, Task 4 (`docs/superpowers/plans/m1-world-presence.md`).
- ADR 011 (movement model), ADR 012 (guest identity).
