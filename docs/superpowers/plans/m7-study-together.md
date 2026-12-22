# M7 · Studying Together Implementation Plan

> **Status:** Partly approved; questions 1 and 2 wait for the owner; no code task starts before. Written on 2026-12-22 against `main` at 6847c5e.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev and Designer bots; the QA bot validates code, and the Designer bot reviews every PR that changes anything visible (spec section 15).

The spec (8.5) fixes the frame: on the map, players see who is online and at which master; a player can join the same lesson as someone else; the lesson has a room chat and an "ask for help" button that notifies whoever is there; reading stays individual. Questions 1 and 2 below are still open, and the tasks follow their recommendations. Points 3 to 9 are decided and keep their numbers.

## Open questions for the owner: these change the spec

1. **Can someone study without being seen?** The spec says players see who is at which master, with no exception. **Recommendation:** yes, a switch "Study on my own" in the lesson, off by default and remembered in that browser. With it on, nobody sees which lesson you are in, and you have no lesson chat and no help button. Some people do not want others to see what they are still learning.
2. **Who hears a request for help?** The spec says whoever is in the lesson. With few players online, that is often nobody. **Recommendation:** also tell the accounts in the same room (plaza, island or study room) that have finished that master, with one line and a "Go help" button. Each person gets at most one such line every 10 minutes, and none during a lesson, a review or a boss fight. This is Task 8 alone, so it can be cut.

## Product decisions

Decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review. On these the spec is silent, or the answer follows it.

- **Decision 3.** **Who shares a lesson?** Everyone who has the same master open and plays in the same language, in any plaza copy and wherever they stand, since lessons also open from the Lessons button. It is automatic: open the lesson and you are with the others. Up to 20 people; the next one starts a second group. Chapters may differ, and the list shows each person's.
- **Decision 4.** **Does the friends list show the master too?** M5 left this for M7 (its decision F7). Yes, "studying Threads", for accepted friends, unless question 1's switch is on.
- **Decision 5.** **What can guests and new accounts do?** Both are seen in the lesson, read its chat and can ask for help, because the request is a fixed sentence. Writing follows today's rules: never for guests (spec 8.1), and only after the waiting time for new accounts (spec 9). The first lesson is where help matters most.
- **Decision 6.** **Reviews and boss fights?** Not shared and not shown. A review checks what you remember alone, and M8 is the shared fight.
- **Decision 7.** **Can people give answers away in the chat?** Yes, and no filter would stop it. Accept it. Each player's options come in their own order, so "it is B" helps nobody, and lessons give no ranking. The help request never carries the question's text.
- **Decision 8.** **What do we store?** Only the chat lines, for 30 days, as in every room. Who studied with whom, help requests and the state "at this master" live in memory and are never saved. The privacy policy gets one clarifying sentence; it waits for the owner's merge and nothing depends on it.
- **Decision 9.** **The group exercises** of `core-curriculum-gaps.md` (event storming room, evaluation room, architecture kata). Not in M7. Each needs new content, its own rules and a screen of its own. First we see whether people study together; then they get a plan of their own, written after M7 and M8, with the exercises and puzzles left out of M6 and M8.

---

**Goal:** on staging, two players find each other at a master, open the same lesson, see each other in it, talk, and one asks for help and gets it, in PT and EN, on desktop and phone. Whoever prefers to study alone is not seen.

**Already on `main`, not redone here:**
- lessons judged on the server, one session per connection (`study.rs`, ADR 030). A chapter already done can be opened again, so someone who finished can come back to help;
- masters standing on their islands (`crates/client/src/masters.rs`) and the lesson catalog, which opens a lesson from anywhere;
- room chat with its filter, limits, waiting rule and 30 days (`chat.rs`, ADR 025), and mute, block and report (`safety.rs`, ADR 027);
- one connection per account (ADR 039). `PlayerId` is unique on the whole server, not only in a room.

**Out of scope:**
- seeing another person's screen, cursor or answers, and doing a chapter together;
- voice, private groups, a group leader, removing someone from a lesson;
- points or rankings for helping;
- notifications outside the game;
- decision 9's exercises;
- any new table.

