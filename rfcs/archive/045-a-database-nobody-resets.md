# RFC 045: A database nobody resets

**Status**: **Superseded by RFC 048** 2026-12-27. Its central design choice —
fresh identifiers on a shared database rather than a database per test — was
measured by `ISO-001` and **did not survive the measurement**: isolation closes
all three races this work found, costs +3s and +12s per `--lib` step on CI's
own runner, and is 24 lines smaller because it deletes the guard this document
added. The replacement is
[`RFC 048` — A test owns its database](../accepted/048-a-test-owns-its-database.md), which
explains at its `§1` why it replaces rather than amends, and records at its
`§3` what this document's `§3` got wrong. **The finding here is real and the
measurements stand**; what was reversed is the design chosen from them. Series
[`089`](../handoffs/089-a-database-nobody-resets/README.md) continues under
`RFC 048` and keeps its name, which is this document's slug.

*Previously:* **Accepted** 2026-12-26 by the owner, *"Yes. Accepted."*, proposed
the same day. **Amended 2026-12-26** by `SED-001`'s measurement — `§4`'s
falsification was taken and its outcome is recorded at `§4.1`; `§1.1`'s
population was short by one and is corrected there. **Amended again the same day**, after the owner answered
*"Yes. However, verify carefully it matches my fundamental philosophy."* to a
separate RFC: that verification **withdrew
[`RFC 046`](046-a-lock-nobody-takes.md) before it was accepted** and
folded its surviving measurement in here — `§2.1` is the companion rule,
`§4.2` the measurement, `§5.3` the unit, `§8` the bound. **Four of that
document's claims were the architect's and all four were struck**, including a
harm argued from a deployment `NFR-PERF-001` puts out of scope. He authorized the `0.86.0` row earlier the same
day with *"Yes. Authorized. Verify carefully each of them matches my
fundamental philosophy."* — and **that verification struck three of the
architect's own claims, and changed the remedy, before this document was
written** (`§3`). *Proposed 2026-12-26 by the architect.*
*Scoped from `PIN-001`'s measurement of what `--test-threads=1` buys, whose
two reported failures turned out to have a different cause than the unit, the
roadmap row, or this architect first said.*

**Re-acceptance requested 2026-12-26, on this text as it now stands.** The
owner accepted this document once, on text proposed the same day. **Nine of its
twenty sections now have amended bodies and two more were added outright** —
including `§5.3`, an entire unit he had never read, and a struck proof
obligation at `§6`. Acceptance stopped being a property of the text, and
*“finally clean”* cannot survive a folder that says accepted about text nobody
accepted. **[`RFC 047`](../proposed/047-errata-not-scope.md) is the rule that
stops it recurring** — errata may land in an accepted document, scope may not —
and this document is the one case it does not apply to retroactively. **Until
the owner answers, the standing acceptance of 2026-12-26 is what governs**, and
`§5.3` has already shipped under it; nothing here is being treated as
unauthorized.

## What you are accepting, as of 2026-12-26

Stated in one place so it need not be reconstructed from nine amended sections.
**This block adds nothing — every line is already an obligation in the body**,
and if it disagrees with the body, the body wins.

| | obligation | where | state |
|---|---|---|---|
| 1 | The two backend fixtures migrate **once per process**, not once per test | `§5.3` | **done**, `729674b` |
| 2 | Every hand-written row in both modules carries a **fresh identifier**, and a row counts only when **every** unique column is fresh, `email` included | `§5.1` step 2 | **paused**, see below |
| 3 | `--test-threads=1` leaves `test.yml` and `CONTRIBUTING.md` in **one commit**, on `PIN-001`'s 43-of-45 evidence | `§5.2` | not started |
| 4 | Both backend `--lib` lines run **twice in the same job** — the machine-readable reader | `§5.2` | not started |
| 5 | Both lines green unpinned on a fresh database, timed whole against the pinned figure | `§5.2` | not started |
| 6 | No move to `connect_isolated_test_database`, no new fixture, nothing in `.github/` beyond the flag and the repeated run | `§5.1`, `§7` | **under measurement** |
| 7 | Every report states **where each number was taken** — dev machine or CI runner | `§6` | held |

**Two of those are live questions, not settled obligations.** Row 2 is paused
and row 6 is being measured, because `§3`'s rejection of isolation rested on a
cost figure that was wrong and on a reading of the owner's own cost sentences
that inverted both of them. **If the measurement favours isolation, rows 2, 4
and 6 change — and by `RFC 047` that is a new RFC, not an edit to this one.**

## Summary

