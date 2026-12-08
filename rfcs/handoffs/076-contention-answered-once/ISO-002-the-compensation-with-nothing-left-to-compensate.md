# `ISO-002` — The compensation with nothing left to compensate

**Governing RFC**: `rfcs/accepted/031-contention-answered-once.md` `§5`.
**Depends on `ISO-001`.** Do not start until its measurement is reported.

## §1 — What is wrong

`MDB-007` added a retry because MariaDB's default isolation level raised `1020`.
Once `ISO-001` sets `READ COMMITTED`, that error cannot arise, and the
compensation has nothing to compensate.

Measured at source 2026-12-08:

- `should_retry_stale_lock` — **1** definition, `dialect.rs:1322`.
- **9** call sites: `user_capacities.rs` (**5**), `sprints.rs` (**4**).
- **18** `begin_guarded` call sites exist in all, **14** in production code
  (`sprints.rs` 5, `issues.rs` 4, `user_capacities.rs` 3, `teams.rs` 2).

**The asymmetry is the argument.** Nine of fourteen production sites carry the
handling. `issues.rs` — which holds the read-then-conditional-write guards — and
`teams.rs` carry none. A compensation applied to nine of fourteen sites is a
patch, not a design, and deleting it leaves fourteen transactions with one
behaviour.

## §2 — What to do

Delete the classifier, its nine call sites, and **the tests that exist to
exercise the retry path**. Count the tests with the runner before and after, per
working rule 4, and state both figures.

A retry site is not always a one-line removal — some wrap their call in a loop.
Removing the loop must leave the call's error handling intact; the error no
longer needs classifying, but it still needs returning.

## §3 — How to prove it

1. **`ISO-001`'s own reproduction, re-run with the retry gone.** If `1020` cannot
   arise, removing its handler changes no outcome. If any test needs the retry to
   pass, **stop and report** — that contradicts `ISO-001` and is a finding, not
   an obstacle to work around.
2. **The full suite on all three backends.** The deletion touches storage code
   every backend compiles.
3. State the line count removed, measured with `git diff --stat`, not estimated.

## §4 — What this unit is not

- **It does not add logging to anything.** `RFC 031` `§8`: the retry path's
  silence and `teams::`'s two unhandled sites dissolve with this deletion. If
  you find yourself making the retry observable, you are in the unit that was
  deliberately not written.
- **It does not change the optimistic lock or the error a caller gets.**

## §5 — Reporting

Its own review-request package. Report the test count before and after, and the
exact set of deleted items.
