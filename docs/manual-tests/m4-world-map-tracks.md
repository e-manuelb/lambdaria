# M4 manual test: the world map, the islands and the tracks

**Purpose.** The checks of M4 (the dock, the world map, sailing, the islands
as places you walk on, masters standing on them, the boss arena, the minimap
and the generic island) that automated tests can't do: forged frames, two
accounts and a guest at once, real browsers, a phone, a real deploy and a
rollback. They are the plan's Review Focus 1-8
(`docs/superpowers/plans/m4-world-map-tracks.md`). Items 1-5 are Part A
(local); item 6 ("nothing that works breaks") and item 8 (size and speed)
are Part B (staging); item 7 (visual fidelity) is the Designer's, with the
screenshots listed at the end. QA runs this list at every M4 delivery.
An item passes only if every **Expected** line holds. Mark each `[ ]` with
`P` (pass) or `F` (fail, and a note), and list every failure in "Defects
found" (defects are listed, not fixed here).

```
Tested SHA: a42f22d (Part A, local; code = 033dd12); 033dd12d4ce56525885ec2d09785c99dbdb4d0d3 (Part B, staging, deploy-staging run 50639204069)
Staging URL: https://staging.lambdaria.dev (server https://api-staging.lambdaria.dev)
Tester: QA
Date: 2026-12-20
Release .wasm size (gzip -9): 766,781 B (CI reports 766,858 B; raw 1,963,417 B) (M3: 635,380 B; ceiling 1,048,576 B, ADR 037)
```

**Parts.** A: local, with the `dev-login` build, the dev database and the
real quiz (QA). B: staging, as a guest (QA). C: the owner's optional walk on
staging (the Tech Lead collects it; QA does not contact the owner).

**The multi-track rule (owner).** Every walk and arena flow below runs with
the **Java track (the JVM island)** and with **at least two other tracks that
have content**, on the generic island. In `content/` today the tracks with
masters are Rust, Kotlin, Python, JavaScript/TypeScript and Go; their first
islands are `rust/fundamentals`, `kotlin/kotlin-fundamentals`,
`python/python-fundamentals`, `js-ts/js-fundamentals` and
`go/go-fundamentals`. Pick two of them (QA: say which in the result) and
check with `ls content/<track>/*/island.toml` that they still have content
at the tested SHA. The core's `core/networking` is a third generic island
and is also worth one pass. Ruby has no content yet: it is checked on the
world map and the dock panel only (A8, B8).

See also [`m3-lessons.md`](m3-lessons.md), [`m2-accounts-chat.md`](m2-accounts-chat.md),
[`m1-6-top-down.md`](m1-6-top-down.md) and [`m1-presence.md`](m1-presence.md):
their parts A and B are rerun in B7. The map grammar and the generic island
are in [`../maps.md`](../maps.md).
See also [`m4-5-build-mode.md`](m4-5-build-mode.md), the checks of build mode (M4.5).

Names used below. A place is written on the wire as `"plaza"`,
`{"island":"java/jvm"}` or `{"arena":"java/jvm"}`. A sail is refused with
`sail_refused` and a reason: `{"locked":{...}}`, `"sign_in_to_play"`,
`"no_map"`, `"unknown_island"`, `"not_at_dock"` or `"slow_down"`
(`SailRefusal` in `crates/shared/src/protocol.rs`). The arena door is
refused with `door_refused` and a `Barred` reason (the same names, without
the last two). Island keys are `<track>/<island>`; the track is the folder
under `content/`, except that `js-ts` is `js-ts`.

---

## A. Local

### A0. Setup

Follow the setup of [`m3-lessons.md`](m3-lessons.md) (A0), which reuses
that of [`m2-accounts-chat.md`](m2-accounts-chat.md) (A0): the dev
database, `trunk serve`, **Alice** and **Bob** as two dev accounts in two
browser profiles, a **Guest** in a third, and the real content and the real
quiz imported (`cargo run -p lambdaria-server -- import --content content --quiz ../lambdaria-quiz`).
Start the server with `--features dev-login` and keep its log in
`/tmp/lambdaria-m4-server.log`. Pick PT for Alice and EN for Bob in the
first-login screen, so both languages get used (each language has its own
plazas, so Alice and Bob are never in the same plaza: for the checks that
need two people in one plaza, make Bob's browser use Portuguese too).

Table names used below: `accounts`, `progress_chapters`, `boss_victories`,
`messages`.

- [ ] **A0.1** `curl -s http://127.0.0.1:8080/health` answers `"content":"ok"`
  and `"protocol":2`. The plaza has a boat on the pier (a boat with a port
  sign, beside the water), and a Guest who walks to it sees the hint "Click
  the boat to travel" (phone: "Tap the boat to travel"). — PARTIAL: the phone text "Tap the boat to travel" was not run (the window cannot be resized with the tools); the rest was seen

**The raw WebSocket (for A1, A2, A5).** The game offers no way to send a
forged frame, so QA uses the browser devtools console on a page of the
client (`http://127.0.0.1:8081`, so the `Origin` check passes). Frames are
`{"v":2,"msg":{...}}` with `"type"` in snake case (`ClientMsg` in
`crates/shared/src/protocol.rs`).

```js
// A guest: no cookie in this profile. For Alice, open the console in her
// profile after signing in; the cookie goes with the socket. Close her game
// tab first: one connection per account, a second one replaces the first
// (ADR 039).
const log = [];
const ws = new WebSocket("ws://127.0.0.1:8080/ws?lang=pt");
ws.onmessage = (e) => { const m = JSON.parse(e.data).msg; log.push(m); console.log(JSON.stringify(m)); };
ws.onclose = (e) => console.log("closed", e.code, e.reason);
const send = (msg) => ws.send(JSON.stringify({ v: 2, msg }));
```

Useful frames. Walk: `send({type:"move_to", to:{x:20,y:36}})` (the tile in
front of the plaza's boat; a `walk` frame comes back and the walk takes a few
seconds: wait for it to finish). Sail:
`send({type:"sail", to:{island:"java/jvm"}})`. Door:
`send({type:"use_door"})`. `websocat` works too:
`websocat -H 'Origin: http://127.0.0.1:8081' 'ws://127.0.0.1:8080/ws?lang=pt'`
(paste the whole `{"v":2,"msg":...}` line). A refusal changed nothing when:
no `welcome` frame arrives, and a `corrected` frame, if there is one, gives
the position you were on.

Island ids and the masters of the first JVM boss come from the outline:
`curl -s 'http://127.0.0.1:8080/content/outline?lang=en'`. Each master has a
`required_chapters`. **The test path for "masters done"** (the same as
M3 A4.2): in `psql`, for an account id from `select id from accounts;`,

```sql
insert into progress_chapters (account_id, master_id, required_done)
values (<id>, '<master id>', <required_chapters>)
on conflict (account_id, master_id) do update set required_done = excluded.required_done;
-- and, to open the next island: insert into boss_victories (account_id, boss_id) values (<id>, '<boss id>');
```

For a guest there is no such path (a receipt carries a server MAC, A6 of
M3): a guest plays the chapters.

### A1. The server is the judge (Review Focus 1)

Each frame below is sent through the raw socket. **Expected:** each is
refused with the reason named, and changes nothing (no `welcome`, the
position the same; for accounts, `progress_chapters` the same before and
after).

1. **Away from the dock.** As Guest, just after joining (you stand on the
   spawn, not at the boat), send `sail` to `{"island":"java/jvm"}`.
   Reason: `not_at_dock`, followed by a `corrected` frame with your tile.
   - [x] A1.1
2. **Mid-walk.** Walk to the boat's front tile (20,36) and, at once, before
   the walk ends, send the `sail` again. Then walk to another tile and
   `sail` while that walk is going. Reason: `not_at_dock` both times, with
   `corrected`. After the walk to (20,36) is over, the same `sail` is
   accepted (a `welcome` for the island).
   - [x] A1.2
3. **To a locked island.** As Alice (fresh account, no progress) at the
   boat, `sail` to `{"island":"java/spring"}`. Reason:
   `{"locked":{"bosses":[...]}}` naming the JVM island's two bosses (the
   Java track's island 2 opens when island 1's bosses are beaten).
   Repeat for `{"island":"rust/ownership"}` (island 2 of the Rust track):
   `locked`. The dock panel shows the same island with "Beat the boss of ..."
   ("Derrote o chefe de ...").
   - [x] A1.3
