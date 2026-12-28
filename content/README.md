# Content

This folder holds Lambdaria's lessons: the masters, their dialogue and the
teaching material, as versioned data files. Assessment (questions, traps,
answer keys and the duel bank) does not live here; it lives in the private
`lambdaria-quiz` repository, so answers are never published. Everything in
this folder is licensed under [CC BY-SA 4.0](LICENSE).

## What is here

`i18n.toml` lists the islands whose English (EN) the check requires to be
complete, next to the Portuguese (PT).

```text
content/
├── core/                      the shared core track
│   ├── track.toml, pt.toml, en.toml
│   └── <island>/              one folder per island
│       ├── island.toml, pt.toml, en.toml
│       └── <NN>-<master-id>/
│           ├── meta.toml      neutral data: chapters, techniques, tags
│           ├── pt.md          the lesson in Portuguese
│           └── en.md          the lesson in English
├── java/                      the Java track, same layout
├── rust/                      the Rust track, same layout
├── kotlin/                    the Kotlin track, same layout
├── js-ts/                     the JavaScript and TypeScript track, same layout
├── go/                        the Go track, same layout
├── python/                    the Python track, same layout
│   └── workshop/              practice exercises in the browser, not an island
├── csharp/                    the C# track, same layout
├── php/                       the PHP track, same layout
├── c-cpp/                     the C and C++ track, same layout
├── ruby/                      the Ruby track, same layout
├── project/                   production incidents of the track projects, not a track
├── GLOSSARY.md                recurring terms, island names and honorifics
├── TRANSLATING.md             how to translate a lesson
├── i18n.toml                  the islands whose English must be complete
└── LICENSE
```

Totals are written here only for closed tracks (see below), so that pull
requests adding content do not conflict with each other. To count tracks, islands, masters, chapters,
techniques and example files, run this from the repository root (add `--json`
for JSON):

```sh
cargo run -p lambdaria-content -- stats content
```

The questions, traps, incidents and bosses of the assessment are not stored
here; `stats --content content --quiz <dir>` counts them too when you have
the private repository.

## Closed tracks

A closed track has complete content. Its staging check is listed in its manual
test.

| Track | Islands | Masters | Chapters (of them extra) | Techniques | Bosses | Manual test |
|---|---|---|---|---|---|---|
| Kotlin (`kotlin/`) | 8 | 31 | 155 (31) | 101 | 8 | [C2](../docs/manual-tests/c2-kotlin-track.md), staging check pending |
| Python (`python/`) | 8 | 31 | 155 (31) | 108 | 8 | [C3](../docs/manual-tests/c3-python-track.md), staging check pending |
| JavaScript and TypeScript (`js-ts/`) | 8 | 31 | 155 (31) | 96 | 8 | [C4](../docs/manual-tests/c4-js-ts-track.md), staging check pending |
| Go (`go/`) | 8 | 31 | 155 (31) | 95 | 8 | [C5](../docs/manual-tests/c5-go-track.md), staging check pending |

Islands, masters, chapters and techniques are counted from the `island.toml`
and `meta.toml` files under each track's folder (the Python `workshop/`
exercises are not an island). Bosses are the ids listed in the `bosses` field of
those `island.toml` files. Every core master with Java code also has its Kotlin,
Python, JS/TS and Go variants.

## Play a change locally

After editing a lesson, check it, import it and restart the server. The
first-time setup (database, client) is in
[CONTRIBUTING.md](../CONTRIBUTING.md#run-the-game-with-lessons). From the
repository root, with `DATABASE_URL` set:

```sh
cargo run -p lambdaria-content -- check content
cargo run -p lambdaria-server -- import --content content
# stop the running server (Ctrl-C), then start it again:
cargo run -p lambdaria-server
```

The import is checked and all-or-nothing: if `check` finds a problem, it
names the path and, when the problem has one, the line; many messages also
name an id (for example a duplicate id or a question's answer index), but not
all do. The game keeps the previous version. The
server reads the content once, at startup, so it must be restarted after an
import. Reload the page and open the master from the **Lições** button (EN: **Lessons**).

You play **lessons only**: the questions, traps and bosses are in the private
quiz repository, so you will not see them; the editor shows "Avaliação
indisponível no momento." (EN: "Assessment unavailable right now.") from the
first trap, incident or `quiz.sh` step. See
[docs/content-format.md](../docs/content-format.md#how-content-reaches-the-game)
for how the import works and why ids are never renamed.

## Attribution

The lessons were converted from the Atlas RPG by its author, who is also the
author of Lambdaria. The converter ran once; after C0 these files are the
source of truth, and fixes are made here with `fix(content): ...` commits.
To check a change, follow [`docs/manual-tests/c0-content.md`](../docs/manual-tests/c0-content.md).
