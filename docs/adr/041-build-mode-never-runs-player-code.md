# 041. Build mode never runs player code on Lambdaria machines

- **Status:** Accepted (approved provisionally by the Tech Lead 2026-12-14; the owner may change it)
- **Date:** 2026-12-14

## Context

Build mode (M4.5) makes the player use the lessons on real code: a track project, a browser workshop and incidents. Running strangers' code on our servers would add cost, an attack surface and moderation duties, and the budget is US$ 5-10 a month.

## Decision

Lambdaria never runs, stores, reviews or forwards player code on its own machines (owner rule, spec section 1). The project runs on the player's own GitHub Actions; the workshop runs in the player's browser. Build mode adds no hosting cost. Rejected: a server-side sandbox, because of the cost and the risk.

## Consequences

- No server path executes player code. A change that adds one needs a new ADR that supersedes this one.
- The server only reads public results from GitHub (ADR 042) and stores minimal results, never code.
- The workshop's result is reported by the client and is personal progress only (ADR 045).

## Links

- [build mode spec](../superpowers/specs/2026-12-13-build-mode-design.md), sections 1, 2 and 8.
- [M4.5 plan](../superpowers/plans/m4-5-build-mode.md).
- [ADR 042](042-track-projects-template-repos-no-write-scope.md), [ADR 043](043-workshop-runtimes-self-hosted-on-demand.md), [ADR 045](045-build-results-never-competitive.md).
