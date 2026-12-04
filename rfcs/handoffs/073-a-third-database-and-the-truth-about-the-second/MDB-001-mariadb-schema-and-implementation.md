# `MDB-001` — MariaDB: the schema and the third implementation

**Series**: [`073`](./README.md). **Governing RFC**:
[`028`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md)
— `§2` (what is verified), `§3` (MariaDB, not MySQL), `§4` (each difference's
form), `§5` (the six conditions). **Unit**: 3 of 3. **One commit.**

**Read `RFC 028` `§2` before writing any SQL.** Seven results were observed on
a real MariaDB 11.8.10 so that this unit would not have to discover them.

> **Amended 2026-12-04, before this unit was built. `DIA-005` lands first,
> and this unit depends on it.** This unit's own probing established that
> MariaDB has no placeholder numbering: `?` is positional, and 26 production
> call sites rely on SQLite's and PostgreSQL's numbered addressing. The naive
> digit-strip would bind the wrong value to the wrong column at 16 of them
> **without erroring**. That finding was correct, was verified at source, and
> is now its own unit — [`DIA-005`](./DIA-005-one-order-for-every-placeholder.md)
> — because it changes queries on the two backends that ship today while this
> unit is additive. **Do not renumber placeholders here**, and do not write
> the `mariadb` branch of `dialect::sql` until `DIA-005` has landed; once it
> has, that branch is the mechanical digit-strip this handoff always expected,
> and it is then correct rather than merely quiet.

## §1 — what already exists, so you do not rebuild it

- **The per-backend interface is 6 items** in
  `crates/peisear-storage/src/dialect.rs`, each declared once per backend: the
  `Database` and `Pool` types, `for_update`, `sql`, `stale_guard`,
  `translate_trigger_error`. **You add a third implementation of those six.**
  **Do not change the interface's shape** — `RFC 028` `§6` records why a
  redesign was proposed, authorized, and withdrawn.
- **Two `compile_error!` guards** at `dialect.rs:158` and `:164` enforce
  "exactly one backend". Both messages name exactly two features today; both
  must become three-way, and the messages must stay as useful as they are now
  (the existing one names the correct command — keep that property).
- **`migration_drift.rs`** is a filename-level drift guard between
  `migrations/` and `migrations-postgres/`, **unconditional and not
  feature-gated**, with 5 tests and an allow-list `POSTGRES_ONLY`. **A third
  set makes this three-way**, and it is the guard most likely to be
  overlooked.
- **Per-backend SQL fragments already exist** — `dialect.rs:82-83` records
  SQLite's `julianday`/`datetime(…)` meeting PostgreSQL's
  `EXTRACT(EPOCH FROM …)`, and `:381` builds the SQLite form with `format!`
  inside its own branch. **That is the pattern for date and time.** Add
  MariaDB fragments beside them; do not reach for text rewriting.

## §2 — the feature and the migration set

1. **`mariadb` feature** on `peisear-storage`, additive in Cargo terms and
   **exclusive in practice**, selecting `sqlx/mysql`. Extend both
   `compile_error!` guards to all three.
2. **A third migration directory**, `migrations-mariadb/`, parallel to the
   other two.
3. **Extend `migration_drift.rs` to three directories**, keeping its stated
   bound — **filename level only, never SQL semantics** (`PG-002`, `RFC 018`
   P3 `§2`). It needs a `MARIADB_ONLY` allow-list for the same reason
   `POSTGRES_ONLY` exists.
4. **You will almost certainly need a `rowid` surrogate, as PostgreSQL did.**
   `POSTGRES_ONLY` holds exactly one entry —
   `0023_rowid_surrogate_for_ordering.sql` — because **nine production
   queries' `ORDER BY` tiebreaks rely on SQLite's implicit `rowid`** and
   PostgreSQL has none. **InnoDB exposes no `rowid` either.** Establish
   whether those nine queries need the same surrogate on MariaDB (InnoDB's
   `AUTO_INCREMENT` is the likely vehicle), and **if they do, say so and build
   it; if they do not, say why, measured.** Do not leave this implicit.

