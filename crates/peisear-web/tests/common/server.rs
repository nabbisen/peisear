//! `TestApp` factory: builds a fresh DB pool, applies migrations,
//! constructs `AppState`, and wraps it in an `axum_test::TestServer`
//! with cookies enabled.
//!
//! Each test gets its own pool. The pool is backed by a temp-file
//! SQLite database (rather than `sqlite::memory:`) because sqlx's
//! pool keeps multiple connections, and an in-memory database
//! gives each connection its own private memory space — making
//! the second connection see an empty DB. A temp file gives a
//! shared backing store, and SQLite's WAL mode keeps it well-
//! behaved for the test's lifetime.
//!
//! Temp directories are allocated by `tempfile::TempDir`
//! (`QA-001`, baseline `§10.13`). An earlier version named the
//! directory from `SystemTime::now().as_nanos()` alone; two tests
//! entering `spawn` within the same clock tick got the same
//! directory and the same `test.db`, and `create_dir_all` succeeds
//! on an existing directory, so nothing signalled the collision —
//! the second arrival just failed against a database mid-migration
//! or already locked. `tempfile` guarantees a unique path by
//! construction (pid, a process-local atomic counter, and
//! randomness — not just the clock), and the `TempDir` handle held
//! on `TestApp` removes the directory on drop, closing the "these
//! accumulate under `/tmp` forever" half of the same finding.

use std::sync::OnceLock;
use std::time::Duration;

use axum_test::TestServer;
use peisear_storage::{Pool, pool};
use peisear_web::{AppState, build_router};
#[cfg(feature = "sqlite")]
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
#[cfg(feature = "sqlite")]
use std::{path::Path, str::FromStr};
#[cfg(feature = "sqlite")]
use tempfile::TempDir;

/// The fixed JWT secret every `TestApp` uses. Exported so
/// `common::auth::requester_id_for` can mint and verify tokens that are
/// valid against the same app a test spun up (`PRIV-002`).
pub const JWT_SECRET: &str = "test-jwt-secret-must-not-be-used-in-production";

/// A running test instance of the peisear application. Holds the
/// backing isolation handle so it lives exactly as long as the
/// `TestApp` does and is cleaned up when it drops — a `TempDir` on
/// SQLite (free per-test isolation from a unique temp file) or a
/// `peisear_storage::pool::TestDatabase` on PostgreSQL (`CON-003`) or
/// MariaDB (`MDB-003`): one server, so isolation is a database
/// created and migrated for this test alone, not something a temp
/// file gives for free there.
pub struct TestApp {
    pub server: TestServer,
    pub db: Pool,
    #[cfg(feature = "sqlite")]
    _temp_dir: TempDir,
    #[cfg(all(feature = "postgres", not(feature = "sqlite")))]
    _test_database: pool::TestDatabase,
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    _test_database: pool::TestDatabase,
}

/// `FIX-004` round 3 (`RFC 036 §4`): the mechanism that makes
/// `smoke.rs`'s two tracing-capture tests
/// (`a_distinctive_password_never_reaches_storage_or_logs`,
/// `a_distinctive_new_password_never_reaches_storage_or_logs_and_is_argon2`)
/// reliable at any test-harness concurrency. Moved here, out of
/// `smoke.rs`, so the mechanism and the fixture every test already
/// goes through share one reader.
///
/// Read at source (`tracing-core-0.1.36`): a callsite's cached
/// `Interest` is process-wide, not per-thread (`DefaultCallsite::
/// interest` is a single `AtomicU8` on a `static`). The *first* time
/// any thread anywhere in this process executes a given callsite,
/// `callsite::register` computes that callsite's interest *once*,
/// from whichever dispatchers happen to be registered *at that exact
/// moment* (`callsite.rs:490-505`) — and a callsite that does not
/// exist yet cannot be touched by a later `rebuild_interest_cache()`,
/// which only re-walks callsites already in the registry
/// (`callsite.rs:405-420`). Under this binary's default (unpinned)
/// test-harness concurrency, a capturing test's own request can lose
/// that race to some other thread hitting the same callsite first,
/// with no subscriber of its own installed yet — caching
/// `Interest::never()` there permanently.
///
/// `Dispatch::new` (`dispatcher.rs:479`) registers its argument into
/// that same process-wide registry as a side effect of construction
/// — **not** as anyone's default, which is a separate, later step
/// (`set_default`/`set_global_default`). A `Dispatch` created once,
/// here, before any test makes a request, and held for the rest of
/// the process's life — the registry keeps only a `Weak` reference,
/// so it must never be dropped — means every callsite's first
/// registration anywhere in the binary already has a claimant
/// present: its cached interest is never `Interest::never()` in the
/// first place, which is a stronger property than repairing one
/// after the fact. **It receives no events**: nothing ever calls
/// `set_default` on it, so no thread's events are ever routed to it
/// — its only job is to exist in the registry.
///
/// Measured by the architect at review (`FIX-004 §8.1`): planted into
/// every `spawn` body below, 250 runs of the full `smoke` binary with
/// `a_distinctive_password_never_reaches_storage_or_logs` skipped, 0
/// failures (was 8 in 350, ≈2.3%, without it).
///
/// **This filter and `smoke.rs`'s own capture filter have to agree, and
/// nothing enforces it.** Both read `debug` today. A claimant only keeps
/// `Interest::never()` off the callsites its own filter claims, so widening
/// the capture past this one — to `trace`, say — would leave the wider
/// callsites exposed to the race again. **The population floor would not
/// say so**: the capture would still fill with `debug` events, still clear
/// `logged.len() > 100`, and quietly miss the level that was added. Added
/// at the `0.84.0` cut by the architect, who found the coupling at
/// `FIX-004` round 3's review and judged a round for one sentence
/// disproportionate. **If you widen one, widen this one.**
static KEEPALIVE_DISPATCH: OnceLock<tracing::Dispatch> = OnceLock::new();

