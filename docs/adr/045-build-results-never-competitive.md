# 045. Build-mode results never count for anything competitive

- **Status:** Accepted (approved provisionally by the Tech Lead 2026-12-14; the owner may change it)
- **Date:** 2026-12-14

## Context

The player owns the repository and can edit the tests or the workflow to turn CI green. We cannot stop that without running or controlling the code, which ADR 041 forbids.

## Decision

- Cheating is accepted: the project is study and portfolio.
- Build results never count for duels, duel ratings, rankings, leaderboards, group battles, the 24 h chat waiting rule, or any permission. Project XP is not added to the lesson XP that rankings use.
- Rewards (decision D4, Tech Lead 2026-12-14): insignias and project XP on the profile only, and a portfolio insignia with an optional repository link (off by default) at stage 8. A stage earns only after the island it follows is won. The project never opens the main path; at most it may open a bonus fight that grants nothing competitive.
- Light checks only: the link checks, a workflow that downloads the official stage tests at the pinned tag, and the island-won rule.

## Consequences

- Guests and players without a project are never blocked.
- The server keeps project XP and insignias apart from every ranking input.
- The workshop's "exercise done" is reported by the client and kept as personal progress only.

## Links

- [build mode spec](../superpowers/specs/2026-12-13-build-mode-design.md), sections 6 and 7, decision D4.
- [M4.5 plan](../superpowers/plans/m4-5-build-mode.md).
- [ADR 041](041-build-mode-never-runs-player-code.md).
