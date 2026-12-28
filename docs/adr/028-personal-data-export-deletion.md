# 028. Personal data: export and deletion

- **Status:** Accepted, amended by [048](048-moderation-evidence-retention.md)
- **Date:** 2026-12-04

## Context

M2 is the first delivery that stores personal data (spec 9, GDPR and
LGPD): the account and its login identities (ADR 023, 026), sessions,
chat messages (ADR 025), mutes, blocks and reports (ADR 027). Spec 9 asks
for data export and account deletion. Some of those rows also concern
other people: a block has two sides, a report names a reported account,
and a report's context copy holds lines by several players. Moderation
(M9) must still see a report after the reported player deletes their
account, or deleting the account would erase the evidence against it.
The server is the judge, account ids never reach logs, and migrations are
expand-only within M2 (ADR 022).

## Decision

- **`GET /me/export`** answers a JSON file (`Content-Type:
  application/json`, `Content-Disposition: attachment;
  filename="lambdaria-export-<id>.json"`, `Cache-Control: no-store`) with
  everything stored about the signed-in account, read in one
  `REPEATABLE READ, READ ONLY` transaction so every part is from the same
  moment:
  - `account`: the profile, language, track, look, the 16+ confirmation,
    the terms version and acceptance, when the profile was done and when
    the account was created. The login and the provider's user id
    are in `identities` (ADR 026; migration 0014 dropped the old GitHub
    columns of `accounts`, which the export never included).
  - `identities`: provider, the provider's user id, login, created at.
  - `sessions`: start and end times only, never the token or its hash.
  - `mutes` and `blocks` the account made (the other account's id and
    when).
  - `messages` still kept (id, room, text, time).
  - `reports_filed`: id, reported account, room, message id, details,
    status and time, but not the context copy, which holds other
    people's lines.
  - `report_context_lines`: the account's own lines copied into the
    context of a report it filed (report id, message id, text, time),
    kept until that report's purge. Its lines in a report *about* it stay
    out, since they would show it was reported.

  Left out as other people's data: mutes and blocks *of* this account,
  reports *about* it, and other players' lines in any copy. Times are ISO
  8601 in UTC (`2026-12-04T15:30:00Z`), written by PostgreSQL's `to_char`,
  so sqlx needs no time or JSON feature.
- **`POST /me/delete`** takes `{"confirm": true}`; anything else (no
  body, bad JSON, `false`, `"true"`) is refused with 400 and
  `{"reason": "confirm"}`, so a stray request deletes nothing. With it:
  - one `DELETE FROM accounts` in one transaction; the foreign keys do
    the rest, so a table added later only needs the right `ON DELETE`;
  - `ON DELETE CASCADE` removes the identities, sessions, messages, mutes
    and blocks in both directions, and the reports the account *filed*
    with their context copies;
  - `ON DELETE SET NULL` keeps the reports *about* the account
    (`reports.reported_id`) and its lines in other reports' copies
    (`report_messages.account_id`), with the link nulled, until the
    report's own period ends (at first 30 days for all, ADR 027).
    *Amended 2026-12-22 by [ADR 048](048-moderation-evidence-retention.md):*
    the periods are in its table. A deletion also writes the account's
    number and the date in `account_deletions`, kept 30 days, so that it
    can be done again after a backup is restored.
    *Amended 2026-12-23 by [ADR 054](054-held-reports-encrypted.md):* a
    held report has a sealed copy, `held_reports`, that neither deletion
    removes. Its links to the accounts are `ON DELETE SET NULL`.
    Deleting an account with an active ban leaves a ban mark, and the
    same identity cannot sign in again until the ban ends (Task 17).
  - after the commit, every open WebSocket connection of the account is
    closed with code 1000 (`Rooms::close_account`), and the answer is
    204 with the session cookie cleared (`Max-Age=0`, the same attributes
    as at login);
  - signing in again with the same provider identity finds no identity,
    so it creates a new account and starts the first-login flow, unless
    a ban mark is in force (above).
- **Migration `0007_reports_set_null.sql`.** 0006 made both columns
  `NOT NULL ... ON DELETE CASCADE`. 0006 is never edited (sqlx checks its
  checksum), so 0007 drops `NOT NULL` from `reports.reported_id` and
  `report_messages.account_id` and replaces their foreign keys
  (`reports_reported_id_fkey`, `report_messages_account_id_fkey`,
  PostgreSQL's default names for 0006's inline `REFERENCES`) with the
  same ones `ON DELETE SET NULL`, each table in one `ALTER TABLE`. It is
  expand-only: a column only becomes nullable, and an older server never
  reads these columns. `reports.reporter_id` keeps its cascade. The
  check `reporter_id <> reported_id` still holds, since a NULL passes it.
  Deleting old reports looks at no account, so unlinked reports go at the
  end of their period as any other, their copies with them.
