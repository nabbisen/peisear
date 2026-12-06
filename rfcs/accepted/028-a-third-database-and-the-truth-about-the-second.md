# RFC 028: A third database, and the truth about the second

**Status**: **accepted 2026-12-03** by the owner, without amendment — proposed
the same day. **The acceptance confirms `§3`**: MariaDB only, stated as
`mariadb:11`, with MySQL excluded on the measured grounds there, which is a
narrowing of the original direction's words *"PostgreSQL or MariaDB"* and was
put on the record in `§8` before acceptance rather than assumed.
**Author**: the architect.
**Owner's direction, 2026-12-03, in two parts.** First: *"peisear supports
only sqlite as database? We had better support RDBMS such as PostgreSQL or
MariaDB. We had better build service which enables several users can access to
simultaneously."* Then, after the architect's first answer led with cost:
*"Of course, we are taking into account the current situation, but it is not
the main factor in planning and conception. Our purpose and passion for how we
want to deliver our services should come first. One architectural idea might
be to build a module that abstracts operations on real storage and define an
interface to it for each database system."*
**Release**: `0.75.0` — row authorized 2026-12-03, **re-scoped and
re-authorized the same day** after the architect withdrew his own scoping.
**This document is release-cycle entry criterion 1 for `0.75.0`.**

---

## Summary

**Two of the three premises behind the direction are already true in the
product, and the front door denies one of them.** PostgreSQL has been a
supported configuration since `0.59.0`; `README.md` has said in bold that it is
*"not yet a supported configuration"* for **15 minor versions** since. peisear
already serves several users at once. **MariaDB is genuinely absent.**

**And the architectural idea is already this project's design.** The module
that abstracts storage operations with an interface per database system exists:
`crates/peisear-storage/src/dialect.rs`, whose per-backend surface is **6
items**. So this RFC does **not** propose building it. It proposes **a third
implementation of it**, and correcting the document that sent the owner looking
for one.

**Everything this RFC rests on was verified against a real MariaDB 11.8.10 and
the real `sqlx` 0.8 MySQL driver before it was written** (`§2`), because the
alternative was an RFC resting on the architect's belief about an engine he had
not run — and the two figures that produced the previous scoping were exactly
that kind of belief (`§1.1`).

## §1 — the measurements this comes from

### §1.1 Two figures of the architect's, withdrawn

**The previous scoping of this release claimed 14 `RETURNING` clauses that a
SQL-text rewriter could not carry to MySQL, and called it the decisive
finding. There is 1.** The 14 came from grepping the string `RETURNING` across
`peisear-storage/src` **including doc comments** — several of which exist
precisely to record where `RETURNING` was rejected or did not work. Re-measured
excluding comment lines, across **6,332** non-comment production lines:
`users.rs:131`, `RETURNING session_generation`, the `PWD-002` `§4.3` fix, is
the only one.

**The same scoping called the seam *"a SQL-text rewriter, not an operation
interface"*, on the measurement that `dialect.rs` exposes one public
function.** True, and substantively misleading: the module's real per-backend
surface is its crate-internal one, which was not counted. **Counted: 6 items,
each declared once per backend** — the `Database` and `Pool` types,
`for_update`, `sql`, `stale_guard`, `translate_trigger_error` — beside shared
items (`Connection`, `Tx`, the trigger error-code tables, the validation
message keys). **And date and time, the largest family of differences, is not
text-rewritten at all**: `dialect.rs:82-83` records SQLite's
`julianday`/`datetime(…)` meeting PostgreSQL's `EXTRACT(EPOCH FROM …)`, and
`:381` builds the SQLite form with `format!` inside its own branch — **a
per-backend fragment builder, which is what an interface per database system
looks like.**

**`dialect.rs`'s own size estimate is stale and this RFC corrects it in the
module.** Its doc records **131** production `sqlx::query`/`query_as`/
`query_scalar` call sites (2026-10-17) as *"the figure that matters for what a
dialect module would need to abstract"*. Re-derived by that same stated method
— `src/`, excluding `tests.rs` and `src/**/tests/` — it is **175** (80 / 63 /
32), and **224** including the crate's own tests: **44 more, +34%**.

### §1.2 The dialect-sensitive surface, in full

Measured across the same 6,332 non-comment production lines, so a third
engine's work is bounded by evidence rather than by impression:

| Construct | Sites | Note |
|---|---|---|
| `RETURNING` | **1** | `users.rs:131`. MySQL 8 lacks it entirely; MariaDB has `INSERT`/`DELETE` but not `UPDATE` |
| `ON CONFLICT … DO UPDATE` | **6** | with **12** `excluded.` references |
| `INSERT OR IGNORE` | **1** | `sprints.rs:531` |
| SQLite date functions | **17 lines, 24 occurrences** | `julianday(` and `datetime(`; already per-backend fragments |
| `FOR UPDATE` | **6** | two of them the seam's own; MariaDB supports it |
| `BEGIN IMMEDIATE` | **1** | already inside the seam (`CON-005`) |
| advisory-lock wrapper | **1** | already inside the seam |
| `\|\|` concat, `GROUP_CONCAT`, `RANDOM()`, `IFNULL`, `PRAGMA`, `AUTOINCREMENT` | **0 each** | each would have been its own argument |

