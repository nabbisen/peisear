//! A conversation on an issue, `RFC 034` ("What changed, who, and
//! never why") §5. See `migrations/0026_issue_comments.sql` for the
//! schema, and `migrations/0027_issue_comment_question_state.sql`
//! (`RFC 050`) for the one column added since.
//!
//! Deliberately not recorded in `issue_events` — every production
//! read of that table filters `event_type = 'status_changed'`
//! (`RFC 034` §3), so a comment's own row here is the only place
//! this fact exists. **Deleting a comment deletes the record of
//! it**: there is no tombstone, no `edited_at`, nothing else that
//! remembers a comment existed once its row is gone.
//!
//! Eight functions: [`insert`], [`list_for_issue`], [`find_own`]
//! (added by `COM-003`), [`set_question_state`] (added by
//! `QST-001`), [`ask`], [`answer`], [`withdraw`] (`RFC 050` D4's
//! three named transitions, added by `QST-002`), [`delete`] (scoped
//! by `issue_id` too, as of `COM-003`).

use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{Pool, StorageError, StorageResult};

/// One comment on an issue, with its author's display name already
/// joined in -- `COM-002` round 2: where this codebase needs rows
/// plus a user's display name, it joins `users` in SQL rather than a
/// per-row lookup in the web layer (`issues::list_assignee_candidates`,
/// `issues::project_workload`, `personal_metrics::{...}` are the
/// existing sites), especially on a table `RFC 034` §4.3 says grows
/// without bound.
#[derive(Debug, Clone, FromRow)]
pub struct IssueComment {
    pub id: String,
    pub issue_id: String,
    pub author_id: String,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub author_display_name: String,
    /// `NULL` means this comment is not a question (`RFC 050` D7).
    /// `"asked"`, `"answered"` or `"withdrawn"` otherwise, enforced by
    /// `migrations/0027_issue_comment_question_state.sql`'s own
    /// `CHECK`. Plain `String`, not a typed enum, the same choice
    /// this crate already makes for `teams::TeamRoleRow`'s `role` —
    /// the vocabulary is this column's `CHECK` constraint's to own,
    /// and a typed enum belongs to whichever later unit first needs
    /// to act on the value rather than just carry it.
    pub question_state: Option<String>,
}

/// Insert a new comment. Returns the new id.
///
/// No `updated_at` stamp on the issue, and no `Guarded` return:
/// `RFC 034` §5.3 decides a comment must not
/// advance `issues.updated_at`, the issue's optimistic-lock token —
/// a new comment row cannot conflict with a stale read of the issue,
/// so there is no lock surface here to guard.
pub async fn insert(
    pool: &Pool,
    issue_id: &str,
    author_id: &str,
    body: &str,
) -> StorageResult<String> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(&crate::dialect::sql(
        r#"
        INSERT INTO issue_comments (id, issue_id, author_id, body)
        VALUES (?, ?, ?, ?)
        "#,
    ))
    .bind(&id)
    .bind(issue_id)
    .bind(author_id)
    .bind(body)
    .execute(pool)
    .await?;
    Ok(id)
}

