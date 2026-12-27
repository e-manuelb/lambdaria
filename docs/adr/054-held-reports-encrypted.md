# 054. A held report is sealed in a table of its own

- **Status:** Accepted (the first five points decided by the owner on 2026-12-22; the rest by the Tech Lead's delegation, open to the owner's review)
- **Date:** 2026-12-23

## Context

A serious report, first of all one about a child's safety, may be needed after its usual period, by the authorities. ADR 048 lets the owner hold it, but left a gap: a held report was lost when its reporter deleted their account.

The owner decided:

- a held report stays until **the owner** releases it, even if the reporter or the reported player deletes their account;
- it is encrypted at rest, with a key kept outside the database and the repository;
- it keeps no link to the id of a deleted account;
- only the owner opens it, not a moderator;
- the privacy policy says so.

## Decision

### Where it is

Migration 0020 adds the table `held_reports`: one row per held report, with the sealed content and **no foreign key to `reports`**. The report's own row stays in `reports`, emptied of its content, with `held_at` set.

- The empty row keeps working what counts reports: the limit per hour, the reporter's dismissed reports, the outcome, the links from sanctions and from the history. The purge skips it.
- The separate table is what protects the content. When the reporter deletes their account the row in `reports` goes, as every report they made, and the sealed one stays. It is also what an older server cannot delete (see "Rollback").

### What is sealed

| Sealed | Why |
|---|---|
| What the reporter wrote, the text of every copied line | They are the content. |
| The senders', the reporter's and the reported player's display names, as they were at the hold | Part of the evidence: without them nobody could tell who said what once an account is gone. **So a nickname outlives its account here, on purpose.** |
| The room and the category | They say what the report is about. |
| When each line was sent, and which one was reported | To read the copy as it was. |

| In the clear | Why |
|---|---|
| The report's number, when it was made and held, its status | To list and to release it without opening it. No content. |
| The reporter's and the reported player's account ids | To show the reported player's sanctions while the account exists. `ON DELETE SET NULL`: they go with the account. |
| In the emptied copy: message ids, times and the senders' account ids | So that a release puts each line back with its sender. The ids go with their account, as before. |

**No account id is ever sealed:** nothing could remove it from there when the account is deleted.

### When

Holding is one transaction: it locks the accounts, then the report; writes the sealed row; and in the same transaction empties the plain copy: `details`, `category` and `room` in `reports`, and `text` in `report_messages`. Either all of it is stored or none.

What stays elsewhere, for a while:

- the ordinary chat messages the report copied, until their own 30 days or their author's deletion;
- backups made before the hold, until they are 30 days old;
- inside PostgreSQL's files, the old versions of the rows until its vacuum, and its write-ahead log until it is reused.

### How it is sealed

- **AES-256-GCM from `ring`**, a maintained library that is already in the build (it does the TLS towards GitHub). It both hides the content and detects any change to it. No new crate.
- **A fresh random 96-bit nonce** for each seal, stored next to it. At a few reports, two equal ones will not happen; the limit for random nonces is billions of seals with one key.
- **The report's number is the associated data**, with a fixed text and a version: content moved to another report does not open.
- **The key's id is stored next to it.** It is the start of a SHA-256 of the key, with a fixed text of its own; it says nothing about a random 256-bit key.
- **The length still shows.** Whoever has the database can see how long the content is, and that a report is held.

### The key

`LAMBDARIA_HOLD_KEYS`: one or more keys of 32 random bytes in hex, separated by commas. The **first** seals; every one of them opens. To change the key, put the new one in front and keep the old one (docs/deploy.md).

- **No key:** the server starts and everything else works. Holding, opening, and releasing back to a reporter's list answer 503 `no_hold_key`. Nothing is marked as held without being sealed.
- **A malformed value** stops the server at start, as with the other settings. The message names the variable and never the value.
- **If every copy of the key is lost,** what was sealed with it can never be read again. That is what the encryption is for. The owner therefore keeps a copy outside the VM and GitHub.
- **The key is not protected from the server itself.** Someone who controls the VM can read it from the server's environment. The encryption protects the database, its backups and any copy of them.

### Opening

`GET /mod/reports/{id}` opens a held report for the owner and writes a `viewed` row in the history **each time**, not only the first. If its key is missing (503 `no_hold_key`), or the content does not open (500 `cannot_open`: damaged, or moved), nothing is deleted or recorded, and it can be tried again.

The history names the report by its row in `reports`, so once that row is gone with its reporter the history says that the owner opened or released **a** held report, and when, but not which. It names the reported player for as long as that account exists.

To a moderator a held report does not exist: not in the queue, and 404 by number. Holding, releasing and the list of held reports are 403 for them, whatever the number.

### Finding and deciding

- The queue (`GET /mod/reports`) leaves held reports out, for everyone. The owner has a list of their own: `GET /mod/reports/held`, oldest first, with number, dates and status.
- **The owner decides a held report without releasing it** (`POST /mod/reports/{id}/decide`). It stays held and sealed: a decision opens nothing, so it needs no key and leaves no `viewed` row. A report that was already decided can be held; it keeps its decision, and a second one is 409 `already_decided`.
- To a moderator it still does not exist: 404 `not_found`, and nothing is stored.

At first a held report had to be released before it was decided. An open one past its period then went with the next purge, up to an hour later, and with it the case the hold was for.

