-- 0022_trigger_error_codes.sql (MariaDB port, MDB-001)
--
-- The four validation triggers `migrations/0015_…`/`0016_…` first
-- created and `migrations/0022_…` re-created with SQLite's
-- bracketed `[E_CODE]` convention. MariaDB carries the same five
-- codes **out of band**, via `SIGNAL SQLSTATE '…' SET MESSAGE_TEXT
-- = '…'` -- verified against a real server: a custom 5-character
-- SQLSTATE like `'PE001'` is accepted as-is (no reserved-registry
-- restriction the way `45000`-plus-text is sometimes used instead),
-- and the resulting client-visible error carries that exact
-- SQLSTATE (`ERROR 1644 (PE001): <message>`, confirmed directly).
-- `peisear-storage::dialect::translate_trigger_error`'s MariaDB
-- branch reads this build's `sqlx::Error::Database(..).code()`
-- directly, the same shape PostgreSQL's own branch already uses --
-- there is no message text to parse on this backend either.
--
-- **Four trigger objects, each fully inline** -- unlike
-- PostgreSQL's two shared functions (`fn_prevent_sub_issue_nesting_update`
-- serving one trigger, `fn_issues_planned_range_check` serving two),
-- MariaDB has no standalone trigger-function object at all
-- (`0021`'s own porting note). Every trigger body below is
-- therefore its own full copy of the logic -- the planned-range
-- check's identical condition appears twice rather than once, and
-- the sub-issue pair's shared PE001/PE002 checks appear in both
-- bodies, the same duplication the SQLite original already has
-- (`PG-003`'s functions are themselves the one place this
-- project consolidates it; this backend cannot).
--
-- Combined with `0021`'s seven, this schema carries eleven triggers
-- on MariaDB, the same count found on SQLite and PostgreSQL.

CREATE TRIGGER prevent_sub_issue_nesting_insert
    BEFORE INSERT ON issues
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
        IF NOT EXISTS (
            SELECT 1 FROM issues
             WHERE id = NEW.parent_issue_id
               AND project_id = NEW.project_id
        ) THEN
            SIGNAL SQLSTATE 'PE002'
                SET MESSAGE_TEXT = 'sub-issue must share project with its parent';
        END IF;
    END IF;
END;

CREATE TRIGGER prevent_sub_issue_nesting_update
    BEFORE UPDATE OF parent_issue_id ON issues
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

CREATE TRIGGER issues_planned_range_check_insert
    BEFORE INSERT ON issues
    FOR EACH ROW
BEGIN
    IF NEW.planned_start_at IS NOT NULL
       AND NEW.planned_end_at IS NOT NULL
       AND NEW.planned_end_at < NEW.planned_start_at THEN
        SIGNAL SQLSTATE 'PE005'
            SET MESSAGE_TEXT = 'Planned end date must be on or after planned start date.';
    END IF;
END;

CREATE TRIGGER issues_planned_range_check_update
    BEFORE UPDATE OF planned_start_at, planned_end_at ON issues
    FOR EACH ROW
BEGIN
    IF NEW.planned_start_at IS NOT NULL
       AND NEW.planned_end_at IS NOT NULL
       AND NEW.planned_end_at < NEW.planned_start_at THEN
        SIGNAL SQLSTATE 'PE005'
            SET MESSAGE_TEXT = 'Planned end date must be on or after planned start date.';
    END IF;
END;
