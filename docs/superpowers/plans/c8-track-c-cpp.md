# C8 · C/C++ Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot and content tasks to the Conteúdo bot (the content author). The QA Lambdaria bot validates the code tasks (Task 1 and Task 67). The **QA Conteúdo** bot validates every content task (Task 2 onward, except Task 67, including the close). Only Task 67 (the C and C++ highlighter in the IDE) is visual, so the Designer bot reviews only that one.

> **Status:** approved by the Tech Lead 2026-12-14 (tracks C2–C10 delegated to the Tech Lead by the owner on 2026-12-13).

**Goal:** the C/C++ track is playable on staging, in PT and EN. It is **one track that starts in C and moves to modern C++**: C for the machine model (integers, pointers, the heap, undefined behavior, error codes), then C++ for the way backend C++ is written today (RAII, value semantics and moves, the standard library, threads, services). It has 8 islands with 32 masters and one boss per island. Every shown output comes from really running the code with a pinned LLVM toolchain, with AddressSanitizer and UndefinedBehaviorSanitizer on by default. The core masters with Java code also get their C/C++ variants: code blocks, language-bound chapters and the quiz questions that show code. A player on the C/C++ track sees C or C++ everywhere it exists, with syntax colors in the IDE.

**Architecture:**
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` gains a runner behind the ADR 034 `Runner` trait: `crates/content/src/run/c_cpp.rs`. **One runner for both languages, keyed by the fence's info string:** a `c` block is compiled as C23 with `clang`, a `cpp` (or `c++`) block as C++23 with `clang++` and libc++. It uses the LLVM release pinned by version and SHA-256 in a committed `toolchain.toml`, and header-only libraries pinned by version and SHA-256 in a committed `pins.toml` (Task 1). The Java, Rust, Kotlin, Python, JS/TS, Go and shell runners do not change.
  - **Nothing else in the format changes.** The track variants of core files, chapters, questions, traps and incidents already exist (ADR 035, C1 Tasks 3 and 4) and accept any language track. `lesson.rs` already maps the `c`, `cpp` and `c++` info strings to `Track::CCpp` (`track_for_lang`), and `Track::CCpp` serializes as `"c-cpp"` (`crates/shared/src/content.rs`). C8 has no equivalent of C1 Tasks 3 and 4.
- **`server`:** no change. The study session, reviews and boss draws already pick the variant for the player's track (ADR 035).
- **`client`:** one small visual change, Task 67: C and C++ tokenizers in `crates/client/src/ui/ide/highlight.rs`. Today the IDE colors `java`, `kotlin`, `sql`, `bash`, `yaml`, `json` and `log` (plus the languages added by the C1–C5 highlighter tasks), and shows any other language as plain text. C and C++ code are readable without it, so Task 67 never blocks content. The dock, catalog and world map already know `Track::CCpp` (`crates/client/src/ui/dock.rs`, `crates/client/src/render/worldmap.rs`, `crates/client/src/render/worldmap_outlines.rs`, which already plans 8 C/C++ islands), and the locales already name the track (`track-c-cpp = C · C++`).
- **`content/c-cpp/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/c-cpp/` plus `bosses/c-*` and `bosses/cpp-*` (private):** the track, in the same format as `content/rust/` and `content/go/`.
- **No new service and no cost.** The examples run in a new job, `c-cpp-examples`, of the existing `content` workflow, in the public repository, where GitHub-hosted standard runners are free. The libpq examples use the same free PostgreSQL service container as `rust-examples` and `go-examples`.

**Note on `tools/`.** The project rule for new tracks says the runner goes "in `tools/`". On `main`, every runner lives in `crates/content/src/run/` (`java.rs`, `rust.rs`, `kotlin.rs`, `python.rs`, `js_ts.rs`, `go.rs`, `shell.rs`, ADR 034), and ADR 034 says "the next tracks add a file under `run/` and one line in `runners()`". Task 1 follows ADR 034 and the real code: the C/C++ runner is `crates/content/src/run/c_cpp.rs` plus one line in `run::runners()`. The same note is in the C2–C5 plans.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 6.1 (C/C++: stone towers; no official logos or mascots);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, prerequisites from another track, guests on the first island);
- 7.1 (code variants per track, neutral and language-bound chapters, tags, real outputs);
- 7.2 (C · C++ row: "new", own islands "memory, pointers, RAII, build"; minimum curriculum; at least one boss);
- 7.3 (two repositories, CI rules, length limits, translation, the content pipeline writes the content, answers never reach the client);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three);
- 12.4 and ADR 037 (the client `.wasm` ceiling, for Task 67);
- 12.5 (the budget: US$ 5–10 a month);
- 13 (track order).

ADRs 003, 004, 013, 014, 015, 017, 029, 031, 033, 034, 035, 037 and 040.

**Roadmap:** row 7 of `docs/superpowers/plans/2026-12-03-roadmap.md` ("C1…C10 · One track per plan"). This is the C8 plan named `c8-track-c-cpp.md`, as row 7 asks. How the Dev commits it and updates row 7 is in "Committing this plan" below.

**Owner decisions this plan applies:**
- **From C1 (2026-12-07), unchanged:**
  - content tasks go to the Conteúdo bot, and code and tooling tasks go to the Dev;
  - each content PR is paired with its `lambdaria-quiz` PR;
  - PT and EN are written together, in the same PR;
  - every output shown comes from really running the code;
  - the content is original: nothing copied from books, courses, reference sites or compiler documentation text;
  - bosses use the generic figure (M3, open question 6), so no Designer work for bosses.
- **2026-12-13:**
  - **One island per PR.** A track's masters and boss of one island ship as one task and one PR pair (quiz first); core variants stay in batches of 3–5 masters.
  - **Content tracks run in parallel**, five at a time. Another parallel track beyond the five is the owner's decision.
  - **Runner before content.** A new track starts with the Dev task that adds its runner (Task 1 here), with its own CI job. The track's skeleton (Task 2) may go first; masters only after the runner is on `main`.
  - **QA Conteúdo validates every content PR** (both halves of each pair). QA Lambdaria keeps validating code (Tasks 1 and 67 here).
  - **Tracks C2–C10 are the Tech Lead's to decide.** Curriculum, versions, tools and runner choices in this plan are final; no owner review is pending. New spending, another parallel track, and anything in C1 stay with the owner.
  - **Books only as further reading.** A lesson may end with a `[[further_reading]]` list (`docs/content-format.md`, "Further reading"). Lessons, commits, PRs and this plan never present a book as a source. This plan names no book; the Tech Lead sends the further-reading lines with each island task.
- **2026-12-14:** the launch tracks are 10 (Java, Kotlin, Python, JS/TS, Go, Rust, Ruby, C#, C/C++, PHP); Swift moved to after v1. Track numbering: **C6 C#, C7 PHP, C8 C/C++, C9 Ruby**.
- **Autonomy (2026-12-03), unchanged:** the author bot merges after the right QA approves the current heads and CI is green.
- **Lean review (2026-12-07), unchanged:** a small client-only fix may merge on green CI without QA; it still goes to the Designer if it changes the look (applies to Task 67 only if it fits).

## Committing this plan

The Tech Lead does not commit. The Dev commits this file in a **docs-only PR** (no code, no content), as with the C2–C5 plans:
- [ ] Copy this file to `docs/superpowers/plans/c8-track-c-cpp.md`, unchanged except for relative links.
- [ ] In `docs/superpowers/plans/2026-12-03-roadmap.md`, row 7:
  - the "Plan" column gains `C8: [`c8-track-c-cpp.md`](c8-track-c-cpp.md)` after the last C-plan link on `main` (the C6 and C7 plan PRs may land in any order; the second PR to merge rebases and keeps every link);
  - the row's track list and the "Status" column use the 2026-12-14 numbering (C6 C#, C7 PHP, C8 C/C++, C9 Ruby; Swift after v1), if an earlier plan PR has not applied it already; the "Status" column gains "C8: ready (approved by the Tech Lead on 2026-12-14; active from 2026-12-14 by owner decision; runner after C6 and C7)";
  - nothing else in the row or the roadmap changes.
- [ ] Commit: `docs(plans): the C8 C/C++ track plan`, with the project trailer. The PR touches no content and no code, so the CI path filter runs no examples job for it.

## Global Constraints

- **Carried over from M0–M4, C0 and C1–C5:**
  - English in the repository, except translations (`pt.md`, `pt.toml`, the PT island and track files);
  - teaching comments `// Book ch. N (topic): ...` in the Rust code of `crates/` (Tasks 1 and 67 are Rust code: the Rust Book applies there);
  - no hardcoded visible text;
  - no secrets or personal data;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments, and no "Generated with…" lines or session links.
- **Licenses (spec 12.6):** lessons in `content/c-cpp/` are CC BY-SA 4.0 (the existing `content/LICENSE`). Code in `crates/` is MIT OR Apache-2.0. The LLVM toolchain (Apache-2.0 with LLVM exception), the header-only libraries of the pin table (MIT) and libpq (PostgreSQL License) are examples-only tools, never Lambdaria dependencies and never shipped (Decision 6). Anything copyleft in the pin table is rejected.
- **The split between the repositories is absolute (ADR 004, spec 7.3).**
  - No question, option, answer, bug line, `why`, hint, trap code, incident log or boss attack goes into `content/`, into the client, or into this plan.
  - This plan names traps and incidents by **topic only**.
  - Test fixtures stay synthetic.
