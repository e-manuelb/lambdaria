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
Tested SHA:
Staging URL: https://staging.lambdaria.dev (server https://api-staging.lambdaria.dev)
Tester:
Date:
Release .wasm size (gzip -9): ___ B (ceiling 1,048,576 B, ADR 037)
```

**Parts.** A: local, with the `dev-login` build, the dev database and the
real quiz (QA). B: staging, as a guest (QA). C: the owner's optional lesson
test on staging (the Tech Lead collects it; QA does not contact the owner).

See also [`m2-accounts-chat.md`](m2-accounts-chat.md) and
[`m1-6-top-down.md`](m1-6-top-down.md): their parts A and B are rerun in B7.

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

- [ ] **A0.1** The import prints counts and digests and no quiz text.
  `curl -s http://127.0.0.1:8080/health` answers `"content":"ok"` and the
  version. `curl -s 'http://127.0.0.1:8080/content/outline?lang=en'` lists the
  islands. In `psql`, `select count(*) from content_versions;` is 1 (or 2 at
  most, two versions are kept).
  Result: SHA ____ / date ____ / P-F ____ / note ____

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
   - [ ] A1.1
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
   - [ ] A1.2
3. **Boss technique.** Capture a full boss fight (`StartBoss`, `BossAnswer`).
   **Expected:** the boss's right technique shows only in the result of the
   attack it belongs to.
   - [ ] A1.3
4. **The client holds no content crate.**
   `cargo tree -p lambdaria-client | grep lambdaria-content`
   **Expected:** no output.
   - [ ] A1.4

### A2. The server is the judge (Review Focus 2)

With the capture client of A1.2 (or devtools), send each message below.
**Expected:** each is refused with the right reason (`StudyRefusal` in
`crates/shared/src/study.rs`, `BossRefusal` for the boss) and changes nothing
(compare `progress_chapters` before and after).

- [ ] A2.1 `AnswerQuestion` for a question that was not asked: `not_asked`.
- [ ] A2.2 `StartChapter` for chapter 3 before 1 and 2: `out_of_order`.
- [ ] A2.3 `StartChapter` for a master on a locked island: `locked`.
- [ ] A2.4 As Guest, `StartChapter` beyond the first island of a track:
  `sign_in_to_play`.
- [ ] A2.5 `StartBoss` while the island's masters are not done: refused.
- [ ] A2.6 A third `DrinkCoffee` in one fight: `no_coffee`.
- [ ] A2.7 A forged or expired guest receipt (A6).
- [ ] A2.8 A flood of answers (QA: send about 200 `AnswerQuestion` frames in
  one second): first `slow_down`, then the connection closes with code
  `1008` ("rate limit").

### A3. Import safety (Review Focus 3)

1. **A failing check keeps the old version.** Copy `content/` to
   `/tmp/content-bad`, break one lesson (for example, delete a required
   field), run
   `cargo run -p lambdaria-server -- import --content /tmp/content-bad --quiz ../lambdaria-quiz`.
   **Expected:** exit code not 0, an error naming the file; `/health` still
   reports the old version; `select * from content_versions;` has no new row.
   - [ ] A3.1
2. **Same trees twice.** Run the good import twice.
   **Expected:** the second says nothing changed (same digest) and
   `content_versions` has no new row (ADR 029).
   - [ ] A3.2
3. **The log carries counts and digests only.**
   `grep -Ff /tmp/quiz-strings.txt /tmp/lambdaria-m3-server.log` and the
   same on the output of the import. **Expected:** no match (no quiz text
   logged).
   - [ ] A3.3

### A4. Progress and unlocking (Review Focus 4)

As Alice, in the browser:
- [ ] A4.1 Finish the required chapters of one master: its techniques appear
  in the backpack once (finish it again: no duplicate).
- [ ] A4.2 Beat every boss of an island: the next island of that track opens.
  (QA: to save time, set rows in `progress_chapters` and `boss_victories`
  through `psql`; note it in the result.)
- [ ] A4.3 The core and each track unlock on their own (Alice on the Java
  track does not need the core's later islands).
- [ ] A4.4 The extra chapter is optional: skipping it does not block the boss.

### A5. Spaced review (Review Focus 5)

The review clock is shortened for QA with `LAMBDARIA_REVIEW_DAY_SECS`
(`crates/server/src/config.rs`; a "day" of that many seconds). The ladder is
3, 7, 30 and 90 days.
- [ ] A5.1 Start the server with `LAMBDARIA_REVIEW_DAY_SECS=10`. A master
  finished by Alice becomes due after 3 days (30 s): the "review due" blue "?"
  shows in the catalog. A clean review moves it to the 7-day step
  (`select * from reviews;`).
- [ ] A5.2 A review with any error steps down one rung and is due the next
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
   - [ ] A6.1
2. **Forged receipts.** Take a real receipt and send, in a `GuestProgress`
   frame (or the claim below), each variant: one hex digit of `mac` changed;
   `chapter` raised by one; `master` replaced by a master of a locked island;
   `issued_at` more than 30 days ago; a receipt signed by another server's key
   (QA: drop the `server_keys` row, restart, and replay a receipt from
   before). **Expected:** each is ignored (counted, not refused: the valid
   receipts in the same request still count), progress does not change.
   - [ ] A6.2
3. **Claim on login.** As Guest with receipts, sign in as Alice (dev login).
   **Expected:** the receipts become Alice's progress. Repeat with
   `POST /me/progress/claim` (session cookie, `Origin` header, body
   `{"receipts":[...]}`): the answer reports merged and ignored counts and
   claiming twice changes nothing. Over 256 receipts in one request:
   the extra ones are ignored.
   - [ ] A6.3
4. **The key is never logged.** `grep -c "$(psql ... -Atc "select encode(key,'hex') from server_keys")" /tmp/lambdaria-m3-server.log`
   (QA: adapt the `psql` call to your shell). **Expected:** 0.
   - [ ] A6.4

### A7. Privacy (Review Focus 7)

1. **Export.** As Alice (after A4 and A5), open the account menu > export, or
   `curl -s -H 'Origin: http://127.0.0.1:8081' -b <session cookie> http://127.0.0.1:8080/me/export`.
   **Expected:** the JSON holds her progress (chapters), reviews and boss
   victories, besides the M2 data.
   - [ ] A7.1
2. **Deletion.** Delete Alice's account (account menu > delete, or
   `POST /me/delete` with `{"confirm":true}`). **Expected:** in `psql`,
   `progress_chapters`, `reviews` and `boss_victories` have no row of her
   account id; Bob's rows are untouched.
   - [ ] A7.2

