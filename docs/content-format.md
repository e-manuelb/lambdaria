# Content format

This is the reference for anyone who writes or reviews Lambdaria content. It
describes the two halves of every master:

- the **lesson half**, public, in this repository under `content/`
  (CC BY-SA 4.0);
- the **assessment half**, private, in the `lambdaria-quiz` repository
  (questions, traps, incidents, answer keys and bosses).

The two halves are linked by ids only: master id, chapter index and slot id.
The decisions behind the format are in ADRs
[013](adr/013-content-crate.md), [014](adr/014-lesson-format.md),
[015](adr/015-assessment-format.md), [016](adr/016-atlas-import.md) and
[017](adr/017-content-checks.md). The checks that enforce it are run by the
`lambdaria-content` binary (`crates/content`).

**The one rule that never bends ([ADR 004](adr/004-assessment-in-private-repo.md)):**
nothing that assesses goes into `content/`. No question, option, answer
index, bug line, explanation (`why`), hint, trap code, incident log, boss
attack or phase 2 item. A trap or an incident shows up in a lesson only as a
slot line with an id. Examples in this repository, including the one below
and every test fixture, are synthetic.

## Conventions

- **Ids are English kebab-case** (`exceptions`, `orm-jpa-n1`), unique across
  the whole tree. A master or technique converted from the Atlas keeps its
  Atlas id in `atlas_id`. The Atlas → English id table is
  `crates/content/data/atlas-ids.toml`.
- **Neutral data and text are separate files.** Everything that is the same
  in every language (ids, order, file names, answer keys, line numbers) lives
  in a `meta.toml`. Everything a player reads lives in one file per
  language: `pt.*` and `en.*`. Adding a language means adding files
  (spec section 10).
- **Indexes and lines:** chapter indexes and line numbers start at 1. Answer
  indexes into an option list start at 0, as in the Atlas.
- **Encoding:** UTF-8, LF line endings, one final newline. The converter
  writes keys in a stable order, so a rerun gives a byte-identical tree.

## What CI runs for content

