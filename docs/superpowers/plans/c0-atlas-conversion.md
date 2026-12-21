# C0 · Atlas Conversion (core + Java, PT→EN) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev bot, and the QA bot validates them.

> **Status:** approved by the owner on 2026-12-04, as written, with the recommendation of each of the five owner questions at the end (they are now decisions).

**Goal:** every Atlas master of the shared core and of the Java track (128 masters) lives in Lambdaria's own format, in Portuguese and English. Lessons are in the public `content/` folder; questions, traps, answer keys and bosses are in the private `lambdaria-quiz` repository. CI in both repositories validates the format, the PT/EN parity, the Atlas length limits, the "only asks what was taught before" rule and the real outputs of the Java examples.

**Architecture:**
- **`shared`:**
  - gains only content ids: `Track`, `Lang`, `MasterId`, `ChapterRef`, `QuestionId`;
  - these are the ids that M3's protocol messages will carry;
  - it stays pure.
- **New crate `crates/content` (`lambdaria-content`), library plus a small CLI:**
  - the lesson format and the assessment format as Rust types;
  - parsers for both;
  - the checks;
  - the Atlas converter.
  
  The server reuses the library in M3 for the import into PostgreSQL. The client never depends on it, so no answer key type can end up in the `.wasm`.
- **`content/` (public, CC BY-SA 4.0):**
  - one folder per master, holding a neutral `meta.toml` plus `pt.md` and `en.md`;
  - island and track metadata.
- **`lambdaria-quiz` (private):**
  - the same tree, with a neutral `meta.toml` (answer keys, tags, line numbers) plus `pt.toml` and `en.toml` (the text) per master;
  - one folder per boss;
  - its CI checks out the public repository and runs the same `lambdaria-content` binary, which validates both halves together.
- **The importer into PostgreSQL stays in M3.** C0 changes nothing that runs on staging.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections 3 (anti-goal "unfair"), 4 (source content), 6.5 (techniques, the "Open in Atlas" link), 6.6 (declared order, bosses), 7.1 (core islands, code variants, neutral vs track tags, real outputs), 7.2 (Java row), 7.3 (format, the two repositories, CI rules, translation), 10, 12.1, 12.6 and 13 (C0). ADRs 003 and 004.

## What the Atlas holds (survey of 2026-12-04)

The source is `~/Desktop/Projetos/Pessoal/Atlas/staging/` (not a Git repository; there is no remote). The Atlas tool `tools/montar.js` assembles each region from:
- `mapa.js`: the map, the NPC positions and the boss list with the `requer` master ids;
- `mestres-*.js`: the techniques (`tecnicas`: id → `{ nome, desc }`) and the old one-lesson masters;
- `capitulos/<master-id>.js`: the chapter version of each master, which replaces the old lesson;
- `chefe*.js`: the bosses' phase 1 attacks (`certo` is the right technique id) and phase 2 questions.

The master order of each region is in `atlas/assets/rpg/mundo.js`. The `backup-*` folders, `revisao-*.md` (editor notes), `lote*` and `regressao-*.txt` are not content.

**Chapter master shape (`capitulos/*.js`):**
- **Master fields:** `nome`, `titulo`, `pagina` (the Atlas reference page), `npc { ola[], depois }`, `tecnicas[]` and `capitulos[]`.
- **Chapter fields:** `titulo`, `resumo[]`, `extra` (true on the last, optional chapter of each master), `arquivos[]` and `perguntas[]`.
- **Each `arquivo` has a `papel`:**
  - `ideia`: Markdown lines, `notas` by line number, `lado` side panels;
  - `exemplo`: `codigo`, `comando`, real `saida`, `notas`, optional Maven `deps`;
  - `armadilha` (the trap): `codigo`, the `bug` line, `dica`, `porque`, optional `natureza`;
  - `incidente`: log `linhas` plus an embedded `pergunta` with `q`, `o`, `a`, `dica` and `why`.
- **`perguntas` types:**
  - `escolha`: `q`, `o`, `a`, `why`;
  - `bug`: `codigo`, `linha`, `why`;
  - `completar`: `codigo`, `o`, `a`, `why`.

**Counts:**

| | Core | Java (jvm + vale) | Total |
|---|---|---|---|
| Masters | 95 | 33 | 128 |
| Chapters (with the extras) | 457 | 167 | 624 |
| Chapter questions | 1,115 | 373 | 1,488 |
| Incident questions | 359 | 135 | 494 |
| Traps | 153 | 54 | 207 |
| Techniques | 282 | 99 | 381 |
| Bosses (phase 1 attacks / phase 2 items) | 13 (123 / 62) | 4 (35 / 18) | 17 (158 / 80) |
| Java examples with a real output | ≈330 | 128 | ≈460 |
| Examples with Maven deps (Spring) | 15 | 24 | 39 |
| PT prose words, public side | ≈135k | ≈45k | ≈180k |
| PT prose words, private side | ≈137k | ≈45k | ≈182k |

**Special cases:**
- **Career (`entrevista`) is already bilingual:** every visible text is `{ en, pt }` and the region's language is `en`. The converter writes both languages directly.
- **Porto's first master (`internet-como-funciona`)** has no file in `capitulos/`. Its chapter version is the pilot `staging/porto/internet-capitulos.js`, which is what the shipped bundle `atlas/assets/rpg/regioes/porto.js` contains (5 chapters). The converter reads the pilot.
- **`fintech/final.js` and `fintech/provisorio-v1port.js`** are a generated bundle and an obsolete port; skip both.
- **Baseline of the Atlas checks:**
  - the length limits (550 / 800 / 30 words) pass for all 128 masters today;
  - the gap checks report findings today: 303 from `checar-lacunas.js` and 123 from `checar-lacunas-perguntas.js`.

