# `SRC-001` — The "Next" link that lies

**Series** [`086`](README.md) · **Governing RFC**
[`042 §2`](../../accepted/042-the-list-that-outgrows-its-page.md) ·
**Rider authorized by the owner 2026-12-20**, on `BND-001`'s finding ·
**Depends on**: nothing. **Open.**

## What is wrong

Two correct-looking pieces of code, each with a doc comment explaining
itself, neither aware of the other.

**Storage** silently clamps: `search::projects_by_name` and
`open_issues_by_title` both begin `let limit = limit.min(MAX_LIMIT);` with
`MAX_LIMIT: i64 = 200` (`peisear-storage/src/search.rs:54`). Its doc comment
says *"Maximum number of items per category in a single search response"*.

**The handler** fetches one row beyond the page to answer *is there more*:
`fetch_limit = page * RESULTS_PER_PAGE + 1` (`handlers/search.rs:229`,
`RESULTS_PER_PAGE = 50`), slices `.skip(offset).take(50)` in memory, and
concludes `has_more_issues = issue_hits.len() > offset + issues_window.len()`.
`MAX_PAGE = 200`, so every page to 200 is reachable.

**At page 4 the clamp eats the sentinel.**

| page | asks for | after `.min(200)` | offset | shown | `has_more` |
|---|---|---|---|---|---|
| 3 | 151 | 151 | 100 | 50 | `151 > 150` → **true** |
| **4** | **201** | **200** | **150** | **50** | `200 > 200` → **false** |
| 5 | 251 | 200 | 200 | **0** | `200 > 200` → **false** |

**A searcher who only ever clicks *Next* is told 200 results are all there
are**, while thousands more match and were never looked at. The empty pages
at 5 and beyond reach only someone editing the URL. **The harm lands on the
ordinary clicking user.** It requires ≥ 201 matches; at exactly 200 the
answer is correctly `false`.

**`BND-001` seeded 10,050 matching issues and rendered it.** This is not a
reading of the code — it was measured, and the arithmetic above was then
confirmed at source by the architect.

## The decided fix

**Page in SQL. One page per query.** The handler asks for the rows of the
page it is rendering, plus one sentinel, and the clamp never binds:

- `projects_by_name` and `open_issues_by_title` take an **`offset`**
  alongside `limit`, and apply `LIMIT ? OFFSET ?` in the query.
- The handler passes `limit = RESULTS_PER_PAGE + 1` and
  `offset = (page - 1) * RESULTS_PER_PAGE`, and derives `has_more` from
  **whether the sentinel row came back**, not from arithmetic over a
  truncated vector.
- `.skip(offset)` in the handler **goes away**; so does the fetch that grows
  with page depth.
- **`MAX_LIMIT` stays** as the per-page upper bound — which is exactly what
  its own doc comment already says it is — and the type-ahead path, which
  passes its own smaller limit, is unaffected.

**This is a `LIMIT`, and it is allowed here, which is worth being explicit
about**: `RFC 042`'s rule forbids a *silent cut*, not a bounded read. Search
**is** the paginated surface; after this change each page is a real window
with a working *Next*, which is the rule satisfied rather than bent.

## Before you change the signature — measure the dependents

`peisear-storage` is **published to crates.io**, so adding a parameter to a
`pub async fn` is a **breaking change**. `API-001` (`RFC 033`, `0.78.0`) set
the precedent: it measured reverse dependencies against crates.io first and
found three, all this project's own.

**Re-measure it now and report the number.** If any dependent outside this
workspace exists, **stop and report** rather than proceeding — the fix would
then need a different shape, and that is the architect's call, not yours.

## Proof required

- **A test that fails before the change and passes after**, at **≥ 201
  matching issues**: page 4 reports that more exist, and page 5 returns the
  next 50 rather than zero. **Show it failing against the unchanged tree
  first** — a test that passes before the fix is not evidence of the fix.
- The same for `projects_by_name`, which shares the defect and was confirmed
  by render, not assumed.
- **Type-ahead is unchanged**: `typeahead_excludes_done_issues`,
  `typeahead_handles_like_meta_characters` and
  `typeahead_does_not_leak_other_users_projects` all pass untouched —
  `FR-SCH-002` is **P0**, so say explicitly that access scoping still holds
  with the new `OFFSET` in the query.
- A deep page is honest: at page 200 of a 10,050-match query, the page either
  shows its rows or correctly reports there are none beyond.
- `fmt`, `clippy --workspace --all-targets -- -D warnings`, full suite at
  `--test-threads=1`.

## What you must not do

- **Do not raise `MAX_LIMIT`.** A bigger cap moves the lie to a later page.
- **Do not lower `MAX_PAGE`**, and do not add a "refine your search" message
  in place of the fix.
- **No pagination work on any other surface.** `RFC 042 §7` forbids it in
  this series, and the other nine surfaces are a question for the owner once
  `BND-001`'s ladder is complete.
- **Do not edit `requirements.md`.** `FR-SCH-001` stays `Implemented` and its
  acceptance citation is the architect's to add — **report the new test's
  name** so it can be cited.

## Reporting

`.git-exclude/review-request/SRC-001-the-next-link-that-lies/README.md`
