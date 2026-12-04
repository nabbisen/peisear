-- 0019_sprint_records.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0019_sprint_records.sql. The backfill's
-- own reasoning (faithful to what it displayed at capture, wrong by
-- exactly the drift that has already happened) is unchanged; this
-- file's notes are about syntax only.
--
-- Porting notes:
-- - `TEXT` -> `VARCHAR(36)` for `sprint_id`: a key or key
--   reference, per `0001`'s general rule.
-- - `DATETIME`/`DATE` -> `DATETIME(6)`/`DATE`, same reasons as
--   `0001`/`0012`.
-- - `date(x)` (SQLite's date-truncation function) -> `DATE(x)`,
--   MariaDB's own function of the identical name. Three call
--   sites: the assignment day, the latest `status_changed` event's
--   day, and the fallback `updated_at` day.
-- - `date(COALESCE(s.completed_at, 'now'))` -> `COALESCE(DATE(s.completed_at),
--   CURDATE())`. SQLite's `date()` recognises the bare string
--   `'now'` as a modifier keyword meaning "today"; MariaDB's `DATE()`
--   has no equivalent overload, so the `COALESCE` moves outside the
--   function call and `CURDATE()` stands in for `date('now')`
--   directly -- the same move `PG-002` made with `CURRENT_DATE`.
-- - `MIN(a, b, c)` (SQLite's scalar, multi-argument `MIN` -- not
--   the aggregate) -> `LEAST(a, b, c)`, MariaDB's own name for the
--   same operation (verified against a real server) -- the same
--   name PostgreSQL uses.
-- - `date(day, '+1 day')` -> `DATE_ADD(day, INTERVAL 1 DAY)`.
-- - `WITH RECURSIVE` -- supported (MariaDB 10.2+), but **not**
--   directly before `INSERT INTO ... SELECT` the way PostgreSQL
--   and SQLite both allow: `WITH cte AS (...) INSERT INTO t SELECT
--   ... FROM cte` is a flat `ERROR 1064` on a real server --
--   MariaDB's grammar only attaches a `WITH` clause to a bare
--   `SELECT`. Worked around by wrapping the whole `WITH`-plus-
--   `SELECT` as one derived table and selecting `*` from it:
--   `INSERT INTO t SELECT * FROM (WITH ... SELECT ...) x` --
--   verified against a real server with a minimal recursive
--   example before applying it here. The CTEs and the final
--   aggregation are otherwise unchanged from the SQLite/PostgreSQL
--   shape.
-- - On a database migrating from empty (this unit's own gate),
--   `sprints` has no `status = 'completed'` rows, so both
--   backfill statements run as before: real SQL, zero rows
--   affected.
-- - `INTEGER` -> `BIGINT` throughout (`CON-006`'s reasoning,
--   carried to this backend): see `0001`'s porting note.

CREATE TABLE sprint_records (
    sprint_id        VARCHAR(36) PRIMARY KEY REFERENCES sprints(id) ON DELETE CASCADE,
    committed_points BIGINT NOT NULL,
    completed_points BIGINT NOT NULL,
    committed_count  BIGINT NOT NULL,
    completed_count  BIGINT NOT NULL,
    captured_at      DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
);

CREATE TABLE sprint_burndown_points (
    sprint_id            VARCHAR(36) NOT NULL REFERENCES sprints(id) ON DELETE CASCADE,
    day                  DATE NOT NULL,
    cumulative_committed BIGINT NOT NULL,
    cumulative_completed BIGINT NOT NULL,
    PRIMARY KEY (sprint_id, day)
);

INSERT INTO sprint_records
    (sprint_id, committed_points, completed_points, committed_count, completed_count)
SELECT
    s.id,
    COALESCE(SUM(COALESCE(i.effort, 0)), 0),
    COALESCE(SUM(CASE WHEN i.status = 'done' THEN COALESCE(i.effort, 0) ELSE 0 END), 0),
    COUNT(i.id),
    COALESCE(SUM(CASE WHEN i.status = 'done' THEN 1 ELSE 0 END), 0)
FROM sprints s
LEFT JOIN sprint_issues si ON si.sprint_id = s.id
LEFT JOIN issues i ON i.id = si.issue_id
WHERE s.status = 'completed'
GROUP BY s.id;

INSERT INTO sprint_burndown_points
    (sprint_id, day, cumulative_committed, cumulative_completed)
SELECT * FROM (
    WITH RECURSIVE
    members AS (
        SELECT
            s.id AS sprint_id,
            COALESCE(i.effort, 0) AS effort,
            DATE(si.assigned_at) AS assigned_day,
            COALESCE(
                (SELECT DATE(MAX(e.occurred_at))
                   FROM issue_events e
                  WHERE e.issue_id = i.id
                    AND e.event_type = 'status_changed'
                    AND e.new_value = 'done'),
                CASE WHEN i.status = 'done' THEN DATE(i.updated_at) END
            ) AS done_day
        FROM sprints s
        JOIN sprint_issues si ON si.sprint_id = s.id
        JOIN issues i ON i.id = si.issue_id
        WHERE s.status = 'completed'
    ),
    bounds AS (
        SELECT
            s.id AS sprint_id,
            s.starts_on AS start_day,
            LEAST(s.ends_on, COALESCE(DATE(s.completed_at), CURDATE()), CURDATE()) AS end_day
        FROM sprints s
        WHERE s.status = 'completed'
          AND EXISTS (SELECT 1 FROM sprint_issues si WHERE si.sprint_id = s.id)
    ),
    days(sprint_id, day, end_day) AS (
        SELECT sprint_id, start_day, end_day FROM bounds WHERE start_day <= end_day
        UNION ALL
        SELECT sprint_id, DATE_ADD(day, INTERVAL 1 DAY), end_day FROM days WHERE day < end_day
    )
    SELECT
        d.sprint_id,
        d.day,
        COALESCE(SUM(CASE WHEN m.assigned_day <= d.day THEN m.effort ELSE 0 END), 0),
        COALESCE(SUM(CASE WHEN m.done_day IS NOT NULL AND m.done_day <= d.day THEN m.effort ELSE 0 END), 0)
    FROM days d
    JOIN members m ON m.sprint_id = d.sprint_id
    GROUP BY d.sprint_id, d.day
) x;
