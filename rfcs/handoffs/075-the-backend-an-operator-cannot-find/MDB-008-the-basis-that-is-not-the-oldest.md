# MDB-008 — the basis that is not the oldest

**Series**: [`075`](README.md). **Governing RFC**:
[`021`](../../accepted/021-what-supported-means.md) `§3` condition 3.
**Found by**: the `MDB-002` review, by measuring what five units in a
row had disclosed as a flake.
**Order**: before the cut. **Nothing else is blocked by it, and the
release is.**

## §1 — what is actually wrong

`basis_route`'s `staleness_basis_is_exactly_the_oldest_in_flight_issue`
is **a MariaDB defect, not a flaky test.** Measured 2026-12-07 against
a real `mariadb:11`:

| backend | runs | result |
|---|---|---|
| **MariaDB** | 10 | **8 passed, 2 failed** |
| SQLite | 10 | 10 passed, 0 failed |

**It shows a user the wrong data.** The failing response renders
**`Newer issue`** in the "Oldest in-flight — what this is based on"
table, where the test created `Older issue` first and slept 1100ms
before creating the second. So on MariaDB, about one request in five,
the staleness basis names the wrong issue.

**The timing explanation that five rounds leaned on is excluded.**
`common::server::ensure_distinct_timestamp`'s own doc comment reasons
from *"`CURRENT_TIMESTAMP` has whole-second precision, so without a
pause two writes in the same second would compare equal"*. That is true
of **one** of the three schemas:

| backend | `issues.created_at` |
|---|---|
| SQLite | `DATETIME` + `CURRENT_TIMESTAMP` (whole seconds) |
| PostgreSQL | `TIMESTAMPTZ` + `CURRENT_TIMESTAMP` (microseconds) |
| **MariaDB** | **`datetime(6)` + `current_timestamp(6)`** (microseconds) |

Confirmed by querying `information_schema.columns` on a migrated
schema. **Two writes 1.1 seconds apart cannot compare equal here**, so
a timestamp collision is not the cause and a longer sleep is not the
fix.

## §2 — what to do

1. **Root-cause the ordering, do not re-time the test.** Find the query
   behind `/projects/{id}/health/staleness/basis` and establish why it
   returns the newer row on this backend. Read the rows' actual stored
   `created_at` values in a failing run before forming a hypothesis —
   the obvious one is already excluded above.
2. **Do not widen `ensure_distinct_timestamp`'s sleep**, and do not add
   a retry or a tolerance to the test. Both would hide a wrong answer
   the product gives a real user. If the only available fix is of that
   shape, **stop and report** — that is a design question, not a patch.
3. **Correct `ensure_distinct_timestamp`'s doc comment** either way. It
   states a precision claim that holds for one of three backends and
   has been read as an explanation for this failure five times.
4. **Check whether the same ordering reaches other pages.** If the
   basis query's shape is shared (any "oldest"/"first" selection over
   `created_at` on this backend), say which call sites you checked and
   what you found. **Report; do not widen the fix** without a
   measurement showing another site is wrong too.

## §3 — acceptance

- The cause is named, with the stored values that demonstrate it.
- **`basis_route` passes 20 consecutive runs** against a real
  `mariadb:11`. Report the count. At a 20% per-run failure rate, 10
  runs would clear by luck about one time in nine; 20 is the number
  that makes a green claim mean something.
- The full 35-target population is **35 of 35** on a real
  `mariadb:11`, and the same run is repeated **three** times with all
  three reported. A gate this release's cut depends on is worth
  measuring more than once.
- SQLite and PostgreSQL show no regression, and if the fix touches
  shared query text, their emitted SQL is shown unchanged rather than
  asserted to be.
- `ensure_distinct_timestamp`'s doc comment is true of all three
  backends, or names which one it describes.

## §4 — what this unit does not do

- **Not `MDB-009`.** `backup.md` and the register entry are that unit's
  and are waiting on the owner, not on you.
- **No new claim in `install.md` or `configuration.md`.** `MDB-002`
  wrote those and they are accepted; this unit makes one of them true
  in every run rather than four in five.
- **`TestDatabase`'s `Drop`.** Carried item. Not this unit's.
