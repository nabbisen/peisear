-- 0006_issue_events.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0006_issue_events.sql.
--
-- `TEXT` -> `VARCHAR(36)` for `id`/`issue_id`/`actor_id`: keys or
-- key references, per `0001`'s general rule.
--
-- `project_id` is a second, separate finding (named in `0001`'s own
-- note): it is denormalised, not a foreign key, but
-- `idx_issue_events_project` indexes it together with
-- `occurred_at`, and a composite index with any bare-`TEXT` member
-- fails the same key-length error a primary key would. It carries
-- the same uuid shape as every other `project_id` column in this
-- schema, so `VARCHAR(36)` is the same conversion for the same
-- reason, found by the index rather than by the key.

CREATE TABLE issue_events (
    id             VARCHAR(36) PRIMARY KEY,
    issue_id       VARCHAR(36) REFERENCES issues(id) ON DELETE SET NULL,
    project_id     VARCHAR(36) NOT NULL,
    actor_id       VARCHAR(36) REFERENCES users(id) ON DELETE SET NULL,
    event_type     TEXT NOT NULL CHECK (event_type IN (
        'created',
        'status_changed',
        'assignee_changed',
        'effort_changed',
        'deleted'
    )),
    previous_value TEXT,
    new_value      TEXT,
    occurred_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
);

CREATE INDEX idx_issue_events_issue ON issue_events(issue_id, occurred_at);
CREATE INDEX idx_issue_events_project ON issue_events(project_id, occurred_at);
CREATE INDEX idx_issue_events_actor ON issue_events(actor_id, occurred_at);
