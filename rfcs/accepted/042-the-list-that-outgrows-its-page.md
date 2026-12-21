# RFC 042: The list that outgrows its page

**Status**: **Accepted** 2026-12-20 by the owner, *"Accepted."*, proposed the
same day and **unamended** — the third RFC in a row accepted as written, and
the second where the verification he ordered had already reversed its author's
own answers before it was published. **Five, this time.**
*Proposed 2026-12-20 by the architect, from a candidate the architect himself
carried wrongly: the owner authorized `0.82.0`'s row the same day with the
instruction to verify each item against his fundamental philosophy, and that
verification reversed five things in the proposed scope — **all five the
architect's own** (`§3`). This RFC is written on the corrected basis.*
*Its acceptance authorizes the rule in `§2`, the measurement in `§4`, and the
two corrections in `§5`. It authorizes **no pagination implementation**, no
new check, no specification amendment, and no change to any user-visible
surface — `§7`.*
*Implemented by series [`086`](../handoffs/086-the-list-that-outgrows-its-page/README.md),
which could not exist until this moment: `entry_criterion_scan` reads the
owner's rule of 2026-11-26 — a series directory may not exist until its
`README.md` names an RFC under `rfcs/accepted/` — and **it failed on this
RFC's own author the moment he created the directory early**, which is the
rule working.*
*`0.82.0`'s first and only leg.*

## Summary

**Twenty-three of this project's thirty-six list reads have no `LIMIT`, and
the architect's first answer was to add one to the one he happened to
notice.** That answer was wrong twice over: it named the wrong unit — one
issue's comments grow more slowly than almost anything else on the list —
and the fix itself would have **silently hidden a user's own content**, which
is the one outcome the owner's second principle forbids outright. This RFC
states the rule that refuses that fix, and then **measures before it
decides** rather than deciding from the schema.

## 1 — What was found, measured rather than carried

**1.1 — The unbounded reads are a class, not an instance.** Of the **36**
`pub async fn` reads in `peisear-storage` that call `fetch_all`, **23 carry
no `LIMIT`** — among them `issues::list_in_project`, `teams::members_of_team`
and `sprints::backlog_for_team`, not only `issue_comments::list_for_issue`.
**Measured 2026-12-20 by parsing the crate**, not by grepping for the word.

**1.2 — One surface paginates, and its own fetch grows with page depth.**
`search.rs` is the only handler with page arithmetic; every other `page` in
`handlers/` is a function named `page`. And search's bound is
`fetch_limit = page * RESULTS_PER_PAGE + 1` with `.skip(offset)` applied in
memory, so **paging deeper fetches more rows, not the same number**.

**1.3 — The project already declares the scale this should be judged at.**
`NFR-PERF-001` (P1, `Implemented`): *teams of roughly 5–30 users on a single
node with SQLite*. No requirement promises pagination anywhere, and none
promises a bounded read.

**1.4 — Nothing has been measured about any of it.** Not one row count, not
one rendered page, not one timing. **The candidate that reached the owner
was built entirely from reading code**, which working rule 18 says is a
hypothesis.

## 2 — The rule

> **A list a user can grow is paginated or rendered whole — and it is never
> silently cut. Which one a surface is, is decided once, where decisions are
> recorded.**

**The load-bearing half is *never silently cut*.** A `LIMIT` with no
interface for the remainder does not make a page faster so much as make it
**wrong**: the reader sees a complete-looking list that is not complete, and
cannot tell. That is *"users not to be confused or misunderstand"* read
literally, and it is why the obvious fix is refused rather than scheduled.

**The second half is a boundary, not a promise.** It says the decision lives
where decisions live — in an accepted RFC, once — **not** in a sentence added
to a specification for every read, which is `§3`.

## 3 — What the verification reversed, all five of them the architect's

| Proposed | Why it failed the philosophy | Corrected |
|---|---|---|
| *"paginated **or declared whole at `NFR-PERF-001`'s scale**"*, the declaration to live in `external-design.md` | **It manufactures a claim nobody reads.** Nothing reads *"this list renders every issue"*; every new read needs its own; it goes stale when one changes — **the `Amended` field's exact failure mode, deleted in `RFC 041` one day earlier.** 23 new unchecked claims, one release after removing 50 | The rule carries no declaration. Nothing is written anywhere until a measurement shows a user-visible bound worth stating |
| *"the realistic row count at 5–30 users after one, three and five years"* | **36 projections with no instrument** — the shape of `0.73.0`'s invented ranking criterion, and against working rule 18 | A seeded ladder, **rendered** and timed (`§4`) |
| *"answer the rule for the largest growing read, `issues::list_in_project`"* | The architect ranked it **by intuition** — *"a project grows faster than one issue's comments"* — and would have written that ranking into the plan, pre-deciding what the measurement exists to find | No read is named before the measurement ranks them |
| A unit writing *"rendered whole and declared so, or owed pagination"* **into `external-design.md`** | **A design decision and a specification amendment handed to a unit.** That is the architect's, and the scope blurred the project's own division of labour | The unit measures and reports; this RFC decides; the owner accepts. That unit is **struck**, taking the release from four units to three |
| A unit fixing two stray `**` in `ROADMAP.md` | **That file is the architect's**, and one marker sits in a cell he compressed the day before. It also made a two-subject unit | The architect's, fixed by **rendering** through the pinned `mdbook 0.5.4` with code spans stripped — the instrument the finding used, not the `**`-counting that had already misled him once that day |

