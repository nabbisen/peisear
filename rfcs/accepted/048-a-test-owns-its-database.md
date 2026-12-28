# RFC 048: A test owns its database

**Status**: **Accepted** 2026-12-27 by the owner, *"Yes."* — to the
architect's recommendation that the rule's reader move out of `§5.3` and into
`§5.2`, so the rule arrives in the same commit as the check that reads it.
**Proposed 2026-12-26** by the architect on the owner's *"Your recommendation
is accepted."* **It supersedes `RFC 045`**, which has moved to
[`archive/`](../archive/045-a-database-nobody-resets.md) as **Superseded by
RFC 048** — see `§1` for why replacement rather than amendment, a choice that
was the architect's and was rejectable.

**Accepted three times; the first two were of text that then changed.** Each
of the first two acceptances came with the owner's *"verify carefully it
matches my fundamental philosophy"*, and each verification found false
statements in the document — six in all, every one a present-tense claim about
the repository carrying no citation. They are itemised in the two correction
notes below, and every statement corrected now cites `file:line`. Series
`089`'s README was repointed to this document in the same commit as the move,
because `entry_criterion_scan` resolves that series through the first link in
its README that lands under `rfcs/accepted/` and must not be left dangling for
even one commit.

**Both corrections were made while this document was in `proposed/`, and it
was returned for acceptance each time rather than moved.** Changing a
document's rule or its facts after acceptance is what `RFC 047` and `§1`
forbid, so neither round was applied on the way to `accepted/`. The two rounds
are recorded here because the reasoning is what transfers.

**First round, 2026-12-27 — three false statements and the rule itself.** `§2`
now names **one** design and enumerates the exceptions instead of offering two
as equals; **`§2.1` records that migrate-once is broken today by the tests
that still share**, where the accepted text asserted it was kept; `§4` states
that the leak figures were measured **with isolation already in place**;
`§5.1`'s proof must now distinguish a cleanup that survives an interrupted
run; `§5.3` gains a bound; and **`§7`'s census is corrected — `con005` is not
the only sharer.** The isolation unit was also renamed **`ISO-002` →
`OWN-001`**: `ISO-002` is already a unit of series `076`, with a live handoff
at `rfcs/handoffs/076-contention-answered-once/` and a review dated
2026-12-09, and reusing the id would have collided with both. `§9` records
what that collision has already cost once.

**Second round, 2026-12-27 — the title, the reader, and a bound that could not
fire.** The **title** still read *"or names its own rows"*, offering as equals
the two designs the first round had just stopped offering as equals — the
file name never did, and `rfcs/README.md` carried the stale form. **`§2`
claimed the rule already had a reader**: `test.yml` runs each backend `--lib`
line **once** (`:1284`, `:1780`), so the repeated run is something `§5.3` must
add, behind the unit `§8` permits to stop the release. **`§8`'s bar was
*"400-odd call sites"* against a real figure of 19**, so the clause that
guards the release could not fire; it is now stated against the contract
rather than a count. `§3`'s *~365* was the same error, one population earlier.
`§5.1` now answers the half of `RFC 042 §7`'s dismissal that matters — *the
leak is contributor-only* — rather than only its first three words.

**Third correction, 2026-12-28 — errata, after `OWN-001`: `§4`'s cost figure
is withdrawn.** It is the only change made to this document since acceptance;
it changes no unit, no decision and nothing anyone must do. The `+3s`/`+12s`
per-step figures were taken across two runs, and four runs of CI's own API now
show the same step varying **14s–48s on unchanged code**, with the stated
cache control inverted. `§5.3` takes over producing that number and must take
both arms inside one job. The adoption stands on correctness, size and `§3`.

**All six were present-tense claims about the repository that carried no
citation** — three in each round, counted by enumerating them rather than by
recollection, which is the same error one level up. Every corrected statement
now carries a `file:line`. That pattern is the architect's to fix, not this
document's.

## Summary

`RFC 045` found a real defect and fixed one third of it. Its central design
choice — fresh identifiers on a shared database, rather than a database per
test — **has now been measured and does not survive the measurement.**
`ISO-001` ran both designs: isolation closes all three races, costs **+3s and
+12s** per step on CI's own runner, and is **24 lines smaller** because it
deletes the guard `RFC 045` itself added.

This RFC adopts isolation, **pairs it with the cleanup fix without which
isolation makes local runs lie**, and unpins both backends.

## 1 — Why this supersedes rather than amends

