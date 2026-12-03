# 007. Client on a static-assets Worker

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

The client is a set of static files (HTML, JavaScript and WebAssembly) built
by Trunk. They need cheap, fast hosting on a subdomain of `lambdaria.dev`.

## Decision

- The client is served by a Cloudflare Worker with only static assets
  (Cloudflare's successor to Pages), free of charge. Staging is the Worker
  `lambdaria-staging` on `staging.lambdaria.dev`.
- The custom domain is attached in the Cloudflare dashboard, not in
  `wrangler.toml`.
- `workers_dev` and `preview_urls` are both `false`: those URLs would expose
  the account name.
- Cloudflare Pages was the first plan and was replaced by the Worker.

## Consequences

- **Rule:** keep `workers_dev = false` and `preview_urls = false` in
  `crates/client/wrangler.toml`.
- The `client` job of `.github/workflows/deploy-staging.yml` runs
  `trunk build --release` with `LAMBDARIA_WS_URL` set, then
  `wrangler deploy`. It runs after the server job, so a new client never
  talks to an old server.
- Everything in `crates/client/dist/` is published, so nothing private may
  end up there.

## Links

- Spec, section 12.5.
- PR #8 (static-assets Worker instead of Pages) and PR #10 (staging deploy).
- [Staging deploy notes](../deploy.md).
