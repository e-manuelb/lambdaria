# 057. A duel is its own task, found by account

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-24

## Context

The two players of a duel may be in different plazas and languages, and either may lose the connection and come back. Rooms are tasks that hold the connections in them ([ADR 010](010-rooms-as-tasks.md)). The spec counts duels among the rooms but leaves the shape to the builder.

## Decision

- **One Tokio task per duel** owns its state and its clock. The rules are a pure machine in `shared`.
- **A registry finds a duel by account,** not by connection or room, and forgets it when the task ends, by any path. A player who connects again, on any device, gets the duel as it is now ([ADR 039](039-one-connection-per-account.md)).
- **The characters do not move.** The duel is a screen on top of the world.
- **The task never touches the database.** The result goes out through a queue to a writer, so a slow or failing save never holds the duel, and the players still see their result.
- **The task never waits for a player or a spectator.** Each player's channel holds 32 messages; a full one counts as a lost connection. A slow spectator never delays the duel.
- **Bounded:** one duel, one place in the queue and one duel invite sent per account at a time; 20 spectators per duel.

Alternatives that lost:

- A duel as a room: the players would have to leave their plazas, and a room forgets who disconnects.
- A duel owned by a connection, like a study session: it would end with the socket, and it has two of them.

## Consequences

- **Rule:** duel state lives inside its task; other code only sends it messages.
- A deploy or restart ends the duels going on. They count for nobody, and the players read why.
- Logs carry counts only: duels started, finished, cancelled, time in the queue. Never a name, an id, a question or a rating.
- Code, when built: `crates/shared/src/duel.rs`, `crates/server/src/duel/`.

## Links

- Spec, sections 8.4 and 12.3.
- [M6 plan](../superpowers/plans/m6-duel.md).
- [ADR 056](056-duel-rules-and-questions.md).
