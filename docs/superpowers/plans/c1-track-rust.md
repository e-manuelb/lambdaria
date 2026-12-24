# C1 · Rust Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot and content tasks to the Conteúdo bot (the content author). The QA bot validates every task. The Designer bot reviews only the one visual task (Task 68).

> **Status:** Approved by the Tech Lead on 2026-12-07; confirmed by the owner on 2026-12-14.

**Goal:** the Rust track is playable on staging, in PT and EN. It has 8 islands (spec 7.2's minimum curriculum) with 31 masters and one boss per island. Every shown output comes from really running the code. The core masters with Java code also get their Rust variants: code blocks, language-bound chapters and the quiz questions that show code. A player on the Rust track sees Rust everywhere it exists.

**Architecture:**
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` becomes a per-language runner behind a trait. The Java runner is unchanged and becomes one implementation. A new Rust runner builds a generated cargo project with a pinned toolchain and pinned crates (Task 1, ADR 034).
  - The lesson format, checks and views gain **track variants in the core** beyond a code block: a variant's own file name, command and deps, and per-track variants of a language-bound chapter (Task 3, ADR 035).
  - The quiz format and `check-quiz` gain per-track variants of questions, traps and incidents, and the length and gap checks run per track (Task 4, ADR 035).
- **`server`:** the study session and reviews pick the variant for the player's track (Task 4). Nothing else changes.
- **`client`:** picks the chapter variant and shows the variant's file name and command (Task 3). A Rust highlighter waits on the owner's `.wasm` budget decision (Task 68). Until then, Rust code shows as plain text.
- **`content/rust/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/rust/` plus `bosses/rust-*` (private):** the track, in the same format as `content/java/`.
- **No new service and no cost.** The Rust examples run in the existing free `content` workflow. The sqlx examples use a PostgreSQL service container, the same pattern `ci` already uses.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 4 (Rust stack);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, prerequisites from another track, guests on the first island);
- 7.1 (code variants per track, neutral and language-bound chapters, tags, real outputs);
- 7.2 (Rust row, minimum curriculum, at least one boss);
- 7.3 (two repositories, CI rules, length limits, translation, the content pipeline writes the content);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three);
- 13 (C1).

ADRs 003, 004, 013, 014, 015, 017, 029, 031 and 033.

**Owner decisions this plan applies (2026-12-07):**
- **Who does the work:**
  - content tasks go to the new Conteúdo bot, and code and tooling tasks go to the Dev;
  - QA validates everything;
  - one island per task and per PR (all its masters and its boss), paired with its `lambdaria-quiz` PR; core variants in batches of 3–5 masters;
  - PT and EN are written together, in the same PR.
- **Real outputs:** every output shown comes from really running the code.
- **Originality:** the content is original. Nothing is copied from books, courses or the Rust Book text. Lessons cite chapters only, as "see Rust Book ch. N" (PT: "veja o Rust Book, cap. N").
- **Pacing:** at most 2 fronts in parallel (code and content), because QA is the bottleneck.
- **Track order:** Rust first, then Kotlin, Python, JS/TS, Go, C#, C/C++, PHP and Swift (Swift moved to after v1, 2026-12-14).
  - This differs from spec 13 and from roadmap row 7, which say Rust, Go, Python, JS/TS, Kotlin, C#, C/C++, PHP, Swift (historical list; Swift moved to after v1, 2026-12-14).
  - The docs PR that commits this plan also updates both lines, citing this decision.
- **Boss art (M3, open question 6):** Rust bosses use the generic figure. No Designer work.

## Global Constraints

- **Carried over from M0–M3 and C0:**
  - English in the repository, except translations (`pt.md`, `pt.toml`, the PT island and track files);
  - teaching comments `// Book ch. N (topic): ...` in Rust code of `crates/`;
  - no hardcoded visible text;
  - no secrets or personal data;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments.
- **The split between the repositories is absolute (ADR 004).**
  - No question, option, answer, bug line, `why`, hint, trap code, incident log or boss attack goes into `content/` or into this plan.
  - This plan names traps and incidents by **topic only**.
  - Test fixtures stay synthetic.
- **Done means, for code tasks:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci` pass;
  - `content.yml` passes when the content tool changes;
  - the quiz `check` passes when the quiz format changes;
  - the `.wasm` stays within the budget in force (M3: 525,800 B gzip), unless Task 68 has the owner's new number.
- **Done means, for content tasks:**
  - `ci` passes (`lambdaria-content check content`);
  - `content.yml` passes (real outputs, PT and EN);
  - the quiz `check` passes (cross references, full lengths, gaps).
- **No baseline growth.** New content adds no entry to `checks/gaps-baseline.toml` or `checks/length-baseline.toml`. A finding is fixed in the text, by teaching the term or declaring a prerequisite (ADR 017).
- **Atlas sizes.** A chapter is at most 550 words and the extra at most 800, lesson and questions counted together. A note is at most 30 words. Every limit holds in PT and in EN.
- **Code in lessons:**
  - **Edition 2024**, the toolchain pinned in Task 1, and only crates from Task 1's pin table.
  - **Each language has its own copy** (C0 decision 1).
    - PT code uses Portuguese identifiers, strings and comments, in ASCII (no accents, so `non_ascii_idents` never matters).
    - EN code uses English ones.
    - Both copies have the same line count, line for line.
    - Each output is produced by running its own copy.
  - **Deterministic programs only:**
    - no printing of `HashMap` or `HashSet` iteration order (sort first, or use `BTreeMap`);
    - no thread or task interleaving in the output (join first, then print in a fixed order);
    - no timings, no addresses, no random numbers without a fixed seed;
    - no network beyond the local PostgreSQL service;
    - no files outside the run's working directory.
  - An output that truly cannot be the same on every machine goes into `run-examples-varies.toml` with its reason, as ADR 017 allows. QA rejects any other entry.
  - **Servers are exercised in-process.** Axum examples call the router with `tower::ServiceExt::oneshot`, open no port and end on their own.
  - **Programs that do not compile are shown on purpose**, and the ownership island relies on them. Their output is the real compiler message from the pinned toolchain (Task 1's `cargo build` mode).
- **Ids.**
  - Master, technique and boss ids are English kebab-case and unique across the whole tree.
  - Every Rust master and boss id starts with `rust-`. Several plain names are already taken: `testing`, `concurrency`, `exceptions`, `types-and-memory` and `collections-and-generics`.
  - Ids are never renamed once merged (ADR 029).
- **Tags.** Every question of a Rust track master is tagged `rust` and has `lang = "rust"` when it shows code.
- **Two repositories per content task.**
  - One PR in each, linked in both bodies.
  - QA's verdict names both head SHAs.
  - **Merge order changes from C0:** merge the **quiz PR first**, then the public PR right away.
    - Since M3, every public merge deploys to staging and imports `content/` together with quiz `main` (`docs/deploy.md`, "The import step").
    - A public half merged before its quiz half fails that import (a slot without its trap), and the deploy stops.
    - Merged the other way round, the public merge's deploy imports both halves.
  - While the public PR is open, the quiz PR's CI runs through `workflow_dispatch` with `lambdaria_ref` set to the public branch.
  - After both merges, re-run the quiz `check` on `main`.
  - The Tech Lead checks `deploy-staging` for the public merge commit.
- **Merges** follow the owner's autonomy rule.
  - The author bot merges after QA approves both current heads: the Dev for code, Conteúdo for content.
  - A visual task also needs the Designer's approval of the same SHA.
- **Dependencies (spec 16).**
  - Each new dependency of a crate in `crates/` is justified in its PR. Task 1 needs none beyond what `crates/content` has, unless the Dev justifies one.
  - The crates in Task 1's pin table are not dependencies of Lambdaria. They are only for the lesson examples.

## Review Focus

1. **Answer leakage.** `check content` rejects assessment keys. QA greps every content PR's public diff for the quiz PR's `why` and `hint` strings. Nothing assessing appears in `content/`.
2. **Real outputs.** Every `output` block in `content/rust/**`, and every `rust` block of the core, is matched by `run-examples` on the pinned toolchain. QA reruns one master locally from a clean checkout.
3. **Fairness.**
   - The gap checks pass with no new baseline entry.
   - Every boss's right techniques are taught by its required masters (`check-quiz`).
   - Prerequisites from the core are declared where a chapter builds on them.
4. **PT/EN parity.** Same chapters, files, slots, line counts, note lines, question ids, option counts and answers. QA reviews the 10-question `pair` sample of each PR for meaning and difficulty.
5. **Originality.**
   - QA spot-checks 3 paragraphs per PR with a web search for exact phrases, and rejects any copied passage.
   - Code examples are written for the lesson, not copied from docs, the Rust Book or crate READMEs.
6. **Track variants (Tasks 3 and 4).**
   - A Java player sees exactly what they saw before.
   - A Rust player sees the Rust variant where it exists, and the original with the existing notice where it does not.
   - Progress, review and question ids are unchanged.
   - No answer field reaches the client.

## Curriculum

Eight islands in the minimum-curriculum order of spec 7.2.
- Each master has 5 chapters: 4 required plus 1 extra. A master may have 4 (3 + extra) when the topic is small.
- Each master teaches 3 techniques. The table under each boss lists their **names**; the ids are chosen in the master's task.
- `topic` in each master's `meta.toml` is the island's curriculum topic.

| Order | Island id | EN name | PT name | `topic` | Masters | Boss |
|---|---|---|---|---|---|---|
| 1 | `fundamentals` | Fundamentals | Fundamentos | `fundamentals` | 4 | `rust-compiler-gate` |
| 2 | `ownership` | Ownership & Borrowing | Posse e Empréstimo | `types-memory` | 4 | `rust-borrow-warden` |
| 3 | `traits-collections` | Collections, Generics & Traits | Coleções, Genéricos e Traits | `collections-generics` | 4 | `rust-orphan-impl` |
| 4 | `errors` | Errors | Erros | `errors` | 3 | `rust-unwrap-phantom` |
| 5 | `concurrency` | Concurrency & Async | Concorrência e Async | `concurrency` | 4 | `rust-stalled-executor` |
| 6 | `backend` | Backend: Axum, Tokio & sqlx | Backend: Axum, Tokio e sqlx | `backend` | 4 | `rust-hung-handler` |
| 7 | `tooling` | Testing & Tooling | Testes e Ferramentas | `testing-tooling` | 4 | `rust-flaky-suite` |
| 8 | `performance` | Runtime & Performance | Runtime e Desempenho | `runtime-performance` | 4 | `rust-hot-loop` |

The PT names are proposals. Conteúdo adds them to `content/GLOSSARY.md` in Task 2 and may refine them there.

### 1 · `fundamentals` (always open; guests can play it)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `rust-cargo-first-program` | From `cargo new` to a running program | Cargo project layout, `main`, printing, bindings and shadowing, reading compiler errors. |
| 02 | `rust-types-and-control-flow` | Types and control flow | Scalars, casts, overflow, tuples and arrays, expressions, `if`/`loop`/`while`/`for`. |
| 03 | `rust-structs-enums-match` | Structs, enums and `match` | Structs and methods, enums with data, `Option`, exhaustive `match`, `if let`, `let else`. |
| 04 | `rust-modules-and-crates` | Modules, crates and visibility | Packages and crates, modules, privacy, `use` and re-exports, crates.io and semver. |

**Boss `rust-compiler-gate`, "The Compiler at the Gate".** Techniques in play:
- Read the first error first;
- Shadow instead of `mut`;
- `cargo check` before `cargo run`;
- Overflow is a bug in debug;
- `if` is an expression;
- Checked arithmetic at the edges;
- Make invalid states unrepresentable;
- `match` covers every case;
- `let else` for the early exit;
- Private by default;
- `pub(crate)` for the inside;
- One crate, one job.

### 2 · `ownership`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `rust-ownership-moves` | Ownership and moves | Stack and heap, `String` vs `&str`, moves, `Copy` and `Clone`, `Drop` at scope end. |
| 02 | `rust-borrowing` | Borrowing and slices | `&` and `&mut`, many readers or one writer, where a borrow ends, slices. |
| 03 | `rust-lifetimes` | Lifetimes | Dangling references, `'a` annotations as relations, elision, references in structs, `'static`. |
| 04 | `rust-smart-pointers` | Smart pointers | `Box`, `Rc`, `RefCell`, `Weak` and cycles, `Drop`, `Arc` preview. |

**Boss `rust-borrow-warden`, "The Borrow Warden".** Techniques in play:
- Moved means gone;
- Borrow instead of clone;
- `Copy` only for plain data;
- Many readers or one writer;
- Slices, not indexes;
- Shorten the borrow;
- Elision first, annotations second;
- Return owned data;
- `'static` means owned or eternal;
- `Box` for size, `Rc` for sharing;
- `RefCell` checks at run time;
- `Weak` breaks the cycle.

### 3 · `traits-collections`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `rust-vec-string-hashmap` | Vec, String and HashMap | `Vec` and capacity, UTF-8 strings, `HashMap` and the `entry` API, ordered maps and sets. |
| 02 | `rust-generics-traits` | Generics and traits | Generic types, defining traits, bounds and `impl Trait`, derive, the orphan rule. |
| 03 | `rust-iterators-closures` | Iterators and closures | Closures and captures, `Iterator`, adapters, laziness, `collect`. |
| 04 | `rust-trait-objects` | Trait objects and conversions | `dyn Trait`, static vs dynamic dispatch, dyn compatibility, `From`/`TryFrom`, `Display`. |

**Boss `rust-orphan-impl`, "The Orphan Impl".** Techniques in play:
- Reserve the capacity;
- Strings are bytes, not chars;
- `entry` instead of get-then-insert;
- Bound only what you use;
- Derive the obvious traits;
- `impl Trait` in argument position;
- Iterators are lazy;
- `collect` into a `Result`;
- `move` closures own their captures;
- `dyn` for mixed lists;
- `From` for conversions;
- `Display` for users, `Debug` for developers.

### 4 · `errors`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `rust-panic-vs-result` | Panic or Result | `panic!` and exit code 101, `Result`, `unwrap`/`expect`, bugs vs expected failures, `ExitCode`. |
| 02 | `rust-question-mark-and-conversions` | The `?` operator and conversions | `?` on `Result` and `Option`, `From` for errors, `Box<dyn Error>`, combinators. |
| 03 | `rust-error-types` | Designing error types | Error enums, `Display` + `Error`, `source` chains, `thiserror` vs `anyhow`, collecting errors. |

**Boss `rust-unwrap-phantom`, "The Unwrap Phantom".** Techniques in play:
- Panic on bugs, `Result` on failures;
- `expect` with a reason;
- Exit with a code;
- `?` converts with `From`;
- `ok_or` from `Option` to `Result`;
- `main` returns `Result`;
- One error enum per library;
- Keep the source chain;
- `anyhow` at the application edge.

### 5 · `concurrency`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `rust-threads-send-sync` | Threads, Send and Sync | `thread::spawn`, `join`, scoped threads, `Arc<Mutex<T>>`, `Send` and `Sync`, lock order. |
| 02 | `rust-channels` | Message passing with channels | `mpsc`, closing by dropping senders, bounded channels, Tokio `mpsc` and `oneshot`, actors. |
| 03 | `rust-async-await` | async and await | Lazy futures, a runtime, `.await`, `join!`, `spawn`, `select!`, blocking in async. |
| 04 | `rust-async-in-practice` | Async in practice | Shared state across tasks, `Send` futures, timeouts and cancellation, graceful shutdown. |

**Boss `rust-stalled-executor`, "The Stalled Executor".** Techniques in play:
- Join every handle;
- `Arc<Mutex<T>>` for shared state;
- Lock in one order;
- Share by communicating;
- Bounded channels push back;
- Drop the sender to end the loop;
- Futures do nothing until awaited;
- `join!` for concurrency;
- `spawn_blocking` for blocking work;
- No std lock across `.await`;
- A timeout on every remote call;
- Cancellation drops the future.

### 6 · `backend` (Lambdaria's own stack)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `rust-axum-routing` | HTTP with Axum | Router and handlers, extractors, shared state, `IntoResponse` and status codes, tower layers. |
| 02 | `rust-serde-json` | serde and JSON | Derive, attributes, tagged enums, versioned envelopes, unknown fields. |
| 03 | `rust-sqlx-postgres` | PostgreSQL with sqlx | Pools, queries and binds, `FromRow` and `NULL`, transactions, migrations. |
| 04 | `rust-websocket-and-state` | WebSockets, tracing and shutdown | WebSocket upgrade, one task per connection, rooms, `tracing`, per-connection limits. |

**Boss `rust-hung-handler`, "The Hung Handler".** Techniques in play:
- Extractors validate input;
- State through `Arc`;
- `IntoResponse` for errors;
- `deny_unknown_fields` at the edge;
- Tagged enums for messages;
- Version the envelope;
- Bind, never format;
- One transaction per use case;
- A pool below the server's limit;
- One task per connection;
- A rate limit per connection;
- Graceful shutdown drains.

### 7 · `tooling`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `rust-unit-and-integration-tests` | Unit and integration tests | `#[test]`, asserts, `tests/`, `should_panic`, `#[ignore]`, doc tests. |
| 02 | `rust-cargo-workspaces` | Cargo, workspaces and features | Dependencies and `Cargo.lock`, workspaces, additive features, profiles, `--locked`. |
| 03 | `rust-clippy-rustfmt-docs` | Clippy, rustfmt and docs | rustfmt, Clippy lints and levels, rustdoc, a CI pipeline. |
| 04 | `rust-testing-async-and-db` | Testing async code and databases | `#[tokio::test]`, handlers with `oneshot`, fakes through traits, a database per test. |

**Boss `rust-flaky-suite`, "The Flaky Suite".** Techniques in play:
- Test the public API from `tests/`;
- `should_panic` with `expected`;
- Ignore what needs a service;
- `--locked` in CI;
- Features are additive;
- Workspace dependencies in one place;
- Clippy with `-D warnings`;
- `rustfmt --check` in CI;
- Doc tests stay true;
- `#[tokio::test]` for async;
- A trait for the clock;
- A fresh database per test.

### 8 · `performance`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `rust-zero-cost-and-memory-layout` | Zero-cost abstractions and memory layout | Monomorphization vs `dyn`, `size_of`, niches, allocation and capacity. |
| 02 | `rust-profiling-and-benchmarks` | Measuring performance | Debug vs release, micro benchmarks and `black_box`, profilers, counting allocations. |
| 03 | `rust-unsafe-and-ffi` | unsafe and FFI | What `unsafe` allows, raw pointers and invariants, undefined behavior and Miri, `extern "C"`. |
| 04 | `rust-wasm-and-binary-size` | WebAssembly and binary size | Targets, wasm and the browser, size profiles, measuring gzip size, compile times. |

**Boss `rust-hot-loop`, "The Hot Loop".** Techniques in play:
- Generics are monomorphized;
- `Option<Box<T>>` costs nothing;
- Measure with `size_of`;
- Benchmark in release;
- `black_box` the input;
- Profile before optimizing;
- A `SAFETY` comment on every `unsafe`;
- Miri finds undefined behavior;
- Wrap FFI in a safe API;
- `opt-level = "z"` for size;
- LTO and one codegen unit;
- Measure the gzip size.

---

### Task 1: Per-language runner for real outputs, with Rust (Dev)

**Files:**
- Split `crates/content/src/run.rs` into `crates/content/src/run/`:
  - `mod.rs`: the trait, collecting, judging and normalizing;
  - `java.rs`: today's code, moved;
  - `rust.rs`: new.
- Create `crates/content/data/rust-examples/`:
  - `rust-toolchain.toml`, the pinned toolchain;
  - `Cargo.toml`, the crate pin table as `[workspace.dependencies]` with exact versions and features;
  - `Cargo.lock`, committed.
- Modify:
  - `crates/content/src/varies.rs` (an optional `track` key);
  - `crates/content/src/main.rs` (`--track`);
  - `crates/content/tests/it/run.rs`;
  - synthetic fixtures under `crates/content/tests/fixtures/`.
- Modify `.github/workflows/content.yml`.
- Create `docs/adr/034-per-language-example-runners.md`, and add its row to `docs/adr/README.md`.
- Update `docs/content-format.md` ("Real outputs" and `files.deps`/`files.command` for Rust) and `content/TRANSLATING.md` (Rust code rules).

**Interfaces (suggested shape; the Dev may adjust and records the final shape in ADR 034):**
- The `Runner` trait:
  ```rust
  pub trait Runner {
      fn track(&self) -> Track;                       // which info strings it takes
      fn prepare(&self, examples: &[Example], work: &Path) -> Result<(), RunError>; // fetch deps, build once
      fn run(&self, example: &Example, dir: &Path, timeout: Duration) -> Result<Verdict, RunError>;
  }
  ```
- `run::runners() -> Vec<Box<dyn Runner>>` returns `JavaRunner` and `RustRunner`.
- `collect` takes every example block whose track has a runner, instead of `java` only.
- `Example` keeps `deps` and gains `track` and the raw `command`. The Java-only `jvm_options` moves into `JavaRunner`.

**Behavior of the Rust runner:**
- **The toolchain.**
  - Pinned in `data/rust-examples/rust-toolchain.toml` to an exact stable release (`channel = "1.N.0"`), with the `clippy` component.
  - It is the newest stable on the day Task 1 starts, and never older than 1.85 (edition 2024).
  - It is independent of the repository's `rust-toolchain.toml`, which stays `stable` for building Lambdaria.
- **The version policy.**
  - The pin changes only in a dedicated `chore(content):` PR by the Dev, at most once per content milestone.
  - That PR reruns every Rust example and updates any compiler message that changed.
  - Content PRs never change the pin.
- **One generated cargo workspace per run**, in the work directory:
  - `edition = "2024"`;
  - one member package per example;
  - the code at `src/bin/<stem>.rs`, where `<stem>` is the heading file name without `.rs` (the language's own name, so PT and EN differ);
  - the pin table as `[workspace.dependencies]`, and the committed `Cargo.lock` copied in.
- **Deps.**
  - `files.deps` lists **crate names only** (`deps = ["tokio", "serde"]`).
  - Each name must be in the pin table, where its version and features live. An unknown name is an error.
  - Each member depends only on its own deps (`name.workspace = true`), so an undeclared `use` does not compile.
  - The run never resolves a newer version: it uses the committed lock with `--locked`, rewriting only the member entries.
  - If any non-member entry would change, the run fails and names the crate. Adding or bumping a crate is a separate Dev PR that updates the table and the lock.
- **The initial pin table** covers the curriculum: `tokio`, `axum`, `tower`, `serde`, `serde_json`, `sqlx` (`postgres`, `runtime-tokio`, `macros`, `migrate`), `thiserror`, `anyhow`, `tracing` and `tracing-subscriber`. No benchmark framework: see the choices.
  - Every license must be MIT or Apache-2.0 compatible. The PR lists them.
- **One shared target dir**, `CARGO_TARGET_DIR`, cached in CI.
  - The build happens once, in `prepare`, with `cargo build --workspace --locked`.
  - Members that are expected not to compile are built one by one.
- **The command decides the mode.** `files.command` must be one of the following, optionally with `--release`. Anything else is an error.

  | `files.command` | What is compared with the `output` block |
  |---|---|
  | `cargo run --bin <stem>` | stdout. Stderr too when the recorded output shows a panic (`thread 'main' panicked at`), and then the exit code must be 101. |
  | `cargo build --bin <stem>` | The compiler's stderr. The build must fail (a program shown not compiling on purpose). |
  | `cargo test --bin <stem>` | stdout, run with `-- --test-threads=1`. Durations (`finished in N.NNs`) are normalized. |
  | `cargo clippy --bin <stem>` | Clippy's stderr. The build must succeed. |

  The shown command is `files.command`, with the stem of `files.name` replaced by the heading's stem (the C0 rule, applied to stems).
- **Normalization**, on top of today's (carriage returns, trailing whitespace, trailing newlines):
  - the generated package name and absolute paths are rewritten to the heading file name, so a message reads `--> borrow_rules.rs:4:5`;
  - cargo's status lines (`Compiling`, `Finished`, `Running`) are dropped;
  - `RUST_BACKTRACE` is unset, so panics print the short form.
- **The timeout.** 30 s per example **run**, not per build. The build has its own limit of 15 min for the whole set.
- **The database.** When an example's deps include `sqlx`, the runner creates a fresh database `ex_<index>` on the server in `DATABASE_URL`, passes its URL to the program, and drops it afterwards. Without `DATABASE_URL`, such examples fail with a clear message.
- **The varies list stays.** An entry may add `track = "rust"`, so a core file with Java and Rust variants can list only one of them. Without `track`, the entry means `java`, so the existing entries keep working.
- **Java does not change.** `--source 21` on JDK 25, Maven deps, the `NeedsNewerJava` warning, and its 30 s timeout all stay.
- **The CLI.**
  - `run-examples <content-dir> [--lang pt|en] [--only <island>] [--track java|rust]`.
  - Without `--track`, every runner whose toolchain is found runs.
  - A missing toolchain for a track that has examples is an error, never a silent skip.
- **`content.yml`:**
  - the current job becomes `java-examples`, unchanged;
  - a new job `rust-examples` runs in parallel:
    - it installs the pinned toolchain with `rustup toolchain install` from the pinned file (minimal profile plus `clippy`);
    - it starts the same pinned `postgres` service image as `ci`;
    - it caches `~/.cargo/registry` and the examples' target dir, keyed on the pinned toolchain file, `Cargo.lock` and `Cargo.toml`;
    - it runs `run-examples content --track rust --lang pt`, then `--lang en`;
    - `timeout-minutes: 45`;
  - the path filters gain `crates/content/data/**`.

**ADR 034 records:**
- the trait;
- the toolchain pin and the version policy;
- the pin table plus the committed lock;
- the four command modes and their normalization;
- the database per example;
- the varies `track` key;
- the alternatives rejected:
  - a shell runner per language (lost: untested string glue);
  - one container image per language (lost: slower, and more to maintain);
  - free dependency versions (lost: outputs drift).

- [ ] **Step 1: Failing tests.**
  - `runner_is_chosen_by_block_track`;
  - `java_examples_are_collected_as_before`;
  - `rust_workspace_uses_edition_2024_and_pinned_toolchain`;
  - `rust_deps_must_be_in_pin_table`;
  - `member_gets_only_its_declared_deps`;
  - `rust_command_modes_are_parsed`;
  - `unknown_rust_command_is_an_error`;
  - `panic_output_includes_stderr_and_exit_101`;
  - `build_mode_requires_a_failed_build`;
  - `compiler_paths_are_normalized_to_heading_name`;
  - `test_mode_normalizes_durations`;
  - `cargo_status_lines_are_dropped`;
  - `varies_entry_matches_by_track`;
  - `varies_entry_without_track_means_java`;
  - `timeout_applies_to_run_not_build`;
  - `missing_toolchain_is_an_error`.
  
  The runs themselves are integration tests in `tests/it/run.rs`, `#[ignore]` unless the pinned toolchain (and `DATABASE_URL` for the sqlx fixture) is present. `content.yml` runs them with `--ignored`. They cover:
  - `rust_example_runs_and_matches`;
  - `rust_compile_error_matches`;
  - `rust_test_mode_matches`;
  - `sqlx_example_gets_a_fresh_database`.
- [ ] **Step 2: Implement.** Teaching comments go at:
  - the `Runner` trait and `Box<dyn Runner>` (ch. 18);
  - the command-mode enum and its `match` (ch. 6, 19);
  - the generated `Cargo.toml` strings (ch. 8);
  - the `Result` chains (ch. 9);
  - the timeout thread (ch. 16).
- [ ] **Step 3:** Run `run-examples content --track java` for PT and EN. The results are identical to `main`, with the same counts and the same warnings. Paste both summaries into the PR.
- [ ] **Step 4:** Run the synthetic Rust fixtures locally and in `content.yml`. State the cold and the cached run times in the PR.
- [ ] **Step 5: Commit.** `feat(content): per-language example runners with Rust`

**Done when:**
- Every test passes, including the ignored ones in `content.yml`.
- The Java run reports the same numbers as before.
- `content.yml` has both jobs green.
- ADR 034 and its index row exist.
- QA runs a fixture Rust example locally with the pinned toolchain, and its output matches.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 10, 12, 16, 18, 19.

### Task 2: Rust track skeleton (Conteúdo)

**Files (public):**
- `content/rust/track.toml`: `id = "rust"`.
- `content/rust/pt.toml` and `content/rust/en.toml`: the track's `name` and `intro`.
- For each of the 8 islands, `content/rust/<island>/` with:
  - `island.toml`: `id`, `order` from 1 to 8, `atlas_regions = []`, `bosses = []`. The boss id is added by its boss task, because `check-quiz` requires a listed boss to exist;
  - `pt.toml` and `en.toml`: the island's `name` and a one-sentence `intro`.
- `content/i18n.toml`: add all 8 `rust/<island>` entries now, because PT and EN are written together, so EN is mandatory from the first master on.
- `content/GLOSSARY.md`: the Rust track and island names in PT and EN, and the Rust terms that stay in English in both languages (`borrow checker`, `trait`, `crate`, `lifetime`, `ownership` used as a term, `async`, `future`).
- `content/README.md`: the tree gains `rust/`.

**Files (quiz):**
- `rust/.gitkeep`.
- `README.md`: the tree gains `rust/` and the `bosses/rust-*` naming.

**Behavior:**
- `check content` passes with 8 empty islands.
- Staging then shows a Rust tab with 8 islands and no masters: the catalog shows a track that has islands. Island 1 is open and the others are locked (no boss yet, ADR 031). This is accepted while C1 runs (see the choices).

- [ ] **Step 1:** Write the files. Run `check content` and the quiz `check`.
- [ ] **Step 2: Commits.** `feat(content): Rust track skeleton` (public) and `chore: Rust track folder` (quiz).

**Done when:**
- Both CIs are green.
- QA sees the Rust tab on staging after the public merge's deploy.
- Not visual: the catalog already exists and nothing in its look changes.
- QA checks that the glossary has every island name in both languages.

**Rust Book:** none (content only).

### Task 3: Track variants in the core, lesson side (Dev)

**Why:** today a core file's name and command are file-level (`FileView`). A Rust variant under `Rtt.java` would show "Rtt.java" and `java Rtt.java`. A language-bound chapter also has no way to exist once per track (spec 7.1).

**Files:**
- `crates/content/src/lesson.rs`, `check.rs` and `view.rs` (bump `BUNDLE_FORMAT_VERSION`).
- `crates/shared/src/lesson.rs`.
- `crates/client/src/content.rs` and `crates/client/src/ui/ide/`.
- `docs/content-format.md`.
- Create `docs/adr/035-track-variants-in-the-core.md`, written in this task and completed in Task 4, and add its index row.
- Synthetic fixtures.

**Behavior:**
- **File variants.**
  - In `meta.toml`, an IDE file may list per-track variants, each with `track`, `name`, `command` and `deps`, for example a `[[chapters.files.variants]]` table.
  - In `pt.md` and `en.md`, the variant's code block stays in the same `##` section (the existing "Track variants" rule). A heading suffix or a small TOML line carries the variant's file name in that language. The exact syntax is the Dev's, recorded in ADR 035.
  - `CodeVariant` gains `name` and `command`. The client shows the picked variant's name and command.
  - `run-examples` runs each variant with its own name, command and deps.
- **Chapter variants for language-bound chapters.**
  - A core chapter with `bound = "java"` may have variants for other tracks, each with its own title, summary, files, notes, panels and slots. The variant keeps the **same chapter index**.
  - So progress, receipts and reviews, which count chapters per master (`ChapterProgress.required_done`), stay as they are, and `required_chapters` is the same for every track.
  - Slot ids of a variant are new ids, unique within the master.
  - The `check` validates for each variant what it validates for a chapter: parity, line counts, note keys and lesson-only lengths.
- **Track title.** A master may give a per-track title in its front matter, used when every required chapter of the master is language-bound (for example `algo-java`).
- **The view and the client.**
  - `LessonView` carries every variant.
  - The client picks the chapter and the file variant for the player's track with the existing `pick_variant` rule: the player's track, else the neutral one, else the original with the existing notice.
  - Guests keep seeing the original (first) variant, as today. M4 decides how guests choose a track.
- **Visual:** no. The client reuses the existing file tab, command line and variant notice, with no new element and no new text. If the PR adds any visible element, the Designer reviews it and the task becomes visual.

- [ ] **Step 1: Failing tests.**
  - `file_variant_has_own_name_and_command`;
  - `variant_name_parity_pt_en`;
  - `chapter_variant_keeps_index`;
  - `chapter_variant_only_on_bound_core_chapters`;
  - `chapter_variant_slots_are_unique`;
  - `view_carries_variants`;
  - `pick_chapter_variant_for_track`;
  - `guest_sees_original_variant`;
  - `java_view_unchanged_for_c0_tree`, a golden test: the C0 tree's Java views are byte-identical apart from the format version.
- [ ] **Step 2: Implement.** Teaching comments go at the variant enum or struct (ch. 6), `Option` fallbacks (ch. 6, 13) and serde defaults that keep old files valid (ch. 10).
- [ ] **Step 3: Commit.** `feat(content): track variants of core files and bound chapters`

**Done when:**
- The tests pass, and `check content` passes on the real tree.
- The import on staging succeeds, and a Java player sees no change (QA compares 3 core masters before and after).
- The `.wasm` is within budget, and the PR states the size.
- Not visual, unless Step 2 added a visible element.

**Rust Book:** ch. 6, 8, 10, 13.

### Task 4: Track variants in the core, assessment and server side (Dev)

**Why:** the server serves every question of a chapter to every player, and the quiz format has one code copy per question, trap or incident. A Rust player would get Java code questions.

**Files:**
- `crates/content/src/quiz.rs`, `cross.rs`, `gaps.rs`, `bundle.rs` and `baseline.rs` (if the key gains a track).
- `crates/server/src/study.rs` and `ws.rs`, plus the review and boss draw where they pick questions.
- `crates/server/tests/`.
- `docs/content-format.md` (private half) and ADR 035 (completed).
- In `lambdaria-quiz`: `README.md` only. No content changes.

**Behavior:**
- **Same-id variants for neutral chapters.**
  - A question, trap or incident may carry per-track variants under the **same id**.
  - The neutral data is per variant (`answer` or `line`, `lang`, `tag`), and the text per language (`code`, `options`, `why`, `hint`, `log`, notes).
  - The option count may differ from the original's, but it must be equal in PT and EN.
  - Review receipts and progress keep pointing at the same id.
- **Bound chapters.** The questions of a language-bound chapter carry that chapter's track tag. A bound chapter's Rust variant has its own questions, with new ids tagged `rust`.
- **The server picks by track.** For an account, the track is the one chosen at first login (M2).
  - It asks a chapter's neutral questions plus, for each one with variants, the variant for the player's track (else the original).
  - In a bound chapter, it asks the questions of the variant shown (the player's track if it exists, else the original).
  - Reviews and boss phase 2 items follow the same rule.
  - Guests get the originals.
- **Checks per track.**
  - `check-quiz` runs the cross references, the full length limits and both gap checks **once per track that has variants**. The taught text is the neutral text plus that track's variants, with the original standing in where a track has no variant.
  - The baseline keys stay valid for Java. An entry with no track means `java`.
  - `stats --by-tag` counts variants by their tag.
- Answers still never leave the server (ADR 004). `shared` gains no answer field.

- [ ] **Step 1: Failing tests.**
  - `question_variant_keeps_id`;
  - `variant_option_count_parity_pt_en`;
  - `variant_answer_in_range`;
  - `bug_line_inside_variant_code`;
  - `gaps_are_checked_per_track`;
  - `length_is_checked_per_track`;
  - `rust_player_gets_rust_variant`;
  - `java_player_unchanged`;
  - `guest_gets_original`;
  - `bound_chapter_variant_has_own_questions`;
  - `review_uses_same_id_across_tracks`;
  - `no_answer_field_in_shared`.
- [ ] **Step 2: Implement.** Teaching comments go at the track pick (ch. 6, 13), `HashMap` by track (ch. 8) and the per-track loop in the checks (ch. 13).
- [ ] **Step 3: Commits.** `feat(content): per-track question, trap and incident variants` and `feat(server): study and review pick the player's track variant`

**Done when:**
- The tests pass, and the quiz `check` is green on `main` of both repositories with no content change.
- The staging import succeeds.
- QA plays one core chapter as a Java account and confirms nothing changed.
- ADR 035 is complete.
- Not visual.

**Rust Book:** ch. 6, 8, 9, 13.

### Tasks 5–43: Rust masters and bosses (Conteúdo)

**One island per PR (owner, 2026-12-13).** Each island is delivered as one task: all its masters and its boss in one PR pair (quiz PR first, then the public PR), validated by QA Conteúdo on both heads. The per-master and boss task numbers below stay as the island's checklist; a board row covers the whole island (title `[Conteúdo] <track> Tasks X–Y: island N <id>`). Core variants still go in batches of 3–5 masters.

The work goes island by island, in order: the island's masters in their `NN` order, then its boss. One task is one island (its masters and its boss) and one PR pair; the per-master steps below are its checklist, and its Done-when applies to every master in the PR.

**Procedure for every master task:**
- [ ] **Step 1:** Write `content/rust/<island>/<NN>-<master-id>/`:
  - `meta.toml`: `id`, `order`, `techniques`, `topic`, an `npc_look` from the existing look fields, chapters, files, `deps`, commands and `prerequisites`;
  - `pt.md` and `en.md`: the front matter (title, NPC name, `hello`, `after`, technique names and descriptions) and the chapters.

  Write the same master in `lambdaria-quiz/rust/<island>/<NN>-<master-id>/` (`meta.toml`, `pt.toml`, `en.toml`). PT and EN are written together, and neither is a translation afterthought.
- [ ] **Step 2: Shape**, in the Atlas sizes. These are the C0 averages per master: about 11.6 questions, 1.6 traps, 3.9 incidents and 3 techniques.
  - 4 required chapters plus 1 extra. Each chapter has an idea file, one or two examples with real outputs, and 2–3 questions.
  - 1–2 traps (`find the line`, with an optional `nature` of `practice` or `security`) and 3–4 incidents (a log plus a question).
  - 10–14 questions in all, with at least 2 `bug` and 2 `complete`, the rest `choice`. All are tagged `rust`.
  - Notes on the lines that teach the point. Side panels where a table or a flow explains better than prose.
  - "See it in Lambdaria": when the task names a file, the idea file of the relevant chapter points to it by path. It does not copy its code: the example is written for the lesson.
  - Rust Book references as "see Rust Book ch. N" in the idea text or a note.
- [ ] **Step 3:** Run, from both checkouts side by side:
  - `run-examples content --track rust --only rust/<island> --lang pt`, then `--lang en`;
  - `check content`;
  - `check-quiz` (no baseline writes);
  - `pair --n 10 --seed <PR number>`.
- [ ] **Step 4:** Open both PRs and link them. Paste the `pair` output and the `run-examples` summaries into the quiz PR body.
- [ ] **Step 5: Commits.** `feat(content): rust <master-id>` in each repository.

**Done when (every master task):**
- `ci`, `content.yml` and the quiz `check` (run against the public branch) are green.
- `check content` reports no length warning, and the PT/EN structure is equal.
- `check-quiz` reports no gap or length finding, with no baseline change.
- Every `output` was produced by `run-examples`. QA reruns one example from a clean checkout.
- QA approves both heads after the `pair` review and the originality spot-check.
- The pair is merged quiz first, then public, and `deploy-staging` is green.
- Not visual.

**Procedure for every boss task:**
- [ ] **Step 1:** Write `lambdaria-quiz/bosses/<boss-id>/`:
  - `meta.toml`: `island = "rust/<island>"`, `requires` (all the island's masters), 8 phase 1 attacks (formats `stack`, `log` and `ticket`, each one's right technique taught by a required master) and 4 phase 2 items (`choice`, `bug` or `complete`, tagged `rust`);
  - `pt.toml` and `en.toml`: the name, lines, attack texts and phase 2 texts.
- [ ] **Step 2:** Add the boss id to `content/rust/<island>/island.toml` `bosses`.
- [ ] **Step 3:** Run `check content`, `check-quiz` and `pair`.
- [ ] **Step 4: Commits.** `feat(content): rust boss <boss-id>` in each repository.

**Done when (every boss task):**
- Both CIs are green.
- The boss passes `check-quiz` (techniques taught, gap checks).
- On staging, QA beats the boss with an account that has done the island, and the next Rust island opens.
- The boss shows the generic figure. No Designer review: the figure already exists (the owner's M3 decision).
- For island 1, QA also confirms a guest can fight it.

**Rust Book:** listed per master. Boss tasks: none (content only).

#### Island 1 · `fundamentals`

**Task 5 · 01 `rust-cargo-first-program`**
- **Chapters:**
  1. a project with cargo (`cargo new`, layout, `Cargo.toml`, `fn main`, `println!`, `cargo run`);
  2. bindings (`let`, immutable by default, `mut`, shadowing, `const`);
  3. reading the compiler (error code, span, help, `rustc --explain`, `cargo check`), shown with a `cargo build` example;
  4. printing (`{}`, `{:?}`, named arguments, width and precision, `eprintln!` and stderr);
  5. extra: debug and release builds, and where the binary lands.
- **Traps:** a value changed without `mut`. **Incidents:** errors lost because they went to stdout; a debug binary deployed by mistake.
- **See it in:** the root `Cargo.toml`, `crates/server/src/main.rs`.
- **Rust Book:** ch. 1, 2, 3.

**Task 6 · 02 `rust-types-and-control-flow`**
- **Chapters:**
  1. scalars, inference and annotations, `usize`, `char`, `as` casts;
  2. overflow (a panic in debug, wrapping in release; `checked_`, `saturating_`, `wrapping_`);
  3. tuples and arrays, and an out-of-bounds index panics;
  4. expressions (blocks, `if` as an expression, `loop` with a value, `while`, `for` over ranges, labels);
  5. extra: functions, statements vs expressions, and the semicolon that turns a value into `()`.
- **Traps:** an `as` cast that truncates. **Incidents:** an overflow panic in a log; an out-of-bounds panic in a log.
- **See it in:** the tile math in `crates/shared/src/path.rs`.
- **Rust Book:** ch. 3.

**Task 7 · 03 `rust-structs-enums-match`**
- **Chapters:**
  1. structs, `impl`, methods and `new`;
  2. enums with data, and `Option<T>` instead of null;
  3. `match`: exhaustive, bindings, guards, `_`;
  4. `if let`, `let else`, `matches!`;
  5. extra: newtypes, and making invalid states unrepresentable.
- **Traps:** a `_` arm that swallows a new variant. **Incidents:** a state machine log that accepts an impossible state.
- **See it in:** `Track` and the newtype ids in `crates/shared/src/content.rs`; `ClientMsg` and `ServerMsg` in `crates/shared/src/protocol.rs`.
- **Rust Book:** ch. 5, 6, 19.

**Task 8 · 04 `rust-modules-and-crates`**
- **Chapters:**
  1. packages, binary and library crates;
  2. modules, files and paths (`crate::`, `super::`);
  3. privacy (`pub`, `pub(crate)`, private fields);
  4. `use`, `as`, `pub use`;
  5. extra: a crates.io dependency, semver requirements, docs.rs.
- **Traps:** a field made `pub` that breaks an invariant. **Incidents:** a build log with a private item used from outside.
- **See it in:** `crates/shared/src/lib.rs`; the three-crate split (ADR 001).
- **Rust Book:** ch. 7, 14.

**Task 9 · boss `rust-compiler-gate`.** It requires Tasks 5–8.

#### Island 2 · `ownership`

**Task 10 · 01 `rust-ownership-moves`**
- **Chapters:**
  1. stack and heap, `String` vs `&str`;
  2. moves on assignment and in calls, and use after move as a `cargo build` example;
  3. `Copy` vs `Clone`, and what a clone costs;
  4. `Drop` at scope end, and RAII for files and locks;
  5. extra: ownership through functions, structs and `Vec`.
- **Traps:** a `clone()` in a hot loop. **Incidents:** a CI log with a use after move; memory growth from cloned buffers.
- **See it in:** owned `String`s in `load_tree` (`crates/content/src/lesson.rs`).
- **Rust Book:** ch. 4.1.

**Task 11 · 02 `rust-borrowing`**
- **Chapters:**
  1. shared references;
  2. `&mut`: many readers or one writer;
  3. where a borrow ends (non-lexical lifetimes);
  4. slices (`&str`, `&[T]`);
  5. extra: the iterator invalidation that Rust prevents, and `split_at_mut`.
- **Traps:** a reference into a `Vec` held across a `push`. **Incidents:** a CI log with a mutable and a shared borrow at once.
- **See it in:** the functions that take `&` maps in `crates/shared/src/path.rs`.
- **Rust Book:** ch. 4.2, 4.3.

**Task 12 · 03 `rust-lifetimes`**
- **Chapters:**
  1. why a dangling reference cannot compile;
  2. `'a` in signatures: a relation, not a duration;
  3. the elision rules;
  4. structs that hold references, and when to own instead;
  5. extra: `'static`, and the `T: 'static` bound of `thread::spawn` and `tokio::spawn`.
- **Traps:** returning a reference to a local. **Incidents:** a refactor log stuck on lifetimes and solved by owning the data.
- **See it in:** the spawned tasks in `crates/server/src/rooms.rs`.
- **Rust Book:** ch. 10.3.

**Task 13 · 04 `rust-smart-pointers`**
- **Chapters:**
  1. `Box<T>` and recursive types;
  2. `Rc<T>` and counts;
  3. `RefCell<T>` and borrow rules at run time;
  4. `Weak<T>`, cycles and `Drop`;
  5. extra: `Arc`, `Cell`, and when `Rc<RefCell<T>>` signals a design problem.
- **Traps:** two `borrow_mut` alive at once. **Incidents:** a leak from an `Rc` cycle; a `BorrowMutError` panic log.
- **See it in:** the `Rc` lesson cache in `crates/client/src/content.rs`; the server's `Arc` catalog.
- **Rust Book:** ch. 15.

**Task 14 · boss `rust-borrow-warden`.** It requires Tasks 10–13.

#### Island 3 · `traits-collections`

**Task 15 · 01 `rust-vec-string-hashmap`**
- **Chapters:**
  1. `Vec`: `push`, capacity, `get` vs indexing;
  2. `String` as UTF-8 bytes: no indexing, `chars`, byte offsets;
  3. `HashMap`: `insert`, `get`, the `entry` API, owned keys;
  4. `BTreeMap`, `HashSet`, `BTreeSet`, and why `HashMap` order changes between runs;
  5. extra: `VecDeque`, and choosing a collection.
- **Traps:** slicing a string inside a multi-byte character. **Incidents:** output order that changes between runs.
- **See it in:** `BTreeMap` and `BTreeSet` in `crates/shared/src/progress.rs`.
- **Rust Book:** ch. 8.

**Task 16 · 02 `rust-generics-traits`**
- **Chapters:**
  1. generic functions and structs;
  2. defining and implementing traits, and default methods;
  3. bounds, `where`, `impl Trait`;
  4. `derive` (`Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`, `Ord`, `Default`) and the orphan rule;
  5. extra: associated types, and blanket impls.
- **Traps:** a manual `Hash` that disagrees with `Eq`. **Incidents:** a build log for a missing trait implementation.
- **See it in:** the `T: Serialize` helpers in `crates/shared/src/protocol.rs`.
- **Rust Book:** ch. 10.1, 10.2, 20.2.

**Task 17 · 03 `rust-iterators-closures`**
- **Chapters:**
  1. closures, captures, and `Fn`/`FnMut`/`FnOnce`;
  2. the `Iterator` trait and laziness;
  3. adapters and consumers;
  4. `collect` into `Vec`, `HashMap`, `String` and `Result<Vec<_>, _>`;
  5. extra: implementing `Iterator`, and iterators vs loops.
- **Traps:** a `map` with side effects that is never consumed. **Incidents:** errors silently dropped by a filter.
- **See it in:** the iterator chains in `crates/content/src/check.rs`; the `on_result` closure in `crates/content/src/run.rs`.
- **Rust Book:** ch. 13.

**Task 18 · 04 `rust-trait-objects`**
- **Chapters:**
  1. `dyn Trait`, `Box<dyn Trait>`, `&dyn Trait`;
  2. static vs dynamic dispatch;
  3. dyn compatibility;
  4. `From`/`Into`, `TryFrom`, `AsRef`;
  5. extra: `Display` vs `Debug`, operator traits, and `Deref` misused as inheritance.
- **Traps:** a `Deref` impl used as inheritance. **Incidents:** a build log for a trait that is not dyn compatible.
- **See it in:** `IdentityProvider` in `crates/server/src/auth/provider.rs`.
- **Rust Book:** ch. 10.2, 18, 20.2.

**Task 19 · boss `rust-orphan-impl`.** It requires Tasks 15–18.

#### Island 4 · `errors`

**Task 20 · 01 `rust-panic-vs-result`**
- **Chapters:**
  1. `panic!`, unwinding, the message and exit code 101;
  2. `Result<T, E>` and `match`;
  3. `unwrap` and `expect`, and where they belong;
  4. bugs panic, expected failures return `Result`, and `ExitCode`;
  5. extra: panics in threads, and why `catch_unwind` is not error handling.
- **Traps:** `unwrap` on user input. **Incidents:** a server log with a panic on a malformed request.
- **See it in:** `ExitCode` in `crates/content/src/main.rs`.
- **Rust Book:** ch. 9.1, 9.3.

**Task 21 · 02 `rust-question-mark-and-conversions`**
- **Chapters:**
  1. `?` on `Result`;
  2. `?` on `Option`, and not mixing the two;
  3. error conversion through `From`;
  4. `Box<dyn Error>` and `main` returning `Result`;
  5. extra: `map_err`, `ok_or`, `and_then`, `unwrap_or_else`.
- **Traps:** a `?` that loses the context. **Incidents:** an error log with a parse message and nothing else.
- **See it in:** `crates/content/src/error.rs`; the `?` chains in `crates/content/src/atlas/`.
- **Rust Book:** ch. 9.2.
- **Prerequisite:** Task 20.

**Task 22 · 03 `rust-error-types`**
- **Chapters:**
  1. an error enum with `Display` and `Error`;
  2. `source` chains and reporting;
  3. `thiserror` for libraries;
  4. `anyhow` with context for applications;
  5. extra: collecting many errors instead of stopping at the first, and errors at an HTTP boundary.
- **Traps:** an error message that leaks a secret (`nature = "security"`). **Incidents:** a log whose chain is cut at the top.
- **See it in:** `load_tree` collecting `Vec<ContentError>` (`crates/content/src/lesson.rs`, `error.rs`).
- **Rust Book:** ch. 9, 10.2.

**Task 23 · boss `rust-unwrap-phantom`.** It requires Tasks 20–22.

#### Island 5 · `concurrency`

**Delivery:** Tasks 24–25 shipped one master per PR. Tasks 26–28 (the rest of the island: masters 03, 04 and the boss) ship together as one PR pair, under the one-island-per-PR rule.

**Task 24 · 01 `rust-threads-send-sync`**
- **Chapters:**
  1. `thread::spawn`, `move` closures, `join`;
  2. scoped threads;
  3. `Arc<Mutex<T>>`, guards and poisoning;
  4. `Send` and `Sync`, and why `Rc` is not `Send` (a `cargo build` example);
  5. extra: deadlocks and lock order, `RwLock`, atomics.
- **Traps:** a guard held during slow work. **Incidents:** a deadlock log.
- **See it in:** `run_with_timeout` in `crates/content/src/run.rs`.
- **Rust Book:** ch. 16.1, 16.3, 16.4.

**Task 25 · 02 `rust-channels`**
- **Chapters:**
  1. `mpsc` with several producers;
  2. dropping senders ends the loop;
  3. bounded channels and backpressure;
  4. Tokio `mpsc` and `oneshot`, and one task that owns the state;
  5. extra: `broadcast` and `watch`.
- **Traps:** a cloned sender kept alive, so the receiver never ends. **Incidents:** memory growth behind an unbounded channel.
- **See it in:** rooms as tasks with a channel, `crates/server/src/room.rs` (ADR 010).
- **Rust Book:** ch. 16.2, 17.

**Task 26 · 03 `rust-async-await`**
- **Chapters:**
  1. lazy futures and `async fn`;
  2. a runtime, `#[tokio::main]` and `.await`;
  3. `join!`, `spawn`, `select!`;
  4. blocking in async: `thread::sleep` vs `tokio::time::sleep`, and `spawn_blocking`;
  5. extra: futures as state machines, and `Pin` at the level of ideas.
- **Traps:** a blocking sleep inside an `async fn`. **Incidents:** a latency log where one blocking call stalls every request.
- **See it in:** `#[tokio::main]` in `crates/server/src/main.rs`; `tokio::select!` in `crates/server/src/ws.rs`.
- **Rust Book:** ch. 17.
- **Prerequisite:** Task 25.

**Task 27 · 04 `rust-async-in-practice`**
- **Chapters:**
  1. shared state across tasks, `tokio::sync::Mutex` vs `std::sync::Mutex`;
  2. `Send` futures, and a `!Send` value held across `.await` (a `cargo build` example);
  3. `tokio::time::timeout`, and cancellation by dropping the future;
  4. graceful shutdown with `watch` or `broadcast`;
  5. extra: streams.
- **Traps:** a std guard held across `.await`. **Incidents:** a log of calls to a slow dependency piling up without a timeout.
- **See it in:** `crates/server/src/rooms.rs`, `crates/server/src/limit.rs`.
- **Rust Book:** ch. 16, 17.

**Task 28 · boss `rust-stalled-executor`.** It requires Tasks 24–27.

#### Island 6 · `backend`

**Delivery:** Tasks 29–33 ship together as one PR pair (one island per PR).

**Task 29 · 01 `rust-axum-routing`**
- **Chapters:**
  1. `Router` and handlers (called with `oneshot`);
  2. extractors (`Path`, `Query`, `Json`), their order and their rejections;
  3. `State` with `Arc`;
  4. `IntoResponse`, status codes, and turning an error into a response;
  5. extra: tower layers (timeout, body limit).
- **Traps:** an error handler that answers 200. **Incidents:** a 500 log caused by an `unwrap` in a handler.
- **See it in:** `crates/server/src/content/routes.rs`.
- **Rust Book:** ch. 17, 21 (the web server project, as an idea).
- **Prerequisite:** core `http-rest`.

**Task 30 · 02 `rust-serde-json`**
- **Chapters:**
  1. derive and `serde_json`;
  2. `rename_all`, `default`, `skip_serializing_if`, `deny_unknown_fields`;
  3. enum tagging styles;
  4. versioned envelopes and backward compatibility;
  5. extra: borrowed deserialization and `flatten`.
- **Traps:** a new required field that breaks old clients. **Incidents:** a log of a field the server silently ignored.
- **See it in:** the envelope in `crates/shared/src/protocol.rs` (ADR 002).
- **Rust Book:** ch. 6, 10.

**Task 31 · 03 `rust-sqlx-postgres`**
- **Chapters:**
  1. pool, `query`, `fetch_one` and `fetch_all`;
  2. binds (`$1`) and SQL injection;
  3. `query_as`, `FromRow`, `Option` for `NULL`;
  4. transactions: `begin`, `commit`, rollback on drop;
  5. extra: `sqlx::migrate!`, and compile-time checked macros with offline mode (explained in the idea file, not run).
- **Traps:** a query built with `format!` from input (`nature = "security"`). **Incidents:** a pool timeout log; a half-written change after an early return outside a transaction.
- **See it in:** `crates/server/src/db.rs`, `crates/server/migrations/` (ADR 022).
- **Rust Book:** ch. 9, 17.
- **Prerequisites:** core `relational-sql` and `transactions-acid`.

**Task 32 · 04 `rust-websocket-and-state`**
- **Chapters:**
  1. the WebSocket upgrade in Axum, and splitting the socket;
  2. one task per connection, and broadcasting to a room;
  3. `tracing`: spans, fields, levels, and no secrets in logs;
  4. limits per connection (message size, rate);
  5. extra: graceful shutdown that drains connections.
- **Traps:** logging a session cookie (`nature = "security"`). **Incidents:** a log where one slow client stalls a broadcast.
- **See it in:** `crates/server/src/ws.rs`, `room.rs`, `limit.rs`.
- **Rust Book:** ch. 16, 17.

**Task 33 · boss `rust-hung-handler`.** It requires Tasks 29–32.

#### Island 7 · `tooling`

**Delivery:** Tasks 34–38 ship together as one PR pair (one island per PR).

**Task 34 · 01 `rust-unit-and-integration-tests`**
- **Chapters:**
  1. `#[test]`, `assert!`, `assert_eq!`, the `cargo test` output (a `cargo test` example);
  2. `#[cfg(test)] mod tests` and private functions;
  3. `tests/`, the public API, and shared helpers;
  4. `should_panic(expected)`, tests that return `Result`, `#[ignore]`;
  5. extra: doc tests and test filters.
- **Traps:** a test with no assertion. **Incidents:** a CI log where ignored tests never run.
- **See it in:** `crates/content/tests/`; the `#[ignore]` tests in `crates/content/tests/it/run.rs`.
- **Rust Book:** ch. 11.

**Task 35 · 02 `rust-cargo-workspaces`**
- **Chapters:**
  1. dependencies, semver requirements and `Cargo.lock`;
  2. workspaces, members, the shared target and workspace dependencies;
  3. features: additive, defaults, optional dependencies;
  4. profiles;
  5. extra: `--locked` in CI, `cargo tree`, MSRV and `rust-toolchain.toml`.
- **Traps:** a feature that removes behavior. **Incidents:** a CI log broken by an unlocked build.
- **See it in:** the root `Cargo.toml` (`[profile.wasm-release]`), `rust-toolchain.toml` (ADR 001).
- **Rust Book:** ch. 14.

**Task 36 · 03 `rust-clippy-rustfmt-docs`**
- **Chapters:**
  1. rustfmt and `--check`;
  2. Clippy lints and levels, `-D warnings`, and `allow` with a reason (a `cargo clippy` example);
  3. rustdoc (`///`, `//!`, examples);
  4. a CI pipeline: fmt, clippy, test, build;
  5. extra: `#[must_use]`, and lint attributes in code.
- **Traps:** a blanket `allow`. **Incidents:** a CI log failing on a new Clippy lint after a toolchain update.
- **See it in:** `.github/workflows/ci.yml`.
- **Rust Book:** ch. 14, appendix D.

**Task 37 · 04 `rust-testing-async-and-db`**
- **Chapters:**
  1. `#[tokio::test]`;
  2. testing Axum handlers with `oneshot`;
  3. fakes through traits (a clock, a key source);
  4. a fresh database per test with `#[sqlx::test]`, explained alongside a runnable example that uses the runner's per-example database;
  5. extra: controlling time with Tokio's pause and advance, and the causes of flaky tests.
- **Traps:** a test that sleeps for real. **Incidents:** a flaky test log caused by shared database state.
- **See it in:** `crates/server/tests/`, `crates/server/src/clock.rs`, `KeySource` in `crates/server/src/receipt.rs`.
- **Rust Book:** ch. 10.2, 11, 17.
- **Prerequisites:** Tasks 29 and 31.

**Task 38 · boss `rust-flaky-suite`.** It requires Tasks 34–37.

#### Island 8 · `performance`

**Delivery:** Tasks 39–43 ship together as one PR pair (one island per PR).

**Task 39 · 01 `rust-zero-cost-and-memory-layout`**
- **Chapters:**
  1. monomorphization vs `dyn`;
  2. `size_of`, alignment, padding;
  3. niches (`Option<&T>`, `Option<Box<T>>`);
  4. allocations: `Vec` growth and `with_capacity`;
  5. extra: inlining, and the compile-time cost of generics.
- **Traps:** one large variant that bloats every enum value. **Incidents:** a memory log of repeated reallocations.
- **See it in:** the A* buffers in `crates/shared/src/path.rs`.
- **Rust Book:** ch. 10, 18, 20.3.

**Task 40 · 02 `rust-profiling-and-benchmarks`**
- **Chapters:**
  1. debug vs release;
  2. a micro benchmark with `Instant` and `black_box`, whose output prints no timings, only what is deterministic;
  3. profilers and flame graphs, explained in the idea file;
  4. counting allocations with a global allocator;
  5. extra: noise and statistics in benchmarks.
- **Traps:** a benchmark the optimizer deletes. **Incidents:** a latency log after a debug build went out.
- **See it in:** the profiles in the root `Cargo.toml`.
- **Rust Book:** ch. 14, 20.

**Task 41 · 03 `rust-unsafe-and-ffi`**
- **Chapters:**
  1. what `unsafe` allows;
  2. raw pointers, invariants and `SAFETY` comments;
  3. undefined behavior and Miri, explained;
  4. `extern "C"` calling the C library, behind a safe wrapper;
  5. extra: `unsafe` in dependencies, and `#![forbid(unsafe_code)]`.
- **Traps:** an `unsafe` read past the end of a slice. **Incidents:** a crash log from an FFI call.
- **See it in:** Lambdaria's crates have no `unsafe` at all (`git grep unsafe crates` prints nothing).
- **Rust Book:** ch. 20.1.

**Task 42 · 04 `rust-wasm-and-binary-size`**
- **Chapters:**
  1. targets and `wasm32-unknown-unknown`;
  2. wasm-bindgen and web-sys under Leptos, explained;
  3. size profiles (`opt-level = "z"`, LTO, `codegen-units`, `panic = "abort"`, `strip`);
  4. measuring the gzip size, and finding what is big;
  5. extra: compile times.
- Examples print sizes and settings natively. The wasm build commands are shown as `bash` blocks without an output.
- **Traps:** debug info shipped in a release. **Incidents:** a CI size report over budget.
- **See it in:** the root `Cargo.toml` `[profile.wasm-release]`; the "Report .wasm size" step of `.github/workflows/ci.yml` (ADR 008).
- **Rust Book:** ch. 14.

**Task 43 · boss `rust-hot-loop`.** It requires Tasks 39–42.

### Tasks 44–67 and 70–74: Rust variants of the core (Conteúdo)

These start after Tasks 3 and 4 are on `main`. One task is one batch of 3–5 masters of one core island, in the core's order, as one PR pair. Bound chapters come from `docs/content-tagging-c0.md`.

**Procedure (every batch):**
- [ ] **Step 1: Neutral chapters.**
  - For each Java code block of an `example` or `idea` file, add a `rust` variant in PT and EN, with its own file name, command and deps (Task 3), its real output, and notes on the same teaching lines.
  - The Rust program teaches the same point. It does not need the same line count as the Java one. PT and EN Rust copies have the same line count as each other.
  - Blocks in `sql`, `yaml`, `bash` and other non-track languages are shown to every track and get no variant.
- [ ] **Step 2: Language-bound chapters.** Write a Rust chapter variant (Task 3): own title, summary, idea, examples, notes and slots, about the Rust way of doing the same thing. Examples:
  - money with integer minor units or a decimal crate, instead of `BigDecimal`;
  - `sqlx` instead of JPA for the N+1 chapter;
  - Rust collections instead of Java's.
  
  Its questions are new ids tagged `rust` (Task 4).
- [ ] **Step 3: Quiz.**
  - Every question, trap and incident with Java code gets a same-id `rust` variant (Task 4), in PT and EN.
  - A question tagged `java` only because its code is SQL, YAML or shell, and which needs no Java to answer, is retagged `neutral` instead. The PR lists each retag with its reason.
- [ ] **Step 4:** Run `run-examples --track rust --only core/<island>` (PT and EN), `check content`, `check-quiz` (per track, no baseline writes) and `pair`.
- [ ] **Step 5: Commits.** `feat(content): core <island> <NN–NN> in Rust` in each repository.

**Done when (every batch):**
- All three CIs are green, and the per-track gap and length checks for `rust` pass with no baseline entry.
- QA plays one chapter of the batch on staging as a Rust account and as a Java account. The Rust account sees the Rust file names, code and questions. The Java account sees no change.
- QA reviews the `pair` sample.
- Not visual.
- If a batch's PR goes over about 30k words, the Tech Lead splits it before delegating.

| Task | Core island | Masters (NN) | Bound chapters to write in Rust | Notes |
|---|---|---|---|---|
| 44 | Networking + AI | networking 01–03, ai 01–02 | 2 (networking 02, 03) | first batch: the Tech Lead reviews it before the next starts |
| 45 | Algorithms | 01–04 | about 7 (`algo-java`, `algo-binary-search`, `algo-memory`) | |
| 46 | Algorithms | 05–08 | about 4 | |
| 47 | Algorithms | 09–12 | 0 | |
| 48 | Algorithms | 13–15 | about 4 (`algo-concurrent`) | |
| 49 | Algorithms | 16–17 | about 6 (`algo-rolling-hash`, `algo-collections`) | small in masters, heavy in bound chapters |
| 50 | Algorithms | 18–21 | 0 | |
| 51 | Algorithms | 22–25 | about 6 (`coding-bits`, `coding-practical-java`) | |
| 52 | Delivery | 01–05 | about 3 (`testing`, `containers-12-factor`) | |
| 53 | Delivery | 06–09 | 0 | |
| 54 | Data | 01–04 | about 6 (`transactions-acid`, `orm-jpa-n1`) | the Rust N+1 chapter uses sqlx |
| 55 | Data | 05–08 | about 1 | |
| 56 | HTTP & Security | 01–05 | 0 | |
| 57 | HTTP & Security | 06–10 | 1 (`cors-csp`) | |
| 58 | Scale & Observability | 01–03 | 2 | |
| 59 | Scale & Observability | 04–06 | 1 | |
| 60 | Architecture | 01–04 | 0 | |
| 61 | Architecture | 05–08 | 1 (`real-time`) | |
| 62 | Architecture | 09–11 | 0 | |
| 63 | Fintech | 01–04 | about 4 (`fin-money`) | |
| 64 | System Design | 01–04 | 0 | |
| 65 | System Design | 05–08 | 0 | |
| 66 | Career | 01–05 | 0 | |
| 67 | Career | 06–09 | 2 (`project-service`, `project-platform`) | |
| 70 | Networking + AI | networking 04, ai 03–05 | 0 | `BTreeMap` where the order is printed, since `HashMap` iterates in a random order; a `Vec` of pairs where the Java code relies on insertion order |
| 71 | Architecture | 14–17 | 0 | traits for the ports; Rust has no inheritance, so the substitution example uses two implementations of one trait |
| 72 | Architecture | 18–20 | 0 | a trait with one struct per type (the example teaches polymorphism, so no `match` on an enum); durable steps as closures |
| 73 | Data | 09–12 | 0 | `BTreeMap` for state and windows; a struct that derives `Hash` and `Eq` as the tenant key; `chunk_by` for the run lengths |
| 74 | Delivery + Scale & Observability | delivery 10, scale-observability 07–08 | 0 | hand-written doubles as small structs behind a trait, no mocking crate; `format!` has no thousands separator, so a short helper |

**Tasks 70–74** cover the core masters with Java code that no batch above lists, because the core grew after the table was written. They have the same masters as the last five batches of C2 to C5. They keep new numbers so that no existing task changes its number; they join the normal content queue after Task 67 and before the close (Task 69), with no extra front. On `main` on 2026-12-24 none of these 18 masters has a language-bound chapter or a Rust variant yet, and their Java examples use only the JDK, so no batch is expected to need a pin PR.

**No variant needed:** `http-security` 11–13, `architecture` 12–13, `career` 10–12 and `linux` 01–08 have no Java code and no question tagged `java` on `main` on 2026-12-24, so they get no variant.

The counts are read from the C0 tagging table; those of Tasks 70–74, from `main` on 2026-12-24. The Conteúdo bot confirms them at the start of each batch.

**Rust Book:** none (content only). The study note for these tasks points to Tasks 3 and 4.

### Task 68: Rust highlighter in the client IDE (Dev; visual: QA + Designer)

**Gate:** this task starts only after the owner decides the `.wasm` budget for it (open question 1). Until then, Rust code shows as plain text, which is the current behavior for unknown languages.

**Files:** `crates/client/src/ui/ide/highlight.rs` and its tests.

**Behavior:**
- `"rust"` (and `"rs"`) map to a Rust tokenizer with keywords, primitive types, lifetimes (`'a`), macros (`name!`), attributes (`#[...]`), strings (including raw strings), chars, numbers with suffixes, and line and block comments (nested).
- It uses the same token classes and colors as the Java tokenizer, so no new color is introduced.
- The tokenizer is written as data (keyword tables) shared with the existing ones where possible, so later tracks add little size.

- [ ] **Step 1: Failing tests.**
  - `rust_keywords`;
  - `rust_lifetime_is_not_a_char`;
  - `rust_macro_call`;
  - `rust_attribute`;
  - `rust_raw_string`;
  - `rust_nested_block_comment`;
  - `unknown_lang_stays_plain`.
- [ ] **Step 2:** Implement, then measure `gzip -9` of the release `.wasm` against the approved number.
- [ ] **Step 3: Commit.** `feat(client): Rust syntax highlighting in the IDE`

**Done when:**
- The tests pass, and the `.wasm` is within the owner's number.
- QA and the Designer approve the same head. The Designer compares screenshots of one Rust example and one Java example on staging with the M3 IDE reference.

**Rust Book:** ch. 6, 8, 13.

### Task 69: Close C1

**Gate:** every core batch (Tasks 44–67 and 70–74) is merged. A core master with Java code that joined the core since then and is in no batch gets one first.

**Files:**
- Create `docs/manual-tests/c1-rust-track.md`, the checklist below, rerun by QA whenever Rust content changes.
- Update `content/README.md` (tree), `CHANGELOG.md`, `AGENTS.md` (if the layout table names tracks) and `docs/adr/README.md`.
- Update `docs/superpowers/plans/2026-12-03-roadmap.md`: row 7 becomes "C1 · Rust: done", keeps the owner's track order (Kotlin next), and links the manual test.

**Staging checklist (QA, on the recorded SHA):**
- `/health` shows `"content":"ok"` with the new version.
- The catalog shows the Rust tab with 8 islands in PT and in EN. Island 1 is open and islands 2–8 are locked.
- **A guest**, in PT and in EN:
  - plays a `fundamentals` chapter with a trap, an incident and every question type;
  - keeps it after a reload;
  - fights `rust-compiler-gate` (generic figure).
- **An account on the Rust track:**
  - beats `rust-compiler-gate`, and `ownership` opens;
  - plays one chapter in `backend`, opened through the debug route or a seeded progress as the M3 checklist does;
  - opens a core master with a bound chapter (`fin-money`) and sees the Rust chapter variant, Rust file names and commands, and Rust questions;
  - gets a Rust variant in a spaced review.
- **An account on the Java track** sees the same core chapters exactly as before C1.
- The `.wasm` size is within the budget in force.
- The M3 checklist (core and Java) still passes.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances.
  - `stats --content content --quiz ../lambdaria-quiz` reports the Rust track (8 islands, 31 masters, 155 chapters or the reconciled number, 8 bosses) in PT and EN.
  - Every Rust `output` and every core `rust` variant is matched.
- [ ] **Step 2:** QA runs the checklist and records the SHA.
- [ ] **Step 3: Commit.** `docs: close C1 (Rust track)`

**Done when:**
- All CIs are green on `main`.
- The checklist passes on the recorded SHA.
- `deploy-staging` for the merge commit is green.
- The boss checks depend on the M3 battle screen (M3 Task 19) being on staging. If it is not there yet, Task 69 waits for it.

---

## Order and parallel work

At most two fronts run at once: **code** (Dev) and **content** (Conteúdo). QA reviews one PR (or one PR pair) at a time, oldest first, with one exception: Task 1 goes before any master.

| Step | Code front (Dev) | Content front (Conteúdo) |
|---|---|---|
| 1 | Task 1 (runner). It goes into the Dev's queue right after the M3 task in progress. | Task 2 (skeleton). It has no outputs, so it merges on its own. |
| 2 | Task 1 in review | Task 5, then Task 6, written and run locally with the Task 1 branch's runner (`cargo run -p lambdaria-content -- run-examples ...` from that branch). Both PR pairs stay **draft**, with `waits_on = Task 1`. |
| 3 | Task 1 merged. Then Task 3. | Tasks 5 and 6 rebase onto `main`, and CI reruns with the real runner. They go to QA one at a time. Then Tasks 7, 8, the boss (Task 9) and onward. |
| 4 | Task 3, then Task 4. Then other milestones' Dev work. | Islands 2–8 (Tasks 10–43), in order. |
| 5 | Task 68, only when the owner has decided its budget. | Tasks 44–67, then 70–74 (core variants). They need Tasks 3 and 4 on `main`, which the order above gives long before island 8 ends. |
| 6 | Task 69, after every core batch, with QA | — |

**Rules:**
- **No Rust master with an `output` merges before Task 1 is on `main`.** Before that, nothing would check those outputs.
- **While it waits, Conteúdo drafts at most 2 masters ahead.** If Task 1's review changes the command format, at most two masters need the change.
- **A boss merges only after all of its island's masters.** Until then, the next island stays locked, so islands open in order on staging.
- **A failed `deploy-staging` after a content merge comes first.** The author fixes it before anything else, and the Tech Lead tells the owner in the channel.
- **One open task per bot.** The board (`lambdaria_tasks`) has one row per task, with `owner = Dev` or `owner = Conteúdo`.

## Choices made where the spec is silent

Each choice is the simplest one and easy to undo. Each one is recorded in ADR 034 or 035, or in the content docs, where it applies.

1. **Every Rust master and boss id starts with `rust-`.** Several plain ids are taken, and the prefix avoids future clashes with other tracks.
2. **8 islands with 31 masters, 5 chapters each (4 + extra).** It fits the 3–4 masters of spec 7.2 and C0's average size. `errors` has 3 masters, because the topic fits in 3.
3. **Each boss has 8 attacks and 4 phase 2 items,** close to the Atlas average of 9 and 5. One boss per island, no middle bosses.
4. **All 8 islands go into `i18n.toml` in Task 2.** PT and EN are written together, so EN is mandatory from the start.
5. **Staging shows the Rust tab with empty islands while C1 runs.** Staging is pre-launch and allowlisted. Hiding tracks without masters would be a small Dev change, done only if the owner asks.
6. **PT code uses Portuguese identifiers in ASCII.** It is the C0 rule (one code copy per language), without accents.
7. **The toolchain is pinned separately for the examples** and bumped at most once per content milestone, in a dedicated PR. The repository's own toolchain stays `stable`.
8. **Crates come from one pin table plus a committed lock.** An example lists only crate names. Adding a crate is a Dev PR.
9. **The sqlx examples run on real PostgreSQL** (a free service container, as in `ci`), with a fresh database per example, because Lambdaria uses PostgreSQL and `$1` binds differ from SQLite's.
10. **Axum examples run in-process with `oneshot`.** No ports, so no flakiness.
11. **No benchmark framework.** Performance examples print only deterministic numbers (sizes, counts, allocations). Timing examples, if any, go into the varies list with a reason.
12. **Programs that fail to compile are real examples** (`cargo build` mode), so the ownership lessons can show the borrow checker's real messages.
13. **A core variant keeps its chapter index, and a question variant keeps its id.** Progress, receipts and reviews need no migration. Rust questions for a bound chapter get new ids.
14. **SQL, YAML and shell blocks are shown to every track.** A quiz question tagged `java` only for such code, with no Java needed to answer it, is retagged `neutral` rather than given a variant.
15. **Guests see the original (Java) variants in the core**, as today. How a guest chooses a track is M4's work (choosing and switching tracks).
16. **Merge order: the quiz PR first, then the public PR.** This changes C0's rule, because since M3 every public merge imports quiz `main` on staging.
17. **Conteúdo merges its own PR pairs** after QA approves both heads, under the owner's current autonomy rule.
18. **The Rust Book is cited as "see Rust Book ch. N"**, without quotes and without links that tie a lesson to a book version.

## Open questions for the owner

One at a time, each with the Tech Lead's recommendation.

1. **The `.wasm` budget for the Rust highlighter (Task 68).** The client is at the M3 budget (525,800 B gzip).
   - **Recommendation:** this is the same decision as the M3 budget question already with the owner (M3 Tasks 17–19). The Tech Lead recommends raising the client budget to **600,000 B gzip**, which covers M3's remaining screens and this highlighter (expected ≤ 10,000 B, written as keyword tables so the next tracks reuse the same code and cost less).
   - Until you decide, Rust code shows without colors, and nothing else waits on it.
2. **The six core masters that are mostly about Java:** `algo-java`, `algo-collections`, `algo-concurrent`, `coding-practical-java` (Algorithms), `orm-jpa-n1` (Data) and `fin-money` (Fintech). C0 left this to C1 (C0 open question 5).
   - **Decided by the Tech Lead on 2026-12-14 (owner's delegation for that night; the owner may change it):** keep `algo-java`, `algo-collections`, `algo-concurrent`, `coding-practical-java`, `orm-jpa-n1` and `fin-money` in the core. Each gets a Rust chapter variant and a Rust per-track title (for example "Rust for algorithms", "Money in Rust"). Boss requirements, the Atlas order and Java players' progress stay as they are.

---

**ADRs added in C1:**
- 034, per-language example runners (Task 1);
- 035, track variants in the core (Tasks 3 and 4).

**Owner actions:** the two questions above. No new accounts, secrets or spending. The PostgreSQL service in CI is free, and the Conteúdo bot uses the existing GitHub access to both repositories.
