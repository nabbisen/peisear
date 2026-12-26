# `SED-001` — Rows carry their own identity

**Series**: [`089`](README.md) · **RFC**: [`RFC 045 §5.1`](../../accepted/045-a-database-nobody-resets.md)
**Handed over**: 2026-12-26 · **Round**: 1

**Read `README.md §1` and `§2` first.** The premise below is derived from the
source, not measured, and you may overturn it; and no list of identifiers in
these documents is the population.

## What this unit is for

`dialect::postgres_tests` and `dialect::mariadb_tests` seed rows under
hand-written identifiers into a database nothing resets, so **they cannot be
run twice against the same server**. CI hides it by discarding its service
container each job. A contributor with a local PostgreSQL gets a green first
run and a red second that reads as flakiness.

## Step 1 — Measure, before changing any test

**Eight runs: four per backend, each starting from a database that has never
run this suite.**

| # | backend | command shape | runs |
|---|---|---|---|
| 1 | postgres | `cargo test -p peisear-storage --no-default-features --features postgres --lib -- --test-threads=1` | once |
| 2 | postgres | the same command | **twice consecutively, same database** |
| 3 | postgres | the same command without `--test-threads=1` | once |
| 4 | postgres | the same, unpinned | **twice consecutively, same database** |
| 5–8 | mariadb | the same four, `--no-default-features --features mariadb` | — |

**The `--no-default-features` in that table was added 2026-12-26, after the
fact.** As first handed over it read `--features postgres`, which **cannot
compile**: `sqlite` stays on as a default feature and `dialect.rs:182-189`
refuses the pair by name. The dev team found it, used the CI-matching shape
from `test.yml:1284`, and said so in its report. **The architect's error** —
written from memory rather than from the file that runs it, in a series that
had already cited that file.

**Each numbered case starts from a fresh database.** Say in the report how you
made it fresh — a new container, or `DROP DATABASE`/`CREATE DATABASE` between
cases — because that is the variable the whole unit turns on, and the previous
unit's two reported failures came from not having it.

**Record per run**: pass/fail counts from the run's own `test result:` line,
every failing test by name, and the error text for each failure, classified as
a duplicate-key violation or something else. Keep the full logs in the
package's `data/`.

## The falsification, which is a real outcome and not a formality

- **Second pinned run fails** with duplicate-key errors on ids its own first
  run inserted → the premise holds. Continue to step 2.
- **Second pinned run passes** → the premise is wrong. **Stop. Report. Do not
  continue to step 2 and do not edit a test to fit the theory.** A report that
  overturns this handoff is the deliverable, exactly as at `IDX-001`.
- **Anything else** — a failure that is not a duplicate key, a failure only
  under parallelism, a pool-acquire timeout (`connect test pool at` is its
  signature) — report it as what it is and stop. `PIN-001` classified a
  failure from its own log rather than assuming, and that was right.

## Step 2 — Only if the premise holds: every row carries a fresh identifier

`con005_transaction_seam_tests.rs:48-61` is the pattern and says why: *"every
row these tests create carries a fresh UUID, so … there is nothing to reset
between runs."* Follow it.

- **Derive the set of hand-written identifiers from each module** — every
  `INSERT`, not only `seed_one_issue`'s argument, and not only the ids named
  in `RFC 045 §1.1`. Project and user ids count too if a test writes them
  without `ON CONFLICT DO NOTHING`.
- **Assertions must keep naming the same row.** Several tests assert on a
  specific id — a parent, a child, a cross-project case. Generating an id per
  row is only correct if each assertion follows its own row; that coupling,
  not the generation, is the work.
- **`migrated_pool()` keeps its shape.** Do not move these modules to
  `connect_isolated_test_database`: `RFC 045 §3` withdrew that remedy because
  it costs `CREATE DATABASE` plus a full migration 64 times per run,
  permanently. `§7` keeps it as the fallback if step 1 contradicts `§1` — and
  choosing it is the architect's call at review, not this unit's.
- **Do not touch `.github/`.** The flag and the repeated run are `PIN-002`.

## Proof required

1. The step-1 table, all eight runs, with the freshness method stated.
2. After the fix: **both modules green on a second consecutive run**, pinned
   and unpinned, against a database that already ran them — the property this
   unit exists to create.
3. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --
   -D warnings`, both exit 0.
4. The per-target block for anything you touched, per `DEC-007`.
5. **Where every number was taken**: dev machine or CI runner.

## Report

`.git-exclude/review-request/SED-001-rows-carry-their-own-identity/README.md`,
with logs under that package's `data/`.
