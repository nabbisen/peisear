-- 0014_updated_at_columns.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0014_updated_at_columns.sql.
--
-- **Triggers omitted, deliberately** -- same move `PG-002` made,
-- for the same reason. The four bump triggers the SQLite original
-- creates here (`sprints_updated_at`, `teams_updated_at`,
-- `team_memberships_updated_at`, `user_capacities_updated_at`) are
-- part of the eleven this schema carries in total; MariaDB never
-- had the whole-second defect `0021` exists to fix on SQLite
-- (`0001`'s own porting note: `DATETIME(6)` carries microsecond
-- precision from the column's first declaration), so there is
-- nothing to *upgrade* later, and this port creates all seven bump
-- triggers directly, once, in `0021` -- same as PostgreSQL. This
-- file stays a permanent placeholder for the trigger it was going
-- to own, the same way `migrations-postgres/0014_…` does.
--
-- Porting note: `DATETIME` -> `DATETIME(6)`, same reason as
-- `0001`. `COALESCE` is standard SQL, unchanged.

ALTER TABLE sprints
    ADD COLUMN updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6);

UPDATE sprints SET updated_at = COALESCE(
    completed_at,
    started_at,
    created_at
);

ALTER TABLE teams
    ADD COLUMN updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6);

UPDATE teams SET updated_at = created_at;

ALTER TABLE team_memberships
    ADD COLUMN updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6);

UPDATE team_memberships SET updated_at = joined_at;

ALTER TABLE user_capacities
    ADD COLUMN updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6);

UPDATE user_capacities SET updated_at = created_at;