A pull request that changes only files under `content/` runs the `ci`
check with the content check (`content check content`) alone: the format,
PT/EN parity and EN completeness. Format, clippy, tests and the client build
are skipped, but `ci` still reports success. The `content` workflow runs the
examples of the track touched (`java-examples` for `content/java/`,
`rust-examples` for `content/rust/`, `kotlin-examples` for
`content/kotlin/`, `python-examples` for `content/python/`, `js-ts-examples`
for `content/js-ts/`, `go-examples` for `content/go/`, `csharp-examples` for
`content/csharp/`, `php-examples` for `content/php/`, `c-cpp-examples` for
`content/c-cpp/`); a changed core master runs every track that has code in
it. The `shell-examples` job runs every shell example on every run of the
workflow (they are few and quick). Each job runs only the masters the pull request changed (`run-examples
--masters`), or its full set when an island or track file changed; the
rules are in `.github/scripts/content-scope.sh`. The `python-examples` job
also checks every [workshop exercise](#contenttrackworkshopnn-slug), on each
of its runs. Any other pull request
runs the full `ci` and every example job. A push to `main` always runs the full `ci`, so the staging
deploy, which waits for it, still happens after a content-only merge.

## How content reaches the game

The files in `content/` are the source of truth, but the game does not read
them while it runs. They reach players in three steps
([ADR 003](adr/003-content-in-git-imported-to-postgres.md),
[ADR 029](adr/029-content-import-and-store.md)):

1. **Import.** `lambdaria-server import --content <dir> [--quiz <dir>]` is a
   one-shot command. It connects with `DATABASE_URL`, runs the migrations,
   runs the same checks as `lambdaria-content check` (and, with `--quiz`,
   `check-quiz`), and writes a new content version into PostgreSQL in one
   transaction. A failing check exits non-zero and writes nothing, so a
   broken lesson never goes live. `lambdaria-content import-check --content
   <dir> --quiz <dir>` runs the same checks without a database; the quiz CI
   runs it on each content pair ([deploy.md](deploy.md#the-import-check-in-the-quiz-ci)). If the digests of the trees (and of the
   code that builds the views) equal the active version's, the import is a
   no-op. Contributors run it without `--quiz`, which gives a
   **lessons-only** version: the lessons can be read, but no question, trap,
   incident or boss exists (from the first step that would ask a question, the game shows "Avaliação indisponível no momento.", EN: "Assessment unavailable right now."), and `/health` reports `"content":"lessons-only"`.
   The quiz is in the private `lambdaria-quiz` repository and only the
   staging and production servers import it.
2. **Load.** At startup the server loads the active version into memory.
   A change in `content/` is therefore visible only after an import **and**
   a server restart.
3. **Serve.** Four public routes, each with `?lang=pt|en` (Portuguese when
   missing), answer from memory: `GET /content/outline` (tracks, islands,
   masters and bosses, no lesson text), `GET /content/master/{master-id}`
   (one master's lesson, fetched when the player opens it),
   `GET /content/techniques` (every technique, for the backpack) and
   `GET /content/workshop/{track}` (the track's workshop exercises, without
   their solutions; `[]` for a track that has none). They answer 503 when
   no content is imported.

**What the client sees.** The shapes are in `crates/shared/src/lesson.rs`
(`Outline`, `LessonView`, `ChapterView`, `FileView`) and carry the lesson
half only: titles, summaries, idea, example, trap and incident files, notes,
panels and techniques. A trap or an incident file arrives as a slot id and
nothing else. Every field that could reveal an answer (`answer`, `why`,
`hint`, bug lines, right techniques) has no place in those shapes, so it
cannot reach the browser even by mistake
([ADR 004](adr/004-assessment-in-private-repo.md)). Traps, incidents and
questions are sent one at a time during a study session, and the server
judges the answers.

**Ids are never renamed.** A player's progress, reviews and boss victories
point at master, slot, question and boss ids. A new content version that
renamed one would orphan that progress, so ids are never renamed or reused
(ADR 029). To retire a master or a slot, stop using the id and add a new
one; do not edit an existing id into another. The `NN-` prefix of a master
folder is only its order and may change; `id` in `meta.toml` may not.

`lambdaria-content check-ids <previous-dir> <new-dir>` enforces this on every
pull request, for `content/` and for the quiz tree. It reads the ids in the
`meta.toml` files of both versions and fails when:

- an id is gone without being retired (removed or renamed);
- a retired id is in the tree (reused);
- a line of the ledger was removed (it only grows);
- a question changed `type`, or a slot turned from trap into incident or back.

A question that moved to another chapter of its master is only a notice: the
chapter is not part of the stored key.

The ledger is `retired-ids.txt` at the root of each tree: one id per line,
sorted, `#` comments allowed, ids only. The key says where the id is unique:
`master:<id>`, `boss:<id>`, `slot:<master>/<slot>`,
`question:<master>/<id>`, `boss-question:<boss>/<id>`. `--write-retired`
adds the lines that are missing, for a deliberate removal.

The check does not notice an id that keeps its type while its text becomes
another item, a reordering of options, or the ids of techniques, attacks,
islands, workshop exercises and project incidents.

**Changing the view builder.** Any change to the view shape or to the code
that builds the views (`crates/content/src/view.rs`) must bump
`BUNDLE_FORMAT_VERSION`, so the next import writes the views again instead
of treating the tree as unchanged.

To play a change locally, see
[`content/README.md`](../content/README.md#play-a-change-locally).

## The lesson tree (public, `content/`)

```text
content/
├── LICENSE                      CC BY-SA 4.0
├── README.md
├── i18n.toml                    islands whose EN must be complete
├── publisher-allowlist.txt      domains a further reading link may use
├── core/
│   ├── track.toml               neutral track data
│   ├── pt.toml                  track name and intro, Portuguese
│   ├── en.toml                  track name and intro, English
│   └── networking/
│       ├── island.toml          neutral island data
│       ├── pt.toml              island name and intro
│       ├── en.toml
│       └── 01-round-trip-time/
│           ├── meta.toml        neutral master data
│           ├── pt.md            the lesson, Portuguese
│           └── en.md            the lesson, English
├── java/
│   └── ...                      same shape
├── python/
│   ├── ...                      same shape
│   └── workshop/                practice exercises (optional), not an island
│       └── 01-ticket-total/
│           ├── meta.toml        id, island and runtime
│           ├── pt.md            title and statement, Portuguese
│           ├── en.md            title and statement, English
│           ├── start.py         the code the editor starts with
│           ├── tests.py         the visible tests
│           └── solution.py      a solution; never sent to the player
└── project/
    └── incidents/               on-call incidents of build mode (optional)
        └── slow-database/
            ├── meta.toml        id and needed stage
            ├── pt.md            title and story, Portuguese
            └── en.md            title and story, English
```

- `<track>` is a track id: `core`, `java`, `kotlin`, `python`, `js-ts`,
  `go`, `rust`, `c-cpp`, `csharp`, `php`, `ruby`.
- `<island>` is the island id (spec 7.1 and 7.2), for example `networking`
  or `jvm`.
- A master folder is `<NN>-<master-id>`, where `NN` is its two-digit order
  inside the island. `NN` must equal `order` in its `meta.toml`.

### `content/i18n.toml`

```toml
# Islands whose English must be complete. The check reports every missing
# EN file everywhere, but fails only for the islands listed here.
islands = ["core/career"]
```

### `content/<track>/track.toml` and its language files

```toml
# track.toml
id = "core"
```

```toml
# en.toml
name = "Shared core"
intro = "Topics every backend developer meets, whatever the language."
```

### `content/<track>/<island>/island.toml` and its language files

```toml
# island.toml: neutral data only
id = "networking"
order = 1
atlas_regions = ["porto"]
bosses = ["lag-wraith"]       # ids only; the boss itself lives in lambdaria-quiz
```

```toml
# en.toml
name = "Networking"
intro = "Packets, names and the machines that pass them along."
```

```toml
# pt.toml
name = "Redes"
intro = "Pacotes, nomes e as máquinas que os passam adiante."
```

### Master `meta.toml`

| Key | Required | Meaning |
|---|---|---|
| `id` | yes | Master id, English kebab-case. |
| `atlas_id` | no | The Atlas master id, for converted masters. |
| `order` | yes | Position inside the island, from 1, no gaps. |
| `atlas_page` | no | Path of the Atlas reference page, relative to the Atlas site root. Drives the **Abrir no Atlas** (EN: **Open in Atlas**) link (spec 6.5); new masters leave it out. |
| `techniques` | yes | Technique ids this master teaches (may be empty). |
| `topic` | no | Curriculum topic for track masters (spec 7.2): `fundamentals`, `types-memory`, `collections-generics`, `errors`, `concurrency`, `backend`, `testing-tooling`, `runtime-performance`. The converter takes it from the master's entry in `crates/content/data/atlas-ids.toml`; core masters have none. |
| `[npc_look]` | no | The master NPC's look from the Atlas map: `skin`, `hair`, `shirt`, `pants`, `hat` (colors); `beard` and `glasses` (`true`), each with an optional `beard_color` or `glasses_color`; `hair_style` (`bald` or `long`); `bun` and `dress` (`true`). |
| `[[chapters]]` | yes | One entry per chapter, in order. |
| `chapters.index` | yes | The chapter's id: its position, from 1. |
| `chapters.extra` | no | `true` for the optional last chapter. Defaults to `false`. |
| `chapters.bound` | no | Core masters only: the language track (`java`, `kotlin`, ...) of a **language-bound** chapter (spec 7.1), one whose text is about that language, such as money with `BigDecimal`. Absent means **neutral**: the text is written once and only the code blocks vary per track. The check rejects `core` here and `bound` on a track master; `check-quiz` requires every question of a bound chapter to carry that track's tag. The C0 classification is in [content-tagging-c0.md](content-tagging-c0.md). |
| `chapters.prerequisites` | no | Content taught elsewhere that this chapter builds on: `"<master-id>"` (the whole master) or `"<master-id>#<index>"` (one chapter), possibly from another track (spec 6.6). The gap checks count that content as taught from this chapter on. |
| `[[chapters.files]]` | yes | The chapter's IDE files, in the order the IDE shows them. |
| `files.name` | yes | File name as shown in the IDE, for example `Rtt.java`. |
| `files.role` | yes | `idea`, `example`, `trap` or `incident`. |
| `files.lang` | yes | The file's language, which is also the code block's info string: `md`, `log`, `text`, `java`, `kotlin`, `sql`, `yaml`, `json`, `bash`, ... |
| `files.command` | no | `example` only: the run command shown in the terminal. For Rust it is one of `cargo run`, `cargo build`, `cargo test` or `cargo clippy`, each `--bin <stem>`, optionally with `--release`; for Kotlin, one of five `kotlinc ...` shapes; for Python, one of six shapes (`python3 <file>`, `python3 -m pytest`, `python3 -m mypy --strict`, `ruff check` or `ruff format --diff`, `python3 -m dis`, `python3 -m cProfile -s ncalls`); for JavaScript/TypeScript, one of five shapes (`node <file>`, `node --test --test-reporter=spec <file>`, `npx tsc --noEmit`, `npx eslint <file>` or `npx prettier --check <file>`, `node --print-bytecode --print-bytecode-filter=<name> <file>`); for Go, one of seven `go run`/`go build`/`go vet`/`go test` shapes; for C#, `dotnet run [-c Release] [-e NAME=VALUE]... <File>.cs` or `dotnet build <File>.cs`; for PHP, `php [-d name=value]... <file>`, `php -l <file>`, `vendor/bin/phpunit <file>` or `vendor/bin/phpstan analyse --level <n> <file>`; for C and C++, one of seven `clang`, `clang++` or `clang-tidy` shapes; for Ruby, `ruby <file>`, `ruby -c <file>`, `rspec <file>` or `rubocop <file>` with their options; for a `bash` example, only `bash <file>`. It decides what is compared (see Real outputs). |
| `files.deps` | no | `example` only: what the example needs to run. Java: Maven coordinates `group:artifact:version`, put on the classpath. Rust: crate names only, such as `["tokio", "serde"]`, each from the pin table in `crates/content/data/rust-examples/Cargo.toml`, which holds the exact versions and features. Kotlin: pin names only, such as `["coroutines", "ktor-test"]`, each from `crates/content/data/kotlin-examples/pins.toml`, which holds the exact coordinates; the stdlib is always there. Python: pin names only, such as `["fastapi", "pytest"]`, each a dependency group of `crates/content/data/python-examples/pyproject.toml`, installed from its `uv.lock`. JavaScript/TypeScript: pin names only, such as `["fastify", "pg"]`, each from `lambdariaPins` in `crates/content/data/js-ts-examples/package.json`, installed from its `package-lock.json`; `typescript` and `@types/node` are always there. Go: pin names only, such as `["pgx"]`, each from `crates/content/data/go-examples/pins.toml`, whose modules `go.mod` pins and `go.sum` hashes; the standard library is always there. C#: pin names only, such as `["npgsql", "xunit"]`, each from `crates/content/data/csharp-examples/pins.toml`, whose packages `Directory.Packages.props` pins and `packages.lock.json` hashes; the base class library is always there. PHP: pin names only, such as `["psr7", "phpunit"]`, each from `extra.lambdaria-pins` in `crates/content/data/php-examples/composer.json`, installed from its `composer.lock`; PHP's own extensions are always there. C and C++: pin names only, such as `["json", "doctest"]`, each from `crates/content/data/c-cpp-examples/pins.toml`, which holds the version and SHA-256; the standard libraries are always there. Ruby: pin names only, such as `["rails", "pg"]`, each from `crates/content/data/ruby-examples/pins.toml`, whose gems the `Gemfile` pins and `Gemfile.lock` hashes; Ruby's core and default gems are always there, bundled gems such as `csv` are not. They belong to the file's own language (`files.lang`). |
| `files.transcript` | no | `example` only, any track: `true` marks a **transcript**, shown with its output but never run (see Shell examples and transcripts). Its first code line must be a comment starting with `# Transcript` in `en.md` (`# Transcrição` in `pt.md`), and it must have an output. |
| `files.slot` | `trap`, `incident` | The slot id that links to the assessment half. |
| `[[chapters.files.variants]]` | no | `idea` and `example` only: another track's version of the file ([ADR 035](adr/035-track-variants-in-the-core.md)), with `track` (a language track other than the file's own), `name` (its file name, as `files.name`) and, for an example, `command` and `deps` (as `files.command` and `files.deps`, in that track's language). At most one per track. Its code is a block in the same `##` section (see Track variants). |
| `[[chapters.variants]]` | no | A language-bound chapter (`bound`) only: another track's version of the whole chapter ([ADR 035](adr/035-track-variants-in-the-core.md)), with `track` (a language track other than `bound`) and its own `[[chapters.variants.files]]` (the same keys as `[[chapters.files]]`, without `variants`). It has no `index`: it keeps its chapter's, and its slot ids are new ones, unique within the master. |

The check rejects any key that only assessment uses (`answer`, `correct`,
`line`, `bug_line`, `right`, `q`, `options`, `why`, `hint`), in `meta.toml`,
front matter and every TOML block of a lesson.

### Language files `pt.md` and `en.md`

A lesson file is Markdown with TOML front matter between `+++` lines.

**Front matter:**

| Key | Meaning |
|---|---|
| `title` | The master's title. |
| `npc` | The master NPC's name. |
| `hello` | The NPC's greeting lines, in order. |
| `after` | The NPC's line once the lesson is done. |
| `[techniques.<id>]` | `name` and `desc` of each technique listed in `meta.toml`. |
| `[track_titles]` | Optional: the master's title for a track, such as `rust = "Money in Rust"`, for a core master whose required chapters are all language-bound, or whose chapter 1 is neutral and every other required chapter is bound to one language. `check` refuses a blank title and a track with no chapter or file variant in the lesson. Both languages list the same tracks. The game shows it to the players of that track wherever it names the master; everyone else (Java players, guests, a track with no title here) sees `title` ([ADR 035](adr/035-track-variants-in-the-core.md)). |
| `[[further_reading]]` | Optional: books to read after the lesson, shown at its end. See **Further reading** below. |

**Further reading.** A lesson may end with a list of books, one
`[[further_reading]]` table per book, at the end of the front matter. The
game shows it at the end of the lesson, in the master's dialogue, under the
heading "Para ir além" (EN: "Further reading"), each book as
"<title> — <author>, <chapter>", or "<title> — <author>" when the entry
has no `chapter`. The title is a link only when the entry has a
`publisher_url`.

| Key | Required | Meaning |
|---|---|---|
| `title` | yes | The book's title, as published (not translated). |
| `author` | yes | The author or authors, as the lesson's language writes the list ("Ana Author and Bruno Writer" / "Ana Author e Bruno Writer"). |
| `chapter` | no | Free short text in the lesson's language: which part to read, such as "chapter 11" / "capítulo 11", "Parts 3-4" / "partes 3-4", or "the chapters on bounded contexts". Leave it out when the reading is the whole book; never guess one. |
| `publisher_url` | no | The book's page on its publisher's official site, `https://` only, on a domain of the publisher allowlist. Leave it out when unsure. |

```toml
[[further_reading]]
title = "Example Title"
author = "Ana Author"
chapter = "chapters 4-7 and 11"
publisher_url = "https://www.example-press.com/example-title"
```

The list lives in each language file, not in `meta.toml`, because the
chapter text and the "and" between authors are translated. PT and EN list
the same books in the same order, with the same `title` and
`publisher_url`; only `author` and `chapter` are written per language.

`content check` fails when:

- an entry's `title` or `author` is missing or blank, or its `chapter` is
  written but blank (the error names the master and the entry's position,
  from 1);
- a `publisher_url` does not start with `https://`, has no readable host
  (or a `user@` part), or its host is not an allowlisted domain or a
  subdomain of one (`www.oreilly.com` passes for `oreilly.com`;
  `oreilly.com.evil.net` does not);
- PT and EN list different titles or links.

**The publisher allowlist** is `content/publisher-allowlist.txt`: one
domain per line, `#` starts a comment, blank lines are skipped, case does
not matter. The check reads it as text and never goes to the network. If
the file is missing, every `publisher_url` fails. To add a domain, open a
pull request that adds one line with the publisher's own official site
(where the publisher sells or describes its books) and say in the
description which publisher it is. Never add a download, mirror,
file-sharing or reseller site; a reviewer checks the domain before merging.

**Body:**

- One `#` heading per chapter, in the order of `[[chapters]]`. The heading
  text is the chapter title.
- Right under it, a bullet list: the chapter summary.
- One `##` heading per IDE file, in the order of `[[chapters.files]]`. The
  heading text is the file name in this language. Its section holds, in
  this order:
  1. **the file content**, as one fenced block whose info string is the
     file's `lang`. Idea files are fenced too (`md` or `log`), so line
     numbers are unambiguous and headings inside them do not clash with the
     chapter headings. When the content itself contains a fence, the outer
     fence is one backtick longer;
  2. `example` only: an `output` block, the real output of running the code;
  3. optionally a `notes` block: TOML, line number → note, for lines of the
     file content;
  4. zero or more `panel` blocks: TOML, one side panel each (see below).
- A `trap` or `incident` file section holds only its slot line:
  `{{quiz:<slot-id>}}`. Its code, log, notes, panels, hint and explanation
  live in `lambdaria-quiz`.

**Track variants** ([ADR 035](adr/035-track-variants-in-the-core.md)). The
info string of a code block names its language. A track language (`java`,
`kotlin`, `rust`, ...) makes the block that track's variant; any other
language (`sql`, `yaml`, `bash`, `md`, ...) is shown to every track. A
player sees their track's variant, else one shown to every track, else the
file's own code with the notice "shown in X" (spec 7.1); a guest sees the
file's own code.

- **Track marks.** `{track=<id>}` goes only on a `#` chapter heading;
  `check` refuses it on a `##` file heading.
- **A file's variant.** The first block of a section is the file's own
  code, named by the `##` heading. Every later block must have a track
  language. Another track's variant is a later block
  in the same section, with that track's info string followed by
  `name=<file>`, its file name in this language, and then its own `output`
  and `notes`. `meta.toml` lists it in `[[chapters.files.variants]]` with
  its neutral `name`, `command` and `deps`; the shown command is the
  variant's `command` with its `name` replaced by the block's, as for the
  file itself. PT and EN both name the file, with the same extension.

  ```toml
  [[chapters.files]]
  name = "Rtt.java"
  role = "example"
  lang = "java"
  command = "java Rtt.java"

  [[chapters.files.variants]]
  track = "rust"
  name = "rtt.rs"
  command = "cargo run --bin rtt"
  ```

  ````md
  ## Rtt.java

  ```java
  ...
  ```

  ```output
  rtt = 60 ms
  ```

  ```rust name=rtt.rs
  ...
  ```

  ```output
  rtt = 60 ms
  ```
  ````

- **A chapter's variant.** A language-bound chapter (`bound = "java"`) may
  have another track's version, with its own title, summary, files, notes,
  panels and slots. In `pt.md` and `en.md` it is a `#` heading with a
  `{track=<id>}` suffix, right after its chapter's files, followed by its
  summary and `##` sections as usual; `meta.toml` lists it in
  `[[chapters.variants]]`. It keeps its chapter's index, so progress and
  reviews count the same chapters for every track. The checks run on it as
  on any chapter: files against `meta.toml`, note lines, lengths and PT/EN
  parity.

  ```md
  # Money in Java

  - ...

  ## Money.java

  ...

  # Money in Rust {track=rust}

  - ...

  ## money.rs

  ...
  ```

**Code per language** (owner decision 1 of the C0 plan). Each language has
its own copy of the code. PT keeps the Atlas code verbatim. EN translates
identifiers, strings and comments, keeps the **same number of lines**, and
re-runs the code for its `output`. If the EN file name differs, the `##`
heading carries it, and the shown command is `files.command` with
`files.name` replaced by the heading's name (for Rust also its stem:
`cargo run --bin regras` in PT, `cargo run --bin borrow_rules` in EN; for
Kotlin also the jar and the class: `java -jar preco.jar` and `PrecoKt` in
PT, `java -jar price.jar` and `PriceKt` in EN).

**Real outputs** (`lambdaria-content run-examples <content-dir> [--lang pt|en]
[--only <island>] [--track java|rust|kotlin|python]`, ADR 017 and ADR 034). Each language
has its own runner; `--track` runs one of them, and a missing toolchain for a
track that has examples is an error. Each `java` block of an `example` file that
has an `output` is written under the heading's file name and run with
`java --source 21`, with `files.deps` on the classpath and any `-D...`
options of `files.command`; it may run for 30 s. Its stdout (plus stderr
when the `output` shows an exception) must equal the `output` block,
ignoring carriage returns, trailing whitespace on each line and trailing
newlines. As in the Atlas `conferir-java.js`, an example that does not
compile with `--source 21` is run again without it; if that matches, it is
a warning ("needs a newer Java"), not an error. An example listed in
`crates/content/data/run-examples-varies.toml` (master path, file name,
required reason, optional `track` that defaults to `java`; ADR 017) must
still finish cleanly (exit code 0 and no
exception, unless its `output` ends with an uncaught exception, which the run
must then end with too; no timeout), but its output is not
compared: a warning ("output varies by machine"). On the repo's own
`content/` tree, an entry that names no example, or one listed twice, fails;
on any other tree (a test fixture, a draft folder) the list still marks the
examples it names, but its entries are not checked against that tree. The jars come from one generated `pom.xml` (`mvn dependency:copy`,
only the listed coordinates, no transitive ones). The `content` workflow
runs it on the PT and EN examples.

Each `rust` block of an `example` file that has an `output` is run on the
pinned toolchain (`crates/content/data/rust-examples/rust-toolchain.toml`,
an exact release, not the game's `stable`; ADR 034). The run generates one
Cargo workspace with `edition = "2024"`: one member per example, whose code
is `src/bin/<stem>.rs` (the heading's file name, or a variant's
`name=<file>`, so `<stem>` uses only letters, digits and `_`), depending
only on its own `files.deps` (a variant's own `deps`), with the
versions of the pin table and its committed `Cargo.lock`. The crates are
built once for the whole run (15 minutes at most); then each example is
judged by its `files.command` (`cargo run --bin <stem>` when there is none):

| `files.command` | What is compared with the `output` block |
|---|---|
| `cargo run --bin <stem>` | stdout, for up to 30 s. Stderr too when the `output` shows a panic (`thread 'main' panicked at`), and then the exit code must be 101. |
| `cargo build --bin <stem>` | The compiler's stderr. The build must fail: a program shown not compiling on purpose. |
| `cargo test --bin <stem>` | stdout of the tests, run one at a time, for up to 30 s. The exit code is 0, or 101 when the `output` shows `test result: FAILED`. |
| `cargo clippy --bin <stem>` | Clippy's stderr. The build must succeed. |

Each may add `--release`. Before comparing, the run rewrites what is
particular to it: paths to the code become the heading's file name
(`--> borrow_rules.rs:4:5`), the generated package name becomes the stem,
cargo's status lines (`Compiling`, `Finished`, `Running`, ...) and leading
blank lines are dropped, the panic line loses its thread id (`thread 'main'
panicked at`), and a test run's time reads `finished in 0.00s`. Write the
`output` in that form. A program that uses `sqlx` gets a fresh PostgreSQL
database for its run, in `DATABASE_URL`; use `sqlx::query`, not the
`query!` macros (they would need a database to build). For example:

```toml
[[chapters.files]]
name = "borrow_rules.rs"
role = "example"
lang = "rust"
command = "cargo build --bin borrow_rules"
```

````md
## borrow_rules.rs

```rust
fn main() {
    let text = String::from("hi");
    let owner = text;
    println!("{text} {owner}");
}
```

```output
error[E0382]: borrow of moved value: `text`
 --> borrow_rules.rs:4:16
  |
2 |     let text = String::from("hi");
  |         ---- move occurs because `text` has type `String`, which does not implement the `Copy` trait
3 |     let owner = text;
  |                 ---- value moved here
4 |     println!("{text} {owner}");
  |                ^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let owner = text.clone();
  |                     ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `borrow_rules` (bin "borrow_rules") due to 1 previous error
```
````

The `content` workflow runs the Rust examples in a job of their own, in PT
and EN.

Each `kotlin` block of an `example` file that has an `output` is compiled
with the pinned compiler (`crates/content/data/kotlin-examples/kotlin-version.toml`,
an exact release; ADR 034) on JDK 25, under the heading's file name (or a
variant's `name=<file>`), so the name is `<name>.kt` with only ASCII
letters, digits and `_`, not starting with a digit. Its classpath is the
stdlib plus its own `files.deps` (pin names of `pins.toml`, resolved
transitively and checked against the committed `lock.txt`), so an import
of an undeclared library does not compile. All the run's examples compile
first, in one batch (15 minutes at most); then each is judged by its
`files.command`, where `<file>` is the heading's file name, `<name>` its
stem and `<Class>` the file's class (`preco.kt` gives `PrecoKt`) or a class
named like the file:

| `files.command` | What is compared with the `output` block |
|---|---|
| `kotlinc <file> -include-runtime -d <name>.jar && java -jar <name>.jar` (the default) | stdout, for up to 30 s. Stdout and stderr when the `output` shows an uncaught exception (`Exception in thread "main"`), and then the exit code must be 1. |
| `kotlinc -cp "libs/*" <file> -d out && java -cp "out:libs/*" <Class>` | The same, with the example's pins (`libs/`). Without pins: `kotlinc <file> -d out && java -cp out <Class>`. |
| `kotlinc <file>` (optionally `-cp "libs/*"`) | The compiler's diagnostics. The compile must fail: a program shown not compiling on purpose. |
| `kotlinc -cp "libs/*" <file> -d out && java -jar libs/junit-platform-console-standalone.jar execute -cp "out:libs/*" --select-class <Class>` | The JUnit console launcher's stdout (run with `--disable-banner --disable-ansi-colors --details=tree`; `deps` must include `junit-console`). The exit code is 0, or 1 when the `output` shows failed tests. |
| `kotlinc <file> -d out && javap -c -p -cp out <Class>` (optionally `-cp "libs/*"` on `kotlinc`) | `javap`'s stdout. |

`kotlinc` may also get flags that change meaning (`-jvm-target 17`,
`-Werror`, `-opt-in=...`), which the compile then gets too; paths, the
stdlib and plugins are the runner's (`-d`, `-cp` other than `"libs/*"`,
`-no-stdlib`, `-Xplugin` are refused). Before comparing, the run rewrites
what is particular to it: paths to the code become the heading's file name
(`preco.kt:3:5: error: ...`), the compiler's `info:` lines and the JVM's
`WARNING:` and `Picked up` notices are dropped (warnings about the code
stay), a test run's time reads `Test run finished after 0 ms`, and a
coroutine's identity hash in an exception reads `@0`; the `output` may
show the real values of those two. A program with the `postgresql` pin
gets a fresh PostgreSQL database for its run, as a JDBC URL in
`JDBC_DATABASE_URL`. For example:

```toml
[[chapters.files]]
name = "preco.kt"
role = "example"
lang = "kotlin"
command = "kotlinc preco.kt"
```

````md
## preco.kt

```kotlin
fun main() {
    val preco = 10
    preco = 12
    val cupom: String? = null
    println(cupom.length)
}
```

```output
preco.kt:3:5: error: 'val' cannot be reassigned.
    preco = 12
    ^^^^^
preco.kt:5:18: error: unsafe call on receiver of nullable type 'String?'. Consider using a safe call '?.' or non-null asserted call '!!.'.
    println(cupom.length)
                 ^
```
````

The `content` workflow runs the Kotlin examples in a job of their own, in
PT and EN.

**Python.** Each `python` block of an `example` file that has an `output`
runs with the pinned CPython (`crates/content/data/python-examples/.python-version`,
installed by the pinned uv, ADR 034) in an environment that holds only the
example's pins: `files.deps` lists pin names, each a dependency group of
`crates/content/data/python-examples/pyproject.toml` (`fastapi`,
`pydantic`, `sqlalchemy`, `pytest`, `mypy`, `ruff`, `numpy`), installed
from `uv.lock` with hashes. An undeclared import fails with
`ModuleNotFoundError`. The file name is `<module>.py`, the module an ASCII
identifier (`preco.py`; test files `test_preco.py`). `files.command` is
one of six shapes (`<file>` is the file name; without a command, the
first):

| `files.command` | Compared |
|---|---|
| `python3 <file>`, optionally `-W error` and/or `-X dev` before `<file>` | stdout, for up to 30 s. Stdout and stderr when the `output` shows a traceback (`Traceback (most recent call last):`) or a `SyntaxError`, and then the exit code must be 1. |
| `python3 -m pytest -q <file>` or `python3 -m pytest -v <file>` | pytest's stdout (`deps` must include `pytest`). The exit code is 0, or 1 when the `output` shows failed tests. |
| `python3 -m mypy --strict <file>` | mypy's stdout (`deps` must include `mypy`). The exit code is 0 when the `output` ends in `Success: no issues found`, else 1. |
| `ruff check <file>` or `ruff format --diff <file>` | Ruff's stdout then stderr (`deps` must include `ruff`). The exit code is 1 when the `output` shows findings or a diff, else 0. |
| `python3 -m dis <file>` | `dis`'s stdout. |
| `python3 -m cProfile -s ncalls <file>` | stdout, with the timings normalized. |

Paths become the heading's file name (`File "preco.py", line 4`), paths
into libraries `.../site-packages/` or `.../lib/python3.15/`, `at 0x...`
addresses `at 0x0` in tracebacks and `dis`, pytest's duration `in 0.00s`
(and its platform, rootdir and `====` padding), and cProfile's timings
`0.000`, on both sides. `PYTHONHASHSEED` is not fixed: an example must not
print a `set` of strings unsorted. With the `sqlalchemy` pin the example
gets a fresh PostgreSQL database as its own `DATABASE_URL`
(`postgresql+pg8000://...`); `run-examples` needs `DATABASE_URL` then. A
mypy error shown on purpose:

```toml
[[chapters.files]]
name = "preco.py"
role = "example"
lang = "python"
command = "python3 -m mypy --strict preco.py"
deps = ["mypy"]
```

````md
## preco.py

```python
def preco(centavos: int) -> str:
    return centavos / 100
```

```output
preco.py:2: error: Incompatible return value type (got "float", expected "str")  [return-value]
Found 1 error in 1 file (checked 1 source file)
```
````

The `content` workflow runs the Python examples in a job of their own, in
PT and EN.

**JavaScript/TypeScript.** Each `javascript`/`js` or `typescript`/`ts`
block of an `example` file that has an `output` runs with the pinned
Node.js (`crates/content/data/js-ts-examples/.node-version`, ADR 034).
`.ts` files run as they are, by Node's type stripping, so only erasable
TypeScript runs (no `enum`, runtime `namespace` or parameter
properties). `files.deps` lists pin names from `lambdariaPins` in
`crates/content/data/js-ts-examples/package.json` (`fastify`,
`fastify-rate-limit`, `pg`, `ws`, `zod`, `eslint`, `prettier`), installed
once from `package-lock.json`. Every `import`, `export ... from`,
`import('...')` and `require('...')` must name a `node:` built-in, a
relative path or a package the example's pins allow, as a string literal;
anything else stops the run before it starts. The file name is ASCII
with `.js`, `.mjs`, `.ts` or `.mts`, matching the block (`preco.ts`; test
files `preco.test.ts`); each example is an ES module. **Every TypeScript
example is type-checked** with the pinned `tsc` and the shared
`tsconfig.json` (strict, `erasableSyntaxOnly`, `verbatimModuleSyntax`): a
run or test example with a type error fails with `tsc`'s diagnostics.
`files.command` is one of five shapes (`<file>` is the file name; without
a command, the first):

| `files.command` | Compared |
|---|---|
| `node <file>`, optionally `--allow-natives-syntax`, `--expose-gc` and/or `--stack-trace-limit=<n>` before `<file>` | stdout, for up to 30 s. Stdout and stderr when the `output` shows an uncaught error (it ends with the `Node.js v26...` line) or a `SyntaxError`, and then the exit code must be 1. |
| `node --test --test-reporter=spec <file>` | the spec reporter's stdout. The exit code is 0, or 1 when the `output` shows failed tests. |
| `npx tsc --noEmit`, optionally with stricter options (`--noUncheckedIndexedAccess`, `--exactOptionalPropertyTypes`, `--noImplicitReturns`, `--noImplicitOverride`, `--noFallthroughCasesInSwitch`, `--noPropertyAccessFromIndexSignature`, `--noUnusedLocals`, `--noUnusedParameters`) | `tsc`'s diagnostics for the example's own file (TypeScript only). The exit code is non-zero when the `output` shows `error TS...` lines, else 0. |
| `npx eslint <file>` or `npx prettier --check <file>` | the tool's stdout then stderr (`deps` must include `eslint` or `prettier`). The exit code is 1 when the `output` shows findings, else 0. |
| `node --print-bytecode --print-bytecode-filter=<name> <file>` | the V8 bytecode listing of function `<name>`. The name is not translated: it must be the same function name in PT and EN. |

Paths become the heading's file name (`preco.ts:4`, `at total
(preco.ts:4:9)`, `file://` URLs too), paths into the installed libraries
`node_modules/...`, test durations `(0ms)` and `duration_ms 0`, and
bytecode addresses `0x0`, on both sides. The runner sets `TZ=UTC` and
`LANG=C.UTF-8`: dates and `Intl` output should name their time zone and
locale. With the `pg` pin the example gets a fresh PostgreSQL database
as its own `DATABASE_URL`; `run-examples` needs `DATABASE_URL` then.
Examples may listen only on `127.0.0.1` (port `0`). A type error shown on
purpose:

```toml
[[chapters.files]]
name = "tipos.ts"
role = "example"
lang = "typescript"
command = "npx tsc --noEmit"
```

````md
## tipos.ts

```typescript
function dobro(n: number): number {
  return n * 2;
}

console.log(dobro("3"));
```

```output
tipos.ts(5,19): error TS2345: Argument of type 'string' is not assignable to parameter of type 'number'.
```
````

The `content` workflow runs the JavaScript/TypeScript examples in a job
of their own, in PT and EN.

**Go.** Each `go`/`golang` block of an `example` file that has an
`output` runs with the pinned Go toolchain (the `toolchain` line of
`crates/content/data/go-examples/go.mod`, ADR 034), inside one module
shared by every example. `files.deps` lists pin names from
`crates/content/data/go-examples/pins.toml` (`pgx`, `websocket`,
`x-sync`), whose exact versions are in `go.mod` and whose hashes are in
`go.sum`; nothing is downloaded after the first step of a run. Every
import must be the standard library or a path a pin of the example
allows; anything else stops the run before it starts. The file name is
ASCII letters, digits and `_`, ends in `.go` and has no `_linux`/`_amd64`
style suffix (`preco.go`; test files `preco_test.go`). **Every Go file
must be `gofmt`-formatted** (except a syntax error shown on purpose), and
every example outside `go/go-fundamentals` must pass `go vet`: an example
that fails either check fails without running. `files.command` is one of
seven shapes (`<file>` is the file name; without a command, the first),
optionally after one of `GODEBUG=`, `GOGC=`, `GOMEMLIMIT=`, `GOMAXPROCS=`
or `GOTRACEBACK=` with a plain value:

| `files.command` | Compared |
|---|---|
| `go run <file>` | stdout, for up to 30 s. Stdout and stderr when the `output` shows a `panic:` or `fatal error:` line or ends with `exit status N`, and then the exit code must be 1. |
| `go build <file>` | the compiler's errors, starting with `# command-line-arguments`. |
| `go vet <file>` | vet's findings; an empty `output` means none. |
| `go build -gcflags=-m <file>` | the escape-analysis lines. |
| `go test <file>` or `go test -v <file>`, each optionally with `-run <regexp>` before `<file>` | the test output (`_test.go` file). The exit code is 0, or 1 when the `output` shows `--- FAIL` or `FAIL`. |
| `go run -race <file>` or `go test -race <file>` | stdout and stderr, which must show `WARNING: DATA RACE`. |
| `go test -run '^$' -bench <regexp> -benchtime <N>x -benchmem <file>` | the benchmark lines (`_test.go` file), with a fixed iteration count. |

A `-run` or `-bench` pattern is not translated: it must match in PT and
EN (`-run Fuzz`, `-bench .`). Paths become the file name (`./preco.go:4:2`
as the compiler prints it, `preco.go:12 +0x0` in a stack trace), paths
into Go's sources `$GOROOT/src/...` and into the modules `$GOMODCACHE/...`;
after a `panic:`, `fatal error:` or race report, addresses become `0x0`,
frame arguments `(...)` and goroutine ids `N`; test durations become
`(0.00s)` and `0.000s`; benchmark lines lose the `-<procs>` suffix and the
`ns/op` value, and the `goos`/`goarch`/`pkg`/`cpu` header gets fixed
values. All of this applies on both sides, so the `output` may be pasted
from a terminal. The runner sets `TZ=UTC` and `LANG=C.UTF-8`. With the
`pgx` pin the example gets a fresh PostgreSQL database as its own
`DATABASE_URL`; `run-examples` needs `DATABASE_URL` then. Examples may
listen only on `127.0.0.1` (port `0`, as `httptest` does). A compile error
shown on purpose:

```toml
[[chapters.files]]
name = "sobra.go"
role = "example"
lang = "go"
command = "go build sobra.go"
```

````md
## sobra.go

```go
package main

func main() {
	x := 1
}
```

```output
# command-line-arguments
./sobra.go:4:2: declared and not used: x
```
````

The `content` workflow runs the Go examples in a job of their own, in PT
and EN.

**C#.** Each `csharp`/`cs` block of an `example` file that has an `output`
runs as a file-based app (`dotnet run <File>.cs`) on the SDK pinned in
`crates/content/data/csharp-examples/global.json` ([ADR 034](adr/034-per-language-example-runners.md),
"C#"). Install it with `./dotnet-install.sh --jsonfile
crates/content/data/csharp-examples/global.json`; the runner refuses any
other SDK. The file name is the `##` heading and must be a valid assembly
name (`Hello.cs`; letters, digits and `_`, starting with a letter). A
`#:package <Name>` line is allowed only for a package the example's
`files.deps` pins, and carries no version (`Directory.Packages.props` does).
Test files end in `Tests.cs` and run as `dotnet run` too (xUnit v3, dep
`xunit`); give the test class a name other than the file's stem. A file
shown with `dotnet build` must print compiler diagnostics. Outside
`csharp-fundamentals` a build with a warning fails the example, and every
file must pass `dotnet format whitespace`. A run or a test compares stdout
only. When the `output` of a run shows an unhandled exception, stdout and
stderr are compared together and the exit code must be 134. A `dotnet build`
example compares the diagnostics found in stdout and stderr. Paths, ANSI
colors, test durations and the xUnit version header are normalized. Pass
a culture to anything that formats numbers or dates (`CultureInfo`), as the
default one is the machine's. Examples with a database dep get a fresh
database in `ConnectionStrings__Default`. The varies key is `csharp`.

The `content` workflow runs the C# examples in a job of their own, in PT
and EN.

**PHP.** Each `php` block of an `example` file that has an `output` runs
on the PHP release of `crates/content/data/php-examples/php-version.toml`
([ADR 034](adr/034-per-language-example-runners.md), "PHP"), always as
`php -n -c <that folder's php.ini>`, so no setting of the machine is read.
The easiest way to have it is the image named there, with
`docker-php-ext-install pdo_pgsql pcntl bcmath intl` and the pinned
Composer on `PATH` (or named by `LAMBDARIA_COMPOSER_PHAR`). The file name is
the `##` heading: letters, digits and `_`, starting with a letter, ending in
`.php`; a test file ends in `Test.php`. `files.command` picks the mode, and
its file must be the heading's:

| Command | Compared with `output` |
|---|---|
| `php <file>` (the default), with up to three `-d name=value` before the file | stdout; stderr after it when the output shows a `Warning:`, `Notice:`, `Deprecated:`, `Fatal error:` or `Parse error:` line. Exit code 0, or 255 for a fatal or parse error, or `N` when the output ends with `exit status N`. |
| `php -l <file>` | stderr then stdout. Exit code 0 with `No syntax errors detected`, else 255. |
| `vendor/bin/phpunit <file>Test.php`, with `--filter <name>` or `--testdox` | stdout. Exit code 0, 1 with `FAILURES!`, 2 with `ERRORS!`. Needs the `phpunit` dep. |
| `vendor/bin/phpstan analyse --level <0-10 or max> <file>` | stdout. Exit code 0 with `[OK] No errors`, else 1. |

The `-d` names are `error_reporting`, `display_errors`, `zend.assertions`,
`memory_limit`, `opcache.enable_cli`, `opcache.jit`,
`opcache.jit_buffer_size`, `precision`, `session.use_strict_mode`,
`session.cookie_httponly` and `session.cookie_samesite`; a value holds only
letters, digits, `_`, `.` and `-`.

An example with `deps` starts with
`require __DIR__ . '/vendor/autoload.php';` and may only name PHP's own
classes, its own namespaces and the namespaces of its pins. A `new` with a
class name built at run time needs ` # dynamic-class` at the end of
`files.command`. Every file is linted, and run and test examples outside
`php/php-fundamentals` must pass PHPStan at level 8. An example with the
`pdo-pgsql` dep gets a fresh database: `getenv('DATABASE_URL')` is a PDO DSN,
with `getenv('DB_USER')` and `getenv('DB_PASSWORD')`. Absolute paths are
removed, and object handles, resource ids, PHPUnit's time and memory and the
size in "Allowed memory size exhausted" are normalized. The varies key is
`php`.

```php
<?php

declare(strict_types=1);

$pdo = new PDO(
    (string) getenv('DATABASE_URL'),
    (string) getenv('DB_USER'),
    (string) getenv('DB_PASSWORD'),
);
```

The `content` workflow runs the PHP examples in a job of their own, in PT
and EN.

**C and C++.** Each `c`, `cpp` or `c++` block of an `example` file that has
an `output` is built and run with the LLVM release of
`crates/content/data/c-cpp-examples/toolchain.toml`
([ADR 034](adr/034-per-language-example-runners.md), "C and C++"): `c` is C23,
`cpp` and `c++` are C++23 with libc++. These examples need x86-64 Linux
(Ubuntu 24.04), that archive with its `bin` on `PATH`, and the `valgrind`,
`libpq-dev` and `pkg-config` packages. The file name is the `##` heading:
letters, digits and `_`, starting with a letter, ending in `.c` or `.cpp`.
`files.command` picks the mode, and its file must be the heading's. Below,
`<cc>` is `clang -std=c23` or `clang++ -std=c++23 -stdlib=libc++`:

| Command | Compared with `output` |
|---|---|
| `<cc> -Wall -Wextra -g -fsanitize=address,undefined -o app <file> && ./app` (the default) | stdout; stderr after it when the output shows a sanitizer report, `runtime error:` or `Aborted`, and then a non-zero exit code. |
| `<cc> -Wall -Wextra -o app <file>` | the compiler's and linker's messages (not empty). Exit code 1 when they show `error:`, else 0. |
| `<cc> -Wall -Wextra -O2 -o app <file> && ./app` | stdout. Only beside a sanitized run of the same code. |
| `<cc> -Wall -Wextra -g -fsanitize=thread -o app <file> && ./app` | the ThreadSanitizer report. Exit code 66. |
| `<cc> -Wall -Wextra -g -O0 -o app <file> && valgrind --leak-check=full --error-exitcode=1 ./app` | the program's and Valgrind's output. |
| `clang-tidy --checks=<list> <file> -- <cc>` | the findings. |
| the sanitized run with `-o tests <file> && ./tests` | doctest's report; needs the `doctest` dep. |

A program that dies by a signal ends its output with the line bash prints
(`Segmentation fault`). A last line `exit status N` means that exit code.
After `-Wextra` and the mode's flags, a command may add `-Werror`,
`-Wconversion`, `-Wsign-conversion`, `-Wshadow`, `-Wformat=2`, `-pedantic`,
`-pthread`, `-fno-exceptions`,
`-D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_<NONE|FAST|EXTENSIVE|DEBUG>`,
`-D_FORTIFY_SOURCE=3` and `-I include`. A running command may set one of
`ASAN_OPTIONS=`, `UBSAN_OPTIONS=`, `TSAN_OPTIONS=` or `MALLOC_PERTURB_=`
before the program, as in `<build> && VAR=x ./app` (in Valgrind mode,
`<build> && VAR=x valgrind ... ./app`), so a reader who types the command gets
what the runner checked. Before the compiler it is an error, and compile and
tidy commands take none.

`files.deps` takes pin names: `doctest`, `json` (nlohmann/json), `httplib`
(cpp-httplib) and `libpq`; an example with `deps` needs a `files.command`
with `-I include` for the headers, or
`$(pkg-config --cflags --libs libpq)` after the file for `libpq`. An example
with the `libpq` dep gets a fresh database, in `DATABASE_URL`.

Every file must pass `clang-format` with the committed `.clang-format`, and
outside `c-cpp/c-fundamentals` a running example must build without warnings.
In the reports of the sanitizers and of Valgrind, and in the messages of the
compiler and linker, paths, process ids and addresses are normalized (what the
program prints stays as it is), and sanitizer reports are
cut to the frames of the example's file, so a lesson may paste what a
terminal shows. The varies key is `c-cpp`.

A race example orders its two accesses in time (`thrd_sleep` in the main
thread before its own access): between unordered threads, which one the
report names first changes from run to run. The sleep only orders the report:
it is neither synchronization nor a fix for the race, and the lesson must tell
the student so.

```cpp
#include <print>

int main() {
    std::println("hello");
}
```

The `content` workflow runs the C and C++ examples in a job of their own, in
PT and EN.

**Ruby.** Each `ruby` or `rb` block of an `example` file that has an
`output` runs on the Ruby release of
`crates/content/data/ruby-examples/.ruby-version`
([ADR 034](adr/034-per-language-example-runners.md), "Ruby"), for up to
30 s. The file name has ASCII letters, digits and `_` and ends in `.rb`; a
Minitest file ends in `_test.rb`, an RSpec file in `_spec.rb`.
`files.command` picks the mode (without one, `ruby <file>`):

| `files.command` | What is compared with the `output` block |
|---|---|
| `ruby <file>`, with any of `-w`, `-W:deprecated`, `--yjit`, `--disable-frozen-string-literal` | stdout; then stderr when the block shows a warning, an uncaught exception or a last line `exit status N` (the program called `exit N` or `abort`) |
| `ruby -c <file>` | `Syntax OK`, or the syntax error |
| `ruby <file>_test.rb` | the Minitest report (pin `minitest` or `rails`; seed 0 unless the command sets `SEED=`) |
| `rspec <file>_spec.rb`, optionally `--format documentation` | the RSpec report (pin `rspec`) |
| `rubocop <file>`, optionally `--only Department/Cop` | RuboCop's report |

A command may start with one of `RUBY_YJIT_ENABLE=`,
`RUBY_GC_HEAP_GROWTH_FACTOR=`, `RUBY_GC_MALLOC_LIMIT=`, `RACK_ENV=`,
`RAILS_ENV=` or `SEED=`. An example loads only the gems of its `files.deps`
pins. With the `pg` or `rails` pin it gets an empty database in
`DATABASE_URL`. Every file passes `ruby -c`, and run and test examples
outside `ruby/ruby-fundamentals` pass RuboCop with the committed
`.rubocop.yml`. No file may turn off every cop with `# rubocop:disable all`,
or a whole department with `# rubocop:disable Lint` (also `todo`, their
`-next` forms, and `push -Lint` / `next -Lint`); name the cops instead, such
as `Lint/UselessAssignment`. Before comparing, paths into installed gems and Ruby's
library on stack and warning lines become `$GEMS/...` and `$RUBY_LIB/...`,
addresses in `inspect` output become zeros and, in Minitest and RSpec
reports, times become zeros, so a lesson may paste what the terminal shows. The example's own file is written by its name alone (as
`ruby <file>` shows it), not with a folder. Print the results of threads,
Ractors and tasks after joining them, in a fixed order.

The `content` workflow runs the Ruby examples in a job of their own, in PT
and EN.

**Shell examples and transcripts.** An `example` file with `lang =
"bash"` (or `sh`) and an output runs as `bash <file>` on bash 5.2
(Ubuntu 24.04), whatever the track ([ADR 034](adr/034-per-language-example-runners.md),
"Shell"). `files.command` may be left out or be exactly `bash <file>`.
Each example runs in a fresh, empty folder that is its working folder and
its `HOME`, as an unprivileged user with no network, with only `HOME`,
`USER`, `LOGNAME`, `LC_ALL=C.UTF-8`, `TZ=UTC` and
`PATH=/usr/local/bin:/usr/bin:/bin` set and `umask 022`, for up to 30 s;
anything it leaves running is killed. Stdout and stderr are compared
together, in the order they were written. Before comparing, the folder's
path becomes `/home/dev/lab`, the user and group names `dev`, their ids
`1000` and the host name `server`; nothing else is normalized, so an
example must not print times, PIDs or inode numbers.

```toml
[[chapters.files]]
name = "contagem.sh"
role = "example"
lang = "bash"
command = "bash contagem.sh"
```

````md
## contagem.sh

```bash
printf 'b\na\nb\n' | sort | uniq -c
```

```output
      1 a
      2 b
```
````

What cannot run safely or deterministically in CI (`systemctl`,
`journalctl`, `ssh` to a host, `sudo`, `strace`, a Git history with real
hashes, Docker) is a **transcript**: `transcript = true` in `meta.toml`, and
a first line that says so and why. A transcript is never run;
`run-examples` counts it in its summary as "transcripts skipped (not
run)". It is legal on any example file in any track.

```toml
[[chapters.files]]
name = "servico.sh"
role = "example"
lang = "bash"
transcript = true
```

````md
## servico.sh

```bash
# Transcript: needs systemd
systemctl is-active ssh
```

```output
active
```
````

`run-examples` refuses to run shell examples as root, unless
`LAMBDARIA_SHELL_USER` names the unprivileged user to drop to (only the
`shell-examples` job sets it, on a throwaway machine). As a normal user it
runs them without network when `unshare --net --map-current-user` is
allowed, and otherwise warns that they are not sandboxed.

**Panel kinds.** A `panel` block has a `kind`, an optional `title` and an
optional `caption`, plus the fields of its kind. Non-text fields (`kind`,
`value`, `color`, `stacked`) must be equal in every language.

| `kind` | Atlas `lado.tipo` | Fields |
|---|---|---|
| `text` | `texto` | `lines`: list of strings |
| `list` | `lista` | `items`: list of strings |
| `flow` | `fluxo` | `steps`: list of strings, or a list of lists for parallel steps |
| `table` | `tabela` | `header`: list of strings; `rows`: list of lists |
| `bars` | `barras` | `unit`, `stacked` (bool), `items`: list of `{ label, value, color, text }` |

**Panel track.** A panel about one language may name its track, and then only
players of that track see it:

```toml
kind = "list"
track = "java"   # optional: a language track id
title = "In Spring"
items = ["..."]
```

Without `track`, everyone sees the panel. A guest has no track and sees every
panel. The rules `check content` enforces:

- `track` is a language track id; an unknown id and `core` are errors.
- Only panels of a `content/core/` lesson have it: the other folders are
  already one track's.
- In a chapter with track variants, the chapter as written cannot name the
  track of a variant, and a variant can name only its own track: nobody would
  see such a panel.
- PT and EN give the same `track` (or none) to the same panel.

A player whose track has no code in a file sees another track's code with a
notice, and still only the panels of their own track. A tagged panel counts
towards the chapter length of its track only, and `check-quiz` counts it as
taught to that track only. A master with a marked panel is checked once for
each marked track and once more without a track (`no track`), for a player who
sees none of the marked panels; the gap check does the same when a
prerequisite has one. The pass without a track reads the untagged panels only,
although a guest sees every panel. Panels of traps and incidents (in the quiz
files) have no `track`.

### `content/project/incidents/<id>/`

The on-call incidents of build mode (ADR 044), the same list for every
track's project. The folder may be missing: then there are no incidents.

```toml
# meta.toml
id = "slow-database"  # the folder's name
needs_stage = 3       # the stage the project must have passed, 0 to 8

[summary]             # one line per language, both required
pt = "Os tickets demoram para abrir."
en = "Tickets take long to open."
```

The summary shows under the title in the On call list; it is not in the
GitHub issue. It is one line of plain text, with no line break and at most
120 characters (characters, not bytes: an accented letter counts as one).
It tells only the **symptom**, what people see going wrong. It never gives
the cause, the fix or a hint of either: finding them is the exercise.

`pt.md` and `en.md` are both required. The first line is `# Title`; the rest
is the story in Markdown, at most 400 words. The stories are public. The title
is one line: like the summary, it has no line break of any kind, including the
Unicode ones such as U+2028, not even at its start or end. The file may use LF
or CRLF line endings.

An incident folder that cannot be read is reported once, with the system's
error, and so are `project/` and `incidents/` when they cannot be listed or
searched. A broken symlink where a folder should be is an error too, and so
is a file there: `project/` and `incidents/` hold folders only, apart from
hidden entries such as `.DS_Store`. The other incidents are checked even when
some part of the tree does not load.

A broken symlink in place of a content file (a lesson, a text, a baseline,
the ledger or the allowlist) is an error that names it, even when the file is
optional. A symlink to a real file is followed.

The title and the story travel inside a link to GitHub's new-issue page, so
the whole link has a limit too: 8,000 bytes, checked in each language on its
own, for a repository with the longest owner and name GitHub allows. The
link is percent-encoded: a plain letter or digit takes 1 byte, a space, line
break or symbol such as `#` takes 3, and an accented letter takes 6. A story
full of code can pass this limit well before 400 words.

### `content/<track>/workshop/<nn-slug>/`

The workshop exercises of build mode: short practice the player solves in
the browser. The `workshop` folder may be missing, and is never an island.
It holds folders only, apart from hidden entries.

A file standing where a folder should be is an error everywhere, so nothing
is left out in silence. In a track or island folder (in `lambdaria-quiz` too,
and in its `bosses/`), that is any file with no extension: a folder's name
has none. At the root of a tree, it is a file named like a track, `project`
(content) or `bosses` or `checks` (quiz).

```toml
# meta.toml
id = "ticket-total"              # the folder's name after its number
island = "python/python-basics"  # the island it practices, of this track
runtime = "python"               # the only runtime today
```

- All six files are required: `meta.toml`, `pt.md`, `en.md`, `start.py`,
  `tests.py` and `solution.py`. An unknown key or runtime is refused.
- The runtime must be the one of the exercise's track: `python` only under
  `content/python/`. A pull request that changes only another track does not
  start the Python job, so an exercise there could merge without being run.
- The folder is `<NN>-<id>`; `NN`, two digits, is only the order. An `id` is
  used once in the whole tree and, like every id, is never renamed.
- `pt.md` and `en.md` start with `# Title`; the rest is the statement in
  Markdown. The code is one for both languages.
- `tests.py` has the tests as plain `def test_...()` functions directly in
  the module, using `assert`. A method, an `async def`, a function inside an
  `if`, `for`, `try` or `with`, and an imported or assigned name do not
  count. Without at least one test the exercise is refused, because "no test
  failed" must not read as a pass.
- Some constructs in `tests.py` are refused because the check, which works
  without Python, does not read them. The error names the line and what to
  write instead, and never says that there is no test. They are:
  - an f-string whose `{}` hold a triple quote, a backslash, a comment, a
    string with braces (so also most nested f-strings), or a quote after the
    `:` of a format. `f"{prices['a']:>10}"` is fine; otherwise put the value
    in a variable first;
  - a line with nothing but a backslash;
  - a function whose name has a non-ASCII letter where `test_` would be, when
    the file has no other test. Accents after `test_`, in helpers such as
    `média`, in strings and in comments are fine;
  - a byte order mark at the start of the file, which Python refuses too.
- The player's code runs first, then the tests, in the same namespace, so a
  test calls the player's functions without importing them. Only the
  standard library is there.
- `solution.py` is public in the repository, but it is not in the content
  bundle, so no server answer can carry it.

`lambdaria-content check` checks all of this without Python. Then
`run-examples --track python` runs each exercise with uv and the pinned
CPython: the solution must pass the tests, within the time limit of the
examples, and the start must not. Tests that do not compile, or a program
that ends without an answer, are problems of their own and never count as
"the start fails".

That check and the browser run the same harness,
`crates/client/workshop/harness.py`, which has the last word on what a test
is. For a `tests.py` that is valid Python, what `check` accepts the harness
accepts as having a test; what `check` cannot read it refuses with one of the
messages above. Whether the file is valid Python only `run-examples` tells.
The interpreter is not the same: the browser's Pyodide has its own Python
version, which may be older than the pinned CPython, so keep to syntax and
library functions that both have.

## The assessment tree (private, `lambdaria-quiz`)

```text
lambdaria-quiz/
├── core/
│   └── networking/
│       └── 01-round-trip-time/   same path as in content/
│           ├── meta.toml         answer keys, tags, lines, natures
│           ├── pt.toml           question, trap and incident text
│           └── en.toml
├── java/
│   └── ...
├── bosses/
│   └── <boss-id>/
│       ├── meta.toml             island, required masters, right techniques
│       ├── pt.toml               names, attack and phase 2 text, lines
│       └── en.toml
├── checks/
│   ├── length-baseline.toml      known Atlas length findings (ADR 017)
│   ├── length-bias-baseline.toml islands over the longest or shortest limit
│   ├── length-middle-baseline.toml islands over the middle-length limit
│   ├── copy-baseline.toml        items already copied from their lesson
│   ├── parity-baseline.toml      items whose PT and EN code already differ
│   └── gaps-baseline.toml        known Atlas gap findings (ADR 017)
├── import/
│   └── atlas-snapshot.json       the one-shot Atlas export (ADR 016)
└── projects/
    └── <track>/reference/        the reference solution of the track project
                                  (code, not assessment; not read by the checks)
```

### Master `meta.toml` (private)

| Key | Meaning |
|---|---|
| `master` | The master id; must match the public `meta.toml` at the same path. |
| `[[questions]]` | One per chapter question. |
| `questions.id` | `c<chapter>-q<n>`, unique inside the master. Ids are never reused or renumbered. |
| `questions.chapter` | Chapter index. |
| `questions.type` | `choice`, `bug` or `complete`. |
| `questions.answer` | `choice`, `complete`: the right option index, from 0. |
| `questions.line` | `bug`: the bug line, from 1. |
| `questions.lang` | Language of the question's code, if it has code. |
| `questions.tag` | `"neutral"` or a track id (`"java"`). A question with code is tagged with that code's track. A question that needs a language's API, runtime, framework or syntax to answer is tagged with that track even without code. Every question of a language-bound chapter (`chapters.bound`) carries the chapter's track, or the track of one of its chapter variants (see Track variants below). |
| `questions.nature` | Optional: `practice` or `security`. |
| `[[questions.variants]]` | Optional: another track's version of the question, under the same id (see Track variants below). |
| `[[traps]]` | `slot`, `line` (the bug line, from 1), optional `nature`, optional `[[traps.variants]]`. |
| `[[incidents]]` | `slot`, `answer` (the right option index of its question), optional `[[incidents.variants]]`. |

### Master `pt.toml` and `en.toml` (private)

| Table | Keys |
|---|---|
| `[questions.<id>]` | `q`, `options` (`choice`, `complete`), `code` (`bug`, `complete`; optional for `choice`, shown between the question and its options), `why` |
| `[traps.<slot>]` | `code`, `hint`, `why`, optional `[[traps.<slot>.panels]]` |
| `[incidents.<slot>]` | `log`, optional `notes` (line → text), `q`, `options`, optional `hint` (a few Atlas incidents have none), `why`, optional `[[incidents.<slot>.panels]]` |

Same ids, same option counts and same code line counts in every language.

### Track variants (private)

A core chapter's code has one variant per track (spec 7.1, [ADR
035](adr/035-track-variants-in-the-core.md)), and so do the questions,
traps and incidents that show it. A question, trap or incident may carry
other tracks' versions **under the same id**, so progress, receipts and
reviews keep pointing at it.

