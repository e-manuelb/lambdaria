-- Opaque handles for mutes and blocks (M2 Task 17b).
--
-- `GET /me/blocks` lists the people an account muted or blocked, and
-- `POST /me/blocks/{handle}/remove` undoes one, even when that person has
-- left the room. The client must name the row without learning the other
-- account's id, so each row gets its own random handle.
--
-- Why a UUID made by the database: `gen_random_uuid()` is built into
-- PostgreSQL 13 and later (CI and staging run 18), draws 122 random bits,
-- so a handle cannot be guessed or counted through, and as a column
-- default it also fills every existing row and every row an older server
-- inserts. The server reads it as text and needs no UUID crate.
--
-- Expand-only, like every M2 migration: two new columns with a default,
-- so an older server still runs against this schema.
-- Never edit this file once merged: the server checks its checksum.

ALTER TABLE mutes ADD COLUMN handle UUID NOT NULL DEFAULT gen_random_uuid();
CREATE UNIQUE INDEX mutes_handle ON mutes (handle);

ALTER TABLE blocks ADD COLUMN handle UUID NOT NULL DEFAULT gen_random_uuid();
CREATE UNIQUE INDEX blocks_handle ON blocks (handle);
