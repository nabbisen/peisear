# 073 — A third database, and the truth about the second

**Governing RFC**: [`rfcs/accepted/028-a-third-database-and-the-truth-about-the-second.md`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md),
**accepted 2026-12-03** by the owner, without amendment.
**Five units**, reviewable separately:
[`DOC-008`](./DOC-008-the-front-door-tells-the-truth.md) — the README's
15-release-old denial — [`SUP-005`](./SUP-005-the-guard-that-fails-today.md) —
the check that would have caught it —
[`DIA-005`](./DIA-005-one-order-for-every-placeholder.md) — one placeholder
order on all three backends, **opened mid-series on the dev team's own
finding** — and
[`MDB-001`](./MDB-001-mariadb-schema-and-implementation.md) — MariaDB's schema
and the third implementation of the storage interface. A fifth,
[`DOC-009`](./DOC-009-two-comments-that-misdescribe-themselves.md), was opened
after `MDB-001`'s acceptance: **two doc comments that misdescribe themselves**,
found during the `0.75.0` candidate's own sweep.
*Corrected 2026-12-04: this read “Three units” and omitted `DIA-005` after that
unit was inserted. A handoff index that miscounts its own units is the defect
this very series exists to fix, in the architect's own file.*
**Release**: `0.75.0` — row **authorized 2026-12-03**, **re-scoped and
re-authorized the same day**; `RFC 028` **accepted 2026-12-03**. **The cut is
the owner's.** *Corrected 2026-12-05: this read “has not been asked for”,
true when the series opened. The candidate was built on 2026-12-04, held its
own criterion 7 for `DOC-009`, and the recommendation to cut was put to the
owner on 2026-12-05. **The release is awaiting that decision and nothing
else** — no unit in this series owes anything.*

---

> **✓ Series `073` is closed.** All five units are accepted and closed — the
> three opened at acceptance, `DIA-005` (2026-12-04) and `DOC-009`
> (2026-12-05), both opened mid-series. **Nothing is outstanding against any
> unit, and no further round is expected of the dev team for this series.**
> All four entry criteria were met before any unit started.
> Criterion 1: `RFC 028` is in `rfcs/accepted/` — the path is named at the top
> of this file, which is the form the criterion's own machine check will read
> once that check is written. Criterion 2: the RFC's questions are **resolved
> in the document** — `§3` the engine and version range, `§4` each
> difference's form, `§5` the six conditions — and the load-bearing ones were
> **verified against a real MariaDB 11.8.10 before the RFC was written**, not
> deferred into this series. Criterion 3: this directory. Criterion 4:
> `0.74.0`'s amendments were applied at its own cut.
>
> **What is *not* authorized is the cut.** Accepting an RFC, authorizing a row
> and approving a cut are three decisions in this project; the first two are
> taken. `DEC-056`'s four legs — signed tag, pushed tag,
> `cargo publish --workspace`, `gh release create --verify-tag` — run only
> after exit criterion 7 and **never by the dev team**. Build, test, hand back.
>
> **⚠ Do not touch `docs/specification/requirements.md`.** `MDB-001` will want
> to: a third backend touches `NFR-CMP-007`, `NFR-REL-011` and the `SUP`
> family. **Those edits happen at the cut and are the architect's**, per
> `DEC-028`. No unit here spends a new `FR`/`NFR` number or opens a `§10.x`
> entry. If you believe one is needed, that is an escalation, not an
> implementation decision.

## What this series is

**The owner asked whether peisear supports only SQLite, and whether it could
serve several users at once. Two of the three premises were already true in
the product — and the front door denies one of them.**

