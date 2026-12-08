# Series 075 — the backend an operator cannot find

**Governing RFCs.**
[`rfcs/accepted/028-a-third-database-and-the-truth-about-the-second.md`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md)
— whose `§7` recommends this release in its own words: *"this RFC proposes the
schema and implementation leg for `0.75.0` and recommends the conformance leg,
the install path and the documentation as a separate release."* And
[`rfcs/accepted/030-the-population-no-one-has-to-remember.md`](../../accepted/030-the-population-no-one-has-to-remember.md)
— which decides how the population CI runs is determined, for every backend.

**Release.** `0.77.0`, authorized 2026-12-05 (the row, not the cut).

## What this series is for

MariaDB's storage layer shipped at `0.75.0` (`MDB-001`): `migrations-mariadb/`
with 24 migrations, a third implementation of `dialect.rs`'s 6-item surface,
and a CI job against a real `mariadb:11`. **Measured 2026-12-05: `mariadb`
appears 0 times in `install.md`, `first-run.md` and `README.md`.** A backend
exists that nobody can choose.

`RFC 021` `§3` says when a configuration may be called *supported*, in four
conditions. Two are unmet for MariaDB — condition 1 (reachable from
getting-started) and condition 3 (CI exercises it on the same population as
the default). This series meets both, and `RFC 030` decides condition 3's
mechanism so that meeting it does not double the hand-written list.

**One thing is already right and must stay right**: `mariadb` appears 0 times
across all 9 pages of `docs/operations/`. That is `RFC 021` `§3`'s negative
half being respected — operations documentation may not exist for a
configuration that fails the rule. **No unit here writes an operations page.**
Once the four conditions are met, one *may* be written; that is a later
decision, and an operations page is a stronger promise than an install page
because the reader meets it already believing they are running the thing.

## Units

| Unit | What | Status |
|---|---|---|
| [`SUP-006`](SUP-006-the-population-no-one-has-to-remember.md) | `RFC 030` `§3`: derive the test population, on both non-default backends | **Accepted 2026-12-06.** One minor correction asked (two new undated `35-target` figures in comments). It did what it was told; what it told us is that the leg is wider than this unit — see `MDB-003` |
| [`MDB-003`](MDB-003-the-harness-that-cannot-reach-the-third-backend.md) | The conformance leg's missing half: a `mariadb` body for `TestApp::spawn` | **Accepted 2026-12-06.** The suite now reaches MariaDB: **20 of 35 pass**, and the 15 failures reduce to five named causes |
| [`MDB-004`](MDB-004-the-harness-speaks-two-dialects-of-three.md) | The test layer's own dialect gaps (Findings C, D, E) — first, so every remaining red target is a product defect | **Accepted 2026-12-06.** 21 of 35 pass. Found Finding F (a production trigger that never fires) and Finding G (two more reused placeholders). |
| [`MDB-006`](MDB-006-the-trigger-that-fires-only-when-it-is-first.md) | Two MariaDB triggers that fire only when their guarded column is the first assignment in the `SET` list — one has never fired in production | **Accepted 2026-12-07.** Fix verified against a real server. 22 of 35 pass. |
| [`MDB-005`](MDB-005-seven-places-the-product-speaks-the-wrong-sql.md) | Seven production call sites emitting SQL MariaDB rejects (Findings A, B) | **Accepted 2026-12-07.** 31 of 35 pass. Found a third placeholder shape (out-of-order, binds silently wrong) and widened `MDB-007` to three targets. |
| [`MDB-007`](MDB-007-the-conflict-answered-as-a-server-error.md) | MariaDB answers a losing concurrent write a `500` instead of the conflict `CON-005` guarantees — error `1020` is translated nowhere | **Accepted 2026-12-07.** 35 of 35. Found the defect was not confined to the locking read, against this handoff's own framing. |
| [`MDB-002`](MDB-002-the-door-that-does-not-exist.md) | `RFC 021` `§3` conditions 1, 2 and 4 for MariaDB | **Accepted 2026-12-07.** Conditions 1, 2 and 4 met; `--features mariadb` verified published since `0.75.0`. |
| [`MDB-008`](MDB-008-the-basis-that-is-not-the-oldest.md) | A MariaDB defect five units called a flake: the staleness basis names the wrong issue about one request in five | **Accepted 2026-12-07** (`1be5c74`). Root cause confirmed independently; the fix is deterministic, not merely green. |
| [`MDB-009`](MDB-009-the-trigger-this-release-fired.md) | `backup.md` and the register owe MariaDB the section and entry `NFR-CMP-004`'s own trigger names, which `MDB-002` fired — **and a CI step that proves that section's own commands against a real server**, which is item 5 and the reason the unit was re-scoped | **Accepted 2026-12-08** (`61dc38d`). All three required edits verified, and the dev team re-proved item 5 itself under working rule 9 — green, then planted red (`ERROR 1146`, exit 1) — rather than resting on the architect's proof of the drafted commands. It also corrected the architect: the runner image is `ubuntu-26.04` and CI's client `1:11.8.6`, not the 24.04/`10.11.14` the review asserted. |
| [`MDB-010`](MDB-010-the-install-path-nobody-walked.md) | `NFR-REL-011`: the MariaDB install path this release documented, walked by a job | **Accepted 2026-12-08** — `ddfd1a9`, CI run `48023151237`, 52 of 52 jobs `attempt=1`, `register: 303` and `authenticated /projects: 200` in the job's own log |

