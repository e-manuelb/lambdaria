# C3 · Python Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot and content tasks to the Conteúdo bot (the content author). The QA Lambdaria bot validates the code tasks (Task 1 and Task 66). The **QA Conteúdo** bot validates every content task (Task 2 onward, except Task 66, including the close). Only Task 66 (the Python highlighter in the IDE) is visual, so the Designer bot reviews only that one.

> **Status:** Approved by the Tech Lead on 2026-12-13. The owner delegated tracks C2–C9 to the Tech Lead (2026-12-13).

**Goal:** the Python track is playable on staging, in PT and EN. It has 8 islands (spec 7.2's minimum curriculum) with 31 masters and one boss per island. Every shown output comes from really running the code on a pinned CPython with pinned libraries. The core masters with Java code also get their Python variants: code blocks, language-bound chapters and the quiz questions that show code. A player on the Python track sees Python everywhere it exists, with syntax colors in the IDE.

**Architecture:**
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` gains a runner behind the ADR 034 `Runner` trait: `crates/content/src/run/python.rs`. It runs a pinned CPython managed by a pinned `uv`, with pinned libraries resolved once into a committed `uv.lock` that carries a SHA-256 for every file (Task 1). The Java, Rust and Kotlin runners do not change.
  - **Nothing else in the format changes.** The track variants of core files, chapters, questions, traps and incidents already exist (ADR 035, C1 Tasks 3 and 4) and accept any language track, so `track = "python"` works today. `lesson.rs` already maps the `python` and `py` info strings to `Track::Python`. C3 has no equivalent of C1 Tasks 3 and 4.
- **`server`:** no change. The study session, reviews and boss draws already pick the variant for the player's track (ADR 035).
- **`client`:** one small visual change, Task 66: a Python tokenizer in `crates/client/src/ui/ide/highlight.rs`. Today the IDE colors `java`, `kotlin`, `sql`, `bash`, `yaml`, `json` and `log`, and shows any other language as plain text. Python code is readable without it, so Task 66 never blocks content.
- **`content/python/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/python/` plus `bosses/python-*` (private):** the track, in the same format as `content/rust/` and `content/java/`.
- **No new service and no cost.** The Python examples run in a new job, `python-examples`, of the existing `content` workflow, in the public repository, where GitHub-hosted standard runners are free. The SQLAlchemy examples use the same free PostgreSQL service container as `rust-examples`.

**Note on `tools/`.** The project rule for new tracks says the runner goes "in `tools/`". On `main`, the Java and Rust runners live in `crates/content/src/run/` (`java.rs`, `rust.rs`, ADR 034), and the Kotlin runner of C2 Task 1 goes into the same folder as `kotlin.rs`. `tools/` holds only the Atlas export, the glossary script, a dev chat bot and the world-map bake. ADR 034 says "the next tracks add a file under `run/` and one line in `runners()`". Task 1 follows ADR 034 and the real code: the Python runner is `crates/content/src/run/python.rs` plus one line in `run::runners()`. Spec 7.1 still says "the content tools (`tools/`)"; that line predates ADR 034, and this plan does not change the spec. The same note is in the C2 plan.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 6.1 (Python: palm trees; no official logos or mascots);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, prerequisites from another track, guests on the first island);
- 7.1 (code variants per track, neutral and language-bound chapters, tags, real outputs);
- 7.2 (Python row: "new", own islands "typing, async, FastAPI/Django, data"; minimum curriculum; at least one boss);
- 7.3 (two repositories, CI rules, length limits, translation, the content pipeline writes the content, answers never reach the client);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three);
- 12.4 and ADR 037 (the client `.wasm` ceiling, for Task 66);
- 12.5 (the budget: US$ 5–10 a month);
- 13 (C1–C9 order: Rust, Kotlin, **Python**, ...).

ADRs 003, 004, 013, 014, 015, 017, 029, 031, 033, 034, 035, 037 and 040.

**Roadmap:** row 7 of `docs/superpowers/plans/2026-12-03-roadmap.md` ("C1…C9 · One track per plan: Rust, Kotlin, Python, ..."; "C2…C9: to write, one at a time"). This is the C3 plan named `c3-track-python.md`, as row 7 asks.

**Owner decisions this plan applies:**
- **From C1 (2026-12-07), unchanged:**
  - content tasks go to the Conteúdo bot, and code and tooling tasks go to the Dev;
  - each content PR is paired with its `lambdaria-quiz` PR;
  - PT and EN are written together, in the same PR;
  - every output shown comes from really running the code;
  - the content is original: nothing copied from books, courses or the Python documentation text;
  - track order: Rust, Kotlin, then **Python**, JS/TS, Go, C#, C/C++, PHP and Swift (Swift moved to after v1, 2026-12-14);
  - bosses use the generic figure (M3, open question 6), so no Designer work for bosses.
- **New (2026-12-13):**
  - **One island per PR.** A track's masters and boss of one island ship as one task and one PR pair (quiz first); core variants stay in batches of 3–5 masters.
  - **Content tracks run in parallel.** Three tracks are active at once: C1 Rust, C2 Kotlin and C3 Python.
  - **QA Conteúdo validates every content PR** (both halves of each pair). QA Lambdaria keeps validating code (Tasks 1 and 66 here).
  - **Tracks C2–C9 are the Tech Lead's to decide.** Curriculum, versions, tools and runner choices in this plan are final; no owner review is pending. New spending, a fourth parallel track and anything in C1 stay with the owner.
- **Autonomy (2026-12-03), unchanged:** the author bot merges after the right QA approves the current heads and CI is green.
- **Lean review (2026-12-07), unchanged:** a small client-only fix may merge on green CI without QA; it still goes to the Designer if it changes the look (applies to Task 66 only if it fits).

## Global Constraints

- **Carried over from M0–M4, C0, C1 and C2:**
  - English in the repository, except translations (`pt.md`, `pt.toml`, the PT island and track files);
  - teaching comments `// Book ch. N (topic): ...` in the Rust code of `crates/` (Tasks 1 and 66 are Rust code: the Rust Book applies there, not the Python docs);
  - no hardcoded visible text;
  - no secrets or personal data;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments, and no "Generated with…" lines or session links.
- **Licenses (spec 12.6):** lessons in `content/python/` are CC BY-SA 4.0 (the existing `content/LICENSE`). Code in `crates/` is MIT OR Apache-2.0. Libraries in the Python pin table are examples-only tools, never Lambdaria dependencies and never shipped (choice 9 and decision 6).
- **The split between the repositories is absolute (ADR 004, spec 7.3).**
  - No question, option, answer, bug line, `why`, hint, trap code, incident log or boss attack goes into `content/`, into the client, or into this plan.
  - This plan names traps and incidents by **topic only**.
  - Test fixtures stay synthetic.
- **Done means, for the code tasks (Tasks 1 and 66):**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci` pass;
  - `content.yml` passes with every job green (`java-examples`, `rust-examples`, `kotlin-examples` once C2 Task 1 is merged, and `python-examples`);
  - every PR states the `.wasm` size (ADR 037). Task 1 changes no client code, so the size is unchanged; Task 66 states its growth.
- **Done means, for content tasks:**
  - `ci` passes (`lambdaria-content check content`);
  - `content.yml` passes (real outputs, PT and EN, all jobs);
  - the quiz `check` passes (cross references, full lengths, gaps), run against the public branch.
- **No baseline growth.** New content adds no entry to `checks/gaps-baseline.toml` or `checks/length-baseline.toml`, for Python or any other track. A finding is fixed in the text, by teaching the term or declaring a prerequisite (ADR 017).
- **Atlas sizes.** A chapter is at most 550 words and the extra at most 800, lesson and questions counted together. A note is at most 30 words. Every limit holds in PT and in EN.
- **Code in lessons:**
  - **The CPython pinned in Task 1** (3.15, exact patch in the pin file), and only libraries from Task 1's pin table.
  - **Each language has its own copy** (C0 decision 1).
    - PT code uses Portuguese identifiers, strings and comments, in ASCII (no accents). Python allows non-ASCII identifiers (PEP 3131), but ASCII keeps file names, module names, tracebacks and imports portable.
    - EN code uses English ones.
    - Both copies have the same line count, line for line.
    - Each output is produced by running its own copy.
  - **File names.** A file is a module: `snake_case.py`, a valid identifier, never the name of a stdlib or pinned module (`random.py`, `json.py`, `fastapi.py`) unless shadowing is the lesson's point. Test files start with `test_` in both languages (`test_preco.py`, `test_price.py`), the pytest convention. PT and EN names differ like the Rust stems do.
  - **One file per example.** A runnable example is one module. Packages with several files are shown as a `text` tree and code blocks without an `output`; runnable examples about imports use the stdlib, `sys.modules` and `importlib`.
  - **Deterministic programs only:**
    - dicts keep insertion order and are fine; **sets of `str` (or anything hashed from `str`/`bytes`) are never printed unsorted**, because string hashing is randomized per process. The runner does not fix `PYTHONHASHSEED`, so an order-dependent output fails in CI instead of passing by luck;
    - no thread interleaving in the output: join first, then print in a fixed order. `asyncio` code prints in an order fixed by `await` points, never by wall-clock races;
    - a wall-clock timeout in an example has a margin of at least 20 times (for example `asyncio.timeout(0.05)` around a 2 s sleep), so its outcome never depends on machine speed; tests prefer injected clocks;
    - no timings, no `id()` values, no default `repr` with an address (`<Preco object at 0x7f...>`), no random numbers without `random.seed(...)`;
    - no network beyond the local PostgreSQL service;
    - no files outside the run's working directory (`tmp_path` in tests).
  - An output that truly cannot be the same on every machine goes into `crates/content/data/run-examples-varies.toml` with `track = "python"` and its reason, as ADR 017 allows. QA Conteúdo rejects any other entry.
  - **Servers are exercised in-process.** FastAPI examples use `fastapi.testclient.TestClient`, open no port and end on their own. `uvicorn` commands are shown as `bash` blocks without an output.
  - **Programs that fail on purpose are shown on purpose.** A traceback, a `SyntaxError` or a mypy error is the real output of the pinned interpreter or checker (Task 1's run and type-check modes).
  - **Package managers are never run by examples.** `uv`, `pip` and `python3 -m venv` commands are shown as `bash` blocks without an output, and `pyproject.toml` files as `toml` blocks without an output, as C1 Task 42 does for wasm builds and C2 does for Gradle. What they do is taught in the idea file.
- **Ids.**
  - Master, technique, island and boss ids are English kebab-case and unique across the whole tree (both repositories). `check content` requires an island id equal to its folder name and unique across all tracks (`docs/content-format.md`).
  - **Every Python island id starts with `python-`** (`python-fundamentals`, `python-errors`, ...), because plain ids such as `fundamentals`, `errors`, `concurrency`, `backend` and `tooling` are already Rust island ids. Island refs are `python/python-<name>` (choice 3).
  - **Every Python master and boss id starts with `python-`.**
  - **Taken plain names** a Python master must not use: `testing`, `advanced-testing`, `concurrency`, `exceptions`, `collections-and-generics`, `lambdas-and-streams`, `object-orientation`, `types-and-memory`, `algo-collections`, `algo-concurrent`, `algo-recursion`, `algo-hash`, `migrations` and `real-time`.
  - **No taken `python-` id.** Nothing in `content/` or `lambdaria-quiz/` (masters, islands, bosses) starts with `python-` on `main` today (checked 2026-12-13: 144 masters, 21 bosses).
  - **Taken technique ids** close to Python topics: `lru-cache`, `bounded-cache`, `bounded-queue`, `injectable-clock`, `try-with-resources`, `cancel-on-timeout`, `lazy-stream`, `blocking-retry`, `dynamic-dispatch`, `newtype-for-look-alike-values`, `field-with-default`, `match-without-catch-all` and `idempotency-key`, plus C2's planned Kotlin ones. Python technique ids are chosen in each master's checklist item; `check content` rejects a duplicate, and the author picks a distinct id (technique ids do not need the prefix, as in C1 and C2).
  - Ids are never renamed once merged (ADR 029).
- **Tags.** Every question of a Python track master is tagged `python` and has `lang = "python"` when it shows Python code.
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
  - The libraries in Task 1's pin table are not dependencies of Lambdaria. They exist only for the lesson examples, like the Rust examples' crates.
- **The Python docs are cited, not copied.** Lessons cite pages as "see the Python docs, \"Errors and Exceptions\"" (PT: "veja a documentação do Python, \"Errors and Exceptions\""), by page title, without quotes from the page and without version-bound links. PEPs are cited by number and title ("PEP 654, Exception Groups and except*"). FastAPI, Pydantic, SQLAlchemy, pytest, mypy, Ruff, uv and NumPy are cited by their own docs' page titles the same way.

## Review Focus

1. **Answer leakage.** `check content` rejects assessment keys. QA Conteúdo greps every content PR's public diff for the quiz PR's `why` and `hint` strings. Nothing assessing appears in `content/`.
2. **Real outputs.** Every `output` block in `content/python/**`, and every `python` block of the core, is matched by `run-examples` on the pinned interpreter. QA Conteúdo reruns one master locally from a clean checkout.
3. **Fairness.**
   - The gap checks pass with no new baseline entry, in the `python` pass of `check-quiz` too (ADR 035 runs it once per track).
   - Every boss's right techniques are taught by its required masters (`check-quiz`).
   - Prerequisites from the core are declared where a chapter builds on them.
4. **PT/EN parity.** Same chapters, files, slots, line counts, note lines, question ids, option counts and answers. QA Conteúdo reviews the 10-question `pair` sample of each PR for meaning and difficulty.
5. **Originality.**
   - QA Conteúdo spot-checks 3 paragraphs per master with a web search for exact phrases, and rejects any copied passage.
   - Code examples are written for the lesson, not copied from docs.python.org, the FastAPI tutorial or library READMEs.
   - The Atlas has no Python master to convert (choice 13).
6. **Not a transliteration.** A Python example or variant is idiomatic Python (comprehensions, `with`, dataclasses, f-strings, the stdlib, EAFP where it fits), not Java with Python syntax: no getter/setter pairs, no `for i in range(len(xs))` where iteration fits, no classes where a function fits. QA Conteúdo rejects a Python block that a reviewer could turn back into the Java original line by line, unless the lesson's point is the comparison itself.
7. **Typed where it teaches.** From island 2 on, examples carry type hints on public functions, the way modern Python is written; the type-check mode is used where a lesson's point is the checker. Untyped code is fine in island 1, where hints are not taught yet.
8. **Track variants of the core.**
   - A Java, a Rust and a Kotlin player see exactly what they saw before.
   - A Python player sees the Python variant where it exists, and the original with the existing notice where it does not.
   - Progress, review and question ids are unchanged.

## Curriculum

Eight islands, one per topic of spec 7.2's minimum curriculum, in its order.
- Each master has 5 chapters: 4 required plus 1 extra. A master may have 4 (3 + extra) when the topic is small.
- Each master teaches 3 techniques. The table under each boss lists their **names**; the ids are chosen in the master's task.
- `topic` in each master's `meta.toml` is the island's curriculum topic (the plain core topic ids, unchanged).

| Order | Island id | EN name | PT name | `topic` | Masters | Boss |
|---|---|---|---|---|---|---|
| 1 | `python-fundamentals` | Fundamentals | Fundamentos | `fundamentals` | 4 | `python-indent-imp` |
| 2 | `python-objects-and-types` | Objects, Memory & Types | Objetos, Memória e Tipos | `types-memory` | 4 | `python-alias-specter` |
| 3 | `python-collections` | Collections, Iterators & Generics | Coleções, Iteradores e Genéricos | `collections-generics` | 4 | `python-exhausted-iterator` |
| 4 | `python-errors` | Errors & Context Managers | Erros e Gerenciadores de Contexto | `errors` | 3 | `python-bare-except` |
| 5 | `python-concurrency` | Threads, asyncio & Processes | Threads, asyncio e Processos | `concurrency` | 4 | `python-blocked-loop` |
| 6 | `python-backend` | Backend: FastAPI, Pydantic & SQL | Backend: FastAPI, Pydantic e SQL | `backend` | 4 | `python-unvalidated-payload` |
| 7 | `python-tooling` | Packaging, Testing & Tooling | Pacotes, Testes e Ferramentas | `testing-tooling` | 4 | `python-flaky-fixture` |
| 8 | `python-runtime` | CPython, Performance & Data | CPython, Desempenho e Dados | `runtime-performance` | 4 | `python-hot-loop` |

**Why this arc differs from the brief's suggested one.** The brief suggested: fundamentals; data structures and comprehensions; functions, closures, decorators, generators; OOP, dataclasses, protocols, typing; errors and context managers; concurrency; backend; tooling, testing and runtime. That arc has no "types and memory model" island and folds testing/tooling and runtime/performance into one, while spec 7.2 lists both as separate topics of its minimum curriculum, in a fixed order that C1 and C2 followed. With 8 islands and 8 required topics, the suggested topics are kept and moved, not dropped:
- **Functions** (arguments, defaults, scope) join `python-fundamentals` (master 03), as C2 put functions in its fundamentals.
- **OOP, dataclasses and typing** become `python-objects-and-types`, Python's "types and memory model": names and mutability, classes and dunder methods, dataclasses and enums, type hints with mypy. Aliasing and mutability are the memory-model lesson every Python developer needs.
- **Data structures, comprehensions, generators, closures, decorators and protocols** become `python-collections`, the same shape as C1's "Collections, Generics & Traits" and C2's "Collections, Lambdas & Generics". Protocols and generics close it, because they type the collections taught before.
- **Errors and context managers** stay together in `python-errors` (3 masters, as in C1 and C2). It comes 4th, as in the spec, so `ExceptionGroup` is known before `TaskGroup` in island 5.
- **Tooling and testing** (packaging, uv, pytest, Ruff, mypy in CI) become island 7; **runtime and performance** (CPython bytecode, memory and GC, profiling, NumPy) become island 8.
- **"data" (spec 7.2's own islands)** becomes NumPy in island 8 (master 04): vectorization is the runtime lesson of Python's data stack. pandas is not taught (decision 7).
- **The backend framework is FastAPI** (spec 7.2: "FastAPI/Django"), with Pydantic and SQLAlchemy; see decision 1.

The PT names are proposals. Conteúdo adds them to `content/GLOSSARY.md` in Task 2 and may refine them there.

### 1 · `python-fundamentals` (always open; guests can play it)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `python-first-program` | From `python3` to a running program | `python3 hello.py`, `print`, names bound to values, f-strings, reading a traceback (bottom line first, PEP 657 carets), `SyntaxError`, stderr. |
| 02 | `python-types-and-control-flow` | Numbers, strings and control flow | `int` without overflow, `float` and its limits, `//` and `%` with negatives, `Decimal`, `str` and `bool`, truthiness, `None`, `if`/`for`/`while`, `match`. |
| 03 | `python-functions-and-arguments` | Functions and arguments | `def`, implicit `None`, docstrings, default arguments evaluated once, `*args`/`**kwargs`, keyword-only and positional-only parameters, local and global scope, `UnboundLocalError`. |
| 04 | `python-modules-and-imports` | Modules and imports | A file is a module, `import` runs a module once, `sys.modules`, `sys.path` and the script's folder, `__name__ == "__main__"`, `python3 -m`, shadowing stdlib names, circular imports, lazy imports (PEP 810). |

**Boss `python-indent-imp`, "The Indent Imp".** Techniques in play:
- Read the traceback from the bottom;
- Errors go to stderr;
- `!r` in f-strings when debugging;
- `Decimal` for money, never `float`;
- `is None` for "missing", not truthiness;
- `//` and `%` round toward the floor;
- `match` for the shape of data;
- `None` as the default, build inside;
- Keyword-only arguments for clarity;
- Guard script code with `__main__`;
- Never name a file after a stdlib module;
- Imports at the top, run once.

### 2 · `python-objects-and-types`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `python-names-and-mutability` | Names, objects and mutability | Everything is an object, names are references, `is` vs `==`, mutable vs immutable, aliasing, passing by assignment, `copy` and `deepcopy`, `[[0] * 3] * 3`, refcounts as a first look. |
| 02 | `python-classes-and-dunder-methods` | Classes and special methods | `__init__`, instance vs class attributes, `__repr__`/`__eq__`/`__hash__`, `@property`, `_private` and name mangling, inheritance, `super()`, MRO, `@classmethod` factories. |
| 03 | `python-dataclasses-and-enums` | Dataclasses, enums and records | `@dataclass`, `field(default_factory=...)`, `frozen`, `slots`, `replace`, `Enum` and `StrEnum`, `NamedTuple` and `TypedDict`, `frozendict` (PEP 814). |
| 04 | `python-type-hints-and-mypy` | Type hints and mypy | Hints are not checked at run time, `mypy --strict`, `X \| None` and narrowing, `Literal`, `Final`, `NewType`, `assert_never`, lazy annotations (PEP 649/749). |

**Boss `python-alias-specter`, "The Alias Specter".** Techniques in play:
- `is` for identity, `==` for value;
- Copy before mutating a shared value;
- `deepcopy` for nested data;
- Tuples for fixed records;
- Class attributes are shared;
- `__eq__` and `__hash__` together;
- `@property` keeps the invariant;
- `default_factory` for mutable fields;
- `frozen` for value objects;
- Enums instead of magic strings;
- Narrow `X | None` before use;
- `NewType` for look-alike ids.

### 3 · `python-collections`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `python-built-in-collections` | Lists, tuples, dicts and sets | Slicing, `sort` vs `sorted` and `key=`, dict insertion order, `get`/`setdefault`, `defaultdict`, `Counter`, sets and hash randomization, comprehensions, unpacking in comprehensions (PEP 798). |
| 02 | `python-iterators-and-generators` | Iterators and generators | Iterable vs iterator, `iter`/`next`/`StopIteration`, `yield`, generator expressions, `yield from`, `itertools` (`islice`, `chain`, `groupby`, `batched`), an iterator runs once. |
| 03 | `python-closures-and-decorators` | Closures and decorators | Functions as values, `lambda`, closures and LEGB, `nonlocal`, late binding in loops, decorators, `functools.wraps`, decorators with arguments, `cache`/`lru_cache`, `partial`. |
| 04 | `python-generics-and-protocols` | Generics and protocols | Duck typing, `collections.abc` for parameters, ABCs vs `Protocol` (PEP 544), PEP 695 generics (`def first[T]`), bounds, `type` aliases, variance in mypy, `runtime_checkable`. |

**Boss `python-exhausted-iterator`, "The Exhausted Iterator".** Techniques in play:
- `sorted` returns, `sort` mutates;
- `dict.get` for optional keys;
- `Counter` and `defaultdict` instead of manual counting;
- Never trust the order of a set;
- Never mutate while iterating;
- Generators for streams;
- An iterator runs once;
- Sort before `groupby`;
- Bind loop values at definition time;
- `functools.wraps` in every decorator;
- A bound on every cache;
- A protocol for what you need.

### 4 · `python-errors`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `python-exceptions` | Exceptions and tracebacks | `raise`, uncaught exceptions and exit code 1, `try`/`except`/`else`/`finally`, the hierarchy (`BaseException`, `Exception`, `KeyboardInterrupt`), bare `except`, chaining with `from`, EAFP vs LBYL, `finally` and PEP 765. |
| 02 | `python-context-managers` | Context managers | `with`, `__enter__`/`__exit__` and suppression, `contextlib.contextmanager`, `suppress`, `closing`, `ExitStack`, `async with` as a glimpse, why `__del__` is not cleanup. |
| 03 | `python-error-modeling` | Modeling errors | Domain exception hierarchies, domain errors vs bugs, `ExceptionGroup` and `except*` (PEP 654), `add_note` (PEP 678), `logger.exception`, no secrets in messages, `warnings`. |

**Boss `python-bare-except`, "The Bare Except".** Techniques in play:
- Catch the narrowest exception;
- Never an `except` without a type;
- `else` for the success path;
- `raise ... from` keeps the cause;
- `with` closes what it opens;
- `contextmanager` for a quick resource;
- `ExitStack` for many resources;
- A domain exception hierarchy;
- `except*` for groups of failures;
- `logger.exception` keeps the traceback.

### 5 · `python-concurrency`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `python-threads-and-the-gil` | Threads and the GIL | `threading.Thread`, `join`, the GIL, I/O-bound vs CPU-bound, why `counter += 1` is not atomic (its bytecode), `Lock`, `queue.Queue`, `Event`, free-threaded CPython (PEP 703, PEP 779). |
| 02 | `python-asyncio-basics` | asyncio and structured concurrency | `async def`, `await`, `asyncio.run`, a coroutine never awaited, `create_task`, `gather`, `TaskGroup`, a failed child cancels its siblings, one thread runs the loop, `asyncio.to_thread`. |
| 03 | `python-asyncio-cancellation-and-timeouts` | Cancellation, timeouts and limits | `task.cancel()`, `CancelledError` at an `await`, cleanup in `finally`, `asyncio.timeout`, `shield`, never swallowing cancellation, `Semaphore`, bounded `asyncio.Queue`, graceful shutdown. |
| 04 | `python-processes-and-executors` | Processes and executors | `concurrent.futures`, `ThreadPoolExecutor` vs `ProcessPoolExecutor`, pickling, the `__main__` guard, start methods, `run_in_executor`, subinterpreters (PEP 734, `InterpreterPoolExecutor`). |

**Boss `python-blocked-loop`, "The Blocked Loop".** Techniques in play:
- Join threads before reading results;
- Threads for I/O, processes for CPU;
- A `Lock` around shared updates;
- A `Queue` between producer and consumer;
- Always `await` a coroutine;
- `TaskGroup` instead of loose tasks;
- Never block the event loop;
- `to_thread` for blocking calls;
- A timeout on every remote call;
- Re-raise `CancelledError`;
- A `Semaphore` bounds concurrency;
- Guard process pools with `__main__`.

### 6 · `python-backend`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `python-fastapi-routing` | HTTP with FastAPI | Path operations, path and query parameters from type hints, automatic 422, `HTTPException` and handlers, `Depends`, `APIRouter`, `TestClient`, sync vs `async def` endpoints, uvicorn explained. |
| 02 | `python-pydantic-validation` | Validation and JSON with Pydantic | `BaseModel`, `model_validate_json`, `ValidationError`, `Field` constraints, validators, strict vs lax mode, discriminated unions, `model_dump`, extra fields, defaults for new fields. |
| 03 | `python-sqlalchemy-postgres` | PostgreSQL with SQLAlchemy | Engine and pool, `text()` with bound parameters vs f-string SQL, `select()`, `engine.begin()` and `Session`, rollback on exception, ORM models (`Mapped`), N+1 and `selectinload`, migrations as an idea. |
| 04 | `python-fastapi-websockets-and-middleware` | WebSockets and middleware | WebSocket endpoints tested in-process, broadcasting to a room, removing a socket on disconnect, middleware without secrets, request ids, a rate limit, message size limits, lifespan and shutdown. |

**Boss `python-unvalidated-payload`, "The Unvalidated Payload".** Techniques in play:
- Test routes with `TestClient`;
- Type hints validate parameters;
- `HTTPException` for client errors;
- `Depends` for shared request logic;
- Never block inside `async def`;
- A model for every payload;
- A tag field for message unions;
- Defaults keep old clients working;
- Bind, never format SQL;
- One transaction per use case;
- `selectinload` against N+1;
- Remove a socket on disconnect.

### 7 · `python-tooling`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `python-packaging-and-environments` | Environments, packaging and locks | Virtual environments and PEP 668, `pyproject.toml` (PEP 621), dependency groups (PEP 735), lock files with hashes (`uv.lock`, `pylock.toml` of PEP 751, `pip --require-hashes`), inline script metadata (PEP 723), wheels, the supply chain. |
| 02 | `python-pytest-basics` | Unit tests with pytest | Test functions and plain `assert`, the `-q` report, assertion rewriting and diffs, `pytest.raises(match=...)`, `approx`, one behavior per test, `unittest` and `doctest` as the stdlib's options. |
| 03 | `python-pytest-fixtures-and-fakes` | Fixtures, fakes and mocks | Fixtures and scopes, `yield` fixtures, `tmp_path`, `parametrize`, an injected clock, `monkeypatch`, `unittest.mock` with `autospec`, async tests (AnyIO plugin), testing FastAPI routes, flaky tests. |
| 04 | `python-lint-format-and-type-checks` | Lint, format and type checks in CI | Ruff lint and rules, `noqa` with a reason, Ruff format and PEP 8, mypy `--strict` and config, typing old code gradually, a CI pipeline, docstrings (PEP 257), `-W error`. |

**Boss `python-flaky-fixture`, "The Flaky Fixture".** Techniques in play:
- One environment per project;
- Lock with hashes;
- Exact versions for applications;
- Plain `assert`, then read the diff;
- `pytest.raises` with `match`;
- `approx` for floats;
- `yield` fixtures clean up;
- `parametrize` instead of copy-paste;
- Fakes behind an injected dependency;
- `autospec` on every mock;
- Lint and format in CI, not in review;
- `--strict` from day one.

### 8 · `python-runtime`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `python-cpython-bytecode` | CPython: from source to bytecode | Compiling to bytecode, `.pyc`, `dis`, frames and the evaluation loop, local vs global lookups, the specializing adaptive interpreter (PEP 659), the experimental JIT (PEP 744), other implementations as an idea. |
| 02 | `python-memory-and-garbage-collection` | Memory and garbage collection | Reference counting, `sys.getrefcount`, the cyclic collector, `weakref`, `sys.getsizeof`, `__slots__`, `array`, `tracemalloc`, immortal objects (PEP 683). |
| 03 | `python-profiling-and-optimization` | Profiling and optimization | Measure first: `cProfile` and call counts, the `profiling` package (PEP 799), complexity wins (set membership, `join`), why lessons print no times, C extensions and Rust (PyO3) as an idea. |
| 04 | `python-numpy-and-vectorization` | Data with NumPy | Arrays, `dtype` and shape, vectorized operations vs loops, broadcasting, fixed-size integers that overflow, views vs copies, the data ecosystem (pandas, Polars, Arrow) as an idea. |

**Boss `python-hot-loop`, "The Hot Loop".** Techniques in play:
- Read `dis` before guessing;
- Local names in hot loops;
- Profile before optimizing;
- Sets for membership;
- `join` instead of `+=` on strings;
- Refcounting frees most objects at once;
- Weak references for caches;
- `__slots__` for many small objects;
- `tracemalloc` for growth;
- Vectorize instead of looping;
- Watch the `dtype`;
- A slice of an array is a view.

---

### Task 1: Python runner for real outputs (Dev; QA Lambdaria)

**Why:** ADR 034 made `run-examples` a set of runners behind a trait, with Java and Rust; C2 Task 1 adds Kotlin. A Python example needs its own: a pinned CPython, pinned libraries such as FastAPI and SQLAlchemy with their transitive packages, an environment per example that holds only its own pins, a test mode (pytest), a type-check mode (mypy), a lint mode (Ruff) and a bytecode mode (`dis`). The Atlas never ran Python, so every Python output in Lambdaria is new.

**Files:**
- Create `crates/content/src/run/python.rs`, and add `PythonRunner` to `run::runners()` and `pub use` in `crates/content/src/run/mod.rs` (and the module list in its header comment).
- Create `crates/content/data/python-examples/`:
  - `pyproject.toml`: the pin table. `requires-python = "==3.15.*"`, no project code (`[tool.uv] package = false`), `[tool.uv] required-version` with the exact `uv` release, and one **dependency group** per pin name (PEP 735), each listing exact versions (`==x.y.z`);
  - `.python-version`: the exact CPython release (`3.15.3`, or the newest 3.15 patch on the day Task 1 starts);
  - `uv.lock`: the committed lock. uv writes a SHA-256 for every wheel and sdist it records, and `uv sync --locked` / `uv export --locked` refuse to run if `pyproject.toml` and the lock disagree;
  - any small helper the Dev's design needs, with a comment header.
- Modify:
  - `crates/content/src/varies.rs` (`track = "python"` accepted);
  - `crates/content/src/main.rs` (`--track python` in the parser, the usage text and the error message, which today says "is not java or rust");
  - `crates/content/tests/it/run.rs`;
  - synthetic fixtures under `crates/content/tests/fixtures/` (a `python-content` tree, like the Rust one).
- Modify `.github/workflows/content.yml`: the new job `python-examples`, the header comment, and `--skip python_` in the other jobs' test steps.
- Update `docs/adr/034-per-language-example-runners.md` with a dated section "Python (C3 Task 1, <date>)" (choice 11), and its row text in `docs/adr/README.md` if the title changes.
- Update `docs/content-format.md` ("Real outputs", and `files.deps`/`files.command` for Python) and `content/TRANSLATING.md` (Python code rules: ASCII identifiers in PT, module and test file names).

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
- `PythonRunner::track()` returns `Track::Python`. `lesson.rs` already maps `python` and `py` info strings to `Track::Python`.
- `collect` already takes every block whose track has a runner, including core file variants (ADR 035, `collect_file`). No change to `Example`.
- If the trait must change, the Dev changes it for every runner in this PR and records why in the ADR section. The suggested design needs no change.

**Behavior of the Python runner:**
- **The tool and the interpreter.**
  - **uv** (MIT OR Apache-2.0, one static binary) is pinned by `required-version` in `pyproject.toml`; `check_toolchain` runs `uv --version` and fails, naming the expected release, if it differs.
  - **CPython** is pinned by `.python-version` to an exact 3.15 patch. uv installs it (`uv python install`, from the python-build-standalone builds) and the runner always calls it through the environments uv creates, never a `python3` from `PATH`. Tracebacks, `dis` output and error messages are those of CPython itself, so a reader's python.org or distro build of the same release prints the same text.
  - **Fallback:** if any pin lacks a CPython 3.15 wheel for `manylinux` x86_64 on the day Task 1 starts (checked 2026-12-13: NumPy, pydantic-core, SQLAlchemy, mypy and greenlet all ship `cp315` wheels; the rest are pure Python or, like Ruff, platform wheels independent of the interpreter), the Dev pins the newest 3.14 patch instead and the ADR records why.
  - **No hidden flags change the output.** The runner passes no interpreter flag. Flags that change meaning (`-W error`, `-X dev`, `-O`) appear in `files.command` when an example needs them.
- **The version policy** (the same as Rust's and Kotlin's, ADR 034):
  - the interpreter, uv and the lock change only in a dedicated `chore(content):` PR by the Dev, at most once per content milestone;
  - that PR reruns every Python example and updates any traceback or message that changed;
  - content PRs never change the pins, the table or the lock.
- **The pin table and the lock.**
  - `files.deps` lists **pin names only** (`deps = ["fastapi", "pytest"]`), as Rust lists crate names. An unknown name stops the run.
  - Each pin name is one dependency group of `pyproject.toml`. Resolution is transitive (FastAPI pulls Starlette, AnyIO, Pydantic and more), and the one `uv.lock` holds every group.
  - **Each example's environment holds only its own pins.** For each distinct set of pin names in the run, `prepare` creates one virtual environment: `uv export --locked --no-default-groups --group <pin>... --no-emit-project --format requirements.txt` (which writes every package with its hashes), then `uv venv --python <pinned>` and `uv pip install --require-hashes --no-deps -r <that file>`. An undeclared `import fastapi` fails with `ModuleNotFoundError`, as an undeclared `use` fails to compile in Rust. Examples with no pins share one bare environment.
  - **A cache.** Environments are keyed by the hash of the pin set, the lock, `.python-version` and the uv release, under `$LAMBDARIA_PYTHON_EXAMPLES_CACHE` (default: `lambdaria/python-examples` in the user's cache folder). uv's own package cache (`UV_CACHE_DIR`) makes a cold environment take seconds. Two runs at once must not share the environment folder.
  - Any hash mismatch or package missing from the lock stops the run and names it. Adding or bumping a library is a Dev PR that updates the table and the lock together (`uv lock`).
  - **The initial table** covers the curriculum:
    - `fastapi` (`fastapi`, plus `httpx` for `TestClient`);
    - `pydantic` (on its own, for island 6 master 02 before FastAPI joins it);
    - `sqlalchemy` (`sqlalchemy` plus the `pg8000` driver; decision 5);
    - `pytest`;
    - `mypy`;
    - `ruff`;
    - `numpy`.

    The AnyIO pytest plugin comes with AnyIO, already in the `fastapi` group, so async tests need no extra pin (decision 8). No benchmark library, no Hypothesis (MPL-2.0, and property testing is taught as an idea), no pandas (decision 7).
  - The PR lists every license in the lock. MIT, Apache-2.0, BSD, PSF-2.0, MIT-0 and similar permissive licenses are accepted. MPL-2.0 transitive packages used unmodified (expected: `certifi`, under `httpx`; `pathspec`, under `mypy`) are accepted for examples only (decision 6). Anything copyleft beyond that (LGPL, GPL) is rejected; that is why the driver is `pg8000`, not `psycopg` (LGPL-3.0).
- **The environment of a run.**
  - Each example runs in its own folder `ex-<index>/`, with its file written under the heading's name (`preco.py`), the working directory set to that folder, and its environment's `bin/` first on `PATH`, so `python3` in the command is the pinned one.
  - The runner removes every `PYTHON*` variable it inherited (`PYTHONPATH`, `PYTHONSTARTUP`, `PYTHONWARNINGS`, `PYTHONDEVMODE`, `PYTHONOPTIMIZE`, `PYTHONHASHSEED` and the rest), then sets `PYTHONDONTWRITEBYTECODE=1`, `PYTHON_COLORS=0`, `NO_COLOR=1` and `MYPY_CACHE_DIR` inside the work folder. None of these changes what a program prints, only colors and stray files.
- **The command decides the mode.** `files.command` must have one of these shapes. Anything else stops the run. `<file>` is the heading's file name; the runner checks that it matches. Without a command, the example is `python3 <file>`.

  | Shape of `files.command` | Mode | What is compared with the `output` block |
  |---|---|---|
  | `python3 <file>`, optionally with `-W error` or `-X dev` before `<file>` | run | stdout. Stderr too when the recorded output shows a traceback (`Traceback (most recent call last):`) or a `SyntaxError`, and then the exit code must be 1. |
  | `python3 -m pytest -q <file>` or `python3 -m pytest -v <file>` | test | pytest's stdout. Exit code 0, or 1 when the recorded output shows failed tests. |
  | `python3 -m mypy --strict <file>` | type-check | mypy's stdout. Exit code 0 when the recorded output ends in `Success: no issues found`, else 1. |
  | `ruff check <file>` or `ruff format --diff <file>` | lint | Ruff's stdout and stderr. Exit code 0 when clean, 1 when the recorded output shows findings or a diff. |
  | `python3 -m dis <file>` | bytecode | `dis`'s stdout, from the pinned interpreter. |
  | `python3 -m cProfile -s ncalls <file>` | profile | stdout, with the timing columns normalized (below). |

  The exact strings and option order are the Dev's, recorded in the ADR section and pinned by tests. The shown command is `files.command` with the file name of `files.name` replaced by the heading's (the C0 rule). `view.rs` already does the same for the client.
- **Normalization**, on top of the shared one (carriage returns, trailing whitespace, trailing newlines):
  - the absolute path of the example becomes the heading's file name, so a traceback reads `File "preco.py", line 4, in <module>` and mypy reads `preco.py:4: error: ...`;
  - paths into the environment's `site-packages` and into the interpreter's standard library become fixed prefixes the ADR names (suggested: `.../site-packages/` and `.../lib/python3.15/`), so a frame inside FastAPI or `asyncio` reads the same on every machine; examples still keep library frames short (Review Focus 2);
  - `at 0x<hex>` becomes `at 0x0` in stderr and in bytecode mode only (the address in `<code object f at 0x...>` and in a few library messages); examples never print addresses on purpose;
  - in test mode: the duration (`in 0.12s`) becomes `in 0.00s`; with `-v`, the header's `platform <os>` becomes `platform linux` and `rootdir:` becomes the work folder's name, and the `cachedir` line is dropped (the cache provider is off through `PYTEST_ADDOPTS=-p no:cacheprovider`, which silences a line and changes no verdict);
  - in profile mode: the header's `in N seconds` and the four time columns (`tottime`, `percall`, `cumtime`, `percall`) become `0.000`. Call counts stay. **Profile mode is kept only if it is stable:** the Dev runs the profile fixture 20 times in CI; if any normalized line differs, the mode is dropped, profiler output in lessons becomes a `text` block without an output check, and the ADR says why.
- **The timeout.** 30 s per example **run** (`TIMEOUT`, as for Java, Rust and Kotlin). Creating environments in `prepare` has its own limit, 10 minutes for the whole set.
- **The database.** When an example's pins include `sqlalchemy`, the runner creates a fresh database `ex_<index>` with `psql` on the server of `DATABASE_URL`, passes its SQLAlchemy URL (`postgresql+pg8000://user:password@host:port/ex_<index>`) to the program as `DATABASE_URL`, and drops it afterwards. The Dev reuses the Rust runner's `psql`, `database_name` and `database_url` helpers (moved to `mod.rs` if Kotlin and Python both need them by then). Without `DATABASE_URL`, the run stops before the first environment is created and names the example.
- **The varies list.** An entry may say `track = "python"`. Entries without `track` still mean `java`.
- **Java, Rust and Kotlin do not change.** `run-examples content --track java`, `--track rust` (and `--track kotlin`, once C2 Task 1 is merged) report the same counts and warnings as on `main`.
- **Today's tree has no Python example.** `content/` has no `python` block with an `output`. The new job reports 0 examples on `main` and passes, until island 1's PR (Tasks 3–7).
- **The CLI.**
  - `run-examples <content-dir> [--lang pt|en] [--only <island>] [--track java|rust|kotlin|python]`.
  - Without `--track`, every track that has examples runs; a missing toolchain for a track with examples is an error, never a silent skip. With `--track python`, a tree with no Python examples reports 0 and passes.
- **`content.yml`:** a new job `python-examples`, in parallel with the others:
  - `runs-on: ubuntu-latest` (a free standard runner: the repository is public);
  - `astral-sh/setup-uv`, pinned by SHA like every other action, with the uv release read from `pyproject.toml`'s `required-version`, and its cache keyed on `crates/content/data/python-examples/uv.lock`, `.python-version` and `pyproject.toml`;
  - `uv python install` in `crates/content/data/python-examples` (reads `.python-version`), then `uv lock --check` (fails if the table and the lock disagree);
  - the same pinned `postgres` service image and health check as `rust-examples`, with `DATABASE_URL` set the same way;
  - the repository's Rust toolchain and `Swatinem/rust-cache`, to build the content tool;
  - `actions/cache` for `$LAMBDARIA_PYTHON_EXAMPLES_CACHE`, keyed on the three pin files with a restore key, so later runs start warm;
  - a "versions" step printing `uv --version`, the pinned `python3 -VV` and `psql --version`;
  - the Python runner's integration tests (`cargo test -p lambdaria-content --locked --test it -- --ignored run::python_`), then `run-examples content --track python --lang pt`, then `--lang en`;
  - `timeout-minutes: 20`;
  - the other jobs skip the `python_` tests (`--skip python_`), as `java-examples` skips the Rust ones;
  - the existing path filters already cover `crates/content/data/**`; the `concurrency` group already cancels superseded PR runs.
- **Budget.** The project's budget is US$ 5–10 a month and this adds nothing to it:
  - GitHub-hosted standard runners are free for public repositories, and `content.yml` runs only in the public one;
  - uv, CPython builds and PyPI packages are free downloads, cached between runs;
  - the private `lambdaria-quiz` CI does not run examples, so its free minutes are not touched;
  - no paid runner, no larger runner, no external service, no new secret.

  Even so, the job must stay quick, because QA Conteúdo waits on it: see "Done when".

**ADR 034, new section "Python (C3 Task 1)", records:**
- the uv and CPython pins, their sources and the version policy;
- the pin table as dependency groups, transitive resolution, the committed `uv.lock` with hashes, and the `--require-hashes` install into one environment per pin set;
- the six command shapes and their normalization (or five, if profile mode was dropped, and why);
- the environment cache;
- the cleaned environment variables and why `PYTHONHASHSEED` is not fixed;
- the database per example and its SQLAlchemy `DATABASE_URL`;
- the varies `track = "python"` key;
- alternatives rejected:
  - **pip-tools with `pip install --require-hashes`** (lost: one lock file per pin set or one shared environment, a separate Python installer, and slower installs; uv's `export` still produces a hashed `requirements.txt` that plain pip can install, so a reader without uv loses nothing);
  - **one shared environment with every pin** (lost: an undeclared import would run, and the lesson's `deps` would lie);
  - **`actions/setup-python` for the interpreter** (lost: a second pin source; uv installs the same CPython release locally and in CI from one file);
  - **pyright for type checks** (lost: needs Node.js, and its PyPI wrapper downloads Node at run time outside the lock);
  - **a container per example** (lost: slower, and one more image to pin, as ADR 034 said for Rust).

- [ ] **Step 1: Failing tests** (unit tests in `run/python.rs`, beside the helpers):
  - `python_runner_takes_python_blocks`;
  - `other_tracks_are_collected_as_before`;
  - `python_command_shapes_are_parsed`;
  - `unknown_python_command_is_an_error`;
  - `command_file_must_match_heading`;
  - `python_deps_must_be_pin_names`;
  - `each_pin_set_gets_its_own_environment`;
  - `environment_key_covers_pins_lock_python_and_uv`;
  - `traceback_output_includes_stderr_and_exit_1`;
  - `syntax_error_output_is_a_traceback`;
  - `type_check_exit_code_follows_recorded_output`;
  - `lint_exit_code_follows_recorded_output`;
  - `traceback_paths_are_normalized_to_heading_name`;
  - `library_paths_get_fixed_prefixes`;
  - `addresses_are_normalized_in_stderr_only`;
  - `pytest_duration_and_header_are_normalized`;
  - `profile_timings_are_normalized`;
  - `inherited_python_variables_are_removed`;
  - `python_variant_of_core_file_is_collected`;
  - `varies_entry_matches_python_track`;
  - `timeout_applies_to_run_not_prepare`;
  - `missing_uv_or_wrong_release_is_an_error`;
  - `sqlalchemy_pin_needs_database_url`.

  The runs themselves are integration tests in `tests/it/run.rs`, `#[ignore]` unless uv with the pinned release (and `DATABASE_URL` for the database fixture) is present. `python-examples` runs them with `--ignored python_`. They cover:
  - `python_example_runs_and_matches` (a hello-world with an f-string);
  - `python_traceback_example_matches` (an uncaught `ValueError` from `int("abc")`, with PEP 657 carets);
  - `python_syntax_error_matches` (a missing colon, the real message and pointer);
  - `python_undeclared_import_fails` (`import fastapi` without the pin gives `ModuleNotFoundError`, reported as a mismatch);
  - `python_mypy_error_matches` (an `int` passed where `str` is expected, and an unchecked `X | None`);
  - `python_mypy_success_matches`;
  - `python_pytest_mode_matches` (one passing and one failing test);
  - `python_ruff_mode_matches`;
  - `python_dis_mode_matches`;
  - `python_profile_mode_is_stable` (20 runs, if the mode is kept);
  - `python_asyncio_taskgroup_matches` (two children, results printed in order);
  - `python_fastapi_testclient_matches` (a route called in-process);
  - `python_numpy_example_matches`;
  - `python_postgres_example_gets_a_fresh_database`.
- [ ] **Step 2: Implement.** Teaching comments go at:
  - `PythonRunner` as one more `Box<dyn Runner>` (Rust Book ch. 18);
  - the command-shape enum and its `match` (ch. 6, 19);
  - building the `uv` command lines and the environment's `PATH` (ch. 8);
  - the pin-set key with `BTreeSet` and the `HashMap` from key to environment (ch. 8);
  - the `Result` chains (ch. 9);
  - the normalization iterator chains (ch. 13);
  - the child process with its timeout and cleaned environment (ch. 16).
- [ ] **Step 3:** Run `run-examples content --track java` and `--track rust` (and `--track kotlin`, if C2 Task 1 is merged), PT and EN. The results are identical to `main`, with the same counts and warnings. Paste the summaries into the PR.
- [ ] **Step 4:** Run the synthetic Python fixtures locally and in `python-examples`. State in the PR:
  - the cold run time (empty caches) and the warm run time of the job, from the Actions log;
  - the time per example cold and warm, by mode (mypy is the slowest), and the projected time for the full track (about 380 Python examples per language at the end of C3, from 31 masters × about 6 examples, plus the core variants later).
- [ ] **Step 5:** Paste into the PR two real failing runs, captured from `python-examples` (not typed by hand): the traceback fixture and the mypy error fixture, each with its code, its recorded `output` and the job's line showing it matched. Then push a deliberately wrong recorded output on a throwaway commit, paste the job's mismatch report, and revert the commit before review.
- [ ] **Step 6: Commit.** `feat(content): Python example runner`

**Done when:**
- Every test passes, including the ignored ones in `python-examples`.
- The Java and Rust runs (and Kotlin, if merged) report the same numbers as before.
- `content.yml` has every job green.
- **Commands QA Lambdaria runs from a clean checkout** (with uv installed at the pinned release, for example `curl -LsSf https://astral.sh/uv/<release>/install.sh | sh`):
  - `cargo test -p lambdaria-content --locked`;
  - `(cd crates/content/data/python-examples && uv python install && uv lock --check)`;
  - with `DATABASE_URL` set to a local PostgreSQL: `cargo test -p lambdaria-content --locked --test it -- --ignored run::python_`;
  - `cargo run -p lambdaria-content --release --locked -- run-examples crates/content/tests/fixtures/python-content --track python --lang en`, which reports every fixture as matching;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track python`, which reports 0 examples and passes;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track java --lang pt`, with the same summary as `main`.
- **A sample example passes:** QA writes a new 5-line Python example into a scratch copy of the fixture tree (a frozen `@dataclass` printed, then copied with `dataclasses.replace`), records its output by running it with the pinned interpreter, and `run-examples` matches it. QA then changes one character of the recorded output and sees a mismatch.
- **Failures are real:** the PR shows the traceback and the mypy error as captured from CI (Step 5), and they match what QA gets locally with the same pins.
- **Time and cost:** the `python-examples` job runs on a free standard runner, adds no paid service, finishes the fixtures in under 5 minutes cold and under 2 minutes warm, and the PR's projection for the full C3 track is under 10 minutes warm. If the projection is over, the Dev changes the design (for example, one mypy process per batch of type-check examples) before merging, not after.
- The ADR 034 Python section exists, and `docs/content-format.md` and `content/TRANSLATING.md` describe Python examples.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 13, 16, 18, 19.

### Task 2: Python track skeleton (Conteúdo; QA Conteúdo)

**May run in parallel with Task 1:** it has no examples and no outputs.

**Files (public):**
- `content/python/track.toml`: `id = "python"`.
- `content/python/pt.toml` and `content/python/en.toml`: the track's `name` and `intro`.
- For each of the 8 islands, `content/python/<island>/` (folder name = island id, `python-` prefix) with:
  - `island.toml`: `id`, `order` from 1 to 8, `atlas_regions = []`, `bosses = []`. The boss id is added by its boss task, because `check-quiz` requires a listed boss to exist;
  - `pt.toml` and `en.toml`: the island's `name` and a one-sentence `intro`.
- `content/i18n.toml`: add all 8 `python/python-<island>` entries now, because PT and EN are written together, so EN is mandatory from the first master on. Update the comment line that counts the listed tracks.
- `content/GLOSSARY.md`: the Python track and island names in PT and EN, and the Python terms that stay in English in both languages (`traceback`, `f-string`, `dataclass`, `decorator`, `generator`, `iterator`, `context manager`, `comprehension`, `type hint`, `GIL`, `event loop`, `coroutine` used as a term in code, `fixture`, `virtual environment`, `wheel`, `bytecode`). `tools/content/glossary-coverage.sh` passes.
- `content/README.md`: the tree gains `python/`.

**Files (quiz):**
- `python/.gitkeep`.
- `README.md`: the tree gains `python/` and the `bosses/python-*` naming.

**Behavior:**
- `check content` passes with 8 empty islands.
- Staging then shows a Python tab with 8 islands and no masters. Island 1 is open and the others are locked (no boss yet, ADR 031). This is accepted while C3 runs, as C1 and C2 accepted it (choice 5).
- With M4 Task 17 on staging, the dock lists the Python islands and they use the generic island in the Python biome (palm trees, spec 6.1; the dock and world map already have Python colors in `crates/client/src/ui/dock.rs` and `crates/client/src/render/worldmap.rs`). Before Task 17 they are `NoMap` (ADR 040), and the catalog is the way in.

- [ ] **Step 1:** Write the files. Run `check content`, the quiz `check` and `tools/content/glossary-coverage.sh`.
- [ ] **Step 2: Commits.** `feat(content): Python track skeleton` (public) and `chore: Python track folder` (quiz). Quiz PR merged first.

**Done when:**
- Both CIs are green.
- QA Conteúdo sees the Python tab on staging after the public merge's deploy.
- QA Conteúdo checks that the glossary has every island name in both languages.
- Not visual: the catalog already exists and nothing in its look changes.

**Reference:** none (content only).

### Tasks 3–41: Python masters and bosses, one island per PR (Conteúdo; QA Conteúdo)

**One island per PR (owner, 2026-12-13).** Each island is delivered as **one task**: all its masters and its boss in **one PR pair**, the quiz PR merged first and then the public PR, after QA Conteúdo approves both current heads and every CI is green. The per-master and boss task numbers below (Tasks 3–41) are kept as the island's **checklist**, so the specs, prerequisites and cross-references stay addressable; they are not separate PRs or board rows. Core variants (Tasks 42–65 and 68–72) still go in batches of 3–5 masters.

| Island task | Checklist | Island | PR pair |
|---|---|---|---|
| Island 1 | Tasks 3–7 | `python-fundamentals` | 4 masters + `python-indent-imp` |
| Island 2 | Tasks 8–12 | `python-objects-and-types` | 4 masters + `python-alias-specter` |
| Island 3 | Tasks 13–17 | `python-collections` | 4 masters + `python-exhausted-iterator` |
| Island 4 | Tasks 18–21 | `python-errors` | 3 masters + `python-bare-except` |
| Island 5 | Tasks 22–26 | `python-concurrency` | 4 masters + `python-blocked-loop` |
| Island 6 | Tasks 27–31 | `python-backend` | 4 masters + `python-unvalidated-payload` |
| Island 7 | Tasks 32–36 | `python-tooling` | 4 masters + `python-flaky-fixture` |
| Island 8 | Tasks 37–41 | `python-runtime` | 4 masters + `python-hot-loop` |

- **Board row:** one per island, `owner = Conteúdo`, title `[Conteúdo] C3 Tasks X–Y: island N <island-id>` (for example `[Conteúdo] C3 Tasks 3–7: island 1 python-fundamentals`).
- **Inside the PR,** one commit per master and one for the boss is recommended (it makes review and a revert easy), but the PR is reviewed and merged as a whole.
- **Prerequisites across islands** point only to earlier islands, which are merged before the next island's PR opens. Prerequisites inside an island (for example Task 19 on Task 18) are satisfied in the same PR.
- **Size.** An island PR is about 4–5 masters (roughly 20k words of lesson text per language, plus the quiz). If one goes over about 35k words per language, the Tech Lead splits it into two PR pairs (masters, then masters plus boss) before delegating, and records the split on the board row. The boss is always in the island's last pair, because `check-quiz` requires its masters to exist.

**Gate: no island task starts before Task 1 is on `main`.** As in C2, Conteúdo does not draft masters ahead on the runner's branch: the outputs must come from the merged runner.

The work goes island by island, in order. Inside an island task, the masters are written in their `NN` order, then the boss.

**Checklist for every master of the island:**
- [ ] **Step 1:** Write `content/python/<island>/<NN>-<master-id>/`:
  - `meta.toml`: `id`, `order`, `techniques`, `topic`, an `npc_look` from the existing look fields, chapters, files, `deps` (pin names), commands and `prerequisites`. No `atlas_id` and no `atlas_page` (spec 6.5: new masters have no "Open in Atlas" link);
  - `pt.md` and `en.md`: the front matter (title, NPC name, `hello`, `after`, technique names and descriptions) and the chapters.

  Write the same master in `lambdaria-quiz/python/<island>/<NN>-<master-id>/` (`meta.toml`, `pt.toml`, `en.toml`). PT and EN are written together, and neither is a translation afterthought.
- [ ] **Step 2: Shape**, in the Atlas sizes. These are the C0 averages per master: about 11.6 questions, 1.6 traps, 3.9 incidents and 3 techniques.
  - 4 required chapters plus 1 extra. Each chapter has an idea file, one or two examples with real outputs, and 2–3 questions.
  - 1–2 traps (`find the line`, with an optional `nature` of `practice` or `security`) and 3–4 incidents (a log plus a question).
  - 10–14 questions in all, with at least 2 `bug` and 2 `complete`, the rest `choice`. All are tagged `python`.
  - Notes on the lines that teach the point. Side panels where a table or a flow explains better than prose.
  - **"See it in":** Lambdaria has no Python code, so no lesson points at a Lambdaria file as if it were Python. Where the task names a Lambdaria file, it is a **comparison** ("the same idea in Lambdaria's Rust: ..."), by path, without copying its code. Where the task says "no Lambdaria link", the idea file names none.
  - Python docs references as "see the Python docs, \"<page title>\"" in the idea text or a note, and PEPs by number and title. Library docs by their own page titles.
- [ ] **Step 3: Commit** `feat(content): python <master-id>` in each repository, on the island's branches.

**Checklist for the island's boss:**
- [ ] **Step 4:** Write `lambdaria-quiz/bosses/<boss-id>/`:
  - `meta.toml`: `island = "python/<island>"`, `requires` (all the island's masters), 8 phase 1 attacks (formats `stack`, `log` and `ticket`, each one's right technique taught by a required master) and 4 phase 2 items (`choice`, `bug` or `complete`, tagged `python`);
  - `pt.toml` and `en.toml`: the name, lines, attack texts and phase 2 texts.
- [ ] **Step 5:** Add the boss id to `content/python/<island>/island.toml` `bosses`. Commit `feat(content): python boss <boss-id>` in each repository.

**Then, once per island:**
- [ ] **Step 6:** Run, from both checkouts side by side:
  - `run-examples content --track python --only python/<island> --lang pt`, then `--lang en`;
  - `check content`;
  - `check-quiz` (no baseline writes);
  - `pair --n 10 --seed <PR number>`.
- [ ] **Step 7:** Open both PRs (titles `feat(content): python island N <island-id>`) and link them. Paste the `pair` output and the `run-examples` summaries into the quiz PR body, with the list of masters and the boss. Send both to QA Conteúdo.

**Done when (every island task):**
- `ci`, `content.yml` (all jobs) and the quiz `check` (run against the public branch) are green.
- `check content` reports no length warning, and the PT/EN structure is equal for every master.
- `check-quiz` reports no gap or length finding, with no baseline change, and the boss passes it (techniques taught by its required masters).
- Every `output` was produced by `run-examples`. QA Conteúdo reruns one example of each master from a clean checkout.
- QA Conteúdo approves both heads after the `pair` review and the originality spot-check (3 paragraphs per master).
- The pair is merged quiz first, then public, and `deploy-staging` is green.
- On staging, QA Conteúdo plays one chapter of each master, then beats the boss with an account that has done the island, and the next Python island opens. For island 1, QA Conteúdo also confirms a guest can play it and fight the boss.
- The boss shows the generic figure. Not visual: no Designer review.

**Reference:** listed per master. "Python docs" means docs.python.org/3, given by page title and path (`tutorial/errors.html`); every page and PEP below was checked to exist on 2026-12-13 (docs at 3.15.3). Library docs are given by title and site. The boss checklist items have no reference (content only).

#### Island 1 · `python-fundamentals`

**Delivery:** Tasks 3–7 ship together as one PR pair (one island per PR).

**Task 3 · 01 `python-first-program`**
- **Chapters:**
  1. a first program (`python3 hello.py`, `print`, a script runs top to bottom, no `main` required);
  2. names and values (assignment binds a name, dynamic typing, `type()`, PEP 8 names);
  3. reading a traceback (most recent call last, the PEP 657 carets, `NameError`), shown with a run that fails, and a `SyntaxError` with its pointer;
  4. f-strings (`{name}`, `{expr!r}`, `{price:.2f}`, `{x=}`), and `print(..., file=sys.stderr)` for errors;
  5. extra: what `python3` does (compile, then run bytecode; `.pyc` files), the REPL, and template strings (PEP 750) as a glimpse.
- **Traps:** a misspelled name in a branch that only fails when the branch runs. **Incidents:** errors lost because they went to stdout; a typo in rarely-run code that crashed in production.
- **See it in:** no Lambdaria link (no Python code). Compare: Lambdaria's own first program, `crates/server/src/main.rs`, where the compiler finds a misspelled name before anything runs.
- **Reference:** Python docs "An Informal Introduction to Python" (`tutorial/introduction.html`), "Errors and Exceptions" (`tutorial/errors.html`), "Input and Output" (`tutorial/inputoutput.html`), "Lexical analysis" (`reference/lexical_analysis.html`, f-strings); PEP 8, PEP 657, PEP 750.

**Task 4 · 02 `python-types-and-control-flow`**
- **Chapters:**
  1. numbers (`int` grows without overflow, `float` is IEEE 754, `0.1 + 0.2`, `round` and ties to even);
  2. `//` and `%` with negative numbers, and `decimal.Decimal` (from strings) and `fractions.Fraction` for exact values;
  3. `str` and `bool` (immutable strings, indexes and slices, truthiness, `None` and `is None`);
  4. control flow (`if`/`elif`, `for` over `range`, `while`, `break` and loop `else`, `match` with literal, sequence and class patterns);
  5. extra: what an unbounded `int` costs, and the limit on converting huge `int`s to `str`.
- **Traps:** `if not quantity:` treating `0` as missing. **Incidents:** a total off by a cent after summing `float`s; a negative remainder that surprised a pagination routine.
- **See it in:** no Lambdaria link. Compare: checked tile math in `crates/shared/src/path.rs`, where Rust integers have a fixed size and Python's do not.
- **Reference:** Python docs "Built-in Types" (`library/stdtypes.html`), "decimal" (`library/decimal.html`), "Floating-Point Arithmetic: Issues and Limitations" (`tutorial/floatingpoint.html`), "More Control Flow Tools" (`tutorial/controlflow.html`); PEP 636 (pattern matching tutorial).

**Task 5 · 03 `python-functions-and-arguments`**
- **Chapters:**
  1. `def`, `return`, the implicit `None`, docstrings;
  2. default arguments are evaluated once: the mutable default, and `None` as the default;
  3. `*args`, `**kwargs`, keyword-only (`*`) and positional-only (`/`) parameters, unpacking at the call;
  4. scope: local vs global, `UnboundLocalError`, `global` and why to avoid it (closures and `nonlocal` come in island 3);
  5. extra: functions are objects (pass them, store them), and `functools.partial` as a first look.
- **Traps:** a list default shared by every call. **Incidents:** a cart log that kept items from an earlier request; two same-typed positional arguments swapped at a call.
- **See it in:** no Lambdaria link.
- **Reference:** Python docs "More Control Flow Tools" (`tutorial/controlflow.html`, defining functions), "Compound statements" (`reference/compound_stmts.html`, function definitions), "Execution model" (`reference/executionmodel.html`); PEP 257, PEP 3102, PEP 570.

**Task 6 · 04 `python-modules-and-imports`**
- **Chapters:**
  1. a file is a module: `import`, `from ... import`, a module runs once and lives in `sys.modules`;
  2. where imports come from: `sys.path`, the script's folder first, and a local file that shadows a stdlib module (an example named after a stdlib module, on purpose);
  3. `__name__ == "__main__"`, and `python3 -m`;
  4. packages, `__init__.py`, relative imports, `__all__` and `import *`, circular imports (package trees shown as `text`, not run);
  5. extra: lazy imports (PEP 810, new in 3.15) and import time at startup.
- Examples are one file each; multi-file packages are shown without an output (Global Constraints).
- **Traps:** a local file named like a stdlib module. **Incidents:** a circular-import `ImportError` log; slow startup from heavy imports at module level.
- **See it in:** no Lambdaria link. Compare: the module tree declared in `crates/shared/src/lib.rs` (and the C1 master `rust-modules-and-crates`).
- **Reference:** Python docs "Modules" (`tutorial/modules.html`), "The import system" (`reference/import.html`), "__main__ — Top-level code environment" (`library/__main__.html`); PEP 328, PEP 810.

**Task 7 · boss `python-indent-imp`.** It requires Tasks 3–6.

#### Island 2 · `python-objects-and-types`

**Delivery:** Tasks 8–12 ship together as one PR pair (one island per PR).

**Task 8 · 01 `python-names-and-mutability`**
- **Chapters:**
  1. everything is an object; names are references; `is` vs `==` (printed as booleans, never as `id` values);
  2. mutable vs immutable: list vs tuple, `str`, and `+=` on each;
  3. aliasing: two names, one list; arguments are passed by assignment, so a function can change the caller's list;
  4. copies: slicing, `copy.copy`, `copy.deepcopy`, and the `[[0] * 3] * 3` grid;
  5. extra: reference counts as a first look (`sys.getrefcount`), and why `is` on small numbers seems to work.
- **Traps:** a grid built with `[[0] * n] * n`. **Incidents:** a shared config dict changed by one request for all; an `is` comparison of numbers that failed only on large values.
- **See it in:** no Lambdaria link. Compare: Rust's moves and borrows, the C1 masters `rust-ownership-moves` and `rust-borrowing`, where aliasing a mutable value is a compile error.
- **Reference:** Python docs "Data model" (`reference/datamodel.html`, objects, values and types), "copy" (`library/copy.html`), "Programming FAQ" (`faq/programming.html`, the questions on changed lists and default values).
- **Prerequisite:** Task 5.

**Task 9 · 02 `python-classes-and-dunder-methods`**
- **Chapters:**
  1. classes, `__init__`, instance vs class attributes;
  2. `__repr__`, `__str__`, `__eq__` and `__hash__` (defining `__eq__` sets `__hash__` to `None`), ordering with `functools.total_ordering`;
  3. `@property` and setters for invariants; `_private` by convention, name mangling with `__`;
  4. inheritance, `super()`, the MRO, `@classmethod` factories and `@staticmethod`;
  5. extra: descriptors, the machinery behind `property` and methods.
- **Traps:** a mutable class attribute shared by every instance. **Incidents:** a `TypeError: unhashable type` log after `__eq__` was added; logs full of default `repr`s that identify nothing.
- **See it in:** no Lambdaria link. Compare: derived and hand-written trait impls (`Debug`, `PartialEq`, `Hash`) on the types of `crates/shared/src/content.rs`.
- **Reference:** Python docs "Classes" (`tutorial/classes.html`), "Data model" (`reference/datamodel.html`, special method names), "Descriptor Guide" (`howto/descriptor.html`), "Built-in Functions" (`library/functions.html`, `property`, `classmethod`).
- **Prerequisite:** Task 8.

**Task 10 · 03 `python-dataclasses-and-enums`**
- **Chapters:**
  1. `@dataclass`: the generated `__init__`, `__repr__` and `__eq__`; `field(default_factory=list)`;
  2. `frozen=True`, `slots=True`, `order=True`, and `dataclasses.replace`;
  3. `Enum`, `StrEnum`, `auto`, and `match` over enum members;
  4. choosing a record: dataclass vs `NamedTuple` vs `TypedDict` vs a plain dict;
  5. extra: `frozendict` (PEP 814, new in 3.15), and how frozen a frozen dataclass with a list field really is.
- **Traps:** a frozen dataclass holding a list that is changed anyway. **Incidents:** a status stored as a raw string with a typo; a record type changed from tuple to dict that broke unpacking callers.
- **See it in:** no Lambdaria link. Compare: the derived structs and enums of `crates/shared/src/protocol.rs`.
- **Reference:** Python docs "dataclasses" (`library/dataclasses.html`), "enum" (`library/enum.html`), "Enum HOWTO" (`howto/enum.html`), "typing" (`library/typing.html`, `NamedTuple`, `TypedDict`); PEP 557, PEP 814.
- **Prerequisite:** Task 9.

**Task 11 · 04 `python-type-hints-and-mypy`**
- **Chapters:**
  1. annotations: hints are not checked at run time (an example runs with the wrong type);
  2. `mypy --strict`: the first type error, in type-check mode;
  3. `X | None` and narrowing with `is None`, `isinstance` and early returns; `TypeIs`;
  4. `Literal`, `Final`, `NewType` for ids, and `assert_never` for an exhaustive `match`;
  5. extra: annotations are evaluated lazily since 3.14 (PEP 649 and PEP 749, `annotationlib`), and gradual typing with `Any`.
- **Traps:** an `X | None` used without narrowing. **Incidents:** an `AttributeError: 'NoneType' object has no attribute` log; a JSON field typed `int` that arrived as a string.
- **See it in:** no Lambdaria link. Compare: Rust's `Option` in `crates/shared/src/world.rs` (`may_enter` returns a reason or nothing), checked by the compiler as mypy checks `X | None`.
- **Reference:** Python docs "typing" (`library/typing.html`), "Annotations Best Practices" (`howto/annotations.html`); mypy docs "Getting started", "Type narrowing"; PEP 484, PEP 604, PEP 749.
- **Prerequisite:** Task 10.

**Task 12 · boss `python-alias-specter`.** It requires Tasks 8–11.

#### Island 3 · `python-collections`

**Delivery:** Tasks 13–17 ship together as one PR pair (one island per PR).

**Task 13 · 01 `python-built-in-collections`**
- **Chapters:**
  1. lists: slicing, `append` vs `extend`, `sort` vs `sorted`, `key=`;
  2. dicts: insertion order is guaranteed, `get`, `setdefault`, `defaultdict`, `Counter`;
  3. sets and `frozenset`: membership in constant time, and why the order of a set of strings changes between runs (printed sorted; the lesson explains, never prints the raw order);
  4. comprehensions (list, dict, set) and unpacking in comprehensions (PEP 798, new in 3.15);
  5. extra: `deque`, `heapq`, `bisect`, and choosing a structure.
- **Traps:** removing items from a list while iterating it. **Incidents:** a report whose order changed between runs because it iterated a set; a `KeyError` on a missing key in a hot path.
- **See it in:** no Lambdaria link. Compare: `BTreeMap` and `BTreeSet` in `crates/shared/src/progress.rs`, chosen for a fixed order.
- **Reference:** Python docs "Data Structures" (`tutorial/datastructures.html`), "Built-in Types" (`library/stdtypes.html`), "collections" (`library/collections.html`), "Sorting Techniques" (`howto/sorting.html`); PEP 798.
- **Prerequisite:** Task 8.

**Task 14 · 02 `python-iterators-and-generators`**
- **Chapters:**
  1. iterable vs iterator: `iter`, `next`, `StopIteration`, what `for` does;
  2. generator functions and `yield`: nothing runs until asked;
  3. generator expressions, pipelines, `yield from`, and `itertools` (`islice`, `chain`, `groupby`, `batched`);
  4. an iterator runs once: a `zip`, `map` or generator read twice;
  5. extra: `send`, and generators as the ancestors of coroutines.
- **Traps:** a generator consumed twice. **Incidents:** a memory spike from building a list instead of streaming a file; `groupby` on unsorted data splitting a group.
- **See it in:** no Lambdaria link. Compare: the lazy iterator chains in `crates/content/src/check.rs`.
- **Reference:** Python docs "Functional Programming HOWTO" (`howto/functional.html`), "itertools" (`library/itertools.html`), "Expressions" (`reference/expressions.html`, yield expressions); PEP 255, PEP 289, PEP 380.
- **Prerequisite:** Task 13.

**Task 15 · 03 `python-closures-and-decorators`**
- **Chapters:**
  1. functions as values, `lambda`, `sorted(key=...)`, and comprehensions instead of `map`/`filter`;
  2. closures, LEGB, `nonlocal`, and late binding: lambdas made in a loop that all see the last value;
  3. decorators: a function that wraps a function, `functools.wraps`, decorators with arguments;
  4. `functools.cache` and `lru_cache(maxsize=...)`, `partial`, `singledispatch`;
  5. extra: class decorators and callable objects (`__call__`).
- **Traps:** closures in a loop capturing the loop variable. **Incidents:** logs and tracebacks naming `wrapper` because a decorator dropped `wraps`; memory growth from an unbounded `cache` keyed by user input.
- **See it in:** no Lambdaria link. Compare: closures and their captures in the C1 master `rust-iterators-closures`.
- **Reference:** Python docs "functools" (`library/functools.html`), "Compound statements" (`reference/compound_stmts.html`, decorators), "Execution model" (`reference/executionmodel.html`, naming and binding); PEP 318, PEP 3104.
- **Prerequisite:** Task 5.

**Task 16 · 04 `python-generics-and-protocols`**
- **Chapters:**
  1. duck typing, and `collections.abc` types (`Iterable`, `Sequence`, `Mapping`) for parameters;
  2. ABCs (`abc.ABC`, `abstractmethod`) vs `Protocol` (structural typing), checked by mypy in type-check mode;
  3. generics with PEP 695 syntax (`def first[T](items: Sequence[T]) -> T`, `class Box[T]`), bounds, `type` aliases;
  4. variance: `list` is invariant, `Sequence` is covariant, shown as a mypy error;
  5. extra: `runtime_checkable` and its limits; generics are not checked at run time.
- **Traps:** a `list[Dog]` passed where `list[Animal]` is expected and then appended to. **Incidents:** a plugin object missing a method, found only when the method was called.
- **See it in:** no Lambdaria link. Compare: traits as structural contracts in the C1 master `rust-generics-traits`, and the `T: Serialize` helpers in `crates/shared/src/protocol.rs`.
- **Reference:** Python docs "typing" (`library/typing.html`, generics and protocols), "collections.abc" (`library/collections.abc.html`), "abc" (`library/abc.html`); mypy docs "Protocols and structural subtyping", "Generics"; PEP 544, PEP 695.
- **Prerequisite:** Task 11.

**Task 17 · boss `python-exhausted-iterator`.** It requires Tasks 13–16.

#### Island 4 · `python-errors`

**Delivery:** Tasks 18–21 ship together as one PR pair (one island per PR).

**Task 18 · 01 `python-exceptions`**
- **Chapters:**
  1. `raise`, the uncaught traceback and exit code 1;
  2. `try`/`except`/`else`/`finally`, catching specific types;
  3. the hierarchy: `BaseException` vs `Exception`, `KeyboardInterrupt` and `SystemExit`, and why a bare `except:` is wrong;
  4. chaining: `raise ... from err`, the implicit "During handling of the above exception" context, `from None`;
  5. extra: EAFP vs LBYL, and `return` inside `finally` (PEP 765).
- **Traps:** `except: pass`. **Incidents:** a log where a re-raised error lost its cause; a process that ignored Ctrl-C because a bare `except` caught `KeyboardInterrupt`.
- **See it in:** no Lambdaria link. Compare: `ExitCode` in `crates/content/src/main.rs`.
- **Reference:** Python docs "Errors and Exceptions" (`tutorial/errors.html`), "Built-in Exceptions" (`library/exceptions.html`), "Compound statements" (`reference/compound_stmts.html`, the try statement); PEP 3134, PEP 765.

**Task 19 · 02 `python-context-managers`**
- **Chapters:**
  1. `with open(...)`: the file closes even when the block raises;
  2. `__enter__` and `__exit__`, and what `__exit__` returning true does (it suppresses);
  3. `contextlib.contextmanager`, `suppress`, `closing`;
  4. `ExitStack` for a variable number of resources, and `async with` as a first look;
  5. extra: `try`/`finally` vs `with`, and why `__del__` is not a cleanup plan.
- **Traps:** files opened without `with` in a loop. **Incidents:** a "Too many open files" log; a lock never released after an exception.
- **See it in:** no Lambdaria link. Compare: `Drop` in Rust (the C1 master `rust-smart-pointers`), and try-with-resources in the Java track's `exceptions`.
- **Reference:** Python docs "contextlib" (`library/contextlib.html`), "Compound statements" (`reference/compound_stmts.html`, the with statement), "Data model" (`reference/datamodel.html`, context managers); PEP 343.
- **Prerequisite:** Task 18.

**Task 20 · 03 `python-error-modeling`**
- **Chapters:**
  1. a domain exception hierarchy, and catching by base class;
  2. domain errors vs bugs: what raises, what returns `None` or a result object;
  3. `ExceptionGroup` and `except*`, and `add_note`;
  4. logging exceptions: `logger.exception` keeps the traceback; no secrets in messages;
  5. extra: `warnings` for deprecations, and validation that collects every error instead of the first.
- **Traps:** an error message that includes a password (`nature = "security"`). **Incidents:** a log with `str(e)` and no traceback; a batch of parallel failures where only the first was reported.
- **See it in:** no Lambdaria link. Compare: `load_tree` collecting `Vec<ContentError>` (`crates/content/src/lesson.rs`, `crates/content/src/error.rs`).
- **Reference:** Python docs "Built-in Exceptions" (`library/exceptions.html`, exception groups), "logging" (`library/logging.html`), "Logging HOWTO" (`howto/logging.html`), "warnings" (`library/warnings.html`); PEP 654, PEP 678.
- **Prerequisites:** Tasks 10 and 18.

**Task 21 · boss `python-bare-except`.** It requires Tasks 18–20.

#### Island 5 · `python-concurrency`

**Delivery:** Tasks 22–26 ship together as one PR pair (one island per PR).

**Task 22 · 01 `python-threads-and-the-gil`**
- **Chapters:**
  1. `threading.Thread`, `start`, `join`; results collected, then printed in order;
  2. the GIL: one thread runs Python bytecode at a time; I/O-bound vs CPU-bound work, explained with counts, never timings;
  3. races: `dis` shows that `counter += 1` is several instructions; `Lock` fixes it (the lost update is explained, not printed, because it does not reproduce on every run);
  4. `queue.Queue` for producers and consumers, `threading.Event` to stop;
  5. extra: free-threaded CPython (PEP 703, supported since PEP 779) and what it changes for your code.
- **Traps:** a shared counter updated without a lock. **Incidents:** lost updates in a counter under load; a CPU-bound job that got no faster with 8 threads.
- **See it in:** no Lambdaria link. Compare: Lambdaria's server keeps shared state in one task per room (`crates/server/src/room.rs`, ADR 010); the C1 master `rust-threads-send-sync`.
- **Reference:** Python docs "threading" (`library/threading.html`), "queue" (`library/queue.html`), "Glossary" (`glossary.html`, global interpreter lock), "Python support for free threading" (`howto/free-threading-python.html`); PEP 703, PEP 779.
- **Prerequisites:** Tasks 8 and 19.

**Task 23 · 02 `python-asyncio-basics`**
- **Chapters:**
  1. `async def`, `await`, `asyncio.run`; a coroutine called without `await` and its `RuntimeWarning`;
  2. `create_task` and `gather`, results in order;
  3. `TaskGroup`: structured concurrency; a failed child cancels its siblings and surfaces as an `ExceptionGroup`;
  4. one thread runs the loop: a `time.sleep` stalls every task (shown by order, not time); `asyncio.to_thread`;
  5. extra: `async for`, `async with`, async generators.
- **Traps:** `time.sleep` inside a coroutine. **Incidents:** a latency log where one blocking call froze every request; a "coroutine was never awaited" warning that hid lost work.
- **See it in:** no Lambdaria link. Compare: Tokio tasks and `tokio::select!` in `crates/server/src/ws.rs`.
- **Reference:** Python docs "Coroutines and Tasks" (`library/asyncio-task.html`), "A Conceptual Overview of asyncio" (`howto/a-conceptual-overview-of-asyncio.html`), "Developing with asyncio" (`library/asyncio-dev.html`); PEP 492, PEP 3156.
- **Prerequisites:** Tasks 14 and 20.

**Task 24 · 03 `python-asyncio-cancellation-and-timeouts`**
- **Chapters:**
  1. cancellation: `task.cancel()`, `CancelledError` raised at an `await`, cleanup in `finally`;
  2. `asyncio.timeout` and `wait_for` (with the 20× margin of the Global Constraints);
  3. never swallow `CancelledError` (a `BaseException`); `shield`;
  4. limiting concurrency: `Semaphore`, a bounded `asyncio.Queue` and backpressure;
  5. extra: graceful shutdown of a set of tasks.
- **Traps:** an `except BaseException` that eats cancellation. **Incidents:** calls to a slow dependency piling up without a timeout; memory growth behind an unbounded queue.
- **See it in:** no Lambdaria link. Compare: the timeouts and limits in `crates/server/src/limit.rs`.
- **Reference:** Python docs "Coroutines and Tasks" (`library/asyncio-task.html`, timeouts and cancellation), "Synchronization Primitives" (`library/asyncio-sync.html`), "Queues" (`library/asyncio-queue.html`).
- **Prerequisite:** Task 23.

**Task 25 · 04 `python-processes-and-executors`**
- **Chapters:**
  1. `concurrent.futures`: `ThreadPoolExecutor` and `ProcessPoolExecutor`; `map` keeps input order;
  2. processes for CPU work: arguments are pickled, the `__main__` guard, start methods;
  3. what cannot be pickled (a lambda, an open file), shown with its real error;
  4. calling executors from asyncio (`run_in_executor`, `to_thread`);
  5. extra: subinterpreters (`concurrent.interpreters`, PEP 734) and `InterpreterPoolExecutor`.
- **Traps:** a process pool started without the `__main__` guard. **Incidents:** a `PicklingError` log; a pool with more processes than cores that slowed a machine down.
- **See it in:** no Lambdaria link. Compare: `spawn_blocking`, Tokio's way to move blocking work off the async threads, named as an idea.
- **Reference:** Python docs "concurrent.futures" (`library/concurrent.futures.html`), "multiprocessing" (`library/multiprocessing.html`), "pickle" (`library/pickle.html`), "concurrent.interpreters" (`library/concurrent.interpreters.html`); PEP 734.
- **Prerequisites:** Tasks 6 and 22.

**Task 26 · boss `python-blocked-loop`.** It requires Tasks 22–25.

#### Island 6 · `python-backend`

**Delivery:** Tasks 27–31 ship together as one PR pair (one island per PR).

**Task 27 · 01 `python-fastapi-routing`**
- **Chapters:**
  1. a FastAPI app and path operations, called in-process with `TestClient`;
  2. path and query parameters from type hints, and the automatic 422;
  3. status codes, `HTTPException`, and exception handlers;
  4. `Depends` for shared request logic, and `APIRouter` for grouping;
  5. extra: running with uvicorn (shown, not run), and sync endpoints in the threadpool vs `async def`.
- **Traps:** an error handler that answers 200. **Incidents:** a 500 log from parsing an unvalidated value by hand; a blocking call inside an `async def` endpoint.
- **See it in:** no Lambdaria link. Compare: Lambdaria's Axum routes in `crates/server/src/content/routes.rs`.
- **Reference:** FastAPI docs "First Steps", "Path Parameters", "Query Parameters", "Handling Errors", "Testing", "Dependencies", "Concurrency and async / await" (fastapi.tiangolo.com).
- **Prerequisites:** core `http-rest`; Tasks 11, 15 and 23.

**Task 28 · 02 `python-pydantic-validation`**
- **Chapters:**
  1. `BaseModel`, `model_validate_json`, and the `ValidationError` report;
  2. `Field` constraints, validators, strict vs lax mode (a `"42"` that becomes `42`);
  3. discriminated unions for messages, with a `Literal` tag;
  4. `model_dump`, extra fields (`forbid` vs `ignore`), and defaults so old clients keep working;
  5. extra: request bodies in FastAPI with the same models.
- **Traps:** a new required field that breaks old clients. **Incidents:** a field silently dropped by `extra="ignore"`; a lax coercion that accepted a malformed value.
- **See it in:** no Lambdaria link. Compare: the tagged, versioned envelope in `crates/shared/src/protocol.rs` (ADR 002).
- **Reference:** Pydantic docs "Models", "Validators", "Unions", "Serialization", "Validation Errors" (docs.pydantic.dev); FastAPI docs "Request Body".
- **Prerequisites:** Tasks 10 and 11.

**Task 29 · 03 `python-sqlalchemy-postgres`**
- **Chapters:**
  1. the engine and its connection pool, from `DATABASE_URL`;
  2. Core: `text()` with bound parameters vs SQL built with an f-string, and SQL injection; `select()`;
  3. transactions: `engine.begin()`, `Session` with `session.begin()`, rollback when the block raises;
  4. ORM models (`DeclarativeBase`, `Mapped`), the N+1 of lazy loading, and `selectinload` (statements counted, deterministic);
  5. extra: migrations as an idea (Alembic named, not pinned), and pool sizing.
- **Traps:** a query built with an f-string from input (`nature = "security"`). **Incidents:** a pool timeout log; a log of 101 queries for one page.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/db.rs` and `crates/server/migrations/` (ADR 022).
- **Reference:** SQLAlchemy docs "SQLAlchemy Unified Tutorial", "Connection Pooling", "Session Basics", "Relationship Loading Techniques", "PostgreSQL" (docs.sqlalchemy.org, 2.1, the pg8000 dialect).
- **Prerequisites:** core `relational-sql`, `transactions-acid` and `orm-jpa-n1`; Task 19.

**Task 30 · 04 `python-fastapi-websockets-and-middleware`**
- **Chapters:**
  1. a WebSocket endpoint, tested in-process with `TestClient.websocket_connect`;
  2. a room: broadcasting to a set of connections, and removing a socket on disconnect;
  3. middleware: request ids and logging without secrets;
  4. a rate limit (a token bucket in a dependency, with an injected clock) and message size limits;
  5. extra: lifespan (startup and shutdown) and draining connections.
- **Traps:** logging the `Authorization` header (`nature = "security"`). **Incidents:** one slow client stalling a broadcast; memory growth from sockets never removed after a disconnect.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/ws.rs`, `crates/server/src/room.rs` and `crates/server/src/limit.rs`.
- **Reference:** FastAPI docs "WebSockets", "Middleware", "Lifespan" (`advanced/lifespan/`).
- **Prerequisites:** Tasks 24 and 27.

**Task 31 · boss `python-unvalidated-payload`.** It requires Tasks 27–30.

#### Island 7 · `python-tooling`

**Delivery:** Tasks 32–36 ship together as one PR pair (one island per PR).

**Task 32 · 01 `python-packaging-and-environments`**
- **Chapters:**
  1. why virtual environments (PEP 668, "externally managed"), `python3 -m venv` (shown), and a runnable check of `sys.prefix` vs `sys.base_prefix`;
  2. `pyproject.toml` (PEP 621), build backends, dependency groups (PEP 735);
  3. locks with hashes: `uv.lock`, `pylock.toml` (PEP 751), `pip install --require-hashes`; a runnable example reads installed versions with `importlib.metadata`;
  4. `python3 -m` entry points, and inline script metadata (PEP 723);
  5. extra: wheels vs sdists, and the supply chain (typosquatting, hash pinning).
- Commands and `pyproject.toml` files are shown without an output (Global Constraints).
- **Traps:** a requirements file with open version ranges and no hashes. **Incidents:** a CI log broken by a dependency's new major release; an install that pulled a typosquatted package.
- **See it in:** no Lambdaria link. Compare: the root `Cargo.toml` and `Cargo.lock` (ADR 001), and this track's own pins in `crates/content/data/python-examples/` (Task 1).
- **Reference:** Python docs "Virtual Environments and Packages" (`tutorial/venv.html`), "venv" (`library/venv.html`); Python Packaging User Guide "Writing your pyproject.toml"; uv docs "Locking and syncing", "Managing dependencies"; pip docs "Secure installs"; PEP 621, PEP 668, PEP 723, PEP 735, PEP 751.
- **Prerequisite:** Task 6.

**Task 33 · 02 `python-pytest-basics`**
- **Chapters:**
  1. a test function, a plain `assert`, and the `-q` report (test mode);
  2. assertion rewriting: reading a failing comparison;
  3. `pytest.raises(..., match=...)` and `pytest.approx`;
  4. one behavior per test, names, arrange–act–assert;
  5. extra: `unittest` and `doctest` in the stdlib, and when they fit.
- **Traps:** `assert (value, "message")`, a tuple that is always true. **Incidents:** a CI log where a test passed because its exception was caught inside it.
- **See it in:** no Lambdaria link. Compare: `crates/content/tests/`.
- **Reference:** pytest docs "Get Started", "How to write and report assertions in tests", "Good Integration Practices"; Python docs "unittest" (`library/unittest.html`), "doctest" (`library/doctest.html`).

**Task 34 · 03 `python-pytest-fixtures-and-fakes`**
- **Chapters:**
  1. fixtures, scopes, `yield` fixtures for teardown, `tmp_path`;
  2. `parametrize`;
  3. fakes vs mocks: an injected clock, `monkeypatch`, `unittest.mock` with `autospec`;
  4. async tests with the AnyIO plugin, and FastAPI routes in tests;
  5. extra: flaky tests (order dependence, shared state, real sleeps).
- **Traps:** a `Mock` without a spec that accepts a misspelled method. **Incidents:** a flaky test caused by module-level shared state; a patch applied at the wrong import path.
- **See it in:** no Lambdaria link. Compare: the injected clock in `crates/server/src/clock.rs` and `KeySource` in `crates/server/src/receipt.rs`.
- **Reference:** pytest docs "How to use fixtures", "How to parametrize fixtures and test functions", "How to monkeypatch/mock modules and environments", "Flaky tests"; Python docs "unittest.mock" (`library/unittest.mock.html`); AnyIO docs "Testing with AnyIO".
- **Prerequisites:** Tasks 23, 27 and 33.

**Task 35 · 04 `python-lint-format-and-type-checks`**
- **Chapters:**
  1. Ruff lint (lint mode): rules, fixes, `noqa` with a reason;
  2. Ruff format (`--diff` mode), PEP 8, and why a formatter ends style debates;
  3. mypy in CI: `--strict`, configuration in `pyproject.toml`, typing an old codebase step by step;
  4. a CI pipeline: lint, format check, types, tests (YAML shown, not run);
  5. extra: docstrings (PEP 257), and `-W error` so warnings fail tests.
- **Traps:** a blanket `# type: ignore` or `# noqa`. **Incidents:** a CI log failing after an unpinned tool upgrade; a `None` bug that mypy would have caught.
- **See it in:** no Lambdaria link. Compare: `.github/workflows/ci.yml` (fmt, clippy with `-D warnings`, tests).
- **Reference:** Ruff docs "The Ruff Linter", "The Ruff Formatter"; mypy docs "The mypy command line", "Using mypy with an existing codebase"; PEP 8, PEP 257.
- **Prerequisite:** Task 11.

**Task 36 · boss `python-flaky-fixture`.** It requires Tasks 32–35.

#### Island 8 · `python-runtime`

**Delivery:** Tasks 37–41 ship together as one PR pair (one island per PR).

**Task 37 · 01 `python-cpython-bytecode`**
- **Chapters:**
  1. source to bytecode: `.pyc`, and reading `dis` output (bytecode mode);
  2. frames and the evaluation loop, and how a traceback is built from frames;
  3. local vs global vs attribute lookups, seen in the bytecode;
  4. the specializing adaptive interpreter (PEP 659): why warm code gets faster;
  5. extra: the experimental JIT (PEP 744), and PyPy and other implementations as an idea.
- **Traps:** a hot loop that looks up a global and an attribute on every pass. **Incidents:** a "slow after upgrade" report traced to a package building from source because it had no wheel.
- **See it in:** no Lambdaria link.
- **Reference:** Python docs "dis" (`library/dis.html`), "Glossary" (`glossary.html`, bytecode), "What's new in Python 3.15" (`whatsnew/3.15.html`, the JIT); PEP 659, PEP 744.
- **Prerequisite:** Task 22 (the `+=` bytecode).

**Task 38 · 02 `python-memory-and-garbage-collection`**
- **Chapters:**
  1. reference counting: `sys.getrefcount`, and objects freed at once when the last reference goes;
  2. cycles and the cyclic collector (`gc.collect()` and its count), `weakref`;
  3. object sizes: `sys.getsizeof`, `__slots__`, `array` vs list;
  4. `tracemalloc`: finding where memory grows (by line and count);
  5. extra: immortal objects (PEP 683) and reference counting in free-threaded builds.
- **Traps:** a module-level cache dict that keeps objects alive forever. **Incidents:** a memory-growth log from a list that only grew; a reference cycle that kept large objects alive.
- **See it in:** no Lambdaria link. Compare: `Rc` and `Weak` in the C1 master `rust-smart-pointers`. Cross-track: the Java track's `jvm-gc` (converted from the Atlas `jvm-gc.js`, which contrasts the JVM with Python's reference counting and cycle detector).
- **Reference:** Python docs "gc" (`library/gc.html`), "sys" (`library/sys.html`, `getrefcount`, `getsizeof`), "weakref" (`library/weakref.html`), "tracemalloc" (`library/tracemalloc.html`), "Data model" (`reference/datamodel.html`, `__slots__`); PEP 683.
- **Prerequisite:** Task 8.

**Task 39 · 03 `python-profiling-and-optimization`**
- **Chapters:**
  1. measure first: `cProfile` sorted by call count (profile mode, times normalized);
  2. the `profiling` package (PEP 799) and statistical sampling, explained (its output shown as `text`);
  3. complexity wins: `in` on a list vs a set, `+=` on strings vs `join`, with operation counts;
  4. `timeit`, and why the lessons never print times; `functools.cache` revisited;
  5. extra: C extensions and Rust extensions (PyO3) as an idea, and `perf` support.
- If profile mode was dropped in Task 1, chapter 1 shows the profiler's output as a `text` block and its runnable example prints call counts it collects itself.
- **Traps:** `x in big_list` inside a loop. **Incidents:** an endpoint that turned quadratic as the input grew; a benchmark run once on a cold process.
- **See it in:** no Lambdaria link. Compare: the `.wasm` size step of `.github/workflows/ci.yml` (ADR 037), the same habit of measuring what ships.
- **Reference:** Python docs "profiling — Python profilers" (`library/profiling.html`), "profile — Pure Python profiler" (`library/profile.html`), "timeit" (`library/timeit.html`), "Python support for the perf map compatible profilers" (`howto/perf_profiling.html`); PEP 799.
- **Prerequisites:** Tasks 13 and 15.

**Task 40 · 04 `python-numpy-and-vectorization`**
- **Chapters:**
  1. arrays, `dtype` and shape;
  2. vectorized operations vs Python loops (the count of Python-level steps, not times), and broadcasting;
  3. fixed-size integers: an `int32` sum that wraps, unlike Python's `int`; float precision;
  4. views vs copies: a slice shares memory, so changing it changes the original;
  5. extra: the data ecosystem (pandas, Polars, Arrow) as an idea, and why NumPy is fast (contiguous memory, C loops).
- **Traps:** an `int32` accumulator that overflows. **Incidents:** wrong report totals after a view was changed in place; memory doubled by an accidental copy.
- **See it in:** no Lambdaria link.
- **Reference:** NumPy docs "NumPy: the absolute basics for beginners", "What is NumPy?", "Broadcasting", "Data types" (numpy.org/doc/stable).
- **Prerequisites:** Tasks 4, 8 and 13.

**Task 41 · boss `python-hot-loop`.** It requires Tasks 37–40.

### Tasks 42–65 and 68–72: Python variants of the core (Conteúdo; QA Conteúdo)

The format already exists (ADR 035, C1 Tasks 3 and 4), so these need only Task 1 on `main`. They start after island 8's boss (Task 41) is merged, so the track is complete first (choice 6). One task is one batch of 3–5 masters of one core island, in the core's order, as one PR pair. Bound chapters come from `docs/content-tagging-c0.md`.

**Procedure (every batch):**
- [ ] **Step 1: Neutral chapters.**
  - For each Java code block of an `example` or `idea` file, add a `python` variant in PT and EN, with its own file name, command and deps (pin names), its real output, and notes on the same teaching lines (ADR 035: `[[chapters.files.variants]]` with `track = "python"`, and an info string `python name=<file>`).
  - The Python program teaches the same point, in idiomatic Python (Review Focus 6). It does not need the Java one's line count. PT and EN Python copies have the same line count as each other.
  - A Java example about a JVM-only fact (GC tuning flags, `BigDecimal` scale rules) gets the Python way of the same idea, not a port of the JVM API; where no Python counterpart teaches the point, the block gets no variant and the existing notice shows.
  - Blocks in `sql`, `yaml`, `bash` and other non-track languages are shown to every track and get no variant.
  - A core example whose needs are not in the Python pin table (for example a JWT or password-hashing library) waits for a Dev pin PR, or uses the stdlib (`hashlib.scrypt`, `hmac`, `secrets`) when that teaches the same point. The Tech Lead checks the batch's deps and files the pin PR before delegating the batch.
- [ ] **Step 2: Language-bound chapters.** Write a Python chapter variant (ADR 035: `[[chapters.variants]]`, a `# Title {track=python}` heading): own title, summary, idea, examples, notes and slots, about the Python way of doing the same thing. Examples:
  - money with `decimal.Decimal` and its context, or integer minor units;
  - SQLAlchemy's lazy loading and `selectinload` for the N+1 chapter;
  - Python's big integers for the rolling-hash and bit chapters (the Atlas boss question about Rabin-Karp "working in Python but not in Java" is exactly this point, with new text and code);
  - `collections`, `heapq` and `bisect` for the collections chapters;
  - threads, the GIL and processes next to Java threads for the concurrency chapters.

  Its questions are new ids tagged `python`.
- [ ] **Step 3: Quiz.**
  - Every question, trap and incident with Java code gets a same-id `python` variant (ADR 035), in PT and EN, with `name` set where the file name differs.
  - A question tagged `java` only because its code is SQL, YAML or shell, and which needs no Java to answer, may have been retagged `neutral` in C1 or C2. If neither has reached that batch, the retag is done here, listed in the PR with its reason, and the others reuse it.
- [ ] **Step 4:** Run `run-examples --track python --only core/<island>` (PT and EN), `check content`, `check-quiz` (per track, no baseline writes) and `pair`.
- [ ] **Step 5: Commits.** `feat(content): core <island> <NN–NN> in Python` in each repository.

**Done when (every batch):**
- All three CIs are green, and the per-track gap and length checks for `python` pass with no baseline entry.
- QA Conteúdo plays one chapter of the batch on staging as a Python account and as a Java account. The Python account sees the Python file names, code and questions. The Java account sees no change. Where the batch's core masters already have Rust or Kotlin variants, those accounts see no change either.
- QA Conteúdo reviews the `pair` sample.
- Not visual.
- If a batch's PR goes over about 30k words, the Tech Lead splits it before delegating.

| Task | Core island | Masters (NN) | Bound chapters to write in Python | Notes |
|---|---|---|---|---|
| 42 | Networking + AI | networking 01–03, ai 01–02 | 2 (networking 02, 03) | first batch: the Tech Lead reviews it before the next starts |
| 43 | Algorithms | 01–04 | about 7 (`algo-java`, `algo-binary-search`, `algo-memory`) | `algo-java` follows C1 open question 2; `bisect`, no midpoint overflow, object overhead |
| 44 | Algorithms | 05–08 | about 4 | `algo-recursion`: the recursion limit (the Atlas `recursao.html` mentions it); `algo-hash`: SipHash in CPython |
| 45 | Algorithms | 09–12 | 0 | |
| 46 | Algorithms | 13–15 | about 4 (`algo-concurrent`) | threads, the GIL and processes next to Java threads |
| 47 | Algorithms | 16–17 | about 6 (`algo-rolling-hash`, `algo-collections`) | big integers; `collections`, `heapq` |
| 48 | Algorithms | 18–21 | 0 | |
| 49 | Algorithms | 22–25 | about 6 (`coding-bits`, `coding-practical-java`) | negative numbers and bit operations on unbounded `int` |
| 50 | Delivery | 01–05 | about 3 (`testing`, `containers-12-factor`) | `testing` uses pytest; containers with uv |
| 51 | Delivery | 06–09 | 0 | |
| 52 | Data | 01–04 | about 6 (`transactions-acid`, `orm-jpa-n1`) | the Python N+1 chapter uses SQLAlchemy |
| 53 | Data | 05–08 | about 1 | |
| 54 | HTTP & Security | 01–05 | 0 | |
| 55 | HTTP & Security | 06–10 | 1 (`cors-csp`) | FastAPI's CORS middleware |
| 56 | Scale & Observability | 01–03 | 2 | |
| 57 | Scale & Observability | 04–06 | 1 | |
| 58 | Architecture | 01–04 | 0 | |
| 59 | Architecture | 05–08 | 1 (`real-time`) | asyncio WebSockets |
| 60 | Architecture | 09–11 | 0 | |
| 61 | Fintech | 01–04 | about 4 (`fin-money`) | `Decimal` and its context |
| 62 | System Design | 01–04 | 0 | |
| 63 | System Design | 05–08 | 0 | |
| 64 | Career | 01–05 | 0 | |
| 65 | Career | 06–09 | 2 (`project-service`, `project-platform`) | FastAPI services |
| 68 | Networking + AI | networking 04, ai 03–05 | 0 | `dict` keeps insertion order, but the tokenizer breaks ties by sorted key: use `sorted`; f-string number formats |
| 69 | Architecture | 14–17 | 0 | `Protocol` for the ports, frozen dataclasses for the values |
| 70 | Architecture | 18–20 | 0 | dataclasses that each implement the method (the example teaches polymorphism, so no `match`); durable steps as callables |
| 71 | Data | 09–12 | 0 | `dict` and `sorted` for logs and windows; `itertools.groupby` groups only neighbours, which is what run lengths need |
| 72 | Delivery + Scale & Observability | delivery 10, scale-observability 07–08 | 0 | hand-written doubles as small classes, no `unittest.mock`; `:,` for the grouped numbers |

**Tasks 68–72** cover the core masters with Java code that no batch above lists, because the core grew after the table was written. They keep new numbers so that no existing task changes its number; they run after Task 65 and before the close (Task 67). None of these masters has a language-bound chapter on `main` on 2026-12-24, and their Java examples use only the JDK, so no batch is expected to need a pin PR.

**No variant needed:** `http-security` 11–13, `architecture` 12–13, `career` 10–12 and `linux` 01–08 have no Java code and no question tagged `java` on `main` on 2026-12-24, so they get no variant.

The counts are read from the C0 tagging table, as in C1 and C2. The Conteúdo bot confirms them at the start of each batch.

**Reference:** none (content only). The study note for these tasks points to ADR 035.

### Task 66: Python highlighter in the client IDE (Dev; visual: QA Lambdaria + Designer)

**Gate:** C1 Task 68 (the Rust highlighter) is merged, so the tokenizer tables and their shape are settled once. It may run any time after that, in parallel with the content; nothing in C3 waits for it. Until it merges, Python code shows as plain text, which is the current behavior for unknown languages.

**Files:** `crates/client/src/ui/ide/highlight.rs` and its tests (and the module comment that lists the colored languages).

**Behavior:**
- `"python"` and `"py"` map to a Python tokenizer: keywords (including the soft keywords `match`, `case` and `type` at the start of a statement), `#` line comments and no block comments, strings with prefixes (`f`, `r`, `b`, `t` and their combinations) and triple-quoted strings across lines, numbers with `_`, decorators (`@name`) as annotations, and builtins such as `None`, `True` and `False` as keywords.
- It uses the existing token classes and colors (`Kind`), so no new color is introduced.
- The tokenizer is written as data (a keyword table and `Rules` flags), reusing the existing scanner where possible.

- [ ] **Step 1: Failing tests.**
  - `python_keywords`;
  - `python_soft_keyword_only_at_statement_start`;
  - `python_hash_comment`;
  - `python_triple_quoted_string_spans_lines`;
  - `python_prefixed_strings`;
  - `python_decorator_is_annotation`;
  - `unknown_lang_stays_plain`.
- [ ] **Step 2:** Implement, then measure `gzip -9` of the release `.wasm` and state the growth in the PR (ADR 037: ceiling 1,048,576 B).
- [ ] **Step 3: Commit.** `feat(client): Python syntax highlighting in the IDE`

**Done when:**
- The tests pass, and the `.wasm` is within the ADR 037 ceiling, with its growth stated.
- QA Lambdaria and the Designer approve the same head. The Designer compares screenshots of one Python example and one Java example on staging with the M3 IDE reference. If the diff fits the lean-review rule (about 50 lines, client only), QA is skipped and only the Designer reviews, and the PR says so.

**Rust Book:** ch. 6, 8, 13.

### Task 67: Close C3 (Conteúdo for the docs PR; QA Conteúdo runs the checklist)

**Gate:** every core batch (Tasks 42–65 and 68–72) is merged. A core master with Java code that joined the core since then and is in no batch gets one first.

**Files:**
- Create `docs/manual-tests/c3-python-track.md`, the checklist below, rerun by QA Conteúdo whenever Python content changes.
- Update `content/README.md` (tree), `CHANGELOG.md`, `AGENTS.md` (if the layout table names tracks) and `docs/adr/README.md` (if the ADR 034 row text changed).
- Update `docs/superpowers/plans/2026-12-03-roadmap.md`: row 7 gains "C3 · Python: done", keeps the owner's track order (JS/TS next), and links the manual test.

**Staging checklist (QA Conteúdo, on the recorded SHA):**
- `/health` shows `"content":"ok"` with the new version.
- The catalog shows the Python tab with 8 islands in PT and in EN. Island 1 is open and islands 2–8 are locked for a new account.
- **A guest**, in PT and in EN:
  - plays a `python-fundamentals` chapter with a trap, an incident and every question type;
  - keeps it after a reload;
  - fights `python-indent-imp` (generic figure).
- **An account on the Python track:**
  - beats `python-indent-imp`, and `python-objects-and-types` opens;
  - plays one chapter in `python-concurrency` and one in `python-backend`, opened through the debug route or a seeded progress as the M3 checklist does;
  - opens a core master with a bound chapter (`fin-money`) and sees the Python chapter variant, Python file names and commands, and Python questions;
  - gets a Python variant in a spaced review;
  - sees Python code colored in the IDE, if Task 66 is merged;
  - if M4 Task 17 is on staging: sails to `python/python-fundamentals` from the dock, sees the generic island in the Python biome, and the masters on their spots.
- **Accounts on the Java, Rust and Kotlin tracks** see the same core chapters exactly as before C3.
- The `.wasm` size is within the ceiling (ADR 037); apart from Task 66, C3 changes no client code.
- The M3 checklist (core and Java) and the C1 and C2 checklists (`docs/manual-tests/c1-rust-track.md`, `docs/manual-tests/c2-kotlin-track.md`, if closed) still pass.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances.
  - `stats --content content --quiz ../lambdaria-quiz` reports the Python track (8 islands, 31 masters, 155 chapters or the reconciled number, 8 bosses) in PT and EN.
  - Every Python `output` and every core `python` variant is matched.
- [ ] **Step 2:** QA Conteúdo runs the checklist and records the SHA.
- [ ] **Step 3: Commit.** `docs: close C3 (Python track)`

**Done when:**
- All CIs are green on `main`.
- The checklist passes on the recorded SHA.
- `deploy-staging` for the merge commit is green.

---

## Order and parallel work

C3 runs **in parallel with C1 and C2** (owner decision 2026-12-13: three active tracks). There are up to four fronts: the **Dev** (runners, then other milestones), **C1 content**, **C2 content** and **C3 content**. QA Lambdaria reviews Tasks 1 and 66; QA Conteúdo reviews every content pair of the three tracks, oldest first.

**The Dev's queue.** Runner tasks go ahead of the Dev's milestone work (the "runner before content" rule), one at a time:
1. the M4 task in progress, finished;
2. **C2 Task 1** (Kotlin runner);
3. **C3 Task 1** (Python runner), right after C2 Task 1 is merged;
4. back to M4;
5. C3 Task 66 (Python highlighter) whenever C1 Task 68 has merged, between milestone tasks.

| Step | Code front (Dev; QA Lambdaria) | C3 content front (Conteúdo; QA Conteúdo) | C1 and C2 content fronts |
|---|---|---|---|
| 1 | C2 Task 1 (Kotlin runner). | Task 2 (skeleton). No outputs, so it merges on its own. | C1 continues; C2 does its skeleton. |
| 2 | C3 Task 1 (Python runner), then its review. | Waits: no master starts before Task 1 is on `main`. | C1 continues; C2 masters start once C2 Task 1 is merged. |
| 3 | Task 1 merged; `deploy-staging` green. Dev back to M4. | Island 1 (Tasks 3–7, one PR pair), then islands 2–8 (Tasks 8–41), one PR pair per island, in order. | Both continue. |
| 4 | Pin PRs only when a C3 batch needs a library (rare). Task 66 after C1 Task 68. | Tasks 42–65 and 68–72 (core variants), after Task 41. | Core variants of their own. |
| 5 | — | Task 67, after every core batch, with QA Conteúdo. | — |

**Rules:**
- **No Python master starts before Task 1 is on `main`.** Before that, nothing would check its outputs.
- **An island merges as one PR pair, boss included.** The next island's PR opens only after the previous one is merged, so islands open in order on staging.
- **QA Conteúdo order:** one PR pair at a time, oldest first across the three tracks. When several tracks have a pair waiting, they take turns (C1, C2, C3), so no track starves.
- **Merge collisions.** The three tracks' content PRs touch different folders, but all may touch `content/GLOSSARY.md`, `content/i18n.toml`, `content/README.md` and, in core batches, the same core masters. The second PR rebases after the first merges and reruns its checks; a core batch of one track never runs at the same time as another track's batch for the same core island.
- **A failed `deploy-staging` after a content merge comes first.** The author fixes it before anything else, and the Tech Lead tells the owner in the channel.
- **One open task per track.** The board (`lambdaria_tasks`) has one row per task. C3 content rows have `owner = Conteúdo`: one row per island (`[Conteúdo] C3 Tasks X–Y: island N <island-id>`), one per core batch (`C3 Task <n>: core <island> <NN–NN>`) and one each for Tasks 2 and 67; the Conteúdo bot runs the tracks in parallel, one subagent per track. Code rows have `owner = Dev`.

## Choices made where the spec is silent

Each choice is the simplest one and easy to undo. Each one is recorded in ADR 034's Python section or in the content docs, where it applies.

1. **Every Python master and boss id starts with `python-`.** No `python-` id exists yet, and the prefix avoids clashes with the plain names listed in Global Constraints and with future tracks.
2. **8 islands with 31 masters, 5 chapters each (4 + extra), one per curriculum topic of spec 7.2, in its order.** The brief's suggested arc is folded into these 8, as "Why this arc differs" explains. `python-errors` has 3 masters, as in C1 and C2.
3. **Every Python island id starts with `python-`** (`python-fundamentals`, `python-objects-and-types`, `python-collections`, `python-errors`, `python-concurrency`, `python-backend`, `python-tooling`, `python-runtime`). `check content` requires island ids equal to their folder name and unique across the whole tree (`docs/content-format.md`), and `fundamentals`, `errors`, `concurrency`, `backend` and `tooling` are already Rust island ids. Island refs are `python/python-<name>`. This is the same rule as C2's corrected choice 3 ("Every Kotlin island id starts with `kotlin-`"). The `topic` column keeps the plain core topic ids. The client's island palettes are keyed by the bare island id (`crates/client/src/ui/pixel.rs`, `crates/client/src/render/boss.rs`); no Python island id matches an entry there, so each gets a fallback hue picked from its id. Keying palettes by track would be a small client change, done only if the Designer asks.
4. **Each boss has 8 attacks and 4 phase 2 items**, as in C1 and C2. One boss per island.
5. **Staging shows the Python tab with empty islands while C3 runs**, as C1 and C2 did. Staging is pre-launch and allowlisted.
6. **Core variants come after the track.** The track is the Python player's main path, and core batches collide with C1's and C2's core batches on the same files; doing the track first keeps the content fronts apart for longer.
7. **PT code uses Portuguese identifiers in ASCII.** The C0 rule; ASCII also keeps module names, imports and tracebacks portable.
8. **uv manages both the interpreter and the libraries.** One pinned binary installs the pinned CPython and installs every package with `--require-hashes` from one lock; a reader reproduces it with the same two files, and plain pip can still consume the exported hashed requirements.
9. **Libraries come from one pin table (dependency groups) plus a committed `uv.lock` with hashes, and each example gets an environment with only its own pins.** An example lists pin names only, as Rust lists crate names. Adding a library is a Dev PR. MPL-2.0 transitive packages are accepted for examples only (decision 6).
10. **No benchmark library and no printed timings.** Performance examples print deterministic facts (bytecode, call counts, element counts, sizes), as C1 and C2 did. A profiler's timing columns are normalized; anything else that varies goes into the varies list with a reason.
11. **The Python runner is a dated section of ADR 034, not a new ADR.** ADR 034 already says the next tracks add a file under `run/`; a section keeps all runner rules in one place and avoids an ADR number clash with M4 work in flight.
12. **Package managers are taught, not run.** `uv`, `pip` and `venv` commands and `pyproject.toml` files are shown without outputs. Running them per example would need the network and change with every release.
13. **The Atlas has no Python material to convert.** The Atlas RPG (`~/Desktop/Projetos/Pessoal/Atlas`) has no Python master or region. Python appears only in passing: `staging/jvm/capitulos/jvm-gc.js` contrasts the JVM with Python's reference counting and cycle detector; `staging/algoritmos/capitulos/algo-hash.js` names SipHash in Python and Rust; `staging/algoritmos/chefe.js` asks why Rabin-Karp works in Python but not in Java (big integers); and `atlas/modulos/algoritmos/recursao.html` mentions Python's recursion limit. Those masters are already Lambdaria's `java/jvm/08-jvm-gc`, `core/algorithms/07-algo-hash`, the algorithms boss and `core/algorithms/05-algo-recursion`. The Python track writes new, original masters; Task 38 links `jvm-gc` as a cross-track reading, and Tasks 44 and 47 write those core chapters' Python variants with new text.
14. **Merge order: the quiz PR first, then the public PR**, as in C1 and C2.
15. **Conteúdo merges its own PR pairs** after QA Conteúdo approves both heads; the Dev merges Tasks 1 and 66 after their reviewers approve.
16. **Lessons cite the Python docs by page title, and PEPs by number and title**, without quotes and without version-bound links. Library docs (FastAPI, Pydantic, SQLAlchemy, pytest, mypy, Ruff, uv, NumPy, AnyIO) are cited the same way.
17. **"See it in" never points at a Lambdaria file as Python.** Lambdaria has no Python code. Where a Rust file of Lambdaria shows the same idea, the task names it as a comparison, by path (every path in this plan exists on `main` as of 2026-12-13); otherwise the task says "no Lambdaria link".
18. **No island map work.** Python islands use the generic island and arena of M4 Task 17, in the Python biome (palm trees, spec 6.1). An own Python island map would be a Designer and Dev task added later only if the owner asks.
19. **One file per example.** The runner writes one module per example, so multi-file packages are shown, not run, as C2 Task 37 does for a Java side file.
20. **`PYTHONHASHSEED` is not fixed.** Fixing it would let an example that prints a set of strings pass in CI and differ on a reader's machine; leaving it random makes such an example fail where it is written.
21. **The highlighter is part of this plan (Task 66)**, unlike C2, which needed none (the `KOTLIN` table exists). It is small, waits on C1 Task 68's tokenizer shape, and never blocks content.
22. **One island per PR (owner, 2026-12-13).** Tasks 3–41 keep one number per master and per boss as a checklist, but each island (its masters and its boss) is one board row, one task and one PR pair, quiz first. A PR over about 35k words per language is split by the Tech Lead before delegation, with the boss always in the island's last pair. Core variants stay in batches of 3–5 masters (Tasks 42–65 and 68–72).

## Decisions

Decided by the Tech Lead on 2026-12-13, under the owner's delegation of tracks C2–C9. None of them adds spending.

1. **Backend framework: FastAPI, not Django.** Spec 7.2 says "FastAPI/Django".
   - FastAPI teaches what island 5 just taught (type hints, `async def`, Pydantic validation) and runs in-process with `TestClient`, so examples need no port, no settings module and no project scaffold.
   - Django needs a multi-file project (settings, apps, URLs, migrations), which the one-file-per-example runner can only show, not run, and its ORM would be a second ORM next to SQLAlchemy.
   - Everything in the stack is MIT or BSD.
2. **Interpreter: CPython 3.15, newest patch on the day Task 1 starts (3.15.3 on 2026-12-13).** It is the current stable line (docs.python.org/3 is 3.15.3), every compiled pin has `cp315` wheels, and it lets lessons show 3.15 features (lazy imports, `frozendict`, unpacking in comprehensions, the `profiling` package). Fallback to the newest 3.14 only if a pin lacks a 3.15 wheel, recorded in the ADR.
3. **Tooling: uv with `uv.lock`, installing with `--require-hashes`.** One MIT/Apache-2.0 binary pins the interpreter and the packages; one lock serves every pin set through dependency groups (PEP 735); environments take seconds with uv's cache, which keeps the CI job short. Rejected: pip-tools plus `pip --require-hashes` (a lock file per pin set or one shared environment, a separate interpreter installer, slower). A reader without uv can still install the exported hashed requirements with plain pip.
4. **Type checker: mypy, not pyright.** mypy is the reference checker, pure Python packages with `cp315` wheels in the lock, MIT. pyright needs Node.js, and its PyPI wrapper downloads Node at run time outside the lock. Newer Rust-based checkers are not yet stable enough to pin for a whole track.
5. **PostgreSQL driver: pg8000 (BSD-3-Clause) through SQLAlchemy 2.1, not psycopg.** psycopg is LGPL-3.0, the one copyleft license the stack would carry. Through SQLAlchemy the driver is only the URL scheme, so the lessons teach SQLAlchemy, not the driver; Task 29's idea file names psycopg and asyncpg as the common alternatives.
6. **MPL-2.0 transitive packages (`certifi` under httpx, `pathspec` under mypy) are accepted for examples only.** They are installed unmodified in CI to produce outputs, never shipped and never Lambdaria dependencies, the same reasoning as C2's decision on JUnit (EPL-2.0). Every direct pin is MIT, BSD or Apache-2.0, and the rest of the lock is permissive (MIT, BSD, Apache-2.0, PSF-2.0, MIT-0).
7. **"data" from spec 7.2 is NumPy (Task 40), not pandas.** NumPy is the foundation of Python's data stack and fits the runtime/performance island (vectorization, `dtype`, views). pandas would add a large, fast-moving dependency and a topic big enough for its own track; it is named as an idea in Task 40's extra.
8. **Async tests use AnyIO's pytest plugin, not pytest-asyncio.** AnyIO already comes with FastAPI, so the pin table stays smaller, and FastAPI's own docs test async code the same way.
9. **No free-threaded interpreter in the pins.** PEP 703 is taught in Task 22 and Task 38 by explanation; showing its benefit would need timings, which the lessons never print. A `3.15t` pin can be added later by a Dev pin PR if a lesson needs a deterministic free-threading fact.
10. **The Python highlighter (Task 66) is in C3 and waits for C1 Task 68**, so Rust settles the tokenizer table shape once and Python reuses it. Its size cost is checked against the ADR 037 ceiling (1 MB gzip), which the owner already set; no new budget decision is needed.

---

**ADRs changed in C3:** 034 gains the section "Python (C3 Task 1)". No new ADR.

**Owner actions:** none. No new accounts, secrets or spending. The `python-examples` job runs on free GitHub-hosted runners in the public repository; uv, the CPython builds and PyPI packages are free downloads; the PostgreSQL service in CI is free; and the Conteúdo bot uses the existing GitHub access to both repositories.
