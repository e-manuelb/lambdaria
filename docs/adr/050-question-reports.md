# 050. Question reports

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

M3 left a "report this question" button for M9. The assessment is private (ADR 004), so a report must not copy or reveal an answer. Nothing here is built yet: M9 Tasks 22 to 24 will build it.

## Decision

- A report stores the question's id, a category (`wrong_answer`, `unclear`, `typo`, `other`) and an optional text of up to 300 characters. **Never an answer**, and the server never says whether the reporter is right.
- **The exact id fields are left to Task 22**, which completes this ADR and says who reads and closes these reports (moderators, or only the owner).
- Accounts only. The server checks that the question exists.
- One open report per account and question; 10 per hour, counted apart from player reports.
- The panel shows the question's id, a count and the texts, without names.
- A report is the account's own data: `ON DELETE CASCADE`, and in the export.
- Purged 90 days after closing, or a year after sending.
- The button appears only after the answer, and not for guests (Task 24).

Alternatives that lost: none are given in the plan.

## Consequences

- **Rule:** no response about a question report may carry an answer.
- **The slice can be cut** without touching the rest of M9.

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), question 10, Tasks 22 to 24.
- Spec section 7.3. [ADR 004](004-assessment-in-private-repo.md), [ADR 028](028-personal-data-export-deletion.md).
