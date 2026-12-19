# Series 085 — A claim nobody reads

**Series `085` is closed, 2026-12-19. Four units, four accepted first
round. Nothing here is open and no further round is coming** — do not start
work in this series again without a new handoff.

**What it delivered**: a header field and a baseline marker deleted rather
than given readers, a security policy's stale version table drafted for the
owner's hand, and **eight false statements repaired across a documentation
population that was read in full and counted twice**. **None of the three
stale-claim instances was found by a check** — each was found by someone
reading a document, including the two that the architect's own cut walk had
missed.

**Previously:**

**`CLM-004` answered its `§3` question the right way** — by finding where
`requirements.md` defines *baseline* for itself (its own `0.22.0` row) and
where `external-design.md` treats `Covers release` and the marker as two
trackers of one fact (its `0.59.0` row) — rather than reasoning from what
the label looked like. **Do that in `CLM-003` too**: when a page's claim
looks stale, find what the project says about that claim before judging it.
Series `080` through `084` are all closed, and the two units deferred out of
`0.80.0` (`PIN-001`, `FIX-004` round 3) are **do-not-start** until a new
handoff says otherwise.

**Governing RFC**, accepted by the owner 2026-12-19, *"Accepted."*, proposed
the same day and unamended:

- [`rfcs/accepted/041-a-claim-nobody-reads.md`](../../accepted/041-a-claim-nobody-reads.md)
  — `§2` the rule and the three answers it reversed, `§3` the field that is
  deleted rather than read, `§4` the version number in the security policy,
  `§5` the ROADMAP cell (**the architect's own, not this series'**), `§6` the
  audit's bounds, `§7` the proof required, `§8` the refusals, `§9` the
  bounds.

**Release**: `0.81.0`'s first leg. **Nothing here is urgent** — `§9` says so
plainly. No instance is a live exploit, a failing gate, or a user-visible
defect, and if the owner schedules a product subject ahead of this leg, this
series waits rather than racing it.

**The rule every unit here applies**, from `§2`:

> A claim about this repository is read by a check, or it is **removed** —
> and removal is the first answer, not the fallback.

**It was applied to the architect first.** Three of his own answers to these
same instances were *"add a reader"*, and all three were reversed before the
RFC was written (`§2`'s table). **If a unit here finds that a removal this
series proposes is wrong, say so** — that is the fourth instance of the same
service, not a contradiction of the RFC.

| Unit | What it does | Depends on | State |
|---|---|---|---|
| [`CLM-001`](CLM-001-the-field-and-its-chain.md) | Verify Appendix C carries every amendment in the `Amended` chain, then delete the field, its chain, and the sentences promising its discipline — from **both** specifications; correct `spec_scan`'s doc comment, which describes a field that will no longer exist | — | **Accepted first round** `26c04b2` — and its `§8` found a third instance of the same missed cut step, which the architect's own walk had missed |
| [`CLM-002`](CLM-002-the-version-in-the-security-policy.md) | Measure `.github/SECURITY.md`'s stale *Supported versions* table and **draft** its removal in the review package. **Write nothing into that file** | `CLM-001`, met | **Accepted first round** — no commit, correctly: the deliverable is the package, and `.github/SECURITY.md` is untouched |
| [`CLM-004`](CLM-004-the-baseline-marker.md) | Appendix C's `(this baseline)` marker, **two releases stale in both specifications** and frozen at the same cut that froze `Amended`. Remove the parenthetical — **one row label per document and nothing else** — after answering `§3`'s question about what *baseline* means | `CLM-002`, met | **Accepted first round** `0a69520` — and its removal exposed a now-unexplained duplicate row, which is the architect's to resolve |
| [`CLM-003`](CLM-003-the-audit-and-its-population.md) | Audit the documentation over a counted population with a stated remainder: repair a false statement, **report** anything structural | `CLM-004`, met | **Accepted first round** `20ae167` — every one of its eight repaired numbers reproduced exactly at source, and its stated partial read of `requirements.md` names its own boundary |

## What this series must not do

From `RFC 041 §8`, and these are refusals rather than preferences:

- **No product behaviour changes.** Not one line under `crates/` changes
  behaviour. The only code edit this series may make is to a **doc comment**
  that describes a field being removed.
- **No new check.** Not for `Amended`, which is being deleted, and not for
  `SECURITY.md`.
- **No edit to `.github/SECURITY.md`.** It is the owner's file. `CLM-002`
  proposes; he decides and writes.
- **Nothing about the Pages deployment.** The repository setting is the
  owner's.
- **No Appendix C row removed or shortened** — those rows are what makes
  `CLM-001` safe.
- **No documentation reorganisation.** `CLM-003` repairs false statements and
  reports structure; it does not restructure.
- **No touching `ROADMAP.md`'s cells** — `§5` is the architect's own pass.
- **Nothing about `sprints::assign_issue`, `issue_comments::list_for_issue`
  or `TestDatabase`'s `Drop`.** They are measured, they are real, and they
  belong to a different subject and a later row.

## The one habit this series needs most

**A claim is removed only when something else already carries it, and that
something is named.** Removal is not deletion of a fact. Every unit here
states, for each thing it removes, where the information now lives — and
**stops and reports rather than removing** when it cannot.

## Reporting

One package per unit, under `.git-exclude/review-request/<unit>/README.md`,
with `README.md` as its entry point.
