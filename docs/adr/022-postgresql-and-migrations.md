# 022. PostgreSQL and migrations

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

M2 is the first delivery that stores data: accounts, sessions and, later,
chat messages, mutes, blocks and reports. Spec 12.3 names PostgreSQL. The
server is Rust on Tokio (ADR 010), so it needs an async driver, a
connection pool and a way to change the schema that survives a rollback:
the deploy may put an older server back on a database a newer one already
migrated (docs/deploy.md). Builds run in CI and in a Docker image without
a database.

## Decision

- **`sqlx` with runtime queries.** The server uses `sqlx` (features
  `postgres`, `runtime-tokio`, `migrate`, `macros`; default features off,
  so no MySQL, SQLite or TLS). Queries are strings run with
  `sqlx::query` / `query_as`, not the compile-time checked `query!` macros,
  so a build needs neither a database nor saved query data (`.sqlx/`). The
  tests check the queries instead.
- **Migrations embedded in the binary,** from `crates/server/migrations/`
  through `sqlx::migrate!`, and run at startup before the server listens.
  A failure stops the server with one log line that never contains the URL.
- **Expand-only migrations within M2,** and the migrator ignores migrations
  it does not know (`set_ignore_missing(true)`), so an older server starts
  on a newer schema and a rollback works.
- **The database is optional for now.** `DATABASE_URL` unset or empty runs
  the server as in M1.5, guests only, with one log line saying accounts are
  off. `/health` adds `"db": "ok" | "off" | "error"`; the deploy check still
  reads only `"protocol"`. `Config`'s `Debug` hides the URL.
- **Tests on a real PostgreSQL.** Database tests use `#[sqlx::test]`, a
  fresh database per test, on the server `DATABASE_URL` points to. CI runs
  a PostgreSQL service container; locally `deploy/dev/compose.yml` starts
  one bound to `127.0.0.1` with a published, local-only password. Both pin
  the image by the digest of the tag's multi-arch index.
- Rejected: `diesel` (a synchronous core and a DSL; more to learn than SQL
  itself); `tokio-postgres` alone (no pool or migrations, so more code of
  our own); compile-time `query!` (every build would need a database or
  `.sqlx/` data kept in step); SQLite for tests (a different SQL dialect
  from production).

## Consequences

- Without `DATABASE_URL`, `cargo test --workspace` fails on the database
  tests instead of skipping them, so a run that missed them never looks
  green. CONTRIBUTING.md shows how to start the local database.
- A typo in a query shows up when its test runs, not at compile time; every
  query needs a test that runs it.
- Rule: a migration file is never edited after merge (the server checks its
  checksum and would refuse to start), and within M2 a migration only adds
  tables, columns or indexes.
- Rule: nothing database-related reaches the client or `shared`; CI's
  purity check lists `sqlx`.
- Code: `crates/server/src/db.rs` (`connect`, `migrate`, `status`),
  `crates/server/migrations/`, `database_url` in
  `crates/server/src/config.rs`, `app_with` and `health` in
  `crates/server/src/lib.rs`, `crates/server/tests/it/db.rs`,
  `deploy/dev/compose.yml` and the `services` block of
  `.github/workflows/ci.yml`.

## Links

- Spec 9 and 12.3; M2 plan, Task 4 (`docs/superpowers/plans/m2-accounts-chat.md`).
- ADR 003 (content imported to PostgreSQL), ADR 010 (rooms as tasks).
