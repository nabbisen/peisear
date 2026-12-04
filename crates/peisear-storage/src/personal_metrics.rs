//! Per-user personal metrics queries.
//!
//! Sibling to [`crate::project_health`]. The module shape is
//! deliberately the same so a future `user_burnout` module fits
//! alongside without a refactor.
//!
//! ## Phase 2 (0.8.0): event-aware where possible
//!
//! `long_stale_count` and `estimation_skew_days_per_point` were
//! coarse calendar-time approximations in 0.7.0. 0.8.0 uses event
//! data when present (i.e., transitions that happened from this
//! release onward) and falls back to the 0.7.0 approximation when
//! no events exist for an issue (i.e., legacy data).
//!
//! - `long_stale_count`: "in-flight issues whose status hasn't
//!   moved in N days". Event-based: latest `status_changed`
//!   `occurred_at` per issue. Fallback: `updated_at`.
//! - `estimation_skew`: Event-based — the helper
//!   [`active_estimation_skew`] sums in_progress dwell time per
//!   recently-done issue and divides by effort. Fallback: average
//!   `(updated_at - created_at) / effort`. The active-time number
//!   is the more honest reflection signal.
//!
//! ## Privacy
//!
//! These queries return data for a single user at a time. The web
//! layer must enforce that the requesting user is the same as the
//! `user_id` parameter — see `peisear-web::handlers::me` for the
//! check. Future manager / neutral-third-party roles will lift
//! that constraint with explicit permission checks.

use peisear_core::personal_metrics::{
    DEFAULT_WIP_LIMIT, PERSONAL_ACTIVITY_WINDOW_DAYS, PersonalMetrics,
};

use crate::{Pool, StorageResult, subjects::SubjectId};

/// Compute the event-aware estimation skew for a user across the
/// given scope. Walks the user's recently-done issues, computes
/// per-issue in_progress dwell time from event log when at least
/// one `status_changed` event exists, otherwise falls back to
/// calendar time `(updated_at - created_at)`. Averages
/// `dwell_seconds / (effort * 86400)` to get days-per-point.
///
/// Returns `None` when no recently-done estimated issues exist.
async fn active_estimation_skew(
    pool: &Pool,
    user_id: &SubjectId,
    project_filter: Option<&str>,
    window_days: i64,
) -> StorageResult<Option<f64>> {
    // Collect (issue_id, effort, created_at, updated_at) for
    // recently-done estimated issues. We then walk events per
    // issue in Rust because reconstructing dwell time across
    // multiple windows in pure SQL would be hard to reason about.
    let project_clause = if project_filter.is_some() {
        "AND project_id = ?"
    } else {
        ""
    };
    // `PG-004` §3: the same `now() + ?N::interval` equivalence as
    // `user_burnout`'s own relative-time filters.
    #[cfg(feature = "sqlite")]
    let sql = format!(
        r#"
        SELECT id, effort, created_at, updated_at
        FROM issues
        WHERE assignee_id = ?
          AND status = 'done'
          AND effort IS NOT NULL
          AND effort > 0
          AND updated_at >= datetime('now', ?)
          {project_clause}
        "#
    );
    #[cfg(all(feature = "postgres", not(feature = "sqlite")))]
    let sql = format!(
        r#"
        SELECT id, effort, created_at, updated_at
        FROM issues
        WHERE assignee_id = $1
          AND status = 'done'
          AND effort IS NOT NULL
          AND effort > 0
          AND updated_at >= now() + $2::interval
          {project_clause}
        "#
    );
    // MariaDB's own body (`MDB-001`): `NOW() - INTERVAL ? DAY`,
    // bound as a plain day count below rather than a cast string --
    // same reasoning as every other relative-time window in this
    // crate's own MariaDB bodies.
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    let sql = format!(
        r#"
        SELECT id, effort, created_at, updated_at
        FROM issues
        WHERE assignee_id = ?
          AND status = 'done'
          AND effort IS NOT NULL
          AND effort > 0
          AND updated_at >= NOW() - INTERVAL ? DAY
          {project_clause}
        "#
    );
    let sql = crate::dialect::sql(&sql);
    // `MDB-001`: decoded as `DateTime<Utc>`, not the `String` this
    // used to be -- measured directly against a real MariaDB server
    // that decoding a `DATETIME` column as `String` is a runtime
    // decode error there (`sqlx`'s MySQL driver reports "mismatched
    // types"), not merely a style preference. Every other row-struct
    // in this crate already decodes `created_at`/`updated_at` as a
    // `chrono` type (`IssueRow`, `ProjectRow`, and the rest) — this
    // ad hoc tuple was the one place that didn't, which SQLite's own
    // loose column typing let pass unnoticed. `calendar_time_days`
    // below is adjusted to take the structured type directly rather
    // than re-parsing a string this crate no longer produces here.
    #[cfg(any(feature = "sqlite", feature = "postgres"))]
    let mut q = sqlx::query_as::<
        _,
        (
            String,
            i64,
            chrono::DateTime<chrono::Utc>,
            chrono::DateTime<chrono::Utc>,
        ),
    >(&sql)
    .bind(user_id.as_str())
    .bind(format!("-{} days", window_days));
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    let mut q = sqlx::query_as::<
        _,
        (
            String,
            i64,
            chrono::DateTime<chrono::Utc>,
            chrono::DateTime<chrono::Utc>,
        ),
    >(&sql)
    .bind(user_id.as_str())
    .bind(window_days);
    if let Some(p) = project_filter {
        q = q.bind(p);
    }
    let rows: Vec<(
        String,
        i64,
        chrono::DateTime<chrono::Utc>,
        chrono::DateTime<chrono::Utc>,
    )> = q.fetch_all(pool).await?;

    if rows.is_empty() {
        return Ok(None);
    }

    let mut total_days_per_point = 0.0_f64;
    let mut count = 0_u32;

    for (issue_id, effort, created_at, updated_at) in rows {
        // Try event-based dwell time first.
        let dwell = crate::issue_events::in_progress_seconds_for_issue(pool, &issue_id)
            .await?
            // Convert seconds to days.
            .map(|secs| secs / 86_400.0);

        let days = match dwell {
            Some(d) if d > 0.0 => d,
            // Fallback to calendar-time approximation. This
            // matches the 0.7.0 semantics exactly, so legacy
            // issues continue to contribute the same number to
            // the average.
            _ => calendar_time_days(created_at, updated_at).unwrap_or(0.0),
        };

        if days > 0.0 {
            total_days_per_point += days / effort as f64;
            count += 1;
        }
    }

    if count == 0 {
        return Ok(None);
    }
    Ok(Some(total_days_per_point / count as f64))
}

