-- 0018_remove_issue_position.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0018_remove_issue_position.sql. No
-- porting notes -- `ALTER TABLE ... DROP COLUMN` is standard SQL,
-- supported identically.

ALTER TABLE issues DROP COLUMN position;
