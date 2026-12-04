# 023. Accounts, sessions and the GitHub login

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

M2 lets players sign in with GitHub (spec 9 and 12.2). The server must know
who is behind a request and a WebSocket, keep that across visits, and never
trust the client for it. The client is a page on `staging.lambdaria.dev`
and the API is `api-staging.lambdaria.dev`, so every account request is
cross-origin but same-site. QA needs to test two accounts locally without a
GitHub OAuth app, and the login must be testable without the network.

## Decision

- **Session token in a host-only cookie.** At sign-in the server draws 32
  bytes from the operating system's random source (`getrandom`) and sends
  them as 64 hex characters in `__Host-lambdaria_session`, with
  `HttpOnly; Secure; SameSite=Lax; Path=/`, no `Domain` and `Max-Age` of 30
  days (fixed, not sliding). The `__Host-` prefix makes browsers refuse the
  cookie unless it is `Secure`, on `/` and host-only, so it stays on the API
  host and staging and production sessions never mix. The cookie still
  reaches the API from the client's page because the two are same-site.
- **Only the SHA-256 is stored** (`sessions.token_hash`, `sha2`). A session
  is looked up by the hash; an expired one is refused and deleted on the
  spot, and signing in deletes the account's other expired sessions.
  `POST /auth/logout` deletes the session and clears the cookie (always
  204). `GET /me` answers the account's public fields and `needs_profile`,
  or 401.
- **`IdentityProvider` trait** with a native `async fn exchange` (no
  `async_trait` crate) and `authorize_url`. GitHub implements it in Task 7;
  `FakeProvider` (tests and the `dev-login` feature only, not in the
  release binary) maps a code, the login, to a fixed user with a negative
  id, so a fake user can never own a real GitHub account. One generic
  `sign_in` checks the allowlist, creates or refreshes the account and
  starts the session for any provider.
- **Allowlist by GitHub numeric id.** `LAMBDARIA_LOGIN_ALLOWLIST` holds ids
  separated by commas, or `*`. Unset or empty means nobody signs in (fails
  closed); guests play either way.
- **`Origin` check against `LAMBDARIA_CLIENT_ORIGIN`.** Every request other
  than `GET`, `HEAD` and `OPTIONS`, and every WebSocket upgrade, is refused
  with 403 when it carries an `Origin` header that is not exactly that
  origin. This stops cross-site request forgery and cross-site WebSocket
  hijacking, which `SameSite=Lax` alone does not cover for the WebSocket
  (same-site pages, such as another subdomain, still send the cookie).
  Browsers always send `Origin` on these requests; a request without one
  comes from a program, carries no victim's cookie, and is let through
  (tests, `curl`, monitoring). With `LAMBDARIA_CLIENT_ORIGIN` unset every
  browser origin is refused, and one line at startup says so.
- **CORS by hand on the account routes:** only the client origin gets
  `Access-Control-Allow-Origin` (that exact value) with
  `Access-Control-Allow-Credentials: true`, and its preflight is answered
  (`GET, POST`, `content-type`); every answer carries `Vary: origin`. About
  40 lines, so no `tower-http` for one rule.
- **The WebSocket joins as the account** when the upgrade carries a valid
  session and the first-login profile is done: the account's name, look and
  language. Otherwise, or if the lookup fails, the player is a guest as
  before.
- **`dev-login` Cargo feature, off by default:** `GET /auth/dev?login=<name>`
  signs a fake user in through the same `sign_in` and allowlist, then
  redirects to the client origin (204 without one). The release image is
  built without it; CI runs a named test that gets 404 from `/auth/dev`
  without the feature, and the staging deploy checks that `/auth/dev` is 404.
- Rejected: a JWT or signed cookie (cannot be revoked at logout without a
  table anyway); `rand` for tokens (more than needed: one OS read);
  `axum-extra` cookies and `tower-http` CORS (two crates for a header each);
  `async_trait` (native `async fn` in traits is stable); a sliding session
  lifetime (more writes, nothing gained yet).

## Consequences

- Rule: no token, login, name or account id is ever logged; the `Token`
  type's `Debug` prints `<redacted>`, and sign-in logs only "signed in".
- Rule: every new state-changing route is a `POST` (or another non-`GET`
  method), so the `Origin` check covers it without more code. A `GET` must
  never change state, except the local-only `/auth/dev`.
- Rule: `/auth/dev` and `FakeProvider` exist only with `--features
  dev-login`; never build an image with it.
- Local development needs `LAMBDARIA_CLIENT_ORIGIN=http://127.0.0.1:8081`
  (the `trunk serve` page), or the browser's WebSocket gets 403.
- Session rows of browsers that never come back stay until their account
  signs in again or is deleted; a periodic purge can join the daily message
  purge (Task 9).
- Code: `crates/server/src/auth/` (`session.rs`, `provider.rs`,
  `routes.rs`, `mod.rs`), `client_origin` and `login_allowlist` in
  `crates/server/src/config.rs` and `Settings`, `ws::upgrade`,
  `crates/server/tests/auth.rs`, `deploy/staging/compose.yml` and the CI and
  deploy steps that check `/auth/dev`.

## Links

- Spec 9 and 12.2; M2 plan, Task 6 and "Choices made where the spec is
  silent" 5, 6, 8 and 9 (`docs/superpowers/plans/m2-accounts-chat.md`).
- ADR 012 (guest identity), ADR 022 (PostgreSQL and migrations).