- **Done means, for the code tasks (Tasks 1 and 67):**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci` pass;
  - `content.yml` passes with every job green (the existing ones and `c-cpp-examples`);
  - every PR states the `.wasm` size (ADR 037). Task 1 changes no client code, so the size is unchanged; Task 67 states its growth.
- **Done means, for content tasks:**
  - `ci` passes (`lambdaria-content check content`);
  - `content.yml` passes (real outputs, PT and EN). With the CI path filter, a PR that only touches `content/c-cpp/` runs `content check`, `check-quiz` and `c-cpp-examples` only; a core batch runs every examples job, which is correct, because core files carry every track's variants;
  - the quiz `check` passes (cross references, full lengths, gaps), run against the public branch.
- **No baseline growth.** New content adds no entry to `checks/gaps-baseline.toml` or `checks/length-baseline.toml`. A finding is fixed in the text, by teaching the term or declaring a prerequisite (ADR 017).
- **Atlas sizes.** A chapter is at most 550 words and the extra at most 800, lesson and questions counted together. A note is at most 30 words. Every limit holds in PT and in EN.
- **Code in lessons:**
  - **The LLVM release pinned in Task 1** (LLVM 23.1, exact patch in `toolchain.toml`), the C standard library of the pinned runner image (glibc of Ubuntu 24.04), libc++ from the same LLVM release, and only libraries from Task 1's pin table.
  - **Two languages, one track.** A `c` block is C23 (`-std=c23`) and its file ends in `.c`; a `cpp` block is C++23 (`-std=c++23 -stdlib=libc++`) and its file ends in `.cpp`. Islands 1 and 2 are C only. From island 3 on, a master is C++ unless its id starts with `c-` (C masters: `c-error-codes-and-cleanup`, `c-sockets-and-file-descriptors`). A C++ lesson may show a short C block for contrast, never the other way round before island 3.
  - **Each language has its own copy** (C0 decision 1).
    - PT code uses Portuguese identifiers, strings and comments, in ASCII (no accents). C23 and C++ accept some Unicode identifiers, but ASCII keeps file names, compiler messages and greps portable.
    - EN code uses English ones.
    - Both copies have the same line count, line for line.
    - Each output is produced by running its own copy.
  - **Naming.** C uses `snake_case` for functions and variables and `UPPER_CASE` for macros and enum constants. C++ uses `snake_case` for functions, variables and members (as the standard library does) and `PascalCase` for user types (`class Pedido`, `struct Order`). File names are `snake_case.c` / `snake_case.cpp`, lowercase. PT and EN names differ like the Rust stems do.
  - **One file per example.** A runnable example is one `.c` or `.cpp` file with `main`. Headers (`.h`, `.hpp`), multi-file programs, `Makefile`s and `CMakeLists.txt` are shown as `text`, `c`, `cpp` or `cmake`-free `text` blocks **without an output**; what the build does is taught in prose, and island 8 runs nothing but single files.
  - **`clang-format`-clean.** Every C and C++ block is formatted by the committed `.clang-format` (Task 1). The runner checks it and fails the example otherwise, except a compile-error example whose point is a syntax error.
  - **Warning-free where it teaches.** From island 2 on, every run and test example compiles without a single warning under `-Wall -Wextra` (the runner checks stderr of the build), except examples in compile mode, whose point is the diagnostic.
  - **Deterministic programs only:**
    - no printed addresses (`%p`, `std::cout << ptr`), no `sizeof` of a type whose size the lesson does not explain as "on x86-64 Linux (LP64)";
    - `unordered_map`/`unordered_set` iteration order never feeds output unsorted; copy to a `vector` and sort, or use `std::map`;
    - no thread interleaving in output: join first, then print in a fixed order;
    - a wall-clock timeout in an example has a margin of at least 20 times; no `time()`, `clock()` or `std::chrono` values in output; no `rand()` and no `std::random_device`; a `std::mt19937` with a fixed seed is allowed (the engine is specified; distributions are libc++'s, which is pinned);
    - no network beyond loopback (`127.0.0.1`, port 0 with `getsockname`, never printing the port) and the local PostgreSQL service;
    - no files outside the run's working directory (`mkstemp` / `std::filesystem::temp_directory_path()` paths are never printed).
  - **Undefined behavior is shown on purpose, and always named by a sanitizer.** An example whose point is UB runs in the default sanitized mode, so the output is the sanitizer's report. An example that shows what the optimizer does with UB (optimized mode, below) is always paired, in the same chapter, with the sanitized run of the same code, so the player sees both the surprising result and its cause.
  - An output that truly cannot be the same on every machine goes into `crates/content/data/run-examples-varies.toml` with `track = "c-cpp"` and its reason, as ADR 017 allows. QA Conteúdo rejects any other entry.
  - **Servers are exercised in-process.** A server example starts the server on a thread, talks to it from `main` over loopback, stops it and exits on its own. A server that listens forever is shown without an output.
  - **Build-system and package-manager commands are never run by examples.** `cmake`, `make`, `vcpkg`, `conan`, `apt` and `pkg-config` lines are shown as `bash` blocks without an output (the libpq `pkg-config` inside an allowed command is the exception, below).
- **Ids.**
  - Master, technique, island and boss ids are English kebab-case and unique across the whole tree (both repositories). `check content` requires an island id equal to its folder name and unique across all tracks (`docs/content-format.md`).
  - **The track id is `c-cpp`.** It is the id `Track::CCpp` already serializes to (`crates/shared/src/content.rs`); `content/` and `content/i18n.toml` have no C/C++ track yet (checked 2026-12-14).
  - **Every island, master and boss id starts with `c-` or `cpp-`:** `c-` for C islands and C masters, `cpp-` for the rest. Island refs are `c-cpp/<island-id>` (Choice 3).
  - **No taken `c-` or `cpp-` id.** Nothing in `content/` (tracks `core`, `java`, `rust`, `kotlin`, `python`, `js-ts`, `go`) or `lambdaria-quiz/bosses/` (41 bosses) uses a `c-` or `cpp-` id on `main` today (checked 2026-12-14). The C6 C#, C7 PHP and C9 Ruby plans use the `csharp-`, `php-` and `ruby-` prefixes.
  - **Taken technique ids** close to C/C++ topics: `try-with-resources`, `bounded-queue`, `bounded-cache`, `lru-cache`, `injectable-clock`, `cancel-on-timeout`, `idempotency-key`, `newtype-for-look-alike-values` and the ones planned in C1–C7. Technique ids are chosen in each master's checklist item; `check content` rejects a duplicate, and the author picks a distinct id (technique ids need no prefix).
  - Ids are never renamed once merged (ADR 029).
- **Tags.** Every question of a C/C++ track master is tagged `c-cpp` and has `lang = "c"` or `lang = "cpp"` when it shows code.
- **Two repositories per content task.**
  - One PR in each, linked in both bodies.
  - **QA Conteúdo** validates both halves. Its verdict names both head SHAs.
  - **Merge order:** the **quiz PR first**, then the public PR right away, after QA Conteúdo approves both current heads and every CI is green. A public half merged before its quiz half fails the staging import, and the deploy stops (`docs/deploy.md`, "The import step").
  - While the public PR is open, the quiz PR's CI runs through `workflow_dispatch` with `lambdaria_ref` set to the public branch.
  - After both merges, re-run the quiz `check` on `main`. The Tech Lead checks `deploy-staging` for the public merge commit.
- **Merges** follow the owner's autonomy rule. The Dev merges Tasks 1 and 67 after QA Lambdaria (and, for Task 67, the Designer) approve the current head. Conteúdo merges each content pair after QA Conteúdo approves both current heads. A merged SHA must equal the approved head; a push after the approval needs a new verdict.
- **Dependencies (spec 16).** Each new dependency of a crate in `crates/` is justified in its PR. Task 1 needs none beyond what `crates/content` has (it already depends on `sha2` or an equivalent through earlier runners; if not, the Dev justifies one). The libraries of the pin table are not dependencies of Lambdaria.
- **References are cited, not copied.** Lessons cite cppreference by page title ("see cppreference, \"std::expected\""; PT: "veja o cppreference, \"std::expected\""), the C and C++ standards by clause title ("C23, \"Signed integers\""), the Clang documentation by page title ("Clang docs, \"AddressSanitizer\""), the C++ Core Guidelines and the SEI CERT C rules by rule id (`R.1`, `INT32-C`), POSIX functions by their page in The Open Group Base Specifications (`accept`), and the PostgreSQL docs by section ("libpq, \"Command Execution Functions\""), without quotes and without version-bound links.

## Review Focus

1. **Answer leakage.** `check content` rejects assessment keys. QA Conteúdo greps every content PR's public diff for the quiz PR's `why` and `hint` strings. Nothing assessing appears in `content/`.
2. **Real outputs.** Every `output` block in `content/c-cpp/**`, and every `c`/`cpp` block of the core, is matched by `run-examples` on the pinned toolchain. QA Conteúdo reruns one master locally from a clean checkout. Sanitizer reports stay short: the example fails close to `main`, so the report shows two or three frames of the example's file.
3. **Fairness.** The gap checks pass with no new baseline entry, in the `c-cpp` pass of `check-quiz` too (ADR 035 runs it once per track). Every boss's right techniques are taught by its required masters. Prerequisites from the core are declared where a chapter builds on them.
4. **PT/EN parity.** Same chapters, files, slots, line counts, note lines, question ids, option counts and answers. QA Conteúdo reviews the 10-question `pair` sample of each PR.
5. **Originality.** QA Conteúdo spot-checks 3 paragraphs per master with a web search for exact phrases, and rejects any copied passage. Code examples are written for the lesson, not copied from cppreference, compiler documentation, tutorials or library READMEs. The Atlas has no C or C++ master to convert (Choice 13).
6. **Not a transliteration, and not "C with classes".** C examples are idiomatic C23 (checked return values, explicit lengths next to pointers, one owner per allocation, `goto cleanup` for error paths, `<stdint.h>` types, C23 `bool`, `nullptr` and `constexpr`). C++ examples are idiomatic modern C++: RAII for every resource, no naked `new`/`delete` outside the lesson that explains them, value types and the rule of zero, `std::unique_ptr` for ownership, standard algorithms and ranges over hand loops where they read better, `std::string_view`/`std::span` for non-owning parameters, `const` by default, no `using namespace std;` at file scope, no `printf` in C++ after island 3 (`std::print`/`std::println`, C++23). QA Conteúdo rejects a C++ block that a reviewer could turn back into the Java original line by line, unless the lesson's point is the comparison itself.
7. **Sanitized by default.** Every example runs with ASan and UBSan unless its mode says otherwise (Task 1). A lesson that claims code is safe must have run it sanitized.
8. **Track variants of the core.** Java, Rust, Kotlin, Python, JS/TS and Go players see exactly what they saw before. A C/C++ player sees the C/C++ variant where it exists, and the original with the existing notice where it does not. Progress, review and question ids are unchanged.

## Curriculum

Eight islands covering spec 7.2's eight curriculum topics. Spec 7.2's own C · C++ islands ("memory, pointers, RAII, build") are all covered: memory and pointers in island 2, RAII in islands 3 and 4, build in island 8.
- Each master has 5 chapters: 4 required plus 1 extra. A master may have 4 (3 + extra) when the topic is small.
- Each master teaches 3 techniques. The list under each boss gives their **names**; the ids are chosen in the master's task.
- `topic` in each master's `meta.toml` is the curriculum topic in the table (per master, as `docs/content-format.md` allows).

| Order | Island id | EN name | PT name | `topic` | Masters | Boss |
|---|---|---|---|---|---|---|
| 1 | `c-fundamentals` | C Fundamentals | Fundamentos de C | `fundamentals` | 4 | `c-silent-overflow` |
| 2 | `c-pointers-and-memory` | Pointers, Memory & Undefined Behavior | Ponteiros, Memória e Comportamento Indefinido | `types-memory` | 4 | `c-dangling-pointer` |
| 3 | `cpp-resources-and-errors` | Errors, Cleanup & RAII | Erros, Limpeza e RAII | `errors` | 4 | `cpp-leaked-handle` |
| 4 | `cpp-values-and-ownership` | Values, Moves & Smart Pointers | Valores, Moves e Smart Pointers | `types-memory` | 4 | `cpp-dangling-view` |
| 5 | `cpp-stl-and-generics` | Containers, Algorithms & Templates | Contêineres, Algoritmos e Templates | `collections-generics` | 4 | `cpp-invalidated-iterator` |
| 6 | `cpp-concurrency` | Threads, Locks & Atomics | Threads, Locks e Atômicos | `concurrency` | 4 | `cpp-racing-counter` |
| 7 | `cpp-backend` | Backend: Sockets, HTTP, JSON & PostgreSQL | Backend: Sockets, HTTP, JSON e PostgreSQL | `backend` | 4 | `cpp-unbounded-request` |
| 8 | `cpp-build-and-performance` | Build, Tooling & Performance | Build, Ferramentas e Desempenho | `testing-tooling` (01–03), `runtime-performance` (04) | 4 | `cpp-heisenbug` |

**Why this order differs from the plain topic order.** C and C++ are one track, and the language changes in the middle. The order follows what each step needs:
- **C first (islands 1–2).** Integers, pointers, arrays, strings, the heap and undefined behavior are the machine model every later island stands on, and C shows them without abstractions.
- **Errors bridge into C++ (island 3).** The island opens with C's error codes and `goto cleanup`, shows how error paths leak, and then introduces C++ classes, destructors and RAII as the answer, followed by exceptions and `std::expected`. RAII is the reason C++ exists in backends, so it comes as early as possible.
- **Ownership before containers (island 4 before island 5).** Copies, moves, smart pointers and non-owning views are needed to understand containers, iterator invalidation and templates.
- **`types-memory` has two islands** (C memory in 2, C++ ownership in 4), and **island 8 covers two topics** (build and testing, then performance), so all eight spec topics are covered in eight islands.
- **Shell, processes and signals** are taught by the core Linux island (`content/core/linux/`); C/C++ masters declare its masters as prerequisites instead of reteaching them.

The PT names are proposals. Conteúdo adds them to `content/GLOSSARY.md` in Task 2 and may refine them there.

### 1 · `c-fundamentals` (always open; guests can play it)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `c-first-program` | From source file to running program | `main`, `printf` and `fprintf(stderr, ...)`, return value as exit code, the default compile-and-run command read flag by flag, compiler errors and warnings as the first teacher, preprocess–compile–link as a picture. |
| 02 | `c-types-and-integers` | Types, integers and conversions | `int`/`long` sizes on LP64, `<stdint.h>` fixed widths, signed overflow is UB (UBSan report), unsigned wraparound is defined, integer promotions and the usual arithmetic conversions, signed/unsigned comparison, C23 `bool`, `nullptr`, `constexpr`, `<stdckdint.h>` checked arithmetic. |
| 03 | `c-functions-and-linkage` | Functions, headers and linkage | Declarations vs definitions, prototypes, pass by value, headers and include guards (shown), `static` and `extern`, internal vs external linkage, the "undefined reference" link error (compile mode), `static` locals. |
| 04 | `c-structs-enums-and-macros` | Structs, enums, unions and the preprocessor | Structs and designated initializers, enums with a fixed underlying type (C23), tagged unions, `typedef`, `#define` pitfalls (missing parentheses, double evaluation), `static_assert`, `enum` instead of magic numbers. |

**Boss `c-silent-overflow`, "The Silent Overflow".** Techniques in play:
- Read the first compiler diagnostic first;
- Errors to stderr, with a non-zero exit code;
- Compile with `-Wall -Wextra` and fix every warning;
- Fixed-width types for sizes on the wire;
- Checked arithmetic with `ckd_add` and `ckd_mul`;
- Never compare signed with unsigned;
- Unsigned only for bits and sizes, not for "never negative";
- A prototype before every call;
- `static` for file-private functions;
- Designated initializers for structs;
- Parenthesize every macro argument;
- `static_assert` for layout assumptions.

### 2 · `c-pointers-and-memory`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `c-pointers-and-arrays` | Pointers and arrays | `&` and `*`, pointer arithmetic, arrays decay to pointers, `sizeof` of an array vs a parameter, pointer plus length, `const` pointers and pointers to `const`, `nullptr` checks, out-of-bounds reads (ASan `stack-buffer-overflow`). |
| 02 | `c-strings-and-buffers` | Strings and buffers | NUL-terminated strings, `strlen` cost, `strcpy`/`strcat` overflows, `snprintf` with a truncation check, `memcpy` vs `memmove`, format-string bugs (`-Wformat-security`), lengths that come from input. |
| 03 | `c-heap-allocation` | The heap: malloc and free | `malloc`, `calloc`, `realloc` and the lost-pointer pitfall, `free` and one owner per allocation, use-after-free and double free (ASan), leaks (LeakSanitizer), `n * size` overflow and `calloc`/`ckd_mul`, ownership written in the function's contract. |
| 04 | `c-undefined-behavior` | Undefined behavior | UB vs implementation-defined vs unspecified, the optimizer assumes no UB (optimized run next to its sanitized twin), uninitialized reads, strict aliasing, unsequenced modifications, overflow checks the compiler deletes, the sanitizers as the safety net. |

**Boss `c-dangling-pointer`, "The Dangling Pointer".** Techniques in play:
- Pass a length with every pointer;
- `const` for data a function only reads;
- Check for `nullptr` at the boundary;
- `snprintf` and check for truncation;
- Never a user string as a format;
- `memmove` when regions may overlap;
- Check every allocation;
- `realloc` into a temporary;
- One owner frees, once;
- Set a pointer to `nullptr` after `free` when it lives on;
- Overflow-checked size computations;
- Run tests under ASan and UBSan.

### 3 · `cpp-resources-and-errors`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `c-error-codes-and-cleanup` | Error codes, errno and cleanup in C | Return codes, `errno` and `strerror`, checking `fopen`/`fwrite`/`fclose`, `goto cleanup` with one exit, error paths that leak (LeakSanitizer), why this scales badly. |
| 02 | `cpp-classes-and-raii` | From C to C++: classes and RAII | `clang++` and C++23, classes, constructors and destructors, destruction at the end of scope, a `FILE*` wrapper, `std::unique_ptr` with a custom deleter, deleted copy operations, the rule of zero, `explicit`, `std::println`. |
| 03 | `cpp-exceptions-and-safety` | Exceptions and exception safety | `throw` and `catch` by reference, stack unwinding runs destructors, the `std::exception` hierarchy, `noexcept` and `std::terminate`, a throwing destructor, the basic, strong and nothrow guarantees, codebases built with `-fno-exceptions`. |
| 04 | `cpp-expected-and-error-codes` | Optional, expected and error codes | `std::optional`, `std::expected` (C++23) and its `and_then`/`transform`/`or_else`, `std::error_code` and `std::errc`, `[[nodiscard]]`, choosing exceptions or `expected` per layer. |

**Boss `cpp-leaked-handle`, "The Leaked Handle".** Techniques in play:
- Check the return value of every call;
- Save `errno` before the next call;
- Check `fclose` after writing;
- One cleanup label, resources released in reverse;
- Wrap every resource in a class;
- `unique_ptr` with a deleter for C handles;
- The rule of zero;
- Catch by `const` reference;
- Destructors never throw;
- Strong guarantee by building first, then swapping;
- `std::expected` for failures callers must handle;
- `[[nodiscard]]` on results that must be checked.

### 4 · `cpp-values-and-ownership`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `cpp-values-and-references` | Values, references and copies | Value semantics, references and `const&`, references vs pointers, copy constructor and copy assignment, object slicing, the rule of three and five, `= default` and `= delete`. |
| 02 | `cpp-move-semantics` | Move semantics | Rvalue references, `std::move` is only a cast, the moved-from state, use-after-move (clang-tidy mode), guaranteed copy elision and return by value, `noexcept` moves and `std::vector` growth, forwarding references as a first look. |
| 03 | `cpp-smart-pointers` | Smart pointers | `std::unique_ptr` and `std::make_unique`, `std::shared_ptr`, `std::make_shared` and the reference count, `std::weak_ptr` and the cycle leak (LeakSanitizer), raw pointers and references as non-owning, passing ownership in signatures. |
| 04 | `cpp-views-and-lifetimes` | Views and lifetimes | `std::string_view` and `std::span`, dangling views of temporaries (ASan `heap-use-after-free` / `stack-use-after-return`), returning a reference to a local (`-Wreturn-stack-address`), lambdas capturing by reference that outlive the scope, `[[clang::lifetimebound]]`. |

**Boss `cpp-dangling-view`, "The Dangling View".** Techniques in play:
- `const&` for large read-only parameters;
- Never slice a polymorphic object;
- `= delete` copies a type must not have;
- Return by value and trust elision;
- Never use a moved-from object but to assign or destroy it;
- `noexcept` on move operations;
- `unique_ptr` by default, `shared_ptr` only for shared ownership;
- `weak_ptr` to break cycles;
- Raw pointers never own;
- `string_view` and `span` only for parameters, not storage;
- Capture by value in callbacks that outlive the scope;
- Never return a reference to a local.

### 5 · `cpp-stl-and-generics`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `cpp-sequence-containers` | Sequence containers and invalidation | `std::vector` (size, capacity, growth, `reserve`), `std::array`, `std::deque`, `std::string`, iterator and reference invalidation (ASan report), `at` vs `[]` and libc++ hardening mode, `std::erase_if`. |
| 02 | `cpp-associative-containers` | Maps, sets and hashing | `std::map`/`std::set` ordered, `std::unordered_map` and unspecified order, a custom hash, `std::flat_map` (C++23), `operator[]` inserting a default, `try_emplace`, `contains`, heterogeneous lookup. |
| 03 | `cpp-algorithms-and-ranges` | Algorithms and ranges | `<algorithm>` over iterator pairs, `std::ranges` algorithms, views (`filter`, `transform`, `take`) and laziness, `std::ranges::to` (C++23), lambdas as predicates, comparators that must be a strict weak order. |
| 04 | `cpp-templates-and-concepts` | Templates and concepts | Function and class templates, instantiation and why templates live in headers, concepts and `requires` (C++20), abbreviated templates with `auto`, readable constraint errors (compile mode), `constexpr` and `consteval`, variadic templates as an idea. |

**Boss `cpp-invalidated-iterator`, "The Invalidated Iterator".** Techniques in play:
- `reserve` when the size is known;
- Never keep an iterator across a `push_back`;
- `std::erase_if` instead of erase in a loop;
- Hardened libc++ in debug and test builds;
- Sort before printing an unordered container;
- `try_emplace` instead of `operator[]` for lookups;
- `std::map` when order matters;
- A range algorithm instead of a raw loop;
- A comparator that is a strict weak order;
- A concept for every template parameter;
- `constexpr` for compile-time tables;
- Templates for algorithms, virtual functions for runtime choice.

### 6 · `cpp-concurrency`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `cpp-threads-and-data-races` | Threads and data races | `std::thread`, `join` and `detach`, `std::jthread` that joins itself, a data race is UB, the ThreadSanitizer report (race mode), sharing by `const` read-only data, C11 `<threads.h>` as a contrast. |
| 02 | `cpp-mutexes-and-condition-variables` | Mutexes and condition variables | `std::mutex`, `std::lock_guard`, `std::scoped_lock` for several locks, lock-order deadlocks (TSan `lock-order-inversion`), `std::condition_variable` with a predicate and spurious wakeups, a bounded queue. |
| 03 | `cpp-atomics-and-memory-order` | Atomics and the memory model | `std::atomic`, `fetch_add` and `compare_exchange_weak`, `memory_order_seq_cst`, acquire/release publication, relaxed counters, false sharing as an idea, why lock-free is rarely the first choice. |
| 04 | `cpp-tasks-and-cancellation` | Tasks, futures and cancellation | `std::async` and its launch policy, `std::future` and `std::promise`, exceptions crossing threads through a future, a fixed thread pool over a bounded queue, `std::stop_token` cooperative cancellation, graceful shutdown. |

**Boss `cpp-racing-counter`, "The Racing Counter".** Techniques in play:
- `jthread` so no thread is forgotten;
- Run tests under ThreadSanitizer;
- A mutex guards data, not code;
- `scoped_lock` for more than one mutex;
- One global lock order;
- Wait on a condition variable with a predicate;
- Notify after changing the state under the lock;
- `std::atomic` for shared counters;
- Acquire/release to publish data;
- A bounded queue for backpressure;
- `stop_token` in every worker loop;
- Join every worker on shutdown.

### 7 · `cpp-backend`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `c-sockets-and-file-descriptors` | Sockets and file descriptors in C | `socket`, `bind` to `127.0.0.1:0`, `listen`, `accept`, `connect`, `getsockname`, partial reads and writes in a loop, `EINTR`, closing descriptors and fd leaks, `SO_RCVTIMEO`, `poll`/`epoll` as an idea (server thread and client in one program). |
| 02 | `cpp-http-with-httplib` | HTTP services with cpp-httplib | A cpp-httplib server on a thread and a client in `main`, routes and status codes, read/write timeouts, `set_payload_max_length`, a pre-routing handler as middleware, the server's thread pool, stopping cleanly. |
| 03 | `cpp-json-and-untrusted-input` | JSON and untrusted input | nlohmann/json parsing with exceptions vs the non-throwing `parse` and `accept`, `from_json`/`to_json` for a struct, validating after parsing, size limits, a length-prefixed binary message parsed safely (overflow in length fields as a security bug). |
| 04 | `cpp-postgres-with-libpq` | PostgreSQL with libpq | `PQconnectdb` from `DATABASE_URL`, `PQexecParams` with `$1` vs string concatenation (SQL injection), `PQresultStatus` and `PQerrorMessage`, RAII wrappers for `PGconn` and `PGresult`, `BEGIN`/`COMMIT`/`ROLLBACK`, a statement timeout, pooling as an idea. |

**Boss `cpp-unbounded-request`, "The Unbounded Request".** Techniques in play:
- Loop until every byte is read or written;
- Retry on `EINTR`;
- Close every descriptor on every path;
- A timeout on every socket;
- Limit the request body;
- Timeouts on the HTTP server;
- Validate after parsing;
- Check a length field before trusting it;
- Placeholders, never concatenated SQL;
- RAII for every libpq handle;
- One transaction per use case, rolled back on error;
- A statement timeout on every query.

### 8 · `cpp-build-and-performance`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `cpp-builds-and-cmake` | Builds, linking and CMake | Translation units, object files and the linker, static vs shared libraries, ODR violations, `CMakeLists.txt` targets and `target_link_libraries` (shown), `compile_commands.json`, dependencies with FetchContent, vcpkg or Conan (shown), warnings and hardening flags (`-D_FORTIFY_SOURCE=3`, `-fstack-protector-strong`, PIE). |
| 02 | `cpp-unit-tests-with-doctest` | Unit tests | doctest test cases and subcases, `CHECK` vs `REQUIRE`, table-style tests, testing through a seam (an interface or a function parameter), a fake clock, tests run under ASan and UBSan, CTest in CI as an idea. |
| 03 | `cpp-sanitizers-and-static-analysis` | Sanitizers, Valgrind and static analysis | ASan, UBSan, TSan and MSan and which builds they need, Valgrind memcheck (valgrind mode), clang-tidy checks (tidy mode), `-Werror` in CI, fuzzing with libFuzzer (shown, never run), a CI matrix. |
| 04 | `cpp-performance-and-memory-layout` | Performance and memory layout | `sizeof`, alignment and padding, field order, cache lines, contiguous vs node-based containers, counting allocations with a replaced `operator new`, `-O0` vs `-O2`, inlining, measuring with `perf` as an idea (no printed timings). |

**Boss `cpp-heisenbug`, "The Heisenbug".** Techniques in play:
- One definition per symbol;
- Targets and `target_link_libraries`, not global flags;
- Pin dependency versions;
- Hardening flags in release builds;
- A test for every bug fixed;
- A seam instead of a real clock or network;
- Sanitizer builds in CI;
- Valgrind when sanitizers cannot run;
- clang-tidy with a curated check list;
- Order fields to avoid padding;
- Count allocations in hot paths;
- Contiguous containers first.

---

### Task 1: C/C++ runner for real outputs (Dev; QA Lambdaria)

**Why:** ADR 034 made `run-examples` a set of runners behind a trait; C2–C5 and the core Linux island added Kotlin, Python, JS/TS, Go and shell. A C or C++ example needs its own: a pinned compiler and standard library, sanitizers that turn undefined behavior into a readable report, pinned header-only libraries with checksums, a build cache, a compile-diagnostics mode, an optimized mode, a race mode, a Valgrind mode, a clang-tidy mode and a test mode. The Atlas never ran C or C++, so every output in this track is new.

**Queue:** this task goes ahead of the Dev's milestone work after the C6 and C7 runners (see "Order and parallel work"), after any runner task already queued for C6 C# and C7 PHP, one at a time. It reuses whatever earlier runners moved into `run/mod.rs` (database helpers, normalization, the toolchain check, the scope script).

**Files:**
- Create `crates/content/src/run/c_cpp.rs`, and add `CCppRunner` to `run::runners()` and `pub use` in `crates/content/src/run/mod.rs` (and the module list in its header comment).
- Create `crates/content/data/c-cpp-examples/`:
  - `toolchain.toml`: the LLVM release (`version = "23.1.<patch>"`), the asset URL (`https://github.com/llvm/llvm-project/releases/download/llvmorg-<version>/LLVM-<version>-Linux-X64.tar.xz`) and its SHA-256; the runner image (`ubuntu-24.04`); the expected Valgrind `major.minor` and libpq major from that image's packages;
  - `pins.toml`: one entry per library: name, version, download URL of the single header (or the release archive and the header path inside it), SHA-256, SPDX license, and the headers it puts under `include/`;
  - `.clang-format`: the house style (based on `LLVM`, `IndentWidth: 4`, `ColumnLimit: 100`, `PointerAlignment: Left` for C++ and C alike), with a comment header;
  - any small helper the Dev's design needs, with a comment header.
- Modify:
  - `crates/content/src/varies.rs` (`track = "c-cpp"` accepted);
  - `crates/content/src/main.rs` (`--track c-cpp` in the parser, the usage text and the error message; a test that expects `--track c-cpp` to fail is changed to expect success);
  - `crates/content/tests/it/run.rs`;
  - synthetic fixtures under `crates/content/tests/fixtures/` (a `c-cpp-content` tree, like the Go one).
- Modify `.github/workflows/content.yml` and `.github/scripts/content-scope.sh` (with its test): the new job `c-cpp-examples`, `c-cpp` in `TRACKS` and in the track pattern, its two outputs in the `scope` job, the header comment, and `--skip ccpp_` in the other jobs' test steps.
- Update `docs/adr/034-per-language-example-runners.md` with a dated section "C and C++ (C8 Task 1, <date>)" (Choice 11), and its row text in `docs/adr/README.md` if the title changes.
- Update `docs/content-format.md` ("Real outputs", and `files.deps`/`files.command` for C and C++) and `content/TRANSLATING.md` (C and C++ code rules: ASCII identifiers in PT, the naming conventions, file extensions per info string).

**Interfaces:** the ADR 034 trait, unchanged:
```rust
pub trait Runner {
    fn track(&self) -> Track;
    fn check_toolchain(&self) -> Result<(), RunError>;
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError>;
    fn run(&self, index: usize, example: &Example, dir: &Path, timeout: Duration)
        -> Result<Verdict, RunError>;
}
```
- `CCppRunner::track()` returns `Track::CCpp`. The runner reads the example's info string (`c` or `cpp`/`c++`) to pick the language; a `c` block whose file does not end in `.c`, or a `cpp` block whose file does not end in `.cpp`, stops the run.
- `collect` already takes every block whose track has a runner, including core file variants (ADR 035). No change to `Example` is expected; if the info string is not reachable from `Example`, the Dev adds it and records why.
- If the trait must change, the Dev changes it for every runner in this PR and records why in the ADR section.

**Behavior of the C/C++ runner:**
- **The toolchain.**
  - **LLVM 23.1** (Apache-2.0 with LLVM exception), the official release archive `LLVM-<version>-Linux-X64.tar.xz` from the `llvm/llvm-project` GitHub release, verified by the SHA-256 in `toolchain.toml`. It brings `clang`, `clang++`, `clang-format`, `clang-tidy`, the compiler-rt sanitizer runtimes and libc++. **Before writing code, the Dev confirms that the archive contains libc++ (headers and `libc++.so`/`libc++abi.so` for `x86_64-unknown-linux-gnu`), the sanitizer runtimes, `clang-tidy` and `clang-format`.** If one is missing, the fallback is the `apt.llvm.org` packages for `noble` at the same `23.1` release (`clang-23`, `clang-tidy-23`, `clang-format-23`, `libc++-23-dev`, `libc++abi-23-dev`, `libclang-rt-23-dev`), with `check_toolchain` comparing the exact `clang --version` and the ADR recording why.
  - **The C library and system tools** come from the pinned runner image, `ubuntu-24.04` (glibc 2.39, Valgrind 3.22, `libpq-dev` 16, `pkg-config`), as the shell runner pins its bash. `check_toolchain` fails, naming the expected release, if `clang --version` is not the pinned version, if Valgrind's `major.minor` or libpq's major differ, or if the run is not on x86-64 Linux.
  - **libc++, not libstdc++,** for C++: the standard library is then pinned by the same archive as the compiler, so container growth, `std::format` output, hash and distribution behavior and hardening messages do not change with the image.
  - **No hidden flags.** The runner adds nothing to the shown command except what the environment needs to find the pinned toolchain (`PATH`, and the library path of libc++ through `LD_LIBRARY_PATH` or an rpath, the Dev's choice, recorded in the ADR). Compiler messages are those of the pinned release, so a reader with the same LLVM release prints the same text.
- **The version policy** (the same as the other runners, ADR 034): the toolchain and the pins change only in a dedicated `chore(content):` PR by the Dev, at most once per content milestone, except a security patch of the same minor release; that PR reruns every C and C++ example and updates any message that changed; content PRs never change `toolchain.toml`, `pins.toml` or `.clang-format`. LLVM ships a major release every six months (LLVM 24 is due around March 2027); moving to it is one such chore PR, after the track's open island PR has merged.
- **The pin table.**
  - `files.deps` lists **pin names only** (`deps = ["json"]`). An unknown name stops the run.
  - **The initial table** (the Dev pins the newest release on the day Task 1 starts, and records version, URL, SHA-256 and license in `pins.toml` and the PR):
    - `doctest`: doctest, single header `doctest.h` (MIT), for test mode;
    - `json`: nlohmann/json, single header `json.hpp` (MIT);
    - `httplib`: cpp-httplib, single header `httplib.h` (MIT), built without OpenSSL;
    - `libpq`: the system libpq from the runner image (PostgreSQL License), linked through `pkg-config`, with no download.
  - No Boost, no Asio, no GoogleTest, no benchmark library, no ORM, no `{fmt}` (C++23 `std::print` covers it).
  - **Downloaded once, checked always.** `prepare` downloads each needed header into the cache folder and checks its SHA-256 before use; a mismatch stops the run and names the pin. After `prepare`, nothing reaches the network except the local PostgreSQL.
  - **Each example sees only its own pins.** The example folder gets an `include/` folder holding only the headers of its declared pins, so an undeclared `#include "json.hpp"` fails to compile with the compiler's own message. `libpq` is allowed only in a command that names it (below).
- **The environment of a run.** Each example runs in its own folder `ex-<index>/` under the work folder, with its file written under the heading's name (`preco.cpp`) and the working directory set to that folder. The runner removes every inherited compiler and sanitizer variable (`CC`, `CXX`, `CFLAGS`, `CXXFLAGS`, `CPPFLAGS`, `LDFLAGS`, `CPATH`, `C_INCLUDE_PATH`, `CPLUS_INCLUDE_PATH`, `LIBRARY_PATH`, `ASAN_OPTIONS`, `UBSAN_OPTIONS`, `TSAN_OPTIONS`, `LSAN_OPTIONS`, `MSAN_OPTIONS`, `MALLOC_*`, `GLIBC_TUNABLES`, `LD_PRELOAD`), then sets `LC_ALL=C.UTF-8`, `TZ=UTC`, a core-file limit of 0, and fixed sanitizer options that only make reports plain and stable: `ASAN_OPTIONS=color=never:detect_leaks=1:abort_on_error=0`, `UBSAN_OPTIONS=color=never:print_stacktrace=0:halt_on_error=1`, `TSAN_OPTIONS=color=never:halt_on_error=0`. The ADR lists the exact values. None of these changes what a correct program prints.
- **A running command may set one environment variable before the program** from a fixed list (`ASAN_OPTIONS=...`, `UBSAN_OPTIONS=...`, `TSAN_OPTIONS=...`, `MALLOC_PERTURB_=...`) when the lesson's point is that setting: `<build> && VAR=x ./app` (Valgrind mode: `<build> && VAR=x valgrind ... ./app`). The shown command must give the reader the same result the runner checks, so a variable before the compiler stops the run with an error that shows this form. It is shown as written and applied to that run only. Shapes with no program run (compile, tidy) take no variable.
- **The command decides the mode.** `files.command` must have one of these shapes, where `<cc>` is `clang -std=c23` for a `c` block and `clang++ -std=c++23 -stdlib=libc++` for a `cpp` block, `<warn>` is `-Wall -Wextra`, and `<file>` is the heading's file name. Optional extra flags come from a fixed list recorded in the ADR (`-Werror`, `-Wconversion`, `-Wsign-conversion`, `-Wshadow`, `-Wformat=2`, `-pedantic`, `-pthread`, `-fno-exceptions`, `-D_LIBCPP_HARDENING_MODE=<mode>`, `-D_FORTIFY_SOURCE=3`, `-I include`, and `$(pkg-config --cflags --libs libpq)` when `deps` has `libpq`). Anything else stops the run. Without a command, the example uses the default sanitized run.

  | Shape of `files.command` | Mode | What is compared with the `output` block |
  |---|---|---|
  | `<cc> <warn> -g -fsanitize=address,undefined -o app <file> && [VAR=x] ./app` | sanitized run (the default) | stdout. Stderr too when the recorded output shows a sanitizer report, a `runtime error:` line or an abort; the exit code must then be non-zero and match the report. |
  | `<cc> <warn> -o app <file>` | compile (diagnostics) | the compiler's and linker's stderr. Exit code 1 when the recorded output shows an `error:` line, 0 when it shows only warnings. A clean build with an empty output is a mismatch: this mode exists to show diagnostics. |
  | `<cc> <warn> -O2 -o app <file> && [VAR=x] ./app` | optimized run, no sanitizers | stdout, plus the signal line when the program dies by a signal (below). Allowed only in a chapter that also runs the same code sanitized (Global Constraints). **Kept only if stable.** |
  | `<cc> <warn> -g -fsanitize=thread -o app <file> && [VAR=x] ./app` | race | the ThreadSanitizer report, reduced and normalized; it must show `WARNING: ThreadSanitizer`. **Kept only if stable.** |
  | `<cc> <warn> -g -O0 -o app <file> && [VAR=x] valgrind --leak-check=full --error-exitcode=1 ./app` | Valgrind | Valgrind's stderr and the program's stdout, normalized. |
  | `clang-tidy --checks=<list> <file> -- <cc>` | tidy | clang-tidy's findings, normalized. Exit code 0. `<list>` is written in the command; no `.clang-tidy` file is read. |
  | sanitized run with `deps` including `doctest` and the output file named `tests` (`... -I include -o tests <file> && [VAR=x] ./tests`) | test | doctest's stdout. Exit code 0, or 1 when the recorded output shows `Status: FAILURE!`. |

  The exact strings and option order are the Dev's, recorded in the ADR section and pinned by tests. The shown command is `files.command` with the file name of `files.name` replaced by the heading's (the C0 rule).
- **Builds are separate from runs.** The runner parses the shape and runs the build and the program itself (not through a shell), so builds can be cached and parallel. The output is what a reader sees in bash: when the program dies by a signal, the runner records the line bash prints (`Segmentation fault`, `Aborted`) and the exit code 128 + the signal number. The ADR records this.
- **Format and warning checks** (Choice 21): before building, the runner checks the file with `clang-format --dry-run --Werror` against the committed `.clang-format` and fails the example if it is not formatted (every mode, except a compile example whose point is a syntax error). From island 2 on, run, optimized, race, Valgrind and test examples must build with an empty compiler stderr; the runner applies this to every example outside `c-cpp/c-fundamentals`.
- **Normalization**, on top of the shared one, applied to the actual output **and** to the recorded one before comparing (the ADR records the exact rules):
  - **paths:** the example folder's absolute path is removed (`preco.c:7:12:`); paths into the LLVM install become `$LLVM/...`; paths into the pin cache become `include/...`; system headers keep their real path (`/usr/include/...`), fixed by the runner image;
  - **process and thread ids:** `==12345==` becomes `==N==` (ASan, Valgrind), and `(pid=12345)` becomes `(pid=N)`; TSan thread names (`T1`, `T2`) stay, because they number threads in creation order;
  - **addresses:** every `0x<hex>` becomes `0x0`; `pc`, `bp` and `sp` values too;
  - **sanitizer reports are cut to what teaches:** the report keeps its header line, the access line, the frames in the example's file and the first frame outside it (the interceptor, such as `in malloc` or `in free`), with other frames replaced by one line `    ...`, the "freed by" / "previously allocated by" sections reduced the same way, and the `SUMMARY:` line; the shadow-byte map and the legend after `SUMMARY:` are dropped;
  - **Valgrind:** the banner lines (version, copyright, command) are dropped; the error blocks, `HEAP SUMMARY`, `LEAK SUMMARY` and `ERROR SUMMARY` stay, with ids and addresses normalized;
  - **clang-tidy:** the `N warnings generated.` and `Suppressed N warnings` lines stay; the absolute path is removed as above.
- **Stability gates.** The Dev runs the optimized and race fixtures 20 times in CI. Race mode is kept with an authoring rule: the example orders its two accesses in time (`thrd_sleep` before the later one), which orders the report but is neither synchronization nor a fix, and the lesson tells the student so. An example whose normalized output still varies becomes a `text` block without an output check, and the ADR says why. TSan on the runner's kernel needs its address-space layout: the job sets `vm.mmap_rnd_bits=28` before the runs if the pinned TSan still needs it, and the ADR records it.
- **The timeout.** 30 s per example **run** (`TIMEOUT`, as for the other runners). Builds happen in `prepare` (in parallel, one job per CPU), with their own limit of 15 minutes for the whole set; only compile mode counts the build against the example's timeout, since the build is the run.
- **The build cache.** Built binaries live under `$LAMBDARIA_C_CPP_EXAMPLES_CACHE` (default: a `lambdaria` folder in the user's cache folder, shared by every worktree; an empty variable counts as unset), keyed by the SHA-256 of the toolchain version, the command, the source and the pinned headers it includes, so a warm run rebuilds only changed examples. Precompiled headers for `json.hpp` and `httplib.h` are an option the Dev may take if the timing below needs it.
- **The database.** When an example's deps include `libpq`, the runner creates a fresh database `ex_<index>` with `psql` on the server of `DATABASE_URL`, passes its URL to the program as `DATABASE_URL`, and drops it afterwards, with the shared helpers in `mod.rs`. Without `DATABASE_URL`, the run stops before the first build and names the example.
- **The varies list.** An entry may say `track = "c-cpp"`. Entries without `track` still mean `java`.
- **The other runners do not change.** `run-examples content --track <t>` for every other track reports the same counts and warnings as on `main`.
- **Today's tree has no C or C++ example.** `content/` has no `c` or `cpp` block with an `output`. The new job reports 0 examples on `main` and passes, until island 1's PR (Tasks 3–7).
- **The CLI.** `run-examples <content-dir> [--lang pt|en] [--only <island>] [--masters <ids>] [--track ...|c-cpp]`. Without `--track`, every track that has examples runs; a missing toolchain for a track with examples is an error, never a silent skip.
- **`content.yml`:** a new job `c-cpp-examples`, in parallel with the others:
  - `needs: scope` and `if: needs.scope.outputs.c-cpp == 'true'`; `MASTERS` from `needs.scope.outputs.c-cpp_masters`;
  - `runs-on: ubuntu-24.04` (pinned, not `ubuntu-latest`, because glibc, Valgrind and libpq come from the image; a free standard runner: the repository is public);
  - an `actions/cache` (pinned by SHA like every other action) for the LLVM install, keyed on `toolchain.toml`; on a miss, a step downloads the archive with `curl -fsSL`, checks it with `sha256sum -c` against `toolchain.toml`, and extracts it to `~/llvm`, which goes first on `PATH`;
  - `sudo apt-get install --no-install-recommends valgrind libpq-dev pkg-config` (Valgrind is not on the image by default);
  - the same pinned `postgres` service image and health check as `go-examples`, with `DATABASE_URL` set the same way;
  - the repository's Rust toolchain and `Swatinem/rust-cache`, to build the content tool;
  - `actions/cache` for `$LAMBDARIA_C_CPP_EXAMPLES_CACHE` (built binaries and downloaded headers), keyed on `toolchain.toml`, `pins.toml`, `.clang-format` and the hash of the content's `meta.toml` files, with a restore key;
  - a "versions" step printing `clang --version`, `clang-tidy --version`, `valgrind --version`, `pkg-config --modversion libpq` and `psql --version`;
  - the runner's integration tests (`cargo test -p lambdaria-content --locked --test it -- --ignored run::ccpp_`), then `run-examples content --track c-cpp --lang pt`, then `--lang en`, each with `--masters "$MASTERS"` when set;
  - `timeout-minutes: 25`;
  - the other jobs skip these tests (`--skip ccpp_`). The prefix is `ccpp_`, not `c_` or `cpp_`, because cargo's filters match substrings and `c_` is inside many names (`basic_`, `sync_`, `generic_`) (Choice 23);
  - the existing path filters already cover `crates/content/data/**`; the `concurrency` group already cancels superseded PR runs.
- **Budget.** US$ 0 added: standard runners are free for public repositories and `content.yml` runs only in the public one; LLVM, the headers, Valgrind and libpq are free downloads, cached between runs; the private `lambdaria-quiz` CI does not run examples; the CI path filter keeps other tracks' PRs from running `c-cpp-examples`; no paid or larger runner, no external service, no new secret.

**ADR 034, new section "C and C++ (C8 Task 1)", records:**
- one runner for two languages keyed by info string, C23 and C++23, libc++;
- the LLVM archive pin with its SHA-256, the image pin and its tools, the fallback if the archive lacks a component, and the version policy;
- the pin table, the per-example `include/` folder, and the one-time download;
- the seven command shapes, the extra-flag list, the environment prefixes and the normalization (or fewer shapes, if optimized or race mode was dropped, and why);
- the `clang-format` and warning checks; the signal line; the build cache;
- the cleaned environment and the fixed sanitizer options; the database per example; the varies `track = "c-cpp"` key; the `ccpp_` test prefix;
- alternatives rejected:
  - **GCC as the compiler** (lost: no official prebuilt binaries, so pinning an exact release means a container image or a third-party PPA; one LLVM archive pins compiler, standard library, sanitizers, clang-tidy and clang-format together. Lessons may mention the GCC spelling of a flag in prose);
  - **two runners, one for C and one for C++** (lost: one track id, one toolchain, one job; the language is a property of the block);
  - **libstdc++ from the image** (lost: the standard library would move with image updates, not with the pinned compiler);
  - **a container per example or a job container** (lost: slower, one more image to pin, and LeakSanitizer and TSan need extra privileges inside containers);
  - **CMake per example** (lost: slower, and the output would include generator noise; builds are taught, not run);
  - **vcpkg or Conan for the pins** (lost: a package manager and its registry for four single headers; SHA-256 per file pins the same bytes).

- [ ] **Step 1: Failing tests** (unit tests in `run/c_cpp.rs`, beside the helpers):
  - `c_cpp_runner_takes_c_and_cpp_blocks`;
  - `other_tracks_are_collected_as_before`;
  - `extension_must_match_info_string`;
  - `command_shapes_are_parsed`;
  - `unknown_command_or_flag_is_an_error`;
  - `default_command_is_sanitized_run`;
  - `command_file_must_match_heading`;
  - `test_mode_needs_doctest_and_tests_binary`;
  - `deps_must_be_pin_names`;
  - `libpq_flags_need_libpq_dep`;
  - `env_prefix_must_be_on_the_list`;
  - `inherited_compiler_and_sanitizer_variables_are_removed`;
  - `sanitizer_report_includes_stderr_and_nonzero_exit`;
  - `compile_mode_exit_code_follows_recorded_output`;
  - `signal_death_records_bash_line_and_code`;
  - `paths_are_normalized`;
  - `pids_and_addresses_are_normalized`;
  - `asan_report_is_cut_after_summary_and_frames_reduced`;
  - `valgrind_banner_is_dropped`;
  - `tsan_report_is_normalized`;
  - `build_cache_key_covers_toolchain_command_source_and_headers`;
  - `pin_checksum_mismatch_is_an_error`;
  - `variant_of_core_file_is_collected`;
  - `varies_entry_matches_c_cpp_track`;
  - `timeout_applies_to_run_not_build`;
  - `missing_or_wrong_toolchain_is_an_error`;
  - `libpq_dep_needs_database_url`.

  The runs themselves are integration tests in `tests/it/run.rs`, `#[ignore]` unless the pinned toolchain (and `DATABASE_URL` for the database fixture) is present. `c-cpp-examples` runs them with `--ignored run::ccpp_`. They cover:
  - `ccpp_c_example_runs_and_matches` (a `printf` hello);
  - `ccpp_cpp_example_runs_and_matches` (`std::println` with a vector);
  - `ccpp_asan_heap_use_after_free_matches`;
  - `ccpp_ubsan_signed_overflow_matches`;
  - `ccpp_leak_report_matches`;
  - `ccpp_compile_error_matches` (an undeclared identifier) and `ccpp_link_error_matches` (an undefined reference);
  - `ccpp_unformatted_file_fails`;
  - `ccpp_warning_in_run_mode_fails` (outside island 1);
  - `ccpp_undeclared_pin_include_fails`;
  - `ccpp_optimized_mode_is_stable` (20 runs, if kept);
  - `ccpp_race_mode_is_stable` (20 runs, if kept);
  - `ccpp_valgrind_mode_matches`;
  - `ccpp_tidy_mode_matches` (`bugprone-use-after-move`);
  - `ccpp_doctest_mode_matches` (one passing and one failing case);
  - `ccpp_segfault_signal_line_matches` (optimized mode, a null dereference);
  - `ccpp_httplib_loopback_example_matches`;
  - `ccpp_libpq_example_gets_a_fresh_database`.
- [ ] **Step 2: Implement.** Teaching comments go at:
  - `CCppRunner` as one more `Box<dyn Runner>` (Rust Book ch. 18);
  - the language and command-shape enums and their `match` (ch. 6, 19);
  - building the command lines and the cleaned environment (ch. 8);
  - the pin table in a `BTreeMap` and the checksum check (ch. 8);
  - the `Result` chains (ch. 9);
  - the normalization iterator chains and the regex replacements (ch. 13);
  - the parallel builds and the child process with its timeout (ch. 16).
- [ ] **Step 3:** Run `run-examples content` for every other merged track, PT and EN. The results are identical to `main`. Paste the summaries into the PR.
- [ ] **Step 4:** Run the synthetic fixtures locally and in `c-cpp-examples`. State in the PR the cold and warm job times, the build and run time per example by mode, and the projected time for the full track (about 190 examples per language at the end of C8, from 32 masters × about 6 examples, plus the core variants later).
- [ ] **Step 5:** Paste into the PR two real failing runs captured from `c-cpp-examples` (not typed by hand): the use-after-free fixture and the compile-error fixture, each with its code, its recorded `output` and the job's line showing it matched. Then push a deliberately wrong recorded output on a throwaway commit, paste the job's mismatch report, and revert the commit before review.
- [ ] **Step 6: Commit.** `feat(content): C and C++ example runner`

**Done when:**
- Every test passes, including the ignored ones in `c-cpp-examples`.
- The runs of every other track report the same numbers as before.
- `content.yml` has every job green, and a throwaway PR touching only a file under `content/c-cpp/` (opened and closed by the Dev) runs `c-cpp-examples` and skips the other examples jobs.
- **Commands QA Lambdaria runs from a clean checkout** (on x86-64 Linux, Ubuntu 24.04 or its container, with the pinned LLVM archive extracted and on `PATH`, and `valgrind libpq-dev pkg-config` installed):
  - `cargo test -p lambdaria-content --locked`;
  - `clang --version` matches `toolchain.toml`;
  - with `DATABASE_URL` set to a local PostgreSQL: `cargo test -p lambdaria-content --locked --test it -- --ignored run::ccpp_`;
  - `cargo run -p lambdaria-content --release --locked -- run-examples crates/content/tests/fixtures/c-cpp-content --track c-cpp --lang en`, which reports every fixture as matching;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track c-cpp`, which reports 0 examples and passes;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track java --lang pt`, with the same summary as `main`.
- **A sample example passes:** QA writes a new 10-line C example into a scratch copy of the fixture tree (an array read one past its end), records its output by running it with the pinned toolchain, and `run-examples` matches it, ASan report included. QA then changes one character of the recorded output and sees a mismatch.
- **Failures are real:** the PR shows the use-after-free and the compile error as captured from CI (Step 5), and they match what QA gets locally.
- **Time and cost:** the job runs on a free standard runner, adds no paid service, finishes the fixtures in under 6 minutes cold (LLVM download included) and under 2 minutes warm, and the PR's projection for the full C8 track is under 10 minutes warm. If the projection is over, the Dev changes the design (precompiled headers, more parallel builds) before merging, not after.
- The ADR 034 section exists, and `docs/content-format.md` and `content/TRANSLATING.md` describe C and C++ examples.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 13, 16, 18, 19.

### Task 2: C/C++ track skeleton (Conteúdo; QA Conteúdo)

**May run before Task 1:** it has no examples and no outputs. It follows the skeleton order, after C6 and C7 (see "Order and parallel work").

**Files (public):**
- `content/c-cpp/track.toml`: `id = "c-cpp"`.
- `content/c-cpp/pt.toml` and `content/c-cpp/en.toml`: the track's `name` and `intro` (one track, C first, then modern C++).
- For each of the 8 islands, `content/c-cpp/<island>/` (folder name = island id) with:
  - `island.toml`: `id`, `order` from 1 to 8, `atlas_regions = []`, `bosses = []`. The boss id is added by its island task, because `check-quiz` requires a listed boss to exist;
  - `pt.toml` and `en.toml`: the island's `name` and a one-sentence `intro`.
- `content/i18n.toml`: add all 8 `c-cpp/<island>` entries now; update the comment line that counts the listed tracks.
- `content/GLOSSARY.md`: the track and island names in PT and EN, and the terms that stay in English in both languages (`pointer` is translated as "ponteiro"; kept in English: `undefined behavior` with "comportamento indefinido" given once, `RAII`, `move`, `smart pointer`, `iterator`, `template`, `concept`, `range`, `view`, `mutex`, `atomic`, `data race`, `sanitizer`, `linker`, `header`, `socket`, `file descriptor`). `tools/content/glossary-coverage.sh` passes.
- `content/README.md`: the tree gains `c-cpp/`.

**Files (quiz):**
- `c-cpp/.gitkeep`.
- `README.md`: the tree gains `c-cpp/` and the `bosses/c-*` and `bosses/cpp-*` naming.

**Behavior:**
- `check content` passes with 8 empty islands.
- Staging then shows a C · C++ tab with 8 islands and no masters. Island 1 is open and the others are locked (no boss yet, ADR 031). This is accepted while C8 runs, as C1–C5 accepted it (Choice 5).
- With M4 Task 17 on staging, the dock lists the islands and they use the generic island in the C/C++ biome (stone towers, spec 6.1; the dock and world map already have C/C++ colors). Before Task 17 they are `NoMap` (ADR 040), and the catalog is the way in.

- [ ] **Step 1:** Write the files. Run `check content`, the quiz `check` and `tools/content/glossary-coverage.sh`.
- [ ] **Step 2: Commits.** `feat(content): C/C++ track skeleton` (public) and `chore: C/C++ track folder` (quiz). Quiz PR merged first.

**Done when:** both CIs are green; QA Conteúdo sees the C · C++ tab on staging after the public merge's deploy and checks that the glossary has every island name in both languages. Not visual.

**Reference:** none (content only).

### Tasks 3–42: masters and bosses, one island per PR (Conteúdo; QA Conteúdo)

**One island per PR (owner, 2026-12-13).** Each island is delivered as **one task**: all its masters and its boss in **one PR pair**, quiz first, after QA Conteúdo approves both current heads and every CI is green. The per-master and boss task numbers below are the island's **checklist**; they are not separate PRs or board rows. Core variants (Tasks 43–66 and 69–73) still go in batches of 3–5 masters.

| Island task | Checklist | Island | PR pair |
|---|---|---|---|
| Island 1 | Tasks 3–7 | `c-fundamentals` | 4 masters + `c-silent-overflow` |
| Island 2 | Tasks 8–12 | `c-pointers-and-memory` | 4 masters + `c-dangling-pointer` |
| Island 3 | Tasks 13–17 | `cpp-resources-and-errors` | 4 masters + `cpp-leaked-handle` |
| Island 4 | Tasks 18–22 | `cpp-values-and-ownership` | 4 masters + `cpp-dangling-view` |
| Island 5 | Tasks 23–27 | `cpp-stl-and-generics` | 4 masters + `cpp-invalidated-iterator` |
| Island 6 | Tasks 28–32 | `cpp-concurrency` | 4 masters + `cpp-racing-counter` |
| Island 7 | Tasks 33–37 | `cpp-backend` | 4 masters + `cpp-unbounded-request` |
| Island 8 | Tasks 38–42 | `cpp-build-and-performance` | 4 masters + `cpp-heisenbug` |

- **Board row:** one per island, title `[Conteúdo] C8 Tasks X–Y: island N <island-id>` (for example `[Conteúdo] C8 Tasks 3–7: island 1 c-fundamentals`), with the owner the board rules give content rows.
- **Inside the PR,** one commit per master and one for the boss is recommended, but the PR is reviewed and merged as a whole.
- **Prerequisites across islands** point only to earlier islands, merged before the next island's PR opens. Prerequisites inside an island are satisfied in the same PR.
- **Size.** If an island PR goes over about 35k words per language, the Tech Lead splits it into two PR pairs (masters, then masters plus boss) before delegating. The boss is always in the island's last pair.
- **Further reading.** The Tech Lead's delegation message may give `[[further_reading]]` lines per master; the author adds them as given, in PT and EN, and the PR body says only "add further reading".

**Gate: no island task starts before Task 1 is on `main`.** Conteúdo does not draft masters ahead on the runner's branch.

The work goes island by island, in order. Inside an island task, masters are written in their `NN` order, then the boss.

**Checklist for every master of the island:**
- [ ] **Step 1:** Write `content/c-cpp/<island>/<NN>-<master-id>/`:
  - `meta.toml`: `id`, `order`, `techniques`, `topic`, an `npc_look` from the existing look fields, chapters, files, `deps` (pin names), commands and `prerequisites`. No `atlas_id` and no `atlas_page` (spec 6.5);
  - `pt.md` and `en.md`: the front matter (title, NPC name, `hello`, `after`, technique names and descriptions, optional `[[further_reading]]`) and the chapters.

  Write the same master in `lambdaria-quiz/c-cpp/<island>/<NN>-<master-id>/` (`meta.toml`, `pt.toml`, `en.toml`). PT and EN are written together.
- [ ] **Step 2: Shape**, in the Atlas sizes (C0 averages per master: about 11.6 questions, 1.6 traps, 3.9 incidents and 3 techniques).
  - 4 required chapters plus 1 extra. Each chapter has an idea file, one or two examples with real outputs, and 2–3 questions.
  - 1–2 traps (`find the line`, with an optional `nature` of `practice` or `security`; memory-safety traps are `security`) and 3–4 incidents (a log plus a question; sanitizer reports, core-dump backtraces and Valgrind summaries make good incident logs).
  - 10–14 questions in all, with at least 2 `bug` and 2 `complete`, the rest `choice`. All are tagged `c-cpp`.
  - Notes on the lines that teach the point. Side panels where a table or a flow explains better than prose (for example, the sanitizer matrix).
  - **"See it in":** Lambdaria has no C or C++ code, so no lesson points at a Lambdaria file as if it were C or C++. Where the task names a Lambdaria file, it is a **comparison** ("the same idea in Lambdaria's Rust: ..."), by path, without copying its code. Where the task says "no Lambdaria link", the idea file names none.
- [ ] **Step 3: Commit** `feat(content): c-cpp <master-id>` in each repository, on the island's branches.

**Checklist for the island's boss:**
- [ ] **Step 4:** Write `lambdaria-quiz/bosses/<boss-id>/`:
  - `meta.toml`: `island = "c-cpp/<island>"`, `requires` (all the island's masters), 8 phase 1 attacks (formats `stack`, `log` and `ticket`, each one's right technique taught by a required master) and 4 phase 2 items (`choice`, `bug` or `complete`, tagged `c-cpp`);
  - `pt.toml` and `en.toml`: the name, lines, attack texts and phase 2 texts.
- [ ] **Step 5:** Add the boss id to `content/c-cpp/<island>/island.toml` `bosses`. Commit `feat(content): c-cpp boss <boss-id>` in each repository.

**Then, once per island:**
- [ ] **Step 6:** Run, from both checkouts side by side: `run-examples content --track c-cpp --only c-cpp/<island> --lang pt`, then `--lang en`; `check content`; `check-quiz` (no baseline writes); `pair --n 10 --seed <PR number>`.
- [ ] **Step 7:** Open both PRs (titles `feat(content): c-cpp island N <island-id>`) and link them. Paste the `pair` output and the `run-examples` summaries into the quiz PR body, with the list of masters and the boss. Send both to QA Conteúdo.

**Done when (every island task):**
- `ci`, `content.yml` (with the path filter: `content check`, `check-quiz` and `c-cpp-examples`) and the quiz `check` (run against the public branch) are green.
- `check content` reports no length warning, and the PT/EN structure is equal for every master.
- `check-quiz` reports no gap or length finding, with no baseline change, and the boss passes it.
- Every `output` was produced by `run-examples`. QA Conteúdo reruns one example of each master from a clean checkout.
- QA Conteúdo approves both heads after the `pair` review and the originality spot-check (3 paragraphs per master).
- The pair is merged quiz first, then public, and `deploy-staging` is green.
- On staging, QA Conteúdo plays one chapter of each master, then beats the boss with an account that has done the island, and the next island opens. For island 1, QA Conteúdo also confirms a guest can play it and fight the boss.
- The boss shows the generic figure. Not visual: no Designer review.

**Reference:** listed per master. Page titles are cited as Global Constraints says; the author checks each page exists when writing. The boss checklist items have no reference (content only).

#### Island 1 · `c-fundamentals`

**Delivery:** Tasks 3–7 ship together as one PR pair.

**Task 3 · 01 `c-first-program`**
- **Chapters:**
  1. a first program: `#include <stdio.h>`, `int main(void)`, `printf`, `return 0`; the program ends when `main` returns;
  2. the default command read flag by flag: `clang`, `-std=c23`, `-Wall -Wextra`, `-g`, `-fsanitize=address,undefined`, `-o app`, `&& ./app`; why the track always compiles this way;
  3. the compiler as the first teacher: a missing semicolon, an undeclared identifier, an implicit function declaration (compile mode); a warning about an unused variable;
  4. output and exit codes: `fprintf(stderr, ...)`, `return 1`, `EXIT_FAILURE`, `exit` and what it skips;
  5. extra: preprocess, compile, assemble, link as a picture (shown, not run), and what `-E` and `-S` would show.
- **Traps:** an error printed to stdout with exit code 0. **Incidents:** a cron job that "succeeded" while printing an error; a build broken by an implicit declaration after a header was removed.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/main.rs`, Lambdaria's own entry point, and `cargo clippy -- -D warnings` in `.github/workflows/ci.yml` as Rust's warnings-as-errors.
- **Reference:** cppreference, "Main function", "printf, fprintf"; Clang docs, "Clang Compiler User's Manual" (diagnostics); C23, "Program startup".

**Task 4 · 02 `c-types-and-integers`**
- **Chapters:**
  1. basic types on x86-64 Linux (LP64): `char`, `int`, `long`, `size_t`, `double`; `<stdint.h>` fixed widths and `PRId64`;
  2. signed overflow is undefined: the UBSan `runtime error:` report; unsigned arithmetic wraps by definition;
  3. integer promotions and the usual arithmetic conversions: `-1 < 1u` is false (with `-Wsign-compare`), `char` arithmetic, integer division and `%` with negatives;
  4. C23 helps: `bool`, `true`, `false`, `nullptr`, `constexpr` objects, digit separators, `<stdckdint.h>` with `ckd_add`/`ckd_mul`;
  5. extra: floating point (`0.1 + 0.2`, `-ffast-math` as an idea) and why money is never a `double`.
- **Traps:** a size computed in `int` that overflows before the check. **Incidents:** a negative balance from an unsigned subtraction that wrapped; a loop `for (unsigned i = n - 1; i >= 0; i--)` that never ends.
- **See it in:** no Lambdaria link. Compare: checked tile math in `crates/shared/src/path.rs`, where Rust panics on overflow in debug builds.
- **Reference:** C23, "Integer types", "Usual arithmetic conversions"; cppreference, "Fixed width integer types", "ckd_add"; SEI CERT C, `INT30-C`, `INT32-C`; Clang docs, "UndefinedBehaviorSanitizer".
- **Prerequisite:** Task 3.

**Task 5 · 03 `c-functions-and-linkage`**
- **Chapters:**
  1. functions, prototypes and pass by value (a function cannot change the caller's `int`);
  2. headers: declarations in a `.h`, definitions in a `.c`, include guards and `#pragma once` (shown as `text`/`c` blocks without output);
  3. linkage: `static` for file-private functions and variables, `extern`, and the "undefined reference" link error (compile mode);
  4. `static` locals, recursion and the stack as a first look;
  5. extra: why C has no namespaces and how prefixes (`order_total`) replace them.
- **Traps:** a function called before its prototype with the wrong argument type. **Incidents:** two files defining the same global; a helper left non-`static` that clashed at link time.
- **See it in:** no Lambdaria link. Compare: `pub` and modules in `crates/shared/src/lib.rs`.
- **Reference:** C23, "Linkages of identifiers", "Function declarators"; cppreference, "Storage-class specifiers".
- **Prerequisite:** Task 4.

**Task 6 · 04 `c-structs-enums-and-macros`**
- **Chapters:**
  1. structs, designated initializers, structs passed by value and by pointer;
  2. enums (C23 fixed underlying type), `switch` with `-Wswitch`, tagged unions for "one of several shapes";
  3. the preprocessor: object-like and function-like macros, missing parentheses and double evaluation, `static inline` functions instead;
  4. `typedef`, `static_assert` on sizes, `offsetof` as a first look at layout (island 8 goes deep);
  5. extra: X-macros and why to keep macros rare.
- **Traps:** `#define SQUARE(x) x * x` with an expression argument. **Incidents:** a status enum missing a case in a `switch`; a macro with `i++` evaluated twice.
- **See it in:** no Lambdaria link. Compare: `enum` and `match` in `crates/shared/src/protocol.rs`, where the compiler checks every case.
- **Reference:** C23, "Structure and union specifiers", "Enumeration specifiers", "Macro replacement"; cppreference, "Struct and union initialization".
- **Prerequisite:** Task 5.

**Task 7 · boss `c-silent-overflow`.** It requires Tasks 3–6.

#### Island 2 · `c-pointers-and-memory`

**Delivery:** Tasks 8–12 ship together as one PR pair.

**Task 8 · 01 `c-pointers-and-arrays`**
- **Chapters:**
  1. addresses and pointers: `&`, `*`, changing the caller's value through a pointer;
  2. arrays and decay: `sizeof` of an array vs the same array as a parameter, pointer plus length as the C contract;
  3. pointer arithmetic and bounds: one past the end is valid to form, not to read; the ASan `stack-buffer-overflow` report;
  4. `const` and `nullptr`: pointers to `const` for read-only parameters, checking at the boundary;
  5. extra: pointers to pointers and arrays of strings (`argv`).
- **Traps:** a loop with `<=` over an array. **Incidents:** an ASan report from a fixed-size buffer in a parser; a function that used `sizeof(param)` as the array length.
- **See it in:** no Lambdaria link. Compare: slices with their length in Rust (C1 master `rust-borrowing`).
- **Reference:** C23, "Pointer declarators", "Array subscripting"; Clang docs, "AddressSanitizer"; SEI CERT C, `ARR30-C`.
- **Prerequisite:** Task 6.

**Task 9 · 02 `c-strings-and-buffers`**
- **Chapters:**
  1. strings are `char` arrays ending in `'\0'`; `strlen` walks to it;
  2. overflows: `strcpy`/`strcat` into a small buffer (ASan report), and why `strncpy` does not fix it;
  3. `snprintf` with a truncation check, building a string safely;
  4. `memcpy` vs `memmove`, lengths from input, the format-string bug (`printf(user)`) and `-Wformat-security`;
  5. extra: UTF-8 bytes vs characters in C.
- **Traps:** a username copied with `strcpy`. **Incidents:** a crash from a header longer than the buffer; a log line that printed memory because a user string was the format.
- **See it in:** no Lambdaria link. Compare: Rust's `String` and `&str` (C1 `rust-vec-string-hashmap`).
- **Reference:** cppreference, "snprintf", "memmove"; SEI CERT C, `STR31-C`, `FIO30-C`.
- **Prerequisite:** Task 8.

**Task 10 · 03 `c-heap-allocation`**
- **Chapters:**
  1. `malloc`, `calloc` and `free`; checking for `NULL`;
  2. ownership in the contract: who allocates, who frees; one owner, freed once;
  3. use-after-free and double free: the ASan reports;
  4. leaks (LeakSanitizer), `realloc` into a temporary, and `n * size` overflow (`calloc`, `ckd_mul`);
  5. extra: what `malloc` does underneath (arenas, `brk`/`mmap`) as an idea, and `MALLOC_PERTURB_`.
- **Traps:** `p = realloc(p, n)` losing the block on failure. **Incidents:** a slow memory leak in a long-running daemon; a double free on an error path.
- **See it in:** no Lambdaria link. Compare: Rust's `Drop` and `Box` (C1 `rust-smart-pointers`).
- **Reference:** cppreference, "malloc", "realloc"; Clang docs, "LeakSanitizer"; SEI CERT C, `MEM30-C`, `MEM31-C`.
- **Prerequisite:** Task 9.

**Task 11 · 04 `c-undefined-behavior`**
- **Chapters:**
  1. three kinds of "not defined": implementation-defined, unspecified, undefined;
  2. the optimizer assumes no UB: an overflow check deleted at `-O2` (optimized mode) next to its sanitized twin;
  3. uninitialized reads and strict aliasing (with the sanitized and `-Wall` view);
  4. unsequenced modifications and other UB the compiler warns about; MSan as an idea;
  5. extra: why UB exists (portability and speed) and how hardened builds and sanitizers shrink the risk.
- **Traps:** a bounds check written as `if (p + n < p)`. **Incidents:** a bug that appeared only in release builds; a security advisory caused by a removed overflow check.
- **See it in:** no Lambdaria link. Compare: Rust's `unsafe` boundary (C1 `rust-unsafe-and-ffi`).
- **Reference:** C23, "Undefined behavior" (terms and definitions); Clang docs, "UndefinedBehaviorSanitizer", "MemorySanitizer"; SEI CERT C, `MSC15-C`.
- **Prerequisite:** Task 10.

**Task 12 · boss `c-dangling-pointer`.** It requires Tasks 8–11.

#### Island 3 · `cpp-resources-and-errors`

**Delivery:** Tasks 13–17 ship together as one PR pair.

**Task 13 · 01 `c-error-codes-and-cleanup`** (C)
- **Chapters:**
  1. return codes and out-parameters; checking every call;
  2. `errno`, `strerror` and `perror`; saving `errno` before the next call;
  3. files: `fopen`, `fwrite`, `fclose` and why `fclose` can fail after a write;
  4. `goto cleanup` with resources released in reverse; a leak on an error path (LeakSanitizer);
  5. extra: why this pattern does not scale, setting up the C++ masters.
- **Traps:** an early `return` that skips `fclose`. **Incidents:** "too many open files" in a service; a truncated file because `fclose` was not checked.
- **See it in:** no Lambdaria link. Compare: `?` in `crates/server/src/config.rs`.
- **Reference:** cppreference, "errno", "fclose"; POSIX, `close`; SEI CERT C, `ERR33-C`.
- **Prerequisites:** Task 10; core Linux master `files-and-streams` (if merged; else none).

**Task 14 · 02 `cpp-classes-and-raii`**
- **Chapters:**
  1. from C to C++: `clang++ -std=c++23 -stdlib=libc++`, `std::println`, `std::string`; same machine model;
  2. classes, constructors and destructors; destruction at the end of scope, in reverse order;
  3. RAII: a `File` class over `FILE*`; copy deleted; the leak from Task 13 gone;
  4. `std::unique_ptr` with a custom deleter for any C handle; the rule of zero;
  5. extra: `explicit` constructors and member initializer lists.
- **Traps:** a class with a destructor that frees and a default copy (double free). **Incidents:** a lock never released after an early return; a handle wrapper copied by value.
- **See it in:** no Lambdaria link. Compare: `Drop` (C1 `rust-smart-pointers`).
- **Reference:** cppreference, "RAII", "Destructors", "std::unique_ptr"; C++ Core Guidelines `R.1`, `C.20`.
- **Prerequisite:** Task 13.

**Task 15 · 03 `cpp-exceptions-and-safety`**
- **Chapters:**
  1. `throw`, `try`, `catch` by `const&`; unwinding runs destructors;
  2. the `std::exception` hierarchy, `what()`, custom exceptions;
  3. `noexcept`, `std::terminate`, and a throwing destructor;
  4. guarantees: basic, strong (build then swap), nothrow;
  5. extra: `-fno-exceptions` codebases and the cost model of exceptions.
- **Traps:** catching by value and slicing the exception. **Incidents:** a crash from an exception escaping a destructor; half-updated state after a failed operation.
- **See it in:** no Lambdaria link. Compare: `panic` vs `Result` (C1 `rust-panic-vs-result`).
- **Reference:** cppreference, "Exceptions", "noexcept specifier"; C++ Core Guidelines `E.15`, `C.36`.
- **Prerequisite:** Task 14.

**Task 16 · 04 `cpp-expected-and-error-codes`**
- **Chapters:**
  1. `std::optional` for "maybe absent";
  2. `std::expected<T, E>` (C++23) for "may fail", with an error enum;
  3. chaining with `and_then`, `transform`, `or_else`;
  4. `std::error_code`, `std::errc`, and `[[nodiscard]]`;
  5. extra: choosing per layer: exceptions inside, `expected` at boundaries, error codes in C APIs.
- **Traps:** `*opt` on an empty `optional`. **Incidents:** an ignored parse result that let invalid input through; a retry loop on a non-retryable error.
- **See it in:** no Lambdaria link. Compare: `Result` and `?` (C1 `rust-question-mark-and-conversions`).
- **Reference:** cppreference, "std::optional", "std::expected", "std::error_code".
- **Prerequisite:** Task 15.

**Task 17 · boss `cpp-leaked-handle`.** It requires Tasks 13–16.

#### Island 4 · `cpp-values-and-ownership`

**Delivery:** Tasks 18–22 ship together as one PR pair.

**Task 18 · 01 `cpp-values-and-references`**
- **Chapters:**
  1. value semantics: assignment copies; references (`&`) and `const&` parameters;
  2. references vs pointers; when a pointer means "maybe none";
  3. copy constructor and copy assignment; the rule of three and five; `= default` and `= delete`;
  4. object slicing through a base class by value;
  5. extra: `const` member functions and `mutable`.
- **Traps:** a `std::vector` passed by value in a hot loop. **Incidents:** a config copy that ignored later changes; a polymorphic object sliced into a base.
- **See it in:** no Lambdaria link. Compare: `Clone` vs move in Rust (C1 `rust-ownership-moves`).
- **Reference:** cppreference, "Copy constructors", "The rule of three/five/zero"; C++ Core Guidelines `F.16`, `C.21`.
- **Prerequisite:** Task 14.

**Task 19 · 02 `cpp-move-semantics`**
- **Chapters:**
  1. rvalues and rvalue references; move constructor and move assignment;
  2. `std::move` is a cast; the moved-from state (valid but unspecified);
  3. use-after-move caught by clang-tidy (tidy mode, `bugprone-use-after-move`);
  4. copy elision and return by value; `noexcept` moves and `std::vector` growth (counting copies);
  5. extra: forwarding references and `std::forward` as a first look.
- **Traps:** `return std::move(local);`. **Incidents:** an empty string sent because the value was moved earlier; a slow resize because the move was not `noexcept`.
- **See it in:** no Lambdaria link. Compare: moves in Rust are checked (C1 `rust-ownership-moves`).
- **Reference:** cppreference, "Move constructors", "Copy elision", "std::move"; clang-tidy docs, "bugprone-use-after-move".
- **Prerequisite:** Task 18.

**Task 20 · 03 `cpp-smart-pointers`**
- **Chapters:**
  1. `std::unique_ptr` and `std::make_unique`; ownership transfer in signatures;
  2. `std::shared_ptr`, `std::make_shared`, the control block and `use_count` as facts;
  3. a `shared_ptr` cycle that leaks (LeakSanitizer) and `std::weak_ptr` to break it;
  4. raw pointers and references as non-owning; never `delete` what you do not own;
  5. extra: `enable_shared_from_this` and why `shared_ptr` is not free.
- **Traps:** two `shared_ptr`s built from the same raw pointer. **Incidents:** a memory leak from a parent/child cycle; a crash from a `delete` on a borrowed pointer.
- **See it in:** no Lambdaria link. Compare: `Box`, `Rc`, `Weak` (C1 `rust-smart-pointers`).
- **Reference:** cppreference, "std::unique_ptr", "std::shared_ptr", "std::weak_ptr"; C++ Core Guidelines `R.20`, `R.24`.
- **Prerequisite:** Task 19.

**Task 21 · 04 `cpp-views-and-lifetimes`**
- **Chapters:**
  1. `std::string_view` and `std::span` as non-owning parameters;
  2. a view of a temporary that dangles (ASan report);
  3. returning a reference to a local (`-Wreturn-stack-address`, compile mode);
  4. a lambda capturing by reference that outlives its scope (ASan `stack-use-after-return`), and capture by value;
  5. extra: `[[clang::lifetimebound]]` and why the compiler catches only some cases.
- **Traps:** a `string_view` member pointing into a temporary string. **Incidents:** garbage in logs from a stored `string_view`; a callback that read a dead stack frame.
- **See it in:** no Lambdaria link. Compare: lifetimes checked by the borrow checker (C1 `rust-lifetimes`).
- **Reference:** cppreference, "std::basic_string_view", "std::span", "Lambda expressions"; Clang docs, "Attributes in Clang" (`lifetimebound`).
- **Prerequisite:** Task 20.

**Task 22 · boss `cpp-dangling-view`.** It requires Tasks 18–21.

#### Island 5 · `cpp-stl-and-generics`

**Delivery:** Tasks 23–27 ship together as one PR pair.

**Task 23 · 01 `cpp-sequence-containers`**
- **Chapters:**
  1. `std::vector`: size, capacity and growth (printed facts), `reserve`;
  2. iterator and reference invalidation on `push_back` (ASan report);
  3. `at` vs `[]`, and libc++ hardening mode turning out-of-bounds into a clean trap;
  4. `std::array`, `std::deque`, `std::string`; `std::erase_if`;
  5. extra: `std::vector<bool>` and why it is not a container of `bool`.
- **Traps:** a reference to `v[0]` kept across `push_back`. **Incidents:** a crash after a refactor added an insert in a loop; a timeout from quadratic erases.
- **See it in:** no Lambdaria link. Compare: pushing to a `Vec` while looping over it does not compile in Rust (C1 `rust-borrowing`, the extra chapter on iterator invalidation).
- **Reference:** cppreference, "std::vector", "Iterator invalidation"; libc++ docs, "Hardening Modes".
- **Prerequisite:** Task 21.

**Task 24 · 02 `cpp-associative-containers`**
- **Chapters:**
  1. `std::map` and `std::set`: ordered, logarithmic;
  2. `std::unordered_map`: hashing, unspecified order (sorted before printing), a custom hash;
  3. `operator[]` inserts a default; `find`, `contains`, `try_emplace`;
  4. `std::flat_map` (C++23) and when contiguous wins;
  5. extra: heterogeneous lookup with `std::less<>`, and hash flooding as a security idea.
- **Traps:** a lookup with `m[key]` that grew the map. **Incidents:** a response whose field order changed between builds; a memory spike from lookups that inserted.
- **See it in:** no Lambdaria link. Compare: `BTreeMap` vs `HashMap` in `crates/server/src/rooms.rs`.
- **Reference:** cppreference, "std::map", "std::unordered_map", "std::flat_map".
- **Prerequisite:** Task 23.

**Task 25 · 03 `cpp-algorithms-and-ranges`**
- **Chapters:**
  1. `<algorithm>`: `sort`, `find_if`, `count_if`, `accumulate` over iterator pairs;
  2. `std::ranges` algorithms and projections;
  3. views: `filter`, `transform`, `take`, laziness, `std::ranges::to` (C++23);
  4. comparators: a strict weak order, and what a bad one does to `sort` (sanitized run with libc++ hardening);
  5. extra: dangling views of temporaries (`std::ranges::dangling`).
- **Traps:** a comparator using `<=`. **Incidents:** a crash in `sort` after a "small" comparator change; a pipeline that ran its expensive step twice.
- **See it in:** no Lambdaria link. Compare: iterator chains (C1 `rust-iterators-closures`).
- **Reference:** cppreference, "Constrained algorithms", "Ranges library", "Compare (named requirement)".
- **Prerequisite:** Task 24.

**Task 26 · 04 `cpp-templates-and-concepts`**
- **Chapters:**
  1. function templates and type deduction; class templates;
  2. instantiation, why templates live in headers, and code bloat as an idea;
  3. concepts and `requires`: a readable constraint error (compile mode) vs the old unconstrained one;
  4. `constexpr` and `consteval`: computing a table at compile time;
  5. extra: variadic templates and fold expressions as an idea.
- **Traps:** a template that compiles for types it should reject. **Incidents:** a 300-line template error after a type change; a slow build from a header-only template used everywhere.
- **See it in:** no Lambdaria link. Compare: generics and trait bounds (C1 `rust-generics-traits`).
- **Reference:** cppreference, "Templates", "Constraints and concepts", "constexpr specifier".
- **Prerequisite:** Task 25.

**Task 27 · boss `cpp-invalidated-iterator`.** It requires Tasks 23–26.

#### Island 6 · `cpp-concurrency`

**Delivery:** Tasks 28–32 ship together as one PR pair.

**Task 28 · 01 `cpp-threads-and-data-races`**
- **Chapters:**
  1. `std::thread`, `join`, and the `std::terminate` of a forgotten join;
  2. `std::jthread` that joins itself;
  3. a data race is undefined behavior: the ThreadSanitizer report (race mode);
  4. sharing safely: read-only data, per-thread results joined before printing;
  5. extra: C11 `<threads.h>` and pthreads as the layer underneath.
- **Traps:** a `detach`ed thread using a local. **Incidents:** a counter off by a few percent under load; a crash at shutdown from a detached thread.
- **See it in:** no Lambdaria link. Compare: `Send` and `Sync` (C1 `rust-threads-send-sync`).
- **Reference:** cppreference, "std::thread", "std::jthread", "Memory model" (data races); Clang docs, "ThreadSanitizer".
- **Prerequisites:** Task 21; core Linux master `processes-and-signals`.

**Task 29 · 02 `cpp-mutexes-and-condition-variables`**
- **Chapters:**
  1. `std::mutex` with `std::lock_guard`; the race of Task 28 fixed;
  2. `std::scoped_lock` for several mutexes; a lock-order deadlock and TSan's `lock-order-inversion`;
  3. `std::condition_variable`: wait with a predicate, spurious wakeups, notify after the change;
  4. a bounded queue with two condition variables;
  5. extra: `std::shared_mutex` for read-mostly data.
- **Traps:** `wait` without a predicate. **Incidents:** a service that froze under load (lock order); a consumer that missed a notification.
- **See it in:** no Lambdaria link. Compare: `Mutex` (C1 `rust-threads-send-sync`) and channels (C1 `rust-channels`); the `Mutex` around the map of plazas in `crates/server/src/rooms.rs`.
- **Reference:** cppreference, "std::scoped_lock", "std::condition_variable"; C++ Core Guidelines `CP.20`, `CP.42`.
- **Prerequisite:** Task 28.

**Task 30 · 03 `cpp-atomics-and-memory-order`**
- **Chapters:**
  1. `std::atomic<int>` and `fetch_add`: the counter without a lock;
  2. `compare_exchange_weak` in a loop;
  3. publication with release/acquire; `seq_cst` as the default;
  4. relaxed counters for statistics; false sharing as an idea (no timings);
  5. extra: why lock-free code is rarely the first choice.
- **Traps:** a flag read with `memory_order_relaxed` used to publish data. **Incidents:** a stale config seen by one worker; a "lock-free" queue that lost items.
- **See it in:** no Lambdaria link. Compare: `AtomicUsize` in Rust (C1 `rust-threads-send-sync`).
- **Reference:** cppreference, "std::atomic", "std::memory_order"; C++ Core Guidelines `CP.100`.
- **Prerequisite:** Task 29.

**Task 31 · 04 `cpp-tasks-and-cancellation`**
- **Chapters:**
  1. `std::async` and its launch policy; `std::future::get`;
  2. `std::promise`; an exception crossing threads through a future;
  3. a fixed thread pool over the bounded queue of Task 29;
  4. `std::stop_token` and `std::stop_source` for cooperative cancellation; graceful shutdown that joins every worker;
  5. extra: coroutines (C++20) as an idea, and why backend C++ often uses an event loop library.
- **Traps:** a `std::async` future discarded (blocking destructor). **Incidents:** a shutdown that hung on a worker stuck in a loop; a lost error from a background task.
- **See it in:** no Lambdaria link. Compare: async tasks in Rust (C1 `rust-async-await`).
- **Reference:** cppreference, "std::async", "std::stop_token", "std::promise".
- **Prerequisite:** Task 30.

**Task 32 · boss `cpp-racing-counter`.** It requires Tasks 28–31.

#### Island 7 · `cpp-backend`

**Delivery:** Tasks 33–37 ship together as one PR pair.

**Task 33 · 01 `c-sockets-and-file-descriptors`** (C)
- **Chapters:**
  1. file descriptors: everything is a descriptor; closing them; an fd leak (counted from `/proc/self/fd`);
  2. a TCP server on `127.0.0.1:0` (`socket`, `bind`, `listen`, `getsockname`, `accept`) on a thread, and a client in `main`;
  3. partial reads and writes: the loop until all bytes, `EINTR`;
  4. timeouts with `SO_RCVTIMEO`; a slow client;
  5. extra: `poll` and `epoll` as the base of every event loop (shown).
- **Traps:** a single `read` assumed to return the whole message. **Incidents:** "too many open files" in a proxy; a hung worker waiting on a dead client.
- **See it in:** no Lambdaria link. Compare: the WebSocket handling in `crates/server/src/ws.rs`, built on Tokio's event loop.
- **Reference:** POSIX, `socket`, `accept`, `read`, `poll`; man7, "epoll(7)".
- **Prerequisites:** Task 13; core Linux master `processes-and-signals`; core networking master on TCP (declared by id when writing).

**Task 34 · 02 `cpp-http-with-httplib`** (`deps = ["httplib"]`)
- **Chapters:**
  1. a cpp-httplib server with two routes on a thread; a client in `main`; status codes;
  2. path parameters, query strings and error responses;
  3. read and write timeouts, `set_payload_max_length` and a 413;
  4. a pre-routing handler as middleware (request ids, logging to stderr);
  5. extra: the server's thread pool, and when to reach for an event-loop framework instead.
- **Traps:** a server with no payload limit. **Incidents:** memory exhausted by a huge upload; threads exhausted by slow clients.
- **See it in:** no Lambdaria link. Compare: Axum routes in `crates/server/src/content/routes.rs`.
- **Reference:** cpp-httplib's README sections on server and client; MDN, "HTTP response status codes".
- **Prerequisites:** Tasks 31, 33.

**Task 35 · 03 `cpp-json-and-untrusted-input`** (`deps = ["json"]`)
- **Chapters:**
  1. nlohmann/json: parse, read fields, serialize;
  2. errors: the exception from `parse` vs the non-throwing overload and `accept`;
  3. typed structs with `from_json`/`to_json`; validating after parsing;
  4. a length-prefixed binary message parsed safely: checking the length against the buffer (ASan report for the unchecked version);
  5. extra: limits on depth and size; never trust a length field.
- **Traps:** `j["amount"].get<int>()` on a missing field. **Incidents:** a crash from a negative length in a binary header; a 500 for every malformed JSON body.
- **See it in:** no Lambdaria link. Compare: `serde` types in `crates/shared/src/protocol.rs`.
- **Reference:** nlohmann/json docs, "Parsing and exceptions", "Arbitrary types conversions"; SEI CERT C, `INT04-C`.
- **Prerequisite:** Task 34.

**Task 36 · 04 `cpp-postgres-with-libpq`** (`deps = ["libpq"]`)
- **Chapters:**
  1. `PQconnectdb` from `DATABASE_URL`, `PQstatus`, `PQerrorMessage`;
  2. `PQexecParams` with `$1` vs a concatenated query (SQL injection shown with a harmless payload);
  3. RAII wrappers for `PGconn` and `PGresult` with `std::unique_ptr`;
  4. transactions: `BEGIN`, `COMMIT`, `ROLLBACK` on error; `SET statement_timeout`;
  5. extra: connection pooling and prepared statements as ideas.
- **Traps:** a query built with `+` from user input. **Incidents:** a leak of `PGresult`s in a loop; a transaction left open after an error.
- **See it in:** no Lambdaria link. Compare: `sqlx` queries with bound parameters in `crates/server/src/auth/session.rs`, and a transaction with a `statement_timeout` in `crates/server/src/db.rs` (`limited_to`).
- **Reference:** PostgreSQL docs, libpq, "Database Connection Control Functions", "Command Execution Functions".
- **Prerequisites:** Task 35; core data master on transactions (declared by id when writing).

**Task 37 · boss `cpp-unbounded-request`.** It requires Tasks 33–36.

#### Island 8 · `cpp-build-and-performance`

**Delivery:** Tasks 38–42 ship together as one PR pair.

**Task 38 · 01 `cpp-builds-and-cmake`** (`topic = "testing-tooling"`)
- **Chapters:**
  1. translation units, object files and the linker (picture and compile-mode link errors);
  2. static and shared libraries; the ODR and an ODR violation (shown);
  3. CMake targets, `target_link_libraries`, `compile_commands.json` (shown, not run);
  4. dependencies: FetchContent, vcpkg or Conan (shown), pinned versions;
  5. extra: hardening flags (`-D_FORTIFY_SOURCE=3` in a sanitized-free run, `-fstack-protector-strong`, PIE).
- **Traps:** a function defined in a header without `inline`. **Incidents:** two library versions linked into one binary; a release build missing hardening flags.
- **See it in:** no Lambdaria link. Compare: `Cargo.toml` and the workspace at the repository root.
- **Reference:** CMake docs, "cmake-buildsystem(7)"; cppreference, "Definitions and ODR"; Clang docs, "Clang Compiler User's Manual" (hardening).
- **Prerequisite:** Task 26.

**Task 39 · 02 `cpp-unit-tests-with-doctest`** (`deps = ["doctest"]`, `topic = "testing-tooling"`)
- **Chapters:**
  1. a doctest test case; `CHECK` vs `REQUIRE`;
  2. subcases and table-style tests;
  3. seams: a function parameter or a small interface instead of a real clock or network;
  4. tests run under ASan and UBSan (a test that passes only because nothing checks memory);
  5. extra: CTest and a CI job as an idea.
- **Traps:** a test that reads the real clock. **Incidents:** a flaky test caused by timing; a bug that tests missed because they ran without sanitizers.
- **See it in:** no Lambdaria link. Compare: the injectable clock in `crates/server/src/clock.rs`.
- **Reference:** doctest docs, "Assertion macros", "Subcases".
- **Prerequisite:** Task 38.

**Task 40 · 03 `cpp-sanitizers-and-static-analysis`** (`topic = "testing-tooling"`)
- **Chapters:**
  1. the sanitizer matrix: ASan, UBSan, TSan, MSan; which can run together;
  2. Valgrind memcheck (Valgrind mode) and when it is the right tool;
  3. clang-tidy with a curated check list (tidy mode); `-Werror` in CI;
  4. fuzzing with libFuzzer (shown, never run) and what it finds;
  5. extra: a CI matrix (debug + sanitizers, release + hardening).
- **Traps:** a CI job that builds with sanitizers but runs no tests. **Incidents:** a heap corruption found only by Valgrind in a third-party library; a warning ignored for months that was a real bug.
- **See it in:** no Lambdaria link. Compare: `.github/workflows/ci.yml` (clippy with `-D warnings`).
- **Reference:** Clang docs, "AddressSanitizer", "ThreadSanitizer", "libFuzzer"; Valgrind docs, "Memcheck"; clang-tidy docs, "Clang-Tidy".
- **Prerequisite:** Task 39.

**Task 41 · 04 `cpp-performance-and-memory-layout`** (`topic = "runtime-performance"`)
- **Chapters:**
  1. `sizeof`, alignment and padding on x86-64 Linux; reordering fields;
  2. contiguous vs node-based containers: allocations counted with a replaced `operator new`;
  3. `-O0` vs `-O2` as facts (allocation counts, inlining reports with `-Rpass=inline` if the Dev's runner allows it, else shown);
  4. cache lines and false sharing as ideas; `alignas`;
  5. extra: profiling with `perf` (shown as `text`), and why lessons never print timings.
- **Traps:** a `std::list` chosen for "fast inserts" in a hot path. **Incidents:** memory doubled by padding in a large array of structs; a slowdown from a per-request allocation.
- **See it in:** no Lambdaria link. Compare: C1 `rust-zero-cost-and-memory-layout`.
- **Reference:** cppreference, "Objects and alignment", "alignas"; C++ Core Guidelines `Per.19`.
- **Prerequisite:** Task 40.

**Task 42 · boss `cpp-heisenbug`.** It requires Tasks 38–41.

### Tasks 43–66 and 69–73: C/C++ variants of the core (Conteúdo; QA Conteúdo)

The format already exists (ADR 035), so these need only Task 1 on `main`. They start after island 8's boss (Task 42) is merged (Choice 6). One task is one batch of 3–5 masters of one core island, in the core's order, as one PR pair. Bound chapters come from `docs/content-tagging-c0.md`. The core Linux island is language-neutral and gets no variants; masters added by `core-curriculum-gaps.md` get theirs in Tasks 69–73.

**Procedure (every batch):**
- [ ] **Step 1: Neutral chapters.**
  - For each Java code block of an `example` or `idea` file, add one `c-cpp` variant in PT and EN, written in **C++** by default, or in **C** where the point is low-level (sockets, bits, bytes on the wire), with its own file name, command, deps, real output and notes on the same teaching lines (ADR 035: `[[chapters.files.variants]]` with `track = "c-cpp"`, and an info string `cpp name=<file>` or `c name=<file>`).
  - The program teaches the same point, idiomatically (Review Focus 6). PT and EN copies have the same line count as each other.
  - A Java example about a JVM-only fact gets the C/C++ way of the same idea, not a port of the JVM API; where no counterpart teaches the point (for example, an annotation-driven framework feature), the block gets no variant and the existing notice shows.
  - Blocks in `sql`, `yaml`, `bash` and other non-track languages get no variant.
  - A core example whose needs are not in the pin table (a JWT or WebSocket library, a crypto library) gets no variant unless the Tech Lead files a Dev pin PR first; the batch lists those blocks.
- [ ] **Step 2: Language-bound chapters.** Write a C/C++ chapter variant (ADR 035: `[[chapters.variants]]`, a `# Title {track=c-cpp}` heading) about the C/C++ way of the same thing. Examples:
  - money as `int64_t` minor units with `ckd_add`/`ckd_mul`; no decimal type in the standard library;
  - plain libpq queries for the N+1 chapter (a query per row vs `= ANY($1)` or a join);
  - unsigned wraparound for the rolling-hash chapter (defined for unsigned types), and `<bit>` (`std::popcount`, `std::rotl`) for the bit chapters;
  - `std::vector`, `std::unordered_map`, `std::priority_queue` for the collections chapters;
  - threads, mutexes and atomics next to Java threads for the concurrency chapters.

  Its questions are new ids tagged `c-cpp`.
- [ ] **Step 3: Quiz.** Every question, trap and incident with Java code gets a same-id `c-cpp` variant (ADR 035), in PT and EN, with `name` set where the file name differs. A question tagged `java` only because its code is SQL, YAML or shell may already have been retagged `neutral` by an earlier track; otherwise the retag is done here, listed in the PR.
- [ ] **Step 4:** Run `run-examples --track c-cpp --only core/<island>` (PT and EN), `check content`, `check-quiz` (per track, no baseline writes) and `pair`.
- [ ] **Step 5: Commits.** `feat(content): core <island> <NN–NN> in C/C++` in each repository.

**Done when (every batch):**
- All three CIs are green (a core PR runs every examples job), and the per-track gap and length checks for `c-cpp` pass with no baseline entry.
- QA Conteúdo plays one chapter of the batch on staging as a C/C++ account and as a Java account. The C/C++ account sees the C/C++ file names, code and questions; the Java account and the accounts of the other tracks with variants see no change.
- QA Conteúdo reviews the `pair` sample. Not visual.
- If a batch's PR goes over about 30k words, the Tech Lead splits it before delegating.

| Task | Core island | Masters (NN) | Bound chapters to write | Notes |
|---|---|---|---|---|
| 43 | Networking + AI | networking 01–03, ai 01–02 | 2 (networking 02, 03) | first batch: the Tech Lead reviews it before the next starts; POSIX sockets in C |
| 44 | Algorithms | 01–04 | about 7 (`algo-java`, `algo-binary-search`, `algo-memory`) | `std::lower_bound`, midpoint overflow, struct layout |
| 45 | Algorithms | 05–08 | about 4 | `algo-recursion`: stack size and overflow; `algo-hash`: `std::hash` and buckets |
| 46 | Algorithms | 09–12 | 0 | |
| 47 | Algorithms | 13–15 | about 4 (`algo-concurrent`) | `std::thread`, `std::mutex`, `std::atomic` |
| 48 | Algorithms | 16–17 | about 6 (`algo-rolling-hash`, `algo-collections`) | `uint64_t` wraparound; STL containers |
| 49 | Algorithms | 18–21 | 0 | |
| 50 | Algorithms | 22–25 | about 6 (`coding-bits`, `coding-practical-java`) | `<bit>`, shifts on signed vs unsigned (UB cases sanitized) |
| 51 | Delivery | 01–05 | about 3 (`testing`, `containers-12-factor`) | doctest; static binaries and minimal images |
| 52 | Delivery | 06–09 | 0 | |
| 53 | Data | 01–04 | about 6 (`transactions-acid`, `orm-jpa-n1`) | libpq transactions; N+1 with plain queries |
| 54 | Data | 05–08 | about 1 | |
| 55 | HTTP & Security | 01–05 | 0 | |
| 56 | HTTP & Security | 06–10 | 1 (`cors-csp`) | a CORS and CSP handler in cpp-httplib |
| 57 | Scale & Observability | 01–03 | 2 | structured logs to stderr; metrics counters with atomics |
| 58 | Scale & Observability | 04–06 | 1 | |
| 59 | Architecture | 01–04 | 0 | |
| 60 | Architecture | 05–08 | 1 (`real-time`) | no WebSocket pin: the bound chapter teaches the idea over a raw TCP framing example, or the Tech Lead files a pin PR first |
| 61 | Architecture | 09–11 | 0 | |
| 62 | Fintech | 01–04 | about 4 (`fin-money`) | `int64_t` minor units with checked arithmetic |
| 63 | System Design | 01–04 | 0 | |
| 64 | System Design | 05–08 | 0 | |
| 65 | Career | 01–05 | 0 | |
| 66 | Career | 06–09 | 2 (`project-service`, `project-platform`) | cpp-httplib services |
| 69 | Networking + AI | networking 04, ai 03–05 | 0 | C++; `std::map` where the order is printed, since `std::unordered_map` promises none; `int64_t` for the counters |
| 70 | Architecture | 14–17 | 0 | C++: abstract classes with a virtual destructor for the ports; passing a derived object by value slices it, which matters in the substitution example |
| 71 | Architecture | 18–20 | 0 | C++: an abstract class with virtual methods for the sealed type (the example teaches polymorphism, so no `std::variant`); durable steps as `std::function` |
| 72 | Data | 09–12 | 0 | C++: `std::map` for state and windows, `std::optional` for a missing value |
| 73 | Delivery + Scale & Observability | delivery 10, scale-observability 07–08 | 0 | C++: hand-written doubles behind an abstract class, no mocking library; the default locale groups no thousands, so a short helper |

**Tasks 69–73** cover the core masters with Java code that no batch above lists, because the core grew after the table was written. They keep new numbers so that no existing task changes its number; they run after Task 66 and before the close (Task 68). None of these masters has a language-bound chapter on `main` on 2026-12-24, and their Java examples use only the JDK, so no batch is expected to need a pin PR.

**No variant needed:** `http-security` 11–13, `architecture` 12–13, `career` 10–12 and `linux` 01–08 have no Java code and no question tagged `java` on `main` on 2026-12-24, so they get no variant.

The counts are read from the C0 tagging table, as in C1–C5. The Conteúdo bot confirms them at the start of each batch.

**Reference:** none (content only). The study note for these tasks points to ADR 035.

### Task 67: C and C++ highlighter in the client IDE (Dev; visual: QA Lambdaria + Designer)

**Gate:** C1 Task 68 (the Rust highlighter) is merged, so the tokenizer tables and their shape are settled. It may run any time after that, in parallel with the content; nothing in C8 waits for it. Until it merges, C and C++ code show as plain text.

**Files:** `crates/client/src/ui/ide/highlight.rs` and its tests (and the module comment that lists the colored languages).

**Behavior:**
- `"c"` maps to a C tokenizer and `"cpp"` and `"c++"` to a C++ tokenizer that extends it (one scanner, two keyword tables): C23 keywords (including `bool`, `true`, `false`, `nullptr`, `constexpr`, `static_assert`, `typeof`), C++23 keywords on top (`class`, `template`, `concept`, `requires`, `co_await` and the rest), `//` and `/* */` comments, string and character literals with escapes and prefixes (`u8`, `L`), C++ raw strings `R"delim(...)delim"` across lines, numbers with `'` digit separators, `0x`/`0b` prefixes and suffixes (`u`, `ll`, `f`, `z`), and preprocessor lines (`#include`, `#define`) in the existing annotation class, with `<...>` after `#include` as a string.
- It uses the existing token classes and colors (`Kind`), so no new color is introduced.
- The tokenizer is written as data (keyword tables and `Rules` flags), reusing the existing scanner where possible.

