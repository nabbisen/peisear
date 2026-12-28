# `PIN-002` — the flag leaves, both backends

**Series**: [`089`](README.md) — read its opening block before this file.
**Governs**: [`RFC 048 §5.3`](../../accepted/048-a-test-owns-its-database.md),
accepted 2026-12-27, carried from `RFC 045 §5.2` unshrunk.
**Depends on** `CLN-001` (accepted `9d2c74a`) and `OWN-001` (accepted
`5b039df`). **This is the last unit of `0.86.0`.**

## Why this exists

`--test-threads=1` was added to hold a shared database together. `ISO-001`
measured the alternative, `RFC 048` adopted it, and `OWN-001` landed it: the
two dialect modules now own their databases, so the reason for the pin is
gone. `PIN-001` measured the pin itself and found **the pin load-bearing on 2
of 45 lines**, for a fixture-isolation reason with a known in-repo answer, and
**the other 43 buying nothing measurable**. That answer is now in the tree.

## What changes

1. **`--test-threads=1` leaves `test.yml` and `.github/CONTRIBUTING.md`, in
   one commit.** `0.84.0` proved the two files identical on this flag, so
   leaving one behind would publish a contradiction.

   **Reconcile the count before you remove anything.** `grep -c` on
   2026-12-28 gives **48 matches in `test.yml`** — **47 commands plus one
   comment mention at `:1796`** — and **2 in `.github/CONTRIBUTING.md`**.
   `PIN-001` measured **45**; `OWN-001` added **2** (the duplicated
   `peisear-storage --lib` line under each backend, `:1297` and `:1800`), and
   45 + 2 = 47. **Re-derive that yourself rather than trusting this
   paragraph**, and if your own count disagrees, stop and report the
   disagreement — a miscount here silently changes what is being proved.

2. **The 2 load-bearing lines are the whole risk.** `PIN-001` named them and
   named the reason. Do not assume `CLN-001` and `OWN-001` between them have
   answered it: **check those two specifically, by name, and say so.** If the
   fixture-isolation reason still stands for either, **leave that line pinned
   and report why** — a partial unpin that is explained is a result; a full
   unpin that breaks a fixture is a red trunk.

3. **Do not touch the repeated `--lib` run.** `OWN-001` added it and it is
   `RFC 048 §2`'s reader. It keeps working unpinned: the pin sets thread count
   within one run, the reader is about the server not being reset between two.

## The cost figure — and the method is now part of the unit

`RFC 048 §4`'s cost figures were **withdrawn on 2026-12-28** as not
established. Read that bullet before you measure anything. The short version:
the same PostgreSQL `--lib` step was **41s, 14s and 48s** across four CI runs
on three commits that did not touch it, and the cache control that was meant
to rule this out is inverted — the fast runs are the ones whose cache restore
took *longer*.

So:

- **Take both arms inside one job, on one container.** Pinned and unpinned,
  back to back, in the same job, the way `OWN-001`'s doubled `--lib` line
  already proves is possible. A figure compared across runs measures the
  runner.
- **Replace `ROADMAP.md`'s 4.7×–9.7× extrapolation with that number**, and say
  plainly which arm ran first, since the second arm of any pair starts warm.
- **State what your figure does and does not cover.** One pair inside one job
  is one sample of a difference, not a distribution; if you can afford a
  second pair, take it, and if you cannot, say the sample size in the report
  rather than leaving it to be inferred.
- `CLN-001`'s own cost is **unmeasured and absorbed here** — the architect's
  `+79 s` for it was withdrawn on the same evidence. Do not restate it.

## What unpinning does to the shared database — record it

Unpinning puts **eight unguarded, concurrent `pool::migrate` callers on one
PostgreSQL database**: `con005_transaction_seam_tests.rs:55`'s seven, once per
test with no guard, plus `pool/tests.rs:490`. **It holds for one reason and
one backend**: `pool::migrate` is `sqlx::migrate!(…).run(pool)` with no
`set_locking(false)` anywhere in the workspace, so the migrator locks, and
**PostgreSQL's `pg_advisory_lock` is real**. `con005` is PostgreSQL-only
(`lib.rs:67`).

**Carry this as a standing bound in your report**: after `OWN-001`, **no
MariaDB test shares a database**, and none may be added — **MariaDB's
`GET_LOCK` is inert** (`RFC 045 §4.2`), so the same shape there would deadlock.
Verified again on 2026-12-28: every test reading `DATABASE_URL` directly is
PostgreSQL-gated (`pool/tests.rs:272`, `:490`, `:521`, `con005:56`); the one
`mariadb` cfg in `pool/tests.rs` is string parsing.

**Do not fix `pool::tests::migrate_reaches_version_26_from_a_fresh_database`.**
`RFC 048 §7` records it as a named holdout conforming to neither form of the
rule, with its fix deliberately not taken in this release.

## Two things to watch for, from the units before you

- **A 32-database transient.** `OWN-001` read 32 `peisear_it_*` databases on
  its MariaDB container with **no test process running**; five rechecks over
  10 seconds read 0 and it never recurred, and it appears in none of its eight
  measured before/after pairs. No mechanism explains it. **Count leaked
  databases before and after every run you take here**, and if you see it,
  capture the server's own process list at that moment rather than rechecking
  first — unpinning is exactly when it would matter.
- **`CLN-001`'s swallowed errors.** The MariaDB `Drop` body wraps its
  `information_schema.processlist` query in `if let Ok(ids)` and each `KILL` in
  `let _ =`, immediately before the `DROP DATABASE` whose hang was that unit's
  third defect. If anything here hangs on a drop, look there first.

## Proof required

- **The documented block green unpinned**, per `DEC-007` — per crate and per
  target, never `cargo test --workspace`. The block is 45 invocations as
  documented, 38 of them `peisear-web --test` targets; derive the list the way
  `test.yml` derives it rather than typing it.
- **Both backends' `--lib` green unpinned, twice consecutively** against a
  server that is not recreated, with the **`1062` / `1213` / `23505` census
  from each log, zeroes included**.
- **Zero leaked `peisear_it_*`**, counted on the server before and after.
- **The timing pair, inside one job**, as above.
- **The two load-bearing lines answered by name.**
- `fmt`, and **clippy for all three feature sets** — default, `postgres`,
  `mariadb` — each exit 0.
- `test.yml` re-parsed as YAML after the edit.
- **Where every number was taken**, per run, with the dev machine's core count.

## Bounds

- Nothing in `.github/` beyond removing this flag. No new job, no matrix
  change, no service-container change, no concurrency group.
- No product path, no `pool::connect` defaults, no row identifiers, no change
  to `connect_isolated_test_database`. `0.86.0` stays the third consecutive
  release with nothing user-visible.
- No force-push, no tag, no publish, ever.
- **If this unit stops, say so and stop.** A trunk that is red because the pin
  left is worse than a release that ships pinned, and `0.86.0` can cut with the
  pin in place if that is what the measurement says.

## What happens after

Report in a package directory under `.git-exclude/review-request/` with
`README.md` as its entry point, and name that path in your reply. **This is
the last unit in the series** — when it is accepted, `0.86.0` goes to the
owner for the cut, which is exit criterion 7 and his alone.