/// Registers [`KEEPALIVE_DISPATCH`] the first time any `TestApp::spawn`
/// call reaches it. Every later call, from any test in this process,
/// is a no-op (`OnceLock::get_or_init` runs its closure at most once)
/// — correct, since the registration only has to happen once per
/// process, as early as the first `spawn` makes it.
fn register_keepalive_dispatch() {
    KEEPALIVE_DISPATCH.get_or_init(|| {
        tracing::Dispatch::new(
            tracing_subscriber::fmt()
                .with_writer(std::io::sink)
                .with_env_filter("debug")
                .finish(),
        )
    });
}

impl TestApp {
    /// Spin up a fresh test app with a unique DB file. Migrations
    /// are applied. The JWT secret is fixed for tests so tokens
    /// generated by helpers stay valid across the same test.
    #[cfg(feature = "sqlite")]
    pub async fn spawn() -> Self {
        // `FIX-004` round 3: before anything else, so every callsite
        // this test (or any other, racing on another thread) hits
        // first has a claimant already registered. See
        // `register_keepalive_dispatch`'s own doc comment.
        register_keepalive_dispatch();

        // `DOC-007` §3, measured 2026-10-13 on this machine (AMD Ryzen 9
        // 9950X, NVMe, LUKS/Btrfs): `cargo test --workspace --locked`,
        // three runs each. Default root (`std::env::temp_dir()`, `/tmp`,
        // `tmpfs`): 32.28s / 32.39s / 31.51s, mean 32.06s. Pointed at a
        // disk-backed directory under `.git-exclude/tmp/` instead: 52.82s
        // / 49.64s / 41.98s (first run of three discarded -- it included
        // a rebuild after the harness edit, not steady-state), mean
        // 48.15s. **~1.5x slower on disk, and not within noise**: the
        // slowest tmpfs run (32.39s) is still faster than the fastest
        // disk run (41.98s), with no overlap between the two spreads.
        // **Left on tmpfs.** The architect's own prior was to move it if
        // the cost is small; 50% on every `cargo test --workspace`
        // invocation -- which `DEC-007` runs three times per release, and
        // every contributor runs routinely -- is not small. The failure
        // mode this leaves is written down instead: a `500` from any one
        // of the ~34 integration-test files using `TestApp::spawn` can
        // mean `/tmp` filled, not a broken lock (`DOC-004`'s own flake).
        // `/tmp` filling is a scratch-hygiene problem with its own fix
        // (`.github/CONTRIBUTING.md`'s "remove a scratch build's target
        // directory" step), not a reason to move every test database off
        // the fast path.
        let temp_dir = tempfile::Builder::new()
            .prefix("peisear-web-it-")
            .tempdir()
            .expect("create test temp dir");
        let url = format!("sqlite://{}/test.db", temp_dir.path().display());

        let db = connect_test_pool(&url, temp_dir.path()).await;
        pool::migrate(&db)
            .await
            .unwrap_or_else(|e| panic!("apply migrations at {}: {e}", temp_dir.path().display()));

        let state = AppState {
            db: db.clone(),
            jwt_secret: JWT_SECRET.into(),
            // cookie_secure=false so the auth cookie is sent over
            // the test server's plain HTTP. Production sets this
            // to true via Config::from_env.
            cookie_secure: false,
        };

        let router = build_router(state);

        // Save cookies across requests so that calls after `login`
        // carry the auth cookie automatically.
        //
        // axum-test 20 exposes this via `TestServer::builder()`
        // returning a `TestServerBuilder` whose `.build(router)`
        // returns a `TestServer` directly (no fallible Result).
        // expect_success_by_default is OFF by default, which is
        // what we want — handlers legitimately return 4xx (auth,
        // 403, 409, validation) and the tests assert explicitly.
        let server = TestServer::builder().save_cookies().build(router);

        Self {
            server,
            db,
            _temp_dir: temp_dir,
        }
    }

