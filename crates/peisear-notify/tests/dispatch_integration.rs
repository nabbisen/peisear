//! Integration test for the notification dispatch pipeline
//! (peisear 0.16.0, Q5 = "env var diff verification").
//!
//! ## What this test covers
//!
//! - The end-to-end shape of the dispatch_loop: an event sent
//!   on the channel results in a `notifications` row written to
//!   the audit table.
//! - The Q4 graceful-degradation contract: when SMTP is *not*
//!   configured (`DispatchContext::smtp = None`), the email
//!   channel is skipped (not failed); the in-app channel still
//!   delivers; the audit row's `dispatched_via` records only
//!   the channels that actually succeeded.
//! - The Q4 graceful-degradation contract under failure: when
//!   SMTP is configured but unreachable (a synthetic invalid
//!   host that won't connect), the email channel fails at send
//!   time and `dispatched_via` doesn't include `email`. The
//!   in-app row is still recorded.
//!
//! ## What this test does NOT cover
//!
//! Real SMTP delivery on the wire. Per Q5, that's operator
//! territory — verifying it would require a docker mailpit
//! container in CI, which we explicitly chose to avoid.
//! End-to-end SMTP correctness is the operator's call when
//! they configure their own server.
//!
//! ## How the test forces a dispatch
//!
//! The test sets up a user with email-channel preferences for
//! one notification kind, sends a `DispatchEvent` directly
//! through the dispatch channel, and reads the resulting
//! `notifications` row. This bypasses the snapshot loop —
//! whose timing is irrelevant to dispatching correctness.

use std::time::Duration;

use peisear_auth::jwt::{self, RequesterId};
use peisear_core::notifications::{Severity, channel as channel_id, kind as kind_id};
use peisear_notify::config::{SmtpConfig, TlsMode};
use peisear_notify::dispatch::DispatchContext;
use peisear_notify::{DispatchEvent, DispatchTx, dispatch_loop};
use peisear_storage::subjects::SubjectId;
use peisear_storage::{Pool, notifications as notif_store, pool, users};
#[cfg(feature = "sqlite")]
use tempfile::TempDir;
use tokio::sync::mpsc;

/// Per-test fresh DB. Uses peisear-storage's connect+migrate
/// helpers rather than reaching into sqlx directly — avoids
/// the dev-dep feature-resolution recompile that would
/// otherwise hit when this test is built.
///
/// Returns the backing `TempDir` alongside the pool
/// (`QA-001-review.md` §3.2 — this used to name its directory
/// from `SystemTime::now()` alone, the identical defect
/// `peisear-web`'s `TestApp::spawn` had, and never cleaned up
/// either). The caller must hold the `TempDir` for as long as the
/// pool is used; it removes the directory on drop.
///
/// `FEAT-001` (`RFC 034` §9): the default build is unchanged —
/// always a fresh temp-file SQLite database, no environment
/// variable needed. The `postgres`/`mariadb` bodies below are new.
#[cfg(feature = "sqlite")]
async fn fresh_pool() -> (Pool, TempDir) {
    let temp_dir = tempfile::Builder::new()
        .prefix("peisear-notify-it-")
        .tempdir()
        .unwrap();
    let url = format!("sqlite://{}/test.db", temp_dir.path().display());
    let p = pool::connect(&url).await.unwrap();
    pool::migrate(&p).await.unwrap();
    (p, temp_dir)
}

/// `FEAT-001`: the same `DATABASE_URL`-driven isolated-database
/// fixture `peisear-web`'s own `TestApp::spawn` uses against a real
/// PostgreSQL server (`CON-003`), reused rather than reimplemented.
/// Panics via `connect_isolated_test_database`'s own `.expect(...)`
/// when `DATABASE_URL` is absent or unreachable — the same contract
/// every other fixture in this workspace that cannot set itself up
/// already uses; a build under this feature needs a real server to
/// mean anything.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
async fn fresh_pool() -> (Pool, pool::TestDatabase) {
    let test_db = pool::connect_isolated_test_database().await;
    let p = test_db.pool().clone();
    (p, test_db)
}

/// `FEAT-001`'s MariaDB counterpart — same reasoning and the same
/// `peisear-storage` fixture (`MDB-003`), reused rather than
/// reimplemented.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
async fn fresh_pool() -> (Pool, pool::TestDatabase) {
    let test_db = pool::connect_isolated_test_database().await;
    let p = test_db.pool().clone();
    (p, test_db)
}

