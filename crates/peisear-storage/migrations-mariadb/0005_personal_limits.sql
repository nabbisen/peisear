-- 0005_personal_limits.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0005_personal_limits.sql. No porting
-- notes beyond `0001`'s general rule.
--
-- `INTEGER` -> `BIGINT` for both columns (`CON-006`'s reasoning,
-- carried to this backend): see `0001`'s porting note.

ALTER TABLE users
    ADD COLUMN wip_limit BIGINT NULL
        CHECK (wip_limit IS NULL OR wip_limit > 0);

ALTER TABLE projects
    ADD COLUMN wip_limit_default BIGINT NULL
        CHECK (wip_limit_default IS NULL OR wip_limit_default > 0);
