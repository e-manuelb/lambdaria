# M2 manual test: accounts and chat

**Purpose.** The checks of M2 (GitHub accounts, chat, mute, block, report,
data export and deletion, retention, legal pages) that automated tests can't
do: real browsers, a real database, the server's logs and a real deploy.
They are the plan's Review Focus 1-5, 7 and 8
(`docs/superpowers/plans/m2-accounts-chat.md`); items 6 (visual fidelity)
are the Designer's, with the screenshots of part B. QA runs this list at
every M2 delivery, **together with the M1 and M1.5 lists**
([`m1-presence.md`](m1-presence.md), [`m1-5-isometric.md`](m1-5-isometric.md)).
An item passes only if every **Expected** line holds. Mark each `[ ]` with
`P` (pass) or `F` (fail, and a note).

```
Tested SHA:
Tester:
Date:
Release .wasm size (gzip -9): M1.5 = ___ / M2 = ___
```

See also [`m1-6-top-down.md`](m1-6-top-down.md): the M1.6 checklist, which
reruns parts A and B of this list on the top-down client.
Next: the M3 lessons checklist, [`m3-lessons.md`](m3-lessons.md), which
reruns parts A and B of this list.

**Parts.** A: local, with the `dev-login` build and the dev database (QA).
B: staging (QA, guests only: the QA bot has no allowlisted GitHub account).
C: the owner's 5-minute login test on staging. D: rollback rehearsal (needs
the owner's OK).

---

## A. Local

### A0. Setup

You need Docker (for PostgreSQL), `psql` access through it, Trunk and two
browser profiles (or one normal and one private window): the session cookie
is per browser, so each signed-in player needs their own profile. Below,
**Alice** and **Bob** are two dev accounts (A and B) and **Guest** is a third
browser with no sign-in. Alice and Bob both pick Portuguese in the first-login
screen unless a step says otherwise.

From the repository root:

```sh
# 1. The dev database (PostgreSQL on 127.0.0.1:5432, throwaway password).
docker compose -f deploy/dev/compose.yml up -d

# 2. A shell for SQL; the steps below call it "psql".
docker compose -f deploy/dev/compose.yml exec db psql -U lambdaria -d lambdaria
```

```sh
# 3. The server, with dev-login, the log kept in a file. The server applies
#    the migrations itself at startup. The wait is 0 so new accounts can chat
#    (item A3.5 restarts it with the real 24 h).
export DATABASE_URL=postgres://lambdaria:lambdaria-dev@127.0.0.1:5432/lambdaria
export LAMBDARIA_CLIENT_ORIGIN=http://127.0.0.1:8081
export LAMBDARIA_LOGIN_ALLOWLIST='*'
export LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS=0
cargo run -p lambdaria-server --features dev-login 2>&1 | tee /tmp/lambdaria-m2-server.log
```

```sh
# 4. The client, in a second terminal (it connects to ws://127.0.0.1:8080/ws;
#    LAMBDARIA_WS_URL must be unset in this terminal).
unset LAMBDARIA_WS_URL
cd crates/client && trunk serve   # then open http://127.0.0.1:8081
```

Signing in as a dev user: open `http://127.0.0.1:8081/?dev`. The entry screen
then also shows a "Test login (local only)" field (Portuguese: "Login de teste
(só local)"). Tick the 16+ box, type `alice` and press "Sign in with test
login": the button waits for both. Bob is `bob`, in the other profile. Dev
users skip only GitHub, and go straight to the first-login card (name,
language, track, terms). A release build has no such field.

Table names used below: `accounts`, `auth_identities`, `sessions`,
`messages`, `mutes`, `blocks`, `reports`, `report_messages`.

- [ ] **A0.1** The server log shows `database ready, migrations applied` and
  `listening`. In `psql`, `\dt` lists the eight tables above plus
  `_sqlx_migrations`, and `select version from _sqlx_migrations order by 1;`
  lists the migrations of `crates/server/migrations/`.
  `curl -s http://127.0.0.1:8080/health` answers `"db":"ok"` and
  `"protocol":2`.

### A1. Login security (Review Focus 1)

1. **Allowlist fails closed.** Stop the server, unset the allowlist
   (`unset LAMBDARIA_LOGIN_ALLOWLIST`) and start it again. Run
   `curl -i 'http://127.0.0.1:8080/auth/dev?login=mallory'`.
   **Expected:** `403`, no `Set-Cookie`; `select count(*) from auth_identities
   where login = 'mallory';` is 0. Put `LAMBDARIA_LOGIN_ALLOWLIST='*'` back
   and restart. **Also:** with an explicit list that does not hold the fake
   user's id, the same request is `403` (fake users have negative ids, so
   `LAMBDARIA_LOGIN_ALLOWLIST=12345` refuses every dev user).
   - [ ] A1.1
2. **Cookie flags.** Sign in as Alice (`/?dev`). In devtools, Application >
   Cookies > `http://127.0.0.1:8080`.
   **Expected:** a cookie named `__Host-lambdaria_session` with `HttpOnly`,
   `Secure`, `SameSite=Lax`, `Path=/`, no `Domain`. In `psql`,
   `select encode(token_hash, 'hex'), expires_at from sessions;` shows a
   64-character hex hash, not the cookie's value, and `expires_at` is about 30
   days ahead.
   - [ ] A1.2
