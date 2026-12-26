# RFC 046: A lock nobody takes

**Status**: *Proposed 2026-12-26 by the architect.* Found while reviewing
`SED-001`'s step-1 measurement, in the one failure that unit's report could not
place — and traced to a mechanism **neither `RFC 045` nor the report nor the
architect had**. The owner authorized this document the same day, *"Yes."*,
after being told what it would say.

**Supersedes nothing. Blocks [`RFC 045` — A database nobody
resets](../accepted/045-a-database-nobody-resets.md) at `§5.1` step 2 and
`§5.2` (`PIN-002`).**

## Summary

**On MariaDB, peisear runs database migrations with no lock at all.** `sqlx`
asks for one and is refused, the refusal is a warning rather than an error, and
the return value that would have reported it is discarded. Every caller of
`pool::migrate` is affected, including `crates/peisear/src/main.rs:263` — the
server's own startup. Two peisear instances started against one MariaDB
database can leave the schema torn: a migration recorded as applied whose
tables do not exist.

`SED-001` hit this on a fresh database's **first** run and correctly refused to
go further. This RFC is that finding given its own home, because it is not a
test-fixture question: the fixture only exposed it.

## 1 — What was found, measured

### 1.1 The failure `SED-001` could not place

`SED-001`'s case 7 — MariaDB, unpinned, one run, fresh database — failed
**19 of 62**, reproduced at 18 of 62 on a second fresh container. Every one of
the 19 panicked at the same line, `mariadb_tests.rs:26:39`, which is
`migrated_pool()`'s own `.expect("migrate")`. Not one was a duplicate key on a
row any test seeds.

Counted from the log rather than from the report:

```
17x  Duplicate entry '1' for key 'PRIMARY'   (_sqlx_migrations)
 1x  Duplicate entry '2' for key 'PRIMARY'   (_sqlx_migrations)
 1x  1146  Table 'peisear_ci.issues' doesn't exist   while applying migration 2
```

**The nineteenth is the one that matters.** Eighteen migrators tried to record
a migration already recorded — wasteful, recoverable. The nineteenth read the
tracking table, concluded migration 1 was applied, skipped it, and ran
migration 2 against tables that were not there. **That is a torn schema, not a
duplicate row.**

### 1.2 The mechanism, measured at the server

`sqlx 0.8.6` does take a migration lock, on **both** backends, enabled by
default, before `ensure_migrations_table` and held across the whole apply loop
on one acquired connection:

- `sqlx::migrate!` expands to `Migrator { .., ..Migrator::DEFAULT }`;
  `DEFAULT` is `locking: true` (`sqlx-core/src/migrate/migrator.rs:49-54`).
- `run_direct` locks at `:147-148`, before the table is ensured at `:153`.
- PostgreSQL: `SELECT pg_advisory_lock($1)`
  (`sqlx-postgres/src/migrate.rs:182`).
- MariaDB: `SELECT GET_LOCK(?, -1)` (`sqlx-mysql/src/migrate.rs:146`).

**Both discard the return value** — `let _ = query(..).execute(..)`. For
PostgreSQL that is safe: `pg_advisory_lock` returns void and blocks until
acquired, so there is nothing to discard and no way to not hold it. For
MariaDB it is not, because `GET_LOCK` reports its outcome in the value.

Measured 2026-12-26 on a probe container of `mariadb:11`, the tag
`.github/workflows/test.yml` pins — server reported
`11.8.10-MariaDB-ubu2404`, the exact version that workflow's own comment at
`:1641` already names:

```
SELECT GET_LOCK('t1', -1)   ->  NULL     IS_USED_LOCK('t1')  ->  NULL
SELECT GET_LOCK('t2', 10)   ->  1        IS_USED_LOCK('t2')  ->  7
SHOW WARNINGS: 1411  Incorrect timeout value: '-1' for function get_lock
```

**MariaDB rejects the negative timeout `sqlx` hardcodes.** It acquires nothing,
raises a *warning* rather than an error — so `execute` succeeds and `?` passes
— and answers `NULL`, which `sqlx` throws away. MySQL reads a negative timeout
as infinite; MariaDB does not. **The code is correct for MySQL and inert for
MariaDB**, and it is inert silently, which is why nothing has ever reported it.

This accounts for every observation `SED-001` left unexplained: why only
MariaDB; why on a **fresh** database's **first** run, where there is no stale
row to collide with and migrators race to apply migration 1; why
`--test-threads=1` hides it completely, since one migrator at a time has
nothing to race; and why the count is 18 one time and 19 the next.

