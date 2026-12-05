# 074 — Only a check keeps a document honest

**Governing RFC**: [`rfcs/accepted/029-only-a-check-keeps-a-document-honest.md`](../../accepted/029-only-a-check-keeps-a-document-honest.md) —
**accepted 2026-12-05** by the owner, without amendment.
**Four units**, reviewable separately:
[`SPEC-006`](./SPEC-006-the-document-nothing-reads.md) — the specification no
code has ever read — [`DOCS-009`](./DOCS-009-a-tag-that-outran-its-own-commit.md)
— `ISSUE-007`, a rule that checks a future tag against an older tree —
[`DOCS-010`](./DOCS-010-two-widenings-and-the-links-they-leave-dead.md) —
`changelog_scan` rules 4 and 6, and the dead links rule 4 cannot see — and
[`DOCS-011`](./DOCS-011-the-criterion-that-checks-itself.md) — entry criterion 1
gets the scan it has never had.

**The RFC proposed three units and this series opens four.** `RFC 029` `§3.4`
grouped the three rules the owner settled on 2026-11-26 into one unit, which
groups them **by when they were decided**. `ROADMAP.md` already records the
better split, reached when the first guard scoping was reviewed and reversed:
these are *"three small rounds … **split by what they actually are rather than
by when they were decided**"* — `changelog_scan` and `DEC-055` finished, entry
criterion 1's own scan, and the flash-role check. So `§3.4` becomes `DOCS-010`
and `DOCS-011`, and **the flash-role check stays out of this series entirely**,
as that same ruling put it. Unit granularity is the architect's and **the RFC's
scope is unchanged**; the RFC was amended to record the split rather than left
miscounting its own units, which is this series' own subject.

**Release**: `0.76.0` — row **authorized 2026-12-05**; `RFC 029` **accepted
2026-12-05**. **The cut is the owner's**, taken at exit criterion 7, and
nothing in this file anticipates it.

---

> **✓ Series `074` is closed.** All four units are accepted and closed —
> `SPEC-006` (`88356ef`), `DOCS-009` (`c9c7503`), `DOCS-010` (`6572231`) and
> `DOCS-011` (`4416c8e`), each one round, reviewed 2026-12-05. **Nothing is
> outstanding against any unit and no further round is expected of the dev
> team for this series.** Each check was verified by the architect's own
> plant on the real tree, not from the reports: a wrong `Covers release`,
> a dead archive link, and `074`'s own README repointed at a nonexistent
> accepted RFC — each produced a precise red failure and each file was
> restored by copy with a matching checksum. `ISSUE-007` is closed by
> `DOCS-009`.
>
> **One thing carried out of the series, and it is closed.** `DOCS-010`
> pinned five archive links to a **commit** rather than a tag, because
> `0.10.1` was never tagged. The unit flagged it rather than deciding it,
> which was right. **The architect then put it to the owner as an open
> question, which was wrong**: the rule's own paragraph in
> `docs/development/changelog-and-releases.md` already provides for *“the
> commit”* where a 0.16.0-era batch predates this project tagging every
> release — `DOCS-010` recorded that clause in the same commit as the repair.
> The headline bullet says *“pinned to a tag”* and the architect stopped
> reading there. **Nothing is owed by anyone**; all 11 pinned URLs were
> verified to resolve, each ref genuinely containing the path it cites, and
> `e59f796` is an ancestor of `main` so a `blob/<sha>/` URL works. Rule 6's
> widened clause carries the residual it was required to name, in its own doc
> comment.
>
> **One figure is corrected.** `DOCS-010`'s package reports the suite as
> **296** for commit `6572231`; the figure at that commit is **287**,
> measured with the runner on a clean `git worktree`. 296 is the count
> after `DOCS-011` landed. The suite was green at both points and no
> re-work is asked for — recorded because this series is about documents
> that assert something false about themselves.
>
> All four entry criteria were met before any unit started.
> Criterion 1: `RFC 029` is in `rfcs/accepted/` — the path is named at the top
> of this file, which is the form the criterion's own check will read **once
> `DOCS-011` writes it**. That is this series' own recursion and `DOCS-011`
> `§4` addresses it directly: the check must pass on this file without being
> told about it.
> Criterion 2: the RFC's questions are **resolved in the document** — `§3.1`
> the check and its catch record, `§3.2` the check that is **declined**, `§3.3`
> the formulation chosen over two refused alternatives, `§3.4` three decisions
> already taken by the owner on 2026-11-26.
> Criterion 3: this directory. Criterion 4: `0.75.0`'s amendments were applied
> at its own cut, and its `Covers release` fields are correct as of the tag —
> which `SPEC-006` will make a check rather than a claim.

## What this series is

