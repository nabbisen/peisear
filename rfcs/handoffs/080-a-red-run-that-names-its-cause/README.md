# Series 080 — A red run that names its cause

**Governing RFC**, accepted by the owner 2026-12-12 on the document as
proposed, unamended:

- [`rfcs/accepted/036-a-red-run-that-names-its-cause.md`](../../accepted/036-a-red-run-that-names-its-cause.md)
  — `§3` is the fixture's contract, `§4` the rule every unit here works under,
  `§6` the only thing that may move `NFR-REL-004`, and `§7` what this series
  must not do.

**Release**: `0.80.0`, as its **first** authorized leg — the fixture-pool
timeout and the `smoke.rs` flake, authorized 2026-12-12. **A second leg was
authorized 2026-12-13** and is carried by series
[`081`](../081-a-secret-that-cannot-be-printed/README.md), governed by
`RFC 037`; **the two series share no file**, and `081` is where shipped
behaviour changes, because `RFC 036 §7` bars it here. **Nothing else in that row is
authorized, and none of this is the cut**, which is exit criterion 7 and the
owner's alone.

**Read this first, 2026-12-16.** Series `082`, `083` and `084` are closed and
this series is the oldest thing still open. **`0.80.0` cannot cut until its
two legs close, and `0.81.0` — which carries a notification subsystem that
could not deliver at all until `084` fixed it — cannot cut before `0.80.0`.
This series is the queue.**

**The order across both of `0.80.0`'s legs**, since units in two series were
left open while three later series ran:

1. **`RED-004`** (series `081`) — it carries **both** of this release's
   cut-blockers.
2. **`RED-003`** (series `081`) — waits on `RED-004`.
3. ~~**`FIX-004` round 3**~~ — **deferred out of this release by the owner,
   2026-12-16. Do not start it.** Rounds 1 and 2 shipped and stay; this
   leg closes having repaired the capture and not having closed the
   sibling's ≈2.3% residual, which is what `NFR-REL-004` may claim.
4. ~~**`PIN-001`**~~ — **deferred out of this release by the owner,
   2026-12-16. Do not start it.**

**So nothing in series `080` is open.** The two units above return in a later
release; neither is cancelled.

**`FIX-001`, `FIX-002` and `FIX-003` are accepted (reviewed 2026-12-12 and
2026-12-13). Take `FIX-004` next**, and `PIN-001` beside it — they share no
file. **`FIX-004` is in round 3** — its `§8`, added 2026-12-14, carries a remedy
the architect measured at review: **a `Dispatch` registered for the
process's lifetime, created in `TestApp::spawn` before any request**, which
took the sibling's residual from ≈2.3% to **0 in 250 runs**. That file was
out of the unit's scope to decide and the decision has been made. Rounds 1
and 2 are accepted and stay.
*(It had already been rewritten on 2026-12-13 before anyone started it* — the first version
ranked its candidates cheapest-first, which is the wrong order here, and its
`§3` now asks for three things together: **a mechanism stated at source, 100
clean runs of the shape that fails today, and a demonstration that the shape
still fails without the change.** Its `§5` is binding: if no remedy inside
`smoke.rs` is sound, **stop and report** — do not touch `.github/` or add a
test target.*

| Unit | What it does | Depends on | State |
|---|---|---|---|
| [`FIX-001`](FIX-001-a-fixture-that-owns-its-pool.md) | The test fixture configures its own pool and panics with a message that names what it could not do | — | **Accepted** `111ac5c`, with one architect amendment applied at review |
| [`FIX-002`](FIX-002-summon-the-pool-timeout.md) | Reproduce the pool-acquire timeout, or report honestly that it could not be summoned | `FIX-001` | **Accepted** 2026-12-13, no commit — a mechanism reproduced under synthetic load; **the single-threaded CI condition is still unreproduced** |
| [`FIX-003`](FIX-003-summon-the-smoke-flake.md) | Reproduce `smoke.rs`'s flake, or report honestly that it could not be summoned | — | **Accepted** 2026-12-13, no commit — reproduced at 9.1% over 55 architect runs; always the population floor, always 0 bytes |
| [`FIX-004`](FIX-004-a-capture-that-means-something.md) | Repair the capture, verified against `FIX-003`'s reproduction | `FIX-003` | **Round 3** — rounds 1–2 accepted (`be87555`, `43d5a88`); the sibling is at ≈2.3% and the architect measured a structural remedy at **0 in 250**. See the handoff's `§8` |
| [`PIN-001`](PIN-001-what-the-pin-is-buying.md) | Measure what `--test-threads=1` actually buys, so `NFR-REL-004` moves on evidence or does not move | `FIX-003`, met | **Open**, in parallel with `FIX-004` — but read `FIX-003`'s finding first: at default parallelism the `smoke` target fails ~9% of the time *today*, so measure it last or measure it knowing that |

## The rule this series is built on, stated once

**A reproduction precedes a repair** (`RFC 036 §4`). A unit that cannot make
a failure happen on demand **reports that it could not**, with what it tried
and what it measured, and changes nothing to make the symptom go away. That
report is a complete unit and will be accepted as one. **What will not be
accepted is a number changed and a green CI run offered as proof**, because a
flake is green most of the time by definition.

**And nothing is deleted, `#[ignore]`d, retried or quarantined to make a
suite green.** If a test must be serialised against its siblings, that is a
property of the test and belongs in the test.

## What this series must not do

From `RFC 036 §7`, so no unit has to go and look:

- **No change to shipped behaviour.** Not one production pool value, not one
  route, not one screen. Find a production defect while measuring and you
  report it; you do not fix it here.
- **No new CI job and no new workflow.** The subject is the runs that exist.
- **No test-speed work.** Whether the suite is fast is a different question
  from whether its result can be trusted.
- **No new requirement and no new register entry.**
- **Do not assume the two flakes share a cause.** The RFC's `§1`(b) is the
  evidence they may not: the job that produced the pool timeout runs
  single-threaded.

## Working rules

1–16 carry over from series `079`'s README unchanged. Read them there; they
are not restated here, and the ones this series will lean on hardest are
**10** (*a harness that printed nothing is not a negative result*), **14** (*a
status line goes stale the moment the thing it describes moves*) and **15**
(*measure the claim you like as hard as the one you doubt*). A seventeenth
belongs to this series:

17. **A failure you cannot summon is not a failure you have understood.**
    Five green runs are not evidence of absence — they are evidence about
    five runs. Say which you have.

## Reporting

Per unit, one package directory under `.git-exclude/review-request/` with a
`README.md` as its entry point, as in series `079`. Name the real exit codes,
count with the runner rather than a grep, and append the commit and the
**job-level** CI result before relaying. **If your unit's finding is that
nothing reproduced, that is the report** — write it with the same care as a
fix, because the architect will act on it either way.