**PostgreSQL has been a supported configuration since `0.59.0`**
(`NFR-CMP-007`, `Implemented`; `RFC 021` is where the word *supported* is
defined, under the owner's own direction *"make PostgreSQL real"*).
**`README.md:149` says in bold that it is *"not yet a supported
configuration"*** — written at `0.56.0` (`4f65dea`, 2026-10-22), **15 minor
versions** ago, while `docs/operations/scaling.md:106` states the opposite in
the same repository. **The owner read his own README correctly.** That is
`DOC-008`, and `SUP-005` is the check that would have caught it.

**MariaDB is genuinely absent** — 0 occurrences of `mariadb` or `mysql`
anywhere outside this series. That is `MDB-001`.

**The several-users premise needs no work and no unit addresses it**:
`Admin`/`Member`/`Viewer` roles, sessions, WAL journal mode with a 5-second
`busy_timeout`, `optimistic_lock_guards.rs` and
`session_generation_write_race.rs` as tested modules, and `scaling.md:29`
stating honestly that reads run concurrently while writes serialise.

## Working rules for this series

These reach you only through this file, so they are stated rather than
assumed:

- **The storage interface already exists. Do not redesign it.** An earlier
  scoping of this release proposed building *"an operation-level storage
  interface"*, and **the owner authorized it before the architect withdrew it
  the same day**: the interface is already there, and it is **6 items** in
  `crates/peisear-storage/src/dialect.rs`, each declared once per backend —
  the `Database` and `Pool` types, `for_update`, `sql`, `stale_guard`,
  `translate_trigger_error`. `MDB-001` adds **a third implementation of those
  six**, beside a third migration set. **If you find yourself wanting to
  change the interface's shape, that is an escalation**, and `RFC 028` `§6`
  records why the redesign was refused.
- **MariaDB, not MySQL, and the difference is load-bearing.** `RFC 028` `§3`
  excludes MySQL on two measurements: `BEFORE UPDATE OF <column>` is a MariaDB
  extension MySQL does not have, and MySQL 8 has no `RETURNING`. **Nothing was
  run against MySQL.** Do not add a `mysql` feature, a `mysql://` scheme
  branch, or documentation implying MySQL works.
- **Everything in `RFC 028` `§2` is an observed result on MariaDB 11.8.10 —
  use it, and re-verify anything you rely on.** The codes `PE001`–`PE005`
  travel out of band through `SIGNAL SQLSTATE` and `sqlx` surfaces them via
  `code()`; `BEFORE UPDATE OF <column>` is honoured; a multi-statement trigger
  body applies through `sqlx` without `DELIMITER`. **`§5` lists six things
  that were *not* verified and are acceptance conditions, not discoveries.**
- **`TEXT` cannot be a key column on MariaDB, and the obvious workaround does
  not compose.** `ERROR 1170` for `TEXT PRIMARY KEY`; a prefix key
  `PRIMARY KEY (id(64))` is accepted; **a foreign key referencing a prefix key
  fails** with `ERROR 1005 … errno: 150`. The schema's **12** `TEXT PRIMARY
  KEY` columns and **30** `REFERENCES` lines become `VARCHAR(n)` with
  **per-column** lengths — ids are `Uuid::new_v4().to_string()` (36
  characters), but `view_key` and `kind` are bounded vocabulary strings. **One
  global length is not the answer; justify each.**
- **A guard before a green run, and for `MDB-001` that means each of the 11
  trigger rules individually.** This project does not ship a rule it has not
  seen fail. `RFC 028` `§2` proved the *mechanism*, not the eleven rules.
  **The direct lesson is recorded in the RFC itself**: the architect's first
  probe created a trigger without `DELIMITER`, the body was truncated, the
  `CREATE` failed, a `head -5` hid the error, and the next `INSERT` **succeeded
  silently against a trigger that was not there.** Assert that each rule
  *rejects* what it must reject, against a real server, before trusting it.
- **Editing a gate means running that gate.** `SUP-005` adds a check to
  `peisear-web`'s scan suite, which is itself a CI gate's source. Reading the
  other call sites is not enough: the test has to run red, then green.
- **Re-derive anything this document numbers.** **Two figures in this
  release's own earlier scoping were wrong and were withdrawn** — a "`14`
  `RETURNING` clauses" that is **1** (the grep counted doc comments), and a
  characterisation of the seam as a text rewriter that its own crate-internal
  surface contradicts. Every figure here was measured 2026-12-03; re-measure
  before you rely on one, and **say so when it differs**.
- **Quote the runner, not a grep**, for any count a unit states. The `14` above
  is exactly what a grep does to a careless reader.
- **`dialect.rs`'s own doc comment carries a stale figure, and `MDB-001`
  fixes it.** It records **131** production
  `sqlx::query`/`query_as`/`query_scalar` call sites (2026-10-17) as *"the
  figure that matters for what a dialect module would need to abstract"*.
  Re-derived by that same stated method today: **175** (80 / 63 / 32), and
  **224** including the crate's own tests. Correct it **and record the method
  beside the figure.**
- **Nothing published may cite `.git-exclude/`.** `docs_scan` enforces it and
  it rejected the first draft of `RFC 028` for exactly this. If you need to
  describe a local probe, write out the method instead of the path.

## What the architect owes this series

- The row's authorization and the RFC's acceptance. **Both done** —
  2026-12-03, with the row authorized, withdrawn, re-scoped and
  re-authorized the same day, and the RFC accepted without amendment.
- The verification `RFC 028` `§2` rests on. **Done before the RFC was
  written**, against MariaDB 11.8.10 and `sqlx` 0.8's MySQL driver.
- **At the cut, per `DEC-028`**: whatever the register owes for a third
  backend — `NFR-CMP-007`'s scope, `NFR-REL-011`'s walk, the `SUP` family —
  plus both specifications' Appendix C rows and `external-design.md`'s
  `Covers release` field, **which is updated at every cut whether or not
  anything is amended**. **Still owed.**
- The release recommendation at exit criterion 7, and the owner's approval of
  the cut. **Not yet.**

## Units

| ID | Handoff | What it is | Status |
|---|---|---|---|
| `DOC-008` | [the front door tells the truth](./DOC-008-the-front-door-tells-the-truth.md) | `README.md`'s PostgreSQL paragraph corrected to the measured status and made to **point rather than repeat**, per the convention the ROADMAP's `### PostgreSQL backend` section already states; every non-historical document swept for support-status assertions, `changelog/` and `docs/specification/history/` left dated. **Independent of the other two and ships regardless** | **Closed** — 1 round |
| `SUP-005` | [the guard that fails today](./SUP-005-the-guard-that-fails-today.md) | A scan rule that fails on the current `README.md`: no non-historical document may deny a configuration's support while the register says `Implemented`. **The plant is the tree as it stands**, which is the easiest red state this project has had. Must run red **before** `DOC-008` lands, or ordered after it with the red state captured | **Closed** — 4 rounds |
| `DIA-005` | [one order for every placeholder](./DIA-005-one-order-for-every-placeholder.md) | **Added 2026-12-04, from `MDB-001`'s own finding.** Every production query renumbered so its placeholders read strictly left to right `1, 2, 3, …` with no repeats and its `.bind()` calls in that order — 26 sites in 9 files. MariaDB has no placeholder numbering, so the naive digit-strip would bind the wrong value to the wrong column at 16 of them **silently**. Carries a guard so the 27th cannot happen, and a per-site discriminating test, because the risk is to **SQLite and PostgreSQL**, which ship today | **Closed** — 2 rounds |
| `MDB-001` | [MariaDB schema and implementation](./MDB-001-mariadb-schema-and-implementation.md) | The `mariadb` feature with its `compile_error!` guard, a third implementation of the 6 interface items, the migration set for 16 tables with `VARCHAR` keys, the 11 trigger rules carrying `PE001`–`PE005` through `SIGNAL SQLSTATE`, and the single `RETURNING` site restructured so no backend depends on it | **Closed** — **one implementation review round**, preceded by a scope decision on the placeholder hazard this unit found and reported *before* writing any MariaDB code (that finding became `DIA-005`). The one documentation item it was accepted closing on landed as `DOC-009` `§1`; the gap was the architect's specification, not this unit's work |
| `DOC-009` | [two comments that misdescribe themselves](./DOC-009-two-comments-that-misdescribe-themselves.md) | **Added 2026-12-04, after `MDB-001` was accepted.** Two doc comments asserting something false about themselves: `placeholder_order.rs` does not say that it cannot see a generated placeholder (the architect's own specification gap), and `spec_scan.rs` — the module whose job is catching stale numbers — carries `168` entries and `eleven` A11Y entries where the register holds **174** and **12**. Documentation only. | **Closed** — 1 round, accepted 2026-12-05. Both doc comments corrected; the population question in its `§2` was answered **and the answer corrected the architect's framing of it** — the entry-count guarantee is real and maintained in `spec_scan::tests::requirement_entries_is_174_on_the_real_tree`, and the old doc comment had misdescribed *where it lives*, not whether it exists |

**Order**: `DOC-008` and `SUP-005` are closed — `SUP-005` saw its red
state before `DOC-008` landed, as required. **`DIA-005` lands before
`MDB-001`**: it changes production queries on the two backends that ship
today, while `MDB-001` is additive, and the two must be separately
reviewable and separately revertable. **`DOC-009` was last and depended on
nothing** — opened after the other four closed, and the `0.75.0` candidate
**held its own criterion 7 for it** rather than cutting around it, because
`MDB-001` was accepted on the understanding that this series closes when the
guard's boundary is written down. **That hold was released on 2026-12-05 when
`DOC-009` was accepted.** One commit per unit, per exit criterion 1.

**What this series does not contain**, each recorded in `RFC 028` `§6` with
its reason: runtime backend selection (reverses `RFC 026` `§6`, and is the one
change that would make every published artefact serve every backend); a second
published archive or container tag; `peisear migrate`; MySQL; and any work on
simultaneous access.
