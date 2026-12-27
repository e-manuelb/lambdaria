-- A display name reset by moderation (M9 plan, Task 15).
--
-- `name_reset_at` is when a moderator replaced the name by a neutral one, and
-- `name_reset_message` what they wrote to the player. Both are set together,
-- shown to the player until they save a name, and then cleared. The old name
-- is not copied anywhere here; only a report held before the reset (ADR 054)
-- still has it, sealed.
--
-- Expand-only: two empty columns that an older server neither reads nor
-- writes.
-- Never edit this file once merged: the server checks its checksum.

ALTER TABLE accounts
    ADD COLUMN name_reset_at TIMESTAMPTZ,
    ADD COLUMN name_reset_message TEXT;