**`main` is green, and as of `MDB-008` green by construction rather than by
luck.** Run `47755030893` (`1be5c74`): **52 of 52 jobs `success`, `attempt=1`**,
the MariaDB real-server job included. The run immediately before it,
`47738451794` (`70188dc`), failed on `attempt=1` — and its own log names
`staleness_basis_is_exactly_the_oldest_in_flight_issue`, the defect `MDB-008`
then fixed. The red gate that stood from `SUP-006` to `MDB-008` has done its
job and is closed.

`SUP-006` made the MariaDB job attempt all 35 targets, on the population
derived from `cargo metadata` rather than a hand-written list. What that
found, each figure read from the run's own job log rather than its label:

| after | failing | what closed |
|---|---|---|
| `MDB-003` | 15 of 35 | the targets compile at all for the first time |
| `MDB-004` | 14 of 35 | the test layer's own dialect gaps |
| `MDB-006` | 13 of 35 | two triggers that had never fired on this backend |
| `MDB-005` | 4 of 35 | five `ON CONFLICT` upserts, two `ESCAPE` clauses, three placeholder sites |
| `MDB-007` | **0 of 35** | error `1020` answering a losing concurrent write a `500` |
| `MDB-008` | **0 of 35, and no longer intermittently** | a staleness basis that named the wrong issue about one request in five |

**Eleven pre-existing production defects, every one shipped at `0.75.0` and
invisible until the population ran.** That is `RFC 021` `§3`'s condition 3 --
*"CI exercises it on the same population it exercises the default on, not a
subset chosen by hand"* -- earning itself, and the reason the condition is
worded that way.

`basis_route`'s `staleness_basis_is_exactly_the_oldest_in_flight_issue` was
disclosed as an intermittent flake by four units in a row and owned by none.
It was never a flake. Bare `NOW()` truncates to the whole second and
`TIMESTAMPDIFF(SECOND, …)` truncates its result again, so two issues created
1.1 s apart computed **the same** `age_days`, and a tie in a query with no
`ORDER BY` let scan order name the basis. `MDB-008` closed it, and the lesson
is the one `ensure_distinct_timestamp`'s own doc comment now carries: a
disclosure repeated by five units is not a measurement.

**`MDB-009` closed the series, and it grew before it was authorized.** As
first written it asked for a `backup.md` MariaDB section and the `NFR-CMP-008`
register entry. That is the same pair PostgreSQL's own round produced — and
`test.yml` then gained a step named *"backup.md's own PostgreSQL commands,
proved against a real server"* (`CON-004`, `RFC 018` P4), because prose nothing
runs is not a procedure an operator can rely on. So the unit took the MariaDB
equivalent, and its first round shipped a page documenting `-p"<password>"`
while that step deliberately used `MYSQL_PWD` instead — **the document and its
own proof disagreeing, which is the defect class the step exists to prevent**.
The page now documents what CI runs.

**All ten units of this series are accepted, and nothing in it is open.**
`MDB-010` closed the gap the release candidate found, so every install path
`install.md` offers is now walked by a job and `NFR-REL-011` is true again. The conformance leg is complete — the
derived population is green on MariaDB and `RFC 021` `§3`'s four conditions are
met. What reopened the series is the release candidate's own exit-criterion-3
sweep, not a defect: `MDB-002` documented an install path, and `NFR-REL-011`
requires every documented path to be walked by a job reaching an authenticated
session. Nothing walks the MariaDB one. **`MDB-010`** is that job, and it is the
architect's own gap — `MDB-002` was accepted without it.


**The order is a constraint, not a preference.** `MDB-002` writes the sentence
that says MariaDB can be run. That sentence is false until condition 3 is
actually met, so it lands after `SUP-006`, not beside it. If `SUP-006` finds
defects that cannot be fixed in this release, `MDB-002` does not ship a
weakened claim — it ships nothing, and the series reports why.

