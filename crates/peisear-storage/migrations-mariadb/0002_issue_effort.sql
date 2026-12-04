-- 0002_issue_effort.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0002_issue_effort.sql. No porting
-- notes beyond `0001`'s general rule.
--
-- `INTEGER` -> `BIGINT` (`CON-006`'s reasoning, carried to this
-- backend): see `0001`'s porting note.

ALTER TABLE issues
    ADD COLUMN effort BIGINT NULL CHECK (effort IS NULL OR effort > 0);
