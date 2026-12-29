# M8 · Group Battle Implementation Plan

> **Status:** approved by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review. The answers to the ten questions below are the recommendations. Written on 2026-12-22 against `main` at ddf3a22.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev 2 and Designer bots; the QA bot validates code, and the Designer bot reviews every PR that changes anything visible (spec section 15).

## Open questions for the owner

The spec (6.5, 6.6 and 8.6) fixes the frame: 2 to 4 players, one shared health, each boss attack targets one player, the others can spend a help to remove a wrong option, the boss's health grows with the group, and nobody is stuck for lack of a group. It leaves the points below open. The tasks are written for the recommendations; "approved" with no comment means all of them.

1. **How does a group form?** **Recommendation:** inside the boss's arena. The fight's first screen keeps "Start" (alone) and gains "Fight with others". That opens a group; everyone in the same arena sees a sign with the leader's name and "1 of 4", and can join. The leader starts with 2 or more. Fighting alone stays exactly as today, with no extra click.
2. **How much stronger does the boss get?** **Recommendation:** 3 more questions per extra player, drawn from the island's masters that everyone in the group has already finished. No repeated question and no new content. For the usual boss:

   | Players | Boss life | Coffees | Mistakes the group can make and still win |
   |---|---|---|---|
   | 1 (today) | 12 | 2 | 7 |
   | 2 | 15 | 2 | 7 |
   | 3 | 18 | 3 | 9 |
   | 4 | 21 | 4 | 11 |

   Health stays 100 and a mistake still costs 25. The last column assumes no coffee is wasted. The staging check measures how long a fight takes, and the numbers are constants that are easy to change.
3. **How many helps?** **Recommendation:** 2 per player per fight, for others only, at most one per player in each turn. They work in both phases, except on "click the line" questions, which have no options. A help never leaves fewer than 2 options, so it never gives the answer away.
4. **Who drinks the coffee?** **Recommendation:** each player carries one coffee and drinks it when they want, for the shared health. Nobody can waste someone else's.
5. **What if a player goes quiet?** **Recommendation:** each turn has 2 minutes. When the time ends, the turn passes to the next player with no damage, and the question comes back later. A player who misses two of their own turns in a row leaves the group. The solo fight still has no clock.
6. **Who gets the victory?** **Recommendation:** everyone who is still there at the end and answered at least one item right. It counts like a solo victory and opens the next island. Without that rule, a player could win by watching.
7. **Can guests join?** **Recommendation:** yes, on the bosses they can already fight alone (the first island of each track and of the core), mixed with accounts. They cannot chat, as today.
8. **What if someone leaves or loses the connection?** **Recommendation:** the fight goes on, and up to 3 extra questions not asked yet go away with them. They cannot return to that fight; they lose only that fight. Returning would need the server to hold a place in the arena, which ADR 040 does not do. It can come later if it hurts on phones.
9. **Should the plaza hear about a new group?** Few players online means an empty arena. **Recommendation:** yes, one line in the chat box of the same plaza copy ("Ana is forming a group against …, at …"), only from accounts allowed to chat, at most once every 10 minutes per account. Task 10; it can be cut.
10. **The group exercises listed in the core curriculum plan** (architecture kata, risk storming, and others in `core-curriculum-gaps.md`). **Recommendation:** not in M8. They need new content and their own rules. First we see whether people play in groups.

---

**Goal:** 2 to 4 players in an arena form a group and beat a boss together, on staging, in PT and EN, on desktop and phone. They share one health, take turns, and spend helps to remove wrong options for each other. Whoever took part gets the victory. The server judges everything, no answer leaves it before its turn is answered, and the solo fight does not change.

