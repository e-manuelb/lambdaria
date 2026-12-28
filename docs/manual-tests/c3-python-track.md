# C3 manual test: the Python track

**Purpose.** The closing checklist of the Python track
([`c3-track-python.md`](../superpowers/plans/c3-track-python.md), Task 67).
QA Conteúdo runs it on staging at the close of C3, and again whenever Python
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

## Checklist

### Content and catalog

- [ ] **1.** `/health` shows `"content":"ok"` with the new version.
- [ ] **2.** The catalog shows the Python tab with 8 islands, in PT and in EN.
  Island 1 is open and islands 2 to 8 are locked for a new account.

### A guest, in PT and in EN

- [ ] **3.** Plays a `python-fundamentals` chapter with a trap, an incident and
  every question type.
- [ ] **4.** Keeps that progress after a reload.
- [ ] **5.** Fights `python-indent-imp` (generic figure).

### An account on the Python track

- [ ] **6.** Beats `python-indent-imp`, and `python-objects-and-types` opens.
- [ ] **7.** Plays one chapter in `python-concurrency` and one in
  `python-backend`, opened with progress seeded in `progress_chapters` and
  `boss_victories` through `psql`, as step A4.2 of the
  [M3 checklist](m3-lessons.md) does.
- [ ] **8.** Opens a core master with a bound chapter (`fin-money`) and sees the
  Python chapter variant, Python file names and commands, and Python questions.
- [ ] **9.** Gets a Python variant in a spaced review.
- [ ] **10.** Sees Python code colored in the IDE.
- [ ] **11.** Sails to `python/python-fundamentals` from the dock and sees the
  generic island in the Python biome, with the masters on their spots.

### The other tracks and the build

- [ ] **12.** Accounts on the Java, Rust and Kotlin tracks see the same core
  chapters as before C3.
- [ ] **13.** The release `.wasm` is within the ceiling (ADR 037). Apart from the
  Python highlighter (Task 66), C3 changes no client code.
- [ ] **14.** The [M3 checklist](m3-lessons.md) (core and Java) still passes, and
  so do the C1 and C2 checklists, if those tracks are closed.

## Defects found

None recorded: the checklist has not been run yet.
