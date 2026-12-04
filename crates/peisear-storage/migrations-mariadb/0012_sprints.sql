-- 0012_sprints.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0012_sprints.sql.
--
-- `TEXT` -> `VARCHAR(36)` for `id`/`team_id`/`issue_id`/
-- `sprint_id`: key or key reference, per `0001`'s general rule.
--
-- `sprints.status` is a separate finding past `0001`'s general
-- rule, the same shape as `issues.status`: not a key, but
-- `idx_sprints_team_status` indexes it together with `team_id` and
-- `starts_on`, and a composite index with any bare-`TEXT` member
-- fails the same key-length error a primary key would. Vocabulary
-- (`'planned'`/`'active'`/`'completed'`, enforced by the unchanged
-- `CHECK` below) is 9 characters at its longest; `VARCHAR(16)`
-- leaves headroom.
--
-- `name`/`goal` stay plain `TEXT`: not indexed, so `0001`'s
-- general rule leaves them unchanged.

CREATE TABLE sprints (
    id          VARCHAR(36) PRIMARY KEY,
    team_id     VARCHAR(36) NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
    name        TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
    goal        TEXT,
    starts_on   DATE NOT NULL,
    ends_on     DATE NOT NULL,
    status      VARCHAR(16) NOT NULL DEFAULT 'planned'
                CHECK (status IN ('planned', 'active', 'completed')),
    started_at  DATETIME(6),
    completed_at DATETIME(6),
    created_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),

    CHECK (starts_on <= ends_on)
);

CREATE INDEX idx_sprints_team_status ON sprints(team_id, status, starts_on DESC);
CREATE INDEX idx_sprints_team_dates ON sprints(team_id, starts_on, ends_on);

CREATE TABLE sprint_issues (
    issue_id    VARCHAR(36) PRIMARY KEY REFERENCES issues(id) ON DELETE CASCADE,
    sprint_id   VARCHAR(36) NOT NULL REFERENCES sprints(id) ON DELETE CASCADE,
    assigned_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
);

CREATE INDEX idx_sprint_issues_sprint ON sprint_issues(sprint_id, assigned_at);