**Island mapping (spec 7.1 and 7.2):**

| Lambdaria island (id) | Atlas regions | Masters |
|---|---|---|
| core · Networking (`networking`) | porto | 3 |
| core · Algorithms (`algorithms`) | algoritmos, dojo | 25 |
| core · Delivery (`delivery`) | estaleiro | 9 |
| core · Data (`data`) | biblioteca | 8 |
| core · HTTP & Security (`http-security`) | cidadela | 10 |
| core · Scale & Observability (`scale-observability`) | usina | 6 |
| core · Architecture (`architecture`) | arquipelago | 11 |
| core · Fintech (`fintech`) | fintech | 4 |
| core · AI (`ai`) | lab | 2 |
| core · System Design (`system-design`) | metropole | 8 |
| core · Career (`career`) | entrevista | 9 |
| java · JVM (`jvm`) | jvm | 14 |
| java · Spring (`spring`) | vale | 19 |

The island order and the Java island split depend on open questions 3 and 4.

## Global Constraints

- **Carried over from M0 and M1:**
  - the `shared` purity rule;
  - English in the repository, except translations (`pt.md`, `pt.toml`);
  - teaching comments `// Book ch. N (topic): ...`;
  - no hardcoded visible text: island and track names are content files in both languages, never strings in code;
  - no secrets or personal data;
  - the signature style;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci`;
  - from Task 2 on, the content check job in `ci`;
  - from Task 4 on, the `check` workflow in `lambdaria-quiz`.
- **The split between the repositories is absolute (ADR 004).**
  - Nothing that assesses goes into `content/`: no question, option, answer index, bug line, `why`, `dica` of a trap or incident, boss attack or phase 2 item.
  - Traps and incidents appear in a public lesson only as a typed slot with an id. Their code, log, hint and explanation live in the quiz repository.
  - Fixtures in the public repository's tests are synthetic. No real Atlas question ever goes into the public repository, not even in a test.
  - Public CI never receives a token for the quiz repository. The quiz CI reads the public repository anonymously.
- **Faithful conversion.**
  - The PT text is the Atlas text, unchanged except for the mechanical format conversion.
  - Content fixes are separate commits named `fix(content): ...`, never mixed into a conversion commit.
- **Translation rules (spec 7.3), written down in Task 9's guide:**
  - faithful, keeping technical terms as the industry uses them;
  - a question must not be easier in one language than the other: same number of options, same answer key, same code lines;
  - the answer key is neutral data in `meta.toml`, so it cannot drift between languages.
- **Real outputs (spec 7.1).** Every `output` block shown is the result of running its code as Java 21 source (`java --source 21`) on JDK 25, as the Atlas recorded it. If the EN code differs from the PT code, its output is produced by running it, never by translating the PT output.
- **Two repositories per content task.**
  - A task that touches both opens one PR in each, and links them in both bodies.
  - QA's verdict names both head SHAs.
  - Merge order: the public PR first; then re-run the quiz PR's CI against the new `main`; then merge the quiz PR.
  - Merges follow the owner's current autonomy rule: the Dev merges after QA approves the current head.
- **ADRs in the same PR as the decision.** C0 adds:
  - 013, the content crate;
  - 014, the lesson format;
  - 015, the assessment format and the cross-repository check;
  - 016, the Atlas import;
  - 017, the content checks in CI.
- **Dependencies (spec 16).**
  - Each new dependency is justified in its PR.
  - Expected ones, in `crates/content` only: `toml`, `pulldown-cmark` and `serde`.
  - No `clap`: the CLI parses `std::env::args` by hand, which reads well for a Rust learner.
  - `shared` gains no dependency.
- **No cost.**
  - Public CI is free.
  - Private CI uses the free GitHub Actions minutes (2,000 per month on the Free plan). The quiz workflow caches the build and runs only on push and PR, so expect well under 300 minutes per month.
  - No new service and no new secret.
- **Staging is not affected.**
  - The server image does not change, and the content crate is not part of it.
  - Merges to `main` still trigger `deploy-staging`, which must stay green. The Tech Lead checks it as usual.
  - Nothing new is visible on staging until M3.

## Review Focus

1. **Answer leakage into the public repository.**
   - `lambdaria-content check content` fails on any front-matter or block key that only assessment uses (`answer`, `correct`, `bug_line`, `why`, `hint`, `options`).
   - The converter's PT output has zero diff against a grep of the Atlas `why`, `porque` and `dica` strings: none of them appears under `content/`.
   - QA runs both checks on every content PR.
2. **Conversion fidelity.** `lambdaria-content stats` reconciles exactly with the counts table above, per master:
   - chapters;
   - IDE files by role;
   - questions by type;
   - traps;
   - incidents;
   - techniques;
   - bosses with their attacks and phase 2 items.
   
   Any difference is a bug unless it is listed in the PR body with its reason.
3. **Determinism.** Running the converter twice on the same snapshot gives a byte-identical tree in both repositories.
4. **PT/EN parity.**
   - Same chapters, IDE files, slots, note line keys, code line counts and question ids in both languages.
   - EN outputs are re-run, never translated.
5. **The cross-repository check.**
   - Every question, trap and incident points to an existing master and chapter, and every boss `requires` existing masters.
   - Every right technique exists and is taught by one of the boss's required masters.
6. **Fairness.**
   - The gap checks fail on any new finding beyond the recorded Atlas baseline.
   - Every question has a `neutral` or track tag.

---

### Task 1: Formats and ADRs (docs only)

**Files:**
- Create `docs/content-format.md`, the reference for contributors: the tree, `meta.toml`, the language files and the slot syntax, with one complete small example master.
- Create `docs/adr/013-content-crate.md`, `docs/adr/014-lesson-format.md`, `docs/adr/015-assessment-format.md`, `docs/adr/016-atlas-import.md` and `docs/adr/017-content-checks.md`.
- Update `docs/adr/README.md`, with one index row per ADR.

**Decisions to record:**
- **013:**
  - `crates/content` is a library plus the `lambdaria-content` binary.
  - It lives under `crates/`, not `tools/`, because the server image's build context copies only `crates/` (`.dockerignore`), and a workspace member missing from that context breaks the `--locked` build.
  - The server will depend on it in M3; the client never does.
- **014, the lesson tree:**
  - `content/<track>/<island>/island.toml` holds the neutral data: id, order, Atlas regions, and boss ids, which are only ids.
  - `content/<track>/<island>/<pt|en>.toml` holds the island's name and intro.
  - `content/<track>/<island>/<NN>-<master-id>/meta.toml` holds the master's neutral data:
    - its id and `atlas_id`;
    - its order;
    - the `atlas_page` relative path;
    - its technique ids;
    - the NPC look if the Atlas map has one;
    - prerequisites;
    - per chapter: id, `extra` flag, IDE file names, roles, languages, run command and Maven deps.
  - `pt.md` and `en.md` hold the text:
    - TOML front matter (`+++`): master title, NPC name, `hello` lines and `after` line;
    - then one `#` heading per chapter, with the summary bullets;
    - one `##` heading per IDE file;
    - fenced blocks for code, `output`, `notes` (TOML, line → text) and `panel` (TOML: the Atlas `lado` kinds `fluxo`, `lista`, `tabela`, …);
    - a trap or incident appears only as a `{{quiz:<slot-id>}}` slot line.
  - A code block's info string names its track variant (`java`), so the core can add Rust, Go and the other variants later without a format change.
  - Techniques: neutral ids in `meta.toml`, names and descriptions in the language file.
  - **Ids are English kebab-case** (`exceptions`, `orm-jpa-n1`), and each keeps its Atlas id in `atlas_id`. Technique ids follow the same rule, from a mapping table.