    /// `CON-003`'s own counterpart to the SQLite body above: one
    /// server, so isolation is a database created and migrated for
    /// this test alone (`pool::connect_isolated_test_database`)
    /// rather than a temp file. Everything from `AppState` down is
    /// identical to the SQLite body — the two bodies differ only in
    /// how the database the rest of this function uses comes to
    /// exist.
    #[cfg(all(feature = "postgres", not(feature = "sqlite")))]
    pub async fn spawn() -> Self {
        // `FIX-004` round 3: see the SQLite body above.
        register_keepalive_dispatch();

        // `SUP-002`: a bare `500` names nothing -- `peisear_web::error`
        // already logs the real `sqlx` error via `tracing::error!` at
        // every call site, this just gives it somewhere to go. Every
        // defect this round found was read from this output, not
        // guessed from the response body. `try_init` because
        // `cargo test`'s own process can call `spawn` more than once;
        // a second global-subscriber install would panic otherwise.
        let _ = tracing_subscriber::fmt()
            .with_env_filter("error")
            .try_init();
        let test_database = pool::connect_isolated_test_database().await;
        let db = test_database.pool().clone();

        let state = AppState {
            db: db.clone(),
            jwt_secret: JWT_SECRET.into(),
            cookie_secure: false,
        };

        let router = build_router(state);
        let server = TestServer::builder().save_cookies().build(router);

        Self {
            server,
            db,
            _test_database: test_database,
        }
    }

    /// `MDB-003`'s own mirror of the PostgreSQL body above: the same
    /// `pool::connect_isolated_test_database` fixture, reused rather
    /// than reimplemented — only the `cfg` gate and the backend it
    /// resolves to at that call site differ. Everything from
    /// `AppState` down is identical to both other bodies.
    #[cfg(all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    ))]
    pub async fn spawn() -> Self {
        // `FIX-004` round 3: see the SQLite body above.
        register_keepalive_dispatch();

        let _ = tracing_subscriber::fmt()
            .with_env_filter("error")
            .try_init();
        let test_database = pool::connect_isolated_test_database().await;
        let db = test_database.pool().clone();

        let state = AppState {
            db: db.clone(),
            jwt_secret: JWT_SECRET.into(),
            cookie_secure: false,
        };

        let router = build_router(state);
        let server = TestServer::builder().save_cookies().build(router);

        Self {
            server,
            db,
            _test_database: test_database,
        }
    }
}

