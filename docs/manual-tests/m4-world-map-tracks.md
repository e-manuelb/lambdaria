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
Tested SHA: ____ (Part A, local); ____ (Part B, staging, deploy-staging run ____)
Staging URL: https://staging.lambdaria.dev (server https://api-staging.lambdaria.dev)
Tester: QA
Date: ____
Release .wasm size (gzip -9): ____ B (M3: 635,380 B; ceiling 1,048,576 B, ADR 037)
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
  the boat to travel" (phone: "Tap the boat to travel").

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
   - [ ] A1.1
2. **Mid-walk.** Walk to the boat's front tile (20,36) and, at once, before
   the walk ends, send the `sail` again. Then walk to another tile and
   `sail` while that walk is going. Reason: `not_at_dock` both times, with
   `corrected`. After the walk to (20,36) is over, the same `sail` is
   accepted (a `welcome` for the island).
   - [ ] A1.2
3. **To a locked island.** As Alice (fresh account, no progress) at the
   boat, `sail` to `{"island":"java/spring"}`. Reason:
   `{"locked":{"bosses":[...]}}` naming the JVM island's two bosses (the
   Java track's island 2 opens when island 1's bosses are beaten).
   Repeat for `{"island":"rust/ownership"}` (island 2 of the Rust track):
   `locked`. The dock panel shows the same island with "Beat the boss of ..."
   ("Derrote o chefe de ...").
   - [ ] A1.3
4. **A guest to a second island.** As Guest at the boat, `sail` to
   `{"island":"java/spring"}`, to `{"island":"rust/ownership"}` and to
   `{"island":"core/algorithms"}`. Reason: `sign_in_to_play` each time.
   The first island of each track and of the core is accepted
   (`core/networking`, `java/jvm`, `rust/fundamentals`, and so on; they
   are the ones `guest_may_play` allows).
   - [ ] A1.4
5. **To an unknown island.** At the boat, `sail` to
   `{"island":"java/atlantis"}` (a valid key that is not in the outline).
   Reason: `unknown_island`. A key the format does not allow (for example
   `{"island":"nope"}`) is not a sail at all: the server answers `error`
   with `bad_message`.
   - [ ] A1.5
6. **To an arena by boat.** At the boat, `sail` to
   `{"arena":"java/jvm"}`. Answer: `error`, code `bad_message`, and you
   stay in the plaza (the arena is behind its island's door, never a boat
   trip). The same for `{"arena":"java/spring"}` as Guest: a guest never
   reaches a second island's arena.
   - [ ] A1.6
7. **The arena door with masters missing.** As Alice (fresh account), sail
   to `java/jvm`, walk to the arena door's tile (23,8) and `use_door`.
   Answer: `door_refused` with `{"locked":{"masters":[...]}}` listing the
   masters the first boss needs, then `corrected` with the door's tile. In
   the game, the door's plate says how many masters are left ("N masters
   left before you can face this boss" / "Faltam N mestres ..."), and a click
   on the door does not open it. With the test path, mark all of those
   masters done and `use_door` again: you enter the arena (`welcome` with
   `"key":"room-arena"`).
   - [ ] A1.7
8. **A guest at a second island's arena.** A guest cannot get to a second
   island (A1.4), so its arena has no door to stand at, and a boat to it is
   a `bad_message` (A1.6). **Expected:** as Guest, the only arena that ever
   answers with a `welcome` is the one of a first island, and only with its
   masters done. On a first island (JVM, a generic island) a `use_door` with
   masters missing is refused as in A1.7.
   - [ ] A1.8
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
   - [ ] A1.9
10. **The log keeps counts only.** After A1,
    `grep "world counts" /tmp/lambdaria-m4-server.log` shows lines with
    `sails`, `sail_not_at_dock`, `sail_sign_in_to_play`, `sail_locked`,
    `sail_unknown_island`, `sail_slow_down`, `door_locked` and so on, as
    numbers. **Expected:** no island key, master id or account id in them.
    - [ ] A1.10

### A2. Places and rooms (Review Focus 2)

