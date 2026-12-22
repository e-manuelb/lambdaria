# M2 · Accounts and Chat Implementation Plan

> **Status:** Draft, approved provisionally by the Tech Lead on 2026-12-04 (owner review pending).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev and Designer bots; the QA bot validates function, and the Designer bot reviews every PR that changes anything visible (spec section 15).

**Goal:** players sign in with GitHub, confirm they are 16 or older, accept the terms and privacy policy, and pick a name, a language and a track. Each plaza speaks one language. Signed-in players chat in their room with speech bubbles and a chat panel; guests read but cannot write. Messages have a rate limit, a word filter per language and a waiting period for new accounts. Players can mute, block and report. M2 is the first delivery that stores personal data, so it also brings the database, the 30-day message retention, data export and account deletion. Everything M1 and M1.5 delivered keeps working on staging.

**Architecture:**
- **`shared`:**
  - `Lang` (pt, en), `Track` (the ten tracks of spec 7.2), `DisplayName` and `ChatText` with their validation rules, so the client can check input early and the server checks it again;
  - protocol messages for chat (`Say`, `Said`), chat access, mute, block and report, and the plaza's language in `RoomName`.
  
  It stays pure.
- **`server`:**
  - PostgreSQL through `sqlx`, with migrations embedded in the binary and run at startup;
  - accounts and sessions: the GitHub OAuth flow behind an `IdentityProvider` trait (a fake provider in tests and in a `dev-login` build), a session cookie, a login allowlist;
  - plazas per language (the directory keyed by language and number, ADR 010 unchanged otherwise);
  - chat inside each room task, with the connection doing the database write before the room broadcasts, so a room never awaits (ADR 010);
  - limits, the word filter, mute and block applied on delivery, reports stored with context, a daily purge of old messages, export and deletion.
- **`client`:**
  - a small HTTP layer (`fetch` with credentials) for the account endpoints;
  - Leptos screens: entry, first login, chat panel, player card, message menu, report dialog, account menu, privacy and terms pages;
  - speech bubbles drawn on the canvas over the name pills, laid out by a pure, tested helper.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections 6.2 (one plaza per language), 8.1, 8.2, 9, 10, 12.2, 12.3 (session, rate limits, PostgreSQL), 12.5 (hosting, staging allowlist, backups, secrets) and 13 (M2 row). ADRs 002, 006, 010, 011, 012, 020, 021 (plazas per language), 022 (PostgreSQL and migrations), 023 (accounts, sessions, GitHub login), 024 (top-down view), 025 (chat), 026 (provider-agnostic identities) and 027 (mute, block and report).

