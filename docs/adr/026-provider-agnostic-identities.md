# 026. Provider-agnostic login identities

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

ADR 023 stores the GitHub user right on the account: `accounts.github_id`
and `accounts.github_login` (migration 0001). GitHub is the only way to sign
in, and the spec keeps it that way for now, but tying the account to one
provider would make a second one (later, if the owner wants it) a schema
change of the account itself. The change is cheap while staging holds only
a few test accounts.

## Decision

- **A table of identities.** `auth_identities` (migration 0004) holds one
  row per way an account signs in: `provider` (`'github'` only, checked by
  the database), `provider_user_id` (the provider's stable id, as text),
  the current `login`, and `account_id` with `ON DELETE CASCADE`.
  `UNIQUE (provider, provider_user_id)`: one provider user, one account.
- **In the code, a `Provider` enum** (`auth/provider.rs`), never a bare
  string; `IdentityProvider::provider()` says which one a provider is. The
  login finds or creates the account through `auth_identities`, in one
  transaction with the account row. `/me` reads the login from the identity.
- **Expand-only (ADR 022).** 0004 copies every account into a GitHub
  identity and drops nothing. `github_id` and `github_login` are deprecated
  but still written (`github_id` is `NOT NULL UNIQUE`), so a rolled-back
  server keeps working.
- **The allowlist stays keyed by GitHub numeric id**, checked against the
  GitHub identity's id. Dev-login's fake users are GitHub identities with
  their negative ids, so the code has a single path.
- Rejected: a `provider` column on `accounts` (still one identity per
  account); dropping the old columns now (breaks a rollback).

## Consequences

- Adding a provider is a new `Provider` variant, a new value in the CHECK
  (a new migration) and its allowlist rule: the compiler points at every
  `match` on `Provider` that must decide.
- Until M3, every write of a GitHub login keeps `accounts.github_login` in
  step. An account an older server creates after 0004 has no identity
  until its next login; `/me` falls back to `github_login` meanwhile.
- Rule: new code reads who signed in from `auth_identities`, never from the
  deprecated columns.
- **M3 follow-up:** a cleanup migration drops `accounts.github_id` and
  `accounts.github_login`, once no running server reads them.

## Notes

- **2026-12-07, owner approved (M3 Task 22):** migration 0014 drops
  `accounts.github_id` (with its unique index `accounts_github_id_key`) and
  `accounts.github_login`. Since migration 0009 (M3 Task 4) the server
  reads and writes only `auth_identities`, which is now the single record
  of who signed in. Rollback limit: a server image from before Task 4 writes the
  columns and stops working after 0014; images from Task 4 on keep working
  (`docs/deploy.md`, Rollback).

## Links

- M2 plan, Task 8b (`docs/superpowers/plans/m2-accounts-chat.md`).
- ADR 022 (migrations), ADR 023 (accounts and the GitHub login).
