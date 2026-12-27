# 061. Group battle rules

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-25

## Context

The spec fixes the frame of the group battle (6.5, 6.6 and 8.6): 2 to 4 players, one shared health, each boss attack targets one player, the others can spend a help to remove one wrong option, the boss's life grows with the group, and nobody is stuck for lack of a group. The M8 plan asked ten questions about what the spec leaves open. This record keeps the answers in one place. It adds to [ADR 033](033-solo-boss-battle.md): the solo fight keeps every rule it has.

## Decision

### Forming a group

- **A group forms inside the boss's arena.** The fight's first screen keeps "Start", to fight alone with no extra click, and gains "Fight with others". That opens a group, and everyone in the same arena sees a sign with the leader's name and "1 of 4".
- **The leader starts** with 2 players or more. Before the start, and only then, the leader can remove someone. That player is told so (`Removed`) and cannot join the same group again. If the leader leaves, the oldest member leads.
- **Each player must be allowed to fight that boss alone:** the same check as `StartBoss`, with their own progress. Guests join on the bosses they can already fight, mixed with accounts, and still cannot chat.
- **Several groups may share an arena:** up to 8 open at a time, each with its own sign and its own fight.
- **Mutes and blocks** ([ADR 027](027-mute-block-report.md)): neither side sees the other's sign, and a join is refused if anyone in the group hides the player or is hidden by them. The answer is the same "not available" as for a group that is full, fighting or gone, so it does not tell who did what. A block made during a fight does not end it; either player can leave.

### The boss and the group

- **3 more questions per extra player,** from the required chapters of the masters the boss asks for, which everyone in the group has finished. No question repeats, and they are asked after the boss's own phase 2 questions. A boss with fewer to draw from gets what exists.
- **One coffee per player.** Health stays 100, a mistake still costs 25, and a coffee gives back up to 50. For the usual boss (8 attacks and 4 questions):

  | Players | Boss life | Coffees | Mistakes the group can make and still win |
  |---|---|---|---|
  | 1 (solo, ADR 033) | 12 | 2 | 7 |
  | 2 | 15 | 2 | 7 |
  | 3 | 18 | 3 | 9 |
  | 4 | 21 | 4 | 11 |

  The last column assumes that no coffee is wasted. The numbers are constants, to be checked against the time of real fights on staging (Task 12).
- **Each player drinks their own coffee, when they want,** for the shared health. It does not use the turn, and it is refused at full health.

### Turns

- **Turns go round the members in the order they joined,** from a random start, skipping who left. A wrong or passed item goes to the end of its queue, for whoever is next when it comes back.
- **Each turn is made for its player:** phase 1 offers their own techniques, and phase 2 uses the variant of their track ([ADR 035](035-track-variants-in-the-core.md)). Mixed tracks play together.
- **The others see the question** and may talk about it in the room chat: a group battle is for thinking together.
- **2 minutes a turn.** When the time ends the turn passes with no damage and shows no answer. Two of their own turns missed in a row take a player out; an answer in between resets the count.
- **After an answer** everyone sees the pick, the right one and the `why`. The next turn starts when everyone still there has pressed "Continue", or after 30 seconds.
- **With one player left there is no turn clock,** and they finish what is left of the boss.
- **Turns are numbered from 1, never twice in a fight,** and every answer and help names its turn. A late or doubled message is refused and changes nothing. A coffee names no turn: a player has only one.

### Helps

- **2 per player per fight,** for others only, at most one per player in each turn, in both phases.
- **A help never leaves fewer than 2 options,** so it never gives the answer away. "Click the line" questions have no options and take no help.
- **A removed option keeps its place** and is listed apart (`removed`), so no option moves under a player's finger. Picking it is `InvalidPick`, which costs nothing.

### Leaving

- **The fight goes on.** The player's coffee goes with them if it was not drunk, and so do up to 3 extra questions that no turn has shown yet, the latest first.
- **Leaving on one's own turn** ends that turn with no damage and no result to read.
- **Leaving never wins a fight:** the last item is never dropped. If everyone leaves, the fight ends with no winner.
- **No return to that fight.** Returning would need the server to hold a place in the arena, which [ADR 040](040-places-sailing-gated-doors.md) does not do. It can come later if it hurts on phones.

### Victory

- **It counts for each player still there at the end with at least one right answer.** Without that, a player could win by watching.
- **It is worth the same as a solo victory:** it opens the next island. There is no bonus for a group, so nobody feels forced into one.

### Around the fight

- **The plaza may hear about a new group** in one line of the chat box, in the same plaza copy. Only from accounts allowed to chat, at most once every 10 minutes per account, and never across a mute or a block. This is Task 10 of the plan, and it can be cut.
- **The group exercises of the core curriculum plan are not in M8.** They need new content and rules of their own.

## Consequences

- **Rule:** no message, log or error says which option is right before the result of its own turn.
- **Rule:** the server decides who is in the group, whose turn it is, the clock, the helps and the victory.
- **Rule:** a change to the group fight leaves the solo fight's tests passing unchanged.
- The rules are a pure machine in `shared` that wraps the solo one. It never sees a question or an option, and it has no clock and no randomness: the server keeps the time, draws who starts, and removes the wrong option.
- A player who loses the connection near the end loses that victory, though the others keep theirs.
- On a core island a player may see code of another language on someone else's turn.
- Code, when built: `crates/shared/src/group.rs` and additions to `crates/shared/src/battle.rs`.

## Links

- Spec, sections 6.5, 6.6, 7.3 and 8.6.
- [M8 plan](../superpowers/plans/m8-group-battle.md), questions 1 to 10.
- ADRs [027](027-mute-block-report.md), [033](033-solo-boss-battle.md), [035](035-track-variants-in-the-core.md), [040](040-places-sailing-gated-doors.md), [062](062-group-battle-task.md).
