# `PIN-001` — What `--test-threads=1` is actually buying

**Governing RFC**: [`rfcs/accepted/036-a-red-run-that-names-its-cause.md`](../../accepted/036-a-red-run-that-names-its-cause.md)
— `§6` is the disposal this unit serves. **This unit does not move
`NFR-REL-004`**; it produces the evidence on which the architect does or
does not move it at the cut.
**Series**: [`080`](README.md). **Depends on `FIX-003`**, because the one
flake anyone associates with parallelism is that one.

## §1 — What is true today, measured 2026-12-12

`.github/workflows/test.yml` has **72** non-comment lines mentioning
`cargo test`. **45** carry `--test-threads=1`. Of the 27 that do not, **21**
are `--list` or error-message lines and **6** are genuine runs — all lib or
unit targets that spawn no server.

`NFR-REL-004` is `Partial` and its own note says *41 run lines*. **That
figure is stale**, and correcting it is part of this unit: replace it with
something derived by an instrument, or with no number at all. Writing a
derived count into prose is what made it wrong, and `requirements.md §10.25`
was corrected for the same thing in `0.79.0`.

## §2 — The question, and only this question

**Is the pin load-bearing, and for which targets?**

Run each pinned target **without** the pin, enough times to say something,
and record per target: how many runs, how many failed, and which test failed
with what message. That is the whole deliverable — a table a reader can act
on.

**Say what your numbers do and do not support.** Ten green unpinned runs of a
target make a statement about ten runs. If a target fails once in twenty, the
table says *1/20* and names the test; it does not say *"flaky"*.

## §3 — What this unit may not conclude

- **Not that the pin should be removed.** That is `§6`'s disposal and the
  architect's at the cut, with your table as its evidence.
- **Not that `NFR-REL-004` is satisfied.** The requirement moves only if the
  command a reader is told to run and the command CI runs are the same
  command, green without a pin. Your table is an input to that, not the
  decision.
- **Not a workflow edit.** `RFC 036 §7`: no new job, and the subject is the
  runs that exist. Measure locally, or in a branch you do not push as a
  workflow change, and report.

## §4 — One thing to watch for

If a target fails unpinned, **find out whether it is the test or its
neighbour**. A test that fails only beside a sibling is a shared-resource
problem — a global subscriber, an environment variable, a port, a fixed
path — and naming the shared thing is worth more than the failure count.
That naming is what lets a later unit put the serialisation **in the test**,
which is the only place `RFC 036 §4` allows it to live.

## §5 — Re-posed and bounded, 2026-12-22

**`0.84.0`'s row carries this unit.** `§1`–`§4` stand except where this
section says otherwise. Its figures were **re-derived at source** that day
and hold exactly: **72** non-comment `cargo test` lines, **45** pinned, **27**
not, of which **21** are `--list`/error-message lines and **6** genuine runs.
`NFR-REL-004`'s *"41 run lines"* is still there and still stale; it is 45.

### §5.1 — `§2`'s question, corrected

Ask **which** targets fail unpinned and **what they share** — `§4`, which is
the part worth most — not *"is the pin load-bearing?"* in the abstract.
`CON-003` already answered the isolation half and wrote it down:
`peisear-storage/src/pool.rs:458` rejected a shared truncated database
because *"correctness would depend on `test.yml`'s own `--test-threads=1`
rather than on the fixture itself."* Isolation lives in the fixture. What is
unmeasured is which targets, if any, still share something else.

### §5.2 — The run counts, stated so the unit can be finished

- **20 runs per target, unpinned**, for the 38 `peisear-web` targets and
  `peisear-notify`.
- **Any target with ≥1 failure gets 100 further runs**, and `§4`'s naming of
  the shared thing.
- **State the bound in the table rather than calling a target clean.**
  P(0 in 20 at 5%) ≈ 36%, so 0/20 means *0 of 20*, nothing more.
- **`smoke` is the control.** `FIX-003` measured it failing ≈9% unpinned, and
  `FIX-004` round 3 lands before you. 0/20 there is evidence the repair
  worked, because 20 runs would probably have caught 9%. A failure there is
  worth reporting immediately rather than at the end.
- The per-backend lines (2 `peisear-storage`, 2 `peisear-notify`, 2 loops)
  are **not** in the sampling: record a duration pair each if a server is to
  hand, and **"not measured"** if not. Do not invent one.

### §5.3 — The number nobody has taken, and the disposal needs

**Record the pinned/unpinned duration pair per target**, from the runner's
own `finished in` line. The architect's four, same tree, for comparison
rather than as your baseline: `auth_boundary` 4.93s → 0.90s, `sprint_plan`
8.10s → 1.54s, `write_permission` 13.55s → 1.39s, `smoke` 6.55s → 1.40s.
**This is what makes the disposal decidable**: the pin's cost is paid
continuously by every contributor and at every exit criterion 2, and until
this unit it was unmeasured across the population.

### §5.4 — Count a pool timeout apart from a test failure

*Unscheduled work* records a SQLite **pool-acquire timeout** in
`tests/common/server.rs:96`, twice, 5.14s against a 5s budget, on
documentation-only commits. **Removing the pin makes that shape more likely,
not less**, because more pools fill at once. A run that dies there has
**proven nothing about parallel safety**, so it belongs in its own column.
Summing the two answers neither question. Do not change the budget —
`FIX-002` could not reproduce the CI condition and `RFC 036 §4` is *a
reproduction precedes a repair*.

### §5.5 — What this unit still may not conclude

`§3` stands in full, and one correction to it: its criterion reads *"the
command a reader is told to run and the command CI runs are the same command,
green without a pin."* **The first half is already true** — measured
2026-12-22, CI's 38 pinned `peisear-web` targets and `.github/CONTRIBUTING.md`'s
38 are the same set, with the same pinned `peisear-notify` and the same six
unpinned runs. The pin is in the documented command, not absent from it. So
nothing here is about rescuing a contributor from a command they were never
given; it is about what the pin costs and what, if anything, it still buys.