**Visual references:**
- **Approved provisionally by the Tech Lead (owner review pending):** `~/OpenBot/Shared/lambdaria-design/briefs/m2-accounts-chat-ui/` — `chat-ui.html` (with `layout.js`), `LEIA.md` (the Fluent keys, in pt and en, and the Designer's listed choices) and `shots/` (30 screenshots). Its choices are taken as given: the 16+ box sits on the entry screen and covers both paths; guests read the chat but cannot write; the GitHub button uses a neutral sign-in icon, not GitHub's mark; names up to 16 characters; messages up to 200 characters; report details up to 300; "Also mute" checked by default.
- **Not drawn there**, so Task 1 draws them before any code uses them: the phone keyboard open over the chat field, the privacy and terms pages, the chat inside the study room, the account menu (sign out, export, delete), unblocking, the guest's player card, and the login error states.
- **Out of M2:** a typing indicator (not in the spec) and direct messages (they need friendship, M5).
- As in M1.5, once approved a reference is committed to `docs/superpowers/specs/assets/` (HTML) and `docs/images/m2/` (PNG) in the first code PR that uses it, and that PR cites it.

## Global Constraints

- **Starts after M1.5.** M2 builds on the isometric client and on ADR 020; its first code task starts once M1.5 Task 11 (staging check) is done.
- **Carried over from M0, M1 and M1.5:**
  - the `shared` purity rule (no `sqlx`, `tokio`, `reqwest`, `web-sys`);
  - English in the repository;
  - teaching comments `// Book ch. N (topic): ...`;
  - no hardcoded visible text, with Fluent keys in `pt` and `en` (the keys of `LEIA.md` are used as written);
  - the Co-Authored-By trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and no AI attribution in titles, bodies or comments;
  - the server is the judge: every rule below is checked on the server, whatever the client shows.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (with a PostgreSQL reachable through `DATABASE_URL`, as in CI from Task 4), `trunk build --release` and `ci`.
  - Tasks that change the deploy also need the staging deploy green.
  - **Visual tasks** (marked "Visual" below) also need **"Designer approved the PR head"**, on the same SHA as QA's approval. The PR carries screenshots (desktop 1000×800, phones 360×800 and 375×667) next to the matching shots of the reference.
  - Designer tasks are done when the reference is approved (by the owner, or provisionally by the Tech Lead while the owner's night mode lasts).
  - **Owner action** tasks are done when the owner confirms each step; the bots only ever see variable names, never values.
- **Secrets only in environment variables** (spec 9). OAuth credentials, database passwords and backup keys never appear in code, logs, CI output, commits or PRs. The bots write variable names; the owner sets values.
- **Personal data (GDPR and LGPD, spec 9):**
  - store only the GitHub numeric id and login, the display name, language, track, the 16+ confirmation and terms acceptance (with time and terms version), mutes, blocks, reports and chat messages;
  - the OAuth request asks for **no scopes** (public profile only: no e-mail);
  - logs carry counts only, as in ADR 010: never message text, names, logins, account ids, tokens or IP addresses;
  - chat messages are deleted after 30 days (spec 9 proposal).
- **Database migrations are expand-only within M2:** a migration only adds tables, columns or indexes, so the previous server image still runs against the new schema. The server's migrator ignores migrations it does not know (`set_ignore_missing(true)`), so a rollback works. A rollback still rolls back the client too (`docs/deploy.md`).
- **Budget:** nothing new costs money. PostgreSQL runs in the existing VM's Docker Compose; backups use Cloudflare R2's free tier; the GitHub OAuth app is free.
- **New dependencies** are justified in their PR (spec 16). Expected: `sqlx` (postgres, runtime-tokio, migrate; runtime queries with `query_as`, no compile-time `query!` macros, so builds need no database and no offline data), an HTTP client for the GitHub token exchange (`reqwest` with rustls, server only), a random source for tokens (`getrandom` or `rand`, server only; ADR 012's `RandomState` must not be used for secrets), `sha2` for hashing session tokens, and for the client `wasm-bindgen-futures` plus the `web-sys` fetch features.
- **ADRs in the same PR as the decision.** M2 adds:
  - 021, plazas per language;
  - 022, PostgreSQL and migrations;
  - 023, accounts, sessions and the GitHub login;
  - 024, chat: messages, limits, filter and retention;
  - 025, mute, block and report;
  - 026, personal data: export and deletion.
- **Protocol:** additions only, as in ADR 020, so the version stays 2 unless a task finds an incompatible change; the PR says which. The M0 reload notice goes away (ADR 011, Task 2).
- **Size budget:** the PR body states the release `.wasm` size (gzip). If it grows more than 30% over M1.5's final size (the size stated in the last M1.5 PR), the PR explains why.

## Review Focus

1. **Login security.**
   - The OAuth `state` is random, single-use and checked on the callback; a callback with a missing or wrong `state` is refused.
   - The session cookie is `HttpOnly; Secure; SameSite=Lax; Path=/`, host-only (`__Host-` prefix), and the database holds only a hash of its token.
   - A GitHub account not on the allowlist gets no account and no session.
   - State-changing endpoints and the WebSocket upgrade refuse a request whose `Origin` is not the client's origin.
   - The release image has no `dev-login` route.
2. **The server is the judge of chat.** A guest's `Say`, an account inside its waiting period, a message over 200 characters, an empty or control-character-only message and a flood over the limit are all refused with the right reason; the server never panics; nothing refused reaches anyone else.
3. **Rooms and languages.** A message reaches only the members of the sender's room (plaza instance or study room); a Portuguese plaza never hears an English one. Mutes and blocks follow the player through doors.
4. **Mute, block and report.**
   - A muted player's messages stop reaching the muter, on every device of that account, until unmuted.
   - A block hides messages both ways.
   - A report stores the message and the ones before it in that room (spec 9, "reports with context").
5. **Privacy.**
   - No message text, name, login or token in the logs (QA greps a local run's log after a chat session).
   - Export returns everything stored about the account.
   - Deletion removes it (QA checks the tables) and closes the account's open connections.
   - Messages older than 30 days are purged.
6. **Visual fidelity (Designer).** Screenshots of the entry screen, first login, chat panel (open, collapsed, each input state), bubbles, player card, message menu and report dialog match `chat-ui.html` and its `shots/`, desktop and phone, in PT and EN; the screens of Task 1 match their approved reference.
7. **M1 and M1.5 keep working.** The checklists `docs/manual-tests/m1-presence.md` (and the M1.5 one) still pass: movement, doors, seats, gestures, caps, reconnects.
8. **Deploy and rollback with a database.** The staging deploy brings PostgreSQL up with its data volume intact; re-running the previous deploy (server and client) works against the newer schema.

---

### Task 1: The M2 screens the reference does not draw yet (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m2-accounts-extra/` (an HTML prototype drawn by code, building on `m2-accounts-chat-ui/chat-ui.html` without changing what is approved there, plus PNGs and a table of new Fluent keys in pt and en).

**Behavior:**
- **Phone keyboard open:** the chat sheet with the on-screen keyboard up at 360×800 and 375×667; the field stays above the keyboard and the player stays visible.
- **Chat in the study room:** the same panel inside the interior, with its title (`chat-title` for the study room) and the "arrived" system line for the room.
- **Account menu:** reachable from the HUD; signed-in name, sign out, "Download my data", "Delete my account" with a confirmation step that says what is deleted and that it cannot be undone.
- **Blocking:** what a blocked player's card shows, and how to unblock (the card, plus a short list of blocked and muted players in the account menu).
- **Guest's player card:** guests can mute for this visit only; block and report need an account (show the sign-in path instead).
- **Login errors:** GitHub sign-in cancelled, account not on the staging allowlist, login unavailable (server not configured), generic failure; and the "you were signed out" notice after deletion or session expiry.
- **Privacy policy and terms pages:** a readable long-text page (desktop and phone), headings, a back link, last-updated date; the text itself is a placeholder (Task 17 writes it).
- **New-account wait without lessons:** M2 has no lessons yet (they come in M3), so the wait line in M2 says only the hours (a variant of `chat-new-account`); show both texts.
- Lambdaria's own look, consistent with spec 11 and the approved M1.5 HUD; authorship rule as in M1.5.
- The Designer's own list of defects, as in `LEIA.md`.

- [ ] **Step 1: Draw the screens, the shots and the key table.**
- [ ] **Step 2: The Tech Lead takes it to the owner (or approves provisionally in night mode); revise until approved.**

**Done when:** the reference is approved and its folder holds the HTML, the shots and the key table.

**Rust Book:** none (design).

### Task 2: Remove the M0 reload notice (server)

**Not visual** (server and its tests): QA only.

**Files:**
- Modify `crates/server/src/ws.rs`, `crates/server/tests/it/ws.rs`, `docs/adr/011-movement-model.md` (a dated note under Consequences: done in M2).

**Behavior:**
- First, `greeting()` in `crates/server/tests/it/ws.rs` gets one overall timeout (for example 5 s around the whole helper), so a server that stops sending a frame fails the test instead of hanging it.
- Then remove `M0_RELOAD_NOTICE` and the frame it sends after the Hello (ADR 011), and the test `m0_tab_is_told_to_reload`. `greeting()` now reads the Hello and the Welcome only.
- The hello check and close code `4001` for a mismatched client stay as they are.

- [ ] **Step 1: Failing test.** `greeting_times_out_without_welcome` (a test server that sends only the Hello makes `greeting()` fail within its timeout), then `no_v1_notice_after_hello` (the frame after the Hello is the Welcome).
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `refactor(server): drop the M0 reload notice`

**Done when:** both tests pass, `m0_tab_is_told_to_reload` is gone, every other `ws.rs` test passes, and the staging deploy is green (`/health` still reports protocol 2).

**Rust Book:** ch. 11 (tests), ch. 17 (async timeouts).

### Task 3: One plaza per language (shared, server)

**Not visual** (the client only adds a query parameter): QA only.

**Files:**
- Create `crates/shared/src/lang.rs` (`Lang`), re-exported from `lib.rs`; modify `crates/shared/src/protocol.rs` (`RoomName` gains `lang`), `crates/server/src/rooms.rs`, `crates/server/src/ws.rs`, `crates/client/src/net.rs`; tests in `crates/server/tests/it/plaza.rs` and `ws.rs`.
- Create `docs/adr/021-plazas-per-language.md`; update `docs/adr/README.md`.

**Interfaces:**
- `pub enum Lang { Pt, En }` with `fn tag(self) -> &'static str` and `fn from_tag(&str) -> Option<Lang>`; serialized as `"pt"` / `"en"`. The client's `i18n::Lang` becomes this type (or converts to it).
- `RoomName { key, n, lang }`; `lang` defaults to `Pt` when missing (`#[serde(default)]`), so an M1.5 client still decodes it.

**Behavior:**
- The plaza directory keys plazas by `(Lang, n)`: "Plaza 2" exists per language, each with the 50 cap (ADR 010) counting its interiors (ADR 020).
- A guest's language comes from the upgrade request, `/ws?lang=pt|en`; missing or unknown means `pt`. From Task 7 on, a signed-in player's language comes from the account.
- Visiting another language's plaza is not in M2 (no UI yet); the directory API takes the language as a parameter so it can come later.

- [ ] **Step 1: Failing tests.** `lang_round_trips`, `unknown_lang_tag_is_none`, `room_name_without_lang_decodes_as_pt`, `pt_and_en_guests_land_in_different_plazas`, `cap_counts_per_language`, `missing_lang_param_defaults_to_pt`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): one plaza per language`

**Done when:** the tests pass; two local browsers with `?lang=pt` and `?lang=en` (client built with the language) do not see each other, and two with the same language do.

**Rust Book:** ch. 6 (enums), ch. 8 (`HashMap` keyed by a tuple), ch. 10 (deriving `Hash` and `Eq`).

### Task 4: PostgreSQL, migrations and CI (server)

**Not visual:** QA only.

**Files:**
- Create `crates/server/src/db.rs`, `crates/server/migrations/0001_accounts.sql`; modify `crates/server/src/config.rs`, `lib.rs`, `main.rs`, `Cargo.toml`.
- Create `deploy/dev/compose.yml` (a local PostgreSQL for development, port bound to `127.0.0.1` only, a fixed throwaway password that is documented as local-only).
- Modify `.github/workflows/ci.yml` (a PostgreSQL service container, image pinned by digest, and `DATABASE_URL` for the test step), `CONTRIBUTING.md` and `README.md` (how to run the tests locally).
- Create `docs/adr/022-postgresql-and-migrations.md`; update `docs/adr/README.md`.

**Interfaces:**
- `Config` gains `database_url: Option<String>` from `DATABASE_URL` (never printed: its `Debug` hides the value).
- `db::connect(url) -> Result<PgPool, DbError>` and `db::migrate(&PgPool)`, using `sqlx::migrate!` embedded in the binary with `set_ignore_missing(true)`.
- `app_with(settings, pool: Option<PgPool>)`. Without a database the server still runs as in M1.5 (guests only) and logs one line saying accounts are off, so local runs and the current staging keep working until Task 5.
- `/health` adds `"db": "ok" | "off" | "error"`; the deploy check keeps checking only the protocol.
- Migration `0001`: `accounts` (id, `github_id` unique, `github_login`, display name, lang, track, look, `age_confirmed_at`, `terms_version`, `terms_accepted_at`, `profile_done_at`, `created_at`) and `sessions` (token hash, account id with `ON DELETE CASCADE`, `created_at`, `expires_at`).

**Behavior:**
- Migrations run at startup, before the server listens; a failure stops the server with a clear log line and no secret in it.
- Database tests use `#[sqlx::test]` (a fresh database per test), so they need `DATABASE_URL`; CI provides it, and `CONTRIBUTING.md` shows `docker compose -f deploy/dev/compose.yml up -d`.

- [ ] **Step 1: Failing tests.** `migrations_apply_on_empty_db`, `migrations_are_idempotent`, `old_binary_ignores_newer_migration` (a migrator built from the first N files accepts a database with N+1 applied), `health_reports_db_off_without_url`, `database_url_is_not_in_debug`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): PostgreSQL pool and embedded migrations`

**Done when:** CI runs the database tests against its PostgreSQL service and they pass; `cargo run -p lambdaria-server` without `DATABASE_URL` still serves guests; with the dev database it migrates and `/health` says `"db":"ok"`.

**Rust Book:** ch. 9 (errors from the pool and migrations), ch. 14 (dev-only setup, features), ch. 17 (async database calls).

### Task 5: PostgreSQL on staging (deploy)

**Not visual:** QA only. **No owner action:** the database password is generated on the VM and never leaves it.

**Files:**
- Modify `deploy/staging/compose.yml` (a `db` service: PostgreSQL pinned by digest, `linux/arm64`, a named volume, no published port, a healthcheck; the `server` service gets `env_file: db.env` and `depends_on` the healthy database), `deploy/staging/install.sh`, `docs/deploy.md`.

**Behavior:**
- `install.sh` creates `/opt/lambdaria/db.env` once, if it is missing, with `umask 077`: a random `POSTGRES_PASSWORD` (from `/dev/urandom`) and the matching `DATABASE_URL` for the server on the Compose network. It never prints it and never overwrites an existing file, so the data volume and the password stay in step across deploys.
- The database volume is never removed by a deploy, and `--remove-orphans` does not touch volumes.
- `docs/deploy.md`: the new files on the VM table, the database in the request diagram, the expand-only rule for migrations, and the rollback section updated (re-running an older deploy works because the older server ignores newer migrations; server rollback still needs the client rollback).

- [ ] **Step 1: Check locally.** `docker compose -f deploy/staging/compose.yml config` is valid; running `install.sh` twice in a scratch directory leaves `db.env` unchanged the second time (record the check in the PR).
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(deploy): PostgreSQL on staging`

**Done when:** the staging deploy is green, `https://api-staging.lambdaria.dev/health` reports `"db":"ok"`, a second deploy keeps the same data (QA checks that the `_sqlx_migrations` row count did not reset), and guests still play on staging.

**Rust Book:** none new (deploy).

### Task 6: Sessions, the identity provider trait and dev login (server)

**Not visual:** QA only.

**Files:**
- Create `crates/server/src/auth/mod.rs`, `auth/session.rs`, `auth/provider.rs`, `auth/routes.rs`; modify `lib.rs`, `config.rs`, `ws.rs`, `Cargo.toml` (feature `dev-login`, off by default); tests in `crates/server/tests/it/auth.rs`.
- Create `docs/adr/023-accounts-sessions-github-login.md`; update `docs/adr/README.md`.

**Interfaces:**
- `pub struct ProviderUser { pub id: i64, pub login: String }`.
- A trait with native async methods (no `async_trait` crate): `trait IdentityProvider { fn authorize_url(&self, state: &str) -> String; async fn exchange(&self, code: &str) -> Result<ProviderUser, AuthError>; }`. `FakeProvider` (tests and `dev-login`) maps a code to a fixed user.
- Routes: `GET /me` (200 with the account's public fields and `needs_profile`, or 401), `POST /auth/logout` (deletes the session, clears the cookie), and with the `dev-login` feature only, `GET /auth/dev?login=<name>` (signs in a fake user; used by QA locally to test two accounts without GitHub).
- Settings from the environment: `LAMBDARIA_CLIENT_ORIGIN` (for example `https://staging.lambdaria.dev`), `LAMBDARIA_LOGIN_ALLOWLIST` (comma-separated GitHub numeric ids, or `*` for everyone; **unset means nobody can sign in**).

**Behavior:**
- A session token is 32 random bytes from the OS, sent as the cookie `__Host-lambdaria_session` (`HttpOnly; Secure; SameSite=Lax; Path=/`, no `Domain`, `Max-Age` 30 days); the database stores only its SHA-256. Expired sessions are refused and removed.
- CORS on the account routes allows exactly `LAMBDARIA_CLIENT_ORIGIN` with credentials. `POST` routes and the WebSocket upgrade refuse a request whose `Origin` is not that origin (403).
- The WebSocket upgrade reads the session cookie: with a valid session and a finished profile the player joins as the account (name, look and language from the account); otherwise as a guest, as today.
- The release Docker image is built without `dev-login`; a CI step asserts the release binary has no `/auth/dev` route (for example a test compiled only without the feature that gets 404).

- [ ] **Step 1: Failing tests.** `session_token_is_stored_hashed`, `expired_session_is_refused`, `logout_deletes_session_and_clears_cookie`, `me_is_401_without_cookie`, `cookie_has_host_prefix_and_flags`, `post_from_other_origin_is_403`, `ws_upgrade_from_other_origin_is_403`, `ws_with_session_joins_as_account`, `ws_without_session_joins_as_guest`, `dev_route_absent_without_feature`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): sessions, identity provider trait and dev login`

**Done when:** the tests pass in CI; locally, a build with `--features dev-login` signs in at `/auth/dev?login=alice`, `/me` answers, logout works; the staging image has no dev route.

**Rust Book:** ch. 10 (traits, with a fake for tests), ch. 9 (auth errors), ch. 17 (async fn in traits).

### Task 7: The GitHub provider, the login flow and the allowlist (server)

**Not visual:** QA only. Testable without the owner's OAuth app: the GitHub HTTP calls go to a mock server in tests.

**Files:**
- Create `crates/server/src/auth/github.rs`; modify `auth/routes.rs`, `config.rs`; tests in `crates/server/tests/it/auth.rs`.

**Interfaces:**
- `GitHubProvider { client_id, client_secret, token_url, user_url }` (the URLs are settings, so tests point them at a local mock).
- Routes: `GET /auth/github/start?age=1&lang=pt|en` and `GET /auth/github/callback?code&state`.
- Settings: `LAMBDARIA_GITHUB_CLIENT_ID`, `LAMBDARIA_GITHUB_CLIENT_SECRET`. If either is missing, `/auth/github/start` answers 503 and `/me` reports `login_available: false`.

**Behavior:**
- `start` refuses without `age=1` (the 16+ box of the entry screen, carried through the login). It sets a short-lived `__Host-lambdaria_oauth` cookie (10 min) holding a random `state`, the age confirmation and the language, then redirects to GitHub with no scopes.
- `callback` checks `state` against the cookie (single use), exchanges the code, reads the user's numeric id and login, checks the allowlist, creates the account on first sight (recording `age_confirmed_at`), starts a session and redirects to the client origin. Every refusal redirects to the client with an error code the client can show (`login=cancelled|not_allowed|unavailable|failed`), never with details.
- `github_login` is refreshed on each login (logins can change; the id does not).

- [ ] **Step 1: Failing tests.** `start_without_age_is_refused`, `start_without_config_is_503`, `start_sets_state_cookie_and_redirects_without_scopes`, `callback_with_wrong_state_is_refused`, `callback_state_is_single_use`, `callback_creates_account_and_session`, `second_login_reuses_account_and_updates_login`, `not_on_allowlist_gets_no_account`, `unset_allowlist_refuses_everyone`, `github_error_redirects_with_failed`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): GitHub login with state check and allowlist`

**Done when:** the tests pass in CI against the mock; no secret value appears in any log line (QA runs the tests with `RUST_LOG=debug` and greps for the test secret).

**Rust Book:** ch. 9 (`?` through the flow), ch. 17 (async HTTP calls), ch. 8 (strings and parsing ids).

### Task 8: First-login profile (shared, server)

**Not visual:** QA only.

**Files:**
- Create `crates/shared/src/account.rs` (`DisplayName`, `Track`, `TERMS_VERSION`); modify `crates/server/src/auth/routes.rs`; migration `0002_profile_defaults.sql` if needed; tests.

**Interfaces:**
- `DisplayName::parse(&str) -> Result<DisplayName, NameError>`: trimmed, 2 to 16 characters, letters, digits, single spaces and `_ - .`; no control characters.
- `pub enum Track { Java, Kotlin, Python, JsTs, Go, Rust, CCpp, CSharp, Php, Swift }` (as built; Swift moved to after v1, 2026-12-14), serialized as stable ids (`java`, `kotlin`, `python`, `js-ts`, `go`, `rust`, `c-cpp`, `csharp`, `php`, `swift`), with a Fluent key per track.
- `POST /me/profile { name, lang, track, accept_terms: TERMS_VERSION }`.

**Behavior:**
- The profile is accepted only with the current `TERMS_VERSION`, a valid name that passes the word filter (Task 10; until then, the name rules only), a known language and track, and an account whose 16+ confirmation is recorded. The server stores `terms_accepted_at` and `profile_done_at`, and a random `Look` for the account (kept from then on).
- The name suggested by the client is the GitHub login cut to 16 characters; names are not unique (ids tell players apart, as for guests in ADR 012).
- Until the profile is done, the WebSocket joins the player as a guest.
- Changing name, language or track later is not in M2 (no screen); the track is stored for M3 and M4.

- [ ] **Step 1: Failing tests.** `name_rules` (table of valid and invalid names), `track_ids_round_trip`, `every_track_has_pt_and_en_key`, `profile_requires_current_terms_version`, `profile_requires_age_confirmation`, `profile_sets_look_once`, `ws_before_profile_joins_as_guest`, `ws_after_profile_joins_with_name_and_lang_plaza`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): first-login profile with name, language, track and terms`

**Done when:** the tests pass; locally, a dev-login user completes the profile with `curl` and joins the plaza of their language with their name.

**Rust Book:** ch. 5 (newtype structs), ch. 6 (`Track` enum), ch. 8 (strings and `chars()`), ch. 9 (validation errors as `Result`).

### Task 8b: Provider-agnostic login identities (server)

**Not visual:** QA only.

**Files:** migration `crates/server/migrations/0004_auth_identities.sql` (0003 is Task 9's); modify `crates/server/src/auth/mod.rs`, `auth/provider.rs`, `auth/github.rs`, `auth/routes.rs`; tests in `crates/server/tests/it/db.rs` and `tests/it/auth.rs`; `docs/adr/026-provider-agnostic-identities.md`.

**Behavior:** a new `auth_identities` table (provider, provider user id, login, account with `ON DELETE CASCADE`, unique per provider user), backfilled from `accounts`. The login looks up and writes identities in one transaction with the account; `/me` reads the login from the identity. `accounts.github_id` and `github_login` are deprecated but still written (expand-only); M3 drops them. GitHub stays the only provider.

- [ ] **Step 1: Failing tests.** `backfill_gives_each_old_account_one_github_identity`, `first_login_creates_account_and_github_identity`, `renamed_login_updates_identity_and_keeps_account`, `deleting_an_account_deletes_its_identities`, `identity_is_unique_per_provider_user`, `failed_identity_insert_leaves_no_account`; `old_binary_ignores_newer_migration` updated.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): provider-agnostic login identities`

**Rust Book:** ch. 6 (`Provider` enum and `match`), ch. 9 (`?` inside a transaction).

### Task 9: Chat in rooms: messages, limits, waiting period and retention (shared, server)

**Not visual:** QA only.

**Files:**
- Create `crates/shared/src/chat.rs` (`ChatText`, `MessageId`, `ChatAccess`, `ChatRefusal`); modify `protocol.rs`, `crates/server/src/room.rs`, `rooms.rs`, `ws.rs`, `limit.rs`, `lib.rs` (`Settings`); create `crates/server/src/chat.rs` (store and purge); migration `0003_messages.sql`; tests in `crates/server/tests/it/chat.rs`.
- Create `docs/adr/025-chat-messages-limits-retention.md`; update `docs/adr/README.md`.

**Interfaces:**
- `ChatText::parse(&str) -> Result<ChatText, ChatTextError>`: whitespace trimmed and runs collapsed, control characters removed, 1 to `MAX_CHAT_CHARS` (200) characters.
- `ClientMsg::Say { text }`.
- `ServerMsg::Said { id: PlayerId, msg: MessageId, text, at: u64 /* unix seconds */ }` to every member of the room (the sender included).
- `ServerMsg::ChatAccess { access }` after each `Welcome` and whenever it changes: `Open`, `Guest`, `NewAccount { opens_at }`.
- `ServerMsg::ChatRefused { reason }`, to the sender only: `Guest`, `NewAccount { opens_at }`, `SlowDown { retry_after_secs }`, `Invalid`.

**Behavior:**
- **Room chat:** a message goes to the members of the sender's room only (the plaza instance or the study room). There is no backlog: a player sees messages sent after they joined.
- **Order of work, so a room never awaits (ADR 010):** the connection checks access, the limit and the text, stores the message (getting its `MessageId`), then sends `Command::Say` to the room, which broadcasts `Said` with `try_send`.
- **Guests** get `ChatAccess::Guest` and every `Say` is refused.
- **New accounts** may write only `Settings::new_account_chat_wait` after `profile_done_at` (spec 9: 24 h; the "1 completed lesson" half comes with lessons in M3). Read from `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS`, default 86 400.
- **Limit:** a token bucket per account (shared by all of that account's connections), 5 messages per 10 s; over it, `SlowDown` with the seconds until the next token. A connection that keeps flooding for 5 s is closed with 1008, as for moves.
- **Retention:** `messages` (id, room key such as `plaza:pt:1`, account id with `ON DELETE CASCADE`, text, `created_at`). A task in the server deletes messages older than 30 days once an hour (`Settings::message_retention`).
- Logs: counts only (messages sent, refused by reason); never text.

- [ ] **Step 1: Failing tests.** `chat_text_rules` (trim, collapse, controls, 200 limit, empty), `guest_say_is_refused`, `new_account_say_is_refused_until_wait_ends` (paused clock), `said_reaches_only_same_room`, `said_does_not_cross_languages`, `said_reaches_interior_only_inside`, `slow_down_after_burst_with_retry_after`, `limit_is_per_account_across_connections`, `flood_closes_with_1008`, `message_is_stored_before_broadcast`, `purge_deletes_older_than_30_days`, `logs_never_contain_text` (captured tracing output).
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): room chat with limits, waiting period and 30-day retention`

**Done when:** the tests pass; locally, two dev-login accounts in the same plaza (wait set to 0) see each other's `Said` frames, a guest sees them and is refused when writing.

**Rust Book:** ch. 6 (refusal enums), ch. 8 (strings, Unicode `chars`), ch. 16 (shared state: the per-account buckets behind a `Mutex`), ch. 17 (the purge task with `tokio::time::interval`).

### Task 10: The word filter per language (server)

**Not visual:** QA only.

**Files:**
- Create `crates/server/src/filter.rs`, `crates/server/filters/pt.txt`, `crates/server/filters/en.txt` (embedded with `include_str!`); modify `ws.rs` (chat) and `auth/routes.rs` (display names); tests.

**Behavior:**
- Each list holds whole words, one per line, lowercase, with `#` comments. Matching normalizes the text first: lowercase, Portuguese accents folded (`á` → `a`, `ç` → `c`), common character swaps (`0→o`, `1→i`, `3→e`, `4→a`, `5→s`, `@→a`, `$→s`), and repeated letters collapsed; it matches whole words only, so "Scunthorpe"-style false positives inside longer words do not happen.
- **Chat:** a filtered word is masked with `•` of the same length before storing and broadcasting; the message still goes through. Both lists apply in every plaza (players mix languages).
- **Names:** a display name with a filtered word is refused (`NameError::Filtered`).
- The lists are short seeds written for this task (insults and slurs only, no ordinary words); growing them is a content change by PR.

- [ ] **Step 1: Failing tests.** `masks_listed_word`, `masks_accented_and_leet_variants`, `does_not_mask_inside_longer_word`, `mask_keeps_length`, `both_languages_apply`, `filtered_name_is_refused`, `lists_parse_and_have_no_duplicates`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): word filter per language for chat and names`

**Done when:** the tests pass; a filtered word sent in the local two-account check arrives masked to both.

**Rust Book:** ch. 8 (strings and `HashSet`), ch. 13 (iterators over words), ch. 16 (`OnceLock` for the parsed lists).

### Task 11: Mute and block (shared, server)

**Not visual:** QA only.

**Files:**
- Modify `protocol.rs`, `room.rs`, `rooms.rs` (mutes travel with the player through doors, like the outbox in ADR 020), `ws.rs`; create `crates/server/src/safety.rs`; migration `0005_mutes_blocks.sql`; tests in `crates/server/tests/it/safety.rs`.
- Create `docs/adr/027-mute-block-report.md` (Task 12 completes it); update `docs/adr/README.md`.

**Interfaces:**
- `ClientMsg::Mute { id: PlayerId }`, `Unmute { id }`, `Block { id }`, `Unblock { id }`. Clients name players by their `PlayerId` in the room; the server maps it to an account. Account ids never reach clients.
- `ServerMsg::Hidden { ids: Vec<PlayerId> }` after each `Welcome` and after a change: the room's players this connection does not hear, so the client dims their name pill (55%, per the reference) and hides their past lines.

**Behavior:**
- **Mute (account):** stored per account, for every device; the muter stops getting the muted player's `Said` and `Gesture`. Unmute reverses it.
- **Mute (guest muter):** kept only for this connection (no account to store it on); gone on reload.
- **Block:** account only, stored; hides chat and gestures both ways (each stops getting the other's). M5 and M6 will also use it to refuse friend requests and duel invites. Unblock reverses it.
- Filtering happens in the room when it delivers (each member carries the set of account ids it does not hear), never in the client, so a modified client still gets nothing from someone who blocked it.
- Mute or block of a guest player: mute works (connection-scoped); block is refused (guests cannot write).

- [ ] **Step 1: Failing tests.** `muted_player_said_not_delivered_to_muter`, `mute_persists_across_reconnect`, `unmute_restores_delivery`, `guest_mute_lasts_for_connection_only`, `block_hides_both_ways`, `block_of_guest_is_refused`, `mutes_follow_through_door`, `hidden_list_sent_after_welcome`, `unknown_player_id_is_ignored`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): mute and block applied on delivery`

