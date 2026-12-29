# Staging deploy

Every commit on `main` that passes `ci` is deployed to staging by
`.github/workflows/deploy-staging.yml`:

| Part | Where | How |
|---|---|---|
| Server | `https://api-staging.lambdaria.dev` | `linux/arm64` image built on a native ARM runner, pushed to GHCR as `ghcr.io/e-manuelb/lambdaria-server:<commit SHA>`, started on the server VM with Docker Compose behind Caddy |
| Database | the server VM, Compose network only | PostgreSQL (`postgres:18.4-alpine`, pinned by digest, as in CI) in the same Docker Compose, data in the named volume `lambdaria_db_data` (ADR 022) |
| Client | `https://staging.lambdaria.dev` | `trunk build --release` with `LAMBDARIA_WS_URL=wss://api-staging.lambdaria.dev/ws`, uploaded with `wrangler deploy` to the static-assets Worker `lambdaria-staging` |

The client's `dist/` also carries two files that Trunk copies from
`crates/client/` and Wrangler reads instead of publishing:
`.assetsignore` (keeps Trunk's `.trunk-lock` out of the upload) and `_headers`
(the hashed `.wasm` and `.js`, the hashed `.css` in `/styles/*` and the fonts,
`/fonts/*.woff2`, are cached for a year as `immutable`; the page itself is
`no-cache`, so a deploy shows up on the next load).

`dist/` holds four programs: the game (`lambdaria-client-<hash>.js` and its
`.wasm`), which the page loads; the moderation panel
(`moderation/moderation.js` and `moderation/moderation_bg.wasm`), which the
game downloads only when a moderator opens it; the project panel
(`project/project.js` and `project/project_bg.wasm`), which it downloads when a
player opens Project, Bench or On call; and the windows of a group
(`group/group.js` and `group/group_bg.wasm`), which it downloads when the first
of them opens. The panels' files have no hash in their names, so
`/moderation/*`, `/project/*` and `/group/*` are `no-cache`: the browser asks
before each use. A page that was open during a deploy can meet a newer panel;
it notices when their messages have another version and asks for a reload.

The jobs run in this order: image, server, client. The client goes last so a
new client never talks to an old server. The image job retries a failed push
(3 attempts), but not the build. Before the server job restarts the
server, it imports the lesson content (and the quiz, once it can read it)
with the new image; a failed import stops the deploy there (see "Content and
the quiz"). The server job ends by calling `/health` through Cloudflare and
fails unless its `"protocol"` is the `PROTOCOL_VERSION` of the commit being
deployed and its `"content"` is `"ok"` or `"lessons-only"`. A rollback must roll back
the client too: a client never talks to an older server.

## Request path

```
browser ──HTTPS/WSS──▶ Cloudflare proxy ──HTTPS (Full strict)──▶ VM :443 Caddy ──HTTP──▶ server :8080
                                                                                              │
                                                                                              ▼
                                                                                    PostgreSQL db :5432
```

- The VM firewall accepts ports 80 and 443 only from Cloudflare, so the
  server is reachable only through `api-staging.lambdaria.dev`, never by IP.
- Caddy serves a **Cloudflare Origin CA certificate**. Only Cloudflare trusts
  it, which is enough because only Cloudflare can reach the VM. Caddy never
  asks Let's Encrypt for a certificate (`auto_https disable_certs`).
- The server container is not published on any host port; only Caddy reaches
  it, on the Compose network.
- The database is not published either: only the server reaches it, as
  `db:5432` on the Compose network. The server starts only once the
  database's healthcheck (`pg_isready`) passes, and runs its migrations
  before it listens.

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
| `STAGING_GITHUB_CLIENT_ID` | server job | client ID of the staging GitHub OAuth app |
| `STAGING_GITHUB_CLIENT_SECRET` | server job | client secret of that OAuth app |
| `STAGING_LOGIN_ALLOWLIST` | server job | who may sign in: GitHub numeric ids separated by commas, or `*` for everyone; empty means nobody |
| `STAGING_OWNERS` | server job | optional: who owns the server in moderation, as GitHub numeric ids separated by commas (no `*`); missing or empty means nobody |
| `STAGING_HOLD_KEYS` | server job | optional: the keys that encrypt held reports, 64 hex digits each, separated by commas; missing or empty means no report can be held (see [The key of held reports](#the-key-of-held-reports)) |
| `STAGING_R2_ACCOUNT_ID` | server job | Cloudflare account ID that owns the backup bucket (part of the R2 endpoint) |
| `STAGING_R2_ACCESS_KEY_ID` | server job | access key ID of the R2 API token (Object Read & Write, limited to the backup bucket) |
| `STAGING_R2_SECRET_ACCESS_KEY` | server job | secret access key of that token |
| `STAGING_R2_BUCKET` | server job | `lambdaria-staging-backups` |

GHCR needs no secret: the image job pushes with its own `GITHUB_TOKEN`
(`packages: write`). The package `ghcr.io/e-manuelb/lambdaria-server` is
**public**, like the repository: the image holds only the open-source server
binary, and anyone can pull it without logging in. The server job still logs
the VM in to `ghcr.io` with its own short-lived `GITHUB_TOKEN`
(`packages: read`), pulls, and logs out again, so the deploy would keep
working if the package were made private, and no credential is left on the
VM.

### The key of held reports

A serious report the owner holds is encrypted with a key that is in neither
the database nor the repository (ADR 054). Only the owner makes it, once, on
their own computer:

1. Run `openssl rand -hex 32`. It prints the key: 64 hex digits. Do not paste
   it in a chat, an issue or a commit.
2. **Save it in a password manager first.** GitHub never shows a secret
   again, and the copy on the VM goes with the VM. If every copy is lost,
   the held reports can never be read again, by anyone.
3. Add it as the repository secret `STAGING_HOLD_KEYS` (Settings › Secrets
   and variables › Actions).
4. [Re-run the last green deploy](#re-running-a-deploy), or wait for the next one.

**To change the key,** make a new one the same way, save it, and set the
secret to `<new key>,<old key>`: the new one encrypts from then on and the
old one still opens what it encrypted. Keep the old one, in the secret and in
the password manager, for as long as a report held with it exists.

**If the key may have leaked,** change it, and then release and hold again
each held report, which encrypts it with the new key. Two kinds
of report must not be done this way, and stay with the old encryption:

- one whose reporter deleted their account: releasing it deletes it;
- one with anybody else in it who deleted their account or changed their name.
  Only the encrypted copy has the name they used; a release drops it, and the
  new hold takes the names of that day, or none for a deleted account.

One past its period (ADR 048) must be held again right after its release: the
next hourly run of the retention job deletes it.
Backups made before keep the old encryption for up to 30 days.

### The staging OAuth app

Sign-in on staging uses the GitHub OAuth app "Lambdaria (staging)", with
Device Flow off and:

- Homepage URL: `https://staging.lambdaria.dev`
- Authorization callback URL:
  `https://api-staging.lambdaria.dev/auth/github/callback`

The server does not send a `redirect_uri`, so GitHub always uses that
callback URL. Its client ID and secret, and the allowlist, are the three
`STAGING_GITHUB_*` and `STAGING_LOGIN_ALLOWLIST` secrets above. Each deploy
writes them, `STAGING_OWNERS` and `STAGING_HOLD_KEYS` to `server.env` on the VM, on stdin only,
never in the log; a value with an unexpected character (a newline, `$`,
quotes, an allowlist or owners entry that is not a number, or a hold key
that is not 64 hex digits) stops the
deploy before anything changes on the VM, with an error that names the
secret, not the value. So does an allowlist or owner id above
9223372036854775807, the largest the server reads. So does a list of more
than 1000 ids, a client ID of more than 64 characters or a client secret of
more than 128. The four `STAGING_R2_*`
values are checked in the same step, before anything is sent to the VM
(tested by `.github/scripts/deploy-settings-test.sh`).

If the client ID or the secret is missing, the server runs with login
unavailable: `/me` reports `login_available:false` and guests still play.
A changed secret takes effect on the next deploy, or when you
[re-run the last green one](#re-running-a-deploy).

#### Re-running a deploy

Actions › deploy-staging › the last **green** run › Re-run all jobs. The newest
run is often a `skipped` one, and re-running it does nothing (see
[Which commit is published](#which-commit-is-published)). Afterwards, check that
the three jobs ran.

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

### Rotating the certificate (or changing the Caddyfile)

Update the two secrets and [re-run the last green deploy](#re-running-a-deploy). Each deploy:

1. uploads the certificate, the key, `compose.yml`, the `Caddyfile`,
   `backup.sh`, `server.env` and `backup.env` to `/opt/lambdaria/.incoming/`
   (created with `umask 077`, so the directories are mode 700 and the PEM
   files and the two `.env` files mode 600);
2. runs `install.sh`, which creates `db.env` if it is missing (see
   [The database](#the-database)) and asks Caddy to load the new `Caddyfile` with the
   new certificate and key in a throwaway container (`caddy validate`, no
   network);
3. only if Caddy accepts them, moves the files into place (`mv` on the same
   filesystem; the certificate and key move together as one directory, and
   the previous pair is put back if that fails), then runs
   `docker compose up -d server db caddy` and reloads Caddy (the backup
   services start afterwards, see "Backups"). A reload keeps the running
   Caddy serving, so a certificate or `Caddyfile` change has no downtime.
   `up -d` recreates Caddy, with a short interruption, only when its service
   in `compose.yml` changes (a new image, mounts or log options).

If the certificate and key don't match, either file is not valid PEM, or the
`Caddyfile` has an error, the deploy fails at "Validate and install the
configuration" with Caddy's error message (never the file contents).
Nothing in place changes, `.incoming/` is removed, and the running Caddy keeps
serving the previous certificate. Fix the secrets and re-run the deploy.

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
| `compose.yml` | each deploy, from `deploy/staging/`, after validation |
| `caddy/Caddyfile` | each deploy, from `deploy/staging/`, after validation; `caddy/` is mounted at `/etc/caddy` |
| `caddy/certs/origin.pem`, `caddy/certs/origin-key.pem` | each deploy, from the secrets, after validation (directory mode 700, files mode 600) |
| `install.sh` | each deploy, from `deploy/staging/` |
| `backup/backup.sh` | each deploy, from `deploy/staging/`, after validation; `backup/` is mounted read-only in the backup service (mode 644: no secret in it) |
| `backup.env` | each deploy, from the four `STAGING_R2_*` secrets, after validation (mode 600: `BACKUP_R2_ACCOUNT_ID`, `BACKUP_R2_ACCESS_KEY_ID`, `BACKUP_R2_SECRET_ACCESS_KEY`, `BACKUP_R2_BUCKET`) |
| `.env` | each deploy: `IMAGE_TAG=<commit SHA>` |
| `server.env` | each deploy, from the secrets `STAGING_GITHUB_CLIENT_ID`, `STAGING_GITHUB_CLIENT_SECRET`, `STAGING_LOGIN_ALLOWLIST`, `STAGING_OWNERS` and `STAGING_HOLD_KEYS` plus the two fixed values below, after validation (mode 600) |
| `db.env` | `install.sh`, **once**, on the first deploy with the database; never overwritten (mode 600: `POSTGRES_USER`, `POSTGRES_DB`, `POSTGRES_PASSWORD`, `DATABASE_URL`) |
| `quiz-key` | `install.sh`, **once**, on the first deploy with the content import; never overwritten (mode 600). The private half of the quiz deploy key; it never leaves the VM and is never printed |
| `quiz-key.pub` | `install.sh`, together with `quiz-key` (mode 644). The public half, printed by each deploy |
| `quiz/` | `fetch-quiz.sh`, on each deploy: a clone of `e-manuelb/lambdaria-quiz` `main` (or an older commit of it, see "Which commit is published"), mounted read-only at `/quiz` in the import. Empty until the deploy key is authorized |
| `fetch-quiz.sh` | each deploy, from `deploy/staging/`, after validation (mode 755) |
| `github_known_hosts` | each deploy, from `deploy/staging/`, after validation (mode 644): GitHub's published SSH host keys, the only ones `fetch-quiz.sh` accepts |

The database data is not a file here but the Docker volume
`lambdaria_db_data`.

`.incoming/` exists only during a deploy. Before this layout, the
`Caddyfile` and `certs/` sat directly in `/opt/lambdaria`; the first deploy
with `install.sh` removes them.

After a deploy passes its checks, the VM keeps these
`ghcr.io/e-manuelb/lambdaria-server` images and removes the tags of the others:

- the 10 newest (by build date);
- the one in use;
- the previous one: the `IMAGE_TAG` that `.env` had before the deploy.

The cleanup only removes local tags (`docker rmi` without `-f`): nothing is
deleted on GHCR, and images with other names and volumes are left alone, so
old images of the other services stay until removed by hand. The cleanup has
its own time limit: 120 seconds for the script on the VM, and 150 seconds for
the SSH connection that runs it. If it fails or runs past a limit, the deploy
only warns and goes on to the client; the images that are left are picked up
by a later deploy.

## The database

PostgreSQL runs next to the server in the same Compose stack (ADR 022).

- **Password.** `install.sh` creates `/opt/lambdaria/db.env` the first time
  it runs without one, with `umask 077` (mode 600): a random
  `POSTGRES_PASSWORD` (32 bytes from `/dev/urandom`, as hex) and the matching
  `DATABASE_URL` for the server (`postgres://lambdaria:…@db:5432/lambdaria`).
  It never prints the password and never overwrites the file. The password
  is generated on the VM and never leaves it: it is not a GitHub secret,
  and no one needs to know it.
- **Data.** The volume `lambdaria_db_data` survives every deploy:
  `docker compose up -d --remove-orphans ...` removes containers, never
  volumes. Never run `docker compose down -v` or `docker volume rm` on the
  VM: that deletes the data.
- **The two stay in step.** PostgreSQL reads `POSTGRES_PASSWORD` only on its
  first start, when the volume is empty, and keeps it in the data. If
  `db.env` were lost while the volume remains, a new password would not
  match and the server could not connect (`/health` says `"db":"error"`).
  Keep the file; to recover, set the database user's password to the one in
  a new `db.env` (`docker compose exec db psql -U lambdaria -c '\password'`)
  by hand. An empty `db.env` stops the deploy at "Validate and install the
  configuration" instead of being replaced.
- **Don't print it.** `docker compose config` (without `--images`) prints
  the values from `db.env` (and `server.env`); neither the workflow nor `install.sh` runs it.
- **Migrations are expand-only within M2:** a migration only adds tables,
  columns or indexes, and a migration file is never edited after merge.
  The previous server image then still runs on the newer schema.

## Content and the quiz

The lesson content and the private quiz reach staging by two different
paths (ADR 029):

- **The content** (`content/`, public) is in the server image, at
  `/content`. `.dockerignore` lets in only `content/` besides the Rust
  sources, and nothing under it whose name contains `quiz` or starts with
  a dot.
- **The quiz** (`e-manuelb/lambdaria-quiz`, private: answers, hints, traps)
  is never in the image, which is public on GHCR. The VM keeps its own
  read-only clone in `/opt/lambdaria/quiz`, fetched with a deploy key that
  the VM generated itself. No GitHub token for the quiz exists anywhere.

### The quiz deploy key

`install.sh` creates `quiz-key` and `quiz-key.pub` once, if `quiz-key` is
missing: `ssh-keygen -t ed25519 -N ''` (comment `lambdaria-staging-quiz`)
inside the pinned `alpine/git` image, with `umask 077` and no network. It
never prints the private key and never replaces an existing one. A
`quiz-key` that exists but is empty, or without `quiz-key.pub`, stops the
deploy at "Validate and install the configuration".

Each deploy prints the public key and its fingerprint in the step "Show the
quiz deploy key (public)". To authorize it, once (M3 Task 21):

1. Copy the `ssh-ed25519 … lambdaria-staging-quiz` line from that step of
   the latest deploy run.
2. On GitHub: `e-manuelb/lambdaria-quiz` › Settings › Deploy keys › Add
   deploy key. Title `lambdaria-staging`, the line above, **"Allow write
   access" unchecked**.
3. The next deploy clones the quiz and imports it; `/health` then says
   `"content":"ok"`.

Until then, `fetch-quiz.sh` prints one warning ("The quiz deploy key is not
authorized …"), leaves `quiz/` empty and succeeds, and staging runs with
lessons only (`"content":"lessons-only"`; study sessions answer
"assessment unavailable").

To replace the key (for example if the VM is rebuilt or the key leaked):
remove its deploy key on GitHub, `rm /opt/lambdaria/quiz-key
/opt/lambdaria/quiz-key.pub` on the VM, run a deploy (a new key is made and
printed) and authorize the new public key as above.

### Fetching the quiz

`fetch-quiz.sh` runs `git` in `alpine/git` pinned by digest (the same image
as the key), with the key and `github_known_hosts` mounted read-only and
`StrictHostKeyChecking=yes`: a GitHub host key other than the published ones
stops the fetch and fails the deploy. The first time it clones `main` into a
temporary directory and copies it into `quiz/` only when the clone
succeeded; after that it runs `git fetch origin main`, `git reset --hard
origin/main` and `git clean -ffdx`. With `QUIZ_BEFORE` set, it then resets
to the newest commit of `main` not after that time. The files belong
to the `deploy` user and are readable by the import (uid 10001 in the image).

If GitHub rotates a host key, the fetch fails with "REMOTE HOST
IDENTIFICATION HAS CHANGED": check the new key against GitHub's published
fingerprints and update `deploy/staging/github_known_hosts` (its header says
how). If `quiz/` holds files but is not a clone, the script stops; empty it
by hand (`rm -rf /opt/lambdaria/quiz/* /opt/lambdaria/quiz/.[!.]*`) and run
the deploy again.

### The import step

In "Pull, import the content and restart", after `docker compose pull`, the
deploy runs:

```sh
docker compose run --rm --no-TTY import
# = lambdaria-server import --content /content --quiz /quiz, with db.env
```

`import` is a Compose service under the `import` profile: the new server
image, `db.env` for `DATABASE_URL` and `./quiz` mounted read-only. The
profile keeps it out of `up`; `docker compose up -d server db caddy` runs
only after the import succeeded. The import checks both trees and writes a
new content version in one transaction, active only if every check passes;
the same trees twice are a no-op; two versions are kept. Its log has counts
and digests only, never content or quiz text. If it fails, the deploy fails
**before the server restarts**: staging keeps its previous image and its
active content version. The database container may already have
been recreated by then (see "Container logs").

One case does not fail it: a quiz master or boss whose public folder is not
in `content/` yet (its quiz pull request merged before the public one, and
this deploy runs an older public commit). The import skips it with a
warning in the log that names its quiz path and key; it is not served or
counted until the deploy that brings its public folder. Every other check
error still stops the deploy. `check-quiz` in the quiz CI still treats such
an entry as an error (ADR 029).

### Which commit is published

deploy-staging runs once for every `ci` run on `main`, and deploys the
commit that run tested. Merges come faster than `ci` finishes, so by then
`main` has usually moved on; the run publishes its commit anyway. In the
`server` job, before anything on the VM changes,
`.github/scripts/deploy-gate.sh` reads the published commit (the image tag of
the server container on the VM) and allows the commit only if it is that
commit or a descendant of it. So staging never goes back, and every published
commit has a green `ci`.

**The quiz matches the commit.** If the commit is the head of `main`, the
deploy fetches the newest quiz `main`. If `main` has moved on, it fetches the
newest quiz commit not after the commit time of the deployed commit
(`QUIZ_BEFORE`). Content pairs merge quiz first, so that quiz holds the pair
of the deployed content and not those merged later. This is a time rule, not
a recorded pairing: a quiz merged before the deployed commit whose public
pull request merged after it is still included. A new master or boss is then
skipped by the import; any other mismatch makes the import refuse, the run
fails, and staging keeps what it had until the next green commit.

**A run that publishes nothing is never green:**

| Run shows | Why |
|---|---|
| skipped | the `ci` run did not succeed, or was not for a push to this repository (a fork's run, for one) |
| cancelled | a newer run replaced it while it waited in the queue |
| failed, "Not published: ..." | the commit is older than the published one, or the published commit or the head of `main` could not be read |
| failed, another step | the deploy itself failed |

The client job checks again, right before the upload, that the server still
runs its commit, so "Re-run failed jobs" on an old run cannot publish an old
client. If the VM has no server container (a new or rebuilt VM), only the
head of `main` is published: re-run its deploy.

**How often staging updates.** `ci` and deploy-staging each use a GitHub
concurrency group, which holds one running and one waiting run; a newer run
replaces the waiting one. With merges every 10 minutes, `ci` on `main` still
runs one commit after another, so a result arrives about every `ci` duration
(22 to 35 minutes), and each green one is published a few minutes later,
within the hour. Only green runs for a push to this repository enter the
deploy queue; every other run uses its own group, so it never replaces a
waiting deploy. A `ci` run that fails delays staging by
one more run.

The gate's tests (`.github/scripts/deploy-gate-test.sh`, with a fake `ssh`
and `git ls-remote`) run in the `ci` workflow.

### The import check in the quiz CI

The quiz CI (`lambdaria-quiz/.github/workflows/check.yml`, no secrets)
checks out this public repository next to the quiz and runs, after
`check` and `check-quiz`, the import's own checks on the pair:

```sh
cargo run -p lambdaria-content -- import-check --content content --quiz ../lambdaria-quiz
```

`import-check` runs exactly what `lambdaria-server import` checks on
deploy, without a database: a quiz master or boss that `content/` does not
have yet is skipped with a warning, every other error fails. It prints
paths, lines and ids only, never quiz text (ADR 015). `check-quiz` is
stricter (it also rejects those quiz-only entries), so the import check
runs even when the quiz check failed: its result says on its own whether a
deploy would accept the pair.

**Branch pairing.** On a quiz pull request, the CI picks the public ref to
check against:

1. a branch of `e-manuelb/lambdaria` with the **same name** as the quiz
   pull request's branch;
2. else, if the quiz branch is `quiz/<x>`, the public branch `content/<x>`;
3. else `main`.

A `workflow_dispatch` with `lambdaria_ref` still wins. The log says which
ref was chosen. Content pairs merge quiz first, so name the two branches
this way: the quiz pull request is then checked against its paired public
pull request, not against an old `main`. On a push to quiz `main`, the
checks run against public `main`.

### A quiz-only change

A commit to `lambdaria-quiz` triggers nothing here. It goes live with the
**next staging deploy** (the next merge to `main` of this repository, or a
[re-run of the last green deploy](#re-running-a-deploy)), which fetches the quiz and imports it (M3 plan, open
question 4). A re-run picks up the newest quiz only while its commit is the
head of `main` (see "Which commit is published").

## Container logs

Every service in `deploy/staging/compose.yml` uses Docker's `json-file` log
driver with rotation: `max-size: 10m` and `max-file: 3`, so each container
keeps at most 3 files of about 10 MB, at most about 180 MB for the six
services.
The oldest lines are dropped; `docker compose logs` shows only what is left.
`.github/scripts/compose-logs-test.sh` (run by `ci`) fails if a service has
no limit or keeps more than 10 files.

A change to these options applies only to a container that is created again,
and the old container's log goes away with it. In a deploy that changes them:

- **The database is recreated by the import step, not by `up -d`:**
  `docker compose run --rm import` comes first and recreates `db`, which
  `import` depends on. The old server is still running then, so it loses the
  database for a moment, and the import has not passed yet. **If the import
  fails, `db` has already been recreated** and the deploy stops there, with
  the old server and Caddy running. The data stays in its volume.
- `up -d` then recreates `server` and `caddy` (a short interruption), and
  `start-backup.sh` recreates the backup services.

## Backups

The `backup` service in `deploy/staging/compose.yml` runs
`deploy/staging/backup.sh` (spec 12.5; M2 plan, Task 21):

- **What:** a `pg_dump` of the whole database (plain SQL, without owners and
  grants), gzipped.
- **When:** once when the service starts, then every 24 hours (a sleep loop
  in the script, no cron). Each deploy restarts the service, so each deploy
  also makes one. After a failure the next try is one hour later.
- **Where:** the private R2 bucket `lambdaria-staging-backups`, as
  `db/lambdaria-YYYY-MM-DD.sql.gz` (the UTC date; a second backup on the
  same day replaces that day's object).
- **Retention: 30 days.** After a successful, verified upload, the script
  deletes its own dumps whose date in the name is more than 30 days before
  today (30 days old stays, 31 goes). Thirty small dumps keep the bucket far
  inside R2's free tier (10 GB of storage), so backups cost nothing. Only
  names of exactly that pattern directly under `db/` are ever deleted;
  anything else in the bucket stays. A failed upload deletes nothing.
- **Settings:** `backup.env` (from the four `STAGING_R2_*` secrets) and the
  database credentials in `db.env` (no new secret). If any R2 value is
  empty, the service only logs `backups not configured` once a day and
  makes no dump.
- **Image:** the database's own `postgres` image (same digest, so `pg_dump`
  has exactly the server's version), with the static `rclone` binary copied
  in from `rclone/rclone` (pinned by digest) by the one-shot `backup-tools`
  service. Memory limit 256 MB for both (the copy of the 78 MB binary is
  charged to the container's memory; 64 MB got it killed).
- **Never blocks the deploy:** the deploy starts the server, the database
  and Caddy first and fails if any of them fails. Then
  `deploy/staging/start-backup.sh` starts `backup-tools` and `backup`; if
  they fail, the step prints a warning with the diagnostics (container exit
  code, OOM kill, last log lines, the VM's memory; never a setting) and the
  deploy goes on.

### Checking the backup

```sh
ssh deploy@<vm address>
cd /opt/lambdaria
docker compose logs --tail 20 backup
# 2026-12-04T18:16:22Z backup: uploaded db/lambdaria-2026-12-04.sql.gz 7473
```

One `uploaded <object> <size in bytes>` line per backup; `pruned <object>`
for each dump older than 30 days; `FAILED: ...` with the reason (secrets are
replaced with `[redacted]`). Neither the log nor the script ever prints a
secret.

### Restoring a backup

Always restore into a **new scratch database** first, never over `lambdaria`.

Each shell block here and in the next section is one subshell
(`( set -eu; ... )`): the shell reads it whole and stops at the first command
that fails, without closing the SSH session. Paste **one block at a time**.
A block that worked ends with its `done` line; without that line it stopped,
and the output says where.

On the VM, with the day to restore in the `fetch` line:

```sh
(
set -eu
# The dump has personal data: only this user may read the files made here.
umask 077
cd /opt/lambdaria
trap 'rm -f restore.sql.gz.part.gz' EXIT
trap 'exit 1' HUP INT TERM
[ ! -e restore.started ] || { echo 'STOP: a restore already replaced the data, finish it first'; exit 1; }
# A dump or a go-ahead left by an earlier try must not count if this fails.
rm -f restore.sql.gz restore.no-list restore.no-copy
# `</dev/null`: without it `exec` and `run` read the lines pasted after them.
# 1. Download the dump, with the backup service's rclone and settings. It gets
#    its name only when it is whole: a cut SQL file can still be a good gzip,
#    so the last lines must have pg_dump's closing comment.
docker compose run --rm --no-TTY --no-deps backup fetch 2026-12-04 </dev/null > restore.sql.gz.part.gz
gunzip -t restore.sql.gz.part.gz && gunzip -c restore.sql.gz.part.gz | tail -n 20 | grep -q '^-- PostgreSQL database dump complete$' ||
  { echo 'STOP: the dump is not whole'; exit 1; }
mv restore.sql.gz.part.gz restore.sql.gz
# 2. A new scratch database, and the dump into it.
docker compose exec -T db sh -c 'dropdb -U "$POSTGRES_USER" --if-exists restore_check && createdb -U "$POSTGRES_USER" restore_check' </dev/null
gunzip -c restore.sql.gz | docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d restore_check -v ON_ERROR_STOP=1 -q' >/dev/null
# 3. The row count of every table, live and restored, side by side.
docker compose exec -T db sh -c '
  for t in $(psql -U "$POSTGRES_USER" -d restore_check -At -c "select tablename from pg_tables where schemaname = '\''public'\'' order by 1"); do
    echo "$t: live $(psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -At -c "select count(*) from \"$t\""), restored $(psql -U "$POSTGRES_USER" -d restore_check -At -c "select count(*) from \"$t\"")"
  done' </dev/null
echo 'check done'
)
```

If step 1 says `no dump for <date>`, there is no backup for that day. If step
3 lists no tables, the restore failed, even when every command exited without
an error.

The live database changes after the dump, so its counts can be a little
higher. If only the check was wanted, clean up (to replace the live data, keep
`restore.sql.gz` and go on below):

```sh
(
set -eu
cd /opt/lambdaria
docker compose exec -T db sh -c 'dropdb -U "$POSTGRES_USER" --if-exists restore_check' </dev/null
rm -f restore.sql.gz
echo 'cleanup done'
)
```

### Replacing the live data with a backup

The owner's decision, after the check above. An account deleted since the
backup would come back with it, so the deletions are done again before anybody
can play (ADR 048). Use a dump **at most 29 days old**: the list of deletions
goes back 30 days. Merge nothing meanwhile, and check that no deploy is queued
or running (`gh run list --workflow deploy-staging`): a deploy starts the
server. (One exception, for the notice, is below.)

Four blocks, **A to D**, in order. Each one leaves a file that the next one
asks for, so a block that stopped also stops the ones after it.

**A. Close the game and get ready.** Nothing is deleted yet.

```sh
(
set -eu
# The files below have personal data: only this user may read them.
umask 077
cd /opt/lambdaria
# A failure leaves no unfinished file behind.
trap 'rm -f deletions.tmp before-restore.sql before-restore.part.gz restore.ready.tmp' EXIT
trap 'exit 1' HUP INT TERM
# Once block B has started, the database is no longer the one to list and copy.
[ ! -e restore.started ] || { echo 'STOP: block B already started, paste B again, not A'; exit 1; }
# A finished A stays as it is: B needs exactly what it listed.
[ ! -e restore.ready ] || { ls -l restore.ready; echo 'STOP: block A already finished, at the time above: paste B. If that was an earlier restore, see the notes under D'; exit 1; }
whole() { gunzip -t "$1" && gunzip -c "$1" | tail -n 20 | grep -q '^-- PostgreSQL database dump complete$'; }
# Before the game is touched: no dump, no restore.
whole restore.sql.gz || { echo 'STOP: restore.sql.gz is missing or not whole. This block changed nothing'; exit 1; }
# The database of a new volume has an empty list: accounts would come back
# without a notice.
[ ! -e restore.new-volume ] || [ restore.no-list -nt restore.sql.gz ] ||
  { echo 'STOP: the database has a new volume and no list of deletions, go on with point 2 of "If the old database does not open" (if the new volume is of an earlier restore, see the notes under D instead). This block changed nothing'; exit 1; }
# What an earlier try allowed does not count any more.
rm -f restore.loaded restore.replayed
# 1. Close the game, and make no backup until the end.
docker compose stop server backup
files=restore.sql.gz
# 2. The accounts deleted in the last 30 days, from the database about to go:
#    one `number,date` per line. It may be empty; an error is not "empty".
if [ restore.no-list -nt restore.sql.gz ]; then
  echo 'going on WITHOUT the list of deletions'
else
  [ ! -e deletions.csv ] || { echo 'STOP: deletions.csv already exists, rename it: cd /opt/lambdaria && mv -n deletions.csv "deletions-$(date -u +%FT%H%M%S).csv"'; exit 1; }
  docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -At -F, -v ON_ERROR_STOP=1 -c "SELECT account_id, deleted_at FROM account_deletions ORDER BY account_id"' </dev/null > deletions.tmp
  mv deletions.tmp deletions.csv
  wc -l deletions.csv
  files="$files deletions.csv"
fi
# 3. A copy of the data about to go, the way back: step 8 replaces today's
#    dump in the bucket.
if [ restore.no-copy -nt restore.sql.gz ]; then
  [ db-volume-copy.tgz -nt restore.sql.gz ] && gunzip -t db-volume-copy.tgz ||
    { echo 'STOP: no copy of the volume from this restore'; exit 1; }
  files="$files db-volume-copy.tgz"
else
  [ ! -e before-restore.sql.gz ] || { echo 'STOP: before-restore.sql.gz already exists, rename it: cd /opt/lambdaria && mv -n before-restore.sql.gz "before-restore-$(date -u +%FT%H%M%S).sql.gz"'; exit 1; }
  docker compose exec -T db sh -c 'pg_dump -U "$POSTGRES_USER" --no-owner --no-privileges "$POSTGRES_DB"' </dev/null > before-restore.sql
  gzip -c before-restore.sql > before-restore.part.gz
  whole before-restore.part.gz || { echo 'STOP: the copy is not whole'; exit 1; }
  mv before-restore.part.gz before-restore.sql.gz
  ls -l before-restore.sql.gz
  files="$files before-restore.sql.gz"
fi
# 4. Does this server image know the commands of block C? An empty list
#    deletes nothing. It must say `listed=0 deleted=0`.
printf '' | docker compose run --rm --no-TTY import replay-deletions
# The checksums of exactly the files checked here; block B compares them.
sha256sum $files > restore.ready.tmp
mv restore.ready.tmp restore.ready
echo 'A done'
)
```

**B. Put the backup in the place of the live data.** The old data is gone
here.

```sh
(
set -eu
umask 077
cd /opt/lambdaria
[ -e restore.ready ] || { echo 'STOP: block A has not finished'; exit 1; }
# After block C the data is in use again: loading the dump once more would
# lose what was done since.
[ ! -e restore.replayed ] || { echo 'STOP: block C already ran'; exit 1; }
# Nor after a finished B: the game may have been opened on this data.
[ ! -e restore.loaded ] || { echo 'STOP: block B already finished: paste C (if the game was opened since, see the notes under D first)'; exit 1; }
# Never drop without a whole dump that block A listed, and nothing changed.
grep -q ' restore.sql.gz$' restore.ready || { echo 'STOP: restore.ready does not list restore.sql.gz'; exit 1; }
sha256sum -c restore.ready || { echo 'STOP: a file above is marked FAILED, see the notes under D'; exit 1; }
gunzip -t restore.sql.gz && gunzip -c restore.sql.gz | tail -n 20 | grep -q '^-- PostgreSQL database dump complete$' ||
  { echo 'STOP: restore.sql.gz is not whole: paste "Fetch the dump again"'; exit 1; }
# Somebody may have opened the game since block A.
running=$(docker compose ps --status running --status restarting -q server backup)
if [ -n "$running" ]; then
  if [ -e restore.started ]; then
    echo 'STOP: run `docker compose stop server backup`, then paste B again'
  elif [ -e restore.new-volume ]; then
    echo 'STOP: the game was opened again, on a new volume: do not give up, run `docker compose stop server backup`, then paste B again'
  else
    echo 'STOP: the game was opened again: paste "Give up", then start over (if it refuses, see the notes under D)'
  fi
  exit 1
fi
rm -f restore.gunzip-failed
: > restore.started
# 5. `--if-exists`: the block also works after it failed halfway.
docker compose exec -T db sh -c 'dropdb -U "$POSTGRES_USER" --if-exists --force "$POSTGRES_DB"' </dev/null ||
  { echo 'STOP: dropdb failed'; exit 1; }
docker compose exec -T db sh -c 'createdb -U "$POSTGRES_USER" "$POSTGRES_DB"' </dev/null
# The shell sees only the status of `psql`, and `psql` is happy with half a
# file or none: a failed `gunzip` leaves a mark.
{ gunzip -c restore.sql.gz || : > restore.gunzip-failed; } | docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1 -q' >/dev/null
[ ! -e restore.gunzip-failed ] || { echo 'STOP: the dump was not read to the end'; exit 1; }
: > restore.loaded
echo 'B done'
)
```

**C. Delete again, then open the game.**

```sh
(
set -eu
cd /opt/lambdaria
[ -e restore.ready ] && [ -e restore.loaded ] || { echo 'STOP: block B has not finished'; exit 1; }
# 6. Delete the listed accounts again, if block A wrote a list.
if grep -q ' deletions.csv$' restore.ready; then
  docker compose run --rm --no-TTY import replay-deletions < deletions.csv
fi
# 7. Delete what passed its period since the backup.
docker compose run --rm --no-TTY import run-retention </dev/null
: > restore.replayed
# 8. Only now open the game. The backup service makes a new dump at once.
#    Without a list the site needs its notice first (see below).
if grep -q ' deletions.csv$' restore.ready; then
  docker compose start server backup
  echo 'C done: the game is open'
else
  echo 'C done: the game stays CLOSED, publish the notice first'
fi
)
```

**D. Clean up**, once the game is open.

```sh
(
set -eu
cd /opt/lambdaria
[ -e restore.replayed ] || { echo 'STOP: block C has not finished'; exit 1; }
running=$(docker compose ps --status running -q server)
[ -n "$running" ] || { echo 'STOP: the game is not open yet'; exit 1; }
# A list that block C did not replay is not removed.
grep -q ' deletions.csv$' restore.ready || [ ! -e deletions.csv ] ||
  { echo 'STOP: deletions.csv was not replayed, see point 4 of "If the old database does not open"'; exit 1; }
# 9. The copy before-restore.sql.gz stays.
docker compose exec -T db sh -c 'dropdb -U "$POSTGRES_USER" --if-exists restore_check' </dev/null
rm -f restore.sql.gz deletions.csv restore.ready restore.started restore.loaded restore.replayed restore.no-list restore.no-copy restore.gunzip-failed restore.new-volume
echo 'D done'
)
```

- `STOP: ... already exists` in step 2 or 3: the file is from an earlier
  restore, or an earlier try of this one got past that step. **Rename only the
  file that the STOP names, never remove it**, with its command, and paste A
  again:
  - `cd /opt/lambdaria && mv -n deletions.csv "deletions-$(date -u +%FT%H%M%S).csv"`
  - `cd /opt/lambdaria && mv -n before-restore.sql.gz "before-restore-$(date -u +%FT%H%M%S).sql.gz"`
- `unknown command` in step 4: the image is from before these commands. Put a
  newer one in `IMAGE_TAG` (`.env`) and paste A again, renaming only the files
  that its STOPs name, until it says `A done` (the list can come up twice).
- A file listed in `restore.ready` keeps its name, or B refuses.
- **Once A is done, never go back to A.** Only "Give up" starts over, and
  only while the old database still works.
- `STOP: block A already finished`, but in an earlier restore that was
  abandoned: its list is old, do not paste B. Run
  `cd /opt/lambdaria && mv -n restore.ready "restore-ready-$(date -u +%FT%H%M%S)"`,
  then paste A again, and rename the files that its STOPs name, until it says
  `A done` (the list can come up twice).
- `STOP: block B already finished`, in a restore that was abandoned and the
  game opened since: run
  `cd /opt/lambdaria && docker compose stop server backup`, then paste C and D.
  They keep the data that is there now and delete the listed accounts again
  (without a list, C leaves the game closed: point 3 of "If the old database
  does not open"). Only then start a new restore. If B had not finished
  (`restore.started` without `restore.loaded`) and the game was opened since, a
  person has to decide.
- To give up before B: the block "Give up" below. It refuses once the volume
  block has replaced the volume (`restore.new-volume`): finish the restore.
- `STOP: the database has a new volume`, but from an earlier restore that was
  abandoned: this database knows only who left after the volume was made. Run
  `date -u -r /opt/lambdaria/restore.new-volume +%F`, which prints that day,
  and compare it with the day of the dump (the one in the `fetch` line):
  - **The dump is of a later day:** its list is good, so no `restore.no-list`.
    Run `rm /opt/lambdaria/restore.new-volume`, then paste the same block
    again. From then on, in later restores too, use only dumps of a later day
    than that one, also in "Fetch the dump again": with an older one, C would
    delete the accounts of other people. If only an older one is left, stop: a
    person has to decide.
  - **The same day, an earlier one, or not sure:** keep the mark. Who left
    between the dump and the new volume is not in this list, and would come
    back without a notice. Go on with point 2 of "If the old database does not
    open", also when the game has been open on this database since.
    A `deletions*.csv` written before the **first** new volume is still worth
    replaying. The mark holds that time, and this prints the lists older than
    it:
    `cd /opt/lambdaria && t=$(cat restore.new-volume) && for f in deletions*.csv; do [ -f "$f" ] && [ "$(date -u -r "$f" +'%F %T')" \< "$t" ] && echo "$f"; done`
    Replay only a list it prints, after C and once the notice of point 3 is on
    the site: then do point 4. Before that it would be lost, or the game would
    open without the notice. Never replay another: its numbers may be of other
    accounts. If `cat restore.new-volume` shows nothing (the mark of an older
    version of this page), replay none: a person has to decide.
- The game was opened on the empty database of a new volume, between A and B:
  do not give up, even if somebody signed up there. Run
  `cd /opt/lambdaria && docker compose stop server backup`, then paste B.
- The database broke after `A done` (`db` does not start any more), before
  or after B: the list and the copy of A are good, keep them. Paste the volume
  block of "If the old database does not open" with the **same day**, then B,
  C and D. No `restore.no-list`. If the dump was the copy of an undo, there is
  no day for it: a person has to decide. So too if the game was opened since B:
  what was played and who left since is only in the broken database.
- The volume block says `STOP: db-volume-copy.tgz already exists`: the copy is
  of an earlier restore, or was made earlier in this one.
  Rename it and paste the volume block again:
  `cd /opt/lambdaria && mv -n db-volume-copy.tgz "db-volume-copy-$(date -u +%FT%H%M%S).tgz"`
- The database broke after `C done`: if the game never opened, run
  `cd /opt/lambdaria && rm restore.replayed restore.loaded` and do as in the
  two notes above. If it opened, what was played since is only in the broken
  database: a person has to decide.
- `STOP: dropdb failed` the first time B runs: nothing was dropped.
  `rm /opt/lambdaria/restore.started`, then give up or paste B again.
- The dump is bad or changed (`restore.sql.gz: FAILED` or `not whole` in B),
  or another day is wanted: "Fetch the dump again" below, then paste B.
  Another file marked `FAILED` needs a person to look.
- Step 6 ends with `deletions replayed listed=<lines> deleted=<accounts>`.
  `deleted` is lower when an account was made after the backup. It never
  deletes an account made after the date on its line, it moves the next
  account number past the listed ones, and it stores the list for the next
  restore. It can be run twice, and so can step 7: paste C again.
- If B fails halfway, paste B again. Never go back to A: the database it
  would read is no longer the old one.
- `before-restore.sql.gz` stays on the VM until the restore is known to be
  good. **Every file with personal data goes within 30 days:**
  `before-restore*.sql.gz`, `before-undo*.sql.gz`, `db-volume-copy*.tgz`,
  `deletions*.csv`, any renamed copy and whatever an abandoned restore left.
- To undo a restore that finished (D done), paste the block "Undo a finished
  restore" below, then A to D (not the check block, which fetches another
  dump).
- Steps 6 and 7 run any newer migration first. The dump includes the
  migrations table, so none runs twice.
- Step 7 prints one line per rule and fails if one did not finish.

**Give up**, only before B:

```sh
(
set -eu
cd /opt/lambdaria
[ ! -e restore.started ] || { echo 'STOP: block B already started, finish B, C and D'; exit 1; }
[ ! -e restore.new-volume ] || { echo 'STOP: the database has a new volume, do not give up: finish the restore: B, C, D, or point 2 of "If the old database does not open" if A has not finished'; exit 1; }
# Never start `backup` on the empty database of a new volume: its dump would
# take the place of today's good one.
docker compose up -d --wait db </dev/null
accounts=$(docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -At -c "select count(*) from accounts"' </dev/null) || accounts=0
[ "$accounts" -gt 0 ] || { echo 'STOP: no accounts in this database: do not open it, finish the restore'; exit 1; }
docker compose exec -T db sh -c 'dropdb -U "$POSTGRES_USER" --if-exists restore_check' </dev/null
rm -f restore.sql.gz restore.ready restore.loaded restore.replayed restore.no-list restore.no-copy
# The list and the copy are never removed or overwritten here: they get the
# date in their name.
[ ! -e deletions.csv ] || mv -n deletions.csv "deletions-$(date -u +%FT%H%M%S).csv"
[ ! -e before-restore.sql.gz ] || mv -n before-restore.sql.gz "before-restore-$(date -u +%FT%H%M%S).sql.gz"
docker compose start server backup
echo 'gave up: the game is open'
)
```

**Fetch the dump again**, after A and before C, also when B already ran or
failed. Put the day in the `fetch` line (at most 29 days old); then paste B.
The list and the copy of block A stay. If you removed `restore.new-volume` in
this restore, the day must be later than the one that note printed.

```sh
(
set -eu
umask 077
cd /opt/lambdaria
trap 'rm -f restore.sql.gz.part.gz restore.ready.tmp' EXIT
trap 'exit 1' HUP INT TERM
[ -e restore.ready ] || { echo 'STOP: block A has not finished'; exit 1; }
[ ! -e restore.replayed ] || { echo 'STOP: block C already ran'; exit 1; }
# The list and the copy must still be the ones block A checked.
grep -v ' restore.sql.gz$' restore.ready | sha256sum -c - || { echo 'STOP: a file marked FAILED above changed since block A'; exit 1; }
docker compose run --rm --no-TTY --no-deps backup fetch 2026-12-04 </dev/null > restore.sql.gz.part.gz
gunzip -t restore.sql.gz.part.gz && gunzip -c restore.sql.gz.part.gz | tail -n 20 | grep -q '^-- PostgreSQL database dump complete$' ||
  { echo 'STOP: the dump is not whole'; exit 1; }
files=$(awk '{print $2}' restore.ready)
# Block C must not run before B has loaded this dump.
rm -f restore.loaded
mv restore.sql.gz.part.gz restore.sql.gz
sha256sum $files > restore.ready.tmp
mv restore.ready.tmp restore.ready
echo 'dump fetched: paste B, then C'
)
```

**Undo when B keeps failing** (free the disk first, if it is full). It puts
the copy of block A in the place of the dump; then paste B and C.

```sh
(
set -eu
umask 077
cd /opt/lambdaria
trap 'rm -f restore.sql.gz.part.gz restore.ready.tmp' EXIT
trap 'exit 1' HUP INT TERM
[ -e restore.started ] && [ -e restore.ready ] || { echo 'STOP: only for a B that failed'; exit 1; }
[ ! -e restore.replayed ] || { echo 'STOP: block C already ran'; exit 1; }
# Only the copy of this restore, not one an earlier restore left behind.
grep -q ' before-restore.sql.gz$' restore.ready || { echo 'STOP: block A made no copy in this restore'; exit 1; }
# The list too: this block writes new checksums below.
grep -v ' restore.sql.gz$' restore.ready | sha256sum -c - || { echo 'STOP: a file marked FAILED above changed since block A'; exit 1; }
gunzip -t before-restore.sql.gz && gunzip -c before-restore.sql.gz | tail -n 20 | grep -q '^-- PostgreSQL database dump complete$' ||
  { echo 'STOP: no whole copy, so no undo'; exit 1; }
# pg_dump writes the `COPY` line of an empty table too: ask for a row after it.
gunzip -c before-restore.sql.gz | awk '/^COPY public\.accounts /{getline; row = ($0 != "\\.")} END {exit !row}' ||
  { echo 'STOP: the copy has no accounts, it is of an empty database'; exit 1; }
# Block C must not run before B has loaded this copy.
rm -f restore.loaded
cp before-restore.sql.gz restore.sql.gz.part.gz
mv restore.sql.gz.part.gz restore.sql.gz
files='restore.sql.gz before-restore.sql.gz'
if grep -q ' deletions.csv$' restore.ready; then files="$files deletions.csv"; fi
sha256sum $files > restore.ready.tmp
mv restore.ready.tmp restore.ready
echo 'undo ready: paste B, then C'
)
```

If block A went on with `restore.no-copy`, or the copy is of the empty
database of a new volume, this undo does not exist. The old data is then only
in `db-volume-copy.tgz`, and putting a volume back is not written here: keep
the game closed, a person has to decide.

**Undo a finished restore** (D done):

```sh
(
set -eu
umask 077
cd /opt/lambdaria
trap 'rm -f restore.sql.gz.part.gz' EXIT
trap 'exit 1' HUP INT TERM
[ ! -e restore.ready ] && [ ! -e restore.started ] || { echo 'STOP: a restore is not finished yet: before B paste "Give up", if B fails "Undo when B keeps failing", after C finish it with D'; exit 1; }
[ ! -e before-undo.sql.gz ] || { echo 'STOP: before-undo.sql.gz exists, rename it, then paste this again: cd /opt/lambdaria && mv -n before-undo.sql.gz "before-undo-$(date -u +%FT%H%M%S).sql.gz"'; exit 1; }
gunzip -t before-restore.sql.gz && gunzip -c before-restore.sql.gz | tail -n 20 | grep -q '^-- PostgreSQL database dump complete$' ||
  { echo 'STOP: no whole copy, so no undo'; exit 1; }
# The copy made after a lost database is of the empty one that took its place.
gunzip -c before-restore.sql.gz | awk '/^COPY public\.accounts /{getline; row = ($0 != "\\.")} END {exit !row}' ||
  { echo 'STOP: the copy has no accounts, it is of an empty database'; exit 1; }
cp before-restore.sql.gz restore.sql.gz.part.gz
mv restore.sql.gz.part.gz restore.sql.gz
# Renamed last: after a failure the block is simply pasted again.
mv before-restore.sql.gz before-undo.sql.gz
echo 'undo prepared: paste A to D'
)
```

**If the old database does not open** (step 2 gives an error, or `db` does not
start), nobody can know who left after the backup. If `A done` was already
printed, see "The database broke" under D instead: A's list does know. If A
stopped before `A done` but had written `deletions.csv` in this restore, that
is the list to use: after C, and before the game opens, run the command of
point 4 (it starts the server), then `docker compose start backup` and paste
D. No notice is needed then.

1. If `db` does not start, find out why first: `docker compose logs db`, and
   `df -h`. A full disk is not a lost database.

   If it is lost, give `db` an empty volume, in which it makes an empty
   `lambdaria` by itself. The dump comes first (`run` works with `backup`
   stopped), and `backup` stays stopped, so that no backup of the empty
   database takes the place of today's. The volume is always copied before it
   goes, because the list may still be in it; delete the copy within 30 days.
   A copy that A listed stays as it is, and the new one has the date in its
   name.

   ```sh
   (
   set -eu
   umask 077
   cd /opt/lambdaria
   trap 'rm -f restore.sql.gz.part.gz db-volume-copy.tmp mark-date.tmp' EXIT
   trap 'exit 1' HUP INT TERM
   [ ! -e restore.replayed ] || { echo 'STOP: block C already ran'; exit 1; }
   # A volume copy that block A of this restore listed stays under its name.
   kept=
   if grep -q ' db-volume-copy.tgz$' restore.ready 2>/dev/null; then
     grep ' db-volume-copy.tgz$' restore.ready | sha256sum -c - || { echo 'STOP: the volume copy changed since block A'; exit 1; }
     kept=yes
   fi
   [ -n "$kept" ] || [ ! -e db-volume-copy.tgz ] || { echo 'STOP: db-volume-copy.tgz already exists, rename it, then paste this again: cd /opt/lambdaria && mv -n db-volume-copy.tgz "db-volume-copy-$(date -u +%FT%H%M%S).tgz"'; exit 1; }
   rm -f restore.sql.gz restore.no-list restore.no-copy
   docker compose run --rm --no-TTY --no-deps backup fetch 2026-12-04 </dev/null > restore.sql.gz.part.gz
   gunzip -t restore.sql.gz.part.gz && gunzip -c restore.sql.gz.part.gz | tail -n 20 | grep -q '^-- PostgreSQL database dump complete$' ||
     { echo 'STOP: the dump is not whole'; exit 1; }
   mv restore.sql.gz.part.gz restore.sql.gz
   # The image must know the commands of block C, or there is no way to finish.
   # Asked without the database: its list of commands names them.
   usage=$(docker compose run --rm --no-TTY --no-deps import help </dev/null 2>&1 || true)
   case $usage in
     *replay-deletions*run-retention*) ;;
     *) echo 'STOP: this image does not know the restore commands'; exit 1 ;;
   esac
   docker compose stop server backup db
   # With a listed copy, the volume of now is copied under a dated name.
   copy=db-volume-copy.tgz
   [ -z "$kept" ] || copy="db-volume-copy-$(date -u +%FT%H%M%S).tgz"
   docker run --rm -v lambdaria_db_data:/v:ro postgres:18.4-alpine@sha256:9a8afca54e7861fd90fab5fdf4c42477a6b1cb7d293595148e674e0a3181de15 tar cz -C /v . </dev/null > db-volume-copy.tmp
   gunzip -t < db-volume-copy.tmp
   # `mv -n` never overwrites: a file still there was not renamed.
   mv -n db-volume-copy.tmp "$copy" || true
   [ ! -e db-volume-copy.tmp ] || { echo "STOP: $copy already exists, paste this again"; exit 1; }
   echo "volume copied to $copy"
   docker compose rm -f db
   # From here on "Give up" refuses: only D removes this mark. It is made
   # before the removal, so that a lost session in between leaves it.
   made=
   # It holds the time of the FIRST new volume; its file date is the last one's.
   [ -e restore.new-volume ] ||
     { date -u +'%F %T' > restore.new-volume || { rm -f restore.new-volume; exit 1; }; made=yes; }
   # The notes under D compare the file date with the day of the dump. Renew it
   # before the removal, so that a lost session leaves the newer one.
   touch -r restore.new-volume mark-date.tmp
   touch restore.new-volume
   # What B loaded goes with the volume: C must wait for B. Not earlier: after
   # a STOP above, B must still refuse to load over the data in use.
   loaded=
   [ ! -e restore.loaded ] || loaded=yes
   rm -f restore.loaded
   docker volume rm lambdaria_db_data || {
     docker volume inspect lambdaria_db_data >/dev/null 2>&1 ||
       { echo 'STOP: could not remove the volume or see it. Do not paste B: when Docker answers again (docker volume ls), paste this block again (rename the copy if it asks)'; exit 1; }
     offer=
     [ -z "$made" ] || [ -e restore.started ] || offer=', or "Give up" if the old database works'
     # The mark of this run goes; an older one gets its date back.
     if [ -n "$made" ]; then rm restore.new-volume; else touch -r mark-date.tmp restore.new-volume; fi
     [ -z "$loaded" ] || : > restore.loaded
     echo "STOP: the old volume is still there. See what uses it (docker ps -a --filter volume=lambdaria_db_data), then paste this again (rename the copy if it asks)$offer"
     exit 1
   }
   docker compose up -d --wait db
   echo 'new volume done'
   )
   ```

   If only `up` failed, run `docker compose up -d --wait db` again, not the
   whole block.

   **If `A done` was printed in this restore, go straight to B now**: not the
   check block, not point 2.

   Otherwise check the dump with the block of "Restoring a backup" (there is nothing
   live to compare with, so the counts complain about each table), and go on
   with point 2.
2. To go on without the list, say so by hand, **after** the dump was
   downloaded, then paste A:

   ```sh
   touch /opt/lambdaria/restore.no-list
   ```

   If `db` does start and only step 2 failed, A still makes the copy of step 3:
   the data may still be readable. If step 3 fails too, copy the volume, then
   allow A to go on with that copy:

   ```sh
   (
   set -eu
   umask 077
   cd /opt/lambdaria
   trap 'rm -f db-volume-copy.tmp' EXIT
   trap 'exit 1' HUP INT TERM
   ! grep -q ' db-volume-copy.tgz$' restore.ready 2>/dev/null || { echo 'STOP: block A listed this volume copy, keep its name and paste B'; exit 1; }
   [ ! -e db-volume-copy.tgz ] || { echo 'STOP: db-volume-copy.tgz already exists, rename it, then paste this again: cd /opt/lambdaria && mv -n db-volume-copy.tgz "db-volume-copy-$(date -u +%FT%H%M%S).tgz"'; exit 1; }
   docker compose stop server backup db
   docker run --rm -v lambdaria_db_data:/v:ro postgres:18.4-alpine@sha256:9a8afca54e7861fd90fab5fdf4c42477a6b1cb7d293595148e674e0a3181de15 tar cz -C /v . </dev/null > db-volume-copy.tmp
   gunzip -t < db-volume-copy.tmp
   mv db-volume-copy.tmp db-volume-copy.tgz
   docker compose up -d --wait db
   echo 'volume copy done'
   )
   ```

   ```sh
   touch /opt/lambdaria/restore.no-copy
   ```

   If the copy failed, `db` is still stopped: `docker compose up -d --wait db`.
   A `db-volume-copy.tgz` that is already there (of an earlier restore, or made
   earlier in this one) is renamed, never overwritten:
   `cd /opt/lambdaria && mv -n db-volume-copy.tgz "db-volume-copy-$(date -u +%FT%H%M%S).tgz"`
3. **Before step 8,** which C then leaves to you, the site must say from which
   date deletions have to be asked for again: the time of the dump, which is
   its `uploaded` line in the log of `backup` (without the log, the start of
   its day, UTC). The client has no place for such a notice yet, so it takes a
   small PR to the entry screen, with this text and its Portuguese
   translation, as Fluent keys:

   > We restored the game from a backup of <date and time, UTC>. If you deleted
   > your account after that, it is back: please delete it again.

   Prepare the PR while the game is closed, and merge it only after C is done:
   its deploy starts the server, so it takes the place of the `server` part of
   step 8. `docker compose start backup` is still needed; then paste D. The
   deploy publishes the client last, so the notice appears a few minutes after
   the server is up.
4. If the list turns up later, save it as `deletions.csv`, stop the server,
   run step 6 with it and start the server again. One that was renamed gets its
   name back first, with its own date and time:
   `cd /opt/lambdaria && [ ! -e deletions.csv ] && mv -n deletions-YYYY-MM-DDTHHMMSS.csv deletions.csv || echo 'STOP: not renamed'`.
   After `STOP`, look at the `deletions.csv` that is there first. Then:
   `cd /opt/lambdaria && if [ ! -e deletions.csv ]; then echo 'STOP: no deletions.csv, nothing changed'; else docker compose stop server && docker compose run --rm --no-TTY import replay-deletions < deletions.csv && docker compose start server && rm deletions.csv; fi`.
   Whoever made an account since the restore keeps it; one that came back is
   deleted, also if somebody has played with it since.

**What a backup still brings back.** Only the deletions are replayed.
Everything else is as it was on the day of the backup:

- a session signed out since then works again, until it expires;
- a sanction given since then is gone, and one lifted since then is back.
  Somebody banned after the backup who then deleted the account has no ban
  mark, and can sign up again;
- a decision on a report or an appeal since then is undone;
- a message hidden since then is visible again (ADR 066): a direct one to the
  friend, for the rest of its 30 days. If its report is in the backup, hide it
  again from there; if not, somebody has to report it again;
- old names, mutes, blocks and progress are back, and what came after is lost;
- the lesson content is the backup's until the next deploy imports it.

**Held reports.** A backup from before a report was held has that report in
the clear and not held, and one from before a release has it held again.
After replacing the live data, the owner checks the list of held reports and
holds or releases again. A report held only after the backup is an ordinary one
in steps 6 and 7: it is deleted if its reporter has left or its period has
passed. If one like that matters, save it before block B. Opening the
held reports in the backup needs the key they were encrypted with.

### Testing the backup locally

```sh
deploy/staging/backup-test.sh
```

Needs only Docker and never talks to R2. On a throwaway Docker network it
starts PostgreSQL (the staging image, the server's migrations and some rows
in every table) and MinIO, a local S3-compatible server, and runs
`backup.sh` the way the `backup` service does. It checks, in order: a backup
at service start (`uploaded` line); a restore into a scratch database with
the same row count in every table; retention (29 and 30 days kept, 31
deleted, decoys under other prefixes or with other names untouched); a
failed upload with a wrong secret (non-zero exit, `FAILED` line, no secret
in the output, nothing pruned); and empty settings (one
`backups not configured` line, no dump). Everything is removed at the end;
it ends with `All backup checks passed.` or the first `FAIL:`.

## Server settings (not secrets)

Written to `server.env` by the server job of the workflow on each deploy,
next to the OAuth secrets; `compose.yml` loads it with `env_file:`
(ADR 023, ADR 025):

| Variable | Staging value | Effect |
|---|---|---|
| `LAMBDARIA_CLIENT_ORIGIN` | `https://staging.lambdaria.dev` | The only origin whose pages may send `POST`s and open the WebSocket (others get 403), and the only one CORS lets read the account routes with the cookie. The client's page is served from there, so its `wss://api-staging.lambdaria.dev/ws` carries that `Origin`. |
| `LAMBDARIA_LOGIN_ALLOWLIST` | the secret `STAGING_LOGIN_ALLOWLIST` (empty while unset) | Who may sign in: GitHub numeric ids separated by commas, or `*`. Any other entry that is not a number, or is above 9223372036854775807, stops the server at start. Unset means nobody; guests still play. |
| `LAMBDARIA_OWNERS` | the secret `STAGING_OWNERS` (empty while unset) | The owners in moderation (M9): GitHub numeric ids separated by commas. `*` is refused, and any entry that is not a number, or is above 9223372036854775807, stops the server at start. Unset means nobody is an owner. |
| `LAMBDARIA_HOLD_KEYS` | the secret `STAGING_HOLD_KEYS` (empty while unset) | **A secret.** The keys that encrypt held reports (ADR 054): 64 hex digits each, separated by commas. The first encrypts, all of them decrypt. Anything else stops the server at start, with a message that does not show the value. Unset: no report can be held or opened (503 `no_hold_key`); the rest works. |
| `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS` | `0` | Seconds a new account waits after its first-login profile before it may chat (ADR 025). Unset: 86 400 (24 h, spec 9). Staging uses 0 so the allowlisted test accounts chat at once. |
| `LAMBDARIA_NEW_ACCOUNT_NEEDS_LESSON` | unset (on) | Whether a new account must also finish one chapter before it may chat, the lesson half of the wait (spec 9, ADR 025 note of 2026-12-07). Unset, empty or `1`: on; `0`: off; anything else stops the server at start. An account with a stored chat message counts as done. Staging keeps it on, so the rule is tested there too; it is set to `0` only if the owner asks. |
| `LAMBDARIA_REVIEW_DAY_SECS` | unset | Seconds in one "day" of the spaced-review ladder of 3, 7, 30 and 90 days (ADR 031). Unset: 86 400 (24 h); `0` is refused. Only for local QA, to see a finished master become due in minutes. |

The staging image is built without the `dev-login` feature; the deploy
checks that `/auth/dev` answers 404.

## Rollback

Rolling back never touches the database: its data and `db.env` stay as they
are. An older server starts on a newer schema because migrations are
expand-only and its migrator ignores migrations it does not know
(`set_ignore_missing`, ADR 022). Rolling back the server still means
rolling back the client too.

**The GitHub columns (M3 Task 22).** Migration 0014 is the one exception to
expand-only: it drops `accounts.github_id` and `accounts.github_login`
(ADR 026). A server image from before M3 Task 4 (migration 0009) still
writes those columns, so after 0014 its logins fail: do not roll back to
such an image once 0014 has run. Images from Task 4 on never touch the
columns and keep working.

**Hidden messages (M9 Task 26A).** Migration 0027 only adds: an older image
works with it, but does not know the mark. While it runs, a hidden direct
message shows again to the friend and counts as unread if it was never read;
the author sees no difference. Rooms and lessons show no old lines anyway. The
history of the panel leaves out the entries of the kind it does not know.
Nothing is lost: with the newer image back, the message is hidden again,
without anybody doing anything.

Re-running a deploy from before PostgreSQL came to staging also installs
that commit's `compose.yml`, which has no `db` service: `--remove-orphans`
then stops and removes the database container (not its volume), and that
server runs without `DATABASE_URL`, guests only (`"db":"off"`). The next
newer deploy starts the database again on the same volume and `db.env`.

**Content.** Rolling back never deletes content either: the import keeps
the previous content version, and an older image that knows the content
store loads the active one. Older images from before the content import
(M3 Task 8) have no `import` command and no `/content`. A re-run of a run
from before Task 8 uses that run's own workflow, which has no import step,
and deploys as it did then. But the import step of a newer workflow fails
on such an image: an older binary ignores the `import` arguments and starts
a server instead, which never exits, so the step hangs until the job's
15-minute timeout and the deploy fails before the restart. To go back to an
image from before Task 8, use the manual rollback below, not a newer deploy
pointed at the old image; if such a run is stuck, cancel it and remove the
leftover container (`docker compose ps -a`, then `docker rm -f
lambdaria-import-run-…`).

**Preferred: a revert PR into `main`.** Open a PR that reverts the bad
commit (`git revert <sha>`, or GitHub's "Revert" button on the merged PR) and
merge it once its CI is green. The revert becomes the head of `main`, so its
deploy runs like any other and puts server and client back together. Do not
re-run the deploy of an older commit: it is older than the published one, so
the run fails with "Not published" ([Which commit is
published](#which-commit-is-published)) and changes nothing.

**Manual, server only** (the image must still be on the VM or in GHCR; an
older version may have been removed from the VM, but it is still on GHCR):

```sh
ssh deploy@<vm address>
cd /opt/lambdaria
docker image ls ghcr.io/e-manuelb/lambdaria-server   # tags still on the VM
printf 'IMAGE_TAG=%s\n' <previous commit SHA> > .env
docker compose up -d server db caddy
```

`up -d` names the services so the `import` service is left out (a Compose
profile keeps it out anyway); no import runs, and the active content
version stays as it is. The backup services keep running.

If the image is no longer on the VM, `docker compose up -d` pulls it again
from GHCR; the package is public, so no login is needed.

## Checking a deploy

```sh
curl https://api-staging.lambdaria.dev/health
# {"content":"lessons-only","content_version":1,"db":"ok","protocol":2,"status":"ok","version":"0.1.0"}
curl 'https://api-staging.lambdaria.dev/content/outline?lang=en'
# the outline: the islands of every track
```

`"db"` is `"off"` while the server runs without `DATABASE_URL` (guests
only), `"ok"` when PostgreSQL answers and `"error"` when it does not (ADR
022). `"content"` is `"ok"` with the quiz, `"lessons-only"` without it
(before the quiz deploy key is authorized) and `"off"` when no content is
loaded (ADR 029). The deploy check reads `"protocol"` and `"content"` (it
must be `"ok"` or `"lessons-only"`), then checks that `/auth/dev` is 404 (no
dev login in the release image).

Then open https://staging.lambdaria.dev: with the browser in Portuguese the
panel at the top left reads "Praça Lambda" and how many players are there
("só você por aqui" when you are alone).

## Building the server image locally

```sh
docker build --platform linux/arm64 -f crates/server/Dockerfile -t lambdaria-server .
docker run --rm -p 8080:8080 lambdaria-server
curl localhost:8080/health
```
