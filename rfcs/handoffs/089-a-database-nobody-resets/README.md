# Series 089 — A database nobody resets

**Series `089` is open, 2026-12-26. Start with `SED-001`, and read `§1` of
this file before you read the unit.** `SED-001` is in flight; `PIN-002` is
specified in the RFC and **is not handed over yet** — it must not start before
`SED-001`'s measurement is in.

**Governing RFC**: [`RFC 045` — A database nobody
resets](../../accepted/045-a-database-nobody-resets.md), **accepted
2026-12-26** by the owner, *"Yes. Accepted."*, proposed the same day and
unamended.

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
| [`SED-001`](SED-001-rows-carry-their-own-identity.md) | **in flight, handed over 2026-12-26** | Measure the premise on fresh databases, then give every row these two modules create its own identity |
| `PIN-002` | **not handed over** | The repeated run, and `--test-threads=1` leaving `test.yml` and `CONTRIBUTING.md` in one commit. Specified in `RFC 045 §5.2`; **blocked on `SED-001`'s measurement** |