**Done when:** the tests pass; locally, account A mutes B and stops getting B's frames, on a second tab of A too.

**Rust Book:** ch. 8 (`HashSet`), ch. 6, ch. 16 (passing the sets between room tasks).

### Task 12: Reports with context (shared, server)

**Not visual:** QA only.

**Files:**
- Modify `protocol.rs`, `ws.rs`, `safety.rs`; migration `0006_reports.sql`; tests; complete `docs/adr/027-mute-block-report.md`.

**Interfaces:**
- `ClientMsg::Report { id: PlayerId, msg: Option<MessageId>, details: Option<String>, also_mute: bool }`; `details` up to 300 characters, same text rules as chat.
- `ServerMsg::Reported` (for the "Report sent" toast) or `ChatRefused` with one of the chat's reasons (ADR 027): `ChatRefused { Guest }` from a guest, `ChatRefused { SlowDown { retry_after_secs } }` over the hourly limit, or `ChatRefused { Invalid }` for anything else.

**Behavior:**
- Accounts only (guests have no report button). The reported player must be an account in the reporter's room; a message id must belong to that player in that room.
- The report row stores reporter, reported account, the message, the details, and a **copy of the context**: the reported message and up to 20 messages before it in the same room within the previous 30 minutes. Status `open`; the moderation panel that reads it comes in M9.
- `also_mute` also mutes, as in Task 11.
- Limit: 10 reports per account per hour.
- Reports are deleted after 30 days, like messages, until M9 decides how long moderation keeps them.

