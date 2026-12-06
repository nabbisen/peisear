//! Period-scoped per-user capacity.
//!
//! Replaces the 0.5.0 `users.capacity_points` field with a
//! separate table that lets capacity vary over time. See
//! `migrations/0009_user_capacities.sql` for the schema rationale.
//!
//! ## API shape
//!
//! - [`effective_for_user`] — "what's their capacity today?"
//!   The hot path read; returns `Option<i64>` where `None`
//!   means no row covers today (i.e., no capacity set).
//! - [`effective_for_user_on_date`] — same, but for an
//!   arbitrary date. Used by `user_metrics_snapshots` so a
//!   snapshot taken in the past records the capacity that was
//!   effective then, not now.
//! - [`list_for_user`] — all rows for one user, for the
//!   `/settings` UI.
//! - [`insert`] / [`update`] / [`delete`] — CRUD with
//!   application-layer overlap detection. Conflicting rows are
//!   rejected with [`StorageError::Conflict`].
//!
//! ## Why application-layer overlap detection
//!
//! Schema-level CHECK constraints in SQLite are row-local: they
//! can validate within a single row but cannot enforce "no two
//! rows for the same user have overlapping periods". A trigger
//! could, but triggers are easy to bypass and harder to test.
//!
//! Doing the check in Rust:
//! - keeps the SQL surface simple,
//! - lets us produce a *useful* error (the conflicting row's id
//!   and dates), rather than a generic constraint violation,
//! - is straightforward to test in isolation.
//!
//! ## The check and the write are one transaction (`CAP-001`)
//!
//! **Correction.** This section used to say the window between
//! `overlaps_existing` and the write was "zero in practice" for
//! peisear's single-process / WAL-serialized-write model. **That was
//! false.** WAL serializes write *transactions*; it does nothing for a
//! read on one pooled connection followed by a write on another with no
//! transaction between them, which is what this code did. Measured:
//! twelve simultaneous open-ended saves stored six overlapping rows
//! (`tests/capacity_atomicity.rs` fails on the old code every run).
//!
//! It is closed now. [`insert`], [`update`] and [`close_at`] each open
//! their transaction through `dialect::begin_guarded`, take
//! the lock `dialect::lock_user_capacity_scope` scopes to
//! this user (both `pub(crate)`, not doc-linkable here), run the
//! check through that same transaction, write, and commit. Two saves for the same user therefore cannot both read
//! before either writes: the second waits for the first (up to
//! SQLite's 5 s busy timeout, or PostgreSQL's matching `lock_timeout`
//! — `CON-005`), then sees its row and is refused.
//!
//! **Why this is not a row lock, on either backend** (`CON-005`
//! round 1 review §3): overlap is a range predicate that no unique
//! index expresses, and — the sharper reason — a user with no
//! existing capacity row yet has no row for `SELECT … FOR UPDATE` to
//! lock at all, so two concurrent first-ever inserts for the same
//! user would take no lock and both succeed. SQLite's `BEGIN
//! IMMEDIATE` sidesteps this by locking the whole database rather
//! than a row; PostgreSQL's own equivalent is an advisory lock scoped
//! to the user, for the same reason — neither depends on a row
//! existing to anchor to. The application-level check is kept, not
//! replaced by a trigger or index, for the reason stated above: it is
//! what produces the useful error.

use chrono::{DateTime, NaiveDate, Utc};
use peisear_auth::jwt::RequesterId;

use crate::subjects::SubjectId;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{Guarded, Pool, StorageError, StorageResult, stamp_matches, zero_rows_outcome};

