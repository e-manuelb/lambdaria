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

Do these in order. All commands on the VM run in `/opt/lambdaria`:

```sh
ssh deploy@<vm address>
cd /opt/lambdaria
```

**1.1 Stop deploys.** A deploy starts everything again. On your computer:

```sh
gh workflow disable deploy-staging.yml
gh run list --workflow deploy-staging.yml    # the bare name does not find a disabled workflow
gh run cancel <run id>    # only if one is queued or running
```

**1.2 Save the logs.** They are lost when a container is recreated.

```sh
(umask 077; docker compose logs --no-color --timestamps > ~/incident-$(date -u +%FT%H%M%S).log)
```

**1.3 Stop the backup service and save a copy of the backup.** Each start of
that service replaces today's dump and removes the old ones.

```sh
docker compose stop backup
(umask 077; docker compose run --rm --no-TTY --no-deps backup fetch YYYY-MM-DD </dev/null > ~/incident-backup-YYYY-MM-DD.sql.gz)
gunzip -t ~/incident-backup-YYYY-MM-DD.sql.gz
```

Use the UTC date of the last `uploaded` line in the backup log. Also fetch the
days before the incident if the data may have been changed. If the database
itself may have been changed, keep its present state too:

```sh
(umask 077; docker compose exec -T db sh -c 'pg_dump -U "$POSTGRES_USER" --no-owner --no-privileges "$POSTGRES_DB"' </dev/null | gzip > ~/incident-database.sql.gz)
```

These files hold personal data. Keep them with the record, not in this
repository, and delete them when the record no longer needs them.

**1.4 Close what you need to close.**

| To stop | Command |
|---|---|
| All access from the internet | `docker compose stop caddy` |
| The server too (it also stops the retention job) | `docker compose stop server` |

A moderator account that is misused: the owner removes the role in the
moderation panel. If the game is already closed:
`DELETE FROM moderators WHERE account_id = 123;` (see the SQL block below).

From here on, `docker compose start`, `restart` and `up` open things again.
`up -d caddy` also starts the server. Use them only where a step says so.

