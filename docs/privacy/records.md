# Records of processing

What Lambdaria keeps about people, why, for how long and who gets it (GDPR
Art. 30; LGPD Art. 37). It describes what the code does. What players are told
is in the [privacy policy](../legal/privacy.en.md). No lawyer has reviewed
either one, and this is not legal advice. Incidents: [incident.md](incident.md).

## Checking this file after a migration

Every table has a `###` heading here. These two lists must be equal (run from
the repository root; no output means they match):

```sh
diff <( { sed -nE 's/^CREATE TABLE ([a-z_]+).*/\1/p' crates/server/migrations/*.sql; echo _sqlx_migrations; } | sort) \
     <(sed -nE 's/^### `([a-z_]+)`.*/\1/p' docs/privacy/records.md | sort)
grep -nE 'DROP TABLE|RENAME|ADD COLUMN|DROP COLUMN' crates/server/migrations/*.sql
```

Read the second output by hand: every added column is named under its table
below, and every dropped one is gone. A new retention rule, export field or
recipient changes this file in the same PR.

## Controller and the Art. 30 items

| Item | Here |
|---|---|
| Controller | The Lambdaria project, as the policy names it. No person is named. Whether that is enough (GDPR Art. 13(1)(a), LGPD Art. 9): to confirm |
| Contact | privacy@lambdaria.dev |
| Representative (GDPR Art. 27), data protection officer (LGPD Art. 41) | None named. Whether one is needed: to confirm |
| Purposes | Run the game and its accounts; save progress; room chat; friends and direct messages; safety and moderation; security; backups; answer requests |
| Categories of people | Players with an account; guests; moderators and owners; people who write to the contact address |
| Categories of data | GitHub identity; profile; age and terms confirmation; sign-in sessions; learning progress; duel rating; linked GitHub project; chat, direct messages and reports; friendships and friend requests; sanctions and appeals; IP address (at Cloudflare and in error logs); e-mail address of who writes to us |
| Recipients | See [Who else gets data](#who-else-gets-data) |
| Transfers to other countries | The providers below work outside the player's country. The regions used and the safeguards (GDPR Arts. 44 to 49, LGPD Arts. 33 to 36): to confirm |
| Erasure time limits | In each entry below |
| Security measures (GDPR Art. 32(1)) | See [Security measures](#security-measures) |

GDPR Art. 30(5) does not exempt us by size alone when processing is not
occasional. Whether the project is a small agent under Resolução CD/ANPD
2/2022, which allows a simplified record (Art. 9): to confirm. This file is
written in full, so it does not depend on that.

**Age.** Accounts are for people 16 or older, by their own declaration
(ADR 049). Players of 16 and 17 are adolescents under Brazilian law. What that
adds (LGPD Art. 14 and other law): to confirm.

## Legal basis

The project's working choice. **All of it is to confirm**: the plan records
these points as not settled.

| Short name | GDPR | LGPD |
|---|---|---|
| Contract | Art. 6(1)(b), needed to give the service the player asked for | Art. 7 V |
| Legitimate interest | Art. 6(1)(f), safety of players and of the service | Art. 7 IX |

Still open: the basis for keeping the ban mark and held evidence after an
account is deleted (LGPD Art. 16 does not list legitimate interest among the
reasons to keep data after processing ends).

## Periods

One hourly job deletes what is past its period (`crates/server/src/retention.rs`,
ADR 048). It also runs when the server starts, and by hand with the
`run-retention` command. A period can therefore be over for about an hour
before the row goes. It does not run while the server is stopped. "Cascade"
means the database deletes the row with the account; "unlinked" means it keeps
the row and empties the account column.

## Tables

Where a table has an account column, each of its rows is personal data.
"Personal" names the columns that identify or describe a person. "Export" is
"Download my data" (`GET /me/export`, `crates/server/src/privacy.rs`).

### `accounts`

- Personal: `id`, `display_name`, `lang`, `track`, `look`, `age_confirmed_at`, `terms_version`, `terms_accepted_at`, `profile_done_at`, `name_reset_at`, `name_reset_message`, `created_at`
- Other: none
- Why: the account, the profile, and proof of the age and terms confirmation; an account whose `terms_version` is not the current one is asked to accept again. `name_reset_at` and `name_reset_message` are when a moderator reset an offensive name and what they wrote to the player; the old name is not kept, except in a report held before the reset, with its sealed content
- Basis: contract
- Kept: until the player deletes the account. No period for unused accounts. `name_reset_at` and `name_reset_message` are erased when the player saves a new name
- Who: the player; other players see the name and look; moderators see the name, and the account's age in days in a report
- On deletion: deleted
- Export: all columns

### `auth_identities`

- Personal: `id`, `account_id`, `provider`, `provider_user_id`, `login`, `created_at`
- Other: none
- Why: sign-in with GitHub (ADR 026). No e-mail or password is asked for
- Basis: contract
- Kept: as the account
- Who: the server; the owner of the database
- On deletion: cascade
- Export: `provider`, `provider_user_id`, `login`, `created_at`

### `sessions`

- Personal: `token_hash` (SHA-256 of the cookie's token), `account_id`, `created_at`, `expires_at`
- Other: none
- Why: keep the player signed in
- Basis: contract
- Kept: 30 days; deleted on sign-out; expired ones by the job
- Who: the server
- On deletion: cascade
- Export: `created_at`, `expires_at`

### `messages`

- Personal: `id`, `account_id`, `text`, `room`, `created_at`, `hidden_at`
- Other: none
- Why: room chat
- Basis: contract
- Kept: 30 days (the job)
- Who: players in the room, with the sender's name. Once a moderator hides it (`hidden_at`, ADR 066), only its author, on the screen where it already was
- On deletion: cascade
- Export: the player's own messages, hidden ones too. Not `hidden_at`: it would say that somebody reported the message

### `mutes`

- Personal: `muter_id`, `muted_id`, `created_at`, `handle` (random id the client uses)
- Other: none
- Why: a player hides another's messages
- Basis: contract
- Kept: until undone or either account is deleted
- Who: only the player who muted
- On deletion: cascade, both directions
- Export: those the player made (`muted_id`, `handle`, `created_at`)

### `blocks`

- Personal: `blocker_id`, `blocked_id`, `created_at`, `handle`
- Other: none
- Why: a player blocks another. A block also deletes the friendship and the friend requests between the two (ADR 055)
- Basis: contract; legitimate interest (safety)
- Kept: until undone or either account is deleted
- Who: only the player who blocked
- On deletion: cascade, both directions
- Export: those the player made (`blocked_id`, `handle`, `created_at`)

### `friendships`

- Personal: `low_id`, `high_id` (the two accounts), `since`, `handle` (random id the client uses)
- Other: none
- Why: friends (ADR 055)
- Basis: contract
- Kept: until either of the two removes the friend or blocks the other, or either account is deleted. No period
- Who: each of the two sees the other's name in the friends list, whether they are online and which place of the game they are in. The owner of the database
- On deletion: cascade, from either account
- Export: the other person's display name and `since`

### `friend_requests`

- Personal: `sender_id`, `recipient_id`, `sent_at`, `declined_at`, `handle`
- Other: none
- Why: asking to be friends (ADR 055). A declined request stays, so the sender cannot tell a refusal from no answer
- Basis: contract
- Kept: deleted when the two become friends, when either blocks the other or when either account is deleted. Otherwise 30 days after `sent_at`, declined or not: from then on it counts for nothing, and the job deletes it
- Who: the sender and the recipient see each other's name. A declined request leaves the recipient's list and stays in the sender's as waiting; the sender is never told of `declined_at`. The owner of the database
- On deletion: cascade, from either account
- Export: of requests sent, the recipient's display name and `sent_at`; of requests received, the sender's display name, `sent_at` and `declined_at`

### `direct_messages`

- Personal: `id`, `sender_id`, `recipient_id`, `text`, `created_at`, `read_at`, `hidden_at`
- Other: none
- Why: friends write to each other (ADR 059). `read_at` is when the recipient read it, for the count of unread messages
- Basis: contract
- Kept: 30 days (the job). Ending the friendship or a block hides them from both, but does not delete them
- Who: the two friends; once a moderator hides it (`hidden_at`, ADR 066), only its sender. Moderators only through a report, which copies the reported message and the ones just before it. The owner of the database
- On deletion: cascade, from either account
- Export: of messages sent, the recipient's display name, `text` and `created_at`, hidden ones too. Not `hidden_at`: only the friend can have reported it, so it would say who did. Those received are not included

### `reports`

- Personal: `id`, `reporter_id`, `reported_id`, `room`, `message_id`, `details`, `category`, `status`, `created_at`, `decided_at`, `held_at`, `outcome_seen_at`
- Other: none
- Why: moderation
- Basis: legitimate interest
- Kept (the job): 90 days after creation if open; 30 days after the decision if dismissed; 90 days after the end of the sanction it led to; 90 days after the decision otherwise. A held report stays until the owner releases it (ADR 054)
- Who: moderators (they see the reporter's and the reported player's names); the owner. The reported player never learns who reported
- On deletion: reporter's account: cascade. Reported account: unlinked
- Export: the reports the player made (not `reporter_id` or `held_at`; a held one past its period is left out). Reports about the player are not included

### `report_messages`

- Personal: `report_id`, `account_id`, `message_id`, `text`, `sent_at`
- Other: none
- Why: the context of a report (a copy, so it outlives the chat)
- Basis: legitimate interest
- Kept: as its report
- Who: moderators, with the senders' names
- On deletion: the sender's lines are unlinked and stay with the report; all lines go when the report goes
- Export: only the player's own lines in their own reports that are not held

### `question_reports`

- Personal: `id`, `account_id`, `place`, `source`, `question`, `variant`, `lang`, `category`, `details`, `created_at`
- Other: `quiz_digest`, `closed_at`
- Why: finding and correcting problems in the game's questions, and the limit of 10 reports an hour
- Basis: legitimate interest (to confirm)
- Kept: 90 days after closing, or 1 year after sending if nobody closed it (the job)
- Who: moderators and the owner, without the reporter's name or id
- On deletion: cascade
- Export: the player's own reports, open and closed

### `moderators`

- Personal: `account_id`, `handle`, `created_at`
- Other: none
- Why: the moderator role (ADR 046). Owners are not stored here: they are in the server setting `LAMBDARIA_OWNERS`
- Basis: legitimate interest
- Kept: until the role is removed, the account is banned, or the account is deleted
- Who: the owner
- On deletion: cascade
- Export: whether the player is a moderator

### `sanctions`

- Personal: `id`, `account_id`, `report_id`, `kind`, `rule`, `message`, `starts_at`, `ends_at`, `lifted_at`, `ban_mark`, `appeal_text`, `appealed_at`, `appeal_outcome`, `appeal_decided_at`
- Other: none
- Why: mutes, bans and appeals. `ban_mark` is an HMAC-SHA256 of the GitHub id, written only when a banned account is deleted, to stop a new sign-up
- Basis: legitimate interest
- Kept: 365 days after the sanction ended, and as long as a history entry names it. `ban_mark` is erased by the job once the ban is over
- Who: the player (never who decided or who reported); moderators; the owner for appeals
- On deletion: unlinked; `appeal_text` is erased; `ban_mark` is added if a ban is active
- Export: `kind`, `rule`, `message`, the dates and the appeal fields

### `mod_actions`

- Personal: `id`, `actor_id`, `target_id`, `report_id`, `sanction_id`, `kind`, `created_at`
- Other: none
- Why: accountability of moderation. An entry of the kind `message_hidden` (ADR 066) says whose message was hidden and from which report, not what it said
- Basis: legitimate interest
- Kept: 365 days after the entry; an entry about a sanction also until 365 days after that sanction ended
- Who: moderators see entries with the names of who did it and about whom
- On deletion: unlinked (`actor_id`, `target_id`)
- Export: `kind` and `created_at` of what the player did as a moderator. History about the player is not included

### `held_reports`

- Personal: `report_id`, `reporter_id`, `reported_id`, `status`, `created_at`, `held_at`, `sealed` (the encrypted report, with the names used then)
- Other: `key_id`, `nonce`
- Why: keep a serious report as evidence (ADR 054). Encrypted with AES-256-GCM; the key is not in the database
- Basis: legitimate interest; a legal duty to keep or report it: to confirm
- Kept: until the owner releases it. The job never touches it
- Who: the owner only
- On deletion: stays; the account columns are unlinked, the names inside stay
- Export: not included

### `account_deletions`

- Personal: `account_id` (the number of a deleted account), `deleted_at`
- Other: none
- Why: delete the account again after a restore from a backup
- Basis: legitimate interest (honouring the deletion)
- Kept: 30 days (the job), as long as a backup
- Who: the owner of the database
- On deletion: the row is written then
- Export: not included (the account is gone)

### `progress_chapters`

- Personal: `account_id`, `master_id`, `required_done`, `extra_done_at`, `master_done_at`, `updated_at`
- Other: none
- Why: learning progress
- Basis: contract
- Kept: as the account
- Who: the server; indirectly the public, since a stage badge shows only when its island was won
- On deletion: cascade
- Export: all but `account_id`

### `boss_victories`

- Personal: `account_id`, `boss_id`, `first_won_at`
- Other: none
- Why: learning progress
- Basis: contract
- Kept: as the account
- Who: the server; indirectly the public, since a stage badge shows only when its island was won
- On deletion: cascade
- Export: all but `account_id`

### `reviews`

- Personal: `account_id`, `master_id`, `step`, `due_at`, `needs_review`, `last_at`
- Other: none
- Why: the spaced review schedule (ADR 031)
- Basis: contract
- Kept: as the account
- Who: the server
- On deletion: cascade
- Export: all but `account_id`

### `duel_ratings`

- Personal: `account_id`, `rating`, `won`, `drawn`, `lost`
- Other: none
- Why: pairing in the duel queue, and the player's own record (ADR 058)
- Basis: contract
- Kept: as the account
- Who: the server
- On deletion: cascade
- Export: all but `account_id`

### `build_projects`

- Personal: `id`, `account_id`, `track`, `repo_id`, `full_name` (holds the GitHub login or organisation), `default_branch`, `show_on_profile`, `linked_at`
- Other: none
- Why: build mode, the player's linked repository
- Basis: contract
- Kept: until unlinked or the account is deleted
- Who: the player. **Anyone, without signing in**, can ask for the public profile of a player who is online (`GET /build/profile/{handle}`): it shows the badges of stages passed (with their island won) and incidents fixed, by track, and the project XP, whatever `show_on_profile` says. The repository name is shown only if it is on. GitHub (the server asks its public API about the repository, ADR 042)
- On deletion: cascade
- Export: `track`, `repo_id`, `full_name`, `default_branch`, `show_on_profile`, `linked_at`

### `build_results`

- Personal: `project_id`, `kind`, `item`, `status`, `commit_sha`, `issue_number`, `offered_at`, `checked_at`
- Other: none
- Why: build mode results read from GitHub. No source code is stored
- Basis: contract
- Kept: as its project
- Who: the player; anyone, through the public profile, as said under `build_projects`
- On deletion: cascade with the project
- Export: all, with the project's `track` and `full_name`

### `server_keys`

No personal data: the server's HMAC keys (`name`, `key`, `created_at`), for
guest receipts and ban marks. A secret; kept without a period; not exported.

### `content_versions`

No personal data: lesson versions; the import keeps the active one and the one before.

### `content_lessons`

No personal data: lesson texts of a version.

### `content_outline`

No personal data: the outline of a version.

### `content_assessment`

No personal data: the quiz questions of a version.

### `_sqlx_migrations`

No personal data: sqlx's list of the migrations already applied.

## Data outside the database

| Data | What and why | Kept | Who |
|---|---|---|---|
| Backups | A daily `pg_dump` of the whole database, gzipped, so also `held_reports` (still encrypted) and `server_keys` (`deploy/staging/backup.sh`). To recover from loss | Copies more than 30 days old are removed after each successful upload; if uploads fail, nothing is removed | Cloudflare R2, private bucket; the owner |
| Restore files | A restore writes dumps and lists of deleted accounts on the VM ([deploy.md](../deploy.md#replacing-the-live-data-with-a-backup)) | Removed by hand, within 30 days | The owner |
| Container logs | Server, database, backup and Caddy output. The server mostly logs counts and fixed texts, but some error lines carry the database's own message, which can quote stored values (`crates/server/src/ws.rs`; comment in `crates/server/src/moderation/routes.rs`). PostgreSQL's own log can quote values and statements too; the repository sets no log option for it. Caddy has no access log; its error lines can include the IP address and request headers | By size only: 3 files of 10 MB per container, no time limit; gone when a container is recreated | The owner |
| Session cookie | `__Host-lambdaria_session` | 30 days | The player's browser |
| Sign-in cookie | `__Host-lambdaria_oauth`: state, 16+ confirmation, language | 10 minutes | The player's browser |
| Browser storage | `lambdaria.guest.receipts.v1` (signed proofs of a guest's progress, valid 30 days), `lambdaria.policy.v1` (the date of the last privacy policy the player was told of), `lambdaria.theme.v1`, `lambdaria.visited.v1`, `lambdaria.workshop.done.v1`, `lambdaria.workshop.runtime.v1` | Until the player clears the site's data | The player's browser; receipts are sent to the server when claimed |
| Guests | Random name and look, in the server's memory | While connected | Players in the room |
| Sign-in in progress | Pending sign-ins, in the server's memory | Minutes | The server |
| GitHub token | Used once to read the id and login, never stored; no permission scopes are asked | Not kept | The server |
| E-mail to the project | Requests and reports sent to privacy@lambdaria.dev, with the sender's address. Basis: legitimate interest, and a legal duty for data requests (to confirm) | No period set: to confirm | The owner; Cloudflare Email Routing; the mailbox it forwards to |
| Incident records | See [incident.md](incident.md). Outside this repository | 5 years (to confirm) | The owner |

## Who else gets data

| Who | Role | What |
|---|---|---|
| Oracle Cloud (ADR 005) | Hosting of the server VM | All the database and the logs |
| Cloudflare | Proxy in front of the game, hosting of the web client, backup storage, e-mail routing | Traffic and IP addresses; the backups; mail to the contact address |
| GitHub | Sign-in provider; public API for linked repositories | That the player signs in to Lambdaria; names of linked repositories |
| The mailbox provider | Receives the forwarded mail | The mail |
| Moderators and the owner | People of the project | As in the tables above |
| Other players | | Name, look, chat messages. Friends, and the two sides of a friend request, see each other's name in their lists; friends also see each other online, with the place of the game, and read the direct messages between them |
| Anyone, while the player is online | | Build mode badges and project XP; the repository name only if the player turned it on |

No ads, analytics or tracking, and no data is sold. Data processing terms with
these providers, and whether each acts as a processor or as a controller of its
own: to confirm. Data would also be given to an authority when the law requires
it; no procedure for that exists yet (to confirm).

## Security measures

- HTTPS through Cloudflare, and a certificate between Cloudflare and the server; the VM accepts ports 80 and 443 only from Cloudflare ([deploy.md](../deploy.md)).
- The database port is not published; its password is random and made on the VM.
- No passwords of players. Session tokens are stored as SHA-256; cookies are `HttpOnly`, `Secure` and `SameSite=Lax`.
- Held reports are encrypted; ban marks are keyed hashes.
- Settings files with secrets are readable only by their owner (mode 600); secrets are GitHub Actions secrets.
- The server checks the request origin and gives moderation access by role, read on every request.
- Server logs are meant to carry counts and fixed texts; database error messages are an exception (see above).
- Daily backups to a private bucket, and a written restore. The backup files are not encrypted by the project itself.

## Requests by e-mail

Most of this the player does alone, signed in: "Download my data" and "Delete
my account" in the account menu. A banned player can use both.

**Deadlines.** We work to **15 days** for every request. One thing is faster:
a simple confirmation of whether we hold data about them is given at once
(LGPD Art. 19 I).

| Law | Deadline |
|---|---|
| GDPR Art. 12(3) | One month; two more if needed, saying so within the first month |
| GDPR Art. 12(4) | If we will not act: say why, and the right to complain, within one month |
| LGPD Art. 19 | I: simple confirmation at once. II: a full statement within 15 days |
| LGPD Art. 18 §4 | If we cannot act at once: answer with the reasons |

Answers are free (GDPR Art. 12(5), LGPD Art. 18 §5). Longer LGPD deadlines
for small agents exist (Resolução CD/ANPD 2/2022, Art. 14); we do not rely on them.

**Proof is signing in, never a document.**

1. Write down the date received. Never ask for an identity document.
2. If the menu can do what they ask, tell them to sign in and use it. Signing in is the proof.
3. If you must act for them, ask for their GitHub login and ask them to sign out and sign in again inside a short time window that you choose. The sign-in also stores their present login.
4. On the VM, find the account and check that a session began in that window:

   ```sh
   cd /opt/lambdaria
   docker compose exec db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB"'
   ```

   ```sql
   SELECT i.account_id, i.provider_user_id, i.login, s.created_at
   FROM auth_identities i JOIN sessions s USING (account_id)
   WHERE lower(i.login) = lower('their-login')
   ORDER BY s.created_at DESC;
   ```

   GitHub logins can be renamed and reused, so only a row with a session in
   your window counts. If there is none, check the spelling, or search by the
   numeric GitHub id (`WHERE i.provider_user_id = '123456'`).

5. Never send data to the e-mail address alone: an address proves nothing about an account.

| Request | Steps |
|---|---|
| Access, a copy | They sign in and use "Download my data". For what it leaves out (see the tables), answer by hand without giving away other people: what kind of data there is, why, how long |
| Correction | The GitHub login is refreshed at each sign-in. The track changes in the game. The game has no screen to change the name or language later: after the proof, `UPDATE accounts SET display_name = '…' WHERE id = 123;` (the database does not check the name rules; check them yourself) |
| Deletion | They sign in and use "Delete my account". Say what stays and for how long, as the policy does. Never delete with a plain `DELETE`: it skips the ban mark and the deletion list |
| Objection, or stop a use | Say what can be turned off (unlink the project, hide it from the profile, delete the account). For reports and sanctions, weigh their reasons against the safety of others and answer in writing |
| A sanction | The appeal in the game is the way; say so |
| Cannot sign in any more | No other proof is defined: to confirm |
