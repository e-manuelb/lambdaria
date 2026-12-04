-- Login identities, apart from the account (M2 plan, Task 8b; ADR 026).
--
-- Expand-only, like every M2 migration: a new table and a copy of existing
-- data, nothing dropped or renamed, so an older server still runs against
-- this schema. There is no 0002 (Task 8 needed no migration) and 0003 is
-- Task 9's chat messages; sqlx applies whichever of them is missing, in
-- any order, because the server ignores gaps (`set_ignore_missing`).
-- Never edit this file once merged: the server checks its checksum.

-- One row per way an account signs in: which provider, and who the user is
-- there. GitHub is the only provider for now; another one later is a new
-- value in the CHECK, not a new column on `accounts`.
CREATE TABLE auth_identities (
    id               BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- Deleting an account deletes its identities with it.
    account_id       BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    provider         TEXT        NOT NULL CHECK (provider IN ('github')),
    -- The provider's stable user id, as text so any provider fits (GitHub's
    -- numeric id; dev-login's fake users keep their negative ids).
    provider_user_id TEXT        NOT NULL,
    -- The provider's current user name, refreshed at each login.
    login            TEXT        NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- A user of a provider signs in to one account only.
    UNIQUE (provider, provider_user_id)
);

-- Loading an account's login, and the cascade on deletion, look identities
-- up by account.
CREATE INDEX auth_identities_account_id ON auth_identities (account_id);

-- Every existing account signed in with GitHub (0001 makes `github_id` and
-- `github_login` NOT NULL, so no row is skipped).
INSERT INTO auth_identities (account_id, provider, provider_user_id, login, created_at)
SELECT id, 'github', github_id::text, github_login, created_at
FROM accounts;

-- DEPRECATED: `accounts.github_id` and `accounts.github_login` stay for now,
-- because an older server still reads and writes them. New code writes both
-- them and `auth_identities` (github_id is NOT NULL UNIQUE), and reads the
-- login from `auth_identities`. An M3 cleanup migration drops them.
COMMENT ON COLUMN accounts.github_id IS
    'Deprecated (ADR 026): use auth_identities. Still written; dropped in M3.';
COMMENT ON COLUMN accounts.github_login IS
    'Deprecated (ADR 026): use auth_identities. Still written; dropped in M3.';
