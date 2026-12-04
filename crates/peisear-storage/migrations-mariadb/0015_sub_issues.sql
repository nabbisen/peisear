-- 0015_sub_issues.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0015_sub_issues.sql.
--
-- **Triggers omitted, deliberately** -- same note as `0014`.
-- `prevent_sub_issue_nesting_insert`/`_update` are two of the four
-- validation triggers this port carries with `SIGNAL SQLSTATE`
-- rather than SQLite's `[E_CODE]` bracket. Both land in
-- `migrations-mariadb/0022_…`, same version number as the SQLite
-- set's own re-creation of them -- this file stays a permanent
-- placeholder for the trigger logic, the column and its indexes
-- being the part that belongs at this version.
--
-- `TEXT` -> `VARCHAR(36)`: `parent_issue_id` references
-- `issues(id)`, a key column per `0001`'s general rule.
--
-- **Partial indexes are not ported** -- a structural divergence,
-- not a syntax translation. `CREATE INDEX ... WHERE ...` is
-- PostgreSQL/SQLite syntax; MariaDB's `CREATE INDEX` has no
-- predicate clause at all (`ERROR 1064`, measured against a real
-- server). The two indexes below are full indexes on MariaDB --
-- correct, since the predicate only ever controlled index *size*,
-- never query *results* (every production query here still filters
-- explicitly), but larger than the other two backends' own copies
-- by the rows the `WHERE` clause excluded there. No index in this
-- directory is partial, for the same reason -- `0016`'s
-- `idx_issues_planned_window` is the other site.
--
-- **`idx_issues_top_level` is not created at all, for the same
-- reason**: once its own `WHERE parent_issue_id IS NULL` predicate
-- is dropped, its column list (`project_id, status`) is byte-
-- identical to `0001`'s own `idx_issues_status` -- a second index
-- over the same columns in the same order would be a pure,
-- measurable duplicate (same key, same order, no predicate left to
-- distinguish them), not a smaller divergence worth carrying. One
-- index serves both queries on this backend.

ALTER TABLE issues
    ADD COLUMN parent_issue_id VARCHAR(36)
        REFERENCES issues(id) ON DELETE CASCADE;

CREATE INDEX idx_issues_parent ON issues(parent_issue_id);