4. **A guest to a second island.** As Guest at the boat, `sail` to
   `{"island":"java/spring"}`, to `{"island":"rust/ownership"}` and to
   `{"island":"core/algorithms"}`. Reason: `sign_in_to_play` each time.
   The first island of each track and of the core is accepted
   (`core/networking`, `java/jvm`, `rust/fundamentals`, and so on; they
   are the ones `guest_may_play` allows).
   - [x] A1.4
5. **To an unknown island.** At the boat, `sail` to
   `{"island":"java/atlantis"}` (a valid key that is not in the outline).
   Reason: `unknown_island`. A key the format does not allow (for example
   `{"island":"nope"}`) is not a sail at all: the server answers `error`
   with `bad_message`.
   - [x] A1.5
6. **To an arena by boat.** At the boat, `sail` to
   `{"arena":"java/jvm"}`. Answer: `error`, code `bad_message`, and you
   stay in the plaza (the arena is behind its island's door, never a boat
   trip). The same for `{"arena":"java/spring"}` as Guest: a guest never
   reaches a second island's arena.
   - [x] A1.6
7. **The arena door with masters missing.** As Alice (fresh account), sail
   to `java/jvm`, walk to the arena door's tile (23,8) and `use_door`.
   Answer: `door_refused` with `{"locked":{"masters":[...]}}` listing the
   masters the first boss needs, then `corrected` with the door's tile. In
   the game, the door's plate says how many masters are left ("N masters
   left before you can face this boss" / "Faltam N mestres ..."), and a click
   on the door does not open it. With the test path, mark all of those
   masters done and `use_door` again: you enter the arena (`welcome` with
   `"key":"room-arena"`).
   - [x] A1.7 — PASS; see D1 for the masters list in the door plate
8. **A guest at a second island's arena.** A guest cannot get to a second
   island (A1.4), so its arena has no door to stand at, and a boat to it is
   a `bad_message` (A1.6). **Expected:** as Guest, the only arena that ever
   answers with a `welcome` is the one of a first island, and only with its
   masters done. On a first island (JVM, a generic island) a `use_door` with
   masters missing is refused as in A1.7.
   - [ ] A1.8 — PARTIAL: a guest opening an arena with masters done was not run
9. **A flood of `Sail`.** As Guest, from the console, 30 frames in a row:
   `for (let i = 0; i < 30; i++) send({type:"sail", to:{island:"java/jvm"}})`.
   The first ones get `not_at_dock` (with `corrected`), then the rest get
   `slow_down`; the socket stays open. Then keep flooding:
   `const t = setInterval(() => send({type:"sail", to:{island:"java/jvm"}}), 20)`
   (50 frames a second). After about 5 s the server closes the socket with
   code `1008` and reason "rate limit" (`over_limit_close_after` in
   `Settings`, `crates/server/src/lib.rs`; `RateLimit` in
   `crates/server/src/limit.rs`). `clearInterval(t)` after the close. Sails
   share the movement bucket (10 a second), so a flood of `move_to` frames
   does the same.
   - [x] A1.9
10. **The log keeps counts only.** After A1,
    `grep "world counts" /tmp/lambdaria-m4-server.log` shows lines with
    `sails`, `sail_not_at_dock`, `sail_sign_in_to_play`, `sail_locked`,
    `sail_unknown_island`, `sail_slow_down`, `door_locked` and so on, as
    numbers. **Expected:** no island key, master id or account id in them.
    - [x] A1.10

### A2. Places and rooms (Review Focus 2)

1. **Plaza 1 sails to Plaza 1's island.** Alice and Bob (both PT, plaza 1)
   walk to the boat and sail to the JVM island. **Expected:** the `welcome`
   frame has `"key":"room-island"`, `"n":1`, `"lang":"pt"` and
   `"place":"java/jvm"`; they see each other on the island and the minimap
   names it "Ilha <the island's name>" (Fluent key `place-island`). A third browser as Guest
   (PT) that stays in the plaza does not see them.
   - [x] A2.1
2. **Plaza 2 has its own island.** With the shrunk cap below, a third
   player in Plaza 2 sails to the JVM island: **Expected:** `"n":2`; Alice
   and Bob (in island 1) do not see that player.
   - [x] A2.2
