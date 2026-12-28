# M3 manual test: lessons, the quiz and the boss battle

**Purpose.** The checks of M3 (the lesson catalog, master dialogue, the IDE,
the study session, progress and unlocking, spaced review, guest receipts, the
boss battle, content import on staging) that automated tests can't do: the
real quiz, real browsers, a phone, a real deploy and a rollback. They are the
plan's Review Focus 1-9 (`docs/superpowers/plans/m3-lessons.md`). Items 1-7
are Part A (local) and Part B (staging); item 8 (visual fidelity) is the
Designer's, with the screenshots listed at the end; item 9 ("nothing that
works breaks") is B7 and B8. QA runs this list at every M3 delivery.
An item passes only if every **Expected** line holds. Mark each `[ ]` with
`P` (pass) or `F` (fail, and a note), and list every failure in "Defects
found" (defects are listed, not fixed here).

```
Tested SHA: 442574f (Part A, local); 507cf9c1f1a4 (Part B, staging, deploy-staging run 47946070227)
Staging URL: https://staging.lambdaria.dev (server https://api-staging.lambdaria.dev)
Tester: QA
Date: 2026-12-08
Release .wasm size (gzip -9): 635,380 B (ceiling 1,048,576 B, ADR 037)
```

**Parts.** A: local, with the `dev-login` build, the dev database and the
real quiz (QA). B: staging, as a guest (QA). C: the owner's optional lesson
test on staging (the Tech Lead collects it; QA does not contact the owner).

See also [`m2-accounts-chat.md`](m2-accounts-chat.md) and
[`m1-6-top-down.md`](m1-6-top-down.md): their parts A and B are rerun in B7.
The next milestone's list is [`m4-world-map-tracks.md`](m4-world-map-tracks.md).

---

## A. Local

### A0. Setup

Follow the setup of [`m2-accounts-chat.md`](m2-accounts-chat.md) (A0): the dev
database, `trunk serve`, **Alice** and **Bob** as two dev accounts in two
browser profiles, and a **Guest** in a third. Then load the real content and
the real quiz into the dev database. The quiz is in QA's read-only clone of
`e-manuelb/lambdaria-quiz`; below it is `../lambdaria-quiz` (adjust the path).

```sh
export DATABASE_URL=postgres://lambdaria:lambdaria-dev@127.0.0.1:5432/lambdaria
export LAMBDARIA_CLIENT_ORIGIN=http://127.0.0.1:8081
export LAMBDARIA_LOGIN_ALLOWLIST='*'
export LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS=0
# The importer (see `lambdaria-server import` in crates/server/src/main.rs).
cargo run -p lambdaria-server -- import --content content --quiz ../lambdaria-quiz
# The server, with dev-login, the log kept in a file.
cargo run -p lambdaria-server --features dev-login 2>&1 | tee /tmp/lambdaria-m3-server.log
```

Table names used below: `content_versions`, `content_lessons`,
`content_outline`, `content_assessment`, `progress_chapters`,
`boss_victories`, `reviews`, `server_keys`.

- [x] **A0.1** The import prints counts and digests and no quiz text.
  `curl -s http://127.0.0.1:8080/health` answers `"content":"ok"` and the
  version. `curl -s 'http://127.0.0.1:8080/content/outline?lang=en'` lists the
  islands. In `psql`, `select count(*) from content_versions;` is 1 (or 2 at
  most, two versions are kept).
  Result: SHA 442574f / date 2026-12-08 / P-F PASS / note import exit 0, `/health` content ok, 1 row in `content_versions` (see the results table at the end)

### A1. No answer leaks (Review Focus 1)

The content routes are `GET /content/outline`, `GET /content/master/{id}` and
`GET /content/techniques` (`crates/server/src/content/routes.rs`), each with
`?lang=pt|en`. First build a list of strings from the quiz that must never
appear in a response (QA: write a small script of your own over the files of
`../lambdaria-quiz`; collect every `why`, every `hint`, every option text and
every trap code line into `/tmp/quiz-strings.txt`, one per line).