`RFC 045` was amended in nine of its twenty sections after it was accepted,
which is the practice [`RFC 047`](../proposed/047-errata-not-scope.md) exists
to stop.
**Amending it a tenth time to reverse its own central choice would be that
practice at its worst.** The alternatives were to amend it, or to replace it.

Replacement is chosen because **one subject should have one live document**.
Amending would leave `RFC 045`'s `§3` arguing against the design its own `§5`
then mandates, and a reader would have to hold both. `RFC 000` already provides
Superseded for exactly this, and `archive/` keeps the reasoning legible — as it
already does for `RFC 046`.

**What this costs**: `RFC 045`'s pending re-acceptance becomes moot rather than
answered, and that should be stated plainly rather than quietly banked. The
owner asked for nothing of the sort; the architect judged that one current
document beats two, and **if he would rather re-accept `RFC 045` and have this
be an amendment instead, that is a one-line instruction and this document
rewrites accordingly.**

## 2 — The rule

**A test owns its database.**

Where it provably cannot, it writes only rows it alone names — and `§7`
censuses **every test that shares a database**, marking which of them are on
that branch, so the exceptions are **read rather than remembered**. **The
second form is a recorded exception, not a choice on offer.** The text
accepted 2026-12-26 stated the two as co-equal — *"either owns its database,
or writes only rows it alone names"* — which invites the
next test to take the branch `§3` of this document shows to be worse on every
one of the owner's criteria. One rule, one design, an enumerated exception
list.

It replaces `RFC 045 §2`'s *"a test that writes into a shared database gives
every row it creates a fresh identifier"* — which was not wrong, but was
stated as the only answer while `§2` of that document explicitly ruled out the
other: *"It is not 'use a database per test': that is a second, heavier answer
to the same question."* **`ISO-001` measured the heavier answer and it is the
lighter one.**

**The rule has no reader today, and `§5.2` is the unit that gives it one —
the same unit that starts enforcing the rule.** `test.yml` runs each backend
`--lib` line **once**: `:1284` under `postgres`, `:1780` under `mariadb`. So
nothing in CI currently distinguishes a test that owns its database from one
that depends on a database nobody reset. The reader is the **repeated run** —
the two lines run twice in the same job — and it costs nothing, because it
re-runs two steps that already exist. It proves either form of the rule,
because a test that depends on a database nobody reset fails the second run by
name.

**It is in `§5.2` because a rule and its reader must arrive together.** The
proposed text put it in `§5.3`, the **last** of three units, behind the unit
`§8` expressly permits to stop the release — so the rule could have been
accepted, and in force, with nothing reading it. That is the objection the
architect raised against
[`RFC 047`](../proposed/047-errata-not-scope.md) on 2026-12-27, and `RFC 041`'s
accepted rule says it in the project's own words: *a claim about this
repository is read by a check, or it is removed.* **The owner accepted the move
on 2026-12-27.** The earlier text had also asserted the repeated run in the
present tense, as something CI already does.

### 2.1 — Migrate once, and the two places it is broken

`RFC 045 §2.1`'s companion rule — *a test that shares a database migrates it
once* — **is absorbed, not deleted**. A test that owns its database migrates
only its own, so it is satisfied by construction.

**For the tests that still share it is broken today, and the accepted text
asserted the opposite.** `con005_transaction_seam_tests.rs:55` calls
`pool::migrate` on the shared database **once per test, seven tests, with no
guard**, and `pool::tests::migrate_reaches_version_26_from_a_fresh_database`
(`pool/tests.rs:490`) calls it an eighth time on that same database. Unpinned
— which is what `§5.3` does — those eight run concurrently.

**It has not failed, and there is a mechanism that explains why — a
backend-specific one.** `pool::migrate` is `sqlx::migrate!(…).run(pool)` with
no `set_locking(false)` anywhere in the workspace, so the migrator locks, and
**PostgreSQL's `pg_advisory_lock` is real**: the eight serialise. `con005` is
PostgreSQL-only (`lib.rs:67`), and after `OWN-001` **no MariaDB test shares a
database at all** — which is what makes this hold, because **MariaDB's
`GET_LOCK` is inert** (`RFC 045 §4.2`). `ISO-001` exercised exactly this
configuration: `peisear-storage --lib` green unpinned, twice consecutively,
76/76, with `con005`'s seven and `pool`'s three among them.

**So the rule stands, the exception is named, and `§5.3` carries the bound it
implies**: a MariaDB test that shares a database and migrates it would
deadlock, and none may be added.

