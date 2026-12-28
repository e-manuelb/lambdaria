-- Messages hidden by moderation (M9 plan, Task 26A; ADR 066).
--
-- `hidden_at` is when a moderator or the owner hid the message. Only its
-- author still reads it. The text stays, until the period of the messages
-- ends (ADR 048). Who hid it is only in `mod_actions`.
--
-- Expand-only: two empty columns that an older server neither reads nor
-- writes, and one more kind in the history. An older server never writes that
-- kind, and leaves its entries out of the page it shows.
-- Never edit this file once merged: the server checks its checksum.

ALTER TABLE messages ADD COLUMN hidden_at TIMESTAMPTZ;
ALTER TABLE direct_messages ADD COLUMN hidden_at TIMESTAMPTZ;

-- The name is the one PostgreSQL gave to the check of 0017. Both changes are
-- one statement, so there is no moment without a check.
ALTER TABLE mod_actions
    DROP CONSTRAINT mod_actions_kind_check,
    ADD CONSTRAINT mod_actions_kind_check CHECK (kind IN (
        'viewed', 'dismissed', 'name_reset', 'sanctioned', 'lifted',
        'moderator_added', 'moderator_removed', 'appeal_decided',
        'held', 'released', 'message_hidden'
    ));