/// Set up a user with an active email-channel preference for
/// `BURNOUT_OVERLOAD`. Returns the user id.
async fn create_user_subscribed_to_email(pool: &Pool) -> String {
    // Use timestamp-derived id to avoid pulling in `uuid` as a
    // dev-dep (which would expand the test's compile graph).
    let user_id = format!(
        "user-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    users::insert(
        pool,
        &user_id,
        &format!("{}@example.com", user_id),
        "x", // password hash placeholder; we don't authenticate
        "TestUser",
    )
    .await
    .unwrap();

    notif_store::upsert_preference(
        pool,
        &test_requester_id(&user_id),
        kind_id::BURNOUT_OVERLOAD,
        &[channel_id::IN_APP, channel_id::EMAIL],
        Severity::Info,
    )
    .await
    .unwrap();

    user_id
}

/// `PRIV-002`: a genuinely verified `RequesterId` for `user_id`, the
/// same way the real extractor gets one -- mint a token, then verify it.
/// Not a second constructor; minting and verifying is exactly what the
/// system requires of anyone, so a test doing it has satisfied the
/// property rather than side-stepped it.
const TEST_JWT_SECRET: &str = "test-jwt-secret-must-not-be-used-in-production";

fn test_requester_id(user_id: &str) -> RequesterId {
    let token = jwt::issue(user_id, "unused@example.test", 0, TEST_JWT_SECRET).unwrap();
    jwt::verify(&token, TEST_JWT_SECRET).unwrap().0
}

/// `PRIV-003`: `SubjectId` via `From<&RequesterId>` -- a requester is
/// always the subject of their own data, the same path `DispatchEvent`'s
/// real producers (the snapshot job's enumeration, by way of a
/// `RequesterId`-derived `SubjectId` where a handler is involved) take.
fn test_subject_id(user_id: &str) -> SubjectId {
    SubjectId::from(&test_requester_id(user_id))
}

fn spawn_dispatch(ctx: DispatchContext) -> DispatchTx {
    let (tx, rx) = mpsc::channel::<DispatchEvent>(8);
    tokio::spawn(dispatch_loop(ctx, rx));
    tx
}

fn make_event(user_id: &str) -> DispatchEvent {
    DispatchEvent {
        user_id: test_subject_id(user_id),
        kind: kind_id::BURNOUT_OVERLOAD.to_string(),
        severity: Severity::Watch,
        title: "Sustained over-capacity streak".to_string(),
        body: "Test body for integration test.".to_string(),
        payload_json: None,
    }
}

