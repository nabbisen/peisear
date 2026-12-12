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