- **015, the assessment tree in `lambdaria-quiz`:**
  - It mirrors the content paths.
  - The master's `meta.toml` holds the neutral data:
    - per question: id, chapter, type, answer index or bug line, `tag = "neutral" | "<track>"`, `nature`;
    - per trap: slot id and bug line;
    - per incident: slot id and answer index.
  - `pt.toml` and `en.toml` hold the text: `q`, `options`, `why`, `hint`, the trap and incident code and logs, and the notes.
  - A boss is `bosses/<boss-id>/meta.toml` (island, required masters, each attack's right technique, each phase 2 item's answer) plus a language file for each language (names, attack texts, phase 2 texts, lines).
  - The cross-repository check runs in the quiz CI, against a checkout of the public repository.
- **016:**
  - **The pipeline:**
    - a one-shot Node exporter `tools/atlas/export.mjs`, with no dependencies, about 40 lines, only `require` and `JSON.stringify` (subject to open question 2);
    - it writes `atlas-snapshot.json`, which is kept only in the quiz repository under `import/`, because it holds answers;
    - the Rust converter `lambdaria-content convert-atlas` turns the snapshot into both trees.
  - It runs once. After C0, the Lambdaria files are the source of truth and the Atlas is not read again.
  - It records the island mapping table above, the Porto pilot exception and the skipped files.
- **017:**
  - **The checks:** structure, parity, length limits, real outputs and the gap checks.
  - **The gap baseline file:** findings already in the Atlas are recorded; only new ones fail.
  - **Where each check runs:**
    - public `ci` runs structure, lesson-only lengths and EN completeness;
    - a path-filtered `content` job runs the real outputs;
    - quiz CI runs everything that needs both halves.
  - **Language completeness:** `content/i18n.toml` lists the islands whose EN must be complete. The check reports every missing EN file, as spec 10 requires, and fails only for listed islands.

- [ ] **Step 1:** Write the five ADRs and the format reference.
- [ ] **Step 2:** Have one complete example master in `docs/content-format.md`, written in both halves with synthetic text. Mark the private half "lives in lambdaria-quiz".
- [ ] **Step 3: Commit.** `docs: content format, assessment format and C0 ADRs 013-017`

**Done when:**
- The five ADRs and the index rows exist.
- `docs/content-format.md` covers every Atlas field listed in the survey, each mapped to a destination (public, private or dropped, with a reason for each dropped one).
- QA checks that list field by field.

### Task 2: Content ids in `shared` and the lesson parser and check (`crates/content`)

**Files:**
- Create `crates/shared/src/content.rs` (ids only).
- Create `crates/content/` with:
  - `Cargo.toml`;
  - `src/lib.rs`;
  - `src/lesson.rs` (types and parser);
  - `src/check.rs`;
  - `src/main.rs` (the CLI);
  - `tests/fixtures/` (a synthetic two-master island).
