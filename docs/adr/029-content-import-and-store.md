# 029. Content import and the runtime content store

- **Status:** Accepted
- **Date:** 2026-12-06

## Context

ADR 003 puts the lessons in Git and says an import step writes them into
PostgreSQL on deploy; ADR 004 keeps the assessment in the private
`lambdaria-quiz` repository and on the server only. M3 makes lessons
playable, so the server needs both halves at runtime, checked, versioned and
fast to read, without the public image or the public CI ever holding the
quiz.

## Decision

- **Where the trees come from.** `content/` is copied into the server image
  (it is public). The quiz never is: the image is public on GHCR. The VM
  keeps a read-only clone of `lambdaria-quiz` (M3 Task 8) and the deploy
  passes it to the import.
- **Import before restart.** `lambdaria-server import --content <dir>
  [--quiz <dir>]` is a one-shot subcommand. It connects with `DATABASE_URL`,
  runs the migrations, and builds the bundle with `lambdaria-content`
  (`bundle::build`), which runs the checks of `check` and, with the quiz,
  `check-quiz` with its baselines. A failing check exits non-zero, so the
  deploy stops before the server restarts and the running version stays.
- **One transaction.** The new version, its outlines, lessons and assessment
  rows are inserted, the version is marked active and the previous one
  unmarked, all in one transaction; any error rolls everything back.
  A partial unique index keeps at most one active version.
- **Idempotent by digest.** Each tree has a SHA-256 digest over its sorted
  relative paths and file bytes (hidden entries such as `.git` left out). If
  both digests equal the active version's, nothing is written and the
  command says it was a no-op.
- **The content digest covers the code that builds the views (2026-12-06).**
  The stored views depend on more than the content tree: on the view shape
  and the view builder (`lambdaria-content`), and on the atlas base URL
  (`LAMBDARIA_ATLAS_BASE_URL`, joined into every "Open in Atlas" link). A
  release that changed only one of those would have been a no-op and kept
  the JSONB built by the old code. So `content_digest` is the SHA-256 of
  the tree's digest, `BUNDLE_FORMAT_VERSION` (`crates/content/src/view.rs`)
  and the base URL (`bundle::content_digest`). The rule: **any change to the
  view shape or to the view builder bumps `BUNDLE_FORMAT_VERSION`.** Folding
  both into the existing column needs no migration, and the column keeps
  meaning "what the stored views were built from"; the first deploy with
  this rule imports once more, as every digest changes.
- **A quiz master or boss not yet in `content/` is skipped (2026-12-07,
  Tech Lead, board row 415).** A master pair merges its quiz pull request
  first and its public pull request second (C1 plan, "Choices" item 16). In
  between, a staging deploy of an older public commit fetched the quiz
  `main` with a master that `content/` did not have, and the import failed
  with "content/ has no master folder" (deploy-staging run 47846264621);
  this race comes back with every master pair. So the import builds the
  bundle with `QuizOnly::Skip` (`crates/content/src/cross.rs`): a quiz
  master whose folder `content/` lacks, with its baseline entries, and a
  boss that no `island.toml` lists yet (a quiz-only boss is left out whole,
  whatever it requires) are dropped before the checks, each with a warning
  in the import log that names its quiz path and key. They are not served,
  counted or written. Every other check error still fails the import.
  `check-quiz`, and so the quiz CI, is unchanged: there a quiz-only master
  or boss is still an error, since that CI checks against the public branch
  of the pair. The skipped item goes live with the deploy of its public
  pull request.
- **Two versions kept.** The new version and the one active before it stay,
  for a rollback; older versions are deleted, and their rows go with them
  (`ON DELETE CASCADE`).
- **Without the quiz** (no `--quiz`, or an empty folder) the version is
  lessons only (`has_quiz = false`), and `/health` says `"lessons-only"`.
- **JSONB documents.** A lesson view per master and language, an outline per
  language, and an assessment document per master and boss are stored
  whole. Their shape belongs to `lambdaria-shared` (views) and
  `lambdaria-content` (assessment); the database stores them and no query
  looks inside. Alternatives: one table per lesson part (chapters, files,
  panels) would copy the Rust types into SQL and need a migration for every
  format change; files read at runtime would put the quiz on the server's
  disk next to the binary and skip the version switch.
- **The in-memory catalog.** At startup the server loads the active version
  into a `Catalog` behind an `Arc`: the views as JSON bytes, ready for the
  HTTP routes (M3 Task 7) without a query per request, and the assessment
  parsed, to judge answers. It is never served. Without `DATABASE_URL`, or
  with nothing imported, the server starts as before with lessons off.
- **Logs carry ids, counts and digests only:** the version id, per language
  the masters, chapters, questions, traps, incidents and bosses, and the two
  digests. Errors name paths, lines and ids, never text (ADR 015); deploy
  logs are public.

## Consequences

- **Rule:** master, slot, question and boss ids are never renamed or
  reused. Progress, reviews and boss victories (M3 Tasks 9 to 14) point at
  them; a new version with a renamed id would orphan a player's progress.
  Retire an id and add a new one instead. CI runs
  `lambdaria-content check-ids` against the base, and retired ids are kept in
  the `retired-ids.txt` of each tree (`docs/content-format.md`).
- A new content version needs a deploy (or a manual import followed by a
  restart): the server reads the catalog once, at startup.
- A quiz-only change goes live with the next deploy (open question 4 of the
  M3 plan).
- A rollback by one deploy finds the previous version still in the
  database; two steps back needs a new import.
- Code: `crates/content/src/bundle.rs`, `crates/server/src/content/`
  (`import.rs`, `store.rs`, and `routes.rs` for the public routes of M3
  Task 7), migration `0010_content_store.sql`, tests in
  `crates/server/tests/logs/import.rs` and `tests/it/content.rs`.

## Links

- Spec, sections 7.3 and 12.4.
- [M3 plan](../superpowers/plans/m3-lessons.md), Task 6 (this importer) and
  Task 8 (the quiz on staging).
- ADRs [003](003-content-in-git-imported-to-postgres.md),
  [004](004-assessment-in-private-repo.md),
  [013](013-content-crate.md), [014](014-lesson-format.md),
  [015](015-assessment-format.md), [022](022-postgresql-and-migrations.md).
