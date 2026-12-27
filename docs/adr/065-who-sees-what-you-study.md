# 065. Who sees what you study

- **Status:** Accepted (the "Study on my own" switch: by the owner on 2026-12-22; the rest by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-27

## Context

Spec 8.5 showed who is at which master, with no exception, and [ADR 055](055-friendships.md) kept the lesson out of what friends see. M7 shows both. Some people do not want others to see what they are still learning.

## Decision

Accepted by the owner on 2026-12-22 (change 1):

- **"Study on my own"**, a switch in the lesson, off by default and remembered in that browser. With it on, nobody sees which lesson you are in, and you have no lesson chat and no help button.

Change 2 (who hears a request for help beyond the lesson, accepted by the owner on 2026-12-22) is in [ADR 064](064-lesson-circles.md).

Decided by the Tech Lead on 2026-12-22:

- **Friends see the lesson (decision 4).** Accepted friends see "studying" with the lesson's title, unless the switch is on. This changes F7 of ADR 055.
- **What is stored (decision 8).** Only the chat lines, for 30 days, as in every room. Who studied with whom, help requests and the state "at this master" live in memory and are never saved. Nothing new is stored, so the privacy policy does not change.
- **Seen only when the client says so.** Joining the circle ([ADR 064](064-lesson-circles.md)) is the only source of "at this master". An older client never joins, so it is never shown without its player knowing.
- **Mute and block.** A member you do not hear is left out of your list, your counts, the marks you see and your chat, and their request for help does not reach you. A mute works one way; a block works both ways ([ADR 027](027-mute-block-report.md)). Nothing on screen says that someone was left out.

Decided by the Tech Lead on 2026-12-24 (R7 of the screen reference):

- A friend who plays in the other language still shows as "studying", with the lesson's title in the reader's language and without the "Open this lesson" button.

Alternatives that lost:

- No switch: everyone at a master would be seen, also those who do not want to be.

## Consequences

- **Rule:** with the switch on, no message to anyone says which master the player is at, friends included. The client reads the switch before it first joins a circle.
- **Rule:** anything that says where someone is studying goes through the hide check of ADR 027.
- **Rule:** no new table. Logs never carry a name, an id or a text, nor a master next to a person.
- A report of a circle line stores a copy of it, kept as any report is ([ADR 048](048-moderation-evidence-retention.md)).

## Links

- Spec, sections 8.5 and 9.
- [M7 plan](../superpowers/plans/m7-study-together.md).
- ADRs [055](055-friendships.md), [064](064-lesson-circles.md).
