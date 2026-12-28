# M5 · Friendship

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md` (sections 6.1, 6.4, 8.1 to 8.3, 9 and 11)

**Status:** approved by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review. The appearance editor (Tasks 1 and 2) was scoped by the owner on 2026-12-21; the friendship tasks (3 to 12) were written on 2026-12-22. No task begins before M4.5 closes. The visual tasks (2, 3, 7, 9 and 11) come after the parts of M4.6 ([`ui-refresh.md`](ui-refresh.md)) named in the task order, and are born in its style. The server tasks do not wait for M4.6.

## Decisions on the two open points

Both decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review, as this plan recommended.

1. **What the "20 requests waiting for an answer" of F6 count:** the requests a player has **sent**, with a declined one still counted until it expires. If declining freed a place, the sender could work out that they were turned down, which F3 promises not to tell.
2. **Reporting a direct message after removing or blocking the friend:** Task 10 hides the conversation from both at that moment, so the message can no longer be pointed at. So the removal and block confirmations offer "Report" first, and the conversation stays hidden afterwards, as written.

## Task order

| Order | Task | Depends on |
|---|---|---|
| before Task 2 | Design reference for the appearance editor, approved by the owner | M4.6 Task 1 |
| 1 | Appearance: choose and change the look, server and protocol | M4.5 closed |
| 2 | Appearance: the editor in the first-login form and the profile's Appearance tab | Task 1, the design reference, M4.6 Tasks 4, 10 and 20 |
| 3 | Design reference for the friendship screens (Designer), approved by the owner | M4.6 Task 1 |
| 4 | Friendships in the database: rules, requests, block, export (server) | M4.5 closed |
| 5 | Friendship messages: ask, answer, remove, and the live list (protocol and server) | Task 4 |
| 6 | Presence: who is online and where (server) | Task 5 |
| 7 | The friends panel, the card button and the minimap marks (client) | Tasks 3, 5, 6, M4.6 Tasks 5, 7, 8 and 10 |
| 8 | Invites: "come to where I am" (server) | Task 6 |
| 9 | Invites (client) | Tasks 3, 7, 8, M4.6 Tasks 5, 7 and 17 |
| 10 | Direct messages between friends (server) | Task 5 |
| 11 | Direct messages (client) | Tasks 3, 7, 10, M4.6 Tasks 6 and 7 |
| 12 | Docs, manual test and staging check for all of M5 | all of the above |

Tasks 4 to 6 and 8 are one line of work, and 10 can run beside 6 or 8 once 5 is merged. Task 3 (Designer) can run as soon as the M4.6 reference is approved, beside any other. Tasks 1 and 4 are independent, but both change `ws.rs` and `privacy.rs`; with one Dev they go in order.

**Files shared with M9**, which runs at the same time on Dev 2:

| File | M5 tasks |
|---|---|
| `crates/shared/src/protocol.rs` | 1, 5, 6, 8, 10 |
| `crates/server/migrations/` | 4, 10 |
| `crates/server/src/ws.rs` | 1, 5, 6, 8, 10 |
| `crates/server/src/rooms.rs` | 1, 5, 6, 8 |
| `crates/server/src/safety.rs` | 4, 5, 10 |
| `crates/server/src/chat.rs` | 10 |
| `crates/server/src/privacy.rs` and its tests | 1, 4, 10 |
| `crates/server/src/{main,lib}.rs` | 1, 4, 10 |
| `crates/server/src/auth/{profile,routes}.rs` | 1 |
| `crates/client/src/ui/account_menu.rs`, `locales/*/main.ftl` | 2, 7, 9, 11 |
| `docs/legal/` | 10 |

Small PRs, rebased on the day they merge. New variants and routes go at the end of their list. The second PR to merge renumbers its migration before the merge. When both Devs need `protocol.rs` or a migration in the same week, the Tech Lead decides who goes first. Tasks 3 and 12 touch none of these files.

The editor goes first because it needs nothing from friendship and is small. It also leaves a character preview that the friendship screens can reuse.

## Appearance editor: scope

- **Only what `Look` already has** (`crates/shared/src/protocol.rs`): hair style, hair colour, skin tone, shirt colour, cap, glasses, beard. The editor replaces the random draw with a choice.
- **Out of scope:** new clothes, items, hair styles, colours or any new drawing of the character. "Outfits and items" stays a version 1 non-goal.
- **Guests** keep a random look and get no editor.

## Task 1: choose and change the look (server and protocol)

**Today:** `auth/profile.rs` stores a random `guest::look()` in `accounts.look` with the first profile, and nothing changes it afterwards.

- [ ] `Look` gets one range check in `crates/shared`, against `HAIR_STYLES`, `HAIR_COLORS`, `SKIN_TONES` and `SHIRT_COLORS`. The server uses it for every look a player sends.
- [ ] `POST /me/profile` accepts an optional `look`. When it is absent, the server draws one as today. An index out of range is refused with 400 and a stable reason, and nothing is written. Sending the profile again still keeps the stored look.
- [ ] `POST /me/look` changes the look of a signed-in account with a finished profile, with the same range check.
- [ ] At most one change every 5 seconds per account. The server enforces it and refuses an early change with 429 and a stable reason. A refused change does not reach the database or the room.
- [ ] After the change is saved, everyone in the room, the player included, sees the new look without reconnecting. Going through a door, sailing and reconnecting keep it.
- [ ] Decide how a client from before this task handles the new room message, and test it.
- [ ] The data export (`privacy.rs`) shows the chosen look after a change. The privacy policy already lists the look; confirm its text still holds.
- [ ] ADR: amend ADR 011, which says the look is set once by the server, or add a new ADR that supersedes that part.

**Done when:** tests cover each index at its last valid value and one past it, on both routes; the 5-second limit; the stored look after a refusal; two connected players where one changes and the other sees it without reconnecting; the look after a door; and the export after a change. QA approves the PR head.

## Task 2: the editor (client)

**Needs:** the design reference approved by the owner.

- [ ] One editor component, used in two places: the first-login profile form and the Appearance tab of the profile (M4.6 Task 10).
- [ ] In the profile form it starts from a random look. A "Randomize" button ("Sortear") draws another one, in both places. In the profile tab it starts from the current look.
- [ ] Controls for the seven fields of `Look`, and none for anything else.
- [ ] A live preview drawn by the game's own character renderer, in the style of spec section 11: all eight directions, standing and walking. It respects the reduced-motion setting.
- [ ] From the profile tab, nothing is sent until the player saves; cancel keeps the old look. The 5-second refusal and a network failure show a clear message and keep the choices.
- [ ] Keyboard and touch both work, at phone width too. Colour options have text labels, not colour alone. All text is in PT and EN.
- [ ] Guests do not see the entry.

**Done when:** a new account keeps the look it chose; an existing account changes it and a second browser in the same room sees it live; the client stays inside its `.wasm` size budget. **QA and the Designer approve the same head SHA.**

## Friendship: decisions

| # | Decision | Why |
|---|---|---|
| F1 | You ask from the card of a player in your room. There is no search by name. | Display names are not unique, and a search would let anyone list the accounts. |
| F2 | Accounts with a finished profile only. Guests see neither the button nor the panel. | A guest has no account to keep a friendship in. |
| F3 | Declining is silent. The sender keeps seeing "pending" until the request expires, 30 days after it was sent, and cannot ask again before that. | Nobody is told they were turned down, and nobody can insist. |
| F4 | If B asks A while A's request to B is pending or was declined, they become friends at once. | Both have said yes. |
| F5 | A block ends the friendship, deletes the requests both ways and refuses new ones. Unblocking does not bring the friendship back. | ADR 027 already says a block refuses friend requests; ending the friendship is new here. |
| F6 | Limits: 100 friends, 20 requests waiting for an answer, 5 requests per minute per account. | Stops request spam and bounds the size of every message. |
| F7 | Friends see the place (plaza, study room, island or arena), never the tile, the lesson or the result of a fight. Only accepted friends see it. | Enough to meet. Who is at which master is M7. |
| F8 | Accepting an invite takes you straight to your friend, with the boat crossing on screen. It never opens a place you have not unlocked. | Walking to the dock first would make an invite a chore; the gates of ADR 040 stay as they are. |
| F9 | Direct messages are in M5. | Spec 8.2 lists them, and the M2 plan left them to M5. |

**Out of scope:** an "appear offline" switch, friend search, friend suggestions, groups, nicknames, notifications outside the game, and cancelling a sent request. Duel invites are M6; they reuse the invites of Task 8.

## Friendship: constraints for every task

- **Protocol v2, additions only** (ADR 020). An old client skips the new messages, and a test proves it. A task that needs more than that stops and asks the Tech Lead.
- **The server decides.** Who is a friend, where a friend is and whether an invite is valid never come from the client.
- **Accounts have no public id.** Outside the current room, a person is named by a random handle, as in `GET /me/blocks` (migration 0008). An account id never reaches the client.
- **Blocks and mutes** go through `safety.rs`, never through a second copy of the rule.
- **Logs** carry counts only: no account, name, handle or message text.
- **Rooms never wait for the database** (ADR 010): the connection reads and writes, the room only relays.
- **A slow or busy friends list never disconnects a player.** The room's outbox holds 64 messages (`Settings::outbox`) and a full one closes the connection. Friend news from the account's seat (`Rooms::notify`) does not use it, but its channel has no limit and a slow socket delays both, so friend news is merged and sent at most once per second per connection.
- Migrations are expand-only, use the next free number at merge time, and cascade from `accounts`. New ADRs also take the next free number: the M9 plan reserves 046 to 050.
- English in the repository, teaching comments with the Rust Book chapter, no fixed visible text (Fluent keys in PT and EN), the `.wasm` ceiling of ADR 037, and each client PR states its size.
- **Done means** `ci` green and QA approved the PR head. Visual tasks also need the Designer on the same SHA, with desktop 1000×800 and phones 360×800 and 390×844, in PT and EN, in Light and Night.
- M5 changes no lesson, boss or track rule. Tasks 6, 8 and 9 touch islands, so QA tests them on Java and at least two other tracks that have content.

## Task 3: friendship design reference (Designer)

**Output:** `~/OpenBot/Shared/lambdaria-design/briefs/m5-friendship/`.

- [ ] Where the friends panel opens from in the HUD, with a mark for waiting requests, invites and unread messages.
- [ ] The panel: friends online first, with their place; friends offline; requests received (accept, decline); requests sent; the empty state, which explains how to add someone; the full list (100).
- [ ] The player card with "Add friend", "Request sent", "Accept request" and "Friends", next to the existing Mute, Block and Report.
- [ ] Remove a friend, with a confirmation.
- [ ] An invite: the button, the notice that arrives (who, where, time left), accept, dismiss, and one line for each refusal.
- [ ] A conversation: history, unread mark, writing, a friend who is offline, a refused message, report a message.
- [ ] The friend mark on the minimap and on the name label, told apart by shape and not by colour alone.
- [ ] A key table with every new text in PT and EN.

**Done when:** the owner approves the reference.

**Rust Book:** none (design).

## Task 4: friendships in the database (server)

**Files:** a new migration, `crates/server/src/friends.rs`, `safety.rs`, `privacy.rs`, `crates/server/tests/it/`.

- [ ] `friend_requests`: sender, recipient, sent at, declined at (nullable), a random handle; one row per ordered pair; nobody asks themselves.
- [ ] `friendships`: one row per pair, stored with the smaller account id first, since when, a random handle.
- [ ] Ask, accept, decline, remove and list, each in one transaction. Two people asking each other at the same moment end as friends once, never as two pending requests.
- [ ] Limits of F6. The friend limit is checked for both people when a request is accepted, inside the transaction, so two accepts at once cannot pass 100.
- [ ] Blocking someone, from the room or anywhere else, deletes the friendship and the requests in the same transaction as the block. Today `safety::apply` runs one statement on the pool, with no transaction, so it changes to take one.
- [ ] Requests older than 30 days no longer count, and the hourly purge deletes them.
- [ ] The data export gains friendships (the other person's display name and since when) and the requests sent and received. A sent request never shows that it was declined. Deleting the account removes everything by cascade.
- [ ] A new ADR records F1 to F7.

**Done when:** tests against PostgreSQL cover each action, each limit at its last allowed value and one past it, crossed requests run at the same time, a declined request seen from both sides, block and unblock, the expiry on day 30, the export, and the deletion of either account.

**Rust Book:** ch. 6 (enums for the outcomes), ch. 9 (own error type), ch. 17 (async).

## Task 5: friendship messages and the live list (protocol and server)

**Files:** `crates/shared/src/friends.rs`, `protocol.rs`, `ws.rs`, `rooms.rs`, `room.rs`, `safety.rs`, `privacy.rs`.

- [ ] The client can ask (naming a `PlayerId` in its room, as `Block` does), accept, decline and remove (naming a handle).
- [ ] The server sends the whole list after `Welcome` and after every change: friends, requests received, requests sent. Both people see a change without reconnecting.
- [ ] It also says which players in the current room are your friends, by `PlayerId`, after every `Welcome` and when a friend arrives, as `Hidden` does.
- [ ] A refusal says why with a stable reason: guest, list full, too many waiting, slow down, or not available. A block, by either side, always answers "not available".
- [ ] A handle that is unknown, malformed or somebody else's gets one and the same answer.
- [ ] Changes for the same connection are merged, at most one list per second.
- [ ] Mute and block also accept a friend's handle. Today `Mute` and `Block` take only a `PlayerId` in the sender's own room, so a friend who is offline or elsewhere could not be muted or blocked.
- [ ] When an account is deleted (ADR 028), its friends who are connected get a new list without it. The cascade alone would leave it on their screens.

**Done when:** tests with two real connections cover the full path (ask, accept, both lists, remove), decline (the sender sees nothing change), every refusal, a forged handle, a player id from another room, and an M4.5 client that receives the new messages and keeps working.

**Rust Book:** ch. 6 (enums and match), ch. 16 (channels), ch. 10 (serde's traits).

## Task 6: presence, who is online and where (server)

**Files:** `rooms.rs`, `ws.rs`, `crates/shared/src/friends.rs`.

- [ ] Each friend in the list is offline, or online in a place: the `RoomName` they are in, with language, number and island.
- [ ] Going through a door, sailing, an invite and reconnecting all update it.
- [ ] A reload does not blink: a friend goes offline only after the short quiet period the directory already uses (`QUIET_RECONNECT`, 30 s). The directory only stores when the account left and nothing wakes up at the end of the period, so this task adds the timer.
- [ ] Removing or blocking a friend stops the presence at once, in both directions.
- [ ] Presence lives in memory only. It is not stored, not logged and not in the export.
- [ ] Load: 50 connected friends of the same person who reconnect together, as after a deploy, cause at most one message per second to that person and drop nobody.
- [ ] Document that a phone that loses its network without closing the connection can look online for up to 120 s (`Settings::idle_timeout`; row 37 of the board).

**Done when:** tests cover plaza, study room, island and arena, on Java and two other tracks; the reload; a friend taken over by a second tab (ADR 039); the 50 reconnections; and a check that someone who is not a friend never receives a place.

**Rust Book:** ch. 16 (shared state with `Mutex`), ch. 8 (maps), ch. 17 (`select!` and time).

## Task 7: the friends panel, the card and the minimap (client)

**Visual.** Needs the approved reference of Task 3.

**Files:** `crates/client/src/ui/friends.rs` (new), `ui/player_card.rs`, `render/topdown/minimap.rs`, `locales/`.

- [ ] The panel, the card button in each of its states and the removal confirmation, as in the reference.
- [ ] The mark on the HUD button counts waiting requests and clears when the panel opens.
- [ ] Friends in the room get their mark on the minimap (spec 6.1) and on the name label.
- [ ] A friend on an island shows the island's name in the player's language, and still shows something readable for an island the client does not know.
- [ ] Keyboard, touch and screen reader labels; focus returns to where it was when the panel closes.
- [ ] Guests see no friendship control. A lost connection keeps the last list, marked as out of date.

**Done when:** two browsers become friends, see each other move from the plaza to an island and end the friendship, on desktop and on a phone; the panel works with 0, 1 and 100 friends. QA and the Designer approve the same head SHA.

**Rust Book:** ch. 13 (closures and iterators), ch. 18 (state as types).

## Task 8: invites, "come to where I am" (server)

**Files:** `crates/server/src/invites.rs`, `rooms.rs`, `room.rs`, `ws.rs`, `crates/shared/src/friends.rs`, `protocol.rs`.

- [ ] An invite has a kind. M5 has one, "come to where I am"; M6 adds the duel without changing this code's shape.
- [ ] Only between friends who are both online. It lasts 2 minutes, lives in memory, and there is one open invite per pair and direction. At most 10 per minute per account.
- [ ] Accepting takes the player to the place where the inviter is at that moment: same language, same plaza number, same island or study room. From an arena, the player arrives on the island in front of it, since the arena has its own gate.
- [ ] This needs a new move in the directory. `Membership::sail` and `go_through` only change rooms inside the player's own plaza, and sailing starts from a dock. The new move takes the place in the target plaza under the directory's lock before leaving the old one, and updates which plaza the player counts in.
- [ ] The server checks `world::may_enter` (the study room has no gate), the cap, the block and the friendship again when the invite is accepted. The cap is 50 players per plaza (`Settings::plaza_cap`), counting its study room, islands and arenas together, so "place full" means that plaza is full. Between two players of the same plaza it never happens.
- [ ] Refusals with a stable reason: expired, friend offline, place full, place locked (with what is missing), or busy. "Busy" means in a chapter, a review or a boss fight; the invite stays open and nothing is lost.
- [ ] A refusal leaves the player exactly where they were. A move that fails halfway never leaves a player in two rooms or in none.
- [ ] Dismissing is silent, as in F3.

**Done when:** tests cover each destination; each refusal; the last free place of a full plaza disputed by two accepts at once; an inviter who moves, leaves or blocks before the accept; and Java plus two other tracks, one with the island locked.

**Rust Book:** ch. 16 (message passing), ch. 15 (`Arc`), ch. 6 (`match` over the refusals).

## Task 9: invites (client)

**Visual.** Needs the approved reference of Task 3.

**Files:** `crates/client/src/ui/friends.rs`, `ui/player_card.rs`, `ui/notices.rs`, `crossing.rs`, `ui/crossing.rs`, `locales/`.

- [ ] "Invite here" in the panel and on the card of an online friend. It says that the invite was sent, and when it expired.
- [ ] The notice shows who, where and the time left. It covers no lesson and no fight: there it waits in the panel.
- [ ] Accepting shows the existing boat crossing, then the new place. With reduced motion there is no animation.
- [ ] Each refusal has a readable line, including what is missing for a locked island.
- [ ] Several invites at once stay usable at 360 px.

**Done when:** an invite takes a second browser from another plaza to an island and to the study room; every refusal was seen on screen. QA and the Designer approve the same head SHA.

**Rust Book:** ch. 6 (enums), ch. 13 (closures).

## Task 10: direct messages between friends (server)

**Files:** a new migration, `crates/server/src/direct.rs`, `ws.rs`, `crates/shared/src/protocol.rs`, `chat.rs`, `safety.rs`, `privacy.rs`, `docs/legal/`.

- [ ] Friends only, checked on every message. The text passes through the same `ChatText`, word filter and rate limit as the room chat, and the limit is shared with it.
- [ ] The new-account waiting rule applies here too, as in the room chat.
- [ ] A friend who is offline finds the message on return. Unread is kept per conversation on the server.
- [ ] History loads by page, newest first, 50 at a time, for 30 days. The hourly purge deletes older messages, as in the room chat.
- [ ] After a removal or a block neither side can read or send in the conversation; the rows leave with the 30-day purge, so a report still has its context.
- [ ] Reporting a direct message copies the reported line and up to 20 earlier lines of that conversation only. Nobody can report a conversation they are not in. `safety::report` copies from the room's `messages` table and `ClientMsg::Report` names a player in the same room, so this needs its own message (by handle) and its own copy query, under the same limit of 10 reports an hour.
- [ ] A mute hides the direct messages of the muted person from the muter.
- [ ] The export has the messages the account sent, not the ones it received. The privacy policy gains one line in its list, in PT and EN: direct messages, kept 30 days, read by moderation only when reported. The owner merges, because it changes `docs/legal/`.
- [ ] An ADR records it.
- [ ] **With M9**, whichever merges second adds the missing line: a chat mute also stops direct messages (`sanctions::MAY_WRITE_SQL` in the insert), the 30 days become one rule of the retention job, and the report's place is `ReportPlace::Direct`. See "Room for direct messages" in the M9 plan.

**Done when:** tests cover a friend online and offline, unread across a reconnection, paging past 50, removal and block in the middle of a conversation, mute, the filter, the shared limit, the purge, the report context and an attempt to read another person's conversation.

**Rust Book:** ch. 10 (traits and generics), ch. 9 (errors), ch. 11 (tests).

## Task 11: direct messages (client)

**Visual.** Needs the approved reference of Task 3.

**Files:** `crates/client/src/ui/direct.rs` (new), `ui/friends.rs`, `ui/player_card.rs`, `ui/message_menu.rs`, `ui/report.rs`, `locales/`.

- [ ] The conversation opens from the panel and from a friend's card, and sits beside the room chat without mixing with it.
- [ ] Unread marks on the HUD button and in the list; reading clears them in every place.
- [ ] A message that was not accepted stays in the box with the reason. A lost connection never sends it twice.
- [ ] The message menu offers Report and Mute, as in the room chat.
- [ ] A message hidden by moderation leaves the open conversation (`MessageHidden`, M9 Task 26A). Whichever merges second, this task or M9 Task 26B, adds it.
- [ ] While writing, the movement keys do not move the character.

**Done when:** two browsers talk with one of them offline part of the time, on desktop and on a phone, and a report is sent from a conversation. QA and the Designer approve the same head SHA.

**Rust Book:** ch. 8 (collections), ch. 13 (iterators).

## Task 12: docs, manual test and staging check

- [ ] `docs/manual-tests/m5-friendship.md`: appearance, requests, presence, invites and direct messages, with two accounts and one guest, plus what must still work from M1 to M4.5.
- [ ] README, the roadmap row and the ADR index are up to date.
- [ ] QA runs the checklist on staging, on desktop and on a phone, with Java and two other tracks.

**Done when:** the checklist passes on staging at the SHA of the last M5 merge, and the open notes are on the board.

**Rust Book:** none (docs).

## Review focus

1. **Privacy.** Nobody but an accepted friend learns that someone is online or where, and no message carries an account id.
2. **Blocks win.** Checked when asking, inviting, accepting and writing, and at the moment of the action, not only when the screen opened.
3. **Races.** Crossed requests, two accepts at the limit, a full plaza, a second tab.
4. **No disconnections.** A burst of friend news never fills an outbox.
5. **Gates hold.** An invite never opens an island or an arena that `may_enter` refuses.
