# RFC 049: The other direction

**Status**: Proposed 2026-12-29 by the architect.
**Target**: 0.87.0
**Related spec sections**: `NFR-MNT-010`, `REQ-003`, `NFR-AREA-NNN` (the
persistent-state entries rule 10 already iterates)
**Last updated**: 2026-12-29

## Summary

Every documentation mechanism this project has runs in one direction.
`docs_scan`'s ten rules, `mdbook-linkcheck2`, the `DEC-028` sweep's pass 5
and `spec_scan` all take **a claim that is written down** and check it
against the tree. None of them asks the reverse question: *this is true of
the product — does the document that should say so, say so?*

A rule that reads a claim can only ever be as complete as the claims that
happen to be written. **Omission is invisible to it by construction, not by
narrowness** — widening any existing rule along its own axis catches none of
it. The architect's documentation audit of 2026-12-29 measured the cost: 45
corrections across 22 files, standing for up to 38 releases underneath a
complete and passing scan suite, including a published operations page that
told an operator there was no liveness endpoint while `GET /health` had
shipped since the v0.2 migration and four workflows requested it across 31
call sites.

This RFC decides **the direction**, and the one principle that makes it
mechanisable. Series `090` implements it as `docs_scan` rules **11** and
**12**.

## Design

### The principle: a population is declared and asserted, never inferred

`REQ-003` bounds `docs_scan` — *"no rule here tries to judge prose, because
none that were tried reached the bar."* That bound is why the inverse
direction has never been attempted: asking *"does the document that should
say so, say so?"* appears to require deciding which documents **should**,
which is a judgement about prose.

It does not, if the population is **enumerated in the rule itself** and
**asserted by its own test** — the shape rules 2, 3 and 4 already use for
their fixed documents, and which rule 8 already extends with an explicit
assertion of its own population. What is read at runtime is the *subject*
(the register's backend list, the filesystem's page list); what is declared
in code is the *population*. A rule whose population can silently shrink to
nothing and still pass has the defect this RFC exists to remove, one level
up.

Every exclusion is **named and reasoned in the code**, the way rule 5's four
exceptions are. An exclusion widened to make a rule pass is the one move
this work must never make.

### Rule 11 — every backend, or one named scope

> Every document in rule 11's declared population either **names every
> backend the register calls `Implemented`**, or **states which single
> backend it is scoped to**.

This is **rule 10 read backwards**. Rule 10 asks whether any document denies
a backend the register calls `Implemented`; rule 11 asks whether a document
that should name them all does. Same register, same runtime iteration over
`NFR-AREA-NNN — Persistent state on the <Backend> backend`, opposite
direction — so a fourth backend is covered automatically, exactly as rule 10
already manages.

`backup.md`'s first paragraph is the project's own passing example and must
pass unmodified. `upgrade-runbook.md` before its correction is the failing
one: zero occurrences of either non-default backend across 200 lines, with
every command `sqlite3`, in the one document in the tree that can destroy
data.

A document opting out by scope needs a form the rule can read: **one fixed
phrase shape**, stated in the rule's own comment so a future author can
satisfy it deliberately rather than by accident. Not several shapes.

### Rule 12 — the index against the tree

> Every `.md` page under `docs/`, excluding the rule's own named exclusions,
> is linked from `docs/README.md`; and every page `docs/README.md` links
> exists.

Exhaustively in both directions — **rule 3's existing shape**
(`deployment.md`'s manifest against `static/`'s real contents) pointed at a
second pair.

The anchor is the **filesystem**, not `SUMMARY.md`. `SUMMARY.md` is complete
today — 31 pages on disk, 31 listed — and complete **by hand**: nothing
asserts that a page on disk appears in it, and `book.toml` enforces only the
other direction, failing a relatively-linked page that `SUMMARY.md` omits.
Anchoring on the tree also catches the realistic failure, where both
hand-kept surfaces miss the same new page.

### Ordering

**Corrections land before either rule.** A rule that reads a claim is red
while the claims are still wrong, which `TT-007` already records. A
documentation release that corrects the documents and ships no rule has
fixed this round and not the next one; one that ships the rule first lands
red. Both halves, in order, in one cut.

## Out of scope

- **Judging prose.** `REQ-003`'s bound is not relaxed here; it is honoured
  by declaring populations instead.
- **Generating any document from the filesystem.** A generator plus a gate
  is a continuous maintenance cost bought to keep a page that `ls` serves
  better.
- **Rewriting rule 10**, and **rules 6, 8 and 9's absence from the module
  header's own summary** — a declared, deferred gap that series `090`
  closes as housekeeping when the summary grows for rule 11.
- **`.github/CONTRIBUTING.md`.** The owner settled on 2026-11-11 that the
  maintainers' workflow stays out of the contributors' document; nothing
  here reopens it.
- **Gating any section index other than `docs/README.md`.**
  `operations/README.md` is correct today, and one rule on the one surface
  that drifted is the whole of this.

## Open questions

1. **Rule 11's population — which documents are in it.** Options: (a) every
   page under `docs/operations/` plus `getting-started/install.md`,
   `configuration.md` and `first-run.md`; (b) only documents containing a
   shell command that invokes a database client, enumerated explicitly from
   that measurement; (c) a hand-picked list with each entry reasoned.
   *Default if no decision*: **(b)**, because the criterion is measurable
   and the resulting list is still written out literally, so the rule reads
   a declaration rather than performing the measurement. The implementing
   unit must report the list it chose, what it excluded, and why.
2. **The scope-declaration phrase shape.** *Default if no decision*: one
   fixed shape chosen by the implementing unit and documented in the rule's
   comment, following rule 1b's precedent of fixed phrase shapes.
3. **Whether rule 12 also reads `SUMMARY.md`**, so a page missing from both
   surfaces fails once rather than twice. *Default if no decision*: **no** —
   the filesystem is the single anchor, and a second anchor is a second
   thing to keep true.

## References

- `REQ-003` and `DOCS-005` — `docs_scan`'s own bound and origin.
- `SUP-005` — rule 10, which rule 11 inverts.
- `RFC 022 §3` — rule 8, the precedent for a rule asserting its own
  population.
- `RFC 019 §5` — rule 5's scope and its named exceptions, the precedent for
  reasoned exclusions.
- `RFC 029 §3.4`/`§1.4(a)` — entry criterion 1, which is why this RFC exists
  before series `090` may start a unit; `RFC 044 §5.2` (`IDX-001`) for why
  this file also appears in `rfcs/README.md`.
- `TT-007` — the ordering caveat: a rule that lands before its corrections
  lands red.
- Series `090`, *the other direction* — the implementation, ten units in
  three rounds.
