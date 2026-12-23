# M1.6 manual test: the top-down world

**Purpose.** The checks of M1.6 (the top-down plaza and study room, the
square-headed characters) that automated tests can't do: real browsers, a
phone, the look of the game and a real deploy. They are the plan's Review
Focus 1-9 (`docs/superpowers/plans/m1-6-top-down-world.md`) plus the
two-browser check on staging. QA runs them at every delivery from M1.6 on,
**together with** [`m1-presence.md`](m1-presence.md) (M1),
[`m1-5-isometric.md`](m1-5-isometric.md) (M1.5, behavior items only: its
drawing items are history) and [`m2-accounts-chat.md`](m2-accounts-chat.md)
(parts A and B). An item passes only if every **Expected** line holds.
See also: the M3 lessons checklist, [`m3-lessons.md`](m3-lessons.md), which
reruns this list on staging.

**Setup**

- Staging: client <https://staging.lambdaria.dev>, server
  `https://api-staging.lambdaria.dev`. Wait for the `deploy-staging` run of the
  tested SHA to be green (`gh run list --workflow deploy-staging.yml --branch
  main --json headSha,status,conclusion --limit 5`).
- Two browsers, as guests, at the same `?lang=`: a **desktop** one at
  1000x800 and a **phone**, real or emulated (390x844 or 360x800, DPR 3, touch
  on), in separate browser contexts so they are two different guests. Both
  show "2 around" beside the place's name and see each other.
- The night comes from the browser's local clock (full night from 19:30 to
  05:30): change the OS clock or the browser's time zone. The debug flags
  `?hour=H`, `?footprints` (RF2) and `?sheet` (RF5) work only in a debug
  build (`trunk serve`).
- Local runs (M2 part A, chat with accounts) follow the setup of
  `m2-accounts-chat.md`.
- Coordinates are `(x, y)` tiles of `crates/shared/maps/plaza.map` (40x40) and
  `study_room.map` (9x8). The plaza spawn is (21, 22). The study room's door is
  (10, 12) on the plaza, its front tile (10, 13); inside, the door is (2, 7) and
  its front tile (2, 6).
- Keys follow the grid: Up is (0, -1), Right (+1, 0), Down (0, +1), Left
  (-1, 0); two keys make a diagonal.

---

## T1. Two browsers on the open plaza

**Steps**
1. Browser A (desktop) clicks a tile about 6 tiles away so the path has to
   bend around the fountain (footprint 19..20 x 19..20), for example (19, 17)
   from the spawn. Watch it in browser B. Repeat from B with a tap.
2. A and B walk to the study room door front (10, 13). A steps onto the door
   (10, 12); B watches. B follows by tapping the door; A watches. A leaves by
   the interior door (2, 7); B watches.
3. A sits on a bench facing away ((22, 23), `ne`) and on one facing the
   viewer ((22, 16), `sw`); B sits on (17, 23). Both wave (key 1) seated and
   standing, and dance (key 2) standing. B watches each.
4. Inside the room, A sits on the chair (3, 4) (`sw`) and waves; B watches.
5. Signed-in players chat (locally, see RF7 and part A) and both see the
   bubbles and the typing dots.

**Expected**
- Each browser shows the other guest's name above their character. The walk
  is the same path in both, at an even pace (4 tiles per second), ending on the
  same tile.
- The door fades out, the room fades in, A stands on (2, 6) and leaving puts A
  on (10, 13), never on a door tile. The other browser sees A leave and join
  within 2 s.
- Every sit, stand-up and gesture shows in the other browser with the seat's
  facing; the dance button is disabled while seated.

## T2. M1 behavior items (`m1-presence.md`)

Run items 1, 2, 3, 3b, 4, 8a on staging and 5, 6 locally, as that file says.
In 3b the keys follow the grid since M1.6, and the character shows the
eight facings (RF5 below) instead of the four three-quarter ones. Item 7 (visual
comparison) is replaced by RF8.

## T3. M1.5 behavior items (`m1-5-isometric.md`)

RF1 (depth order), RF2 (click mapping), RF3 (doors), RF4 (characters) and
RF6 (performance) are rerun as Review Focus 1, 3, 6, 5 and 9 below. RF5
(visual fidelity against the isometric references) is history.

## T4. M2 checklist (`m2-accounts-chat.md`)

Run parts A (local) and B (staging) unchanged. Chat panel, bubbles, typing
dots, player card, menus, toasts and the HUD keep their behavior; only their
anchors moved to the new sprites.

## Review Focus 1-9

### RF1. Depth order

**Steps.** Walk the full perimeter of the arena (footprint 16..23 x 5..10):
(15, 4), (19, 4), (24, 4), (24, 7), (24, 11), (19, 11), (15, 11), (15, 7). Walk
along both sides of the fence row (y = 30) at x = 8. Sit on a bench whose
backrest is behind you ((22, 23)) and on a chair facing the camera.
**Expected.** A character is drawn behind what stands lower on the screen and
in front of what stands higher, at every step, and seated characters sort
against their bench or chair correctly.

