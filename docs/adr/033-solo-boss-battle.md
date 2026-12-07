# 033. The solo boss battle: a shared machine, judged on the server

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

Each island has bosses that can be fought alone (spec 6.6), and beating
them opens the next island (ADR 031). The Atlas, whose behavior M3 carries
over, has fixed rules for its battles, which players already know. The
spec's anti-goals "unfair" and "can be cheated" (section 3) and its rule
that answers stay on the server (7.3) apply: health, coffees and every
right or wrong must be decided on the server. M8's group battle will need
the same rules with helps and a boss life scaled to the group.

## Decision

- **The Atlas numbers.** The player has **100** health and **2** coffees.
  A coffee gives back **50** health, never above 100, does not use the
  turn, and is refused at full health. A wrong answer costs **25** health;
  a right one takes one life from the boss. The boss's life is the number
  of phase 1 attacks plus phase 2 items. Health at 0 is a defeat; no items
  left is a victory.
- **The queue rule.** Phase 1 is a queue of the boss's attacks, in an
  order shuffled per fight; phase 2 a queue of its items, in the content's
  order, once phase 1 is empty. A wrong answer puts the item back at the
  **end of its own queue**, so it comes back after the others.
- **Phase 1 options.** An attack asks "Which technique solves it?" with
  the player's techniques from the boss's island plus the right one, at
  most **8**, shuffled for each asking; with more, the right one and a
  random draw of the others (the Atlas rule, `MAX_TECNICAS`). Phase 2 items
  are asked as chapter questions are: options shuffled for each asking,
  and a pick is the index as shown (ADR 030).
- **The machine is in `shared` and blind to answers.**
  `shared::battle::Battle` keeps health, coffees, the two queues and the
  phase, and knows items only by index. The server judges each answer
  against the private key and tells it `answer(right)`. It is pure, so it
  is unit-tested without a server, the client may use it to draw, and M8's
  group battle can reuse it with helps and a scaled life.
- **`reveal` after the answer.** `BossResult` carries the right technique
  or answer (as shown in that asking) and the `why`, after a wrong answer
  too: that is the Atlas behavior, and in solo study the answers are meant
  to be learned (owner, 2026-12-07). Nothing in `BossTurn` says which
  option is right.
- **Per connection.** A fight is the connection's own state, like a study
  session (ADR 030): `LeaveBoss`, `StartChapter`, `StartReview`, a new
  `StartBoss` or the disconnect ends it, even when that `StartBoss` is
  refused (intentional: the player has left the old fight behind).
  Starting a fight ends the chapter going on. Nothing is saved before a
  victory.
- **Starting** follows Task 9's `boss_available`: the boss's island open,
  its masters done, its bosses beaten (`Locked { missing }`). Guests fight
  only on the first island of each track (`SignInToPlay`). Without the
  quiz, `AssessmentUnavailable`. A beaten boss can be fought again; it
  changes no progress. A boss id over 64 bytes (`MAX_BOSS_ID_LEN`) is
  `Locked { UnknownBoss }` before any lookup.
- **Only offered picks are judged.** A `BossAnswer` the current item did
  not offer (a technique not among the buttons, a pick of the other
  phase's kind, an option or line outside the question) is refused with
  `InvalidPick`: it costs no health and requeues nothing.
- **Victory.** An account's is stored in `boss_victories` (migration 0011,
  insert-only), then a new `Progress` follows; a guest's is kept on the
  connection and sent as a signed `Receipt` of kind `Boss` (ADR 031).
  Beating every boss of an island opens the next one (ADR 031's rule).
- **Messages** (protocol version 2, additions only, ADR 020):
  `StartBoss`, `BossAnswer { pick }`, `DrinkCoffee`, `LeaveBoss`;
  `BossStarted`, `BossTurn`, `BossResult`, `BossCoffee` (the coffee's
  answer, which the plan did not name), `BossOver` and `BossRefused` with
  `Locked`, `SignInToPlay`, `AssessmentUnavailable`, `NoBattle`, `NoCoffee`,
  plus `SlowDown` (boss messages share the study rate limit),
  `ServerError` (the victory could not be saved) and `InvalidPick` (added
  later; an older client cannot decode it and drops the frame). Logs
  carry counts only.

Alternatives that lost:

- The machine on the server only: the client could not draw the same
  numbers, and M8 would copy the rules.
- The machine holding the keys: `shared` would need an answer type, which
  ADR 004 and the M3 plan forbid there.
- Revealing the right answer only after a right one: harder to learn from,
  and not the Atlas.

## Consequences

- Revealing after a wrong answer makes a retried item easy; the reshuffle
  and the 25 health it cost keep it from being free. Bosses decide unlocks,
  so this is a choice for learning over difficulty.
- A save error after the last right answer ends the fight with
  `ServerError` and records nothing: the player fights again.
- Code: `crates/shared/src/battle.rs`, `crates/shared/src/study.rs`
  (`BossPick`, `BossView`, `BossRefusal`, `AttackFormat`),
  `crates/shared/src/protocol.rs`, `crates/server/src/boss.rs`,
  `crates/server/src/ws.rs` (`on_boss`, `start_boss`, `boss_answer`,
  `boss_won`); tests in `crates/shared/src/battle.rs`,
  `crates/server/src/boss.rs` and `crates/server/tests/boss.rs`.

## Links

- Spec, sections 3, 6.6, 7.3 and 11.
- [M3 plan](../superpowers/plans/m3-lessons.md), Task 14.
- ADRs [004](004-assessment-in-private-repo.md),
  [020](020-interiors-as-rooms.md), [030](030-study-protocol.md),
  [031](031-progress-unlocking-review-receipts.md).