`0.75.0` found **four documents asserting something false about themselves**,
every one having survived every earlier cut. The shared property is not
carelessness: **no check read any of them**, so each had one reader — a person
sweeping by hand at a cut — and that reader failed four times out of four.

This series gives three of those documents a reader and fixes a fourth check
that reads the wrong thing. It is deliberately **not** a general audit.

**One thing is recorded against this series rather than argued away.** When the
first guard scoping was reversed, the first of its three flaws was that *"not
one of those seven units changes anything a user can see"*. **That is true of
this series too.** What has changed is the evidence, not the kind of work: four
measured self-false documents in a single cut, three defects traced to one
unread file, and — unlike anything in that earlier scoping — **one failure that
reached `main` as a red CI run and cost two investigations**. The owner
authorized the row on that basis. The flaw is noted so the next scoping does
not read this authorization as a precedent for guard-only releases in general.

## Working rules for this series

These reach you only through this file, so they are stated rather than assumed:

- **The RFC declines a check, and the decline is part of what was accepted.**
  *"Appendix C must hold a row for the workspace version"* is **not** to be
  added. Measured across `0.71.0`–`0.75.0`, both specifications have that row
  at **every** tag; it would have caught **nothing** in 69 releases. The owner
  was asked directly whether he wanted it anyway and did not say so.
  **Adding it is an escalation, not a free improvement.**
- **A guard before a green run. Plant the defect, watch the check fail, then
  fix it.** This project does not ship a rule it has not seen fail. Every unit
  here adds or changes a check, so this applies to every unit.
- **Plant by copying files, never with `git checkout` or `git stash`.** The
  working tree is shared and can be carrying the architect's uncommitted work —
  **during `0.75.0` a `git stash`/`git stash pop` ran on a tree holding 19
  uncommitted specification amendments**, which survived, but only by luck. If
  you need a clean tree, use `git worktree add`. Restore a planted file from
  your own copy.
- **Editing a gate means running that gate.** Every unit here edits
  `peisear-web`'s scan suite, which is itself a CI gate's source. Reading the
  other call sites is not enough: the test has to run red, then green.
- **Re-derive every figure this series states, and say so when yours differs.**
  Two numbers in these handoffs are already known to disagree with each other —
  see `DOCS-010` `§2`, where the module's own doc comment says **17** and
  `ROADMAP.md` says **18** twice. **Neither is to be inherited.** State your
  method beside your figure.
- **Quote the runner, not a grep**, for any count a unit states. A grep over
  this repository has produced a wrong published figure at least twice.
- **Do not make a check decide something a person decides.** The scope is a
  document's **mechanical self-assertions** — which release it covers, which
  tag has notes. Whether *"numbered sequentially"* permits a gap, or whether a
  backend has earned a register entry, is judgement and stays with a person. A
  check that creeps into judgement is worse than no check.
- **A new check must state its own limits in its doc comment.** `DIA-005` `§6`
  established this and `DOC-009` applied it: *a guard whose limit is unwritten
  reads as a guarantee it does not give.* Every check added here gets a written
  limit.
- **Nothing published may cite `.git-exclude/`.** `docs_scan` enforces it and
  rejected a draft of `RFC 028` for exactly this. Describe a local probe by its
  method, never its path.

## What the architect owes this series

- The reading of `§3.2` is on the record in `RFC 029`'s status block, so no unit
  has to infer what a bare *"Accepted."* covered.
- `DOCS-011`'s recursion — a check whose first subject is the file that
  declares it — is the architect's to resolve if the unit finds it cannot be
  done without special-casing. Escalate rather than special-case.
- `0.76.0`'s candidate, and the recommendation at exit criterion 7. **The cut
  is the owner's.**

## Units

| Unit | What it is | Status |
|---|---|---|
| [`SPEC-006`](./SPEC-006-the-document-nothing-reads.md) | `external-design.md` gets its first reader: both specifications' `Covers release` must equal the workspace version. Two measured catches, zero false alarms. | **Closed** — 1 round |
| [`DOCS-009`](./DOCS-009-a-tag-that-outran-its-own-commit.md) | `ISSUE-007`: rule 7 skips a tag only when that tag's commit is a **strict descendant** of the tree under test. The ancestry filter is refused, and the measurement says why. | **Closed** — 1 round |
| [`DOCS-010`](./DOCS-010-two-widenings-and-the-links-they-leave-dead.md) | `changelog_scan` rules 4 and 6 widened as the owner settled on 2026-11-26, the dead archive links rule 4 cannot see, and rule 6's **named residual**. | **Closed** — 1 round |
| [`DOCS-011`](./DOCS-011-the-criterion-that-checks-itself.md) | Entry criterion 1 gets a scan: a series README must name an existing path under `rfcs/accepted/`. | **Closed** — 1 round |
