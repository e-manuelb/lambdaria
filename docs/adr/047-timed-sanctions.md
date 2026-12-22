# 047. Timed sanctions

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

Spec 9 asks to mute or ban for a set time, with an action history. A sanction must really hold, on other tabs and on the live connection too. M9 Tasks 3 to 7, 13 and 15 build it.

## Decision

- Every sanction starts from a report, has a rule, a message the player reads, and an end. A person takes every decision.
- **Fixed lengths only** (Task 3):

| Kind | Moderator | Owner |
|---|---|---|
| Chat mute | 1 h, 24 h, 7 days | 1 h, 24 h, 7 days |
| Ban | 1, 7, 30 days | 1, 7, 30 days, 1 year |

- **No permanent ban** and no "end the account" button in version 1.
- **The database is the authority.** The message insert itself checks the mute (Task 5). The account load itself checks the ban, and a connection reads the ban again after taking its seat (Task 6). The live notice only makes the screen quick, and it can be lost: so the open connection of an account reads its sanctions again every 30 seconds, and once more when a mute or a new account's wait ends (Task 7A). The server opens the chat only with the answer to that read, never by the clock alone. These reads run beside the connection, which goes on answering meanwhile. At most two of them run at the same time over the whole server, and PostgreSQL ends one that takes more than 2 seconds: on a slow database they come later, and never use up its connections. If such a read fails, what held goes on holding, a chat that waits for the answer stays closed, and it is tried again 30 seconds later.
- **Fail closed:** a database error never gives an account more than it had.
- **A new sanction of the same kind replaces the active one**, which counts as lifted (Task 4). The exception: a moderator's new sanction is refused when the active one was given by someone else and ends later than the new one would. Otherwise a short sanction from a second report would undo one the moderator may not lift (ADR 046). The owner may replace any.
- **A banned player** can sign in only to see the reason and the end date, send one appeal, download their data, hide their build page, unlink its project, delete the account and sign out. They cannot link, check or show a project. They can still play as a guest, who cannot chat.
- **One appeal per sanction**, while it is active, decided by the owner only (Task 13). It is never decided automatically. If the sanction ends, or is lifted or replaced first, the appeal closes without an answer. An owner does not decide their own. The player reads the answer for 30 days.
- **The reporter** hears "we took action" or "we found no broken rule", never who decided or what the sanction was. If the reported account is deleted, the list gives the second answer, the same as for a dismissed report. So a report already shown as `acted` changes to `not_acted` when the account is deleted.
- **A name reset** (Task 15) is a decision on a report but not a sanction: it has no end.

Alternatives that lost: a permanent ban or ending the account; blocking guest play, which would only stop people who keep their cookies.

## Consequences

- **Rule:** a new way to store a player's message will use the same mute condition in its insert. A new account route is closed to a banned player by default.
- A tab from before the deploy cannot read the mute variant; the server refuses its messages anyway.
- **A rollback to an image from before M9 does not enforce sanctions.** Ops rolls forward while one is active.

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), questions 3, 4 and 7, Tasks 3 to 7, 13 and 15.
- Spec section 9. [ADR 025](025-chat-messages-limits-retention.md), [ADR 046](046-moderation-roles.md), [ADR 048](048-moderation-evidence-retention.md).
