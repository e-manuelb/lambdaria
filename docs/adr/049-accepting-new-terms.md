# 049. Accepting new terms

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

`terms_version` is stored, but `Account::needs_profile` does not read it, so raising `TERMS_VERSION` asks nobody again. M9 changes the terms. M9 Task 19 will build what follows.

## Decision

- An account whose `terms_version` is not the current one **plays as a guest** until it accepts, the same path as an unfinished profile. Nothing is lost.
- While it waits, the player may accept, download their data or delete the account.
- The server refuses to record any version but the current one.
- A banned player sees the ban first.
- A change to the privacy policy alone shows one notice, with nothing to accept. The policy is announced, not accepted.
- **Age:** 16+ stays on staging, where only invited people sign in. The final answer for players aged 16 and 17 is due before M10. This ADR does not decide it.

Alternatives that lost: none are given in the plan.

## Consequences

- **Rule:** a change to the terms raises `TERMS_VERSION`; every account is then asked again.
- The code will be in `crates/server/src/auth/`, `ws.rs` and the client's first-login and legal screens (Task 19).

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), Task 19 and question 8.
- Spec section 9. [ADR 023](023-accounts-sessions-github-login.md).
