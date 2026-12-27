# 058. Duel rating

- **Status:** Accepted (what is stored: by the owner on 2026-12-22; the rest by the Tech Lead under the owner's delegation, on 2026-12-22 and 2026-12-24, open to the owner's review)
- **Date:** 2026-12-24

## Context

The queue matches players by similar rating, and the spec proposes a simple Elo. A rating is personal data, so what is kept has to be small and stated.

## Decision

- **Elo:** start at 1200, K = 32, never below 100. At the floor the loser stays at 100 and the winner still gains the full amount.
- **Only queue duels count,** so nobody can gain points with a friend's help. A forfeit counts as a win for the other; a cancelled duel changes nothing.
- **The number is not shown in the game;** it only finds a fair opponent. It appears in "Download my data".
- **Stored per account:** the rating and how many queue duels were won, drawn and lost. No list of duels, no opponent, no answers.
- **For how long:** until the account is deleted.

Alternatives that lost:

- A list of duels, which the spec first had among the stored data: more personal data than the queue needs.
- A shown rating or a ranking of it: seasons and leagues are out of M6.

## Consequences

- **Rule:** nothing else about a duel is stored. Invited duels store nothing.
- A finished queue duel updates both rows in one transaction, or neither.
- The points won and lost differ only at the floor.
- The privacy policy gets one line about it, so the task that stores the rating waits for the owner's merge. Until then every rating is 1200.
- Build results never change it ([ADR 045](045-build-results-never-competitive.md)).

## Links

- Spec, sections 8.4 and 12.
- [M6 plan](../superpowers/plans/m6-duel.md), Task 13.
- ADRs [028](028-personal-data-export-deletion.md), [056](056-duel-rules-and-questions.md), [057](057-duel-task-found-by-account.md).