1. **Routes against the quiz.** For every master id in the outline, in PT and
   EN, save the response and search it.
   ```sh
   mkdir -p /tmp/m3-resp
   curl -s 'http://127.0.0.1:8080/content/outline?lang=en' > /tmp/m3-resp/outline-en.json
   curl -s 'http://127.0.0.1:8080/content/techniques?lang=en' > /tmp/m3-resp/techniques-en.json
   # QA: loop over the master ids of outline-en.json (and -pt), saving
   # /content/master/<id>?lang=<lang> to /tmp/m3-resp/master-<id>-<lang>.json
   grep -rFf /tmp/quiz-strings.txt /tmp/m3-resp   # must print nothing
   ```
   **Expected:** no match for any master of the fixtures and of the real tree.
   - [~] A1.1
2. **Frame capture of a full chapter.** Connect to `ws://127.0.0.1:8080/ws`
   (header `Origin: http://127.0.0.1:8081`) as a signed-in Alice (cookie
   `__Host-lambdaria_session`; QA: the capture script is the WebSocket client
   from the Task 10 PR, or the browser devtools Network > WS > Messages) and
   play the first chapter of `how-the-internet-works`: `StartChapter`,
   `OpenSlot`/`AnswerSlot`, `NextQuestion`, `AnswerQuestion`, `FinishChapter`
   (`ClientMsg` in `crates/shared/src/protocol.rs`). Save every frame the
   client receives to a file.
   **Expected:** each question's text appears only in the frame that asks it;
   its key (right option, `why`) only in the result of an answer; no frame
   before the answer carries them.
   - [x] A1.2
3. **Boss technique.** Capture a full boss fight (`StartBoss`, `BossAnswer`).
   **Expected:** the boss's right technique shows only in the result of the
   attack it belongs to.
   - [x] A1.3
4. **The client holds no content crate.**
   `cargo tree -p lambdaria-client | grep lambdaria-content`
   **Expected:** no output.
   - [x] A1.4

### A2. The server is the judge (Review Focus 2)

With the capture client of A1.2 (or devtools), send each message below.
**Expected:** each is refused with the right reason (`StudyRefusal` in
`crates/shared/src/study.rs`, `BossRefusal` for the boss) and changes nothing
(compare `progress_chapters` before and after).

- [x] A2.1 `AnswerQuestion` for a question that was not asked: `not_asked`.
- [x] A2.2 `StartChapter` for chapter 3 before 1 and 2: `out_of_order`.
- [x] A2.3 `StartChapter` for a master on a locked island: `locked`.
- [x] A2.4 As Guest, `StartChapter` beyond the first island of a track:
  `sign_in_to_play`.
- [x] A2.5 `StartBoss` while the island's masters are not done: refused.
- [x] A2.6 A third `DrinkCoffee` in one fight: `no_coffee`.
- [x] A2.7 A forged or expired guest receipt (A6).
- [~] A2.8 A flood of answers (QA: send about 200 `AnswerQuestion` frames in
  one second): the first 10 get their normal refusal, the rest get
  `slow_down`, and the socket stays open. Only after about 5 s of continuous
  flooding (for example 50 frames a second for 6 s) does the server close the
  connection with code `1008` ("rate limit"); see `RateLimit` in
  `crates/server/src/limit.rs` and its use in `crates/server/src/ws.rs`.

### A3. Import safety (Review Focus 3)

1. **A failing check keeps the old version.** Copy `content/` to
   `/tmp/content-bad`, break one lesson (for example, delete a required
   field), run
   `cargo run -p lambdaria-server -- import --content /tmp/content-bad --quiz ../lambdaria-quiz`.
   **Expected:** exit code not 0, an error naming the file; `/health` still
   reports the old version; `select * from content_versions;` has no new row.
   - [x] A3.1
2. **Same trees twice.** Run the good import twice.
   **Expected:** the second says nothing changed (same digest) and
   `content_versions` has no new row (ADR 029).
   - [~] A3.2
