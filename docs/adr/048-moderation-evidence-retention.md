# 048. Moderation evidence and retention

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

Before M9, every report went after 30 days, even one nobody read (ADR 027), and deleting an account forgot everything about who it was (ADR 028). A ban could then be escaped by deleting the account. M9 Tasks 4, 7A, 7B, 17 and 18 changed that.

## Decision

| What | Kept until |
|---|---|
| Report nobody decided yet | 90 days after it was made |
| Report dismissed | 30 days after the decision |
| Report that led to a sanction | 90 days after the sanction ends |
| Report closed by a name reset, or in any other way without a sanction | 90 days after the decision |
| Sanction and action history (no chat text) | 1 year after the sanction ends, or after the action |
| Ordinary chat message | 30 days |
| Session | until it expires |
| Ban mark | until the ban ends or is lifted |
| Line of the list of deleted accounts | 30 days, as long as a backup |

- **A lifted sanction ends when it is lifted**, not on its original date.
- **Two windows are 30 days**, as long as a dismissed report is kept: the count of a reporter's dismissed reports (Task 7A) and the player's list of their own reports (Task 13).
- **One job applies all of them** (Task 18, `retention.rs`): at start and then every hour, one rule after another, each in small transactions with a time limit. A rule that fails does not stop the next. A row somebody has locked waits for the next hour.
- **With several sanctions,** a report counts from the last one to end. The link is on the sanction, so it counts even if the sanctioned account is gone.
- **An entry of the history that names a sanction stays as long as it does,** and the sanction goes after its last entry.
- **A hold and its release change no date:** a released report past its period goes with the next run.
- **Ban mark** (Task 17): when an account with an active ban is deleted, the server keeps an HMAC-SHA256 of the provider and the provider's user id, with its own key in `server_keys`. The server refuses a new sign-in with that identity until the ban ends. The mark is pseudonymous and still personal data. It is erased when the ban is lifted; one whose ban ended is not looked up, and the job erases it. Mutes leave no mark. A sign-in that cannot be checked, or not within the time limit of a sign-in (2 seconds for each statement), is refused. If the key's row is lost, new sign-ins are refused while a mark is in force, until the next deletion with a ban makes a new key; the older marks then match nobody. After a rollback, the older image neither leaves nor checks marks, and lifting a ban does not erase its mark: until the way back, a marked person can make a new account, and it stays; the mark of a ban lifted then is not looked up, and the job erases it.
- **Export:** sanctions with kind, rule, message and dates, `is_moderator`, and a moderator's own actions by kind and time (Task 4); the category of the reports the account filed (Task 9); the appeal and when a filed report was decided (Task 13); a name reset's date and message (Task 15). It never holds the moderator, who decided an appeal, the report behind a sanction, the reporter, or the target of a moderator's action.
- **Appeal** (Task 13): deleting the account erases the text of its appeals. The sanction keeps the dates and the outcome. After a rollback, the older image does not erase the text, and nothing cleans it up on the way back: the operator runs `UPDATE sanctions SET appeal_text = NULL WHERE account_id IS NULL AND appeal_text IS NOT NULL` once the new image is back.
- **Child safety:** a report can be held for the authorities (Task 7B), by the owner only, and the job skips it until released. Its content is then encrypted, and stays even if the reporter or the reported player deletes their account ([ADR 054](054-held-reports-encrypted.md)). A reporter's deletion still erases their other reports (ADR 028).
- **Restores** (Task 18): deleting an account writes its number and the date in `account_deletions`, in the same transaction. After a restore the operator runs `replay-deletions` with that list, then `run-retention`, and only then opens the game ([deploy.md](../deploy.md#replacing-the-live-data-with-a-backup)).
  - The replay is the same deletion as the player's own. It never deletes an account made after the listed date: a restored database gives old numbers out again.
  - It first stores the list, with its dates, and moves the next account number past it. So a second restore still knows the list, and running it twice changes nothing.
  - Only deletions are replayed. What else comes back is in deploy.md.

**This amends ADR 027:** the 30 days for reports. **It amends ADR 028:** a deletion with an active ban leaves a mark; new tables join the export; evidence follows the table above instead of 30 days; `account_deletions` names no living account, so it has no foreign key and is not in the export.

Alternative that lost: no mark, so that any ban lasts as long as it takes to delete the account.

## Consequences

- **Rule:** each period is a named constant in `retention.rs` with a test, and the policy changes in the same PR. A test compares the two.
- **Rollback:** an older image deletes reports after 30 days again and writes no line in `account_deletions`. Deletions made during it are missing from a later replay.
- **Known gap, closed on 2026-12-23 by [ADR 054](054-held-reports-encrypted.md):** a held report was still lost if the reporter deleted their account. Now it stays, sealed and without the link, until the owner releases it.

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), questions 5 and 6, Tasks 4, 7A, 7B, 9, 13, 15, 17 and 18.
- [ADR 027](027-mute-block-report.md), [ADR 028](028-personal-data-export-deletion.md), [ADR 047](047-timed-sanctions.md).
