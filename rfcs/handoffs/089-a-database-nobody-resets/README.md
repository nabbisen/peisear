# Series 089 — A database nobody resets

**Series `089` is closed, 2026-12-29. Do not start anything here.** All
**six** units are closed, and two of them deliberately never landed:
`MIG-001` (`729674b`), `SED-001` (step 1 accepted, **step 2 cancelled** on
its own measurement), `ISO-001` (accepted; **branch only, nothing merged, by
design**), `CLN-001` (`e72030d`, `9d2c74a`), `OWN-001` (`5b039df`) and
`PIN-002` (`7cec5ef`). **`--test-threads=1` is gone from all
47 command lines in `test.yml` and both in `CONTRIBUTING.md`**, the two
modules own their databases, `TestDatabase::drop` really drops, and
`RFC 048 §2`'s rule has a reader that was shown to fail by name on a planted
test. **Wait for the next series' own README.** `0.86.0` is ready for the
owner's cut, which is exit criterion 7 and his alone; nothing in this series
authorizes a tag, a publish or a release.
[`RFC 048`](../../accepted/048-a-test-owns-its-database.md) was **accepted
2026-12-27** and governs this series from here; `RFC 045` is **Superseded by
RFC 048** and now sits in
[`archive/`](../../archive/045-a-database-nobody-resets.md). The order is
**cleanup first, isolation second, unpin third** — `CLN-001`, `OWN-001`,
`PIN-002` — and it is forced by the measurement, not chosen.
`MIG-001` landed as `729674b`; `ISO-001` is accepted and landed nothing by
design; **`SED-001` step 2 is cancelled, not paused**; `PIN-002` is carried
into `RFC 048 §5.3` unshrunk **except for the repeated run, which moved into
`OWN-001`** so that the rule and the check that reads it arrive in one commit.

**The series' own design was reversed by its own measurement, and that is the
headline.** `RFC 045 §3` rejected a database per test; `ISO-001` measured it
and it wins on correctness, on cost and on size. `RFC 048` supersedes
`RFC 045` and states one rule: **a test owns its database** — with writing
only rows it alone names kept as a **named, enumerated exception** rather than
an equal second option. That rule was accepted three times: the first two
acceptances each came with *"verify carefully it matches my fundamental
philosophy"*, and each check found three false statements in the document — all
six being present-tense claims about this repository that carried no citation.
The order below is forced by the measurement, not chosen.

**`ISO-001` is accepted and every figure in it reproduced at source — the
first unit in this series where nothing failed verification.** Both backends
green **unpinned, twice consecutively against a server that was not
recreated**, with zero traces of all three races this series has raised:
`1062`, `1213`, `23505`, all nil. Cost on **CI's own runner**, recomputed from
the API: **+3s** postgres, **+12s** mariadb per step, against a rejection that
rested on a figure of 64 which was really 37. The diff is **24 lines smaller**
than `main`, because isolation deletes `MIG-001`'s own once-guard. **You also
ruled out a confound the report did not claim**: `rust-cache` restored in 8–9s
on all four jobs, so the two sides had comparable cache weather.

**One thing the unit did not look at, and it is not a mark against the
report.** Isolated databases are **not cleaned up**: measured on review,
postgres `--lib` leaves **32 per run, 64 after two, zero cleaned**, because
`TestDatabase::drop` spawns a detached task and `#[tokio::test]` tears the
runtime down before it is polled. **This is long documented** —
`pool.rs:526-533`, `RFC 042 §7`, `ROADMAP.md:340` and `:2255` — so it is not
yours to have found. It matters now only because adopting isolation moves 37
more tests onto that pattern, and `ROADMAP.md:2255` records the leak
**manufacturing reds that are not there**. **The architect's recommendation to
the owner is that isolation and that fix are one decision, not two.**

**Why, plainly: the architect may have chosen the wrong design for this whole
series, and `SED-001` step 2 is that design.** `RFC 045 §3` rejected moving
these two modules to `pool::connect_isolated_test_database` — a fresh,
uniquely-named, migrated database per test — in favour of fresh identifiers on
a shared one. Three things have since gone against that choice. The shared
database has produced **three** distinct races, not one. The cost figure the
rejection rested on was **wrong** (64, really 37). And
`connect_isolated_test_database` is **already what the rest of this workspace
does for these very backends** — `peisear-web`'s integration harness,
`peisear-notify`, and four `peisear-storage` modules all use it; these two are
the holdouts. Asking you to add fresh-identifier discipline to the last two
holdouts, while a `--test-threads=1` pin stays on MariaDB to hide a deadlock,
is more mechanisms rather than fewer. **The owner reopened that choice on
2026-12-26** — *"Accepted as recommended."* — and `ISO-001` is the measurement
he commissioned. Nothing is wrong with your work or with `MIG-001`.

