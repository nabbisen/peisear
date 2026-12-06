//! Sprint storage (0.15.0).
//!
//! ## API surface
//!
//! Reads:
//! - [`find_by_id`] — single sprint
//! - [`list_for_team`] — all sprints in a team, ordered by
//!   start date (newest first)
//! - [`active_for_team`] — the (zero or one) currently active
//!   sprint
//! - [`issues_in_sprint`] — issues linked to one sprint
//! - [`summary`] — current point/count totals (committed,
//!   completed, carried-over). Computed live; no caching.
//! - [`burndown`] — a series of per-day cumulative data points
//!   for the burndown chart
//! - [`recent_completed_for_team`] — for the velocity chart
//! - [`distinct_contributors`] — `QA-017`, `NFR-PRIV-007`: distinct
//!   people who completed at least one issue across a set of sprints,
//!   gating the burndown's trajectory and the velocity chart's median
//!   line
//!
//! Writes:
//! - [`insert`] / [`update`] / [`delete`]
//! - [`start`] / [`complete`] — lifecycle transitions
//! - [`add_issue`] / [`remove_issue`] — issue ↔ sprint membership;
//!   moving an issue to a different sprint is [`add_issue`]'s own
//!   upsert behaviour, not a separate function
//!
//! ## What's *not* here
//!
//! No completion-percentage helper, no estimated-finish
//! prediction, no "ahead of schedule / behind" classifier.
//! These would be evaluative; the team forms its own view of
//! the data.

use chrono::{DateTime, NaiveDate, Utc};
use peisear_core::sprints::{BurndownPoint, Sprint, SprintStatus, SprintSummary};
use peisear_core::{Issue, IssueStatus, Priority};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{Guarded, Pool, StorageError, StorageResult, stamp_matches, zero_rows_outcome};

/// Raw `sprints` row as returned by sqlx. Kept private — the
/// public API returns [`peisear_core::sprints::Sprint`], which
/// carries a parsed `SprintStatus` rather than the raw column
/// string.
#[derive(FromRow)]
struct SprintRow {
    id: String,
    team_id: String,
    name: String,
    goal: Option<String>,
    starts_on: NaiveDate,
    ends_on: NaiveDate,
    status: String,
    started_at: Option<DateTime<Utc>>,
    completed_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<SprintRow> for Sprint {
    fn from(r: SprintRow) -> Self {
        Sprint {
            id: r.id,
            team_id: r.team_id,
            name: r.name,
            goal: r.goal,
            starts_on: r.starts_on,
            ends_on: r.ends_on,
            status: SprintStatus::from_storage_str(&r.status),
            started_at: r.started_at,
            completed_at: r.completed_at,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

pub async fn find_by_id<'e, E>(executor: E, id: &str) -> StorageResult<Option<Sprint>>
where
    E: sqlx::Executor<'e, Database = crate::dialect::Database>,
{
    let row = sqlx::query_as::<_, SprintRow>(&crate::dialect::sql(
        r#"
        SELECT id, team_id, name, goal, starts_on, ends_on,
               status, started_at, completed_at, created_at, updated_at
        FROM sprints
        WHERE id = ?
        "#,
    ))
    .bind(id)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(Sprint::from))
}

pub async fn list_for_team(pool: &Pool, team_id: &str) -> StorageResult<Vec<Sprint>> {
    let rows = sqlx::query_as::<_, SprintRow>(&crate::dialect::sql(
        r#"
        SELECT id, team_id, name, goal, starts_on, ends_on,
               status, started_at, completed_at, created_at, updated_at
        FROM sprints
        WHERE team_id = ?
        ORDER BY starts_on DESC, created_at DESC, rowid DESC
        "#,
    ))
    .bind(team_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Sprint::from).collect())
}

/// The (zero or one) currently active sprint. The application
/// allows at most one `active` sprint per team — enforced at the
/// `start` call site, not the schema level.
pub async fn active_for_team<'e, E>(executor: E, team_id: &str) -> StorageResult<Option<Sprint>>
where
    E: sqlx::Executor<'e, Database = crate::dialect::Database>,
{
    let row = sqlx::query_as::<_, SprintRow>(&crate::dialect::sql(
        r#"
        SELECT id, team_id, name, goal, starts_on, ends_on,
               status, started_at, completed_at, created_at, updated_at
        FROM sprints
        WHERE team_id = ? AND status = 'active'
        ORDER BY started_at DESC, rowid DESC
        LIMIT 1
        "#,
    ))
    .bind(team_id)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(Sprint::from))
}

pub async fn insert(
    pool: &Pool,
    team_id: &str,
    name: &str,
    goal: Option<&str>,
    starts_on: NaiveDate,
    ends_on: NaiveDate,
) -> StorageResult<String> {
    if starts_on > ends_on {
        return Err(StorageError::Validation(
            peisear_i18n::MessageKey::SprintEndDateMustBeOnOrAfterStartMessage,
        ));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(&crate::dialect::sql(
        r#"
        INSERT INTO sprints (id, team_id, name, goal, starts_on, ends_on)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    ))
    .bind(&id)
    .bind(team_id)
    .bind(name)
    .bind(goal)
    .bind(starts_on)
    .bind(ends_on)
    .execute(pool)
    .await?;
    Ok(id)
}

pub async fn update(
    pool: &Pool,
    id: &str,
    name: &str,
    goal: Option<&str>,
    starts_on: NaiveDate,
    ends_on: NaiveDate,
) -> StorageResult<()> {
    update_guarded(pool, id, name, goal, starts_on, ends_on, None)
        .await
        .map(Guarded::unguarded)
}

/// [`update`], applied only if the sprint still carries `expected` as its
/// `updated_at` (`RACE-002`) -- a predicate on the one `UPDATE` (see
/// `projects::update_guarded` for why the `julianday` form).
pub async fn update_guarded(
    pool: &Pool,
    id: &str,
    name: &str,
    goal: Option<&str>,
    starts_on: NaiveDate,
    ends_on: NaiveDate,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    if starts_on > ends_on {
        return Err(StorageError::Validation(
            peisear_i18n::MessageKey::SprintEndDateMustBeOnOrAfterStartMessage,
        ));
    }
    // `PG-004` §3: `dialect::stale_guard` carries the one backend
    // difference (SQLite's `julianday` normalisation vs PostgreSQL's
    // plain equality); the rest of the query is identical, so it is
    // spliced into one `format!` rather than duplicated whole.
    let query = format!(
        r#"
        UPDATE sprints
        SET name = ?, goal = ?, starts_on = ?, ends_on = ?
        WHERE id = ?
          AND {}
        "#,
        crate::dialect::stale_guard(6)
    );
    let sql = crate::dialect::sql(&query);
    let res = sqlx::query(&sql)
        .bind(name)
        .bind(goal)
        .bind(starts_on)
        .bind(ends_on)
        .bind(id)
        .bind(expected)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return zero_rows_outcome(pool, "sprints", id, None).await;
    }
    Ok(Guarded::Written(()))
}

pub async fn delete(pool: &Pool, id: &str) -> StorageResult<()> {
    delete_guarded(pool, id, None).await.map(Guarded::unguarded)
}

/// [`delete`], applied only if the sprint still carries `expected` as its
/// `updated_at` (`RACE-002`). This is also what closes the
/// delete-versus-`start` race `RACE-001` found: `start` moves the stamp,
/// so a delete that read the sprint as planned and lands after a start
/// finds the stamp changed and is refused, rather than deleting a running
/// sprint.
pub async fn delete_guarded(
    pool: &Pool,
    id: &str,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    let query = format!(
        r#"
        DELETE FROM sprints
        WHERE id = ?
          AND {}
        "#,
        crate::dialect::stale_guard(2)
    );
    let sql = crate::dialect::sql(&query);
    let res = sqlx::query(&sql)
        .bind(id)
        .bind(expected)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return zero_rows_outcome(pool, "sprints", id, None).await;
    }
    Ok(Guarded::Written(()))
}

