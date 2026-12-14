# 044. Incidents as labeled issues turned on by the project's own workflow

- **Status:** Accepted (approved provisionally by the Tech Lead 2026-12-14; the owner may change it)
- **Date:** 2026-12-14

## Context

On call incidents inject a problem into the player's project. The game has no write access to the player's repository (ADR 042), so it cannot push a failing test or open an issue itself.

## Decision

- The game offers an incident and opens GitHub's new-issue page in the player's repository, prefilled with the title, the story and the label `lambdaria-incident:<id>`. The player submits it.
- The project's own `lambdaria.yml` lists open and closed issues with `lambdaria-incident:*` labels, using its own `GITHUB_TOKEN` with `issues: read`, and turns the matching dormant suites on. The check run `lambdaria / incident-<id>` fails until the code is fixed. Closed issues are listed too, so the push that closes one still runs its suite.
- The incident closes in the game when the issue is closed and `lambdaria / incident-<id>` passes on a default-branch commit newer than the issue.

Rejected: the game writing to the repository (needs a write scope, see ADR 042).

## Consequences

- The incident catalog lives in the templates under `incidents/<id>/` as dormant test suites.
- The workflow uses only the smallest permissions (`contents: read`, `issues: read`, `checks: write`).
- With the optional GitHub App, the game could open the issue itself; the flow stays the same.

## Links

- [build mode spec](../superpowers/specs/2026-12-13-build-mode-design.md), section 9.
- [M4.5 plan](../superpowers/plans/m4-5-build-mode.md).
- [ADR 041](041-build-mode-never-runs-player-code.md), [ADR 042](042-track-projects-template-repos-no-write-scope.md).
