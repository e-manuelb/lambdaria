# C6 · C# Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot and content tasks to the Conteúdo bot (the content author). The QA Lambdaria bot validates the code tasks (Task 1 and Task 71). The **QA Conteúdo** bot validates every content task (Task 2 onward, except Task 71, including the close). Only Task 71 (the C# highlighter in the IDE) is visual, so the Designer bot reviews only that one.

> **Status:** Approved by the Tech Lead 2026-12-14 (tracks C2–C10 delegated to the Tech Lead by the owner on 2026-12-13).

**Goal:** the C# track is playable on staging, in PT and EN. It has 8 islands (spec 7.2's minimum curriculum) with 31 masters and one boss per island. Every shown output comes from really running the code with a pinned .NET SDK and pinned NuGet packages. The core masters also get their C# variants: code blocks, language-bound chapters and the quiz questions that show code. A player on the C# track sees C# everywhere it exists, with syntax colors in the IDE.

**Architecture:**
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` gains a runner behind the ADR 034 `Runner` trait: `crates/content/src/run/csharp.rs`. It runs the .NET SDK pinned by a committed `global.json`, with NuGet packages pinned in a committed `Directory.Packages.props` and verified against a committed `packages.lock.json` (Task 1). Every example is a .NET **file-based app**: one `.cs` file run with `dotnet run <file>.cs`, the way a reader runs it with a stock SDK. The Java, Rust, Kotlin, Python, JS/TS, Go and shell runners do not change.
  - **Nothing else in the format changes.** The track variants of core files, chapters, questions, traps and incidents already exist (ADR 035, C1 Tasks 3 and 4) and accept any language track, so `track = "csharp"` works today. `lesson.rs` already maps the `csharp` and `cs` info strings to `Track::CSharp` (`track_for_lang`), and `Track::CSharp` serializes as `"csharp"` (`crates/shared/src/content.rs`, `crates/shared/src/account.rs`). C6 has no equivalent of C1 Tasks 3 and 4.
- **`server`:** no change. The study session, reviews and boss draws already pick the variant for the player's track (ADR 035).
- **`client`:** one small visual change, Task 71: a C# tokenizer in `crates/client/src/ui/ide/highlight.rs`. Today the IDE colors `java`, `kotlin`, `sql`, `bash`, `yaml`, `json` and `log`, and shows any other language as plain text. C# code is readable without it, so Task 71 never blocks content. The dock, catalog and world map already know `Track::CSharp` (`crates/client/src/ui/dock.rs`, `crates/client/src/render/worldmap.rs`, and `crates/client/src/render/worldmap_outlines.rs`, which already plans 8 C# islands).
- **`content/csharp/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/csharp/` plus `bosses/csharp-*` (private):** the track, in the same format as `content/go/` and `content/rust/`.
- **No new service and no cost.** The C# examples run in a new job, `csharp-examples`, of the existing `content` workflow, in the public repository, where GitHub-hosted standard runners are free. The Npgsql, Dapper and EF Core examples use the same free PostgreSQL service container as `rust-examples` and `go-examples`.

**Note on `tools/`.** The project rule for new tracks says the runner goes "in `tools/`". On `main`, every runner lives in `crates/content/src/run/` (`java.rs`, `rust.rs`, `kotlin.rs`, `python.rs`, `js_ts.rs`, `go.rs`, `shell.rs`, ADR 034), and ADR 034 says "the next tracks add a file under `run/` and one line in `runners()`". Task 1 follows ADR 034 and the real code: the C# runner is `crates/content/src/run/csharp.rs` plus one line in `run::runners()`. Spec 7.1 still says "the content tools (`tools/`)"; that line predates ADR 034, and this plan does not change the spec. The same note is in the C2–C5 plans.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 6.1 (C#: crystals; no official logos or mascots, so no purple .NET mark);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, prerequisites from another track, guests on the first island);
- 7.1 (code variants per track, neutral and language-bound chapters, tags, real outputs);
- 7.2 (C# row: "new", own islands ".NET, LINQ, async/await, ASP.NET"; minimum curriculum; at least one boss);
- 7.3 (two repositories, CI rules, length limits, translation, the content pipeline writes the content, answers never reach the client);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three);
- 12.4 and ADR 037 (the client `.wasm` ceiling, for Task 71);
- 12.5 (the budget: US$ 5–10 a month);
- 13 (track order).

ADRs 003, 004, 013, 014, 015, 017, 029, 031, 033, 034, 035, 037 and 040.

**Roadmap:** row 7 of `docs/superpowers/plans/2026-12-03-roadmap.md` ("C1…C10 · One track per plan"). This is the C6 plan named `c6-track-csharp.md`, as row 7 asks. How the Dev commits it and updates row 7 is in "Committing this plan" below.

**Owner decisions this plan applies:**
- **From C1 (2026-12-07), unchanged:**
  - content tasks go to the Conteúdo bot, and code and tooling tasks go to the Dev;
  - each content PR is paired with its `lambdaria-quiz` PR;
  - PT and EN are written together, in the same PR;
  - every output shown comes from really running the code;
  - the content is original: lessons are written for Lambdaria, and outside material appears only as a "Further reading" line at the end of a lesson;
  - bosses use the generic figure (M3, open question 6), so no Designer work for bosses.
- **From 2026-12-13:**
  - **One island per PR.** A track's masters and boss of one island ship as one task and one PR pair (quiz first); core variants stay in batches of 3–5 masters.
  - **Content tracks run in parallel.** The five active tracks are C1 Rust, C2 Kotlin, C3 Python, C4 JS/TS and C5 Go. When one closes, the next in the order takes its place. Another parallel track beyond the five is the owner's decision.
  - **Runner before content.** A new track starts with the Dev task that adds its runner (Task 1 here), with its own CI job. The track's skeleton (Task 2) may go first; masters only after the runner is on `main`.
  - **QA Conteúdo validates every content PR** (both halves of each pair). QA Lambdaria keeps validating code (Tasks 1 and 71 here).
  - **Tracks C2–C10 are the Tech Lead's to decide.** Curriculum, versions, tools and runner choices in this plan are final; no owner review is pending. New spending, another parallel track beyond the five active ones, and anything in C1 stay with the owner.
  - **Books only as further reading.** No lesson, plan, commit, PR or comment says that content comes from a book. A book may appear only as a "Further reading" / "Para ir além" line at the end of a lesson (title, author, optional chapter).
- **From 2026-12-14:** the launch tracks are Java, Kotlin, Python, JS/TS, Go, Rust, C#, PHP, C/C++ and Ruby; Swift moved to after v1. The remaining tracks are numbered **C6 C#**, C7 PHP, C8 C/C++, C9 Ruby, so **C# is first** in the runner order (all 10 launch tracks are active from 2026-12-14, owner decision).
- **Autonomy (2026-12-03), unchanged:** the author bot merges after the right QA approves the current heads and CI is green.
- **Lean review (2026-12-07), unchanged:** a small client-only fix may merge on green CI without QA; it still goes to the Designer if it changes the look (applies to Task 71 only if it fits).

## Committing this plan

The Tech Lead does not commit. The Dev commits this file in a **docs-only PR** (no code, no content), as with the C2–C5 plans:
- [ ] Copy this file to `docs/superpowers/plans/c6-track-csharp.md`, unchanged except for relative links.
- [ ] In `docs/superpowers/plans/2026-12-03-roadmap.md`, row 7:
  - the "Plan" column gains `C6: [`c6-track-csharp.md`](c6-track-csharp.md)` after the C5 link (if another track plan PR is open at the same time, the second PR to merge rebases and keeps both links);
  - the row's track list reads "Rust, Kotlin, Python, JS/TS, Go, C#, PHP, C/C++, Ruby (Swift after v1, owner decision 2026-12-14)", unless a PR already on `main` made that change;
  - the "Status" column gains "C6: ready (approved by the Tech Lead on 2026-12-14; active from 2026-12-14 by owner decision; runner first)". The "next" pointer reads "C6 C# next", and the "to write" range shrinks to the tracks still without a plan.
  - Nothing else in the row or the roadmap changes.
- [ ] Commit: `docs(plans): the C6 C# track plan`, with the project trailer. The PR touches no content and no code, so the CI path filter runs no examples job for it.

## Global Constraints

- **Carried over from M0–M4, C0 and C1–C5:**
  - English in the repository, except translations (`pt.md`, `pt.toml`, the PT island and track files);
  - teaching comments `// Book ch. N (topic): ...` in the Rust code of `crates/` (Tasks 1 and 71 are Rust code: the Rust Book applies there);
  - no hardcoded visible text;
  - no secrets or personal data;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments, and no "Generated with…" lines or session links.
- **Licenses (spec 12.6):** lessons in `content/csharp/` are CC BY-SA 4.0 (the existing `content/LICENSE`). Code in `crates/` is MIT OR Apache-2.0. Packages in the C# pin table are examples-only tools, never Lambdaria dependencies and never shipped (decision 7). Every package in `packages.lock.json` must carry a permissive license (MIT, BSD, ISC, Apache-2.0, or the PostgreSQL License, which is BSD-like); anything else, including source-available or commercial licenses, is rejected.
- **The split between the repositories is absolute (ADR 004, spec 7.3).**
  - No question, option, answer, bug line, `why`, hint, trap code, incident log or boss attack goes into `content/`, into the client, or into this plan.
  - This plan names traps and incidents by **topic only**.
  - Test fixtures stay synthetic.