- [ ] **Step 1: Failing tests.** `report_stores_context_copy`, `context_is_same_room_only`, `context_capped_at_20_and_30_minutes`, `report_with_foreign_message_is_refused`, `guest_report_is_refused`, `also_mute_mutes`, `report_limit_per_hour`, `reports_purged_after_30_days`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): reports with message context`

**Done when:** the tests pass; locally, a report shows up in the `reports` table with its context copy.

**Rust Book:** ch. 5, ch. 9, ch. 17 (async).

### Task 13: Data export and account deletion (server)

**Not visual:** QA only.

**Files:**
- Modify `auth/routes.rs`, `rooms.rs` (close an account's connections); create `crates/server/src/privacy.rs`; tests in `crates/server/tests/it/privacy.rs`.
- Create `docs/adr/028-personal-data-export-deletion.md`; update `docs/adr/README.md`.

**Interfaces:**
- `GET /me/export`: a JSON file (`Content-Disposition: attachment`) with everything stored about the account: the account row, session start and end times (not tokens), mutes, blocks, the account's messages still kept, and the reports it filed (with their details, without other people's messages).
- `POST /me/delete { "confirm": true }`.

**Behavior:**
- Deletion runs in one transaction: the account and, by cascade, its sessions, mutes and blocks (both directions), messages and the reports it filed. Reports **about** it keep their context copy with the account link set to null, until their own 30-day purge.
- The account's open WebSocket connections are closed, and the cookie is cleared. Signing in again later starts a new account, with the first-login flow.
- Both routes need a valid session and the client `Origin`.

- [ ] **Step 1: Failing tests.** `export_contains_every_table`, `export_has_no_token_or_other_players_text`, `delete_requires_confirm`, `delete_removes_rows_in_every_table`, `delete_keeps_reports_about_account_unlinked`, `delete_closes_open_connections`, `login_after_delete_starts_fresh`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): data export and account deletion`

