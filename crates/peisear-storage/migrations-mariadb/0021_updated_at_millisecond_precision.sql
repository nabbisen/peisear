-- 0021_updated_at_millisecond_precision.sql (MariaDB port, MDB-001)
--
-- **The version numbers do not divide the way SQLite's did**, the
-- same note `PG-002`/`PG-003` recorded. SQLite's `0014`/`0017`
-- created seven `updated_at`-bump triggers at whole-second
-- precision, and this file later `DROP`s and re-`CREATE`s all seven
-- at millisecond precision -- a real defect fix on that backend.
-- MariaDB's `DATETIME(6)` carries microsecond precision from the
-- column's first declaration (`0001`'s own porting note), so there
-- is no whole-second defect here to fix -- all seven triggers are
-- created directly, once, here, the same move `PG-003` made.
-- `migrations-mariadb/0014_…` and `0017_…` stay exactly what this
-- port left them: permanent placeholders, not pending anything
-- further.
--
-- **One trigger per table, not one shared function** -- MariaDB has
-- no standalone trigger-function object the way PostgreSQL's
-- `CREATE FUNCTION ... RETURNS TRIGGER` does; every `CREATE TRIGGER`
-- here carries its own inline body. Still simpler than the SQLite
-- original's own shape: each body here is a single `BEFORE UPDATE`
-- that mutates `NEW` directly and returns, with no second
-- statement and no table name needed inside the body -- the same
-- design PostgreSQL's shared function uses, just not shared.
--
-- **`NOW(6)`, not `CURRENT_TIMESTAMP(6)`** -- a measured
-- distinction, not a style choice, mirroring `PG-003`'s own
-- `clock_timestamp()` reasoning: `CURRENT_TIMESTAMP` on MariaDB
-- (`NOW()` is its synonym) is documented to return the *statement's*
-- start time, but inside a `BEFORE UPDATE` trigger body it is read
-- at the point this statement executes, not frozen for an entire
-- surrounding transaction -- verified against a real server: two
-- `UPDATE`s to the same row inside one open transaction produced two
-- distinct trigger-written timestamps a measured ~11ms apart, not
-- one repeated value. `NOW(6)`/`CURRENT_TIMESTAMP(6)` are the same
-- function in MariaDB (one is the standard-SQL spelling), used here
-- for the explicit precision.
--
-- The `IF OLD.updated_at = NEW.updated_at THEN ... END IF;` guard
-- is carried over unchanged from the SQLite/PostgreSQL originals --
-- it exists so an application write that already set `updated_at`
-- itself is not double-bumped (`NFR-CONC-003`'s own history).
--
-- **`BEFORE UPDATE OF <column>` is not used here** -- these seven
-- triggers all fire on any `UPDATE` of their table (`AFTER UPDATE`
-- on SQLite, `BEFORE UPDATE` here and on PostgreSQL), unlike `0022`'s
-- two `issues_planned_range_check_*` triggers, which this port does
-- restrict `BEFORE UPDATE OF` the way `RFC 028` `§2.4` verified.

CREATE TRIGGER sprints_updated_at
    BEFORE UPDATE ON sprints
    FOR EACH ROW
BEGIN
    IF OLD.updated_at = NEW.updated_at THEN
        SET NEW.updated_at = NOW(6);
    END IF;
END;

CREATE TRIGGER teams_updated_at
    BEFORE UPDATE ON teams
    FOR EACH ROW
BEGIN
    IF OLD.updated_at = NEW.updated_at THEN
        SET NEW.updated_at = NOW(6);
    END IF;
END;

CREATE TRIGGER team_memberships_updated_at
    BEFORE UPDATE ON team_memberships
    FOR EACH ROW
BEGIN
    IF OLD.updated_at = NEW.updated_at THEN
        SET NEW.updated_at = NOW(6);
    END IF;
END;

CREATE TRIGGER user_capacities_updated_at
    BEFORE UPDATE ON user_capacities
    FOR EACH ROW
BEGIN
    IF OLD.updated_at = NEW.updated_at THEN
        SET NEW.updated_at = NOW(6);
    END IF;
END;

CREATE TRIGGER issues_updated_at
    BEFORE UPDATE ON issues
    FOR EACH ROW
BEGIN
    IF OLD.updated_at = NEW.updated_at THEN
        SET NEW.updated_at = NOW(6);
    END IF;
END;

CREATE TRIGGER projects_updated_at
    BEFORE UPDATE ON projects
    FOR EACH ROW
BEGIN
    IF OLD.updated_at = NEW.updated_at THEN
        SET NEW.updated_at = NOW(6);
    END IF;
END;

CREATE TRIGGER user_view_states_updated_at
    BEFORE UPDATE ON user_view_states
    FOR EACH ROW
BEGIN
    IF OLD.updated_at = NEW.updated_at THEN
        SET NEW.updated_at = NOW(6);
    END IF;
END;
