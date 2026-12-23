-- Held reports, sealed (M9 plan, Task 7B; ADR 054).
--
-- `held_reports` has the encrypted content of each report the owner holds.
-- The report's own row stays in `reports`, emptied, with `held_at` set.
-- `report_id` is on purpose not a foreign key: when the reporter deletes
-- their account the report goes with it, and what is here stays until the
-- owner releases it. An older server's purge cannot reach it either.
--
-- Expand-only: one new table that an older server never reads.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE held_reports (
    report_id BIGINT PRIMARY KEY,
    -- Null once that account is deleted. The sealed content has no id.
    reporter_id BIGINT REFERENCES accounts (id) ON DELETE SET NULL,
    reported_id BIGINT REFERENCES accounts (id) ON DELETE SET NULL,
    -- Copies of the report's own, for when its row is gone.
    status TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    held_at TIMESTAMPTZ NOT NULL,
    -- Which key sealed it; the key itself is never in the database.
    key_id TEXT NOT NULL,
    nonce BYTEA NOT NULL CHECK (octet_length(nonce) = 12),
    sealed BYTEA NOT NULL
);
