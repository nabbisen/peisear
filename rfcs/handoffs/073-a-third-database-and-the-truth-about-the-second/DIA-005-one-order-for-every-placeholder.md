# `DIA-005` — one order for every placeholder

**Series**: `073`. **Unit**: `DIA-005`, added 2026-12-04, **landing before
`MDB-001`**. **Governing RFC**: `RFC 028`. **Opened because of a finding the
dev team made before writing any MariaDB code**, reported in that unit's own
blocked package and verified by the architect at source.

---

## §1 — The finding, and whose it is

`MDB-001` was asked to add a `mariadb` branch to `dialect::sql`. Before
writing it, the unit probed a real `mariadb:11` server and established that
**MariaDB's wire protocol has no placeholder numbering at all** — `?` is
purely positional, the Nth `?` in the text taking the Nth `.bind()` call.
SQLite and PostgreSQL both address *by number*: `?2` / `$2` means argument
slot 2 wherever it sits in the text, and may appear more than once.

This codebase relies on that addressing, and says so. `dialect::sql`'s own
PostgreSQL doc comment:

> a `?N` may appear more than once … so there is no renumbering to do, only
> the leading character

So the obvious MariaDB branch — strip the digit from every `?N` — is wrong in
two ways, and only one of them is loud:

- **Reuse** (a number appearing twice): the stripped text has more `?` marks
  than there are `.bind()` calls, which fails at the first execution with
  `1210 (HY000) Incorrect arguments to mysqld_stmt_execute`. Wrong, but it
  cannot pass CI quietly.
- **Out-of-order** (a later number's mark sitting earlier in the text — the
  everyday shape being `UPDATE … SET col = ?3 WHERE id = ?1`): the mark count
  still matches the call count, **so nothing errors and MariaDB binds the
  wrong value to the wrong column.** This is the one that matters.

**The credit is the dev team's**, and so is the discipline: it probed both
engines rather than reasoning from documentation, read every flagged site in
full call-site context, and removed two sites from its own list that compose
correctly once joined with their callers' text
(`personal_metrics.rs:57`'s conditional fragment, and
`issues.rs:1007`'s `PLANNED_WINDOW_OVERLAP_PREDICATE`, whose doc comment's
claim about its two callers was checked and holds). A grep that stopped at
the literal would have reported 28 and had the wrong two on the list.

## §2 — Why this is its own unit, landing first

**The two halves have opposite risk profiles.** Renumbering placeholders
changes production queries on **SQLite and PostgreSQL — the two backends real
installs run today**. Adding MariaDB is additive and cannot affect an existing
install. Bundling them would mean a revert of a MariaDB problem also reverts
query changes users depend on, and that a review of the risky half competes
for attention with a much larger additive change.

**The alternative designs were considered and rejected, so the choice is on
the record:**

- *A smarter `sql()` that repairs the numbering for MariaDB* — impossible as a
  text-only transform. The function sees the SQL text and never the caller's
  bind order, so it cannot know which textual mark wants which slot.
- *`sql()` returning a bind permutation for callers to apply* — would make the
  seam carry a second concept and touch the bind chain of roughly 295 call
  sites to fix 26. Worse by every measure the owner has stated, and it widens
  the 6-item interface that `MDB-001` `§10` is explicitly told not to redesign.
- *Renumbering the 26 sites* — one convention, true on all three backends at
  once, with the dialect branch left as the mechanical digit-strip it was
  always going to be. **Chosen.**

## §3 — The contract this unit establishes

**Every placeholder in every production query reads strictly left to right as
`1, 2, 3, …`, with no number repeated, and the `.bind()` calls appear in that
same order.** A value needed twice is bound twice, under two numbers.

This costs nothing on SQLite or PostgreSQL — argument slots are filled by call
order either way — and it is the only shape MariaDB's positional model can
execute correctly. After it holds, all three backends agree on one reading of
the same text, which is the point of the unit's name.

## §4 — The 26 sites

The dev team's own list, reproduced because it is the work product and the
unit should not re-derive it from nothing. **The architect's independent scan
found 20 of these 26** by matching inline raw strings passed to
`dialect::sql(`, and missed six — `issues.rs:935`, `project_health.rs:175`,
`personal_metrics.rs:200`, `personal_metrics.rs:348`, `sprints.rs:204`,
`projects.rs:167` — because each is built with `format!` or held in a
`#[cfg(feature = …)]` `const` rather than written inline. **The dev team's
figure is the better one**; the architect's narrower scan is recorded as a
floor and as the reason a literal-only method is not sufficient here. Line
numbers below may sit one or two lines from the `sqlx::query*` call depending
on where the match is anchored; the function, not the line, is the address.