**Done when:** the tests pass; locally, export downloads a file QA can read, and after deletion a query on every table finds nothing for that account.

**Rust Book:** ch. 8, ch. 9, ch. 17 (async).

### Task 14: Entry screen, first login and the HTTP layer (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `chat-ui.html` `?screen=entry` and `?screen=first` (shots `*-entry*`, `*-first-login*`), and the login error states of Task 1.

**Files:**
- Create `crates/client/src/api.rs` (pure request and response types plus a thin `fetch` wrapper with `credentials: include`), `crates/client/src/ui/entry.rs`, `ui/first_login.rs`; modify `app.rs`, `net.rs` (connect after the entry choice, with `?lang=`; reconnect after sign-in), `Cargo.toml` (fetch features), `locales/pt/main.ftl`, `locales/en/main.ftl`.

**Behavior:**
- On load the client asks `/me`. Signed in with a profile: straight into the plaza. Signed in without a profile: the first-login card. Otherwise: the entry screen over the darkened plaza, as drawn.
- The 16+ box enables both buttons. "Sign in with GitHub" goes to `/auth/github/start?age=1&lang=…`; "Play as guest" connects as a guest in the chosen language. The language choice switches the UI at once.
- First login: name (suggested from the GitHub login, live-checked with `DisplayName::parse`), language (suggested from the browser), the ten tracks, the terms box with links, "Start" disabled until accepted; the card scrolls on a short phone with "Start" pinned, as drawn.
- A `login=…` error code in the URL shows the matching error state of Task 1, then is removed from the address bar.
- The API base URL is derived from `LAMBDARIA_WS_URL` (`wss://host/ws` → `https://host`), so the deploy needs no new variable.

