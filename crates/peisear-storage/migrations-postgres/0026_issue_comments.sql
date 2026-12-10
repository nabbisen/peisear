-- 0026_issue_comments.sql (PostgreSQL port)
-- Rationale: see migrations/0026_issue_comments.sql. Porting note:
-- `DATETIME` -> `TIMESTAMPTZ`, same reason as `0001`.
--
-- Carries a `rowid` surrogate, `PG-004`'s own precedent (`0023`):
-- `RFC 034` §5.2's read order is `ORDER BY created_at, rowid`, and
-- PostgreSQL has no implicit row identifier stable across an
-- `UPDATE`/`VACUUM` the way SQLite's own `rowid` is — so the column
-- this table needs to support that exact `ORDER BY` has to be added,
-- not ported. Added inline here rather than as a separate `ALTER
-- TABLE` the way `0023` did: `0023`'s nine tables already existed
-- when the need was found; this table does not exist yet, so there
-- is no earlier state to retrofit.

CREATE TABLE issue_comments (
    id         TEXT PRIMARY KEY,
    issue_id   TEXT NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    author_id  TEXT NOT NULL REFERENCES users(id)  ON DELETE CASCADE,
    body       TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    rowid      BIGINT GENERATED ALWAYS AS IDENTITY
);

CREATE INDEX idx_issue_comments_issue ON issue_comments(issue_id, created_at);