**Architecture:**
- A **circle** is the people who have the same master's lesson open in the same language. On screen it is "In this lesson"; "circle" is only the name in the code.
- **`shared`** (stays pure): `circle.rs` (new), with the limits, the members and the steps a request can name; new messages in `protocol.rs`, **additive only** (ADR 020).
- **`server`:**
  - `circle.rs` (new): one Tokio task per open circle, opened by the first member and gone with the last, and the registry that finds it by language and master;
  - `ws.rs`: one more branch in the connection's loop, for what the circle sends;
  - `room.rs`: each member may carry "at this master", which the room only relays;
  - `chat.rs` and `safety.rs`: a circle is one more place where a line can be written and reported.
- **`client`:** `study/circle.rs` (new, driven by server messages), `ui/ide/circle.rs` (new, the panel in the lesson), additions to the scene, the player card, the master dialogue and the catalog.
- **The circle is not a room.** Nobody moves on the map, and the player stays in the island's room. This is why two people can study together from different plazas.

```
lesson opens ──> JoinCircle ──> circle (pt, threads) ──> members, chat, help
                    │
                    └────────> room: "at Threads" ──> mark over the character, card
```

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md` sections 6.1, 8.1, 8.2, 8.3, 8.5, 9 and 10. ADRs 010, 020, 025, 027, 030, 037, 039, 040.

## New decisions

Each takes the next free ADR number at merge time. Task 1 writes both.

| ADR | Decision |
|---|---|
| Lesson circles | Decisions 3, 5, 6 and 7; why a circle is its own task and not a room; what a member shows to the others |
| Who sees what you study | Questions 1 and 2, decisions 4 and 8; in memory only; what a mute and a block hide |

**Settled here, so no task reopens it:**

- **Seen only when the client says so.** `JoinCircle` is the only source of "at this master". An older client never sends it, so it is never shown without its player knowing.
- **Who may join:** whoever may study that master, by the rules `study::start` already applies to the island (open, and for a guest one of the first islands).
- **A member shows** name, look, the chapter they are in, and whether they asked for help. Never progress, answers or mistakes.
- **Mute and block:** a member you do not hear is left out of your list, your counts, the marks you see and your chat. A block does it both ways, as in ADR 027. Nothing on screen says that someone was left out.
- **No history:** you read what is written from the moment you join.
- **Ask for help:** one tap, with the master, the chapter and the step (reading, trap, incident or question number) filled in by the server. One open request per person; a new one after 2 minutes. It ends when the player taps "Got it", moves on to another step or leaves.
- **Leaving:** closing the lesson, starting a review or a boss fight, turning question 1's switch on, or losing the connection. The client joins again when it is back, with the chapter it restarts.

## Global Constraints

- **Starts after** the approval. Only Task 11 needs M5 (its Tasks 6 and 7). The client tasks need M4.6's Tasks 6 and 11 to 13. Tasks 1 to 7 need neither.
- **Carried over from M0–M4.5:** the `shared` purity rule; English in the repository, PT only in `pt` Fluent files and `docs/legal/*.pt.md`; teaching comments `// Book ch. N (topic): ...`; every visible text is a Fluent key, in both languages; no AI attribution in titles, bodies or comments, and the commit trailer of the model that wrote it.
- **The lesson comes first.** Nothing here covers the code, steals the keyboard focus or delays an answer. If the circle fails, the lesson goes on without it.
- **The quiz never leaks.** No circle message carries a question, an option, a pick or a result.
- **Chat rules are the same code,** not a copy: `ChatText`, word filter, waiting rule, and one rate limit shared with the room chat. If M9's Task 5 is merged, `sanctions::MAY_WRITE_SQL` applies here too; if not, M9 adds it.
- **Rooms and circles never wait** for the database or for each other (ADR 010). A circle's channel to each member holds 32 messages; a full one removes the member from the circle, not from the game.
- **Logs carry counts only:** circles open, members, lines, requests. Never a name, an id, a master next to a person, or a text.
- **Budget: US$ 0 added.** No new service, no new crate, no migration.
- **Size ceiling (ADR 037):** the release `.wasm` stays at most **1,048,576 B gzip**. Every client PR states the number and the change since `main`; a jump over 30 KB is explained.
- **Files another Dev may have open:**

  | File | M7 tasks |
  |---|---|
  | `crates/shared/src/protocol.rs` | 3 |
  | `crates/server/src/ws.rs` | 4 to 8, 11 |
  | `crates/server/src/{room,rooms}.rs` | 5, 8 |
  | `crates/server/src/{chat,safety}.rs` | 6 |
  | `crates/client/src/{app,scene}.rs`, `locales/*/main.ftl` | 8 to 11 |
  | `docs/legal/` | 12 |

  No task touches `main.rs` or adds a migration. Small PRs, rebased on the day they merge; new enum variants go at the end; Fluent keys in their own `# Studying together` section. All the messages are in Task 3, so `protocol.rs` is open only once.
