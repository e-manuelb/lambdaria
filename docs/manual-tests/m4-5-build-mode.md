# M4.5 manual test: build mode

**Purpose.** The checks of M4.5 (build mode: the track project linked from
GitHub, the workshop and on call) that automated tests can't do: a real
GitHub repository, two accounts and a guest at once, real browsers, a phone
and a real deploy. They follow the plan's Review Focus
(`docs/superpowers/plans/m4-5-build-mode.md`) and the spec
(`docs/superpowers/specs/2026-12-13-build-mode-design.md`). An item passes
only if every **Expected** line holds. Mark each `[ ]` with `P` (pass) or
`F` (fail, and a note), and list every failure in "Defects found" (defects
are listed, not fixed here).

```
Tested SHA:
Staging URL: https://staging.lambdaria.dev (server https://api-staging.lambdaria.dev)
Tester:
Date:
Release .wasm size (gzip -9):
```

**Run note: Part B, 2026-12-22.** SHA
`1878b13b71bedab7c8f5d0102062f263b0b7b8c3` (the same at the start and at the
end, no deploy during the run). Tester: Dev Lambdaria. Chrome on a Mac and
Chrome emulating a 390x844 phone. Portuguese items with a real account on the
deployed site; English items and the two real download failures on the
deployed client with a simulated answer to `GET /me` and `GET /me/build` (no
English account was used). The wasm gzip size was not measured in this run.
No real phone was used: an item with a real-phone half stays unmarked until
that half is run.

**Parts.** A: slice (a), project linking and CI reading, **dormant**
(Task 12): local checks, then the staging check before any real project
file exists. B: slice (b), the workshop (Task 17): the Python exercises
on staging, on a computer and on a real phone.
C: slice (c), on call (to be written in later tasks). D: slices (a) and (c)
live on staging, with the published Rust template (to be written in
later tasks, Task 23).

The build routes (`crates/server/src/build/routes.rs`), all behind a
session: `GET /me/build` (the project screen), `POST /me/build/link`,
`POST /me/build/check`, `POST /me/build/unlink`,
`POST /me/build/visibility`, `POST /me/build/incident/offer`, and
`GET /build/profile/{handle}` (the public build profile of an account).

See also [`m4-world-map-tracks.md`](m4-world-map-tracks.md),
[`m3-lessons.md`](m3-lessons.md), [`m2-accounts-chat.md`](m2-accounts-chat.md),
[`m1-6-top-down.md`](m1-6-top-down.md) and [`m1-presence.md`](m1-presence.md).

---

## A. Slice (a), dormant

### A1. Local

Setup as in [`m4-world-map-tracks.md`](m4-world-map-tracks.md) (A0): the dev
database, `trunk serve`, the server with `--features dev-login`, **Alice**
in one browser profile and a **Guest** in another, and the real content
imported. Alice's cookie is used for the `curl` calls below
(`-b <cookie file>`).

- [ ] **A1.1 Tests and size.** `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test` (workspace) and
  `cd crates/client && trunk build --release` all pass.
  - Steps: run the four commands at the tested SHA; note the release
    `.wasm` size (gzip -9) in the header.
  - Expected: all four succeed; the `.wasm` is under the 1,048,576 B ceiling
    (ADR 037) and the growth over M4 is explained in the PRs.

- [ ] **A1.2 Guest and account on the screen route.**
  - Steps: `curl -i http://127.0.0.1:8080/me/build` with no cookie, then
    with Alice's cookie.
  - Expected: `401` for the guest; `200` with a JSON screen for Alice
    (`projects` empty; `available_tracks` lists the tracks that have a
    project file in `content/`, none if there is none yet).

- [ ] **A1.3 Every write route needs a session.**
  - Steps: without a cookie, `POST` to `/me/build/link`, `/me/build/check`,
    `/me/build/unlink`, `/me/build/visibility` and
    `/me/build/incident/offer` with `{}`; and
    `GET /build/profile/<Alice's handle>`.
  - Expected: `401` on the five `POST`s. The profile route is public (no
    session needed): `200` for Alice while she is online, with no project
    and no repository link; `404` for Guest's handle and for an unknown
    handle (the same answer, so a handle tells nothing more).

- [ ] **A1.4 Bad bodies are refused.** As Alice, `POST /me/build/link` with
  a body that is not JSON, then with `{"track":"rust","url":"not a url"}`.
  - Expected: a `400` for the first; for the second, the refusal for a bad
    address (no call to GitHub is made; the server log shows `build link`
    with the outcome, no token).

- [ ] **A1.5 The entry point (client).**
  - Steps: with the fixture project file in `content/` (Task 4), open the
    game as Alice and as Guest. Look for the "Project" button in the HUD
    (key P).
  - Expected: Guest sees no button; Alice sees it, and it opens "Build
    mode" with the Project tab. Without a project file for her track and
    without workshop exercises, the button is hidden.