- **Neutral data, per variant** (`meta.toml`): `track` (a language track,
  not the item's own, at most one variant per track) and the variant's
  own key.
  - `[[questions.variants]]`: `track`, `answer` or `line` (the question's
    `type`, which a variant keeps), `lang` (when it has code) and `tag`,
    which is the variant's `track`.
  - `[[traps.variants]]`: `track`, `line` and `lang` (a language of that
    track, such as `rust`), and an optional `name`.
  - `[[incidents.variants]]`: `track` and `answer`, and an optional `name`.
  - `name` is the file name the track's players see in the IDE tab, such
    as `change.rs` for a Rust variant of the trap file `Change.java`.
    Without it, the variant shows the lesson file's own name.
- **Text, per language** (`pt.toml`, `en.toml`): a
  `[<table>.<id>.variants.<track>]` table under the item, with the same
  keys as the item's own table (`q`, `options`, `code`, `why` for a
  question; `code`, `hint`, `why`, panels for a trap; `log`, `notes`, `q`,
  `options`, `hint`, `why`, panels for an incident). Every variant in
  `meta.toml` has its table in each language, and no other; a variant has
  no variants of its own.
- A variant's option count may differ from the original's, but PT and EN
  have the same option count (and code or log line count) for each
  variant. Its answer is among its options and its bug line in its code.
