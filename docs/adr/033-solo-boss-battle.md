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
  `crates/server/src/boss.rs` and `crates/server/tests/it/boss.rs`.

## Boss lines, counters, ticket header and code options (M4 Task 3, 2026-12-09)

### Context

The M3 battle screen had to guess what the content already knew: the
boss's lines were in the quiz but never sent, the client counted items
itself, a ticket card's id and severity were buried in its text, and a
phase 2 choice whose options are code (the Atlas `codigo`) was guessed
from line breaks. M4's battle screen (Task 15) needs them from the
server, and ADR 004's rule still holds: no answer before the answer.

### Decision

Protocol v2, additive only (ADR 020): every new field has
`#[serde(default)]`, and the optional ones are left out of the JSON when
empty, so an old client ignores them and an old server's frames still
decode.

- `BossStarted` gains `lines: Option<BossLines>`: `start`, `phase2`,
  `defeat` and `victory`, in the player's language (Portuguese when the
  boss has no text in it). The server always fills it.
- `BossRefused` gains `line: Option<String>`: the boss's `locked` line, on
  a `Locked` refusal of a boss the content has. An unknown boss, content
  without the quiz and the other refusals carry none.
- `BossTurn` gains `n`, `of` and `phase`: item `n` (from 1) of the `of`
  items of `phase` (1 for the attacks, 2 for the questions). `n` is the
  items of the phase beaten so far plus one, so a wrong answer, which puts
  the item back at the end of its queue, keeps the count. The Atlas battle
  shows only the phase and the boss's life bar; this is the count of the
  approved M3 reference (`battle-attack-of`, `quiz-question-of`), made from
  `Battle::left_in_phase`.
- A `ticket` attack's `BossView::Attack` gains `ticket: Option<TicketView>`
  with the header the content writes at the start of the text, `"INC-6120
  · SEV-2 · ..."`: `id` (capital letters, a dash, digits), then `severity`
  (`SEV-<n>`), each only when the text starts with it, and `body`, the text
  after them. The quiz has no separate header fields; `text` stays whole
  for older clients. No bundle field changed, so `BUNDLE_FORMAT_VERSION`
  stays (ADR 029).
- A phase 2 `QuestionView::Choice` gains `code: bool` and `lang`: `true`,
  with the item's code language, when the choice comes with code (the
  quiz's `choice` with a `code` text, converted from the Atlas `codigo`).
  Chapter questions leave both empty. (Replaced on 2026-12-25; see "The
  code of a choice" below.)

None of these is an answer. The lines are the boss's taunts; the counters
are positions in the queues, which the player sees anyway; the ticket's id
and severity are part of the card's own text; the code flag says how the
options are drawn, not which one is right. The right technique or option
still travels only in `BossResult`, after the player answered.

### Consequences

- A ticket whose text does not start with an id or a severity (a few
  Atlas tickets start with a status, an offer or a postmortem) has a
  `ticket` with only `body`, equal to `text`.
- Code: `crates/shared/src/study.rs` (`BossLines`, `TicketView`,
  `QuestionView::Choice`), `crates/shared/src/protocol.rs`,
  `crates/shared/src/battle.rs` (`left_in_phase`),
  `crates/server/src/boss.rs` (`ticket`, `locked_line`, `Fight::turn`),
  `crates/server/src/ws.rs` (`locked_line`); tests in
  `crates/server/tests/it/boss.rs` (with the fixtures in
  `crates/server/tests/fixtures/boss-items`), `crates/shared/src/study.rs`
  and `crates/server/src/boss.rs`.

## Note (2026-12-25): the group battle

The group battle of M8 has its own records: its rules in
[ADR 061](061-group-battle-rules.md) and its task on the server in
[ADR 062](062-group-battle-task.md). It wraps the machine described here.
The rules of the solo fight do not change.

## The code of a choice (2026-12-25)

### Context

A `choice` may come with code, and its question then asks about it. The
server never sent that code: a chapter and a review sent nothing, and a boss
battle sent only `code: true`, which drew the options as code. The player had
to answer without the text the question was about.

### Decision

- `QuestionView::Choice` gains `snippet: Option<String>`, the code as the
  content has it, and `lang` is now that code's language. The server fills
  both in one place (`Question::view`), for chapters, reviews, boss battles
  and duel rounds (ADR 056). Without code neither is in the JSON, even if the question's meta
  names a language.
- `code: bool` is gone. An older client reads the missing flag as `false`
  and ignores `snippet`; a new client ignores an older server's flag. The
  protocol version stays (ADR 020).
- The client draws the snippet between the question and the options. It is
  read, never picked, and a long one scrolls inside its own block.
- Options are drawn as code only when one of them has a line break, in
  `lang` or else in the boss's track's language. The snippet does not decide
  it: many of these questions have words or printed output as options.

The snippet is not an answer: it is what the question is about.

### Consequences

- A boss option that is a single line of code is now drawn as plain text.
  If that reads badly, the server can mark such options from the content;
  "it has a snippet, so its options are code" stays rejected.

## Links

- Spec, sections 3, 6.6, 7.3 and 11.
- [M3 plan](../superpowers/plans/m3-lessons.md), Task 14.
- ADRs [004](004-assessment-in-private-repo.md),
  [020](020-interiors-as-rooms.md), [030](030-study-protocol.md),
  [031](031-progress-unlocking-review-receipts.md).