- [ ] **Step 1: Failing tests:** `c_keywords`; `cpp_keywords_extend_c`; `c_and_cpp_comments`; `cpp_raw_string_spans_lines`; `char_literal_and_prefixes`; `numbers_with_separators_and_suffixes`; `preprocessor_line_and_include_path`; `unknown_lang_stays_plain`.
- [ ] **Step 2:** Implement, then measure `gzip -9` of the release `.wasm` and state the growth in the PR (ADR 037: ceiling 1,048,576 B).
- [ ] **Step 3: Commit.** `feat(client): C and C++ syntax highlighting in the IDE`

**Done when:** the tests pass and the `.wasm` is within the ADR 037 ceiling, with its growth stated; QA Lambdaria and the Designer approve the same head (the Designer compares screenshots of one C, one C++ and one Java example on staging with the M3 IDE reference). If the diff fits the lean-review rule, QA is skipped and only the Designer reviews, and the PR says so.

**Rust Book:** ch. 6, 8, 13.

### Task 68: Close C8 (Conteúdo for the docs PR; QA Conteúdo runs the checklist)

**Gate:** every core batch (Tasks 43–66 and 69–73) is merged. A core master with Java code that joined the core since then and is in no batch gets one first.

**Files:**
- Create `docs/manual-tests/c8-c-cpp-track.md`, the checklist below, rerun by QA Conteúdo whenever C/C++ content changes.
- Update `content/README.md` (tree), `CHANGELOG.md`, `AGENTS.md` (if the layout table names tracks) and `docs/adr/README.md` (if the ADR 034 row text changed).
- Update `docs/superpowers/plans/2026-12-03-roadmap.md`: row 7 gains "C8 · C/C++: done", and links the manual test.

