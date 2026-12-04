-- Room chat messages (M2 plan, Task 9; ADR 025).
--
-- Expand-only, like every M2 migration: a new table, so an older server
-- still runs against this schema (it never reads it). There is no 0002:
-- Task 8 needed no migration, and the numbers follow the plan.
-- Never edit this file once merged: the server checks its checksum.

-- One row per chat message that reached a room. Kept 30 days: the server
-- deletes older rows once an hour (spec 9). Deleting an account deletes
-- its messages with it.
CREATE TABLE messages (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- Which room heard it, such as `plaza:pt:1` or `study:en:2`.
    room       TEXT        NOT NULL,
    account_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    -- Already cleaned by `ChatText::parse`: 1 to 200 characters.
    text       TEXT        NOT NULL CHECK (char_length(text) BETWEEN 1 AND 200),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- The hourly purge finds old messages by time.
CREATE INDEX messages_created_at ON messages (created_at);
-- Deleting an account (the cascade) finds its messages by account.
CREATE INDEX messages_account_id ON messages (account_id);
