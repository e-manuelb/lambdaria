# Staging deploy

Every commit on `main` that passes `ci` is deployed to staging by
`.github/workflows/deploy-staging.yml`:

| Part | Where | How |
|---|---|---|
| Server | `https://api-staging.lambdaria.dev` | `linux/arm64` image built on a native ARM runner, pushed to GHCR as `ghcr.io/e-manuelb/lambdaria-server:<commit SHA>`, started on the server VM with Docker Compose behind Caddy |
| Client | `https://staging.lambdaria.dev` | `trunk build --release` with `LAMBDARIA_WS_URL=wss://api-staging.lambdaria.dev/ws`, uploaded with `wrangler deploy` to the static-assets Worker `lambdaria-staging` |

The jobs run in this order: image, server, client. The client goes last so a
new client never talks to an old server. The server job ends by calling
`/health` through Cloudflare and fails unless it answers `"protocol":1`.

## Request path

```
browser ──HTTPS/WSS──▶ Cloudflare proxy ──HTTPS (Full strict)──▶ VM :443 Caddy ──HTTP──▶ server :8080
```

- The VM firewall accepts ports 80 and 443 only from Cloudflare, so the
  server is reachable only through `api-staging.lambdaria.dev`, never by IP.
- Caddy serves a **Cloudflare Origin CA certificate**. Only Cloudflare trusts
  it, which is enough because only Cloudflare can reach the VM. Caddy never
  asks Let's Encrypt for a certificate (`auto_https disable_certs`).
- The server container is not published on any host port; only Caddy reaches
  it, on the Compose network.

## GitHub secrets

Names only; the owner sets the values in the repository settings
(Settings › Secrets and variables › Actions).

| Secret | Used by | Contents |
|---|---|---|
| `CLOUDFLARE_API_TOKEN` | client job | API token with Workers Scripts Edit (plus Pages Edit, and DNS Edit and Zone Read on `lambdaria.dev`) |
| `CLOUDFLARE_ACCOUNT_ID` | client job | Cloudflare account ID |
| `STAGING_SSH_HOST` | server job | public IP of the server VM (an IP, not a DNS name: secrets are masked in logs, but an IP resolved from a name would not be) |
| `STAGING_SSH_USER` | server job | `deploy` |
| `STAGING_SSH_KEY` | server job | private SSH key of the `deploy` user |
| `STAGING_SSH_KNOWN_HOSTS` | server job | the VM's SSH host key line, so the job connects with `StrictHostKeyChecking=yes` |
| `STAGING_ORIGIN_CERT` | server job | Cloudflare Origin CA certificate for `api-staging.lambdaria.dev` (PEM) |
| `STAGING_ORIGIN_KEY` | server job | private key of that certificate (PEM) |

GHCR needs no secret: the image job pushes with its own `GITHUB_TOKEN`
(`packages: write`). The server job logs the VM in to `ghcr.io` with its own
short-lived `GITHUB_TOKEN` (`packages: read`), pulls, and logs out again, so
the package can stay private and no credential is left on the VM.

### Creating `STAGING_SSH_KNOWN_HOSTS`

From a machine that already trusts the VM, copy the VM's `ssh-ed25519` line
from `~/.ssh/known_hosts`, or run once and check the fingerprint against the
VM's console:

```sh
ssh-keyscan -t ed25519 <vm address>
```

Paste the whole output line as the secret's value.

### Creating the origin certificate

1. Cloudflare dashboard › `lambdaria.dev` › SSL/TLS › Origin Server ›
   Create Certificate.
2. Let Cloudflare generate the private key (RSA 2048), hostname
   `api-staging.lambdaria.dev`, validity 15 years.
3. Save the certificate as `STAGING_ORIGIN_CERT` and the private key as
   `STAGING_ORIGIN_KEY`. Cloudflare shows the key only once.

Each deploy writes them to `/opt/lambdaria/certs/` (directory mode 700, files
mode 600), then reloads Caddy so it picks up any change. To replace them,
update the two secrets and re-run the latest deploy.

## DNS records (Cloudflare, zone `lambdaria.dev`)

| Name | Type | Target | Proxy |
|---|---|---|---|
| `api-staging` | A | the server VM's public IPv4 | Proxied |
| `staging` | Worker custom domain | Worker `lambdaria-staging` | (managed by Cloudflare) |

Zone settings: SSL/TLS mode **Full (strict)** and **Always Use HTTPS** on.

The custom domain is attached to the Worker in the dashboard, not in
`crates/client/wrangler.toml`, so `wrangler deploy` uploads new files without
touching it. `workers_dev` and `preview_urls` stay `false`: those URLs would
expose the account name.

## Files on the VM (`/opt/lambdaria`, owned by `deploy`)

| File | Written by |
|---|---|
| `compose.yml`, `Caddyfile` | each deploy, copied from `deploy/staging/` |
| `.env` | each deploy: `IMAGE_TAG=<commit SHA>` |
| `certs/origin.pem`, `certs/origin-key.pem` | each deploy, from the secrets |

Unused images older than 14 days are pruned after each deploy; newer ones stay
on the VM for a fast rollback.

## Rollback

**Preferred: re-run an older deploy.** Actions › deploy-staging › open the run
of the last good commit › Re-run all jobs. It deploys that run's commit again,
server and client, with fresh credentials.

**Manual, server only** (the image must still be on the VM or in GHCR):

```sh
ssh deploy@<vm address>
cd /opt/lambdaria
docker image ls ghcr.io/e-manuelb/lambdaria-server   # pick the previous tag
printf 'IMAGE_TAG=%s\n' <previous commit SHA> > .env
docker compose up -d
```

If the image is no longer on the VM, use the re-run instead: pulling a private
GHCR image needs the workflow's token.

## Checking a deploy

```sh
curl https://api-staging.lambdaria.dev/health
# {"protocol":1,"status":"ok","version":"0.1.0"}
```

Then open https://staging.lambdaria.dev: with the browser in Portuguese the
status line reads "Conectado (protocolo 1)".

## Building the server image locally

```sh
docker build --platform linux/arm64 -f crates/server/Dockerfile -t lambdaria-server .
docker run --rm -p 8080:8080 lambdaria-server
curl localhost:8080/health
```
