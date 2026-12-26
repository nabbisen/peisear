# RFC 045: A database nobody resets

**Status**: **Accepted** 2026-12-26 by the owner, *"Yes. Accepted."*, proposed
the same day. **Amended 2026-12-26** by `SED-001`'s measurement — `§4`'s
falsification was taken and its outcome is recorded at `§4.1`; `§1.1`'s
population was short by one and is corrected there. He authorized the `0.86.0` row earlier the same
day with *"Yes. Authorized. Verify carefully each of them matches my
fundamental philosophy."* — and **that verification struck three of the
architect's own claims, and changed the remedy, before this document was
written** (`§3`). *Proposed 2026-12-26 by the architect.*
*Scoped from `PIN-001`'s measurement of what `--test-threads=1` buys, whose
two reported failures turned out to have a different cause than the unit, the
roadmap row, or this architect first said.*

## Summary

Two test modules cannot be run twice against the same PostgreSQL or MariaDB
server. They pass the first time and fail the second with a duplicate-key
violation, because they seed rows under hand-written identifiers into a
database that nothing resets. **In CI this is invisible**, because every job
gets a new service container. **Locally it looks like flakiness.**

This RFC does three things: it states what the modules actually depend on, it
replaces the hand-written identifiers with fresh ones — **the pattern this
crate already chose for the identical case** — and it makes the property
*readable by a machine* rather than written down, by running those tests twice
in the same job.

**It also removes `--test-threads=1` from the 43 run lines that `PIN-001`
measured as not needing it** — but on that unit's evidence and with that
unit's own caveat, not on the claim this RFC withdraws.

## 1 — What was found, measured at source

### 1.1 The five failures are not a race

`PIN-001` reported `peisear-storage --features postgres --lib` and its MariaDB
twin as the only 2 of 45 pinned run lines that fail unpinned. Its log names
the failures exactly:

```
dialect::postgres_tests::planned_range_is_refused_even_when_it_is_not_the_first_assignment
dialect::postgres_tests::self_parent_is_refused_even_when_it_is_not_the_first_assignment
dialect::postgres_tests::translate_trigger_error_maps_a_real_self_parent_violation
dialect::postgres_tests::translate_trigger_error_maps_all_four_remaining_validations
dialect::postgres_tests::two_writes_in_one_postgres_transaction_still_advance_the_lock_token
```

each with `duplicate key value violates unique constraint "issues_pkey"` and a
detail naming the id: `i-not-first`, `i-parent-1`, `i-self-parent`, `i-token`,
`i-dates-not-first`.

**A race requires two concurrent inserts of the same identifier. This code
cannot produce one.** Each of those five ids appears **exactly once** in
`postgres_tests.rs`, each once in `mariadb_tests.rs`, and the two modules are
behind mutually exclusive features so they never run in one process. A
collision therefore cannot come from inside a single run.

**Corrected 2026-12-26, after `SED-001` measured it.** *The five above are
PostgreSQL's.* MariaDB's module seeds a **sixth**, `i-move-parent`
(`mariadb_tests.rs:335`), which fails a second pinned run with the others — so
that backend's second run fails **6 of 62**, not five. The reasoning in this
section is unaffected: each id still appears exactly once per module and the
modules still never run in one process. **Only the census was short**, which is
what `§2` of the series README warned this list was not — the population.

### 1.2 What the modules actually depend on

Read at source:

- `postgres_tests.rs:19-25` and `mariadb_tests.rs:22-28` — `migrated_pool()`
  reads `DATABASE_URL`, calls `pool::connect`, calls `pool::migrate`, and
  **does nothing else**. Every test in the module shares one physical
  database.
- `postgres_tests.rs:109-128` — `seed_one_issue` inserts `users` and
  `projects` with `ON CONFLICT (id) DO NOTHING`, and then inserts `issues`
  **with a hand-written id and no such clause**.
- `pool.rs:183` and `pool.rs:287` — `migrate` runs `sqlx::migrate!` and
  nothing more; **no migration in either directory contains `TRUNCATE` or
  `DROP TABLE`**.

So the precondition these modules actually carry is **"the database you point
at has never run this suite before"**. In CI that holds for one reason only,
and the fixture's own comment states it: the service container *"is discarded
at the end of the job regardless"* (`pool.rs:528`).

### 1.3 The harm nobody wrote down