A decision locks, in this order, the accounts (the owner's, the reporter's and the reported player's), the row in `reports` and the sealed row. A hold, a release and a deletion of any of those accounts take the same locks, so each finds the other done or not begun. The status is written to both rows, because the sealed one can outlive the other.

| Who is gone | Dismissal | Sanction |
|---|---|---|
| Nobody | 204 | 204 |
| The reporter, and so the row in `reports` | 204. The status is in the sealed row only, and the history has the dismissal without a report. | 204. The sanction and its line in the history name no report. |
| The reported player | 204 | 409 `account_gone`, and nothing is stored |

### Releasing

`POST /mod/reports/{id}/release` puts the content back and deletes the sealed copy, in one transaction. Neither the hold nor the release changes a date of the report, so its normal period (ADR 048) applies: if it has passed, the next purge takes the report. **A decision made while it was held counts as any other:** the period starts at it, or at the end of its sanction, so a report the owner has just decided stays after the release.

Each line of the owner's list says in `release_deletes` whether a release now would lose the report: its period is over, or its reporter's account is gone. It asks the condition the purge uses, so the two cannot differ.

**The sealed names are not put back:** `reports` has no place for them. A report held again after a release takes the names of that day, so the one a deleted account used is lost. For this reason a report like that is not released only to change its key (docs/deploy.md).

If the reporter's account is gone, so is the row in `reports`, and their right to deletion applies again: releasing deletes the report. That needs no key, since nothing is read.

| Case | Hold | Release |
|---|---|---|
| Unknown number, or already purged | 404 `not_found` | 404 `not_found` |
| Not held | 204 | 409 `not_held` |
| Held | 409 `already_held` | 204 |
| Past its period, not purged yet | 204 | 204, and the next purge takes it |
| Past the period of an open report, then decided while held | 409 `already_held` | 204, and it stays for the period of its decision |
| Its reporter's account is gone | 409 `already_held` | 204, and it is deleted at once |

### What a player sees

No answer to a player says that a report is held. In the list of their own reports and in the data copy, the row looks like a report made without details, from an unknown place, and it leaves the data copy at the end of its usual period as every other does.

A decision made while it is held reaches the reporter as every other does, in the list and its news, without a word about the hold. **One made after the period of an open report does not bring the row back to the data copy** while the report is held: a row that had left and returns would tell of the hold. After the release it is there again, for as long as the report is kept. A decision older than the hold hides nothing, since that row never left the copy.

**A limit, stated plainly:** a reporter who remembers what they wrote may notice, while the row is in that list, that the text is missing, that the place in their list became "other", or that the copied lines left the data copy. The alternatives tell more: a report that vanishes is a louder sign, and showing the text would need the plain copy, or opening the seal for someone who is not the owner.

### Rollback

Migration 0020 only adds a table. A server from before it knows nothing about holding, and during a rollback:

- its purge deletes the emptied row 30 days after the report was made, and a reporter's deletion takes it too. **The sealed content survives both,** and stays in the owner's list when the new server is back. PostgreSQL itself empties the links to deleted accounts, whatever the server's version;
- it shows the emptied row to moderators: no text, place or category, but the current names of the reporter and of the reported player, while their accounts exist, and that player's sanctions. They can decide it, and the decision stays: the new server refuses a second one while that row is there. If the reporter then deletes their account, the row goes and the sealed one still says `open`, so the owner can decide it again;
- nobody can open, hold or release;
- a report whose emptied row its purge took is past its period: releasing it later deletes it;
- a server with migration 0020 but from before the owner could decide a held report does not hide a late decision: the emptied row is back in the reporter's data copy until the new server returns.

Alternatives that lost:

- **The sealed content in columns of `reports`.** An older server's purge, and any deletion of the reporter, would take it.
- **Moving the report out of `reports` completely.** The limit per hour, the count of dismissed reports and the links of sanctions would all change at a hold, and each would have to learn about it.
- **The key in `server_keys`.** It would be in the same database, and the same backup, as what it protects.
- **PostgreSQL's `pgcrypto`.** The key would travel in each query, where a log could keep it.

**This closes the known gap of ADR 048** and amends its child-safety line. **It amends ADR 028:** a report the account filed goes with it, except the sealed copy of a held one.

## Consequences

- **Rule:** nothing but the owner's `GET` opens a seal, and nothing opened is logged. The type that holds it has no `Debug`.
- **Rule:** new code that reads `reports` or `report_messages` decides what a held row means there. New content columns of a report are sealed and emptied too.
- **After restoring a backup** from before a hold, the report is back in the clear and not held: the owner holds it again (docs/deploy.md).
- With a lost key, a held report whose reporter still has an account can be neither read nor released. It can be decided, and stays, sealed.
- A decision made after the reporter left cannot be traced to its report in the history. The sealed row keeps the status until the release.
- The screen is in the moderation panel, for owners only: "Held reports" beside "Refresh" in the queue. An owner can also decide a held report there.
- One report's answer does not say whether a release deletes it; the held list does. So the panel warns only when the list it last read has the report, says so, and gives the same status as the report on the screen, and no decision was sent without an answer. In every other case it states the general rule.

## Links

- [M9 plan](../superpowers/plans/m9-moderation-privacy.md), Task 7B.
- [ADR 022](022-postgresql-and-migrations.md), [ADR 028](028-personal-data-export-deletion.md), [ADR 046](046-moderation-roles.md), [ADR 048](048-moderation-evidence-retention.md).
- Code: `crates/server/src/moderation/{holding,seal}.rs`, `crates/server/migrations/0020_held_reports.sql`.
