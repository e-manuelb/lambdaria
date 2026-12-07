-- Drop the deprecated GitHub columns (M3 plan, Task 22; ADR 026).
--
-- Since migration 0009 (Task 4) the server finds and creates accounts
-- through `auth_identities` only and never reads or writes these columns;
-- every GitHub login already has its identity row (backfilled by 0004).
-- NOT expand-only: the one migration in M3 that removes something. A server
-- image from before Task 4 writes these columns (and its
-- `ON CONFLICT (github_id)` needs the unique index), so it stops working
-- after this migration; images from Task 4 on keep working (docs/deploy.md).
-- Never edit this file once merged: the server checks its checksum.

-- `UNIQUE` on `github_id` in 0001 made the constraint (and its index)
-- `accounts_github_id_key`. Dropping it first says so; dropping the column
-- would also remove it.
ALTER TABLE accounts
    DROP CONSTRAINT accounts_github_id_key,
    DROP COLUMN github_id,
    DROP COLUMN github_login;
