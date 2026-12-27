# M6 · Duel Implementation Plan

> **Status:** Approved. The five spec changes were accepted by the owner on 2026-12-22; the other decisions were decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review. Written on 2026-12-22 against `main` at 6847c5e.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev and Designer bots; the QA bot validates code, and the Designer bot reviews every PR that changes anything visible (spec section 15).

> **Decisions from the duel reference:** the seven recommendations of `~/OpenBot/Shared/lambdaria-design/briefs/m6-duel/LEIA.md` (Task 2) were decided by the Tech Lead under the owner's delegation, on 2026-12-24, open to the owner's review. They are marked **R1** to **R7**, by the number they have there, in the tasks they touch (7 to 12). None changes ADR 056, 057 or 058.

## Spec changes accepted by the owner on 2026-12-22

The spec (8.4, 6.2, 7.1) fixes the frame: invite or Arena queue, 2 picks and 1 ban each, only topics both have studied, 7 rounds, faster right answers score more, the server judges, the "why" at the end, a simple rating used only by the queue, and spectators. The five points below changed something the spec said. They were accepted by the owner on 2026-12-22, and the spec now says the same. Points keep the numbers the plan was first reviewed with.

- **Change 1.** **20 or 30 seconds per round?** The spec said 20. At about 200 words a minute (an estimate, not a measurement), 20 seconds are enough to read some 40 words and think a little; 30 seconds, some 60. Counting question, options and code, in the longer of the two languages, and leaving out "click the line" questions (counted on 2026-12-22, all tracks together, before the rule about shared tracks):

   | Limit | Questions that fit today | Middle master | Weakest master |
   |---|---|---|---|
   | 40 words (20 s) | 995 | 3 | 0 |
   | 60 words (30 s) | 2,591 | 10 | 4 |

   30 seconds and 60 words. A round ends as soon as both have answered, so quick players do not wait. Keeping 20 seconds would have meant either few topics or a new bank of short questions.
- **Change 2.** **Which questions?** The spec named a private duel bank (section 7.3), and M3 left the choice for M6. The lesson questions of masters both players have finished. Both have met them, so it is fair, and the duel becomes a review. A bank only for duels would be new content for every master; it can come later without changing the rules.
- **Change 3.** **Does entering the Arena join the queue by itself?** The spec said yes, but people also go in to watch. No. Inside, one button says "Find an opponent". The place in the queue stays while the player walks around the world. Starting a lesson, a review or a boss fight gives it up.
- **Change 5.** **Chat between the two players?** Spec 8.2 listed a duel room chat. Not in version 1. The rounds leave no time to type, the opponent is often a stranger, and it would be one more chat to moderate. The two existing gestures (wave and dance) are shown on the duel screen instead.
- **Change 8.** **What do we store?** The spec listed duels and ratings among the stored data. Less than that: per account, the rating and how many queue duels were won, drawn and lost. No list of duels, no opponent, no answers. The privacy policy gets one line about it, so that task waits for the owner's merge; the rest of M6 does not.

## Product decisions

Decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review. The spec is silent on these six.

- **Decision 4.** **Do both have to accept?** The spec says nothing of it. Yes, 15 seconds to accept when the queue finds someone. Otherwise a player who walked away from the computer starts a duel and loses it.
- **Decision 6.** **Who can you challenge?** A friend who is online, or any account in your room, from their card. Not guests, and not across a mute or a block. After a refusal, the same person cannot invite you again for 10 minutes.
- **Decision 7.** **What counts for the rating, and who sees it?** Only queue duels count. Invited duels are for fun, so nobody can gain points with a friend's help. The number is not shown in the game; it only finds you a fair opponent. It appears in "Download my data".
- **Decision 9.** **What do spectators see?** The two names, the score, and each question only after its round ends, so nobody can whisper an answer in time. Only queue duels can be watched; an invited duel is private.
- **Decision 10.** **What if a player drops out?** The duel goes on, and they can come back to it by signing in again. Three rounds in a row without an answer lose the duel. It is cancelled instead if, at that moment, the other player's connection is also down, or the other has not answered the last two rounds either, connected or not; one missed round alone does not cancel. If both are gone, it is cancelled and counts for nobody. Leaving (`LeaveDuel`) is a forfeit at any time, bans and picks included; a player who only loses the connection during them has the server choose at random after 15 seconds.
- **Decision 11.** **The saga and authorization puzzles** of `core-curriculum-gaps.md`. Not in M6. If they are written as ordinary questions with options, duels will use them with no extra code.

---

**Goal:** two accounts duel on staging, by invite or through the queue, each in their own language, on desktop and phone. They ban and pick topics both have finished, play 7 rounds judged by the server, and read at the end why they missed what they missed. Others watch in the Duel Arena. No answer reaches a browser before its round ends.

**Already on `main`, not redone here:**
- the questions, with a tag each (neutral or a track, ADR 015) and variants per track (ADR 035), judged on the server by `study.rs`;
- progress per master (`shared::progress`), one connection per account and its seat (ADR 039);
- the Duel Arena building on the plaza (`building_arena` in `plaza.map`), decoration only: its door leads nowhere yet;
- rooms behind doors, opened when someone enters (ADR 040).

**From other milestones:** M5's invites (its Task 8 gives each invite a kind, so M6 adds the duel) and friends panel; M4.6's question card (its Task 14), battle stage (its Task 16A) and profile. M8 is not needed, whichever comes first; see "Order and parallel work".

**Out of scope:**
- the weekly ranking on the notice board (spec 6.2), seasons, leagues and prizes;
- duels for guests (spec 8.1) and teams;
- a rematch button that skips the invite; a history of duels; statistics per topic;
- a duel-only question bank and new question types;
- catching someone who asks a friend or an AI. A round is short and the rating buys nothing; build results never count either (ADR 045).

**Architecture:**
- **`shared`** (stays pure): `duel.rs` (new), with the bans and picks, the rounds, the score and the rating formula; new messages in `protocol.rs`, **additive only** (ADR 020).
- **`server`:**
  - `duel/` (new): `questions.rs` (what two players may be asked), `task.rs` (one Tokio task per duel, with the clock), `queue.rs`, `mod.rs` (the registry, by account);
  - `invites.rs` (from M5): the duel kind;
  - `ws.rs`: one more branch in the connection's loop, and coming back to a duel after a reconnection;
  - `rooms.rs`: the Arena as a room of each plaza copy;
  - one migration, in Task 13 only.
- **`client`:** `study/duel.rs` (new, the state driven by server messages), `ui/duel/` (new), and additions to the player card, the friends panel and the scene.
- **A duel is not a room.** The two players may be in different plazas and languages. Their characters stay where they are, and the duel is a screen on top of the world. The spec's section 12.3 counts duels among the rooms but leaves the exact shape to the builder.

```
invite accepted ─┐
                 ├─> duel task (clock, score, answers) ──> player A, in A's language
queue: a pair ───┘            │                       └──> player B, in B's language
                              └── after each round ──────> spectators in the Arena
```

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md` sections 3, 6.2, 7.1, 7.3, 8.1 to 8.4, 9, 10 and 12. ADRs 004, 010, 015, 020, 027, 028, 030, 031, 035, 037, 039, 040, 045.

## New decisions

Each takes the next free ADR number at merge time. Task 1 writes the three.

| ADR | Decision |
|---|---|
| Duel rules and questions | Changes 1, 2, 3 and 5, decision 10 and the rules below |
| A duel is its own task, found by account | Not a room, not tied to a connection: a player who reconnects joins it again. It never touches the database; the result goes out through a queue to a writer. |
| Duel rating | Elo, start 1200, K = 32, never below 100; queue duels only; what is stored (change 8) and for how long |

**The rules, settled here so no task reopens them:**

- **A topic is a master both have finished.** Islands would be too few: a new player would wait for months of study to have six. A master is offered only if it has at least 3 questions these two may get.
- **A question these two may get:** from a required chapter; a choice or a "complete the code"; at most `MAX_WORDS` in both languages; and tagged neutral, or with a track in which both have finished at least one master. A question that has a variant for only one player's track is shown to both in the original.
- **Bans and picks:** the server shows up to 8 topics at random. A bans, B bans, A picks, B picks, B picks, A picks. Who is A is random. Each step has 15 seconds; then the server chooses at random.
- **Few topics in common:** with 3 to 5 there are no bans or picks, and the server uses them all. With fewer than 3 the invite says so, and the queue does not pair the two.
- **The 7 questions** go round the 4 chosen topics in a random order, with no repeats.
- **Score:** a right answer is worth 100 points, plus 100 × the time left ÷ the round's time, rounded down. A wrong one or none is 0. The server's clock counts, from when it sent the question to when the answer arrived. Equal totals are a draw.
- **The first answer is final.** One tap sends it, as in boss fights.
- **During a round** each sees only whether the other has answered. **After it** (5 seconds): who was right, the points and the score. The right option is never sent, as in lessons (ADR 030).
- **At the end:** the `why` of each question the player missed, in their language.
- **A duel lasts at most about 6 minutes:** 90 seconds of bans and picks, 7 rounds of 30 seconds and the pauses.

## Global Constraints

- **Can start now:** the plan is approved. Task 8 needs M5's Tasks 8 and 9. The client tasks need M4.6's Tasks 14 and 16A. Tasks 1 to 7 need neither.
- **Carried over from M0–M4.5:** the `shared` purity rule; English in the repository, PT only in `pt` Fluent files and `docs/legal/*.pt.md`; teaching comments `// Book ch. N (topic): ...`; every visible text is a Fluent key, in both languages; no AI attribution in titles, bodies or comments, and the commit trailer of the model that wrote it.
- **Nothing helps a cheat.** No message, log or error says which option is right, not even to the player who answered. Each player's options have their own order. A message for a round that is over, a second answer or an option not offered changes nothing.
- **Mutes and blocks** use the same set the connection already has (`safety.rs`): no invite, no pairing and no watching across them, and every refusal reads "not available" (ADR 027).
- **Logs carry counts only:** duels started, finished, cancelled, time in the queue. Never a name, an id, a question or a rating.
- **Bounded:** one duel, one place in the queue and one duel invite sent at a time per account; 20 spectators per duel; each player's channel holds 32 messages, and a full one counts as a lost connection.
- **A deploy ends the duels going on.** They count for nobody, and the players read why.
- **Budget: US$ 0 added.** No new service and no new crate.
- **Size ceiling (ADR 037):** the release `.wasm` stays at most **1,048,576 B gzip**. Every client PR states the number and the change since `main`; a jump over 30 KB is explained.
- **Files another Dev may have open:**

  | File | M6 tasks |
  |---|---|
  | `crates/shared/src/protocol.rs` | 4, 8, 11, 12 |
  | `crates/server/src/ws.rs` | 6, 7, 8, 12 |
  | `crates/server/src/{room,rooms}.rs`, `crates/shared/maps/plaza.map` | 11 |
  | `crates/server/src/invites.rs` (M5) | 8 |
  | `crates/server/migrations/`, `privacy.rs`, `docs/legal/` | 13 |
  | `crates/client/src/render/battle_stage/` (M8) | 9 |
  | `crates/client/src/{app,scene}.rs`, `locales/*/main.ftl` | 9 to 12 |

  Small PRs, rebased on the day they merge; new enum variants go at the end; Fluent keys in their own `# Duel` section. When both Devs need `protocol.rs` or a migration in the same week, the Tech Lead decides who goes first.
- **Done means all of these pass:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (and the client for `wasm32-unknown-unknown`), `cargo test --workspace` with `DATABASE_URL`, `trunk build --release`, `ci`, and QA's approval. **Visual tasks** also need the Designer's approval on the same SHA, with screenshots at 1000×800, 360×800 and 390×844, in PT and EN, Light and Night.
- **Screen checks,** part of the "Done when" of Tasks 9 to 12, because the reference is a still prototype and did not test them. The PR says how each was checked:
  - **Widths:** phone 360×800 and 390×844, and the computer below 1000 px, at 900 and at 700 (the narrowest before the phone's layout). Each in PT and EN, Light and Night, with nothing cut, overlapping or under 44 px to the touch.
  - **Phone:** what is longer than the screen scrolls inside its own area and never moves the page; with the keyboard open, where the screen can meet a text field, the field and its button stay in view.
  - **Screen reader:** a pass with VoiceOver; each task says what must be heard.
  - **Focus:** the order follows the screen, focus is always visible, and Esc closes the top layer and gives the focus back to what opened it.
  - **Contrast:** measured, not judged by eye, for every colour the screen adds, in Light and in Night: 4.5:1 for text, 3:1 for marks, edges and the focus ring. The numbers go in the PR.

## Review Focus

1. **No leak:** with both sockets and a spectator's open, nothing before the end of a round tells the answer, and nothing ever tells the right option.
2. **Fair questions:** no question from a master or a track one of the two has not studied.
3. **The clock is the server's.** A client that lies about time, answers twice or answers late gains nothing.
4. **Coming back works:** a reload in the middle of a round shows that round, with the time that is left.
5. **Nobody is stuck** in a duel, a queue or an invite, whatever the other does.
6. **A duel is not a way around a mute or a block,** and does not reveal one.

---

## Slice 0: Decisions and reference

### Task 1: The three ADRs (docs)

**Not visual:** QA only. Can start now.

**Files:** create the three ADRs of the table in `docs/adr/`; modify `docs/adr/README.md`; add a dated note to ADR 030, which left the choice of questions to M6, and to ADR 004, which still names a duel bank. The spec already carries the owner's five changes.

- [ ] Write them from the changes and decisions at the top of this plan, saying who decided each.
- [ ] **Commit.** `docs(adr): duel rules, duel task and rating`

**Done when:** each change and decision above is in an ADR and `ci` is green.

### Task 2: Duel reference (Designer)

**Visual:** approved by the owner, or by the Tech Lead under a delegation in force. Starts after M4.6's Task 1 (final style reference). In parallel with Tasks 1 and 3 to 8.

**Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m6-duel/`, desktop 1000×800 and phone 360×800, Light and Night.

> **Camera (owner, 2026-12-22):** a round uses the battle's duel camera (`briefs/ui-refresh/batalha-duelo/LEIA.md`): the opponent up on the right, from the front; you down on the left, from behind and closer. Each one's plate, on the opposite side, shows the name and the score, since a duel has no health. The questions stay in the panel below. Whose side a spectator sees is settled in Task 12 (R1).

- [ ] The challenge from the player card and from the friends panel; the notice that arrives, with the time left; waiting, refused, expired, too few topics in common.
- [ ] The queue: the button in the Arena, the small mark while waiting in the world, "opponent found" with accept.
- [ ] Bans and picks: 8 topics, whose step it is, the time, what is banned and picked.
- [ ] A round at 360 px with a 60-word question and with code: both players, score, round, time, "the other has answered".
- [ ] The pause between rounds; the opponent lost the connection; coming back to a duel.
- [ ] The end: won, lost, draw, cancelled, won because the other left; the list of missed questions with the why.
- [ ] The Duel Arena inside: the map, where duels are listed, and watching one.
- [ ] A key table with every new text in PT and EN.

**Done when:** the reference is approved and covers every state above.

---

## Slice (a): The rules (shared)

### Task 3: The duel machine (shared)

**Not visual:** QA only. Can start now, in parallel with Tasks 1 and 2.

**Files:** create `crates/shared/src/duel.rs`; modify `crates/shared/src/lib.rs`.

- [ ] Constants: `ROUNDS` 7, `ROUND_SECS` 30, `PAUSE_SECS` 5, `STEP_SECS` 15, `TOPICS_SHOWN` 8, `MIN_TOPICS` 3, `TOPICS_TO_PICK` 6, `MAX_WORDS` 60, `MISSED_IN_A_ROW` 3.
- [ ] `Draft`: the ban and pick steps, by topic index. It refuses the wrong player, a used topic and a finished draft.
- [ ] `Duel`: rounds, one answer per player and round, the score from the time left, three misses in a row, and the ending (`Won`, `Draw`, `Forfeit`, `Cancelled`). It learns "right" or "wrong" from the server and never sees a question.
- [ ] `rating::after(a, b, result)`: integers in and out, floor 100.
- [ ] Tests: the order of steps; the score at 0, at the last moment and at half; both quick, one late, none; draw; forfeit by each side and both; the ratings of two equal players change by 16 and add up to the same total; the same result whichever player comes first.

**Rust Book:** ch. 5 (structs), ch. 6 (enums for each stage), ch. 11 (tests).

**Done when:** the tests cover each rule in "The rules".

### Task 4: The messages (protocol)

**Not visual:** QA only. Starts after Task 3. **Conflict risk:** `protocol.rs`.

**Files:** modify `crates/shared/src/protocol.rs`.

- [ ] From the client: `JoinDuelQueue`, `LeaveDuelQueue`, `AcceptDuel { duel }`, `DeclineDuel { duel }`, `DuelDraft { step, topic }`, `DuelAnswer { round, pick }`, `DuelGesture { gesture }`, `LeaveDuel`.
- [ ] From the server: `DuelQueue { waiting }`, `DuelFound { duel, seconds }`, `DuelStarted { duel, you, opponent, rated }`, `DuelDraftState { topics, step, turn, seconds, … }`, `DuelRound { round, topic, view, seconds }`, `DuelAnswered`, `DuelRoundOver { round, yours, theirs, score }`, `DuelOpponent { here }`, `DuelGesture`, `DuelOver { ending, score, missed }` and `DuelRefused { reason }`.
- [ ] `DuelSnapshot`, sent to a player who comes back: the stage, the score and the time left, never whether their answer was right before the round is over.
- [ ] `DuelRefusal` is internally tagged, with a last `#[serde(other)] Unknown`.
- [ ] An opponent is a name and a look, never an id that can be used elsewhere.
- [ ] Tests: each message round-trips; a client without M6 skips every new one (ADR 020); only `DuelOver` can carry a `why`, and none has a field for the right option.

**Rust Book:** ch. 6 (enums), ch. 10 (traits, `serde`).

**Done when:** the protocol tests pass and `PROTOCOL_VERSION` is unchanged.

---

## Slice (b): The server

### Task 5: What two players may be asked (server)

**Not visual:** QA only. Starts after Task 3; in parallel with Task 4.

**Files:** create `crates/server/src/duel/{mod,questions}.rs`; modify `study.rs` (share what builds and judges a question) and `lib.rs`.

- [ ] `topics(outline, content, a, b)`: the masters both have finished with at least 3 allowed questions, by the rule above. Words are counted once, when the content is loaded.
- [ ] `draw(topics, rng)`: 7 questions. Each player gets the same question in their own language, with the options in their own order.
- [ ] `lambdaria-content stats` gains a count of duel-ready questions per master (ids and counts only, ADR 015), so Content sees which masters are thin.
- [ ] Tests with the fixtures: a master only one has finished; an extra chapter; a long question; a "click the line"; a track tag with both, one and none; a variant; 3 to 5 topics, and 2; a PT and an EN player with the same question and different orders.

**Rust Book:** ch. 8 (collections), ch. 13 (iterators).

**Done when:** lessons, reviews and boss fights pass their tests unchanged, and the new tests pass.

### Task 6: The duel task (server)

**Not visual:** QA only. Starts after Tasks 4 and 5. **Conflict risk:** `ws.rs`.

**Files:** create `crates/server/src/duel/task.rs`, `crates/server/tests/{duel,duel_logs}.rs`; modify `duel/mod.rs`, `ws.rs`.

- [ ] One task per duel, with Tokio timers; the durations are in `Settings`, so tests shorten them. The registry finds a duel by account and forgets it when the task ends, by any path.
- [ ] A round ends when both have answered or when the time is over.
- [ ] Starting ends a chapter, a review or a boss fight only if the player accepted knowing it: a busy player cannot accept, and reads why. During a duel, those messages are refused.
- [ ] A lost connection leaves the duel running. When the account connects again, on any device, it gets `DuelSnapshot`. `LeaveDuel` is a forfeit.
- [ ] Until Task 7, tests start duels directly.
- [ ] Tests with real sockets: a full duel; a late and a double answer; a round from the past; both languages; a reload during bans, during a round and during the pause; a device taking over; one and both gone; a slow socket; and a scan of every frame of both for anything that marks the right option.

**Rust Book:** ch. 16 (channels), ch. 17 (tasks, `select!`, timers), ch. 15 (`Drop`).

**Done when:** two test sockets finish a duel and no path leaves a registry entry behind.

### Task 7: The queue (server)

**Not visual:** QA only. Starts after Task 6. **Conflict risk:** `ws.rs`.

**Files:** create `crates/server/src/duel/queue.rs`; modify `duel/mod.rs`, `ws.rs`, `tests/duel.rs`.

- [ ] One queue for the whole server, across languages and plazas. Accounts only. Joining twice is one place.
- [ ] Pairs need 3 topics in common and no mute or block between them. The closest rating goes first: a difference of up to 100 at the start, 100 more every 10 seconds, anyone after a minute. Until Task 13 every rating is 1200.
- [ ] Both accept in 15 seconds. Whoever accepted returns to the front if the other does not; whoever did not leaves the queue. The same two are not offered to each other again for a minute.
- [ ] **R5: the opponent stays unnamed until the duel starts.** `DuelFound` carries the duel and the seconds, and no name, look, rating or track. The names first come in `DuelStarted`. A test reads the frame.
- [ ] A lost connection, a lesson, a review or a boss fight leaves the queue.
- [ ] The pairing is a pure function over the waiting list and the time, tested alone; then with sockets.

**Rust Book:** ch. 13 (iterators and closures), ch. 16 (shared state).

**Done when:** six test accounts with different ratings, topics and blocks are paired as the rules say.

### Task 8: The duel invite (server)

**Not visual:** QA only. Starts after Task 6 and M5's Task 8. **Conflict risk:** `invites.rs`, `ws.rs`.

**Files:** modify `crates/server/src/{invites,ws}.rs`, `crates/shared/src/protocol.rs` only for the new kind, `tests/duel.rs`.

- [ ] The duel is a kind of M5's invite: 2 minutes, in memory, the same limit per minute, the same silent dismissal.
- [ ] Besides friends, it accepts an account in the same room, by its `PlayerId`. Leaving the room does not cancel it.
- [ ] Checked when sent and when accepted: both are accounts, neither hides the other, neither is in a duel, and at least 3 topics in common.
- [ ] **R4: a dismissal tells the sender nothing.** Their invite runs to the end of its 2 minutes and they read only that it expired, as if nobody had answered.
- [ ] Ten minutes without a new invite from the same person after a dismissal. **R4:** an invite refused for that reason, or because the other player is already in a duel, muted or blocked, gets one and the same refusal, "not available right now", which never says which it was (ADR 027). Too few topics in common has its own text, and is answered only when none of those applies, so it reveals no mute or block.
- [ ] Tests: friend, stranger in the room, guest, a dismissal (no frame to the sender before the expiry), mute and block in both directions, already in a duel, too soon after a dismissal, the same refusal for each of these, someone in a lesson, a review or a boss fight (the invite stays open and the sender is told nothing), a block with too few topics, too few topics, two crossed invites (they start one duel), an expired one.

**Rust Book:** ch. 6 (`match`), ch. 10 (one shape, two kinds).

**Done when:** an accepted invite starts a duel between two plazas of different languages.

---

## Slice (c): What players see

### Task 9: The duel screen (client)

**Visual:** QA and Designer. Starts after Tasks 2 and 6 and M4.6's Tasks 14 and 16A. **Conflict risk:** `app.rs`, `main.ftl`.

**Files:** create `crates/client/src/study/duel.rs` and `ui/duel/`; modify `render/battle_stage/{mod,layout,moments,painter,tests}.rs`, `app.rs`, both `main.ftl`.

> **Camera (owner, 2026-12-22):** the round is drawn on M4.6's stage (`render/battle_stage/`), with the opponent on the far side in place of the boss, from the front, with the look that `DuelStarted` brings, and you on the near side, from behind. No second drawing of the stage.

- [ ] `study/duel.rs`: plain Rust driven only by server messages, tested on the host, like `study/battle.rs`.
- [ ] Bans and picks, the round, the pause, the end and the missed questions, reusing the question card.
- [ ] **R3: sizes on the stage.** On a computer you are drawn at 4× and the opponent at 3×; on a phone, at 3× and 2×. The difference gives the depth. Today `zooms` in `layout.rs` gives a player on the far side 2× everywhere and the near one 3×, or 2× on a phone's short stage, where both would come out equal. It changes only when the far side is a player: the boss battle and the group battle keep their sizes. A computer window too short for 4× (a stage under 400 px high) uses 3× and 2×. On a phone's shortest stages (in the reference, 232 px in a round and 200 px in the bans and picks and at the end) it is the name plates that shrink or move, not the players, so no plate covers a figure; `plates_and_tags_never_cover_a_figure` gains both sizes.
- [ ] **R2: the attack.** In the pause after a round, a blow flies only when one player was right and the other was not, from the one who was right to the other. Both right, or neither: only the points, with no blow. With reduced motion there is never a blow, only the points. The stage's blow goes only from the far side to the near one today, so it learns the other way too.
- [ ] The time is drawn from the seconds the server sent. At zero the screen waits for the server.
- [ ] Screen readers hear the question, "10 seconds left" once, and the result. Keys 1 to 4 answer. Reduced motion is respected. Right and wrong are never shown by colour alone.
- [ ] A reload returns to the duel.

**Rust Book:** ch. 6 (one enum per screen), ch. 18 (patterns).

**Done when:**
- Two browsers, PT and EN, finish a duel on desktop and phone, with every ending seen.
- The boss battle's stage tests pass unchanged.
- The screen checks pass. Here:
  - **Phone:** a 60-word question, a long line of code and the list of missed questions scroll, with the time and the score in view. The duel has no text field, so there is no keyboard to check, unless a chat's was open when the duel started: it closes.
  - **Screen reader:** whose turn it is in the bans and picks, the question, "the other has answered", "10 seconds left" once, the round's result and the ending.
  - **Focus:** it goes to the question when a round starts and to the result when the duel ends. Esc closes "Leave the duel?" and returns to the question; it never forfeits by itself.
  - **Contrast:** the round marks (right, wrong and their stripes), the points over the stage and the time.

### Task 10: Challenge and queue (client)

**Visual:** QA and Designer. Starts after Tasks 7, 8 and 9 and M5's Task 9. **Conflict risk:** `app.rs`, `main.ftl`.

**Files:** modify `crates/client/src/ui/{player_card,friends,notices}.rs`, both `main.ftl`; create `ui/duel/queue.rs`.

- [ ] "Challenge to a duel" on the card and in the friends panel; the notice and each refusal. It covers no lesson and no fight.
- [ ] **R7: the friends panel gains a sword button,** "Duel: name" for screen readers, between "Invite here" and the menu. A friend's four buttons (message, invite here, duel, more) fit in one row at 360 px, each 44 px, with a long name.
- [ ] **R4 on the sender's screen:** a dismissed challenge looks like one nobody answered: it expires. "Not available right now" is one text for already in a duel, muted, blocked and too soon. Someone in a lesson, a review or a boss fight is not refused: the invite waits, as in M5, and the sender is not told.
- [ ] "Opponent found" is a dialog, as in the reference; a challenge is only a notice. The dialog never opens over a lesson or a fight, since those leave the queue.
- [ ] **R5: "Opponent found" shows no name,** and neither does the text when the other one does not accept.
- [ ] The queue: join, the mark while waiting, leave, "opponent found". Until Task 11 the queue opens from the Arena's door on the plaza.
- [ ] Guests read that duels need an account, with the sign-in button.

**Rust Book:** ch. 13 (closures).

**Done when:**
- A duel starts from the card, from the panel and from the queue.
- The screen checks pass. Here:
  - **Phone:** a long friends list scrolls with its title in place. A challenge that arrives while the player types in the chat, with the keyboard open, covers neither the field nor "Send". "Opponent found" closes the keyboard, shows whole, and leaves the text being typed in the field.
  - **Screen reader:** a challenge that arrives, with who and the time left once, not every second; "opponent found"; each refusal.
  - **Focus:** a challenge never takes the focus by itself, and Esc never accepts or dismisses it. "Opponent found" takes the focus on the dialog, not on a button, so a key meant for the chat does not accept; Esc is "Not now"; closed, it returns the focus to where it was. Esc in the friends panel returns to what opened it.
  - **Contrast:** the mark while waiting and the notice's time.

### Task 11: The Duel Arena, inside (server, client)

**Visual:** QA and Designer. Starts after Task 10. **Conflict risk:** `protocol.rs`, `rooms.rs`, `plaza.map`, `scene.rs`.

**Files:** create `crates/shared/maps/duel_arena.map`; modify `plaza.map`, `crates/shared/src/{map,protocol}.rs`, `crates/server/src/{room,rooms}.rs`, `crates/client/src/scene.rs`, both `main.ftl`.

- [ ] The door leads to a new room of the same plaza copy, like the study room, counted in the plaza's 50 places. Room chat works there as in any room.
- [ ] `RoomKind::DuelArena` is a new name that an older client cannot read, and the door of an old tab does lead there. Follow what M4 decided for `Island` (ADR 040) and test an old client at that door: it must get a refusal or reload, never a frozen screen.
- [ ] The map starts from the reference's proposal, `briefs/m6-duel/duel_arena.map` (11×9), with a notice board on the back wall.
- [ ] **R6: "Find an opponent" is in the bar at the bottom,** and the place to join the queue moves inside with it. The notice board is for the duels going on: Task 12 makes it open their list. Guests may go in and look.

**Rust Book:** ch. 6 (exhaustive `match` finds every place to change).

**Done when:**
- A player goes in, joins the queue, walks out and is still in it.
- The screen checks pass. Here:
  - **Phone:** with the room chat's keyboard open, the field stays in view and the bottom bar does not cover it. The room's messages scroll.
  - **Screen reader:** the room's name on the way in, the button, and joining and leaving the queue.
  - **Focus:** the bottom bar is reached by keyboard. Esc in the chat gives the focus back to the game, as in any room, and does not leave the queue.
  - **Contrast:** the bottom bar and the name tags over the Arena's floor and walls.

### Task 12: Watching a duel (server, client)

**Visual:** QA and Designer. Starts after Task 11. **Conflict risk:** `protocol.rs`, `ws.rs`, `main.ftl`.

**Files:** modify `crates/shared/src/protocol.rs`, `crates/server/src/duel/{mod,task}.rs`, `ws.rs`, `crates/client/src/ui/duel/`, both `main.ftl`.

- [ ] **R1: everyone who watches sees the same side.** The server's player A is on the near side, down on the left, and B on the far side, for every spectator. Nothing switches sides. The messages to a spectator name A first.
- [ ] **R6: the notice board opens the list** of duels going on; "Live duels", in the bottom bar, opens the same list, so the keyboard reaches it too.
- [ ] The stage is Task 9's, with the same sizes (R3) and the same rule for the attack (R2).
- [ ] In the Arena, the queue duels going on, from every plaza: names, round and score. `WatchDuel { duel }` and `StopWatching`; leaving the Arena stops it.
- [ ] A spectator gets a round only when it is over: the question in their language, who was right, the score. Never the `why` or the right option.
- [ ] A duel is not listed to someone who hides, or is hidden by, one of the players. At most 20 spectators.
- [ ] Tests: two spectators get A and B in the same order; no frame of the current round reaches a spectator; an invited duel is not listed; a slow spectator never delays the duel.

**Rust Book:** ch. 16 (one sender, many receivers).

**Done when:**
- A third browser follows a duel from start to end, one round behind.
- The screen checks pass. Here:
  - **Phone:** the list of duels scrolls, and so does a long question under the stage. There is no text field; if the room chat's keyboard was open, opening the list closes it.
  - **Screen reader:** each row of the list with both names, round and score; then each round's question and result once, when the round ends.
  - **Focus:** from the board or the button into the list, from the list into the duel. Esc goes back one step at a time, to the row and then to what opened the list.
  - **Contrast:** the "Watching" label, the round marks and "Full" on a disabled row.

---

## Slice (d): Rating and staging

### Task 13: The rating, stored (server, docs)

**Not visual:** QA only. Starts after Task 7. **Conflict risk:** migration, `privacy.rs`. **It changes `docs/legal/` together with the code that starts storing the data, so the owner merges it. Nothing depends on it:** until then the queue treats everyone as equal.

**Files:** create `crates/server/migrations/<next>_duel_ratings.sql`; modify `crates/server/src/duel/`, `privacy.rs`, `tests/{duel,privacy}.rs`, `docs/legal/privacy.{en,pt}.md`.

- [ ] One table, one row per account: rating, won, drawn and lost, nothing else; `ON DELETE CASCADE`; expand-only. The previous server image runs on the new schema.
- [ ] A finished queue duel updates both rows in one transaction, outside the duel task. If the save fails, neither changes, and the players still see their result.
- [ ] The row joins the export and `rows_naming` (ADR 028).
- [ ] The policy's list (short since M9 Task 21A) gains one line, in PT and EN: your duel rating and how many queue duels you won, drew and lost, until you delete the account.
- [ ] Tests: win, draw, forfeit, cancelled, an invited duel (nothing stored), an account deleted during a duel, two duels ending at the same moment.

**Rust Book:** ch. 9 (errors), ch. 17 (async).

**Done when:** the owner merged it, and an export shows the numbers.

### Task 14: M6 on staging and the full checklist (docs)

**Visual:** the Designer walks the screens once more. Starts after Tasks 1 to 12. If Task 13 still waits for the owner, the report says so and its lines are checked later.

**Files:** create `docs/manual-tests/m6-duel.md`; update the roadmap, `README.md` and `CHANGELOG.md`.

**Checklist, on `staging.lambdaria.dev`, with test accounts, desktop and phone:**
- [ ] A friend and a stranger in the room are challenged from the card; each refusal reads well.
- [ ] A PT and an EN player from different plazas get the same questions, each in their own language.
- [ ] A Java and a Go player only get neutral questions and shared topics; two Java players also get Java ones.
- [ ] Bans and picks, by hand and by letting the time run out; two players with 3 to 5 topics in common skip them.
- [ ] People, not bots, play at least 10 duels: the report says how often the time ran out before an answer, and whether 30 seconds and 60 words feel right.
- [ ] A reload, a lost network and another device in the middle of a round return to the duel.
- [ ] Leaving, three missed rounds and both gone end as the rules say.
- [ ] The queue finds an opponent while the player walks on an island, and gives up the place when a lesson starts.
- [ ] With a mute and with a block: no invite, no pairing, no watching, and no text says why.
- [ ] A spectator is always one round behind.
- [ ] The browser's network panel shows no right option at any moment.
- [ ] A guest reads that duels need an account, and can watch.
- [ ] A deploy during a duel: a clear message, and nothing counted.
- [ ] The rating changes only after queue duels; the export shows it; a deleted account leaves none.
- [ ] Server logs of the session: counts only.
- [ ] **Commit.** `docs: M6 staging check`

**Done when:** QA and the Designer signed the list and the Tech Lead sent the owner the summary.

---

## Order and parallel work

- **Start together:** 1, 2 and 3.
- **Server line:** 3 → 4 and 5 (in parallel) → 6 → 7 and 8 → 13.
- **Client line:** 9 (after 2, 6 and M4.6's Tasks 14 and 16A) → 10 → 11 → 12.
- **Last:** 14.
- **Before M5's invites are ready:** 1 to 7, 9 and 13 can all be done; the queue alone starts a duel.
- **Safe while the other Dev has `protocol.rs` or `ws.rs` open:** 1, 2, 3 and 5.
- **With M8 (group battle):** both have a task with a clock, numbered turns and a bounded channel per member, and one more branch in the connection's loop. Whoever comes second reads the first one's code and copies its shape; a shared helper is made only if the same code would be written twice. The rules differ too much for one engine: M8's players take turns and share a health, and a lost connection leaves the group; here both answer at once, and a player can come back.
- **With M7 (studying together):** nothing shared.

## Choices made where the spec is silent

Each is the simplest and easiest to undo; the owner may change any.

1. **The server draws 8 topics** instead of listing every shared master, which for an advanced pair would be over a hundred.
2. **The two characters stay where they are.** Nobody is moved to the Arena, and others see nothing special above their heads.
3. **A queue duel does not say the opponent's rating or track** before it starts.
4. **A win gives nothing** besides the result: no unlock, no technique, no progress.
5. **Questions missed in a duel do not change the review ladder.** It can come later, if players ask.