/// `FIX-001` (`RFC 036 §3`): the fixture's own pool, not
/// `peisear_storage::pool::connect`'s. That function's SQLite branch sets
/// `max_connections(8)` and `acquire_timeout(5s)` — numbers `RFC 036
/// §1`(c) measured as chosen for an operator's 5–30-user single-node
/// deployment, not for a test process sharing a machine with whatever
/// else `cargo test --workspace` is running at the same time.
/// `SqlitePoolOptions`'s own defaults (10 connections, 30s acquire
/// timeout) are left in place here instead, for the reason `pool.rs`'s
/// own PostgreSQL branch already gives for leaving *its* defaults alone:
/// "an unchanged default with a reason beats a tuned number without
/// one," and nothing has measured a reason to pick a different number
/// for this fixture. The acquire timeout is still written down below
/// rather than left implicit, so the panic message in
/// [`describe_pool_failure`] can name the number actually configured
/// instead of a reader having to go look it up in sqlx's own source.
///
/// The pragma-level settings (WAL, foreign keys, `busy_timeout`,
/// `synchronous`) are unchanged from `pool::connect`'s own SQLite body —
/// those are correctness properties this fixture needs for the same
/// reason production does (this file's own module doc comment explains
/// why WAL mode in particular is load-bearing here), not an
/// operator-sized resource limit, so there is nothing to own separately
/// about them.
///
/// **One production setting is deliberately not carried**, which the
/// paragraph above would otherwise imply: `optimize_on_close(true, None)`.
/// `PERF-002` sets it so that each install's own data chooses its query
/// plans, and `PRAGMA optimize` runs when sqlx *closes* a connection — so
/// in a fixture it would write `sqlite_stat1` rows into a throwaway
/// database moments before `TempDir` deletes it, and could never
/// influence the queries of the test that created it. Carrying it would
/// be work with no reader. *Added by the architect at review of
/// `FIX-001`, 2026-12-12, because an undeclared difference from
/// production is the kind a later reader finds and mistrusts.*
///
/// **This function does not change what `main.rs:247` connects with.**
/// `pool::connect` itself is untouched; this fixture simply stops calling
/// it.
#[cfg(feature = "sqlite")]
async fn connect_test_pool(url: &str, db_dir: &Path) -> Pool {
    let opts = SqliteConnectOptions::from_str(url)
        .unwrap_or_else(|e| panic!("parse test pool URL {url}: {e}"))
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Full)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));

    // sqlx's own `PoolOptions` default — named here, not inherited
    // silently, so the panic below can cite the number actually in
    // force.
    let acquire_timeout = Duration::from_secs(30);

    SqlitePoolOptions::new()
        .acquire_timeout(acquire_timeout)
        .connect_with(opts)
        .await
        .unwrap_or_else(|e| panic!("{}", describe_pool_failure(db_dir, acquire_timeout, &e)))
}

/// `RFC 036 §3`: a reader of a red job must be able to tell apart, from
/// this message alone, a filesystem that is full or nearly so, a connect
/// that exceeded the acquire timeout while space was ample, and anything
/// else sqlx hands back. **Does not classify the error** — the handoff's
/// own instruction is that doing so is a guess that can go stale; `error`
/// is carried through verbatim and the facts (path, configured timeout,
/// free space) are added around it, leaving the telling-apart to the
/// reader.
#[cfg(feature = "sqlite")]
fn describe_pool_failure(
    db_dir: &Path,
    configured_timeout: Duration,
    error: &sqlx::Error,
) -> String {
    format!(
        "connect test pool at {}: {error} (configured acquire_timeout={configured_timeout:?}, \
         free space on that filesystem: {})",
        db_dir.display(),
        free_space_at(db_dir),
    )
}

/// Free space on the filesystem holding `path`, as a human-readable byte
/// count. Unix only (every CI job this project runs is Linux, per
/// `test.yml`'s `runs-on: ubuntu-latest`), the same `cfg(unix)` gate
/// `peisear`'s own Cargo.toml already uses for `rustix` — a build on a
/// platform `statvfs` cannot answer for still gets a message, just not
/// this fact.
#[cfg(all(feature = "sqlite", unix))]
fn free_space_at(path: &Path) -> String {
    match rustix::fs::statvfs(path) {
        Ok(stat) => {
            let bytes = u128::from(stat.f_bavail) * u128::from(stat.f_frsize);
            format!("{bytes} bytes")
        }
        Err(e) => format!("unknown (statvfs failed: {e})"),
    }
}

#[cfg(all(feature = "sqlite", not(unix)))]
fn free_space_at(_path: &Path) -> String {
    "unknown (non-unix)".to_string()
}

/// Convenience for one-off tests.
pub async fn spawn() -> TestApp {
    TestApp::spawn().await
}

/// Sleep briefly so a subsequent write to the same row produces
/// a strictly-later `updated_at` timestamp. True of SQLite for the
/// reason this once said alone: its `CURRENT_TIMESTAMP` has
/// whole-second precision, so without a pause two writes in the
/// same second would compare equal — breaking optimistic-lock tests
/// that rely on `updated_at` as the version. **Not true of
/// PostgreSQL or MariaDB** — both store `created_at`/`updated_at`
/// at microsecond precision (`TIMESTAMPTZ`, `datetime(6)`), so two
/// writes there never tie on timestamp alone, pause or not
/// (confirmed by querying `information_schema.columns`/`pg_catalog`
/// directly, `MDB-008`). The pause is still correct to call on every
/// backend — it gives a human-readable, unambiguous ordering for a
/// test's own fixture data — but it has never been what makes two
/// MariaDB rows compare unequal, and reading it that way misdiagnosed
/// a real MariaDB defect as a timing flake for five rounds running.
pub async fn ensure_distinct_timestamp() {
    tokio::time::sleep(Duration::from_millis(1100)).await;
}