### §1.3 The schema, and the trigger rules

**16** distinct tables in each backend's set (SQLite 23 files, PostgreSQL 24).
**11** logical trigger rules — *"the real work"* in `RFC 018` `§5`'s own words
— as **22** `CREATE TRIGGER` statements on SQLite and **11** on PostgreSQL.
Seven are `*_updated_at` maintenance; four are validation
(`prevent_sub_issue_nesting_insert`/`_update`,
`issues_planned_range_check_insert`/`_update`) carrying **five** custom codes
`PE001`–`PE005`, which PostgreSQL raises **out of band** via
`RAISE EXCEPTION … USING ERRCODE` and SQLite smuggles **in band** as a
bracketed message prefix (`DIA-001`).

### §1.4 The front-door defect

`README.md:149` reads *"**not yet a supported configuration**, and not
reachable from any published archive, container image, or
`cargo install peisear`"*. Written at `0.56.0` (`4f65dea`, 2026-10-22).
`NFR-CMP-007` was added at `0.59.0` and reads `Implemented`, which is the
release `RFC 021` defines the word *supported* in, under this owner's recorded
direction *"make PostgreSQL real"*. **15 minor versions have shipped since**
(counted: 16 recorded minor numbers, 59 through 74, no gaps).
`docs/operations/scaling.md:106` states the opposite in the same repository.
**The second clause is still true** — `release.yml:138` and
`infra/docker/Dockerfile:21` both build at default features — **and a reader
cannot separate the true half from the false one.** Re-verified:
`test-postgres-connection` runs **35** `--test` selectors, 35 distinct, against
a real `postgres:17` service, matching the **35** `peisear-web` integration
targets `cargo metadata` reports.

### §1.5 The several-users premise

Already met, and no unit here addresses it: `Admin`/`Member`/`Viewer` roles,
sessions, WAL journal mode with a 5-second `busy_timeout`,
`optimistic_lock_guards.rs` and `session_generation_write_race.rs` as tested
modules, and `scaling.md:29` stating honestly that reads run concurrently while
writes serialise.

## §2 — what was verified against a real MariaDB, and how

**Method**: `podman run docker.io/library/mariadb:11` →
**11.8.10-MariaDB-ubu2404**; statements through the `mariadb` client; the Rust
half through a throwaway crate on **`sqlx` 0.8 with `features = ["mysql"]`**,
the same major version the workspace pins. **The method is written out here
rather than kept as a path**, so anyone can re-run it: start
`mariadb:11` with a root password and a database, create the probe table,
declare each trigger through a client that honours `DELIMITER`, trip it, and
read `code()`/`message()` from `sqlx::Error::Database` in a throwaway crate
with `features = ["runtime-tokio-rustls", "mysql"]`. **Nothing below is
reasoning about documentation; each line is an observed result.**

1. **`SIGNAL SQLSTATE 'PE001'` is accepted at `CREATE TRIGGER` time** — a
   custom five-character SQLSTATE needs no `45000`/`MYSQL_ERRNO` dance.
2. **It reaches the client out of band**:
   `ERROR 1644 (PE001) at line 1: sub-issue cannot have a sub-issue (1-level only)`.
3. **`sqlx` surfaces it**: `db.code()` → `Some("PE001")`, `db.message()` → the
   text, `db.is_unique_violation()` → `false`. **So `PE001`–`PE005` can be
   reused verbatim and MariaDB behaves like PostgreSQL here, not like
   SQLite** — `DIA-001`'s bracket is not needed for a third backend.
4. **`BEFORE UPDATE OF <column>` is supported and honoured.** **This conclusion is wrong — see the correction below.** Verified with a
   control rather than assumed: a trigger declared
   `BEFORE UPDATE OF parent_issue_id` **did not fire** when `project_id` was
   updated (and `ROW_COUNT()` confirmed **1** row really changed), and **did**
   fire when `parent_issue_id` was updated. So
   `prevent_sub_issue_nesting_update`'s column restriction ports as written.

   > **Correction, 2026-12-06, after acceptance — `MDB-004` found this
   > false in production.** Both observations above are single-column
   > `UPDATE`s, and **both are exactly what a broken implementation
   > produces**. Measured against `mariadb:11.8.10` on a schema built by
   > this project's own migrator: **MariaDB honours
   > `BEFORE UPDATE OF <col_list>` only when one of the named columns is
   > the *first assignment* in the `SET` list.** `SET project_id = ?`
   > does not fire because its first assignment is not in the list;
   > `SET parent_issue_id = ?` fires because its first assignment is.
   > `SET title = ?, parent_issue_id = ?` **does not fire** — and
   > `issues::update_guarded`'s eight-column `SET`, with the two planned
   > columns last, does not fire either, so `0022`'s
   > `issues_planned_range_check_update` has never run in production on
   > this backend. The control this section is proud of needed a third
   > case: a multi-column `UPDATE` with the guarded column not first,
   > which is the only shape production writes. **A control that cannot
   > fail is not a control**, and the architect accepted this one.
   > `MDB-006` recreates both triggers without the clause.
