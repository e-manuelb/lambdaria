# 014. Lesson format: neutral `meta.toml` plus one Markdown file per language

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

[ADR 003](003-content-in-git-imported-to-postgres.md) puts the lessons in
`content/` as Markdown with front matter, but left the exact format open.
Lessons must exist in PT and EN with the same structure, keep line-keyed notes
aligned with code, leave room for one code variant per track (spec 7.1), and
hold no assessment content ([ADR 004](004-assessment-in-private-repo.md)).

## Decision

- **Tree:** `content/<track>/<island>/` holds `island.toml` (id, order, Atlas
  regions, boss ids only) and `<pt|en>.toml` (name, intro). Each master is a
  folder `<NN>-<master-id>/` with `meta.toml`, `pt.md` and `en.md`. A track
  has `track.toml` plus its language files for the name.
- **`meta.toml` is neutral data:** `id`, `atlas_id`, `order`, `atlas_page`,
  technique ids, the NPC look, an optional curriculum `topic`, and per
  chapter: `index`, `extra`, `prerequisites` and its IDE files (`name`,
  `role`, `lang`, `command`, `deps`, `slot`).
- **`pt.md` and `en.md` are the text:** TOML front matter between `+++`
  (title, NPC name, `hello`, `after`, technique names and descriptions); one
  `#` heading per chapter with its summary bullets; one `##` heading per IDE
  file. Each file's content is one fenced block whose info string is its
  language (idea files too), followed by optional `output`, `notes` (TOML,
  line → text) and `panel` (TOML, kinds `text`, `list`, `flow`, `table`,
  `bars`) blocks.
- **Slots:** a trap or incident appears only as a `{{quiz:<slot-id>}}` line
  under its file heading; its content lives in `lambdaria-quiz`.
- **Track variants:** a code block's info string names its language; a track
  language makes it that track's variant. Other tracks' variants are more
  blocks in the same section, so the format does not change.
- **Code per language:** each language keeps its own copy of the code with
  the same line count, so notes and bug lines stay aligned (C0 owner decision
  1).
- **Ids are English kebab-case;** converted items keep their Atlas id in
  `atlas_id`. Chapters are identified by their index.
- Alternatives: one Markdown file holding all languages (lost: adding a
  language would touch every file); YAML front matter (lost: TOML is already
  the project's data format); Atlas panel kind names (lost: the repository is
  in English).

The full reference, with an example, is [`docs/content-format.md`](../content-format.md).

## Consequences

- **Rule:** no assessment key (`answer`, `correct`, `line`, `bug_line`,
  `right`, `q`, `options`, `why`, `hint`) may appear in `content/`; the check
  rejects it.
- **Rule:** PT and EN have the same chapters, files, slots, note line keys
  and code line counts.
- The parser lives in `crates/content/src/lesson.rs` (C0 Task 2).

## Links

- Spec, sections 6.5, 6.6, 7.1, 7.3 and 10.
- [C0 plan](../superpowers/plans/c0-atlas-conversion.md), Task 1 and owner
  decisions.
