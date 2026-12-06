-- The deprecated GitHub columns may be NULL (M3 plan, Task 4; ADR 026).
--
-- From this migration on, the server finds and creates accounts through
-- `auth_identities` only, so a new account leaves `github_id` and
-- `github_login` NULL. Expand-only: nothing is dropped, and the unique
-- index on `github_id` stays, so an older server still runs against this
-- schema and keeps writing both columns (its `ON CONFLICT (github_id)`
-- needs that index). Task 22 drops the columns once this has been deployed.
-- Never edit this file once merged: the server checks its checksum.
ALTER TABLE accounts
    ALTER COLUMN github_id DROP NOT NULL,
    ALTER COLUMN github_login DROP NOT NULL;

COMMENT ON COLUMN accounts.github_id IS
    'Deprecated (ADR 026): use auth_identities. NULL for accounts made since 0009; dropped in M3.';
COMMENT ON COLUMN accounts.github_login IS
    'Deprecated (ADR 026): use auth_identities. NULL for accounts made since 0009; dropped in M3.';
