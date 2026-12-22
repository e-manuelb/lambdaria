# 031. Progress, unlocking, spaced review and guest receipts

- **Status:** Accepted
- **Date:** 2026-12-07

This ADR grows with M3: this first part (Task 9) covers progress and
unlocking. Guest receipts (Task 11) and spaced review (Task 12) add their
own sections, below.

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
  progress plus `reviews_due`, filled by Task 12, below) goes to a signed-in
  account after each `Welcome`, right after the chat access, and again
  after every change. It is an addition to protocol version 2 (ADR 020's
  rule). A guest gets one only in answer to its receipts (Task 11, below).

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
  `crates/server/tests/it/progress.rs`.

## Guest receipts (M3 Task 11, 2026-12-07)

### Context

Guests have no account, so the server stores nothing for them. The spec
says a guest's progress stays in the browser and moves to the account on
login (8.1). The server is still the judge: whatever the browser keeps and
sends back must be something the server itself said, not something the
browser made up.

### Decision

- **Signed receipts.** When a guest finishes a chapter, `ChapterDone`
  carries a `Receipt { kind, issued_at, mac }`: `kind` is
  `Chapter { master, chapter, extra }` (or `Boss { boss }`, issued from
  Task 14 on), `issued_at` is in seconds since the Unix epoch, and `mac` is
  the HMAC-SHA256 (RFC 2104) of a fixed text made of a domain tag
  (`lambdaria-receipt-v1`), the kind's fields and the time, one per line,
  in lowercase hex. For an account the field is left out of the JSON, so
  the Task 10 frame is unchanged (additive, ADR 020).
- **The key.** `server_keys` (migration 0012) holds one row per named
  key. The `receipts` key is 32 bytes from the operating system's random
  source, made on first use: every server inserts its own with
  `ON CONFLICT DO NOTHING` and reads back the row that won, so two servers
  starting at once agree. It is kept in memory after the first read. It is
  never exported, logged, put in an error or sent; its `Debug` prints no
  byte (`tests/logs/receipt_logs.rs` checks the logs of a whole flow).
  Deleting the row rotates it: every older receipt stops counting.
- **HMAC from the `hmac` crate**, not hand-written. The M3 plan first
  proposed about 20 lines over `sha2`; the Tech Lead chose RustCrypto's
  `hmac` 0.13 instead (the same family and `digest` version as `sha2`
  0.11, and already in the build through sqlx, so no new crate is
  compiled). Crypto code is safer reviewed by many than written once. The
  tag is checked with `Mac::verify_slice`, constant time through `subtle`.
  The RFC 4231 vectors (cases 1, 2, 3, 4, 6 and 7) stay as a guard on how
  the crate is called. Hex encoding is a small hand-written helper: `hex`
  is not a direct dependency, and two short functions do not justify one.
- **Validity.** A receipt counts when its MAC matches under the server's
  key, it is at most **30 days** old, it is dated at most **5 minutes**
  ahead of the server's clock (room for a clock moved back a little; every
  receipt is dated by this server, so anything later is not one it signed
  as it stands), and it names a master (and one of its chapters) or a
  boss on an island guests may play (`guest_may_play`). Anything else is
  **ignored and counted, never refused**, so one bad receipt does not lose
  the others. At most **256** receipts are read per message or claim; the
  rest are ignored and counted too. Logs carry the counts only (valid,
  forged, expired, not for guests, over the cap).
- **Back on a new connection.** A guest sends `ClientMsg::GuestProgress
  { receipts }` after `Welcome`. The valid ones are merged into that
  connection's progress (which `StartChapter` then uses, so chapter 2
  opens after chapter 1's receipt), and the server answers
  `ServerMsg::Progress`. It goes through the study rate limit. An account
  sending it gets its stored progress back and its receipts are ignored:
  accounts claim instead.
- **The claim.** `POST /me/progress/claim` with `{"receipts": [...]}`,
  behind the session cookie and the `Origin` check of every `POST`,
  merges the valid receipts into the stored progress and answers
  `{"merged": n, "ignored": m}`: `merged` counts the valid receipts, even
  one that changed nothing (a chapter already done), so the answer does
  not depend on the order of the list and claiming twice gives the same
  answer. A merge uses the same rule as a chapter finished on the
  connection (`study::record`), so a receipt never gives more than
  playing gave, and progress only grows: claiming twice changes nothing.
  No lessons loaded or no key: 503, and the browser keeps its receipts.

