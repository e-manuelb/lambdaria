# 035. Track variants in the core

- **Status:** Accepted (lesson side); the assessment and server side is
  completed in C1 Task 4
- **Date:** 2026-12-07

## Context

Spec 7.1 gives every core chapter with code one variant per track, and turns
each language-bound chapter (such as "Money in Java", about `BigDecimal`)
into one chapter per track. Before C1 the lesson format had only half of
that: a `##` section could hold one fenced block per track, but the file
name and the run command were file-level, so a Rust variant under
`Rtt.java` would show "Rtt.java" and `java Rtt.java`, and `run-examples`
gave it no command and no deps. A language-bound chapter had no way to exist
once per track at all. Progress, receipts and reviews count chapters per
master by index (`ChapterProgress.required_done`) and point at question and
slot ids, so whatever is added must not move either.

## Decision

### Lesson side (C1 Task 3)

**A file's variant has its own name, command and deps.**

- In `meta.toml`, an idea or example file lists its other tracks' versions:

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
  deps = ["tokio"]
  ```

  `track` is a language track other than the file's own; `command` and
  `deps` are for examples only, in that track's language. At most one
  variant per track.
- In `pt.md` and `en.md`, the variant's code stays in the same `##`
  section, after the file's own block, and its info string carries the file
  name in that language:

  ````md
  ```rust name=tempo.rs
  ````

  The first block is the file's own code (named by the heading) and has no
  `name=`; every later block of a language track needs its `meta.toml`
  entry and its `name=`; every entry needs its block. PT and EN both name
  the file, with the same extension. `name=<file>` is the only word allowed
  after the language in an info string.
- The shown command is the variant's `command` with its `name` (and, for
  Rust, its stem) replaced by the block's, the same rule as for the file
  itself (`view::shown_command`). `run-examples` runs each variant with its
  own name, command and deps.
- `CodeVariant` gains `name` and `command`, `None` for the file's own code
  (the `FileView` has those). The client shows the picked variant's name and
  command in the existing file tab and command line.

**A language-bound chapter may have other tracks' versions.**

- In `meta.toml`, a chapter with `bound` lists them:

  ```toml
  [[chapters]]
  index = 3
  bound = "java"
  # ... [[chapters.files]] of the Java chapter

  [[chapters.variants]]
  track = "rust"

  [[chapters.variants.files]]
  name = "money.rs"
  role = "example"
  lang = "rust"
  command = "cargo run --bin money"

  [[chapters.variants.files]]
  name = "money.rs"
  role = "trap"
  lang = "rust"
  slot = "c3-rust-trap-1"
  ```

  A variant has `track` (a language track other than `bound`) and its own
  files, whose entries have no `variants` of their own. It has **no
  `index`**: it keeps its chapter's. Only a `bound` chapter has variants,
  and `bound` is only allowed in the core, so variants are core-only.
- In `pt.md` and `en.md`, a variant is a `#` heading with a `{track=<id>}`
  suffix, right after its chapter's files, then its summary and `##`
  sections as usual:

  ```md
  # Money in Rust {track=rust}
  ```

  The lesson and `meta.toml` list the same variants in the same order.
- Its slot ids are new ids, unique within the master (the slot check covers
  the variants' files). The checks run on a variant everything they run on
  a chapter: files against `meta.toml`, note lines, lesson-only lengths
  (with its chapter's limit) and PT/EN parity.
- In the view, a variant is a `ChapterView` too, inside its chapter's
  `variants`, with the chapter's `index` and `extra`, `track: Some(...)`
  and no variants of its own. Reusing the type keeps the client's
  WebAssembly small (a separate struct cost about 830 B gzip) and lets the
  client show a variant exactly as a chapter.

**Picking, in the client.** `content::pick_chapter` gives the player's
track's chapter variant, else the chapter; then `pick_variant` gives each
file's code variant as before (the track's own, else one shown to every
track, else the first with the existing notice). The IDE and the master's
chapter list use the picked chapter's title. A guest sees the original
chapter and the first code variant (plan choice 15); how a guest chooses a
track is M4's.

**The per-track master title** is an optional `[track_titles]` table in the
front matter (`rust = "Money in Rust"`), read with a serde default so old
files stay valid. It is only allowed on a core master whose required
chapters are all language-bound, and PT and EN list the same tracks. Its
use by content waits on the owner (C1 plan, open question 2), so the views
and the client do not carry it yet (it would cost about 1.7 KB of gzip in
the client for a field no content sets). The task that writes the first
track title adds it to the views and the client.

**Unchanged for Java players.** Every new view field is left out of the
JSON when empty, so the views of the C0 tree are byte for byte what they
were; `BUNDLE_FORMAT_VERSION` goes to 3 because the builder changed. The
golden test `java_view_unchanged_for_c0_tree` holds this for every core and
Java master, in PT and EN, and the outline.

Alternatives that lost:

- a heading suffix for a file variant's name (`## Rtt.java | rtt.rs`): one
  heading would then name every variant, far from its block;
- a separate small TOML line before each variant block: one more block kind
  to order and check, where the info string already names the block;
- a new chapter index for each variant: progress, receipts and reviews
  count chapters per master, so every track would need its own count and a
  migration.

### Assessment and server side (C1 Task 4)

To be completed in Task 4: per-track variants of questions, traps and
incidents under the same id; the questions of a bound chapter's variant;
the per-track gap and length checks; and the server's pick by the player's
track for study sessions, reviews and boss phase 2. Until then a chapter
variant's slots have no quiz items and `check-quiz` does not look at them.

## Consequences

- A Rust variant of a core file or chapter is plain content work
  (C1 Tasks 44–67): no new format, no migration.
- Rules a contributor must respect: a variant's block names its file with
  `name=<file>` in both languages; a chapter variant keeps its chapter's
  index and uses new slot ids; ids are never renamed (ADR 029).
- A change to the views must keep them byte-identical for Java players, or
  update `crates/content/tests/golden/c0-java-views.txt` on purpose in the
  same PR (`UPDATE_GOLDEN=1`).
- The code: `crates/content/src/lesson.rs` (`FileVariantMeta`,
  `ChapterVariantMeta`, `ChapterVariant`, the `{track=<id>}` and
  `name=<file>` parsing), `check.rs`, `view.rs`, `run/mod.rs`
  (`collect_file`), `crates/shared/src/lesson.rs` and
  `crates/client/src/content.rs` (`pick_chapter`).

## Links

- Spec 7.1 (code variants per track, neutral and language-bound chapters).
- `docs/superpowers/plans/c1-track-rust.md`, Tasks 3 and 4, Review Focus 6,
  choices 13 and 15, open question 2.
- `docs/content-format.md`, "Track variants".
