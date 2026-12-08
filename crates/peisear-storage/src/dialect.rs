//! The dialect seam (`DIA-002`, `RFC 018` P2) — the one place a
//! second storage backend would attach, built with **no PostgreSQL
//! code**: not a query, not a migration, not a connection string.
//!
//! `sqlite` is this crate's default feature and the only one with
//! real code behind it; `postgres` is additive, off by default, and
//! exists so the crate compiles against `sqlx`'s own PostgreSQL
//! driver with nothing wired to it yet. Measured 2026-10-17: one
//! `Pool` alias (below), zero compile-time `sqlx::query!` macros
//! anywhere under `src/` (every query in this crate is a runtime
//! string, which is the only reason a dialect seam is feasible at
//! all — a macro checks its SQL against one database at compile
//! time, and none of this crate's query call sites do), and **131**
//! runtime `sqlx::query`/`query_as`/`query_scalar` call sites in
//! production code (`src/`, excluding `tests.rs` and `src/**/tests/`)
//! — the figure that matters for what a dialect module would need to
//! abstract, since test helpers are not the seam. **176** including
//! this crate's own tests, for completeness; that is not the number
//! above, and the two should never be quoted interchangeably (round 2,
//! `DIA-002` §9 — an earlier draft of this sentence said 148, which
//! was neither population, found only because the report this module
//! shipped beside had already measured both correctly).
//!
//! **What this module owns, and why each piece is here rather than
//! left where it was:**
//!
//! - **[`Pool`]** — the one alias every query function already took
//!   by reference; swapping it is the entire point of a seam.
//! - **The trigger error-code translation** (`DIA-001`) — genuinely
//!   backend-specific: SQLite's `RAISE` carries no machine-readable
//!   code, so the code travels inside the message as a bracketed
//!   prefix; PostgreSQL's `RAISE EXCEPTION … USING ERRCODE = '…'`
//!   would carry a real one, needing a different translation
//!   function entirely, not a parameter on this one.
//! - **The transaction seam** (`CON-005`) — `begin_guarded`,
//!   `for_update`, `lock_scope` and `user_capacities`'s own
//!   advisory-lock wrapper (all `pub(crate)`, not doc-linkable here)
//!   replace the fourteen call sites that used to open
//!   `pool.begin_with("BEGIN IMMEDIATE")` directly, a literal valid
//!   on SQLite and a syntax error on PostgreSQL.
//!
//! **What this module deliberately does not own — left unabstracted
//! for `P3`, not forgotten (§3's own warning: a guess written into a
//! trait is harder to remove than one left out):**
//!
//! - **Placeholder style.** SQLite's runtime queries use `?`;
//!   PostgreSQL needs `$1, $2, …`. Abstracting this for real would
//!   mean touching every one of the 131 production call sites named
//!   above — `DIA-002` §7's own stop condition — so it is named here
//!   and left exactly as it is. `P3` is where a second real
//!   implementation exists to abstract *against*, not guess at.
//! - **Every runtime query itself.** `sqlx::query(…)`'s runtime API
//!   does not validate SQL text against a specific database at
//!   compile time, so SQLite-flavoured SQL compiles unchanged
//!   regardless of which feature is active. `pool::migrate` (`PG-002`)
//!   now applies a real, ported PostgreSQL schema — `?` placeholders
//!   and SQLite date functions are `PG-004`'s, 295 occurrences across
//!   20 files — so every one of those queries now fails at *runtime*
//!   against the real server `pool::connect` (`PG-001`) reaches,
//!   rather than never reaching a point where failing was possible.
//!
//! **`#[cfg(feature = "postgres")]` lives in eleven files outside this
//! module and `pool.rs`, at 22 sites** (`DIA-004`, measured
//! 2026-11-03; this paragraph used to claim none, which was false).
//! **Fourteen are production query pairs** — a second, PostgreSQL-only
//! SQL body beside the SQLite one, the health and sustainability
//! queries among them — in `user_burnout.rs` (3), `personal_
//! metrics.rs` (3), `metrics_snapshots.rs` (1), `user_metrics_
//! snapshots.rs` (1), `sprints.rs` (2), `issue_events.rs` (1) and
//! `project_health.rs` (2), plus `issues.rs` (1: a single token
//! spliced into one shared query, not a second body). **Eight are
//! test-only**: `lib.rs`'s own `con005_transaction_seam_tests` module
//! declaration; `optimistic_lock_guards.rs`'s two connection helpers,
//! themselves outside that file's own `mod tests` but compiled only
//! because the whole file is `#[cfg(test)]` from `lib.rs`; and
//! `pool.rs`'s own test submodule, `pool/tests.rs` (five sites) — a
//! different file by path, though `pool.rs`'s own declared `mod
//! tests`.
//!
//! **Why they are there, stated so nobody "cleans up" a shape the
//! placeholder seam cannot hold**: three distinct reasons, not one.
//! Most are date/time functions — SQLite's `julianday`/`datetime(…)`
//! against PostgreSQL's `EXTRACT(EPOCH FROM …)`/`now() + …::interval`,
//! a class [`sql`]'s own rewriter cannot reach because it parses
//! placeholders, not SQL grammar. `sprints.rs`'s own `lock_issue_set_
//! for_sprint` is a second reason: SQLite's whole-database lock from
//! `BEGIN IMMEDIATE` already covers what this would do, so its SQLite
//! body is a no-op, while PostgreSQL needs an explicit `SELECT …
//! FOR UPDATE`. `sprints.rs`'s own `capture_record` is a third:
//! SQLite's `INSERT OR REPLACE` has no PostgreSQL equivalent — named
//! again, with the semantics this one costs, in the paragraph below.
//!
//! **Decided 2026-11-03 (`DIA-004`), so this is not reopened by whoever
//! next finds the pairs: no seam helper for any of the three, and the
//! pairs stay.** The placeholder rewriter earned [`sql`] because
//! placeholders are one mechanical class; these are not one class. Only
//! the date/time group is mechanical, and covering it would need a
//! vocabulary of SQL fragments — trading a query you can read for a
//! small DSL you cannot. The other two are **semantic** differences, not
//! translations: a whole-database lock is not a row lock, and
//! `OR REPLACE` is not `ON CONFLICT`. A helper would hide exactly the
//! difference a reader needs to see.
//!
//! **What makes a paired body safe here is not a helper but the suite.**
//! `049`'s one-suite-two-backends arrangement runs all 34 `peisear-web`
//! integration binaries under `--no-default-features --features postgres`
//! as well as the default build (`test.yml:1022-1054`), so a pair that
//! drifts in a way that changes behaviour fails a test. **Note where that
//! coverage does *not* come from**: this crate's own 31 `--lib` tests
//! cover `dialect`, `pool`, `optimistic_lock_guards`, `migration_drift`
//! and `search` only — **none** of the modules holding the pairs above.
//! Read "31 storage tests" as covering the seam, never the queries.
//!
//! **A separate, narrower claim about five files' own signatures**
//! (not about `#[cfg]` scattering): [`Database`], [`Tx`] or
//! [`Connection`] in place of a hard-coded SQLite type, found in two
//! passes by building with `postgres` selected and reading what
//! still failed. **Sixteen such references exist today** — measured
//! by qualified path (`dialect::Database`/`dialect::Tx`/`dialect::
//! Connection`), not the bare word, which also names `sqlx::Error`'s
//! own `Database` variant and this crate's own
//! [`crate::StorageError::Database`] unrelatedly — across `lib.rs`
//! (1), `teams.rs` (2), `sprints.rs` (9, the file's own growth since
//! this count was last taken), `user_capacities.rs` (3) and `issue_
//! events.rs` (1). **Two of the sixteen do carry a `#[cfg]`**:
//! `sprints.rs`'s own two `lock_issue_set_for_sprint` signatures,
//! named above — their own `#[cfg]` is what makes them a pair at all,
//! not a count against the type-name-only claim, which still holds
//! for the other fourteen.
//!
//! **Amended (`PG-004`) — the placeholder gap above is closed.**
//! [`sql`] rewrites `?N` / bare `?` to `$N`, a parser rather than a
//! guess, so none of this crate's production call sites needed
//! hand-editing into two spellings: **284** at the round's own close
//! (measured 2026-10-20, excluding comment lines), down from **289**
//! measured earlier in the same round and **295** the round opened
//! with (2026-10-18, before excluding comment lines) — the five-site
//! drop from 289 to 284 is [`stale_guard`] moving each guard's second
//! `?N` occurrence into a function call, not five placeholders left
//! untranslated. **284 is the number this file's own count should
//! ever be checked against; 289 and 295 are both superseded, named
//! here only so a reader who finds either elsewhere knows which round
//! produced it and why it changed** — the same discipline this
//! module's own opening paragraph already states for a different
//! pair of numbers (131 vs. 176): the two should never be quoted
//! interchangeably. A handful of queries still carry a genuine
//! per-backend difference no
//! placeholder rewrite reaches — SQLite's date functions, its
//! implicit `rowid`, `INSERT OR REPLACE`, an explicit per-row lock
//! where SQLite's own whole-database one already covers it
//! (`sprints.rs`'s `lock_issue_set_for_sprint`, `DIA-004`) — and
//! those are named and justified at each call site rather than
//! guessed at here;
//! [`stale_guard`] is the one such difference that lives in this
//! module, since (like the trigger-code translation above) it is
//! reused across more than one call site.
//!
//! **A third backend's own scattering figure (`MDB-001`, measured
//! 2026-12-04), the same scope `DIA-004`'s own "22 sites, eleven
//! files" paragraph above already defines for PostgreSQL** (outside
//! this module and `pool.rs`, both of which carry the per-backend
//! bodies by design rather than by scattering):
//! `#[cfg(feature = "mariadb" ...)]` appears **28** times across
//! **10** files (`grep -rn 'feature = "mariadb"' src/ --include="*.rs"
//! | grep -v '/tests\.rs:\|/tests/\|mariadb_tests\|dialect\.rs:\|
//! pool\.rs:' | wc -l`): `personal_metrics.rs` (6), `project_
//! health.rs` (5), `user_burnout.rs` (5), `pool.rs`'s own test-only
//! `TestDatabase`/`connect_isolated_test_database` mirror aside,
//! `optimistic_lock_guards.rs` (2), `session_generation_write_race.rs`
//! (2), `sprints.rs` (2), `metrics_snapshots.rs` (2), `user_metrics_
//! snapshots.rs` (2), `issue_events.rs` (1), `issues.rs` (1). Not
//! directly comparable to PostgreSQL's own 22/eleven — a MariaDB
//! query body often needs its own bind-call `#[cfg]` arm too
//! (`NOW() - INTERVAL ? DAY` bound as a plain integer, where
//! PostgreSQL's sibling binds a formatted string), which this count
//! includes and PostgreSQL's never needed, so a larger number here
//! is not evidence of more per-backend divergence, only of counting
//! a shape PostgreSQL's own placeholder story never required.