async fn wait_for_notification(
    pool: &Pool,
    user_id: &str,
) -> peisear_core::notifications::Notification {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        let rows = notif_store::recent_for_user(pool, &test_requester_id(user_id), 10)
            .await
            .unwrap();
        if let Some(row) = rows.into_iter().next() {
            return row;
        }
        if std::time::Instant::now() > deadline {
            panic!("notification didn't arrive within 10s");
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test]
async fn smtp_unconfigured_records_in_app_only_in_dispatched_via() {
    let (pool, _guard) = fresh_pool().await;
    let user_id = create_user_subscribed_to_email(&pool).await;

    let ctx = DispatchContext {
        db: pool.clone(),
        smtp: None, // <-- Q4 graceful: no SMTP config
    };
    let tx = spawn_dispatch(ctx);

    tx.send(make_event(&user_id)).await.unwrap();
    let row = wait_for_notification(&pool, &user_id).await;

    // The audit row should record only the channels that
    // succeeded. With SMTP unconfigured, email is skipped at
    // the channel layer, so dispatched_via is just ["in_app"].
    assert_eq!(
        row.dispatched_via,
        vec!["in_app".to_string()],
        "expected only in_app delivery; got: {:?}",
        row.dispatched_via
    );
    assert_eq!(row.kind, kind_id::BURNOUT_OVERLOAD);
}

#[tokio::test]
async fn smtp_configured_but_unreachable_records_in_app_only() {
    let (pool, _guard) = fresh_pool().await;
    let user_id = create_user_subscribed_to_email(&pool).await;

    // Synthetic SMTP config pointing at a host that won't
    // accept connections. Port 1 is reserved for tcpmux; no
    // service listens. The TCP connect fails fast with a
    // transport error — no real SMTP traffic. The point of
    // this test is to verify that a *configured-but-broken*
    // SMTP doesn't block in-app delivery.
    let unreachable = SmtpConfig {
        host: "127.0.0.1".to_string(),
        port: 1,
        tls_mode: TlsMode::Implicit,
        username: "test@example.com".to_string(),
        password: "x".to_string(),
        from_address: "test@example.com".to_string(),
        from_name: None,
    };

    let ctx = DispatchContext {
        db: pool.clone(),
        smtp: Some(unreachable),
    };
    let tx = spawn_dispatch(ctx);

    tx.send(make_event(&user_id)).await.unwrap();
    let row = wait_for_notification(&pool, &user_id).await;

    assert_eq!(
        row.dispatched_via,
        vec!["in_app".to_string()],
        "expected only in_app delivery (email send fails); \
         got: {:?}",
        row.dispatched_via
    );
}

#[tokio::test]
async fn cooldown_suppresses_second_dispatch_within_window() {
    // Sanity: existing cooldown filter still works after the
    // dispatch pipeline moved to its own crate.
    let (pool, _guard) = fresh_pool().await;
    let user_id = create_user_subscribed_to_email(&pool).await;

    let ctx = DispatchContext {
        db: pool.clone(),
        smtp: None,
    };
    let tx = spawn_dispatch(ctx);

    tx.send(make_event(&user_id)).await.unwrap();
    let _first = wait_for_notification(&pool, &user_id).await;

    tx.send(make_event(&user_id)).await.unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;

    let rows = notif_store::recent_for_user(&pool, &test_requester_id(&user_id), 10)
        .await
        .unwrap();
    assert_eq!(
        rows.len(),
        1,
        "cooldown should suppress the 2nd notification within \
         24h; got {} rows",
        rows.len()
    );
}

/// `RFC 039`: before this fix, `process_event` sent via every channel
/// *before* inserting the audit row -- so a mail host that accepted the
/// TCP connection and then went quiet stalled the row the in-app inbox
/// reads, indefinitely, for this process's entire dispatch pipeline
/// (`024-a-send-that-never-returns.md`, found while measuring `STO-001`).
/// This test reproduces that exact shape and checks both halves of the
/// fix: the in-app row no longer waits on email at all, and email's own
/// bounded timeout means a send that never gets a reply is never
/// recorded as having succeeded.
#[tokio::test]
async fn stalled_email_send_does_not_block_in_app_delivery_and_never_claims_delivery_that_did_not_happen()
 {
    let (pool, _guard) = fresh_pool().await;
    let user_id = create_user_subscribed_to_email(&pool).await;

    // A listener that accepts the TCP connection and never writes
    // anything back. `Starttls`, not `Implicit`: the plaintext
    // transport never touches rustls until the protocol actually
    // negotiates the upgrade, and this listener never sends the
    // greeting line that negotiation needs -- so the hang happens in
    // the plaintext read, the same "whole send never returns" shape,
    // without this test depending on a process-wide rustls
    // `CryptoProvider` default this workspace doesn't install anywhere
    // (a separate, pre-existing gap this test is not the one to fix).
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let _accept_loop = tokio::spawn(async move {
        // Accept and hold every connection; never read or write.
        // Dropped with the task when this test's own runtime shuts
        // down at the end of the function.
        let mut held = Vec::new();
        while let Ok((socket, _)) = listener.accept().await {
            held.push(socket);
        }
    });

    let stalling = SmtpConfig {
        host: "127.0.0.1".to_string(),
        port: addr.port(),
        tls_mode: TlsMode::Starttls,
        username: "test@example.com".to_string(),
        password: "x".to_string(),
        from_address: "test@example.com".to_string(),
        from_name: None,
    };

    let ctx = DispatchContext {
        db: pool.clone(),
        smtp: Some(stalling),
    };
    let tx = spawn_dispatch(ctx);

    let sent_at = std::time::Instant::now();
    tx.send(make_event(&user_id)).await.unwrap();

    // The core regression this RFC fixes: the in-app row must appear
    // well before any email timeout could possibly have elapsed.
    // Before the fix, the row was inserted *after* the (here,
    // indefinitely stalled) email attempt, so this would never return
    // at all -- `wait_for_notification`'s own 10s deadline would panic
    // the test, not report a slow pass.
    let row = wait_for_notification(&pool, &user_id).await;
    assert!(
        sent_at.elapsed() < Duration::from_secs(5),
        "in-app delivery took {:?}; it must not wait on the email send",
        sent_at.elapsed()
    );
    assert_eq!(
        row.dispatched_via,
        vec!["in_app".to_string()],
        "email hasn't resolved yet; the row must not claim it did"
    );

    // Now wait past email's own bounded send timeout and confirm the
    // row was never upgraded to claim email delivery: a send that
    // never gets a reply must fail, not hang forever, and must never
    // be recorded as having succeeded.
    tokio::time::sleep(Duration::from_secs(12)).await;
    let rows = notif_store::recent_for_user(&pool, &test_requester_id(&user_id), 10)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1, "expected exactly one row, got {rows:?}");
    assert_eq!(
        rows[0].dispatched_via,
        vec!["in_app".to_string()],
        "a send that never got a reply must never be recorded as delivered"
    );
}
