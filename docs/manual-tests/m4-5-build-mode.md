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
Tested SHA: one per run, in the run notes and the item notes
Staging URL: https://staging.lambdaria.dev (server https://api-staging.lambdaria.dev)
Tester: named in the run notes and the item notes
Date: 2026-12-21 (A2) and 2026-12-22 (B, C, D)
Release .wasm size (gzip -9): 877,906 B, served by staging at 33d49b9 (D12)
Pyodide size (five files): 13,530,536 B, served by staging at 33d49b9 (D12)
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

**Run note: Part D with an account, 2026-12-22.** Staging SHA at the start
`fcaa3bf319e3721916896c434ac735633fc3a8c1`; the SHA at the end was not
recorded. Tester: QA, with **one** account (account A, Portuguese). There was
no second account, so everything that needs account B or C was not run. D6 ran
on a local server with the real GitHub, not on staging. What was not run stays
written as not run; the rest goes to the staging check of M4.6 (Task 22 of
`docs/superpowers/plans/ui-refresh.md`).

**Parts.** A: slice (a), project linking and CI reading, **dormant**
(Task 12): local checks, then the staging check before any real project
file exists. B: slice (b), the workshop (Task 17): the Python exercises
on staging, on a computer and on a real phone.
C: slice (c), on call, local, with the simulated GitHub of the tests and the
debug screens. D: slices (a) and (c) live on staging, with the published
Rust template and a real public test repository (Task 23). E: the panel as a
file of its own, downloaded when it is opened.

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
    game as Alice and as Guest. Look for the "Workshop" button in the HUD
    (key P).
  - Expected: Guest sees no button; Alice sees it, and it opens the
    "Workshop" window with the "Your project" tab. Without a project file for her track and
    without Bench exercises, the button is hidden.

- [ ] **A1.6 Link refusals and a linked project (needs a GitHub test
  repository).**
  - Steps: in the "Your project" tab, paste a bad address, a private repository,
    someone else's repository and a repository not made from the template;
    then link a good one; press "Check my tests" twice in a row.
  - Expected: each refusal shows its own text (PT and EN); the good one
    shows the stages; the second check says to try again later, with the
    time in local time. No stage is marked passed that the repository's
    check runs do not show. Each stage has its name and the island it follows,
    and the next one says what it asks for. In Light and in Night, on a
    desktop and on a phone, also on its side, the title and the tabs stay in
    view while the rest scrolls.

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
  - Expected: insignias and project XP appear separately from lesson XP: on
    the "You" tab of the profile under "Workshop", as "100 project XP · 1
    badge"; on the card under "Project · 1 badge", "Project · 2 badges" and
    so on;
    nothing for a guest or an account with no insignia; project XP appears
    in no ranking.

### A2. Staging, dormant