1. **Plaza 1 sails to Plaza 1's island.** Alice and Bob (both PT, plaza 1)
   walk to the boat and sail to the JVM island. **Expected:** the `welcome`
   frame has `"key":"room-island"`, `"n":1`, `"lang":"pt"` and
   `"place":"java/jvm"`; they see each other on the island and the minimap
   names it "Ilha <the island's name>" (Fluent key `place-island`). A third browser as Guest
   (PT) that stays in the plaza does not see them.
   - [ ] A2.1
2. **Plaza 2 has its own island.** With the shrunk cap below, a third
   player in Plaza 2 sails to the JVM island: **Expected:** `"n":2`; Alice
   and Bob (in island 1) do not see that player.
   - [ ] A2.2
3. **Islands and arenas count in the plaza's cap.** There is no environment
   variable for the cap: `Settings::default().plaza_cap` (50,
   `crates/server/src/lib.rs`) is the only knob, and the integration test
   `places_count_in_plaza_cap` (`crates/server/tests/world.rs`) uses a
   `Settings` with `plaza_cap: 2`. Run it:
   `cargo test -p lambdaria-server --test world places_count_in_plaza_cap`
   (it needs `DATABASE_URL`). By hand, QA changes the line `plaza_cap: 50,`
   in `Settings::default()` to `plaza_cap: 2,`, in a scratch copy, **never
   committed**, and restarts the server: guest 1 and guest 2 join Plaza 1;
   guest 1 sails to the island; a third guest then lands in "Plaza 2"
   (the log says `opened a plaza lang="pt" plaza=2`), because Plaza 1 holds
   one guest on its square and one on its island. Then guest 2 goes through
   the arena door (A4) and the count stays 2. Put the line back to 50.
   - [ ] A2.3
4. **Sailing back lands at the plaza's dock.** From the island's boat
   (tile 24,33), open the panel, pick the plaza and "Set sail" (PT:
   "Zarpar"). **Expected:** you land on the plaza's pier, in front of the
   boat, not on the spawn; Alice and Bob see each other again.
   - [ ] A2.4
5. **A reconnect lands in the plaza.** On the island, reload the page.
   **Expected:** you are in the plaza (any room the player was in is gone;
   ADR 020). A reload during the crossing: the same. Kill the server and
   start it again while Alice is on the island: she comes back to the plaza.
   - [ ] A2.5
6. **Chat on an island stays on the island.** Alice is on the JVM island,
   Bob in the plaza (both PT, plaza 1). Alice says "ilha-ok"; Bob says
   "praca-ok". **Expected:** Alice sees only "ilha-ok" (and her own), Bob
   only "praca-ok". `select room, text from messages order by id desc limit 2;`
   shows the rooms `island:java/jvm:pt:1` and `plaza:pt:1`. Then both on the
   island: both see both. In the arena the room key is
   `arena:java/jvm:pt:1`.
   - [ ] A2.6
7. **Old tabs.** Open the game in a tab, restart the server with the new
   build, and keep playing in that tab without a reload. **Expected:**
   it reconnects to the plaza and walks as before (protocol 2 only
   added messages).
   - [ ] A2.7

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

- [ ] **A3.1 Java.** **Expected:** every step above works; the master has a
  yellow "!" and a gold name tag; after the chapter, a green check; the
  progress shows the chapter in the catalog.
- [ ] **A3.2 Track 2: ____.** **Expected:** as A3.1, on the generic island
  (29 master spots; the island's masters stand in content order from the
  dock up).
- [ ] **A3.3 Track 3: ____.** **Expected:** as A3.1. One of the two other
  tracks is also played as an account that has the other one as its
  track (see A6).
- [ ] **A3.4 The core.** `core/networking` as Guest: the same flow;
  `harbor-timeout` is fought from its arena in A4.
