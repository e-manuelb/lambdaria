# M9 · Moderation and Privacy Implementation Plan

> **Status:** Approved: decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review. The owner closed questions 1 and 9 on 2026-12-22. Question 8 is still open. Tasks 26A and 26B were added on 2026-12-28 at the Tech Lead's request, and questions 11 and 12 with them; the owner answers both. Written on 2026-12-22 against `main` at b2e2fc2.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev 2 and Designer bots; the QA bot validates code, and the Designer bot reviews every PR that changes anything visible (spec section 15).

## Questions for the owner

The spec leaves these open. Each has a recommendation, and the tasks below are written for it. The answers are in the table below, decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review, except questions 1 and 9, which the owner closed. Questions 8, 11 and 12 are still open: only the owner answers them.

### Answers (2026-12-22)

| Question | Answer | State |
|---|---|---|
| 1. Name and contact in the policy | "The Lambdaria project" and `privacy@lambdaria.dev`, one address for privacy and moderation. No person is named | Closed on 2026-12-22: the contact by the owner, no name by the Tech Lead |
| 2. Who moderates | The recommendation | Decided |
| 3. Ban lengths | The recommendation | Decided |
| 4. What a banned player keeps | The recommendation | Decided |
| 5. Delete and sign up again | The recommendation | Decided |
| 6. How long reports are kept | The recommendation | Decided; the gap in ADR 048 is closed by ADR 054 |
| 7. What the reporter hears | The recommendation | Decided |
| 8. Players aged 16 and 17 | None yet. Recommendation: minimum age 18 at launch. Staging stays 16+, where only invited people sign in | Open; the owner decides before M10 |
| 9. Paying a lawyer | No lawyer and no spending on legal review; short, generic texts | Decided by the owner on 2026-12-22 |
| 10. "Report this question" | The recommendation | Decided |
| 11. Telling the author of a hidden message (2026-12-28) | None yet. Recommendation: not in Task 26 | Open; blocks no task |
| 12. Policy and terms, for hidden messages (2026-12-28) | None yet. Recommendation: the policy with Task 26A, the terms later | Open; Task 26A merges with the owner's ok |

### The questions

1. **Who signs the privacy policy, and which contact address does it show?** **Closed on 2026-12-22.** The owner decided the contact: `privacy@lambdaria.dev`, one address for privacy and moderation, on the domain you already own. Your personal e-mail never appears in the repository. The Tech Lead decided that no person is named: the texts say "the Lambdaria project". Turning the address on is your step in Task 21A.
2. **Who moderates?** **Recommendation:** you are the owner, set by configuration on the server. You appoint and remove moderators in the panel, and only adults you know. Moderators handle reports, mute for up to 7 days and ban for up to 30 days. Only you can ban for longer, lift someone else's sanction and decide appeals.
3. **How long can a ban last?** The spec says "for a set time", but the terms draft also says "we may end an account". **Recommendation:** fixed choices only. Mute: 1 hour, 24 hours or 7 days. Ban: 1, 7 or 30 days, plus 1 year for you alone. No permanent ban and no "end the account" button in version 1; Task 21A removes that sentence from the terms.
4. **What can a banned player still do?** **Recommendation:** sign in only to see the reason and the end date, send one appeal, download their data and delete the account. They can still play as a guest, who cannot chat. Blocking guest play would only stop people who do not clear their cookies.
5. **What if a banned player deletes the account and signs up again?** **Recommendation:** keep a scrambled code of their GitHub id, only until the ban ends, and refuse the new sign-in until then. The policy says so. Without it, any ban lasts as long as it takes to click "Delete my account".
6. **How long do we keep reports?** Today everything goes 30 days after the report, even one nobody read. **Recommendation:**

   | What | Kept until |
   |---|---|
   | Report nobody decided yet | 90 days after it was made |
   | Report dismissed | 30 days after the decision |
   | Report that led to a sanction | 90 days after the sanction ends |
   | Sanction and action history (no chat text) | 1 year after the sanction ends, or after the action |

   Ordinary chat messages stay at 30 days.
7. **What does the person who reported hear back?** **Recommendation:** "we took action" or "we found no broken rule", in a short list in their account menu. Never who decided, nor what the sanction was.
8. **Players aged 16 and 17.** Brazil's ECA Digital (Lei 15.211/2025, in force since March 2026) may cover the game, because teenagers can use it and it has a chat. Read plainly, Art. 21 asks for parental consent over chat by default, and Art. 24 asks for accounts of teenagers "de até 16 anos" to be linked to a guardian's. **Still open; you decide before the public launch (M10), without a lawyer. Recommendation:** a minimum age of 18 at launch, which avoids both points instead of building guardian accounts. Staging stays 16+, where only invited people sign in. Nothing in M9 changes the age rule in the code.
9. **Do we pay a lawyer to review the policy, the terms and question 8?** **Decided by the owner on 2026-12-22: no lawyer, no spending on legal review.** The game is open source and non-profit. The policy and the terms become short and generic, in plain words, with no notice about review, no law articles and no promise of compliance. They never say the opposite of what the game does (Tasks 21A and 21B). The owner merges them.
10. **A "report this question" button in lessons?** M3 left it for M9. **Recommendation:** yes, as the last and smallest slice (Tasks 22 to 24). It can be cut without touching the rest.
11. **Do we tell the author that moderation hid their message?** Task 26A does not: the author still sees it. In a direct message only the friend can report, so telling the author names the reporter, who may be a child. Against it: Lei 15.211/2025, Art. 30 asks for a notice, the reason and a way to appeal when content is taken away under its Art. 29. Whether that covers the game, and this case, is **to confirm**. **Recommendation:** leave it out for now. When the author has to hear something, the moderator gives a pause or a ban, which has a message and an appeal. If you want the notice, it is a new task on top of 26A and undoes nothing.
12. **What the policy and the terms say about hidden messages.** The list, without the final words, is in "Legal texts: what changes", after Task 26B. **Recommendation:** correct the policy in Task 26A's PR, which you merge, and leave the terms for their next change, because each one makes everybody accept again.

---

**Goal:** the open chat can be moderated and the privacy promises are true. A player reports with a category; the owner and the moderators they appoint open a panel inside the game, read the report with its context, and dismiss it, reset a name, mute or ban for a set time. The server enforces it at once, on the live connection too. The sanctioned player reads why and until when, and can appeal once; the reporter learns the outcome. Every action is in a history. Reports, sanctions and sessions are erased on a schedule, the export and the deletion cover the new data, a new version of the terms is really accepted again, and the policy and the terms say what the code does. Everything M1–M5 delivered keeps working on staging.

**Already on `main`, not redone here:** room chat with its limit, waiting period and word filter (ADR 025); mute, block and report with a context copy (ADR 027); `GET /me/export` and `POST /me/delete` (ADR 028); the 30-day purge (`chat::spawn_purge`); the legal drafts and their screens (`docs/legal/`, `client/src/ui/legal.rs`); daily backups kept 30 days (`docs/deploy.md`).

**Out of scope:**
- automatic sanctions and automatic text analysis beyond the word filter: a person takes every decision;
- IP or device bans and any new tracking: the server stores no IP address and M9 does not start;
- guardian accounts, identity documents or age estimation (question 8);
- reading a player's chat outside a report: the panel has no chat browser and no player search;
- moderating guests, who cannot chat;
- direct messages between friends: M5 proposes them (its Task 10) and the owner has not approved them yet. M9 does not build, promise or depend on them; it only leaves the room listed under "Room for direct messages";
- any review by a lawyer (question 9: there will be none);
- the public launch (M10).

**Architecture:**
- **`shared`** (stays pure):
  - `moderation.rs` (new): `Role`, `ReportCategory`, `SanctionKind`, `SanctionLength`, the rule `may_sanction(role, kind, length)`, `ModMessage` (the text the player reads) and the JSON shapes of the panel, used by server and client;
  - `chat.rs`: `Muted { until }` at the end of `ChatAccess` and `ChatRefusal`;
  - `protocol.rs`: an optional `category` in `ClientMsg::Report`; the question report and its reply (Task 23). **Protocol v2, additive only** (ADR 020).
- **`server`:**
  - `moderation/` (new): `mod.rs` (roles), `sanctions.rs` (apply, lift, read), `reports.rs` (queue and decisions), `routes.rs` (`/mod/...`), `appeals.rs`;
  - `auth/`: `signed_in` refuses a banned account; a second function, `signed_in_even_banned`, serves the few routes a banned player keeps;
  - `ws.rs` and `rooms.rs`: a banned account joins as a guest; a new sanction reaches the live connection through the account's seat (`Rooms::notify`), and a ban ends it; it also takes the question report (Task 23);
  - `retention.rs` (new): the single hourly purge, taking over from `chat::purge`;
  - migrations, each expand-only: roles and sanctions (Task 4), report category (Task 9), appeals and outcomes (Task 13), name reset (Task 15), deletion list and retention (Tasks 17 and 18), question reports (Task 23).
