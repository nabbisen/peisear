# Series 080 — A red run that names its cause

## Series 080 is closed, 2026-12-24 — start nothing here

**`PIN-001` is accepted** (`73e6cf7`, reviewed 2026-12-24, first round), and with it **this series is closed: five units — `FIX-001`–`FIX-004` and `PIN-001` — across `0.80.0` and `0.84.0`. Four were accepted at first review; `FIX-004` took three rounds.** *(Corrected the same day: this line first read “seven units, every one accepted first round”, which was wrong on both counts — counted from memory instead of from the table twenty lines below.)* **Do not start anything in this directory.** What remains in `0.84.0` is the architect's own half and the cut, which is exit criterion 7 and the owner's alone.

**What `PIN-001` found, so the next series does not re-measure it**: the pin is load-bearing on **2** of 45 lines — `peisear-storage --lib` under `postgres` and under `mariadb` — and the reason is not parallelism but **fixture isolation**: `dialect::postgres_tests` and `dialect::mariadb_tests` share one physical database via `DATABASE_URL` and insert fixed primary keys, where `CON-003`'s `connect_isolated_test_database` already exists one module over. The other 43 lines cost **1.9×–12.2×** (median ≈4.4×) and bought nothing a 20-run sample could see. **Whether the pin goes, and whatever `.github/`/`CONTRIBUTING.md` change that implies, is a later release under its own short RFC** — not this series, which `RFC 036 §7` bars from touching either.

**One item stays the architect's**: `register_keepalive_dispatch`'s `with_env_filter("debug")` and `install_debug_capture`'s own filter have to agree and nothing says so. One sentence, in the architect's half of `0.84.0`.

### Superseded — this was *read this first* on 2026-12-23

**`FIX-004` round 3 is accepted** (`d705020`, reviewed 2026-12-23, first round) — `§8.3`'s bar met on all four points, `§9.2`'s one-mechanism requirement met in the shape it named, and the `tracing-core` dependency gone. **Take `PIN-001` next, and read its `§5` first.** The ≈9% `FIX-003` measured on the `smoke` target is **out of the tree you will measure** — 410 unpinned runs across your batches and the architect's, 0 failures — which was the whole reason for the ordering.

**One item is the architect's, not yours, recorded so it is not lost**: `register_keepalive_dispatch`'s `with_env_filter("debug")` and `install_debug_capture`'s own `with_env_filter("debug")` have to agree, and nothing says so — widen the capture and the population floor would *not* catch what it then misses. One sentence, added in the architect's own half of `0.84.0`. **Do not touch it in `PIN-001`.**

### The order as it stood when the series reopened, 2026-12-22

**Take `FIX-004` round 3 first, then `PIN-001`.** Both were deferred out of
`0.80.0` by the owner on 2026-12-16 and neither was cancelled; `0.84.0`'s row
carries them, authorized 2026-12-22. The *do-not-start* markers below are
**lifted** — they are kept as written because they are the record of why
these units waited.

**Read the new sections before the old ones.** `FIX-004` `§9` and `PIN-001`
`§5` were added at the owner's philosophy check on 2026-12-22 and they
**correct the reason this series exists**:

- The architect's own review of `FIX-004` said the exposure *"is on the
  unpinned `--workspace` run, which is precisely the run `NFR-REL-004` is
  about."* **`.github/CONTRIBUTING.md` forbids that command in bold**
  (`DEC-007`), and the documented per-target block **carries the pin** on all
  39 default-backend invocations. CI's 38 pinned `peisear-web` targets and
  the guide's 38 are the same set, compared by script. **Do not repeat that
  reason in a report; it is false.**
- **The true reason is a measured tax.** Same tree, the runner's own
  `finished in`: `auth_boundary` 4.93s → 0.90s, `sprint_plan` 8.10s → 1.54s,
  `write_permission` 13.55s → 1.39s, `smoke` 6.55s → 1.40s — **4.7×–9.7×**,
  paid by every contributor and at every exit criterion 2.
- **Neither unit removes the pin.** `RFC 036 §7` bars `.github/` here, and the
  workflow and the contributor guide would have to move in one commit or the
  two diverge. That is a later release with its own RFC.

**`FIX-004` has a new requirement**: the file ends with **one** warming
mechanism, not two (`§9.2`). **`PIN-001` now has run counts** — 20 a target,
100 more wherever one fails — and must record a pinned/unpinned duration pair
and count pool-acquire timeouts in their own column (`§5.2`–`§5.4`).

