-- 0004_user_capacity.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0004_user_capacity.sql. No porting
-- notes beyond `0001`'s general rule. (This column is dropped
-- again in `0009`, ported anyway for the same version-parity
-- reason `PG-002` gave for the PostgreSQL set.)
--
-- `INTEGER` -> `BIGINT` (`CON-006`'s reasoning, carried to this
-- backend): see `0001`'s porting note.

ALTER TABLE users
    ADD COLUMN capacity_points BIGINT NULL
        CHECK (capacity_points IS NULL OR capacity_points > 0);