- **Done means all of these pass:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (and the client for `wasm32-unknown-unknown`), `cargo test --workspace` with `DATABASE_URL`, `trunk build --release`, `ci`, and QA's approval. **Visual tasks** also need the Designer's approval on the same SHA, with screenshots at 1000×800, 360×800 and 390×844, in PT and EN, Light and Night.

## Review Focus

1. **Unseen means unseen:** with the switch on, no frame to anyone says which master the player is at, friends included.
2. **A block hides both ways,** in the list, the counts, the marks, the chat and the requests, and nothing reveals it.
3. **No quiz content** in any circle frame.
4. **Reporting works across rooms:** a line from someone in another plaza can be reported, with the right context and nothing from another place.
5. **The lesson is untouched:** its tests pass unchanged, and it can be finished with the circle down.
6. **Help is not spam:** no way to notify more people, or more often, than the limits say.

---

## Slice 0: Decisions and reference

### Task 1: The two ADRs (docs)

**Not visual:** QA only. Starts after the owner answers questions 1 and 2.

**Files:** create the two ADRs in `docs/adr/`; modify `docs/adr/README.md`; change the spec's 8.5 (and 8.3 for decision 4) where an answer changes it, marked `[owner]` with the date.

- [ ] Write them with the answers given, not the recommendations, where they differ, and update this plan where an answer changes a task.
- [ ] **Commit.** `docs(adr): lesson circles and who sees what you study`

**Done when:** each answer above is in an ADR and `ci` is green.

### Task 2: Reference (Designer)

**Visual:** approved by the owner, or by the Tech Lead under a delegation in force. Starts after the approval and M4.6's Task 1. In parallel with Tasks 1 and 3 to 7.

**Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m7-study-together/`, desktop 1000×800 and phone 360×800, Light and Night.

- [ ] In the lesson: "In this lesson" closed (a count and an unread mark) and open (people, chapter, chat), with 0, 1 and 20 people, beside the code on desktop and as a sheet on the phone.
- [ ] The switch "Study on my own", on and off, with one line that says what it does.
- [ ] Asking for help: the button, waiting, "Got it", and how the others see it. Nobody around: what the player reads then.
- [ ] The chat for a guest and for a new account: they read, cannot write, and see why.
- [ ] On the island: the small mark over someone who is studying, and how many are at each master. The mark must not be confused with the masters' own "!" and "?".
- [ ] In the player card and the friends list: "studying Threads", with "Open this lesson"; the same when that lesson is still locked for you.
- [ ] The line that asks someone in the room to go help.
- [ ] A key table with every new text in PT and EN.

**Done when:** the reference is approved and covers every state above.

---

## Slice (a): The server

### Task 3: Rules and messages (shared)

**Not visual:** QA only. Starts after the approval, in parallel with Tasks 1 and 2. **Conflict risk:** `protocol.rs`.

**Files:** create `crates/shared/src/circle.rs`; modify `crates/shared/src/{lib,protocol}.rs`.

- [ ] Constants: `CIRCLE_CAP` 20, `HELP_EVERY_SECS` 120, `HELP_LINE_EVERY_SECS` 600.
- [ ] `StudyStep`: reading, trap, incident, question with its number. No ids of questions or slots.
- [ ] From the client: `JoinCircle { master, chapter }` (the chapter may be missing, for someone who only came to help), `LeaveCircle`, `SayInCircle { text }`, `AskForHelp`, `HelpDone`.
- [ ] From the server: `Circle { master, n, members }`, `CircleJoined`, `CircleLeft`, `CircleMoved { id, chapter }`, `CircleSaid`, `CircleHelp { id, step }` (`step` missing when it is over), `CircleRefused { reason }`, `Studying { id, master }`, `StudyCounts { counts }`, `HelpWanted { id, master, chapter }`.
- [ ] `PlayerView` gains `studying`, optional and left out of the JSON when empty, as `seat` was.
- [ ] Refusals end with `#[serde(other)] Unknown`.
- [ ] Tests: each message round-trips; a client without M7 skips the new ones and still reads `Welcome`; no message has a field for a question, a pick or a result.

