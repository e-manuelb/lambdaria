-- Reports with a copy of their context (M2 plan, Task 12; ADR 027).
--
-- Expand-only, like every M2 migration: two new tables, so an older server
-- still runs against this schema (it never reads them).
-- Never edit this file once merged: the server checks its checksum.

-- One row per report. Kept 30 days, like messages: the hourly purge
-- deletes older rows until M9 decides how long moderation keeps them.
-- Deleting either account deletes the report.
CREATE TABLE reports (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    reporter_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    reported_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    -- The room the reporter was in, such as `plaza:pt:1`.
    room        TEXT        NOT NULL,
    -- The reported message, if any. No foreign key: the purge may delete
    -- the message first, and the copy below keeps its text.
    message_id  BIGINT,
    -- Already cleaned by `ReportDetails::parse`: 1 to 300 characters.
    details     TEXT        CHECK (char_length(details) BETWEEN 1 AND 300),
    -- `open` until the moderation panel (M9) handles it.
    status      TEXT        NOT NULL DEFAULT 'open',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (reporter_id <> reported_id)
);

-- The hourly purge finds old reports by time.
CREATE INDEX reports_created_at ON reports (created_at);
-- The limit of 10 an hour counts a reporter's recent reports; the
-- cascade on deleting the reporter finds its rows the same way.
CREATE INDEX reports_reporter_id ON reports (reporter_id, created_at);
-- The cascade on deleting the reported account finds its rows.
CREATE INDEX reports_reported_id ON reports (reported_id);

-- The copy of a report's context: the reported message and the messages
-- before it, as they were when the report was made. A copy, so the purge
-- of `messages` does not empty it. Deleting the report deletes its copy;
-- deleting the account that wrote a line deletes that line.
CREATE TABLE report_messages (
    report_id  BIGINT      NOT NULL REFERENCES reports (id) ON DELETE CASCADE,
    -- The message's id in `messages`, kept to order the lines and to mark
    -- the reported one. No foreign key, as above.
    message_id BIGINT      NOT NULL,
    account_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    text       TEXT        NOT NULL,
    sent_at    TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (report_id, message_id)
);

-- Deleting an account (the cascade) finds its lines by account.
CREATE INDEX report_messages_account_id ON report_messages (account_id);
