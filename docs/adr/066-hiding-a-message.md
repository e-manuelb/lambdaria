# 066. Hiding a message

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-28

## Context

The panel can pause a chat, ban and reset a name, but it could not take a message away: a reported insult stayed on the screens of a room, and a friend could read a reported direct message again for 30 days. The report keeps a copy as evidence ([ADR 027](027-mute-block-report.md), [ADR 048](048-moderation-evidence-retention.md)), so what the players see and what moderation keeps can be told apart.

## Decision

- **A mark, not a deletion.** `messages` and `direct_messages` gain a nullable `hidden_at`. The row and its text stay until their usual end: 30 days, or the deletion of the account. Who hid it is only in the history (`mod_actions`), as a new kind, `message_hidden`.
- **From a report only.** `POST /mod/reports/{id}/hide-message` has no body. The message is the one the report names, in the table its place names: the two tables number their rows apart. Whoever may act on the reported player may hide, with the refusals of a decision. The report stays as it is, open or decided. A held one ([ADR 054](054-held-reports-encrypted.md)) needs the owner and the key.
- **It goes for everyone but its author.** Open screens are told after the commit (`message_hidden`); a room or a lesson shows no old lines to who arrives later ([ADR 025](025-chat-messages-limits-retention.md)); the friend's history and unread count leave the line out.
- **The author is left out.** They get no notice, still read a direct message in their history, and the copy of their data has the text with no mark. A line that vanished from their screen would say that somebody reported it, and in a conversation of two only the friend can have done that. The mark in the export would say the same, so the same rule holds there.

Alternatives that lost:

- Deleting the row: the evidence outside the report would be gone, and a wrong hide could not be put right even in the database.
- Hiding by the number of a message, with no report: the panel would need a way to read a chat nobody reported, which M9 does not build.
- Telling the author: whether to do so is the owner's question 11 in the [plan](../superpowers/plans/m9-moderation-privacy.md). Until it is answered, they are not told.

## Consequences

- **Rule:** nobody is told before the commit. The mark and its entry in the history are stored together or not at all. A second request stores nothing and tells the screens again.
- **Rule (amends [ADR 059](059-direct-messages.md)):** every query that shows direct messages goes through the friendship, its `since`, the 30 days and the reader's mutes, and also leaves out a hidden message for whoever did not write it. `direct::page`, `unread` and `mark_read` agree on it.
- **Rule:** what is not a screen of the chat ignores the mark: the copy a report makes, the export, the purge, the wait of a new account.
- **Amends [ADR 048](048-moderation-evidence-retention.md):** the history has one more kind of entry, kept as the others.
- **Rule:** the logs say that a message was hidden, never which one, whose or what it said.
- The panel cannot undo it. The text is still there until its period ends.
- A page of a conversation that is being read at that very moment may bring the line once; the next one does not.
- Whoever is between two rooms when the notice goes out does not get it. Room lines leave the screen at a door anyway; a line of a lesson's chat may stay until the request is sent again.
- An older client ignores the notice ([ADR 020](020-interiors-as-rooms.md)) and shows the line until it reloads.
- **Rollback:** an older server ignores the mark, so a friend reads a hidden direct message again until the newer one is back. A restored backup may be from before the mark. Both are in [deploy.md](../deploy.md).
- Code: `crates/server/src/moderation/hiding.rs`, migration `0027_hidden_messages.sql`.

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), Task 26A.
- ADRs [020](020-interiors-as-rooms.md), [025](025-chat-messages-limits-retention.md), [027](027-mute-block-report.md), [048](048-moderation-evidence-retention.md), [054](054-held-reports-encrypted.md), [059](059-direct-messages.md).
