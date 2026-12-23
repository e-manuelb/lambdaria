# 048. Moderation evidence and retention

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

Today every report goes after 30 days, even one nobody read (ADR 027), and deleting an account forgets everything about who it was (ADR 028). A ban could then be escaped by deleting the account. M9 Tasks 4, 7A, 7B, 17 and 18 build it.

## Decision

| What | Kept until |
|---|---|
| Report nobody decided yet | 90 days after it was made |
| Report dismissed | 30 days after the decision |
| Report that led to a sanction | 90 days after the sanction ends |
| Report closed by a name reset | 90 days after the decision |
| Sanction and action history (no chat text) | 1 year after the sanction ends, or after the action |
| Ordinary chat message | 30 days |

- **A lifted sanction ends when it is lifted**, not on its original date.
- **Two windows are 30 days**, as long as a dismissed report is kept: the count of a reporter's dismissed reports (Task 7A) and the player's list of their own reports (Task 13).
- **These periods take effect with Task 18**, which also changes the policy. Until then the 30-day purge of ADR 027 runs, except that from Task 7B on it skips held reports.
- **Ban mark** (Task 17): when an account with an active ban is deleted, the server keeps an HMAC-SHA256 of the provider and the provider's user id, with its own key in `server_keys`. The server refuses a new sign-in with that identity until the ban ends. The mark is pseudonymous and still personal data. It is erased when the ban is lifted; one whose ban ended is not looked up, and Task 18 erases it. Mutes leave no mark. A sign-in that cannot be checked is refused. If the key's row is lost, new sign-ins are refused while a mark is in force, until the next deletion with a ban makes a new key; the older marks then match nobody. After a rollback, the older image neither leaves nor checks marks, and lifting a ban does not erase its mark: until the way back, a marked person can make a new account, and it stays; the mark of a ban lifted then is not looked up, and Task 18 erases it.
- **Export:** sanctions with kind, rule, message and dates, `is_moderator`, and a moderator's own actions by kind and time (Task 4); the category of the reports the account filed (Task 9); the appeal and when a filed report was decided (Task 13); a name reset's date and message (Task 15). It never holds the moderator, who decided an appeal, the report behind a sanction, the reporter, or the target of a moderator's action.
- **Appeal** (Task 13): deleting the account erases the text of its appeals. The sanction keeps the dates and the outcome. After a rollback, the older image does not erase the text, and nothing cleans it up on the way back: the operator runs `UPDATE sanctions SET appeal_text = NULL WHERE account_id IS NULL AND appeal_text IS NOT NULL` once the new image is back.
- **Child safety:** a report can be held for the authorities (Task 7B), by the owner only, and the purge skips it until released. Its content is then encrypted, and stays even if the reporter or the reported player deletes their account ([ADR 054](054-held-reports-encrypted.md)). A reporter's deletion still erases their other reports (ADR 028).
- **Restores** (Task 18): a list of account deletions, number and date only, kept 30 days, is replayed after restoring a backup.

**This amends ADR 027:** the 30 days for reports. **It amends ADR 028:** a deletion with an active ban leaves a mark; new tables join the export; evidence follows the table above instead of 30 days.

Alternative that lost: no mark, so that any ban lasts as long as it takes to delete the account.

## Consequences

- **Rule:** each period will be a named constant with a test, and the policy changes in the same PR.
- **Known gap, closed on 2026-12-23 by [ADR 054](054-held-reports-encrypted.md):** a held report was still lost if the reporter deleted their account. Now it stays, sealed and without the link, until the owner releases it.

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), questions 5 and 6, Tasks 4, 7A, 7B, 9, 13, 15, 17 and 18.
- [ADR 027](027-mute-block-report.md), [ADR 028](028-personal-data-export-deletion.md), [ADR 047](047-timed-sanctions.md).