#[cfg(any(
    all(feature = "sqlite", feature = "postgres"),
    all(feature = "sqlite", feature = "mariadb"),
    all(feature = "postgres", feature = "mariadb")
))]
compile_error!(
    "peisear-storage: `sqlite`, `postgres` and `mariadb` are alternatives, not additions. \
     Build with `--no-default-features --features postgres` to select PostgreSQL, or \
     `--no-default-features --features mariadb` to select MariaDB."
);

#[cfg(not(any(feature = "sqlite", feature = "postgres", feature = "mariadb")))]
compile_error!(
    "peisear-storage: no storage backend selected. Enable exactly one of the `sqlite` \
     (default), `postgres`, or `mariadb` features."
);

/// The active backend's pool type. Every query function in this crate
/// takes `&Pool` (or `Pool`) rather than a concrete `SqlitePool` —
/// this alias is the entire reason that was never a cosmetic choice.
#[cfg(feature = "sqlite")]
pub type Pool = sqlx::SqlitePool;

#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub type Pool = sqlx::PgPool;

#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub type Pool = sqlx::MySqlPool;

/// The active backend's `sqlx::Database` marker type.
///
/// **Found while proving the seam, not designed in advance**: a
/// handful of functions across the crate (`lib.rs`, `teams.rs`,
/// `sprints.rs`, `user_capacities.rs`, `issue_events.rs`) are generic over
/// `E: sqlx::Executor<'e, Database = sqlx::Sqlite>` or take
/// `tx: &mut sqlx::Transaction<'_, Sqlite>` directly, hard-coding
/// `Sqlite` the same way the old, un-aliased `Pool` field would have.
/// Every one of the eleven occurrences is a type bound or a parameter
/// annotation — no SQL text, no query, no migration — so repointing
/// them at [`Database`]/[`Tx`] is the same class of fix as [`Pool`]
/// itself, not a second abstraction invented for this round. Found by
/// building with `postgres` selected and reading the 82 resulting
/// errors, not by searching for the pattern first — `cargo check`
/// found this gap before any manual read would have.
#[cfg(feature = "sqlite")]
pub type Database = sqlx::Sqlite;

#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub type Database = sqlx::Postgres;

/// MariaDB's own body of [`Database`] (above). `sqlx`'s MariaDB
/// support lives in its MySQL driver (`sqlx::MySql`) -- there is no
/// separate `sqlx::MariaDb` marker type; the wire protocol the two
/// servers share is what the driver targets, not a server name.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub type Database = sqlx::MySql;

/// The active backend's transaction type, parameterised the same way
/// [`sqlx::Transaction`] itself is.
pub type Tx<'c> = sqlx::Transaction<'c, Database>;

/// The active backend's raw connection type. `sprints.rs` took three
/// functions a `&mut sqlx::SqliteConnection` directly (not through a
/// pool or a transaction) — the same hard-coding [`Database`]/[`Tx`]
/// above fix, found the same way: building with `postgres` selected
/// and reading what still failed after those two landed.
pub type Connection = <Database as sqlx::Database>::Connection;

/// `PG-004`: the mechanical half of the queries round. SQLite's runtime
/// queries write `?N` (a numbered placeholder, reusable — the same
/// number may appear twice, binding the same value twice) or a bare
/// `?` (a positional placeholder, one per occurrence, in binding
/// order); PostgreSQL needs `$N` for both, numbered. This function is
/// the one place that difference is paid, so none of the 295 `?N` and
/// 8 bare `?` occurrences across `src/` (measured 2026-10-18,
/// `rfcs/handoffs/048-the-postgresql-schema/PG-004-the-queries.md`
/// §1) had to be hand-edited into two spellings.
///
/// **`pub`, not `pub(crate)`, since `CON-003`**: `peisear-web`'s own
/// lock-test files hold raw `sqlx::query`/`query_as` calls written in
/// SQLite's own `?N` syntax directly (reading a row back to assert on
/// it, bypassing this crate's own query functions on purpose, the
/// same reason `optimistic_lock_guards.rs`'s own tests do). Those
/// calls need the identical translation every production call site
/// already gets; duplicating this function's own logic in a second
/// crate for the same reason `PG-004` wrote it once here would be the
/// exact defect this function exists to prevent, just moved.
///
/// **The call-site shape is always the same two lines**, on both
/// backends:
///
/// ```ignore
/// let sql = dialect::sql(r#"SELECT ... WHERE id = ?1"#);
/// sqlx::query(&sql).bind(id).execute(pool).await?;
/// ```
///
/// Not one token, as `PG-004` §2 first asked for: `sqlx::query`'s own
/// `Query<'q, DB, A>` borrows its SQL text for exactly `'q`, so a
/// function returning the rewritten text could not also return the
/// `Query` built from it without either leaking the rewrite on every
/// call (unbounded, with traffic) or caching it behind a lock (paid
/// on every query, including SQLite's, for PostgreSQL's benefit alone).
/// Binding the rewritten text to a name first, then borrowing it, pays
/// nothing extra and already has one precedent in this crate —
/// `sprints::burndown`'s own dynamically-built `IN (...)` query binds
/// its text to `done_events_query` before `sqlx::query_as` borrows it,
/// for the same reason.
///
/// Identity on SQLite: every production query is already written in
/// its own native syntax, so there is nothing to translate on that
/// branch, and [`sql`] exists so the two-line call-site shape above
/// compiles unchanged regardless of which backend is selected — no
/// `#[cfg(feature = "postgres")]` needed at any of the roughly 295
/// call sites this round touches, continuing the rule this module's
/// own doc comment states for everywhere outside it and `pool.rs`.
#[cfg(feature = "sqlite")]
pub fn sql(text: &str) -> std::borrow::Cow<'_, str> {
    std::borrow::Cow::Borrowed(text)
}

/// PostgreSQL's own body of [`sql`] (above): rewrites every `?N` /
/// bare-`?` placeholder in `text` to PostgreSQL's `$N` form, skipping
/// single-quoted string literals and `--` line comments, both of
/// which are real in this crate's query text (`sprints.rs`'s own
/// `ORDER BY` comments, `teams.rs`'s `'admin'` literal) — a `?`
/// inside either must not become a bind placeholder. `/* */` block
/// comments and a `?` inside a string literal are handled the same
/// way but are not reachable in this crate's own query text today:
/// `grep -c '/\*' src/*.rs` and
/// `grep -nE "'[^']*\?[^']*'" src/*.rs` both return zero, checked
/// 2026-10-20, and [`postgres_tests`]'s own tests exercise both
/// anyway, since the parser does not get to assume its input stays
/// this shape.
///
/// A numbered `?N` copies its digits verbatim — SQLite and
/// PostgreSQL both allow the same number to appear more than once,
/// binding the same value each time (`optimistic_lock_guards.rs`'s
/// own `(?N IS NULL OR ...)` pattern relies on exactly this), so
/// there is no renumbering to do, only the leading character. A bare
/// `?` carries no number of its own — SQLite assigns it the next
/// position in binding order — so this function counts bare `?`
/// occurrences as it finds them, left to right, and gives each the
/// next unused number. Measured 2026-10-18: no query in this crate
/// mixes the two forms, so there is no ordering question between a
/// bare `?`'s assigned number and a `?N`'s own — but this function
/// does not assume that either; it numbers bare occurrences
/// independently of whatever digits a `?N` nearby already spelled
/// out, which is only wrong if the two are mixed, a shape
/// [`postgres_tests`] also names and this crate does not have.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub fn sql(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.as_bytes().contains(&b'?') {
        return std::borrow::Cow::Borrowed(text);
    }
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(text.len() + 8);
    let mut i = 0usize;
    let mut next_bare = 0u32;
    while i < bytes.len() {
        match bytes[i] {
            b'\'' => {
                out.push(b'\'');
                i += 1;
                loop {
                    match bytes.get(i) {
                        None => break,
                        Some(b'\'') if bytes.get(i + 1) == Some(&b'\'') => {
                            out.extend_from_slice(b"''");
                            i += 2;
                        }
                        Some(b'\'') => {
                            out.push(b'\'');
                            i += 1;
                            break;
                        }
                        Some(&c) => {
                            out.push(c);
                            i += 1;
                        }
                    }
                }
            }
            b'-' if bytes.get(i + 1) == Some(&b'-') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                out.extend_from_slice(b"/*");
                i += 2;
                while i < bytes.len() && !(bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/')) {
                    out.push(bytes[i]);
                    i += 1;
                }
                if i < bytes.len() {
                    out.extend_from_slice(b"*/");
                    i += 2;
                }
            }
            b'?' => {
                i += 1;
                let digit_start = i;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
                out.push(b'$');
                if i > digit_start {
                    out.extend_from_slice(&bytes[digit_start..i]);
                } else {
                    next_bare += 1;
                    out.extend_from_slice(next_bare.to_string().as_bytes());
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    std::borrow::Cow::Owned(
        String::from_utf8(out).expect("rewriting ASCII punctuation cannot break UTF-8 boundaries"),
    )
}

/// MariaDB's own body of [`sql`] (above). The MySQL wire protocol
/// `sqlx`'s MariaDB driver speaks uses `?` natively, positional, one
/// bind per occurrence, left to right -- the same shape as SQLite's
/// own bare `?`, and the reason this branch is close to identity
/// rather than a rewrite. **Strips any digits following a `?`**
/// (`?1` -> `?`) defensively rather than assuming none remain:
/// `DIA-005` renumbered every production call site to bare `?`, so
/// this strip should never fire against real query text today, but
/// a future call site that reverts to a numbered mark would silently
/// send MariaDB a literal `?1`, which its driver does not parse as a
/// placeholder at all -- failing loudly at the query, not quietly
/// here, is worse than this one pass costing nothing when there is
/// nothing to strip. Unlike PostgreSQL's own branch, a numbered `?N`
/// is **not** a mark this crate can honour on this backend at all:
/// MySQL's protocol has no way to bind one value to two placeholder
/// occurrences the way `$N` repeated does on PostgreSQL or `?N`
/// repeated does on SQLite -- every placeholder here needs its own
/// `.bind()` call, which is `MDB-001`'s own reason [`stale_guard`]
/// (below) is redesigned on all three backends rather than given a
/// fourth, MariaDB-only shape.
///
/// **Also rewrites `BIGINT` -> `SIGNED`, a second mechanical pass
/// over the same text** (`MDB-001`): five call sites across
/// `issues.rs`, `sprints.rs` and `personal_metrics.rs` write
/// `CAST(… AS BIGINT)` in query text shared across every backend (no
/// `#[cfg]` of their own, unlike the per-backend pairs this module's
/// own doc comment already names) — valid on SQLite (loose type
/// affinity) and PostgreSQL (`BIGINT` is a real type name there
/// too), but a bare `ERROR 1064` on MariaDB, confirmed directly:
/// `CAST(x AS BIGINT)` is not one of the type names its `CAST`
/// accepts at all, `CAST(x AS SIGNED)` is the nearest-shaped
/// built-in it does. A vocabulary difference for the identical cast,
/// not a semantic one — the same class of mechanical fix
/// placeholder rewriting already is, so it lives here rather than as
/// a sixth per-backend pair.
///
/// **Also rewrites `TEXT` -> `CHAR`, the same class of fix** (`MDB-004`):
/// MariaDB's `CAST` has no `TEXT` target either. Unlike `BIGINT` ->
/// `SIGNED`, this rule has **no production call site at all**: every
/// site it rewrites is a test-only helper reading a column back
/// generically for an assertion. (The earlier wording here gave a live
/// `grep` count of `AS TEXT` under `crates/*/src`, which this very
/// sentence then falsified by containing the string. `MDB-004` review
/// Finding 4; same class as `SUP-006`'s own Finding 1.) It is kept here rather than
/// inlined into those two test files for the same reason `BIGINT` ->
/// `SIGNED` is: one mechanical pass over this backend's own text,
/// not a second mechanism beside it (`RFC 022`).
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub fn sql(text: &str) -> std::borrow::Cow<'_, str> {
    // Checks for `BIGINT` and `TEXT` too, not only `?` -- found
    // directly: a query carrying `CAST(… AS BIGINT)` or `CAST(… AS
    // TEXT)` but no placeholder at all would otherwise take this
    // early return unrewritten, reaching MariaDB's own `ERROR 1064`
    // the same as if this pass did not exist. No production query
    // happens to have this shape today (every `CAST(… AS BIGINT)`
    // site also binds at least one parameter), but the early return
    // must not assume that stays true the way the rest of this
    // function's own doc comment already declines to assume things
    // about this crate's query text it has not checked.
    if !text.as_bytes().contains(&b'?') && !text.contains("BIGINT") && !text.contains("TEXT") {
        return std::borrow::Cow::Borrowed(text);
    }
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(text.len());
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'\'' => {
                out.push(b'\'');
                i += 1;
                loop {
                    match bytes.get(i) {
                        None => break,
                        Some(b'\'') if bytes.get(i + 1) == Some(&b'\'') => {
                            out.extend_from_slice(b"''");
                            i += 2;
                        }
                        Some(b'\'') => {
                            out.push(b'\'');
                            i += 1;
                            break;
                        }
                        Some(&c) => {
                            out.push(c);
                            i += 1;
                        }
                    }
                }
            }
            b'-' if bytes.get(i + 1) == Some(&b'-') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                out.extend_from_slice(b"/*");
                i += 2;
                while i < bytes.len() && !(bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/')) {
                    out.push(bytes[i]);
                    i += 1;
                }
                if i < bytes.len() {
                    out.extend_from_slice(b"*/");
                    i += 2;
                }
            }
            b'?' => {
                out.push(b'?');
                i += 1;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
            }
            b'B' if bytes[i..].starts_with(b"BIGINT") => {
                out.extend_from_slice(b"SIGNED");
                i += "BIGINT".len();
            }
            b'T' if bytes[i..].starts_with(b"TEXT") => {
                out.extend_from_slice(b"CHAR");
                i += "TEXT".len();
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    std::borrow::Cow::Owned(
        String::from_utf8(out).expect("stripping ASCII digits cannot break UTF-8 boundaries"),
    )
}

/// `PG-004` §3: the optimistic-lock guard's own stale-check fragment,
/// always `updated_at` against the placeholder numbered `n` — five
/// call sites, three entities (`projects::update_guarded`,
/// `projects::delete_guarded`, `sprints::update_guarded`,
/// `sprints::delete_guarded`, `user_capacities::delete_guarded`).
/// SQLite compares both sides through `julianday(...)`, which parses
/// both text and numeric forms of a timestamp into one canonical
/// value — `projects::update_guarded`'s own doc comment states why: a
/// SQLite-only concern, since `updated_at` is `TEXT` there and the
/// column's own stored format and the bound `expected`'s encoded
/// format are not guaranteed to agree byte-for-byte.
///
/// **`COALESCE(?{n}, updated_at)`, not a separate `? IS NULL OR …`
/// (`MDB-001`)** — every one of the five call sites used to wrap this
/// fragment in `(? IS NULL OR {stale_guard(n)})`, with that leading
/// `?` and this fragment's own `?{n}` both referring to the *same*
/// bound `expected`, read twice from one `.bind()` call — exactly the
/// reused-mark shape `DIA-005` eliminated from this crate's own
/// production query text everywhere it could find it by reading the
/// text directly, except here, where the mark was never a literal
/// `?1` in a `.rs` file for that round's own tooling to find — it was
/// assembled by this function, called with an explicit `n`. MariaDB's
/// own placeholder (below) cannot honour a reused mark at all: MySQL's
/// wire protocol binds one value per `?`, strictly positional, with
/// no numbered form to repeat the way SQLite's `?N` or PostgreSQL's
/// `$N` can. Folding the null-check into the comparison itself removes
/// the second reference, on every backend, not only MariaDB's: if
/// `expected` is `NULL`, `COALESCE` substitutes `updated_at`, so both
/// sides compare equal for any row (the "no guard requested" case,
/// identical to the old `? IS NULL` branch); if `expected` is `Some`,
/// `COALESCE` passes it through unchanged (identical to the old
/// comparison branch). Each of the five call sites still passes `n`
/// as the position `expected` is bound at — unchanged, since removing
/// the wrapper's own leading `?` removes exactly the occurrence that
/// used to sit before this fragment, leaving `expected`'s own position
/// in the bind list exactly where it already was.
#[cfg(feature = "sqlite")]
pub(crate) fn stale_guard(n: u32) -> String {
    format!("julianday(updated_at) = julianday(COALESCE(?{n}, updated_at))")
}

/// PostgreSQL's own body of [`stale_guard`] (above): plain equality,
/// no function needed. `updated_at` is a native `TIMESTAMPTZ` there,
/// and the bound `expected: Option<DateTime<Utc>>` is encoded the
/// same way by `sqlx`'s own PostgreSQL driver — never text, so there
/// is no format to reconcile and nothing for a wrapping function to
/// normalise. `COALESCE(${n}, updated_at)`, same reason as the
/// SQLite body above — folds the call site's own former `$N IS NULL
/// OR …` null-check into this one comparison.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub(crate) fn stale_guard(n: u32) -> String {
    format!("updated_at = COALESCE(${n}, updated_at)")
}

/// MariaDB's own body of [`stale_guard`] (above): plain equality,
/// same reason as PostgreSQL's — `updated_at` is a native
/// `DATETIME(6)` there too (`0001`'s own porting note in
/// `migrations-mariadb/`), so there is no text format to reconcile.
/// **`n` is unused, not a typo** — MariaDB's own placeholder is
/// always a bare `?` ([`sql`]'s own doc comment above states why a
/// numbered mark cannot be honoured on this backend at all), so this
/// body carries the same signature as the other two for one shared
/// call-site shape across all three backends, while actually
/// emitting the single bare mark [`sql`] expects to find.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub(crate) fn stale_guard(_n: u32) -> String {
    "updated_at = COALESCE(?, updated_at)".to_string()
}

/// `CON-005`: the transaction seam `BEGIN IMMEDIATE` itself needed.
/// Fourteen production call sites opened `pool.begin_with("BEGIN
/// IMMEDIATE")` directly — SQLite-only syntax, a syntax error on
/// PostgreSQL (`42601`), found by `CON-002` reaching one of them in a
/// real `postgres` CI run for the first time. Every one of the
/// fourteen now opens its transaction through [`begin_guarded`]
/// instead, and takes whichever of `for_update`, [`lock_scope`] or
/// `user_capacities`'s own advisory-lock wrapper its own classified
/// shape needs (`CON-005` round 1's own classification, accepted with
/// one correction in review): a single row that already exists and
/// races only against itself, a sibling set that already exists
/// scoped by a shared key, or a predicate against a row that may not
/// exist at all. **SQLite's own branch of every one of these
/// functions is `BEGIN IMMEDIATE` or a no-op, byte for byte, unmoved
/// by this round** — the SQLite path loses nothing, `RFC 018`'s own
/// condition at every phase.
///
/// `pub`, not `pub(crate)` (`SUP-002`): `race_guards.rs` needs the
/// exact mechanism a guarded write holds to simulate one being held,
/// the same reason it was worth exporting rather than a test-only
/// reimplementation of `BEGIN IMMEDIATE`-or-nothing that could drift
/// from the real seam.
#[cfg(feature = "sqlite")]
pub async fn begin_guarded(pool: &Pool) -> crate::StorageResult<Tx<'static>> {
    Ok(pool.begin_with("BEGIN IMMEDIATE").await?)
}

/// PostgreSQL's own body of [`begin_guarded`] (above). A plain
/// transaction — the lock comes from whichever of [`for_update`],
/// [`lock_scope`] or the advisory lock the call site asks for next,
/// not from how the transaction itself is opened; PostgreSQL's MVCC
/// has no mode analogous to `BEGIN IMMEDIATE`'s upfront write lock.
///
/// **`SET TRANSACTION ISOLATION LEVEL READ COMMITTED`, explicit**
/// (`ISO-001`, `NFR-CONC-008`, `RFC 031` `§3`): this is already
/// PostgreSQL's own server default, so this statement changes no
/// behaviour here — the point is that the level stops being an
/// inherited default and becomes a stated invariant equal across
/// every backend that has one to set. Must be the first statement
/// after `BEGIN`, before any query touches data (measured against a
/// real `postgres:17` server: issuing it here, before `SET LOCAL`
/// below, succeeds cleanly) — PostgreSQL refuses to change a
/// transaction's isolation level once it has executed its first
/// query, so this ordering is not cosmetic.
///
/// **`SET LOCAL lock_timeout = '5s'`, required, not optional**
/// (`CON-005` round 1 §4, accepted in review): every lock this seam
/// takes is PostgreSQL's first real lock-wait in this crate, and left
/// unbounded a blocked transaction would hang rather than fail — a
/// failure mode [`pool::connect`]'s own `busy_timeout(5s)` already
/// rules out for SQLite. The number matches that one rather than
/// inventing a second to justify. Checked against whether this
/// changes what an error means to a caller, not assumed: neither
/// backend's [`crate::StorageError`] carries a busy/timeout-specific
/// variant, so a SQLite busy timeout and PostgreSQL's `55P03`
/// (`lock_not_available`) both already land on the same
/// `StorageError::Database(...)` a caller gets on contention today —
/// a new bound on this backend, not a new meaning for the error it
/// produces.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub async fn begin_guarded(pool: &Pool) -> crate::StorageResult<Tx<'static>> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SET LOCAL lock_timeout = '5s'")
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

/// MariaDB's own body of [`begin_guarded`] (above). A plain
/// transaction, same reasoning as PostgreSQL's — the lock comes from
/// whichever of [`for_update`], [`lock_scope`] or
/// [`lock_user_capacity_scope`] the call site asks for next, not
/// from how the transaction itself opens.
///
/// **`SET SESSION TRANSACTION ISOLATION LEVEL READ COMMITTED`, issued
/// before `BEGIN`, not after** (`ISO-001`, `NFR-CONC-008`, `RFC 031`
/// `§3`): measured directly against a real `mariadb:11` server with a
/// two-session collision matching `RFC 031` `§2`'s own matrix —
/// setting this statement *after* `BEGIN` (even immediately, before
/// any read) left the transaction's snapshot unaffected and `1020`
/// still fired; moving the same statement to run *before* `BEGIN`
/// stopped it. MariaDB's isolation level is a property of the
/// transaction about to start, not one this server lets a caller
/// retarget once a transaction is already open — unlike PostgreSQL's
/// own body above, where `SET TRANSACTION ISOLATION LEVEL` is legal
/// as the first statement *inside* the transaction it governs. This
/// is why this body acquires its own connection rather than calling
/// `pool.begin()` directly: the level must be set on the connection
/// while it is still outside any transaction.
///
/// **`SET SESSION innodb_lock_wait_timeout = 5`, not `SET STATEMENT
/// … FOR` per call** — a measured, named divergence from PostgreSQL's
/// `SET LOCAL`, not an oversight: MariaDB has no transaction-scoped
/// form of this variable at all — `SET LOCAL` is documented as a
/// synonym for `SET SESSION` on this backend (both set the
/// *session's* value, confirmed directly: a value set inside one
/// transaction was still in effect after that transaction committed,
/// in a fresh statement on the same connection), so there is no
/// "reverts automatically at commit" behaviour to lean on the way
/// PostgreSQL's own comment describes. Setting it here lets it carry
/// on this pooled connection past this one transaction, onto whatever
/// the next caller to borrow this connection runs — accepted rather
/// than worked around, because every caller of [`begin_guarded`]
/// wants the same 5-second bound anyway (the same reasoning
/// PostgreSQL's own comment gives for the number), so a connection
/// that keeps carrying it forward converges on the one value this
/// crate would set regardless of how many times it runs. **The
/// isolation level carries forward on this pooled connection for the
/// identical reason**, and that is the desired outcome, not a side
/// effect to guard against: every caller of [`begin_guarded`] wants
/// `READ COMMITTED` too. The one real difference from PostgreSQL's
/// own bound: an *unrelated* query that reuses this same pooled
/// connection afterward and happens to block on a lock for a reason
/// of its own now also times out at 5 seconds rather than MariaDB's
/// own default of 50 — named here rather than left to be
/// rediscovered as a mystery timeout, per the same
/// `StorageError::Database(...)` reasoning PostgreSQL's own comment
/// already gives for why this changes timing, not meaning.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub async fn begin_guarded(pool: &Pool) -> crate::StorageResult<Tx<'static>> {
    let mut conn = pool.acquire().await?;
    sqlx::query("SET SESSION TRANSACTION ISOLATION LEVEL READ COMMITTED")
        .execute(&mut *conn)
        .await?;
    let mut tx = Tx::begin(conn, None).await?;
    sqlx::query("SET SESSION innodb_lock_wait_timeout = 5")
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

/// `CON-005` Group A/D: PostgreSQL's row-lock clause, spliced onto
/// the end of a `SELECT` a call site already issues as its lead read
/// inside a transaction [`begin_guarded`] opened — for a guarded
/// write that races only against another write of the *same* row,
/// which already exists (an `insert` always precedes any caller of
/// this). The empty string on SQLite: `BEGIN IMMEDIATE` already holds
/// the whole-database write lock before this statement would run, so
/// there is nothing for a row-level clause to add there, and SQLite
/// has no `FOR UPDATE` syntax to spell regardless.
#[cfg(feature = "sqlite")]
pub(crate) fn for_update() -> &'static str {
    ""
}

/// PostgreSQL's own body of [`for_update`] (above).
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub(crate) fn for_update() -> &'static str {
    " FOR UPDATE"
}

/// MariaDB's own body of [`for_update`] (above): the identical
/// standard-SQL `FOR UPDATE` row-lock clause, supported by InnoDB
/// (the only engine this schema uses) the same way PostgreSQL's own
/// row locking works.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub(crate) fn for_update() -> &'static str {
    " FOR UPDATE"
}

/// `search.rs`'s `LIKE ... ESCAPE` clause (`MDB-005` Finding B):
/// [`search::escape_like_meta`](crate::search) prefixes each LIKE
/// meta-character, backslash included, with a literal backslash, so
/// the clause must declare backslash as the escape character. SQLite
/// and PostgreSQL read a string literal's own backslash as itself —
/// `'\'` already names one backslash. MariaDB's default `sql_mode`
/// does not: inside a string literal `\` is itself an escape
/// introducer, so `'\'` never finds its closing quote and the rest of
/// the statement parses as SQL (`1064`). `'\\'` is MariaDB's own
/// escaped-backslash spelling of the same single character, so this
/// changes only the clause's spelling, not what either side of the
/// comparison matches — `escape_like_meta` is untouched and identical
/// across all three backends.
#[cfg(feature = "sqlite")]
pub(crate) fn like_escape() -> &'static str {
    r"ESCAPE '\'"
}

/// PostgreSQL's own body of [`like_escape`] (above): identical to
/// SQLite's, since PostgreSQL's string literal syntax reads a lone
/// `\` the same way.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub(crate) fn like_escape() -> &'static str {
    r"ESCAPE '\'"
}

/// MariaDB's own body of [`like_escape`] (above): the doubled
/// backslash its string-literal parser decodes to one.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub(crate) fn like_escape() -> &'static str {
    r"ESCAPE '\\'"
}

/// `CON-005` Group B: lock every row of `table` sharing `key`'s value
/// in `column`, before any of them is read — for an aggregate
/// predicate over sibling rows that **all already exist** (a team's
/// sprints, a team's memberships), scoped by a shared key the self
/// row is always a member of. A no-op on SQLite, matching
/// `for_update`'s own reasoning: `BEGIN IMMEDIATE` already holds
/// the lock this would otherwise take. `table`/`column` are call-site
/// literals, never attacker- or user-influenced text — only `key`
/// carries a caller's value, and it is bound, never interpolated.
///
/// **Locks in `order_by`'s own order** (`CON-005` round 1 review §4's
/// own requirement): the one deadlock shape a mechanism that locks a
/// *set*, rather than a single row, introduces is two transactions
/// acquiring an overlapping set's rows in different orders. Nothing
/// in this crate's schema lets two different scopes' row-sets
/// overlap today (`sprints`/`team_memberships` are both partitioned
/// by `team_id`, so two different keys lock disjoint rows), but a
/// deterministic order costs nothing and is asked for regardless of
/// whether today's schema can reach the shape it prevents. Not
/// hardcoded to `id`: `team_memberships` has no such column (its
/// primary key is `(team_id, user_id)`), found by this function's own
/// first real run against a server, not read from the schema first —
/// `42703`, `column "id" does not exist`.
///
/// `pub`, not `pub(crate)` (`SUP-002`, same reason as
/// [`begin_guarded`]): `race_guards.rs` needs this exact scope lock to
/// simulate one being held, not a reimplementation.
#[cfg(feature = "sqlite")]
pub async fn lock_scope(
    _tx: &mut Tx<'_>,
    _table: &str,
    _column: &str,
    _key: &str,
    _order_by: &str,
) -> crate::StorageResult<()> {
    Ok(())
}

/// PostgreSQL's own body of [`lock_scope`] (above).
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub async fn lock_scope(
    tx: &mut Tx<'_>,
    table: &str,
    column: &str,
    key: &str,
    order_by: &str,
) -> crate::StorageResult<()> {
    let sql = format!("SELECT 1 FROM {table} WHERE {column} = $1 ORDER BY {order_by} FOR UPDATE");
    sqlx::query(&sql).bind(key).execute(&mut **tx).await?;
    Ok(())
}

/// MariaDB's own body of [`lock_scope`] (above): the same query,
/// with MariaDB's own bare `?` in place of PostgreSQL's `$1`.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub async fn lock_scope(
    tx: &mut Tx<'_>,
    table: &str,
    column: &str,
    key: &str,
    order_by: &str,
) -> crate::StorageResult<()> {
    let sql = format!("SELECT 1 FROM {table} WHERE {column} = ? ORDER BY {order_by} FOR UPDATE");
    sqlx::query(&sql).bind(key).execute(&mut **tx).await?;
    Ok(())
}

/// `CON-005` Group C: `user_capacities`'s own advisory lock, scoped by
/// `user_id`. The one group of the three whose predicate
/// (`overlaps_existing`'s range check) can hold against a row that
/// does not exist yet — a user with zero existing capacity rows has
/// nothing for [`for_update`]/[`lock_scope`] to lock, so this is the
/// one mechanism of the three named in the handoff that does not
/// depend on a row existing to anchor a lock to. A no-op on SQLite,
/// same reasoning as the two above.
///
/// **The two-key form, not `pg_advisory_xact_lock(bigint)`**
/// (`CON-005` round 1 review §3, "a better answer than I would have
/// given"): `classid` reserves this crate's own slice of PostgreSQL's
/// advisory-lock keyspace, so a future second use of an advisory lock
/// elsewhere in this crate cannot collide with this one by picking an
/// overlapping key by accident. `1` is this round's own reservation;
/// the next one must pick a different `classid`, not reuse this one
/// for an unrelated scope. `hashtext` is PostgreSQL's own built-in
/// string hash, applied to the id the lock is actually scoped by —
/// collisions are possible (it is a 32-bit hash) but only ever cost a
/// false *contention* (two different users' saves briefly serialising
/// against each other), never a false *pass*, so a collision changes
/// nothing about correctness, only about how often two unrelated
/// users wait on each other.
#[cfg(feature = "sqlite")]
pub(crate) async fn lock_user_capacity_scope(
    _tx: &mut Tx<'_>,
    _user_id: &str,
) -> crate::StorageResult<()> {
    Ok(())
}

