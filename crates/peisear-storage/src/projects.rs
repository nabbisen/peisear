//! Project table queries.

use chrono::{DateTime, Utc};
use peisear_core::Project;
use sqlx::FromRow;

use crate::{Guarded, Pool, StorageError, StorageResult, zero_rows_outcome};

#[derive(FromRow)]
struct ProjectRow {
    id: String,
    owner_id: String,
    name: String,
    description: String,
    wip_limit_default: Option<i64>,
    team_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ProjectRow> for Project {
    fn from(r: ProjectRow) -> Self {
        Project {
            id: r.id,
            owner_id: r.owner_id,
            name: r.name,
            description: r.description,
            wip_limit_default: r.wip_limit_default,
            team_id: r.team_id,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

pub async fn list_for_user(pool: &Pool, user_id: &str) -> StorageResult<Vec<Project>> {
    // Returns the user's *personal* (team_id IS NULL) projects
    // plus team projects of any team they belong to.
    // Personal project ownership is unchanged by 0.14.0:
    // `owner_id = user_id`. Team projects are reached via the
    // membership join below.
    //
    // `SUP-002`: no `DISTINCT` -- `team_memberships`'s own
    // `PRIMARY KEY (team_id, user_id)` means the join below matches
    // at most one row per `p.team_id` for a fixed `user_id`, so this
    // can never duplicate a project row; `DISTINCT` was never load-bearing,
    // only incompatible with the `ORDER BY` below once `rowid` became
    // a real column rather than SQLite's implicit one (`0023`) --
    // PostgreSQL requires every `SELECT DISTINCT`'s own `ORDER BY`
    // expression to appear in the select list, and `rowid` does not.
    let rows = sqlx::query_as::<_, ProjectRow>(&crate::dialect::sql(
        r#"
        SELECT p.id, p.owner_id, p.name, p.description,
            p.wip_limit_default, p.team_id, p.created_at, p.updated_at
        FROM projects p
        LEFT JOIN team_memberships m
               ON m.team_id = p.team_id AND m.user_id = ?
        WHERE
            (p.team_id IS NULL AND p.owner_id = ?)
         OR (p.team_id IS NOT NULL AND m.user_id = ?)
        ORDER BY p.updated_at DESC, p.rowid DESC
        "#,
    ))
    .bind(user_id)
    .bind(user_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// All projects belonging to a given team.
pub async fn list_for_team(pool: &Pool, team_id: &str) -> StorageResult<Vec<Project>> {
    let rows = sqlx::query_as::<_, ProjectRow>(&crate::dialect::sql(
        r#"
        SELECT id, owner_id, name, description,
            wip_limit_default, team_id, created_at, updated_at
        FROM projects
        WHERE team_id = ?
        ORDER BY updated_at DESC, rowid DESC
        "#,
    ))
    .bind(team_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn find_accessible(
    pool: &Pool,
    project_id: &str,
    user_id: &str,
) -> StorageResult<Project> {
    let row = sqlx::query_as::<_, ProjectRow>(&crate::dialect::sql(
        r#"
        SELECT p.id, p.owner_id, p.name, p.description,
            p.wip_limit_default, p.team_id, p.created_at, p.updated_at
        FROM projects p
        LEFT JOIN team_memberships m
               ON m.team_id = p.team_id AND m.user_id = ?
        WHERE p.id = ?
          AND (
                (p.team_id IS NULL AND p.owner_id = ?)
             OR (p.team_id IS NOT NULL AND m.user_id = ?)
          )
        "#,
    ))
    .bind(user_id)
    .bind(project_id)
    .bind(user_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    row.map(Into::into).ok_or(StorageError::NotFound)
}

pub async fn insert(
    pool: &Pool,
    id: &str,
    owner_id: &str,
    name: &str,
    description: &str,
    team_id: Option<&str>,
) -> StorageResult<()> {
    sqlx::query(&crate::dialect::sql(
        r#"
        INSERT INTO projects (id, owner_id, name, description, team_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
    ))
    .bind(id)
    .bind(owner_id)
    .bind(name)
    .bind(description)
    .bind(team_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update(
    pool: &Pool,
    id: &str,
    owner_id: &str,
    name: &str,
    description: &str,
) -> StorageResult<()> {
    update_guarded(pool, id, owner_id, name, description, None)
        .await
        .map(Guarded::unguarded)
}

/// [`update`], applied only if the project still carries `expected` as
/// its `updated_at` (`RACE-002`). The comparison is a predicate on the
/// one `UPDATE`, so it is atomic by construction: two saves holding one
/// stamp cannot both match, because the first moves it. The predicate
/// compares `julianday(...)` of both sides, which parses both text
/// forms this column holds (`CURRENT_TIMESTAMP`'s and the driver's
/// RFC 3339); `0017`'s `AFTER UPDATE ... WHEN OLD.updated_at =
/// NEW.updated_at` trigger runs *after* the row matched and does not
/// interfere.
pub async fn update_guarded(
    pool: &Pool,
    id: &str,
    owner_id: &str,
    name: &str,
    description: &str,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    let query = format!(
        r#"
        UPDATE projects
        SET name = ?, description = ?
        WHERE id = ? AND owner_id = ?
          AND (? IS NULL OR {})
        "#,
        crate::dialect::stale_guard(5)
    );
    let sql = crate::dialect::sql(&query);
    let res = sqlx::query(&sql)
        .bind(name)
        .bind(description)
        .bind(id)
        .bind(owner_id)
        .bind(expected)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return zero_rows_outcome(pool, "projects", id, Some(("owner_id", owner_id))).await;
    }
    Ok(Guarded::Written(()))
}

/// `WHERE owner_id = ?` is the authorisation, not a defensive extra:
/// a caller who names a project id they don't own affects zero rows,
/// and `rows_affected() == 0 → NotFound` turns that into "no such
/// project for you" — the concealment behaviour external design §9
/// asks for — rather than a distinguishable "found it, but you can't
/// touch it" response. A handler-level ownership check was once
/// added on top of this, on a misdiagnosis that this function
/// reported success on a zero-row delete; it does not, and the
/// handler check was reverted. This comment exists so the next
/// reader sees why the row count is deliberate before mistaking it
/// for a gap the same way.
pub async fn delete(pool: &Pool, id: &str, owner_id: &str) -> StorageResult<()> {
    delete_guarded(pool, id, owner_id, None)
        .await
        .map(Guarded::unguarded)
}

/// [`delete`], applied only if the project still carries `expected` as its
/// `updated_at` (`RACE-002`; see [`update_guarded`]). Zero rows is either
/// `NotFound` (gone, or not the caller's -- the concealment above) or
/// [`Guarded::Stale`] (present, and edited since the confirmation the
/// caller is acting on).
pub async fn delete_guarded(
    pool: &Pool,
    id: &str,
    owner_id: &str,
    expected: Option<DateTime<Utc>>,
) -> StorageResult<Guarded<()>> {
    let query = format!(
        r#"
        DELETE FROM projects
        WHERE id = ? AND owner_id = ?
          AND (? IS NULL OR {})
        "#,
        crate::dialect::stale_guard(3)
    );
    let sql = crate::dialect::sql(&query);
    let res = sqlx::query(&sql)
        .bind(id)
        .bind(owner_id)
        .bind(expected)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return zero_rows_outcome(pool, "projects", id, Some(("owner_id", owner_id))).await;
    }
    Ok(Guarded::Written(()))
}