- **`client`:** `ui/moderation/` (new, the panel), `ui/sanction.rs` (new, what a sanctioned player sees), additions to `ui/report.rs`, `ui/account_menu.rs` and `ui/legal.rs`.
- **The panel talks over HTTP**, like build mode. It is request and answer, and it needs no place in a room.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md` sections 7.3 (reporting a question), 9 (safety, moderation and privacy), 12.3, 12.4, 12.5 and 13. ADRs 004, 010, 020, 023, 025, 026, 027, 028, 037.

**Visual references:**
- **Existing and approved:** the M2 references `m2-accounts-chat-ui` and `m2-accounts-extra` (account menu, player card, report dialog, notices).
- **Drawn for M9 in Task 2:** `~/OpenBot/Shared/lambdaria-design/briefs/m9-moderation/`. Once approved, it is committed to `docs/superpowers/specs/assets/m9-moderation/` in the first code PR that uses it (Task 9, with the report dialog). Open `mod.html?screen=report-message&mode=light&lang=en`.

## New decisions

Numbers are the next free ones today; whoever merges second renumbers. Task 1 writes all five.

| ADR | Decision |
|---|---|
| 046 · Moderation roles | The owner comes from `LAMBDARIA_OWNERS` (GitHub numeric ids; empty means nobody, and `*` is refused). Moderators are rows the owner adds in the panel. The role is read from the database on every request, so a removal works at once. Nobody acts on themself, the owner or another moderator; only the owner acts on a moderator. One exception: the owner may dismiss a report about the owner. |
| 047 · Timed sanctions | Every sanction starts from a report, has a category, a message the player reads, and an end. The database is the authority: the message insert itself checks the mute, and the account load itself checks the ban. The live notice only makes the screen quick. |
| 048 · Moderation evidence and retention | The table of question 6; the ban mark of question 5; what the export shows and hides; child safety reports can be held for the authorities. Amends ADRs 027 and 028. |
| 049 · Accepting new terms | An account whose `terms_version` is not the current one plays as a guest until it accepts, the same path as an unfinished profile. The privacy policy is announced, not accepted. |
| 050 · Question reports | A report about a question is sent over the WebSocket, only for a question the connection judged. It stores ids, variant, language, quiz digest, time, category and text, never an answer. The panel shows no question text, because the assessment is private (ADR 004). |
| 066 · Hiding a message (Task 26A writes it) | A moderator or the owner hides the message a report names. It is a mark, not a deletion. Everyone but the author stops seeing it, and the export says nothing about it, so the reporter is not given away. |
| 054 · Held reports | A held report's content is encrypted in a table of its own, with a key from the server's settings, and stays until the owner releases it, whoever deletes their account. |

## Global Constraints

- **The plan is approved** (see Status). The server line needs only M2 (done); the visual tasks also wait for the Task 2 reference. It runs in parallel with M5, on Dev 2. The final staging check runs on whatever of M5 is on `main` by then.
- **Legal texts wait for the owner:** a PR that touches `docs/legal/` (Tasks 7B, 18, 21A, 21B, 23 and 26A) is made ready and approved by QA, but its merge waits for the owner. After Task 21A, a task that changes what we keep adds or corrects one line, in PT and EN, in the same PR as the code. One exception: Task 13 stores the appeal (text, dates and outcome) and when a report was decided and seen, but its policy line ships in Task 7B's PR, in PT and EN, so the owner approves both at once. The line says what we keep, that deleting the account erases the text, and that the dates and the outcome stay with the sanction (ADR 048). No appeal screen (Task 14) enters `main` before that line.
- **Carried over from M0–M4.5:**
  - the `shared` purity rule (no `tokio`, `sqlx`, `axum`, `web-sys`, `js-sys`, `leptos`);
  - English in the repository; PT text only in `pt` Fluent files and `docs/legal/*.pt.md`;
  - teaching comments `// Book ch. N (topic): ...` on the Rust concepts each task introduces;
  - no hardcoded visible text: Fluent keys in `crates/client/locales/{pt,en}/main.ftl`, matching in both;
  - rooms never await and never touch the database (ADR 010); connections and HTTP handlers do;
  - the commit trailer `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>` (or the model that wrote it), and no AI attribution in titles, bodies or comments.
- **Test layout.** Integration tests are modules of two binaries: `crates/server/tests/it/` and, for tests that read the logs, `crates/server/tests/logs/`. A new test file goes in one of these folders and gets a `mod` line in its `main.rs`; a `.rs` file placed directly in `tests/` would become a separate binary.
- **Logs carry counts and fixed texts only.** Never an account id, a name, a login, a report's text, a moderator's message or an appeal. Each server task that adds a path extends a log test, as `tests/logs/report_logs.rs` does.
- **The database clock decides** every start, end and expiry (`now()` in SQL), as the chat already does.
- **Fail closed.** A database error while reading a ban or a role never gives an account more than it had: the WebSocket upgrade is refused with a 503 and the client tries again; an HTTP route answers 500; the panel stays shut.
- **No real person in tests or screenshots.** Invented accounts only; staging test reports are made between test accounts.
- **Budget: US$ 0 added.** No new service, and no spending on legal review (question 9).
- **No new crate expected.** `hmac`, `sha2` and `getrandom` are already dependencies. A task that wants another asks the Tech Lead first.
- **Size ceiling (ADR 037):** the release `.wasm` stays at most **1,048,576 B gzip**. Every client PR states the number and the change since `main`; a jump over 30 KB is explained. The panel ships to everyone, so it reuses the existing components. If it does not fit, the task stops and asks the Tech Lead.
- **Migrations:** the next free number at merge time (0017 today), expand-only, never edited after merge. A new table with an account column picks its `ON DELETE`, joins the export or documents why not, and joins `rows_naming` in `tests/it/privacy.rs` (ADR 028).
- **Rollback:** the previous server image must run on the new schema. New columns are nullable or have a default.
- **Files the other Dev is likely to touch at the same time** (M5: look, account menu, friendship messages):

  | File | M9 tasks |
  |---|---|
  | `crates/shared/src/protocol.rs` | 9, 23, 26A |
  | `crates/shared/src/chat.rs` | 5 |
  | `crates/server/migrations/` | 4, 9, 13, 15, 17, 18, 23, 26A |
  | `crates/server/src/{main,config,lib}.rs` | 4, 7, 18 |
  | `crates/server/src/chat.rs` | 5, 7, 18 |
  | `crates/server/src/safety.rs` | 9 |
  | `crates/server/src/ws.rs` | 5, 6, 9, 19, 23, 26A |
  | `crates/server/src/rooms.rs` | 5, 6, 15, 26A |
  | `crates/server/src/{room,direct}.rs` | 26A |
  | `docs/legal/` | 7B, 18, 21A, 21B, 23, 26A |
  | `crates/server/src/auth/{mod,routes,profile}.rs` | 6, 11, 13, 15, 17, 19 |
  | `crates/server/src/privacy.rs` and `tests/it/privacy.rs` | 4, 9, 13, 15, 17, 18, 23, 26A (the tests only) |
  | `crates/client/src/ui/account_menu.rs` and `locales/*/main.ftl` | 9 to 15, 19, 24 |

  Tasks 1 to 3, 8, 10 to 12, 14, 16, 20, 21A, 21B, 22, 24 and 26B touch none of `protocol.rs`, `ws.rs`, `safety.rs`, `privacy.rs` and the migrations, so they are the safe ones while the other Dev has those files open.

  Rules: small PRs, rebased on the day they merge; new enum variants and routes go at the end of their list; Fluent keys go in their own `# Moderation` section; the second PR to merge renumbers its migration **before** the merge, never after. When both Devs need `protocol.rs` or a migration in the same week, the Tech Lead decides who goes first.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (and the client for `wasm32-unknown-unknown`), `cargo test --workspace` with `DATABASE_URL`, `trunk build --release` and `ci`;
  - **Visual tasks** also need **"Designer approved the PR head"** on the same SHA as QA's approval, with screenshots (1000×800, 360×800 and 390×844, PT and EN) next to the reference;
  - the Designer task is done when the owner approves the reference (or the Tech Lead under a delegation in force).

## Review Focus

1. **A sanction really holds.** A muted account cannot store a message from any tab, even one opened before the mute, or when the live notice is lost. A banned account has no live seat, no chat, and only its few routes.
2. **Nobody gets power by accident.** With `LAMBDARIA_OWNERS` empty there is no panel. A removed moderator is refused on the next request. Nobody acts on themself; a moderator never sees a report about themself.
3. **The reporter is safe.** Nothing the reported player can read (screens, export, errors, timing of the message) names the reporter or proves who it was.
4. **Two moderators, one report.** Exactly one decision is stored; the other person is told.
5. **The texts and the code agree.** Each retention period in the policy matches a constant and a test. The export and the deletion cover every new table.
6. **Logs and URLs carry no personal data.**
7. **Nothing that works breaks.** The M2 checklist (login, chat, mute, block, report, export, delete) still passes, and tabs open during a deploy recover.

---

## Slice 0: Decisions and reference

### Task 1: ADRs 046–050 (docs)

**Not visual:** QA only. Starts after the approval.

**Files:**
- Create `docs/adr/046-moderation-roles.md`, `047-timed-sanctions.md`, `048-moderation-evidence-retention.md`, `049-accepting-new-terms.md`, `050-question-reports.md`; modify `docs/adr/README.md`, and add a dated "amended by 048" note to ADRs 027 and 028.
- Modify the spec's section 9: one pointer to this plan and the ADRs, saying they were decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review.

- [x] **Step 1: Write the ADRs** with the answers in the table above, not the recommendations, where they differ.
- [x] **Step 2: Update this plan** where an answer changes a task.
- [x] **Step 3: Commit.** `docs(adr): moderation roles, sanctions, retention, terms and question reports`

**Done when:** each decision in the table has its ADR and index row, and `ci` is green.

### Task 2: Moderation reference (Designer)

**Visual:** the owner approves. The reference is drawn in the new interface style of M4.6 (the interface restyle, tracked on the team board), so it starts after the M4.6 reference. Server tasks do not wait for it.

**Files:** `~/OpenBot/Shared/lambdaria-design/briefs/m9-moderation/` (HTML and PNG), with a table of every text and its Fluent key, PT and EN.

**Screens, each at 1000×800, 360×800 and 390×844:**
- [ ] The report dialog with its categories, for a message and for a player.
- [ ] The muted player: the chat box with the end time and "See why".
- [ ] The banned player: reason, message, end date, appeal, download, delete, play as a guest.
- [ ] The appeal form, sent and answered. The reporter's "My reports" list.
- [ ] The panel: queue (with an empty state), one report with its context, the decision form with a confirmation, history, moderators (owner), appeals (owner), question reports.
- [ ] "Choose a new name" after a reset, and "The terms changed".
- [ ] The "report this question" button in a lesson.

**Rules for the drawing:** states never depend on colour alone; every control has a label and works by keyboard; a long name and a 200-character message fit at 360 px; the panel shows no more personal data than Task 7A returns.

**Done when:** the owner approves the reference.

---

## Slice (a): Sanctions that hold (server)

### Task 3: Moderation rules and shapes (shared)

**Not visual:** QA only. Starts after Task 1.

**Files:** create `crates/shared/src/moderation.rs`; modify `crates/shared/src/lib.rs`.

**Interfaces:**
- `Role { Moderator, Owner }`.
- `ReportCategory { Harassment, Hate, Sexual, ChildSafety, PersonalInfo, Spam, Name, Other }` with stable ids in snake case. A `Rule` for a sanction uses the same list.
- `SanctionKind { ChatMute, Ban }`; `SanctionLength { Hour1, Hours24, Day1, Days7, Days30, Year1 }` with `as_secs()`; `lengths(kind, role) -> &'static [SanctionLength]`; `may_sanction(role, kind, length) -> bool`.
- `ModMessage`: 1 to 300 characters, cleaned by `text::clean_line`, like `ReportDetails`.
- `Decision { Dismiss, ResetName { message }, Sanction { kind, length, rule, message } }`.
- `ReportPlace { Room { name }, Other }`, read from the stored `room` key; a key it does not know is `Other`, never an error.
- `ReportSummary`, `ReportDetail`, `ContextLineView`, `SanctionView`, `OwnSanction`, `HistoryEntry`: only the fields Task 7A lists.

**Behavior:** `lengths` is the single source for both the panel's buttons and the server's check, so they cannot disagree.

