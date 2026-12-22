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


## §8 — Round 3, requested 2026-12-14, with a remedy already measured

**Round 2 (`43d5a88`) is accepted.** One helper, the drift sentence, and the
sibling from 15% to ≈2.3% — and the bar was missed and **said so in the
first line of `§7.3`** rather than re-run until a clean batch appeared. That
is worth more here than a clean number.

**Your Poisson note is now project policy for this file**: round 1's 0 in
360 was never proof of zero, only of much lower. Both tests are treated as
having an unmeasured residual until something structural removes it.

### §8.1 — The remedy, measured by the architect at review

**A `Dispatch` registered for the process's lifetime, that is never anyone's
default.** Created once in `TestApp::spawn` before any request is made, every
callsite registered from then on computes its interest with a claimant
present — so `Interest::never()` **is never cached in the first place**,
rather than being repaired after the fact. It receives no events, because
events go to the current thread's default, which it never is.

Planted into all three `spawn` bodies, **with your warm-up left in place**:

| Tree | Sibling batch, repaired test skipped | Failures |
|---|---|---|
| `43d5a88` as committed | 350 runs (your four batches) | **8 (≈2.3%)** |
| **plus the registered dispatcher** | **250 runs (architect's)** | **0** |

P(0 in 250 at 2.3%) ≈ 0.3%. The shape measured was
`std::mem::forget(tracing::Dispatch::new(fmt().with_writer(std::io::sink)
.with_env_filter("debug").finish()))` behind a `OnceLock`, planted by file
copy and restored by file copy.

**`tests/common/server.rs` was out of your scope to decide. It was the
architect's, and it is decided: put it there.** Prefer a
`static KEEPALIVE: OnceLock<tracing::Dispatch>` that *holds* the dispatch to
`mem::forget` — same effect, and a reader can see what keeps it alive.

### §8.2 — The experiment that is still open, and one of mine that was invalid

**Can the warm-ups go away once the dispatcher is registered?** If they can,
this file loses two warm-up requests, a `rebuild_interest_cache()` call, and
the `tracing-core` dependency — a much smaller thing to maintain.

**My attempt to answer it was invalid and I am telling you so**: removing the
warm-up gave 100 failures in 100 runs, but the failure was *"400 Bad Request
— Current password is incorrect"* at `smoke.rs:947`. **The sibling's warm-up
changes the password**, so removing it breaks the test's premise, and the
result says nothing about the race.

**Answer it on the first test**, whose warm-up only registers another user
and mutates nothing the assertions depend on: registered dispatcher in place,
that test's warm-up and rebuild removed, **150 runs of the full binary**. If
it is clean, propose removing both warm-ups and the dependency — and **say so
as a proposal**, because dropping the sibling's warm-up needs its own
thinking (it is load-bearing state, not just a warming call).

### §8.3 — The bar

1. The dispatcher in `tests/common/server.rs`, with the mechanism comment
   **there** and `smoke.rs`'s comment reduced to a pointer rather than a
   second copy.
2. **200 runs with the repaired test skipped, 0 failures**, and **150 runs of
   the full binary, 0 failures** — counted by the runner. Larger than before
   on purpose: 100 runs cannot distinguish 0% from 1%.
3. `§8.2`'s experiment, with its result either way.
4. **Do not re-measure the 2.3% residual.** It is recorded here.

### §8.4 — Bounds

Nothing in `.github/`. No new test target. No change to what either test
asserts, and no relaxing of the floor. **`connect_test_pool` and the pool
values stay exactly as `FIX-001` left them** — this adds one registration to
`spawn`, nothing else.

## §9 — Round 3 re-authorized 2026-12-22, with its premise corrected

**`0.84.0`'s row carries this unit**, authorized that day. Rounds 1 and 2
stay. `§8` stands as the work — `§9.1` corrects why it is worth doing, and
`§9.2` adds one requirement to `§8.3`'s bar.

### §9.1 — The reason in `§8` and in this unit's own review was wrong

That review's `§4` said the exposure *"is on the unpinned `--workspace` run —
which is precisely the run `NFR-REL-004` is about."* **`.github/CONTRIBUTING.md`
forbids `cargo test --workspace` in bold** (`DEC-007`, measured: 31,799 MiB
peak link memory against the per-target block's 19,550 MiB), and the
documented per-target block **carries `--test-threads=1`** on all 39
default-backend invocations. Compared by script 2026-12-22: CI's **38**
pinned `peisear-web` targets and the guide's **38** are the same set, neither
direction holding one the other lacks, with the same pinned `peisear-notify`
and the same six unpinned lib runs. So the shape this unit repairs is not
a shape anyone is told to run, and the architect's stated reason was false.

**The true reason, measured the same day** — same binaries, same tree, the
runner's own `finished in`: `auth_boundary` **4.93s → 0.90s**, `sprint_plan`
**8.10s → 1.54s**, `write_permission` **13.55s → 1.39s**, `smoke`
**6.55s → 1.40s**. The pin is a **4.7×–9.7× tax** on test execution in the
documented block, paid by every contributor and at every exit criterion 2.
Dropping it is worth real, continuous time — and this test is the one
measured blocker. **That disposal is not this release's** (`§6` and `RFC 036
§7`); it needs its own RFC. This unit removes the blocker.

### §9.2 — One mechanism, not two — added to `§8.3`'s bar

`§8.2` asks whether the warm-ups can go *"with its result either way"*.
**Either way is not acceptable as an end state.** If the dispatcher lands and
the warm-ups stay, the file holds the registered dispatcher **and** two
warm-ups **and** a `rebuild_interest_cache()` call for one property — two
mechanisms to keep true, which round 2's own *"one helper, not two copies"*
already refused.

**So the file ends with exactly one warming mechanism.** Note that the
sibling's request is load-bearing **setup**, not warming: it changes the
password the assertions depend on. So the end state is nameable in advance —
warming is the dispatcher's job; the sibling's request stays, **renamed and
commented as setup** rather than as a warm-up. If `§8.2`'s experiment says
the dispatcher cannot carry the warming alone, **stop and report** under
`§5`: do not ship both.

### §9.3 — A claim to correct while you are in the mechanism

`Cargo.toml`'s `tracing-core` comment says that if `tracing` moved to
`tracing-core 0.2` *"the `FIX-004` repair would silently stop working with no
compile error and no test failure to say so."* **Not silent.** Both capture
tests carry `PWD-001 §4 item 5`'s population floor — `logged.len() > 100`,
whose own comment says it exists so the assertion cannot *"pass having
examined nothing"* — so a blinded capture fails that floor. Correct the
sentence to what is true: the split would break the repair, and the floor is
what says so. **If the dependency goes under `§9.2`, the comment goes with
it** and this item is moot; report which happened.

### §9.4 — Unchanged

`§8.1`'s remedy, `§8.3`'s runs and `§8.4`'s bounds stand exactly as written.
`tests/common/server.rs` is byte-identical to `43d5a88`, and `smoke.rs`'s one
change since (`360d371`, `CLR-002`) touches neither capture test — verified
2026-12-22, which is why `§8.3` bar 4 still holds and the residual is not to
be re-measured.
