# MDB-007 — the conflict answered as a server error

**Series**: [`075`](README.md). **Governing RFCs**:
[`028`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md) `§7`,
[`021`](../../accepted/021-what-supported-means.md) `§3`.
**Found by**: `MDB-006` review, Findings 1 and 3. **Widened 2026-12-07** by
`MDB-005`, which surfaced two more instances on a second table.
**Order**: after `MDB-005`. **Blocks `MDB-002`** — and blocks any claim
that the MariaDB job is reliably green.

## §1 — what is actually wrong

**On MariaDB, a losing concurrent write is answered a `500` instead of
the conflict `CON-005` guarantees it.** Measured 2026-12-06: five runs
of `peisear-web --test optimistic_lock_atomicity` against a real
`mariadb:11.8.10` gave four clean runs and one failure, in
`a_capacity_edit_and_delete_with_one_stamp_never_both_succeed`, with
`left: (0, 2), right: (0, 0)` — no double-success, but **two 5xx**.
The error behind them:

```
1020 (HY000): Record has changed since last read in table
'user_capacities'; try restarting transaction
```

`1020` is InnoDB signalling the exact condition the optimistic-lock
guard exists to detect. **Nothing translates it**: `1020`, its message,
and `"restarting transaction"` each appear **0** times under `crates/`.
So it propagates as a raw database error, becomes `internal error`, and
reaches the user as a `500`.

**This is `CON-005`'s own guarantee failing.** `update_guarded`'s doc
comment states the rule in its own words — a loser *"was answered with
a server error instead of the conflict it was owed"* was the defect,
and the fix was that the loser *"read the winner's stamp, and be
refused as `Stale`"*. `Stale` is decided by comparing `updated_at`
stamps; `1020` aborts the statement before any comparison can happen,
so the guard never gets to run.

It is **not** a lock-wait timeout and **not** a deadlock.
`innodb_lock_wait_timeout = 5` and `lock_scope`'s deterministic lock
ordering — both measured and documented in `dialect.rs` — are not
implicated, and must not be changed in pursuit of this.

**It is pre-existing**, shipped with MariaDB's storage layer at
`0.75.0`, and was invisible until `SUP-006` made CI run the population.

**`MDB-006`'s report called this a known flake. It is not one**, and
the precedent it cited does not exist: `optimistic_lock_atomicity` is
named 0 times in `MDB-004`'s review request, whose intermittent test
was `basis_route`'s staleness one. The target's real history is red
under `MDB-003` (Finding D's `CAST(... AS TEXT)`, fixed), green under
`MDB-004`, red again now.

### Three targets, two tables — widened 2026-12-07

`MDB-005` closed Finding A's syntax errors and thereby reached two
concurrency tests **that had never executed**: `race_guards` was 5/21 red
and `sprint_record` 10/11 red on the `ON CONFLICT` syntax alone, so both died
before their own races ran. Both then failed on this same `1020`, against
table `sprints` rather than `user_capacities`.

**Confirmed from CI run `47675584394`'s own log, not from analysis**:
`"Record has changed since last read"` appears **7** times — **6** against
`sprints`, **1** against `user_capacities`. So this unit's real scope is:

| target | table | test |
|---|---|---|
| `optimistic_lock_atomicity` | `user_capacities` | `a_capacity_edit_and_delete_with_one_stamp_never_both_succeed` |
| `race_guards` | `sprints` | `sprints_of_one_team_started_at_once_leave_one_active` |
| `sprint_record` | `sprints` | `simultaneous_reopens_in_one_team_leave_one_active` |

A mapping that fixes only `user_capacities`' call path is not the fix. Work
where the guard decides staleness, so all three are covered by one change,
and **say which call paths you checked** rather than which tests went green.

## §2 — what to do

1. **Translate `1020` into the guard's `Stale` outcome**, on the
   MariaDB path, where the guard already decides staleness. `1020`
   means the row changed under the reader, which is what `Stale`
   reports, so this is a mapping and not a new mechanism — the same
   class of work `translate_trigger_error` already does for
   `PE001`–`PE005`. If the mapping turns out not to be expressible
   where the guard decides, **stop and report** rather than restyling
   the guard.
2. **Make it reproducible before fixing it.** A once-in-five race is
   not a test. Construct a direct two-transaction test that forces
   `1020` deterministically against a real server, and plant against
   it. If `1020` cannot be forced deterministically, say so and report
   what you tried — a documented non-determinism is an acceptable
   outcome here; an unplanted fix is not.
3. **Check the other two backends for the same hole.** PostgreSQL can
   raise `40001` under comparable conditions and SQLite `SQLITE_BUSY`;
   both are unmapped too, by the same `grep`. Measure whether either is
   reachable through these call sites. **Report; do not widen the fix
   to them unless a measurement shows the hole is real there.**
4. **Record the divergence `0025` introduced** (`MDB-006` review
   Finding 3). Dropping the `OF` clause made
   `prevent_sub_issue_nesting_update` fire on *every* update of
   `issues`, where SQLite and PostgreSQL stay column-restricted.
   Measured, all three: moving a sub-issue to another project is
   accepted on SQLite, accepted on PostgreSQL, **refused (`PE002`) on
   MariaDB**. Latent — nothing updates `issues.project_id` and no
   move-to-project path exists — and the stricter reading is arguably
   the correct one. **Add one test pinning the MariaDB behaviour and
   one sentence in `migration_drift`'s comment naming the
   consequence**, which today names only the cause. Do **not** change
   the behaviour.

## §3 — acceptance

- `1020` is mapped, and a losing concurrent write on MariaDB is
  answered the conflict rather than a `500`. Show the before and after
  from a real server.
- **All three targets above pass 10 consecutive runs each** against a
  real `mariadb:11`. Report the counts, not an impression. If any run
  fails, report which test and its error rather than re-running until
  it is green.
- The full 35-target population is green against a real `mariadb:11`,
  **35 of 35** — or every remaining failure is a named finding with its
  measurement. This is the unit that makes the job trustworthy, so an
  intermittent pass is a failure here.
- The `40001`/`SQLITE_BUSY` check in `§2` item 3 is reported either
  way, with its method.
- One test pins the `PE002` divergence on MariaDB;
  `migration_drift`'s comment names the consequence.
- No regression: `peisear-storage --lib` on all three backends, and
  `peisear-web --lib`, unchanged or explained.

## §4 — what this unit does not do

- **Not `innodb_lock_wait_timeout`, not `lock_scope`'s ordering.**
  Both are measured, documented decisions and are not the cause.
- **Not `MDB-002`.** The sentence that MariaDB is supported stays
  unwritten until `RFC 021` `§3`'s four conditions are all met.
- **Not the `basis_route` staleness flake.** Still unexplained, still
  nobody's, still disclosed rather than chased.
- **`TestDatabase`'s `Drop`.** Carried item; `MDB-004`'s review gave it
  a number (6 leaked `peisear_it_*` databases from one `--lib` run).
  Not this unit's.