### RF2. Footprints

**Steps.** In a debug build (`trunk serve`), add `?footprints` for the footprint overlay and look at
every object kind on the plaza and in the study room.
**Expected.** Nothing is drawn below or beside its footprint; only roofs,
canopies, lamp heads, shelves and effects rise above it.

### RF3. Click and tap mapping

**Steps.** Click and tap several visible tiles, including tiles partly covered
by a roof (for example (17, 4), (20, 4) and (22, 3) behind the arena, from
(15, 7)). Click a player.
**Expected.** The walk goes to the tile under the pointer, never to the
building's tile in front of it. A click on a player opens the player card and
walks nowhere.

### RF4. Movement (spec 6.4)

**Steps.** Click a tile 4 right and 4 up on open cobbles, then one 6 right
and 2 up. Hold two keys; hold one key for 3 s; hold a key into a bench corner
(stand on (21, 22), hold Down and Right with the bench at (22, 23)).
**Expected.** Click paths go diagonal until lined up, then straight, with the
fewest turns. Two held keys walk diagonally; a held key chains steps without a
standing frame (250 ms apart); a blocked diagonal slides along the free axis;
no step is corrected by the server. During a diagonal step both axes advance
by the same screen pixels per frame (by eye or by a frame capture).

### RF5. Characters

**Steps.** Walk in every direction, stand still, sit (front and back), wave,
dance. Reload a few times for different looks. Watch the other browser.
**Expected.** Eight facings (five drawn, three mirrored); the 4-frame walk
(rigid arms of equal length, opposite swing, 1 px higher on passing frames);
blinking; seated front and back; wave; every look without broken pixels. Two
browsers see each other's walks, sits and waves.

### RF6. Doors and rooms

**Steps.** T1 steps 2 and 4; a forged `use_door` from the spawn (raw WebSocket:
`{"v":2,"msg":{"type":"use_door"}}`); reconnect inside the room.
**Expected.** Both ways work with the fade, as in M1.5. The forged request gets
`corrected` with the player's tile; the socket stays open, `ping` gets `pong`
and `/health` stays `ok`. After a reconnect the player is on the plaza with a
fresh snapshot and the room shows no ghost. Board row 270 holds: never landing
on a door tile.

### RF7. Social layer

**Steps.** Two signed-in players (local, dev login). One types, sends, the other
replies. Open the player card by click and by tap. Mute. Hit a blocked tile.
**Expected.** Names never overlap. Bubbles (style E), typing dots, the muted and
blocked states and the blocked-tile marker are drawn over objects and anchored
to the new sprites, on desktop and phone.

### RF8. Visual fidelity (Designer)

**Steps.** Screenshot the plaza (desktop and phone, day and night) and the study
room; put them next to `docs/images/top-down/plaza-desktop-day.png`,
`plaza-desktop-night.png`, `plaza-phone.png`, `study-room.png` and
`characters.png`.
**Expected.** Tiles, solids, the layer of life, night and the character
proportions match what spec 11 approves in each reference. Authorship rule:
only conventions of the genre, nothing copied from a specific game.

### RF9. Performance on a phone

**Steps.** 20 characters on screen on the open map: 19 bot WebSocket guests
(walking random short paths around the spawn every 2.5-4.5 s, language `en`)
and the phone. Measure `requestAnimationFrame` intervals for 10 s and the
`Performance.getMetrics` counters over the same time. Without a real phone,
emulate it (DPR 3, touch) with the CPU 4x slower. Never put more than 20
characters on staging.
**Expected.** A steady frame rate with 20 characters on screen; no per-frame
work for the floor or static objects (cached), and only what is in view is
sorted and drawn.

### Release `.wasm` size

`cd crates/client && trunk build --release`, then `gzip -9 -c dist/*.wasm | wc -c`.
**Expected.** At or below M2's final size, 469,189 B gzip.

---

## Results (staging, e69bb41, 2026-12-06)

**Run on 2026-12-06** against main at **e69bb41** (#112), the deploy of which
was green. Staging served `lambdaria-client-17441d4ec0c1ac13_bg.wasm`. The
browsers were headless Chrome driven by Playwright: A a desktop 1000x800
(English), B a phone, 390x844 with DPR 3 and touch on (English); a third
and fourth guest filled the plaza for screenshots. There was **no real
phone**. Moves, paths, doors and timings come from the WebSocket frames each
browser sent and received; looks come from screenshots, which are in the
Designer's folder (`~/OpenBot/Shared/lambdaria-design/pr113-<sha>-shots/`, with
a `LEIA.md`) and in part in `docs/images/m1-6/`. The chat checks that need an
account ran on a **local** build with the `dev-login` feature (server built
at e69bb41 on its own scratch database, client from the release build),
because the staging allowlist has no dev account and guests cannot write.
Every result below was seen in a run; what was not run says why. The second
pass used a server built from the same commit with a scratch database (dropped
afterwards), its own ports (8080, 8292, 8293) and a debug client from `trunk serve`
on 8293 for the overlay.

