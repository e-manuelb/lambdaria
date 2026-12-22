-- Appeals, and the reporter's answer (M9 plan, Task 13).
--
-- `sanctions`, the `appeal` columns: the one appeal a sanction can have, so
-- it needs no table and no id of its own. All null: not appealed.
-- `appealed_at` alone: it waits. When the account is deleted the server
-- empties the text, and the dates and the outcome stay with the sanction.
-- `reports.outcome_seen_at`: when the reporter's list showed the outcome.
--
-- Expand-only: five nullable columns, so an older server still runs against
-- this schema (it never reads them).
-- Never edit this file once merged: the server checks its checksum.

ALTER TABLE sanctions
    -- What the player wrote, already cleaned by `AppealText::parse`. On
    -- purpose, no CHECK ties it to `account_id`: an older server does not
    -- empty it, and would then fail to delete an account.
    ADD COLUMN appeal_text TEXT CHECK (char_length(appeal_text) BETWEEN 1 AND 500),
    ADD COLUMN appealed_at TIMESTAMPTZ,
    ADD COLUMN appeal_outcome TEXT CHECK (appeal_outcome IN ('kept', 'lifted')),
    ADD COLUMN appeal_decided_at TIMESTAMPTZ,
    -- Decided means an outcome and its date, never one of the two.
    ADD CHECK ((appeal_outcome IS NULL) = (appeal_decided_at IS NULL)),
    ADD CHECK (appealed_at IS NOT NULL OR (appeal_text IS NULL AND appeal_outcome IS NULL));

-- No index: the reporter's list reads through `reports_reporter_id`.
ALTER TABLE reports
    ADD COLUMN outcome_seen_at TIMESTAMPTZ;