**This section applied before the Rust project went live (PR #349). Part D
replaces it.**

On the deployed SHA of the slice (a) merge, before the Rust template and its
project file are published (Task 22). Record the deploy run and its SHA in
the header.

- [P] **A2.1 The deployed SHA.**
  - Steps: `curl -s https://api-staging.lambdaria.dev/health`; compare with
    the `deploy-staging` run of the tested SHA.
  - Expected: `"content":"ok"`, the protocol as in `main`, the SHA the one
    recorded.
  - Note: QA, 2026-12-21, staging at `ab8bc17`.

- [P] **A2.2 The entry point.**
  - Steps: sign in on staging with GitHub (and once as a guest); look for
    the "Workshop" button in the HUD and press P.
  - Expected: the guest has no button, and P does nothing. The account has
    the button because of the Python Bench exercises (Task 17), although
    there is no project file yet; the "Your project" tab says the track's project
    has not opened. On a SHA before Task 17, the account has no button
    either.
  - Note: QA, 2026-12-21, staging at `ab8bc17`.

- [P] **A2.3 The screen route.**
  - Steps: `curl -i https://api-staging.lambdaria.dev/me/build` with a
    guest (no cookie) and with a signed-in account's session cookie.
  - Expected: `401` for the guest; `200` for the account, with the empty
    screen (`projects` and `available_tracks` empty).
  - Note: QA, 2026-12-21, staging at `ab8bc17`.

- [ ] **A2.4 Nothing that works breaks.**
  - Steps: rerun the staging parts of the earlier checklists on this SHA:
    [`m1-presence.md`](m1-presence.md), [`m1-6-top-down.md`](m1-6-top-down.md),
    [`m2-accounts-chat.md`](m2-accounts-chat.md),
    [`m3-lessons.md`](m3-lessons.md) and
    [`m4-world-map-tracks.md`](m4-world-map-tracks.md).
  - Expected: every item that passed before passes now.
  - Note: QA, 2026-12-21, staging at `ab8bc17`: a smoke test only. The full
    rerun was left to D11, which is partial.

## B. Slice (b), the workshop

On staging, at the deployed SHA of the Task 17 merge (record it in the
header), with an account on the Python track. Use a desktop browser with
DevTools open on the Network tab, and a real phone. To start over, remove
the site's data in the browser: the runtime, the accepted download and the
done marks are only there.

### B1. The list and the download

- [P] **B1.1 A guest has no way in.**
  - Steps: enter as a guest; look for the "Workshop" button and press P.
  - Expected: no button, no panel, and no request to `/content/workshop/`
    or `/runtimes/`.

- [P] **B1.2 The list.**
  - Steps: as the account, open the Workshop, then the Bench tab, in English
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
  - The list, the card and the exercise have the look of M4.6 Task 19, later
    than the notes of this part: to be checked in M4.6 Task 22.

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
  - Steps: with an account on the Java track, open the Bench tab.
  - Expected: "This track has no exercises at the Bench yet.", without a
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

Local. A simulated GitHub exists only inside the server tests. A local game
server asks the address in `LAMBDARIA_GITHUB_API_URL` (GitHub when unset),
and the repository has no program that serves a simulated GitHub there. So
the offer, open and close rules are checked by the tests, the screens by the
debug views, and the whole path with a real repository in D6.

- [P] **C1 The incident rules.** *Who: a developer with the dev database.*
  - Steps: with `DATABASE_URL` set to the dev database, run
    `cargo test -p lambdaria-server --test it build_incidents::` and
    `cargo test -p lambdaria-shared`.
  - Expected: all pass, the first run's count is not 0 (a filter that matches
    nothing also passes), and it includes:
    `offer_refused_before_stage` and
    `offer_refused_while_the_stage_waits_for_its_island` (no offer before the
    stage has its insignia), `offer_builds_prefilled_url` and
    `offer_speaks_the_players_language`, `offering_again_keeps_the_incident`,
    `open_issue_marks_open`, `closed_issue_and_green_check_closes`,
    `closed_issue_with_red_check_stays_open`,
    `check_older_than_issue_does_not_count`,
    `issue_older_than_the_offer_does_not_count`,
    `check_from_another_workflow_does_not_count`,
    `marker_by_another_author_does_not_count`,
    `issues_call_only_with_incident_offered` and `budget_covers_issues_call`.
  - Note: 2026-12-22, code of `7932178`: all passed, with every test named
    above. That code is older than PR #328, so the server tests ran as
    `--test build_incidents`.

- [P] **C2 The offer route.** *Who: one local account.*
  - Steps: with the A1 setup, `POST /me/build/incident/offer`: with no
    cookie; with Alice's cookie and `{}`; with Alice's cookie and
    `{"track":"rust","id":"unbounded-query"}` while she has no project.
  - Expected: `401`, `400`, `404`. Only the third request writes a
    `build incident offer` log line (the `401` and the `400` write none), with
    the outcome `not_linked` and no account, login or repository name.
  - Note: QA, 2026-12-22, code of `e6aac0e`: `401`, `400`, `404`, and one
    log line.

