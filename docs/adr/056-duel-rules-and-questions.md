# 056. Duel rules and questions

- **Status:** Accepted (changes 1, 2, 3 and 5 by the owner on 2026-12-22; the rest by the Tech Lead under the owner's delegation, on 2026-12-22 and 2026-12-24, open to the owner's review)
- **Date:** 2026-12-24

## Context

The spec fixes the frame of the quiz duel: invite or Arena queue, 2 picks and 1 ban each, only topics both have studied, 7 rounds, faster right answers score more, the server judges, the "why" at the end, and spectators. The M6 plan changed some points and filled the gaps. This record keeps the rules in one place.

## Decision

### Changes to the spec, accepted by the owner

- **30 seconds a round and questions of at most 60 words,** not 20 seconds: at 20 (some 40 words) there would be few topics, or a new bank of short questions to write. A round ends as soon as both have answered.
- **The questions are the lesson questions** of masters both players have finished. There is no duel bank; one can come later without changing the rules.
- **Entering the Arena does not join the queue:** people also go in to watch. A button inside says "Find an opponent". The place is kept while the player walks around, and given up by starting a lesson, a review or a boss fight.
- **No chat between the two** in version 1: no time to type, often a stranger, one more chat to moderate. The wave and dance gestures show on the duel screen.

### Topics and questions

- A topic is a master both have finished, offered only if it has at least 3 questions these two may get.
- A question these two may get is from a required chapter, is a choice or a "complete the code", has at most 60 words in both languages, and is tagged neutral, or with a track in which both have finished a master. A variant for only one player's track is shown to both in the original.
- The server shows up to 8 topics at random, rather than every shared one. Who is A is random. A bans, B bans, A picks, B picks, B picks, A picks, with 15 seconds a step; then the server chooses at random.
- With 3 to 5 topics in common there are no bans or picks, and all are used. With fewer than 3 the invite says so, and the queue does not pair the two.
- The 7 questions go round the chosen topics (4 after a draft) in a random order, with no repeats.

### Rounds and score

- A right answer is worth 100 points, plus 100 times the time left divided by the round's time, rounded down. A wrong one or none is 0. The server's clock counts, from sending the question to receiving the answer. Equal totals are a draw.
- The first answer is final.
- During a round each sees only whether the other has answered. After it, for 5 seconds: who was right, the points and the score. The right option is never sent ([ADR 030](030-study-protocol.md)).
- At the end each reads the `why` of the questions they missed, in their own language.

### Who plays and who watches

- A challenge goes to a friend who is online, or to any account in the same room. Not to or from guests, and not across a mute or a block. After a refusal the same person cannot invite that player again for 10 minutes.
- When the queue finds someone, both have 15 seconds to accept, so nobody who walked away starts a duel.
- Leaving or declining while that duel is still starting cancels it, and the other player waits again.
- Only queue duels can be watched; an invited duel is private. Spectators see the two names, the score, and each question only after its round ends, so nobody can whisper an answer in time.

### Leaving and dropping out

- **A lost connection does not end the duel:** the player can come back by signing in again.
- **Three rounds in a row without an answer lose the duel.** But if at that moment the other player's connection is also down, the duel is cancelled. It is also cancelled if the other player has not answered the last two rounds either, connected or not (both missing their third round at once is one such case); one missed round alone does not cancel. And if both players are gone when the duel would end in any other way (on points, for example, when both drop in round 6 of 7), it is cancelled, not scored. A cancelled duel counts for nobody.
- **Leaving (`LeaveDuel`) is a forfeit at any time,** bans and picks included. A player who only loses the connection there has the server choose at random after 15 seconds.

### Left out

- The saga and authorization puzzles are not in M6. Written as ordinary questions with options, duels will use them with no extra code.
- A win gives no unlock, technique or progress, and missed questions do not change the review ladder. A queue duel does not tell the opponent's rating or track before it starts. The characters stay where they are.

## Consequences

- **Rule:** no message, log or error says which option is right. Each player's options have their own order.
- **Rule:** only masters and tracks both players studied may give a question.
- A duel is a review, but a master with few short questions is not offered.
- The duel machine needs a way for the server to cancel a duel, since only the server knows who is connected.

## Links

- Spec, sections 6.2, 7.1, 7.3 and 8.4.
- [M6 plan](../superpowers/plans/m6-duel.md).
- ADRs [035](035-track-variants-in-the-core.md), [057](057-duel-task-found-by-account.md), [058](058-duel-rating.md).
