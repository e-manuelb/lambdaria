# 015. Assessment format and the cross-repository check

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

Questions, traps, incidents, answer keys and bosses live in the private
`lambdaria-quiz` repository ([ADR 004](004-assessment-in-private-repo.md)).
They must point at lessons in the public repository, keep the same answer key
in every language, and be checked against what the lessons taught. Neither
repository alone can run that check.

## Decision

- **The quiz tree mirrors the content paths:**
  `<track>/<island>/<NN>-<master-id>/` holds `meta.toml`, `pt.toml` and
  `en.toml`.
- **`meta.toml` is neutral data:** per question `id`, `chapter`, `type`
  (`choice`, `bug`, `complete`), `answer` (option index from 0) or `line`
  (from 1), `lang`, `tag = "neutral" | "<track>"` and `nature`; per trap its
  `slot` and `line`; per incident its `slot` and `answer`. The answer key is
  never in a language file, so it cannot drift between languages.
- **`pt.toml` and `en.toml` are the text:** `q`, `options`, `why`, `hint`,
  trap code, incident logs, their notes and panels.
- **Bosses:** `bosses/<boss-id>/meta.toml` (island, required masters, each
  attack's `right` technique, each phase 2 item's answer) plus one language
  file per language (name, attack texts, phase 2 texts, lines).
- **The cross-repository check runs in the quiz CI,** against an anonymous
  checkout of the public repository, with the same `lambdaria-content`
  binary (`check-quiz`). It checks that every question's chapter exists,
  every slot has exactly one trap or incident and the reverse, answers and
  bug lines are in range in every language, option counts match across
  languages, bosses require existing masters, and every right technique is
  taught by one of them.
- Alternatives: assessment text inside the Markdown lessons behind a filter
  (lost: one mistake publishes answers); the check in public CI with a token
  (lost: a token in public CI could leak the private repository).

## Consequences

- **Rule:** public CI never receives a token for `lambdaria-quiz`; the quiz
  CI reads the public repository anonymously, and its logs print ids and
  counts, not question text.
- **Rule:** every question has a tag, and a question with code is tagged
  with that code's track (spec 7.1, fair duels).
- **Rule:** question ids are never reused or renumbered.
- The parser and check live in `crates/content/src/quiz.rs` and `cross.rs`
  (C0 Task 3). The format reference is
  [`docs/content-format.md`](../content-format.md).

## Links

- Spec, sections 6.5, 7.1 and 7.3.
- [C0 plan](../superpowers/plans/c0-atlas-conversion.md), Tasks 1, 3 and 4.
