//! Connection pool, per active backend (`DIA-002`'s own seam: the
//! `Pool` type lives in [`crate::dialect`], but `connect`/`migrate`'s
//! *bodies* are what actually differ between backends, so they are
//! cfg-gated here rather than there — `dialect.rs` owns the type and
//! the error translation; this file owns what a connection and a
//! migration run actually mean per backend).

#[cfg(feature = "sqlite")]
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
#[cfg(feature = "sqlite")]
use std::{path::Path, str::FromStr, time::Duration};

#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
use std::str::FromStr;

#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions};
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
use std::str::FromStr;

use crate::StorageError;
use crate::{Pool, StorageResult};

/// True if `url` begins with one of PostgreSQL's own two accepted
/// schemes (`postgres://`, `postgresql://` — both, since `psql` and
/// `libpq` accept both and rejecting either would be a defect, not a
/// fix). **Not a general URL parser, and deliberately not a
/// `sqlite`-scheme check either** (`PG-001` round 3, the round 2
/// review's own finding, `§12`): `sqlx-sqlite-0.8.6`'s own `FromStr`
/// is
///
/// ```text
/// url = url.trim_start_matches("sqlite://").trim_start_matches("sqlite:");
/// ```
///
/// — it trims the scheme *if present* and treats whatever remains as
/// a path, so a URL with no scheme at all has always been accepted:
/// `data/app.db`, `/abs/path.db`, and, since `0.53.0` shipped an
/// `x86_64-pc-windows-msvc` archive, a Windows `C:\...` path whose own
/// drive-letter colon is not a scheme either. Round 2's `url_scheme`
/// (removed) extracted whatever sat before the first `:` and required
/// it to equal `"sqlite"` exactly — rejecting every one of those
/// pre-`PG-001` `DATABASE_URL` shapes the moment this check landed,
/// the thing it exists to prevent, done to the backend it was
/// supposed to leave alone. **This function is therefore asymmetric
/// on purpose, and must stay that way**: the SQLite branch below asks
/// only "is this unambiguously the *other* backend's URL?", never
/// "does this look like my own?", because `sqlx` itself does not
/// require the latter — "fixing" the two branches to match would
/// reintroduce this exact defect.
#[cfg(any(feature = "sqlite", feature = "postgres"))]
fn is_a_postgres_url(url: &str) -> bool {
    url.starts_with("postgres://") || url.starts_with("postgresql://")
}

/// True if `url` begins with MariaDB's own accepted scheme
/// (`mysql://` -- `sqlx`'s MariaDB support lives in its MySQL
/// driver, which is also the scheme a real MariaDB server's own
/// client tools accept). `MDB-001`'s own addition to the deny-list
/// reasoning [`is_a_postgres_url`]'s doc comment already gives: a
/// third backend means the SQLite branch below must now reject
/// *both* other backends' URLs, not only PostgreSQL's, or a
/// `mysql://` URL handed to a `sqlite`-feature build would reach the
/// same "nonsense path" failure mode `PG-001` round 2 already fixed
/// for the `postgres://` case.
#[cfg(any(
    feature = "sqlite",
    all(
        feature = "mariadb",
        not(any(feature = "sqlite", feature = "postgres"))
    )
))]
fn is_a_mariadb_url(url: &str) -> bool {
    url.starts_with("mysql://")
}

/// The leading fragment of `url` up to its first `:`, for an error
/// message only — this is always the scheme (or, for a schemeless
/// path, whatever sits before its own first `:`, such as a Windows
/// drive letter), **never** anything from a userinfo or password,
/// which can only appear after a URL's own scheme-terminating `:`.
/// Only the PostgreSQL branch needs this: its own check is an
/// allow-list, so a rejection has no single named "other backend" the
/// way the SQLite branch's deny-list rejection does.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
fn leading_fragment(url: &str) -> &str {
    url.split(':').next().unwrap_or(url)
}

