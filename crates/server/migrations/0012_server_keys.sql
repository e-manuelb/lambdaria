-- The server's own secret keys (M3 plan, Task 11; ADR 031).
--
-- One row per key, by name. Today only `receipts`: 32 random bytes from the
-- operating system, made by the server the first time it signs or checks a
-- guest receipt (`crates/server/src/receipt.rs`). A key never leaves the
-- database except into the server's memory: it is not exported, logged or
-- sent to any client. Deleting the row makes a new key on next use, and
-- every receipt signed with the old one stops counting.
-- Expand-only: a new table, nothing else changes.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE server_keys (
    name       TEXT        PRIMARY KEY,
    key        BYTEA       NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
