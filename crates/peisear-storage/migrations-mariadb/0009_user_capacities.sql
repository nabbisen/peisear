-- 0009_user_capacities.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0009_user_capacities.sql.
--
-- Porting notes:
-- - `TEXT` -> `VARCHAR(36)` for `id`/`user_id`: key or key
--   reference, per `0001`'s general rule.
-- - `DATETIME` -> `DATETIME(6)`, same reason as `0001`. `DATE`
--   needs no change -- MariaDB's `DATE` carries no time component
--   either, same as SQLite's.
-- - **UUID generation**: SQLite's `lower(hex(randomblob(16)))`
--   builds a 32-character lowercase hex string with no application
--   involvement. MariaDB's own pure-SQL equivalent (built in since
--   10.7, no plugin required) is `UUID()`, which returns a
--   *formatted* uuid (`8-4-4-4-12` hyphenated) -- `REPLACE(UUID(),
--   '-', '')` strips the hyphens to match the same bare-hex-string
--   shape the application layer already expects, the same move
--   `PG-002` made with `gen_random_uuid()`.
-- - On a database migrating from empty (this unit's own gate),
--   `users` has no rows with `capacity_points IS NOT NULL`, so this
--   `INSERT ... SELECT` and the following `ALTER TABLE ... DROP
--   COLUMN` both run as before: a no-op `INSERT` and a real `DROP
--   COLUMN` on a column with no data to lose either way.
-- - `INTEGER` -> `BIGINT` (`CON-006`'s reasoning, carried to this
--   backend): see `0001`'s porting note.

CREATE TABLE user_capacities (
    id            VARCHAR(36) PRIMARY KEY,
    user_id       VARCHAR(36) NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    points        BIGINT NOT NULL CHECK (points >= 0),
    period_start  DATE,
    period_end    DATE,
    note          TEXT,
    created_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),

    CHECK (period_start IS NULL OR period_end IS NULL OR period_start <= period_end)
);

CREATE INDEX idx_user_capacities_user_period
    ON user_capacities(user_id, period_start, period_end);

INSERT INTO user_capacities (id, user_id, points, period_start, period_end, note)
SELECT
    REPLACE(UUID(), '-', ''),
    id,
    capacity_points,
    NULL,
    NULL,
    'migrated from 0.11.0 users.capacity_points'
FROM users
WHERE capacity_points IS NOT NULL;

ALTER TABLE users DROP COLUMN capacity_points;