/// Build a connection pool and ensure the target DB file exists with sane
/// pragmas. Uses WAL for better concurrent reads; `foreign_keys` on.
///
/// **Rejects a PostgreSQL URL immediately** (`PG-001` round 2, fixed
/// in round 3 — see [`is_a_postgres_url`]'s own doc comment for why
/// this is a deny-list, not an allow-list), rather than reading it as
/// a nonsense filename and failing with SQLite's own "unable to open
/// database file".
#[cfg(feature = "sqlite")]
pub async fn connect(url: &str) -> StorageResult<Pool> {
    if is_a_postgres_url(url) {
        return Err(StorageError::Bootstrap(
            "this build was compiled with the `sqlite` feature, but the URL is a PostgreSQL \
             connection string (postgres:// or postgresql://)"
                .to_string(),
        ));
    }
    if is_a_mariadb_url(url) {
        return Err(StorageError::Bootstrap(
            "this build was compiled with the `sqlite` feature, but the URL is a MariaDB \
             connection string (mysql://)"
                .to_string(),
        ));
    }

    // Ensure the parent directory exists when the URL points at a file.
    if let Some(path) = url.strip_prefix("sqlite://")
        && !path.is_empty()
        && path != ":memory:"
        && let Some(parent) = Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| StorageError::Bootstrap(format!("create_dir_all: {e}")))?;
    }

    let opts = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        // `STORE-002` (`RFC 018` P0b), measured 2026-10-11 on an AMD Ryzen 9
        // 9950X (NVMe-backed, LUKS-encrypted filesystem): `NORMAL` can lose
        // recently committed transactions on a power cut or an OS crash;
        // `WAL`+`NORMAL` only fsyncs at checkpoint, where `FULL` fsyncs the
        // WAL on every commit. The write-heavy path `browser-checks/`'s own
        // fixture builder exercises (a registration, a team, a sprint, a
        // project, several issues, through the real forms) was timed under
        // both, ten rounds each, order randomised per round to cancel out
        // drift over the run: 443.9 ms mean under `NORMAL`, 441.9 ms under
        // `FULL` -- a 2 ms difference on a ~440 ms base, inside the ~10 ms
        // round-to-round noise either setting shows on this machine. `FULL`'s
        // extra fsync is not a measurable cost here, which settles this in
        // the direction self-hosting already implies: 5-30 users on one
        // node, human-paced writes, and durability that is part of why
        // someone self-hosts in the first place.
        .synchronous(SqliteSynchronous::Full)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5))
        // `PERF-002`: let each install's own data choose its plans. Nothing
        // here (or anywhere) runs `ANALYZE`, so SQLite plans from built-in
        // guesses, and *which* guesses depends on the linked SQLite version
        // (`PERF-001`). `PRAGMA optimize` on close is a no-op until a table
        // has changed enough, or has never been analysed, and it only notes
        // the tables *this connection's* queries could have used statistics
        // for. It runs when sqlx closes a connection -- the pool's idle and
        // lifetime reapers, or `Pool::close` -- never at connect and never on
        // a request. The row limit is left to SQLite (`PRAGMA optimize` caps
        // it at 1000): the manual's 400 was measured on a 60,000-issue
        // database and gave statistics too coarse for the plan change that
        // made this worth doing, so it is deliberately not passed.
        .optimize_on_close(true, None);

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(opts)
        .await?;

    Ok(pool)
}

/// Run embedded migrations. The migration directory lives inside this
/// crate so its path is relative to the crate's `CARGO_MANIFEST_DIR`,
/// not the workspace root.
#[cfg(feature = "sqlite")]
pub async fn migrate(pool: &Pool) -> StorageResult<()> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

/// Build a connection pool against a real PostgreSQL server (`PG-001`,
/// `RFC 018` P3's own first round, 0.55.0). Replaces `DIA-002`'s
/// `unimplemented!()` stub — this is the first PostgreSQL code this
/// project runs, proved against a real server in CI (`test.yml`'s
/// `test-postgres-connection` job), not merely compiled.
///
/// **No `create_dir_all`, unlike the SQLite branch above.** A SQLite
/// URL names a file this process may need to create; a PostgreSQL URL
/// names a database that must already exist — `CREATE DATABASE` is an
/// operator's action, not something a connection pool does on a
/// caller's behalf, and no PostgreSQL equivalent of "create if
/// missing" exists at this layer.
///
/// **Options evaluated against the profile this project already has
/// (`NFR-PERF-001`: 5–30 users, one node), not guessed:**
/// - `application_name("peisear")` — genuinely new, not a port of
///   anything on the SQLite side, since SQLite has no concept of
///   several applications sharing one server. `docs/operations/scaling.md`
///   names a single shared PostgreSQL instance as an anticipated
///   topology; an operator reading `pg_stat_activity` or the server
///   log on that instance can now tell which connections are this
///   project's.
/// - `ssl_mode` — left at `PgConnectOptions`'s own default (`Prefer`:
///   try TLS, fall back to plaintext). Already the right shape for a
///   self-hosted deployment that may or may not have TLS configured
///   on its own PostgreSQL server — a self-hosted install choosing
///   `require`/`verify-full` sets it in the URL itself
///   (`sslmode=require`), which `PgConnectOptions::from_str` already
///   honours.
/// - `statement_cache_capacity` — left at its default (100). This
///   crate issues no `sqlx::query!` macros (runtime API throughout,
///   `dialect.rs`'s own module doc), but the runtime API still
///   benefits from statement caching, and nothing measured here gives
///   a reason to move off the default.
/// - `PgPoolOptions`'s own defaults (10 max connections, 0 min, 30 s
///   acquire timeout, 10-minute idle timeout, 30-minute max lifetime)
///   are **left unchanged, deliberately**. `max_connections(8)` on
///   the SQLite side above carries no comment tying it to a specific
///   number of users, so it is not a number this round can match
///   against — but 10 is the same order of magnitude, comfortably
///   inside `NFR-PERF-001`'s 5–30-user, single-node profile, and this
///   round has no real server to load-test a different number
///   against. Per the handoff's own §5: an unchanged default with a
///   reason beats a tuned number without one.
///
/// **Requires [`is_a_postgres_url`]** (`PG-001` round 2) — unlike the
/// SQLite branch, this one *is* an allow-list, and that is still
/// correct after round 3's fix: PostgreSQL has no bare-path form for
/// sqlx to have ever accepted, so there is no pre-existing
/// `DATABASE_URL` shape here to avoid breaking, only the brand-new
/// shape this round defines. Before this check existed, a
/// `sqlite://` URL parsed as a nonsense hostname and hung for
/// `PgPoolOptions`'s own 30 s acquire timeout before failing with
/// `PoolTimedOut` — reached, but not usefully.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub async fn connect(url: &str) -> StorageResult<Pool> {
    if !is_a_postgres_url(url) {
        return Err(StorageError::Bootstrap(format!(
            "this build was compiled with the `postgres` feature, but the URL does not start \
             with postgres:// or postgresql:// (got {:?})",
            leading_fragment(url)
        )));
    }

    let opts = PgConnectOptions::from_str(url)?.application_name("peisear");

    let pool = PgPoolOptions::new().connect_with(opts).await?;

    Ok(pool)
}

/// Run the PostgreSQL migration set (`PG-002`, `RFC 018` P3). A
/// second, separate embed — `migrations-postgres/`, not
/// `migrations/` — behind the same `cfg` that already selects which
/// `connect` body compiles; **two directories, two `migrate!`
/// calls**, chosen over a single parameterised embed because
/// `sqlx::migrate!`'s path argument must be a string literal known
/// at compile time, not a runtime choice — the `cfg` is what makes
/// the choice, once, at compile time, the same way it already does
/// for [`connect`] above.
///
/// **Partial, honestly**: `migrations-postgres/` mirrors every
/// SQLite migration's version number and intent, but omits every
/// `CREATE TRIGGER`/`DROP TRIGGER` statement — all 11 of this
/// schema's triggers are `PG-003`'s (`RFC 018` §5's own framing),
/// not this round's. A PostgreSQL database this function has
/// migrated has every table, column and index the SQLite one has,
/// and **none of the triggers** — no `updated_at` bump, no sub-issue
/// nesting guard, no planned-date ordering guard. See each ported
/// file's own header for exactly what it omits and why.
///
/// **The drift guard** between the two directories is
/// `migration_drift::mismatches` (test-only, so not a doc-linkable
/// item here) — a filename-level comparison (version number and
/// description both present in both directories), never SQL
/// semantics, per the handoff's own bound
/// (`PG-002` §2: "propose it; do not build a comparison that reads
/// SQL semantics").
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub async fn migrate(pool: &Pool) -> StorageResult<()> {
    sqlx::migrate!("./migrations-postgres").run(pool).await?;
    Ok(())
}

/// Build a connection pool against a real MariaDB server (`MDB-001`).
/// Same shape as the PostgreSQL branch above -- an allow-list check
/// via [`is_a_mariadb_url`], no `create_dir_all` (a MariaDB URL names
/// a database that must already exist, the same reasoning the
/// PostgreSQL branch's own comment already gives), `PoolOptions` left
/// at their defaults for the identical reason: nothing measured here
/// gives this round a number to replace them with, and an unchanged
/// default with a reason beats a tuned one without.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub async fn connect(url: &str) -> StorageResult<Pool> {
    if !is_a_mariadb_url(url) {
        return Err(StorageError::Bootstrap(format!(
            "this build was compiled with the `mariadb` feature, but the URL does not start \
             with mysql:// (got {:?})",
            url.split(':').next().unwrap_or(url)
        )));
    }

    let opts = MySqlConnectOptions::from_str(url)?;
    let pool = MySqlPoolOptions::new().connect_with(opts).await?;

    Ok(pool)
}

/// Run the MariaDB migration set (`MDB-001`). A third, separate
/// embed -- `migrations-mariadb/`, not `migrations/` or
/// `migrations-postgres/` -- behind the same `cfg` that already
/// selects which `connect` body compiles, same reasoning as the
/// PostgreSQL branch's own doc comment: `sqlx::migrate!`'s path
/// argument must be a string literal known at compile time.
///
/// **Not partial, unlike PostgreSQL's own migration set at `PG-002`'s
/// own point in this project's history**: every trigger this schema
/// has (all eleven) is created somewhere in `migrations-mariadb/`,
/// in the same files PostgreSQL's own completed set now uses
/// (`0021`/`0022`) -- this round lands after `PG-003` closed that
/// gap, so there is no equivalent "no triggers yet" caveat to carry
/// here the way the PostgreSQL branch's own comment, written before
/// `PG-003` landed, still does.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub async fn migrate(pool: &Pool) -> StorageResult<()> {
    sqlx::migrate!("./migrations-mariadb").run(pool).await?;
    Ok(())
}

/// `MDB-001`'s own mirror of PostgreSQL's [`TestDatabase`] (below) --
/// a database per test on a real MariaDB server. Originally written
/// only for the one test that needed it then on this backend
/// (`session_generation_write_race.rs`'s race test), with a doc
/// comment that read *"not the scaffolding `peisear-web`'s own
/// 35-target integration suite uses — that suite is explicitly out
/// of this unit's scope"*. **`MDB-003` makes that false**: this is
/// now exactly the fixture `TestApp::spawn`'s own MariaDB body
/// (`tests/common/server.rs`) calls, the same function
/// `peisear-web`'s whole derived integration-test population runs
/// through on this backend, reused rather than reimplemented.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub struct TestDatabase {
    pool: Option<Pool>,
    name: String,
    admin_url: String,
}

#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
impl TestDatabase {
    /// The pool connected to this test's own database. Clone it
    /// freely (`sqlx::Pool` is a cheap, reference-counted handle);
    /// keep the `TestDatabase` itself alive for exactly as long as
    /// the test needs its database to exist.
    pub fn pool(&self) -> &Pool {
        self.pool
            .as_ref()
            .expect("TestDatabase pool taken before use")
    }
}

/// Create and migrate a fresh, uniquely-named database on the server
/// named by `DATABASE_URL`, for one test's exclusive use. Panics on
/// any failure -- same convention as the PostgreSQL body below.
/// Backtick-quoted identifier (MariaDB's own quoting, not
/// PostgreSQL's double quotes); well under MariaDB's 64-byte
/// identifier limit.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub async fn connect_isolated_test_database() -> TestDatabase {
    let admin_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must point at a real MariaDB server for this test");
    let admin_opts = MySqlConnectOptions::from_str(&admin_url)
        .expect("parse DATABASE_URL for the admin connection");
    let admin_pool = MySqlPoolOptions::new()
        .connect_with(admin_opts.clone())
        .await
        .expect("connect the admin pool used to create an isolated test database");

    let name = format!("peisear_it_{}", uuid::Uuid::new_v4().simple());
    sqlx::query(&format!("CREATE DATABASE `{name}`"))
        .execute(&admin_pool)
        .await
        .expect("create this test's own isolated database");
    admin_pool.close().await;

    let pool = MySqlPoolOptions::new()
        .connect_with(admin_opts.database(&name))
        .await
        .expect("connect to the isolated test database just created");
    migrate(&pool)
        .await
        .expect("migrate the isolated test database");

    TestDatabase {
        pool: Some(pool),
        name,
        admin_url,
    }
}

/// `CLN-001` (`RFC 048 §5.1`): drops the database for real, on a
/// dedicated OS thread the `Drop` blocks on -- `tokio::spawn` put the
/// cleanup task on the *caller's* runtime, which `#[tokio::test]`
/// drops the instant the test function returns, so the task was
/// queued and then discarded, never polled. The replacement thread
/// has entered no Tokio runtime of its own, so it is free to build
/// one and `block_on` it; `Drop::drop` then blocks on
/// `JoinHandle::join` -- a plain `std` primitive, not a Tokio
/// `block_on`, so it does not trip Tokio's "cannot start a runtime
/// from within a runtime" guard even though the calling thread is
/// mid-`#[tokio::test]`.
///
/// `pool` is dropped with a plain, synchronous `drop(pool)` --
/// **not** `pool.close().await`. `close()` waits for every one of
/// the pool's connections to actually finish closing, which can
/// require polling a socket this same pool's connections first
/// registered with the *caller's* runtime (`#[tokio::test]`'s own,
/// current-thread, one-worker-thread by default) -- the one this
/// very `Drop::drop` is blocking via `JoinHandle::join`. Measured on
/// `peisear-web`'s own `smoke` integration suite
/// (`a_second_navigation_does_not_refetch_the_asset_body`, which
/// idles a `TestServer` on the same runtime): calling `close()` here
/// deadlocked every run, forever -- the caller's one worker thread
/// can never drive the socket to readiness while it is itself
/// parked on `join`, and the cleanup thread's own fresh runtime can
/// never make that socket ready on its behalf. A plain `drop(pool)`
/// needs no such cooperation: closing the client side of a `sqlx`
/// connection on `drop` is synchronous -- but, measured separately
/// (`peisear-web`'s own `calendar.rs`, `trigger_error_maps_to_
/// message_key_with_identical_text`), does not promptly close every
/// connection *server-side*, which is exactly why the `KILL` step
/// below exists.
///
/// This survives an orderly process exit (the common case: one
/// test, then the next); it does **not** survive a `SIGKILL`, a
/// `Ctrl-C`, or a cancelled CI job, none of which run a `Drop` body
/// at all -- that gap is recorded, not closed, per `RFC 048 §5.1`'s
/// own proof requirement.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
impl Drop for TestDatabase {
    fn drop(&mut self) {
        let Some(pool) = self.pool.take() else {
            return;
        };
        let name = self.name.clone();
        let admin_url = self.admin_url.clone();
        let cleanup = std::thread::spawn(move || {
            drop(pool);
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("build the dedicated runtime that actually runs this cleanup");
            rt.block_on(async move {
                let Ok(opts) = MySqlConnectOptions::from_str(&admin_url) else {
                    return;
                };
                let Ok(admin_pool) = MySqlPoolOptions::new().connect_with(opts).await else {
                    return;
                };
                // MariaDB's `DROP DATABASE` has no `WITH (FORCE)`
                // equivalent -- it waits forever for a metadata lock
                // that an idle-but-still-open client connection to
                // this database keeps held (measured, `CLN-001`'s own
                // report: a plain `drop(pool)` does not promptly close
                // every connection server-side). `KILL` each session
                // on this database first, so the drop below no longer
                // depends on those sockets ever actually closing.
                if let Ok(ids) = sqlx::query_scalar::<_, i64>(
                    "SELECT id FROM information_schema.processlist WHERE db = ?",
                )
                .bind(&name)
                .fetch_all(&admin_pool)
                .await
                {
                    for id in ids {
                        let _ = sqlx::query(&format!("KILL {id}"))
                            .execute(&admin_pool)
                            .await;
                    }
                }
                let _ = sqlx::query(&format!("DROP DATABASE IF EXISTS `{name}`"))
                    .execute(&admin_pool)
                    .await;
            });
        });
        let _ = cleanup.join();
    }
}

/// `CON-003`: PostgreSQL's own answer to the isolation a fresh SQLite
/// temp file already gives every `TestApp::spawn` for free. One
/// server, many tests -- a database per test is the unconditional
/// guarantee the round's own §2 chose over a shared schema
/// (`search_path` is per-connection, a property to keep proving
/// rather than one you have) or a shared, truncated database
/// (correctness would depend on `test.yml`'s own `--test-threads=1`
/// rather than on the fixture itself). Not `#[cfg(test)]`: it has to
/// be visible to `peisear-web`'s own integration-test binaries, a
/// separate crate that compiles this one in ordinary (non-test) mode.
///
/// Holds the pool so `Drop` can close it before the database it
/// names is dropped -- see `Drop`'s own doc comment for why that is
/// `Option` and why cleanup is best-effort.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub struct TestDatabase {
    pool: Option<Pool>,
    name: String,
    admin_url: String,
}