**Staging checklist (QA Conteúdo, on the recorded SHA):**
- `/health` shows `"content":"ok"` with the new version.
- The catalog shows the C · C++ tab with 8 islands in PT and in EN. Island 1 is open and islands 2–8 are locked for a new account.
- **A guest**, in PT and in EN: plays a `c-fundamentals` chapter with a trap, an incident and every question type; keeps it after a reload; fights `c-silent-overflow` (generic figure).
- **An account on the C/C++ track:**
  - beats `c-silent-overflow`, and `c-pointers-and-memory` opens;
  - plays one chapter in `cpp-concurrency` and one in `cpp-backend`, opened through the debug route or a seeded progress as the M3 checklist does;
  - opens a core master with a bound chapter (`fin-money`) and sees the C/C++ chapter variant, file names, commands and questions;
  - gets a C/C++ variant in a spaced review;
  - sees C and C++ code colored in the IDE, if Task 67 is merged;
  - if M4 Task 17 is on staging: sails to `c-cpp/c-fundamentals` from the dock and sees the generic island in the C/C++ biome (stone towers).
- **Accounts on the other tracks** see the same core chapters exactly as before C8.
- The `.wasm` size is within the ceiling (ADR 037); apart from Task 67, C8 changes no client code.
- The M3 checklist and the checklists of the closed tracks still pass.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances. `stats --content content --quiz ../lambdaria-quiz` reports the C/C++ track (8 islands, 32 masters, 160 chapters or the reconciled number, 8 bosses) in PT and EN; every `c-cpp` output and every core `c`/`cpp` variant is matched.
- [ ] **Step 2:** QA Conteúdo runs the checklist and records the SHA.
- [ ] **Step 3: Commit.** `docs: close C8 (C/C++ track)`