- [ ] **Step 1: Failing tests.** `mute_lengths_for_each_role`, `only_the_owner_bans_for_a_year`, `mute_never_takes_a_ban_length`, `mod_message_is_cleaned_and_bounded`, `category_ids_are_stable`, `unknown_place_reads_as_other`, `shapes_round_trip_json`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(shared): moderation rules and shapes`

**Done when:** the tests pass and `cargo tree -p lambdaria-shared` is unchanged.

**Rust Book:** ch. 5 (newtype), ch. 6 (enums and match), ch. 10 (deriving traits), ch. 11.

### Task 4: Roles, sanctions and history in the database (server)

**Not visual:** QA only. Starts after Task 3. **Conflict risk:** migration, `config.rs`, `main.rs`, `lib.rs`, `privacy.rs`.

**Files:**
- Create migration `NNNN_moderation.sql`, `crates/server/src/moderation/{mod,sanctions}.rs`, `crates/server/tests/it/moderation_store.rs`.
- Modify `config.rs` (`LAMBDARIA_OWNERS`), `main.rs`, `lib.rs` (`Settings::owners`), `privacy.rs`, `tests/it/privacy.rs`, `.github/workflows/deploy-staging.yml` and `docs/deploy.md` (a new optional secret, `STAGING_OWNERS`, passed and checked the way `STAGING_LOGIN_ALLOWLIST` is, but without its `*`).

**Tables:**
- `moderators`: `account_id` primary key, `ON DELETE CASCADE`; a random `handle` (as migration 0008 gives mutes and blocks); `created_at`.
- `reports` gains `decided_at` and `held_at`, both nullable.
- `sanctions`: `id`; `account_id` `ON DELETE SET NULL`; `report_id` `ON DELETE SET NULL`; `kind`; `rule`; `message`; `starts_at`; `ends_at` not null; `lifted_at`; `ban_mark bytea` null (Task 17). An index on `account_id` for rows not lifted.
- `mod_actions`, append-only: `id`; `actor_id` and `target_id`, both `ON DELETE SET NULL`; `report_id` and `sanction_id` `ON DELETE SET NULL`; `kind` (`viewed`, `dismissed`, `name_reset`, `sanctioned`, `lifted`, `moderator_added`, `moderator_removed`, `appeal_decided`, `held`, `released`); `created_at`. No free text.

**Interfaces:**
- `role_of(pool, owners, account) -> Result<Option<Role>, _>`: the owner through `auth_identities` (provider `github`), then `moderators`.
- `active(pool, account) -> Result<ActiveSanctions, _>` with `muted_until` and `ban`; `apply(tx, NewSanction)`; `lift(tx, id)`.

**Behavior:**
- `LAMBDARIA_OWNERS` is a list of numeric GitHub ids separated by commas. Empty or missing: no owner. A malformed value stops the server at start, and `*` is malformed: the allowlist reads it as everyone, which here would make every account an owner.
- A moderator's new sanction is refused when an active one of the same kind was given by someone else and ends later than the new one would (ADR 047). The owner may replace any.
- Otherwise a new sanction of the same kind replaces the active one: the old row gets `lifted_at` in the same transaction, so at most one of each kind is active. Two at once are serialized by a lock on the account's row.
- The export gains `sanctions` (kind, rule, message, dates) and `is_moderator`. It never holds the moderator, the report or the reporter. A moderator's own export lists the kind and time of their actions, without the target.

- [ ] **Step 1: Failing tests.** `no_owners_means_no_role`, `owner_from_github_id`, `malformed_owners_refused`, `moderator_from_table`, `a_new_ban_replaces_the_old_one`, `a_moderator_cannot_replace_a_longer_sanction_by_someone_else`, `the_owner_replaces_any_sanction`, `two_bans_at_once_leave_one_active`, `ended_and_lifted_do_not_count`, `deleting_an_account_keeps_the_history_without_it`, `export_shows_sanctions_without_moderator_or_reporter`; extend `rows_naming`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): moderation roles, sanctions and history`

**Done when:** the tests pass, the migration runs on a copy of the staging schema, and the previous image starts on it.

**Owner action (Ops helps):** set the `STAGING_OWNERS` secret before Task 11's check. A GitHub numeric id is public, but the repository and the CI output do not need to say who the owner is.

**Rust Book:** ch. 9 (errors at start-up), ch. 10 (generics over an executor), ch. 17.

### Task 5: The chat mute (server, protocol)

**Not visual:** QA only. Starts after Task 4. **Conflict risk:** `shared/chat.rs`, `ws.rs`, `rooms.rs`.

**Files:** modify `crates/shared/src/chat.rs`, `crates/server/src/{chat,ws,rooms}.rs`, `moderation/sanctions.rs`; tests in `tests/it/chat.rs` and `tests/logs/chat_logs.rs`.

**Interfaces:** `ChatAccess::Muted { until: u64 }` and `ChatRefusal::Muted { until: u64 }`, at the end; `Notice::Sanctions` (the connection reads its sanctions again); `sanctions::chat_state(pool, account)`.

**Behavior:**
- `chat::store` inserts only when no active mute or ban exists, in the same statement (`INSERT ... SELECT ... WHERE NOT EXISTS`, from one shared constant, `sanctions::MAY_WRITE_SQL`). No row back means refused. So a lost notice, a second tab or a race cannot let a message through.
- After `Welcome`, a muted account gets `ChatAccess::Muted`. The access opens by itself when the mute ends, with the timer the waiting period already uses (since Task 7A, once the database confirms that nothing else holds), and at once when a moderator lifts it.
- A mute outranks `NewAccount` and `NeedsLesson` on screen; when it ends, those still apply.
- The typing indicator of a muted player is not sent. Walking, gestures, lessons, reporting and blocking still work.
- **A tab from before this deploy** cannot read the new variant and drops the frame; its messages are refused without a text until it reloads. The server refuses anyway. A test documents it.

- [ ] **Step 1: Failing tests.** `muted_account_cannot_store`, `mute_during_an_open_connection`, `mute_holds_when_the_notice_is_lost`, `mute_ends_by_itself`, `lift_opens_the_chat_at_once`, `muted_typing_is_silent`, `muted_player_can_still_report`, `old_client_drops_the_new_variant`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): enforce chat mutes`

**Done when:** the tests pass.

**Rust Book:** ch. 6 (exhaustive match on a grown enum), ch. 16 and 17 (channels and tasks).

### Task 6: The ban (server)

**Not visual:** QA only. Starts after Task 5. **Conflict risk:** `auth/mod.rs`, `auth/routes.rs`, `ws.rs`, `rooms.rs`.

**Files:** modify `crates/server/src/auth/{mod,routes}.rs`, `ws.rs`, `rooms.rs`; create `crates/server/tests/it/ban.rs`.

**Interfaces:** `AuthError::Banned` (403, `{"reason":"banned"}`); `signed_in` (refuses a ban); `signed_in_even_banned`; `Ended::Banned` (close 4001, reason `banned`, which older clients treat as "stop and reload"); `MeView` gains `ban: Option<OwnSanction>` and `mute: Option<OwnSanction>`.

**Behavior:**
- The account load reads the active ban in the same query. Every route uses `signed_in` and is refused, except `GET /me`, `GET /me/export`, `POST /me/delete`, `POST /auth/logout`, `POST /me/build/visibility` with `show: false` (hide the build page), `POST /me/build/unlink`, and the appeal route of Task 13. A test holds a table of every route the server registers, with what a banned account gets from it, and fails naming a route that is missing.
- A banned player can still sign in, or there would be no way to export or delete, nor to take the build page down. The session gives access to those routes only.
- `/ws` with a banned account joins as a guest, as an unfinished profile does today.
- When a ban is stored, the account's live connection ends. **Race:** a connection that read the account just before the ban may take the seat just after; so the connection reads the ban once more after `Rooms::take_seat`, and ends itself.
- When the ban ends, the next request or connection simply works. Progress is untouched.

- [ ] **Step 1: Failing tests.** `ban_closes_the_live_connection`, `ban_racing_a_new_connection`, `banned_joins_as_guest`, `banned_reaches_only_the_listed_routes`, `banned_can_export_and_delete`, `ban_ends_by_itself`, `database_error_never_opens_an_account`, `progress_survives_a_ban`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): enforce bans`

**Done when:** the tests pass.

**Rust Book:** ch. 6, ch. 9 (one error type, one more variant), ch. 16 (races and shared state).

### Task 7A: The panel's routes: queue, report, decision, history (server)

**Not visual:** QA only. Starts after Task 6. **Conflict risk:** `lib.rs` (one router merged), `ws.rs`.

**Two PRs:** 7A has everything below except hold and release, and does not touch `docs/legal/`. 7B has hold and release, the purge that skips a held report, and the policy's line; it starts after Task 21A.

**Held reports (7B), decided by the owner on 2026-12-22:** a held report stays until the owner releases it, even if an account in it is deleted. Its content is encrypted, with the key outside the database and the repository, and it loses the link to the deleted account. Only the owner opens it. ADR 054 records it and closes the gap in ADR 048.

**Files (7A):** create `crates/server/src/moderation/{history,reports,routes}.rs`, `crates/server/tests/it/moderation.rs`, `crates/server/tests/logs/moderation_logs.rs`; modify `lib.rs`, `ws.rs`, `build/routes.rs`.

**Files (7B):** see Task 7B.

**Merge:** 7B touches `docs/legal/`, so its merge waits for the owner (see Global Constraints).

**Routes** (all `Cache-Control: no-store`; every `POST` behind `check_origin`; 401 signed out, 403 without a role):

| Route | Does |
|---|---|
| `GET /mod/reports?state=open&after=<id>&after_child=<bool>` | 30 at a time: child safety first, then the oldest first. `after` is the last id the reader has, and `after_child=true` says that report was about child safety. No message text. The category is `None` for a report that gave none. |
| `GET /mod/reports/{id}` | One report with its context. Writes `viewed` to the history, once per moderator and report. |
| `POST /mod/reports/{id}/decide` | A `Decision`. |
| `POST /mod/sanctions/{id}/lift` | The moderator who gave it, or the owner. |
| `GET /mod/history?before=<id>` | Moderators see their own actions; the owner sees all. |
| `POST /mod/reports/{id}/hold` and `/release` | Owner only: keep a report past its purge (ADR 048, child safety). In this same PR (7B), today's purge learns to skip a held report, and the policy gains one line: a serious report may be kept longer, encrypted, even if the account is deleted. |

**What a report shows:** category, time, room, details; the context lines with sender names; the reported player's current name, account age in days, and past sanctions (kind, rule, dates); the reporter's name and how many of their reports were dismissed in 30 days, so abuse of reporting is visible. Never a login, a GitHub id or an account id: the panel names things by report and sanction id.

**Behavior:**
- A decision is one transaction: `UPDATE reports ... WHERE id = $1 AND status = 'open'`, the sanction, the history row. The second moderator gets 409 `already_decided`.
- A decision and a lift lock the accounts of the actor and the target, the smaller id first, and read the actor's ban and role again under the locks. One lost since the request came in gets the same 403 as at the door (`banned` or `no_role`), and nothing is stored.
- Nobody lifts their own sanction, not even an owner who got it before becoming one: 403 `own_account`.
- The server checks `may_sanction`, that the target is not the actor, the owner or (for a moderator) another moderator, and that the account still exists (else only `Dismiss`, reason `account_gone`). One exception: the owner may `Dismiss` a report about the owner. A moderator may not even `Dismiss` a report about another moderator (ADR 046).
- A ban on a moderator removes the role in the same transaction, with its own `moderator_removed` row in the history. Lifting the ban does not give the role back.
- After the commit, and only then, the live connection is told (`Notice::Sanctions`; under a ban it then ends with `Ended::Banned`).
- A moderator does not see reports about themself, in the queue or by id (404). The owner sees them. Only the owner sees a report about the owner, and can only dismiss it.
- Moderators may also report a player and then decide that report; both steps are in the history. This is how a moderator acts on something they saw, with its context saved.
- A lift by a moderator who did not give the sanction answers 403 for every id, known or not, so the answer reveals nothing. Only the owner gets 404.
- A notice can be lost, so each account's open connection also reads its sanctions again every 30 seconds, and when a mute or a new account's wait ends. These reads run beside the connection and never hold it up; until the answer comes, the chat stays closed.
- `ResetName` is accepted from Task 15 on; before that it answers 400.
- Statuses: `open`, `dismissed`, `acted`. Rows from before M9 are `open`.