- Modify the root `Cargo.toml` (members) and `.github/workflows/ci.yml` (content check step).
- Create `content/i18n.toml` (empty list) and `content/core/.gitkeep`.

**Interfaces:**
- `shared::content`:
  - `pub enum Track { Core, Java, Kotlin, Python, JsTs, Go, Rust, CCpp, CSharp, Php, Swift }` (the enum as built; Swift moved to after v1, 2026-12-14);
  - `pub enum Lang { Pt, En }`;
  - `pub struct MasterId(String)`, with validated kebab-case;
  - `pub struct ChapterRef { master: MasterId, index: u8 }`;
  - `pub struct QuestionId(String)`.
  - All derive serde.
- `lambdaria_content::lesson`:
  - `Island`, `Master`, `MasterMeta`, `Chapter`, `IdeFile { name, role: FileRole, body }`;
  - `enum FileRole { Idea, Example, QuizSlot(String) }`;
  - `CodeBlock { track, code, output: Option<String>, notes: BTreeMap<u16, String> }`;
  - `Panel`.
- `lesson::load_tree(root: &Path) -> Result<ContentTree, Vec<ContentError>>`. It collects every error with its file and line, not only the first.
- `check::lessons(tree: &ContentTree, i18n: &I18nStatus) -> Report` checks:
  - unique ids;
  - the order has no gaps;
  - every slot id is unique;
  - PT/EN structure parity;
  - code line-count parity and note line keys within the code;
  - lesson-only length warnings;
  - assessment keys are rejected;
  - EN is complete for the islands listed in `i18n.toml`.
- **CLI:**
  - `lambdaria-content check <content-dir>` exits 1 on errors;
  - `lambdaria-content stats <content-dir> [--json]`.

- [ ] **Step 1: Failing tests.**
  - `parse_fixture_island`;
  - `missing_en_is_reported_not_fatal`;
  - `missing_en_is_fatal_when_listed`;
  - `chapter_count_mismatch_pt_en`;
  - `note_line_outside_code`;
  - `assessment_key_is_rejected`;
  - `duplicate_slot_id`;
  - `ids_must_be_kebab`;
  - `errors_are_collected_with_line_numbers`.
- [ ] **Step 2: Implement.** Teaching comments go at:
  - the `Track` enum (ch. 6);
  - the newtype ids (ch. 5);
  - error collection with `Result` and `Vec<ContentError>` (ch. 9);
  - `BTreeMap` (ch. 8);
  - the `Iterator` chains in the checks (ch. 13);
  - the CLI arguments (ch. 12).
- [ ] **Step 3: CI.** Add a `Content check` step to `ci`: `cargo run -p lambdaria-content --locked -- check content`. The purity check still passes, and `lambdaria-content` is not a dependency of the client.
- [ ] **Step 4: Commit.** `feat(content): lesson format parser and checks`

**Done when:**
- `cargo test -p lambdaria-content` passes.
- `cargo run -p lambdaria-content -- check content` passes on the empty tree.
- `cargo tree -p lambdaria-client | grep lambdaria-content` prints nothing.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 5, 6, 8, 9, 12 (an I/O CLI project), 13.

### Task 3: Assessment format and the cross-repository check (`crates/content`)

**Files:**
- Create `crates/content/src/quiz.rs` (types and parser) and `crates/content/src/cross.rs`.
- Extend `src/main.rs`.
- Add synthetic fixtures in `tests/fixtures/quiz/`. They are invented questions, never Atlas ones.

**Interfaces:**
- `quiz::load_tree(root: &Path) -> Result<QuizTree, Vec<ContentError>>`.
- The types:
  - `Question { id, chapter, kind: QuestionKind, tag: Tag }`;
  - `enum QuestionKind { Choice { answer: u8 }, Bug { line: u16 }, Complete { answer: u8 } }`;
  - `Trap { slot, line, nature }`;
  - `Incident { slot, answer }`;
  - `Boss { id, island, requires: Vec<MasterId>, attacks: Vec<Attack { id, right: TechniqueId }>, phase2: Vec<Question> }`;
  - `enum Tag { Neutral, Track(Track) }`.
- `cross::check(content: &ContentTree, quiz: &QuizTree, i18n) -> Report` checks:
  - every question's chapter exists;
  - every public slot has exactly one trap or incident, and the reverse;
  - answer indexes are within the option count in every language;
  - bug lines are within the code in every language;
  - the option count is the same in PT and EN;
  - every boss's required masters exist;
  - every right technique is taught by one of its required masters;
  - every question has a tag;
  - a question with a code block is tagged with that code's track;
  - the chapter length limits count lesson and questions together, as the Atlas `medir-mestre.js` does: 550 per chapter, 800 per extra, 30 per note.
- **CLI:**
  - `lambdaria-content check-quiz --content <dir> --quiz <dir>`;
  - `lambdaria-content stats --content <dir> --quiz <dir>`;
  - `lambdaria-content pair --quiz <dir> --island <path> --n 10 --seed <u64>`, which prints random questions in PT and EN side by side for QA's parity sample.

