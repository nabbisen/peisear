//! Persisted history of project-level health metrics.
//!
//! A small, append-only table written by the background task in
//! `peisear`. The query layer here exposes:
//!
//! - [`insert`] for the writer (background task).
//! - [`recent_for_project`] for the trend reader (project detail
//!   page handler).
//! - [`projects_with_recent_issue_activity`] for the writer to
//!   pick which projects to snapshot.
//!
//! See `migrations/0007_metrics_snapshots.sql` for schema rationale.
//!
//! ## Future direction
//!
//! When per-user burnout indicators land (planned 0.10.0), this
//! table is *not* extended with per-user columns — a separate
//! `user_metrics_snapshots` table is the natural shape. The two
//! kinds of snapshot have different privacy boundaries (project
//! aggregates are visible to project members; per-user snapshots
//! are visible only to the user themselves and, eventually, to
//! managers / neutral observers). Keeping them in separate tables
//! keeps the access-control story clear.

use peisear_core::project_health::ProjectHealthRaw;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{Pool, StorageResult};

/// Raw `metrics_snapshots` row as returned by sqlx. Kept private
/// — the public API returns [`Snapshot`], which nests the raw
/// counters inside [`ProjectHealthRaw`] rather than exposing them
/// as a flat tuple.
#[derive(FromRow)]
struct SnapshotRow {
    total_issues: i64,
    done_issues: i64,
    oldest_in_flight_age_days: Option<i64>,
    recent_activity_count: i64,
    in_flight_issues: i64,
    top_assignee_in_flight_issues: i64,
    long_stale_in_flight_issues: i64,
    wip_violators: i64,
    active_assignees: i64,
    score_value: i64,
    captured_at: chrono::DateTime<chrono::Utc>,
}

impl From<SnapshotRow> for Snapshot {
    fn from(r: SnapshotRow) -> Self {
        Snapshot {
            raw: ProjectHealthRaw {
                total_issues: r.total_issues,
                done_issues: r.done_issues,
                oldest_in_flight_age_days: r.oldest_in_flight_age_days,
                recent_activity_count: r.recent_activity_count,
                in_flight_issues: r.in_flight_issues,
                top_assignee_in_flight_issues: r.top_assignee_in_flight_issues,
                long_stale_in_flight_issues: r.long_stale_in_flight_issues,
                wip_violators: r.wip_violators,
                active_assignees: r.active_assignees,
                // `HLT-001` (RFC 008 §1): a persisted snapshot is a
                // point-in-time *count*, not a live query result —
                // the `metrics_snapshots` table never stored which
                // issues produced these numbers, and the issues
                // themselves may since have changed status, been
                // reassigned, or been deleted. Reconstructing
                // membership here would assert something this
                // snapshot never captured, so it's left empty;
                // `ProjectHealthRaw::basis_for` is only meaningful
                // on a report from a live `for_project` call.
                ..Default::default()
            },
            score_value: r.score_value.clamp(0, 100) as u8,
            captured_at: r.captured_at,
        }
    }
}

/// One snapshot row, deserialised from storage. Same shape as
/// what the writer puts in.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub raw: ProjectHealthRaw,
    pub score_value: u8,
    pub captured_at: chrono::DateTime<chrono::Utc>,
}

/// Insert one snapshot row. Called by the background task.
pub async fn insert(
    pool: &Pool,
    project_id: &str,
    raw: &ProjectHealthRaw,
    score_value: u8,
) -> StorageResult<()> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(&crate::dialect::sql(
        r#"
        INSERT INTO metrics_snapshots (
            id, project_id,
            total_issues, done_issues, oldest_in_flight_age_days,
            recent_activity_count, in_flight_issues,
            top_assignee_in_flight_issues, long_stale_in_flight_issues,
            wip_violators, active_assignees,
            score_value
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    ))
    .bind(id)
    .bind(project_id)
    .bind(raw.total_issues)
    .bind(raw.done_issues)
    .bind(raw.oldest_in_flight_age_days)
    .bind(raw.recent_activity_count)
    .bind(raw.in_flight_issues)
    .bind(raw.top_assignee_in_flight_issues)
    .bind(raw.long_stale_in_flight_issues)
    .bind(raw.wip_violators)
    .bind(raw.active_assignees)
    .bind(score_value as i64)
    .execute(pool)
    .await?;
    Ok(())
}