Two test modules cannot be run twice against the same PostgreSQL or MariaDB
server. They pass the first time and fail the second with a duplicate-key
violation, because they seed rows under hand-written identifiers into a
database that nothing resets. **In CI this is invisible**, because every job
gets a new service container. **Locally it looks like flakiness.**

This RFC does four things: it states what the modules actually depend on; it
makes those modules **migrate once rather than once per test** (`§5.3`,
`MIG-001`, complete); it replaces the hand-written identifiers with fresh ones
(`§5.1` step 2); and it makes the property *readable by a machine* rather than
written down, by running those tests twice in the same job (`§5.2`).

**It also removes `--test-threads=1` from the 43 run lines that `PIN-001`
measured as not needing it** — but on that unit's evidence and with that
unit's own caveat, not on the claim this RFC withdraws.

**Two corrections to this summary, 2026-12-26, both errata.** It described
three things and the document now has four — `MIG-001` was added at `§5.3`
after the owner accepted this text, and that addition is one of the reasons
the document is back for re-acceptance. And it called fresh identifiers *“the
pattern this crate already chose for the identical case”*: **that is wrong.**
`con005` chose it, but `pool::connect_isolated_test_database` — a fresh,
uniquely-named, migrated database per test — is what `peisear-web`'s
integration harness, `peisear-notify` and four `peisear-storage` modules use,
including for these two backends. **These two modules are the holdouts, not the
precedent.** `§3` rejected isolation for them and that rejection is now under
measurement.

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

### 2.1 The companion rule, added 2026-12-26

**A test that shares a database migrates it once, not once per test.**

Same subject as `§2`, same two modules, and found the same way: by measuring.
`§2` says what a test may not assume about a database's *contents*; this says
what it may not assume about its *schema*. Both are the precondition nobody
wrote down, which is what this RFC is about.

**Why it is a rule and not an implementation note**: no backend peisear
supports guarantees that concurrent `migrate()` calls against one database are
safe. PostgreSQL happens to be safe because `sqlx` takes a working advisory
lock. **MariaDB's lock is inert and SQLite's is a literal no-op**, both
measured in `§4.2`. A fixture that relies on the one backend that happens to
hold is relying on an accident.

**Read by the same reader**, at no extra cost: the MariaDB `--lib` line
**unpinned** fails today on a fresh database's *first* run, so `§2`'s repeated
run covers this rule too. One reader, two rules.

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

~~The cause is **[`RFC 046` — A lock nobody takes](046-a-lock-nobody-takes.md)**:
`sqlx`'s migration lock is inert against MariaDB, so concurrent migrators race.
It is a product defect, not a fixture one, and it is **not** folded into this
RFC — this document's rule is test hygiene, that one's is migration safety.
**`§5.1` step 2 and `§5.2` are both blocked on it.**~~

**Struck 2026-12-26, and it should have gone with the withdrawal.** Only the
first sentence survives: the lock *is* inert against MariaDB. It is **not** a
product defect — that claim is what `§3` records being struck — the finding
**is** folded into this RFC as `§5.3`, and `§5.1` step 2 is no longer blocked.
When `RFC 046` was withdrawn the fold updated `§2.1`, `§4.2`, `§5.3` and `§8`
and **left this paragraph asserting the opposite two sections earlier**, where
a reader meets it first. Found by a hand scan, not by a tool: as with the two
dead links the same withdrawal left behind, **nothing in this repository checks
`rfcs/` for either stale cross-references or broken links.**

### 4.2 Why the fourth axis fails, measured 2026-12-26

**All 19 of `dialect::mariadb_tests`' own tests call `migrated_pool()`, and in
case 7 all 19 failed** — every panic at `mariadb_tests.rs:26:39`, which is that
fixture's `.expect("migrate")`. The 43 that passed are the crate's other
tests. **The counts** are from the log and the module; **the table name in
parentheses is not** — see the note below it:

```
17x  Duplicate entry '1' for key 'PRIMARY'   (_sqlx_migrations)
 1x  Duplicate entry '2' for key 'PRIMARY'   (_sqlx_migrations)
 1x  1146  Table 'peisear_ci.issues' doesn't exist   while applying migration 2
```