- [P] **C3 The On call screens.** *Who: a local guest.*
  - Steps: with a debug build (`trunk serve`) and the local server, open
    `http://127.0.0.1:8081/?build=oncall-<state>&lang=en` and enter as a
    guest; repeat with `&lang=pt`. The data is made up in
    `crates/client/src/debug.rs` (its incident titles are not the catalog's),
    and nothing is sent to the server.
  - Expected, by state (EN / PT):
    - `oncall-no-project`: "Link your project in the “Your project” tab to
      get tickets." / "Vincule seu projeto na aba “Seu projeto” para receber
      chamados.", and the button "Open the “Your project” tab" / "Abrir a
      aba “Seu projeto”".
    - `oncall-list`: rows "solved" / "resolvido" and "waiting for you" /
      "esperando você", each with "See issue #{ $n }" / "Ver a issue
      #{ $n }"; "new" / "novo" with "Open the issue on GitHub" / "Abrir a
      issue no GitHub"; and locked rows "Locked until stage { $n }" /
      "Trancado até a etapa { $n }". No row says that something failed.
    - `oncall-available`: "Give me a ticket" / "Quero um chamado".
    - `oncall-empty`: "Pass stage { $n } to get tickets." / "Passe a etapa
      { $n } para receber chamados."
    - `oncall-none-left`: "No new tickets now. Pass the next stage to unlock
      more." / "Nenhum chamado novo agora. Passe a próxima etapa para
      liberar outros."
    - `oncall` (no catalog): "Tickets for this track are still being
      prepared." / "Os chamados desta trilha ainda estão sendo preparados."
    - `oncall-stale`: "This list was out of date. Try again." / "A lista
      estava desatualizada. Tente de novo."
    - `oncall-offline`: "Could not reach the server. Try again." / "Sem
      conexão com o servidor. Tente de novo."
    - `oncall-error`: "Something went wrong on the server. Try again." /
      "Algo deu errado no servidor. Tente de novo."
    - `oncall-offering`, `oncall-stage-refused`, `oncall-long`: no second
      offer can start while one runs; the refusal names the stage; long
      titles wrap.
  - Note: QA, 2026-12-22, code of `e6aac0e`: the 12 states in PT and EN, as a
    guest, with no request to `/me/build`.
  - The look and the words above are those of M4.6 Task 19, later than that
    note: they are to be checked in M4.6 Task 22, in Light and in Night.

- [P] **C4 On call without a project, real data.** *Who: one local account.*
  - Steps: as Alice, with the content imported and no linked project, open
    the Workshop (key P), then the "On call" tab.
  - Expected: the `oncall-no-project` text of C3 and the button that goes to
    the "Your project" tab.
  - Note: QA, 2026-12-22, code of `e6aac0e`.

## D. Slices (a) and (c) on staging with the published template

Client `https://staging.lambdaria.dev`, server
`https://api-staging.lambdaria.dev`, template
[`lambdaria/lambdaria-project-rust`](https://github.com/lambdaria/lambdaria-project-rust)
(tag `v1`). There is no dev login and no shortcut through the game on staging.

### What the run needs

- **Account A** (Portuguese): a GitHub account that the staging login
  allowlist accepts (the owner sets the list). The game language is chosen at
  the first sign-in. Its track is Rust (chosen at the first sign-in, or set by
  sailing to a Rust island). Start with the boss `rust-compiler-gate` not
  beaten.
- **Account B** (English): a second GitHub account, also allowed, in a second
  browser. Its track is Rust again after D10.
- **Account C** (Portuguese): a third allowed account, in a third browser, only
  to open A's player card (D7, D8). A plaza and its islands hold players of one
  language, so B never meets A.
- **A guest**, in one more browser profile, in Portuguese for D8 (`?lang=pt`).
- **Repositories.** A project repository must be public, owned by the same
  GitHub account that signed in (an organization's repository is never
  accepted), and made from the template with "Use this template". One project
  per track and account.
  - A owns R1 (public, from the template), R2 (public, empty or any repository
    not made from the template) and R3 (private, from the template).
  - B owns R4 (public, from the template) and R5 (public, not made from the
    template).
  - No test repository holds a copied reference solution. Delete them after
    the run.
- **For D6 only:** account A with the island `core/http-security` won (see
  D6). This is many hours of play; plan it before the run.
- **The owner:** the allowlist, and the server log (D4).
- **GitHub's budget.** The whole server shares 60 calls an hour and keeps 10.
  A link costs 1 call and a check 3, or 4 with an incident offered or open. Do
  not repeat links and checks without need.
- **Order:** D1, D12; then B: D10, D2, D9 (English); then A: D2, D3, D5, D4,
  D8, D6, D7, D9 (Portuguese); D11 at any time; D16 at a deploy that happens
  after A links R1 and before D7. Take the D15 screenshots
  during each item: D3 (waiting), D6 (offered, open) and all linked, incident
  and insignia states are gone after D7.

### Items

- [ ] **D1 The deployed SHA.** *Who: anyone with `gh` access to the
  repository.*
  - Steps: find the green `deploy-staging` run
    (`gh run list --workflow deploy-staging.yml --branch main --json conclusion,databaseId --limit 5`);
    read the published SHA with
    `gh run view <id> --log | grep 'lambdaria-server:'` (not the run's
    `headSha`, which can be a later commit);
    `curl -s https://api-staging.lambdaria.dev/health`. Then check that the
    SHA holds the skipped-stage fix, PR #352:
    `gh pr view 352 --json state,mergeCommit` and
    `git merge-base --is-ancestor <merge commit> <published SHA> && echo yes`.
  - Expected: the SHA is recorded in the header at the start and the end of
    the run; `/health` answers `"content":"ok"` and the protocol of that
    commit (it does not show the SHA). While the check does not print `yes`,
    the other items may run, but D5 may not, and the final SHA in the header
    must come from a later deploy that holds PR #352.
  - Note: 2026-12-22, partial. `deploy-staging` run 51004053506 published
    `96624416e8daedff4e8e3da0597e289ddf530741`, which holds #349 and #351 but
    not #352 (open at the time of that run); `/health` answered
    `"content":"ok"`, protocol 2. PR #352 is merged since, as
    `276e92731e78cc293ccf0d4101145acb860b99d0`. Run 51011997125 published
    `33d49b9c35aa9c833f0dceba0bf7879abe806dbf`, the first SHA seen on staging
    that holds it (the check prints `yes`); `/health` answered
    `"content":"ok"`, protocol 2. D5 may run from here on. The run with the
    accounts records its own SHA at its start and end.
  - Note: QA, 2026-12-22, the run with one account: the start passes, at
    `fcaa3bf319e3721916896c434ac735633fc3a8c1`, which holds PR #352. The SHA at
    the end: not recorded.

- [ ] **D2 Link refusals, then a good link.** *Who: two accounts (A in
  Portuguese, B in English).*
  - Steps: in "Your project", paste in turn, pressing "Vincular" / "Link":
    `not a url`; the address of a private repository (A: R3); someone else's
    repository (`https://github.com/lambdaria/lambdaria-project-rust`); a
    repository of one's own not made from the template (A: R2; B: R5). Then link the good one (A: R1; B: R4).
  - Expected, in this order:
    - PT "Isso não parece um endereço de repositório. Use o formato
      https://github.com/voce/seu-repo." / EN "That does not look like a
      repository address. Use the form https://github.com/you/your-repo."
    - Private: the server reads GitHub without a token, so GitHub answers as
      if the repository did not exist. PT "Não achamos esse repositório.
      Confira o endereço e se ele já foi criado." / EN "We could not find that
      repository. Check the address and that it was created." (The "private"
      text is proven by the test `link_refuses_private`.)
    - PT "Esse repositório não é seu. O projeto precisa estar na sua própria
      conta do GitHub (@{ $login })." / EN "That repository is not yours. The
      project must be in your own GitHub account (@{ $login })."
    - PT "Esse repositório não foi criado a partir de { $template }. Crie um
      novo no modelo com o botão “Use this template”." / EN "That repository
      was not made from { $template }. Create a new one from the template with
      the “Use this template” button."
    - The good link shows the repository and stages 0 to 8. A refused link
      stores nothing.
  - Then try a second project on the same track. The game has no link form
    once a project is linked, so A runs this in the browser console of the
    signed-in game tab, with any well-formed repository address:

    ```js
    fetch('https://api-staging.lambdaria.dev/me/build/link', {
      method: 'POST',
      credentials: 'include',
      body: JSON.stringify({track: 'rust', url: 'https://github.com/<A>/<repo>'}),
    }).then(async r => console.log(r.status, await r.text()))
    ```

  - Expected: `409` with `{"kind":"already_linked"}`, without a call to
    GitHub. After a reload the "Your project" tab still shows R1.
  - Note: QA, 2026-12-22, staging at `fcaa3bf`. Account A, in Portuguese: P.
    Account B, in English: NOT RUN, no second account.

- [ ] **D3 Stage 0: waiting for the island, then passed.** *Who: one account
  (A).*
  - Steps: before A has beaten `rust-compiler-gate`, wait for the CI of R1
    (tab Actions; if there is no run, "Run workflow" on `lambdaria`), press
    "Conferir meus testes". Then win the island `rust/fundamentals`: finish the
    chapters of the masters its boss asks for, enter the arena and beat the
    boss. Then reload the page and open the Workshop, or press
    "Conferir meus testes" (at most one check every 2 minutes). Since PR #366,
    closing the panel and opening it again is enough too.
  - Expected: first, stage 0 reads "Esperando a ilha" ("Waiting for the
    island"), with no insignia and no XP. After the win it reads "Passou"
    ("Passed"), with "1 de 9 com insígnia" and "XP de projeto: 100 · fora de
    rankings". Stages 1 to 7 read "Os testes falharam" ("Tests failed") on the untouched
    template.
  - Note: QA, 2026-12-22, staging at `fcaa3bf`. Second half (stage 0 passed,
    after the win): P. First half ("Esperando a ilha"): NOT RUN, the account
    had already beaten the boss.

- [ ] **D4 Too soon, and the budget in the log.** *Who: one account for the
  screen; **the owner only** for the log.*
  - Steps: press "Conferir meus testes"; within 2 minutes reload, open the panel
    and press it again. The owner then runs, on the VM (the server log is not
    public and only the owner's access reaches it):
    `ssh deploy@<vm address>`, `cd /opt/lambdaria`,
    `docker compose logs --since 30m server | grep -E 'build (link|check)'`.
    A deploy replaces the container, so read it before the next one.
  - Expected: "Você conferiu há pouco. Tente de novo às { $time }." (EN "You
    checked a moment ago. Try again at { $time }."), with the local time (in
    Portuguese "à 01:05" in the hour after one, "às" in the others); the
    button is off until then. **Owner half:** the `build check` lines have the
    outcomes `checked` and `too_soon`, the `passed` count and a `budget` of at
    least 10, and no account, login or repository name.
  - Note: QA, 2026-12-22, staging at `fcaa3bf`. The screen: P. The owner half
    (the log): NOT RUN, the log is on the VM.

- [P] **D5 A skipped stage is not a failed one.** *Who: one account (A).*
  - Steps: with stages 1 to 7 failing (the untouched template), look at stage
    8, and at its job on GitHub.
  - Expected: GitHub shows `lambdaria / stage-8` as skipped; the game shows
    "Não conferida" ("Not checked"), never "Os testes falharam" ("Tests failed"). Needs PR #352
    in the tested SHA (D1). A stage saved as failed before the fix keeps that
    until the next check.
  - Note: QA, 2026-12-22, staging at `fcaa3bf`, which holds PR #352.

- **D6 An incident, from offer to insignia: NOT-RUN on staging, P on a local
  server with the real GitHub.** *Who: one account (A).*
  - Setup: the offer needs the incident's stage passed with its island won.
    The lowest is `unbounded-query` ("Plantão: um milhão de tickets" / "On
    call: a million tickets"), at stage 4, island `core/http-security`. The
    others are `duplicate-events` and `retry-storm` (stage 5) and
    `pool-exhaustion` and `slow-database` (stage 6). On the `core` track each
    island opens only when the one before it is won, so A beats every boss of
    `core/networking`, `core/algorithms`, `core/delivery`, `core/data` and
    `core/http-security`, after the chapters those bosses ask for. R1 then
    needs real code that passes stage 4 and still has the incident's problem.
  - Steps: check until stage 4 passes; open "Plantão"; press "Quero um
    chamado"; press "Abrir a issue no GitHub" and create the issue yourself,
    keeping the text as filled in; wait for the CI run it starts; after 2
    minutes or more, press "Conferir meus testes". Fix the problem in a commit
    with `Fixes #<n>`, push, wait for the CI, check again.
  - Expected: before the click on GitHub the row reads "novo" and
    nothing exists in the repository. With the issue open and
    `lambdaria / incident-unbounded-query` red: "esperando
    você" and "Ver a issue #{ $n }", and nothing says that a test failed. After the fix (issue closed, the job
    green on the newest commit): "resolvido" and 50 more project XP. The
    insignia is a picture, so read its name in the DevTools Accessibility
    pane: "Insígnia de chamado: Plantão: um milhão de tickets" on the
    "Plantão" row, in the profile and on the player card. If the job is
    green before the fix, record it: the red half is not proven.
  - Note: NOT-RUN on staging: it needs account A with five `core` islands
    won, many hours of play.
  - Note: QA, 2026-12-22, code of `fcaa3bf`, on a local server with the real
    GitHub: P. The boss wins behind stages 1, 2 and 4 were written into the
    local database, not played. In order: the refusal, the link, the offer
    with nothing created in the repository, the issue, the red CI, the commit
    with `Fixes`, the green CI, "Resolvido", and project XP from 300 to 350.
    The incident insignia in the account menu and on the player card was not
    captured (D15).
  - The flow is also covered by automated tests with a simulated GitHub
    (`crates/server/tests/it/build_incidents.rs`), among them
    `offer_refused_before_stage`, `offer_builds_prefilled_url`,
    `open_issue_marks_open`, `closed_issue_and_green_check_closes` and
    `closed_issue_with_red_check_stays_open`.

- [ ] **D7 Export, then unlink.** *Who: account A, and C for the card. Run
  after D6 and D8: it removes the results.*
  - Steps: profile, "Seus dados", "Baixar meus dados"; look at `build_projects` and
    `build_results` in the file. In "Seu projeto", "Desvincular" and then
    "Cancelar"; again, and confirm. Download the data again. C opens A's
    player card.
  - Expected: before, `build_projects` lists R1 (track, full name, default
    branch, profile switch, link date) and `build_results` its stages and
    incidents with status, commit and dates, and no code. Cancel changes
    nothing. After the confirmation the link form is back, both lists are
    empty in the new file, and the insignias and project XP are gone from A's
    profile and card. This is what can be seen without database access. The rows
    themselves are proven by the tests `export_lists_build_rows`
    (`crates/server/tests/it/privacy.rs`) and `unlink_removes_results`
    (`crates/server/tests/it/build_store.rs`).
  - Note: QA, 2026-12-22, staging at `fcaa3bf`. Account A (the export, cancel,
    unlink, the second export, the menu): P. The player card, seen by C: NOT
    RUN, no second account.

- [ ] **D8 Profile visibility and the player card.** *Who: accounts A and C,
  and a guest. After D3, so A has an insignia.*
  - Steps: A keeps the switch "Mostrar o link do repositório no meu perfil"
    off. A, C and the guest stand in the same place; C opens A's card, and
    the guest does too. A turns the switch on; close and open the card again; then off.
  - Expected: off by default, with "Desligado: só você vê o link."; A's profile
    then says "O link do repositório está escondido.". The card shows A's
    insignias and project XP, apart from lesson XP, and the repository link
    only while the switch is on ("Ligado: quem abrir seu perfil vê o link.").
    The guest sees no build section. Project XP is in no ranking.
  - Note: NOT RUN, no second account.

- [ ] **D9 The guide in the player's language.** *Who: two accounts.*
  - Steps: the guide link shows only for the next stage and only when its
    island is won. B beats `rust-compiler-gate`, links R4 and looks before the
    first check. A looks the same way: after D7, link R1 again and do not
    check.
  - Expected: B sees "Open the guide (stages/0/README.md)" and A "Abrir o
    guia (stages/0/README.pt.md)"; each opens that file in the player's own
    repository, in that language.
  - Note: QA, 2026-12-22, staging at `fcaa3bf`. Account A, in Portuguese: P.
    Account B, in English: NOT RUN, no second account.

- [ ] **D10 Tracks without a project (owner's rule).** *Who: one account (B,
  before linking R4).*
  - Steps: with the track Java (chosen at the first sign-in, or set by sailing
    to the Java island), open the panel on "Your project" and on "On call". Repeat
    with the track Kotlin (sail to its first island). Then sail to
    `rust/fundamentals`: it sets the track back to Rust, which D2 needs.
  - Expected: "Your project" shows "This track’s project has not opened yet."; "On
    call" shows "Link your project in the “Your project” tab to get tickets."
    and its button leads to the "Your project" tab. No blank panel, no text key, no Rust
    link form.
  - Note: 2026-12-22, partial.
    - Staging, at `96624416`: one Java-track account, in Portuguese, on a
      desktop. With the Java chip and with the Python chip, both tabs show the
      right text and the button to the Project tab (Python also offers the
      Bench).
    - **Local, not staging**, at `276e927`, with `dev-login` accounts, a
      release build of the client and headless Chrome: Java and Kotlin in
      English at 1000x800; Java and Kotlin in English and in Portuguese on an
      **emulated** 390x844 phone (touch, scale 3). All six pass: the expected
      texts, the button leads to the Project tab, no blank panel, no text key,
      no Rust link form, nothing cut off or overflowing. Each track was chosen
      at the first sign-in of a new account; no sailing.
    - Not run: Kotlin in Portuguese on a desktop, a real phone, and English,
      Kotlin and a phone on staging. The item is not marked: part D is a check
      of staging, and its text does not allow a local run in its place.

- [ ] **D11 The earlier checklists.** *Who: a guest; the accounts; the
  owner for the optional parts.*
  - Steps: rerun on this SHA:
    [`m1-presence.md`](m1-presence.md) items 1 to 4 (guests),
    [`m1-6-top-down.md`](m1-6-top-down.md) T1 (two guests),
    [`m2-accounts-chat.md`](m2-accounts-chat.md) B (guest),
    [`m3-lessons.md`](m3-lessons.md) B and
    [`m4-world-map-tracks.md`](m4-world-map-tracks.md) B (guest). The local
    items of those files (server restart, the 51st guest, part A) are not
    staging checks. Their part C (owner) is optional. Leave out the rollback
    rehearsals (`m2-accounts-chat.md` D, and B10 of the M3 and M4 files: see
    D13), and B7 (the old isometric view) and B8 (an old size limit: see D12)
    of `m2-accounts-chat.md`. B1 of that file asks for a deploy run whose
    `headSha` is the tested SHA; that is not reliable (run 51004053506 has the
    `headSha` `7932178` and published `96624416`), so use the published SHA of
    D1 there.
  - Expected: every item that passed before passes now.
  - Note: QA, 2026-12-22, partial, as a guest on staging at `96624416`.
    `m1-presence.md`: 1 and 4 pass, 2 and 3 partial. `m1-6-top-down.md` T1:
    partial. `m2-accounts-chat.md`: B2 to B6 pass. `m3-lessons.md` B: partial.
    The rest was not run (walls and gestures, sitting and leaving, the end of
    a chapter, the boss, the Java track, `m4-world-map-tracks.md` B). On
    staging QA saw only the common core's track.

- [P] **D12 Sizes as served.** *Who: anyone.*
  - Steps:
    `W=$(curl -s https://staging.lambdaria.dev/ | grep -o 'lambdaria-client-[0-9a-f]*_bg\.wasm' | head -1)`,
    then `curl -s https://staging.lambdaria.dev/$W | gzip -9c | wc -c`. For
    Pyodide, with
    `U=https://staging.lambdaria.dev/runtimes/pyodide/314.0.8`, run
    `curl -s $U/<file> | wc -c` for `pyodide.mjs`, `pyodide.asm.mjs`,
    `pyodide.asm.wasm`, `python_stdlib.zip` and `pyodide-lock.json`, and again
    with `-H 'Accept-Encoding: br, gzip'` for the bytes on the wire.
  - Expected: the `.wasm` is at most 1,048,576 B (ADR 037); record it in the
    header. Record the Pyodide totals and compare with the 13.5 MB the
    download card shows.
  - Note: 2026-12-22, on `96624416`: `.wasm` 877,906 B (gzip -9). Pyodide:
    13,530,536 B in five files, as the card says; 6,333,993 B on the wire.
    Measured again on `33d49b9`, the first deploy with PR #352: `.wasm`
    877,906 B, the same 13,530,536 B of Pyodide, 6,334,234 B on the wire.

- **D13 Rollback rehearsal: NOT-RUN.** *Who: nobody in this run; the manual
  path is the owner's.* The deploy refuses a commit older than
  the published one ("Not published", `.github/scripts/deploy-gate.sh`), so
  re-running an old deploy no longer rolls back. What remains in
  [`../deploy.md`](../deploy.md) ("Rollback") is a revert PR into `main`, or a
  manual change of the server on the VM, which waits for the owner's approval.
  It does not hold M4.5.

- [P] **D14 Not forced on staging: busy and the reserve.** *Who: a developer
  with the dev database.* Spending the server's budget would block real
  players.
  - Steps:
    `cargo test -p lambdaria-server --test it -- build_github:: build::`.
  - Expected: all pass, the count is not 0, and among them are
    `reserve_of_ten_is_never_spent`,
    `busy_names_reset_time`, `check_refused_when_budget_cannot_cover_it`,
    `budget_resets_after_reset_time`, `one_check_per_account_per_two_minutes`,
    `check_when_busy_names_reset` and `check_too_soon`.
  - Note: 2026-12-22, code of `7932178`: all passed, with every test named
    above. That code is older than PR #328, so they ran as
    `--test build_github --test build`.

- [ ] **D15 Designer screenshots.** *Who: accounts A, B and C, and a guest.*
  - Steps: during the items above, before D7 removes the states, at the tested
    SHA, desktop 1000x800 and phones 390x844 and 360x800,
    day and night, PT and EN:
    - the HUD with the "Workshop" button (account) and without it (guest);
    - the "Your project" tab: no project, a refused link, linked (waiting, passed,
      failed, not checked), too soon, the unlink dialog, the switch off and
      on, a track with no project;
    - the Bench tab: the list, the download card and an exercise;
    - "On call": no project, every incident locked, available, offered, open,
      resolved, and "How it works";
    - the profile and the player card: no insignia, a stage insignia, an
      incident insignia, the link hidden and shown.
  - Expected: saved under `~/OpenBot/Shared/lambdaria-design/` with a list of
    file, screen, state and SHA; what could not be captured is listed with the
    reason. States that staging cannot produce (busy, portfolio complete) come
    from the debug views `?build=busy` and `?build=complete`, marked as such.
    The Designer approves them.
  - Note: 2026-12-22, code of `fcaa3bf`, partial. The Designer approved a
    sample of the captures, from staging (account A, Portuguese, day) and from
    the local server of D6 (made-up wins, see D6).
    - The HUD of a guest on staging has no "Project" button at 1000x800,
      390x844 and 360x800, in Portuguese and in English: ok.
    - Not captured: the incident insignia (account menu and player card), and
      "On call" resolved in every size and language (there is one capture:
      Portuguese, day, 1000x800).

- [ ] **D16 A tab left open during a deploy.** *Who: one account (A).*
  - Steps: before a merge deploys, sign in, open the Workshop and leave
    the tab open. After the deploy, without reloading, look at the panel and
    the connection status, then press "Conferir meus testes". Record both SHAs
    (D1).
  - Expected: the tab reconnects by itself ("Sem conexão. Tentando de
    novo…", then connected) and runs the old client until a reload; a deploy
    that changed the protocol shows "O jogo foi atualizado. Recarregue a
    página." instead. The build screen is not asked for again, so it shows
    what it had. Record what happens to the open panel and to the check.
  - Note: NOT RUN: no deploy was watched with the panel open.

---

## E. The panel's own file

The panel (Your project, Bench and On call) is downloaded the first time a player
opens it. Keep the network tab open, filtered by `/project/`.

- [ ] **E1 Who downloads it.** A guest enters and opens every menu: no request.
  An account that has the Workshop button does the same without pressing it: no
  request. The button, or P, then asks for `project.js` and `project_bg.wasm`,
  once; closed and opened again, it asks for neither.
- [ ] **E2 On its way.** With the network throttled, press "Workshop": the window
  is there at once with "Loading…", and the keys do not move the player. When
  the panel comes it takes its place and has the focus. Closed before that (the
  close button, Escape, a tap outside), nothing opens later, and the focus is on
  the Workshop button.
- [ ] **E3 It did not come.** Block `/project/*` and press it: the window says it
  could not load, with "Try again". Allow it again and press the button: both
  files are asked for again, and the panel opens. When nothing comes for 30
  seconds, the same text shows.
- [ ] **E4 One step at a time.** In an exercise, or with the download card open,
  Escape goes back to the list; the next one closes the panel, with the focus on
  the Workshop button. L and B open their windows, and the panel is gone.
- [ ] **E5 It remembers.** Type in an exercise, close the panel and open it
  again: the code is there. Close it during a run: the run stops. Sign out and
  enter with another account: nothing of the first one shows.
- [ ] **E6 The two agree.** Link a project in the panel, or check it: the profile
  and the player card show the new state without a reload. Enter again in the
  other language: the panel's texts follow.

---

## Result

Fill in as the parts are run.

State of M4.5 (2026-12-22): code complete; checked on staging with one
account. What was not run is written as not run below. The first half of D3,
D7 and D8 on the player card, D16 and the missing captures of D15 go to the
staging check of M4.6 (Task 22).

| Item | Result | Note |
|---|---|---|
| A1.1 to A1.9 | Not recorded | No result was found for the local checks |
| A2.1 | P | QA, staging `ab8bc17` |
| A2.2 | P | QA, staging `ab8bc17` |
| A2.3 | P | QA, staging `ab8bc17` |
| A2.4 | Partial | QA, staging `ab8bc17`: smoke test only; see D11 |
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
| C1 | P | |
| C2 | P | QA, `e6aac0e` |
| C3 | P | QA, `e6aac0e` |
| C4 | P | QA, `e6aac0e` |
| D1 | Partial | Start P at `fcaa3bf`, with #352; the SHA at the end was not recorded |
| D2 | Partial | Account A, PT: P. Account B, EN: NOT RUN, no second account |
| D3 | Partial | Second half P. First half NOT RUN: the boss was already beaten |
| D4 | Partial | Screen P. Log NOT RUN: it is on the VM |
| D5 | P | QA, staging `fcaa3bf` |
| D6 | P, local | Real GitHub, local server, code of `fcaa3bf`. NOT-RUN on staging (many hours of play) |
| D7 | Partial | Account A: P. Player card: NOT RUN, no second account |
| D8 | NOT RUN | No second account |
| D9 | Partial | PT: P. EN: NOT RUN, no second account |
| D10 | Pending | Staging: Java and Python, PT, desktop (`96624416`). Local, emulated phone (`276e927`): Java and Kotlin pass |
| D11 | Partial | QA, guest, staging `96624416` |
| D12 | P | `.wasm` 877,906 B at `33d49b9`, within the ceiling |
| D13 | NOT-RUN | The deploy refuses older commits; the manual path waits for the owner |
| D14 | P | |
| D15 | Partial | Designer approved a sample at `fcaa3bf`; the incident insignia and most of "On call" resolved not captured |
| D16 | NOT RUN | Needs a deploy during the run |

## Defects found

| Item | Observed | Expected | Severity | State |
|---|---|---|---|---|
| D3 | The Project panel kept the old state when reopened: `GET /me/build` was asked only at sign-in and after a refused incident offer (QA, reproduced locally, 2026-12-22) | A reopened panel shows the island just won | Non-blocking | Closed: fixed by PR #366 (`073442d`), which asks again each time the panel opens |
| D6 | In the account menu and on the player card, the incident insignia's screen-reader name has the id (`unbounded-query`), not the title (found by reading `insignia_label`, `crates/client/src/build_profile.rs`) | The incident's title, as on the "On call" tab | Non-blocking | Fixed in M4.6 Task 7 (the title, in the language of who looks), to be checked in M4.6 Task 22 |

Part B (2026-12-22): none found.

D10, local run (2026-12-22, `276e927`): none found.

Non-blocking notes:

- B2.2 (2026-12-22): after a pass, changing one character locks the mark, and
  typing back exactly the passed code unlocks it without a new run.