- [ ] **Step 1: Failing tests.**
  - `slot_without_trap`;
  - `trap_without_slot`;
  - `answer_out_of_range_in_en`;
  - `option_count_differs_pt_en`;
  - `bug_line_outside_code`;
  - `boss_requires_unknown_master`;
  - `right_technique_not_taught`;
  - `code_question_must_have_track_tag`;
  - `chapter_over_550_words_with_questions`;
  - `pair_is_seeded`.
- [ ] **Step 2: Implement.** Teaching comments go at the `QuestionKind` enum and its `match` (ch. 6 and 19), `HashSet` lookups (ch. 8) and the `Report` `Display` impl (ch. 10).
- [ ] **Step 3: Commit.** `feat(content): assessment format and cross-repository check`

**Done when:** the tests pass, and `check-quiz` on the fixtures reports zero errors, and exactly the expected errors on the broken fixtures.

**Rust Book:** ch. 6, 8, 10, 11, 19 (patterns).

### Task 4: Bootstrap `lambdaria-quiz` (private repository)

**Files (in `e-manuelb/lambdaria-quiz`):**
- `README.md`: what the repository is, that it is private, the tree, and how to run the check locally.
- `.github/workflows/check.yml`.
- `.github/pull_request_template.md`.
- `core/.gitkeep`, `java/.gitkeep`, `import/.gitkeep`.
- No license file: the repository is unpublished. "All rights reserved" goes in the README.

**Behavior of `check.yml`:**
- It runs on push to `main` and on pull requests.
- It checks out this repository.
- It checks out `e-manuelb/lambdaria` at `main`, or at the ref given in the `lambdaria_ref` input of `workflow_dispatch`, so a quiz PR can be tested against an open public PR branch.
- The two checkouts sit side by side, in `lambdaria-quiz/` and `lambdaria/`: the quiz check rejects unknown folders at the quiz root.
- It caches the Cargo build.
- It runs two steps, from the folder that holds both checkouts:
  1. `cargo run --manifest-path lambdaria/Cargo.toml -p lambdaria-content --locked -- check lambdaria/content`;
  2. `cargo run --manifest-path lambdaria/Cargo.toml -p lambdaria-content --locked -- check-quiz --content lambdaria/content --quiz lambdaria-quiz`.

  `check-quiz` runs only the cross check (Task 3), so the lesson format must be checked first.
- It needs no secrets.
- Its logs print ids and counts, not question text.

- [ ] **Step 1:** Create the default branch `main` with the files above. The first commit carries the trailer.
- [ ] **Step 2:** Open a test PR that adds one synthetic broken question. CI must fail. Close it without merging.
- [ ] **Step 3: Commit.** `chore: bootstrap the assessment repository and its check`

**Done when:**
- `gh api repos/e-manuelb/lambdaria-quiz/contents` lists the files.
- The latest `check` run on `main` is green.
- The failing test PR exists and is closed.

**Owner action:** none expected. If the bots' GitHub access cannot push to the private repository, the Tech Lead asks the owner for access before this task.

### Task 5: Atlas snapshot

**Files:**
- In `lambdaria`: create `tools/atlas/export.mjs` and `tools/atlas/README.md`. The README says it is one-shot, how to run it, and that its output must never be committed here.
- In `lambdaria-quiz`: create `import/atlas-snapshot.json` and `import/README.md` (the date, the Atlas path and the export command).

**Behavior:**
- `node tools/atlas/export.mjs <atlas-root> > snapshot.json` loads, for every region except `backup-*`:
  - `mapa.js`: only the region id, name, NPC ids and looks, and the boss list;
  - `mestres-*.js`: the techniques;
  - `capitulos/*.js`, plus `porto/internet-capitulos.js` as `internet-como-funciona`;
  - `chefe*.js`;
  - the master order from `atlas/assets/rpg/mundo.js`.
- The output is sorted, with stable key order, so two runs are byte-identical.
- It reads `.js` files with `require` only, and never runs anything else in the Atlas.
- Add `snapshot.json` and `atlas-snapshot.json` to the public `.gitignore`.

- [ ] **Step 1:** Write the exporter. Run it twice and compare the outputs.
- [ ] **Step 2:** Commit the exporter (public PR) and the snapshot (quiz PR).
- [ ] **Step 3: Commits.** `chore(tools): one-shot Atlas exporter` and `chore: Atlas snapshot of 2026-12-04`

**Done when:**
- Both runs are byte-identical.
- The snapshot holds 14 regions, 128 masters and 17 bosses (14 finals plus the middle bosses `algo-esfinge`, `jvm-golem` and `vale-bean-circular`): `jq '[.regions[].masters|length]|add'` prints 128.
- `git -C lambdaria grep -n "atlas-snapshot" -- ':!tools' ':!.gitignore' ':!docs'` prints nothing (the docs mention the file name; the file itself is never tracked).

### Task 6: The converter (`lambdaria-content convert-atlas`)

**Files:**
- Create `crates/content/src/atlas/` with:
  - `snapshot.rs` (serde types for the snapshot, PT field names kept only here, with a comment explaining why);
  - `ids.rs`;
  - `convert.rs`;
  - `write.rs`.
- Create `crates/content/data/atlas-ids.toml`: the reviewed mapping from Atlas ids (masters, techniques, bosses) to English ids. It is public: ids are not answers.
- Add synthetic snapshot fixtures in `tests/fixtures/atlas/`.

