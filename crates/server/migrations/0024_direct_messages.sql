-- Direct messages between friends (M5 plan, Task 10; ADR 059).
--
-- Expand-only: a new table that an older server never reads. Deleting
-- either account of a row deletes the row.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE direct_messages (
    id           BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    sender_id    BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    recipient_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    text         TEXT        NOT NULL,
    -- The time of the insert, not of its transaction's start: a friendship
    -- made again shows only what was written after its `since`, and the
    -- insert may have waited for the lock of the pair.
    created_at   TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    -- When the recipient said it was read; NULL while unread.
    read_at      TIMESTAMPTZ,
    CHECK (sender_id <> recipient_id)
);
-- A conversation is the pair of accounts, whoever sent each line.
CREATE INDEX direct_messages_conversation
    ON direct_messages (LEAST(sender_id, recipient_id), GREATEST(sender_id, recipient_id), id);
CREATE INDEX direct_messages_unread
    ON direct_messages (recipient_id, sender_id) WHERE read_at IS NULL;
-- The export, and the cascade of a deleted account.
CREATE INDEX direct_messages_sender_id ON direct_messages (sender_id);
CREATE INDEX direct_messages_recipient_id ON direct_messages (recipient_id);
-- The hourly purge finds the expired rows by this one.
CREATE INDEX direct_messages_created_at ON direct_messages (created_at);