5. **`migrations-mariadb/` is append-only from its first shipped file, not
   from some later trigger.** `docs/development/migrations.md`'s *Expiry*
   section grants `migrations-postgres/` an exception that lapses the moment
   a release offers *"any released version a reader could actually install
   and run against a real database."* **That condition was met for
   PostgreSQL at `0.59.0` by `SUP-003`'s documented `cargo install
   --no-default-features --features postgres` path** — a reading `DOC-008`
   raised and the architect resolved on 2026-12-04, with the record checked:
   of every commit touching `migrations-postgres/` after the `0.59.0` tag,
   exactly one modified rather than added a file (`c636c55`, `0024`'s
   `INTEGER`→`BIGINT` fix), and it preceded the `0.71.0` tag, so no shipped
   checksum has ever changed. The discipline held in substance for fifteen
   releases without being written down.

   **So do not reproduce the exception for MariaDB.** If this unit ships a
   documented install path for the `mariadb` feature, the condition is met on
   arrival; if it does not, the exception would exist only for the window in
   which nobody could run the thing anyway. Either way the rule to build
   against is the one `migrations/` already carries: **a shipped file is never
   edited; a correction is a new, additive migration.** A file added and
   corrected before its own release tag is not an edit to a shipped file —
   that is what `c636c55` was — and saying which of the two a change is, with
   the tag named, is this unit's to state.

   `migrations.md`'s own *Expiry* text is the architect's to amend at the cut
   under exit criterion 5, and is **not** this unit's to edit.
## §3 — the schema: `TEXT` cannot be a key

**This is the largest single difference, and `RFC 028` `§2.7` verified it on a
real server:**

- `CREATE TABLE t (id TEXT PRIMARY KEY)` → **`ERROR 1170: BLOB/TEXT column
  'id' used in key specification without a key length`**
- `PRIMARY KEY (id(64))` — a prefix key — **is accepted**
- **a foreign key referencing a prefix key fails**: `ERROR 1005 … errno: 150
  "Foreign key constraint is incorrectly formed"`

**So the prefix workaround does not compose, and the columns must change
type.** Measured in the SQLite set: **12** `TEXT PRIMARY KEY` columns, **30**
`REFERENCES` lines, **80** `TEXT` columns in all. PostgreSQL's port kept every
one as `TEXT` (0 `VARCHAR`), because PostgreSQL indexes `TEXT` directly — **so
there is no precedent in this repository for what you are about to do.**

**Per-column lengths, each justified in the migration's own comment.** One
global length is not the answer:

- Ids are `Uuid::new_v4().to_string()` — **36 characters** — so key and
  foreign-key columns holding ids have an exact, documented bound.
- `view_key` and `kind` are **bounded vocabulary strings**, not uuids. Their
  length follows their vocabulary, and the vocabulary is in the code.
- A column whose bound you cannot establish is a finding to report, not a
  number to guess.

**State the divergence plainly in the migration set's own comments**: these
column types differ from the other two sets by necessity, which is a
structural divergence rather than a syntax translation, and it is a
maintenance cost the owner accepted with `RFC 028` `§4` in front of him.

## §4 — the 11 trigger rules, and the plant

**Seven are `*_updated_at` maintenance; four are validation**
(`prevent_sub_issue_nesting_insert`/`_update`,
`issues_planned_range_check_insert`/`_update`) **carrying five codes
`PE001`–`PE005`.**

**What `RFC 028` `§2` already established, so you may rely on it:**

- `SIGNAL SQLSTATE 'PE001' SET MESSAGE_TEXT = '…'` is **accepted at
  `CREATE TRIGGER` time** — no `45000` + `MYSQL_ERRNO` indirection needed.
- It reaches the client **out of band**: `ERROR 1644 (PE001)`.
- **`sqlx` surfaces it**: `code()` → `Some("PE001")`,
  `is_unique_violation()` → `false`. **So MariaDB behaves like PostgreSQL
  here, not like SQLite** — reuse `PE001`–`PE005` **verbatim** and do **not**
  port `DIA-001`'s in-band bracketed prefix.
- **`BEFORE UPDATE OF <column>` is supported and honoured** — verified with a
  control and a `ROW_COUNT()` check — so
  `prevent_sub_issue_nesting_update`'s column restriction ports as written.
- **`BEFORE INSERT OR UPDATE` in one trigger is a syntax error** (`ERROR
  1064`). One trigger per event, which is already both sets' shape.
- **A multi-statement `BEGIN … END` body applies through `sqlx` with no
  `DELIMITER` directives.** `DELIMITER` is a *client* feature `sqlx` does not
  implement, so **do not put `DELIMITER` lines in a migration file.**

**The plant, and it is per rule rather than per unit.** `RFC 028` `§2` proved
the *mechanism*; **it did not prove the eleven rules.** For each of the four
validation rules, assert against a real MariaDB that it **rejects what it must
reject, with the right code**, and for each of the seven `updated_at` rules
that the column actually advances. **Red before green, per rule.**

**The reason is recorded in the RFC and you should read it as a warning about
this exact task**: the architect's first probe created its trigger through a
client without `DELIMITER`, the body was truncated at the first inner `;`, the
`CREATE` **failed**, a `head -5` hid the error, and the next `INSERT`
**succeeded silently against a trigger that was not there.** A migration that
half-applies looks exactly like a migration that worked. **Assert the
rejection, never the absence of an error.**

## §5 — the SQL differences and their forms

Measured across 6,332 non-comment production lines (`RFC 028` `§1.2`):

- **The 6 upserts → `ON DUPLICATE KEY UPDATE`.** Safe here, and the RFC says
  why rather than assuming: **all four tables' conflict targets are their
  `PRIMARY KEY`** — `user_view_states (user_id, view_key)`,
  `notification_preferences (user_id, kind)`, `sprint_records (sprint_id)`,
  `sprint_issues (issue_id)` — **and none of the six carries a `WHERE` on its
  `DO UPDATE`.** Both facts are what make the forms equivalent, because
  `ON DUPLICATE KEY UPDATE` fires on *any* unique key and takes no `WHERE`.
  The **12** `excluded.` references become MariaDB's own form.
- **`INSERT OR IGNORE` → `INSERT IGNORE`** — one site, `sprints.rs:531`.
- **The 17 date-function lines (24 occurrences)** gain MariaDB fragments
  beside the existing two. **Largest family, easiest place to be quietly
  wrong**: each fragment's correctness is a test against a real server, not a
  reading of documentation.
- **`FOR UPDATE` carries over.** `BEGIN IMMEDIATE` is already behind the seam.
- **The advisory-lock wrapper is `§5.2`'s unverified condition.** `GET_LOCK`
  against `pg_advisory_lock` was **not** compared — session scope,
  re-entrancy, and release-on-disconnect all differ between engines and this
  gates `user_capacities`' locking. **Measure it before implementing it, and
  report what you measured.**

## §6 — the one `RETURNING` site

`users.rs:131`, in `change_password`:

```sql
UPDATE users
SET password_hash = ?2, session_generation = session_generation + 1
WHERE id = ?1
RETURNING session_generation
```

**Restructure it so that no backend depends on `RETURNING`** — rather than
giving it a third dialect fragment. One site does not earn a per-backend
branch, and removing the dependency is the smaller design (`RFC 028` `§4`).

**The property you must preserve is the reason the `RETURNING` is there.**
`PWD-002` `§4.3` replaced an implementation that computed
`session_generation + 1` from a row read *before* the write — correct only if
nothing else wrote in between, and `advance_session_generation` (the logout
path) is a writer that **actually races in production**. The function must
return **exactly the value this statement wrote**, and `RowNotFound` must keep
mapping to `StorageError::NotFound`.

**So the replacement is an update and a read inside one transaction**, using
the existing transaction seam (`begin_guarded`, and `for_update` where the
read needs it) rather than a bare second query. **`session_generation_write_race.rs`
is the test that proves this property** — it forces the interleaving rather
than timing it — and **it must stay green on every backend.** If your
restructure can pass that test only on one backend, the restructure is wrong.

## §7 — the stale figure in `dialect.rs`'s own doc

That module records **131** production
`sqlx::query`/`query_as`/`query_scalar` call sites (measured 2026-10-17) as
*"the figure that matters for what a dialect module would need to abstract"*.
Re-derived by its own stated method — `src/`, excluding `tests.rs` and
`src/**/tests/` — it is **175** (80 `query`, 63 `query_as`, 32
`query_scalar`), and **224** including the crate's own tests. **Correct it,
and record the method beside the figure** so the next re-derivation is
comparable. Quote the command you used.

## §8 — CI: a plant's home, not the conformance leg

**In scope**: a **minimal** job against a real `mariadb:11` service that
applies the migration set and runs the eleven trigger-rule assertions. Without
it, eleven rules are proven once on one machine and never again — and this
project's standing position is that a guard nobody runs is not a guard.

**Explicitly NOT in scope**: the **conformance leg** — the 35 integration
targets against MariaDB, the way `test-postgres-connection` runs them against
`postgres:17` — plus the install path and the documentation. `RFC 028` `§7`
recommends those as a **separate release**, because PostgreSQL's own P3 and P4
were `0.54.0` and `0.55.0`. **Do not add a 35-target MariaDB matrix in this
round**, and do not document MariaDB as available to users.

## §8b — Three things `DIA-005` settled, added 2026-12-04

`DIA-005` has landed. Placeholders in every production query now read strictly
left to right as bare `?` marks, so `dialect::sql`'s `mariadb` branch is the
mechanical digit-strip this handoff always expected — and it is now correct
rather than merely quiet. Three consequences are decided here so this unit
does not rediscover them.

**1. `project_health.rs::wip_violators` gets per-backend query text.** It is
`DIA-005`'s one named exception and keeps `?1`/`?2`, because splitting its
reused `?2` makes PostgreSQL reject the query with `42803` — two
`COALESCE(…, $2)` / `COALESCE(…, $3)` occurrences are different expressions,
so the `HAVING` one stops being covered by what the `SELECT`-list alias
groups. Verified against a real `postgres:17`. Under a digit-strip it would
present three marks against two binds and fail loudly with `1210`.

**Write a MariaDB variant of that query's text**, the way this same file
already holds `RECENT_ACTIVITY_QUERY` as a `#[cfg(feature = "sqlite")]`
const. MariaDB does not enforce `ONLY_FULL_GROUP_BY` by default, and two
textually identical `COALESCE(…, ?)` occurrences are the same expression
there regardless, so binding the value twice is the MariaDB shape. **This is
not a restructuring** — no shipped backend's query changes, and what the
query asks the database is untouched. Add the site to `placeholder_order.rs`'s
reasoning if its exception list needs narrowing once a MariaDB branch exists.