**Reuse only** (loud under naive stripping): `issues.rs:935`,
`project_health.rs:175`, `projects.rs:52`, `search.rs:92`, `search.rs:149`,
`sprints.rs:818`, `sprints.rs:1446`, `user_capacities.rs:155`,
`user_capacities.rs:186`, `user_capacities.rs:300`.

**Out-of-order** (silent wrong-value risk): `issues.rs:358`, `issues.rs:457`,
`issues.rs:587`, `issues.rs:700`, `personal_metrics.rs:200`,
`personal_metrics.rs:348`, `projects.rs:167`, `sprints.rs:204`,
`teams.rs:318`, `teams.rs:424`, `teams.rs:509`, `user_capacities.rs:487`,
`users.rs:127`, `users.rs:176`.

**Both**: `project_health.rs:244`, `projects.rs:93`.

`users.rs:127` is the `change_password` site `MDB-001` `§6` already names for
its `RETURNING` restructuring. **Do the renumbering here and leave the
`RETURNING` work to `MDB-001`**, so each commit carries one reason.

## §5 — The acceptance criterion that matters most: a test that would notice

**A renumbering can be wrong in exactly the way it is meant to prevent, on the
two backends that are already shipped.** A scrambled `.bind()` order compiles,
passes `clippy -D warnings`, and passes any test whose fixture values cannot
tell the columns apart — two ids that are both `"test"`, a `WHERE` that still
matches, an assertion that only counts rows.

So, for each of the 26 sites:

1. **Name the existing test that would fail if that site's binds were
   scrambled**, and say what makes it discriminating — distinct fixture values
   per bound column, and an assertion that reads the columns back.
2. **Where no such test exists, add one** before renumbering the site.
3. **Where a test exists but is not discriminating** (same-valued fixtures, or
   assertions that only count), say so and make it discriminating.

**State this as a table of 26 rows, one per site, in the report.** A summary
figure is not evidence here: the whole risk is the handful of sites whose
tests would pass either way, and only a per-site list shows which those are.

The suite runs against both shipped backends, so a discriminating test closes
the risk on both at once.

## §6 — The guard, planted red before the renumbering

A one-time fix of 26 sites leaves nothing stopping the 27th. Add a mechanized
rule, in the established pattern:

**No production query text in `peisear-storage` may contain a `?` followed by
a digit.** Scan the crate's own `src/*.rs`, judge string/query text rather
than comments, and keep `dialect.rs` itself out of scope — it is where the
`?N` → `$N` transform and its doc comment live, and it is the one file that
must still name the old form.

Requirements on the guard:

- **Planted red before the renumbering lands**, against one of `§4`'s real
  sites, with the failing output quoted in the report. A guard first seen
  green is not evidence of anything — the standard `SUP-005` set in this same
  series.
- **Named exceptions, if any are needed, listed in the rule's own doc comment
  with the reason**, not silently skipped.
- The report says which file the rule lives in and why there rather than in
  `docs_scan`'s family, which scans documents and not SQL.

A `debug_assert!` in the MariaDB branch is welcome as a second line, but the
guard is the requirement: it runs on every `cargo test` on every backend,
including the two that would otherwise never notice.

## §7 — What this unit is not

- **Not a redesign of the 6-item dialect interface.** `Pool`, `Database`,
  `sql`, `stale_guard`, `for_update` and `translate_trigger_error` keep their
  shape. No new concept crosses the seam.
- **Not the MariaDB branch itself**, and not any `migrations-mariadb/` file.
  `--features mariadb` may still be unbuildable when this unit lands; that is
  `MDB-001`'s to finish.
- **Not a rewrite of query logic.** Only the numbering of placeholders and the
  order of `.bind()` calls change. If renumbering a site seems to require
  changing what it asks the database, stop and report instead — that is a
  finding, not a step.
- **Not `users.rs`'s `RETURNING` restructuring**, per `§4`.

## §8 — Acceptance

1. All 26 sites renumbered to `§3`'s contract; one commit, per exit
   criterion 1.
2. `§5`'s 26-row table, each row naming a discriminating test — pre-existing
   or added in this unit.
3. `§6`'s guard, with its red state quoted from before the renumbering.
4. `cargo fmt`, both `clippy` legs, and the `DEC-007` block, with the figures
   quoted from the runner. The block's own total moves by however many tests
   `§5` adds; say which.
5. The conformance suite green on **both** shipped backends — this unit's
   whole risk is to them.
6. No document under `docs/` or `rfcs/` claims MariaDB works as a result of
   this unit. It does not; `MDB-001` has not landed.
