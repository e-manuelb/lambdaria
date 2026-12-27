# 004. Assessment in a private repository

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

Lessons are open ([ADR 003](003-content-in-git-imported-to-postgres.md)), but
duels and bosses only mean something if players cannot look the answers up.
The pattern is "open teaching, closed competitive assessment".

## Decision

- Everything that assesses (questions, traps, answer keys, the bosses' right
  techniques and the duel bank) lives in the private repository
  `lambdaria-quiz`, with the same format and CI checks as the public one.
- The import step on deploy reads both repositories into PostgreSQL.
- **Answers never reach the client**, not even in solo reviews: the client
  asks the server whether an answer is right.
- The check "only asks what was taught before" runs in the private
  repository's CI, which fetches the public lessons.

## Consequences

- **Rule:** never send an answer key or a "correct" flag to the client before
  the player has answered, and never add assessment content to this
  repository. Pull requests adding questions here are not accepted.
- Outside readers cannot fix a question directly; they use the in-game
  "report question" button (planned).
- The server is the judge for every result (see
  [ADR 002](002-json-envelope-protocol.md)). No assessment code exists yet;
  it arrives with the lessons and duel plans.

## Links

- Spec, sections 7.3 and 12.6.

## Note, 2026-12-24: no duel bank

The owner decided on 2026-12-22 that duels use the lesson questions, so the
duel bank named above does not exist ([ADR 056](056-duel-rules-and-questions.md)).
