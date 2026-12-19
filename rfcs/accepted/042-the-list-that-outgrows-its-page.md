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
