# RFC 031: Contention, answered once instead of three ways

**Status**: **Accepted** 2026-12-08 by the owner — “Accepted.” — on the document as
proposed the same day, **with no amendment before acceptance**.
*Accepting it authorizes `§3`'s decision (`READ COMMITTED`, set explicitly),
`§5`'s deletion of the retry compensation, and `§6`'s default of `503` with
`Retry-After`; and it confirms `§4`'s measurement as closing the read-stability
question rather than defaulting it.*
*Proposed 2026-12-08 by the architect.*
*This is release-cycle entry criterion 1 for `0.78.0`, whose row in `ROADMAP.md`'s
*What ships next* was authorized 2026-12-08 — the row, not the cut, which remains
exit criterion 7's.*
*Numbered 031, re-derived from the folders rather than trusted: the highest number
across `accepted/`, `done/`, `proposed/` and `archive/` is `030`, and `proposed/`
held 0 files.*
**Author**: the architect. **Supersedes nothing.**
**Proposes two requirements** — `NFR-CONC-008` and `NFR-CONC-009`, the first two
free numbers in that family, whose highest is `007`.
**Related requirements**: `NFR-CONC-001` (optimistic locking, `Implemented`),
`NFR-CONC-006` (structured conflict response, `Implemented`),
`NFR-CMP-008` (the MariaDB backend).

## §1 — What is wrong

**This crate sets no transaction isolation level anywhere.** That is not an
inference: `dialect.rs:1272`'s own doc comment states it, and says it was
*"confirmed by reading every call to `begin_guarded`, not assumed"*. The
specification is silent too — **`isolation` appears on 7 lines of
`requirements.md` and every one of them is about *test* isolation or gate
isolation**, not transaction isolation. So the level each backend runs at is
whatever its vendor chose, and no document in this repository says what it is.

Three backends therefore answer the same user action three different ways:

- **PostgreSQL** runs its default `READ COMMITTED`, under which the analogous
  `40001` cannot be raised by these call sites.
- **MariaDB** runs `REPEATABLE READ`, under which `1020` (`ER_CHECKREAD`) is
  raised — the entire reason `MDB-007` added a classifier and nine retry call
  sites.
- **SQLite** has no analogue at all, and `SQLITE_BUSY` is mapped nowhere: its
  only appearance in the crate is inside a doc comment.

**And the compensation was never uniform.** Measured at source: **18**
`begin_guarded` call sites, **14** of them in production code — `sprints.rs` 5,
`issues.rs` 4, `user_capacities.rs` 3, `teams.rs` 2 — but
`should_retry_stale_lock` has **1** definition and **9** call sites, in two
files only. So `issues.rs`, which holds the read-then-conditional-write guards,
and `teams.rs` carry no staleness handling at all. A compensation applied to
nine of fourteen sites is a patch, not a design.

## §2 — The measurement, before the decision

Run 2026-12-08 against a real `mariadb:11` server (podman, isolated vfs store,
`--network=host`), not argued from documentation.

**Disclosed because it nearly became a finding**: the first harness produced no
session output at all and would have read as *"`1020` did not arise"*. It did not
arise because **no SQL ran** — `podman exec` without `-i` dropped the heredoc, so
an empty script executed. The re-run prints the driver script's byte count before
executing it and says so explicitly when a trial produces nothing.

**The server, measured:** `11.8.10-MariaDB`, `@@transaction_isolation =
REPEATABLE-READ`, **`@@innodb_snapshot_isolation = 1`**. That third value is why
this RFC exists in the shape it does: MariaDB 11.6 introduced
`innodb_snapshot_isolation`, and it is **on by default** on the image this
project tests against.

**The matrix.** Session A takes a snapshot, session B commits a change to the
same row, A then attempts the guarded write:

| Configuration | A's write | Observed |
|---|---|---|
| As shipped — `REPEATABLE READ`, snapshot isolation `ON` | **refused** | `ERROR 1020 (HY000) ... Record has changed since last read in table 't'; try restarting transaction`, A exits 1 |
| `READ COMMITTED` | succeeds | `A_UPDATE_OK`, A exits 0, row written |
| `REPEATABLE READ`, `innodb_snapshot_isolation=OFF` | succeeds | `A_UPDATE_OK`, A exits 0, row written |

**Both candidate levers stop `1020`.** The decision is therefore a design
decision and not a search for one that works.

**The correctness half, measured separately.** The optimistic lock is a
conditional `UPDATE` — `AND (?N IS NULL OR julianday(updated_at) =
julianday(?N))`, five call sites across three entities — and a row-level
conditional update is atomic at every isolation level:

| Isolation level | Stale token | Current token |
|---|---|---|
| `REPEATABLE READ` | 0 rows changed (refused) | 1 row changed |
| `READ COMMITTED` | 0 rows changed (refused) | 1 row changed |

So **the lock's correctness does not rest on the isolation level**, and neither
lever can break it. This was the claim the authorized ROADMAP row rested on, and
it is now demonstrated rather than reasoned.

## §3 — The decision

**`begin_guarded` sets `READ COMMITTED` explicitly, on every backend that has a
level to set, and the specification states it.**

The reasoning is the difference between the two levers, and it is the whole
argument:

- **`READ COMMITTED` removes the cause.** Each statement reads the latest
  committed data, so there is no stale snapshot for a write to collide with.
  `1020` cannot arise because the condition that produces it is gone.
