-- Reports about the questions (M9 plan, Task 23; ADR 050).
--
-- A player says that a question has a problem. The row says which question
-- was shown and in which version, language and variant, never what the
-- player answered. `closed_at` says when a moderator closed it, and not
-- who did.
--
-- Expand-only: one new table that an older server never reads.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE question_reports (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- Goes with the account, also when an older server deletes it.
    account_id BIGINT NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    place TEXT NOT NULL CHECK (place IN ('chapter', 'review', 'boss')),
    -- The master's id, or the boss's when `place` is 'boss'.
    source TEXT NOT NULL,
    question TEXT NOT NULL,
    -- The track of the variant shown; '' for the original question.
    variant TEXT NOT NULL,
    -- The language of the text shown.
    lang TEXT NOT NULL CHECK (lang IN ('pt', 'en')),
    -- `content_versions.quiz_digest` of the content that asked it.
    quiz_digest TEXT NOT NULL,
    category TEXT NOT NULL
        CHECK (category IN ('wrong_answer', 'unclear', 'typo', 'other')),
    -- What the player wrote, if anything.
    details TEXT CHECK (char_length(details) BETWEEN 1 AND 300),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    closed_at TIMESTAMPTZ
);

-- One open report per account and question, decided here and not by a read
-- before the insert. A partial index: closed rows are not in it, so the
-- question can be reported again after its report was closed.
CREATE UNIQUE INDEX question_reports_one_open
    ON question_reports (account_id, source, question)
    WHERE closed_at IS NULL;

-- For the hourly limit, the player's export and the account's deletion.
CREATE INDEX question_reports_account
    ON question_reports (account_id, created_at);
