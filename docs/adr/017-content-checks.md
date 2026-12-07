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
  `checks/gaps-baseline.toml` in `lambdaria-quiz`, keyed by master path,
  language, check (`lessons` or `questions`, one per Atlas script), question
  id (or trap or incident slot) and term. `check-quiz --write-baseline`
  writes it, sorted. Only a new finding fails; a stale baseline entry also
  fails. A chapter's `prerequisites` count as taught text, even from another
  track (spec 6.6).
- **Length baseline:** the same idea for the length limits. Some chapters
  are over the limit in the Atlas text itself (counted with their
  questions, as `check-quiz` does): 4 in the Porto pilot master and 17 in
  Career. The faithful conversion (ADR 016) does not shorten them, so they
  are recorded in `checks/length-baseline.toml` in `lambdaria-quiz`, keyed
  by master path, language and chapter, each with its word count and reason.
  `check-quiz` skips a recorded finding while the chapter does not grow past
  its recorded count; any other finding fails, and so does a stale entry.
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
  `java --source 21` on JDK 25 (the JDK the Atlas recorded the outputs on;
  JDK 21 differs for 9 examples), classpath from its Maven `deps`, 30 s
  timeout. The
  comparison drops carriage returns and ignores trailing whitespace on each
  line and trailing newlines,
  and includes stderr only when the expected output shows an exception, as
  the Atlas `conferir-java.js` does.
- **Varies list:** a few recorded outputs cannot be the same on every
  machine (a timing, an operating system message, a count that depends on
  identity hashing). They are listed in
  `crates/content/data/run-examples-varies.toml`, keyed by master path and
  example file name, each with its reason. A listed example still runs and
  must finish cleanly (exit code 0 and no exception, unless its recorded
  output ends with an uncaught exception, which the run must then end with
  too; no timeout), but its output is not compared: it is a
  warning. A stale entry (no such example) or an entry listed twice fails.
  It started with 4 PT examples that differ between macOS and the Linux CI
  runner.
- Alternatives: all checks in quiz CI (lost: public contributors would get no
  feedback); real outputs on every PR (lost: slow, and code PRs do not touch
  content).

## Consequences

- **Rule:** a new gap or length finding is fixed in the content, not added
  to a baseline; the baselines only shrink.
- **Rule:** only an output that cannot be the same on every machine goes
  into the varies list; any other mismatch is fixed in the content.
- **Rule:** an island is added to `i18n.toml` in the same PR that completes
  its EN, and from then on its EN is mandatory.
- The checks live in `crates/content/src/check.rs`, `cross.rs`,
  `baseline.rs`, `gaps.rs`, `run/` (one runner per language, ADR 034) and `varies.rs`; the workflows are `.github/workflows/ci.yml`, `content.yml` and
  the quiz repository's `check.yml`.

## Links

- Spec, sections 7.1, 7.3 and 10.
- [C0 plan](../superpowers/plans/c0-atlas-conversion.md), Tasks 2, 3, 7, 10
  and 11.
