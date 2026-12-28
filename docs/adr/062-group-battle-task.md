# 062. A group battle is its own task

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-25

## Context

A solo fight is the state of one connection ([ADR 033](033-solo-boss-battle.md)). A group battle has 2 to 4 connections, one clock and one health, and any player may leave at any moment without stopping the others. Its players are all in one arena, which is a room: a task that never waits and never touches the database ([ADR 010](010-rooms-as-tasks.md)).

## Decision

- **One Tokio task per group,** from the first sign to the end of the last fight. It owns the members, the fight, the turn clock and the wait after a result. The rules are a pure machine in `shared` ([ADR 061](061-group-battle-rules.md)). After a fight the members stay together, so the leader can start again.
- **A registry inside `Rooms` finds a group by a random id,** valid only while the group lives. The entry goes away when the task ends, by any path.
- **The room only shows the signs.** It keeps them for its arena, sends them to who arrives and on each change, and leaves out the players separated by a mute or a block. It never judges a fight and never waits for a group.
- **Each connection joins with its own progress,** forwards its player's messages, and saves its own victory with the code the solo fight uses, or signs the guest's receipt. The group task never touches the database, so one member's failed save is that member's `ServerError` and nobody else's.
- **The task never waits for a player.** Each member's channel holds 32 messages. A full one takes that player out of the group, without closing their connection.
- **Leaving is handled in one place,** whatever the cause: the player leaves the group, goes through a door, sails, starts a chapter, a review or a solo fight, or disconnects, which includes signing in elsewhere ([ADR 039](039-one-connection-per-account.md)). A start or a door that is refused keeps the player in the group. The oldest member becomes the leader, and an empty group ends.
- **A group and the duel queue exclude each other.** Opening or joining a group gives up the place in the queue, as a solo fight does. A member who asks for the queue is told they are busy, and leaves the group first. The same holds for duel invites: opening or joining a group withdraws the ones its player sent, and a member who sends or accepts one is told they are busy and stays in the group. Whoever invites a member reads that they are not available, as for a player in a duel. A duel that starts anyway takes its player out of the group.
- **Bounded:** one group per connection, 4 players per group, 8 open groups per arena. Every group message counts in the study rate limit.

Alternatives that lost:

- **A group owned by the room:** the arena would keep clocks and judge questions for every fight in it, and one panic would end them all.
- **A group owned by the leader's connection,** like a solo fight: it would end when the leader closes the tab.
- **A group found by account, like a duel** ([ADR 057](057-duel-task-found-by-account.md)): that exists so a player can come back. Guests have no account, and nobody returns to a group fight.

## Consequences

- **Rule:** a group's state lives inside its task; other code only sends it messages.
- **Rule:** no path leaves a sign or a registry entry behind when a group ends.
- A group lives in memory: a deploy or restart ends it, and only victories already saved remain. There is no migration, no new route and no new crate.
- Logs carry counts only: groups opened, started, won and lost, players per group, turns passed. Never a name, an id or a pick.
- Code, when built: `crates/server/src/group.rs`, with the signs in `crates/server/src/room.rs`.

## Links

- Spec, sections 8.6 and 12.3.
- [M8 plan](../superpowers/plans/m8-group-battle.md).
- ADRs [010](010-rooms-as-tasks.md), [033](033-solo-boss-battle.md), [039](039-one-connection-per-account.md), [040](040-places-sailing-gated-doors.md), [057](057-duel-task-found-by-account.md), [061](061-group-battle-rules.md).