## Working rules

These are the rules this project has paid for. Each one is here because
ignoring it cost a round.

1. **Expect new red, and report it rather than absorbing it.** The conformance
   leg is the first time `peisear-web`'s 35 integration suites meet MariaDB.
   The release was scoped in the expectation that this finds real dialect
   defects — that is its purpose. A defect you find is a finding to report,
   not a licence to widen the unit. `RFC 028` `§5` lists six things its own
   first act had to verify; this leg is the same shape one layer up.
2. **Plant the defect by copying files. Never `git checkout --`, `git stash`,
   or `git restore` a tree you do not solely own.** This happened in this
   project twice: a `git stash` over 19 uncommitted amendments, and a
   `git checkout --` on two shared changelog files during `DOCS-010` (series
   `074`) — **corrected 2026-12-06: this document first attributed the second
   to `MDB-001`, which touched no changelog file at all. The dev team reported
   the misattribution against its own disclosure rather than let it stand.**
   Rebuild the
   binary the check actually reads, or use `git worktree add` for a clean-tree
   baseline.
3. **Editing a gate means running that gate.** `SUP-006` edits
   `.github/workflows/test.yml`, which *is* a gate — reading the other call
   sites is not running it. A change to that file is not verified until CI has
   run it.
4. **Count with the runner, never with a grep.** `grep -c` counts lines, not
   occurrences. `cargo test --list` alone is not enough. And never count your
   own output by arithmetic — `wc -l` the artefact before writing the number.
5. **An empty result is a fact about your filter.** A path that does not exist,
   a pattern that does not match, a tool that is not installed: all three
   produced blank output in this round's own scoping and none of them was a
   fact about the product. Before reporting zero, prove the query works.
6. **Do not write a count into prose.** This is `RFC 030` `§1`'s direct lesson:
   the comment describing the 35-selector list says *"34"* and, four lines
   later, *"33"*. The list stayed correct and its description rotted twice.
   Where a figure must appear, derive it at run time — `SUP-006` deletes those
   sentences rather than correcting them.
7. **A check may not decide what a person decides**, and **a new check states
   its own limits** in its own doc comment. `RFC 030` adds no check at all;
   if you find yourself writing one, you have left the unit.
8. **What the RFCs decline, stays declined.** `RFC 030`'s acceptance confirms
   its `§4`: `peisear-notify` remains an open condition 3 gap that this
   release does **not** close, and **no new check goes in `crates/`**. Neither
   is an oversight to helpfully fix.

9. **A real server is still reachable when Podman looks broken, and no `sudo`
   is needed.** Two host conditions now break the default path: the Podman
   store is pinned to `overlay`, which refuses btrfs (*"kernel does not support
   overlay fs"*), and `/dev/net/tun` exists while its module is unloaded, so
   rootless networking dies with *"Failed to open() /dev/net/tun"*. Neither is
   this project's and neither needs a privilege you do not have. Work around
   both: an **isolated store** (`--root`/`--runroot` under the scratch
   directory with `--storage-driver=vfs`, which also needs `podman unshare rm`
   to clean up, since the files are userns-mapped) and **`--network=host`**
   with the server's own `--port=<n>`, which needs no tap device at all. A
   client in a *second* `--network=host` container reproduces CI's own
   topology, where client and server sit in different namespaces.
   **`MDB-009` stalled on this and should not have**: the architect hit the
   identical wall during `MDB-008`'s review the day before, solved it, and
   wrote the solution into a reply rather than into this file. Working rules
   reach you only through this document — that is the whole reason it exists.

10. **Five files in the working tree are the architect's prepared release
    commit. Do not commit them.** `Cargo.toml` (at `0.77.0`), `Cargo.lock`,
    `CHANGELOG.md`, and both files under `docs/specification/`. They are
    `0.77.0`'s release commit, prepared and deliberately uncommitted until the
    owner approves the cut at exit criterion 7, which is why the working tree's
    version reads a release that does not exist yet. `MDB-010` touches
    `.github/workflows/test.yml` and nothing else, so there is no overlap —
    stage your own files by name rather than with `git add -A`, and if `git
    status` surprises you, say so rather than resolving it. A copy is held
    outside the repository, so nothing is lost if they are disturbed, but a
    version bump committed ahead of its tag is the *"candidate is not
    released"* defect this project has already paid for twice.


## Reporting

One review-request package per unit, each its own directory with a `README.md`
as its entry point. Name the measurement and its method, not just the result:
what you ran, over what population, and what you did not check.
