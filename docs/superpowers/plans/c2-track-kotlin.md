# C2 · Kotlin Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot and content tasks to the Conteúdo bot (the content author). The QA Lambdaria bot validates the code task (Task 1). The **QA Conteúdo** bot validates every content task (Task 2 onward, including the close). No task in this plan is visual, so the Designer bot reviews nothing.

> **Status:** Approved by the Tech Lead on 2026-12-13. The owner delegated tracks C2–C9 to the Tech Lead (2026-12-13); both former open questions are decided below.

**Goal:** the Kotlin track is playable on staging, in PT and EN. It has 8 islands (spec 7.2's minimum curriculum) with 31 masters and one boss per island. Every shown output comes from really running the code with a pinned Kotlin compiler. The core masters with Java code also get their Kotlin variants: code blocks, language-bound chapters and the quiz questions that show code. A player on the Kotlin track sees Kotlin everywhere it exists.

**Architecture:**
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` gains a third runner behind the ADR 034 `Runner` trait: `crates/content/src/run/kotlin.rs`. It compiles with a pinned Kotlin compiler on the same JDK as the Java runner, with pinned libraries resolved once into a committed lock (Task 1). The Java and Rust runners do not change.
  - **Nothing else in the format changes.** The track variants of core files, chapters, questions, traps and incidents already exist (ADR 035, C1 Tasks 3 and 4) and already accept `track = "kotlin"`. C2 has no equivalent of C1 Tasks 3 and 4.
- **`server`:** no change. The study session, reviews and boss draws already pick the variant for the player's track (ADR 035).
- **`client`:** no change. The IDE already highlights `kotlin` (`crates/client/src/ui/ide/highlight.rs`, the `KOTLIN` keyword table). C2 has no equivalent of C1 Task 68.
- **`content/kotlin/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/kotlin/` plus `bosses/kotlin-*` (private):** the track, in the same format as `content/rust/` and `content/java/`.
- **No new service and no cost.** The Kotlin examples run in a new job, `kotlin-examples`, of the existing `content` workflow, in the public repository, where GitHub-hosted runners are free. The Ktor and Exposed examples use the same free PostgreSQL service container as `rust-examples`.

**Note on `tools/`.** The brief for this plan said the runner goes in `tools/`. On `main`, the Java and Rust runners live in `crates/content/src/run/` (ADR 034), and `tools/` holds only the Atlas export, the glossary script, a dev chat bot and the world-map bake. ADR 034 says "the next tracks add a file under `run/` and one line in `runners()`". Task 1 follows ADR 034, so the Kotlin runner goes into `crates/content/src/run/kotlin.rs`, not `tools/`. Spec 7.1 still says "the content tools (`tools/`)"; that line predates ADR 034, and this plan does not change the spec.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 6.1 (Kotlin: lilac fields, right next to Java; no official logos or mascots);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, prerequisites from another track, guests on the first island);
- 7.1 (code variants per track, neutral and language-bound chapters, tags, real outputs);
- 7.2 (Kotlin row: "new (part comes from `kotlin-para-java`)", own islands "coroutines, null safety, Ktor/Spring"; minimum curriculum; at least one boss);
- 7.3 (two repositories, CI rules, length limits, translation, the content pipeline writes the content, answers never reach the client);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three);
- 13 (C1–C9: one track at a time, Kotlin second).

ADRs 003, 004, 013, 014, 015, 017, 029, 031, 033, 034, 035 and 040.

**Roadmap:** row 7 of `docs/superpowers/plans/2026-12-03-roadmap.md` ("C1…C9 · One track per plan: Rust, Kotlin, Python, ..."; "C2…C9: to write, one at a time"). This is the C2 plan named `c2-track-kotlin.md`, as row 7 asks.

**Owner decisions this plan applies:**
- **From C1 (2026-12-07), unchanged:**
  - content tasks go to the Conteúdo bot, and code and tooling tasks go to the Dev;
  - one island per task and per PR (all its masters and its boss), paired with its `lambdaria-quiz` PR; core variants in batches of 3–5 masters;
  - PT and EN are written together, in the same PR;
  - every output shown comes from really running the code;
  - the content is original: nothing copied from books, courses or the Kotlin documentation text;
  - track order: Rust first, then **Kotlin**, Python, JS/TS, Go, C#, C/C++, PHP and Swift (Swift moved to after v1, 2026-12-14);
  - bosses use the generic figure (M3, open question 6), so no Designer work.
- **New (2026-12-13):**
  - **Content tracks run in parallel.** C2's content front runs at the same time as C1's, instead of after it.
  - **QA Conteúdo validates every content PR** (both halves of each pair). QA Lambdaria keeps validating code (Task 1 here). This removes the QA bottleneck that made C1 limit itself to 2 fronts.
- **Autonomy (2026-12-03), unchanged:** the author bot merges after the right QA approves the current heads and CI is green.

## Global Constraints

- **Carried over from M0–M4, C0 and C1:**
  - English in the repository, except translations (`pt.md`, `pt.toml`, the PT island and track files);
  - teaching comments `// Book ch. N (topic): ...` in the Rust code of `crates/` (Task 1 is Rust code: the Rust Book applies there, not the Kotlin docs);
  - no hardcoded visible text;
  - no secrets or personal data;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments, and no "Generated with…" lines or session links.
- **Licenses (spec 12.6):** lessons in `content/kotlin/` are CC BY-SA 4.0 (the existing `content/LICENSE`). Code in `crates/` is MIT OR Apache-2.0. Libraries in the Kotlin pin table are examples-only tools, never Lambdaria dependencies and never shipped (see choice 9 and decision 2).
- **The split between the repositories is absolute (ADR 004, spec 7.3).**
  - No question, option, answer, bug line, `why`, hint, trap code, incident log or boss attack goes into `content/`, into the client, or into this plan.
  - This plan names traps and incidents by **topic only**.
  - Test fixtures stay synthetic.
- **Done means, for the code task (Task 1):**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci` pass;
  - `content.yml` passes, with all three jobs green (`java-examples`, `rust-examples`, `kotlin-examples`);
  - the `.wasm` is untouched (Task 1 changes no client code; the PR states the size as every PR does, ADR 037).
- **Done means, for content tasks:**
  - `ci` passes (`lambdaria-content check content`);
  - `content.yml` passes (real outputs, PT and EN, all jobs);
  - the quiz `check` passes (cross references, full lengths, gaps), run against the public branch.
- **No baseline growth.** New content adds no entry to `checks/gaps-baseline.toml` or `checks/length-baseline.toml`, for Kotlin or any other track. A finding is fixed in the text, by teaching the term or declaring a prerequisite (ADR 017).
- **Atlas sizes.** A chapter is at most 550 words and the extra at most 800, lesson and questions counted together. A note is at most 30 words. Every limit holds in PT and in EN.
- **Code in lessons:**
  - **The Kotlin compiler pinned in Task 1**, on the JDK of the `java-examples` job (Temurin 25), and only libraries from Task 1's pin table.
  - **Each language has its own copy** (C0 decision 1).
    - PT code uses Portuguese identifiers, strings and comments, in ASCII (no accents). Kotlin allows non-ASCII identifiers, but ASCII keeps file names, class names (`PrecoKt`) and stack traces portable.
    - EN code uses English ones.
    - Both copies have the same line count, line for line.
    - Each output is produced by running its own copy.
  - **File names.** A file `preco.kt` compiles to the class `PrecoKt` and appears in stack traces as `preco.kt:N`. File names follow the Kotlin convention (`UpperCamelCase.kt` for a file named after its main class, else `lowerCamelCase.kt`), and the PT and EN names differ like the Rust stems do.
  - **Deterministic programs only:**
    - no printing of `HashMap()`/`hashMapOf()`/`hashSetOf()` iteration order (Kotlin's `mapOf`, `setOf`, `mutableMapOf` and `mutableSetOf` keep insertion order and are fine; sort, or use `sortedMapOf`, otherwise);
    - no coroutine or thread interleaving in the output: either one thread (`runBlocking` without a dispatcher keeps one), or collect the results first and print them in a fixed order;
    - `delay` in tests runs on virtual time (`runTest`), never on the wall clock;
    - no timings, no identity hash codes (`Object@1b6d3586`, the default `toString` of a non-data class), no random numbers without a fixed seed;
    - no network beyond the local PostgreSQL service;
    - no files outside the run's working directory.
  - An output that truly cannot be the same on every machine goes into `run-examples-varies.toml` with `track = "kotlin"` and its reason, as ADR 017 allows. QA Conteúdo rejects any other entry.
  - **Servers are exercised in-process.** Ktor examples use `testApplication { ... }` from `ktor-server-test-host`, open no port and end on their own.
  - **Programs that do not compile are shown on purpose**, and the null-safety island relies on them. Their output is the real diagnostic of the pinned compiler (Task 1's compile-only mode).
  - **Gradle is never run.** `build.gradle.kts` and `settings.gradle.kts` files are shown as `kotlin` blocks without an `output`, and Gradle commands as `bash` blocks without an `output`, as C1 Task 42 does for wasm builds. What a build does is taught in the idea file.
- **Ids.**
  - Master, technique and boss ids are English kebab-case and unique across the whole tree (both repositories).
  - Every Kotlin master and boss id starts with `kotlin-`.
  - **Taken plain names** a Kotlin master must not use: `testing`, `advanced-testing`, `concurrency`, `exceptions`, `collections-and-generics`, `lambdas-and-streams`, `object-orientation`, `types-and-memory`, `spring-testing`, `algo-collections` and `algo-concurrent`.
  - **One taken `kotlin-` id:** `kotlin-for-java`, the Java track's master converted from the Atlas `kotlin-para-java` (`content/java/jvm/14-kotlin-for-java/`). No Kotlin master reuses it.
  - **Taken technique ids** close to Kotlin topics: `nullable-boundary`, `entity-without-data-class` and `dispatcher-io` (all three from `kotlin-for-java`), plus `cancel-on-timeout`, `sealed-operations`, `lazy-stream`, `blocking-retry` and `dynamic-dispatch`. Kotlin technique ids are chosen in each master task; `check content` rejects a duplicate, and the author picks a `kotlin-`-free but distinct id (technique ids do not need the prefix, as in C1).
  - Ids are never renamed once merged (ADR 029).
- **Tags.** Every question of a Kotlin track master is tagged `kotlin` and has `lang = "kotlin"` when it shows Kotlin code.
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
  - The Dev merges Task 1 after QA Lambdaria approves the current head.
  - Conteúdo merges each content pair after QA Conteúdo approves both current heads.
  - A merged SHA must equal the approved head; a push after the approval needs a new verdict.
- **Dependencies (spec 16).**
  - Each new dependency of a crate in `crates/` is justified in its PR. Task 1 needs none beyond what `crates/content` has, unless the Dev justifies one.
  - The libraries in Task 1's pin table are not dependencies of Lambdaria. They exist only for the lesson examples, like the Rust examples' crates.
- **The Kotlin docs are cited, not copied.** Lessons cite pages as "see the Kotlin docs, \"Null safety\"" (PT: "veja a documentação do Kotlin, \"Null safety\""), by page title, without quotes from the page and without version-bound links.

## Review Focus

1. **Answer leakage.** `check content` rejects assessment keys. QA Conteúdo greps every content PR's public diff for the quiz PR's `why` and `hint` strings. Nothing assessing appears in `content/`.
2. **Real outputs.** Every `output` block in `content/kotlin/**`, and every `kotlin` block of the core, is matched by `run-examples` on the pinned compiler. QA Conteúdo reruns one master locally from a clean checkout.
3. **Fairness.**
   - The gap checks pass with no new baseline entry, in the `kotlin` pass of `check-quiz` too (ADR 035 runs it once per track).
   - Every boss's right techniques are taught by its required masters (`check-quiz`).
   - Prerequisites from the core are declared where a chapter builds on them.
4. **PT/EN parity.** Same chapters, files, slots, line counts, note lines, question ids, option counts and answers. QA Conteúdo reviews the 10-question `pair` sample of each PR for meaning and difficulty.
5. **Originality.**
   - QA Conteúdo spot-checks 3 paragraphs per PR with a web search for exact phrases, and rejects any copied passage.
   - Code examples are written for the lesson, not copied from kotlinlang.org, the Ktor docs or library READMEs.
   - The Atlas `kotlin-para-java` material is already a Java track master. The Kotlin track does not copy it; see choice 13.
6. **Not a transliteration.** A Kotlin example or variant is idiomatic Kotlin (expressions, `val`, data classes, null safety, stdlib functions), not Java with Kotlin syntax. QA Conteúdo rejects a Kotlin block that a reviewer could turn back into the Java original line by line, unless the lesson's point is the comparison itself.
7. **Track variants of the core.**
   - A Java and a Rust player see exactly what they saw before.
   - A Kotlin player sees the Kotlin variant where it exists, and the original with the existing notice where it does not.
   - Progress, review and question ids are unchanged.

## Curriculum

Eight islands, one per topic of spec 7.2's minimum curriculum, in its order.
- Each master has 5 chapters: 4 required plus 1 extra. A master may have 4 (3 + extra) when the topic is small.
- Each master teaches 3 techniques. The table under each boss lists their **names**; the ids are chosen in the master's task.
- `topic` in each master's `meta.toml` is the island's curriculum topic.

| Order | Island id | EN name | PT name | `topic` | Masters | Boss |
|---|---|---|---|---|---|---|
| 1 | `kotlin-fundamentals` | Fundamentals | Fundamentos | `fundamentals` | 4 | `kotlin-val-keeper` |
| 2 | `kotlin-null-safety` | Null Safety & Types | Null Safety e Tipos | `types-memory` | 4 | `kotlin-double-bang` |
| 3 | `kotlin-collections` | Collections, Lambdas & Generics | Coleções, Lambdas e Genéricos | `collections-generics` | 4 | `kotlin-mutable-mirage` |
| 4 | `kotlin-errors` | Errors | Erros | `errors` | 3 | `kotlin-silent-catch` |
| 5 | `kotlin-coroutines` | Coroutines & Flow | Corrotinas e Flow | `concurrency` | 4 | `kotlin-blocked-dispatcher` |
| 6 | `kotlin-backend` | Backend: Ktor, Serialization & Exposed | Backend: Ktor, Serialization e Exposed | `backend` | 4 | `kotlin-stalled-route` |
| 7 | `kotlin-tooling` | Gradle, Testing & Tooling | Gradle, Testes e Ferramentas | `testing-tooling` | 4 | `kotlin-red-build` |
| 8 | `kotlin-jvm-interop` | JVM, Interop & Performance | JVM, Interop e Desempenho | `runtime-performance` | 4 | `kotlin-boxed-ghost` |

**Why this arc differs from the brief's suggested one.** The brief suggested: basics; null safety; classes; collections and functional style; generics and variance; coroutines and Flow; DSLs, extension and scope functions; Java interop and tooling. That arc has no `kotlin-errors`, no backend framework and no runtime/performance island, which spec 7.2 lists in its minimum curriculum, and C1 followed that list exactly. With 8 islands and 8 required topics, the suggested topics are folded in rather than dropped:
- **Classes, data classes, sealed classes and objects** are split between `kotlin-fundamentals` (classes, interfaces, `object`, companions: master 04, as C1 put structs and enums in its fundamentals) and `kotlin-null-safety` (data, value, sealed and enum classes: masters 03–04, as Kotlin's type system is that island's topic).
- **Collections, functional style, generics and variance** become one island, `kotlin-collections`, the same shape as C1's "Collections, Generics & Traits".
- **DSLs, extension functions and scope functions** are spread where they are used: extensions in `kotlin-fundamentals` 03; scope functions, lambdas with receiver and type-safe builders in `kotlin-collections` 04; the Ktor routing DSL in `kotlin-backend` 01; the Gradle Kotlin DSL in `kotlin-tooling` 01.
- **Java interop** becomes island 8 with the JVM runtime and performance (`inline`, `reified`, sequences, boxing, bytecode). **Gradle and testing** become island 7.
- **Errors** gets its own island of 3 masters, like C1.
- **The backend framework is Ktor** (spec 7.2: "Ktor/Spring"). Spring with Kotlin is already covered by the Java track's `spring` island and `kotlin-for-java`; see decision 1.

The PT names are proposals. Conteúdo adds them to `content/GLOSSARY.md` in Task 2 and may refine them there.

### 1 · `kotlin-fundamentals` (always open; guests can play it)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `kotlin-first-program` | From `kotlinc` to a running program | `fun main`, `println`, compiling to a jar, `val` and `var`, type inference, string templates, reading compiler diagnostics. |
| 02 | `kotlin-types-and-control-flow` | Types and control flow | Numbers and explicit conversions, overflow, `Char` and `String`, raw strings, `if` and `when` as expressions, ranges, loops and labels. |
| 03 | `kotlin-functions-and-extensions` | Functions and extensions | Default and named arguments, single-expression functions, `vararg`, top-level and local functions, extension functions and properties, `infix`. |
| 04 | `kotlin-classes-and-objects` | Classes, interfaces and objects | Primary constructors, properties and accessors, `init`, final by default and `open`, interfaces and abstract classes, `object` and `companion object`, visibility including `internal`. |

**Boss `kotlin-val-keeper`, "The Val Keeper".** Techniques in play:
- Read the first diagnostic first;
- `val` by default, `var` when it must change;
- Templates instead of concatenation;
- Convert numbers explicitly;
- `when` is an expression;
- Ranges with `until` and `downTo`;
- Named arguments for clarity;
- Default arguments instead of overloads;
- Extensions are resolved statically;
- Final unless designed for `open`;
- Properties, not getters;
- A `companion object` for factories.

### 2 · `kotlin-null-safety`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `kotlin-nullable-types` | Nullable types | `T` vs `T?`, safe calls, the Elvis operator, `!!`, `?.let`, `lateinit` and `by lazy` as alternatives to nullable properties. |
| 02 | `kotlin-smart-casts-and-type-checks` | Smart casts and type checks | `is` and smart casts, when a smart cast is refused, `as` and `as?`, `Any`, `Unit` and `Nothing`, `?: return` and `?: error(...)`. |
| 03 | `kotlin-data-and-value-classes` | Data classes, equality and boxing | `data class` (`equals`, `hashCode`, `toString`, `copy`, destructuring), `==` vs `===`, boxing of `Int?`, `IntArray` vs `Array<Int>`, `@JvmInline value class`. |
| 04 | `kotlin-sealed-and-enum-classes` | Sealed and enum classes | Sealed classes and interfaces, enums with properties, exhaustive `when` without `else`, modeling states so invalid ones cannot be written. |

**Boss `kotlin-double-bang`, "The Double Bang".** Techniques in play:
- Make the type say "may be absent";
- Elvis for the default;
- `!!` only where null is a bug;
- `lateinit` for injected fields only;
- Smart casts need stable values;
- `as?` instead of a failing cast;
- `Nothing` ends the branch;
- Data classes for values;
- `==` for content, `===` for identity;
- Value classes for type-safe ids;
- Sealed instead of a status string;
- `when` without `else` over sealed types.

### 3 · `kotlin-collections`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `kotlin-collections` | Read-only and mutable collections | `List`, `Set`, `Map` vs their `Mutable` forms, read-only is not immutable, `buildList`, `getOrPut`, insertion order of `mapOf`, `sortedMapOf`. |
| 02 | `kotlin-lambdas-and-collection-operations` | Lambdas and collection operations | Function types, lambdas, `it`, trailing lambdas, function references, `map`/`filter`/`fold`/`groupBy`/`associate`/`partition`, captured `var`s. |
| 03 | `kotlin-generics-and-variance` | Generics and variance | Generic classes and functions, upper bounds and `where`, `out` and `in`, use-site variance, star projection, type erasure on the JVM. |
| 04 | `kotlin-scope-functions-and-dsls` | Scope functions and DSLs | `let`, `run`, `with`, `apply`, `also`, lambdas with receiver, type-safe builders, `@DslMarker`, operator conventions. |

**Boss `kotlin-mutable-mirage`, "The Mutable Mirage".** Techniques in play:
- Expose `List`, keep `MutableList` private;
- Read-only is not immutable;
- `getOrPut` instead of check-then-put;
- `groupBy` instead of a manual map;
- `fold` for an accumulated value;
- References for named functions;
- Producers are `out`, consumers are `in`;
- Bounds say what a type needs;
- Erasure hides type arguments at run time;
- `apply` to configure, `also` to observe;
- `let` with `?.` for nullable values;
- `@DslMarker` stops scope leaks.

### 4 · `kotlin-errors`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `kotlin-exceptions-and-preconditions` | Exceptions and preconditions | No checked exceptions, `throw` and `try` as expressions, `finally` and `use`, `require`, `check`, `error`, uncaught exceptions and exit code 1. |
| 02 | `kotlin-result-and-runcatching` | Result and runCatching | `Result<T>`, `runCatching`, `getOrElse`, `map` and `recover`, what `runCatching` also catches, `toIntOrNull`-style functions instead of exceptions. |
| 03 | `kotlin-error-modeling` | Modeling errors | Sealed result types, domain errors vs bugs, mapping errors at a boundary, keeping the cause, `@Throws` for Java callers. |

**Boss `kotlin-silent-catch`, "The Silent Catch".** Techniques in play:
- `require` for arguments, `check` for state;
- `use` closes what it opens;
- `try` is an expression;
- Never swallow an exception;
- `toIntOrNull` for user input;
- `runCatching` only at the edge;
- Rethrow what you cannot handle;
- A sealed type for expected failures;
- Keep the cause when you wrap.

### 5 · `kotlin-coroutines`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `kotlin-coroutine-basics` | Coroutines and structured concurrency | `suspend`, `runBlocking`, `launch`, `async`/`await`, `coroutineScope`, a scope waits for its children, coroutines vs threads. |
| 02 | `kotlin-dispatchers-and-shared-state` | Dispatchers and shared state | `Dispatchers.Default` and `IO`, `withContext`, blocking calls inside coroutines, `limitedParallelism`, `Mutex`, atomic values. |
| 03 | `kotlin-cancellation-and-exceptions` | Cancellation, timeouts and failures | Cooperative cancellation, `isActive` and `ensureActive`, `withTimeout`, `CancellationException`, `SupervisorJob`, `CoroutineExceptionHandler`. |
| 04 | `kotlin-flows-and-channels` | Flow and channels | Cold `Flow`, operators, `StateFlow` and `SharedFlow`, `Channel` and buffers, fan-out, backpressure. |

**Boss `kotlin-blocked-dispatcher`, "The Blocked Dispatcher".** Techniques in play:
- `suspend` does not mean "runs elsewhere";
- A scope for every coroutine;
- `async` only when you `await`;
- `withContext(Dispatchers.IO)` for blocking calls;
- Never block a coroutine thread;
- `Mutex` instead of `synchronized` around `suspend`;
- Cancellation is cooperative;
- Rethrow `CancellationException`;
- A timeout on every remote call;
- A supervisor isolates siblings;
- Flows are cold until collected;
- A bounded channel pushes back.

### 6 · `kotlin-backend`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `kotlin-ktor-routing` | HTTP with Ktor | `embeddedServer` and modules, the routing DSL, path and query parameters, `call.respond` and status codes, testing with `testApplication`. |
| 02 | `kotlin-serialization-json` | kotlinx.serialization and JSON | `@Serializable`, `Json` configuration (`ignoreUnknownKeys`, `explicitNulls`, defaults), sealed polymorphism with a class discriminator, content negotiation in Ktor. |
| 03 | `kotlin-exposed-postgres` | PostgreSQL with Exposed | JDBC and a connection pool, Exposed tables and the DSL, binds vs string SQL, `transaction {}`, nullable columns, migrations as an idea. |
| 04 | `kotlin-ktor-websockets-and-plugins` | WebSockets and plugins | The WebSockets plugin, one coroutine per session, broadcasting to a room, `StatusPages`, `CallLogging` without secrets, rate limits, graceful shutdown. |

**Boss `kotlin-stalled-route`, "The Stalled Route".** Techniques in play:
- Test routes with `testApplication`;
- `StatusPages` turns errors into responses;
- Validate parameters at the route;
- `ignoreUnknownKeys` only where you mean it;
- A class discriminator for messages;
- Defaults keep old clients working;
- Bind, never concatenate SQL;
- One transaction per use case;
- A pool below the database's limit;
- One coroutine per WebSocket session;
- A rate limit per client;
- Graceful shutdown drains.

### 7 · `kotlin-tooling`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `kotlin-gradle-builds` | Gradle builds in Kotlin | `build.gradle.kts`, `settings.gradle.kts`, plugins, dependencies and version catalogs, multi-module builds and `internal`, the wrapper, dependency locking. |
| 02 | `kotlin-unit-tests` | Unit tests | `kotlin.test` on JUnit 5, `@Test`, assertions, `assertFailsWith`, backtick test names, test structure, the console report. |
| 03 | `kotlin-testing-coroutines-and-fakes` | Testing coroutines and using fakes | `runTest` and virtual time, `TestDispatcher`, fakes through interfaces vs mocking libraries, an injected clock, testing Ktor routes. |
| 04 | `kotlin-lint-format-docs` | Lint, format and docs | Compiler warnings as errors (`-Werror`), ktlint and detekt, coding conventions, KDoc and Dokka, a CI pipeline. |

**Boss `kotlin-red-build`, "The Red Build".** Techniques in play:
- One version catalog for the whole build;
- `internal` for a module's inside;
- Commit the Gradle wrapper;
- Lock dependency versions;
- `assertFailsWith` instead of `try`/`fail`;
- One behavior per test;
- `runTest` instead of real sleeps;
- Fakes behind an interface;
- Inject the clock;
- Warnings as errors in CI;
- A formatter in CI, not in review;
- KDoc on the public API.

### 8 · `kotlin-jvm-interop`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `kotlin-calling-java` | Calling Java from Kotlin | Platform types (`String!`), nullability annotations (JSpecify), getters and setters as properties, SAM conversions, Java collections, checked exceptions. |
| 02 | `kotlin-from-java` | Calling Kotlin from Java | File facades and `@JvmName`, `@JvmStatic`, `@JvmOverloads`, `@JvmField`, `@Throws`, what Java sees of nullable types, default arguments and companions. |
| 03 | `kotlin-inline-reified-sequences` | inline, reified and sequences | What `inline` copies, non-local returns, `crossinline` and `noinline`, `reified` type parameters, `Sequence` vs `List` pipelines, boxing in generic code. |
| 04 | `kotlin-bytecode-and-runtime` | Bytecode and the JVM runtime | Reading `javap` output, what a data class, a companion, a lambda and a `when` compile to, the stdlib on the classpath, JIT warm-up, other targets (Native, Wasm, JS) as an idea. |

**Boss `kotlin-boxed-ghost`, "The Boxed Ghost".** Techniques in play:
- Annotate nullability at the Java edge;
- Platform types become explicit at once;
- SAM conversion for Java callbacks;
- `@JvmOverloads` for default arguments;
- `@JvmStatic` for Java-friendly factories;
- `@Throws` for Java callers;
- `inline` for lambda-heavy helpers;
- `reified` instead of passing a `Class`;
- Sequences for long chains on big inputs;
- Primitive arrays instead of boxed ones;
- Read the bytecode before guessing;
- Measure after warm-up.

---

### Task 1: Kotlin runner for real outputs (Dev; QA Lambdaria)

**Why:** ADR 034 made `run-examples` a set of runners behind a trait, with Java and Rust. A Kotlin example needs its own: a compile step with a pinned `kotlinc`, Kotlin libraries such as kotlinx.coroutines and Ktor with their transitive jars, a compile-only mode for diagnostics shown on purpose, a test mode and a bytecode mode. The Atlas never ran Kotlin (its `PROGRESSO.md`: "sem compilador Kotlin na máquina"), so every Kotlin output in Lambdaria is new.

**Files:**
- Create `crates/content/src/run/kotlin.rs`, and add `KotlinRunner` to `run::runners()` and `pub use` in `crates/content/src/run/mod.rs`.
- Create `crates/content/data/kotlin-examples/`:
  - `kotlin-version.toml`: the pinned compiler release and its SHA-256, and the JDK the outputs are recorded with;
  - `pins.toml`: the pin table, one short name per library, mapping to Maven coordinates with exact versions (and, for a compiler plugin, `plugin = true`);
  - `lock.txt`: the committed lock, every resolved jar of the table as `group:artifact:version sha256`, one per line, sorted;
  - any small helper the Dev's design needs (for example the batch compile driver below), with a comment header.
- Modify:
  - `crates/content/src/varies.rs` (`track = "kotlin"` accepted);
  - `crates/content/src/main.rs` (`--track kotlin` in the parser and the usage text);
  - `crates/content/tests/it/run.rs`;
  - synthetic fixtures under `crates/content/tests/fixtures/` (a `kotlin-content` tree, like the Rust one).
- Modify `.github/workflows/content.yml`: the new job `kotlin-examples`, and the header comment.
- Update `docs/adr/034-per-language-example-runners.md` with a dated section "Kotlin (C2 Task 1, <date>)" (choice 11), and its row text in `docs/adr/README.md` if the title changes.
- Update `docs/content-format.md` ("Real outputs", and `files.deps`/`files.command` for Kotlin) and `content/TRANSLATING.md` (Kotlin code rules: ASCII identifiers in PT, file and class names).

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
- `KotlinRunner::track()` returns `Track::Kotlin`. `lesson.rs` already maps `kotlin` and `kt` info strings to `Track::Kotlin`.
- `collect` already takes every block whose track has a runner, including core file variants (ADR 035, `collect_file`). No change to `Example`.
- If the trait must change, the Dev changes it for all three runners in this PR and records why in the ADR section. The suggested design needs no change.

**Behavior of the Kotlin runner:**
- **The compiler.**
  - Pinned in `kotlin-version.toml` to an exact stable release: the newest one on the day Task 1 starts, never older than 2.2.21 (the `kotlin-stdlib` the Java track's `kotlin-for-java` already uses).
  - It comes from Maven Central as `org.jetbrains.kotlin:kotlin-compiler-embeddable` plus its runtime jars, resolved into the lock like every other pin, and runs as `java -cp <compiler jars> org.jetbrains.kotlin.cli.jvm.K2JVMCompiler`, which prints the same diagnostics as `kotlinc`. One cache (`~/.m2`) serves the compiler and the libraries, and nothing is downloaded outside Maven Central. If the Dev prefers the `kotlin-compiler-<v>.zip` release, its SHA-256 is pinned in the same file and the ADR records why.
  - **The JDK** is the one the Java runner uses (`JAVA_HOME`, Temurin 25 in CI), so a reader's `java` and the examples' agree. If the pinned compiler does not run on 25, the job uses Temurin 21 and the ADR records it.
  - **No hidden flags change the output.** The runner passes only paths (`-d`, `-cp`), the compiler plugins of the example's pins, and flags that silence the banner or progress lines. A flag that changes meaning (`-jvm-target`, `-language-version`, `-Werror`, `-opt-in`) appears in `files.command` when an example needs it.
- **The version policy** (the same as Rust's, ADR 034):
  - the pin changes only in a dedicated `chore(content):` PR by the Dev, at most once per content milestone;
  - that PR reruns every Kotlin example and updates any diagnostic that changed;
  - content PRs never change the pin, the table or the lock.
- **The pin table and the lock.**
  - `files.deps` lists **pin names only** (`deps = ["coroutines", "ktor-test"]`), as Rust lists crate names. An unknown name stops the run.
  - Each name maps to one or more coordinates with exact versions. Resolution is transitive (unlike the Java runner, which copies only listed jars), because a Ktor example needs dozens of jars.
  - `prepare` writes one generated `pom.xml` for the pins the run uses, resolves them with a pinned `maven-dependency-plugin` (the Java runner's `DEPENDENCY_PLUGIN`), and compares the resolved set with `lock.txt`. Any jar or checksum not in the lock stops the run and names it. Adding or bumping a library is a Dev PR that updates the table and the lock together.
  - Each example's classpath is the stdlib plus the transitive closure of **its own** pins only, so an undeclared import does not compile.
  - **The initial table** covers the curriculum: `kotlin-stdlib` (implicit, always on), `coroutines` (`kotlinx-coroutines-core`), `coroutines-test`, `serialization-json` (`kotlinx-serialization-json` plus the serialization compiler plugin, `plugin = true`), `ktor-server` (core, Netty engine, content negotiation, kotlinx JSON, status pages, call logging, rate limit, WebSockets), `ktor-test` (`ktor-server-test-host`, `ktor-client-content-negotiation`), `exposed` (core, JDBC), `postgresql` (the JDBC driver), `hikari`, `kotlin-test-junit5`, `junit-console` (the JUnit Platform console launcher), `slf4j-simple` (so Ktor and Exposed log to a fixed format) and `jspecify` (the Java interop island). No benchmark library: see choice 10.
  - The PR lists every license in the lock. MIT, Apache-2.0, BSD and similar permissive licenses are accepted. JUnit 5 is EPL-2.0 and is accepted for examples only (decision 2 below).
- **Compiling.**
  - Each example compiles into its own output folder `ex-<index>/`, with its file written under the heading's name (so `preco.kt` gives `PrecoKt` and stack traces say `preco.kt`).
  - **Batch compile in `prepare`.** Starting a JVM and warming the compiler costs seconds per file. The suggested design compiles every example of the run in one long-lived JVM, calling the compiler once per example through a small driver, and keeps each example's diagnostics and exit code apart. Compile-only examples are compiled one by one when judged, like Rust's `cargo build` members. The Dev may choose another design if it meets the time limits in "Done when".
  - **A compile cache.** An example whose code, pins, command and compiler version hash to an existing entry in `$LAMBDARIA_KOTLIN_EXAMPLES_CACHE` (default: `lambdaria/kotlin-examples` in the user's cache folder) reuses its classes and recorded diagnostics. The `content` workflow caches that folder, so a content PR recompiles only the examples it changed. Two runs at once must not share it.
  - The compile step has its own limit, 15 minutes for the whole set, like Rust's `BUILD_LIMIT`.
- **The command decides the mode.** `files.command` must have one of these shapes. Anything else stops the run. `<file>` is the heading's file name, `<Class>` its generated class (`PrecoKt`) or a class the file declares; the runner checks that both match the heading.

  | Shape of `files.command` | Mode | What is compared with the `output` block |
  |---|---|---|
  | `kotlinc <file> -include-runtime -d <name>.jar && java -jar <name>.jar` | run | stdout. Stderr too when the recorded output shows an uncaught exception (`Exception in thread "main"`), and then the exit code must be 1. |
  | `kotlinc -cp "libs/*" <file> -d out && java -cp "out:libs/*" <Class>` | run with pins | The same as run. `libs/` is the example's classpath, as in the Java track's commands. |
  | `kotlinc <file>` (optionally with `-cp "libs/*"`), nothing after it | compile-only | The compiler's diagnostics (stderr). The compile must fail. |
  | `kotlinc -cp "libs/*" <file> -d out && java -jar libs/junit-platform-console-standalone.jar execute -cp "out:libs/*" --select-class <Class>` | test | The console launcher's stdout, run with `--disable-banner --disable-ansi-colors --details=tree`. Exit code 0, or 1 when the recorded output shows failed tests. |
  | `kotlinc <file> -d out && javap -c -p -cp out <Class>` (optionally `-cp "libs/*"` on `kotlinc`) | bytecode | `javap`'s stdout, from the JDK of the run. |

  The exact strings (spacing, the `.jar` name rule, `;` vs `:` on the classpath) are the Dev's, recorded in the ADR section and pinned by tests. The shown command is `files.command` with the file name of `files.name` replaced by the heading's file name and its class name by the heading's class (the C0 rule, applied to Kotlin's class names). `view.rs` does the same for the client; the Dev checks that its rule covers `<Class>`.
- **Normalization**, on top of the shared one (carriage returns, trailing whitespace, trailing newlines):
  - absolute paths of the source become the heading's file name, so a diagnostic reads `preco.kt:4:9: error: ...`; other paths into the work folder become relative to it;
  - the compiler's banner and `info:` lines (and any `warning: ... JAVA_HOME` or daemon notice) are dropped; `warning:` diagnostics of the example's own code stay in compile-only mode;
  - in test mode, the run's duration (`Test run finished after N ms`) becomes `0 ms`;
  - in exception stderr only, the identity hash code after a coroutine's name (`StandaloneCoroutine{Cancelling}@6d06d69c`) becomes `@0`, the one per-run value a coroutine failure prints; examples still never print identity hashes on purpose;
  - `JAVA_TOOL_OPTIONS` and `_JAVA_OPTIONS` are unset, so the JVM prints no "Picked up ..." line, and `kotlinx.coroutines.debug` is off.
- **The timeout.** 30 s per example **run** (`TIMEOUT`, as for Java and Rust), not per compile.
- **The database.** When an example's pins include `postgresql`, the runner creates a fresh database `ex_<index>` with `psql` on the server of `DATABASE_URL`, passes its JDBC form (`jdbc:postgresql://host:port/ex_<index>?user=...&password=...`) to the program as `JDBC_DATABASE_URL`, and drops it afterwards. The Dev reuses the Rust runner's `psql` helpers (moved to `mod.rs` if both need them). Without `DATABASE_URL`, the run stops before the first compile and names the example.
- **The varies list.** An entry may say `track = "kotlin"`. Entries without `track` still mean `java`.
- **Java and Rust do not change.** `run-examples content --track java` and `--track rust` report the same counts and warnings as on `main`.
- **Today's tree has no Kotlin example.** `content/` has Kotlin files only as traps (`armadilha.kt` in `kotlin-for-java`, a `build.gradle.kts` trap in `spring-ecosystem`), whose code lives in the quiz, and no `kotlin` block with an `output`. The new job reports 0 examples on `main` and passes, until Task 3's PR.
- **The CLI.**
  - `run-examples <content-dir> [--lang pt|en] [--only <island>] [--track java|rust|kotlin]`.
  - Without `--track`, every track that has examples runs; a missing toolchain for a track with examples is an error, never a silent skip. With `--track kotlin`, a tree with no Kotlin examples reports 0 and passes.
- **`content.yml`:** a new job `kotlin-examples`, in parallel with the other two:
  - `runs-on: ubuntu-latest` (a free standard runner: the repository is public);
  - `actions/setup-java` with Temurin 25, pinned by SHA like `java-examples`;
  - the same pinned `postgres` service image and health check as `rust-examples`, with `DATABASE_URL` set the same way;
  - the repository's Rust toolchain and `Swatinem/rust-cache`, to build the content tool;
  - `actions/cache` for `~/.m2/repository` keyed on `kotlin-version.toml`, `pins.toml` and `lock.txt`, and for `$LAMBDARIA_KOTLIN_EXAMPLES_CACHE` keyed on those files plus `content/**` with a restore key, so later runs start warm;
  - a "versions" step printing `java -version`, the compiler version and `psql --version`;
  - the Kotlin runner's integration tests (`cargo test -p lambdaria-content --locked --test it -- --ignored run::kotlin_`), then `run-examples content --track kotlin --lang pt`, then `--lang en`;
  - `timeout-minutes: 30`;
  - the other jobs skip the `kotlin_` tests (`--skip kotlin_`), as `java-examples` skips the Rust ones;
  - the existing path filters already cover `crates/content/data/**`; the `concurrency` group already cancels superseded PR runs.
- **Budget.** The project's budget is US$ 5–10 a month and this adds nothing to it:
  - GitHub-hosted standard runners are free for public repositories, and `content.yml` runs only in the public one;
  - the private `lambdaria-quiz` CI does not run examples, so its free minutes are not touched;
  - no paid runner, no larger runner, no external service, no new secret.
  Even so, the job must stay quick, because QA Conteúdo waits on it: see "Done when".

**ADR 034, new section "Kotlin (C2 Task 1)", records:**
- the compiler pin, its source and the version policy;
- the JDK;
- the pin table, transitive resolution and the committed lock with checksums;
- the five command shapes and their normalization;
- the batch compile and the compile cache (or the Dev's alternative);
- the database per example and `JDBC_DATABASE_URL`;
- the varies `track = "kotlin"` key;
- alternatives rejected:
  - Gradle per example (lost: minutes per run, network at build time, and a build tool's output in every lesson);
  - `kotlinc` per example in a fresh JVM, if the batch design is kept (lost: seconds of startup per example, see the measured times);
  - free Maven coordinates in `files.deps`, as the Java track does (lost: transitive jars would drift and the lock could not catch it);
  - Kotlin scripts (`.kts`) for examples (lost: they are not how Kotlin programs are written, and the trap and file conventions use `.kt`).

- [ ] **Step 1: Failing tests** (unit tests in `run/kotlin.rs`, beside the helpers):
  - `kotlin_runner_takes_kotlin_blocks`;
  - `java_and_rust_examples_are_collected_as_before`;
  - `kotlin_command_shapes_are_parsed`;
  - `unknown_kotlin_command_is_an_error`;
  - `command_file_and_class_must_match_heading`;
  - `kotlin_deps_must_be_pin_names`;
  - `example_classpath_has_only_its_own_pins`;
  - `resolved_jars_must_match_the_lock`;
  - `plugin_pins_become_compiler_plugins`;
  - `exception_output_includes_stderr_and_exit_1`;
  - `compile_only_requires_a_failed_compile`;
  - `diagnostic_paths_are_normalized_to_heading_name`;
  - `banner_and_info_lines_are_dropped`;
  - `test_mode_normalizes_duration`;
  - `coroutine_hash_in_exception_is_normalized`;
  - `compile_cache_key_covers_code_pins_command_and_compiler`;
  - `kotlin_variant_of_core_file_is_collected`;
  - `varies_entry_matches_kotlin_track`;
  - `timeout_applies_to_run_not_compile`;
  - `missing_kotlin_toolchain_is_an_error`;
  - `postgresql_pin_needs_database_url`.

  The runs themselves are integration tests in `tests/it/run.rs`, `#[ignore]` unless a JDK and the pinned compiler (and `DATABASE_URL` for the database fixture) are present. `kotlin-examples` runs them with `--ignored kotlin_`. They cover:
  - `kotlin_example_runs_and_matches` (a hello-world with a string template);
  - `kotlin_exception_example_matches` (an uncaught `IllegalStateException` from `check`);
  - `kotlin_compile_error_matches` (a `val` reassigned and a nullable dereferenced, the real diagnostics);
  - `kotlin_coroutines_example_matches` (`runBlocking` with two `async` children, results printed in order);
  - `kotlin_test_mode_matches` (one passing and one failing test);
  - `kotlin_javap_mode_matches`;
  - `kotlin_ktor_test_application_matches` (a route called in-process);
  - `kotlin_postgres_example_gets_a_fresh_database`.
- [ ] **Step 2: Implement.** Teaching comments go at:
  - `KotlinRunner` as one more `Box<dyn Runner>` (Rust Book ch. 18);
  - the command-shape enum and its `match` (ch. 6, 19);
  - the generated `pom.xml` and classpath strings (ch. 8);
  - the lock comparison with `BTreeSet` (ch. 8);
  - the `Result` chains (ch. 9);
  - the compile cache key and `HashMap` of verdicts (ch. 8, 13);
  - the batch driver process and its timeout (ch. 16).
- [ ] **Step 3:** Run `run-examples content --track java` and `--track rust`, PT and EN. The results are identical to `main`, with the same counts and warnings. Paste the four summaries into the PR.
- [ ] **Step 4:** Run the synthetic Kotlin fixtures locally and in `kotlin-examples`. State in the PR:
  - the cold run time (empty caches) and the warm run time of the job, from the Actions log;
  - the per-example compile time cold and warm, and the projected time for the full track (about 380 Kotlin examples per language at the end of C2, from 31 masters × about 6 examples, plus the core variants later).
- [ ] **Step 5:** Paste into the PR one real failing compile, captured from `kotlin-examples` (not typed by hand): the fixture's code, its recorded `output` with the pinned compiler's diagnostics, and the job's line showing it matched. Then push a deliberately wrong recorded output on a throwaway commit, paste the job's mismatch report, and revert the commit before review.
- [ ] **Step 6: Commit.** `feat(content): Kotlin example runner`

**Done when:**
- Every test passes, including the ignored ones in `kotlin-examples`.
- The Java and Rust runs report the same numbers as before.
- `content.yml` has all three jobs green.
- **Commands QA Lambdaria runs from a clean checkout:**
  - `cargo test -p lambdaria-content --locked`;
  - with a JDK and `DATABASE_URL` set: `cargo test -p lambdaria-content --locked --test it -- --ignored run::kotlin_`;
  - `cargo run -p lambdaria-content --release --locked -- run-examples crates/content/tests/fixtures/kotlin-content --track kotlin --lang en`, which reports every fixture as matching;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track kotlin`, which reports 0 examples and passes;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track java --lang pt`, with the same summary as `main`.
- **A sample example passes:** QA writes a new 5-line Kotlin example into a scratch copy of the fixture tree (a `data class` printed with `toString` and `copy`), records its output by running it with the pinned compiler, and `run-examples` matches it. QA then changes one character of the recorded output and sees a mismatch.
- **A failing compile is real:** the PR shows the compile-only fixture's diagnostics as captured from CI (Step 5), and they match what QA gets locally with the same pinned compiler.
- **Time and cost:** the `kotlin-examples` job runs on a free standard runner, adds no paid service, finishes the fixtures in under 10 minutes cold and under 4 minutes warm, and the PR's projection for the full C2 track is under 20 minutes warm. If the projection is over, the Dev changes the design (for example the batch compile) before merging, not after.
- The ADR 034 Kotlin section exists, and `docs/content-format.md` and `content/TRANSLATING.md` describe Kotlin examples.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 13, 16, 18, 19.

### Task 2: Kotlin track skeleton (Conteúdo; QA Conteúdo)

**May run in parallel with Task 1:** it has no examples and no outputs.

**Files (public):**
- `content/kotlin/track.toml`: `id = "kotlin"`.
- `content/kotlin/pt.toml` and `content/kotlin/en.toml`: the track's `name` and `intro`.
- For each of the 8 islands, `content/kotlin/<island>/` with:
  - `island.toml`: `id`, `order` from 1 to 8, `atlas_regions = []`, `bosses = []`. The boss id is added by its boss task, because `check-quiz` requires a listed boss to exist;
  - `pt.toml` and `en.toml`: the island's `name` and a one-sentence `intro`.
- `content/i18n.toml`: add all 8 `kotlin/<island>` entries now, because PT and EN are written together, so EN is mandatory from the first master on. Update the comment line that counts the listed tracks.
- `content/GLOSSARY.md`: the Kotlin track and island names in PT and EN, and the Kotlin terms that stay in English in both languages (`null safety`, `smart cast`, `data class`, `sealed class`, `coroutine` used as a term in code, `suspend`, `Flow`, `dispatcher`, `extension function`, `scope function`, `lambda`). `tools/content/glossary-coverage.sh` passes.
- `content/README.md`: the tree gains `kotlin/`.

**Files (quiz):**
- `kotlin/.gitkeep`.
- `README.md`: the tree gains `kotlin/` and the `bosses/kotlin-*` naming.

**Behavior:**
- `check content` passes with 8 empty islands.
- Staging then shows a Kotlin tab with 8 islands and no masters. Island 1 is open and the others are locked (no boss yet, ADR 031). This is accepted while C2 runs, as C1 accepted it (choice 5).
- With M4 Task 17 on staging, the dock lists the Kotlin islands and they use the generic island tinted lilac (spec 6.1). Before Task 17 they are `NoMap` (ADR 040), and the catalog is the way in.

- [ ] **Step 1:** Write the files. Run `check content`, the quiz `check` and `tools/content/glossary-coverage.sh`.
- [ ] **Step 2: Commits.** `feat(content): Kotlin track skeleton` (public) and `chore: Kotlin track folder` (quiz). Quiz PR merged first.

**Done when:**
- Both CIs are green.
- QA Conteúdo sees the Kotlin tab on staging after the public merge's deploy.
- QA Conteúdo checks that the glossary has every island name in both languages.
- Not visual: the catalog already exists and nothing in its look changes.

**Reference:** none (content only).

### Tasks 3–41: Kotlin masters and bosses (Conteúdo; QA Conteúdo)

**One island per PR (owner, 2026-12-13).** Each island is delivered as one task: all its masters and its boss in one PR pair (quiz PR first, then the public PR), validated by QA Conteúdo on both heads. The per-master and boss task numbers below stay as the island's checklist; a board row covers the whole island (title `[Conteúdo] <track> Tasks X–Y: island N <id>`). Core variants still go in batches of 3–5 masters.

**Gate: no master task starts before Task 1 is on `main`.** Unlike C1, Conteúdo does not draft masters ahead on the runner's branch: the outputs must come from the merged runner.

The work goes island by island, in order: the island's masters in their `NN` order, then its boss. One task is one island (its masters and its boss) and one PR pair; the per-master steps below are its checklist, and its Done-when applies to every master in the PR.

**Procedure for every master task:**
- [ ] **Step 1:** Write `content/kotlin/<island>/<NN>-<master-id>/`:
  - `meta.toml`: `id`, `order`, `techniques`, `topic`, an `npc_look` from the existing look fields, chapters, files, `deps` (pin names), commands and `prerequisites`. No `atlas_id` and no `atlas_page` (spec 6.5: new masters have no "Open in Atlas" link);
  - `pt.md` and `en.md`: the front matter (title, NPC name, `hello`, `after`, technique names and descriptions) and the chapters.

  Write the same master in `lambdaria-quiz/kotlin/<island>/<NN>-<master-id>/` (`meta.toml`, `pt.toml`, `en.toml`). PT and EN are written together, and neither is a translation afterthought.
- [ ] **Step 2: Shape**, in the Atlas sizes. These are the C0 averages per master: about 11.6 questions, 1.6 traps, 3.9 incidents and 3 techniques.
  - 4 required chapters plus 1 extra. Each chapter has an idea file, one or two examples with real outputs, and 2–3 questions.
  - 1–2 traps (`find the line`, with an optional `nature` of `practice` or `security`) and 3–4 incidents (a log plus a question).
  - 10–14 questions in all, with at least 2 `bug` and 2 `complete`, the rest `choice`. All are tagged `kotlin`.
  - Notes on the lines that teach the point. Side panels where a table or a flow explains better than prose.
  - **"See it in":** Lambdaria has no Kotlin code, so no lesson points at a Lambdaria file as if it were Kotlin. Where the task names a Lambdaria file, it is a **comparison** ("the same idea in Lambdaria's Rust: ..."), by path, without copying its code. Where the task says "no Lambdaria link", the idea file names none.
  - Kotlin docs references as "see the Kotlin docs, \"<page title>\"" in the idea text or a note. Ktor, kotlinx.serialization and Exposed are cited by their own docs' page titles the same way.
- [ ] **Step 3:** Run, from both checkouts side by side:
  - `run-examples content --track kotlin --only kotlin/<island> --lang pt`, then `--lang en`;
  - `check content`;
  - `check-quiz` (no baseline writes);
  - `pair --n 10 --seed <PR number>`.
- [ ] **Step 4:** Open both PRs and link them. Paste the `pair` output and the `run-examples` summaries into the quiz PR body. Send both to QA Conteúdo.
- [ ] **Step 5: Commits.** `feat(content): kotlin <master-id>` in each repository.

**Done when (every master task):**
- `ci`, `content.yml` (all jobs) and the quiz `check` (run against the public branch) are green.
- `check content` reports no length warning, and the PT/EN structure is equal.
- `check-quiz` reports no gap or length finding, with no baseline change.
- Every `output` was produced by `run-examples`. QA Conteúdo reruns one example from a clean checkout.
- QA Conteúdo approves both heads after the `pair` review and the originality spot-check.
- The pair is merged quiz first, then public, and `deploy-staging` is green.
- Not visual.

**Procedure for every boss task:**
- [ ] **Step 1:** Write `lambdaria-quiz/bosses/<boss-id>/`:
  - `meta.toml`: `island = "kotlin/<island>"`, `requires` (all the island's masters), 8 phase 1 attacks (formats `stack`, `log` and `ticket`, each one's right technique taught by a required master) and 4 phase 2 items (`choice`, `bug` or `complete`, tagged `kotlin`);
  - `pt.toml` and `en.toml`: the name, lines, attack texts and phase 2 texts.
- [ ] **Step 2:** Add the boss id to `content/kotlin/<island>/island.toml` `bosses`.
- [ ] **Step 3:** Run `check content`, `check-quiz` and `pair`.
- [ ] **Step 4: Commits.** `feat(content): kotlin boss <boss-id>` in each repository.

**Done when (every boss task):**
- Both CIs are green.
- The boss passes `check-quiz` (techniques taught, gap checks).
- On staging, QA Conteúdo beats the boss with an account that has done the island, and the next Kotlin island opens.
- The boss shows the generic figure. No Designer review.
- For island 1, QA Conteúdo also confirms a guest can fight it.

**Reference:** listed per master as the official Kotlin docs pages (kotlinlang.org/docs, by page title and file name). Boss tasks: none (content only).

#### Island 1 · `kotlin-fundamentals`

**Delivery:** Tasks 3–7 ship together as one PR pair (one island per PR).

**Task 3 · 01 `kotlin-first-program`**
- **Chapters:**
  1. a first program (`fun main`, `println`, `kotlinc ... -include-runtime -d` and `java -jar`, the `MainKt` class name);
  2. values (`val`, `var`, type inference and annotations, `const val`);
  3. reading the compiler (location, `error:` vs `warning:`, the first diagnostic first), shown with a compile-only example;
  4. string templates (`$name`, `${expr}`, multiline raw strings, `trimIndent`), and `System.err.println` for errors;
  5. extra: what the jar holds, and why `-include-runtime` matters.
- **Traps:** a `val` reassigned in a loop. **Incidents:** errors lost because they went to stdout; a jar that fails at start for a missing Kotlin runtime.
- **See it in:** no Lambdaria link (no Kotlin code). Compare: Lambdaria's own first program, `crates/server/src/main.rs`.
- **Reference:** Kotlin docs "Basic syntax" (`basic-syntax.html`), "Kotlin command-line compiler" (`command-line.html`), "Strings" (`strings.html`).

**Task 4 · 02 `kotlin-types-and-control-flow`**
- **Chapters:**
  1. numbers (`Int`, `Long`, `Double`, literals, no implicit widening, `toLong()` and friends);
  2. overflow (silent wrap of `Int`, `Math.addExact`, choosing `Long`), and integer division;
  3. `Char` and `String` (indexes, `Char` is not a number, comparisons);
  4. expressions (`if` and `when` as expressions, `when` with subjects and ranges, `for` over ranges, `until`, `downTo`, `step`, labels);
  5. extra: unsigned types, and `Unit` as the value of a statement-like function.
- **Traps:** an `Int` sum that overflows silently. **Incidents:** a negative total in a log after an overflow; an off-by-one from `..` instead of `until`.
- **See it in:** no Lambdaria link. Compare: checked tile math in `crates/shared/src/path.rs`.
- **Reference:** Kotlin docs "Numbers" (`numbers.html`), "Control flow" (`control-flow.html`), "Unsigned integer types" (`unsigned-integer-types.html`).

**Task 5 · 03 `kotlin-functions-and-extensions`**
- **Chapters:**
  1. functions (block and single-expression bodies, return types, `Unit`);
  2. default and named arguments, `vararg` and the spread operator;
  3. top-level and local functions, `infix`;
  4. extension functions and properties, and static resolution (an extension never overrides a member);
  5. extra: where extensions should live, and imports of extensions.
- **Traps:** an extension that shadows a member and is never called. **Incidents:** a call with swapped positional arguments of the same type.
- **See it in:** no Lambdaria link.
- **Reference:** Kotlin docs "Functions" (`functions.html`), "Extensions" (`extensions.html`).

**Task 6 · 04 `kotlin-classes-and-objects`**
- **Chapters:**
  1. classes and primary constructors, `init`, properties with `val`/`var`;
  2. custom accessors, backing fields, `private set`;
  3. final by default, `open`, `override`, abstract classes and interfaces with default methods;
  4. `object`, `companion object` and factories, and visibility (`private`, `protected`, `internal`, `public`);
  5. extra: initialization order, and calling an `open` member from a constructor.
- **Traps:** a public `var` that breaks an invariant. **Incidents:** a log of a half-initialized object from an `open` call in `init`.
- **See it in:** no Lambdaria link. Compare: private fields and constructors in `crates/shared/src/content.rs`.
- **Reference:** Kotlin docs "Classes" (`classes.html`), "Properties" (`properties.html`), "Interfaces" (`interfaces.html`), "Object declarations and expressions" (`object-declarations.html`), "Visibility modifiers" (`visibility-modifiers.html`).

**Task 7 · boss `kotlin-val-keeper`.** It requires Tasks 3–6.

#### Island 2 · `kotlin-null-safety`

**Delivery:** Tasks 8–12 ship together as one PR pair (one island per PR).

**Task 8 · 01 `kotlin-nullable-types`**
- **Chapters:**
  1. `String` vs `String?`, and dereferencing a nullable as a compile-only example;
  2. safe calls and chains, the Elvis operator;
  3. `!!` and the `NullPointerException` it throws, with its real stack trace;
  4. `?.let`, `lateinit` and `by lazy` instead of nullable properties;
  5. extra: where nulls still enter a Kotlin program (Java calls, reflection, initialization order).
- **Traps:** a `!!` on a value read from a map. **Incidents:** an NPE log from a `!!`; an `UninitializedPropertyAccessException` log from a `lateinit`.
- **See it in:** no Lambdaria link. Compare: Rust's `Option` in `crates/shared/src/world.rs` (`may_enter` returns a reason or nothing).
- **Reference:** Kotlin docs "Null safety" (`null-safety.html`), "Properties" (`properties.html`, late-initialized properties), "Delegated properties" (`delegated-properties.html`, lazy).

**Task 9 · 02 `kotlin-smart-casts-and-type-checks`**
- **Chapters:**
  1. `is` and smart casts, in `if` and `when`;
  2. when a smart cast is refused (a `var` property, a custom getter, a value from another module), as a compile-only example;
  3. `as` and `as?`, and `ClassCastException`;
  4. `Any`, `Unit` and `Nothing`; `?: return`, `?: throw` and `error(...)`;
  5. extra: `TODO()` and `Nothing` in type inference.
- **Traps:** an unsafe `as` on an `Any` from a parsed payload. **Incidents:** a `ClassCastException` log.
- **See it in:** no Lambdaria link.
- **Reference:** Kotlin docs "Type checks and casts" (`typecasts.html`), "Exceptions" (`exceptions.html`, the Nothing type).
- **Prerequisite:** Task 8.

**Task 10 · 03 `kotlin-data-and-value-classes`**
- **Chapters:**
  1. `data class`: `equals`, `hashCode`, `toString`, `copy`, destructuring;
  2. structural `==` vs referential `===`, and a non-data class's `equals`;
  3. boxing: `Int` vs `Int?`, `===` on boxed numbers, `IntArray` vs `Array<Int>`;
  4. `@JvmInline value class` for typed ids;
  5. extra: a data class's `var` property as a `HashSet` key.
- **Traps:** a mutable data class mutated while inside a `HashSet`. **Incidents:** a log of two "equal" ids compared with `===`.
- **See it in:** no Lambdaria link. Compare: the newtype ids in `crates/shared/src/content.rs`.
- **Reference:** Kotlin docs "Data classes" (`data-classes.html`), "Equality" (`equality.html`), "Inline value classes" (`inline-classes.html`), "Arrays" (`arrays.html`).

**Task 11 · 04 `kotlin-sealed-and-enum-classes`**
- **Chapters:**
  1. enum classes with properties and methods, `entries`;
  2. sealed classes and sealed interfaces;
  3. exhaustive `when` as an expression, and the compile error when a case is missing (compile-only example);
  4. modeling a state machine so invalid states cannot be written;
  5. extra: sealed vs enum vs an open hierarchy, and `else` branches that hide new cases.
- **Traps:** an `else` branch that swallows a new subclass. **Incidents:** a log of an order in an impossible state.
- **See it in:** no Lambdaria link. Compare: `ClientMsg` and `ServerMsg` in `crates/shared/src/protocol.rs`.
- **Reference:** Kotlin docs "Sealed classes and interfaces" (`sealed-classes.html`), "Enum classes" (`enum-classes.html`), "Control flow" (`control-flow.html`, when).

**Task 12 · boss `kotlin-double-bang`.** It requires Tasks 8–11.

#### Island 3 · `kotlin-collections`

**Delivery:** Tasks 13–17 ship together as one PR pair (one island per PR).

**Task 13 · 01 `kotlin-collections`**
- **Chapters:**
  1. `List`, `Set` and `Map` vs `MutableList`, `MutableSet` and `MutableMap`;
  2. read-only is not immutable (a cast back, a shared mutable list);
  3. building collections (`listOf`, `buildList`, `mutableMapOf`, `getOrPut`, `getOrElse`);
  4. ordering (`mapOf` keeps insertion order, `sortedMapOf`, `sortedBy`), and why `HashMap` order is not a contract;
  5. extra: `ArrayDeque`, and choosing a collection.
- **Traps:** a getter that returns the internal mutable list. **Incidents:** a list changed from outside a class through a read-only view.
- **See it in:** no Lambdaria link. Compare: `BTreeMap` and `BTreeSet` in `crates/shared/src/progress.rs`.
- **Reference:** Kotlin docs "Collections overview" (`collections-overview.html`).

**Task 14 · 02 `kotlin-lambdas-and-collection-operations`**
- **Chapters:**
  1. function types and lambdas, `it`, trailing lambda syntax;
  2. `map`, `filter`, `flatMap`, `first`/`firstOrNull`;
  3. `fold`, `groupBy`, `associate`, `partition`, `sumOf`;
  4. function references and capturing `var`s in lambdas;
  5. extra: higher-order functions of your own, and returning a lambda.
- **Traps:** `first` on a list that may be empty. **Incidents:** a `NoSuchElementException` log; a total computed twice by a lambda with a side effect.
- **See it in:** no Lambdaria link. Compare: the iterator chains in `crates/content/src/check.rs`.
- **Reference:** Kotlin docs "Higher-order functions and lambdas" (`lambdas.html`), "Collection transformation operations" (`collection-transformations.html`).

**Task 15 · 03 `kotlin-generics-and-variance`**
- **Chapters:**
  1. generic classes and functions;
  2. upper bounds and `where`;
  3. declaration-site variance (`out`, `in`) and why `List<String>` is a `List<Any>` but `MutableList` is not (compile-only example);
  4. use-site variance and star projections;
  5. extra: type erasure on the JVM, and a cast to a generic type that checks nothing.
- **Traps:** an unchecked cast to `List<T>`. **Incidents:** a `ClassCastException` far from the cast that caused it.
- **See it in:** no Lambdaria link. Compare: the `T: Serialize` helpers in `crates/shared/src/protocol.rs`.
- **Reference:** Kotlin docs "Generics: in, out, where" (`generics.html`).

**Task 16 · 04 `kotlin-scope-functions-and-dsls`**
- **Chapters:**
  1. `let`, `run`, `with`, `apply`, `also`: receiver vs argument, result vs object;
  2. lambdas with receiver;
  3. a type-safe builder for a small structure (an HTML-like tree or a config), printed;
  4. `@DslMarker` and the leak it stops, as a compile-only example;
  5. extra: operator conventions (`plus`, `get`, `invoke`) and when they mislead.
- **Traps:** an `apply` block that reads an outer `this` by mistake. **Incidents:** a log of a nested builder writing to the wrong parent.
- **See it in:** no Lambdaria link.
- **Reference:** Kotlin docs "Scope functions" (`scope-functions.html`), "Type-safe builders" (`type-safe-builders.html`), "Operator overloading" (`operator-overloading.html`).
- **Prerequisite:** Task 14.

**Task 17 · boss `kotlin-mutable-mirage`.** It requires Tasks 13–16.

#### Island 4 · `kotlin-errors`

**Delivery:** Tasks 18–21 ship together as one PR pair (one island per PR).

**Task 18 · 01 `kotlin-exceptions-and-preconditions`**
- **Chapters:**
  1. `throw`, uncaught exceptions, the stack trace and exit code 1;
  2. no checked exceptions, and `try` and `throw` as expressions;
  3. `finally` and `use` for anything `Closeable`;
  4. `require`, `requireNotNull`, `check`, `error`: which exception each throws and when to use it;
  5. extra: exceptions vs return values for expected failures (`toIntOrNull`, `getOrNull`).
- **Traps:** a `catch (e: Exception)` that hides a bug. **Incidents:** a log with an exception rethrown without its cause; a leaked file handle.
- **See it in:** no Lambdaria link. Compare: `ExitCode` in `crates/content/src/main.rs`.
- **Reference:** Kotlin docs "Exceptions" (`exceptions.html`).

**Task 19 · 02 `kotlin-result-and-runcatching`**
- **Chapters:**
  1. `Result<T>`, `runCatching`, `isSuccess` and `getOrNull`;
  2. `getOrElse`, `getOrDefault`, `map`, `recover`, `fold`;
  3. what `runCatching` catches too (every `Throwable`, including `CancellationException` and errors), shown with a deterministic example;
  4. `toIntOrNull`-style APIs and nullable returns as the lighter choice;
  5. extra: why `Result` is not a general error type for public APIs.
- **Traps:** a `runCatching` around a `suspend` call that swallows cancellation. **Incidents:** a log of a failure turned into a silent default.
- **See it in:** no Lambdaria link. Compare: the `?` chains in `crates/content/src/error.rs`.
- **Reference:** Kotlin docs "Exceptions" (`exceptions.html`); the `kotlin.Result` API page.
- **Prerequisite:** Task 18.

**Task 20 · 03 `kotlin-error-modeling`**
- **Chapters:**
  1. a sealed result type for a domain operation;
  2. domain errors vs bugs: what returns, what throws;
  3. mapping errors at a boundary (an HTTP status, a message) and keeping the cause;
  4. `@Throws` for Java callers, and documenting failures;
  5. extra: collecting many validation errors instead of stopping at the first.
- **Traps:** an error message that leaks a secret (`nature = "security"`). **Incidents:** a log whose cause chain is cut at the top.
- **See it in:** no Lambdaria link. Compare: `load_tree` collecting `Vec<ContentError>` (`crates/content/src/lesson.rs`, `crates/content/src/error.rs`).
- **Reference:** Kotlin docs "Sealed classes and interfaces" (`sealed-classes.html`), "Calling Kotlin from Java" (`java-to-kotlin-interop.html`, checked exceptions).
- **Prerequisite:** Task 11.

**Task 21 · boss `kotlin-silent-catch`.** It requires Tasks 18–20.

#### Island 5 · `kotlin-coroutines`

**Delivery:** Tasks 22–26 ship together as one PR pair (one island per PR).

**Task 22 · 01 `kotlin-coroutine-basics`**
- **Chapters:**
  1. `suspend` functions, `runBlocking`, `delay`;
  2. `launch` and `Job`, `async` and `await`;
  3. structured concurrency: `coroutineScope` waits for its children, and a failed child cancels its siblings;
  4. coroutines vs threads: 10,000 coroutines in one example, results printed in order;
  5. extra: `GlobalScope` and why structured scopes replace it.
- **Traps:** an `async` whose result is never awaited. **Incidents:** a log of work that kept running after its request ended.
- **See it in:** no Lambdaria link. Compare: Tokio tasks and `tokio::select!` in `crates/server/src/ws.rs`.
- **Reference:** Kotlin docs "Coroutines basics" (`coroutines-basics.html`), "Composing suspending functions" (`composing-suspending-functions.html`).
- **Prerequisite:** Task 14 (lambdas).

**Task 23 · 02 `kotlin-dispatchers-and-shared-state`**
- **Chapters:**
  1. dispatchers (`Default`, `IO`, `Unconfined`), and `withContext`;
  2. a blocking call inside a coroutine, and moving it to `Dispatchers.IO`, with output that prints only order, never time;
  3. `limitedParallelism` for a bounded resource;
  4. shared mutable state: a lost update, then `Mutex` and atomics;
  5. extra: thread confinement, and why `synchronized` does not fit `suspend` code.
- **Traps:** `Thread.sleep` inside a coroutine. **Incidents:** a latency log where one blocking call stalls a dispatcher.
- **See it in:** no Lambdaria link. Compare: `spawn_blocking` is the Rust counterpart; Lambdaria's server keeps its shared state in room tasks (`crates/server/src/room.rs`, ADR 010).
- **Reference:** Kotlin docs "Coroutine context and dispatchers" (`coroutine-context-and-dispatchers.html`), "Shared mutable state and concurrency" (`shared-mutable-state-and-concurrency.html`).

**Task 24 · 03 `kotlin-cancellation-and-exceptions`**
- **Chapters:**
  1. cooperative cancellation: a loop that ignores it, then `isActive` and `ensureActive`;
  2. `withTimeout` and `withTimeoutOrNull`;
  3. `CancellationException`: never swallow it, clean up in `finally`, `NonCancellable`;
  4. failures: `SupervisorJob`, `supervisorScope`, `CoroutineExceptionHandler`;
  5. extra: exceptions from `async` vs `launch`.
- **Traps:** a `catch (e: Exception)` that eats cancellation. **Incidents:** a log of calls to a slow dependency piling up without a timeout; a crash of every sibling from one failed child.
- **See it in:** no Lambdaria link. Compare: the timeouts and limits in `crates/server/src/limit.rs`.
- **Reference:** Kotlin docs "Cancellation and timeouts" (`cancellation-and-timeouts.html`), "Coroutine exceptions handling" (`exception-handling.html`).
- **Prerequisites:** Tasks 19 and 22.

**Task 25 · 04 `kotlin-flows-and-channels`**
- **Chapters:**
  1. cold `Flow`: builders, `collect`, nothing runs until collected;
  2. operators (`map`, `filter`, `take`, `onEach`, `catch`), and `flowOn`;
  3. `StateFlow` and `SharedFlow` (hot flows), and conflation;
  4. `Channel`: buffered vs rendezvous, closing, fan-out to workers;
  5. extra: backpressure with `buffer` and `conflate`.
- **Traps:** a flow collected twice that repeats its side effect. **Incidents:** memory growth behind an unlimited channel.
- **See it in:** no Lambdaria link. Compare: rooms as tasks with a channel (`crates/server/src/room.rs`, ADR 010).
- **Reference:** Kotlin docs "Asynchronous Flow" (`flow.html`), "Channels" (`channels.html`).

**Task 26 · boss `kotlin-blocked-dispatcher`.** It requires Tasks 22–25.

#### Island 6 · `kotlin-backend`

**Delivery:** Tasks 27–31 ship together as one PR pair (one island per PR).

**Task 27 · 01 `kotlin-ktor-routing`**
- **Chapters:**
  1. a Ktor application module and the routing DSL, called in-process with `testApplication`;
  2. path and query parameters, and validating them;
  3. `call.respond`, status codes, and `StatusPages` for errors;
  4. route grouping, and `install` of plugins in order;
  5. extra: `embeddedServer` and the engine, explained (no port is opened in examples).
- **Traps:** an error handler that answers 200. **Incidents:** a 500 log caused by a `!!` on a missing parameter.
- **See it in:** no Lambdaria link. Compare: Lambdaria's Axum routes in `crates/server/src/content/routes.rs`.
- **Reference:** Ktor docs "Routing" (`server-routing.html`), "Testing in Ktor Server" (`server-testing.html`), "Status pages" (`server-status-pages.html`).
- **Prerequisites:** core `http-rest`; Tasks 16 and 22.

**Task 28 · 02 `kotlin-serialization-json`**
- **Chapters:**
  1. `@Serializable` and `Json.encodeToString`/`decodeFromString`;
  2. `Json { ignoreUnknownKeys; explicitNulls; encodeDefaults }` and defaults for new fields;
  3. sealed polymorphism with a class discriminator;
  4. versioned messages and backward compatibility;
  5. extra: content negotiation in Ktor with kotlinx JSON.
- **Traps:** a new required field that breaks old clients. **Incidents:** a log of a field silently ignored because of `ignoreUnknownKeys`.
- **See it in:** no Lambdaria link. Compare: the versioned envelope in `crates/shared/src/protocol.rs` (ADR 002).
- **Reference:** Kotlin docs "Serialization" (`serialization.html`); the kotlinx.serialization guide ("Kotlin Serialization Guide"); Ktor docs "Content negotiation and serialization" (`server-serialization.html`).
- **Prerequisite:** Task 11.

**Task 29 · 03 `kotlin-exposed-postgres`**
- **Chapters:**
  1. JDBC and a pool (`HikariCP`), and `Database.connect` in Exposed;
  2. Exposed tables and the DSL: insert, select, update;
  3. binds vs SQL built from strings, and SQL injection;
  4. `transaction {}`: commit, rollback on exception, nullable columns;
  5. extra: migrations as an idea (Flyway-style versioned scripts), and the N+1 query in Exposed's DAO.
- **Traps:** a raw SQL string built with a template from input (`nature = "security"`). **Incidents:** a pool timeout log; a half-written change after an exception outside a transaction.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/db.rs` and `crates/server/migrations/` (ADR 022).
- **Reference:** Exposed docs (jetbrains.com/help/exposed, "Get started with Exposed", "Transactions"); Kotlin docs none.
- **Prerequisites:** core `relational-sql` and `transactions-acid`; Task 18.

**Task 30 · 04 `kotlin-ktor-websockets-and-plugins`**
- **Chapters:**
  1. the WebSockets plugin, a session, `incoming` and `outgoing`, tested in-process;
  2. one coroutine per session, and broadcasting to a room through a `SharedFlow`;
  3. `CallLogging` and SLF4J, and no secrets in logs;
  4. the `RateLimit` plugin and frame size limits;
  5. extra: graceful shutdown that drains sessions.
- **Traps:** logging a session cookie (`nature = "security"`). **Incidents:** a log where one slow client stalls a broadcast.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/ws.rs`, `room.rs` and `limit.rs`.
- **Reference:** Ktor docs "WebSockets" (`server-websockets.html`), "Rate limiting" (`server-rate-limit.html`).
- **Prerequisites:** Tasks 25 and 27.

**Task 31 · boss `kotlin-stalled-route`.** It requires Tasks 27–30.

#### Island 7 · `kotlin-tooling`

**Delivery:** Tasks 32–36 ship together as one PR pair (one island per PR).

**Task 32 · 01 `kotlin-gradle-builds`**
- **Chapters:**
  1. `settings.gradle.kts` and `build.gradle.kts`: plugins, repositories, dependencies (shown, not run);
  2. version catalogs (`libs.versions.toml`);
  3. multi-module builds, `api` vs `implementation`, and `internal` across modules, with a runnable compile-only example of an `internal` used from outside;
  4. the Gradle wrapper and dependency locking;
  5. extra: the Kotlin JVM toolchain setting and compiler options in Gradle.
- Examples that run are plain `kotlinc` programs; Gradle files and commands are shown without an output (Global Constraints).
- **Traps:** a dynamic version (`+`) in a dependency. **Incidents:** a CI log broken by a dependency that changed under a dynamic version.
- **See it in:** no Lambdaria link. Compare: the root `Cargo.toml` workspace and `Cargo.lock` (ADR 001), and the pinned lock of the Kotlin examples in `crates/content/data/kotlin-examples/` (Task 1).
- **Reference:** Kotlin docs "Gradle" (`gradle.html`), "Configure a Gradle project" (`gradle-configure-project.html`), "Compiler options in the Kotlin Gradle plugin" (`gradle-compiler-options.html`).
- **Prerequisite:** Task 6.

**Task 33 · 02 `kotlin-unit-tests`**
- **Chapters:**
  1. `kotlin.test` on JUnit 5: `@Test`, `assertEquals`, the console report (a test-mode example);
  2. `assertFailsWith`, `assertNotNull` and smart casts after it;
  3. test names with backticks, one behavior per test, arrange–act–assert;
  4. a failing test and reading its report;
  5. extra: `@BeforeTest`, test fixtures, parameterized tests as an idea.
- **Traps:** a test with no assertion. **Incidents:** a CI log where a test passed because its exception was caught.
- **See it in:** no Lambdaria link. Compare: `crates/content/tests/`.
- **Reference:** Kotlin docs "Test code using JUnit in JVM" (`jvm-test-using-junit.html`).

**Task 34 · 03 `kotlin-testing-coroutines-and-fakes`**
- **Chapters:**
  1. `runTest` and virtual time: a `delay(10_000)` that takes no real time;
  2. `StandardTestDispatcher`, `advanceUntilIdle`, injecting dispatchers;
  3. fakes through interfaces (a clock, a repository) vs mocking libraries;
  4. testing Ktor routes with `testApplication` inside a test;
  5. extra: the causes of flaky tests, and Turbine-style flow testing as an idea.
- **Traps:** a test that sleeps for real. **Incidents:** a flaky test log caused by a shared static clock.
- **See it in:** no Lambdaria link. Compare: the injected clock in `crates/server/src/clock.rs` and `KeySource` in `crates/server/src/receipt.rs`.
- **Reference:** the kotlinx-coroutines-test API docs (kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-test); Ktor docs "Testing in Ktor Server" (`server-testing.html`).
- **Prerequisites:** Tasks 24, 27 and 33.

**Task 35 · 04 `kotlin-lint-format-docs`**
- **Chapters:**
  1. compiler warnings, and `-Werror` in a compile-only example;
  2. the Kotlin coding conventions, ktlint and detekt (explained; their reports shown as `text` blocks without an output, since neither is in the pin table);
  3. KDoc (`/** */`, `@param`, `@return`) and Dokka;
  4. a CI pipeline: format, lint, test, build;
  5. extra: `@Suppress` with a reason, and opt-in annotations (`@OptIn`).
- **Traps:** a blanket `@Suppress`. **Incidents:** a CI log failing on a new warning after a compiler update.
- **See it in:** no Lambdaria link. Compare: `.github/workflows/ci.yml` (fmt, clippy with `-D warnings`, test, build).
- **Reference:** Kotlin docs "Coding conventions" (`coding-conventions.html`), "Document Kotlin code: KDoc" (`kotlin-doc.html`), "Introduction to Dokka" (`dokka-introduction.html`).

**Task 36 · boss `kotlin-red-build`.** It requires Tasks 32–35.

#### Island 8 · `kotlin-jvm-interop`

**Delivery:** Tasks 37–41 ship together as one PR pair (one island per PR).

**Task 37 · 01 `kotlin-calling-java`**
- **Chapters:**
  1. calling Java classes from the JDK, with getters and setters used as properties. An example has one file, so it cannot ship its own `.java` file;
  2. platform types (`String!`): an NPE from a Java method that returns null;
  3. nullability annotations (JSpecify) and how they turn platform types into `T` or `T?`;
  4. SAM conversions, Java collections as Kotlin ones, and checked exceptions;
  5. extra: Java `Optional` and streams from Kotlin.
- Examples use JDK classes and the `jspecify` pin; a Java side of the lesson's own, if needed, is shown as a `java` block without an output.
- **Traps:** a platform-typed value stored as non-null and failing later. **Incidents:** an NPE log far from the Java call that returned null.
- **See it in:** no Lambdaria link. Cross-track: the Java track's `kotlin-for-java` (the Atlas `kotlin-para-java`) teaches the same boundary from the Java side.
- **Reference:** Kotlin docs "Calling Java from Kotlin" (`java-interop.html`).
- **Prerequisite:** Task 8.

**Task 38 · 02 `kotlin-from-java`**
- **Chapters:**
  1. file facades (`PrecoKt`) and `@file:JvmName`;
  2. `@JvmStatic`, companions and objects as Java sees them;
  3. `@JvmOverloads` for default arguments, `@JvmField`;
  4. `@Throws`, and what Java sees of `T?` (annotations in the bytecode), shown with the bytecode mode;
  5. extra: `internal` names and `@JvmName` for clashes.
- **Traps:** a Kotlin function with default arguments called from Java without `@JvmOverloads`. **Incidents:** a Java caller's compile error log after a Kotlin signature changed.
- **See it in:** no Lambdaria link.
- **Reference:** Kotlin docs "Calling Kotlin from Java" (`java-to-kotlin-interop.html`), "Annotations" (`annotations.html`).
- **Prerequisite:** Task 37.

**Task 39 · 03 `kotlin-inline-reified-sequences`**
- **Chapters:**
  1. `inline` functions: what is copied, and the bytecode with and without it;
  2. non-local returns, `crossinline`, `noinline`;
  3. `reified` type parameters instead of passing a `Class`;
  4. `Sequence` vs `List` pipelines: counting the elements each step touches (deterministic counts, no timings);
  5. extra: boxing in generic code, and primitive arrays.
- **Traps:** a `return` in a lambda that leaves the outer function. **Incidents:** a memory log of a long `List` pipeline copying at every step.
- **See it in:** no Lambdaria link. Compare: monomorphization in Rust generics (the C1 master `rust-zero-cost-and-memory-layout`).
- **Reference:** Kotlin docs "Inline functions" (`inline-functions.html`), "Sequences" (`sequences.html`), "Returns and jumps" (`returns.html`).
- **Prerequisites:** Tasks 14 and 15.

**Task 40 · 04 `kotlin-bytecode-and-runtime`**
- **Chapters:**
  1. reading `javap -c -p` output (a bytecode-mode example);
  2. what a `data class`, a `companion object` and a `when` over a sealed type compile to;
  3. lambdas: `invokedynamic` vs generated classes, and the stdlib on the classpath;
  4. the JIT and warm-up, explained; why a first measurement lies (no timing is printed);
  5. extra: other Kotlin targets (Native, Wasm, JS, Multiplatform) as an idea.
- **Traps:** a micro-benchmark run once, cold. **Incidents:** a startup-time log after the Kotlin runtime was shaded twice.
- **See it in:** no Lambdaria link. Compare: the `.wasm` size step of `.github/workflows/ci.yml` (ADR 037), the same habit of measuring what ships.
- **Reference:** Kotlin docs "Get started with Kotlin/JVM" (`jvm-get-started.html`), "Kotlin Multiplatform" (`multiplatform.html`).

**Task 41 · boss `kotlin-boxed-ghost`.** It requires Tasks 37–40.

### Tasks 42–65 and 67–71: Kotlin variants of the core (Conteúdo; QA Conteúdo)

The format already exists (ADR 035, C1 Tasks 3 and 4), so these need only Task 1 on `main`. They start after island 8's boss (Task 41) is merged, so the track is complete first (choice 6). One task is one batch of 3–5 masters of one core island, in the core's order, as one PR pair. Bound chapters come from `docs/content-tagging-c0.md`.

**Procedure (every batch):**
- [ ] **Step 1: Neutral chapters.**
  - For each Java code block of an `example` or `idea` file, add a `kotlin` variant in PT and EN, with its own file name, command and deps (pin names), its real output, and notes on the same teaching lines (ADR 035: `[[chapters.files.variants]]` with `track = "kotlin"`, and an info string `kotlin name=<file>`).
  - The Kotlin program teaches the same point, in idiomatic Kotlin (Review Focus 6). It does not need the Java one's line count. PT and EN Kotlin copies have the same line count as each other.
  - JVM facts stay JVM facts: a Java example about the JVM (GC, threads, `BigDecimal`) may keep the same API in Kotlin, written the Kotlin way.
  - Blocks in `sql`, `yaml`, `bash` and other non-track languages are shown to every track and get no variant.
  - A core example whose Java deps are not in the Kotlin pin table waits for a Dev pin PR. The Tech Lead checks the batch's deps and files that PR before delegating the batch.
- [ ] **Step 2: Language-bound chapters.** Write a Kotlin chapter variant (ADR 035: `[[chapters.variants]]`, a `# Title {track=kotlin}` heading): own title, summary, idea, examples, notes and slots, about the Kotlin way of doing the same thing. Examples:
  - money with `BigDecimal` and Kotlin operators, or minor units in a value class;
  - Exposed's DAO instead of JPA for the N+1 chapter (or JPA from Kotlin, with the `kotlin-jpa` and all-open plugins explained);
  - Kotlin collections and sequences instead of Java streams;
  - coroutines next to Java threads for the concurrency chapters.

  Its questions are new ids tagged `kotlin`.
- [ ] **Step 3: Quiz.**
  - Every question, trap and incident with Java code gets a same-id `kotlin` variant (ADR 035), in PT and EN, with `name` set where the file name differs.
  - A question tagged `java` only because its code is SQL, YAML or shell, and which needs no Java to answer, may have been retagged `neutral` in C1. If C1 has not reached that batch, the retag is done here, listed in the PR with its reason, and C1's batch reuses it.
- [ ] **Step 4:** Run `run-examples --track kotlin --only core/<island>` (PT and EN), `check content`, `check-quiz` (per track, no baseline writes) and `pair`.
- [ ] **Step 5: Commits.** `feat(content): core <island> <NN–NN> in Kotlin` in each repository.

**Done when (every batch):**
- All three CIs are green, and the per-track gap and length checks for `kotlin` pass with no baseline entry.
- QA Conteúdo plays one chapter of the batch on staging as a Kotlin account and as a Java account. The Kotlin account sees the Kotlin file names, code and questions. The Java account sees no change. Where the batch's core masters already have Rust variants, a Rust account sees no change either.
- QA Conteúdo reviews the `pair` sample.
- Not visual.
- If a batch's PR goes over about 30k words, the Tech Lead splits it before delegating.

| Task | Core island | Masters (NN) | Bound chapters to write in Kotlin | Notes |
|---|---|---|---|---|
| 42 | Networking + AI | networking 01–03, ai 01–02 | 2 (networking 02, 03) | first batch: the Tech Lead reviews it before the next starts |
| 43 | Algorithms | 01–04 | about 7 (`algo-java`, `algo-binary-search`, `algo-memory`) | `algo-java` follows C1 open question 2 |
| 44 | Algorithms | 05–08 | about 4 | |
| 45 | Algorithms | 09–12 | 0 | |
| 46 | Algorithms | 13–15 | about 4 (`algo-concurrent`) | coroutines next to threads |
| 47 | Algorithms | 16–17 | about 6 (`algo-rolling-hash`, `algo-collections`) | small in masters, heavy in bound chapters |
| 48 | Algorithms | 18–21 | 0 | |
| 49 | Algorithms | 22–25 | about 6 (`coding-bits`, `coding-practical-java`) | |
| 50 | Delivery | 01–05 | about 3 (`testing`, `containers-12-factor`) | `testing` uses JUnit 5 (decision 2) |
| 51 | Delivery | 06–09 | 0 | |
| 52 | Data | 01–04 | about 6 (`transactions-acid`, `orm-jpa-n1`) | the Kotlin N+1 chapter uses Exposed |
| 53 | Data | 05–08 | about 1 | |
| 54 | HTTP & Security | 01–05 | 0 | |
| 55 | HTTP & Security | 06–10 | 1 (`cors-csp`) | |
| 56 | Scale & Observability | 01–03 | 2 | |
| 57 | Scale & Observability | 04–06 | 1 | |
| 58 | Architecture | 01–04 | 0 | |
| 59 | Architecture | 05–08 | 1 (`real-time`) | |
| 60 | Architecture | 09–11 | 0 | |
| 61 | Fintech | 01–04 | about 4 (`fin-money`) | |
| 62 | System Design | 01–04 | 0 | |
| 63 | System Design | 05–08 | 0 | |
| 64 | Career | 01–05 | 0 | |
| 65 | Career | 06–09 | 2 (`project-service`, `project-platform`) | |
| 67 | Networking + AI | networking 04, ai 03–05 | 0 | insertion-ordered `mutableMapOf` and `toSortedMap` in the tokenizer; formatted numbers with an explicit `Locale` |
| 68 | Architecture | 14–17 | 0 | data classes; `by` delegation for the decorator; Kotlin classes are final unless `open`, which matters in the substitution example |
| 69 | Architecture | 18–20 | 0 | a sealed interface whose types each implement the method (the example teaches polymorphism, so no `when`); durable steps as lambdas |
| 70 | Data | 09–12 | 0 | data classes and `copy`; `groupBy` and sorted maps for the windows and the merges |
| 71 | Delivery + Scale & Observability | delivery 10, scale-observability 07–08 | 0 | hand-written doubles as small classes or `object` expressions, no mocking library |

**Tasks 67–71** cover the core masters with Java code that no batch above lists, because the core grew after the table was written. They keep new numbers so that no existing task changes its number; they run after Task 65 and before the close (Task 66). None of these masters has a language-bound chapter on `main` on 2026-12-24, and their Java examples use only the JDK, so no batch is expected to need a pin PR.

**No variant needed:** `http-security` 11–13, `architecture` 12–13, `career` 10–12 and `linux` 01–08 have no Java code and no question tagged `java` on `main` on 2026-12-24, so they get no variant.

The counts are read from the C0 tagging table, as in C1. The Conteúdo bot confirms them at the start of each batch.

**Reference:** none (content only). The study note for these tasks points to ADR 035.

### Task 66: Close C2 (Conteúdo for the docs PR; QA Conteúdo runs the checklist)

**Gate:** every core batch (Tasks 42–65 and 67–71) is merged. A core master with Java code that joined the core since then and is in no batch gets one first.

**Files:**
- Create `docs/manual-tests/c2-kotlin-track.md`, the checklist below, rerun by QA Conteúdo whenever Kotlin content changes.
- Update `content/README.md` (tree), `CHANGELOG.md`, `AGENTS.md` (if the layout table names tracks) and `docs/adr/README.md` (if the ADR 034 row text changed).
- Update `docs/superpowers/plans/2026-12-03-roadmap.md`: row 7 gains "C2 · Kotlin: done", keeps the owner's track order (Python next), and links the manual test.

**Staging checklist (QA Conteúdo, on the recorded SHA):**
- `/health` shows `"content":"ok"` with the new version.
- The catalog shows the Kotlin tab with 8 islands in PT and in EN. Island 1 is open and islands 2–8 are locked for a new account.
- **A guest**, in PT and in EN:
  - plays a `kotlin-fundamentals` chapter with a trap, an incident and every question type;
  - keeps it after a reload;
  - fights `kotlin-val-keeper` (generic figure).
- **An account on the Kotlin track:**
  - beats `kotlin-val-keeper`, and `kotlin-null-safety` opens;
  - plays one chapter in `kotlin-coroutines` and one in `kotlin-backend`, opened through the debug route or a seeded progress as the M3 checklist does;
  - opens a core master with a bound chapter (`fin-money`) and sees the Kotlin chapter variant, Kotlin file names and commands, and Kotlin questions;
  - gets a Kotlin variant in a spaced review;
  - if M4 Task 17 is on staging: sails to `kotlin/kotlin-fundamentals` from the dock, sees the generic island tinted lilac, and the masters on their spots.
- **An account on the Java track and one on the Rust track** see the same core chapters exactly as before C2.
- The `.wasm` size is within the ceiling (ADR 037); C2 changes no client code, so it equals the last measured size.
- The M3 checklist (core and Java) and the C1 checklist (`docs/manual-tests/c1-rust-track.md`, if C1 is closed) still pass.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances.
  - `stats --content content --quiz ../lambdaria-quiz` reports the Kotlin track (8 islands, 31 masters, 155 chapters or the reconciled number, 8 bosses) in PT and EN.
  - Every Kotlin `output` and every core `kotlin` variant is matched.
- [ ] **Step 2:** QA Conteúdo runs the checklist and records the SHA.
- [ ] **Step 3: Commit.** `docs: close C2 (Kotlin track)`

**Done when:**
- All CIs are green on `main`.
- The checklist passes on the recorded SHA.
- `deploy-staging` for the merge commit is green.

---

## Order and parallel work

C2 runs **in parallel with C1** (owner decision 2026-12-13). There are up to three fronts: the **Dev** (Task 1, then other milestones), **C1 content** and **C2 content**. QA Lambdaria reviews Task 1; QA Conteúdo reviews every content pair of both tracks, oldest first.

| Step | Code front (Dev; QA Lambdaria) | C2 content front (Conteúdo; QA Conteúdo) | C1 content front |
|---|---|---|---|
| 1 | Task 1 (Kotlin runner). It goes into the Dev's queue after the M4 task in progress. | Task 2 (skeleton). No outputs, so it merges on its own. | C1 continues as planned. |
| 2 | Task 1 in review. | Waits: no master starts before Task 1 is on `main`. | C1 continues. |
| 3 | Task 1 merged; `deploy-staging` green. Dev back to M4. | Tasks 3–7 (island 1 and its boss), then islands 2–8 (Tasks 8–41), in order. | C1 continues. |
| 4 | Pin PRs only when a C2 batch needs a library (rare). | Tasks 42–65 and 67–71 (core variants), after Task 41. | C1 core variants. |
| 5 | — | Task 66, after every core batch, with QA Conteúdo. | — |

**Rules:**
- **No Kotlin master starts before Task 1 is on `main`.** Before that, nothing would check its outputs.
- **A boss merges only after all of its island's masters.** Until then, the next island stays locked, so islands open in order on staging.
- **QA Conteúdo order:** one PR pair at a time, oldest first across both tracks. When both tracks have a pair waiting, C1 and C2 alternate, so neither track starves.
- **Merge collisions.** C1 and C2 content PRs touch different folders, but both may touch `content/GLOSSARY.md`, `content/i18n.toml`, `content/README.md` and, in core batches, the same core masters. The second PR rebases after the first merges and reruns its checks; a core batch of one track never runs at the same time as the other track's batch for the same core island.
- **A failed `deploy-staging` after a content merge comes first.** The author fixes it before anything else, and the Tech Lead tells the owner in the channel.
- **One open task per bot.** The board (`lambdaria_tasks`) has one row per task, with `owner = Dev` or `owner = Conteúdo`. If one Conteúdo bot carries both C1 and C2, it alternates tasks between the tracks; if the Tech Lead assigns a second content bot to C2, each keeps one open task.

## Choices made where the spec is silent

Each choice is the simplest one and easy to undo. Each one is recorded in ADR 034's Kotlin section or in the content docs, where it applies.

1. **Every Kotlin master and boss id starts with `kotlin-`.** Several plain ids are taken, and the prefix avoids future clashes; `kotlin-for-java` is the one taken `kotlin-` id.
2. **8 islands with 31 masters, 5 chapters each (4 + extra), one per curriculum topic of spec 7.2.** The brief's suggested arc is folded into these 8, as "Why this arc differs" explains. `kotlin-errors` has 3 masters, as in C1.
3. **Every Kotlin island id starts with `kotlin-`** (`kotlin-fundamentals` … `kotlin-jvm-interop`). `content check` requires island ids unique across the whole tree and equal to the folder name (docs/content-format.md), and `fundamentals`, `errors`, `backend` and `tooling` are Rust island ids. Prefixing all 8, not just the 4 that clash, keeps the track uniform and leaves plain names free for later tracks; C3 and later tracks follow the same rule. Island refs stay `<track>/<island>`. Client palettes keyed by bare island id give each Kotlin island its own fallback hue (no shared hue with Rust).
4. **Each boss has 8 attacks and 4 phase 2 items**, as in C1. One boss per island.
5. **Staging shows the Kotlin tab with empty islands while C2 runs**, as C1 did. Staging is pre-launch and allowlisted.
6. **Core variants come after the track.** The track is the Kotlin player's main path, and core batches collide with C1's core batches on the same files; doing the track first keeps the two content fronts apart for longer.
7. **PT code uses Portuguese identifiers in ASCII.** The C0 rule; ASCII also keeps class names and stack traces portable.
8. **The compiler comes from Maven Central and runs on the Java job's JDK.** One cache and one download source for the compiler and the libraries; a reader's JDK matches the lessons'.
9. **Libraries come from one pin table plus a committed lock with checksums, resolved transitively.** An example lists pin names only, as Rust lists crate names. Adding a library is a Dev PR. JUnit (EPL-2.0) is the one non-permissive license, accepted for examples only (decision 2).
10. **No benchmark library (no JMH).** Performance examples print deterministic facts (bytecode, element counts, allocations by count), as C1 did. A timing, if ever needed, goes into the varies list with a reason.
11. **The Kotlin runner is a dated section of ADR 034, not a new ADR.** ADR 034 already says the next tracks add a file under `run/`; a section keeps all runner rules in one place and avoids an ADR number clash with M4 work in flight.
12. **Gradle is taught, not run.** Its files and commands are shown without outputs. Running Gradle per example would cost minutes and network access per run.
13. **The Atlas Kotlin material stays where C0 put it.** The Atlas has one Kotlin master, `kotlin-para-java` (in its `jvm` region, `staging/jvm/capitulos/kotlin-para-java.js`), with the reference page `atlas/modulos/java/kotlin.html`. C0 converted it into the Java track's `kotlin-for-java`, and the Atlas never compiled Kotlin (its `PROGRESSO.md`). The Kotlin track writes new, original masters and does not move, copy or require it. Its topics (where nulls enter from Java, data classes as JPA entities, a blocking call inside a coroutine) reappear in `kotlin-calling-java`, the core `orm-jpa-n1` variant and `kotlin-dispatchers-and-shared-state`, with new code, and Task 37 links it as a cross-track reading. Its three technique ids stay taken.
14. **Merge order: the quiz PR first, then the public PR**, as in C1.
15. **Conteúdo merges its own PR pairs** after QA Conteúdo approves both heads; the Dev merges Task 1 after QA Lambdaria approves it.
16. **Lessons cite the Kotlin docs by page title**, without quotes and without version-bound links. Where C1 cited Rust Book chapters, this plan cites the official Kotlin docs pages (and the Ktor, kotlinx.serialization and Exposed docs for the backend).
17. **"See it in" never points at a Lambdaria file as Kotlin.** Lambdaria has no Kotlin code. Where a Rust file of Lambdaria shows the same idea, the task names it as a comparison, by path; otherwise the task says "no Lambdaria link".
18. **No island map work.** Kotlin islands use the generic island and arena of M4 Task 17, tinted by the Kotlin biome (lilac, spec 6.1). An own Kotlin island map would be a Designer and Dev task added later only if the owner asks.

## Decisions (formerly open questions)

Decided by the Tech Lead on 2026-12-13, under the owner's delegation of tracks C2–C9.

1. **The backend framework of the Kotlin track: Ktor or Spring Boot?** Spec 7.2 says "Ktor/Spring".
   - **Decided: Ktor** (island 6 as planned).
   - Spring with Kotlin is already taught by the Java track's `spring` island (19 masters) and `kotlin-for-java`; Ktor is the Kotlin-first framework and fits coroutines, which island 5 has just taught.
   - Ktor runs in-process in tests (`testApplication`), so the examples need no port and stay fast.
   - The other option (Spring Boot with Kotlin) would repeat much of the `spring` island and pull a large jar set into the pin table.
2. **May the Kotlin examples' pin table include JUnit 5, whose license is EPL-2.0?**
   - **Decided: yes, for examples only.** JUnit is never a Lambdaria dependency and never shipped; it is only run in CI to produce the outputs of the test lessons, like a compiler. The lesson code that calls its API is the lesson's own (CC BY-SA 4.0). Every other pin is MIT, Apache-2.0 or BSD.
   - If no: `kotlin-unit-tests` and `kotlin-testing-coroutines-and-fakes` show test code without running it (outputs written as `text` blocks with no `output` check), which breaks the "every output is real" rule for those two masters. The alternative Kotest also runs on the JUnit Platform, so it does not avoid EPL-2.0.

---

**ADRs changed in C2:** 034 gains the section "Kotlin (C2 Task 1)". No new ADR.

**Owner actions:** none. No new accounts, secrets or spending. The `kotlin-examples` job runs on free GitHub-hosted runners in the public repository, the PostgreSQL service in CI is free, and the Conteúdo bot uses the existing GitHub access to both repositories.
