# 042. Track projects: template repositories, no write scope, CI read from public check runs

- **Status:** Accepted (approved by the Tech Lead 2026-12-14; confirmed by the owner on 2026-12-14)
- **Date:** 2026-12-14

## Context

Each track needs a real project the player can show. The login asks for no OAuth scope (ADR 023), and the `public_repo` scope would give write access to all of the player's public repositories.

## Decision

- One public template repository per track in the free GitHub organization `lambdaria` (decision D2, owner 2026-12-13).
- The player creates the repository with their own click on GitHub's "Use this template" page. The game asks for no new OAuth scope and never holds a token that can write.
- The server (never the client) reads the public check runs of the default branch without a token (decision D1, owner 2026-12-13), under the rate guard of spec section 5: on demand only, one check per account every 2 minutes, `ETag` caching, a reserve of 10 calls per hour, and a busy answer that names the reset time.
- A link is accepted only if the repository is public, owned by the player's GitHub user id, and made from that track's template (spec section 3.4). One project per account per track.
- Later and optional: a read-only GitHub App installed on the project repository, as the scaling path when the limit bites.

Rejected: the `public_repo` scope (too much power); a background poll (spends the shared limit).

## Consequences

- The link checks and the rate guard live on the server; the client only shows results.
- Without a token, all calls share GitHub's 60 requests per hour for the server IP, so the guard is a rule, not an optimization.
- Adding the GitHub App later changes how results arrive, not who may link a project.

## Note, 2026-12-20: the GitHub reader and the rate guard (M4.5 Task 6)

- **Built.** `crates/server/src/build/github.rs`: the `GitHubReader` trait
  (the real reader over HTTPS to `LAMBDARIA_GITHUB_API_URL`, default
  `https://api.github.com`; a fake in the tests), the typed calls (`repo`,
  `check_runs`, `workflow_runs`, `issues`) and the rate guard: a reserve
  of 10 calls per hour that is never spent (`GitHubBusy`, naming the
  reset time from `X-RateLimit-Reset`), a check holding its three calls
  up front so it never stops halfway, one check per account every
  2 minutes (`TooSoon`), and an in-memory ETag cache of at most 1,000
  URLs. Nothing calls GitHub on a timer. The outbound HTTPS client moved
  from `auth/github.rs` to `crates/server/src/http_client.rs`, shared by
  the login and the reader, with the same timeout, size limit and
  `User-Agent`.
- **Measured: a `304` counts against the unauthenticated limit.** Two
  consecutive conditional requests to `api.github.com` without a token,
  both answered `304 Not Modified`, each lowered `X-RateLimit-Remaining`
  by 1 (53, 52, 51). The ETag cache therefore saves bandwidth and parsing,
  not budget. The guard never assumes a call is free: it reads
  `X-RateLimit-Remaining` from every answer, `200` or `304`.

## Note, 2026-12-22: the Rust template (M4.5 Task 22)

- **Built.** The Rust template is published at `v1` as
  [`lambdaria/lambdaria-project-rust`](https://github.com/lambdaria/lambdaria-project-rust),
  which is now its source; `content/rust/project.toml` names it.

## Links

- [build mode spec](../superpowers/specs/2026-12-13-build-mode-design.md), sections 3, 4 and 5, decisions D1 and D2.
- [M4.5 plan](../superpowers/plans/m4-5-build-mode.md).
- [ADR 023](023-accounts-sessions-github-login.md), [ADR 041](041-build-mode-never-runs-player-code.md).
