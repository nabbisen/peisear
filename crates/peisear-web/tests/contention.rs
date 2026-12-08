//! `ISO-003` (`RFC 031` `§6`) — contention has one answer.
//!
//! Drives a *real* contention failure to exhaustion through the real
//! HTTP layer: a raw connection holds the exact lock
//! `update_capacity`'s own `user_capacities::update_guarded` needs,
//! a real HTTP request then blocks on it for the full lock/busy
//! timeout `begin_guarded` sets (`ISO-001`, `5s`), and the test
//! asserts the response is `503` with `Retry-After` — not a unit
//! test over `peisear_storage::dialect::is_contention` alone.

mod common;

use axum::http::StatusCode;
use common::auth::{TestUser, register_and_login};
use common::server::TestApp;

/// Seed a capacity row and read its `updated_at`, RFC3339-formatted
/// — the same two steps every optimistic-lock test in
/// `optimistic_lock.rs` performs before its own first write.
async fn create_capacity_row_and_stamp(app: &TestApp, user_id: &str) -> (String, String) {
    let row_id = peisear_storage::user_capacities::insert(
        &app.db,
        &common::auth::requester_id_for(user_id),
        5,
        None,
        None,
        None,
    )
    .await
    .expect("insert capacity row");
    let (updated_at,): (chrono::DateTime<chrono::Utc>,) = sqlx::query_as(
        &peisear_storage::dialect::sql(r#"SELECT updated_at FROM user_capacities WHERE id = ?1"#),
    )
    .bind(&row_id)
    .fetch_one(&app.db)
    .await
    .expect("read capacity updated_at");
    (row_id, updated_at.to_rfc3339())
}

/// Acquire a raw connection from the same pool the app uses, open a
/// transaction on it by hand (raw SQL, not `sqlx::Pool::begin` — the
/// SQLite body needs `BEGIN IMMEDIATE`, which `Transaction::begin`
/// has no way to ask for), and take exactly the lock
/// `user_capacities::update_guarded`'s own `lock_user_capacity_scope`
/// would also need for this `user_id`. Held open (no commit, no
/// rollback) until the caller explicitly rolls it back. `ISO-003`'s
/// own measurement (see `dialect.rs`'s `is_contention` doc comments)
/// is what each body below replays.
#[cfg(feature = "sqlite")]
async fn hold_the_competing_lock(
    app: &TestApp,
    _user_id: &str,
) -> sqlx::pool::PoolConnection<sqlx::Sqlite> {
    // SQLite has no per-row lock to take; a `BEGIN IMMEDIATE` holds
    // the one write lock the whole database has, which is what
    // `update_guarded`'s own write will also need.
    let mut conn = app.db.acquire().await.expect("acquire raw connection");
    sqlx::query("BEGIN IMMEDIATE")
        .execute(&mut *conn)
        .await
        .expect("begin immediate");
    conn
}

#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
async fn hold_the_competing_lock(
    app: &TestApp,
    user_id: &str,
) -> sqlx::pool::PoolConnection<sqlx::Postgres> {
    // The same advisory lock `lock_user_capacity_scope`'s own
    // PostgreSQL body takes: `CLASSID = 1`, keyed by `hashtext(user_id)`.
    let mut conn = app.db.acquire().await.expect("acquire raw connection");
    sqlx::query("BEGIN")
        .execute(&mut *conn)
        .await
        .expect("begin");
    sqlx::query("SELECT pg_advisory_xact_lock(1, hashtext($1))")
        .bind(user_id)
        .execute(&mut *conn)
        .await
        .expect("take the advisory lock");
    conn
}

#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
async fn hold_the_competing_lock(
    app: &TestApp,
    user_id: &str,
) -> sqlx::pool::PoolConnection<sqlx::MySql> {
    // The same row lock `lock_user_capacity_scope`'s own MariaDB
    // body takes: `SELECT ... FOR UPDATE` on this user's own row.
    let mut conn = app.db.acquire().await.expect("acquire raw connection");
    sqlx::query("BEGIN")
        .execute(&mut *conn)
        .await
        .expect("begin");
    sqlx::query("SELECT 1 FROM users WHERE id = ? FOR UPDATE")
        .bind(user_id)
        .execute(&mut *conn)
        .await
        .expect("lock the user row");
    conn
}

/// `ISO-003 §3` item 1: real contention, driven to exhaustion,
/// through the real HTTP layer.
#[tokio::test]
async fn contention_on_a_real_write_answers_503_with_retry_after() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let (row_id, t0) = create_capacity_row_and_stamp(&app, &user_id).await;

    // Hold the lock `update_capacity`'s own storage call needs,
    // *before* firing the HTTP request that will contend for it.
    let mut held = hold_the_competing_lock(&app, &user_id).await;

    let url = format!("/settings/capacity/{row_id}");
    let resp = app
        .server
        .post(&url)
        .form(&[
            ("points", "9"),
            ("period_start", ""),
            ("period_end", ""),
            ("note", ""),
            ("client_updated_at", t0.as_str()),
        ])
        .await;

    assert_eq!(
        resp.status_code(),
        StatusCode::SERVICE_UNAVAILABLE,
        "a lock/busy timeout exhausted by a real concurrent writer must answer 503, got {} \
         (body: {})",
        resp.status_code(),
        resp.text()
    );
    let retry_after = resp
        .header(axum::http::header::RETRY_AFTER.as_str())
        .to_str()
        .expect("Retry-After header value is ASCII")
        .to_string();
    assert_eq!(
        retry_after,
        peisear_web::error::CONTENTION_RETRY_AFTER_SECS.to_string(),
        "Retry-After must carry the one value this unit chose, not an arbitrary one"
    );

    // Release the lock explicitly rather than letting `TestApp`'s
    // drop race the pool's own cleanup.
    sqlx::query("ROLLBACK")
        .execute(&mut *held)
        .await
        .expect("rollback the held lock");
}

/// `ISO-003 §3` item 2: a genuine database failure — not contention
/// — must still be a 500, not swept into the new 503 by too broad a
/// classifier. A capacity row naming a `user_id` that was never
/// created trips the real `FOREIGN KEY` the schema enforces: a real
/// `StorageError::Database`, not a lock/busy timeout. Checked at both
/// boundaries this unit touches: `is_contention` itself returns
/// `false` for it, and `AppError::from` still maps it to `500`, not
/// the new `503`.
#[tokio::test]
async fn a_genuine_database_failure_is_still_500_not_503() {
    let app = TestApp::spawn().await;

    let nonexistent_user = common::auth::requester_id_for("user-that-does-not-exist");
    let direct =
        peisear_storage::user_capacities::insert(&app.db, &nonexistent_user, 5, None, None, None)
            .await;
    let peisear_storage::StorageError::Database(inner) =
        direct.expect_err("a foreign-key violation must be refused")
    else {
        panic!("expected a genuine Database-shaped StorageError, got a different variant");
    };
    assert!(
        !peisear_storage::dialect::is_contention(&inner),
        "a foreign-key violation must not be misclassified as contention: {inner}"
    );
    let app_error: peisear_web::error::AppError =
        peisear_storage::StorageError::Database(inner).into();
    assert_eq!(
        app_error.status(),
        StatusCode::INTERNAL_SERVER_ERROR,
        "a genuine database failure must still answer 500, not the new 503"
    );
}
