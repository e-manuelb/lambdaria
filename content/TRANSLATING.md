# Translating lessons (PT → EN)

How to write the English side of a master. The Atlas content is Portuguese,
so EN is a translation of PT; the same rules hold for any future pair of
languages. Use it with the [glossary](GLOSSARY.md), which fixes the EN word
for every recurring term, island name and NPC honorific.

The file format is in [docs/content-format.md](../docs/content-format.md);
the decisions behind these rules are spec 7.3 and 10, owner decision 1 of the
[C0 plan](../docs/superpowers/plans/c0-atlas-conversion.md#owner-decisions-2026-12-04-every-recommendation-accepted)
and [ADR 017](../docs/adr/017-content-checks.md).

## What gets translated

- **Public, here in `content/`:** each master's `en.md` (lesson text, NPC
  name and lines, technique names and descriptions, notes, panels and code),
  and each island's and track's `en.toml`.
- **Private, in `lambdaria-quiz`:** each master's `en.toml` (questions,
  traps, incidents) and each boss's `en.toml`. The same rules apply there.
  Never copy assessment text (a question, an option, an answer, a hint, an
  explanation) into this repository, not even as an example
  ([ADR 004](../docs/adr/004-assessment-in-private-repo.md)).
- **Never translated:** anything in `meta.toml`. Ids, order, file roles,
  slots, answer keys and line numbers are neutral data shared by both
  languages, so they cannot drift.

## Faithful, and just as hard

- **Say what the PT says.** Same facts, same numbers, same examples, same
  order. Do not add, drop, simplify or "fix" content while translating; a
  content fix is a separate `fix(content): ...` commit that changes both
  languages.
- **Technical terms as the industry uses them** (spec 7.3): `thread`,
  `cache`, `pool`, `deadline` stay in English, and the PT word maps to the
  EN word in the glossary. Use the glossary's word even where a synonym reads
  better, so a term is the same in every master.
- **A question must not be easier in one language** than in the other,
  because duels mix languages (spec 7.3). In practice:
  - the same number of options, in the same order, with the same answer key
    (the key lives in `meta.toml`, so it cannot change);
  - no option becomes a giveaway in EN: keep wrong options as plausible as in
    PT, and keep the right one as plain. Do not let the right option repeat a
    word from the question that the PT does not repeat, or be visibly longer
    than the others when the PT is not;
  - the same code lines, so a "which line has the bug" answer points to the
    same line;
  - no hint in EN that the PT does not give, and none taken away.
- **The NPC keeps its voice.** A gruff dock worker stays gruff and a formal
  notary stays formal; translate the tone, not each word. Wordplay that does
  not survive translation is replaced by wordplay of the same weight, or by
  plain text that says the same thing.
- **Names.** NPC personal names stay as they are; honorifics, trades and
  epithets follow the glossary (`Seu Bento Estiva` → `Mr. Bento Estiva`).
  Island names follow the glossary.

## Code: identifiers, strings and comments

Owner decision 1: **each language has its own copy of the code.** PT keeps the
Atlas code verbatim. EN translates it:

- **Translate:** names the Atlas made up (classes, methods, variables,
  fields: `EstoqueService` → `InventoryService`, `saldo` → `balance`),
  human-facing strings (`"fechando: "` → `"closing: "`), and comments.
- **Keep:** keywords, library and framework names (`ArrayList`,
  `@Transactional`, `HttpClient`), SQL keywords, protocol values (HTTP
  methods and headers, status codes), configuration keys, and any string a
  library, a protocol or another file depends on (a JSON key read elsewhere,
  a property name, a URL path the test calls).
- **Translate names, not behavior.** The EN program does the same thing as
  the PT one, with the same values, the same control flow and the same
  imports. If a lesson is about a locale (money formatted for `pt-BR`), the
  locale stays: only the names around it change.
