# 044. Incidents as labeled issues turned on by the project's own workflow

- **Status:** Accepted (approved by the Tech Lead 2026-12-14; confirmed by the owner on 2026-12-14)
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

## Note, 2026-12-21: the catalog and the on-call routes (M4.5 Task 18)

- **Catalog.** The titles and stories live in `content/project/incidents/<id>/`, one list for every track, and reach the server inside the stored outline of each language (`BUNDLE_FORMAT_VERSION` 6, no migration). The dormant suites stay in the templates. A story has at most 400 words, and the content check refuses an incident whose encoded link passes 8,000 bytes in either language, so the prefilled link stays short enough for GitHub.
- **Offer.** `POST /me/build/incident/offer` records `offered` with its time and answers the link; it makes no call to GitHub. The needed stage must show as passed, with its island won. Offering again an incident that is offered or open answers the same link and changes nothing; a fixed one is refused.
- **Close rule.** "Newer than the issue" is judged by time: the latest `lambdaria / incident-<id>` run from `lambdaria.yml` on the default branch's head must have started after the issue was created. The issue must carry the exact label and be created after the first offer. With several such issues, one closed issue that the run proves is enough. Until then the incident shows as open, even if its issue is already closed. A fixed incident stays fixed and is no longer read.
- **Issues call.** A check reads the issues only while an incident is offered or open. It then holds four calls instead of three up front, so with too little budget the whole check is refused rather than cut short. If GitHub does not give the issues, the stage results are saved and the incidents keep their state. One page of 100 is read, only what changed since the oldest offer, the latest changed first.

## Note, 2026-12-22: a marker in the issue's text

- **Why.** GitHub does not promise to create a label that the repository lacks when `?labels=` names it. In a player's new repository the issue could be born without its label, and the incident would never turn on or close.
- **What changed.** The link keeps the label, and the last paragraph of the issue's text is now the marker `<!-- lambdaria-incident:<id> -->`, which GitHub does not show. "Check my CI" and the project's `lambdaria.yml` accept an issue with the exact label **or** the exact marker. Every other part of the close rule stays the same. The 8,000-byte limit of the link counts the marker.
- **Owner rule.** The marker counts only when the issue's author is the repository's owner, compared by GitHub user id, because anyone can open an issue in a public repository. The label counts whoever the author is, as before: only people with access to the repository can set one. Nothing else in the text is trusted, kept or logged.
- **Organizations.** In a repository owned by an organization no author is the owner, so only the label counts there.
- **In the workflow.** The rule lives in the template's `scripts/active-incidents.sh`, which reads the issues' text with `jq`, as data, and never puts it in a command. CI tests that same script with a fake `gh`.

## Links

- [build mode spec](../superpowers/specs/2026-12-13-build-mode-design.md), section 9.
- [M4.5 plan](../superpowers/plans/m4-5-build-mode.md).
- [ADR 041](041-build-mode-never-runs-player-code.md), [ADR 042](042-track-projects-template-repos-no-write-scope.md).