**Behavior:**
- `lambdaria-content convert-atlas --snapshot <file> --content <dir> --quiz <dir> [--only <island>]`.
- It writes PT for every master. For Career, where the source is `{ en, pt }`, it also writes EN.
- Each Atlas field goes to the destination recorded in `docs/content-format.md`.
- Line-keyed notes stay keyed by the same line.
- Trap and incident files become slots in the lesson, with their content in the quiz tree.
- **Initial tags:**
  - a question with a code block gets `tag = "java"`;
  - a question without code gets `neutral`;
  - Task 8 reviews the core ones.
- It writes the island and track metadata, using the island mapping and the order from open question 3.
- Output is deterministic: sorted, stable formatting, and a final newline.
- A field the converter does not know is an error, never silently dropped.

- [ ] **Step 1: Failing tests.**
  - `converts_fixture_master`;
  - `trap_becomes_slot_and_quiz_entry`;
  - `incident_becomes_slot_and_quiz_entry`;
  - `notes_keep_line_numbers`;
  - `bilingual_source_writes_both_langs`;
  - `unknown_field_is_error`;
  - `output_is_deterministic`;
  - `no_assessment_text_in_content_output`.
- [ ] **Step 2: Implement.** Teaching comments go at the serde mapping (ch. 10), the `From` conversions (ch. 10), the `?` chains (ch. 9) and `std::fs` writes (ch. 12).
- [ ] **Step 3: Commit.** `feat(content): Atlas converter`

**Done when:**
- The tests pass.
- On the real snapshot with `--only java/jvm`, into a temporary directory, `check` and `check-quiz` pass with EN missing allowed.
- QA runs that command.

**Rust Book:** ch. 9, 10, 12, 13.

### Task 7: Convert all 128 masters (PT), both repositories

**Files:**
- In `lambdaria`: `content/core/**` and `content/java/**` (PT, plus Career EN).
- In `lambdaria-quiz`: `core/**`, `java/**` and `bosses/**` (PT, plus Career EN).

**Behavior:**
- Run the converter on the full snapshot.
- Add `core/career` to `content/i18n.toml`, since its EN is complete.
- Commit as-is. Any content fix goes in a later, separate `fix(content):` commit.
- The PR bodies include:
  - the `stats` output next to the Atlas counts table;
  - the list of every difference, with its reason;
  - the size of `content/` on disk.

- [ ] **Step 1:** Run the converter. Run `check` and `check-quiz`.
- [ ] **Step 2:** Run it again into a clean checkout. `git status` shows no diff.
- [ ] **Step 3:** Leak check: for a random sample of 200 Atlas `why`, `porque` and `dica` strings, `git grep -F` under `content/` finds nothing. Script it and put the script in the PR.
- [ ] **Step 4: Commits.** `feat(content): convert the Atlas core and Java track (PT)` in each repository.

**Done when:**
- Both CIs are green.
- `stats` matches the counts table (128 masters, 624 chapters, 1,488 + 494 questions, 207 traps, 381 techniques, 17 bosses), or each difference is explained.
- The rerun gives zero diff.
- The leak sample finds nothing.

### Task 8: Tags and language-bound chapters (core)

**Files:**
- Modify the core quiz `meta.toml` files (tags) and, where needed, the core lesson `meta.toml` files.
- Create `docs/content-tagging-c0.md`, a short table: master, chapter, neutral or language-bound, and why.

**Behavior:**
- **Classify every core chapter (spec 7.1):**
  - **neutral:** the text is written once, and only the code blocks vary;
  - **language-bound:** for example `algo-java`, `coding-java-pratico` and `fin-dinheiro`. These keep their Java chapter, tagged `java`, and later tracks add their own per-track chapter.
  - Moves into the Java track follow open question 5.
- **Review each core question's tag:**
  - a question about a language-specific API is tagged `java` even without a code block;
  - a question with a code block whose point is language-neutral stays tagged `java`, because the code is Java.

- [ ] **Step 1:** Generate the candidate list with `stats --by-tag`. Review it, and write the table.
- [ ] **Step 2:** Apply the tags. `check-quiz` passes.
- [ ] **Step 3: Commits.** `docs: C0 core tagging table` (public) and `fix(content): review core question tags` (quiz).

**Done when:**
- Every core chapter appears in the table.
- `stats --by-tag` totals equal the total number of questions.
- QA samples 20 tagged questions with `pair` and agrees with each tag, or reports the mismatches.

### Task 9: Glossary and translation guide

**Files:**
- Create `content/GLOSSARY.md`: PT → EN for recurring terms, the honorifics of the NPC names (Seu, Dona, Mestre, Engenheira …; personal names are kept), the island names, and technical terms that stay in English in both languages.
- Create `content/TRANSLATING.md`:
  - the faithfulness and same-difficulty rules;
  - code identifiers, strings and comments, following open question 1;
  - the same line count;
  - re-running outputs;
  - the length limits;
  - the parity check commands.
- Update `CONTRIBUTING.md` (the lessons section) with links to both files.

- [ ] **Step 1:** Draft the glossary from the 100 most frequent technical nouns in the PT content and from all 381 technique names.
- [ ] **Step 2: Commit.** `docs(content): glossary and translation guide`

**Done when:**
- Both files exist.
- Every island name and every NPC honorific used in the converted content appears in the glossary.
- QA checks this with a grep script given in the PR.

### Task 10: Gap checks ("only asks what was taught before")

**Files:**
- Create `crates/content/src/gaps.rs` and extend `cross.rs`.
- In `lambdaria-quiz`: create `checks/gaps-baseline.toml`.

