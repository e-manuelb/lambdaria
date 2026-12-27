# C7 · PHP Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot and content tasks to the Conteúdo bot (the content author). The QA Lambdaria bot validates the code tasks (Task 1 and Task 70). The **QA Conteúdo** bot validates every content task (Task 2 onward, except Task 70, including the close). Only Task 70 (the PHP highlighter in the IDE) is visual, so the Designer bot reviews only that one.

> **Status:** approved by the Tech Lead 2026-12-14 (tracks C2–C10 delegated to the Tech Lead by the owner on 2026-12-13).

**Goal:** the PHP track is playable on staging, in PT and EN. It has 8 islands (spec 7.2's minimum curriculum) with 31 masters and one boss per island. Every shown output comes from really running the code with a pinned PHP release, a pinned set of extensions and pinned Composer packages. The core masters also get their PHP variants: code blocks, language-bound chapters and the quiz questions that show code. A player on the PHP track sees modern PHP (8.5, `declare(strict_types=1)`, typed code, PSR interfaces, Laravel) everywhere it exists, with syntax colors in the IDE.

**Architecture:**
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` gains a runner behind the ADR 034 `Runner` trait: `crates/content/src/run/php.rs`. It runs the PHP CLI at an exact release with an exact extension list, a committed `php.ini`, and the Composer packages of a committed `composer.lock`, installed once by a pinned Composer (Task 1). The Java, Rust, Kotlin, Python, JS/TS, Go and shell runners do not change.
  - **Nothing else in the format changes.** The track variants of core files, chapters, questions, traps and incidents already exist (ADR 035, C1 Tasks 3 and 4) and accept any language track, so `track = "php"` works today. `lesson.rs` already maps the `php` info string to `Track::Php` (`track_for_lang`), and `Track::Php` serializes as `"php"` (`crates/shared/src/content.rs`, `crates/shared/src/account.rs`). C7 has no equivalent of C1 Tasks 3 and 4.
- **`server`:** no change. The study session, reviews and boss draws already pick the variant for the player's track (ADR 035).
- **`client`:** one small visual change, Task 70: a PHP tokenizer in `crates/client/src/ui/ide/highlight.rs`. Today the IDE colors `java`, `kotlin`, `sql`, `bash`, `yaml`, `json` and `log` (plus the languages added by the C1, C3 and C5 highlighter tasks once merged), and shows any other language as plain text. PHP code is readable without it, so Task 70 never blocks content. The dock, catalog and world map already know `Track::Php` (`crates/client/src/ui/dock.rs`, `crates/client/src/render/worldmap.rs` with the dark-green village biome, and `crates/client/src/render/worldmap_outlines.rs`, which already plans 8 PHP islands).
- **`content/php/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/php/` plus `bosses/php-*` (private):** the track, in the same format as `content/go/` and `content/java/`.
- **No new service and no cost.** The PHP examples run in a new job, `php-examples`, of the existing `content` workflow, in the public repository, where GitHub-hosted standard runners are free. The job runs inside the official PHP image, pinned by digest. The PDO examples use the same free PostgreSQL service container as `rust-examples` and `go-examples`.

**Note on `tools/`.** The project rule for new tracks says the runner goes "in `tools/`". On `main`, every runner lives in `crates/content/src/run/` (`java.rs`, `rust.rs`, `kotlin.rs`, `python.rs`, `js_ts.rs`, `go.rs`, `shell.rs`, ADR 034), and ADR 034 says "the next tracks add a file under `run/` and one line in `runners()`". Task 1 follows ADR 034 and the real code: the PHP runner is `crates/content/src/run/php.rs` plus one line in `run::runners()`. The same note is in the C2–C5 plans.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 6.1 (PHP: a dark-green village; no official logos or mascots, so no elephant);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, prerequisites from another track, guests on the first island);
- 7.1 (code variants per track, neutral and language-bound chapters, tags, real outputs);
- 7.2 (PHP row: "new", own islands "request lifecycle, Laravel"; minimum curriculum; at least one boss);
- 7.3 (two repositories, CI rules, length limits, translation, the content pipeline writes the content, answers never reach the client);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three);
- 12.4 and ADR 037 (the client `.wasm` ceiling, for Task 70);
- 12.5 (the budget: US$ 5–10 a month);
- 13 (the track order).

ADRs 003, 004, 013, 014, 015, 017, 029, 031, 033, 034, 035, 037 and 040.

**Roadmap:** row 7 of `docs/superpowers/plans/2026-12-03-roadmap.md` (the language tracks, one plan per track). This is the C7 plan named `c7-track-php.md`. How the Dev commits it and updates row 7 is in "Committing this plan" below.

**Owner decisions this plan applies:**
- **From C1 (2026-12-07), unchanged:**
  - content tasks go to the Conteúdo bot, and code and tooling tasks go to the Dev;
  - each content PR is paired with its `lambdaria-quiz` PR;
  - PT and EN are written together, in the same PR;
  - every output shown comes from really running the code;
  - the content is original: nothing copied from books, courses, the PHP manual text or framework documentation;
  - bosses use the generic figure (M3, open question 6), so no Designer work for bosses.
- **2026-12-13 and 2026-12-14:**
  - **Launch tracks are 10:** Java, Kotlin, Python, JS/TS, Go, Rust, Ruby, C#, C/C++ and PHP. Swift moved to after v1 (owner, 2026-12-14). Track numbering for the new plans: C6 C#, **C7 PHP**, C8 C/C++, C9 Ruby.
  - **One island per PR.** A track's masters and boss of one island ship as one task and one PR pair (quiz first); core variants stay in batches of 3–5 masters.
  - **Content tracks run in parallel:** all 10 launch tracks are active from 2026-12-14 (owner decision). Runners are built in the order C#, PHP, C/C++, Ruby, interleaved with the M4 tasks; skeletons follow the same order; masters only after the track's runner is on `main`.
  - **Runner before content.** A new track starts with the Dev task that adds its runner (Task 1 here), with its own CI job. The track's skeleton (Task 2) may go first; masters only after the runner is on `main`.
  - **QA Conteúdo validates every content PR** (both halves of each pair). QA Lambdaria keeps validating code (Tasks 1 and 70 here).
  - **Tracks C2–C10 are the Tech Lead's to decide.** Curriculum, versions, tools and runner choices in this plan are final; no owner review is pending. New spending, another parallel track, and anything in C1 stay with the owner.
  - **Books only as further reading.** Lessons are original. A book may appear only as a `[[further_reading]]` entry at the end of a lesson (title, author, optional chapter; `docs/content-format.md`, "Further reading"). No commit, PR, plan, comment or lesson says a lesson was taken from, based on, adapted from or summarized from a book.
- **Autonomy (2026-12-03), unchanged:** the author bot merges after the right QA approves the current heads and CI is green.
- **Lean review (2026-12-07), unchanged:** a small client-only fix may merge on green CI without QA; it still goes to the Designer if it changes the look (applies to Task 70 only if it fits).

## Committing this plan

The Tech Lead does not commit. The Dev commits this file in a **docs-only PR** (no code, no content), as with the C2–C5 plans:
- [ ] Copy this file to `docs/superpowers/plans/c7-track-php.md`, unchanged except for relative links.
- [ ] In `docs/superpowers/plans/2026-12-03-roadmap.md`, row 7:
  - the "Plan" column gains `C7: [`c7-track-php.md`](c7-track-php.md)` after the last track link on `main` (if the C6 plan merges in the meantime, the second PR to merge rebases and keeps both links);
  - the "Status" column gains "C7 PHP: ready to run (approved by the Tech Lead on 2026-12-14; active from 2026-12-14 by owner decision, runner first)", and the "to write" range shrinks to the tracks still without a plan.
  - Nothing else in the row or the roadmap changes.
- [ ] Commit: `docs(plans): the C7 PHP track plan`, with the project trailer. The PR touches no content and no code, so the CI path filter runs no examples job for it.

## Global Constraints

- **Carried over from M0–M4 and C0–C5:**
  - English in the repository, except translations (`pt.md`, `pt.toml`, the PT island and track files);
  - teaching comments `// Book ch. N (topic): ...` in the Rust code of `crates/` (Tasks 1 and 70 are Rust code: the Rust Book applies there, not the PHP manual);
  - no hardcoded visible text;
  - no secrets or personal data;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments, and no "Generated with…" lines or session links.
- **Licenses (spec 12.6):** lessons in `content/php/` are CC BY-SA 4.0 (the existing `content/LICENSE`). Code in `crates/` is MIT OR Apache-2.0. Packages in the PHP pin table are examples-only tools, never Lambdaria dependencies and never shipped (Decision 6). Every package in `composer.lock` must carry a permissive license (MIT, BSD, ISC, Apache-2.0); anything else is rejected. PHP itself is under the PHP License 3.01 (a BSD-style license) and Composer under MIT; neither is shipped.
- **The split between the repositories is absolute (ADR 004, spec 7.3).**
  - No question, option, answer, bug line, `why`, hint, trap code, incident log or boss attack goes into `content/`, into the client, or into this plan.
  - This plan names traps and incidents by **topic only**.
  - Test fixtures stay synthetic.
- **Done means, for the code tasks (Tasks 1 and 70):**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci` pass;
  - `content.yml` passes with every job green (every existing examples job, and `php-examples`);
  - every PR states the `.wasm` size (ADR 037). Task 1 changes no client code, so the size is unchanged; Task 70 states its growth.
- **Done means, for content tasks:**
  - `ci` passes (`lambdaria-content check content`);
  - `content.yml` passes (real outputs, PT and EN). With the CI path filter, a PR that only touches `content/php/` runs `content check`, `check-quiz` and `php-examples` only; a core batch runs every examples job, which is correct, because core files carry every track's variants;
  - the quiz `check` passes (cross references, full lengths, gaps), run against the public branch.
- **No baseline growth.** New content adds no entry to `checks/gaps-baseline.toml` or `checks/length-baseline.toml`, for PHP or any other track. A finding is fixed in the text, by teaching the term or declaring a prerequisite (ADR 017).
- **Atlas sizes.** A chapter is at most 550 words and the extra at most 800, lesson and questions counted together. A note is at most 30 words. Every limit holds in PT and in EN.
- **Code in lessons:**
  - **The PHP release pinned in Task 1** (PHP 8.5.13, Decision 2), its pinned extension list, and only packages from Task 1's pin table plus PHP's bundled extensions.
  - **Modern PHP only.** Every PHP file starts with `<?php` and then `declare(strict_types=1);` (Review Focus 6), except the examples whose point is what happens without it, which say so in a note. Parameters, returns and properties are typed. No `<?php` closing tag (`?>`) in a pure-PHP file. No PHP-4 or PHP-5 style (no `array()`, no `var` properties, no `mysql_*`, no `extract`, no `global`, no `create_function`, no backtick operator).
  - **Each language has its own copy** (C0 decision 1).
    - PT code uses Portuguese identifiers, strings and comments, in ASCII (no accents). PHP allows non-ASCII identifiers, but ASCII keeps file names, error messages and greps portable.
    - **Class names in `PascalCase`, methods and variables in `camelCase`, constants in `UPPER_SNAKE_CASE`, in both languages** (PER Coding Style): `final class Pedido`, `calcularTotal()`, `$valorTotal`, `const LIMITE_DIARIO`. Namespaces are `PascalCase` segments (`Loja\Pedidos`). PHP's own names (`array_map`, `PDO`, `Throwable`) stay as they are.
    - EN code uses English ones.
    - Both copies have the same line count, line for line.
    - Each output is produced by running its own copy.
  - **File names.** A file that declares one class is named after it (`Pedido.php`, `Order.php`), as PSR-4 expects; a script or a test file is `snake_case.php` or `PascalCaseTest.php`. Test files end in `Test.php` in both languages (`PrecoTest.php`, `PriceTest.php`), because PHPUnit finds tests by that suffix. PT and EN names differ like the Rust stems do.
  - **One file per example.** A runnable example is one file: a script for run mode, or one `*Test.php` file holding both the code under test and its tests for test mode (PHP allows several classes in one file). Multi-file layouts (a PSR-4 `src/` tree, a Laravel app) are shown as a `text` tree and code blocks without an `output`.
  - **Deterministic programs only:**
    - PHP arrays keep insertion order, so iterating one is deterministic; `spl_object_id`, `spl_object_hash`, resource ids and object handles (`#12` in `var_dump`) are not printed, except where the runner normalizes them (Task 1);
    - no `time()`, `microtime()`, `hrtime()`, `date()` without a fixed timestamp, `memory_get_usage()` or `memory_get_peak_usage()` in output; a clock is injected (PSR-20 `ClockInterface` or a plain interface) and a fixed `DateTimeImmutable` is used;
    - no `rand()`, `mt_rand()` or `random_int()` in output unless it comes from a seeded engine (`new Random\Randomizer(new Random\Engine\Mt19937(42))`); `random_bytes` is used only where the bytes are never printed (tokens, salts);
    - `password_hash` output is never printed (it has a random salt): lessons print `password_verify` results, `password_get_info` and `password_needs_rehash`;
    - no wall-clock timeouts below a 20-times margin; fibers and the event loop are tested with fake timers or by ordering, never by measured time;
    - no network beyond loopback and the local PostgreSQL service; an HTTP example is exercised in-process (a PSR-15 handler called with a PSR-7 request), never through a listening server;
    - no files outside the run's working directory (`sys_get_temp_dir()` is not used; the example writes under `__DIR__` and never prints absolute paths).
  - An output that truly cannot be the same on every machine goes into `crates/content/data/run-examples-varies.toml` with `track = "php"` and its reason, as ADR 017 allows. QA Conteúdo rejects any other entry.
  - **Programs that fail on purpose are shown on purpose.** A parse error, a `TypeError`, an uncaught exception, a fatal error with its backtrace (PHP 8.5), a warning or a PHPStan finding is the real output of the pinned release (Task 1's modes).
  - **Composer's package operations are never run by examples.** `composer require`, `composer update`, `composer install` and `composer audit` commands are shown as `bash` blocks without an output, and `composer.json` files as `json` blocks without an output. What they do is taught in the idea file, as C3 does for uv and C5 for `go get`.
  - **Server configuration is shown, not run.** `php-fpm.conf` pools, `php.ini` production settings, nginx `fastcgi_pass` blocks and Dockerfiles are shown as `ini`, `text`, `nginx` or `dockerfile` blocks without an output (non-track languages, so every track sees them unchanged).
- **Ids.**
  - Master, technique, island and boss ids are English kebab-case and unique across the whole tree (both repositories). `check content` requires an island id equal to its folder name and unique across all tracks (`docs/content-format.md`).
  - **The track id is `php`.** It is the id `Track::Php` already serializes to; `content/` and `content/i18n.toml` have no PHP track yet (checked 2026-12-14).
  - **Every PHP island id starts with `php-`** (`php-fundamentals`, `php-errors`, ...), because plain ids such as `fundamentals`, `errors`, `concurrency` and `backend` are already Rust island ids. Island refs are `php/php-<name>`.
  - **Every PHP master and boss id starts with `php-`.**
  - **No taken `php-` id.** Nothing in `content/`, `lambdaria-quiz/` (masters, islands, bosses) or `crates/` uses a `php-` id on `main` today (checked 2026-12-14: content tracks `core`, `java`, `rust`, `kotlin`, `python`, `js-ts`, `go`; 41 bosses, none with `php-`). The other track plans use `kotlin-`, `python-`, `js-`/`ts-`, `go-` and their own prefixes, so no planned id clashes either.
  - **Taken technique ids** close to PHP topics: `lru-cache`, `bounded-cache`, `bounded-queue`, `injectable-clock`, `try-with-resources`, `cancel-on-timeout`, `lazy-stream`, `blocking-retry`, `dynamic-dispatch`, `newtype-for-look-alike-values`, `field-with-default`, `match-without-catch-all` and `idempotency-key`, plus the ones of C2–C6. PHP technique ids are chosen in each master's checklist item; `check content` rejects a duplicate, and the author picks a distinct id (technique ids do not need the prefix, as in C1–C5).
  - Ids are never renamed once merged (ADR 029).
- **Tags.** Every question of a PHP track master is tagged `php` and has `lang = "php"` when it shows PHP code.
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
  - The Dev merges Tasks 1 and 70 after QA Lambdaria (and, for Task 70, the Designer) approve the current head.
  - Conteúdo merges each content pair after QA Conteúdo approves both current heads.
  - A merged SHA must equal the approved head; a push after the approval needs a new verdict.
- **Dependencies (spec 16).**
  - Each new dependency of a crate in `crates/` is justified in its PR. Task 1 needs none beyond what `crates/content` has, unless the Dev justifies one.
  - The packages in Task 1's pin table are not dependencies of Lambdaria. They exist only for the lesson examples.
- **The PHP manual is cited, not copied.** Lessons cite pages as "see the PHP manual, \"Type Juggling\"" (PT: "veja o manual do PHP, \"Type Juggling\""), by page title, without quotes from the page and without version-bound links. RFCs are cited by title ("the RFC \"Pipe operator v3\""), PSRs by number and name ("PSR-15, HTTP Server Request Handlers"), and packages by their own documentation page title (PHPUnit manual, PHPStan docs, Laravel docs), the same way.
- **Further reading.** A master may end with `[[further_reading]]` entries (books only, title and author, optional chapter, optional allowlisted `publisher_url`), in PT and EN, as `docs/content-format.md` describes. A book appears nowhere else: not as a source in a lesson, a commit, a PR body or a comment. A PR that adds only such entries is described as "add further reading".

## Review Focus

1. **Answer leakage.** `check content` rejects assessment keys. QA Conteúdo greps every content PR's public diff for the quiz PR's `why` and `hint` strings. Nothing assessing appears in `content/`.
2. **Real outputs.** Every `output` block in `content/php/**`, and every `php` block of the core, is matched by `run-examples` on the pinned release. QA Conteúdo reruns one master locally from a clean checkout (in the pinned image). Uncaught-exception and fatal-error traces are kept short: an example fails close to the top level, so the trace shows two or three frames.
3. **Fairness.**
   - The gap checks pass with no new baseline entry, in the `php` pass of `check-quiz` too (ADR 035 runs it once per track).
   - Every boss's right techniques are taught by its required masters (`check-quiz`).
   - Prerequisites from the core are declared where a chapter builds on them (HTTP, SQL, transactions, password hashing, OWASP).
4. **PT/EN parity.** Same chapters, files, slots, line counts, note lines, question ids, option counts and answers. QA Conteúdo reviews the 10-question `pair` sample of each PR for meaning and difficulty.
5. **Originality.**
   - QA Conteúdo spot-checks 3 paragraphs per master with a web search for exact phrases, and rejects any copied passage.
   - Code examples are written for the lesson, not copied from php.net, the PHP manual's user notes, the Laravel or Symfony docs, PHP The Right Way or package READMEs.
   - No lesson, commit or PR says its content comes from a book; books appear only as `[[further_reading]]`.
   - The Atlas has no PHP master to convert (choice 13).
6. **Not legacy PHP, not a transliteration.** A PHP example is modern, idiomatic PHP 8.5: `declare(strict_types=1)`, typed properties, parameters and returns, constructor promotion, `readonly` and enums where they fit, `match` instead of `switch` chains, exceptions for errors, prepared statements always, `final` classes by default, small interfaces at boundaries, PSR interfaces where a standard exists. QA Conteúdo rejects untyped code, `array` used as an untyped bag where a small class or a shape fits, string-concatenated SQL (except a trap that shows it on purpose), unescaped output in HTML, and Java with PHP syntax (getter/setter pairs on every field, `IFoo` interfaces next to their only implementation, deep inheritance), unless the lesson's point is the comparison itself.
7. **Statically clean where it teaches.** From island 2 on, run and test examples pass PHPStan at level 8 (the runner checks it, choice 21), except the examples whose point is a PHPStan finding, which use analyse mode on purpose.
8. **Track variants of the core.**
   - A Java, Rust, Kotlin, Python, JS/TS, Go (and any other merged track) player sees exactly what they saw before.
   - A PHP player sees the PHP variant where it exists, and the original with the existing notice where it does not.
   - Progress, review and question ids are unchanged.

## Curriculum

Eight islands, one per topic of spec 7.2's minimum curriculum, in its order. Spec 7.2's own PHP islands ("request lifecycle, Laravel") are both covered: the request lifecycle is PHP's concurrency model and opens island 5; Laravel is the main framework of island 6.
- Each master has 5 chapters: 4 required plus 1 extra. A master may have 4 (3 + extra) when the topic is small.
- Each master teaches 3 techniques. The table under each boss lists their **names**; the ids are chosen in the master's task.
- `topic` in each master's `meta.toml` is the island's curriculum topic (the plain core topic ids, unchanged).

| Order | Island id | EN name | PT name | `topic` | Masters | Boss |
|---|---|---|---|---|---|---|
| 1 | `php-fundamentals` | Fundamentals | Fundamentos | `fundamentals` | 4 | `php-loose-comparator` |
| 2 | `php-types-and-objects` | Types, Objects & Memory | Tipos, Objetos e Memória | `types-memory` | 4 | `php-dangling-reference` |
| 3 | `php-arrays-and-generics` | Arrays, Iterators & Generics | Arrays, Iteradores e Genéricos | `collections-generics` | 4 | `php-key-coercer` |
| 4 | `php-errors` | Exceptions, Warnings & Errors | Exceções, Warnings e Erros | `errors` | 3 | `php-silenced-warning` |
| 5 | `php-requests-and-concurrency` | Request Lifecycle, Processes & Fibers | Ciclo da Requisição, Processos e Fibers | `concurrency` | 4 | `php-lost-update` |
| 6 | `php-backend` | Backend: PSR, PDO, Security & Laravel | Backend: PSR, PDO, Segurança e Laravel | `backend` | 4 | `php-injected-query` |
| 7 | `php-testing-and-tooling` | Composer, Testing & Static Analysis | Composer, Testes e Análise Estática | `testing-tooling` | 4 | `php-mocked-everything` |
| 8 | `php-runtime` | Engine, OPcache & Production | Engine, OPcache e Produção | `runtime-performance` | 4 | `php-leaky-worker` |

**How the PHP topics map onto the 8 islands.**
- **Types and memory** is where PHP changed most: island 2 teaches the type system with `strict_types`, then classes with `readonly`, enums and property hooks, then values, references and copy-on-write (where the `foreach` by reference trap comes from), then strings as bytes.
- **Collections** in PHP means the array, an ordered hash map with key coercion; island 3 opens with it, then the array functions, generators and SPL, then generics, which PHP has only in docblocks checked by PHPStan (shown in analyse mode).
- **Errors** get 3 masters, as in C1–C5: exceptions, then PHP's older warning layer and how to turn it into exceptions, then error design at boundaries.
- **The request lifecycle** (spec 7.2) is PHP's concurrency model: shared-nothing requests under PHP-FPM. Island 5 teaches it first, then processes and signals, Fibers with an event loop, and races between concurrent requests (file locks, row locks, atomic updates), because in PHP the race is between requests, not threads.
- **Backend** (spec 7.2's Laravel) has 4 masters: PSR-7/15 HTTP and middleware first, so the player sees what every framework is made of; PDO with prepared statements and transactions; web security (injection, XSS, CSRF, sessions, password hashing); then Laravel, through its standalone components (Decision 1).
- **Tooling and testing** become island 7 (Composer and autoloading, PHPUnit, test doubles, PHPStan and CI); **runtime and production** become island 8 (the engine and OPcache, memory and the cycle collector, PHP-FPM and long-running workers with queues, profiling).

The PT names are proposals. Conteúdo adds them to `content/GLOSSARY.md` in Task 2 and may refine them there.

### 1 · `php-fundamentals` (always open; guests can play it)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `php-first-script` | From `php` to a running script | `<?php`, `php file.php`, `echo`, `printf`/`sprintf` and their specifiers, `PHP_EOL`, `STDERR` with `fwrite`, `exit` codes, `php -l`, `declare(strict_types=1)` as the first line, the CLI vs the web SAPI as a first look. |
| 02 | `php-types-and-comparison` | Types, comparison and control flow | Scalar types, `null`, `var_dump` vs `print_r` vs `var_export`, `gettype`/`get_debug_type`, `==` vs `===`, PHP 8's string-to-number comparison, `<=>`, integer overflow to float, `intdiv` and `%`, `if`/`elseif`, `match` vs `switch`, loops. |
| 03 | `php-functions-and-closures` | Functions and closures | Typed parameters and returns, defaults, named arguments, variadics and spread, nullable types, `static fn` and arrow functions, `use` by value and by reference, first-class callable syntax (`strlen(...)`), the pipe operator `\|>` (PHP 8.5). |
| 04 | `php-namespaces-and-autoloading` | Namespaces, files and autoloading | `namespace` and `use`, `require` vs `include` vs `require_once`, `spl_autoload_register`, PSR-4 as the convention Composer implements (shown, not run), one class per file, constants (`const` vs `define`). |

**Boss `php-loose-comparator`, "The Loose Comparator".** Techniques in play:
- `declare(strict_types=1)` in every file;
- Errors go to `STDERR`, with a non-zero exit code;
- `php -l` before running;
- `===` unless loose comparison is the point;
- `match` instead of a `switch` with fallthrough;
- `var_dump` to see the real type;
- `intdiv` for integer division;
- Named arguments for unclear booleans;
- Arrow functions for one expression;
- First-class callables instead of strings;
- A namespace per module;
- Autoload instead of `require` chains.

### 2 · `php-types-and-objects`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `php-type-system` | The type system and strict types | `strict_types` per calling file, coercive mode, `TypeError`, union, intersection and DNF types, `?T`, `mixed`, `void`, `never`, `static`, `iterable`, `object`, implicit nullable deprecated (PHP 8.4), `#[\NoDiscard]` (PHP 8.5). |
| 02 | `php-classes-readonly-and-enums` | Classes, readonly and enums | Constructor promotion, `final` by default, `readonly` properties and classes, `clone()` with new property values (PHP 8.5), pure and backed enums with methods and `from`/`tryFrom`, property hooks and asymmetric visibility (PHP 8.4), `new` without parentheses in a chain (PHP 8.4). |
| 03 | `php-values-and-references` | Values, references and copy-on-write | Arrays and strings are values with copy-on-write, objects are handles, `clone` and deep copies, `&` references, `foreach` by reference and the leftover reference, the refcount as an idea (`debug_zval_refcount` named only), `WeakMap` and `WeakReference`. |
| 04 | `php-strings-and-encoding` | Strings, bytes and encoding | Strings are byte arrays, `strlen` vs `mb_strlen`, UTF-8 and `mbstring` (`mb_substr`, `mb_str_pad`, `mb_trim` in PHP 8.4), `str_contains`/`str_starts_with`, heredoc and nowdoc, interpolation rules, `Stringable` and `__toString`, `sprintf` vs concatenation in loops. |

**Boss `php-dangling-reference`, "The Dangling Reference".** Techniques in play:
- Strict types in the calling file;
- Union types instead of `mixed`;
- `never` for functions that always throw;
- Constructor promotion with `readonly`;
- `clone()` with changes instead of setters;
- Enums instead of string constants;
- `tryFrom` for untrusted input;
- Objects are shared, arrays are copied;
- `unset` the reference after a by-reference `foreach`;
- `WeakMap` for caches keyed by object;
- `mb_*` functions for text;
- `Stringable` for value objects that print.

### 3 · `php-arrays-and-generics`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `php-arrays` | The array: an ordered hash map | Lists vs maps in one type, `array_is_list`, key coercion (`"1"`, `true`, `1.5` become `1`), insertion order, destructuring with `[$a, $b]` and keys, spread with string keys, `array_key_exists` vs `isset` vs `??`, copying on write. |
| 02 | `php-array-functions` | Array functions and sorting | `array_map`, `array_filter` (keys preserved), `array_reduce`, `array_values`, `array_column`, `array_combine`, `array_find`, `array_any`, `array_all` (PHP 8.4), `array_first`, `array_last` (PHP 8.5), `usort` with `<=>`, stable sorting (PHP 8.0), sort flags, `in_array` strict mode. |
| 03 | `php-iterators-and-generators` | Iterators, generators and SPL | `Iterator`, `IteratorAggregate`, `Traversable`, generators with `yield`, keys and `yield from`, lazy pipelines over big inputs, `iterator_to_array` and its key collisions, `SplQueue`, `SplPriorityQueue`, `SplObjectStorage`, `ArrayObject` as an idea. |
| 04 | `php-generics-in-docblocks` | Generics with PHPStan | No runtime generics, `@template`, `@param list<T>`, `array<string, int>` and array shapes, `@template-covariant`, a typed collection class, PHPStan in analyse mode as the checker, when a class beats an array shape. |

**Boss `php-key-coercer`, "The Key Coercer".** Techniques in play:
- Never trust numeric-string keys;
- `array_is_list` before treating an array as a list;
- `array_key_exists` when `null` is a valid value;
- `array_values` after `array_filter` for lists;
- Strict `in_array`;
- `<=>` in comparators;
- `array_find` instead of a `foreach` with `break`;
- Generators for big inputs;
- `yield from` to delegate;
- `SplPriorityQueue` for scheduling;
- `@template` for typed collections;
- An array shape only at the boundary.

### 4 · `php-errors`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `php-exceptions` | Exceptions | `Throwable`, `Exception` vs `Error`, `try`/`catch`/`finally`, multi-catch, catching without a variable, custom exception hierarchies, chaining with `$previous`, `getTraceAsString`, the uncaught-exception output, `throw` as an expression. |
| 02 | `php-warnings-and-error-handlers` | Warnings, notices and error handlers | The engine's warnings, notices and deprecations, `error_reporting`, `display_errors` vs `log_errors`, `set_error_handler` that throws `ErrorException`, `set_exception_handler`, the `@` operator and why to avoid it, fatal errors and their backtraces (PHP 8.5), `register_shutdown_function`. |
| 03 | `php-error-design` | Error design at boundaries | Domain exceptions vs technical ones, translating exceptions at a layer boundary, exceptions vs result objects, `#[\NoDiscard]` on results, logging with context (PSR-3 as an interface), never exposing internal messages to clients, retry only what is safe. |

**Boss `php-silenced-warning`, "The Silenced Warning".** Techniques in play:
- Catch the narrowest type;
- Keep the cause with `$previous`;
- `finally` for cleanup;
- Turn warnings into exceptions;
- No `@` in production code;
- `display_errors` off in production;
- A global exception handler as the last net;
- Domain exceptions at the boundary;
- Never leak internal messages;
- Log with context, once.

### 5 · `php-requests-and-concurrency`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `php-request-lifecycle` | The request lifecycle | Shared nothing: each request starts clean, SAPIs (CLI, FPM), superglobals and why to wrap them, output buffering, `header()` and "headers already sent", `php://input`, request end and `fastcgi_finish_request` as an idea, what survives between requests (OPcache, APCu, the database). |
| 02 | `php-processes-and-signals` | Processes and signals | `proc_open` with pipes, exit codes, `pcntl_fork` and `pcntl_waitpid`, `pcntl_signal` with `pcntl_async_signals`, graceful stop on `SIGTERM`, the parent waits and prints in a fixed order, why FPM workers are processes. |
| 03 | `php-fibers-and-event-loop` | Fibers and the event loop | `Fiber` start, suspend and resume (PHP 8.1), cooperative scheduling by hand, the Revolt event loop (`EventLoop::defer`, `delay`, `queue`), suspensions, non-blocking streams as an idea, why one blocking call stalls every fiber, async libraries as ideas. |
| 04 | `php-races-and-locks` | Races between requests | Two requests changing one row, read-modify-write vs an atomic `UPDATE ... SET n = n + 1`, `SELECT ... FOR UPDATE`, optimistic locking with a version column, `flock` on files, idempotency keys for retried requests, sessions locking as a first look. |

**Boss `php-lost-update`, "The Lost Update".** Techniques in play:
- Nothing survives the request but the stores;
- Read input through one request object;
- Send headers before any output;
- `exit` codes that mean something;
- Wait for every child process;
- Stop gracefully on `SIGTERM`;
- Never block inside a fiber;
- Atomic `UPDATE` instead of read-modify-write;
- `FOR UPDATE` for check-then-act;
- A version column for optimistic locking;
- `flock` around shared files;
- An idempotency key for retried writes.

### 6 · `php-backend`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `php-psr-http-and-middleware` | HTTP with PSR-7 and PSR-15 | Immutable PSR-7 requests and responses (`nyholm/psr7`), PSR-17 factories, a PSR-15 handler and a middleware pipeline, routing by method and path with `match` and a small router, JSON bodies with `json_decode(..., flags: JSON_THROW_ON_ERROR)`, status codes, handlers tested in-process. |
| 02 | `php-pdo-and-transactions` | PostgreSQL with PDO | `PDO::connect` and `Pdo\Pgsql` (PHP 8.4), `ERRMODE_EXCEPTION`, prepared statements with named placeholders, `fetchAll` modes and mapping to objects, transactions with `beginTransaction`/`commit`/`rollBack` in `try`, isolation as a first look, N+1 vs `= ANY(?)`, emulated prepares off. |
| 03 | `php-web-security` | Web security in PHP | SQL injection and the prepared fix, XSS and `htmlspecialchars` with `ENT_QUOTES`, CSRF tokens with `random_bytes` and `hash_equals`, session cookies (`HttpOnly`, `Secure`, `SameSite`), `session_regenerate_id` against fixation, `password_hash` with Argon2id or bcrypt and `password_needs_rehash`, `unserialize` on input. |
| 04 | `php-laravel-essentials` | Laravel essentials | The service container and constructor injection, routes and controllers (a Laravel app shown as a tree), validation rules, Eloquent models with `with()` against N+1, mass assignment and `$fillable`, migrations and queues as ideas; runnable examples use the standalone `illuminate/*` components (Decision 1). |

**Boss `php-injected-query`, "The Injected Query".** Techniques in play:
- Requests and responses are immutable;
- Middleware wraps a handler;
- Test handlers in-process;
- `JSON_THROW_ON_ERROR` on every decode;
- Prepared statements, never concatenated SQL;
- Exceptions as PDO's error mode;
- One transaction per use case, rolled back on failure;
- Escape on output with `htmlspecialchars`;
- Compare tokens with `hash_equals`;
- Regenerate the session id on login;
- `password_hash` and `password_needs_rehash`;
- Eager loading with `with()`.

### 7 · `php-testing-and-tooling`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `php-composer` | Composer, versions and autoloading | `composer.json` and `composer.lock` (shown), semantic version constraints (`^`, `~`), `require` vs `require-dev`, PSR-4 autoload and `dump-autoload --optimize`, platform requirements (`php`, `ext-*`), `composer audit`, the supply chain and lock files. |
| 02 | `php-phpunit-basics` | Unit tests with PHPUnit | `TestCase`, attributes (`#[Test]`, `#[DataProvider]`, `#[TestWith]`), assertions, `expectException`, `setUp` and fresh state, test names as sentences, `--filter`, the PHPUnit output, coverage as an idea. |
| 03 | `php-test-doubles` | Fakes, stubs and mocks | Interfaces as seams, hand-written fakes, `createStub` vs `createMock` and when a mock is too much, an injected clock (PSR-20), testing a PSR-15 handler without a server, an in-memory SQLite database for repository tests, flaky tests and shared state. |
| 04 | `php-static-analysis-and-ci` | Static analysis and CI | PHPStan levels 0–10, the baseline and why to shrink it, `@phpstan-assert`, `php -l`, PER Coding Style and a formatter as an idea, deprecations as warnings in CI, a CI pipeline (`composer validate`, `composer audit`, PHPStan, PHPUnit). |

**Boss `php-mocked-everything`, "The Mocked Everything".** Techniques in play:
- Commit `composer.lock`;
- Caret constraints for libraries;
- `composer audit` in CI;
- Declare `ext-*` requirements;
- One behavior per test;
- Data providers with named cases;
- A fresh fixture per test;
- A fake behind a small interface;
- Stubs for queries, mocks only for commands;
- An injected clock instead of `time()`;
- PHPStan at a high level, with no growing baseline;
- Deprecations fail the build.

### 8 · `php-runtime`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `php-engine-and-opcache` | The engine and OPcache | Source to tokens to AST to opcodes, `token_get_all` and `PhpToken`, OPcache (always built in since PHP 8.5), `opcache.validate_timestamps` and deploys, preloading, the JIT as an idea, `opcache_get_status` keys as facts. |
| 02 | `php-memory-and-gc` | Memory and the cycle collector | Refcounting, cycles and `gc_collect_cycles()` (its returned count as a fact), `gc_status()`, `memory_limit` and the fatal error, generators vs arrays for memory, `WeakMap` for caches, why a request-scoped leak is harmless and a worker leak is not. |
| 03 | `php-fpm-and-workers` | PHP-FPM, workers and queues | FPM pools, `pm` modes and `pm.max_children` sizing (shown as configuration and arithmetic), the slow log, long-running workers (a queue consumer loop), `max_jobs` restarts, graceful shutdown, moving slow work to a queue, Laravel queues and Octane as ideas. |
| 04 | `php-profiling-and-performance` | Profiling and performance | Measure first, counting work instead of timing it (queries per request, calls, allocations as counts), profilers (Xdebug, SPX, Blackfire) as ideas with their output shown as `text`, the realpath cache, Composer's optimized autoloader, string building, avoiding N+1. |

**Boss `php-leaky-worker`, "The Leaky Worker".** Techniques in play:
- OPcache on, timestamps off in production;
- Reload FPM on deploy;
- Preload only what profiling shows;
- Generators instead of loading everything;
- `WeakMap` for object caches;
- Restart workers after N jobs;
- Stop workers gracefully;
- Size `pm.max_children` from memory;
- Slow work goes to a queue;
- Count queries per request;
- Profile before optimizing;
- An optimized autoloader in production.

---

### Task 1: PHP runner for real outputs (Dev; QA Lambdaria)

**Why:** ADR 034 made `run-examples` a set of runners behind a trait; C2–C5 and the core Linux plan added Kotlin, Python, JS/TS, Go and shell. A PHP example needs its own: an exact PHP release with an exact extension list, a committed `php.ini`, pinned Composer packages, a lint mode, a test mode (PHPUnit), an analyse mode (PHPStan) and normalization of the bits that differ between machines. The Atlas never ran PHP, so every PHP output in Lambdaria is new.

**Queue:** this task goes ahead of the Dev's milestone work when C7 is about to open (the "runner before content" rule), one runner at a time, after any runner task already in the Dev's queue. It reuses whatever earlier runner PRs moved into `run/mod.rs` (database helpers, normalization, the toolchain check, the `--masters` scope).

**Files:**
- Create `crates/content/src/run/php.rs`, and add `PhpRunner` to `run::runners()` and `pub use` in `crates/content/src/run/mod.rs` (and the module list in its header comment).
- Create `crates/content/data/php-examples/`:
  - `php-version.toml`: the exact PHP release (`8.5.13`, or the newest 8.5 patch on the day Task 1 starts), the official Docker image reference pinned by digest (`php:8.5.13-cli-trixie@sha256:...`), the required extension list (below), and the Composer release (`2.11.4` or newer) with the SHA-256 that getcomposer.org publishes for its `composer.phar`;
  - `php.ini`: the settings every example runs with (below);
  - `composer.json`: the pin table. `"name": "lambdaria/php-examples"`, `"type": "project"`, `"require": {"php": "8.5.*"}` plus every pinned package at an exact version (the runner refuses a range), `"config": {"platform": {"php": "8.5.13"}, "allow-plugins": false, "lock": true}`, and `"extra": {"lambdaria-pins": {...}}`: each pin name with the namespace prefixes it allows (`psr7 = ["Nyholm\\Psr7\\", "Psr\\Http\\Message\\", "Psr\\Http\\Server\\"]`, ...);
  - `composer.lock`: the committed lock, with every package's `dist` reference (a commit SHA) and, where Packagist gives one, its `shasum`;
  - `phpstan.neon`: the shared PHPStan configuration (level 8 for the vet check, `treatPhpDocTypesAsCertain: false`, no baseline);
  - any small helper the Dev's design needs, with a comment header.
- Modify:
  - `crates/content/src/varies.rs` (`track = "php"` accepted);
  - `crates/content/src/main.rs` (`--track php` in the parser, the usage text and the error message; the test that today expects `--track php` to fail is changed to expect success);
  - `crates/content/tests/it/run.rs`;
  - synthetic fixtures under `crates/content/tests/fixtures/` (a `php-content` tree, like the Go one).
- Modify `.github/workflows/content.yml` and `.github/scripts/content-scope.sh` (plus its test): the new job `php-examples`, `php` in the scope script's `TRACKS` and in the `scope` job's outputs (`php`, `php_masters`), the header comment, and `--skip php_` in the other jobs' test steps.
- Update `docs/adr/034-per-language-example-runners.md` with a dated section "PHP (C7 Task 1, <date>)" (choice 11), and its row text in `docs/adr/README.md` if the title changes.
- Update `docs/content-format.md` ("Real outputs", and `files.deps`/`files.command` for PHP) and `content/TRANSLATING.md` (PHP code rules: ASCII identifiers in PT, naming case, file names after the class, `strict_types`).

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
- `PhpRunner::track()` returns `Track::Php`. `lesson.rs` already maps the `php` info string to `Track::Php`.
- `collect` already takes every block whose track has a runner, including core file variants (ADR 035, `collect_file`). No change to `Example`.
- If the trait must change, the Dev changes it for every runner in this PR and records why in the ADR section. The suggested design needs no change.

**Behavior of the PHP runner:**
- **The release and the extensions.**
  - **PHP** is pinned to an exact patch in `php-version.toml`. `check_toolchain` runs `php -n -r 'echo PHP_VERSION, PHP_EOL;'` and `php -n -m`, and fails, naming the expected release or the missing extension, when the release differs or a required extension is absent. Extra loaded extensions are an error too (an extension can change output), except the ones every build carries.
  - **The required extensions** are those of the official image (`ctype`, `curl`, `dom`, `fileinfo`, `filter`, `hash`, `iconv`, `json`, `mbstring`, `openssl`, `pcre`, `PDO`, `pdo_sqlite`, `random`, `Reflection`, `session`, `sodium`, `SPL`, `sqlite3`, `standard`, `tokenizer`, `xml`, `Zend OPcache`, ...; the Dev records the exact list) plus four built from the PHP source with the image's own `docker-php-ext-install`: **`pdo_pgsql`** (island 6), **`pcntl`** (island 5), **`bcmath`** (`BcMath\Number` for the money chapter) and **`intl`** (`NumberFormatter` and locale-aware formatting). No PECL extension (no Xdebug, no APCu, no Swoole): what they do is taught as ideas.
  - **How it is installed.** In CI, the job runs inside the official image `php:8.5.13-cli-trixie`, pinned by digest (Decision 2), and adds the four extensions with `docker-php-ext-install` (their system libraries from Debian trixie: `libpq-dev`, `libicu-dev`). A reader gets the same release with the same image, or with any build of PHP 8.5.13 that has the same extensions; error messages, warnings and traces are those of the PHP source, so they are the same.
  - **No hidden settings change the output beyond the committed `php.ini`.** The runner always runs `php -n -c <data>/php.ini ...`, so no system `php.ini` or `conf.d` file is read. The shared file sets: `error_reporting = E_ALL`, `display_errors = stderr`, `display_startup_errors = On`, `log_errors = Off`, `html_errors = Off`, `zend.assertions = 1`, `assert.exception = 1`, `memory_limit = 128M`, `date.timezone = UTC`, `default_charset = UTF-8`, `precision = 14`, `serialize_precision = -1`, `opcache.enable_cli = 0`, `fatal_error_backtraces = On` (PHP 8.5's default, written out), `session.save_path` inside the example's folder, and the `extension=` lines of the four built extensions. The first lesson that shows a warning says, in a note, that examples run with every error shown on stderr. Lessons that teach a setting show it with `-d` in `files.command` (below).
- **The version policy** (the same as the other runners', ADR 034):
  - the release, the extensions, Composer and the lock change only in a dedicated `chore(content):` PR by the Dev, at most once per content milestone, except a security patch of the same minor release, which may come any time;
  - that PR reruns every PHP example and updates any message that changed;
  - content PRs never change `php-version.toml`, `php.ini`, `composer.json`, `composer.lock` or `phpstan.neon`.
  - PHP ships a minor release every November (PHP 8.6.0 came out on 2026-11-19); moving to it is one such chore PR, after its tooling has caught up and the track's open island PR has merged (Decision 2).
- **The pin table and the lock.**
  - `files.deps` lists **pin names only** (`deps = ["psr7"]`), as Rust lists crate names. An unknown name stops the run.
  - **The initial table** covers the curriculum (exact versions are the newest on the day Task 1 starts; the ones below are the newest on 2026-12-14, checked on Packagist):
    - `phpunit`: `phpunit/phpunit` 13.5.x (BSD-3-Clause), allowing `PHPUnit\`;
    - `phpstan`: `phpstan/phpstan` 2.4.x (MIT), the analyser itself (it is a tool, not imported by examples);
    - `psr7`: `nyholm/psr7` 1.8.x (MIT) with `psr/http-message`, `psr/http-factory`, `psr/http-server-handler` and `psr/http-server-middleware` (MIT), allowing `Nyholm\Psr7\` and `Psr\Http\`;
    - `clock`: `psr/clock` 1.0 (MIT), allowing `Psr\Clock\`;
    - `log`: `psr/log` 3.x (MIT), allowing `Psr\Log\`;
    - `revolt`: `revolt/event-loop` 1.x (MIT), allowing `Revolt\`;
    - `laravel`: `illuminate/container`, `illuminate/database`, `illuminate/events`, `illuminate/validation` and `illuminate/translation` 13.x (MIT), allowing `Illuminate\`; their transitive packages (`symfony/*`, `nesbot/carbon`, `doctrine/inflector`, `brick/math` and the rest) are MIT and are not importable by examples.

    Everything else (HTTP routing in island 6 master 1, sessions, password hashing, `random`, PDO, `json`, Fibers, `pcntl`, SPL) is PHP itself (Decisions 1 and 4). No Mockery, no Pest, no Slim or Symfony framework, no Doctrine ORM, no PHPBench, no HTTP client library.
  - **One install, checked imports.** `prepare` copies the data files into the runner's work folder and runs `composer install --no-interaction --no-scripts --no-plugins --no-progress --prefer-dist --classmap-authoritative` there once, with the pinned `composer.phar` (its SHA-256 checked before use). A lock that disagrees with `composer.json`, or a download that does not match the lock's reference or `shasum`, stops the run with Composer's message. No package script or plugin runs. Composer's cache lives under the cache folder.
  - **Each example may use only its own pins.** Composer's autoloader can load every installed class, so isolation is a check: in `prepare`, the runner reads each example's `use` statements, fully qualified names (`\Foo\Bar`), `new` and static calls with a leading namespace, and `require`/`include` targets (a token scan with PHP's own `token_get_all`, run once over all examples, or the Dev's equivalent), and accepts PHP's own classes, the example's own namespace, and the prefixes of its pins. Anything else stops the run, naming the example and the name: `Symfony\Component\HttpFoundation\Request` is not allowed by the `laravel` pin. A dynamic class name built from a string is refused outside the one chapter that teaches it, which declares it in `files.command`'s comment (the Dev's design).
  - **How an example loads packages.** An example with deps starts with `require __DIR__ . '/vendor/autoload.php';`, as a reader's script does. Each example folder `ex-<index>/` holds a `vendor` link to the shared install (a symlink, or a one-line `vendor/autoload.php` that requires the shared one, the Dev's choice, recorded in the ADR). An example without deps has no `vendor` and must not require it.
  - Adding or bumping a package is a Dev PR that updates `composer.json` and `composer.lock` together (`composer require <package>:<version>`, then `composer update --lock`).
  - The PR lists every package in `composer.lock` with its license. Anything copyleft is rejected (Decision 6).
- **The environment of a run.**
  - Each example runs in its own folder `ex-<index>/` under the work folder, with its file written under the heading's name (`Pedido.php`), and the working directory set to that folder.
  - The runner clears the environment and sets only `PATH`, `HOME` (a folder in the cache), `LANG=C.UTF-8`, `TZ=UTC`, `NO_COLOR=1` and, for database examples, `DATABASE_URL`. Inherited `PHP_*`, `PHPRC`, `PHP_INI_SCAN_DIR`, `COMPOSER_*`, `XDEBUG_*` and `TERM` variables are removed, so nothing outside the committed files changes an output.
- **The command decides the mode.** `files.command` must have one of these shapes. Anything else stops the run. `<file>` is the heading's file name; the runner checks that it matches, and that a test-mode file ends in `Test.php`. Without a command, the example is `php <file>`.

  | Shape of `files.command` | Mode | What is compared with the `output` block |
  |---|---|---|
  | `php <file>`, optionally with up to three `-d <setting>=<value>` from a fixed list before the file | run | stdout, and stderr after it when the recorded output shows a `PHP Warning:`, `PHP Deprecated:`, `PHP Fatal error:` or `PHP Parse error:` line. The exit code must be 0, or 255 when the recorded output shows a fatal or parse error or an uncaught exception, or the code a program passes to `exit()` on purpose (the recorded output then ends with `exit status N`, as in the Go track). |
  | `php -l <file>` | lint | stdout and stderr. Exit code 0 with `No syntax errors detected in <file>`, or 255 with the parse error. |
  | `vendor/bin/phpunit <file>`, optionally with `--filter <name>` or `--testdox` | test | stdout. Exit code 0, or 1 when the recorded output shows `FAILURES!` or `ERRORS!`. |
  | `vendor/bin/phpstan analyse --level <0-10\|max> <file>` | analyse | stdout. Exit code 0 with `[OK] No errors`, or 1 when the recorded output shows findings. The shared `phpstan.neon` is passed by the runner with `--configuration`, `--no-progress` and `--memory-limit=512M`; the shown command keeps only the level and the file. |

  The allowed `-d` settings are those a lesson teaches: `error_reporting`, `display_errors`, `zend.assertions`, `memory_limit`, `opcache.enable_cli`, `opcache.jit`, `opcache.jit_buffer_size`, `precision`, `session.use_strict_mode`, `session.cookie_httponly`, `session.cookie_samesite`. The exact strings and option order are the Dev's, recorded in the ADR section and pinned by tests. The shown command is `files.command` with the file name of `files.name` replaced by the heading's (the C0 rule). `view.rs` already does the same for the client.
- **Lint and analyse checks on every example** (choice 21): before running, the runner lints every PHP file with `php -l` (one batch) and fails a non-lint example with a parse error. Run and test examples outside `php/php-fundamentals` must also pass PHPStan at level 8 with the shared configuration, except the ones in analyse mode; the runner runs PHPStan once over all of them in `prepare` (one process, mapping findings back to examples by folder, as the JS/TS runner does with `tsc`) and fails an example with findings. Island 1 examples still pass it in practice.
- **Normalization**, on top of the shared one (carriage returns, trailing whitespace, trailing newlines), applied to the actual output **and** to the recorded one before comparing, so a lesson can paste the real captured text (the ADR records the exact rules):
  - **paths:** the absolute path of the example's folder is removed, so a warning reads `in Pedido.php on line 12`, and a trace frame `#0 Pedido.php(12): calcular()`; paths into the shared install become `vendor/...`;
  - **object handles and ids:** `#<n>` after a class name in `var_dump` and `print_r` output (`object(Pedido)#3 (2)`) becomes `#N`; `spl_object_id` and `spl_object_hash` values are never printed (QA rejects them), and `resource(<n>)` becomes `resource(N)`;
  - **PHPUnit:** the `Time: ..., Memory: ...` line becomes `Time: 00:00, Memory: N MB`; the `Runtime:` and `Configuration:` lines are kept with the pinned release; the version banner stays as printed by the pinned PHPUnit;
  - **PHPStan:** the table's file column keeps only the file name; the result cache and progress lines never appear (`--no-progress`, a fresh cache per run or the Dev's equivalent);
  - **processes:** in island 5, a child's process id is never printed; `getmypid()` and `posix_getpid()` values are refused by QA, not normalized;
  - **memory:** the fatal error `Allowed memory size of 134217728 bytes exhausted (tried to allocate <n> bytes)` keeps the limit and normalizes the tried size to `N`.
- **The timeout.** 30 s per example **run** (`TIMEOUT`, as for the other runners). `composer install`, the batch lint and the batch PHPStan in `prepare` have their own limit, 10 minutes for the whole set.
- **The database.** When an example's pins or its code use PDO against PostgreSQL (the `pdo-pgsql` marker in `files.deps`, a pin with no packages), the runner creates a fresh database `ex_<index>` with `psql` on the server of `DATABASE_URL`, passes its URL to the program as `DATABASE_URL` (in the `pgsql:host=...;dbname=ex_<index>` DSN form PDO expects, plus `DB_USER` and `DB_PASSWORD`, or a URL the example parses with PHP 8.5's `Uri\Rfc3986\Uri`, the Dev's choice), and drops it afterwards. Examples with SQLite use `new PDO('sqlite::memory:')` and need no service. The Dev reuses the shared `psql`, `database_name` and `database_url` helpers. Without `DATABASE_URL`, the run stops before the first example and names it.
- **The varies list.** An entry may say `track = "php"`. Entries without `track` still mean `java`.
- **The other runners do not change.** Every other `run-examples --track ...` reports the same counts and warnings as on `main`.
- **Today's tree has no PHP example.** `content/` has no `php` block with an `output`. The new job reports 0 examples on `main` and passes, until island 1's PR.
- **The CLI.**
  - `run-examples <content-dir> [--lang pt|en] [--only <island>] [--masters <list>] [--track java|rust|kotlin|python|js-ts|go|php|...]`.
  - Without `--track`, every track that has examples runs; a missing PHP for a track with examples is an error, never a silent skip. With `--track php`, a tree with no PHP examples reports 0 and passes.
- **`content.yml`:** a new job `php-examples`, in parallel with the others:
  - `needs: scope` and `if: needs.scope.outputs.php == 'true'`, with `MASTERS: ${{ needs.scope.outputs.php_masters }}`, as `go-examples` does;
  - `runs-on: ubuntu-latest` (a free standard runner: the repository is public), with `container: php:8.5.13-cli-trixie@sha256:<digest>` (the digest from `php-version.toml`; the job checks that both say the same release);
  - a step that installs `git`, `unzip`, `libpq-dev`, `libicu-dev` and `postgresql-client` with `apt-get`, then `docker-php-ext-install pdo_pgsql pcntl bcmath intl`, then checks `php -n -m` against the required list;
  - Composer downloaded from getcomposer.org at the pinned release and checked against its SHA-256; then, in `crates/content/data/php-examples`, `composer validate --strict` and `composer install --dry-run` against the lock (fails if the table and the lock disagree);
  - the same pinned `postgres` service image and health check as `go-examples`, reached at host `postgres` (a container job), with `DATABASE_URL` set accordingly;
  - the repository's Rust toolchain through `rustup` (installed in the container with the official script), and `Swatinem/rust-cache`, to build the content tool;
  - `actions/cache` for `$LAMBDARIA_PHP_EXAMPLES_CACHE` (Composer's cache and the installed `vendor/`), keyed on `composer.lock` and `php-version.toml`, with a restore key;
  - a "versions" step printing `php -v`, `php -n -m`, `composer --version` and `psql --version`;
  - the PHP runner's integration tests (`cargo test -p lambdaria-content --locked --test it -- --ignored run::php_ --skip shell_ --skip golang_`), then `run-examples content --track php --lang pt`, then `--lang en`;
  - `timeout-minutes: 20`;
  - the other jobs skip the PHP tests (`--skip php_`). The prefix `php_` is not inside any existing test name (checked by `cargo test -- --list | grep php_` in the PR, which must list only the new tests); if it is, the Dev picks `phpx_` and records it (choice 23);
  - the existing path filters already cover `crates/content/data/**`; the `concurrency` group already cancels superseded PR runs.
- **Budget.** The project's budget is US$ 5–10 a month and this adds nothing to it:
  - GitHub-hosted standard runners are free for public repositories, and `content.yml` runs only in the public one; a container job on a standard runner is free too;
  - the PHP image, Debian packages, Composer and Packagist downloads are free, cached between runs where possible;
  - the private `lambdaria-quiz` CI does not run examples, so its free minutes are not touched;
  - the CI path filter keeps content PRs of other tracks from running `php-examples` at all;
  - no paid runner, no larger runner, no external service, no new secret.

  Even so, the job must stay quick, because QA Conteúdo waits on it: see "Done when".

**ADR 034, new section "PHP (C7 Task 1)", records:**
- the exact release, the image digest, the four built extensions, the committed `php.ini` with `-n -c`, and the version policy;
- the pin table in `composer.json` with `extra.lambdaria-pins`, the committed `composer.lock`, the pinned Composer with its hash, the one-time install without scripts or plugins, and the per-example name check;
- the four command shapes, the allowed `-d` settings, and their normalization;
- the batch lint and the batch PHPStan at level 8;
- the cleaned environment;
- the database per example and its DSN;
- the varies `track = "php"` key;
- the `php_` test prefix;
- alternatives rejected:
  - **`shivammathur/setup-php` on the runner host** (lost: it installs the newest patch of a minor line, so the exact release cannot be pinned, and its extension set follows its own builds);
  - **one `composer install` per pin set** (lost: many installs per run for no gain; the name check gives the same honesty with one install);
  - **a Docker container per example** (lost: slower, and the job already runs inside the pinned image);
  - **a framework skeleton (`laravel/laravel`) as a pin** (lost: a whole app per example and `artisan` in every output; the standalone components teach the same ideas in one file, and a full app is shown as a tree);
  - **PHPBench for benchmark outputs** (lost: timing is not a fact; the runtime island prints counts instead, Decision 7).

- [ ] **Step 1: Failing tests** (unit tests in `run/php.rs`, beside the helpers):
  - `php_runner_takes_php_blocks`;
  - `other_tracks_are_collected_as_before`;
  - `php_command_shapes_are_parsed`;
  - `unknown_php_command_is_an_error`;
  - `ini_setting_must_be_on_the_list`;
  - `command_file_must_match_heading`;
  - `test_mode_needs_a_test_file`;
  - `php_deps_must_be_pin_names`;
  - `undeclared_namespace_is_an_error`;
  - `vendor_autoload_without_deps_is_an_error`;
  - `fatal_output_includes_stderr_and_exit_255`;
  - `warning_lines_are_compared_from_stderr`;
  - `lint_exit_code_follows_recorded_output`;
  - `analyse_exit_code_follows_recorded_output`;
  - `example_paths_are_removed`;
  - `object_handles_are_normalized`;
  - `phpunit_time_and_memory_are_normalized`;
  - `memory_exhausted_size_is_normalized`;
  - `inherited_php_variables_are_removed`;
  - `php_variant_of_core_file_is_collected`;
  - `varies_entry_matches_php_track`;
  - `timeout_applies_to_run_not_prepare`;
  - `missing_php_wrong_release_or_extension_is_an_error`;
  - `pdo_pgsql_needs_database_url`.

  The runs themselves are integration tests in `tests/it/run.rs`, `#[ignore]` unless PHP at the pinned release with the required extensions (and `DATABASE_URL` for the database fixture) is present. `php-examples` runs them with `--ignored run::php_`. They cover:
  - `php_example_runs_and_matches` (a hello-world with `printf`);
  - `php_type_error_matches` (a `TypeError` under `strict_types`, uncaught, exit 255, normalized trace);
  - `php_warning_matches` (an undefined array key warning on stderr after stdout);
  - `php_parse_error_lint_matches`;
  - `php_undeclared_package_fails` (`Illuminate\` used without the `laravel` pin);
  - `php_phpstan_mode_matches` (a level-8 finding);
  - `php_phpstan_check_fails_a_run_example` (an island-2 fixture with a finding);
  - `php_phpunit_mode_matches` (one passing and one failing test);
  - `php_fiber_example_matches`;
  - `php_pcntl_fork_example_matches` (the parent waits, then prints);
  - `php_psr15_handler_example_matches`;
  - `php_eloquent_sqlite_example_matches`;
  - `php_postgres_example_gets_a_fresh_database`.
- [ ] **Step 2: Implement.** Teaching comments go at:
  - `PhpRunner` as one more `Box<dyn Runner>` (Rust Book ch. 18);
  - the command-shape enum and its `match` (ch. 6, 19);
  - building the `php` command lines and the cleaned environment (ch. 8);
  - the pin prefixes in a `BTreeMap` and the namespace check (ch. 8);
  - the `Result` chains (ch. 9);
  - the normalization iterator chains and the regex replacements (ch. 13);
  - the child process with its timeout (ch. 16).
- [ ] **Step 3:** Run every other merged track's `run-examples`, PT and EN. The results are identical to `main`, with the same counts and warnings. Paste the summaries into the PR.
- [ ] **Step 4:** Run the synthetic PHP fixtures locally (in the pinned image) and in `php-examples`. State in the PR:
  - the cold run time (empty caches, including the extension build) and the warm run time of the job, from the Actions log;
  - the time per example cold and warm, by mode (analyse mode is the slowest), and the projected time for the full track (about 190 PHP examples per language at the end of the islands, from 31 masters × about 6 examples, plus the core variants later).
- [ ] **Step 5:** Paste into the PR two real failing runs, captured from `php-examples` (not typed by hand): the `TypeError` fixture and the warning fixture, each with its code, its recorded `output` and the job's line showing it matched. Then push a deliberately wrong recorded output on a throwaway commit, paste the job's mismatch report, and revert the commit before review.
- [ ] **Step 6: Commit.** `feat(content): PHP example runner`

**Done when:**
- Every test passes, including the ignored ones in `php-examples`.
- The runs of every other track report the same numbers as before.
- `content.yml` has every job green, and a throwaway PR touching only a file under `content/php/` (opened and closed by the Dev, as the path-filter PR did) runs `php-examples` and skips the other examples jobs.
- **Commands QA Lambdaria runs from a clean checkout** (inside `php:8.5.13-cli-trixie` with the four extensions added, or any PHP 8.5.13 with the required extensions, plus the pinned Composer):
  - `cargo test -p lambdaria-content --locked`;
  - `(cd crates/content/data/php-examples && php -n -v && php -n -m && composer validate --strict)`;
  - with `DATABASE_URL` set to a local PostgreSQL: `cargo test -p lambdaria-content --locked --test it -- --ignored run::php_`;
  - `cargo run -p lambdaria-content --release --locked -- run-examples crates/content/tests/fixtures/php-content --track php --lang en`, which reports every fixture as matching;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track php`, which reports 0 examples and passes;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track java --lang pt`, with the same summary as `main`.
- **A sample example passes:** QA writes a new 10-line PHP example into a scratch copy of the fixture tree (a `readonly` class changed with `clone()` and both printed), records its output by running it with the pinned release, and `run-examples` matches it. QA then changes one character of the recorded output and sees a mismatch.
- **Failures are real:** the PR shows the `TypeError` and the warning as captured from CI (Step 5), and they match what QA gets locally with the same pins.
- **Time and cost:** the `php-examples` job runs on a free standard runner, adds no paid service, finishes the fixtures in under 6 minutes cold (the extension build included) and under 3 minutes warm, and the PR's projection for the full C7 track is under 10 minutes warm. If the projection is over, the Dev changes the design (for example, caching the built extensions with `actions/cache`, or a derived image built once per pin change and published to the repository's free GHCR namespace, only if it adds no cost) before merging, not after.
- The ADR 034 PHP section exists, and `docs/content-format.md` and `content/TRANSLATING.md` describe PHP examples.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 13, 16, 18, 19.

### Task 2: PHP track skeleton (Conteúdo; QA Conteúdo)

**May run in parallel with Task 1:** it has no examples and no outputs. It may go as soon as C7 is opened (see "Order and parallel work").

**Files (public):**
- `content/php/track.toml`: `id = "php"`.
- `content/php/pt.toml` and `content/php/en.toml`: the track's `name` and `intro`.
- For each of the 8 islands, `content/php/<island>/` (folder name = island id, `php-` prefix) with:
  - `island.toml`: `id`, `order` from 1 to 8, `atlas_regions = []`, `bosses = []`. The boss id is added by its island task, because `check-quiz` requires a listed boss to exist;
  - `pt.toml` and `en.toml`: the island's `name` and a one-sentence `intro`.
- `content/i18n.toml`: add all 8 `php/php-<island>` entries now, because PT and EN are written together, so EN is mandatory from the first master on. Update the comment line that counts the listed tracks.
- `content/GLOSSARY.md`: the PHP track and island names in PT and EN, and the PHP terms that stay in English in both languages (`array`, `closure`, `enum`, `readonly`, `trait`, `fiber`, `generator`, `middleware`, `handler`, `autoload`, `opcode`, `OPcache`, `worker`, `pool`, `prepared statement`, `strict types`, `copy-on-write`, `refcount`, `stub`, `mock`). `tools/content/glossary-coverage.sh` passes.
- `content/README.md`: the tree gains `php/`.

**Files (quiz):**
- `php/.gitkeep`.
- `README.md`: the tree gains `php/` and the `bosses/php-*` naming.

**Behavior:**
- `check content` passes with 8 empty islands.
- Staging then shows a PHP tab with 8 islands and no masters. Island 1 is open and the others are locked (no boss yet, ADR 031). This is accepted while C7 runs, as C1–C5 accepted it (choice 5).
- With M4 Task 17 on staging, the dock lists the PHP islands and they use the generic island in the PHP biome (the dark-green village, spec 6.1; the dock and world map already have PHP colors in `crates/client/src/ui/dock.rs` and `crates/client/src/render/worldmap.rs`). Before Task 17 they are `NoMap` (ADR 040), and the catalog is the way in.

- [ ] **Step 1:** Write the files. Run `check content`, the quiz `check` and `tools/content/glossary-coverage.sh`.
- [ ] **Step 2: Commits.** `feat(content): PHP track skeleton` (public) and `chore: PHP track folder` (quiz). Quiz PR merged first.

**Done when:**
- Both CIs are green.
- QA Conteúdo sees the PHP tab on staging after the public merge's deploy.
- QA Conteúdo checks that the glossary has every island name in both languages.
- Not visual: the catalog already exists and nothing in its look changes.

**Reference:** none (content only).

### Tasks 3–41: PHP masters and bosses, one island per PR (Conteúdo; QA Conteúdo)

**One island per PR (owner, 2026-12-13).** Each island is delivered as **one task**: all its masters and its boss in **one PR pair**, the quiz PR merged first and then the public PR, after QA Conteúdo approves both current heads and every CI is green. The per-master and boss task numbers below (Tasks 3–41) are kept as the island's **checklist**, so the specs, prerequisites and cross-references stay addressable; they are not separate PRs or board rows. Core variants (Tasks 42–69 and 72–73) still go in batches of 3–5 masters.

| Island task | Checklist | Island | PR pair |
|---|---|---|---|
| Island 1 | Tasks 3–7 | `php-fundamentals` | 4 masters + `php-loose-comparator` |
| Island 2 | Tasks 8–12 | `php-types-and-objects` | 4 masters + `php-dangling-reference` |
| Island 3 | Tasks 13–17 | `php-arrays-and-generics` | 4 masters + `php-key-coercer` |
| Island 4 | Tasks 18–21 | `php-errors` | 3 masters + `php-silenced-warning` |
| Island 5 | Tasks 22–26 | `php-requests-and-concurrency` | 4 masters + `php-lost-update` |
| Island 6 | Tasks 27–31 | `php-backend` | 4 masters + `php-injected-query` |
| Island 7 | Tasks 32–36 | `php-testing-and-tooling` | 4 masters + `php-mocked-everything` |
| Island 8 | Tasks 37–41 | `php-runtime` | 4 masters + `php-leaky-worker` |

- **Board row:** one per island, title `[Conteúdo] C7 Tasks X–Y: island N <island-id>` (for example `[Conteúdo] C7 Tasks 3–7: island 1 php-fundamentals`), with the owner the board uses for content rows at that time.
- **Inside the PR,** one commit per master and one for the boss is recommended (it makes review and a revert easy), but the PR is reviewed and merged as a whole.
- **Prerequisites across islands** point only to earlier islands, which are merged before the next island's PR opens. Prerequisites inside an island are satisfied in the same PR.
- **Size.** An island PR is about 4–5 masters (roughly 20k words of lesson text per language, plus the quiz). If one goes over about 35k words per language, the Tech Lead splits it into two PR pairs (masters, then masters plus boss) before delegating, and records the split on the board row. The boss is always in the island's last pair, because `check-quiz` requires its masters to exist.

**Gate: no island task starts before Task 1 is on `main`.** As in C2–C5, Conteúdo does not draft masters ahead on the runner's branch: the outputs must come from the merged runner.

The work goes island by island, in order. Inside an island task, the masters are written in their `NN` order, then the boss.

**Checklist for every master of the island:**
- [ ] **Step 1:** Write `content/php/<island>/<NN>-<master-id>/`:
  - `meta.toml`: `id`, `order`, `techniques`, `topic`, an `npc_look` from the existing look fields, chapters, files, `deps` (pin names), commands and `prerequisites`. No `atlas_id` and no `atlas_page` (spec 6.5: new masters have no "Open in Atlas" link);
  - `pt.md` and `en.md`: the front matter (title, NPC name, `hello`, `after`, technique names and descriptions, and optional `[[further_reading]]`) and the chapters.

  Write the same master in `lambdaria-quiz/php/<island>/<NN>-<master-id>/` (`meta.toml`, `pt.toml`, `en.toml`). PT and EN are written together, and neither is a translation afterthought.
- [ ] **Step 2: Shape**, in the Atlas sizes. These are the C0 averages per master: about 11.6 questions, 1.6 traps, 3.9 incidents and 3 techniques.
  - 4 required chapters plus 1 extra. Each chapter has an idea file, one or two examples with real outputs, and 2–3 questions.
  - 1–2 traps (`find the line`, with an optional `nature` of `practice` or `security`) and 3–4 incidents (a log plus a question).
  - 10–14 questions in all, with at least 2 `bug` and 2 `complete`, the rest `choice`. All are tagged `php`.
  - Notes on the lines that teach the point. Side panels where a table or a flow explains better than prose.
  - **"See it in":** Lambdaria has no PHP code, so no lesson points at a Lambdaria file as if it were PHP. Where the task names a Lambdaria file, it is a **comparison** ("the same idea in Lambdaria's Rust: ..."), by path, without copying its code. Where the task says "no Lambdaria link", the idea file names none.
  - PHP manual references as "see the PHP manual, \"<page title>\"" in the idea text or a note, RFCs by title, PSRs by number and name.
  - **Further reading (optional):** at most three books per master, as `[[further_reading]]` in both language files, never cited in the chapters themselves.
- [ ] **Step 3: Commit** `feat(content): php <master-id>` in each repository, on the island's branches.

**Checklist for the island's boss:**
- [ ] **Step 4:** Write `lambdaria-quiz/bosses/<boss-id>/`:
  - `meta.toml`: `island = "php/<island>"`, `requires` (all the island's masters), 8 phase 1 attacks (formats `stack`, `log` and `ticket`, each one's right technique taught by a required master) and 4 phase 2 items (`choice`, `bug` or `complete`, tagged `php`);
  - `pt.toml` and `en.toml`: the name, lines, attack texts and phase 2 texts.
- [ ] **Step 5:** Add the boss id to `content/php/<island>/island.toml` `bosses`. Commit `feat(content): php boss <boss-id>` in each repository.

**Then, once per island:**
- [ ] **Step 6:** Run, from both checkouts side by side:
  - `run-examples content --track php --only php/<island> --lang pt`, then `--lang en`;
  - `check content`;
  - `check-quiz` (no baseline writes);
  - `pair --n 10 --seed <PR number>`.
- [ ] **Step 7:** Open both PRs (titles `feat(content): php island N <island-id>`) and link them. Paste the `pair` output and the `run-examples` summaries into the quiz PR body, with the list of masters and the boss. Send both to QA Conteúdo.

**Done when (every island task):**
- `ci`, `content.yml` (with the path filter: `content check`, `check-quiz` and `php-examples`) and the quiz `check` (run against the public branch) are green.
- `check content` reports no length warning, and the PT/EN structure is equal for every master.
- `check-quiz` reports no gap or length finding, with no baseline change, and the boss passes it (techniques taught by its required masters).
- Every `output` was produced by `run-examples`. QA Conteúdo reruns one example of each master from a clean checkout.
- QA Conteúdo approves both heads after the `pair` review and the originality spot-check (3 paragraphs per master).
- The pair is merged quiz first, then public, and `deploy-staging` is green.
- On staging, QA Conteúdo plays one chapter of each master, then beats the boss with an account that has done the island, and the next PHP island opens. For island 1, QA Conteúdo also confirms a guest can play it and fight the boss.
- The boss shows the generic figure. Not visual: no Designer review.

**Reference:** listed per master. "PHP manual" means php.net/manual, given by page title; RFCs are on wiki.php.net/rfc, given by title; PSRs on php-fig.org, given by number. The author confirms each page exists when writing. The boss checklist items have no reference (content only).

#### Island 1 · `php-fundamentals`

**Delivery:** Tasks 3–7 ship together as one PR pair (one island per PR).

**Task 3 · 01 `php-first-script`**
- **Chapters:**
  1. a first script: `<?php`, `declare(strict_types=1);`, `echo`, `php hello.php`; the script ends at the last line; no closing `?>` in a pure-PHP file;
  2. output: `echo` vs `print`, `printf` and `sprintf` specifiers (`%s`, `%d`, `%05.2f`, `%'*10s`), `PHP_EOL`, writing errors with `fwrite(STDERR, ...)`;
  3. exit codes: `exit(1)` for failure, what a shell or CI sees, and `php -l` for a syntax check (lint mode, a parse error shown);
  4. the CLI and the web: the same language under two SAPIs, `PHP_SAPI`, `$argv` and `$argc`, why web code never `echo`es errors (island 4 goes deep);
  5. extra: the interactive shell (`php -a`, shown) and the built-in server (`php -S`, shown, never for production).
- **Traps:** an error printed to stdout with exit code 0. **Incidents:** a cron script that "succeeded" while printing an error; a deploy broken by a stray `?>` and a trailing newline that sent output before headers.
- **See it in:** no Lambdaria link (no PHP code). Compare: Lambdaria's own first program, `crates/server/src/main.rs`, and its exit codes in `crates/content/src/main.rs`.
- **Reference:** PHP manual "PHP tags", "Command line usage", "echo", "sprintf", "Strict typing" (in "Type declarations").

**Task 4 · 02 `php-types-and-comparison`**
- **Chapters:**
  1. scalar types and `null`; `var_dump` vs `print_r` vs `var_export`; `get_debug_type`;
  2. comparison: `==` with type juggling vs `===`, PHP 8's string-to-number comparison (`0 == "a"` is now false), `<=>`, `null` and empty strings in comparisons, `empty` and `isset`;
  3. numbers: `int` size (`PHP_INT_MAX`), overflow to `float`, `0.1 + 0.2`, `intdiv` vs `/`, `%` and `fmod`, numeric strings and `is_numeric`;
  4. control flow: `if`/`elseif`, `match` (strict, no fallthrough, `UnhandledMatchError`) vs `switch` (loose, fallthrough), `for`, `foreach`, `while`, `break 2`;
  5. extra: why PHP compares loosely by default, and the history of `==` surprises fixed in PHP 8.
- **Traps:** a `switch` that matched `"0"` loosely. **Incidents:** an access check that passed with `"0e123" == "0e456"` (`nature = "security"`); a counter that turned into a float after overflow and lost precision.
- **See it in:** no Lambdaria link. Compare: Rust's exhaustive `match` in `crates/shared/src/protocol.rs`, and the C5 master `go-types-and-control-flow` if the player knows Go.
- **Reference:** PHP manual "Type Juggling", "Comparison Operators", "PHP type comparison tables", "match", "Integers"; the RFC "Saner string to number comparisons".
- **Prerequisite:** Task 3.

**Task 5 · 03 `php-functions-and-closures`**
- **Chapters:**
  1. functions with typed parameters and returns, defaults, nullable parameters, named arguments and why they help with booleans;
  2. variadics (`int ...$numeros`) and spread at the call, by-reference parameters and why to avoid them;
  3. closures: `function () use ($x)` captures by value, `use (&$x)` by reference, arrow functions capture automatically and by value, `static` closures;
  4. callables: first-class callable syntax (`strlen(...)`, `$obj->metodo(...)`), the pipe operator `|>` (PHP 8.5) to chain one-argument calls;
  5. extra: closures in constant expressions (PHP 8.5) and `Closure::bind` as an idea.
- **Traps:** an arrow function expected to change an outer variable. **Incidents:** a call with two `bool` arguments swapped; a callback given as a string that broke after a rename.
- **See it in:** no Lambdaria link. Compare: closures and captures in the C1 master `rust-iterators-closures`.
- **Reference:** PHP manual "Function arguments", "Anonymous functions", "Arrow Functions", "First class callable syntax"; the RFCs "Named Arguments", "Pipe operator v3".
- **Prerequisite:** Task 4.

**Task 6 · 04 `php-namespaces-and-autoloading`**
- **Chapters:**
  1. namespaces: `namespace Loja\Pedidos;`, `use`, aliases, functions and constants in namespaces, the global fallback for functions;
  2. `require`, `require_once`, `include`: what each does when the file is missing (warning vs fatal error);
  3. autoloading: `spl_autoload_register` mapping a class name to a file, PSR-4 as the convention (a tree shown as `text`);
  4. constants: `const` vs `define`, class constants (typed class constants, PHP 8.3), and `final` constants;
  5. extra: how Composer writes the autoloader (island 7), and why `require` chains disappeared.
- Examples that need several files are shown without an output (Global Constraints); the runnable ones register an autoloader that resolves classes declared in the same file or are about namespaces in one file.
- **Traps:** a class name whose namespace does not match its folder. **Incidents:** a "Class not found" in production on a case-sensitive file system; an `include` of a missing file that only warned and ran on.
- **See it in:** no Lambdaria link. Compare: the module tree declared in `crates/shared/src/lib.rs`, where `mod` and `use` play the role of namespaces and autoloading.
- **Reference:** PHP manual "Namespaces overview", "Using namespaces: Basics", "Autoloading Classes", "require", "Class Constants"; PSR-4, Autoloader.
- **Prerequisite:** Task 3.

**Task 7 · boss `php-loose-comparator`.** It requires Tasks 3–6.

#### Island 2 · `php-types-and-objects`

**Delivery:** Tasks 8–12 ship together as one PR pair (one island per PR).

**Task 8 · 01 `php-type-system`**
- **Chapters:**
  1. coercive vs strict mode: the same call with and without `declare(strict_types=1)`, decided by the **calling** file, and the `TypeError`;
  2. composite types: union (`int|string`), nullable (`?Pedido`), intersection (`Countable&Iterator`), DNF (`(A&B)|null`), `mixed` as the last resort;
  3. return types: `void`, `never` (a function that always throws or exits), `static` for fluent methods, `self`;
  4. implicit nullable parameters deprecated in PHP 8.4 (the deprecation shown), and `#[\NoDiscard]` (PHP 8.5) with the warning when a result is ignored;
  5. extra: how PHP checks types at run time, and what PHPStan adds before it runs (island 3).
- **Traps:** a file without `strict_types` that silently turned `"12abc"` into a number. **Incidents:** a price saved as `0` after a float was coerced to an `int` parameter; a function typed `: array` that returned `null` on one path and crashed later.
- **See it in:** no Lambdaria link. Compare: the id types in Rust (`crates/shared/src/content.rs`): a `QuestionId` passed where a `MasterId` is expected does not compile, while the text inside is checked at run time (`MasterId::new`).
- **Reference:** PHP manual "Type declarations", "Type System", "Union Types", "never"; the RFCs "Deprecate implicitly nullable parameter types", "Marking return values as important (#[\NoDiscard])".
- **Prerequisite:** Task 5.

**Task 9 · 02 `php-classes-readonly-and-enums`**
- **Chapters:**
  1. classes with constructor promotion, `final` by default, `private` by default, named constructors (`static fn criar(...)`);
  2. `readonly` properties and classes, the error when writing twice, and changing a copy with `clone($obj, ['campo' => ...])` (PHP 8.5);
  3. enums: pure and backed, methods and constants on enums, `cases()`, `from` vs `tryFrom`, enums in `match`;
  4. property hooks (`get`/`set`) and asymmetric visibility (`public private(set)`) in PHP 8.4, instead of getter/setter pairs; `new Classe()->metodo()` without extra parentheses;
  5. extra: traits as horizontal reuse (and their limits), abstract classes vs interfaces.
- **Traps:** a `readonly` object holding a mutable array of objects. **Incidents:** an order status stored as a free string that held `"pago"`, `"Pago"` and `"PAID"`; a value object changed by a setter in one place and seen changed everywhere.
- **See it in:** no Lambdaria link. Compare: Rust enums with data in `crates/shared/src/protocol.rs`, and values that cannot change unless the variable is `mut`.
- **Reference:** PHP manual "Classes and Objects", "Constructor Promotion", "Readonly properties", "Enumerations", "Property Hooks", "Asymmetric Property Visibility"; the RFC "Clone with v2".
- **Prerequisite:** Task 8.

**Task 10 · 03 `php-values-and-references`**
- **Chapters:**
  1. arrays and strings are values: assigning copies (lazily, copy-on-write), changing the copy leaves the original;
  2. objects are handles: two variables, one object; `clone` makes a shallow copy and `__clone` for deep copies;
  3. references with `&`: by-reference parameters, by-reference `foreach` and the reference that stays after the loop (printed);
  4. weak references: `WeakReference` and `WeakMap` for data attached to objects without keeping them alive;
  5. extra: refcounting and copy-on-write as the engine sees them (`debug_zval_refcount` named, not run), and why references make code slower, not faster.
- **Traps:** the second `foreach` that overwrote the last element through a leftover reference. **Incidents:** a cache keyed by objects that never freed memory in a worker; a shallow `clone` that shared a nested object between two orders.
- **See it in:** no Lambdaria link. Compare: moves and borrows in the C1 masters `rust-ownership-moves` and `rust-borrowing`.
- **Reference:** PHP manual "References Explained", "Objects and references", "Object Cloning", "WeakMap", "WeakReference".
- **Prerequisite:** Task 9.

**Task 11 · 04 `php-strings-and-encoding`**
- **Chapters:**
  1. a string is bytes: `strlen` counts bytes, `$s[0]` is a byte, a PT word with accents measured both ways;
  2. UTF-8 with `mbstring`: `mb_strlen`, `mb_substr`, `mb_strtoupper`, `mb_str_pad` (PHP 8.3), `mb_trim` (PHP 8.4), invalid UTF-8 and `mb_check_encoding`;
  3. building strings: interpolation rules (`"{$pedido->id}"`), heredoc and nowdoc, `sprintf`, `implode`, and concatenation in a loop;
  4. string functions: `str_contains`, `str_starts_with`, `explode` with a limit, `trim` vs `mb_trim`, `strcmp` vs `===`, `Stringable` and `__toString`;
  5. extra: locale-aware formatting with `intl` (`NumberFormatter` for money in pt-BR and en-US).
- **Traps:** `substr` cutting a name in the middle of a character. **Incidents:** user names shown as broken characters in a report; a slug that lost every accented letter.
- **See it in:** no Lambdaria link. Compare: a text limit counted in characters, not bytes, in `crates/shared/src/chat.rs` (`ChatText::parse`).
- **Reference:** PHP manual "Strings", "Multibyte String", "Details of the String Type", "Heredoc", "Stringable", "NumberFormatter".
- **Prerequisite:** Task 4.

**Task 12 · boss `php-dangling-reference`.** It requires Tasks 8–11.

#### Island 3 · `php-arrays-and-generics`

**Delivery:** Tasks 13–17 ship together as one PR pair (one island per PR).

**Task 13 · 01 `php-arrays`**
- **Chapters:**
  1. one type for lists and maps: an ordered hash map, insertion order kept, `array_is_list` (PHP 8.1);
  2. key coercion: `"1"` becomes `1`, `true` becomes `1`, `1.7` becomes `1` with a deprecation, `null` becomes `""` (printed with `var_dump`);
  3. reading safely: undefined key warning, `isset` vs `array_key_exists` vs `??`, `??=`;
  4. destructuring (`[$a, $b] = ...`, `['id' => $id] = ...`), spread with string keys (PHP 8.1), and when a small class beats an array;
  5. extra: packed vs hash arrays inside the engine as an idea, and why arrays are values (copy-on-write, Task 10).
- **Traps:** a map with numeric-string ids that became a list after `array_merge`. **Incidents:** product ids `"007"` and `"7"` that collided in a lookup; a missing key that produced `null` and a wrong total.
- **See it in:** no Lambdaria link. Compare: `BTreeMap` in `crates/shared/src/progress.rs`, where keys keep their type.
- **Reference:** PHP manual "Arrays", "array_is_list", "Destructuring assignment" (in "list"), "Null coalescing operator".
- **Prerequisite:** Task 10.

**Task 14 · 02 `php-array-functions`**
- **Chapters:**
  1. `array_map`, `array_filter` (keys preserved, `ARRAY_FILTER_USE_KEY`), `array_values` to reindex, `array_reduce`;
  2. finding: `array_find`, `array_find_key`, `array_any`, `array_all` (PHP 8.4), `array_first` and `array_last` (PHP 8.5), `in_array` with `strict: true`;
  3. sorting: `sort`, `asort`, `ksort`, `usort` with `<=>`, sorting by several fields, stable sort since PHP 8.0, sorting in place returns `true`;
  4. reshaping: `array_column`, `array_combine`, `array_flip`, `array_chunk`, `array_merge` vs `+`;
  5. extra: functional style vs `foreach` in PHP: readability first.
- **Traps:** `array_filter` followed by `[0]` on a list whose first key was removed. **Incidents:** a ranking that reordered ties between runs on an old version (stable sort explained); a merge with `+` that silently kept the old value.
- **See it in:** no Lambdaria link. Compare: iterator adaptors in `crates/content/src/check.rs`.
- **Reference:** PHP manual "Array Functions", "usort", "Sorting Arrays", "array_find", "array_first"; the RFC "Make sorting stable".
- **Prerequisite:** Task 13.

**Task 15 · 03 `php-iterators-and-generators`**
- **Chapters:**
  1. `foreach` over objects: `Iterator` and `IteratorAggregate`, `Traversable`;
  2. generators: `yield`, keys, a generator that reads a big input line by line, laziness (printed order of work);
  3. `yield from`, generator return values, `iterator_to_array` and its key collisions (`preserve_keys: false`);
  4. SPL structures: `SplQueue`, `SplStack`, `SplPriorityQueue`, `SplObjectStorage`, `SplFixedArray`, and when an array is enough;
  5. extra: sending values into a generator (`send`) as an idea, the base of PHP coroutines before Fibers.
- **Traps:** `iterator_to_array` over a `yield from` that lost values to duplicate keys. **Incidents:** an export that loaded a whole table into an array and hit `memory_limit`; a generator consumed twice.
- **See it in:** no Lambdaria link. Compare: lazy iterators in the C1 master `rust-iterators-closures`.
- **Reference:** PHP manual "Generators", "Iterator", "IteratorAggregate", "SPL Data structures", "iterator_to_array".
- **Prerequisite:** Task 14.

**Task 16 · 04 `php-generics-in-docblocks`**
- **Chapters:**
  1. PHP has no runtime generics: an `array` parameter accepts anything; what that costs;
  2. `@template T`, `@param list<T>`, `@return array<string, T>`, array shapes (`array{id: int, nome: string}`), checked by PHPStan (analyse mode);
  3. a typed collection class (`@template T`, `@implements IteratorAggregate<int, T>`), and a finding when the wrong type is added;
  4. variance (`@template-covariant`), `class-string<T>`, and when a small class is better than an array shape;
  5. extra: why native generics are hard for PHP (run-time checks, the engine) as an idea.
- **Traps:** a docblock that says `list<Pedido>` while the code returns a map. **Incidents:** a "typed" collection that held `null` in production because nobody ran the analyser; a shape that drifted from the API it described.
- **See it in:** no Lambdaria link. Compare: real generics and trait bounds in the C1 master `rust-generics-traits`.
- **Reference:** PHPStan docs "Generics", "PHPDoc Types", "Rule Levels"; PHP manual "Iterator".
- **Prerequisites:** Tasks 8 and 15.

**Task 17 · boss `php-key-coercer`.** It requires Tasks 13–16.

#### Island 4 · `php-errors`

**Delivery:** Tasks 18–21 ship together as one PR pair (one island per PR).

**Task 18 · 01 `php-exceptions`**
- **Chapters:**
  1. `throw` and `try`/`catch`; the uncaught exception output (stderr, exit 255, short trace); `Throwable`, `Exception` and `Error` (`TypeError`, `ValueError`, `DivisionByZeroError`);
  2. `finally` and its order, multi-catch (`catch (A | B $e)`), catching without a variable (PHP 8.0), `throw` as an expression (`?? throw`);
  3. custom exceptions: a small hierarchy per module, named constructors (`PedidoNaoEncontrado::comId(42)`), extra fields;
  4. chaining with `$previous`, reading a chained trace, rethrowing without losing the cause;
  5. extra: exceptions and performance (cheap until thrown), and `Error` as "a bug, do not catch".
- **Traps:** a `catch (Exception $e)` that misses a `TypeError`. **Incidents:** a lost root cause because an exception was rethrown without `$previous`; a `catch (Throwable)` that hid a bug for months.
- **See it in:** no Lambdaria link. Compare: `Result` and `?` in the C1 master `rust-question-mark-and-conversions`.
- **Reference:** PHP manual "Exceptions", "Throwable", "Predefined Exceptions", "Error"; the RFC "throw expression".

**Task 19 · 02 `php-warnings-and-error-handlers`**
- **Chapters:**
  1. the older layer: warnings, notices and deprecations go on running (an undefined key warning shown with its stdout result);
  2. settings: `error_reporting`, `display_errors` vs `log_errors`, development vs production values (`-d` in the command);
  3. `set_error_handler` that throws `ErrorException`, so warnings become exceptions; `set_exception_handler` as the last net;
  4. the `@` operator and what it hides; fatal errors cannot be caught, their backtrace (PHP 8.5), and `register_shutdown_function` with `error_get_last`;
  5. extra: deprecations as a migration plan (a deprecation in 8.5 is an error in 9).
- **Traps:** an `@file_get_contents` that returned `false` and was used as a string. **Incidents:** stack traces with a database password shown to users by `display_errors = On` (`nature = "security"`); a worker that died silently on a fatal error.
- **See it in:** no Lambdaria link. Compare: `tracing` error logs in `crates/server/src/main.rs`.
- **Reference:** PHP manual "Errors", "Error Handling and Logging" (runtime configuration), "set_error_handler", "ErrorException", "Error Control Operators"; the RFC "Error Backtraces v2".
- **Prerequisite:** Task 18.

**Task 20 · 03 `php-error-design`**
- **Chapters:**
  1. domain exceptions vs technical ones; translating a `PDOException` into `PedidoNaoSalvo` at the repository boundary;
  2. exceptions vs result objects (`Resultado::ok()`/`falha()`), and `#[\NoDiscard]` on methods that return one;
  3. at the HTTP edge: one handler that maps exceptions to status codes, safe messages for clients, details only in the log;
  4. logging with context through PSR-3 (`$logger->error('...', ['pedido' => 42, 'exception' => $e])`), with a tiny in-memory logger, logging once;
  5. extra: retries only for safe, idempotent operations (link to the core `fin-idempotency`).
- **Traps:** an error message with internal SQL returned to the client. **Incidents:** the same failure logged at every layer; a retried payment that charged twice.
- **See it in:** no Lambdaria link. Compare: `DbError` in `crates/server/src/db.rs` (a typed error with its source) and the C1 master `rust-error-types`.
- **Reference:** PSR-3, Logger Interface; PHP manual "Extending Exceptions".
- **Prerequisites:** Tasks 18 and 19.

**Task 21 · boss `php-silenced-warning`.** It requires Tasks 18–20.

#### Island 5 · `php-requests-and-concurrency`

**Delivery:** Tasks 22–26 ship together as one PR pair (one island per PR).

**Task 22 · 01 `php-request-lifecycle`**
- **Chapters:**
  1. shared nothing: each request starts with empty memory and ends by throwing it away; static variables do not survive a request (shown as a diagram and a CLI simulation of two requests);
  2. SAPIs: the web server hands the request to PHP-FPM, a pool of worker processes, each serving one request at a time (flow panel); what concurrency means here;
  3. input and output: superglobals (`$_GET`, `$_POST`, `$_SERVER`) wrapped once into a request object, `php://input`, output buffering (`ob_start`), `header()` and "headers already sent" (CLI-run example with `headers_sent()`);
  4. what survives between requests: OPcache, the database, a cache server, files; never a PHP variable;
  5. extra: application servers that keep PHP alive between requests (FrankenPHP worker mode, RoadRunner, Laravel Octane) as ideas, and what they change.
- **Traps:** a static cache that a developer expected to persist between requests. **Incidents:** "headers already sent" after a BOM at the start of a file; a "connection pool" written in PHP that opened a new connection per request anyway.
- **See it in:** no Lambdaria link. Compare: Lambdaria's long-running server with shared room state (`crates/server/src/room.rs`, ADR 010), the opposite model.
- **Reference:** PHP manual "Server API" (`php_sapi_name`), "FastCGI Process Manager (FPM)", "Output Control", "header", "Predefined Variables".
- **Prerequisite:** Task 3.

**Task 23 · 02 `php-processes-and-signals`**
- **Chapters:**
  1. `proc_open` with pipes: run a child, read its output, check its exit code;
  2. `pcntl_fork` and `pcntl_waitpid`: the parent waits for every child, then prints results in a fixed order;
  3. signals: `pcntl_async_signals(true)`, `pcntl_signal(SIGTERM, ...)`, a loop that stops cleanly after the current job (the signal sent to itself with `posix_kill` for a deterministic example);
  4. why FPM uses processes, not threads: isolation, memory per worker, crashes that take one request only;
  5. extra: `pcntl` is CLI-only, and parallel extensions as ideas.
- **Traps:** a parent that exits before its children and leaves zombies. **Incidents:** a deploy that killed workers mid-job because `SIGTERM` was ignored; a forked child that shared the parent's database connection.
- **See it in:** no Lambdaria link. Compare: the core Linux master `processes-and-signals` (shell), and `tokio::signal` in `crates/server/src/main.rs`.
- **Reference:** PHP manual "Process Control", "pcntl_fork", "pcntl_signal", "proc_open".
- **Prerequisite:** Task 22.

**Task 24 · 03 `php-fibers-and-event-loop`**
- **Chapters:**
  1. `Fiber`: start, `Fiber::suspend`, resume, return values; printed order shows the hand-offs;
  2. a tiny scheduler by hand: a queue of fibers run round-robin;
  3. the Revolt event loop (`revolt` pin): `EventLoop::defer`, `queue`, `delay` with a fake or tiny delay and ordering only, `EventLoop::getSuspension`;
  4. one blocking call (`sleep`, a blocking query) stalls every fiber; non-blocking I/O as the condition for async PHP;
  5. extra: async libraries built on fibers (AMPHP, ReactPHP) as ideas, and the "True Async" proposals as an idea.
- **Traps:** a `sleep()` inside a fiber-based server. **Incidents:** a websocket server in PHP that froze for every client during one slow query; a fiber that was never resumed and leaked.
- **See it in:** no Lambdaria link. Compare: `async`/`.await` on Tokio in the C1 master `rust-async-await` and `crates/server/src/ws.rs`.
- **Reference:** PHP manual "Fibers"; the RFC "Fibers"; Revolt docs "Event Loop".
- **Prerequisite:** Task 23.

**Task 25 · 04 `php-races-and-locks`**
- **Chapters:**
  1. the race between requests: two requests read a balance, both write; shown as an interleaving table and reproduced with two PDO connections in one script (PostgreSQL);
  2. atomic updates: `UPDATE ... SET estoque = estoque - 1 WHERE estoque > 0` and checking `rowCount()`;
  3. pessimistic and optimistic locks: `SELECT ... FOR UPDATE` in a transaction; a `version` column and a retry;
  4. files and sessions: `flock` with `LOCK_EX`, PHP's session file lock that serializes a user's requests, and idempotency keys for retried POSTs;
  5. extra: distributed locks as an idea, and why "just use a lock in PHP memory" cannot work (Task 22).
- **Traps:** a check-then-insert without a unique constraint. **Incidents:** oversold stock on a flash sale; a slow dashboard because every AJAX call waited for the session lock.
- **See it in:** no Lambdaria link. Compare: the core masters `transactions-acid` and `fin-idempotency`.
- **Reference:** PHP manual "flock", "PDOStatement::rowCount", "Sessions" (session locking); PostgreSQL docs "Explicit Locking".
- **Prerequisites:** Tasks 22 and 18; core `transactions-acid`.

**Task 26 · boss `php-lost-update`.** It requires Tasks 22–25.

#### Island 6 · `php-backend`

**Delivery:** Tasks 27–31 ship together as one PR pair (one island per PR).

**Task 27 · 01 `php-psr-http-and-middleware`**
- **Chapters:**
  1. PSR-7: immutable `ServerRequestInterface` and `ResponseInterface` (`nyholm/psr7`), `withHeader` returns a new object, PSR-17 factories;
  2. PSR-15: a `RequestHandlerInterface`, a `MiddlewareInterface` pipeline (logging, auth), called in-process and printed;
  3. routing: method and path to a handler with `match` and a small router that extracts `{id}`, 404 vs 405;
  4. JSON in and out: `json_decode` with `JSON_THROW_ON_ERROR`, validating the decoded shape, `json_encode` with `JSON_UNESCAPED_UNICODE`, status codes and `Content-Type`;
  5. extra: what frameworks add on top (routing tables, DI, error pages), and PSR-11 containers as an idea.
- **Traps:** a middleware that changed a request and forgot to pass the new object on. **Incidents:** `json_decode` returning `null` on bad input and a "successful" empty update; a 200 returned for a validation error.
- **See it in:** no Lambdaria link. Compare: Axum handlers and layers in `crates/server/src/lib.rs`, the same handler-and-middleware shape.
- **Reference:** PSR-7, HTTP message interfaces; PSR-15, HTTP Server Request Handlers; PSR-17, HTTP Factories; PHP manual "json_decode", "JsonException".
- **Prerequisites:** Tasks 9 and 20; core `http-rest`.

**Task 28 · 02 `php-pdo-and-transactions`**
- **Chapters:**
  1. connecting: `PDO::connect` returning `Pdo\Pgsql` (PHP 8.4) from the environment, `ERRMODE_EXCEPTION` (the default since PHP 8.0), `ATTR_EMULATE_PREPARES` off;
  2. prepared statements: named placeholders, `execute` with an array, `fetch`/`fetchAll` modes, `FETCH_CLASS` vs mapping by hand to a `readonly` class;
  3. transactions: `beginTransaction`, `commit`, `rollBack` in `catch`, a helper that wraps a callable, `inTransaction`;
  4. N+1: a query per row vs one query with `= ANY(?)` (an array parameter) or a join; counting queries;
  5. extra: SQLite in memory for tests (`new PDO('sqlite::memory:')`), and query builders and ORMs as ideas (Task 30).
- **Traps:** a transaction left open after an exception without `rollBack`. **Incidents:** a page that ran 301 queries; a half-saved order after a failure between two `INSERT`s.
- **See it in:** no Lambdaria link. Compare: `sqlx` queries with bound parameters in `crates/server/src/auth/session.rs`, and a transaction in `crates/server/src/db.rs` (`limited_to`).
- **Reference:** PHP manual "PDO", "Prepared statements and stored procedures", "Transactions and auto-commit", "Pdo\Pgsql"; the RFC "PDO driver specific subclasses".
- **Prerequisites:** Tasks 25 and 27; core `relational-sql`, `orm-jpa-n1`.

**Task 29 · 03 `php-web-security`**
- **Chapters:**
  1. SQL injection: a concatenated query exploited on a test table, fixed with a prepared statement; identifiers (column names) by allowlist, never by placeholder;
  2. XSS: output escaping with `htmlspecialchars($s, ENT_QUOTES | ENT_SUBSTITUTE, 'UTF-8')` at the point of output, context matters (HTML vs attribute vs JS), templates that escape by default;
  3. CSRF and sessions: a token from `random_bytes` compared with `hash_equals`, cookie flags (`HttpOnly`, `Secure`, `SameSite`), `session_regenerate_id(true)` on login, `session.use_strict_mode` (run with `-d`, session handling simulated in the CLI);
  4. passwords: `password_hash` with `PASSWORD_ARGON2ID` or the default bcrypt (cost 12 since PHP 8.4), `password_verify`, `password_needs_rehash` on login (hashes never printed);
  5. extra: `unserialize` on user input and object injection, `allowed_classes`, and file upload checks.
- **Traps:** a `==` comparison of tokens (`nature = "security"`). **Incidents:** a leaked database of `md5` passwords; an account takeover through session fixation.
- **See it in:** no Lambdaria link. Compare: Lambdaria's session cookie in `crates/server/src/auth/session.rs` and login in `crates/server/src/auth/routes.rs`.
- **Reference:** PHP manual "SQL Injection", "Password Hashing", "Session Security", "htmlspecialchars", "hash_equals", "random_bytes"; OWASP cheat sheets by title ("Cross Site Scripting Prevention", "Cross-Site Request Forgery Prevention").
- **Prerequisites:** Task 28; core `password-hashing`, `owasp`, `session-token-jwt`.

**Task 30 · 04 `php-laravel-essentials`**
- **Chapters:**
  1. a Laravel app's shape (tree as `text`: `routes/web.php`, `app/Http/Controllers`, `app/Models`, `database/migrations`), the request path through the kernel and middleware, `php artisan` commands shown;
  2. the service container (`illuminate/container`): binding an interface, constructor injection, singletons vs per-call, run standalone;
  3. Eloquent (`illuminate/database` with SQLite in memory): a model, queries, `with()` eager loading vs N+1 (queries counted with the query log), `$fillable` and mass assignment;
  4. validation (`illuminate/validation`): rules, error messages in PT and EN, validated data only;
  5. extra: queues, jobs and the scheduler, and Laravel's testing helpers, as ideas linked to island 8.
- Route and controller code is shown without an output (it needs a full app); everything with an output runs on the standalone components (Decision 1).
- **Traps:** `Model::create($request->all())` with an unguarded model (`nature = "security"`). **Incidents:** an admin flag set through mass assignment; a list page with one query per row from a lazy relationship.
- **See it in:** no Lambdaria link. Compare: the C1 master on Axum (`rust-axum-routing`) for the same request path in Rust.
- **Reference:** Laravel docs "Service Container", "Eloquent: Getting Started", "Eloquent: Relationships" (eager loading), "Validation", "Request Lifecycle".
- **Prerequisites:** Tasks 27 and 28.

**Task 31 · boss `php-injected-query`.** It requires Tasks 27–30.

#### Island 7 · `php-testing-and-tooling`

**Delivery:** Tasks 32–36 ship together as one PR pair (one island per PR).

**Task 32 · 01 `php-composer`**
- **Chapters:**
  1. `composer.json` (as `json`): `require` and `require-dev`, version constraints (`^2.1`, `~2.1.0`, `2.1.*`) and what each allows;
  2. `composer.lock`: why apps commit it, `install` vs `update`, reproducible deploys (`--no-dev --optimize-autoloader`);
  3. autoloading: PSR-4 mapping, `dump-autoload`, classmap-authoritative in production; platform requirements (`"php": "^8.5"`, `"ext-pdo_pgsql": "*"`);
  4. the supply chain: `composer audit`, abandoned packages, plugins and scripts as code that runs on install (`allow-plugins`);
  5. extra: libraries vs applications (do not commit the lock in a library), and private repositories as an idea.
- All Composer commands are shown without an output (Global Constraints); the examples with an output use the installed autoloader.
- **Traps:** a `*` constraint in production. **Incidents:** a deploy that pulled a new major version because the lock was not committed; a malicious package script run on `composer install`.
- **See it in:** no Lambdaria link. Compare: `Cargo.toml` and `Cargo.lock` in the repository root, and the C1 master `rust-cargo-workspaces`.
- **Reference:** Composer docs "Basic usage", "Versions and constraints", "The composer.json schema", "Autoloader optimization", "Command-line interface" (`audit`).
- **Prerequisite:** Task 6.

**Task 33 · 02 `php-phpunit-basics`**
- **Chapters:**
  1. a first test: `final class PrecoTest extends TestCase`, `#[Test]` or `test` prefix, `assertSame` vs `assertEquals`, the PHPUnit output (test mode);
  2. a failing test and reading its diff; `expectException` and `expectExceptionMessage`;
  3. data providers: `#[DataProvider]` with named cases, `#[TestWith]`, and test names as sentences (`--testdox`);
  4. setup: `setUp` gives each test a fresh fixture, tests never depend on order, `--filter`;
  5. extra: coverage as an idea (needs an extension, not run), and mutation testing as an idea.
- **Traps:** `assertEquals` passing for `"1"` and `1`. **Incidents:** tests that passed alone and failed together because of a static property; a provider whose cases all hit the same branch.
- **See it in:** no Lambdaria link. Compare: `#[test]` functions in `crates/shared/src/progress.rs` and the core master `testing`.
- **Reference:** PHPUnit manual "Writing Tests for PHPUnit", "Assertions", "Data Providers", "Fixtures", "The Command-Line Test Runner".
- **Prerequisite:** Task 18.

**Task 34 · 03 `php-test-doubles`**
- **Chapters:**
  1. seams: depend on a small interface, pass a fake in the test (a hand-written `RepositorioEmMemoria`);
  2. PHPUnit doubles: `createStub` for queries, `createMock` with `expects($this->once())` for commands, and a test that over-mocks;
  3. time and randomness: an injected `ClockInterface` (PSR-20) and a seeded `Randomizer`, instead of `time()` and `rand()`;
  4. testing a PSR-15 handler in-process, and a repository against SQLite in memory with the real SQL;
  5. extra: contract tests that run the fake and the real implementation through the same test.
- **Traps:** a mock that asserts on every internal call. **Incidents:** a test suite that broke on every refactor because of mocks; a test that failed only around midnight.
- **See it in:** no Lambdaria link. Compare: the fake `FakeGitHub` in `crates/server/tests/support/github.rs`, and the test helpers in `crates/server/tests/it/ws.rs`.
- **Reference:** PHPUnit manual "Test Doubles"; PSR-20, Clock.
- **Prerequisites:** Tasks 27 and 33.

**Task 35 · 04 `php-static-analysis-and-ci`**
- **Chapters:**
  1. PHPStan: levels 0 to 10, the same file analysed at level 5 and level 8 (analyse mode), reading a finding;
  2. typing for the analyser: `@var` only as a last resort, `@phpstan-assert`, narrowing with `instanceof` and `assert`;
  3. the baseline: why it exists for old code and why it only shrinks; deprecations reported in CI;
  4. a CI pipeline (YAML shown): `composer validate`, `composer audit`, `php -l`, PHPStan, PHPUnit; formatting with PER Coding Style and a formatter as an idea;
  5. extra: Psalm and Rector as ideas (upgrades by automated refactoring).
- **Traps:** an `@var` that lies to the analyser. **Incidents:** a null crash in production that level 8 would have found; a baseline that grew to 4,000 entries.
- **See it in:** no Lambdaria link. Compare: `cargo clippy --all-targets -- -D warnings` in `.github/workflows/ci.yml`.
- **Reference:** PHPStan docs "Rule Levels", "The Baseline", "Narrowing Types", "Command Line Usage"; PER Coding Style.
- **Prerequisites:** Tasks 16 and 33.

**Task 36 · boss `php-mocked-everything`.** It requires Tasks 32–35.

#### Island 8 · `php-runtime`

**Delivery:** Tasks 37–41 ship together as one PR pair (one island per PR).

**Task 37 · 01 `php-engine-and-opcache`**
- **Chapters:**
  1. from source to opcodes: `PhpToken::tokenize` on a small snippet (printed tokens), the AST and the opcodes as a flow panel;
  2. OPcache: compile once, reuse; always built in since PHP 8.5; `opcache_get_status(false)` keys printed with `-d opcache.enable_cli=1` (enabled flags only, never memory numbers);
  3. production settings (`ini` shown): `opcache.validate_timestamps=0`, reloading FPM on deploy, `opcache.memory_consumption` and `max_accelerated_files`;
  4. preloading (`opcache.preload`, shown) and the JIT (`opcache.jit=tracing`, shown): what they speed up and what they do not (I/O-bound web requests);
  5. extra: the Zend engine's values (zvals) and why PHP 7 doubled speed, as an idea.
- **Traps:** a deploy with `validate_timestamps=0` and no reload. **Incidents:** half the servers serving old code after a deploy; a JIT turned on that changed nothing for a database-bound app.
- **See it in:** no Lambdaria link. Compare: ahead-of-time compilation of the Rust server (`cargo build --release` in `crates/server/Dockerfile`).
- **Reference:** PHP manual "OPcache", "Runtime Configuration" (OPcache), "Preloading", "PhpToken"; the RFC "Make OPcache a non-optional part of PHP".
- **Prerequisite:** Task 22.

**Task 38 · 02 `php-memory-and-gc`**
- **Chapters:**
  1. refcounting: a value freed when its last variable goes (a `__destruct` that prints shows the moment);
  2. cycles: two objects that point at each other, `gc_collect_cycles()` and its returned count, `gc_status()` runs and collected counts;
  3. `memory_limit` and the fatal error (run with `-d memory_limit=...`, normalized), generators vs arrays for big data;
  4. leaks that matter: in a request they vanish; in a worker (Task 39) they grow; static caches, event listeners, `WeakMap` as the fix;
  5. extra: memory profiling tools as ideas, and `memory_get_usage` as a debugging tool never printed in lessons.
- **Traps:** a static registry of objects in a long-running worker. **Incidents:** a queue worker killed by the OOM killer after 10,000 jobs; a CSV export that hit `memory_limit` at 50,000 rows.
- **See it in:** no Lambdaria link. Compare: `Drop` and `Rc` cycles in the C1 master `rust-smart-pointers`.
- **Reference:** PHP manual "Garbage Collection", "Reference Counting Basics", "Collecting Cycles", "gc_status", "memory_limit".
- **Prerequisite:** Task 10.

**Task 39 · 03 `php-fpm-and-workers`**
- **Chapters:**
  1. PHP-FPM pools (`ini` shown): `pm = static | dynamic | ondemand`, `pm.max_children` from memory per worker (arithmetic printed by a tiny script), `pm.max_requests`;
  2. the slow log and `request_terminate_timeout`, the FPM status page as an idea, 502 vs 504 at the proxy;
  3. long-running workers: a queue consumer loop (an in-memory or SQLite queue), `max_jobs` and memory checks, then exit for the supervisor to restart, `SIGTERM` handled between jobs (Task 23);
  4. moving slow work to a queue: email, reports, webhooks; at-least-once delivery and idempotent jobs;
  5. extra: Laravel queues and Horizon, Octane and FrankenPHP worker mode, as ideas, and what changes when memory survives requests.
- **Traps:** a worker that keeps a stale database connection forever. **Incidents:** all FPM children busy and 502s during a traffic spike; duplicated emails after a worker restart mid-job.
- **See it in:** no Lambdaria link. Compare: the core masters `rabbitmq-kafka` and `guaranteed-delivery`, and the core Linux master `systemd-and-logs`.
- **Reference:** PHP manual "FastCGI Process Manager (FPM)", "Configuration" (FPM); Laravel docs "Queues".
- **Prerequisites:** Tasks 23 and 38.

**Task 40 · 04 `php-profiling-and-performance`**
- **Chapters:**
  1. measure first: count work, not time; a request that runs N queries, counted with a PDO wrapper;
  2. profilers (Xdebug, SPX, Blackfire) as ideas: a profile shown as `text`, reading inclusive vs exclusive cost;
  3. common wins: avoiding N+1, the optimized autoloader, the realpath cache, building strings with `implode`, caching computed values per request;
  4. caching between requests: HTTP caching and a cache server (links to the core), never PHP memory under FPM;
  5. extra: why micro-benchmarks lie, and how to run one honestly (outside lessons).
- **Traps:** an "optimization" that cached in a static variable under FPM. **Incidents:** a page that got slow as a table grew, from a loop of queries; a profile taken on a developer machine with Xdebug on.
- **See it in:** no Lambdaria link. Compare: the core masters `caching-strategies` and `logs-metrics-traces`.
- **Reference:** PHP manual "Performance Considerations" (realpath cache settings), Composer docs "Autoloader optimization", Xdebug docs "Profiling".
- **Prerequisites:** Tasks 28 and 37.

**Task 41 · boss `php-leaky-worker`.** It requires Tasks 37–40.

### Tasks 42–69 and 72–73: PHP variants of the core (Conteúdo; QA Conteúdo)

The format already exists (ADR 035, C1 Tasks 3 and 4), so these need only Task 1 on `main`. They start after island 8's boss (Task 41) is merged, so the track is complete first (choice 6). One task is one batch of 3–5 masters of one core island (2 where an island's rest is that small), in the core's order, as one PR pair. Bound chapters come from `docs/content-tagging-c0.md` and, for masters added after C0, from their own track variants.

**Procedure (every batch):**
- [ ] **Step 1: Neutral chapters.**
  - For each Java code block of an `example` or `idea` file, add a `php` variant in PT and EN, with its own file name, command and deps (pin names), its real output, and notes on the same teaching lines (ADR 035: `[[chapters.files.variants]]` with `track = "php"`, and an info string `php name=<file>`).
  - The PHP program teaches the same point, in modern PHP (Review Focus 6). It does not need the Java one's line count. PT and EN PHP copies have the same line count as each other.
  - A Java example about a JVM-only fact (GC tuning flags, thread pools) gets the PHP way of the same idea, not a port of the JVM API; where no PHP counterpart teaches the point, the block gets no variant and the existing notice shows.
  - Blocks in `sql`, `yaml`, `bash` and other non-track languages are shown to every track and get no variant. The core Linux island is language-neutral and gets no PHP batch.
  - A core example whose needs are not in the PHP pin table (for example a JWT or Kafka library) waits for a Dev pin PR, or uses PHP itself (`hash_hmac`, `sodium_*`, `random_bytes`) when that teaches the same point. The Tech Lead checks the batch's deps and files the pin PR before delegating the batch.
- [ ] **Step 2: Language-bound chapters.** Write a PHP chapter variant (ADR 035: `[[chapters.variants]]`, a `# Title {track=php}` heading): own title, summary, idea, examples, notes and slots, about the PHP way of doing the same thing. Examples:
  - money as `int` minor units and `BcMath\Number` (PHP 8.4, the `bcmath` extension) for exact decimal arithmetic with explicit scale and rounding; never `float`;
  - Eloquent's `with()` for the N+1 chapter, and plain PDO with `= ANY(?)`;
  - PHP's `int` is signed 64-bit and overflows to `float`, so the rolling-hash and bit chapters use a modulus that keeps values small, or `intdiv` and masks, with `>>` as an arithmetic shift;
  - `SplPriorityQueue`, `SplFixedArray`, `SplObjectStorage` and arrays for the collections chapters;
  - processes, FPM workers and Fibers next to Java threads for the concurrency chapters.

  Its questions are new ids tagged `php`.
- [ ] **Step 3: Quiz.**
  - Every question, trap and incident with Java code gets a same-id `php` variant (ADR 035), in PT and EN, with `name` set where the file name differs.
  - A question tagged `java` only because its code is SQL, YAML or shell, and which needs no Java to answer, may have been retagged `neutral` in C1–C6. If none has reached that batch, the retag is done here, listed in the PR with its reason, and the others reuse it.
- [ ] **Step 4:** Run `run-examples --track php --only core/<island>` (PT and EN), `check content`, `check-quiz` (per track, no baseline writes) and `pair`.
- [ ] **Step 5: Commits.** `feat(content): core <island> <NN–NN> in PHP` in each repository.

**Done when (every batch):**
- All three CIs are green (a core PR runs every examples job, because it touches `content/core/`), and the per-track gap and length checks for `php` pass with no baseline entry.
- QA Conteúdo plays one chapter of the batch on staging as a PHP account and as a Java account. The PHP account sees the PHP file names, code and questions. The Java account sees no change. Accounts on every other track with variants in that batch see no change either.
- QA Conteúdo reviews the `pair` sample.
- Not visual.
- If a batch's PR goes over about 30k words, the Tech Lead splits it before delegating.

| Task | Core island | Masters (NN) | Bound chapters to write in PHP | Notes |
|---|---|---|---|---|
| 42 | Networking | 01–04 | about 2 | first batch: the Tech Lead reviews it before the next starts; streams and `stream_socket_client` on loopback |
| 43 | Algorithms | 01–04 | about 7 (`algo-java`, `algo-binary-search`, `algo-memory`) | `algo-java` follows C1 open question 2; arrays as hash maps, `intdiv` midpoints |
| 44 | Algorithms | 05–08 | about 4 | `algo-recursion`: no tail calls, `zend.max_allowed_stack_size` (PHP 8.3); `algo-hash`: PHP's hash table and hash flooding |
| 45 | Algorithms | 09–12 | 0 | |
| 46 | Algorithms | 13–15 | about 4 (`algo-concurrent`) | processes and Fibers next to Java threads |
| 47 | Algorithms | 16–17 | about 6 (`algo-rolling-hash`, `algo-collections`) | small moduli (int overflows to float); SPL structures |
| 48 | Algorithms | 18–21 | 0 | |
| 49 | Algorithms | 22–25 | about 6 (`coding-bits`, `coding-practical-java`) | signed 64-bit ints, `>>`, `PHP_INT_SIZE` |
| 50 | Delivery | 01–05 | about 3 (`testing`, `containers-12-factor`) | PHPUnit; an FPM + web server image, env vars, OPcache settings |
| 51 | Delivery | 06–10 | about 1 (`unit-testing-principles`) | |
| 52 | Data | 01–05 | about 6 (`transactions-acid`, `orm-jpa-n1`, `migrations`) | PDO transactions; Eloquent `with()` |
| 53 | Data | 06–09 | about 1 | |
| 54 | HTTP & Security | 01–05 | about 1 (`session-token-jwt`) | PHP sessions; JWT with `hash_hmac` unless a pin is added |
| 55 | HTTP & Security | 06–09 | about 2 (`password-hashing`, `cors-csp`) | `password_hash`; a PSR-15 CORS/CSP middleware |
| 56 | HTTP & Security | 10–13 | about 1 | |
| 57 | Scale & Observability | 01–04 | about 2 | per-request caches vs shared caches under FPM |
| 58 | Scale & Observability | 05–07 | about 1 | PSR-3 structured logs |
| 59 | Architecture | 01–04 | 0 | |
| 60 | Architecture | 05–08 | about 1 (`real-time`) | a long-running PHP process with Revolt, or SSE; FPM cannot hold connections |
| 61 | Architecture | 09–13 | 0 | |
| 62 | Architecture | 14–18 | 0 | |
| 63 | Fintech | 01–04 | about 4 (`fin-money`) | `int` minor units and `BcMath\Number` |
| 64 | AI | 01–05 | 0 | |
| 65 | System Design | 01–04 | 0 | |
| 66 | System Design | 05–08 | 0 | |
| 67 | Career | 01–04 | 0 | |
| 68 | Career | 05–08 | about 2 (`project-service`, `project-platform`) | PSR-15 or Laravel services |
| 69 | Career | 09–11 | 0 | |
| 72 | Data | 10–12 | 0 | arrays keep insertion order; `ksort` before printing where the order matters |
| 73 | Architecture + Scale & Observability | architecture 19–20, scale-observability 08 | 0 | readonly classes behind one interface for the sealed type (PHP has no sealed classes); durable steps as closures; `number_format` for the printed numbers |

**Tasks 72–73** cover the core masters with Java code that no batch above lists, because the core grew after the table was written. They keep new numbers so that no existing task changes its number; they run after Task 69 and before the close (Task 71). None of these masters has a language-bound chapter on `main` on 2026-12-24, and their Java examples use only the JDK, so no batch is expected to need a pin PR.

**No variant needed:** `http-security` 11–13, `architecture` 12–13, `career` 10–12 and `linux` 01–08 have no Java code and no question tagged `java` on `main` on 2026-12-24, so they get no variant, even where a batch above includes them in its range.

The counts are estimates from the C0 tagging table and the masters on `main` on 2026-12-14 (the core grows with the curriculum-gaps batches). The Conteúdo bot confirms them at the start of each batch; a core master added after this plan gets its PHP variant in the batch of its island, or in one extra batch at the end if its island's batch has merged.

**Reference:** none (content only). The study note for these tasks points to ADR 035.

### Task 70: PHP highlighter in the client IDE (Dev; visual: QA Lambdaria + Designer)

**Gate:** C1 Task 68 (the Rust highlighter) is merged, so the tokenizer tables and their shape are settled once. It may run any time after that, in parallel with the content; nothing in C7 waits for it. Until it merges, PHP code shows as plain text, which is the current behavior for unknown languages.

**Files:** `crates/client/src/ui/ide/highlight.rs` and its tests (and the module comment that lists the colored languages).

**Behavior:**
- `"php"` maps to a PHP tokenizer: the keywords (`function`, `fn`, `class`, `enum`, `readonly`, `match`, `use`, `namespace`, `declare`, `static`, `final`, `new`, `clone`, `yield`, `throw`, ...), `true`, `false` and `null` as keywords (case-insensitive), `$variables` as `Var`, `#[Attributes]` as `Annot`, `//`, `#` and `/* */` comments (not `#[`), single-quoted strings, double-quoted strings with escapes, heredoc and nowdoc across lines, numbers with `_`, `0x`, `0o`, `0b`, and the `<?php` tag as a keyword. Class names after `new`, `class`, `extends`, `implements` and `::` are `Type`.
- It uses the existing token classes and colors (`Kind`), so no new color is introduced.
- The tokenizer is written as data (a keyword table and `Rules` flags), reusing the existing scanner where possible.

- [ ] **Step 1: Failing tests.**
  - `php_keywords_case_insensitive`;
  - `php_variables_are_vars`;
  - `php_attribute_is_annotation_not_comment`;
  - `php_hash_and_slash_comments`;
  - `php_heredoc_spans_lines`;
  - `php_numbers_with_prefixes_and_underscores`;
  - `unknown_lang_stays_plain`.
- [ ] **Step 2:** Implement, then measure `gzip -9` of the release `.wasm` and state the growth in the PR (ADR 037: ceiling 1,048,576 B).
- [ ] **Step 3: Commit.** `feat(client): PHP syntax highlighting in the IDE`

**Done when:**
- The tests pass, and the `.wasm` is within the ADR 037 ceiling, with its growth stated.
- QA Lambdaria and the Designer approve the same head. The Designer compares screenshots of one PHP example and one Java example on staging with the M3 IDE reference. If the diff fits the lean-review rule (about 50 lines, client only), QA is skipped and only the Designer reviews, and the PR says so.

**Rust Book:** ch. 6, 8, 13.

### Task 71: Close C7 (Conteúdo for the docs PR; QA Conteúdo runs the checklist)

**Gate:** every core batch (Tasks 42–69 and 72–73) is merged. A core master with Java code that joined the core since then and is in no batch gets one first.

**Files:**
- Create `docs/manual-tests/c7-php-track.md`, the checklist below, rerun by QA Conteúdo whenever PHP content changes.
- Update `content/README.md` (tree), `CHANGELOG.md`, `AGENTS.md` (if the layout table names tracks) and `docs/adr/README.md` (if the ADR 034 row text changed).
- Update `docs/superpowers/plans/2026-12-03-roadmap.md`: row 7 gains "C7 · PHP: done", lets the next track in the order take the freed slot, and links the manual test.

**Staging checklist (QA Conteúdo, on the recorded SHA):**
- `/health` shows `"content":"ok"` with the new version.
- The catalog shows the PHP tab with 8 islands in PT and in EN. Island 1 is open and islands 2–8 are locked for a new account.
- **A guest**, in PT and in EN:
  - plays a `php-fundamentals` chapter with a trap, an incident and every question type;
  - keeps it after a reload;
  - fights `php-loose-comparator` (generic figure).
- **An account on the PHP track:**
  - beats `php-loose-comparator`, and `php-types-and-objects` opens;
  - plays one chapter in `php-requests-and-concurrency` and one in `php-backend`, opened through the debug route or a seeded progress as the M3 checklist does;
  - opens a core master with a bound chapter (`fin-money`) and sees the PHP chapter variant, PHP file names and commands, and PHP questions;
  - gets a PHP variant in a spaced review;
  - sees PHP code colored in the IDE, if Task 70 is merged;
  - if M4 Task 17 is on staging: sails to `php/php-fundamentals` from the dock, sees the generic island in the PHP biome (the dark-green village), and the masters on their spots.
- **Accounts on every other track** see the same core chapters exactly as before C7.
- The `.wasm` size is within the ceiling (ADR 037); apart from Task 70, C7 changes no client code.
- The M3 checklist (core and Java) and the checklists of the closed tracks still pass.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances.
  - `stats --content content --quiz ../lambdaria-quiz` reports the PHP track (8 islands, 31 masters, 155 chapters or the reconciled number, 8 bosses) in PT and EN.
  - Every PHP `output` and every core `php` variant is matched.
- [ ] **Step 2:** QA Conteúdo runs the checklist and records the SHA.
- [ ] **Step 3: Commit.** `docs: close C7 (PHP track)`

**Done when:**
- All CIs are green on `main`.
- The checklist passes on the recorded SHA.
- `deploy-staging` for the merge commit is green.

---

## Order and parallel work

C7 is planned now and **active from 2026-12-14** with all the launch tracks (owner decision). Runners are built in the order C#, PHP, C/C++, Ruby, interleaved with the M4 tasks; skeletons follow the same order. **The skeleton (Task 2) goes after the C# skeleton; the islands start once the PHP runner (Task 1) is on `main`.** QA Lambdaria reviews Tasks 1 and 70; QA Conteúdo reviews every content pair of the active tracks, oldest first.

**The Dev's queue.** Runner tasks go ahead of the Dev's milestone work (the "runner before content" rule), one at a time:
1. the milestone task in progress, finished;
2. any runner task of a track opened before C7 (C6 C#, and the others in the owner's order);
3. **C7 Task 1** (PHP runner), after the C# runner, so the runner is on `main` before the masters start. Until island 1 merges, the job reports 0 examples; thanks to the path filter it costs nothing on PRs of other tracks;
4. back to the milestones;
5. C7 Task 70 (PHP highlighter) whenever C1 Task 68 has merged, between milestone tasks, after the other tracks' highlighter tasks already waiting.

| Step | Code front (Dev; QA Lambdaria) | C7 content front (Conteúdo; QA Conteúdo) | Other content fronts |
|---|---|---|---|
| 1 | Runners of the tracks before C7. | Waits for the runner. | The active tracks run. |
| 2 | C7 Task 1 (PHP runner), then its review. | Task 2 (skeleton) after the C# skeleton; no outputs, so it merges on its own. | Continue. |
| 3 | Task 1 merged; `deploy-staging` green. Dev back to the milestones. | As soon as Task 1 is on `main`: island 1 (Tasks 3–7, one PR pair), then islands 2–8 (Tasks 8–41), one PR pair per island, in order. | Continue. |
| 4 | Pin PRs only when a C7 batch needs a package (rare). Task 70 after C1 Task 68. | Tasks 42–69 and 72–73 (core variants), after Task 41. | Core variants of their own. |
| 5 | — | Task 71, after every core batch, with QA Conteúdo. | — |

**Rules:**
- **No PHP master starts before Task 1 is on `main`.** Before that, nothing would check its outputs.
- **An island merges as one PR pair, boss included.** The next island's PR opens only after the previous one is merged, so islands open in order on staging.
- **QA Conteúdo order:** one PR pair at a time, oldest first across the active tracks. When several tracks have a pair waiting, they take turns in track order, so no track starves.
- **Merge collisions.** The tracks' content PRs touch different folders, but all may touch `content/GLOSSARY.md`, `content/i18n.toml`, `content/README.md` and, in core batches, the same core masters. The second PR rebases after the first merges and reruns its checks; a core batch of one track never runs at the same time as another track's batch for the same core island.
- **A failed `deploy-staging` after a content merge comes first.** The author fixes it before anything else, and the Tech Lead tells the owner in the channel.
- **One open task per active track.** The board (`lambdaria_tasks`) has one row per task. C7 content rows: one per island (`[Conteúdo] C7 Tasks X–Y: island N <island-id>`), one per core batch (`[Conteúdo] C7 Task <n>: core <island> <NN–NN>`) and one each for Tasks 2 and 71. Code rows (`C7 Task 1: PHP runner`, `C7 Task 70: PHP highlighter`) have `owner = Dev`.

## Choices made where the spec is silent

Each choice is the simplest one and easy to undo. Each one is recorded in ADR 034's PHP section or in the content docs, where it applies.

1. **Every PHP master and boss id starts with `php-`.** No `php-` id exists yet, and the prefix avoids clashes with the plain names and with other tracks.
2. **8 islands with 31 masters, 5 chapters each (4 + extra), one per curriculum topic of spec 7.2, in its order.** Spec 7.2's own PHP islands (request lifecycle, Laravel) are covered inside islands 5 and 6, as "How the PHP topics map" explains. `php-errors` has 3 masters, as in C1–C5.
3. **Every PHP island id starts with `php-`** (`php-fundamentals`, `php-types-and-objects`, `php-arrays-and-generics`, `php-errors`, `php-requests-and-concurrency`, `php-backend`, `php-testing-and-tooling`, `php-runtime`). `check content` requires island ids equal to their folder name and unique across the whole tree. Island refs are `php/php-<name>`. The `topic` column keeps the plain core topic ids. The client's island palettes are keyed by the bare island id; no PHP island id matches an entry there, so each gets a fallback hue picked from its id.
4. **Each boss has 8 attacks and 4 phase 2 items**, as in C1–C5. One boss per island.
5. **Staging shows the PHP tab with empty islands while C7 runs**, as C1–C5 did. Staging is pre-launch and allowlisted.
6. **Core variants come after the track.** The track is the PHP player's main path, and core batches collide with the other tracks' core batches on the same files.
7. **PT code uses Portuguese identifiers in ASCII, with PHP's naming case** (`PascalCase` classes, `camelCase` methods and variables, `UPPER_SNAKE_CASE` constants), as PER Coding Style asks.
8. **Composer manages the packages; the release is pinned outside Composer.** `composer.json` and `composer.lock` pin every package; `php-version.toml` pins PHP, its extensions, the image digest and Composer itself. Composer's `platform` setting makes the lock resolve for the pinned release on any machine.
9. **Packages come from one pin table (`composer.json` with `extra.lambdaria-pins`) plus the committed `composer.lock`, and each example may use only its own pins' namespaces.** An example lists pin names only. Adding a package is a Dev PR.
10. **No printed timings, no memory numbers.** Performance examples print deterministic facts (tokens, OPcache flags, `gc_collect_cycles()` counts, query counts, arithmetic for pool sizes), as C1–C5 did. PHPUnit's time and memory line is normalized; profiler output is shown as `text`.
11. **The PHP runner is a dated section of ADR 034, not a new ADR.** ADR 034 already says the next tracks add a file under `run/`.
12. **Package operations are taught, not run.** `composer require`, `update`, `install` and `audit` commands and `composer.json` files are shown without outputs.
13. **The Atlas has no PHP material to convert.** The Atlas RPG (`~/Desktop/Projetos/Pessoal/Atlas`) has no PHP master or region. The PHP track writes new, original masters.
14. **Merge order: the quiz PR first, then the public PR**, as in C1–C5.
15. **Conteúdo merges its own PR pairs** after QA Conteúdo approves both heads; the Dev merges Tasks 1 and 70 after their reviewers approve.
16. **Lessons cite the PHP manual by page title, RFCs by title, PSRs by number, and package docs by page title**, without quotes and without version-bound links.
17. **"See it in" never points at a Lambdaria file as PHP.** Lambdaria has no PHP code. Where a Rust file of Lambdaria shows the same idea, the task names it as a comparison, by path (every `crates/` path named as a comparison exists on `main` as of 2026-12-24); otherwise the task says "no Lambdaria link".
18. **No island map work.** PHP islands use the generic island and arena of M4 Task 17, in the PHP biome (the dark-green village, spec 6.1). An own PHP island map would be a Designer and Dev task added later only if the owner asks.
19. **One file per example.** Test-mode examples keep the code under test in the same `*Test.php` file; multi-file layouts and full Laravel apps are shown, not run.
20. **Normalization is applied to both sides** (actual and recorded output) for paths, object handles, PHPUnit time and memory, and the memory-exhausted size, so a lesson can paste the real captured text.
21. **`php -l` on every PHP block, and PHPStan level 8 on every example outside island 1 not in analyse mode.** Untyped or inconsistent PHP is not modern PHP, and the checks run once per job in batch.
22. **The examples run with a committed `php.ini` (`-n -c`), not the image's defaults.** It makes warnings land on stderr with every level shown and fixes the time zone and float precision, so outputs do not depend on a reader's system `php.ini`; a lesson that teaches a setting shows it with `-d`.
23. **The runner's integration tests use the prefix `php_`**, checked against the existing test list in the PR.
24. **The highlighter is part of this plan (Task 70)**, as in C3 and C5. It is small, waits on C1 Task 68's tokenizer shape, and never blocks content.
25. **One island per PR (owner, 2026-12-13).** Tasks 3–41 keep one number per master and per boss as a checklist, but each island is one board row, one task and one PR pair, quiz first.
26. **Concurrency is taught as PHP really does it.** PHP web code is concurrent through processes (FPM), not threads; the island teaches the request lifecycle, processes, Fibers and races between requests, and does not teach the `parallel` extension (PECL, not in the image).

## Decisions

Decided by the Tech Lead on 2026-12-14, under the owner's delegation of tracks C2–C10. None of them adds spending.

1. **Backend: PSR-7/15 first, then Laravel through its standalone components.** Spec 7.2 names Laravel as the PHP framework, and it is the most used one. But a Laravel app cannot run as one file, so island 6 first teaches the HTTP layer every framework is built on (PSR-7 messages with `nyholm/psr7`, PSR-15 handlers and middleware, a small router), then PDO and security in plain PHP, then Laravel's container, Eloquent and validation as the standalone `illuminate/*` 13.x packages (MIT), with SQLite in memory. Routes, controllers, `artisan` and migrations are shown as files without outputs. No Symfony framework, no Slim, no Doctrine.
2. **Release: PHP 8.5, newest patch on the day Task 1 starts (8.5.13 on 2026-12-14, checked on php.net), installed from the official `php:8.5.13-cli-trixie` image pinned by digest.** PHP 8.6.0 came out on 2026-11-19, but on 2026-12-14 it has had no bugfix release yet and its tooling (PHPStan, PHPUnit, Laravel) is still catching up; 8.5 is a year into active support and has every feature the curriculum teaches (pipe operator, `clone()` with changes, `#[\NoDiscard]`, `array_first`/`array_last`, fatal-error backtraces, built-in OPcache, plus 8.4's property hooks, asymmetric visibility, `array_find` and `BcMath\Number`). Moving to 8.6 is one `chore(content):` PR under the version policy, once 8.6 has two bugfix releases and the pinned tools support it. The image is pinned by digest because `setup-php` cannot pin an exact patch; the job runs as a container job on a free standard runner.
3. **One Composer install for all examples, with a committed `composer.json` and `composer.lock`, and a pinned Composer (2.11.x, SHA-256 checked).** One install keeps the job short; the namespace check keeps `deps` honest without one install per example. Packages are pinned by the lock's commit references (Packagist's GitHub dists often carry no `shasum`, so the reference is the integrity guarantee; the ADR section says so).
4. **Testing: PHPUnit 13 and hand-written fakes, no Mockery, no Pest.** PHPUnit is the standard; its own stubs and mocks cover the lesson; hand-written fakes behind small interfaces are the lesson's point.
5. **Static analysis: PHPStan 2.x, not Psalm.** One analyser, at level 8 for the examples, also used to teach docblock generics.
6. **Licenses: only permissive.** Direct pins are BSD-3-Clause (PHPUnit) and MIT (PHPStan, nyholm/psr7, the PSR interfaces, Revolt, the `illuminate/*` packages); every transitive package in the lock is MIT, BSD, ISC or Apache-2.0; PHP is under the PHP License (BSD-style) and Composer under MIT. Nothing is shipped: the packages exist only to produce outputs in CI.
7. **Runtime island: deterministic facts only.** Tokens, OPcache flags, `gc_collect_cycles()` counts, query counts and pool-size arithmetic are printed; times and memory sizes never are; profiler output is shown as `text`. This keeps the "real outputs" rule without varies-list entries.
8. **Extensions: the official image's set plus `pdo_pgsql`, `pcntl`, `bcmath` and `intl`, all built from PHP's own source.** No PECL extension (Xdebug, APCu, Swoole, `parallel`): they are taught as ideas, so the image needs no third-party code.
9. **Concurrency island = the request lifecycle.** Spec 7.2's "request lifecycle" is where PHP's concurrency model lives (shared-nothing processes under FPM), so island 5 starts there and adds processes, Fibers with Revolt, and races between requests.
10. **The PHP highlighter (Task 70) is in C7 and waits for C1 Task 68**, so Rust settles the tokenizer table shape once and PHP reuses it. Its size cost is checked against the ADR 037 ceiling (1 MB gzip), which the owner already set.
11. **Cost: US$ 0.** The `php-examples` job runs on free standard runners of the public repository, downloads are free, and the CI path filter keeps it off other tracks' PRs.

---

**ADRs changed in C7:** 034 gains the section "PHP (C7 Task 1)". No new ADR.

**Owner actions:** none. No new accounts, secrets or spending. The `php-examples` job runs on free GitHub-hosted runners in the public repository; the PHP image, Composer and packages are free downloads; the PostgreSQL service in CI is free; and the Conteúdo bot uses the existing GitHub access to both repositories.