- **The same line count, line for line.** Notes are keyed by line number
  (`7 = "..."`), and trap bug lines and question code lines are neutral
  data, so line N in EN must be the same statement as line N in PT. A
  translated comment that grows too long is shortened, never wrapped onto a
  new line; a blank line stays blank.
- **File names.** A Java file is named after its public class, so when the
  class is translated, the file is too: the `##` heading in `en.md` carries
  the EN file name, and the shown command uses it
  ([content-format.md](../docs/content-format.md)). Other files keep their
  name (`ideia.md`, `incidente-pool.log`), as the Career EN does.
- **Translate a master's code consistently:** a class renamed in chapter 1 has
  the same EN name in chapter 4 and in that master's questions.
- **Questions, traps, incidents and bosses follow the same rule**, and
  `check-quiz` enforces it: same number of lines, same numbers, operators and
  structure in PT and EN code and logs. In PT, use the names of the PT lesson
  ([content-format.md](../docs/content-format.md), "PT/EN parity gate").

### Rust code

The Rust track (C1) writes its code for the lesson; there is no Atlas copy.
The same rules apply, plus these:

- **Both copies are written together.** PT code uses Portuguese identifiers,
  strings and comments **in ASCII** (`saldo`, `indice`, `"valor invalido"`:
  no accents, so `non_ascii_idents` never matters); EN code uses English
  ones. Same line count, line for line.
- **File names are `<stem>.rs`,** the stem in `snake_case` (letters, digits
  and `_`), translated with the code: `regras_de_posse.rs` in PT,
  `borrow_rules.rs` in EN. The `##` heading carries it, and the shown
  command follows it (`cargo run --bin borrow_rules`).
- **Edition 2024, the pinned toolchain and the pinned crates only**
  (`crates/content/data/rust-examples/`). `files.deps` names crates, never
  versions; a crate missing from the table is a Dev PR first.
- **Deterministic programs only.** No printing of `HashMap` or `HashSet`
  iteration order (sort first, or use `BTreeMap`); no thread or task
  interleaving in the output (join first, then print in a fixed order); no
  timings, addresses, or random numbers without a fixed seed; no network
  beyond the local PostgreSQL; no files outside the run's folder. Axum
  examples call the router in-process with `tower::ServiceExt::oneshot`
  and open no port.
- **Compiler and clippy messages are real** (`cargo build` and
  `cargo clippy` examples). They quote the code, so the EN message quotes
  the EN identifiers: re-run it, never translate it. The English text of
  the message stays English in PT too, as the compiler prints it.

### Kotlin code

The Kotlin track (C2) also writes its code for the lesson; the Atlas never
ran Kotlin, so every output is new. The same rules apply, plus these:

- **Both copies are written together.** PT code uses Portuguese
  identifiers **in ASCII** (`preco`, `quantidade`, `retirar`: no accents,
  as in Rust); its strings and comments may use accents (`"só restam"`),
  since the examples print UTF-8. EN code uses English ones. Same line
  count, line for line.
- **File names are `<name>.kt`,** with ASCII letters, digits and `_` only,
  not starting with a digit, translated with the code: `preco.kt` in PT,
  `price.kt` in EN. A file of top-level functions gets the class
  `<Name>Kt` (`PrecoKt`, `PriceKt`); a file that declares one main class
  is named after it (`CalculadoraTest.kt` and `class CalculadoraTest`).
  The `##` heading carries the file name, and the shown command follows
  it: the jar (`preco.jar`) and the class (`PrecoKt`) are renamed too.
- **The pinned compiler and the pin table only**
  (`crates/content/data/kotlin-examples/`). `files.deps` names pins, never
  coordinates; a library missing from the table is a Dev PR first.
- **Deterministic programs only,** as for Rust: no `HashMap`/`HashSet`
  order (use `sortedBy`, `toSortedMap` or a `List`), no coroutine
  interleaving in the output (`await` first, then print in a fixed order),
  no timings, identity hashes (`Object.toString()` of a class without
  `toString`), addresses or unseeded random numbers, no network beyond the
  local PostgreSQL. Ktor examples use `testApplication` and open no port.
