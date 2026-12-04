-- 0001_initial.sql (MariaDB port, MDB-001)
--
-- Schema and rationale: see migrations/0001_initial.sql. Porting
-- notes for this file only -- see dialect.rs's own module doc for
-- the general rules this whole directory follows.
--
-- `TEXT` cannot be a key column on MariaDB (`RFC 028` §2.7, §3,
-- measured against a real `mariadb:11`): `CREATE TABLE t (id TEXT
-- PRIMARY KEY)` fails with `ERROR 1170: BLOB/TEXT column 'id' used
-- in key specification without a key length`, and a prefix key
-- does not compose with a foreign key referencing it (`ERROR 1005
-- ... errno: 150`). So every id column -- `Uuid::new_v4().to_string()`,
-- 36 characters, measured in the Rust layer -- becomes `VARCHAR(36)`
-- here and in every other file in this directory. `email` and
-- `description` are plain `TEXT`, carried unchanged: neither is a
-- key, and this port only converts what the key-length rule forces.
--
-- `users.email`'s inline `UNIQUE` is a second, narrower finding
-- (`MDB-001`'s own report): a single-column `UNIQUE` on bare `TEXT`
-- is accepted without a key length, because MariaDB silently
-- builds it as `UNIQUE KEY ... USING HASH` rather than the usual
-- BTree -- verified with a real duplicate insert, rejected with
-- `ERROR 1062`. A plain (non-unique, or multi-column) `CREATE
-- INDEX` on bare `TEXT` gets no such treatment and fails the same
-- way the key-length rule does, which is why this file does not
-- carry `0001`'s own `CREATE INDEX idx_users_email ON users
-- (email)`: it is redundant with the `UNIQUE` constraint's own
-- HASH index (SQLite's own comment on this line already calls the
-- `CREATE INDEX` "documentation"), and email lookup is always an
-- equality match, which a HASH index serves directly. Dropped for
-- MariaDB specifically rather than carried as a statement that
-- would need its own workaround.
--
-- `issues.status` is a second, separate finding past what `RFC
-- 028` `§2.7`/`§3` scoped (the 12 `TEXT PRIMARY KEY` columns and 30
-- `REFERENCES` lines): `0001`'s own `idx_issues_status` indexes
-- `(project_id, status)` together, and a composite index with *any*
-- bare-`TEXT` member fails the identical key-length error, even
-- though `status` is neither a primary key nor a foreign key.
-- Measured directly: `CREATE INDEX ... ON t(id, status)` with
-- `status TEXT` -- `ERROR 1071: Specified key was too long; max key
-- length is 3072 bytes`. `status`'s own vocabulary
-- (`'open'`/`'in_progress'`/`'done'`, enforced by the unchanged
-- `CHECK` below) is 11 characters at its longest; `VARCHAR(16)`
-- leaves headroom without inventing a number. Three further columns
-- hit this same composite-index shape elsewhere in this directory
-- (`issue_events.project_id`, `notifications.kind`,
-- `sprints.status`) -- each file names it at the point it occurs.
--
-- `DATETIME` -> `DATETIME(6)`: every instant column in this
-- directory carries microsecond precision from its first
-- declaration, the same way PostgreSQL's `TIMESTAMPTZ` does
-- unconditionally (`PG-002`'s own measurement) -- MariaDB's bare
-- `DATETIME` defaults to whole-second precision, which would
-- silently reproduce the exact `NFR-CONC-001` defect
-- `0021_updated_at_millisecond_precision.sql` exists to fix, for
-- any column this file does not also list there. Declaring `(6)`
-- everywhere from `0001` onward means `0021`'s MariaDB port can
-- create all seven bump triggers directly, once, the same way
-- `PG-003` did -- there is no second-precision window to upgrade
-- out of later.
--
-- `INTEGER` -> `BIGINT` (`CON-006`'s reasoning, unchanged):
-- MariaDB's `INTEGER`/`INT` is a real, fixed 4-byte integer, not a
-- SQLite type affinity, and this crate's own Rust layer binds every
-- such column as `i64`, which a 4-byte column does not fit. Carried
-- through every file in this directory the same way `PG-002`
-- carried it for PostgreSQL.
--
-- MariaDB has no per-connection `PRAGMA foreign_keys` -- foreign
-- key enforcement is unconditional (InnoDB, the only engine this
-- schema uses), so the SQLite comment about enabling it in
-- `pool.rs` has nothing to port, same as the PostgreSQL set.

CREATE TABLE users (
    id           VARCHAR(36) PRIMARY KEY NOT NULL,
    email        TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    display_name TEXT NOT NULL,
    created_at   DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
);

CREATE TABLE projects (
    id          VARCHAR(36) PRIMARY KEY NOT NULL,
    owner_id    VARCHAR(36) NOT NULL,
    name        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE
);

CREATE INDEX idx_projects_owner ON projects (owner_id);

-- status: 'open' | 'in_progress' | 'done'
-- priority: 'low' | 'medium' | 'high' | 'urgent'
CREATE TABLE issues (
    id          VARCHAR(36) PRIMARY KEY NOT NULL,
    project_id  VARCHAR(36) NOT NULL,
    author_id   VARCHAR(36) NOT NULL,
    title       TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    status      VARCHAR(16) NOT NULL DEFAULT 'open'
                  CHECK (status IN ('open', 'in_progress', 'done')),
    priority    TEXT NOT NULL DEFAULT 'medium'
                  CHECK (priority IN ('low', 'medium', 'high', 'urgent')),
    position    BIGINT NOT NULL DEFAULT 0,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    FOREIGN KEY (project_id) REFERENCES projects (id) ON DELETE CASCADE,
    FOREIGN KEY (author_id)  REFERENCES users (id)    ON DELETE CASCADE
);

CREATE INDEX idx_issues_project ON issues (project_id);
CREATE INDEX idx_issues_status  ON issues (project_id, status);
