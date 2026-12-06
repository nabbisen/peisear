# MDB-005 — seven places the product speaks the wrong SQL

**Governing RFCs**: [`RFC 028`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md)
`§7`, [`RFC 021`](../../accepted/021-what-supported-means.md) `§3`.
**Series**: [075](README.md). **Starts after `MDB-004`. Blocks `MDB-002`.**
**Added 2026-12-06** from `MDB-003`'s Findings A and B.

## §1 — what is actually wrong

Seven call sites in `peisear-storage` emit SQL MariaDB does not accept. These
are **production defects on a backend whose storage layer shipped at `0.75.0`**,
found the first time anything ran `peisear-web`'s suites against it.

**Finding A — `ON CONFLICT … DO UPDATE SET … excluded.col`, 5 sites.** MariaDB
needs `ON DUPLICATE KEY UPDATE … VALUES(col)`. None of these five carries a
per-backend `#[cfg]` at all:

| site | table | what breaks for a MariaDB operator |
|---|---|---|
| `sprints.rs:755` | `sprint_issues` | adding an issue to a sprint, status-guarded |
| `sprints.rs:777` | `sprint_issues` | adding an issue to a sprint |
| `view_states.rs:77` | `user_view_states` | view state never persists |
| `notifications.rs:389` | inbox preferences | preference never saves |
| `notifications.rs:442` | inbox preferences | preference never saves |

**The pattern to copy is in one of those files.** `sprints.rs:572`'s
`sprint_records` upsert already has a correct three-way `cfg` set — SQLite's
`INSERT OR REPLACE`, PostgreSQL's `ON CONFLICT`, MariaDB's `ON DUPLICATE KEY
UPDATE`, the last added by `MDB-001`. Verified: 2 occurrences of `ON DUPLICATE
KEY UPDATE` in that region.

**Finding B — `LIKE ? ESCAPE '\'`, 2 sites.** `search.rs:95` and `:156`. Real
error `1064 (42000)`. MariaDB's default `sql_mode` treats `\` as an escape
*inside* string literals, so `'\'` never closes the string and the rest of the
statement is parsed as SQL. **Search is broken on this backend.**

## §2 — what to do

1. **Finding A.** Copy `sprints.rs:572`'s own three-way pattern to the five
   sites. Do not invent a helper to unify them unless you can do it without
   changing the other two backends' emitted SQL — `dialect.rs:101` already
   records why one was not written (*"`OR REPLACE` is not `ON CONFLICT`"*), so
   if you now think it can be, that is a finding to report, not a decision to
   take inside this unit.
2. **Finding B.** Make the `ESCAPE` clause dialect-correct. Two shapes exist —
   escaping the backslash for MariaDB, or setting a `sql_mode` — and the second
   changes behaviour for everything else on the connection, so prefer the
   first unless you can measure that it does not. **`search.rs:39`'s own module
   doc comment explains what the clause is for; it must still be true when you
   are done.**
3. **Plant each fix red before trusting it**, by file copy, against a real
   `mariadb:11`. Seven sites, seven plants — this project's standing rule and
   `RFC 028 §5.1`'s own direct lesson.

## §3 — acceptance

- All 35 derived targets **pass** against a real `mariadb:11`, or every
  remaining failure is a named finding with its measurement. **A green claim is
  not required; an honest measured one is.**
- The MariaDB CI job is green. `main` has been red since `SUP-006` by decision;
  this unit is what ends that.
- The five upsert sites each carry a three-way `cfg`, and SQLite's and
  PostgreSQL's emitted SQL is **unchanged** — show that, don't assert it.
- Seven plants reported, one per site, each naming the test that went red.
- `cargo test -p peisear-storage --no-default-features --features mariadb --lib`
  still passes (it was 50 at `MDB-003`), and the SQLite and PostgreSQL suites
  are unaffected.

## §4 — what this unit does not do

- **No `MDB-002` claim.** Even green, the sentence that MariaDB is supported is
  `MDB-002`'s to write, after this.
- **No operations page**, no `peisear-notify`, no check in `crates/`.
- **No migration changes.** If a fix appears to need one, stop and report: a
  shipped migration is append-only, and `migrations-mariadb/` shipped at
  `0.75.0`.