- **Compiler messages are real** (`kotlinc <file>` examples). They quote
  the code, so the EN message quotes the EN identifiers: re-run it, never
  translate it. The English text of the message stays English in PT too.

### Python code

The Python track (C3) also writes its code for the lesson. The same rules
apply, plus these:

- **Both copies are written together.** PT code uses Portuguese
  identifiers **in ASCII** (`preco`, `quantidade`, `retirar`: no accents);
  its strings and comments may use accents. EN code uses English ones.
  Same line count, line for line.
- **File names are `<module>.py`,** the module an ASCII identifier
  (letters, digits and `_`, not starting with a digit, never a standard
  library name such as `types.py`), translated with the code: `preco.py`
  in PT, `price.py` in EN. Test files start with `test_`
  (`test_preco.py`, `test_price.py`). The `##` heading carries the file
  name, and the shown command follows it.
- **The pinned interpreter and the pin table only**
  (`crates/content/data/python-examples/`). `files.deps` names pins
  (`fastapi`, `pytest`, ...), never package versions; a library missing
  from the table is a Dev PR first. An import the example does not
  declare fails.
- **Deterministic programs only:** no printing a `set` of strings (or a
  `dict` built from one) unsorted, since string hashing changes per run
  (use `sorted(...)`), no thread or task interleaving in the output
  (gather first, then print in a fixed order), no timings, `id()` values,
  addresses or unseeded random numbers, no network beyond the local
  PostgreSQL. FastAPI examples use `TestClient` and open no port.
- **Tracebacks and checker messages are real** (tracebacks, mypy, Ruff,
  pytest). They quote the code, so the EN message quotes the EN
  identifiers: re-run it, never translate it. The English text of the
  message stays English in PT too, as Python prints it.

### JavaScript/TypeScript code

The JS/TS track (C4) also writes its code for the lesson. The same rules
apply, plus these:

- **Both copies are written together.** PT code uses Portuguese
  identifiers **in ASCII** (`preco`, `quantidade`, `retirar`: no accents);
  its strings and comments may use accents. EN code uses English ones.
  Same line count, line for line.
- **File names are ASCII, translated with the code,** with the block's
  extension: `.js` (or `.mjs`) for a `javascript` block, `.ts` (or `.mts`)
  for a `typescript` one; `ola.js` in PT, `hello.js` in EN. Test files end
  in `.test.ts` (`preco.test.ts`, `price.test.ts`). Island 1 uses `.js`;
  from the TypeScript island on, examples are `.ts`. The `##` heading
  carries the file name, and the shown command follows it.
- **The pinned Node.js and the pin table only**
  (`crates/content/data/js-ts-examples/`). `files.deps` names pins
  (`fastify`, `pg`, ...), never package versions; a library missing from
  the table is a Dev PR first. An import the example does not declare
  stops the run, and so does an `import(...)` of anything but a string
  literal.
- **Only erasable TypeScript** (no `enum`, runtime `namespace` or
  parameter properties) runs, and every TypeScript example must
  type-check unless its command is `npx tsc --noEmit`.
- **A bytecode example's function name is not translated:**
  `--print-bytecode-filter=<name>` names the same function in PT and EN.
- **Deterministic programs only:** no timings, random numbers without a
  fixed sequence, or output that depends on the order two timers or
  requests finish; the event-loop order lessons show (`nextTick`,
  promise jobs, `setImmediate`, timers) is fixed by Node and fine. Dates
  and `Intl` name their time zone and locale. Servers listen on
  `127.0.0.1` port `0` and close before the program ends; no network
  beyond loopback and the local PostgreSQL.
- **Stack traces and checker messages are real** (uncaught errors,
  `tsc`, ESLint, Prettier, `node --test`). They quote the code, so the EN
  message quotes the EN identifiers: re-run it, never translate it. The
  English text of the message stays English in PT too, as Node prints it.

