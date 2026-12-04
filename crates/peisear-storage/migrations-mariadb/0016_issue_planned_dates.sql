-- 0016_issue_planned_dates.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0016_issue_planned_dates.sql.
--
-- **Triggers omitted, deliberately** -- same note as `0014`/`0015`.
-- `issues_planned_range_check_insert`/`_update` are the remaining
-- two of the four validation triggers this port carries. Both land
-- in `migrations-mariadb/0022_…` -- this file stays a permanent
-- placeholder, the column being the part that belongs at this
-- version.
--
-- Porting note: the SQLite original types these columns
-- `TIMESTAMP`; ported as `DATETIME(6)` for the same reason as every
-- other instant-valued column in this directory (`0001`).
--
-- **Partial index not ported** -- same divergence as `0015`'s two
-- indexes, for the identical reason (`CREATE INDEX ... WHERE ...`
-- is not MariaDB syntax). This one is not a duplicate of any other
-- index in this schema, so it is still created, just without the
-- predicate -- full rather than partial.

ALTER TABLE issues
    ADD COLUMN planned_start_at DATETIME(6);

ALTER TABLE issues
    ADD COLUMN planned_end_at DATETIME(6);

CREATE INDEX idx_issues_planned_window ON issues(planned_start_at);
