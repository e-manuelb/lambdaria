-- A migration only a "newer server" knows: `old_binary_ignores_newer_migration`
-- applies it, then checks that the real (older) migrator still starts.
CREATE TABLE future_feature (id BIGINT PRIMARY KEY);