- **Language-bound chapters** (`chapters.bound`) have no same-id variants:
  their chapter variant (`[[chapters.variants]]` in the public
  `meta.toml`) has its own slots and its own questions, with new ids,
  tagged with the variant's track. The chapter itself asks the questions
  tagged with its `bound` track; each variant asks those tagged with its
  own.

```toml
# meta.toml
[[questions]]
id = "c1-q2"
chapter = 1
type = "choice"
answer = 1
lang = "java"
tag = "java"

[[questions.variants]]
track = "rust"
answer = 2
lang = "rust"
tag = "rust"

[[traps]]
slot = "c1-trap-1"
line = 2

[[traps.variants]]
track = "rust"
line = 3
lang = "rust"
name = "change.rs"
```

```toml
# en.toml
[questions.c1-q2]
q = "What does this print?"
code = "..."
options = ["...", "...", "..."]
why = "..."

[questions.c1-q2.variants.rust]
q = "What does this print?"
code = "..."
options = ["...", "...", "...", "..."]
why = "..."

[traps.c1-trap-1.variants.rust]
code = "..."
hint = "..."
why = "..."
```

**Who gets what.** The server picks for an account's track, the one chosen
at first login (M2): a language-bound chapter's variant for that track if
it has one (its slots and questions), else the chapter; and each question,
trap or incident's variant for that track, else the original. Reviews and
boss phase 2 items follow the same rule. A guest gets the originals.

