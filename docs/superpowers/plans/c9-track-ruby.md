# C9 · Ruby Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot, visual references to the Designer bot and content tasks to the Conteúdo bot (the content author). The QA Lambdaria bot validates the code tasks (Tasks 0, 1 and 66). The **QA Conteúdo** bot validates every content task (Task 2 onward, except Task 66, including the close). Task 0 (Ruby in the game: the track, its map slot and its biome) and Task 66 (the Ruby highlighter in the IDE) are visual, so the Designer bot reviews those two.

> **Status:** approved by the Tech Lead 2026-12-14 (tracks C2–C10 delegated to the Tech Lead by the owner on 2026-12-13).

**Goal:** the Ruby track is playable on staging, in PT and EN. It has 8 islands (spec 7.2's minimum curriculum) with 31 masters and one boss per island. Every shown output comes from really running the code with a pinned Ruby release and pinned gems. The core masters with Java code also get their Ruby variants: code blocks, language-bound chapters and the quiz questions that show code. A player on the Ruby track sees Ruby everywhere it exists, with syntax colors in the IDE, and sails to a Ruby archipelago of red sandstone and hot springs.

**Architecture:**
- **The game does not know Ruby yet.** On `main` (checked 2026-12-14), `crates/shared/src/content.rs` and `crates/shared/src/account.rs` list `Swift` but not `Ruby`; `crates/content/src/lesson.rs` (`track_for_lang`) maps `swift` and not `ruby`; the client's locales, dock swatches (`crates/client/src/ui/dock.rs`), world-map tints and biomes (`crates/client/src/render/worldmap.rs`) and baked outlines (`crates/client/src/render/worldmap_outlines.rs`) have a Swift archipelago and no Ruby one. Swift left the launch on 2026-12-14 (after v1). **Task 0** (Dev, visual) adds `Track::Ruby` in the place Swift held: same index in `Track::ALL`, so every baked table keyed by that order keeps its shape, and Ruby takes the archipelago slot Swift's departure freed.
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` gains a runner behind the ADR 034 `Runner` trait: `crates/content/src/run/ruby.rs`. It runs the Ruby release pinned by a committed `.ruby-version`, with pinned gems whose checksums are in the committed `Gemfile.lock` (Task 1). The Java, Rust, Kotlin, Python, JS/TS, Go and shell runners do not change.
  - **Nothing else in the format changes.** The track variants of core files, chapters, questions, traps and incidents already exist (ADR 035, C1 Tasks 3 and 4) and accept any language track, so `track = "ruby"` works once Task 0 adds the variant. C9 has no equivalent of C1 Tasks 3 and 4.
- **`server`:** one small migration in Task 0 (accounts that picked `swift` get no track, so the first-login choice asks again). Nothing else: the study session, reviews and boss draws already pick the variant for the player's track (ADR 035).
- **`client`:** two visual changes. Task 0 (Ruby's name, map slot, tint, biome and dock swatch, after the Designer's reference is approved) and Task 66 (a Ruby tokenizer in `crates/client/src/ui/ide/highlight.rs`). Ruby code is readable without Task 66, so it never blocks content.
- **`content/ruby/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/ruby/` plus `bosses/ruby-*` (private):** the track, in the same format as `content/rust/`, `content/java/` and `content/go/`.
- **No new service and no cost.** The Ruby examples run in a new job, `ruby-examples`, of the existing `content` workflow, in the public repository, where GitHub-hosted standard runners are free. The ActiveRecord and `pg` examples use the same free PostgreSQL service container as `rust-examples`. No example needs Redis.

**Note on `tools/`.** The project rule for new tracks says the runner goes "in `tools/`". On `main`, every runner lives in `crates/content/src/run/` (`java.rs`, `rust.rs`, `kotlin.rs`, `python.rs`, `js_ts.rs`, `go.rs`, `shell.rs`, ADR 034), and `tools/` holds only the Atlas export, the glossary script, a dev chat bot and the world-map bake. ADR 034 says "the next tracks add a file under `run/` and one line in `runners()`". Task 1 follows ADR 034 and the real code: the Ruby runner is `crates/content/src/run/ruby.rs` plus one line in `run::runners()`. The same note is in the C2–C5 plans.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 6.1 (Ruby: red sandstone and hot springs; no official logos or mascots, so no red gem as an emblem);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, prerequisites from another track, guests on the first island);
- 7.1 (code variants per track, neutral and language-bound chapters, tags, real outputs);
- 7.2 (Ruby row: "new (owner 2026-12-13)", own islands "blocks and iterators, mixins, metaprogramming, Rails"; minimum curriculum; at least one boss);
- 7.3 (two repositories, CI rules, length limits, translation, the content pipeline writes the content, answers never reach the client);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three; ADR 024, the top-down look, for Task 0's biome);
- 12.4 and ADR 037 (the client `.wasm` ceiling, for Tasks 0 and 66);
- 12.5 (the budget: US$ 5–10 a month);
- 13 (C1–C10 order).

The spec still lists Swift among the launch tracks (sections 2, 6.1, 7.2 and 13). Swift moved to after v1 on 2026-12-14; the spec edit is the Tech Lead's separate docs PR, not part of this plan, and nothing here depends on it.

ADRs 003, 004, 013, 014, 015, 017, 024, 029, 031, 033, 034, 035, 037 and 040.

**Roadmap:** row 7 of `docs/superpowers/plans/2026-12-03-roadmap.md` ("C1…C10 · One track per plan"). This is the C9 plan named `c9-track-ruby.md`. How the Dev commits it and updates row 7 is in "Committing this plan" below.

**Owner decisions this plan applies:**
- **From C1 (2026-12-07), unchanged:**
  - content tasks go to the Conteúdo bot, and code and tooling tasks go to the Dev;
  - each content PR is paired with its `lambdaria-quiz` PR;
  - PT and EN are written together, in the same PR;
  - every output shown comes from really running the code;
  - the content is original: nothing copied from books, courses, the Ruby documentation or the Rails Guides text;
  - bosses use the generic figure (M3, open question 6), so no Designer work for bosses.
- **From 2026-12-13:**
  - **Ruby joins the launch** as a track (owner, 2026-12-13), with its own archipelago (spec 6.1: red sandstone and hot springs).
  - **One island per PR.** A track's masters and boss of one island ship as one task and one PR pair (quiz first); core variants stay in batches of 3–5 masters.
  - **Content tracks run in parallel.** Five tracks are active (C1 Rust, C2 Kotlin, C3 Python, C4 JS/TS, C5 Go). When one closes, the next in the order takes its place. Another parallel track beyond five is the owner's decision.
  - **Runner before content.** A new track starts with the Dev task that adds its runner (Task 1 here), with its own CI job. The track's skeleton (Task 2) may go first; masters only after the runner is on `main`.
  - **QA Conteúdo validates every content PR** (both halves of each pair). QA Lambdaria keeps validating code (Tasks 0, 1 and 66 here).
  - **Tracks C2–C10 are the Tech Lead's to decide.** Curriculum, versions, tools and runner choices in this plan are final; no owner review is pending. New spending, another parallel track, and anything in C1 stay with the owner.
- **From 2026-12-14:**
  - **Swift leaves the launch** (after v1). Launch tracks are 10: Java, Kotlin, Python, JS/TS, Go, Rust, Ruby, C#, C/C++, PHP. New track numbering: C6 C#, C7 PHP, C8 C/C++, **C9 Ruby**.
- **Autonomy (2026-12-03), unchanged:** the author bot merges after the right QA approves the current heads and CI is green.
- **Lean review (2026-12-07), unchanged:** a small client-only fix may merge on green CI without QA; it still goes to the Designer if it changes the look (applies to Task 66 only if it fits; Task 0 touches `crates/shared` and a migration, so it never fits).
- **Visual work starts with the Designer:** a new look (here, the Ruby biome) gets a Designer reference that the owner approves before the Dev draws it (Task 0, Step A).

## Committing this plan

The Tech Lead does not commit. The Dev commits this file in a **docs-only PR** (no code, no content), as with the C2–C5 plans:
- [ ] Copy this file to `docs/superpowers/plans/c9-track-ruby.md`, unchanged except for relative links.
- [ ] In `docs/superpowers/plans/2026-12-03-roadmap.md`, row 7:
  - the "Plan" column gains `C9: [`c9-track-ruby.md`](c9-track-ruby.md)` after the last C-plan link on `main` (the C6–C8 plans may merge in any order; the second PR to merge rebases and keeps every link);
  - the "Status" column gains "C9 Ruby: approved by the Tech Lead on 2026-12-14; all 10 launch tracks active from 2026-12-14 by owner decision; Task 0 and the runner go first; islands once the Ruby runner is on `main`". The row's order text reads "Rust, Kotlin, Python, JS/TS, Go, C#, PHP, C/C++, Ruby (C6 C#, C7 PHP, C8 C/C++, C9 Ruby; Swift after v1, 2026-12-14)", unless another docs PR already wrote it, in which case this PR only adds the link and the status;
  - nothing else in the row or the roadmap changes.
- [ ] Commit: `docs(plans): the C9 Ruby track plan`, with the project trailer. The PR touches no content and no code, so the CI path filter runs no examples job for it.

## Global Constraints

- **Carried over from M0–M4, C0 and C1–C5:**
  - English in the repository, except translations (`pt.md`, `pt.toml`, the PT island and track files, the PT locale);
  - teaching comments `// Book ch. N (topic): ...` in the Rust code of `crates/` (Tasks 0, 1 and 66 are Rust code: the Rust Book applies there, not the Ruby docs);
  - no hardcoded visible text;
  - no secrets or personal data;
  - the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` on every commit, in both repositories;
  - no AI attribution in PR titles, bodies or comments, and no "Generated with…" lines or session links.
- **Licenses (spec 12.6):** lessons in `content/ruby/` are CC BY-SA 4.0 (the existing `content/LICENSE`). Code in `crates/` is MIT OR Apache-2.0. Gems in the Ruby pin table are examples-only tools, never Lambdaria dependencies and never shipped (decision 6). Every gem in `Gemfile.lock` must carry a permissive license: MIT, BSD, ISC, Apache-2.0, or the Ruby license (which is dual with BSD-2-Clause or GPL-2.0, and is taken under its permissive terms). Anything copyleft-only (LGPL, GPL, AGPL) is rejected; that is why Sidekiq (LGPL-3.0) is taught as an idea and never pinned (decision 5).
- **Further reading.** A lesson may end with a "Further reading" line (PT: "Para ir além"): title, author and an optional chapter. It is a reading suggestion only. No lesson, plan, commit, PR or comment says that a lesson is taken from, based on, adapted from or summarized from a book; the lessons are original.
- **The split between the repositories is absolute (ADR 004, spec 7.3).**
  - No question, option, answer, bug line, `why`, hint, trap code, incident log or boss attack goes into `content/`, into the client, or into this plan.
  - This plan names traps and incidents by **topic only**.
  - Test fixtures stay synthetic.
- **Done means, for the code tasks (Tasks 0, 1 and 66):**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` and `ci` pass;
  - `content.yml` passes with every job green (every existing examples job, and `ruby-examples` from Task 1 on);
  - every PR states the `.wasm` size (ADR 037). Task 1 changes no client code, so the size is unchanged; Tasks 0 and 66 state their growth.
- **Done means, for content tasks:**
  - `ci` passes (`lambdaria-content check content`);
  - `content.yml` passes (real outputs, PT and EN). With the CI path filter, a PR that only touches `content/ruby/` runs `content check`, `check-quiz` and `ruby-examples` only; a core batch runs every examples job, which is correct, because core files carry every track's variants;
  - the quiz `check` passes (cross references, full lengths, gaps), run against the public branch.
- **No baseline growth.** New content adds no entry to `checks/gaps-baseline.toml` or `checks/length-baseline.toml`, for Ruby or any other track. A finding is fixed in the text, by teaching the term or declaring a prerequisite (ADR 017).
- **Atlas sizes.** A chapter is at most 550 words and the extra at most 800, lesson and questions counted together. A note is at most 30 words. Every limit holds in PT and in EN.
- **Code in lessons:**
  - **The Ruby release pinned in Task 1** (Ruby 4.0, exact patch in `.ruby-version`), and only gems from Task 1's pin table plus the default gems that ship with that release (`json`, `set` is core, `securerandom`, `logger`, `digest`, `openssl`, ...). A gem that Ruby 4.0 moved to the bundled-gem set (`bigdecimal`, `minitest`, `csv`, `base64`, `drb`, ...) counts as a pin and must be declared.
  - **Each language has its own copy** (C0 decision 1).
    - PT code uses Portuguese identifiers, strings, symbols and comments, in ASCII (no accents). Ruby allows Unicode identifiers, but ASCII keeps file names, error messages and greps portable.
    - **Ruby's naming rules stay in PT:** `snake_case` for methods, variables and symbols (`calcular_total`, `:pendente`), `CamelCase` for classes and modules (`class Pedido`, `module Cobranca`), `SCREAMING_SNAKE_CASE` for other constants. Predicate methods end in `?` and dangerous ones in `!` in both languages (`pago?`, `cancelar!`).
    - **Rails names in PT** follow the English inflector: a PT model's table name must be the inflector's plural (`Pedido` → `pedidos`, `Cliente` → `clientes`). A PT model whose plural the inflector gets wrong (`Papel`, `Mes`) either sets `self.table_name` with a note that says why, or uses another word. Rails' own names (`has_many`, `belongs_to`, `params`, `render`) stay as they are.
    - EN code uses English ones.
    - Both copies have the same line count, line for line.
    - Each output is produced by running its own copy.
  - **File names.** `snake_case.rb`, lowercase, ASCII. Minitest files end in `_test.rb` and RSpec files in `_spec.rb`, in both languages (`preco_test.rb`, `price_spec.rb`). PT and EN names differ like the Rust stems do.
  - **One file per example.** A runnable example is one file: a script for run mode, or one `_test.rb` / `_spec.rb` file that holds both the code under test and its tests (Ruby allows it). A Rails example is one file too: the single-file app (`require "rails"`, `require "action_controller/railtie"`, an `Application` class, `routes.draw`, a controller), exercised in-process with `Rack::Test`. Multi-file layouts (`app/`, `config/`, `lib/`, a gem's `.gemspec`) are shown as a `text` tree and code blocks without an `output`.
  - **RuboCop-clean.** From island 2 on, every run and test example passes RuboCop with the committed configuration of Task 1 (`.rubocop.yml`: the Ruby 4.0 target, new cops enabled, a short list of cops disabled for teaching reasons, each with a comment). The runner checks it (choice 21), except examples whose point is a RuboCop finding, which use lint mode on purpose.
  - **Deterministic programs only:**
    - `Hash` and `Set` keep insertion order, so iterating them is stable; that is fine. Anything built from a non-ordered source (`Dir.children`, `ObjectSpace.each_object`, a thread's finish order) is sorted before it feeds output;
    - no thread interleaving in the output: `join` (or `value`) every thread first, then print in a fixed order; a `Queue` consumer prints only after the producer has finished, or collects and sorts;
    - a wall-clock timeout in an example has a margin of at least 20 times, so its outcome never depends on machine speed. Tests prefer an injected clock;
    - no `Time.now` or `Process.clock_gettime` in output, no measured durations, no printed `object_id`, no `inspect` of an object whose address matters (the address is normalized, choice 20, but the lesson never relies on it), no `rand` or `Array#shuffle` without a seeded `Random.new(42)`, no `Etc.nprocessors`;
    - no network beyond loopback (`Rack::Test`, an in-process `Async` server) and the local PostgreSQL service;
    - no files outside the run's working directory (`Dir.mktmpdir` with a block, never printed).
  - An output that truly cannot be the same on every machine goes into `crates/content/data/run-examples-varies.toml` with `track = "ruby"` and its reason, as ADR 017 allows. QA Conteúdo rejects any other entry.
  - **Servers are exercised in-process.** Rack and Rails examples call the app through `Rack::Test` (or `Rack::MockRequest`) and end on their own. `puma config.ru`, `rails server` and `bin/rails` commands are shown as `bash` blocks without an output.
  - **Programs that fail on purpose are shown on purpose.** A syntax error, an uncaught exception with its backtrace and `error_highlight` underline, a RuboCop offense, a failing test or a Ractor isolation error is the real output of the pinned release (Task 1's modes).
  - **Bundler and gem operations are never run by examples.** `bundle install`, `bundle add`, `bundle update`, `gem install`, `bundle exec rake` and `rails new` are shown as `bash` blocks without an output, and `Gemfile`, `Gemfile.lock` and `.gemspec` files as `ruby` or `text` blocks without an output. What they do is taught in the idea file, as C3 does for uv and C5 for `go get`.
- **Ids.**
  - Master, technique, island and boss ids are English kebab-case and unique across the whole tree (both repositories). `check content` requires an island id equal to its folder name and unique across all tracks (`docs/content-format.md`).
  - **The track id is `ruby`.** Task 0 makes `Track::Ruby` serialize as `"ruby"` in both enums; `content/` and `content/i18n.toml` have no Ruby track yet (checked 2026-12-14).
  - **Every Ruby island id starts with `ruby-`** (`ruby-fundamentals`, `ruby-errors`, ...), because plain ids such as `fundamentals`, `errors`, `concurrency` and `backend` are already Rust island ids. Island refs are `ruby/ruby-<name>` (choice 3).
  - **Every Ruby master and boss id starts with `ruby-`.**
  - **Taken plain names** a Ruby master must not use: `testing`, `advanced-testing`, `concurrency`, `exceptions`, `collections-and-generics`, `lambdas-and-streams`, `object-orientation`, `types-and-memory`, `algo-collections`, `algo-concurrent`, `algo-recursion`, `algo-hash`, `migrations` and `real-time`.
  - **No taken `ruby-` id.** Nothing in `content/`, `lambdaria-quiz/` (masters, islands, bosses) or `crates/` uses a `ruby-` id on `main` today (checked 2026-12-14). The C2–C8 plans use the `kotlin-`, `python-`, `js-`/`ts-`, `go-`, `csharp-`, `php-` and `cpp-`/`c-` prefixes, so no planned id clashes either.
  - **Taken technique ids** close to Ruby topics: `lru-cache`, `bounded-cache`, `bounded-queue`, `injectable-clock`, `try-with-resources`, `cancel-on-timeout`, `lazy-stream`, `blocking-retry`, `dynamic-dispatch`, `newtype-for-look-alike-values`, `field-with-default`, `match-without-catch-all` and `idempotency-key`, plus the ones planned in C2–C8. Ruby technique ids are chosen in each master's checklist item; `check content` rejects a duplicate, and the author picks a distinct id (technique ids do not need the prefix).
  - Ids are never renamed once merged (ADR 029).
- **Tags.** Every question of a Ruby track master is tagged `ruby` and has `lang = "ruby"` when it shows Ruby code.
- **Two repositories per content task.**
  - One PR in each, linked in both bodies.
  - **QA Conteúdo** validates both halves. Its verdict names both head SHAs.
  - **Merge order:** the **quiz PR first**, then the public PR right away, after QA Conteúdo approves both current heads and every CI is green.
    - Every public merge deploys to staging and imports `content/` together with quiz `main` (`docs/deploy.md`, "The import step").
    - A public half merged before its quiz half fails that import, and the deploy stops.
  - While the public PR is open, the quiz PR's CI runs through `workflow_dispatch` with `lambdaria_ref` set to the public branch.
  - After both merges, re-run the quiz `check` on `main`.
  - The Tech Lead checks `deploy-staging` for the public merge commit.
- **Merges** follow the owner's autonomy rule.
  - The Dev merges Tasks 0, 1 and 66 after QA Lambdaria (and, for Tasks 0 and 66, the Designer) approve the current head.
  - Conteúdo merges each content pair after QA Conteúdo approves both current heads.
  - A merged SHA must equal the approved head; a push after the approval needs a new verdict.
- **Dependencies (spec 16).**
  - Each new dependency of a crate in `crates/` is justified in its PR. Tasks 0 and 1 need none beyond what the crates have, unless the Dev justifies one.
  - The gems in Task 1's pin table are not dependencies of Lambdaria. They exist only for the lesson examples, like the Rust examples' crates.
- **The Ruby and Rails docs are cited, not copied.** Lessons cite pages as "see the Ruby docs, \"<page title>\"" (PT: "veja a documentação do Ruby, \"<título>\""), by page title on docs.ruby-lang.org, without quotes from the page and without version-bound links. The Rails Guides are cited by guide title ("the Rails Guides, \"Active Record Query Interface\""), gems by their own documentation ("the RSpec docs, `rspec-expectations`"), and Ruby's NEWS by release ("Ruby 4.0 NEWS, \"Set\"").

## Review Focus

1. **Answer leakage.** `check content` rejects assessment keys. QA Conteúdo greps every content PR's public diff for the quiz PR's `why` and `hint` strings. Nothing assessing appears in `content/`.
2. **Real outputs.** Every `output` block in `content/ruby/**`, and every `ruby` block of the core, is matched by `run-examples` on the pinned release. QA Conteúdo reruns one master locally from a clean checkout. Backtraces are kept short: an example raises close to the top level, so the backtrace shows two or three frames.
3. **Fairness.**
   - The gap checks pass with no new baseline entry, in the `ruby` pass of `check-quiz` too (ADR 035 runs it once per track).
   - Every boss's right techniques are taught by its required masters (`check-quiz`).
   - Prerequisites from the core are declared where a chapter builds on them.
4. **PT/EN parity.** Same chapters, files, slots, line counts, note lines, question ids, option counts and answers. QA Conteúdo reviews the 10-question `pair` sample of each PR for meaning and difficulty.
5. **Originality.**
   - QA Conteúdo spot-checks 3 paragraphs per master with a web search for exact phrases, and rejects any copied passage.
   - Code examples are written for the lesson, not copied from ruby-lang.org, the Rails Guides, the RSpec docs or gem READMEs.
   - The Atlas has no Ruby material to convert (choice 13).
   - No text names a book as a source; a book appears only on a lesson's "Further reading" line.
6. **Not a transliteration.** A Ruby example or variant is idiomatic Ruby (blocks and `Enumerable` instead of index loops, duck typing instead of type checks, small objects and modules, `Data` for value objects, keyword arguments, `raise` for exceptional paths, the block form for resources, guard clauses), not Java with Ruby syntax: no getter/setter methods where `attr_reader` fits, no `IFoo` modules declared for a single class, no `for` loops, no `is_a?` ladders where polymorphism or pattern matching fits, no `rescue Exception`. QA Conteúdo rejects a Ruby block that a reviewer could turn back into the Java original line by line, unless the lesson's point is the comparison itself.
7. **Linted where it teaches.** From island 2 on, examples pass RuboCop with the committed configuration (the runner checks it, choice 21), except the examples whose point is a RuboCop offense, which use lint mode on purpose.
8. **Metaprogramming with restraint.** Island 2 teaches `define_method`, `method_missing` and friends together with their costs; every metaprogramming example shows the plain-Ruby version it replaces, and `method_missing` always comes with `respond_to_missing?`. QA Conteúdo rejects an example that uses metaprogramming where a plain method would teach the point.
9. **Track variants of the core.**
   - A Java, Rust, Kotlin, Python, JS/TS or Go player (and any later track) sees exactly what they saw before.
   - A Ruby player sees the Ruby variant where it exists, and the original with the existing notice where it does not.
   - Progress, review and question ids are unchanged.

## Curriculum

Eight islands, one per topic of spec 7.2's minimum curriculum, in its order. Spec 7.2's own Ruby islands ("blocks and iterators, mixins, metaprogramming, Rails") are all covered: mixins and metaprogramming in island 2, blocks and iterators in island 3, Rails in island 6.
- Each master has 5 chapters: 4 required plus 1 extra. A master may have 4 (3 + extra) when the topic is small.
- Each master teaches 3 techniques. The table under each boss lists their **names**; the ids are chosen in the master's task.
- `topic` in each master's `meta.toml` is the island's curriculum topic (the plain core topic ids, unchanged).

| Order | Island id | EN name | PT name | `topic` | Masters | Boss |
|---|---|---|---|---|---|---|
| 1 | `ruby-fundamentals` | Fundamentals: Everything Is an Object | Fundamentos: Tudo É Objeto | `fundamentals` | 4 | `ruby-silent-nil` |
| 2 | `ruby-object-model` | Classes, Mixins & Metaprogramming | Classes, Mixins e Metaprogramação | `types-memory` | 4 | `ruby-monkey-patcher` |
| 3 | `ruby-blocks-and-collections` | Blocks, Collections & Enumerable | Blocos, Coleções e Enumerable | `collections-generics` | 4 | `ruby-shared-default` |
| 4 | `ruby-errors` | Exceptions, Ensure & Retries | Exceções, Ensure e Retentativas | `errors` | 3 | `ruby-swallowed-exception` |
| 5 | `ruby-concurrency` | Threads, the GVL, Fibers & Ractors | Threads, GVL, Fibers e Ractors | `concurrency` | 4 | `ruby-gvl-believer` |
| 6 | `ruby-backend` | Backend: Rack, Rails & Active Record | Backend: Rack, Rails e Active Record | `backend` | 4 | `ruby-query-hydra` |
| 7 | `ruby-testing-and-tooling` | Gems, Testing & RuboCop | Gems, Testes e RuboCop | `testing-tooling` | 4 | `ruby-flaky-spec` |
| 8 | `ruby-runtime` | Runtime, GC, YJIT & Puma | Runtime, GC, YJIT e Puma | `runtime-performance` | 4 | `ruby-bloated-worker` |

**How the Ruby topics map onto the 8 islands.**
- **"Types and memory model"** is, for Ruby, the object model: every value is an object, a variable holds a reference, and classes and modules are objects too. So island 2 teaches classes, **mixins** (spec 7.2) and the method lookup chain, then **metaprogramming** (spec 7.2) as the object model used at run time, and ends with mutability, frozen objects and strings in memory.
- **Blocks and iterators** (spec 7.2) are Ruby's collections lesson: there are no generics, and the collection API is `Enumerable` plus blocks. Island 3 starts with `Array`, `Hash` and `Set`, then blocks, procs and lambdas, `Enumerable`, and external and lazy enumerators.
- **Pattern matching** (`case`/`in`) is a control-flow tool, so it closes island 1 and comes back on `Data` and hashes in islands 2 and 3.
- **Errors** get 3 masters, as in C1–C5, and come before concurrency, so retries and `ensure` are known before threads and jobs.
- **Concurrency** covers what Ruby really has: threads under the GVL (I/O overlaps, Ruby code does not), fibers and the fiber scheduler (the `async` gem), Ractors (with Ruby 4.0's `Ractor::Port`), and background jobs, where most Ruby services do their parallel work.
- **Rails** (spec 7.2) fills island 6 together with Rack, which every Ruby web framework sits on, and Active Record with the N+1 problem.
- **Tooling and testing** become island 7 (gems, Bundler and lockfile checksums, Minitest, RSpec, RuboCop, RBS as an idea); **runtime and performance** become island 8 (YARV bytecode, YJIT and ZJIT, the GC, allocation counting, Puma workers and threads in production).

The PT names are proposals. Conteúdo adds them to `content/GLOSSARY.md` in Task 2 and may refine them there.

### 1 · `ruby-fundamentals` (always open; guests can play it)

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `ruby-first-program` | From `ruby hello.rb` to a running script | `puts`, `p` and `pp`, string interpolation, `irb` (shown), `warn` and `$stderr`, exit codes (`exit 1`, `abort`), reading an uncaught exception with `error_highlight`, the `# frozen_string_literal: true` magic comment as a first look. |
| 02 | `ruby-objects-and-values` | Everything is an object | Calling methods on literals, `nil` and `true` as objects, truthiness (only `nil` and `false` are falsy), `Integer` without overflow, `Float` and `0.1 + 0.2`, `Rational`, symbols vs strings, `==` vs `equal?` vs `eql?`, safe navigation `&.`. |
| 03 | `ruby-methods-and-arguments` | Methods and arguments | `def`, implicit return, default, keyword and required keyword arguments, `*args` and `**opts`, `...` forwarding, `*nil` in Ruby 4.0, `?` and `!` conventions, `ArgumentError` messages with code snippets (Ruby 4.0), `return` early. |
| 04 | `ruby-control-flow-and-pattern-matching` | Control flow and pattern matching | `if`/`unless` and modifiers, `case`/`when` with `===`, ranges, `while`/`loop`/`next`/`break`, `case`/`in` with array, hash and find patterns, the pin `^`, guards, `=>` and `in` as one-liners, `NoMatchingPatternError`, leading `&&`/`||` lines (Ruby 4.0). |

**Boss `ruby-silent-nil`, "The Silent Nil".** Techniques in play:
- Read the backtrace from the top line;
- Errors go to `$stderr`, with a non-zero exit code;
- `p` for debugging, `puts` for users;
- Only `nil` and `false` are falsy;
- `&.` only where `nil` is a valid answer;
- `Rational` or integers for exact amounts;
- Keyword arguments for options;
- Required keywords instead of positional flags;
- Guard clauses keep the happy path left;
- `case`/`in` instead of nested `if` on a hash;
- Pin a variable with `^` in a pattern;
- `fetch` over `[]` when a key must exist.

### 2 · `ruby-object-model`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `ruby-classes-and-objects` | Classes and objects | `class`, `initialize`, instance variables, `attr_reader`/`attr_writer`, `private` and `protected`, class methods and `self`, `to_s` vs `inspect`, equality (`==`, `eql?`, `hash`), `Struct` and `Data.define` for value objects, duck typing and `respond_to?`. |
| 02 | `ruby-modules-and-mixins` | Modules and mixins | Modules as namespaces and as mixins, `include`, `prepend`, `extend`, `ancestors` and method lookup, `super` through modules, `Comparable` and `Enumerable` as mixins you earn by one method, `module_function`, refinements as a scoped alternative to patching. |
| 03 | `ruby-metaprogramming` | Metaprogramming | `send` vs `public_send`, `define_method`, `method_missing` with `respond_to_missing?`, `instance_variable_get`, singleton classes and `class << self`, hooks (`included`, `inherited`), `Class.new`, a tiny DSL like `has_many`, monkey patching and why it hurts, `Ruby::Box` (Ruby 4.0, experimental) as an idea. |
| 04 | `ruby-mutability-and-frozen-objects` | References, mutability and frozen objects | Variables hold references, `<<` vs `+=`, `dup` vs `clone`, shallow copies, `freeze` and `frozen?`, frozen string literals and chilled strings, encodings (`length` vs `bytesize`, UTF-8, `force_encoding`), symbols as immutable names, immediates (`Integer`, `Symbol`, `nil`), deep freezing with `Ractor.make_shareable`. |

**Boss `ruby-monkey-patcher`, "The Monkey Patcher".** Techniques in play:
- `attr_reader` instead of hand-written getters;
- `private` for helpers;
- `Data` for value objects;
- Define `eql?` and `hash` with `==`;
- `include` a module for shared behavior;
- `prepend` to wrap a method;
- Refinements instead of global patches;
- `public_send` instead of `send`;
- `respond_to_missing?` with every `method_missing`;
- Prefer a plain method over metaprogramming;
- `dup` before changing an argument;
- `freeze` constants.

### 3 · `ruby-blocks-and-collections`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `ruby-arrays-hashes-and-sets` | Arrays, hashes and sets | Array literals and `%w`, slicing, `push`/`pop`/`shift`, `Hash` with insertion order, default values (`Hash.new(0)`, the block form vs a shared default object), `fetch` and `dig`, symbol vs string keys, `Set` (a core class since Ruby 4.0, with its new `inspect`), `freeze` on collections. |
| 02 | `ruby-blocks-procs-and-lambdas` | Blocks, procs and lambdas | `yield` and `block_given?`, `&block`, `Proc` vs `lambda` (arity and `return`), closures capturing local variables, `it` and numbered parameters, `&:symbol`, `method(:name)`, the block form for resources as a first look (`File.open` with a block). |
| 03 | `ruby-enumerable` | Enumerable | `each`, `map`, `select`/`reject`, `filter_map`, `reduce` and `sum`, `group_by`, `tally`, `partition`, `each_with_object`, `min_by`/`sort_by`, `each_slice`, `zip`, `flat_map`, and `include Enumerable` with one `each` on a custom collection. |
| 04 | `ruby-enumerators-and-lazy` | Enumerators and lazy sequences | External iteration with `Enumerator` and `next`, `to_enum`/`enum_for` with a size, `Enumerator.produce`, `Enumerator::Lazy` for big or endless sequences, `with_index`, `each_entry`, `StopIteration`, chaining without intermediate arrays. |

**Boss `ruby-shared-default`, "The Shared Default".** Techniques in play:
- A block for a mutable hash default;
- `fetch` with a default or a block;
- `dig` for nested data;
- `Set` for membership tests;
- `yield` instead of returning an array to loop over;
- A lambda when `return` must stay local;
- `&:method` for one-call blocks;
- `each_with_object` instead of mutating in `map`;
- `tally` and `group_by` instead of manual counters;
- `include Enumerable` with one `each`;
- `lazy` for large or endless sequences;
- Return an enumerator when no block is given.

### 4 · `ruby-errors`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `ruby-exceptions` | Raising and rescuing | `raise`, `rescue` with classes, `rescue => e`, `else` and `ensure`, method-level `rescue`, the hierarchy (`StandardError` vs `Exception`), what a bare `rescue` catches, `retry`, `full_message`, `NoMethodError` on `nil` and how to read it. |
| 02 | `ruby-custom-errors-and-retries` | Custom errors, causes and retries | A library's own error hierarchy, `cause` set by `raise` inside `rescue`, `detailed_message`, retries with a limit and backoff, `catch`/`throw` for control flow, exceptions vs result values (`Data` results), why `Timeout.timeout` is dangerous. |
| 03 | `ruby-ensure-and-resources` | Ensure, resources and exits | The block form that closes for you, writing your own `with_` method with `ensure`, `ensure` and `return` order, `at_exit`, `exit` vs `exit!` vs `abort`, `SystemExit` and `Interrupt`, `Signal.trap` as a first look, `Logger` with context. |

**Boss `ruby-swallowed-exception`, "The Swallowed Exception".** Techniques in play:
- Rescue the narrowest class;
- Never `rescue Exception`;
- Rescue once, where you can act;
- Keep the `cause` when re-raising;
- A base error class per library;
- `retry` with a limit and a backoff;
- `ensure` for cleanup;
- The block form for resources;
- No `Timeout.timeout` around I/O;
- Log with context, then re-raise.

### 5 · `ruby-concurrency`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `ruby-threads-and-the-gvl` | Threads and the GVL | `Thread.new`, `join` and `value`, the GVL (one thread runs Ruby code at a time; I/O releases it), counting work as facts, why `+=` on shared state still races, `Mutex#synchronize`, `Queue` and `SizedQueue`, `report_on_exception`, thread-unsafe `||=` memoization. |
| 02 | `ruby-fibers-and-async` | Fibers and the fiber scheduler | `Fiber.new`, `resume` and `yield`, the fiber scheduler interface, the `async` gem (`Async`, `Async::Barrier`, `Async::Semaphore`, tasks with timeouts), non-blocking I/O on loopback, when fibers beat threads, cancellation. |
| 03 | `ruby-ractors` | Ractors | Ractor isolation, shareable objects and `Ractor.make_shareable`, `Ractor::Port`, `Ractor#join` and `#value` (Ruby 4.0), the isolation error when a block captures outer state, CPU work in parallel, the experimental status and what it means for libraries. |
| 04 | `ruby-background-jobs` | Background jobs | Moving work out of the request, Active Job with the test adapter, idempotent jobs and retries with backoff, a PostgreSQL job table with `FOR UPDATE SKIP LOCKED`, `concurrent-ruby` thread pools, Sidekiq's and Solid Queue's models as ideas (Sidekiq is LGPL, so not pinned), graceful shutdown. |

**Boss `ruby-gvl-believer`, "The GVL Believer".** Techniques in play:
- `join` every thread you start;
- The GVL does not make your code thread-safe;
- A mutex guards the data, not the code;
- `Queue` instead of a shared array;
- Bound work with `SizedQueue`;
- Fibers for many waits, threads for blocking libraries;
- A timeout on every `Async` task;
- Make data shareable before sending it to a Ractor;
- Ractors for CPU, not for I/O;
- Idempotent jobs;
- Retry jobs with backoff and a limit;
- `SKIP LOCKED` for a job table.

### 6 · `ruby-backend`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `ruby-rack` | Rack: the interface under every framework | `call(env)` returning `[status, headers, body]`, Rack 3's lowercase headers, middleware as a class that wraps an app, `Rack::Builder` and `config.ru` (shown), `Rack::Test`, request body limits, Puma as the server (shown, not run). |
| 02 | `ruby-rails-routing-and-controllers` | Rails routing and controllers | The single-file Rails app, `routes.draw`, `resources` and REST conventions, controllers and actions, strong parameters, `render json:` and status codes, `rescue_from`, convention over configuration, request tests with `Rack::Test`. |
| 03 | `ruby-active-record` | Active Record with PostgreSQL | `establish_connection` from `DATABASE_URL`, a schema in code, models, validations, scopes, the query interface and `to_sql`, placeholders vs string interpolation (SQL injection), `find` vs `find_by`, transactions and `lock`, `ActiveRecord::RecordNotFound`. |
| 04 | `ruby-n-plus-one` | N+1 queries and eager loading | Counting queries with `ActiveSupport::Notifications`, the N+1 pattern, `includes`/`preload`/`eager_load`, `strict_loading`, `pluck` and `select`, `find_each` batches, counter caches, an index and `EXPLAIN`. |

**Boss `ruby-query-hydra`, "The Query Hydra".** Techniques in play:
- Middleware wraps an app;
- Test the app with `Rack::Test`;
- Limit the request body;
- `resources` for REST routes;
- Strong parameters for every write;
- `rescue_from` for expected errors;
- Placeholders, never interpolated SQL;
- Validations plus a database constraint;
- One transaction per use case;
- `includes` for associations in a loop;
- `strict_loading` to catch lazy loads;
- `find_each` for big tables.

### 7 · `ruby-testing-and-tooling`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `ruby-gems-and-bundler` | Gems, Bundler and lockfiles | What a gem is, `Gemfile` and `Gemfile.lock`, version constraints (`~>`), `bundle exec`, lockfile `CHECKSUMS` and platforms (Bundler 4), `.ruby-version`, default vs bundled gems, the supply chain and `bundler-audit` as an idea, a gem's layout (shown). |
| 02 | `ruby-minitest` | Unit tests with Minitest | `Minitest::Test`, assertions and their messages, `setup`/`teardown`, random order and the seed, `assert_raises`, stubs with plain objects, `Minitest::Spec` syntax as an idea, running one test. |
| 03 | `ruby-rspec` | RSpec and test doubles | `describe`/`context`/`it`, `let` and `let!`, matchers, `expect { }.to raise_error` and `change`, verifying doubles (`instance_double`), `aggregate_failures`, an injected clock instead of `sleep`, request specs with `Rack::Test`, flaky tests and order dependence. |
| 04 | `ruby-rubocop-and-types` | RuboCop, warnings and types | RuboCop's departments (Lint, Style, Layout, Metrics), `.rubocop.yml`, autocorrect (shown), `ruby -w` warnings, the Prism parser, RBS signatures and type checkers as ideas, a CI pipeline for a Ruby service. |

**Boss `ruby-flaky-spec`, "The Flaky Spec".** Techniques in play:
- Commit `Gemfile.lock` with checksums;
- Pin Ruby with `.ruby-version`;
- `~>` constraints for libraries;
- `bundle exec` for every command;
- Tests run in random order;
- Rerun a failure with its seed;
- Verifying doubles instead of plain ones;
- An injected clock instead of `sleep`;
- `let` instead of instance variables in specs;
- `aggregate_failures` for related checks;
- RuboCop's Lint cops in CI;
- `ruby -w` in CI.

### 8 · `ruby-runtime`

| NN | Master id | Title (EN) | Scope |
|---|---|---|---|
| 01 | `ruby-vm-and-jit` | YARV, YJIT and ZJIT | Source to AST (Prism) to YARV bytecode, `RubyVM::InstructionSequence#disasm`, inline caches and why shape-stable objects matter, YJIT (`--yjit`, `RubyVM::YJIT.enable`), ZJIT (Ruby 4.0, experimental, written in Rust) as an idea, method lookup cost of `method_missing`. |
| 02 | `ruby-memory-and-gc` | Memory and the garbage collector | Object slots and heaps, generational and incremental GC, compaction, `GC.stat` and `ObjectSpace.count_objects` as counters after `GC.start`, `WeakMap`/`WeakKeyMap`, memory leaks in a GC language (global caches, class-level arrays), `MALLOC_ARENA_MAX` and jemalloc as ideas. |
| 03 | `ruby-allocations-and-profiling` | Allocations and profiling | Measure first, counting allocations with `GC.stat(:total_allocated_objects)` and `memory_profiler`, frozen string literals and allocation savings, `each_with_object` vs chained `map`, `Benchmark` and `benchmark-ips` as ideas (times shown as `text`), stackprof and `rbspy` as ideas. |
| 04 | `ruby-puma-in-production` | Puma and Ruby in production | Workers × threads, the GVL and the right thread count, `preload_app!` and copy-on-write, the Active Record pool size equal to threads, `WEB_CONCURRENCY`, memory bloat and worker restarts, graceful restarts and `SIGTERM`, YJIT in production. |

**Boss `ruby-bloated-worker`, "The Bloated Worker".** Techniques in play:
- Read the bytecode before guessing;
- Keep object shapes stable;
- Enable YJIT in production;
- Read `GC.stat` deltas, not totals;
- Bound every cache;
- Freeze string literals in hot code;
- Count allocations before optimizing;
- Profile before optimizing;
- Threads per worker match the pool size;
- `preload_app!` for copy-on-write;
- Restart workers that bloat;
- Drain on `SIGTERM`.

---

### Task 0: Ruby in the game: track, map slot and biome (Designer, then Dev; QA Lambdaria + Designer)

**Why:** the content format, the importer and the client accept only the tracks of the `Track` enums. Today they list Swift and not Ruby (`crates/shared/src/content.rs`, `crates/shared/src/account.rs`, `crates/content/src/lesson.rs` `track_for_lang`, the client locales, `crates/client/src/ui/dock.rs`, `crates/client/src/render/worldmap.rs` and `crates/client/src/render/worldmap_outlines.rs`; checked 2026-12-14). Swift left the launch on 2026-12-14, so its archipelago slot on the world map is free. Without this task, `content/ruby/` would not load, `track = "ruby"` would be rejected, and a player could not pick Ruby on the first-login screen.

**Queue:** Step A (Designer) can start at once. Step B (Dev) goes into the Dev's queue ahead of milestone work, like a runner (the "runner before content" rule: Task 1 needs `Track::Ruby`), **but after M4 Task 17 is merged**, because Task 17 edits the same world-map and dock files. If Task 17 is still open when Step A is approved, the Dev may fold Step B into the next world-map PR instead, with the Tech Lead's go-ahead.

**Step A: the Ruby archipelago reference (Designer).**
- [ ] Write the brief in `~/OpenBot/Shared/lambdaria-design/briefs/ruby-archipelago/`: the Ruby biome (spec 6.1: red sandstone and hot springs) in the top-down look of ADR 024, drawn by rule, with no logo and no gem emblem:
  - the biome's ground, shallow-water and roof colors, and the map tint, distinct from every other track's tint (the world-map tests assert that tints differ; Rust's forge red `0xe0503c` and PHP's dark green are the closest neighbors);
  - the island details: which existing `Detail` kinds it uses, and whether a new one (a steaming hot-spring pool) is needed, drawn in the 32×32 grid;
  - the dock's three swatch colors ("Other tracks": ground, sand, roof);
  - a mock of Swift's former slot on the world map, repainted as Ruby, next to its neighbors.
- [ ] The Tech Lead takes the reference to the owner (one decision, with a recommendation). Step B starts only after approval.

**Step B: the code (Dev).**

**Files:**
- `crates/shared/src/content.rs`: `Track::Swift` becomes `Track::Ruby`, **in the same position** of `Track::ALL` (the last), with id `"ruby"`. The doc comment of `ALL` says it follows the spec's order except Ruby, which holds the slot Swift had, because the client's baked world-map tables are keyed by this order (2026-12-14).
- `crates/shared/src/account.rs`: the same change: `#[serde(rename = "ruby")] Ruby` in Swift's place, `id()` → `"ruby"`, `key()` → `"track-ruby"`, and the test that lists every id.
- `crates/content/src/lesson.rs`: `track_for_lang` maps `"ruby" | "rb"` to `Track::Ruby`; `"swift"` is removed (no `swift` block exists in `content/`, checked 2026-12-14; a future one would be shown to every track, like `sql`).
- `crates/content/src/main.rs`: the parser test that expects `--track swift` to fail stays; a new one expects `--track ruby` to fail until Task 1 flips it.
- `crates/client/locales/pt/main.ftl` and `en/main.ftl`: `track-ruby = Ruby` replaces `track-swift`.
- `crates/client/src/render/worldmap.rs`: `tint` and `biome` for `Track::Ruby` from the approved reference; a new `Detail` only if the reference needs one, drawn by code like the others.
- `crates/client/src/render/worldmap_outlines.rs`: the baked islands, islets, shallows, routes, banners and island-1 boxes of Swift's slot become `Track::Ruby`. The shapes do not change, so the map needs no new bake (`tools/` world-map bake untouched).
- `crates/client/src/render/worldmap/tests.rs`: the names list (`("Ruby", "Ruby")`).
- `crates/client/src/ui/dock.rs`: `swatch(Track::Ruby)` from the reference.
- `crates/server/migrations/00NN_swift_track_cleared.sql`: `UPDATE accounts SET track = NULL WHERE track = 'swift'`. Today an unknown stored id already reads as no track (`crates/server/src/ws.rs` uses `Track::from_id` with `and_then`); the migration makes that explicit and lets the first-login choice ask again. The Dev states in the PR how many staging rows it touched and confirms what a NULL track does on login.
- `.github/scripts/content-scope.sh` is **not** changed here (Task 1 adds `ruby` to `TRACKS` with its job).
- `docs/adr/040-places-sailing-gated-doors.md` (or the world-map ADR the M4 work names): a dated section "Ruby takes Swift's slot (C9 Task 0, <date>)": why the variant is replaced in place, that Swift returns after v1 as a new variant with its own slot and bake, and that ids are never reused (ADR 029): `swift` stays reserved for Swift.

**Behavior:**
- `Track::from_id("ruby")` is `Some(Track::Ruby)`; `Track::from_id("swift")` is `None`.
- The first-login screen lists Ruby (last, in `ALL`'s order) and no Swift.
- The world map shows the Ruby archipelago in Swift's former place, in the approved biome, with the Ruby banner. Ruby islands are `NoMap` (ADR 040) until Task 2 adds them, then use the generic island in the Ruby biome.
- The dock's "Other tracks" shows Ruby's swatch.
- Nothing else changes for any other track: the tints, biomes, routes and banners of the other ten keep their pixels (screenshot diff in the PR).

- [ ] **Step B1: Failing tests:** `ruby_track_round_trips` (both enums, serde and `from_id`), `swift_id_is_unknown`, `rb_info_string_is_ruby`, `ruby_tint_differs_from_every_other`, and the existing world-map tests with the new name.
- [ ] **Step B2: Implement.** Teaching comments at the exhaustive `match` arms that force every table to answer for Ruby (Rust Book ch. 6), the `const` array `ALL` (ch. 3) and the migration's place in the startup order (ch. 9, the `Result` of running migrations).
- [ ] **Step B3:** Measure `gzip -9` of the release `.wasm` and state the growth (ADR 037). Attach screenshots of the world map and the dock, before and after.
- [ ] **Step B4: Commit.** `feat: Ruby track in the game (takes Swift's map slot)`

**Done when:**
- Every test passes, `ci` and `content.yml` are green, and the `.wasm` is within the ADR 037 ceiling with its growth stated.
- QA Lambdaria, on staging: a new account picks Ruby on the first-login screen and the choice survives a reload; an account that had `swift` (seeded on a scratch database) is asked again; the other tracks' first-login and map look unchanged.
- The Designer approves the same head against the Step A reference.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 3, 6, 9.

### Task 1: Ruby runner for real outputs (Dev; QA Lambdaria)

**Why:** ADR 034 made `run-examples` a set of runners behind a trait; Java, Rust, Kotlin, Python, JS/TS, Go and shell have theirs. A Ruby example needs its own: a pinned Ruby release, pinned gems with checksums, a syntax-error mode, two test modes (Minitest and RSpec), a lint mode (RuboCop) and normalization of backtraces, addresses and timings. The Atlas never ran Ruby, so every Ruby output in Lambdaria is new.

**Queue:** after Task 0 is merged (the runner's `track()` returns `Track::Ruby`). It reuses what earlier runners moved into `run/mod.rs` (database helpers, normalization, the toolchain check).

**Files:**
- Create `crates/content/src/run/ruby.rs`, and add `RubyRunner` to `run::runners()` and `pub use` in `crates/content/src/run/mod.rs` (and the runner list in its header comment).
- Create `crates/content/data/ruby-examples/`:
  - `.ruby-version`: `4.0.10` (or the newest 4.0 patch on the day Task 1 starts);
  - `Gemfile`: `source "https://rubygems.org"`, `ruby file: ".ruby-version"`, and **one Bundler group per pin**, each gem at an exact version (`group :pg do gem "pg", "1.7.1" end`, ...);
  - `Gemfile.lock`: resolved with `bundle lock --add-checksums`, so it has a `CHECKSUMS` section, and with the platforms `x86_64-linux`, `aarch64-linux`, `arm64-darwin` and `x86_64-darwin` (`bundle lock --add-platform`), so CI and a reader's laptop install the same precompiled gems; `BUNDLED WITH` is the Bundler that ships with the pinned Ruby;
  - `pins.toml`: the pin names, the group each maps to, and the feature names each one allows to `require` (`pg = ["pg"]`, `rails = ["rails", "action_controller/railtie", "active_record", "active_job", "active_support"]`, ...);
  - `.rubocop.yml`: the lint configuration of choice 21 (`TargetRubyVersion: 4.0`, `NewCops: enable`, each disabled cop with a one-line reason);
  - `.rspec`: `--order defined` and the default formatter, so RSpec output does not depend on a hidden seed (it is shown in the format docs);
  - any small helper the Dev's design needs, with a comment header.
- Modify:
  - `crates/content/src/varies.rs` (`track = "ruby"` accepted);
  - `crates/content/src/main.rs` (`--track ruby` in the parser, the usage text and the error message; the Task 0 test that expects `--track ruby` to fail now expects success);
  - `crates/content/tests/it/run.rs`;
  - synthetic fixtures under `crates/content/tests/fixtures/` (a `ruby-content` tree, like the Go one).
- Modify `.github/workflows/content.yml`: the new job `ruby-examples`, `ruby` in the `scope` job's outputs, `ruby` in `TRACKS` and `track_pattern` of `.github/scripts/content-scope.sh` (with a case in `content-scope-test.sh`), the header comment, and `--skip ruby_` in the other jobs' test steps.
- Update `docs/adr/034-per-language-example-runners.md` with a dated section "Ruby (C9 Task 1, <date>)" (choice 11), and its row text in `docs/adr/README.md` if the title changes.
- Update `docs/content-format.md` ("Real outputs", and `files.deps`/`files.command` for Ruby) and `content/TRANSLATING.md` (Ruby code rules: ASCII identifiers in PT, naming case rules, Rails table names, `_test.rb`/`_spec.rb` names).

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
- `RubyRunner::track()` returns `Track::Ruby`. `lesson.rs` maps the `ruby` and `rb` info strings to it (Task 0).
- `collect` already takes every block whose track has a runner, including core file variants (ADR 035, `collect_file`). No change to `Example`.
- If the trait must change, the Dev changes it for every runner in this PR and records why in the ADR section. The suggested design needs no change.

**Behavior of the Ruby runner:**
- **The toolchain.**
  - **Ruby** (Ruby license / BSD-2-Clause) is pinned by `.ruby-version` to an exact 4.0 patch. `check_toolchain` runs `ruby -e 'print RUBY_VERSION'` and fails, naming the expected release, if it differs. `RUBY_DESCRIPTION` is printed in the job's versions step (it says whether YJIT is built in).
  - **How it is installed.** In CI, `ruby/setup-ruby` (pinned by SHA) installs the prebuilt release named in `.ruby-version` in seconds, with no compile. A reader installs the same release with any version manager (`rbenv install 4.0.10`, `mise use ruby@4.0.10`, or `ruby-install`); the format docs say so.
  - Error messages, warnings, `error_highlight` underlines and backtraces are those of the official release, so a reader's build of the same release prints the same text.
  - **No hidden flags change the output.** The runner sets no `RUBYOPT` flags of its own except `-rbundler/setup` (below), which changes nothing a correct program prints. Flags that change meaning appear in `files.command` when an example needs them.
- **The version policy** (the same as the other runners, ADR 034):
  - the release and the pins change only in a dedicated `chore(content):` PR by the Dev, at most once per content milestone, except a security patch of the same minor release, which may come any time;
  - that PR reruns every Ruby example and updates any message that changed;
  - content PRs never change `.ruby-version`, `Gemfile`, `Gemfile.lock`, `pins.toml`, `.rubocop.yml` or `.rspec`.
  - Ruby ships a minor release every 25 December (Ruby 4.1 is due on 2026-12-25); moving to it is one such chore PR, after the track's open island PR has merged, and not before its first patch release.
- **The pin table and the checksums.**
  - `files.deps` lists **pin names only** (`deps = ["rails", "pg"]`), as Rust lists crate names. An unknown name stops the run.
  - Resolution is Bundler's over the one `Gemfile`; `Gemfile.lock` holds a SHA-256 checksum for every gem and platform. Bundler refuses to install a gem whose checksum differs, and the CI install runs frozen (`BUNDLE_FROZEN=true`), so a drifted lock fails the job.
  - **Each example may load only its own pins.** The runner runs every example with `BUNDLE_GEMFILE` set to the committed `Gemfile`, `RUBYOPT=-rbundler/setup` and `BUNDLE_WITHOUT` set to every pin group the example did not declare, so `require` of an undeclared gem fails with `LoadError`, as an undeclared `use` fails in Rust. If the Dev finds that Bundler's runtime setup does not honor the exclusion for some gem (a default gem with the same name, say), the fallback is a static check in `prepare`: list each example's `require` calls with Prism (`ruby --dump=parsetree` or a small helper script) and fail the example when one is not allowed by its pins, naming the feature. The ADR section records which one was kept.
  - **Gems are installed once.** In CI, `ruby/setup-ruby` with `bundler-cache: true` runs a frozen `bundle install` and caches it on the lockfile; locally, `prepare` runs `bundle install` (frozen) into `$LAMBDARIA_RUBY_EXAMPLES_CACHE/bundle` once. After that, no example reaches the network.
  - Adding or bumping a gem is a Dev PR that updates `Gemfile`, `Gemfile.lock` (with checksums and platforms) and `pins.toml` together.
  - **The initial table** covers the curriculum:
    - `rack`: `rack` 3.2.9 and `rack-test` 2.3.0 (MIT);
    - `rails`: `railties`, `actionpack`, `activerecord`, `activejob`, `activemodel` and `activesupport` 8.1.4.1 (MIT), with their transitive gems (`nokogiri` precompiled, `zeitwerk`, `i18n`, `concurrent-ruby`, `tzinfo`, `thor`, `rack-session`, `irb`, `rdoc`, ...). Not the `rails` umbrella gem: Action Mailer, Action Cable, Active Storage and Action Text are not taught;
    - `pg`: `pg` 1.7.1 (BSD-2-Clause), the precompiled platform gems, so CI needs no `libpq-dev`;
    - `minitest`: `minitest` 6.1.0 (MIT; a bundled gem in Ruby 4.0, pinned so its version is exact);
    - `rspec`: `rspec` 3.13.2 (MIT);
    - `async`: `async` 2.46.0 and `async-websocket` 0.30.2 (MIT);
    - `concurrent`: `concurrent-ruby` 1.3.8 (MIT);
    - `memory-profiler`: `memory_profiler` 1.1.0 (MIT);
    - `bigdecimal`: `bigdecimal` 4.1.4 (Ruby / BSD-2-Clause), a bundled gem since Ruby 3.4, needed by the core's money chapters;
    - `rubocop`: `rubocop` 1.93.0 (MIT), used by lint mode and the lint check, never `require`d by an example.

    The versions are the newest on 2026-12-14 (checked on rubygems.org); the Dev pins the newest on the day Task 1 starts. Everything else (JSON, `Set`, `Data`, `Logger`, `Benchmark`, `ObjectSpace`, `Ractor`, `Fiber`) comes with Ruby. No Sidekiq (LGPL-3.0), no Redis client, no Sinatra, no factory or mocking gem beyond RSpec's own doubles.
  - The PR lists every gem in `Gemfile.lock` with its license. Anything outside MIT, BSD, ISC, Apache-2.0 or the Ruby license is rejected.
- **The environment of a run.**
  - Each example runs in its own folder `ex-<index>/` under the work folder, with its file written under the heading's name (`preco.rb`), and the working directory set to that folder.
  - The runner removes every inherited `RUBY*`, `GEM_*`, `BUNDLE_*`, `RACK_ENV`, `RAILS_ENV`, `DATABASE_URL` and `MALLOC_*` variable, then sets `BUNDLE_GEMFILE`, `BUNDLE_WITHOUT` (above), `BUNDLE_PATH` or `GEM_HOME` to the installed bundle, `RUBYOPT=-rbundler/setup`, `LANG=C.UTF-8`, `TZ=UTC` and `NO_COLOR=1`. None of these changes what a correct program prints.
  - **A command may start with one environment assignment** from a fixed list (`RUBY_YJIT_ENABLE=1`, `RUBY_GC_HEAP_GROWTH_FACTOR=...`, `RUBY_GC_MALLOC_LIMIT=...`, `RACK_ENV=...`, `RAILS_ENV=...`, `SEED=...`), when the lesson's point is that setting. It is shown as written and applied to that run only.
- **The command decides the mode.** `files.command` must have one of these shapes. Anything else stops the run. `<file>` is the heading's file name; the runner checks that it matches, that a Minitest file ends in `_test.rb`, that an RSpec file ends in `_spec.rb`, and that a run-mode file ends in neither. Without a command, the example is `ruby <file>`.

  | Shape of `files.command` | Mode | What is compared with the `output` block |
  |---|---|---|
  | `ruby <file>`, optionally with `-w`, `-W:deprecated`, `--yjit` or `--disable-frozen-string-literal` | run | stdout. Stderr too when the recorded output shows an uncaught exception (`(ErrorClass)` on the first line) or a warning (`warning:`); then the exit code must be 1 for an exception, and 0 otherwise. A program that calls `exit n` or `abort` on purpose shows its code in a last line `exit status N`, added by the runner, as C5 does. |
  | `ruby -c <file>` | syntax check | stdout and stderr. `Syntax OK` with exit 0, or the Prism syntax error with exit 1. A `-c` that passes is allowed only when the recorded output says `Syntax OK`; this mode exists to show code that must not parse. |
  | `ruby <file>` on a `_test.rb` file | Minitest | stdout. Exit 0, or 1 when the recorded output shows failures or errors. The seed is fixed by the runner through `SEED=0` (Minitest's own variable, so the order is the same every time) unless the command sets `SEED=` itself. |
  | `rspec <file>`, optionally with `--format documentation` | RSpec | stdout. Exit 0, or 1 when the recorded output shows failures. Run as `bundle exec rspec` with the committed `.rspec` (`--order defined`). |
  | `rubocop <file>`, optionally with `--only <Cop/Name>` | lint | stdout. Exit 0 with `no offenses detected`, or 1 when the recorded output shows offenses. Run with the committed `.rubocop.yml`, `--cache false` and no color. |

  The exact strings and option order are the Dev's, recorded in the ADR section and pinned by tests. The shown command is `files.command` with the file name of `files.name` replaced by the heading's (the C0 rule). `view.rs` already does the same for the client.
- **Lint check on every example** (choice 21): before running, the runner checks the file with `ruby -c` (every mode except a syntax-check example whose point is the error). Run, Minitest and RSpec examples from island 2 on must also pass RuboCop with the committed configuration; the runner applies this to every Ruby example outside `ruby/ruby-fundamentals`, and island 1 examples still pass it in practice. RuboCop runs once over all the examples of a run (one process), not once per file, to keep the job short.
- **Normalization**, on top of the shared one (carriage returns, trailing whitespace, trailing newlines), applied to the actual output **and** to the recorded one before comparing, so a lesson can paste the real captured text (the ADR records the exact rules):
  - **paths:** the absolute path of the example's folder is removed, so a backtrace reads `preco.rb:12:in 'Pedido#total'`; paths into Ruby's library become `$RUBY_LIB/...` and paths into installed gems become `$GEMS/<gem>-<version>/...`;
  - **addresses:** in `inspect` output and messages, every `0x` followed by 16 hex digits becomes `0x0000000000000000` (`#<Pedido:0x0000...>`, `#<Thread:0x0000... run>`). The first lesson that shows one says, in a note, that addresses are normalized;
  - **thread and fiber names:** `#<Thread:0x... preco.rb:4 run>` keeps its file and line, with the address normalized;
  - **test timings:** Minitest's `Finished in 0.001234s, 810.37 runs/s, ...` becomes `Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.`; RSpec's `Finished in 0.00123 seconds (files took 0.1 seconds to load)` becomes `Finished in 0 seconds (files took 0 seconds to load)`; Minitest's `Run options: --seed N` keeps N, which the runner fixed;
  - **RuboCop:** `Inspecting 1 file` and the summary stay; nothing else in its output varies once caching and color are off.
- **Stability gate.** Outputs from threads, fibers, Ractors and GC counters are kept only if they are the same every time: the Dev runs those fixtures 20 times in CI; if any normalized line differs, the fixture is redesigned (join first, print after; count deltas after `GC.start`; sort) and the ADR says what rule the lessons must follow. Ractor's experimental warning, if the pinned release prints one, is part of the recorded stderr and is explained by the Ractor master.
- **The timeout.** 30 s per example **run** (`TIMEOUT`, as for the other runners). `bundle install` and the RuboCop pass in `prepare` have their own limit, 10 minutes for the whole set. A Rails single-file app boots in about a second; that counts against the example's own timeout.
- **The cache.** The installed bundle lives under `$LAMBDARIA_RUBY_EXAMPLES_CACHE` (default: a `lambdaria` folder in the user's cache folder, shared by every worktree; an empty variable counts as unset), keyed on `.ruby-version` and `Gemfile.lock`. Ruby has no build cache to keep.
- **The database.** When an example's pins include `pg` or `rails`, the runner creates a fresh database `ex_<index>` with `psql` on the server of `DATABASE_URL`, passes its URL to the program as `DATABASE_URL`, and drops it afterwards (the shared `psql`, `database_name` and `database_url` helpers of `mod.rs`). Without `DATABASE_URL`, the run stops before the first example and names it.
- **The varies list.** An entry may say `track = "ruby"`. Entries without `track` still mean `java`.
- **The other runners do not change.** `run-examples content --track <t>` for every other track reports the same counts and warnings as on `main`.
- **Today's tree has no Ruby example.** The new job reports 0 examples on `main` and passes, until island 1's PR (Tasks 3–7).
- **The CLI.**
  - `run-examples <content-dir> [--lang pt|en] [--only <island>] [--masters <ids>] [--track java|rust|kotlin|python|js-ts|go|ruby]`.
  - Without `--track`, every track that has examples runs; a missing toolchain for a track with examples is an error, never a silent skip. With `--track ruby`, a tree with no Ruby examples reports 0 and passes.
- **`content.yml`:** a new job `ruby-examples`, in parallel with the others:
  - `needs: scope` and `if: needs.scope.outputs.ruby == 'true'`, with `MASTERS: ${{ needs.scope.outputs.ruby_masters }}` passed as `--masters`, like the other jobs;
  - `runs-on: ubuntu-latest` (a free standard runner: the repository is public);
  - `ruby/setup-ruby`, pinned by SHA like every other action, with `working-directory: crates/content/data/ruby-examples` (it reads `.ruby-version`) and `bundler-cache: true` (a frozen `bundle install`, cached on `Gemfile.lock` and the Ruby release);
  - in `crates/content/data/ruby-examples`: `bundle lock --check` or the Bundler 4 equivalent (fails if `Gemfile` and the lock disagree), and a check that the lock has a `CHECKSUMS` section;
  - the same pinned `postgres` service image and health check as `rust-examples`, with `DATABASE_URL` set the same way;
  - the repository's Rust toolchain and `Swatinem/rust-cache`, to build the content tool;
  - a "versions" step printing `ruby -v`, `ruby -e 'puts RUBY_DESCRIPTION'`, `bundle -v`, `bundle exec rubocop -V` and `psql --version`;
  - the Ruby runner's integration tests (`cargo test -p lambdaria-content --locked --test it -- --ignored run::ruby_`), then `run-examples content --track ruby --lang pt`, then `--lang en`;
  - `timeout-minutes: 20`;
  - the other jobs skip the Ruby tests (`--skip ruby_`). The prefix `ruby_` matches no existing test name (checked 2026-12-14).
- **Budget.** The project's budget is US$ 5–10 a month and this adds nothing to it:
  - GitHub-hosted standard runners are free for public repositories, and `content.yml` runs only in the public one;
  - the Ruby release and gems are free downloads, cached between runs;
  - the private `lambdaria-quiz` CI does not run examples;
  - the CI path filter keeps content PRs of other tracks from running `ruby-examples` at all;
  - no paid runner, no larger runner, no external service, no Redis, no new secret.

**ADR 034, new section "Ruby (C9 Task 1)", records:**
- the release pin through `.ruby-version`, the install in CI and for readers, and the version policy (with the yearly 25 December release);
- the pin table as Bundler groups, `pins.toml`, the committed lock with checksums and platforms, the frozen install, and how undeclared gems are refused (runtime exclusion or the static fallback);
- the five command shapes and their normalization;
- the `ruby -c` and RuboCop checks;
- the cleaned environment variables and the allowed command prefix;
- the database per example and its `DATABASE_URL`;
- the varies `track = "ruby"` key;
- the `ruby_` test prefix;
- alternatives rejected:
  - **one generated `Gemfile` per example with only its pins** (lost: one resolve and one install per pin set, and lockfiles that drift apart; one lock plus groups gives the same honesty);
  - **a vendored `vendor/bundle`** (lost: thousands of third-party files, some binary, in the public repository; the checksums already pin every byte);
  - **the `rails` umbrella gem** (lost: pulls Action Mailer, Action Cable, Active Storage and Action Text, which no lesson teaches, and more native gems);
  - **Sidekiq for the jobs lessons** (lost: LGPL-3.0 and needs Redis; Active Job's test adapter and a PostgreSQL table teach the same ideas);
  - **a container per example** (lost: slower, and one more image to pin, as ADR 034 said for Rust).

- [ ] **Step 1: Failing tests** (unit tests in `run/ruby.rs`, beside the helpers):
  - `ruby_runner_takes_ruby_and_rb_blocks`;
  - `other_tracks_are_collected_as_before`;
  - `ruby_command_shapes_are_parsed`;
  - `unknown_ruby_command_is_an_error`;
  - `command_file_must_match_heading`;
  - `minitest_needs_test_file_and_rspec_needs_spec_file`;
  - `ruby_deps_must_be_pin_names`;
  - `undeclared_pin_groups_are_excluded`;
  - `env_prefix_must_be_on_the_list`;
  - `exception_output_includes_stderr_and_exit_1`;
  - `syntax_check_must_fail_unless_syntax_ok_recorded`;
  - `lint_exit_code_follows_recorded_output`;
  - `backtrace_paths_are_normalized`;
  - `ruby_lib_and_gem_paths_get_fixed_prefixes`;
  - `inspect_addresses_are_normalized`;
  - `minitest_and_rspec_timings_are_normalized`;
  - `minitest_seed_is_fixed`;
  - `inherited_ruby_variables_are_removed`;
  - `ruby_variant_of_core_file_is_collected`;
  - `varies_entry_matches_ruby_track`;
  - `timeout_applies_to_run_not_prepare`;
  - `missing_ruby_or_wrong_release_is_an_error`;
  - `pg_pin_needs_database_url`.

  The runs themselves are integration tests in `tests/it/run.rs`, `#[ignore]` unless Ruby at the pinned release (and `DATABASE_URL` for the database fixtures) is present. `ruby-examples` runs them with `--ignored run::ruby_`. They cover:
  - `ruby_example_runs_and_matches` (string interpolation and `p`);
  - `ruby_exception_example_matches` (a `NoMethodError` on `nil`, with `error_highlight` and the normalized backtrace);
  - `ruby_syntax_error_matches` (a missing `end`, Prism's message);
  - `ruby_unlinted_file_fails` (outside island 1);
  - `ruby_undeclared_gem_fails` (`require "pg"` without the pin);
  - `ruby_lint_mode_matches` (a `Lint/` offense);
  - `ruby_minitest_mode_matches` (one passing and one failing test, fixed seed);
  - `ruby_rspec_mode_matches` (one passing and one failing example);
  - `ruby_thread_example_is_stable` (20 runs: threads joined, then printed);
  - `ruby_ractor_example_matches`;
  - `ruby_async_example_matches` (two tasks on a loopback server);
  - `ruby_rack_test_example_matches`;
  - `ruby_rails_single_file_app_matches`;
  - `ruby_active_record_example_gets_a_fresh_database` (with a query count).
- [ ] **Step 2: Implement.** Teaching comments go at:
  - `RubyRunner` as one more `Box<dyn Runner>` (Rust Book ch. 18);
  - the command-shape enum and its `match` (ch. 6, 19);
  - building the `ruby`, `rspec` and `rubocop` command lines and the cleaned environment (ch. 8);
  - the pin groups in a `BTreeMap` and the excluded-groups list (ch. 8);
  - the `Result` chains (ch. 9);
  - the normalization iterator chains and the regex replacements (ch. 13);
  - the child process with its timeout (ch. 16).
- [ ] **Step 3:** Run `run-examples content` for every other merged track, PT and EN. The results are identical to `main`, with the same counts and warnings. Paste the summaries into the PR.
- [ ] **Step 4:** Run the synthetic Ruby fixtures locally and in `ruby-examples`. State in the PR the cold and warm job times from the Actions log, the time per example by mode (Rails examples are the slowest), and the projected time for the full track (about 370 Ruby examples per language at the end of C9, from 31 masters × about 6 examples, plus the core variants later).
- [ ] **Step 5:** Paste into the PR two real failing runs, captured from `ruby-examples` (not typed by hand): the exception fixture and the syntax-error fixture, each with its code, its recorded `output` and the job's line showing it matched. Then push a deliberately wrong recorded output on a throwaway commit, paste the job's mismatch report, and revert the commit before review.
- [ ] **Step 6: Commit.** `feat(content): Ruby example runner`

**Done when:**
- Every test passes, including the ignored ones in `ruby-examples`.
- The runs of every other track report the same numbers as before.
- `content.yml` has every job green, and a throwaway PR touching only a file under `content/ruby/` (opened and closed by the Dev) runs `ruby-examples` and skips the other examples jobs.
- **Commands QA Lambdaria runs from a clean checkout** (with Ruby 4.0.10 installed, for example with `rbenv install 4.0.10`):
  - `cargo test -p lambdaria-content --locked`;
  - `(cd crates/content/data/ruby-examples && ruby -v && bundle install --frozen && bundle exec rubocop -V)`;
  - with `DATABASE_URL` set to a local PostgreSQL: `cargo test -p lambdaria-content --locked --test it -- --ignored run::ruby_`;
  - `cargo run -p lambdaria-content --release --locked -- run-examples crates/content/tests/fixtures/ruby-content --track ruby --lang en`, which reports every fixture as matching;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track ruby`, which reports 0 examples and passes;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track java --lang pt`, with the same summary as `main`.
- **A sample example passes:** QA writes a new 10-line Ruby example into a scratch copy of the fixture tree (a string mutated through a second reference, both printed), records its output with the pinned release, and `run-examples` matches it. QA then changes one character of the recorded output and sees a mismatch.
- **Failures are real:** the PR shows the exception and the syntax error as captured from CI (Step 5), and they match what QA gets locally with the same pins.
- **Time and cost:** the `ruby-examples` job runs on a free standard runner, adds no paid service, finishes the fixtures in under 5 minutes cold and under 2 minutes warm, and the PR's projection for the full C9 track is under 10 minutes warm. If the projection is over, the Dev changes the design (for example, booting one Rails app per master's examples, or running RuboCop once per run, which the plan already asks) before merging, not after.
- The ADR 034 Ruby section exists, and `docs/content-format.md` and `content/TRANSLATING.md` describe Ruby examples.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 13, 16, 18, 19.

### Task 2: Ruby track skeleton (Conteúdo; QA Conteúdo)

**Gate:** Task 0 is on `main` (the importer must know `ruby`). It may run before Task 1: it has no examples and no outputs. It may also run before the track is active, since it costs one small PR pair.

**Files (public):**
- `content/ruby/track.toml`: `id = "ruby"`.
- `content/ruby/pt.toml` and `content/ruby/en.toml`: the track's `name` and `intro`.
- For each of the 8 islands, `content/ruby/<island>/` (folder name = island id, `ruby-` prefix) with:
  - `island.toml`: `id`, `order` from 1 to 8, `atlas_regions = []`, `bosses = []`. The boss id is added by its island task, because `check-quiz` requires a listed boss to exist;
  - `pt.toml` and `en.toml`: the island's `name` and a one-sentence `intro`.
- `content/i18n.toml`: add all 8 `ruby/ruby-<island>` entries now, because PT and EN are written together. Update the comment line that counts the listed tracks.
- `content/GLOSSARY.md`: the Ruby track and island names in PT and EN, and the Ruby terms that stay in English in both languages (`block`, `proc`, `lambda`, `mixin`, `module`, `gem`, `Gemfile`, `Bundler`, `GVL`, `fiber`, `Ractor`, `thread`, `Enumerable`, `enumerator`, `monkey patch`, `refinement`, `middleware`, `Active Record`, `N+1`, `eager loading`, `spec`, `double`, `cop`, `YJIT`, `worker`). `tools/content/glossary-coverage.sh` passes.
- `content/README.md`: the tree gains `ruby/`.

**Files (quiz):**
- `ruby/.gitkeep`.
- `README.md`: the tree gains `ruby/` and the `bosses/ruby-*` naming.

**Behavior:**
- `check content` passes with 8 empty islands.
- Staging then shows a Ruby tab with 8 islands and no masters. Island 1 is open and the others are locked (no boss yet, ADR 031). This is accepted while C9 runs, as C1–C5 accepted it (choice 5).
- On the world map, the Ruby islands use the generic island in the Ruby biome of Task 0, in Swift's former slot.

- [ ] **Step 1:** Write the files. Run `check content`, the quiz `check` and `tools/content/glossary-coverage.sh`.
- [ ] **Step 2: Commits.** `feat(content): Ruby track skeleton` (public) and `chore: Ruby track folder` (quiz). Quiz PR merged first.

**Done when:**
- Both CIs are green.
- QA Conteúdo sees the Ruby tab on staging after the public merge's deploy, and sails to `ruby/ruby-fundamentals` from the dock.
- QA Conteúdo checks that the glossary has every island name in both languages.
- Not visual: the catalog and the biome already exist (Task 0).

**Reference:** none (content only).

### Tasks 3–41: Ruby masters and bosses, one island per PR (Conteúdo; QA Conteúdo)

**One island per PR (owner, 2026-12-13).** Each island is delivered as **one task**: all its masters and its boss in **one PR pair**, the quiz PR merged first and then the public PR, after QA Conteúdo approves both current heads and every CI is green. The per-master and boss task numbers below (Tasks 3–41) are kept as the island's **checklist**; they are not separate PRs or board rows. Core variants (Tasks 42–65 and 68–72) still go in batches of 3–5 masters.

| Island task | Checklist | Island | PR pair |
|---|---|---|---|
| Island 1 | Tasks 3–7 | `ruby-fundamentals` | 4 masters + `ruby-silent-nil` |
| Island 2 | Tasks 8–12 | `ruby-object-model` | 4 masters + `ruby-monkey-patcher` |
| Island 3 | Tasks 13–17 | `ruby-blocks-and-collections` | 4 masters + `ruby-shared-default` |
| Island 4 | Tasks 18–21 | `ruby-errors` | 3 masters + `ruby-swallowed-exception` |
| Island 5 | Tasks 22–26 | `ruby-concurrency` | 4 masters + `ruby-gvl-believer` |
| Island 6 | Tasks 27–31 | `ruby-backend` | 4 masters + `ruby-query-hydra` |
| Island 7 | Tasks 32–36 | `ruby-testing-and-tooling` | 4 masters + `ruby-flaky-spec` |
| Island 8 | Tasks 37–41 | `ruby-runtime` | 4 masters + `ruby-bloated-worker` |

- **Board row:** one per island, title `[Conteúdo] C9 Tasks X–Y: island N <island-id>` (for example `[Conteúdo] C9 Tasks 3–7: island 1 ruby-fundamentals`), with the board's owner rule for content rows.
- **Inside the PR,** one commit per master and one for the boss is recommended, but the PR is reviewed and merged as a whole.
- **Prerequisites across islands** point only to earlier islands, which are merged before the next island's PR opens. Prerequisites inside an island are satisfied in the same PR.
- **Size.** An island PR is about 4–5 masters (roughly 20k words of lesson text per language, plus the quiz). If one goes over about 35k words per language, the Tech Lead splits it into two PR pairs (masters, then masters plus boss) before delegating. The boss is always in the island's last pair.

**Gate: no island task starts before Task 1 is on `main` and C9 is an active track.** Conteúdo does not draft masters ahead on the runner's branch: the outputs must come from the merged runner.

The work goes island by island, in order. Inside an island task, the masters are written in their `NN` order, then the boss.

**Checklist for every master of the island:**
- [ ] **Step 1:** Write `content/ruby/<island>/<NN>-<master-id>/`:
  - `meta.toml`: `id`, `order`, `techniques`, `topic`, an `npc_look` from the existing look fields, chapters, files, `deps` (pin names), commands and `prerequisites`. No `atlas_id` and no `atlas_page` (spec 6.5);
  - `pt.md` and `en.md`: the front matter (title, NPC name, `hello`, `after`, technique names and descriptions) and the chapters.

  Write the same master in `lambdaria-quiz/ruby/<island>/<NN>-<master-id>/` (`meta.toml`, `pt.toml`, `en.toml`). PT and EN are written together.
- [ ] **Step 2: Shape**, in the Atlas sizes (C0 averages per master: about 11.6 questions, 1.6 traps, 3.9 incidents and 3 techniques).
  - 4 required chapters plus 1 extra. Each chapter has an idea file, one or two examples with real outputs, and 2–3 questions.
  - 1–2 traps (`find the line`, with an optional `nature` of `practice` or `security`) and 3–4 incidents (a log plus a question).
  - 10–14 questions in all, with at least 2 `bug` and 2 `complete`, the rest `choice`. All are tagged `ruby`.
  - Notes on the lines that teach the point. Side panels where a table or a flow explains better than prose.
  - **"See it in":** Lambdaria has no Ruby code, so no lesson points at a Lambdaria file as if it were Ruby. Where the task names a Lambdaria file, it is a **comparison** ("the same idea in Lambdaria's Rust: ..."), by path, without copying its code. Where the task says "no Lambdaria link", the idea file names none.
  - Ruby and Rails docs references as in Global Constraints.
  - An optional "Further reading" line at the end of a lesson (title, author, chapter), as a reading suggestion only.
- [ ] **Step 3: Commit** `feat(content): ruby <master-id>` in each repository, on the island's branches.

**Checklist for the island's boss:**
- [ ] **Step 4:** Write `lambdaria-quiz/bosses/<boss-id>/`:
  - `meta.toml`: `island = "ruby/<island>"`, `requires` (all the island's masters), 8 phase 1 attacks (formats `stack`, `log` and `ticket`, each one's right technique taught by a required master) and 4 phase 2 items (`choice`, `bug` or `complete`, tagged `ruby`);
  - `pt.toml` and `en.toml`: the name, lines, attack texts and phase 2 texts.
- [ ] **Step 5:** Add the boss id to `content/ruby/<island>/island.toml` `bosses`. Commit `feat(content): ruby boss <boss-id>` in each repository.

**Then, once per island:**
- [ ] **Step 6:** Run, from both checkouts side by side:
  - `run-examples content --track ruby --only ruby/<island> --lang pt`, then `--lang en`;
  - `check content`;
  - `check-quiz` (no baseline writes);
  - `pair --n 10 --seed <PR number>`.
- [ ] **Step 7:** Open both PRs (titles `feat(content): ruby island N <island-id>`) and link them. Paste the `pair` output and the `run-examples` summaries into the quiz PR body, with the list of masters and the boss. Send both to QA Conteúdo.

**Done when (every island task):**
- `ci`, `content.yml` (with the path filter: `content check`, `check-quiz` and `ruby-examples`) and the quiz `check` (run against the public branch) are green.
- `check content` reports no length warning, and the PT/EN structure is equal for every master.
- `check-quiz` reports no gap or length finding, with no baseline change, and the boss passes it.
- Every `output` was produced by `run-examples`. QA Conteúdo reruns one example of each master from a clean checkout.
- QA Conteúdo approves both heads after the `pair` review and the originality spot-check (3 paragraphs per master).
- The pair is merged quiz first, then public, and `deploy-staging` is green.
- On staging, QA Conteúdo plays one chapter of each master, then beats the boss with an account that has done the island, and the next Ruby island opens. For island 1, QA Conteúdo also confirms a guest can play it and fight the boss.
- The boss shows the generic figure. Not visual: no Designer review.

**Reference:** listed per master. "Ruby docs" means docs.ruby-lang.org for the pinned release, given by page title (class pages such as `Enumerable`, and the doc pages such as "Pattern matching" or "Ractor - Ruby's Actor-like concurrent abstraction"); "Ruby 4.0 NEWS" is the release's NEWS file, cited by section. The Rails Guides are given by guide title, RSpec, Rack, Minitest, RuboCop, Puma and `async` by their own documentation. Every page below was checked to exist on 2026-12-14. The boss checklist items have no reference (content only).

#### Island 1 · `ruby-fundamentals`

**Delivery:** Tasks 3–7 ship together as one PR pair.

**Task 3 · 01 `ruby-first-program`**
- **Chapters:**
  1. a first script (`ruby hello.rb`, `puts`, string interpolation with `#{}`), and `irb` for trying things (shown, not run);
  2. `puts` vs `p` vs `pp`: what each prints for strings, `nil` and arrays, and why `p` is the debugging tool;
  3. reading an uncaught exception: the message, the class in parentheses, the `error_highlight` underline, the backtrace (run mode with stderr);
  4. failing properly: `warn` and `$stderr.puts`, `exit 1`, `abort("...")`, and what the shell sees (`echo $?` shown);
  5. extra: the `# frozen_string_literal: true` magic comment as a first look (island 2 goes deep), and `ruby -w` warnings.
- **Traps:** an error printed with `puts` and exit code 0. **Incidents:** a cron script that "succeeded" while printing an error; a deploy check that read stdout and missed the warning on stderr.
- **See it in:** no Lambdaria link. Compare: `crates/server/src/main.rs`, where a failed start returns an error and a non-zero exit code.
- **Reference:** Ruby docs "Kernel" (`puts`, `p`, `warn`, `exit`, `abort`); Ruby docs "Exceptions" (`exceptions.rdoc`); the `error_highlight` gem docs.

**Task 4 · 02 `ruby-objects-and-values`**
- **Chapters:**
  1. everything is an object: `5.times`, `3.14.round`, `nil.to_a`, `.class` and `.ancestors` on literals;
  2. truthiness: only `nil` and `false` are falsy (`0` and `""` are truthy), and `&.` (safe navigation) with its limits;
  3. numbers: `Integer` grows without overflow (a big factorial printed), `Float` and `0.1 + 0.2`, `Rational` (`3r`) and `Integer#fdiv`, integer division;
  4. symbols vs strings, and equality: `==`, `equal?` (same object), `eql?` (used by `Hash`), and `===` named for later;
  5. extra: `BigDecimal` as a bundled gem for money (the core's money chapter goes deep), and `Comparable` as a first look.
- **Traps:** a check `if count` that is true for `0`. **Incidents:** a discount of 0 treated as "no discount set" in another language's port; a total off by a cent from summing `Float`s.
- **See it in:** no Lambdaria link. Compare: checked tile math in `crates/shared/src/path.rs`, where Rust's fixed-size integers can overflow and Ruby's cannot.
- **Reference:** Ruby docs "Integer", "Float", "Rational", "Symbol"; Ruby docs "Object" (`==`, `equal?`, `eql?`).
- **Prerequisite:** Task 3.

**Task 5 · 03 `ruby-methods-and-arguments`**
- **Chapters:**
  1. `def`, the last expression as the return value, explicit `return` for early exit, parentheses optional (and when to keep them);
  2. arguments: positional with defaults, keyword arguments, required keywords, and the `ArgumentError` messages, with Ruby 4.0's code snippet in them;
  3. `*args`, `**opts`, `...` forwarding, `*nil` (Ruby 4.0: no longer calls `nil.to_a`), and destructuring a returned array;
  4. naming conventions: `?` for predicates, `!` for the dangerous twin, `=` for setters; guard clauses;
  5. extra: `method(:name)`, `define_method` named for island 2, and endless methods (`def area = w * h`).
- **Traps:** two boolean positional arguments swapped at a call. **Incidents:** a call that passed a hash where keywords were expected after an upgrade; a `!` method that mutated a caller's array.
- **See it in:** no Lambdaria link.
- **Reference:** Ruby docs "Methods" (`syntax/methods.rdoc`), "Calling Methods" (`syntax/calling_methods.rdoc`); Ruby 4.0 NEWS, "Language changes".
- **Prerequisite:** Task 4.

**Task 6 · 04 `ruby-control-flow-and-pattern-matching`**
- **Chapters:**
  1. `if`, `unless`, `elsif`, statement modifiers (`return if ...`), `case`/`when` with `===` on classes, ranges and regexps;
  2. loops: `while`, `until`, `loop` with `break` and `next`, ranges (`1..`, `...`), and why idiomatic Ruby loops with iterators (island 3);
  3. `case`/`in`: array, hash and find patterns, `=> name` bindings, the pin `^`, guards with `if`, and `NoMatchingPatternError`;
  4. one-line patterns (`=>` and `in`), pattern matching on JSON-shaped hashes, and Ruby 4.0's leading `&&`/`||` lines;
  5. extra: `deconstruct` and `deconstruct_keys` on your own classes (island 2 returns to it with `Data`).
- **Traps:** a pattern that binds a new variable instead of comparing with an existing one (missing `^`). **Incidents:** a webhook handler whose `case` had no `else` and silently ignored a new event type; a `case`/`in` that raised `NoMatchingPatternError` in production.
- **See it in:** no Lambdaria link. Compare: Rust's `match` on `ClientMsg` in `crates/server/src/ws.rs`, where a missing arm does not compile.
- **Reference:** Ruby docs "Control Expressions" (`syntax/control_expressions.rdoc`), "Pattern matching" (`syntax/pattern_matching.rdoc`).
- **Prerequisite:** Task 5.

**Task 7 · boss `ruby-silent-nil`.** It requires Tasks 3–6.

#### Island 2 · `ruby-object-model`

**Delivery:** Tasks 8–12 ship together as one PR pair.

**Task 8 · 01 `ruby-classes-and-objects`**
- **Chapters:**
  1. `class`, `initialize`, instance variables, `attr_reader`/`attr_accessor`, and why plain getters are not idiomatic;
  2. visibility: `private`, `protected`, `private attr_writer`; class methods with `self.` and the `self` that changes with context;
  3. `to_s` vs `inspect`, and equality for your own class: `==`, `eql?` and `hash` together, so objects work as `Hash` keys;
  4. value objects: `Struct` vs `Data.define` (immutable, keyword constructors, pattern matching with `deconstruct_keys`);
  5. extra: duck typing and `respond_to?`, and conversion protocols (`to_s` vs `to_str`, `Integer("x")` vs `"x".to_i`).
- **Traps:** an object used as a hash key that defines `==` but not `eql?`/`hash`. **Incidents:** duplicated rows from a `uniq` on objects without `hash`; a `"12abc".to_i` that silently parsed 12 from user input.
- **See it in:** no Lambdaria link. Compare: `#[derive(PartialEq, Eq, Hash)]` on the types of `crates/shared/src/content.rs`.
- **Reference:** Ruby docs "Class", "Data", "Struct", "Object" (`hash`, `eql?`); Ruby docs "Implicit and Explicit Conversion" (`implicit_conversion.rdoc`).
- **Prerequisite:** Task 5.

**Task 9 · 02 `ruby-modules-and-mixins`**
- **Chapters:**
  1. modules as namespaces (`Cobranca::Fatura`), constants and `::`;
  2. mixins: `include` adds instance methods, `extend` adds them to one object or class; `ancestors` printed;
  3. `prepend` and `super`: wrapping a method (a logging module), and the lookup order printed before and after;
  4. earning behavior by one method: `Comparable` from `<=>`, `Enumerable` from `each` (named for island 3);
  5. extra: refinements (`refine`/`using`) as a scoped alternative to reopening a class, and `module_function`.
- **Traps:** two mixins defining the same method, and the one that wins by order. **Incidents:** a gem update that added a method with the same name as an app's mixin; a `prepend` that skipped `super` and broke callbacks.
- **See it in:** no Lambdaria link. Compare: traits in the C1 master `rust-generics-traits`, where a trait is implemented per type and conflicts are compile errors.
- **Reference:** Ruby docs "Module" (`include`, `prepend`, `extend`, `ancestors`), "Refinements" (`syntax/refinements.rdoc`), "Comparable".
- **Prerequisite:** Task 8.

**Task 10 · 03 `ruby-metaprogramming`**
- **Chapters:**
  1. sending messages: `send` vs `public_send`, and why `send` with user input is a security hole;
  2. `define_method`: generating similar methods from a list (each one shown next to its plain-Ruby version);
  3. `method_missing` with `respond_to_missing?`, and its cost (a slower lookup, harder errors);
  4. singleton classes and `class << self`, hooks (`included`, `inherited`), and a tiny `has_many`-like class macro, the way Rails DSLs work;
  5. extra: monkey patching and why it hurts; `Ruby::Box` (Ruby 4.0, experimental) as an idea for isolating patched code.
- **Traps:** `send(params[:action])` (`nature = "security"`). **Incidents:** a patched `String` method in one gem that broke another; a `method_missing` that swallowed typos and returned `nil`.
- **See it in:** no Lambdaria link. Compare: Rust's `macro_rules!` and derive macros (the `#[derive(...)]` lines of `crates/shared/src/content.rs`), which generate code at compile time instead of run time.
- **Reference:** Ruby docs "BasicObject" (`method_missing`, `instance_eval`), "Module" (`define_method`), "Object" (`public_send`, `respond_to_missing?`), "Ruby::Box"; Ruby 4.0 NEWS, "Ruby::Box".
- **Prerequisite:** Task 9.

**Task 11 · 04 `ruby-mutability-and-frozen-objects`**
- **Chapters:**
  1. variables hold references: two names, one string; `<<` changes it for both, `+=` makes a new one (printed);
  2. `dup` vs `clone` (frozen state and singleton methods), shallow copies of nested arrays and hashes, and a deep copy when needed;
  3. `freeze`, `frozen?`, `FrozenError`; frozen string literals and chilled strings (the warning a literal mutation prints, run with `-W:deprecated`);
  4. strings in memory: encodings, `length` vs `bytesize` on a PT word with accents, `force_encoding` vs `encode`, invalid bytes;
  5. extra: immediates (`Integer`, `Symbol`, `nil`, `true`), symbols never collected when made from user input in old Rubies, and `Ractor.make_shareable` for deep freezing (island 5 uses it).
- **Traps:** a method that appends to an argument array the caller still uses. **Incidents:** a default config hash mutated by one request and seen by the next; truncated names from slicing bytes instead of characters.
- **See it in:** no Lambdaria link. Compare: Rust's ownership and borrowing (the C1 masters `rust-ownership-moves` and `rust-borrowing`), where shared mutation is checked by the compiler.
- **Reference:** Ruby docs "Object" (`dup`, `clone`, `freeze`), "String" (`bytesize`, `encode`, `force_encoding`), "Encoding"; Ruby docs "Comments" (`syntax/comments.rdoc`, magic comments).
- **Prerequisite:** Task 8.

**Task 12 · boss `ruby-monkey-patcher`.** It requires Tasks 8–11.

#### Island 3 · `ruby-blocks-and-collections`

**Delivery:** Tasks 13–17 ship together as one PR pair.

**Task 13 · 01 `ruby-arrays-hashes-and-sets`**
- **Chapters:**
  1. arrays: literals and `%w[]`, indexing with negatives and ranges, `push`/`pop`/`shift`/`unshift`, `first`/`last`, `compact`, `flatten`;
  2. hashes: insertion order, symbol vs string keys, `fetch` with a default or a block, `dig`, `transform_values`, `to_h` with a block;
  3. defaults: `Hash.new(0)` for counters, and the shared-object trap of `Hash.new([])` vs the block form `Hash.new { |h, k| h[k] = [] }` (printed);
  4. `Set`: a core class in Ruby 4.0, its new `inspect`, membership in constant time, `Array#include?` on a big list vs `Set#include?` counted as comparisons;
  5. extra: frozen collections as constants, and `Array.new(3, [])` sharing one inner array.
- **Traps:** `Hash.new([])` with `<<`. **Incidents:** every user sharing one cart list; a report keyed by `"id"` in one place and `:id` in another, half empty.
- **See it in:** no Lambdaria link. Compare: `BTreeMap` and `BTreeSet` in `crates/shared/src/progress.rs`.
- **Reference:** Ruby docs "Array", "Hash", "Set"; Ruby 4.0 NEWS, "Set".
- **Prerequisite:** Task 11.

**Task 14 · 02 `ruby-blocks-procs-and-lambdas`**
- **Chapters:**
  1. blocks: `yield`, block parameters, `block_given?`, and returning an enumerator when no block is given (named for Task 16);
  2. `&block` to capture a block as a `Proc`; `it` (Ruby 3.4) and `_1`; `&:upcase` and `Symbol#to_proc`;
  3. `Proc` vs `lambda`: arity checks and what `return` does inside each (printed);
  4. closures: a block captures local variables, a counter built from a lambda, and `method(:name)` as a callable;
  5. extra: the block form for resources (`File.open` with a block, inside `Dir.mktmpdir`), named for island 4.
- **Traps:** a `return` inside a `Proc` that leaves the enclosing method. **Incidents:** a callback list that kept stale data through a closure; a `LocalJumpError` from a proc called after its method returned.
- **See it in:** no Lambdaria link. Compare: closures and `Fn` traits in the C1 master `rust-iterators-closures`.
- **Reference:** Ruby docs "Proc", "Methods" (blocks), "Calling Methods" (block arguments); Ruby docs "Kernel" (`lambda`, `block_given?`).
- **Prerequisite:** Task 5.

**Task 15 · 03 `ruby-enumerable`**
- **Chapters:**
  1. the transformers: `map`, `select`/`reject`, `filter_map`, `flat_map`, `compact`;
  2. the reducers: `reduce`/`inject`, `sum`, `count`, `min_by`/`max_by`, `tally`, `group_by`, `partition`;
  3. building results: `each_with_object` vs mutating inside `map`, `each_slice`, `each_cons`, `zip`, `sort_by`, `uniq` with a block;
  4. your own collection: `include Enumerable` and one `each`, then every method works (printed), with `Comparable` elements for `sort`/`min`;
  5. extra: `sum` on floats (Kahan summation) and why `reduce(:+)` differs.
- **Traps:** `map` used for side effects that returns an array of `nil`. **Incidents:** a report that summed prices with `reduce` on an empty list and got `nil`; a `group_by` that grouped by a mutable key.
- **See it in:** no Lambdaria link. Compare: iterator adapters in Rust (`crates/content/src/run/mod.rs` normalization chains).
- **Reference:** Ruby docs "Enumerable", "Array" (`sum`), "Comparable".
- **Prerequisite:** Task 14.

**Task 16 · 04 `ruby-enumerators-and-lazy`**
- **Chapters:**
  1. external iteration: `each` without a block returns an `Enumerator`; `next`, `peek`, `StopIteration`, `rewind`;
  2. writing a method that returns `to_enum(:each_x) { size }` when no block is given;
  3. endless and generated sequences: `Enumerator.new` with a yielder, `Enumerator.produce`, `loop` ending on `StopIteration`;
  4. `lazy`: `map`/`select`/`first(n)` on a big or endless source without intermediate arrays (elements processed counted and printed), `eager`;
  5. extra: `with_index`, `each_with_index` and `Enumerator::Chain` (`+`).
- **Traps:** calling `to_a` on an endless enumerator. **Incidents:** a CSV export that loaded every row into memory before writing; a job that hung on `.select { ... }.first` over an endless stream without `lazy`.
- **See it in:** no Lambdaria link. Compare: Rust's lazy iterators, where nothing runs until a consumer (`collect`) pulls.
- **Reference:** Ruby docs "Enumerator", "Enumerator::Lazy", "Enumerator::Yielder".
- **Prerequisite:** Task 15.

**Task 17 · boss `ruby-shared-default`.** It requires Tasks 13–16.

#### Island 4 · `ruby-errors`

**Delivery:** Tasks 18–21 ship together as one PR pair.

**Task 18 · 01 `ruby-exceptions`**
- **Chapters:**
  1. `raise` and `rescue` with a class, `rescue => e`, `e.message` and `e.class`, `else` and `ensure` in order (printed);
  2. the hierarchy: `Exception` → `StandardError` → yours; what a bare `rescue` catches, and why `rescue Exception` also catches `Interrupt` and `SystemExit`;
  3. method-level `rescue` (no `begin`), rescuing several classes, and `retry` with a counter;
  4. reading `NoMethodError: undefined method 'x' for nil` with `error_highlight`, and finding where the `nil` came from;
  5. extra: `full_message`, `backtrace_locations`, and `raise` with no arguments inside `rescue`.
- **Traps:** `rescue Exception` around a loop. **Incidents:** a worker that could not be stopped with Ctrl-C; a `rescue` with `nil` as the fallback that hid a typo for weeks.
- **See it in:** no Lambdaria link. Compare: `Result` and `?` in Lambdaria's Rust (`crates/server/src/config.rs`), where errors are values.
- **Reference:** Ruby docs "Exceptions" (`exceptions.rdoc`), "Exception", "StandardError"; Ruby docs "Control Expressions" (`begin`/`rescue`).
- **Prerequisite:** Task 6.

**Task 19 · 02 `ruby-custom-errors-and-retries`**
- **Chapters:**
  1. a library's error tree: `class Cobranca::Erro < StandardError` and its children, so callers can rescue one class;
  2. `cause`: raising a domain error inside `rescue` keeps the original (both printed), and `detailed_message` for extra context;
  3. retries with a limit and exponential backoff (the waits computed and printed, not slept), and which errors are worth retrying;
  4. exceptions vs result values: a `Data` result for expected outcomes (`Resultado.new(ok:, valor:, erro:)`), `catch`/`throw` for leaving nested loops;
  5. extra: why `Timeout.timeout` around I/O can leave a connection half-used, and what to use instead (the library's own timeouts).
- **Traps:** a `retry` without a limit. **Incidents:** a payment retried on a validation error that could never succeed; an API client whose errors all surfaced as `RuntimeError` with no class to rescue.
- **See it in:** no Lambdaria link. Compare: the error enums written by hand in `crates/content/src/error.rs`.
- **Reference:** Ruby docs "Exception" (`cause`, `detailed_message`), "Kernel" (`catch`, `throw`), "Timeout".
- **Prerequisite:** Task 18.

**Task 20 · 03 `ruby-ensure-and-resources`**
- **Chapters:**
  1. the block form: `File.open(path) { ... }` closes on any exit; writing your own `with_conexao` method with `yield` and `ensure`;
  2. `ensure` order and a `return` inside `ensure` that swallows the exception (shown, and why not to);
  3. exits: `exit`, `exit!`, `abort`, `at_exit` handlers, `SystemExit` and `Interrupt`, and `Signal.trap("TERM")` as a first look (island 8 returns to it);
  4. logging errors with context: `Logger` with a formatter, one line per failure with the ids that matter, then re-raise;
  5. extra: `ObjectSpace::WeakMap` and finalizers named for island 8, and why finalizers are not a resource strategy.
- **Traps:** a file opened without a block and not closed on the error path. **Incidents:** "too many open files" in a batch job; a log line "error" with no id that nobody could trace.
- **See it in:** no Lambdaria link. Compare: `Drop` and RAII in Lambdaria's Rust (C1 master `rust-ownership-moves`).
- **Reference:** Ruby docs "File", "IO", "Kernel" (`at_exit`, `exit!`), "Signal", "Logger".
- **Prerequisite:** Task 19.

**Task 21 · boss `ruby-swallowed-exception`.** It requires Tasks 18–20.

#### Island 5 · `ruby-concurrency`

**Delivery:** Tasks 22–26 ship together as one PR pair.

**Task 22 · 01 `ruby-threads-and-the-gvl`**
- **Chapters:**
  1. `Thread.new`, `join`, `value`; the program does not wait for threads it does not join; `report_on_exception`;
  2. the GVL: one thread runs Ruby code at a time, and blocking I/O releases it; facts printed as counts, never times (how many waits overlapped, from a shared counter read after `join`);
  3. races still happen: `@saldo += valor` is read, add, write, and a thread switch can land in between (a fixture designed to show it every time, with `Thread.pass`), fixed with `Mutex#synchronize`;
  4. `Queue` and `SizedQueue`: producer and consumer, closing a queue, backpressure;
  5. extra: thread-unsafe memoization with `||=`, and `ConditionVariable` as an idea.
- **Traps:** a lazily built shared cache with `||=` across threads. **Incidents:** a counter that lost increments under Puma's threads; a thread that died silently with an exception and left work undone.
- **See it in:** no Lambdaria link. Compare: `Arc<Mutex<_>>` in the C1 master `rust-threads-send-sync`: shared mutation without a lock or an atomic does not compile.
- **Reference:** Ruby docs "Thread", "Thread::Mutex", "Thread::Queue", "Thread::SizedQueue".
- **Prerequisite:** Task 20.

**Task 23 · 02 `ruby-fibers-and-async`**
- **Chapters:**
  1. `Fiber.new`, `resume`, `Fiber.yield`: cooperative switching, printed step by step;
  2. the fiber scheduler: how `Fiber.set_scheduler` makes blocking I/O yield, and the `async` gem as the scheduler most code uses;
  3. `Async` tasks on a loopback server: many waits in one thread, `Async::Barrier` to wait for all, `Async::Semaphore` to bound them;
  4. timeouts and cancellation: `task.with_timeout`, stopping a task, and cleanup in `ensure`;
  5. extra: fibers vs threads (thousands of fibers, blocking C extensions), and `async-websocket` as an idea for real-time (the core's real-time chapter uses it).
- **Traps:** a blocking call without scheduler support inside an `Async` task. **Incidents:** an HTTP fan-out that ran one request at a time because the client library blocked; an unbounded fan-out that hit a rate limit.
- **See it in:** no Lambdaria link. Compare: Tokio tasks in `crates/server/src/ws.rs`, Rust's cooperative async on a scheduler.
- **Reference:** Ruby docs "Fiber", "Fiber::Scheduler"; the `async` gem docs (getting started, tasks, barriers, semaphores).
- **Prerequisite:** Task 22.

**Task 24 · 03 `ruby-ractors`**
- **Chapters:**
  1. `Ractor.new` with its own GVL: CPU work in parallel, and the isolation rule (a block cannot capture outer variables, the error printed);
  2. what can be shared: frozen deep values, `Ractor.make_shareable`, and copying vs moving an object into a Ractor;
  3. communication with `Ractor::Port` (Ruby 4.0): `send`/`<<`, `receive`, `close`; `Ractor#join` and `#value` to wait;
  4. limits: the experimental status, libraries that are not Ractor-safe, global state, and when to use processes instead;
  5. extra: how Ractors relate to Puma workers (processes) and to the GVL, as a map of Ruby's three concurrency tools.
- **Traps:** a constant holding a mutable hash read from a Ractor. **Incidents:** a parallel import that crashed because a gem kept global state; a Ractor pipeline that hung on an unclosed port.
- **See it in:** no Lambdaria link. Compare: `Send` and `Sync` in Rust, which decide at compile time what may cross threads.
- **Reference:** Ruby docs "Ractor", "Ractor::Port", "Ractor - Ruby's Actor-like concurrent abstraction" (`ractor.md`); Ruby 4.0 NEWS, "Ractor".
- **Prerequisite:** Task 22.

**Task 25 · 04 `ruby-background-jobs`**
- **Chapters:**
  1. why jobs: moving slow work out of the request, and what a job system promises (at-least-once delivery);
  2. Active Job: a job class, `perform_later` with the test adapter, enqueued jobs inspected and performed (printed), `retry_on` with backoff and `discard_on`;
  3. idempotent jobs: an idempotency key in PostgreSQL, so a job run twice charges once (printed rows);
  4. a job table in PostgreSQL with `FOR UPDATE SKIP LOCKED` and two workers (sequential in the example, so the output is fixed), plus `concurrent-ruby` thread pools;
  5. extra: Sidekiq's model (Redis, threads, LGPL) and Solid Queue's (PostgreSQL, Rails 8 default) as ideas, and graceful shutdown of workers.
- **Traps:** a job that sends an email and then fails, so the retry sends it again. **Incidents:** a double charge after a worker restart; a queue that grew for hours because a poison job kept failing.
- **See it in:** no Lambdaria link. Compare: the core master on idempotency, if the player has it (the `idempotency-key` technique).
- **Reference:** the Rails Guides, "Active Job Basics"; PostgreSQL docs, "SELECT", section "The Locking Clause"; the `concurrent-ruby` docs ("Thread Pools").
- **Prerequisite:** Task 22.

**Task 26 · boss `ruby-gvl-believer`.** It requires Tasks 22–25.

#### Island 6 · `ruby-backend`

**Delivery:** Tasks 27–31 ship together as one PR pair.

**Task 27 · 01 `ruby-rack`**
- **Chapters:**
  1. the Rack contract: an object with `call(env)` returning `[status, headers, body]`, called with `Rack::MockRequest` (printed);
  2. Rack 3 rules: lowercase header names, body as an enumerable, `Rack::Request` and `Rack::Response` helpers;
  3. middleware: a class that wraps an app (timing as a header with a fixed value, request id, auth), `Rack::Builder` and the order of `use`;
  4. testing with `Rack::Test` (`get`, `post`, `last_response`), and a body size limit middleware (413 printed);
  5. extra: `config.ru` and Puma (shown, not run), and how Rails and every other framework sit on Rack.
- **Traps:** a middleware that reads the whole body without a limit. **Incidents:** an out-of-memory crash from a huge upload; a header check that failed after the Rack 3 upgrade because of uppercase names.
- **See it in:** no Lambdaria link. Compare: Axum layers (`middleware::from_fn_with_state`) in `crates/server/src/lib.rs`.
- **Reference:** the Rack docs, "SPEC"; the `rack-test` docs; the Puma docs (README, configuration).
- **Prerequisite:** Task 14.

**Task 28 · 02 `ruby-rails-routing-and-controllers`**
- **Chapters:**
  1. the single-file Rails app: `Rails::Application`, `routes.draw`, one controller, called with `Rack::Test` (printed status and body);
  2. routing: `resources`, the seven REST actions, `only:`, nested routes, `rails routes` (shown) and what it would print;
  3. controllers: `params`, strong parameters (`params.expect` in Rails 8), `render json:` with status codes, `head :no_content`;
  4. errors: `rescue_from ActiveRecord::RecordNotFound` to a 404, `ActionController::ParameterMissing` to a 400, and convention over configuration;
  5. extra: a full Rails app's folders and autoloading with Zeitwerk (tree shown), and CSRF protection as an idea for HTML forms.
- **Traps:** `Model.new(params[:pedido])` without strong parameters (`nature = "security"`). **Incidents:** a user who made themselves admin through mass assignment; a 500 page for a missing record that should have been a 404.
- **See it in:** no Lambdaria link. Compare: Axum routes in `crates/server/src/lib.rs`.
- **Reference:** the Rails Guides, "Rails Routing from the Outside In", "Action Controller Overview".
- **Prerequisite:** Task 27.

**Task 29 · 03 `ruby-active-record`**
- **Chapters:**
  1. Active Record without Rails: `establish_connection` from `DATABASE_URL`, a schema defined in code (`ActiveRecord::Schema.define`), a model, `create` and `find`;
  2. validations and the database constraint behind each (`validates :email, uniqueness: true` plus a unique index, and the race the index catches);
  3. the query interface: `where` with hashes and placeholders, `order`, `limit`, scopes, `to_sql` printed; string interpolation in `where` as SQL injection;
  4. transactions: `transaction do ... end`, rollback on exception, `lock` for a row (`SELECT ... FOR UPDATE` shown by `to_sql`), and `find` vs `find_by` (exception vs `nil`);
  5. extra: migrations in a Rails app (`bin/rails db:migrate`, shown) and reversible changes.
- **Traps:** `where("nome = '#{nome}'")` (`nature = "security"`). **Incidents:** duplicated accounts despite a uniqueness validation; a transfer that debited without crediting because the transaction was outside the method.
- **See it in:** no Lambdaria link. Compare: `sqlx` queries with bind parameters in `crates/server/src/`, and the migrations in `crates/server/migrations/`.
- **Reference:** the Rails Guides, "Active Record Basics", "Active Record Validations", "Active Record Query Interface", "Active Record Migrations"; the `pg` gem docs.
- **Prerequisite:** Task 28.

**Task 30 · 04 `ruby-n-plus-one`**
- **Chapters:**
  1. counting queries with `ActiveSupport::Notifications.subscribe("sql.active_record")`: the count printed, never the time;
  2. the N+1: listing orders with their customer, 1 + N queries (printed count), and `includes` bringing it to 2;
  3. `preload` vs `eager_load` vs `includes` (the SQL of each printed), and `strict_loading` raising on a lazy load;
  4. reading less: `pluck`, `select`, `exists?`, `find_each` in batches, counter caches;
  5. extra: an index for the foreign key and `EXPLAIN` (the plan's node types printed, without costs).
- **Traps:** a `.count` inside a loop over records. **Incidents:** a page that made 1,200 queries after a new column was shown; a nightly job that loaded a whole table with `all.each`.
- **See it in:** no Lambdaria link. Compare: the core master `orm-jpa-n1` (the same problem in JPA).
- **Reference:** the Rails Guides, "Active Record Query Interface" (eager loading, `find_each`), "Active Record Associations" (counter cache), "Active Support Instrumentation".
- **Prerequisite:** Task 29.

**Task 31 · boss `ruby-query-hydra`.** It requires Tasks 27–30.

#### Island 7 · `ruby-testing-and-tooling`

**Delivery:** Tasks 32–36 ship together as one PR pair.

**Task 32 · 01 `ruby-gems-and-bundler`**
- **Chapters:**
  1. what a gem is (code, a version, dependencies), `require` and the load path, default vs bundled gems (and why Ruby 4.0 asks you to declare `bigdecimal`);
  2. `Gemfile` and `Gemfile.lock` (shown): `~>` constraints, groups, `bundle install` vs `bundle update` (shown, not run);
  3. reproducible installs: `CHECKSUMS` and `PLATFORMS` in the lock (Bundler 4), `.ruby-version`, and `bundle exec` so the lock's versions are the ones loaded (a `Gem.loaded_specs` version printed under Bundler);
  4. the supply chain: typosquatting, `bundler-audit` and advisories as ideas, reviewing a gem before adding it;
  5. extra: a gem's own layout (`.gemspec`, `lib/`, a version constant; tree shown) and semantic versioning.
- **Traps:** an app that runs `rspec` without `bundle exec` and loads another version. **Incidents:** a deploy that picked a different gem version than CI because the lock was not committed; a typo-named gem that stole environment variables.
- **See it in:** no Lambdaria link. Compare: `Cargo.lock` at the root of the repository and `--locked` on the content check (`cargo run -p lambdaria-content --locked`) in `.github/workflows/ci.yml`.
- **Reference:** the Bundler docs ("Gemfile", "bundle install", "bundle lock"); the RubyGems guides ("What is a gem?", "Patterns"); Ruby 4.0 NEWS, "Stdlib updates".
- **Prerequisite:** Task 3.

**Task 33 · 02 `ruby-minitest`**
- **Chapters:**
  1. `Minitest::Test`, `test_` methods, `assert_equal` and its message on failure (a failing test shown);
  2. `setup`/`teardown`, `assert_raises`, `assert_in_delta`, `refute_*`;
  3. random order and the seed: the `Run options: --seed` line, an order-dependent test that fails with one seed (two runs with two seeds shown), and the fix;
  4. stubs and fakes with plain objects and duck typing, `Minitest::Mock` as an idea;
  5. extra: the spec syntax (`describe`/`it`) inside Minitest, and running one test by name.
- **Traps:** a test that relies on another test's side effect. **Incidents:** a suite that failed only on Fridays in CI because of a seed; a test that passed because it asserted on the stub's own return value.
- **See it in:** no Lambdaria link. Compare: `#[test]` functions in `crates/shared/src/account.rs`.
- **Reference:** the Minitest docs (`Minitest::Assertions`, `Minitest::Test`).
- **Prerequisite:** Task 32.

**Task 34 · 03 `ruby-rspec`**
- **Chapters:**
  1. `describe`, `context`, `it`, `expect(...).to eq`, and the documentation formatter;
  2. `let` vs `let!` vs `before`, and matchers: `include`, `match`, `have_attributes`, `raise_error`, `change { }.by`;
  3. test doubles: `double` vs `instance_double` (verifying: a renamed method fails the spec, shown), `allow`/`expect(...).to receive`;
  4. time and flakiness: an injected clock instead of `sleep` or `Time.now`, `aggregate_failures`, order dependence;
  5. extra: request specs for a Rack app with `Rack::Test`, and shared examples.
- **Traps:** a plain `double` that keeps passing after the real method was renamed. **Incidents:** a flaky spec that slept 1 second and failed on a busy runner; a suite whose specs passed alone and failed together.
- **See it in:** no Lambdaria link.
- **Reference:** the RSpec docs (`rspec-core`, `rspec-expectations`, `rspec-mocks`: "Verifying doubles").
- **Prerequisite:** Task 33.

**Task 35 · 04 `ruby-rubocop-and-types`**
- **Chapters:**
  1. RuboCop: departments (Lint, Style, Layout, Metrics), an offense report (lint mode), and the difference between a Lint bug and a Style preference;
  2. `.rubocop.yml`: `TargetRubyVersion`, `NewCops`, disabling a cop with a reason, inline disables and why to avoid them; autocorrect (`-a`, shown);
  3. `ruby -w` warnings and the Prism parser: unused variables, shadowing, ambiguous arguments (run mode with `-w`);
  4. types as an idea: RBS signatures (shown), type checkers, and where they help in a Ruby service;
  5. extra: a CI pipeline for a Ruby service (`bundle exec rubocop`, `rspec`, `bundler-audit`), shown as YAML.
- **Traps:** a `Lint/` offense silenced with an inline disable that hid a bug. **Incidents:** an unused variable that was really a misspelled one; a style war in review that a shared config would have ended.
- **See it in:** no Lambdaria link. Compare: `cargo clippy --all-targets -- -D warnings` in `.github/workflows/ci.yml`.
- **Reference:** the RuboCop docs ("Basic usage", "Configuration", the Lint department); Ruby docs "Prism"; the RBS docs (syntax).
- **Prerequisite:** Task 32.

**Task 36 · boss `ruby-flaky-spec`.** It requires Tasks 32–35.

#### Island 8 · `ruby-runtime`

**Delivery:** Tasks 37–41 ship together as one PR pair.

**Task 37 · 01 `ruby-vm-and-jit`**
- **Chapters:**
  1. from source to bytecode: Prism parses, YARV runs; `RubyVM::InstructionSequence.compile("a + b").disasm` printed and read line by line;
  2. inline caches and object shapes: why setting instance variables in the same order in `initialize` matters (shapes counted where the release exposes it, otherwise explained);
  3. YJIT: `--yjit` and `RubyVM::YJIT.enable`, `RubyVM::YJIT.enabled?` printed, and what a JIT can and cannot speed up;
  4. ZJIT (Ruby 4.0, experimental, written in Rust) as an idea, and why production stays on YJIT for now;
  5. extra: the cost of `method_missing` and `send` for the VM, tying back to island 2.
- **Traps:** objects whose instance variables are set in varying order in a hot path. **Incidents:** a deploy that forgot to enable YJIT and lost its CPU headroom; a "faster" metaprogrammed method that was slower than the plain one.
- **See it in:** no Lambdaria link. Compare: Rust compiles ahead of time (`cargo build --release`), so there is no JIT and no warm-up.
- **Reference:** Ruby docs "RubyVM::InstructionSequence", "RubyVM::YJIT", "YJIT" (`yjit.md`), "ZJIT" (`zjit.md`); Ruby 4.0 NEWS, "JIT".
- **Prerequisite:** Task 10.

**Task 38 · 02 `ruby-memory-and-gc`**
- **Chapters:**
  1. objects in slots and heaps, `ObjectSpace.count_objects` before and after creating objects (deltas printed after `GC.start`);
  2. generational and incremental GC, `GC.stat` keys (`minor_gc_count`, `major_gc_count`, `total_allocated_objects`) as deltas, and `GC.compact`;
  3. leaks in a GC language: a class-level array that only grows, a global cache without a bound (retained objects counted), and `ObjectSpace::WeakMap`/`WeakKeyMap` for caches keyed by objects;
  4. memory outside the GC: strings' malloc'd buffers, `MALLOC_ARENA_MAX` and jemalloc as ideas, and why RSS does not drop after GC;
  5. extra: GC tuning variables (`RUBY_GC_HEAP_GROWTH_FACTOR` and friends) as ideas, with the warning that defaults are usually right.
- **Traps:** a memoized hash on a class that grows per request. **Incidents:** a Puma worker that grew to 2 GB in a day; a cache keyed by request objects that kept every request alive.
- **See it in:** no Lambdaria link. Compare: Rust frees at the end of scope (`Drop`), with no collector.
- **Reference:** Ruby docs "GC", "ObjectSpace", "ObjectSpace::WeakMap", "ObjectSpace::WeakKeyMap".
- **Prerequisite:** Task 37.

**Task 39 · 03 `ruby-allocations-and-profiling`**
- **Chapters:**
  1. measure first: allocations as a fact, counted with `GC.stat(:total_allocated_objects)` around a block (printed);
  2. `memory_profiler`: allocated and retained objects by class and by line, reduced to the stable lines;
  3. cheaper code by counts: frozen string literals, `each_with_object` vs chained `map`/`select`, `String#<<` vs `+`, symbols vs strings as hash keys (each before and after);
  4. timing as an idea: `Benchmark.realtime` and `benchmark-ips` output shown as `text` (never recorded), and why lessons print counts, not times;
  5. extra: sampling profilers (stackprof, rbspy) and flame graphs as ideas.
- **Traps:** an "optimization" that reduced lines but doubled allocations. **Incidents:** a JSON endpoint that allocated 40,000 strings per call; a benchmark run on a laptop that misled a capacity plan.
- **See it in:** no Lambdaria link. Compare: the counting allocator in the C1 master `rust-profiling-and-benchmarks`.
- **Reference:** Ruby docs "GC" (`stat`), "Benchmark"; the `memory_profiler` docs; the `benchmark-ips` docs.
- **Prerequisite:** Task 38.

**Task 40 · 04 `ruby-puma-in-production`**
- **Chapters:**
  1. Puma's model: workers (processes) × threads; the GVL decides how many threads help (I/O share), and `WEB_CONCURRENCY` (config shown, not run);
  2. `preload_app!` and copy-on-write: loading the app once before forking, and what breaks it (connections opened before fork);
  3. the Active Record pool: pool size equal to the thread count (the `ActiveRecord::ConnectionTimeoutError` from a smaller pool reproduced in-process with threads and a pool of 1);
  4. graceful restarts: `SIGTERM`, draining in-flight requests, `on_worker_boot`, worker memory limits and restarts;
  5. extra: YJIT and memory in production, and choosing between more threads, more workers or more machines.
- **Traps:** a database pool smaller than the thread count. **Incidents:** timeouts under load from waiting for a connection; a deploy that dropped requests because workers were killed instead of drained.
- **See it in:** no Lambdaria link. Compare: Lambdaria's server runs one process with Tokio tasks (`crates/server/src/main.rs`), and its graceful shutdown.
- **Reference:** the Puma docs (README, "Deployment engineering for Puma", "Signals"); the Rails Guides, "Configuring Rails Applications" (database pool), "Tuning Performance for Deployment".
- **Prerequisite:** Tasks 22, 29.

**Task 41 · boss `ruby-bloated-worker`.** It requires Tasks 37–40.

### Tasks 42–65 and 68–72: Ruby variants of the core (Conteúdo; QA Conteúdo)

The format already exists (ADR 035, C1 Tasks 3 and 4), so these need only Task 1 on `main`. They start after island 8's boss (Task 41) is merged, so the track is complete first (choice 6). One task is one batch of 3–5 masters of one core island, in the core's order, as one PR pair. Bound chapters come from `docs/content-tagging-c0.md`.

**Procedure (every batch):**
- [ ] **Step 1: Neutral chapters.**
  - For each Java code block of an `example` or `idea` file, add a `ruby` variant in PT and EN, with its own file name, command and deps (pin names), its real output, and notes on the same teaching lines (ADR 035: `[[chapters.files.variants]]` with `track = "ruby"`, and an info string `ruby name=<file>`).
  - The Ruby program teaches the same point, in idiomatic Ruby (Review Focus 6). It does not need the Java one's line count. PT and EN Ruby copies have the same line count as each other.
  - A Java example about a JVM-only fact (GC tuning flags, `BigDecimal` scale rules) gets the Ruby way of the same idea, not a port of the JVM API; where no Ruby counterpart teaches the point, the block gets no variant and the existing notice shows.
  - Blocks in `sql`, `yaml`, `bash` and other non-track languages are shown to every track and get no variant.
  - A core example whose needs are not in the Ruby pin table (for example a JWT gem) waits for a Dev pin PR, or uses the standard library (`OpenSSL::HMAC`, `Digest::SHA256`, `OpenSSL::KDF.pbkdf2_hmac`, `SecureRandom`) when that teaches the same point. The Tech Lead checks the batch's deps and files the pin PR before delegating the batch.
- [ ] **Step 2: Language-bound chapters.** Write a Ruby chapter variant (ADR 035: `[[chapters.variants]]`, a `# Title {track=ruby}` heading): own title, summary, idea, examples, notes and slots, about the Ruby way of doing the same thing. Examples:
  - money with `BigDecimal` (the `bigdecimal` pin) or integer cents, and `round(2, half: :even)`;
  - Active Record for the N+1 chapter (`includes`, `strict_loading`), the closest match to the Java JPA chapter;
  - `Integer` never overflows, so the rolling-hash chapter masks with `& 0xFFFF_FFFF_FFFF_FFFF` on purpose, and the bit chapters use `Integer#bit_length`, `[]` and shifts;
  - `Array`, `Hash`, `Set` and `Enumerable` for the collections chapters;
  - threads under the GVL, `Queue` and Ractors next to Java threads for the concurrency chapters.

  Its questions are new ids tagged `ruby`.
- [ ] **Step 3: Quiz.**
  - Every question, trap and incident with Java code gets a same-id `ruby` variant (ADR 035), in PT and EN, with `name` set where the file name differs.
  - A question tagged `java` only because its code is SQL, YAML or shell, and which needs no Java to answer, may have been retagged `neutral` by an earlier track. If none has reached that batch, the retag is done here, listed in the PR with its reason.
- [ ] **Step 4:** Run `run-examples --track ruby --only core/<island>` (PT and EN), `check content`, `check-quiz` (per track, no baseline writes) and `pair`.
- [ ] **Step 5: Commits.** `feat(content): core <island> <NN–NN> in Ruby` in each repository.

**Done when (every batch):**
- All three CIs are green (a core PR runs every examples job), and the per-track gap and length checks for `ruby` pass with no baseline entry.
- QA Conteúdo plays one chapter of the batch on staging as a Ruby account and as a Java account. The Ruby account sees the Ruby file names, code and questions. The Java account sees no change. Accounts of tracks that already have variants of those masters see no change either.
- QA Conteúdo reviews the `pair` sample.
- Not visual.
- If a batch's PR goes over about 30k words, the Tech Lead splits it before delegating.

| Task | Core island | Masters (NN) | Bound chapters to write in Ruby | Notes |
|---|---|---|---|---|
| 42 | Networking + AI | networking 01–03, ai 01–02 | 2 (networking 02, 03) | first batch: the Tech Lead reviews it before the next starts; `Socket` and `Net::HTTP` against loopback |
| 43 | Algorithms | 01–04 | about 7 (`algo-java`, `algo-binary-search`, `algo-memory`) | `algo-java` follows C1 open question 2; `bsearch`, no midpoint overflow in Ruby, object slots |
| 44 | Algorithms | 05–08 | about 4 | `algo-recursion`: the VM stack limit and `SystemStackError`; `algo-hash`: `Hash` and `eql?`/`hash` |
| 45 | Algorithms | 09–12 | 0 | |
| 46 | Algorithms | 13–15 | about 4 (`algo-concurrent`) | threads, `Queue` and Ractors next to Java threads |
| 47 | Algorithms | 16–17 | about 6 (`algo-rolling-hash`, `algo-collections`) | masking for 64-bit wraparound; `Array`, `Hash`, `Set` |
| 48 | Algorithms | 18–21 | 0 | |
| 49 | Algorithms | 22–25 | about 6 (`coding-bits`, `coding-practical-java`) | `Integer#[]`, `bit_length`, shifts on unbounded integers |
| 50 | Delivery | 01–05 | about 3 (`testing`, `containers-12-factor`) | `testing` uses RSpec and Minitest; containers: a slim Ruby image with `bundle install --frozen` |
| 51 | Delivery | 06–09 | 0 | |
| 52 | Data | 01–04 | about 6 (`transactions-acid`, `orm-jpa-n1`) | Active Record transactions; the Ruby N+1 chapter uses `includes` and `strict_loading` |
| 53 | Data | 05–08 | about 1 | |
| 54 | HTTP & Security | 01–05 | 0 | |
| 55 | HTTP & Security | 06–10 | 1 (`cors-csp`) | a CORS and CSP Rack middleware |
| 56 | Scale & Observability | 01–03 | 2 | `Logger` with JSON lines, `ActiveSupport::Notifications` as metrics |
| 57 | Scale & Observability | 04–06 | 1 | |
| 58 | Architecture | 01–04 | 0 | |
| 59 | Architecture | 05–08 | 1 (`real-time`) | `async-websocket` on loopback |
| 60 | Architecture | 09–11 | 0 | |
| 61 | Fintech | 01–04 | about 4 (`fin-money`) | `BigDecimal` and integer cents |
| 62 | System Design | 01–04 | 0 | |
| 63 | System Design | 05–08 | 0 | |
| 64 | Career | 01–05 | 0 | |
| 65 | Career | 06–09 | 2 (`project-service`, `project-platform`) | a Rails API service |
| 68 | Networking + AI | networking 04, ai 03–05 | 0 | `Hash` keeps insertion order, but the tokenizer breaks ties by sorted key: sort first; `format` for the printed numbers |
| 69 | Architecture | 14–17 | 0 | duck typing for the ports, `Data.define` for the values; no interface to declare |
| 70 | Architecture | 18–20 | 0 | plain polymorphism for the sealed type, so no `case/in`; durable steps as blocks |
| 71 | Data | 09–12 | 0 | `Hash` with `sort_by`; `slice_when` or `chunk_while` for the runs |
| 72 | Delivery + Scale & Observability | delivery 10, scale-observability 07–08 | 0 | hand-written doubles as small classes, no mocking library; `format` has no thousands separator, so a short helper |

**Tasks 68–72** cover the core masters with Java code that no batch above lists, because the core grew after the table was written. They keep new numbers so that no existing task changes its number; they run after Task 65 and before the close (Task 67). None of these masters has a language-bound chapter on `main` on 2026-12-24, and their Java examples use only the JDK, so no batch is expected to need a pin PR.

**No variant needed:** `http-security` 11–13, `architecture` 12–13, `career` 10–12 and `linux` 01–08 have no Java code and no question tagged `java` on `main` on 2026-12-24, so they get no variant.

The counts are read from the C0 tagging table, as in C1–C5. The Conteúdo bot confirms them at the start of each batch.

**Reference:** none (content only). The study note for these tasks points to ADR 035.

### Task 66: Ruby highlighter in the client IDE (Dev; visual: QA Lambdaria + Designer)

**Gate:** C1 Task 68 (the Rust highlighter) is merged, so the tokenizer tables and their shape are settled, and at least one other track's highlighter (C3 or C5 Task 66) has shown the pattern. It may run any time after that, in parallel with the content; nothing in C9 waits for it. Until it merges, Ruby code shows as plain text, the current behavior for unknown languages.

**Files:** `crates/client/src/ui/ide/highlight.rs` and its tests (and the module comment that lists the colored languages).

**Behavior:**
- `"ruby"` and `"rb"` map to a Ruby tokenizer: the keywords (`def`, `end`, `class`, `module`, `do`, `if`, `unless`, `case`, `when`, `in`, `rescue`, `ensure`, `yield`, `self`, `nil`, `true`, `false`, `it` is not a keyword and stays plain, ...), `#` line comments and `=begin`/`=end` blocks, single- and double-quoted strings (with `#{}` interpolation colored as code where the scanner allows, otherwise as string), heredocs (`<<~TEXT`), `%w[]` and `%i[]`, symbols (`:name`, `name:` in keyword arguments), instance and global variables (`@x`, `@@x`, `$x`), and numbers with `_`, `0x`, `0b`, `r` and `i` suffixes.
- It uses the existing token classes and colors (`Kind`), so no new color is introduced.
- The tokenizer is written as data (a keyword table and `Rules` flags), reusing the existing scanner where possible.

- [ ] **Step 1: Failing tests.**
  - `ruby_keywords`;
  - `ruby_comments_and_begin_end_blocks`;
  - `ruby_interpolated_string`;
  - `ruby_heredoc_spans_lines`;
  - `ruby_symbols_and_keyword_args`;
  - `ruby_instance_and_global_variables`;
  - `unknown_lang_stays_plain`.
- [ ] **Step 2:** Implement, then measure `gzip -9` of the release `.wasm` and state the growth in the PR (ADR 037: ceiling 1,048,576 B).
- [ ] **Step 3: Commit.** `feat(client): Ruby syntax highlighting in the IDE`

**Done when:**
- The tests pass, and the `.wasm` is within the ADR 037 ceiling, with its growth stated.
- QA Lambdaria and the Designer approve the same head. The Designer compares screenshots of one Ruby example and one Java example on staging with the M3 IDE reference. If the diff fits the lean-review rule (about 50 lines, client only), QA is skipped and only the Designer reviews, and the PR says so.

**Rust Book:** ch. 6, 8, 13.

### Task 67: Close C9 (Conteúdo for the docs PR; QA Conteúdo runs the checklist)

**Gate:** every core batch (Tasks 42–65 and 68–72) is merged. A core master with Java code that joined the core since then and is in no batch gets one first.

**Files:**
- Create `docs/manual-tests/c9-ruby-track.md`, the checklist below, rerun by QA Conteúdo whenever Ruby content changes.
- Update `content/README.md` (tree), `CHANGELOG.md`, `AGENTS.md` (if the layout table names tracks) and `docs/adr/README.md` (if the ADR 034 row text changed).
- Update `docs/superpowers/plans/2026-12-03-roadmap.md`: row 7 gains "C9 · Ruby: done", and links the manual test.

**Staging checklist (QA Conteúdo, on the recorded SHA):**
- `/health` shows `"content":"ok"` with the new version.
- The catalog shows the Ruby tab with 8 islands in PT and in EN. Island 1 is open and islands 2–8 are locked for a new account.
- **A guest**, in PT and in EN:
  - plays a `ruby-fundamentals` chapter with a trap, an incident and every question type;
  - keeps it after a reload;
  - fights `ruby-silent-nil` (generic figure).
- **An account on the Ruby track:**
  - picks Ruby on the first-login screen;
  - beats `ruby-silent-nil`, and `ruby-object-model` opens;
  - plays one chapter in `ruby-concurrency` and one in `ruby-backend`, opened through the debug route or a seeded progress as the M3 checklist does;
  - opens a core master with a bound chapter (`fin-money`) and sees the Ruby chapter variant, Ruby file names and commands, and Ruby questions;
  - gets a Ruby variant in a spaced review;
  - sees Ruby code colored in the IDE, if Task 66 is merged;
  - sails to `ruby/ruby-fundamentals` from the dock, sees the generic island in the Ruby biome (red sandstone and hot springs, Task 0), and the masters on their spots.
- **Accounts on every other track** see the same core chapters exactly as before C9.
- The `.wasm` size is within the ceiling (ADR 037).
- The M3 checklist (core and Java) and the checklists of the closed tracks (`docs/manual-tests/c*-track.md`, those that exist) still pass.

- [ ] **Step 1:** Run the full checks in both repositories with no allowances.
  - `stats --content content --quiz ../lambdaria-quiz` reports the Ruby track (8 islands, 31 masters, 155 chapters or the reconciled number, 8 bosses) in PT and EN.
  - Every Ruby `output` and every core `ruby` variant is matched.
- [ ] **Step 2:** QA Conteúdo runs the checklist and records the SHA.
- [ ] **Step 3: Commit.** `docs: close C9 (Ruby track)`

**Done when:**
- All CIs are green on `main`.
- The checklist passes on the recorded SHA.
- `deploy-staging` for the merge commit is green.

---

## Order and parallel work

C9 is the ninth track in the order of 2026-12-14 (C6 C#, C7 PHP, C8 C/C++, **C9 Ruby**). All 10 launch tracks are active from 2026-12-14 (owner decision). Runners are built in the order C#, PHP, C/C++, Ruby, interleaved with the M4 tasks; skeletons follow the same order; masters only after the track's runner is on `main`. **What goes first:** Task 0 (Ruby in the game) and Task 1 (the runner), because they are code tasks in the Dev's queue and leave the track ready to start, and Task 2 (the skeleton), one small PR pair. QA Lambdaria reviews Tasks 0, 1 and 66; QA Conteúdo reviews every content pair of the active tracks, oldest first.

**The Dev's queue.** Track tasks go ahead of the Dev's milestone work (the "runner before content" rule), one at a time, after the runners of the tracks ahead of Ruby:
1. the task in progress, finished;
2. **M4 Task 17** merged (it edits the world-map and dock files that Task 0 touches);
3. **C9 Task 0 Step B**, once the Designer's Step A reference is approved by the owner;
4. **C9 Task 1** (Ruby runner), right after Task 0, and after the C6–C8 runners if those are queued at the same time. Until island 1 merges, the job reports 0 examples; thanks to the path filter it costs nothing on PRs of other tracks;
5. back to the milestones;
6. C9 Task 66 (Ruby highlighter) whenever C1 Task 68 has merged, between milestone tasks.

| Step | Designer / code front (Dev; QA Lambdaria) | C9 content front (Conteúdo; QA Conteúdo) | Other content fronts |
|---|---|---|---|
| 1 | Task 0 Step A (Designer): the Ruby archipelago reference; the Tech Lead takes it to the owner. | — | C1–C5 run. |
| 2 | Task 0 Step B (Dev), after M4 Task 17; then its review. | — | Continue. |
| 3 | Task 1 (Ruby runner), then its review; `deploy-staging` green. | Task 2 (skeleton), once Task 0 is merged. | Continue. |
| 4 | Pin PRs only when a C9 batch needs a gem (rare). Task 66 after C1 Task 68. | Once Task 1 is on `main`: island 1 (Tasks 3–7), then islands 2–8 (Tasks 8–41), one PR pair per island, in order. | Continue. |
| 5 | — | Tasks 42–65 and 68–72 (core variants), after Task 41. | Core variants of their own. |
| 6 | — | Task 67, after every core batch, with QA Conteúdo. | — |

**Rules:**
- **No Ruby master starts before Task 1 is on `main`.**
- **An island merges as one PR pair, boss included.** The next island's PR opens only after the previous one is merged, so islands open in order on staging.
- **QA Conteúdo order:** one PR pair at a time, oldest first across the active tracks, taking turns in track order when several wait.
- **Merge collisions.** The tracks' content PRs touch different folders, but all may touch `content/GLOSSARY.md`, `content/i18n.toml`, `content/README.md` and, in core batches, the same core masters. The second PR rebases after the first merges and reruns its checks; a core batch of one track never runs at the same time as another track's batch for the same core island.
- **A failed `deploy-staging` after a merge comes first.** The author fixes it before anything else, and the Tech Lead tells the owner in the channel.
- **One open task per active track.** The board (`lambdaria_tasks`) has one row per task. C9 content rows use the board's content-row rule, with titles starting `[Conteúdo] C9`: one row per island, one per core batch, and one each for Tasks 2 and 67. Code rows (`C9 Task 0: Ruby in the game`, `C9 Task 1: Ruby runner`, `C9 Task 66: Ruby highlighter`) have `owner = Dev`; Task 0 Step A has its own row with `owner = Designer`.

## Choices made where the spec is silent

Each choice is the simplest one and easy to undo. Each one is recorded in ADR 034's Ruby section, the world-map ADR section of Task 0, or the content docs, where it applies.

1. **Every Ruby master and boss id starts with `ruby-`.** No `ruby-` id exists yet, and the prefix avoids clashes with the plain names listed in Global Constraints and with other tracks.
2. **8 islands with 31 masters, 5 chapters each (4 + extra), one per curriculum topic of spec 7.2, in its order.** Spec 7.2's own Ruby islands are covered inside them, as "How the Ruby topics map" explains. `ruby-errors` has 3 masters, as in C1–C5.
3. **Every Ruby island id starts with `ruby-`** (`ruby-fundamentals`, `ruby-object-model`, `ruby-blocks-and-collections`, `ruby-errors`, `ruby-concurrency`, `ruby-backend`, `ruby-testing-and-tooling`, `ruby-runtime`). Island refs are `ruby/ruby-<name>`. The `topic` column keeps the plain core topic ids. The client's island palettes are keyed by the bare island id (`crates/client/src/ui/pixel.rs`, `crates/client/src/render/boss.rs`); no Ruby island id matches an entry there, so each gets a fallback hue picked from its id.
4. **Each boss has 8 attacks and 4 phase 2 items**, as in C1–C5. One boss per island.
5. **Staging shows the Ruby tab with empty islands while C9 waits or runs**, as C1–C5 did. Staging is pre-launch and allowlisted.
6. **Core variants come after the track**, as in C2–C5.
7. **PT code uses Portuguese identifiers in ASCII, with Ruby's case rules.** The C0 rule; `snake_case` methods, `CamelCase` classes, and Rails table names the English inflector gets right.
8. **Ruby is pinned by `.ruby-version` and gems by one `Gemfile.lock` with checksums and platforms.** A reader reproduces the setup with any version manager and `bundle install --frozen`. No vendoring, no Docker image.
9. **Gems come from one pin table (Bundler groups plus `pins.toml`), and each example may load only its own pins.** An example lists pin names only, as Rust lists crate names. Adding a gem is a Dev PR.
10. **No printed timings.** Performance examples print deterministic facts (bytecode, allocation counts, GC counter deltas, query counts), as C1–C5 did. `Benchmark` and `benchmark-ips` outputs are shown as `text`. Anything else that varies goes into the varies list with a reason.
11. **The Ruby runner is a dated section of ADR 034, not a new ADR**, as for every other runner.
12. **Bundler and gem operations are taught, not run.** Running them per example would need the network and change with every release.
13. **The Atlas has no Ruby material to convert.** The Atlas RPG (`~/Desktop/Projetos/Pessoal/Atlas`) has no Ruby master or region (checked 2026-12-14). The Ruby track writes new, original masters.
14. **Merge order: the quiz PR first, then the public PR**, as in C1–C5.
15. **Conteúdo merges its own PR pairs** after QA Conteúdo approves both heads; the Dev merges Tasks 0, 1 and 66 after their reviewers approve.
16. **Lessons cite the Ruby docs by page title, the Rails Guides by guide title, and gems by their own docs**, without quotes and without version-bound links.
17. **"See it in" never points at a Lambdaria file as Ruby.** Lambdaria has no Ruby code. Where a Rust file of Lambdaria shows the same idea, the task names it as a comparison, by path (every `crates/` path named as a comparison exists on `main` as of 2026-12-24); otherwise the task says "no Lambdaria link".
18. **No island map work beyond the biome.** Ruby islands use the generic island and arena of M4 Task 17, in the Ruby biome of Task 0. An own Ruby island map would be a Designer and Dev task added later only if the owner asks.
19. **One file per example**, including Rails: the single-file app pattern keeps a Rails lesson runnable and reviewable in one block.
20. **Normalization is applied to both sides** (actual and recorded output) for paths, `inspect` addresses and test timings, so a lesson can paste the real captured text.
21. **`ruby -c` on every Ruby block, and RuboCop on every example outside island 1 not in lint mode.** Code that RuboCop's Lint department flags is not what a lesson should model by accident; one RuboCop process per run keeps the cost low.
22. **Ruby takes Swift's slot, in place.** Replacing `Track::Swift` with `Track::Ruby` at the same index keeps every baked world-map table (outlines, shallows, routes, banners, islets), which are keyed by `Track::ALL`'s order, so no re-bake is needed. Inserting Ruby after Go, as spec 7.2's table lists it, would shift every table and need a new bake for no player-visible gain. Swift comes back after v1 as a new variant with its own slot; its id `swift` stays reserved (ADR 029).
23. **The runner's integration tests use the prefix `ruby_`**, which matches no existing test name.
24. **The highlighter is part of this plan (Task 66)**, as in C3 and C5.
25. **One island per PR (owner, 2026-12-13).** Tasks 3–41 keep one number per master and per boss as a checklist, but each island is one board row, one task and one PR pair, quiz first. Core variants stay in batches of 3–5 masters (Tasks 42–65 and 68–72).

## Decisions

Decided by the Tech Lead on 2026-12-14, under the owner's delegation of tracks C2–C10. None of them adds spending.

1. **Backend: Rack first, then Rails conventions through the single-file app, and Active Record with PostgreSQL.** Rack is the interface every Ruby framework sits on, so it is taught first; Rails is what spec 7.2 names and what most Ruby backends run, taught through its routing, controllers and Active Record with the six component gems at 8.1 (MIT), not the umbrella gem. PostgreSQL is reached through `pg` (BSD-2-Clause), with precompiled platform gems. No Sinatra, no Hanami, no Sequel: one framework, taught well.
2. **Ruby: 4.0, newest patch on the day Task 1 starts (4.0.10 on 2026-12-14, checked on ruby-lang.org).** It is the current stable line (Ruby 4.1 is due on 2026-12-25 and moves in later through a chore PR, after its first patch). It lets lessons show 4.0's changes (`Set` in core, `Ractor::Port`, `Ractor#join`/`#value`, `*nil`, leading logical operators, `ArgumentError` snippets, ZJIT as an idea, `Ruby::Box` as an idea) next to the recent ones (`it`, chilled strings, `Data`, Prism, YJIT).
3. **One `Gemfile` with one group per pin, and a committed `Gemfile.lock` with checksums and four platforms.** One resolve and one install keep the CI job short; the checksums pin every gem's bytes; the group exclusion keeps `deps` honest without one bundle per example.
4. **Testing: both Minitest and RSpec.** Minitest ships with Ruby and Rails uses it by default; RSpec is what many Ruby teams use. Both are taught in island 7 (one master each), and the core's testing variants use RSpec for specs and Minitest where a chapter compares with JUnit's style. Test doubles are RSpec's verifying doubles and plain Ruby fakes; no extra mocking gem.
5. **Jobs: Active Job and a PostgreSQL job table, not Sidekiq.** Sidekiq is LGPL-3.0 and needs Redis, which the CI does not run and the budget does not include; Active Job's test adapter and `FOR UPDATE SKIP LOCKED` teach idempotency, retries and locking with what the job already has. Sidekiq and Solid Queue are explained as ideas.
6. **Licenses: only permissive.** Direct pins are MIT (Rack, Rails components, RSpec, Minitest, `async`, `concurrent-ruby`, `memory_profiler`, RuboCop), BSD-2-Clause (`pg`) and the Ruby license (`bigdecimal`); Ruby itself is under the Ruby license / BSD-2-Clause; transitive gems (`nokogiri`, `zeitwerk`, `irb`, `rdoc`, ...) are MIT or the Ruby license. Nothing is shipped: the gems exist only to produce outputs in CI.
7. **Concurrency: threads with the GVL, fibers with `async`, Ractors, and jobs.** These are the four tools a Ruby backend engineer meets; `async` (MIT) is the maintained fiber scheduler, and Ractors are taught with their experimental status stated.
8. **Runtime island: bytecode, allocation counts and GC counter deltas only.** The disassembly of a pinned release is stable text; allocation counts and GC deltas after `GC.start` are facts; times are shown as `text`. This keeps the "real outputs" rule without varies-list entries.
9. **Metaprogramming in the object-model island, with its costs.** It is part of how Ruby's object model works at run time, and Rails' DSLs make no sense without it; every example shows the plain version it replaces (Review Focus 8).
10. **Ruby takes Swift's world-map slot in place (Task 0), after a Designer reference the owner approves.** The biome is new art, so it follows the "visual work starts with the Designer" rule; the slot is reused so the map needs no new bake.
11. **The Ruby highlighter (Task 66) is in C9 and waits for C1 Task 68.** Its size cost is checked against the ADR 037 ceiling (1 MB gzip), which the owner already set.
12. **Cost: US$ 0.** The `ruby-examples` job runs on free standard runners of the public repository, downloads are free, no Redis or other service is added, and the CI path filter keeps it off other tracks' PRs.

---

**ADRs changed in C9:** 034 gains the section "Ruby (C9 Task 1)"; the world-map ADR (040, or the one M4 names) gains "Ruby takes Swift's slot (C9 Task 0)". No new ADR.

**Owner actions:** one decision: approve the Designer's Ruby archipelago reference (Task 0, Step A), which the Tech Lead brings with a recommendation. No new accounts, secrets or spending. The `ruby-examples` job runs on free GitHub-hosted runners in the public repository; Ruby and the gems are free downloads; the PostgreSQL service in CI is free; and the Conteúdo bot uses the existing GitHub access to both repositories.