5. **`BEFORE INSERT OR UPDATE` in one trigger is a syntax error** (`ERROR
   1064`) — one trigger per event, which is already the shape of both existing
   sets.
6. **A multi-statement trigger body applies through `sqlx` with no `DELIMITER`
   directives**: `sqlx::raw_sql` created a `BEGIN … IF … SIGNAL … END` body and
   the trigger then fired correctly with `code() == Some("PE005")`. This
   mattered because `DELIMITER` is a *client* feature `sqlx` does not
   implement.
7. **`TEXT` cannot be a key column, and the workaround does not compose.**
   `CREATE TABLE t (id TEXT PRIMARY KEY)` → `ERROR 1170: BLOB/TEXT column 'id'
   used in key specification without a key length`. A prefix key
   `PRIMARY KEY (id(64))` **is** accepted — and a foreign key referencing it
   fails with `ERROR 1005 … errno: 150 "Foreign key constraint is incorrectly
   formed"`. **This is the largest single difference in the schema leg**: the
   SQLite and PostgreSQL sets both carry **12 `TEXT PRIMARY KEY`** columns and
   **30** `REFERENCES` lines, and PostgreSQL's port never faced this because
   PostgreSQL indexes `TEXT` directly.

**One probe failure is recorded here on purpose.** The first attempt created
its trigger through the client without `DELIMITER`, so the body was truncated
at the first inner `;`; the `CREATE` failed, the architect's `head -5` hid the
error, and the subsequent `INSERT` **succeeded silently** — a trigger that was
absent rather than inert. It was caught only because a later duplicate-key
error revealed the row had been written. **A schema leg dies exactly this way**,
and `§5`'s first acceptance condition exists because of it.

## §3 — the decision: MariaDB, and not MySQL

**Proposed: MariaDB only, stated as a version range the way `postgres:17` is —
`mariadb:11`, verified at 11.8.10.**

**MySQL is excluded, on two of the measurements above rather than on taste.**
`BEFORE UPDATE OF <column>` (`§2.4`) is a MariaDB extension; MySQL 8 has no
such clause, so `prevent_sub_issue_nesting_update` would have to be emulated
with an `IF NEW.col <=> OLD.col` guard in a trigger that fires on every update
of `issues` — a behaviour difference in a validation rule, which is the worst
place to carry one. MySQL 8 also lacks `RETURNING` entirely. **And nothing was
verified against MySQL**: claiming support for an engine this project has not
run would repeat `§1.1`'s error with a larger blast radius.