/// Snapshots for `project_id` whose `captured_at` falls between
/// `min_days_ago` and `max_days_ago` before now (i.e., older than
/// `min_days_ago` and newer than `max_days_ago`). Ordered oldest →
/// newest.
///
/// The two-sided bound deliberately *excludes* the very-recent
/// past (`captured_at` ≥ now - min): if today's snapshot leaks
/// into the past baseline, the trend collapses to "current vs.
/// current" and never moves. The 7-14 day window gives a stable
/// median that reflects "how things were a week or so ago".
pub async fn recent_for_project(
    pool: &Pool,
    project_id: &str,
    min_days_ago: i64,
    max_days_ago: i64,
) -> StorageResult<Vec<Snapshot>> {
    // `PG-004` §3: the same `now() + ?N::interval` equivalence as
    // `user_burnout`'s own relative-time filters, applied twice (a
    // two-sided window) here.
    #[cfg(feature = "sqlite")]
    const QUERY: &str = r#"
        SELECT
            total_issues, done_issues, oldest_in_flight_age_days,
            recent_activity_count, in_flight_issues,
            top_assignee_in_flight_issues, long_stale_in_flight_issues,
            wip_violators, active_assignees,
            score_value, captured_at
        FROM metrics_snapshots
        WHERE project_id = ?
          AND captured_at <= datetime('now', ?)
          AND captured_at >= datetime('now', ?)
        ORDER BY captured_at ASC, rowid ASC
        "#;
    #[cfg(all(feature = "postgres", not(feature = "sqlite")))]
    const QUERY: &str = r#"
        SELECT
            total_issues, done_issues, oldest_in_flight_age_days,
            recent_activity_count, in_flight_issues,
            top_assignee_in_flight_issues, long_stale_in_flight_issues,
            wip_violators, active_assignees,
            score_value, captured_at
        FROM metrics_snapshots
        WHERE project_id = $1
          AND captured_at <= now() + $2::interval
          AND captured_at >= now() + $3::interval
        ORDER BY captured_at ASC, rowid ASC
        "#;
    // MariaDB has no equivalent of casting a bound text ("-7 days")
    // to an interval type (`MDB-001`); `NOW() - INTERVAL ? DAY`
    // takes the bound value as a plain integer day count instead,
    // confirmed directly as a prepared statement against a real
    // server.
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    const QUERY: &str = r#"
        SELECT
            total_issues, done_issues, oldest_in_flight_age_days,
            recent_activity_count, in_flight_issues,
            top_assignee_in_flight_issues, long_stale_in_flight_issues,
            wip_violators, active_assignees,
            score_value, captured_at
        FROM metrics_snapshots
        WHERE project_id = ?
          AND captured_at <= NOW() - INTERVAL ? DAY
          AND captured_at >= NOW() - INTERVAL ? DAY
        ORDER BY captured_at ASC, rowid ASC
        "#;
    #[cfg(any(feature = "sqlite", feature = "postgres"))]
    let rows = sqlx::query_as::<_, SnapshotRow>(&crate::dialect::sql(QUERY))
        .bind(project_id)
        .bind(format!("-{} days", min_days_ago))
        .bind(format!("-{} days", max_days_ago))
        .fetch_all(pool)
        .await?;
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    let rows = sqlx::query_as::<_, SnapshotRow>(&crate::dialect::sql(QUERY))
        .bind(project_id)
        .bind(min_days_ago)
        .bind(max_days_ago)
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().map(Snapshot::from).collect())
}

/// Project IDs with at least one issue ever, used by the
/// background task to decide where to write a snapshot. Empty
/// projects don't produce signal so we don't capture them — the
/// HealthStrip already hides itself for empty projects.
///
/// "Activity" here is loose on purpose: any issue means a project
/// is alive enough to track. A more aggressive filter (e.g.
/// "had a status_changed event in the past 30 days") could spare
/// some database writes but at the cost of incomplete trend lines
/// for projects that go quiet for a while. Keep it simple.
pub async fn projects_with_recent_issue_activity(pool: &Pool) -> StorageResult<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as(&crate::dialect::sql(
        r#"
        SELECT DISTINCT p.id
        FROM projects p
        WHERE EXISTS (
            SELECT 1 FROM issues i WHERE i.project_id = p.id
        )
        "#,
    ))
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}
