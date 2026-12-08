# `ISO-003` — Contention has one answer

**Governing RFC**: `rfcs/accepted/031-contention-answered-once.md` `§6`.
**Depends on `ISO-001`.**

## §1 — What is wrong, stated accurately

When contention prevents a guarded transaction from completing — MariaDB's
exhausted `innodb_lock_wait_timeout`, or SQLite's expired five-second
`busy_timeout` — the failure reaches `StorageError::Database`, is logged as
*"database error"*, and becomes `Internal("database error")`:
`error.rs:165`–`166` and `:492`–`493`. The user gets a **500**.

**This is not a breach of the optimistic-lock contract, and the `0.78.0` row
first said it was.** `NFR-CONC-001` requires a 409 when the client's token *does
not match*; `NFR-CONC-006` governs what that 409 must carry. **Neither addresses
contention preventing completion.** So the 500 violates no requirement — it is
**the absence of a decision**. `SQLITE_BUSY` is mapped nowhere at all: its only
appearance in the crate is inside a doc comment.

## §2 — What to do

**A contention failure answers `503` with `Retry-After`, identically on all
three backends**, and `SQLITE_BUSY` is mapped to it.

`409` was considered and **rejected** in `RFC 031` `§6`: it would assert a lock
mismatch that did not occur, and `NFR-CONC-006` requires a 409 to carry the
entity's current `updated_at` — state the database has just refused to provide.
**Do not reuse the structured conflict body.** A response shape that cannot be
filled honestly is the wrong shape.

**Add `NFR-CONC-009`** as `RFC 031` `§7` words it, and re-derive any family or
total counts rather than incrementing them.

## §3 — How to prove it

1. **A test per backend** that drives a real contention failure to exhaustion and
   asserts `503` and a `Retry-After` header — not a unit test over the mapping
   function alone. MariaDB and PostgreSQL need a real server (working rule 9);
   SQLite's `busy_timeout` can be driven with a competing writer.
2. **Show the 500 is gone for this case and still present for others.** A
   genuine database failure — a dropped connection, a syntax error — must still
   be a 500. Narrowing that would be a worse defect than the one being fixed.
3. Name the `Retry-After` value you chose and why.

## §4 — What this unit is not

- **It does not change the 409 path or `NFR-CONC-006`.**
- **It does not add retry logic.** The answer is a response, not another attempt.
- **It does not touch `tracing` levels elsewhere.**

## §5 — Reporting

Its own review-request package, naming the chosen `Retry-After` value, the three
tests, and what you did not check.
