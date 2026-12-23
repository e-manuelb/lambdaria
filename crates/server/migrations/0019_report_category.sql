-- Reports with a category (M9 plan, Task 9).
--
-- `reports.category`: what the reporter said the report is about, a report
-- category's id. Null: the report is older than the categories, or came from
-- a tab that was. No CHECK on the list: the server writes it from its own
-- enum, and a new category must not need a migration.
--
-- Expand-only: one nullable column, so an older server still runs against
-- this schema (it never reads it).
-- Never edit this file once merged: the server checks its checksum.

-- No index: the queue reads every open report to put child safety first, and
-- the purge keeps the table small.
ALTER TABLE reports
    ADD COLUMN category TEXT;
