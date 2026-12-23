-- The list of deleted accounts (M9 plan, Task 18; ADR 048).
--
-- A backup made before a deletion still has that account. After restoring
-- one, the operator deletes the listed accounts again
-- (`lambdaria-server replay-deletions`, docs/deploy.md). A row is the old
-- number and the date, nothing else, and goes after 30 days, the life of a
-- backup.
--
-- `account_id` is on purpose not a foreign key: that account is gone.
--
-- Expand-only: one new table that an older server never reads.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE account_deletions (
    account_id BIGINT PRIMARY KEY,
    deleted_at TIMESTAMPTZ NOT NULL
);
