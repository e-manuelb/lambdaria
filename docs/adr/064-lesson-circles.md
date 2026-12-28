# 064. Lesson circles

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review; who hears a request for help beyond the lesson was accepted by the owner on 2026-12-22)
- **Date:** 2026-12-27

## Context

M7 lets players who have the same lesson open see each other, talk and ask for help (spec 8.5). Lessons open from any plaza, also through the Lessons button, so the people who share one are often not in the same room. With few players online, a request that only reaches the lesson often reaches nobody.

## Decision

A **circle** is the people who have the same master's lesson open in the same language. The screen calls it "In this lesson"; "circle" is only the name in the code. "Decision" numbers below are those of the M7 plan; R1 to R9 are the suggestions of the screen reference that it adopts.

Decided by the Tech Lead on 2026-12-22:

- **Who shares a lesson (decision 3).** Everyone with the same master open who plays in the same language, in any plaza copy and wherever they stand. Opening the lesson is enough to join (unless "Study on my own" is on, [ADR 065](065-who-sees-what-you-study.md)). Up to 20 people; the next one starts a second group. Chapters may differ, and the list shows each person's.
- **Guests and new accounts (decision 5).** Both are seen, read the chat and can ask for help, because the request is a fixed sentence. Writing keeps today's rules: never for guests (spec 8.1), only after the waiting time for new accounts (spec 9).
- **Reviews and boss fights (decision 6)** are neither shared nor shown.
- **Answers in the chat (decision 7).** No filter would stop them, so it is accepted: each player's options come in their own order, and lessons give no ranking. The help request never carries the question's text.
- **No group exercises in M7 (decision 9).** The event storming room, the evaluation room and the architecture kata get a plan of their own after M7 and M8, with the exercises and puzzles left out of M6 and M8.
- **A circle is its own task, not a room.** Nobody moves on the map and the player stays in the island's room, so two people can study together from different plazas. One Tokio task per open circle starts with the first member and ends with the last.
- **Who may join:** whoever may study that master, by the rules the lesson itself applies to the island.
- **What a member shows:** name, look, the chapter they are in and whether they asked for help. Never progress, answers or mistakes.
- **No history:** you read what is written from the moment you join.
- **Ask for help:** one tap; the server fills in the master, the chapter and the step (reading, trap, incident or question number). One open request per person, a new one after 2 minutes. It ends when the player taps "Got it", moves to another step or leaves. A guest's wait is per connection and reconnecting resets it, which is acceptable because the room notice is already limited to one per 10 minutes per reader.
- **Leaving:** closing the lesson, starting a review or a boss fight, starting a duel (and no joining during one), turning "Study on my own" on, or losing the connection. The client joins again when it is back, with the chapter it restarts.

Who hears a request beyond the lesson, **accepted by the owner on 2026-12-22 (change 2):** the accounts in the same room (plaza, island or study room) that have finished that master also get one line with a "Go help" button. Each person gets at most one such line every 10 minutes, and none during a lesson, a review or a boss fight. Only those who can hear the asker get it ([ADR 065](065-who-sees-what-you-study.md)).

Decided by the Tech Lead on 2026-12-24, from the screen reference:

- **R1.** The count includes you. Alone, the button says "In this lesson · only you" on a computer and shows 1 on a phone.
- **R2.** "Studying Threads" names the lesson by its title in the reader's catalog, not the master.
- **R3.** The number of people told, shown to the asker, counts only those in the lesson, not those who got the line in the room.
- **R4.** The group's number is never shown.
- **R5.** A lesson opened by "Go help" starts with the panel open, although it is closed by default; the choice kept for the session does not change.
- **R6.** The line in the room stays until its X, until its reader enters a lesson, a boss fight or a review, or until the request ends. No timer takes it away.
- **R8.** A refusal to join has its own general text (`circle-refused`), which gives no reason. It is not the lost connection's text (`circle-down`).
- **R9.** On a computer, a lesson less than 900 px wide shows the panel as the phone's sheet.

Also decided by the Tech Lead on 2026-12-24: when a full channel drops someone from the circle, the client shows `circle-down`, because the chat did stop, and joins again by itself. `circle-refused` stays only for a refusal.

(R7, on friends, is in ADR 065.)

Alternatives that lost:

- A circle as a room: a connection is in one room, so players would leave the island or plaza to study, and people in different plazas could not meet.
- Telling only the people in the lesson about a request: with few players online, that is often nobody.

## Consequences

- **Rule:** neither rooms nor circles wait for the database or for each other ([ADR 010](010-rooms-as-tasks.md)). A circle's channel to each member holds 32 messages; a full one removes the member from the circle, not from the game.
- **Rule:** no circle message carries a question, an option, a pick or a result.
- **Rule:** chat in a circle uses the room chat's code (same checks, word filter, waiting rule and one shared rate limit, [ADR 025](025-chat-messages-limits-retention.md)), and its lines can be muted, blocked and reported.
- The lesson comes first: if the circle fails, the lesson goes on without it.
- Logs carry counts only: circles open, members, lines, requests.
- Code, when built: `crates/shared/src/circle.rs`, `crates/server/src/circle.rs`, `crates/client/src/study/circle.rs`.

## Links

- Spec, section 8.5.
- [M7 plan](../superpowers/plans/m7-study-together.md).
- ADRs [030](030-study-protocol.md), [040](040-places-sailing-gated-doors.md), [065](065-who-sees-what-you-study.md).
