# 001. Cargo workspace with three crates

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

The server and the browser client must agree on every message and game rule.
Lambdaria has a single maintainer, so versioning a shared library separately
would cost more than it gives.

## Decision

One repository with one Cargo workspace and three crates:

- `lambdaria-shared` (`crates/shared`): code used by both sides. Today it
  holds the protocol types; the game rules and path finding are planned;
- `lambdaria-server` (`crates/server`): the game server;
- `lambdaria-client` (`crates/client`): the browser client.

`shared` is pure: it must not depend on `tokio`, `sqlx`, `axum`, `web-sys`,
`js-sys` or `leptos`, so it compiles for both the server and
`wasm32-unknown-unknown`.

Two repositories were rejected: `shared` would need its own releases.

## Consequences

- A protocol change is one pull request, and the compiler checks that both
  sides still match.
- **Rule:** never add a runtime- or browser-specific dependency to `shared`.
  CI enforces it in the "Shared crate purity" step of
  `.github/workflows/ci.yml`, which fails if the crate's dependency tree
  lists any of the crates above. The exact command is
  `cargo tree -p lambdaria-shared -e normal`.
- Common dependency versions live in `[workspace.dependencies]` in the root
  `Cargo.toml`.

## Links

- Spec, sections 5 ("Repository") and 12.1.
- PR #1 (workspace skeleton) and PR #5 (CI, including the purity check).