/// PostgreSQL's own body of [`lock_user_capacity_scope`] (above).
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub(crate) async fn lock_user_capacity_scope(
    tx: &mut Tx<'_>,
    user_id: &str,
) -> crate::StorageResult<()> {
    const CLASSID: i32 = 1;
    sqlx::query("SELECT pg_advisory_xact_lock($1, hashtext($2))")
        .bind(CLASSID)
        .bind(user_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// MariaDB's own body of [`lock_user_capacity_scope`] (above) —
/// **not** `GET_LOCK`, by measurement, not by oversight (`MDB-001`,
/// the handoff's own instruction to measure rather than assume
/// carried to this mechanism too). `GET_LOCK`/`RELEASE_LOCK` are
/// MariaDB's nearest-sounding analogue to PostgreSQL's advisory
/// lock, but they are **session-scoped, not transaction-scoped** —
/// confirmed directly: a lock taken with `GET_LOCK` was still held
/// (`IS_USED_LOCK` returned the holding connection's own id) *after*
/// a `COMMIT` on the same connection, unlike `pg_advisory_xact_lock`,
/// which PostgreSQL's own comment above relies on releasing
/// automatically at the transaction's end. A pooled connection that
/// acquired such a lock and then hit an early `return Err(...)` —
/// exactly [`insert`](user_capacities)'s own conflict path — would
/// roll back the transaction but keep the lock held on that
/// connection indefinitely, since dropping a `Transaction` only ends
/// the transaction, not the pooled connection underneath it: every
/// later caller whose request happens to borrow that same pooled
/// connection would then block on a lock nothing holding it still
/// needs, for as long as the pool keeps reusing that connection —
/// worse than merely racing without a lock at all, because it fails
/// in a way that looks like contention rather than a bug. Making
/// that safe would mean guaranteeing a matching `RELEASE_LOCK` on
/// every exit path, on the *same* physical connection the `GET_LOCK`
/// ran on, including both error returns — a correctness burden this
/// function's own three call sites were never written to carry, and
/// `CON-005`'s own transaction seam gives this backend a strictly
/// better tool instead of asking them to.
///
/// **A row lock on `users`, scoped by `user_id`, instead** — the
/// same mechanism [`for_update`]/[`lock_scope`] already use elsewhere
/// in this module, not a new one invented for this function. The
/// reason the handoff's own Group C exists at all is that
/// `overlaps_existing`'s range predicate can hold against a user
/// with zero existing capacity rows, so there is nothing for
/// [`for_update`] to anchor a lock to the way Group A's own single
/// existing row does — but `user_id` is always a foreign key into
/// `users`, and every caller of this function already holds a valid
/// `RequesterId` for an authenticated user, so **that** row always
/// exists, regardless of how many capacity rows this user has.
/// Locking it serves the identical purpose: two concurrent saves for
/// the same user both lock the same `users` row, so the second
/// necessarily waits for the first's transaction to end — ordinary
/// InnoDB row locking, confirmed directly to block a second
/// transaction for the measured duration and to release cleanly on
/// `COMMIT`, with none of `GET_LOCK`'s own leak risk, since the lock
/// is tied to the transaction the way `for_update`'s already is.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub(crate) async fn lock_user_capacity_scope(
    tx: &mut Tx<'_>,
    user_id: &str,
) -> crate::StorageResult<()> {
    sqlx::query("SELECT 1 FROM users WHERE id = ? FOR UPDATE")
        .bind(user_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// The one fact both backends' own code tables encode (`PG-003`
/// round 2, `§8`/`§9`): **"these five validations exist, in this
/// order, mapping to these five `MessageKey`s."** `sqlite` and
/// `postgres` are mutually exclusive features, so no single test can
/// ever hold both [`TRIGGER_ERROR_CODES`] and `TRIGGER_ERROR_CODES_POSTGRES`
/// in scope at once to compare them directly — round 1 read that as
/// meaning the fact itself could not be guarded, and settled for
/// "kept in sync by hand." **The features are exclusive; the fact is
/// not.** A `MessageKey` is backend-agnostic (`peisear_i18n` is a
/// dependency either way), so it lives here, unconditionally, and
/// each backend's own test asserts its table's keys equal *this* —
/// never the other backend's table, which the mutual exclusion would
/// not allow anyway, and does not need to: a sixth validation added
/// to one backend's table without a matching entry here now fails
/// that backend's own build the next time its test runs, on both
/// sides, independently.
///
/// **Test-only**: this cross-checks two `const`s' own consistency
/// with each other, not a value anything at runtime reads, so it
/// lives beside the tests that are its only callers rather than in
/// the production build either backend ships.
#[cfg(test)]
pub(crate) const VALIDATION_MESSAGE_KEYS: &[peisear_i18n::MessageKey] = &[
    peisear_i18n::MessageKey::SubIssueCannotHaveSubIssueMessage,
    peisear_i18n::MessageKey::SubIssueMustShareProjectMessage,
    peisear_i18n::MessageKey::IssueCannotBeOwnParentMessage,
    peisear_i18n::MessageKey::CannotDemoteIssueWithSubIssuesMessage,
    peisear_i18n::MessageKey::IssuePlannedEndBeforeStartMessage,
];

/// True if `known`'s own `MessageKey`s, in order, equal
/// [`VALIDATION_MESSAGE_KEYS`] — the comparison the shared list
/// exists to make possible. Takes `known` as a parameter rather than
/// reading [`TRIGGER_ERROR_CODES`]/`TRIGGER_ERROR_CODES_POSTGRES`
/// directly, the same reason [`every_raise_code_is_known`] does: a
/// test can plant a widened copy without touching a committed table.
#[cfg(test)]
pub(crate) fn message_keys_match_the_shared_list(
    known: &[(&str, peisear_i18n::MessageKey)],
) -> bool {
    known
        .iter()
        .map(|(_, k)| k)
        .eq(VALIDATION_MESSAGE_KEYS.iter())
}

/// `DIA-001`: the bracketed code every known trigger `RAISE` message
/// carries, paired with the `MessageKey` that renders the human
/// sentence alongside it. Also the registry
/// [`every_raise_code_is_known`] and
/// [`every_known_code_appears_in_a_live_trigger`] both check
/// against, so there is exactly one list to keep in sync — with
/// whatever `sqlite_master` says a fully-migrated database's triggers
/// actually raise (`DIA-001` round 3), not with any one migration
/// file. `0022` is where these five currently live, having dropped
/// and re-created `0015`/`0016`'s own four (those two are frozen
/// byte-for-byte at their `0.53.0` content and carry the original
/// prose forever) — but a future migration that touches these
/// triggers again needs no change here or in the guard, only in this
/// list and in whichever migration it lands in.
///
/// **SQLite-only** (`PG-003`): PostgreSQL carries the same five
/// `MessageKey`s in `TRIGGER_ERROR_CODES_POSTGRES` (not a doc-linkable
/// item here — it only exists under the `postgres` feature, the
/// mirror image of this `const`), a separate table rather than a
/// shared one — the two backends' own codes are different mechanisms
/// (a bracket inside the message text here, an out-of-band `ERRCODE`
/// there), not two spellings of the same identifier, so merging them
/// into one struct would be the "leaky abstraction" `dialect.rs`'s
/// own module doc already declined for the both-directions guard.
/// **The ordered list of `MessageKey`s the two tables must agree on
/// is `VALIDATION_MESSAGE_KEYS`** (test-only, so not a doc-linkable
/// item here), not each other.
#[cfg(feature = "sqlite")]
pub(crate) const TRIGGER_ERROR_CODES: &[(&str, peisear_i18n::MessageKey)] = &[
    (
        "E_SUB_ISSUE_DEPTH",
        peisear_i18n::MessageKey::SubIssueCannotHaveSubIssueMessage,
    ),
    (
        "E_SUB_ISSUE_PROJECT_MISMATCH",
        peisear_i18n::MessageKey::SubIssueMustShareProjectMessage,
    ),
    (
        "E_ISSUE_SELF_PARENT",
        peisear_i18n::MessageKey::IssueCannotBeOwnParentMessage,
    ),
    (
        "E_ISSUE_DEMOTE_HAS_SUBISSUES",
        peisear_i18n::MessageKey::CannotDemoteIssueWithSubIssuesMessage,
    ),
    (
        "E_ISSUE_PLANNED_DATE_ORDER",
        peisear_i18n::MessageKey::IssuePlannedEndBeforeStartMessage,
    ),
];

/// The code inside a `[CODE]` bracket anywhere in `msg`, if one is
/// there. **Not anchored to the start of `msg`** — measured directly
/// against a real trigger failure before trusting this: `sqlx::Error`'s
/// own `Display` is `"error returned from database: {0}"`
/// (`sqlx-core`'s `error.rs`), so the bracket this function is
/// actually asked to find never opens at position 0, only
/// `msg.contains` would have found it. `None` for any message with no
/// `[…]` at all, which is every `sqlx::Error` this function was never
/// meant to translate (a constraint violation with no trigger
/// involved, a connection error, and so on).
///
/// **SQLite-only** (`PG-003`): PostgreSQL's `RAISE EXCEPTION …
/// USING ERRCODE = '…'` carries a real out-of-band code, so the
/// postgres branch of [`translate_trigger_error`] below never calls
/// this — there is no bracket to find in a message PostgreSQL never
/// puts one in.
#[cfg(feature = "sqlite")]
pub(crate) fn trigger_error_code(msg: &str) -> Option<&str> {
    let idx = msg.find('[')?;
    let rest = &msg[idx + 1..];
    let end = rest.find(']')?;
    Some(&rest[..end])
}

/// Translate a raw `sqlx::Error` into the closest
/// [`crate::StorageError`] for sub-issue and planned-date trigger
/// violations.
///
/// **Matches a code, never prose** (`DIA-001`, 0.54.0). Before that
/// round, this function matched `msg.contains(english sentence)` —
/// brittle twice over: two of the five needles were *prefixes* of the
/// real message rather than the whole of it, so a reword landing
/// after the matched prefix would have kept passing silently, and the
/// coupling meant the English wording could never change without
/// also touching this function. SQLite's `RAISE` has no
/// machine-readable error code the way a real constraint violation
/// does, so the code is carried *inside* the message text instead, as
/// a `[E_CODE]` prefix no ordinary English sentence could be mistaken
/// for — chosen over a bare word for exactly that reason.
///
/// **The code and the live trigger both live in
/// `0022_trigger_error_codes.sql`, not in `0015`/`0016`** (round 2:
/// an in-place edit to those two broke every existing `0.53.0`
/// install, since `sqlx` refuses to re-run a migration whose
/// checksum has changed — demonstrated, not assumed, at that round's
/// review). `0022` drops and re-creates the five triggers this
/// function translates, with the identical sentence
/// [`peisear_i18n::MessageKey`] renders, now carrying the code ahead
/// of it. `0015`/`0016` keep the original prose-only text forever,
/// unreachable once `0022` has run, kept only because changing a
/// byte of either breaks every database that already applied them.
///
/// **PostgreSQL has its own body below**, not a parameter on this
/// one — `RAISE EXCEPTION … USING ERRCODE = '…'` carries a real
/// out-of-band code, so there is no bracket to parse at all on that
/// backend, which is exactly why the SQLite-only names chosen here
/// (`E_SUB_ISSUE_DEPTH`, not a number) carry no SQLite-specific
/// meaning of their own — `TRIGGER_ERROR_CODES_POSTGRES` reuses the
/// same `MessageKey`s under PostgreSQL's own `ERRCODE` strings.
#[cfg(feature = "sqlite")]
pub(crate) fn translate_trigger_error(e: sqlx::Error) -> crate::StorageError {
    let msg = e.to_string();
    if let Some(code) = trigger_error_code(&msg) {
        for (known_code, key) in TRIGGER_ERROR_CODES {
            if *known_code == code {
                return crate::StorageError::Validation(key.clone());
            }
        }
    }
    e.into()
}

/// PostgreSQL's own five validation codes (`PG-003`), the same
/// `MessageKey`s `TRIGGER_ERROR_CODES` carries for SQLite (not a
/// doc-linkable item here — `sqlite`-only), keyed by the `ERRCODE`
/// the triggers in `migrations-postgres/0022_…` raise
/// via `RAISE EXCEPTION … USING ERRCODE = '…'` rather than a bracket
/// in the message. `PE001`–`PE005`: PostgreSQL reserves no registry
/// for application-defined codes, and `PE` ("peisear error") is
/// chosen to be visibly distinct from any of PostgreSQL's own
/// built-in classes, documented in that migration's own header.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub(crate) const TRIGGER_ERROR_CODES_POSTGRES: &[(&str, peisear_i18n::MessageKey)] = &[
    (
        "PE001",
        peisear_i18n::MessageKey::SubIssueCannotHaveSubIssueMessage,
    ),
    (
        "PE002",
        peisear_i18n::MessageKey::SubIssueMustShareProjectMessage,
    ),
    (
        "PE003",
        peisear_i18n::MessageKey::IssueCannotBeOwnParentMessage,
    ),
    (
        "PE004",
        peisear_i18n::MessageKey::CannotDemoteIssueWithSubIssuesMessage,
    ),
    (
        "PE005",
        peisear_i18n::MessageKey::IssuePlannedEndBeforeStartMessage,
    ),
];

/// PostgreSQL sibling of the SQLite [`translate_trigger_error`]
/// above (`PG-003`). Reads `sqlx::Error::Database`'s own `.code()` —
/// PostgreSQL's out-of-band `ERRCODE`, the `SQLSTATE` the wire
/// protocol itself carries — rather than parsing anything out of the
/// message text, since there is no bracket to find on this backend.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub(crate) fn translate_trigger_error(e: sqlx::Error) -> crate::StorageError {
    if let sqlx::Error::Database(ref db_err) = e
        && let Some(code) = db_err.code()
    {
        for (known_code, key) in TRIGGER_ERROR_CODES_POSTGRES {
            if *known_code == code.as_ref() {
                return crate::StorageError::Validation(key.clone());
            }
        }
    }
    e.into()
}

/// MariaDB's own five validation codes (`MDB-001`), the same
/// `MessageKey`s `TRIGGER_ERROR_CODES` carries for SQLite, keyed by
/// the `SQLSTATE` the triggers in `migrations-mariadb/0022_…` raise
/// via `SIGNAL SQLSTATE '…' SET MESSAGE_TEXT = '…'`, the same
/// out-of-band mechanism PostgreSQL's own `ERRCODE` is, not a bracket
/// in the message. `PE001`–`PE005`: the identical five codes
/// PostgreSQL already uses, carried over rather than invented afresh
/// — MariaDB accepts a custom five-character `SQLSTATE` the same way,
/// confirmed directly (`SIGNAL SQLSTATE 'PE001' ...` surfaced as
/// `ERROR 1644 (PE001): <message>` on a real server), and reusing the
/// same strings means a reader who has already read PostgreSQL's own
/// migration header does not need a second explanation of what `PE`
/// stands for or why these five exist.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub(crate) const TRIGGER_ERROR_CODES_MARIADB: &[(&str, peisear_i18n::MessageKey)] = &[
    (
        "PE001",
        peisear_i18n::MessageKey::SubIssueCannotHaveSubIssueMessage,
    ),
    (
        "PE002",
        peisear_i18n::MessageKey::SubIssueMustShareProjectMessage,
    ),
    (
        "PE003",
        peisear_i18n::MessageKey::IssueCannotBeOwnParentMessage,
    ),
    (
        "PE004",
        peisear_i18n::MessageKey::CannotDemoteIssueWithSubIssuesMessage,
    ),
    (
        "PE005",
        peisear_i18n::MessageKey::IssuePlannedEndBeforeStartMessage,
    ),
];

