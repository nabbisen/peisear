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
