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

**Parts.** A: slice (a), project linking and CI reading, **dormant**
(Task 12): local checks, then the staging check before any real project
file exists. B: slice (b), the workshop (to be written in later tasks).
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

- [ ] **A2.2 The entry point is hidden.**
  - Steps: sign in on staging with GitHub (and once as a guest); look for
    the "Project" button in the HUD and press P.
  - Expected: no button and no panel, for both: there is no project file
    yet, and no workshop exercises.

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

To be written in later tasks (Task 17).

## C. Slice (c), on call

To be written in later tasks (Task 20 and Task 23).

## D. Slices (a) and (c) on staging with the published template

To be written in later tasks (Task 23).

---

## Result

Fill in as the parts are run.

| Item | Result | Note |
|---|---|---|

## Defects found

| Item | Observed | Expected | Severity |
|---|---|---|---|

Non-blocking notes:
