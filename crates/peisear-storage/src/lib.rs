//! Persistence layer.
//!
//! **`sqlite` is the default feature.** A `postgres` feature also
//! exists (`DIA-002`, `RFC 018` P3) so this crate's types compile
//! against `sqlx`'s own PostgreSQL driver — and, as of `PG-004`,
//! every production query runs against it too: [`pool::connect`]
//! opens a real connection (`PG-001`), [`pool::migrate`] applies a
//! real, ported migration set (`PG-002`, `migrations-postgres/`),
//! the eleven triggers exist and raise the same five validations
//! (`PG-003`), and the 284 placeholder-carrying call sites (measured
//! at `PG-004`'s own close — not the 289 an earlier measurement in
//! this same round found, before five sites moved their second
//! occurrence into a function call; see [`dialect`]'s own module doc
//! for why the two numbers differ) plus the handful of genuinely
//! backend-specific queries (date functions, the optimistic-lock
//! guard, `sprint_records`'s upsert) are translated or rewritten per
//! backend (`PG-004`). **As of `CON-005`, every guarded write runs
//! against it too**: the fourteen call sites that used to open
//! SQLite's `BEGIN IMMEDIATE` directly, a syntax error on PostgreSQL,
//! now open their transaction through `dialect`'s own seam and take
//! whichever lock their own classified shape needs — a row that
//! already exists, a sibling set that already exists, or (`user_
//! capacities`'s own range check) an advisory lock that does not
//! depend on one existing at all. What PostgreSQL still does **not**
//! have is the conformance suite proving it against every one of this
//! crate's own lock and storage tests at once (`NFR-CMP-003`, `P4`):
//! `cargo test --features postgres --lib` compiles 50 (46 inherited
//! from `CON-002`'s own population plus four concurrency tests
//! `CON-005` adds, one per mechanism, never quoted as 46 — the two
//! populations are not the same claim). Two of those 50 are `#[cfg]`-
//! excluded under `postgres` and named in their own doc comments,
//! because their subject — `sqlite_master`'s own statistics table, a
//! millisecond-vs-whole-second duality that is itself an artefact of
//! SQLite's own clock resolution — has no PostgreSQL equivalent to
//! transfer to (`CON-002`). Of the 48 that run, 47 pass; the 48th is
//! `#[ignore]`d, visibly, not excluded — `migrations-postgres/0009`'s
//! `user_capacities.points` is `INTEGER` (PostgreSQL's fixed 4-byte
//! type), a mechanical port of SQLite's own same-named but unbounded
//! type *affinity*, found by `CON-005` the moment the column's first
//! real round-trip read became reachable at all. Escalated, not
//! fixed: a shipped migration's column type is `DEC-056`/append-only
//! territory, outside this round's own mandate.
//!
//! **`§10.47`'s own history, corrected in two steps**: `0.55.0` said
//! the remaining suite failures were *"not because a production query
//! is wrong,"* true of *query* narrowly but silent on a second,
//! unexamined cause — every guarded write's own `BEGIN IMMEDIATE`.
//! `CON-005` round 1 corrected this paragraph to name that cause
//! while it was still true; this paragraph now states what `CON-005`
//! round 2 made true instead, rather than leaving the round-1
//! correction to go stale as this round's own description of the
//! present.
//!
//! The public shape (query functions and the [`StorageError`] type) is
//! intentionally concrete rather than trait‑abstracted — trait
//! abstraction becomes useful once a second backend's own conformance
//! suite exists to abstract *against* (`P4`, above); until then it
//! would be speculative infrastructure, guessing at a shape nothing
//! has proven yet.
//!
//! [`Pool`] is re-exported from [`dialect`], which owns it along with
//! everything else backend-specific — this crate's own query modules
//! keep writing `crate::Pool`/`Pool` exactly as before, so the seam
//! cost every one of them nothing. See [`dialect`]'s own module doc
//! for what it owns, what it deliberately leaves unabstracted, and why.

#[cfg(all(test, feature = "postgres", not(feature = "sqlite")))]
mod con005_transaction_seam_tests;
pub mod dialect;
pub mod issue_comments;
pub mod issue_events;
pub mod issues;
pub mod metrics_snapshots;
#[cfg(test)]
mod migration_drift;
pub mod notifications;
#[cfg(test)]
mod optimistic_lock_guards;
pub mod personal_metrics;
#[cfg(test)]
mod placeholder_order;
pub mod pool;
pub mod project_health;
pub mod projects;
pub mod search;
#[cfg(test)]
mod session_generation_write_race;
pub mod sprints;
pub mod subjects;
pub mod teams;
pub mod user_burnout;
pub mod user_capacities;
pub mod user_metrics_snapshots;
pub mod users;
pub mod view_states;

pub use dialect::Pool;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    /// Underlying database error (network, schema, etc.).
    #[error(transparent)]
    Database(#[from] sqlx::Error),

    /// Migration runner error at startup.
    #[error("migration failed: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    /// A value pulled back from the database cannot be mapped onto a
    /// domain enum. Always an internal invariant violation (e.g. the
    /// CHECK constraint was bypassed).
    #[error("invalid data in storage: {0}")]
    InvalidData(String),

    /// The requested row does not exist or is not accessible by the
    /// caller. Used both for genuinely missing rows and for access
    /// control (e.g. find_accessible) — the caller is not told which.
    #[error("not found")]
    NotFound,

    /// Environment / filesystem problem before the query could run
    /// (e.g. the DB file's parent directory could not be created).
    #[error("storage bootstrap error: {0}")]
    Bootstrap(String),

    /// Application-level invariant violation: the proposed write
    /// would conflict with existing data, but the conflict is
    /// detectable cleanly enough to return a useful message.
    /// Used by `user_capacities` for period overlaps. Carries a
    /// [`peisear_i18n::MessageKey`], not a rendered `String`
    /// (`I18N-006` §5) — `peisear-web` renders it at the crossing
    /// boundary via `From<StorageError>`.
    #[error("conflict: {0:?}")]
    Conflict(peisear_i18n::MessageKey),

    /// The proposed write fails a domain rule before the SQL
    /// constraint catches it. Distinct from `Database(...)` so the
    /// web layer can map it to `400 Bad Request` instead of
    /// `500 Internal Server Error`. Carries a
    /// [`peisear_i18n::MessageKey`], not a rendered `String`
    /// (`I18N-006` §5) — same rationale as `Conflict` above.
    #[error("validation: {0:?}")]
    Validation(peisear_i18n::MessageKey),
}

pub type StorageResult<T> = Result<T, StorageError>;

/// The outcome of a write guarded by an optimistic-lock stamp
/// (`RACE-002`): either it was written, or the row's `updated_at` was no
/// longer the one the caller read and **nothing was written**.
///
/// A write guarded by a stamp is one the caller read a row's `updated_at`
/// for, and asks the storage layer to apply only if the row still carries
/// exactly that value. The comparison happens *in* the write -- either as
/// a `WHERE` predicate on the one statement, or, for a write that is
/// several statements, under a `BEGIN IMMEDIATE` transaction that holds
/// the write lock from the stamp's read to the commit -- rather than in
/// the caller, ahead of it, against a value read earlier. A missing row is
/// still [`StorageError::NotFound`]; only "the row is there and has
/// moved" is [`Guarded::Stale`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Guarded<T> {
    /// The stamp still matched (or none was supplied) and the write landed.
    Written(T),
    /// The row's stamp had moved; carries its current value, so a caller
    /// can build the conflict a stale page is owed.
    Stale {
        current_updated_at: chrono::DateTime<chrono::Utc>,
    },
}

impl<T> Guarded<T> {
    /// For an unguarded call (no stamp supplied), where `Stale` cannot
    /// occur: the value written.
    pub(crate) fn unguarded(self) -> T {
        match self {
            Self::Written(v) => v,
            Self::Stale { .. } => unreachable!("no stamp was supplied, so nothing can be stale"),
        }
    }
}

/// `None` (no stamp) always matches; `Some` must equal the row's value
/// exactly, as `check_optimistic_lock` always compared them.
pub(crate) fn stamp_matches(
    expected: Option<chrono::DateTime<chrono::Utc>>,
    current: chrono::DateTime<chrono::Utc>,
) -> bool {
    expected.is_none_or(|e| e == current)
}

/// A single-statement guarded write matched zero rows. Read the row
/// again -- *after* the failed write, so it cannot reintroduce the race --
/// to say which of the two outcomes it was: gone or not visible to this
/// caller ([`StorageError::NotFound`], exactly as an unguarded zero-row
/// write always was), or present with a different stamp ([`Guarded::Stale`]).
///
/// `table` and `scope_column` are literals at every call site.
pub(crate) async fn zero_rows_outcome<'e, E, T>(
    executor: E,
    table: &str,
    id: &str,
    scope: Option<(&str, &str)>,
) -> StorageResult<Guarded<T>>
where
    E: sqlx::Executor<'e, Database = dialect::Database>,
{
    let sql = match scope {
        Some((col, _)) => format!("SELECT updated_at FROM {table} WHERE id = ? AND {col} = ?"),
        None => format!("SELECT updated_at FROM {table} WHERE id = ?"),
    };
    let sql = dialect::sql(&sql);
    let mut q = sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(&sql).bind(id);
    if let Some((_, value)) = scope {
        q = q.bind(value);
    }
    match q.fetch_optional(executor).await? {
        None => Err(StorageError::NotFound),
        Some(current_updated_at) => Ok(Guarded::Stale { current_updated_at }),
    }
}