- [ ] **Step 1: Failing tests.** `player_and_guest_get_403_and_401`, `removed_moderator_is_refused_at_once`, `queue_order_and_pages`, `detail_has_no_login_or_account_id`, `viewing_is_recorded_once`, `two_moderators_one_decision`, `cannot_act_on_self_owner_or_moderator`, `moderator_cannot_exceed_their_lengths`, `reported_moderator_cannot_see_it`, `report_about_the_owner_only_dismissed_by_the_owner`, `deleted_target_only_dismiss`, `lift_only_own_or_owner`, `other_origin_refused`, and in the log test `no_text_name_login_or_id_in_logs`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): moderation routes`

**Done when:** the tests pass, and QA has tried each route as guest, player, moderator, banned moderator and owner.

**Rust Book:** ch. 9, ch. 13 (iterators over rows), ch. 17, ch. 18 (an extractor as a trait implementation).

### Task 7B: Holding a report (server, policy)

**Not visual:** QA only. Starts after Task 7A. Task 14 waits for it, to merge, and so do Tasks 15 and 16, which come after 14 in the client line.

**Decided by the owner on 2026-12-22** (see "Held reports" in Task 7A), and settled in detail by ADR 054.

**Files:** create `crates/server/src/moderation/{holding,seal}.rs`, migration `0020_held_reports.sql`, `tests/it/moderation/holding.rs`; modify `crates/server/src/moderation/{reports,routes}.rs`, `chat.rs` (the purge), `privacy.rs` (the export), `config.rs`, the deploy workflow, `docs/deploy.md`, `docs/legal/privacy.{en,pt}.md`.

**Merge:** this PR touches `docs/legal/`, so its merge waits for the owner (see Global Constraints).

**Behavior:** `POST /mod/reports/{id}/hold` and `/release`, owner only: keep a report past its purge (ADR 048, child safety), encrypted with a key from the server's settings. `GET /mod/reports/held?after=<id>` lists the held ones for the owner, 30 at a time and without content; `GET /mod/reports/{id}` opens one, and `POST /mod/reports/{id}/decide` decides it without releasing it. To a moderator a held report does not exist. In this same PR, today's purge learns to skip a held report, and the policy's line on reports says so. The policy also gains the line about Task 13's appeals (see Global Constraints).

- [ ] **Step 1: Failing tests.** `held_report_is_not_purged`, `only_the_owner_holds_and_releases`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): hold a report`

**Done when:** the tests pass and the owner has approved the policy sentence.

**Rust Book:** ch. 9.

### Task 8: Appointing moderators (server)

**Not visual:** QA only. Starts after Task 7A; can run in parallel with Tasks 9 and 10.

**Files:** create `moderation/moderators.rs`; modify `moderation/{mod,routes}.rs` and `shared/src/moderation.rs` (the JSON shapes); tests in `tests/it/moderation/moderators.rs` and `tests/logs/moderation_logs.rs`.

**Behavior:** owner only. `GET /mod/moderators` lists names and dates. `POST /mod/moderators` takes a GitHub login, matches it without case against `auth_identities`, and answers with the display name first; the row is written only with `confirm: true`. The account must exist, have a finished profile and no active ban. `POST /mod/moderators/{handle}/remove` uses a random handle, as mutes and blocks do. Banning a moderator already removes the role in the same transaction (Task 7A). Appointing locks the account first, as that decision does, so a ban given at the same moment cannot leave a banned moderator. Removing takes the same lock on the account (`FOR NO KEY UPDATE`) before it deletes the row, so a decision or a lift by that moderator is either stored before the removal or refused.

A moderator gets 403 `owner_only` on all three routes, before the login or the handle is looked at. The refusals of an appointment are the same with and without `confirm`: `unknown_login`, `ambiguous_login` (two accounts hold the login after a rename on GitHub, or it passed to another account during the request), `profile_unfinished`, `target_banned`, `already_moderator`, `own_account` and `target_is_owner` (ADR 046). An unknown, malformed or already removed handle is one 404.

- [ ] **Step 1: Failing tests.** `only_the_owner_appoints`, `unknown_login_is_a_clear_refusal`, `confirm_is_required`, `removal_works_on_the_next_request`, `removal_races_a_decision`, `appointing_races_a_ban`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): appoint and remove moderators`

**Done when:** the tests pass.

**Rust Book:** ch. 8 (strings and case), ch. 9.

---

## Slice (b): What people see

### Task 9: Reports with a category (protocol, server, client)

**Visual:** QA and Designer. Starts after Tasks 2 and 4, and after Task 4 of M4.6 (`ui-refresh.md`): the whole report dialog is drawn here, in the new style, and M4.6 Task 7 keeps only the player card. **Conflict risk:** `protocol.rs`, `ws.rs`, `safety.rs`, `privacy.rs`, migration.

**Files:** modify `crates/shared/src/protocol.rs`, `crates/server/src/{safety,ws,privacy}.rs`, `crates/server/src/moderation/{reports,routes}.rs`, `crates/client/src/{app,safety,i18n}.rs`, `crates/client/src/ui/report.rs`, `crates/client/index.html`, both `main.ftl`; create `crates/client/styles/report.css`, migration `NNNN_report_category.sql` (`reports.category`, nullable) and the reference files in `docs/superpowers/specs/assets/m9-moderation/`; extend `tests/it/{report,moderation,privacy}.rs`.

**Behavior:**
- `ClientMsg::Report` gains `category: Option<ReportCategory>` with `#[serde(default)]`. A tab from before the deploy sends none, which is stored as null and shown as "not given". The new client always asks for one.
- The queue puts `ChildSafety` first, so its cursor is a pair: the last id and whether that report was about child safety (`after`, `after_child`). The dialog adds one line for it: in immediate danger, call the local emergency service.
- **Fix (board row 258):** `report-context-note` says "this message and the ones before it" even when a player is reported without a message. That case gets its own text: moderators see the latest messages of the room.
- The category joins the export of the reporter.

- [ ] **Step 1: Failing tests.** `report_without_category_still_reads`, `category_is_stored_and_exported`, `note_matches_what_is_copied` (message and player).
- [ ] **Step 2: Implement**, with the reference committed.
- [ ] **Step 3: Commit.** `feat: report categories`

**Done when:** the tests pass and the Designer approved the PR head.

**Rust Book:** ch. 6 (`Option` for a field an old client lacks).

### Task 10: The muted and the banned player (client)

**Visual:** QA and Designer. Starts after Tasks 2 and 6. **Conflict risk:** `account_menu.rs`, `main.ftl`.

**Files:** create `crates/client/src/ui/sanction.rs`; modify `client/src/{net,api,app}.rs`, `ui/{chat,account_menu,mod}.rs`, both `main.ftl`.

**Behavior:**
- **Muted:** the chat box is closed with the end time in the player's own timezone and "See why" (rule, message, end, that a person decided it, link to the terms). It opens by itself at the end.
- **Banned:** on the `banned` close or when `/me` carries a ban, a full screen shows the same facts and the actions of question 4. "Play as a guest" leaves the screen; the account menu keeps a way back to it. The client does not loop on reconnecting.
- Before Task 14 ships, the appeal button is absent, not dead.
- Focus moves to the screen's title; a screen reader reads it as a dialog; Escape does not skip it.

- [ ] **Step 1: Failing tests** for the pure parts: `ban_close_stops_reconnecting`, `end_time_text_in_pt_and_en`, `mute_reopens_at_its_end`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(client): show mutes and bans`

**Done when:** the tests pass, the Designer approved the PR head, and QA watched a ban land on an open browser.

**Rust Book:** ch. 6, ch. 13 (closures in views).

### Task 11: The panel: queue, report and decision (client)

**Visual:** QA and Designer. Starts after Tasks 2, 7A and 9. **Conflict risk:** `account_menu.rs`, `main.ftl`.

**Files:** create `crates/client/src/ui/moderation/{mod,queue,report}.rs`; modify `client/src/api.rs`, `ui/{account_menu,mod}.rs`, both `main.ftl`. On the server, `MeView` gains `role: Option<Role>`.

**Behavior:**
- The account menu shows "Moderation" only with a role. Hiding it is a courtesy: the server refuses anyway.
- The queue refreshes every 60 s while it is open and the tab is visible, and on demand. Nothing is polled when it is closed.
- The decision form offers only `lengths(kind, role)`, needs a rule and a message, and shows a final summary to confirm ("Ban Ana for 7 days"). The message box says that the player will read it, and must not name who reported.
- A 409 shows "already decided" and refreshes. A lost network keeps what was typed.
- Report text is shown as text, never as markup; links are not clickable.

- [ ] **Step 1: Failing tests** for the pure parts: `form_offers_only_allowed_lengths`, `confirm_text_matches_the_decision`, `conflict_refreshes_the_queue`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(client): moderation queue and decisions`

**Done when:** the tests pass, the Designer approved the PR head, and the `.wasm` size is stated.

**Rust Book:** ch. 7 (splitting a module), ch. 13, ch. 15 (shared state in views).

### Task 12: The panel: history and moderators (client)

**Visual:** QA and Designer. Starts after Tasks 8 and 11.

**Files:** create `ui/moderation/{history,team}.rs`; modify `ui/moderation/mod.rs`, `api.rs`, both `main.ftl`.

**Behavior:** the history in pages, with "Lift" on an active sanction the viewer may lift, and a confirmation. The team page, owner only: add by GitHub login, check the name shown, confirm; remove with a confirmation. A deleted account reads as "deleted account".

- [ ] **Step 1: Failing tests:** `lift_shown_only_when_allowed`, `team_page_only_for_the_owner`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(client): moderation history and team`

**Done when:** the tests pass and the Designer approved the PR head.

**Rust Book:** ch. 13, ch. 18.

### Task 13: Appeals and the reporter's answer (server)

**Not visual:** QA only. Starts after Task 7A; can run in parallel with Tasks 9 to 12. **Conflict risk:** migration, `auth/routes.rs`, `privacy.rs`.

**Files:** create `moderation/appeals.rs`, migration `NNNN_appeals.sql` (`sanctions`: `appeal_text`, `appealed_at`, `appeal_outcome`, `appeal_decided_at`; `reports`: `outcome_seen_at`), `auth/moderation.rs` (the player's routes), `tests/it/appeals.rs`, `tests/logs/appeal_logs.rs`; modify `shared/moderation.rs`, `routes.rs`, `auth/routes.rs`, `privacy.rs`.

**Behavior:**
- `POST /me/appeal`, body `{sanction, text}`: one per sanction, 1 to 500 characters, cleaned like chat, only while the sanction is active. Open to a banned player. `/me` gives the `id` of the active ban and mute.
- `/me` gains `appeals`: the player's appeals, without the text, while the sanction is active and for 30 days after the decision. The player sees "kept" or "lifted".
- `GET /mod/appeals?after=<id>` and `POST /mod/appeals/{id}/decide`, body `{outcome}`: owner only; keep, or lift. An appeal is never decided automatically, and leaves the list when its sanction is over. An owner neither sees nor decides their own.
- `GET /me/reports`: the player's own reports from the last 30 days with `open`, `acted` or `not_acted`, the category they chose (absent for a report without one) and `new`, whether the answer is one not seen yet. `/me` gains `reports_news: u32`; `POST /me/reports/seen`, body `{ids}` (up to 100), clears it for those reports, so an answer that arrived after the list was read stays news. If the reported account is deleted, the answer is `not_acted`, the same as for a dismissed report, even if the list showed `acted` before.
- The appeal joins the export of its author. `reports_filed` gains `decided_at`; `status` already goes out. Deleting the account erases the text of its appeals (ADR 048).

- [ ] **Step 1: Failing tests.** `one_appeal_per_sanction`, `banned_can_appeal`, `cannot_appeal_someone_elses`, `only_the_owner_decides`, `lifting_by_appeal_opens_at_once`, `reporter_sees_outcome_only`, `appeal_in_export`, `deleting_the_account_erases_the_appeal_text`, `no_appeal_text_in_logs`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): appeals and report outcomes`

