# `MIG-001` — the migration runs once

**Series**: [`089`](README.md) — read its `§1` and `§3` before this file.
**Governs**: [`RFC 045 §5.3`](../../accepted/045-a-database-nobody-resets.md).
**Runs first.** `SED-001` step 2 and `PIN-002` are blocked behind it.

## What is wrong

`dialect::mariadb_tests` and `dialect::postgres_tests` each define their own
`migrated_pool()`, and **every test in the module calls it** — 19 in MariaDB,
18 in PostgreSQL. Each call runs `crate::pool::migrate`. Unpinned, those
migrators run **concurrently against one database**.

No backend peisear supports guarantees that is safe. `RFC 045 §4.2` measured
all three: PostgreSQL holds a working advisory lock, **MariaDB's lock is inert**
(it asks with a negative timeout, which MariaDB refuses with a *warning*, and
`sqlx` discards the `NULL`), and **SQLite's is a literal `Ok(())`**. PostgreSQL
passes by accident of the one backend that happens to hold.

`SED-001`'s case 7 is what that costs: **19 of 19 MariaDB tests failed**, every
panic at `mariadb_tests.rs:26:39` — the fixture's own `.expect("migrate")` —
with 18 duplicate inserts into `_sqlx_migrations` and one
`Table 'peisear_ci.issues' doesn't exist` from a migrator that skipped a
migration it believed applied.

## Step 1 — measure it as it is

Reproduce case 7 before changing anything, so the fix has a red to turn green.
**Commands, copied from `.github/workflows/test.yml:1284` and `:1780` rather
than written from memory** — the architect got this wrong in `SED-001`'s own
handoff:

```
cargo test -p peisear-storage --no-default-features --features postgres --lib -- --test-threads=1
cargo test -p peisear-storage --no-default-features --features mariadb  --lib -- --test-threads=1
```

Drop `-- --test-threads=1` for the unpinned forms. **A fresh database per
case**, and say in the report how you made it fresh — `SED-001` used a new
container per case and explained why, which is the standard to match.

Four results, each from its own log:

| # | backend | pinned? | expected today |
|---|---|---|---|
| 1 | mariadb | unpinned, fresh | **red** — this is the defect |
| 2 | mariadb | pinned, fresh | green |
| 3 | postgres | unpinned, fresh | green |
| 4 | sqlite (`--lib`, no feature flags) | unpinned | green |

**Case 4 is not a formality.** SQLite is the default backend and the only one
`NFR-PERF-001` names, its `sqlx` lock is a no-op, and `RFC 046` was withdrawn
partly for excusing it from exactly this question. If it is **red**, say so and
stop — that is a larger finding than this unit, and it is not yours to absorb.

**Corrected on review, 2026-12-26: case 4 could not have been red, and I should
have known that before asking.** Under default features `dialect.rs` compiles
both of these modules out, and every SQLite fixture in the crate opens its own
fresh temporary file — nine call sites, all checked (`RFC 045 §4.3`). **No
SQLite test shares a database**, so no concurrent migrator can exist there. The
measurement still earned its place: it is the proof that closes the hole
`RFC 046 §8` was struck for leaving open. **My framing of it as a live risk did
not** — one grep for `sqlite://` would have settled it, which is this series'
recurring architect error in its mildest form.

## Step 2 — the fix

**`crate::pool::migrate` is called once per process instead of once per test.**
That is the whole change.

- `migrated_pool()` **keeps its shape** — same signature, same `DATABASE_URL`,
  same per-test pool. Only the `migrate` call moves behind a process-wide
  once-guard.
- **Both modules**, `mariadb_tests.rs:26` and `postgres_tests.rs:23`, even
  though PostgreSQL passes today. It passes by accident, and `RFC 045 §2.1` is
  a rule about fixtures, not about MariaDB.
- **The guard's shape is yours to choose and to justify in the report.** Each
  test is its own `#[tokio::test]` runtime, so the guard is awaited from many
  runtimes; whether a given primitive holds across them is a measurement, not
  an assumption. **If the one you pick does not hold, say so and stop.**

**Report any better approach you find rather than leaving it in the diff** —
`MDB-001`'s restructure beat its handoff's suggestion and went unmentioned.

## Explicitly not in this unit

- **No change to `crate::pool::migrate` itself**, or to any product path.
  `RFC 046` proposed MariaDB locking code, `set_locking(false)`, a startup
  refusal and a new `StorageError` variant. **All four were struck.** A variant
  is not free either: `peisear-web/src/error.rs:216` matches that enum
  exhaustively with no wildcard arm.
- **No `--test-threads=1` anywhere**, and nothing in `.github/`. That flag is
  what this series exists to remove; reaching for it here would be circular.
- **No row identifiers.** That is `SED-001` step 2, and it is a separate commit.
- **No move to `connect_isolated_test_database`**, and no new fixture.
- **No sleep, no retry, no reordering of tests** to make a race less likely. A
  race made rarer is a race.

## Proof required

- **The `§1` table**, four results, each classified from its own log, on fresh
  databases, with any failing test named.
- **The MariaDB `--lib` line green unpinned on a fresh database** — case 1
  turned green, 19 of 19. This is the cell `RFC 045 §6` cannot reach without
  this unit.
- **PostgreSQL and SQLite `--lib` still green**, to show the fixture edit
  stayed in the fixture.
- **`git diff --stat`**: the only files touched are the two `*_tests.rs`
  fixtures. If anything else appears, explain it before the rest of the report.
- `fmt`, `clippy -D warnings`, and the full per-target block, per `DEC-007` —
  **never `cargo test --workspace`**.
- **A statement of where every number was taken** — dev machine or CI runner.
  No report in this series may omit it.

## Report to

`.git-exclude/review-request/MIG-001-the-migration-runs-once/README.md`, with
logs under its own `data/`, as `SED-001` did.

---

## Outcome, 2026-12-26

**Accepted and landed as `729674b`.** The guard removed the migration race
completely — zero panics at `migrated_pool()`'s `.expect("migrate")`, down from
18 of 62, on two fresh containers. `RFC 045 §4.3` records the measurement and
`§7` the two races it exposed underneath.

**The report declined to commit, citing this handoff's own proof list, and it
was right to.** The criterion it could not meet was mis-assigned by me: it
asked for the unpinned-green cell, which has three independent causes, from a
unit scoped to one. `RFC 045 §6` records the strike and moves that cell to
`PIN-002`. **Three of the report's claims did not survive verification at
source** — the `1062` split, the `_sqlx_migrations` attribution, and the module
test count — and a fourth, *“`SED-001` step 2 will very likely close it as a
side effect”*, is refuted by the report's own logs: four of its nine MariaDB
failures strike rows that already carry a fresh UUID id **and** a fresh UUID
email. `RFC 045 §7` has the detail.
