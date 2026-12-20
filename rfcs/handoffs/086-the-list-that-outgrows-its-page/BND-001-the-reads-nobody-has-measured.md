# `BND-001` — The reads nobody has measured

**Series** [`086`](README.md) · **Governing RFC**
[`042 §4`](../../accepted/042-the-list-that-outgrows-its-page.md) ·
**Depends on**: nothing. **This unit is open — start here.** The RFC was
accepted by the owner 2026-12-20.

## Why this unit exists

`peisear-storage` has **36** `pub async fn` reads that call `fetch_all`;
**23 carry no `LIMIT`**. The project has measured **nothing** about any of
them. The architect's first answer was to add a `LIMIT` to
`issue_comments::list_for_issue`, which named the wrong read and would have
**silently hidden a user's own comments**. This unit replaces that guess with
numbers.

## What to do

**Part A — classify all 36.** For each read, state what grows it:

- **domain-bounded** — the row count is capped by something other than user
  activity (a team's members, the fixed set of notification kinds, a user's
  own preference rows); say what the cap is.
- **user-grown** — a user can add rows indefinitely (issues in a project,
  comments on an issue, a team's backlog).

Derive the list from the crate itself, **not** from a grep for the word
`LIMIT`: a query can be bounded by a `WHERE` on a bounded set, and a query
can carry `LIMIT` in a subquery that does not bound the result. Say which
method you used and show it.

**Part B — measure a ladder on the user-grown reads.** Seed a real database
at **100 / 1,000 / 10,000 rows** for each user-grown surface, then **render
the page the user would open** and report per rung:

| rows seeded | rows returned | response bytes | wall time | usable? |

**Render it.** Drive the real handler — the same route a reader opens — not
the storage function in isolation, and not a reasoned estimate from the SQL.
`search`'s own bound is `fetch_limit = page * RESULTS_PER_PAGE + 1` with
`.skip(offset)` in memory, so **include a deep page of search** in the
ladder: that surface's fetch grows with page depth and nobody has measured
what that costs at rung three.

**Part C — answer one question.** *Is any surface already past
`NFR-PERF-001`'s declared scale — roughly 5–30 users on a single node with
SQLite — or does the declared scale cover everything the product does today?*
**Either answer is a result.** If nothing is past it, say so plainly; that is
this release's finding and it will be published as one.

## What you must not do

- **No `LIMIT`. No pagination. No code change in `crates/` at all** beyond
  what seeding requires, and seeding belongs in your review package, not in
  the tree.
- **No specification edit.** If the ladder shows something a user should be
  told, report it; the amendment is the architect's to propose.
- **No projection.** Do not state a row count for a future year. If you
  cannot measure a rung, report it as **not run** and say why.

## Proof required

- Every figure reproducible from a named command, with the **seeding script
  in the package**.
- The classification's method stated, and its boundary: if you could not
  determine what bounds a read, list it as **undetermined** rather than
  guessing — an undetermined read is a finding, not a gap in the work.
- `fmt`, `clippy --workspace --all-targets -- -D warnings`, and the full
  suite at `--test-threads=1` — the tree must be left exactly as green as
  you found it, since nothing in it changes.

## Reporting

`.git-exclude/review-request/BND-001-the-reads-nobody-has-measured/README.md`

---

## Round 2 — 2026-12-20, after review of the first package

**The first round is accepted except for one claim, and this round is
bounded to that claim.** Do not redo anything listed as accepted.

**Accepted, do not re-run**: Part A's classification and **both** totals
(34 strictly-`pub`, 36 counting the two `pub(crate)` write-path helpers) with
its reconciliation — the raw counts reproduce exactly at review (47
`.fetch_all(` sites, −1 in `con005_transaction_seam_tests.rs`, −3
`#[cfg(all(test, …))]` in `dialect.rs` → 43); every rung in Part B.A–B.I; the
search ladder; the gates; and the clean tree.

**The claim that did not hold.** Six reads were reported as having *"no
dedicated route I could find in one pass of `handlers/`"*. One `grep -rn` per
name — the method the report used elsewhere — finds routes for **four**:

| Read | Route it actually has |
|---|---|
| `user_burnout::for_user` | `handlers/me.rs:52` (`GET /me`) **and** `handlers/api_users.rs:97`, a published API |
| `personal_metrics::for_user_global` | `handlers/me.rs:44` — the same page |
| `teams::teams_for_user` | `handlers/teams.rs:53`, and `handlers/projects.rs:48` — **rung E's own route**, so it was already measured and merely unattributed |
| `user_capacities::list_for_user` | `handlers/settings.rs:59` |

The other two — `personal_metrics::for_user_in_project` and
`issue_events::in_progress_seconds_for_issue` — are **correct as reported**.

**Why this is the one thing worth another round**: `GET /me` renders two
account-lifetime aggregates and was never laddered. That is the surface a
long-lived account grows most reliably — every issue event and estimation
for the life of the account — and *"after five years"* is exactly the
question the ladder exists to answer. **The report's honesty is what makes
this fixable**: it said plainly *"I am not asserting they are small"*, so
nothing wrong was published. But *"no route I could find"* is a claim, and
this series is governed by an RFC about claims nobody checks.

**Do, and nothing more:**

1. **Ladder `GET /me`**, `GET /settings` and `GET /teams` at 100 / 1,000 /
   10,000 rows of whatever activity grows each one, by the same method and
   with the same table shape as Part B.
2. **Attribute `teams_for_user` to rung E** instead of listing it unmeasured.
3. **Re-check the remaining two with the grep stated**, so *not run* is a
   measured claim rather than an absence of looking.
4. **No code change, no `LIMIT`, no specification edit, nothing in
   `ROADMAP.md` or `rfcs/`.**

**One correction to carry into the report, and it strengthens Part C.** The
search defect **begins at page 4, not past it**: `fetch_limit` is
`4 × 50 + 1 = 201`, the storage clamps it to `200`, and **the clamp eats the
sentinel row the handler fetches precisely to answer *is there more*** — so
`has_more_issues = 200 > 150 + 50` is **false** while 50 results are
displayed and thousands more match. A searcher who only ever clicks **Next**
is told 200 results are all there are; the empty pages at 5 and beyond reach
only someone editing the URL. **The harm lands on the ordinary clicking
user.** It requires ≥ 201 matches; at exactly 200 the answer is correctly
`false`. Fold this into Part C's wording — **the fix itself is not this
series' work** (`RFC 042 §7`), and the architect is routing it to the owner.
