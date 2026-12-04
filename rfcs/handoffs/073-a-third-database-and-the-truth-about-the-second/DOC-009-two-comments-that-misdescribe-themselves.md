# `DOC-009` — two doc comments that misdescribe themselves

**Series**: `073`. **Opened**: 2026-12-04 by the architect, after `MDB-001`'s
acceptance and during the `0.75.0` candidate's own documentation sweep.
**Depends on**: nothing. Both edits are documentation only and touch no
behaviour.

**Why it exists.** This series' subject is a document that asserted something
false about itself and went fifteen releases without anyone noticing. Two
instances of exactly that were found inside the series' own work — one of them
the architect's specification gap, one of them a pre-existing drift in the
module whose entire job is catching this class. Closing the series on them is
the only consistent thing to do.

---

## §1 — Item 1: the guard that does not say what it cannot see

`crates/peisear-storage/src/placeholder_order.rs` scans **literal** query
strings. A placeholder that is *generated* and then interpolated into a call
site is invisible to it, and there is a live instance in the tree:
`dialect::stale_guard(n)` returns a fragment carrying `?{n}` on SQLite and
`${n}` on PostgreSQL, which a call site then formats into its own query. The
guard cannot see those marks and will not see a future one of the same shape.

**What is asked**: one paragraph in that module's own doc comment stating the
boundary — that the rule reads literals, that a generated-and-interpolated
placeholder is outside it, and that `stale_guard` is the instance this is
true of today. Nothing more; no new rule, no attempt to extend the scan.

**This is the architect's gap, not the unit's.** `DIA-005`'s handoff `§6`
asked for a guard over literal queries and did not say the doc comment had to
state the boundary. The unit built what was specified. The reason it is being
asked for now rather than waived is that a guard whose limit is unwritten
reads, to the next person, as a guarantee it does not give.

## §2 — Item 2: the stale-number catcher's own stale numbers

`crates/peisear-web/src/spec_scan.rs`'s module doc comment says rule (b)
checks the table against **"the 168 real entries"**, repeats that figure
("exactly 168 entries", and "not proven true of all 168" further down), and
refers to **"the eleven `NFR-A11Y-*` entries"**.

**Measured 2026-12-04, by the architect:**

| Claim in the doc comment | Measured | Method |
|---|---|---|
| 168 entries | **174** | Appendix A's own two grand total rows, `102` functional + `72` non-functional, cross-checked by `spec_scan`'s own 43 tests passing against that table |
| eleven `NFR-A11Y-*` | **12** | `grep -c` on the entry-marker form in `requirements.md` |

**What is asked**: correct both, and **prefer a form that cannot go stale
again** over a freshly-measured frozen number. The code already derives the
population; a doc comment that restates it is a second copy that drifts, which
is the same shape as the duplicated governing-status reader this series
already discussed.

**One thing to verify rather than assume.** That doc comment also says the
rule *"separately asserts the **population** it found (exactly the 25 known
segments, exactly 168 entries) so a pattern that silently matches fewer
entries fails loudly rather than passing quiet."* A search for the literal
`168` in that file found it **only in doc comments** — no `== 168`, no named
constant. So either the assertion is expressed without the literal, or the doc
comment claims a guard the code does not have. **Report which.** If it is the
second, that is a finding to hand back, not a hole to quietly fill: a missing
population assertion is a change to what the gate guarantees, and that is the
architect's call.

## §3 — Acceptance

1. Both doc comments corrected; no behaviour change in either crate.
2. Item 2 states how its figures were obtained, or — better — avoids
   restating a figure the code derives.
3. `§2`'s last question answered explicitly: does `spec_scan` assert its own
   population, in code, today? Name the line if it does.
4. `cargo fmt --all --check`, both feature `clippy` legs and the MariaDB leg
   clean; the per-crate block run and its figures reported as usual.
5. **No edit to `docs/specification/requirements.md`** — the `0.75.0`
   candidate is amending it at the cut, and a unit touching it now would
   collide.

## §4 — Non-goals

- Extending `placeholder_order.rs` to see generated placeholders. The scan's
  shape was decided in `DIA-005` and is not reopened here.
- Adding a population assertion to `spec_scan` if `§2` finds it missing.
- Any renumbering, any new `FR`/`NFR`, any `§10.x` entry.
