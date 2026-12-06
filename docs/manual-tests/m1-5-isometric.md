# M1.5 manual test: the isometric world

> **History for the drawing.** M1.6 replaced the isometric view with the
> top-down one (ADR 024), so the drawing items of this list (diamond tiles,
> isometric references, RF5) are history. Its behavior items (depth order,
> click mapping, doors, characters, performance) still apply: they are
> rerun in [`m1-6-top-down.md`](m1-6-top-down.md).

**Purpose.** The checks of M1.5 (the isometric plaza, the study room, the new
characters) that automated tests can't do. They are the plan's Review Focus
1–6 (`docs/superpowers/plans/m1-5-isometric-world.md`). QA runs them at every
delivery from M1.5 on, **together with the whole M1 list,
[`m1-presence.md`](m1-presence.md)**: M1 must keep working. An item passes
only if every **Expected** line holds.

See also: [the M2 checklist](m2-accounts-chat.md) (accounts, chat, privacy).

**Where.** Staging: client <https://staging.lambdaria.dev>, server
`https://api-staging.lambdaria.dev`. Use two browsers: a desktop one
(1000×800 or larger) and a phone, real or emulated (devtools device mode,
touch on). The night comes from the browser's local clock (19:30 to 05:30):
change the OS clock or, in devtools, the time zone (Sensors › Location ›
Timezone ID). `?hour=H` works only in a debug build (`trunk serve`).

Map coordinates below are `(x, y)` tiles of `crates/shared/maps/plaza.map`
and `study_room.map`. The plaza spawn is (21, 22); the study room's door is
(10, 12) on the plaza, (0, 6) inside.

---

## RF1. Depth order

**Steps**
1. Walk the full perimeter of the arena, the largest building (footprint
   16..23 × 5..10, the porch row y = 10 is walkable): from (15, 4) along the
   back to (24, 4), down the right side to (24, 11), along the front to
   (15, 11) and up the left side back to (15, 4). Use keys and clicks.
2. Walk along both sides of a row of 1×1 fences (for example y = 29 and
   y = 31 at x = 5..10), and around the 2×1 study table inside the study
   room (tiles (2, 5), (5, 4), (5, 5), (5, 6)).
3. Watch the same walks from the other browser.

**Expected**
- Behind the arena (back row and left side) the character is hidden by the
  building; only the name shows above the roof. In front and on the right
  it is drawn over the ground and under nothing.
- Behind the fence row the rails cover the character's legs; in front of
  it the character covers the rails. Behind the table the table covers the
  character; in front, the character covers the table.
- Never a character drawn behind something in front of it, or in front of
  something behind it, at any step of the walk (watch the moment it turns a
  corner).

## RF2. Click and tap mapping

**Steps**
1. Click (desktop) and tap (phone) several visible tiles, near the middle of
   the diamond and near its edges.
2. Click tiles partly covered by a building: the tiles just behind the
   arena, such as (20, 4) and (17, 4), clicked on the pixels where the
   arena's wall or roof is drawn over them.

**Expected**
- The character walks to the tile the projection gives (spec 12.4): the
  diamond under the pointer.
- A click on a covered tile walks to that tile (around the building), never
  to the building's tile in front of it, and the red "can't go there"
  marker shows only on a blocked tile.

## RF3. Doors

**Steps**
1. Browser A walks onto the study room's door (10, 12). Browser B stays on
   the plaza and watches.
2. B follows into the study room; A watches.
3. A leaves through the interior door (0, 6); B, inside, watches.
4. A forged "enter": with a raw WebSocket client (for example the browser
   console, see below), connect, wait for the `welcome` on the plaza and send
   `{"v":2,"msg":{"type":"use_door"}}` from the spawn, which is not a door.
5. Reconnect while inside: A goes back in with B inside; close A's
   connection (devtools › Network › Offline for a few seconds, or close the
   socket from the console) and let it reconnect.

```js
const ws = new WebSocket("wss://api-staging.lambdaria.dev/ws");
ws.onmessage = (e) => console.log(e.data);
// after the welcome:
ws.send('{"v":2,"msg":{"type":"use_door"}}');
```

**Expected**
- The door loads the study room after a short fade; A appears on (1, 6).
  Leaving puts A on (10, 13), the tile in front of the outside door.
- B sees A leave the plaza, and later appear in the room, within 2 s.
- The forged request gets `corrected` with the spawn tile; the connection
  stays open, `ping` still gets `pong`, other guests keep playing and
  `/health` stays `ok` (the server never panics).
- After the reconnect A is on the plaza, near the spawn, with a fresh
  snapshot; B's room no longer shows A (no ghost), and when B leaves, the
  plaza shows A exactly once.

## RF4. Characters