**`peisear-storage`'s backend tests cannot be run twice against a persistent
server.** A contributor who keeps a local PostgreSQL gets a green first run
and a red second, and the second reads as flakiness rather than as leftover
state. Nothing in this repository says so — not the contributor guide, not
`DEC-007`'s block, not the modules' own doc comments, which describe the
shared database as a convention rather than as a constraint.

This is the harm this RFC is for. It is continuous, it falls on contributors,
and it is **confusing in the precise sense the owner's second principle
names**: the failure says `duplicate key`, which points at the test's data,
when the cause is the previous run.

### 1.4 The answer this crate already chose

`con005_transaction_seam_tests.rs:48-61` uses **the same shared-database
fixture** and records why it is safe:

> every row these tests create carries a fresh UUID, so … there is nothing to
> reset between runs

**The decision has already been made in this crate, for this exact pattern,
and it costs nothing.** `postgres_tests` and `mariadb_tests` were written to
`PG-001`'s older precedent and never revisited.

## 2 — The rule

**A test that writes into a shared database gives every row it creates a fresh
identifier.**

One sentence, no exceptions, and it is the rule `con005` already follows. It
is not "use a database per test": that is a second, heavier answer to the same
question, and `§3` explains why this RFC withdrew it.

**The rule is read by something, not written down and hoped for.** `RFC 044`
shipped the principle eight days of work ago — a convention nothing reads
drifts — so stating a rule here without a reader would reproduce the defect
that release was about. The reader is the property itself: **the two backend
`--lib` lines run twice in the same job.** A test that depends on a fresh
database fails the second run, immediately, by name, in the job that
introduced it. Nothing to maintain, nothing to go stale, and no new code.

## 3 — What the verification struck

The owner authorized the row and asked for the check. Three claims in it were
the architect's and none survived.

1. **"Run in parallel, two collide on the primary-key constraint."** Struck —
   `§1.1`. The collision is **across runs**. `PIN-001`'s method says each
   backend line was *"run once pinned and once unpinned"* against one `podman`
   container: **the pinned run seeded the rows the unpinned run tripped on.**
   The variable that changed was the run's ordinal, not its thread count.
2. **"The pin is what keeps them green."** Struck. **A fresh container is.** A
   second *pinned* run fails the same way, which follows from `§1.2` and is
   `§4`'s first measurement.
3. **"Reversed, it ships a red CI."** Struck, and it was the row's stated
   risk. Removing a flag cannot redden a job whose database is new each time.

**The remedy went with them.** The row proposed
`connect_isolated_test_database` for every test in both modules: `CREATE
DATABASE` plus a full migration **64 times per run** — 33 PostgreSQL tests, 31
MariaDB — on every job and every local run, permanently. Against *"I don't
care initial cost so much but do care about maintenance cost (continuous)"*
and *"less is more"*, a fresh identifier is one edit with no recurring cost
and the crate's own existing answer. **The heavier remedy is not wrong; it is
more than the problem needs**, and `§7` keeps it on the record as the fallback
if `§4`'s measurement contradicts `§1`.

**One caveat the row dropped and this RFC carries**: every number in
`PIN-001`'s package is from a dev machine. **None is from CI's own runner** —
the unit said so plainly under *What was not measured*, and the row omitted
it while quoting its figures.

## 4 — What is derived rather than measured

**`§1.2`'s conclusion is read from the code, not yet observed.** Nobody has
run either backend `--lib` line twice against one database. That measurement
is the first thing the first unit does, and it is stated here as a
falsification rather than a formality:

- **If a second consecutive *pinned* run fails** with the same duplicate-key
  ids, `§1` is confirmed and the unit proceeds.
- **If it passes**, `§1` is wrong, the pin is doing something this RFC does
  not understand, and **the unit stops and reports** rather than editing the
  modules.

This is the shape `0.84.0`'s review asked for and `0.85.0`'s philosophy check
enforced: the claim that carries the work is the claim that gets measured
first.

### 4.1 The outcome, measured 2026-12-26 by `SED-001`

**Confirmed on three axes of four**, each from its own log, on a fresh
database per case, dev machine not CI runner:

| backend | pinned ×1 | pinned ×2 | unpinned ×1 | unpinned ×2 |
|---|---|---|---|---|
| postgres | 76/76 | **71/76** — `§1.1`'s five ids | 76/76 | **71/76** — same five |
| mariadb | 62/62 | **56/62** — those five plus `i-move-parent` | **see below** | **see below** |