## 3 — What `RFC 045 §3` got wrong

Recorded because the reasoning is what transfers, not the conclusion.

`§3` rejected a database per test with: *"Against 'I don't care initial cost so
much but do care about maintenance cost (continuous)' and 'less is more', a
fresh identifier is one edit with no recurring cost."* **Both halves were
backwards, and both quotes were the owner's own.**

- **A per-run `CREATE DATABASE` is a machine cost** — that is the *initial*
  cost he discounts. The **continuous** cost is the one that recurs for
  people: the discipline every future test in those modules must carry. **Only
  the rejected-in-favour design had one.**
- **"Less is more" counts mechanisms.** Isolation needs no once-guard, no
  identifier discipline, and no pin. The chosen design needed all three.
- The figure was **64 `CREATE DATABASE` per run; it was 37** — and was never
  compared against `peisear-web`'s harness, where **every test that spawns the
  app already pays one** under these same feature builds. No count is given
  because the comparison does not need one: this document previously carried
  *~365* here and *400-odd* in `§8`, two different unsourced figures for two
  different populations, both called *call sites*, and neither was.
- **Isolation was already this workspace's answer for these backends.**
  `pool.rs:390` and `:492` implement it; `peisear-web`'s harness,
  `peisear-notify` and four `peisear-storage` modules call it. **The two
  dialect modules were the holdouts, and `§3` called the holdout the
  precedent.**

## 4 — What was measured

Full figures in `ISO-001`'s report; cited, not restated, and in `RFC 045`'s
`§4.1`–`§4.3` for the earlier rounds.

- **Correctness**: both backends **green unpinned, twice consecutively against
  a server that was not recreated** — 76/76 and 62/62 — with **zero** `1062`,
  `1213`, `23505`, or panics. All three races closed at once.
- **Cost — withdrawn as not established, 2026-12-28, after `OWN-001`.** This
  bullet read *"the first such number in this work: PostgreSQL +3s (47→50),
  MariaDB +12s (35→47) per `--lib` step, pinned, two `workflow_dispatch` runs
  the same day"*, with a cache confound *"ruled out on review: `rust-cache`
  restored in 8–9s on all four jobs"*. **Neither the figure nor its control
  survives.** The same PostgreSQL `--lib` step, read from CI's own API across
  four runs on three commits that did not touch it, was **41s, 14s, 48s** — a
  3.4× spread with no code change — while `clippy` in the same job swung
  20s↔95s in the same two-mode pattern. A +3s effect cannot be read out of a
  band three times its own width. And the control is inverted: across those
  four runs the **8–9s cache restores are the slow runs** and the 20–33s
  restores are the fast ones, so equal restore time is not equal runner
  condition. **The adoption does not rest on this** — it rests on three closed
  races, −24 lines, and `§3`'s continuous-cost argument, none of which is
  affected. **`§5.3` now owns producing a cost figure, and must produce it
  inside a single job**, two arms on one container, because across-run
  comparison here cannot resolve anything smaller than about a minute. The
  architect's own **+79 s** figure for `CLN-001` is withdrawn on the same
  evidence.
- **Size**: **−24 lines**.
- **And the one the measurement did not cover**: isolated databases are **not
  cleaned up**. 32 leaked per `peisear-storage --lib` run on PostgreSQL, **64
  after two, zero cleaned** — `TestDatabase::drop` spawns a detached task and
  `#[tokio::test]` drops the runtime before it is polled. **Long documented**
  (`pool.rs:526-533`, `RFC 042 §7`, `ROADMAP.md:340` and `:2255`); the recorded
  figure was 6, on MariaDB. **Both figures were taken on `measure/iso-001`, so
  they are the numbers `OWN-001` produces, not today's** — `main`'s own figure
  was not measured, and stating one would be the error this series keeps
  recording.

## 5 — Units

**The order is forced by the measurement, not chosen.**

### 5.1 `CLN-001` — the cleanup actually runs. **First.**

`TestDatabase::drop` must drop the database it created. **This lands before
isolation, not after**, because adopting isolation moves 37 more tests onto
the leaking pattern and `ROADMAP.md:2255` records that leak **manufacturing
reds that are not there** — 56 leaked databases produced one false `1062`
where a fresh server gave 53 passed, 0 failed.

