-- Moderation: moderators, sanctions and the history of actions (M9 plan,
-- Task 4).
--
-- `moderators`: the accounts the owner appointed. The owner has no row
-- here: owners are named by GitHub id in `LAMBDARIA_OWNERS`.
-- `sanctions`: every mute and ban ever given. One is active while
-- `lifted_at` is null and `ends_at` is in the future; the server keeps at
-- most one of each kind active per account, under a lock on the account's
-- row (an index cannot check it, since "in the future" depends on now()).
-- `mod_actions`: the history. Append-only: no code updates or deletes a
-- row, and the only change one ever sees is a link set to NULL by
-- `ON DELETE SET NULL` when what it names is deleted.
--
-- Expand-only: three new tables and two nullable columns, so an older
-- server still runs against this schema (it never reads them).
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE moderators (
    -- Deleting the account removes the role with it.
    account_id BIGINT      PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    -- A random name for the row, as mutes and blocks have (migration 0008),
    -- so a page can name it without the account's id.
    handle     UUID        NOT NULL DEFAULT gen_random_uuid(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX moderators_handle ON moderators (handle);

-- When the report was decided, and since when it is kept past the usual
-- purge. Both null: neither happened.
ALTER TABLE reports
    ADD COLUMN decided_at TIMESTAMPTZ,
    ADD COLUMN held_at    TIMESTAMPTZ;

CREATE TABLE sanctions (
    id         BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- The sanctioned account; NULL once it was deleted.
    account_id BIGINT      REFERENCES accounts (id) ON DELETE SET NULL,
    -- The report that led to it, if any; NULL again once that is purged.
    report_id  BIGINT      REFERENCES reports (id) ON DELETE SET NULL,
    kind       TEXT        NOT NULL CHECK (kind IN ('chat_mute', 'ban')),
    -- A report category's id. No CHECK on the list: the server writes it
    -- from its own enum, and a new category must not need a migration.
    rule       TEXT        NOT NULL,
    -- What the player is told, already cleaned by `ModMessage::parse`.
    message    TEXT        NOT NULL CHECK (char_length(message) BETWEEN 1 AND 300),
    starts_at  TIMESTAMPTZ NOT NULL,
    -- Always set: no sanction lasts forever.
    ends_at    TIMESTAMPTZ NOT NULL,
    -- When it was ended early: lifted, or replaced by a newer one.
    lifted_at  TIMESTAMPTZ,
    -- For a ban that outlives its account (M9 plan, Task 17). Nothing
    -- writes it yet.
    ban_mark   BYTEA,
    CHECK (ends_at > starts_at),
    CHECK (lifted_at >= starts_at)
);

-- Finds an account's active sanctions, and all of its rows when the
-- account is deleted. Not limited to rows not lifted: the deletion must
-- find the lifted ones too, and an account has few rows either way.
CREATE INDEX sanctions_account_id ON sanctions (account_id);
-- The purge of a report finds the sanctions it led to.
CREATE INDEX sanctions_report_id ON sanctions (report_id);

CREATE TABLE mod_actions (
    id          BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- Who did it, and to whom; each NULL once that account was deleted.
    actor_id    BIGINT      REFERENCES accounts (id) ON DELETE SET NULL,
    target_id   BIGINT      REFERENCES accounts (id) ON DELETE SET NULL,
    report_id   BIGINT      REFERENCES reports (id) ON DELETE SET NULL,
    sanction_id BIGINT      REFERENCES sanctions (id) ON DELETE SET NULL,
    kind        TEXT        NOT NULL CHECK (kind IN (
        'viewed', 'dismissed', 'name_reset', 'sanctioned', 'lifted',
        'moderator_added', 'moderator_removed', 'appeal_decided',
        'held', 'released'
    )),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- One index per link: each is searched when the row it names is deleted.
CREATE INDEX mod_actions_actor_id ON mod_actions (actor_id);
CREATE INDEX mod_actions_target_id ON mod_actions (target_id);
CREATE INDEX mod_actions_report_id ON mod_actions (report_id);
CREATE INDEX mod_actions_sanction_id ON mod_actions (sanction_id);
