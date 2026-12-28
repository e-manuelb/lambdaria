# C4 manual test: the JavaScript and TypeScript track

**Purpose.** The closing checklist of the JavaScript and TypeScript track
([`c4-track-js-ts.md`](../superpowers/plans/c4-track-js-ts.md), Task 36).
QA Conteúdo runs it at the close of C4, and again whenever JS/TS
content changes. An item passes only if the whole expected behaviour holds.
Mark each `[ ]` with `P` (pass) or `F` (fail, and a note), and list every
failure in "Defects found".

```
Tested SHA: (not run yet)
Staging URL: https://staging.lambdaria.dev (server https://api-staging.lambdaria.dev)
Tester: QA Conteúdo
Date:
Release .wasm size (gzip -9):
```

**Status.** The content of the track is complete in the repository. The staging
check is pending: nothing below has been run yet.

## Setup

- Items 1 to 5 run on staging.
- Items 6 to 12 need an account on the JS/TS track (choose
  `JavaScript · TypeScript` in the first-login screen), and most of them `psql` on its
  database. Run them on a local setup, as
  step A0 of the [M3 checklist](m3-lessons.md) describes, or on staging if
  someone with access to its database seeds the rows. Note which one in the
  result.
- `<id>` is the account id (`select id, display_name from accounts;`). Reload
  the page after each change made in `psql`.

## Checklist

### Content and catalog

- [ ] **1.** `/health` answers `"content":"ok"` with the new
  `content_version`.
- [ ] **2.** In PT and in EN, the catalog (**Lições** / **Lessons**) lists the
  JS/TS track with 8 islands. Island 1 is open and islands 2 to 8 are locked for a
  new account.

### A guest, in PT and in EN

- [ ] **3.** Plays chapters of `js-first-program` until a trap, an incident
  and each question type (choice, bug line, completion) have appeared.
- [ ] **4.** Keeps that progress after a reload.
- [ ] **5.** Finishes the required chapters of the four masters of
  `js-fundamentals` (a guest's progress cannot be seeded) and fights
  `js-loose-equality` (generic figure).

### An account on the JS/TS track

- [ ] **6.** Beats `js-loose-equality`, and `js-typescript` opens. To skip the
  lessons, seed the four masters first:

  ```sql
  insert into progress_chapters (account_id, master_id, required_done) values
    (<id>, 'js-first-program', 4),
    (<id>, 'js-values-and-control-flow', 4),
    (<id>, 'js-functions-and-closures', 4),
    (<id>, 'js-objects-and-classes', 4)
  on conflict (account_id, master_id) do update set required_done = 4;
  ```

- [ ] **7.** Plays one chapter in `js-event-loop` and one in
  `js-backend`, both opened by seeding the bosses of the islands before
  them:

  ```sql
  insert into boss_victories (account_id, boss_id) values
    (<id>, 'js-loose-equality'),
    (<id>, 'js-any-escape'),
    (<id>, 'js-mutating-sort'),
    (<id>, 'js-unhandled-rejection'),
    (<id>, 'js-starved-loop')
  on conflict do nothing;
  ```

- [ ] **8.** Opens chapters 1 and 2 of `js-browser-and-web-apis` (island
  `js-runtime`). Their examples have no command and no output: **Run** shows in
  the IDE, and the terminal prints neither a command nor any output line. Seed:

  ```sql
  insert into boss_victories (account_id, boss_id) values
    (<id>, 'js-dangling-connection'),
    (<id>, 'js-floating-promise')
  on conflict do nothing;
  ```

- [ ] **9.** Opens the core master `fin-money` (island `fintech`) and sees the
  JS/TS chapter variant in chapters 1, 2 and 4, JS/TS file names and commands, and
  JS/TS questions. Seed the bosses of the core islands before `fintech`:

  ```sql
  insert into boss_victories (account_id, boss_id) values
    (<id>, 'harbor-timeout'),
    (<id>, 'server-oom-killer'),
    (<id>, 'algo-sphinx'),
    (<id>, 'algo-dragon'),
    (<id>, 'dojo-sensei'),
    (<id>, 'shipyard-merge'),
    (<id>, 'library-n1'),
    (<id>, 'citadel-impostor'),
    (<id>, 'powerplant-herd'),
    (<id>, 'archipelago-split-brain'),
    (<id>, 'do-it-all-octopus')
  on conflict do nothing;
  ```

- [ ] **10.** Gets JS/TS questions in a spaced review. With the bosses of the item
  above, seed `fin-money` as finished and its review as due, then use **Review**
  / **Revisar** on its card in the catalog:

  ```sql
  insert into progress_chapters (account_id, master_id, required_done, master_done_at)
  values (<id>, 'fin-money', 4, now())
  on conflict (account_id, master_id) do update set required_done = 4, master_done_at = now();
  insert into reviews (account_id, master_id, due_at) values (<id>, 'fin-money', now())
  on conflict (account_id, master_id) do update set due_at = now();
  ```

- [ ] **11.** Sees JS/TS code in the IDE as plain text, without syntax colors: the
  JS/TS highlighter (Task 35) is not on `main` yet. Once it is, the code is
  colored.
- [ ] **12.** At the boat on the plaza's pier, opens the JS/TS archipelago in the
  dock panel and sails to `js-ts/js-fundamentals`. The island is the
  generic one, tinted with the JS/TS biome colors (olive-yellow grass, orange roofs, gold banners), with the four
  masters on their spots.

### The other tracks and the build

- [ ] **13.** Accounts on the Java, Rust, Kotlin and Python tracks see the same core
  chapters as before C4.
- [ ] **14.** The release `.wasm` (`gzip -9`) is within the ceiling of 1,048,576
  bytes (ADR 037). C4 changes no client code so far.
- [ ] **15.** The [M3 checklist](m3-lessons.md) (core and Java) still passes, and
  so does the [C3 checklist](c3-python-track.md), and the C1 and C2 ones once they exist.

## Defects found

None recorded: the checklist has not been run yet.