**Checks per track.** `check-quiz` runs the length limits and both gap
checks once for Java, on the originals, and once more for each other
track that one of the master's variants is for (in the lesson or in the
assessment). That track's pass reads what its players read: the chapter
variant, one code block per file (the track's own, else one shown to
every track, else the original), and the track's question, trap
and incident variants. A finding that the Java pass also makes is reported
once, as Java's; a finding of another pass names its track. `stats
--by-tag` counts each variant by its own tag.

### Boss files (private)

`bosses/<boss-id>/meta.toml`:

| Key | Meaning |
|---|---|
| `id`, `atlas_id` | Boss id and its Atlas id. |
| `island` | `<track>/<island>`. The island's `island.toml` lists the boss id. |
| `requires` | The master ids that must be done before the fight. |
| `requires_bosses` | Optional: boss ids that must be beaten first (an Atlas final boss may require the island's middle boss). |
| `[[attacks]]` | Phase 1: `id`, `format` (`stack`, `log` or `ticket`), `right` (the right technique id). |
| `[[phase2]]` | Phase 2 items: `id` (`p2-<n>`), `type`, `answer` or `line`, `lang`, `tag`, optional `nature` and optional `[[phase2.variants]]`, as for questions. |

`bosses/<boss-id>/pt.toml` and `en.toml`: `name`; `[lines]` with `start`,
`phase2`, `defeat`, `victory` and `locked`; `[attacks.<id>]` with `name`,
`title`, `text` and `why`; `[phase2.<id>]` with `q`, `options`, `code` and
`why` (and `[phase2.<id>.variants.<track>]` for a variant).

### Length baseline (private)

`checks/length-baseline.toml` records the chapters that were already over
the length limit (550 words, 800 for the extra chapter, lesson and questions
together) in the Atlas itself. The conversion keeps the Atlas text, so
`check-quiz` skips these findings; any other finding fails (ADR 017).

```toml
[[chapters]]
master = "core/networking/01-round-trip-time"   # the path in both trees
lang = "pt"
chapter = 1
words = 568        # the count when recorded; a chapter that grows fails again
reason = "Over the limit in the Atlas source; kept as-is by the faithful conversion."
```

Every entry needs a `reason`. An entry whose finding is gone is stale and
fails the check, so a chapter that gets shortened also loses its entry.
An entry may name the `track` whose pass found it (see Track variants);
an entry without one is Java's, which reads the originals.

### Gap checks and the gaps baseline (private)

`check-quiz` also enforces "only ask what was taught before" (spec 7.3)
with two checks ported from the Atlas (`crates/content/src/gaps.rs`):

- **`lessons`** (`tools/checar-lacunas.js`): a trap's hint and `why`, an
  incident's question, `why` and hint, and a chapter question's `q` and
  `why`, against what the master taught up to and including that chapter:
  titles, summaries, idea files, example code and outputs, notes, panels,
  and the incidents' logs, notes and panels.
- **`questions`** (`tools/checar-lacunas-perguntas.js`): only the `why` of a
  chapter question or incident, cut where "Ponto extra" (EN: "Extra point")
  starts, against the same text plus the traps' `why` and the questions of
  the earlier chapters, and against the question's own `q`, options and
  code.

A term is a token inside backticks (split on anything but letters, digits,
`_`, `.` and `@`, longer than 3 characters, with a letter) or a CamelCase,
camelCase or `@Annotation` word. It is taught when the taught text contains
it, ignoring case. Each master starts from nothing, as in the Atlas; a
chapter's `prerequisites` add the text of the masters or chapters they name,
from any track. Each language is checked on its own text.

`checks/gaps-baseline.toml` records the findings that already exist in the
Atlas text, one entry per term:

```toml
[[gaps]]
master = "core/networking/01-round-trip-time"   # the path in both trees
lang = "pt"
check = "questions"   # or "lessons"
id = "c1-q2"          # the question id, or the trap or incident slot
term = "ClockSkew"
```

An entry may also carry `track = "rust"` (after `master`) for a finding of
that track's pass (see Track variants); an entry without one is Java's.

`lambdaria-content check-quiz --content <dir> --quiz <dir> --write-baseline`
rewrites the file from the current findings (sorted, so the same trees give
the same bytes) and then runs the check. `check-quiz` skips a recorded
finding; any other finding fails, naming the question and the term, and so
does an entry whose finding is gone. A new finding is fixed in the content
(teach the term, or declare a prerequisite), not added to the baseline.

### Length-bias gate and its baseline (private)

`check-quiz` also fails an island whose right option can be guessed by its
length. Per island (`<track>/<island>`) and per language:

- the island is measured once per track, on what a player of that track is
  asked: the track's variant of a question or incident where there is one,
  the original elsewhere, and the questions of the track's chapter version
  where a chapter has one. Java sees the originals. The island is judged by
  its worst track, separately for each direction;
- an item is a chapter question with options, or an incident, with at least 3
  options. Bug questions, traps and boss items are not counted;
- the right option may be the longest (counted in characters) in at most 45%
  of the items, the shortest in at most 45%, and one of middle length
  (neither) in at most 45%; exactly 45% passes;
- when `n` options tie for the longest or shortest and the right one is among
  them, the item counts as `1/n` for that end;
- the middle gets the rest of the item, `1 - longest - shortest`, so the three
  shares always add up to 1: two options tied for longest, one of them right,
  give 1/2 longest and 1/2 middle; with all `n` options tied it is `1/n`,
  `1/n` and `(n - 2)/n`;
- a track that sees fewer than 20 items in the island is not judged.

The output names the island, language, count, percentage and, when it is not
Java's view, the track. The staging import (`import-check`) does not run this
gate, so it never stops a deploy.

Two files record the islands already over the limit:
`checks/length-bias-baseline.toml` for `longest` and `shortest`, and
`checks/length-middle-baseline.toml` for `middle`. An entry in the wrong file
fails. Both have this form:

```toml
[[islands]]
island = "core/networking"
lang = "pt"
direction = "longest"   # or "shortest"; "middle" in the other file
percent = 52.39         # the worst track's value (rounded up)
```

An island that gets worse than its value fails; one that improves but is still
over 45% passes, with a warning to lower the value. An entry that is no longer
needed is stale and fails, and so does a repeated entry or a value outside
45 to 100.

`lambdaria-content check-quiz --content <dir> --quiz <dir>
--write-bias-baseline` creates the files. Once a file exists, the same command
only removes entries from it and lowers its values. `check-quiz` cannot tell a hand edit that
adds an island or raises a value from a recorded one: that values only go down
and that no new island enters is up to the review of the quiz diff.

### Copy gate and its baseline (private)

An assessment item must ask the player to use what the lesson taught, not to
recognise a sentence or a program of the lesson. `check-quiz` compares every
question, trap, incident and boss item with the lessons it assesses, in the
same language and as each track reads them: a master's items with its own
lesson, a boss's items with the lessons of the masters it requires.

**Code** (the `code` of a question or trap; in a "complete the gap" question,
with the right option put in the gap):

- both sides are read as tokens. Comments are dropped (`/* */` blocks too,
  except in languages that comment with `#`, and Python docstrings), and every number,
  string and bare name counts as the same number, string or name, so renaming
  variables or changing values hides nothing. Keywords and names after a `.`
  (methods, fields) are kept;
