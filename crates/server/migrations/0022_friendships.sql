-- Friend requests and friendships (M5 plan, Task 4; ADR 055).
--
-- Expand-only: two new tables that an older server never reads. Deleting
-- either account of a row deletes the row.
-- Never edit this file once merged: the server checks its checksum.

-- One row per ordered pair. A declined request stays, with `declined_at`
-- set, until it expires 30 days after `sent_at`: its sender must not be able
-- to tell it from a pending one. `handle` names the row to the client, which
-- never sees an account id (as in migration 0008).
CREATE TABLE friend_requests (
    sender_id    BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    recipient_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    sent_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    declined_at  TIMESTAMPTZ,
    handle       UUID        NOT NULL DEFAULT gen_random_uuid(),
    PRIMARY KEY (sender_id, recipient_id),
    CHECK (sender_id <> recipient_id)
);
CREATE INDEX friend_requests_recipient_id ON friend_requests (recipient_id);
CREATE UNIQUE INDEX friend_requests_handle ON friend_requests (handle);
-- The hourly purge finds the expired rows by this one.
CREATE INDEX friend_requests_sent_at ON friend_requests (sent_at);

-- One row per pair of friends, the smaller account id first, so a pair
-- cannot be stored twice.
CREATE TABLE friendships (
    low_id  BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    high_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    since   TIMESTAMPTZ NOT NULL DEFAULT now(),
    handle  UUID        NOT NULL DEFAULT gen_random_uuid(),
    PRIMARY KEY (low_id, high_id),
    CHECK (low_id < high_id)
);
CREATE INDEX friendships_high_id ON friendships (high_id);
CREATE UNIQUE INDEX friendships_handle ON friendships (handle);