> **Correction, 2026-12-06.** The first of these two reasons is
> inverted. The `IF NEW.col <=> OLD.col` guard this paragraph rejects as
> *"a behaviour difference in a validation rule, which is the worst place
> to carry one"* is the **correct, order-independent** implementation;
> the `OF` clause preferred over it is the one that silently fails
> (`§2.4`'s correction). MySQL's exclusion stands on the other two legs —
> no `RETURNING`, and nothing verified against it — but not on this one.

**What would earn MySQL**: someone who needs peisear and cannot run MariaDB,
plus its own conformance leg. It is a separate RFC, not a footnote to this one.

## §4 — the forms each difference takes

- **The one `RETURNING` site** (`users.rs:131`) is **restructured so that no
  backend depends on it** — the update and the read of `session_generation` in
  one transaction — rather than given a third dialect fragment. One site is
  not worth a per-backend branch, and removing the dependency is the smaller
  design.
- **The six upserts become `ON DUPLICATE KEY UPDATE`.** This is safe here and
  the RFC states why rather than assuming it: **every one of the four tables'
  conflict targets is that table's `PRIMARY KEY`** — `user_view_states
  (user_id, view_key)`, `notification_preferences (user_id, kind)`,
  `sprint_records (sprint_id)`, `sprint_issues (issue_id)` — **and none of the
  six carries a `WHERE` on its `DO UPDATE`** (checked at all six sites). Both
  facts are what make the forms equivalent, because `ON DUPLICATE KEY UPDATE`
  fires on *any* unique key and accepts no `WHERE`. **This creates a standing
  constraint**: adding a second unique key to one of those four tables would
  silently change the upsert's meaning on MariaDB only. `§5` makes that a
  guard rather than a note.
- **`INSERT OR IGNORE` becomes `INSERT IGNORE`** — one site.
- **The 17 date-function lines gain MariaDB fragments** beside the existing
  SQLite and PostgreSQL ones. This is the largest family and the easiest place
  to be quietly wrong, so each fragment's acceptance is a conformance test
  rather than a reading.
- **`FOR UPDATE` carries over** (`§1.2`); `BEGIN IMMEDIATE` and the
  advisory-lock wrapper are already behind the seam and need a third
  implementation there.
- **The schema's 12 key columns and 30 FK references become `VARCHAR(n)` with
  per-column lengths.** Not one global length: ids are
  `Uuid::new_v4().to_string()` — 36 characters — but `view_key` and `kind` are
  bounded vocabulary strings, and a length chosen per column is the honest
  form. **This is a structural divergence between the sets, not a syntax
  translation**, and it is the maintenance cost this RFC asks the owner to
  accept with open eyes.

## §5 — what is NOT verified, and is the unit's first act

Stated here so it is a condition rather than a discovery:

1. **That each of the 11 trigger rules, written out in full, behaves
   identically on MariaDB** — `§2` proved the *mechanism* (`SIGNAL`, the codes,
   the column restriction, multi-statement bodies through `sqlx`), not the
   eleven rules. **Each rule is planted red against a real MariaDB before its
   implementation is trusted**, which is this project's standing rule and the
   direct lesson of `§2`'s own recorded probe failure.
2. **`GET_LOCK` against `pg_advisory_lock`** — the advisory-lock wrapper's
   semantics (session scope, re-entrancy, release on disconnect) were **not**
   compared. This gates `user_capacities`' own locking.
3. **That `sqlx`'s migrator applies a whole migration file** containing a
   trigger body. `§2.6` used `sqlx::raw_sql` directly; the migrator's own path
   was not exercised.
4. **The 17 date fragments' MariaDB forms and their semantics.**
5. **The `VARCHAR` lengths**, per column, and that InnoDB's FK requirements are
   met once the 12 keys and 30 references are converted.
6. **A guard for `§4`'s standing constraint** — that none of the four upsert
   tables gains a second unique key.

## §6 — alternatives considered and refused

- **Build an operation-level storage interface first** — this was the previous
  scoping, and it is refused because the interface exists (`§1.1`) and the
  measurement that justified replacing it was wrong. It also carried a named
  risk: an operation interface drifting into a home-made ORM, costing more than
  the 41 `cfg` sites it would replace.
- **Runtime backend selection (`sqlx::Any`)** — refused *here*, not in
  general. It reverses `RFC 026` `§6` and deserves its own decision, and it
  remains the one change that would make **every published artefact serve every
  backend**, which is a larger prize than any second artefact. Naming it is
  part of this RFC; proposing it is not.
- **A published PostgreSQL or MariaDB archive or container tag** — not here.
  `image.yml` has no `services:` block, so a second published image would owe a
  service, a container run and a second complete `NFR-REL-011` walk forever.
  If runtime selection is ever accepted, this question dissolves instead of
  being answered.
- **`peisear migrate`** — not here. `scaling.md:145-148` still states its
  absence in the project's own words, and it is a data-moving tool, which is
  the *serious risk* axis and earns its own RFC.
- **MySQL alongside MariaDB** — `§3`.
- **Do nothing but fix the README** — refused. It would leave the owner's
  direction unanswered while the measurement says the seam fits a third engine.

## §7 — what this RFC does not claim

- **Not that MariaDB support is small.** `§2.7` alone changes 12 key columns
  and 30 references, and PostgreSQL's own port took `RFC 018`'s P3 and P4 as
  **two** releases (`0.54.0`, `0.55.0`). This RFC proposes the schema and
  implementation leg for `0.75.0` and recommends the conformance leg, the
  install path and the documentation as a separate release.
- **Not that MySQL works.** Nothing was run against it (`§3`).
- **Not that the 11 rules port**, only that the mechanism they need exists
  (`§5.1`).
- **Not that the front-door repair depends on any of this** — unit 1 ships
  whatever the owner decides about a third engine.
- **Not that several-users work is needed** (`§1.5`).

## §8 — the decision asked for

**Accept or amend.** On acceptance this becomes `0.75.0`'s governing RFC and
the series opens at `rfcs/handoffs/073-…/` with three units: the front-door
truth, the guard whose plant is the current `README.md`, and MariaDB's schema
and implementation leg under `§5`'s six conditions.

**The one answer the architect would most like on the record**: whether
`mariadb:11` is the range the owner wants stated, given that `§3` excludes
MySQL on measured grounds and that excluding it is a narrowing of the words
*"PostgreSQL or MariaDB"* in the original direction.
