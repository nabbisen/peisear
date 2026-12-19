# RFC 041: A claim nobody reads

**Status**: **Accepted** 2026-12-19 by the owner, *"Accepted."*, proposed the
same day and **unamended** — the second RFC in a row accepted as written,
after the verification he ordered had already reversed three of its author's
answers before it was published.
*Proposed 2026-12-19 by the architect, from the owner's own
subject — he raised both halves on 2026-12-16, *before* the two instances in
`§1.1` were found, and authorized `0.81.0`'s row on 2026-12-19 with the
instruction to verify each item against his fundamental philosophy. **That
verification reversed three of the architect's own answers**, and this RFC
is written on the corrected basis rather than the proposed one (`§2`).
*Its acceptance would authorize the removals in `§3`, `§4` and `§5`, the
audit procedure in `§6`, and the proof in `§7`. It authorizes no product
behaviour change, no new check, no edit to `.github/SECURITY.md`'s policy
content, and nothing about the Pages deployment — `§8`.*
*Implemented by series [`085`](../handoffs/085-a-claim-nobody-reads/README.md).*
*`0.81.0`'s first leg.*

## Summary

**This project has repeatedly answered a stale claim by adding something
that reads it. The owner's philosophy says the first answer is to remove the
claim.** A check is machinery, machinery has a continuous maintenance cost,
and continuous cost is the one cost he has said he cares about. Four
statements about this repository were measured stale or unreadable at
`0.80.0`'s cut; **for two of them the honest fix is deletion, and for one
the rule that would have prevented it was written about the wrong thing.**
This RFC states one rule, applies it to what is already measured, and
defines an audit that cannot pass having read almost nothing.

## 1 — What was found, measured rather than carried

### 1.1 — Both specifications' `Amended` field was one release stale

Each read `2026-12-10 (0.78.0)` going into `0.80.0`'s cut while `0.79.0` had
amended both — `0.79.0`'s release commit alone changed `requirements.md` by
**70 insertions**, and the release by **230**. `requirements.md` asserted in
the same header that the field *"moves only when something is amended, which
at this cut it is."* **The document said it had moved, and it had not** —
and the same field had already been found **six releases stale** at `0.49.0`
and corrected then, with a note asking that the next sweep check it rather
than assume.

### 1.2 — `.github/SECURITY.md` names a supported version from 78 releases ago

Its *Supported versions* table reads `0.2.x` ✅ / `< 0.2.x` ❌ while `0.80.0`
is published. **The most consequential reader this repository has — someone
deciding whether and how to report a vulnerability — is told the supported
version is seventy-eight minor releases behind the one they are running.**

### 1.3 — `ROADMAP.md` has stopped being readable as a plan

Its four longest cells measure **29,747**, **12,701**, **11,103** and
**9,816** characters. The architect had to count characters to describe his
own plan while scoping this release.

### 1.4 — A corrected page cannot reach a reader anyway

The Pages deployment has been wedged in `waiting` since 2026-11-21, so the
published site is behind every release since. **Out of scope** (`§8`): the
setting that clears it is the owner's.

## 2 — The rule, and the three answers it reversed

> **A claim about this repository is read by a check, or it is removed — and
> removal is the first answer, not the fallback.**

A claim that is neither read nor removed is a claim that will be wrong
eventually, and the record says *eventually* is about one release. But the
cost of a reader is permanent, so **proposing one for every stale claim
answers initial cost and worsens continuous cost.** Applied to the
architect's own first answers:

| His first answer | What measurement showed | The corrected answer |
|---|---|---|
| Give `Amended` a reader | Nothing reads it; stale twice; Appendix C's row carries the same claim and **is** written every release | **Delete the field** (`§3`) |
| Correct `SECURITY.md`'s table to `0.80.x` | A version number in that table must be rewritten at every cut to stay true — the same defect class | **Delete the table**; the prose above it already states the durable rule (`§4`) |
| *"A correction replaces the claim it corrects"*, governing a row while open | **Three of the four longest cells are cut summaries — closed history.** The rule would not have prevented one of the three largest | **Govern the cell, not the row's state** (`§5`) |

**This table is the RFC's own subject demonstrated on itself**: three claims,
each plausible, each wrong in the same direction, and the direction was
*more machinery*.

## 3 — The decision: `Amended` is deleted, not read

**Measured, not argued:**

- **Nothing in `crates/` reads the field.** `spec_scan`'s own module doc
  calls it *"a different field making a different claim"* and marks it
  revisitable — `RFC 029 §4` item 3.
- **Appendix C's per-release row carries the same information with more
  detail, and is reliably written.** `spec_scan`'s own doc records that
  across `0.71.0`–`0.75.0` **both specifications held a row for the
  workspace version at every single release**, because writing it is part of
  the cut procedure. The field is not.

**So two fields carry overlapping claims and only one of them is
maintained.** The field goes.

