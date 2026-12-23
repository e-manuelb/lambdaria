# M1 manual test: world and presence

**Purpose.** The checks that automated tests can't do: real browsers, a
phone, the look of the game and a real deploy. QA reruns this list at every
delivery from M1 on. An item passes only if every **Expected** line holds.

**From M1.5 on** the world is isometric (spec section 11, ADR 018). Run this
list together with [`m1-5-isometric.md`](m1-5-isometric.md), which adds the
M1.5 checks (depth order, click mapping, doors, characters, visual fidelity,
performance) and records the latest staging results for both lists.

See also: [the M2 checklist](m2-accounts-chat.md) (accounts, chat, privacy).

**From M1.6 on** the world is top-down again (spec section 11, ADR 024). Run this
list together with [`m1-6-top-down.md`](m1-6-top-down.md), which holds the
latest checks and staging results.

**Where to run.**

| Items | Where |
|---|---|
| 1, 2, 3, 3b, 4, 7, 8a | Staging: client <https://staging.lambdaria.dev>, server `https://api-staging.lambdaria.dev` |
| 5, 6 (8b retired) | Local: they stop the server or need its logs, which only a local run shows |

**Running locally** (from the repository root; details in the README):

```sh
cargo run -p lambdaria-server          # terminal 1: listens on 0.0.0.0:8080, logs to stdout
cd crates/client && trunk serve        # terminal 2: then open http://127.0.0.1:8081
```

A local client connects to `ws://127.0.0.1:8080/ws`, the default in
`crates/client/src/net.rs`, as long as `LAMBDARIA_WS_URL` is unset when
`trunk serve` builds it (the variable is read at build time, so unset it in
that terminal if your shell exports it). So locally a "phone" means the
browser's device emulation, not a real phone.

Guest names look like "Panda 42": an animal from a fixed list and a number
from 10 to 99 (ADR 012). Once connected, the panel at the top left shows the
place's name and how many players are there, you included: "Lambda Plaza ·
2 around" with the browser in English, "Praça Lambda · 2 por aqui" in
Portuguese, and "just you around" / "só você por aqui" when you are alone.

---

## 1. Two-browser walk

**Steps**
1. Open the client in two different browsers (for example Chrome and
   Firefox), or in one browser and an emulated or real phone.
2. In each, wait for the count at the top left and note your guest name above
   your character.
3. In browser A, click a tile about 10 tiles away, behind an obstacle (a
   house or a tree), so the path has to turn.
4. Watch the same walk in browser B. Repeat from browser B.

**Expected**
- Each browser shows the other guest's name above their character.
- The walker moves at an even pace (4 tiles per second) along the same
  path in both browsers, around the obstacle, without jumps, stops or
  teleports, and ends on the same tile in both.

## 2. Phone tap

**Steps**
1. Open the client on a real phone, or in desktop devtools' device mode
   with a phone profile (touch on).
2. Tap a walkable tile a few tiles away. Then tap a blocked tile (water, a
   wall, a roof, a tree).
3. Tap quickly several times on different tiles, and swipe across the map.
4. Try a pinch on the map.

**Expected**
- A tap walks your character to the tile along a path around obstacles.
- A tap on a blocked tile shows the "can't go there" marker (a small red
  cross that shakes once) and
  your character does not move.
- A new tap mid-walk changes course from where the character is, with no
  jump back.
- The page never scrolls, zooms, selects text, pulls to refresh or flashes
  a tap highlight. A swipe (more than 8 px) is not a tap and moves nothing.
- Browser B (item 1) sees the same walk.

## 3. Keyboard into walls

**Steps**
1. On desktop, walk with the arrows and with WASD in all four directions.
2. Walk into a building wall, the water and a tree, and hold the key
   for 3 s. Release, then press it again a few times.
3. Hold a key along a wall, then turn into it.

**Expected**
- Each key moves exactly one tile per step, at the same speed as a click
  walk; holding a key keeps walking.
- Against a wall or the map edge the character only turns to face it. It
  never passes through, never moves into the wall and back, and never jumps
  to another tile (no jitter, no snap).
- Arrow keys never scroll the page.
- The other browser sees the same steps.

## 3b. Eight directions

**Steps**
1. **Diagonal click.** Click a tile 4 tiles right and 4 tiles down of your
   character on open cobbles, then one 6 right and 2 up.