3. **Origin check.**
   `curl -i -X POST -H 'Origin: https://evil.example' http://127.0.0.1:8080/auth/logout`
   and
   `curl -i -H 'Origin: https://evil.example' -H 'Connection: Upgrade' -H 'Upgrade: websocket' -H 'Sec-WebSocket-Version: 13' -H 'Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==' http://127.0.0.1:8080/ws`
   **Expected:** both `403`. The same `POST` with
   `-H 'Origin: http://127.0.0.1:8081'` is `204`.
   - [ ] A1.3
4. **OAuth state.** The GitHub flow needs an OAuth app, which QA does not
   have, but its refusals can be checked with placeholder settings (no
   request to GitHub is made). Restart the server with
   `LAMBDARIA_GITHUB_CLIENT_ID=local-placeholder` and
   `LAMBDARIA_GITHUB_CLIENT_SECRET=local-placeholder` set. Then
   `curl -i 'http://127.0.0.1:8080/auth/github/callback?code=x&state=wrong'`
   (no state cookie) and
   `curl -i 'http://127.0.0.1:8080/auth/github/callback?code=x'` (no state).
   **Expected:** each is a redirect to `http://127.0.0.1:8081/?login=failed`
   with no session cookie, and `select count(*) from accounts;` does not
   change. With the placeholders removed, the same calls redirect to
   `?login=unavailable`. (The cancelled path needs a real state cookie from
   a GitHub round trip; its screen is checked in A1.5 and in part C.)
   - [ ] A1.4
5. **Entry screen error states.** Open each of
   `http://127.0.0.1:8081/?login=cancelled`, `?login=not_allowed`,
   `?login=unavailable`, `?login=failed` (add `&lang=en` for English).
   **Expected:** a banner with the matching text, for example
   "You cancelled the GitHub sign-in. Try again or play as a guest." (the first
   one is informational, the others are errors); the address bar loses the
   `login` parameter after it shows, so a reload does not show it again.
   - [ ] A1.5
6. **No dev route in a release build.** Build and run the server without the
   feature (`cargo run -p lambdaria-server`, same variables).
   `curl -s -o /dev/null -w '%{http_code}\n' 'http://127.0.0.1:8080/auth/dev?login=alice'`
   **Expected:** `404`. Go back to the `--features dev-login` run afterwards.
   - [ ] A1.6

### A2. First login

1. Sign in as Alice (first time). **Expected:** the first-login card: "Hi,
   alice!", a name field, language (PT or EN), track (ten tracks) and the
   terms box, with links to the privacy policy.