3. **Islands and arenas count in the plaza's cap.** There is no environment
   variable for the cap: `Settings::default().plaza_cap` (50,
   `crates/server/src/lib.rs`) is the only knob, and the integration test
   `places_count_in_plaza_cap` (`crates/server/tests/it/world.rs`) uses a
   `Settings` with `plaza_cap: 2`. Run it:
   `cargo test -p lambdaria-server --test it world::places_count_in_plaza_cap`
   (it needs `DATABASE_URL`). By hand, QA changes the line `plaza_cap: 50,`
   in `Settings::default()` to `plaza_cap: 2,`, in a scratch copy, **never
   committed**, and restarts the server: guest 1 and guest 2 join Plaza 1;
   guest 1 sails to the island; a third guest then lands in "Plaza 2"
   (the log says `opened a plaza lang="pt" plaza=2`), because Plaza 1 holds
   one guest on its square and one on its island. Then guest 2 goes through
   the arena door (A4) and the count stays 2. Put the line back to 50.
   - [x] A2.3
4. **Sailing back lands at the plaza's dock.** From the island's boat
   (tile 24,33), open the panel, pick the plaza and "Set sail" (PT:
   "Zarpar"). **Expected:** you land on the plaza's pier, in front of the
   boat, not on the spawn; Alice and Bob see each other again.
   - [x] A2.4
5. **A reconnect lands in the plaza.** On the island, reload the page.
   **Expected:** you are in the plaza (any room the player was in is gone;
   ADR 020). A reload during the crossing: the same. Kill the server and
   start it again while Alice is on the island: she comes back to the plaza.
   - [ ] A2.5 — PARTIAL: a reload during the crossing was not run; reload and server restart return to the plaza
6. **Chat on an island stays on the island.** Alice is on the JVM island,
   Bob in the plaza (both PT, plaza 1). Alice says "ilha-ok"; Bob says
   "praca-ok". **Expected:** Alice sees only "ilha-ok" (and her own), Bob
   only "praca-ok". `select room, text from messages order by id desc limit 2;`
   shows the rooms `island:java/jvm:pt:1` and `plaza:pt:1`. Then both on the
   island: both see both. In the arena the room key is
   `arena:java/jvm:pt:1`.
   - [x] A2.6
7. **Old tabs.** Open the game in a tab, restart the server with the new
   build, and keep playing in that tab without a reload. **Expected:**
   it reconnects to the plaza and walks as before (protocol 2 only
   added messages).
   - [x] A2.7

### A3. Walking to lessons (Review Focus 3)

Run the flow once for **Java (JVM island)** and once for each of the **two
other tracks** you picked (the generic island, tinted by its track). Each
time, once as Guest and once as Alice, in PT and in EN (four runs per
track is the most; QA may split them: say which in the result). Desktop
first, one pass on a phone (390x844, touch).