/// One capacity row, deserialised from storage.
#[derive(Debug, Clone)]
pub struct CapacityRow {
    pub id: String,
    pub user_id: String,
    pub points: i64,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub note: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Last mutation timestamp (from migration 0014's
    /// trigger). Used by the optimistic-lock contract
    /// (peisear-feature-spec-v2.1 §21.4) for capacity
    /// edit/delete handlers.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Raw `user_capacities` row exactly as sqlx decodes it. Kept
/// private and distinct from the public [`CapacityRow`] above —
/// this one exists purely to give the `SELECT` a named shape
/// instead of an 8-element tuple; converting is a straight
/// field-for-field move.
#[derive(FromRow)]
struct CapacityDbRow {
    id: String,
    user_id: String,
    points: i64,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
    note: Option<String>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<CapacityDbRow> for CapacityRow {
    fn from(r: CapacityDbRow) -> Self {
        CapacityRow {
            id: r.id,
            user_id: r.user_id,
            points: r.points,
            period_start: r.period_start,
            period_end: r.period_end,
            note: r.note,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

/// Find the row whose period covers `today`, returning its
/// `points` value. `None` means no row covers today (the user
/// has no capacity set, or all rows are out of range).
///
/// `PRIV-003`: takes [`SubjectId`], with [`effective_for_user_on_date`]
/// below — called by `personal_metrics::for_user_global`/
/// `for_user_in_project`, both of which now also take `SubjectId`.
pub async fn effective_for_user(pool: &Pool, user_id: &SubjectId) -> StorageResult<Option<i64>> {
    let today = chrono::Utc::now().date_naive();
    effective_for_user_on_date(pool, user_id, today).await
}

/// Find the full row that's effective today. Distinct from
/// [`effective_for_user`] in that it returns the row, not just
/// the points value, so callers can tell whether the active row
/// is period-bounded ("(this period)" UI hint, etc.).
///
/// **Tiebreak (`ORD-002`)**: `created_at` is a one-second
/// `CURRENT_TIMESTAMP`, so two saves in one second tie and a bare
/// `DESC LIMIT 1` returns the *superseded* row. Every timestamp
/// ordering in this crate therefore ends in a `rowid` term in the same
/// direction; what that does and does not guarantee is written on
/// `issues::list_in_project`.
pub async fn effective_row_for_user(
    pool: &Pool,
    user_id: &RequesterId,
) -> StorageResult<Option<CapacityRow>> {
    let today = chrono::Utc::now().date_naive();
    let row = sqlx::query_as::<_, CapacityDbRow>(&crate::dialect::sql(
        r#"
        SELECT id, user_id, points, period_start, period_end, note, created_at, updated_at
        FROM user_capacities
        WHERE user_id = ?
          AND (period_start IS NULL OR period_start <= ?)
          AND (period_end   IS NULL OR period_end   >= ?)
        ORDER BY created_at DESC, rowid DESC
        LIMIT 1
        "#,
    ))
    .bind(user_id.as_str())
    .bind(today)
    .bind(today)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(CapacityRow::from))
}

/// Find the row whose period covers `on_date`. Used by snapshot
/// writers to honour the capacity that was effective at the time
/// of the snapshot.
///
/// Multiple matching rows are an invariant violation (the
/// overlap check should have prevented it). If it happens
/// anyway, we log and pick the most recently created row. Better
/// to render a number than to fail the page render.
pub async fn effective_for_user_on_date(
    pool: &Pool,
    user_id: &SubjectId,
    on_date: NaiveDate,
) -> StorageResult<Option<i64>> {
    let rows: Vec<(i64,)> = sqlx::query_as(&crate::dialect::sql(
        r#"
        SELECT points FROM user_capacities
        WHERE user_id = ?
          AND (period_start IS NULL OR period_start <= ?)
          AND (period_end   IS NULL OR period_end   >= ?)
        ORDER BY created_at DESC, rowid DESC
        LIMIT 1
        "#,
    ))
    .bind(user_id.as_str())
    .bind(on_date)
    .bind(on_date)
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().next().map(|(p,)| p))
}

/// All rows for one user, ordered by `period_start` ascending.
/// `NULL period_start` (the open-beginning default) sorts first.
/// Used by the `/settings` UI to render the capacity table.
pub async fn list_for_user(pool: &Pool, user_id: &RequesterId) -> StorageResult<Vec<CapacityRow>> {
    let rows = sqlx::query_as::<_, CapacityDbRow>(&crate::dialect::sql(
        r#"
        SELECT id, user_id, points, period_start, period_end, note, created_at, updated_at
        FROM user_capacities
        WHERE user_id = ?
        ORDER BY
            CASE WHEN period_start IS NULL THEN 0 ELSE 1 END,
            period_start ASC,
            created_at ASC,
            rowid ASC
        "#,
    ))
    .bind(user_id.as_str())
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(CapacityRow::from).collect())
}

/// Find one row by id (scoped to user_id for safety). Returns
/// `None` when no such row exists for this user.
pub async fn find<'e, E>(
    executor: E,
    user_id: &RequesterId,
    id: &str,
) -> StorageResult<Option<CapacityRow>>
where
    E: sqlx::Executor<'e, Database = crate::dialect::Database>,
{
    let row = sqlx::query_as::<_, CapacityDbRow>(&crate::dialect::sql(
        r#"
        SELECT id, user_id, points, period_start, period_end, note, created_at, updated_at
        FROM user_capacities
        WHERE id = ? AND user_id = ?
        "#,
    ))
    .bind(id)
    .bind(user_id.as_str())
    .fetch_optional(executor)
    .await?;
    Ok(row.map(CapacityRow::from))
}

/// Information about a row that conflicts with a proposed
/// insert/update. Surfaced in [`StorageError::Conflict`] so the
/// UI can produce a useful error message.
#[derive(Debug, Clone)]
pub struct ConflictInfo {
    pub id: String,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub points: i64,
}

/// Find an existing row whose period overlaps with the proposed
/// `[period_start, period_end]`. Optionally excludes a row id
/// (for the update case).
///
/// "Overlap" semantics: two periods overlap unless one ends
/// strictly before the other starts. Treating NULL as "infinity"
/// on either side, this becomes:
///
/// - existing ends before proposed starts: existing.period_end IS NOT NULL
///   AND proposed.period_start IS NOT NULL
///   AND existing.period_end < proposed.period_start
/// - existing starts after proposed ends: existing.period_start IS NOT NULL
///   AND proposed.period_end IS NOT NULL
///   AND existing.period_start > proposed.period_end
///
/// Negate that and you get the overlap condition.
///
/// Takes an executor rather than a [`Pool`] so [`insert`] and
/// [`update`] can run it *inside* their transaction (`CAP-001`); a
/// `&Pool` still works for a standalone read.
pub async fn overlaps_existing<'e, E>(
    executor: E,
    user_id: &RequesterId,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
    excluding_id: Option<&str>,
) -> StorageResult<Option<ConflictInfo>>
where
    E: sqlx::Executor<'e, Database = crate::dialect::Database>,
{
    // We bind period_start/period_end as Option<NaiveDate>; sqlx
    // turns None into NULL and the SQL expression handles it.
    //
    // The expression "NOT (a OR b)" form below reads more
    // naturally as "they overlap iff neither ends-before nor
    // starts-after holds".
    let exclude_id = excluding_id.unwrap_or("");
    let row: Option<(String, Option<NaiveDate>, Option<NaiveDate>, i64)> =
        sqlx::query_as(&crate::dialect::sql(
            r#"
        SELECT id, period_start, period_end, points
        FROM user_capacities
        WHERE user_id = ?
          AND id != ?
          AND NOT (
              (period_end   IS NOT NULL AND ? IS NOT NULL AND period_end   < ?)
           OR (period_start IS NOT NULL AND ? IS NOT NULL AND period_start > ?)
          )
        ORDER BY created_at ASC, rowid ASC
        LIMIT 1
        "#,
        ))
        .bind(user_id.as_str())
        .bind(exclude_id)
        .bind(period_start)
        .bind(period_start)
        .bind(period_end)
        .bind(period_end)
        .fetch_optional(executor)
        .await?;

    Ok(row.map(|(id, ps, pe, points)| ConflictInfo {
        id,
        period_start: ps,
        period_end: pe,
        points,
    }))
}

/// Insert a new capacity row. Refuses with `StorageError::Conflict`
/// if the proposed period overlaps any existing row for this user.
pub async fn insert(
    pool: &Pool,
    user_id: &RequesterId,
    points: i64,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
    note: Option<&str>,
) -> StorageResult<String> {
    if let (Some(s), Some(e)) = (period_start, period_end)
        && s > e
    {
        // Defensive — the schema CHECK catches this too, but we
        // produce a nicer error message before hitting the DB.
        return Err(StorageError::Validation(
            peisear_i18n::MessageKey::PeriodStartMustPrecedeEndMessage,
        ));
    }
    // `BEGIN IMMEDIATE` on SQLite / an advisory lock scoped to this
    // user on PostgreSQL (`CON-005` Group C — `overlaps_existing` is a
    // range predicate no row lock can anchor to when this user has no
    // existing capacity row yet): take the lock before the check, so
    // the check and the INSERT cannot interleave with another save
    // (see the module docs). Returning early drops `tx`, which rolls
    // back.
    let mut tx = crate::dialect::begin_guarded(pool).await?;
    crate::dialect::lock_user_capacity_scope(&mut tx, user_id.as_str()).await?;
    if let Some(conflict) =
        overlaps_existing(&mut *tx, user_id, period_start, period_end, None).await?
    {
        return Err(StorageError::Conflict(
            peisear_i18n::MessageKey::CapacityPeriodOverlapMessage {
                row_id: conflict.id,
                period_start: conflict
                    .period_start
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| "—".into()),
                period_end: conflict
                    .period_end
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| "—".into()),
                points: conflict.points,
            },
        ));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(&crate::dialect::sql(
        r#"
        INSERT INTO user_capacities
            (id, user_id, points, period_start, period_end, note)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    ))
    .bind(&id)
    .bind(user_id.as_str())
    .bind(points)
    .bind(period_start)
    .bind(period_end)
    .bind(note)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(id)
}