- **Closing connections (`Rooms::close_account`).** Each connection of
  an account gets a oneshot receiver when it joins
  (`Membership::closed`); the directory keeps the senders by account. The
  connection's loop closes the socket when its receiver fires. The
  directory also remembers deleted ids, so a connection that read its
  session just before the deletion and joins just after it is closed at
  once. Ids are never reused, so that set stays right.
  *Note 2026-12-07 (ADR 039):* an account now has one live connection,
  so the directory keeps one seat per account (`Membership::seat`)
  instead of a list of senders; deletion ends that connection the same
  way, with code 1000.
- **Both routes need a valid session and the client's `Origin`.**
  `POST /me/delete` goes through the general check (`check_origin`), as
  every `POST`. `GET /me/export` checks it itself with the same rule: the
  answer is personal data, so a page on another site gets 403 (CORS
  would already keep it from reading the answer). A request with no
  `Origin` (a program, or the browser opening the URL directly) passes,
  as on every route.
- **Errors** have their own type, `privacy::PrivacyError`
  (`Auth`, `NotConfirmed`, `OtherOrigin`, `Busy`, ...), turned into a status by
  `IntoResponse`.
- **Limits.** *Added 2026-12-24.* The export and the deletion may each take
  10 seconds for one statement and 20 in all, more than the other routes
  (`db::limited`), as both cover a whole account. At most 2 exports run at
  once, and one for each account, so that no account can take both places
  alone: one more gets 503 with `Retry-After` and is not queued. An export whose
  client left runs to its end and counts until then, as it still has its
  database connection.
- **Logs:** counts only ("exported an account's data", "deleted an
  account" with the number of connections closed), never ids, names or
  text.

Alternatives that lost:

- Deleting row by row in Rust, table by table: easy to forget a table
  added later; the foreign keys already say what goes with an account.
- Keeping the deleted account's row with its profile blanked (a
  tombstone): more code, and an id that still points at a person.
- Deleting reports about the account with it (0006's cascade): a player
  could erase the reports against them by deleting their account.
- Putting other people's rows in the export (who muted or reported the
  account): that is their data, and telling a player who reported them
  defeats the report.

## Consequences

- **Rule:** a new table with an account column must choose its
  `ON DELETE`: `CASCADE` for the account's own data, `SET NULL` for
  evidence others need. It must also add its rows to the export, and its
  table to the privacy tests (`tests/it/privacy.rs`, `rows_naming`).
- A deleted player's lines stay in reports about others until those
  reports go, without a name. The privacy policy says so.
  *Amended 2026-12-22 by [ADR 048](048-moderation-evidence-retention.md):*
  its table has the periods, and the moderation tables are in the export.
  `account_deletions` is the exception to the rule above: it has no foreign
  key and names only accounts that are gone.
- The client's account menu (Task 18) uses both routes: it asks for a
  confirmation before sending `{"confirm": true}`, and after the 204 it
  forgets the account and reconnects as a guest.
- **Progress (2026-12-07, M3 Task 9, ADR 031).** The export gains
  `progress` (per master: id, required chapters done, when the extra
  chapter and the whole master were first done, last update) and
  `boss_victories` (boss id, first victory). Both tables
  (`progress_chapters`, `boss_victories`, migration 0011) are the
  account's own data: `ON DELETE CASCADE`, so deletion removes them with
  no new code. Ids are exported as stored, even one that has left the
  content. Reviews (M3 Task 12) follow the same rule.
- **Reviews (2026-12-07, M3 Task 12, ADR 031).** The export gains
  `reviews` (per finished master: id, ladder step, when the next review
  is due, the "needs review" flag, when the last review was). The table
  (`reviews`, migration 0013) cascades from `accounts` like the progress.
- **Build mode (2026-12-20, M4.5 Task 5, ADR 041).** The export gains
  `build_projects` (per linked project: track, the repository's GitHub id
  and full name, default branch, whether its link shows on the profile,
  link date) and `build_results` (per stage or incident: the project's
  track and repository, kind, item, status, commit SHA, issue number,
  when the incident was offered, when the result was read), read in the
  same read-only transaction. `build_projects` (migration 0016) cascades
  from `accounts`, and `build_results` cascades from `build_projects`, so
  deleting the account removes both with no new code, and unlinking a
  project removes its results. No code is stored.
- **Duel rating (2026-12-28, M6 Task 13, ADR 058).** The export gains
  `duel_rating` (rating, won, drawn, lost), and `duel_ratings` cascades.
- The code: `crates/server/src/privacy.rs` (`export`, `delete`,
  `PrivacyError`), `crates/server/src/auth/routes.rs` (`export`,
  `delete`), `crates/server/src/rooms.rs` (`close_account`,
  `Membership::closed`), `crates/server/src/ws.rs` (`account_deleted`),
  `crates/server/migrations/0007_reports_set_null.sql`.

## Links

- Spec section 9.
- M2 plan (`docs/superpowers/plans/m2-accounts-chat.md`), Task 13.
- ADR 022 (migrations), ADR 023 (sessions and the cookie), ADR 025 (chat
  retention), ADR 026 (identities), ADR 027 (mute, block and report).
