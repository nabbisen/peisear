# RFC 030: The population no one has to remember

**Status**: **accepted 2026-12-05** by the owner, without amendment — proposed
the same day. **`§3` was rewritten before acceptance**, after the owner asked for
a review against his philosophy: the first version decided to *check* a
hand-written list, and is kept as the refused alternative it became (`§5`),
because the review found it added machinery to guard a failure that has never
happened while declining to fix the one that has.
**The acceptance confirms `§4`**, which is recorded because a bare *“Accepted.”*
answers the document as written and this document declines two things: the
`peisear-notify` condition 3 gap stays open and unclosed by this RFC, and **no
new check is added in `crates/`** — so a later round must not read `§3` as owing
a guard. Its `§6` decision is the whole of what was accepted.
**Tracks.** `0.77.0`'s conformance leg. Companion to
[`RFC 028`](../accepted/028-a-third-database-and-the-truth-about-the-second.md),
whose `§7` recommends that leg as a separate release, and to
[`RFC 021`](../accepted/021-what-supported-means.md), whose `§3` condition 3
is the rule being met.
**Touches.** `.github/workflows/test.yml`'s per-backend jobs. Nothing in
`crates/`.
**Author**: the architect.

## Summary

`RFC 021` `§3` condition 3 requires CI to exercise a configuration *"on the
same population it exercises the default on. Not a subset chosen by hand"*.
`0.77.0` gives MariaDB the conformance leg `RFC 028` `§7` deferred.

**The decision: derive the population from `cargo metadata` and run every
target in it.** Not a second hand-written list, and not a check on the first
one. Condition 3 stops being satisfied by proxy and becomes true literally,
because nothing is chosen by hand at all.

## §1 — the measurement this comes from

Measured 2026-12-05:

| | value |
|---|---|
| `peisear-web` integration targets (`cargo metadata`) | **35** |
| `--test` selectors hand-written in the PostgreSQL job | **35** |
| targets run on SQLite but not PostgreSQL | **0** |
| `--test` selectors in the MariaDB job | **0** |

**The hand-written list has never decayed.** It is exactly right today, and
that is the fact this RFC had to be rewritten around: a guard against silent
decay would be machinery for a failure with **zero** instances.

**What has twice gone wrong is the prose.** One comment block in `test.yml`
says *"all **34** `peisear-web` integration binaries"* and, four lines later,
*"this is **33** explicit `--test <target>` selectors"* — two figures
disagreeing with each other and both with the **35** the job runs. The list
stayed correct while its own description went wrong twice. **A number written
in a sentence is the thing that rots here, and deriving the population deletes
every such sentence rather than correcting it.**

MariaDB's narrowness is deliberate, not an oversight: `MDB-001`'s job comment
bounds itself to *"no install-walk, no backup/restore proof, no `peisear-web`
35-target conformance leg"* — the bound `0.77.0` lifts.

## §2 — the two reasons the shape must respect

Both were measured before this RFC and both are kept.

1. **A filter cannot tell *green* from *examined nothing*.** `§10.46`:
   `cargo test -p peisear-storage --lib a-name-that-does-not-exist` reports
   *"0 passed; 0 failed"* and **exits 0**. So every target is still named
   explicitly, one `--test <target>` at a time. A derived list is not a filter.
2. **A failure must not silently skip the rest of the population.**
   `CON-003`'s measured reason: `cargo test` stops at the first failing target
   and no `--no-fail-fast` is used.

**The first version of this RFC read reason 2 as requiring one CI step per
target, and that is the error the review found.** Reason 2 requires that every
target run; separate steps are one way to get that, not the requirement
itself. Verified 2026-12-05: a loop that records failure and continues runs all
of `alpha`, `beta`, `gamma` with `beta` failing, and exits non-zero.

## §3 — the decision

Each backend job runs **one step** that:

1. derives the target list from `cargo metadata` — no names in the workflow;
2. **refuses an empty population**: if the derived count is zero the step fails
   rather than reporting green, which is `§2`'s reason 1 with no stored number
   to go stale;
3. invokes `cargo test … --test "$t" -- --test-threads=1` once per target,
   explicitly;
4. records each failure and continues, then exits non-zero if any failed;
5. ends by naming every failed target, and emits a `::error::` annotation per
   failure so GitHub surfaces them without the log being read.

**What this costs, stated rather than discovered**: GitHub's job view loses one
row per target, so a reader no longer sees *which* target failed from the
summary alone. `§3.5` is the mitigation and is part of the decision, not a
detail — a developer reading a red job is the user whose confusion matters
here.

`--shm-size=512m` on the PostgreSQL service container (`SUP-003`) stays
exactly as it is: a loop accumulates against one container the same way 35
steps did, so the headroom reason is unchanged, neither strengthened nor
weakened by this RFC.

## §4 — what this RFC does not decide

- **Not MariaDB's conformance leg itself**, which is `RFC 028` `§7`'s, and
  which `§7` is explicit is not small.
- **Not `peisear-notify`.** It is in the default population, is named **0**
  times by the PostgreSQL job, and its own `postgres`-feature integration tests
  refuse to bootstrap without a real server — **3** tests that exist and
  nothing executes. Condition 3 reaches them; this RFC does not close the gap,
  and names it so the mechanism's scope cannot be mistaken for the whole of the
  condition.
- **Not a new check in `crates/`.** The first version proposed one. This
  version needs none, which is the point: a mechanism that cannot decay does
  not need a guard watching it decay.

## §5 — alternatives refused

| alternative | why not |
|---|---|
| **Check a hand-written list against `cargo metadata`** *(this RFC's own first decision)* | Keeps 35 hand-written lines, adds 35 more for MariaDB, and adds a YAML parser plus its tests — to guard a decay with zero instances, while explicitly not fixing the prose drift that has two. Net more to maintain, on the axis the owner says he cares about |
| One `cargo test` with no selectors | Breaks `§2` reason 2: stops at the first failing target |
| A name filter | Breaks `§2` reason 1: a filter matching nothing exits 0 |
| Generate `test.yml` from a template | Makes the file CI reads no longer the file a person reads, and moves the problem into a generator |
| Nothing, and remember | The drifted comment is what remembering looks like after two rounds |

## §6 — the decision asked for

Accept `§3`: the population is derived, run one explicitly-named target at a
time, empty refused, failures accumulated and named, with no hand-written list
on any backend and no new check in `crates/`.

## Open questions

None. `§4`'s `peisear-notify` gap is recorded as unscheduled work rather than
left open here: closing it needs a real server in a job that does not exist,
which is a scope decision and not a question about this mechanism.
