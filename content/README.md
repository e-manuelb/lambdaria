# Content

This folder holds Lambdaria's lessons: the masters, their dialogue and the
teaching material, as versioned data files. Assessment (questions, traps,
answer keys and the duel bank) does not live here; it lives in the private
`lambdaria-quiz` repository, so answers are never published. Everything in
this folder is licensed under [CC BY-SA 4.0](LICENSE).

## What is here

C0 is done: the core track and the Java track are complete in Portuguese
(PT) and English (EN). `i18n.toml` lists the islands whose English the
check enforces, which is all 54.

```text
content/
├── core/                      the shared core track
│   ├── track.toml, pt.toml, en.toml
│   └── <island>/              12 islands
│       ├── island.toml, pt.toml, en.toml
│       └── <NN>-<master-id>/
│           ├── meta.toml      neutral data: chapters, techniques, tags
│           ├── pt.md          the lesson in Portuguese
│           └── en.md          the lesson in English
├── java/                      the Java track, same layout, 2 islands (jvm, spring)
├── rust/                      the Rust track, same layout, 8 islands
├── kotlin/                    the Kotlin track, same layout, 8 islands (all 8 have masters)
├── js-ts/                     the JavaScript and TypeScript track, same layout, 8 islands (islands 1 to 6 have masters)
├── go/                        the Go track, same layout, 8 islands (islands 1 to 7 have masters)
├── python/                    the Python track, same layout, 8 islands (all 8 have masters)
│   └── workshop/              practice exercises in the browser, not an island
├── GLOSSARY.md                recurring terms, island names and honorifics
├── TRANSLATING.md             how to translate a lesson
├── i18n.toml                  the islands whose English must be complete
└── LICENSE
```

Counts, from `lambdaria-content stats` (the same for PT and EN):

| What | Count |
|---|---|
| Tracks | 7 |
| Islands | 54 (12 core, 2 Java, 8 Rust, 8 Kotlin, 8 JS/TS, 8 Go, 8 Python) |
| Masters | 299 |
| Chapters | 1480 |
| Extra chapters | 296 |
| Techniques | 961 |
| Example files | 1974 |
| Recorded outputs (per language) | 652 (459 Java and 189 Rust, run by `run-examples`; 4 shell) |

The questions, traps, incidents and bosses are counted by the same command
when it can see the private repository; they are not stored here.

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
