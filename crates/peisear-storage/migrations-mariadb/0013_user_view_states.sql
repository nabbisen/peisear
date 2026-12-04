-- 0013_user_view_states.sql (MariaDB port, MDB-001)
-- Rationale: see migrations/0013_user_view_states.sql.
--
-- `TEXT` -> `VARCHAR(36)` for `user_id`: a key reference, per
-- `0001`'s general rule.
--
-- `view_key` is a genuinely different case from `0001`'s other
-- key-length conversions, and the handoff's own framing
-- ("`view_key`/`kind` are bounded vocabulary strings") undersells
-- it: `peisear-storage::view_states`'s own doc comment calls it
-- "a stable namespace prefix... with a variable suffix (the
-- project id)", and the only shape that exists today,
-- `project_issues:{36-char uuid}`, measures 51 characters, not a
-- short fixed token like `notifications.kind`. That module's own
-- doc also says "as more list views land, add their key shapes
-- here" -- so this bound is a ceiling on an open-ended, growing
-- set, not a closed vocabulary's exact measurement. `VARCHAR(100)`
-- gives roughly double the one measured shape's length; any future
-- key shape added to that module must fit under it, which is a
-- constraint this port adds that SQLite and PostgreSQL do not
-- carry -- worth stating plainly rather than silently.
--
-- `updated_at` here is declared `TEXT` in the SQLite original
-- (`DEFAULT (CURRENT_TIMESTAMP)`, parenthesised because SQLite
-- requires it for a non-literal default on a `TEXT`-typed column)
-- rather than `DATETIME`, carried through in the PostgreSQL port
-- as `TIMESTAMPTZ` regardless of the declared SQLite type. Doing
-- the same here: `DATETIME(6)`, matching every other instant
-- column in this directory rather than the SQLite source's own
-- incidental column type.

CREATE TABLE user_view_states (
    user_id     VARCHAR(36) NOT NULL,
    view_key    VARCHAR(100) NOT NULL,
    state_json  TEXT NOT NULL,
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),

    PRIMARY KEY (user_id, view_key),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);
