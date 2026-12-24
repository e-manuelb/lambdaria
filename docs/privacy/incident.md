# Incident runbook

For any event where personal data or a secret may have been read, changed,
lost or made unavailable by someone or something that should not have. Follow
the steps in order. When in doubt, it is an incident. This is not legal advice.
What data exists: [records.md](records.md). How the server works:
[deploy.md](../deploy.md).

**Never put a filled record, a log, a dump or a key in this repository, an
issue or a pull request. The repository is public.**

## 0. Start (first 5 minutes)

- [ ] Write down the time now (UTC) and **the time you first knew**. The legal clocks start there.
- [ ] Open a copy of the [blank record](#3-write-down-what-happened) somewhere private.
- [ ] Note every command you run.

A vulnerability reported by someone else arrives through
[GitHub Security Advisories](https://github.com/e-manuelb/lambdaria/security/advisories/new)
or privacy@lambdaria.dev.

## 1. Contain

**Save the logs before anything else.** They are lost when a container is
recreated, which a deploy or a changed setting does.

```sh
ssh deploy@<vm address>
cd /opt/lambdaria
(umask 077; docker compose logs --no-color --timestamps > ~/incident-$(date -u +%FT%H%M%S).log)
```

The file may hold IP addresses. Keep it with the record, not on the VM for ever.

Then stop only what you need to:

| To stop | Command |
|---|---|
| A new deploy (a deploy starts the server again) | on your computer, `gh workflow disable deploy-staging.yml`; check `gh run list --workflow deploy-staging` and `gh run cancel <run id>` for a running one |
| All access from the internet | `docker compose stop caddy` |
| The server, keeping the database | `docker compose stop server` |
| Backups, so that no new copy replaces today's and none is removed | `docker compose stop backup` |

While the server is stopped the retention job does not run; while the backup
service is stopped there are no backups. Start both again as soon as you can
(`docker compose start server backup caddy`, `gh workflow enable deploy-staging.yml`).

If the cause is in the code, fix it with a pull request or a revert
([Rollback](../deploy.md#rollback)). An image from before moderation does not
enforce mutes and bans.

A moderator account that is misused: the owner removes the role in the
moderation panel.

## 2. Change the keys

Change every key that could have been seen. Names only: never write a value
down here or in the record. GitHub secrets are under Settings › Secrets and
variables › Actions; a changed one takes effect on the next deploy (re-run the
latest deploy-staging run).

| Key | Where to change it | What stops or changes |
|---|---|---|
| `STAGING_GITHUB_CLIENT_SECRET` (server: `LAMBDARIA_GITHUB_CLIENT_SECRET`) | New client secret in the GitHub OAuth app, delete the old one; then the secret | Sign-in fails until the deploy. Players already signed in stay |
| Player sessions | `DELETE FROM sessions;` (see below) | Everyone signs in again |
| `POSTGRES_PASSWORD`, `DATABASE_URL` (`db.env` on the VM) | `docker compose exec db psql -U lambdaria -c '\password'`, put the same new value in both lines of `/opt/lambdaria/db.env` (use `openssl rand -hex 32`), then `docker compose up -d server db backup` | Server and backup lose the database until recreated |
| Guest receipts key (`server_keys`, name `receipts`) | `DELETE FROM server_keys WHERE name = 'receipts';` then `docker compose restart server` (the server keeps the key in memory) | Guests' saved proofs stop counting |
| Ban marks key (`server_keys`, name `ban_marks`) | `DELETE FROM server_keys WHERE name = 'ban_marks';` **Think first** | Bans of already deleted accounts stop being enforced; old marks cannot be made again |
| `STAGING_HOLD_KEYS` (server: `LAMBDARIA_HOLD_KEYS`) | Follow [The key of held reports](../deploy.md#the-key-of-held-reports). Never drop the old key while a report needs it | Nothing, if the old key stays second in the list. Release and hold reports again as deploy.md says |
| `STAGING_R2_ACCESS_KEY_ID`, `STAGING_R2_SECRET_ACCESS_KEY` | New R2 API token in Cloudflare, revoke the old; update the secrets | Backups fail until the deploy |
| `CLOUDFLARE_API_TOKEN` | Roll or revoke it in Cloudflare; update the secret | The web client's deploy fails until updated |
| `STAGING_ORIGIN_CERT`, `STAGING_ORIGIN_KEY` | [Creating the origin certificate](../deploy.md#creating-the-origin-certificate) and [Rotating it](../deploy.md#rotating-the-certificate-or-changing-the-caddyfile); revoke the old one | Nothing if the new pair is installed before the old is revoked |
| `STAGING_SSH_KEY` | New pair (`ssh-keygen -t ed25519`); put the public line in `~/.ssh/authorized_keys` of `deploy` on the VM, remove the old line, update the secret. This setup is not described elsewhere in the repository | Deploys fail if the secret and the VM differ |
| `STAGING_SSH_KNOWN_HOSTS`, `STAGING_SSH_HOST`, `STAGING_SSH_USER` | Only if the VM changes: [known hosts](../deploy.md#creating-staging_ssh_known_hosts) | Deploys fail until they match |
| Quiz deploy key (`quiz-key` on the VM) | [The quiz deploy key](../deploy.md#the-quiz-deploy-key) | The quiz is not fetched until the new key is authorized |

SQL runs like this:

```sh
cd /opt/lambdaria
docker compose exec db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB"'
```

Not secrets, but check them for changes: `STAGING_LOGIN_ALLOWLIST`,
`STAGING_OWNERS`, `STAGING_GITHUB_CLIENT_ID`, `CLOUDFLARE_ACCOUNT_ID`,
`STAGING_R2_ACCOUNT_ID`, `STAGING_R2_BUCKET`, and the deploy keys and
collaborators of the repositories.

Also change the passwords, and check two-factor and active sessions, of the
people's own GitHub, Cloudflare, Oracle Cloud and contact mailbox accounts.

A leaked backup or database holds `server_keys`: change both of those keys (with
the warning above). It holds session hashes, not the tokens. Old backups keep
old keys for up to 30 days.

## 3. Write down what happened

Every incident is recorded, **notified or not** (GDPR Art. 33(5)). Copy this
into a private place.

```text
Incident number / title:
Found at (UTC):            By whom / how:
Personal data known to be affected since (UTC):
Began / ended (UTC):
What happened (facts, then suspicions, marked as such):
Cause:
Data involved (tables, columns, logs, backups):
Sensitive, authentication, or adolescents' data involved (yes/no, which):
Number of people affected (of these, under 18):    Number of records:
Security measures before:
Likely consequences and risk to people:
Containment and fixes (with times):
Keys changed (names only):
Decision: authority (yes/no) and people (yes/no). Reasons:
Notifications sent (when, to whom, how, text):
If late or not notified: why:
Follow-up tasks:
Closed on:                 Keep until:
```

How long to keep it: at least 5 years under Resolução CD/ANPD 15/2024, Art. 10,
as read in a [copy published by a Brazilian state government](https://www.lgpd.ms.gov.br/wp-content/uploads/2024/05/REGULAMENTO-DE-COMUNICACAO-DE-INCIDENTE-DE-SEGURANCA-ABRIL-2024-ANPD-.pdf)
(read on 2026-12-24). To confirm against the official publication. Until then,
keep it 5 years.

## 4. Decide whether to notify

Decide from what you know now. Do not wait for the whole story.

| Question | If yes |
|---|---|
| Is a risk to people's rights unlikely (for example, the data was encrypted and the key is safe)? | GDPR: no notice to the authority; record why |
| Otherwise | GDPR Art. 33: tell the supervisory authority |
| Is the risk to people **high**? | GDPR Art. 34: tell them too. Exceptions: the data was unreadable (encrypted), or later measures removed the high risk. If telling each one is out of proportion, tell the public |
| May it cause relevant risk or damage? | LGPD Art. 48: tell the ANPD and the people |

For the LGPD, Resolução CD/ANPD 15/2024, Art. 5 (same copy, to confirm) counts
a risk as relevant when people's rights may be significantly affected and the
data includes, among others: data of children, adolescents or elderly people,
sign-in data (logins, tokens, passwords), sensitive data, or data on a large
scale. **Players of 16 and 17, and logins and sessions, are in our data: expect
to notify.**

## 5. Notify

| To | Deadline |
|---|---|
| GDPR supervisory authority | Without undue delay and, where feasible, within **72 hours** of knowing (Art. 33(1)). Later: give the reasons |
| People (GDPR) | Without undue delay (Art. 34(1)) |
| ANPD and the people (LGPD) | **Three business days**, unless a specific law sets another; **20 business days** to complete the information |

The LGPD deadlines are on the ANPD's page
[Comunicado de incidente de segurança](https://www.gov.br/anpd/pt-br/canais_atendimento/agente-de-tratamento/comunicado-de-incidente-de-seguranca-cis)
(read on 2026-12-24), which also has the form to use. Longer deadlines for
small agents exist; do not count on them without confirming that we are one.

Which GDPR authority is the right one for this project, and whether the GDPR
applies to it: **to confirm**. Find this out before an incident.

**Tell the authority** (GDPR Art. 33(3); LGPD Art. 48 §1): what happened and
the kinds of data and people, with numbers; the contact (privacy@lambdaria.dev);
likely consequences; security measures, before and after; what was done to
reduce harm; reasons for any delay. Send what you have and add the rest later.

**Tell the people**, in plain words, in Portuguese and English: what happened
and when you learned it, which of their data, the risk to them, what we did,
what they can do, and the contact (GDPR Art. 34(2)). We hold no e-mail
addresses of players, and the game has no message to one player. So the notice
is public: on the site and in the repository, with no personal data in it. How
this meets the duty to tell each person: to confirm.

## 6. Afterwards

- [ ] Start again what you stopped, and enable the deploy workflow.
- [ ] Check [the health and a deploy](../deploy.md#checking-a-deploy).
- [ ] Complete the record and send the authority what was missing.
- [ ] Fix the cause; add a test or a check where you can.
- [ ] Update [records.md](records.md), the policy and this file if they were wrong.
- [ ] Delete copies of logs and dumps that the record does not need.
