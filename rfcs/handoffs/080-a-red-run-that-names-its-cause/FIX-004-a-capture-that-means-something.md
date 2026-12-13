# `FIX-004` — A capture that means something

**Governing RFC**: [`rfcs/accepted/036-a-red-run-that-names-its-cause.md`](../../accepted/036-a-red-run-that-names-its-cause.md)
— `§4` (reproduction before repair; nothing deleted, `#[ignore]`d, retried or
quarantined; serialisation is a property of a test, stated in the test) and
`§7` (the bounds, which this unit does not test the edges of — see `§5`).
**Series**: [`080`](README.md). **Depends on `FIX-003`, accepted** — its
reproduction is this unit's instrument, and its acceptance is what makes a
repair allowed at all.

*Rewritten 2026-12-13, before any work began on it. The first version ranked
its candidates **cheapest first**, which is the wrong order for this project:
initial cost is the thing the owner cares least about, and a remedy that
cannot be explained is a maintenance cost paid forever. It also contained an
architect's reading of `RFC 036 §7` inviting a workflow edit. Both are gone.*

## §1 — What is established, so you do not re-derive it

From `FIX-003`, verified independently by the architect at review:

- The failing assertion is **always** the population floor at
  `smoke.rs:560` (`logged.len() > 100`), and the capture is **always exactly
  0 bytes**, never partial.
- **The marker-leak assertion has never fired.** No password has ever been
  seen in a capture. **Nothing here is a product defect**, and nothing in
  this unit is a security fix.
- Rate: **5 failures in 55** full-binary runs on the architect's machine
  (6.7%, then 12.0%), **0 in 40** runs of the test alone. `FIX-003`
  measured 8%, 22%, and 20% with the file's other subscriber test skipped —
  so **it is not two `set_default` calls colliding.**
- The structure involved is **process-global**: `Dispatch::new` calls
  `callsite::register_dispatch`
  (`tracing-core-0.1.36/src/dispatcher.rs:479`), which rebuilds every
  callsite's interest (`callsite.rs:487`), and a rebuild resolves to
  `Interest::never()` when no registered dispatcher claims the callsite
  (`callsite.rs:505`). **The race itself is not settled.**

## §2 — The property the repair must have

**The test's correctness may not be a function of which siblings happened to
run beside it.** That is the design requirement, and it is the one to judge a
candidate against — not how few lines it takes.

