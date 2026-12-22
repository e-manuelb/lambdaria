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
and the protocol additions) and the server side (M4 Task 7, section
"The server side" below, with a dated note in ADR 020).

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
  skip the frame. An older server (before Task 7) answers `Sail` with
  `BadMessage` and keeps the connection.

## Consequences

- One pure function decides every place, for the server's judging and
  the client's locks alike; tests cover it with small outlines
  (`crates/shared/src/world.rs`).
- A new island gets its place in the world by adding its map to
  `map_of`; until then it is `NoMap` for everyone.
- Islands and arenas add rooms per plaza, inside the plaza's cap.

## The server side (M4 Task 7, 2026-12-09)

- **Rooms.** A plaza instance keeps its places in a
  `BTreeMap<Place, Interior>` next to its interiors
  (`crates/server/src/rooms.rs`). An island or arena room opens on the first
  entry (logged as a count, `opened a place`), speaks the plaza's
  language, counts in the plaza's cap and is dropped with the plaza
  (ADR 020). `RoomName.place` names the island; the chat's room key adds
  it (`island:java/jvm:pt:1`, `arena:java/jvm:en:2`), so a message said on
  an island reaches that island only.
- **Sailing, in three steps.** The connection (`crates/server/src/ws.rs`)
  takes a token from the movement bucket (over it: `SailRefused
  { SlowDown }`; a flood that goes on is closed with 1008, as for moves),
  then judges `to` with `world::may_enter` and the player's progress: an
  account's stored progress, read again (another tab may have finished a
  master), or a guest's from its receipts and this connection's chapters.
  Barred: `SailRefused { reason }`, nothing else. Then the room
  (`crates/server/src/room.rs`, `Command::Sail`) checks that the tile it has
  the player on is a sailing point's front tile and that the walk there is
  over (`STEP_EARLY_SLACK_MS`, as for doors); if not, `SailRefused
  { NotAtDock }` and `Corrected`. Accepted: `Left` in the old room, `Join`
  in the target at the island's spawn (or, sailing back, at the plaza's
  dock front tile), a fresh `Welcome`; the outbox moves with the player, as
  through a door.
- **A `Sail` to an arena** is answered `Error { BadMessage }` and changes
  nothing: an arena is entered only through its island's door, and no
  client offers it as a destination.
- **The arena door.** On an island, the connection judges `may_enter` for
  that island's arena before each `UseDoor` and passes the answer to the
  room with the command. The room reads it only when the door's link is
  the island's arena map: barred, `DoorRefused { reason }` and
  `Corrected`; open, the usual door transfer. The arena's way out leads
  back to the arena door's front tile on the same island. Which room a link
  leads to is asked from the room the player is in
  (`room::door_destination`), not from the map id alone, so one generic
  map (Task 17) can serve many islands.
- **What Task 7 can reach.** Only `java/jvm` has a map before Task 17, and
  it is the Java track's first island, so in production every other island
  is `NoMap` (that check comes before the guest rule), and `SignInToPlay`
  or `Locked` for an island show up only with content where the JVM is not
  first (the tests swap the Java fixtures' order to reach them).
- **Logs:** counts only, logged when a connection ends (`world counts`:
  sails, sail refusals by reason, arena doors kept shut by reason), and
  the number of places of a plaza when one opens or the plaza closes. No
  ids, no names, no places.
- **Tests** (`crates/server/tests/it/world.rs` and `tests/logs/world_logs.rs`) run the
  server on a fixture plaza with a dock (`tests/fixtures/plaza-dock.map`)
  through `Settings::maps`, the map set the rooms are built on. Production
  keeps the built-in set; the real plaza gets its boat in Task 10.

## Ruby takes Swift's slot (C9 Task 0, 2026-12-17)

- **What changed.** Swift left the launch on 2026-12-14 (it returns after
  v1). Ruby (C9) replaces it **in place**: `Track::Swift` became
  `Track::Ruby` in both `Track` enums (`crates/shared`), in the same, last,
  position of `Track::ALL`. The world map's archipelago that was Swift's
  (the Madeira shapes) is now Ruby's, painted in the approved Ruby biome
  (red sandstone and hot springs, spec 6.1; tint `#e0407e`, a new
  `Detail::Spring`, red cliffs and upland as optional per-biome colours
  that leave every other track's pixels as they were).
- **Why in place.** The client's baked world-map tables
  (`crates/client/src/render/worldmap_outlines.rs`: islands, islets,
  shallows, routes, banners) are keyed by a track's index in
  `Track::ALL`. Keeping the index means only the `Track` names in Swift's
  entries change: the shapes stay, and the map needs no new bake. The one
  thing the bake could not give is a third detail spot on the big island
  (the bake placed one per Swift detail, two; Ruby has three): it is kept
  as data in `worldmap.rs` (`island_spots`), at the place the reference's
  prototype puts it.
- **Swift after v1** comes back as a **new** variant with its own slot on
  the map and its own bake, not by taking a slot back.
- **Ids are never reused** (ADR 029): `ruby` is a new id, and `swift` stays
  reserved for Swift. Today `Track::from_id("swift")` is `None`; migration
  `0015_swift_track_cleared.sql` sets the stored track of any account that
  had picked `swift` to NULL, which every server reads as "no track".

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
