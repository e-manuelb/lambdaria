# 037. Client wasm size ceiling

- **Status:** Accepted (decided by the owner 2026-12-07)
- **Date:** 2026-12-07

## Context

The client is one release `.wasm` that every player downloads before the
game starts, on phones too (spec 12.4). M3 gave it a growth budget of 15%
over its start (457,218 B gzip, so 525,800 B), and the lesson screens, the
IDE and the Rust highlighter of the C1 track (Task 68) were reaching it. A
budget per milestone would have to be decided again every time; the owner
chose one fixed limit instead.

## Decision

- **Ceiling:** the release `.wasm`, compressed with `gzip -9`, is at most
  **1,048,576 B (1 MB)**, for M3 and every later milestone. It replaces the
  M3 budget of 525,800 B.
- **A ceiling, not a target.** Every client PR still measures the size as
  CI's "Report .wasm size" step does (`gzip -9c dist/*.wasm | wc -c` after
  `trunk build --release`) and states it. The client does not grow without
  a reason, and a big jump is explained in its PR.
- Rejected: a new percentage budget per milestone (a decision to repeat
  each time, and it blocks work like Task 68 while it waits).

## Consequences

- A PR that would cross 1,048,576 B does not merge; it explains what it
  tried and goes to the Tech Lead, who takes it to the owner.
- Rule: every client PR reports the `gzip -9` size and, for a big jump,
  why. New dependencies still justify their weight (spec 16).
- CI measures the size (`.github/workflows/ci.yml`, "Report .wasm size") and
  fails above the limit, since the note of 2026-12-25 below.

- **What keeps the client small (2026-12-24).** The client reached 981,516 B
  on `main` and 1,047,885 B with the next two PRs. These choices took it back
  to 864,129 B and 923,249 B, and a change that undoes one shows in the
  size:
  - `opt-level = "z"` belongs to the `wasm-release` profile, so it covers
    every crate, `lambdaria-shared` too (`Cargo.toml`).
  - `wasm-opt` puts functions with similar names side by side, where gzip
    finds the repeats (`crates/client/index.html`).
  - The `.ftl` files are read while the client compiles
    (`crates/client/build.rs`); the Fluent library is only in the tests. A
    Fluent feature the game does not use yet stops the build with the
    message's key, and then goes into `build_texts.rs` and `src/i18n.rs`.
  - Nothing in the release client calls `parse::<f64>()`: its tables alone
    are about 14 KB.
  - The world map's outlines are stored as steps from corner to corner
    (`worldmap::fill_shape`).
  - Since 2026-12-28: sort a new list with `order_by` or `sorted`
    (`crates/client/src/sorting.rs`) where its key fits in numbers. They
    share one copy of the sort.

## Note (2026-12-25, decided by the owner): files downloaded on demand

- The ceiling of 1,048,576 B is for the game's file, the one every player
  downloads.
- A file that is downloaded only when it is used has a limit of its own:
  **307,200 B** each, `gzip -9`. The moderation panel is the first
  ([ADR 063](063-panel-on-demand.md)); the workshop and the battles may
  follow.
- A limit may rise if it must: first split what can be split, and only then
  take the smallest increase that solves it, measured, explained in the PR
  and noted here.
- **2026-12-28: the second file on demand** is the project panel (Project,
  Bench and On call), in `/project/`, with the same limit of 307,200 B. The
  game's file went from 1,039,626 B to 980,310 B, and the project panel's is
  268,065 B.
- **2026-12-28: the third file on demand** is the windows of a group (M8), in
  `/group/`, with the same limit of 307,200 B. With them inside, the game's
  file was 1,051,662 B, over the ceiling. It is now 1,041,030 B, and the windows'
  is 148,176 B.

## Links

- Spec 12.4 (client) and 16 (dependencies).
- M3 plan, Global Constraints (`docs/superpowers/plans/m3-lessons.md`).
- C1 plan, Task 68 and open question 1 (`docs/superpowers/plans/c1-track-rust.md`).
