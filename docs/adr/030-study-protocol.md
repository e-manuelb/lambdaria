# 030. The study protocol: server-judged lessons, what is sent when

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

M3 makes lessons playable: a chapter is a list of IDE files, with traps
("find the line"), incidents (a log and a choice question) and the
chapter's questions (`choice`, `bug`, `complete`). The answers live in the
private `lambdaria-quiz` and reach the server only (ADR 004, ADR 029). The
spec's anti-goals "unfair" and "can be cheated" (section 3) and its rule
that answers stay on the server (7.3) mean the client must never hold an
answer before the player gave one, and that every right or wrong, and
whether a chapter counts, is decided on the server. The Atlas, whose
behavior M3 carries over, asks questions one at a time, shuffles options,
and on a wrong answer shows the explanation and asks the same question
again.

## Decision

- **Over the WebSocket, one session per connection.** A study session is
  solo state owned by the connection's task, not by a room (ADR 010 is
  unchanged). It ends with `LeaveStudy`, a new `StartChapter` or the
  disconnect. Nothing is saved before `ChapterDone`. The WebSocket, not
  HTTP, because guests have a connection but no session cookie, and M7 and
  M8 (duels, the arena) build on the same connection.
- **One item at a time.** The lesson routes (ADR 029) carry only slot ids.
  A trap or incident's content reaches the client in `SlotOpened` when the
  player opens it; a question's text in `QuestionAsked` when it is asked.
  Questions come in the content's order; `NextQuestion` is accepted only
  after the current one was answered right.
- **Shuffling on the server.** A question's options are shuffled for each
  asking, and the session keeps the order (`order[shown] = content index`),
  so a `Pick::Option` is the index as shown. An incident's options are
  shown in the content's order, as the Atlas does. The shuffle uses a small
  generator (SplitMix64) seeded from the operating system per chapter: the
  order must be unguessable in advance, not secret.
- **The Atlas retry rule.** A wrong answer to a question sends its `why`
  and asks the same question again, reshuffled. A wrong trap line or
  incident option sends the hint; the slot must still be answered right.
  A chapter is finished only when every slot and every question was
  answered right in this session.
- **What each message may carry:**

  | Message | Carries | Never |
  |---|---|---|
  | `ChapterStarted` | slot ids, question count | any text |
  | `SlotOpened` | trap code, language, nature; or incident log, notes, question, options | the line, the right option, hint, `why` |
  | `SlotResult` | wrong: the hint; right: the `why`, and a trap's `line` | the line when wrong |
  | `QuestionAsked` | the question, options in this asking's order, its code and language (a `choice` has them only when it comes with code: `snippet`, `lang`) | the right index or line |
  | `QuestionResult` | the `why`; `filled` (the completed line) only when right | the right index or line, ever |
  | `ChapterDone` | master done, techniques newly given | |
  | `StudyRefused` | one reason | |

  The `why` after a wrong answer is the Atlas behavior; whether duel
  questions may come from lesson questions is M6's decision (plan, open
  question 7).
- **Starting.** The master's island must be open for the player (ADR 031);
  a guest may play only the first island of each track (`SignInToPlay`);
  chapter k needs chapters 1..k-1 done, and the extra chapter every
  required one (`OutOfOrder`). A done chapter may be taken again. A master
  or chapter not in the content is `Locked`. Without the quiz
  (`has_quiz = false`) or without any content, every `StartChapter` gets
  `AssessmentUnavailable`.
- **Refusals** are exactly `Locked`, `OutOfOrder`, `SignInToPlay`,
  `AssessmentUnavailable`, `NotAsked` (an answer to a slot or question
  that is not open or asked now, or already answered right), `NoSession`,
  `SlowDown` and `ServerError` (a database error; added after the first
  clients, which cannot decode it and ignore the frame). A refusal
  changes nothing.
- **Finishing.** The chapter is recorded through `progress::save_chapters`
  (only grows, ADR 031); when it completes the master's required
  chapters, `ChapterDone` lists the master's techniques (once: a replay
  gives none). An account then gets a fresh `Progress`, and the
  connection's cached copy is replaced, so the next `Welcome` (a door)
  sends the saved progress. A guest's finished chapter is not kept until
  receipts exist (Task 11, a commented hook in `ws.rs`).
- **Rate limit.** Study messages have their own token bucket per
  connection: 5 per second, 10 at once (`Settings::study_per_second`,
  `study_burst`). Over it a message is dropped with `SlowDown`; a
  connection over it for `over_limit_close_after` is closed with 1008, as
  for moves.
- **Logs** carry counts only, once per connection: chapters started and
  done, refusals by reason. Never an account id, a content id or a text.
- **Protocol version stays 2:** every message is an addition (ADR 020).

Alternatives that lost:

- Lessons and answers over HTTP: a guest has no cookie to tie a session
  to, and the answers would sit in a cacheable response.
- Sending the whole chapter's questions at start: one message would hold
  every question's text before the player got to it.
- Shuffling on the client: the client would need the right index to map
  the player's pick back.

## Consequences

- The client (Task 17) keeps no answer state: it shows what the server
  sends and says what the player picked.
- A quick client can play a chapter in about twenty messages; the limit
  of 10 at once and 5 a second is above any human pace and below a script
  flooding answers.
- Guests can finish only chapter 1 of each master until Task 11 gives them
  receipts (later chapters need the earlier ones done).
- Code: `crates/shared/src/study.rs`, `crates/shared/src/protocol.rs`,
  `crates/server/src/study.rs` (the pure session),
  `crates/server/src/ws.rs` (`Session::on_study`),
  `crates/server/src/limit.rs`, `crates/server/src/lib.rs` (`Settings`),
  `crates/server/src/content/store.rs` (`rules_outline`, `lesson_view`);
  tests in `crates/server/src/study.rs`, `crates/server/tests/it/study.rs`
  and `crates/server/tests/logs/study_logs.rs`.

## Links

- Spec, sections 3, 6.5, 6.6, 7.3 and 12.
- [M3 plan](../superpowers/plans/m3-lessons.md), Task 10.
- ADRs [004](004-assessment-in-private-repo.md),
  [010](010-rooms-as-tasks.md), [020](020-interiors-as-rooms.md),
  [029](029-content-import-and-store.md),
  [031](031-progress-unlocking-review-receipts.md).

## Note, 2026-12-24: duel questions

M6 answered the open point about duels: they ask the lesson questions of
masters both players have finished, and unlike a lesson they send the `why`
only at the end of the duel (the owner, 2026-12-22;
[ADR 056](056-duel-rules-and-questions.md)).
