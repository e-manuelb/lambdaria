# Architecture decision records

An architecture decision record (ADR) is a short file that explains one
decision: what problem it answers, what was chosen and what follows from it.
Decisions are not deleted; when one changes, a new ADR supersedes the old one.

## Format

- One file per decision, named `NNN-kebab-title.md`, numbered in order.
- Copy [`000-template.md`](000-template.md): Status, Date, Context, Decision,
  Consequences and Links. Keep it to one screen.
- Status is `Proposed`, `Accepted`, `Superseded by NNN` or `Deprecated`
  (the template itself is listed as `Template`).
- The pull request of the task that takes a decision adds only the ADR's own
  file. It does not edit the index below.
- One docs pull request at the end of each milestone brings the index up to
  date: a row for each new ADR, and the new status of any ADR that changed.

## Index

| Number | Title | Status | Date |
|---|---|---|---|
| 000 | [Template](000-template.md) | Template | — |
| 001 | [Cargo workspace with three crates](001-cargo-workspace-three-crates.md) | Accepted | 2026-12-03 |
| 002 | [JSON envelope protocol](002-json-envelope-protocol.md) | Accepted | 2026-12-03 |
| 003 | [Lessons in Git, imported into PostgreSQL](003-content-in-git-imported-to-postgres.md) | Accepted | 2026-12-03 |
| 004 | [Assessment in a private repository](004-assessment-in-private-repo.md) | Accepted | 2026-12-03 |
| 005 | [Server on an OCI ARM64 VM](005-oci-arm64-server.md) | Accepted | 2026-12-03 |
| 006 | [Ingress only through Cloudflare](006-cloudflare-only-ingress.md) | Accepted | 2026-12-03 |
| 007 | [Client on a static-assets Worker](007-static-assets-worker-client.md) | Accepted | 2026-12-03 |
| 008 | [Web-first Leptos client](008-web-first-leptos-client.md) | Accepted | 2026-12-03 |
| 009 | [Text map format](009-text-map-format.md) | Accepted, partly superseded by 019 | 2026-12-03 |
| 010 | [Rooms as Tokio tasks](010-rooms-as-tasks.md) | Accepted | 2026-12-03 |
| 011 | [Movement model](011-movement-model.md) | Accepted, partly superseded by 018 (character look) and 060 (who sets it) | 2026-12-03 |
| 012 | [Guest identity](012-guest-identity.md) | Accepted | 2026-12-03 |
| 013 | [Content crate: a library plus the `lambdaria-content` binary](013-content-crate.md) | Accepted | 2026-12-04 |
| 014 | [Lesson format: neutral `meta.toml` plus one Markdown file per language](014-lesson-format.md) | Accepted | 2026-12-04 |
| 015 | [Assessment format and the cross-repository check](015-assessment-format.md) | Accepted | 2026-12-04 |
| 016 | [One-shot Atlas import](016-atlas-import.md) | Accepted | 2026-12-04 |
| 017 | [Content checks in CI](017-content-checks.md) | Accepted | 2026-12-04 |
| 018 | [Isometric view with open maps and interiors](018-isometric-view.md) | Superseded by 024 | 2026-12-04 |
| 019 | [Map object layer: footprints, heights, doors and interior links](019-map-object-layer.md) | Accepted | 2026-12-04 |
| 020 | [Interiors as rooms and the door transfer](020-interiors-as-rooms.md) | Accepted | 2026-12-04 |
| 021 | [One plaza per language](021-plazas-per-language.md) | Accepted | 2026-12-04 |
| 022 | [PostgreSQL and migrations](022-postgresql-and-migrations.md) | Accepted | 2026-12-04 |
| 023 | [Accounts, sessions and the GitHub login](023-accounts-sessions-github-login.md) | Accepted | 2026-12-04 |
| 024 | [Top-down 2D view: the Atlas look, refined](024-top-down-view.md) | Accepted | 2026-12-04 |
| 025 | [Room chat: messages, limits, waiting period and retention](025-chat-messages-limits-retention.md) | Accepted | 2026-12-04 |
| 026 | [Provider-agnostic login identities](026-provider-agnostic-identities.md) | Accepted | 2026-12-04 |
| 027 | [Mute, block and report](027-mute-block-report.md) | Accepted, amended by 048 | 2026-12-04 |
| 028 | [Personal data: export and deletion](028-personal-data-export-deletion.md) | Accepted, amended by 048 | 2026-12-04 |
| 029 | [Content import and the runtime content store](029-content-import-and-store.md) | Accepted | 2026-12-06 |
| 030 | [The study protocol: server-judged lessons, what is sent when](030-study-protocol.md) | Accepted | 2026-12-07 |
| 031 | [Progress, unlocking, spaced review and guest receipts](031-progress-unlocking-review-receipts.md) | Accepted | 2026-12-07 |
| 032 | [Diagonal steps take √2 times as long](032-diagonal-step-timing.md) | Accepted | 2026-12-07 |
| 033 | [The solo boss battle: a shared machine, judged on the server](033-solo-boss-battle.md) | Accepted | 2026-12-07 |
| 034 | [Per-language example runners](034-per-language-example-runners.md) | Accepted | 2026-12-07 |
| 035 | [Track variants in the core](035-track-variants-in-the-core.md) | Accepted | 2026-12-07 |
| 036 | [A walk keeps its line and sidesteps at the obstacle](036-walk-stays-on-its-line.md) | Superseded by 038 | 2026-12-07 |
| 037 | [Client wasm size ceiling](037-client-wasm-size-ceiling.md) | Accepted | 2026-12-07 |
| 038 | [Click-to-walk takes a greedy step each tile](038-greedy-click-walk.md) | Accepted | 2026-12-07 |
| 039 | [One live connection per account; the newest wins](039-one-connection-per-account.md) | Accepted | 2026-12-07 |
| 040 | [Places, sailing and gated doors](040-places-sailing-gated-doors.md) | Accepted | 2026-12-09 |
| 041 | [Build mode never runs player code on Lambdaria machines](041-build-mode-never-runs-player-code.md) | Accepted | 2026-12-14 |
| 042 | [Track projects: template repositories, no write scope, CI read from public check runs](042-track-projects-template-repos-no-write-scope.md) | Accepted | 2026-12-14 |
| 043 | [Workshop runtimes are self-hosted and loaded on demand, outside the client wasm](043-workshop-runtimes-self-hosted-on-demand.md) | Accepted | 2026-12-14 |
| 044 | [Incidents as labeled issues turned on by the project's own workflow](044-incidents-as-labeled-issues.md) | Accepted | 2026-12-14 |
| 045 | [Build-mode results never count for anything competitive](045-build-results-never-competitive.md) | Accepted | 2026-12-14 |
| 046 | [Moderation roles](046-moderation-roles.md) | Accepted | 2026-12-22 |
| 047 | [Timed sanctions](047-timed-sanctions.md) | Accepted | 2026-12-22 |
| 048 | [Moderation evidence and retention](048-moderation-evidence-retention.md) | Accepted | 2026-12-22 |
| 049 | [Accepting new terms](049-accepting-new-terms.md) | Accepted | 2026-12-22 |
| 050 | [Question reports](050-question-reports.md) | Accepted | 2026-12-22 |
| 051 | [The interface's theme is one set of CSS properties, chosen by the sky](051-interface-theme-follows-the-sky.md) | Accepted | 2026-12-22 |
| 052 | [Fonts are subset, renamed when needed, and served from our origin](052-self-hosted-fonts.md) | Accepted | 2026-12-22 |
| 053 | [The battle's stage is one drawing module that knows no rule](053-battle-stage-one-drawing-module.md) | Accepted | 2026-12-22 |
| 054 | [A held report is sealed in a table of its own](054-held-reports-encrypted.md) | Accepted | 2026-12-23 |
| 055 | [Friendships: ask from the room, decline in silence, block ends all](055-friendships.md) | Accepted, amended by 065 | 2026-12-24 |
| 056 | [Duel rules and questions](056-duel-rules-and-questions.md) | Accepted | 2026-12-24 |
| 057 | [A duel is its own task, found by account](057-duel-task-found-by-account.md) | Accepted | 2026-12-24 |
| 058 | [Duel rating](058-duel-rating.md) | Accepted | 2026-12-24 |
| 060 | [A player may change their look](060-changing-the-look.md) | Accepted | 2026-12-25 |
| 061 | [Group battle rules](061-group-battle-rules.md) | Accepted | 2026-12-25 |
| 062 | [A group battle is its own task](062-group-battle-task.md) | Accepted | 2026-12-25 |
| 063 | [Two programs on one page: the moderation panel loads on demand](063-panel-on-demand.md) | Accepted | 2026-12-27 |
| 064 | [Lesson circles](064-lesson-circles.md) | Accepted | 2026-12-27 |
| 065 | [Who sees what you study](065-who-sees-what-you-study.md) | Accepted | 2026-12-27 |
