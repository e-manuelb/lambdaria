# 035. Track variants in the core

- **Status:** Accepted (lesson side in C1 Task 3; assessment and server
  side in C1 Task 4)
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
chapters are all language-bound (chapter 1 may be neutral when every other
required chapter is bound to one language), and PT and EN list the same
tracks. The outline and the lesson views carry it as `track_titles` (since
bundle format 11), and one function in `shared::lesson` picks: the player's
track's own title, else `title`, which is what Java players, guests and
tracks without a title of their own see. The client uses it wherever it
names a master: the lessons catalog, the dialogue, the backpack, the review,
a locked boss's list and the notice of a finished master.

**Unchanged for Java players.** Every new view field is left out of the
JSON when empty, so the views of the C0 tree are byte for byte what they
were; `BUNDLE_FORMAT_VERSION` goes to 3 because the builder changed. The
golden test `java_view_unchanged_for_c0_tree` holds this for every core and
Java master, in PT and EN, and the outline, leaving out what only other
tracks see (their variants and titles).

Alternatives that lost:

- a heading suffix for a file variant's name (`## Rtt.java | rtt.rs`): one
  heading would then name every variant, far from its block;
- a separate small TOML line before each variant block: one more block kind
  to order and check, where the info string already names the block;
- a new chapter index for each variant: progress, receipts and reviews
  count chapters per master, so every track would need its own count and a
  migration.

### Assessment and server side (C1 Task 4)

**A question, trap or incident may have other tracks' versions under the
same id.** Progress, receipts and reviews point at question and slot ids,
so a variant never gets an id of its own.

- In the quiz `meta.toml`, the neutral data of each variant sits under its
  item:

  ```toml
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
  ```

  A question variant keeps the question's `type` and has its own `answer`
  or `line`, `lang` and `tag` (which must be its `track`). A trap variant
  (`[[traps.variants]]`) has `track`, `line` and `lang` (a language of
  that track: a trap file has no lesson variants, so the quiz names the
  code's language); an incident variant (`[[incidents.variants]]`) has
  `track` and `answer`. `track` is a language track other than the item's
  own, at most once per item. A boss's `[[phase2.variants]]` work as a
  question's.
- A trap or incident variant may name its own file with an optional
  `name` (`name = "change.rs"`). A trap file has no lesson variants, so
  without it a Rust player of a track-neutral chapter would see the
  lesson's `Change.java` above Rust code. The name is neutral data, in
  `meta.toml`, as the lesson's file names are. When it is absent the
  variant shows the lesson file's name: old quiz files stay valid and a
  variant only names a file when the name differs.
- In `pt.toml` and `en.toml`, a variant's text is a
  `[<table>.<id>.variants.<track>]` table with the item's own keys. The
  option count may differ from the original's; PT and EN must agree for
  each variant, as for the item.
- A **language-bound chapter**'s items have no same-id variants: its
  chapter variant has its own slots and its own questions, with new ids,
  tagged with the variant's track. So in a bound chapter a question's tag
  says which version asks it: the chapter asks every question not tagged
  with one of its variants' tracks, and a variant asks those tagged with
  its track (`shared::lesson::asked_in_version`).

Alternatives that lost: a separate question per track with its own id
(every track would need its own review ladder and receipts), and a
variant's text in a separate file per track (the parity check would have
to pair files instead of tables).

**The server picks by the player's track.** An account's track is the one
chosen at first login (M2, `accounts.track`); a guest has none and gets
the originals, as on the lesson side (plan choice 15).