- **Done means, for the code tasks (Tasks 1 and 71):**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci` pass;
  - `content.yml` passes with every job green (`java-examples`, `rust-examples`, `kotlin-examples`, `python-examples`, `js-ts-examples`, `go-examples`, `shell-examples` and `csharp-examples`);
  - every PR states the `.wasm` size (ADR 037). Task 1 changes no client code, so the size is unchanged; Task 71 states its growth.
- **Done means, for content tasks:**
  - `ci` passes (`lambdaria-content check content`);
  - `content.yml` passes (real outputs, PT and EN). With the CI path filter, a PR that only touches `content/csharp/` runs `content check`, `check-quiz`, `shell-examples` (always on) and `csharp-examples` only; a core batch runs every examples job, which is correct, because core files carry every track's variants;
  - the quiz `check` passes (cross references, full lengths, gaps), run against the public branch.
- **No baseline growth.** New content adds no entry to `checks/gaps-baseline.toml` or `checks/length-baseline.toml`, for C# or any other track. A finding is fixed in the text, by teaching the term or declaring a prerequisite (ADR 017).
- **Atlas sizes.** A chapter is at most 550 words and the extra at most 800, lesson and questions counted together. A note is at most 30 words. Every limit holds in PT and in EN.
- **Code in lessons:**
  - **The .NET SDK pinned in Task 1** (.NET 11, SDK 11.0.101 with runtime 11.0.1 and C# 15, or the newest 11.0 patch on the day Task 1 starts), and only packages from Task 1's pin table plus the shared frameworks the SDK ships (`Microsoft.NETCore.App`, and `Microsoft.AspNetCore.App` through `#:sdk Microsoft.NET.Sdk.Web`).
  - **Each language has its own copy** (C0 decision 1).
    - PT code uses Portuguese identifiers, strings and comments, in ASCII (no accents). C# allows Unicode letters in identifiers, but ASCII keeps file names, assembly names, compiler messages and greps portable.
    - **C# naming conventions hold in PT too:** PascalCase for types, methods, properties, events and namespaces (`class Pedido`, `CalcularTotal()`, `Pedido.Itens`, `namespace Loja.Pedidos`); camelCase for locals and parameters (`valorTotal`); `_camelCase` for private fields (`_itens`); the `I` prefix for interfaces (`IRepositorioDePedidos`); the `Async` suffix for async methods (`BuscarPedidoAsync`).
    - EN code uses English ones.
    - Both copies have the same line count, line for line.
    - Each output is produced by running its own copy.
  - **File names.** PascalCase, ASCII, `.cs`, a valid assembly name (the file name becomes the app's name): `CalcularPreco.cs`, `PriceCalculator.cs`. Test files end in `Tests.cs` in both languages (`PrecoTests.cs`, `PriceTests.cs`). PT and EN names differ like the Rust stems do.
  - **One file per example.** A runnable example is one file-based app: top-level statements, with any types declared after them in the same file. Directives at the top of the file are limited to the allowed list of Task 1 (`#:package <id>` without a version, `#:sdk Microsoft.NET.Sdk.Web`, and `#:property` from a short list). `#:include`, `#:project` and `#:ref` are not allowed (one file per example). Multi-project layouts (`.csproj`, `.slnx`, `src/` and `tests/` folders) are shown as `text` trees and `xml` or code blocks without an output.
  - **Formatted.** Every C# block is formatted as `dotnet format whitespace` formats it with the committed `.editorconfig` of Task 1 (four spaces, Allman braces, the .NET defaults). Task 1's runner checks it and fails the example otherwise (choice 21).
  - **Nullable is on.** File-based apps enable nullable reference types and implicit usings by default; no example turns them off, except a chapter whose point is code without them, which says so.
  - **Deterministic programs only:**
    - `Dictionary<TKey, TValue>` and `HashSet<T>` enumeration order is not part of their contract: **a `foreach` over a dictionary or a set never feeds output unordered**; order it (`OrderBy`), or use a type whose order is documented (`SortedDictionary`, `OrderedDictionary<TKey, TValue>`, `List<T>`);
    - `string.GetHashCode()` is randomized per process, and default `object.GetHashCode()` values differ between runs: **hash codes are never printed**;
    - no task interleaving in the output: await first (`Task.WhenAll`, a channel drained to the end), then print in a fixed order. `Task.WhenAny` and `Task.WhenEach` print which task won only when one alone can finish first by construction;
    - a wall-clock timeout in an example has a margin of at least 20 times (for example `CancelAfter(TimeSpan.FromMilliseconds(50))` around a 2 s wait), so its outcome never depends on machine speed. Tests prefer `FakeTimeProvider` (the `fake-time` pin) and an injected `TimeProvider`;
    - no `DateTime.Now`, `DateTime.UtcNow`, `DateTimeOffset.Now` or `Guid.NewGuid()` in output, no `Stopwatch` readings, no `Environment.ProcessorCount`, no thread ids, no `Random` without a fixed seed (`new Random(42)`; `Random.Shared` is never printed);
    - **culture:** the runner runs every example under the invariant-like `C.UTF-8` locale, so `ToString()` and string interpolation format numbers and dates the invariant way. An example whose point is culture formats with an explicit `CultureInfo.GetCultureInfo("pt-BR")` or `("en-US")`, never with the machine's culture;
    - no network beyond loopback and the in-memory `TestServer`, and the local PostgreSQL service;
    - no files outside the run's working directory (`Path.GetTempPath()`-based folders created and deleted by the example, paths never printed).
  - An output that truly cannot be the same on every machine goes into `crates/content/data/run-examples-varies.toml` with `track = "csharp"` and its reason, as ADR 017 allows. QA Conteúdo rejects any other entry.
  - **Servers are exercised in-process.** ASP.NET Core examples use `builder.WebHost.UseTestServer()` (the `testhost` pin) and call the app through `app.GetTestClient()`, and end on their own. `app.Run()` on a real port is shown without an output.
  - **Programs that fail on purpose are shown on purpose.** A compile error, a nullable warning, an unhandled exception with its stack trace, or a failing test is the real output of the pinned SDK (Task 1's modes).
  - **The `dotnet` commands that change projects or packages are never run by examples.** `dotnet new`, `dotnet add package`, `dotnet package add`, `dotnet restore`, `dotnet publish`, `dotnet ef`, `dotnet tool install` and `dotnet project convert` are shown as `bash` blocks without an output, and `.csproj`, `Directory.Packages.props` and `global.json` files as `xml` or `json` blocks without an output. What they do is taught in the idea file, as C5 does for `go get`.
  - **Compiler messages are in English in both languages.** The runner sets `DOTNET_CLI_UI_LANGUAGE=en`, so a PT lesson shows the same `error CS0103: The name 'x' does not exist in the current context` a reader sees with an English SDK; the PT idea text explains it. `content/TRANSLATING.md` says so (Task 1).
- **Ids.**
  - Master, technique, island and boss ids are English kebab-case and unique across the whole tree (both repositories). `check content` requires an island id equal to its folder name and unique across all tracks (`docs/content-format.md`).
  - **The track id is `csharp`.** It is the id `Track::CSharp` already serializes to (`crates/shared/src/content.rs`, `crates/shared/src/account.rs`); `content/` and `content/i18n.toml` have no C# track yet (checked 2026-12-14).
  - **Every C# island id starts with `csharp-`** (`csharp-fundamentals`, `csharp-errors`, ...), because plain ids such as `fundamentals`, `errors`, `concurrency` and `backend` are already Rust island ids. Island refs are `csharp/csharp-<name>` (choice 3).
  - **Every C# master and boss id starts with `csharp-`.** `cs-` is not used: it is ambiguous (computer science, Czech) and the track id is `csharp`.
  - **No taken `csharp-` id.** Nothing in `content/`, `lambdaria-quiz/` (masters, islands, bosses) or `crates/` uses a `csharp-` id on `main` today (checked 2026-12-14: content tracks `core`, `java`, `rust`, `kotlin`, `python`, `js-ts`, `go`; no `csharp-` boss). The C2–C5 plans use the `kotlin-`, `python-`, `js-`/`ts-` and `go-` prefixes, so no planned id clashes either.
  - **Taken technique ids** close to C# topics: `lru-cache`, `bounded-cache`, `bounded-queue`, `injectable-clock`, `try-with-resources`, `cancel-on-timeout`, `lazy-stream`, `blocking-retry`, `dynamic-dispatch`, `newtype-for-look-alike-values`, `field-with-default`, `match-without-catch-all` and `idempotency-key`, plus the Kotlin, Python, JS/TS and Go ones of C2–C5. C# technique ids are chosen in each master's checklist item; `check content` rejects a duplicate, and the author picks a distinct id (technique ids do not need the prefix, as in C1–C5).
  - Ids are never renamed once merged (ADR 029).
- **Tags.** Every question of a C# track master is tagged `csharp` and has `lang = "csharp"` when it shows C# code.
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
  - The Dev merges Tasks 1 and 71 after QA Lambdaria (and, for Task 71, the Designer) approve the current head.
  - Conteúdo merges each content pair after QA Conteúdo approves both current heads.
  - A merged SHA must equal the approved head; a push after the approval needs a new verdict.
- **Dependencies (spec 16).**
  - Each new dependency of a crate in `crates/` is justified in its PR. Task 1 needs none beyond what `crates/content` has, unless the Dev justifies one.
  - The packages in Task 1's pin table are not dependencies of Lambdaria. They exist only for the lesson examples, like the Go modules and the Rust examples' crates.
- **The .NET docs are cited, not copied.** Lessons cite pages as "see the .NET docs, \"Nullable reference types\"" (PT: "veja a documentação do .NET, \"Nullable reference types\""), by page title, without quotes from the page and without version-bound links. The C# language specification is cited by section, ASP.NET Core and EF Core pages by title, and package docs by package id ("NuGet, `Npgsql`"). Npgsql, Dapper and xUnit are cited by their own documentation the same way.
- **Further reading.** A lesson may end with a "Further reading" (PT: "Para ir além") line naming a book by title and author (and optional chapter). That line is the only place a book's name appears. No lesson, commit, PR body, plan, ADR or comment says that a chapter is taken from, based on, adapted from or summarized from a book.

## Review Focus

1. **Answer leakage.** `check content` rejects assessment keys. QA Conteúdo greps every content PR's public diff for the quiz PR's `why` and `hint` strings. Nothing assessing appears in `content/`.
2. **Real outputs.** Every `output` block in `content/csharp/**`, and every `csharp` block of the core, is matched by `run-examples` on the pinned SDK. QA Conteúdo reruns one master locally from a clean checkout. Stack traces are kept short: an example throws close to its top-level statements, so the trace shows two or three frames.
3. **Fairness.**
   - The gap checks pass with no new baseline entry, in the `csharp` pass of `check-quiz` too (ADR 035 runs it once per track).
   - Every boss's right techniques are taught by its required masters (`check-quiz`).
   - Prerequisites from the core are declared where a chapter builds on them.
4. **PT/EN parity.** Same chapters, files, slots, line counts, note lines, question ids, option counts and answers. QA Conteúdo reviews the 10-question `pair` sample of each PR for meaning and difficulty.
5. **Originality.**
   - QA Conteúdo spot-checks 3 paragraphs per master with a web search for exact phrases, and rejects any copied passage.
   - Code examples are written for the lesson, not copied from Microsoft Learn, the .NET samples, the C# language proposals or library READMEs.
   - A book name appears only in a lesson's final "Further reading" line; QA Conteúdo rejects any wording that presents a book as a source.
   - The Atlas has no C# master to convert (choice 13).
6. **Not a transliteration of Java.** C# and Java look alike, so this is the main review risk. A C# example or variant is idiomatic modern C#: properties instead of `getX`/`setX` methods, records for data, `using` declarations for disposal, async all the way (no `.Result` or `.Wait()`), nullable annotations that mean something, pattern matching and switch expressions where they read better, LINQ where it is clearer than a loop (and a loop where it is not), `var` when the type is obvious, collection expressions, primary constructors for simple services, `TimeProvider` for time, and no checked-exception emulation. QA Conteúdo rejects a C# block that a reviewer could turn back into the Java original line by line by changing keywords, unless the lesson's point is the comparison itself.
7. **Warnings are not ignored.** From island 2 on, run and test examples build with no warnings (the runner checks it, choice 21), except the examples whose point is a warning, which use build mode on purpose.
8. **Track variants of the core.**
   - A Java, Rust, Kotlin, Python, JS/TS or Go player sees exactly what they saw before.
   - A C# player sees the C# variant where it exists, and the original with the existing notice where it does not.
   - Progress, review and question ids are unchanged.

## Curriculum

Eight islands, one per topic of spec 7.2's minimum curriculum, in its order. Spec 7.2's own C# islands (".NET, LINQ, async/await, ASP.NET") are all covered: LINQ in island 3, async/await in island 5, ASP.NET Core in island 6, and .NET itself (the SDK, NuGet, the CLR, the JIT and the GC) in islands 7 and 8.
- Each master has 5 chapters: 4 required plus 1 extra. A master may have 4 (3 + extra) when the topic is small.
- Each master teaches 3 or 4 techniques. The table under each boss lists their **names**; the ids are chosen in the master's task.
- `topic` in each master's `meta.toml` is the island's curriculum topic (the plain core topic ids, unchanged).

| Order | Island id | EN name | PT name | `topic` | Masters | Boss |
|---|---|---|---|---|---|---|
| 1 | `csharp-fundamentals` | Fundamentals | Fundamentos | `fundamentals` | 4 | `csharp-silent-overflow` |
| 2 | `csharp-types-and-memory` | Value Types, References & Nullability | Tipos de Valor, Referências e Nulidade | `types-memory` | 4 | `csharp-null-reference` |
| 3 | `csharp-collections-and-linq` | Collections, Generics & LINQ | Coleções, Genéricos e LINQ | `collections-generics` | 4 | `csharp-deferred-query` |
| 4 | `csharp-errors` | Exceptions, Disposal & Results | Exceções, Descarte e Resultados | `errors` | 3 | `csharp-swallowed-exception` |
| 5 | `csharp-async` | Tasks, async/await & Channels | Tasks, async/await e Channels | `concurrency` | 4 | `csharp-async-void` |
| 6 | `csharp-aspnet-core` | Backend: ASP.NET Core, EF Core & PostgreSQL | Backend: ASP.NET Core, EF Core e PostgreSQL | `backend` | 4 | `csharp-captive-dependency` |
| 7 | `csharp-testing-and-tooling` | SDK, NuGet, Testing & Analyzers | SDK, NuGet, Testes e Analisadores | `testing-tooling` | 4 | `csharp-flaky-clock` |
| 8 | `csharp-runtime` | CLR, GC & Performance | CLR, GC e Desempenho | `runtime-performance` | 4 | `csharp-hidden-allocation` |

**How the C# topics map onto the 8 islands.**
- **Fundamentals** start from a single-file app (`dotnet run hello.cs`, .NET 10+), so the first lesson needs no project file; projects, namespaces and assemblies come in master 4.
- **Value vs reference types and nullable reference types** are C#'s types-and-memory lesson: what is copied, what is shared, what boxing costs, and how the compiler tracks `null`. Records, equality, interfaces, inheritance and C# 15's union types and closed hierarchies join them, because they decide how values are compared and matched.
- **Collections, generics and LINQ** fill island 3: the collection types and their contracts, generics with constraints and generic math, LINQ with deferred execution (the source of the island's boss), then delegates, lambdas and `yield` iterators.
- **Errors** get 3 masters, as in C1–C5: exceptions, disposal (`using`, `IAsyncDisposable`), and expected failures as values (the Try pattern and C# 15 unions as result types).
- **Concurrency** is async-first in .NET: tasks and `async`/`await` (with .NET 11's runtime-async), cancellation and time, then threads, locks and shared state, then channels and async streams.
- **Backend** uses ASP.NET Core minimal APIs with `System.Text.Json`, the built-in dependency injection, configuration and middleware, EF Core with the Npgsql provider, and Dapper over Npgsql for hand-written SQL (decision 1).
- **Tooling and testing** become island 7 (the SDK and `global.json`, NuGet with central package management and lock files, xUnit v3, fakes and `TestServer`, analyzers and CI); **runtime and performance** become island 8 (the CLR and JIT, the GC, spans and allocations, diagnostics in production) as deterministic facts.

The PT names are proposals. Conteúdo adds them to `content/GLOSSARY.md` in Task 2 and may refine them there.

### 1 · `csharp-fundamentals` (always open; guests can play it)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `csharp-first-program` | From `dotnet run` to a running program | File-based apps (`dotnet run hello.cs`), top-level statements, `Console.WriteLine`, string interpolation and format specifiers, compile errors with `CS` codes as the first teacher, `dotnet format`, exit codes from top-level statements, `Console.Error`. |
| 02 | `csharp-types-and-control-flow` | Types, conversions and control flow | Built-in types, `var`, `const`, integer overflow (unchecked by default, `checked`), `decimal` vs `double`, implicit and explicit conversions, `Parse` vs `TryParse`, `if`, loops, `switch` statements and switch expressions, labeled `break` and `continue` (C# 15). |
| 03 | `csharp-methods-and-classes` | Methods, classes and properties | Methods, optional and named arguments, `params` collections, `out` for the Try pattern, local functions, expression-bodied members, classes, auto-properties and the `field` keyword (C# 14), constructors and primary constructors, `static`. |
| 04 | `csharp-projects-and-namespaces` | Projects, namespaces and access | From a file-based app to a project (`dotnet project convert`, shown), the `.csproj`, namespaces (file-scoped), `using` and global usings, implicit usings, access modifiers (`public`, `internal`, `private`, `protected`, `file`), assemblies, solutions (`.slnx`) as layouts. |

**Boss `csharp-silent-overflow`, "The Silent Overflow".** Techniques in play:
- Read the `CS` code, then the line;
- Errors go to `Console.Error`, with a non-zero exit code;
- Format specifiers instead of hand-built strings;
- `checked` where a wrap would be a bug;
- `decimal` for money, `double` for measurements;
- `TryParse` for input you do not control;
- Switch expressions that cover every case;
- Named arguments for look-alike parameters;
- Properties, not getter and setter methods;
- Primary constructors for simple dependencies;
- `internal` for what other assemblies must not use;
- One file-scoped namespace per file.

### 2 · `csharp-types-and-memory`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `csharp-value-and-reference-types` | Value types and reference types | `struct` vs `class`, copies on assignment and on calls, shared references, `ref`, `in` and `out` parameters, `ref` locals, boxing and unboxing, `string` as an immutable reference type, stack and heap as a first look. |
| 02 | `csharp-nullable-reference-types` | Nullable reference types | The nullable context, `string?` vs `string`, warnings `CS8602` and `CS8618`, `?.`, `??`, `??=`, the `!` operator and its cost, `required` members, `Nullable<T>` for value types, `[NotNullWhen]` and friends, null at the edges (JSON, the database). |
| 03 | `csharp-records-and-equality` | Records, equality and immutability | `record class` and `record struct`, value equality, `with` expressions, `init` setters, `readonly struct`, the `Equals`/`GetHashCode` contract, reference equality, a mutable key in a `Dictionary`. |
| 04 | `csharp-interfaces-inheritance-and-unions` | Interfaces, inheritance and unions | Interfaces and default interface methods, `abstract`, `virtual`, `override`, `sealed`, `new` hiding, pattern matching (type, property, relational and list patterns), closed hierarchies and union types (C# 15) with exhaustive `switch`, extension members (C# 14). |

**Boss `csharp-null-reference`, "The Null Reference".** Techniques in play:
- A `struct` for small immutable values;
- Pass by `ref` only when the callee must change it;
- Avoid boxing in hot paths;
- Keep nullable warnings at zero;
- `?` on every reference that may be absent;
- Check at the edge, trust inside;
- `required` instead of a half-built object;
- `!` only with a comment that proves it;
- Records for data with value equality;
- Never mutate a dictionary key;
- `sealed` by default;
- A union with an exhaustive `switch` instead of a type flag.

### 3 · `csharp-collections-and-linq`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `csharp-collections` | Collections and their contracts | Arrays, `List<T>` and its capacity, `Dictionary<TKey, TValue>` (`TryGetValue`, comparers), `HashSet<T>`, `Queue<T>`, `Stack<T>`, `PriorityQueue<TElement, TPriority>`, collection expressions and their `with(...)` arguments (C# 15), enumeration order rules, changing a collection inside `foreach`, frozen and immutable collections. |
| 02 | `csharp-generics` | Generics | Generic types and methods, constraints (`class`, `struct`, `notnull`, `new()`, base types, interfaces), `default(T)`, variance (`in`, `out`), static abstract interface members and generic math (`INumber<T>`), when an interface is enough. |
| 03 | `csharp-linq` | LINQ | Method syntax, deferred execution, multiple enumeration, materializing with `ToList`/`ToArray`, `Where`, `Select`, `GroupBy`, `CountBy`, `AggregateBy`, `Join`, `LeftJoin`, `FullJoin` (.NET 11), `Chunk`, query syntax as an idea, `IEnumerable<T>` vs `IQueryable<T>` as a first look. |
| 04 | `csharp-delegates-lambdas-and-iterators` | Delegates, lambdas and iterators | `Func`, `Action`, `Predicate`, lambdas, closures capturing variables (the `for` loop vs `foreach` capture), events and unsubscribing, `yield return` iterators, laziness, a custom `IEnumerable<T>`. |

**Boss `csharp-deferred-query`, "The Deferred Query".** Techniques in play:
- Give a `List<T>` its capacity;
- `TryGetValue` instead of a double lookup;
- A comparer for case-insensitive keys;
- Never rely on dictionary order;
- Frozen collections for read-mostly data;
- A constraint as small as the code needs;
- Generic math instead of copy-paste overloads;
- Materialize a query you enumerate twice;
- `GroupBy` and `CountBy` instead of hand-written loops;
- Know where a LINQ query runs;
- A closure captures the variable, not the value;
- Unsubscribe from events you subscribe to.

### 4 · `csharp-errors`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `csharp-exceptions` | Exceptions | `throw`, `try`, `catch`, `finally`, the exception hierarchy, exception filters (`when`), `throw;` vs `throw ex;`, custom exceptions, the unhandled exception output and exit code, guard helpers (`ArgumentNullException.ThrowIfNull`, `ArgumentOutOfRangeException.ThrowIfNegative`), inner exceptions. |
| 02 | `csharp-disposal-and-cleanup` | Disposal and cleanup | `IDisposable`, `using` statements and declarations, `IAsyncDisposable` and `await using`, the order of `finally` and `Dispose`, exceptions thrown in `Dispose`, the dispose pattern, finalizers as an idea, `SafeHandle`. |
| 03 | `csharp-errors-as-values` | Expected failures as values | The Try pattern, result types written as C# 15 unions (`union Result(Ok, Error)`), validation errors vs exceptions, exceptions for bugs, logging once with `ILogger` and structured properties, `AggregateException` as a first look. |

**Boss `csharp-swallowed-exception`, "The Swallowed Exception".** Techniques in play:
- Catch only what you can handle;
- `throw;` to keep the stack trace;
- A `when` filter instead of catch-and-rethrow;
- Keep the inner exception;
- Guard clauses at the public edge;
- `using` right after acquiring;
- `await using` for async resources;
- Never throw from `Dispose`;
- The Try pattern for expected failures;
- A union result instead of an exception for validation;
- Handle an error once: log it or throw it;
- Structured log properties, not concatenated text.

### 5 · `csharp-async`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `csharp-tasks-and-async-await` | Tasks and async/await | `Task` and `Task<T>`, what `await` does, runtime-async in .NET 11 (cleaner stack traces), async all the way, blocking with `.Result` and `.Wait()`, `async void`, `Task.WhenAll` and its exceptions, `ValueTask` as a first look, `ConfigureAwait` and synchronization contexts as an idea. |
| 02 | `csharp-cancellation-and-time` | Cancellation, timeouts and time | `CancellationToken`, `CancellationTokenSource`, `CancelAfter`, linked tokens, `OperationCanceledException`, `WaitAsync` with a timeout, `TimeProvider` and `FakeTimeProvider`, passing the token all the way down, `PeriodicTimer`. |
| 03 | `csharp-threads-locks-and-shared-state` | Threads, locks and shared state | The thread pool, `Parallel.For`, a lost update on a shared counter, `lock` with `System.Threading.Lock` (C# 13), `Interlocked`, `ConcurrentDictionary` and its `GetOrAdd` factory, `SemaphoreSlim` for async code, lock ordering and deadlocks. |
| 04 | `csharp-channels-and-async-streams` | Channels and async streams | `System.Threading.Channels` bounded channels and `BoundedChannelFullMode`, producer and consumer, `IAsyncEnumerable<T>` and `await foreach`, `Parallel.ForEachAsync` with `MaxDegreeOfParallelism`, `Task.WhenEach`, backpressure, draining on shutdown. |

**Boss `csharp-async-void`, "The Async Void".** Techniques in play:
- Async all the way, no `.Result`;
- `async Task`, never `async void` (except event handlers);
- Await every task you start;
- `Task.WhenAll` for independent work;
- Pass the `CancellationToken` down;
- A timeout on every remote call;
- Inject `TimeProvider` instead of reading the clock;
- `lock` or `Interlocked` for shared state;
- `SemaphoreSlim` around async critical sections;
- A bounded channel instead of an unbounded queue;
- Bound parallelism with `MaxDegreeOfParallelism`;
- Know how each background loop ends.

### 6 · `csharp-aspnet-core`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `csharp-minimal-apis` | HTTP APIs with minimal APIs | `WebApplication`, `MapGet`/`MapPost`, route parameters and constraints, `TypedResults` and `Results<Ok<T>, NotFound>`, route groups, endpoint filters, `System.Text.Json` web defaults, `ProblemDetails`, built-in validation for minimal APIs, testing in-process with `TestServer`. |
| 02 | `csharp-di-config-and-middleware` | Dependency injection, configuration and middleware | Service lifetimes (singleton, scoped, transient), the captive dependency and `ValidateScopes`, the options pattern with `ValidateOnStart`, configuration sources and environment variables (`ConnectionStrings__Default`), middleware order, the exception handler, rate limiting and request timeouts middleware, Kestrel limits, graceful shutdown. |
| 03 | `csharp-ef-core` | EF Core with PostgreSQL | `DbContext` with the Npgsql provider, `EnsureCreated` for examples and migrations (shown), LINQ translated to SQL (`ToQueryString`), tracking vs `AsNoTracking`, the N+1 of lazy loading vs `Include` and projections, `SaveChanges` and transactions, optimistic concurrency with PostgreSQL's `xmin`, `DbContext` lifetime and thread safety. |
| 04 | `csharp-dapper-and-npgsql` | SQL by hand with Dapper and Npgsql | `NpgsqlDataSource` from configuration, parameters vs interpolated SQL, Dapper `QueryAsync<T>` mapping, `= ANY(@ids)` instead of a query per item, transactions with `NpgsqlTransaction`, cancellation and command timeouts, connection pooling, choosing between EF Core and Dapper. |

**Boss `csharp-captive-dependency`, "The Captive Dependency".** Techniques in play:
- `TypedResults` so the contract is checked;
- `ProblemDetails` for every error response;
- Validate input at the endpoint;
- Test endpoints in-process with `TestServer`;
- A scoped service never lives in a singleton;
- Validate options at startup;
- Middleware order matters;
- A rate limit on public endpoints;
- `AsNoTracking` for read-only queries;
- Project or `Include`, never lazy-load in a loop;
- Parameters, never interpolated SQL;
- One transaction per use case.

### 7 · `csharp-testing-and-tooling`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `csharp-sdk-and-nuget` | The SDK, NuGet and lock files | `dotnet` commands (`new`, `build`, `run`, `publish`, shown), `global.json` and SDK roll-forward, `.csproj` properties (`TargetFramework`, `Nullable`, `TreatWarningsAsErrors`), NuGet packages, central package management (`Directory.Packages.props`), lock files and locked mode, transitive dependencies (`dotnet nuget why`), NuGet audit and package source mapping, the supply chain. |
| 02 | `csharp-xunit-basics` | Unit tests with xUnit | `[Fact]`, `[Theory]` with `[InlineData]` and `[MemberData]`, `Assert.Equal`, `Assert.Throws` and `ThrowsAsync`, one test class instance per test, `IDisposable` and `IAsyncLifetime`, class fixtures, `TestContext.Current.CancellationToken` (xUnit v3), test output. |
| 03 | `csharp-test-doubles-and-integration-tests` | Fakes, TestServer and fake time | Interfaces as seams, hand-written fakes (no mocking library), `FakeTimeProvider` instead of `Task.Delay`, an API tested through `TestServer`, a test against the real PostgreSQL in its own database, isolation with a rolled-back transaction, flaky tests and how to find them. |
| 04 | `csharp-analyzers-and-ci` | Analyzers, formatting and CI | Roslyn analyzers (`CA` rules, `AnalysisLevel`), nullable warnings as errors, `.editorconfig` severities, `dotnet format`, `TreatWarningsAsErrors` in CI, a CI pipeline (YAML shown, not run), coverage as an idea, source generators as an idea. |

**Boss `csharp-flaky-clock`, "The Flaky Clock".** Techniques in play:
- Pin the SDK in `global.json`;
- Central package versions in one file;
- Restore in locked mode in CI;
- NuGet audit on every build;
- `[Theory]` with named cases;
- One behavior per test;
- A fake behind a small interface;
- `FakeTimeProvider` instead of `Task.Delay`;
- `TestServer` instead of a real port;
- A fresh database per test run;
- Analyzers and nullable warnings as errors in CI;
- `dotnet format --verify-no-changes` in CI.

### 8 · `csharp-runtime`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `csharp-clr-and-jit` | The CLR, IL and the JIT | Compile to IL, JIT at run time, tiered compilation and dynamic PGO, ReadyToRun and Native AOT (trimming, reflection limits, startup), runtime-async as a runtime feature (.NET 11), assembly loading, `dotnet publish` options (shown). |
| 02 | `csharp-garbage-collector` | The garbage collector | Generations 0, 1 and 2, the large object heap (85,000 bytes), workstation vs server GC and DATAS, `GC.CollectionCount` and `GC.GetGCMemoryInfo` as counters, container limits (`DOTNET_GCHeapHardLimit`, `GCHeapHardLimitPercent`), leaks in a GC language (events, static caches), `WeakReference` and `ConditionalWeakTable`. |
| 03 | `csharp-spans-and-allocations` | Spans, pools and allocations | `Span<T>`, `ReadOnlySpan<T>`, `Memory<T>`, `stackalloc`, `ArrayPool<T>`, string allocations and `StringBuilder`, boxing and closures in hot paths, counting allocations with `GC.GetAllocatedBytesForCurrentThread`, `params` spans. |
| 04 | `csharp-diagnostics-and-production` | Diagnostics and production | Measure first, BenchmarkDotNet (output shown as text), `dotnet-counters`, `dotnet-trace` and `dotnet-dump` as tools, `System.Diagnostics.Metrics` and `ActivitySource` with OpenTelemetry, health checks, `HostOptions.ShutdownTimeout`, an ASP.NET Core service in a container. |

**Boss `csharp-hidden-allocation`, "The Hidden Allocation".** Techniques in play:
- Native AOT only after a trimming check;
- Let tiered compilation warm up before judging;
- Set a GC heap limit in containers;
- Server GC for throughput services;
- Unsubscribe or use weak references for caches;
- `Span<T>` instead of `Substring` in parsers;
- Rent from `ArrayPool`, always return;
- Count allocations before optimizing;
- No LINQ in the hottest loop without measuring;
- Benchmark with BenchmarkDotNet, never with `Stopwatch` once;
- Metrics and traces with OpenTelemetry;
- Drain work before shutdown.

---

### Task 1: C# runner for real outputs (Dev; QA Lambdaria)

**Why:** ADR 034 made `run-examples` a set of runners behind a trait; C2–C5 and the core Linux island added Kotlin, Python, JS/TS, Go and shell. A C# example needs its own: a pinned SDK, pinned NuGet packages verified by hash, file-based apps with a small allowed set of directives, a compile cache, a build-diagnostics mode (compile errors and warnings), a test mode (xUnit v3) and a normalization of stack traces and test reports. The Atlas never ran C#, so every C# output in Lambdaria is new.

**Queue:** this task goes into the Dev's queue ahead of the next milestone task when C6 is about to start (see "Order and parallel work"), one runner at a time. It reuses what the earlier runners moved into `run/mod.rs` (database helpers, normalization, the toolchain check, the `--masters` scope of the CI path filter).

**Files:**
- Create `crates/content/src/run/csharp.rs`, and add `CSharpRunner` to `run::runners()` and `pub use` in `crates/content/src/run/mod.rs` (and the module list in its header comment).
- Create `crates/content/data/csharp-examples/`:
  - `global.json`: `{"sdk": {"version": "11.0.101", "rollForward": "disable"}}` (or the newest 11.0 SDK patch on the day Task 1 starts), so every `dotnet` command in the folder refuses any other SDK;
  - `Directory.Packages.props`: central package management on, with `CentralPackageTransitivePinningEnabled`, and one `PackageVersion` per pinned package at an exact version;
  - `Directory.Build.props`: what every example shares and a reader would also get by default (target `net11.0`, `Nullable` and `ImplicitUsings` on, `TreatWarningsAsErrors` off, deterministic build); the runner adds nothing that changes what a program prints;
  - `nuget.config`: `<clear/>`, nuget.org as the only source, and package source mapping (`*` to nuget.org);
  - `pins.csproj` and its committed `packages.lock.json`: a project that references every pin, restored with `RestorePackagesWithLockFile` and `RestoreLockedMode`, so the lock file records the exact version and content hash of every package and every transitive one;
  - `pins.toml`: the pin names and the package ids each one allows (`npgsql = ["Npgsql"]`, `efcore = ["Npgsql.EntityFrameworkCore.PostgreSQL", "Microsoft.EntityFrameworkCore"]`, ...);
  - `.editorconfig`: the formatting rules the `dotnet format whitespace` check uses (the .NET defaults, written down);
  - any small helper the Dev's design needs, with a comment header.
- Modify:
  - `crates/content/src/varies.rs` (`track = "csharp"` accepted);
  - `crates/content/src/main.rs` (`--track csharp` in the parser, the usage text and the error message; a test that today expects `--track csharp` to fail is changed to expect success);
  - `crates/content/tests/it/run.rs`;
  - synthetic fixtures under `crates/content/tests/fixtures/` (a `csharp-content` tree, like the Go one).
- Modify `.github/workflows/content.yml`: the new job `csharp-examples`, `csharp` in `TRACKS` and the track pattern of `.github/scripts/content-scope.sh` (and its test script), the `scope` job's outputs (`csharp`, `csharp_masters`), the header comment, and `--skip csharp_` in the other jobs' test steps.
- Update `docs/adr/034-per-language-example-runners.md` with a dated section "C# (C6 Task 1, <date>)" (choice 11), and its row text in `docs/adr/README.md` if the title changes.
- Update `docs/content-format.md` ("Real outputs", and `files.deps`/`files.command` for C#) and `content/TRANSLATING.md` (C# code rules: ASCII identifiers in PT, the naming conventions, file names that are valid assembly names, compiler messages in English).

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
- `CSharpRunner::track()` returns `Track::CSharp`. `lesson.rs` already maps the `csharp` and `cs` info strings to `Track::CSharp`; lessons use `csharp` (choice 24).
- `collect` already takes every block whose track has a runner, including core file variants (ADR 035, `collect_file`). No change to `Example`.
- If the trait must change, the Dev changes it for every runner in this PR and records why in the ADR section. The suggested design needs no change.

**Behavior of the C# runner:**
- **The toolchain.**
  - **The .NET SDK** (MIT) is pinned by `global.json` to an exact 11.0 SDK patch with `rollForward: disable`. `check_toolchain` runs `dotnet --version` inside `crates/content/data/csharp-examples` and fails, naming the expected SDK, if it differs (with `rollForward: disable`, a machine without that SDK fails there too). It also checks `dotnet --list-runtimes` for the matching `Microsoft.NETCore.App` and `Microsoft.AspNetCore.App` 11.0 runtimes.
  - Compiler messages, warnings, exception texts and test reports are those of the official SDK, so a reader's install of the same SDK prints the same text (in English, below).
  - **No hidden switches change the output.** The runner sets no `#:property`, `LangVersion` or preview flag of its own. Output-shaping flags that change only how MSBuild reports (verbosity, the terminal logger off, no logo) are allowed and recorded in the ADR; what remains after normalization is what a reader's terminal shows.
- **The version policy** (the same as the other runners, ADR 034):
  - the SDK and the pins change only in a dedicated `chore(content):` PR by the Dev, at most once per content milestone, except a security patch of the same feature band (11.0.1xx), which may come any time;
  - that PR reruns every C# example and updates any message that changed;
  - content PRs never change `global.json`, `Directory.Packages.props`, `Directory.Build.props`, `pins.csproj`, `packages.lock.json` or `pins.toml`.
  - .NET ships a major release every November (.NET 12 is due in November 2027); moving to it is one such chore PR, after the track's open island PR has merged.
- **The pin table and the hashes.**
  - `files.deps` lists **pin names only** (`deps = ["npgsql"]`), as Rust lists crate names and Go lists pins. An unknown name stops the run.
  - **The directives an example may use** (checked before anything builds, each failure naming the line):
    - `#:package <id>` **without a version** (central package management supplies it), where `<id>` is one of the package ids allowed by the example's own pins. A version in the directive, `@*`, or an undeclared id fails the example;
    - `#:sdk Microsoft.NET.Sdk.Web` (the ASP.NET Core shared framework ships with the SDK, so it needs no pin);
    - `#:property` only for a fixed list the ADR records (for example `ServerGarbageCollection`, `InvariantGlobalization`, `AllowUnsafeBlocks`, `TieredPGO`), when the lesson's point is that setting;
    - nothing else: `#:include`, `#:project`, `#:ref` and any other `#:sdk` stop the run.
  - **Packages are restored once.** `prepare` restores `pins.csproj` in locked mode against nuget.org: NuGet checks every package's content hash against `packages.lock.json` and refuses to continue on a mismatch, naming the package. The packages land in `NUGET_PACKAGES` under the cache folder. After that, every example restores **offline** from that folder only (the Dev's choice of mechanism: a local feed or `RestoreSources` set to the global packages folder), so nothing reaches the network, and a package that was not in the lock cannot appear.
  - Adding or bumping a package is a Dev PR that updates `Directory.Packages.props`, `pins.csproj`, `packages.lock.json` and `pins.toml` together.
  - **The initial table** covers the curriculum:
    - `npgsql`: `Npgsql` 11.0.0 (PostgreSQL License);
    - `dapper`: `Dapper` 2.1.100 (Apache-2.0), used with the `npgsql` pin;
    - `efcore`: `Npgsql.EntityFrameworkCore.PostgreSQL` 11.0.0 (PostgreSQL License), with `Microsoft.EntityFrameworkCore` 11.0.x (MIT) as its transitive dependency;
    - `testhost`: `Microsoft.AspNetCore.TestHost` 11.0.1 (MIT), for `UseTestServer()`;
    - `xunit`: `xunit.v3` 4.0.4 (Apache-2.0), with its Microsoft.Testing.Platform dependencies (MIT);
    - `fake-time`: `Microsoft.Extensions.TimeProvider.Testing` 11.1.0 (MIT), for `FakeTimeProvider`;
    - `resilience`: `Microsoft.Extensions.Http.Resilience` 11.1.0 (MIT, with Polly, BSD-3-Clause), for the core resilience variants.

    The versions are the newest stable ones on 2026-12-14 (checked on nuget.org); the Dev pins the newest on the day Task 1 starts. Everything else (HTTP, JSON, DI, configuration, logging, metrics, channels, `TimeProvider`) is in the shared frameworks (decisions 1 and 4). No FluentAssertions, no Moq or NSubstitute, no MediatR, no AutoMapper, no BenchmarkDotNet run (decision 4 and choice 10).
  - The PR lists every package in `packages.lock.json` with its license. Anything copyleft, source-available or commercial is rejected.
- **The environment of a run.**
  - The runner copies `global.json`, `Directory.Packages.props`, `Directory.Build.props`, `nuget.config` and `.editorconfig` into the work folder once. Each example runs in its own folder `ex-<index>/` under it, with its file written under the heading's name (`CalcularPreco.cs`), and the working directory set to that folder, so `dotnet run CalcularPreco.cs` picks up the files above it, as a reader's checkout would.
  - The runner removes every inherited `DOTNET_*`, `COMPlus_*`, `ASPNETCORE_*`, `NUGET_*`, `MSBUILD*`, `Logging__*` and `ConnectionStrings__*` variable, then sets `DOTNET_CLI_TELEMETRY_OPTOUT=1`, `DOTNET_NOLOGO=1`, `DOTNET_CLI_UI_LANGUAGE=en`, `DOTNET_CLI_HOME` and `NUGET_PACKAGES` inside the cache folder, `MSBUILDTERMINALLOGGER=off`, `TZ=UTC` and `LC_ALL=C.UTF-8`. None of these changes what a correct program prints, except the language of SDK messages, which is the point (English in both languages).
  - **A command may pass environment variables with `dotnet run -e NAME=VALUE`** (the .NET 11 option), from a fixed list (`DOTNET_gcServer`, `DOTNET_GCHeapHardLimit`, `DOTNET_GCHeapHardLimitPercent`, `DOTNET_TieredCompilation`, `DOTNET_TieredPGO`, `DOTNET_ReadyToRun`, `ASPNETCORE_ENVIRONMENT`, `DOTNET_ENVIRONMENT`), when the lesson's point is that setting. It is shown as written and applied to that run only.
- **The command decides the mode.** `files.command` must have one of these shapes. Anything else stops the run. `<file>` is the heading's file name; the runner checks that it matches, and that a test-mode file ends in `Tests.cs` and a run-mode file does not. Without a command, the example is `dotnet run <file>`.

  | Shape of `files.command` | Mode | What is compared with the `output` block |
  |---|---|---|
  | `dotnet run <file>`, optionally with `-e NAME=VALUE` items from the list and `-c Release` | run | stdout. Stderr too when the recorded output shows `Unhandled exception.`; then the exit code must be the runtime's code for an unhandled exception on Linux (134, SIGABRT; the Dev confirms it on the pinned runtime and records it), else 0. A program that returns a non-zero code on purpose (`return 2;` at the top level) shows it in prose, and its run is checked against `files.exit` if the format has it, otherwise it is shown without an output (the Dev's choice, recorded in the ADR). |
  | `dotnet build <file>` | build diagnostics | the diagnostic lines (`<file>(line,col): error CSnnnn: ...` and `warning CSnnnn` / `CAnnnn` lines), normalized (below). Exit code 1 when the recorded output shows an `error`, else 0. The recorded output must show at least one diagnostic: a clean build has nothing to teach. |
  | `dotnet run <file>` on a file ending in `Tests.cs` with the `xunit` pin | test | xUnit v3's console report, normalized. Exit code 0, or 1 when the recorded output shows failed tests. xUnit v3 test projects are self-running executables, so a file-based app with the `xunit` pin runs its own tests. |

  The exact strings and option order are the Dev's, recorded in the ADR section and pinned by tests. The shown command is `files.command` with the file name of `files.name` replaced by the heading's (the C0 rule). `view.rs` already does the same for the client.
  - **The test-mode spike.** Before writing the rest of the runner, the Dev checks that a file-based app with `#:package xunit.v3` runs its tests with `dotnet run` on the pinned SDK and prints a stable report. If it does not, test mode becomes `dotnet test` over a generated one-file test project (a `.csproj` with the `xunit` pin and the file), the lesson shows `dotnet test` with that project as a `text` tree, and the ADR records why. Either way, the shown command is the one run.
- **Format and warning checks on every example** (choice 21):
  - **Format.** `prepare` writes every example into its folder, then runs `dotnet format whitespace --folder <work> --verify-no-changes` once over the whole set (fast: no project load), and fails each unformatted example by name. A build-diagnostics example whose point is a syntax error skips the check.
  - **Warnings.** Run and test examples outside `csharp/csharp-fundamentals` must build with no warnings: the runner reads the build's diagnostics and fails the example on any warning. Examples whose point is a warning use build-diagnostics mode. Island 1 examples still pass it in practice.
- **Normalization**, on top of the shared one (carriage returns, trailing whitespace, trailing newlines), applied to the actual output **and** to the recorded one before comparing, so a lesson can paste the real captured text (the ADR records the exact rules):
  - **paths:** the absolute path of the example's folder is removed, so a stack frame reads `in CalcularPreco.cs:line 12` and a diagnostic reads `CalcularPreco.cs(4,9): error CS0103: ...`; the trailing project path MSBuild appends to diagnostics (` [/…/CalcularPreco.csproj]`) is removed; paths into the SDK or the package cache become `$DOTNET_ROOT/...` and `$NUGET_PACKAGES/...`;
  - **build chatter:** in build-diagnostics mode, only diagnostic lines stay, in the order emitted and without the duplicate summary MSBuild prints; restore lines, `Build succeeded`/`Build FAILED`, counts and elapsed times are dropped;
  - **stack traces:** frames from the runtime's own async and startup machinery that differ between machines are kept as the pinned runtime prints them (runtime-async in .NET 11 already trims most of them); the Dev records any frame that still varies and how it is reduced;
  - **durations:** in test mode, every time in xUnit's report (per test and the `Time: 0.123s` summary) becomes `0.000s`;
  - **ASP.NET Core logs:** examples that do not teach logging clear the providers (`builder.Logging.ClearProviders()`); those that do use the default simple console formatter, which prints no timestamps. The content root path in `Microsoft.Hosting.Lifetime` lines is removed by the path rule.
- **Stability gate.** Allocation counts (`GC.GetAllocatedBytesForCurrentThread`) and test reports are kept only if their output is the same every time: the Dev runs each such fixture 20 times in CI; if any normalized line differs, that kind of output is dropped from lessons (allocation lessons then print comparisons such as "0 bytes" vs "more than 0 bytes", or `text` blocks without an output check), and the ADR says why.
- **The timeout.** 30 s per example **run** (`TIMEOUT`, as for the other runners). The restore and the warm-up builds in `prepare` have their own limit, 15 minutes for the whole set. Builds count against the example's timeout only in build-diagnostics mode, where the build is the run.
- **Speed and the compile cache.** A file-based app build goes through MSBuild, which costs about a second or more per example even warm. The design must keep the full track under the time budget ("Done when"). The Dev measures first (Step 4) and picks:
  - **(a)** per-example `dotnet build <file>` in `prepare`, in parallel (one process per CPU, MSBuild and compiler servers warm), then `dotnet run --no-build <file>` per example, with the file-based build cache (keyed by the SDK on the file's content and directives) kept in the cache folder; or
  - **(b)** a batch compile driver, as the Kotlin runner does (`CompileDriver.java`): one small C# program in `crates/content/data/csharp-examples/`, built once per run, that compiles every run-mode example with the SDK's own Roslyn (`Microsoft.CodeAnalysis.CSharp` from the SDK folder, same references and options as the file-based build), writes each example's assembly and `runtimeconfig.json` into the compile cache, and keeps each example's diagnostics apart; each example then runs as its own process. The diagnostics it prints must equal MSBuild's after normalization, checked by a fixture.

  Whichever is used, an unchanged example is not compiled again on a warm run, and the ADR records the choice and the measured times.
- **The database.** When an example's pins include `npgsql`, `dapper` or `efcore`, the runner creates a fresh database `ex_<index>` with `psql` on the server of `DATABASE_URL`, passes it to the program as `ConnectionStrings__Default` in Npgsql's key-value form (`Host=…;Port=…;Username=…;Password=…;Database=ex_<index>`), which `builder.Configuration.GetConnectionString("Default")` and `Environment.GetEnvironmentVariable` both read, and drops it afterwards. The Dev reuses the shared `psql`, `database_name` and `database_url` helpers of `mod.rs`. Without `DATABASE_URL`, the run stops before the first build and names the example.
- **The varies list.** An entry may say `track = "csharp"`. Entries without `track` still mean `java`.
- **The other runners do not change.** `run-examples content --track java`, `--track rust`, `--track kotlin`, `--track python`, `--track js-ts`, `--track go` and `--track shell` report the same counts and warnings as on `main`.
- **Today's tree has no C# example.** `content/` has no `csharp` block with an `output`. The new job reports 0 examples on `main` and passes, until island 1's PR (Tasks 3–7).
- **The CLI.**
  - `run-examples <content-dir> [--lang pt|en] [--only <island>] [--masters <list>] [--track java|rust|kotlin|python|js-ts|go|shell|csharp]`.
  - Without `--track`, every track that has examples runs; a missing toolchain for a track with examples is an error, never a silent skip. With `--track csharp`, a tree with no C# examples reports 0 and passes.
- **`content.yml`:** a new job `csharp-examples`, in parallel with the others, shaped like `go-examples`:
  - `needs: scope` and `if: needs.scope.outputs.csharp == 'true'`; `.github/scripts/content-scope.sh` gains `csharp` in `TRACKS` and in its pattern of known track folders (`content/csharp/`), and the scope test script covers it. A PR that only changes `content/csharp/**` then runs `content check`, `check-quiz`, `shell-examples` and `csharp-examples` only, and a PR that only touches another track's folder skips `csharp-examples`. `MASTERS` comes from `needs.scope.outputs.csharp_masters`, as in the other jobs;
  - `runs-on: ubuntu-24.04` (a free standard runner: the repository is public). Pinned to 24.04, not `ubuntu-latest`, because culture formatting comes from the image's ICU library, and a silent image upgrade could change a `pt-BR` output; the shell job does the same for bash;
  - `actions/setup-dotnet`, pinned by SHA like every other action, with `global-json-file: crates/content/data/csharp-examples/global.json`, which installs exactly that SDK (and its runtimes) next to the image's preinstalled ones; `global.json` with `rollForward: disable` makes the folder use it;
  - in `crates/content/data/csharp-examples`: `dotnet --version` equals the `global.json` version, and `dotnet restore pins.csproj --locked-mode` passes (fails if the pins and the lock disagree, or a hash differs);
  - the same pinned `postgres` service image and health check as `rust-examples` and `go-examples`, with `DATABASE_URL` set the same way;
  - the repository's Rust toolchain and `Swatinem/rust-cache`, to build the content tool;
  - `actions/cache` for the NuGet packages folder and the compile cache, keyed on `global.json`, `Directory.Packages.props` and `packages.lock.json` plus the hash of the content's `meta.toml` files, with a restore key, so later runs start warm;
  - a "versions" step printing `dotnet --info` (SDK, runtimes, OS), the ICU version (`dpkg -s libicu74 | grep Version` or the Dev's equivalent) and `psql --version`;
  - the C# runner's integration tests (`cargo test -p lambdaria-content --locked --test it -- --ignored run::csharp_ --skip shell_`), then `run-examples content --track csharp --lang pt`, then `--lang en`, each with `--masters "$MASTERS"` when set;
  - `timeout-minutes: 25`;
  - the other jobs skip the C# tests (`--skip csharp_`). The prefix `csharp_` is not a substring of any existing test name (checked by the Dev with `cargo test -- --list`; choice 23);
  - the existing path filters already cover `crates/content/data/**`; the `concurrency` group already cancels superseded PR runs.
- **Budget.** The project's budget is US$ 5–10 a month and this adds nothing to it:
  - GitHub-hosted standard runners are free for public repositories, and `content.yml` runs only in the public one;
  - the .NET SDK and the NuGet packages are free downloads, cached between runs;
  - the private `lambdaria-quiz` CI does not run examples, so its free minutes are not touched;
  - the CI path filter keeps content PRs of other tracks from running `csharp-examples` at all;
  - no paid runner, no larger runner, no external service, no new secret.

  Even so, the job must stay quick, because QA Conteúdo waits on it: see "Done when".

**How a reader installs the same SDK** (written into `docs/content-format.md` and the island 1 idea text): the official install script, `./dotnet-install.sh --jsonfile global.json` (or `--version 11.0.101`), or the distribution's or Microsoft's packages for .NET 11, then `dotnet --version` in the folder with `global.json`.

**ADR 034, new section "C# (C6 Task 1)", records:**
- the SDK pin through `global.json` with `rollForward: disable`, the runtime check, and the version policy;
- file-based apps as the unit of an example, and the allowed directives;
- the pin table in `Directory.Packages.props`, `pins.csproj` with the committed `packages.lock.json`, `pins.toml`, the one locked restore and offline restores afterwards, and the per-example `#:package` check;
- the three command shapes, the test-mode spike's result, and their normalization;
- the `dotnet format whitespace` and no-warnings checks;
- the compile design, (a) or (b), with measured times;
- the cleaned environment variables, the English SDK messages, the `C.UTF-8` locale, `TZ=UTC`, and the allowed `-e` list;
- the database per example and its `ConnectionStrings__Default`;
- the varies `track = "csharp"` key;
- the `csharp_` test prefix;
- alternatives rejected:
  - **a `.csproj` per example** (lost: a project file around every snippet, shown or hidden; a hidden one makes the shown command differ from the one run; file-based apps are what .NET 10+ offers for exactly this);
  - **`dotnet-script` or C# scripting (`.csx`)** (lost: a third-party tool with its own dialect, not what a .NET developer writes in a project);
  - **package versions in each `#:package` directive** (lost: hundreds of version strings to bump in content PRs; central management keeps them in one Dev-owned file);
  - **invariant globalization mode for every run** (lost: culture lessons need ICU's real `pt-BR` and `en-US` data);
  - **a container per example** (lost: slower, and one more image to pin, as ADR 034 said for Rust and Go).

- [ ] **Step 1: Failing tests** (unit tests in `run/csharp.rs`, beside the helpers):
  - `csharp_runner_takes_csharp_blocks`;
  - `other_tracks_are_collected_as_before`;
  - `dotnet_command_shapes_are_parsed`;
  - `unknown_dotnet_command_is_an_error`;
  - `command_file_must_match_heading`;
  - `test_mode_needs_a_tests_file_and_the_xunit_pin`;
  - `file_name_must_be_a_valid_assembly_name`;
  - `deps_must_be_pin_names`;
  - `package_directive_must_not_carry_a_version`;
  - `undeclared_package_directive_is_an_error`;
  - `include_project_and_ref_directives_are_errors`;
  - `property_directive_must_be_on_the_list`;
  - `env_option_must_be_on_the_list`;
  - `unhandled_exception_output_includes_stderr_and_exit_code`;
  - `build_mode_needs_a_diagnostic_and_follows_errors_for_exit_code`;
  - `diagnostic_paths_and_project_suffix_are_normalized`;
  - `build_chatter_is_dropped`;
  - `stack_trace_paths_are_normalized`;
  - `test_durations_are_normalized`;
  - `inherited_dotnet_variables_are_removed`;
  - `sdk_messages_are_forced_to_english`;
  - `csharp_variant_of_core_file_is_collected`;
  - `varies_entry_matches_csharp_track`;
  - `timeout_applies_to_run_not_prepare`;
  - `missing_dotnet_or_wrong_sdk_is_an_error`;
  - `database_pins_need_database_url`.

  The runs themselves are integration tests in `tests/it/run.rs`, `#[ignore]` unless the pinned SDK (and `DATABASE_URL` for the database fixtures) is present. `csharp-examples` runs them with `--ignored csharp_`. They cover:
  - `csharp_example_runs_and_matches` (top-level statements with string interpolation);
  - `csharp_unhandled_exception_matches` (an `InvalidOperationException` with the normalized stack and exit code);
  - `csharp_compile_error_matches` (`CS0103`);
  - `csharp_nullable_warning_matches` (`CS8602` in build mode, exit 0);
  - `csharp_warning_in_run_mode_fails`;
  - `csharp_unformatted_file_fails`;
  - `csharp_undeclared_package_fails` (`#:package Npgsql` without the pin);
  - `csharp_test_mode_matches` (one passing and one failing `[Fact]`, one `[Theory]`);
  - `csharp_test_report_is_stable` (20 runs);
  - `csharp_allocation_count_is_stable` (20 runs, if kept);
  - `csharp_culture_formats_pt_br` (`1.234,56` with an explicit `pt-BR` culture);
  - `csharp_fake_time_example_matches` (a `FakeTimeProvider` timeout, no real wait);
  - `csharp_testserver_example_matches` (a minimal API called through `TestServer`);
  - `csharp_npgsql_example_gets_a_fresh_database`;
  - `csharp_efcore_example_matches` (`EnsureCreated`, an insert and a query, with `ToQueryString` output).
- [ ] **Step 2: Implement.** Teaching comments go at:
  - `CSharpRunner` as one more `Box<dyn Runner>` (Rust Book ch. 18);
  - the command-shape enum and its `match` (ch. 6, 19);
  - parsing the `#:` directives into an enum with `Result` (ch. 6, 9);
  - building the `dotnet` command lines and the cleaned environment (ch. 8);
  - the pin table in a `BTreeMap` and the package check (ch. 8);
  - the normalization iterator chains and the regex replacements (ch. 13);
  - the child processes, in parallel for the builds, with their timeouts (ch. 16).
- [ ] **Step 3:** Run every other merged track (`--track java`, `rust`, `kotlin`, `python`, `js-ts`, `go`, `shell`), PT and EN. The results are identical to `main`, with the same counts and warnings. Paste the summaries into the PR.
- [ ] **Step 4:** Measure, then run the synthetic C# fixtures locally and in `csharp-examples`. State in the PR:
  - the cold run time (empty caches) and the warm run time of the job, from the Actions log;
  - the time per example cold and warm, by mode, for design (a), and for (b) if (a) misses the budget;
  - the projected time for the full track (about 380 C# examples per language at the end of C6, from 31 masters × about 6 examples, plus the core variants later).
- [ ] **Step 5:** Paste into the PR two real failing runs, captured from `csharp-examples` (not typed by hand): the unhandled-exception fixture and the compile-error fixture, each with its code, its recorded `output` and the job's line showing it matched. Then push a deliberately wrong recorded output on a throwaway commit, paste the job's mismatch report, and revert the commit before review.
- [ ] **Step 6: Commit.** `feat(content): C# example runner`

**Done when:**
- Every test passes, including the ignored ones in `csharp-examples`.
- The runs of every other track report the same numbers as before.
- `content.yml` has every job green, and a throwaway PR touching only a file under `content/csharp/` (opened and closed by the Dev, as the path-filter PR did) runs `csharp-examples` and skips the other track jobs.
- **Commands QA Lambdaria runs from a clean checkout** (with the pinned SDK installed, for example with `dotnet-install.sh --jsonfile crates/content/data/csharp-examples/global.json`):
  - `cargo test -p lambdaria-content --locked`;
  - `(cd crates/content/data/csharp-examples && dotnet --version && dotnet restore pins.csproj --locked-mode)`;
  - with `DATABASE_URL` set to a local PostgreSQL: `cargo test -p lambdaria-content --locked --test it -- --ignored run::csharp_`;
  - `cargo run -p lambdaria-content --release --locked -- run-examples crates/content/tests/fixtures/csharp-content --track csharp --lang en`, which reports every fixture as matching;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track csharp`, which reports 0 examples and passes;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track java --lang pt`, with the same summary as `main`.
- **A sample example passes:** QA writes a new 10-line C# example into a scratch copy of the fixture tree (a `struct` copied by assignment and changed, both printed), records its output by running it with the pinned SDK, and `run-examples` matches it. QA then changes one character of the recorded output and sees a mismatch.
- **Failures are real:** the PR shows the unhandled exception and the compile error as captured from CI (Step 5), and they match what QA gets locally with the same pins.
- **Time and cost:** the `csharp-examples` job runs on a free standard runner, adds no paid service, finishes the fixtures in under 6 minutes cold and under 3 minutes warm, and the PR's projection for the full C6 track is under 12 minutes warm. If the projection is over, the Dev switches to design (b) or another faster design before merging, not after.
- The ADR 034 C# section exists, and `docs/content-format.md` and `content/TRANSLATING.md` describe C# examples.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 13, 16, 18, 19.

### Task 2: C# track skeleton (Conteúdo; QA Conteúdo)

**May run in parallel with Task 1:** it has no examples and no outputs. It goes in the runner order (see "Order and parallel work").

**Files (public):**
- `content/csharp/track.toml`: `id = "csharp"`.
- `content/csharp/pt.toml` and `content/csharp/en.toml`: the track's `name` ("C#") and `intro`.
- For each of the 8 islands, `content/csharp/<island>/` (folder name = island id, `csharp-` prefix) with:
  - `island.toml`: `id`, `order` from 1 to 8, `atlas_regions = []`, `bosses = []`. The boss id is added by its island task, because `check-quiz` requires a listed boss to exist;
  - `pt.toml` and `en.toml`: the island's `name` and a one-sentence `intro`.
- `content/i18n.toml`: add all 8 `csharp/csharp-<island>` entries now, because PT and EN are written together, so EN is mandatory from the first master on. Update the comment line that counts the listed tracks.
- `content/GLOSSARY.md`: the C# track and island names in PT and EN, and the C# terms that stay in English in both languages (`async`/`await`, `Task`, `record`, `struct`, `nullable`, `LINQ`, `query`, `delegate`, `lambda`, `generic`, `middleware`, `endpoint`, `DbContext`, `tracking`, `channel`, `span`, `boxing`, `JIT`, `Native AOT`, `garbage collector`, `analyzer`, `fixture`, `NuGet`, `SDK`). `tools/content/glossary-coverage.sh` passes.
- `content/README.md`: the tree gains `csharp/`.

**Files (quiz):**
- `csharp/.gitkeep`.
- `README.md`: the tree gains `csharp/` and the `bosses/csharp-*` naming.

**Behavior:**
- `check content` passes with 8 empty islands.
- Staging then shows a C# tab with 8 islands and no masters. Island 1 is open and the others are locked (no boss yet, ADR 031). This is accepted while C6 runs, as C1–C5 accepted it (choice 5).
- With M4 Task 17 on staging, the dock lists the C# islands and they use the generic island in the C# biome (crystals, spec 6.1; the dock and world map already have C# colors in `crates/client/src/ui/dock.rs` and `crates/client/src/render/worldmap.rs`). Before Task 17 they are `NoMap` (ADR 040), and the catalog is the way in.

- [ ] **Step 1:** Write the files. Run `check content`, the quiz `check` and `tools/content/glossary-coverage.sh`.
- [ ] **Step 2: Commits.** `feat(content): C# track skeleton` (public) and `chore: C# track folder` (quiz). Quiz PR merged first.

**Done when:**
- Both CIs are green.
- QA Conteúdo sees the C# tab on staging after the public merge's deploy.
- QA Conteúdo checks that the glossary has every island name in both languages.
- Not visual: the catalog already exists and nothing in its look changes.

**Reference:** none (content only).

### Tasks 3–41: C# masters and bosses, one island per PR (Conteúdo; QA Conteúdo)

**One island per PR (owner, 2026-12-13).** Each island is delivered as **one task**: all its masters and its boss in **one PR pair**, the quiz PR merged first and then the public PR, after QA Conteúdo approves both current heads and every CI is green. The per-master and boss task numbers below (Tasks 3–41) are kept as the island's **checklist**, so the specs, prerequisites and cross-references stay addressable; they are not separate PRs or board rows. Core variants (Tasks 42–70 and 73–74) still go in batches of 3–5 masters.

| Island task | Checklist | Island | PR pair |
|---|---|---|---|
| Island 1 | Tasks 3–7 | `csharp-fundamentals` | 4 masters + `csharp-silent-overflow` |
| Island 2 | Tasks 8–12 | `csharp-types-and-memory` | 4 masters + `csharp-null-reference` |
| Island 3 | Tasks 13–17 | `csharp-collections-and-linq` | 4 masters + `csharp-deferred-query` |
| Island 4 | Tasks 18–21 | `csharp-errors` | 3 masters + `csharp-swallowed-exception` |
| Island 5 | Tasks 22–26 | `csharp-async` | 4 masters + `csharp-async-void` |
| Island 6 | Tasks 27–31 | `csharp-aspnet-core` | 4 masters + `csharp-captive-dependency` |
| Island 7 | Tasks 32–36 | `csharp-testing-and-tooling` | 4 masters + `csharp-flaky-clock` |
| Island 8 | Tasks 37–41 | `csharp-runtime` | 4 masters + `csharp-hidden-allocation` |

- **Board row:** one per island, title `[Conteúdo] C6 Tasks X–Y: island N <island-id>` (for example `[Conteúdo] C6 Tasks 3–7: island 1 csharp-fundamentals`), with the owner the board uses for content rows at the time.
- **Inside the PR,** one commit per master and one for the boss is recommended (it makes review and a revert easy), but the PR is reviewed and merged as a whole.
- **Prerequisites across islands** point only to earlier islands, which are merged before the next island's PR opens. Prerequisites inside an island (for example Task 19 on Task 18) are satisfied in the same PR.
- **Size.** An island PR is about 4–5 masters (roughly 20k words of lesson text per language, plus the quiz). If one goes over about 35k words per language, the Tech Lead splits it into two PR pairs (masters, then masters plus boss) before delegating, and records the split on the board row. The boss is always in the island's last pair, because `check-quiz` requires its masters to exist.

**Gate: no island task starts before Task 1 is on `main`.** As in C2–C5, Conteúdo does not draft masters ahead on the runner's branch: the outputs must come from the merged runner.

The work goes island by island, in order. Inside an island task, the masters are written in their `NN` order, then the boss.

**Checklist for every master of the island:**
- [ ] **Step 1:** Write `content/csharp/<island>/<NN>-<master-id>/`:
  - `meta.toml`: `id`, `order`, `techniques`, `topic`, an `npc_look` from the existing look fields, chapters, files, `deps` (pin names), commands and `prerequisites`. No `atlas_id` and no `atlas_page` (spec 6.5: new masters have no "Open in Atlas" link);
  - `pt.md` and `en.md`: the front matter (title, NPC name, `hello`, `after`, technique names and descriptions) and the chapters, with an optional final "Further reading" / "Para ir além" line (book title and author only).

  Write the same master in `lambdaria-quiz/csharp/<island>/<NN>-<master-id>/` (`meta.toml`, `pt.toml`, `en.toml`). PT and EN are written together, and neither is a translation afterthought.
- [ ] **Step 2: Shape**, in the Atlas sizes. These are the C0 averages per master: about 11.6 questions, 1.6 traps, 3.9 incidents and 3 techniques.
  - 4 required chapters plus 1 extra. Each chapter has an idea file, one or two examples with real outputs, and 2–3 questions.
  - 1–2 traps (`find the line`, with an optional `nature` of `practice` or `security`) and 3–4 incidents (a log plus a question).
  - 10–14 questions in all, with at least 2 `bug` and 2 `complete`, the rest `choice`. All are tagged `csharp`.
  - Notes on the lines that teach the point. Side panels where a table or a flow explains better than prose.
  - **"See it in":** Lambdaria has no C# code, so no lesson points at a Lambdaria file as if it were C#. Where the task names a Lambdaria file, it is a **comparison** ("the same idea in Lambdaria's Rust: ..."), by path, without copying its code. Where the task says "no Lambdaria link", the idea file names none.
  - .NET docs references as "see the .NET docs, \"<page title>\"" in the idea text or a note, the C# specification by section, and packages by id.
- [ ] **Step 3: Commit** `feat(content): csharp <master-id>` in each repository, on the island's branches.

**Checklist for the island's boss:**
- [ ] **Step 4:** Write `lambdaria-quiz/bosses/<boss-id>/`:
  - `meta.toml`: `island = "csharp/<island>"`, `requires` (all the island's masters), 8 phase 1 attacks (formats `stack`, `log` and `ticket`, each one's right technique taught by a required master) and 4 phase 2 items (`choice`, `bug` or `complete`, tagged `csharp`);
  - `pt.toml` and `en.toml`: the name, lines, attack texts and phase 2 texts.
- [ ] **Step 5:** Add the boss id to `content/csharp/<island>/island.toml` `bosses`. Commit `feat(content): csharp boss <boss-id>` in each repository.

**Then, once per island:**
- [ ] **Step 6:** Run, from both checkouts side by side:
  - `run-examples content --track csharp --only csharp/<island> --lang pt`, then `--lang en`;
  - `check content`;
  - `check-quiz` (no baseline writes);
  - `pair --n 10 --seed <PR number>`.
- [ ] **Step 7:** Open both PRs (titles `feat(content): csharp island N <island-id>`) and link them. Paste the `pair` output and the `run-examples` summaries into the quiz PR body, with the list of masters and the boss. Send both to QA Conteúdo.

**Done when (every island task):**
- `ci`, `content.yml` (with the path filter: `content check`, `check-quiz`, `shell-examples` and `csharp-examples`) and the quiz `check` (run against the public branch) are green.
- `check content` reports no length warning, and the PT/EN structure is equal for every master.
- `check-quiz` reports no gap or length finding, with no baseline change, and the boss passes it (techniques taught by its required masters).
- Every `output` was produced by `run-examples`. QA Conteúdo reruns one example of each master from a clean checkout.
- QA Conteúdo approves both heads after the `pair` review and the originality spot-check (3 paragraphs per master).
- The pair is merged quiz first, then public, and `deploy-staging` is green.
- On staging, QA Conteúdo plays one chapter of each master, then beats the boss with an account that has done the island, and the next C# island opens. For island 1, QA Conteúdo also confirms a guest can play it and fight the boss.
- The boss shows the generic figure. Not visual: no Designer review.

**Reference:** listed per master. ".NET docs" means Microsoft Learn's .NET, C#, ASP.NET Core and EF Core documentation, given by page title; the author checks that each page exists when writing the master and records the titles used in the PR body. Package docs are given by package id. The boss checklist items have no reference (content only).

#### Island 1 · `csharp-fundamentals`

**Delivery:** Tasks 3–7 ship together as one PR pair (one island per PR).

**Task 3 · 01 `csharp-first-program`**
- **Chapters:**
  1. a first program: one `.cs` file with top-level statements, `dotnet run Ola.cs`, `Console.WriteLine`; the program ends when the last statement runs;
  2. string interpolation and format specifiers (`{valor:N2}`, `{data:yyyy-MM-dd}`, alignment), `Console.Write` vs `WriteLine`, `Console.Error.WriteLine`;
  3. the compiler as the first teacher: an undeclared name (`CS0103`), a type mismatch (`CS0029`), a missing semicolon (`CS1002`), read in build-diagnostics mode;
  4. `dotnet format`: one format for a team; exit codes from top-level statements (`return 1;`) and `Environment.Exit` (what it skips);
  5. extra: what `dotnet run` does with a single file (a generated project, a build, a cache), and when a file grows into a project (master 4).
- **Traps:** an error printed to stdout with exit code 0. **Incidents:** a script that "succeeded" in CI while printing an error; a build that broke on a warning-as-error left after a quick fix.
- **See it in:** no Lambdaria link (no C# code). Compare: Lambdaria's own first program, `crates/server/src/main.rs`, and `cargo fmt --check` in `.github/workflows/ci.yml`, Rust's version of `dotnet format` in CI.
- **Reference:** .NET docs "File-based apps", "Top-level statements", "String interpolation", "dotnet format"; NuGet none.

**Task 4 · 02 `csharp-types-and-control-flow`**
- **Chapters:**
  1. built-in types (`int`, `long`, `double`, `decimal`, `bool`, `char`, `string`), `var` and when to write the type, `const`;
  2. integer overflow: unchecked by default at run time, `checked` blocks and expressions, `OverflowException`, constant overflow that does not compile (`CS0220`);
  3. `decimal` vs `double` (`0.1 + 0.2`), implicit widening and explicit casts that truncate, `Parse` vs `TryParse` on user input;
  4. control flow: `if`, `for`, `foreach`, `while`, `switch` statements and switch expressions with patterns, labeled `break` and `continue` (C# 15);
  5. extra: `BigInteger` for numbers that must not wrap, and the `<CheckForOverflowUnderflow>` project setting.
- **Traps:** an `int` counter that wraps silently. **Incidents:** a negative stock after an unchecked subtraction; a price rounded wrong because it was stored as `double`.
- **See it in:** no Lambdaria link. Compare: checked tile math in `crates/shared/src/path.rs`, where Rust panics on overflow in debug builds and C# wraps unless `checked`.
- **Reference:** .NET docs "Integral numeric types", "Floating-point numeric types", "The checked and unchecked statements", "switch expression", "What's new in C# 15" (labeled `break` and `continue`).
- **Prerequisite:** Task 3.

**Task 5 · 03 `csharp-methods-and-classes`**
- **Chapters:**
  1. methods, parameters and return values, optional and named arguments, `params` collections (C# 13);
  2. `out` parameters and the Try pattern as a first look (island 4 goes deep), local functions, expression-bodied members;
  3. classes, fields and auto-properties, `init` as a first look, the `field` keyword (C# 14) for a property with a check;
  4. constructors, primary constructors (C# 12) for simple services, `static` members and classes;
  5. extra: why C# has properties instead of getter and setter methods, and object initializers.
- **Traps:** two `string` parameters swapped at a call, fixed with named arguments. **Incidents:** a public field changed from everywhere that had to become a property with a check; a primary constructor parameter captured and mutated by mistake.
- **See it in:** no Lambdaria link. Compare: `impl` blocks and associated functions on the types of `crates/shared/src/content.rs`.
- **Reference:** .NET docs "Methods (C# programming guide)", "Properties", "Primary constructors", "The field keyword".
- **Prerequisite:** Task 4.

**Task 6 · 04 `csharp-projects-and-namespaces`**
- **Chapters:**
  1. from one file to a project: `dotnet project convert` (shown), the `.csproj` and its key properties (shown as `xml`);
  2. namespaces, file-scoped namespaces, `using` directives, global usings and implicit usings;
  3. access modifiers: `public`, `internal`, `private`, `protected`, `file` (C# 11); assemblies as the unit of `internal`;
  4. layout: solutions (`.slnx`), `src/` and `tests/`, project references, `InternalsVisibleTo` for tests (trees shown as `text`, not run);
  5. extra: naming namespaces and assemblies, and XML documentation comments.
- Examples are one file each; multi-project layouts are shown without an output (Global Constraints).
- **Traps:** a helper made `public` that other teams started to depend on. **Incidents:** a circular project reference that blocked a refactor; a type name clash between two namespaces brought in by global usings.
- **See it in:** no Lambdaria link. Compare: the module tree in `crates/shared/src/lib.rs` (and the C1 master `rust-modules-and-crates`), where `pub(crate)` plays the role of `internal`.
- **Reference:** .NET docs "Namespaces", "Access modifiers", "MSBuild project SDKs", "Solution files (.slnx)", "file-based apps" (convert).
- **Prerequisite:** Task 5.

**Task 7 · boss `csharp-silent-overflow`.** It requires Tasks 3–6.

#### Island 2 · `csharp-types-and-memory`

**Delivery:** Tasks 8–12 ship together as one PR pair (one island per PR).

**Task 8 · 01 `csharp-value-and-reference-types`**
- **Chapters:**
  1. a `struct` is copied on assignment and on calls, a `class` instance is shared (printed before and after);
  2. `ref`, `in` and `out` parameters, `ref` locals and returns as a first look;
  3. boxing: a `struct` stored as `object` or an interface, the copy it makes, and a mutation lost in the box;
  4. `string` is an immutable reference type that compares by value; when to choose a `struct` (small, immutable) and when not;
  5. extra: stack and heap as a first look (island 8 goes deep), and `ref struct` as an idea.
- **Traps:** a mutable `struct` changed through a copy in a `List<T>`. **Incidents:** a "lost" update on a struct read from a dictionary; an interface call in a loop that boxed a struct every time.
- **See it in:** no Lambdaria link. Compare: Rust's moves, copies and borrows, the C1 masters `rust-ownership-moves` and `rust-borrowing`.
- **Reference:** .NET docs "Value types", "Reference types", "Boxing and Unboxing", "Method parameters" (`ref`, `in`, `out`), "Choosing between class and struct".
- **Prerequisite:** Task 5.

**Task 9 · 02 `csharp-nullable-reference-types`**
- **Chapters:**
  1. the nullable context: `string` vs `string?`, and the warnings `CS8602` and `CS8600` (build-diagnostics mode);
  2. `?.`, `??`, `??=`, `is null`/`is not null`, and the `!` operator: what it silences and what it does not check;
  3. constructors and `CS8618`: `required` members, initializers, and constructors that set every field;
  4. `Nullable<T>` for value types (`int?`), and attributes for helpers (`[NotNullWhen(true)]`, `[MaybeNull]`);
  5. extra: null at the edges (JSON fields, database columns, old libraries), and turning warnings into errors (`<WarningsAsErrors>nullable</WarningsAsErrors>`).
- **Traps:** a `!` that hides a real `null` from a dictionary lookup. **Incidents:** a `NullReferenceException` log from a field deserialized as `null`; a nullable warning ignored for months that became a production crash.
- **See it in:** no Lambdaria link. Compare: `Option<T>` in `crates/shared/src/content.rs`, where absence is a type, not an annotation.
- **Reference:** .NET docs "Nullable reference types", "Resolve nullable warnings", "Attributes for null-state static analysis", "required modifier".
- **Prerequisite:** Task 8.

**Task 10 · 03 `csharp-records-and-equality`**
- **Chapters:**
  1. `record class`: value equality, `ToString`, deconstruction, `with` expressions for a changed copy;
  2. `record struct` and `readonly record struct`; `init` setters and immutable data;
  3. equality: `==` on classes (reference) vs records (value), `Equals` and `GetHashCode` together, `IEquatable<T>`;
  4. a mutable key in a `Dictionary` or `HashSet`: changed after insertion and never found again;
  5. extra: records with collections inside (equality compares the reference of the list), and `EqualityComparer<T>.Create` (.NET 11).
- **Traps:** a class with `Equals` overridden and `GetHashCode` not. **Incidents:** duplicate entries in a set of "equal" orders; a record with a `List` inside that two "equal" records did not share.
- **See it in:** no Lambdaria link. Compare: `#[derive(PartialEq, Eq, Hash)]` on the id types of `crates/shared/src/content.rs` (`MasterId`, `ChapterRef`).
- **Reference:** .NET docs "Records", "Equality comparisons", "with expression", "init keyword".
- **Prerequisite:** Task 8.

**Task 11 · 04 `csharp-interfaces-inheritance-and-unions`**
- **Chapters:**
  1. interfaces and implementations, explicit implementation, default interface methods;
  2. inheritance: `abstract`, `virtual`, `override`, `sealed`, `base` calls, and `new` hiding (with its warning `CS0108`);
  3. pattern matching: type, property, relational and list patterns, `is` with declarations;
  4. closed hierarchies and union types (C# 15): `union Pago(Pix, Cartao, Boleto)`, exhaustive `switch` without a discard, and the error when a case is missing;
  5. extra: extension members (C# 14), and composition over inheritance.
- **Traps:** a method hidden with `new` instead of overridden. **Incidents:** a new payment type that fell into a `default` branch and was charged twice; a deep class hierarchy no one could change.
- **See it in:** no Lambdaria link. Compare: enums with `match` in `crates/shared/src/protocol.rs`, and the C1 masters `rust-generics-traits` and `rust-trait-objects`.
- **Reference:** .NET docs "Interfaces", "Inheritance", "Pattern matching overview", "Union types", "What's new in C# 15" (closed hierarchies), "Extension members".
- **Prerequisites:** Tasks 9 and 10.

**Task 12 · boss `csharp-null-reference`.** It requires Tasks 8–11.

#### Island 3 · `csharp-collections-and-linq`

**Delivery:** Tasks 13–17 ship together as one PR pair (one island per PR).

**Task 13 · 01 `csharp-collections`**
- **Chapters:**
  1. arrays and `List<T>`: `Count` vs `Capacity`, growth, collection expressions (`[1, 2, 3]`, spreads `..`) and their `with(capacity: n)` argument (C# 15);
  2. `Dictionary<TKey, TValue>`: `TryGetValue`, `TryAdd`, the indexer that throws `KeyNotFoundException`, comparers (`StringComparer.OrdinalIgnoreCase`), and why output is ordered before printing;
  3. `HashSet<T>`, `Queue<T>`, `Stack<T>`, `PriorityQueue<TElement, TPriority>`, `SortedDictionary`, `OrderedDictionary<TKey, TValue>`;
  4. changing a collection inside `foreach` (`InvalidOperationException`), and `FrozenDictionary`/`ImmutableList` for read-mostly and shared data;
  5. extra: how `Dictionary` works (buckets and hash codes), and why a bad `GetHashCode` makes it slow.
- **Traps:** a `foreach` that removes items from the list it walks. **Incidents:** a report whose row order changed after deletes because it walked a dictionary; a case-sensitive key lookup that missed "Admin" vs "admin".
- **See it in:** no Lambdaria link. Compare: `BTreeMap` and `BTreeSet` in `crates/shared/src/progress.rs`, chosen for a fixed order.
- **Reference:** .NET docs "Collections", "Collection expressions", "Dictionary<TKey,TValue> class", "System.Collections.Frozen namespace".
- **Prerequisite:** Task 10.

**Task 14 · 02 `csharp-generics`**
- **Chapters:**
  1. generic methods and types (`Pilha<T>`), type inference at the call, `default(T)`;
  2. constraints: `class`, `struct`, `notnull`, `new()`, a base type, an interface, and the compile error without one;
  3. variance: `IEnumerable<out T>`, `Action<in T>`, why `List<Gato>` is not a `List<Animal>`;
  4. static abstract interface members and generic math: a `Soma<T>(...) where T : INumber<T>`;
  5. extra: how the runtime shares code for reference types and specializes it for value types, and when an interface is enough.
- **Traps:** a cast from `List<Derived>` to `List<Base>` expected to work. **Incidents:** three copy-pasted `Soma` overloads that drifted apart; a generic cache keyed by `object` that boxed every `int`.
- **See it in:** no Lambdaria link. Compare: trait bounds in the C1 master `rust-generics-traits`.
- **Reference:** .NET docs "Generic type parameters", "Constraints on type parameters", "Covariance and contravariance in generics", "Generic math".
- **Prerequisites:** Tasks 11 and 13.

**Task 15 · 03 `csharp-linq`**
- **Chapters:**
  1. LINQ method syntax: `Where`, `Select`, `OrderBy`, `First`/`FirstOrDefault`, `Any`, `Sum`; a pipeline read top to bottom;
  2. deferred execution: a query runs when enumerated; a side effect printed per element shows when; multiple enumeration of an expensive source, and materializing with `ToList`;
  3. grouping and joining: `GroupBy`, `CountBy`, `AggregateBy` (.NET 9), `Join`, `LeftJoin` (.NET 10), `FullJoin` (.NET 11), `ToDictionary`, `Chunk`;
  4. `IEnumerable<T>` vs `IQueryable<T>` as a first look (island 6 shows SQL), and when a `foreach` is clearer than LINQ;
  5. extra: query syntax (`from … where … select`), and how LINQ to Objects is built on iterators (Task 16).
- **Traps:** a query enumerated twice that called a service twice. **Incidents:** a `Count()` in a loop condition over a lazy query; a filter that "did not work" because the source list changed before enumeration.
- **See it in:** no Lambdaria link. Compare: the iterator chains in `crates/content/src/check.rs`, and the Java track's `lambdas-and-streams`.
- **Reference:** .NET docs "Language Integrated Query (LINQ)", "Standard query operators overview", "Deferred execution", "What's new in .NET 11" (LINQ joins).
- **Prerequisites:** Tasks 13 and 16 are written in the same PR; Task 15 builds on Task 16's lambdas only through their basic use, so it declares Task 14 as its prerequisite and links Task 16's chapter on closures.

**Task 16 · 04 `csharp-delegates-lambdas-and-iterators`**
- **Chapters:**
  1. delegates: `Func<T, TResult>`, `Action<T>`, `Predicate<T>`, lambdas and method groups;
  2. closures: a counter that keeps state, the `for` loop variable captured by every lambda vs `foreach` (one variable per iteration);
  3. events: `event EventHandler<T>`, subscribing, unsubscribing, and the publisher that keeps subscribers alive;
  4. iterators: `yield return`, `yield break`, laziness printed step by step, a custom `IEnumerable<T>` for a tree;
  5. extra: `IEnumerator<T>` and `Dispose` in `foreach`, and local functions vs lambdas.
- **Traps:** lambdas in a `for` loop that all see the last index. **Incidents:** a memory leak from an event never unsubscribed; an iterator with a `try`/`finally` whose cleanup ran late.
- **See it in:** no Lambdaria link. Compare: closures and their captures in the C1 master `rust-iterators-closures`.
- **Reference:** .NET docs "Delegates", "Lambda expressions", "Events", "Iterators", "yield statement".
- **Prerequisite:** Task 5.

**Task 17 · boss `csharp-deferred-query`.** It requires Tasks 13–16.

#### Island 4 · `csharp-errors`

**Delivery:** Tasks 18–21 ship together as one PR pair (one island per PR).

**Task 18 · 01 `csharp-exceptions`**
- **Chapters:**
  1. `throw`, `try`, `catch`, `finally`; the unhandled exception output (`Unhandled exception. System.InvalidOperationException: ...`), its stack trace and exit code;
  2. the hierarchy (`Exception`, `ArgumentException`, `InvalidOperationException`, `IOException`), catching specific types, exception filters with `when`;
  3. rethrowing: `throw;` keeps the stack, `throw ex;` loses it (both printed), wrapping with an inner exception;
  4. custom exceptions, and guard helpers (`ArgumentNullException.ThrowIfNull`, `ArgumentException.ThrowIfNullOrEmpty`, `ArgumentOutOfRangeException.ThrowIfNegative`);
  5. extra: what exceptions cost, and `ExceptionDispatchInfo` as an idea.
- **Traps:** `catch (Exception) { }` that hides every failure. **Incidents:** a stack trace that pointed at the rethrow, not the bug; a retry loop that retried a validation error forever.
- **See it in:** no Lambdaria link. Compare: `panic!` vs `Result` in the C1 master `rust-panic-vs-result`, and the Java track's `exceptions`.
- **Reference:** .NET docs "Exceptions and exception handling", "Best practices for exceptions", "Exception-handling statements", "Creating and throwing exceptions".
- **Prerequisite:** Task 11.

**Task 19 · 02 `csharp-disposal-and-cleanup`**
- **Chapters:**
  1. `IDisposable` and `using` statements; `using` declarations (C# 8) and their scope; the order of disposal printed;
  2. `finally` vs `using`, and an exception in the body and another in `Dispose` (which one you see);
  3. `IAsyncDisposable` and `await using`; a writer whose last bytes are flushed only in `DisposeAsync`;
  4. the dispose pattern for a class that owns resources, `SafeHandle`, and why finalizers are rare;
  5. extra: `using` in a loop vs around it, and what the GC does not clean (sockets, file handles, database connections).
- **Traps:** a `StreamWriter` never disposed, with a half-written file. **Incidents:** "too many open files" from connections opened per request and never disposed; a pool exhausted by readers left open.
- **See it in:** no Lambdaria link. Compare: `Drop` in the C1 master `rust-smart-pointers`, and the Java track's `try-with-resources` technique.
- **Reference:** .NET docs "Implement a Dispose method", "Implement a DisposeAsync method", "using statement", "Cleaning up unmanaged resources".
- **Prerequisite:** Task 18.

**Task 20 · 03 `csharp-errors-as-values`**
- **Chapters:**
  1. the Try pattern (`bool TryX(..., out T value)`), and `int.TryParse` as its model;
  2. a result type with C# 15 unions (`union Resultado(Sucesso, Falha)`), matched exhaustively; errors as data with a code and a message;
  3. validation errors vs exceptions: what the caller can handle vs what is a bug; exceptions only for the exceptional;
  4. logging once with `ILogger`: structured properties (`{PedidoId}`), log levels, and not logging and rethrowing at every layer;
  5. extra: `AggregateException` from parallel work as a first look (island 5), and the cost of exceptions in hot paths.
- **Traps:** a validation failure thrown as an exception and caught as control flow. **Incidents:** the same failure logged five times up the stack; an internal error message leaked to an API client (`nature = "security"`).
- **See it in:** no Lambdaria link. Compare: `crates/content/src/error.rs` (error enums written by hand, with their own `Display`) and the C1 masters `rust-error-types` and `rust-question-mark-and-conversions`.
- **Reference:** .NET docs "Union types", "Logging in .NET", "High-performance logging", "Best practices for exceptions".
- **Prerequisites:** Tasks 11 and 18.

**Task 21 · boss `csharp-swallowed-exception`.** It requires Tasks 18–20.

#### Island 5 · `csharp-async`

**Delivery:** Tasks 22–26 ship together as one PR pair (one island per PR).

**Task 22 · 01 `csharp-tasks-and-async-await`**
- **Chapters:**
  1. `Task` and `Task<T>`; `async` and `await`; an async `Main` with top-level `await`; results gathered, then printed in order;
  2. what `await` does: the method returns at the first incomplete await and continues later; runtime-async in .NET 11 and the stack trace of an exception thrown three awaits deep;
  3. `Task.WhenAll`: concurrency without threads for I/O, and its exceptions (the first rethrown, all in `Task.Exception`);
  4. blocking on async (`.Result`, `.Wait()`, `GetAwaiter().GetResult()`), `async void` and the exception that kills the process (run mode, normalized);
  5. extra: `ValueTask` and when it pays, and `ConfigureAwait(false)` and synchronization contexts as an idea (UI and old ASP.NET).
- **Traps:** an `async void` method whose exception crashes the process. **Incidents:** a thread pool starved by `.Result` calls under load; a fire-and-forget task whose failure no one saw.
- **See it in:** no Lambdaria link. Compare: Tokio's `async`/`.await` in `crates/server/src/ws.rs`, and the C1 master `rust-async-await`.
- **Reference:** .NET docs "Asynchronous programming with async and await", "Task-based asynchronous pattern (TAP)", "Async return types", "What's new in .NET 11" (runtime async).
- **Prerequisites:** Tasks 16 and 19.

**Task 23 · 02 `csharp-cancellation-and-time`**
- **Chapters:**
  1. `CancellationToken` and `CancellationTokenSource`, `Cancel`, `ThrowIfCancellationRequested`, `OperationCanceledException`;
  2. timeouts: `CancelAfter` (the 20× margin of the Global Constraints), `WaitAsync(TimeSpan)`, linked tokens (`CreateLinkedTokenSource`);
  3. `TimeProvider` injected into a service, and `FakeTimeProvider.Advance` in a test-like program: a timeout proven without waiting;
  4. passing the token all the way down (HTTP, database, channels), and `PeriodicTimer` for background loops;
  5. extra: cooperative cancellation vs aborting threads, and `CancellationToken.Register`.
- **Traps:** a token accepted as a parameter and never passed on. **Incidents:** calls to a slow dependency that kept running after the client left; a test suite slowed by real `Task.Delay` waits.
- **See it in:** no Lambdaria link. Compare: the injected clock in `crates/server/src/clock.rs` and the timeouts in `crates/server/src/ws.rs` (`tokio::time::timeout`).
- **Reference:** .NET docs "Cancellation in managed threads", "Task cancellation", "TimeProvider", NuGet `Microsoft.Extensions.TimeProvider.Testing`.
- **Prerequisite:** Task 22.

**Task 24 · 03 `csharp-threads-locks-and-shared-state`**
- **Chapters:**
  1. the thread pool and `Parallel.For`; a lost update on a shared counter (the final count shown to be less than expected is explained, not printed as a number, unless it is made deterministic);
  2. `lock` on a `System.Threading.Lock` (C# 13), `Interlocked.Increment`, and what each protects;
  3. `ConcurrentDictionary`: `GetOrAdd` with a factory that may run twice, `AddOrUpdate`, and `Lazy<T>` to run it once;
  4. `SemaphoreSlim` and `WaitAsync` for async critical sections (no `lock` around `await`, `CS1996`), lock ordering and a deadlock;
  5. extra: `volatile` and the memory model as ideas, and immutability as the simplest thread safety.
- **Traps:** a `Dictionary` written from several tasks at once. **Incidents:** a corrupted dictionary that made a request spin at 100% CPU; a deadlock from two locks taken in different orders.
- **See it in:** no Lambdaria link. Compare: Lambdaria's server keeps each room's state in one task (`crates/server/src/room.rs`), and the C1 master `rust-threads-send-sync`.
- **Reference:** .NET docs "Managed threading best practices", "lock statement", "Thread-safe collections", "SemaphoreSlim".
- **Prerequisite:** Task 22.

**Task 25 · 04 `csharp-channels-and-async-streams`**
- **Chapters:**
  1. `Channel.CreateBounded<T>` with a capacity and `BoundedChannelFullMode.Wait`; a producer and a consumer; completing the writer and `ReadAllAsync`;
  2. `IAsyncEnumerable<T>` with `yield return` in an async method, `await foreach`, and `[EnumeratorCancellation]`;
  3. `Parallel.ForEachAsync` with `MaxDegreeOfParallelism`, and `Task.WhenEach` (.NET 9) to handle results as they finish (printed after ordering);
  4. backpressure: what an unbounded channel does to memory, dropping vs waiting, and draining on shutdown;
  5. extra: pipelines of channels, and `System.IO.Pipelines` as an idea.
- **Traps:** an unbounded channel fed faster than it is read. **Incidents:** a batch that opened 10,000 database connections at once; a consumer that stopped on the first exception and left the producer blocked forever.
- **See it in:** no Lambdaria link. Compare: Tokio channels in `crates/server/src/ws.rs`, and the C1 master `rust-channels`.
- **Reference:** .NET docs "System.Threading.Channels library", "Generate and consume async streams", "Parallel.ForEachAsync", "Task.WhenEach".
- **Prerequisites:** Tasks 23 and 24.

**Task 26 · boss `csharp-async-void`.** It requires Tasks 22–25.

#### Island 6 · `csharp-aspnet-core`

**Delivery:** Tasks 27–31 ship together as one PR pair (one island per PR).

**Task 27 · 01 `csharp-minimal-apis`**
- **Chapters:**
  1. `WebApplication.CreateBuilder`, `MapGet` and `MapPost`, route parameters and constraints (`{id:int}`), called in-process through `TestServer` (`#:sdk Microsoft.NET.Sdk.Web`, the `testhost` pin);
  2. `TypedResults` and `Results<Ok<Pedido>, NotFound>`, status codes, route groups (`MapGroup`);
  3. JSON with `System.Text.Json` web defaults (camelCase, case-insensitive reads), `ProblemDetails` for errors, built-in validation for minimal APIs (`AddValidation`, data annotations);
  4. endpoint filters for cross-cutting checks, and the request body size limit;
  5. extra: minimal APIs vs controllers, OpenAPI document generation as an idea, and `app.Run()` on a real port (shown).
- **Traps:** an endpoint that returns `200` with an error message in the body. **Incidents:** a request with a misspelled field accepted and ignored; a large body that exhausted memory.
- **See it in:** no Lambdaria link. Compare: Lambdaria's Axum routes in `crates/server/src/content/routes.rs`, and the Java track's `spring-mvc-internals`.
- **Reference:** .NET docs "Minimal APIs overview", "Route handlers in Minimal API apps", "Create responses in Minimal API applications", "Handle errors in ASP.NET Core APIs", "Integration tests in ASP.NET Core" (TestServer).
- **Prerequisites:** core `http-rest`; Tasks 20 and 22.

**Task 28 · 02 `csharp-di-config-and-middleware`**
- **Chapters:**
  1. dependency injection: `AddSingleton`, `AddScoped`, `AddTransient`, what a scope is in a request, constructor injection;
  2. the captive dependency: a scoped service inside a singleton, caught by `ValidateScopes` at startup (the exception printed);
  3. configuration: `appsettings.json` (shown), environment variables (`ConnectionStrings__Default`, `Pagamentos__TimeoutSegundos`), the options pattern with `ValidateDataAnnotations` and `ValidateOnStart`;
  4. middleware: order printed per request, the exception handler, rate limiting (`AddRateLimiter`), request timeouts (`AddRequestTimeouts`), Kestrel limits; graceful shutdown with `IHostApplicationLifetime`;
  5. extra: keyed services, and why a service locator hides dependencies.
- **Traps:** a `DbContext` captured by a singleton. **Incidents:** a misspelled config key that silently used the default for months; authentication middleware registered after the endpoints it should protect.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/config.rs` (configuration read once at startup) and `crates/server/src/limit.rs` (rate limits on WebSocket messages).
- **Reference:** .NET docs "Dependency injection in ASP.NET Core", "Service lifetimes", "Options pattern in ASP.NET Core", "ASP.NET Core Middleware", "Rate limiting middleware in ASP.NET Core".
- **Prerequisite:** Task 27.

**Task 29 · 03 `csharp-ef-core`**
- **Chapters:**
  1. a `DbContext` with `UseNpgsql` and the connection string from configuration, an entity, `EnsureCreated` for the example's fresh database, migrations (`dotnet ef migrations add`, shown);
  2. LINQ to SQL: `ToQueryString()` printed, what translates and what throws (client evaluation), `AsNoTracking` for reads;
  3. the N+1: lazy-loading proxies (as an idea) and a loop of queries counted with a logging interceptor, vs `Include` and projections with `Select`;
  4. `SaveChanges` as a transaction, explicit transactions, optimistic concurrency with PostgreSQL's `xmin` and `DbUpdateConcurrencyException`;
  5. extra: a `DbContext` is not thread-safe and is scoped per request, compiled queries and split queries as ideas.
- **Traps:** a query in a loop that should be one query. **Incidents:** a log of 101 queries for one page; a lost update when two admins edited the same product.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/db.rs` and `crates/server/migrations/`, and the Java track's `spring-data-jpa`.
- **Reference:** .NET docs "Entity Framework Core overview", "Efficient querying", "Tracking vs. no-tracking queries", "Handling concurrency conflicts", Npgsql EF Core provider docs.
- **Prerequisites:** core `relational-sql`, `transactions-acid` and `orm-jpa-n1`; Tasks 15 and 28.

**Task 30 · 04 `csharp-dapper-and-npgsql`**
- **Chapters:**
  1. `NpgsqlDataSource` from configuration, opening a connection, `await using` for connections and commands;
  2. parameters (`@id`) vs interpolated SQL, and SQL injection shown with a harmless payload; Dapper's `QueryAsync<T>` and `QuerySingleOrDefaultAsync<T>` mapping to records;
  3. one query for many ids (`= ANY(@ids)` with an array parameter) vs a query per item (statements counted, deterministic); transactions with `BeginTransactionAsync` and rollback;
  4. cancellation tokens and command timeouts on queries, connection pooling and its limits;
  5. extra: choosing between EF Core and Dapper in one service, and `COPY` for bulk loads as an idea.
- **Traps:** a SQL string built with `$"..."` from input (`nature = "security"`). **Incidents:** a pool exhausted by connections never disposed; a report that hung because a query had no timeout.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/auth/session.rs` (sqlx queries with bound parameters).
- **Reference:** Npgsql documentation ("Basic usage", "Connection pooling"), NuGet `Dapper` documentation; PostgreSQL docs "Arrays".
- **Prerequisites:** core `relational-sql` and `transactions-acid`; Tasks 19 and 23.

**Task 31 · boss `csharp-captive-dependency`.** It requires Tasks 27–30.

#### Island 7 · `csharp-testing-and-tooling`

**Delivery:** Tasks 32–36 ship together as one PR pair (one island per PR).

**Task 32 · 01 `csharp-sdk-and-nuget`**
- **Chapters:**
  1. the `dotnet` CLI (`new`, `build`, `run`, `test`, `publish`, shown), SDK vs runtime, `global.json` and roll-forward; a runnable example prints `Environment.Version` and `RuntimeInformation.FrameworkDescription`;
  2. NuGet packages and `PackageReference`, central package management with `Directory.Packages.props` (shown);
  3. lock files (`packages.lock.json`) and `--locked-mode`, transitive dependencies and `dotnet nuget why` (shown), upgrading on purpose;
  4. NuGet audit (vulnerable packages as build warnings), package source mapping, signed packages, and the supply chain (typosquatting);
  5. extra: package licenses, and why some popular libraries changed to commercial licenses (check before you add).
- Commands and project files are shown without an output (Global Constraints).
- **Traps:** a floating version (`*`) in a project file. **Incidents:** a build that broke when a transitive package moved; a vulnerable package found months late.
- **See it in:** no Lambdaria link. Compare: the root `Cargo.toml` (ADR 001) and `Cargo.lock`, and this track's own pins in `crates/content/data/csharp-examples/` (Task 1).
- **Reference:** .NET docs "global.json overview", "Central Package Management" (NuGet docs), "Locking dependencies" (NuGet docs), "Auditing package dependencies for security vulnerabilities", "Package Source Mapping".
- **Prerequisite:** Task 6.

**Task 33 · 02 `csharp-xunit-basics`**
- **Chapters:**
  1. a test file with the `xunit` pin, `[Fact]`, `Assert.Equal`, the report of `dotnet run PrecoTests.cs` (test mode), one passing and one failing test;
  2. `[Theory]` with `[InlineData]` and `[MemberData]`, named cases, one behavior per test;
  3. `Assert.Throws` and `Assert.ThrowsAsync`, async tests, and `TestContext.Current.CancellationToken` (xUnit v3);
  4. a new test class instance per test, `IDisposable` and `IAsyncLifetime` for setup and teardown, class fixtures for shared expensive setup;
  5. extra: `dotnet test` in a real project, test output (`ITestOutputHelper`), and coverage as an idea.
- **Traps:** a test that shares a static list between tests. **Incidents:** a test that passed because it compared a value with itself; tests that failed only when run in a different order.
- **See it in:** no Lambdaria link. Compare: `crates/content/tests/` and Rust's `#[test]` with `assert_eq!`.
- **Reference:** xUnit.net v3 documentation ("Getting started", "Shared context"), .NET docs "Unit testing C# with xUnit", "Unit testing best practices".
- **Prerequisite:** Task 22.

**Task 34 · 03 `csharp-test-doubles-and-integration-tests`**
- **Chapters:**
  1. interfaces as seams: a small interface for a dependency and a hand-written fake (no mocking library);
  2. `FakeTimeProvider`: a retry with backoff and a cache expiry tested without waiting;
  3. an API tested through `TestServer` (in one file, test mode), with a fake service swapped in through DI;
  4. a test against the real PostgreSQL: its own database from `ConnectionStrings__Default`, a transaction rolled back per test, data built per test;
  5. extra: flaky tests (real sleeps, shared state, order), and why mocks that check every call make refactors expensive.
- **Traps:** a test that waits with `Task.Delay` for background work. **Incidents:** a suite that took 4 minutes because of sleeps; a test that passed against an in-memory fake and failed on PostgreSQL's real constraints.
- **See it in:** no Lambdaria link. Compare: the injected clock in `crates/server/src/clock.rs` and `KeySource` in `crates/server/src/receipt.rs`.
- **Reference:** .NET docs "Integration tests in ASP.NET Core", "TimeProvider", "Testing against your production database system" (EF Core docs), NuGet `Microsoft.Extensions.TimeProvider.Testing`.
- **Prerequisites:** Tasks 23, 28 and 33.

**Task 35 · 04 `csharp-analyzers-and-ci`**
- **Chapters:**
  1. Roslyn analyzers: a `CA` warning in build-diagnostics mode (for example `CA2016`, a token not forwarded), `AnalysisLevel`, and severities in `.editorconfig` (shown);
  2. nullable warnings as errors, `TreatWarningsAsErrors` in CI vs locally;
  3. `dotnet format` and `--verify-no-changes`, code style rules (`IDE`) vs correctness rules (`CA`);
  4. a CI pipeline (YAML shown, not run): restore in locked mode, build with warnings as errors, tests, NuGet audit, format check;
  5. extra: source generators as an idea (`System.Text.Json` source generation, logging), and third-party analyzers.
- **Traps:** a `#pragma warning disable` that hid a real bug. **Incidents:** a cancellation that never reached the database because the token was not forwarded; a warning count that grew to 900 because nobody failed the build.
- **See it in:** no Lambdaria link. Compare: `.github/workflows/ci.yml` (fmt, clippy with `-D warnings`, tests).
- **Reference:** .NET docs "Overview of .NET source code analysis", "Code analysis rule categories", "Configuration files for code analysis rules", "dotnet format".
- **Prerequisites:** Tasks 9 and 33.

**Task 36 · boss `csharp-flaky-clock`.** It requires Tasks 32–35.

#### Island 8 · `csharp-runtime`

**Delivery:** Tasks 37–41 ship together as one PR pair (one island per PR).

**Task 37 · 01 `csharp-clr-and-jit`**
- **Chapters:**
  1. C# to IL to machine code: the compiler emits IL, the JIT compiles it at run time; IL shown as `text` (from a disassembler, not run);
  2. tiered compilation and dynamic PGO: why the first calls are slower, explained, with `-e DOTNET_TieredCompilation=0` named and not timed;
  3. ReadyToRun and Native AOT: startup and memory trade-offs, trimming warnings and reflection limits (`dotnet publish` options shown);
  4. runtime-async in .NET 11: async moved into the runtime, and what it changes for stack traces and allocations (counted, not timed);
  5. extra: assembly loading and `AssemblyLoadContext` as ideas.
- **Traps:** a Native AOT build that broke reflection-based JSON at run time. **Incidents:** a cold start that timed out a health check; a "slow" benchmark that measured the JIT, not the code.
- **See it in:** no Lambdaria link. Compare: ahead-of-time compilation of the Rust server (`cargo build --release` in `crates/server/Dockerfile`), and the Java track's `java-code-to-jvm`.
- **Reference:** .NET docs "Managed execution process", "Tiered compilation", "ReadyToRun deployment overview", "Native AOT deployment", "What's new in the .NET 11 runtime".
- **Prerequisite:** Task 22.

**Task 38 · 02 `csharp-garbage-collector`**
- **Chapters:**
  1. generations 0, 1 and 2, promotion, `GC.Collect` and `GC.CollectionCount` (counts after forced collections, never pause times);
  2. the large object heap (85,000 bytes): `GC.GetGeneration` of a small and a large array printed;
  3. workstation vs server GC, DATAS, and container limits (`DOTNET_GCHeapHardLimit`, `GCHeapHardLimitPercent`) set with `-e`, with `GC.GetGCMemoryInfo().TotalAvailableMemoryBytes` printed;
  4. leaks in a GC language: an event subscription, a static cache, a timer; `WeakReference<T>` and `ConditionalWeakTable`;
  5. extra: finalization and why `Dispose` exists, and `GC.TryStartNoGCRegion` as an idea.
- **Traps:** a static dictionary used as a cache with no limit. **Incidents:** an out-of-memory kill in a container whose GC did not know the limit; memory that grew with every page view because of an event subscription.
- **See it in:** no Lambdaria link. Compare: `Rc` and `Weak` in the C1 master `rust-smart-pointers`. Cross-track: the Java track's `jvm-gc`, a generational collector too.
- **Reference:** .NET docs "Fundamentals of garbage collection", "Workstation and server garbage collection", "Runtime configuration options for garbage collection", "The large object heap on Windows systems" (applies to all OSes).
- **Prerequisite:** Task 37.

**Task 39 · 03 `csharp-spans-and-allocations`**
- **Chapters:**
  1. counting allocations with `GC.GetAllocatedBytesForCurrentThread` (deterministic counts, if Task 1 kept them; else comparisons);
  2. `Span<T>` and `ReadOnlySpan<char>`: slicing without copying, a parser without `Substring`, `stackalloc` for small buffers;
  3. `Memory<T>` for async code, `ArrayPool<T>.Shared` (rent and return), and `StringBuilder` vs `+=` in a loop;
  4. hidden allocations: boxing, closures capturing locals, LINQ in a hot loop, `params` arrays vs `params` spans;
  5. extra: `ref struct` rules, and `System.IO.Pipelines` as an idea.
- **Traps:** an array rented from the pool and never returned. **Incidents:** a JSON hot path that allocated per field; a pooled buffer returned twice and shared by two requests.
- **See it in:** no Lambdaria link. Compare: slices `&[T]` and `&str` in the C1 master `rust-borrowing`.
- **Reference:** .NET docs "Memory<T> and Span<T> usage guidelines", "Span<T>", "ArrayPool<T>", "Avoid allocations" (performance docs).
- **Prerequisites:** Tasks 8 and 38.

**Task 40 · 04 `csharp-diagnostics-and-production`**
- **Chapters:**
  1. measure first: BenchmarkDotNet with `[MemoryDiagnoser]` (output shown as `text`), and why one `Stopwatch` run proves nothing;
  2. `dotnet-counters`, `dotnet-trace` and `dotnet-dump` (output shown as `text`): GC counts, thread pool queue length, a dump of blocked threads;
  3. `System.Diagnostics.Metrics` and `ActivitySource`: a counter and a span recorded in-process by a `MeterListener`/`ActivityListener` and printed as counts;
  4. production: health checks (`MapHealthChecks`) tested through `TestServer`, `HostOptions.ShutdownTimeout`, an ASP.NET Core service in a container (Dockerfile shown);
  5. extra: OpenTelemetry exporters as an idea, and complexity wins (a `HashSet` lookup vs a `List` scan, with operation counts).
- **Traps:** a benchmark of code the JIT removed. **Incidents:** an endpoint that turned quadratic as the input grew; a service killed mid-request because shutdown did not drain.
- **See it in:** no Lambdaria link. Compare: the `.wasm` size step of `.github/workflows/ci.yml` (ADR 037), the same habit of measuring what ships.
- **Reference:** .NET docs "dotnet-counters", "dotnet-trace", "Creating metrics", "Distributed tracing instrumentation", "Health checks in ASP.NET Core"; BenchmarkDotNet documentation.
- **Prerequisites:** Tasks 27 and 39.

**Task 41 · boss `csharp-hidden-allocation`.** It requires Tasks 37–40.

### Tasks 42–70 and 73–74: C# variants of the core (Conteúdo; QA Conteúdo)

The format already exists (ADR 035, C1 Tasks 3 and 4), so these need only Task 1 on `main`. They start after island 8's boss (Task 41) is merged, so the track is complete first (choice 6). One task is one batch of 3–5 masters of one core island, in the core's order, as one PR pair. Bound chapters come from `docs/content-tagging-c0.md`. The core Linux island is neutral (no track variants) and gets no batch.

**Procedure (every batch):**
- [ ] **Step 1: Neutral chapters.**
  - For each Java code block of an `example` or `idea` file, add a `csharp` variant in PT and EN, with its own file name, command and deps (pin names), its real output, and notes on the same teaching lines (ADR 035: `[[chapters.files.variants]]` with `track = "csharp"`, and an info string `csharp name=<file>`).
  - The C# program teaches the same point, in idiomatic C# (Review Focus 6). It does not need the Java one's line count. PT and EN C# copies have the same line count as each other.
  - A Java example about a JVM-only fact (GC tuning flags, class loading) gets the .NET way of the same idea, not a port of the JVM API; where no .NET counterpart teaches the point, the block gets no variant and the existing notice shows.
  - Blocks in `sql`, `yaml`, `bash` and other non-track languages are shown to every track and get no variant.
  - A core example whose needs are not in the C# pin table (for example a JWT library) waits for a Dev pin PR, or uses the shared framework (`System.Security.Cryptography`, `HMACSHA256`, `Rfc2898DeriveBytes.Pbkdf2`, `CryptographicOperations.FixedTimeEquals`) when that teaches the same point. The Tech Lead checks the batch's deps and files the pin PR before delegating the batch.
- [ ] **Step 2: Language-bound chapters.** Write a C# chapter variant (ADR 035: `[[chapters.variants]]`, a `# Title {track=csharp}` heading): own title, summary, idea, examples, notes and slots, about the C# way of doing the same thing. Examples:
  - money with `decimal` (a built-in 128-bit decimal type), and `Math.Round`'s default banker's rounding vs `MidpointRounding.AwayFromZero`;
  - EF Core for the N+1 chapter (lazy loading vs `Include` and projections), since EF Core is the default ORM in .NET;
  - `unchecked` `ulong` arithmetic for the rolling-hash chapter, and `BitOperations`, `>>>` and `&` for the bit chapters;
  - `List<T>`, `Dictionary`, `PriorityQueue` and `SortedSet` for the collections chapters;
  - tasks, channels and `lock` next to Java threads for the concurrency chapters.

  Its questions are new ids tagged `csharp`.
- [ ] **Step 3: Quiz.**
  - Every question, trap and incident with Java code gets a same-id `csharp` variant (ADR 035), in PT and EN, with `name` set where the file name differs.
  - A question tagged `java` only because its code is SQL, YAML or shell, and which needs no Java to answer, may have been retagged `neutral` in C1–C5. If none has reached that batch, the retag is done here, listed in the PR with its reason, and the others reuse it.
- [ ] **Step 4:** Run `run-examples --track csharp --only core/<island>` (PT and EN), `check content`, `check-quiz` (per track, no baseline writes) and `pair`.
- [ ] **Step 5: Commits.** `feat(content): core <island> <NN–NN> in C#` in each repository.

**Done when (every batch):**
- All three CIs are green (a core PR runs every examples job, because it touches `content/core/`), and the per-track gap and length checks for `csharp` pass with no baseline entry.
- QA Conteúdo plays one chapter of the batch on staging as a C# account and as a Java account. The C# account sees the C# file names, code and questions. The Java account sees no change. Where the batch's core masters already have Rust, Kotlin, Python, JS/TS or Go variants, those accounts see no change either.
- QA Conteúdo reviews the `pair` sample.
- Not visual.
- If a batch's PR goes over about 30k words, the Tech Lead splits it before delegating.

The core grew in the 2026-12-13/14 gap batches (B1…B11), so Tasks 42–70 follow the core on `main` on 2026-12-14, and Tasks 73–74 the masters added by 2026-12-24. A core master added later is covered by its island's batch if that batch has not started; otherwise the Tech Lead adds a batch for it before Task 72.

| Task | Core island | Masters (NN) | Bound chapters to write in C# | Notes |
|---|---|---|---|---|
| 42 | Networking | 01–04 | about 2 (networking 02, 03) | first batch: the Tech Lead reviews it before the next starts; `HttpClient`, `SocketsHttpHandler` |
| 43 | AI | 01–05 | 0 | |
| 44 | Algorithms | 01–04 | about 7 (`algo-java`, `algo-binary-search`, `algo-memory`) | `algo-java` follows C1 open question 2; `Array.BinarySearch`, midpoint overflow on `int`, struct and array layout |
| 45 | Algorithms | 05–08 | about 4 | `algo-recursion`: the 1 MB default thread stack and the uncatchable `StackOverflowException`; `algo-hash`: randomized string hashing |
| 46 | Algorithms | 09–12 | 0 | |
| 47 | Algorithms | 13–15 | about 4 (`algo-concurrent`) | tasks, channels and `lock` next to Java threads |
| 48 | Algorithms | 16–17 | about 6 (`algo-rolling-hash`, `algo-collections`) | `unchecked` `ulong`; `PriorityQueue`, `SortedSet` |
| 49 | Algorithms | 18–21 | 0 | |
| 50 | Algorithms | 22–25 | about 6 (`coding-bits`, `coding-practical-java`) | `BitOperations`, `>>>`, shifts on signed vs unsigned |
| 51 | Delivery | 01–05 | about 3 (`testing`, `containers-12-factor`) | `testing` uses xUnit; containers: `dotnet publish` container support and chiseled images (shown) |
| 52 | Delivery | 06–10 | about 1 (`unit-testing-principles`) | hand-written fakes, `FakeTimeProvider` |
| 53 | Data | 01–04 | about 6 (`transactions-acid`, `orm-jpa-n1`) | EF Core and Npgsql transactions; the C# N+1 chapter uses EF Core |
| 54 | Data | 05–09 | about 1 (`migrations`) | EF Core migrations (shown) |
| 55 | HTTP & Security | 01–04 | about 1 (`session-token-jwt`) | JWT needs a pin PR (`Microsoft.AspNetCore.Authentication.JwtBearer`) or `HMACSHA256` by hand |
| 56 | HTTP & Security | 05–09 | about 2 (`password-hashing`, `cors-csp`) | `Rfc2898DeriveBytes.Pbkdf2`, `FixedTimeEquals`; ASP.NET Core CORS middleware |
| 57 | HTTP & Security | 10–13 | 0 | |
| 58 | Scale & Observability | 01–03 | about 2 | `HybridCache`/`IMemoryCache`, output caching |
| 59 | Scale & Observability | 04–07 | about 2 (`resilience`, `logs-metrics-traces`) | the `resilience` pin; `ILogger`, `Meter`, `ActivitySource` |
| 60 | Architecture | 01–04 | 0 | |
| 61 | Architecture | 05–08 | about 1 (`real-time`) | ASP.NET Core WebSockets through `TestServer`; SignalR as an idea |
| 62 | Architecture | 09–11 | 0 | |
| 63 | Architecture | 12–15 | 0 | |
| 64 | Architecture | 16–18 | 0 | |
| 65 | Fintech | 01–04 | about 4 (`fin-money`) | `decimal` and rounding modes |
| 66 | System Design | 01–04 | 0 | |
| 67 | System Design | 05–08 | 0 | |
| 68 | Career | 01–04 | 0 | |
| 69 | Career | 05–08 | about 2 (`project-service`, `project-platform`) | minimal API services |
| 70 | Career | 09–11 | 0 | |
| 73 | Data | 10–12 | 0 | `GroupBy` and `SortedDictionary`; `Dictionary` does not promise an order |
| 74 | Architecture + Scale & Observability | architecture 19–20, scale-observability 08 | 0 | records behind one interface for the sealed type (the example teaches polymorphism, so no `switch`); durable steps as `Func<string>`; formatted numbers with an explicit culture |

**Tasks 73–74** cover the core masters with Java code that no batch above lists, because the core grew after the table was written. They keep new numbers so that no existing task changes its number; they run after Task 70 and before the close (Task 72). None of these masters has a language-bound chapter on `main` on 2026-12-24, and their Java examples use only the JDK, so no batch is expected to need a pin PR.

**No variant needed:** `http-security` 11–13, `architecture` 12–13, `career` 10–12 and `linux` 01–08 have no Java code and no question tagged `java` on `main` on 2026-12-24, so they get no variant, even where a batch above includes them in its range.

The counts are estimates read from the C0 tagging table and the masters' tags, as in C1–C5. The Conteúdo bot confirms them at the start of each batch.

**Reference:** none (content only). The study note for these tasks points to ADR 035.

### Task 71: C# highlighter in the client IDE (Dev; visual: QA Lambdaria + Designer)

**Gate:** C1 Task 68 (the Rust highlighter) is merged, so the tokenizer tables and their shape are settled once, and the C3 and C5 highlighters have shown the pattern for more languages. It may run any time after C1 Task 68, in parallel with the content; nothing in C6 waits for it. Until it merges, C# code shows as plain text, which is the current behavior for unknown languages.

**Files:** `crates/client/src/ui/ide/highlight.rs` and its tests (and the module comment that lists the colored languages).

**Behavior:**
- `"csharp"` and `"cs"` map to a C# tokenizer (the same two info strings `lesson.rs` accepts): the reserved keywords and the contextual ones lessons use (`var`, `async`, `await`, `record`, `init`, `required`, `with`, `when`, `get`, `set`, `field`, `file`, `global`, `union`, `closed`, `extension`), `//` and `///` line comments and `/* */` block comments, regular strings with escapes, verbatim strings (`@"..."`), interpolated strings (`$"..."`, with the holes plain), raw string literals (`"""` across lines, with any number of `$`), char literals, numbers with `_`, `0x`, `0b` and the `m`, `f`, `d`, `L`, `u` suffixes, attributes (`[Fact]`) with the annotation class, preprocessor lines (`#if`, `#nullable`) and file-based app directives (`#:package`) as comments.
- `null`, `true`, `false`, `this` and `base` are keywords. Built-in type keywords (`int`, `string`, `bool`, `decimal`) are keywords too, since C# reserves them; library types (`List`, `Task`) stay as the type class where the tokenizer already colors PascalCase types for Java and Kotlin.
- It uses the existing token classes and colors (`Kind`), so no new color is introduced.
- The tokenizer is written as data (a keyword table and `Rules` flags), reusing the existing scanner where possible.

- [ ] **Step 1: Failing tests.**
  - `csharp_keywords_and_contextual_keywords`;
  - `cs_alias_maps_to_csharp`;
  - `csharp_line_doc_and_block_comments`;
  - `csharp_verbatim_and_interpolated_strings`;
  - `csharp_raw_string_spans_lines`;
  - `csharp_numbers_with_suffixes`;
  - `csharp_attribute_is_annotation`;
  - `csharp_directives_are_comments`;
  - `unknown_lang_stays_plain`.
- [ ] **Step 2:** Implement, then measure `gzip -9` of the release `.wasm` and state the growth in the PR (ADR 037: ceiling 1,048,576 B).
- [ ] **Step 3: Commit.** `feat(client): C# syntax highlighting in the IDE`

**Done when:**
- The tests pass, and the `.wasm` is within the ADR 037 ceiling, with its growth stated.
- QA Lambdaria and the Designer approve the same head. The Designer compares screenshots of one C# example and one Java example on staging with the M3 IDE reference. If the diff fits the lean-review rule (about 50 lines, client only), QA is skipped and only the Designer reviews, and the PR says so.

**Rust Book:** ch. 6, 8, 13.

### Task 72: Close C6 (Conteúdo for the docs PR; QA Conteúdo runs the checklist)

**Gate:** every core batch (Tasks 42–70 and 73–74) is merged. A core master with Java code that joined the core since then and is in no batch gets one first.

**Files:**
- Create `docs/manual-tests/c6-csharp-track.md`, the checklist below, rerun by QA Conteúdo whenever C# content changes.
- Update `content/README.md` (tree), `CHANGELOG.md`, `AGENTS.md` (if the layout table names tracks) and `docs/adr/README.md` (if the ADR 034 row text changed).
- Update `docs/superpowers/plans/2026-12-03-roadmap.md`: row 7 gains "C6 · C#: done", lets the next track in the order take the freed slot, and links the manual test.

**Staging checklist (QA Conteúdo, on the recorded SHA):**
- `/health` shows `"content":"ok"` with the new version.
- The catalog shows the C# tab with 8 islands in PT and in EN. Island 1 is open and islands 2–8 are locked for a new account.
- **A guest**, in PT and in EN:
  - plays a `csharp-fundamentals` chapter with a trap, an incident and every question type;
  - keeps it after a reload;
  - fights `csharp-silent-overflow` (generic figure).
- **An account on the C# track:**
  - beats `csharp-silent-overflow`, and `csharp-types-and-memory` opens;
  - plays one chapter in `csharp-async` and one in `csharp-aspnet-core`, opened through the debug route or a seeded progress as the M3 checklist does;
  - opens a core master with a bound chapter (`fin-money`) and sees the C# chapter variant, C# file names and commands, and C# questions;
  - gets a C# variant in a spaced review;
  - sees C# code colored in the IDE, if Task 71 is merged;
  - if M4 Task 17 is on staging: sails to `csharp/csharp-fundamentals` from the dock, sees the generic island in the C# biome (crystals), and the masters on their spots.
- **Accounts on the Java, Rust, Kotlin, Python, JS/TS and Go tracks** see the same core chapters exactly as before C6.
- The `.wasm` size is within the ceiling (ADR 037); apart from Task 71, C6 changes no client code.
- The M3 checklist (core and Java) and the checklists of the closed tracks (`docs/manual-tests/c1-rust-track.md` to `c5-go-track.md`, those that exist) still pass.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances.
  - `stats --content content --quiz ../lambdaria-quiz` reports the C# track (8 islands, 31 masters, 155 chapters or the reconciled number, 8 bosses) in PT and EN.
  - Every C# `output` and every core `csharp` variant is matched.
- [ ] **Step 2:** QA Conteúdo runs the checklist and records the SHA.
- [ ] **Step 3: Commit.** `docs: close C6 (C# track)`

**Done when:**
- All CIs are green on `main`.
- The checklist passes on the recorded SHA.
- `deploy-staging` for the merge commit is green.

---

## Order and parallel work

C6 is the **first track in the runner order** (C6 C#, C7 PHP, C8 C/C++, C9 Ruby; Swift after v1, owner decision 2026-12-14). All 10 launch tracks are active from 2026-12-14 (owner decision). Runners are built in the order C#, PHP, C/C++, Ruby, interleaved with the M4 tasks; skeletons follow the same order; masters start only after the track's runner is on `main`.

**The Dev's queue.** The runner goes ahead of the Dev's milestone work (the "runner before content" rule), one runner at a time:
1. the Dev task in progress, finished;
2. **C6 Task 1** (C# runner), queued first in the runner order, interleaved with the M4 tasks, so the masters never wait on it. Until island 1 merges, the job reports 0 examples; thanks to the path filter it costs nothing on PRs of other tracks;
3. back to the milestones;
4. C6 Task 71 (C# highlighter) whenever C1 Task 68 has merged, between milestone tasks, after the other tracks' highlighters if several are waiting.

| Step | Code front (Dev; QA Lambdaria) | C6 content front (Conteúdo; QA Conteúdo) | Other content fronts |
|---|---|---|---|
| 1 | C6 Task 1 (C# runner) first in the runner order, then its review. | Waits for the runner. | C1–C5 run. |
| 2 | Task 1 merged; `deploy-staging` green. Dev back to the milestones. | Task 2 (skeleton), then island 1 (Tasks 3–7, one PR pair), then islands 2–8 (Tasks 8–41), one PR pair per island, in order. | The other active tracks continue. |
| 3 | Pin PRs only when a C6 batch needs a package (rare). Task 71 after C1 Task 68. | Tasks 42–70 and 73–74 (core variants), after Task 41. | Core variants of their own. |
| 4 | — | Task 72, after every core batch, with QA Conteúdo. | — |

**Rules:**
- **No C# master starts before Task 1 is on `main`.** Before that, nothing would check its outputs.
- **An island merges as one PR pair, boss included.** The next island's PR opens only after the previous one is merged, so islands open in order on staging.
- **QA Conteúdo order:** one PR pair at a time, oldest first across the active tracks. When several tracks have a pair waiting, they take turns in track order, so no track starves.
- **Merge collisions.** The tracks' content PRs touch different folders, but all may touch `content/GLOSSARY.md`, `content/i18n.toml`, `content/README.md` and, in core batches, the same core masters. The second PR rebases after the first merges and reruns its checks; a core batch of one track never runs at the same time as another track's batch for the same core island.
- **A failed `deploy-staging` after a content merge comes first.** The author fixes it before anything else, and the Tech Lead tells the owner in the channel.
- **One open task per active track.** The board (`lambdaria_tasks`) has one row per task. C6 content rows have titles starting with `[Conteúdo] C6`: one row per island (`[Conteúdo] C6 Tasks X–Y: island N <island-id>`), one per core batch (`[Conteúdo] C6 Task <n>: core <island> <NN–NN>`) and one each for Tasks 2 and 72; the Conteúdo bot runs the active tracks in parallel, one subagent per track. Code rows (`C6 Task 1: C# runner`, `C6 Task 71: C# highlighter`) have `owner = Dev`.

## Choices made where the spec is silent

Each choice is the simplest one and easy to undo. Each one is recorded in ADR 034's C# section or in the content docs, where it applies.

1. **Every C# master and boss id starts with `csharp-`.** No `csharp-` id exists yet, and the prefix avoids clashes with the plain names and with other tracks.
2. **8 islands with 31 masters, 5 chapters each (4 + extra), one per curriculum topic of spec 7.2, in its order.** Spec 7.2's own C# islands (.NET, LINQ, async/await, ASP.NET) are covered inside them, as "How the C# topics map" explains. `csharp-errors` has 3 masters, as in C1–C5.
3. **Every C# island id starts with `csharp-`** (`csharp-fundamentals`, `csharp-types-and-memory`, `csharp-collections-and-linq`, `csharp-errors`, `csharp-async`, `csharp-aspnet-core`, `csharp-testing-and-tooling`, `csharp-runtime`). `check content` requires island ids equal to their folder name and unique across the whole tree, and `fundamentals`, `errors`, `concurrency` and `backend` are already Rust island ids. Island refs are `csharp/csharp-<name>`. The `topic` column keeps the plain core topic ids. The client's island palettes are keyed by the bare island id (`crates/client/src/ui/pixel.rs`, `crates/client/src/render/boss.rs`); no C# island id matches an entry there, so each gets a fallback hue picked from its id. Keying palettes by track would be a small client change, done only if the Designer asks.
4. **Each boss has 8 attacks and 4 phase 2 items**, as in C1–C5. One boss per island.
5. **Staging shows the C# tab with empty islands while C6 runs**, as C1–C5 did. Staging is pre-launch and allowlisted.
6. **Core variants come after the track.** The track is the C# player's main path, and core batches collide with the other tracks' core batches on the same files; doing the track first keeps the content fronts apart for longer.
7. **PT code uses Portuguese identifiers in ASCII, with C#'s casing conventions.** The C0 rule; PascalCase and the `I` prefix are C# conventions every reader will meet, so a PT public method is `CalcularTotal`, never `calcularTotal`.
8. **The SDK and the packages are pinned by .NET's own files.** `global.json` with `rollForward: disable` pins the SDK; central package management plus a committed lock file pins every package's bytes; a reader reproduces the setup with the same files and a stock SDK. No extra tool (no version manager, no vendored packages).
9. **Packages come from one pin table (`Directory.Packages.props` with `pins.csproj`, `packages.lock.json` and `pins.toml`), and each example may reference only its own pins through versionless `#:package` directives.** An example lists pin names only. Adding a package is a Dev PR.
10. **No printed timings, no benchmark runs.** Performance examples print deterministic facts (allocation counts if stable, GC collection counts after forced collections, operation counts, generations). BenchmarkDotNet, `dotnet-counters` and `dotnet-trace` output is shown as `text`. Anything else that varies goes into the varies list with a reason.
11. **The C# runner is a dated section of ADR 034, not a new ADR.** ADR 034 already says the next tracks add a file under `run/`; a section keeps all runner rules in one place.
12. **Project and package operations are taught, not run.** `dotnet new`, `dotnet add package`, `dotnet publish` and `dotnet ef` commands and project files are shown without outputs. Running them per example would need the network and change with every release.
13. **The Atlas has no C# material to convert.** The Atlas RPG (`~/Desktop/Projetos/Pessoal/Atlas`) has no C# master or region; it only names C# in passing. The C# track writes new, original masters; Tasks 18, 29 and 38 link the Java track as a cross-track contrast.
14. **Merge order: the quiz PR first, then the public PR**, as in C1–C5.
15. **Conteúdo merges its own PR pairs** after QA Conteúdo approves both heads; the Dev merges Tasks 1 and 71 after their reviewers approve.
16. **Lessons cite the .NET docs by page title, the C# specification by section, and packages by id**, without quotes and without version-bound links.
17. **"See it in" never points at a Lambdaria file as C#.** Lambdaria has no C# code. Where a Rust file of Lambdaria shows the same idea, the task names it as a comparison, by path (every `crates/` path named as a comparison exists on `main` as of 2026-12-24); otherwise the task says "no Lambdaria link".
18. **No island map work.** C# islands use the generic island and arena of M4 Task 17, in the C# biome (crystals, spec 6.1). An own C# island map would be a Designer and Dev task added later only if the owner asks.
19. **One file per example.** File-based apps make one `.cs` file a complete program; test-mode examples keep the code under test in the same `Tests.cs` file; multi-project layouts are shown, not run.
20. **Normalization is applied to both sides** (actual and recorded output) for paths, build chatter and durations, so a lesson can paste the real captured text and a reader sees what their terminal shows, except for the normalized tokens a note explains once.
21. **Formatting is enforced on every C# block, and "no warnings" on every run and test example outside island 1.** Unformatted C# is not idiomatic C#, and the check runs once over the set; a warning left in a lesson teaches readers to ignore warnings.
22. **Compiler and SDK messages are in English in PT lessons too.** Localized SDK messages exist, but most servers, CI logs and search results use English; the PT idea text explains each message. One output per example also keeps PT and EN outputs comparable.
23. **The runner's integration tests use the prefix `csharp_`.** Cargo's test filters match substrings; `csharp_` is not part of any existing test name, so `--ignored csharp_` and `--skip csharp_` stay exact.
24. **Lessons write the `csharp` info string**, not `cs`. Both map to `Track::CSharp`; one spelling keeps greps and the highlighter tests simple.
25. **One island per PR (owner, 2026-12-13).** Tasks 3–41 keep one number per master and per boss as a checklist, but each island is one board row, one task and one PR pair, quiz first. A PR over about 35k words per language is split by the Tech Lead before delegation, with the boss always in the island's last pair. Core variants stay in batches of 3–5 masters (Tasks 42–70 and 73–74).

## Decisions

Decided by the Tech Lead on 2026-12-14, under the owner's delegation of tracks C2–C10. None of them adds spending.

1. **Backend: ASP.NET Core minimal APIs, `System.Text.Json`, the built-in DI and configuration, EF Core with the Npgsql provider, and Dapper over Npgsql.** Minimal APIs are the current default for new HTTP services in .NET and fit one-file examples; controllers are named as the older style. EF Core is the ORM most .NET teams use, so the N+1 and tracking lessons are real; Dapper shows hand-written SQL with parameters, which a backend developer must also read. PostgreSQL through Npgsql (PostgreSQL License), the de facto .NET driver. SignalR stays an idea; the real-time core chapter uses ASP.NET Core WebSockets.
2. **Toolchain: .NET 11 (SDK 11.0.101, runtime 11.0.1, C# 15), newest 11.0 patch on the day Task 1 starts (checked on the official release index on 2026-12-14).** .NET 11 shipped in November 2026. It is a standard-term release, but with the 24-month STS support policy it is supported until November 2028, the same month as .NET 10 LTS, so choosing the newer line costs no support time. It lets lessons show C# 15 (union types, closed hierarchies, collection expression arguments, labeled `break` and `continue`), .NET 11's runtime-async and LINQ joins, and file-based apps with `dotnet run -e`, next to the recent features (`System.Threading.Lock`, `params` collections, the `field` keyword, extension members, `LeftJoin`). Moving to .NET 12 in November 2027 is one chore PR.
3. **Examples are file-based apps (`dotnet run <file>.cs`).** It is the SDK's own way to run one C# file since .NET 10, needs no project file in the lesson, and makes the shown command the run command. Projects are taught where they matter (Tasks 6 and 32).
4. **Testing: xUnit v3 with its built-in assertions, hand-written fakes, `FakeTimeProvider` and `TestServer`; no assertion or mocking library.** xUnit is the most used test framework in open-source .NET and in ASP.NET Core's own docs; v3 test projects are self-running executables, which fits file-based apps. FluentAssertions moved to a commercial license in 2025, so it is rejected; Moq and NSubstitute are not needed when fakes sit behind small interfaces, which is the lesson.
5. **Concurrency: `async`/`await`, `CancellationToken`, `TimeProvider`, `lock` on `System.Threading.Lock`, `Interlocked`, the concurrent collections and `System.Threading.Channels`.** All are in the shared framework, so no pin is needed beyond `fake-time` for tests.
6. **One locked restore for all examples, then offline builds.** One pin table and one lock file keep restores out of every example's run, and the lock's content hashes pin every package's bytes; the per-example `#:package` check keeps `deps` honest.
7. **Licenses: only permissive.** Direct pins are MIT (Microsoft packages), Apache-2.0 (Dapper, xUnit) and the PostgreSQL License (Npgsql and its EF Core provider); the .NET SDK is MIT; every transitive package in the lock is MIT, BSD, Apache-2.0 or the PostgreSQL License. MediatR and AutoMapper (commercial licenses since 2025) are not used and not needed. Nothing is shipped: the packages exist only to produce outputs in CI.
8. **Runtime island: GC counters, generations and allocation counts as deterministic facts only.** No pause times, no benchmark numbers, no `Stopwatch` readings in outputs; tool outputs are shown as `text`. This keeps the "real outputs" rule without varies-list entries.
9. **CI image pinned to `ubuntu-24.04`.** Culture formatting depends on the image's ICU; pinning the image (as the shell job does) keeps `pt-BR` outputs stable, and moving the image is a Dev chore PR that reruns the examples.
10. **The C# highlighter (Task 71) is in C6 and waits for C1 Task 68**, so Rust settles the tokenizer table shape once and C# reuses it. Its size cost is checked against the ADR 037 ceiling (1 MB gzip), which the owner already set; no new budget decision is needed.
11. **Cost: US$ 0.** The `csharp-examples` job runs on free standard runners of the public repository, downloads are free, and the CI path filter keeps it off other tracks' PRs.

## Open risks (the Tech Lead tracks them)

1. **Build time.** MSBuild per file-based app is the slowest step of any runner so far. Task 1 measures before building the rest and has a fallback (a batch compile driver, as the Kotlin runner does); the budget in "Done when" is a merge gate, not a hope.
2. **Test mode through `dotnet run`.** xUnit v3 in a file-based app is expected to work, but Task 1 starts with a spike; the fallback (`dotnet test` over a generated one-file project) is defined above.
3. **Unhandled-exception output.** The exit code and the exact text of an unhandled exception on Linux (and any runtime frames that vary) are confirmed on the pinned runtime in Task 1; lessons copy only what the runner matches.
4. **ICU drift.** A `pt-BR` output can change only with the CI image; the image is pinned and a move is a chore PR.
5. **Java look-alike variants.** The most likely review failure in the core batches; Review Focus 6 is the rule, and the first batch (Task 42) is reviewed by the Tech Lead before the next starts.

---

**ADRs changed in C6:** 034 gains the section "C# (C6 Task 1)". No new ADR.

**Owner actions:** none. No new accounts, secrets or spending. The `csharp-examples` job runs on free GitHub-hosted runners in the public repository; the .NET SDK and NuGet packages are free downloads; the PostgreSQL service in CI is free; and the Conteúdo bot uses the existing GitHub access to both repositories. Opening C6 as a sixth parallel track, instead of waiting for a slot, would be the owner's decision.