**Steps**
1. Walk in every direction; stand still for a few seconds.
2. Sit on a bench facing the viewer (for example (16, 22), facing `se`) and
   on one facing away ((22, 23), `ne`); inside, on a chair facing the viewer
   ((3, 4), `sw`) and one facing away ((6, 2), `nw`).
3. Wave and dance with the buttons and with keys 1 and 2, standing and
   seated.
4. Reload a few times to see different looks.

**Expected**
- Four facings (two of them mirrored); the 4-frame walk with arms of the
  same length in every frame, swinging opposite to the legs, and a 1 px
  bob; blinking while standing.
- Seated front and back poses on the seat, facing the seat's way.
- Wave and dance play; a seated player can wave but the dance button is
  disabled. The other browser sees every sit, stand-up and gesture.
- Hair, skin, shirt, cap, glasses and beard combine without broken pixels.

## RF5. Visual fidelity (Designer)

**Steps**
1. Screenshot the plaza (desktop and phone) and the study room, by day and
   by night, with at least two guests.
2. Put them next to `docs/images/isometric/village-desktop.png`,
   `village-phone.png` and `academy-interior.png`, and the references
   approved in M1.5 Tasks 1–3.

**Expected**
- Tiles, solids, the layer of life, night, character proportions and names
  match what spec 11 approves in each reference.
- Authorship rule: only conventions of the isometric genre, nothing copied
  from a specific game.

## RF6. Performance on a phone

**Steps**
1. Put 20 characters on screen on the open map: 19 extra guests (other
   tabs or bot clients walking around the spawn) and the phone.
2. Measure the frame rate on the phone for about 10 s (devtools Performance
   panel, or `requestAnimationFrame` intervals); without a real phone, use
   device mode with 4× CPU throttling.

**Expected**
- A steady frame rate (no visible stutter) with 20 characters on screen.
- No per-frame work for the floor or static objects (they are cached), and
  only what is in view is sorted and drawn.

---

## Staging results

