# `ISO-001` — The isolation level nobody set

**Governing RFC**: `rfcs/accepted/031-contention-answered-once.md`, accepted by
the owner 2026-12-08. Read `§2`, `§3`, `§4` and `§9` before starting.

## §1 — What is wrong

This crate sets no transaction isolation level anywhere, and the specification
never says what level it runs at — `isolation` appears on 7 lines of
`requirements.md` and **every one is about test or gate isolation**. So each
backend runs its vendor default, and `MDB-007` had to add a classifier and nine
retry call sites to compensate for the one default that raises an error.

There are **three** `begin_guarded` bodies in `crates/peisear-storage/src/dialect.rs`,
one per backend:

- **`:642`** — SQLite: `pool.begin_with("BEGIN IMMEDIATE")`. **Leave this alone.**
  SQLite has no isolation level to set and `BEGIN IMMEDIATE` is how it takes its
  write lock upfront.
- **`:667`** — PostgreSQL: a plain transaction, running the server's default
  `READ COMMITTED`.
- **`:709`** — MariaDB: a plain transaction plus `SET SESSION
  innodb_lock_wait_timeout = 5`, running the server's default `REPEATABLE READ`.

## §2 — What to do

**Set the level explicitly where there is one to set.** `READ COMMITTED`, in
the PostgreSQL body and the MariaDB body, beside the session variable the
MariaDB body already sets. PostgreSQL's is already at that level by default —
**set it anyway**: the point of this unit is that the level stops being an
inherited default and becomes a stated invariant.

**Do not** use `innodb_snapshot_isolation=OFF`. `RFC 031` `§3` measured that it
also stops `1020` and rejected it with reasons: it keeps the stale snapshot,
re-enables the silent lost update that MariaDB 11.6 chose to refuse, and
disables a vendor safety guard to quieten a symptom.

**Add `NFR-CONC-008`** to `docs/specification/requirements.md`, worded as
`RFC 031` `§7` states it, and reconcile anything that counts the `NFR-CONC`
family or the non-functional total — **re-derive those figures, never increment
them**.

## §3 — How to prove it

`RFC 031` `§9` is explicit that its own measurement used **a synthetic
two-row-version collision, not this product's own query shapes**, and that no
suite was run under either lever. **Closing that bound is this unit's job.**

1. **Reproduce `1020` through this product's own code** against a real
   `mariadb:11` server (working rule 9), before your change. A test that drives
   two concurrent guarded transactions through the storage functions — not raw
   SQL — and observes the classifier firing. If you cannot make it fire, **say
   so and stop**: that is a finding that changes `ISO-002`, because it would mean
   the retry compensates for something the product never actually hits.
2. **Then show it cannot arise with the change in place**, same test, same
   server.
3. **Run the MariaDB population.** `RFC 031` `§4` closed the read-stability
   question by reading all 14 production `begin_guarded` sites; the suite is the
   independent check on that reading.
4. **Working rule 10**: make the experiment prove it ran. Byte-count the script,
   assert non-empty output, and state explicitly when a trial measured nothing.

## §4 — What this unit is not

- **It does not delete the retry.** That is `ISO-002`, and it depends on this
  unit's measurement.
- **It does not change the error a caller gets.** That is `ISO-003`.
- **It does not touch the optimistic lock.** `RFC 031` `§2` measured it as
  isolation-independent.
- **It does not touch SQLite's `begin_guarded`.**

## §5 — Reporting

A review-request package of its own, with a `README.md` entry point. Name what
you ran, over what population, and what you did not check. If step 1 cannot make
`1020` fire through the product's own paths, that is the headline finding.