**Done when:** the tests pass.

**Rust Book:** ch. 5, ch. 9.

### Task 14: Appeals and the reporter's answer (client)

**Visual:** QA and Designer. Starts after Tasks 10, 12 and 13, and merges after Task 7B's policy line (see Global Constraints). **Conflict risk:** `account_menu.rs`, `main.ftl`.

**Files:** create `ui/moderation/appeals.rs`; modify `ui/{sanction,account_menu}.rs`, `api.rs`, both `main.ftl`.

**Behavior:** the appeal form on the mute and ban screens, then its state; the owner's appeals page with the report beside it; "My reports" in the account menu with a mark for news.

- [ ] **Step 1: Failing tests:** `appeal_form_hidden_after_sending`, `news_mark_clears_when_opened`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(client): appeals and my reports`

**Done when:** the tests pass and the Designer approved the PR head.

**Rust Book:** ch. 13.

### Task 15: Resetting a display name (server, client)

**Visual:** QA and Designer. Starts after Tasks 11 and 13. **Conflict risk:** migration, `auth/profile.rs` (M5's look also changes it), `rooms.rs`, `privacy.rs`.

**Files:** migration `NNNN_name_reset.sql` (`accounts.name_reset_at` and `name_reset_message`, nullable, both in the export); modify `moderation/reports.rs`, `auth/{mod,profile,routes}.rs`, `privacy.rs`, `rooms.rs`, `ui/first_login.rs`, `ui/moderation/report.rs`, both `main.ftl`; tests in `tests/it/profile.rs`.

**Behavior:**
- The offensive name is replaced at once by a neutral one from `guest.rs`, and the live connection is ended with a close that reconnects, so everyone sees the new name.
- On the next load, the profile form opens on the name with the moderator's message. The player can go on playing under the neutral name. Saving clears both columns, and the filter's name rules apply. The old name is not stored anywhere to compare with: a player who types it again is reported again.
- The history keeps no copy of the old name. The report's own details may mention it, and go with the report.
- The new-account wait is not reset (`profile_done_at` stays).

- [ ] **Step 1: Failing tests.** `reset_replaces_the_name_everywhere`, `saving_clears_the_reset`, `reset_keeps_the_chat_wait`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat: reset an offensive display name`

**Done when:** the tests pass and the Designer approved the PR head.

**Rust Book:** ch. 6, ch. 9.

### Task 16: The moderator's handbook and the first staging check (docs)

**Not visual:** QA only. Starts after Tasks 12, 14 and 15.

**Files:** create `docs/moderation.md`, `docs/manual-tests/m9-moderation-privacy.md` (moderation half).

**The handbook:** which rule means what, with invented examples; a suggested ladder (warn by name reset or a short mute, then longer); how to write the message; when to call the owner; never discuss a case in the public chat. **Child safety:** the owner is told at once, the report is held (`/hold`), nothing is copied to chats or personal devices, and the owner reports to the authority. The channel in Brazil was read at the official sources on 2026-12-28: the Polícia Federal's CNCA, through the Sistema NIDUS. The handbook says what is still to confirm (see "Legal points: working notes").

- [x] **Step 1: Write both files.** The test script was `m9-moderation.md`; it was renamed, and has a staging section.
- [ ] **Step 2: Run the moderation half on staging** with three test accounts (owner, moderator, player). It stays inside the login allowlist.
- [ ] **Step 3: Commit.** `docs: moderation handbook and manual test`

**Done when:** QA ran the checklist on staging and every line passed.

---

## Slice (c): Privacy that matches the text

### Task 17: Deletion with a sanction, and the ban mark (server)

**Not visual:** QA only. Starts after Task 7A. Can run in parallel with slice (b). **Conflict risk:** `privacy.rs`, `auth/routes.rs`.

**Files:** create `crates/server/src/moderation/ban_mark.rs`; modify `privacy.rs`, `auth/{mod,routes}.rs`, `receipt.rs` (only to share the key loader); tests in `tests/it/{ban,privacy,auth}.rs`.

**Behavior:**
- When an account with an active ban is deleted, the same transaction writes `sanctions.ban_mark`: HMAC-SHA256 of the provider and the provider's user id (one identity per account today, ADR 026), with its own key in `server_keys`. Everything else goes as in ADR 028.
- At sign-in, before any row is written, the mark is looked up among active bans. A match gives `LoginRefusal::Banned` (`?login=banned`), with one plain sentence in the client: this GitHub account is banned, for a limited time. The end date stays out, because the reason travels in the address bar. No session and no account are created.
- The mark is erased when the ban ends or is lifted (Task 18's purge, and `lift`). The owner can lift it from the history, where the target reads "deleted account".
- The key sits in the same database, so the mark is pseudonymous, not anonymous: it is still personal data. ADR 048 and the policy say so.
- No mark for mutes: a new account already waits 24 hours and a lesson, and deleting costs all the progress.

- [ ] **Step 1: Failing tests.** `deleting_while_banned_leaves_a_mark`, `marked_id_cannot_sign_in`, `refusal_writes_nothing`, `mark_dies_with_the_ban`, `lifting_clears_it`, `deleting_without_a_ban_leaves_nothing`, `mark_is_not_the_plain_id`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): keep a ban across account deletion`

**Done when:** the tests pass.

**Rust Book:** ch. 9, ch. 10 (a trait for the key source), ch. 11.

### Task 18: One retention job, and restoring a backup safely (server, docs)

**Not visual:** QA only. Starts after Tasks 13 and 17. **Conflict risk:** `lib.rs`, `main.rs`, `chat.rs`, `privacy.rs`, migration.

**Files:** create `crates/server/src/retention.rs`, `crates/server/tests/it/retention.rs`, migration `NNNN_retention.sql` (`account_deletions(account_id, deleted_at)`); modify `chat.rs` (its purge moves out), `privacy.rs`, `lib.rs`, `main.rs`, `docs/deploy.md`, `docs/legal/privacy.{en,pt}.md` (only the periods in its lines).

**Merge:** this PR touches `docs/legal/`, so its merge waits for the owner (see Global Constraints).

**Behavior:**
- One hourly job that runs a list of rules, one per table, each period a named constant: chat 30 days; reports and history as in ADR 048; expired sessions; ban marks; `account_deletions` after 30 days, the life of a backup. A held report is skipped until the owner releases it.
- The reporter's deletion still erases their reports (ADR 028), except the sealed copy of a held one (ADR 054), and the sanction stays with its rule and message.
- **The policy's periods change in this same PR**, so text and code never disagree on `main`.
- **Restoring a backup brings deleted people back.** `privacy::delete` writes the account's number, and nothing else, to `account_deletions`. The restore steps in `docs/deploy.md` gain: read that table from the damaged database if it still opens; restore; delete those accounts again with one script; run the retention job; only then open the game. If the old database cannot be read, the site says from which date deletions must be asked again.

- [ ] **Step 1: Failing tests.** One per row of ADR 048's table, at the last day kept and the first day gone; `held_report_survives`, `expired_sessions_are_purged`, `deletion_is_listed_by_number_only`, `replaying_deletions_twice_is_harmless`, `policy_periods_match_the_constants` (reads both legal files).
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Rehearse** the restore on a local copy with invented accounts, and write down the result. Ops reviews the steps.
- [ ] **Step 4: Commit.** `feat(server): one retention job and safe restores`

**Done when:** the tests pass and the rehearsal is in the PR.

**Rust Book:** ch. 3 (constants), ch. 17 (an interval task).

### Task 19: Accepting new terms (server, client)

**Visual:** QA and Designer. Starts after Task 10. **Conflict risk:** `auth/{mod,profile,routes}.rs`, `ws.rs`, `main.ftl`.

**Today:** `terms_version` is stored, but `Account::needs_profile` does not read it, so raising `TERMS_VERSION` asks nobody.

**Files:** modify `auth/{mod,routes}.rs`, `ws.rs`, `ui/{first_login,legal,entry}.rs`, `client/src/api.rs`, both `main.ftl`; tests in `tests/it/profile.rs`.

**Behavior:** `Account` loads `terms_version`; `/me` gains `needs_terms`. The client shows "The terms changed", a short summary in Fluent, both documents, and accept, or download my data, or delete my account. `POST /me/terms { version }` refuses any version but the current one. Until then the WebSocket joins as a guest, exactly like an unfinished profile; nothing is lost. A banned player sees the ban first. A change to the policy alone shows one notice, with nothing to accept.

- [ ] **Step 1: Failing tests.** `old_version_needs_terms`, `accepting_restores_the_account`, `stale_version_refused`, `profile_and_wait_untouched`, `export_shows_the_new_version`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat: ask again when the terms change`

**Done when:** the tests pass and the Designer approved the PR head.

**Rust Book:** ch. 6, ch. 9.

### Task 20: Records and the incident runbook (docs)

**Not visual:** QA only. Starts after Task 18.

**Files:** create `docs/privacy/records.md` and `docs/privacy/incident.md`.

**Content:**
- **Records of processing** (GDPR Art. 30; LGPD has its own rule, to confirm): for each table, what it holds, why, on which basis, for how long, who receives it. It must match the migrations, table by table.
- **Requests by e-mail** (to `privacy@lambdaria.dev`): how the owner checks that the person owns the account (sign in, never a document), and the deadlines: GDPR one month (Art. 12(3)); LGPD up to 15 days for the full statement of access (Art. 19 II). We work to 15 days.
- **Incident:** contain, change the keys (names only, never values), write down what happened, decide whether to notify. GDPR: the authority within 72 hours where feasible, unless a risk is unlikely (Art. 33), and the people when the risk is high (Art. 34). LGPD: the ANPD and the people (Art. 48); three business days under Resolução CD/ANPD 15/2024, to confirm. Every incident is recorded, notified or not.

- [ ] **Step 1: Write both.**
- [ ] **Step 2: Commit.** `docs(privacy): records of processing and incident runbook`

