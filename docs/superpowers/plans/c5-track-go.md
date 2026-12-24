# C5 · Go Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot and content tasks to the Conteúdo bot (the content author). The QA Lambdaria bot validates the code tasks (Task 1 and Task 66). The **QA Conteúdo** bot validates every content task (Task 2 onward, except Task 66, including the close). Only Task 66 (the Go highlighter in the IDE) is visual, so the Designer bot reviews only that one.

> **Status:** Approved by the Tech Lead on 2026-12-13. The owner delegated tracks C2–C9 to the Tech Lead (2026-12-13).

**Goal:** the Go track is playable on staging, in PT and EN. It has 8 islands (spec 7.2's minimum curriculum) with 31 masters and one boss per island. Every shown output comes from really running the code with a pinned Go toolchain and pinned modules. The core masters with Java code also get their Go variants: code blocks, language-bound chapters and the quiz questions that show code. A player on the Go track sees Go everywhere it exists, with syntax colors in the IDE.

**Architecture:**
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` gains a runner behind the ADR 034 `Runner` trait: `crates/content/src/run/go.rs`. It runs the Go toolchain pinned by the `toolchain` line of a committed `go.mod`, with pinned modules whose checksums are in the committed `go.sum` (Task 1). The Java, Rust, Kotlin, Python and JS/TS runners do not change.
  - **Nothing else in the format changes.** The track variants of core files, chapters, questions, traps and incidents already exist (ADR 035, C1 Tasks 3 and 4) and accept any language track, so `track = "go"` works today. `lesson.rs` already maps the `go` info string to `Track::Go` (`track_for_lang`), and `Track::Go` serializes as `"go"` (`crates/shared/src/content.rs`). C5 has no equivalent of C1 Tasks 3 and 4.
- **`server`:** no change. The study session, reviews and boss draws already pick the variant for the player's track (ADR 035).
- **`client`:** one small visual change, Task 66: a Go tokenizer in `crates/client/src/ui/ide/highlight.rs`. Today the IDE colors `java`, `kotlin`, `sql`, `bash`, `yaml`, `json` and `log`, and shows any other language as plain text. Go code is readable without it, so Task 66 never blocks content. The dock, catalog and world map already know `Track::Go` (`crates/client/src/ui/dock.rs`, `crates/client/src/render/worldmap.rs`, `crates/client/src/render/worldmap_outlines.rs`, which already plans 8 Go islands).
- **`content/go/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/go/` plus `bosses/go-*` (private):** the track, in the same format as `content/rust/` and `content/java/`.
- **No new service and no cost.** The Go examples run in a new job, `go-examples`, of the existing `content` workflow, in the public repository, where GitHub-hosted standard runners are free. The pgx examples use the same free PostgreSQL service container as `rust-examples`.

**Note on `tools/`.** The project rule for new tracks says the runner goes "in `tools/`". On `main`, the Java and Rust runners live in `crates/content/src/run/` (`java.rs`, `rust.rs`, ADR 034), and the Kotlin, Python and JS/TS runners of C2, C3 and C4 Task 1 go into the same folder. `tools/` holds only the Atlas export, the glossary script, a dev chat bot and the world-map bake. ADR 034 says "the next tracks add a file under `run/` and one line in `runners()`". Task 1 follows ADR 034 and the real code: the Go runner is `crates/content/src/run/go.rs` plus one line in `run::runners()`. Spec 7.1 still says "the content tools (`tools/`)"; that line predates ADR 034, and this plan does not change the spec. The same note is in the C2 and C3 plans.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 6.1 (Go: windmills and white beaches; no official logos or mascots, so no gopher);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, prerequisites from another track, guests on the first island);
- 7.1 (code variants per track, neutral and language-bound chapters, tags, real outputs);
- 7.2 (Go row: "new", own islands "goroutines, channels, interfaces, errors"; minimum curriculum; at least one boss);
- 7.3 (two repositories, CI rules, length limits, translation, the content pipeline writes the content, answers never reach the client);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three);
- 12.4 and ADR 037 (the client `.wasm` ceiling, for Task 66);
- 12.5 (the budget: US$ 5–10 a month);
- 13 (C1–C9 order: Rust, Kotlin, Python, JS/TS, **Go**, ...).

ADRs 003, 004, 013, 014, 015, 017, 029, 031, 033, 034, 035, 037 and 040.

**Roadmap:** row 7 of `docs/superpowers/plans/2026-12-03-roadmap.md` ("C1…C9 · One track per plan: Rust, Kotlin, Python, JS/TS, Go, ..."). This is the C5 plan named `c5-track-go.md`, as row 7 asks. How the Dev commits it and updates row 7 is in "Committing this plan" below.

**Owner decisions this plan applies:**
- **From C1 (2026-12-07), unchanged:**
  - content tasks go to the Conteúdo bot, and code and tooling tasks go to the Dev;
  - each content PR is paired with its `lambdaria-quiz` PR;
  - PT and EN are written together, in the same PR;
  - every output shown comes from really running the code;
  - the content is original: nothing copied from books, courses or the Go documentation text;
  - track order: Rust, Kotlin, Python, JS/TS, then **Go**, C#, C/C++, PHP and Swift (Swift moved to after v1, 2026-12-14);
  - bosses use the generic figure (M3, open question 6), so no Designer work for bosses.
- **New (2026-12-13):**
  - **One island per PR.** A track's masters and boss of one island ship as one task and one PR pair (quiz first); core variants stay in batches of 3–5 masters.
  - **Content tracks run in parallel. C5 Go is active now:** the owner opened it on 2026-12-13, and the five active tracks are C1 Rust, C2 Kotlin, C3 Python, C4 JS/TS and **C5 Go**. When one closes, the next in the order takes its place (C6 Ruby next). Another parallel track beyond the five active ones is the owner's decision.
  - **Runner before content.** A new track starts with the Dev task that adds its runner (Task 1 here), with its own CI job. The track's skeleton (Task 2) may go first; masters only after the runner is on `main`.
  - **QA Conteúdo validates every content PR** (both halves of each pair). QA Lambdaria keeps validating code (Tasks 1 and 66 here).
  - **Tracks C2–C9 are the Tech Lead's to decide.** Curriculum, versions, tools and runner choices in this plan are final; no owner review is pending. New spending, another parallel track beyond the five active ones, and anything in C1 stay with the owner.
- **Autonomy (2026-12-03), unchanged:** the author bot merges after the right QA approves the current heads and CI is green.
- **Lean review (2026-12-07), unchanged:** a small client-only fix may merge on green CI without QA; it still goes to the Designer if it changes the look (applies to Task 66 only if it fits).

## Committing this plan

The Tech Lead does not commit. The Dev commits this file in a **docs-only PR** (no code, no content), as with the C2 and C3 plans:
- [ ] Copy this file to `docs/superpowers/plans/c5-track-go.md`, unchanged except for relative links.
- [ ] In `docs/superpowers/plans/2026-12-03-roadmap.md`, row 7:
  - the "Plan" column gains `C5: [`c5-track-go.md`](c5-track-go.md)` after the C4 link (or after the C3 link if the C4 plan is not on `main` yet; the second PR to merge rebases and keeps both links);
  - the "Status" column gains "C5: active (approved by the Tech Lead on 2026-12-13; skeleton now, islands once the Go runner is on `main`)". The row's summary of parallel work reads "C1–C5 active (Rust, Kotlin, Python, JS/TS, Go); C6 Ruby next when a slot frees", and the "to write" range shrinks to the tracks still without a plan.
  - Nothing else in the row or the roadmap changes.
- [ ] Commit: `docs(plans): the C5 Go track plan`, with the project trailer. The PR goes through the normal review path for docs; it touches no content and no code, so the CI path filter runs no examples job for it.

## Global Constraints

- **Carried over from M0–M4, C0, C1, C2 and C3:**
  - English in the repository, except translations (`pt.md`, `pt.toml`, the PT island and track files);
  - teaching comments `// Book ch. N (topic): ...` in the Rust code of `crates/` (Tasks 1 and 66 are Rust code: the Rust Book applies there, not the Go docs);
  - no hardcoded visible text;
  - no secrets or personal data;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments, and no "Generated with…" lines or session links.
- **Licenses (spec 12.6):** lessons in `content/go/` are CC BY-SA 4.0 (the existing `content/LICENSE`). Code in `crates/` is MIT OR Apache-2.0. Modules in the Go pin table are examples-only tools, never Lambdaria dependencies and never shipped (choice 9 and decision 6). Every module in `go.sum` must carry a permissive license (MIT, BSD, ISC, Apache-2.0); anything else is rejected.
- **The split between the repositories is absolute (ADR 004, spec 7.3).**
  - No question, option, answer, bug line, `why`, hint, trap code, incident log or boss attack goes into `content/`, into the client, or into this plan.
  - This plan names traps and incidents by **topic only**.
  - Test fixtures stay synthetic.
- **Done means, for the code tasks (Tasks 1 and 66):**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci` pass;
  - `content.yml` passes with every job green (`java-examples`, `rust-examples`, and `kotlin-examples`, `python-examples` and `js-ts-examples` once their Task 1 is merged, and `go-examples`);
  - every PR states the `.wasm` size (ADR 037). Task 1 changes no client code, so the size is unchanged; Task 66 states its growth.
- **Done means, for content tasks:**
  - `ci` passes (`lambdaria-content check content`);
  - `content.yml` passes (real outputs, PT and EN). With the CI path filter, a PR that only touches `content/go/` runs `content check`, `check-quiz` and `go-examples` only; a core batch runs every examples job, which is correct, because core files carry every track's variants;
  - the quiz `check` passes (cross references, full lengths, gaps), run against the public branch.
- **No baseline growth.** New content adds no entry to `checks/gaps-baseline.toml` or `checks/length-baseline.toml`, for Go or any other track. A finding is fixed in the text, by teaching the term or declaring a prerequisite (ADR 017).
- **Atlas sizes.** A chapter is at most 550 words and the extra at most 800, lesson and questions counted together. A note is at most 30 words. Every limit holds in PT and in EN.
- **Code in lessons:**
  - **The Go toolchain pinned in Task 1** (Go 1.27, exact patch in the `toolchain` line of `go.mod`), and only modules from Task 1's pin table plus the standard library.
  - **Each language has its own copy** (C0 decision 1).
    - PT code uses Portuguese identifiers, strings and comments, in ASCII (no accents). Go allows Unicode letters in identifiers, but ASCII keeps file names, compiler messages and greps portable.
    - **Exported names stay capitalized in PT**, because capitalization is Go's visibility rule: `type Pedido struct`, `func CalcularTotal`, `Pedido.Itens`; unexported ones start in lowercase (`calcularDesconto`). Package names are short, lowercase, one word, ASCII (`package pedido`), never `util` or `common` in either language.
    - EN code uses English ones.
    - Both copies have the same line count, line for line.
    - Each output is produced by running its own copy.
  - **File names.** `snake_case.go`, lowercase. Test files end in `_test.go` in both languages (`preco_test.go`, `price_test.go`). **No file name may end in a GOOS or GOARCH suffix** (`_linux.go`, `_windows.go`, `_amd64.go`, `_js.go`, `_wasm.go` and the rest), because the Go build treats them as build constraints and the file would vanish on other machines; Portuguese words ending in `_js`, `_arm` or `_386` included. PT and EN names differ like the Rust stems do.
  - **One file per example.** A runnable example is one file: `package main` with `func main()` for run mode, or one `_test.go` file that holds both the code under test and its tests for the test modes (Go allows non-test code in a test file). Multi-package layouts (`internal/`, `cmd/`) are shown as a `text` tree and code blocks without an `output`.
  - **`gofmt`-clean.** Every Go block is formatted as `gofmt` would format it (tabs for indentation). Task 1's runner checks it and fails the example otherwise (choice 21).
  - **Deterministic programs only:**
    - map iteration order is randomized on purpose: **a `for range` over a map never feeds output unsorted**; sort the keys (`slices.Sorted(maps.Keys(m))`). `fmt.Println(m)` is fine, because `fmt` prints maps with sorted keys;
    - no goroutine interleaving in the output: wait first (`sync.WaitGroup`, channels, `errgroup`), then print in a fixed order. A `select` with several ready cases picks one at random, so an example never prints which one won unless only one can be ready;
    - a wall-clock timeout in an example has a margin of at least 20 times (for example `context.WithTimeout(ctx, 50*time.Millisecond)` around a 2 s wait), so its outcome never depends on machine speed. Tests prefer `testing/synctest`'s fake clock or an injected clock;
    - no `time.Now()` in output, no measured durations, no `%p` or printed pointers, no `runtime.NumCPU()` or `GOMAXPROCS` values, no `math/rand` without a fixed seed (`rand.New(rand.NewPCG(1, 2))`);
    - no network beyond loopback (`httptest`) and the local PostgreSQL service;
    - no files outside the run's working directory (`t.TempDir()` in tests, `os.MkdirTemp` in programs, never printed).
  - An output that truly cannot be the same on every machine goes into `crates/content/data/run-examples-varies.toml` with `track = "go"` and its reason, as ADR 017 allows. QA Conteúdo rejects any other entry.
  - **Servers are exercised in-process.** `net/http` examples use `httptest.NewRecorder` or `httptest.NewServer` (loopback only) and end on their own; WebSocket examples dial an `httptest.NewServer`. `ListenAndServe` on a real port is shown without an output.
  - **Programs that fail on purpose are shown on purpose.** A compile error, a `go vet` finding, a panic with its stack, a deadlock or a race report is the real output of the pinned toolchain (Task 1's modes).
  - **The `go` command's module operations are never run by examples.** `go mod init`, `go get`, `go mod tidy`, `go install` and `go work` commands are shown as `bash` blocks without an output, and `go.mod` files as `text` blocks without an output (`gomod` is not an info string the format knows). What they do is taught in the idea file, as C3 does for uv and pip.
- **Ids.**
  - Master, technique, island and boss ids are English kebab-case and unique across the whole tree (both repositories). `check content` requires an island id equal to its folder name and unique across all tracks (`docs/content-format.md`).
  - **The track id is `go`.** It is the id `Track::Go` already serializes to (`crates/shared/src/content.rs`, `crates/shared/src/account.rs`); `content/` and `content/i18n.toml` have no Go track yet (checked 2026-12-13).
  - **Every Go island id starts with `go-`** (`go-fundamentals`, `go-errors`, ...), because plain ids such as `fundamentals`, `errors`, `concurrency` and `backend` are already Rust island ids. Island refs are `go/go-<name>` (choice 3).
  - **Every Go master and boss id starts with `go-`.**
  - **Taken plain names** a Go master must not use: `testing`, `advanced-testing`, `concurrency`, `exceptions`, `collections-and-generics`, `lambdas-and-streams`, `object-orientation`, `types-and-memory`, `algo-collections`, `algo-concurrent`, `algo-recursion`, `algo-hash`, `migrations` and `real-time`.
  - **No taken `go-` id.** Nothing in `content/`, `lambdaria-quiz/` (masters, islands, bosses) or `crates/` uses a `go-` id on `main` today (checked 2026-12-13: content tracks `core`, `java`, `rust`; 21 bosses, none with `go-`). The C2, C3 and C4 plans use the `kotlin-`, `python-` and `js-`/`ts-` prefixes, so no planned id clashes either.
  - **Taken technique ids** close to Go topics: `lru-cache`, `bounded-cache`, `bounded-queue`, `injectable-clock`, `try-with-resources`, `cancel-on-timeout`, `lazy-stream`, `blocking-retry`, `dynamic-dispatch`, `newtype-for-look-alike-values`, `field-with-default`, `match-without-catch-all` and `idempotency-key`, plus the Kotlin, Python and JS/TS ones planned in C2–C4. Go technique ids are chosen in each master's checklist item; `check content` rejects a duplicate, and the author picks a distinct id (technique ids do not need the prefix, as in C1–C3).
  - Ids are never renamed once merged (ADR 029).
- **Tags.** Every question of a Go track master is tagged `go` and has `lang = "go"` when it shows Go code.
- **Two repositories per content task.**
  - One PR in each, linked in both bodies.
  - **QA Conteúdo** validates both halves. Its verdict names both head SHAs.
  - **Merge order:** the **quiz PR first**, then the public PR right away, after QA Conteúdo approves both current heads and every CI is green.
    - Since M3, every public merge deploys to staging and imports `content/` together with quiz `main` (`docs/deploy.md`, "The import step").
    - A public half merged before its quiz half fails that import, and the deploy stops.
  - While the public PR is open, the quiz PR's CI runs through `workflow_dispatch` with `lambdaria_ref` set to the public branch.
  - After both merges, re-run the quiz `check` on `main`.
  - The Tech Lead checks `deploy-staging` for the public merge commit.
- **Merges** follow the owner's autonomy rule.
  - The Dev merges Tasks 1 and 66 after QA Lambdaria (and, for Task 66, the Designer) approve the current head.
  - Conteúdo merges each content pair after QA Conteúdo approves both current heads.
  - A merged SHA must equal the approved head; a push after the approval needs a new verdict.
- **Dependencies (spec 16).**
  - Each new dependency of a crate in `crates/` is justified in its PR. Task 1 needs none beyond what `crates/content` has, unless the Dev justifies one.
  - The modules in Task 1's pin table are not dependencies of Lambdaria. They exist only for the lesson examples, like the Rust examples' crates.
- **The Go docs are cited, not copied.** Lessons cite pages as "see the Go docs, \"Effective Go\"" (PT: "veja a documentação do Go, \"Effective Go\""), by page title, without quotes from the page and without version-bound links. The spec is cited by section ("the Go spec, \"Type assertions\""), Go blog posts by title, and package docs by import path ("pkg.go.dev, `context`"). pgx, coder/websocket and `golang.org/x/sync` are cited by their own package docs the same way.

## Review Focus

1. **Answer leakage.** `check content` rejects assessment keys. QA Conteúdo greps every content PR's public diff for the quiz PR's `why` and `hint` strings. Nothing assessing appears in `content/`.
2. **Real outputs.** Every `output` block in `content/go/**`, and every `go` block of the core, is matched by `run-examples` on the pinned toolchain. QA Conteúdo reruns one master locally from a clean checkout. Panic stacks are kept short: an example panics close to `main`, so the stack shows two or three frames.
3. **Fairness.**
   - The gap checks pass with no new baseline entry, in the `go` pass of `check-quiz` too (ADR 035 runs it once per track).
   - Every boss's right techniques are taught by its required masters (`check-quiz`).
   - Prerequisites from the core are declared where a chapter builds on them.
4. **PT/EN parity.** Same chapters, files, slots, line counts, note lines, question ids, option counts and answers. QA Conteúdo reviews the 10-question `pair` sample of each PR for meaning and difficulty.
5. **Originality.**
   - QA Conteúdo spot-checks 3 paragraphs per master with a web search for exact phrases, and rejects any copied passage.
   - Code examples are written for the lesson, not copied from go.dev, the Tour of Go, Go by Example, "The Go Programming Language" or library READMEs.
   - The Atlas has no Go master to convert (choice 13).
6. **Not a transliteration.** A Go example or variant is idiomatic Go (errors as values with `if err != nil`, small interfaces defined by the consumer, composition through embedding, zero values that work, `defer` for cleanup, the standard library first), not Java with Go syntax: no getter/setter pairs, no `IFoo` interfaces declared next to their only implementation, no class-like hierarchies, no `panic` for expected errors, no `interface{}` where a type or a type parameter fits. QA Conteúdo rejects a Go block that a reviewer could turn back into the Java original line by line, unless the lesson's point is the comparison itself.
7. **Vetted where it teaches.** From island 2 on, examples pass `go vet` (the runner checks it, choice 21), except the examples whose point is a `go vet` finding, which use vet mode on purpose.
8. **Track variants of the core.**
   - A Java, a Rust, a Kotlin, a Python and a JS/TS player see exactly what they saw before.
   - A Go player sees the Go variant where it exists, and the original with the existing notice where it does not.
   - Progress, review and question ids are unchanged.

## Curriculum

Eight islands, one per topic of spec 7.2's minimum curriculum, in its order. Spec 7.2's own Go islands ("goroutines, channels, interfaces, errors") are all covered: interfaces in island 2, errors in island 4, goroutines and channels in island 5.
- Each master has 5 chapters: 4 required plus 1 extra. A master may have 4 (3 + extra) when the topic is small.
- Each master teaches 3 techniques. The table under each boss lists their **names**; the ids are chosen in the master's task.
- `topic` in each master's `meta.toml` is the island's curriculum topic (the plain core topic ids, unchanged).

| Order | Island id | EN name | PT name | `topic` | Masters | Boss |
|---|---|---|---|---|---|---|
| 1 | `go-fundamentals` | Fundamentals | Fundamentos | `fundamentals` | 4 | `go-shadow-declarer` |
| 2 | `go-types-and-memory` | Values, Pointers & Interfaces | Valores, Ponteiros e Interfaces | `types-memory` | 4 | `go-nil-interface` |
| 3 | `go-collections-and-generics` | Slices, Maps & Generics | Slices, Maps e Genéricos | `collections-generics` | 4 | `go-aliased-slice` |
| 4 | `go-errors` | Errors, Defer & Panic | Erros, Defer e Panic | `errors` | 3 | `go-ignored-error` |
| 5 | `go-concurrency` | Goroutines, Channels & Context | Goroutines, Channels e Context | `concurrency` | 4 | `go-leaked-goroutine` |
| 6 | `go-backend` | Backend: net/http, JSON & PostgreSQL | Backend: net/http, JSON e PostgreSQL | `backend` | 4 | `go-timeoutless-server` |
| 7 | `go-testing-and-tooling` | Modules, Testing & Tooling | Módulos, Testes e Ferramentas | `testing-tooling` | 4 | `go-sleepy-test` |
| 8 | `go-runtime` | Runtime, GC & Performance | Runtime, GC e Desempenho | `runtime-performance` | 4 | `go-heap-escapee` |

**How the Go topics map onto the 8 islands.**
- **Interfaces** (spec 7.2) are Go's types-and-memory lesson together with value semantics and pointers: island 2 teaches what a value is, when it is copied, what a pointer shares, and how an interface value holds a type and a pointer (which is where the nil-interface trap comes from).
- **Strings, bytes and runes** join island 2 too, because a Go string is an immutable byte slice in memory, not a list of characters.
- **Slices and maps** open island 3, with the slice header and `append` aliasing, then closures, generics (with Go 1.27's generic methods) and range-over-func iterators; the same shape as C1's "Collections, Generics & Traits".
- **Errors** (spec 7.2) get 3 masters, as in C1–C3, and come before concurrency, so `errors.Join` and wrapping are known before `errgroup`.
- **Goroutines and channels** (spec 7.2) fill island 5 with `sync`, `context` and `errgroup`.
- **Backend** uses only the standard library's `net/http` and `encoding/json`, plus pgx and coder/websocket (decision 1).
- **Tooling and testing** become island 7 (modules, toolchains, `go test`, fuzzing, `go vet`); **runtime and performance** become island 8 (scheduler, escape analysis, the GC, pprof and benchmarks as deterministic facts).

The PT names are proposals. Conteúdo adds them to `content/GLOSSARY.md` in Task 2 and may refine them there.

### 1 · `go-fundamentals` (always open; guests can play it)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `go-first-program` | From `go run` to a running program | `package main`, `func main`, `go run`, `fmt.Println` and `Printf` verbs, compile errors as the first teacher (unused variables and imports), `gofmt`, `os.Exit` codes, stderr. |
| 02 | `go-types-and-control-flow` | Types, zero values and control flow | Basic types, zero values, `var` vs `:=`, constants and `iota`, untyped constants, fixed-size integers that wrap, explicit conversions, `if` with a short statement, `for` in its forms, `range` over integers, `switch` without fallthrough. |
| 03 | `go-functions-and-multiple-returns` | Functions and multiple returns | Multiple return values, the `value, ok` idiom, named results, variadic functions, functions as values (first look), `:=` shadowing in an inner scope, the blank identifier. |
| 04 | `go-packages-and-modules` | Packages, modules and visibility | One folder one package, exported vs unexported by capital letter, `import` paths, `go.mod` and the module path, `init` and its order, `internal/`, why import cycles do not compile. |

**Boss `go-shadow-declarer`, "The Shadow Declarer".** Techniques in play:
- Read the compiler error, then the line;
- Errors go to stderr, with a non-zero exit code;
- `%v` for values, `%q` and `%T` when debugging;
- Zero values instead of constructors;
- Explicit conversions between number types;
- Watch fixed-size integers wrap;
- `iota` for related constants;
- The `value, ok` idiom for lookups;
- `=` to update, `:=` only to declare;
- Return early, keep the happy path left;
- Capital letter means exported;
- `internal/` for code no other module may import.

### 2 · `go-types-and-memory`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `go-values-and-pointers` | Values, copies and pointers | Everything is passed by value, arrays copy, pointers share, `&` and `*`, `new` and `new(expr)` (Go 1.26), nil pointer dereference panics, when to use a pointer, stack and heap as a first look. |
| 02 | `go-structs-and-methods` | Structs, methods and embedding | Struct literals (field selectors as keys, Go 1.27), comparable structs, methods, value vs pointer receivers and method sets, embedding as composition, promoted methods, struct tags as a first look, constructor functions. |
| 03 | `go-interfaces` | Interfaces | Implicit satisfaction, small interfaces (`io.Reader`, `fmt.Stringer`), "accept interfaces, return structs", interface values as (type, value), type assertions and type switches, `any`, the nil-pointer-in-an-interface trap, compile-time checks (`var _ I = (*T)(nil)`). |
| 04 | `go-strings-bytes-and-runes` | Strings, bytes and runes | Strings are immutable bytes, UTF-8, `len` counts bytes, `range` yields runes, `[]byte` vs `string` conversions and copies, `strings.Builder`, `strings` and `bytes` helpers (`Cut`, `CutLast` in Go 1.27), `unicode/utf8`. |

**Boss `go-nil-interface`, "The Nil Interface".** Techniques in play:
- Pass a pointer to let a function change the value;
- Copy a struct to keep the caller's value safe;
- Check for nil before dereferencing;
- Pointer receivers for methods that mutate;
- Do not mix value and pointer receivers;
- Embed to compose, not to inherit;
- Keep interfaces small;
- Define the interface where it is used;
- A typed nil is not a nil interface;
- A checked type assertion with `, ok`;
- `range` over a string for runes;
- `strings.Builder` to build strings.

### 3 · `go-collections-and-generics`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `go-slices-and-maps` | Slices and maps | Slice header (pointer, length, capacity), `append` and reallocation, aliasing through a shared backing array, full slice expressions, `copy`, `slices` and `maps` packages, map iteration order is random, nil maps panic on write, comparable keys, `clear`. |
| 02 | `go-closures-and-function-values` | Closures and function values | Function types, anonymous functions, closures capturing variables, per-iteration loop variables (Go 1.22), functional options, `sort.Slice` vs `slices.SortFunc` with `cmp.Compare`, method values. |
| 03 | `go-generics` | Generics | Type parameters, constraints as interfaces, `~` for underlying types, `comparable`, `cmp.Ordered`, type inference, generic types, generic methods (Go 1.27), self-referential constraints (Go 1.26), when not to use generics. |
| 04 | `go-iterators` | Iterators with range over func | `iter.Seq` and `iter.Seq2`, `range` over a function (Go 1.23), `yield` and early `break`, `slices.Collect`, `slices.Sorted(maps.Keys(m))`, pull iterators (`iter.Pull`) and their `stop`, iterators over a custom collection. |

**Boss `go-aliased-slice`, "The Aliased Slice".** Techniques in play:
- Preallocate with `make` and a capacity;
- Assign the result of `append`;
- Copy before handing out a sub-slice;
- Never trust map iteration order;
- Initialize a map before writing to it;
- `slices` and `maps` instead of hand-written loops;
- Functional options for optional settings;
- A closure captures the variable, not the value;
- A constraint as small as the code needs;
- Generics for containers, interfaces for behavior;
- Stop yielding when `yield` returns false;
- Always call `stop` on a pull iterator.

### 4 · `go-errors`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `go-errors-as-values` | Errors are values | The `error` interface, `if err != nil`, `errors.New` and `fmt.Errorf`, returning the zero value with the error, sentinel errors, handling an error once (log or return, not both), the cost of ignoring `err`. |
| 02 | `go-wrapping-and-inspecting-errors` | Wrapping and inspecting errors | `%w` and the error chain, `errors.Is`, `errors.As` and `errors.AsType` (Go 1.26), custom error types, `errors.Join`, the typed-nil error trap, the `%w` on `*E` vet check (Go 1.27), what to put in an error message. |
| 03 | `go-defer-panic-recover` | Defer, panic and recover | `defer` order and argument evaluation, closing with `defer` and checking `Close`'s error, `defer` in a loop, `panic` for bugs, `recover` in a deferred function, panics across goroutines, `log/slog` for errors with context. |

**Boss `go-ignored-error`, "The Ignored Error".** Techniques in play:
- Check every returned error;
- Return the zero value with an error;
- Handle an error once;
- Wrap with `%w` and context;
- `errors.Is` for sentinels, `errors.As` for types;
- Return a nil `error`, never a typed nil;
- `errors.Join` for many failures;
- `defer` right after acquiring;
- Check the error of `Close` on writes;
- `panic` only for bugs.

### 5 · `go-concurrency`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `go-goroutines-and-sync` | Goroutines and sync | `go f()`, `main` does not wait, `sync.WaitGroup` and `WaitGroup.Go` (Go 1.25), data races and the race detector, `sync.Mutex` and `RWMutex`, `sync/atomic` types, `sync.Once` and `OnceValue`, the memory model as an idea. |
| 02 | `go-channels-and-select` | Channels and select | Unbuffered vs buffered, send and receive block, `close` and `range`, the `v, ok` receive, nil channels, directional channel types, `select` and `default`, the "all goroutines are asleep" deadlock, timers as channels (synchronous since Go 1.23, always in Go 1.27). |
| 03 | `go-context-and-cancellation` | Context, cancellation and leaks | `context.Context` as the first parameter, `WithCancel`, `WithTimeout`, `WithCancelCause`, `AfterFunc`, `ctx.Done()` in `select`, goroutine leaks, the `goroutineleak` profile (Go 1.27), values in a context and their limits. |
| 04 | `go-concurrency-patterns` | Concurrency patterns | Worker pools, pipelines and fan-out/fan-in, `errgroup` with `WithContext` and `SetLimit`, semaphores (buffered channel), bounded queues and backpressure, graceful shutdown of workers. |

**Boss `go-leaked-goroutine`, "The Leaked Goroutine".** Techniques in play:
- Wait for every goroutine you start;
- Run tests with `-race`;
- A mutex guards the data, not the code;
- Only the sender closes a channel;
- `select` with `ctx.Done()` in every loop;
- A buffered channel is not a queue you can forget;
- Pass `context.Context` first;
- Always call `cancel`;
- A timeout on every remote call;
- `errgroup` for goroutines that can fail;
- Bound concurrency with `SetLimit`;
- Know how each goroutine ends.

### 6 · `go-backend`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `go-net-http-servers` | HTTP servers with net/http | `http.Handler` and `HandlerFunc`, `ServeMux` patterns with methods and wildcards (Go 1.22), `r.PathValue`, status codes, middleware as a function that wraps a handler, `httptest.NewRecorder`, server timeouts (`ReadHeaderTimeout`, `WriteTimeout`), `MaxBytesReader`. |
| 02 | `go-json-encoding` | JSON with encoding/json | `Marshal`/`Unmarshal`, struct tags, `omitempty` vs `omitzero`, `Decoder` with `DisallowUnknownFields`, numbers and `json.Number`, custom `MarshalJSON`, `encoding/json` backed by `json/v2` in Go 1.27 and the new `encoding/json/v2` package, validating input after decoding. |
| 03 | `go-postgres-with-pgx` | PostgreSQL with pgx | `pgxpool` from `DATABASE_URL`, placeholders (`$1`) vs `fmt.Sprintf` SQL, `QueryRow`/`Scan`, `pgx.CollectRows`, `pgx.ErrNoRows`, transactions with `BeginFunc` and rollback, context deadlines on queries, N+1 vs `= ANY($1)`, `database/sql` as the alternative. |
| 04 | `go-websockets-and-shutdown` | WebSockets and graceful shutdown | `github.com/coder/websocket` accept and dial (tested with `httptest.NewServer`), a room with a broadcast and a slow-client policy, removing a connection on close, read limits, `http.Server.Shutdown` with a context, `signal.NotifyContext`. |

**Boss `go-timeoutless-server`, "The Timeoutless Server".** Techniques in play:
- Method and path in the route pattern;
- Test handlers with `httptest`;
- Middleware wraps a handler;
- Timeouts on every `http.Server`;
- Limit the request body;
- Reject unknown JSON fields;
- `omitzero` for optional fields;
- Placeholders, never formatted SQL;
- One transaction per use case;
- A context deadline on every query;
- Drop slow clients from a broadcast;
- `Shutdown` drains before exit.

### 7 · `go-testing-and-tooling`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `go-modules-and-toolchains` | Modules, versions and toolchains | `go.mod` (`module`, `go`, `toolchain`, `require`, `tool`), `go.sum` and the checksum database, minimal version selection, semantic import versioning (`/v2`), `GOTOOLCHAIN`, `go work` as an idea, `govulncheck`, the supply chain. |
| 02 | `go-testing-basics` | Unit tests with go test | `TestXxx(t *testing.T)`, `t.Errorf` vs `t.Fatalf`, table-driven tests, subtests with `t.Run`, `t.Helper`, `t.Cleanup`, `t.Parallel`, `-run`, testable examples (`ExampleXxx` with `// Output:`), coverage as an idea. |
| 03 | `go-test-doubles-and-httptest` | Fakes, httptest and fake time | Interfaces as seams, hand-written fakes (no mocking library), `httptest.NewServer` and `NewRecorder`, `testing/synctest` with `synctest.Test` and `synctest.Sleep` (Go 1.27), `httptest.NewTestServer` (Go 1.27), golden files in `t.TempDir()`, flaky tests. |
| 04 | `go-fuzzing-vet-and-ci` | Fuzzing, vet and CI | `FuzzXxx` with `f.Add` seeds (run as tests), `-fuzz` explained, `go vet` and its analyzers, `go test`'s built-in vet checks (`stdversion` in Go 1.27), `gofmt -l`, `go fix` modernizers, a CI pipeline with `-race`. |

**Boss `go-sleepy-test`, "The Sleepy Test".** Techniques in play:
- Commit `go.sum`;
- Pin the toolchain in `go.mod`;
- `govulncheck` in CI;
- Table-driven tests with named cases;
- `t.Helper` in assertion helpers;
- `t.Cleanup` instead of manual teardown;
- A fake behind a small interface;
- `httptest` instead of a real server;
- `synctest` instead of `time.Sleep`;
- Seed fuzz tests with real cases;
- `go vet` and `gofmt` in CI;
- `-race` in CI.

### 8 · `go-runtime`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `go-scheduler-and-goroutine-stacks` | The scheduler and goroutine stacks | Goroutines on OS threads (G, M, P), `GOMAXPROCS` and container-aware defaults (Go 1.25), growable stacks, preemption, blocking syscalls, reading a goroutine dump (`GOTRACEBACK`, labels in tracebacks in Go 1.27), `runtime.NumGoroutine`, the execution tracer and flight recorder as ideas. |
| 02 | `go-escape-analysis-and-allocations` | Escape analysis and allocations | Stack vs heap, `go build -gcflags=-m`, what escapes (returned pointers, interfaces, closures), inlining, `testing.AllocsPerRun`, preallocation, `sync.Pool`, why lessons print allocation counts, not times. |
| 03 | `go-garbage-collector` | The garbage collector | Tracing, concurrent mark and sweep, the Green Tea collector (default since Go 1.26), `GOGC` and `GOMEMLIMIT`, `runtime.GC` and `runtime.MemStats` counters, `weak.Pointer`, `runtime.AddCleanup` vs finalizers, memory leaks in a GC language. |
| 04 | `go-profiling-and-benchmarks` | Profiling and benchmarks | Measure first, `BenchmarkXxx` with `b.Loop()` (Go 1.24), `-benchmem` and `allocs/op` as facts, `benchstat` as an idea, `pprof` CPU and heap profiles (shown as text), `net/http/pprof`, profile-guided optimization as an idea. |

**Boss `go-heap-escapee`, "The Heap Escapee".** Techniques in play:
- Read a goroutine dump from the top;
- Leave `GOMAXPROCS` to the runtime;
- Read `-gcflags=-m` before guessing;
- Return values, not pointers, for small structs;
- Preallocate in hot paths;
- Pool only what profiling shows;
- Set `GOMEMLIMIT` in containers;
- Weak pointers for caches;
- `AddCleanup` instead of finalizers;
- Profile before optimizing;
- `b.Loop` in every benchmark;
- Compare `allocs/op`, not single runs.

---

### Task 1: Go runner for real outputs (Dev; QA Lambdaria)

**Why:** ADR 034 made `run-examples` a set of runners behind a trait, with Java and Rust; C2, C3 and C4 Task 1 add Kotlin, Python and JS/TS. A Go example needs its own: a pinned toolchain, pinned modules with checksums, a build cache, a compile-error mode, a test mode (`go test`), a vet mode, an escape-analysis mode, a race mode and a benchmark mode whose output keeps only deterministic facts. The Atlas never ran Go, so every Go output in Lambdaria is new.

**Queue:** this task comes after the CI path filter (board row 527) and the Kotlin, Python and JS/TS runners (C2, C3 and C4 Task 1) in the Dev's queue, one at a time. It reuses whatever those PRs move into `run/mod.rs` (database helpers, normalization, the toolchain check).

**Files:**
- Create `crates/content/src/run/go.rs`, and add `GoRunner` to `run::runners()` and `pub use` in `crates/content/src/run/mod.rs` (and the module list in its header comment).
- Create `crates/content/data/go-examples/`:
  - `go.mod`: the pin table. `module lambdaria.example/goexamples` (a path that cannot be fetched, choice 22), `go 1.27.0`, `toolchain go1.27.5` (or the newest 1.27 patch on the day Task 1 starts), and one `require` per pinned module at an exact version;
  - `go.sum`: the committed checksums of every module and `go.mod` in the build list, verified against the Go checksum database when written;
  - `pins.go`: a file with the build constraint `//go:build pins` and one blank import per pin (`_ "github.com/jackc/pgx/v5/pgxpool"`, ...), so `go mod tidy` keeps every pin without any example being built with them;
  - `pins.toml`: the pin names and the import-path prefixes each one allows (`pgx = ["github.com/jackc/pgx/v5"]`, `websocket = ["github.com/coder/websocket"]`, `x-sync = ["golang.org/x/sync"]`);
  - any small helper the Dev's design needs, with a comment header.
- Modify:
  - `crates/content/src/varies.rs` (`track = "go"` accepted);
  - `crates/content/src/main.rs` (`--track go` in the parser, the usage text and the error message; the test that today expects `--track go` to fail is changed to expect success);
  - `crates/content/tests/it/run.rs`;
  - synthetic fixtures under `crates/content/tests/fixtures/` (a `go-content` tree, like the Rust one).
- Modify `.github/workflows/content.yml`: the new job `go-examples`, `go` in the `scope` job of the CI path filter, the header comment, and `--skip golang_` in the other jobs' test steps.
- Update `docs/adr/034-per-language-example-runners.md` with a dated section "Go (C5 Task 1, <date>)" (choice 11), and its row text in `docs/adr/README.md` if the title changes.
- Update `docs/content-format.md` ("Real outputs", and `files.deps`/`files.command` for Go) and `content/TRANSLATING.md` (Go code rules: ASCII identifiers in PT, exported names capitalized, file names without GOOS/GOARCH suffixes, package names).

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
- `GoRunner::track()` returns `Track::Go`. `lesson.rs` already maps the `go` info string to `Track::Go`.
- `collect` already takes every block whose track has a runner, including core file variants (ADR 035, `collect_file`). No change to `Example`.
- If the trait must change, the Dev changes it for every runner in this PR and records why in the ADR section. The suggested design needs no change.

**Behavior of the Go runner:**
- **The toolchain.**
  - **Go** (BSD-3-Clause) is pinned by the `toolchain` line of `go.mod` to an exact 1.27 patch. `check_toolchain` runs `go env GOVERSION` inside `crates/content/data/go-examples` with `GOTOOLCHAIN=local` and fails, naming the expected release, if it differs. The runner always runs with `GOTOOLCHAIN=local`, so nothing downloads a toolchain in the middle of a run; CI installs the exact release first (below), and a reader can run `go env GOVERSION` with the default `GOTOOLCHAIN=auto` to have the go command fetch the same release, verified by the checksum database.
  - Compiler messages, vet findings, panic texts and race reports are those of the official release, so a reader's go.dev build of the same release prints the same text.
  - **No hidden flags change the output.** The runner sets no `-gcflags`, `-tags` or `GOEXPERIMENT`. Flags that change meaning appear in `files.command` when an example needs them (below).
- **The version policy** (the same as Rust's, Kotlin's and Python's, ADR 034):
  - the toolchain and the pins change only in a dedicated `chore(content):` PR by the Dev, at most once per content milestone, except a security patch of the same minor release, which may come any time;
  - that PR reruns every Go example and updates any message that changed;
  - content PRs never change `go.mod`, `go.sum`, `pins.go` or `pins.toml`.
  - Go ships a minor release every six months (Go 1.28 is due in February 2027); moving to it is one such chore PR, after the track's open island PR has merged.
- **The pin table and the checksums.**
  - `files.deps` lists **pin names only** (`deps = ["pgx"]`), as Rust lists crate names. An unknown name stops the run.
  - Resolution is Go's own minimal version selection over the one `go.mod`; `go.sum` holds a hash for every module in the build list. The `go` command refuses to build when a hash is missing or differs, so a tampered or drifted module stops the run and names it.
  - **Each example may import only its own pins.** Every example is built inside one copy of the module (one `go.mod`, one build list), so the build itself would accept any pinned import. In `prepare`, the runner lists each example's imports (`go list -json` on the example's file, or a parse of its import block, the Dev's choice) and fails the example when a non-standard-library import is not under a prefix of one of its declared pins, naming the import. This keeps `deps` honest, as an undeclared `use` fails in Rust.
  - **Modules are downloaded once.** `prepare` runs `go mod download` with the default proxy and checksum database, then every build and run uses `GOFLAGS=-mod=readonly` and `GOPROXY=off`, so nothing reaches the network after that.
  - Adding or bumping a module is a Dev PR that updates `go.mod`, `go.sum`, `pins.go` and `pins.toml` together (`go get <module>@<version>`, then `go mod tidy`).
  - **The initial table** covers the curriculum:
    - `pgx`: `github.com/jackc/pgx/v5` v5.13.0 (MIT), with its transitive `jackc/pgpassfile`, `jackc/pgservicefile`, `jackc/puddle/v2` (MIT) and `golang.org/x/text` (BSD-3-Clause);
    - `websocket`: `github.com/coder/websocket` v1.8.16 (ISC);
    - `x-sync`: `golang.org/x/sync` v0.25.0 (BSD-3-Clause), for `errgroup` and `semaphore`.

    The versions are the newest on 2026-12-13 (checked on proxy.golang.org); the Dev pins the newest on the day Task 1 starts. Everything else (HTTP routing, JSON, testing, fuzzing, `httptest`, `synctest`, `slog`, `pprof`) is the standard library (decisions 1 and 4). No testify, no mocking library, no web framework, no ORM, no benchmark library.
  - The PR lists every module in `go.sum` with its license. pgx's own `go.mod` names test-only modules (testify, go-spew, go-difflib, yaml.v3, check.v1, kr/pretty); their `go.mod` hashes appear in `go.sum` but their code is never built. All are MIT, BSD, ISC or Apache-2.0 (decision 6). Anything copyleft is rejected.
- **The environment of a run.**
  - The runner copies `go.mod`, `go.sum` and `pins.go` into the work folder once. Each example runs in its own folder `ex-<index>/` under it, with its file written under the heading's name (`preco.go`), and the working directory set to that folder, so `go run preco.go` finds the module above it.
  - The runner removes every inherited `GO*` and `CGO_*` variable (`GOFLAGS`, `GOOS`, `GOARCH`, `GOEXPERIMENT`, `GODEBUG`, `GOTRACEBACK`, `GOMAXPROCS`, `GOGC`, `GOMEMLIMIT`, `GOWORK` and the rest), then sets `GOTOOLCHAIN=local`, `GOENV=off`, `GOWORK=off`, `GOFLAGS=-mod=readonly`, `GOPROXY=off` (after the download), `CGO_ENABLED=0` (except in race mode, which needs cgo, so `CGO_ENABLED=1` there), and `GOCACHE` and `GOMODCACHE` inside the cache folder. None of these changes what a correct program prints.
  - **A command may start with one environment assignment** from a fixed list (`GODEBUG=...`, `GOGC=...`, `GOMEMLIMIT=...`, `GOMAXPROCS=...`, `GOTRACEBACK=...`), when the lesson's point is that setting, for example `GOTRACEBACK=all go run dump.go`. It is shown as written and applied to that run only.
- **The command decides the mode.** `files.command` must have one of these shapes. Anything else stops the run. `<file>` is the heading's file name; the runner checks that it matches, and that a test-mode file ends in `_test.go` and a run-mode file does not. Without a command, the example is `go run <file>`.

  | Shape of `files.command` | Mode | What is compared with the `output` block |
  |---|---|---|
  | `go run <file>` | run | stdout. Stderr too when the recorded output shows a `panic:` or `fatal error:` line or ends with `exit status N`; then the exit code must be 1, the `go` command's code when the program fails, and the recorded output keeps its `exit status N` line. A program that calls `os.Exit(n)` on purpose shows the same line. |
  | `go build <file>` | compile error | stderr. Exit code 1, and the recorded output must start with `# command-line-arguments`. A `go build` that succeeds is a mismatch: this mode exists to show code that must not compile. |
  | `go vet <file>` | vet | stderr. Exit code 0 with an empty output, or 1 when the recorded output shows findings. |
  | `go build -gcflags=-m <file>` | escape analysis | the compiler's stderr (`can inline`, `escapes to heap`, `does not escape`, `moved to heap`). Exit code 0. |
  | `go test <file>` or `go test -v <file>`, optionally with `-run <regexp>` | test | stdout. Exit code 0, or 1 when the recorded output shows `FAIL`. Fuzz tests run here on their seed corpus (`f.Add`); `-fuzz` is never run (choice 10). |
  | `go test -race <file>` or `go run -race <file>` | race | the race report, reduced and normalized (below). Exit code 1 (`go run`) or the test's code; the report must show `WARNING: DATA RACE`. **Kept only if stable** (below). |
  | `go test -run '^$' -bench <regexp> -benchtime <N>x -benchmem <file>` | benchmark | stdout, with the timing column normalized (below). A fixed iteration count (`<N>x`) is required, so the count is a fact. **Kept only if stable** (below). |

  The exact strings and option order are the Dev's, recorded in the ADR section and pinned by tests. The shown command is `files.command` with the file name of `files.name` replaced by the heading's (the C0 rule). `view.rs` already does the same for the client.
- **Format and vet checks on every example** (choice 21): before running, the runner checks the file with `gofmt -l` and fails the example if it is not formatted (every mode, since code that does not compile on purpose still parses, except a compile-error example whose point is a syntax error, which skips the check). Run and test examples from island 2 on must also pass `go vet`, except the ones in vet mode; the runner applies this to every Go example outside `go/go-fundamentals`, and island 1 examples still pass it in practice. `go test` already runs a subset of vet (including `stdversion` since Go 1.27), whose findings are part of the test-mode output.
- **Normalization**, on top of the shared one (carriage returns, trailing whitespace, trailing newlines), applied to the actual output **and** to the recorded one before comparing, so a lesson can paste the real captured text (the ADR records the exact rules; if the shared code in `mod.rs` normalizes only the actual output, the recorded output uses the normalized tokens instead, and the ADR says so):
  - **paths:** the absolute path of the example's folder is removed, so a stack frame reads `preco.go:12 +0x0` and a compile error keeps the `go` command's own `./preco.go:4:2:`; paths into the toolchain become `$GOROOT/src/...` and paths into the module cache become `$GOMODCACHE/...`;
  - **addresses:** every `0x<hex>` in stderr becomes `0x0` (frame offsets `+0x1d`, pointer arguments, race addresses); the argument lists of stack frames (`main.f(0xc000012080, 0x3)`) become `(...)`, which is also what the runtime prints for inlined frames. Examples never print addresses on purpose;
  - **goroutine ids:** in stderr, `goroutine <n>` becomes `goroutine N` everywhere (headers, `created by ... in goroutine <n>`, race reports), because only the main goroutine's id is stable. The first lesson that shows a stack says, in a note, that ids and addresses are normalized;
  - **durations:** in test mode, `(0.12s)` becomes `(0.00s)` and the `ok`/`FAIL` summary's time becomes `0.000s`; test-result caching is off (`go clean -testcache` in `prepare`, or the Dev's equivalent), so `(cached)` never appears;
  - **benchmarks:** the `goos`, `goarch`, `pkg` and `cpu` header lines become fixed values (`goos: linux`, `goarch: amd64`, `cpu: N`), the `-<GOMAXPROCS>` suffix of a benchmark name is removed, the `ns/op` value becomes `N ns/op` and the `B/op` value becomes `N B/op` (an average that the runtime's background allocations move by a few bytes). The iteration count (fixed by `-benchtime <N>x`) and `allocs/op` stay, because they are the facts the lesson teaches;
  - **race reports:** the report keeps its structure (`WARNING: DATA RACE`, `Write at`/`Read at`/`Previous write at` lines, function names with file and line, `Goroutine N (running) created at:`, `Found N data race(s)`, `exit status 66`) with addresses and ids normalized as above.
- **Stability gates.** Race mode and benchmark mode are kept only if their output is the same every time: the Dev runs each fixture 20 times in CI; if any normalized line differs, that mode is dropped, its outputs in lessons become `text` blocks without an output check, and the ADR says why. Scheduler-dependent outputs (which goroutine is reported first) are fixed in the fixtures by making one goroutine finish before the other starts racing, where the race detector still reports the race (its happens-before tracking does not need the accesses to overlap in time).
- **The timeout.** 30 s per example **run** (`TIMEOUT`, as for the other runners). `go mod download` and the warm-up build of the standard library in `prepare` have their own limit, 10 minutes for the whole set. Builds count against the example's timeout only in compile-error and escape-analysis mode, where the build is the run.
- **The build cache.** `GOCACHE` lives under `$LAMBDARIA_GO_EXAMPLES_CACHE` (default: `lambdaria/go-examples` in the user's cache folder), keyed implicitly by Go itself on toolchain and inputs, so a warm run rebuilds only changed examples. Two runs at once may share it (Go's cache is safe for concurrent use); the module cache is read-only after `prepare`.
- **The database.** When an example's pins include `pgx`, the runner creates a fresh database `ex_<index>` with `psql` on the server of `DATABASE_URL`, passes its URL (`postgres://user:password@host:port/ex_<index>`) to the program as `DATABASE_URL`, and drops it afterwards. The Dev reuses the shared `psql`, `database_name` and `database_url` helpers (moved to `mod.rs` by an earlier runner, or moved here). Without `DATABASE_URL`, the run stops before the first build and names the example.
- **The varies list.** An entry may say `track = "go"`. Entries without `track` still mean `java`.
- **The other runners do not change.** `run-examples content --track java`, `--track rust` (and `--track kotlin`, `--track python`, `--track js-ts`, once merged) report the same counts and warnings as on `main`.
- **Today's tree has no Go example.** `content/` has no `go` block with an `output`. The new job reports 0 examples on `main` and passes, until island 1's PR (Tasks 3–7).
- **The CLI.**
  - `run-examples <content-dir> [--lang pt|en] [--only <island>] [--track java|rust|kotlin|python|js-ts|go]`.
  - Without `--track`, every track that has examples runs; a missing toolchain for a track with examples is an error, never a silent skip. With `--track go`, a tree with no Go examples reports 0 and passes.
- **`content.yml`:** a new job `go-examples`, in parallel with the others:
  - `needs: scope` and `if: needs.scope.outputs.go == 'true'`; the `scope` job of the CI path filter gains `go` in its `for` list, in its outputs and in its pattern of known track folders (`content/go/`). A PR that only changes `content/go/**` then runs `content check`, `check-quiz` and `go-examples` only, and a PR that only touches another track's folder skips `go-examples`;
  - `runs-on: ubuntu-latest` (a free standard runner: the repository is public);
  - `actions/setup-go`, pinned by SHA like every other action, with `go-version-file: crates/content/data/go-examples/go.mod` (it reads the `toolchain` line) and its module cache keyed on `crates/content/data/go-examples/go.sum`;
  - in `crates/content/data/go-examples`: `go mod verify` and `go mod tidy -diff` (fails if the table and `go.sum` disagree);
  - the same pinned `postgres` service image and health check as `rust-examples`, with `DATABASE_URL` set the same way;
  - the repository's Rust toolchain and `Swatinem/rust-cache`, to build the content tool;
  - `actions/cache` for `$LAMBDARIA_GO_EXAMPLES_CACHE`, keyed on `go.mod`, `go.sum` and the hash of the Go blocks' `meta.toml` files, with a restore key, so later runs start warm;
  - a "versions" step printing `go version`, `go env GOVERSION GOTOOLCHAIN` and `psql --version`;
  - the Go runner's integration tests (`cargo test -p lambdaria-content --locked --test it -- --ignored run::golang_`), then `run-examples content --track go --lang pt`, then `--lang en`;
  - `timeout-minutes: 20`;
  - the other jobs skip the Go tests (`--skip golang_`). The test prefix is `golang_`, not `go_`, because cargo's filters match substrings and `go_` is inside other names (`cargo_status_lines_are_dropped`, any `algo_` test) (choice 23);
  - the existing path filters already cover `crates/content/data/**`; the `concurrency` group already cancels superseded PR runs.
- **Budget.** The project's budget is US$ 5–10 a month and this adds nothing to it:
  - GitHub-hosted standard runners are free for public repositories, and `content.yml` runs only in the public one;
  - the Go toolchain and modules are free downloads from go.dev and proxy.golang.org, cached between runs;
  - the private `lambdaria-quiz` CI does not run examples, so its free minutes are not touched;
  - the CI path filter keeps content PRs of other tracks from running `go-examples` at all;
  - no paid runner, no larger runner, no external service, no new secret.

  Even so, the job must stay quick, because QA Conteúdo waits on it: see "Done when".

**ADR 034, new section "Go (C5 Task 1)", records:**
- the toolchain pin through the `toolchain` line, `GOTOOLCHAIN=local` during runs, and the version policy;
- the pin table in one `go.mod`, `pins.go` with its build constraint, `pins.toml`, the committed `go.sum`, the one-time download and `GOPROXY=off` afterwards, and the per-example import check;
- the seven command shapes and their normalization (or fewer, if race or benchmark mode was dropped, and why);
- the `gofmt` and `go vet` checks;
- the build cache;
- the cleaned environment variables and the allowed command prefix;
- the database per example and its `DATABASE_URL`;
- the varies `track = "go"` key;
- the `golang_` test prefix;
- alternatives rejected:
  - **one generated `go.mod` per example with only its pins** (lost: each one needs its indirect requirements and its own `go.sum` lines, produced by an offline `go mod tidy` per pin set; the import check gives the same honesty with one module);
  - **a vendored `vendor/` folder** (lost: thousands of third-party files in the public repository; `go.sum` already pins every byte);
  - **building a binary and running it instead of `go run`** (lost: the shown command would not be the one run; kept as an implementation detail only if its output is identical, and the ADR says so);
  - **`gotestsum` or `-json` test output** (lost: not what a reader sees in a terminal);
  - **a container per example** (lost: slower, and one more image to pin, as ADR 034 said for Rust).

- [ ] **Step 1: Failing tests** (unit tests in `run/go.rs`, beside the helpers):
  - `go_runner_takes_go_blocks`;
  - `other_tracks_are_collected_as_before`;
  - `go_command_shapes_are_parsed`;
  - `unknown_go_command_is_an_error`;
  - `command_file_must_match_heading`;
  - `test_mode_needs_a_test_file`;
  - `goos_goarch_file_suffix_is_an_error`;
  - `go_deps_must_be_pin_names`;
  - `undeclared_module_import_is_an_error`;
  - `env_prefix_must_be_on_the_list`;
  - `panic_output_includes_stderr_and_exit_1`;
  - `compile_error_must_fail_and_start_with_package_line`;
  - `vet_exit_code_follows_recorded_output`;
  - `stack_paths_are_normalized`;
  - `goroot_and_modcache_paths_get_fixed_prefixes`;
  - `addresses_and_frame_args_are_normalized_in_stderr_only`;
  - `goroutine_ids_are_normalized`;
  - `test_durations_are_normalized`;
  - `bench_header_suffix_and_ns_are_normalized`;
  - `bench_needs_fixed_iterations`;
  - `race_report_is_normalized`;
  - `inherited_go_variables_are_removed`;
  - `go_variant_of_core_file_is_collected`;
  - `varies_entry_matches_go_track`;
  - `timeout_applies_to_run_not_prepare`;
  - `missing_go_or_wrong_release_is_an_error`;
  - `pgx_pin_needs_database_url`.

  The runs themselves are integration tests in `tests/it/run.rs`, `#[ignore]` unless Go at the pinned release (and `DATABASE_URL` for the database fixture) is present. `go-examples` runs them with `--ignored golang_`. They cover:
  - `golang_example_runs_and_matches` (a hello-world with `fmt.Printf`);
  - `golang_panic_example_matches` (an index out of range, with the normalized stack and `exit status 2`);
  - `golang_compile_error_matches` (`declared and not used`);
  - `golang_unformatted_file_fails`;
  - `golang_undeclared_import_fails` (`github.com/jackc/pgx/v5` imported without the pin);
  - `golang_vet_mode_matches` (a `Printf` verb mismatch);
  - `golang_escape_mode_matches` (`moved to heap`);
  - `golang_test_mode_matches` (one passing and one failing subtest);
  - `golang_fuzz_seed_corpus_runs_as_test`;
  - `golang_synctest_example_matches` (a fake-clock timeout, no real wait);
  - `golang_deadlock_matches` (`fatal error: all goroutines are asleep - deadlock!`);
  - `golang_race_mode_is_stable` (20 runs, if the mode is kept);
  - `golang_bench_mode_is_stable` (20 runs, if the mode is kept);
  - `golang_httptest_example_matches`;
  - `golang_websocket_example_matches` (a dial against `httptest.NewServer`);
  - `golang_postgres_example_gets_a_fresh_database`.
- [ ] **Step 2: Implement.** Teaching comments go at:
  - `GoRunner` as one more `Box<dyn Runner>` (Rust Book ch. 18);
  - the command-shape enum and its `match` (ch. 6, 19);
  - building the `go` command lines and the cleaned environment (ch. 8);
  - the pin prefixes in a `BTreeMap` and the import check (ch. 8);
  - the `Result` chains (ch. 9);
  - the normalization iterator chains and the regex replacements (ch. 13);
  - the child process with its timeout (ch. 16).
- [ ] **Step 3:** Run `run-examples content --track java` and `--track rust` (and every other merged track), PT and EN. The results are identical to `main`, with the same counts and warnings. Paste the summaries into the PR.
- [ ] **Step 4:** Run the synthetic Go fixtures locally and in `go-examples`. State in the PR:
  - the cold run time (empty caches) and the warm run time of the job, from the Actions log;
  - the time per example cold and warm, by mode (race mode is the slowest), and the projected time for the full track (about 380 Go examples per language at the end of C5, from 31 masters × about 6 examples, plus the core variants later).
- [ ] **Step 5:** Paste into the PR two real failing runs, captured from `go-examples` (not typed by hand): the panic fixture and the compile-error fixture, each with its code, its recorded `output` and the job's line showing it matched. Then push a deliberately wrong recorded output on a throwaway commit, paste the job's mismatch report, and revert the commit before review.
- [ ] **Step 6: Commit.** `feat(content): Go example runner`

**Done when:**
- Every test passes, including the ignored ones in `go-examples`.
- The runs of every other track report the same numbers as before.
- `content.yml` has every job green, and a throwaway PR touching only a file under `content/go/` (opened and closed by the Dev, as the path-filter PR did) runs `go-examples` and skips the other examples jobs.
- **Commands QA Lambdaria runs from a clean checkout** (with Go installed at the pinned release, for example from go.dev/dl):
  - `cargo test -p lambdaria-content --locked`;
  - `(cd crates/content/data/go-examples && go env GOVERSION && go mod verify && go mod tidy -diff)`;
  - with `DATABASE_URL` set to a local PostgreSQL: `cargo test -p lambdaria-content --locked --test it -- --ignored run::golang_`;
  - `cargo run -p lambdaria-content --release --locked -- run-examples crates/content/tests/fixtures/go-content --track go --lang en`, which reports every fixture as matching;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track go`, which reports 0 examples and passes;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track java --lang pt`, with the same summary as `main`.
- **A sample example passes:** QA writes a new 10-line Go example into a scratch copy of the fixture tree (a struct copied by value and changed, both printed), records its output by running it with the pinned toolchain, and `run-examples` matches it. QA then changes one character of the recorded output and sees a mismatch.
- **Failures are real:** the PR shows the panic and the compile error as captured from CI (Step 5), and they match what QA gets locally with the same pins.
- **Time and cost:** the `go-examples` job runs on a free standard runner, adds no paid service, finishes the fixtures in under 5 minutes cold and under 2 minutes warm, and the PR's projection for the full C5 track is under 10 minutes warm. If the projection is over, the Dev changes the design (for example, building every run-mode example of a run in one `go build` per package folder, or `go vet` once over all examples) before merging, not after.
- The ADR 034 Go section exists, and `docs/content-format.md` and `content/TRANSLATING.md` describe Go examples.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 13, 16, 18, 19.

### Task 2: Go track skeleton (Conteúdo; QA Conteúdo)

**May run in parallel with Task 1:** it has no examples and no outputs. Go is an active track, so it can start now (see "Order and parallel work").

**Files (public):**
- `content/go/track.toml`: `id = "go"`.
- `content/go/pt.toml` and `content/go/en.toml`: the track's `name` and `intro`.
- For each of the 8 islands, `content/go/<island>/` (folder name = island id, `go-` prefix) with:
  - `island.toml`: `id`, `order` from 1 to 8, `atlas_regions = []`, `bosses = []`. The boss id is added by its island task, because `check-quiz` requires a listed boss to exist;
  - `pt.toml` and `en.toml`: the island's `name` and a one-sentence `intro`.
- `content/i18n.toml`: add all 8 `go/go-<island>` entries now, because PT and EN are written together, so EN is mandatory from the first master on. Update the comment line that counts the listed tracks.
- `content/GLOSSARY.md`: the Go track and island names in PT and EN, and the Go terms that stay in English in both languages (`goroutine`, `channel`, `slice`, `map`, `struct`, `interface`, `receiver`, `defer`, `panic`, `recover`, `select`, `context`, `mutex`, `race detector`, `escape analysis`, `fuzzing`, `benchmark`, `toolchain`, `module`). `tools/content/glossary-coverage.sh` passes.
- `content/README.md`: the tree gains `go/`.

**Files (quiz):**
- `go/.gitkeep`.
- `README.md`: the tree gains `go/` and the `bosses/go-*` naming.

**Behavior:**
- `check content` passes with 8 empty islands.
- Staging then shows a Go tab with 8 islands and no masters. Island 1 is open and the others are locked (no boss yet, ADR 031). This is accepted while C5 runs, as C1–C3 accepted it (choice 5).
- With M4 Task 17 on staging, the dock lists the Go islands and they use the generic island in the Go biome (windmills and white beaches, spec 6.1; the dock and world map already have Go colors in `crates/client/src/ui/dock.rs` and `crates/client/src/render/worldmap.rs`). Before Task 17 they are `NoMap` (ADR 040), and the catalog is the way in.

- [ ] **Step 1:** Write the files. Run `check content`, the quiz `check` and `tools/content/glossary-coverage.sh`.
- [ ] **Step 2: Commits.** `feat(content): Go track skeleton` (public) and `chore: Go track folder` (quiz). Quiz PR merged first.

**Done when:**
- Both CIs are green.
- QA Conteúdo sees the Go tab on staging after the public merge's deploy.
- QA Conteúdo checks that the glossary has every island name in both languages.
- Not visual: the catalog already exists and nothing in its look changes.

**Reference:** none (content only).

### Tasks 3–41: Go masters and bosses, one island per PR (Conteúdo; QA Conteúdo)

**One island per PR (owner, 2026-12-13).** Each island is delivered as **one task**: all its masters and its boss in **one PR pair**, the quiz PR merged first and then the public PR, after QA Conteúdo approves both current heads and every CI is green. The per-master and boss task numbers below (Tasks 3–41) are kept as the island's **checklist**, so the specs, prerequisites and cross-references stay addressable; they are not separate PRs or board rows. Core variants (Tasks 42–65 and 68–72) still go in batches of 3–5 masters.

| Island task | Checklist | Island | PR pair |
|---|---|---|---|
| Island 1 | Tasks 3–7 | `go-fundamentals` | 4 masters + `go-shadow-declarer` |
| Island 2 | Tasks 8–12 | `go-types-and-memory` | 4 masters + `go-nil-interface` |
| Island 3 | Tasks 13–17 | `go-collections-and-generics` | 4 masters + `go-aliased-slice` |
| Island 4 | Tasks 18–21 | `go-errors` | 3 masters + `go-ignored-error` |
| Island 5 | Tasks 22–26 | `go-concurrency` | 4 masters + `go-leaked-goroutine` |
| Island 6 | Tasks 27–31 | `go-backend` | 4 masters + `go-timeoutless-server` |
| Island 7 | Tasks 32–36 | `go-testing-and-tooling` | 4 masters + `go-sleepy-test` |
| Island 8 | Tasks 37–41 | `go-runtime` | 4 masters + `go-heap-escapee` |

- **Board row:** one per island, `owner = Conteúdo`, title `C5 Tasks X–Y: island N <island-id>` (for example `C5 Tasks 3–7: island 1 go-fundamentals`; the title starts with the track, as the board rule asks).
- **Inside the PR,** one commit per master and one for the boss is recommended (it makes review and a revert easy), but the PR is reviewed and merged as a whole.
- **Prerequisites across islands** point only to earlier islands, which are merged before the next island's PR opens. Prerequisites inside an island (for example Task 19 on Task 18) are satisfied in the same PR.
- **Size.** An island PR is about 4–5 masters (roughly 20k words of lesson text per language, plus the quiz). If one goes over about 35k words per language, the Tech Lead splits it into two PR pairs (masters, then masters plus boss) before delegating, and records the split on the board row. The boss is always in the island's last pair, because `check-quiz` requires its masters to exist.

**Gate: no island task starts before Task 1 is on `main`.** As in C2 and C3, Conteúdo does not draft masters ahead on the runner's branch: the outputs must come from the merged runner.

The work goes island by island, in order. Inside an island task, the masters are written in their `NN` order, then the boss.

**Checklist for every master of the island:**
- [ ] **Step 1:** Write `content/go/<island>/<NN>-<master-id>/`:
  - `meta.toml`: `id`, `order`, `techniques`, `topic`, an `npc_look` from the existing look fields, chapters, files, `deps` (pin names), commands and `prerequisites`. No `atlas_id` and no `atlas_page` (spec 6.5: new masters have no "Open in Atlas" link);
  - `pt.md` and `en.md`: the front matter (title, NPC name, `hello`, `after`, technique names and descriptions) and the chapters.

  Write the same master in `lambdaria-quiz/go/<island>/<NN>-<master-id>/` (`meta.toml`, `pt.toml`, `en.toml`). PT and EN are written together, and neither is a translation afterthought.
- [ ] **Step 2: Shape**, in the Atlas sizes. These are the C0 averages per master: about 11.6 questions, 1.6 traps, 3.9 incidents and 3 techniques.
  - 4 required chapters plus 1 extra. Each chapter has an idea file, one or two examples with real outputs, and 2–3 questions.
  - 1–2 traps (`find the line`, with an optional `nature` of `practice` or `security`) and 3–4 incidents (a log plus a question).
  - 10–14 questions in all, with at least 2 `bug` and 2 `complete`, the rest `choice`. All are tagged `go`.
  - Notes on the lines that teach the point. Side panels where a table or a flow explains better than prose.
  - **"See it in":** Lambdaria has no Go code, so no lesson points at a Lambdaria file as if it were Go. Where the task names a Lambdaria file, it is a **comparison** ("the same idea in Lambdaria's Rust: ..."), by path, without copying its code. Where the task says "no Lambdaria link", the idea file names none.
  - Go docs references as "see the Go docs, \"<page title>\"" in the idea text or a note, the spec by section, blog posts by title, and packages by import path.
- [ ] **Step 3: Commit** `feat(content): go <master-id>` in each repository, on the island's branches.

**Checklist for the island's boss:**
- [ ] **Step 4:** Write `lambdaria-quiz/bosses/<boss-id>/`:
  - `meta.toml`: `island = "go/<island>"`, `requires` (all the island's masters), 8 phase 1 attacks (formats `stack`, `log` and `ticket`, each one's right technique taught by a required master) and 4 phase 2 items (`choice`, `bug` or `complete`, tagged `go`);
  - `pt.toml` and `en.toml`: the name, lines, attack texts and phase 2 texts.
- [ ] **Step 5:** Add the boss id to `content/go/<island>/island.toml` `bosses`. Commit `feat(content): go boss <boss-id>` in each repository.

**Then, once per island:**
- [ ] **Step 6:** Run, from both checkouts side by side:
  - `run-examples content --track go --only go/<island> --lang pt`, then `--lang en`;
  - `check content`;
  - `check-quiz` (no baseline writes);
  - `pair --n 10 --seed <PR number>`.
- [ ] **Step 7:** Open both PRs (titles `feat(content): go island N <island-id>`) and link them. Paste the `pair` output and the `run-examples` summaries into the quiz PR body, with the list of masters and the boss. Send both to QA Conteúdo.

**Done when (every island task):**
- `ci`, `content.yml` (with the path filter: `content check`, `check-quiz` and `go-examples`) and the quiz `check` (run against the public branch) are green.
- `check content` reports no length warning, and the PT/EN structure is equal for every master.
- `check-quiz` reports no gap or length finding, with no baseline change, and the boss passes it (techniques taught by its required masters).
- Every `output` was produced by `run-examples`. QA Conteúdo reruns one example of each master from a clean checkout.
- QA Conteúdo approves both heads after the `pair` review and the originality spot-check (3 paragraphs per master).
- The pair is merged quiz first, then public, and `deploy-staging` is green.
- On staging, QA Conteúdo plays one chapter of each master, then beats the boss with an account that has done the island, and the next Go island opens. For island 1, QA Conteúdo also confirms a guest can play it and fight the boss.
- The boss shows the generic figure. Not visual: no Designer review.

**Reference:** listed per master. "Go docs" means go.dev, given by page title and path (`doc/effective_go`); every go.dev page below was checked to exist on 2026-12-13 (Go 1.27.5). The spec is `ref/spec`, given by section title. Package docs are on pkg.go.dev, given by import path. The boss checklist items have no reference (content only).

#### Island 1 · `go-fundamentals`

**Delivery:** Tasks 3–7 ship together as one PR pair (one island per PR).

**Task 3 · 01 `go-first-program`**
- **Chapters:**
  1. a first program (`package main`, `import "fmt"`, `func main`, `go run hello.go`; the program ends when `main` returns);
  2. `fmt` verbs (`%v`, `%+v`, `%q`, `%T`, `%d`, `%.2f`, `%w` named for later), `Println` vs `Printf`, `fmt.Fprintln(os.Stderr, ...)`;
  3. the compiler as the first teacher: an unused variable and an unused import do not compile (compile-error mode), and a type mismatch;
  4. `gofmt`: one format for everyone, tabs, why there is no style debate; `os.Exit(1)` for failure and what it skips;
  5. extra: what `go run` does (build to a temporary binary, then run), `go build`, static binaries, and cross-compiling with `GOOS`/`GOARCH` (shown, not run).
- **Traps:** an error printed to stdout with exit code 0. **Incidents:** a script that "succeeded" in CI while printing an error; a deploy that failed because of an unused import left after a quick fix.
- **See it in:** no Lambdaria link (no Go code). Compare: Lambdaria's own first program, `crates/server/src/main.rs`, and `cargo fmt --check` in `.github/workflows/ci.yml`, Rust's version of `gofmt` in CI.
- **Reference:** Go docs "How to Write Go Code" (`doc/code`), "Effective Go" (`doc/effective_go`, formatting), "go fmt your code" (`blog/go-fmt-your-code`); pkg.go.dev `fmt`, `os`.

**Task 4 · 02 `go-types-and-control-flow`**
- **Chapters:**
  1. basic types and zero values (`int`, `float64`, `string`, `bool`; a declared variable is never uninitialized), `var` vs `:=`;
  2. constants: typed and untyped, `iota` for enumerations, and constant expressions checked at compile time (an overflowing constant does not compile);
  3. fixed-size integers: `int8` to `int64`, `uint`, an addition that wraps silently at run time, explicit conversions (no implicit widening), `math.MaxInt64`, `float64` and `0.1 + 0.2`;
  4. control flow: `if` with a short statement, the three forms of `for`, `range` over an integer (Go 1.22), `switch` with no fallthrough by default, `switch true`, labeled `break`;
  5. extra: why Go has one loop keyword, and `math/big` for numbers that must not wrap.
- **Traps:** an `int32` counter that wraps. **Incidents:** a negative balance from an unsigned subtraction that wrapped to a huge number; a percentage that was always 0 because of integer division.
- **See it in:** no Lambdaria link. Compare: checked tile math in `crates/shared/src/path.rs`, where Rust panics on overflow in debug builds and Go never does.
- **Reference:** the Go spec (`ref/spec`), sections "Constants", "Numeric types", "Conversions", "For statements"; Go docs "Constants" (`blog/constants`), "Go 1.22 Release Notes" (`doc/go1.22`, range over integers).

**Task 5 · 03 `go-functions-and-multiple-returns`**
- **Chapters:**
  1. `func`, parameters and results, multiple return values, the blank identifier `_`;
  2. the `value, ok` idiom (map lookup, type assertion named for later), and returning `(T, error)` as a first look (island 4 goes deep);
  3. named results and naked returns (and why to keep them short), variadic functions and `slice...` at the call;
  4. scope: `:=` in an inner block declares a new variable that shadows the outer one, and the classic `err` shadowed in an `if`;
  5. extra: functions are values (assign, pass, return), and `go vet`'s view of shadowing as an idea.
- **Traps:** a `:=` inside an `if` that shadows the variable meant to be updated. **Incidents:** a config value that stayed empty because it was shadowed; a function with two `string` parameters swapped at a call.
- **See it in:** no Lambdaria link.
- **Reference:** the Go spec (`ref/spec`), sections "Function declarations", "Short variable declarations", "Declarations and scope"; Go docs "Effective Go" (`doc/effective_go`, functions, multiple return values).
- **Prerequisite:** Task 4.

**Task 6 · 04 `go-packages-and-modules`**
- **Chapters:**
  1. one folder is one package; `package main` vs a library package; the import path; exported vs unexported by the first letter;
  2. `go.mod`: the module path, the `go` line, `go mod init` (shown); the standard library needs no `require`;
  3. `init` functions and package initialization order, and why to keep `init` small;
  4. layout: `internal/` and who may import it, `cmd/` for binaries, import cycles that do not compile (trees shown as `text`, not run);
  5. extra: package naming (short, no `util`), and documentation comments that `go doc` shows.
- Examples are one file each; multi-package layouts are shown without an output (Global Constraints).
- **Traps:** a lowercase field that `encoding/json` silently ignores. **Incidents:** an import cycle that blocked a refactor; an `init` that connected to a database and broke every test.
- **See it in:** no Lambdaria link. Compare: the module tree declared in `crates/shared/src/lib.rs` (and the C1 master `rust-modules-and-crates`), where `pub` plays the role of the capital letter.
- **Reference:** Go docs "How to Write Go Code" (`doc/code`), "Organizing a Go module" (`doc/modules/layout`), "Package names" (`blog/package-names`), "Godoc: documenting Go code" (`blog/godoc`); the Go spec, "Package initialization".
- **Prerequisite:** Task 3.

**Task 7 · boss `go-shadow-declarer`.** It requires Tasks 3–6.

#### Island 2 · `go-types-and-memory`

**Delivery:** Tasks 8–12 ship together as one PR pair (one island per PR).

**Task 8 · 01 `go-values-and-pointers`**
- **Chapters:**
  1. everything is passed by value: a struct and an array passed to a function are copies (printed before and after);
  2. pointers: `&`, `*`, a function that changes the caller's value through a pointer, `new(T)` and `new(expr)` (Go 1.26);
  3. a nil pointer dereference: the panic and its stack (run mode, normalized), and checking for nil;
  4. when to use a pointer: mutation, large structs, "no value"; when not to (small values, maps and slices already share);
  5. extra: stack and heap as a first look, and why Go lets you return a pointer to a local variable (island 8 goes deep).
- **Traps:** a method that changes a copy of the struct. **Incidents:** a `nil pointer dereference` panic log in production; a config struct copied per request that ignored later updates.
- **See it in:** no Lambdaria link. Compare: Rust's moves and borrows, the C1 masters `rust-ownership-moves` and `rust-borrowing`, where sharing a mutable value is checked by the compiler.
- **Reference:** the Go spec (`ref/spec`), sections "Pointer types", "Address operators", "Allocation"; Go docs "Effective Go" (`doc/effective_go`, allocation with new), "Go 1.26 Release Notes" (`doc/go1.26`, `new` with an expression).
- **Prerequisite:** Task 5.

**Task 9 · 02 `go-structs-and-methods`**
- **Chapters:**
  1. structs, literals with field names, field selectors as keys of nested fields (Go 1.27), comparing structs with `==`;
  2. methods, value receivers vs pointer receivers, and method sets (why a value does not satisfy an interface that needs a pointer receiver, shown as a compile error);
  3. embedding: promoted fields and methods, composition instead of inheritance, and a name clash;
  4. constructor functions (`NewX`), zero values that are ready to use (`sync.Mutex`, `bytes.Buffer`), and struct tags as a first look;
  5. extra: struct layout and padding, as an idea.
- **Traps:** mixed value and pointer receivers, with a mutation lost on the value receiver. **Incidents:** a struct copied with a `sync.Mutex` inside (`go vet`'s copylocks, vet mode); an embedded type's method that shadowed the outer one unexpectedly.
- **See it in:** no Lambdaria link. Compare: `impl` blocks and `&self` vs `&mut self` on the types of `crates/shared/src/content.rs`.
- **Reference:** the Go spec (`ref/spec`), sections "Struct types", "Method declarations", "Method sets", "Composite literals"; Go docs "Effective Go" (`doc/effective_go`, methods, embedding), "Go 1.27 Release Notes" (`doc/go1.27`, struct literal keys).
- **Prerequisite:** Task 8.

**Task 10 · 03 `go-interfaces`**
- **Chapters:**
  1. implicit satisfaction: a type implements an interface by having its methods; `fmt.Stringer`, `io.Reader`, `io.Writer`;
  2. small interfaces defined by the consumer, "accept interfaces, return structs", and the compile-time check `var _ I = (*T)(nil)`;
  3. interface values hold a type and a value: type assertions (`v, ok := x.(T)`), type switches, `any`;
  4. the typed-nil trap: a nil `*T` stored in an interface is not `nil` (printed comparison);
  5. extra: interface embedding (`io.ReadWriter`), and reflection as an idea.
- **Traps:** an unchecked type assertion that panics. **Incidents:** a "non-nil" interface that held a nil pointer and crashed later; a big interface that made every test fake implement 20 methods.
- **See it in:** no Lambdaria link. Compare: traits in the C1 master `rust-generics-traits` and `dyn Trait` in `rust-trait-objects`, where implementation is declared, not implicit.
- **Reference:** the Go spec (`ref/spec`), sections "Interface types", "Type assertions", "Type switches"; Go docs "Effective Go" (`doc/effective_go`, interfaces and other types), "The Laws of Reflection" (`blog/laws-of-reflection`), Go FAQ (`doc/faq`, "Why is my nil error value not equal to nil?").
- **Prerequisite:** Task 9.

**Task 11 · 04 `go-strings-bytes-and-runes`**
- **Chapters:**
  1. a string is an immutable sequence of bytes; `len` counts bytes; indexing gives a byte;
  2. UTF-8 and runes: `range` over a string yields runes and byte offsets, `utf8.RuneCountInString`, a PT word with accents counted both ways;
  3. `[]byte` and `string` conversions copy; `strings.Builder` and `bytes.Buffer`; `+=` in a loop;
  4. the `strings` package: `Split`, `Fields`, `Cut`, `CutLast` (Go 1.27), `EqualFold`, `strings.NewReplacer`;
  5. extra: invalid UTF-8, `unicode` classes, and normalization as an idea (`golang.org/x/text`, not pinned for lessons).
- **Traps:** slicing a string by byte index through a multi-byte character. **Incidents:** user names truncated mid-character in a report; a log line built with `+=` in a loop that slowed a batch job.
- **See it in:** no Lambdaria link. Compare: Rust's `String` and `char` in the C1 master `rust-strings-and-slices` (if it exists by then) or `crates/shared/src/protocol.rs` text limits counted in characters.
- **Reference:** Go docs "Strings, bytes, runes and characters in Go" (`blog/strings`), the Go spec, "String types" and "For statements with range clause"; pkg.go.dev `strings`, `unicode/utf8`.
- **Prerequisite:** Task 4.

**Task 12 · boss `go-nil-interface`.** It requires Tasks 8–11.

#### Island 3 · `go-collections-and-generics`

**Delivery:** Tasks 13–17 ship together as one PR pair (one island per PR).

**Task 13 · 01 `go-slices-and-maps`**
- **Chapters:**
  1. arrays vs slices; the slice header (pointer, length, capacity) printed as `len` and `cap`; `make` with a capacity;
  2. `append` may reallocate: two slices that share a backing array, a write through one seen by the other, the full slice expression `s[a:b:c]`, `copy` and `slices.Clone`;
  3. maps: `make`, the `v, ok` lookup, `delete`, `clear`, a write to a nil map panics, comparable keys, iteration order is random (printed sorted with `slices.Sorted(maps.Keys(m))`, never raw);
  4. the `slices` and `maps` packages: `Sort`, `Index`, `Contains`, `BinarySearch`, `Compact`, `maps.Clone`;
  5. extra: maps under the hood (Swiss tables since Go 1.24) and why a map never shrinks.
- **Traps:** a sub-slice returned to a caller that later appends into the original's memory. **Incidents:** a report whose row order changed between runs because it ranged over a map; memory that stayed high after deleting most keys of a big map.
- **See it in:** no Lambdaria link. Compare: `BTreeMap` and `BTreeSet` in `crates/shared/src/progress.rs`, chosen for a fixed order.
- **Reference:** Go docs "Go Slices: usage and internals" (`blog/slices-intro`), "Go maps in action" (`blog/maps`), "Robust generic functions on slices" (`blog/generic-slice-functions`), "Faster Go maps with Swiss Tables" (`blog/swisstable`); pkg.go.dev `slices`, `maps`.
- **Prerequisite:** Task 8.

**Task 14 · 02 `go-closures-and-function-values`**
- **Chapters:**
  1. function types, anonymous functions, functions passed to `slices.SortFunc` with `cmp.Compare`;
  2. closures: a counter that keeps its state, capturing a variable (not its value);
  3. loop variables: one variable per iteration since Go 1.22, and what older code had to do (`v := v`); the `go` line in `go.mod` decides;
  4. functional options (`NewServer(addr, WithTimeout(...))`) and method values (`obj.Method` as a function);
  5. extra: `sync.OnceFunc`, and closures that capture too much (a big slice kept alive).
- **Traps:** a closure that captures a variable changed later. **Incidents:** goroutines in an old module (`go 1.21`) that all saw the last loop value; a constructor with 9 positional parameters.
- **See it in:** no Lambdaria link. Compare: closures and their captures in the C1 master `rust-iterators-closures`.
- **Reference:** the Go spec (`ref/spec`), sections "Function literals", "Function types"; Go docs "Fixing For Loops in Go 1.22" (`blog/loopvar-preview`), "Effective Go" (`doc/effective_go`); pkg.go.dev `cmp`, `slices`.
- **Prerequisite:** Task 5.

**Task 15 · 03 `go-generics`**
- **Chapters:**
  1. a type parameter: `func Map[T, U any](s []T, f func(T) U) []U`, type inference at the call;
  2. constraints as interfaces: `comparable`, `cmp.Ordered`, union constraints, `~int` for named types (a compile error without `~`);
  3. generic types (`type Stack[T any] struct`), and generic methods (Go 1.27) that add their own type parameters;
  4. self-referential constraints (Go 1.26), and when not to use generics: an interface when only behavior varies;
  5. extra: how Go compiles generics (GC shape stenciling) as an idea, and generic type aliases.
- **Traps:** a generic function constrained to `int` that rejects a named `type Cents int`. **Incidents:** a generic helper that made errors unreadable and was replaced by two plain functions; a `map[K]V` helper with `any` keys that panicked on an unhashable key.
- **See it in:** no Lambdaria link. Compare: trait bounds in the C1 master `rust-generics-traits`, and the `T: Serialize` helpers in `crates/shared/src/protocol.rs`.
- **Reference:** Go docs "An Introduction To Generics" (`blog/intro-generics`), "When To Use Generics" (`blog/when-generics`), "All your comparable types" (`blog/comparable`), "Deconstructing Type Parameters" (`blog/deconstructing-type-parameters`), "Generic interfaces" (`blog/generic-interfaces`), "Go 1.27 Release Notes" (`doc/go1.27`, generic methods); the Go spec, "Type parameter declarations".
- **Prerequisites:** Tasks 10 and 13.

**Task 16 · 04 `go-iterators`**
- **Chapters:**
  1. range over a function (Go 1.23): `iter.Seq[V]` and `iter.Seq2[K, V]`, a hand-written iterator with `yield`;
  2. early exit: `break` makes `yield` return false, and an iterator that keeps going panics (shown, run mode);
  3. the standard iterators: `slices.All`, `slices.Values`, `maps.Keys`, `slices.Collect`, `slices.Sorted`, `strings.SplitSeq`;
  4. pull iterators: `iter.Pull`, `next` and `stop`, and why `stop` must be called;
  5. extra: iterators over a custom collection (a tree), and laziness compared with building a slice.
- **Traps:** an iterator that ignores `yield`'s result. **Incidents:** a goroutine leak from a pull iterator never stopped; a memory spike from collecting a whole result set before filtering.
- **See it in:** no Lambdaria link. Compare: the lazy iterator chains in `crates/content/src/check.rs`.
- **Reference:** Go docs "Range Over Function Types" (`blog/range-functions`), "Go 1.23 Release Notes" (`doc/go1.23`); pkg.go.dev `iter`, `slices`, `maps`; the Go spec, "For statements with range clause".
- **Prerequisites:** Tasks 14 and 15.

**Task 17 · boss `go-aliased-slice`.** It requires Tasks 13–16.

#### Island 4 · `go-errors`

**Delivery:** Tasks 18–21 ship together as one PR pair (one island per PR).

**Task 18 · 01 `go-errors-as-values`**
- **Chapters:**
  1. the `error` interface, `errors.New`, returning `(T, error)` with the zero value, `if err != nil` right after the call;
  2. `fmt.Errorf` with context, error messages in lowercase without punctuation, and what goes into a message;
  3. sentinel errors (`io.EOF`, `var ErrNotFound = errors.New(...)`), and comparing them;
  4. handle an error once: log it or return it, never both; errors ignored with `_` and what `go vet`/linters say;
  5. extra: "errors are values": reducing repetition with an error-carrying type, as the Go blog shows.
- **Traps:** an error assigned and never checked. **Incidents:** the same failure logged five times up the stack; a half-written file after an ignored write error.
- **See it in:** no Lambdaria link. Compare: `Result` and `?` in the C1 master `rust-question-mark-and-conversions`, and `ExitCode` in `crates/content/src/main.rs`.
- **Reference:** Go docs "Error handling and Go" (`blog/error-handling-and-go`), "Errors are values" (`blog/errors-are-values`), "Effective Go" (`doc/effective_go`, errors); pkg.go.dev `errors`.

**Task 19 · 02 `go-wrapping-and-inspecting-errors`**
- **Chapters:**
  1. wrapping with `%w`, the chain, `errors.Unwrap`, and `%v` when the cause must stay private;
  2. `errors.Is` for sentinels, `errors.As` and `errors.AsType` (Go 1.26) for custom error types;
  3. custom error types with fields, the typed-nil trap (a function returning a nil `*MyErr` as `error`), and vet's warning on `%w` with a pointer to an error type (Go 1.27, vet mode);
  4. `errors.Join` and multiple wrapped errors (`%w` twice);
  5. extra: error-type design for a library (exported sentinels vs types vs behavior interfaces).
- **Traps:** a function whose `return nil` returns a typed nil pointer. **Incidents:** `err == ErrNotFound` that stopped matching after someone added wrapping; an internal SQL message leaked to an API client through `%w` (`nature = "security"`).
- **See it in:** no Lambdaria link. Compare: `crates/content/src/error.rs` (`thiserror` enums with sources) and the C1 master `rust-error-types`.
- **Reference:** Go docs "Working with Errors in Go 1.13" (`blog/go1.13-errors`), "Go 1.26 Release Notes" (`doc/go1.26`, `errors.AsType`), "Go 1.27 Release Notes" (`doc/go1.27`, vet); pkg.go.dev `errors`, `fmt`.
- **Prerequisites:** Tasks 10 and 18.

**Task 20 · 03 `go-defer-panic-recover`**
- **Chapters:**
  1. `defer`: runs when the function returns, last-in first-out, arguments evaluated at the `defer` (printed order);
  2. `defer f.Close()` right after opening, checking the error of `Close` on a write (named result), and `defer` in a loop that holds every file until the function ends;
  3. `panic` for bugs (an impossible state), the panic output and exit status 2, `recover` in a deferred function, and turning a panic into an error at an API boundary;
  4. a panic in a goroutine kills the program; `recover` only works in the same goroutine; `log/slog` with attributes for errors;
  5. extra: `runtime.Goexit` and `os.Exit` skip or run deferred calls differently, and `errgroup` as the way forward (island 5).
- **Traps:** a `recover` called outside a deferred function. **Incidents:** "too many open files" from `defer` inside a loop; a whole server down after a panic in a background goroutine.
- **See it in:** no Lambdaria link. Compare: `Drop` in the C1 master `rust-smart-pointers`, and `panic!` vs `Result` in `rust-panic-vs-result`.
- **Reference:** Go docs "Defer, Panic, and Recover" (`blog/defer-panic-and-recover`), "Effective Go" (`doc/effective_go`, defer, panic, recover); the Go spec, "Defer statements", "Handling panics"; pkg.go.dev `log/slog`.
- **Prerequisite:** Task 18.

**Task 21 · boss `go-ignored-error`.** It requires Tasks 18–20.

#### Island 5 · `go-concurrency`

**Delivery:** Tasks 22–26 ship together as one PR pair (one island per PR).

**Task 22 · 01 `go-goroutines-and-sync`**
- **Chapters:**
  1. `go f()`: `main` does not wait (a goroutine whose output never appears); `sync.WaitGroup` and `WaitGroup.Go` (Go 1.25); results gathered, then printed in order;
  2. a data race on a counter, found by the race detector (race mode, if kept; otherwise its report as `text`), and why the lost update is explained, not printed;
  3. `sync.Mutex`, `RWMutex`, `defer mu.Unlock()`, and `sync/atomic` types (`atomic.Int64`);
  4. `sync.Once`, `OnceValue`, and `sync.Map` (and why a mutex and a map are usually clearer);
  5. extra: the Go memory model as an idea (happens-before), and "share memory by communicating".
- **Traps:** `wg.Add` called inside the goroutine. **Incidents:** lost updates in a request counter under load; a deadlock from locking the same mutex twice.
- **See it in:** no Lambdaria link. Compare: Lambdaria's server keeps shared state in one task per room (`crates/server/src/room.rs`, ADR 010); the C1 master `rust-threads-send-sync`.
- **Reference:** Go docs "Data Race Detector" (`doc/articles/race_detector`), "The Go Memory Model" (`ref/mem`), "Share Memory By Communicating" (`blog/codelab-share`), "Go 1.25 Release Notes" (`doc/go1.25`, `WaitGroup.Go`); pkg.go.dev `sync`, `sync/atomic`.
- **Prerequisites:** Tasks 9 and 20.

**Task 23 · 02 `go-channels-and-select`**
- **Chapters:**
  1. unbuffered channels: a send waits for a receive; a goroutine and a channel as a handoff;
  2. buffered channels, `close`, `for v := range ch`, the `v, ok` receive, and directional types (`chan<-`, `<-chan`);
  3. `select`, `default`, a nil channel that disables a case, and `time.After` (timers are synchronous channels, Go 1.27);
  4. the deadlock: `fatal error: all goroutines are asleep - deadlock!` (run mode, normalized), and a send on a closed channel panics;
  5. extra: channels vs mutexes, and when a channel is the wrong tool.
- **Traps:** a receiver that closes the channel while a sender still sends. **Incidents:** a program frozen with a full buffered channel and no reader; a `select` in a loop with `default` that burned a CPU core.
- **See it in:** no Lambdaria link. Compare: Tokio channels and `tokio::select!` in `crates/server/src/ws.rs`, and the C1 master `rust-channels`.
- **Reference:** the Go spec (`ref/spec`), sections "Channel types", "Send statements", "Select statements"; Go docs "Effective Go" (`doc/effective_go`, channels), "Go Concurrency Patterns: Timing out, moving on" (`blog/go-concurrency-patterns-timing-out-and`), "Concurrency is not parallelism" (`blog/concurrency-is-not-parallelism`).
- **Prerequisite:** Task 22.

**Task 24 · 03 `go-context-and-cancellation`**
- **Chapters:**
  1. `context.Context` as the first parameter, `context.Background`, `WithCancel` and `defer cancel()`;
  2. `WithTimeout` and `WithDeadline` (the 20× margin of the Global Constraints), `ctx.Err()`, `WithCancelCause` and `context.Cause`;
  3. `ctx.Done()` in a `select`, goroutine leaks (a goroutine blocked forever on a send), counted with `runtime.NumGoroutine` before and after;
  4. the `goroutineleak` profile (Go 1.27) finding the leak (its count printed, the profile shown as `text`), and `context.AfterFunc`;
  5. extra: context values (request ids, not parameters), and `context.WithoutCancel`.
- **Traps:** a `context.WithTimeout` whose `cancel` is never called. **Incidents:** goroutine count climbing until the process ran out of memory; calls to a slow dependency that kept running after the client left.
- **See it in:** no Lambdaria link. Compare: the timeouts and limits in `crates/server/src/limit.rs`.
- **Reference:** Go docs "Go Concurrency Patterns: Context" (`blog/context`), "Go Concurrency Patterns: Pipelines and cancellation" (`blog/pipelines`), "Go 1.27 Release Notes" (`doc/go1.27`, goroutine leak profile); pkg.go.dev `context`, `runtime/pprof`.
- **Prerequisite:** Task 23.

**Task 25 · 04 `go-concurrency-patterns`**
- **Chapters:**
  1. a worker pool: N goroutines reading jobs from a channel, results collected and sorted before printing;
  2. pipelines and fan-out/fan-in, each stage closing its output, and cancellation through the context;
  3. `errgroup.WithContext`: the first error cancels the rest; `SetLimit` bounds concurrency (`golang.org/x/sync`);
  4. semaphores (a buffered channel, `x/sync/semaphore`), bounded queues and backpressure;
  5. extra: graceful shutdown of a worker pool, and `singleflight` as an idea.
- **Traps:** a pool that starts one goroutine per item with no bound. **Incidents:** a batch that opened 10,000 database connections at once; a pipeline stuck because a stage returned early without draining its input.
- **See it in:** no Lambdaria link. Compare: Tokio tasks and `JoinSet`, named as an idea, and the C1 master `rust-async-tokio` (if it exists by then).
- **Reference:** Go docs "Go Concurrency Patterns: Pipelines and cancellation" (`blog/pipelines`), "Advanced Go Concurrency Patterns" (`blog/io2013-talk-concurrency`); pkg.go.dev `golang.org/x/sync/errgroup`, `golang.org/x/sync/semaphore`.
- **Prerequisites:** Tasks 19 and 24.

**Task 26 · boss `go-leaked-goroutine`.** It requires Tasks 22–25.

#### Island 6 · `go-backend`

**Delivery:** Tasks 27–31 ship together as one PR pair (one island per PR).

**Task 27 · 01 `go-net-http-servers`**
- **Chapters:**
  1. `http.Handler` and `HandlerFunc`, a handler called in-process with `httptest.NewRecorder`;
  2. `ServeMux` patterns (Go 1.22): `GET /items/{id}`, `r.PathValue`, the automatic 405, most specific pattern wins;
  3. middleware as `func(http.Handler) http.Handler`: request ids, logging with `slog` without secrets, recovering panics;
  4. server timeouts (`ReadHeaderTimeout`, `ReadTimeout`, `WriteTimeout`, `IdleTimeout`), `http.MaxBytesReader`, and the zero-timeout default;
  5. extra: `ListenAndServe` (shown, not run), HTTP/2, and why Go services rarely need a framework.
- **Traps:** an `http.Server` without any timeout. **Incidents:** connections held open by slow clients until the server ran out of file descriptors; a handler that wrote a status after the body.
- **See it in:** no Lambdaria link. Compare: Lambdaria's Axum routes in `crates/server/src/content/routes.rs`.
- **Reference:** Go docs "Routing Enhancements for Go 1.22" (`blog/routing-enhancements`); pkg.go.dev `net/http`, `net/http/httptest`, `log/slog`.
- **Prerequisites:** core `http-rest`; Tasks 10, 14 and 24.

**Task 28 · 02 `go-json-encoding`**
- **Chapters:**
  1. `json.Marshal` and `Unmarshal`, exported fields only, struct tags (`json:"name"`), `omitempty` vs `omitzero`;
  2. decoding requests: `json.NewDecoder(r.Body)`, `DisallowUnknownFields`, unknown and missing fields, numbers into `any` as `float64`;
  3. custom `MarshalJSON`/`UnmarshalJSON`, a tagged union of messages with a `type` field;
  4. Go 1.27: `encoding/json` now runs on the `json/v2` implementation (error texts may differ), and the new `encoding/json/v2` with stricter defaults (duplicate names, invalid UTF-8);
  5. extra: validating after decoding, and versioned messages that keep old clients working.
- **Traps:** a lowercase field silently missing from the JSON. **Incidents:** a request with a misspelled field accepted and ignored; an ID above 2^53 that lost precision in a client.
- **See it in:** no Lambdaria link. Compare: the tagged, versioned envelope in `crates/shared/src/protocol.rs` (ADR 002).
- **Reference:** Go docs "JSON and Go" (`blog/json`), "A new experimental Go API for JSON" (`blog/jsonv2-exp`), "Go 1.27 Release Notes" (`doc/go1.27`, `encoding/json/v2`); pkg.go.dev `encoding/json`, `encoding/json/v2`.
- **Prerequisites:** Tasks 6 and 9.

**Task 29 · 03 `go-postgres-with-pgx`**
- **Chapters:**
  1. `pgxpool.New` from `DATABASE_URL`, `Ping`, closing the pool;
  2. placeholders (`$1`) vs SQL built with `fmt.Sprintf`, and SQL injection; `QueryRow` and `Scan`, `pgx.ErrNoRows`;
  3. `Query` and `pgx.CollectRows` with `RowToStructByName`; transactions with `pgx.BeginFunc` and rollback when the function returns an error;
  4. context deadlines on queries; the N+1 of one query per item vs one query with `= ANY($1)` (statements counted, deterministic);
  5. extra: `database/sql` with a driver as the standard alternative, migrations as an idea, and pool sizing.
- **Traps:** a query built with `fmt.Sprintf` from input (`nature = "security"`). **Incidents:** a pool exhausted by rows never closed; a log of 101 queries for one page.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/db.rs` and `crates/server/migrations/` (ADR 022).
- **Reference:** pkg.go.dev `github.com/jackc/pgx/v5`, `github.com/jackc/pgx/v5/pgxpool`; Go docs "Tutorial: Accessing a relational database" (`doc/tutorial/database-access`); PostgreSQL docs "PREPARE".
- **Prerequisites:** core `relational-sql`, `transactions-acid` and `orm-jpa-n1`; Tasks 19 and 24.

**Task 30 · 04 `go-websockets-and-shutdown`**
- **Chapters:**
  1. a WebSocket endpoint with `websocket.Accept`, a client with `websocket.Dial` against `httptest.NewServer`, one message each way;
  2. a room: a set of connections behind a mutex, broadcasting, and removing a connection when it closes;
  3. a slow client: a per-connection write timeout and a bounded send channel, and dropping the client instead of stalling the room; read limits (`SetReadLimit`);
  4. graceful shutdown: `signal.NotifyContext`, `http.Server.Shutdown` with a deadline, closing WebSockets with a status code;
  5. extra: rate limits per connection (a token bucket with an injected clock), and origin checks.
- **Traps:** a broadcast loop that writes to every client while holding the room's lock. **Incidents:** one slow client stalling a broadcast for everyone; memory growth from connections never removed after a disconnect.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/ws.rs`, `crates/server/src/room.rs` and `crates/server/src/limit.rs`.
- **Reference:** pkg.go.dev `github.com/coder/websocket`, `net/http` (`Server.Shutdown`), `os/signal` (`NotifyContext`).
- **Prerequisites:** Tasks 25 and 27.

**Task 31 · boss `go-timeoutless-server`.** It requires Tasks 27–30.

#### Island 7 · `go-testing-and-tooling`

**Delivery:** Tasks 32–36 ship together as one PR pair (one island per PR).

**Task 32 · 01 `go-modules-and-toolchains`**
- **Chapters:**
  1. `go.mod` line by line (`module`, `go`, `toolchain`, `require`, `// indirect`, `tool`), shown as `text`; `go get` and `go mod tidy` shown;
  2. `go.sum` and the checksum database: what a hash mismatch means; a runnable example reads its own build info (`runtime/debug.ReadBuildInfo`) and prints the module versions;
  3. minimal version selection, semantic import versioning (`/v2` in the path), and upgrading on purpose;
  4. toolchains: the `go` line vs the `toolchain` line, `GOTOOLCHAIN`, and how the go command fetches a newer toolchain;
  5. extra: `govulncheck`, `go work` for multi-module work, and the supply chain (typosquatting, the module proxy).
- Commands and `go.mod` files are shown without an output (Global Constraints).
- **Traps:** a `go.sum` left out of the repository. **Incidents:** a CI build that broke when a dependency's new major version was imported by path; a vulnerable module found months late.
- **See it in:** no Lambdaria link. Compare: the root `Cargo.toml` and `Cargo.lock` (ADR 001), and this track's own pins in `crates/content/data/go-examples/` (Task 1).
- **Reference:** Go docs "Go Modules Reference" (`ref/mod`), "Managing dependencies" (`doc/modules/managing-dependencies`), "Go Toolchains" (`doc/toolchain`), "Go Vulnerability Management" (`doc/security/vuln`), "Tutorial: Find and fix vulnerable dependencies with govulncheck" (`doc/tutorial/govulncheck`).
- **Prerequisite:** Task 6.

**Task 33 · 02 `go-testing-basics`**
- **Chapters:**
  1. a test file, `TestXxx(t *testing.T)`, `t.Errorf` vs `t.Fatalf`, and the `go test -v` report (test mode);
  2. table-driven tests with named cases and subtests (`t.Run`), `-run` to pick one;
  3. `t.Helper`, `t.Cleanup`, `t.TempDir`, `t.Parallel` and its pitfalls;
  4. testable examples: `ExampleXxx` with `// Output:` checked by `go test`, as documentation that cannot rot;
  5. extra: coverage (`-cover`) as an idea, and `TestMain`.
- **Traps:** a helper without `t.Helper` that reports the wrong line. **Incidents:** a test that passed because it compared a value with itself; a parallel subtest that read a loop variable in an old module.
- **See it in:** no Lambdaria link. Compare: `crates/content/tests/` and Rust's `#[test]` with `assert_eq!`.
- **Reference:** Go docs "Add a test" (`doc/tutorial/add-a-test`), "Using Subtests and Sub-benchmarks" (`blog/subtests`), "Testable Examples in Go" (`blog/examples`), "The cover story" (`blog/cover`); pkg.go.dev `testing`.
- **Prerequisite:** Task 18.

**Task 34 · 03 `go-test-doubles-and-httptest`**
- **Chapters:**
  1. interfaces as seams: a small interface for a dependency and a hand-written fake (no mocking library);
  2. `httptest.NewServer` for an HTTP client under test, and `httptest.NewRecorder` for handlers;
  3. fake time with `testing/synctest`: `synctest.Test`, `synctest.Wait`, `synctest.Sleep` (Go 1.27), a timeout tested without waiting, and `httptest.NewTestServer` on the fake network (Go 1.27);
  4. golden files under `t.TempDir()`, and an injected clock where `synctest` does not fit;
  5. extra: flaky tests (real sleeps, shared state, map order) and how to find them (`-count`, `-shuffle on`).
- **Traps:** a test that waits with `time.Sleep` for a goroutine. **Incidents:** a suite that took 4 minutes because of sleeps; a test that depended on map iteration order and failed one run in ten.
- **See it in:** no Lambdaria link. Compare: the injected clock in `crates/server/src/clock.rs` and `KeySource` in `crates/server/src/receipt.rs`.
- **Reference:** Go docs "Testing concurrent code with testing/synctest" (`blog/synctest`), "Testing Time (and other asynchronicities)" (`blog/testing-time`), "Go 1.27 Release Notes" (`doc/go1.27`, `synctest.Sleep`, `httptest.NewTestServer`); pkg.go.dev `net/http/httptest`, `testing/synctest`.
- **Prerequisites:** Tasks 24, 27 and 33.

**Task 35 · 04 `go-fuzzing-vet-and-ci`**
- **Chapters:**
  1. a fuzz test: `FuzzXxx(f *testing.F)`, seeds with `f.Add`, run as a normal test (test mode), and a seed that finds a bug;
  2. `go test -fuzz` explained (mutation, the corpus in `testdata/fuzz`, how a failing input becomes a regression test), output shown as `text`;
  3. `go vet` (vet mode): printf, copylocks, loopclosure, the analyzers `go test` runs by default (with `stdversion` in Go 1.27);
  4. `gofmt -l`, `go fix` modernizers, and a CI pipeline (vet, tests with `-race`, `govulncheck`), YAML shown, not run;
  5. extra: third-party linters (staticcheck, golangci-lint) as ideas, and `go doc -ex` (Go 1.27).
- **Traps:** a `Printf` with the wrong verb that compiles. **Incidents:** a parser crash found by fuzzing after it reached production; a race that CI never saw because tests ran without `-race`.
- **See it in:** no Lambdaria link. Compare: `.github/workflows/ci.yml` (fmt, clippy with `-D warnings`, tests).
- **Reference:** Go docs "Go Fuzzing" (`doc/security/fuzz`), "Tutorial: Getting started with fuzzing" (`doc/tutorial/fuzz`), "Using go fix to modernize Go code" (`blog/gofix`), "Go 1.27 Release Notes" (`doc/go1.27`, vet and go doc); pkg.go.dev `cmd/vet`, `testing`.
- **Prerequisites:** Tasks 22 and 33.

**Task 36 · boss `go-sleepy-test`.** It requires Tasks 32–35.

#### Island 8 · `go-runtime`

**Delivery:** Tasks 37–41 ship together as one PR pair (one island per PR).

**Task 37 · 01 `go-scheduler-and-goroutine-stacks`**
- **Chapters:**
  1. G, M and P: goroutines multiplexed on OS threads; `GOMAXPROCS` and its container-aware default (Go 1.25), explained, never printed;
  2. goroutine stacks start small and grow; deep recursion and the `goroutine stack exceeds` fatal error (run mode, normalized);
  3. reading a goroutine dump: `GOTRACEBACK=all` on a deadlocked program (normalized), states (`chan receive`, `semacquire`), and pprof labels in tracebacks (Go 1.27);
  4. preemption, blocking syscalls and cgo, and why a million goroutines fit in memory (counted, not timed);
  5. extra: the execution tracer and the flight recorder (Go 1.25) as ideas.
- **Traps:** a hand-set `GOMAXPROCS` that ignores the container's CPU limit. **Incidents:** a dump with 50,000 goroutines in `chan send`; a service throttled because it saw the host's CPUs, not the container's.
- **See it in:** no Lambdaria link. Compare: Tokio's worker threads in `crates/server/src/main.rs` (`#[tokio::main]`).
- **Reference:** Go docs "Container-aware GOMAXPROCS" (`blog/container-aware-gomaxprocs`), "Diagnostics" (`doc/diagnostics`), "More powerful Go execution traces" (`blog/execution-traces-2024`), "Flight Recorder in Go 1.25" (`blog/flight-recorder`); pkg.go.dev `runtime`, `runtime/debug`.
- **Prerequisite:** Task 23.

**Task 38 · 02 `go-escape-analysis-and-allocations`**
- **Chapters:**
  1. stack vs heap, and `go build -gcflags=-m` (escape-analysis mode): `does not escape`, `escapes to heap`, `moved to heap`;
  2. what escapes: a returned pointer, a value stored in an interface, a closure that outlives its function, a slice of unknown size;
  3. counting allocations: `testing.AllocsPerRun` in a test (a deterministic number), before and after preallocation;
  4. `sync.Pool` for short-lived buffers, and why it is not a cache;
  5. extra: inlining (`can inline`), size-specialized allocation in Go 1.27, and profile-guided optimization as an idea.
- **Traps:** a pointer returned "for speed" that moves a small struct to the heap. **Incidents:** a JSON hot path that allocated per field; a `sync.Pool` used as a cache that lost its entries after every GC.
- **See it in:** no Lambdaria link. Compare: Rust's explicit `Box` in the C1 master `rust-smart-pointers`, where the heap is opt-in.
- **Reference:** Go docs "A Guide to the Go Garbage Collector" (`doc/gc-guide`, eliminating heap allocations), "Profile-guided optimization" (`doc/pgo`), "Go 1.27 Release Notes" (`doc/go1.27`, faster memory allocation); pkg.go.dev `testing` (`AllocsPerRun`), `sync` (`Pool`).
- **Prerequisites:** Tasks 8 and 33.

**Task 39 · 03 `go-garbage-collector`**
- **Chapters:**
  1. a tracing collector: roots, mark and sweep, running concurrently with the program; `runtime.GC()` and `MemStats.NumGC` (a count after forced collections);
  2. the Green Tea collector (default since Go 1.26), and what the pacer does;
  3. `GOGC` and `GOMEMLIMIT`, explained with the GC guide's model; setting a memory limit in a container;
  4. `weak.Pointer` for caches, `runtime.AddCleanup` instead of `runtime.SetFinalizer`, and `unique.Make` for interning;
  5. extra: memory leaks in a GC language (a global map, a sub-slice holding a big array, a leaked goroutine).
- **Traps:** a sub-slice of a large buffer kept in a long-lived map. **Incidents:** an out-of-memory kill in a container with no `GOMEMLIMIT`; a cache that grew forever because it held strong references.
- **See it in:** no Lambdaria link. Compare: `Rc` and `Weak` in the C1 master `rust-smart-pointers`. Cross-track: the Java track's `jvm-gc`, which explains a generational tracing collector, as a contrast with Go's non-generational one.
- **Reference:** Go docs "A Guide to the Go Garbage Collector" (`doc/gc-guide`), "The Green Tea Garbage Collector" (`blog/greenteagc`), "From unique to cleanups and weak: new low-level tools for efficiency" (`blog/cleanups-and-weak`), "New unique package" (`blog/unique`); pkg.go.dev `runtime`, `weak`, `unique`.
- **Prerequisite:** Task 38.

**Task 40 · 04 `go-profiling-and-benchmarks`**
- **Chapters:**
  1. measure first: `BenchmarkXxx(b *testing.B)` with `b.Loop()` (Go 1.24), run with a fixed `-benchtime <N>x` and `-benchmem` (benchmark mode, if kept): the lesson reads `allocs/op`, never `ns/op` or the exact `B/op`;
  2. comparing versions: `benchstat` and why a single run proves nothing (shown as `text`);
  3. `pprof`: CPU and heap profiles from a test (`-cpuprofile`, `-memprofile`), `go tool pprof -top` output shown as `text`; `net/http/pprof` and its security (`nature = "security"` trap material);
  4. complexity wins: `strings.Builder` vs `+=`, a map lookup vs a slice scan, with allocation and operation counts;
  5. extra: profile-guided optimization (`default.pgo`), and the goroutine and block profiles.
- If benchmark mode was dropped in Task 1, chapter 1 shows the benchmark output as a `text` block and its runnable example prints `testing.AllocsPerRun` counts instead.
- **Traps:** a benchmark whose result is optimized away (the reason `b.Loop` exists). **Incidents:** an endpoint that turned quadratic as the input grew; `/debug/pprof` exposed on a public port.
- **See it in:** no Lambdaria link. Compare: the `.wasm` size step of `.github/workflows/ci.yml` (ADR 037), the same habit of measuring what ships.
- **Reference:** Go docs "Profiling Go Programs" (`blog/pprof`), "More predictable benchmarking with testing.B.Loop" (`blog/testing-b-loop`), "Diagnostics" (`doc/diagnostics`), "Profile-guided optimization" (`doc/pgo`); pkg.go.dev `testing`, `runtime/pprof`, `net/http/pprof`.
- **Prerequisites:** Tasks 13, 27 and 38.

**Task 41 · boss `go-heap-escapee`.** It requires Tasks 37–40.

### Tasks 42–65 and 68–72: Go variants of the core (Conteúdo; QA Conteúdo)

The format already exists (ADR 035, C1 Tasks 3 and 4), so these need only Task 1 on `main`. They start after island 8's boss (Task 41) is merged, so the track is complete first (choice 6). One task is one batch of 3–5 masters of one core island, in the core's order, as one PR pair. Bound chapters come from `docs/content-tagging-c0.md`.

**Procedure (every batch):**
- [ ] **Step 1: Neutral chapters.**
  - For each Java code block of an `example` or `idea` file, add a `go` variant in PT and EN, with its own file name, command and deps (pin names), its real output, and notes on the same teaching lines (ADR 035: `[[chapters.files.variants]]` with `track = "go"`, and an info string `go name=<file>`).
  - The Go program teaches the same point, in idiomatic Go (Review Focus 6). It does not need the Java one's line count. PT and EN Go copies have the same line count as each other.
  - A Java example about a JVM-only fact (GC tuning flags, `BigDecimal` scale rules) gets the Go way of the same idea, not a port of the JVM API; where no Go counterpart teaches the point, the block gets no variant and the existing notice shows.
  - Blocks in `sql`, `yaml`, `bash` and other non-track languages are shown to every track and get no variant.
  - A core example whose needs are not in the Go pin table (for example a JWT library) waits for a Dev pin PR, or uses the standard library (`crypto/hmac`, `crypto/sha256`, `crypto/pbkdf2`, `crypto/rand`) when that teaches the same point. The Tech Lead checks the batch's deps and files the pin PR before delegating the batch.
- [ ] **Step 2: Language-bound chapters.** Write a Go chapter variant (ADR 035: `[[chapters.variants]]`, a `# Title {track=go}` heading): own title, summary, idea, examples, notes and slots, about the Go way of doing the same thing. Examples:
  - money as `int64` minor units, and `math/big` (`big.Rat`, `big.Int.Divide` with rounding modes in Go 1.27) where exact division matters; Go's standard library has no decimal type;
  - plain pgx queries for the N+1 chapter (a query per row vs `= ANY($1)` or a join), since Go services rarely use an ORM;
  - unsigned integer wraparound for the rolling-hash chapter (arithmetic modulo 2^64 is defined in Go), and `math/bits` for the bit chapters;
  - `slices`, `maps`, `container/heap` and `sort` for the collections chapters;
  - goroutines and channels next to Java threads for the concurrency chapters.

  Its questions are new ids tagged `go`.
- [ ] **Step 3: Quiz.**
  - Every question, trap and incident with Java code gets a same-id `go` variant (ADR 035), in PT and EN, with `name` set where the file name differs.
  - A question tagged `java` only because its code is SQL, YAML or shell, and which needs no Java to answer, may have been retagged `neutral` in C1–C4. If none has reached that batch, the retag is done here, listed in the PR with its reason, and the others reuse it.
- [ ] **Step 4:** Run `run-examples --track go --only core/<island>` (PT and EN), `check content`, `check-quiz` (per track, no baseline writes) and `pair`.
- [ ] **Step 5: Commits.** `feat(content): core <island> <NN–NN> in Go` in each repository.

**Done when (every batch):**
- All three CIs are green (a core PR runs every examples job, because it touches `content/core/`), and the per-track gap and length checks for `go` pass with no baseline entry.
- QA Conteúdo plays one chapter of the batch on staging as a Go account and as a Java account. The Go account sees the Go file names, code and questions. The Java account sees no change. Where the batch's core masters already have Rust, Kotlin, Python or JS/TS variants, those accounts see no change either.
- QA Conteúdo reviews the `pair` sample.
- Not visual.
- If a batch's PR goes over about 30k words, the Tech Lead splits it before delegating.

| Task | Core island | Masters (NN) | Bound chapters to write in Go | Notes |
|---|---|---|---|---|
| 42 | Networking + AI | networking 01–03, ai 01–02 | 2 (networking 02, 03) | first batch: the Tech Lead reviews it before the next starts; `net` and `net/http` |
| 43 | Algorithms | 01–04 | about 7 (`algo-java`, `algo-binary-search`, `algo-memory`) | `algo-java` follows C1 open question 2; `slices.BinarySearch`, midpoint overflow on fixed `int`, slice and struct layout |
| 44 | Algorithms | 05–08 | about 4 | `algo-recursion`: growable stacks and the 1 GB stack limit; `algo-hash`: randomized map seeds and Swiss tables |
| 45 | Algorithms | 09–12 | 0 | |
| 46 | Algorithms | 13–15 | about 4 (`algo-concurrent`) | goroutines, channels and `sync` next to Java threads |
| 47 | Algorithms | 16–17 | about 6 (`algo-rolling-hash`, `algo-collections`) | `uint64` wraparound; `slices`, `maps`, `container/heap` |
| 48 | Algorithms | 18–21 | 0 | |
| 49 | Algorithms | 22–25 | about 6 (`coding-bits`, `coding-practical-java`) | `math/bits`, `&^`, shifts on signed vs unsigned |
| 50 | Delivery | 01–05 | about 3 (`testing`, `containers-12-factor`) | `testing` uses `go test` with table tests; containers: static binaries with `CGO_ENABLED=0` and a minimal image |
| 51 | Delivery | 06–09 | 0 | |
| 52 | Data | 01–04 | about 6 (`transactions-acid`, `orm-jpa-n1`) | pgx transactions; the Go N+1 chapter uses plain pgx queries |
| 53 | Data | 05–08 | about 1 | |
| 54 | HTTP & Security | 01–05 | 0 | |
| 55 | HTTP & Security | 06–10 | 1 (`cors-csp`) | a CORS and CSP middleware in plain `net/http` |
| 56 | Scale & Observability | 01–03 | 2 | `log/slog`, `expvar` and pprof as ideas |
| 57 | Scale & Observability | 04–06 | 1 | |
| 58 | Architecture | 01–04 | 0 | |
| 59 | Architecture | 05–08 | 1 (`real-time`) | coder/websocket |
| 60 | Architecture | 09–11 | 0 | |
| 61 | Fintech | 01–04 | about 4 (`fin-money`) | `int64` minor units and `math/big` |
| 62 | System Design | 01–04 | 0 | |
| 63 | System Design | 05–08 | 0 | |
| 64 | Career | 01–05 | 0 | |
| 65 | Career | 06–09 | 2 (`project-service`, `project-platform`) | `net/http` services |
| 68 | Networking + AI | networking 04, ai 03–05 | 0 | map iteration order is random: sort the keys before printing, and before picking the best pair in the tokenizer |
| 69 | Architecture | 14–17 | 0 | small interfaces defined by the consumer; no inheritance, so the substitution example uses an interface and embedding |
| 70 | Architecture | 18–20 | 0 | an interface with an unexported method for the sealed type, and no type switch (the example teaches polymorphism); durable steps as `func() string` |
| 71 | Data | 09–12 | 0 | sort the keys before printing any map; `slices` and `maps` |
| 72 | Delivery + Scale & Observability | delivery 10, scale-observability 07–08 | 0 | hand-written doubles as small structs; `fmt` has no thousands separator, so a short helper |

**Tasks 68–72** cover the core masters with Java code that no batch above lists, because the core grew after the table was written. They keep new numbers so that no existing task changes its number; they run after Task 65 and before the close (Task 67). None of these masters has a language-bound chapter on `main` on 2026-12-24, and their Java examples use only the JDK, so no batch is expected to need a pin PR.

**No variant needed:** `http-security` 11–13, `architecture` 12–13, `career` 10–12 and `linux` 01–08 have no Java code and no question tagged `java` on `main` on 2026-12-24, so they get no variant.

The counts are read from the C0 tagging table, as in C1–C3. The Conteúdo bot confirms them at the start of each batch.

**Reference:** none (content only). The study note for these tasks points to ADR 035.

### Task 66: Go highlighter in the client IDE (Dev; visual: QA Lambdaria + Designer)

**Gate:** C1 Task 68 (the Rust highlighter) is merged, so the tokenizer tables and their shape are settled once, and C3 Task 66 (the Python highlighter) has shown the pattern for a second language. It may run any time after C1 Task 68, in parallel with the content; nothing in C5 waits for it. Until it merges, Go code shows as plain text, which is the current behavior for unknown languages.

**Files:** `crates/client/src/ui/ide/highlight.rs` and its tests (and the module comment that lists the colored languages).

**Behavior:**
- `"go"` maps to a Go tokenizer (`golang` is not an info string the format accepts, so it is not mapped): the 25 keywords, `//` line comments and `/* */` block comments, interpreted strings with escapes, raw strings in backticks across lines, rune literals (`'a'`, `'\n'`), numbers with `_`, `0x`, `0o`, `0b` and imaginary suffixes, and the predeclared `nil`, `true`, `false` and `iota` as keywords. Predeclared types and functions (`int`, `string`, `error`, `len`, `append`, `make`) stay plain, as Java's `String` does.
- It uses the existing token classes and colors (`Kind`), so no new color is introduced.
- The tokenizer is written as data (a keyword table and `Rules` flags), reusing the existing scanner where possible.

- [ ] **Step 1: Failing tests.**
  - `go_keywords`;
  - `go_predeclared_constants_are_keywords`;
  - `go_line_and_block_comments`;
  - `go_raw_string_spans_lines`;
  - `go_rune_literal`;
  - `go_numbers_with_prefixes_and_underscores`;
  - `unknown_lang_stays_plain`.
- [ ] **Step 2:** Implement, then measure `gzip -9` of the release `.wasm` and state the growth in the PR (ADR 037: ceiling 1,048,576 B).
- [ ] **Step 3: Commit.** `feat(client): Go syntax highlighting in the IDE`

**Done when:**
- The tests pass, and the `.wasm` is within the ADR 037 ceiling, with its growth stated.
- QA Lambdaria and the Designer approve the same head. The Designer compares screenshots of one Go example and one Java example on staging with the M3 IDE reference. If the diff fits the lean-review rule (about 50 lines, client only), QA is skipped and only the Designer reviews, and the PR says so.

**Rust Book:** ch. 6, 8, 13.

### Task 67: Close C5 (Conteúdo for the docs PR; QA Conteúdo runs the checklist)

**Gate:** every core batch (Tasks 42–65 and 68–72) is merged. A core master with Java code that joined the core since then and is in no batch gets one first.

**Files:**
- Create `docs/manual-tests/c5-go-track.md`, the checklist below, rerun by QA Conteúdo whenever Go content changes.
- Update `content/README.md` (tree), `CHANGELOG.md`, `AGENTS.md` (if the layout table names tracks) and `docs/adr/README.md` (if the ADR 034 row text changed).
- Update `docs/superpowers/plans/2026-12-03-roadmap.md`: row 7 gains "C5 · Go: done", lets the next track in the order take the freed slot, and links the manual test.

**Staging checklist (QA Conteúdo, on the recorded SHA):**
- `/health` shows `"content":"ok"` with the new version.
- The catalog shows the Go tab with 8 islands in PT and in EN. Island 1 is open and islands 2–8 are locked for a new account.
- **A guest**, in PT and in EN:
  - plays a `go-fundamentals` chapter with a trap, an incident and every question type;
  - keeps it after a reload;
  - fights `go-shadow-declarer` (generic figure).
- **An account on the Go track:**
  - beats `go-shadow-declarer`, and `go-types-and-memory` opens;
  - plays one chapter in `go-concurrency` and one in `go-backend`, opened through the debug route or a seeded progress as the M3 checklist does;
  - opens a core master with a bound chapter (`fin-money`) and sees the Go chapter variant, Go file names and commands, and Go questions;
  - gets a Go variant in a spaced review;
  - sees Go code colored in the IDE, if Task 66 is merged;
  - if M4 Task 17 is on staging: sails to `go/go-fundamentals` from the dock, sees the generic island in the Go biome (windmills and white beaches), and the masters on their spots.
- **Accounts on the Java, Rust, Kotlin, Python and JS/TS tracks** see the same core chapters exactly as before C5.
- The `.wasm` size is within the ceiling (ADR 037); apart from Task 66, C5 changes no client code.
- The M3 checklist (core and Java) and the checklists of the closed tracks (`docs/manual-tests/c1-rust-track.md` to `c4-js-ts-track.md`, those that exist) still pass.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances.
  - `stats --content content --quiz ../lambdaria-quiz` reports the Go track (8 islands, 31 masters, 155 chapters or the reconciled number, 8 bosses) in PT and EN.
  - Every Go `output` and every core `go` variant is matched.
- [ ] **Step 2:** QA Conteúdo runs the checklist and records the SHA.
- [ ] **Step 3: Commit.** `docs: close C5 (Go track)`

**Done when:**
- All CIs are green on `main`.
- The checklist passes on the recorded SHA.
- `deploy-staging` for the merge commit is green.

---

## Order and parallel work

C5 is the fifth track in the owner's order, and it is **active now**: the owner opened it on 2026-12-13, so five content tracks run in parallel (C1 Rust, C2 Kotlin, C3 Python, C4 JS/TS, C5 Go). **The skeleton (Task 2) can go now; the islands start as soon as the Go runner (Task 1) is on `main`.** When a track closes, C6 Ruby takes the freed slot. Another parallel track beyond the five active ones is the owner's decision. QA Lambdaria reviews Tasks 1 and 66; QA Conteúdo reviews every content pair of the active tracks, oldest first.

**The Dev's queue.** Runner tasks go ahead of the Dev's milestone work (the "runner before content" rule), one at a time:
1. the M4 task in progress, finished;
2. the **CI path filter** for content-only PRs (board row 527), so each examples job runs only for its own track;
3. **C2 Task 1** (Kotlin runner);
4. **C3 Task 1** (Python runner);
5. **C4 Task 1** (JS/TS runner);
6. **C5 Task 1** (Go runner), right after C4 Task 1 is merged. Until island 1 merges, the job reports 0 examples; thanks to the path filter it costs nothing on PRs of other tracks;
7. back to the milestones;
8. C5 Task 66 (Go highlighter) whenever C1 Task 68 has merged, between milestone tasks, after C3 Task 66 if both are waiting.

| Step | Code front (Dev; QA Lambdaria) | C5 content front (Conteúdo; QA Conteúdo) | Other content fronts |
|---|---|---|---|
| 1 | CI path filter, then the C2, C3 and C4 runners. | Task 2 (skeleton) now. No outputs, so it merges on its own. | C1–C4 run. |
| 2 | C5 Task 1 (Go runner), then its review. | Waits for Task 1 (no masters before the runner is on `main`). | Continue. |
| 3 | Task 1 merged; `deploy-staging` green. Dev back to the milestones. | As soon as Task 1 is on `main`: island 1 (Tasks 3–7, one PR pair), then islands 2–8 (Tasks 8–41), one PR pair per island, in order. | Continue. |
| 4 | Pin PRs only when a C5 batch needs a module (rare). Task 66 after C1 Task 68. | Tasks 42–65 and 68–72 (core variants), after Task 41. | Core variants of their own. |
| 5 | — | Task 67, after every core batch, with QA Conteúdo. | — |

**Rules:**
- **No Go master starts before Task 1 is on `main`.** Before that, nothing would check its outputs.
- **An island merges as one PR pair, boss included.** The next island's PR opens only after the previous one is merged, so islands open in order on staging.
- **QA Conteúdo order:** one PR pair at a time, oldest first across the active tracks. When several tracks have a pair waiting, they take turns in track order, so no track starves.
- **Merge collisions.** The tracks' content PRs touch different folders, but all may touch `content/GLOSSARY.md`, `content/i18n.toml`, `content/README.md` and, in core batches, the same core masters. The second PR rebases after the first merges and reruns its checks; a core batch of one track never runs at the same time as another track's batch for the same core island.
- **A failed `deploy-staging` after a content merge comes first.** The author fixes it before anything else, and the Tech Lead tells the owner in the channel.
- **One open task per active track.** The board (`lambdaria_tasks`) has one row per task. C5 content rows have `owner = Conteúdo`: one row per island (`C5 Tasks X–Y: island N <island-id>`), one per core batch (`C5 Task <n>: core <island> <NN–NN>`) and one each for Tasks 2 and 67; the Conteúdo bot runs the active tracks in parallel, one subagent per track. Code rows (`C5 Task 1: Go runner`, `C5 Task 66: Go highlighter`) have `owner = Dev`.

## Choices made where the spec is silent

Each choice is the simplest one and easy to undo. Each one is recorded in ADR 034's Go section or in the content docs, where it applies.

1. **Every Go master and boss id starts with `go-`.** No `go-` id exists yet, and the prefix avoids clashes with the plain names listed in Global Constraints and with other tracks.
2. **8 islands with 31 masters, 5 chapters each (4 + extra), one per curriculum topic of spec 7.2, in its order.** Spec 7.2's own Go islands (goroutines, channels, interfaces, errors) are covered inside them, as "How the Go topics map" explains. `go-errors` has 3 masters, as in C1–C3.
3. **Every Go island id starts with `go-`** (`go-fundamentals`, `go-types-and-memory`, `go-collections-and-generics`, `go-errors`, `go-concurrency`, `go-backend`, `go-testing-and-tooling`, `go-runtime`). `check content` requires island ids equal to their folder name and unique across the whole tree (`docs/content-format.md`), and `fundamentals`, `errors`, `concurrency` and `backend` are already Rust island ids. Island refs are `go/go-<name>`. This is the same rule as C2's and C3's choice 3. The `topic` column keeps the plain core topic ids. The client's island palettes are keyed by the bare island id (`crates/client/src/ui/pixel.rs`, `crates/client/src/render/boss.rs`); no Go island id matches an entry there, so each gets a fallback hue picked from its id. Keying palettes by track would be a small client change, done only if the Designer asks.
4. **Each boss has 8 attacks and 4 phase 2 items**, as in C1–C3. One boss per island.
5. **Staging shows the Go tab with empty islands while C5 runs**, as C1–C3 did. Staging is pre-launch and allowlisted.
6. **Core variants come after the track.** The track is the Go player's main path, and core batches collide with the other tracks' core batches on the same files; doing the track first keeps the content fronts apart for longer.
7. **PT code uses Portuguese identifiers in ASCII, with exported names capitalized.** The C0 rule; capitalization is Go's visibility rule, so a PT exported name is `CalcularTotal`, never `calcularTotal`.
8. **The `go` command manages both the toolchain and the modules.** The `toolchain` line of the committed `go.mod` pins the exact release, and `go.sum` pins every module's bytes; a reader reproduces the setup with the same two files and a stock Go install. No extra tool (no version manager, no vendoring).
9. **Modules come from one pin table (`go.mod` with `pins.go` and `pins.toml`) plus the committed `go.sum`, and each example may import only its own pins.** An example lists pin names only, as Rust lists crate names. Adding a module is a Dev PR.
10. **No printed timings, no fuzzing runs.** Performance examples print deterministic facts (escape-analysis lines, `allocs/op`, fixed iteration counts, goroutine counts), as C1–C3 did. `ns/op` and `B/op` are normalized; `-fuzz` is never run (it is random and time-bound), and fuzz tests run on their seeds in test mode. Anything else that varies goes into the varies list with a reason.
11. **The Go runner is a dated section of ADR 034, not a new ADR.** ADR 034 already says the next tracks add a file under `run/`; a section keeps all runner rules in one place and avoids an ADR number clash with work in flight.
12. **Module operations are taught, not run.** `go get`, `go mod tidy`, `go install` and `go work` commands and `go.mod` files are shown without outputs. Running them per example would need the network and change with every release.
13. **The Atlas has no Go material to convert.** The Atlas RPG (`~/Desktop/Projetos/Pessoal/Atlas`) has no Go master or region. The Go track writes new, original masters; Task 39 links the Java track's `jvm-gc` as a cross-track contrast.
14. **Merge order: the quiz PR first, then the public PR**, as in C1–C3.
15. **Conteúdo merges its own PR pairs** after QA Conteúdo approves both heads; the Dev merges Tasks 1 and 66 after their reviewers approve.
16. **Lessons cite the Go docs by page title, the spec by section, the blog by post title, and packages by import path**, without quotes and without version-bound links.
17. **"See it in" never points at a Lambdaria file as Go.** Lambdaria has no Go code. Where a Rust file of Lambdaria shows the same idea, the task names it as a comparison, by path (every `crates/` path in this plan exists on `main` as of 2026-12-13; C1 master ids marked "if it exists by then" are checked by the author when writing); otherwise the task says "no Lambdaria link".
18. **No island map work.** Go islands use the generic island and arena of M4 Task 17, in the Go biome (windmills and white beaches, spec 6.1). An own Go island map would be a Designer and Dev task added later only if the owner asks.
19. **One file per example.** The runner writes one file per example. Test-mode examples keep the code under test in the same `_test.go` file, which Go allows; multi-package layouts are shown, not run.
20. **Normalization is applied to both sides** (actual and recorded output) for goroutine ids, addresses, paths and durations, so a lesson can paste the real captured text and a reader sees what their terminal shows, except for the normalized tokens a note explains once.
21. **`gofmt` is enforced on every Go block, and `go vet` on every example outside island 1 not in vet mode.** Unformatted Go is not idiomatic Go, and the check costs milliseconds; vet catches the bugs a lesson should never model by accident.
22. **The examples module path is `lambdaria.example/goexamples`.** A path under the reserved `.example` domain can never be fetched or collide with a real module, and compiler messages show only `command-line-arguments` or the file name, so the path never appears in an output.
23. **The runner's integration tests use the prefix `golang_`.** Cargo's test filters match substrings, and `go_` is part of existing and likely names (`cargo_...`, `algo_...`); `golang_` keeps `--ignored golang_` and `--skip golang_` exact.
24. **The highlighter is part of this plan (Task 66)**, as in C3. It is small, waits on C1 Task 68's tokenizer shape, and never blocks content.
25. **One island per PR (owner, 2026-12-13).** Tasks 3–41 keep one number per master and per boss as a checklist, but each island (its masters and its boss) is one board row, one task and one PR pair, quiz first. A PR over about 35k words per language is split by the Tech Lead before delegation, with the boss always in the island's last pair. Core variants stay in batches of 3–5 masters (Tasks 42–65 and 68–72).

## Decisions

Decided by the Tech Lead on 2026-12-13, under the owner's delegation of tracks C2–C9. None of them adds spending.

1. **Backend: the standard library's `net/http` with Go 1.22+ pattern routing, not a framework.** `ServeMux` patterns with methods and wildcards cover what Gin, Echo or Chi add for a lesson; handlers are tested in-process with `httptest`; and idiomatic Go services lean on the standard library. JSON is `encoding/json` (with Go 1.27's `encoding/json/v2` taught next to it). PostgreSQL is `github.com/jackc/pgx/v5` (MIT), the de facto driver, used directly with `pgxpool`, no ORM. WebSockets are `github.com/coder/websocket` (ISC), a small, maintained, context-aware library (the former `nhooyr.io/websocket`).
2. **Toolchain: Go 1.27, newest patch on the day Task 1 starts (1.27.5 on 2026-12-13, checked on go.dev/dl).** It is the current stable line, and it lets lessons show 1.27 features (generic methods, struct-literal field selectors, `encoding/json/v2`, the `goroutineleak` profile, `synctest.Sleep`, `httptest.NewTestServer`, `strings.CutLast`, `uuid`) next to the recent ones (range-over-func, `WaitGroup.Go`, `b.Loop`, `errors.AsType`, `new(expr)`, the Green Tea GC). The exact patch is pinned with the `toolchain` line in `go.mod`, and `go 1.27.0` sets the language version.
3. **One Go module for all examples, with a committed `go.mod` and `go.sum`.** One build list and one build cache keep the CI job short; `go.sum` pins every module's bytes through the checksum database; the per-example import check keeps `deps` honest without one module per example.
4. **Testing: the standard `testing` package only** (table tests, subtests, testable examples, fuzzing, `httptest`, `testing/synctest`), **no testify and no mocking library.** It is what the Go team and most of the standard library use, it needs no pin, and hand-written fakes behind small interfaces are the idiomatic lesson.
5. **Concurrency: goroutines, channels, `select`, `sync`, `context` and `errgroup` (`golang.org/x/sync`, BSD-3-Clause).** `errgroup` is the standard answer for "goroutines that can fail", maintained by the Go team in `x/`.
6. **Licenses: only permissive.** Direct pins are MIT (pgx), ISC (coder/websocket) and BSD-3-Clause (`x/sync`); the Go toolchain is BSD-3-Clause; every transitive module (pgx's `jackc/*` helpers, `x/text`, and the test-only modules whose `go.mod` hashes appear in `go.sum`) is MIT, BSD, ISC or Apache-2.0. Nothing is shipped: the modules exist only to produce outputs in CI.
7. **Runtime island: escape analysis (`-gcflags=-m`), the GC and pprof as deterministic facts only.** The escape-analysis output of a pinned compiler is stable text; GC lessons print counters after forced collections, never pause times; profiles and `ns/op` are shown as `text` or normalized. This keeps the "real outputs" rule without varies-list entries.
8. **Generics in the collections island**, with iterators after them, because `iter.Seq[V]` is a generic type and Go 1.27's generic methods complete the picture.
9. **No `GOEXPERIMENT` in the pins.** The experimental `simd` packages and `nojsonv2` are named as ideas only; a lesson that needs an experiment's output would add it to `files.command` through a Dev PR that extends the allowed prefixes.
10. **The Go highlighter (Task 66) is in C5 and waits for C1 Task 68**, so Rust settles the tokenizer table shape once and Go reuses it. Its size cost is checked against the ADR 037 ceiling (1 MB gzip), which the owner already set; no new budget decision is needed.
11. **Cost: US$ 0.** The `go-examples` job runs on free standard runners of the public repository, downloads are free, and the CI path filter keeps it off other tracks' PRs.

---

**ADRs changed in C5:** 034 gains the section "Go (C5 Task 1)". No new ADR.

**Owner actions:** none. No new accounts, secrets or spending. The `go-examples` job runs on free GitHub-hosted runners in the public repository; the Go toolchain and modules are free downloads; the PostgreSQL service in CI is free; and the Conteúdo bot uses the existing GitHub access to both repositories.
