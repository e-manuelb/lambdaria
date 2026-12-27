# C4 · JavaScript/TypeScript Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot and content tasks to the Conteúdo bot (the content author). The QA Lambdaria bot validates the code tasks (Task 1 and Task 35). The **QA Conteúdo** bot validates every content task (Task 2 onward, except Task 35, including the close). Only Task 35 (the JS/TS highlighter in the IDE) is visual, so the Designer bot reviews only that one.

> **Status:** Approved by the Tech Lead on 2026-12-13. The owner delegated tracks C2–C9 to the Tech Lead (2026-12-13).

**Goal:** the JavaScript/TypeScript track is playable on staging, in PT and EN. It has 8 islands (spec 7.2's minimum curriculum) with 31 masters and one boss per island. Island 1 teaches plain modern JavaScript; from island 2 on, the code is strict TypeScript. Every shown output comes from really running the code on a pinned Node.js 26 LTS, and every TypeScript example is also type-checked by a pinned `tsc`. The core masters with Java code also get their JS/TS variants: code blocks, language-bound chapters and the quiz questions that show code. A player on the JS/TS track sees JavaScript or TypeScript everywhere it exists, with syntax colors in the IDE.

**Architecture:**
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` gains a runner behind the ADR 034 `Runner` trait: `crates/content/src/run/js_ts.rs` (`JsTsRunner`; the file name uses `_` because a Rust module name cannot hold `-`). It runs a pinned Node.js 26 LTS release, runs `.ts` files with Node's built-in type stripping (no transpile step), type-checks every TypeScript example with a pinned `tsc --noEmit`, and installs pinned npm libraries from a committed `package-lock.json` whose `integrity` fields are the checksums (Task 1). The Java, Rust, Kotlin and Python runners do not change.
  - **Nothing else in the format changes.** The track variants of core files, chapters, questions, traps and incidents already exist (ADR 035, C1 Tasks 3 and 4) and accept any language track, so `track = "js-ts"` works today. `lesson.rs` (`track_for_lang`) already maps the `javascript`, `js`, `typescript` and `ts` info strings to `Track::JsTs`, so one runner serves both languages. C4 has no equivalent of C1 Tasks 3 and 4.
- **`server`:** no change. The study session, reviews and boss draws already pick the variant for the player's track (ADR 035). `Track::JsTs` and its id `js-ts` already exist in `crates/shared/src/content.rs` and `crates/shared/src/account.rs`.
- **`client`:** one small visual change, Task 35: a JavaScript/TypeScript tokenizer in `crates/client/src/ui/ide/highlight.rs`. Today the IDE colors `java`, `kotlin`, `sql`, `bash`, `yaml`, `json` and `log`, and shows any other language as plain text. JS/TS code is readable without it, so Task 35 never blocks content. The dock and world map already have JS/TS colors (`crates/client/src/ui/dock.rs`, `crates/client/src/render/worldmap.rs`).
- **`content/js-ts/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/js-ts/` plus `bosses/js-*` (private):** the track, in the same format as `content/rust/` and `content/java/`.
- **No new service and no cost.** The JS/TS examples run in a new job, `js-ts-examples`, of the existing `content` workflow, in the public repository, where GitHub-hosted standard runners are free. The `pg` examples use the same free PostgreSQL service container as `rust-examples`.

**Note on `tools/`.** The project rule for new tracks says the runner goes "in `tools/`". On `main`, the Java and Rust runners live in `crates/content/src/run/` (`java.rs`, `rust.rs`, ADR 034), and the Kotlin (C2 Task 1) and Python (C3 Task 1) runners go into the same folder. `tools/` holds only the Atlas export, the glossary script, a dev chat bot and the world-map bake. ADR 034 says "the next tracks add a file under `run/` and one line in `runners()`". Task 1 follows ADR 034 and the real code: the JS/TS runner is `crates/content/src/run/js_ts.rs` plus one line in `run::runners()`. Spec 7.1 still says "the content tools (`tools/`)"; that line predates ADR 034, and this plan does not change the spec. The same note is in the C2 and C3 plans.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 6.1 (JS/TS: yellow sand and a lighthouse; no official logos or mascots);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, prerequisites from another track, guests on the first island);
- 7.1 (code variants per track, neutral and language-bound chapters, tags, real outputs);
- 7.2 (JavaScript · TypeScript row: "new", own islands "event loop, Node, types, frameworks"; minimum curriculum; at least one boss);
- 7.3 (two repositories, CI rules, length limits, translation, the content pipeline writes the content, answers never reach the client);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three);
- 12.4 and ADR 037 (the client `.wasm` ceiling, for Task 35);
- 12.5 (the budget: US$ 5–10 a month);
- 13 (C1–C9 order: Rust, Kotlin, Python, **JS/TS**, ...).

ADRs 003, 004, 013, 014, 015, 017, 029, 031, 033, 034, 035, 037 and 040.

**Roadmap:** row 7 of `docs/superpowers/plans/2026-12-03-roadmap.md` ("C1…C9 · One track per plan: Rust, Kotlin, Python, JS/TS, ..."; "C2…C9: to write, one at a time"). This is the C4 plan named `c4-track-js-ts.md`, as row 7 asks. See "Committing this plan" at the end for the row 7 update.

**Owner decisions this plan applies:**
- **From C1 (2026-12-07), unchanged:**
  - content tasks go to the Conteúdo bot, and code and tooling tasks go to the Dev;
  - PT and EN are written together, in the same PR;
  - every output shown comes from really running the code;
  - the content is original: nothing copied from books, courses, MDN, the Node.js docs or the TypeScript Handbook;
  - track order: Rust, Kotlin, Python, then **JS/TS**, Go, C#, C/C++, PHP and Swift (Swift moved to after v1, 2026-12-14);
  - bosses use the generic figure (M3, open question 6), so no Designer work for bosses.
- **New (2026-12-13):**
  - **Content tracks run in parallel.** Five tracks are active at once: C1 Rust, C2 Kotlin, C3 Python, **C4 JS/TS** and C5 Go (the owner opened C4 and C5 on 2026-12-13). C4's skeleton may go before its runner, and its islands start as soon as Task 1 (the runner) is on `main` (see "Order and parallel work").
  - **One island per PR.** Each island is one task: all its masters and its boss in one PR pair (quiz PR first, then the public PR). This replaces C1's "one master per task and per PR" for C4. The per-master specs stay as a checklist inside the island task.
  - **QA Conteúdo validates every content PR** (both halves of each pair). QA Lambdaria keeps validating code (Tasks 1 and 35 here).
  - **Tracks C2–C9 are the Tech Lead's to decide.** Curriculum, versions, tools and runner choices in this plan are final; no owner review is pending. New spending, another parallel track beyond the five active ones and anything in C1 stay with the owner.
- **Autonomy (2026-12-03), unchanged:** the author bot merges after the right QA approves the current heads and CI is green.
- **Lean review (2026-12-07), unchanged:** a small client-only fix may merge on green CI without QA; it still goes to the Designer if it changes the look (applies to Task 35 only if it fits).

## Global Constraints

- **Carried over from M0–M4, C0, C1, C2 and C3:**
  - English in the repository, except translations (`pt.md`, `pt.toml`, the PT island and track files);
  - teaching comments `// Book ch. N (topic): ...` in the Rust code of `crates/` (Tasks 1 and 35 are Rust code: the Rust Book applies there, not the JS/TS docs);
  - no hardcoded visible text;
  - no secrets or personal data;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments, and no "Generated with…" lines or session links.
- **Licenses (spec 12.6):** lessons in `content/js-ts/` are CC BY-SA 4.0 (the existing `content/LICENSE`). Code in `crates/` is MIT OR Apache-2.0. Libraries in the JS/TS pin table are examples-only tools, never Lambdaria dependencies and never shipped; every direct pin is MIT or Apache-2.0, and the lock accepts only permissive licenses (choice 9).
- **The split between the repositories is absolute (ADR 004, spec 7.3).**
  - No question, option, answer, bug line, `why`, hint, trap code, incident log or boss attack goes into `content/`, into the client, or into this plan.
  - This plan names traps and incidents by **topic only**.
  - Test fixtures stay synthetic.
- **Done means, for the code tasks (Tasks 1 and 35):**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci` pass;
  - `content.yml` passes with every job green (`java-examples`, `rust-examples`, `kotlin-examples` and `python-examples` once merged, and `js-ts-examples`);
  - every PR states the `.wasm` size (ADR 037). Task 1 changes no client code, so the size is unchanged; Task 35 states its growth.
- **Done means, for content tasks:**
  - `ci` passes (`lambdaria-content check content`);
  - `content.yml` passes (real outputs, PT and EN, the jobs the path filter selects);
  - the quiz `check` passes (cross references, full lengths, gaps), run against the public branch.
- **No baseline growth.** New content adds no entry to `checks/gaps-baseline.toml` or `checks/length-baseline.toml`, for JS/TS or any other track. A finding is fixed in the text, by teaching the term or declaring a prerequisite (ADR 017).
- **Atlas sizes.** A chapter is at most 550 words and the extra at most 800, lesson and questions counted together. A note is at most 30 words. Every limit holds in PT and in EN.
- **Code in lessons:**
  - **The Node.js release pinned in Task 1** (26 LTS, exact patch in the pin file), the TypeScript compiler pinned in Task 1, and only libraries from Task 1's pin table.
  - **Two languages, one track (decision 2).**
    - **Island 1** (`js-fundamentals`) is plain modern JavaScript: ES modules, `.js` files, info string `javascript`. No type annotations.
    - **From island 2 on**, examples are **strict TypeScript**: `.ts` files, info string `typescript`, run by Node with type stripping and type-checked by `tsc` (Task 1). A plain `javascript` block is still allowed later when the lesson's point is runtime JavaScript itself (for example, what the type stripper leaves behind).
    - **Only erasable TypeScript runs.** Node's type stripping removes annotations and does not transform code, so `enum`, `namespace` with values, parameter properties and other syntax that needs code generation cannot run. The runner's `tsconfig.json` sets `erasableSyntaxOnly`, so `tsc` reports them; lessons show them only in type-check-mode examples, to explain what TypeScript adds beyond types (`js-typescript-basics`).
    - **Lessons point out the boundary.** Every TypeScript master says, where it matters, which lines are only types (erased before running) and which are runtime JavaScript. A note on the first `.ts` example of each master is the usual place.
  - **Each language has its own copy** (C0 decision 1).
    - PT code uses Portuguese identifiers, strings and comments, in ASCII (no accents). JavaScript allows non-ASCII identifiers, but ASCII keeps file names, imports and stack traces portable.
    - EN code uses English ones.
    - Both copies have the same line count, line for line.
    - Each output is produced by running its own copy.
  - **File names.** Lowercase kebab-case with the language's extension (`preco-total.js`, `price-total.ts`); test files end in `.test.ts` (`preco.test.ts`, `price.test.ts`). Never the name of a Node built-in module or a pinned package unless shadowing is the lesson's point. PT and EN names differ like the Rust stems do.
  - **One file per example.** A runnable example is one module. The runner writes the example folder's `package.json` (`"type": "module"`) and `tsconfig.json` (Task 1); lessons show both once, in `js-first-program` and `js-typescript-basics`, as `json` blocks without an output. Multi-file packages are shown as a `text` tree and code blocks without an output; runnable examples about modules use `node:` built-ins, `import.meta` and dynamic `import()` of built-ins or pins.
  - **Deterministic programs only:**
    - `Map`, `Set` and object keys keep a defined order (insertion order, with integer-like keys first in plain objects), so printing them is fine, and that rule is itself taught in island 3;
    - **no `Math.random()`** in printed output (JavaScript has no seeded generator); a lesson that needs randomness writes a tiny seeded generator, as `tools/atlas/leak-check.mjs` does;
    - no `Date.now()`, `new Date()` without an argument, `performance.now()` or `process.hrtime` in printed output; the runner sets `TZ=UTC`, and examples that format dates or numbers pass an explicit locale (`'pt-BR'`, `'en-US'`) to `Intl`;
    - event-loop order is printed only where the language fixes it (microtasks before the next task, `process.nextTick` before promise jobs, `setImmediate` before timers inside an I/O callback). **`setTimeout(…, 0)` vs `setImmediate` from the main module is not fixed** and is never printed as if it were; it is a taught trap, not an output;
    - no worker thread interleaving in the output: workers send results by message, and the main thread prints them in a fixed order;
    - a wall-clock timeout in an example has a margin of at least 20 times (for example `AbortSignal.timeout(50)` around a 2 s wait), so its outcome never depends on machine speed; tests use `mock.timers` from `node:test` instead;
    - no network beyond the loopback interface (servers listen on port `0` of `127.0.0.1` and are closed by the example) and the local PostgreSQL service;
    - no files outside the run's working directory.
  - An output that truly cannot be the same on every machine goes into `crates/content/data/run-examples-varies.toml` with `track = "js-ts"` and its reason, as ADR 017 allows. QA Conteúdo rejects any other entry.
  - **Servers are exercised in the example's own process.** Fastify examples use `app.inject()` and open no port; `node:http` and `ws` examples listen on port `0` of `127.0.0.1`, call themselves and close, so they end on their own.
  - **Programs that fail on purpose are shown on purpose.** An uncaught error, a `SyntaxError` or a `tsc` diagnostic is the real output of the pinned Node or compiler (Task 1's run and type-check modes).
  - **Package managers and bundlers are never run by examples.** `npm`, `npx` for installs, `tsc` builds that emit, and bundlers are shown as `bash` blocks without an output, and `package.json` or `tsconfig.json` files as `json` blocks without an output, as C2 does for Gradle and C3 for uv. What they do is taught in the idea file.
  - **Browser and DOM code is never run.** The runner is Node only. DOM concepts appear only where needed, in conceptual chapters with no executed examples (DOM snippets are `javascript` blocks without an `output`, which the runner skips only when the block carries no `output` and no `command`; Task 1 makes sure such blocks are not collected). The Web APIs Node shares with browsers (`fetch`, `URL`, `AbortController`, `EventTarget`, `structuredClone`, web streams, `WebSocket`) do run.
- **Ids.**
  - Master, technique, island and boss ids are English kebab-case and unique across the whole tree (both repositories). `check content` requires an island id equal to its folder name and unique across all tracks (`docs/content-format.md`).
  - **The track id is `js-ts`** (`Track::JsTs` in `crates/shared/src/content.rs`), so the track folder is `content/js-ts/` and island refs are `js-ts/js-<name>`.
  - **Every JS/TS island id starts with `js-`** (`js-fundamentals`, `js-errors`, ...), because plain ids such as `fundamentals`, `errors`, `concurrency`, `backend` and `tooling` are already Rust island ids (choice 3).
  - **Every JS/TS master and boss id starts with `js-`.**
  - **Taken plain names** a JS/TS master must not use: `testing`, `advanced-testing`, `concurrency`, `exceptions`, `collections-and-generics`, `lambdas-and-streams`, `object-orientation`, `types-and-memory`, `algo-collections`, `algo-concurrent`, `algo-recursion`, `algo-hash`, `migrations`, `real-time`, `http-rest`, `cors-csp` and `event-driven-architecture`.
  - **No taken `js-` id.** Nothing in `content/` or `lambdaria-quiz/` (masters, islands, bosses) starts with `js-` on `main` today (checked 2026-12-13: 166 public ids, 21 bosses). C2 and C3 use `kotlin-` and `python-`, so no planned id clashes either.
  - **Taken technique ids** close to JS/TS topics: `async-completable-future`, `await-condition`, `await-in-while`, `blocking-retry`, `bounded-cache`, `bounded-queue`, `cancel-on-timeout`, `idempotency-key`, `injectable-clock`, `lazy-stream`, `lru-cache`, `newtype-for-look-alike-values`, `nullable-boundary`, `parameterized-log`, `pool-wait-timeout`, `retry-transient-only`, `sql-bind` and `typed-json-prefix`, plus C2's and C3's planned ones. JS/TS technique ids are chosen in each island task; `check content` rejects a duplicate, and the author picks a distinct id (technique ids do not need the prefix, as in C1–C3).
  - Ids are never renamed once merged (ADR 029).
- **Tags.** Every question of a JS/TS track master is tagged `js-ts` and has `lang = "javascript"` or `lang = "typescript"` when it shows code.
- **Two repositories per content task.**
  - One PR in each, linked in both bodies. For an island task, the pair holds the whole island: one commit per master and one for the boss, in `NN` order, so QA Conteúdo can review master by master.
  - **QA Conteúdo** validates both halves. Its verdict names both head SHAs.
  - **Merge order:** the **quiz PR first**, then the public PR right away, after QA Conteúdo approves both current heads and every CI is green.
    - Since M3, every public merge deploys to staging and imports `content/` together with quiz `main` (`docs/deploy.md`, "The import step").
    - A public half merged before its quiz half fails that import, and the deploy stops.
  - While the public PR is open, the quiz PR's CI runs through `workflow_dispatch` with `lambdaria_ref` set to the public branch.
  - After both merges, re-run the quiz `check` on `main`.
  - The Tech Lead checks `deploy-staging` for the public merge commit.
- **Merges** follow the owner's autonomy rule.
  - The Dev merges Tasks 1 and 35 after QA Lambdaria (and, for Task 35, the Designer) approve the current head.
  - Conteúdo merges each content pair after QA Conteúdo approves both current heads.
  - A merged SHA must equal the approved head; a push after the approval needs a new verdict.
- **Dependencies (spec 16).**
  - Each new dependency of a crate in `crates/` is justified in its PR. Task 1 needs none beyond what `crates/content` has, unless the Dev justifies one.
  - The libraries in Task 1's pin table are not dependencies of Lambdaria. They exist only for the lesson examples, like the Rust examples' crates.
- **The docs are cited, not copied.** Lessons cite pages by title, without quotes from the page and without version-bound links: "see the Node.js docs, \"Test runner\"", "see MDN, \"Using promises\"", "see the TypeScript Handbook, \"Narrowing\"" (PT: "veja a documentação do Node.js, \"Test runner\""; "veja a MDN, ..."; "veja o TypeScript Handbook, ..."). ECMAScript proposals and the spec are cited by name ("ECMAScript, Explicit Resource Management"). Fastify, node-postgres, ws, Zod, ESLint, typescript-eslint, Prettier and V8 blog posts are cited by their own page titles the same way.

## Review Focus

1. **Answer leakage.** `check content` rejects assessment keys. QA Conteúdo greps every content PR's public diff for the quiz PR's `why` and `hint` strings. Nothing assessing appears in `content/`.
2. **Real outputs.** Every `output` block in `content/js-ts/**`, and every `javascript`/`typescript` block of the core, is matched by `run-examples` on the pinned Node, and every TypeScript example passes the pinned `tsc` (or, in type-check mode, prints exactly its recorded diagnostics). QA Conteúdo reruns one master locally from a clean checkout. Stack traces in outputs stay short: an example throws near the top of its own file, not deep inside a library.
3. **Fairness.**
   - The gap checks pass with no new baseline entry, in the `js-ts` pass of `check-quiz` too (ADR 035 runs it once per track).
   - Every boss's right techniques are taught by its required masters (`check-quiz`).
   - Prerequisites from the core are declared where a chapter builds on them.
4. **PT/EN parity.** Same chapters, files, slots, line counts, note lines, question ids, option counts and answers. QA Conteúdo reviews the 10-question `pair` sample of each master in the island PR for meaning and difficulty.
5. **Originality.**
   - QA Conteúdo spot-checks 3 paragraphs per master with a web search for exact phrases, and rejects any copied passage.
   - Code examples are written for the lesson, not copied from MDN, nodejs.org, the TypeScript Handbook, the Fastify docs or library READMEs.
   - The Atlas has no JavaScript or TypeScript master to convert (choice 13).
6. **Not a transliteration.** A JS/TS example or variant is idiomatic modern code (`const` by default, arrow functions where they fit, destructuring, `async`/`await`, array methods, `Map`/`Set`, discriminated unions and inference in TypeScript), not Java with JavaScript syntax: no getter/setter pairs where a property fits, no classes where a function or an object literal fits, no `interface IFoo` naming, no explicit types where inference says the same. QA Conteúdo rejects a block that a reviewer could turn back into the Java original line by line, unless the lesson's point is the comparison itself.
7. **Types where they teach.** From island 2 on, examples are strict TypeScript, with annotations on exported functions and inference elsewhere; `any` appears only where a lesson is about `any`. Island 1 stays plain JavaScript, where types are not taught yet.
8. **Track variants of the core.**
   - A Java, a Rust, a Kotlin and a Python player see exactly what they saw before.
   - A JS/TS player sees the JS/TS variant where it exists, and the original with the existing notice where it does not.
   - Progress, review and question ids are unchanged.

## Curriculum

Eight islands, one per topic of spec 7.2's minimum curriculum, in its order.
- Each master has 5 chapters: 4 required plus 1 extra. A master may have 4 (3 + extra) when the topic is small.
- Each master teaches 3 techniques. The table under each boss lists their **names**; the ids are chosen in the island task.
- `topic` in each master's `meta.toml` is the island's curriculum topic (the plain core topic ids, unchanged).

| Order | Island id | EN name | PT name | `topic` | Masters | Boss |
|---|---|---|---|---|---|---|
| 1 | `js-fundamentals` | JavaScript Fundamentals | Fundamentos de JavaScript | `fundamentals` | 4 | `js-loose-equality` |
| 2 | `js-typescript` | TypeScript, Types & Memory | TypeScript, Tipos e Memória | `types-memory` | 4 | `js-any-escape` |
| 3 | `js-collections` | Collections, Iteration & Generics | Coleções, Iteração e Genéricos | `collections-generics` | 4 | `js-mutating-sort` |
| 4 | `js-errors` | Errors & Rejections | Erros e Rejeições | `errors` | 3 | `js-unhandled-rejection` |
| 5 | `js-event-loop` | Event Loop, Promises & Workers | Event Loop, Promises e Workers | `concurrency` | 4 | `js-starved-loop` |
| 6 | `js-backend` | Backend: Node, Fastify & PostgreSQL | Backend: Node, Fastify e PostgreSQL | `backend` | 4 | `js-dangling-connection` |
| 7 | `js-tooling` | npm, Testing & Tooling | npm, Testes e Ferramentas | `testing-tooling` | 4 | `js-floating-promise` |
| 8 | `js-runtime` | V8, Runtime & Performance | V8, Runtime e Desempenho | `runtime-performance` | 4 | `js-shape-shifter` |

**How spec 7.2's own islands for this track fit.** Spec 7.2 lists "event loop, Node, types, frameworks" for JS/TS. With 8 islands and 8 required topics, they are placed, not added:
- **Types** are island 2, `js-typescript`: TypeScript enters there, together with JavaScript's memory model (values vs references, copies, freezing, the heap), because "types and memory model" is that island's topic. Generics and utility types close island 3, the same shape as C1's "Collections, Generics & Traits".
- **Event loop** is island 5, `js-event-loop`: JavaScript's concurrency model is the event loop, so the island is named after it. Promises, `async`/`await`, cancellation with `AbortSignal`, worker threads and streams complete it.
- **Node** runs through the whole track (it is the runtime of every example) and is the subject of island 6's first master (`node:http`) and of island 8 (V8, libuv, memory).
- **Frameworks** are island 6, with **Fastify** as the main framework (decision 4), `pg` for PostgreSQL and `ws` for WebSockets.
- **Errors** gets its own island of 3 masters, as in C1–C3. JavaScript's special case, rejected promises, is its second master, so island 5 can rely on it.
- **The browser** is not a runner target. Its event loop, rendering and the DOM are one conceptual master in island 8 (`js-browser-and-web-apis`), which runs only the Web APIs that Node shares.

The PT names are proposals. Conteúdo adds them to `content/GLOSSARY.md` in Task 2 and may refine them there.

### 1 · `js-fundamentals` (always open; guests can play it; plain JavaScript)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `js-first-program` | From `node` to a running module | `node file.js`, `console.log` and `console.error`, `const` and `let`, template literals, ES modules (`import`, `export`, `"type": "module"`), reading an uncaught error and a `SyntaxError`, exit codes. |
| 02 | `js-values-and-control-flow` | Values and control flow | Primitive types, `number` as a 64-bit float, `0.1 + 0.2`, safe integers and `BigInt`, strings and UTF-16, `null` vs `undefined`, `==` vs `===`, truthiness, `??` and `?.`, `switch`, `for…of` vs `for…in`. |
| 03 | `js-functions-and-closures` | Functions and closures | Declarations, expressions and arrows, default and rest parameters, spread, closures, `this` in functions vs arrows, higher-order functions, hoisting and the temporal dead zone. |
| 04 | `js-objects-and-classes` | Objects, prototypes and classes | Object literals and shorthand, destructuring, the prototype chain, classes with `#private` fields and `static`, getters, `JSON.stringify` and `JSON.parse`, named vs default exports. |

**Boss `js-loose-equality`, "The Loose Equality".** Techniques in play:
- Read the first line of the stack first;
- `const` by default, `let` when it must change;
- Templates instead of concatenation;
- `===` unless you mean coercion;
- `??` for "missing", not `||`;
- Integers past 2^53 need `BigInt`;
- `for…of` for values, never `for…in` on arrays;
- Arrows keep the outer `this`;
- Closures capture variables, not values;
- `#private` instead of an underscore;
- Named exports for discoverable APIs;
- `JSON.parse` returns data, not your class.

### 2 · `js-typescript`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `js-typescript-basics` | TypeScript on Node | Running `.ts` with type stripping, `tsc --noEmit` and `strict`, annotations vs inference, `any` vs `unknown`, what is erased and what runs, `erasableSyntaxOnly` (why `enum` and `namespace` need a compile step), `import type`. |
| 02 | `js-unions-and-narrowing` | Unions and narrowing | Union and literal types, `strictNullChecks`, narrowing with `typeof`, `in`, `instanceof` and equality, discriminated unions, exhaustive `switch` with `never`, user-defined type guards, why `as` can lie. |
| 03 | `js-values-references-and-memory` | Values, references and memory | Primitives vs references, shallow copies (spread, `Object.assign`) vs `structuredClone`, `Object.freeze` vs `readonly` and `as const`, reachability and garbage collection as an idea, `WeakMap` for attached data. |
| 04 | `js-runtime-validation` | Types vanish at run time | `JSON.parse` and external input as `unknown`, validating with Zod, inferring a type from a schema, `satisfies`, branded types for ids, the boundary where data becomes typed. |

**Boss `js-any-escape`, "The Any Escape".** Techniques in play:
- `strict` on from the first file;
- `unknown` instead of `any` at the edge;
- Annotate exports, infer the rest;
- `import type` for type-only imports;
- No `enum`: a union of literals or an `as const` object;
- A discriminant field for each variant;
- `never` makes the `switch` exhaustive;
- Narrow, do not assert;
- Spread copies one level only;
- `readonly` is a compile-time promise, `freeze` a run-time one;
- Validate once at the boundary;
- Brand ids that must not mix.

### 3 · `js-collections`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `js-arrays-and-iteration` | Arrays and iteration | `map`, `filter`, `reduce`, `find`, `some`/`every`, mutating vs copying methods (`sort` vs `toSorted`, `splice` vs `toSpliced`), the default `sort` compares strings, the iteration protocol, generators. |
| 02 | `js-maps-sets-and-objects` | Maps, sets and objects as records | `Map` vs plain objects as dictionaries, key equality (SameValueZero), insertion order and integer-like keys, `Set` and its ES2025 methods, `Object.groupBy` and `Map.groupBy`, `Object.entries`/`fromEntries`, `Record<K, V>`. |
| 03 | `js-generics` | Generics | Generic functions and types, constraints with `extends`, `keyof` and indexed access types, generic classes, inference of type arguments, variance and why `readonly T[]` matters. |
| 04 | `js-utility-and-mapped-types` | Utility, mapped and conditional types | `Partial`, `Required`, `Pick`, `Omit`, `Readonly`, `ReturnType`, mapped types with `as`, conditional types and `infer`, template literal types, keeping types readable. |

**Boss `js-mutating-sort`, "The Mutating Sort".** Techniques in play:
- A comparator for every numeric `sort`;
- `toSorted` when the caller keeps the array;
- `reduce` only for a real accumulation;
- `find` may return `undefined`;
- Generators for lazy sequences;
- `Map` for dynamic keys;
- Object keys are always strings;
- `Set` for membership, not `includes` in a loop;
- `groupBy` instead of a manual bucket loop;
- Constrain a generic by what it uses;
- `keyof` keeps property names checked;
- Derive types with `Pick` and `Omit`, do not copy them.

### 4 · `js-errors`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `js-exceptions-and-error-objects` | Exceptions and Error objects | `throw` of any value vs `Error`, subclasses and `name`, `cause`, `stack`, `try`/`catch`/`finally`, `catch` variables as `unknown` in strict TypeScript, `AggregateError`, `using` and `Symbol.dispose`. |
| 02 | `js-async-errors` | Rejected promises | Rejections, `await` inside `try`, a missing `await`, unhandled rejections that end the process with exit code 1, `Promise.allSettled`, `await using` and `Symbol.asyncDispose`. |
| 03 | `js-error-modeling` | Modeling errors | Result-style discriminated unions for expected failures, domain errors vs bugs, mapping errors at a boundary, keeping the cause, never leaking secrets in messages. |

**Boss `js-unhandled-rejection`, "The Unhandled Rejection".** Techniques in play:
- Throw `Error` objects, never strings;
- Narrow `unknown` in `catch` before use;
- Keep the `cause` when you wrap;
- `finally` or `using` for cleanup;
- Every promise is awaited or returned;
- `allSettled` when partial failure is fine;
- An unhandled rejection is a crash;
- Never swallow an error in an empty `catch`;
- A union type for expected failures;
- Map errors once, at the edge.

### 5 · `js-event-loop`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `js-event-loop-and-tasks` | The event loop | The call stack, tasks and microtasks, `queueMicrotask`, `process.nextTick`, `setImmediate` and timers, the libuv phases in Node, blocking the loop with synchronous work. |
| 02 | `js-promises-and-async-await` | Promises and async/await | Promise states, chaining, `async`/`await`, sequential vs parallel awaits, `Promise.all`, `race` and `any`, a concurrency limit for many tasks, `Promise.withResolvers`. |
| 03 | `js-cancellation-and-timeouts` | Cancellation and timeouts | `AbortController` and `AbortSignal`, `AbortSignal.timeout` and `AbortSignal.any`, passing a signal down, `node:timers/promises`, cleaning up on abort, cancelling a `fetch` to a local server. |
| 04 | `js-workers-and-streams` | Worker threads and streams | `worker_threads` for CPU work, messages and transfer, `SharedArrayBuffer` and `Atomics`, Node streams and backpressure, `pipeline`, async iteration over a stream. |

**Boss `js-starved-loop`, "The Starved Loop".** Techniques in play:
- Microtasks run before the next task;
- Never block the loop with synchronous work;
- Split long work or move it to a worker;
- `await` in a loop only when order matters;
- `Promise.all` for independent work;
- A limit on concurrent tasks;
- A timeout on every remote call;
- Pass the signal all the way down;
- Clean up when aborted;
- Workers for CPU, the loop for I/O;
- `pipeline` handles backpressure and errors;
- Respect the `false` from `write`.

### 6 · `js-backend`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `js-node-http` | HTTP with Node's core | `node:http` servers, requests and responses as streams, status codes and headers, `listen(0)` on loopback, calling it with `fetch`, reading a body safely, why frameworks exist. |
| 02 | `js-fastify-routes-and-schemas` | Fastify routes and schemas | Routes and route options, JSON Schema validation and response serialization, plugins and encapsulation, hooks, the error handler, testing with `inject()`. |
| 03 | `js-postgres-with-pg` | PostgreSQL with pg | `Pool` and `Client`, parameterized queries (`$1`), SQL injection, transactions on one checked-out client, `release` in `finally`, pool limits, `bigint` and `numeric` arriving as strings, migrations as an idea. |
| 04 | `js-websockets-and-operations` | WebSockets and operations | `ws` servers, broadcasting to a room, `bufferedAmount` and slow clients, ping/pong heartbeats, Fastify's logger (pino) without secrets, `@fastify/rate-limit`, graceful shutdown on `SIGTERM`. |

**Boss `js-dangling-connection`, "The Dangling Connection".** Techniques in play:
- Set a body size limit;
- Always end the response;
- Validate with a route schema;
- A response schema filters extra fields;
- Test routes with `inject()`;
- One error handler, real status codes;
- Bind, never concatenate SQL;
- One client for the whole transaction;
- Release the client in `finally`;
- Parse `bigint` columns on purpose;
- Drop clients that fall behind;
- Graceful shutdown drains.

### 7 · `js-tooling`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `js-npm-and-packages` | npm and packages | `package.json`, semver ranges (`^`, `~`), `package-lock.json` and `npm ci`, module resolution and `node_modules`, ES modules vs CommonJS and `createRequire`, the `exports` field, install scripts and the supply chain. |
| 02 | `js-node-test` | Tests with node:test | `node:test` and `node:assert/strict`, `describe`/`it`, the spec reporter, a failing test and its diff, async tests, `t.plan`, subtests and `only`/`skip`. |
| 03 | `js-mocks-timers-and-fakes` | Mocks, timers and fakes | `mock.fn` and `mock.method`, `mock.timers` for virtual time, an injected clock, fakes behind an interface vs mocking modules, testing Fastify routes with `inject()` inside a test, the causes of flaky tests. |
| 04 | `js-lint-format-and-config` | Lint, format and compiler options | ESLint flat config, typed linting with typescript-eslint (`no-floating-promises`), Prettier, stricter `tsconfig` flags (`noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`), a CI pipeline, emitting builds and bundlers as an idea. |

**Boss `js-floating-promise`, "The Floating Promise".** Techniques in play:
- Commit the lockfile, install with `npm ci`;
- Exact or caret, never `*`;
- `--ignore-scripts` for untrusted installs;
- `exports` defines the public entry points;
- `assert/strict` for deep equality;
- One behavior per test;
- Await what the test starts;
- Virtual timers instead of real sleeps;
- Inject the clock;
- Typed lint catches floating promises;
- `noUncheckedIndexedAccess` for lookups;
- A formatter in CI, not in review.

### 8 · `js-runtime`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `js-v8-pipeline` | Inside V8 | Parsing, the Ignition interpreter and its bytecode, the optimizing tiers (Sparkplug, Maglev, TurboFan) as an idea, deoptimization, warm-up, why a first measurement lies (no timing printed). |
| 02 | `js-hidden-classes-and-inline-caches` | Hidden classes and inline caches | Object shapes, property order, `delete` and shape changes, monomorphic vs polymorphic call sites as an idea, array element kinds, shown with V8's test-only natives where deterministic. |
| 03 | `js-memory-and-gc` | Memory and garbage collection | The heap, young and old generations, common leaks (growing maps, closures, listeners, timers), `WeakRef` and `FinalizationRegistry`, heap snapshots and `--max-old-space-size` as ideas, counting what stays reachable. |
| 04 | `js-browser-and-web-apis` | The browser and the shared Web APIs | The browser's event loop and rendering, the DOM and events (conceptual chapters, no executed examples), the Web APIs Node shares (`fetch`, `URL`, `EventTarget`, `structuredClone`, web streams), libuv's thread pool, what runs where. |

**Boss `js-shape-shifter`, "The Shape Shifter".** Techniques in play:
- Read the bytecode before guessing;
- Measure after warm-up;
- Initialize every property in the constructor;
- Same property order, same shape;
- Do not `delete` on hot objects;
- Keep arrays of one element kind;
- Bound every cache;
- Remove listeners you add;
- Clear timers you start;
- `WeakMap` for data attached to objects;
- Never rely on finalizers for cleanup;
- Know which APIs exist only in the browser.

---

### Task 1: JS/TS runner for real outputs (Dev; QA Lambdaria)

**Why:** ADR 034 made `run-examples` a set of runners behind a trait, with Java and Rust; C2 and C3 add Kotlin and Python. A JS/TS example needs its own: a pinned Node.js, `.ts` files run by Node's type stripping, a pinned `tsc` that type-checks every TypeScript example, pinned npm libraries such as Fastify and `pg` with their transitive packages, a test mode (`node --test`), a type-check mode (`tsc` diagnostics shown on purpose), a lint mode (ESLint, Prettier) and a V8 bytecode mode. The Atlas never ran JavaScript as lesson code, so every JS/TS output in Lambdaria is new.

**Queue:** in the Dev's queue after the content-only CI path-filter task, C2 Task 1 (Kotlin runner) and C3 Task 1 (Python runner), and before C5 Task 1 (Go runner), in that order (see "Order and parallel work"). The runner-before-content rule puts it ahead of the Dev's next milestone task. C4 is an active track, so its islands wait only for this task.

**Files:**
- Create `crates/content/src/run/js_ts.rs`, and add `JsTsRunner` to `run::runners()` and `pub use` in `crates/content/src/run/mod.rs` (and the module list in its header comment).
- Create `crates/content/data/js-ts-examples/`:
  - `node-version.toml`: the exact Node.js release (`26.15.0`, or the newest 26.x on the day Task 1 starts), the SHA-256 of its `node-v<ver>-linux-x64.tar.xz` from the release's `SHASUMS256.txt`, and the bundled npm version;
  - `.node-version`: the same release, for `actions/setup-node` and for readers' version managers;
  - `package.json`: the pin table. `"private": true`, `"type": "module"`, `"engines": { "node": "<exact>" }`, `"packageManager": "npm@<exact>"`, and every library at an **exact** version (no `^` or `~`). A top-level `"lambdariaPins"` object maps each **pin name** to the packages it allows (below);
  - `package-lock.json`: the committed lock (lockfile v3). Every package carries its `resolved` URL and `integrity` (SHA-512), and `npm ci` refuses to run if `package.json` and the lock disagree;
  - `tsconfig.json`: the type-check configuration every TypeScript example uses (below);
  - `eslint.config.js` and `.prettierrc.json`: the fixed lint and format configurations of lint mode;
  - any small helper the Dev's design needs, with a comment header.
- Modify:
  - `crates/content/src/varies.rs` (`track = "js-ts"` accepted);
  - `crates/content/src/main.rs` (`--track js-ts` in the parser, the usage text and the error message);
  - `crates/content/tests/it/run.rs`;
  - synthetic fixtures under `crates/content/tests/fixtures/` (a `js-ts-content` tree, like the Rust one, with both `javascript` and `typescript` blocks).
- Modify `.github/workflows/content.yml`: the new job `js-ts-examples`, the header comment, and `--skip js_ts_` in the other jobs' test steps.
- Update `docs/adr/034-per-language-example-runners.md` with a dated section "JavaScript/TypeScript (C4 Task 1, <date>)" (choice 11), and its row text in `docs/adr/README.md` if the title changes.
- Update `docs/content-format.md` ("Real outputs", and `files.deps`/`files.command` for JS/TS) and `content/TRANSLATING.md` (JS/TS code rules: ASCII identifiers in PT, file names, `.js` in island 1 and `.ts` after).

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
- `JsTsRunner::track()` returns `Track::JsTs`. `lesson.rs` already maps `javascript`, `js`, `typescript` and `ts` info strings to `Track::JsTs`; the runner tells the two languages apart by the heading's file extension (`.js`/`.mjs` vs `.ts`/`.mts`), and a `typescript` block with a `.js` name (or the reverse) stops the run.
- `collect` already takes every block whose track has a runner, including core file variants (ADR 035, `collect_file`). A `javascript` block **without** an `output` (a DOM snippet, a config file) is not an example and is not run; the Dev confirms `collect` already skips blocks without an `output`, and pins it with a test.
- If the trait must change, the Dev changes it for every runner in this PR and records why in the ADR section. The suggested design needs no change.

**Behavior of the JS/TS runner:**
- **Node.js.**
  - Pinned by `node-version.toml` to an exact **26.x LTS** release (decision 1). `check_toolchain` runs `node --version` and fails, naming the expected release, if it differs. Locally, a reader installs the same release from nodejs.org or any version manager that reads `.node-version`.
  - **npm** is the one bundled with that Node release; `check_toolchain` checks `npm --version` against the pin file too.
  - **Type stripping.** `.ts` files run with plain `node <file>.ts`, no flag. In Node 26, type stripping is stable (stability 2 since v25.2.0), on by default and prints no `ExperimentalWarning`. Node ignores `tsconfig.json` when running, refuses `.ts` files under `node_modules`, and rejects decorators and `.tsx`; `--experimental-transform-types` was removed in v26.0.0, so non-erasable syntax (`enum`, runtime `namespace`, parameter properties, import aliases) cannot run at all. A type-only import without `import type` fails at run time, which `verbatimModuleSyntax` makes `tsc` report first. A test (`type_stripping_needs_no_flag_or_warning`) pins that the run prints nothing extra; if a later pin brings a warning back, the Dev handles it in that pin PR and the ADR records it.
  - **No hidden flags change the output.** Flags that change meaning (`--test`, `--allow-natives-syntax`, `--expose-gc`, `--print-bytecode`, `--stack-trace-limit`) appear in `files.command` when an example needs them.
- **TypeScript.**
  - The `typescript` package is pinned in `package.json` (**6.0.3**, the newest 6.0.x on the day Task 1 starts; decision 3) and `@types/node` at the newest **26.x** release, so `tsc` knows the pinned Node's APIs.
  - **`tsconfig.json`** (shown once in `js-typescript-basics`): `"strict": true`, `"noEmit": true`, `"target": "esnext"`, `"module": "nodenext"`, `"moduleResolution": "nodenext"`, `"erasableSyntaxOnly": true`, `"verbatimModuleSyntax": true`, `"allowImportingTsExtensions": true`, `"types": ["node"]`, `"skipLibCheck": true`, `"noErrorTruncation": true`. Stricter flags taught in `js-lint-format-and-config` are added per example on the command line (`npx tsc --noEmit --noUncheckedIndexedAccess`), never to the shared file.
  - **Every TypeScript example is type-checked**, whatever its mode. `prepare` writes all TS examples of the run into their `ex-<index>/` folders and runs **one** `tsc --noEmit -p <generated tsconfig>` over all of them (each file is an ES module, so they do not share names), then maps each diagnostic back to its example. A run-mode or test-mode example with a type error **fails** with the diagnostics, even if Node would run it; only type-check mode expects errors.
  - **The version policy** (the same as Rust's, Kotlin's and Python's, ADR 034): Node, npm, TypeScript and the lock change only in a dedicated `chore(content):` PR by the Dev, at most once per content milestone; that PR reruns every JS/TS example and updates any stack trace or diagnostic that changed; content PRs never change the pins, the table or the lock.
- **The pin table and the lock.**
  - `files.deps` lists **pin names only** (`deps = ["fastify", "pg"]`), as Rust lists crate names. An unknown name stops the run.
  - **One install, checked imports.** `prepare` runs `npm ci --ignore-scripts --no-audit --no-fund` once, in a copy of `crates/content/data/js-ts-examples/`, which installs every pinned package with its integrity checked. Each example folder gets a `node_modules` link to it. Because npm hoists transitive packages, isolation is enforced by a check instead of separate installs: the runner parses each example's `import … from '<specifier>'`, `export … from` and literal `import('<specifier>')` specifiers, accepts `node:` built-ins, relative paths and the packages its pins allow, and rejects anything else before running, naming the specifier. A non-literal `import()` is rejected (choice 9).
  - **The initial table** covers the curriculum (`"lambdariaPins"`, with the packages each name allows):
    - `fastify` (`fastify`; pino comes with it as the logger);
    - `fastify-rate-limit` (`fastify`, `@fastify/rate-limit`);
    - `pg` (`pg`, plus `@types/pg` for the checker);
    - `ws` (`ws`, plus `@types/ws`);
    - `zod` (`zod`);
    - `eslint` (`eslint`, `@eslint/js`, `typescript-eslint`; lint mode only);
    - `prettier` (`prettier`; lint mode only).

    `typescript` and `@types/node` are always present and need no pin name. No Vitest (decision 5), no benchmark library, no ORM (decision 6), no bundler.
  - The PR lists every license in the lock. MIT, ISC, Apache-2.0, BSD-2-Clause, BSD-3-Clause, 0BSD and similar permissive licenses are accepted; anything copyleft (LGPL, GPL, MPL included) is rejected. Every direct pin is MIT or Apache-2.0 (checked on 2026-12-13: Fastify, `@fastify/rate-limit`, `pg`, `ws`, Zod, ESLint, typescript-eslint, Prettier and the `@types/*` packages are MIT; TypeScript is Apache-2.0).
  - Any integrity mismatch or package missing from the lock stops the run and names it. Adding or bumping a library is a Dev PR that updates the table and the lock together.
- **The environment of a run.**
  - Each example runs in its own folder `ex-<index>/`, with its file written under the heading's name (`preco.ts`), the generated `package.json` (`"type": "module"`) next to it, the working directory set to that folder, and the pinned `node` first on `PATH`.
  - The runner removes every `NODE_*` variable it inherited (`NODE_OPTIONS`, `NODE_PATH`, `NODE_ENV`, `NODE_DEBUG`, `NODE_EXTRA_CA_CERTS` and the rest) and `FORCE_COLOR`, then sets `NO_COLOR=1`, `NODE_DISABLE_COLORS=1`, `TZ=UTC` and `LANG=C.UTF-8`. Official Node builds carry full ICU, so `Intl` output with an explicit locale is the same everywhere.
- **The command decides the mode.** `files.command` must have one of these shapes. Anything else stops the run. `<file>` is the heading's file name; the runner checks that it matches. Without a command, the example is `node <file>`.

  | Shape of `files.command` | Mode | What is compared with the `output` block |
  |---|---|---|
  | `node <file>`, optionally with `--allow-natives-syntax`, `--expose-gc` or `--stack-trace-limit=<n>` before `<file>` | run | stdout. Stderr too when the recorded output shows an uncaught error (a stack trace ending in `Node.js v26.…`) or a `SyntaxError`, and then the exit code must be 1. |
  | `node --test --test-reporter=spec <file>` | test | The spec reporter's stdout. Exit code 0, or 1 when the recorded output shows failed tests. |
  | `npx tsc --noEmit` (optionally with stricter `--<flag>` options) | type-check | `tsc`'s stdout with `--pretty false`. A non-zero exit code when the recorded output shows `error TS…` lines, else 0. The file checked is the example's own. |
  | `npx eslint <file>` or `npx prettier --check <file>` | lint | The tool's stdout and stderr. Exit code 0 when clean, 1 when the recorded output shows findings. |
  | `node --print-bytecode --print-bytecode-filter=<name> <file>` | bytecode | stdout, with addresses normalized (below). **Kept only if it is stable:** the Dev runs the fixture 20 times in CI; if any normalized line differs, the mode is dropped, bytecode in lessons becomes a `text` block without an output check, and the ADR says why. |

  The exact strings and option order are the Dev's, recorded in the ADR section and pinned by tests. The shown command is `files.command` with the file name of `files.name` replaced by the heading's (the C0 rule). `view.rs` already does the same for the client. `npx` here only runs a pinned local binary; the runner calls `node_modules/.bin/<tool>` directly and never lets `npx` download.
- **Normalization**, on top of the shared one (carriage returns, trailing whitespace, trailing newlines):
  - the absolute path of the example, bare or as a `file://` URL, becomes the heading's file name, so a stack frame reads `at total (preco.ts:4:9)` and the error header reads `preco.ts:4`; the exact rendering is the Dev's, recorded in the ADR;
  - paths into the shared `node_modules` become a fixed prefix the ADR names (suggested: `node_modules/`), so a frame inside Fastify reads the same on every machine; `node:internal/…` frames are kept as Node prints them (they change only with a pin bump);
  - `tsc` diagnostics name the file by the heading's name (`preco.ts(4,9): error TS2322: …`);
  - in test mode, every duration (`(1.234ms)`, `duration_ms 12.3`) becomes `(0ms)` and `duration_ms 0`;
  - in bytecode mode only, `0x<hex>` addresses become `0x0`;
  - the trailing `Node.js v26.x.y` line of an uncaught error stays: it is real, and it changes only with a pin bump.
- **The timeout.** 30 s per example **run** (`TIMEOUT`, as for the other runners). `prepare` (the `npm ci` and the batch `tsc`) has its own limit, 10 minutes for the whole set.
- **The database.** When an example's pins include `pg`, the runner creates a fresh database `ex_<index>` with `psql` on the server of `DATABASE_URL`, passes its URL (`postgres://user:password@host:port/ex_<index>`) to the program as `DATABASE_URL`, and drops it afterwards. The Dev reuses the shared `psql`, `database_name` and `database_url` helpers (in `mod.rs` by then, after C2 and C3). Without `DATABASE_URL`, the run stops before `npm ci` and names the example.
- **Loopback only.** Examples may listen on `127.0.0.1` port `0`. The runner does not sandbox the network; QA Conteúdo rejects any example that reaches beyond loopback or the database (Global Constraints).
- **The varies list.** An entry may say `track = "js-ts"`. Entries without `track` still mean `java`.
- **The other runners do not change.** `run-examples content --track java`, `--track rust` (and `--track kotlin`, `--track python`, once merged) report the same counts and warnings as on `main`.
- **Today's tree has no JS/TS example.** `content/` has no `javascript` or `typescript` block with an `output`. The new job reports 0 examples on `main` and passes, until Task 3's PR.
- **The CLI.**
  - `run-examples <content-dir> [--lang pt|en] [--only <island>] [--track java|rust|kotlin|python|js-ts]`.
  - Without `--track`, every track that has examples runs; a missing toolchain for a track with examples is an error, never a silent skip. With `--track js-ts`, a tree with no JS/TS examples reports 0 and passes.
- **`content.yml`:** a new job `js-ts-examples`, in parallel with the others:
  - `runs-on: ubuntu-latest` (a free standard runner: the repository is public);
  - `actions/setup-node`, pinned by SHA like every other action, with `node-version-file: crates/content/data/js-ts-examples/.node-version` and its npm cache keyed on `package-lock.json`;
  - a step that checks `node --version` and `npm --version` against `node-version.toml`;
  - the same pinned `postgres` service image and health check as `rust-examples`, with `DATABASE_URL` set the same way;
  - the repository's Rust toolchain and `Swatinem/rust-cache`, to build the content tool;
  - a "versions" step printing `node --version`, `npm --version`, the pinned `tsc --version` and `psql --version`;
  - the JS/TS runner's integration tests (`cargo test -p lambdaria-content --locked --test it -- --ignored run::js_ts_`), then `run-examples content --track js-ts --lang pt`, then `--lang en`;
  - `timeout-minutes: 20`;
  - the other jobs skip the `js_ts_` tests (`--skip js_ts_`), as `java-examples` skips the Rust ones.
- **Fits the content-only CI path filter.** The path-filter task (ahead of this one in the Dev's queue) makes a content-only PR run only `check content`, `check-quiz` and the examples job of the language it touches. `js-ts-examples` joins that rule: it runs when the diff touches `content/js-ts/**`, any content file that holds a `javascript` or `typescript` block (the core variants), `crates/content/src/run/**`, `crates/content/data/js-ts-examples/**` or `content.yml`, and on every push to `main` the filter already runs in full. The Dev follows the exact mechanism that task chose and adds the `js-ts` entry the same way the other languages have theirs; a C4 content PR must not start the Java, Rust, Kotlin or Python jobs.
- **Budget.** The project's budget is US$ 5–10 a month and this adds nothing to it:
  - GitHub-hosted standard runners are free for public repositories, and `content.yml` runs only in the public one;
  - Node.js and npm packages are free downloads, cached between runs;
  - the private `lambdaria-quiz` CI does not run examples, so its free minutes are not touched;
  - no paid runner, no larger runner, no external service, no new secret.

  Even so, the job must stay quick, because QA Conteúdo waits on it: see "Done when".

**ADR 034, new section "JavaScript/TypeScript (C4 Task 1)", records:**
- the Node.js, npm and TypeScript pins, their sources and the version policy;
- type stripping, `erasableSyntaxOnly`, the shared `tsconfig.json` and the one batch `tsc` over all TS examples;
- the pin table, the committed `package-lock.json` with integrity hashes, the single `npm ci --ignore-scripts` install, and the import check that keeps each example to its own pins;
- the five command shapes and their normalization (or four, if bytecode mode was dropped, and why);
- the cleaned environment variables, `TZ=UTC` and the locale rule;
- the database per example and its `DATABASE_URL`;
- the varies `track = "js-ts"` key;
- alternatives rejected:
  - **a transpile step (`tsc` emit, esbuild, `tsx`, SWC)** (lost: a second tool between the code and Node, stack traces that point at generated code, and one more pin; Node's own stripping runs the file the reader sees);
  - **TypeScript 7 (the native compiler)** for now (lost: typescript-eslint does not support it yet; decision 3);
  - **one `npm install` per pin set** (lost: one lock per set or an unchecked resolution, and minutes per run; the import check gives the same guarantee for the code a lesson shows);
  - **Deno or Bun as the runtime** (lost: Node is the runtime most readers will deploy, and the backend libraries target it first);
  - **pnpm or Yarn** (lost: one more tool to pin; npm ships with Node);
  - **a container per example** (lost: slower, and one more image to pin, as ADR 034 said for Rust).

- [ ] **Step 1: Failing tests** (unit tests in `run/js_ts.rs`, beside the helpers):
  - `js_ts_runner_takes_javascript_and_typescript_blocks`;
  - `other_tracks_are_collected_as_before`;
  - `blocks_without_output_are_not_examples`;
  - `extension_must_match_info_string`;
  - `js_ts_command_shapes_are_parsed`;
  - `unknown_js_ts_command_is_an_error`;
  - `command_file_must_match_heading`;
  - `js_ts_deps_must_be_pin_names`;
  - `imports_outside_pins_are_rejected`;
  - `node_builtins_and_relative_imports_are_allowed`;
  - `non_literal_dynamic_import_is_rejected`;
  - `type_errors_fail_run_mode`;
  - `type_check_mode_expects_recorded_diagnostics`;
  - `uncaught_error_output_includes_stderr_and_exit_1`;
  - `lint_exit_code_follows_recorded_output`;
  - `stack_paths_and_file_urls_are_normalized_to_heading_name`;
  - `node_modules_paths_get_fixed_prefix`;
  - `test_durations_are_normalized`;
  - `bytecode_addresses_are_normalized_in_bytecode_mode_only`;
  - `inherited_node_variables_are_removed`;
  - `js_ts_variant_of_core_file_is_collected`;
  - `varies_entry_matches_js_ts_track`;
  - `timeout_applies_to_run_not_prepare`;
  - `missing_node_or_wrong_release_is_an_error`;
  - `pg_pin_needs_database_url`;
  - `type_stripping_needs_no_flag_or_warning`.

  The runs themselves are integration tests in `tests/it/run.rs`, `#[ignore]` unless the pinned Node (and `DATABASE_URL` for the database fixture) is present. `js-ts-examples` runs them with `--ignored js_ts_`. They cover:
  - `js_ts_javascript_example_runs_and_matches` (an ES module with a template literal);
  - `js_ts_typescript_example_runs_and_matches` (an annotated function run by type stripping);
  - `js_ts_uncaught_error_matches` (a `TypeError` from reading a property of `undefined`, with Node's source line and caret);
  - `js_ts_syntax_error_matches`;
  - `js_ts_tsc_error_matches` (a `string` passed where `number` is expected, and an `enum` refused by `erasableSyntaxOnly`);
  - `js_ts_type_error_fails_a_run_example`;
  - `js_ts_undeclared_import_is_rejected` (`import Fastify from 'fastify'` without the pin);
  - `js_ts_node_test_mode_matches` (one passing and one failing test);
  - `js_ts_eslint_mode_matches` (a floating promise found by typed linting);
  - `js_ts_event_loop_order_matches` (`nextTick`, a promise job, `setImmediate` and a timer inside an I/O callback);
  - `js_ts_fastify_inject_matches` (a route called in-process);
  - `js_ts_loopback_http_matches` (`node:http` on port 0, called with `fetch`, then closed);
  - `js_ts_bytecode_mode_is_stable` (20 runs, if the mode is kept);
  - `js_ts_postgres_example_gets_a_fresh_database`.
- [ ] **Step 2: Implement.** Teaching comments go at:
  - `JsTsRunner` as one more `Box<dyn Runner>` (Rust Book ch. 18);
  - the command-shape enum and its `match` (ch. 6, 19);
  - the import scanner over the source text, and the `BTreeSet` of allowed packages (ch. 8, 13);
  - mapping batch `tsc` diagnostics back to examples with a `HashMap` (ch. 8);
  - the `Result` chains (ch. 9);
  - the normalization iterator chains (ch. 13);
  - the child processes with their timeout and cleaned environment (ch. 16).
- [ ] **Step 3:** Run `run-examples content` for every other track that is merged (`java`, `rust`, and `kotlin` and `python` if merged), PT and EN. The results are identical to `main`, with the same counts and warnings. Paste the summaries into the PR.
- [ ] **Step 4:** Run the synthetic JS/TS fixtures locally and in `js-ts-examples`. State in the PR:
  - the cold run time (empty caches) and the warm run time of the job, from the Actions log;
  - the time of `npm ci`, of the batch `tsc`, and per example by mode (ESLint with type information is the slowest), and the projected time for the full track (about 380 JS/TS examples per language at the end of C4, from 31 masters × about 6 examples, plus the core variants later).
- [ ] **Step 5:** Paste into the PR two real failing runs, captured from `js-ts-examples` (not typed by hand): the uncaught error fixture and the `tsc` error fixture, each with its code, its recorded `output` and the job's line showing it matched. Then push a deliberately wrong recorded output on a throwaway commit, paste the job's mismatch report, and revert the commit before review.
- [ ] **Step 6:** Open a throwaway PR that adds one scratch file the path filter treats as JS/TS content (for example `content/js-ts/scratch.md`, or a fixture file with a `typescript` block), and paste the list of jobs it started: only the content checks and `js-ts-examples`. Close it without merging.
- [ ] **Step 7: Commit.** `feat(content): JavaScript/TypeScript example runner`

**Done when:**
- Every test passes, including the ignored ones in `js-ts-examples`.
- The other runners report the same numbers as before.
- `content.yml` has every job green.
- **Commands QA Lambdaria runs from a clean checkout** (with the pinned Node installed, for example through a version manager reading `crates/content/data/js-ts-examples/.node-version`):
  - `cargo test -p lambdaria-content --locked`;
  - `(cd crates/content/data/js-ts-examples && npm ci --ignore-scripts && npx tsc --version)`;
  - with `DATABASE_URL` set to a local PostgreSQL: `cargo test -p lambdaria-content --locked --test it -- --ignored run::js_ts_`;
  - `cargo run -p lambdaria-content --release --locked -- run-examples crates/content/tests/fixtures/js-ts-content --track js-ts --lang en`, which reports every fixture as matching;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track js-ts`, which reports 0 examples and passes;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track java --lang pt`, with the same summary as `main`.
- **A sample example passes:** QA writes a new 5-line TypeScript example into a scratch copy of the fixture tree (a discriminated union narrowed in a `switch` and printed), records its output by running it with the pinned Node, and `run-examples` matches it. QA then changes one character of the recorded output and sees a mismatch, and adds a type error and sees the run fail with `tsc`'s diagnostic.
- **Failures are real:** the PR shows the uncaught error and the `tsc` error as captured from CI (Step 5), and they match what QA gets locally with the same pins.
- **Path filter:** the throwaway PR of Step 6 started only the content checks and `js-ts-examples`.
- **Time and cost:** the `js-ts-examples` job runs on a free standard runner, adds no paid service, finishes the fixtures in under 5 minutes cold and under 2 minutes warm, and the PR's projection for the full C4 track is under 10 minutes warm. If the projection is over, the Dev changes the design (for example, one ESLint process per batch of lint examples) before merging, not after.
- The ADR 034 JS/TS section exists, and `docs/content-format.md` and `content/TRANSLATING.md` describe JS/TS examples.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 13, 16, 18, 19.

### Task 2: JS/TS track skeleton (Conteúdo; QA Conteúdo)

**May run in parallel with Task 1, or before it:** it has no examples and no outputs.

**Files (public):**
- `content/js-ts/track.toml`: `id = "js-ts"`.
- `content/js-ts/pt.toml` and `content/js-ts/en.toml`: the track's `name` ("JavaScript · TypeScript" in both) and `intro`.
- For each of the 8 islands, `content/js-ts/<island>/` (folder name = island id, `js-` prefix) with:
  - `island.toml`: `id`, `order` from 1 to 8, `atlas_regions = []`, `bosses = []`. The boss id is added by its island task, because `check-quiz` requires a listed boss to exist;
  - `pt.toml` and `en.toml`: the island's `name` and a one-sentence `intro`.
- `content/i18n.toml`: add all 8 `js-ts/js-<island>` entries now, because PT and EN are written together, so EN is mandatory from the first master on. Update the comment line that counts the listed tracks.
- `content/GLOSSARY.md`: the JS/TS track and island names in PT and EN, and the terms that stay in English in both languages (`event loop`, `callback`, `promise` used as a term in code, `async`/`await`, `closure`, `hoisting`, `type guard`, `type stripping`, `union type`, `generic`, `worker`, `stream`, `backpressure`, `hook`, `plugin`, `lockfile`, `bundler`, `hidden class`, `inline cache`). `tools/content/glossary-coverage.sh` passes.
- `content/README.md`: the tree gains `js-ts/`.

**Files (quiz):**
- `js-ts/.gitkeep`.
- `README.md`: the tree gains `js-ts/` and the `bosses/js-*` naming.

**Behavior:**
- `check content` passes with 8 empty islands.
- Staging then shows a JS/TS tab with 8 islands and no masters. Island 1 is open and the others are locked (no boss yet, ADR 031). This is accepted while C4 runs, as C1–C3 accepted it (choice 5).
- With M4 Task 17 on staging, the dock lists the JS/TS islands and they use the generic island in the JS/TS biome (yellow sand and a lighthouse, spec 6.1; the dock and world map already have JS/TS colors). Before Task 17 they are `NoMap` (ADR 040), and the catalog is the way in.

- [ ] **Step 1:** Write the files. Run `check content`, the quiz `check` and `tools/content/glossary-coverage.sh`.
- [ ] **Step 2: Commits.** `feat(content): JS/TS track skeleton` (public) and `chore: JS/TS track folder` (quiz). Quiz PR merged first.

**Done when:**
- Both CIs are green.
- QA Conteúdo sees the JS/TS tab on staging after the public merge's deploy.
- QA Conteúdo checks that the glossary has every island name in both languages.
- Not visual: the catalog already exists and nothing in its look changes.

**Reference:** none (content only).

### Tasks 3–10: JS/TS islands, one per PR (Conteúdo; QA Conteúdo)

**One island per PR (owner, 2026-12-13).** Each island is one task: all its masters and its boss in one PR pair (quiz PR first, then the public PR), validated by QA Conteúdo on both heads. The board has one row per island, `owner = Conteúdo`, titled `C4 Task <n>: island <N> <island-id>` (for example `C4 Task 3: island 1 js-fundamentals`). Inside the task, the masters and the boss are a checklist (`<n>.1` … `<n>.5`), and each is one commit in the PR.

**Gate: no island task starts before Task 1 is on `main`.** C4 is an active track, so Task 3 starts as soon as Task 1 is merged (see "Order and parallel work"). As in C2 and C3, Conteúdo does not draft masters ahead on the runner's branch: the outputs must come from the merged runner.

The work goes island by island, in order. Inside an island: the masters in their `NN` order, then the boss. An island's PR is opened only when all its masters and its boss are written; the 30k-word split rule of the core batches does not apply to island PRs (the owner chose one island per PR), and the per-master commits keep the review readable.

**Procedure for every island task:**
- [ ] **Step 1: Each master**, in `NN` order. Write `content/js-ts/<island>/<NN>-<master-id>/`:
  - `meta.toml`: `id`, `order`, `techniques`, `topic`, an `npc_look` from the existing look fields, chapters, files, `deps` (pin names), commands and `prerequisites`. No `atlas_id` and no `atlas_page` (spec 6.5: new masters have no "Open in Atlas" link);
  - `pt.md` and `en.md`: the front matter (title, NPC name, `hello`, `after`, technique names and descriptions) and the chapters.

  Write the same master in `lambdaria-quiz/js-ts/<island>/<NN>-<master-id>/` (`meta.toml`, `pt.toml`, `en.toml`). PT and EN are written together, and neither is a translation afterthought. Commit it: `feat(content): js-ts <master-id>` in each repository.
- [ ] **Step 2: Shape of each master**, in the Atlas sizes. These are the C0 averages per master: about 11.6 questions, 1.6 traps, 3.9 incidents and 3 techniques.
  - 4 required chapters plus 1 extra. Each chapter has an idea file, one or two examples with real outputs, and 2–3 questions. A conceptual chapter (the DOM chapters of `js-browser-and-web-apis`) may have no executed example; its code blocks have no `output`.
  - 1–2 traps (`find the line`, with an optional `nature` of `practice` or `security`) and 3–4 incidents (a log plus a question).
  - 10–14 questions in all, with at least 2 `bug` and 2 `complete`, the rest `choice`. All are tagged `js-ts`.
  - Notes on the lines that teach the point, including, in TypeScript, which lines are types only. Side panels where a table or a flow explains better than prose.
  - **"See it in":** Lambdaria has a few real JavaScript files, all Node tools: `tools/dev/chat-bot.mjs`, `tools/atlas/export.mjs`, `tools/atlas/leak-check.mjs` and `tools/worldmap/bake.mjs`. Where the task names one of them, the lesson may point at it as JavaScript, by path, without copying its code. Where the task names a Rust file, it is a **comparison** ("the same idea in Lambdaria's Rust: ..."). Where the task says "no Lambdaria link", the idea file names none.
  - Docs references by page title (Global Constraints).
- [ ] **Step 3: The boss.** Write `lambdaria-quiz/bosses/<boss-id>/`:
  - `meta.toml`: `island = "js-ts/<island>"`, `requires` (all the island's masters), 8 phase 1 attacks (formats `stack`, `log` and `ticket`, each one's right technique taught by a required master) and 4 phase 2 items (`choice`, `bug` or `complete`, tagged `js-ts`);
  - `pt.toml` and `en.toml`: the name, lines, attack texts and phase 2 texts.

  Add the boss id to `content/js-ts/<island>/island.toml` `bosses`. Commit it: `feat(content): js-ts boss <boss-id>` in each repository.
- [ ] **Step 4:** Run, from both checkouts side by side:
  - `run-examples content --track js-ts --only js-ts/<island> --lang pt`, then `--lang en`;
  - `check content`;
  - `check-quiz` (no baseline writes);
  - `pair --n 10 --seed <PR number>` for each master (the island's masters' questions sampled together is not enough: QA Conteúdo reviews each master's sample).
- [ ] **Step 5:** Open both PRs, titled `feat(content): js-ts island <island-id>`, and link them. Paste the `pair` outputs and the `run-examples` summaries into the quiz PR body. Send both to QA Conteúdo.

**Done when (every island task):**
- `ci`, `content.yml` (the jobs the path filter selects) and the quiz `check` (run against the public branch) are green.
- `check content` reports no length warning, and the PT/EN structure is equal.
- `check-quiz` reports no gap or length finding, with no baseline change; the boss passes it (techniques taught, gap checks).
- Every `output` was produced by `run-examples`, and every TypeScript example passes the pinned `tsc`. QA Conteúdo reruns one example per master from a clean checkout.
- QA Conteúdo approves both heads after the `pair` review and the originality spot-check of every master.
- The pair is merged quiz first, then public, and `deploy-staging` is green.
- On staging, QA Conteúdo beats the boss with an account that has done the island, and the next JS/TS island opens. The boss shows the generic figure; no Designer review.
- For island 1, QA Conteúdo also confirms a guest can play it and fight its boss.
- Not visual.

**Reference:** listed per master. "Node.js docs" means nodejs.org/docs/latest-v26.x/api, given by page title (`Test runner`, `Worker threads`); "MDN" means developer.mozilla.org, by page title; "TS Handbook" means typescriptlang.org/docs/handbook, by page title, and "TSConfig Reference" by option name. Library docs are given by title and site.

#### Task 3 · Island 1 `js-fundamentals` (plain JavaScript)

- [ ] **3.1 · 01 `js-first-program`**
  - **Chapters:**
    1. a first program (`node hello.js`, `console.log`, the `"type": "module"` `package.json` the runner writes, shown once);
    2. values (`const`, `let`, why not `var`, reassignment vs mutation of a `const` object);
    3. reading errors (an uncaught `ReferenceError` with its stack and the `Node.js v…` line, and a `SyntaxError` with its caret), the first line first;
    4. template literals, multiline strings, `console.error` for errors, and `process.exitCode` vs `process.exit`;
    5. extra: ES modules (`import`, `export`, `node:` built-ins, `import.meta.url`), and what CommonJS was.
  - **Traps:** a `const` object believed frozen. **Incidents:** errors lost because they went to stdout; a script that exits 0 after a failure.
  - **See it in:** `tools/atlas/leak-check.mjs` (an ES module with `node:` imports and explicit exit codes).
  - **Reference:** Node.js docs "Modules: ECMAScript modules", "Process" (exit codes), "Errors"; MDN "Template literals", "let", "const".
- [ ] **3.2 · 02 `js-values-and-control-flow`**
  - **Chapters:**
    1. primitive types and `typeof` (and `typeof null`);
    2. `number` as a 64-bit float: `0.1 + 0.2`, `Number.MAX_SAFE_INTEGER`, `Number.isInteger`, `BigInt` and why it does not mix with `number`;
    3. equality: `==` coercion vs `===`, `NaN`, `Object.is`, truthy and falsy values;
    4. `null` vs `undefined`, `??` vs `||`, optional chaining, `switch`, and `for…of` vs `for…in`;
    5. extra: strings are UTF-16 (`length` of an emoji, `Array.from`, `codePointAt`), and `Intl` with an explicit locale.
  - **Traps:** a `||` default that replaces a valid `0`. **Incidents:** an id rounded past 2^53 after `JSON.parse`; a price total off by a fraction of a cent.
  - **See it in:** no Lambdaria link. Compare: checked integer math in `crates/shared/src/path.rs`.
  - **Reference:** MDN "Equality comparisons and sameness", "Number", "BigInt", "Nullish coalescing operator (??)", "Optional chaining (?.)".
- [ ] **3.3 · 03 `js-functions-and-closures`**
  - **Chapters:**
    1. function declarations, expressions and arrows; default and rest parameters, spread arguments;
    2. hoisting and the temporal dead zone;
    3. closures: a counter factory, and a loop that captures `let` vs `var`;
    4. `this`: method calls, detached methods, arrows that keep the outer `this`, `bind`;
    5. extra: higher-order functions of your own, and returning a function.
  - **Traps:** a method passed as a callback that loses `this`. **Incidents:** a log of every handler printing the last loop value.
  - **See it in:** `tools/dev/chat-bot.mjs` (small arrow helpers such as its `pause`).
  - **Reference:** MDN "Functions", "Closures", "this", "Arrow function expressions".
- [ ] **3.4 · 04 `js-objects-and-classes`**
  - **Chapters:**
    1. object literals, shorthand properties, computed keys, destructuring with defaults;
    2. the prototype chain, shown with `Object.getPrototypeOf`;
    3. classes: constructors, methods, `#private` fields, `static`, getters, `extends` and `super`;
    4. `JSON.stringify` and `JSON.parse`: what survives (no methods, no `Date`, no `Map`), and a reviver;
    5. extra: named vs default exports, and why named exports are easier to find and rename.
  - **Traps:** a "private" `_field` changed from outside. **Incidents:** a log of a `Date` that became a string after a JSON round trip.
  - **See it in:** no Lambdaria link. Compare: private fields and constructors in `crates/shared/src/content.rs`.
  - **Reference:** MDN "Working with objects", "Inheritance and the prototype chain", "Classes", "Private properties", "JSON".
- [ ] **3.5 · boss `js-loose-equality`.** It requires 3.1–3.4.

#### Task 4 · Island 2 `js-typescript`

- [ ] **4.1 · 01 `js-typescript-basics`**
  - **Chapters:**
    1. the same program in `.js` and `.ts`; `node price.ts` runs it by stripping types, and what the stripped code looks like;
    2. `tsc --noEmit` and the runner's `tsconfig.json` (shown once), `strict`, and a first type error (type-check mode);
    3. annotations vs inference, `any` vs `unknown`, and annotating exported functions;
    4. erasable syntax only: `enum`, `namespace` and parameter properties refused by `erasableSyntaxOnly` (type-check mode), and their erasable replacements (a union of literals, an `as const` object, plain fields); `import type`;
    5. extra: what `tsc` emit, bundlers and other runtimes do with TypeScript, as an idea; types never change run-time behavior.
  - **Traps:** an `any` parameter that lets a wrong value through. **Incidents:** a crash in production from code that "type-checked" because a file was excluded from `tsc`.
  - **See it in:** no Lambdaria link. Compare: Rust's compile-time types with no run-time cost (`crates/shared/src/content.rs`).
  - **Reference:** Node.js docs "Modules: TypeScript"; TS Handbook "The Basics", "Everyday Types"; TSConfig Reference "strict", "erasableSyntaxOnly", "verbatimModuleSyntax".
- [ ] **4.2 · 02 `js-unions-and-narrowing`**
  - **Chapters:**
    1. union and literal types, `strictNullChecks` and `T | undefined`;
    2. narrowing with `typeof`, `in`, `instanceof`, equality and truthiness;
    3. discriminated unions, and an exhaustive `switch` that fails to compile when a case is added (type-check mode);
    4. user-defined type guards (`x is T`) and assertion functions, and why `as` only silences the checker;
    5. extra: `never`, and modeling states so invalid ones cannot be written.
  - **Traps:** an `as` cast on a parsed payload. **Incidents:** a log of a status string the code never handled.
  - **See it in:** no Lambdaria link. Compare: `ClientMsg` and `ServerMsg` in `crates/shared/src/protocol.rs`.
  - **Reference:** TS Handbook "Narrowing", "Everyday Types" (unions, literal types).
  - **Prerequisite:** 4.1.
- [ ] **4.3 · 03 `js-values-references-and-memory`**
  - **Chapters:**
    1. primitives are copied, objects are shared: two names, one object;
    2. shallow copies (spread, `Object.assign`, `Array.from`) vs deep copies with `structuredClone`, and what `structuredClone` cannot copy;
    3. `Object.freeze` (shallow, at run time) vs `readonly`, `ReadonlyArray` and `as const` (deep or not, at compile time only);
    4. reachability and the garbage collector as an idea, and `WeakMap` for data attached to objects;
    5. extra: function arguments are passed by sharing, and mutating a parameter.
  - **Traps:** a default options object mutated by one caller. **Incidents:** a log of two requests seeing each other's data through a shared module-level object.
  - **See it in:** no Lambdaria link. Compare: ownership and `Clone` in Rust (the C1 island `ownership`).
  - **Reference:** MDN "structuredClone() global function", "Object.freeze()", "Memory management", "WeakMap"; TS Handbook "Object Types" (readonly).
- [ ] **4.4 · 04 `js-runtime-validation`**
  - **Chapters:**
    1. `JSON.parse` returns `any`: treat external data as `unknown`;
    2. validating with a Zod schema, reading its error, and `z.infer` for the type;
    3. `satisfies` vs an annotation, for configuration objects;
    4. branded types for ids that must not mix;
    5. extra: where the boundary is (HTTP bodies, environment variables, files, the database), and validating once there.
  - **Traps:** a typed function fed unvalidated JSON. **Incidents:** a log of a `NaN` total from a field that arrived as a string.
  - **See it in:** no Lambdaria link. Compare: serde's typed decoding in `crates/shared/src/protocol.rs`.
  - **Reference:** TS Handbook "Everyday Types" (type assertions); TypeScript 4.9 release notes ("The satisfies Operator"); Zod docs "Basic usage".
  - **Prerequisites:** 4.1, 4.2.
- [ ] **4.5 · boss `js-any-escape`.** It requires 4.1–4.4.

#### Task 5 · Island 3 `js-collections`

- [ ] **5.1 · 01 `js-arrays-and-iteration`**
  - **Chapters:**
    1. `map`, `filter`, `find`, `findLast`, `some`, `every`, `flatMap`;
    2. `reduce`, and when a loop reads better;
    3. mutating vs copying methods: `sort` vs `toSorted`, `reverse` vs `toReversed`, `splice` vs `toSpliced`, `with`; the default `sort` compares strings (`[10, 9, 1]`);
    4. the iteration protocol and generators (`function*`, `yield`, lazy sequences);
    5. extra: `Array.from`, sparse arrays, and `at(-1)`.
  - **Traps:** a numeric `sort` without a comparator. **Incidents:** a leaderboard reordered for every caller after one `sort`.
  - **See it in:** `tools/atlas/export.mjs` (`readdirSync(...).filter(...).sort()` to get a stable order).
  - **Reference:** MDN "Array", "Array.prototype.sort()", "Iteration protocols", "function*".
- [ ] **5.2 · 02 `js-maps-sets-and-objects`**
  - **Chapters:**
    1. `Map` vs a plain object as a dictionary: key types, `size`, prototype keys;
    2. key equality (SameValueZero) and object keys by identity;
    3. order: insertion order in `Map` and `Set`, integer-like keys first in objects;
    4. `Set` and its methods (`union`, `intersection`, `difference`), `Object.groupBy`, `Map.groupBy`, `Object.entries` and `fromEntries`, `Record<K, V>` in TypeScript;
    5. extra: `WeakSet`, and choosing a collection.
  - **Traps:** an object used as a map with a `"__proto__"` or `"constructor"` key from input (`nature = "security"`). **Incidents:** a cache that never hits because its keys are new objects each time.
  - **See it in:** no Lambdaria link. Compare: `BTreeMap` and `BTreeSet` in `crates/shared/src/progress.rs`.
  - **Reference:** MDN "Map", "Set", "Object.groupBy()", "Keyed collections"; TS Handbook "Utility Types" (Record).
- [ ] **5.3 · 03 `js-generics`**
  - **Chapters:**
    1. generic functions and inference of type arguments;
    2. constraints with `extends`, and `keyof` with indexed access (`T[K]`);
    3. generic types and classes (a typed cache, a result type);
    4. variance in practice: why `string[]` is assignable to `readonly unknown[]` but a mutable array of a subtype is unsound, and method vs property syntax (type-check mode);
    5. extra: when not to use a generic (one use site, `any` in disguise).
  - **Traps:** a generic constrained too loosely that hides a missing property. **Incidents:** a log of a wrong field name typed as a string instead of `keyof`.
  - **See it in:** no Lambdaria link. Compare: the `T: Serialize` helpers in `crates/shared/src/protocol.rs`.
  - **Reference:** TS Handbook "Generics", "Keyof Type Operator", "Indexed Access Types".
  - **Prerequisite:** 4.2.
- [ ] **5.4 · 04 `js-utility-and-mapped-types`**
  - **Chapters:**
    1. `Partial`, `Required`, `Pick`, `Omit`, `Readonly`, `ReturnType`, `Parameters`, `Awaited`;
    2. mapped types and key remapping with `as`;
    3. conditional types and `infer`;
    4. template literal types for event names and routes;
    5. extra: keeping types readable, and when a plain interface is better.
  - **Traps:** a hand-copied type that drifted from its source. **Incidents:** a log of an update that cleared fields because `Partial` was used for a full replace.
  - **See it in:** no Lambdaria link.
  - **Reference:** TS Handbook "Utility Types", "Mapped Types", "Conditional Types", "Template Literal Types".
  - **Prerequisite:** 5.3.
- [ ] **5.5 · boss `js-mutating-sort`.** It requires 5.1–5.4.

#### Task 6 · Island 4 `js-errors`

- [ ] **6.1 · 01 `js-exceptions-and-error-objects`**
  - **Chapters:**
    1. `throw`, an uncaught error, the stack trace and exit code 1; throwing a string and the stack it loses;
    2. `Error` subclasses, `name`, and `cause`;
    3. `try`/`catch`/`finally`, and `catch (e)` as `unknown` in strict TypeScript: narrowing with `instanceof`;
    4. `using` and `Symbol.dispose` for cleanup, and `AggregateError`;
    5. extra: errors as return values for expected failures (`Number.parseInt` gives `NaN`, `Map.get` gives `undefined`).
  - **Traps:** a `catch` that logs and continues with half-done work. **Incidents:** a log with an error rethrown without its cause; a file handle never closed.
  - **See it in:** `tools/atlas/export.mjs` (its `fail` helper and exit codes). Compare: `ExitCode` in `crates/content/src/main.rs`.
  - **Reference:** MDN "Error", "Error: cause", "try...catch", "using"; Node.js docs "Errors".
- [ ] **6.2 · 02 `js-async-errors`**
  - **Chapters:**
    1. a rejected promise, `.catch`, and `await` inside `try`;
    2. a missing `await`: the error escapes the `try`;
    3. unhandled rejections end the process (exit code 1, the real stderr), and `process.on('unhandledRejection')` only for logging;
    4. `Promise.all` vs `Promise.allSettled` for partial failure;
    5. extra: `await using` and `Symbol.asyncDispose`.
  - **Traps:** a `forEach` with an `async` callback. **Incidents:** a crash log from an unhandled rejection in a fire-and-forget call.
  - **See it in:** `tools/dev/chat-bot.mjs` (top-level `await` around `fetch`).
  - **Reference:** MDN "Using promises", "async function", "Promise.allSettled()"; Node.js docs "Process" (`unhandledRejection`), "Command-line API" (`--unhandled-rejections`).
  - **Prerequisite:** 6.1.
- [ ] **6.3 · 03 `js-error-modeling`**
  - **Chapters:**
    1. a Result-style discriminated union for a domain operation;
    2. domain errors vs bugs: what returns, what throws;
    3. mapping errors at a boundary (an HTTP status, a message) and keeping the cause;
    4. collecting many validation errors instead of stopping at the first;
    5. extra: error messages without secrets, and stable error codes.
  - **Traps:** an error message that includes a password or token (`nature = "security"`). **Incidents:** a log whose cause chain is cut at the top.
  - **See it in:** no Lambdaria link. Compare: `load_tree` collecting `Vec<ContentError>` (`crates/content/src/lesson.rs`, `crates/content/src/error.rs`).
  - **Reference:** TS Handbook "Narrowing" (discriminated unions); MDN "Error: cause".
  - **Prerequisite:** 4.2.
- [ ] **6.4 · boss `js-unhandled-rejection`.** It requires 6.1–6.3.

#### Task 7 · Island 5 `js-event-loop`

- [ ] **7.1 · 01 `js-event-loop-and-tasks`**
  - **Chapters:**
    1. one thread, one call stack: run-to-completion;
    2. tasks and microtasks: `setTimeout`, promise jobs and `queueMicrotask`, in their fixed order;
    3. Node's extras: `process.nextTick`, `setImmediate`, the libuv phases, and the one order that is not fixed (timer vs immediate from the main module), explained, never printed;
    4. blocking the loop: a synchronous loop that delays a timer, shown by order, not time;
    5. extra: a microtask loop that starves I/O.
  - **Traps:** a CPU-heavy loop inside a request handler. **Incidents:** a latency log where one synchronous `JSON.parse` of a huge body stalls every request.
  - **See it in:** no Lambdaria link. Compare: the Tokio runtime and `spawn_blocking`, and Lambdaria's server tasks in `crates/server/src/ws.rs`.
  - **Reference:** Node.js docs "The Node.js Event Loop" (Learn), "Timers", "Process" (`nextTick`); MDN "JavaScript execution model", "Using microtasks in JavaScript with queueMicrotask()".
- [ ] **7.2 · 02 `js-promises-and-async-await`**
  - **Chapters:**
    1. promise states, `then` chains, and `async` functions return promises;
    2. sequential vs parallel awaits, and `Promise.all`;
    3. `Promise.race` and `Promise.any`, and `Promise.withResolvers`;
    4. a concurrency limit for many tasks (a small pool written in the lesson);
    5. extra: callbacks to promises with `util.promisify`, and `node:` promise APIs.
  - **Traps:** an `await` inside a loop over independent calls. **Incidents:** a log of a database flooded by 10,000 parallel queries.
  - **See it in:** `tools/worldmap/bake.mjs` (polling with a promise-based `sleep`).
  - **Reference:** MDN "Using promises", "Promise", "async function"; Node.js docs "Util" (`promisify`).
  - **Prerequisites:** 6.2, 7.1.
- [ ] **7.3 · 03 `js-cancellation-and-timeouts`**
  - **Chapters:**
    1. `AbortController` and `AbortSignal`: abort, `aborted`, `reason`;
    2. `AbortSignal.timeout` and `AbortSignal.any`, with the 20× margin rule;
    3. passing a signal down: `fetch` to a local server, `node:timers/promises`, and your own functions;
    4. cleaning up on abort (listeners, timers, half-done work);
    5. extra: `EventTarget` and `once`, and why a `Promise` itself cannot be cancelled.
  - **Traps:** a timeout that rejects but leaves the work running. **Incidents:** a log of calls to a slow dependency piling up without a timeout.
  - **See it in:** no Lambdaria link. Compare: the timeouts and limits in `crates/server/src/limit.rs`.
  - **Reference:** MDN "AbortController", "AbortSignal: timeout() static method", "AbortSignal: any() static method"; Node.js docs "Timers" (Timers Promises API), "Globals" (AbortController).
  - **Prerequisite:** 7.2.
- [ ] **7.4 · 04 `js-workers-and-streams`**
  - **Chapters:**
    1. `worker_threads` in one file (`isMainThread`, `new Worker(new URL(import.meta.url))`), messages, results printed in order by the main thread;
    2. transfer vs copy, `SharedArrayBuffer` and `Atomics`;
    3. Node streams: readable, writable, transform; backpressure and the `false` from `write`;
    4. `pipeline` from `node:stream/promises`, and `for await` over a stream;
    5. extra: web streams in Node, and when to use a child process instead.
  - **Traps:** a `write` loop that ignores backpressure. **Incidents:** memory growth while piping a large file to a slow client.
  - **See it in:** `tools/worldmap/bake.mjs` (a child process with `spawn`). Compare: rooms as tasks with a channel (`crates/server/src/room.rs`, ADR 010).
  - **Reference:** Node.js docs "Worker threads", "Stream", "Backpressuring in Streams" (Learn); MDN "SharedArrayBuffer", "Atomics".
  - **Prerequisite:** 7.2.
- [ ] **7.5 · boss `js-starved-loop`.** It requires 7.1–7.4.

#### Task 8 · Island 6 `js-backend`

- [ ] **8.1 · 01 `js-node-http`**
  - **Chapters:**
    1. a `node:http` server on `127.0.0.1` port `0`, called with `fetch`, then closed;
    2. requests and responses as streams: reading a JSON body with a size limit, `res.end`;
    3. status codes, headers and `Content-Type`, and a 404 route by hand;
    4. what a framework adds (routing, validation, serialization, errors, tests), seen from the hand-written server;
    5. extra: keep-alive and `server.close` vs open connections.
  - **Traps:** a handler that never ends the response on an error path. **Incidents:** a log of requests hanging until the client times out.
  - **See it in:** `tools/dev/chat-bot.mjs` (Node's `fetch` against the local server). Compare: Lambdaria's Axum routes in `crates/server/src/content/routes.rs`.
  - **Reference:** Node.js docs "HTTP", "Anatomy of an HTTP Transaction" (Learn); MDN "HTTP response status codes".
  - **Prerequisites:** core `http-rest`; 6.2, 7.2.
- [ ] **8.2 · 02 `js-fastify-routes-and-schemas`**
  - **Chapters:**
    1. a Fastify app, routes and `inject()` (no port);
    2. JSON Schema validation of params, query and body, and the 400 it returns;
    3. response schemas: fast serialization, and fields not in the schema are dropped;
    4. plugins and encapsulation, hooks (`onRequest`, `preHandler`), and `setErrorHandler`;
    5. extra: typing routes in TypeScript (generic route options), and where Zod fits next to JSON Schema.
  - **Traps:** a response without a schema that leaks a password hash (`nature = "security"`). **Incidents:** a 500 log from an error handler that rethrows.
  - **See it in:** no Lambdaria link. Compare: Axum extractors and rejections in `crates/server/src/content/routes.rs`.
  - **Reference:** Fastify docs "Routes", "Validation and Serialization", "Plugins", "Hooks", "Errors", "Testing", "TypeScript".
  - **Prerequisites:** 4.4, 8.1.
- [ ] **8.3 · 03 `js-postgres-with-pg`**
  - **Chapters:**
    1. `Pool` vs `Client`, connecting with `DATABASE_URL`, and `pool.query`;
    2. parameterized queries (`$1`) vs SQL built with template literals, and SQL injection;
    3. transactions on one checked-out client: `BEGIN`, `COMMIT`, `ROLLBACK`, `release` in `finally`;
    4. types: `bigint` and `numeric` arrive as strings, `timestamptz` as `Date`, and parsing them on purpose;
    5. extra: pool size vs the database's limit, and migrations as an idea (versioned SQL files).
  - **Traps:** a query built with a template literal from input (`nature = "security"`). **Incidents:** a pool exhausted by clients never released; a half-written change after an error between two queries.
  - **See it in:** no Lambdaria link. Compare: `crates/server/src/db.rs` and `crates/server/migrations/` (ADR 022).
  - **Reference:** node-postgres docs "Pooling", "Queries", "Transactions", "Data Types".
  - **Prerequisites:** core `relational-sql` and `transactions-acid`; 6.1, 7.2.
- [ ] **8.4 · 04 `js-websockets-and-operations`**
  - **Chapters:**
    1. a `ws` server on loopback and Node's built-in `WebSocket` client, messages as JSON;
    2. broadcasting to a room, `bufferedAmount`, and dropping clients that fall behind;
    3. ping/pong heartbeats and closing dead connections;
    4. Fastify's logger (pino) with redaction, and `@fastify/rate-limit`;
    5. extra: graceful shutdown on `SIGTERM`: stop accepting, drain, close the pool.
  - **Traps:** logging the `authorization` header (`nature = "security"`). **Incidents:** a log where one slow client stalls a broadcast.
  - **See it in:** `tools/dev/chat-bot.mjs` (a WebSocket client of Lambdaria's own server). Compare: `crates/server/src/ws.rs`, `room.rs` and `limit.rs`.
  - **Reference:** ws README ("Usage examples", "How to detect and close broken connections"); Fastify docs "Logging"; `@fastify/rate-limit` README; Node.js docs "Process" (signal events).
  - **Prerequisites:** 7.3, 8.2.
- [ ] **8.5 · boss `js-dangling-connection`.** It requires 8.1–8.4.

#### Task 9 · Island 7 `js-tooling`

- [ ] **9.1 · 01 `js-npm-and-packages`**
  - **Chapters:**
    1. `package.json`: `dependencies` vs `devDependencies`, `scripts`, `engines`, `type` (shown, not run);
    2. semver ranges, `package-lock.json` and `npm ci` vs `npm install`;
    3. module resolution: `node_modules`, `exports` and `imports` fields, ES modules vs CommonJS and `createRequire` (a runnable example with built-ins);
    4. install scripts, typosquatting and the supply chain: `--ignore-scripts`, provenance and `npm audit` as ideas;
    5. extra: workspaces and publishing as an idea.
  - Examples that run use `node:module` and built-ins; npm commands and files are shown without an output (Global Constraints).
  - **Traps:** a `*` or `latest` dependency. **Incidents:** a CI log broken by a dependency that changed under a caret range without a lockfile.
  - **See it in:** `tools/atlas/export.mjs` (`createRequire` to load CommonJS data files from an ES module). Compare: `Cargo.lock` (ADR 001) and the pinned lock of the JS/TS examples in `crates/content/data/js-ts-examples/` (Task 1).
  - **Reference:** npm docs "package.json", "package-lock.json", "npm-ci"; Node.js docs "Modules: Packages", "Modules: node:module API".
- [ ] **9.2 · 02 `js-node-test`**
  - **Chapters:**
    1. `node:test` and `node:assert/strict`: a first test file and the spec report (test mode);
    2. `describe`/`it`, `deepStrictEqual`, `throws` and `rejects`;
    3. a failing test and reading its diff;
    4. async tests, `t.plan`, subtests, `only` and `skip`;
    5. extra: coverage with `--experimental-test-coverage` as an idea, and why Vitest and Jest exist.
  - **Traps:** a test with no assertion. **Incidents:** a CI log where a test passed because its promise was not awaited.
  - **See it in:** no Lambdaria link. Compare: `crates/content/tests/`.
  - **Reference:** Node.js docs "Test runner", "Assert".
- [ ] **9.3 · 03 `js-mocks-timers-and-fakes`**
  - **Chapters:**
    1. `mock.fn` and `mock.method`, call counts and arguments;
    2. `mock.timers`: a 10-second timeout that takes no real time;
    3. an injected clock and fakes behind an interface vs mocking a module;
    4. testing Fastify routes with `inject()` inside `node:test`;
    5. extra: the causes of flaky tests (shared state, real time, order).
  - **Traps:** a test that sleeps for real. **Incidents:** a flaky test log caused by a module-level clock shared between tests.
  - **See it in:** no Lambdaria link. Compare: the injected clock in `crates/server/src/clock.rs` and `KeySource` in `crates/server/src/receipt.rs`.
  - **Reference:** Node.js docs "Test runner" (Mocking, Timers); Fastify docs "Testing".
  - **Prerequisites:** 7.3, 8.2, 9.2.
- [ ] **9.4 · 04 `js-lint-format-and-config`**
  - **Chapters:**
    1. ESLint's flat config (the runner's `eslint.config.js`, shown) and a first finding (lint mode);
    2. typed linting with typescript-eslint: `no-floating-promises` and `no-misused-promises`;
    3. Prettier `--check`, and formatting in CI instead of in review;
    4. stricter compiler options: `noUncheckedIndexedAccess` and `exactOptionalPropertyTypes` (type-check mode);
    5. extra: a CI pipeline (format, lint, type-check, test), emitting builds and bundlers as ideas, and TypeScript 7's native compiler as an idea.
  - **Traps:** a blanket `eslint-disable` at the top of a file. **Incidents:** a CI log failing on a new lint rule after an unpinned upgrade.
  - **See it in:** no Lambdaria link. Compare: `.github/workflows/ci.yml` (fmt, clippy with `-D warnings`, test, build).
  - **Reference:** ESLint docs "Configuration Files"; typescript-eslint docs "Linting with Type Information", "no-floating-promises"; Prettier docs "CLI"; TSConfig Reference "noUncheckedIndexedAccess", "exactOptionalPropertyTypes".
  - **Prerequisite:** 6.2.
- [ ] **9.5 · boss `js-floating-promise`.** It requires 9.1–9.4.

#### Task 10 · Island 8 `js-runtime`

- [ ] **10.1 · 01 `js-v8-pipeline`**
  - **Chapters:**
    1. from source to bytecode: parsing and Ignition, shown with bytecode mode (or explained with a `text` block if that mode was dropped in Task 1);
    2. the optimizing tiers (Sparkplug, Maglev, TurboFan) and feedback, as an idea;
    3. deoptimization, shown deterministically with `--allow-natives-syntax` (`%PrepareFunctionForOptimization`, `%OptimizeFunctionOnNextCall`, then a changed argument type) where its status output is stable;
    4. warm-up and why a first measurement lies (no timing is printed);
    5. extra: why micro-benchmarks mislead, and profiling with `--cpu-prof` as an idea.
  - **Traps:** a micro-benchmark run once, cold. **Incidents:** a "regression" log that was only a cold start.
  - **See it in:** no Lambdaria link. Compare: the `.wasm` size step of `.github/workflows/ci.yml` (ADR 037), the same habit of measuring what ships.
  - **Reference:** V8 blog "Ignition and TurboFan" ("Launching Ignition and TurboFan"), "Sparkplug", "Maglev"; Node.js docs "Command-line API" (V8 options).
  - **Prerequisite:** 3.3.
- [ ] **10.2 · 02 `js-hidden-classes-and-inline-caches`**
  - **Chapters:**
    1. object shapes: `%HaveSameMap` on objects built in the same and in a different property order;
    2. adding properties later, `delete`, and dictionary mode;
    3. inline caches: monomorphic vs polymorphic call sites, as an idea backed by the shapes above;
    4. array element kinds (packed integers, doubles, generic, holey), shown where `%` natives give a stable answer;
    5. extra: classes with every field initialized in the constructor as the simple rule.
  - **Traps:** a `delete` in a hot path. **Incidents:** a profile log of a function that slowed after receiving objects of many shapes.
  - **See it in:** no Lambdaria link. Compare: Rust structs with a fixed layout (the C1 master on memory layout in `rust/performance`).
  - **Reference:** V8 blog "Fast properties in V8", "Elements kinds in V8"; MDN "delete".
  - **Prerequisite:** 10.1.
- [ ] **10.3 · 03 `js-memory-and-gc`**
  - **Chapters:**
    1. the heap, young and old generations, and the Orinoco collector as an idea;
    2. common leaks: an unbounded `Map` cache, closures that keep large objects, listeners and timers never removed, shown by counting what stays reachable (sizes, listener counts), never by memory numbers;
    3. `WeakRef` and `FinalizationRegistry`, and why finalizers are not cleanup (a `global.gc()` example only where its output is stable, else explained);
    4. heap snapshots, `--max-old-space-size` and `--heapsnapshot-near-heap-limit` as ideas;
    5. extra: `Buffer` and memory outside the V8 heap.
  - **Traps:** an `EventEmitter` listener added on every request. **Incidents:** a `MaxListenersExceededWarning` log; an out-of-memory crash log from an unbounded cache.
  - **See it in:** no Lambdaria link. Compare: bounded structures in `crates/server/src/limit.rs`.
  - **Reference:** V8 blog "Trash talk: the Orinoco garbage collector"; MDN "Memory management", "WeakRef", "FinalizationRegistry"; Node.js docs "Events" (`setMaxListeners`), "Diagnostics: Memory" (Learn).
  - **Prerequisite:** 4.3.
- [ ] **10.4 · 04 `js-browser-and-web-apis`**
  - **Chapters:**
    1. the browser's event loop and rendering (tasks, microtasks, `requestAnimationFrame`, layout and paint), conceptual, no executed example;
    2. the DOM and events (tree, `addEventListener`, bubbling, delegation), conceptual, with `javascript` snippets without an output;
    3. the Web APIs Node shares: `fetch`, `URL`, `EventTarget`, `structuredClone`, web streams, `TextEncoder`, run in Node;
    4. libuv's thread pool (`fs`, `crypto`, `dns.lookup`) vs the event loop, with `UV_THREADPOOL_SIZE` as an idea;
    5. extra: what runs where (browser, Node, edge runtimes) and how to tell from an API's docs.
  - **Traps:** browser-only code (`window`, `document`) imported by a server module. **Incidents:** a server crash log `ReferenceError: window is not defined`.
  - **See it in:** the design references in `docs/superpowers/specs/assets/` (for example `top-down-village.html`): browser JavaScript drawing on a canvas, the prototype that Lambdaria's Rust client reimplements.
  - **Reference:** MDN "Introduction to the DOM", "Event bubbling", "Window: requestAnimationFrame() method", "JavaScript execution model"; Node.js docs "Globals", "Don't Block the Event Loop (or the Worker Pool)" (Learn).
  - **Prerequisite:** 7.1.
- [ ] **10.5 · boss `js-shape-shifter`.** It requires 10.1–10.4.

### Tasks 11–34 and 37–41: JS/TS variants of the core (Conteúdo; QA Conteúdo)

The format already exists (ADR 035, C1 Tasks 3 and 4), so these need only Task 1 on `main`. They start after island 8 (Task 10) is merged, so the track is complete first (choice 6). One task is one batch of 3–5 masters of one core island, in the core's order, as one PR pair. Bound chapters come from `docs/content-tagging-c0.md`.

**Procedure (every batch):**
- [ ] **Step 1: Neutral chapters.**
  - For each Java code block of an `example` or `idea` file, add a `typescript` variant in PT and EN, with its own file name, command and deps (pin names), its real output, and notes on the same teaching lines (ADR 035: `[[chapters.files.variants]]` with `track = "js-ts"`, and an info string `typescript name=<file>`). Core variants are TypeScript, as the track is from island 2 on.
  - The TypeScript program teaches the same point, in idiomatic TypeScript (Review Focus 6). It does not need the Java one's line count. PT and EN copies have the same line count as each other.
  - A Java example about a JVM-only fact (GC tuning flags, `BigDecimal` scale rules) gets the JS/TS way of the same idea, not a port of the JVM API; where no JS/TS counterpart teaches the point, the block gets no variant and the existing notice shows.
  - Blocks in `sql`, `yaml`, `bash` and other non-track languages are shown to every track and get no variant.
  - A core example whose needs are not in the pin table (for example CORS headers or password hashing) uses Node's built-ins (`node:crypto` `scrypt`, `timingSafeEqual`, hand-written headers) when that teaches the same point, or waits for a Dev pin PR. The Tech Lead checks the batch's deps and files the pin PR before delegating the batch.
- [ ] **Step 2: Language-bound chapters.** Write a JS/TS chapter variant (ADR 035: `[[chapters.variants]]`, a `# Title {track=js-ts}` heading): own title, summary, idea, examples, notes and slots, about the JS/TS way of doing the same thing. Examples:
  - money as integer minor units or `bigint`, never floats, and `Intl.NumberFormat` with an explicit locale;
  - the N+1 chapter with `pg`: a query per row in a loop vs one query with `= ANY($1)` or a join (no ORM, decision 6);
  - `number` vs `bigint` for the rolling-hash and bit chapters (32-bit bitwise operators on a 64-bit float);
  - `Map`, `Set` and the missing heap and deque (a small one written in the lesson) for the collections chapters;
  - the event loop and worker threads next to Java threads for the concurrency chapters.

  Its questions are new ids tagged `js-ts`.
- [ ] **Step 3: Quiz.**
  - Every question, trap and incident with Java code gets a same-id `js-ts` variant (ADR 035), in PT and EN, with `name` set where the file name differs.
  - A question tagged `java` only because its code is SQL, YAML or shell, and which needs no Java to answer, may have been retagged `neutral` in C1–C3. If none has reached that batch, the retag is done here, listed in the PR with its reason, and the others reuse it.
- [ ] **Step 4:** Run `run-examples --track js-ts --only core/<island>` (PT and EN), `check content`, `check-quiz` (per track, no baseline writes) and `pair`.
- [ ] **Step 5: Commits.** `feat(content): core <island> <NN–NN> in JS/TS` in each repository.

**Done when (every batch):**
- All CIs are green, and the per-track gap and length checks for `js-ts` pass with no baseline entry.
- QA Conteúdo plays one chapter of the batch on staging as a JS/TS account and as a Java account. The JS/TS account sees the TypeScript file names, code and questions. The Java account sees no change. Where the batch's core masters already have Rust, Kotlin or Python variants, those accounts see no change either.
- QA Conteúdo reviews the `pair` sample.
- Not visual.
- If a batch's PR goes over about 30k words, the Tech Lead splits it before delegating.

| Task | Core island | Masters (NN) | Bound chapters to write in JS/TS | Notes |
|---|---|---|---|---|
| 11 | Networking + AI | networking 01–03, ai 01–02 | 2 (networking 02, 03) | first batch: the Tech Lead reviews it before the next starts |
| 12 | Algorithms | 01–04 | about 7 (`algo-java`, `algo-binary-search`, `algo-memory`) | `algo-java` follows C1 open question 2; midpoint with `>>> 1`, object overhead in V8 |
| 13 | Algorithms | 05–08 | about 4 | `algo-recursion`: no tail calls in V8, the stack size; `algo-hash`: `Map` hashing |
| 14 | Algorithms | 09–12 | 0 | |
| 15 | Algorithms | 13–15 | about 4 (`algo-concurrent`) | the event loop and workers next to Java threads |
| 16 | Algorithms | 16–17 | about 6 (`algo-rolling-hash`, `algo-collections`) | `bigint` vs `number`; no built-in heap or deque |
| 17 | Algorithms | 18–21 | 0 | |
| 18 | Algorithms | 22–25 | about 6 (`coding-bits`, `coding-practical-java`) | 32-bit bitwise operators, `>>>` |
| 19 | Delivery | 01–05 | about 3 (`testing`, `containers-12-factor`) | `testing` uses `node:test`; containers with `npm ci` |
| 20 | Delivery | 06–09 | 0 | |
| 21 | Data | 01–04 | about 6 (`transactions-acid`, `orm-jpa-n1`) | the JS/TS N+1 chapter uses `pg` |
| 22 | Data | 05–08 | about 1 | |
| 23 | HTTP & Security | 01–05 | 0 | |
| 24 | HTTP & Security | 06–10 | 1 (`cors-csp`) | CORS and CSP headers in Fastify by hand, or `@fastify/cors` after a pin PR |
| 25 | Scale & Observability | 01–03 | 2 | |
| 26 | Scale & Observability | 04–06 | 1 | |
| 27 | Architecture | 01–04 | 0 | |
| 28 | Architecture | 05–08 | 1 (`real-time`) | `ws` |
| 29 | Architecture | 09–11 | 0 | |
| 30 | Fintech | 01–04 | about 4 (`fin-money`) | minor units, `bigint`, `Intl.NumberFormat` |
| 31 | System Design | 01–04 | 0 | |
| 32 | System Design | 05–08 | 0 | |
| 33 | Career | 01–05 | 0 | |
| 34 | Career | 06–09 | 2 (`project-service`, `project-platform`) | Fastify services |
| 37 | Networking + AI | networking 04, ai 03–05 | 0 | `Map` keeps insertion order, but the tokenizer breaks ties by sorted key: sort first; `toFixed` for the printed numbers |
| 38 | Architecture | 14–17 | 0 | structural interfaces for the ports; object literals can be adapters |
| 39 | Architecture | 18–20 | 0 | classes behind one interface for the sealed type (the example teaches polymorphism, so no `switch` on a tag); durable steps as functions |
| 40 | Data | 09–12 | 0 | `Map` for state; numeric keys of a plain object come out in ascending order, not insertion order |
| 41 | Delivery + Scale & Observability | delivery 10, scale-observability 07–08 | 0 | hand-written doubles as object literals, no mocking; `Intl.NumberFormat` with an explicit locale for the grouped numbers |

**Tasks 37–41** cover the core masters with Java code that no batch above lists, because the core grew after the table was written. They keep new numbers so that no existing task changes its number; they run after Task 34 and before the close (Task 36). None of these masters has a language-bound chapter on `main` on 2026-12-24, and their Java examples use only the JDK, so no batch is expected to need a pin PR.

**No variant needed:** `http-security` 11–13, `architecture` 12–13, `career` 10–12 and `linux` 01–08 have no Java code and no question tagged `java` on `main` on 2026-12-24, so they get no variant.

The counts are read from the C0 tagging table, as in C1–C3. The Conteúdo bot confirms them at the start of each batch.

**Reference:** none (content only). The study note for these tasks points to ADR 035.

### Task 35: JS/TS highlighter in the client IDE (Dev; visual: QA Lambdaria + Designer)

**Gate:** C1 Task 68 (the Rust highlighter) is merged, so the tokenizer tables and their shape are settled once (C3 Task 66 reuses them too). It may run any time after that, in parallel with the content; nothing in C4 waits for it. Until it merges, JS/TS code shows as plain text, which is the current behavior for unknown languages.

**Files:** `crates/client/src/ui/ide/highlight.rs` and its tests (and the module comment that lists the colored languages).

**Behavior:**
- `"javascript"`, `"js"`, `"typescript"` and `"ts"` map to one tokenizer with a TypeScript keyword set on top of the JavaScript one: keywords (including contextual ones such as `type`, `interface`, `satisfies`, `as`, `readonly`, `keyof` treated as keywords), `//` line comments and `/* */` block comments, single- and double-quoted strings, template literals across lines (the `${…}` parts may stay string-colored; full nesting is not required), numbers with `_`, `n` (`bigint`) and `0x`/`0b`/`0o` prefixes, decorators (`@name`) as annotations, and `true`, `false`, `null`, `undefined` as keywords.
- A `/` that starts a regular expression literal vs a division is told apart by the simple rule "after an operator, `(`, `,`, `=`, `:`, `[`, `!`, `&`, `|`, `?`, `{`, `}`, `;` or a keyword, it is a regex"; a wrong guess only miscolors one line.
- It uses the existing token classes and colors (`Kind`), so no new color is introduced.
- The tokenizer is written as data (a keyword table and `Rules` flags), reusing the existing scanner where possible.

- [ ] **Step 1: Failing tests.**
  - `js_keywords`;
  - `ts_contextual_keywords`;
  - `js_line_and_block_comments`;
  - `js_template_literal_spans_lines`;
  - `js_regex_literal_vs_division`;
  - `js_bigint_and_prefixed_numbers`;
  - `ts_decorator_is_annotation`;
  - `unknown_lang_stays_plain`.
- [ ] **Step 2:** Implement, then measure `gzip -9` of the release `.wasm` and state the growth in the PR (ADR 037: ceiling 1,048,576 B).
- [ ] **Step 3: Commit.** `feat(client): JavaScript and TypeScript syntax highlighting in the IDE`

**Done when:**
- The tests pass, and the `.wasm` is within the ADR 037 ceiling, with its growth stated.
- QA Lambdaria and the Designer approve the same head. The Designer compares screenshots of one TypeScript example and one Java example on staging with the M3 IDE reference. If the diff fits the lean-review rule (about 50 lines, client only), QA is skipped and only the Designer reviews, and the PR says so.

**Rust Book:** ch. 6, 8, 13.

### Task 36: Close C4 (Conteúdo for the docs PR; QA Conteúdo runs the checklist)

**Gate:** every core batch (Tasks 11–34 and 37–41) is merged. A core master with Java code that joined the core since then and is in no batch gets one first.

**Files:**
- Create `docs/manual-tests/c4-js-ts-track.md`, the checklist below, rerun by QA Conteúdo whenever JS/TS content changes.
- Update `content/README.md` (tree), `CHANGELOG.md`, `AGENTS.md` (if the layout table names tracks) and `docs/adr/README.md` (if the ADR 034 row text changed).
- Update `docs/superpowers/plans/2026-12-03-roadmap.md`: row 7 gains "C4 · JS/TS: done", keeps the owner's track order (Go next), and links the manual test.

**Staging checklist (QA Conteúdo, on the recorded SHA):**
- `/health` shows `"content":"ok"` with the new version.
- The catalog shows the JS/TS tab with 8 islands in PT and in EN. Island 1 is open and islands 2–8 are locked for a new account.
- **A guest**, in PT and in EN:
  - plays a `js-fundamentals` chapter with a trap, an incident and every question type;
  - keeps it after a reload;
  - fights `js-loose-equality` (generic figure).
- **An account on the JS/TS track:**
  - beats `js-loose-equality`, and `js-typescript` opens;
  - plays one chapter in `js-event-loop` and one in `js-backend`, opened through the debug route or a seeded progress as the M3 checklist does;
  - plays a conceptual DOM chapter in `js-browser-and-web-apis` and sees its code without a run button or output;
  - opens a core master with a bound chapter (`fin-money`) and sees the JS/TS chapter variant, TypeScript file names and commands, and JS/TS questions;
  - gets a JS/TS variant in a spaced review;
  - sees JavaScript and TypeScript code colored in the IDE, if Task 35 is merged;
  - if M4 Task 17 is on staging: sails to `js-ts/js-fundamentals` from the dock, sees the generic island in the JS/TS biome (yellow sand, a lighthouse), and the masters on their spots.
- **Accounts on the Java, Rust, Kotlin and Python tracks** see the same core chapters exactly as before C4.
- The `.wasm` size is within the ceiling (ADR 037); apart from Task 35, C4 changes no client code.
- The M3 checklist (core and Java) and the C1–C3 checklists (`docs/manual-tests/c1-rust-track.md`, `c2-kotlin-track.md`, `c3-python-track.md`, if closed) still pass.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances.
  - `stats --content content --quiz ../lambdaria-quiz` reports the JS/TS track (8 islands, 31 masters, 155 chapters or the reconciled number, 8 bosses) in PT and EN.
  - Every JS/TS `output` and every core `typescript` variant is matched, and every TypeScript example passes `tsc`.
- [ ] **Step 2:** QA Conteúdo runs the checklist and records the SHA.
- [ ] **Step 3: Commit.** `docs: close C4 (JS/TS track)`

**Done when:**
- All CIs are green on `main`.
- The checklist passes on the recorded SHA.
- `deploy-staging` for the merge commit is green.

---

## Order and parallel work

C4 is an **active track** (the owner opened it on 2026-12-13). Five tracks are active at once: C1 Rust, C2 Kotlin, C3 Python, C4 JS/TS and C5 Go. The skeleton (Task 2) may go before the runner; the islands start as soon as Task 1 (the runner) is on `main`. Opening a track beyond these five stays the owner's call (cost of tokens).

**The Dev's queue.** Runner tasks go ahead of the Dev's milestone work (the "runner before content" rule), one at a time:
1. the task in progress, finished;
2. the **content-only CI path-filter task** (content PRs run only `check content`, `check-quiz` and the touched language's examples job);
3. **C2 Task 1** (Kotlin runner);
4. **C3 Task 1** (Python runner);
5. **C4 Task 1** (JS/TS runner), right after C3 Task 1 is merged;
6. **C5 Task 1** (Go runner), right after C4 Task 1 is merged;
7. back to the milestone;
8. C3 Task 66 and C4 Task 35 (highlighters) whenever C1 Task 68 has merged, between milestone tasks.

| Step | Code front (Dev; QA Lambdaria) | C4 content front (Conteúdo; QA Conteúdo) | Other active content fronts (C1, C2, C3, C5) |
|---|---|---|---|
| 1 | Path filter, C2 Task 1, C3 Task 1. | Task 2 (skeleton), right away: it is C4's open board row until Task 1 lands. No outputs, so it merges on its own. | Continue as planned. |
| 2 | C4 Task 1 (JS/TS runner), then its review. | Waits: no island starts before Task 1 is on `main`. | Continue. |
| 3 | Task 1 merged; `deploy-staging` green. Dev moves to C5 Task 1 (Go runner), then back to the milestone. | Task 3 (island 1) starts at once. | Continue. |
| 4 | Pin PRs only when a C4 batch needs a library (rare). Task 35 after C1 Task 68. | Tasks 3–10 (one island per PR), in order, then Tasks 11–34 and 37–41 (core variants). | Continue. |
| 5 | — | Task 36, after every core batch, with QA Conteúdo. | — |

**Rules:**
- **No JS/TS island starts before Task 1 is on `main`.** Before that, nothing would check its outputs.
- **Islands merge in order.** An island PR includes its boss, so the next island opens on staging as soon as the PR is merged and deployed.
- **QA Conteúdo order:** one PR pair at a time, oldest first across the active tracks. When several tracks have a pair waiting, they take turns, so no track starves. An island PR is larger than a master PR; QA Conteúdo may review it master by master (per commit) and post one verdict for both heads at the end.
- **Merge collisions.** The tracks' content PRs touch different folders, but all may touch `content/GLOSSARY.md`, `content/i18n.toml`, `content/README.md` and, in core batches, the same core masters. The second PR rebases after the first merges and reruns its checks; a core batch of one track never runs at the same time as another track's batch for the same core island.
- **A failed `deploy-staging` after a content merge comes first.** The author fixes it before anything else, and the Tech Lead tells the owner in the channel.
- **One open task per track.** The board (`lambdaria_tasks`) has one row per task. C4 content rows have `owner = Conteúdo` and titles starting with `C4 Task <n>:` (island tasks: `C4 Task 3: island 1 js-fundamentals`); the Conteúdo bot runs the active tracks in parallel, one subagent per track. Code rows have `owner = Dev`.

## Choices made where the spec is silent

Each choice is the simplest one and easy to undo. Each one is recorded in ADR 034's JS/TS section or in the content docs, where it applies.

1. **The track id is `js-ts`**, the id `Track::JsTs` already has in `crates/shared/src/content.rs` and `crates/shared/src/account.rs` (and that accounts already store). The folder is `content/js-ts/`, tags are `js-ts`, the CLI flag is `--track js-ts`, the varies key is `track = "js-ts"`, and the CI job is `js-ts-examples`. The Rust module is `js_ts.rs` because a module name cannot hold `-`.
2. **8 islands with 31 masters, 5 chapters each (4 + extra), one per curriculum topic of spec 7.2, in its order.** Spec 7.2's own islands for the track (event loop, Node, types, frameworks) are placed inside these 8, as "How spec 7.2's own islands fit" explains. `js-errors` has 3 masters, as in C1–C3.
3. **Every JS/TS island, master and boss id starts with `js-`** (`js-fundamentals`, `js-typescript`, `js-collections`, `js-errors`, `js-event-loop`, `js-backend`, `js-tooling`, `js-runtime`). `check content` requires island ids equal to their folder name and unique across the whole tree, and `fundamentals`, `errors`, `concurrency`, `backend` and `tooling` are Rust island ids. The prefix is `js-`, not `js-ts-`, because it is shorter and no other track will use it. No `js-` id exists on `main` (checked 2026-12-13). The client's island palettes are keyed by the bare island id (`crates/client/src/ui/pixel.rs`, `crates/client/src/render/boss.rs`); no JS/TS island id matches an entry there, so each gets a fallback hue picked from its id.
4. **Each boss has 8 attacks and 4 phase 2 items**, as in C1–C3. One boss per island.
5. **Staging shows the JS/TS tab with empty islands while C4 runs**, as C1–C3 did. Staging is pre-launch and allowlisted.
6. **Core variants come after the track.** The track is the JS/TS player's main path, and core batches collide with the other tracks' core batches on the same files; doing the track first keeps the content fronts apart for longer.
7. **PT code uses Portuguese identifiers in ASCII.** The C0 rule; ASCII also keeps file names, imports and stack traces portable.
8. **One Node install for the runtime and npm; one `package-lock.json` for the libraries.** npm ships with Node, so there is no second tool to pin, and `npm ci` checks every package's integrity against the lock.
9. **One `npm ci --ignore-scripts` install plus an import check, not one install per pin set.** npm hoists transitive packages, so isolating each example would need a lock per pin set. The runner instead rejects any import outside the example's pins before running it, which keeps each lesson's `deps` honest. `--ignore-scripts` means no package's install script runs in CI. Only permissive licenses are accepted in the lock.
10. **No benchmark library and no printed timings.** Performance examples print deterministic facts (bytecode, shapes, optimization status, counts), as C1–C3 did. Anything that varies goes into the varies list with a reason.
11. **The JS/TS runner is a dated section of ADR 034, not a new ADR.** ADR 034 already says the next tracks add a file under `run/`; a section keeps all runner rules in one place and avoids an ADR number clash with milestone work in flight.
12. **Package managers, bundlers and emitting builds are taught, not run.** Their commands and config files are shown without outputs. Running them per example would need the network and change with every release.
13. **The Atlas has no JavaScript or TypeScript material to convert.** The Atlas RPG (`~/Desktop/Projetos/Pessoal/Atlas`) is itself written in JavaScript, but has no JS/TS master or region; Node's event loop appears only as a comparison in its Spring WebFlux chapter, which is already Lambdaria's `java/spring` `spring-webflux`. The JS/TS track writes new, original masters, and `js-event-loop-and-tasks` may link `spring-webflux` as a cross-track reading.
14. **Merge order: the quiz PR first, then the public PR**, as in C1–C3.
15. **Conteúdo merges its own PR pairs** after QA Conteúdo approves both heads; the Dev merges Tasks 1 and 35 after their reviewers approve.
16. **Lessons cite MDN, the Node.js docs and the TypeScript Handbook by page title**, without quotes and without version-bound links. Library docs and V8 blog posts are cited the same way.
17. **"See it in" may point at Lambdaria's own JavaScript.** Unlike Kotlin and Python, Lambdaria has real JavaScript: the Node tools `tools/dev/chat-bot.mjs`, `tools/atlas/export.mjs`, `tools/atlas/leak-check.mjs` and `tools/worldmap/bake.mjs`, and the browser design references in `docs/superpowers/specs/assets/`. Tasks point at them as JavaScript, by path, without copying their code; Rust files are named only as comparisons. Every path in this plan exists on `main` as of 2026-12-13.
18. **No island map work.** JS/TS islands use the generic island and arena of M4 Task 17, in the JS/TS biome (yellow sand and a lighthouse, spec 6.1). An own JS/TS island map would be a Designer and Dev task added later only if the owner asks.
19. **One file per example.** The runner writes one module per example (plus the generated `package.json`), so multi-file packages are shown, not run, as C3 does.
20. **Core variants are TypeScript, not plain JavaScript.** The track is TypeScript from island 2 on, and the core comes after the track; one language per variant keeps the quiz variants and the IDE simple. A JS/TS variant carries `track = "js-ts"` and an info string `typescript`.
21. **The highlighter is part of this plan (Task 35)**, as in C3. It is small, waits on C1 Task 68's tokenizer shape, and never blocks content.
22. **One island per PR, with one commit per master and one for the boss.** The owner's rule makes the island the unit of delivery; per-master commits and per-master `pair` samples keep QA Conteúdo's review at the same depth as C1's one-master PRs.

## Decisions

Decided by the Tech Lead on 2026-12-13, under the owner's delegation of tracks C2–C9. None of them adds spending.

1. **Runtime: Node.js 26 LTS, pinned to an exact patch** (26.15.0, the newest 26.x on 2026-12-13, released 2026-12-07; the newest 26.x on the day Task 1 starts is pinned in `node-version.toml` with its SHA-256). Node is the runtime most readers deploy, it runs TypeScript by type stripping with no extra tool, and it has the built-in test runner, `fetch`, `WebSocket` and `AbortSignal` the curriculum uses. Why 26 and not 24: on 2026-12-13, Node 26 is the Active LTS line and Node 24 has moved to Maintenance LTS (security fixes only), so a track written now teaches the line readers will start new projects on, with the longest support ahead. In 26, type stripping is stable, unflagged and silent, and `--experimental-transform-types` is gone, which matches this plan's erasable-only rule exactly. Moving within 26.x follows the version policy.
2. **JavaScript and TypeScript live in one track.** Island 1 is plain modern JavaScript with ES modules, so the runtime language is learned first; island 2 introduces TypeScript; from island 2 on, examples are strict TypeScript run with Node's type stripping (no transpile step) and type-checked with a pinned `tsc --noEmit`. Lessons say where TypeScript adds only types and where the code is runtime JavaScript. Only erasable syntax runs; `enum`, `namespace` and parameter properties are taught as features that need a compile step, in type-check examples.
3. **TypeScript 6.0.x, not 7.x, for now** (6.0.3 on 2026-12-13). TypeScript 7.0 (the native compiler) is `latest` on npm, but typescript-eslint 8.75 supports only `typescript >=4.8.4 <6.1.0` (or 7.1 previews), and the tooling island needs typed linting. 6.0 has every option this plan uses (`erasableSyntaxOnly`, `verbatimModuleSyntax`, `allowImportingTsExtensions`). The move to 7.x is a Dev pin PR once typescript-eslint supports it; `js-lint-format-and-config` explains TypeScript 7 as an idea.
4. **Backend: Node's built-in `http`, then Fastify (MIT), `pg` (MIT) for PostgreSQL and `ws` (MIT) for WebSockets.** `node:http` first shows what a framework does; Fastify is the main framework, with JSON Schema validation, fast serialization, encapsulated plugins and in-process `inject()` testing, so examples need no port. Express was not chosen: it validates nothing by itself and its testing story needs a port or supertest. `pg` is the reference driver and keeps SQL visible; `ws` is the reference WebSocket server, and Node's built-in `WebSocket` is the client. `@fastify/rate-limit` (MIT) joins for the rate-limit chapter; pino comes with Fastify.
5. **Tests: `node:test` only, no Vitest.** The built-in runner has `describe`/`it`, mocks, virtual timers and a spec reporter, needs no pin, and runs `.ts` files the same way as every other example. Vitest (MIT) would add a large dependency tree and its own transform; it is named as an idea in `js-node-test`, and a Dev pin PR can add it later only if a lesson cannot be written without it.
6. **No ORM.** The track teaches SQL through `pg` with parameterized queries, as Lambdaria's own server does with sqlx; Prisma, Drizzle and TypeORM are named as ideas in `js-postgres-with-pg`. The core N+1 chapter's JS/TS variant shows the N+1 with `pg` in a loop and its fix with one query.
7. **Validation: Zod (MIT) for "types vanish at run time".** It shows the central TypeScript lesson (external data is `unknown` until checked) with a type inferred from the schema. In Fastify, JSON Schema stays the route validator, because it is the framework's own.
8. **Lint and format: ESLint with typescript-eslint, and Prettier** (all MIT), with fixed configs in the runner. Typed linting catches floating promises, the island 7 boss's subject. Biome was not chosen: typed lint rules like `no-floating-promises` are the point, and typescript-eslint has them.
9. **Browser and DOM are out of scope for runners.** The runner is Node only; the DOM and the browser's rendering loop are conceptual chapters without executed examples (`js-browser-and-web-apis` chapters 1–2). No headless browser is added to CI: it would add a large pinned binary and minutes per run for a topic that is not the track's backend focus.
10. **The JS/TS highlighter (Task 35) is in C4 and waits for C1 Task 68**, so Rust settles the tokenizer table shape once. Its size cost is checked against the ADR 037 ceiling (1 MB gzip), which the owner already set; no new budget decision is needed.

## Committing this plan

The Dev commits this file, unchanged, as `docs/superpowers/plans/c4-track-js-ts.md` in a **docs-only PR** (`docs: C4 JS/TS track plan`), the way the C2 and C3 plans were committed. The same PR updates row 7 of `docs/superpowers/plans/2026-12-03-roadmap.md`:
- the plan column lists C4 next to the others: `C4: [c4-track-js-ts.md](c4-track-js-ts.md)`;
- the status column gains "C4: approved by the Tech Lead (owner delegation 2026-12-13); active track (owner, 2026-12-13); runner queued after C3 Task 1; islands start when the runner is on `main`", and the "C2…C9: to write, one at a time" text becomes "C5…C9: to write, one at a time" (or whatever range is still unwritten when the PR is opened);
- the row keeps the owner's track order unchanged.

The PR touches only `docs/`, so the path filter runs no examples job. Under the lean-review rule it is docs only; it merges on green CI.

---

**ADRs changed in C4:** 034 gains the section "JavaScript/TypeScript (C4 Task 1)". No new ADR.

**Owner actions:** none. No new accounts, secrets or spending. The `js-ts-examples` job runs on free GitHub-hosted runners in the public repository; Node.js and npm packages are free downloads; the PostgreSQL service in CI is free; and the Conteúdo bot uses the existing GitHub access to both repositories.