/// Update an existing capacity row. Same conflict rules as
/// [`insert`], excluding the row being updated.
pub async fn update(
    pool: &Pool,
    user_id: &RequesterId,
    id: &str,
    points: i64,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
    note: Option<&str>,
) -> StorageResult<()> {
    update_guarded(
        pool,
        user_id,
        id,
        points,
        period_start,
        period_end,
        note,
        None,
    )
    .await
    .map(Guarded::unguarded)
}

/// [`update`], applied only if the row still carries `expected` as its
/// `updated_at` (`RACE-002`). This is several statements -- the stamp,
/// the overlap check, the write -- so the comparison is made inside the
/// guarded transaction that already holds the lock from
/// the check to the commit (`CAP-001`, `CON-005`): nothing can move the stamp
/// between the read below and the `UPDATE`. A stale stamp is answered
/// before the overlap check, as the handler's own comparison always was.
#[allow(clippy::too_many_arguments)]
pub async fn update_guarded(
    pool: &Pool,
    user_id: &RequesterId,
    id: &str,
    points: i64,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
    note: Option<&str>,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    // `MDB-007`: the whole attempt retries, not just the lock -- see
    // `dialect::STALE_LOCK_RETRY_LIMIT`'s own doc comment.
    for attempt in 0..crate::dialect::STALE_LOCK_RETRY_LIMIT {
        let attempts_left = crate::dialect::STALE_LOCK_RETRY_LIMIT - attempt - 1;
        // Same shape as `insert` (`CON-005` Group C).
        let mut tx = crate::dialect::begin_guarded(pool).await?;
        if let Err(e) = crate::dialect::lock_user_capacity_scope(&mut tx, user_id.as_str()).await {
            if crate::dialect::should_retry_stale_lock(&e, attempts_left) {
                continue;
            }
            return Err(e);
        }
        let current = find(&mut *tx, user_id, id)
            .await?
            .ok_or(StorageError::NotFound)?
            .updated_at;
        if !stamp_matches(expected, current) {
            return Ok(Guarded::Stale {
                current_updated_at: current,
            });
        }
        if let Err(e) =
            update_in_tx(&mut tx, user_id, id, points, period_start, period_end, note).await
        {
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

/// The overlap check and the write of [`update`], on a guarded
/// transaction the caller already opened -- so [`close_at`] can put
/// its own read inside the same one (`RACE-001`).
async fn update_in_tx(
    tx: &mut crate::dialect::Tx<'_>,
    user_id: &RequesterId,
    id: &str,
    points: i64,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
    note: Option<&str>,
) -> StorageResult<()> {
    if let Some(conflict) =
        overlaps_existing(&mut **tx, user_id, period_start, period_end, Some(id)).await?
    {
        return Err(StorageError::Conflict(
            peisear_i18n::MessageKey::CapacityPeriodOverlapMessage {
                row_id: conflict.id,
                period_start: conflict
                    .period_start
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| "—".into()),
                period_end: conflict
                    .period_end
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| "—".into()),
                points: conflict.points,
            },
        ));
    }

    let res = sqlx::query(&crate::dialect::sql(
        r#"
        UPDATE user_capacities
        SET points = ?, period_start = ?, period_end = ?, note = ?
        WHERE id = ? AND user_id = ?
        "#,
    ))
    .bind(points)
    .bind(period_start)
    .bind(period_end)
    .bind(note)
    .bind(id)
    .bind(user_id.as_str())
    .execute(&mut **tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(StorageError::NotFound);
    }
    Ok(())
}

/// Delete one row. Scoped to `user_id` for safety.
pub async fn delete(pool: &Pool, user_id: &RequesterId, id: &str) -> StorageResult<()> {
    delete_guarded(pool, user_id, id, None)
        .await
        .map(Guarded::unguarded)
}

/// [`delete`], applied only if the row still carries `expected` as its
/// `updated_at` (`RACE-002`) -- a predicate on the one `DELETE`.
pub async fn delete_guarded(
    pool: &Pool,
    user_id: &RequesterId,
    id: &str,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    let query = format!(
        r#"
        DELETE FROM user_capacities
        WHERE id = ? AND user_id = ?
          AND {}
        "#,
        crate::dialect::stale_guard(3)
    );
    let sql = crate::dialect::sql(&query);
    // `MDB-007`: this one statement retries on its own error, the
    // same conflict `update_guarded`'s own comment names, measured
    // directly on this exact table and statement shape (an `UPDATE`
    // racing a `DELETE` for the same row, no `begin_guarded`
    // transaction on either side to attach a lock-scope retry to
    // instead).
    for attempt in 0..crate::dialect::STALE_LOCK_RETRY_LIMIT {
        let attempts_left = crate::dialect::STALE_LOCK_RETRY_LIMIT - attempt - 1;
        let res = sqlx::query(&sql)
            .bind(id)
            .bind(user_id.as_str())
            .bind(expected)
            .execute(pool)
            .await;
        let res = match res {
            Ok(res) => res,
            Err(e) => {
                let e: StorageError = e.into();
                if crate::dialect::should_retry_stale_lock(&e, attempts_left) {
                    continue;
                }
                return Err(e);
            }
        };
        if res.rows_affected() == 0 {
            return zero_rows_outcome(
                pool,
                "user_capacities",
                id,
                Some(("user_id", user_id.as_str())),
            )
            .await;
        }
        return Ok(Guarded::Written(()));
    }
    unreachable!("the loop above always returns before attempts run out")
}

/// "Close" a row by setting its `period_end` to a specific date.
/// A common UI flow when the user wants to add a new row that
/// would conflict with an open-ended existing one. This is just
/// `update` with a constrained call shape, but having it as a
/// dedicated method makes the handler code clearer.
///
/// **The read is inside the transaction too (`RACE-001`).** This used to
/// `find` the row on the pool and then `update` it with the `points` and
/// `note` it had just read, so an edit landing between the two was
/// overwritten with the stale values. The `find` and the write now share
/// one guarded transaction (see the module docs).
pub async fn close_at(
    pool: &Pool,
    user_id: &RequesterId,
    id: &str,
    new_period_end: NaiveDate,
) -> StorageResult<()> {
    close_at_guarded(pool, user_id, id, new_period_end, None)
        .await
        .map(Guarded::unguarded)
}

/// [`close_at`], applied only if the row still carries `expected` as its
/// `updated_at` (`RACE-002`); the stamp is read with the row, inside the
/// same transaction.
pub async fn close_at_guarded(
    pool: &Pool,
    user_id: &RequesterId,
    id: &str,
    new_period_end: NaiveDate,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    // `MDB-007`: the whole attempt retries, not just the lock -- see
    // `update_guarded`'s own comment.
    for attempt in 0..crate::dialect::STALE_LOCK_RETRY_LIMIT {
        let attempts_left = crate::dialect::STALE_LOCK_RETRY_LIMIT - attempt - 1;
        // Same shape as `insert` (`CON-005` Group C).
        let mut tx = crate::dialect::begin_guarded(pool).await?;
        if let Err(e) = crate::dialect::lock_user_capacity_scope(&mut tx, user_id.as_str()).await {
            if crate::dialect::should_retry_stale_lock(&e, attempts_left) {
                continue;
            }
            return Err(e);
        }
        let row = find(&mut *tx, user_id, id)
            .await?
            .ok_or(StorageError::NotFound)?;
        if !stamp_matches(expected, row.updated_at) {
            return Ok(Guarded::Stale {
                current_updated_at: row.updated_at,
            });
        }
        if let Err(e) = update_in_tx(
            &mut tx,
            user_id,
            id,
            row.points,
            row.period_start,
            Some(new_period_end),
            row.note.as_deref(),
        )
        .await
        {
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