2. Try the name `a`, then `x  y` (two spaces), then `x/y`, then `asshole`.
   **Expected:** a message under the field each time ("The name needs at
   least 2 characters.", "The name can't have two spaces in a row.", "Use
   only letters, digits, spaces and _ - .", and, for `asshole`, "That name
   isn't allowed. Pick another one."). The first three keep "Start"
   unavailable; `asshole` is only refused by the server after you press
   Start, and the message shows under the field. The field stops at 16
   characters (`maxlength=16`), so a longer name cannot be typed.
3. Use the name `Alice`, language PT, any track, tick the terms, press
   Start. **Expected:** the plaza opens; Alice's name is above her
   character.
   `select display_name, lang, track, age_confirmed_at, terms_version,
   terms_accepted_at, profile_done_at from accounts;` shows the row with all
   columns filled and `terms_version` `2026-12-28`.
4. Repeat for Bob (`bob`, name `Bob`, PT).
   - [ ] A2.1 - A2.4 (one box for the four steps)

### A3. Chat (Review Focus 2)

Alice and Bob stand in "Plaza 1" (Portuguese). Guest opens
`http://127.0.0.1:8081/?lang=pt`, ticks "I am 16 or older" (both buttons of the
entry screen stay disabled until then) and picks "Play as guest" (Portuguese:
"Jogar como convidado").

1. **Basic delivery.** Alice writes `oi do local 1` in the chat panel and
   presses Enter.
   **Expected:** the line appears in the chat panel of Alice, Bob and Guest,
   and a speech bubble appears over Alice's name pill in all three views. The
   bubble fades after 6 s plus 40 ms per character, at most 10 s (here about
   6.5 s). Row in the database:
   `select room, text from messages order by id desc limit 1;` gives
   `plaza:pt:1`, `oi do local 1`.
   - [ ] A3.1
2. **Guests read, cannot write.** In Guest's panel.
   **Expected:** the lines of A3.1 are visible; the field is locked with
   "Sign in with GitHub to chat. As a guest you can only read." and a Sign in
   button; no way to send. Guest also does not send typing dots.
   - [ ] A3.2
3. **Length limit (200 characters).** Copy 200 characters:
   `printf 'a%.0s' {1..200} | pbcopy` (zsh; on Linux pipe to `xclip` or
   paste from a file) and paste it into Alice's field; send. Then paste 201
   (`{1..201}`).
   **Expected:** 200 goes through (`select char_length(text) from messages
   order by id desc limit 1;` is 200, and the bubble shows at most three
   lines); 201 is not sent: the panel says "A message needs 1 to 200
   characters." (or the field stops at the limit), Bob and Guest see nothing
   and `select count(*) from messages;` did not grow.
   - [ ] A3.3
4. **Rate limit and waiting period.** Alice sends six short messages as fast
   as she can (within 10 s).
   **Expected:** the first five go through; the sixth is refused with "Slow
   down! Wait N s to send another." (N from 1 to 10), Bob does not see it.
   After N seconds the next message goes through. Then open Alice in a second
   tab (same profile) and send from both: the limit counts both tabs
   together (five in 10 s in total).
   **Flood close:** pressing Enter on a refused message does not get here,
   because the client waits out the countdown before it sends again. The
   close needs forged `say` frames: from a raw WebSocket client (for
   example `websocat` with Alice's session cookie, or the devtools console
   of Alice's tab, using `new WebSocket("ws://127.0.0.1:8080/ws")` from the
   page so the cookie goes along), send `{"type":"say","text":"x"}` over and
   over (every 100 ms) for more than 5 seconds after the limit is reached.
   **Expected:** the server closes the connection with code 1008 ("rate
   limit"); the server log says `closing a client flooding the chat`. The
   game tab, if it was the one used, shows "No connection. Trying again…" and
   reconnects by itself.
   - [ ] A3.4
5. **Waiting period for new accounts.** Stop the server and start it with
   `unset LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS` (24 h is the default). Reload
   Alice. In `psql`, `update accounts set profile_done_at = now() where
   display_name = 'Alice';`, reload Alice again.
   **Expected:** in place of the field the panel says "You can write here
   tomorrow at 14:07." (Portuguese: "Você poderá escrever aqui amanhã às
   14:07."), with the hour of your own clock; nothing reaches Bob. An
   account that has not finished its first chapter either reads "You can
   write here tomorrow at 14:07, after your 1st chapter." and has a "Study"
   button, which opens the lessons; with the wait over and the chapter
   missing it reads "You can write here after your 1st chapter.", with the
   same button. When the hour comes the field opens by itself. Backdate:
   `update accounts set profile_done_at = now() - interval '25 hours' where
   display_name = 'Alice';`, reload: chat opens.
   Put `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS=0` back and restart before the
   next items (Bob's profile was done a moment ago and would be locked).
   - [ ] A3.5
6. **Word filter, PT and EN.** Alice sends `você é um babaca`, `you are an
   asshole`, `you are an a55hole`, `0t4rio` and `o computador é bom` (the
   word lists are `crates/server/filters/pt.txt` and `en.txt`; both apply in
   every room).
   **Expected:** the listed words arrive masked with one bullet per letter
   (`••••••`, `•••••••`, and so on) in the panel and bubble of all three
   views, and the database stores the masked text; `computador` is left
   alone (the filter matches whole words only); the message is not refused.
   - [ ] A3.6
7. **Invisible characters.** Put text with a zero-width space in the
   clipboard: `printf 'hel\xe2\x80\x8blo' | pbcopy`, paste, send.
   **Expected:** it shows as `hello`, the stored text has no hidden
   character: `select text, char_length(text) from messages order by id desc
   limit 1;` gives `hello`, 5. Then a message made only of invisible
   characters: `printf '\xe2\x80\x8b\xe2\x80\x8b' | pbcopy`, paste, send. **Expected:**
   refused as an empty message (nothing sent, `messages` did not grow). Also
   try a right-to-left override, `printf 'ab\xe2\x80\xaecd' | pbcopy`:
   **Expected:** shows `abcd`, the override is gone.
   - [ ] A3.7
8. **Typing indicator.** Bob types in his field (does not send). In Alice's
   view, look at Bob's name pill.
   **Expected:** three animated dots appear over it within a moment, stay
   while Bob keeps typing, and disappear about 5 s after his last key, at
   once if he sends the line (the line takes the dots' place). Clearing the
   field sends no stop frame, so the dots still expire only about 5 s after
   the last key. Guest's keystrokes (locked field) show nothing. Mute Bob (A5):
   Alice no longer sees his dots.
   - [ ] A3.8
9. **Rooms and languages.** (a) Alice walks to the door of the study room (the
   plaza door at (10, 12)) and goes in; Bob stays on the plaza. Alice writes
   `so na sala`. **Expected:** the chat panel of Alice is titled for the room;
   "Alice arrived in the room" shows to the others already in that room
   (not in Alice's own panel; to see it, have another player in the room
   first); Bob and Guest, on the plaza, do not get the line;
   `select room from messages order by id desc limit 1;` is `study:pt:1`.
   (b) Open another Guest at `http://127.0.0.1:8081/?lang=en`, tick the 16+
   box and "Play as guest". **Expected:** it lands in an English plaza ("Plaza 1", badge EN,
   status in English); it sees none of Alice's or Bob's lines, and they do not
   see it.
   - [ ] A3.9
10. **Chat log size.** Not checked by hand (the panel keeps the latest 100
    lines; covered by unit tests).

### A4. Player card, message menu

1. Click (tap) Bob's character in Alice's view.
   **Expected:** the player card opens beside him (a sheet at the bottom on a
   phone-sized window): portrait, name, "At Lambda Plaza" (or the room's
   name), the button "Wave to Bob", and "Mute", "Block" and "Report" side by
   side (a screen reader says "Mute Bob", "Block Bob", "Report Bob"). Esc,
   Close or a tap outside closes it.
   Press "Wave to Bob": the card closes and Bob and Guest see Alice wave.
   Open the card again (window at least 700 x 480), press the HUD's "Wave"
   and at once the card's: only the first goes out and the card stays open.
   On a phone-sized window the HUD's "Wave" and "Dance" are hidden while the
   card is open, with the chat open or closed, and come back when it closes.
   On its side (under 480 px high) the minimap and the chat hide with them,
   also when the window gets that size with the card already open; the chat
   comes back at the line it was at.
   There the "Chat" button shows beside the card, also when the chat was
   already open, and counts the lines that come meanwhile. (From 700 px of
   width a card at the far left can cover the button, which is a known limit;
   Enter still works.) Press it, or Enter:
   the card closes and the chat is there, with what you had written. (The
   button also puts the cursor in the field from 700 px of width; Enter
   always does.) On a taller window the card and the chat stay together.
2. In the chat panel, press the "..." button of a line from Bob.
   **Expected:** a menu with "Mute Bob", "Block Bob" and "Report message".
3. In Guest's view, open Bob's card.
   **Expected:** "Wave to Bob", "Mute" (a screen reader says "Mute Bob for
   this visit") and the note "To block or report, sign in with GitHub." with
   "Sign in". The message menu has "Mute Bob for this visit" and the same
   note.
4. In Alice's view, open Guest's card.
   **Expected:** "Wave to ..." and "Mute" only: a guest has no account to
   block or report. Mute and Unmute work and show their toasts.
   With the network slowed down, "Block" and "Report" are there at first but
   disabled, and go away when the server's answer comes. On Bob's card they
   turn on instead, in the same place. With the server's answer blocked (or
   none within 4 seconds) they turn on too.
   A block without that answer, on Bob: reload Alice's page (it must not know
   yet who Bob is; he is neither muted nor blocked) and block the requests to
   `/build/profile/` in the browser's tools. Open Bob's card, press "Block"
   and open the card again.
   **Expected:** no toast, and the card does not say that Bob is blocked: it
   has "Unmute", "Unblock" and "Report", and no wave. Let the requests
   through, close the card and open it again: the toast "You blocked Bob."
   comes, and the card says "You blocked Bob. You don't see their messages or
   bubbles." with "Unblock" and "Report". Press "Unblock".
   The same on Guest: reload, block the requests, open Guest's card, press
   "Block", let the requests through, open the card again and press "Mute".
   **Expected:** the only toast is that you muted them, and the card, opened
   again, has "Wave to ..." and "Unmute" only. Press "Unmute".
5. In Alice's view, open Bob's card and press "Mute", then open it again.
   Repeat in a phone-sized window, upright (390 x 844) and on its side
   (844 x 390).
   **Expected:** the toast lies beside the card, or above it, and never
   covers it. The card's buttons are whole as soon as it opens; on a low
   screen only what is between the name and the buttons scrolls, and its
   last line fades until you reach the end. When all of it fits, nothing
   fades.
   With the keyboard: Tab to "Mute" and press Enter; the card closes, and
   the focus goes back to the page, as after Esc or Close.
   - [ ] A4.1 - A4.5 (one box)

### A5. Mute, block, report (Review Focus 4)

Use the card or the line menu. The card's buttons say only "Mute", "Unmute",
"Block", "Unblock" and "Report"; the menu's texts are longer.

1. **Mute.** Alice mutes Bob ("Mute"). Toast: "You muted Bob and no longer
   see their messages." Bob writes `mute test`.
   **Expected:** Alice sees neither the line nor the bubble nor Bob's
   gestures; Bob sees Alice's lines as before and nothing tells him he is
   muted; Guest sees Bob. `select count(*) from mutes;` is 1. Open Alice in a
   second tab: Bob is hidden there too (the account's mute follows every tab
   and device); reload keeps it. "Unmute" brings his lines back.
   - [ ] A5.1
2. **Mute follows through doors.** Mute Bob, then Alice goes through the study
   room door and back, and Bob does the same.
   **Expected:** the mute holds in the study room and the plaza.
   - [ ] A5.2
3. **Guest mute.** Guest mutes Bob (card > "Mute"; toast "You
   muted Bob until you leave the game.").
   **Expected:** Guest stops seeing Bob's lines; `select count(*) from
   mutes;` does not change; after Guest reloads the page it is back on
   the entry screen (the guest mute is not kept), and after "Play as guest"
   again Bob is audible.
   - [ ] A5.3
4. **Block.** Alice blocks Bob (toast "You blocked Bob."). Both write a line.
   **Expected:** neither sees the other's lines, bubbles or gestures (both
   ways; their characters still show and walk); Bob's card in Alice's view
   says "You blocked Bob. You don't see their messages or bubbles." with
   "Unblock" and "Report" and no wave; `select count(*) from blocks;` is 1.
   Unblock: everything returns. Guest has no block button.
   Then "Mute", "Block" and "Unblock" Bob in a row: the toast "You unblocked
   Bob." shows, and his card, without a reload, offers "Unmute" and "Block":
   the mute is still on.
   - [ ] A5.4
5. **Report.** Bob writes three lines, Alice one, Bob one more (`last line`).
   Alice opens the "..." menu on `last line` > "Report message".
   **Expected:** the dialog shows "Report message", the question "What is the
   problem?" with nothing picked and Send off, an optional details field
   (up to 300 characters), "Also mute Bob" ticked by default and the note
   "Moderators see this message and the ones before it in the conversation."
   Close it: Enter opens the chat. Asked for from the keyboard instead (Tab
   to the "..." button) and closed with Esc, the focus is back on that
   button, with its ring. Open it again, pick "Insults or harassment", type
   `rude` as details, send. Toast: "Report sent. Thank you!"; Bob is muted
   for Alice (the box was ticked). Then, in `psql`:

   ```sql
   select id, room, message_id, details, status, created_at
     from reports order by id desc limit 1;
   select report_id, message_id, account_id, text, sent_at
     from report_messages
    where report_id = (select max(id) from reports) order by message_id;
   ```

   **Expected:** one `reports` row with room `plaza:pt:1`, the `message_id` of
   `last line`, details `rude`, status `open`; `report_messages` holds the
   reported line and the ones before it in that room (Alice's line too: other
   players' lines are part of the context), oldest first.
   **Context limits:** make 25 older lines with
   `insert into messages (room, account_id, text) select 'plaza:pt:1',
   (select id from accounts where display_name = 'Bob'), 'filler ' || g
   from generate_series(1, 25) g;` then have Bob send `newest` and report it:
   **Expected:** the context is the message plus at most 20 before it
   (21 rows). Backdate some lines with `update messages set created_at =
   now() - interval '45 minutes' where text like 'filler%';` and report
   again: **Expected:** lines older than 30 minutes before the reported one
   are left out. A report of a player (card > "Report", no message) also
   works and copies the room's 20 latest lines of the last 30 minutes. Its
   details carry Bob's repository link only when his card showed it: with
   Bob blocked the card shows none, and none is sent.
   Guests have no report button.
   - [ ] A5.5
6. **Report limit.** File ten reports within an hour (the card's report works
   repeatedly), then an eleventh. **Expected:** the eleventh is not stored
   (`select count(*) from reports where reporter_id = (select id from
   accounts where display_name = 'Alice');` stays 10) and the dialog does not
   report success.
   - [ ] A5.6
7. **Forged targets (optional, needs a WebSocket client).** Not covered by
   hand; the server's tests cover reports of oneself, of guests and of
   messages from another room.

### A6. Profile, export, deletion, lists of muted and blocked

1. **Profile.** In Alice's view press the account button in the HUD (shows
   the first letter of her name). **Expected:** a window with her name, "via
   GitHub · @alice" and four tabs. "You" has her path and "People you muted";
   "Look" the colors of the interface; "Safety" has "People you blocked" and
   "Sign out"; "Your data" has "Download my data", the privacy policy, the
   terms and "Delete my account". The arrows move between the tabs; Esc closes
   it and the focus is back on the button.
2. **Sign out.** On "Safety" press "Sign out". **Expected:** back to the entry screen with
   "You signed out."; `select count(*) from sessions;` dropped by one; the
   cookie is gone. Sign in as Alice again (`/?dev`, `alice`).
3. **Muted and blocked lists, with a player who left.** Alice mutes Bob. Bob
   closes his tab (he has left the room). Alice reloads and opens the profile.
   **Expected:** "You" lists Bob with an "Unmute" button, though he is not in
   the room, and "Safety" does not list him. Press "Unmute": the row
   disappears (the empty list says "You haven't muted anyone."), `select
   count(*) from mutes;` is 0. Repeat with a block (Bob must be back at
   least once to be blocked): Bob is on "Safety" with "Unblock", not on
   "You"; the empty list says "You haven't blocked anyone.", `blocks` row
   removed. When Bob comes back, he and Alice hear each other again.
4. **Export.** On "Your data" press "Download my data".
   **Expected:** a file `lambdaria-export-<id>.json` downloads. Inspect it
   (`jq 'keys' lambdaria-export-*.json`): `account`, `blocks`, `exported_at`,
   `identities`, `messages`, `mutes`, `report_context_lines`, `reports_filed`,
   `sessions`. It holds Alice's profile, identity (the fake login), session
   times (no token or hash), the mutes and blocks she made, every message
   she still has (`jq '.messages | length'` equals `select count(*) from
   messages where account_id = <her id>;`), the reports she filed. It does not
   hold the mutes or blocks others made of her, reports about her, or other
   players' lines. Opening `http://127.0.0.1:8080/me/export` while signed out
   is `401`; from a page of another origin it is `403`.
5. **Delete, with the second confirmation.** Before deleting, note Alice's id
   and make sure the three kinds of data exist: Alice wrote messages, she
   muted and blocked Bob, she filed a report about Bob, and Bob filed a report
   about Alice (on Alice's card, "Report"). In an interactive `psql`:
   `select id from accounts where display_name = 'Alice';` then
   `\set aid <that id>`.
   On "Your data" press "Delete my account". **Expected:** a second step,
   "Delete your account?", saying what is deleted and "This cannot be
   undone.", with "Backups may keep a copy for up to 30 days.", a box to tick,
   "Cancel" and "Delete my account", which is off until the box is ticked.
   Cancel changes nothing and goes back to the profile. Tick the box and press
   "Delete my account" (the button then shows that it is working). **Expected:** the entry screen with "Your account was
   deleted and you were signed out."; Alice's other tab is disconnected
   (closed with no error); the server log has `deleted an account` with a
   `connections` count and no id. Check the data:

   ```sql
   select count(*) from accounts        where id = :aid;                       -- 0
   select count(*) from auth_identities where account_id = :aid;               -- 0
   select count(*) from sessions        where account_id = :aid;               -- 0
   select count(*) from messages        where account_id = :aid;               -- 0
   select count(*) from mutes  where muter_id = :aid or muted_id = :aid;       -- 0
   select count(*) from blocks where blocker_id = :aid or blocked_id = :aid;   -- 0
   select count(*) from reports where reporter_id = :aid;                      -- 0 (her own reports go)
   select id, reported_id from reports order by id;     -- Bob's report about her stays, reported_id NULL
   select report_id, account_id, text from report_messages order by report_id;
   -- her lines in other reports' context stay, account_id NULL (until those reports go)
   ```

   **Expected:** the counts above; the report Bob filed about her survives
   with `reported_id` NULL, and her lines in its context stay with
   `account_id` NULL. Bob's own data is untouched. Signing in as `alice`
   again creates a new account with a new id and the first-login card.
6. **Look.** On "Look" pick "Night", then "Light". **Expected:** the
   interface changes at once, and the choice is still there after a reload.
   After "Sign out", the entry screen follows the sky again.
   - [ ] A6.1 - A6.6 (mark each step)

### A7. Legal pages

Open `http://127.0.0.1:8081/#privacy` and `http://127.0.0.1:8081/#terms`,
once with `?lang=pt` and once with `?lang=en` (put the query before the
`#`, e.g. `/?lang=en#terms`), and from the entry screen's "Privacy" and
"Terms of use" links (Portuguese: "Privacidade", "Termos de uso") and from
the first-login card.
**Expected:** a long-text page in the chosen language (the text of
`docs/legal/privacy.<lang>.md` and `terms.<lang>.md`), with a title, the
date of the last change, a short list, and a "Back" link that returns to
where you were. No draft notice and no blank to fill; the only e-mail address
is privacy@lambdaria.dev. Readable on desktop and a phone-sized window; no
Portuguese text on the English page or the reverse.
- [ ] A7.1 PT privacy, PT terms
- [ ] A7.2 EN privacy, EN terms

### A8. Retention (Review Focus 5)

The retention job runs once when the server starts and then every hour. It
deletes messages older than 30 days and reports nobody decided after 90 days
(with their context copy); ADR 048 has the other periods.
1. Make three messages and a report exist (A3, A5). Ids have gaps after
   deletions, so pick explicit ids first: `select id from messages order by
   id limit 2;` (call them `m1` and `m2`) and `select max(id) from reports;`
   (`r`). Then in `psql`:
   `update messages set created_at = now() - interval '31 days' where id =
   <m1>;` and
   `update messages set created_at = now() - interval '29 days' where id =
   <m2>;` and
   `update reports set created_at = now() - interval '91 days' where id =
   <r>;`.
2. Stop and start the server (same command and log file as A0, with `tee -a`).
**Expected:** one log line `retention` per rule, among them `rule="chat
messages" rows=1` and `rule="reports" rows=1` (counts only); the 31-day-old message is gone, the
29-day-old one is still there; the old report and its `report_messages` rows
are gone (`select count(*) from report_messages where report_id = <its id>;`
is 0). Without a restart, the same happens at the next hourly tick.
- [ ] A8.1

### A9. Logs carry no personal data (Review Focus 5)

Use a run that covers a full chat session: sign-in of Alice and Bob, chat,
mute, block, report, export and deletion (A2 to A6), started with the log in
a file as in A0. For a stronger run, also repeat it with `RUST_LOG=debug` in
the environment. Choose a unique message text for the test, for example
`zebra-needle-7431`, send it in the chat and also use it as report details.
Then, in another terminal:

```sh
LOG=/tmp/lambdaria-m2-server.log
# 1. The message text and the report details: no hit.
grep -c 'zebra-needle-7431' "$LOG"
# 2. Names, logins and the e-mail-like strings: no hit.
grep -n -i -E 'alice|bob|mallory' "$LOG"
grep -n -E '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}' "$LOG"
# 3. Account ids (get them from psql before deleting; here 1 and 2):
grep -n -E 'account[_ ]?id|user[_ ]?id|(^|[^0-9])(1|2)([^0-9]|$)' "$LOG" | grep -v -E 'protocol|version|port|addr'
# 4. The session token and the OAuth state: copy the cookie value from
#    devtools, then
grep -c '<cookie value>' "$LOG"
# 5. Client addresses: only the server's own bind address may appear.
grep -n -E '127\.0\.0\.1|::1' "$LOG"
```

**Expected:** items 1, 2 and 4 print `0` or nothing; item 3 prints nothing
that is an account id (counts such as `connections=2` or `messages=1` are
fine; under `RUST_LOG=debug` the grep also matches SQL text with column names
such as `account_id`, which is fine: only values count, that is a text, a
name, an id, the cookie or an address); item 5 shows only the `listening addr=0.0.0.0:8080` startup line (or
nothing). The log lines you do see are fixed texts and counts (`client
connected`, `chat counts`, `signed in`, `exported an account's data`, ...).
Any hit with a text, a name or an id is a fail: write the line in the note.
- [ ] A9.1 default level
- [ ] A9.2 `RUST_LOG=debug` (optional, stronger)

### A10. M1 and M1.5 on the local build

Run the local items of [`m1-presence.md`](m1-presence.md) (5, 6; 8b is retired) once on
this build. Guests still connect with `DATABASE_URL` unset
(`/health` says `"db":"off"`).
- [ ] A10.1

### A11. A mute and a ban land on an open browser (M9 Task 10)

The server reads the sanctions again every 30 s, so a row added by hand
lands on an open browser within that time. Alice is in the plaza with the
chat open and half a sentence typed. The SQL uses her GitHub login:

```sql
INSERT INTO sanctions (account_id, kind, rule, message, starts_at, ends_at)
SELECT account_id, 'chat_mute', 'harassment', 'Be kind.', now(), now() + interval '2 minutes'
FROM auth_identities WHERE login = 'alice';
```

- [ ] A11.1 **A mute.** Expected: the field closes with the end in this
  computer's time and "See why". The dialog shows the reason, the end, the
  message and "A person made this decision". Esc closes it and the focus is
  back on "See why".
- [ ] A11.2 **Its end.** Wait, with the dialog open. Expected: the dialog
  closes and the field opens by itself, with the half sentence still in it and
  the focus on it. With the focus somewhere else on the page, it stays there.
- [ ] A11.3 **Lifted.** Add the mute again with `interval '1 day'`, wait for
  it, then `UPDATE sanctions SET lifted_at = now() WHERE lifted_at IS NULL;`.
  Expected: the field opens, with no other notice.
- [ ] A11.4 **A ban.** Run the `INSERT` with `'ban'` and `interval '5
  minutes'`. Expected: the ban screen replaces the game, with the reason, the
  end and the message; never "the game was updated". Esc does nothing. In the
  devtools' Network tab no new WebSocket is tried.
- [ ] A11.5 **Reload.** Expected: the ban screen again, with no plaza first.
- [ ] A11.6 **As a guest.** Press "Play as a guest". Expected: the plaza,
  with a guest's name and no chat. The account button offers "See my ban",
  which goes back to the ban screen. The chat's locked row, a player's card,
  the lessons and the dock say "Your account is banned" with the same button,
  and never "Sign in".
- [ ] A11.7 **Projects.** With projects linked on two tracks, press "Hide
  project links", then "Unlink my projects". Expected: a line under the
  button tells how the first went, and that button goes off. The second
  opens a card in its place, with the focus on "Cancel": Esc or "Cancel" closes
  it and the focus is on the button again. "Unlink" in the card: a line tells
  how it went, and both buttons are off. In `build_projects` the rows first
  have `show_on_profile` false and are then gone. After a reload, "Hide
  project links" says there is no linked project. With the server stopped,
  each says "That did not work. Try again." and stays on.
- [ ] A11.8 **Its end.** Stay on the ban screen until the end. Expected: the
  plaza opens by itself, as Alice.
- [ ] A11.9 **No server.** Stop the server and reload. Expected: the entry
  screen; "Play as guest" waits and says the server did not answer. Start the
  server: Alice joins as Alice, not as a guest. With Alice banned, the ban
  screen comes first, though she pressed "Play as guest".
- [ ] A11.10 **A server that hangs.** Stop the server with `kill -STOP <pid>`
  and reload. Expected: the entry screen after 8 s; "Play as guest" is busy and
  says that the server did not answer. `kill -CONT <pid>`: the page goes on by
  itself. With Alice banned and her reason already on the ban screen, "Play as
  a guest" needs no answer and enters at once.
- [ ] A11.11 **A clock wrong by an hour.** Set this computer's clock an hour
  ahead and repeat A11.1 with `interval '2 minutes'`, then an hour behind.
  Expected: ahead, the closed field says "in a moment" and stays closed until
  the server opens it, 2 minutes later; behind, it shows the end by the wrong
  clock and opens on the server's word too. A ban also ends when the server
  says so, never before: at its end with the clock ahead, and up to 5 minutes
  later with the clock behind.
- [ ] A11.12 **A ban whose `/me` fails.** In the devtools, block the request
  URL `*/me` and ban Alice while she plays. Expected: the ban screen without a
  reason, which says that it could not be loaded; "Play as a guest" waits, busy.
  Unblock it: the reason comes by itself, or the plaza as a guest if the button
  was pressed.

---

## B. Staging (`https://staging.lambdaria.dev`)

Server: `https://api-staging.lambdaria.dev`. QA tests as a guest only.

1. **Wait for the deploy of the tested SHA** (no manual deploy). Check:
   `gh run list --workflow deploy-staging.yml --branch main --json
   headSha,status,conclusion,databaseId --limit 5` shows a run whose
   `headSha` is the tested SHA with `conclusion` `success`. If it is still
   running, wait; if it failed, stop: the Tech Lead fixes the deploy.
   - [ ] B1
2. **Health.** `curl -s https://api-staging.lambdaria.dev/health`
   **Expected:** `{"db":"ok","protocol":2,"status":"ok","version":"..."}`.
   `curl -s -o /dev/null -w '%{http_code}\n'
   'https://api-staging.lambdaria.dev/auth/dev?login=x'` is `404` (no dev
   login in the release image). `curl -s -w '\n%{http_code}\n'
   https://api-staging.lambdaria.dev/me` answers `401` with
   `{"login_available":true}`.
   - [ ] B2
3. **Languages.** Open `https://staging.lambdaria.dev/?lang=pt` in one
   browser and `https://staging.lambdaria.dev/?lang=en` in another; on each,
   tick the 16+ box and "Play as guest".
   **Expected:** the two guests do not see each other (different plazas); two
   guests of the same language do. The panel at the top left reads "só você
   por aqui" and "just you around" (or how many are in that plaza, "2 por
   aqui" and "2 around").
   - [ ] B3
4. **Guest reads the chat panel.** **Expected:** the chat panel (badge PT or
   EN) is visible, locked for writing ("Sign in with GitHub to chat. As a
   guest you can only read."), with a Sign in button, and it shows lines when
   someone writes. During part C, the guest tab sees the owner's line and
   bubble.
   - [ ] B4
5. **Entry screen and its error states.** The entry screen shows the tagline,
   the 16+ box ("I am 16 or older"), "Sign in with GitHub", "Play as guest",
   the language choice and the Privacy and Terms links. "Sign in with GitHub"
   and "Play as guest" are both disabled until the box is ticked. The banners render at
   `/?login=cancelled`, `?login=not_allowed`, `?login=unavailable`,
   `?login=failed` and `/?left=expired` ("Your session ended. Sign in again to
   continue."). Unknown `?login=xyz` shows the generic failure text.
   - [ ] B5
6. **Legal pages.** `https://staging.lambdaria.dev/?lang=en#privacy`,
   `#terms`, and with `?lang=pt`: the text renders in the right language, with
   a working Back link.
   - [ ] B6
7. **M1 and M1.5 still pass.** Run [`m1-presence.md`](m1-presence.md) and
   [`m1-5-isometric.md`](m1-5-isometric.md) on staging.
   - [ ] B7
8. **Release `.wasm` size (gzip) against M1.5.** M1.5's last recorded size is
   **264,580 B** (gzip -9, served by staging; table "Size" in
   [`m1-5-isometric.md`](m1-5-isometric.md); M1 was 205,265 B). The plan's
   budget is +30%, that is at most 343,954 B; above it, the PR must explain
   why. Measure M2 in either way:
   - From staging, the real served file:
     ```sh
     WASM=$(curl -s https://staging.lambdaria.dev/ | grep -o 'lambdaria-client-[0-9a-f]*_bg\.wasm' | head -1)
     curl -s -o /tmp/m2.wasm "https://staging.lambdaria.dev/$WASM"   # no compression asked: raw bytes
     wc -c < /tmp/m2.wasm                # raw
     gzip -9 -c /tmp/m2.wasm | wc -c     # the number to compare
     ```
     A quick look at what the browser downloads is
     `curl -s -H 'Accept-Encoding: gzip' -o /dev/null -w '%{size_download}\n'
     "https://staging.lambdaria.dev/$WASM"`, but Cloudflare chooses its own
     compression level, so it is not comparable with the `gzip -9` figures.
   - From a local build: `cd crates/client && trunk build --release`, then
     `gzip -9 -c dist/*.wasm | wc -c`. CI's job summary prints the same
     (`.wasm size`, "gzip -9").
   If the M1.5 figure above is in doubt, build the last M1.5 commit the same
   way and compare.
   Record both in the header.
   - [ ] B8
9. **Screenshots for the Designer.** Take each at computer 1000×800, phone
   390×844 and phone 360×800, day and night (the night comes from the
   browser's clock, 19:30 to 05:30; see
   [`m1-5-isometric.md`](m1-5-isometric.md)): the entry screen (with and
   without an error banner), the chat panel (open and collapsed, as a guest
   on staging; the other states locally with the dev build), speech bubbles
   and the typing dots, the player card, the message menu, the report dialog,
   the four tabs of the profile (the delete step too) and the privacy and terms pages.
   Local dev build screens are fine for what a guest cannot reach on
   staging. Name the files by screen, size, day or night, language and SHA.
   - [ ] B9

---

## C. Owner: the login test (5 minutes, staging)

Only the owner's GitHub account is on the staging allowlist.

1. Open <https://staging.lambdaria.dev>. Tick "I am 16 or older".
2. Press "Sign in with GitHub", approve on GitHub (it asks for no
   permissions: public profile only).
3. On the first-login card pick a name, a language and a track, accept the
   terms and press Start.
4. In the plaza, write one message. At the same time a guest tab (QA, or a
   second browser at the same `?lang=`) is open in the same plaza and
   watches: the line and the speech bubble must appear there.
5. Tell the Tech Lead **"login ok"**, or what went wrong (the screen, the
   message and the time).

- [ ] C1 Owner: login ok / problem: ______________________

---

## D. Rollback rehearsal

**Needs owner OK - not run tonight.** Steps only; QA does not start this
without the Tech Lead saying the owner agreed.

1. In GitHub Actions, find the latest green `deploy-staging` run (L) and the
   green run just before it (P). P must be a run after PostgreSQL came to
   staging (a run before it has no `db` service; see the Rollback section of
   [`docs/deploy.md`](../deploy.md)).
2. Open P > "Re-run all jobs": the server and the client both go back to P's
   commit.
3. Check `curl -s https://api-staging.lambdaria.dev/health`: `"db":"ok"` and
   the same `"protocol"`. The older server runs on the newer schema (the
   migrations are expand-only and ignored when unknown).
4. Walk as a guest at `https://staging.lambdaria.dev` against that older
   build: connect, walk, go through the study room door and back, sit, wave
   and dance, in PT and EN.
5. Re-run L ("Re-run all jobs") to bring staging back to the latest commit;
   repeat 3 and 4.

- [ ] D1 (when the owner agrees)

---

## E. The profile's own file

The profile and its appearance editor are downloaded the first time a player
opens them (ADR 063). Keep the network tab open, filtered by `/profile/`.

- [ ] **E1 Who downloads it.** A guest enters and opens every menu: no request.
  An account enters and does not press its button: no request. The first press
  of the account button asks for `profile.js` and `profile_bg.wasm`, once;
  closed and opened again, it asks for neither. A new account puts its first
  look together without it.
- [ ] **E2 On its way.** With the network throttled, press the account button:
  the window is there at once with "Loading…", and the keys do not move the
  player. When the profile comes it takes its place and has the focus. Closed
  before that (the close button, Escape, a tap outside), nothing opens later,
  and the focus is on the account button.
- [ ] **E3 It did not come.** Block `/profile/*` and press the button: the window
  says it could not load, with "Try again". Allow it again and press that: both
  files are asked for again, and the profile opens. When nothing comes for 30
  seconds, the same text shows.
- [ ] **E4 One step at a time.** In the question before deleting, Escape goes
  back to the profile; in "My reports" too; the next one closes it, with the
  focus on the account button. Opened again, it starts on the first tab, with
  the saved look.
- [ ] **E5 The two agree.** Change the colours: the profile, the page and the map
  change at once, and stay after a reload. Save another look: the character in
  the room changes. Unmute somebody: the notice shows over the game and the chat
  hears them. Read "My reports": the mark leaves the account button. Enter again
  in the other language: the profile's texts follow.
- [ ] **E6 The way out.** Sign out, and separately delete a test account: each
  goes to the entry screen with its own notice. Sign out and enter with another
  account: nothing of the first one shows. Press "Moderation" with a moderator's
  account: the profile gives its place to that panel.