**Flow.** Plaza, then the pier; click or tap the boat (or walk onto its front
tile); the dock panel opens; choose the track's archipelago or the core
("Your track" tab for the account's own, "Other tracks" for the rest); pick
the first island; "Set sail" (PT: "Zarpar"); the crossing (about 4 s, the
band "Heading to ..." / "Rumo a ..."); the arrival band with the island's
name and track; walk to a master (click it: the character walks to the
tile in front, then the master dialogue opens); play a chapter from the
dialogue to its end.

- [x] **A3.1 Java.** **Expected:** every step above works; the master has a
  yellow "!" and a gold name tag; after the chapter, a green check; the
  progress shows the chapter in the catalog.
  - PASS: full flow, "!" and gold tag, chapter saved (Java, PT, account).
- [ ] **A3.2 Track 2: Rust.** **Expected:** as A3.1, on the generic island
  (29 master spots; the island's masters stand in content order from the
  dock up).
  - PARTIAL: Rust, EN, guest: dialogue and chapter 1 played, the check was not reached.
- [ ] **A3.3 Track 3: Kotlin.** **Expected:** as A3.1. One of the two other
  tracks is also played as an account that has the other one as its
  track (see A6).
  - PARTIAL: Kotlin, PT, account: flow works and masters set by SQL show green checks. Python and JS/TS were not walked in a browser.
- [x] **A3.4 The core.** `core/networking` as Guest: the same flow;
  `harbor-timeout` is fought from its arena in A4.
  - PASS: `core/networking`, EN, guest: 12 chapters, 3 masters, green check.
- [ ] **A3.5 The "Lessons" button opens everything.** On the plaza, on an
  island and in the arena, the "Lessons" button ("Lições" in PT) opens the
  catalog; from it a guest starts a chapter of any island they may play,
  and an account starts a boss from the catalog, wherever they stand
  (M3's rules; the server did not change them). Locked entries stay locked
  with their reason.
  - PARTIAL: "Lessons" opens the catalog on the plaza and in the arena, and on the island only with the dialogue open.
- [ ] **A3.6 The crossing.** The sea runs for about 4 s (`CROSSING_MS`, 4000
  ms, `crates/client/src/crossing.rs`), you cannot skip it, and the island
  appears only when it ends. With `prefers-reduced-motion` on, the boat
  stands still and the time is the same. A refused sail during the crossing
  ends it and the panel opens again with the reason (A1.3 from the game: the
  locked pick's "Set sail" is disabled with "Pick an open island" /
  "Escolha uma ilha aberta"; use A1's console to force one).
  - PARTIAL: crossing about 4 s, no skip, "Pick an open island" disabled. NOT RUN: reduced motion.
- [ ] **A3.7 Masters and names.** Names never sit under the HUD; a master
  with a review due shows the blue "?" (shorten the review day with
  `LAMBDARIA_REVIEW_DAY_SECS=10`, as in M3 A5); the keyboard works: stand on
  the tile in front of a master and press Enter. A click on empty ground
  while walking to a master cancels the dialogue.
  - PARTIAL: a click on empty ground cancels the dialogue; Enter opens it. NOT RUN: the blue "?" (not seen after SQL-marked masters).
- [ ] **A3.8 The minimap.** On the plaza, in the study room, on an island
  and in an arena, the panel at the top right draws the ground around you
  (about 31 × 24 tiles) and follows you; at the edge of the map it stops, and
  a small room stands in the middle. You are the amber dot with a white edge,
  the others are teal, a master is a gold "!" (a green tick when done), and
  the doors and the boat are there. Under it is the name of the place ("Lambda
  Plaza", "Rust Academy", "JVM Island", "Arena · JVM Island"). At night
  (`?hour=22`, debug build) it is darker and the windows and lamps are lit.
  The X, "Hide map", leaves only a map button in the corner; that one, "Show
  map", brings it back, and Tab, Enter and Space do both. On a phone, and in
  a computer window too small to show notices beside or under the map (700 ×
  480; it is open at 1000 × 800), the map starts hidden. On a phone the corner
  button opens and hides it.
  - PARTIAL: minimap on the plaza, island and arena (the arena name wraps to two lines). NOT RUN: minimap size on a phone.
- [ ] **A3.9 The whole map.** "expand" ("ampliar") under the minimap opens
  the place you are in, whole, over a veil: the title is "Map: " with the
  whole name of the place, however long, and the legend names the marks that
  are on this map ("You" and "Other people" always). Every tile is a square of
  whole pixels. The dots move while it is open. Tap a door and open the map
  before you get there: the map, its title and its legend change with the room.
  Esc, the X and a tap beside the dialog close it. Closed from the keyboard,
  "expand" has the focus again, with its outline; closed with the mouse or a
  finger, it has not, and Enter opens the chat. Tab and Shift+Tab stay on the X,
  also after a click on the text of a notice over the map, and then Enter and
  Space press nothing behind it. The notice's own button works with the mouse.
  The arrows, WASD, L and a tap on the map do nothing in the world, and a key
  held while it opens stops the walk.
  Run it on the plaza, in the study room, on the JVM island, its arena and the
  islands of two other tracks, with the keyboard and by touch, at 1000 × 800,
  390 × 844, 360 × 800, 320 × 568 and 844 × 390 (there the dialog may scroll),
  in both languages, by day and at night.
  On a phone, sail to an island with the minimap open: while the band with the
  island's name is shown, the map and its corner button are both hidden, and
  come back together.

### A4. The arena (Review Focus 4)

On the JVM island and on the generic islands of the two other tracks (and
`core/networking`).

1. **The door says what is missing and stays shut.** As Alice with no
   progress, walk to the arena door. **Expected:** the plate says how many
   masters are left; walking onto the door does not open it;
   a `door_refused` from the server (A1.7) shows as a notice in the
   player's language.
   - [ ] A4.1 (Java) / [ ] A4.2 (track 2) / [ ] A4.3 (track 3) — see D1 (plate count); protocol side PASS for Java, Rust, Kotlin, Python and core; plate seen in the browser for Java
2. **Open.** Mark the listed masters done (the test path of A0, or play the
   chapters) and walk to the door again. **Expected:** the plate reads
   "Enter the arena" ("Entrar na arena"), Alice walks in and stands
   inside, on stone, with banners and braziers, and the island's first boss
   stands on the dais with the hint "Step on the mark to face the boss"
   ("Pise na marca para enfrentar o chefe").
   - [ ] A4.4 (Java) / [ ] A4.5 (track 2) / [ ] A4.6 (track 3) — PARTIAL: browser PASS for Java, Kotlin and core guest (plate, "Enter the arena", boss on the dais); not run: Rust arena
3. **The mark starts the next boss.** Step on the floor mark (or click it).
   **Expected:** the existing battle screen opens for the first boss that is
   not beaten (JVM: `jvm-golem`); "Back" returns to the arena; after the
   win the dais shows the next boss (`jvm-null-pointer`), the sign says
   "Boss 2 of 2" ("Chefe 2 de 2"), and a win over the last one leaves it on
   the dais with "Step on the mark to fight again".
   - [ ] A4.7 (Java) / [ ] A4.8 (track 2) / [ ] A4.9 (track 3) — PARTIAL: battle from the mark in the browser for Java, Kotlin and core guest; NOT RUN: "Boss 2 of 2" and a full fight in the browser, Rust arena
4. **A guest too.** As Guest on a first island: finish its masters by
   playing the chapters, enter the arena, fight the first boss from the mark.
   **Expected:** works as for an account; the win is kept in the browser.
   - [x] A4.10 — PASS: guest win kept in the browser, with "Sign in to open Algorithms"
5. **`IslandOpened` and the panel without a reload.** Alice beats every boss
   of the island (the second JVM boss, with the test path for the first if
   QA wants). Keep the dock panel (or a capture of the socket) in view.
   **Expected:** an `island_opened` frame with `"island":"java/spring"`
   arrives after the `progress` frame, the "Island open: ..." notice shows
   in the battle screen, and, after leaving the arena and opening the dock
   panel, Spring shows as open ("Quick return" is only for visited islands)
   and "Set sail" to it is accepted, with no reload. A re-fought boss sends
   no new `island_opened`. A guest's win sends it too, but the catalog says
   "Sign in to play this island." for it.
   - [ ] A4.11 — PARTIAL: protocol side PASS (`island_opened` after `progress`, none on a re-fight); the panel without a reload was not reported
6. **The arena's way out.** The arena's exit puts you on the island at the
   door's front tile (23,9 on the JVM island), not at the boat.
   - [x] A4.12 — PASS: exit lands on (23,9) on the JVM island

### A5. No answer leaks (Review Focus 5)

1. **A fight started from the arena, captured.** With the raw socket (A0)
   or devtools > Network > WS > Messages, as Alice with the arena open (A4):
   walk to the mark, play a whole `jvm-golem` fight to the end, wrong and
   right answers both, and save every frame the client receives. Build
   `/tmp/quiz-strings.txt` as in M3 A1 (every `why`, `hint`, option text
   and trap code line of `../lambdaria-quiz`).
   **Expected:** `boss_started` carries the boss's lines and nothing of an
   answer; each `boss_turn` carries the question and the options; the right
   technique (or option) is only in the `boss_result` of the answer it
   belongs to (`boss_over` and `boss_coffee` hold none); no frame before an answer holds an answer.
   - [x] A5.1 — `boss_coffee` not exercised
2. **Maps and world data hold nothing from the quiz.**
   `grep -rFf /tmp/quiz-strings.txt crates/shared/maps` prints nothing; the
   frames of A2 and A3 (`welcome`, `sail_refused`, `door_refused`,
   `island_opened`) hold island keys, master ids and boss ids only. Boss
   ids are public (they are in the outline), and no map has one.
   **Expected:** no match.
   - [x] A5.2
3. **The M3 capture still holds from the arena.** The same capture as A5.1
   from the catalog (not the arena) gives the same kind of frames.
   - [x] A5.3
4. **The server log.** `grep -Ff /tmp/quiz-strings.txt /tmp/lambdaria-m4-server.log`
   prints nothing.
   - [x] A5.4

### A6. Sailing sets the account's track (Task 8)

- [x] **A6.1** Alice (track Java, from the first-login screen: `select id, track from accounts;`).
  She sails to `rust/fundamentals`. **Expected:** `select id, track from accounts;`
  shows `rust` for her row; a core chapter with code variants now shows
  the Rust variant (the next chapter started, not one already open); the
  dock's "Your track" tab follows.
- [x] **A6.2** Alice sails to `core/networking`. **Expected:** the track
  stays `rust`. A refused sail (a locked island) changes it neither.
- [x] **A6.3** A guest sails to an island and back. **Expected:** nothing is
  stored on the server (`select count(*) from accounts;` is the same).
  The browser's `localStorage` key `lambdaria.visited.v1` lists the islands
  visited (display only: delete it and the panel only loses "Quick
  return"). — PASS (the `localStorage` key was not tested)

### A7. Other checks of the local build

- [ ] **A7.1** Alice, Bob and Guest play at the same time in PT and EN on
  different islands; no chapter, answer or boss state of one shows up for
  another; one connection per account holds (ADR 039). — PARTIAL: one browser profile only (guest, then account, `localStorage` cleared between), no leak seen; two accounts at once NOT RUN
- [ ] **A7.2** A guest who signed in after playing: the receipts of A6 of M3
  still merge, and the dock panel of the signed-in tab updates without a
  reload (the progress push after a claim). — NOT RUN
- [x] **A7.3** Deleting Alice's account (profile, Your data, delete) while she is
  on an island sends her out (the connection closes); Bob's rows are
  untouched. — PASS: account delete closes the socket `1000 "account deleted"`, Bob untouched

### A8. The world map, the generic island and the Ruby slot

- [ ] **A8.1** In the dock panel, "See the whole map" ("Ver o mapa inteiro")
  opens the world map: the core in the middle, one archipelago per track;
  "You are here" (the small boat) follows the place you sail from; visited
  islands have a flag; one padlock per archipelago; islands further on are
  faded ("Further on"); planned islands are dotted ("Coming soon"); the
  labels never overlap; the map credit "© OpenStreetMap contributors" shows
  with it. Desktop and phone, PT and EN. — PARTIAL: world map, EN, desktop, guest: legend, labels without overlap, OpenStreetMap credit. NOT RUN: PT and phone locally
- [ ] **A8.2** Ruby holds the last slot (the one Swift had; ADR 040, "Ruby
  takes Swift's slot", PR #274): its archipelago shows only on the world
  map, dashed, as planned. A track with no islands (Ruby, today) is **not**
  in the dock panel's "Other tracks" list, since there is nowhere to sail
  to, so "Set sail" is never offered for it. The word "Swift" shows nowhere in the game. — FAILED: see D2 (Ruby shows on the map as a dotted slot but not in "Other tracks"); the word "Swift" is nowhere in the game
- [ ] **A8.3** The generic island: sail to the first island of each of
  your two other tracks and to `core/networking`. **Expected:** the same
  layout in each, tinted by the track's biome (no language logos); a
  master for every spot in content order (the island with more masters than
  spots keeps the extra ones in the catalog only, and the browser console
  warns with the island's key); two generic islands never share players
  (Alice on `rust/fundamentals`, Bob on `kotlin/kotlin-fundamentals`: they do
  not see each other). — PARTIAL: Rust, Kotlin and core share the layout and are tinted by track. NOT RUN: two players on different generic islands

Local result summary: see "Results of the run" below. Tracks used: Java (JVM island) plus Rust, Kotlin and Python by forged WebSocket (A1, A2, A4 protocol, A5, A6); in the browser Java (PT, account), Rust (EN, guest), Kotlin (PT, account, masters set by SQL) and `core/networking` (EN, guest). Python and JS/TS were not walked in a browser.

---

## B. Staging

Client `https://staging.lambdaria.dev`, server
`https://api-staging.lambdaria.dev`. QA tests as a guest only (there is no
dev login on staging). The guest plays in PT and in EN
(`?lang=pt`, `?lang=en`), tick the 16+ box and "Play as guest".

1. **Deploy and health.** Find the green `deploy-staging` run
   (`gh run list --workflow deploy-staging.yml --branch main --json headSha,status,conclusion,databaseId --limit 5`).
   Record the deployed SHA from the `SHA:` line of that run's log, not from
   the run's label. The SHA must include `033dd12`
   (`git merge-base --is-ancestor 033dd12 <SHA> && echo yes`).
   `curl -s https://api-staging.lambdaria.dev/health` **Expected:**
   `"content":"ok"`, `"protocol":2` and the version.
   - [ ] B1  Deployed SHA: 033dd12d4ce56525885ec2d09785c99dbdb4d0d3 (run 50639204069) / version: 0.1.0 (content_version 66, `"content":"ok"`, `"protocol":2`). An earlier run, 50637379821, only checked a stale commit and skipped all deploy jobs.
2. **The full walk, Java.** As a guest, in each language: plaza, the boat,
   the panel (Java archipelago), the crossing, the JVM island, a master and
   a chapter, then the arena: **locked** first (the plate says how many
   masters are left), then **open** after the guest has played the required
   chapters of the masters the door lists (a guest cannot use the SQL test
   path on staging: the guest plays them; QA notes how many chapters
   it took), the boss from the mark (`jvm-golem`), "Back", then the panel
   from the island's boat back to the plaza.
   **Expected:** every step works; the plaza's pier is where you land;
   nothing is refused except as A1.
   - [x] B2  PT / [ ] B2  EN — PT PASS (plaza, boat, panel, crossing, JVM island, masters and chapters, arena shut then open, battle from the mark, boat back to the pier); EN PARTIAL (panel, crossing and arrival only). The guest played about 83 to 84 chapters in all (50 Java, 16 core/networking, 16 Rust, plus 1 Kotlin).
3. **The same with two other tracks.** The two tracks picked for the
   multi-track rule, the first island of each, on the generic island, then
   its arena (locked, then open after its masters) and its first boss from
   the mark. Then `core/networking` and `harbor-timeout` the same way.
   - [ ] B3  Track 2: Rust (fundamentals) / Track 3: not walked (Kotlin, Python and JS/TS were not walked on staging) / core: networking — PARTIAL: core/networking and Rust fundamentals, 4 of 4 masters, 16 chapters each, door open, first boss from the mark (`harbor-timeout`, `rust-compiler-gate`)
4. **The world map, the generic island and the Ruby slot.** Check A8.1 to
   A8.3 on staging, on a desktop and a phone, PT and EN. **Expected:** as
   local; Ruby holds the last slot as a planned archipelago.
   - [ ] B4 — PARTIAL: world map PT and EN, panel and full map at 390 and 360 wide (width only, iframe); Ruby is a dotted planned slot, no "Swift"; Ruby missing from "Other tracks": D2
5. **Spring refused with "Sign in".** As a guest, open the panel: the Java
   archipelago's second island shows "Sign in with GitHub" (PT: "Entre com
   GitHub"), and "Set sail" is disabled with "Pick an open island" (PT:
   "Escolha uma ilha aberta"). Every island beyond the first of each track
   says the same. In the catalog the same island has a padlock and, once
   chosen, says "Sign in to play this island". **Expected:** nothing is ever accepted for a guest beyond
   the first islands.
   - [x] B5 — PASS in PT and EN; the exact EN catalog sentence was not checked (PT: "Entre para jogar esta ilha.")
6. **The "Lessons" button still opens everything.** On the plaza, on an
   island and in the arena, "Lessons" / "Lições" opens the catalog; a chapter
   of a first island and a boss from the catalog start from where you stand.
   - [x] B6
7. **M1, M1.6, M2 and M3 still pass.** Run parts A and B of
   [`m1-presence.md`](m1-presence.md),
   [`m1-6-top-down.md`](m1-6-top-down.md),
   [`m2-accounts-chat.md`](m2-accounts-chat.md) and
   [`m3-lessons.md`](m3-lessons.md), as far as staging and a guest allow
   (the NOT-RUN parts of M3's B7 stay NOT-RUN with their reason). A tab left
   open across a deploy keeps working in the plaza.
   **Expected:** every item passes that passed before; name the ones not
   run.
   - [ ] B7  M1: NOT RUN (items needing two browsers, touch or closing the tab) / M1.6: only walking, water and obstacles, repeated crossings, `/health` / M2: NOT RUN (chat, duels, accounts) / M3: NOT RUN (B7). A tab left open across a deploy: NOT RUN. PARTIAL: only what a guest on staging allows.
8. **Release `.wasm` size.** From the repository root at the tested SHA:
   `cd crates/client && trunk build --release && gzip -9 -c dist/*.wasm | wc -c`
   (CI's "Report .wasm size" step in `.github/workflows/ci.yml` uses
   `dist/*.wasm`). **Expected:** at most the **1,048,576 B ceiling (ADR 037,
   `docs/adr/037-client-wasm-size-ceiling.md`)**. Record the number and the
   growth over M3's **635,380 B**; a growth of more than 30 KB must have been
   explained in the PRs.
   - [x] B8  Size: 766,781 B (73.1% of 1,048,576 B; +131,401 B (+20.7%) over 635,380 B). The PRs' explanation of growth over 30 KB was not checked.
9. **Time to the island's first frame, on a phone.** Use an emulated
   mid-range phone: Chrome devtools device mode at 390x844, touch, DPR 3,
   CPU throttling 4x, network "Fast 4G" (QA: or a real phone with a screen
   recording). Measure from the tap on "Set sail" (PT: "Zarpar") to the
   first frame that shows the island's ground (not the sea): in the
   Performance panel, record from just before the tap and read the time
   between the click event and the first frame with the island, or with a
   screen recording read the frame numbers. Do it for the JVM island and a
   generic island, three times each, the first time with the cache cleared
   and the other two warm. **Expected:** the island appears when the
   crossing ends, not later: the time is about the crossing's 4,000 ms
   (`CROSSING_MS`) and the first frame of the island follows the end of the
   crossing within one second. Record every number; flag any first frame
   later than 5,000 ms after the tap.
   - [ ] B9  JVM: 4,271 / 4,308 / 4,304 ms; generic (Core Networking): 4,668 / 4,309 ms, Rust: 4,638 ms — PARTIAL: none above 5,000 ms; no CPU or network throttle, no DPR 3, width-only phone, first run without a cleared cache. The time is the crossing's 4 s plus under one second.
10. **Rollback rehearsal.** This re-runs existing green runs only; it never
    deploys new code by hand. Pick the previous green `deploy-staging` run
    (P), one from M4 Task 10 on (the run that put the boat on the plaza, so the
    sail can be tried), and not from before M3 Task 8 (see "Rollback" in
    `docs/deploy.md`: an older run has no `import` step), and the latest
    green run (L).
    1. `gh run rerun <P id>`; wait until it is green.
    2. `curl -s https://api-staging.lambdaria.dev/health`: it shows
       `"content"` `ok` or `lessons-only`. Its `version` is the constant
       `0.1.0` (the crate version), so it can't tell two deploys apart;
       verify the deploy by the SHA in the workflow run log and by the hash
       of the served client `.wasm` file name. Open the plaza as a guest,
       walk to the pier and open one lesson (the content route is enough),
       and, if P has the dock, sail to the JVM island and back.
    3. `gh run rerun <L id>`; wait until it is green.
    4. The L run log shows L's SHA again, the served `.wasm` is L's again,
       the plaza loads, the lesson opens and the sail works.
    - [ ] B10  P: run 50634472043 @ fe73b60 / L: run 50639204069 @ 033dd12 / result: PARTIAL, see D3. P re-run (attempt 2) green but all deploy jobs skipped (D3), so staging did not change; health ok and `.wasm` `lambdaria-client-5d7a185bea80ffea_bg.wasm` unchanged. L re-run (attempt 2) green, all jobs success, log shows 033dd12 again, plaza 200, `/health` ok, same `.wasm` hash (the build is reproducible). Lesson and sail after the re-run of L were not repeated by hand.

Staging result summary: see "Results of the run" below. Guest only, deployed commit 033dd12.

---

## C. Owner (optional, 5 minutes)

On staging, walk from the plaza to the JVM island by boat, talk to a master
and enter the arena (it stays shut until the masters are done: seeing the
door's message is enough). The owner tells the Tech Lead "mapa ok" or what
went wrong; the Tech Lead records it here. QA does not contact the owner.
M4 can close without it.

- [ ] C1 Owner: ok / problem: ______________________ — owner's check, not covered by the QA run

---

## Designer screenshots

Taken on staging, at the tested SHA: desktop 1000x800 and phones 390x844 and
360x800, day and night where the screen shows it, in PT and EN. Saved under
`~/OpenBot/Shared/lambdaria-design/` and a subset attached to the PR as
`docs/images/m4/...`, with a list of file, screen, state and SHA (see
[`docs/images/m4/`](../images/m4/)).

- [ ] The dock in the plaza (the boat, the port sign, the hint). — not covered
- [ ] The destination panel: an open island, a locked one, the guest's — not covered
  "Sign in with GitHub", "Other tracks", "Quick return".
- [ ] The world map, with the Ruby slot, in the panel and full screen. — not covered
- [ ] The crossing (the band "Heading to ..."). — not covered
- [ ] The arrival band on the JVM island. — not covered
- [ ] The JVM island, day and night. — not covered
- [ ] A master with the "!" and the gold tag, and the master dialogue. — not covered
- [ ] A master with the green check. — not covered
- [ ] The arena door shut ("N masters left") and open ("Enter the arena"). — not covered
- [ ] The arena (day and night) and the boss on the dais. — not covered
- [ ] The battle opened from the mark. — not covered
- [ ] The minimap on the plaza, the island and the arena. — not covered
- [ ] A generic island and its arena of another track (Rust fundamentals,
  and Networking), tinted. — not covered

Screenshots for the Designer are in `~/OpenBot/Shared/lambdaria-design/pr277-staging-shots/` (32 PNGs and `LEIA.md` with file, screen, state and SHA). Missing: crossing and arrival bands, night shots, EN arena, most 390 and 360 sizes, Kotlin, Python and JS/TS. They were taken at 033dd12 on staging with the viewport simulated by width only.

---

## Defects found

Listed, not fixed here.

- **D1 (door plate, A1.7 / A4.1; seen locally and on staging).** On the JVM island the plate says "Faltam 14 mestres" / "14 masters left", but the door opens once the first boss's masters are done (7 locally, `jvm-golem`). `enter_arena` in `crates/shared/src/world.rs:208-219` lists the missing masters of **every** boss of the island; the door itself opens as soon as **any** boss can be fought (`world.rs:202-207`). The checklist (A1.7) says the list is the masters "the first boss needs". Repro: new account or guest, sail to `java/jvm`, walk to the arena door (23,8); `use_door` over the socket returns `door_refused` with 14 masters. Expected: only the masters the first fightable boss needs (or the doc corrected, if all-boss counting is intended; the plate then still promises more than the door asks).
- **D2 (Ruby missing from "Other tracks", A8.2 / B4).** The dock panel's "Other tracks" tab lists Go, Java, JS·TS, Kotlin, Python and Rust only. Ruby shows on the world map as a dotted slot but not in the panel (C, C# and PHP are not listed either). `other_tracks()` in `crates/client/src/ui/dock.rs` (about line 176) drops tracks with no islands. A8.2 says Ruby is listed there as planned. Either the code or the checklist is wrong; the Tech Lead decides.
- **D3 (rollback rehearsal, B10).** `docs/deploy.md` "Rollback > Preferred: re-run an older deploy" does not roll back. Re-running the deploy-staging run of `fe73b60` (run 50634472043, attempt 2) ended green with `server image`, `server (VM)` and `client (Cloudflare Worker)` all **skipped**: the `still the head of main` guard skips every commit that is not the head of main (`.github/workflows/deploy-staging.yml`, "Stale commits are skipped"). Staging stayed on the served `.wasm` `lambdaria-client-5d7a185bea80ffea_bg.wasm`. So the doc's preferred rollback only works for the head; an older commit needs the manual path.

## Results of the run

Part A: PR head a42f22d (code = 033dd12), local (dev database, `dev-login` build, real quiz from `lambdaria-quiz` main; the local `../lambdaria-quiz` folder was empty). Part B: staging, deployed commit 033dd12d4ce56525885ec2d09785c99dbdb4d0d3 (run 50639204069, log shows that SHA in all 24 lines), guest only. P = PASS, PARTIAL, NOT-RUN.

Tracks used: **Java (JVM island)** plus **Rust, Kotlin, Python** by forged WebSocket (A1, A2, A4 protocol, A5, A6); in the browser Java (PT, account), Rust (EN, guest), Kotlin (PT, account, masters set by SQL) and `core/networking` (EN, guest). Python and JS/TS were not walked in a browser.

| Item | Result | Note |
|---|---|---|
| A0.1 | PARTIAL | `/health` ok, protocol 2; boat, sign and hint seen on desktop (guest EN, account PT). Phone text "Tap the boat" not run (window cannot be resized with the tools). |
| A1.1 to A1.10 | PASS (A1.8 PARTIAL) | Forged frames over the socket: `not_at_dock` + `corrected`, `locked`, `sign_in_to_play`, `unknown_island`, `bad_message` for arenas, `door_refused` with masters; 30 sails give 10 `not_at_dock` then 20 `slow_down`; 50/s closes with `1008` "rate limit" in about 5.3 s; `world counts` lines hold numbers only. A1.8: a guest opening an arena with masters done was not run. See D1 for the masters list. |
| A2.1 to A2.7 | PASS | `welcome` has `room-island`, `n`, `lang`, `place`; plaza 2 has its own island; `places_count_in_plaza_cap` passes and the by-hand cap=2 run holds; sailing back lands on the pier (browser); reload and server restart return to the plaza; rooms `island:java/jvm:pt:1`, `plaza:pt:1`, `arena:java/jvm:pt:1`; an old tab reconnects after a restart. Reload during the crossing: NOT-RUN. |
| A3.1 to A3.8 | PARTIAL | Java PT account: full flow, "!" and gold tag, chapter saved. Rust EN guest: dialogue, chapter 1 played, check not reached. Kotlin PT account: flow, masters by SQL show green checks. `core/networking` guest EN: 12 chapters, 3 masters, green check. "Lições" opens on plaza and arena (on the island only with the dialogue open). Crossing about 4 s, no skip, "Pick an open island" disabled. Click on empty ground cancels the dialogue; Enter opens it. Minimap on plaza, island and arena (arena name wraps to two lines). NOT-RUN: Python and JS/TS, phone, reduced motion, blue "?" (not seen after SQL-marked masters), minimap size on phone. |
| A4.1 to A4.12 | PARTIAL | Protocol side PASS for Java, Rust (`rust-compiler-gate`), Kotlin (`kotlin-val-keeper`), Python (`python-indent-imp`) and core (`harbor-timeout`): `door_refused`, open after masters, win, `island_opened` after `progress` (java/spring, rust/ownership, kotlin/kotlin-null-safety, python/python-objects-and-types, core/algorithms), none on a re-fight; exit lands on (23,9) on the JVM island. Browser: plate, "Enter the arena", boss on the dais, battle from the mark for Java, Kotlin and core guest; guest win kept in the browser with "Sign in to open Algorithms". NOT-RUN: "Boss 2 of 2" in the browser, a full fight in the browser, Rust arena. Plate count: see D1. |
| A5.1 to A5.4 | PASS | Fights from the arena and from the catalog, wrong and right answers: no answer before `boss_result`; no match of 40,828 quiz strings in `crates/shared/maps`, in the world frames or in the server log. `boss_coffee` not exercised. |
| A6.1 to A6.3 | PASS | Track follows the sailed island (java to rust, kotlin, python); core and refused sails leave it; guest stores nothing (accounts and row counts unchanged). `localStorage` key not tested. |
| A7.1 to A7.3 | PARTIAL | A7.3 PASS (account delete closes the socket `1000 "account deleted"`, Bob untouched). A7.1: one browser profile only, guest then account with `localStorage` cleared between, no leak seen; two accounts at once NOT-RUN. A7.2 NOT-RUN. |
| A8.1 to A8.3 | PARTIAL | World map EN desktop guest: legend, labels without overlap, OpenStreetMap credit. A8.3: Rust, Kotlin and core share the layout and are tinted by track. NOT-RUN: PT and phone for A8.1 locally, two players on different generic islands. A8.2: see D2; no word "Swift" anywhere in the game. |
| B1 | PASS | Deployed SHA 033dd12d4ce56525885ec2d09785c99dbdb4d0d3, run 50639204069 (an earlier run, 50637379821, only checked a stale commit and skipped all deploy jobs). `/health`: `"content":"ok"`, `"protocol":2`, version `0.1.0`, content_version 66. |
| B2 PT, B2 EN | PASS PT, PARTIAL EN | PT: plaza, boat, panel, crossing, JVM island, masters and chapters, arena shut then open, battle from the mark, boat back to the pier. EN: panel, crossing and arrival only. The guest played about 83 to 84 chapters in all (50 Java, 16 core/networking, 16 Rust, plus 1 Kotlin). |
| B3 | PARTIAL | Core/networking and Rust fundamentals: 4 of 4 masters, 16 chapters each, door open, first boss from the mark (`harbor-timeout`, `rust-compiler-gate`). Kotlin, Python and JS/TS not walked on staging. |
| B4 | PARTIAL | World map PT and EN, panel and full map at 390 and 360 wide (width only, iframe). Ruby is a dotted planned slot, no "Swift". Ruby missing from "Other tracks": D2. |
| B5 | PASS | "Sign in with GitHub" and a disabled "Set sail" with "Pick an open island" in PT and EN; PT catalog "Entre para jogar esta ilha." The exact EN catalog sentence was not checked. |
| B6 | PASS | "Lições" opens the catalog on plaza, island and arena; chapters and bosses start from where the guest stands. |
| B7 | PARTIAL | Only what a guest on staging allows: walking, water and obstacles, repeated crossings, `/health`. NOT-RUN: M1 items needing two browsers, touch or closing the tab; chat, duels, accounts and M3 B7; a tab left open across a deploy. |
| B8 | PASS | Release `.wasm` gzip -9: **766,781 B** (CI reports 766,858 B; raw 1,963,417 B), 73.1% of the 1,048,576 B ceiling, **+131,401 B (+20.7%)** over M3's 635,380 B. The PRs' explanation of growth over 30 KB was not checked. |
| B9 | PARTIAL | From the tap to the island's first frame (no CPU or network throttle, no DPR 3, width-only phone, first run without a cleared cache): JVM 4,271 / 4,308 / 4,304 ms; generic Core Networking 4,668 / 4,309 ms, Rust 4,638 ms. None above 5,000 ms. The time is the crossing's 4 s plus under one second. |
| B10 | PARTIAL, D3 | P = run 50634472043 @ fe73b60: re-run (attempt 2) green but all deploy jobs skipped (D3), so staging did not change; health ok and `.wasm` `lambdaria-client-5d7a185bea80ffea_bg.wasm` unchanged. L = run 50639204069 @ 033dd12: re-run (attempt 2) green, all jobs success, log shows 033dd12 again, plaza 200, `/health` ok, same `.wasm` hash (the build is reproducible). Lesson and sail after the re-run of L were not repeated by hand. |
| C1 | | owner |

| Item | Observed | Expected | Severity |
|---|---|---|---|
| D1 | Plate "14 masters left" on the JVM island; the door opens after the first boss's masters (7) | Masters of the first fightable boss, or the doc corrected | Medium (misleads the player) |
| D2 | "Other tracks" lacks Ruby | Ruby listed as planned (A8.2), or the checklist corrected | Low |
| D3 | Re-run of an older deploy-staging run is skipped by the stale guard | Rollback procedure in `docs/deploy.md` that works for an older commit | Medium (docs, rollback) |

Non-blocking notes: the chat header says "Plaza chat" on islands and in the arena; the hidden toast keeps the text "The door didn't open" from page load; on 390 and 360 wide the dock panel has a horizontal scroll bar and the preview minimap is cut off; the "You are a guest" toast covers the world-map legend for a moment; the Rust arena does not look tinted (purple stone) while the Rust island is brown; Zarpar only works next to the boat ("Stand by the boat to set sail."); the Lessons catalog always opens on "Shared core"; an `integrity` preload warning appears in the console; `door_refused` is not sent when `use_door` arrives mid-walk (only `corrected`), as A1.2 expects; the dev login re-applies the profile, so a new login with `track: java` resets the track (test environment only).