**Done when:** QA matched the records against every table in the migrations.

### Task 21A: Short policy and terms, for what the game does today (docs, client)

**Visual:** QA and Designer (both pages, 360 px, PT and EN). Starts after Task 8, before Task 7B. **Conflict risk:** `docs/legal/`. **The owner reads both texts and merges.**

**Owner step, before the merge:** `privacy@lambdaria.dev` is on and tested.
- Turn on Cloudflare Email Routing (free) for `lambdaria.dev` and forward the address to a mailbox. The mailbox's address stays in the Cloudflare dashboard: never in the repository, a PR or a log.
- Test it: a message sent from another account arrives. Tell the Tech Lead "contact ok", without the mailbox's address.
- Email Routing only forwards. A reply goes out [from the mailbox it was forwarded to](https://developers.cloudflare.com/email-routing/postmaster/), so a reply from a personal mailbox shows the personal address. **Recommendation:** forward to a free mailbox made only for the project.

**Files:** rewrite `docs/legal/{privacy,terms}.{en,pt}.md`; modify `crates/client/src/ui/legal.rs` (the notice box, the dates, the tests), `crates/client/styles/legal.css` (`.draft`), `crates/shared/src/account.rs` (`TERMS_VERSION`, ADR 049), `README.md` ("drafts" goes), `docs/manual-tests/m2-accounts-chat.md` (A7, which expects the notice).

**Style of both texts:** generic, short, in plain words, as open-source projects usually write them. PT and EN say the same. No draft or review notice, no blank to fill, no law articles and no promise of compliance. Nobody is named: "the Lambdaria project" and the contact.

**The policy is a list, one line each,** with only what is on `main`, and for how long:
- a guest: progress stays in the browser;
- the GitHub account: its id and login, never the e-mail address or the password;
- name, language, track and the character's look;
- the confirmation of being 16 or older, and the terms accepted;
- progress in the lessons;
- chat messages: 30 days;
- reports, with a copy of the reported messages and the ones just before: 30 days, even if the reported account is deleted;
- who you muted and blocked;
- the mutes and bans you received, and why (stored since Task 7A);
- the linked GitHub project: its name, results and dates, until you unlink it;
- the sign-in session and its cookie: up to 30 days; no ads and no tracking;
- backups: up to 30 days after the account is deleted;
- how to get a copy ("Download my data") and how to delete everything else ("Delete my account"), both in the account menu;
- the contact, `privacy@lambdaria.dev`; whoever writes to it shows us their e-mail address.

It names no button of the build mode, so the interface can rename them.

**The terms, one line each:** 16 or older; the chat rules; who breaks them can be muted or banned for a set time; the licences of the code; no warranty; you can delete the account ("Delete my account"); the contact. "We may also end an account" goes (question 3).

- [ ] **Step 1: Failing tests** in `legal.rs`. `legal_pages_exist_in_pt_and_en` now forbids the notice and both blanks ("TO BE FILLED BY THE OWNER", "A PREENCHER PELO DONO") and requires the contact. `page_splits_into_notice_title_and_body` loses the notice, and `legal_pages_have_same_headings_in_both_languages` loses its minimum number of sections. `menu_labels_match_the_privacy_policy` stays as it is.
- [ ] **Step 2: Write,** checking each line against the migrations and `privacy.rs`. A line that the code does not confirm is corrected, not softened.
- [ ] **Step 3: Commit.** `docs(legal): short privacy policy and terms`

**Done when:** the tests pass, QA matched each line with the code, the Designer approved the PR head, the address answers, and the owner merged.

**Rust Book:** ch. 11 (tests).

### Task 21B: The policy and the terms at the end of M9 (docs, client)

**Visual:** QA and Designer (360 px, PT and EN). Starts after Tasks 14, 15, 17, 18, 19 and 20, and after 23 if that slice is not cut. **The owner reads both texts and merges.**

**Files:** modify `docs/legal/{privacy,terms}.{en,pt}.md`, `crates/client/src/ui/legal.rs` (dates); if the terms change, `crates/shared/src/account.rs` (`TERMS_VERSION`) and Task 19's summary keys.

- [ ] **Step 1: Check** every line against the code and the records of Task 20.
- [ ] **Step 2: Add, one line each,** in the style of Task 21A: sanctions, with how long they are kept and the mark that keeps a ban after the account is deleted. The line about question reports (90 days after closing, or 1 year after they were sent) comes with Task 23, if that slice is not cut: Step 1 checks it, and it is only corrected here.
- [ ] **Step 3: Raise `TERMS_VERSION` if the terms changed.** On staging, that is the first real run of Task 19.
- [ ] **Step 4: Commit.** `docs(legal): sanctions in the policy and terms`

**Done when:** no line says less or more than the code does, the tests of Task 21A pass, and the owner merged.

---

## Slice (d): Reporting a question (can be cut)

### Task 22: What the question report needs from the content (docs)

**Not visual:** QA only. Starts after Task 7A.

- [ ] Write in ADR 050 which id the client holds for a question in a chapter, a review and a boss (`QuestionId` is unique only inside its master; variants share it) and what the content team needs to find it. Confirm with the Conteúdo and QA Conteúdo bots.
- [ ] **Commit.** `docs(adr): what a question report stores`

**Done when:** QA Conteúdo found three real questions from the stored fields alone, and nothing in the ADR reveals an answer.

### Task 23: Question reports (server)

**Not visual:** QA only. Starts after Tasks 18 and 22. **Conflict risk:** migration, `protocol.rs`, `ws.rs`, `privacy.rs`, `docs/legal/`.

**Files:** create migration `NNNN_question_reports.sql`, `crates/server/src/moderation/questions.rs`, `crates/server/tests/it/question_reports.rs`, `crates/server/tests/logs/question_report_logs.rs`; modify `crates/server/src/{ws,study,boss,privacy,retention}.rs`, `crates/server/src/content/store.rs`, `crates/server/src/moderation/{mod,routes}.rs`, `crates/shared/src/{protocol,moderation}.rs` (the message, its reply and the panel shapes), `crates/server/tests/it/privacy.rs`, `crates/server/tests/logs/main.rs`, `docs/privacy/records.md`, `docs/legal/privacy.{en,pt}.md` (one line: what a question report keeps, and for how long), `crates/client/src/ui/legal.rs` (the policy's date).

**Merge:** this PR touches `docs/legal/`, so its merge waits for the owner (see Global Constraints).

**Behavior:** a WebSocket message with the fields of ADR 050, a category (`wrong_answer`, `unclear`, `typo`, `other`) and up to 300 characters. Accounts only; the server checks that this connection judged an answer to the question, and adds `variant`, `lang`, `quiz_digest` and `created_at`; `variant` and `lang` are recorded when the question is picked, and the digest is loaded with the catalog. The connection's list has one entry per place, source and question (a new judgement replaces it) and holds the last 50. The 51st drops the oldest. A reply message says accepted (`question_reported`) or refused (`question_report_refused`), and a refusal carries its reason: `guest` (no account), `too_long` (over 300 characters), `not_answered` (the question is not in the list), `slow_down` (the hourly limit, or messages sent too fast, with the seconds to wait), `already_open` (it already has an open report from this account) or `failed`. The insert runs in the connection's loop, so it has a time limit. An insert that fails or runs out of time answers `failed`, never success, and the connection goes on; the player can try again. One open report per account, source and question, whatever the variant or language; 10 per hour, apart from player reports. `GET /mod/questions` groups them by source, question, variant and lang, with the number of open reports and the texts, without names, and lists each report's id, place, date and whether its digest is the one the server is serving. It reads the 200 oldest open reports and says whether there are more. `POST /mod/questions/{id}/close`, where `{id}` is one of those ids, closes every report of its group that is open when it reads the group, also those the list did not show. Closing again answers 409 `already_closed`, and an unknown id 404. A report sent after that read stays open in a group of its own. Neither the row nor the moderation history says who closed. Own data: `ON DELETE CASCADE`, in the export, purged 90 days after closing, or a year after sending if nobody closed it. The server never answers whether the reporter is right. The new table joins the records of Task 20 (`docs/privacy/records.md`); if Task 20 is not merged yet, Task 20 includes it.

- [ ] **Step 1: Failing tests.** `question_not_answered_refused`, `one_open_report_per_question`, `limit_is_separate`, `answer_never_leaves_the_server`, `export_and_deletion_cover_it`, `new_answer_replaces_the_entry`, `each_refusal_has_its_reason`, `no_text_or_id_in_logs`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): question reports`

**Done when:** the tests pass.

**Rust Book:** ch. 8 (grouping in a map), ch. 9.

### Task 24: The question button and its page in the panel (client)

**Visual:** QA and Designer. Starts after Tasks 2, 12 and 23.

**Files:** create `ui/moderation/questions.rs`; modify the lesson's question view (`ui/ide/judge.rs`), `ui/{review,battle}.rs`, the study and boss socket code, `api.rs` (panel), both `main.ftl`.

**Behavior:** a small button **after** the answer, never before, so it cannot be used to stall a timed boss turn. It never pauses the lesson. Guests do not see it. It shows with the answer's result, where the client still holds the id: `QuizPlay.asked` in a chapter or review (`ChapterPlay` gives the place and master), and `BattlePlay.turn` and `boss` in a phase 2 result, also the last one of a fight, until "Continue". Nothing new has to be kept. No button on the ending screens or on attack results. The client shows the reply. When the question is no longer in the server's list (after a reconnect, or an old question), it says in plain words that the player has to answer the question again to report it.

- [ ] **Step 1: Failing tests:** `button_only_after_the_answer`, `hidden_for_guests`, `each_refusal_has_its_text`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(client): report a question`

**Done when:** the tests pass and the Designer approved the PR head.

**Rust Book:** ch. 13.

---

## Slice (e): Taking a message out of sight

Added on 2026-12-28. The panel can pause a chat, ban and reset a name, but no button takes a message away (`docs/moderation.md`). The sources read for the handbook ask for that, with the evidence kept (Lei 15.211/2025, Art. 27; Portaria MJSP 1.312/2026, Art. 23). Whether they cover the game is still **to confirm**; the game needs the button either way.

**What "hidden" means:** a mark on the stored message. Nothing is deleted before its period, and nobody is shown a gap or a notice. From a report, a moderator or an owner hides **the marked message and no other**. It is apart from the decision: it can come before it, and it leaves the report open, so a child-safety report can have its message hidden at once and still wait for the owner.

**Who stops seeing it:** every player but its author. In a direct message only the friend can report, so a line that vanished in front of the author would name the reporter (Review Focus 3). In the room it would at least say that somebody reported. The author is told nothing by this task; question 11 asks the owner about that.

| Where a message shows up | What hiding does |
|---|---|
| Room chat, for who is there now | The line and its speech bubble go at once, for players and guests, but not for the author |
| Room chat, for who arrives later | Nothing to do: there is no backlog (ADR 025), and a `Welcome` empties the list |
| Direct messages: the open conversation, its history and the unread count | Gone for the friend, at once and in every later page. The author still reads it |
| The copy inside a report, and any later report | Unchanged: it is the evidence. The panel says that the message is hidden |
| A held report | Unchanged and still sealed. An owner can hide its message too |
| "Download my data" | The author's file still has the message, as today, with no mark: a mark would give the reporter away. The friend's file never had it |
| Lesson chat (M7 Task 6, not on `main`) | Its lines go in the same `messages` table, so the mark and the report work as they are. Only the live notice to the circle is missing; whoever merges second adds it |
| Duels and group battles | Nothing: no player writes free text there |
| Purge, account deletion and backups | Unchanged: 30 days, or the deletion if sooner; a backup keeps what it had |
| Logs | One fixed text, with no id and no message |

**Out of scope:** an automatic filter, hiding many messages at once, hiding the other lines of the saved conversation, undoing it, editing a message, and a delete button for players. A mistake is not undone in the panel: that is why it asks once more.

### Task 26A: Hide a reported message (server)

**Not visual:** QA only. All the code it needs is on `main`. **Conflict risk:** migration, `protocol.rs`, `room.rs`, `rooms.rs`, `ws.rs` and `docs/legal/`: M8 Task 6 has `room.rs`, `rooms.rs` and `ws.rs` open, and M7 Task 5 comes next in them. The code can start now; it merges after Task 21B, which changes the same policy.

**Merge:** the history keeps a new kind of entry, and the policy lists what the history keeps. So its PR corrects that line, and its merge waits for the owner (see "Legal texts: what changes" below).

**Files:**
- Create migration `NNNN_hidden_messages.sql` (0026 is free today), `docs/adr/066-hiding-a-message.md` (the next free number today) and its line in `docs/adr/README.md`, `crates/server/tests/it/moderation/hiding.rs`.
- Modify `crates/shared/src/{moderation,protocol}.rs`; `crates/server/src/moderation/{reports,holding,routes}.rs`; `crates/server/src/{direct,room,rooms,ws}.rs`; `crates/server/tests/it/{moderation,direct,privacy}.rs`, `crates/server/tests/logs/moderation_logs.rs`.
- Modify the client only as far as it must compile: the arm that ignores the new message in `crates/client/src/world.rs`, and the name of the action in `crates/client/src/moderation/history.rs` and `locales/{en,pt}/panel.ftl`.
- Modify `docs/privacy/records.md` (`messages`, `mod_actions`, and `direct_messages`, a section that is not on `main` yet: PR #660, which is part of Task 21B, adds it, and this task merges after it), `docs/deploy.md` (Rollback, and what a restore brings back), `docs/legal/privacy.{en,pt}.md` and the policy's date in `crates/client/src/ui/legal.rs`.

**Migration, expand-only:** a nullable `hidden_at TIMESTAMPTZ` in `messages` and in `direct_messages`; and `mod_actions.kind`, whose `CHECK` (0017) lists the kinds, accepts `message_hidden` too: the old constraint is dropped and the wider one added in one `ALTER TABLE`. Who hid it is in the history only.

**Behavior:**
- `POST /mod/reports/{id}/hide-message`, with no body, for whoever may see the report. It has the refusals of `/decide` about people: a report the actor may not see is 404, and nobody hides their own message, an owner's, or, as a moderator, another moderator's. It does not ask for the report to be open.
- **Which message** comes from the report, never from the request: `reports.message_id`, with `reports.room` saying which table (`direct` or a room). The two tables count their ids apart, so the id alone could hide someone else's message. The update also checks that the message is from the reported account.
- **A held report:** only an owner, and it needs the key. The place and the marked line are inside the sealed content (`holding.rs`), also when its row in `reports` is gone. Without the key the answer is `no_hold_key`, and nothing changes.
- **Answers:** 204 when it is hidden. A second request is also 204: it changes no date, adds no history entry, and sends the live notice again. `no_message` (409) for a report made from a player's card. `message_gone` (409) when the message was already erased by its period. `account_gone` (409), which the panel already knows, when the reported account was deleted, since its messages went with it.
- **One transaction,** in the panel's lock order: accounts, report, the message, the history. The entry is `ModAction::MessageHidden` (`message_hidden`), with the actor, the target and the report. If the entry fails, nothing is hidden.
- **The live notice,** after the commit: `ServerMsg::MessageHidden { place, msg }`, at the end of the enum, where `place` is `chat` or `direct`. An older client skips it (ADR 020) and shows the line until it reloads.
  - *Room chat:* the directory sends a new `room::Command` to every open room, as `identify_anywhere` reaches them, and each room passes it to every member but the author. No room touches the database (ADR 010), and a room where nobody has the line loses nothing.
  - *Direct message:* a new `Notice` to the friend's connection, and `Watchers::direct_changed` so that the unread count is read again. The author gets nothing.
- **Direct messages read from the table** leave out a hidden message for the recipient, in `direct::page`, `unread` and `mark_read`. The page skips it in the SQL, so it is never one short and `more` stays right.
- A page being read at that very moment may still bring the line once. The next one does not.
- `ReportDetail` gains an optional `message`: `shown`, `hidden` or `gone`; missing for a report without one. A held report has it too.
- `retention.rs`, `privacy.rs`, the word filter's count and the copy a new report makes do not change.
- **Rollback:** an older image ignores the mark, so a hidden direct message shows again to the friend until the way back. Its history leaves out the kind it does not know. A restored backup may be from before the mark: the message is then visible again and is hidden from its report. `docs/deploy.md` says both.

- [ ] **Step 1: Failing tests.**
  - Room: `everyone_but_the_author_loses_the_line` (two players and a guest), `a_player_who_changed_rooms_is_not_disturbed`.
  - Direct: `the_friend_no_longer_reads_it`, `the_author_still_reads_it_and_gets_no_notice`, `a_hidden_message_is_not_unread`, `a_page_is_full_without_it`, `the_same_id_in_the_other_table_is_untouched`.
  - Who: `a_moderator_and_an_owner_may_hide`, `a_player_may_not`, `nobody_hides_their_own`, `a_moderator_does_not_hide_a_moderators`, `an_owners_message_is_refused`.
  - Report: `it_stays_open_and_keeps_its_copy`, `hiding_twice_is_one_entry`, `a_report_from_the_card_has_no_message`, `an_erased_message_is_gone`, `a_failed_entry_hides_nothing`.
  - Held: `an_owner_hides_from_a_held_report`, also with the reporter deleted; `without_the_key_nothing_changes`; `a_moderator_does_not_find_it`.
  - Around it: `a_hidden_message_goes_after_30_days`, `the_export_has_the_text_and_no_mark`, `hiding_leaves_nothing_in_the_logs`, `each_kind_of_action_is_accepted_by_the_table`.
- [ ] **Step 2: Implement.** ADR 066 records the mark instead of a deletion, why the author is left out, the same rule for the export, and that it amends ADR 048 (a new kind in the history) and ADR 059 (its rule for every query that shows messages gains this condition).
- [ ] **Step 3: Commit.** `feat(server): hide a reported message`

**Done when:** the tests pass; QA hid, with `curl` and a moderator's cookie on a local server, one room message in front of a second player and one direct message, by the steps below, and saw in `psql` that both rows and the copy in each report are still there; and the owner merged.

**The direct message, step by step.** The game has no screen for it yet, so QA uses two WebSocket clients in Node with the session cookie of `/auth/dev`, as `tools/dev/chat-bot.mjs` connects. Bob and dora are friends already.
1. Bob sends `send_direct` to dora twice. Dora sends `direct_history`, and both are in the `direct_page`.
2. Dora sends `report_direct` with the `msg` of the second one. Carla, a moderator, finds the report's id in the queue and calls `POST /mod/reports/{id}/hide-message`: 204.
3. Dora's client gets `message_hidden` with `place` `direct` and that `msg`; bob's gets nothing.
4. Dora sends `direct_history` again: only the first one is there. Bob sends it: both are.
5. Dora connects again: `direct_unread` counts one message from bob, not two. For this, she never sent `direct_read`.

**Rust Book:** ch. 6 (an enum for the place), ch. 16 (one message to many rooms), ch. 9.

### Task 26B: "Hide message" in the panel, and the line that goes (client)

**Visual:** QA and Designer. Starts after Task 26A, and after a small reference by the Designer, in the style of `docs/superpowers/specs/assets/m9-moderation/` (`mod.html`): the button beside the marked line, the question, and the two states after. **Conflict risk:** `net.rs`, `world.rs`, `panel.ftl`; not `protocol.rs`.

**Files:** modify `crates/client/src/{net,chat_log,world,moderation,debug}.rs`, `crates/client/src/ui/moderation/{mod,report,sure}.rs`, `crates/client/src/ui/message_menu.rs`, `crates/client/locales/{en,pt}/panel.ftl`, `docs/moderation.md`, `docs/manual-tests/m9-moderation-privacy.md`; if the screen of M5 Task 11 is on `main`, `ui/direct.rs` too.

**Behavior:**
- **In the panel:** the marked line of the "Saved conversation" has "Hide message" while the message is `shown`. It opens the small window that asks once more (`sure.rs`), which says that players stop seeing it, that the report keeps its copy, that the author is not told and that it cannot be undone. After it, the line says "Hidden from players"; if the message was erased, "This message no longer exists". A report from a player's card has none of the three. The panel does not know the author's role, so a refusal because of who they are shows in the window, with the texts "Decide" has for it.
- The button does not decide the report: "Decide" stays as it was. The words are proposals; the Designer sets the final ones in English and Portuguese.
- An error keeps the window open with its text, and pressing again is safe. After an unknown answer, the report is loaded again.
- **For the players:** on `MessageHidden`, the chat list drops the line and its speech bubble goes; the counter of unread lines no longer counts it. An open message menu about that line closes; a report being written about it stays, and can be sent. No text takes the line's place.
- **Direct messages:** the client screen (M5 Task 11) is not on `main` today. Whichever of the two merges second drops the line from the open conversation too.
- Task 26A adds the action's name to "History"; this task only checks it on the screen.

**`docs/moderation.md`, in the same PR, because it quotes buttons:**
- [ ] A row "Hide a reported message" in "Who can do what": ✓ for both, with the limit on moderators' and owners' messages.
- [ ] "A report, step by step": when to hide (personal data, a threat, sexual content, anything about a child), and that it does not replace the decision.
- [ ] "What you should know before you confirm": in place of "No button takes a message away", what the button does and does not do: the author still sees it, somebody may have a copy, and it cannot be undone.
- [ ] "Child safety": the moderator may hide the message, still tells the owner at once and still decides nothing. The owner holds the report first, then hides the message, then stops the contact.
- [ ] "To confirm, by the owner": the item about the missing button goes; one about telling the author stays until question 11 is answered.
- [ ] "How long things are kept": a hidden message has the same 30 days.

**New items of `docs/manual-tests/m9-moderation-privacy.md`** (P84 is the next free number today; the opening lines, "P1 to P83" and "S1 to S15", change too):
- [ ] **P84 Hide it.** Bob writes in the plaza; dora and a guest are there. As carla, open dora's report of the line, press "Hide message" and confirm: with no reload, the line and the bubble go for dora and the guest, and stay for bob, who reads no notice. The report is still open, with its copy and "Hidden from players".
- [ ] **P85 Who may not.** A report from a player's card has no button. With bob as a moderator too, carla is refused in the window and alice is not. For a line of alice's, alice is refused. A refusal leaves the line on every screen.
- [ ] **P86 A direct message.** Dora reports one from bob, and carla hides it. Dora's open conversation loses it, a reload does not bring it back and it is not counted as unread; bob still reads it. If the screen of M5 Task 11 is not there yet, carla hides it with the button, and the rest is read with the two clients of Task 26A's steps 3 to 5.
- [ ] **P87 A held report.** As alice, hold a report and hide its message from "Held reports": it works, and the content is the same. For the refusal, use another held report: open it, restart the server without `LAMBDARIA_HOLD_KEYS`, and with no reload press "Hide message" and confirm. The window says that the key is missing, and `hidden_at` stays empty. Then put the key back.
- [ ] **P88 Nothing was deleted.** In `psql`, the message still has its text, with `hidden_at` filled. Bob's "Download my data" has the text and nothing about hiding. "History" has one line, also after two people hid the same message.
- [ ] **P89 Already gone, and no connection.** Delete the message in `psql` and open the report: "This message no longer exists". With the server stopped, confirming shows the error and keeps the window.
- [ ] **P90 Small screens and the keyboard.** P84 at 390x844, 360x800 and 320 wide, in PT and EN, in Light and Night. Tab reaches the button; the window gives the focus back.
- [ ] **S16, on staging.** The moderator reports a line of the player and hides it: a guest in the room no longer sees it, and the player still does.

- [ ] **Step 1: Failing tests:** `a_hidden_line_leaves_the_list_and_the_bubble`, `it_is_not_counted_as_unread`, `an_unknown_line_changes_nothing`, `the_button_follows_the_state_of_the_message`, `it_asks_once_more`, `hiding_keeps_the_report_open`.
- [ ] **Step 2: Implement,** with the debug pages for the reference's states.
- [ ] **Step 3: Commit.** `feat(client): hide a message from the panel`

**Done when:** the tests pass, QA ran P84 to P90, and QA and the Designer approved the same head. S16 is part of Task 25.

**Rust Book:** ch. 6 (`match` on the state of the message), ch. 8 (removing from a collection).

### Legal texts: what changes

A list for the owner, with no final text. The owner approves the words and merges.

| Text, in PT and EN | What it would have to say | With |
|---|---|---|
| Policy, "Moderation history" | Hiding a message is one of the actions recorded | Task 26A, required |
| Policy, "Chat messages" and "Direct messages" | Moderation can hide a reported message from the other players, and it is kept until the same date | Task 26A, recommended |
| Terms, "Breaking the rules" | A message can be hidden | The next change of the terms that has its own reason. It raises `TERMS_VERSION`, and everybody has to accept again, so it is not worth a round alone |

No task waits for the line of the terms.

---

## Last: staging

### Task 25: M9 on staging and the full checklist (docs)

**Visual:** the Designer walks the screens once more. Starts after every task above (without 22 to 24 if that slice is cut).

**Files:** complete `docs/manual-tests/m9-moderation-privacy.md`; update the roadmap, `README.md` and `CHANGELOG.md`.

**Checklist, on `staging.lambdaria.dev`, with invited test accounts, in PT and EN, desktop and phone:**
- [ ] A player and a guest see no "Moderation" and are refused by its routes.
- [ ] The owner appoints a moderator, who sees the panel; removed, they are refused on the next click.
- [ ] A report of a message and one of a player show the right category, context and note.
- [ ] A 1-hour mute reaches an open chat at once, holds in a second tab, after a reload and after a server restart, and ends by itself.
- [ ] A ban closes an open game, shows why and until when, and allows export, deletion, one appeal and guest play.
- [ ] Two moderators open one report: one decision, one clear message.
- [ ] The owner lifts a ban through an appeal, and the player returns with their progress.
- [ ] A name reset shows to a second player in the room without a reload.
- [ ] The reporter reads the outcome, and nothing the reported player can read names the reporter.
- [ ] A banned test account is deleted and the same GitHub account cannot sign up; after the lift, it can.
- [ ] The export of the sanctioned player has the sanction, no moderator and no reporter. After a deletion, `rows_naming` finds nothing.
- [ ] New terms are asked once, and accepting returns the account.
- [ ] A question report reaches the panel, with no answer in any response.
- [ ] A message hidden from its report goes from a second player's and a guest's open chat, stays for its author, and stays in the report (S16).
- [ ] The policy and the terms open at 360 px, in both languages, with no blank to fill.
- [ ] Server logs of the session: no name, id, login or text.
- [ ] The M2 checklist still passes.
- [ ] **Rollback rehearsal, local:** the image from before M9 starts on the new schema and plays. While it runs, mutes and bans are **not** enforced and hidden direct messages show again, and the runbook says so.

- [ ] **Commit.** `docs: M9 staging check`

**Done when:** QA and the Designer signed the list, and the Tech Lead sent the owner the summary, with question 8, for M10.

---

## Order and parallel work

- **Start:** 1. Task 2 comes after the M4.6 reference; the server line does not wait for it.
- **Server line:** 3 → 4 → 5 → 6 → 7A. Then 8, 13 and 17 are independent of each other; 18 follows 13 and 17. 7B comes after 21A.
- **Client line:** 9 (after 2 and 4) and 10 (after 2 and 6) → 11 (after 7A and 9) → 12 → 14 → 15 → 16.
- **Privacy line:** 17 → 18 → 20; 19 after 10; 21A right after 8 and before 7B; 14 merges after 7B, which brings the appeals line; 21B at the end, after 20. The owner merges 7B, 18, 21A and 21B.
- **Can be cut:** 22 → 23 → 24. Task 22 may start as soon as 7A is merged; Task 23 also needs 18 (the retention job).
- **Hiding a message:** 26A (merges after 21B) → 26B. Neither can be cut. The owner merges 26A.
- **Last:** 25, after 26B in spite of its number.
- With one Dev, the order is the numbers, except that 17 moves up while a visual PR waits for its review. If the Task 2 reference is late, the server line fills the time up to Task 8, then 13, 17 and 18.
- **With M5:** nothing in M9 needs M5. Both change the profile, the account menu and `protocol.rs`; see the table in Global Constraints. For M5's direct messages, see "Room for direct messages": whichever merges second adds the missing line.

## Room for direct messages

M5's draft proposes direct messages between friends, reportable with a copy of that conversation only, kept 30 days, with the sent ones in the export. It is not approved. Every M9 task passes without it, and these choices keep it cheap to add in either order:

| Where | What M9 leaves ready | What M5 adds, if approved |
|---|---|---|
| Panel (Tasks 3, 7, 11) | A report says where it happened as a `ReportPlace`: a room, or `Other`, shown by a generic label. The panel reads only the report's own copy of the context, never the live message table. | A `Direct` place, its label, and the copy when the report is made |
| Mute (Task 5) | One condition, `sanctions::MAY_WRITE_SQL`, that a message insert uses | The same condition in its own insert |
| Ban (Task 6) | `signed_in` and the seat close every account feature | Nothing |
| Retention (Task 18) | A list of rules, one line per table | One line, 30 days |
| Export and deletion (Task 17) | Nothing new; ADR 028's rule for a new table applies | Its own rows, sent messages only |
| Policy (Tasks 21A and 21B) | A list with one line per thing we keep, and only room chat is in it | One line, merged by the owner |

The policy says nothing about direct messages until they exist.

## Legal points: working notes

Notes for whoever plans question 8 and M10. They are not part of the policy or the terms, which cite no law and promise no compliance, and no task copies them there. We are not lawyers. The ECA Digital, the Marco Civil article, the DSA articles and the main GDPR and LGPD articles were read on 2026-12-22; the ANPD resolutions come from search results, and the articles on legal bases and transfers are cited by number only. None of these points is settled.

| Point | Source | What M9 does meanwhile |
|---|---|---|
| Is a 16+ learning game "of probable access" by teenagers, so that the ECA Digital applies? | Lei 15.211/2025, Art. 1 | Acts as if the reporting parts apply |
| Parental consent for chat, and guardian-linked accounts "de até 16 anos" | Same, Arts. 21 and 24 | Not built; question 8, still open |
| Is a declared age enough? Art. 9 bans it for content unfit for minors, which we do not have | Same, Art. 9 | Keeps the 16+ declaration |
| Reporting apparent child abuse to the authorities: channel, form and what to keep | Same, Arts. 27 and 28; Decreto 12.880/2026, Arts. 36, 37 and 39; Portaria MJSP 1.312/2026 (read 2026-12-28) | Hold button and handbook, which lists what the owner has to confirm |
| Taking content away from players and keeping the evidence; telling its author, with an appeal | Lei 15.211/2025, Arts. 27, 29 and 30; Portaria MJSP 1.312/2026, Art. 23 (read 2026-12-28) | Task 26 hides the message and deletes nothing early; the author is not told (question 11) |
| Complaint channel, answer to the reporter, review of penalties, transparency numbers | Lei 14.852/2024, Art. 16, through ECA Digital Art. 21 | First three built; numbers not published |
| Does the EU's DSA reach a free hobby game, and does the small-enterprise exemption help? It covers Art. 20, not Arts. 11 to 18 | Regulation (EU) 2022/2065, Arts. 11–19 | Follows the idea of Art. 16 (notices) and Art. 17 (reasons given to the player) |
| Representatives in the EU and in Brazil | GDPR Art. 27; DSA Art. 13; ECA Digital Art. 40 | None named |
| Data protection officer, or the small-agent exemption with a contact channel | LGPD Art. 41; Resolução CD/ANPD 2/2022 | Contact address (question 1) |
| Identity of the controller in the policy | GDPR Art. 13(1)(a); LGPD Art. 9 III and IV | Names the project and its contact, not a person |
| Must we keep access records for 6 months? The text speaks of companies acting for profit | Marco Civil, Art. 15 | Keeps no IP records |
| Legal basis for the ban mark and for evidence kept after a deletion | GDPR Arts. 6(1)(f) and 17; LGPD Arts. 7 and 16 | Short and dated |
| International transfers, for a server in Brazil and providers elsewhere | GDPR Arts. 44–49; LGPD Arts. 33–36 | Nothing yet |

## Choices made where the spec is silent

Each is the simplest and easiest to undo; the owner may change any.

1. **Every sanction needs a report.** There is no "ban this name" box. It keeps the reason and the context together, and the panel needs no player search.
2. **No private notes about players.** The only free text a moderator writes is the message the player reads, so nothing about a person is hidden from their export.
3. **Moderators see the reporter's name,** to notice false reports in series. The reported player never does.
4. **A deleted reporter takes the report with them,** as ADR 028 already decided.
5. **Sanctions are not announced** in the room or shown on the player card.
6. **The panel polls once a minute** while open. No push and no e-mail: the owner looks at the queue. If reports pile up unseen, an alert is a later task.
7. **The word filter stays as it is.** Longer lists are ordinary PRs; masking links or phone numbers would need its own decision.
8. **No public transparency report** in version 1; the history allows one later.
9. **A hidden message leaves no gap or notice** for the players who lose it (Task 26).
10. **A rollback to a pre-M9 image does not enforce sanctions.** Ops rolls forward when one is active.