/// Transition `planned` → `active`. Refuses if another sprint
/// in the same team is already active (prevents two-active-
/// sprint ambiguity).
///
/// **The check and the write are one transaction (`RACE-001`).** This
/// used to read on the pool and write on the pool, so two concurrent
/// starts on different sprints of one team both saw no active sprint
/// and both started, leaving two -- a state this function's own rule
/// says cannot exist, and one [`active_for_team`]'s deterministic pick
/// would then have hidden. On SQLite it opens `BEGIN IMMEDIATE` (the
/// reasoning for `IMMEDIATE` over a deferred `BEGIN` is in
/// `user_capacities`'s module docs); on PostgreSQL it locks every
/// sprint row in this team before reading any of them (`CON-005`
/// Group B -- "no other sprint in this team is active" is a predicate
/// over sibling rows that already exist, so locking the whole scoped
/// set is sufficient, unlike `user_capacities`'s own range check).
/// Either way the second start waits, sees the first, and is refused.
/// Starts in different teams contend only for the database's one
/// write lock (SQLite) or disjoint row sets (PostgreSQL), briefly.
pub async fn start(pool: &Pool, sprint_id: &str) -> StorageResult<()> {
    start_guarded(pool, sprint_id, None)
        .await
        .map(Guarded::unguarded)
}

/// [`start`], applied only if the sprint still carries `expected` as its
/// `updated_at` (`RACE-002`). The stamp comes from the locked read,
/// inside the same guarded transaction, as the state checks below, and
/// is answered first -- the order the handler's own comparison had.
pub async fn start_guarded(
    pool: &Pool,
    sprint_id: &str,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    // `MDB-007`: the whole attempt retries, not just the lock -- see
    // `dialect::STALE_LOCK_RETRY_LIMIT`'s own doc comment for why a
    // full retry covers every statement this function runs, rather
    // than a separate patch at each one that can conflict.
    for attempt in 0..crate::dialect::STALE_LOCK_RETRY_LIMIT {
        let attempts_left = crate::dialect::STALE_LOCK_RETRY_LIMIT - attempt - 1;
        let mut tx = crate::dialect::begin_guarded(pool).await?;
        // `CON-005` Group B: `team_id` is immutable once a sprint exists,
        // so this first read needs no lock -- only the second, below,
        // needs to be trusted for `status`/`updated_at`.
        let team_id = find_by_id(&mut *tx, sprint_id)
            .await?
            .ok_or(StorageError::NotFound)?
            .team_id;
        if let Err(e) =
            crate::dialect::lock_scope(&mut tx, "sprints", "team_id", &team_id, "id").await
        {
            if crate::dialect::should_retry_stale_lock(&e, attempts_left) {
                continue;
            }
            return Err(e);
        }
        let sprint = find_by_id(&mut *tx, sprint_id)
            .await?
            .ok_or(StorageError::NotFound)?;
        if !stamp_matches(expected, sprint.updated_at) {
            return Ok(Guarded::Stale {
                current_updated_at: sprint.updated_at,
            });
        }
        match sprint.status {
            SprintStatus::Planned => {}
            SprintStatus::Active => {
                return Err(StorageError::Validation(
                    peisear_i18n::MessageKey::SprintAlreadyActiveMessage,
                ));
            }
            SprintStatus::Completed => {
                return Err(StorageError::Validation(
                    peisear_i18n::MessageKey::SprintCannotRestartCompletedMessage,
                ));
            }
        }
        if let Some(other) = active_for_team(&mut *tx, &sprint.team_id).await? {
            return Err(StorageError::Conflict(
                peisear_i18n::MessageKey::OtherSprintActiveInTeamMessage {
                    sprint_name: other.name,
                },
            ));
        }
        let write = sqlx::query(&crate::dialect::sql(
            r#"
            UPDATE sprints
            SET status = 'active', started_at = CURRENT_TIMESTAMP
            WHERE id = ?
            "#,
        ))
        .bind(sprint_id)
        .execute(&mut *tx)
        .await;
        if let Err(e) = write {
            let e: StorageError = e.into();
            if crate::dialect::should_retry_stale_lock(&e, attempts_left) {
                continue;
            }
            return Err(e);
        }
        tx.commit().await?;
        return Ok(Guarded::Written(()));
    }
    unreachable!("the loop above always returns before attempts run out")
}

/// Transition `active` → `completed`. Sprint can only be
/// completed if currently active.
pub async fn complete(pool: &Pool, sprint_id: &str) -> StorageResult<()> {
    complete_guarded(pool, sprint_id, None)
        .await
        .map(Guarded::unguarded)
}

/// [`complete`], applied only if the sprint still carries `expected` as
/// its `updated_at` (`RACE-002`). Like [`start_guarded`] it reads and
/// writes under one guarded transaction; that also makes two
/// simultaneous completes a single one (the second sees `Completed`),
/// where before both passed and both wrote `completed_at`.
///
/// **Not a Group A site, on PostgreSQL** (`CON-005` round 1 review
/// §4: round 1 proposed Group A's row lock for this function, and
/// that was wrong). `capture_record`'s own three aggregate reads
/// (`live_totals`, `burndown_live`, `live_contributor_basis`) are
/// three separate statements over `sprint_issues JOIN issues`, so a
/// lock on this sprint's own row alone does not stop
/// `issues::update_status_guarded` — which touches `issues` only,
/// never `sprints` — from committing *between* them, mixing a
/// `completed_count` counted before that change with a
/// `contributor_count` counted after, and `contributor_count` is
/// `NFR-PRIV-007`'s suppression basis. So this locks **both** the
/// sprint row and the issue set `capture_record` is about to
/// aggregate over, in that order, before any of those three reads.
pub async fn complete_guarded(
    pool: &Pool,
    sprint_id: &str,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    let mut tx = crate::dialect::begin_guarded(pool).await?;
    let sprint = find_by_id_for_update(&mut tx, sprint_id)
        .await?
        .ok_or(StorageError::NotFound)?;
    if !stamp_matches(expected, sprint.updated_at) {
        return Ok(Guarded::Stale {
            current_updated_at: sprint.updated_at,
        });
    }
    match sprint.status {
        SprintStatus::Active => {}
        SprintStatus::Planned => {
            return Err(StorageError::Validation(
                peisear_i18n::MessageKey::SprintNotStartedYetMessage,
            ));
        }
        SprintStatus::Completed => {
            return Err(StorageError::Validation(
                peisear_i18n::MessageKey::SprintAlreadyCompletedMessage,
            ));
        }
    }
    sqlx::query(&crate::dialect::sql(
        r#"
        UPDATE sprints
        SET status = 'completed', completed_at = CURRENT_TIMESTAMP
        WHERE id = ?
        "#,
    ))
    .bind(sprint_id)
    .execute(&mut *tx)
    .await?;
    // `CON-005` Group D: lock the issue set before any of
    // `capture_record`'s own three aggregate reads, in a deterministic
    // order (round 1 review §4's own requirement for any mechanism
    // that locks a set rather than a single row).
    lock_issue_set_for_sprint(&mut tx, sprint_id).await?;
    // Capture what the sprint reports, in this same transaction (`DEC-054`).
    // Inside it are: the status `UPDATE` above, the reads of current
    // membership and issue state that `live_totals` and `burndown_live` make,
    // and the inserts of the record and the series. Outside it is nothing --
    // a crash or a competing writer cannot leave a `completed` sprint without
    // its record, nor a record for a sprint that did not complete.
    capture_record(&mut tx, sprint_id).await?;
    tx.commit().await?;
    Ok(Guarded::Written(()))
}

/// Same as [`find_by_id`], but locks the row first on PostgreSQL
/// (`CON-005` Group D). [`complete_guarded`] holds this lock across
/// several more statements than a plain read needs, so it cannot
/// share [`find_by_id`] itself with every other, unlocked caller the
/// way the rest of this module does.
async fn find_by_id_for_update(
    tx: &mut crate::dialect::Tx<'_>,
    id: &str,
) -> StorageResult<Option<Sprint>> {
    let query = format!(
        r#"
        SELECT id, team_id, name, goal, starts_on, ends_on,
               status, started_at, completed_at, created_at, updated_at
        FROM sprints
        WHERE id = ?
        {}
        "#,
        crate::dialect::for_update()
    );
    let row = sqlx::query_as::<_, SprintRow>(&crate::dialect::sql(&query))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    Ok(row.map(Sprint::from))
}

