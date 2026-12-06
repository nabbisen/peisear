//! The drift guard between `migrations/` and each ported directory
//! -- `migrations-postgres/` (`PG-002`, `RFC 018` P3's own §2:
//! "propose it; do not build a comparison that reads SQL semantics"),
//! now joined by `migrations-mariadb/` (`MDB-001`). **Filename-level
//! only** — a version number and a description, both encoded in the
//! filename itself (`NNNN_description.sql`), never the SQL inside
//! it. Two directories with the same twenty-four filenames says
//! nothing about whether their *contents* agree — that is a
//! different, harder project this round declines, per the bound
//! above — only that neither set has gained or lost a step the
//! other does not know about.
//!
//! **Unconditional, not feature-gated**: this reads the filesystem,
//! not a connection, so it runs in every `cargo test` regardless of
//! which backend feature is active — the one guard in this crate
//! that checks every directory every time, rather than only the one
//! the active feature would otherwise read.
//!
//! **One pairwise function per ported directory, not a single
//! three-way one** (`MDB-001`): `mismatches` and
//! [`mismatches_mariadb`] share their own filename-set logic
//! ([`sql_filenames`]) but keep separate allow-lists
//! ([`POSTGRES_ONLY`], [`MARIADB_ONLY`]) — PostgreSQL's and
//! MariaDB's own reasons for a file existing only on their side are
//! independent facts about that backend, not something a merged
//! three-way diff should collapse into one shared list.

use std::collections::BTreeSet;
use std::path::Path;

/// Filenames allowed to exist only in `migrations-postgres/`, with no
/// SQLite counterpart expected (`PG-004`). Every other migration in
/// this crate ports content SQLite already has; these add schema
/// SQLite does not need, because SQLite already provides the same
/// thing implicitly — a placeholder on the SQLite side would claim a
/// port that never happened. `0023` adds a surrogate `rowid` column
/// (`GENERATED ALWAYS AS IDENTITY`) standing in for SQLite's own
/// implicit `rowid`, which nine production queries' `ORDER BY`
/// tiebreaks rely on and PostgreSQL has no equivalent for.
const POSTGRES_ONLY: &[&str] = &["0023_rowid_surrogate_for_ordering.sql"];

/// Filenames allowed to exist only in `migrations-mariadb/`
/// (`MDB-001`) -- the identical reasoning as [`POSTGRES_ONLY`]: `0023`
/// adds the same `rowid` surrogate (`BIGINT AUTO_INCREMENT UNIQUE`,
/// MariaDB's own spelling of the same mechanism PostgreSQL's
/// `GENERATED ALWAYS AS IDENTITY` provides there) to the same nine
/// tables, standing in for SQLite's own implicit `rowid`. `0025`
/// (`MDB-006`) recreates two triggers without their `BEFORE UPDATE OF
/// <col_list>` clause -- a defect in how *this engine alone* honours
/// that clause (measured: it fires only when a named column is the
/// first `SET`-list assignment), not a semantic gap SQLite or
/// PostgreSQL ever had to port. One named, accepted consequence
/// (`MDB-007` `§4`, pinned by a test rather than fixed): moving a
/// sub-issue to another project *alone*, `parent_issue_id` untouched,
/// now also runs `prevent_sub_issue_nesting_update`'s body on this
/// backend and is refused with `SubIssueMustShareProjectMessage`,
/// where SQLite and PostgreSQL's own `OF parent_issue_id` clause
/// still lets it through.
const MARIADB_ONLY: &[&str] = &[
    "0023_rowid_surrogate_for_ordering.sql",
    "0025_update_of_fires_only_when_first.sql",
];

/// Every `.sql` filename directly under `dir`, sorted. Not
/// recursive — this crate's migration directories are flat.
fn sql_filenames(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir({}): {e}", dir.display()))
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".sql"))
        .collect()
}

/// Every filename present in one migration directory but not the
/// other, as a human-readable line per mismatch, given the other
/// directory's own "only" allow-list and label (used in the message
/// naming which directory is missing the file). Shared body for
/// [`mismatches`] and [`mismatches_mariadb`] — the same comparison,
/// parameterised by which allow-list and which label apply.
fn mismatches_against(
    sqlite_dir: &Path,
    other_dir: &Path,
    other_label: &str,
    other_only: &[&str],
) -> Vec<String> {
    let sqlite = sql_filenames(sqlite_dir);
    let other = sql_filenames(other_dir);

    let mut out = Vec::new();
    for name in sqlite.difference(&other) {
        out.push(format!(
            "{name}: in migrations/, missing from {other_label}/"
        ));
    }
    for name in other.difference(&sqlite) {
        if other_only.contains(&name.as_str()) {
            continue;
        }
        out.push(format!(
            "{name}: in {other_label}/, missing from migrations/"
        ));
    }
    out
}

/// Every filename present in `migrations/` but not
/// `migrations-postgres/`, or vice versa (`POSTGRES_ONLY` excepted),
/// as a human-readable line per mismatch. Empty means the two sets
/// agree. Takes both directories as arguments (rather than
/// hardcoding `CARGO_MANIFEST_DIR`-relative paths itself) so a test
/// can call it with a planted directory without touching the real
/// one.
pub(crate) fn mismatches(sqlite_dir: &Path, postgres_dir: &Path) -> Vec<String> {
    mismatches_against(
        sqlite_dir,
        postgres_dir,
        "migrations-postgres",
        POSTGRES_ONLY,
    )
}

/// MariaDB's own body of [`mismatches`] (above), against
/// `migrations-mariadb/` and [`MARIADB_ONLY`] (`MDB-001`).
pub(crate) fn mismatches_mariadb(sqlite_dir: &Path, mariadb_dir: &Path) -> Vec<String> {
    mismatches_against(sqlite_dir, mariadb_dir, "migrations-mariadb", MARIADB_ONLY)
}

#[cfg(test)]
mod tests;
