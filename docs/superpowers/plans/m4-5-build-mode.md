# M4.5 · Build Mode Implementation Plan

> **Status:** Approved by the Tech Lead on 2026-12-14 and confirmed by the owner on 2026-12-14; spec decisions D1–D4 in build-mode-design.md §12.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev, Designer and Conteúdo bots; the QA bot validates code, the QA Conteúdo bot validates content PRs, and the Designer bot reviews every PR that changes anything visible (spec section 15).

**Goal:** the player practises on real code without Lambdaria ever running it. A signed-in player opens the project screen, creates a repository from the track's template on GitHub with their own click (no new OAuth scope), pastes its URL back, and the server links it after checking it is public, theirs and made from the right template. Each island won shows the next stage's guide; the player pushes code, GitHub Actions in their repository runs the stage tests, and "Check my CI" makes the server read the public check runs, within a guard that respects GitHub's 60 unauthenticated requests per hour, and grant insignias and project XP on the profile. In the browser, the workshop runs short Python exercises in a Web Worker with Pyodide, self-hosted on the static-assets Worker, downloaded on demand, never linked into the client `.wasm`, stopped after 5 s. On call injects incidents as labeled issues the player opens with their own click; the project's own workflow turns the incident's dormant tests on, and fixing it closes the incident in the game. Nothing from build mode counts for anything competitive or opens the main path. Three slices reach staging in order: (a) project linking and CI reading with the Rust template, (b) the Python workshop, (c) on call. Everything M1–M4 delivered keeps working on staging.

