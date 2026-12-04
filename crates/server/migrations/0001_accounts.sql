-- Accounts and their login sessions (M2 plan, Task 4; ADR 022).
--
-- Migrations are expand-only within M2: later files only add tables,
-- columns or indexes, so an older server still runs against this schema.
-- Never edit this file once merged: the server checks its checksum.

-- One row per GitHub user who signed in. Only the data spec 9 allows: the
-- GitHub numeric id and login, the profile chosen at first login, and when
-- the 16+ box and the terms were accepted. No e-mail.
CREATE TABLE accounts (
    id                BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    github_id         BIGINT      NOT NULL UNIQUE,
    github_login      TEXT        NOT NULL,
    -- The profile columns stay NULL until the first-login screen is done
    -- (`profile_done_at` is then set).
    display_name      TEXT,
    lang              TEXT        CHECK (lang IN ('pt', 'en')),
    track             TEXT,
    -- The character's look (`Look` in crates/shared), as JSON.
    look              JSONB,
    age_confirmed_at  TIMESTAMPTZ,
    terms_version     TEXT,
    terms_accepted_at TIMESTAMPTZ,
    profile_done_at   TIMESTAMPTZ,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- One row per signed-in browser. The cookie holds a random token; the
-- database keeps only its SHA-256, so a leaked table cannot sign anyone in.
CREATE TABLE sessions (
    token_hash BYTEA       PRIMARY KEY CHECK (octet_length(token_hash) = 32),
    account_id BIGINT      NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at TIMESTAMPTZ NOT NULL
);

-- Signing an account out everywhere, and the cascade on deletion, look
-- sessions up by account.
CREATE INDEX sessions_account_id ON sessions (account_id);
