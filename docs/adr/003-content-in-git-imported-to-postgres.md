# 003. Lessons in Git, imported into PostgreSQL

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

The game teaches through lessons that many people should be able to read,
review and improve. The server also needs that content in a form it can query
quickly at runtime.

## Decision

- **Source of truth:** versioned files in Git, in the public `content/`
  folder, licensed under CC BY-SA 4.0 (`content/LICENSE`). There is one file
  per master and per language. Text is Markdown with front matter (the exact
  format is still a proposal in the spec).
- **Runtime:** on deploy, an import step reads, validates and writes the
  content into PostgreSQL with the imported version number. The server serves
  lessons from the database.
- Changing content goes pull request → checks → merge → deploy → import.

## Consequences

- The lesson files and the Atlas converter exist now (plan C0, done):
  `content/` holds the 128 masters of the core and Java tracks in PT and
  EN, and `crates/content` checks them (ADRs 013 to 017).
- The import step exists since M3 Task 6: `lambdaria-server import`
  checks both trees and writes a new active version in one transaction;
  the server loads it into memory at startup (see
  [ADR 029](029-content-import-and-store.md)).
- **Rule:** lessons are changed only through pull requests to `content/`,
  never by editing the database. Contributions there are CC BY-SA 4.0.
- **Rule:** no question, trap or answer goes into `content/`; see
  [ADR 004](004-assessment-in-private-repo.md).

## Links

- Spec, sections 7.3 and 12.6.
- [Roadmap](../superpowers/plans/2026-12-03-roadmap.md).