### C# code

The C# track (C6) follows the Go rules (code written for the lesson, both
copies together, ASCII identifiers in PT, same line count), plus these:

- **Casing is part of the meaning.** Types and public members stay
  PascalCase, locals and parameters camelCase, in both languages.
- **File names are ASCII, translated with the code,** ending in `.cs`, and
  must be valid assembly names (letters, digits and `_`, starting with a
  letter): `Ola.cs` in PT, `Hello.cs` in EN. Test files end in `Tests.cs`
  (`SomaTests.cs`, `SumTests.cs`), and the test class is not named like its
  file. The `##` heading carries the name; the shown command follows it.
- **Compiler messages are English in both languages** (the runner forces
  it). They quote the code, so re-run the EN or PT copy, never translate.
- **Name the culture** wherever numbers, dates or currency are formatted
  (`CultureInfo.GetCultureInfo("pt-BR")` in PT, `"en-US"` in EN):
  the default culture is the machine's.
- **Pins only** (`crates/content/data/csharp-examples/`): `files.deps`
  names pins, and `#:package` lines carry no version.
- **Formatted with `dotnet format whitespace`** (4 spaces, braces on their
  own line); a file that is not fails the run.

### Go code

The Go track (C5) also writes its code for the lesson. The same rules
apply, plus these:

- **Both copies are written together.** PT code uses Portuguese
  identifiers **in ASCII** (`preco`, `quantidade`, `retirar`: no accents);
  its strings and comments may use accents. EN code uses English ones.
  Same line count, line for line.
- **Capitalization is part of the meaning.** In Go an identifier that
  starts with an upper-case letter is exported. The translation keeps it:
  an exported `Total` stays exported as `Soma`, an unexported `preco`
  stays unexported as `price`. Test and benchmark functions keep their
  prefixes (`TestSoma`, `BenchmarkSoma`, `FuzzMaiuscula`).
- **Package names follow Go's style in both languages:** short, lower
  case, one word, no `_` (`main`, `banco`/`bank`). `package main` is
  never translated.
- **File names are ASCII, translated with the code:** letters, digits and
  `_`, ending in `.go`; `ola.go` in PT, `hello.go` in EN. Test files end
  in `_test.go` (`preco_test.go`, `price_test.go`). Never end a name with
  a system or architecture (`_linux`, `_windows`, `_amd64`, `_arm64`,
  ...): Go would build that file only there. The `##` heading carries the
  file name, and the shown command follows it.
- **`-run` and `-bench` patterns are not translated** with the names:
  they must match the function in both copies. Use a pattern both share
  (`-run Fuzz`, `-run Test`, `-bench .`), not `-run TestPreco`.
- **The pinned toolchain and the pin table only**
  (`crates/content/data/go-examples/`). `files.deps` names pins (`pgx`,
  `websocket`, `x-sync`), never module versions; a module missing from
  the table is a Dev PR first. An import the example's pins do not allow
  stops the run.
- **Formatted with `gofmt`, clean under `go vet`.** Every file is
  `gofmt`-formatted (tabs for indentation), so both copies are run
  through `gofmt` after translating; outside `go/go-fundamentals`, every
  example passes `go vet` unless it shows vet on purpose.
- **Deterministic programs only:** no timings, random numbers without a
  fixed seed, map iteration printed unsorted, or output that depends on
  which goroutine runs first, unless the lesson synchronizes it
  (channels, `sync.WaitGroup`, `testing/synctest`). Dates name their time
  zone. Servers listen on `127.0.0.1` port `0` (`httptest`) and close
  before the program ends; no network beyond loopback and the local
  PostgreSQL.
- **Compiler messages, vet findings, panics and race reports are real.**
  They quote the code, so the EN message quotes the EN identifiers:
  re-run it, never translate it. The English text of the message stays
  English in PT too, as Go prints it.

### PHP code

The PHP track (C7) also writes its code for the lesson. The same rules
apply, plus these:

- **Both copies are written together.** PT code uses Portuguese
  identifiers, strings and comments **in ASCII** (`preco`, `calcularTotal`:
  no accents); EN code uses English ones. Same line count, line for line.
- **Naming case is the same in both** (PER Coding Style): classes in
  `PascalCase`, methods and variables in `camelCase`, constants in
  `UPPER_SNAKE_CASE`, namespaces in `PascalCase` segments. PHP's own names
  (`array_map`, `PDO`, `Throwable`) are never translated.
- **File names are ASCII and follow the code:** a file that declares one
  class is named after it (`Pedido.php`, `Order.php`); a script is
  `snake_case.php`; a test file ends in `Test.php` in both languages
  (`PrecoTest.php`, `PriceTest.php`). The `##` heading carries the name, and
  the shown command follows it.
- **`declare(strict_types=1);`** right after `<?php` in both copies, unless
  the example is about what happens without it (say so in a note). No closing
  `?>`.
- **Messages are real.** Warnings, `TypeError`s, fatal errors, PHPUnit
  reports and PHPStan findings quote identifiers, so re-run the EN code;
  never translate the output.

### Ruby code

The Ruby track (C9) also writes its code for the lesson. The same rules
apply, in Ruby's style:

- **Names.** ASCII identifiers in both languages (`preco`, not `preço`):
  methods and variables in `snake_case`, classes and modules in
  `PascalCase`, constants in `UPPER_SNAKE_CASE`. Translate the names; keep
  Ruby's and the gems' own.
- **Rails.** Table, column and model names follow the framework's rules
  (`Book` uses the table `books`), so translate them together.
- **Files.** A Minitest file ends in `_test.rb` and an RSpec file in
  `_spec.rb`; `files.command` uses the translated name.
- **Messages are real.** Exceptions, warnings, test reports and RuboCop
  findings quote identifiers, so re-run the EN code.

### C and C++ code

The C/C++ track (C8) writes its code for the lesson. The same rules apply,
plus these:

- **Both copies are written together.** PT code uses Portuguese
  identifiers, strings and comments **in ASCII** (`preco`, `somar_total`:
  no accents); EN code uses English ones. Same line count, line for line.
- **Naming case is the same in both:** functions, variables and namespaces
  in `snake_case`, types (`struct`, `class`, `enum`) in `PascalCase`, macros
  and C constants in `UPPER_SNAKE_CASE`. Names of the standard libraries are
  never translated.
- **File names are ASCII:** `snake_case`, ending in `.c` for a `c` block and
  in `.cpp` for a `cpp` or `c++` block, translated with the code
  (`preco.cpp`, `price.cpp`). The `##` heading carries the name, and the
  shown command follows it.
- **Both copies are formatted** with
  `crates/content/data/c-cpp-examples/.clang-format`; a translated name may
  change where a line breaks, so keep lines short enough to match.
- **Messages are real.** Compiler, sanitizer, Valgrind, clang-tidy and
  doctest reports quote identifiers and line numbers, so re-run the EN code;
  never translate the output.

## Real outputs: re-run, never translate

Every `output` block is the real output of running its code (spec 7.1). If the
EN code differs from the PT code, even by one string, its output is produced
by **running the EN code**, never by translating the PT output.

- Java examples run on JDK 25 as Java 21 source, `java --source 21 <File>.java`, with the
  example's Maven `deps` on the classpath.
- Rust examples run on the pinned toolchain, each as its `files.command`
  says (`cargo run`, `build`, `test` or `clippy`), with the pinned crates
  ([content-format.md](../docs/content-format.md), "Real outputs").
- Kotlin examples are compiled with the pinned compiler on JDK 25 and run
  as their `files.command` says (run, compile-only, JUnit test or
  `javap`), with the pinned libraries of their `deps`.
- Python examples run on the pinned CPython, installed by the pinned uv,
  as their `files.command` says (run, pytest, mypy, Ruff, `dis` or
  cProfile), in an environment with only the pins of their `deps`.
