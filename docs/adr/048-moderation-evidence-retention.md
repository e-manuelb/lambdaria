# 048. Moderation evidence and retention

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

Today every report goes after 30 days, even one nobody read (ADR 027), and deleting an account forgets everything about who it was (ADR 028). A ban could then be escaped by deleting the account. Nothing here is built yet: M9 Tasks 4, 7, 17 and 18 will build it.

## Decision

| What | Kept until |
|---|---|
| Report nobody decided yet | 90 days after it was made |
| Report dismissed | 30 days after the decision |
| Report that led to a sanction | 90 days after the sanction ends |
| Sanction and action history (no chat text) | 1 year after the sanction ends, or after the action |
| Ordinary chat message | 30 days |

- **These periods take effect with Task 18**, which also changes the policy. Until then the 30-day purge of ADR 027 runs, except that from Task 7 on it skips held reports.
- **Ban mark** (Task 17): when an account with an active ban is deleted, the server keeps an HMAC-SHA256 of the provider and the provider's user id, with its own key in `server_keys`. It refuses the sign-in until then. The mark is pseudonymous and still personal data. It is erased when the ban ends or is lifted. Mutes leave no mark.
- **Export** (Task 4): sanctions with kind, rule, message and dates, the appeal (Task 13), `is_moderator`, and a moderator's own actions by kind and time. It hides the moderator, the reporter, that a report about the account exists, and the target of a moderator's action.
- **Child safety:** a report can be held for the authorities (Task 7), by the owner only, and the purge skips it until released. A reporter's deletion still erases their reports (ADR 028).
- **Restores** (Task 18): a list of account deletions, number and date only, kept 30 days, is replayed after restoring a backup.

**This amends ADR 027:** the 30 days for reports. **It amends ADR 028:** a deletion with an active ban leaves a mark; new tables join the export; evidence no longer goes at 30 days.

Alternative that lost: no mark, so that any ban lasts as long as it takes to delete the account.

## Consequences

- **Rule:** each period will be a named constant with a test, and the policy changes in the same PR.
- **Known gap, open:** the table gives no period for a report closed by a name reset, which has no sanction. It must be settled before Task 18.

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), questions 5 and 6, Tasks 4, 7, 17 and 18.
- [ADR 027](027-mute-block-report.md), [ADR 028](028-personal-data-export-deletion.md), [ADR 047](047-timed-sanctions.md).
