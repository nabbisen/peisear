-- 0023_rowid_surrogate_for_ordering.sql (MariaDB only, MDB-001)
--
-- Not a port, the same reason `PG-004`'s own file is not a port.
-- SQLite gives every table an implicit `rowid`, and nine production
-- queries' own `ORDER BY ..., rowid {ASC,DESC}` lean on it as a
-- tiebreak where the leading column ties (`issues.rs`'s own doc
-- comment). The handoff's own instruction was to measure, not
-- assume, whether MariaDB needs the identical surrogate -- it does,
-- and worse than not needing one: InnoDB clusters every table by
-- its `PRIMARY KEY` (this schema's uuid keys), so same-second ties
-- return in uuid-lexicographic order, not insertion order, verified
-- directly against a real server. That is strictly worse than
-- SQLite's own scan-order tiebreak, and a different failure from
-- PostgreSQL's own reason for `PG-004` (`ctid` is unstable, not
-- merely uuid-ordered) -- both backends end up needing the same
-- surrogate, for two different underlying reasons.
--
-- MariaDB has no `GENERATED ALWAYS AS IDENTITY` (PostgreSQL/
-- standard-SQL syntax -- a bare `ERROR 1064`, measured). The
-- verified working equivalent is `BIGINT AUTO_INCREMENT UNIQUE` as
-- a plain secondary column (not the table's `PRIMARY KEY`, which
-- stays the uuid): confirmed directly against a real server,
-- including that it never reuses a value after a row is deleted,
-- the same "stronger than the thing it stands in for" property
-- `PG-004` documented for PostgreSQL's identity sequence.
-- `ALTER TABLE ... ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE`
-- is accepted directly, with no separate `ALTER ... ADD UNIQUE`
-- step required.
--
-- Named `rowid` on all nine tables, matching `PG-004`'s own choice,
-- to keep every `ORDER BY` clause in `src/` byte-identical across
-- all three backends.
--
-- `migration_drift.rs`'s three-way guard carries a named,
-- `MARIADB_ONLY` exception for exactly this filename, mirroring the
-- existing `POSTGRES_ONLY` entry -- there is nothing for
-- `migrations/0023` to port, since SQLite already has what this
-- file adds for free.

ALTER TABLE issues ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE;
ALTER TABLE projects ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE;
ALTER TABLE issue_events ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE;
ALTER TABLE metrics_snapshots ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE;
ALTER TABLE user_metrics_snapshots ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE;
ALTER TABLE user_capacities ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE;
ALTER TABLE notifications ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE;
ALTER TABLE sprints ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE;
ALTER TABLE sprint_issues ADD COLUMN rowid BIGINT AUTO_INCREMENT UNIQUE;
