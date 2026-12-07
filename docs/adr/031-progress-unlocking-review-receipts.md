# 031. Progress, unlocking, spaced review and guest receipts

- **Status:** Accepted
- **Date:** 2026-12-07

This ADR grows with M3: this first part (Task 9) covers progress and
unlocking. Guest receipts (Task 11) and spaced review (Task 12) add their
own sections.

## Context

M3 makes the 128 masters playable (ADR 029 loads them). The spec says
progress is per master and the core is shared by every track (7.2), that
islands open in order, the first of each track always open (6.6), that
every boss can be fought alone (6.6), and that guests play the first island
of each track (6.6, 8.1). It does not say what happens when an island has
more than one boss (Algorithms has 3, JVM and Spring 2 each), nor what
becomes of progress on a master that a later content version removes. The
server is the judge: these rules must hold on the server, whatever the
client draws.

## Decision

- **Progress per master.** `shared::progress::Progress` holds, per master,
  the count of required chapters done (chapters go in order, so a count is
  enough) and whether the extra chapter is done; and the set of bosses
  beaten. One row per master whatever the player's track, so the core is
  shared by every track. A master is done when its required chapters are;
  the extra chapter never counts.
- **Pure rules in `shared`.** `master_done`, `open_islands`,
  `boss_available` (with a `Missing` reason), `techniques` and
  `guest_may_play` read an outline and a progress and nothing else. The
  server judges with them; the client may call the same functions only to
  draw locks.
- **Unlocking.**
  - The first island (lowest order) of each track is always open.
  - The next island opens when **every** boss of the island before it is
    beaten, that island has at least one boss, and it is itself open. For the islands with several
    bosses this is the simplest reading of "the previous island's boss
    falls", and it matches the Atlas, where a region's final boss needs
    its middle boss.
  - Tracks (and the core) unlock independently: beating the JVM bosses
    opens Spring and nothing in the core.
  - Masters inside an open island can be taken in any order, as in the
    Atlas; chapters inside a master go in order (Task 10).
  - A boss is available when its island is open, its `requires` masters
    are done and its `requires_bosses` are beaten. A beaten boss may be
    fought again.
- **Guests** may play only the first island of each track: today
  `core/networking` and `java/jvm`, including their bosses.
- **Progress only grows.** A save keeps the larger chapter count and the
  first time a master, its extra chapter or a boss was done; nothing lowers
  it. A master or boss id that is not in the active content version stays
  stored (and exported) and the rules ignore it; it counts again if the id
  comes back. ADR 029 already forbids renaming ids for this reason.
- **Storage** (migration 0011): `progress_chapters` (account, master,
  `required_done`, `extra_done_at`, `master_done_at`, `updated_at`) and
  `boss_victories` (account, boss, `first_won_at`), both with
  `ON DELETE CASCADE` from `accounts` and no foreign key to the content
  store, which keeps only two versions.
- **The snapshot.** `ServerMsg::Progress { progress: ProgressView }` (the
  progress plus `reviews_due`, empty until Task 12) goes to a signed-in
  account after each `Welcome`, right after the chat access, and again
  after every change. It is an addition to protocol version 2 (ADR 020's
  rule). A guest gets none until receipts exist (Task 11).

Alternatives that lost:

- One boss per island opening the next ("the final boss only"): would need
  a "final" mark in the content that the boss files do not have.
- Progress per track (a Java player and a Python player keep separate core
  progress): the spec says the core is shared.
- Deleting progress rows for ids that left the content: a content mistake
  fixed in the next release would have erased players' progress.

## Consequences

- An island with no boss in the outline keeps the next island closed. A
  version imported without the quiz has no bosses at all (ADR 029), so
  until the quiz is there only the first island of each track opens:
  nothing is unlocked that the server could not have judged.
- A player's export and deletion cover the new tables (ADR 028, dated
  note of 2026-12-07).
- Tasks 10 (chapters), 11 (receipts), 12 (reviews) and 14 (bosses) write
  through `crates/server/src/progress.rs` (`save_chapters`,
  `save_victory`) and send a new snapshot after each change.
- Code: `crates/shared/src/progress.rs`, `crates/shared/src/protocol.rs`
  (`ServerMsg::Progress`), `crates/server/src/progress.rs`,
  `crates/server/src/ws.rs` (`Session::forward`),
  `crates/server/src/privacy.rs`, migration `0011_progress.sql`, tests in
  `crates/server/tests/progress.rs`.

## Links

- Spec, sections 6.6, 7.2, 8.1 and 9.
- [M3 plan](../superpowers/plans/m3-lessons.md), Task 9.
- ADRs [020](020-interiors-as-rooms.md) (additive protocol changes),
  [028](028-personal-data-export-deletion.md),
  [029](029-content-import-and-store.md).