**The mechanism is the unit's to choose and to justify.** A cleanup that needs
no call-site changes is possible if `Drop` hands the work to a runtime that
outlives the test's. `RFC 042 §7` dismissed the fix — *"cleanup in an async
`Drop` is continuous cost for a cost CI does not pay"* — and **the half of
that this document owes an answer to is the second**: the leak is
contributor-only, because CI runs both servers as per-job service containers.
The answer is `ROADMAP.md:2255`, where exactly that harm landed on a
contributor's machine and was read as a code defect. The dismissal named no
mechanism, and is not binding here. **If the
chosen mechanism needs call-site changes, say so and stop** — that is a larger
unit than this one.

**Proof, in two parts.** A **completed** run against a persistent server
leaves **zero** `peisear_it_*` databases, counted on the server before and
after, on both backends. **And the unit must state what its mechanism does not
survive**: a cleanup that runs in `Drop` cannot survive a kill, a `Ctrl-C` or a
cancelled job, and this project has already had a job cancelled under it.
Either show that an **interrupted** run also leaves zero, or record the gap
plainly. The harm at `ROADMAP.md:2255` is accumulation *across* runs, so a
mechanism covering only orderly exits bounds it only for a contributor who
never interrupts a test — and that is discipline again, which is what `§3`
is about.

### 5.2 `OWN-001` — the two dialect modules own their databases

`measure/iso-001`'s change, re-done on `main`: each module's `migrated_pool()`
returns `(Pool, TestDatabase)` from `pool::connect_isolated_test_database()`,
following the existing callers. **`MIG-001`'s once-guard is deleted** — it was
correct for the design it served and that design is gone. **`seed_one_issue`
keeps its hand-written rows**: `'u'` and `'p'` are safe once no two tests share
a database, and `SED-001` step 2 is **cancelled, not deferred** (`§7`).

**And the rule's reader lands in this unit, not in `§5.3`.** Both backend
`--lib` lines run **twice in the same job** in `test.yml`, so the commit that
makes the rule true is the commit that starts checking it. It works with the
pin still in place, because the pin sets thread count while the reader turns
on the server not being reset between the two runs. **Proof**: the second run
green, and — on a deliberately planted test that reads a row it did not
create — the second run **red by name**, so the reader is shown to read
rather than assumed to.

**Not in this unit**: nothing in `.github/` **beyond that repeated run**, no
change to `connect_isolated_test_database` itself, and no row identifiers.

### 5.3 `PIN-002` — the flag leaves, both backends

Carried from `RFC 045 §5.2` **unshrunk**. The architect recommended on
2026-12-26 that MariaDB stay pinned because its deadlock looked unclosable
within the bans; **`ISO-001` closed it, so that recommendation is withdrawn and
both lines unpin.**

1. `--test-threads=1` leaves `test.yml` and `.github/CONTRIBUTING.md` **in one
   commit**, on `PIN-001`'s 43-of-45 evidence, which `0.84.0` proved identical
   across both files.
2. **Time the documented block unpinned, whole**, against the pinned figure,
   replacing the roadmap's 4.7×–9.7× extrapolation with a number — **and take
   both arms inside one job, on one container.** `§4` records why: the same
   `--lib` step varies 14s–48s across runs on unchanged code, so a figure
   compared across runs measures the runner and not the change.
3. **Record what unpinning does to the shared database.** It puts **eight
   unguarded, concurrent `pool::migrate` callers** on one PostgreSQL database
   (`§2.1`) — `con005`'s seven plus `pool/tests.rs:490`. That holds only
   because `pg_advisory_lock` is real and `con005` is PostgreSQL-only; **the
   same shape on MariaDB would deadlock**, its `GET_LOCK` being inert. Say so
   in the report, and carry *no MariaDB test shares a database* as a standing
   bound.

## 6 — Proof required

- `CLN-001`: zero leaked databases, counted on a persistent server, both
  backends.
- `OWN-001`: both modules green **unpinned, twice consecutively** on a server
  that is not recreated, with the `1062`/`1213`/`23505` census from each log;
  **and the repeated run in `test.yml` shown to read** — green on the real
  tree, red by name on a planted test that reads a row it did not create.
- `PIN-002`: the documented block timed unpinned against pinned, and the
  repeated run green.
- `fmt`, and **clippy for all three feature sets** — default, `postgres`,
  `mariadb` — each exit 0. The default line alone cannot lint these files;
  `dialect.rs` compiles both modules out.
- The per-target block for anything touched, per `DEC-007`.
- **Where every number was taken**, per run, with the dev machine's core count.
  `ISO-001` set the standard by splitting cost onto CI's runner and correctness
  onto the 32-core machine; keep it.

## 7 — What this does not do