Alternatives that lost:

- Storing guests' progress on the server under a random guest id: a new
  table of anonymous rows to expire, and a cookie for guests, for what a
  signed receipt does with no storage.
- A JSON Web Token library: a much larger dependency for one fixed
  message format.
- Refusing a whole message for one bad receipt: a receipt that expired in
  the browser would make the guest lose every other one.

### Consequences

- A receipt is a bearer token: anyone holding it can claim it. It only
  ever names first-island progress a guest could earn in minutes, so it is
  not worth protecting further.
- A receipt with an id that is not kebab-case does not decode, and makes
  its whole `GuestProgress` or claim body malformed (as any malformed
  message): the server never issues one, so only a hand-edited list hits
  this.
- Code: `crates/server/src/receipt.rs`, `crates/server/src/auth/claim.rs`,
  `crates/server/src/ws.rs` (`finish_chapter`, `guest_progress`),
  `crates/shared/src/study.rs` (`Receipt`, `ClaimRequest`, `ClaimResult`),
  migration `0012_server_keys.sql`, tests in `crates/server/tests/it/receipts.rs`
  and `crates/server/tests/logs/receipt_logs.rs`.

## Spaced review (M3 Task 12, 2026-12-07)

### Context

The spec says masters come back for spaced reviews (6.5). The Atlas has
a fixed ladder for it, which players already know. Reviews decide
nothing beyond when a master comes back, but they are still judged by
the server, like every answer (ADR 004, ADR 030).

### Decision

- **The ladder is the Atlas's.** `shared::review::LADDER_DAYS = [3, 7,
  30, 90]`. Finishing a master (every required chapter) schedules its
  first review 3 days later, on step 0. A **passed** review moves one
  step up and is due after that step's days (7, then 30, then 90; it
  stays at 90). A **failed** review moves one step down (not below 0),
  sets "needs review" and is due **one day** later; the next pass clears
  the flag. `review::after(step, passed) -> (new_step, due_in_days,
  needs_review)` is the whole rule, pure and unit-tested.
- **A review** is up to 3 questions drawn from **different required
  chapters**, as the Atlas draws them: the required chapters in a random
  order, each with its questions in a random order, then one question
  from each chapter in turn until there are 3. The extra chapter is never
  used. A master with fewer questions gets fewer.
- **Pass or fail.** The questions go through the chapter path:
  `ClientMsg::StartReview { master }` gets `ServerMsg::ReviewStarted
  { master, questions }`, then `NextQuestion` / `QuestionAsked` /
  `AnswerQuestion` / `QuestionResult` exactly as in a chapter (options
  shuffled on the server, the key never sent, a wrong answer asked again).
  The review passes only with **zero wrong answers**. After the right
  answer to the last question the server records it and sends
  `ServerMsg::ReviewDone { master, passed, next_due_in_days }`, then a
  new `Progress`. There is no "finish" message: `FinishChapter` during a
  review is refused with `NoSession`.
- **Only when due.** `StartReview` is accepted only when the master's
  review is due; otherwise `OutOfOrder` ("not yet"), and `Locked` for a
  master that is not in the content. A database error reading or saving
  the review is `ServerError`, and the review stays due. `ProgressView.reviews_due` lists
  the due masters, flagged ones first, then the longest overdue.
- **Accounts only** (the plan's open question 3, decided by the owner):
  a guest's `StartReview` is refused with `SignInToPlay`, the reason
  guests already get for what needs an account, and a guest's
  `reviews_due` is always empty. Reviews are a reason to sign in. A
  master a guest finished and then claimed on login
  (`POST /me/progress/claim`) gets its first review at the claim.
- **The server's clock, in UTC.** Due times are computed and compared in
  UTC seconds since the Unix epoch from the server's clock (never the
  browser's), and stored as `TIMESTAMPTZ`. The server reads the time
  through `Settings::clock` (`crates/server/src/clock.rs`): the system
  clock in production, a manual clock that tests hold still and move by
  hand. Tokio's paused clock was not enough: it moves neither the system
  clock nor the database's.
- **`LAMBDARIA_REVIEW_DAY_SECS`** (default 86 400) sets the length of one
  ladder "day", so QA can run the ladder in minutes locally. `0` is
  refused. Staging and production leave it unset.
- **Storage** (migration 0013): `reviews` (account, master, `step` 0 to
  3, `due_at`, `needs_review`, `last_at`; primary key account + master),
  `ON DELETE CASCADE` from `accounts`, no foreign key to the content
  store. The migration also schedules the first review of every master
  already finished, 3 days after it was finished. A finished review is
  saved only while still due, so two tabs finishing the same review count
  once: the first gets `ReviewDone`, the other `OutOfOrder`. Retaking a chapter of a finished master never moves its review.
- **Export and deletion** (ADR 028): `GET /me/export` gains `reviews`;
  deleting the account deletes them through the cascade.

Alternatives that lost:

- Reviews for guests, signed like receipts: more to keep in the browser
  for 30 days, and nothing to gain for a player who can sign in.
- Calendar days in the player's time zone (the Atlas counts local days):
  the server would need each player's time zone; fixed 24-hour steps from
  the server's UTC clock are simpler and the same for everyone.
- A separate `FinishReview` message: the server already knows when the
  last question is answered right.

### Consequences

- `reviews_due` is computed when the progress is read (on joining, and
  after every chapter, review or `StartChapter`): a master that becomes
  due while the player stays connected shows up at the next of those, or
  on reconnecting.
- Code: `crates/shared/src/review.rs`, `crates/shared/src/protocol.rs`
  (`StartReview`, `ReviewStarted`, `ReviewDone`),
  `crates/server/src/study.rs` (`start_review`, `Session::reviewed`),
  `crates/server/src/progress.rs` (`load_view`, `reviews_due`,
  `schedule_first_review`, `due_step`, `save_review`),
  `crates/server/src/clock.rs`, `crates/server/src/ws.rs`
  (`start_review`, `finish_review`), `crates/server/src/auth/claim.rs`,
  `crates/server/src/privacy.rs`, `crates/server/src/config.rs`,
  migration `0013_reviews.sql`, tests in `crates/server/tests/it/review.rs`.

## Island opened and the progress push after a claim (M4 Task 2, 2026-12-09)

### Context

The M3 client learned that an island opened by diffing two `Progress`
snapshots, and which boss a `BossOver` closed by remembering the
`BossStarted` id. A claim of a guest's receipts (`POST
/me/progress/claim`) changed the stored progress, but a tab already open
on the account saw it only after a reload. M4's dock panel and arena need
both facts from the server.

### Decision

- `ServerMsg::IslandOpened { island }`, one per island a change opened:
  the islands open now that were not open before
  (`shared::progress::newly_opened`, a `BTreeSet` difference of
  `open_islands`). After a victory an account gets it after the new
  `Progress`; a guest, who gets no `Progress` there, after the `BossOver`.
  A boss beaten again opens nothing and sends none.
- `BossOver` gains `boss: Option<BossId>`, with `#[serde(default)]` and
  left out of the JSON when `None`; the server always fills it. Protocol
  v2, additive only (ADR 020): an old client ignores the new field and
  drops the new message it cannot decode.
