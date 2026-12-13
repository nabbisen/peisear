# `FIX-004` — A capture that means something

**Governing RFC**: [`rfcs/accepted/036-a-red-run-that-names-its-cause.md`](../../accepted/036-a-red-run-that-names-its-cause.md)
— `§4` (nothing deleted, `#[ignore]`d, retried or quarantined; serialisation
is a property of a test, stated in the test) and `§7` (the bounds).
**Series**: [`080`](README.md). **Depends on `FIX-003`, which is accepted** —
its reproduction is this unit's instrument and its acceptance is what makes a
repair allowed at all.

## §1 — What is established, so you do not re-derive it

From `FIX-003`, verified independently by the architect at review:

- The failing assertion is **always** the population floor at
  `smoke.rs:560` (`logged.len() > 100`), and the capture is **always exactly
  0 bytes**, never partial.
- **The marker-leak assertion has never fired.** No password has ever been
  seen in the capture. **This is not a product defect**, and nothing in this
  unit is a security fix.
- Rate: **5 failures in 55** full-binary runs on the architect's machine
  (6.7% and 12.0% in two batches), **0 in 40** runs of the test alone.
  `FIX-003` measured 8%, 22%, and 20% with the other subscriber test skipped.
- **It is not two `set_default` calls colliding**: skipping the file's other
  subscriber test did not reduce the rate.
- The mechanism is **a process-global structure**, not a thread-local one:
  `Dispatch::new` calls `callsite::register_dispatch`
  (`tracing-core-0.1.36/src/dispatcher.rs:479`), which rebuilds every
  callsite's interest (`callsite.rs:487`), and a rebuild resolves to
  `Interest::never()` when no registered dispatcher claims the callsite
  (`callsite.rs:505`). **The race itself is not settled** and this unit does
  not need to settle it.

## §2 — The decision this unit implements

**A test that reads process-global instrumentation must not depend on that
structure being in the right state when it happens to run.** Whatever you
build, the test's own correctness may not be a function of which siblings ran
beside it.

**And the floor must keep meaning what it means.** `logged.len() > 100`
exists to prove the capture examined *this request's own* events
(`§10.36`'s class). A remedy that satisfies the floor with other tests'
output — a shared process-wide buffer, for instance — **is worse than the
flake**, because it makes a green assertion meaningless. If your approach
changes what the floor witnesses, say so in the first paragraph of your
report.

## §3 — Candidates, cheapest first. Measure, do not assume

1. **Force a rebuild with your own dispatcher registered** — call
   `tracing_core::callsite::rebuild_interest_cache()` immediately after
   installing the guard. One line, no new target, no dependency that is not
   already in `Cargo.lock`. **Suspected insufficient**, because another
   thread's registration or guard-drop can rebuild again a moment later — but
   *suspected* is not *measured*, and if it holds for 100 runs it is the
   answer.
2. **State the serialisation in the test.** A `static` lock the
   capture-dependent tests hold while capturing. `RFC 036 §4` allows exactly
   this, *in the test*. Note what `FIX-003` measured: the ordinary tests do
   not install dispatchers, so a lock between the two subscriber tests alone
   may change nothing. Say what you think it protects before you measure it.
3. **A capture that does not go through the global cache at all** — if you
   can see one. Report the shape even if you do not build it.
4. **Its own target**, as a last resort: capture tests in their own
   integration binary with one subscriber installed for the whole process.
   **This is the most robust and the most expensive**, and it is only
   allowed with the whole `DEC-007` chain completed in the same commit —
   the name added to `.github/CONTRIBUTING.md`'s `for t in` list *and* a
   matching `run:` line in `.github/workflows/test.yml`, or
   `dec_007_fs_scan`/`dec_007_ci_scan` go red. **Architect's reading of
   `RFC 036 §7`, flagged as a reading**: a `run:` line for a new target
   inside an existing job is the mechanical consequence of `DEC-007`, not
   "a new CI job"; the owner may overrule that and it has been put to him.
   **And a global subscriber for a whole binary must not become a shared
   buffer** — see `§2`.

## §4 — How to prove it, and this is the whole bar

**Against `FIX-003`'s reproduction, not against a green suite.**

- **At least 100 runs** of the shape that fails today — the full `smoke`
  binary at default parallelism — with **0 failures**. Report the count.
- **Show the reproduction still works without your fix** on the same
  machine, same session: revert by file copy, run until it fails, restore.
  A fix measured against a reproduction nobody could trigger that day proves
  nothing.
- If your remedy is candidate 1 or 2 and it fails the 100 runs, **say so and
  move to the next candidate** — a measured negative on a cheap remedy is
  worth reporting on its own, and it is the evidence that justifies the
  expensive one.

## §5 — Bounds

- **No `#[ignore]`, no retry, no quarantine, no deletion, and no relaxing of
  the floor.** The floor is the assertion that caught this.
- **No change to production logging or to any `tracing` call in
  `crates/*/src`.** The defect is in the test's instrumentation.
- **No change to `NFR-REL-004`** or to anything under `docs/specification/`.
- **No change to `.github/workflows/test.yml`** except the single `run:`
  line candidate 4 requires, and only if you take candidate 4.