3. **The log carries counts and digests only.**
   `grep -Ff /tmp/quiz-strings.txt /tmp/lambdaria-m3-server.log` and the
   same on the output of the import. **Expected:** no match (no quiz text
   logged).
   - [x] A3.3

### A4. Progress and unlocking (Review Focus 4)

As Alice, in the browser:
- [x] A4.1 Finish the required chapters of one master: its techniques appear
  in the backpack once (finish it again: no duplicate).
- [x] A4.2 Beat every boss of an island: the next island of that track opens.
  (QA: to save time, set rows in `progress_chapters` and `boss_victories`
  through `psql`; note it in the result.)
- [x] A4.3 The core and each track unlock on their own (Alice on the Java
  track does not need the core's later islands).
- [~] A4.4 The extra chapter is optional: skipping it does not block the boss.

### A5. Spaced review (Review Focus 5)

The review clock is shortened for QA with `LAMBDARIA_REVIEW_DAY_SECS`
(`crates/server/src/config.rs`; a "day" of that many seconds). The ladder is
3, 7, 30 and 90 days.
- [x] A5.1 Start the server with `LAMBDARIA_REVIEW_DAY_SECS=10`. A master
  finished by Alice becomes due after 3 days (30 s): the "review due" blue "?"
  shows in the master's dialogue, and "Review" ("Revisar") on its card in the
  catalog. A clean review moves it to the 7-day step
  (`select * from reviews;`).
- [x] A5.2 A review with any error steps down one rung and is due the next
  day.

### A6. Guests and receipts (Review Focus 6)

Receipts are kept in the browser under the `localStorage` key
`lambdaria.guest.receipts.v1` (`crates/client/src/receipts.rs`). A receipt is
`{"kind":{"type":"chapter","master":...,"chapter":N,"extra":false},"issued_at":<unix seconds>,"mac":"<hex>"}`
(`Receipt` in `crates/shared/src/study.rs`, HMAC in
`crates/server/src/receipt.rs`).

1. **Guest play.** As Guest, finish a chapter of the first island of the core
   and of the Java track. **Expected:** the key above holds one receipt per
   chapter, and a reload keeps the progress.
   - [x] A6.1
2. **Forged receipts.** Take a real receipt and send, in a `GuestProgress`
   frame (or the claim below), each variant: one hex digit of `mac` changed;
   `chapter` raised by one; `master` replaced by a master of a locked island;
   `issued_at` more than 30 days ago; a receipt signed by another server's key
   (QA: drop the `server_keys` row, restart, and replay a receipt from
   before). **Expected:** each is ignored (counted, not refused: the valid
   receipts in the same request still count), progress does not change.
   - [x] A6.2
3. **Claim on login.** As Guest with receipts, sign in as Alice (dev login).
   **Expected:** the receipts become Alice's progress. Repeat with
   `POST /me/progress/claim` (session cookie, `Origin` header, body
   `{"receipts":[...]}`): the answer reports merged and ignored counts and
   claiming twice changes nothing. Over 256 receipts in one request:
   the extra ones are ignored.
   - [x] A6.3
4. **The key is never logged.** `grep -c "$(psql ... -Atc "select encode(key,'hex') from server_keys")" /tmp/lambdaria-m3-server.log`
   (QA: adapt the `psql` call to your shell). **Expected:** 0.
   - [x] A6.4

### A7. Privacy (Review Focus 7)

1. **Export.** As Alice (after A4 and A5), open the profile > "Your data" >
   "Download my data", or
   `curl -s -H 'Origin: http://127.0.0.1:8081' -b <session cookie> http://127.0.0.1:8080/me/export`.
   **Expected:** the JSON holds her progress (chapters), reviews and boss
   victories, besides the M2 data.
   - [x] A7.1
2. **Deletion.** Delete Alice's account (profile > "Your data" >
   "Delete my account", or
   `POST /me/delete` with `{"confirm":true}`). **Expected:** in `psql`,
   `progress_chapters`, `reviews` and `boss_victories` have no row of her
   account id; Bob's rows are untouched.
   - [x] A7.2

### A8. Logs carry no quiz text

