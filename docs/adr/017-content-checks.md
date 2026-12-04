# 017. Content checks in CI

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

Spec 7.3 requires CI to enforce the content rules: only ask what was taught
before, the Atlas length limits, and every text in PT and EN. Spec 7.1 adds
that every shown output is real. Some checks need only the public lessons,
some need both repositories, and running Java examples is slow, so they
cannot all run in the same place.

## Decision

- **The checks:** structure (ids, order, slots, assessment keys rejected),
  PT/EN parity, length limits (550 words per chapter, 800 for the extra, 30
  per note, lesson and questions counted together as the Atlas
  `medir-mestre.js` does), real outputs, and the gap checks ported from the
  Atlas `checar-lacunas.js` and `checar-lacunas-perguntas.js`.
- **Gap baseline:** findings that already exist in the Atlas are recorded in
  `checks/gaps-baseline.toml` in `lambdaria-quiz`, keyed by question id and
  term. Only a new finding fails; a stale baseline entry also fails.
- **Where each check runs:**
  - public `ci`: structure, lesson-only lengths and EN completeness
    (`lambdaria-content check content`);
  - a path-filtered public `content` workflow: the real outputs of the Java
    examples;
  - quiz CI: everything that needs both halves (cross references, full
    lengths, gaps).
- **Language completeness:** `content/i18n.toml` lists the islands whose EN
  must be complete. The check reports every missing EN file (spec 10) and
  fails only for listed islands.
- **Real outputs:** each Java block with an `output` runs with
  `java --source 21`, classpath from its Maven `deps`, 30 s timeout. The
  comparison drops carriage returns and ignores trailing whitespace on each
  line and trailing newlines,
  and includes stderr only when the expected output shows an exception, as
  the Atlas `conferir-java.js` does.
- Alternatives: all checks in quiz CI (lost: public contributors would get no
  feedback); real outputs on every PR (lost: slow, and code PRs do not touch
  content).

## Consequences

- **Rule:** a new gap finding is fixed in the content, not added to the
  baseline; the baseline only shrinks.
- **Rule:** an island is added to `i18n.toml` in the same PR that completes
  its EN, and from then on its EN is mandatory.
- The checks live in `crates/content/src/check.rs`, `cross.rs`, `gaps.rs` and
  `run.rs`; the workflows are `.github/workflows/ci.yml`, `content.yml` and
  the quiz repository's `check.yml`.

## Links

- Spec, sections 7.1, 7.3 and 10.
- [C0 plan](../superpowers/plans/c0-atlas-conversion.md), Tasks 2, 3, 10 and
  11.