**Rust Book:** ch. 6 (enums, `Option`), ch. 10 (`serde`'s traits).

**Done when:** the tests pass and `PROTOCOL_VERSION` is unchanged.

### Task 4: The circle (server)

**Not visual:** QA only. Starts after Task 3. **Conflict risk:** `ws.rs`.

**Files:** create `crates/server/src/circle.rs`, `crates/server/tests/{circle,circle_logs}.rs`; modify `lib.rs`, `ws.rs`.

- [ ] The registry, by language and master, opens a circle with the first member and forgets it with the last. The 21st person opens "2", as plazas do.
- [ ] Joining checks the same island rule as `study::start`, through one shared function.
- [ ] The language is the plaza's. Going through a door or sailing keeps the circle; changing to a plaza of the other language leaves it.
- [ ] Every way out of "Settled here" removes the member, also when the connection's task ends without a goodbye.
- [ ] A new mute or block takes effect at once, through the `Watchers` that already reload the connection's list.
- [ ] Tests with real sockets: two plazas, one circle; PT and EN apart; two chapters; a locked island; a guest inside and outside the first islands; 21 people; mute one way and block both ways; a slow socket; a device taking over; 50 joins and leaves at once leave no circle behind.

**Rust Book:** ch. 16 (channels, shared state), ch. 17 (tasks, `select!`), ch. 15 (`Drop`).

**Done when:** every test above passes, and the lesson tests pass unchanged.

### Task 5: Who is at which master (server)

**Not visual:** QA only. Starts after Task 4. **Conflict risk:** `ws.rs`, `room.rs`, `rooms.rs`.

**Files:** modify `crates/server/src/{circle,room,rooms,ws}.rs`, `tests/circle.rs`.

- [ ] Joining a circle tells the player's room, which relays `Studying` and adds it to the `Welcome` of whoever arrives. It goes along through doors and boats.
- [ ] The room hides it from whoever does not hear the player, as it does with gestures. In a `Welcome` too.
- [ ] `StudyCounts` for the island the player is on, counted without the people they do not hear. Sent on arrival, then at most once every 10 seconds and only if it changed.
- [ ] Tests: the mark comes and goes; a door in the middle of a lesson; a mute and a block; the counts; and an M4.5 client in the same room.

**Rust Book:** ch. 13 (iterators and closures), ch. 8 (maps).

**Done when:** a player who arrives on the island knows who is at which master.

### Task 6: The lesson chat (server)

**Not visual:** QA only. Starts after Task 4; in parallel with Task 5 if one Dev has `ws.rs` at a time. **Conflict risk:** `ws.rs`, `chat.rs`, `safety.rs`.

**Files:** modify `crates/server/src/{chat,circle,safety,ws}.rs`, `tests/{circle,circle_logs}.rs`.

- [ ] A line is checked and stored exactly like a room line, then the circle relays it. The `room` column holds `lesson:<master>:<lang>:<n>`; it is text, so there is no migration. The hourly purge and the export already cover it.
- [ ] Mute, block and report find the player in the circle when they are not in the room. A report of a circle line copies earlier lines of that circle only.
- [ ] Tests: guest, new account, filter, the shared rate limit, a muted sender, a report across two plazas with the right 20 lines, a forged line id from another circle, the export and the deletion of an account.

**Rust Book:** ch. 9 (errors), ch. 10 (one shape for two places).

**Done when:** two accounts in different plazas talk in a lesson, and a line can be reported.

### Task 7: Asking for help (server)

**Not visual:** QA only. Starts after Task 4. **Conflict risk:** `ws.rs`.

**Files:** modify `crates/server/src/{circle,study,ws}.rs`, `tests/circle.rs`.

- [ ] The step comes from the connection's own study session, not from the client. Someone with no chapter open cannot ask.
- [ ] The request reaches the circle and stays on the member, so whoever joins later sees it. It ends as "Settled here" says.
- [ ] The answer to the asker says how many people were told, without counting who does not hear them.
- [ ] Tests: each step; twice in a row; the next step ends it; a guest; a block; no question text in any frame.

**Rust Book:** ch. 6 (`match`), ch. 17 (time).

**Done when:** a request shows, is seen by a late arrival, and ends in each way.

### Task 8: Help from the room (server, client)

**Visual:** QA and Designer. Starts after Tasks 2, 5, 7 and 9. **Only if question 2 is a yes.** **Conflict risk:** `room.rs`, `ws.rs`, `app.rs`, `main.ftl`.

**Files:** modify `crates/server/src/{room,ws}.rs`, `tests/circle.rs`, `crates/client/src/ui/notices.rs`, both `main.ftl`.

- [ ] The room relays the request; each connection decides whether its player reads it: an account, that master finished, not busy studying or fighting, none in the last 10 minutes, and able to hear the asker.
- [ ] "Go help" opens that master's lesson and joins the circle. It moves nobody on the map.
- [ ] Tests: each condition, one at a time.

**Rust Book:** ch. 13 (closures as filters).

**Done when:** a player who finished the master, in the same room, gets the line and reaches the asker with one tap.

---

## Slice (b): What players see

### Task 9: "In this lesson" (client)

**Visual:** QA and Designer. Starts after Tasks 2, 6 and 7 and M4.6's Tasks 6 and 13. **Conflict risk:** `app.rs`, `main.ftl`.

**Files:** create `crates/client/src/study/circle.rs`, `ui/ide/circle.rs`; modify `ui/ide/mod.rs`, `ui/{chat,message_menu,report}.rs`, `storage.rs`, `app.rs`, both `main.ftl`.

- [ ] `study/circle.rs`: plain Rust driven by server messages, tested on the host.
- [ ] The panel: people, chapter, chat with the message menu (mute, block, report), the help button and the switch. Closed when a lesson starts; the choice to open it is kept for the session.
- [ ] The switch is read before the first `JoinCircle`, so nobody is shown for an instant.
- [ ] A new line or request shows a mark. It never opens the panel, moves the code or takes the focus. No sound.
- [ ] While the chat field has the focus, the editor's keys do nothing; Esc gives the focus back to the lesson.
- [ ] Screen readers hear a request once, and new lines only with the panel open.
- [ ] A reconnection joins again without repeating lines.

**Rust Book:** ch. 6 (one enum per state), ch. 13 (closures).

**Done when:** two browsers in different plazas talk and ask for help inside a lesson, on desktop and phone, and the lesson is finished as before.

### Task 10: On the map, in the card and in the catalog (client)

**Visual:** QA and Designer. Starts after Tasks 2, 5 and 9 and M4.6's Tasks 11 and 12. **Conflict risk:** `scene.rs`, `main.ftl`.

**Files:** modify `crates/client/src/{scene,masters,world}.rs`, `ui/{player_card,dialogue}.rs`, both `main.ftl`.

- [ ] The mark over a character who is studying, and the count at each master of the island, drawn on the canvas with a text for screen readers.
- [ ] The player card says the master's name and has "Open this lesson". A locked one says what is missing, with the words the catalog already uses.
- [ ] The master's dialogue says how many people are studying there now, before the chapter list. At zero it says nothing.
- [ ] The frame time with 50 players and marks stays within the limit the scene already keeps; the PR states it.

**Rust Book:** ch. 8 (maps), ch. 18 (patterns).

**Done when:** from the island, a player sees who is at a master and reaches the same lesson in two taps.

### Task 11: What friends are studying (server, client)

**Visual:** QA and Designer. Starts after Tasks 5 and 9 and M5's Tasks 6 and 7. **Conflict risk:** `ws.rs`, `main.ftl`.

**Files:** modify `crates/shared/src/friends.rs`, `crates/server/src/{rooms,ws}.rs`, `crates/client/src/ui/friends.rs`, both `main.ftl`.

- [ ] A friend's place gains the master, optional, merged with the other friend news at M5's pace (at most one message a second).
- [ ] The list shows it, with "Open this lesson" when both play in the same language.
- [ ] Tests: the switch on; a friendship that ends; a block; someone who is not a friend gets nothing.

**Rust Book:** ch. 10 (`serde`, an added field).

**Done when:** a friend in another plaza is found and joined from the list.

---

## Slice (c): Policy and staging

### Task 12: One clarifying sentence in the policy (docs)

**Not visual:** QA only. Starts after the owner answers questions 1 and 2. **It changes `docs/legal/`, so the owner merges it. Nothing depends on it:** it describes no new stored data.

**Files:** modify `docs/legal/privacy.{en,pt}.md`.

- [ ] Chat includes the chat inside lessons, with the same 30 days and the same reports.
- [ ] Other players can see which lesson you have open, unless you choose to study on your own; we do not save it.

**Done when:** the owner merged it.

### Task 13: M7 on staging and the full checklist (docs)

**Visual:** the Designer walks the screens once more. Starts after Tasks 1 to 11. If Task 12 still waits for the owner, the report says so.

**Files:** create `docs/manual-tests/m7-study-together.md`; update the roadmap, `README.md` and `CHANGELOG.md`.

**Checklist, on `staging.lambdaria.dev`, with test accounts and a guest, desktop and phone:**
- [ ] On an island, one sees the other at a master, opens the card and reaches the same lesson.
- [ ] Two people in different plazas of the same language share a lesson; one in PT and one in EN do not.
- [ ] Two chapters of the same master: each reads their own, and the list shows both.
- [ ] A request for help from a trap, an incident and a question: the others see the right step and no question text.
- [ ] Someone who finished the master gets the line in the plaza and goes to help; the second line within 10 minutes does not come.
- [ ] A guest and a new account read and ask for help, and see why they cannot write.
- [ ] "Study on my own": no mark, no count, nothing in a friend's list, also after a reload.
- [ ] A mute and a block, set before and during a lesson: list, counts, marks, chat, requests.
- [ ] A report of a line by someone in another plaza arrives with the right context.
- [ ] A lost network in the middle of a chapter: the chapter restarts as today, and the person is back in the lesson.
- [ ] A whole chapter by keyboard, with the panel open and closed.
- [ ] Reviews and boss fights show nothing and ask nothing.
- [ ] A friend's lesson is reached from the friends list.
- [ ] Server logs of the session: counts only.
- [ ] What M3 and M5 promised still works: a chapter, a review, an invite, a direct message.
- [ ] **Commit.** `docs: M7 staging check`

**Done when:** QA and the Designer signed the list and the Tech Lead sent the owner the summary.

---

## Order and parallel work

- **Start together:** 1, 2 and 3; 12 at any time.
- **Server line:** 3 → 4 → 5, 6 and 7. The three touch `ws.rs`, so they merge one at a time.
- **Client line:** 9 (after 2, 6 and 7) → 10, 8 and 11.
- **Last:** 13.
- **Before M5 is ready:** everything except 11 and 13. If M5 is late, Task 13 runs without the friends lines and they are checked with Task 11.
- **Safe while the other Dev has `protocol.rs` or `ws.rs` open:** 1, 2, 10 and 12.
- **With M6 (duel) and M8 (group battle):** all three add a task with a bounded channel per member and one more branch in the connection's loop. Whoever comes later copies the shape already on `main`; nothing else is shared, and none waits for another.
- **With M9 (moderation):** its chat mute and its list of places a report can come from must know the lesson chat. Whichever merges second adds the missing line.

## Choices made where the spec is silent

Each is the simplest and easiest to undo; the owner may change any.

1. **No invite to a lesson.** M5's "come to where I am" and the card's "Open this lesson" are enough.
2. **The character stays where it is** and does not sit down by itself.
3. **The study room on the plaza does not change.** It stays a quiet place to sit and talk.
4. **A lesson line makes no speech bubble** over the character on the map: only the people in the lesson read it.
5. **No "who helped" record.** Thanks go in the chat.