- [x] A8.1 After all of A, `grep -Ff /tmp/quiz-strings.txt /tmp/lambdaria-m3-server.log`
  prints nothing. Also scan for names of questions' options.

### A9. Two accounts and a guest at once

- [x] A9.1 Alice, Bob and Guest study at the same time in PT and EN; no
  answer, progress or boss state of one shows up for another; the one
  connection per account rule holds (ADR 039: a second tab replaces the
  first).

Local result summary: ____

---

## B. Staging

Client `https://staging.lambdaria.dev`, server
`https://api-staging.lambdaria.dev`. QA tests as a guest only.

1. **Deploy and health.** Find the green `deploy-staging` run
   (`gh run list --workflow deploy-staging.yml --branch main --json headSha,status,conclusion,databaseId --limit 5`).
   Record the deployed SHA from the `SHA:` line of that run's log (the `env`
   block of the deploy steps), not from the run's label: the run label is the
   commit message and can differ. The SHA must include `507cf9c`
   (`git merge-base --is-ancestor 507cf9c <SHA> && echo yes`).
   `curl -s https://api-staging.lambdaria.dev/health` **Expected:**
   `"content":"ok"` and the version.
   - [x] B1  Deployed SHA: 507cf9c1f1a4 (run 47946070227) / version: 0.1.0 (content ok, content_version 18, protocol 2)
2. **Guest in PT and EN.** Open `https://staging.lambdaria.dev/?lang=pt` and
   `?lang=en` in two browsers, tick the 16+ box, "Play as guest", open Lessons
   (the catalog). **Expected:** the catalog opens on Networking, the one core
   island a guest may play; the others have a padlock, and choosing one says
   "Sign in to play this island"; every text is in the chosen language.
   - [x] B2
3. **A Networking chapter.** In each language, play a chapter of the
   Networking island that has a trap, an incident and every question type
   present (QA: note which chapter and which question types in the result).
   **Expected:** the trap, the incident and each question type render and
   judge correctly; the chapter ends and the progress shows it.
   Since M4.6 (Task 14) choosing an option only marks it, and "Answer"
   ("Responder") sends it; in an incident, a tap on the option still answers.
   - [x] B3
4. **Progress after reload.** Reload the page. **Expected:** the finished
   chapter is still shown as done (receipts in the browser, A6).
   - [x] B4