### 1.3 Where the harm lives

`pool::migrate` is one function per backend and the fixture does not have its
own. `crates/peisear/src/main.rs:263` calls it at server startup, directly
after `pool::connect`, with nothing between them:

```rust
let db = pool::connect(&config.database_url).await?;
pool::migrate(&db).await?;
```

peisear has shipped installable artefacts since `0.53.0` and builds against
MariaDB. **On those builds the startup migration holds no lock.** Two instances
started close together against one database — a rolling restart, a second
container, a retry after a failed start, an operator checking a new
configuration — race the same way case 7 raced, with the same three outcomes
available, one of which is a schema recorded as migrated and not migrated.

**This is not a security finding.** The trigger is an operator starting two
instances; no attacker reaches it, no authentication boundary is involved, and
nothing is exposed. It publishes no exploit, so disclosure timing does not bind
and this document is written in the open like any other. It is a data-integrity
and upgrade-safety finding, and `project_no_production_use_yet` expired at
`0.53.0`, so upgrade breakage is a real cost again.

### 1.4 Why the pin was load-bearing and nobody knew

`--test-threads=1` has been keeping MariaDB migrations safe in CI for as long
as it has been there, for a reason no document states. `PIN-001` priced the pin
across 45 run lines and never measured this one: its `data/` holds a single
log, `postgres_storage_lib_unpinned.log`, and **its `results.tsv` has no
`peisear-storage` row at all**, on either backend. The two storage lines were
reported as failing unpinned by analogy with each other, and `RFC 045 §1.1`
carried that analogy forward as fact.

## 2 — The rule

> **Before peisear runs a migration it holds a lock it has confirmed it holds,
> or it refuses to start.**

The confirmation is the whole of it. A lock request whose answer is discarded
is not a lock; it is a line of code that looks like one. That is the defect
here, and it is the same shape as `RFC 041`'s — a claim nobody reads — moved
from documents into the product.

**Read by**: a test that runs several concurrent `pool::migrate` calls against
one fresh MariaDB database and asserts that every one returns `Ok` and the
schema is complete. That is `SED-001`'s case 7 turned from an accident into a
gate.

## 3 — What the review struck

**The report's own explanation, struck.** `SED-001` wrote that *"whatever
serializes concurrent `sqlx::migrate!` runs safely against PostgreSQL in this
crate's setup does not do the same against this MariaDB server"*, framing
PostgreSQL as holding a protection MariaDB lacks. Read at source, both backends
implement the lock and this crate calls both identically — three `.run(pool)`
lines, no `set_locking`, no per-backend difference (`pool.rs:184`, `:288`,
`:339`). The asymmetry is in **discarding the answer**, not in asking.

**The architect's `0.86.0` claim, struck and then earned.** The philosophy
check struck *"reversed, it ships a red CI"* for resting on no evidence. The
evidence exists now and it is not the claim that was made: removing
`--test-threads=1` reddens the MariaDB line because the migration lock is
inert, not because tests reuse identifiers. The strike was correct. The
conclusion it discarded is true for a cause nobody had found.

**`RFC 045 §1.1`'s population, struck.** Its five ids are PostgreSQL's.
MariaDB's module seeds a sixth, `i-move-parent` (`mariadb_tests.rs:335`), which
fails the second pinned run with the others. `§1.1`'s *reasoning* survives
intact — each id still appears once per module, the modules still never run in
one process — only its census was short.

**The handoff's command table, struck.** `SED-001`'s own matrix specified
`cargo test -p peisear-storage --features postgres --lib`, which cannot
compile: `sqlite` stays on as a default feature and `dialect.rs:182-189`
refuses the pair. The CI-matching shape, `--no-default-features --features
postgres`, was two lines away in `test.yml:1284` — a file the same series
already cited. Written from memory rather than from the file that runs it.

## 4 — What is derived rather than measured

**The production claim in `§1.3` is derived.** What has been measured is
nineteen concurrent migrators **inside one process** tearing a fresh MariaDB
database. Nobody has started two peisear **processes** against one database and
observed it. The mechanism in `§1.2` is measured and says they must behave the
same — `GET_LOCK` is server-side and knows nothing about who asks — but the
unit measures it rather than assuming it:

- **If two separate processes reproduce the tear**, `§1.3` is confirmed and the
  fix lands where `§5` puts it.
- **If they do not**, something serializes across processes that this document
  has not found, **the unit stops and reports**, and the finding is downgraded
  to the test fixture until that something is named.

This is the shape `RFC 045 §4` used and `SED-001` honoured by stopping. The
claim that carries the work gets measured first.

## 5 — Units

### 5.1 `MIG-001` — the lock peisear owns

**Measure first**, per `§4`: two peisear processes, or two independent
single-connection migrators, against one fresh MariaDB database. Report the
outcome before changing anything.

**Then the fix**, assuming `§4` is confirmed, in `pool.rs`'s MariaDB branch
only (`:338-340`):

1. **Stop pretending.** `sqlx`'s inert lock comes off explicitly:
   ```rust
   let mut migrator = sqlx::migrate!("./migrations-mariadb");
   migrator.set_locking(false);
   ```
   `set_locking` takes `&mut self`, so the macro's temporary needs a binding.
   Leaving the call in place would keep a line that reads as a guarantee and is
   not one — the thing `§2` forbids.
2. **Take a lock and read the answer.** `GET_LOCK` with a **positive** timeout,
   on a connection held for the duration, and the returned value checked to be
   exactly `1`. `0` (timed out) and `NULL` (refused, today's silent case) both
   **refuse startup** rather than migrate.
3. **Name the lock after the database**, as `sqlx` does — derived from
   `SELECT DATABASE()` — so two peisear databases on one server do not block
   each other. Mirroring `sqlx`'s own choice rather than inventing one keeps
   the behaviour unsurprising to anyone who knows the library.
4. **Release it** when the migration finishes, success or failure. `GET_LOCK`
   is session-scoped, so a crashed instance releases it when its connection
   dies — state that property, because it is what makes a positive timeout safe
   rather than a deadlock waiting to happen.
5. **Refuse through `StorageError::Bootstrap`**, which already reads
   *"Environment / filesystem problem before the query could run"* and fits.
   **No new enum variant**: `StorageError` is a plain `pub enum` in a published
   crate, and adding a variant breaks exhaustive matches downstream for a
   message an existing variant carries.

**Not in this unit**: no change to the migrations themselves, no change to
`pool::connect`, no change to the PostgreSQL or SQLite branches, no change to
`migrated_pool()` in either test module, and nothing in `.github/`.

## 6 — Proof required

- **`§4`'s measurement**, reported before any edit, with its outcome classified
  from its own log.
- **The `§2` reader**: concurrent `pool::migrate` against one fresh MariaDB
  database, red before the fix and green after. Both states shown.
- **MariaDB `--lib` green unpinned on a fresh database** — `SED-001`'s case 7,
  the exact cell that is red today. This is the measurement that unblocks
  `RFC 045 §5.1` step 2.
- **PostgreSQL and SQLite unchanged**: both `--lib` lines green, pinned, to show
  the branch-local edit stayed local.
- `fmt`, `clippy -D warnings`, and the full per-target block, per `DEC-007`.
- **A statement of where every number was taken** — dev machine or CI runner.

## 7 — What this RFC does not do

- **It does not fix `sqlx`.** The bug is upstream and this is a local guard
  around it. Reporting it upstream is **outward-facing and the owner's to
  decide**, not the architect's to do.
- **It does not explain `SED-001`'s third signature.** Case 8's second run
  failed one test with `1213 Deadlock found when trying to get lock`, on a
  database whose migrations were already applied, so `§1.2` cannot be its
  cause. **Unexplained, recorded here so it is not lost**, and out of scope.
- **It does not give rows their own identity.** That is `RFC 045 §5.1` step 2,
  which this unblocks and does not replace.
- **It does not remove `--test-threads=1`.** That is `PIN-002`, which must not
  land before this.
- **It adds no requirement** and no new public API.

## 8 — Bounds

**SQLite is untouched and unexamined.** `sqlx`'s SQLite migration lock is a
no-op by design and a single-file database has its own serialization; whether
two peisear processes can tear a SQLite schema is **not measured here and not
claimed either way**.

**PostgreSQL is untouched** on the measurement in `§1.2`: its advisory lock
cannot fail silently, and `SED-001`'s cases 3 and 4 ran it unpinned on two
fresh containers, 76/76 both times.

**One user-visible change**, the first in four releases: a MariaDB instance that
cannot take the migration lock refuses to start, by name, instead of migrating
unlocked. That is the point of the change rather than a side effect, and it is
the owner's to weigh.
