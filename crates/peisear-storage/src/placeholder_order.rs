//! `DIA-005` §6: the guard for the contract §3 establishes — every
//! production query's placeholders read strictly left to right as
//! `1, 2, 3, …`, with no number repeated, so MariaDB's purely
//! positional `?` can execute the same text SQLite and PostgreSQL do.
//! Fixing the 26 sites that violated this once is not enough on its
//! own; nothing stops a 27th from reintroducing a numbered `?N`.
//!
//! **Lives here, not in `peisear-web`'s `docs_scan` family.**
//! `docs_scan` scans *documents* — Markdown prose — for claims that
//! contradict `requirements.md`. This rule scans *Rust source* for a
//! syntactic shape in SQL text, a different population and a
//! different kind of judgment (string-literal content, not sentence
//! boundaries), so it belongs beside the crate whose query text it is
//! checking, the same way `migration_drift` (a different mechanical
//! check on this crate's own files) already lives in `peisear-storage`
//! rather than in `peisear-web`.
//!
//! **`dialect.rs` is out of scope by name**, not by accident: it is
//! the one file that still writes `?N` on purpose — the SQLite branch
//! of [`crate::dialect::sql`] matches the literal sequence `?N` in
//! *other files'* query text in order to rewrite it, and its own doc
//! comment quotes `?N` while explaining PostgreSQL's addressing. A
//! rule that flagged this file would be checking the thing that reads
//! the pattern, not a production query that uses it.
//!
//! **Judges string/query text, not comments.** A naive scan of raw
//! bytes would flag this crate's own doc comments — several explain
//! the old, reused-placeholder convention by name (e.g. `projects.rs`'s
//! `list_for_user`, quoted in its own doc comment as the example of a
//! `?1` bound once and referenced three times) — which are prose
//! about history, not query text a database will ever see. [`scan`]
//! tracks line comments (`//`, including `///`/`//!`), block comments
//! (`/* */`, non-nested — measured zero nested block comments in this
//! crate's own `src/`, same method `dialect.rs`'s own doc comment
//! uses for `/\*`), string literals (`"…"`, with `\"`/`\\` escapes),
//! and raw string literals (`r#"…"#` through `r####"…"####`, by
//! counting `#`), and only inspects bytes inside a string or raw
//! string literal.
//!
//! **Sees literal query text only, nothing generated at runtime**
//! (`DOC-009`, the architect's own gap in `DIA-005`'s `§6`, not this
//! module's): [`scan`] reads what is already written, byte for byte,
//! in a call site's own `.rs` file. A placeholder a function *returns*
//! and a call site then interpolates into its own query string is
//! invisible to this rule — there is no literal `?N` or `?{n}` for it
//! to find, because the number never exists as source text until the
//! program runs. [`crate::dialect::stale_guard`] is that shape today:
//! it returns a fragment carrying `?{n}` on SQLite and `${n}` on
//! PostgreSQL, built with [`format!`], and every call site's own
//! source only ever shows `{stale_guard(n)}`, never a digit after a
//! `?`. This is not a hole to close — `DIA-005`'s own scope was
//! literal query text, deliberately, and extending the scan to trace
//! values through a function return is a different, larger project —
//! but a guard whose limit is unwritten reads as a guarantee it does
//! not give, so the limit is written down here instead.

use std::fs;
use std::path::{Path, PathBuf};

/// One violation: a `?` immediately followed by an ASCII digit, found
/// inside a string or raw string literal in a production (non-test,
/// non-`dialect.rs`) file under `src/`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Violation {
    pub(crate) file: PathBuf,
    pub(crate) line: usize,
    pub(crate) snippet: String,
}

impl std::fmt::Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}:{} carries a numbered placeholder outside dialect.rs: {}",
            self.file.display(),
            self.line,
            self.snippet
        )
    }
}

/// True for a file this rule does not judge: `dialect.rs` itself (by
/// name, wherever it sits), this module's own source (its exception
/// list below quotes `?1`/`?2` as plain strings, not query text a
/// database will see), and anything that is a test rather than
/// production source -- `tests.rs`/`postgres_tests.rs`/`mariadb_tests.rs`
/// by name, or any path with a `tests` component, mirroring the
/// exclusion the `DIA-005` finding itself used when it first counted
/// the 26 sites. `mariadb_tests.rs` (`MDB-001`) quotes `?1`/`?2` the
/// same way `postgres_tests.rs` already does, as plain-string test
/// input to `sql`'s own parser, never query text a database executes.
fn is_out_of_scope(path: &Path) -> bool {
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if file_name == "dialect.rs" || file_name == "placeholder_order.rs" {
        return true;
    }
    if file_name == "tests.rs"
        || file_name == "postgres_tests.rs"
        || file_name == "mariadb_tests.rs"
    {
        return true;
    }
    path.components().any(|c| c.as_os_str() == "tests")
}