- [ ] **Step 1: Failing tests (pure parts).** `api_base_from_ws_url`, `me_response_routes_to_screen` (signed out → entry, no profile → first login, profile → plaza), `buttons_disabled_until_age_checked`, `start_disabled_until_terms_accepted`, `name_hint_shows_rule_errors`, `login_error_code_maps_to_key`, `every_new_key_in_pt_and_en`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Desktop and phone screenshots next to the reference shots, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): entry screen, first login and the account API`

**Done when:** QA, locally with a `dev-login` server, goes entry → dev sign-in → first login → plaza, and entry → guest → plaza; the Designer approves the head.

**Rust Book:** ch. 6 (screen state enum), ch. 9 (fetch errors), ch. 17 (async with `wasm-bindgen-futures`).

### Task 15: The chat panel (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `chat-ui.html` default, `?chat=open|closed`, `?chatState=guest|new|slow` (shots `*-plaza-chat-*`, `*-chat-guest`, `*-chat-new-account`, `*-chat-slow-down`, `*-chat-collapsed-*`), plus the phone keyboard and the study-room chat of Task 1.

**Files:**
- Create `crates/client/src/ui/chat.rs` and a pure `crates/client/src/chat_log.rs`; modify `app.rs`, `net.rs`, `input.rs` (Enter opens the field, Esc leaves, the 1/2 gesture keys do nothing while typing), the Fluent files.

**Behavior:**
- Desktop: the 340×300 panel at the bottom left; header with the room name, the plaza's language badge and the collapse button; collapsed, the "Chat" button with Enter as shortcut and an unread counter.
- Phone: starts collapsed (52×52 button with counter); open, a bottom sheet (44% of the height, 38% under 700 px), gestures move above it, the camera keeps the player in the visible part, the field at 16 px, and the field stays above the on-screen keyboard (Task 1).
- The list shows `Said` lines and system lines ("arrived") in grey italics; at most 100 lines kept.
- The field follows `ChatAccess` and `ChatRefused`: guest (read only, Sign in button), new account (hours left), slow down (seconds, Send disabled until then). Max 200 characters, checked with `ChatText::parse` before sending.
- In the study room the panel shows the room's title (Task 1).

- [ ] **Step 1: Failing tests (pure parts).** `log_keeps_last_100`, `unread_counts_only_while_collapsed`, `access_maps_to_field_state`, `slow_down_countdown_enables_send`, `gesture_keys_ignored_while_typing`, `text_over_200_not_sent`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Desktop, 360×800 and 375×667 screenshots of each state next to the reference shots, day and night, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): the chat panel`

**Done when:** QA, locally with two dev-login accounts and one guest, exchanges messages in the plaza and in the study room and sees each field state; the Designer approves the head.

**Rust Book:** ch. 8 (`VecDeque`), ch. 6, ch. 13 (closures for the Leptos handlers).

### Task 16: Speech bubbles (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: the bubble style is **E · Chat colorido** in `docs/superpowers/specs/assets/speech-bubbles.html` (owner, 2026-12-04; spec section 11), which replaces the cream bubble of `chat-ui.html`; the layout rules below still follow `chat-ui.html` default scene and `?sheet=m2` (`sheet-bubbles-and-keys.png`), `LEIA.md` item 4.

**Files:**
- Create `crates/client/src/render/bubbles.rs` (drawing) and a pure layout module `render/bubble_layout.rs`; modify `scene.rs`, `world.rs`.

**Behavior:**
- A bubble sits over the speaker's name pill with its tip pointing at it (and follows the pill when the pill was moved aside): style E (spec section 11): stepped rounded corners, 1 px dark outline, soft shadow, tail toward the speaker; fill pale yellow for your own, white for other players, warm cream with a gold outline for masters; at most 160 px wide (132 on a phone), at most 3 lines with "…". A new bubble pops in (one frame 1 px larger on each side).
- It lasts 6 s + 0.04 s per character, at most 10 s.
- Layout from front to back: the natural place, then sliding sideways, then up with a straight stem; never over another bubble, pill, head or HUD panel. With no clean place and the chat open, the bubble is skipped (the line is in the list).
- Muted and blocked players (`Hidden`) get no bubble.
- Bubbles are cached per message (text drawn once) and culled to the view, like the rest of the scene.

- [ ] **Step 1: Failing tests (pure parts).** `bubble_fill_by_speaker`, `bubble_lifetime_formula`, `wraps_to_three_lines_with_ellipsis`, `natural_place_when_free`, `slides_sideways_on_overlap`, `rises_with_stem_when_sides_blocked`, `never_overlaps_pill_head_or_hud`, `skipped_when_no_room_and_chat_open`, `hidden_player_has_no_bubble`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Plaza with 5+ bubbles at desktop and phone sizes, day and night, next to the reference; the console check of the reference (`overlaps=0 underHud=0 cut=0`) reproduced by a debug overlay or a test log.
- [ ] **Step 4: Commit.** `feat(client): speech bubbles over name pills`

**Done when:** QA sees bubbles for each message on two browsers, gone after their time, none overlapping; the Designer approves the head.

**Rust Book:** ch. 5, ch. 8, ch. 13 (iterators over placed rectangles).

### Task 16b: Typing indicator (shared protocol, server, client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: the three bouncing dots of style E in `docs/superpowers/specs/assets/speech-bubbles.html`.

**Files:**
- Modify `crates/shared/src/protocol.rs` (client `ChatTyping`, server `Typing { player }`), the server's chat handler (relay to the room), `crates/client/src/net.rs`, `render/bubbles.rs` and the chat input.

**Behavior:**
- While a signed-in player has text in the chat input, the client sends `ChatTyping` at most once every 3 s; sending the message or clearing the input stops it.
- The server relays `Typing` to the speaker's room only, ignores it from guests, counts it in the per-connection rate limit, and never stores it.
- The client shows the speaker's bubble with three dots bouncing in turn; it goes away after 5 s without a new `Typing`, or when the message arrives (then the text pops in).
- Muted and blocked players (`Hidden`) show no dots.

- [ ] **Step 1: Failing tests.** `typing_relayed_to_room_only`, `typing_from_guest_ignored`, `typing_counts_in_rate_limit`, `dots_expire_after_5s`, `message_replaces_dots`, `hidden_player_shows_no_dots`.
- [ ] **Step 2: Implement** (protocol change with both sides in the same PR).
- [ ] **Step 3: Visual check** with two browsers, desktop and phone.
- [ ] **Step 4: Commit.** `feat: typing indicator in speech bubbles`

**Done when:** QA sees the dots on the other browser while typing, gone on send or after 5 s, never for guests or hidden players; the Designer approves the head.

**Rust Book:** ch. 6 (enums for the new messages), ch. 8.

### Task 17: Player card, message menu, report dialog and toasts (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: `chat-ui.html` `?card=`, `?menu=`, `?report=message|player`, `?muted=` (shots `*-player-card`, `*-message-menu`, `*-report-*`, `*-chat-collapsed-muted`), plus the guest's card and unblocking of Task 1.

**Files:**
- Create `crates/client/src/ui/player_card.rs`, `ui/message_menu.rs`, `ui/report.rs`, `ui/toast.rs`; modify `input.rs` (a tap on a player opens the card instead of walking), `world.rs` (dimmed pills from `Hidden`), `net.rs`, the Fluent files.

