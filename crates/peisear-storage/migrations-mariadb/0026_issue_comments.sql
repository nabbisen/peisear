-- 0026_issue_comments.sql (MariaDB port)
-- Rationale: see migrations/0026_issue_comments.sql.
--
-- `TEXT` -> `VARCHAR(36)` for `id`/`issue_id`/`author_id`: keys or
-- key references, per `0001`'s general rule. `DATETIME` ->
-- `DATETIME(6)` with `CURRENT_TIMESTAMP(6)`, `0021`'s
-- millisecond-precision convention.
--
-- Carries a `rowid` surrogate, `MDB-001`'s own precedent (`0023`),
-- for the same reason PostgreSQL's port does above: `RFC 034` §5.2's
-- read order is `ORDER BY created_at, rowid`, and InnoDB clusters
-- this table by its uuid `PRIMARY KEY`, so same-millisecond ties
-- would return in uuid-lexicographic order, not insertion order,
-- without it (`0023`'s own finding, verified against a real server
-- for nine other tables; not re-verified per-table here, since the
-- underlying clustering behavior is a property of InnoDB, not of
-- any one table's data). `BIGINT AUTO_INCREMENT UNIQUE` as a plain
-- secondary column, not the table's `PRIMARY KEY` — MariaDB has no
-- `GENERATED ALWAYS AS IDENTITY`. Added inline rather than as a
-- separate `ALTER TABLE`, the same reason the PostgreSQL port's own
-- comment gives: this table does not exist yet, so there is no
-- earlier state to retrofit.

CREATE TABLE issue_comments (
    id         VARCHAR(36) PRIMARY KEY,
    issue_id   VARCHAR(36) NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    author_id  VARCHAR(36) NOT NULL REFERENCES users(id)  ON DELETE CASCADE,
    body       TEXT NOT NULL,
    created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    rowid      BIGINT AUTO_INCREMENT UNIQUE
);

CREATE INDEX idx_issue_comments_issue ON issue_comments(issue_id, created_at);
