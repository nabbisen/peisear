-- 0008_user_metrics_snapshots.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0008_user_metrics_snapshots.sql.
--
-- `TEXT` -> `VARCHAR(36)` for `id`/`user_id`: key or key
-- reference, per `0001`'s general rule.
--
-- `INTEGER` -> `BIGINT` throughout (`CON-006`'s reasoning, carried
-- to this backend): see `0001`'s porting note.

CREATE TABLE user_metrics_snapshots (
    id            VARCHAR(36) PRIMARY KEY,
    user_id       VARCHAR(36) NOT NULL REFERENCES users(id) ON DELETE CASCADE,

    current_wip            BIGINT NOT NULL,
    in_flight_points       BIGINT NOT NULL,
    capacity_points        BIGINT,
    over_capacity          BIGINT NOT NULL CHECK (over_capacity IN (0, 1)),

    effective_wip_limit    BIGINT NOT NULL,
    over_wip_limit         BIGINT NOT NULL CHECK (over_wip_limit IN (0, 1)),

    captured_at            DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
);

CREATE INDEX idx_user_metrics_snapshots_user_time
    ON user_metrics_snapshots(user_id, captured_at);