**Behavior:**
- Tapping a player opens their card (1:1 portrait, where they are, Mute, Block, Report); each chat line has a "⋯" menu with Mute, Block and Report message.
- The report dialog (a bottom sheet on a phone) quotes the message, has the optional details field (300), "Also mute" checked by default, and the note that moderators see the message and the ones before it.
- Toasts for mute, unmute, block and report sent, with the gender-neutral texts of the reference.
- A guest's card offers mute only, plus the sign-in path (Task 1).
- The client shows a player as muted or blocked only after the server's `Hidden`.

- [ ] **Step 1: Failing tests (pure parts).** `tap_on_player_opens_card_not_walk`, `report_details_capped_at_300`, `also_mute_default_on`, `guest_card_has_mute_only`, `hidden_dims_pill_and_hides_lines`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Screenshots of each piece at desktop and phone sizes next to the reference shots.
- [ ] **Step 4: Commit.** `feat(client): player card, message menu, report dialog and toasts`

**Done when:** QA, locally with two dev-login accounts, mutes, unmutes, blocks, unblocks and reports, and checks the `reports` row; the Designer approves the head.

**Rust Book:** ch. 6, ch. 13, ch. 15 (shared UI state with Leptos signals, if `Rc` is used).

### Task 18: Account menu, privacy policy and terms pages (client, docs)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: the account menu and the privacy and terms pages of Task 1.

**Files:**
- Create `docs/legal/privacy.en.md`, `privacy.pt.md`, `terms.en.md`, `terms.pt.md` (drafts); create `crates/client/src/ui/account_menu.rs` and `ui/legal.rs` (renders the Markdown, embedded at build time); modify `app.rs`, the Fluent files; bump `TERMS_VERSION` only if the text changes after acceptance has started.

**Behavior:**
- The account menu: signed-in name, sign out (`/auth/logout`), "Download my data" (`/me/export`), "Delete my account" with the confirmation step, then back to the entry screen with the "signed out" notice; and the list of muted and blocked players with unmute and unblock.
- The privacy and terms pages open from the entry screen, the first-login card and the account menu, in the UI language.
- The drafts state, in plain words, what spec 9 and this plan decide: the data collected (and that no e-mail is collected), why, the 30-day message retention, reports and their context, export, deletion, the 16+ rule, cookies (one session cookie, no tracking), where data lives (the server in São Paulo, backups in Cloudflare R2), and placeholders for the controller's identity and contact, marked **TO BE FILLED BY THE OWNER**. Each file starts with "Draft, not reviewed by a lawyer".

- [ ] **Step 1: Failing tests (pure parts).** `legal_pages_exist_in_pt_and_en`, `legal_pages_have_same_headings_in_both_languages`, `delete_needs_second_confirmation`, `menu_lists_hidden_players`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Screenshots of the menu and both pages, desktop and phone, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): account menu, privacy policy and terms pages`

**Done when:** QA, locally, signs out, exports (the file opens), deletes an account (and the tables are empty for it), and reads both pages in both languages; the Designer approves the head.

**Rust Book:** ch. 7 (modules), ch. 9, ch. 13.

### Task 19: OAuth settings in the staging deploy (deploy)

**Not visual:** QA only. **No owner action to merge:** the secrets are optional; until the owner sets them (Task 20) staging runs with login unavailable.

**Files:**
- Modify `.github/workflows/deploy-staging.yml`, `deploy/staging/compose.yml` (`env_file: server.env`), `deploy/staging/install.sh`, `docs/deploy.md` (the new secrets in the secrets table).

**Behavior:**
- The server job writes `/opt/lambdaria/.incoming/server.env` (`umask 077`) from the GitHub secrets `STAGING_GITHUB_CLIENT_ID`, `STAGING_GITHUB_CLIENT_SECRET` and `STAGING_LOGIN_ALLOWLIST`, and the fixed values `LAMBDARIA_CLIENT_ORIGIN=https://staging.lambdaria.dev` and `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS=0` (see Choices); `install.sh` moves it into place with the other files. Values go only on stdin into the file, never into the log, as for the origin certificate.
- A missing secret writes an empty value; the server then reports `login_available: false`.