**Architecture:**
- **`shared`** (stays pure):
  - `build.rs` (new): the JSON shapes of the build routes (`BuildScreen`, `ProjectView`, `StageView`, `IncidentView`, `BuildProfile`, `Insignia`, refusals), and pure rules the server judges with and the client draws with: `parse_repo_url`, `stage_check_name(n)` (`"lambdaria / stage-<n>"`), `incident_check_name(id)`, `passing_stages(&[CheckRun], suite_ok) -> BTreeSet<u8>`, `earned(project, progress, outline) -> Vec<Insignia>`, `project_xp(&[Insignia]) -> u32`, `new_issue_url(repo, incident, lang) -> String`;
  - `workshop.rs` (new): `ExerciseView` and `RunOutcome` (pass, fail with the failing test's name and message, error, timeout);
  - **protocol v2, additive only:** build mode talks over HTTP (`/me/build/...`); no WebSocket message is required. If a task finds it needs one, it is an addition an old client skips.
- **`server`:**
  - `build/` (new module): `mod.rs` (state and settings), `store.rs` (the two tables), `github.rs` (the `GitHubReader` trait, the real reader on the existing hyper/rustls client, and the rate guard), `routes.rs` (link, unlink, check, visibility, incident offer, public profile), `rules.rs` (the link checks of spec §3.4 and the incident close rule);
  - migration `0015_build.sql` (`build_projects`, `build_results`), both `ON DELETE CASCADE` from `accounts`, so ADR 028's deletion needs no code; the export gains two parts;
  - the outbound HTTPS client of `auth/github.rs` moves to a small shared `crates/server/src/http_client.rs` used by both (no new dependency).
- **`content`:** `content/<track>/project.toml` (template name and the stage-to-island map), `content/project/incidents/<id>/` (the incident catalog, track-neutral, since every track builds the same ticket service), `content/<track>/workshop/<nn-slug>/` (exercises); format, checks and import into the content store (ADR 029); `BUNDLE_FORMAT_VERSION` bumped once per format change.
- **`client`:** the project screen and the incident list (Leptos), insignias and project XP on the account menu's profile and on the player card, and the workshop: a small loader in Rust plus a hand-written `python-worker.js`, with Pyodide's files copied into `dist/runtimes/pyodide/<version>/` at build time, never into the `.wasm`.
- **Template:** `templates/project-rust/` in the main repository while the `lambdaria` organization is gated (see Global Constraints), excluded from the Cargo workspace; published as `github.com/lambdaria/lambdaria-project-rust` once the owner confirms. Its reference solution lives in the private `lambdaria-quiz` repository, whose CI runs the template's stage suites against it.

**Spec:** `docs/superpowers/specs/2026-12-13-build-mode-design.md` (committed by Task 1), every section; decisions D1–D4 in its §12. Main spec `docs/superpowers/specs/2026-12-03-lambdaria-design.md` sections 3 (goals, pointer added by Task 1), 9 (server decides, privacy), 12.4 (client weight) and 13 (deliveries, pointer added by Task 1). ADRs 022, 023, 026, 027, 028, 029, 031, 034 and 037.

**Visual references:**
- **Existing and approved:** `docs/superpowers/specs/assets/top-down-village.html`, the M2 references `m2-accounts-chat-ui` and `m2-accounts-extra` (account menu, player card), the M3 reference `m3-lessons-ide` (the in-game IDE the workshop reuses) and the M4 reference `m4-world-islands` (HUD and panels).
- **Drawn for M4.5 in Task 2:** `~/OpenBot/Shared/lambdaria-design/briefs/m4-5-build-mode/`: the project screen, the workshop panel, the incident list and the insignias. Once approved, it is committed to `docs/superpowers/specs/assets/m4-5-build-mode/` (HTML and JS) and `docs/images/m4-5/` (PNG) in the first code PR that uses it (Task 10), and every visual PR cites it.
- **No GitHub logos or Octocat, no official language logos or mascots;** GitHub is named in text only. Insignias are drawn by code in the game's pixel style.

## Global Constraints

- **Starts after M4** (its last task merged). The content workstreams C1–C5 and the core plans keep running in parallel; they touch `content/` only, except where a task below says so.
- **Carried over from M0–M4:**
  - the `shared` purity rule (no `tokio`, `sqlx`, `axum`, `web-sys`, `js-sys`, `leptos`; CI's purity check);
  - English in the repository; PT text only in content, in `pt` Fluent files and in `docs/legal/*.pt.md`;
  - teaching comments `// Book ch. N (topic): ...` on the Rust concepts each task introduces (the Rust Book chapters each task lists);
  - no hardcoded visible text: UI strings are Fluent keys in `crates/client/locales/{pt,en}/main.ftl`, as listed in the Task 2 reference's key table;
  - no secrets or personal data in code, logs, CI output, commits or PRs: logs of the build module carry counts and budget numbers, never an account id, a GitHub login or a repository name;
  - the commit trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and no AI attribution in titles, bodies or comments;
  - **protocol v2, additive only** (ADR 020's rule). If a task finds it needs an incompatible change, it stops and asks the Tech Lead.
- **Lambdaria never runs player code on its own machines** (spec §1, ADR 041). The server reads GitHub's public API; the workshop runs in the player's browser. No task adds an execution path on the server, and the server stores no code.
- **No new OAuth scope** (ADR 023 unchanged, ADR 042). Every write to GitHub is a click by the player on a github.com page the game prefills. The server never holds a token that can write; build mode uses no token at all (D1).
- **No real GitHub in CI or tests.** Every GitHub call goes through the `GitHubReader` trait; tests use `FakeGitHub` (scripted answers, headers and call counts). The real reader is exercised only against a mock HTTP server on `127.0.0.1`, as `auth/github.rs` already is.
- **Build mode never counts for anything competitive** (spec §6, §7, ADR 045): not duels, ratings, rankings, leaderboards, group battles, the 24 h chat waiting rule, permissions, or the lesson XP rankings use. Bosses, islands and sailing stay gated by lessons and quizzes only; `shared::world::may_enter` does not read build data. A test asserts it (Task 7).
- **Accounts only.** Guests never see build mode (spec §10: the account already declared 16+).
- **Budget: nothing adds cost.** No new service, account, paid plan or CDN. Pyodide is served by the existing static-assets Worker (`lambdaria-staging`). If a runtime file exceeds the Worker's per-file asset limit, the task uses a smaller build of that runtime, **never a paid CDN** and never a third-party CDN. GitHub's API is used unauthenticated (D1). The optional GitHub App is not built in M4.5.
- **No new crate expected.** The server reuses hyper, hyper-rustls and serde; the client reuses `web-sys` (adding only feature flags such as `Worker`, `MessageEvent`). A task that wants a crate asks the Tech Lead first.
- **Size ceiling (ADR 037):** the release `.wasm` stays at most **1,048,576 B gzip** (`gzip -9c dist/*.wasm | wc -c` after `trunk build --release`). Every client PR states the number and the change since `main`; a jump over 30 KB is explained. Pyodide is a separate static file and is never counted in or linked into the `.wasm`.
- **Migrations:** one, `0015_build.sql` (renumber to the next free number if M4 took 0015), expand-only, with `ON DELETE CASCADE` to `accounts` so account deletion (ADR 028) keeps working with no code change.
- **Gate: the `lambdaria` organization.** Creating or pushing to any repository under `github.com/lambdaria` waits for the owner (open question 1). Until then the template lives in `templates/project-rust/`, the server is tested against `FakeGitHub`, and build mode ships to staging **dormant**: the project screen offers a track's project only when that track's `content/<track>/project.toml` exists, and that file lands in the gated Task 22. All ungated work comes first in the order below.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (with `DATABASE_URL`, as in CI), `trunk build --release` and `ci`, including the content check;
  - **Visual tasks** (marked "Visual" below) also need **"Designer approved the PR head"**, on the same SHA as QA's approval. The PR carries screenshots (desktop 1000×800, phones 360×800 and 390×844, PT and EN, and night where the reference has it) next to the matching shots of the reference;
  - content tasks (owner Conteúdo) are validated by QA Conteúdo, never by QA Lambdaria;
  - lean review (owner, 2026-12-07) applies only to fixes that fit its rule; no task below fits it;
  - the Designer task is done when the reference is approved by the owner (or by the Tech Lead under a delegation in force).
- **ADRs in the same PR as the decision.** Task 1 adds ADRs 041–045 (renumbered if M4 took any of those numbers) with their decisions from the spec; the tasks that implement them add a dated note with what was measured or built (Task 6 to 042, Task 13 to 043, Task 18 to 044, Task 7 to 045).

## Review Focus

1. **Never runs player code.** No server path executes, stores or forwards code; the workshop runs only in a Web Worker in the browser, with the CSP of Task 13, and is terminated at 5 s.
2. **The link checks hold.** Each is refused with the right reason and stores nothing: a private repository, a repository owned by someone else, one not made from the track's template, a second project for the same track, a malformed URL, a guest.
3. **The rate guard holds.** A burst of checks from many accounts never spends GitHub's last 10 calls of the hour; one account cannot check twice within 2 minutes; `304` answers reuse the cache; the busy answer names the reset time; no background poll exists.
4. **Rewards stay off the competitive path.** Project XP never appears in lesson XP, rankings or any gate; a stage passed before its island is won shows as passed but earns nothing until the island is won.
5. **Privacy.** The export lists the build rows; deleting the account or unlinking removes them; the repository link shows on the profile only when turned on; logs hold no account, login or repository name.
6. **Weight.** The `.wasm` within the ceiling with only the loader added; Pyodide downloaded once, only after the player agrees to the shown size, from our own origin.
7. **Nothing that works breaks.** The M1, M1.6, M2, M3 and M4 checklists still pass; old tabs open during a deploy keep working.
8. **Visual fidelity (Designer).** Project screen, workshop panel, incident list and insignias match the Task 2 reference, desktop and phone, PT and EN.

---

## Slice 0: Docs and references

### Task 1: The spec, ADRs 041–045, the roadmap row and the spec pointers (docs)

**Not visual:** QA only. A docs-only PR; starts at once.

**Files:**
- Create `docs/superpowers/specs/2026-12-13-build-mode-design.md` (the approved build mode spec, now committed here, unchanged except the destination line); `docs/superpowers/plans/m4-5-build-mode.md` (this plan).
- Create `docs/adr/041-build-mode-never-runs-player-code.md`, `042-track-projects-template-repos-no-write-scope.md`, `043-workshop-runtimes-self-hosted-on-demand.md`, `044-incidents-as-labeled-issues.md`, `045-build-results-never-competitive.md`; add five rows to `docs/adr/README.md` (status "Accepted (approved by the Tech Lead 2026-12-14; confirmed by the owner on 2026-12-14)").
- Modify `docs/superpowers/plans/2026-12-03-roadmap.md`: a row after M4 (order 6):
  `| 7d/8a | M4.5 · Build mode: track projects, workshop, on call | [`m4-5-build-mode.md`](m4-5-build-mode.md) | M4 | approved (owner confirmed 2026-12-14) |`
- Modify `docs/superpowers/specs/2026-12-03-lambdaria-design.md`: one line in §3 goals ("**Build mode:** real practice on real code, never run on Lambdaria machines; see `2026-12-13-build-mode-design.md`") and one row in the §13 code table (`| M4.5 | Build mode | track project linked and read from public CI (Rust template); Python workshop in the browser; on call incidents; see 2026-12-13-build-mode-design.md |`).

**Behavior:**
- Each ADR is short (context, decision, consequences, links) and says only what the spec decided:
  - **041:** build mode never runs player code on Lambdaria machines; the project runs on the player's GitHub Actions, the workshop in the player's browser; no hosting cost.
  - **042:** one public template repository per track in the `lambdaria` organization (D2); the player creates the repository by their own click; no OAuth scope; the server reads public check runs without a token (D1), with the rate guard of spec §5; link checks of §3.4; the optional read-only GitHub App as the later scaling path.
  - **043:** runtimes self-hosted on the static-assets Worker, loaded on demand, outside the client `.wasm` (ADR 037 untouched), in a Web Worker with a 5 s limit and a strict CSP; a smaller build if a file exceeds the per-file limit, never a paid or third-party CDN.
  - **044:** incidents as issues the player opens with a prefilled page, labeled `lambdaria-incident:<id>`, turned on by the project's own workflow with `GITHUB_TOKEN` (`issues: read`); closed in the game when the issue is closed and the incident's check run passes on a newer default-branch commit.
  - **045:** build results never count for anything competitive (spec §7 list); insignias and project XP on the profile only (D4); cheating accepted because the project is study and portfolio.

- [ ] **Step 1: Write the files; check every relative link resolves.**
- [ ] **Step 2: Commit.** `docs: build mode spec, ADRs 041-045 and the M4.5 plan`

**Done when:** the PR is docs only, links resolve, the roadmap row and both spec pointers are in, and the ADR index lists 041–045.

**Rust Book:** none (docs).

### Task 2: Build mode reference (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m4-5-build-mode/`. Starts at once, in parallel with Task 1. No visual code task starts before it is approved.

**Behavior:**
- **Entry point:** where the project screen opens from (a HUD button or an account menu item; the Designer proposes one, consistent with `m4-world-islands`). Guests never see it.
- **Project screen**, per track: no project yet ("Create my project" opens GitHub's template page; a field to paste the URL; "Link"); linked (repository name, stages 0–8 with passed / failed / not checked / waiting for the island, the next stage's guide and its README link, "Check my CI", last check time, "Unlink", the profile visibility switch, off by default); every refusal of Task 7 as a readable line; the busy state ("GitHub is busy, try again at HH:MM") and the too-soon state (2 minutes).
- **Workshop panel** inside the M3 IDE (`m3-lessons-ide`): exercise list for the track, statement, starting code, Run, test results (pass, failing test with message, error, timeout at 5 s), the first-download prompt with the size ("Python: N MB, download once?"), the extra mobile-data line on phones, and a done mark.
- **Incident list:** offered incidents with their story, "Open the issue on GitHub", states (offered, open, closed), the stage each needs, and "Give me an incident".
- **Insignias:** stage insignias 0–8, the portfolio insignia (stage 8), the incident insignia; how they and project XP appear on the account menu's profile and on the player card, and the optional repository link.
- A key table (`keys.md`) with every new Fluent key, PT and EN; shots for every state at desktop 1000×800 and phones 360×800 and 390×844, PT and EN; the Designer's own list of defects.

- [ ] **Step 1: Draw the screens, shots and key table.**
- [ ] **Step 2: The Tech Lead takes it to the owner (or approves under a delegation in force), one decision at a time; revise until approved.**

**Done when:** the reference is approved, and its folder holds the HTML, the shots, the key table and the defect list.

**Rust Book:** none (design).

---

## Slice (a): Project linking and CI reading, with the Rust template

### Task 3: Build shapes and rules (shared)

**Not visual:** QA only. Starts after Task 1.

**Files:**
- Create `crates/shared/src/build.rs` and `crates/shared/src/build/tests.rs`; modify `crates/shared/src/lib.rs`.

**Interfaces:**
- `RepoRef { owner: String, name: String }`; `parse_repo_url(&str) -> Result<RepoRef, BadRepoUrl>` accepting `https://github.com/<owner>/<name>`, with an optional trailing `/` or `.git`, and `<owner>/<name>`; rejecting other hosts, paths and characters GitHub does not allow.
- `StageState { NotChecked, Passed { sha }, Failed { sha }, WaitingForIsland { sha } }`; `ProjectView { track, repo: RepoRef, default_branch, linked_at, show_on_profile, stages: Vec<StageView>, incidents: Vec<IncidentView>, last_check: Option<String> }`; `BuildScreen { projects, available_tracks, retry_at: Option<String> }`.
- `LinkRefused { BadUrl, NotFound, Private, NotYours, WrongTemplate { expected }, AlreadyLinked, NoProjectForTrack }`; `CheckRefused { TooSoon { retry_at }, GitHubBusy { retry_at }, Relink }`.
- `CheckRun { name, conclusion: Option<String>, head_sha, check_suite_id, started_at }` (only the fields the rules read); `stage_check_name(u8) -> String`; `passing_stages(runs, suite_ok: impl Fn(u64) -> bool) -> BTreeSet<u8>` (a stage passes when its check run concluded `success` and its suite belongs to `.github/workflows/lambdaria.yml`).
- `Insignia { Stage { track, n }, Portfolio { track }, Incident { track, id } }`; `earned(stages_passed, islands_won, stage_map) -> Vec<Insignia>` (a stage earns only when the island it follows is won; stage 8 also earns `Portfolio`); `project_xp(&[Insignia]) -> u32` (100 per stage, 50 per incident, 0 for the portfolio insignia).
- `BuildProfile { insignias, project_xp, repo: Option<RepoRef> }`.
- Every new field that may be absent is `#[serde(default)]` and skipped when empty.

- [ ] **Step 1: Failing tests.** `parses_https_and_short_forms`, `rejects_other_hosts_and_paths`, `stage_check_name_format`, `stage_passes_only_with_success_from_lambdaria_workflow`, `failed_and_missing_runs_do_not_pass`, `stage_waits_for_its_island`, `stage_8_earns_portfolio`, `project_xp_counts_stages_and_incidents`, `shapes_round_trip_json`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(shared): build mode shapes and rules`

**Done when:** the tests pass; `cargo tree -p lambdaria-shared` is unchanged.

**Rust Book:** ch. 5 (structs as wire shapes), ch. 6 (enums for states and refusals), ch. 8 (`BTreeSet`, string parsing), ch. 9 (`Result` with a typed error), ch. 13 (iterators and a closure parameter), ch. 11.

### Task 4: The track project file in content (content, server)

**Not visual:** QA only. Starts after Task 3.

**Files:**
- Modify `crates/content/src/lib.rs`, `check.rs`, `bundle.rs` (a `project` part per track; bump `BUNDLE_FORMAT_VERSION`); create `crates/content/src/project.rs`; fixtures under `crates/content/tests/fixtures/content/rust-project/`; modify `crates/server/src/content/store.rs` (read the project part); tests in `crates/content/tests/` and `crates/server/tests/logs/import.rs`.

**Interfaces:**
- `content/<track>/project.toml`:
  ```toml
  template = "lambdaria/lambdaria-project-rust"
  template_version = "v1"
  [[stage]]
  n = 0
  island = "rust/fundamentals"
  guide = "stages/0/README.md"
  ```
- `Store::project(track) -> Option<&TrackProject>`.

**Behavior:**
- Checks (typed errors): `template` is `lambdaria/lambdaria-project-<track-id>`; stages 0..=8 each exactly once; every `island` exists in the outline and belongs to that track or the core; `guide` is a relative path.
- The real `content/rust/project.toml` is **not** added here (it lands in gated Task 22); fixtures only.

- [ ] **Step 1: Failing tests.** `project_file_parses`, `missing_stage_is_an_error`, `unknown_island_is_an_error`, `template_must_match_track`, `bundle_carries_project`, `store_reads_project_after_import`, `track_without_project_has_none`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(content): track project file with the stage-to-island map`

**Done when:** the tests pass; `ci` content check passes on `main`'s content (no project files yet).

**Rust Book:** ch. 9 (load errors), ch. 8 (`HashMap` of stages), ch. 11.

### Task 5: Build tables, export and deletion (server)

**Not visual:** QA only. Starts after Task 3; can run in parallel with Task 4.

**Files:**
- Create `crates/server/migrations/0015_build.sql`, `crates/server/src/build/mod.rs`, `crates/server/src/build/store.rs`; modify `crates/server/src/lib.rs`, `crates/server/src/privacy.rs`; tests in `crates/server/tests/it/build_store.rs` and `crates/server/tests/it/privacy.rs`; dated note in `docs/adr/028-personal-data-export-deletion.md`.

**Interfaces:**
- `build_projects (id bigserial primary key, account_id bigint not null references accounts on delete cascade, track text not null, repo_id bigint not null, full_name text not null, default_branch text not null, show_on_profile boolean not null default false, linked_at timestamptz not null default now(), unique (account_id, track))`.
- `build_results (project_id bigint not null references build_projects on delete cascade, kind text not null check (kind in ('stage','incident')), item text not null, status text not null, commit_sha text, issue_number integer, offered_at timestamptz, checked_at timestamptz not null default now(), primary key (project_id, kind, item))`.
- `store::{link, unlink, project, projects_of, set_visibility, save_results, public_profile}` with runtime queries (ADR 022, no `query!` macros).

**Behavior:**
- Unlink deletes the project and, by cascade, its results.
- `GET /me/export` gains `build_projects` (track, repository id and full name, default branch, visibility, link date) and `build_results` (kind, item, status, commit SHA, issue number, dates), in the same read-only transaction; times in the ADR 028 format.
- `POST /me/delete` needs no code change; a test proves the cascade.

- [ ] **Step 1: Failing tests.** `link_and_read_back`, `one_project_per_track`, `unlink_removes_results`, `results_upsert_by_item`, `export_lists_build_rows`, `delete_account_removes_build_rows`, `migration_is_expand_only` (the existing future-migration test still passes).
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): build mode tables, export and deletion`

**Done when:** the tests pass with `DATABASE_URL`; the export of a test account with a project shows both parts.

**Rust Book:** ch. 7 (a new module and what it makes `pub`), ch. 5, ch. 9 (`?` through the store), ch. 17 (async database calls).

### Task 6: The GitHub reader and the rate guard (server)

**Not visual:** QA only. Starts after Task 3.

**Files:**
- Create `crates/server/src/http_client.rs` (the HTTPS client moved from `auth/github.rs`, unchanged behaviour: timeout, size limit, user agent), `crates/server/src/build/github.rs`; modify `crates/server/src/auth/github.rs`, `crates/server/src/config.rs` (`LAMBDARIA_GITHUB_API_URL`, default `https://api.github.com`, for the mock server in tests); create `crates/server/tests/support/github.rs` (`FakeGitHub`); tests in `crates/server/tests/it/build_github.rs`; dated note in ADR 042.

**Interfaces:**
- `trait GitHubReader { async fn get(&self, path: &str, etag: Option<&str>) -> Result<GitHubAnswer, GitHubError>; }` (native `async fn` in trait, as `IdentityProvider` does; no `async_trait` crate). `GitHubAnswer { status, etag, remaining, reset_at, body }`.
- Typed calls on top: `repo(owner, name)`, `check_runs(owner, name, branch)`, `workflow_runs(owner, name, head_sha)` (to match `check_suite_id` to the workflow `path`), and `issues(owner, name, label_prefix)` (used from Task 18).
- `RateGuard` (behind `Arc<Mutex<_>>`):
  - global budget from the last answer's `X-RateLimit-Remaining` and `X-RateLimit-Reset`, starting at 60 per hour; **a call is refused when `remaining <= 10`** before the reset (reserve of 10) with `GitHubBusy { retry_at }` from `X-RateLimit-Reset`;
  - a check needs up to three calls; it is refused up front unless the budget above the reserve covers them, so a check never stops halfway;
  - per account: at most one check every **2 minutes** (`TooSoon { retry_at }`), in memory (a restart forgets it; acceptable);
  - an ETag cache (in memory, at most 1,000 URLs, oldest dropped first): every request sends `If-None-Match` when known, and a `304` reuses the cached body. Whether a `304` counts against the unauthenticated limit is read from `X-RateLimit-Remaining` rather than assumed; the finding goes in the ADR 042 note.
- **On demand only:** no timer, task or poll calls GitHub.

- [ ] **Step 1: Failing tests (paused clock, `FakeGitHub`).** `reserve_of_ten_is_never_spent`, `busy_names_reset_time`, `check_refused_when_budget_cannot_cover_it`, `one_check_per_account_per_two_minutes`, `etag_sent_and_304_reuses_cache`, `cache_is_bounded`, `budget_resets_after_reset_time`, `real_reader_against_mock_server` (127.0.0.1; headers parsed), `login_still_works_after_client_move` (the existing auth tests pass unchanged).
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): GitHub reader with a rate guard and an ETag cache`

**Done when:** the tests pass; no test opens a connection outside `127.0.0.1`; the release binary has no new dependency (`cargo tree -p lambdaria-server` diff empty).

**Rust Book:** ch. 10 (a trait and a generic over it), ch. 17 (`async fn` in a trait), ch. 16 (`Arc<Mutex<_>>` shared state), ch. 8 (`HashMap` as a bounded cache), ch. 11 (fakes and a paused clock).

### Task 7: Build routes: link, check, unlink, visibility, profile (server)

**Not visual:** QA only. Starts after Tasks 4, 5 and 6.

**Files:**
- Create `crates/server/src/build/routes.rs`, `crates/server/src/build/rules.rs`; modify `crates/server/src/lib.rs` (router; the same Origin check and CORS as the `/me` routes, reusing `client_origin_of`); tests in `crates/server/tests/it/build.rs` and `crates/server/tests/logs/build_logs.rs`; dated note in ADR 045.

**Interfaces (all behind a session; guests get 401):**
- `GET /me/build` → `BuildScreen` (from the database only; never calls GitHub).
- `POST /me/build/link {track, url}` → `ProjectView` or `LinkRefused`.
- `POST /me/build/check {track}` → `ProjectView` or `CheckRefused`.
- `POST /me/build/unlink {track}` → 204.
- `POST /me/build/visibility {track, show}` → 204.
- `GET /build/profile/{handle}` → `BuildProfile` of an account, by the same opaque player handle the player card uses for mute and block (ADR 027); the repository only when `show_on_profile`. Public, read-only, from the database.

**Behavior:**
- **Link checks (spec §3.4),** with one `repo` call: public; `owner.id` equals the account's GitHub provider user id in `identities` (ADR 023, 026; dev-login fake users have negative ids and never match a real owner); `template_repository.full_name` equals the track's `project.toml` `template`; the track has a project file; one project per account per track. The default branch is stored at link time.
- **Check:** `check_runs` on the default branch's head, then `workflow_runs` for that SHA to confirm each stage's suite comes from `.github/workflows/lambdaria.yml`; `passing_stages`, then the stage map and the account's progress decide `Passed` or `WaitingForIsland`; results saved. A `404` or `422` on the branch answers `Relink`.
- **Never competitive:** nothing here writes progress, lesson XP, ratings or any gate; `may_enter` is unchanged.
- **Logs:** one line per check with outcome and budget left; no account id, login or repository name.

- [ ] **Step 1: Failing tests (`FakeGitHub`, dev-login accounts).** `guest_gets_401`, `link_accepts_public_own_template_repo`, `link_refuses_private`, `link_refuses_other_owner`, `link_refuses_wrong_template`, `link_refuses_second_project`, `link_refuses_track_without_project`, `check_marks_passed_stages`, `stage_from_other_workflow_does_not_count`, `stage_waits_until_island_won`, `check_too_soon`, `check_when_busy_names_reset`, `screen_never_calls_github`, `unlink_then_relink`, `profile_hides_repo_by_default`, `build_never_changes_progress_or_may_enter`, `foreign_origin_refused`, `logs_hold_no_names`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): link a track project and read its CI`

**Done when:** the tests pass; locally, with `FakeGitHub` wired through a test, a dev-login account links, checks and sees stage 0 passed once its island is won.

**Rust Book:** ch. 6 (`match` on refusals), ch. 9 (`?` and mapping errors to status codes), ch. 17 (async handlers), ch. 11.

### Task 8: Rust template skeleton and its CI job (template, CI)

**Not visual:** QA only. **Owner:** Dev. Starts after Task 1; independent of Tasks 3–7. Not gated: it lives in the main repository.

**Files:**
- Create `templates/project-rust/` with its own `[workspace]` in `Cargo.toml`: `src/main.rs` (Axum, `GET /health`), `docker-compose.yml` (Postgres, Toxiproxy), `lambdaria.toml` (`track = "rust"`, `template_version = "v1"`), `stages/0/` (`README.md`, `README.pt.md`, the smoke suite), `stage-tests/` (a crate that starts the service and calls it over HTTP), `.github/workflows/lambdaria.yml`, `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`; modify the root `Cargo.toml` (`exclude = ["templates"]`), `.github/workflows/ci.yml` (job `project-template-rust`).

**Behavior:**
- `lambdaria.yml`: one job per stage, each named exactly `lambdaria / stage-<n>`, so the check run's name is that string; permissions `contents: read`, `issues: read`, `checks: write`; it downloads the official stage suites from the template at the tag in `lambdaria.toml` (spec §7) and runs those, not local copies; a stage's job is skipped (not failed) when its suite is not yet in the pinned tag. No secrets other than the workflow's own `GITHUB_TOKEN`.
- Until the template is published (Task 22), the download step reads a path input so the main repository's CI job runs the suites from the folder.
- The `project-template-rust` job builds the template, runs stage 0 against the skeleton, and compiles every stage suite present.

- [ ] **Step 1: Write the skeleton, stage 0 and the workflow; run the job locally with `act` or by hand.**
- [ ] **Step 2: Commit.** `feat(templates): Rust project template skeleton and stage 0`

**Done when:** CI's `project-template-rust` job is green; `cargo test --workspace` at the root ignores the template.

**Rust Book:** ch. 14 (workspaces and `exclude`), ch. 12 (a small binary), ch. 11 (integration tests).

### Task 9: Rust stages 1–8 and the reference solution (content)

**Not visual.** **Owner:** Conteúdo; validated by QA Conteúdo. Starts after Task 8. Not gated. Can run in parallel with Tasks 10–12.

**Files:**
- In the main repository: `templates/project-rust/stages/<1..8>/` (`README.md`, `README.pt.md`, the suite), the OpenAPI file for stages 1–2.
- In `lambdaria-quiz` (private): `projects/rust/reference/` (a full solution) and a workflow that checks out the main repository's `templates/project-rust/` (later the published template at its tag) and runs every stage suite against the reference.

**Behavior:**
- Stages follow spec §3.2 exactly (ticket service: CRUD, pagination and idempotency, Postgres, auth, outbox, reliability with Toxiproxy, observability, closing). A stage needs nothing outside the repository and GitHub Actions.
- READMEs are original, PT and EN, short, and link the island they follow.
- The reference solution stays private so the public template holds no answer; cheating stays accepted (spec §7).

- [ ] **Step 1: One PR per two stages (main repository), each with the reference updated in `lambdaria-quiz` first.**
- [ ] **Step 2: Commits.** `feat(templates): Rust project stages <a>-<b>`

**Done when:** the reference passes all nine stages in the `lambdaria-quiz` workflow; the main repository's job compiles every suite; QA Conteúdo approved each PR.

**Rust Book:** for players reading the reference: ch. 9, 10, 16, 17; for the bots: none new.

### Task 10: The project screen (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 2. Starts after Tasks 2 and 7.

**Files:**
- Create `crates/client/src/ui/build.rs` (screen) and `crates/client/src/build.rs` (pure view model, host-tested); modify `crates/client/src/api.rs` (the five routes), `crates/client/src/ui/mod.rs`, the entry point chosen in Task 2 (`ui/account_menu.rs` or `hud.rs`), both `main.ftl`; commit the reference to `docs/superpowers/specs/assets/m4-5-build-mode/` and `docs/images/m4-5/`.

**Behavior:**
- Hidden for guests. The "Projeto" (Project) entry shows for a track or island when it has a project file (`available_tracks`) or workshop exercises (the Workshop tab, Task 17); with neither, the entry point is hidden (build mode is dormant on staging until Task 22). A workshop-only track shows the Workshop tab and no project stages.
- "Create my project" opens `https://github.com/<template>/generate` in a new tab; paste and Link; every `LinkRefused` and `CheckRefused` shown as in the reference, with `retry_at` in the player's local time.
- Stages with their state, the next stage's guide and README link, Check my CI, Unlink (with a confirmation), visibility switch.

- [ ] **Step 1: Failing tests (host).** `view_model_hides_for_guest`, `project_entry_shows_with_workshop_only`, `next_stage_is_first_not_passed`, `refusal_maps_to_key`, `retry_time_formats_local`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Every state of the reference, desktop and phones, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): the track project screen`

**Done when:** the tests pass; locally, with a dev-login account and the fixture project file, the screen walks through link refusals and a linked project; size in the PR.

**Rust Book:** ch. 6 (`match` from state to view), ch. 8, ch. 13 (closures in Leptos callbacks).

### Task 11: Insignias and project XP on the profile and the player card (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 2. Starts after Task 10.

**Files:**
- Create `crates/client/src/render/insignia.rs` (insignias drawn by code, cached); modify `crates/client/src/ui/account_menu.rs` (own profile), `ui/player_card.rs` (other accounts, via `GET /build/profile/{handle}`), both `main.ftl`.

**Behavior:**
- Insignias and project XP shown separately from lesson progress; the repository link only when the owner turned it on, and the card's report action covers it.
- Nothing is shown for guests or for accounts without insignias.

- [ ] **Step 1: Failing tests (host).** `insignia_order_stages_then_portfolio_then_incidents`, `xp_label_is_separate_from_lesson_xp`, `repo_link_only_when_shown`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Account menu and card, with 0, 1 and all insignias, desktop and phones, PT and EN, day and night.
- [ ] **Step 4: Commit.** `feat(client): build insignias and project XP on the profile`

**Done when:** the tests pass; size in the PR.

**Rust Book:** ch. 8 (`Vec` ordering), ch. 6.

### Task 12: Privacy policy paragraph and the slice (a) staging check (docs)

**Not visual:** QA only. Starts after Task 7. Must be on `main` before any real build data is stored (Task 22).

**Files:**
- Modify `docs/legal/privacy.en.md` and `docs/legal/privacy.pt.md` (a dated "updated" line and one paragraph, below); create `docs/manual-tests/m4-5-build-mode.md` (part A).

**Behavior:**
- The paragraph (spec §10), in both languages: what is read from GitHub (public repository metadata, check runs, workflow runs and issues of the linked repository only), why (to show the player's stage results and grant insignias), what is kept (repository id and name, track, link date, per-stage and per-incident status, commit SHA and dates), for how long (until unlink or account deletion), how to unlink, that no code is stored, and that the repository link is shown on the profile only when the player turns it on.
- Only the privacy policy changes; the terms do not, so no re-acceptance is asked.
- **Staging (dormant):** after the deploy, the build entry point is hidden (no project file yet); `GET /me/build` answers an empty screen for an account and 401 for a guest; the M1–M4 checklists still pass.

- [ ] **Step 1: Write the paragraph and part A of the checklist; run the dormant staging check.**
- [ ] **Step 2: Commit.** `docs: privacy policy for build mode and the M4.5 checklist part A`

**Done when:** both policy files carry the paragraph; the dormant staging check passes on the recorded SHA.

**Rust Book:** none.

---

## Slice (b): The workshop, Python first

### Task 13: Pyodide self-hosted on the static-assets Worker (client build, CI)

**Not visual:** QA only. Starts after Task 1; independent of slice (a).

**Files:**
- Create `tools/runtimes/fetch-pyodide.sh` (pinned version and SHA-256 of each file; downloads Pyodide's core release into `crates/client/runtimes/pyodide/<version>/`, git-ignored) and `tools/runtimes/check-sizes.sh`; modify `crates/client/index.html` (Trunk `copy-dir` of `runtimes/` into `dist/runtimes/`), `crates/client/_headers`, `.github/workflows/ci.yml` and `deploy-staging.yml` (run the fetch before `trunk build`), `.gitignore`; dated note in ADR 043 with the measured sizes.

**Behavior:**
- Only the core files (`pyodide.mjs`, `pyodide.asm.js`, `pyodide.asm.wasm`, `python_stdlib.zip`, `pyodide-lock.json`); no extra packages (exercises use the standard library only). The latest stable Pyodide at the time of the task, pinned; a checksum mismatch fails the build.
- `check-sizes.sh` fails CI if any file in `dist/` exceeds the static-assets Worker's per-file limit (25 MiB at the time of writing; the Dev confirms it in Cloudflare's docs and writes the number in the script). If a Pyodide file is over it, use a smaller Pyodide build; **never a paid or third-party CDN**.
- `_headers`: `/runtimes/*` with `Cache-Control: no-cache` (Task 17 changed it from `immutable`: the rule also reaches a 404, see ADR 043); the worker script (Task 14) and `/runtimes/*` with `Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'` (if Pyodide needs `'unsafe-eval'` inside the worker, it is added to the worker's policy only, and the ADR note says why).
- The client `.wasm` does not change; the PR states its size (same as `main`) and the total Pyodide download, compressed as the Worker serves it.

- [ ] **Step 1: Failing check.** `check-sizes.sh` against a dummy file over the limit fails; the checksum step fails on a changed file.
- [ ] **Step 2: Implement; measure each file (raw and as served).**
- [ ] **Step 3: Commit.** `build(client): self-host the Pyodide runtime for the workshop`

**Done when:** CI and a staging deploy serve `/runtimes/pyodide/<version>/*` from `staging.lambdaria.dev` with the headers above; the measured sizes are in the PR and the ADR 043 note.

**Rust Book:** none (build scripts).

### Task 14: The workshop runner: Web Worker, loader, 5 s limit (client)

**Not visual:** QA only (no screen yet). Starts after Task 13.

**Files:**
- Create `crates/client/workshop/python-worker.js` (hand-written, small: loads Pyodide from `/runtimes/pyodide/<version>/`, runs the player's code then the visible tests, posts a `RunOutcome` as JSON), `crates/client/src/workshop/mod.rs` (loader: create the worker, post the job, a 5 s timer that calls `terminate()` and answers `Timeout`, a fresh worker for the next run), `crates/client/src/workshop/outcome.rs` (pure parsing, host-tested); create `crates/shared/src/workshop.rs` (`RunOutcome`, `ExerciseView`); modify `crates/client/Cargo.toml` (`web-sys` features only), `crates/client/index.html` (copy the worker).

**Behavior:**
- The worker has no DOM and, by its CSP, no network beyond our origin. The page never `eval`s player code.
- A run that does not answer within **5 s** is terminated; the next run starts a new worker (Pyodide's files come from the browser cache). The 5 s start only after Pyodide has loaded, so a slow first download never counts against the player's code.
- Nothing about the run is sent to the server.

- [ ] **Step 1: Failing tests (host).** `outcome_pass_parses`, `outcome_failure_has_test_name_and_message`, `outcome_error_parses`, `garbage_message_is_error`, `timeout_constant_is_five_seconds`.
- [ ] **Step 2: Implement; check by hand in a browser: a passing run, a failing test, an exception, `while True: pass` stopped at 5 s.**
- [ ] **Step 3: Commit.** `feat(client): run Python exercises in a Web Worker with a time limit`

**Done when:** the tests pass; the manual run cases behave as stated; the `.wasm` grows only by the loader (size in the PR).

**Rust Book:** ch. 9 (parsing a message into a typed outcome), ch. 6, ch. 15 (`Rc` and closures kept alive for JS callbacks), ch. 17 (futures from JS promises).

### Task 15: Workshop exercises in content (content, server)

**Not visual:** QA only. **Owner:** Dev (format); the exercises themselves are Task 16. Starts after Task 4 (same bundle version bump rules).

**Files:**
- Create `crates/content/src/workshop.rs`; modify `crates/content/src/check.rs`, `bundle.rs` (bump `BUNDLE_FORMAT_VERSION`), `crates/content/src/run/python.rs` (reuse the Python runner to check each solution passes its tests in CI); modify `crates/server/src/content/store.rs`, `content/routes.rs` (`GET /content/workshop/{track}?lang=`); fixtures; tests in `crates/content/tests/` and `crates/server/tests/it/content.rs`.

**Interfaces:**
- `content/<track>/workshop/<nn-slug>/`: `meta.toml` (id, island it follows, runtime `python`), `en.md`, `pt.md`, `start.py`, `tests.py`, `solution.py` (public: workshop is practice, spec §8).
- `GET /content/workshop/{track}` → `Vec<ExerciseView>` (statement in the player's language, start code, tests; the solution is not sent, to keep the screen clean, though it is public in the repository).

**Behavior:**
- Checks: ids unique; `island` exists; `solution.py` passes `tests.py` and `start.py` fails them (run by the existing Python runner in the content job); no file reuses anything from `lambdaria-quiz` (the existing leak check covers the folder).

- [ ] **Step 1: Failing tests.** `exercise_parses`, `solution_must_pass`, `start_must_fail`, `route_serves_without_solution`, `track_without_workshop_is_empty`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(content): workshop exercises format and route`

**Done when:** the tests pass; the content job checks a fixture exercise with the Python runner.

**Rust Book:** ch. 9, ch. 7 (a new module in the content crate), ch. 11.

### Task 16: First Python workshop exercises (content)

**Not visual.** **Owner:** Conteúdo; validated by QA Conteúdo. Starts after Task 15. Can run in parallel with Task 17.

**Files:**
- Create `content/python/workshop/01-…` to `05-…` (five exercises, PT and EN), each following an island of the Python track (C3 plan).

**Behavior:** short, original, one function plus visible tests, standard library only; each says which island it follows.

- [ ] **Step 1: Write the five exercises; the content job passes.**
- [ ] **Step 2: Commit.** `content(python): first workshop exercises`

**Done when:** QA Conteúdo approved; CI's content job green.

**Rust Book:** none.

### Task 17: The workshop panel and the slice (b) staging check (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 2. Starts after Tasks 2, 14 and 15.

**Files:**
- Create `crates/client/src/ui/workshop.rs`; modify `crates/client/src/ui/ide/mod.rs` (a workshop mode reusing the editor, highlight and terminal panels), the project screen's entry (Task 10, a Workshop tab, shown even with no project file), `crates/client/src/storage.rs` (done marks in localStorage), both `main.ftl`; add part B to `docs/manual-tests/m4-5-build-mode.md`.

**Behavior:**
- Accounts only. The track's exercises from `/content/workshop/{track}`; Python exercises only in M4.5.
- Before the first download: the measured size from Task 13 ("Python: N MB, download once?"), plus the mobile-data line on the phone layout; nothing is fetched until the player agrees.
- Run shows pass, the failing test with its message, an error, or the 5 s timeout. "Done" is a mark in localStorage only: personal progress, never sent to the server or trusted for anything (spec §8).
- **Staging (slice b reaches staging here):** an account opens the workshop, accepts the download, passes an exercise, triggers the timeout; a guest sees nothing; the Worker serves the runtime from our origin (no third-party request in the network panel).

- [ ] **Step 1: Failing tests (host).** `download_prompt_until_accepted`, `done_mark_stored_locally`, `timeout_message_shown`, `hidden_for_guest`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Every workshop state, desktop and phones, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): the Python workshop panel`
- [ ] **Step 5: After the deploy, run part B on staging; record results in the PR or a follow-up docs commit.**

**Done when:** the tests pass; part B passes on staging on the recorded SHA; size in the PR.

**Rust Book:** ch. 6, ch. 13, ch. 8.

---

## Slice (c): On call

### Task 18: Incident catalog and the on-call routes (content, shared, server)

**Not visual:** QA only. Starts after Task 7.

**Files:**
- Create `crates/content/src/incident.rs`; modify `crates/content/src/check.rs`, `bundle.rs` (bump `BUNDLE_FORMAT_VERSION`); fixtures under `crates/content/tests/fixtures/content/project/incidents/`; modify `crates/shared/src/build.rs` (`IncidentView`, `IncidentState { Offered, Open { issue }, Closed }`, `incident_check_name(id)`, `new_issue_url`), `crates/server/src/build/routes.rs`, `rules.rs`, `github.rs` (the `issues` call); tests in `crates/server/tests/it/build_incidents.rs`; dated note in ADR 044.

**Interfaces:**
- `content/project/incidents/<id>/`: `meta.toml` (id, stage it needs), `en.md`, `pt.md` (title and story). First batch (spec §9): `slow-database`, `unbounded-query`, `retry-storm`, `pool-exhaustion`, `duplicate-events`. The real files are written by Conteúdo in Task 19; fixtures here.
- `POST /me/build/incident/offer {track, id}` → `{ url }`, the prefilled `https://github.com/<owner>/<repo>/issues/new?title=…&body=…&labels=lambdaria-incident:<id>` in the player's language; refused unless the needed stage is passed. Records `offered` with `offered_at`.
- `POST /me/build/check` also reads `issues` (one more call, counted by the rate guard, only when the project has an offered or open incident).

**Behavior:**
- **Close rule (spec §9):** the issue with the label `lambdaria-incident:<id>` created after `offered_at` is closed, and `lambdaria / incident-<id>` concluded `success` on the default branch's head from `lambdaria.yml`, with a check run that started after the issue was created. Then `Closed`, and the incident insignia is earned.
- Offering never writes to GitHub.

- [ ] **Step 1: Failing tests (`FakeGitHub`).** `incident_file_parses`, `incident_needs_stage`, `offer_builds_prefilled_url`, `offer_refused_before_stage`, `open_issue_marks_open`, `closed_issue_and_green_check_closes`, `closed_issue_with_red_check_stays_open`, `check_older_than_issue_does_not_count`, `issues_call_only_with_incident_offered`, `budget_covers_issues_call`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): on-call incidents as labeled issues`

**Done when:** the tests pass.

**Rust Book:** ch. 6, ch. 8 (URL query building with `String`), ch. 13, ch. 11.

### Task 19: Incidents in the Rust template and the catalog texts (content)

**Not visual.** **Owner:** Conteúdo; validated by QA Conteúdo. Starts after Tasks 9 and 18. Not gated.

**Files:**
- In the main repository: `templates/project-rust/incidents/<id>/` (dormant suites for the five incidents), `templates/project-rust/.github/workflows/lambdaria.yml` (an `incidents` step), `content/project/incidents/<id>/` (meta, PT and EN).
- In `lambdaria-quiz`: the reference solution survives every incident suite.

**Behavior:**
- The workflow lists issues with a `lambdaria-incident:*` label using `GITHUB_TOKEN` (`issues: read`) and turns on each matching suite as a job named `lambdaria / incident-<id>`. It lists issues **open or closed**, so the push that closes the issue (`Fixes #12`) still runs that incident's suite, and a fixed incident stays as a regression test.
- Each incident needs nothing beyond docker-compose (Toxiproxy latency, a seeded table of a million rows with a time budget, a flaky stub that counts calls, a small pool, duplicate events).

- [ ] **Step 1: One PR per incident or two; reference updated in `lambdaria-quiz` first.**
- [ ] **Step 2: Commits.** `feat(templates): Rust project incident <id>`

**Done when:** the reference passes every incident suite in the `lambdaria-quiz` workflow; the catalog files pass the content check; QA Conteúdo approved.

**Rust Book:** none new for the bots.

### Task 20: The incident list (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 2. Starts after Tasks 2, 10 and 18.

**Files:**
- Create `crates/client/src/ui/incidents.rs`; modify `crates/client/src/ui/build.rs`, `crates/client/src/api.rs`, both `main.ftl`.

**Behavior:**
- On the project screen: incidents available (stage passed), offered, open, closed; "Give me an incident" offers the first available one not yet offered; "Open the issue on GitHub" opens the prefilled URL in a new tab; closed incidents show their insignia.

- [ ] **Step 1: Failing tests (host).** `available_needs_stage`, `give_me_picks_first_unoffered`, `states_map_to_keys`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Every state, desktop and phones, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): on-call incident list`

**Done when:** the tests pass; size in the PR.

**Rust Book:** ch. 13 (iterator `find`), ch. 6.

### Task 21: Contributor docs (docs)

**Not visual:** QA only. Starts after Tasks 9, 15 and 19.

**Files:**
- Create `docs/build-mode.md` (how a track gets a template, `project.toml`, a stage, an incident and a workshop exercise; the checks; where the reference solution lives); update `CONTRIBUTING.md`, `README.md` ("planned features"), `AGENTS.md` (layout: `templates/`, `build/`), `CHANGELOG.md`.

- [ ] **Step 1: Write; QA adds a scratch workshop exercise following the steps.**
- [ ] **Step 2: Commit.** `docs: build mode for contributors`

**Done when:** QA's run of the steps works and the PR lists it.

**Rust Book:** none.

---

## Gated tasks (after the owner's confirmation)

### Task 22: Publish the Rust template and turn the Rust project on

**Gate: waits for the owner (permission to create repositories in the `lambdaria` org).** **Owner:** Dev (publication, project file) with Conteúdo (template tag). Not visual.

**Files:**
- Create `github.com/lambdaria/lambdaria-project-rust` (public, MIT OR Apache-2.0, "Template repository" on), pushed from `templates/project-rust/` with its history (`git subtree split`), tagged `v1`.
- In the main repository: create `content/rust/project.toml` (the stage map from the C1 plan, `template = "lambdaria/lambdaria-project-rust"`, `template_version = "v1"`); remove `templates/project-rust/` and the `project-template-rust` CI job (the published repository is the source from now on); point the `lambdaria-quiz` workflow at the published template's tag; update `docs/build-mode.md`.

**Behavior:**
- The template's own workflow downloads the stage suites from the published tag (spec §7). A repository made from it carries `template_repository.full_name = lambdaria/lambdaria-project-rust`.
- After the deploy, build mode is live for the Rust track on staging.

- [ ] **Step 1: Publish and tag; mark as template.**
- [ ] **Step 2: Add the project file and remove the folder.**
- [ ] **Step 3: Commit.** `feat(content): turn on the Rust track project`

**Done when:** a repository created from the template by a test account runs `lambdaria.yml` green on stage 0 (free Actions minutes on a public repository); the `lambdaria-quiz` reference workflow is green against tag `v1`.

**Rust Book:** none.

### Task 23: Slices (a) and (c) on staging, and the M4.5 checklist

**Gate: waits for the owner (permission to create repositories in the `lambdaria` org)**, through Task 22. **Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 2, on staging.

**Owner action (optional, 10 minutes):** on staging, create a project from the template in your GitHub account, link it, and press "Check my CI". QA covers the rest, so M4.5 can close without it.

**Files:**
- Complete `docs/manual-tests/m4-5-build-mode.md` (parts A and C) and link it from `m4-world-map-tracks.md`.

**Behavior:**
- **QA, on staging, with a real public test repository:** link refusals (private, someone else's, a plain repository not from the template); link; stage 0 green after the island is won and "waiting for the island" before; too-soon within 2 minutes; the guard's budget numbers read from the check log lines; incident offered → issue opened by the player's click → CI red → fixed and closed → incident closed with its insignia; unlink removes the rows; the export lists them before; profile visibility on and off; the player card from a second account.
- **Not on staging:** the busy state and the reserve are not forced there (spending the server's budget would block real players); Tasks 6 and 7 prove them.
- M1–M4 checklists still pass; the `.wasm` size (gzip -9) against the ceiling; the Pyodide download size as served.
- **Rollback rehearsal:** re-run the previous green deploy, check the plaza and a lesson, then re-run the latest.

- [ ] **Step 1: Run the staging parts; record results, numbers and screenshots.**
- [ ] **Step 2: Commit.** `docs: M4.5 manual checklist and staging results`

**Done when:** every item passes on the recorded SHA, the Designer approves the staging screenshots, and the `.wasm` is within the ceiling.

**Rust Book:** none new; the PR's study note recaps M4.5's chapters (a trait with a fake for tests, `async fn` in traits, shared state behind `Arc<Mutex<_>>`, typed refusals, iterators over check runs, `ON DELETE CASCADE` as the deletion path).

---

## Order and parallel work

- **Start at once, in parallel:** Task 1 (docs) and Task 2 (Designer).
- **Server line (slice a):** 3 → 4 and 5 (parallel) and 6 → 7.
- **Template line (slice a, ungated):** 8 → 9 (Conteúdo).
- **Client line:** 10 (after 2 and 7) → 11; 12 closes slice (a) dormant on staging.
- **Slice (b):** 13 → 14; 15 (after 4) → 16 (Conteúdo); 17 (after 2, 14, 15) reaches staging. Slice (b) needs nothing from the gate and can overlap slice (a).
- **Slice (c):** 18 (after 7) → 19 (Conteúdo, after 9) and 20 (after 10); then 21.
- **Gated, last:** 22 → 23, once the owner confirms open question 1. If the gate is still closed when Task 21 merges, Tasks 22–23 are set to `waiting` on the board with the reason, and the team moves to the next plan.

## Choices made where the spec is silent

Each is the simplest and easiest to undo; the owner may change any.

1. **Build routes are HTTP, not WebSocket.** The project screen is a request-and-answer screen; the protocol version and the WebSocket stay untouched.
2. **The stage-to-island map and the template name live in `content/<track>/project.toml`,** so the server knows which island a stage follows and which template a repository must come from. The Rust map is taken from the C1 plan in Task 22.
3. **The incident catalog is track-neutral** (`content/project/incidents/`), since every track builds the same ticket service (D3).
4. **The reference solution lives in the private `lambdaria-quiz`,** whose CI runs the public template's stage suites against it; the template keeps its own CI for the skeleton and the suites compiling. The public template holds no full solution.
5. **Before the gate, the template is developed in `templates/project-rust/`** of the main repository; at publication, the published repository becomes the source and the folder is removed.
6. **Build mode ships dormant** until a track's project file exists, so staging deploys need no feature flag.
7. **The workflow path is verified with one extra call** (workflow runs for the head SHA, matched by check suite id), because a check run does not name its workflow file.
8. **The project workflow turns on incident suites for labeled issues open or closed,** so the push that closes the issue still runs its suite and fixed incidents stay as regression tests (spec §9 says "open issues"; this extends it to avoid a race between the closing push and the workflow).
9. **Project XP:** 100 per stage passed (with its island won), 50 per incident closed; computed from the stored results, never stored as a total, never added to lesson XP.
10. **Workshop "done" marks stay in localStorage** (personal progress, spec §8), so no third table and nothing to export; the workshop is shown to accounts only.
11. **The per-account 2-minute limit and the ETag cache are in memory;** a server restart forgets them, which costs at most a few extra calls.
12. **The bonus fight of spec §6 ("may open") is not built in M4.5;** it can come with M8 or a later plan.
13. **Only the privacy policy changes;** the terms do not, so accounts are not asked to accept again.

## Open questions for the owner

1. **May the bots create repositories in the `lambdaria` organization (github.com/lambdaria) with the GitHub login they already use, starting with `lambdaria-project-rust`?** Only Tasks 22–23 wait for it; everything else runs without it. Recommendation: yes, limited to the template repositories (`lambdaria-project-<track>`), public, MIT OR Apache-2.0, and nothing else in the organization; if you prefer, create the empty `lambdaria-project-rust` yourself and give the bots write access to that one repository.