**Already on `main`, not redone here:**
- the solo rules, `crates/shared/src/battle.rs`, pure and blind to answers, made to be reused by M8 (ADR 033);
- the judge of the solo fight, `crates/server/src/boss.rs`, and its messages in `ws.rs`;
- the arenas: one room per island in each plaza copy, with the door rule and the floor mark (ADR 040);
- saving a victory (`progress::save_victory`, the guests' signed receipts, `IslandOpened`);
- bosses in every track that has content: 47 in total (core 14, Kotlin 8, Rust 8, Python 7, Java 4, Go 3, JS/TS 3). Spec 8.6's "at least one per new track" is already met, so M8 needs no new boss.

**Out of scope:**
- matchmaking and groups across arenas or plaza copies (friends meet through M5's invites, if they are merged);
- spectators watching the fight; others in the arena only see the sign say "fighting";
- rewards, rankings or statistics for group play; build-mode results never count here (ADR 045);
- voice, and a private group chat: players use the room chat;
- kicking a player during the fight; the leader can remove someone only before it starts;
- the bonus fight of build mode, and question 10's exercises;
- any new stored data.

**Architecture:**
- **`shared`** (stays pure):
  - `battle.rs`: `Battle` learns three things the solo fight never uses: a start with another number of coffees, passing a turn, and dropping items never asked;
  - `group.rs` (new): `GroupBattle`, which wraps `Battle` with the members, whose turn it is, helps and coffees per member, and who earned the victory;
  - `protocol.rs` and `study.rs`: new messages. **Protocol v2, additive only** (ADR 020).
- **`server`:**
  - `boss.rs`: the parts of `Fight` that build and judge items serve both fights; the group fight adds the extra questions and the removed options;
  - `group.rs` (new): one Tokio task per group, from the first sign to the end of the fight, and the registry that finds it by id;
  - `room.rs` and `rooms.rs`: the arena room keeps and shows the signs. It never judges a fight and never waits for a group;
  - `ws.rs`: the connection joins with its own progress, forwards messages, and saves its own victory with the code the solo fight uses.
- **`client`:** `study/group.rs` (new, the state driven by the server's messages), `ui/group.rs` (new, sign and lobby), additions to `ui/battle.rs`, `arena.rs` and `scene.rs`.
- **No migration, no new route, no new crate.** A group lives in memory and ends with a deploy, like the solo fight.

```
connection A ─┐  join, answer, help, coffee, ready   ┌─ sign ─> arena room ─> everyone there
connection B ─┼──────────────> group task ───────────┤
connection C ─┘ <───── frames, "you won" ────────────┘
      └─ saves its own victory in the database (the group task never touches it)
```

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md` sections 6.5, 6.6, 7.3, 8.6, 9 and 13. ADRs 010, 020, 027, 030, 033, 035, 037, 039, 040, 045.

**Visual references:** the boss battle screen of M4.6 is the base: its stage (Task 16A) and its screen (Task 16B), with the duel camera the owner chose on 2026-12-22 (`~/OpenBot/Shared/lambdaria-design/briefs/ui-refresh/batalha-duelo/`, `LEIA.md` and `ref-grupo-desktop.png`). Task 2 draws what is new in `~/OpenBot/Shared/lambdaria-design/briefs/m8-group-battle/`; its fight screens (`d-turn-*`, `d-won*`, `d-defeat*`) are being redrawn for that camera (board row 815).

## New decisions

Each takes the next free ADR number at merge time (the M9 plan reserves 046 to 050; M5 and M4.6 also add some). Task 1 writes both.

| ADR | Decision |
|---|---|
| Group battle rules | The answers to questions 2 to 8. Turns go round the members in the order they joined, from a random start, skipping who left. A phase 1 item offers the techniques of the player whose turn it is; a phase 2 item uses the variant of that player's track (ADR 035). Adds to ADR 033, whose solo rules stay. |
| A group is its own task | The group task owns the fight; the room only shows its sign; each connection saves its own victory. This keeps ADR 010 (rooms never wait, never touch the database) and keeps a slow player from stopping the arena. A group is known by a random id, valid only while it lives. |

Technical choices settled here, so no task has to reopen them:

- **Every answer and help names its turn number.** The clock may pass the turn while an answer is on its way; without the number, the late answer would be judged against another question.
- **Removed options keep their place** and are listed apart (`removed`). Indexes never move under a player's finger, and picking a removed one is `InvalidPick`, which costs nothing.
- **After each result the group waits** until everyone still there pressed "Continue", or 30 seconds. Then the next turn and its clock start. The `why` is the lesson, so nobody is rushed past it.
- **A passed turn shows no answer.** The item goes back to the end of its queue, as after a mistake.
- **When only one player is left, the clock stops** and they finish as in a solo fight, with what is left of the boss.
- **Leaving never wins a fight.** Dropping extra questions never removes the last item.
- **Mutes and blocks count the same here.** Neither side sees the other's sign, and a join is refused if anyone in the group hides the player or is hidden by them. The refusal is the same "not available" as for a group that just closed, so it does not tell who did what (ADR 027). A block made during a fight does not end it; either player can leave.

## Global Constraints

- **Starts after** the approval and after M9's server tasks that change `ws.rs`, on Dev 2. Tasks 1 to 3 touch no shared file and can start before. Tasks 8 to 10 need M4.6's Task 16B merged. Nothing needs M5.
- **Carried over from M0–M4.5:** the `shared` purity rule; English in the repository, PT only in `pt` Fluent files and `docs/legal/*.pt.md`; teaching comments `// Book ch. N (topic): ...`; every visible text is a Fluent key, in both languages; no AI attribution in titles, bodies or comments, and the commit trailer of the model that wrote it.
- **No answer leaves early.** The right technique or option is sent only in the result of its own turn. No message, log or error carries it before, and "how many options can still be removed" is computed without telling which.
- **The server decides** who is in the group, whose turn it is, the clock, the helps and the victory.
- **Test layout.** Integration tests are modules of two binaries: `crates/server/tests/it/` and, for tests that read the logs, `crates/server/tests/logs/`. A new test file goes in one of these folders and gets a `mod` line in its `main.rs`; a `.rs` file placed directly in `tests/` would become a separate binary.
- **Logs carry counts only:** groups opened, started, won, lost, players per group, turns passed. Never a name, a player id, an account id or a pick.
- **Bounded:** one group per connection; 4 players per group; 8 open signs per arena; every group message counts in the study rate limit; each member's channel holds 32 messages, and a full one takes that player out of the group without closing their connection.
- **Budget: US$ 0 added.** No new service.
- **Size ceiling (ADR 037):** the release `.wasm` stays at most **1,048,576 B gzip**. Every client PR states the number and the change since `main`; a jump over 30 KB is explained.
- **Files another Dev may have open** (M5, M6 and M7 on Dev; M9 on Dev 2 before this):

  | File | M8 tasks |
  |---|---|
  | `crates/shared/src/protocol.rs` | 4, 10 |
  | `crates/server/src/ws.rs` | 6, 7, 10 |
  | `crates/server/src/{room,rooms}.rs` | 6, 10 |
  | `crates/client/src/{app,scene}.rs`, `locales/*/main.ftl` | 8, 9, 10 |
  | `docs/legal/` | 11 |
  | `crates/server/migrations/`, `main.rs` | none |

  Small PRs, rebased on the day they merge; new enum variants go at the end; Fluent keys in their own `# Group battle` section. When both Devs need `protocol.rs` in the same week, the Tech Lead decides who goes first.
- **Done means all of these pass:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (and the client for `wasm32-unknown-unknown`), `cargo test --workspace` with `DATABASE_URL`, `trunk build --release`, `ci`, and QA's approval. **Visual tasks** also need the Designer's approval on the same SHA, with screenshots at 1000×800, 360×800 and 390×844, in PT and EN, Light and Night.

## Review Focus

1. **No leak.** With four sockets open, no frame before the result shows the answer, to the player or to the others.
2. **The solo fight is untouched.** Every test of `battle.rs`, `boss.rs` and `tests/it/boss.rs` passes unchanged.
3. **No stuck group.** Whatever a player does (closes the tab, sails away, opens a lesson, signs in elsewhere, stays silent), the others go on within one turn's clock.
4. **Late and doubled messages** (an answer after the clock, two helps at once, "Continue" twice) change nothing they should not.
5. **Everyone's victory is their own.** One member's database error does not take the victory from the others.
6. **A group cannot be used to reach someone** who muted or blocked you, nor to learn that they did.

---

## Slice 0: Decisions and reference

### Task 1: The two ADRs (docs)

**Not visual:** QA only. Starts after the approval.

**Files:** create the two ADRs of the table in `docs/adr/`; modify `docs/adr/README.md`; add a dated note to ADR 033 pointing to them; add one pointer in the spec's 8.6 to this plan and the answers.

- [ ] Write them with the answers given, not the recommendations, where they differ, and update this plan where an answer changes a task.
- [ ] **Commit.** `docs(adr): group battle rules and the group task`

**Done when:** each answer above is in an ADR and `ci` is green.

### Task 2: Group battle reference (Designer)

**Visual:** approved by the owner, or by the Tech Lead under a delegation in force. Starts after the approval and after M4.6's Task 1 (the final style reference). In parallel with Tasks 1 and 3 to 7.

**Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m8-group-battle/`, desktop 1000×800 and phone 360×800, Light and Night.

- [ ] The rules screen with "Start" and "Fight with others".
- [ ] The sign in the arena: open, full, fighting; several at once; how to tap it on a phone.
- [ ] The lobby: members, free places, start (leader), leave, remove (leader), and the wait for a second player.
- [ ] The battle, with the duel camera: the boss up on the right; up to four players on the near platform, from behind, each with a name tag; "VEZ" on the one whose turn it is, who is also the target of the blow; ✓ on who already earned the victory; one plate, "Vida do grupo". Also the helps and coffee each one has left, and the clock. "Your turn" must be impossible to miss, without colour alone.
- [ ] Every other state of the fight (a result, a passed turn, someone leaving, only one left, the endings) on the same stage, on a computer and on a phone, where the tags are smaller and there is no balloon.
- [ ] Someone else's turn: the same question, not clickable, with "Help" and how many are left. A removed option.
- [ ] The result for everyone: who answered, what they picked, the right one, the why, "Continue" and who is still reading.
- [ ] Passed turn, a player leaving, an away player removed, only one left.
- [ ] Victory, victory that does not count for you (with the reason), defeat, "Again with the same group".
- [ ] One line for each refusal, the plaza line of question 9, and a key table with every new text in PT and EN.

**Done when:** the reference is approved with the duel camera, the brief lists every state above, and no screen of the fight keeps the old top.

---

## Slice (a): The rules (shared)

### Task 3: The group machine (shared)

**Not visual:** QA only. Starts after the approval, in parallel with Tasks 1 and 2.

**Files:** modify `crates/shared/src/battle.rs` and `lib.rs`; create `crates/shared/src/group.rs`.

- [ ] `Battle`: `with_coffees(attacks, phase2, coffees)`, with `new` calling it; `pass()`, which moves the current item to the end of its queue with no damage; `drop_phase2(index)`, which removes a waiting item, lowers `total`, and refuses the last item of the fight; `drop_coffee()`, for a player who leaves with theirs.
- [ ] `group.rs`, pure: constants `MIN_PLAYERS` 2, `MAX_PLAYERS` 4, `EXTRA_PER_PLAYER` 3, `HELPS` 2, `PASSES_BEFORE_OUT` 2, `TURN_SECS` 120, `RESULT_SECS` 30, `coffees(players)`.
- [ ] `GroupBattle`: members by seat (`usize`), current seat and turn number, helps, own coffee, passes in a row, right answers. Methods `answer`, `pass`, `help`, `coffee`, `leave`, each returning what happened or a typed refusal. `help` receives how many options are left, because the machine never sees the options.
- [ ] Coffees: one per player, so 2 to 4 in all. A player who leaves takes theirs, if not drunk yet.
- [ ] Tests: turns go round and skip who left; a requeued item goes to whoever is next; the table of question 2, by playing it; a help refused for oneself, twice in a turn, with none left, and with 2 options left; two passes in a row take a player out, and an answer in between resets the count; leaving drops at most 3 unasked extras and never ends the fight; the victory list; a loop of random actions always ends or stays consistent (health within 0 to 100, life never above total).

**Rust Book:** ch. 5 (methods), ch. 6 (enums with data), ch. 8 (`VecDeque`), ch. 9 (typed refusals), ch. 11 (tests).

**Done when:** the solo tests pass unchanged and the new ones cover each rule.

### Task 4: The messages (protocol)

**Not visual:** QA only. Starts after Task 3. **Conflict risk:** `protocol.rs`.

**Files:** modify `crates/shared/src/{protocol,study}.rs`.

- [ ] From the client: `OpenGroup { boss }`, `JoinGroup { group }`, `RemoveFromGroup { player }`, `StartGroup`, `GroupAnswer { turn, pick }`, `GroupHelp { turn }`, `GroupCoffee`, `GroupReady { turn }`, `LeaveGroup`.
- [ ] From the server:
  - `GroupSigns { signs }` when entering an arena, `GroupSign { sign }` on a change and `GroupSignGone { group }`. A sign has the group's id, the leader's `PlayerId`, the boss, the number of players and `open`;
  - `GroupState { group, boss, leader, you, members, state }` after every change of members, helps or coffees. `state` is the battle's, during a fight only: a player who leaves changes the coffees and the boss's life for everyone. A member has the `PlayerId`, name, look, helps, coffee and whether the victory already counts;
  - `GroupTurn { turn, target, seconds, view, n, of, phase, can_help }`, `GroupHelped { turn, by, removed, can_help }`, `GroupResult { turn, by, pick, right, reveal, why, state }`, `GroupPassed { turn, by }`, `GroupCoffeeDrunk { by, state }`, `GroupWaiting { turn, ready }`;
  - `GroupOver { won, counted, state, receipt }` and `GroupRefused { reason, line }`.
- [ ] `BossStarted` is reused for the boss's lines. `GroupRefusal`: `Locked { missing }`, `SignInToPlay`, `AssessmentUnavailable`, `NotInArena`, `NotAvailable`, `Removed` (the leader took the player out: sent when it happens and again if they try to join that same group; a group that is full or already fighting is `NotAvailable`), `TooManyGroups`, `NeedTwo`, `NotLeader`, `NotYourTurn`, `CannotHelp`, `NoCoffee`, `InvalidPick`, `NoGroup`, `SlowDown`, `ServerError`, `Away` (this player missed two of their own turns in a row and is out: sent to them only, when it happens; the others see `GroupPassed` and the new `GroupState`), and a last `#[serde(other)] Unknown`, so a later reason does not break this client. That needs an internally tagged enum (`#[serde(tag = "kind")]`), unlike `BossRefusal`.
- [ ] Tests: each message round-trips; a client without M8 skips every new one (ADR 020); no field of `GroupTurn` or `GroupHelped` can hold the right answer other than among the options.

**Rust Book:** ch. 6 (enums), ch. 10 (traits, `serde`).

**Done when:** the protocol tests pass and `PROTOCOL_VERSION` is unchanged.

---

## Slice (b): The server

### Task 5: Items for a group (server)

**Not visual:** QA only. Starts after Task 3; in parallel with Task 4.

**Files:** modify `crates/server/src/boss.rs` and `study.rs`.

- [ ] Split what builds an item, shows it and judges it out of `Fight`, so both fights call the same functions. Solo behaviour and frames stay identical.
- [ ] `GroupFight::start(outline, assessment, boss, players, lang, rng)`: the boss's items plus `EXTRA_PER_PLAYER` questions per extra player. They are drawn like a review's (`study::start_review`): required chapters only, one chapter at a time, from the masters the boss requires, never an id the boss already uses. Question ids are unique only inside a master, so two extras may share an id: they are two questions. Move that draw into one function both call.
- [ ] If a boss has fewer to draw from, the group gets what exists. Today the smallest reserve is 22 questions, before leaving out extra chapters, and a group of 4 needs 9.
- [ ] Each turn is built for its target: their techniques from the island in phase 1, their track's variant in phase 2, options shuffled again. All members share the room's language, since plaza copies are per language.
- [ ] `remove_wrong(turn)`: a random wrong option among those still shown, refused at 2 left or on a line question. A removed pick is `InvalidPick`.
- [ ] Tests with the fixtures: 15, 18 and 21 items for an 8 + 4 boss; no repeated id; different targets get their own techniques and variant; 1,000 seeded helps never remove the right one; fewer reserves than needed; masters that share question ids.

**Rust Book:** ch. 7 (modules), ch. 10 (borrowing across functions), ch. 13 (iterators).

**Done when:** `tests/it/boss.rs` passes unchanged and the new tests pass.

### Task 6: The group task, the sign and the lobby (server)

**Not visual:** QA only. Starts after Tasks 4 and 5. **Conflict risk:** `ws.rs`, `room.rs`, `rooms.rs`.

**Files:** create `crates/server/src/group.rs` and `crates/server/tests/it/group.rs`; modify `lib.rs`, `room.rs`, `rooms.rs`, `ws.rs`.

- [x] A registry inside `Rooms`: group id to the task's inbox. An entry is removed when its task ends, by any path.
- [x] `OpenGroup`: the connection must be in the arena of the boss's island. It reloads its progress and applies the same check as `StartBoss` (`boss_available`, the guest rule), then ends any chapter, review or solo fight, and starts the task.
- [x] `JoinGroup`: same arena room, same check with the joiner's own progress, then the group checks places, state and hides in both directions. The leader may remove a player before the start; that player gets `Removed`, and gets it again if they try to join the same group. A group that is full or already fighting refuses with `NotAvailable`.
- [x] The connection's `select!` loop gains one branch: messages from its group.
- [x] Leaving happens in one place, called when the player leaves the group, goes through a door, sails, starts a chapter, a review or a solo fight, or disconnects. The oldest member becomes the leader; an empty group ends.
- [x] The room keeps the signs, sends them after `Welcome` and on a change, and skips players who hide the leader or whom the leader hides, reading the hides it already has. A ninth open group is `TooManyGroups`.
- [x] Tests with real sockets: open, join, full, remove, leader leaves, tab closed, seat taken over (ADR 039), boss locked for the joiner, guest on a first island and elsewhere, another arena, mute and block in both directions with the same refusal, signs for someone who arrives later, registry empty at the end.

**Rust Book:** ch. 16 (channels), ch. 17 (`select!`, tasks), ch. 15 (`Drop`, so an entry never stays behind).

**Done when:** the lobby works end to end from tests and no path leaves a sign or a registry entry behind.

### Task 7: The fight (server)

**Not visual:** QA only. Starts after Task 6. **Conflict risk:** `ws.rs`.

**Files:** modify `crates/server/src/{group,ws}.rs`, `tests/it/group.rs`; create `src/group/fight.rs`, `tests/it/group_fight.rs`, `tests/support/group.rs`, `tests/logs/group_logs.rs`.

- [x] `StartGroup` by the leader with 2 or more: close the sign, send `BossStarted` and the first turn.
- [x] Turn clock and result wait with Tokio's timer in the group task; durations in `Settings`, so tests shorten them. No clock with one player left.
- [x] Answers, helps, coffees and "Continue" by turn number; anything late or out of place is refused and changes nothing.
- [x] The end: each member still there gets `counted`. A connection whose victory counts runs the code the solo victory uses today (save, `Progress`, `IslandOpened`, or the guest's receipt). A failed save is `ServerError` for that player only.
- [x] After the end the members stay in the lobby, so the leader can start again. The sign opens again too, if there is room.
- [x] Counts of the constraints section, with a log test like the existing `*_logs.rs`.
- [x] Tests with 2, 3 and 4 sockets: a full win, a full defeat, a pass, two passes (the player who is out gets `Away`, and no other member does), a late answer, two helps at the same moment, a slow member taken out while the others go on, one player left, a member with no right answer (`counted: false`, nothing stored), a second win that changes nothing, and a scan of every frame before each result for the right answer marked in any way. (The slow member is a test of the group's task, in `src/group/fight/tests.rs`: over a socket the system's buffers read for them.)

**Rust Book:** ch. 17 (timers, `select!`), ch. 9 (errors), ch. 11 (integration tests).

**Done when:** four test sockets finish a fight, the database has exactly the victories that count, and the logs carry counts only.

---

## Slice (c): What players see

### Task 8: Forming a group (client)

**Visual:** QA and Designer. Starts after Tasks 2 and 6 and M4.6's Task 16B. **Conflict risk:** `app.rs`, `scene.rs`, `main.ftl`.

**Files:** create `crates/client/src/study/group.rs` and `ui/group.rs`; modify `arena.rs`, `scene.rs`, `app.rs`, `ui/battle.rs`, both `main.ftl`.

- [x] `study/group.rs`: plain Rust driven only by server messages, tested on the host, like `study/battle.rs`.
- [x] "Fight with others" on the rules screen, only when the fight was opened from the arena. Choosing it ends the solo fight that was waiting.
- [x] The sign in the arena, by click, tap and keyboard, with a text equivalent; the lobby; one text per refusal.
- [x] Losing the connection closes the lobby with a clear line.

**Rust Book:** ch. 6 (one enum per screen), ch. 18 (patterns).

**Done when:** two browsers form, change and leave a group, on desktop and phone.

### Task 9: The group fight (client)

**Visual:** QA and Designer. Starts after Tasks 7 and 8, and after the redrawn fight screens of Task 2 (board row 815) are approved. **Conflict risk:** `app.rs`, `main.ftl`.

**Files:** modify `crates/client/src/ui/battle.rs`, `study/group.rs`, `styles/battle.css`, both `main.ftl`; add component files next to `ui/battle.rs` if it grows.

- [ ] **Reuse M4.6's stage** (`render/battle_stage.rs`), which already takes one to four players: everyone still in the fight on the near platform, from behind, with the look that `GroupState` brings. No second drawing of the stage.
- [ ] **On the stage:** a name tag over each player; "VEZ" on the one whose turn it is, and the boss's blow goes to them; ✓ on who already earned the victory; one plate, "Vida do grupo", in place of the player's. A mistake shakes the player who answered. Whoever leaves steps off the platform, and the others keep their places until the next turn.
- [ ] Reuse the solo screen's parts: card, options, boss life, result. Add whose turn, the clock, help, removed options, "who is still reading", the helps and coffee of each one, and the endings.
- [ ] The text of `GroupRefusal::Removed` is `group-removed-by-leader`, in both languages, unless Task 8 already added it with the other refusals.
- [ ] The text of `GroupRefusal::Away` is `group-out-for-missed-turns`, in both languages, unless Task 8 already added it. PT: "Você saiu do grupo: ficou duas vezes seguidas sem responder." EN: "You are out of the group: you missed two turns in a row."
- [ ] A report about an extra question names `QuestionPlace::Chapter` and the `lender` of its `GroupTurn`; without a `lender`, `QuestionPlace::Boss` and the boss.
- [ ] The tags and the check are also text for screen readers: the stage is a picture, and nothing is told by it alone.
- [ ] The clock is drawn from the seconds the server sent; at zero the client waits for the server and never passes the turn by itself.
- [ ] Your turn, a help and the last 20 seconds are announced to screen readers once each, not every second. Reduced motion is respected. Everything works by keyboard.
- [ ] The room chat stays reachable during other players' turns, on the phone too.
- [ ] Host tests for each state; the solo screen's tests pass unchanged.

**Rust Book:** ch. 13 (closures in event handlers), ch. 18 (patterns).

**Done when:** four browsers, each with a different look, finish a fight, win and lose, with every state of the reference, in Java and in two other tracks, on a computer and on a phone; the `.wasm` stays under its ceiling; QA and the Designer approved the same SHA.

### Task 10: The call in the plaza (server, client; can be cut)

**Visual:** QA and Designer. Starts after Task 8. **Conflict risk:** `protocol.rs`, `ws.rs`, `rooms.rs`, `main.ftl`.

**Files:** modify `crates/shared/src/protocol.rs`, `crates/server/src/{group,rooms,room,ws}.rs`, `crates/client/src/ui/chat.rs`, both `main.ftl`.

- [ ] `GroupCall { name, boss, island }`, sent once when an account that may chat now opens a group, to the rooms of the same plaza copy, at most once every 10 minutes per account, kept in memory.
- [ ] A line in the chat box, not a pop-up and not a stored message. It is skipped for whoever hides the leader or is hidden by them, and a muted account (M9) sends none.
- [ ] Tests: the limit across two connections, a guest, a waiting account, a mute and a block, another plaza copy.

**Rust Book:** ch. 8 (hash maps).

**Done when:** a player in the plaza reads the call once, and knows which island to go to.

---

## Slice (d): Words and staging

### Task 11: One line in the privacy policy (docs)

**Not visual:** QA reads both languages. Starts after Task 9 and after M9 Task 21A, which turns the policy into a short list. **Nothing depends on it, and only the owner merges it.**

**Files:** modify `docs/legal/privacy.en.md` and `privacy.pt.md`.

- [ ] One line in the list: in a group battle your group sees your name, your character and what you answer, and we keep only the victory.
- [ ] Follow M9's rule for a changed policy (announced, not accepted again), if it is merged.

**Done when:** the owner merges it. M8 can close without it, and the final report says so.

### Task 12: M8 on staging and the full checklist (docs)

**Visual:** the Designer walks the screens once more. Starts after Tasks 1 to 9, and 10 if it is not cut.

**Files:** create `docs/manual-tests/m8-group-battle.md`; update the roadmap, `README.md` and `CHANGELOG.md`.

**Checklist, on `staging.lambdaria.dev`, with test accounts, in PT and EN, desktop and phone:**
- [ ] Fighting alone is as before, from the arena and from the catalog, with nobody else around.
- [ ] Two, three and four players form a group; the sign follows; a fifth cannot join.
- [ ] The boss's life and the coffees match the table of question 2.
- [ ] Each player gets their own turn, with their own techniques. Players of two different tracks each see their track's variant.
- [ ] A help removes a wrong option for everyone; it is refused at 2 options, on a line question, and twice in a turn.
- [ ] The clock passes a turn without damage; two in a row take the player out.
- [ ] A closed tab, a lost network, a sail away and a sign-in on another device: the others go on.
- [ ] Everyone who took part has the victory and the next island open, also after a reload; one who only watched has not, and reads why.
- [ ] A guest joins on a first island, wins, reloads and keeps it; on another island they are asked to sign in.
- [ ] A player whose boss is locked reads what is missing.
- [ ] With a mute and with a block, the two players do not see each other's sign, and no text says why.
- [ ] Java, the core and at least two other tracks: one group fight each.
- [ ] The time of a full fight with 2 and with 4 people, written in the report, with a proposal if it drags.
- [ ] A deploy during a fight: a clear message, and nothing half saved.
- [ ] Server logs of the session: counts only.
- [ ] **Commit.** `docs: M8 staging check`

**Done when:** QA and the Designer signed the list and the Tech Lead sent the owner the summary, with the measured times.

---

## Order and parallel work

- **Start together:** 1, 2 and 3. None touches a file the other Dev uses.
- **Server line:** 3 → 4 and 5 (in parallel) → 6 → 7.
- **Client line:** 8 (after 2, 6 and M4.6's Task 16B) → 9 (after 7) → 10.
- **Last:** 11 (the owner's merge) and 12. Task 12 does not wait for 11.
- With one Dev, the order is the numbers. Task 7 can be built while Task 8 waits for its review.
- **Safe while the other Dev has `protocol.rs` or `ws.rs` open:** 1, 2, 3 and 5.
- **With M6 (duel):** both need a server task with turns and a clock. M8 does not build a general one. If M6 comes later, its plan may take what `group.rs` proved useful.
- **With M7 (studying together):** nothing shared; the sign in the room may serve as a model.

## Choices made where the spec is silent

Each is the simplest and easiest to undo; the owner may change any.

1. **Order of turns:** round the group, not random, so everyone plays about the same.
2. **The others see the question** and can talk about it in the room chat. A group battle is for thinking together, so telling the answer is allowed.
3. **Mixed tracks play together.** On a track's own island this rarely happens; on the core islands it is normal, and a player may see code of another language on someone else's turn.
4. **One arena, several groups:** up to 8 open signs, each fight on its own.
5. **No bonus for playing in a group,** so nobody feels forced into one.