**The pattern across all five is one pattern**: each answered a question with
something *written* or *inferred* where the philosophy asks for something
*removed* or *measured*.

## 4 — The measurement, and its instrument

`BND-001` does two things and **changes no code**.

**(a) Classify all 36 reads by what grows them** — domain-bounded (a team's
members, a user's notification preferences, the fixed set of notification
kinds) or user-grown (issues in a project, comments on an issue, a team's
backlog). The classification is the deliverable; the count is already known
and is not the question.

**(b) For the user-grown reads, measure a ladder.** Seed a real database at
**100 / 1,000 / 10,000 rows**, **render** the surface, and report for each
rung: rows returned, response bytes, wall time, and whether the page is
usable at that rung. **Render it — do not reason about it from the query.**
Ask the renderer, not the schema; this project has learned that twice.

**The question the ladder answers** is a single one: *is any surface already
past `NFR-PERF-001`'s declared scale, or does the declared scale cover
everything the product does today?* **Either answer is a result.** If nothing
is past it, that is this release's finding and the changelog will say so
plainly rather than inflating it.

## 5 — Two corrections that stand on their own

**5.1 — `sprints::assign_issue` refuses in the wrong order.** Of the **six**
handlers gating on `can_write()`, it is the only one returning a
*resource-state* `Validation` before authorizing. **It is not a leak**:
`projects::find_accessible` (`projects.rs:89`) requires ownership of a
personal project or team membership and returns `NotFound` otherwise, so the
actor already holds read access and the facts disclosed are on their issue
page anyway — **verified at source, because had that query gated existence
only this would have been a security fix.** What it is: a read-only member is
told *"sub-issues follow the parent's sprint — change the parent's sprint"*,
**advice for something they also may not do.** The personal-project
validation stays ahead of `role_for`, because a personal project has no team
role to read.

**5.2 — A test claims two sessions the product cannot guarantee.**
`smoke.rs:319`'s doc comment reads *"Two independent sessions for the same
account (simulating two devices), captured separately"*. `jwt::issue` builds
`iat` in whole seconds, so two logins inside one second produce an identical
token — **by accepted design** (`RFC 024 §4.5`: no per-device `jti`). So
**what that test proves depends on whether the run straddles a second
boundary**. The remedy is the one `PWD-002` already applied to its sibling: a
name and a comment that state what the test does establish.

## 6 — Proof required

- `BND-001`: the ladder's numbers, each reproducible from a named command,
  with the seeding script in the review package. **A rung that was not run is
  reported as not run.**
- `CLR-001`: one new test for the read-only member's `Forbidden`, and
  evidence that `cannot_assign_sprint_directly_to_sub_issue` still passes
  unchanged — it acts as a writer, so the reorder must not touch it.
- `CLR-002`: the renamed test passing, and the old name absent from the tree
  **and from `requirements.md`'s `*Acceptance*` fields**, which cite test
  names.
- Every unit: `fmt`, `clippy --workspace --all-targets -- -D warnings`, and
  the full suite at `--test-threads=1`.

## 7 — What this RFC does not do

- **It implements no pagination.** Not for comments, not for issues. If the
  ladder shows a surface past the declared scale, that is a product row for
  the owner to authorize — with an interface designed for it — not a `LIMIT`
  added at a cut.
- **It adds no check.** `RFC 029 §3.2` declined one for this file's sibling
  and `RFC 041` declined two more; a rule that is applied when a read is
  written costs nothing continuous.
- **It amends no specification.** If `§4` shows something a user should be
  told, that amendment is proposed afterwards, measured.
- **It does not touch sessions.** `§5.2` is a test's name and comment. A
  per-device `jti` remains `RFC 024 §4.5`'s deferred question.
- **It does not rework `TestDatabase`.** The leak is real and
  contributor-only — CI runs both servers as per-job service containers — and
  cleanup in an async `Drop` is continuous cost for a cost CI does not pay.

## 8 — Bounds