### A8. Logs carry no quiz text

- [ ] A8.1 After all of A, `grep -Ff /tmp/quiz-strings.txt /tmp/lambdaria-m3-server.log`
  prints nothing. Also scan for names of questions' options.

### A9. Two accounts and a guest at once

- [ ] A9.1 Alice, Bob and Guest study at the same time in PT and EN; no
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
   - [ ] B1  Deployed SHA: ____ / version: ____
2. **Guest in PT and EN.** Open `https://staging.lambdaria.dev/?lang=pt` and
   `?lang=en` in two browsers, tick the 16+ box, "Play as guest", open Lessons
   (the catalog). **Expected:** the catalog lists the islands guests may play
   and shows "Sign in to play this island" for the others; every text is in
   the chosen language.
   - [ ] B2
3. **A Networking chapter.** In each language, play a chapter of the
   Networking island that has a trap, an incident and every question type
   present (QA: note which chapter and which question types in the result).
   **Expected:** the trap, the incident and each question type render and
   judge correctly; the chapter ends and the progress shows it.
   - [ ] B3
4. **Progress after reload.** Reload the page. **Expected:** the finished
   chapter is still shown as done (receipts in the browser, A6).
   - [ ] B4
5. **The battle screen (Task 19, #163).** Fight `harbor-timeout` from the
   catalog. **Expected:** the battle screen shows the boss, the health bars,
   the coffee, right and wrong answers and the end (win or defeat) in both
   languages, on desktop and phone.
   - [ ] B5
6. **Java track.** Pick the Java track. **Expected:** the JVM island is
   playable as a guest; the Spring island is locked ("beat <boss> to open"
   or "Sign in to play this island").
   - [ ] B6
7. **M1, M1.6 and M2 still pass.** Run parts A and B of
   [`m1-presence.md`](m1-presence.md),
   [`m1-6-top-down.md`](m1-6-top-down.md) and
   [`m2-accounts-chat.md`](m2-accounts-chat.md). **Expected:** every item
   passes.
   - [ ] B7  M1 ____ / M1.6 ____ / M2 ____
8. **Release `.wasm` size.** From the repository root at the tested SHA:
   `cd crates/client && trunk build --release && gzip -9 -c dist/*.wasm | wc -c`
   (QA: check the real `dist` path; CI's "Report .wasm size" step in
   `.github/workflows/ci.yml` uses `dist/*.wasm`). **Expected:** at most the
   **1,048,576 B ceiling (ADR 037, `docs/adr/037-client-wasm-size-ceiling.md`)**.
   Note: 457,218 B is only the historical baseline from the plan, not a
   limit; record the number and the growth over it.
   - [ ] B8  Size: ____ B
9. **Content routes from a phone.** On a phone (real, on mobile data, or
   Chrome remote debugging: devtools > Network, "Disable cache", throttling
   off), load `https://api-staging.lambdaria.dev/content/outline?lang=en`,
   `/content/master/<an id of the outline>?lang=en` and
   `/content/techniques?lang=en`; record the Time column (ms) of the second
   load too (cacheable routes). **Expected:** recorded; QA flags anything
   over 1000 ms on first load.
   - [ ] B9  outline ____ ms / master ____ ms / techniques ____ ms
10. **Rollback rehearsal.** This re-runs existing green runs only; it never
    deploys new code by hand. Pick the previous green `deploy-staging` run
    (P), one from Task 8 on so it has the `import` command (an older run
    fails at the import step, `docs/deploy.md`), and the latest green run (L).
    1. `gh run rerun <P id>`; wait until it is green.
    2. `curl -s https://api-staging.lambdaria.dev/health`: it shows P's
       version and `"content"` `ok` or `lessons-only`; open one lesson as a
       guest.
    3. `gh run rerun <L id>`; wait until it is green.
    4. `/health` shows L's SHA again (the version) and the lesson still opens.
    - [ ] B10  P: ____ / L: ____ / result: ____

Staging result summary: ____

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
`docs/images/m3/...`, with a list of file, screen, state and SHA.

- [ ] The catalog (tracks, islands, states).
- [ ] The lesson or chapter (master dialogue, chapter list).
- [ ] The trap.
- [ ] The incident.
- [ ] Each question type.
- [ ] The battle screen (`harbor-timeout`).

---

## Defects found

Listed, not fixed here.

| Item | Observed | Expected | Severity |
|---|---|---|---|
| | | | |
