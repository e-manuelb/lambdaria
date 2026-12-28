-- The duel rating of an account (M6 Task 13, ADR 058): one row per account
-- that finished a queue duel. No list of duels or of opponents is kept.
--
-- The row is part of the account: it goes with it, and it is in the export
-- (ADR 028).
--
-- Expand-only: a new table that an older server never reads.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE duel_ratings (
    account_id BIGINT PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    rating     INTEGER NOT NULL,
    won        INTEGER NOT NULL DEFAULT 0,
    drawn      INTEGER NOT NULL DEFAULT 0,
    lost       INTEGER NOT NULL DEFAULT 0
);
