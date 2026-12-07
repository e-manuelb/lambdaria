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
- CI only reports the size today (`.github/workflows/ci.yml`, "Report .wasm
  size"); it does not enforce the ceiling. Review does.

## Links

- Spec 12.4 (client) and 16 (dependencies).
- M3 plan, Global Constraints (`docs/superpowers/plans/m3-lessons.md`).
- C1 plan, Task 68 and open question 1 (`docs/superpowers/plans/c1-track-rust.md`).