**2. Never mix a bare `?` and an explicit `?N` in one query text.**
`DIA-005` surfaced this while documenting its exception: `dialect::sql`
numbers a bare mark "next sequential," while SQLite itself numbers it
"highest explicit number already seen, plus one." The two disagree. Nothing
in the tree mixes the forms today, and this unit writes the only new query
text in the series — **so do not create the first case.** If a MariaDB
variant seems to need one, that is a finding to report, not a step.

**3. `peisear-notify`'s `postgres` feature is not exercised by CI, and a
`mariadb` feature would be the second one.** `test.yml`'s postgres leg runs
`peisear-storage --lib` and about 35 `peisear-web` targets; `peisear-notify`
runs only at default features. Three of its tests fail under
`--features postgres` today and nothing notices, which is a standing hole and
not this unit's to fix. **But say in the report whether this unit's own
`mariadb` wiring for `peisear-notify` is run by anything**, and if it is not,
say so plainly rather than letting a third unexercised feature arrive
unremarked.

## §9 — acceptance

1. `--no-default-features --features mariadb` builds, and all three
   `compile_error!` combinations behave (two features, three features, none).
2. The migration set applies to an empty `mariadb:11` from scratch, and
   `migration_drift`'s three-way check is green with its allow-lists stated.
3. **Each of the 11 rules has a quoted red run and a green run.** Per rule,
   not per unit.
