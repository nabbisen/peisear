# RFC 036: A red run that names its cause

**Status**: **Accepted** 2026-12-12 by the owner — "Accepted." — on the
document as proposed the same day, unamended. *Proposed 2026-12-12 by the
architect.*
*Its acceptance authorizes the two decisions in the Summary, the fixture's own
pool and failure contract in `§3`, the reproduction-before-repair rule in
`§4`, the refusals in `§7` — and it authorizes `§6`'s disposal of
`NFR-REL-004`, which is that the requirement moves only on evidence and
otherwise stays `Partial` with its reason restated.*
*This is **release-cycle entry criterion 1 for `0.80.0`**, now **met**, whose
first leg the owner authorized 2026-12-12. **Accepting this did not authorize
the rest of that row, and it is not the cut** (exit criterion 7).*
*The implementer may start when criterion 3 is met — handoffs under
`rfcs/handoffs/080-…/`, whose `README.md` must name this document's path as a
markdown link for `DOCS-011`'s `entry_criterion_scan` to pass.*

**Citation rule**: a bare `§x` is **this document's** section. A reference to
the requirements baseline is written `requirements.md §x` in full.

## Summary

**Two decisions, and the second is the one that matters.**

1. **A test fixture states its own resource limits and its own failure
   message.** Today every `peisear-web` integration test builds its database
   through `peisear_storage::pool::connect`, which is the **production**
   pool — `max_connections(8)`, `acquire_timeout(5s)` — and when that connect
   fails the test panics with a message that cannot distinguish a full `/tmp`
   from a slow runner from a genuine fault.
2. **A flake is reproduced before it is repaired**, and nothing is deleted,
   `#[ignore]`d, retried or quarantined to make a suite green. A retry is a
   silent correction with a nicer name, and this project's compliance register
   exists because silent corrections come back.

**What this RFC does not decide is as important.** It does not name a cause
for either flake, because neither has been measured to a cause. It does not
pick a pool number. It does not close `NFR-REL-004`. Those are the units'
work, and `§4` states what they must produce before any of it counts.

## 1. What was measured, and when

All of this was measured on 2026-12-12, at source, for this document.

**(a) The observed failure, read from the job's own log.** CI run
`48912503405`, attempt 1, job `peisear-web / sprint_plan`: three tests
panicked at `crates/peisear-web/tests/common/server.rs:96` with
*"connect test pool at /tmp/peisear-web-it-…: pool timed out while waiting
for an open connection"*, `30 passed; 3 failed` in 89.76s. The commit's entire
diff was one boolean in a renderer. Re-running that one job was green.

**(b) The flake fired on a single-threaded run.** That job's step is
`cargo test -p peisear-web --test sprint_plan -- --test-threads=1`
(`.github/workflows/test.yml:1020`). **So it is not a consequence of test
parallelism, and the pin does not prevent it.** The `0.80.0` row's first
draft said the three subjects below were "one subject"; this measurement is
why that sentence was corrected within hours of being written, and it is
recorded here rather than quietly fixed.

**(c) The fixture runs on production's pool.** `TestApp::spawn` calls
`pool::connect`, and the SQLite branch sets `max_connections(8)` and
`acquire_timeout(Duration::from_secs(5))`
(`crates/peisear-storage/src/pool.rs:171`). The PostgreSQL branch deliberately
keeps sqlx's defaults, whose acquire timeout is **30 seconds** — six times
more patient than the one every SQLite test runs under.

**(d) The fixture already knows it has an undiagnosable failure.**
`tests/common/server.rs` comments, about its own `/tmp` database: *"a `500`
from any one of the ~34 integration-test files using `TestApp::spawn` can mean
`/tmp` filled, not a broken lock"*. The failure in (a) is the same shape one
line later: a panic whose text names a symptom and no cause.

**(e) The second flake has never been reproduced by its reporter's reviewer.**
`smoke.rs`'s `a_distinctive_password_never_reaches_storage_or_logs` was named
in every review package of series `079` and fired once on a dev-team
`--workspace --locked` run. The architect has run that target in isolation at
default parallelism three times (`24 passed` each) and the full workspace
suite twice on 2026-12-12 (exit 0, 60 `ok` blocks). **Its mechanism is not
established.**

**(f) What the pin actually covers.** `.github/workflows/test.yml` has **72**
non-comment lines mentioning `cargo test`; **45** carry `--test-threads=1`.
Of the 27 that do not, 21 are `--list` or error-message lines and **6** are
genuine runs, all lib or unit targets that spawn no server.
`NFR-REL-004`'s own note says *41 run lines* — stale, and the third instance
in one release cycle of a derived count written into prose, after both halves
of `requirements.md §10.25`.

## 2. Why this is a design question and not a maintenance chore

Exit criterion 2 is the release gate this project records as *"the one that
has historically failed… a gate, not an aspiration."* A gate that can be red
for a reason nobody can name, and green for a reason nobody can reproduce, is
not a gate — it is a coin with a long memory. Both halves of that sentence are
design properties of the **fixture**, not of the tests that use it:

- A fixture that borrows production's limits inherits decisions taken for a
  different purpose. `max_connections(8)` was chosen for a 5–30-user
  single-node deployment; a test process is neither.
- A fixture that panics without naming what it could not do makes every
  consumer of that panic guess, and ~34 files consume this one.

This is the owner's second axis — *not to be confused or misunderstand* —
applied to the person reading a red CI job, and his third — *maintenance cost*
— applied to every future round that has to re-derive the same guess.

## 3. The decision: the fixture owns its pool and its message

**A test fixture configures its own pool, in the test support layer, with its
values written down beside the reason for them.** It does not call the
production constructor and inherit numbers chosen for an operator's machine.
`pool::connect` keeps its production values unchanged — this RFC proposes **no
change to shipped behaviour**.

**And the fixture's failure names its cause.** When the fixture cannot build
its database, the panic carries what a reader needs to tell the cases apart:
the path, the configured acquire timeout, and the free space on the
filesystem that path is on. A fixture failure is a developer-facing message,
and the same rule this product applies to its own users applies to it.

**What this deliberately leaves to the unit**: the numbers. This RFC does not
say the timeout should be 30 seconds, or 60, or that the connection ceiling
should move at all. A number without a measurement behind it is what `§1`(c)
already criticises.

## 4. Reproduction before repair

**No flake is reported fixed until it has been made to fail on demand.** The
unit that cannot summon one says so plainly and the requirement stays open;
it does not change a number and declare the matter closed because CI happened
to be green afterwards.

Acceptable reproductions, in order of preference: a harness that fails
deterministically; a mechanism demonstrated by planting the condition (the
discipline series `078` and `079` already use); or a documented environment
in which the failure occurs at a stated rate, with the rate measured rather
than described.

**And nothing is deleted, `#[ignore]`d, retried or quarantined to make a
suite green.** If a test must be serialised against its siblings, that is a
property of the test and belongs **in the test**, not in the command line of
whoever runs it.

## 5. Requirements

**None new.** This RFC proposes no requirement. Everything it decides is
either test-support design (`§3`) or a working rule for the units (`§4`), and
`requirements.md` is not where a project records how it debugs itself.

`NFR-REL-004` already exists and already states the open question; `§6` says
what may move it.

## 6. What may close `NFR-REL-004`, and what may not

The entry is `Partial` because the suite passes single-threaded and a
developer running plain `cargo test` does not reproduce the gate's run.

**It moves to `Implemented` only if** the command a reader is told to run and
the command CI runs are the same command, and that command has been green
without a pin. **It stays `Partial` otherwise**, with its reason restated and
its stale *41* corrected to a figure derived by the instrument rather than
written into prose.

**What may not close it**: a run of the pinned command, however many times.
**And not a count of consecutive green runs either** — this project had a
*"three consecutive `cargo test --workspace` runs"* gate, retired it, and
then carried the retired sentence in its own specification as a present-tense
claim until a grep found it — the retirement and that consequence are both
recorded in `requirements.md §10.43`, which audited the rule because **its
stated reason had never been measured**. A
repetition rule is a cost every release pays forever to buy a probability
nobody has measured; if a unit wants one, it must measure what it buys first.

## 7. What this does not do

- **No change to shipped behaviour.** Not one production pool value, not one
  route, not one screen. If a unit finds a production defect while measuring,
  it reports it and does not fix it here.
- **No new CI job**, and no new workflow. The subject is the runs that exist.
- **No test speed work.** Whether the suite is fast is a different question
  from whether its result can be trusted, and mixing them is how the second
  loses.
- **No new requirement, and no new register entry** — nothing here is a
  compliance gap against a shipped promise.
- **It does not claim the two flakes share a cause.** `§1`(b) is the evidence
  that they may not, and a unit that assumes otherwise will measure the wrong
  thing.

## 8. Bounds

- Everything in `§1` is one measurement each, on 2026-12-12, except (e),
  which is five runs that did **not** reproduce a failure — the weakest kind
  of evidence there is, and stated as such.
- The leads in `§1`(c) and (d) are leads. Neither has been shown to produce
  the failure in (a), and this document would be wrong to call either a cause.
- `§6`'s disposal binds the architect at the next cut as much as the units:
  if the evidence does not arrive, the entry does not move, and *"it felt
  better this release"* is not evidence.