- JavaScript/TypeScript examples run on the pinned Node.js as their
  `files.command` says (run, `node --test`, `tsc`, ESLint or Prettier, or
  V8 bytecode), with the pinned npm packages; TypeScript examples are
  type-checked by the pinned `tsc` first.
- Ruby examples run on the pinned Ruby release with the gems of their
  `deps`, as their `files.command` says (run, `ruby -c`, Minitest, RSpec
  or RuboCop).
- PHP examples run on the pinned PHP release with the committed `php.ini`,
  as their `files.command` says (run, `php -l`, PHPUnit or PHPStan), with
  the pinned Composer packages of their `deps`.
- C and C++ examples are built and run with the pinned LLVM release as
  their `files.command` says (run, compile, optimized, race, Valgrind,
  clang-tidy or doctest), with the pinned headers of their `deps`.
- Shell (`bash`) examples run as `bash <file>` on bash 5.2, in an empty
  folder, so a translated string or file name means a re-run, as for any
  language. **Transcripts** (`transcript = true`) are never run: their
  command and output stay identical in PT and EN, and only the note line
  is translated (`# Transcrição: <motivo>` in PT, `# Transcript: <why>` in
  EN).
- `run-examples` runs every example of a language and compares what it
  prints with its `output` block; the `content` workflow runs it on the PT
  and the EN examples of every PR that touches `content/`, one job per
  track. Java needs a JDK 25 (from `JAVA_HOME`, or `java` on the `PATH`)
  and, for examples with `deps`, Maven (`mvn`); Rust needs the pinned
  toolchain, and `DATABASE_URL` plus `psql` for the sqlx examples; Kotlin
  needs a JDK 25 and Maven, and `DATABASE_URL` plus `psql` for the
  examples with the `postgresql` pin; Python needs the pinned uv, and
  `DATABASE_URL` plus `psql` for the examples with the `sqlalchemy` pin
  JavaScript/TypeScript needs the pinned Node.js and its npm, and
  `DATABASE_URL` plus `psql` for the examples with the `pg` pin; Ruby
  needs the pinned Ruby, and `DATABASE_URL` plus `psql` for the examples
  with the `pg` or `rails` pin (see CONTRIBUTING.md):

```sh
cargo run -p lambdaria-content -- run-examples content --lang en --only <track>/<island>
```