3b. **`RFC 028` `§5` item 6's guard — that none of the four upsert tables
   gains a second unique key — is in scope and is this unit's.** The unit
   asked whether it was, since `§9` did not restate it: it is, because the
   owner accepted `RFC 028` with `§5`'s six conditions as the things this
   unit's first job is to establish. Building it inside criterion 2's
   three-way `migration_drift` check is the right home. Plant it red, like
   every other rule here.
4. `session_generation_write_race.rs` green on **every** backend after the
   `RETURNING` restructure.
5. `DEC-007`'s full block green — **46 commands, 0 non-zero exits, and the
   totals quoted from the runner**, not from arithmetic. Report the test-count
   delta the same way.
6. `cargo clippy --workspace --all-targets --no-default-features --features mariadb -- -D warnings` clean, alongside the existing two.
7. The `§5.2` advisory-lock measurement reported, whatever it showed.
8. The per-column `VARCHAR` lengths justified in the migrations' comments.
9. **No `requirements.md` edit.** A third backend's register entries are the
   architect's at the cut, per `DEC-028`. If you believe a `§10.x` entry is
   needed, escalate.

## §10 — what this unit is not

- **Not MySQL.** `RFC 028` `§3` excludes it on measured grounds and **nothing
  was run against it.** No `mysql` feature, no `mysql://` branch, no
  documentation implying it works.
- **Not runtime backend selection.** It reverses `RFC 026` `§6` and is its own
  future RFC. The feature stays compile-time.
- **Not a published artefact.** No archive, no container tag.
- **Not `peisear migrate`.** The converter is named in `RFC 028` `§6` and
  deliberately not proposed.
- **Not the interface's redesign.** `§1`.