- `study::Player::Account` carries the track. A chapter session asks the
  version the client shows (`ChapterView::for_track`, now in `shared` so
  the client's `pick_chapter` and the server use one rule): its slots, and
  the questions `MasterAssessment::chapter_questions` gives it. Each trap,
  incident and question is the track's variant if it has one
  (`TrapItem::variant`, `IncidentItem::variant`,
  `QuestionItem::for_track`), else the original.
- The picked variant's `name` reaches the client in `SlotView`'s
  optional `name`, left out of the JSON when `None` (as the stored
  `TrapVariantItem` and `IncidentVariantItem` leave it out), so a Java
  player's `SlotOpened` is unchanged and needs no protocol bump. The
  client's `judge::fill_slot` renames the file tab when it is set and
  keeps the lesson file's name otherwise. A file name is not an answer,
  so `shared` still holds no key, line, hint or explanation.
- A review draws from the same per-chapter lists, so the same draw gives
  the same ids on every track; a boss's phase 2 items pick the same way.
- The stored assessment (`content_assessment`) gains `variants` lists,
  read with a serde default and left out when empty, so an assessment
  stored before still loads and one without variants is stored byte for
  byte as before. Answers still never leave the server (ADR 004): no view
  in `shared` gained a field, and `no_answer_field_in_shared` holds it.

**The checks run once per track.** `check-quiz` runs the length limits and
both gap checks once for Java, which reads the originals, and once more
for every other track that one of the master's variants (lesson or
assessment) is for (`quiz::checked_tracks`). When some original text has
its own version for every one of those tracks, one more pass reads it as a
visitor, or a player of a track without a variant, does (`Track::Core`,
"no track" in messages). A lesson panel marked with a track adds a pass
for that track and the pass without a track; for the gap checks, a
prerequisite's marked panels do too. A track's pass reads what its
players read: the chapter variant, one code block per file (the track's
own, else one shown to every track, else the first), and the track's question, trap and incident variants. A finding the Java
pass also makes is reported once, as Java's, so a master without variants
gets exactly the findings it got before. The baselines' entries gain an
optional `track`; an entry without one is Java's, so both baseline files
stay valid as they are, and `--write-baseline` writes `track` only for
another track. `stats --by-tag` counts each variant by its own tag.

The cross check also covers the variants' structure: one text table per
variant in each language, answers in range, bug lines inside the
variant's code, PT/EN option and line parity, a variant's tag and code
language, and the slots of chapter variants, which now need their traps
and incidents like any slot.

## Consequences

- A Rust variant of a core file, chapter, question, trap or incident is
  plain content work (C1 Tasks 44–67): no new format, no migration.
- Rules a contributor must respect: a variant's block names its file with
  `name=<file>` in both languages; a chapter variant keeps its chapter's
  index and uses new slot ids; ids are never renamed (ADR 029).
- A change to the views must keep them byte-identical for Java players, or
  update `crates/content/tests/golden/c0-java-views.txt` on purpose in the
  same PR (`UPDATE_GOLDEN=1`).
- A finding of another track's pass is fixed in the content like any
  other; the no-baseline-growth rule of the C1 plan holds per track.
- The code: `crates/content/src/lesson.rs` (`FileVariantMeta`,
  `ChapterVariantMeta`, `ChapterVariant`, the `{track=<id>}` and
  `name=<file>` parsing, `Chapter::for_track`, `IdeFile::block_for`),
  `check.rs`, `view.rs`, `run/mod.rs` (`collect_file`), `quiz.rs`
  (`QuestionVariant`, `TrapVariant`, `IncidentVariant`, `TrackText`,
  `checked_tracks`), `cross.rs`, `gaps.rs`, `baseline.rs`, `bundle.rs`
  (the variant items, `chapter_questions`), `crates/shared/src/lesson.rs`
  (`ChapterView::for_track`, `asked_in_version`),
  `crates/client/src/content.rs` (`pick_chapter`) and
  `crates/server/src/study.rs` and `boss.rs`.

## Links

- Spec 7.1 (code variants per track, neutral and language-bound chapters).
- `docs/superpowers/plans/c1-track-rust.md`, Tasks 3 and 4, Review Focus 6,
  choices 13 and 15, open question 2.
- `docs/content-format.md`, "Track variants" (lesson tree) and "Track
  variants (private)" (assessment tree).