/// MariaDB sibling of the SQLite [`translate_trigger_error`] above
/// (`MDB-001`). Reads `sqlx::Error::Database`'s own `.code()` — the
/// wire-level `SQLSTATE` a `SIGNAL` carries — the identical mechanism
/// PostgreSQL's own sibling already uses, since `sqlx`'s MySQL driver
/// surfaces a MariaDB `SIGNAL`'s `SQLSTATE` through the same
/// `DatabaseError::code()` trait method as PostgreSQL's `ERRCODE`,
/// confirmed directly rather than assumed from the trait's shared
/// shape alone.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub(crate) fn translate_trigger_error(e: sqlx::Error) -> crate::StorageError {
    if let sqlx::Error::Database(ref db_err) = e
        && let Some(code) = db_err.code()
    {
        for (known_code, key) in TRIGGER_ERROR_CODES_MARIADB {
            if *known_code == code.as_ref() {
                return crate::StorageError::Validation(key.clone());
            }
        }
    }
    e.into()
}

/// `ISO-003` (`RFC 031` `§6`): is this `sqlx::Error` the shape a
/// guarded transaction takes when contention prevents it from
/// completing — SQLite's `busy_timeout` expiring, measured directly
/// against a real `busy_timeout(300ms)` connection racing a writer
/// holding `BEGIN IMMEDIATE` open: `sqlx::Error::Database` whose
/// `.code()` is `"5"` (`SQLITE_BUSY`'s own base result code; no
/// extended sub-code applied in the measured case). `.code()` returns
/// SQLite's *extended* result code even when extended codes are
/// disabled, so a future SQLite that started returning
/// `SQLITE_BUSY_RECOVERY` (261), `SQLITE_BUSY_SNAPSHOT` (517) or
/// `SQLITE_BUSY_TIMEOUT` (773) for this same scenario would need this
/// match widened — not measured to occur in this crate's own
/// `busy_timeout(5s)` configuration, so not matched speculatively.
///
/// **Not SQLite's `SQLITE_LOCKED` (6)** — a different conflict,
/// between two statements on the *same* connection under
/// shared-cache mode, which this crate never enables.
///
/// Used at the `peisear-web` boundary (`error.rs`'s
/// `From<StorageError> for AppError`/`ApiAppError`) to answer `503`
/// instead of `500` — not here, to retry. `§4`: this function
/// classifies; it does not act.
#[cfg(feature = "sqlite")]
pub fn is_contention(e: &sqlx::Error) -> bool {
    matches!(
        e,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("5")
    )
}

/// PostgreSQL sibling of the SQLite [`is_contention`] above
/// (`ISO-003`). `begin_guarded`'s own `SET LOCAL lock_timeout = '5s'`
/// (`ISO-001`) is what this classifies the expiry of — measured
/// directly against a real server: a `SELECT … FOR UPDATE` blocked
/// behind another transaction's own row lock, with `lock_timeout`
/// shortened to `300ms` on the blocked session, raises
/// `sqlx::Error::Database` whose `.code()` (PostgreSQL's wire-level
/// `SQLSTATE`) is `"55P03"` (`lock_not_available`), message
/// *"canceling statement due to lock timeout"*.
///
/// **Not PostgreSQL's own deadlock detector** (`SQLSTATE "40P01"`,
/// `deadlock_detected`) — a different failure mode `RFC 031` does not
/// name and this unit did not measure; left a genuine `500` rather
/// than guessed into this classifier's scope.
#[cfg(all(feature = "postgres", not(feature = "sqlite")))]
pub fn is_contention(e: &sqlx::Error) -> bool {
    matches!(
        e,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("55P03")
    )
}

/// MariaDB sibling of the SQLite [`is_contention`] above (`ISO-003`).
/// `begin_guarded`'s own `SET SESSION innodb_lock_wait_timeout = 5`
/// (`ISO-001`) is what this classifies the expiry of. **MariaDB's own
/// `.code()` is useless here** — measured directly: a `SELECT … FOR
/// UPDATE` blocked behind another transaction's row lock, with
/// `innodb_lock_wait_timeout` shortened to `1` on the blocked session,
/// raises a `sqlx::Error::Database` whose `.code()` is `"HY000"`, the
/// generic SQLSTATE dozens of unrelated MySQL/MariaDB errors share —
/// not specific enough to match on. The specific signal is the
/// driver-level error *number*, `1205` (`ER_LOCK_WAIT_TIMEOUT`),
/// reachable only by downcasting to `sqlx::mysql::MySqlDatabaseError`
/// and calling its own `.number()` — the same downcast `ISO-001`'s own
/// regression test already uses to recognise `1020`.
///
/// **Not MariaDB's own deadlock detector** (`1213`,
/// `ER_LOCK_DEADLOCK`) — a different failure mode `RFC 031` does not
/// name and this unit did not measure; left a genuine `500` rather
/// than guessed into this classifier's scope, symmetric with the
/// PostgreSQL sibling's own exclusion above.
#[cfg(all(
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
pub fn is_contention(e: &sqlx::Error) -> bool {
    const ER_LOCK_WAIT_TIMEOUT: u16 = 1205;
    matches!(
        e,
        sqlx::Error::Database(db)
            if db
                .try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>()
                .is_some_and(|m| m.number() == ER_LOCK_WAIT_TIMEOUT)
    )
}

/// Every `RAISE(ABORT, '…')` message's full quoted text carried by a
/// **live trigger** in `pool`'s own `sqlite_master` — not a migration
/// file, after `DIA-001` round 3 found the file-scoped version of
/// this check (round 2's own `all_raise_messages`, reading
/// `0022_trigger_error_codes.sql` alone) could not survive the next
/// migration: a future `0023` adding an uncoded `RAISE` would reach
/// users as a raw, untyped error while this check kept reading `0022`
/// and staying green. `sqlite_master` is what a real, fully-migrated
/// database actually has, regardless of which file most recently
/// defined it, so a later migration is covered the day it lands, with
/// nothing here to update. The full message, not only a bracketed
/// prefix, so a `RAISE` carrying no code at all is still part of this
/// population (`§10.39`'s own class: a needle that can only find what
/// already matches its own shape).
///
/// **Widened past `ABORT`** (DIA-001 closing review, 2026-10-17): the
/// marker used to be `"RAISE(ABORT, '"` specifically, the same class
/// one level below the one this doc comment already named — SQLite's
/// `RAISE` also takes `FAIL`, `ROLLBACK` and `IGNORE`, and keying on
/// one keyword only would leave a future `RAISE(FAIL, '…')` invisible
/// to this check for exactly the reason this whole function exists to
/// avoid. Demonstrated, not assumed: a planted `RAISE(FAIL, 'planted
/// uncoded message')` passed invisibly under the `ABORT`-only marker
/// and failed, naming the planted message, under this one. `IGNORE`
/// takes no message argument at all, so it can never match either
/// form and needs no special case.
#[cfg(all(test, feature = "sqlite"))]
async fn live_trigger_raise_messages(pool: &Pool) -> Vec<String> {
    let markers = ["RAISE(ABORT, '", "RAISE(FAIL, '", "RAISE(ROLLBACK, '"];
    let sqls: Vec<String> =
        sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE type = 'trigger'")
            .fetch_all(pool)
            .await
            .expect("read sqlite_master");
    let mut out = Vec::new();
    for sql in &sqls {
        for marker in markers {
            let mut rest = sql.as_str();
            while let Some(idx) = rest.find(marker) {
                let after = &rest[idx + marker.len()..];
                let Some(end) = after.find("')") else { break };
                out.push(after[..end].to_string());
                rest = &after[end..];
            }
        }
    }
    out
}

