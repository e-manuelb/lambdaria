# C2 manual test: the Kotlin track

**Purpose.** The closing checklist of the Kotlin track
([`c2-track-kotlin.md`](../superpowers/plans/c2-track-kotlin.md), Task 66).
QA Conteúdo runs it at the close of C2, and again whenever Kotlin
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
- Items 6 to 11 need an account on the Kotlin track (choose
  `Kotlin` in the first-login screen), and most of them `psql` on its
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
  Kotlin track with 8 islands. Island 1 is open and islands 2 to 8 are locked for a
  new account.

### A guest, in PT and in EN

- [ ] **3.** Plays chapters of `kotlin-first-program` until a trap, an incident
  and each question type (choice, bug line, completion) have appeared.
- [ ] **4.** Keeps that progress after a reload.
- [ ] **5.** Finishes the required chapters of the four masters of
  `kotlin-fundamentals` (a guest's progress cannot be seeded) and fights
  `kotlin-val-keeper` (generic figure).

### An account on the Kotlin track

- [ ] **6.** Beats `kotlin-val-keeper`, and `kotlin-null-safety` opens. To skip the
  lessons, seed the four masters first:

  ```sql
  insert into progress_chapters (account_id, master_id, required_done) values
    (<id>, 'kotlin-first-program', 4),
    (<id>, 'kotlin-types-and-control-flow', 4),
    (<id>, 'kotlin-functions-and-extensions', 4),
    (<id>, 'kotlin-classes-and-objects', 4)
  on conflict (account_id, master_id) do update set required_done = 4;
  ```

- [ ] **7.** Plays one chapter in `kotlin-coroutines` and one in
  `kotlin-backend`, both opened by seeding the bosses of the islands before
  them:

  ```sql
  insert into boss_victories (account_id, boss_id) values
    (<id>, 'kotlin-val-keeper'),
    (<id>, 'kotlin-double-bang'),
    (<id>, 'kotlin-mutable-mirage'),
    (<id>, 'kotlin-silent-catch'),
    (<id>, 'kotlin-blocked-dispatcher')
  on conflict do nothing;
  ```

- [ ] **8.** Opens the core master `fin-money` (island `fintech`) and sees the
  Kotlin chapter variant in chapters 1, 2 and 4, Kotlin file names and commands, and
  Kotlin questions. Seed the bosses of the core islands before `fintech`:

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

- [ ] **9.** Gets Kotlin questions in a spaced review. With the bosses of the item
  above, seed `fin-money` as finished and its review as due, then use **Review**
  / **Revisar** on its card in the catalog:

  ```sql
  insert into progress_chapters (account_id, master_id, required_done, master_done_at)
  values (<id>, 'fin-money', 4, now())
  on conflict (account_id, master_id) do update set required_done = 4, master_done_at = now();
  insert into reviews (account_id, master_id, due_at) values (<id>, 'fin-money', now())
  on conflict (account_id, master_id) do update set due_at = now();
  ```

- [ ] **10.** Sees Kotlin code colored in the IDE.
- [ ] **11.** At the boat on the plaza's pier, opens the Kotlin archipelago in the
  dock panel and sails to `kotlin/kotlin-fundamentals`. The island is the
  generic one, tinted with the Kotlin biome colors (green grass, purple roofs, lilac trees), with the four
  masters on their spots.

### The other tracks and the build

- [ ] **12.** Accounts on the Java and Rust tracks see the same core chapters as before C2.
- [ ] **13.** The release `.wasm` (`gzip -9`) is within the ceiling of 1,048,576
  bytes (ADR 037). C2 changes no client code.
- [ ] **14.** The [M3 checklist](m3-lessons.md) (core and Java) still passes, and
  so do the [C3](c3-python-track.md), [C4](c4-js-ts-track.md) and
  [C5](c5-go-track.md) checklists, and the C1 one once it exists.

## Defects found

None recorded: the checklist has not been run yet.
