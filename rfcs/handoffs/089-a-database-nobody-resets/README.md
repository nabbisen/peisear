# Series 089 — A database nobody resets

**Series `089` is open, 2026-12-26. Start with `MIG-001`, and read `§1` of
this file before you read the unit.** `SED-001` step 2 and `PIN-002` are both
**blocked behind it** and must not start first.

**`SED-001`'s step 1 is accepted.** The measurement was taken on all eight
cases, `RFC 045 §1` holds on three axes of four, and **stopping at step 1 was
the right call** — `§6` requires the unpinned cell and no amount of fresh
identifiers reaches it. Your report also surfaced a failure the RFC could not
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
resets](../../accepted/045-a-database-nobody-resets.md), **accepted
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
| [`MIG-001`](MIG-001-the-migration-runs-once.md) | **in flight, handed over 2026-12-26** | The two backend fixtures migrate once per process, not once per test. `RFC 045 §5.3`. **Runs first** |
| [`SED-001`](SED-001-rows-carry-their-own-identity.md) | **step 1 accepted 2026-12-26; step 2 blocked** | Step 1 measured the premise on fresh databases and **stopped**, per `§1` of this file. Step 2 — fresh identifiers — waits for `MIG-001`, because `RFC 045 §6`'s unpinned cell is unreachable until the migration race is gone |
| `PIN-002` | **not handed over** | The repeated run, and `--test-threads=1` leaving `test.yml` and `CONTRIBUTING.md` in one commit. `RFC 045 §5.2`. **Last of the three** — the pin is currently the only thing keeping MariaDB migrations safe in CI, so it leaves only after `MIG-001` and `SED-001` step 2 |