**1.5 If the cause is in the code,** prepare a pull request or a revert
([Rollback](../deploy.md#rollback)). Do not merge it yet: see step 2.3. An
image from before moderation does not enforce mutes and bans.

## 2. Change the keys

Change every key that could have been seen. Names only: never write a value
down here or in the record.

SQL runs like this (the database stays running):

```sh
docker compose exec db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB"'
```

### 2.1 On the VM, with the game still closed

| Key | What to do | What stops or changes |
|---|---|---|
| Player sessions | `DELETE FROM sessions;` If the server is running, also `docker compose up -d --force-recreate server`: open game connections are checked only when they start | Everyone signs in again |
| `POSTGRES_PASSWORD`, `DATABASE_URL` (`db.env`) | `docker compose exec db psql -U lambdaria -c '\password'`; put the same new value (from `openssl rand -hex 32`) in both lines of `db.env`; then `docker compose up -d db`, adding `server` only if it was running | Server and backup read the new value when next started with `up -d`; a plain `start` keeps the old one |
| Guest receipts key (`server_keys`, name `receipts`) | `DELETE FROM server_keys WHERE name = 'receipts';` If the server is running, `docker compose up -d --force-recreate server` (it keeps the key in memory; a plain `restart` would keep old settings) | Guests' saved proofs stop counting |
| Ban marks key (`server_keys`, name `ban_marks`) | **Think first.** Run both statements together, as below | Every ban of an account already deleted is lost for good: those people can sign up again |

```sql
BEGIN;
UPDATE sanctions SET ban_mark = NULL WHERE ban_mark IS NOT NULL;
DELETE FROM server_keys WHERE name = 'ban_marks';
COMMIT;
```

Never delete that key alone. While a marked ban is active and the key is
missing, the server cannot check anybody, so **every first-time sign-in is
refused**.

**If you restore a backup** ([Replacing the live data](../deploy.md#replacing-the-live-data-with-a-backup)),
it brings back what this step and step 1.4 removed: sessions (a stolen one
works again), both keys of `server_keys`, the ban marks and a removed
moderator. Block C of that procedure starts the server, so:

1. Before block A, `docker compose stop caddy`. Leave it stopped until step 2.3
   or 6, so that block C does not open the game to anybody.
2. After `B done` and **before pasting block C**, run in the restored database
   `DELETE FROM sessions;` and, again, every SQL statement you ran in this
   step. If you removed a moderator in step 1.4, **in the panel or with SQL**,
   also run `DELETE FROM moderators WHERE account_id = 123;`: the backup has
   the role again. Block C then makes any new ban marks with the new key.
3. Paste C, then D. C prints that the game is open; with `caddy` stopped it is
   not. If you changed `db.env`, run `docker compose up -d server backup` after
   C: its plain `start` keeps the old password.
4. Read [what a backup still brings back](../deploy.md#replacing-the-live-data-with-a-backup)
   (at the end of that section): sanctions, decisions and held reports are also
   as they were that day. If you removed a moderator, look at what they did.

If C already ran without point 2: `docker compose stop caddy server`, run the
statements, then `docker compose up -d server`. Clearing the ban marks at that
point also loses those that C had just made.

### 2.2 At the provider and in GitHub secrets

GitHub secrets are under Settings › Secrets and variables › Actions. A changed
one reaches the VM only with a deploy (step 2.3). Save the backup copy (1.3)
before revoking the R2 token: the VM needs the old one to fetch.

| Key | Where to change it | What stops or changes |
|---|---|---|
| `STAGING_GITHUB_CLIENT_SECRET` (server: `LAMBDARIA_GITHUB_CLIENT_SECRET`) | New client secret in the GitHub OAuth app, delete the old one; then the secret | Sign-in fails until the deploy. Players already signed in stay |
| `STAGING_HOLD_KEYS` (server: `LAMBDARIA_HOLD_KEYS`) | Follow [The key of held reports](../deploy.md#the-key-of-held-reports). Never drop the old key while a report needs it | Nothing, if the old key stays second in the list. Release and hold reports again after the game is open, as deploy.md says |
| `STAGING_R2_ACCESS_KEY_ID`, `STAGING_R2_SECRET_ACCESS_KEY` | New R2 API token in Cloudflare, revoke the old; update the secrets | Backups fail until the deploy |
| `CLOUDFLARE_API_TOKEN` | Roll or revoke it in Cloudflare; update the secret | The web client's deploy fails until updated |
| `STAGING_ORIGIN_CERT`, `STAGING_ORIGIN_KEY` | [Creating the origin certificate](../deploy.md#creating-the-origin-certificate) and [Rotating it](../deploy.md#rotating-the-certificate-or-changing-the-caddyfile); revoke the old one | If revoked before the deploy, the site fails until the deploy |
| `STAGING_SSH_KEY` | New pair (`ssh-keygen -t ed25519`); put the public line in `~/.ssh/authorized_keys` of `deploy` on the VM, remove the old line, update the secret. This setup is not described elsewhere in the repository | Deploys fail if the secret and the VM differ |
| `STAGING_SSH_KNOWN_HOSTS`, `STAGING_SSH_HOST`, `STAGING_SSH_USER` | Only if the VM changes: [known hosts](../deploy.md#creating-staging_ssh_known_hosts) | Deploys fail until they match |
| Quiz deploy key (`quiz-key` on the VM) | [The quiz deploy key](../deploy.md#the-quiz-deploy-key) | The quiz is not fetched until the new key is authorized |

Not secrets, but check them for changes: `STAGING_LOGIN_ALLOWLIST`,
`STAGING_OWNERS`, `STAGING_GITHUB_CLIENT_ID`, `CLOUDFLARE_ACCOUNT_ID`,
`STAGING_R2_ACCOUNT_ID`, `STAGING_R2_BUCKET`, and the deploy keys and
collaborators of the repositories.

Also change the passwords, and check two-factor and active sessions, of the
people's own GitHub, Cloudflare, Oracle Cloud and contact mailbox accounts.

A leaked backup or database holds `server_keys`: change both of those keys (with
the warning above). It holds session hashes, not the tokens. Old backups keep
old keys for up to 30 days.

### 2.3 Deploy, which ends the containment

**A deploy opens the game again** and starts the backup service, which replaces
today's dump and removes dumps past 30 days. Do it only when:

- the cause is closed (or the fix is the thing being deployed);
- the backup copy of step 1.3 is saved.

Then, on your computer, `gh workflow enable deploy-staging.yml`, and only then:

- **with a code fix:** merge it; its deploy also carries the new secrets;
- **without one:** re-run the last run that **published**. The newest run in
  the list is often a `skipped` one: re-running it is skipped again, and the
  new secrets never reach the VM.

  ```sh
  gh run list --workflow deploy-staging.yml --status success --limit 1
  gh run rerun <run id>
  gh run watch <run id>
  gh run view <run id>    # all three jobs must show as done, none skipped
  ```

  If it fails with "Not published", the VM runs a newer commit than that run:
  re-run the run of that commit, all jobs.

If nothing needs a deploy, do not run one: step 6 opens the game again.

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

For the LGPD, Resolução CD/ANPD 15/2024, Art. 5 has a test with two parts, and
**both** must be true (same copy as above, **to confirm** against the official
text):

1. the incident may significantly affect people's interests and fundamental
   rights (for example, it stops them using a service, or causes material or
   moral damage, such as harm to reputation, fraud or identity theft); **and**
2. it involves at least one of: sensitive data; data of children, adolescents or
   elderly people; financial data; sign-in (authentication) data in systems;
   data under legal, judicial or professional secrecy; data on a large scale.

Players of 16 and 17, and sign-in data, are in our data, so the second part is
often true. Judge the first part for each incident and write the reasons down.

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

**Tell the GDPR authority** (Art. 33(3)): the kind of breach, the categories and
approximate numbers of people and records; the contact
(privacy@lambdaria.dev); likely consequences; what was done and is proposed.
Send what you have and add the rest later.

The next two parts about the LGPD come from the copy of Resolução CD/ANPD
15/2024 linked in step 3, which is not the official publication: **to confirm**
against it.

**Tell the ANPD** (Art. 6), on its electronic form (§4):

- nature and category of the data;
- number of people affected, with the number of adolescents (and children or elderly people);
- security measures before and after;
- risks and possible effects on people;
- reasons for any delay;
- what was or will be done to undo or reduce the effects;
- the date of the incident, if it can be known, and the date we learned of it;
- the data of the officer (encarregado) or of who represents the controller;
- identification of the controller and, if it applies, a statement that it is a small agent;
- identification of the processor, if it applies;
- description of the incident, with the root cause if known;
- the total number of people whose data is processed in the affected activity.

It is filed by the controller through the officer, with proof of their link to
it, or through an appointed representative, with the instrument that gives the
powers (§5); those documents go with the notice, within the same deadline (§6).
The project names no officer or representative: who files, and with what proof,
is **to confirm**. Settle this before an incident.

**Tell the people** (Art. 9), in plain words, in Portuguese and English:

- nature and category of the data affected;
- technical and security measures that protect the data;
- risks and possible effects on them;
- reasons for any delay;
- what was or will be done to undo or reduce the effects, and what they can do;
- the date we learned of the incident;
- the contact (privacy@lambdaria.dev) and, if there is one, the officer's.

For the GDPR, include the contact, the likely consequences and the measures
(Art. 34(2)).

- Tell each person directly, where that is possible (Art. 9 §1). We hold no
  e-mail addresses of players, and the game has no message to one player. If a
  direct notice is not possible, or not everybody can be identified, publish it
  where it is easy to see (the site, the repository), **for at least three
  months** (§3), with no personal data in it. A notice on the site needs a
  deploy, which ends the containment (step 2.3); one in the repository does not.
- Then file with the ANPD a statement that the people were told, and by which
  means, **within 3 business days after the notice deadline ends** (§4).

Whether a public notice is enough in our case: to confirm.

## 6. Afterwards

- [ ] If no deploy ran in step 2.3: `gh workflow enable deploy-staging.yml` on your computer, then on the VM `docker compose up -d server db caddy`. After a restore, only once the statements of its point 2 (step 2.1) were run.
- [ ] Start the backups again if they are stopped, only once the copy of step 1.3 is saved: `docker compose up -d backup`. This replaces today's dump.
- [ ] Check [the health and a deploy](../deploy.md#checking-a-deploy).
- [ ] Complete the record and send the authority what was missing.
- [ ] Fix the cause; add a test or a check where you can.
- [ ] Update [records.md](records.md), the policy and this file if they were wrong.
- [ ] Delete copies of logs and dumps that the record does not need.