2. **Keys follow the screen (M1.5).** Hold each of ↑, →, ↓ and ← (and W,
   D, S, A) alone for 2 s, then the pairs ↑+→, →+↓, ↓+← and ←+↑. While
   holding a pair, release one of the two keys. Then hold ← and → together.
3. **Corner-cut attempt.** Stand just left of a bench (for example the one
   at tile (22, 23), just below and right of spawn: stand on (21, 23)) and
   hold ↓, which on the grid is the diagonal down-right and would cut the
   bench's corner. Repeat at the corner of a building and of a tree.
4. Watch all of it from the other browser too.

**Expected**
- The first click walks a straight diagonal line; the second goes diagonal
  for 2 steps and straight for the rest, with one bend and no zigzag.
- A diagonal tile takes as long as a straight one (4 tiles per second
  either way, not slower on diagonals).
- One key alone walks straight along the screen: ↑ up, → right, ↓ down,
  ← left (on the grid, the tile diagonals). Two neighbouring keys walk
  diagonally on screen, along a row or column of tiles; releasing one
  keeps walking the other key's way without stopping; ← and → together
  stand still.
- The character always shows one of its four three-quarter facings (M1.5,
  spec 11): towards the screen's down-left, down-right, up-left or
  up-right, front or back, with the 4-frame walk and the 1 px bob. Walking
  along a row or column of tiles it faces that way; walking straight up,
  down, left or right on screen decides one side only (up is back, down is
  front, right is right, left is left) and keeps the other side it had.
- At the corner, the character does not move or slide along the bench or
  wall: it only turns to face the diagonal.
- A single fresh key steps at once, so pressing ↑ a moment before ← first
  steps one tile up the screen, and from there walks up-left; that is
  expected. In every case the character never cuts the corner, never
  passes through it, and the server never corrects it (no jump back).
- The other browser sees the same diagonal walks and facings.

## 4. Closing a tab

**Steps**
1. Have browsers A and B connected, both guests visible in each.
2. Close the tab in browser B (or close browser B).
3. Watch browser A with a stopwatch.

**Expected**
- B's character fades out in browser A within 2 s of the tab closing.
  The 2 s holds when the browser sends a WebSocket Close (normal tab or
  browser close). If the connection drops without one (killed process,
  lost network), the guest stays until the 120 s idle timeout; that is
  expected.
- Reopening the client in B brings a guest back (usually with a new name),
  visible in A.

## 5. Reconnecting after a server restart (local)

**Steps**
1. Run the server and the client locally. Open the client in two tabs (A
   and B) and walk each a few tiles so they are away from the spawn.
2. Stop the server (Ctrl-C in its terminal).
3. Wait 5 s, then start it again with `cargo run -p lambdaria-server`.

**Expected**
- While the server is down, both tabs show "No connection. Trying again…" in
  place of the count.
- After the restart, both tabs show the count ("2 around") again without a
  page reload, within the reconnect backoff (1 s, 2 s, 4 s, ... capped at
  30 s).
