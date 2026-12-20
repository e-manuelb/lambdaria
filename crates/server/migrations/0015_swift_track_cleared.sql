-- Accounts that picked Swift get no track (C9 Task 0, ADR 040).
--
-- Swift left the launch (2026-12-14) and Ruby took its variant and its
-- world-map slot. The id `swift` stays reserved for Swift (ADR 029), so no
-- current server knows it: `Track::from_id("swift")` is `None`, and such an
-- account already played with no track. This makes that explicit in the
-- data. Expand-only: older images read NULL as "no track" too.
-- It runs at startup, before the server listens: `db::migrate` returns a
-- `Result`, and `?` in `main.rs` turns a failed UPDATE into an `Err` that
-- stops the server instead of serving a half-migrated database (Book ch. 9).
-- Never edit this file once merged: the server checks its checksum.

UPDATE accounts SET track = NULL WHERE track = 'swift';