- the item is compared with the closest stretch of each code block of the
  lesson (token edit distance);
- at least 90% alike fails. Code shorter than 20 tokens is not judged;
- a prompt (a boss attack's `text` too) or an option that holds at least 90%
  of a whole lesson program (of 20 tokens or more) fails too, also inside
  Markdown backticks.

An item that names no code language uses its track's view; in the originals,
the language of the item's folder (`core` is Java).

**Text** (the question, each option, `why`, hint and each note, and a boss
attack's title, text and `why`, each field as one piece however many lines it
has; a log line by line, and also as a whole against each code block of the lesson,
whatever its language, and each output), against each line of the lesson: prose, summaries, the `md` files, comments, output, notes and panels.
Words are compared without case or punctuation:

- a run of 10 words or more taken from one lesson line fails;
- so does a run of 6 to 9 words that is at least 90% of the field. Not in a
  `log` line, which needs the 10 words: a standard runtime error line is the
  same everywhere.

**Compiler lines.** rustc words some lines the same way in every report, so
sharing them with a lesson proves no copy. A finding that is not in the
baseline must also hold when the logs, and the lesson code blocks and outputs
they are compared with as a whole, are read without these lines:

- a line that is only a `|` gutter, an underline and one of the borrow labels
  `borrow later used here`, `first borrow later used here`, `immutable borrow
  later used here` or `mutable borrow later used here`;
- the footer `Some errors have detailed explanations: E0382, E0502.`;
- the footer ``For more information about this error, try `rustc --explain
  E0502`.``, or the same with `an error`.

Only a whole line counts: the same words in a sentence, or after code, are
still compared. A finding that is in the baseline is measured on the whole
text. Boss items have no logs, so nothing changes for them.

The output names the quiz file, the item id, the measure, the percentage (how
alike the code is, or the share of the field that is copied) and the lesson
file and line, never the item text. The gate does not see a paraphrase, or a
program rewritten in a different shape: that is still up to the reviewer.
`import-check` does not run it, so it never stops a deploy.

`checks/copy-baseline.toml` records the items that were copies when the gate
started:

```toml
[[items]]
folder = "core/networking/01-round-trip-time"   # or "bosses/<id>"
id = "c1-q2"
lang = "en"
measure = "code"   # or "text"
track = "python"   # only when the text is that track's variant
field = "code"     # q, why, hint, log, option-0, note-2, title, text
percent = 93
```

A finding that is not recorded fails, and so does one above its recorded
value; one below it passes, with a warning to lower the value. An entry that
is no longer found is stale and fails, and so does a repeated entry. A new
finding is fixed by rewriting the item, not by adding it to the file.

To run it locally, with both repositories checked out:

```sh
cargo run -p lambdaria-content -- check-quiz --content content --quiz ../lambdaria-quiz
```

`--write-copy-baseline` creates the file. Once it exists, the same command
only removes entries and lowers values.

The baseline depends on the public lessons too. Editing a lesson can create a
new finding or leave an entry stale, and either turns the quiz `main` red; the
public CI does not run `check-quiz`, so run it before merging such an edit.
Run the baseline writer with the public repository on a branch that is up to
date with `main`, or it records the findings of old lessons.

### PT/EN parity gate and its baseline (private)

The two languages of an item must show the same program. `check-quiz` compares
the `code` of every question and trap, the `log` of every incident and the
log-like attacks of every boss (every format but `ticket`), in the originals,
the track variants and the boss phase 2.

Names, string contents and comments may be translated, but no number may
change. The reader knows no language well: every word outside the list of keywords below is a name, so a
changed type or modifier (`int` for `long`, `private` for `public`) and a call
swapped for another pass. What may not differ:

| kind | fails when |
|---|---|
| `lines` | the code or log has a different number of lines, or one language lacks it |
| `numbers` | a line holds different numbers, wherever they stand: code, strings, comments, prose or inside a name (`int64`). A number keeps the letters glued to it (`10ms`, `5L`, `0xFF`, `#a0ff00`), except a capitalised word inside a name: in `t9Zorb` only `9` counts. Such a word starts like `Zor` or, in camel case, like `OfZ` followed by a lower-case letter, and is not made only of hex digits |
| `operators` | a code line holds different punctuation or operators |
| `structure` | a code line holds a different sequence of listed keywords, names (whichever they are) and literals |
| `quoted` | the PT text quotes, in backticks, a name the EN code has but the PT code does not |

Words of the language are compared as written (`if`, `true`, `None`, `null`,
`volatile`, `synchronized`, the SQL join words and so on). `and`, `or`, `not`,
`is` and `in` count only in Python, `match` only in Python and Rust, `unsafe`
only in Rust, `suspend` only in Kotlin, and `go` only in Go. `do` and `for`
glued to a word by a hyphen (`notas-do-dia`) are part of that name. The language of an item is its track
variant's, else its `lang` in `meta.toml`, else the folder's track. A core
item that declares neither is read as **unknown**.

Every line is read alone: nothing a line opens (a string, a comment, a
heredoc) reaches the next one. `numbers` are taken from the line as written.
For `operators` and `structure`, a string or a comment is left out only when
it certainly opens and closes on the line; in any doubt the whole line is
compared as written.

A string is certain when its quote (`"` or `'`) does not follow a word (other
than a literal prefix such as `f`, `rb`, `N` or `E`), a `/` or a `\`, closes
on the line with no word right after it, and the first matching quote is not
escaped. In Ruby a quote right after `?` is not certain. In shell,
configuration and unknown blocks a `"` string holding `$(` or a backtick is not
certain. A backtick outside a string or comment, and a `\"` or `\'` outside a
string, make the whole line doubtful.

A line comment marker counts only in the languages below, at the start of the
line or right after a space or one of the listed characters, and only if the
rest of the line holds an even number of `"` and of backticks. A marker glued
to anything else (`i++//`) leaves the whole line compared, and so does, in the
languages with `/* */`, a marker with `*/` after it on the line, as it may sit
in the comment that line closes:

| marker | languages | where it starts a comment |
|---|---|---|
| `//` | all but Python, Ruby, shell, SQL and configuration (`yaml`, `toml`, `ini`, `properties`) | at the start or after a space or `; { }`; in an unknown language only at the start of the line or after `; { }`, spaces aside |
| `#` | shell, configuration, Python, Ruby | at the start or after a space or `;`, but not after `{` or `}`, not when a `\` escapes that space or `;`, and not when the line has `${` before it and `}` after it |
| `#` | PHP | at the start or after a space or `; { }`, followed by a space or nothing |
| `--` | SQL | at the start or after a space or `; { }`, followed by a space or nothing |

`/* */` is left out in every language but Python, Ruby, shell and
configuration, when it closes on the same line with a space, bracket, `,` or
`;` (or the line's edge) on each outer side. In an unknown language it must
also stand at the start of the line or after `; { }`.

`operators` and `structure` skip lines that read as prose in either language
(never a line with something after a `*/`, in the languages with `/* */`):
three words in a row and no mark of a statement. The marks are `{ } = ;`, a
call such as `zorb(` outside a sentence, a capitalized SQL clause, a Python
header ending in `:`, and one of these operators with a space (or the line's
edge) on each side: `<` `>` `<=` `>=` `!=` `+` `-` `*` `/` `%` `**` `&&` `||`
`&` `|` `^` `&^` `<<` `>>` `>>>` `->` `<-` `?` `?:` `??`, and `//` in Python.
So a sentence with a spaced dash or arrow is compared as code. When the line holds `//`, `/*`, `#` or `--` with
something before it, that first part must read as prose too.

Known limits, to be read in review:

- Prose lines are held only to their numbers. A short command of three or more
  plain words, with no mark of a statement, reads as prose.
- Only the listed keywords are compared as words, and names joined by `.` or
  `-` are one name: `a-b` and `a` read the same.
- Since no line knows about the others, a line inside a multi-line string or
  comment is read like any other. A line that closes one string and opens
  another (`", x < y, "`) reads the code between them as a string, and its
  operators are not compared. Numbers still are.
- A quote inside a regular expression can pair with a later quote of the same
  line, leaving out the operators between them.
- A translation can be reported although the program did not change: the body
  of a multi-line string or comment, a number written another way (`1.000` and
  `1000`, `0.5` and `.5`), even in a comment or string, and any line in doubt.
- Code interpolated inside a string (`f"{a > b}"`, `"#{a && b}"`) is not
  compared: only its numbers are.
- `.` and `,` between digits read as the same number (`1,5` and `1.5`,
  `1.000` and `1,000`). In code, `f(1,5)` and `f(1.5)` still differ by their
  operators, but not on a line read as prose.
- A sentence with a spaced `-`, `->`, `|` or `?` (or another listed operator)
  is compared as code, so a translation that changes its punctuation is
  reported.
- `unsafe` and `suspend` are not read in an item of unknown language. Other
  modifiers (`private`, `override`, `inline`) are names.

`identifier` is only a warning, never recorded: the PT code keeps a name of 3
characters or more that the same master's PT lessons spell differently. A
library method can look like a lesson name, so read the line before changing
it.

In logs only the line count and the numbers of each line count, in any order.
These are read as the same value: `7,000` and `7.000`, `0,7` and `0.7`, `13h`
and `13:00`, `1 p.m.` and `13h`, `7 thousand` and `7 mil`, and a three-letter
English month (`Sep`) next to a number and the month's number. Durations measured with decimals, thread ids and the
column of a `file:line:column` position are ignored.

The finding names the quiz file, the item id, the field, the kind and the line
(in the code or log block; for `quoted`, the text field: 1 is `q` or `hint`,
then the options, and `why` is last). It never prints item text.

`checks/parity-baseline.toml` records the differences that existed when the
gate started:

```toml
[[items]]
folder = "core/networking/01-round-trip-time"   # or "bosses/<id>"
id = "c1-q2"
track = "python"    # only for that track's variant
field = "code"      # code, log or text
kind = "numbers"
lines = 1           # how many lines differ this way
```

A finding that is not recorded fails, and so does a higher count; a lower one
passes with a warning; a stale or repeated entry fails.
`--write-parity-baseline` creates the file and, once it exists, only removes
entries and lowers counts. Like the copy baseline, it depends on the public
lessons, so write it with the public repository up to date with `main`.

## A complete example master (synthetic)

Everything below is invented for this document. The master, its NPC, the
boss and every line of text are fictional; none of it comes from the Atlas.

### Public half: `content/core/networking/01-round-trip-time/`

`meta.toml`:

```toml
id = "round-trip-time"
order = 1
techniques = ["measure-rtt", "set-timeouts"]

[npc_look]
skin = "#c98d62"
hair = "#1f1f1f"
shirt = "#3b6fd1"
pants = "#2e2e2e"
hat = "#d9b45a"

[[chapters]]
index = 1

[[chapters.files]]
name = "idea.md"
role = "idea"
lang = "md"

[[chapters.files]]
name = "Rtt.java"
role = "example"
lang = "java"
command = "java Rtt.java"

[[chapters.files]]
name = "Wait.java"
role = "trap"
lang = "java"
slot = "c1-trap-1"

[[chapters]]
index = 2
extra = true

[[chapters.files]]
name = "incident-slow-login.log"
role = "incident"
lang = "log"
slot = "c2-incident-1"
```

`en.md`:

````markdown
+++
title = "Round-trip time"
npc = "Pilot Ada Ping"
hello = [
  "Every message you send has to come back before you know it arrived.",
  "Let's time that trip.",
]
after = "Now you can tell a slow network from a slow server."

[techniques.measure-rtt]
name = "Measure the round trip"
desc = "Time from sending a request to receiving its reply."

[techniques.set-timeouts]
name = "Set a timeout"
desc = "Give up waiting after a known time, in known units."
+++

# What a round trip is

- The round-trip time (RTT) is send time to reply time.
- It includes both directions, not just one.

## idea.md

```md
# Round-trip time

A request travels to the server, and the reply travels back.
The RTT is the time between sending and receiving the reply.
```

```notes
3 = "Both directions count."
```

```panel
kind = "flow"
title = "One round trip"
steps = ["client sends", "server replies", "client receives"]
```

## Rtt.java

```java
public class Rtt {
    public static void main(String[] args) {
        long sentAt = 100;
        long replyAt = 160;
        System.out.println("rtt = " + (replyAt - sentAt) + " ms");
    }
}
```

```output
rtt = 60 ms
```

```notes
5 = "Reply time minus send time."
```

## Wait.java

{{quiz:c1-trap-1}}

# Extra: when the trip is too long

- A timeout turns a slow reply into a clear error.

## incident-slow-login.log

{{quiz:c2-incident-1}}
````

`pt.md` (same structure, same line counts):

````markdown
+++
title = "Tempo de ida e volta"
npc = "Piloto Ada Ping"
hello = [
  "Toda mensagem que você envia precisa voltar antes de você saber que chegou.",
  "Vamos cronometrar essa viagem.",
]
after = "Agora você distingue uma rede lenta de um servidor lento."

[techniques.measure-rtt]
name = "Medir a ida e volta"
desc = "Tempo entre enviar um pedido e receber a resposta."

[techniques.set-timeouts]
name = "Definir um timeout"
desc = "Desistir de esperar depois de um tempo conhecido, em unidade conhecida."
+++

# O que é uma ida e volta

- O tempo de ida e volta (RTT) vai do envio até a resposta.
- Ele inclui os dois sentidos, não só um.

## idea.md

```md
# Tempo de ida e volta

Um pedido viaja até o servidor, e a resposta viaja de volta.
O RTT é o tempo entre enviar e receber a resposta.
```

```notes
3 = "Os dois sentidos contam."
```

```panel
kind = "flow"
title = "Uma ida e volta"
steps = ["cliente envia", "servidor responde", "cliente recebe"]
```

## Rtt.java

```java
public class Rtt {
    public static void main(String[] args) {
        long enviadoEm = 100;
        long respostaEm = 160;
        System.out.println("rtt = " + (respostaEm - enviadoEm) + " ms");
    }
}
```

```output
rtt = 60 ms
```

```notes
5 = "Hora da resposta menos hora do envio."
```

## Wait.java

{{quiz:c1-trap-1}}

# Extra: quando a viagem demora demais

- Um timeout transforma uma resposta lenta em um erro claro.

## incident-slow-login.log

{{quiz:c2-incident-1}}
````

### Private half: `lambdaria-quiz/core/networking/01-round-trip-time/` (lives in lambdaria-quiz)

> **This half lives in lambdaria-quiz.** It is shown here, with invented
> text, only to document the format. Real assessment files never go into
> this repository.

`meta.toml`:

```toml
master = "round-trip-time"

[[questions]]
id = "c1-q1"
chapter = 1
type = "choice"
answer = 1
tag = "neutral"

[[questions]]
id = "c1-q2"
chapter = 1
type = "bug"
line = 4
lang = "java"
tag = "java"
nature = "practice"

[[questions]]
id = "c1-q3"
chapter = 1
type = "complete"
answer = 0
lang = "java"
tag = "java"

[[questions]]
id = "c2-q1"
chapter = 2
type = "choice"
answer = 2
tag = "neutral"

[[traps]]
slot = "c1-trap-1"
line = 3
nature = "practice"

[[incidents]]
slot = "c2-incident-1"
answer = 0
```

`en.toml`:

```toml
[questions.c1-q1]
q = "What does a round-trip time measure?"
options = [
  "Only the time from client to server",
  "The time from sending a request to receiving its reply",
  "The time the server spends on the request",
]
why = "The round trip covers both directions, from send to reply."

[questions.c1-q2]
q = "Which line makes this RTT negative?"
code = """
public class Bad {
    public static void main(String[] args) {
        long sentAt = 100, replyAt = 160;
        System.out.println(sentAt - replyAt);
    }
}
"""
why = "Line 4 subtracts in the wrong order; the RTT is reply time minus send time."

[questions.c1-q3]
q = "Complete the line so it prints the RTT."
code = """
long rtt = replyAt ____ sentAt;
"""
options = ["-", "+", "*"]
why = "The RTT is reply time minus send time."

[questions.c2-q1]
q = "What does a timeout give you?"
options = [
  "A faster network",
  "A longer reply",
  "A clear error instead of waiting forever",
]
why = "It caps the wait and reports it."

[traps.c1-trap-1]
code = """
public class Wait {
    public static void main(String[] args) {
        int timeoutMs = 3;
        System.out.println("waiting " + timeoutMs + " ms");
    }
}
"""
hint = "Three of what?"
why = "The author meant three seconds, but the variable is in milliseconds."

[incidents.c2-incident-1]
log = """
10:00:01 login request sent
10:00:31 login request still waiting
10:00:31 user gave up
"""
notes = { 2 = "Thirty seconds and no reply." }
q = "What would have turned this into a clear error?"
options = ["A timeout", "A bigger log", "A second login button"]
hint = "Look at how long it waited."
why = "With a timeout the client stops after a known time and says so."
```

`pt.toml` has the same tables, keys, option counts and code line counts,
with Portuguese text.

### Private half: a boss (lives in lambdaria-quiz)

`bosses/lag-wraith/meta.toml`:

```toml
id = "lag-wraith"
island = "core/networking"
requires = ["round-trip-time"]

[[attacks]]
id = "endless-spinner"
format = "ticket"
right = "set-timeouts"

[[phase2]]
id = "p2-1"
type = "choice"
answer = 0
tag = "neutral"
```

`bosses/lag-wraith/en.toml`:

```toml
name = "The Lag Wraith"

[lines]
start = "Wait for me. Forever."
phase2 = "You cut me short? Then answer this."
defeat = "Three seconds... was all I had."
victory = "Still waiting? Good."
locked = "Learn to time a round trip first."

[attacks.endless-spinner]
name = "Endless Spinner"
title = "Support · checkout page spins forever"
text = "TICKET-1 · The checkout page spins for minutes when the payment service is slow."
why = "Without a timeout the page waits forever; set one and show an error."

[phase2.p2-1]
q = "Which part of the RTT does a slow server add to?"
options = ["The wait for the reply", "The DNS lookup", "Neither"]
why = "The server's work happens between the request arriving and the reply leaving."
```

## Atlas field mapping

Every field of the Atlas survey (C0 plan, "What the Atlas holds") and its
destination. **Public** means `content/`; **private** means `lambdaria-quiz`;
**dropped** fields are not converted, with the reason. The converter (Task 6)
fails on any field not in this table. Where an Atlas value is bilingual
(`{ en, pt }`, as in Career), each language goes to its own language file.

### Chapter masters: `capitulos/<master-id>.js` (and `porto/internet-capitulos.js`)

| Atlas field | Destination | Where |
|---|---|---|
| `nome` | public | `<lang>.md` front matter `npc` |
| `titulo` | public | `<lang>.md` front matter `title` |
| `pagina` | public | `meta.toml` `atlas_page` |
| `npc.ola[]` | public | `<lang>.md` front matter `hello` |
| `npc.depois` | public | `<lang>.md` front matter `after` |
| `tecnicas[]` | public | `meta.toml` `techniques` (English ids via `atlas-ids.toml`) |
| `capitulos[]` | public + private | one `[[chapters]]` entry and one `#` section per chapter; its questions go private |
| (master id, the file name) | public | `meta.toml` `atlas_id`; the English id becomes `id` and the folder name |

### Chapters: `capitulos[]`

| Atlas field | Destination | Where |
|---|---|---|
| `titulo` | public | the chapter's `#` heading |
| `resumo[]` | public | bullet list under the `#` heading |
| `extra` | public | `meta.toml` `chapters.extra` (absent means `false`) |
| `arquivos[]` | public + private | one `[[chapters.files]]` entry and one `##` section per file; trap and incident contents go private |
| `perguntas[]` | private | quiz `meta.toml` `[[questions]]` plus `[questions.<id>]` in each language file |
| (position in `capitulos[]`) | public | `meta.toml` `chapters.index` |

### IDE files: `arquivos[]`, every role

| Atlas field | Destination | Where |
|---|---|---|
| `papel` | public | `meta.toml` `files.role`: `ideia` → `idea`, `exemplo` → `example`, `armadilha` → `trap`, `incidente` → `incident` |
| `nome` (not in the survey) | public | `meta.toml` `files.name` and the `##` heading |
| `tipo` (not in the survey) | public | `meta.toml` `files.lang` and the content block's info string |
| `lado[]` on `ideia` and `exemplo` | public | `panel` blocks in the file's `##` section |
| `lado[]` on `armadilha` and `incidente` (not in the survey) | private | `panels` of the trap or incident in the quiz language files; a panel next to a trap could give it away |

### `papel: ideia`

| Atlas field | Destination | Where |
|---|---|---|
| `linhas` | public | the fenced `md` (or `log`) content block, one line per entry |
| `notas` | public | `notes` block, same line numbers |
| `lado` | public | `panel` blocks |

### `papel: exemplo`

| Atlas field | Destination | Where |
|---|---|---|
| `codigo` | public | the fenced code block (`java`, ...) in each language file |
| `comando` | public | `meta.toml` `files.command` |
| `saida` | public | `output` block; EN outputs are re-run, never translated |
| `notas` | public | `notes` block, same line numbers |
| `deps` | public | `meta.toml` `files.deps` |

### `papel: armadilha` (trap)

| Atlas field | Destination | Where |
|---|---|---|
| `codigo` | private | `[traps.<slot>]` `code`; the lesson gets only `{{quiz:<slot>}}` |
| `bug` | private | quiz `meta.toml` `[[traps]]` `line` |
| `dica` | private | `[traps.<slot>]` `hint` |
| `porque` | private | `[traps.<slot>]` `why` |
| `natureza` | private | quiz `meta.toml` `[[traps]]` `nature` (`pratica` → `practice`, `seguranca` → `security`) |

### `papel: incidente`

| Atlas field | Destination | Where |
|---|---|---|
| `linhas` | private | `[incidents.<slot>]` `log`; the lesson gets only `{{quiz:<slot>}}` |
| `pergunta.q` | private | `[incidents.<slot>]` `q` |
| `pergunta.o` | private | `[incidents.<slot>]` `options` |
| `pergunta.a` | private | quiz `meta.toml` `[[incidents]]` `answer` |
| `pergunta.dica` | private | `[incidents.<slot>]` `hint` (absent when the Atlas has none) |
| `pergunta.why` | private | `[incidents.<slot>]` `why` |
| `notas` (not in the survey) | private | `[incidents.<slot>]` `notes`; notes on the log explain the incident |

### Chapter questions: `perguntas[]`

| Atlas field | Destination | Where |
|---|---|---|
| `tipo` | private | quiz `meta.toml` `questions.type`: `escolha` → `choice`, `bug` → `bug`, `completar` → `complete` |
| `escolha`: `q` | private | `[questions.<id>]` `q` |
| `escolha`: `o` | private | `[questions.<id>]` `options` |
| `escolha`: `a` | private | quiz `meta.toml` `questions.answer` |
| `escolha`: `why` | private | `[questions.<id>]` `why` |
| `bug`: `codigo` | private | `[questions.<id>]` `code` |
| `bug`: `linha` | private | quiz `meta.toml` `questions.line` |
| `bug`: `why` | private | `[questions.<id>]` `why` |
| `bug`: `q` (not in the survey) | private | `[questions.<id>]` `q` |
| `completar`: `codigo` | private | `[questions.<id>]` `code` |
| `completar`: `o` | private | `[questions.<id>]` `options` |
| `completar`: `a` | private | quiz `meta.toml` `questions.answer` |
| `completar`: `why` | private | `[questions.<id>]` `why` |
| `completar`: `q` (not in the survey) | private | `[questions.<id>]` `q` |
| `lang` (not in the survey) | private | quiz `meta.toml` `questions.lang` |
| `natureza` (not in the survey) | private | quiz `meta.toml` `questions.nature` |
| (position in `perguntas[]`) | private | `questions.id` = `c<chapter>-q<n>` |
| (none: new) | private | `questions.tag`: `neutral` without code; with code, the track of its `lang` (`java`, `kotlin`), or `java` when `lang` is not a track language (`sql`, `yaml`, `bash`, ...); reviewed in Task 8 |

### Side panels: `lado[]` fields (not in the survey)

| Atlas field | Destination | Where |
|---|---|---|
| `tipo` | same half as the panel | `kind`: `texto` → `text`, `lista` → `list`, `fluxo` → `flow`, `tabela` → `table`, `barras` → `bars` |
| `titulo` | same half | `title` |
| `legenda` | same half | `caption` |
| `linhas` (`texto`) | same half | `lines` |
| `itens` (`lista`) | same half | `items` |
| `passos` (`fluxo`) | same half | `steps` |
| `cab` (`tabela`) | same half | `header` |
| `linhas` (`tabela`) | same half | `rows` |
| `unidade` (`barras`) | same half | `unit` |
| `empilhar` (`barras`) | same half | `stacked` |
| `itens[].rotulo`, `valor`, `cor`, `texto` (`barras`) | same half | `items[].label`, `value`, `color`, `text` |

### Techniques: `mestres-*.js`

| Atlas field | Destination | Where |
|---|---|---|
| `tecnicas` id | public | `meta.toml` `techniques` of the master that lists it (English id, `atlas-ids.toml`) |
| `tecnicas.<id>.nome` | public | `<lang>.md` front matter `[techniques.<id>]` `name` |
| `tecnicas.<id>.desc` | public | `<lang>.md` front matter `[techniques.<id>]` `desc` |
| `mestres` (the old one-lesson masters) | dropped | replaced by the chapter version in `capitulos/` (survey) |

### Region map: `mapa.js`

| Atlas field | Destination | Where |
|---|---|---|
| `id` | public | `island.toml` `atlas_regions` |
| the map (`mapa`, `legenda`, `inicio`) | dropped | Lambdaria draws its own isometric maps (spec 11, ADR 018) |
| NPC positions (`npcs[].x`, `y`, `dir`) | dropped | same reason: the maps are redrawn |
| `npcs[].look` of a master NPC | public | master `meta.toml` `[npc_look]`: `skin`, `hair`, `shirt`, `pants`, `hat` as they are; `beard` and `glasses` (`true` or a color) → `beard`/`glasses = true` plus `beard_color`/`glasses_color` for a color; `cabelo` → `hair_style` (`careca` → `bald`, `longo` → `long`); `coque` → `bun`; `vestido` → `dress` |
| `npcs[].look.cor`, `look.gato` | dropped | only side characters have them (see below) |
| `npcs[].id` of a master NPC | used, not stored | links the look to its master |
| `npcs[].nome` of a master NPC | dropped | the master NPC's name comes from the chapter master's `nome` (`<lang>.md` front matter `npc`) |
| `npcs[].tipo` | used, not stored | `mestre` picks the master NPCs; the other values are the NPCs and signs below |
| other NPCs and signs (`npcs[]` with `tipo` `npc` or `placa`: `nome`, `falas`, `texto`) | dropped | island scenery and side characters come with Lambdaria's own maps; not part of the survey's content |
| boss list `chefes[].id` | public + private | `island.toml` `bosses` (id only) and `bosses/<id>/meta.toml` `atlas_id` |
| `chefes[].requer` | private | boss `meta.toml` `requires` (English master ids); an id that is a boss goes to `requires_bosses` |
| `chefes[].nome` | private | boss `<lang>.toml` `name` |
| `chefes[].falas` (`inicio`, `fase2`, `derrota`, `vitoria`, `bloqueio`) | private | boss `<lang>.toml` `[lines]` `start`, `phase2`, `defeat`, `victory`, `locked` |
| `chefes[].tipo`, `x`, `y` | dropped | map placement; the maps are redrawn |
| `chefes[].sprite` | dropped | bosses are redrawn in Lambdaria's style (spec 11) |
| `nome` (region name) | dropped | Lambdaria islands are not one-to-one with regions; their names follow spec 7.1 and 7.2 and come from `crates/content/data/atlas-islands.toml` |
| `idioma` | used, not stored | tells the converter the source is bilingual (Career) |
| `insignia`, `paleta`, `temaIDE`, `musica` | dropped | rewards and visuals are Lambdaria's own (spec 11) |
| `intro` | dropped | island intros are written for Lambdaria's islands, which merge regions |

### Bosses: `chefe*.js`

| Atlas field | Destination | Where |
|---|---|---|
| `chefes.<id>` | private | `bosses/<english-id>/`, with `atlas_id` |
| `ataques[].id` | private | boss `meta.toml` `attacks.id` |
| `ataques[].certo` | private | boss `meta.toml` `attacks.right` (English technique id) |
| `ataques[].formato` | private | boss `meta.toml` `attacks.format` |
| `ataques[].nome` | private | boss `<lang>.toml` `[attacks.<id>]` `name` |
| `ataques[].titulo` | private | `[attacks.<id>]` `title` |
| `ataques[].texto` | private | `[attacks.<id>]` `text` |
| `ataques[].why` | private | `[attacks.<id>]` `why` |
| `fase2[].tipo` | private | boss `meta.toml` `phase2.type`: `escolha` → `choice`, `bug` → `bug`, `codigo` → `choice` (a choice question that shows code) |
| `fase2[].q`, `o`, `codigo`, `why` | private | boss `<lang>.toml` `[phase2.<id>]` `q`, `options`, `code`, `why` |
| `fase2[].a`, `linha`, `lang`, `natureza` | private | boss `meta.toml` `phase2.answer`, `line`, `lang`, `nature` |
| `falas` (`fase2`, `derrota`) | private | boss `<lang>.toml` `[lines]`; they override the same lines from `mapa.js`, as the Atlas `tools/montar.js` does |

### World order: `atlas/assets/rpg/mundo.js`

| Atlas field | Destination | Where |
|---|---|---|
| region `mestres[]` (master order) | public | master `meta.toml` `order` and the `NN-` folder prefix |
| region `ordem` | public | `island.toml` `order`, in the Atlas order (owner decision 3) |
| region `id` | public | `island.toml` `atlas_regions` |
| `nome`, `cor`, `pos`, `pronta`, `abre` | dropped | world map and unlocking are Lambdaria's own (spec 6.1 and 6.6) |

### What the converter adds

> **One-shot.** The converter ran once, for C0. Do not re-run it over the
> existing trees: it rewrites every file it produces, so it would overwrite
> the reviewed question tags and the `bound` fields
> ([content-tagging-c0.md](content-tagging-c0.md)). The content files are now
> the source of truth. "A rerun gives a byte-identical tree" above describes
> the converter's determinism on the same snapshot, checked once in C0; it is
> not a way to update content.

The converter (`lambdaria-content convert-atlas`, Task 6) also writes what
the Atlas does not have:

- `content/<track>/track.toml`, `island.toml` and the track and island
  `pt.toml` (and `en.toml` where it is ready: the core track and Career),
  from `crates/content/data/atlas-islands.toml`: the region → island
  mapping, the island order (owner decision 3) and the names (spec 7.1 and
  7.2);
- slot ids: `c<chapter>-trap-<n>` and `c<chapter>-incident-<n>`, numbered
  per chapter in file order; phase 2 ids: `p2-<n>`;
- `content/i18n.toml` with an empty `islands` list, only if the content
  folder has none.

The English of a bilingual source (Career) goes to `en.md` and `en.toml`; a
plain string in a bilingual source (a name, a code line) is the same in
both languages. The other masters are written in Portuguese only.

### Files that are not content

Not read by the exporter: `backup-*` folders, `revisao-*.md` (editor notes),
`lote*`, `regressao-*.txt`, `fintech/final.js` (a generated bundle) and
`fintech/provisorio-v1port.js` (an obsolete port).