/// Named exceptions to the rule, each with its reason recorded here
/// rather than silently filtered -- `DIA-005` §6's own requirement.
/// Matched by (file name, a substring unique to the exempted line) so
/// a violation anywhere else in the same file still gets caught.
///
/// Both entries below are `project_health.rs`'s `wip_violators`, the
/// query's entire placeholder set (there is no un-exempted mark left
/// in it). The load-bearing reason is `?2`: confirmed against a real
/// `postgres:17` server that splitting its two
/// `COALESCE(u.wip_limit, p.wip_limit_default, ?2)` occurrences into
/// distinct parameters (even bound to the identical value) makes
/// PostgreSQL reject the query with `42803`, `"column
/// \"p.wip_limit_default\" must appear in the GROUP BY clause or be
/// used in an aggregate function"` -- its planner only recognises the
/// `HAVING` clause's expression as the one the `effective_limit` alias
/// already covers when both occurrences share the exact same
/// parameter number, not merely the same bound value. `?1` (the
/// query's `project_id`, also reused rather than split) stays numbered
/// alongside it rather than becoming a bare mark because this crate's
/// `?` translation (`dialect::sql`) assigns a bare mark the next
/// sequential number independent of any explicit number already used
/// in the same text, which is not how SQLite itself numbers a bare `?`
/// relative to an explicit one (SQLite assigns one more than the
/// highest explicit number already seen) -- mixing the two forms in
/// one query text is a second, narrower hazard this unit is not the
/// place to resolve either. This query is therefore not yet
/// MariaDB-shaped; restructuring it (e.g. moving the comparison to an
/// outer query against `effective_limit` by name) changes what the
/// query asks the database, which `DIA-005` §7 reserves for a report,
/// not a step taken here.
const NAMED_EXCEPTIONS: &[(&str, &str)] = &[
    ("project_health.rs", "p.wip_limit_default, ?2"),
    ("project_health.rs", "projects p ON p.id = ?1"),
    ("project_health.rs", "i.project_id = ?1"),
];

fn is_named_exception(file_name: &str, snippet: &str) -> bool {
    NAMED_EXCEPTIONS
        .iter()
        .any(|(f, s)| *f == file_name && snippet.contains(s))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Code,
    LineComment,
    BlockComment,
    Str,
    RawStr(u32),
}

/// Every numbered-placeholder occurrence inside a string or raw
/// string literal in `text`, as `(1-based line, snippet)`. Walks byte
/// by byte with a small state machine rather than a regex, because a
/// regex over raw bytes cannot tell a doc comment's `?1` from a query's
/// -- distinguishing those is the entire point of this scan.
fn scan_literals(text: &str) -> Vec<(usize, String)> {
    let bytes = text.as_bytes();
    let mut state = State::Code;
    let mut i = 0usize;
    let mut line = 1usize;
    let mut out = Vec::new();

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            if state == State::LineComment {
                state = State::Code;
            }
            i += 1;
            continue;
        }
        match state {
            State::Code => {
                if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
                    state = State::LineComment;
                    i += 2;
                } else if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    state = State::BlockComment;
                    i += 2;
                } else if b == b'"' {
                    state = State::Str;
                    i += 1;
                } else if b == b'r' && bytes.get(i + 1) == Some(&b'"') {
                    state = State::RawStr(0);
                    i += 2;
                } else if b == b'r' {
                    let mut j = i + 1;
                    let mut hashes = 0u32;
                    while bytes.get(j) == Some(&b'#') {
                        hashes += 1;
                        j += 1;
                    }
                    if hashes > 0 && bytes.get(j) == Some(&b'"') {
                        state = State::RawStr(hashes);
                        i = j + 1;
                    } else {
                        i += 1;
                    }
                } else {
                    i += 1;
                }
            }
            State::LineComment => {
                i += 1;
            }
            State::BlockComment => {
                if b == b'*' && bytes.get(i + 1) == Some(&b'/') {
                    state = State::Code;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            State::Str => {
                if b == b'\\' {
                    i += 2;
                } else if b == b'"' {
                    state = State::Code;
                    i += 1;
                } else {
                    if b == b'?' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
                        out.push((line, snippet_at(bytes, i)));
                    }
                    i += 1;
                }
            }
            State::RawStr(hashes) => {
                if b == b'"' {
                    let mut j = i + 1;
                    let mut seen = 0u32;
                    while seen < hashes && bytes.get(j) == Some(&b'#') {
                        seen += 1;
                        j += 1;
                    }
                    if seen == hashes {
                        state = State::Code;
                        i = j;
                        continue;
                    }
                    if b == b'?' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
                        out.push((line, snippet_at(bytes, i)));
                    }
                    i += 1;
                } else {
                    if b == b'?' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
                        out.push((line, snippet_at(bytes, i)));
                    }
                    i += 1;
                }
            }
        }
    }
    out
}

/// A short, human-readable window around byte offset `i`, for the
/// violation message -- not the whole line, which for these queries
/// can run on for several lines of SQL.
fn snippet_at(bytes: &[u8], i: usize) -> String {
    let start = i.saturating_sub(24);
    let end = (i + 8).min(bytes.len());
    String::from_utf8_lossy(&bytes[start..end])
        .replace('\n', " ")
        .trim()
        .to_string()
}

/// Walk every `.rs` file under `dir`, recursively, collecting
/// [`Violation`]s from in-scope files.
pub(crate) fn scan(dir: &Path) -> Vec<Violation> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = fs::read_dir(&d) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            if is_out_of_scope(&path) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            for (line, snippet) in scan_literals(&text) {
                if is_named_exception(file_name, &snippet) {
                    continue;
                }
                out.push(Violation {
                    file: path.clone(),
                    line,
                    snippet,
                });
            }
        }
    }
    out.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));
    out
}

#[cfg(test)]
mod tests;