/// Calendar time between `created_at` and `updated_at`, in days.
///
/// **Takes the structured type directly, not a string to parse**
/// (`MDB-001`) — the caller used to decode both columns as `String`
/// and hand them here to parse with a fixed `"%Y-%m-%d %H:%M:%S"`
/// format, which happened to match SQLite's own default rendering
/// closely enough to work there, undetectably wrong on a backend
/// whose driver decodes the column as a real timestamp type instead
/// (measured directly against MariaDB: decoding its `DATETIME`
/// column as `String` is a runtime decode error, not merely a
/// format mismatch). Every row this crate's own `FromRow` structs
/// read already carries `created_at`/`updated_at` as
/// `chrono::DateTime<chrono::Utc>` — this function now does the
/// same, so there is nothing left to parse or to get wrong.
fn calendar_time_days(
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
) -> Option<f64> {
    let secs = (updated_at - created_at).num_seconds().max(0) as f64;
    Some(secs / 86_400.0)
}

/// Compute personal metrics for `user_id` scoped to `project_id`.
///
/// Returns `None` if the user does not exist.
///
/// **0.12.0**: capacity is resolved through
/// [`crate::user_capacities::effective_for_user`] (period-aware)
/// rather than read from a static `users.capacity_points` field.
///
/// `PRIV-003`: takes [`SubjectId`]. No current caller outside this crate
/// (checked: unused today), kept consistent with its sibling below.
pub async fn for_user_in_project(
    pool: &Pool,
    user_id: &SubjectId,
    project_id: &str,
) -> StorageResult<Option<PersonalMetrics>> {
    let user_row: Option<(String, Option<i64>)> = sqlx::query_as(&crate::dialect::sql(
        r#"
        SELECT u.display_name, u.wip_limit
        FROM users u
        WHERE u.id = ?
        "#,
    ))
    .bind(user_id.as_str())
    .fetch_optional(pool)
    .await?;

    let Some((display_name, user_wip_limit)) = user_row else {
        return Ok(None);
    };

    // Today's effective capacity from user_capacities. None if the
    // user has no row covering today (i.e., no capacity set).
    let capacity_points = crate::user_capacities::effective_for_user(pool, user_id).await?;

    let project_default: Option<i64> = sqlx::query_scalar(&crate::dialect::sql(
        r#"
        SELECT wip_limit_default FROM projects WHERE id = ?
        "#,
    ))
    .bind(project_id)
    .fetch_optional(pool)
    .await?
    .flatten();

    let effective_wip_limit = user_wip_limit
        .or(project_default)
        .unwrap_or(DEFAULT_WIP_LIMIT);

    // Aggregate over this user's issues in this project.
    //
    // long_stale_count uses the COALESCE(event_time, updated_at)
    // pattern so legacy issues are treated as 0.7.0 did.
    // `PG-004` §3: `now() + ?N::interval` for the relative-time
    // filter, `EXTRACT(EPOCH FROM (now() - X)) / 86400.0` for the
    // age-diff -- the same two equivalences as `user_burnout`'s and
    // `issue_events`'s own siblings, combined in one query here.
    #[cfg(feature = "sqlite")]
    const WIP_QUERY: &str = r#"
        SELECT
            SUM(CASE WHEN status = 'in_progress' THEN 1 ELSE 0 END)
                AS current_wip,
            SUM(CASE
                WHEN status IN ('open', 'in_progress') THEN effort
                ELSE NULL
            END) AS in_flight_points,
            SUM(CASE
                WHEN status = 'done' AND updated_at >= datetime('now', ?)
                THEN 1 ELSE 0
            END) AS recent_done_count,
            SUM(CASE
                WHEN status IN ('open', 'in_progress')
                  AND julianday('now') - julianday(
                      COALESCE(
                          (SELECT MAX(e.occurred_at)
                           FROM issue_events e
                           WHERE e.issue_id = issues.id
                             AND e.event_type = 'status_changed'),
                          updated_at
                      )
                  ) >= ?
                THEN 1 ELSE 0
            END) AS long_stale_count
        FROM issues
        WHERE assignee_id = ? AND project_id = ?
        "#;
    #[cfg(all(feature = "postgres", not(feature = "sqlite")))]
    const WIP_QUERY: &str = r#"
        SELECT
            SUM(CASE WHEN status = 'in_progress' THEN 1 ELSE 0 END)
                AS current_wip,
            CAST(SUM(CASE
                WHEN status IN ('open', 'in_progress') THEN effort
                ELSE NULL
            END) AS BIGINT) AS in_flight_points,
            SUM(CASE
                WHEN status = 'done' AND updated_at >= now() + $1::interval
                THEN 1 ELSE 0
            END) AS recent_done_count,
            SUM(CASE
                WHEN status IN ('open', 'in_progress')
                  -- `PG-004`: deliberately **not** cast to `double
                  -- precision`, unlike the same formula in
                  -- `issue_events`, `project_health` and `user_burnout`.
                  -- `EXTRACT(EPOCH FROM …)` returns `NUMERIC` on
                  -- PostgreSQL whatever its argument's type, and those
                  -- three select the result into a column `sqlx`
                  -- decodes as `f64`, which fails without the cast
                  -- (`ColumnDecode`, caught by CI's real server, never
                  -- by a local gate). Here it is only ever compared
                  -- inside this `AND`, never decoded into a Rust type,
                  -- and PostgreSQL resolves the numeric/float
                  -- comparison itself. **If this expression ever moves
                  -- into a select list, it needs the cast.**
                  AND EXTRACT(EPOCH FROM (now() -
                      COALESCE(
                          (SELECT MAX(e.occurred_at)
                           FROM issue_events e
                           WHERE e.issue_id = issues.id
                             AND e.event_type = 'status_changed'),
                          updated_at
                      )
                  )) / 86400.0 >= $2
                THEN 1 ELSE 0
            END) AS long_stale_count
        FROM issues
        WHERE assignee_id = $3 AND project_id = $4
        "#;
    // MariaDB's own body (`MDB-001`): `NOW() - INTERVAL ? DAY` takes
    // a plain day count rather than casting a bound "-N days"
    // string, and `TIMESTAMPDIFF(SECOND, …)` is the measured
    // equivalent of `julianday('now') - julianday(…)`/`EXTRACT(EPOCH
    // FROM …)` for this comparison -- confirmed directly against a
    // real server. `BIGINT` -> `SIGNED` is handled by [`crate::
    // dialect::sql`] itself, not repeated here.
    //
    // `current_wip`/`recent_done_count`/`long_stale_count`'s own
    // `CAST(… AS BIGINT)` (`MDB-001`, found against a real server,
    // not assumed from `in_flight_points`'s own cast just below):
    // MariaDB's `SUM()` of an all-integer `CASE` expression resolves
    // to `DECIMAL` regardless of operand type, unlike PostgreSQL
    // (where `SUM(integer)` is `bigint` natively, and only
    // `in_flight_points`'s own `SUM(effort)` -- a `bigint` column
    // there -- needs the cast) or SQLite (loose typing throughout).
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    const WIP_QUERY: &str = r#"
        SELECT
            CAST(SUM(CASE WHEN status = 'in_progress' THEN 1 ELSE 0 END) AS BIGINT)
                AS current_wip,
            CAST(SUM(CASE
                WHEN status IN ('open', 'in_progress') THEN effort
                ELSE NULL
            END) AS BIGINT) AS in_flight_points,
            CAST(SUM(CASE
                WHEN status = 'done' AND updated_at >= NOW() - INTERVAL ? DAY
                THEN 1 ELSE 0
            END) AS BIGINT) AS recent_done_count,
            CAST(SUM(CASE
                WHEN status IN ('open', 'in_progress')
                  AND TIMESTAMPDIFF(SECOND,
                      COALESCE(
                          (SELECT MAX(e.occurred_at)
                           FROM issue_events e
                           WHERE e.issue_id = issues.id
                             AND e.event_type = 'status_changed'),
                          updated_at
                      ),
                      NOW()
                  ) / 86400.0 >= ?
                THEN 1 ELSE 0
            END) AS BIGINT) AS long_stale_count
        FROM issues
        WHERE assignee_id = ? AND project_id = ?
        "#;
    // `SUP-002`: see the identically-shaped query's own comment in
    // [`for_user_global`] above -- `SUM` over zero matching rows is
    // `NULL` on every backend, not only PostgreSQL.
    #[cfg(any(feature = "sqlite", feature = "postgres"))]
    let row: (Option<i64>, Option<i64>, Option<i64>, Option<i64>) =
        sqlx::query_as(&crate::dialect::sql(WIP_QUERY))
            .bind(format!("-{} days", PERSONAL_ACTIVITY_WINDOW_DAYS))
            .bind(PERSONAL_ACTIVITY_WINDOW_DAYS)
            .bind(user_id.as_str())
            .bind(project_id)
            .fetch_one(pool)
            .await?;
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    let row: (Option<i64>, Option<i64>, Option<i64>, Option<i64>) =
        sqlx::query_as(&crate::dialect::sql(WIP_QUERY))
            .bind(PERSONAL_ACTIVITY_WINDOW_DAYS)
            .bind(PERSONAL_ACTIVITY_WINDOW_DAYS)
            .bind(user_id.as_str())
            .bind(project_id)
            .fetch_one(pool)
            .await?;

    let (current_wip, in_flight_points, recent_done_count, long_stale_count) = row;

    // Event-aware estimation skew. Window is 4× the activity
    // window (i.e., ~8 weeks) so we have enough completed issues
    // to fit a meaningful average.
    let skew = active_estimation_skew(
        pool,
        user_id,
        Some(project_id),
        PERSONAL_ACTIVITY_WINDOW_DAYS * 4,
    )
    .await?;

    Ok(Some(PersonalMetrics {
        user_id: user_id.as_str().to_string(),
        display_name,
        effective_wip_limit,
        current_wip: current_wip.unwrap_or(0),
        in_flight_points: in_flight_points.unwrap_or(0),
        capacity_points,
        recent_done_count: recent_done_count.unwrap_or(0),
        long_stale_count: long_stale_count.unwrap_or(0),
        estimation_skew_days_per_point: skew,
    }))
}