Count of table rows (a row may group several items; the M1.5 summary rows
repeat results counted again under Review Focus): **PASS 75, FAIL 1, NOT RUN
3**, plus 4 rows that are the Designer's, history or partial. The one FAIL is a
text the checklist expects in a window that no longer has it (A6.5, see
Defects); it does not block M1.6. The NOT RUN rows (M1 item 8b, retired; A5.7,
optional; chat between the two browsers on staging, done locally) and the sub-steps
left out of PASS rows are listed under "Not run, in one place". A first pass ran
the staging checks and the chat items; a second pass, on a local server, ran M2
part A in full, M1 items 5 and 6, the footprint overlay and the per-frame
diagonal capture.

### Two-browser check on staging (T1)

| Item | Result | Evidence |
|---|---|---|
| Both browsers connect and see each other | PASS | A (id 2) and B (id 3) each listed the other in `welcome`/`joined`; names above the characters (`two-browsers-*` shots). |
| A walks around the fountain, B sees it | PASS | A to (20, 16): 6 steps `21,21 21,20 21,19 21,18 21,17 20,16`; A to (19, 17): `21,21 21,20 21,19 21,18 20,17 19,17`. The `walk` message B got was identical; B shows A on the same end tile; 0 `corrected`. |
| B (phone) taps, A sees it | PASS | B tap on (24, 25): 6 steps `21,22 21,23 21,24 22,25 23,25 24,25`, the same in A, same end tile, 0 `corrected`. |
| Study room: A enters | PASS | `use_door` sent once; `welcome` for `room-study` with A on (2, 6); B (still on the plaza) got `left` for A 217 ms after A's request. Fade shot: `door-fade-desktop-A`. |
| Study room: B follows | PASS | B's tap on the door (10, 12) sent `move_to` and `use_door`; B's `welcome` is the study room (B on (2, 5): A stood on (2, 6)); A saw B join 133 ms after B's request. |
| Study room: A leaves | PASS | A at (2, 6) pressed Down onto the interior door (2, 7): `welcome` for the plaza with A on (10, 13), the front tile, **not** a door tile (row 270); B, inside, got `left` 133 ms later. |
| Sit on a bench (back and front), wave, dance | PASS | A on (22, 23) `ne` and on (22, 16) `sw`; B on (17, 23) `ne`: each browser got the other's `sat` with that seat and facing. Seated wave: both got `gesture wave`; the dance button is disabled seated and keys sent no `gesture`; standing wave and dance both reached B. |
| Sit and wave in the room | PASS | A's `sit` on the chair (3, 4) `sw` reached B as `sat`; wave shot `study-room-wave-desktop-A`. The `sit` here was sent as a message after walking next to the chair, not by tapping it (the tap path is covered on the plaza benches). |
| Chat with bubbles and typing dots between the two browsers | NOT RUN on staging | Guests can only read the chat (item B4 below), and the allowlist has no dev account. Run locally instead (RF7, part A). |

### M1 checklist (`m1-presence.md`)

