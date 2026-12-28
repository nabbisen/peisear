# `OWN-001` — the two dialect modules own their databases

**Series**: [`089`](README.md) — read its opening block before this file.
**Governs**: [`RFC 048 §5.2`](../../accepted/048-a-test-owns-its-database.md),
accepted 2026-12-27.
**Depends on `CLN-001`**, accepted 2026-12-28 — and that dependency creates
one hazard that did not exist before it. See *The `_` that now destroys a
database*.

## Why this exists

`RFC 045 §3` rejected a database per test for these two modules in favour of
fresh identifiers on a shared one. `ISO-001` measured both designs and the
rejection did not survive: isolation closes **all three** races this series
raised, costs **+3s (PostgreSQL) and +12s (MariaDB)** per `--lib` step on CI's
own runner, and is **24 lines smaller**, because it deletes the guard
`RFC 045` itself added. `RFC 048` adopted it. This unit is that adoption.

Cite `ISO-001`'s figures; do not re-derive them. The one figure that is **not**
transferable is the leak count — 32 per run, 64 after two — which was taken on
`measure/iso-001` with isolation already in place, and which `CLN-001` has
since made zero for orderly runs.

## What changes

Two files, and only these two:

- `crates/peisear-storage/src/dialect/postgres_tests.rs`
- `crates/peisear-storage/src/dialect/mariadb_tests.rs`

In each:

1. **`migrated_pool()` returns `(Pool, TestDatabase)`** from
   `pool::connect_isolated_test_database()`. The shape already exists in this
   crate — copy it rather than inventing one:
   `issue_comments.rs:165-169` is the pattern, three lines, and
   `session_generation_write_race.rs`, `notifications/tests.rs`,
   `optimistic_lock_guards.rs` and `dialect.rs` all follow it.
   Today it is `postgres_tests.rs:30` / `mariadb_tests.rs:29`, returning a
   bare `Pool` off the shared server.
2. **`MIG-001`'s once-guard is deleted** —
   `static MIGRATED: tokio::sync::OnceCell<()>` at `postgres_tests.rs:31` and
   `mariadb_tests.rs:30`. It was correct for the design it served and that
   design is gone: a test that owns its database migrates only its own, so
   the rule it enforced is satisfied by construction. **A unit deleted by a
   later design was not wasted** — `MIG-001` is what made the third race
   visible.
3. **Every call site inside these two modules** takes the tuple. That is a
   call-site change *within the two files being changed*, which is what
   `RFC 048 §5.2` means by *"following the existing callers"* — it is not the
   harness-wide change that `CLN-001`'s own stop condition was about.

**`seed_one_issue` keeps its hand-written rows** (`postgres_tests.rs:124`,
`mariadb_tests.rs:125`). `'u'` and `'p'` are safe once no two tests share a
database, and **`SED-001` step 2 is cancelled, not deferred** — do not give
those rows fresh identifiers.

## The `_` that now destroys a database

**This is new as of 2026-12-28 and it is the one way to get this unit
silently, confusingly wrong.** `let (pool, _) = migrated_pool().await` does
**not** bind the handle — `_` drops it immediately — and since `CLN-001`
landed, `TestDatabase::drop` now *really drops the database*, synchronously,
before the test body runs. Until yesterday that same mistake was harmless,
because the cleanup was queued onto a runtime that was already gone.

So: **`let (pool, _db) = migrated_pool().await`**, and `_db` must stay in
scope for the whole test. `peisear-web`'s harness names its field
`_test_database` for exactly this reason. If a test starts failing with
"database does not exist" or an authentication error against a name that was
just created, this is why — not the migration, not the server.

## The rule's reader lands in this unit

`RFC 048 §2`'s rule — *a test owns its database* — **has no reader today**:
`test.yml` runs each backend `--lib` line once, at `:1284` (`postgres`) and
`:1780` (`mariadb`). This unit adds the reader, so that the commit which makes
the rule true is the commit that starts checking it. `RFC 041`'s accepted rule
is why: *a claim about this repository is read by a check, or it is removed.*

- **Both backend `--lib` lines run twice in the same job.** That is the whole
  change to `.github/`, and the only one this unit may make. It costs nothing
  new to build — it re-runs two steps that already exist — and it works with
  `--test-threads=1` still in place, because the pin sets thread count while
  the reader turns on the server not being reset between the two runs.
- **Prove the reader reads.** Green on the real tree is half of it. The other
  half: plant a test that reads a row it did not create, show the **second**
  run fails **by name**, and remove the plant. A reader that has never been
  seen to fail is an assumption. Plant by file copy — never
  `git stash`/`checkout` on the shared tree.

## Proof required

- **Both modules green unpinned, twice consecutively, against a server that is
  not recreated**, on both backends, with the **`1062` / `1213` / `23505`
  census from each log** — the three races this series raised, each counted,
  including the zeroes.
- **The planted-test demonstration above**, both backends.
- **Zero leaked `peisear_it_*` databases** after those runs, counted on the
  server before and after — `CLN-001`'s guarantee, re-checked now that this
  unit puts many more tests through it.
- `fmt`, and **clippy for all three feature sets** — default, `postgres`,
  `mariadb` — each exit 0. The default line alone cannot lint these files:
  `dialect.rs` compiles both modules out.
- The per-target block for anything touched, per `DEC-007` — per crate and per
  target, **never `cargo test --workspace`**.
- **Where every number was taken**, per run, with the dev machine's core
  count, splitting cost onto CI's runner and correctness onto the dev machine
  as `ISO-001` did.

## Bounds

- **Not in this unit**: anything in `.github/` **beyond the repeated run**; any
  change to `connect_isolated_test_database` itself; any row identifier; any
  product path or `pool::connect`'s defaults. `0.86.0` stays the third
  consecutive release with nothing user-visible.
- **Do not fix `pool::tests::migrate_reaches_version_26_from_a_fresh_database`**
  (`pool/tests.rs:490`). `RFC 048 §7` records it as a named holdout that
  conforms to neither form of the rule, with its three-line fix deliberately
  **not** taken in this release. Leave it, and do not re-raise it.
- **Carry this standing bound into your report**: after this unit, **no
  MariaDB test shares a database**, and none may be added. `RFC 048 §2.1` is
  the reason — MariaDB's `GET_LOCK` is inert, so a MariaDB test that shared a
  database and migrated it would deadlock, where PostgreSQL's real
  `pg_advisory_lock` is what makes `con005`'s eight unguarded migrators safe.
- **One residual from `CLN-001`, for your report rather than your diff**: the
  MariaDB `Drop` body wraps its `information_schema.processlist` query in
  `if let Ok(ids)` and each `KILL` in `let _ =`, so **both failure modes are
  swallowed** and the next statement is the `DROP DATABASE` whose hang was
  that unit's third defect. If anything in this unit's runs ever hangs on a
  drop, that is the first place to look — and say so even if it does not.
- No force-push, no tag, no publish, ever.

## What happens after

Report in a package directory under `.git-exclude/review-request/` with
`README.md` as its entry point, and name that path in your reply — nothing is
relayed until it is named. `PIN-002` follows: the flag leaves both files, and
the documented block gets timed unpinned against the pinned figure. **It will
also absorb `CLN-001`'s own cost**, which the architect measured at roughly
+79 s on the MariaDB job from a single pair of CI runs and therefore recorded
as an indication rather than a measurement.
