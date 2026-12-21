-- Build mode: linked projects and their CI results (M4.5 plan, Task 5;
-- build mode spec §10, ADR 041).
--
-- `build_projects`: one row per account and track, the GitHub repository
-- the player linked (its id, full name and default branch), whether its
-- link shows on the profile (off by default, spec §10) and when it was
-- linked. A second project for the same track is refused by the unique key.
-- `build_results`: the last result of each stage or incident of a project,
-- as the last "Check my CI" read it: its status, the commit it was read on,
-- the issue number of an incident, when the incident was offered and when
-- the result was read. One row per (project, kind, item): a new check
-- overwrites the old row.
-- No code is stored, only these facts (spec §1).
-- Deleting the account deletes its projects, and deleting a project (unlink)
-- deletes its results (ADR 028): both foreign keys cascade.
-- Expand-only: two new tables, nothing else changes.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE build_projects (
    id              BIGSERIAL   PRIMARY KEY,
    account_id      BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    track           TEXT        NOT NULL,
    repo_id         BIGINT      NOT NULL,
    full_name       TEXT        NOT NULL,
    default_branch  TEXT        NOT NULL,
    show_on_profile BOOLEAN     NOT NULL DEFAULT false,
    linked_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (account_id, track)
);

CREATE TABLE build_results (
    project_id   BIGINT      NOT NULL REFERENCES build_projects (id) ON DELETE CASCADE,
    kind         TEXT        NOT NULL CHECK (kind IN ('stage', 'incident')),
    item         TEXT        NOT NULL,
    status       TEXT        NOT NULL,
    commit_sha   TEXT,
    issue_number INTEGER,
    offered_at   TIMESTAMPTZ,
    checked_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (project_id, kind, item)
);
