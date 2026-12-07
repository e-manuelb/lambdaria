-- Progress in the lessons and boss victories (M3 plan, Task 9; ADR 031).
--
-- One row per account and master, whatever the account's track: the core
-- is shared by every track. Progress only grows, and a master or boss id
-- that leaves the content stays here (the rules ignore it), so neither
-- table points at the content store.
-- Deleting the account deletes its rows (ADR 028).
-- Expand-only: new tables, nothing else changes.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE progress_chapters (
    account_id     BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    master_id      TEXT        NOT NULL,
    -- Required chapters done, in order (a `u8` in Rust).
    required_done  SMALLINT    NOT NULL DEFAULT 0 CHECK (required_done BETWEEN 0 AND 255),
    -- When the extra chapter was first done, if it was.
    extra_done_at  TIMESTAMPTZ,
    -- When every required chapter was first done, if they were.
    master_done_at TIMESTAMPTZ,
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (account_id, master_id)
);

CREATE TABLE boss_victories (
    account_id   BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    boss_id      TEXT        NOT NULL,
    first_won_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (account_id, boss_id)
);