| Item | Result | Evidence |
|---|---|---|
| 1. Two-browser walk | PASS | See the two walks above. Even pace: held keys step every 249-251 ms (4 tiles/s); by eye for the walk itself is left to QA. |
| 2. Phone tap | PASS | A tap walked B along a path. A tap on the fountain sent nothing and the red cross shows (`phone-blocked-tile-marker`). A 40 px swipe and a two-finger pinch sent 0 moves; page scale stayed 1, no scroll, no selection. Not run: the mid-walk retap with no jump back and the tap highlight (needs a real phone). |
| 3. Keyboard into walls | PASS (fountain and bench only) | Hold Left into the fountain for 3 s plus three taps: 0 steps, 0 `corrected`. Right and Down into the bench: 0 steps. A building wall, a tree and the water were not tried. Single keys step one tile: Up (-1 y), Right, Down, Left and W, A, S, D the same. |
| 3b. Eight directions | PASS | Click (21, 22) to (25, 18): 4 diagonal steps. Click 6 right and 2 up: `22,21 23,20 24,20 25,20 26,20 27,20`, 2 diagonal steps then 4 straight, one bend. Pairs Up+Right, Right+Down, Down+Left, Left+Up walk diagonally (a blocked axis slides), releasing one keeps the other going; Left+Right together: 0 steps. Down+Right at (21, 22) beside the bench (22, 23): one step to (22, 22) (slid), 0 `corrected`. Facings: RF5. |
| 4. Closing a tab | PASS | B's context closed: A got `left` after 134 ms and 154 ms in two runs. |
| 5. Server restart (local) | PASS | Local server, no database, two guest tabs that had walked: with the server stopped both showed "Offline. Retrying…"; 5 s later it was started again and both showed "Connected (protocol 2)" about 1 s after, with no reload; each showed exactly two characters (itself and the other tab), and both could walk and see each other. |
| 6. The 51st guest (local) | PASS | Local server, no database: the tab plus 50 sockets (`?lang=en`). The log shows `guest joined lang="en" plaza=1 members=1` up to `members=50`, then `opened a plaza lang="en" plaza=2` and `guest joined ... plaza=2 members=1`; the tab saw 49 others (never the 51st); on close `guest left ... members=0` for both plazas, and 60 s later `closed an empty plaza lang="en" plazas=1`. The log carries only counts. |
| 7. Visual comparison | Designer | Replaced by RF8. |
| 8a. `/health` | PASS | `{"db":"ok","protocol":2,"status":"ok","version":"0.1.0"}`; status line "Connected (protocol 2)" and, in PT, "Conectado (protocolo 2)". |
| 8b. Protocol-1 tab | NOT RUN | Retired (PR #59). |

### M1.5 behavior items (`m1-5-isometric.md`)

| Item | Result | Evidence |
|---|---|---|
| RF1 depth order | PASS (see RF1 below) | |
| RF2 click mapping | PASS (see RF3 below) | |
| RF3 doors | PASS (see RF6 below), reconnect included | |
| RF4 characters | PASS for sits and gestures between browsers; frames, blinking and looks: Designer/QA (see RF5 below) | |
| RF5 visual fidelity | History (isometric references); replaced by RF8 | |
| RF6 performance | PASS (see RF9 below) | |

### M2 checklist, part B (staging)

| Item | Result | Evidence |
|---|---|---|
| B1 deploy of the tested SHA | PASS | `gh run list`: `deploy-staging` for e69bb41, `completed`, `success`. |
| B2 health, dev login, `/me` | PASS | `/health` `{"db":"ok","protocol":2,...}`; `/auth/dev?login=x` 404; `/me` 401 with `{"login_available":true}`. |
| B3 languages | PASS | `?lang=pt` guest sees 0 guests while two `?lang=en` guests see each other (rooms `{"lang":"pt"}` and `{"lang":"en"}`); status lines "Conectado (protocolo 2)" and "Connected (protocol 2)". |
| B4 guest reads the chat panel | PASS (no line written) | Panel "Plaza chat" with the EN badge, text "Sign in with GitHub to chat. As a guest you can only read." and a "Sign in" button. The owner's line and bubble (part C) were not run. |
| B5 entry screen and banners | PASS | Tagline, "I am 16 or older", "Sign in with GitHub", "Play as guest", language choice, Privacy and Terms links; both buttons disabled until the box is ticked, then enabled. Banners for `login=cancelled`, `not_allowed`, `unavailable`, `failed`, and `left=expired` show their texts; `login=xyz` shows the generic failure text. |
| B6 legal pages | PASS | `#privacy` and `#terms` in `en` and `pt` render in the right language, each with a "Back to the game" / "Voltar ao jogo" link (the link was not clicked). |
| B7 M1 and M1.5 still pass | PASS | Tables above. |
| B8 release `.wasm` size | PASS | See Size below. |
| B9 screenshots for the Designer | PARTIAL | Entry screen (with and without a banner, desktop, day, EN), guest in PT, privacy page, plaza and study room at three sizes by day and night, local bubbles, typing dots and player card are in the folder. Not taken: the chat panel collapsed, the message menu, the report dialog, the account menu, the terms page, phone entry screens, entry at night. |

### M2 checklist, part A (local)

Run in a second pass on a local server built at e69bb41 with `dev-login`
(own scratch database, own ports: server 8080, release client 8292, debug
client from `trunk serve` 8293; the origin was set to the client in use), as
`m2-accounts-chat.md` describes, except that the "Test login" field exists only
in debug builds: the dev accounts were signed in through
`/auth/dev?login=<name>` in the same browser and the profile saved through
the first-login card (Alice) or `POST /me/profile` (Bob and the others).
The window texts below are the Portuguese ones, since the accounts are PT.

| Item | Result | Evidence |
|---|---|---|
| A0.1 setup | PASS | Log: `database ready, migrations applied`, `listening`. `\dt`: the eight tables plus `_sqlx_migrations`, versions 1 3 4 5 6 7 8 (the seven files of `crates/server/migrations/`). `/health` `"db":"ok"`, `"protocol":2`. |
| A1.1 allowlist fails closed | PASS | No `LAMBDARIA_LOGIN_ALLOWLIST`: `/auth/dev?login=mallory` 403, no `Set-Cookie`, 0 accounts named mallory. With `LAMBDARIA_LOGIN_ALLOWLIST=12345`: 403, accounts unchanged. With `*`: 303 and a cookie. |
| A1.2 cookie flags | PASS | `Set-Cookie: __Host-lambdaria_session=...; Max-Age=2592000; Path=/; Secure; HttpOnly; SameSite=Lax`, no `Domain` (read from the response header, not from devtools). `sessions`: `token_hash` 64 hex characters, `expires_at` 29 days 23:59 ahead. |
| A1.3 origin check | PASS | `POST /auth/logout` and the `/ws` upgrade with `Origin: https://evil.example`: 403 and 403; the same `POST` with the client's origin: 204. |
| A1.4 OAuth state | PASS | With placeholder client id and secret: both callbacks (wrong state, no state) redirect to `<client>/?login=failed`, the only `Set-Cookie` clears the OAuth cookie (no session), accounts 1 before and after. Without the placeholders: `?login=unavailable`. |
| A1.5 entry error states | PASS | `?login=cancelled`, `not_allowed`, `unavailable`, `failed` (EN) show "You cancelled the GitHub sign-in. Try again or play as a guest.", "During testing, only invited accounts can sign in. You can play as a guest.", "GitHub sign-in is unavailable right now. You can play as a guest.", "Something went wrong while signing in. Try again."; the address bar is `/` after they show; a reload shows no banner. The informational/error styling was not compared. |
| A1.6 no dev route in a release build | PASS | The server built without the feature answers `/auth/dev?login=alice` with 404. |
| A2.1 first-login card | PASS | "Hi, alice!", name field, language (Português, English), ten tracks, the terms box with the Terms and Privacy links. |
| A2.2 name errors | PASS | `a`: "The name needs at least 2 characters."; `x  y`: "The name can't have two spaces in a row."; `x/y`: "Use only letters, digits, spaces and _ - ."; all three keep Start disabled. `asshole` keeps Start enabled and, after Start, the field says "That name isn't allowed. Pick another one."; `maxlength` is 16. (Start also stays disabled until a track is picked; the checklist does not say so.) |
| A2.3 Alice | PASS | Name Alice, PT, Rust, terms ticked: the plaza opens; the row has `display_name` Alice, `lang` pt, `track` rust, `age_confirmed_at`, `terms_accepted_at` and `profile_done_at` set, `terms_version` 2026-12-04. |
| A2.4 Bob | PASS (by endpoint) | Bob's profile was saved with `POST /me/profile`, the call the card makes, not through the card. |
| A3.1 basic delivery | PASS | `oi do local 1` appeared in the panels of Alice, Bob and Guest; the bubble showed in Bob's view and, in Alice's own, for about 6.3 s; row `plaza:pt:1`, `oi do local 1`. |
| A3.2 guests read, cannot write | PASS | Guest sees the line, the field is hidden, the panel says "Sign in with GitHub to chat. As a guest you can only read." with a Sign in button; a guest typing sends nothing. |
| A3.3 length limit | PASS | 200 characters: stored, `char_length` 200. 201: the field takes 201 (its `maxlength` is 400) but Enter sends nothing and the panel says "A message needs 1 to 200 characters."; `messages` did not grow. |
| A3.4 rate limit, two tabs, flood | PASS | Six messages in 1 s: five stored and shown to Bob, the sixth refused ("Slow down! Wait 1 s to send another."; the server said `slow_down`, retry 2 s). Two tabs of Alice, six messages: five stored, one refused. Forged `say` every 100 ms: the connection closed 5.5 s later, the log shows `closing a client flooding the chat`, the tab reconnected by itself. The close code 1008 itself was not read (the driver does not expose it). |
| A3.5 waiting period | PASS | Without `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS`: panel "Your public chat opens in 24 h." (PT "Seu chat público abre em 24 h."), no field, typing sent nothing and Bob saw nothing; after backdating 25 h and a reload the chat opened and Bob got the line. |
| A3.6 word filter | PASS | Stored: `você é um ••••••`, `you are an •••••••`, `you are an •••••••` (the a55hole), `••••••` (0t4rio), `o computador é bom` untouched; masks shown in Bob's and Guest's panels. |
| A3.7 invisible characters | PASS | Zero-width space: stored `hello`, 5. Only invisible characters: not sent (`messages` did not grow). Right-to-left override: stored `abcd`, 4. |
| A3.8 typing indicator | PASS | Bob typing: one `typing` frame, dots in Alice's view (27 grey pixels); they went away without a send about 5 s after the frame (the client sends one every 3 s while typing); on send they were gone at once. Guest's keystrokes: 0 frames. With Bob muted: 0 frames and 0 dot pixels in Alice's view. |
| A3.9 rooms and languages | PASS | Alice entered the study room (panel "Rust Academy"); `study:pt:1`; Bob on the plaza got nothing; a guest already in the room got the line and "Alice arrived in the room", Alice's own panel did not show it. An EN guest landed in an English plaza (badge EN, "Connected (protocol 2)") and saw none of the lines. |
| A4.1 player card | PASS | Click on Bob (desktop) and tap on Alice (phone): the card with "Mute", "Block", "Report"; no `move_to` sent. |
| A4.2 message menu | PASS | The "..." button of Bob's line opens "Mute Bob", "Block Bob", "Report message". |
| A4.3 guest card | PASS | "Mute Bob for this visit" and "To block or report, sign in with GitHub." only. |
| A5.1 mute | PASS | Alice muted Bob from the card: her panel and `said` frames had none of his lines (also in a second tab and after a reload); Bob got Alice's lines; Guest got Bob's; `mutes` 1; "Unmute Bob" brought the lines back, `mutes` 0. The toast text of this mute was not captured. |
| A5.2 mute through doors | PASS | With Alice and Bob both inside the study room, Bob's line did not reach Alice and Alice's reached Bob; after both left, still muted on the plaza. |
| A5.3 guest mute | PASS | Toast "You muted Bob until you leave the game."; Guest stopped getting Bob's lines, `mutes` unchanged; after a reload Guest was on the entry screen; after "Play as guest" Bob was audible. |
| A5.4 block | PASS | Toast "You blocked Bob."; neither got the other's line (Guest got both); Bob's card in Alice's view: "You blocked Bob. You don't see their messages or bubbles." with "Unblock Bob" and "Report Bob"; `blocks` 1. Unblock: toast, lines back both ways, `blocks` 0. |
| A5.5 report | PASS | Dialog: "Report message", details field, "Also mute Bob" ticked, the moderators note. Report of `last line` with details `rude`: toast "Report sent. Thank you!", `reports` row room `plaza:pt:1`, the message id of `last line`, `rude`, `open`; Bob muted (`mutes` 1); `report_messages` oldest first, with Alice's line. After 25 fillers, `newest`: 21 rows (the message and the 20 before, oldest `filler 6`). After backdating the fillers 45 min, `newest2`: 21 rows, none a filler. A report from the card: 20 rows, no message id. (The details field's HTML `maxlength` is 600 on purpose, twice the 300 characters the server counts.) |
| A5.6 report limit | PASS | Four reports through the dialogs and six forged `report` frames made ten; the eleventh got `chat_refused` (`slow_down`, about 59 min) and `reports` stayed 10. |
| A5.7 forged targets | NOT RUN | Optional in the checklist; covered by the server's tests. |
| A6.1 menu | PASS | Name, "via GitHub · @alice", the list "Blocks and mutes", "Download my data", Privacy and Terms links, "Sign out", "Delete my account". |
| A6.2 sign out | PASS | `sessions` 44 to 43, entry screen "You signed out of your account." (PT "Você saiu da sua conta."), no cookie left; signing in again worked. |
| A6.3 muted and blocked list | PASS | Bob muted and gone: the list shows Bob, "Mute" tag, "Undo mute"; pressing it empties the list ("You haven't blocked or muted anyone." in PT) and `mutes` 0. The same with a block: "Block" tag, "Unblock", `blocks` 0. Bob came back and both heard each other. |
| A6.4 export | PASS | `lambdaria-export-1.json` with the keys `account`, `blocks`, `exported_at`, `identities`, `messages`, `mutes`, `report_context_lines`, `reports_filed`, `sessions`; 8 messages in the file and 8 in `messages`; sessions carry only `created_at` and `expires_at`; none of Bob's lines. `/me/export` signed out: 401; with the cookie and a foreign `Origin` header: 403 (a header, not a page of another origin); with the client's origin: 200. |
| A6.5 delete | FAIL (checklist text only), see Defects | Second step "Delete your account?" with what is deleted and "This can't be undone"; "Delete my account" stays disabled until the box is ticked; Cancel changed nothing. After confirming: the other tab was disconnected, the log has `deleted an account connections=2` and no id, every count is 0, Bob's report about her stays with `reported_id` empty, her lines in other reports' context stay with `account_id` empty, Bob's account is untouched; her own report was deleted (1 before, 0 after, in a second run with the report filed first); signing in as `alice` again gave the first-login card and a new id. **The window has no "Backups may keep a copy for up to 30 days." line** that the checklist expects. Not captured: the "Deleting..." state and the text of the entry-screen notice after deleting. |
| A7.1, A7.2 legal pages | PASS | `#privacy` and `#terms` in `pt` and `en`: 13 headings each, the English draft marker "Draft, not reviewed by a lawyer", no words of the other language, a "Back to the game" link; no horizontal scroll at 390 px; from the entry screen's Privacy link and from the first-login card's Terms link, Back returned to the entry screen and to the card (the name typed stayed). |
| A8.1 30-day retention | PASS | A message 31 days old, one 29 days old and a report 31 days old; after a restart the log says `purged old chat messages and reports messages=1 reports=1`, the 31-day message and the report are gone, the 29-day message is there, and the report's `report_messages` are gone. |
| A9.1 logs, default level | PASS | Whole-run log of 575 lines with `zebra-needle-7431` used as a chat line and report details: 0 hits for it, 0 for `alice`, `bob`, `mallory`, 0 e-mail-like strings, 0 for the session cookie, no `127.0.0.1` or `::1`. The lines are fixed texts and counts (`signed in`, `profile saved`, `exported an account's data`, `deleted an account connections=N`, `chat counts ...`). |
| A9.2 logs, `RUST_LOG=debug` | PASS | A full session (sign in, chat, mute, block, report, export, deletion) with `zebra-needle-9917`: 0 hits for the text, names, e-mails, the cookie and addresses. The debug lines are `sqlx` statement texts with column names and no values. |
| A10.1 M1 and M1.5 on the local build | PASS | M1 items 5 and 6 below, on a server with `DATABASE_URL` unset (`/health` answered `"db":"off"`). |