**Nothing here is urgent.** No instance is a live exploit, a failing gate, or
a user-visible defect: the one user-visible item, `§5.1`, is a confusing
refusal shown to a member who is correctly refused. **If the owner schedules
a product subject ahead of this leg, this series waits rather than racing
it** — and if `§4`'s ladder finds a surface already past the declared scale,
**that becomes the product subject** and this RFC's own remainder waits
behind it.

---

## Appendix — the measurement, as it was taken

**Added 2026-12-21 at the `0.82.0` cut. The design text above is unamended.**
This appendix exists because `§6` required a ladder and **the numbers it
produced existed nowhere a reader could see them** — they were in a review
package that stays private, and the architect had accepted the unit without
noticing that the measurement its own release is named for was unpublished.
It is published here rather than in `ROADMAP.md` because an RFC is a dated
record of what was true when it was taken, and a plan is not.

**Method.** `peisear-storage`'s 16 production source files were parsed for
`fetch_all` call sites: **36** reachable through a route, classified as
*domain-bounded* (cost tied to something the product already bounds, such as
team size or a day window), *user-grown* (no cap, grows with a user's own
data), *undetermined*, or *not a list a user reads* (write paths and
background jobs). Each user-grown read was then driven through its **real
route**, with a seeded database, and the **rendered response measured** —
bytes and wall time — rather than reasoned about. Thirteen routes were
measured plus one flat control. The data was seeded by `seed_bnd001.rs`,
reproduced by `reproduce.sh`, both in the measuring unit's own package.

### Round 1 — nine routes at three scales

| | Route | 100 rows | 1,000 rows | 10,000 rows |
|---|---|---|---|---|
| **A** `issue_comments::list_for_issue` | `GET /projects/{id}/issues/{id}` | 72 KB, 2–24 ms | 630 KB, 5–30 ms | **6.2 MB, 60–310 ms** |
| **B** `issues::list_in_project` | `GET /projects/{id}` | 157 KB, 2–5 ms | 1.4 MB, 11–30 ms | **14.2 MB, 128–226 ms** |
| **C** `issues::list_sub_issues_of` | `GET /projects/{id}/issues/{parent_id}` | 45 KB, 1–3 ms | 364 KB, 6–29 ms | **3.6 MB, 56–143 ms** |
| **D** `issues::list_all_in_project` (+ `project_health::for_project`) | `GET /projects/{id}/health/activity/basis` | 32 KB, <2 ms | 274 KB, 10–29 ms | **2.7 MB, 96–180 ms** |
| **E** `projects::list_for_user` | `GET /projects` | 51 KB, 2–7 ms | 460 KB, 6–12 ms | **4.6 MB, 41–75 ms** |
| **F** `projects::list_for_team` | `GET /teams/{slug}` | 62 KB, 1–4 ms | 536 KB, 5–15 ms | **5.3 MB, 45–81 ms** |
| **G** `sprints::list_for_team` | `GET /teams/{slug}/sprints` | 75 KB, 4 ms | 706 KB, 25–30 ms | **7.0 MB, 260–308 ms** |
| **H** `sprints::backlog_for_team` | `GET /teams/{slug}/sprints/{id}/plan` | 139 KB, 2 ms | 1.3 MB, 9 ms | **13.1 MB, 90–111 ms** |
| **I** `sprints::issues_in_sprint` | `GET /teams/{slug}/sprints/{id}` | 41 KB, 2 ms | 337 KB, 9–11 ms | **3.3 MB, 136–144 ms** |

**Every one is linear in the row count and none has a cap.** The largest is a
**14.2 MB** HTML response for a single project page.

### Round 1 — search, which is where the defect was

Search was the one read the ladder was explicitly told to push on **page
depth** rather than row count, at 10,050 seeded matches:

| page | `fetch_limit` requested | issues shown | bytes |
|---|---|---|---|
| 1 | 51 | 50 | 22,040 |
| 2 | 101 | 50 | 22,275 |
| 3 | 151 | 50 | 22,275 |
| 4 | 201 | 50 | 22,157 |
| **5** | **251 → capped to 200** | **0** | 6,456 |
| 6 | 301 → capped to 200 | 0 | 6,456 |
| 20 | 1,001 → capped to 200 | 0 | 6,458 |
| 200 | 10,001 → capped to 200 | 0 | 6,460 |

**Page 4 is where it is reported silently**: the response still shows 50
results, but the sentinel row that answers *is there more* was the 201st and
the clamp ate it, so *Next* is gone with **9,850 matches unseen**. Pages 5
onward render the empty shell. Project-name search has the same shape,
confirmed by render rather than inferred from the shared code path. **This is
the one surface in the appendix that `0.82.0` fixes** (`SRC-001`, `SRC-002`).

### Round 2 — three routes the first ladder had not reached, plus a control

`/today`, where the cost is not the bytes:

| rows | bytes | wall |
|---|---|---|
| 200 (n=100) | 12,471 B | 9.4 ms |
| 2,000 (n=1,000) | 12,486 B | 62.6 ms |
| 20,000 (n=10,000) | 12,501 B | 483.9 ms |

**30 bytes of growth across a hundredfold increase in data, and fifty times
the wall clock.** The page prints a figure, not a list; the figure is
computed by a per-issue query (`issue_events::in_progress_seconds_for_issue`)
behind it. **A byte-count ladder would have called this surface flat** — the
instrument has to measure time as well, which is `§4`'s point and the reason
round 2 was asked for.

| Route | 100 | 1,000 | 10,000 |
|---|---|---|---|
| `GET /settings` (`user_capacities::list_for_user`) | 221,510 B | 2,125,011 B | **21,177,970 B** |
| `GET /teams` (`teams_for_user`) | 50,996 B | 467,997 B | **4,691,998 B** |
| `GET /projects/new` — **control, no list** | 6,236 B | 6,237 B | 6,238 B |

**`/settings` is the largest response this project has ever measured: 21 MB.**
The control confirms the instrument reads zero growth where there is none.

### What the appendix adds up to

**Thirteen routes measured, one fixed in `0.82.0`, twelve unchanged.** Of the
twelve: **eleven grow in bytes without a cap**, and **one grows only in
time**. `§7` forbade acting on any of them in this leg and that holds — the
numbers are published so that the decision about them is made on evidence,
and **that decision is the owner's**.

### The bound beside each number — added 2026-12-22 at the `0.83.0` cut

**Added because this appendix published numbers without the one thing that
makes a number a finding: what bounds the rows it was measured at.** The
seeding was always stated plainly — 100 / 1,000 / 10,000 — but a reader, the
architect included, infers *reachable* from *measured*. **He inferred it
himself**: he scoped `0.83.0` from these numbers and the owner's philosophy
check struck every item in it. `RFC 043 §3` holds that table. This one holds
the bounds that struck them.

**The question is not a projection** — `§3` of this RFC rejected *"the
realistic row count at 5–30 users after one, three and five years"* as 36
guesses about adoption. **It asks what a row *is*, and the schema and the
constants answer it.**

| Rung | Its row | What bounds it | Reachable? |
|---|---|---|---|
| **A** comments on one issue | a comment | nothing structural; one issue's discussion | **10,000 comments on a single issue: no** |
| **B** issues in a project | an issue | **nothing** — a project accumulates issues for as long as it lives | **yes**, and it is the one dimension that is |
| **C** sub-issues of one parent | a sub-issue | nothing structural; one parent's children | 10,000 children of one issue: **no** |
| **D** the health basis | an issue in the project | same dimension as **B** | **yes** — same set, different view |
| **E** projects for a user | a project | nothing structural; projects one person is in | **no** at 10,000 |
| **F** projects for a team | a project | same | **no** at 10,000 |
| **G** sprints for a team | a sprint | **a sprint is a time box** (`starts_on`/`ends_on`, `FR-SPR-002`: one active per team) | **no** — 10,000 sequential ranges is 27 years at one day each |
| **H** a team's backlog | an open issue not in an active sprint | **nothing** — unclosed work accumulates | **yes**, same dimension as **B** |
| **I** issues in one sprint | an issue | what fits in one time box | **no** at 10,000 |
| **search** | a match | **nothing** — it searches everything | **yes, and it was the defect**, fixed in `0.82.0` |
| **`/today`** | an `issue_events` row behind two figures | **a date window in the query itself** — 56 days for estimation skew, 28 for burnout drift | **no** — the 483.9 ms needed 10,000 issues *completed inside 56 days*, 178 a day for two months |
| **`/settings`** | a capacity period | **periods for one user may not overlap** (`user_capacities.rs`) | **no** — 10,000 non-overlapping periods is 27 years at one day each |
| **`/teams`** | a team one user belongs to | nothing structural; team membership | **no** at 10,000 |

**What this leaves.** One growth dimension is unbounded and reachable: **a
project's or a team's own issue set**, seen in three of the rungs (**B**,
**D**, **H**). **Two of those three views are deliberately whole** —
`handlers/issues.rs` states it for the board (*"the board is the whole set;
hiding columns based on a `status` filter would be surprising"*), and the
sprint-plan page is the drag-and-drop source. `§2` of this RFC **permits
rendered whole**, and neither is silently cut.

**So this appendix records one defect and no backlog.** The defect was
search, and it is fixed. Everything else here is either deliberately whole or
bounded by something the product already does — and **the architect's own
`0.83.0` scope, built from these numbers without their bounds, was struck in
full by the owner's philosophy check** (`RFC 043 §3`). **A measurement is a
finding only with the bound that makes its number reachable**; that sentence
cost a release's scope to learn and belongs beside the numbers that taught
it.
