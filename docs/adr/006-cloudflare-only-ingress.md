# 006. Ingress only through Cloudflare

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

The server VM has a public IP. The repository is public, so the deploy must
not reveal how to reach the VM directly, and traffic must be encrypted all the
way to the VM.

## Decision

- The VM firewall accepts ports 80 and 443 only from Cloudflare's address
  ranges, Docker-published ports included. Access by raw IP fails on purpose;
  the API is reachable only as `api-staging.lambdaria.dev`, proxied by
  Cloudflare.
- TLS between Cloudflare and the VM is **Full (strict)**. Caddy serves a
  Cloudflare Origin CA certificate, which only Cloudflare trusts; that is
  enough because only Cloudflare reaches the VM. Caddy never asks Let's
  Encrypt for one (`auto_https disable_certs`), since an HTTP-01 challenge
  cannot work behind the proxy.
- The server container publishes no host port; only Caddy reaches it.
- The deploy connects over SSH with `StrictHostKeyChecking=yes`, against the
  host key pinned in the `STAGING_SSH_KNOWN_HOSTS` secret.

## Consequences

- **Rule:** never publish a server port on the host, and never print the VM's
  address, the account ID or any secret in code, logs or CI output. They come
  only from GitHub secrets, by name.
- Code: `deploy/staging/Caddyfile`, `deploy/staging/compose.yml` and the
  `server` job of `.github/workflows/deploy-staging.yml`.
- Replacing the certificate means updating `STAGING_ORIGIN_CERT` and
  `STAGING_ORIGIN_KEY` and re-running the deploy. The deploy checks the new
  certificate and Caddyfile with `caddy validate` before installing them
  (`deploy/staging/install.sh`, PR #11), so a bad pair is rejected and the
  running Caddy keeps the old one.

## Links

- Spec, section 12.5.
- PR #10 (staging deploy) and PR #11 (validate before reload).
- [Staging deploy notes](../deploy.md).
