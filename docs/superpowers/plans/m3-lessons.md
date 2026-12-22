# M3 · Lessons Implementation Plan

> **Status:** Approved by the owner on 2026-12-07, including the Tech Lead's recommendation for each of the 8 "Open questions for the owner" as written. Task 21 done by the owner on 2026-12-07 (read-only deploy key `staging-vm` on lambdaria-quiz).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev and Designer bots; the QA bot validates function, and the Designer bot reviews every PR that changes anything visible (spec section 15).

**Goal:** the 128 masters converted in C0 become playable. On deploy, an import step reads `content/` (public) and `lambdaria-quiz` (private), validates them and writes them into PostgreSQL with a version. Players open a lesson catalog, talk to a master, and study chapter by chapter in the pixel-art IDE: idea and example files with notes, side panels and a "Run" terminal; traps ("find the line"), incidents and the chapter questions, all judged by the server. Finishing a master puts its techniques in the backpack. Masters come back for spaced reviews. Each island's bosses can be fought alone; beating them opens the next island. Signed-in players keep their progress in the database; guests play the first island of each track and keep server-signed receipts in the browser, which move to the account on login. Everything is in PT and EN. Everything M1, M1.6 and M2 delivered keeps working on staging.

**Architecture:**
- **`shared`** (stays pure):
  - more content ids: `BossId`, `TechniqueId` (moved from `lambdaria-content`), `SlotId`, `IslandRef`;
  - **lesson views**: the JSON shapes the client reads for the catalog and a master's lesson. They hold only public lesson data. No type in `shared` has a field for an answer key, a bug line, a right technique or a `why` before answering;
  - the study protocol: the messages for chapters, traps, incidents, questions, reviews and the boss, added to `ClientMsg` and `ServerMsg` (protocol version stays 2);
  - pure rules that the client may also use to draw locks: which islands are open, which bosses are available, when a master is done (`progress.rs`), the review ladder (`review.rs`), and the solo battle state machine (`battle.rs`). The battle machine never sees an answer: the server tells it "right" or "wrong".
- **`content`** (`lambdaria-content`): gains `view.rs`, which turns a parsed master into the `shared` lesson view, and `bundle.rs`, which builds everything the importer writes (public views per language, plus the private assessment) after running the same checks as `check` and `check-quiz`.
- **`server`:**
  - depends on `lambdaria-content` (ADR 013 planned this; the client never does);
  - `lambdaria-server import --content <dir> [--quiz <dir>]`, a one-shot subcommand that writes a new content version in one transaction and marks it active only if every check passes;
  - an in-memory `Catalog` of the active version, loaded at startup, behind an `Arc`;
  - public HTTP routes for the catalog, a master's lesson and the techniques, cacheable by version;
  - a study session per connection (solo; rooms are not involved, ADR 010 unchanged), judging every answer from the private assessment;
  - progress, unlocking, reviews and boss victories in PostgreSQL for accounts; HMAC-signed receipts for guests.
- **`client`:**
  - an HTTP layer for the content routes; Leptos screens for the catalog, the master dialogue, the IDE, the backpack and reviews, and the battle screen; a small canvas for the boss figure;
  - a thin storage layer (localStorage) for guest receipts (spec 12.1).
