# SUP-006 — the population no one has to remember

**Governing RFC**: [`RFC 030`](../../accepted/030-the-population-no-one-has-to-remember.md),
`§3`, accepted 2026-12-05 without amendment.
**Series**: [075](README.md). **Blocks**: `MDB-002`.

## §1 — the state you are changing

`.github/workflows/test.yml` has two non-default backend jobs.

| job | what it runs today |
|---|---|
| `peisear-web and peisear-storage (postgres feature, real server)` | `peisear-storage --lib`, clippy, and **35 hand-written `--test <target>` steps** |
| `peisear-storage (mariadb feature, real server)` | `peisear-storage --lib` and clippy. **No `peisear-web` target at all** |

Measured 2026-12-05: `cargo metadata` reports **35** `peisear-web` integration
targets; the PostgreSQL job names **35**; **0** are missing and **0** are
stale. **The list is correct. Do not treat this unit as fixing a defect** —
`RFC 030` `§1` is explicit that the hand-written list has never decayed, and a
report claiming otherwise will be sent back.

What has gone wrong is the prose around it. One comment block says *"all **34**
`peisear-web` integration binaries"* and four lines later *"this is **33**
explicit `--test <target>` selectors"*. Both wrong against 35.

## §2 — what to do

Replace the enumeration, in both jobs, with one step that implements
`RFC 030` `§3`:

1. **Derive** the target list from `cargo metadata`. No target name appears in
   the workflow.
2. **Refuse an empty population.** If the derived count is zero, fail the step.
   This is `§10.46`'s protection, and it must be a count test, **not a stored
   expected number** — a figure in the workflow is the thing `§1` says rots.
3. **Invoke each target explicitly**: `--test "$t"`, one at a time, keeping
   `-- --test-threads=1`. A pattern or a bare `cargo test` is not acceptable:
   a filter matching nothing exits 0.
4. **Accumulate failures and continue.** `cargo test` stops at the first
   failing target and no `--no-fail-fast` is used, so the loop must record
   failure and carry on, then exit non-zero if any target failed.
5. **Name every failure at the end**, and emit one `::error::` annotation per
   failed target. The job view loses a row per target; this is the mitigation
   and it is part of the decision, not a nicety. A developer reading a red job
   must not have to open the log to learn which target failed.
6. **Delete the `"34"` and `"33"` sentences.** Do not correct them to 35. The
   count is derived now, so no sentence should carry one.
7. **`--shm-size=512m` is unchanged** (`SUP-003`). A loop accumulates against
   one container exactly as 35 steps did. Say so in the comment; do not
   re-derive it.

## §3 — acceptance

Report each of these with the command you ran:

- Both jobs derive **35** targets today, and the number appears nowhere in the
  workflow.
- **Planted red, by file copy**: one target made to fail proves the loop ran
  the targets after it and the step still exited non-zero. Name the target you
  planted and the one that ran after it.
- **Planted empty**: a derivation yielding nothing fails the step rather than
  reporting green.
- Each failure is named in the step's own output and as a `::error::`.
- **CI has actually run it.** This unit edits a gate, so reading the file is
  not verification. A green local run is not evidence here.

## §4 — what this unit does not do

- **No check in `crates/`.** `RFC 030`'s acceptance confirms its `§4`: this
  mechanism cannot decay, so nothing watches it decay. If you are writing a
  test that parses `test.yml`, stop — that is the design this RFC reversed.
- **No `peisear-notify`.** It is in the default population, named **0** times
  by the PostgreSQL job, and its `postgres`-feature integration tests refuse to
  bootstrap without a real server — **3** tests nothing executes. `RFC 030`
  `§4` leaves this open deliberately. Do not close it here.
- **No new MariaDB claim.** Making the job run 35 targets does not make the
  documentation true; `MDB-002` writes that sentence, after this is green.
- **Do not fix dialect defects beyond reporting them** unless the fix is inside
  this unit's files. This leg is the first time `peisear-web`'s suites meet
  MariaDB and it was scoped expecting real red. Each finding is a finding.
