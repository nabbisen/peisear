# `AUD-011` — The pages rule 11 will fail

**Round 2. Added 2026-12-29, after `RFC 049`'s Decision 1 was measured.**
Without this unit, `AUD-009` lands red.

## Why this unit exists

`RFC 049` Decision 1 settles rule 11's population by **derivation**: a page
is in scope exactly when it already names at least one backend the register
calls `Implemented`. Measured over `docs/`, that population is **19 pages,
of which 10 fail today**.

Six of the ten are corrected elsewhere in this series — errata rows 13, 14,
15 and 40, plus `workspace-layout.md` under `AUD-005` and
`observability.md`, whose backend coverage `AUD-002` now adds alongside its
`/health` rewrite. **Four were in no unit at all.** This unit is those four.

The series as first scoped could not have made rule 11 green. That was a
scoping error in the handoff, found by measuring the rule's population
instead of asserting it — the same direction this whole series is about.

## Scope — exactly four pages, derived not invented

Counts are lines matching `sqlite` / `postgres` / `maria`, case-insensitive,
measured 2026-12-29 with `AUD-001` applied:

| Page | sqlite / postgres / maria |
|---|---|
| `docs/operations/deployment.md` | 4 / 0 / 0 |
| `docs/operations/data-retention.md` | 2 / 0 / 0 |
| `docs/getting-started/first-run.md` | 2 / 0 / 0 |
| `docs/getting-started/build-from-source.md` | 1 / 0 / 0 |

Each names SQLite and **neither** other backend. None is a wrong statement
about SQLite; each is a page whose database guidance silently covers one
backend of three.

**Re-measure before editing.** If your count differs from the table, your
measurement wins and the unit says so.

## What each page needs

For each of the four, choose **one** of the two outcomes `RFC 049` allows,
and say which you chose and why:

1. **Name every `Implemented` backend** where the page's database guidance
   needs it; or
2. **Declare its single scope**, on its own line, in the one fixed shape
   `RFC 049` Decision 2 defines:
   `**Backend scope**: this page covers the <Backend> backend only.`

Option 2 is the honest answer only when the page genuinely is
backend-specific. **It is almost certainly wrong for all four here** —
`deployment.md` and `first-run.md` are read by every operator whatever
backend they chose, and `build-from-source.md`'s single mention is the
default *feature*, where the correct fix is to name all three features.
`data-retention.md` describes retention procedure, which differs per
backend. Do not reach for the scope declaration because it is the shorter
edit.

## Acceptance criteria

1. All four pages name every backend the register calls `Implemented`, or
   carry the scope declaration in `RFC 049`'s exact shape. State which, per
   page, with the reason.
2. The derived population is re-measured after the edits and **every one of
   the 19 pages either names all three or declares a scope** — or the report
   names each remaining failure and which unit owns it. This is the check
   `AUD-009` depends on, so it must be run here, not assumed.
3. `cargo test -p peisear-web --lib` green — the full suite, not a filtered
   subset, and read the real exit code rather than a pipe's.
4. `mdbook-linkcheck2` green.
5. No claim about SQLite is weakened to make room for the others. These
   pages are correct about SQLite; they are incomplete about the rest.

## Out of scope

The six pages other units own — rows 13, 14, 15, 40, `AUD-005`'s
`workspace-layout.md` and `AUD-002`'s `observability.md`. Do not edit them
here; report any that still fail after their own unit lands.

**Correction, 2026-12-29, by the architect: that last instruction was
unsatisfiable, and `AUD-009` was right to break it.** Rule 11 lands
**green, in this same series**. A page reported-but-unfixed therefore
leaves only two outcomes — a red gate, or an exception carved into the
rule, which `RFC 049` and `DOCS-005` both forbid. *"Report, don't edit"*
and *"rule 11 lands green"* cannot both hold, so this clause made the
correct action a deviation and the compliant action impossible.

**Two pages hit exactly that.** `docs/operations/README.md` (row 14) and
`docs/guides/README.md` (row 15) were both in the original 19-page
measurement as failing, and both were assigned here to other units — but
**rows 14 and 15 asked for something else**: row 14 for *"your SQLite
database"* → three backends, row 15 for PostgreSQL presented as
still-to-land. Neither asked for backend coverage. `AUD-002` executed both
correctly and both pages still failed rule 11; row 15's own correct fix is
what produced `guides/README.md`'s `(0/1/1)` shape. Measured:
`(0/1/0)` at `37bfd47^`, `(0/1/1)` at `37bfd47`, `(1/1/1)` at `3890da2`.

**The scoping error is the architect's**, and it is the same one that
created this unit: *"the page is in a unit"* is not *"the page's rule 11
gap is assigned."* `AUD-009` fixed both with one line each, rejected an
exception twice, and named the reverted draft that tried one.

Narrowing rule 11's population so these pages fall outside it. That is the
one move `RFC 049` and `DOCS-005` both forbid.
