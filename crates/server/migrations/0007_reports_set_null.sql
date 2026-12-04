-- Reports about a deleted account survive, unlinked (M2 plan, Task 13;
-- ADR 028).
--
-- 0006 made `reports.reported_id` and `report_messages.account_id`
-- NOT NULL with ON DELETE CASCADE, so deleting an account would also
-- delete every report about it, and the context lines it wrote in other
-- reports. Moderation must still see them until their own 30-day purge,
-- so deleting the account now only sets those links to NULL.
--
-- Expand-only, like every M2 migration: a column becomes nullable and its
-- foreign key gets another ON DELETE action. Nothing is dropped or
-- renamed, and an older server never reads these columns, so it still
-- runs against this schema. Reports the account *filed* (`reporter_id`)
-- still go with it, as before.
-- Never edit this file once merged: the server checks its checksum.

-- The constraint names are PostgreSQL's defaults for the inline
-- REFERENCES of 0006 (`<table>_<column>_fkey`). Dropping and adding the
-- constraint in one ALTER TABLE keeps the table locked for the whole
-- change, so no row slips in between.
ALTER TABLE reports
    ALTER COLUMN reported_id DROP NOT NULL,
    DROP CONSTRAINT reports_reported_id_fkey,
    ADD CONSTRAINT reports_reported_id_fkey
        FOREIGN KEY (reported_id) REFERENCES accounts (id) ON DELETE SET NULL;

ALTER TABLE report_messages
    ALTER COLUMN account_id DROP NOT NULL,
    DROP CONSTRAINT report_messages_account_id_fkey,
    ADD CONSTRAINT report_messages_account_id_fkey
        FOREIGN KEY (account_id) REFERENCES accounts (id) ON DELETE SET NULL;