- Each tab shows exactly two characters: itself and the other tab (the
  fresh snapshot). No character is left where a guest stood before the
  restart (no ghosts), and the old guests come back on the spawn area
  with freshly drawn names. A name may repeat an old one (or the other
  tab's) by chance: names are not unique (ADR 012).
- Both tabs can walk and see each other walk again.

## 6. The 51st guest lands in "Plaza 2" (local)

The plaza cap is 50 (`Settings::default().plaza_cap` in
`crates/server/src/lib.rs`). There is no environment variable to lower it
for a run, and the client does not show the plaza number, so this check uses
the real cap and reads the server logs.

**Steps**
1. Start the server locally and keep its terminal visible. Start the client
   and open it in one tab: that is guest 1.
2. In that tab, open the devtools console and open 50 more connections:
   ```js
   window.guests = Array.from({ length: 50 }, () => new WebSocket("ws://127.0.0.1:8080/ws?lang=en"));
   ```
3. Read the last lines of the server log within 2 minutes: the server
   closes connections that send nothing for 120 s (`idle_timeout`).
4. Close them with `guests.forEach((ws) => ws.close())` and read the log
   again; then wait 60 s more.

**Expected**
- Guests 1 to 50 log `guest joined lang="en" plaza=1 members=1` up to
  `guest joined lang="en" plaza=1 members=50`.
- Guest 51 logs `opened a plaza lang="en" plaza=2`, then
  `guest joined lang="en" plaza=2 members=1`.
- The game tab shows the 49 other Plaza 1 sockets as idle characters
  around the spawn, and never guest 51 (each plaza sees only its own
  members).
- On close, the log shows `guest left ...` lines until both
  plazas are empty: `guest left lang="en" plaza=1 members=0` and
  `guest left lang="en" plaza=2 members=0`. The lines of plaza 1 and plaza 2 may
  interleave, and either plaza may empty last. 60 s later the log shows
  `closed an empty plaza lang="en" plazas=1`.
- The logs show only counts: no names, positions or message contents.

The same rule with a cap of 2 runs in CI:
`cargo test -p lambdaria-server --test it plaza::fifty_first_goes_to_plaza_2`.

## 7. Visual comparison

Compare only what spec section 11 approves in each reference. From M1.5 the
references are the isometric ones; the top-down `cena-32x32.png` and
`proporcoes-personagens.png` are history only.

**Steps**
1. On staging, desktop browser at 100% zoom, take a screenshot of the plaza
   with at least two guests, one of them walking. Take one more at night
   (the browser's local clock between 19:30 and 05:30, or the OS clock or
   the browser's time zone changed) and one on a phone. Take the same of
   the study room.
2. Compare them with `docs/images/isometric/village-desktop.png`,
   `village-phone.png` and `academy-interior.png`, as in item RF5 of
   [`m1-5-isometric.md`](m1-5-isometric.md).

**Expected**
- Tiles are 2:1 diamonds of 64×32 px at 1:1, drawn by code; every object
  stands on the tiles of its footprint (only roofs, canopies and effects
  go past it).
- The layer of life moves: chimney smoke, swaying trees, fountain jets,
  water sparkles; at night, lamps and windows light up with a glow, and
  cream walls do not turn blue.
- Characters are about 40×66 px, with a round head, dot eyes with a white
  and a highlight, blush, a small smile and a dark outline; varied hair,
  skin tones, caps, glasses and beards; the name above each player.
- Fail if anything copies a specific game's characters, faces, palette or
  interface (authorship rule, spec 11).

## 8. Protocol

### 8a. `/health` (staging)

**Steps**
1. `curl https://api-staging.lambdaria.dev/health`

**Expected**
- `{"content":"ok","content_version":18,"db":"ok","protocol":2,"status":"ok","version":"0.1.0"}`
  (the version follows the server crate and does not change between deploys;
  `content` is `ok`, `lessons-only` or `off`, and `content_version` is the
  active content version, `null` when there is no catalog). The page on
  staging shows the place's name and the count, no connection text.

### 8b. An open protocol-1 tab asks for a reload (local) - RETIRED

Retired by PR #59 (commit a037230): the server no longer sends the reload
notice, so there is nothing to check. Do not run this item; the number stays
so the old results still line up.

Staging has run protocol 2 since #21, so the v1 to v2 deploy is replayed
locally with the last protocol-1 commit, `e17b6f6`, in the same order as the
real deploy: server first, then client (`docs/deploy.md`).

**Steps**
1. Check out the old build next to the current one:
   `git worktree add ../lambdaria-v1 e17b6f6`
2. In `../lambdaria-v1`, run `cargo run -p lambdaria-server` and
   `cd crates/client && trunk serve`. Open http://127.0.0.1:8081: it shows
   "Connected (protocol 1)". Keep this tab open.
3. Deploy the server: stop the v1 server (Ctrl-C) and, in the current
   checkout, run `cargo run -p lambdaria-server`.
4. Watch the open v1 tab for up to 30 s (its reconnect backoff).
5. Deploy the client: stop the v1 `trunk serve`, run `trunk serve` in the
   current checkout's `crates/client`, and reload the tab.
6. Clean up: `git worktree remove ../lambdaria-v1`. The v1 build leaves
   untracked files there (`target/`, `crates/client/dist/`), so Git may
   refuse; then run `git worktree remove --force ../lambdaria-v1`.

**Expected**
- After step 3 the tab shows "Offline. Retrying…", then, once it
  reconnects, **"The game was updated. Please reload the page."** (in
  Portuguese: "O jogo foi atualizado. Recarregue a página."; key
  `status-must-reload`), and it stops retrying.
- After the reload in step 5 the tab shows "Connected (protocol 2)" and
  the plaza.

The server side of this is also covered in CI by
`m0_tab_is_told_to_reload` in `crates/server/tests/it/ws.rs`.