**Done when:** all CIs are green on `main`, the checklist passes on the recorded SHA, and `deploy-staging` for the merge commit is green.

---

## Order and parallel work

C8 is the eighth track in the order (C1 Rust, C2 Kotlin, C3 Python, C4 JS/TS, C5 Go, C6 C#, C7 PHP, **C8 C/C++**, C9 Ruby). All 10 launch tracks are active from 2026-12-14 (owner decision). Runners are built in the order C#, PHP, C/C++, Ruby, interleaved with the M4 tasks; skeletons follow the same order; masters only after the track's runner is on `main`.

**The Dev's queue.** Runner tasks go ahead of the Dev's milestone work, one at a time:
1. the task in progress, finished;
2. C6 Task 1 and C7 Task 1 (their runners), in that order, if not done yet;
3. **C8 Task 1** (C/C++ runner), after the C6 and C7 runners, so the runner is on `main` before the masters start. If the Dev is idle earlier, the Tech Lead may pull it forward. Until island 1 merges, the job reports 0 examples and, thanks to the path filter, costs nothing on other tracks' PRs;
4. back to the milestones;
5. C8 Task 67 (highlighter) whenever C1 Task 68 has merged, between milestone tasks.

| Step | Code front (Dev; QA Lambdaria) | C8 content front (Conteúdo; QA Conteúdo) |
|---|---|---|
| 1 | C8 Task 1 after the C6 and C7 runners, then its review. | Waits for the runner. |
| 2 | Task 1 merged; `deploy-staging` green. Dev back to the milestones. | Task 2 (skeleton), then island 1 as soon as Task 1 is on `main`. |
| 3 | Pin PRs only when a batch needs a library (rare). Task 67 after C1 Task 68. | Islands 2–8 (Tasks 8–42), one PR pair per island, in order. |
| 4 | — | Tasks 43–66 and 69–73 (core variants), after Task 42. |
| 5 | — | Task 68, after every core batch, with QA Conteúdo. |

**Rules:**
- **No master starts before Task 1 is on `main`.**
- **An island merges as one PR pair, boss included.** The next island's PR opens only after the previous one is merged.
- **QA Conteúdo order:** one PR pair at a time, oldest first across the active tracks, taking turns in track order when several wait.
- **Merge collisions.** Content PRs of different tracks touch different folders, but all may touch `content/GLOSSARY.md`, `content/i18n.toml`, `content/README.md` and, in core batches, the same core masters. The second PR rebases after the first merges; a core batch of one track never runs at the same time as another track's batch for the same core island.
- **A failed `deploy-staging` after a content merge comes first.** The author fixes it before anything else, and the Tech Lead tells the owner in the channel.
- **One open task per active track.** Content rows: one per island (`[Conteúdo] C8 Tasks X–Y: island N <island-id>`), one per core batch (`[Conteúdo] C8 Task <n>: core <island> <NN–NN>`) and one each for Tasks 2 and 68. Code rows (`C8 Task 1: C/C++ runner`, `C8 Task 67: C/C++ highlighter`) have `owner = Dev`.

## Choices made where the spec is silent

Each choice is the simplest one and easy to undo. Each one is recorded in ADR 034's C and C++ section or in the content docs, where it applies.

1. **Every island, master and boss id starts with `c-` or `cpp-`,** by the language it teaches. No such id exists yet, and the prefixes avoid clashes with plain names and other tracks.
2. **8 islands with 32 masters, 5 chapters each (4 + extra).** Every spec 7.2 topic is covered; `types-memory` spans two islands and island 8 carries two topics (see "Why this order differs").
3. **Island refs are `c-cpp/<island-id>`** and island ids equal folder names, unique across the tree. The client's island palettes are keyed by bare island id; no C/C++ id matches, so each gets a fallback hue.
4. **Each boss has 8 attacks and 4 phase 2 items**, as in C1–C5. One boss per island.
5. **Staging shows the C · C++ tab with empty islands while C8 runs**, as C1–C5 did.
6. **Core variants come after the track.**
7. **PT code uses Portuguese identifiers in ASCII**, with the C and C++ naming conventions of Global Constraints.
8. **One LLVM archive pins the compiler, libc++, the sanitizers, clang-tidy and clang-format; the runner image pins glibc, Valgrind and libpq.** A reader reproduces the setup with the same archive on Ubuntu 24.04.
9. **Header-only pins with SHA-256, one `include/` folder per example with only its pins.** Adding a library is a Dev PR.
10. **No printed timings, no fuzzing runs.** Performance examples print facts (sizes, alignments, allocation counts, copy counts). libFuzzer is shown, never run.
11. **The runner is a dated section of ADR 034, not a new ADR.**
12. **Builds and package managers are taught, not run** (CMake, Make, vcpkg, Conan).
13. **The Atlas has no C or C++ material to convert** (checked 2026-12-14). All masters are new and original.
14. **Merge order: the quiz PR first, then the public PR.**
15. **Conteúdo merges its own PR pairs; the Dev merges Tasks 1 and 67.**
16. **References are cited by page title, clause title or rule id**, without quotes or version-bound links.
17. **"See it in" never points at a Lambdaria file as C or C++.** Lambdaria has no C or C++ code; Rust files are named as comparisons (every `crates/` path named as a comparison exists on `main` as of 2026-12-24).
18. **No island map work.** The islands use the generic island of M4 Task 17 in the C/C++ biome (stone towers).
19. **One file per example.** Headers and multi-file layouts are shown, not run.
20. **Normalization is applied to both sides** for paths, process ids, addresses and cut sanitizer reports; the first lesson that shows a sanitizer report says so in a note.
21. **`clang-format` on every block, warning-free builds outside island 1.** Formatting keeps PT/EN copies aligned, and warnings in a lesson model bad habits.
22. **Sanitizers on by default.** ASan and UBSan cost little at this size and turn undefined behavior, the hardest C/C++ topic, into a readable, deterministic output.
23. **The runner's integration tests use the prefix `ccpp_`,** because `c_` and `cpp_` are substrings of other test names.
24. **The highlighter is part of this plan (Task 67)**, small, and never blocks content.
25. **One island per PR (owner, 2026-12-13).**

## Decisions

Decided by the Tech Lead on 2026-12-14, under the owner's delegation of tracks C2–C10. None of them adds spending.

1. **One track, C first, then modern C++.** Islands 1–2 and two later masters are C; the rest is C++23. Backend C++ is where the jobs are; C is where the memory model is clearest.
2. **Toolchain: LLVM 23.1 (newest patch on the day Task 1 starts), from the official release archive, SHA-256 pinned, on `ubuntu-24.04`.** Clang 23 has complete C23 and broad C++23 support, libc++ 23 has `std::print`, `std::expected`, `std::flat_map` and `std::ranges::to`, and the archive brings the sanitizers, clang-tidy and clang-format at the same version. C23 and C++23 are the current published standards; C17 and C++20 are mentioned only where a feature is newer.
3. **libc++ for C++, glibc for C.** The C++ standard library moves only with the pinned compiler.
4. **Sanitizers on by default; optimized, race and Valgrind modes on request.**
5. **Libraries: doctest, nlohmann/json and cpp-httplib (single headers, MIT) and the system libpq.** They are the smallest common choices for tests, JSON, HTTP and PostgreSQL that need no build system. No Boost, no framework, no ORM.
6. **Licenses: only permissive.** LLVM is Apache-2.0 with LLVM exception; the headers are MIT; libpq is under the PostgreSQL License; nothing is shipped.
7. **Backend island in-process over loopback.** Servers start on a thread and are called from `main`, so outputs are deterministic and nothing listens after the run.
8. **The highlighter (Task 67) waits for C1 Task 68**, and its size cost is checked against the ADR 037 ceiling.
9. **Cost: US$ 0.** The `c-cpp-examples` job runs on free standard runners of the public repository; downloads are free and cached; the CI path filter keeps it off other tracks' PRs.

---

**ADRs changed in C8:** 034 gains the section "C and C++ (C8 Task 1)". No new ADR.

**Owner actions:** none. No new accounts, secrets or spending.
