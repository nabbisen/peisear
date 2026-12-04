-- 0020_sprint_record_contributor_basis.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0020_sprint_record_contributor_basis.sql.
--
-- `INTEGER` -> `BIGINT` for both columns (`CON-006`'s reasoning,
-- carried to this backend): see `0001`'s porting note. A correlated
-- subquery referencing the row being updated by name, in its own
-- `UPDATE ... SET x = (SELECT ... WHERE sprint_records.sprint_id =
-- ...)`, is verified to work on a real server -- MariaDB only
-- refuses a subquery that selects *from* the table being updated,
-- not one that merely names one of its columns in a correlated
-- condition.

ALTER TABLE sprint_records ADD COLUMN contributor_count BIGINT NOT NULL DEFAULT 0;
ALTER TABLE sprint_records
    ADD COLUMN had_unassigned_contributor BIGINT NOT NULL DEFAULT 0
    CHECK (had_unassigned_contributor IN (0, 1));

UPDATE sprint_records
SET contributor_count = (
        SELECT COUNT(DISTINCT i.assignee_id)
        FROM sprint_issues si
        JOIN issues i ON i.id = si.issue_id
        WHERE si.sprint_id = sprint_records.sprint_id
          AND i.status = 'done'
    ),
    had_unassigned_contributor = (
        SELECT CASE WHEN COALESCE(SUM(CASE WHEN i.assignee_id IS NULL THEN 1 ELSE 0 END), 0) > 0
                    THEN 1 ELSE 0 END
        FROM sprint_issues si
        JOIN issues i ON i.id = si.issue_id
        WHERE si.sprint_id = sprint_records.sprint_id
          AND i.status = 'done'
    );
