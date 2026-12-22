# 046. Moderation roles

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

Spec 9 asks for a moderation panel for the owner and appointed moderators. A role gives power over other players, so nobody may get it by accident, and a removal must work at once. M9 Tasks 4, 7A, 8, 11 and 12 build it.

## Decision

- **Owner:** set by configuration. `LAMBDARIA_OWNERS` lists numeric GitHub ids, separated by commas. Empty or missing means nobody is owner. A malformed value makes the server refuse to start (Task 4). **`*` is malformed here**: in the login allowlist it means everyone, and here it would make every account an owner.
- **Moderators:** rows that the owner adds and removes in the panel (Task 8), and only adults the owner knows. The account must exist, have a finished profile and have no active ban.
- **Appointing is by GitHub login, and the server never picks between two accounts.** The server refuses, each with its own reason: a login nobody signed in with, a profile that was never finished, an active ban, an account that is a moderator already, the owner themself, and another owner. A login is only refreshed at sign-in, so after a rename on GitHub two accounts can hold the same one: that is refused too, until the renamed player signs in again. If the new holder of the login never signed in here, it still names the renamed player, so the owner must check the name shown. The first answer only shows the display name; the row is written when the owner confirms. A row left from before its account became an owner may be removed by any owner: the role comes from the configuration, so nothing is taken away.
- **The role is read from the database on every request**, so a removal works on the next one. Hiding the panel in the client (Task 11) is a courtesy; the server refuses anyway.

| Action | Moderator | Owner |
|---|---|---|
| Read and decide reports | Yes | Yes |
| Mute for up to 7 days | Yes | Yes |
| Ban for up to 30 days | Yes | Yes |
| Ban for 1 year | No | Yes |
| Lift a sanction they gave | Yes | Yes |
| Lift a sanction someone else gave | No | Yes |
| Decide appeals, appoint and remove moderators, hold reports | No | Yes |
| Act on a moderator | No | Yes |

- **Nobody acts on themself** or on the owner, with one exception: only the owner sees a report about the owner, and can only dismiss it (Task 7A). It stays in the history. A moderator does not act on another moderator.
- **A moderator never sees a report about themself**, in the queue or by id (404). The owner does see it.
- **A banned moderator loses the role** in the same transaction as the ban.

Alternatives that lost: none are given in the plan.

## Consequences

- **Rule:** every `/mod` route will check the role on the server, on that request. A database error never gives more than the account had: the panel stays shut.
- With no `LAMBDARIA_OWNERS` there is no panel.
- A moderator may report a player and then decide that report. Both the report and the decision are stored.
- The code will live in `crates/server/src/moderation/` (Tasks 4, 7A and 8).

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), question 2, Tasks 4, 7A, 8, 11 and 12.
- Spec section 9. [ADR 023](023-accounts-sessions-github-login.md), [ADR 047](047-timed-sanctions.md).