- [ ] **A3.5 The "Lessons" button opens everything.** On the plaza, on an
  island and in the arena, the "Lessons" button ("Lições" in PT) opens the
  catalog; from it a guest starts a chapter of any island they may play,
  and an account starts a boss from the catalog, wherever they stand
  (M3's rules; the server did not change them). Locked entries stay locked
  with their reason.
- [ ] **A3.6 The crossing.** The sea runs for about 4 s (`CROSSING_MS`, 4000
  ms, `crates/client/src/crossing.rs`), you cannot skip it, and the island
  appears only when it ends. With `prefers-reduced-motion` on, the boat
  stands still and the time is the same. A refused sail during the crossing
  ends it and the panel opens again with the reason (A1.3 from the game: the
  locked pick's "Set sail" is disabled with "Pick an open island" /
  "Escolha uma ilha aberta"; use A1's console to force one).
- [ ] **A3.7 Masters and names.** Names never sit under the HUD; a master
  with a review due shows the blue "?" (shorten the review day with
  `LAMBDARIA_REVIEW_DAY_SECS=10`, as in M3 A5); the keyboard works: stand on
  the tile in front of a master and press Enter. A click on empty ground
  while walking to a master cancels the dialogue.
- [ ] **A3.8 The minimap.** On the plaza, each island and each arena, a
  4:3 panel shows your dot, the other players' dots, the masters (gold dot,
  green when done), the doors and the boat, and the name of the place
  ("Lambda Plaza", "JVM Island", "Arena · JVM Island"); "Hide map" /
  "Show map" works; on a phone it is smaller and whole pixels per tile.

### A4. The arena (Review Focus 4)

On the JVM island and on the generic islands of the two other tracks (and
`core/networking`).

1. **The door says what is missing and stays shut.** As Alice with no
   progress, walk to the arena door. **Expected:** the plate says how many
   masters are left; walking onto the door does not open it;
   a `door_refused` from the server (A1.7) shows as a notice in the
   player's language.
   - [ ] A4.1 (Java) / [ ] A4.2 (track 2) / [ ] A4.3 (track 3)
2. **Open.** Mark the listed masters done (the test path of A0, or play the
   chapters) and walk to the door again. **Expected:** the plate reads
   "Enter the arena" ("Entrar na arena"), Alice walks in and stands
   inside, on stone, with banners and braziers, and the island's first boss
   stands on the dais with the hint "Step on the mark to face the boss"
   ("Pise na marca para enfrentar o chefe").
   - [ ] A4.4 (Java) / [ ] A4.5 (track 2) / [ ] A4.6 (track 3)
3. **The mark starts the next boss.** Step on the floor mark (or click it).
   **Expected:** the existing battle screen opens for the first boss that is
   not beaten (JVM: `jvm-golem`); "Back" returns to the arena; after the
   win the dais shows the next boss (`jvm-null-pointer`), the sign says
   "Boss 2 of 2" ("Chefe 2 de 2"), and a win over the last one leaves it on
   the dais with "Step on the mark to fight again".
   - [ ] A4.7 (Java) / [ ] A4.8 (track 2) / [ ] A4.9 (track 3)
4. **A guest too.** As Guest on a first island: finish its masters by
   playing the chapters, enter the arena, fight the first boss from the mark.
   **Expected:** works as for an account; the win is kept in the browser.
   - [ ] A4.10
5. **`IslandOpened` and the panel without a reload.** Alice beats every boss
   of the island (the second JVM boss, with the test path for the first if
   QA wants). Keep the dock panel (or a capture of the socket) in view.
   **Expected:** an `island_opened` frame with `"island":"java/spring"`
   arrives after the `progress` frame, the "Island open: ..." notice shows
   in the battle screen, and, after leaving the arena and opening the dock
   panel, Spring shows as open ("Quick return" is only for visited islands)
   and "Set sail" to it is accepted, with no reload. A re-fought boss sends
   no new `island_opened`. A guest's win sends it too, but the catalog says
   "Sign in to open ..." for it.
   - [ ] A4.11
6. **The arena's way out.** The arena's exit puts you on the island at the
   door's front tile (23,9 on the JVM island), not at the boat.
   - [ ] A4.12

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
   - [ ] A5.1
2. **Maps and world data hold nothing from the quiz.**
   `grep -rFf /tmp/quiz-strings.txt crates/shared/maps` prints nothing; the
   frames of A2 and A3 (`welcome`, `sail_refused`, `door_refused`,
   `island_opened`) hold island keys, master ids and boss ids only. Boss
   ids are public (they are in the outline), and no map has one.
   **Expected:** no match.
   - [ ] A5.2
3. **The M3 capture still holds from the arena.** The same capture as A5.1
   from the catalog (not the arena) gives the same kind of frames.
   - [ ] A5.3
4. **The server log.** `grep -Ff /tmp/quiz-strings.txt /tmp/lambdaria-m4-server.log`
   prints nothing.
   - [ ] A5.4

### A6. Sailing sets the account's track (Task 8)

- [ ] **A6.1** Alice (track Java, from the first-login screen: `select id, track from accounts;`).
  She sails to `rust/fundamentals`. **Expected:** `select id, track from accounts;`
  shows `rust` for her row; a core chapter with code variants now shows
  the Rust variant (the next chapter started, not one already open); the
  dock's "Your track" tab follows.
- [ ] **A6.2** Alice sails to `core/networking`. **Expected:** the track
  stays `rust`. A refused sail (a locked island) changes it neither.
- [ ] **A6.3** A guest sails to an island and back. **Expected:** nothing is
  stored on the server (`select count(*) from accounts;` is the same).
  The browser's `localStorage` key `lambdaria.visited.v1` lists the islands
  visited (display only: delete it and the panel only loses "Quick
  return").

### A7. Other checks of the local build

- [ ] **A7.1** Alice, Bob and Guest play at the same time in PT and EN on
  different islands; no chapter, answer or boss state of one shows up for
  another; one connection per account holds (ADR 039).
- [ ] **A7.2** A guest who signed in after playing: the receipts of A6 of M3
  still merge, and the dock panel of the signed-in tab updates without a
  reload (the progress push after a claim).
- [ ] **A7.3** Deleting Alice's account (account menu, delete) while she is
  on an island sends her out (the connection closes); Bob's rows are
  untouched.

### A8. The world map, the generic island and the Ruby slot

- [ ] **A8.1** In the dock panel, "See the whole map" ("Ver o mapa inteiro")
  opens the world map: the core in the middle, one archipelago per track;
  "You are here" (the small boat) follows the place you sail from; visited
  islands have a flag; one padlock per archipelago; islands further on are
  faded ("Further on"); planned islands are dotted ("Coming soon"); the
  labels never overlap; the map credit "© OpenStreetMap contributors" shows
  with it. Desktop and phone, PT and EN.
- [ ] **A8.2** Ruby holds the last slot (the one Swift had; ADR 040, "Ruby
  takes Swift's slot", PR #274): its archipelago is on the map and in the
  panel's "Other tracks" as "Ruby", planned, with no open island, and
  "Set sail" is never offered. The word "Swift" shows nowhere in the game.
- [ ] **A8.3** The generic island: sail to the first island of each of
  your two other tracks and to `core/networking`. **Expected:** the same
  layout in each, tinted by the track's biome (no language logos); a
  master for every spot in content order (the island with more masters than
  spots keeps the extra ones in the catalog only, and the browser console
  warns with the island's key); two generic islands never share players
  (Alice on `rust/fundamentals`, Bob on `kotlin/kotlin-fundamentals`: they do
  not see each other).

Local result summary: ____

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
   - [ ] B1  Deployed SHA: ____ (run ____) / version: ____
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
   - [ ] B2  PT / [ ] B2  EN
3. **The same with two other tracks.** The two tracks picked for the
   multi-track rule, the first island of each, on the generic island, then
   its arena (locked, then open after its masters) and its first boss from
   the mark. Then `core/networking` and `harbor-timeout` the same way.
   - [ ] B3  Track 2: ____ / Track 3: ____ / core: ____
4. **The world map, the generic island and the Ruby slot.** Check A8.1 to
   A8.3 on staging, on a desktop and a phone, PT and EN. **Expected:** as
   local; Ruby holds the last slot as a planned archipelago.
   - [ ] B4
5. **Spring refused with "Sign in".** As a guest, open the panel: the Java
   archipelago's second island shows "Sign in with GitHub" (PT: "Entre com
   GitHub"), and "Set sail" is disabled with "Pick an open island" (PT:
   "Escolha uma ilha aberta"). Every island beyond the first of each track
   says the same. From the catalog the same island says "Sign in to play
   this island". **Expected:** nothing is ever accepted for a guest beyond
   the first islands.
   - [ ] B5
6. **The "Lessons" button still opens everything.** On the plaza, on an
   island and in the arena, "Lessons" / "Lições" opens the catalog; a chapter
   of a first island and a boss from the catalog start from where you stand.
   - [ ] B6
7. **M1, M1.6, M2 and M3 still pass.** Run parts A and B of
   [`m1-presence.md`](m1-presence.md),
   [`m1-6-top-down.md`](m1-6-top-down.md),
   [`m2-accounts-chat.md`](m2-accounts-chat.md) and
   [`m3-lessons.md`](m3-lessons.md), as far as staging and a guest allow
   (the NOT-RUN parts of M3's B7 stay NOT-RUN with their reason). A tab left
   open across a deploy keeps working in the plaza.
   **Expected:** every item passes that passed before; name the ones not
   run.
   - [ ] B7  M1: ____ / M1.6: ____ / M2: ____ / M3: ____
8. **Release `.wasm` size.** From the repository root at the tested SHA:
   `cd crates/client && trunk build --release && gzip -9 -c dist/*.wasm | wc -c`
   (CI's "Report .wasm size" step in `.github/workflows/ci.yml` uses
   `dist/*.wasm`). **Expected:** at most the **1,048,576 B ceiling (ADR 037,
   `docs/adr/037-client-wasm-size-ceiling.md`)**. Record the number and the
   growth over M3's **635,380 B**; a growth of more than 30 KB must have been
   explained in the PRs.
   - [ ] B8  Size: ____ B (__% of 1,048,576 B; +____ B over 635,380 B)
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
   - [ ] B9  JVM: ____ / ____ / ____ ms; generic (____): ____ / ____ / ____ ms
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
    - [ ] B10  P: run ____ @ ____ / L: run ____ @ ____ / result: ____

Staging result summary: ____

---

## C. Owner (optional, 5 minutes)

On staging, walk from the plaza to the JVM island by boat, talk to a master
and enter the arena (it stays shut until the masters are done: seeing the
door's message is enough). The owner tells the Tech Lead "mapa ok" or what
went wrong; the Tech Lead records it here. QA does not contact the owner.
M4 can close without it.

- [ ] C1 Owner: ok / problem: ______________________

---

## Designer screenshots

Taken on staging, at the tested SHA: desktop 1000x800 and phones 390x844 and
360x800, day and night where the screen shows it, in PT and EN. Saved under
`~/OpenBot/Shared/lambdaria-design/` and a subset attached to the PR as
`docs/images/m4/...`, with a list of file, screen, state and SHA (see
[`docs/images/m4/`](../images/m4/)).

- [ ] The dock in the plaza (the boat, the port sign, the hint).
- [ ] The destination panel: an open island, a locked one, the guest's
  "Sign in with GitHub", "Other tracks", "Quick return".
- [ ] The world map, with the Ruby slot, in the panel and full screen.
- [ ] The crossing (the band "Heading to ...").
- [ ] The arrival band on the JVM island.
- [ ] The JVM island, day and night.
- [ ] A master with the "!" and the gold tag, and the master dialogue.
- [ ] A master with the green check.
- [ ] The arena door shut ("N masters left") and open ("Enter the arena").
- [ ] The arena (day and night) and the boss on the dais.
- [ ] The battle opened from the mark.
- [ ] The minimap on the plaza, the island and the arena.
- [ ] A generic island and its arena of another track (Rust fundamentals,
  and Networking), tinted.

---

## Defects found

Listed, not fixed here.

- D1 ____

## Results of the run

Part A: PR head ____, local (dev database, `dev-login` build, real quiz).
Part B: staging, deployed commit ____ (run ____), guest only. P = PASS,
PARTIAL, NOT-RUN.

| Item | Result | Note |
|---|---|---|
| A0.1 | | |
| A1.1 to A1.10 | | |
| A2.1 to A2.7 | | |
| A3.1 to A3.8 | | |
| A4.1 to A4.12 | | |
| A5.1 to A5.4 | | |
| A6.1 to A6.3 | | |
| A7.1 to A7.3 | | |
| A8.1 to A8.3 | | |
| B1 | | |
| B2 PT, B2 EN | | |
| B3 | | |
| B4 | | |
| B5 | | |
| B6 | | |
| B7 | | |
| B8 | | |
| B9 | | |
| B10 | | |
| C1 | | owner |

| Item | Observed | Expected | Severity |
|---|---|---|---|
| | | | |