- **It does not move the tests that share a database — and `con005` is not
  the only one.** The accepted text called it *"the remaining holdout"*; the
  verification found three more. The full census after `OWN-001`, under the
  `postgres` build, and it is **empty** under `mariadb`:

  | Test | Writes | Migrates the shared database | Against `§2` |
  | --- | --- | --- | --- |
  | `con005_transaction_seam_tests.rs`, 7 tests | yes, every row a fresh UUID | **yes, 7×, unguarded** | exception, named |
  | `pool/tests.rs:272` `connect_opens_a_real_connection…` | no, `SELECT 1` | no | conforms — writes nothing |
  | `pool/tests.rs:490` `migrate_reaches_version_26_from_a_fresh_database` | yes, `_sqlx_migrations` | **yes, 1×, unguarded** | **neither form** |
  | `pool/tests.rs:521` `postgres_current_timestamp_resolution…` | no | no | conforms — writes nothing |

  **The third conforms to neither form of `§2`**, and its name says *fresh*
  about a database that is not. Having it own its database is a three-line
  change that would make its name true for the first time — **and it is not in
  this release**: the unit list is three deep already and `§2.1` explains why
  it passes. Recorded as a holdout with its fix named, which is the least this
  document owes a rule it states.
- **It does not resume `SED-001` step 2.** That unit is **cancelled**: fresh
  identifiers answered a question isolation removes, and four of MariaDB's nine
  failures struck rows that already had fresh identity, so it would not have
  closed that race anyway.
- **It does not revisit `MIG-001`.** It shipped, it was correct, and `§5.2`
  deletes it. A unit that is deleted by a later design was not wasted — it is
  what made the third race visible.
- **It does not touch `pool::connect`'s product defaults**, any product path,
  or anything a user runs. **`0.86.0` remains the third consecutive release
  with nothing user-visible.**
- **It does not fix `sqlx`.** `RFC 045 §4.2`'s MariaDB lock defect is upstream
  and reporting it is **outward-facing and the owner's to decide**.
- **It adds no requirement** and does not touch the register.

## 8 — Bounds

**Three units, three commits, one series — `089`, continued, not replaced.**
One subject, one series; opening `090` would split the same subject in two.

**`§5.1` may stop the release — but not on the bar the earlier text set.** It
read *"if the cleanup cannot be made to run without touching 400-odd call
sites"*, and that figure was unsourced and wrong:
`connect_isolated_test_database` is called at **19 sites in 8 files**, and
`peisear-web`'s harness holds its handle in `TestApp`'s private
`_test_database` field (`tests/common/server.rs:58` and `:63`), so **no test
touches it**. Nineteen sites is not a larger piece of work than `0.86.0`, so
that bar could not be reached and the clause read as a safeguard while being
unable to fire.

**The real condition is the contract, not the count.** If the only cleanup
that works requires every *test* to act — making the handle something tests
hold and call rather than something the harness drops — then it is a larger
piece of work than `0.86.0`, and **isolation must not land without it** —
landing it alone trades *"the second run fails honestly"* for *"the second run
passes while the server accumulates databases that later manufacture a
failure"*, and the second lies. **Stopping
there is a success of this document, not a failure.**

**Nothing here authorizes** a force-push, a tag edit, a workflow change beyond
the single flag and the repeated run, or any change to repository settings,
which are the owner's.

## 9 — Unit ids are not unique, and that has already cost something

**Recorded here because this document nearly repeated it.** Unit ids in this
project are scoped to nothing: series `076` used `ISO-001`, `ISO-002` and
`ISO-003`, and this series reused **`ISO-001`** for a different unit three
weeks later. The architect's private review notes are keyed on the bare id, so
**the 2026-12-26 review almost certainly overwrote the 2026-12-09 one** —
`076`'s request package survives, both its siblings' notes are dated
2026-12-09, `ISO-002`'s note cites `ISO-001`'s findings throughout, and that
path now holds this series' text. It cannot be proved: those notes are outside
the repository and have no history. **Stated as near-certain, not as fact.**

`§5.2` was about to do it again, which is why it is now `OWN-001`. **`CLN-001`
and `PIN-002` were checked and are free**, as was `OWN-001`.

**No remedy is proposed here.** The review notes are the owner's and live
outside this repository, and nothing in `rfcs/handoffs/` is broken — the
handoff files sit under a series directory and so are already unique. **What
would fix it is a scope on the id or on the note's path, and both are the
owner's to choose**; this document's business is to stop adding to it.