- [ ] **A1.6 Link refusals and a linked project (needs a GitHub test
  repository).**
  - Steps: in the Project tab, paste a bad address, a private repository,
    someone else's repository and a repository not made from the template;
    then link a good one; press "Check my CI" twice in a row.
  - Expected: each refusal shows its own text (PT and EN); the good one
    shows the stages; the second check says to try again later, with the
    time in local time. No stage is marked passed that the repository's
    check runs do not show.

- [ ] **A1.7 Unlink and visibility.**
  - Steps: turn "Show the repository link on my profile" on and off, then
    "Unlink" and confirm (and once cancel).
  - Expected: off by default, and another account's player card shows the
    link only while it is on; cancel changes nothing; confirmed unlink
    removes the project and its results (`select count(*) from
    build_projects` and `build_results` for Alice's id are 0).

- [ ] **A1.8 Export and deletion.**
  - Steps: with a linked project, use "Download my data"; then delete the
    account.
  - Expected: the export lists the repository, track, link date and each
    result (status, commit SHA, date) and no code; after deletion no row
    with her id remains in `build_projects` or `build_results`.

- [ ] **A1.9 Insignias and the player card.**
  - Steps: with 0, 1 and all stages passed, open Alice's profile and her
    player card from Bob's browser.
  - Expected: insignias and project XP appear separately from lesson XP;
    nothing for a guest or an account with no insignia; project XP appears
    in no ranking.

### A2. Staging, dormant

On the deployed SHA of the slice (a) merge, before the Rust template and its
project file are published (Task 22). Record the deploy run and its SHA in
the header.

- [ ] **A2.1 The deployed SHA.**
  - Steps: `curl -s https://api-staging.lambdaria.dev/health`; compare with
    the `deploy-staging` run of the tested SHA.
  - Expected: `"content":"ok"`, the protocol as in `main`, the SHA the one
    recorded.

- [ ] **A2.2 The entry point.**
  - Steps: sign in on staging with GitHub (and once as a guest); look for
    the "Project" button in the HUD and press P.
  - Expected: the guest has no button, and P does nothing. The account has
    the button because of the Python workshop exercises (Task 17), although
    there is no project file yet; the Project tab says the track's project
    has not opened. On a SHA before Task 17, the account has no button
    either.

- [ ] **A2.3 The screen route.**
  - Steps: `curl -i https://api-staging.lambdaria.dev/me/build` with a
    guest (no cookie) and with a signed-in account's session cookie.
  - Expected: `401` for the guest; `200` for the account, with the empty
    screen (`projects` and `available_tracks` empty).

- [ ] **A2.4 Nothing that works breaks.**
  - Steps: rerun the staging parts of the earlier checklists on this SHA:
    [`m1-presence.md`](m1-presence.md), [`m1-6-top-down.md`](m1-6-top-down.md),
    [`m2-accounts-chat.md`](m2-accounts-chat.md),
    [`m3-lessons.md`](m3-lessons.md) and
    [`m4-world-map-tracks.md`](m4-world-map-tracks.md).
  - Expected: every item that passed before passes now.

## B. Slice (b), the workshop

On staging, at the deployed SHA of the Task 17 merge (record it in the
header), with an account on the Python track. Use a desktop browser with
DevTools open on the Network tab, and a real phone. To start over, remove
the site's data in the browser: the runtime, the accepted download and the
done marks are only there.

### B1. The list and the download

- [P] **B1.1 A guest has no way in.**
  - Steps: enter as a guest; look for the "Project" button and press P.
  - Expected: no button, no panel, and no request to `/content/workshop/`
    or `/runtimes/`.

- [P] **B1.2 The list.**
  - Steps: as the account, open Project, then the Workshop tab, in English
    and in Portuguese.
  - Expected: the five Python exercises with their titles in the account's
    language, "0 of 5 done", and the note that done marks stay in this
    browser. Still no request to `/runtimes/`.
  - Note: PT and EN.

- [P] **B1.3 The prompt.**
  - Steps: open an exercise; read the card; choose "Not now"; open it again.
  - Expected: the card says "Python: 13.5 MB, download once?"; on the phone
    it also warns about mobile data. "Not now" goes back to the list, and
    nothing under `/runtimes/` was requested. The card is back the second
    time.
  - Note: Computer; the mobile-data line on the emulated phone. No runtime
    request before "Download".

- [P] **B1.4 The download.**
  - Steps: choose "Download".
  - Expected: the progress goes up to 13.5 MB, then the exercise opens. The
    five files under `/runtimes/pyodide/` answer `200` with
    `cache-control: no-cache`, from the game's own address only.
  - Note: 13.5 MB, exercise open in 1.4 s; five files `200` with `no-cache`,
    own origin only.

- [P] **B1.5 The next visit.**
  - Steps: reload the page and open an exercise.
  - Expected: no prompt. The runtime files answer `304`, or come from the
    browser's cache after a check; the 13.5 MB are not transferred again.
  - Note: No prompt, open in 1.3 s, about 0.5 KB transferred per file.

- [ ] **B1.6 A failed download.**
  - Steps: remove the site's data and reload. In DevTools, block the
    request URL `*pyodide.asm.wasm*`; open an exercise and choose
    "Download". Unblock it and choose "Try again". On the phone: start the
    download and turn on flight mode halfway, then turn it off and try
    again.
  - Expected: "The download failed" shows within a few seconds, not after
    two minutes; "Try again" downloads and opens the exercise.
  - Note: Computer: P (wasm blocked, failure shown in 0.13 s, "Try again"
    opened the exercise in 1.2 s). Emulated phone: P (connection slowed and
    cut at 7.9 of 13.5 MB, failure shown in about 0.1 s, retry opened in 1.4
    s). Real phone with flight mode: PENDING (owner).

- [P] **B1.7 Headers on the deployed files.**
  - Steps: with `U=https://staging.lambdaria.dev/runtimes/pyodide/314.0.8`,
    run `curl -sI $U/pyodide.mjs`, the same with
    `-H 'If-None-Match: <the etag it gave>'`, and `curl -sI $U/nothing.mjs`.
  - Expected: `200`, `304` and `404`, all three with
    `cache-control: no-cache`.
  - Note: `200`, `304`, `404`, all `no-cache`.

### B2. Solving

- [P] **B2.1 The five exercises.**
  - Steps: for each, press Run on the starting code; then solve it, press
    Run and "Mark as done".
  - Expected: the starting code does not pass, and "Mark as done" stays
    off. A right solution says how many tests passed and turns it on; the
    list then shows the exercise as done.
  - Note: Five solved.

- [P] **B2.2 Only the code that passed counts.**
  - Steps: after a pass, change one character without running.
  - Expected: "Mark as done" is off again until the next pass.

- [P] **B2.3 A failing test and an error.**
  - Steps: make one test fail; then delete the `:` of the `def` line.
  - Expected: the first failing test by name with its message, and how many
    failed and passed; then the Python error, naming `solucao.py`.

- [ ] **B2.4 The 5 second limit.**
  - Steps: run `while True: pass` as the function's body, on the computer
    and on the phone; then run a right solution.
  - Expected: the page stays usable, the run stops after about 5 s with the
    message about an endless loop, and the next run works.
    `while True: print("x")` stops after about 5 s too.
  - Note: Computer: P (stopped at 5.0 s; 6.0 s right after a syntax error,
    which includes loading a new worker; print loop 5.0 s; longest page
    pause 22 ms; the next run passes). Emulated phone: 5.0 s. Real phone:
    PENDING (owner).

- [ ] **B2.5 The time of `05-first-repeat`.** This exercise has the largest
  input, and its time on a real phone was not measured before this test.
  - Steps: on the computer and on the phone, open "First repeated seal",
    paste the solution, press Run twice and time the second run (with a
    stopwatch, or a screen recording).
  - Expected: it passes both times, far from the 5 s limit. Record both
    times, the phone's model and its browser in the note.
  - Note: Computer: P (1.3 s, then 0.4 s). Real phone: PENDING (owner):
    time, model and browser to be recorded.

- [P] **B2.6 Leaving halfway.**
  - Steps: type some code, start a run that does not end and close the
    exercise; open it again.
  - Expected: the typed code is still there, and Run works. After a page
    reload the code is the starting one, and the done marks are still
    there.

- [P] **B2.7 A track with no exercises.**
  - Steps: with an account on the Java track, open the Workshop tab.
  - Expected: "This track has no Workshop exercises yet.", without a
    button. The Python chip shows the Python list.
  - Note: PT and EN.

- [ ] **B2.8 The phone.**
  - Steps: do one exercise on the phone, in portrait, with the on-screen
    keyboard; include a long line of code and a test that fails.
  - Expected: long lines wrap and nothing scrolls sideways; the text and
    the caret stay together; the Task, Files and Terminal drawers open and
    close; the keyboard does not capitalise or correct the code.
  - Note: Emulated phone only: no sideways scroll, lines wrap, drawers open
    and close, no autocapitalise or autocorrect. Real phone and on-screen
    keyboard: PENDING (owner).

## C. Slice (c), on call

To be written in later tasks (Task 20 and Task 23).

## D. Slices (a) and (c) on staging with the published template

To be written in later tasks (Task 23).

---

## Result

Fill in as the parts are run.

| Item | Result | Note |
|---|---|---|
| B1.1 | P | |
| B1.2 | P | |
| B1.3 | P | |
| B1.4 | P | |
| B1.5 | P | |
| B1.6 | Pending | Computer and emulated phone P; real phone with flight mode PENDING (owner) |
| B1.7 | P | |
| B2.1 | P | |
| B2.2 | P | |
| B2.3 | P | |
| B2.4 | Pending | Computer P, emulated phone 5.0 s; real phone PENDING (owner) |
| B2.5 | Pending | Computer P (1.3 s, 0.4 s); real phone PENDING (owner) |
| B2.6 | P | |
| B2.7 | P | |
| B2.8 | Pending | Emulated phone only; real phone and on-screen keyboard PENDING (owner) |

## Defects found

| Item | Observed | Expected | Severity |
|---|---|---|---|

Part B (2026-12-22): none found.

Non-blocking notes:

- B2.2 (2026-12-22): after a pass, changing one character locks the mark, and
  typing back exactly the passed code unlocks it without a new run.