### Review Focus 1-9

| Item | Result | Evidence |
|---|---|---|
| RF1. Depth order | PASS (8 points, 1 fence row, 2 benches); a continuous walk is left to QA | Shots `depth-arena-<x>-<y>` at (15, 4), (19, 4), (24, 4), (24, 7), (24, 11), (19, 11), (15, 11), (15, 7): behind the arena the character stands above its roof edge, beside and in front the arena is drawn above it. `depth-fence-behind-8-29` and `depth-fence-front-8-31`: the rails cover the feet from behind and the character covers them in front. A character seated on a bench facing away has the bench's backrest in front of it (`plaza-desktop-day.png`). Not walked: a 1xN object other than the fence, chairs facing the camera with another character behind. |
| RF2. Footprints | PASS by my reading; the Designer confirms | Overlay (`?footprints`, a debug build from `trunk serve`; the checklist's `?debug` is not the flag) captured on the plaza (spawn, arena front, houses, study room front) and in the study room (`rf2-footprints-*` in the folder, one in `docs/images/m1-6/footprints-study-room.png`). In those views every object is drawn inside its cyan footprint, and only roofs, the lamp heads, shelves, the blackboard, window and poster rise above it (pink dashes). Not every object kind was inspected closely. |
| RF3. Click and tap mapping | PASS | From (15, 7), clicks on the tiles behind the arena, on pixels the roof covers, sent `move_to` for the clicked tile: (17, 4), (20, 4), (22, 3). Every other click and tap of the run that aimed at a walkable tile sent `move_to` for that tile. A click on a player opened the card and sent no `move_to`. A tap on the fountain sent nothing and showed the red marker. |
| RF4. Movement | PASS | See M1 item 3b and the corner test. Per-frame capture (local release client): the floor's transform logged on every frame while walking. A diagonal click walk of 4 tiles: 60 moving frames, all with equal pixels on both axes (-4,+4 and -6,+6 device px). Held diagonal keys: 15 more equal frames, and one frame (+4,-2) at the boundary where a diagonal step ended and a straight step began (the other axis was blocked). Straight walks move one axis only. |
| RF5. Characters | PASS for what is observable on the wire; frames and looks: Designer/QA | Sits (front and back), seated wave, standing wave and dance seen by the other browser; several different looks in the shots. Not checked: the 8 facings one by one, the 4-frame walk rules, blinking, every look (the `?sheet` page is debug only). |
| RF6. Doors and rooms | PASS | Enter, leave, both seen by the other browser within 135-217 ms. Forged `use_door` from (10, 13): `corrected` with `{x:10,y:13}`, the socket stayed open, `ping` got `pong`, `/health` stayed `ok`. Reconnect inside (socket closed in the room): the client came back on the plaza with a snapshot of 1 player (itself); B, still in the room, did not list A (no ghost). Landing on a door tile never happened (row 270). Not run: the plaza showing A exactly once after B leaves. |
| RF7. Social layer | PASS locally | Bubbles of both players anchored to the sprites over the cobbles (`bubbles-desktop.png`), typing dots (`typing-dots-desktop.png`), card on desktop and phone, blocked-tile marker on the phone. Names did not overlap in the 20-character scene (the names in a crowd collapse to "Anaconda 93 +6"). Not run: the muted and blocked looks, bubbles over objects at night, bubbles on the phone beyond the screenshots in the folder. |
| RF8. Visual fidelity | Designer | Day and night shots of the plaza (desktop 1000x800, phone 390x844 and 360x800) and of the study room, in the folder. |
| RF9. Performance | PASS (emulated phone) | Numbers below. The caching of the floor and statics was not measured here. |

### Performance (RF9)

20 characters on screen (19 bots on staging plus the viewer), the plaza
around the spawn, 10 s (about 600 frames) per row in headless Chrome. Headless
Chrome paces frames at 60 Hz, so the frame times say whether the page kept
up, and the script and task times say how much of the 16.7 ms budget it used.
Same method as M1.5. "Render time" is the main-thread time per frame
(`Performance.getMetrics`, `TaskDuration`).

| Setup | Characters | Mean fps | Frame p50 | Frame p95 | Worst frame | Script / frame | Render (main-thread tasks) / frame |
|---|---|---|---|---|---|---|---|
| Phone 390x844, DPR 3, CPU 4x slower | 20 | 60.0 | 16.7 ms | 16.7 ms | 16.8 ms | 3.29 ms | 15.93 ms |
| Phone 390x844, DPR 3, CPU 1x | 20 | 60.0 | 16.7 ms | 16.8 ms | 16.8 ms | 0.98 ms | 4.20 ms |
| Phone 360x800, DPR 3, CPU 4x slower | 20 | 60.0 | 16.7 ms | 16.7 ms | 16.8 ms | 3.13 ms | 14.07 ms |
| Desktop 1000x800, DPR 1, CPU 1x | 20 | 60.0 | 16.7 ms | 16.7 ms | 16.8 ms | 0.97 ms | 2.44 ms |

The frame rate is steady (no missed frame) in all four rows, so RF9 passes.
One thing to know for the Tech Lead: the main-thread time per frame is about
3.7x the M1.5 figure on the phone at DPR 3 (4.20 ms against 1.15 ms at 1x, and
15.93 ms against 5.12 ms at 4x slower) and about 1.9x on the desktop (2.44 ms
against 1.27 ms). At 4x slower the phone uses 95% of the 16.7 ms budget, so a
real phone four times slower than this laptop would have no room to spare. It
is not a failure of the item, and no code was changed; a follow-up (profile
what a frame does at zoom 3) is the Tech Lead's call. A real phone was not
available.

### Size

| Build | `.wasm` raw | gzip -9 | vs M2 final (469,189 B) |
|---|---|---|---|
| Local `trunk build --release` of e69bb41 | 1,110,260 B | 457,218 B | -2.6% |
| Served by staging (`lambdaria-client-17441d4ec0c1ac13_bg.wasm`) | 1,108,831 B | 457,086 B | -2.6% |

The local build matches what Task 9 reported (457,218 B). The staging file is
132 B smaller in gzip; the raw sizes differ by 1.4 KB in the data section (source
paths of CI's Linux runner against this macOS build). Both are below M2's size,
so the budget of Task 9 holds.

### Defects

- **A6.5 (delete my account), checklist text only.** Steps: sign in, press the
  account button, "Delete my account". Seen: the second step has no "Backups
  may keep a copy for up to 30 days." line. The checklist expects it; PR #94
  ("as the reference") removed the `account-delete-backups` text from the
  client, while the privacy policy still says backups keep data for up to 30
  days. The deletion itself passes every check. **Does not block closing
  M1.6** (an M2 screen M1.6 did not touch); the Tech Lead decides whether the
  window should say it again or the checklist line should go. No screenshot of
  the missing line; the window is in `local-delete-confirm-desktop.png`.
- No other item failed.

### Not run, in one place

- M1 item 8b: retired.
- A5.7 (forged targets, optional), part C (the owner's login test on staging)
  and part D (the rollback rehearsal needs the owner's OK).
- Chat with bubbles and dots between two browsers **on staging**: guests cannot
  write. Done locally instead (RF7, part A).
- A real phone: the mid-walk retap, the tap highlight, the feel of 20 characters.
- The close code 1008 of the flood close (the log line was seen), the
  "Deleting..." state and the entry-screen notice after deleting an account,
  the toast of the account mute.
- RF5 by eye: the 8 facings one by one, the walk-frame rules and blinking (the
  debug `?sheet` page was captured, `rf5-character-sheet-debug.png`, but not
  judged); a continuous walk of the arena's perimeter and a 1xN object other
  than the fence (RF1), left to QA and the Designer.

### Screenshots

![The plaza on staging, desktop, by day: a guest seated with the bench in front, one walking](../images/m1-6/plaza-desktop-day.png)

![The plaza on staging, desktop, at night](../images/m1-6/plaza-desktop-night.png)

![The plaza on staging, phone 390x844, by day](../images/m1-6/plaza-phone-day.png)

![The study room on staging, desktop](../images/m1-6/study-room-desktop.png)

![Two browsers in the study room, the phone's view](../images/m1-6/study-room-two-browsers-phone.png)

![Speech bubbles of two signed-in players (local build)](../images/m1-6/bubbles-desktop.png)

![Typing dots (local build)](../images/m1-6/typing-dots-desktop.png)

![Twenty characters on the emulated phone (DPR 3)](../images/m1-6/phone-20-characters.png)

![The study room with the footprint overlay (local debug build): cyan is the footprint, pink dashes what rises above it](../images/m1-6/footprints-study-room.png)
