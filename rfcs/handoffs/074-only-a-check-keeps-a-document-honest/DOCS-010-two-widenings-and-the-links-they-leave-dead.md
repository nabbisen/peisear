# DOCS-010 — Two widenings, and the links they leave dead

**Series**: [`074`](./README.md) · **Governing RFC**:
[`029`](../../accepted/029-only-a-check-keeps-a-document-honest.md) `§3.4`
**Status**: open. One round expected.
**The decisions here are already the owner's, taken 2026-11-26. This unit
writes no new policy** — it writes the code two settled rules never got.

## §1 — the two widenings, quoted from the module that admits to lacking them

`changelog_scan.rs`'s own doc comment records both, *"so a green run is not
read as covering them"*:

- **Rule 4 does not look at an archive's own links at all.** Rule 4 checks that
  `CHANGELOG.md` links each `changelog/<name>` and that the target exists. It
  never follows the relative links **inside** an archive, and a number of those
  are dead — every relative link the `DEC-055` moves carried.
- **Rule 6 accepts the workspace version's section only in `CHANGELOG.md`**,
  which is what makes `DEC-055`'s *"in its own commit"* impossible to keep
  green. **The decided clause also accepts the linked archive when that version
  is already released.**

## §2 — a figure to re-derive, not inherit, and it is on-theme

The module's doc comment says **17** dead relative links. `ROADMAP.md` says
**18**, twice — *"an 18-link repair"* and *"the 18-link repair"*. An
independent measurement on 2026-12-05 — every non-`http`, non-`mailto`
markdown link inside `changelog/*.md`, resolved relative to `changelog/`,
counting occurrences and not unique targets — found **18**, across 7 archive
files.

**Three figures, two of them disagreeing, and no method written beside any of
them.** Do not inherit a number. Measure it, **state the method you used**, say
whether you counted occurrences or unique targets, and reconcile the
difference. If the module's **17** is simply stale, correcting it is part of
this unit: the module whose job is catching stale numbers carrying a stale
number in its own doc comment is `DOC-009`'s defect recurring **in the same
file**, one release later.

## §3 — rule 6 has a named residual, and it is not a discovery

When the first guard scoping was reviewed, rule 6's new clause was recorded as
carrying a cost: *"between a tag and the next version bump it would permit a
premature rollover of the live series"* — and the review observed it *"deserves
its own attention and would not have received it as item (c) of seven"*. **This
unit is where it gets that attention.** Do not implement the clause and leave
the residual for a reader to find; state in the doc comment what the widened
rule 6 now permits that the narrow one did not, and whether anything else
constrains it.

## §4 — what is NOT in scope

- **Entry criterion 1's scan is `DOCS-011`**, not this unit. The three rules
  were settled on the same day; they are **not one piece of work**, and
  `ROADMAP.md` records the reason for splitting them this way.
- **The flash-role check is out of this series entirely.** Same ruling.
- **No new rule, and no rule about how a section is written.** A rule requiring
  a section to open with a particular heading **was removed before it took
  effect** because format decisions are the owner's. Do not reintroduce one.

## §5 — acceptance

1. Rule 4 follows relative links inside each archive and fails on a target that
   does not exist, naming the archive, the link and the resolved path.
2. The dead links found are **repaired**, with your own measured count and
   method stated, and the discrepancy in `§2` reconciled.
3. Rule 6 accepts the workspace version's section in `CHANGELOG.md` **or** in
   the linked archive when that version is already released, and the doc
   comment states the residual from `§3`.
4. **Each rule was seen to fail**, individually — plant a dead link, plant a
   missing section, record red, restore from your own copy, record green.
   Rule 4 and rule 6 get separate plants; one green run does not cover two
   rules.
5. The doc comment's *"not implemented here yet"* paragraph is **removed or
   rewritten**, because leaving it would make the module misdescribe itself in
   the opposite direction — which is the same defect with the sign flipped.
6. The gate was **run**, red then green.
