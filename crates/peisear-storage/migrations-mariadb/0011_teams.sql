-- 0011_teams.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0011_teams.sql.
--
-- `TEXT` -> `VARCHAR(36)` for `id`/`team_id`/`user_id`: key or key
-- reference, per `0001`'s general rule.
--
-- `teams.slug` stays bare `TEXT`, deliberately: it carries a
-- single-column `UNIQUE` only (no separate `CREATE INDEX`, unlike
-- `users.email`), and `0001`'s porting note already measured that
-- a single-column `UNIQUE` on `TEXT` is accepted via MariaDB's own
-- `USING HASH` fallback. Converting it would be rewriting text this
-- unit's own rule does not require.
--
-- `name`/`description`/`role` are plain `TEXT`, not indexed, so
-- `0001`'s general rule leaves them unchanged.

CREATE TABLE teams (
    id          VARCHAR(36) PRIMARY KEY,
    name        TEXT NOT NULL,
    slug        TEXT NOT NULL UNIQUE
                CHECK (length(slug) BETWEEN 1 AND 64
                   AND slug = lower(slug)),
    description TEXT,
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
);

CREATE TABLE team_memberships (
    team_id     VARCHAR(36) NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
    user_id     VARCHAR(36) NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role        TEXT NOT NULL CHECK (role IN ('admin', 'member', 'viewer')),
    joined_at   DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),

    PRIMARY KEY (team_id, user_id)
);

CREATE INDEX idx_team_memberships_user ON team_memberships(user_id);

ALTER TABLE projects ADD COLUMN team_id VARCHAR(36) REFERENCES teams(id) ON DELETE SET NULL;
CREATE INDEX idx_projects_team ON projects(team_id);
