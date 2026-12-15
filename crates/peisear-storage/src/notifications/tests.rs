use super::*;

use peisear_auth::jwt;

/// A fresh, fully-migrated database — same shape as
/// [`crate::issue_comments`]'s own fixture of the same name; not
/// shared with it (no test-support module exists in this crate to
/// share it from) so this file duplicates it rather than invent one.
#[cfg(all(test, feature = "sqlite"))]
async fn migrated_pool() -> (Pool, std::path::PathBuf) {
    let path =
        std::env::temp_dir().join(format!("peisear-notif-rfc039-{}.db", uuid::Uuid::new_v4()));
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

async fn seed_user(pool: &Pool, id: &str) {
    crate::users::insert(pool, id, &format!("{id}@example.test"), "x", "U")
        .await
        .expect("seed user");
}

/// `PRIV-002`/`PRIV-003`: the only two legitimate ways to mint a
/// [`SubjectId`] are `From<&RequesterId>` and this module's own
/// enumeration query — a test exercising `insert`/`update_dispatched_via`
/// goes through the real `RequesterId` path, the same as
/// `peisear-notify`'s own `dispatch_integration.rs` does, rather than
/// inventing a bypass.
const TEST_JWT_SECRET: &str = "test-jwt-secret-must-not-be-used-in-production";

fn test_requester_id(user_id: &str) -> peisear_auth::jwt::RequesterId {
    let token = jwt::issue(user_id, "unused@example.test", 0, TEST_JWT_SECRET).unwrap();
    jwt::verify(&token, TEST_JWT_SECRET).unwrap().0
}

fn test_subject_id(user_id: &str) -> SubjectId {
    SubjectId::from(&test_requester_id(user_id))
}

#[tokio::test]
async fn update_dispatched_via_overwrites_with_the_full_new_list() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;

    let id = insert(
        &pool,
        &test_subject_id("u"),
        NewNotification {
            kind: "burnout_overload",
            severity: Severity::Watch,
            title: "t",
            body: "b",
            payload_json: None,
            dispatched_via: &["in_app"],
        },
    )
    .await
    .expect("insert");

    update_dispatched_via(&pool, &id, &["in_app", "email"])
        .await
        .expect("update_dispatched_via");

    let rows = recent_for_user(&pool, &test_requester_id("u"), 10)
        .await
        .expect("recent_for_user");
    assert_eq!(rows.len(), 1, "expected exactly one row, got {rows:?}");
    assert_eq!(
        rows[0].dispatched_via,
        vec!["in_app".to_string(), "email".to_string()],
        "update_dispatched_via must overwrite with the full new list"
    );

    pool.close().await;
    cleanup(&db);
}

/// `RFC 039 §6.4`: a notification whose only channel is email (no
/// `in_app`) inserts with an empty `dispatched_via`, not a one-element
/// list carrying a channel that hasn't sent yet. Confirms the empty
/// starting point round-trips correctly once email does complete.
#[tokio::test]
async fn update_dispatched_via_from_empty_sets_the_first_channel() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;

    let id = insert(
        &pool,
        &test_subject_id("u"),
        NewNotification {
            kind: "burnout_overload",
            severity: Severity::Watch,
            title: "t",
            body: "b",
            payload_json: None,
            dispatched_via: &[],
        },
    )
    .await
    .expect("insert");

    let rows = recent_for_user(&pool, &test_requester_id("u"), 10)
        .await
        .expect("recent_for_user");
    assert_eq!(
        rows[0].dispatched_via,
        Vec::<String>::new(),
        "nothing delivered synchronously yet"
    );

    update_dispatched_via(&pool, &id, &["email"])
        .await
        .expect("update_dispatched_via");

    let rows = recent_for_user(&pool, &test_requester_id("u"), 10)
        .await
        .expect("recent_for_user");
    assert_eq!(rows[0].dispatched_via, vec!["email".to_string()]);

    pool.close().await;
    cleanup(&db);
}