/// `CON-005` Group D: lock every issue row `capture_record` is about
/// to aggregate over, before it reads any of them — a no-op on
/// SQLite, where `BEGIN IMMEDIATE` already holds the whole-database
/// write lock. Locks `issues`, not `sprint_issues`: membership cannot
/// change here regardless, since [`add_issue_if_status`] and
/// [`remove_issue_if_status`] both lock this same sprint row first
/// (`CON-005` Group A) and [`complete_guarded`] is already holding
/// it; what this additionally excludes is a concurrent guarded
/// *issue* write (`issues::update_status_guarded` and siblings, which
/// never touch `sprints` at all) landing between two of
/// `capture_record`'s own three aggregate statements.
#[cfg(feature = "sqlite")]
pub(crate) async fn lock_issue_set_for_sprint(
    _tx: &mut crate::dialect::Tx<'_>,
    _sprint_id: &str,
) -> StorageResult<()> {
    Ok(())
}

/// PostgreSQL's own body of [`lock_issue_set_for_sprint`] (above).
/// Locked in `id` order — the deterministic order round 1's own
/// review required of any mechanism that locks a set. `pub(crate)`,
/// not private: `CON-005`'s own concurrency tests call it directly to
/// simulate the window `complete_guarded` holds it, rather than
/// duplicating this query's text.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub(crate) async fn lock_issue_set_for_sprint(
    tx: &mut crate::dialect::Tx<'_>,
    sprint_id: &str,
) -> StorageResult<()> {
    sqlx::query(
        "SELECT i.id FROM sprint_issues si JOIN issues i ON i.id = si.issue_id \
         WHERE si.sprint_id = $1 ORDER BY i.id FOR UPDATE OF i",
    )
    .bind(sprint_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(())
}

/// MariaDB's own body of [`lock_issue_set_for_sprint`] (above).
/// **No `FOR UPDATE OF i`** -- `OF <table>`, restricting the lock to
/// one named table of a multi-table `SELECT`, is PostgreSQL-only
/// syntax, confirmed directly (`ERROR 1064` on a real server). A
/// plain `FOR UPDATE` locks every row this join reads, `sprint_
/// issues` rows included, not only `issues` rows -- strictly more
/// pessimistic than PostgreSQL's own targeted form, not less safe:
/// this function's own doc comment above already notes that
/// `sprint_issues` membership cannot change here regardless, so the
/// extra lock changes nothing about which concurrent writes this
/// mechanism needs to exclude, only which rows carry a lock nothing
/// else was going to take out on them anyway.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub(crate) async fn lock_issue_set_for_sprint(
    tx: &mut crate::dialect::Tx<'_>,
    sprint_id: &str,
) -> StorageResult<()> {
    sqlx::query(
        "SELECT i.id FROM sprint_issues si JOIN issues i ON i.id = si.issue_id \
         WHERE si.sprint_id = ? ORDER BY i.id FOR UPDATE",
    )
    .bind(sprint_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(())
}

/// Write the record of a sprint that has just been set `completed`, on the
/// transaction that set it. `completed_at` is already written there, which
/// the burndown's end date reads.
pub(crate) async fn capture_record(
    tx: &mut crate::dialect::Tx<'_>,
    sprint_id: &str,
) -> StorageResult<()> {
    let sprint = find_by_id(&mut **tx, sprint_id)
        .await?
        .ok_or(StorageError::NotFound)?;
    let (committed_points, completed_points, committed_count, completed_count) =
        live_totals(tx, sprint_id).await?;
    let points = burndown_live(tx, &sprint).await?;
    let (contributor_count, unassigned) = live_contributor_basis(tx, sprint_id).await?;

    // A stale record cannot be here (`reopen` deletes it), but replacing is
    // the right answer if one were: the record is what the sprint reports *now*.
    sqlx::query(&crate::dialect::sql(
        "DELETE FROM sprint_burndown_points WHERE sprint_id = ?",
    ))
    .bind(sprint_id)
    .execute(&mut **tx)
    .await?;
    // `PG-004` §3: `INSERT OR REPLACE` has no PostgreSQL equivalent,
    // and the two are not interchangeable -- `OR REPLACE` deletes the
    // conflicting row and re-inserts, so a column this `INSERT`
    // doesn't list (`captured_at`) reverts to its `DEFAULT
    // CURRENT_TIMESTAMP` on every capture, which is the semantics
    // this function's own comment above already names: "the record is
    // what the sprint reports *now*". `ON CONFLICT ... DO UPDATE`
    // updates in place instead, so it must name that reset explicitly
    // or `captured_at` would freeze at the first capture and never
    // move again -- `dialect::postgres_tests::recapturing_a_sprint_record_still_bumps_captured_at`
    // proves the SET list's own `captured_at = CURRENT_TIMESTAMP`
    // keeps that semantics, not just the row values.
    #[cfg(feature = "sqlite")]
    const QUERY: &str = r#"
        INSERT OR REPLACE INTO sprint_records
            (sprint_id, committed_points, completed_points, committed_count, completed_count,
             contributor_count, had_unassigned_contributor)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#;
    #[cfg(all(feature = "postgres", not(feature = "sqlite")))]
    const QUERY: &str = r#"
        INSERT INTO sprint_records
            (sprint_id, committed_points, completed_points, committed_count, completed_count,
             contributor_count, had_unassigned_contributor)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (sprint_id) DO UPDATE SET
            committed_points = excluded.committed_points,
            completed_points = excluded.completed_points,
            committed_count = excluded.committed_count,
            completed_count = excluded.completed_count,
            contributor_count = excluded.contributor_count,
            had_unassigned_contributor = excluded.had_unassigned_contributor,
            captured_at = CURRENT_TIMESTAMP
        "#;
    // MariaDB's own body (`MDB-001`): `ON DUPLICATE KEY UPDATE`,
    // the same `INSERT OR REPLACE` substitute `RFC 028` §2.5 already
    // measured for this schema's other upsert sites, with the
    // identical reasoning as PostgreSQL's own `ON CONFLICT` body
    // above for resetting `captured_at` explicitly (`VALUES(...)`,
    // MariaDB's own reference to the row that *would* have been
    // inserted, is this backend's `excluded.*`) -- confirmed directly
    // against a real server that the explicit `captured_at = NOW(6)`
    // is honoured on the update path, not only the insert path.
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    const QUERY: &str = r#"
        INSERT INTO sprint_records
            (sprint_id, committed_points, completed_points, committed_count, completed_count,
             contributor_count, had_unassigned_contributor)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        ON DUPLICATE KEY UPDATE
            committed_points = VALUES(committed_points),
            completed_points = VALUES(completed_points),
            committed_count = VALUES(committed_count),
            completed_count = VALUES(completed_count),
            contributor_count = VALUES(contributor_count),
            had_unassigned_contributor = VALUES(had_unassigned_contributor),
            captured_at = NOW(6)
        "#;
    sqlx::query(&crate::dialect::sql(QUERY))
        .bind(sprint_id)
        .bind(committed_points)
        .bind(completed_points)
        .bind(committed_count)
        .bind(completed_count)
        .bind(contributor_count)
        .bind(i64::from(unassigned > 0))
        .execute(&mut **tx)
        .await?;
    for p in points {
        sqlx::query(&crate::dialect::sql(
            r#"
            INSERT INTO sprint_burndown_points
                (sprint_id, day, cumulative_committed, cumulative_completed)
            VALUES (?, ?, ?, ?)
            "#,
        ))
        .bind(sprint_id)
        .bind(p.day)
        .bind(p.cumulative_committed)
        .bind(p.cumulative_completed)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

/// Return a `completed` sprint to `active` (`DEC-053`; `SPRINT-004`): **un-capture
/// and resume**. The record captured at completion is deleted, so the sprint is
/// live again -- its figures and burndown follow its membership -- and
/// completing it again captures afresh.
pub async fn reopen(pool: &Pool, sprint_id: &str) -> StorageResult<()> {
    reopen_guarded(pool, sprint_id, None)
        .await
        .map(Guarded::unguarded)
}

/// [`reopen`], applied only if the sprint still carries `expected` as its
/// `updated_at` (`RACE-002`). One guarded transaction holds: the
/// stamp and status reads, the check that the team has no other active sprint
/// (`FR-SPR-002` binds reopen exactly as it binds [`start`] -- and non-atomically
/// this is the defect that left six active sprints, `RACE-001`), the status
/// write, and the two deletes. A sprint that is not `completed` is refused with
/// `SprintNotCompletedMessage`; another active sprint with
/// `OtherSprintActiveInTeamMessage`, the words `start` uses. Same
/// `CON-005` Group B mechanism as [`start_guarded`].
pub async fn reopen_guarded(
    pool: &Pool,
    sprint_id: &str,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    // `MDB-007`: see `start_guarded`'s own comment -- the whole
    // attempt retries, not just the lock.
    for attempt in 0..crate::dialect::STALE_LOCK_RETRY_LIMIT {
        let attempts_left = crate::dialect::STALE_LOCK_RETRY_LIMIT - attempt - 1;
        let mut tx = crate::dialect::begin_guarded(pool).await?;
        let team_id = find_by_id(&mut *tx, sprint_id)
            .await?
            .ok_or(StorageError::NotFound)?
            .team_id;
        if let Err(e) =
            crate::dialect::lock_scope(&mut tx, "sprints", "team_id", &team_id, "id").await
        {
            if crate::dialect::should_retry_stale_lock(&e, attempts_left) {
                continue;
            }
            return Err(e);
        }
        let sprint = find_by_id(&mut *tx, sprint_id)
            .await?
            .ok_or(StorageError::NotFound)?;
        if !stamp_matches(expected, sprint.updated_at) {
            return Ok(Guarded::Stale {
                current_updated_at: sprint.updated_at,
            });
        }
        if !matches!(sprint.status, SprintStatus::Completed) {
            return Err(StorageError::Validation(
                peisear_i18n::MessageKey::SprintNotCompletedMessage,
            ));
        }
        if let Some(other) = active_for_team(&mut *tx, &sprint.team_id).await? {
            return Err(StorageError::Conflict(
                peisear_i18n::MessageKey::OtherSprintActiveInTeamMessage {
                    sprint_name: other.name,
                },
            ));
        }
        let write = sqlx::query(&crate::dialect::sql(
            r#"
            UPDATE sprints
            SET status = 'active', completed_at = NULL
            WHERE id = ?
            "#,
        ))
        .bind(sprint_id)
        .execute(&mut *tx)
        .await;
        if let Err(e) = write {
            let e: StorageError = e.into();
            if crate::dialect::should_retry_stale_lock(&e, attempts_left) {
                continue;
            }
            return Err(e);
        }
        sqlx::query(&crate::dialect::sql(
            "DELETE FROM sprint_burndown_points WHERE sprint_id = ?",
        ))
        .bind(sprint_id)
        .execute(&mut *tx)
        .await?;
        sqlx::query(&crate::dialect::sql(
            "DELETE FROM sprint_records WHERE sprint_id = ?",
        ))
        .bind(sprint_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Guarded::Written(()));
    }
    unreachable!("the loop above always returns before attempts run out")
}

/// [`add_issue`], but only if the sprint's status is one of `allowed` **at
/// the moment of the write** (`RACE-003`). The caller passes the refusal it
/// owes, so each route keeps its own message.
///
/// The routes that add an issue read the sprint's status first and refuse
/// on it; that read is on the pool, so a `start` or `complete` landing
/// between it and the `INSERT` left an issue in a sprint the request would
/// have refused. Neither route carries an optimistic lock (a deliberate
/// choice, not this function's to change), so there is no stamp to move.
/// The status read and the insert now share one guarded transaction --
/// see `user_capacities`'s module docs for why -- and [`start_guarded`]
/// / [`complete_guarded`] take the same sprint-row lock, so they
/// serialise (`CON-005` Group A). A vanished sprint is `NotFound`; a
/// status outside `allowed` is [`StorageError::Conflict`] carrying
/// `refusal`.
pub async fn add_issue_if_status(
    pool: &Pool,
    sprint_id: &str,
    issue_id: &str,
    allowed: &[SprintStatus],
    refusal: peisear_i18n::MessageKey,
) -> StorageResult<()> {
    let mut tx = crate::dialect::begin_guarded(pool).await?;
    // `CON-005` Group A: only `status` is needed, and locking this one
    // row is what serialises against `start_guarded`/`complete_guarded`
    // (both of which also lock this sprint's own row), so this reads
    // directly rather than through `find_by_id`.
    let query = format!(
        "SELECT status FROM sprints WHERE id = ? {}",
        crate::dialect::for_update()
    );
    let status: Option<String> = sqlx::query_scalar(&crate::dialect::sql(&query))
        .bind(sprint_id)
        .fetch_optional(&mut *tx)
        .await?;
    let status = status.ok_or(StorageError::NotFound)?;
    if !allowed.contains(&SprintStatus::from_storage_str(&status)) {
        return Err(StorageError::Conflict(refusal));
    }
    // Three-way `cfg`, the same pattern as `sprint_records`'s own upsert
    // above (`MDB-005` Finding A): `ON CONFLICT` has no MariaDB
    // equivalent, so `issue_id`'s primary key takes `ON DUPLICATE KEY
    // UPDATE`, MariaDB's own reference to the row that would have been
    // inserted (`VALUES(...)`) standing in for `excluded.*`.
    #[cfg(feature = "sqlite")]
    const QUERY: &str = r#"
        INSERT INTO sprint_issues (issue_id, sprint_id)
        VALUES (?, ?)
        ON CONFLICT(issue_id) DO UPDATE SET
            sprint_id = excluded.sprint_id,
            assigned_at = CURRENT_TIMESTAMP
        "#;
    #[cfg(all(feature = "postgres", not(feature = "sqlite")))]
    const QUERY: &str = r#"
        INSERT INTO sprint_issues (issue_id, sprint_id)
        VALUES ($1, $2)
        ON CONFLICT(issue_id) DO UPDATE SET
            sprint_id = excluded.sprint_id,
            assigned_at = CURRENT_TIMESTAMP
        "#;
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    const QUERY: &str = r#"
        INSERT INTO sprint_issues (issue_id, sprint_id)
        VALUES (?, ?)
        ON DUPLICATE KEY UPDATE
            sprint_id = VALUES(sprint_id),
            assigned_at = NOW(6)
        "#;
    sqlx::query(&crate::dialect::sql(QUERY))
        .bind(issue_id)
        .bind(sprint_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Add an issue to a sprint. If the issue is already in
/// another sprint, it gets moved (single-sprint-per-issue
/// invariant). Returns Ok regardless of whether this was a
/// fresh add or a move.
pub async fn add_issue(pool: &Pool, sprint_id: &str, issue_id: &str) -> StorageResult<()> {
    // Three-way `cfg`, the same pattern as [`add_issue_if_status`] above.
    #[cfg(feature = "sqlite")]
    const QUERY: &str = r#"
        INSERT INTO sprint_issues (issue_id, sprint_id)
        VALUES (?, ?)
        ON CONFLICT(issue_id) DO UPDATE SET
            sprint_id = excluded.sprint_id,
            assigned_at = CURRENT_TIMESTAMP
        "#;
    #[cfg(all(feature = "postgres", not(feature = "sqlite")))]
    const QUERY: &str = r#"
        INSERT INTO sprint_issues (issue_id, sprint_id)
        VALUES ($1, $2)
        ON CONFLICT(issue_id) DO UPDATE SET
            sprint_id = excluded.sprint_id,
            assigned_at = CURRENT_TIMESTAMP
        "#;
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    const QUERY: &str = r#"
        INSERT INTO sprint_issues (issue_id, sprint_id)
        VALUES (?, ?)
        ON DUPLICATE KEY UPDATE
            sprint_id = VALUES(sprint_id),
            assigned_at = NOW(6)
        "#;
    sqlx::query(&crate::dialect::sql(QUERY))
        .bind(issue_id)
        .bind(sprint_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// [`remove_issue`], but only if the sprint the issue is currently in has a
/// status in `allowed` **at the moment of the delete** (`SPRINT-001` §2,
/// `RACE-003`'s twin of [`add_issue_if_status`]). The caller passes the
/// refusal it owes, so each route keeps its own message.
///
/// `plan_remove` reads the sprint's status and refuses on it; that read is
/// on the pool, so a `start` landing between it and the delete removed an
/// issue from a sprint that was no longer plannable. The status read and the
/// delete share one guarded transaction (see `user_capacities`'s
/// module docs for why); [`start_guarded`] and
/// [`complete_guarded`] take the same sprint-row lock (`CON-005` Group A).
///
/// An issue that is in no sprint is still not an error -- nothing to
/// remove, as [`remove_issue`] always was.
pub async fn remove_issue_if_status(
    pool: &Pool,
    issue_id: &str,
    allowed: &[SprintStatus],
    refusal: peisear_i18n::MessageKey,
) -> StorageResult<()> {
    let mut tx = crate::dialect::begin_guarded(pool).await?;
    let query = format!(
        r#"
        SELECT s.status
        FROM sprint_issues si
        JOIN sprints s ON s.id = si.sprint_id
        WHERE si.issue_id = ?
        {}
        "#,
        crate::dialect::for_update()
    );
    let status: Option<String> = sqlx::query_scalar(&crate::dialect::sql(&query))
        .bind(issue_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(status) = status else {
        return Ok(());
    };
    if !allowed.contains(&SprintStatus::from_storage_str(&status)) {
        return Err(StorageError::Conflict(refusal));
    }
    sqlx::query(&crate::dialect::sql(
        r#"DELETE FROM sprint_issues WHERE issue_id = ?"#,
    ))
    .bind(issue_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Remove an issue from its sprint. Idempotent — removing an
/// issue that wasn't in a sprint is not an error (matches the
/// natural "make sure it isn't" mental model).
///
/// **Unconditional: it removes the membership wherever it is.** That is
/// deliberate on a completed sprint too (`DEC-054`): the record of a
/// completed sprint is captured at completion, so its membership may change
/// (carry-over moves issues out of it). `plan_remove` uses
/// [`remove_issue_if_status`] because a plan is only editable while planned.
pub async fn remove_issue(pool: &Pool, issue_id: &str) -> StorageResult<()> {
    sqlx::query(&crate::dialect::sql(
        r#"DELETE FROM sprint_issues WHERE issue_id = ?"#,
    ))
    .bind(issue_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Find the sprint an issue is in, or `None` if the issue is
/// not in any sprint.
///
/// Phase C PR1 (peisear-feature-spec-v2.1 §8.5): for sub-
/// issues, this returns the **parent's** sprint. Sub-issues
/// follow the parent's sprint membership and don't get their
/// own row in `sprint_issues` — the planning surface only
/// schedules top-level issues, and a sub-issue's effort is
/// considered scheduled when its parent is.
///
/// Implementation: the SQL coalesces. If the issue itself has
/// a `sprint_issues` row, return it; otherwise look up the
/// parent's row. The single query keeps the round-trip count
/// at one whether the issue is top-level or sub.
pub async fn sprint_for_issue(pool: &Pool, issue_id: &str) -> StorageResult<Option<String>> {
    let row: Option<(String,)> = sqlx::query_as(&crate::dialect::sql(
        r#"
        SELECT sprint_id FROM sprint_issues
        WHERE issue_id = ?
           OR issue_id = (
               SELECT parent_issue_id FROM issues
               WHERE id = ? AND parent_issue_id IS NOT NULL
           )
        LIMIT 1
        "#,
    ))
    .bind(issue_id)
    .bind(issue_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(s,)| s))
}

/// Issues currently linked to a sprint, with their effort and
/// status. Used by the sprint detail page and the sprint plan's
/// sprint column.
///
/// **Returned in display order (`ORD-003`): Open, In progress, Done,
/// and in assignment order within each status.**
///
/// Phase C PR1: only **top-level** issues are listed here.
/// Sub-issues follow the parent's sprint membership; rendering
/// them as separate rows would double-count them in
/// "committed work" displays. The sub-issues belonging to a
/// listed parent are visible on the parent's detail page.
pub async fn issues_in_sprint(
    pool: &Pool,
    sprint_id: &str,
) -> StorageResult<Vec<(String, String, String, Option<i64>, String)>> {
    // Returns (issue_id, project_id, title, effort, status).
    let mut rows: Vec<(String, String, String, Option<i64>, String)> =
        sqlx::query_as(&crate::dialect::sql(
            r#"
        SELECT i.id, i.project_id, i.title, i.effort, i.status
        FROM sprint_issues si
        JOIN issues i ON i.id = si.issue_id
        WHERE si.sprint_id = ?
          AND i.parent_issue_id IS NULL
        -- Status is deliberately absent from this ORDER BY: it is a TEXT
        -- column, so `status ASC` sorts alphabetically (done, in_progress,
        -- open -- Done first). Lifecycle order is applied in Rust below with
        -- `IssueStatus::lifecycle_rank`. Do not put it back here.
        ORDER BY si.assigned_at ASC, si.rowid ASC
        "#,
        ))
        .bind(sprint_id)
        .fetch_all(pool)
        .await?;
    // Grouped Open, In progress, Done. `sort_by_key` is stable, and that
    // is load-bearing: it keeps the query's `assigned_at` order inside each
    // status. A status string that does not parse cannot occur (the column
    // is CHECK-constrained), but sorts last rather than panicking.
    rows.sort_by_key(|(.., status)| {
        peisear_core::IssueStatus::parse(status).map_or(u8::MAX, |s| s.lifecycle_rank())
    });
    Ok(rows)
}

/// The four totals a sprint's figures are made of, computed from **current**
/// membership and issue state: committed points, completed points, committed
/// count, completed count. This is the live computation; a completed sprint
/// does not use it for display (see [`summary`]) -- `complete` calls it once,
/// inside its transaction, to write the record.
async fn live_totals(
    conn: &mut crate::dialect::Connection,
    sprint_id: &str,
) -> StorageResult<(i64, i64, i64, i64)> {
    // COALESCE because SUM on an empty set returns NULL.
    //
    // `completed_count`'s own `CAST(… AS BIGINT)` (`MDB-001`): found
    // directly against a real MariaDB server, not assumed by analogy
    // with the two points columns above -- `SUM()` of an all-integer
    // `CASE` expression resolves to `DECIMAL` on MariaDB even when
    // every input is a plain `0`/`1` literal (the same class of
    // defect this round's own comments already name for
    // `TIMESTAMPDIFF(...) / 86400.0`, here without a division to make
    // it expected), confirmed by `sqlx` refusing to decode the
    // uncast column into `i64`. The cast rides the same mechanical
    // `BIGINT` -> `SIGNED` rewrite [`crate::dialect::sql`] already
    // applies to the other two columns, so this needs no separate
    // per-backend query body.
    let row: (i64, i64, i64, i64) = sqlx::query_as(&crate::dialect::sql(
        r#"
        SELECT
            CAST(COALESCE(SUM(COALESCE(i.effort, 0)), 0) AS BIGINT)
                AS committed_points,
            CAST(COALESCE(SUM(CASE WHEN i.status = 'done'
                              THEN COALESCE(i.effort, 0) ELSE 0 END), 0) AS BIGINT)
                AS completed_points,
            COUNT(*)
                AS committed_count,
            CAST(COALESCE(SUM(CASE WHEN i.status = 'done' THEN 1 ELSE 0 END), 0) AS BIGINT)
                AS completed_count
        FROM sprint_issues si
        JOIN issues i ON i.id = si.issue_id
        WHERE si.sprint_id = ?
        "#,
    ))
    .bind(sprint_id)
    .fetch_one(conn)
    .await?;
    Ok(row)
}

/// The summary figures for one sprint.
///
/// **A `completed` sprint reads the record captured when it completed**
/// (`DEC-054`, RFC 013): what it reported does not change afterwards, however
/// its issues are carried over, finished, edited or re-estimated. Any other
/// sprint computes live from its current membership; carried-over is `0` for
/// those by convention.
///
/// A completed sprint with **no** record is a fault, not a case to fall back
/// on: computing live there would be the drift this function exists to stop,
/// returning quietly with figures that look right. It is an error
/// ([`StorageError::InvalidData`]). Migration `0019` backfills every sprint
/// that was completed before it, and `complete` writes the record in the
/// transaction that sets the status, so a missing record means a bug.
pub async fn summary(pool: &Pool, sprint_id: &str) -> StorageResult<SprintSummary> {
    let sprint = find_by_id(pool, sprint_id)
        .await?
        .ok_or(StorageError::NotFound)?;

    let (committed_points, completed_points, committed_count, completed_count) = match sprint.status
    {
        SprintStatus::Completed => {
            let row: Option<(i64, i64, i64, i64)> = sqlx::query_as(&crate::dialect::sql(
                r#"
                SELECT committed_points, completed_points, committed_count, completed_count
                FROM sprint_records
                WHERE sprint_id = ?
                "#,
            ))
            .bind(sprint_id)
            .fetch_optional(pool)
            .await?;
            row.ok_or_else(|| missing_record(sprint_id))?
        }
        _ => {
            let mut conn = pool.acquire().await?;
            live_totals(&mut conn, sprint_id).await?
        }
    };

    // Carried-over is meaningful only on completed sprints: what the sprint
    // reported as committed but not completed. Derived, never stored.
    let (carried_over_points, carried_over_count) = match sprint.status {
        SprintStatus::Completed => (
            (committed_points - completed_points).max(0),
            (committed_count - completed_count).max(0),
        ),
        _ => (0, 0),
    };

    Ok(SprintSummary {
        sprint_id: sprint_id.to_string(),
        committed_points,
        completed_points,
        committed_count,
        completed_count,
        carried_over_points,
        carried_over_count,
    })
}

fn missing_record(sprint_id: &str) -> StorageError {
    StorageError::InvalidData(format!(
        "completed sprint {sprint_id} has no captured record (DEC-054); migration 0019 \
         backfills earlier sprints and `complete` writes one, so this is a fault"
    ))
}

/// One issue's contribution to a sprint's burndown, as read from
/// the join in [`burndown`]. Kept private and local to this
/// function's computation — not a table row on its own.
#[derive(FromRow)]
struct BurndownIssueRow {
    id: String,
    effort: Option<i64>,
    status: String,
    assigned_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

/// The burndown timeline for a sprint.
///
/// **A `completed` sprint reads the series captured when it completed**
/// (`DEC-054`); any other sprint computes it live. As for [`summary`], a
/// completed sprint with no record is an error, not a reason to compute live.
pub async fn burndown(pool: &Pool, sprint_id: &str) -> StorageResult<Vec<BurndownPoint>> {
    let sprint = find_by_id(pool, sprint_id)
        .await?
        .ok_or(StorageError::NotFound)?;
    if !matches!(sprint.status, SprintStatus::Completed) {
        let mut conn = pool.acquire().await?;
        return burndown_live(&mut conn, &sprint).await;
    }
    // `SUP-002`: `i32`, not `i64` -- the literal `1` is PostgreSQL's
    // own `int4` by default, and `sqlx-postgres` decodes strictly by
    // OID rather than widening; `i64` there failed with `ColumnDecode`
    // (`"INT8" incompatible with "INT4"`). SQLite has no such
    // distinction and accepted either width, which is why this was
    // never seen until a real server read it.
    let has_record: Option<i32> = sqlx::query_scalar(&crate::dialect::sql(
        "SELECT 1 FROM sprint_records WHERE sprint_id = ?",
    ))
    .bind(sprint_id)
    .fetch_optional(pool)
    .await?;
    if has_record.is_none() {
        return Err(missing_record(sprint_id));
    }
    let rows: Vec<(NaiveDate, i64, i64)> = sqlx::query_as(&crate::dialect::sql(
        r#"
        SELECT day, cumulative_committed, cumulative_completed
        FROM sprint_burndown_points
        WHERE sprint_id = ?
        ORDER BY day ASC
        "#,
    ))
    .bind(sprint_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(day, cumulative_committed, cumulative_completed)| BurndownPoint {
                day,
                cumulative_committed,
                cumulative_completed,
            },
        )
        .collect())
}

/// Compute the burndown timeline for a sprint **from current state**. Used
/// for sprints that are not completed, and once by `complete` to write the
/// captured series.
///
/// Strategy:
/// - One row per calendar day from `starts_on` to `min(today,
///   ends_on, completed_at)`.
/// - `cumulative_committed` at day D = sum of effort over
///   issues whose `assigned_at <= end_of_day(D)`.
/// - `cumulative_completed` at day D = sum of effort over
///   issues that reached status `done` on or before D, where
///   "reached done" is the most recent `status_changed -> done`
///   event from `issue_events` (which 0.8.0 introduced).
///
/// Issues without any `status_changed -> done` event but whose
/// current status is `done` are credited at their
/// `updated_at` (a 0.7.0-era fallback for issues that predate
/// the event log).
///
/// We compute in Rust rather than SQL to keep the date-bucketing
/// logic readable. The data volume is bounded (< 30 days × < 100
/// issues = a few thousand rows in the worst case).
async fn burndown_live(
    conn: &mut crate::dialect::Connection,
    sprint: &Sprint,
) -> StorageResult<Vec<BurndownPoint>> {
    let sprint_id = sprint.id.as_str();
    let issues: Vec<BurndownIssueRow> = sqlx::query_as(&crate::dialect::sql(
        r#"
            SELECT i.id, i.effort, i.status, si.assigned_at, i.updated_at
            FROM sprint_issues si
            JOIN issues i ON i.id = si.issue_id
            WHERE si.sprint_id = ?
            ORDER BY si.assigned_at ASC, si.rowid ASC
            "#,
    ))
    .bind(sprint_id)
    .fetch_all(&mut *conn)
    .await?;

    if issues.is_empty() {
        return Ok(Vec::new());
    }

    // Determine the time window. End at the earlier of: today,
    // sprint end, sprint completed_at. Start at sprint start.
    let today = chrono::Utc::now().date_naive();
    let effective_end = sprint
        .completed_at
        .map(|t| t.date_naive())
        .unwrap_or(today)
        .min(sprint.ends_on)
        .min(today);
    let start = sprint.starts_on;

    if effective_end < start {
        return Ok(Vec::new());
    }

    // For each issue currently linked to the sprint, find the
    // date it transitioned to `done` (or None if not done yet).
    let issue_ids: Vec<String> = issues.iter().map(|i| i.id.clone()).collect();
    let placeholders = issue_ids
        .iter()
        .enumerate()
        .map(|(i, _)| format!("?{}", i + 1))
        .collect::<Vec<_>>()
        .join(", ");

    // Last status_changed -> done event per issue. Returns
    // (issue_id, max(occurred_at)).
    let done_events_query = format!(
        r#"
        SELECT issue_id, MAX(occurred_at) AS done_at
        FROM issue_events
        WHERE event_type = 'status_changed'
          AND new_value = 'done'
          AND issue_id IN ({})
        GROUP BY issue_id
        "#,
        placeholders
    );
    let done_events_sql = crate::dialect::sql(&done_events_query);
    let mut q = sqlx::query_as::<_, (String, DateTime<Utc>)>(&done_events_sql);
    for id in &issue_ids {
        q = q.bind(id);
    }
    let done_events: Vec<(String, DateTime<Utc>)> = q.fetch_all(&mut *conn).await?;
    let done_map: std::collections::HashMap<String, NaiveDate> = done_events
        .into_iter()
        .map(|(id, ts)| (id, ts.date_naive()))
        .collect();

    // Build the timeline.
    let mut points = Vec::new();
    let mut day = start;
    while day <= effective_end {
        let mut committed: i64 = 0;
        let mut completed: i64 = 0;

        for row in &issues {
            let effort_pt = row.effort.unwrap_or(0);
            // Committed on day D if assigned at or before end-of-D.
            if row.assigned_at.date_naive() <= day {
                committed += effort_pt;
            }
            // Completed on day D if there's a done-event on or
            // before D; otherwise fallback to updated_at if
            // current status is done. The fallback covers
            // issues that predate 0.8.0 events.
            let done_date: Option<NaiveDate> = done_map.get(&row.id).copied().or_else(|| {
                if row.status == "done" {
                    Some(row.updated_at.date_naive())
                } else {
                    None
                }
            });
            if let Some(d) = done_date
                && d <= day
            {
                completed += effort_pt;
            }
        }

        points.push(BurndownPoint {
            day,
            cumulative_committed: committed,
            cumulative_completed: completed,
        });

        day = match day.succ_opt() {
            Some(d) => d,
            None => break,
        };
    }

    Ok(points)
}

/// The contributor floor's input for the given sprints — `QA-017`
/// (`NFR-PRIV-007`): the **largest number of distinct people who completed
/// at least one issue in any single one of them**, or `None` when that is
/// unknown. Contributor is scoped to completed work, not sprint membership: a
/// sprint where Alice completed everything and Bob holds one still-open issue
/// is a sprint whose completion trajectory is Alice's alone, and counting Bob
/// would let his uninvolved presence launder a disclosure that is still
/// entirely about Alice.
///
/// **Each sprint is read from the basis it had when it completed**
/// (`SPRINT-005`, `DEC-054`). A `completed` sprint displays its captured
/// record, and whether that record is reversible to one person is a property
/// of who contributed to it, fixed at completion; asking about *now* let work
/// finished afterwards open a trajectory that was hidden, and carrying a done
/// issue out hide one that was shown. Sprints that are not completed compute
/// their basis live.
///
/// Takes a **slice**, not one id — the burndown's predicate is over a single
/// sprint, but the velocity chart's median spans up to
/// [`peisear_core::sprints::VELOCITY_MEDIAN_WINDOW`] sprints. **The set passes
/// only if at least one sprint clears the floor on its own** (the maximum of
/// the per-sprint counts), which is deliberately stricter than the old union
/// across the window: several sprints each the output of a *different single*
/// person made a union of several people, yet each sprint's number is one
/// person's output, so the aggregate was reversible per sprint. Five solo
/// sprints by the same person still fail, as before.
///
/// Returns `Ok(None)` when the true count is **unknown** rather than
/// computing a possibly-wrong number: if any completed issue in any of the
/// sprints has no assignee, that issue's real contributor could be the same
/// person as every other completed issue, or someone new — there is no way to
/// tell from this data. The safe direction for a privacy predicate is to treat
/// "unknown" the same as "fewer than two"; callers do that by treating `None`
/// as not-enough-to-show, same as `Some(0)` or `Some(1)`. A completed sprint
/// with no record is a fault ([`StorageError::InvalidData`]), as for
/// [`summary`].
pub async fn distinct_contributors(
    pool: &Pool,
    sprint_ids: &[String],
) -> StorageResult<Option<i64>> {
    if sprint_ids.is_empty() {
        return Ok(Some(0));
    }

    // Each sprint's own basis: `(distinct assignees of done issues, whether any
    // done issue had none)`. A completed sprint reads the basis captured with
    // its record; any other sprint computes it live.
    let mut best = 0_i64;
    for id in sprint_ids {
        let Some(sprint) = find_by_id(pool, id).await? else {
            continue;
        };
        let (known, unassigned) = match sprint.status {
            SprintStatus::Completed => {
                let row: Option<(i64, i64)> = sqlx::query_as(&crate::dialect::sql(
                    r#"
                    SELECT contributor_count, had_unassigned_contributor
                    FROM sprint_records
                    WHERE sprint_id = ?
                    "#,
                ))
                .bind(id)
                .fetch_optional(pool)
                .await?;
                row.ok_or_else(|| missing_record(id))?
            }
            _ => {
                let mut conn = pool.acquire().await?;
                live_contributor_basis(&mut conn, id).await?
            }
        };
        if unassigned > 0 {
            return Ok(None);
        }
        best = best.max(known);
    }
    Ok(Some(best))
}

/// A sprint's contributor basis computed from current membership and status:
/// `(COUNT(DISTINCT assignee_id) over done issues, number of done issues with no
/// assignee)`. Used live for sprints that are not completed, and once by
/// `complete` to write the captured basis.
async fn live_contributor_basis(
    conn: &mut crate::dialect::Connection,
    sprint_id: &str,
) -> StorageResult<(i64, i64)> {
    // `unassigned`'s own `CAST(… AS BIGINT)` (`MDB-001`): the same
    // all-integer-`SUM`-resolves-to-`DECIMAL` finding
    // `live_totals`'s own comment above names, confirmed again here
    // rather than assumed to be a one-site fix.
    let row: (i64, i64) = sqlx::query_as(&crate::dialect::sql(
        r#"
        SELECT
            COUNT(DISTINCT i.assignee_id) AS known,
            CAST(COALESCE(SUM(CASE WHEN i.assignee_id IS NULL THEN 1 ELSE 0 END), 0) AS BIGINT)
                AS unassigned
        FROM sprint_issues si
        JOIN issues i ON i.id = si.issue_id
        WHERE si.sprint_id = ?
          AND i.status = 'done'
        "#,
    ))
    .bind(sprint_id)
    .fetch_one(conn)
    .await?;
    Ok(row)
}

/// Recently completed sprints' summaries for the velocity
/// chart. Returned newest-first; the chart usually displays
/// them oldest-first (left to right), so the caller reverses.
pub async fn recent_completed_for_team(
    pool: &Pool,
    team_id: &str,
    limit: i64,
) -> StorageResult<Vec<(Sprint, SprintSummary)>> {
    let sprints: Vec<Sprint> = {
        let rows = sqlx::query_as::<_, SprintRow>(&crate::dialect::sql(
            r#"
            SELECT id, team_id, name, goal, starts_on, ends_on,
                   status, started_at, completed_at, created_at, updated_at
            FROM sprints
            WHERE team_id = ? AND status = 'completed'
            ORDER BY completed_at DESC, rowid DESC
            LIMIT ?
            "#,
        ))
        .bind(team_id)
        .bind(limit)
        .fetch_all(pool)
        .await?;
        rows.into_iter().map(Sprint::from).collect()
    };

    let mut out = Vec::with_capacity(sprints.len());
    for s in sprints {
        let sum = summary(pool, &s.id).await?;
        out.push((s, sum));
    }
    Ok(out)
}

// ──────────────────────────────────────────────────────────────
// Sprint planning page (RFC 001 / `PLAN-001`)
// ──────────────────────────────────────────────────────────────

/// Optional facets for [`backlog_for_team`]. `None` on `project_id`/
/// `priority` means "no constraint on that facet" — matches the
/// project detail list view's existing `Option<String>` filter
/// convention (`ProjectViewQuery`).
///
/// `assignee_id` carries one extra sentinel beyond that convention:
/// `None` is "no constraint", `Some("unassigned")` is "assignee is
/// nobody", and `Some(other)` is "assignee is exactly this user id"
/// — the same three-way shape the project detail list's assignee
/// filter already exposes in its UI (`UnassignedOption`), so the
/// backlog filter matches it rather than inventing a fourth
/// filtering convention. Safe as a string sentinel because assignee
/// ids are UUIDs and can never literally equal `"unassigned"`.
#[derive(Default)]
pub struct BacklogFilter {
    pub project_id: Option<String>,
    pub priority: Option<Priority>,
    pub assignee_id: Option<String>,
}

/// One backlog candidate: the issue plus the name of the project
/// it belongs to (the backlog spans every project on the team, so
/// the planner needs that context per row — a single-project
/// listing wouldn't).
pub struct BacklogRow {
    pub issue: Issue,
    pub project_name: String,
}

/// Row shape as returned by the `backlog_for_team` query. Kept
/// private and separate from [`IssueRow`] (this module has no
/// `IssueRow`; that type lives in `peisear-storage::issues`) —
/// this crate doesn't share a row type across the two tables'
/// query modules, and duplicating the eleven `issues` columns
/// here is the existing convention (`issues.rs` does the same
/// for `IssueRow` / `BurndownIssueRow`) rather than reaching for
/// `#[sqlx(flatten)]`, which nothing else in this crate uses.
#[derive(FromRow)]
struct BacklogIssueRow {
    id: String,
    project_id: String,
    author_id: String,
    title: String,
    description: String,
    status: String,
    priority: String,
    effort: Option<i64>,
    assignee_id: Option<String>,
    parent_issue_id: Option<String>,
    planned_start_at: Option<DateTime<Utc>>,
    planned_end_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    project_name: String,
}

impl BacklogIssueRow {
    fn into_backlog_row(self) -> StorageResult<BacklogRow> {
        let status = IssueStatus::parse(&self.status)
            .ok_or_else(|| StorageError::InvalidData(format!("status={}", self.status)))?;
        let priority = Priority::parse(&self.priority)
            .ok_or_else(|| StorageError::InvalidData(format!("priority={}", self.priority)))?;
        Ok(BacklogRow {
            issue: Issue {
                id: self.id,
                project_id: self.project_id,
                author_id: self.author_id,
                title: self.title,
                description: self.description,
                status,
                priority,
                effort: self.effort,
                assignee_id: self.assignee_id,
                parent_issue_id: self.parent_issue_id,
                planned_start_at: self.planned_start_at,
                planned_end_at: self.planned_end_at,
                created_at: self.created_at,
                updated_at: self.updated_at,
            },
            project_name: self.project_name,
        })
    }
}

/// Top-level open issues across the team's team-scoped projects
/// (RFC 001 open question 1's default: personal projects are out
/// of scope for team sprint planning) that are not in any
/// **active** sprint — a planned sprint's committed items stay
/// visible as backlog candidates elsewhere until that sprint goes
/// active, matching the RFC's own wording ("not in any active
/// sprint", not "not in any sprint"). This does **not** exclude
/// the sprint currently being planned on its own page — a planned
/// sprint's own items would otherwise still show as backlog
/// candidates for itself. The caller (the plan-page handler)
/// subtracts the current sprint's own `issues_in_sprint` set
/// before rendering, since that's a page-composition concern
/// (which sprint is "this one") that this team-wide query has no
/// way to know from its own parameters — `backlog_for_team` takes
/// a `team_id`, not a `sprint_id`.
///
/// "Open" means `status = 'open'` literally, not "not done" —
/// the narrower reading of RFC 001's "top-level open issues"; an
/// `in_progress` issue is already committed to work in a way a
/// backlog candidate isn't.
///
/// **Returned in display order**: project name, then severity
/// (urgent, high, medium, low), then newest first. The severity term
/// is applied here in Rust, not in the SQL -- see the comments at the
/// `ORDER BY` and on `Priority::severity_rank` for why.
///
/// Filters are applied in SQL via the `(?n IS NULL OR col = ?n)`
/// idiom already used by `user_capacities`'s period-overlap
/// queries, rather than fetched-then-filtered in Rust — the
/// dataset is team-scoped either way, so this is a style choice,
/// not a performance one.
pub async fn backlog_for_team(
    pool: &Pool,
    team_id: &str,
    filter: BacklogFilter,
) -> StorageResult<Vec<BacklogRow>> {
    let rows = sqlx::query_as::<_, BacklogIssueRow>(&crate::dialect::sql(
        r#"
        SELECT i.id, i.project_id, i.author_id, i.title, i.description,
               i.status, i.priority, i.effort, i.assignee_id,
               i.parent_issue_id, i.planned_start_at, i.planned_end_at,
               i.created_at, i.updated_at,
               p.name AS project_name
        FROM issues i
        JOIN projects p ON p.id = i.project_id
        WHERE p.team_id = ?
          AND i.parent_issue_id IS NULL
          AND i.status = 'open'
          AND NOT EXISTS (
              SELECT 1 FROM sprint_issues si
              JOIN sprints s ON s.id = si.sprint_id
              WHERE si.issue_id = i.id AND s.status = 'active'
          )
          AND (? IS NULL OR i.project_id = ?)
          AND (? IS NULL OR i.priority = ?)
          AND (
              ? IS NULL
              OR (? = 'unassigned' AND i.assignee_id IS NULL)
              OR i.assignee_id = ?
          )
        -- Priority is deliberately absent from this ORDER BY: it is a TEXT
        -- column, so `priority DESC` sorts alphabetically (urgent, medium,
        -- low, high -- `high` last). Severity is applied in Rust below with
        -- `Priority::severity_rank`. Do not put it back here.
        ORDER BY p.name ASC, i.created_at DESC, i.rowid DESC
        "#,
    ))
    .bind(team_id)
    .bind(filter.project_id.as_deref())
    .bind(filter.project_id.as_deref())
    .bind(filter.priority.map(|p| p.as_str()))
    .bind(filter.priority.map(|p| p.as_str()))
    .bind(filter.assignee_id.as_deref())
    .bind(filter.assignee_id.as_deref())
    .bind(filter.assignee_id.as_deref())
    .fetch_all(pool)
    .await?;
    let mut backlog = rows
        .into_iter()
        .map(BacklogIssueRow::into_backlog_row)
        .collect::<StorageResult<Vec<_>>>()?;
    // `PLAN-003`: the query orders by project name, then newest first;
    // this puts severity between them. **`sort_by` is stable, and that is
    // load-bearing**: it is what keeps `created_at DESC` within each
    // (project, priority) group, so only the priority term's behaviour
    // changes. `project_name` compares as byte order, which is what
    // SQLite's default BINARY collation did for `p.name` (no column in
    // this schema declares another), so this cannot reorder projects.
    backlog.sort_by(|a, b| {
        a.project_name.cmp(&b.project_name).then_with(|| {
            a.issue
                .priority
                .severity_rank()
                .cmp(&b.issue.priority.severity_rank())
        })
    });
    Ok(backlog)
}

// ──────────────────────────────────────────────────────────────
// Calendar sprint band (`CAL-002` / RFC 002)
// ──────────────────────────────────────────────────────────────

/// Active sprints overlapping `[from, to]` in the given project's
/// team. Project axis only (`CAL-002` §4) — the personal axis
/// intentionally never renders a sprint band, since it can span
/// multiple teams' sprints and surfacing them all would turn the
/// page into a sprint dashboard (RFC 002 must-have 7).
///
/// Only `active` sprints — a planned or completed sprint's band on a
/// calendar would assert something about time that is not true (a
/// planned sprint hasn't started; a completed one is over).
///
/// Reuses [`active_for_team`] rather than a new query: this
/// project's business rule is at most one active sprint per team
/// (enforced at `start`'s call site), so "active sprints overlapping
/// a window" is "the team's one active sprint, if it overlaps" —
/// `Vec` in the return type matches RFC 002's own signature, not a
/// claim that more than one is possible.
pub async fn active_sprints_overlapping(
    pool: &Pool,
    project_id: &str,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> StorageResult<Vec<Sprint>> {
    let team_id: Option<Option<String>> = sqlx::query_scalar(&crate::dialect::sql(
        r#"SELECT team_id FROM projects WHERE id = ?"#,
    ))
    .bind(project_id)
    .fetch_optional(pool)
    .await?;
    // Outer `Option`: does the project row exist. Inner `Option`:
    // is `team_id` NULL (a personal project). `.flatten()` collapses
    // "no row" and "row, but no team" into the same outcome — no
    // team, no sprint, nothing to overlap.
    let Some(team_id) = team_id.flatten() else {
        return Ok(Vec::new());
    };
    let Some(sprint) = active_for_team(pool, &team_id).await? else {
        return Ok(Vec::new());
    };
    // sprints.starts_on/ends_on are DATE; widen to start-of-day and
    // end-of-day UTC for the overlap check, per RFC 002 §Design.
    let sprint_start = sprint
        .starts_on
        .and_hms_opt(0, 0, 0)
        .expect("00:00:00 is always valid")
        .and_utc();
    let sprint_end = sprint
        .ends_on
        .and_hms_opt(23, 59, 59)
        .expect("23:59:59 is always valid")
        .and_utc();
    if sprint_start <= to && sprint_end >= from {
        Ok(vec![sprint])
    } else {
        Ok(Vec::new())
    }
}