**And the floor must keep meaning what it means.** `logged.len() > 100`
exists to prove the capture examined *this request's own* events
(`§10.36`'s class, and `§10.36` instance 13 is this very test). A remedy that
satisfies the floor with **other tests' output** — a process-wide shared
buffer, for instance — **is worse than the flake**, because it makes a green
assertion meaningless. If your approach changes what the floor witnesses, say
so in your report's first paragraph.

## §3 — The bar, and all three parts are required

A remedy is accepted when, and only when:

1. **Its mechanism is stated and tied to what `tracing-core` actually does**,
   read at source, not inferred from behaviour. *Why* does your change make
   the capture reliable? A remedy that passes a hundred runs and cannot say
   why is a coin that has not landed badly yet, and this series exists
   because this project stopped accepting those.
2. **100 runs of the shape that fails today** — the full `smoke` binary at
   default parallelism — **with 0 failures**, counted by the runner.
3. **The shape still fails without your change**, demonstrated on the same
   machine in the same session: revert by file copy, run until it fails,
   restore. A fix measured against a reproduction nobody could trigger that
   day proves nothing.

## §4 — Candidates, ordered by what they depend on

Not by cost. A remedy that depends only on this test's own process is
better than one that depends on its siblings' behaviour.

- **Force a rebuild with your own dispatcher registered** —
  `tracing_core::callsite::rebuild_interest_cache()` immediately after
  installing the guard. **This one can be argued at source**: the rebuild
  recomputes every known callsite's interest while your dispatcher is
  registered, and a concurrent first-hit registration also consults the
  registered set. **Whether that closes the window is exactly what `§3.1`
  asks you to establish or refute** — do not assert it because it sounds
  right, and do not dismiss it because it is one line.
- **A capture that does not consult the global interest cache at all**, if
  one exists. A `Layer` that is always interested, a subscriber installed
  before any callsite is hit, a different place to observe the same fact.
  **Report the shape even if you do not build it** — an idea that was
  considered and rejected with a reason is worth more to the next reader than
  silence.
- **Serialisation stated in the test.** `RFC 036 §4` permits it *in the
  test*. But say what you think it protects before you measure it:
  `FIX-003`'s `--skip` row is evidence that the ordinary tests, which
  install no dispatcher, are implicated — and a lock between the two
  subscriber tests cannot protect against those.

## §5 — If none of them is sound, stop and say so

**Do not touch `.github/`, `CONTRIBUTING.md`, or add a test target.** If your
measurements say no remedy inside `smoke.rs` is both explainable and clean,
**that is a complete and valuable unit**: report it with the evidence, and
the architect will take the question of where the capture tests should live
— and the rule change that would need — to the owner, with your measurements
as the reason. **A rule this project wrote down is not something a handoff
reinterprets**, and the previous version of this file came close to doing
exactly that.

## §6 — Bounds

- **No `#[ignore]`, no retry, no quarantine, no deletion, and no relaxing of
  the floor.** The floor is the assertion that caught this.
- **No change to production logging or to any `tracing` call in
  `crates/*/src`.** The defect is in the test's instrumentation.
- **No change to `NFR-REL-004`** or to anything under
  `docs/specification/`.
- **Nothing in `.github/`.** See `§5`.


## §7 — Round 2, requested 2026-12-14

**Round 1 (`be87555`) is right and nothing in it needs undoing.** The
mechanism work is the best in this series: a callsite that does not exist
yet cannot be reached by a rebuild, which is why the explicit
`rebuild_interest_cache()` alone measured 12 failures in 100 runs and why the
warm-up works. **Verified independently**: fixed tree, full `smoke` binary,
default parallelism, **60 runs, 0 failures**.

**And candidate 3 is closed, not open.** An always-interested layer is
consulted only when a rebuild reaches a callsite, so it buys exactly what
candidate 1 bought — nothing. Do not spend a round on it.

### §7.1 — The sibling is exposed, and here is its reproduction

`a_distinctive_new_password_never_reaches_storage_or_logs_and_is_argon2` was
left untouched, correctly, because nobody had reproduced it failing. **The
architect reproduced it at review.** On the repaired tree, running the
`smoke` binary with the repaired test skipped:

```
--skip a_distinctive_password_never_reaches_storage_or_logs
40 runs, 6 failures (15%), every one the population floor at 0 bytes
```

**Its green today is borrowed**: the repaired test's warm-up populates the
registry first, and the sibling benefits. Any invocation that filters the
first test out puts the second straight back at baseline.

**`RFC 036 §4` is now satisfied for that test**, so the repair is licensed.

### §7.2 — Two items, and the second is a design note

1. **Apply the remedy to the sibling.** The bar: **100 runs with the
   repaired test skipped, 0 failures**, counted by the runner. **Do not
   re-measure the failing shape** — cite the 6/40 above; re-running a flake
   to watch it fail again costs twenty minutes and proves what is already
   recorded.
2. **One helper, not two copies.** The mechanism paragraph and the warm-up
   belong in one place — `tests/common/` or one function in `smoke.rs` —
   called by both tests. **Two copies of an explanation is two things to keep
   true**, and this one is 25 lines of dependency-internals reasoning that
   will need updating the day `tracing-core` changes.

### §7.3 — One sentence to add while you are there

`Cargo.toml`'s `tracing-core = "0.1"` comment should say what breaks if it
drifts: **if `tracing` ever depends on a `tracing-core 0.2`, this test would
call `rebuild_interest_cache()` on a different registry from the one the
macros read, and the repair would silently stop working.** One `Cargo.lock`
entry today (`0.1.36`), unified — verified at review.

### §7.4 — Bounds, unchanged

Nothing in `.github/`. No new test target. No change to what either test
asserts. No relaxing of the floor.
