# 045. Build-mode results never count for anything competitive

- **Status:** Accepted (approved by the Tech Lead 2026-12-14; confirmed by the owner on 2026-12-14)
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

## Note, 2026-12-20: the build routes (M4.5 Task 7)

- **Built.** `crates/server/src/build/routes.rs` and `rules.rs`:
  `GET /me/build` (the project screen, from the database only),
  `POST /me/build/link`, `/check`, `/unlink` and `/visibility`, all behind
  a session with the account routes' Origin check and CORS, and the public
  `GET /build/profile/{handle}`, where the handle is the player id the
  player card shows (ADR 027).
- **What they write.** Only `build_projects` and `build_results`. No route
  writes progress, lesson XP, boss victories, reviews, the account row or
  any gate; `may_enter` reads the same progress before and after
  (`build_never_changes_progress_or_may_enter`).
- **The island-won rule is applied when read, not when saved.** A check
  saves `passed`, `failed` or `not_run` per stage; the screen and the profile show a
  passed stage as `WaitingForIsland` until every boss of the island it
  follows is beaten, and only then count its insignia and XP. Winning the
  island later turns it `Passed` without another call to GitHub.
- **Only the template's workflow counts.** A stage check run counts only
  when its check suite comes from `.github/workflows/lambdaria.yml`.

## Links

- [build mode spec](../superpowers/specs/2026-12-13-build-mode-design.md), sections 6 and 7, decision D4.
- [M4.5 plan](../superpowers/plans/m4-5-build-mode.md).
- [ADR 041](041-build-mode-never-runs-player-code.md).
