# MDB-003 — the harness that cannot reach the third backend

**Governing RFCs**: [`RFC 028`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md)
`§7`, which recommends *"the conformance leg"* as this release, and
[`RFC 021`](../../accepted/021-what-supported-means.md) `§3` condition 3.
**Series**: [075](README.md). **Blocks**: `MDB-002`.
**Added 2026-12-06**, after `SUP-006` ran the leg for real and hit a wall.

## §1 — why this unit exists, and whose fault that is

`SUP-006` was scoped to `.github/workflows/test.yml` and nothing else. It did
exactly that, correctly, and the MariaDB job now attempts `peisear-web`'s whole
derived population. **34 of 35 targets fail to compile**:
`error[E0599]: no associated function or constant named 'spawn' found for struct 'TestApp'`.

`crates/peisear-web/tests/common/server.rs` has a `sqlite` body and a
`postgres` body for `TestApp::spawn`. It has no `mariadb` one — **0**
occurrences of `feature = "mariadb"` in the file. The single target that
passes, `undo_toast_attachment_scan`, is the only one that never calls
`TestApp::spawn`, which isolates the cause rather than leaving it a
correlation.

**The scoping error was the architect's.** `SUP-006 §1` treated wiring CI as
the conformance leg. A leg that cannot compile is not a leg. The dev team
reported the wall instead of reversing a prior unit's deliberate scoping, which
was the right call; this unit is the correction.

## §2 — what to do

1. **Give `TestApp::spawn` a `mariadb` body.** `peisear-storage`'s `pool.rs`
   already has `TestDatabase` / `connect_isolated_test_database` under a
   `mariadb` cfg. **Reuse it.** Do not write a second isolation mechanism.
2. **Correct the doc comment that this falsifies.** That helper's own comment
   reads *"Not the scaffolding `peisear-web`'s own 35-target integration suite
   uses — that suite is explicitly out of this unit's scope."* True when
   `MDB-001` wrote it; false the moment this unit lands. Rewrite it to say what
   is now true, and name the unit that changed it.
3. **Run the full derived population against a real `mariadb:11`** — the one
   version this project has measured anything against — and report per-target
   outcomes.

## §3 — expect new red, and report it as findings

This is the first time `peisear-web`'s integration suites have ever run against
MariaDB. **The release was scoped expecting real dialect defects**, and `RFC
028 §5` lists six things its own first act had to verify one layer down. A
defect you find here is a finding to report, with its measurement; it is not a
licence to widen this unit, and it is not a reason to weaken a claim.

If a defect cannot be fixed inside this unit, it becomes its own reported
finding and the series decides — `MDB-002` ships nothing rather than a
weakened claim, per the series README.

## §4 — acceptance

- All **35** derived targets **compile** under `--no-default-features --features mariadb`.
- The full population runs against a real `mariadb:11`, with per-target
  outcomes reported. **Report the real number that pass, whatever it is** — a
  green claim is not the acceptance condition here; an honest, measured one is.
- The MariaDB CI job is green, or its remaining failures are named findings
  with measurements. **`main` is red until this unit lands**, deliberately, so
  CI's own state is the proof.
- **Planted red, by file copy**: with the `mariadb` body in place, one target
  made to fail still names itself and still lets the next target run.
- The falsified doc comment in `pool.rs` is corrected.

## §5 — what this unit does not do

- **No operations page**, and **no claim that MariaDB is supported** — that is
  `MDB-002`'s, after this is green.
- **No check in `crates/`** and **no `peisear-notify` work**: both declined by
  `RFC 030`'s acceptance.
- **Do not fix `TestDatabase`'s `Drop`.** Its fire-and-forget drop leaking
  scratch databases is a known carried item on the unscheduled list, and a
  MariaDB path will meet it. Name it if you see it; leave it.