- **Deploy:** the server image carries `content/` at `/content`. The private quiz is never in the image (the image is public on GHCR): the VM keeps a read-only clone of `lambdaria-quiz`, fetched with a deploy key that the VM generates and the owner authorizes once. The deploy runs the import before it restarts the server.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections 3 (anti-goals "unfair" and "can be cheated"), 6.4 (clicking a master opens the lesson), 6.5 (IDE, techniques and backpack, dialogue, spaced review, coffee, "Open in Atlas"), 6.6 (order, unlocking, bosses alone, guests), 7.1 (code variants per track, neutral and language-bound chapters), 7.2 (progress per master, core shared across tracks), 7.3 (two repositories, import into PostgreSQL, answers stay on the server), 8.1 (guests' progress moves to the account), 9 (new-account wait "1 completed lesson", the server decides, privacy), 10 (PT and EN, Fluent), 11 (style frozen until M3 is live; bosses), 12.1–12.4 and 13 (M3 row). ADRs 002, 003, 004, 010, 012, 013, 014, 015, 017, 020, 022, 023, 024, 025, 026 and 028.

**Visual references:**
- **Existing and approved:** `docs/superpowers/specs/assets/top-down-village.html` (the world look, characters, the master's gold name tag and "!"), the M2 references `m2-accounts-chat-ui/` and `m2-accounts-extra/` (HUD, panels, toasts, the account menu), and the M1.6 references.
- **Missing, drawn first by the Designer:** the catalog, master dialogue and IDE (Task 1), the backpack, reviews and progress notices (Task 2), and the battle screen with its boss figures (Task 3). Drafts go to `~/OpenBot/Shared/lambdaria-design/briefs/<slug>/`. Once approved, a reference is committed to `docs/superpowers/specs/assets/` (HTML) and `docs/images/m3/` (PNG) in the first code PR that uses it, and that PR cites it.
- **Behavioral reference only (read-only, nothing copied):** the Atlas RPG engine in `~/Desktop/Projetos/Pessoal/Atlas/atlas/assets/rpg/` (`ide.js`, `motor.js`, `batalha.js`) and `atlas/assets/progress.js` (review ladder). The look is Lambdaria's own (spec 11).

## What the Atlas does (survey of 2026-12-06, behavior only)

These are the rules M3 carries over unless a task says otherwise. Numbers come from the Atlas source.

- **A master** is talked to; the first time, the NPC says its `hello` lines and how many chapters there are. Chapters run in order; after each one the player may go on or stop ("Continue now" / "Later"). Progress is the number of chapters done.
- **A chapter** is a list of IDE steps: each IDE file in order, then `quiz.sh` with the chapter's questions, one at a time.
  - An **idea** file (`md`) is shown as text in the editor, line-styled (headings, bold, inline code), typed out line by line; a tap skips the typing.
  - An **example** has a "Run" button that types the recorded `output` into the terminal, then "process exited with code 0".
  - A **trap** asks for the line with the bug (or the bad practice, or the security flaw, from its `nature`): a wrong line flashes and shows the `hint`; the right one shows the `why`. The player must find it to go on.
  - An **incident** shows a log, then a choice question: a wrong option shows the `hint`, the right one the `why`.
  - **Questions:** `choice` (options), `bug` (click a line of code), `complete` (options that fill a blank in code). A wrong answer shows the `why` and asks the same question again with the options reshuffled. The chapter ends when every question was answered right.
- **The extra chapter** (`extra = true`) does not count for finishing the master and is not used by reviews; it is offered after the last required chapter and can be taken later from the chapter list.
- **Finishing a master** (every required chapter) gives its techniques, says its `after` line, and schedules the first review.
- **Spaced review:** a fixed ladder of 3, 7, 30 and 90 days (it stays at 90). A review is 3 questions drawn from different required chapters. Zero errors moves one step up; any error moves one step down, flags "needs review" and makes it due the next day. A due master shows a blue "?" and appears in a "Reviews" list.
- **Boss:** the player has 100 health and 2 coffees (each +50 health, up to 100, without using the turn). The boss's life is the number of phase 1 attacks plus phase 2 items. Phase 1: each attack card (`stack`, `log` or `ticket`) asks "Which technique solves it?" with up to 8 buttons: the player's techniques plus the right one, shuffled. Phase 2: the boss's questions (`choice`, `bug`; Atlas `codigo` is a choice with code). A right answer takes one life from the boss; a wrong one costs 25 health, shows the right answer and the `why`, and puts the item back at the end of its queue. Health at 0 is a defeat; no items left is a victory.
- **Unlocking:** each region opens the next ones when its final boss falls. A boss requires its masters (and, for some, a middle boss).

## Global Constraints

- **Starts after M2 and M1.6** (M1.6 Task 10 merged as `03dc9eb`). Everything below builds on the top-down client and the M2 accounts, database and deploy.
- **Carried over from M0–M2 and C0:**
  - the `shared` purity rule (no `tokio`, `sqlx`, `axum`, `web-sys`, `js-sys`, `leptos`; CI's purity check);
  - English in the repository; PT text only in content and in `pt` Fluent files;
  - teaching comments `// Book ch. N (topic): ...`;
  - no hardcoded visible text: UI strings are Fluent keys in `crates/client/locales/{pt,en}/main.ftl`; lesson, technique, boss and question text comes from the content, in the player's language;
  - no secrets or personal data in code, logs, CI output, commits or PRs;
  - the Co-Authored-By trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and no AI attribution in titles, bodies or comments;
  - protocol v2, additive only (ADR 020's rule). If a task finds it needs an incompatible change, it stops and asks the Tech Lead.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (with `DATABASE_URL`, as in CI), `trunk build --release` and `ci`, including the content check.
  - Tasks that change the deploy also need the staging deploy green.
  - **Visual tasks** (marked "Visual" below) also need **"Designer approved the PR head"**, on the same SHA as QA's approval. The PR carries screenshots (desktop 1000×800, phones 360×800 and 375×667, PT and EN) next to the matching shots of the reference.
  - Designer tasks are done when the reference is approved (by the owner, or provisionally by the Tech Lead while night mode lasts).
  - **Owner action** tasks are done when the owner confirms each step; the bots only see names, never values.
- **Answers never reach the client before the player answers (ADR 004, spec 7.3).** This is the milestone's first rule:
  - the HTTP content routes serve only lesson data (the public half); nothing from `lambdaria-quiz` is in them;
  - question, trap and incident text reaches the client one item at a time, inside a study session, when the player gets to it; never in bulk;
  - an answer index, a bug line, a right technique or a `why` is sent only in the result of the player's own answer;
  - `cargo tree -p lambdaria-client | grep lambdaria-content` prints nothing (ADR 013), and no type in `shared` has a field for a key.
- **The public repository and its CI never see the quiz (ADR 004, ADR 015):**
  - test fixtures are synthetic: reuse `crates/content/tests/fixtures/` (or copies of them); no real question in any test, log or screenshot that is committed;
  - public CI gets no token for `lambdaria-quiz`;
  - the import and the server log ids, counts and digests only, never question, option, hint or `why` text. Deploy logs are public.
- **The server is the judge.** Chapter order, island locks, the guest limit, boss requirements, health, coffees and every right or wrong are decided on the server, whatever the client shows. The client's use of `shared::progress` is only for drawing locks.
- **Database migrations are expand-only, except Task 22,** which drops the two columns ADR 026 deprecated, after Task 4 has run on staging for at least one deploy. The migrator keeps `set_ignore_missing(true)`. Rollback limits are written in `docs/deploy.md` (Task 8 and Task 22).
- **Budget:** nothing new costs money. The quiz clone uses a free GitHub deploy key; the content lives in the existing PostgreSQL; the content routes go through the existing Cloudflare proxy. No new service.
- **New dependencies** are justified in their PR (spec 16). Expected: none in `shared` and `client`; the server gains `lambdaria-content` (a workspace crate). HMAC is written over the existing `sha2` (about 20 lines, tested with the RFC 4231 vectors) instead of adding `hmac`. If a client task wants a crate (a syntax highlighter, a Markdown parser), it asks first: the IDE's highlighting and line styling are small hand-written tokenizers.
- **Size ceiling:** the release `.wasm` was **457,218 B gzip** at the start of M3. Its ceiling is **1,048,576 B (1 MB) gzip**, for M3 and every later milestone (decided by the owner 2026-12-07, ADR 037; it replaces the earlier M3 budget of 525,800 B). It is a ceiling, not a target. It is measured as CI's "Report .wasm size" step does (`gzip -9c dist/*.wasm | wc -c` after `trunk build --release`), and every client PR states the number; the client does not grow without a reason, and a big jump is explained in the PR. A PR that would cross the ceiling explains why and what it tried, and waits for the Tech Lead.
- **ADRs in the same PR as the decision.** M3 adds:
  - 029, content import and the runtime content store (Task 6);
  - 030, the study protocol: server-judged lessons, what is sent when (Task 10);
  - 031, progress, unlocking, spaced review and guest receipts (Task 9; Tasks 11 and 12 add to it);
  - 033, solo boss battle rules (Task 14).
  
  Tasks 13 and 22 add dated notes to ADRs 025 and 026; Task 9 adds one to ADR 028.

## Review Focus

1. **No answer leaks.**
   - The catalog, master and techniques routes, for every master of the fixtures and of the real tree (QA, locally), contain none of the quiz files' strings (QA greps the responses for `why`, `hint`, option texts and trap code from the local `lambdaria-quiz` checkout).
   - A WebSocket capture of a full chapter shows each question's text only when it is asked, and its key only in the result of an answer.
   - The boss's right technique appears only in the result of the attack it belongs to.
   - `cargo tree -p lambdaria-client | grep lambdaria-content` is empty.
2. **The server is the judge.** Each of these is refused with the right reason and changes nothing: an answer to a question that was not asked; a chapter started out of order; a master on a locked island; a guest beyond the first island of a track; a boss whose masters are not done; a third coffee; a forged or expired guest receipt; a flood of answers (rate limit, then 1008).
3. **Import safety.** A failing check leaves the previous version active and fails the deploy before the server restarts. Importing the same trees twice creates no new version. The log carries counts and digests only.
4. **Progress and unlocking.** Finishing the required chapters of a master gives its techniques once; beating every boss of an island opens the next one in that track; the core and each track unlock on their own; the extra chapter is optional.
5. **Spaced review.** The ladder of 3, 7, 30 and 90 days, with a paused clock in tests; a review with any error steps down and is due the next day.
6. **Guests.** A guest plays the first island of the core and of the Java track, keeps receipts in the browser, and on login the receipts become the account's progress. Receipts from another server key or older than 30 days are ignored.
7. **Privacy.** `GET /me/export` includes the progress, reviews and boss victories; deleting the account deletes them.
8. **Visual fidelity (Designer).** Catalog, dialogue, IDE (every file role and question type), backpack, reviews and the battle screen match the references of Tasks 1–3, desktop and phone, PT and EN.
9. **Nothing that works breaks.** The M1, M1.6 and M2 checklists (`docs/manual-tests/m1-presence.md`, `m1-6-top-down.md`, `m2-accounts-chat.md` parts A and B) still pass; the release `.wasm` stays within the ceiling (ADR 037).

---

### Task 1: Lesson catalog, master dialogue and the IDE (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m3-lessons-ide/` (an HTML prototype drawn by code with synthetic text, PNG shots, and a table of new Fluent keys in pt and en).

**Behavior:**
- **Entry point:** a "Lessons" button on the HUD, next to the M2 account menu, that opens the catalog over the darkened world (phone: full-screen sheet).
- **Catalog:** tracks as tabs (core first, then the player's track, then the others with content); islands in order with name, intro, state (open, locked with "beat \<boss> to open", cleared) and their bosses (available, locked with what is missing, beaten); each island's masters with title, NPC name, chapters done of total, "done", "review due" (blue "?"), and the extra chapter state. Guests see the islands they may play and a "Sign in to play this island" state for the others.
- **Master dialogue:** a dialogue box with the NPC's name (gold, as the master's name tag in spec 11), the NPC drawn small with its `npc_look` colors, the `hello` lines with "next"; then the chapter list ("1. …", "Extra: …", "Later"); the "Chapter k of n done, next is …" prompt with "Continue now" / "Later"; the `after` line when done; the "Open in Atlas" link when the master has one.
- **The IDE** (spec 6.5: explorer, tabs, terminal and "Run", in Lambdaria's own pixel look, not the Atlas's):
  - header: "Chapter k/n: title" or "Extra: title", and the chapter summary bullets;
  - explorer with the chapter's files in order and `quiz.sh` last; each file's state (done, current, locked);
  - editor with line numbers and syntax colors for `java`, `kotlin`, `sql`, `bash`, `yaml`, `json`, `log`, `text`, and line styling for `md` (headings, bold, inline code, lists); the typing effect and "tap to skip";
  - the notes panel (a line's note when its line is clicked, and the first note shown by default) and side panels of every kind: `text`, `list`, `flow` (including parallel steps), `table`, `bars`;
  - terminal: the run command, the recorded output typed out, "process exited with code 0";
  - **trap:** "find the line with the bug / the bad practice / the security flaw", a wrong line flashing with the hint in the terminal, the right line marked with the `why`;
  - **incident:** the log with its notes, then the question with options, hint on wrong, `why` on right;
  - **`quiz.sh`:** "question i of n", `choice`, `bug` (click a line), `complete` (the blank in the code, filled after a right answer), the `why` after an answer, the same question again after a wrong one;
  - "Next" (locked until the step is done), "Close";
  - **code variant notice** (spec 7.1): "Shown in Java; the \<track> version is coming";
  - "Assessment unavailable right now" (lessons without the quiz, Task 8), and "connection lost" while a question is open.
- **Phone:** the IDE at 360×800 and 375×667: editor first; explorer, notes and terminal as toggles, as the Atlas narrow mode does, without copying its look.
- Lambdaria's own look, consistent with spec 11 and the approved M2 panels; authorship rule as in M1.6.
- The Designer's own list of defects.

- [ ] **Step 1: Draw the screens, the shots and the key table.**
- [ ] **Step 2: The Tech Lead takes it to the owner (or approves provisionally in night mode); revise until approved.**

**Done when:** the reference is approved and its folder holds the HTML, the shots and the key table.

**Rust Book:** none (design).

### Task 2: Backpack, reviews and progress notices (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m3-backpack-review/`.

**Behavior:**
- **Backpack** (HUD button): techniques grouped by island, each with name and description; empty state; count.
- **Reviews:** a HUD badge with the number of masters due; a "Reviews" tab in the backpack listing them (master, island, how late); the review run inside the IDE (3 questions, no files), and its two endings ("You remembered everything; next review in N days" / "Some things slipped; pick a chapter to review").
- **Notices** (M2 toast style): chapter done, master done with the techniques gained, extra chapter offered, island opened, boss beaten, "You are a guest: your progress stays in this browser; sign in to keep it", "Progress from this browser moved to your account".
- **New-account chat wait** text with the lesson half (spec 9: 24 h and 1 completed lesson), as variants of the M2 `chat-new-account` key: hours left, lesson missing, both.
- Desktop and phone, PT and EN, the Designer's list of defects.

- [ ] **Step 1: Draw the screens, the shots and the key table.**
- [ ] **Step 2: The Tech Lead takes it to the owner (or approves provisionally); revise until approved.**

**Done when:** the reference is approved.

**Rust Book:** none (design).

### Task 3: The solo boss battle (Designer)

**Owner:** Designer. **Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m3-boss-battle/`.

**Behavior:**
- **Battle screen** (opened from the catalog in M3; the arena interior comes with M4): the boss figure on a small canvas, its name and life bar with the phase; the player's health (0–100) and the two coffees; the text box.
- **Phase 1:** the three attack card formats (`stack`: exception and `at` lines; `log`: timestamps, ERROR and WARN lines; `ticket`: incident header), "Which technique solves it?", up to 8 technique buttons, the coffee button.
- **Phase 2:** `choice` with options; `bug` with code and a clickable line; a choice whose options are code.
- **Results:** right (boss hit, the `why`), wrong (−25, the right answer marked, the `why`, "this one will come back"), coffee (+50, "did not use the turn"), the boss's lines (`start`, `phase2`, `defeat`, `victory`, `locked`), victory and defeat endings with "Fight again" / "Back".
- **Boss figures** (spec 11: large figures built from the same shapes, each from its topic): one figure grammar (sizes, outline, palette per island), drawn for the three bosses of the islands guests can play: `harbor-timeout` (core · Networking), `jvm-golem` (the Heap Golem) and `jvm-null-pointer` (the hollow NullPointer); and one **generic figure** that takes the island palette and the boss's name, used by the other 14 bosses until their figures are drawn (open question 6).
- Desktop and phone, PT and EN, authorship rule, the Designer's list of defects.

- [ ] **Step 1: Draw the screen, the figures and the key table.**
- [ ] **Step 2: The Tech Lead takes it to the owner (or approves provisionally); revise until approved.**

**Done when:** the reference is approved.

**Rust Book:** none (design).

### Task 4: Stop using the deprecated GitHub columns (server)

**Not visual:** QA only. Carried into M3 by the roadmap (ADR 026).

**Files:**
- Create `crates/server/migrations/0009_github_columns_nullable.sql`; modify `crates/server/src/auth/mod.rs`; tests in `crates/server/tests/it/auth.rs` and `db.rs`.

**Behavior:**
- Migration `0009`: `accounts.github_id` and `accounts.github_login` lose `NOT NULL` (the unique index stays). This is still expand-only: the previous server keeps writing them.
- The server no longer reads or writes either column. Accounts are found and created through `auth_identities` only; the legacy path for accounts without an identity row goes (migration `0004` copied every account). The `/me` login comes from the identity.
- Task 22 drops the columns once this has been deployed.

- [ ] **Step 1: Failing tests.** `new_account_has_no_github_columns` (a first login leaves both columns NULL), `login_uses_identity_only`, `old_binary_still_logs_in_after_0009` (an account made by the previous code path still signs in).
- [ ] **Step 2: Implement.** `git grep -n 'github_id\|github_login' crates/server/src` shows only comments and the migration files.
- [ ] **Step 3: Commit.** `refactor(server): stop using the deprecated GitHub columns`

**Done when:** the tests pass, the staging deploy is green, and the owner's staging login (or QA's dev-login run locally) still works.

**Rust Book:** ch. 9 (`?` in the login transaction), ch. 11 (tests that pin a migration's behavior).

### Task 5: Lesson views in `shared` and the view builder (`shared`, `content`)

**Not visual:** QA only.

**Files:**
- Create `crates/shared/src/lesson.rs` (views), add ids to `crates/shared/src/content.rs` (`BossId`, `TechniqueId`, `SlotId`, `IslandRef`); move `TechniqueId` out of `crates/content/src/quiz.rs` (re-export it there).
- Create `crates/content/src/view.rs`; tests in `crates/content/tests/it/view.rs`.

**Interfaces (`shared::lesson`, all `Serialize + Deserialize`):**
- `Outline { version: u32, tracks: Vec<TrackOutline> }`; `TrackOutline { track, name, islands: Vec<IslandOutline> }`; `IslandOutline { island: IslandRef, order, name, intro, masters: Vec<MasterOutline>, bosses: Vec<BossOutline> }`; `MasterOutline { id, title, npc, required_chapters: u8, has_extra: bool, techniques: Vec<TechniqueId> }`; `BossOutline { id, name, requires: Vec<MasterId>, requires_bosses: Vec<BossId> }`. The boss `name` is the only boss text in the outline (it is not an answer).
- `LessonView { master, title, npc, npc_look, hello, after, atlas_url: Option<String>, techniques: Vec<TechniqueView>, chapters: Vec<ChapterView> }`; `ChapterView { index, title, summary, extra, files: Vec<FileView> }`; `FileView { name, role: FileRoleView, lang, command, variants: Vec<CodeVariant>, panels: Vec<PanelView>, slot: Option<SlotId> }`; `CodeVariant { track: Option<Track>, lang, code, output, notes: BTreeMap<u16, String> }`. Trap and incident files have `slot` and no variants.
- `TechniqueView { id, name, desc }`.

**Behavior:**
- `view::lesson(master, lang, atlas_base: Option<&str>) -> LessonView` and `view::outline(tree, quiz_bosses_texts, lang) -> Outline`: plain conversions; `atlas_url` is `atlas_base + atlas_page` only when both exist (spec 6.5).
- A leak test: build the views of every fixture master in both languages, serialize them to JSON, and assert that no string from the fixture quiz files (`q`, `options`, `why`, `hint`, trap code, incident logs) and none of the assessment keys of ADR 014 appear.

- [ ] **Step 1: Failing tests.** `lesson_view_round_trips_json`, `trap_file_has_slot_and_no_code`, `atlas_url_only_with_base_and_page`, `outline_orders_islands_and_masters`, `required_chapters_excludes_extra`, `views_contain_no_quiz_text` (fixtures), `views_contain_no_assessment_keys`, `technique_id_moved_without_behavior_change`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(content): lesson views in shared and the view builder`

**Done when:** the tests pass; CI's purity check still passes; `cargo tree -p lambdaria-client | grep lambdaria-content` is empty; `cargo run -p lambdaria-content -- check content` is unchanged.

**Rust Book:** ch. 5 (structs as wire shapes), ch. 6 (`FileRoleView`), ch. 8 (`BTreeMap` for notes), ch. 13 (iterators over the tree).

### Task 6: The importer and the content store (content, server)

**Not visual:** QA only.

**Files:**
- Create `crates/content/src/bundle.rs`; modify `crates/server/Cargo.toml` (depends on `lambdaria-content`), `crates/server/src/main.rs` (subcommand), create `crates/server/src/content/mod.rs`, `content/import.rs`, `content/store.rs`; migration `0010_content_store.sql`; tests in `crates/server/tests/logs/import.rs`.
- Create `docs/adr/029-content-import-and-store.md`; update `docs/adr/README.md` and the Consequences of `003` (the importer exists now).

**Interfaces:**
- `bundle::build(content: &Path, quiz: Option<&Path>, atlas_base) -> Result<Bundle, Vec<ContentError>>`: loads both trees, runs the checks of `check` and, when the quiz is given, `check-quiz` (with the baselines), and returns the views per language plus the private `Assessment` (questions, traps, incidents and bosses with their keys and texts), and a digest (SHA-256) of each tree.
- `lambdaria-server import --content <dir> [--quiz <dir>]`: connects with `DATABASE_URL`, runs the migrations, builds the bundle, and imports it. Arguments parsed by hand, as `lambdaria-content` does.
- Migration `0010`: `content_versions` (id, `content_digest`, `quiz_digest` nullable, `has_quiz`, `imported_at`, `active` with a partial unique index so at most one row is active); `content_lessons` (version, master id, lang, track, island, view as JSONB); `content_outline` (version, lang, JSONB); `content_assessment` (version, master id or boss id, JSONB, never served); all with `ON DELETE CASCADE` from the version.
- `ContentStore::load_active(&PgPool) -> Option<Arc<Catalog>>`: the server loads the active version at startup; `Catalog` keeps the serialized views (bytes, ready for HTTP) and the assessment in memory.

**Behavior:**
- **One transaction:** insert the version and its rows, mark it active, unmark the previous one, delete versions older than the previous one (two are kept, for a rollback). Any error rolls everything back; the active version does not change.
- **Idempotent:** if the digests equal the active version's, nothing is written and the command says so.
- **Without the quiz** (no `--quiz`, or an empty directory) the import writes lessons only (`has_quiz = false`); study sessions then answer "assessment unavailable" (Task 10).
- **Logs:** version id, counts (masters, chapters, questions, traps, incidents, bosses per language) and the two digests. Errors name file paths, lines and ids, never text (the content crate already avoids echoing values, ADR 015).
- **Without `DATABASE_URL`** the server starts as before with lessons off; `/health` adds `"content": "ok" | "lessons-only" | "off"` and the active version id.
- **ADR 029:** content in the image, quiz from the VM (Task 8), import before restart, two versions kept, the in-memory catalog, why JSONB documents (the lesson shape belongs to `shared`, the database stores it whole; queries never look inside), the rule "master, slot, question and boss ids are never renamed or reused" (progress points at them).

- [ ] **Step 1: Failing tests** (fixtures, `#[sqlx::test]`). `import_writes_active_version`, `second_import_of_same_trees_is_a_no_op`, `failed_check_keeps_previous_version` (a broken fixture copy), `only_two_versions_kept`, `import_without_quiz_is_lessons_only`, `catalog_loads_active_version`, `health_reports_content_state`, `import_log_has_no_quiz_text` (captured tracing output against the fixture strings), `bundle_digest_is_stable`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): content importer and the runtime content store`

**Done when:** the tests pass; locally, `cargo run -p lambdaria-server -- import --content content --quiz ../lambdaria-quiz` (QA's local clone) reports 128 masters and the counts of `lambdaria-content stats` for PT and EN, a second run is a no-op, and `/health` says `"content":"ok"`.

**Rust Book:** ch. 9 (collecting every error), ch. 12 (a command-line program: arguments, exit codes), ch. 15 (`Arc` for the shared catalog), ch. 17 (async transaction).

### Task 7: Public content routes (server)

**Not visual:** QA only.

**Files:**
- Create `crates/server/src/content/routes.rs`; modify `crates/server/src/lib.rs`; tests in `crates/server/tests/it/content.rs`.

**Interfaces:**
- `GET /content/outline?lang=pt|en` → `Outline`.
- `GET /content/master/{master_id}?lang=pt|en` → `LessonView`.
- `GET /content/techniques?lang=pt|en` → `Vec<TechniqueView>` (all of them, for the backpack).
- Unknown master → 404; unknown or missing `lang` → `pt`; no catalog loaded → 503.

**Behavior:**
- Public, no cookie read, CORS `GET` from `LAMBDARIA_CLIENT_ORIGIN` without credentials.
- `ETag: "<version>-<lang>-<path>"`, `Cache-Control: public, max-age=300`; `If-None-Match` answers 304.
- The routes serve the bytes kept by the catalog; there is no database query per request.
- The spec rule "each master is fetched when opened" (12.4): the outline holds no lesson body.

- [ ] **Step 1: Failing tests.** `outline_lists_tracks_islands_masters`, `master_view_in_each_language`, `unknown_master_is_404`, `missing_lang_defaults_to_pt`, `etag_and_304`, `no_catalog_is_503`, `responses_contain_no_quiz_text` (every fixture master), `cors_allows_client_origin_get_only`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): public content routes with version ETags`

**Done when:** the tests pass; locally `curl -s localhost:8080/content/master/how-the-internet-works?lang=en` returns the lesson, and QA's grep of every master's response against the local quiz checkout finds nothing (Review Focus 1).

**Rust Book:** ch. 6 (`Option` for a missing master), ch. 8 (looking views up in a `HashMap`), ch. 10 (Axum extractors are traits).

### Task 8: Content and quiz on staging (deploy)

**Not visual:** QA only. Works before the owner's Task 21: until then staging imports lessons only.

**Files:**
- Modify `.dockerignore` (allow `content/`), `crates/server/Dockerfile` (copy `content/` to `/content`), `deploy/staging/compose.yml` (an `import` service under a compose profile: the server image, `command: ["import", "--content", "/content", "--quiz", "/quiz"]`, `env_file: db.env`, `./quiz:/quiz:ro`), `deploy/staging/install.sh`, `.github/workflows/deploy-staging.yml`; create `deploy/staging/github_known_hosts` (GitHub's published SSH host keys) and `deploy/staging/fetch-quiz.sh`; update `docs/deploy.md`.

**Behavior:**
- **The quiz key:** `install.sh` creates `/opt/lambdaria/quiz-key` once, if missing (`ssh-keygen -t ed25519 -N ''` inside a pinned container image, `umask 077`); it never prints the private key. The deploy log prints the **public** key and its fingerprint, so the owner can add it (Task 21). A public key is not a secret.
- **Fetching the quiz:** `fetch-quiz.sh` runs `git` in a pinned image (`alpine/git` by digest, so the VM needs nothing new) with that key and `github_known_hosts` (`StrictHostKeyChecking=yes`): a shallow clone of `e-manuelb/lambdaria-quiz` `main` into `/opt/lambdaria/quiz` the first time, then `fetch --depth 1` and `reset --hard`. If the key is not authorized yet, the script prints one warning and leaves `quiz/` as it was (empty the first time).
- **Order in the deploy job:** upload and install as today → fetch the quiz → `docker compose pull` → `docker compose run --rm import` → `up -d server db caddy`. An import failure fails the deploy **before** the server restarts, so staging keeps the previous image and content.
- **Health check:** the deploy also checks that `/health` reports `"content"` as `ok` or `lessons-only`.
- **`docs/deploy.md`:** the new files on the VM, the import step, how a quiz-only change goes live (with the next deploy; open question 4), and the rollback note: re-running a deploy from before this task fails at the import step, because older images have no `import` command; roll back the server image by hand then, as written there.

- [ ] **Step 1: Check locally.** `docker compose -f deploy/staging/compose.yml config` is valid; `install.sh` run twice in a scratch directory keeps the same key; `fetch-quiz.sh` with an unauthorized key warns and exits 0; the image built locally has `/content` and no quiz file (`docker run --entrypoint ls` lists only `content/`). Record the checks in the PR.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(deploy): import content on staging, quiz from a VM deploy key`

**Done when:** the staging deploy is green; `https://api-staging.lambdaria.dev/health` reports `"content":"lessons-only"` (before Task 21) and `/content/outline?lang=en` lists 13 islands; the deploy log shows the public key and no secret; guests still walk and chat as before.

**Rust Book:** none new (deploy).

### Task 9: Progress, unlocking and the progress snapshot (shared, server)

**Not visual:** QA only.

**Files:**
- Create `crates/shared/src/progress.rs`; modify `crates/shared/src/protocol.rs`; create `crates/server/src/progress.rs`; migration `0011_progress.sql`; modify `crates/server/src/privacy.rs` (export); tests in `crates/server/tests/it/progress.rs` and the unit tests of `progress.rs`.
- Create `docs/adr/031-progress-unlocking-review-receipts.md`; update `docs/adr/README.md`; a dated note in `docs/adr/028-personal-data-export-deletion.md`.

**Interfaces:**
- `shared::progress::Progress { chapters: BTreeMap<MasterId, ChapterProgress>, bosses: BTreeSet<BossId> }` where `ChapterProgress { required_done: u8, extra_done: bool }`.
- Pure rules: `master_done(&Outline, &Progress, &MasterId) -> bool`; `open_islands(&Outline, &Progress) -> BTreeSet<IslandRef>` (order 1 of each track always open; order N+1 opens when every boss of island N in that track is beaten); `boss_available(&Outline, &Progress, &BossId) -> Result<(), Missing>` (island open, `requires` masters done, `requires_bosses` beaten); `techniques(&Outline, &Progress) -> BTreeSet<TechniqueId>`; `guest_may_play(&Outline, &IslandRef) -> bool` (order 1 of its track).
- `ServerMsg::Progress { progress: ProgressView }` after each `Welcome` and after every change: the `Progress`, plus `reviews_due: Vec<MasterId>` (Task 12; empty until then).
- Migration `0011`: `progress_chapters` (account id with `ON DELETE CASCADE`, master id, `required_done`, `extra_done_at`, `master_done_at`, `updated_at`; primary key account + master) and `boss_victories` (account id cascade, boss id, `first_won_at`; primary key account + boss).

**Behavior:**
- Progress is per master (spec 7.2), and the core is shared by every track: one row per master whatever the player's track.
- Progress only grows. A master or boss id that no longer exists in the active version is kept in the database but ignored by the rules.
- Masters inside an open island can be taken in any order (the Atlas does so); chapters inside a master go in order (Task 10).
- Export (ADR 028) gains `progress` and `boss_victories`; deletion removes them through the cascade.
- **ADR 031** (first part): the unlock rule, "every boss of the island" for islands with more than one boss, the guest rule (first island of each track: today `core/networking` and `java/jvm`), progress only grows.

- [ ] **Step 1: Failing tests.** `first_island_of_each_track_is_open`, `next_island_opens_after_every_boss`, `tracks_unlock_independently`, `boss_needs_masters_and_required_bosses`, `master_done_ignores_extra`, `techniques_are_those_of_done_masters`, `guest_may_play_only_order_one`, `unknown_ids_are_ignored`, `progress_snapshot_after_welcome` (account), `export_includes_progress`, `delete_removes_progress`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): progress, unlocking and the progress snapshot`

**Done when:** the tests pass; locally a dev-login account gets a `Progress` frame after `Welcome`; export shows the new sections.

**Rust Book:** ch. 8 (`BTreeMap` and `BTreeSet`), ch. 13 (iterator chains for the rules), ch. 11 (table-driven tests), ch. 9 (`Result` with a `Missing` reason).

### Task 10: Study sessions: chapters, traps, incidents and questions (shared, server)

**Not visual:** QA only (driven by a WebSocket test client).

**Files:**
- Create `crates/shared/src/study.rs` (messages and views); modify `crates/shared/src/protocol.rs`; create `crates/server/src/study.rs` (the session, pure); modify `crates/server/src/ws.rs`, `limit.rs`, `lib.rs` (`Settings`); tests in `crates/server/tests/it/study.rs` and unit tests of `study.rs`.
- Create `docs/adr/030-study-protocol.md`; update `docs/adr/README.md`.

**Interfaces:**
- `Pick { Line(u16), Option(u8) }`.
- `ClientMsg::StartChapter { master, chapter }`, `OpenSlot { slot }`, `AnswerSlot { slot, pick }`, `NextQuestion`, `AnswerQuestion { question, pick }`, `FinishChapter`, `LeaveStudy`.
- `ServerMsg::ChapterStarted { master, chapter, slots: Vec<SlotId>, questions: u8 }`; `SlotOpened { slot, view }` where the view is `Trap { code, lang, nature }` or `Incident { log, notes, q, options }`; `SlotResult { slot, right, text }` (the hint when wrong, the `why` when right, plus `line` for a solved trap); `QuestionAsked { id, n, of, view }` where the view is `Choice { q, options }`, `Bug { q, code, lang, nature }` or `Complete { q, code, lang, options }`; `QuestionResult { id, right, why, filled: Option<String> }`; `ChapterDone { master, chapter, master_done, techniques: Vec<TechniqueId> }` (plus a guest receipt from Task 11); `StudyRefused { reason }` with `Locked`, `OutOfOrder`, `SignInToPlay`, `AssessmentUnavailable`, `NotAsked`, `NoSession`, `SlowDown`.

**Behavior:**
- **One study session per connection,** owned by the connection task (it is solo state, not room state; ADR 010 is unchanged). It ends with `LeaveStudy`, a new `StartChapter`, or the disconnect. Nothing is saved until `ChapterDone`.
- **Starting:** the master's island must be open for this player (Task 9), guests only on `guest_may_play` islands, and chapter k needs chapters 1..k−1 done; the extra chapter needs every required chapter. A chapter already done can be taken again (no change to progress).
- **Questions:** asked in the content's order, one at a time; `NextQuestion` only after the current one is answered right. Options are shuffled per asking; the session keeps the permutation, so `Pick::Option` is the shown index. A wrong answer sends the `why` and asks the same question again, reshuffled (Atlas). The right answer's index or line is never sent; `complete` sends `filled` (the filled code line) only after a right answer.
- **Slots:** each trap and incident of the chapter is opened when the player reaches it and must be answered right; a wrong trap line or incident option sends the hint.
- **Finishing:** `FinishChapter` succeeds only when every slot and every question of the chapter was answered right in this session. Then the server records the chapter (accounts in the database; guests in the receipt of Task 11), and, when the last required chapter is done, the master: its techniques go to the backpack and its first review is scheduled (Task 12).
- **The player's language** is the account's, or the guest's `?lang` (M2); text in messages comes from the active version in that language.
- **Without the quiz** (`has_quiz = false`) every `StartChapter` gets `AssessmentUnavailable`; lessons can still be read.
- **Rate limit:** a token bucket per connection for study messages (5 per second, burst 10; `Settings`), with the same drop-then-1008 rule as moves.
- **Logs:** counts only (chapters started and done, refusals by reason); never ids of accounts, never text.
- **ADR 030:** why the WebSocket (guests have a connection, not a session cookie; M7 and M8 build on it), the "one item at a time" rule, shuffling on the server, the Atlas retry rule, and what each message may carry.

- [ ] **Step 1: Failing tests** (fixtures). Unit: `options_shuffled_and_mapped_back`, `wrong_answer_reasks_same_question`, `next_only_after_right`, `finish_needs_every_slot_and_question`, `trap_wrong_line_gives_hint`, `complete_fills_only_after_right`. Integration: `start_on_locked_island_is_refused`, `guest_beyond_first_island_gets_sign_in`, `chapter_out_of_order_is_refused`, `answer_to_unasked_question_is_refused`, `question_text_only_when_asked` (frame capture of a full chapter), `no_key_in_any_frame_before_answer`, `chapter_done_records_progress`, `master_done_gives_techniques`, `lessons_only_gives_assessment_unavailable`, `study_flood_closes_with_1008`, `study_logs_have_no_text`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): server-judged study sessions for chapters`

**Done when:** the tests pass; locally, a dev-login account plays the first chapter of `how-the-internet-works` with a WebSocket client (QA's script in the PR) against the real quiz, and the capture shows Review Focus 1 holds.

**Rust Book:** ch. 6 (`Pick` and refusal enums with `match`), ch. 8 (the permutation `Vec`), ch. 9 (refusals as errors), ch. 17 (the session inside the connection's `select!` loop).

### Task 11: Guest receipts and the claim on login (server)

**Not visual:** QA only.

**Files:**
- Create `crates/server/src/receipt.rs` (HMAC-SHA256 over `sha2`); migration `0012_server_keys.sql`; modify `crates/server/src/study.rs`, `auth/routes.rs`, `crates/shared/src/study.rs` (`Receipt`, `ClientMsg::GuestProgress`); tests in `crates/server/tests/it/receipts.rs` and unit tests.
- Add a section to `docs/adr/031-progress-unlocking-review-receipts.md`.

**Interfaces:**
- `Receipt { kind: Chapter { master, chapter, extra } | Boss { boss }, issued_at: u64, mac: String /* hex */ }`.
- `ClientMsg::GuestProgress { receipts: Vec<Receipt> }`: a guest sends its receipts after `Welcome`; the server answers with `Progress`.
- `POST /me/progress/claim` (session cookie, `Origin` checked as every POST): body `{ receipts }`; answers the number of receipts merged.
- Migration `0012`: `server_keys` (name primary key, key `BYTEA`, `created_at`). The `receipts` key is 32 random bytes from the OS, made on first use; it never leaves the database and is never logged.

**Behavior:**
- `ChapterDone` and a boss victory (Task 14) carry a receipt when the player is a guest.
- A receipt is valid when its MAC matches, it is at most 30 days old, and it names a master or boss of an island guests may play. Anything else is ignored (counted, not refused, so one bad receipt does not lose the others). Receipts per request are capped (256).
- The claim merges into the account's progress (progress only grows), so claiming twice changes nothing.
- HMAC follows RFC 2104 and is tested with the RFC 4231 vectors; the comparison is constant-time.

- [ ] **Step 1: Failing tests.** `hmac_matches_rfc4231_vectors`, `mac_compare_is_constant_time` (by construction: compares every byte), `receipt_round_trip`, `forged_receipt_is_ignored`, `old_receipt_is_ignored`, `receipt_beyond_guest_islands_is_ignored`, `guest_progress_restores_session_progress`, `claim_merges_and_is_idempotent`, `claim_needs_session_and_origin`, `key_is_never_logged`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): signed guest receipts and the claim on login`

**Done when:** the tests pass; locally, a guest finishes a chapter, reconnects and still has it (receipt sent back), signs in with dev-login, claims, and the account shows the chapter.

**Rust Book:** ch. 8 (bytes and hex), ch. 9 (ignoring and counting bad input), ch. 10 (a small trait for the key source, faked in tests), ch. 11.

### Task 12: Spaced review (shared, server)

**Not visual:** QA only.

**Files:**
- Create `crates/shared/src/review.rs` (the ladder, pure); migration `0013_reviews.sql`; modify `crates/server/src/study.rs`, `progress.rs`, `privacy.rs`; tests in `crates/server/tests/it/review.rs`.
- Add a section to ADR 031.

**Interfaces:**
- `review::LADDER_DAYS = [3, 7, 30, 90]`; `review::after(step, passed) -> (new_step, due_in_days, needs_review)`.
- `ClientMsg::StartReview { master }`; `ServerMsg::ReviewStarted { master, questions: 3 }`, then `QuestionAsked` / `QuestionResult` as in chapters; `ServerMsg::ReviewDone { master, passed, next_due_in_days }`.
- Migration `0013`: `reviews` (account id cascade, master id, `step`, `due_at`, `needs_review`, `last_at`; primary key account + master).

**Behavior:**
- Finishing a master schedules its first review 3 days later. A review is 3 questions drawn at random from different required chapters (fewer if the master has fewer questions). A wrong answer is asked again, as in chapters; the review passes only with zero errors.
- Passed: one step up (it stays at 90). Failed: one step down, `needs_review`, due one day later.
- `StartReview` is accepted only when the master is due; `Progress.reviews_due` lists the due masters.
- Reviews are for accounts only (open question 3). Time comes from the server clock in UTC; tests pause it.
- Export includes `reviews`; deletion removes them.

- [ ] **Step 1: Failing tests.** `ladder_up_and_cap_at_90`, `failure_steps_down_and_due_tomorrow`, `first_review_three_days_after_master_done` (paused clock), `review_draws_from_different_chapters`, `review_only_when_due`, `review_with_error_fails`, `reviews_due_in_progress_snapshot`, `guest_review_is_refused`, `export_includes_reviews`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): spaced review with the 3-7-30-90 ladder`

**Done when:** the tests pass; locally, with a shortened ladder setting for QA (`LAMBDARIA_REVIEW_DAY_SECS`, default 86 400), a finished master becomes due and its review moves the step.

**Rust Book:** ch. 3 (arrays and constants), ch. 6, ch. 11 (time in tests).

### Task 13: The "1 completed lesson" half of the chat wait (server)

**Not visual** (the texts come with Task 18): QA only.

**Files:**
- Modify `crates/server/src/chat.rs`, `crates/shared/src/chat.rs` (`ChatAccess::NeedsLesson`, additive); tests in `crates/server/tests/it/chat.rs`; a dated note in `docs/adr/025-chat-messages-limits-retention.md`.

**Behavior:**
- A new account may write in public chat once the M2 wait has passed **and** it has completed at least one chapter (spec 9: "24 h and 1 completed lesson"; open question 2). `ChatAccess` reports what is missing: `NewAccount { opens_at }`, `NeedsLesson`, or both as `NewAccount` with `needs_lesson: true`.
- Accounts that already chatted before this task keep chatting (an account with a stored message counts as done), so staging test accounts are not locked out.
- Staging keeps the wait at 0; the lesson half applies there too, unless `LAMBDARIA_NEW_ACCOUNT_NEEDS_LESSON=0` (documented in `docs/deploy.md`; staging sets it to `0` only if the owner asks).

- [ ] **Step 1: Failing tests.** `new_account_needs_a_chapter`, `chapter_done_opens_chat_after_wait`, `account_with_messages_keeps_chat`, `access_frame_updates_after_chapter`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): new accounts chat after their first lesson`

**Done when:** the tests pass; locally a fresh dev-login account is refused with `NeedsLesson`, finishes a chapter, and can chat.

**Rust Book:** ch. 6 (adding an enum variant without breaking old clients), ch. 11.

### Task 14: Solo boss battle (shared, server)

**Not visual:** QA only.

**Files:**
- Create `crates/shared/src/battle.rs` (the state machine, pure); create `crates/server/src/boss.rs`; modify `crates/shared/src/study.rs`, `crates/server/src/ws.rs`; tests in `crates/server/tests/it/boss.rs` and unit tests of `battle.rs`.
- Create `docs/adr/033-solo-boss-battle.md`; update `docs/adr/README.md`.

**Interfaces:**
- `battle::Battle::new(attacks: usize, phase2: usize)` with `current() -> Turn { Attack(i) | Phase2(i) }`, `answer(right: bool) -> Outcome`, `coffee() -> Result<u8, CoffeeRefused>`, `state() -> BattleState { hp, coffees, boss_life, total, phase }`, and `Outcome { Hit, Hurt, Won, Lost }`. Constants from the Atlas: `HP = 100`, `COFFEES = 2`, `COFFEE_HEAL = 50`, `WRONG_COST = 25`. It never sees an answer: the server says right or wrong.
- `ClientMsg::StartBoss { boss }`, `BossAnswer { pick }` where the pick is `Technique(TechniqueId)` in phase 1 or a `Pick` in phase 2, `DrinkCoffee`, `LeaveBoss`.
- `ServerMsg::BossStarted { boss, state }`; `BossTurn { view }` where the view is `Attack { id, format, name, title, text, options: Vec<TechniqueId> }` or a phase 2 question view; `BossResult { right, reveal, why, state }` (`reveal` is the right technique or answer, sent after the answer, as the Atlas does); `BossOver { won, state }` (plus a guest receipt); `BossRefused { reason }` with `Locked { missing }`, `SignInToPlay`, `AssessmentUnavailable`, `NoBattle`, `NoCoffee`.

**Behavior:**
- **Starting:** `boss_available` (Task 9); guests only on their islands. A beaten boss can be fought again (no change to progress).
- **Phase 1:** each attack, in a shuffled order, offers the player's techniques plus the right one, at most 8, shuffled, the right one always among them (the Atlas rule). **Phase 2:** the boss's items, as questions.
- A wrong answer costs 25 health and the item goes to the end of its queue; a right one takes one life. Coffee: two per fight, +50 up to 100, does not use the turn, refused at full health.
- **Victory** records the boss (accounts: `boss_victories`; guests: a receipt) and may open the next island (Task 9's rule); the `Progress` frame follows.
- The fight is per connection, like the study session; starting a chapter ends it.
- **ADR 033:** the numbers, the queue rule, why the machine is in `shared` and blind to answers (M8's group battle reuses it with helps and scaled life), and that `reveal` after a wrong answer is the Atlas behavior.

- [ ] **Step 1: Failing tests.** Unit: `wrong_costs_25_and_requeues`, `right_takes_one_life`, `phase_two_after_attacks`, `zero_hp_loses`, `no_items_left_wins`, `coffee_heals_50_capped_and_keeps_turn`, `third_coffee_refused`, `coffee_refused_at_full_health`. Integration: `boss_locked_until_masters_done`, `options_include_right_technique_at_most_8`, `right_technique_only_in_result`, `victory_records_and_opens_next_island`, `guest_boss_gives_receipt`, `boss_on_other_island_for_guest_is_refused`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `feat(server): solo boss battle judged on the server`

**Done when:** the tests pass; locally, a dev-login account with the Networking masters done (seeded through the test helper or played) beats `harbor-timeout` with a WebSocket script, and `java/jvm`'s state does not change (tracks are independent).

**Rust Book:** ch. 5 (methods on the battle state), ch. 6 (`Turn` and `Outcome`), ch. 8 (`VecDeque` for the queues), ch. 11.

### Task 15: Content layer, catalog and master dialogue (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`m3-lessons-ide`, catalog and dialogue).

**Files:**
- Create `crates/client/src/content.rs` (fetch and cache of outline, lessons and techniques), `crates/client/src/study.rs` (client study state, driven by server frames), `crates/client/src/ui/catalog.rs`, `ui/dialogue.rs`; modify `crates/client/src/net.rs`, `app.rs`, `hud.rs`, `api.rs` (`/me` gains `track`; the server side of that one field is in this PR), both `main.ftl`.

**Behavior:**
- The "Lessons" HUD button opens the catalog. The outline is fetched once per language and version; a lesson is fetched when its master is opened (spec 12.4) and cached for the visit.
- Islands, masters and bosses show their state from the server's `Progress` frame and `shared::progress` (display only). Locked islands say what opens them; guests see "Sign in to play this island" beyond their islands.
- Opening a master shows the dialogue: the `hello` lines (first time), "Chapter k of n", the chapter list, the `after` line, and "Open in Atlas" when `atlas_url` is set.
- The player's code variant (spec 7.1): the account's track if the master has that variant; otherwise the master's own language with the notice. Guests see the first variant without a notice.
- Every visible string is a Fluent key from the reference's table, in both languages.

- [ ] **Step 1: Failing tests (pure parts).** `outline_cached_per_lang_and_version`, `island_state_from_progress`, `guest_sees_sign_in_beyond_first_islands`, `variant_for_track_with_fallback_notice`, `dialogue_steps_first_visit_and_return`, `every_new_key_in_pt_and_en` (the existing Fluent check).
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Catalog and dialogue screenshots (desktop and phones, PT and EN), guest and account, next to the reference.
- [ ] **Step 4: Commit.** `feat(client): lesson catalog and master dialogue`

**Done when:** the tests pass; on a local stack the catalog lists the 13 islands with the right states for a guest and an account; the `.wasm` size is in the PR.

**Rust Book:** ch. 8, ch. 13 (closures for handlers), ch. 17 (`spawn_local` fetches).

### Task 16: The IDE: files, editor, notes, panels and terminal (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`m3-lessons-ide`, IDE).

**Files:**
- Create `crates/client/src/ui/ide/mod.rs`, `ide/editor.rs`, `ide/highlight.rs` (pure tokenizers), `ide/mdline.rs` (pure line styling for `md`), `ide/panels.rs`, `ide/terminal.rs`; both `main.ftl`.

**Behavior:**
- The reading half of a chapter, with no server judging yet: header and summary, explorer, tabs, the editor with line numbers, syntax colors and `md` line styling, the typing effect with tap to skip (instant with `prefers-reduced-motion`), the notes panel, every panel kind, and the terminal's "Run" (the recorded output typed out, then "process exited with code 0").
- Steps advance in order with "Next"; trap and incident files show a placeholder until Task 17 wires them.
- Phone layout as the reference (toggles for explorer, notes and terminal).
- Text is selectable (spec 5: long text in HTML).
- The highlighter covers the languages that occur in `content/` today (QA lists them with `git grep -h '^lang = ' content | sort | uniq -c`); an unknown language is shown plain.

- [ ] **Step 1: Failing tests.** `java_keywords_strings_comments`, `sql_and_bash_tokens`, `unknown_lang_is_plain`, `md_heading_bold_code_list`, `typing_skips_on_tap`, `reduced_motion_is_instant`, `flow_panel_with_parallel_steps`, `bars_panel_scales_values`, `run_types_output_then_exit_line`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Every file role and panel kind, desktop and phones, PT and EN, next to the reference; one real master (Networking 1) as well.
- [ ] **Step 4: Commit.** `feat(client): the lesson IDE with editor, notes, panels and terminal`

**Done when:** the tests pass; a local run opens every chapter of the three Networking masters without errors in the console; size in the PR.

**Rust Book:** ch. 8 (strings and `char_indices` in the tokenizers), ch. 13 (iterators), ch. 6 (`match` on token kinds).

### Task 17: Traps, incidents, questions and finishing a chapter (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 1 (`m3-lessons-ide`, trap, incident, `quiz.sh`).

**Files:**
- Modify `crates/client/src/study.rs`, `ui/ide/*`, `ui/dialogue.rs`, `net.rs`; both `main.ftl`.

**Behavior:**
- Opening a chapter sends `StartChapter`; trap and incident files send `OpenSlot` and show the server's view; clicks and option choices send the picks; `quiz.sh` asks `NextQuestion` and shows each `QuestionAsked`; results show the hint or the `why`, and a wrong answer shows the question again with the new order.
- "Next" unlocks only after the server's result; the client never decides right or wrong.
- `FinishChapter` after the last step; `ChapterDone` shows the dialogue's "Chapter k of n done" prompt or the master's `after` line with the techniques gained, then offers the extra chapter.
- Refusals (`Locked`, `OutOfOrder`, `SignInToPlay`, `AssessmentUnavailable`, `SlowDown`) show their texts; a reconnect during a chapter restarts that chapter (nothing is saved before `ChapterDone`), with a short notice.

- [ ] **Step 1: Failing tests (pure parts).** `next_locked_until_server_result`, `wrong_result_reasks_with_new_order`, `complete_shows_filled_line_after_right`, `trap_click_sends_line_pick`, `refusal_maps_to_key`, `reconnect_restarts_chapter`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** A full chapter with a trap, an incident and each question type, desktop and phone, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): server-judged traps, incidents and chapter questions`

**Done when:** the tests pass; on a local stack with the real quiz, a guest finishes Networking master 1 and an account finishes a JVM chapter; a WebSocket capture from the browser shows Review Focus 1 holds.

**Rust Book:** ch. 6, ch. 13, ch. 17.

### Task 18: Backpack, reviews, notices and guest receipts (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 2 (`m3-backpack-review`).

**Files:**
- Create `crates/client/src/ui/backpack.rs`, `crates/client/src/storage.rs` (the thin localStorage layer, spec 12.1), `crates/client/src/receipts.rs` (pure: merge, cap, drop old); modify `study.rs`, `ui/chat.rs` (the wait texts), `hud.rs`, `app.rs`, both `main.ftl`; add the `Storage` feature to `web-sys`.

**Behavior:**
- Backpack with the techniques of done masters (names from `/content/techniques`), grouped by island; the reviews badge and tab; starting a review from the tab or the master dialogue; the review's endings.
- Notices for chapter done, master done, island opened, boss beaten, the guest notice, and "progress moved to your account".
- **Guests:** each receipt is stored (`lambdaria.guest.receipts.v1`, at most 256, older than 30 days dropped) and sent with `GuestProgress` after every `Welcome`. **After sign-in** the client posts them to `/me/progress/claim` and clears them on success.
- The chat panel shows the new wait texts (`NeedsLesson`, hours, both).

- [ ] **Step 1: Failing tests (pure parts).** `receipts_merge_dedupe_and_cap`, `old_receipts_dropped`, `claim_clears_only_on_success`, `badge_counts_due_reviews`, `techniques_grouped_by_island`, `wait_text_for_each_access`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Backpack, reviews, each notice and the wait texts, desktop and phone, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): backpack, reviews and guest progress receipts`

**Done when:** the tests pass; locally, a guest's finished chapter survives a reload and moves to a dev-login account on sign-in; a due review (shortened ladder) appears in the badge and can be taken.

**Rust Book:** ch. 8, ch. 9 (storage errors are not fatal), ch. 13.

### Task 19: The boss battle screen (client)

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: Task 3 (`m3-boss-battle`).

**Files:**
- Create `crates/client/src/ui/battle.rs`, `crates/client/src/render/boss.rs` (the figure grammar, the three drawn bosses and the generic figure, drawn by code and cached); modify `study.rs`, `ui/catalog.rs`, both `main.ftl`.

**Behavior:**
- Started from the catalog's boss entry when it is available. Shows the server's turns, results and state; the coffee button follows the server's state; victory and defeat endings with "Fight again" and "Back".
- The figure is drawn on a small canvas at a whole-number zoom, from code, in the island's palette (spec 11), cached once per boss.
- Keyboard: number keys pick an option, `C` drinks a coffee (as the Atlas), and every control is reachable by touch.

- [ ] **Step 1: Failing tests (pure parts).** `attack_card_lines_classified` (stack `at` lines, log ERROR and WARN), `coffee_button_follows_state`, `number_keys_map_to_options`, `generic_figure_uses_island_palette`, `figure_cached_once`.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Visual check.** Each card format, phase 2 types, results, endings, and the three figures plus the generic one, desktop and phone, PT and EN.
- [ ] **Step 4: Commit.** `feat(client): the solo boss battle screen`

**Done when:** the tests pass; locally an account beats `harbor-timeout` and sees Algorithms open in the catalog; a guest fights `jvm-golem`; size in the PR.

**Rust Book:** ch. 5, ch. 6, ch. 15 (`Rc<RefCell<…>>` for the canvas cache, if used as elsewhere in the client).

### Task 20: Docs for contributors and the study note groundwork (docs)

**Not visual:** QA only.

**Files:**
- Update `docs/content-format.md` (how content reaches the game: the import, the ids rule of ADR 029, what the client sees), `content/README.md` (playing a change locally), `CONTRIBUTING.md` (running the server with content: `import` then `cargo run`), `README.md` "planned features" (what M3 made real), `AGENTS.md` (the layout table: `server` depends on `content`), `CHANGELOG.md`.

**Behavior:**
- A contributor can follow `CONTRIBUTING.md` from a fresh clone to a local game with lessons (without the quiz: lessons only), and the steps say so.

- [ ] **Step 1: Write; QA follows the steps on a clean clone.**
- [ ] **Step 2: Commit.** `docs: how lessons reach the game`

**Done when:** QA's clean-clone run of the steps works and the PR lists it.

**Rust Book:** none.

### Task 21: Authorize the staging VM to read `lambdaria-quiz` (owner action)

**Owner action required.** Only the owner can add a deploy key to the private repository.

**Steps for the owner (about 3 minutes):**
1. Open the latest green `deploy-staging` run, job "server (VM)", step "Fetch the quiz", and copy the line that starts with `ssh-ed25519` (a public key; safe to copy).
2. On GitHub, open `e-manuelb/lambdaria-quiz` → Settings → Deploy keys → Add deploy key. Title `staging-vm`; paste the key; leave **"Allow write access" unchecked**; Add key.
3. Tell the Tech Lead "chave do quiz ok". The Tech Lead asks QA to check the next deploy.

**Recommendation:** do it as soon as Task 8 is on staging; until then staging shows lessons without questions. The key is read-only and works only from the VM, which already holds the database with the imported quiz.

**Done when:** the next deploy logs the quiz fetch without a warning, and `/health` reports `"content":"ok"`.

### Task 22: Drop the deprecated GitHub columns (server)

**Not visual:** QA only. Starts only after Task 4 has been on staging for at least one green deploy.

**Files:**
- Create `crates/server/migrations/0014_drop_github_columns.sql`; a dated note in `docs/adr/026-provider-agnostic-identities.md`; `docs/deploy.md` (rollback note); remove the roadmap's "Carried into M3" line.

**Behavior:**
- Drops `accounts.github_id` (and its unique index) and `accounts.github_login`. This is the one migration in M3 that is not expand-only.
- **Rollback:** a server image from before Task 4 no longer works after this migration (it writes the columns). `docs/deploy.md` says so; images from Task 4 on keep working.

- [ ] **Step 1: Failing test.** `accounts_has_no_github_columns` (information_schema), plus every auth test still green.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Commit.** `refactor(server): drop the deprecated GitHub columns`

**Done when:** the tests pass, the staging deploy is green, and a login (owner on staging or QA's dev-login locally) still works.

**Rust Book:** none new.

### Task 23: Staging check, the M3 checklist and the owner's lesson smoke test

**Visual.** Done also needs "Designer approved the PR head" (same SHA as QA). Reference: all references above, on staging.

**Owner action (optional, 5 minutes):** play one chapter signed in on staging. QA covers everything else as a guest, so M3 can close without it.

**Files:**
- Create `docs/manual-tests/m3-lessons.md` and link it from `m2-accounts-chat.md` and `m1-6-top-down.md`; update `docs/superpowers/plans/2026-12-03-roadmap.md` (M3 row).

**Behavior:**
- **QA, locally** (dev-login, the dev database, the real quiz from QA's read-only clone): Review Focus 1–7 with two accounts and a guest, including the frame capture, the grep of the content routes against the quiz, forged receipts, export and deletion, and the log grep for quiz text.
- **QA, on staging:** `/health` shows `"content":"ok"` with the version; a guest in PT and in EN opens the catalog, plays a Networking chapter (trap, incident, every question type present), keeps it after a reload, fights `harbor-timeout`; the Java track's JVM island is playable as a guest and Spring is locked; the M1, M1.6 and M2 checklists (parts A and B) still pass; the release `.wasm` size (gzip -9) against 457,218 B and the 1,048,576 B ceiling (ADR 037); the content routes' response time from a phone.
- **Owner, on staging (optional):** sign in, play the first chapter of any master, and see it in the catalog after a reload. Tell the Tech Lead "lição ok" or what went wrong.
- **Rollback rehearsal:** re-run the previous green deploy-staging run (from Task 8 on, so it has `import`), check `/health` and one lesson, then re-run the latest.

- [ ] **Step 1: Write the checklist; run the local part.**
- [ ] **Step 2: Run the staging part.**
- [ ] **Step 3: Record results, numbers and screenshots in the PR.**
- [ ] **Step 4: Commit.** `docs: M3 manual checklist and staging results`

**Done when:** every checklist item passes on the recorded SHA, the Designer approves the staging screenshots, and the `.wasm` is within the ceiling (ADR 037).

**Rust Book:** none new; the PR's study note recaps M3's chapters (structs and enums as wire shapes, `BTreeMap`/`BTreeSet` rules, a CLI subcommand, `Arc` for shared read-only data, a pure state machine, hand-written tokenizers, HMAC over a hash).

---

## Order and parallel work

- **Designer first, in parallel with the server work:** Tasks 1, 2 and 3 start at once. No client task starts before its reference is approved.
- **Server line, in order:** 4 → 5 → 6 → 7 → 8 → 9 → 10 → 11 → 12 → 13 → 14. Task 4 is independent and small; it goes first so Task 22 can close the milestone. Tasks 12 and 13 may swap.
- **Client line:** 15 (after 7, 9 and Task 1) → 16 → 17 (after 10) → 18 (after 11, 12, 13 and Task 2) → 19 (after 14 and Task 3).
- **Owner action, Task 21,** as soon as Task 8 is green. Nothing waits for it except Task 23's `"content":"ok"`.
- **Close:** 20, 22, then 23.
- **Content workstream:** C1 (the Rust track) may start once Task 6 is merged (the importer then checks a new track the way the game will read it), as the roadmap allows ("C0, M3"); the Tech Lead plans C1 separately.

## Choices made where the spec is silent (for owner review)

Each is the simplest and easiest to undo.

1. **How players reach masters before M4.** There are no island maps until M4, so M3 opens lessons from a **catalog panel** on the HUD. Masters as NPCs on island maps ("click a master, walk there, the lesson opens", spec 6.4) come with M4, which reuses the dialogue and the IDE.
2. **The boss battle opens from the catalog** in M3; the arena interior is M4's ("starting with the Java island and its boss arena").
3. **Content travels as `shared` views over HTTP** (public, cacheable), and **assessment over the WebSocket**, one item at a time, inside a per-connection study session.
4. **Lessons in PostgreSQL as JSONB documents** per master and language, plus an in-memory catalog of the active version; two versions kept; idempotent import by digest (ADR 029).
5. **The quiz reaches staging through a read-only deploy key made on the VM** (the private key never leaves it), not through a token in the public CI (ADR 015 forbids that). One owner step (Task 21).
6. **Completing a chapter** = every trap, incident and question answered right in one session, retries allowed (the Atlas rule). **Completing a master** = every required chapter; the extra chapter is optional.
7. **Island unlock** = every boss of the previous island in the same track (two islands have more than one boss: Algorithms with 3, JVM and Spring with 2 each).
8. **Masters inside an open island in any order;** chapters in order. As in the Atlas.
9. **Spaced review** = the Atlas ladder (3, 7, 30, 90 days; 3 questions; zero errors to pass; failure steps down and is due the next day), server clock in UTC, accounts only.
10. **Boss numbers** from the Atlas: 100 health, 2 coffees of +50, −25 per wrong answer, up to 8 technique buttons, wrong items come back; the right answer is shown after a wrong one.
11. **Guests** play the first island of each track (today `core/networking` and `java/jvm`, spec 6.6 and 8.1), including its bosses. Their progress is kept as **HMAC-signed receipts** in localStorage (30 days), sent on each connection and claimed on login.
12. **"1 completed lesson"** for the chat wait = one completed chapter; accounts that already chatted keep chatting.
13. **Code variants:** the account's track variant when it exists, otherwise the master's own language with a notice. Language-bound core chapters (`bound = "java"`) are shown to everyone until the other tracks write their own (C1 onward).
14. **"Open in Atlas"** is shown only when a base URL is configured (`LAMBDARIA_ATLAS_BASE_URL`, unset by default), because the Atlas's public address is not in the spec.
15. **No typing-speed or text-size settings** in M3 (the Atlas has them): tap to skip, and `prefers-reduced-motion` makes the typing instant.
16. **No "report question" button** in M3 (spec 7.3, ADR 004): it belongs with the moderation panel in M9.
17. **Protocol stays at version 2;** every message is an addition.
18. **The deprecated GitHub columns** are dropped in two steps (Tasks 4 and 22), so a rollback by one deploy always works.

## Open questions for the owner

One at a time, each with the Tech Lead's recommendation.

1. **Deploy key for the quiz (Task 21).** It is the one owner step. Recommendation: add the read-only key when Task 8 is on staging. The alternative, a token for `lambdaria-quiz` in the public repository's deploy workflow, would change ADR 015's rule and put a credential to the private repository in public CI. Decided by the owner 2026-12-07: the recommendation.
2. **What counts as "1 completed lesson"** for the chat wait (spec 9). Recommendation: one completed chapter (about 10 minutes of study). A whole master (4 to 6 chapters) would keep new players out of chat for an hour or more. Decided by the owner 2026-12-07: the recommendation.
3. **Spaced reviews for guests.** Recommendation: accounts only; guests' progress lives in the browser for 30 days, and reviews are a reason to sign in. Decided by the owner 2026-12-07: the recommendation.
4. **Quiz-only changes go live with the next public deploy.** A merge in `lambdaria-quiz` alone does not trigger a deploy. Recommendation: accept it for now (public merges happen daily); before launch, M10 can add a trigger, which needs a token in the quiz repository. Decided by the owner 2026-12-07: the recommendation.
5. **The Atlas's public address** for "Open in Atlas" (spec 6.5). Recommendation: tell the Tech Lead the base URL when you want the link; until then it stays hidden. Decided by the owner 2026-12-07: the recommendation.
6. **Boss figures in M3.** There are 17 bosses. Recommendation: draw the three bosses guests can reach (the Networking boss and the two JVM bosses, whose ideas spec 11 already names) and use one generic figure, in each island's palette, for the other 14 until their islands are drawn in M4 and C1–C9. The alternative is drawing all 17 now, about a week of Designer and Dev work before the milestone closes. Decided by the owner 2026-12-07: the recommendation.
7. **Answers learnable through play.** Lessons and bosses show the `why` (and bosses the right answer) after a wrong answer, as the Atlas does, so a determined player can collect answers. Recommendation: keep the Atlas behavior for solo study, and have M6 decide whether the duel bank uses questions not shown in lessons. Decided by the owner 2026-12-07: the recommendation.
8. **Algorithms always open?** The Atlas kept its Dojo open from the start, beside the first region; Lambdaria merged Dojo into Algorithms, the core's second island, which follows the spec's rule and opens after the Networking boss. Recommendation: keep the spec's rule; revisit if players ask for algorithms early. Decided by the owner 2026-12-07: the recommendation.