**`ISO-001` is a measurement unit and the first in this series to take a number
from CI's own runner**, which `PIN-001`, `SED-001` and `MIG-001` all could not.
It needs **no change to any workflow file**: `CI` already carries
`workflow_dispatch`. Read its table of *which question goes in which
environment* before you start — the cost question and the correctness question
want opposite machines, and mixing them is how this series got `§3` wrong in
the first place.

**`MIG-001` is accepted and committed.** The guard works completely: zero
panics at `migrated_pool()`'s `.expect("migrate")`, down from 18 of 62, on two
fresh containers. **The unit declined to commit because `RFC 045 §6`'s third
bullet asked it for a cell it could not reach — and that bullet was the
architect's mistake, not yours.** It demanded a state of the world after the
fix, in the slot where *what the unit must do* belongs; the unpinned-red cell
has three independent causes and your unit was scoped to one. The criterion has
been struck and re-assigned to `PIN-002`. **Declining to commit against the
criterion as written was correct**, and the report that said so is why the
criterion got fixed. Your gates table running all three clippy feature sets
unasked is also now written into `SED-001`'s own proof list.

**Three of your report's claims did not survive review at source**, and one of
them reverses its own recommendation — the details are in `RFC 045 §4.3` and
`§7`. The short form: the `1062` census was `18× '1'` and **no** `'2'`, not
`17 + 1` (that figure is the architect's, measured on `SED-001`'s case 7 log,
and carrying a number from another document is the exact error this series
keeps recording); `_sqlx_migrations` **never appears in the log**, so naming it
was a sound inference stated as a reading; the module has **31** tests, not 62,
which is the whole `--lib` count. And the load-bearing one: **`SED-001` step 2
cannot close the MariaDB finding.** Four of your nine post-fix failures panic
at `:549`, `:654`, `:803` and `:876` — every one a `users::insert` with a fresh
UUID id *and* a fresh UUID email. Those rows already carry their own identity
and deadlock anyway.

**`SED-001`'s step 1 is accepted.** The measurement was taken on all eight
cases, `RFC 045 §1` holds on three axes of four, and **stopping at step 1 was
the right call** — the unpinned cell was unreachable while the migration race
stood, and it is **still** unreachable now that `MIG-001` has removed it, for
two further reasons (`RFC 045 §7`). That cell was never `SED-001`'s to reach
and is no longer `MIG-001`'s either; it is `PIN-002`'s. Your report also surfaced a failure the RFC could not
place, and **the architect's own first answer to it was wrong twice over**:
first in explaining it, then in an entire RFC built on the explanation, which
the owner's philosophy check withdrew before acceptance
([`RFC 046`](../../archive/046-a-lock-nobody-takes.md), kept in `archive/` with
all four struck claims named). **What survives is the measurement**, and it is
now `RFC 045 §4.2`: `sqlx` asks MariaDB for a migration lock with a negative
timeout, MariaDB refuses it with a *warning* rather than an error, and the
`NULL` that says so is discarded — so **19 migrators race**, which is what your
case 7 measured.

**`MIG-001` is the fix and it is small**: the two fixtures migrate **once per
process** instead of once per test. **Nothing in the product changes.** If you
find yourself editing `pool::migrate`, adding an error variant, or reaching
for `--test-threads=1`, stop — the first RFC tried three of those and none of
them survived.

**Two corrections of the architect's are yours to know about**, because both
were in documents you were handed: `SED-001`'s command table specified an
invocation that cannot compile, now fixed with a note saying whose fault it
was; and `RFC 045 §1.1`'s identifier list was short by one, which **your report
found** — `i-move-parent`. Reporting both is the behaviour to keep.

**Governing RFC**: [`RFC 045` — A database nobody
resets](../../archive/045-a-database-nobody-resets.md), **accepted
2026-12-26** by the owner, *"Yes. Accepted."*, proposed the same day and
**amended twice that evening** — `§4.1` records the falsification outcome,
`§1.1`'s population is corrected by one id, and `§2.1`/`§4.2`/`§5.3`/`§8`
carry what survived of the withdrawn `RFC 046`. **One RFC governs this
series**; no second series was opened.

## 1 — The premise you are given is derived, not measured, and you may overturn it

**Read this before `SED-001`.** The RFC's `§1` concludes, from the code, that
these two modules fail on a *second* run against the same database whether or
not `--test-threads=1` is set. **Nobody has run that.** The architect read it
out of the source and `PIN-001`'s logs.

So `SED-001` measures it **first**, and the measurement can end the series:

- **If a second consecutive pinned run fails** with duplicate-key errors, the
  premise holds and you continue to the fix.
- **If a second consecutive pinned run passes**, the premise is wrong, the pin
  is doing something neither the RFC nor the architect understands, and
  **you stop and report**. Do not edit a test to make a theory fit.

**This has happened twice in the last two series, both times because a
handoff's premise was wrong, and both times the report that said so was the
right deliverable.** At `IDX-001` the dev team corrected the architect's
premise about `entry_criterion_scan` by measuring it. Do that here.

## 2 — Do not work from any list of identifiers in this file or the RFC

The RFC names five identifiers because they appear in a failure log. **They
are not the population.** The modules seed more than those — `seed_one_issue`
takes six distinct ids in `postgres_tests` and seven in `mariadb_tests`, and
there are further direct `INSERT INTO issues` sites with their own
hand-written ids, plus at least one extra project id.

**Derive the set from the module.** Every row either module creates is in
scope, whatever this file happens to have counted on 2026-12-26. A handoff
that hard-codes a population is exactly the defect that blocked `IDX-001`
round 1, and it was the architect's.

## 3 — Working rules for this series

- **`DEC-007`**: per crate and per target, **never** `cargo test --workspace`.
  `.github/CONTRIBUTING.md` forbids it in bold.
- **State where every number came from** — dev machine or CI runner.
  `PIN-001` stated this correctly under *What was not measured*; the roadmap
  row quoted its figures and dropped the caveat. No report in this series may
  omit it.
- **One commit per unit**, reviewed before the next unit starts.
- **Scratch target directories** under `.git-exclude/tmp/` via
  `CARGO_TARGET_DIR`, removed when the round closes. `/tmp` is tmpfs — never a
  target directory. Quote `df` percentages, not `du` totals: on this machine
  `du` over-reports by roughly four times, because `/home` is btrfs with zstd
  compression.
- **Reports go to `.git-exclude/review-request/<unit>/README.md`**, one
  package per unit, that file as the entry point.

## 4 — Units

| unit | status | what it is |
|---|---|---|
| [`MIG-001`](MIG-001-the-migration-runs-once.md) | **accepted and landed 2026-12-26, `729674b`** | The two backend fixtures migrate once per process, not once per test. `RFC 045 §5.3`, `§4.3` for what it measured |
| [`SED-001`](SED-001-rows-carry-their-own-identity.md) | **step 1 accepted; step 2 CANCELLED 2026-12-26** | Step 2 — fresh identifiers — now covers **every** hand-written row whatever conflict clause it carries, and a row counts as covered only when **every** unique column is fresh, `email` included. It closes `RFC 045 §7`'s PostgreSQL `users_email_key` race. It does **not** close MariaDB's `1213`, and is not expected to |
| [`ISO-001`](ISO-001-measure-the-isolated-database.md) | **accepted 2026-12-26; nothing landed, by design** | Measures `connect_isolated_test_database` for both modules: correctness unpinned on the dev machine, cost on **CI's own runner** via `workflow_dispatch`. Branch only, never merged. `RFC 045 §7`'s fallback clause, commissioned by the owner |
| [`CLN-001`](CLN-001-the-cleanup-actually-runs.md) | **accepted and landed 2026-12-28, `e72030d` + `9d2c74a`** | `TestDatabase::drop` must actually drop. Mechanism is the unit's to choose and justify, and **it must say what its mechanism does not survive** — `Drop` survives neither a kill, a `Ctrl-C` nor a cancelled job. Proof: a completed run leaves **zero** `peisear_it_*` databases on a persistent server, both backends, **and** either an interrupted run does too or the gap is recorded. `§8` says plainly that this unit **may stop the release**, and that stopping there is a success |
| [`OWN-001`](OWN-001-the-dialect-modules-own-their-databases.md) | **accepted and landed 2026-12-28, `5b039df`** | The two dialect modules own their databases; `MIG-001`'s once-guard is deleted; `seed_one_issue` is untouched. **Renamed from `ISO-002`**, which is already a unit of series `076` — see `RFC 048 §9` |
| [`PIN-002`](PIN-002-the-flag-leaves-both-backends.md) | **accepted and landed 2026-12-29, `7cec5ef`** | `--test-threads=1` leaves `test.yml` and `CONTRIBUTING.md` in one commit. **The repeated run is no longer here — it moved into `OWN-001`.** **Both backends unpin**: the architect's recommendation that MariaDB stay pinned is **withdrawn**, because `ISO-001` closed the deadlock that recommendation rested on. It also owns the unpinned-green cell, and a new bound — **no MariaDB test shares a database** |
