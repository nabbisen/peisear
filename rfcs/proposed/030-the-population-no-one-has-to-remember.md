# RFC 030: The population no one has to remember

**Status**: proposed 2026-12-05.
**Tracks.** `0.77.0`'s conformance leg. Companion to
[`RFC 028`](../accepted/028-a-third-database-and-the-truth-about-the-second.md),
whose `§7` recommends that leg as a separate release, and to
[`RFC 021`](../accepted/021-what-supported-means.md), whose `§3` condition 3
is the rule being met.
**Touches.** `.github/workflows/test.yml`'s per-backend jobs, and one new
check in `peisear-web`.
**Author**: the architect.

## Summary

`RFC 021` `§3` condition 3 requires that CI exercise a configuration *"on the
same population it exercises the default on. Not a subset chosen by hand"*.
`0.77.0` gives MariaDB the conformance leg `RFC 028` `§7` deferred, which means
**a second enumeration of the same 35 integration targets**. This RFC decides
how that enumeration stays complete without anyone remembering to extend it.

It decides one thing: **the enumeration stays explicit, and a check owns its
completeness.** Not derived, not filtered, not generated.

## §1 — the measurement this comes from

Measured 2026-12-05:

| | value |
|---|---|
| `peisear-web` integration targets (`cargo metadata`) | **35** |
| `--test` selectors in `test-postgres-connection` | **35** |
| targets run on SQLite but not PostgreSQL | **0** |
| `--test` selectors in the MariaDB job | **0** |

**The list is exactly right today.** That matters, because it means this RFC
is about a maintenance risk and not a present defect, and the honest word for
it is risk.

**What has already drifted is the prose around it.** One comment block in
`test.yml` says *"all **34** `peisear-web` integration binaries"* and, four
lines later, *"this is **33** explicit `--test <target>` selectors"* — two
figures that disagree with each other and both with the **35** the job runs.
The list stayed correct while its own description did not. A reader checking
whether the population is complete is told two wrong numbers by the file that
contains the right answer.

**And MariaDB's absence is deliberate, not an oversight.** `MDB-001`'s job
comment bounds itself: *"deliberately **not** this file's
`test-postgres-connection` job: no install-walk, no backup/restore proof, no
`peisear-web` 35-target conformance leg"*. That bound is what `0.77.0` lifts.

## §2 — why the enumeration stays explicit

Two measured reasons already govern the shape, and both survive this RFC
unchanged. They are recorded here because the obvious remedy — replace 35
lines with one derived command — breaks both.

1. **A filter cannot tell *green* from *examined nothing*.** `§10.46`'s own
   reason: `cargo test -p peisear-storage --lib a-name-that-does-not-exist`
   reports *"0 passed; 0 failed"* and **exits 0**. So the population is named
   by explicit `--test <target>` selectors, never by a pattern.
2. **One step per target, because `cargo test` stops at the first failure.**
   No `--no-fail-fast` is used, deliberately, so a single `cargo test` over 35
   targets would silently skip the rest of the population after the first red
   one. `CON-003` measured this.

A shell loop over a derived list satisfies 1 and breaks 2, unless it
reimplements `--no-fail-fast` bookkeeping by hand — which is more machinery in
the place where failures are read, bought to remove machinery from the place
where they are listed. **Less is more cuts against the loop, not for it.**

## §3 — the decision

**A test asserts that each backend job's `--test` selector set equals the
`peisear-web` integration target set that `cargo metadata` reports.**

- It reads `.github/workflows/test.yml` and the target list, and compares two
  sets. It does not run `cargo test`, generate YAML, or edit the workflow.
- It fails when a new integration target is added and not wired into a backend
  job — which is the only way the list can silently decay — and when a
  selector names a target that no longer exists.
- It reports **both directions by name**, because a missing target and a stale
  selector are different defects with different fixes.
- **No exclusions.** If a target ever legitimately must not run on a backend,
  that is a change to this RFC, not an entry someone adds in passing. This is
  the same discipline `RFC 021` `§3` sets for its own four conditions.

The hand-written list stops being hand-*maintained*: a person still writes the
step, and a check owns whether the set is complete.

## §4 — what this RFC does not decide

- **Not that MariaDB's conformance leg is small.** `RFC 028` `§7` is explicit
  that MariaDB support is not, and this RFC governs only the completeness
  mechanism, not the leg itself.
- **Not `peisear-notify`.** It is in the default population, is named **0**
  times by the PostgreSQL job, and its own `postgres`-feature integration tests
  refuse to bootstrap without a real server — **3** tests that exist and
  nothing executes. Condition 3 does reach them, and this RFC does not close
  that gap: it names it so the check's own scope cannot be mistaken for the
  whole of condition 3. The check compares `peisear-web`'s integration targets,
  which is the enumeration at risk of silent decay, and nothing more.
- **Not the comment's stale figures.** Correcting *"34"* and *"33"* to **35**
  is an edit the conformance leg makes in passing; it needs no decision. Worth
  noting that the check proposed here would not have caught them — it compares
  selectors to targets, not prose to either. **A check on the comment's own
  numbers is not proposed**: the figure belongs in the check's failure message,
  where it is derived, rather than in a sentence that can go stale.

## §5 — alternatives refused

| alternative | why not |
|---|---|
| Derive the steps in a shell loop | Breaks `§2`'s reason 2 unless it reimplements `--no-fail-fast` by hand |
| One `cargo test` with no `--test` selectors | Breaks reason 2 outright: stops at the first failing target |
| A name filter | Breaks reason 1: a filter matching nothing exits 0 |
| Generate `test.yml` from a template | Moves the problem to a generator nothing checks, and makes the file CI reads no longer the file a person reads |
| Nothing, and remember | The state this RFC exists to end, and the drifted comment is what remembering looks like after two rounds |

## §6 — the decision asked for

Accept `§3`: the enumeration stays explicit, and a check owns its completeness,
with no exclusion list and with `peisear-notify` named as a gap this RFC does
not close.

## Open questions

None. `§4`'s `peisear-notify` gap is recorded as unscheduled work rather than
left open here, because closing it needs a real server in a job that does not
exist yet, which is a scope decision and not a question about this mechanism.
