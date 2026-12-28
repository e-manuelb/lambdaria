# M8 manual test: forming a group

**Purpose.** The checks of forming a group for a boss fight (M8 Task 8,
[plan](../superpowers/plans/m8-group-battle.md)) that automated tests can't
do: two real browsers, a phone, the keyboard and a dropped connection. The
fight itself comes with Task 9, and adds its own part here. An item passes
only if every **Expected** line holds. Mark each `[ ]` with `P` (pass) or `F`
(fail, and a note), and list every failure in "Defects found".

```
Tested SHA:
Staging URL: https://staging.lambdaria.dev
Tester:
Date:
Release .wasm size (gzip -9, from CI): ___ (ceiling 1,048,576 B, ADR 037)
```

**A debug build only, for now.** Until Task 9 the release build does not offer
"Fight with others" (`GROUP_ENTRY` in `crates/client/src/ui/group.rs`), so
nobody can open a group there. Part A runs on this machine with `trunk serve`;
part B is the one check on staging.

## Set up

Start the database, the server and the client as in steps 1 to 4 of
[m2-accounts-chat.md](m2-accounts-chat.md), with the real content and quiz
imported as in [m3-lessons.md](m3-lessons.md) (A0). Open
`http://127.0.0.1:8081/?dev` in three browser profiles and sign in as `alice`,
`bob` and `carla`. A second tab of one account closes the first, so one
profile for each. All three use the same language: each language has its own
rooms.

Every one of them needs the masters of the first boss of the island. Mark them
done with the SQL of [m4-world-map-tracks.md](m4-world-map-tracks.md) ("The
test path for masters done"), then reload the pages.

**The three runs.** Do A1 to A9 on `java/jvm` in Portuguese, on a computer.
Then A1 to A4 on `rust/fundamentals` in English, with bob on a phone or in a
390-wide window, and on `python/python-fundamentals` in Portuguese, with bob
at 360 wide. All three players sail to the island and go through the arena's
door.

## A. On this machine

- [ ] **A1 Open.** Alice steps on the mark in front of the boss.
  **Expected:** the rules have "Lutar em grupo" / "Fight with others". She
  presses it twice, fast: one group opens, the lobby shows her as the leader
  with three free places, "Start with the group" is off, and no end of a solo
  fight flashes. Bob and carla see her sign over her head, in place of her
  name. The same boss opened from the catalog has no such button.
- [ ] **A2 The sign.** Bob clicks the sign (on the phone, taps it).
  **Expected:** a card opens and bob is not in the group yet. He closes it,
  opens "Groups here · 1" beside the game's other buttons, and finds the same
  group there. He joins: both lobbies show two people, the leader's name
  marked, and "Start with the group" is on for alice only.
- [ ] **A3 Change it.** Carla joins. Alice presses "Remove" beside carla's
  name. **Expected:** it asks first; "Remove" there takes carla out, who reads
  that the leader removed her. Carla tries the same sign again and reads the
  same line. Bob and alice still have their group.
- [ ] **A4 The leader leaves.** Alice leaves the group. **Expected:** her
  lobby closes at once; bob reads that alice left and that he leads now, and
  the sign moves over his head. Bob leaves: the sign goes, and so does
  "Groups here".
- [ ] **A5 The sign goes away.** Alice opens a group and bob opens its card.
  Alice leaves. **Expected:** bob's card closes with "That group no longer
  exists.", once.
- [ ] **A6 Hide and come back.** With both in a group, alice closes the lobby
  with Esc. **Expected:** she can walk and is still in the group; her own
  sign, "Groups here" and the mark each open the lobby again. "Chat" in the
  lobby hides it and opens the chat.
- [ ] **A7 Start.** Alice presses "Start with the group" with bob in it.
  **Expected:** while the server has no group fight (Task 7), she reads that
  the group is not available, and both are still in the lobby. With Task 7
  in the server, both lobbies say that the group has started the fight, and
  nothing of the fight is drawn.
- [ ] **A8 The connection.** With both in a group, stop the server.
  **Expected:** the lobby becomes "The connection dropped and you left the
  group.", and its button closes it. Start the server again: both play on, in
  no group. Repeat with the lobby hidden: the line comes as a notice.
  Then alice, in a group, goes out of the arena's door: bob leads.
- [ ] **A9 Keyboard and screen reader.** With no mouse, open "Groups here"
  with Tab and Enter, a card, and join. **Expected:** Tab stays inside the
  open window, Esc goes one step back, the focus returns to where it was, the
  character does not walk meanwhile, and each change of the group is read out
  once.

### The windows' own file

The windows are a program of their own, downloaded when the first of them opens.
Keep the network tab open, filtered by `/group/`. To block the file, use
"Block request URL" with `*/group/*`. Reload with the cache off before each
item.

- [ ] **F1 Who downloads it.** Enter the plaza, sail, and stand in an arena with
  a sign in it. **Expected:** no request. Press the sign: `group.js` and
  `group_bg.wasm` are asked for once. Close the card, open the list and join:
  neither is asked for again.
- [ ] **F2 On its way.** With the network throttled, alice opens a group.
  **Expected:** a window titled "Groups in this arena" is there at once with
  "Loading…", bob sees her sign, and the keys do not move her. The lobby then
  takes its place and has the focus. Do it again and press Esc before it comes:
  the window closes, nothing opens later, and she is still in the group. Her
  sign, "Groups here" and the mark each open the lobby.
- [ ] **F3 Blocked, then a retry.** Block the file and have alice open a group.
  **Expected:** the window says that it could not load, with "Try again", and
  bob still sees her sign and can join. Allow the file and press "Try again":
  both files are asked for again, and the lobby opens with bob in it. "Leave the
  group" works: her lobby closes, and bob leads.
- [ ] **F4 Too slow.** Hold the file back for 30 seconds. **Expected:** the same
  window with "Try again", which works as in F3.
- [ ] **F5 Another version.** In `crates/client/src/group_link.rs`, raise
  `VERSION` by one and build again, with alice's page still open from the build
  before (`trunk serve --no-autoreload`). She opens a group. **Expected:** the
  window says that the game was updated and offers a reload, and no "Try again".
  After the reload the windows open. Put `VERSION` back.
- [ ] **F6 It ends meanwhile.** Block the file again. With alice's window
  waiting, stop the server: closing the window shows the notice "The connection
  dropped and you left the group.", once. With bob's window waiting, alice
  removes him: his window closes and the notice says that the leader removed
  him. Neither is stuck behind a window.

### The pictures, with no server

`http://127.0.0.1:8081/?map=arena_jvm&group=<state>`, with `&hour=22` for the
night and `&lang=en` for English. The states are listed at the top of
`crates/client/src/debug.rs`.

- [ ] **A10** `arena-eight` at 1000, 390 and 360 wide. **Expected:** no sign
  covers another, and "Groups here · 8" lists all eight, also those that found
  no place on the picture.
- [ ] **A11** `lobby-full`, `lobby-remove` and `sign-list` at 360 wide, by day
  and by night. **Expected:** every button can be reached, nothing is cut.
- [ ] **A12** `load-wait`, `load-fail`, `load-stale` and `load-stale-draft`, at
  1000 and 360 wide. **Expected:** the page's own window, with no request for
  `/group/`.

## B. Staging

- [ ] **B1** As a guest, enter the arena of `java/jvm` and open the boss from
  the mark. **Expected:** the rules are as before, with no "Fight with
  others", and there is no "Groups here". Task 9 replaces this item.

## Defects found

None yet: not run.