**Nothing else in this series is open, and none of this is the cut**, which is
exit criterion 7 and the owner's alone.

**Governing RFC**, accepted by the owner 2026-12-12 on the document as
proposed, unamended:

- [`rfcs/accepted/036-a-red-run-that-names-its-cause.md`](../../accepted/036-a-red-run-that-names-its-cause.md)
  — `§3` is the fixture's contract, `§4` the rule every unit here works under,
  `§6` the only thing that may move `NFR-REL-004`, and `§7` what this series
  must not do.

**Release**: `0.80.0` (shipped) for `FIX-001`–`FIX-003`, and **`0.84.0`** for `FIX-004` round 3 and `PIN-001`, whose row was authorized 2026-12-22 — see the block at the top of this file, which is the live instruction. What follows in this paragraph is `0.80.0`'s own record. `0.80.0`, as its **first** authorized leg — the fixture-pool
timeout and the `smoke.rs` flake, authorized 2026-12-12. **A second leg was
authorized 2026-12-13** and is carried by series
[`081`](../081-a-secret-that-cannot-be-printed/README.md), governed by
`RFC 037`; **the two series share no file**, and `081` is where shipped
behaviour changes, because `RFC 036 §7` bars it here. **Nothing else in that row is
authorized, and none of this is the cut**, which is exit criterion 7 and the
owner's alone.

**Historical — this was *read this first* on 2026-12-16, and every release it queues has since shipped (`0.80.0` through `0.83.0`). Kept because it records why these two units waited; the live order is at the top of this file.** Series `082`, `083` and `084` (series numbers, not releases) are closed and
this series is the oldest thing still open. **`0.80.0` cannot cut until its
two legs close, and `0.81.0` — which carries a notification subsystem that
could not deliver at all until `084` fixed it — cannot cut before `0.80.0`.
This series is the queue.**

**The order across both of `0.80.0`'s legs**, since units in two series were
left open while three later series ran:

1. ~~**`RED-004`** (series `081`)~~ — **accepted and shipped in `0.80.0`**; it
   carried both of that release's cut-blockers.
2. ~~**`RED-003`** (series `081`)~~ — **accepted and shipped in `0.80.0`**.
3. **`FIX-004` round 3** — deferred out of `0.80.0` by the owner 2026-12-16
   (*"do not start it"*, as it then read); **reopened for `0.84.0` on
   2026-12-22 and it is first**. Rounds 1 and 2 shipped and stay. `0.80.0`
   closed having repaired the capture and not having closed the sibling's
   ≈2.3% residual.
4. **`PIN-001`** — deferred the same day, **reopened the same day**, and it
   goes **after** `FIX-004`, not beside it: `FIX-003` measured the `smoke`
   target failing ≈9% unpinned, so a table taken first measures a race the
   same release removes.

**Both units above are the release the owner authorized on 2026-12-22.** The
sentence that stood here until that day — *"so nothing in series `080` is
open"* — was true for six days and is kept as the record of the deferral.

**`FIX-001`, `FIX-002` and `FIX-003` are accepted (reviewed 2026-12-12 and
2026-12-13). Take `FIX-004` next**, and — as this sentence read until 2026-12-22 — *`PIN-001` beside it, they share no file*. **They share no file and `PIN-001` still goes after**: `FIX-004` round 3 removes the ≈9% the table would otherwise measure. **`FIX-004` is in round 3** — its `§8`, added 2026-12-14, carries a remedy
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
| [`FIX-004`](FIX-004-a-capture-that-means-something.md) | Repair the capture, verified against `FIX-003`'s reproduction | `FIX-003` | **Accepted** `d705020`, 2026-12-23, first round — rounds 1–2 before it (`be87555`, `43d5a88`). One dispatcher replaced two warm-ups, the `rebuild_interest_cache()` call and the `tracing-core` dependency; **410 unpinned runs, 0 failures** |
| [`PIN-001`](PIN-001-what-the-pin-is-buying.md) | Measure what `--test-threads=1` actually buys, so `NFR-REL-004` moves on evidence or does not move | `FIX-003`, met | **Accepted** `73e6cf7`, 2026-12-24, first round — 39 targets × 20 unpinned runs, 780 runs, 0 failures; **2 of 45 lines** fail unpinned, for fixture isolation rather than parallelism |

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
