# Lambdaria: build mode (real practice)

Date: 2026-12-13 · Status: **approved** (the idea by the owner on 2026-12-13, D1 and D2 by the owner on 2026-12-13; D3, D4 and the whole spec by the Tech Lead on 2026-12-14, under the owner's delegation of that night; all confirmed by the owner on 2026-12-14)

This spec lives here, in `docs/superpowers/specs/`; the main spec ([§3 goals and §13 deliveries](2026-12-03-lambdaria-design.md)) points to it. Plan: [`m4-5-build-mode.md`](../plans/m4-5-build-mode.md).

Tags: **[owner]** decided by the owner · **[proposal]** decided by the spec author, the owner may correct it · **[builder]** left to whoever implements it · **[decided]** settled, with who and when (see §12).

## 1. What it is and why

The lessons and quizzes teach the ideas; build mode makes the player use them on real code. Three pieces:

1. **Track project:** a small backend service in the player's own GitHub account, grown one stage per island won, tested by GitHub Actions in that repository.
2. **Workshop:** short exercises (one function plus tests) that run inside the browser, for the languages with an official WebAssembly runtime.
3. **On call:** incidents injected into the player's project as an issue plus a failing test; fixing it closes the incident in the game. The incident boss, in real code.

**Hard rule [owner]: Lambdaria never runs player code on its own machines.** The project runs on the player's GitHub Actions; the workshop runs in the player's browser. Build mode adds no hosting cost: the US$ 5–10/month budget does not move.

## 2. Goals and non-goals

**Goals**
- Real practice on the topics of the islands: HTTP, data, events, security, reliability.
- Something the player can show: a public repository with green CI.
- Zero cost to Lambdaria and to the player (public repositories get free Actions minutes).

**Non-goals**
- Build mode never decides anything competitive: duels, rankings and leaderboards keep using only what the server judges (main spec §9, "the server decides").
- No online code editor for the project: the player codes in their own editor.
- No private repositories in version 1.
- No code execution, storage or review on the Lambdaria server.

## 3. Piece 1: the track project

### 3.1 The project
- **One project domain for every track [decided, D3, Tech Lead 2026-12-14: a ticket service]:** a small help-desk API (tickets, comments, users, events). The same stages exist in every language, so the core islands map to the same stage everywhere and the track only changes the idioms.
- **One template repository per track** (`lambdaria-project-rust`, `-kotlin`, `-python`, …), each a GitHub template repository, public, licensed MIT OR Apache-2.0. Where they live: **[decided, D2, owner 2026-12-13: the free GitHub organization `lambdaria` (github.com/lambdaria), created by the owner, who is its admin]**. Only the template repositories go there; the game repositories (`lambdaria`, `lambdaria-quiz`) stay where they are (moving them is not decided and not planned).
- **Template contents:** a running skeleton (stage 0: health endpoint), a `docker-compose.yml` (Postgres, Toxiproxy), a `stages/` folder with one `README.md` and one test suite per stage, `lambdaria.toml` (track, template version), and one workflow `.github/workflows/lambdaria.yml`.
- **Stage tests are public** in the template; anyone can read them. Unlocking is about the game reward and the guide, not secrecy (§7).

### 3.2 Stages (one per island, per track) [proposal]

| Stage | Island it follows | What the player builds | Tests |
|---|---|---|---|
| 0 | first island of the track | the skeleton runs, `GET /health` | smoke |
| 1 | HTTP and APIs | CRUD for tickets, status codes, validation | contract tests (OpenAPI file in the template) |
| 2 | HTTP and APIs (advanced) | cursor pagination, idempotency keys | contract + repeat-request tests |
| 3 | Databases | Postgres, migrations, indexes, transactions | integration tests against Postgres in docker-compose |
| 4 | Security | auth (tokens), authorization per ticket, input limits | auth and abuse tests |
| 5 | Events and messaging | outbox table + relay, at-least-once consumer | integration tests with duplicate and out-of-order events |
| 6 | Reliability | timeouts, retries with backoff, circuit breaker | fault injection with Toxiproxy (latency, reset, timeout) |
| 7 | Observability | structured logs, metrics endpoint, trace ids | log/metrics assertions |
| 8 | Track closing | the whole thing passes; README with design notes | full suite |

The exact island-to-stage map is written per track in its content plan [builder: Conteúdo, with the track plan]. A stage never needs anything outside the repository and GitHub Actions.

### 3.3 Player flow (no write permission needed)
1. On the project screen the player picks "Create my project". The game opens GitHub's own page **"Use this template"** (`https://github.com/<org>/lambdaria-project-<track>/generate`). The player creates the repository in their account by their own click. **The game asks for no new OAuth scope.**
2. The player pastes the repository URL back (or the game finds it, see 3.4). The server links it.
3. Each island won shows the next stage's guide in the game and a link to `stages/<n>/README.md`.
4. The player pushes code; GitHub Actions runs `lambdaria.yml`, which reports one check run per stage: `lambdaria / stage-<n>`.
5. The player presses "Check my CI" (or opens the project screen); the server reads the check runs (§5) and grants the reward (§6).

### 3.4 Linking checks [proposal]
The server calls `GET /repos/{owner}/{repo}` and accepts the link only if:
- the repository is **public**;
- `owner.id` equals the GitHub user id of the player's account (already stored at login, ADR 023);
- `template_repository.full_name` is the template of that track (GitHub fills this in for repositories created from a template).

One linked project per account per track. Unlinking deletes the link and its results.

## 4. GitHub OAuth scopes

- **Today:** the login asks for **no scope** (ADR 023): read-only public profile.
- **Build mode keeps it that way [proposal].** Every write to GitHub (create the repository, open an incident issue, edit code) is a click by the player on a github.com page that the game prefills. The game never holds a token that can write.
- **Rejected:** the `public_repo` scope. It grants write access to *all* the player's public repositories, far more than needed, and makes Lambdaria a holder of powerful tokens.
- **Later, optional:** a GitHub App (free) that the player installs on *only* the project repository, with read-only `checks` and `metadata`, and optionally `issues: write` so the game can open incidents itself. It also sends webhooks (results arrive without polling). It is the scaling path of §5 and stays optional; the no-install flow always works.

## 5. How the game reads CI

- **Endpoint:** `GET /repos/{owner}/{repo}/commits/{default_branch}/check-runs` (public repositories can be read without a token).
- **Who calls:** the server, never the client, because the server grants the reward.
- **Rate limit:** without a token GitHub allows **60 requests per hour per IP**, and all calls come from the one server IP. Rules [proposal]:
  - on demand only (button or screen open), never a background poll;
  - per account, at most one check every 2 minutes;
  - conditional requests with `ETag` / `If-None-Match`; a `304 Not Modified` answer is reused from the cache [builder: confirm whether 304 counts against the unauthenticated limit];
  - a global guard keeps a reserve of 10 calls per hour; when the budget is spent the screen says "GitHub is busy, try again at HH:MM" from `X-RateLimit-Reset`;
  - the server stores the last result per stage, so the profile never needs GitHub to render.
- **When it is not enough:** **[decided, D1, owner 2026-12-13: start without a token, add the optional GitHub App when players hit the limit]**. The App's installation tokens (thousands of requests per hour per installation) and webhooks remove the problem, still at zero cost.
- **What counts as passing:** check run `lambdaria / stage-<n>` with `conclusion = success`, on the head of the default branch, produced by the workflow file at `.github/workflows/lambdaria.yml`.

## 6. Rewards [decided, D4, Tech Lead 2026-12-14]

- **Stage passed:** an insignia on the profile, and "project XP" shown on the profile, kept **separate from any ranking**.
- **Track project finished (stage 8):** a portfolio insignia and an optional link to the repository on the profile (off by default).
- **Never:** it does not open the main path. Bosses, islands and sailing stay gated by lessons and quizzes only, so guests and players without a project are never blocked. The project may open a **bonus** fight (an incident boss variant) that grants nothing competitive.

## 7. Cheating, accepted

The player owns the repository: they can edit the tests or the workflow and turn CI green without doing the work. **This is accepted: the project is study and portfolio.**
- Light checks only (cost nothing, stop accidents, not determined people): the link checks of 3.4; the workflow downloads the official stage tests from the template at the pinned tag in `lambdaria.toml` and runs those, not local copies; the reward needs the island won first.
- **Never counts for:** duels, duel ratings, rankings, leaderboards, group battles, the 24 h chat waiting rule, or any permission. Project XP is not added to the lesson XP that rankings use.

## 8. Piece 2: the workshop (in the browser)

- **What:** short exercises: a statement, a starting function, visible tests. The player edits in the existing in-game IDE and presses Run; tests run in the browser.
- **Languages with an official runtime [proposal]:** Python (Pyodide), Ruby (ruby.wasm), PHP (php-wasm), JavaScript (the browser itself), TypeScript (types stripped in the browser by a small transpiler [builder: pick the lightest, e.g. Sucrase or esbuild-wasm]).
- **Heavy languages stay with the project:** Rust, Java, Kotlin, C#, Go, C/C++ (Swift moved to after v1, 2026-12-14).
- **No competitive score.** "Exercise done" is reported by the client and saved only as personal progress, never trusted for anything else (§7 list).
- **Exercises live in public content** (`content/<track>/workshop/`, CC BY-SA 4.0): they are practice, not assessment, so tests and solutions may be public. They never reuse quiz questions from `lambdaria-quiz`.
- **Safety in the player's browser:** runs in a Web Worker, stopped after a time limit (5 s [proposal]), the worker's page has a strict Content Security Policy with no network access beyond our static assets.

### 8.1 Weight on the client
- **The runtimes are never linked into the client `.wasm`.** ADR 037's 1 MB ceiling is not touched; the client adds only a small loader.
- Each runtime is a separate static file, **downloaded on demand** the first time the player opens a workshop of that language, then kept by the browser cache. The screen shows the size before downloading ("Python: 8 MB, download once?") [builder: real sizes measured in the plan].
- **Self-hosted** on the existing Cloudflare static-assets Worker, not a third-party CDN: no new cost and no player IP sent to a third party [builder: confirm each file fits the Worker's per-file size limit; if not, use a smaller build of that runtime].
- Phones: the workshop warns about the download size on mobile data.

## 9. Piece 3: on call (incidents)

- **Incident catalog [proposal, first batch]:** slow database (Toxiproxy latency on Postgres), unbounded query (a seeded table with a million rows and a time budget), retry storm (a flaky dependency stub that counts calls), connection pool exhaustion, duplicate events. Each incident has an id, needs a stage already passed, and lives in the template as a dormant test suite under `incidents/<id>/`.
- **Flow (no write permission):**
  1. The game offers an incident (after a stage, or the player presses "Give me an incident"). It opens GitHub's new-issue page in the player's repository, prefilled with the title, the story, and the label `lambdaria-incident:<id>`. The text ends with the marker `<!-- lambdaria-incident:<id> -->`, which counts like the label when the repository's owner opened the issue (ADR 044, note of 2026-12-22).
  2. The player submits the issue (their click).
  3. `lambdaria.yml` lists open and closed issues with the `lambdaria-incident:*` labels or the owner's marker (closed ones too, so the push that closes an issue still runs its suite, and fixed incidents stay as regression tests; Tech Lead 2026-12-14) using the repository's own `GITHUB_TOKEN` with `issues: read`, and turns those incident suites on. CI goes red: check run `lambdaria / incident-<id>` fails.
  4. The player fixes the code and closes the issue (for example `Fixes #12` in the commit).
  5. On "Check my CI", the server sees the issue closed (public issues endpoint) and `lambdaria / incident-<id>` successful on a default-branch commit newer than the issue. The incident closes in the game with an insignia.
- **With the optional GitHub App (later),** the game can open the issue itself; the flow is otherwise the same.

## 10. Privacy and safety

- **The repository is the player's, public, in their GitHub account,** under GitHub's terms. Lambdaria stores no code.
- **Data stored (minimal):** repository id and full name, track, link date, per-stage and per-incident result (status, commit SHA, date). Added to the data export and deleted with the account (ADR 028) or on unlink.
- **Profile visibility:** the repository link shows on the profile only if the player turns it on (off by default); the reporting tools cover it.
- **16+:** build mode requires a logged-in account, which already declared 16+. Guests do not see it.
- **The privacy policy (PT and EN)** gains a paragraph: what is read from GitHub, why, how long it is kept, how to unlink.
- **No secrets in templates.** The templates use only the workflow's own `GITHUB_TOKEN` with the smallest permissions (`contents: read`, `issues: read`, `checks: write` for its own results).

## 11. Architecture and roadmap

- **Server:** a `build` module: link a project, read GitHub (with the rate guard of §5), store results; two tables (`build_projects`, `build_results`) with a migration; endpoints behind login. Protocol: new messages in `crates/shared` for the project screen.
- **Client:** project screen (Leptos), workshop runner (Web Worker plus loader), incident list.
- **Content:** template repositories and stage READMEs per track, and workshop exercises: **tasks for Conteúdo, inside each track's plan**, after the milestone code lands. Each template gets its own CI that checks its reference solution passes every stage.
- **Roadmap [proposal, follows the owner's suggestion]:** a new milestone **M4.5 · Build mode**, after M4 and before M5/M6, in three slices that each reach staging: (a) project linking and CI reading with one template (Rust); (b) workshop with Python first; (c) on call. Templates for the other tracks follow the tracks.
- **What the owner must provide:** the place for the template repositories (D2): done, the `lambdaria` organization exists (owner, 2026-12-13). Nothing else; no new paid service.

### New ADRs
| # | Title |
|---|---|
| 041 | Build mode never runs player code on Lambdaria machines |
| 042 | Track projects: template repositories, no write scope, CI read from public check runs |
| 043 | Workshop runtimes are self-hosted and loaded on demand, outside the client `.wasm` |
| 044 | Incidents as labeled issues turned on by the project's own workflow |
| 045 | Build-mode results never count for anything competitive |

(Numbers are the next free ones today; renumber if M4 takes some first.)

## 12. Decisions

| # | Decision | Recommendation |
|---|---|---|
| D1 | How the server reads CI at scale | **Approved by the owner (2026-12-13):** start without a token (60/h, on demand, cache); add the optional, read-only GitHub App when the limit bites |
| D2 | Where the 11 template repositories live | **Approved by the owner (2026-12-13):** the free GitHub organization `lambdaria` (github.com/lambdaria, created; owner is admin). Templates only; moving `lambdaria`/`lambdaria-quiz` is not decided |
| D3 | The project domain | **Decided by the Tech Lead (2026-12-14, owner's delegation):** one ticket service for every track, so the core islands map to the same stage in every language |
| D4 | Rewards | **Decided by the Tech Lead (2026-12-14, owner's delegation):** insignias and project XP on the profile only; never opens the main path; at most a bonus fight. Keeps the honest-player rule of §7 and blocks nobody |
