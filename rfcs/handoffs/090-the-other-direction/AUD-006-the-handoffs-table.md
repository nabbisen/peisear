# `AUD-006` — The handoffs table

**Round 2. Retire the table *and* correct what it was the only evidence
against.** `rfcs/README.md`. Rows **44, 45**.

## Read this before you delete anything

**Retiring the table alone makes the document worse, not better.** The
table is the only place in this repository that disproves two sentences
the document states as fact. Delete it on its own and the claims stand
with their disproof removed.

## What the table is

Measured 2026-12-29: **41 rows against 95 series directories** — a gap of
54. The table's own staleness note, dated 2026-11-26, says *"41
directories, the highest numbered `036`, while `rfcs/handoffs/` holds 75
— so 33 series are absent"*. **That note has itself drifted**: 75 is now
95. Rows still carry resolved operational claims — *"active, target
0.36.0"*, *"**blocks the 0.38.0 tag**"*, *"**holds a red gate**"* — about
releases that shipped roughly 50 versions ago. The document already
records that completing-or-retiring is the owner's call and that this is
*"an index trusted because nothing contradicts it."* The owner has now
decided: **retire**.

## Why retiring is safe — verified, so you need not re-derive it

- All **95** series directories have a `README.md`, and all **95** state
  their own governance: an RFC number, a `DEC-`, or *"not RFC-governed"*.
  The table is a derived view; nothing is lost with it.
- `rfcs/handoffs/` stays reachable without it, from `## Layout` and
  publicly from `docs/specification/README.md:47`.
- Nothing cites the table. `NFR-MNT-010` sources on `rfcs/README.md` as a
  whole — the lifecycle — not this section. Check this again before you
  commit; it is the one claim here whose falsification would change the
  unit.

## What must change with it — rows 44 and 45

- **`:18`**, in `## Layout`: `handoffs/` described as *"implementation
  companions, **keyed by RFC number**"*.
- **`:172-173`**, in `## Handoffs`: *"Handoffs have no lifecycle of their
  own. Their state is **inherited from the RFC number they are keyed
  to**."*

Both are false. **20 of the 41 rows read "Not RFC-governed"** — nearly
half of the only sample the document offers. Series are numbered in **a
sequence of their own**, which is why dodging the series-`013` /
RFC-`013` collision produced a directory called `0013-the-sprint-record`.
A handoff is keyed to a series number; *some* series are governed by an
RFC, many by a `DEC-`, and many by neither.

Replace both sentences with what is true: a series is numbered in its own
sequence, its own README states its governance and its state, and
`ROADMAP.md`'s *What ships next* says which release it targets.

## Acceptance criteria

1. The table is gone, replaced by one sentence pointing at
   `rfcs/handoffs/` and the series-README convention.
2. `:18` and `:172-173` no longer claim handoffs are keyed to, or
   inherit state from, an RFC number.
3. Re-measure before committing, and put the figures in the report:
   series directories, series READMEs present, series READMEs stating
   governance, and rows that read *not RFC-governed*. If any differs from
   41 / 95 / 95 / 20, **your figure wins** and the unit says so.
4. `grep -rn "README.md's handoffs\|handoffs table" .` finds no citation
   of the retired section outside frozen records.
5. `cargo test -p peisear-web --lib` green — rule 5 reads `rfcs/` minus
   `rfcs/handoffs/`, so `rfcs/README.md` itself is in that population.

## Out of scope

The series-number / RFC-number collisions themselves — series `046` vs
RFC `046`, and `handoffs/0013-` vs `handoffs/013-`. This unit **states**
that series have their own sequence; it does not renumber anything.
Whether to scope the two sequences formally is an open question with the
owner.

`RFC 000`'s own text, and the `## Layout` block's five-folder variant
rationale.