So `§1` holds, and holds for the stated reason: a second run against a seeded
database collides on hand-written ids, pinned or not. **The pin was never what
kept these two modules green**, exactly as `§3` already concluded.

**The fourth axis produced neither outcome this section anticipated.** MariaDB
unpinned cannot pass even once against a fresh database: 19 of 62 fail inside
`migrated_pool()`'s own `.expect("migrate")`, with no duplicate key on any
seeded row. `SED-001` classified it as this series' *"anything else"* and
**stopped at step 1 rather than editing a test to fit the theory**, which was
correct — `§6` requires both lines green on a second consecutive run *pinned
and unpinned*, and no amount of fresh identifiers reaches that cell.

The cause is **[`RFC 046` — A lock nobody takes](../proposed/046-a-lock-nobody-takes.md)**:
`sqlx`'s migration lock is inert against MariaDB, so concurrent migrators race.
It is a product defect, not a fixture one, and it is **not** folded into this
RFC — this document's rule is test hygiene, that one's is migration safety.
**`§5.1` step 2 and `§5.2` are both blocked on it.**

## 5 — Units

### 5.1 `SED-001` — rows carry their own identity

**Measure first.** On a fresh database for each case, for both backends:
pinned once, pinned twice consecutively, unpinned once, unpinned twice
consecutively — four results per backend, each with its pass/fail count and
any failing test named. **Report the table before changing any test.** `§4`
governs what happens next.

**Then the fix**, assuming `§1` is confirmed: every row these two modules
create carries a fresh identifier, `con005`'s pattern. The ids are test-local
and visible in the assertions, so the work is mechanical; what is not
mechanical is that **assertions naming an id must keep naming the same row**,
which is what the second run proves.

**Not in this unit**: no change to `migrated_pool()`'s shape, no move to
`connect_isolated_test_database`, no new fixture.

### 5.2 `PIN-002` — the flag leaves, and the property gets its reader

1. **The two backend `--lib` lines run twice in the same job** — `§2`'s
   reader. This lands with, or after, `SED-001`, never before it.
2. **`--test-threads=1` leaves `.github/workflows/test.yml` and
   `.github/CONTRIBUTING.md` in one commit**, on `PIN-001`'s 43-of-45
   evidence. One commit, because `0.84.0` compared the two by script and found
   them identical — 38 pinned `peisear-web` targets on each side, neither
   holding one the other lacks — and that agreement is worth keeping.
3. **Time the documented block unpinned, whole**, and record it beside the
   pinned figure. The roadmap row carried a 4.7×–9.7× claim built from four
   targets; this replaces an extrapolation with a number.

## 6 — Proof required

- The `§5.1` table: **four results per backend, on fresh databases**, each
  classified from its own log, with failing tests named.
- After the fix: **both backend `--lib` lines green on a second consecutive
  run**, pinned and unpinned, on a database that already ran them.
- The whole documented block, **timed unpinned**, against its pinned figure.
- `fmt`, `clippy -D warnings`, and the full per-target block, per `DEC-007`.
- **A statement of where every number was taken** — dev machine or CI runner.
  `PIN-001` stated this correctly and the roadmap row lost it; no report in
  this series may omit it.

## 7 — What this RFC does not do

- **It does not move either module to `connect_isolated_test_database`.** That
  is the fallback if `§4`'s measurement contradicts `§1`, and it stays
  documented here for that reason.
- **It does not touch `pool::connect`'s product defaults.** Pool sizing and
  acquire budgets are `RFC 031`'s neighbourhood.
- **It does not change anything a user runs.** No route, no screen, no
  message, no configuration — and that makes `0.86.0` the third consecutive
  release with nothing user-visible, which the roadmap row states for the
  owner rather than hides.
- **It adds no requirement**, and the register's population guard stays at
  182.
- **It does not retrofit the other shared-database modules.** `con005` already
  complies; `dialect::tests` uses a per-run temporary SQLite file. If a third
  appears, `§2`'s reader catches it in the job that adds it.

## 8 — Bounds

Two units, two commits, one series. The first unit may stop the release
entirely under `§4`, and that is a success rather than a failure of this
document. Nothing here authorizes a force-push, a tag edit, a workflow change
beyond the single flag and the repeated run, or any change to repository
settings, which are the owner's.