- The comparison ignores carriage returns, trailing spaces on each line and
  trailing blank lines. For Java, stderr counts only when the recorded
  output shows an exception, as in the Atlas `conferir-java.js`; for Rust,
  when it shows a panic; for Kotlin, when it shows
  `Exception in thread "main"`; for Python, when it shows a traceback or a
  `SyntaxError` (Ruff's stderr always counts); for JavaScript/TypeScript,
  when it shows an uncaught error or a `SyntaxError` (ESLint's and
  Prettier's stderr always count). Rust paths, the generated package name, cargo's
  status lines, the panic thread id and test times are normalized first
  (content-format.md); so are Python paths, addresses in tracebacks,
  pytest's duration and cProfile's timings, and JS/TS paths (stack frames,
  `file://` URLs, `node_modules/`), test durations and bytecode addresses.

- An output that shows a time, an id or a hash differs from run to run; keep
  the one your run printed, as the PT does.

**The varies list.** A few outputs cannot be the same on every machine (a
timing, an operating system message, a count that depends on identity
hashing). They are listed in `crates/content/data/run-examples-varies.toml`
(master path, example file name and reason, plus `track = "rust"` for a Rust
example, `track = "kotlin"`, `track = "python"` or `track = "js-ts"` likewise; without it the entry means Java). `run-examples` still runs a
listed example, and it must finish without an error or a timeout, but it
does not compare its output: it prints a warning ("output varies by
machine").

- An EN example goes into the list only if its PT example is there, for the
  same reason, under the EN file name (the `##` heading).
- Any other mismatch is fixed in the text, not added here. An entry that
  names no example fails the check.

## Length limits

The Atlas limits apply to each language on its own (ADR 017):

| What | Limit |
|---|---|
| a chapter (summary, `ideia.md`, notes and panels, plus its questions) | 550 words |
| the extra chapter | 800 words |
| a note | 30 words |

Code is not counted. `check` warns about the lesson-only count; `check-quiz`,
in the quiz CI, counts the questions too and fails.

English is usually shorter than Portuguese, so a translation rarely goes over.
When it does, tighten the wording (never the content) until it fits.

**The length baseline.** Some chapters are already over the limit in the
Atlas text itself. They are recorded in `checks/length-baseline.toml` in
`lambdaria-quiz` (master path, `lang`, chapter, word count and reason), and
`check-quiz` skips them while they do not grow past the recorded count.

- An EN chapter goes into the baseline only if its PT chapter is there, for
  the same reason, and only after the wording has been tightened as far as a
  faithful translation allows.
- The baseline only shrinks: a new finding is fixed in the text, and an entry
  whose chapter now fits is removed (a stale entry fails the check).

**Length bias.** The right option must not stand out by its length. Per island
and language, `check-quiz` fails when it is the longest, the shortest, or of
middle length (neither), in more than 45% of the items (islands with 20 or
more). Details and the baselines: `docs/content-format.md`.

## Parity checks

Run them from the root of this repository, with `lambdaria-quiz` checked out
next to it (`../lambdaria-quiz`).

```sh
# Structure and PT/EN parity of the lessons: same chapters, files, slots,
# code line counts, note lines and panel data; lesson-only lengths; missing
# EN (an error for the islands listed in content/i18n.toml).
cargo run -p lambdaria-content -- check content

# Both repositories together: questions, traps and incidents in both
# languages (answer keys among the options, bug lines inside the code, the
# same trap code and incident log line counts in PT and EN), slots, bosses,
# tags and full lengths against the baseline.
cargo run -p lambdaria-content -- check-quiz --content content --quiz ../lambdaria-quiz

# Counts per language, to see nothing was dropped.
cargo run -p lambdaria-content -- stats --content content --quiz ../lambdaria-quiz

# A seeded sample of questions with PT and EN side by side, for the meaning
# and difficulty review. Paste its output into the quiz PR. It draws only
# from masters that already have EN, so an island split across batches
# samples the batch being reviewed (and the ones before it).
cargo run -p lambdaria-content -- pair --quiz ../lambdaria-quiz --island <track>/<island> --n 10 --seed <PR number>

# Every island name and NPC honorific has a glossary row.
tools/content/glossary-coverage.sh
```

The gap check ("only asks what was taught before", C0 plan Task 10) is
planned; once it lands it runs for EN too, and an EN gap baseline entry is
allowed only where the same finding exists in PT.

## Marking an island as EN-complete

`content/i18n.toml` lists the islands whose English must be complete:

```toml
islands = ["core/career", "java/jvm"]
```

- The unit is the **island** (`<track>/<island>`), not a single master: list
  an island once every master in it, the island's `en.toml`, and the
  quiz-side `en.toml` files of its masters and bosses are translated.
- Add the island **in the same PR that completes its EN** (ADR 017). From
  then on a missing EN file there is an error, not a warning.
- A track is EN-complete when all its islands are listed and its own
  `content/<track>/en.toml` exists.
- Never list an island early to see what is missing: `check` already reports
  every missing EN file as a warning everywhere.

## Before you open the PR

- [ ] Every term, island name and honorific matches the glossary; a new
      recurring term or NPC has a new glossary row.
- [ ] Code: same line count per block, identifiers, strings and comments
      translated as above, outputs re-run.
- [ ] `check` and `check-quiz` pass, and `glossary-coverage.sh` passes.
- [ ] The island is added to `content/i18n.toml` if its EN is now complete.
- [ ] The `pair` sample is in the quiz PR for review.