**Behavior:**
- Port `tools/checar-lacunas.js` (the explanations of traps and questions) and `tools/checar-lacunas-perguntas.js` (the `why` against what was taught plus the question's own context):
  - the same term extraction: backticked tokens and CamelCase or `@Annotation` words, longer than 3 chars;
  - the same "taught so far" accumulation per master and chapter;
  - the same exclusion of the "Ponto extra" tail.
- It runs per language.
- **The baseline:** `--write-baseline` records the current findings, keyed by question id and term, so only a new finding fails the check. An entry is removed when its finding disappears, and the check fails if a baseline entry is stale.
- Prerequisites declared in a chapter's `meta.toml` add the taught text of those chapters, even from another track (spec 6.6).

- [ ] **Step 1: Failing tests.**
  - `term_not_taught_is_reported`;
  - `term_taught_earlier_in_master_is_ok`;
  - `term_from_prerequisite_is_ok`;
  - `baseline_hides_known_finding`;
  - `stale_baseline_entry_fails`;
  - `parity_with_atlas_counts_on_fixture`.
- [ ] **Step 2:** Run it on the converted PT. The finding counts are close to the Atlas tools' 303 and 123; explain any gap in the PR. Write the baseline.
- [ ] **Step 3: Commits.** `feat(content): gap checks with a baseline` (public) and `chore: record the Atlas gap baseline` (quiz).

**Done when:**
- The tests pass, and the quiz CI is green with the baseline.
- A test PR that adds an untaught term to one `why` turns the quiz CI red; it is closed unmerged.

**Rust Book:** ch. 8 (`HashSet`), ch. 13, ch. 11.

### Task 11: Real outputs check for Java examples

**Files:**
- Create `crates/content/src/run.rs` and the `lambdaria-content run-examples <content-dir> [--lang pt|en] [--only <island>]` subcommand.
- Create `.github/workflows/content.yml`.

**Behavior:**
- **For each Java code block with an output:**
  - write it to a temporary directory under its file name;
  - run `java --source 21 <File>.java`, with a classpath built from its Maven deps;
  - compare the normalized stdout with the `output` block, as `tools/conferir-java.js` does (trailing whitespace, final newlines, and stderr only when the expected output shows an exception).
- `std::process::Command` is used with a 30 s timeout per example.
- **Dependencies:** the 39 examples with `deps` resolve their jars with one generated `pom.xml` and `mvn -q dependency:copy-dependencies`, cached in CI.
- **The `content.yml` workflow:**
  - it runs only when `content/**` or `crates/content/src/run.rs` changes;
  - it uses `actions/setup-java` with Temurin 25 (running `java --source 21`), pinned by SHA like the other actions;
  - it caches `~/.m2`.

- [ ] **Step 1: Failing tests.**
  - `normalizes_trailing_whitespace`;
  - `builds_classpath_from_deps`;
  - `timeout_is_reported`.
  
  These are unit tests on the pure helpers; the Java run itself is an integration test marked `#[ignore]` unless `JAVA_HOME` is set.
- [ ] **Step 2:** Run it on all PT examples (≈460). Any mismatch against the Atlas output is reported in the PR; the fix is a separate `fix(content):` commit with the real output.
- [ ] **Step 3: Commit.** `feat(content): real outputs check for Java examples`

**Done when:**
- `content.yml` is green on the PR, with every PT Java example matching.
- The PR states the run time.

**Rust Book:** ch. 12, 9, 16 (only if a thread is used for the timeout).

### Tasks 12–23: EN translation, one batch per task

Each batch task is the same procedure on a different set of masters.

**Files:**
- `en.md` and island `en.toml` in `lambdaria`.
- `en.toml` per master, and the boss `en.toml` files, in `lambdaria-quiz`.

**Procedure (every batch):**
- [ ] **Step 1:** Translate following `content/TRANSLATING.md` and the glossary:
  - lessons, NPC lines, techniques, slots' traps and incidents, questions and the island's bosses;
  - code per open question 1, with the same line count.
- [ ] **Step 2:** Run `run-examples --lang en --only <island>`. Every output is real.
- [ ] **Step 3:** Add the island to `content/i18n.toml`, which makes its EN mandatory from now on.
- [ ] **Step 4:** Run `check`, `check-quiz` and the gap check for EN, then write any EN baseline entries. An EN baseline entry is allowed only where the same finding exists in PT.
- [ ] **Step 5:** Run `pair --n 10 --seed <PR number>`, and paste the output into the quiz PR for QA.
- [ ] **Step 6: Commits.** `feat(content): <island> in English` in each repository.

**Done when (every batch):**
- Both CIs and `content.yml` are green, and the island is listed in `i18n.toml`.
- QA reviews the 10-question `pair` sample for meaning and difficulty parity, and checks that every EN output was produced by `run-examples`.
- If the PR is over about 40k words, the Tech Lead may split it before delegating.

| Task | Batch | Masters | Notes |
|---|---|---|---|
| 12 | java · JVM | 14 | pilot batch: the Tech Lead reviews the glossary use before the next batch starts; bosses `jvm-golem` and `jvm-nullpointer` |
| 13 | java · Spring, part 1 (up to the Bean boss) | 10 | boss `vale-bean-circular`; Spring examples with Maven deps |
| 14 | java · Spring, part 2 | 9 | boss `vale-contexto` |
| 15 | core · Networking, AI and Fintech | 9 | three small islands; bosses `porto-timeout`, `lab-alucinacao`, `fin-incidente` |
| 16 | core · Algorithms, part 1 (up to the Sphinx) | 9 | boss `algo-esfinge` |
| 17 | core · Algorithms, part 2 | 8 | boss `algo-dragao` |
| 18 | core · Algorithms, dojo masters | 8 | boss `dojo-sensei` |
| 19 | core · Delivery | 9 | boss `estaleiro-merge` |
| 20 | core · Data | 8 | boss `biblio-n1` |
| 21 | core · HTTP & Security | 10 | boss `cidadela-impostor` |
| 22 | core · Scale & Observability, and System Design | 14 | bosses `usina-manada`, `metro-black-friday`; may be split in two |
| 23 | core · Architecture | 11 | boss `arq-split-brain` |

Career needs no batch: its EN comes from the Atlas (Task 7). Task 7's QA review covers it.

**Rust Book:** none (content only). The study note for these tasks points to the checks that guard them.

### Task 24: Close C0

**Files:**
- `content/i18n.toml`: every island is listed, and the file says EN is complete for all of C0.
- Update `content/README.md`: the tree, the counts, and attribution ("converted from the Atlas RPG by its author").
- Update `AGENTS.md` (the layout table: `crates/content`, `content/` no longer "planned").
- Update `CHANGELOG.md` and `docs/superpowers/plans/2026-12-03-roadmap.md` (C0 → done).
- Update `docs/adr/003-content-in-git-imported-to-postgres.md` (Consequences: the lesson files and the converter exist now; the importer is still M3).
- Create `docs/manual-tests/c0-content.md`, a checklist that QA reruns when content changes:
  - stats;
  - the leak check;
  - the parity sample;
  - real outputs.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances. `stats` shows 128 masters × 2 languages, and every question and boss in both languages.
- [ ] **Step 2:** Run the leak check from Task 7 over the final tree, now including EN.
- [ ] **Step 3: Commit.** `docs: close C0 (core and Java in PT and EN)`

**Done when:**
- Both CIs and `content.yml` are green on `main`.
- `lambdaria-content stats --content content --quiz ../lambdaria-quiz` reports, for PT and EN alike: 128 masters, 624 chapters, 1,982 questions, 207 traps, 381 techniques and 17 bosses, or the reconciled numbers from Task 7.
- The `deploy-staging` run of the merge commit is green, and staging behaves exactly as after M1 (`docs/manual-tests/m1-presence.md` smoke: two browsers, one walk).

---

**ADRs added in C0:** 013 (content crate), 014 (lesson format), 015 (assessment format and cross-repository check), 016 (Atlas import) and 017 (content checks in CI).

**Owner actions:** none. The owner answered the questions below on 2026-12-04 by accepting every recommendation. No new accounts, secrets or spending are expected. The quiz repository already exists.

**Open choices left to the Dev, and recorded in an ADR:**
- the exact Markdown slot and panel syntax (ADR 014);
- the English id for each Atlas id (`atlas-ids.toml`, reviewed in Task 6's PR);
- the normalization details of the outputs comparison (ADR 017).

## Owner decisions (2026-12-04: every recommendation accepted)

1. **Code in the English lessons.** The Atlas code uses Portuguese identifiers, strings and comments (`EstoqueService`, `"fechando: "`), and line-keyed notes and bug lines depend on the exact lines.
   - **Recommendation:** each language has its own copy of the code. PT keeps the Atlas code verbatim, with outputs that are already real. EN translates identifiers, strings and comments with the same line count, and its outputs are re-run.
   - This keeps the PT conversion faithful, keeps line numbers aligned across languages (duel fairness), and costs one re-run in CI.
   - The alternative was one shared English code copy for both languages. It would force edits to the PT prose wherever it names the identifiers.
2. **A small Node script in the repository.** Reading the Atlas `.js` modules from Rust would need a JavaScript engine as a dependency.
   - **Recommendation:** accept one dependency-free, one-shot Node exporter of about 40 lines in `tools/atlas/`, which turns the Atlas into JSON. Everything else stays in Rust, including the converter.
   - The exporter is never run again after C0.
3. **Order of the core islands.** The spec table lists HTTP & Security first. The Atlas order starts with the basics.
   - **Recommendation:** use the Atlas order: Networking, Algorithms, Delivery, Data, HTTP & Security, Scale & Observability, Architecture, Fintech, AI, System Design, Career.
   - Networking would then be the core's always-open first island, the one guests can play.
4. **Java islands.** The spec's minimum curriculum is eight islands per track and says Java "already exceeds" it, but the Atlas Java content is two regions: JVM with 14 masters and Spring with 19 masters.
   - **Recommendation:** keep the two Atlas regions as the two Java islands in C0, which matches the existing maps and bosses. Tag each master with its curriculum topic in `meta.toml`, so M4 can split the islands later without touching the text.
   - `kotlin-para-java` stays in the Java track for now. The Kotlin track (C5) may reuse it.
5. **Language-bound chapters in the core.** Spec 7.1 says a topic that belongs more to the language moves into the track.
   - **Recommendation:** in C0, no master moves. `algo-java`, `coding-java-pratico`, `fin-dinheiro` and similar ones stay in the core as language-bound, `java`-tagged chapters, listed in Task 8's table.
   - Moving masters would change boss requirements and the Atlas order. It can be decided per case when the Rust track (C1) writes its equivalents.
