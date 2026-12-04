-- Mutes and blocks between accounts (M2 plan, Task 11; ADR 027).
--
-- Expand-only, like every M2 migration: two new tables, so an older server
-- still runs against this schema (it never reads them).
-- Never edit this file once merged: the server checks its checksum.

-- "The muter does not hear the muted": their chat and gestures are not
-- delivered to any connection of the muter. Deleting either account
-- deletes the row.
CREATE TABLE mutes (
    muter_id   BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    muted_id   BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (muter_id, muted_id),
    CHECK (muter_id <> muted_id)
);

-- The cascade on deleting the muted account finds its rows by this index.
CREATE INDEX mutes_muted_id ON mutes (muted_id);

-- "Neither hears the other": a block hides chat and gestures both ways.
-- M5 and M6 will also use it to refuse friend requests and duel invites.
CREATE TABLE blocks (
    blocker_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    blocked_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (blocker_id, blocked_id),
    CHECK (blocker_id <> blocked_id)
);

-- The blocked side looks its blockers up (and the cascade finds its rows)
-- by this index.
CREATE INDEX blocks_blocked_id ON blocks (blocked_id);
