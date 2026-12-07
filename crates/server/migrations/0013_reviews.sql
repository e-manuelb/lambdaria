-- Spaced review of finished masters (M3 plan, Task 12; ADR 031).
--
-- One row per account and master, made when the master is first finished.
-- `step` is the place on the ladder of 3, 7, 30 and 90 days
-- (`lambdaria_shared::review::LADDER_DAYS`, so 0 to 3); `due_at` is when the
-- next review is due, by the server's clock in UTC; `needs_review` is set by
-- a failed review and cleared by a passed one; `last_at` is the time of the
-- last review, if any. Accounts only: guests have no reviews.
-- Like `progress_chapters`, no foreign key to the content store: a master
-- that leaves the content keeps its row.
-- Deleting the account deletes its rows (ADR 028).
-- Expand-only: a new table, plus the first review of every master already
-- finished before this migration, due 3 days after it was finished.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE reviews (
    account_id   BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    master_id    TEXT        NOT NULL,
    step         SMALLINT    NOT NULL DEFAULT 0 CHECK (step BETWEEN 0 AND 3),
    due_at       TIMESTAMPTZ NOT NULL,
    needs_review BOOLEAN     NOT NULL DEFAULT false,
    last_at      TIMESTAMPTZ,
    PRIMARY KEY (account_id, master_id)
);

INSERT INTO reviews (account_id, master_id, due_at)
SELECT account_id, master_id, master_done_at + interval '3 days'
FROM progress_chapters
WHERE master_done_at IS NOT NULL;