- **`innodb_snapshot_isolation=OFF` removes the report and keeps the cause.**
  That setting exists to *prevent* a lost update: under classic `REPEATABLE
  READ`, an `UPDATE ... WHERE` writes over the newest committed version even
  though the transaction's snapshot saw an older one, and MariaDB 11.6 chose to
  raise an error rather than do that silently. Turning it off restores the
  silent overwrite and leaves this product relying entirely on its own predicate
  where the server was willing to help. **It disables a vendor safety guard to
  quieten a symptom**, which fails *safe and secure* on the owner's first axis
  however attractive it looks on the fourth.

It also aligns the three backends on the level **PostgreSQL already runs**, so
the alignment is toward what the majority of the population does today rather
than toward a new behaviour. And setting it explicitly matters independently of
which level is chosen: the level stops being a vendor default this project
inherited without recording, and becomes a stated invariant one line long.

## §4 — The open question, measured and closed

`READ COMMITTED` permits a transaction to see different values if it reads the
same row twice. **Does any guarded transaction depend on intra-transaction read
stability?** All 14 production sites were examined, not sampled.

Four issue multiple reads — `issues.rs`'s `update_guarded`,
`update_status_guarded`, `update_schedule_guarded` and `delete_guarded` — and
every one has the same shape: read the lock token, perform the conditional
write, then (in three of the four) read the token **the transaction itself just
wrote**, to return it. A transaction always sees its own writes, at every
isolation level. `delete_guarded`'s third read is after `tx.commit()` and is
outside the transaction entirely.

**No guarded transaction re-reads a row it has not itself written.** The
question is resolved, not defaulted: `READ COMMITTED` introduces no read-stability
regression at any of the 14 sites.

## §5 — What this deletes

Once `1020` cannot arise, the compensation for it has nothing to compensate:

- `should_retry_stale_lock` — 1 definition (`dialect.rs:1322`).
- Its **9** call sites, in `user_capacities.rs` (5) and `sprints.rs` (4).
- The tests that exist to exercise the retry path.

The nine sites become structurally identical to the five that never had the
handling, which is the point: **fourteen guarded transactions, one behaviour.**
This is *less is more* as a consequence of the design decision rather than as
its motive — a distinction the first version of the ROADMAP row got backwards,
and which this RFC exists partly to correct.

## §6 — What happens when contention still prevents completion

**Correcting a claim the authorized row makes.** That row says a 500 arrives
*"where the optimistic-lock contract promises a conflict"*. **It does not.**
`NFR-CONC-001` requires a 409 when the client's token *does not match*;
`NFR-CONC-006` governs what that 409 must contain. Neither says anything about
contention preventing completion. So today's 500 — `StorageError::Database` →
`Internal("database error")`, **`error.rs:165`–`166` and `:492`–`493`** (corrected
here from `:164`/`:491`, which this RFC first cited and which are the lines
above each) — **is not a breach of
either requirement. It is the absence of a decision**, which is a smaller thing
honestly stated and a different thing to fix.

**The decision, recorded as this RFC's default so no open question is carried**:
a contention failure answers **`503` with `Retry-After`**, identically on all
three backends, and `SQLITE_BUSY` is mapped to it rather than to nothing.

`409` was considered and rejected: it would claim a lock mismatch that did not
occur, and `NFR-CONC-006` requires a 409 to carry the entity's current
`updated_at` — state the database has just refused to provide. A response shape
that cannot be filled honestly is the wrong shape. `503` says what happened.

## §7 — Requirements

**`NFR-CONC-008` — Stated, equal transaction isolation.** Every supported
backend MUST run guarded transactions at one stated isolation level, set
explicitly by `begin_guarded` rather than inherited from a vendor default, and
the level MUST be recorded in the specification. *Priority*: P2.

**`NFR-CONC-009` — Contention has one answer.** When contention prevents a
guarded transaction from completing, the response MUST be `503` with
`Retry-After` on every supported backend, and MUST NOT be an opaque 500.
*Priority*: P2.

## §8 — What this RFC does not do

- **It does not add observability to the retry path.** The silent retry and the
  two unhandled `teams::` call sites were listed as facets of this subject in
  the authorized row; both **dissolve** if §5's deletion happens, and writing a
  unit to log a retry that is about to be deleted is the waste this RFC's own
  argument forbids. They return as scope only if §3 is rejected.
- **It does not change the optimistic lock.** §2 measured it as isolation-independent; it is not touched.
- **It does not touch `backup.md`.** `0.78.0`'s second leg is `RFC 032`'s.

## §9 — Bounds of the measurement

- One server version, `11.8.10-MariaDB`. The `innodb_snapshot_isolation` default
  is a **11.6+** behaviour; an operator on an older 11.x will not see `1020` at
  all, and this RFC does not establish which 11.x versions do.
- The matrix used a synthetic two-row-version collision, not this product's own
  query shapes. It establishes the mechanism and which lever stops it; it does
  **not** establish that the suite's workload currently raises `1020` in CI.
- PostgreSQL's and SQLite's halves were **not** measured against live servers in
  this round: PostgreSQL's level is its documented default and the crate's own
  comment, and SQLite's absence of an analogue is read from the code.
- No change was planted in the working tree, and no test suite was run under
  either lever. **That is the first implementation unit's job, not this RFC's.**
