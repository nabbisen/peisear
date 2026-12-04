-- 0010_notifications.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0010_notifications.sql.
--
-- `TEXT` -> `VARCHAR(36)` for `id`/`user_id`: key or key
-- reference, per `0001`'s general rule.
--
-- `notifications.kind` and `notification_preferences.kind` are
-- two separate findings past `0001`'s general rule, for two
-- different reasons:
--
-- - `notification_preferences.kind` is part of this table's own
--   composite `PRIMARY KEY (user_id, kind)` -- a key column, same
--   rule as any other.
-- - `notifications.kind` is *not* a key here, but
--   `idx_notifications_user_kind_created` indexes it together with
--   `user_id` and `created_at`, and a composite index with any
--   bare-`TEXT` member fails the same way a key does (measured in
--   `0001`'s own porting note). Found by the index, not the key --
--   the same shape as `0006`'s `issue_events.project_id`.
--
-- Both columns hold the same vocabulary
-- (`peisear_core::notifications::kind`): measured, the longest
-- live value is `project_trend_decline` (21 characters, declared
-- but not yet emitted); `VARCHAR(32)` leaves headroom without
-- inventing a number.

CREATE TABLE notifications (
    id              VARCHAR(36) PRIMARY KEY,
    user_id         VARCHAR(36) NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind            VARCHAR(32) NOT NULL,
    severity        TEXT NOT NULL CHECK (severity IN ('info', 'watch')),
    title           TEXT NOT NULL,
    body            TEXT NOT NULL,
    payload_json    TEXT,
    created_at      DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    read_at         DATETIME(6),
    dispatched_via  TEXT NOT NULL DEFAULT ''
);

CREATE INDEX idx_notifications_user_kind_created
    ON notifications(user_id, kind, created_at DESC);

CREATE INDEX idx_notifications_user_created
    ON notifications(user_id, created_at DESC);


CREATE TABLE notification_preferences (
    user_id        VARCHAR(36) NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind           VARCHAR(32) NOT NULL,
    channels       TEXT NOT NULL DEFAULT 'in_app',
    min_severity   TEXT NOT NULL DEFAULT 'info'
                   CHECK (min_severity IN ('info', 'watch')),

    PRIMARY KEY (user_id, kind)
);