5. **The battle screen (Task 19, #163).** Fight `harbor-timeout` from the
   catalog. **Expected:** the battle screen shows the boss, the health bars,
   the coffee, right and wrong answers and the end (win or defeat) in both
   languages, on desktop and phone. There is no countdown in the battle, so
   the screenshots are: intro, attack, question and end.
   Since M4.6 (Task 16B) the battle is a screen of its own: the stage on top,
   with the boss's plate at the top left and the player's at the bottom right,
   and the question's panel below (beside it on a phone held sideways). Only
   the middle of the panel scrolls. An option answers at once; so do its
   number key, `C` for a coffee and Enter for "Continue". After each of them
   the focus is on a control of the battle, never on the page.
   - [x] B5
6. **Java track.** Open the tab "Tracks" ("Trilhas") and pick Java.
   **Expected:** the JVM island is
   playable as a guest; the Spring island is locked ("beat <boss> to open"
   or "Sign in to play this island").
   - [x] B6
7. **M1, M1.6 and M2 still pass.** Run parts A and B of
   [`m1-presence.md`](m1-presence.md),
   [`m1-6-top-down.md`](m1-6-top-down.md) and
   [`m2-accounts-chat.md`](m2-accounts-chat.md). **Expected:** every item
   passes.
   - [~] B7  M1 PASS (4 tiles/s pace NOT-RUN) / M1.6 PASS for T1 doors and sit/gesture, RF1-3, RF5-9 NOT-RUN / M2 PASS for B1-B3, B5, B6; B4 chat line and B9 signed-in screens NOT-RUN; C and D NOT-RUN
8. **Release `.wasm` size.** From the repository root at the tested SHA:
   `cd crates/client && trunk build --release && gzip -9 -c dist/*.wasm | wc -c`
   (QA: check the real `dist` path; CI's "Report .wasm size" step in
   `.github/workflows/ci.yml` uses `dist/*.wasm`). **Expected:** at most the
   **1,048,576 B ceiling (ADR 037, `docs/adr/037-client-wasm-size-ceiling.md`)**.
   Note: 457,218 B is only the historical baseline from the plan, not a
   limit; record the number and the growth over it.
   - [x] B8  Size: 635,380 B (60.6% of 1,048,576 B; +178,162 B over the 457,218 B baseline)
9. **Content routes from a phone.** On a phone (real, on mobile data, or
   Chrome remote debugging: devtools > Network, "Disable cache", throttling
   off), load `https://api-staging.lambdaria.dev/content/outline?lang=en`,
   `/content/master/<an id of the outline>?lang=en` and
   `/content/techniques?lang=en`; record the Time column (ms) of the second
   load too (cacheable routes). **Expected:** recorded; QA flags anything
   over 1000 ms on first load.
   - [x] B9  outline 544 ms / master 183 ms / techniques 683 ms (first load, no throttle, emulated phone viewport); second load 0-1 ms from cache; Slow 4G first load 578 / 561 / 466 ms
10. **Rollback rehearsal.** This re-runs existing green runs only; it never
    deploys new code by hand. Pick the previous green `deploy-staging` run
    (P), one from Task 8 on so it has the `import` command (an older run
    fails at the import step, `docs/deploy.md`), and the latest green run (L).
    1. `gh run rerun <P id>`; wait until it is green.
    2. `curl -s https://api-staging.lambdaria.dev/health`: it shows
       `"content"` `ok` or `lessons-only`. Its `version` is the constant
       `0.1.0` (the crate version), so it can't tell two deploys apart;
       verify the deploy by the SHA in the workflow run log and by the hash
       of the served client `.wasm` file name. Open one lesson as a guest
       (the content route is enough).
    3. `gh run rerun <L id>`; wait until it is green.
    4. The L run log shows L's SHA again, the served `.wasm` is L's again and the
       lesson still opens.
    - [x] B10  P: run 47930447815 @ 5e29978 (green) / L: run 47946070227 @ 507cf9c1f1a4 (green) / result: PASS, rolled back and forward; client `.wasm` switched to P's build and back to L's

Staging result summary: B2-B6, B8-B10 PASS; B7 PASS with the NOT-RUN parts listed below. See "Known defects".

---

## C. Owner (optional, 5 minutes)

On staging, sign in with GitHub, play the first chapter of any master and see
it in the catalog after a reload. The owner tells the Tech Lead "lição ok" or
what went wrong; the Tech Lead records it here. QA does not contact the
owner. M3 can close without it.

- [ ] C1 Owner: ok / problem: ______________________

---

## Designer screenshots

Taken on staging, at the tested SHA: desktop 1000x800 and phones 390x844 and
360x800, day and night where the screen shows it. Saved under
`~/OpenBot/Shared/lambdaria-design/` and attached to the PR as
`docs/images/m3/...`, with a list of file, screen, state and SHA. A
representative subset is committed in [`docs/images/m3/`](../images/m3/README.md);
the full set (400 PNGs) stays in the design folder.

- [x] The catalog (tracks, islands, states).
- [x] The lesson or chapter (master dialogue, chapter list).
- [x] The trap.
- [x] The incident.
- [x] Each question type.
- [x] The battle screen (`harbor-timeout`): intro, attack, question, win and defeat.

---

## Defects found

Listed, not fixed here; D2 and D3 are still open. The others were fixed
later, as each line says.

### Known defects (2026-12-08 run)

- D1 The guest toast covers the wrong-answer feedback and the lower options on
  the 390 and 360 phones (it also intercepted a tap on option C at 360x800 PT),
  and on the 1000x800 desktop too, where it also covers the master dialogue
  and the code. Fixed in PR #166: the guest notice waits while a panel is
  open over the game and comes back when it closes.
- D2 Intermittent server `corrected` when an arrow key is held for about 1.1 s
  (3 of 10 holds), after delayed replies; possibly network jitter.
- D3 Portuguese lesson file names show in the EN UI (`ideia.md`,
  `armadilha.java`, `incidente-*.log`, class `Armadilha`).
- D4 A guest boss win says "Island open: Algorithms" while the catalog keeps
  that island locked ("Sign in to play this island"). Fixed in PR #166: the
  card says "Sign in to open Algorithms", with Sign in.
- D5 After a right answer to a `complete` question asked again (also
  `choice`), "Try again" stays next to the "Question i of n" header. Fixed
  in PR #166.
- D6 On phones the boss's phase 2 code options wrap mid-identifier
  (`newBuilde` / `r(URI`). Fixed in PR #166.
- D7 The Portuguese fight buttons use two verbs ("Enfrentar" and "Lutar de
  novo"). Fixed in PR #166: "Lutar" and "Lutar de novo".
- D8 On phones the boss victory card lets the "Island 2 is open" notice and
  the guest notice show through, faded. Fixed in PR #166.

Checklist wording fixed in this PR: A2.8 (rate-limit close), B5 (no countdown),
B10 (`/health` version is constant), and `m1-presence.md` 8a (`/health` JSON).

## Results of the 2026-12-08 run

Part A: PR head 442574f, local (dev database, `dev-login` build, real quiz).
Part B: staging, deployed commit 507cf9c1f1a4 (run 47946070227), guest only,
emulated phones. P = PASS, PARTIAL, NOT-RUN. Full QA notes live in the QA
folder; the numbers are here.

| Item | Result | Note |
|---|---|---|
| A0.1 | PASS | import exit 0, counts and digests only; 1 row in `content_versions` |
| A1.1 | PARTIAL | real tree: 274 files, 0 hits; fixture trees NOT-RUN (unit test not run) |
| A1.2, A1.3, A1.4 | PASS | quiz text only in the allowed frame types; client does not depend on `lambdaria-content` |
| A2.1 to A2.7 | PASS | |
| A2.8 | PARTIAL | behaviour fine, the checklist wording was wrong (fixed); burst: 10 refusals then `slow_down`, socket open; close 1008 after about 5.4 s of flooding |
| A3.1, A3.3 | PASS | |
| A3.2 | PARTIAL | no-op re-import PASS; changed tree creating a second version NOT-RUN |
| A4.1, A4.2, A4.3 | PASS | |
| A4.4 | PARTIAL | skipping the extra chapter does not block the boss; the extra chapter was not played (NOT-RUN) |
| A5.1, A5.2 | PASS | |
| A6.1 to A6.4 | PASS | 21 forged receipt variants ignored |
| A7.1, A7.2 | PASS | |
| A8.1 | PASS | |
| A9.1 | PASS | |
| B1 | PASS | 507cf9c1f1a4, version 0.1.0 |
| B2, B3, B4, B5, B6 | PASS | EN and PT, 1000x800, 390x844, 360x800 |
| B7 M1 | PASS | 4 tiles/s pace NOT-RUN |
| B7 M1.6 | PARTIAL | doors, sit and gesture PASS; RF1, RF2, RF3, RF5, RF8 NOT-RUN (visual or debug flags); RF6 and RF9 NOT-RUN (forged messages and 19 bots not allowed on staging); RF7 NOT-RUN (needs sign-in) |
| B7 M2 | PARTIAL | B1, B2, B3, B5, B6 PASS; B4 chat line and B9 signed-in screens NOT-RUN (need two accounts); C and D NOT-RUN |
| B8 | PASS | `.wasm` gzip -9 = 635,380 B (60.6% of 1,048,576 B; +178,162 B over 457,218 B) |
| B9 | PASS | none over 1000 ms; see the B9 line |
| B10 | PASS | P run 47930447815 @ 5e29978 green, then L back to 507cf9c1f1a4 |
| C1 | NOT-RUN | owner |

Screenshots: [`docs/images/m3/`](../images/m3/README.md).

| Item | Observed | Expected | Severity |
|---|---|---|---|
| D1 to D8 | see the list above | | Low to low-medium |
