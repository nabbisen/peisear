-- 0003_issue_assignee.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0003_issue_assignee.sql.
--
-- `TEXT` -> `VARCHAR(36)`: `assignee_id` references `users(id)`,
-- which `0001` already made a key column. See `0001`'s porting
-- note for the general reason.

ALTER TABLE issues
    ADD COLUMN assignee_id VARCHAR(36) NULL
        REFERENCES users (id) ON DELETE SET NULL;

CREATE INDEX idx_issues_assignee ON issues (assignee_id);