- [ ] **Step 1: Check.** `actionlint` (or the workflow's own syntax check) passes; a dry run of `install.sh` in a scratch directory places `server.env` with mode 600.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(deploy): pass OAuth settings to the staging server`

**Done when:** the staging deploy is green with the secrets still unset, `/health` is ok, and the client shows the "login unavailable" state on the GitHub button.

**Rust Book:** none new (deploy).

### Task 20: Create the staging GitHub OAuth app and set its secrets

**Owner action required:** only the owner can create the OAuth app and set secrets. About 10 minutes. The bots never see the values.

**Step by step for the owner:**
1. GitHub › Settings › Developer settings › OAuth Apps › **New OAuth App**.
   - Application name: `Lambdaria (staging)`.
   - Homepage URL: `https://staging.lambdaria.dev`.
   - Authorization callback URL: `https://api-staging.lambdaria.dev/auth/github/callback`.
   - Leave "Enable Device Flow" off. Register.
2. On the app's page: copy the **Client ID**; click **Generate a new client secret** and copy it (GitHub shows it once).
3. Find your GitHub numeric id: run `gh api user --jq .id` (or open `https://api.github.com/users/<your login>`).
4. Repository `e-manuelb/lambdaria` › Settings › Secrets and variables › Actions › New repository secret, three times:
   - `STAGING_GITHUB_CLIENT_ID` = the Client ID;
   - `STAGING_GITHUB_CLIENT_SECRET` = the client secret;
   - `STAGING_LOGIN_ALLOWLIST` = your numeric id (more ids separated by commas, if you want a second test account).
5. Actions › deploy-staging › the latest run › **Re-run all jobs**.
6. Tell the Tech Lead "OAuth pronto". Nothing else is needed.

**Recommendation:** staging only now; the production app comes with M10 (launch), when `lambdaria.dev` gets its API.

**Done when:** the redeploy is green and `/me` on staging reports `login_available: true` (the Tech Lead or QA checks with `curl`).

### Task 21: Daily database backup to R2 (deploy)

**Not visual:** QA only. Built and tested without the owner; it starts uploading once Task 22 is done.

**Files:**
- Create `deploy/staging/backup.sh`; modify `deploy/staging/compose.yml` (a small `backup` service, image pinned by digest, `linux/arm64`, that runs `pg_dump` once a day and uploads the gzip to R2 with an S3-compatible client), `.github/workflows/deploy-staging.yml` (writes `backup.env` from `STAGING_R2_ACCOUNT_ID`, `STAGING_R2_ACCESS_KEY_ID`, `STAGING_R2_SECRET_ACCESS_KEY`, `STAGING_R2_BUCKET`, like Task 19), `docs/deploy.md` (backup and restore steps).

**Behavior:**
- One dump a day, named by date; dumps older than 30 days are deleted from the bucket (stays far below R2's free 10 GB).
- Without the R2 settings the service logs one line a day ("backups not configured") and does nothing else.
- `docs/deploy.md` has a tested restore procedure (into a scratch database).

- [ ] **Step 1: Check locally.** With the dev database and a local S3-compatible target (for example a MinIO container), a dump is uploaded and restored into a scratch database; old dumps are pruned.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(deploy): daily PostgreSQL backup to R2`

**Done when:** the local check is recorded in the PR and the staging deploy is green without the R2 secrets.

**Rust Book:** none (deploy).

### Task 22: Create the R2 bucket and its token for backups

**Owner action required:** only the owner can create Cloudflare resources and set secrets. About 10 minutes. R2's free tier covers it (no new cost).

**Step by step for the owner:**
1. Cloudflare dashboard › R2 › **Create bucket**: name `lambdaria-staging-backups`, location automatic. (If R2 asks for a payment method to enable the free tier, stop and tell the Tech Lead: that is a spending decision.)
2. R2 › **Manage R2 API Tokens** › Create API token: permission **Object Read & Write**, limited to that bucket, no expiry (or one year). Copy the Access Key ID and Secret Access Key (shown once) and the Account ID.
3. Repository Settings › Secrets and variables › Actions, four secrets: `STAGING_R2_ACCOUNT_ID`, `STAGING_R2_ACCESS_KEY_ID`, `STAGING_R2_SECRET_ACCESS_KEY`, `STAGING_R2_BUCKET` (= `lambdaria-staging-backups`).
4. Re-run the latest deploy-staging run. Tell the Tech Lead "R2 pronto".

**Recommendation:** do it together with Task 20; staging only holds test accounts now, so if R2 needs a card, backups can wait until M10 without risk.

**Done when:** the next day's dump is in the bucket (the Tech Lead checks the backup service's log line through QA's staging check).

### Task 23: Staging check, the M2 checklist and the owner's login smoke test

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: all references above, on staging.

**Owner action required (one step):** only the owner can sign in to GitHub on staging (the QA bot has no GitHub account on the allowlist).

**Files:**
- Create `docs/manual-tests/m2-accounts-chat.md` (and link it from the M1 and M1.5 checklists); README "planned features" updated for what M2 made real.

**Behavior:**
- **QA, locally** with a `dev-login` build and the dev database: every Review Focus item 1–5 with two accounts and a guest, including export, deletion and the log grep.
- **QA, on staging:** guests in PT and EN land in different plazas; a guest reads the chat panel; the entry screen, error states and legal pages render; the M1 and M1.5 checklists still pass; `/health` shows `"db":"ok"`; release `.wasm` size (gzip) against M1.5's.
- **Owner, on staging (5 minutes):** open `https://staging.lambdaria.dev`, tick 16+, sign in with GitHub, finish the first login, write one message in the plaza while a guest tab (opened by QA or in a second browser) watches the bubble appear. Tell the Tech Lead "login ok" or what went wrong.
- **Rollback rehearsal (Review Focus 8):** on staging, re-run the previous green deploy-staging run (server and client), check `/health` and a guest walk against the newer schema, then re-run the latest run.

- [ ] **Step 1: Write the checklist; run the local part.**
- [ ] **Step 2: Run the staging part; the owner's smoke test.**
- [ ] **Step 3: Record results, numbers and screenshots in the PR.**
- [ ] **Step 4: Commit.** `docs: M2 manual checklist and staging results`

**Done when:** every checklist item passes on the recorded SHA, the owner reports "login ok", and the Designer approves the staging screenshots.

**Rust Book:** none new; the PR's study note recaps the chapters used in M2 (traits with a fake provider, `Result` across a login flow, async database calls, shared state behind `Mutex`, `HashSet` filtering, newtypes for validated input).

---

## Choices made where the spec is silent (for owner review)

Each is the simplest and easiest to undo; the Tech Lead approved them provisionally.

1. **Order:** everything that needs no owner action comes first (Tasks 2–19 and 21); the owner's three actions (Tasks 20, 22, 23's smoke test) are batched at the end.
2. **Database on the existing VM**, in Docker Compose, with a password generated on the VM by `install.sh` (no owner secret needed). Cost US$ 0.
3. **`sqlx` with runtime queries** (no compile-time `query!` macros), so builds need no database or offline data; migrations embedded and run at startup, **expand-only**, with `ignore_missing` so a rollback works.
4. **Server still runs without a database** (guests only), so local runs and the deploy keep working at every step.
5. **Session:** a random token in a host-only `__Host-` cookie on the API host, 30-day fixed lifetime, only its hash stored. The spec says "cookie on `lambdaria.dev`"; a host-only cookie on `api-staging.lambdaria.dev` keeps staging and production sessions apart, and the cookie still reaches the API because the client and API are same-site.
6. **CSRF and WebSocket hijacking:** `Origin` must equal the client origin on POSTs and on the WebSocket upgrade.
7. **OAuth app asks for no scopes** (public id and login only, no e-mail): the minimum of spec 9.
8. **Allowlist by GitHub numeric id** (logins can be renamed); **unset means nobody signs in** (fails closed). The allowlist gates sign-in only; guests still play on staging as today.
9. **`dev-login` Cargo feature** (off in the release image) so QA tests two accounts locally without GitHub.
10. **The 16+ confirmation** is carried from the entry screen through the GitHub redirect and recorded on the account (`age_confirmed_at`); the server refuses the login start and the profile without it (following the approved reference's choice).
11. **Display names:** 2–16 characters, letters, digits, single spaces and `_ - .`, word-filtered, **not unique**; suggested from the GitHub login. No renaming in M2.
12. **Account look** is random at first login and kept.
13. **One plaza per language**, chosen by the account's language (guests: the language picked on the entry screen, default `pt`); visiting another language's plaza waits for a UI.
14. **Chat has no backlog:** you see messages sent after you joined.
15. **Chat limit:** 5 messages per 10 s per account (all its connections together), then "Slow down" with the seconds left; a 5 s flood closes the connection (1008), as for moves.
16. **New-account wait = 24 h only in M2** (the "1 lesson" half arrives with lessons in M3), shown with an hours-only text; **staging sets the wait to 0** so the allowlisted test accounts can chat, while tests cover the 24 h rule.
17. **Word filter masks** a listed word (`•` per letter) instead of refusing the message, applies both language lists everywhere, and refuses names with a listed word. The seed lists are short and live in the public repository.
18. **Mute** is per account and persists across devices (for guests, per connection only); **block** hides chat and gestures both ways and is account-only. Filtering happens on the server.
19. **Reports** copy their context (the message plus up to 20 earlier messages in that room, within 30 minutes) and are purged after 30 days like messages, until M9 defines moderation retention.
20. **Data export and account deletion are pulled forward from M9** (endpoints and a minimal account menu), because M2 is the first delivery that stores personal data. M9 still owns the moderation panel and the final policy and terms.
21. **Deletion** removes the account and everything it owns, including its messages; reports about it keep their context copy (unlinked) until their own 30-day purge.
22. **Privacy policy and terms** are drafts written by the Dev, marked "not reviewed by a lawyer", with placeholders for the controller's identity and contact.
23. **Staging OAuth app only** now; the production app comes with M10.
24. **Backups:** daily `pg_dump` to R2, 30 days kept, staging now (spec 12.5 makes backups mandatory).
25. **Protocol stays at version 2** (additions only, as in ADR 020); `RoomName.lang` defaults to `pt` for old clients.
26. **The entry screen shows on every load while signed out** (nothing remembered in the browser yet).

## Open questions for the owner

One at a time, each with the Tech Lead's recommendation.

1. **Who is the data controller, and what contact goes in the privacy policy?** GDPR and LGPD require a named controller and a contact for data requests. Recommendation: your name (or a project name) and a dedicated e-mail alias; needed before launch, not before the M2 staging check.
2. **Legal review of the privacy policy and terms.** A lawyer's review costs money, which is a spending decision. Recommendation: keep the drafts on staging (allowlisted, no public users) and decide before M10.
3. **The 16+ check on the entry screen for guests too** (the Designer's choice, approved provisionally) moves the spec's first-login 16+ declaration earlier and extends it to guests. Recommendation: keep it; it matches spec 2 (audience 16+) and costs one tick.
4. **Guests read the chat** (approved provisionally). Spec 8.1 says guests "cannot use chat"; reading is a reading of that rule. Recommendation: keep it; it shows the world is alive without letting guests write.
5. **GitHub's mark on the sign-in button** (left out for now). Recommendation: keep the neutral icon until launch; revisit in M10.
6. **Deleted accounts in reports:** keeping the reported context for up to 30 days after the author deletes the account (legitimate interest for moderation) versus deleting it at once. Recommendation: keep for 30 days and say so in the privacy policy.
7. **R2 needs a payment method?** If enabling R2's free tier asks for a card, that is a spending step. Recommendation: add it only if you are fine with a card on file at US$ 0; otherwise backups wait until M10.
8. **The roadmap lists the production OAuth app "before M2".** Recommendation: create only the staging app now and the production one in M10.
