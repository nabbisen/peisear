-- 0025_update_of_fires_only_when_first.sql (MariaDB port, MDB-006)
--
-- `MDB-004`'s review (Finding 1) measured what `RFC 028 §2.4`'s own
-- control could not show: MariaDB honours `BEFORE UPDATE OF <col_list>`
-- only when one of the named columns is the *first* assignment in the
-- `UPDATE`'s own `SET` list -- order, not width, not the transaction,
-- not the row lock. `issues::update_guarded` always writes the planned
-- pair last among eight columns, so `issues_planned_range_check_update`
-- has never fired in production on this backend: the calendar range
-- check does not run, for every edit, not only in the one test that
-- noticed. The sibling trigger, `prevent_sub_issue_nesting_update`, is
-- correct today only because both of its call sites (`issues.rs:336`,
-- `:360`) set `parent_issue_id` alone -- an accident of those `SET`
-- lists, not a property of the schema; the next multi-column update
-- through that column would lose the cycle-prevention invariant with
-- no error.
--
-- **A new migration, not an edit to `0022`** -- the MariaDB set shipped
-- at `0.75.0`; shipped migrations are append-only. `DROP`s and
-- re-`CREATE`s both triggers, **`BEFORE UPDATE ON issues`, no `OF`
-- clause** -- the same unconditional shape `0021`'s seven
-- `*_updated_at` triggers already use, for the identical reason: this
-- backend's `OF` clause cannot be trusted to restrict anything. The
-- `IF` guard inside each body already expresses the condition
-- correctly and is unchanged here -- it was never the bug.
--
-- SQLSTATE codes and messages stay byte-identical to `0022`'s, so
-- `dialect::translate_trigger_error` and every test that asserts on
-- them keep their meaning. The two `_insert` triggers are untouched:
-- `BEFORE INSERT` carries no `OF` clause to begin with.

DROP TRIGGER prevent_sub_issue_nesting_update;
DROP TRIGGER issues_planned_range_check_update;

CREATE TRIGGER prevent_sub_issue_nesting_update
    BEFORE UPDATE ON issues
    FOR EACH ROW
BEGIN
    IF NEW.parent_issue_id IS NOT NULL THEN
        IF EXISTS (
            SELECT 1 FROM issues
             WHERE id = NEW.parent_issue_id
               AND parent_issue_id IS NOT NULL
        ) THEN
            SIGNAL SQLSTATE 'PE001'
                SET MESSAGE_TEXT = 'sub-issue cannot have a sub-issue (1-level only)';
        END IF;
        IF NEW.parent_issue_id = NEW.id THEN
            SIGNAL SQLSTATE 'PE003'
                SET MESSAGE_TEXT = 'an issue cannot be its own parent';
        END IF;
        IF NOT EXISTS (
            SELECT 1 FROM issues
             WHERE id = NEW.parent_issue_id
               AND project_id = NEW.project_id
        ) THEN
            SIGNAL SQLSTATE 'PE002'
                SET MESSAGE_TEXT = 'sub-issue must share project with its parent';
        END IF;
        IF EXISTS (SELECT 1 FROM issues WHERE parent_issue_id = NEW.id) THEN
            SIGNAL SQLSTATE 'PE004'
                SET MESSAGE_TEXT = 'cannot demote an issue that has its own sub-issues; promote them first';
        END IF;
    END IF;
END;

CREATE TRIGGER issues_planned_range_check_update
    BEFORE UPDATE ON issues
    FOR EACH ROW
BEGIN
    IF NEW.planned_start_at IS NOT NULL
       AND NEW.planned_end_at IS NOT NULL
       AND NEW.planned_end_at < NEW.planned_start_at THEN
        SIGNAL SQLSTATE 'PE005'
            SET MESSAGE_TEXT = 'Planned end date must be on or after planned start date.';
    END IF;
END;