**Two corrections to this block, 2026-12-26.** First, `_sqlx_migrations`
**never appears in the log** — MariaDB's `1062` message names the key, not the
table. The attribution is a sound inference (the panic is inside `migrate`, and
that table's primary key is `version`, so version 1 is entry `'1'`) but it was
printed under a line reading *“not inferred”*, which it was. `MIG-001`'s report
made the identical move and is told so; this document made it first. Second,
**these counts are one run's, not the signature**: `MIG-001` reproduced the
same defect and measured **18× `'1'` and no `'2'`**. Anyone citing a split
here must read their own log — `MIG-001`'s report carried this line's numbers
instead of its own, which is the error this series keeps recording.

The last is the telling one: a migrator read the tracking table, concluded
migration 1 was applied, skipped it, and ran migration 2 against tables that
did not exist. **Nineteen migrators racing, not nineteen tests colliding.**

**`sqlx 0.8.6` does ask for a lock on every backend**, enabled by default
(`sqlx-core/src/migrate/migrator.rs:49-54`) and held across the apply loop
(`:147-182`). The three answers differ:

| backend | call | holds? |
|---|---|---|
| postgres | `pg_advisory_lock($1)` (`sqlx-postgres/src/migrate.rs:182`) | **yes** — returns void, blocks, cannot fail |
| mariadb | `GET_LOCK(?, -1)` (`sqlx-mysql/src/migrate.rs:146`) | **no** — see below |
| sqlite | `Ok(())` (`sqlx-sqlite/src/migrate.rs:123-125`) | **no** — a literal no-op, by design |

**All three discard the return value.** That is harmless for the first and
meaningless for the third, but not for the second. Measured at a `mariadb:11`
probe container, server `11.8.10-MariaDB-ubu2404`, the version
`.github/workflows/test.yml:1641` already names:

```
SELECT GET_LOCK('t1', -1)  ->  NULL     IS_USED_LOCK('t1')  ->  NULL
SELECT GET_LOCK('t2', 10)  ->  1        IS_USED_LOCK('t2')  ->  7
SHOW WARNINGS: 1411  Incorrect timeout value: '-1' for function get_lock
```

**MariaDB rejects the negative timeout `sqlx` hardcodes**, acquires nothing,
raises a *warning* rather than an error — so the call succeeds and `?` passes —
and answers `NULL`, which is thrown away. MySQL reads a negative timeout as
infinite; MariaDB does not.

**This is not a product defect, and `RFC 046` was withdrawn for saying it
was.** `NFR-PERF-001` — **P1, Implemented** — is *“teams of roughly 5–30 users
on a single node with SQLite. Horizontal scaling is out of scope.”* The
product calls `pool::migrate` **once per process** (`main.rs:263`) and is not
exposed in the shape this project supports. **The fixture calls it 19 times**,
which the product never does. `§8` records what would have to change first if
that requirement ever does.

### 4.3 What `MIG-001` measured, 2026-12-26

**The guard works, completely.** MariaDB `--lib`, unpinned, on a fresh
container: **before, 18 of 62 failed**, every panic at
`mariadb_tests.rs:26:39` — the fixture's own `.expect("migrate")` — and all
18 `Duplicate entry '1' for key 'PRIMARY'`. **After, zero panics at that
site**, on two separate fresh containers. Pinned MariaDB is 62/62 either way;
PostgreSQL and SQLite `--lib` are unaffected in the pinned CI shape.

**SQLite shares no database at all, which is the answer `RFC 046 §8` should
have given.** Under default features `dialect::mariadb_tests` and
`dialect::postgres_tests` are compiled out entirely, and **every** SQLite
fixture in this crate opens `sqlite://{path}` on its own fresh temporary
file — verified at all seven call sites: `dialect/tests.rs:15`,
`pool/tests.rs:32`, `:127`, `:494`, `notifications/tests.rs:15`,
`optimistic_lock_guards.rs:66`, `session_generation_write_race.rs:24`,
`con005_transaction_seam_tests.rs:59` and `issue_comments.rs:160`. **No
SQLite test shares a database, so no concurrent migrator can exist there**,
and `§4.2`'s no-op lock is harmless in this crate's tests for a structural
reason rather than by luck. `RFC 046 §8` excused SQLite as *“not claimed
either way”* and was struck for it; this is the claim it owed.

**And removing the migration race exposed two further races underneath it,
on rows rather than on migrations.** Both were there before and neither is
`§4.2`'s. They are recorded at `§7` and they are why `§6`'s third bullet was
wrong. **Neither is closed by `§5.1` step 2 as that unit was originally
worded** — the correction is at `§5.1`.

## 5 — Units

**The section numbers are identifiers, not the order.** They are cited by the
handoffs and by `SED-001`'s report, so they do not move. **The order of work
is `§5.3`, then `§5.1` step 2, then `§5.2`** — set 2026-12-26 on `SED-001`'s
measurement, because `§5.2` removes the pin and the pin is currently the only
thing keeping MariaDB migrations safe in CI.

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

**Not in this unit**: no move to `connect_isolated_test_database`, no new
fixture. **Amended 2026-12-26** — this unit originally also forbade changing
`migrated_pool()`'s shape. `§5.3` now changes exactly one line of it, so the
ban is narrowed to: `SED-001` does not change it, `MIG-001` does, and neither
touches how it connects.

**`SED-001` step 1 is complete and accepted** (2026-12-26). It measured all
eight cases and stopped, correctly, under `§4`.

**Step 2's scope corrected 2026-12-26, after `MIG-001`.** The handoff told the
unit to derive the identifier set from *“every `INSERT` … Project and user ids
count too **if a test writes them without `ON CONFLICT DO NOTHING`**.”* That
exclusion excuses exactly the row that now fails: `postgres_tests.rs`'s seeded
`'u'` **has** `ON CONFLICT (id) DO NOTHING` and still collides on
`users_email_key` (`§7`). The clause assumed that naming one conflict target
protects a row — **the same mistake the code under test makes**, reproduced in
the remedy. It is struck. **Step 2 covers every hand-written row these two
modules create, whatever conflict clause it carries**, and a row is only
covered when *all* of its unique columns are fresh, `email` included, not just
its `id`. **`MIG-001` unblocked step 2**; it is no longer blocked on `§5.3`.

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
4. **The unpinned-green cell, moved here from `§6` on 2026-12-26.** Both
   backend `--lib` lines green unpinned on a fresh database is **this** unit's
   proof, because this is the unit that removes the pin. It is not reachable
   until `§7`'s two residuals are answered, and `§8` records that the answer
   for MariaDB may be *the pin stays*.

### 5.3 `MIG-001` — the migration runs once

**Added 2026-12-26, and it runs before `§5.1` step 2 and `§5.2`.** Folded in
from the withdrawn [`RFC 046`](046-a-lock-nobody-takes.md), whose
measurement stands and whose remedy did not.

**The whole of it**: the two backend fixtures call `crate::pool::migrate` once
per process instead of once per test. `migrated_pool()` keeps its shape — same
signature, same `DATABASE_URL`, same per-test pool — and only the `migrate`
call moves behind a process-wide once-guard.

**Nothing in the product changes.** No lock, no `set_locking`, no startup
refusal, no new `StorageError` variant — which matters, because
`peisear-web/src/error.rs:216` matches that enum **exhaustively, with no
wildcard arm**, so a variant is not free. `RFC 046` proposed all four of those
things and `§3` of that document records why they went.

**One mechanism risk, to measure rather than assume**: each test is its own
`#[tokio::test]` runtime, so a once-guard is awaited from many runtimes. If the
chosen guard does not hold across them, **say so and stop** — do not reach for
a sleep, a retry, or `--test-threads=1`, which is the flag this series exists
to remove. The guard's shape is the unit's to choose and to justify; this RFC
fixes the property, not the type.

**Not in this unit**: no change to `pool::migrate` itself, no change to the
PostgreSQL or SQLite product paths, no row identifiers (`§5.1` step 2), and
nothing in `.github/`.

**Complete, 2026-12-26.** The guard is `tokio::sync::OnceCell`, chosen and
justified by the unit as this section asked: `std::sync::OnceLock` has no
async `get_or_init`, and driving a migration through it from inside a running
`#[tokio::test]` would mean blocking that runtime's own thread. The mechanism
risk this section named did not materialise — `§4.3` has the measurement. The
diff is the two fixtures and nothing else, 28 lines including doc comments.
**The unit declined to commit** because `§6`'s third bullet required a cell it
could not reach; that bullet was mis-assigned, not unmet, and the correction is
recorded there. Landed as `729674b` on review.

## 6 — Proof required

- The `§5.1` table: **four results per backend, on fresh databases**, each
  classified from its own log, with failing tests named.
- After the fix: **both backend `--lib` lines green on a second consecutive
  run**, pinned and unpinned, on a database that already ran them.
- **`§5.3` first**: ~~the MariaDB `--lib` line **green unpinned on a fresh
  database** — the one cell that is red today, 19 of 19 — and PostgreSQL and
  SQLite `--lib` still green, to show the fixture edit stayed in the fixture.~~
  **Struck and re-assigned 2026-12-26.** This asked `MIG-001` for a *state of
  the world after the fix*, in the slot where *what the unit must do* belongs.
  The unpinned-red cell turned out to have **three independent causes** and the
  unit was scoped to one; before the fix the other two were masked, every one
  of the 18 failures being the migration race, so the criterion read as a
  requirement while it was really a prediction. **An exit criterion states what
  the unit must do, not what the world must then look like, when the world's
  state has causes outside the unit's scope.** `MIG-001`'s real obligation —
  *no panic at `migrated_pool()`'s `.expect("migrate")`, on a fresh database,
  unpinned* — was met in full and twice. **The unpinned-green cell moves to
  `§5.2`**, which is the unit that removes the pin and therefore the unit that
  must prove the pin is removable.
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
- **It does not fix `sqlx`.** The MariaDB lock defect in `§4.2` is upstream.
  Reporting it there is **outward-facing and the owner's to decide**.
- **It does not explain MariaDB's `1213`, which `MIG-001` reproduced at
  scale.** `SED-001`'s case 8 failed **one** test with `1213 Deadlock found
  when trying to get lock` on an already-migrated database. With the
  migration race gone, the same signature failed **9 of 62, twice, 8 of the 9
  the same named tests** — and it is **two sites, not one**. Five panic at
  `mariadb_tests.rs:132`, the `.unwrap()` on `seed_one_issue`'s shared
  `INSERT IGNORE INTO users … ('u', 'u@example.test', …)`. **The other four
  panic at `:549`, `:654`, `:803` and `:876`, every one a
  `crate::users::insert` whose id is `uuid::Uuid::new_v4()` and whose email
  is `format!("{user_id}@example.test")` — both already unique.** Those four
  rows already carry their own identity, which is exactly what `§5.1` step 2
  proposes to give the rest, and they deadlock anyway. **So `§5.1` step 2
  cannot close this**, and `MIG-001`'s report was wrong to expect it to.
  `INSERT IGNORE` also ignores *every* duplicate-key error, not one named
  conflict, which is why zero `1062` appears on any seeded row: this is
  InnoDB lock contention, not a constraint-coverage gap. **Unexplained,
  reproduced, localized to two sites, and still out of scope.**
- **It does not fix PostgreSQL's `users_email_key` race, which is a
  constraint-coverage gap and a different disease.** `postgres_tests.rs:124`
  writes `INSERT INTO users … ON CONFLICT (id) DO NOTHING`, and `id` is the
  only conflict target it names, while `0001_initial.sql:32` declares
  `email TEXT NOT NULL UNIQUE` — a separate index. Under real concurrency two
  first-time inserts can both pass the id check before either commits and
  then collide on the index `ON CONFLICT` was never told about: **`23505 …
  "users_email_key" … Key (email)=(u@example.test) already exists`**, 1 of 76
  on the first post-fix run and 2 of 76 on the second, against **three**
  pre-fix runs of 76/76 on this unit's own measurement — one at step 1 and
  two from a `git worktree` baseline at the untouched commit. This one **is**
  `§5.1` step 2's subject, once that unit stops excusing the row.
- **It adds no requirement**, and the register's population guard stays at
  182.
- **It does not retrofit the other shared-database modules.** `con005` already
  complies; `dialect::tests` uses a per-run temporary SQLite file. If a third
  appears, `§2`'s reader catches it in the job that adds it.

## 8 — Bounds

**Three units, three commits, one series** — `§5.3` was added 2026-12-26 and
runs first.

**One thing is recorded here rather than fixed, deliberately.** `§4.2` measured
that `sqlx`'s migration lock is inert on MariaDB and absent on SQLite. peisear
is safe from that **only** because `NFR-PERF-001` puts horizontal scaling out
of scope and the product migrates once per process. **If that requirement ever
changes, this is a named prerequisite**: two peisear processes migrating one
MariaDB or SQLite database have nothing serializing them, and the failure is
not a clean error but a schema recorded as migrated and not migrated. Written
down so the cost is already known rather than discovered.

**`PIN-002` may not be able to unpin both backends, and that is now the
likely outcome rather than a risk.** `§7`'s two residuals both stand between
the pin and its removal, and only one of them is in this series' scope.
PostgreSQL's is `§5.1` step 2's to close. MariaDB's `1213` is an InnoDB
deadlock that already strikes rows carrying fresh UUID identity, on a backend
`NFR-PERF-001` does not name, in a test fixture, measured on a 32-core dev
machine rather than CI's runner. **If closing it requires anything this RFC
bans — a retry, a sleep, a reorder — then MariaDB's `--lib` line stays pinned
and `§5.2` records why instead of removing the flag from both.** A pin that is
documented as load-bearing is cleaner than a race made rarer. **Which of those
`PIN-002` becomes is a scope decision and the owner's to authorize**, not a
thing to settle inside the unit.

The original bound stands:  The first unit may stop the release
entirely under `§4`, and that is a success rather than a failure of this
document. Nothing here authorizes a force-push, a tag edit, a workflow change
beyond the single flag and the repeated run, or any change to repository
settings, which are the owner's.