**Run on 2026-12-04** against main at **68406ee** (#52). At 06:58 UTC,
during the run, staging redeployed with 75cb154 (#54), which changes only
the `content` crate and docs: client, server and `shared` are the same as
68406ee, and the served `.wasm` kept the same hash before and after. The
two browsers were headless Chrome driven over DevTools: A desktop 1000×800
(English), B a phone 390×844 with touch emulated (Portuguese). There was no
real phone. Moves, paths and timings come from the WebSocket messages each
browser sent and received; looks come from screenshots.

### M1 checklist (`m1-presence.md`)

| Item | Result | Evidence |
|---|---|---|
| 1. Two-browser walk | PASS | A to (17, 13), 10 steps around the fountain; B to (27, 29), 9 steps around a bench. Each browser got the same path for the other and shows it on the same end tile. Even pace: by eye only (QA). |
| 2. Phone tap | PASS | A tap on the fence and one on the water send nothing; the red cross shows on the fence. A new tap mid-walk changed course with no `corrected`. A 40 px swipe and a two-finger pinch send nothing; page scale stays 1, no scroll, no selection. |
| 3. Keyboard into walls | PASS | Holding into the fountain, a tree and the water for 3 s plus three taps: 0 steps sent, 0 corrections. Against the arena, one step onto its walkable porch, then nothing. One key press = one step; held keys step every 250–264 ms. Page never scrolls. |
| 3b. Eight directions | PASS | ↑ → ↓ ← and W D S A step (−1,−1), (+1,−1), (+1,+1), (−1,+1). Pairs step along the grid (after the first key's fresh step, as the item expects); releasing one keeps the other; ← and → together stand still. (31, 15)→(35, 19) is a straight diagonal; (28, 22)→(34, 20) is 2 diagonal steps then 4 straight, one bend, the same path in B. Corner cuts at a bench, a tree and the café's corner: 0 steps, 0 corrections. |
| 4. Closing a tab | PASS | B's tab closed: A got `left` after 139 ms. A reopened B is visible in A. |
| 5. Server restart | Not run (local only) | QA runs it locally. |
| 6. 51st guest | Not run (local only) | QA runs it locally (50 sockets are over the staging load we allow ourselves). |
| 7. Visual comparison | Designer | Rewritten for M1.5; see RF5. |
| 8a. `/health` | PASS | `{"protocol":2,"status":"ok","version":"0.1.0"}`; status line "Connected (protocol 2)". |
| 8b. Protocol-1 tab | Not run (local only) | QA runs it locally. |

### M1.5 Review Focus

| Item | Result | Evidence |
|---|---|---|
| RF1. Depth order | PASS (8 points + 2 objects), continuous walk by QA | Screenshots at (15, 4), (19, 4), (24, 4), (24, 7), (24, 11), (19, 11), (15, 11), (15, 7) around the arena: hidden behind it, name above the roof; in front, drawn over. Fence row: behind at (8, 29), in front at (8, 31). Study table: behind at (2, 5), beside and in front at (5, 4) and (5, 5). |
| RF2. Click and tap mapping | PASS | 9 of 9 clicks sent `move_to` for the projected tile: covered tiles (20, 4), (17, 4) and (24, 7) behind the arena and the café, and points ±20 px across and ±12 px up and down a diamond. |
| RF3. Doors | PASS | A entered and stood on (1, 6); left and stood on (10, 13). B saw A leave the plaza 135–168 ms after A's door request; A saw B join the room after 133–211 ms; B, inside, saw A leave after 134 ms. A forged `use_door`, a `sit` on a far tile and a `step` to a non-neighbour all got `corrected` with the spawn; a malformed frame got `bad_message`; the socket stayed open, `ping` got `pong`, a second client joined normally and `/health` stayed `ok`. Reconnect inside: A back on the plaza at (21, 22) after 1.7 s; B, inside, got `left` after 135 ms and sees only itself; back on the plaza B sees A once, under its new id. |
| RF4. Characters | PASS for sits and gestures between browsers; frames, blinking and looks: Designer/QA | Benches `se` (front) and `ne` (back), chairs `sw` (front) and `nw` (back): each browser got the other's `sat` with that seat and facing. Seated wave and standing dance seen by the other browser; dance disabled while seated. |
| RF5. Visual fidelity | Designer | Day and night, desktop and phone, plaza and study room, and side-by-sides with the three references, in the Designer's folder. Night was captured on the release build by changing the browser's time zone. |
| RF6. Performance | PASS (emulated phone) | 20 characters on screen (19 bots walking around the spawn + the phone). Numbers below. Cached floor and statics: by code (Task 6), not measured here. |

### Performance

Measured with `requestAnimationFrame` intervals over 10 s (600 frames)
in headless Chrome, plus the main-thread time per frame from the DevTools
`Performance.getMetrics` counters. The same approach as M1 (a script that
drives Chrome over DevTools with bot clients), now with 19 bot WebSocket
clients that walk random short paths near the spawn every 2.5–4.5 s.
Headless Chrome paces frames at 60 Hz, so the frame times show whether the
page kept up; the script and task times show how much of the 16.7 ms
budget it used.

| Setup | Characters on screen | Mean fps | p95 frame | Worst frame | Script / frame | Main-thread tasks / frame |
|---|---|---|---|---|---|---|
| Phone 390×844, DPR 3, CPU 4× slower | 20 | 60.0 | 16.7 ms | 16.8 ms | 3.36 ms | 5.12 ms |
| Phone 390×844, DPR 3, CPU 1× | 20 | 60.0 | 16.8 ms | 16.8 ms | 0.73 ms | 1.15 ms |
| Phone 390×844, DPR 1, CPU 4× slower | 20 | 60.0 | 16.7 ms | 16.8 ms | 3.69 ms | 5.40 ms |
| Desktop 1000×800, DPR 1, CPU 1× | 20 | 60.0 | 16.8 ms | 16.8 ms | 0.90 ms | 1.27 ms |
| Desktop, the 19 bots standing still | 20 | 60.0 | 16.8 ms | 16.8 ms | 0.85 ms | 1.25 ms |

A real phone was not available; QA checks the frame rate on one by eye.

### Size

| Build | `.wasm` raw | gzip -9 | vs M1 (205,265 B gzip) |
|---|---|---|---|
| Local `trunk build --release` (default WebSocket URL) | 644,034 B | 264,552 B | +28.9% |
| Local, with the staging WebSocket URL | 644,055 B | 264,580 B | +28.9% |
| Served by staging (`lambdaria-client-bd98887d3faf77c1_bg.wasm`) | 642,707 B | 264,580 B | +28.9% |

The staging file and the local build with the staging URL have the same
gzip size and the same code section; the raw sizes differ by 1.3 KB in
the data section, which holds source paths of the build machine (CI's Linux
runner against macOS). Under the plan's 30% budget.

### Screenshots

![The plaza on staging, desktop, by day](../images/m1-5/staging/plaza-desktop-day.png)

![The plaza on staging, desktop, at night](../images/m1-5/staging/plaza-desktop-night.png)

![The plaza on staging, phone, by day](../images/m1-5/staging/plaza-phone-day.png)

![The study room on staging, desktop, by day](../images/m1-5/staging/study-room-desktop-day.png)

![Twenty characters around the fountain on the emulated phone (DPR 3, cropped)](../images/m1-5/staging/plaza-phone-20-characters.png)
