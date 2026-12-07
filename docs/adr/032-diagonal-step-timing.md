# 032. Diagonal steps take √2 times as long

- **Status:** Accepted (approved by the Tech Lead from the owner's feedback, 2026-12-07)
- **Date:** 2026-12-07
- **Changes:** spec 6.4 (Timing) and the timing part of ADR 011 (movement model)

## Context

M1.6 brought eight-direction movement with the rule "a diagonal step takes
the same time as a straight one" (spec 6.4). A diagonal step covers √2
tiles, so with that rule a character walking diagonally moves √2 ≈ 1.41
times faster on screen than one walking straight: 181 world px/s against
128 in a per-frame trace of the plaza (board row 371). Testing staging, the
owner saw the character speed up whenever it walked or turned on a
diagonal, and asked that it move at the same speed in every direction.

The timing is not only drawing: the server uses it to know which tile a
walker is on (`path::steps_walked`, ADR 011) and when a walk ends, to judge
key steps and the arrival for doors and seats. Client and server must keep
the same clock, so the fix belongs in `shared`, not in the client alone.

## Decision

- A straight step takes `STRAIGHT_STEP_MS` = 250 ms (4 tiles per second, as
  before). A diagonal step takes `DIAGONAL_STEP_MS` = 354 ms: √2 × 250 =
  353.55 ms, rounded up to a whole millisecond so a diagonal is never
  faster than a straight line. Both constants live in
  `shared::protocol`; `shared::path::step_ms` picks one per step.
- `shared::path::steps_walked(from, path, elapsed_ms)` counts whole steps
  with each step's own time, and `walk_ms(from, path)` is a walk's length
  in time. The server uses them for a walk's tile, its last step and its
  arrival; the client uses `steps_walked` for the tile it plans re-routes
  from, and draws each segment for the same time (`Point::travel_ms`, which
  also gives a slanted re-route segment its share).
- No message changes; the protocol version stays 2. The early-step slack
  (`STEP_EARLY_SLACK_MS`, 100 ms) is unchanged.

## Consequences

- The on-screen speed is 128 world px/s in every direction, through turns.
  A diagonal click path takes up to 41% longer than before; straight walks
  are unchanged.
- **Mixed versions during a deploy.** An old client (diagonal steps 250 ms
  apart) talking to a new server sends each held-diagonal step about
  104 ms early, just past the 100 ms slack, so some of them get a
  `Corrected`. The walk in progress goes on, the next step is taken, and
  the player keeps moving at no more than the new pace: corrected, never
  frozen (`room::tests::an_old_client_holding_a_diagonal_is_corrected_not_frozen`).
  Straight steps and click walks are unaffected (a click walk is timed by
  the server and drawn by the client; an old client draws its diagonals a
  little fast and waits at the end). A reload picks up the new client.