/// Compute personal metrics for `user_id` aggregated across all
/// projects they are part of (today: own).
///
/// The `/me` page uses this to give a global view rather than one
/// scoped to a single project. Returns `None` if the user does
/// not exist.
///
/// `PRIV-003`: takes [`SubjectId`] — `/me`'s handler derives one from its
/// `RequesterId` (a requester is always the subject of their own data),
/// and the snapshot job's comes from `user_metrics_snapshots::
/// users_with_active_assignments`, the other legitimate source.
pub async fn for_user_global(
    pool: &Pool,
    user_id: &SubjectId,
) -> StorageResult<Option<PersonalMetrics>> {
    let user_row: Option<(String, Option<i64>)> = sqlx::query_as(&crate::dialect::sql(
        r#"
        SELECT u.display_name, u.wip_limit
        FROM users u
        WHERE u.id = ?
        "#,
    ))
    .bind(user_id.as_str())
    .fetch_optional(pool)
    .await?;

    let Some((display_name, user_wip_limit)) = user_row else {
        return Ok(None);
    };

    // Today's effective capacity. See `for_user_in_project` above.
    let capacity_points = crate::user_capacities::effective_for_user(pool, user_id).await?;

    // Global WIP limit ignores per-project defaults; per-project
    // defaults don't compose into a global cap.
    let effective_wip_limit = user_wip_limit.unwrap_or(DEFAULT_WIP_LIMIT);

    // `PG-004` §3: the same pair of equivalences as
    // `for_user_in_project`'s own identically-shaped query above.
    #[cfg(feature = "sqlite")]
    const WIP_QUERY: &str = r#"
        SELECT
            SUM(CASE WHEN status = 'in_progress' THEN 1 ELSE 0 END)
                AS current_wip,
            SUM(CASE
                WHEN status IN ('open', 'in_progress') THEN effort
                ELSE NULL
            END) AS in_flight_points,
            SUM(CASE
                WHEN status = 'done' AND updated_at >= datetime('now', ?)
                THEN 1 ELSE 0
            END) AS recent_done_count,
            SUM(CASE
                WHEN status IN ('open', 'in_progress')
                  AND julianday('now') - julianday(
                      COALESCE(
                          (SELECT MAX(e.occurred_at)
                           FROM issue_events e
                           WHERE e.issue_id = issues.id
                             AND e.event_type = 'status_changed'),
                          updated_at
                      )
                  ) >= ?
                THEN 1 ELSE 0
            END) AS long_stale_count
        FROM issues
        WHERE assignee_id = ?
        "#;
    #[cfg(all(feature = "postgres", not(feature = "sqlite")))]
    const WIP_QUERY: &str = r#"
        SELECT
            SUM(CASE WHEN status = 'in_progress' THEN 1 ELSE 0 END)
                AS current_wip,
            CAST(SUM(CASE
                WHEN status IN ('open', 'in_progress') THEN effort
                ELSE NULL
            END) AS BIGINT) AS in_flight_points,
            SUM(CASE
                WHEN status = 'done' AND updated_at >= now() + $1::interval
                THEN 1 ELSE 0
            END) AS recent_done_count,
            SUM(CASE
                WHEN status IN ('open', 'in_progress')
                  -- `PG-004`: deliberately **not** cast to `double
                  -- precision`, unlike the same formula in
                  -- `issue_events`, `project_health` and `user_burnout`.
                  -- `EXTRACT(EPOCH FROM …)` returns `NUMERIC` on
                  -- PostgreSQL whatever its argument's type, and those
                  -- three select the result into a column `sqlx`
                  -- decodes as `f64`, which fails without the cast
                  -- (`ColumnDecode`, caught by CI's real server, never
                  -- by a local gate). Here it is only ever compared
                  -- inside this `AND`, never decoded into a Rust type,
                  -- and PostgreSQL resolves the numeric/float
                  -- comparison itself. **If this expression ever moves
                  -- into a select list, it needs the cast.**
                  AND EXTRACT(EPOCH FROM (now() -
                      COALESCE(
                          (SELECT MAX(e.occurred_at)
                           FROM issue_events e
                           WHERE e.issue_id = issues.id
                             AND e.event_type = 'status_changed'),
                          updated_at
                      )
                  )) / 86400.0 >= $2
                THEN 1 ELSE 0
            END) AS long_stale_count
        FROM issues
        WHERE assignee_id = $3
        "#;
    // MariaDB's own body (`MDB-001`) -- same reasoning as
    // [`for_user_in_project`]'s own identically-shaped query above.
    // Same `CAST(… AS BIGINT)` reasoning as
    // [`for_user_in_project`]'s own identically-shaped query above.
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    const WIP_QUERY: &str = r#"
        SELECT
            CAST(SUM(CASE WHEN status = 'in_progress' THEN 1 ELSE 0 END) AS BIGINT)
                AS current_wip,
            CAST(SUM(CASE
                WHEN status IN ('open', 'in_progress') THEN effort
                ELSE NULL
            END) AS BIGINT) AS in_flight_points,
            CAST(SUM(CASE
                WHEN status = 'done' AND updated_at >= NOW() - INTERVAL ? DAY
                THEN 1 ELSE 0
            END) AS BIGINT) AS recent_done_count,
            CAST(SUM(CASE
                WHEN status IN ('open', 'in_progress')
                  AND TIMESTAMPDIFF(SECOND,
                      COALESCE(
                          (SELECT MAX(e.occurred_at)
                           FROM issue_events e
                           WHERE e.issue_id = issues.id
                             AND e.event_type = 'status_changed'),
                          updated_at
                      ),
                      NOW()
                  ) / 86400.0 >= ?
                THEN 1 ELSE 0
            END) AS BIGINT) AS long_stale_count
        FROM issues
        WHERE assignee_id = ?
        "#;
    // `SUP-002`: all four columns are `SUM(...)` over `issues` rows
    // scoped to this user, and `SUM` over zero matching rows is SQL
    // `NULL` on every backend -- a user with no in-progress, no
    // recently-done and no long-stale issues hits this on their very
    // first visit. Decoded as `Option<i64>` and defaulted to 0 for
    // that reason, not a backend difference: `sqlx-sqlite` happened
    // to decode a `NULL` into a plain `i64` here regardless, which
    // masked the same defect `in_flight_points` (below) was already
    // written to expect.
    //
    // `$1`/`$2`/`$3` here are three distinct, ascending, non-repeated
    // numbers -- found and fixed within `DIA-005` itself, not a
    // pre-existing defect: an earlier pass in this same unit had
    // collapsed `$1` and `$2` onto one shared number, reasoning (as
    // if) they were "the same window-days value reused", when the
    // interval cast and the `>=` numeric comparison need two
    // different parameter types for that value and so need two
    // separate bind calls, not one shared across two marks. A real
    // `postgres:17` server rejects the collapsed form with `42846`,
    // "cannot cast type bigint to interval" -- PostgreSQL infers one
    // type per parameter number from every place it is used, and a
    // `bigint` use and an `interval`-cast use cannot share one.
    #[cfg(any(feature = "sqlite", feature = "postgres"))]
    let row: (Option<i64>, Option<i64>, Option<i64>, Option<i64>) =
        sqlx::query_as(&crate::dialect::sql(WIP_QUERY))
            .bind(format!("-{} days", PERSONAL_ACTIVITY_WINDOW_DAYS))
            .bind(PERSONAL_ACTIVITY_WINDOW_DAYS)
            .bind(user_id.as_str())
            .fetch_one(pool)
            .await?;
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    let row: (Option<i64>, Option<i64>, Option<i64>, Option<i64>) =
        sqlx::query_as(&crate::dialect::sql(WIP_QUERY))
            .bind(PERSONAL_ACTIVITY_WINDOW_DAYS)
            .bind(PERSONAL_ACTIVITY_WINDOW_DAYS)
            .bind(user_id.as_str())
            .fetch_one(pool)
            .await?;

    let (current_wip, in_flight_points, recent_done_count, long_stale_count) = row;

    let skew =
        active_estimation_skew(pool, user_id, None, PERSONAL_ACTIVITY_WINDOW_DAYS * 4).await?;

    Ok(Some(PersonalMetrics {
        user_id: user_id.as_str().to_string(),
        display_name,
        effective_wip_limit,
        current_wip: current_wip.unwrap_or(0),
        in_flight_points: in_flight_points.unwrap_or(0),
        capacity_points,
        recent_done_count: recent_done_count.unwrap_or(0),
        long_stale_count: long_stale_count.unwrap_or(0),
        estimation_skew_days_per_point: skew,
    }))
}
