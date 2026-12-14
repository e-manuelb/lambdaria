# C0 manual test: content

**Purpose.** The checks QA reruns whenever `content/` (or the quiz repository)
changes, on top of the automated CI (`ci.yml`, `content.yml` and the quiz
repository's `check.yml`). They are the plan's closing checks
(`docs/superpowers/plans/c0-atlas-conversion.md`, Task 24). An item passes
only if every **Expected** line holds. Mark each `[ ]` with `P` (pass) or
`F` (fail, and a note).

```
Tested SHA (lambdaria):
Tested SHA (lambdaria-quiz):
Tester:
Date:
```

**Rule for this list.** Never copy quiz text (questions, answers, `why`,
hints) into a pull request, an issue, a log or a file of the public
repository. Report counts, ids and paths only.

## Setup

Clone `lambdaria-quiz` next to this repository (`../lambdaria-quiz`) and
check out the branch under test in each. Run everything from the root of
this repository. For the real outputs you need JDK 25 and Maven.

## 1. Stats

```sh
cargo run -p lambdaria-content -- stats --content content --quiz ../lambdaria-quiz
```

- [ ] **Expected:** `tracks: 2`, `islands: 13`, `masters: 128`,
  `chapters: 624`, `techniques: 381`, `files_trap: 207`, `missing_en: 0`,
  `quiz_masters: 128`, `bosses: 17`, `incidents: 494`, and chapter questions
  `questions_choice + questions_bug + questions_complete = 1488`
  (1194 + 142 + 152). With the 494 incident questions this is the plan's
  1,982 questions. `missing_en: 0` means every master has its English, so
  PT and EN counts are the same. A change to content may move these
  numbers only if the pull request says why.

Also run the format and cross checks, which must print `0 errors`, and the
import check, which must print `import check: ok`:

```sh
cargo run -p lambdaria-content -- check content
cargo run -p lambdaria-content -- check-quiz --content content --quiz ../lambdaria-quiz
cargo run -p lambdaria-content -- import-check --content content --quiz ../lambdaria-quiz
bash tools/content/glossary-coverage.sh
```

- [ ] **Expected:** no errors; the glossary script reports that every term was found.

## 2. Leak check

```sh
node tools/atlas/leak-check.mjs ../lambdaria-quiz/import/atlas-snapshot.json --seed 7 --n 200
```

- [ ] **Expected:** the summary line ends with `0 found under content/` and the exit code is 0.
  Try a second seed (for example `--seed 109`) too. The command prints
  counts, never the strings.

## 3. Parity sample

The seed is the number of the pull request under test.

```sh
cargo run -p lambdaria-content -- pair --quiz ../lambdaria-quiz --island core/networking --n 10 --seed <PR number>
```

Repeat for at least three more islands, one of them in `java/` (for example
`java/spring`). Read the output on your screen only.

- [ ] **Expected:** for each pair, the English says the same as the
  Portuguese: the same options in the same order, the same right answer, the
  same code lines. No question is missing in one language, and no Portuguese
  word is left in the English side except code identifiers and technical
  terms.

## 4. Real outputs

```sh
cargo run --release -p lambdaria-content -- run-examples content --lang pt
cargo run --release -p lambdaria-content -- run-examples content --lang en
```

- [ ] **Expected:** both runs end with exit code 0: every example printed
  its recorded `output`. Examples in `crates/content/data/run-examples-varies.toml`
  only have to finish cleanly. A mismatch, a timeout or a stale list entry
  fails the item.