/// All comments on an issue, oldest first — `RFC 034` §5.2's read
/// order, served by `idx_issue_comments_issue`. `c.rowid` breaks a
/// same-millisecond tie on `created_at` deterministically; see
/// `migrations-postgres/0026_issue_comments.sql`'s own comment for
/// why the column exists on the two non-SQLite backends. The `JOIN`
/// cannot drop a row: `author_id` is `NOT NULL REFERENCES users(id)
/// ON DELETE CASCADE` (`COM-001`'s own property, measured against a
/// real MariaDB server), so every comment's author row still exists.
pub async fn list_for_issue(pool: &Pool, issue_id: &str) -> StorageResult<Vec<IssueComment>> {
    let rows = sqlx::query_as::<_, IssueComment>(&crate::dialect::sql(
        r#"
        SELECT c.id, c.issue_id, c.author_id, c.body, c.created_at,
               c.question_state,
               u.display_name AS author_display_name
        FROM issue_comments c JOIN users u ON u.id = c.author_id
        WHERE c.issue_id = ?
        ORDER BY c.created_at, c.rowid
        "#,
    ))
    .bind(issue_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// `COM-003`: the one comment, scoped to the issue it is claimed to
/// be on and to the actor asking for it — the same three-key shape
/// [`delete`] below uses, as a `SELECT` rather than a `DELETE`. A
/// non-author, or a comment on a different issue than the URL names,
/// gets `NotFound`, not a row that would let the handler compare and
/// refuse: `COM-001`'s own convention (scope in SQL, not in the
/// handler) applies here as much as it does to deletion itself.
pub async fn find_own(
    pool: &Pool,
    id: &str,
    issue_id: &str,
    author_id: &str,
) -> StorageResult<IssueComment> {
    let row = sqlx::query_as::<_, IssueComment>(&crate::dialect::sql(
        r#"
        SELECT c.id, c.issue_id, c.author_id, c.body, c.created_at,
               c.question_state,
               u.display_name AS author_display_name
        FROM issue_comments c JOIN users u ON u.id = c.author_id
        WHERE c.id = ? AND c.issue_id = ? AND c.author_id = ?
        "#,
    ))
    .bind(id)
    .bind(issue_id)
    .bind(author_id)
    .fetch_optional(pool)
    .await?;
    row.ok_or(StorageError::NotFound)
}

/// Set, clear, or change a comment's `question_state`
/// (`migrations/0027_issue_comment_question_state.sql`). `state`
/// is written as given and not validated here beyond what the
/// column's own `CHECK` enforces — this function is the raw column
/// setter `QST-001` adds so the column can be written at all; the
/// three named operations (`RFC 050` D4's *ask*, *answer*,
/// *withdraw*) and the permission rule that decides who may call
/// each one (`RFC 034` §2.2) are `QST-002`'s own scope, not
/// duplicated here. Scoped to `id` and `issue_id` only, unlike
/// [`delete`]'s author scoping: which actor may make which
/// transition is exactly the question `QST-002` answers, so this
/// function does not guess at it by adding an `author_id` constraint
/// of its own.
pub async fn set_question_state(
    pool: &Pool,
    id: &str,
    issue_id: &str,
    state: Option<&str>,
) -> StorageResult<()> {
    let res = sqlx::query(&crate::dialect::sql(
        "UPDATE issue_comments SET question_state = ? WHERE id = ? AND issue_id = ?",
    ))
    .bind(state)
    .bind(id)
    .bind(issue_id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(StorageError::NotFound);
    }
    Ok(())
}

/// Guarded transition shared by [`answer`] and [`withdraw`]: writes
/// `to` only when the row's current `question_state` is exactly
/// `from`, in one statement, so a stale read between fetch and write
/// cannot race itself into an invalid transition. `rows_affected() ==
/// 0` means either the id/issue pair does not exist or the comment is
/// not currently in `from`'s state, and both read as `NotFound` for
/// the same reason [`delete`]'s own concealment does: the caller
/// learns nothing about which case it was.
async fn transition(
    pool: &Pool,
    id: &str,
    issue_id: &str,
    from: &str,
    to: &str,
) -> StorageResult<()> {
    let res = sqlx::query(&crate::dialect::sql(
        "UPDATE issue_comments SET question_state = ? \
         WHERE id = ? AND issue_id = ? AND question_state = ?",
    ))
    .bind(to)
    .bind(id)
    .bind(issue_id)
    .bind(from)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(StorageError::NotFound);
    }
    Ok(())
}

/// `RFC 050` D4's first transition: a freshly inserted comment (whose
/// `question_state` is `NULL`, [`insert`]'s own invariant) becomes
/// **asked**. `QST-002`'s own named operation, built on
/// [`set_question_state`]'s column rather than duplicating it.
pub async fn ask(pool: &Pool, id: &str, issue_id: &str) -> StorageResult<()> {
    let res = sqlx::query(&crate::dialect::sql(
        "UPDATE issue_comments SET question_state = 'asked' \
         WHERE id = ? AND issue_id = ? AND question_state IS NULL",
    ))
    .bind(id)
    .bind(issue_id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(StorageError::NotFound);
    }
    Ok(())
}

/// `RFC 050` D4: an **asked** question becomes **answered**. Only
/// from `asked` — an already-answered or already-withdrawn question,
/// or a comment that was never a question, is refused with the same
/// `NotFound` [`transition`] gives either case, never inferred from
/// anything but the explicit action this call itself is.
pub async fn answer(pool: &Pool, id: &str, issue_id: &str) -> StorageResult<()> {
    transition(pool, id, issue_id, "asked", "answered").await
}

/// `RFC 050` D4: an **asked** question becomes **withdrawn**. Same
/// guard as [`answer`], the other of the two explicit transitions out
/// of `asked`.
pub async fn withdraw(pool: &Pool, id: &str, issue_id: &str) -> StorageResult<()> {
    transition(pool, id, issue_id, "asked", "withdrawn").await
}

/// Delete a comment, scoped to its author and to the issue it is
/// claimed to be on.
///
/// `WHERE id = ? AND issue_id = ? AND author_id = ?` is the
/// authorisation, modeled on [`crate::projects::delete_guarded`]'s
/// `WHERE id = ? AND owner_id = ?` idiom: a non-author's attempt to
/// delete someone else's comment, or an author's attempt through a
/// URL naming the wrong issue, affects zero rows, and
/// `rows_affected() == 0 -> NotFound` reports "no such comment for
/// you here" rather than a refusal that would confirm the comment
/// exists. `issue_id` joined `COM-003`: a comment id is already
/// globally unique, so this does not change which row can be
/// deleted, only that the URL's own `{issue_id}` segment is no
/// longer decorative.
pub async fn delete(pool: &Pool, id: &str, issue_id: &str, author_id: &str) -> StorageResult<()> {
    let res = sqlx::query(&crate::dialect::sql(
        "DELETE FROM issue_comments WHERE id = ? AND issue_id = ? AND author_id = ?",
    ))
    .bind(id)
    .bind(issue_id)
    .bind(author_id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(StorageError::NotFound);
    }
    Ok(())
}

/// A fresh, fully-migrated database — same shape as
/// [`crate::optimistic_lock_guards`]'s own fixture of the same name;
/// not shared with it (no test-support module exists in this crate
/// to share it from) so this file duplicates it rather than invent
/// one.
#[cfg(all(test, feature = "sqlite"))]
async fn migrated_pool() -> (Pool, std::path::PathBuf) {
    let path = std::env::temp_dir().join(format!("peisear-com001-{}.db", uuid::Uuid::new_v4()));
    let url = format!("sqlite://{}", path.display());
    let pool = crate::pool::connect(&url).await.expect("connect");
    crate::pool::migrate(&pool).await.expect("migrate");
    (pool, path)
}

#[cfg(all(test, feature = "postgres", not(feature = "sqlite")))]
async fn migrated_pool() -> (Pool, crate::pool::TestDatabase) {
    let test_database = crate::pool::connect_isolated_test_database().await;
    let pool = test_database.pool().clone();
    (pool, test_database)
}

#[cfg(all(
    test,
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
async fn migrated_pool() -> (Pool, crate::pool::TestDatabase) {
    let test_database = crate::pool::connect_isolated_test_database().await;
    let pool = test_database.pool().clone();
    (pool, test_database)
}

#[cfg(all(test, feature = "sqlite"))]
fn cleanup(path: &std::path::Path) {
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
}

#[cfg(all(test, feature = "postgres", not(feature = "sqlite")))]
fn cleanup(_db: &crate::pool::TestDatabase) {}

#[cfg(all(
    test,
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
fn cleanup(_db: &crate::pool::TestDatabase) {}

#[cfg(test)]
async fn seed_user(pool: &Pool, id: &str) {
    crate::users::insert(pool, id, &format!("{id}@example.test"), "x", "U")
        .await
        .expect("seed user");
}

#[cfg(test)]
async fn seed_project(pool: &Pool, id: &str, owner_id: &str) {
    crate::projects::insert(pool, id, owner_id, "P", "", None)
        .await
        .expect("seed project");
}

#[cfg(test)]
async fn seed_issue(pool: &Pool, id: &str, project_id: &str, author_id: &str) {
    use peisear_core::{IssueStatus, Priority};
    crate::issues::insert(
        pool,
        id,
        project_id,
        author_id,
        crate::issues::IssueFields {
            title: "I",
            description: "",
            status: IssueStatus::Open,
            priority: Priority::Medium,
            effort: None,
            assignee_id: None,
            planned_start_at: None,
            planned_end_at: None,
        },
    )
    .await
    .expect("seed issue");
}

#[cfg(test)]
mod tests;
