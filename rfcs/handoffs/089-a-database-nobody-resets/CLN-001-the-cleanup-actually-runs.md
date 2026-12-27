# `CLN-001` — the cleanup actually runs

**Series**: [`089`](README.md) — read its opening block before this file.
**Governs**: [`RFC 048 §5.1`](../../accepted/048-a-test-owns-its-database.md),
accepted 2026-12-27.
**This unit goes first, and it may stop the release. Stopping is a permitted
outcome, not a failure** — `RFC 048 §8` says so in those words.

## Why this exists

`pool::connect_isolated_test_database()` creates a database named
`peisear_it_<uuid>` per test and migrates it. Dropping the handle is supposed
to drop the database. It does not.

Both `impl Drop for TestDatabase` bodies — `pool.rs:430` under `mariadb`,
`pool.rs:537` under `postgres` — take the pool, clone the name and the admin
URL, and hand the whole teardown to **`tokio::spawn`**. Under
`#[tokio::test]` the runtime is dropped when the test function returns, so the
spawned task is **never polled**. The code is honest about it: the doc comment
at `pool.rs:526-533` calls the cleanup *best-effort* and compares it to the
`/tmp` leftovers `tests/common/server.rs` accepts for SQLite.

**The harm is not wasted space. It is false reds, and it has already been
paid.** Three measurements, all in this repository:

- `ROADMAP.md:340`, **measured 2026-12-06**: one `peisear-storage --lib` run
  against a real `mariadb:11` left **6** `peisear_it_*` databases behind.
- `ROADMAP.md:2255`, **measured 2026-12-07**: a review round's repeated
  MariaDB runs left **56** `peisear_*` databases on one server, and on that
  server `peisear-storage --features mariadb --lib` reported **1 failed**
  (`moving_a_sub_issue_alone_to_another_project_is_refused_on_this_backend`,
  MariaDB `1062`). **Against a fresh server, the same commit and the same
  command gave 53 passed, 0 failed**, matching CI exactly. *This series spent
  five rounds mistaking a real defect for a flake; a harness that invents reds
  is the same hazard pointing the other way.*
- `ISO-001`, on branch `measure/iso-001`: **32** leaked per
  `peisear-storage --lib` run on PostgreSQL, **64 after two runs, zero
  cleaned**. Those figures are what `OWN-001` will produce once isolation is
  adopted — **they were taken with isolation already in place, not on
  today's `main`, whose own figure was never measured.** Do not restate them
  as `main`'s.

`OWN-001` moves **37 more tests** onto this pattern. That is why this unit is
first and not second.

## What must change

`TestDatabase`'s cleanup must actually drop the database it created, on both
backends.

**The mechanism is yours to choose and yours to justify.** A cleanup needing
no call-site changes is possible if `Drop` hands the work to a runtime that
outlives the test's own — that is a hint, not an instruction, and if you find
a better shape, take it and say why in the report
(`RFC 048` was written by someone whose own better idea was wrong six times
this month).

**`RFC 042 §7`'s dismissal is not binding here, and you should read it
anyway.** It declined this fix because *"cleanup in an async `Drop` is
continuous cost for a cost CI does not pay"* — CI runs both servers as per-job
service containers, so the leak is **contributor-only**. That half is true.
`ROADMAP.md:2255` is the answer to it: the cost landed on a contributor's
machine and was read as a code defect.

## The one thing that stops this unit

**If the only cleanup that works requires every *test* to act — to hold the
handle and call something at the end — then say so and stop.** Do not write
it. That is a change to the contract, not to a function, and it is a larger
piece of work than `0.86.0`.

For scale, measured rather than guessed:
`connect_isolated_test_database` is called at **19 sites in 8 files**
(`grep -rc`, 2026-12-27), and `peisear-web`'s harness holds its handle in
`TestApp`'s **private `_test_database`** field
(`crates/peisear-web/tests/common/server.rs:58` and `:63`) — the leading
underscore is there because **no test touches it**. So 19 sites is the real
population for a mechanical change, and 19 sites would **not** stop this unit.
What stops it is the contract changing, not the count.

## Proof required — two parts, and the second is the new one

1. **A completed run leaves zero.** Count `peisear_it_*` on the server
   **before and after** a full `peisear-storage --lib` run, on **both**
   backends, against a **persistent** server that is not recreated between the
   counts. Before and after, both numbers, in the report.
2. **State what your mechanism does not survive.** A cleanup that runs in
   `Drop` cannot survive a kill, a `Ctrl-C`, or a cancelled CI job — and this
   project has already had a job cancelled under it. So either **show that an
   interrupted run also leaves zero**, or **record the gap plainly**. The harm
   above is accumulation *across* runs, so a mechanism that covers only
   orderly exits bounds it for a contributor who never interrupts a test, and
   that is discipline, which is the thing `RFC 048 §3` is about.

Both parts are reported whichever way they come out. A recorded gap is an
acceptable outcome; an unstated one is not.

Also required, as for every unit in this series:

- `fmt`, and **clippy for all three feature sets** — default, `postgres`,
  `mariadb` — each exit 0. The default line alone cannot lint these files:
  `dialect.rs` compiles both modules out.
- The per-target block for anything touched, per `DEC-007` — **per crate and
  per target, never `cargo test --workspace`**.
- **Where every number was taken**, per run, with the dev machine's core
  count. `ISO-001` set that standard; keep it.

## What is banned

- **Any change to `.github/`.** Not the pin, not a repeated run, not a
  service-container setting. `PIN-002` and `OWN-001` own those.
- **Adopting isolation.** That is `OWN-001`. This unit touches the cleanup
  only.
- **Touching `pool::connect`'s product defaults, any product path, or
  anything a user runs.** `0.86.0` is the third consecutive release with
  nothing user-visible, and it stays that way.
- **Deleting or weakening a test to make a count come out right.**
- **`cargo test --workspace`**, and any target directory under `/tmp` — that
  path is `tmpfs`, i.e. RAM; use `.git-exclude/tmp/` via `CARGO_TARGET_DIR`
  and **remove it when this round closes**.
- **Force-pushing, tagging, or publishing.** None of those are the dev team's
  at any time.

## What happens after

Report to the architect in the usual place — a package directory under
`.git-exclude/review-request/` with `README.md` as its entry point — and name
that path in your reply, since nothing is relayed until it is named.

If this unit lands, `OWN-001` is written next and isolation follows. If it
stops, **say so plainly and stop**: the release is re-scoped around that, and
`RFC 048 §8` has already authorized that outcome.
