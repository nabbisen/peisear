# MDB-006 — the trigger that fires only when it is first

**Series**: [`075`](README.md). **Governing RFC**:
[`028`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md)
(`§2.4`, now carrying a correction this unit closes).
**Found by**: `MDB-004`, as its Finding F; mechanism isolated in that
unit's review.
**Order**: **before `MDB-005`.** Smaller change, severer defect, and
`calendar` cannot go green without it.

## §1 — what is actually wrong

**MariaDB honours `BEFORE UPDATE OF <col_list>` only when one of the
named columns is the *first assignment* in the `SET` list.** Measured
2026-12-06 against `mariadb:11.8.10`, on a schema built by this
project's own migrator:

| `SET` list | trigger |
|---|---|
| `planned_start_at, planned_end_at` | fires |
| same, inside a `SELECT ... FOR UPDATE` transaction | fires |
| eight columns, planned pair **last** | **silent** |
| eight columns, planned pair **first** | fires |
| `title, planned_start_at, planned_end_at` | **silent** |
| `planned_start_at, title, planned_end_at` | fires |

Neither the transaction nor the row lock nor the width of the `SET`
list is involved — only the position of the first assignment.

**Two triggers in `migrations-mariadb/` carry the clause.**

1. **`issues_planned_range_check_update`** (`0022_trigger_error_codes.sql:101`).
   `issues::update_guarded` always writes eight columns with
   `planned_start_at`/`planned_end_at` **last**, so this trigger has
   **never fired in production on this backend**. Reproduced directly:
   the row commits with `planned_start_at = 2026-01-10` and
   `planned_end_at = 2026-01-02`. The calendar range validation does
   not run on MariaDB, for every edit, not only in the one test that
   noticed.
2. **`prevent_sub_issue_nesting_update`** (`:57`, on `parent_issue_id`).
   **Latent, not safe.** Correct today only because both production
   call sites set that column alone (`issues.rs:336`, `:360`).
   `SET title = ?, parent_issue_id = ?` writes a self-parent with no
   error — demonstrated — so the next multi-column update through that
   column loses a cycle-prevention invariant silently.

`RFC 028` `§2.4` claimed this clause was "supported and honoured",
verified "with a control rather than assumed". Both of its observations
were single-column `UPDATE`s, and **both are exactly what the broken
behaviour produces**. The RFC now carries a dated correction; this unit
makes it true.

## §2 — what to do

1. **A new migration**, not an edit to `0022`. The MariaDB set shipped
   at `0.75.0` and shipped migrations are append-only. `DROP TRIGGER`
   and `CREATE TRIGGER` both of the two, with **`BEFORE UPDATE ON
   issues`** and no `OF` clause. The `IF` guard inside each body
   already expresses the condition correctly and is
   backend-independent; it needs no change.
2. **Nothing else changes.** The guard bodies, the `SIGNAL SQLSTATE`
   codes (`PE003`, `PE005`) and the messages stay byte-identical, so
   `dialect/mariadb_tests.rs`'s existing assertions keep their meaning.
3. **Add the control `§2.4` lacked**, on **all three** backends: a
   multi-column `UPDATE` with the guarded column **not first**, asserted
   to be refused. One test per trigger per backend. This is the point
   of the unit — without it the next port repeats the same false
   verification.
4. **Check the other two sets for the same shape.** `migrations/`
   (SQLite) has 5 `UPDATE OF` occurrences and `migrations-postgres/` has
   2. Both engines document the clause properly, so the expectation is
   that they pass item 3 unchanged — **but measure it, do not assume
   it**, and if either fails say so rather than fixing it here.

## §3 — acceptance

- A new `migrations-mariadb/` migration recreates both triggers without
  the `OF` clause. `0022` is unmodified.
- The multi-column control passes on **sqlite, postgres and mariadb**
  for both triggers. State the population and the method.
- `calendar`'s own `trigger_rejects_end_before_start_on_update` passes
  under `--features mariadb` against a real `mariadb:11`.
- The full 35-target population is re-run against a real `mariadb:11`
  and the per-target outcome reported. Expect `calendar` to move from
  red to green — **21 → 22 of 35**. If the number differs, that
  difference is itself a finding.
- `peisear-storage --lib` under `--features mariadb` still passes at 50,
  and the sqlite and postgres suites show no regression.
- `migration_drift` (if it compares the three sets) still passes, or its
  failure is reported rather than worked around.

## §4 — what this unit does not do

- **Not `MDB-005`.** The seven `ON CONFLICT`/`LIKE` sites are its, and
  the 11 remaining red targets stay red here.
- **Not Finding G.** `ordering.rs:333` and `sprint_record.rs:362` reuse
  a numbered placeholder; they belong to `MDB-005`'s own sweep.
- **Not the intermittent `basis_route` staleness failure.** Not
  root-caused by anyone yet; do not chase it inside this unit.
- **No `MDB-002` claim, no operations page.** MariaDB is still not
  documented as supported and must not be described as such until
  `RFC 021` `§3`'s four conditions are all met.
- **`TestDatabase`'s `Drop`** leaks `peisear_it_*` databases — 6 from a
  single `--lib` run, measured in the `MDB-004` review. Still a carried
  item, still not this unit's.