/// `DIA-001` §3/§13, direction 1: every `RAISE` message found carries
/// a code `known` recognises. Takes `known` as a parameter, not
/// [`TRIGGER_ERROR_CODES`] directly, so a test can plant a shrunk
/// list against the real, live triggers without touching a committed
/// file (the handoff's own "remove a code the translation knows"
/// plant).
#[cfg(all(test, feature = "sqlite"))]
fn every_raise_code_is_known(
    messages: &[String],
    known: &[(&str, peisear_i18n::MessageKey)],
) -> Vec<String> {
    let mut out = Vec::new();
    for msg in messages {
        match trigger_error_code(msg) {
            Some(code) if known.iter().any(|(c, _)| *c == code) => {}
            Some(code) => out.push(format!(
                "a live trigger RAISEs '{msg}', code {code}, which translate_trigger_error does not know"
            )),
            None => out.push(format!(
                "a live trigger RAISEs '{msg}', which carries no [CODE] prefix"
            )),
        }
    }
    out
}

/// `DIA-001` §3/§13, direction 2: every code `known` carries appears
/// in at least one live `RAISE` message found. This is the direction
/// that direction 1 cannot catch on its own — a code
/// `TRIGGER_ERROR_CODES` still lists after the trigger that used to
/// raise it is dropped (and never re-created) would pass direction 1
/// forever, silently dead.
#[cfg(all(test, feature = "sqlite"))]
fn every_known_code_appears_in_a_live_trigger(
    messages: &[String],
    known: &[(&str, peisear_i18n::MessageKey)],
) -> Vec<String> {
    let mut out = Vec::new();
    for (code, _) in known {
        if !messages
            .iter()
            .any(|m| trigger_error_code(m) == Some(*code))
        {
            out.push(format!(
                "translate_trigger_error knows code {code}, which no live trigger RAISEs"
            ));
        }
    }
    out
}

/// PostgreSQL's own both-directions guard (`PG-003` §2): **two
/// honest functions, not a shared abstraction over SQLite's** — the
/// handoff's own preference, since the introspection mechanism
/// genuinely differs (SQLite reads a trigger's inline SQL text from
/// `sqlite_master`; PostgreSQL's trigger body lives in a separate
/// function, found by joining `pg_trigger` to `pg_proc`), not merely
/// styled differently.
///
/// **`NOT tgisinternal`** is load-bearing, not decoration: PostgreSQL
/// implements every `ON DELETE CASCADE`/`SET NULL` foreign key as an
/// internal trigger of its own, invisible in the SQLite original
/// (which has no such mechanism — cascades are a core engine
/// feature there, not trigger-backed). Measured against this
/// schema's own real foreign keys before trusting the filter: without
/// it, this query returns dozens of rows for referential-integrity
/// triggers this project never wrote and does not own; with it,
/// exactly the ones `migrations-postgres/0021_…`/`0022_…` create.
///
/// Returns every `ERRCODE` found in a trigger function's own source
/// (`pg_proc.prosrc`) — the out-of-band equivalent of
/// `live_trigger_raise_messages`'s bracket scan, searching for the
/// literal `ERRCODE = '…'` this round's own migration writes rather
/// than a bracket no PostgreSQL `RAISE` ever carries.
#[cfg(all(test, feature = "postgres", not(feature = "sqlite")))]
async fn live_trigger_errcodes_postgres(pool: &Pool) -> Vec<String> {
    let marker = "ERRCODE = '";
    let sources: Vec<String> = sqlx::query_scalar(
        "SELECT p.prosrc \
           FROM pg_trigger t \
           JOIN pg_proc p ON p.oid = t.tgfoid \
          WHERE NOT t.tgisinternal",
    )
    .fetch_all(pool)
    .await
    .expect("read pg_trigger/pg_proc");

    let mut out = Vec::new();
    for src in &sources {
        let mut rest = src.as_str();
        while let Some(idx) = rest.find(marker) {
            let after = &rest[idx + marker.len()..];
            let Some(end) = after.find('\'') else { break };
            out.push(after[..end].to_string());
            rest = &after[end..];
        }
    }
    out
}

/// PostgreSQL direction 1 (`PG-003` §2): every `ERRCODE` a live
/// trigger function raises is one `known` recognises. Unlike the
/// SQLite direction 1 above, there is no bracket to fail to find —
/// `live_trigger_errcodes_postgres` already extracts bare codes, so
/// this compares them directly.
#[cfg(all(test, feature = "postgres", not(feature = "sqlite")))]
fn every_errcode_is_known_postgres(
    codes: &[String],
    known: &[(&str, peisear_i18n::MessageKey)],
) -> Vec<String> {
    codes
        .iter()
        .filter(|code| !known.iter().any(|(c, _)| c == code))
        .map(|code| format!("a live trigger raises ERRCODE '{code}', which nothing here knows"))
        .collect()
}

/// PostgreSQL direction 2 (`PG-003` §2): every code `known` carries
/// appears in at least one live trigger's own source.
#[cfg(all(test, feature = "postgres", not(feature = "sqlite")))]
fn every_known_errcode_appears_in_a_live_trigger_postgres(
    codes: &[String],
    known: &[(&str, peisear_i18n::MessageKey)],
) -> Vec<String> {
    known
        .iter()
        .filter(|(code, _)| !codes.iter().any(|c| c == code))
        .map(|(code, _)| {
            format!("translate_trigger_error knows ERRCODE '{code}', which no live trigger raises")
        })
        .collect()
}

/// MariaDB's own both-directions guard (`MDB-001`), the same shape
/// as PostgreSQL's two honest functions above rather than a shared
/// abstraction over either — this backend's own introspection reads
/// `information_schema.TRIGGERS.ACTION_STATEMENT` (confirmed directly
/// to hold the full `BEGIN … END` body text for a real trigger,
/// unlike SQLite's `sqlite_master.sql`, which holds the *entire*
/// `CREATE TRIGGER` statement including its header), searching for
/// the literal `SIGNAL SQLSTATE '…'` marker this round's own
/// migration writes.
///
/// **No `tgisinternal`-equivalent filter needed** — unlike
/// PostgreSQL, MariaDB implements every `ON DELETE CASCADE`/`SET
/// NULL` foreign key as a core engine feature, not a trigger, the
/// same as SQLite; `information_schema.TRIGGERS` on this schema
/// holds only the eleven triggers this project's own migrations
/// create, confirmed by row count against a real, fully-migrated
/// database before trusting the query to need no further filtering.
#[cfg(all(
    test,
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
async fn live_trigger_sqlstates_mariadb(pool: &Pool) -> Vec<String> {
    let marker = "SIGNAL SQLSTATE '";
    let bodies: Vec<String> = sqlx::query_scalar(
        "SELECT ACTION_STATEMENT FROM information_schema.TRIGGERS WHERE TRIGGER_SCHEMA = DATABASE()",
    )
    .fetch_all(pool)
    .await
    .expect("read information_schema.TRIGGERS");

    let mut out = Vec::new();
    for body in &bodies {
        let mut rest = body.as_str();
        while let Some(idx) = rest.find(marker) {
            let after = &rest[idx + marker.len()..];
            let Some(end) = after.find('\'') else { break };
            out.push(after[..end].to_string());
            rest = &after[end..];
        }
    }
    out
}

/// MariaDB direction 1 (`MDB-001`): every `SQLSTATE` a live trigger
/// raises is one `known` recognises. The same shape as PostgreSQL's
/// `every_errcode_is_known_postgres` above — no bracket to fail to
/// find, since `live_trigger_sqlstates_mariadb` already extracts
/// bare codes.
#[cfg(all(
    test,
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
fn every_sqlstate_is_known_mariadb(
    codes: &[String],
    known: &[(&str, peisear_i18n::MessageKey)],
) -> Vec<String> {
    codes
        .iter()
        .filter(|code| !known.iter().any(|(c, _)| c == code))
        .map(|code| format!("a live trigger raises SQLSTATE '{code}', which nothing here knows"))
        .collect()
}

/// MariaDB direction 2 (`MDB-001`): every code `known` carries
/// appears in at least one live trigger's own body.
#[cfg(all(
    test,
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
fn every_known_sqlstate_appears_in_a_live_trigger_mariadb(
    codes: &[String],
    known: &[(&str, peisear_i18n::MessageKey)],
) -> Vec<String> {
    known
        .iter()
        .filter(|(code, _)| !codes.iter().any(|c| c == code))
        .map(|(code, _)| {
            format!("translate_trigger_error knows SQLSTATE '{code}', which no live trigger raises")
        })
        .collect()
}

/// `DIA-001`'s own tests, all of them against a real SQLite database
/// -- gated here rather than per-test inside the file (`PG-003`),
/// since every one of them is SQLite-specific and none would compile
/// against the postgres-only items above.
#[cfg(all(test, feature = "sqlite"))]
mod tests;

/// `PG-003`'s own tests, against a real PostgreSQL database -- a
/// separate file rather than more `#[cfg]` inside `tests.rs`, since
/// nothing in that file is reachable under `postgres` and mixing the
/// two would need a `#[cfg]` on every item rather than one on the
/// module declaration.
#[cfg(all(test, feature = "postgres", not(feature = "sqlite")))]
mod postgres_tests;

/// `MDB-001`'s own tests, against a real MariaDB database -- same
/// reasoning as `postgres_tests` above: nothing in `tests.rs` or
/// `postgres_tests.rs` is reachable under `mariadb`, so this is a
/// third, separate file rather than a third `#[cfg]` scattered
/// through either.
#[cfg(all(
    test,
    feature = "mariadb",
    not(any(feature = "sqlite", feature = "postgres"))
))]
mod mariadb_tests;
