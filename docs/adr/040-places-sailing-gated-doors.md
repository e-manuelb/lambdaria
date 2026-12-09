# 040. Places, sailing and gated doors

- **Status:** Accepted
- **Date:** 2026-12-09

## Context

M4 opens the world beyond the plaza (spec 6.1 to 6.6): a dock in the
plaza, a boat to each track's islands, islands as open maps with their
masters, and a boss arena on each island. Until now a player could only
be in a plaza or in the study room behind the Rust Academy's door
(ADR 020), and the lessons and bosses were reached only through the
"Lessons" catalog (M3, ADR 030, 031, 033). The server is the judge
(spec 12): whether a player may sail somewhere or open the arena door
must be decided there, with rules the client can share to draw locks.

This ADR records the shared side (M4 Task 6: `crates/shared/src/world.rs`
and the protocol additions). M4 Task 7 completes it on the server, and
adds a dated note here and in ADR 020.

## Decision

- **Places.** A `Place` is `Plaza`, `Island(IslandRef)` or
  `Arena(IslandRef)`. On the wire it is `"plaza"`, `{"island":"java/jvm"}`
  or `{"arena":"java/jvm"}`, the style `Missing` already uses.
  `world::map_of` gives each place its map: the plaza's, and `island_jvm`
  and `arena_jvm` for `java/jvm`. Every other island has no map until the
  generic island maps of M4 Task 17, and is refused with `NoMap`.
- **Islands and arenas are rooms of a plaza instance.** Each plaza
  (a language and a number, ADR 021) owns its islands and arenas, as it
  owns its study room (ADR 020): sailing from Plaza 1 lands on Plaza 1's
  island, and they count in that plaza's cap. Two new room kinds,
  `RoomKind::Island` (`room-island`) and `RoomKind::Arena`
  (`room-arena`), and an optional `RoomName.place` naming the island,
  left out of the JSON for the plaza and the study room.
- **Sailing is a door whose target the player picks.** A door leads to
  one fixed map; a sailing point (an object with a sailing front in the
  map grammar, ADR 019, found with `Map::sailing_point_at`) leads to any
  place the player may enter. The client
  sends `ClientMsg::Sail { to }`; the server checks the tile it has the
  player on (not one the client names, as for `UseDoor`), that the player
  is not walking, the rate limit, and `world::may_enter`. A refusal is
  `ServerMsg::SailRefused { reason }`, a `SailRefusal`: the `Barred`
  reasons with the same wire names, plus `not_at_dock` and `slow_down`.
  Back from an island, the player lands at their plaza's dock.
- **The rule, `world::may_enter(outline, progress, visitor, place)`.**
  - The plaza: always.
  - An island, in this order: in the outline (`UnknownIsland`), has a map
    (`NoMap`), for a guest the first island of its track (`SignInToPlay`),
    and open by `progress::open_islands` (`Locked`, with the bosses of the
    island before it still to beat, or that island itself when it is
    locked too). The order runs from what nobody can change to what the
    player can: telling someone to sign in or beat a boss for an island
    with no map would be a promise the game cannot keep, and a guest is
    told to sign in rather than to beat bosses, since even beaten bosses
    (from receipts) would not let a guest in.
  - An arena: its island may be entered (that refusal is passed on), it
    has a map, and at least one of its bosses can be fought
    (`progress::boss_available`) or was beaten, to fight it again.
    Otherwise `Locked` with the masters the bosses still need, each once,
    in content order; when no master is missing, the first boss's own
    reason (a boss of another island to beat first).
- **The gated arena door.** The arena's door is an ordinary door of the
  island map, but the server judges it with `may_enter` before moving
  the player. A refusal is `ServerMsg::DoorRefused { reason: Barred }`,
  and the door shows what is missing. Inside, the floor mark starts
  `world::next_boss`: the first boss not beaten, in content order; when
  all are beaten, the last, fought again. The fight is the M3 one
  (ADR 033), started as `StartBoss` would.
- **Masters are client-side NPCs.** The island map marks spots for
  masters (`master_spots`); the client places the island's masters there
  in content order and draws them. The server keeps no master entity:
  they are static, their order is the content's, and there is nothing to
  judge until a chapter starts, which goes through `StartChapter` and the
  M3 rules (ADR 030) as before. Players see the same masters in the same
  spots because the outline and the map are the same for everyone.
- **Maps hold no content ids.** A map says "a master spot", "an arena
  door", "a fight mark", never `gc-master` or `jvm-golem`. Content
  changes (a master added, a boss renamed) then need no map change, the
  maps stay free of anything from the quiz (no answer can leak through
  them, ADR 004), and one generic island map can serve many islands
  (Task 17). The binding is by order, at run time, from the outline.
- **Guests' places.** Guests sail only to the first island of each track
  (today `core/networking`, `java/jvm`, `rust/fundamentals`) and open
  those islands' arenas, as `progress::guest_may_play` already rules for
  chapters and bosses. Every other island, and its arena, is refused
  with `SignInToPlay`.
- **A reconnect lands in the plaza.** Where a player is lives in the
  connection, not in the database (no migration in M4): a new connection,
  a reload or a reconnect joins the plaza, as for the study room
  (ADR 020).
- **The "Lessons" shortcut keeps working everywhere.** The catalog still
  starts any chapter or boss the M3 rules allow, from any room. Walking to
  a master or into the arena is the world's way in, not a new gate: the
  M3 rules (ADR 030, 031, 033) stay the only judge of lessons and fights,
  so nothing that works today is taken away and the world adds no second
  set of rules to keep in step.
- **Owner decisions** (M4 planning):
  - guests see the later islands on the dock panel, locked, with
    "Sign in" (the reason is `SignInToPlay`);
  - sailing to a track's islands switches the account's track (M4
    Task 8);
  - both JVM bosses are in one arena, fought in sequence (`next_boss`).
- **Protocol.** All additive (ADR 020's rule), version stays 2. An older
  client never sends `Sail`, so it never gets the new messages or a
  `Welcome` to an island; if it did, it could not decode them and would
  skip the frame. An older server answers `Sail` with `BadMessage` and
  keeps the connection, as the server does until Task 7.

## Consequences

- One pure function decides every place, for the server's judging and
  the client's locks alike; tests cover it with small outlines
  (`crates/shared/src/world.rs`).
- A new island gets its place in the world by adding its map to
  `map_of`; until then it is `NoMap` for everyone.
- Islands and arenas add rooms per plaza; Task 7 sizes them inside the
  plaza's cap.

## Alternatives that lost

- **A separate door kind per island** on the plaza's map: every new
  island would change the plaza map, and the dock panel would still need
  a list of targets.
- **Server-side master NPCs:** state, messages and tests for something
  that never decides anything.
- **Content ids in the maps:** couples maps to content versions, and
  risks quiz data in a file the client downloads.
- **Remembering where a player was across reconnects:** a migration and
  stale places after a deploy, for little gain; the dock is a short walk
  from the spawn.
