# 055. Friendships: ask from the room, decline in silence, block ends all

- **Status:** Accepted, amended by [065](065-who-sees-what-you-study.md)
- **Date:** 2026-12-24

## Context

M5 adds friends (spec 8.3). A friend list shows who is online and where, so
who gets on it, and what a refusal shows, are privacy decisions. Accounts
have no public id, and display names are not unique.

## Decision

The choices F1 to F7 of the M5 plan:

- **F1.** You ask from the card of a player in your room. There is no search
  by name: names are not unique, and a search would list the accounts.
- **F2.** Accounts with a finished profile only. Guests have neither the
  button nor the panel.
- **F3.** Declining is silent. The sender keeps seeing "pending" until the
  request expires, 30 days after it was sent, and cannot ask again before.
- **F4.** If B asks A while A's request to B is pending or declined, they
  become friends at once.
- **F5.** A block ends the friendship, deletes the requests both ways and
  refuses new ones. Unblocking brings nothing back.
- **F6.** At most 100 friends, 20 requests waiting for an answer and 5
  requests a minute per account. The 20 are the requests the account *sent*,
  and a declined one counts until it expires.
- **F7.** Friends see the place (plaza, study room, island or arena), never
  the tile, the lesson or the result of a fight. Only accepted friends see it.
  *Amended 2026-12-27 by [ADR 065](065-who-sees-what-you-study.md):* M7 also
  shows friends the lesson being studied, unless "Study on my own" is on.

How the server keeps them:

- A declined request is the same row with `declined_at` set. It is read to
  keep it out of its recipient's list and answers, and for the recipient's
  data export. Nothing that goes to its sender reads it.
- Asking, accepting, declining, removing a friend and blocking lock both
  account rows in id order first. Crossed requests end as one friendship,
  and two accepts at once cannot pass 100.
- The limit per minute is a token bucket in memory, as for chat: 5 at once,
  then one every 12 seconds, and every ask counts.
- Freeing a slot on decline was rejected: it would tell the sender.

Presence (M5 Task 6), in `presence.rs`:

- It is in memory only: not stored, not logged, not in the export.
- A friend who is online carries the room (`RoomName`) in the friend list
  itself, so it shares the list's limit of one a second. An account is shown
  where its newest connection is, and stays there for `QUIET_RECONNECT` (30 s)
  after that connection ends. A deleted account goes offline at once.
- Each move of a friend makes the watching connection read its friendships
  again instead of trusting a cached list. The places are taken before the
  lists are read, and a list overtaken by a change of friendship is read again
  and not sent, so a removal or a block cuts presence with it.
- A phone that loses its network without closing the connection can look
  online for up to 120 s (`Settings::idle_timeout`), and then the 30 s.

## Consequences

- A sender cannot tell a refusal from silence in any answer, list, export or
  limit.
- A block does delete the blocker's own requests (F5). So somebody can block
  and unblock a person to ask them again before the 30 days are over, and to
  free one of their 20 places. The limit per minute still holds.
- The 100 are checked when two become friends, not when one asks: a request
  may be sent by, or to, somebody whose list is full.
- Nothing bounds how many requests one account receives, since each comes
  from a different sender.
- A rule a contributor must respect: nothing sent to a request's sender may
  depend on `declined_at`, and anything that adds or changes a
  friendship or a request between two accounts takes `friends::lock_pair`
  first.
- After a deploy, or in a busy place, friends moving means more reads of the
  friendship tables: at most one a second per connection, two at a time on the
  whole server, so lists may lag under load.
- Code: migration `0022_friendships.sql`, `crates/server/src/friends.rs`,
  `safety::apply`, `presence.rs`, the retention rule for friend requests and `privacy.rs`.

## Links

- Spec sections 8.3, 9 and 11; `docs/superpowers/plans/m5-friendship.md`,
  Tasks 4 and 6.