#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
impl TestDatabase {
    /// The pool connected to this test's own database. Clone it
    /// freely (`sqlx::Pool` is a cheap, reference-counted handle);
    /// keep the `TestDatabase` itself alive for exactly as long as
    /// the test needs its database to exist.
    pub fn pool(&self) -> &Pool {
        self.pool
            .as_ref()
            .expect("TestDatabase pool taken before use")
    }
}

/// Create and migrate a fresh, uniquely-named database on the server
/// named by `DATABASE_URL`, for one test's exclusive use. Panics on
/// any failure -- there is no legitimate way for a test to recover
/// from being unable to set up its own fixture, the same convention
/// `TestApp::spawn`'s SQLite body already uses.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub async fn connect_isolated_test_database() -> TestDatabase {
    let admin_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must point at a real PostgreSQL server for this test");
    let admin_opts = PgConnectOptions::from_str(&admin_url)
        .expect("parse DATABASE_URL for the admin connection");
    let admin_pool = PgPoolOptions::new()
        .connect_with(admin_opts.clone())
        .await
        .expect("connect the admin pool used to create an isolated test database");

    // No hyphens (unlike `Uuid`'s default `Display`) and well under
    // PostgreSQL's 63-byte identifier limit.
    let name = format!("peisear_it_{}", uuid::Uuid::new_v4().simple());
    sqlx::query(&format!(r#"CREATE DATABASE "{name}""#))
        .execute(&admin_pool)
        .await
        .expect("create this test's own isolated database");
    admin_pool.close().await;

    let pool = PgPoolOptions::new()
        .connect_with(admin_opts.database(&name))
        .await
        .expect("connect to the isolated test database just created");
    migrate(&pool)
        .await
        .expect("migrate the isolated test database");

    TestDatabase {
        pool: Some(pool),
        name,
        admin_url,
    }
}

/// `CLN-001` (`RFC 048 §5.1`): drops the database for real -- see
/// `mariadb`'s own `Drop` body (above) for why `tokio::spawn` onto the
/// caller's own runtime left the cleanup queued and never polled, why
/// a dedicated thread's own runtime, joined synchronously here, is
/// not the same "cannot start a runtime from within a runtime" case,
/// and why `pool` is dropped with a plain `drop(pool)` rather than
/// `pool.close().await` -- the latter deadlocked `peisear-web`'s own
/// `smoke` suite every run.
///
/// `WITH (FORCE)` (PostgreSQL 13+): a plain `drop(pool)` only lets go
/// of the *client* side -- the server's own backend process for this
/// test's connection(s) can still be mid-teardown, and a bare
/// `DROP DATABASE` racing that gives "is being accessed by other
/// users" (measured, `CLN-001`'s own report). `FORCE` terminates any
/// remaining session on the target database and drops it in one
/// statement, so the drop no longer depends on winning that race.
///
/// A long-lived local server still accumulates `peisear_it_*`
/// databases across a **kill**, a **Ctrl-C**, or a **cancelled CI
/// job** -- none of which run a `Drop` body at all -- the same
/// trade-off `tests/common/server.rs`'s own doc comment already names
/// for SQLite's `/tmp` leftovers, recorded rather than closed.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
impl Drop for TestDatabase {
    fn drop(&mut self) {
        let Some(pool) = self.pool.take() else {
            return;
        };
        let name = self.name.clone();
        let admin_url = self.admin_url.clone();
        let cleanup = std::thread::spawn(move || {
            drop(pool);
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("build the dedicated runtime that actually runs this cleanup");
            rt.block_on(async move {
                let Ok(opts) = PgConnectOptions::from_str(&admin_url) else {
                    return;
                };
                let Ok(admin_pool) = PgPoolOptions::new().connect_with(opts).await else {
                    return;
                };
                let _ = sqlx::query(&format!(r#"DROP DATABASE IF EXISTS "{name}" WITH (FORCE)"#))
                    .execute(&admin_pool)
                    .await;
            });
        });
        let _ = cleanup.join();
    }
}

#[cfg(test)]
mod tests;