**One condition, and it is not optional**: before any deletion, every
release named in the chain is checked against Appendix C's row for that
release. **If anything in the chain is absent there, it is moved into that
row first, and if it cannot be, the unit stops and reports rather than
deleting.** The word *Amended* occurs **49** times in
`requirements.md` and **30** in `external-design.md`, and **most of those are
not the header field** — they are per-entry notes of the form *"Amended
2026-11-11 (`NAME-001`, `060`, 0.62.0)"*, which belong to the entry they
annotate and **stay**. The sweep must distinguish the two and state both
counts; what goes with the field is the header field, its chain, and any
sentence promising the field's own discipline. **A sweep that reports one
number for both has not done the work.**

## 4 — The decision: `SECURITY.md`'s table is proposed for removal, by the owner's hand

**`.github/SECURITY.md` is the owner's file.** The unit measures, drafts the
removal, and **writes nothing into that file**. What it proposes is:

- the *Supported versions* **table** is removed;
- the prose that already states the rule — *"Only the **most recent minor
  release** receives security fixes. Older versions will not be patched;
  users should upgrade"* — **stays and is the whole answer**;
- **nothing is added that names a version number**, because a version number
  in that file is a claim with no reader and a one-release half-life.

**Why removal rather than a check**: a check that compares that table to the
workspace version is ten lines this project would maintain forever in order
to keep a sentence true that need not exist. *Less is more* applies to the
claim, not to the guard.

## 5 — The decision: a cell states its state, and that includes closed history

A ROADMAP cell records **the decision and its current state**. A correction
**replaces** the claim it corrects; the superseded measurement goes to the
release's own CHANGELOG entry or goes away.

**This governs cut summaries too** — the correction in `§2`. A cut summary
is closed history and **its content is not rewritten**: what it decided
stands. But *length is not content*. The pass may compress a summary to the
decisions it records and the measurements those decisions rest on, and
**must not** delete a finding, a reversal, or a measurement that a later
round would need in order to know the project had already been wrong once.

**Whose**: the architect's, not the dev team's — every judgment in it is
about what a past decision now means.

## 6 — The audit: report versus repair, over a counted population with a floor

**Population, counted at proposal time**: **32** markdown pages under
`docs/` outside the specification history. The unit recounts with the same
instrument before it starts, states the number, and **states what it did not
read.**

- **A false statement is repaired in-unit** — a statement a reader would act
  on that is no longer true.
- **Anything structural is reported, not rewritten** — organisation,
  modularity, duplication between pages, a page that should not exist.
  **Reorganising documentation is not this leg's licence.**
- **A wording preference is neither.** It is not reported and not repaired.
- **The floor**: the audit's own report states pages read, pages skipped and
  why, and **a report that does not state a population is not accepted** —
  `§10.36`'s shape, which this project has recorded fifteen times.

## 7 — Proof required

1. **The `Amended` chain, release by release, against Appendix C** — a table
   in the unit's report, one row per release named in the chain, each marked
   present-in-row, moved-into-row, or **stopped**.
2. **`grep -rn "Amended"` over `crates/`, `docs/` and `rfcs/` after the
   removal**, with the surviving mentions enumerated and each justified as
   historical rather than live.
3. **`spec_scan` green**, and **its own doc comment corrected** — it
   currently describes `Amended` as a field that exists.
4. **The audit's population figure, recounted with the runner**, not carried
   from this RFC.
5. `cargo fmt --check`, `clippy --workspace --all-targets -- -D warnings`,
   the full suite, and `mdbook build` — all exit codes **read directly**.
6. **The rendered book, not the markdown**, for every page whose prose
   changed: this project has published a torn table cell for three releases
   behind a warning that three rounds called cosmetic.

## 8 — What this RFC does not do

- **No product behaviour changes.** Not one line under `crates/` changes
  behaviour, so no stale document can be "fixed" by moving the product to
  match it.
- **No new check.** Not for `Amended` — it is being deleted — and not for
  `SECURITY.md`. If a claim survives this release unread, the next round
  argues it on its own merits.
- **No edit to `.github/SECURITY.md`.** The unit proposes; the owner states
  the policy and makes the edit.
- **Nothing about the Pages deployment.** The repository setting is the
  owner's.
- **No Appendix C row is removed or shortened.** Those rows are what makes
  `§3` safe.
- **No documentation reorganisation** (`§6`).
- **It does not touch the three product-behaviour candidates measured while
  scoping** — `sprints::assign_issue` answering a team viewer with a
  validation message before it checks `can_write`,
  `issue_comments::list_for_issue` having no `LIMIT` on a list that grows
  with user input, and `TestDatabase`'s fire-and-forget `Drop`. They are one
  coherent subject — *the answer a caller is given* — and belong in their own
  row, which the architect recommends be the next one.

## 9 — Bounds

- **A claim is removed only when something else already carries it**, and
  that something is named. Removal is not deletion of a fact.
- **The architect's own items are in scope for this rule.** Three were
  reversed before the RFC was written; a fourth found later is reported the
  same way.
- **Nothing here is urgent.** No instance in `§1` is a live exploit, a
  failing gate or a user-visible defect. If the owner judges a product
  subject should come first, **this leg waits** — a document that has been
  wrong for one release is not made worse by being wrong for two.