- After a claim merges its receipts, the account's live connection (the
  seat holder, ADR 039) is told with a `rooms::Notice` over a channel
  held in its seat: the connection reads its progress again, sends a
  fresh `Progress`, then an `IslandOpened` for each island the claim
  opened. The HTTP request never writes to the socket itself. With no
  live connection nothing is sent and the claim still succeeds: the next
  connection reads the progress at its join.

### Consequences

- A claim that merged nothing new still pushes the (unchanged) progress
  to the live connection, which is harmless and keeps the rule simple.
- Code: `crates/shared/src/progress.rs` (`newly_opened`),
  `crates/shared/src/protocol.rs`, `crates/server/src/boss.rs`
  (`Fight::over`), `crates/server/src/ws.rs` (`boss_won`, `on_notice`),
  `crates/server/src/rooms.rs` (`Notice`, `Rooms::notify`),
  `crates/server/src/auth/claim.rs`; tests in
  `crates/server/tests/it/boss.rs` (with the fixtures in
  `crates/server/tests/fixtures/java`) and `receipts.rs`.

## Links

- Spec, sections 6.5, 6.6, 7.2, 8.1 and 9.
- [M3 plan](../superpowers/plans/m3-lessons.md), Tasks 9, 11 and 12.
- RFC 2104 (HMAC) and RFC 4231 (HMAC-SHA256 test vectors).
- ADRs [020](020-interiors-as-rooms.md) (additive protocol changes),
  [028](028-personal-data-export-deletion.md),
  [029](029-content-import-and-store.md).
