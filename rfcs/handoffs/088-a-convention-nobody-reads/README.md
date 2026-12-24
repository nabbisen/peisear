# Series 088 — A convention nobody reads

**Series `088` is closed, 2026-12-24. Two units, both accepted at round 2.**
**Nothing here is open and no further round is coming** — do not start work in
this series again without a new handoff.

**What it delivered**: the three claims this repository makes about a
release's own surfaces are read by a check instead of by a person comparing
the next release to the last one, which is measurably how seven titles and
four tag messages drifted. The owner's decision of 2026-12-24 is written down
**as permission rather than a mandate**, and the ten lines `changelog_scan.rs`
priced for a heading mandate stay unwritten because his word was *may*. The
index a contributor reads first is read by a check too, and the
next-free-number claim is **deleted** rather than given a reader — with the
`023`/`DEC-060` fact kept, because no folder walk reconstructs it.

**Both units took two rounds, and the pattern is worth carrying.**
`SUR-001`'s round-1 blocker was the dev team's — a Release title interpolated
into a shell, so `$(id -u)` ran instead of being reported. **`IDX-001`'s two
blocking findings were the handoff's own**: a scope that said *"only that
claim"* when the claim had two more forms three clauses later, and a folder
list the handoff itself specified, hard-coding which folders were empty that
morning. **When the premise you were given is wrong, the report that says so
is the deliverable** — and both times the report did say so.

**Twice the dev team did better than instructed.** It corrected the handoff's
premise about `entry_criterion_scan` by measuring it rather than inheriting
it, which decided the new-module choice correctly; and it recorded its own
mislabelled commit subject in an empty following commit, unprompted, with the
reasoning written out.

**And three reports in a row each carried one small checkable slip** — *"four
scratch tags"* for three, a commit subject copied from a review, and a
misquote of the very line being deleted. None changed an outcome. **In a
series whose rule is that a statement is read or it drifts, a report's own
statements earn the same standard.**

## What `SUR-001` settled, so you do not re-litigate it

The workflow exists, is registered `active`, withholds nothing, and reads tag
messages through the API. Its `release-title` job passes event data through
`env:` — **do not reintroduce `${{ github.event.* }}` inside a `run:` block
anywhere**, which was round 1's one blocking finding: a Release title
containing `$(id -u)` was executed rather than reported, and round 2's live
run shows the fixed job printing `x$(id -u)y` back verbatim.

## One thing from round 2 that is permanent, and worth not repeating

**Commit `6e25b47`'s subject reads *"SUR-001 round 2 not accepted"*** — a copy
of the architect's own round-1 *review* subject with the number advanced. So
the commit that **fixed** the finding is titled as though it **were** the
finding, and `git log`'s last word on the unit states a verdict that was true
of nothing when it was written. **A verdict is the architect's to give**, and
none existed at that moment.

It cannot be corrected — amending a pushed commit is a history rewrite, no
more authorized than a tag force-push — so it is corrected by the following
commit, as this project did at `2606cfa` for the architect's own wrong
subject. **Write a commit subject from the change in front of you, never from
the neighbouring commit**, which is `RFC 044 §1.4`'s own mechanism: a drifted
predecessor is a convincing source, and here the predecessor was a review.

## What is already done, and must not be redone

- **The seven release titles are corrected**, 2026-12-24, on the owner's
  approval. All 45 releases re-measured: 0 differ from their tag, 0 empty.
  **Do not retitle anything.**
- **The eight missing RFC index entries are the architect's prose, not
  yours** — they will be in place before `IDX-001`'s check needs to pass. **If
  they are not, say so and stop.**

**Governed by [`RFC 044`](../../accepted/044-a-convention-nobody-reads.md),
accepted 2026-12-24 by the owner, unamended.** `0.85.0`'s first and only leg,
and **deliberately a small release** — `RFC 044 §8`. Two units is the whole
series; **do not look for a third**, and if you find something while working,
**report it rather than folding it in**.

**The rule this series carries**: *a convention about this repository is read
by a check, or it drifts — written or not.* `RFC 041` said that of a **claim**
and ranked removal above building a reader. This is its sibling for
**conventions**, and it exists because the document carrying the first of them
already drew the lesson and stopped one notch short: *"an unwritten convention
is one that drifts"*, written beside the retitling of seven releases at
`0.48.0`. **It was written. It drifted anyway.**

## What is already done, and must not be redone

- **The seven release titles are corrected.** `0.61.0`, `0.70.0`, and `0.80.0`
  through `0.84.0` now carry their bare version, applied 2026-12-24 on the
  owner's approval. Re-measured across all 45 releases afterwards: **0 titles
  differ from their tag, 0 are empty**, bodies and assets untouched. **Do not
  retitle anything.**
- **The eight missing RFC index entries are the architect's prose, not
  yours.** `RFC 044 §5.2.1` says they land with the check; the split is that
  **the architect writes the entries** — an index row here describes a decision
  the architect made and is written in his register — and `IDX-001` writes the
  **check** and the **deletion**. They will be in place before your check needs
  to pass. If they are not, **say so and stop** rather than writing them.

## What must not happen

- **No force-push of any tag, ever, for any reason.** `0.81.0` through
  `0.84.0` carry no link to their release notes and **that is permanent**.
  Correcting them would mean re-pushing tags that crates were published from.
  `RFC 044 §7` forbids it, the architect is not authorized to do it, and
  **it is not a defect for you to fix**. If a check you write would go red on
  those four, that is a question about the check's scope — raise it, do not
  resolve it by touching a tag.
- **No heading mandate and no new scan rule for the changelog.** The owner's
  word was *may*. `changelog_scan.rs` lines 109–116 record that a heading
  mandate is a format rule and **format rules are the owner's**; he has given
  permission, not a requirement. **Writing the ten lines that note describes
  would exceed what he said.**
- **The new workflow must withhold nothing.** It must not gate, delay or
  modify the five release archives or the container image. A release with no
  binaries is far worse for somebody trying to run peisear than a tag without
  a link, and `RFC 044 §3` rules that trade out explicitly.

## What this series asks of a report, carried from `080` and `087`

- **A count in a report is a claim.** `CTR-001`'s report said *"the four
  flag-only tests"* and listed five. Count with the runner — `wc -l`, `ls |
  wc -l`, the test harness's own line — immediately before writing the number.
- **State the population you searched, not the absence of hits.** An empty
  result is a fact about your filter until you have said what the filter was.
  **Four of the architect's own filters reported facts about themselves while
  scoping this release** — one dropped every bold status line and so hid a
  `Partial` requirement, one read *"Met at 0.40.0"* as unsatisfied, one read
  *"Shipped in `0.78.0`"* as live work, and one counted the wrong rendered
  table. Each was caught by re-deriving, not by re-reading.
- **A premise is held to the standard of the subject.** In a series whose rule
  is that a convention is read or it drifts, a report's own statements earn
  the same check.
- **`RFC 044 §6` requires every count in its `§1` to be re-derived**, not
  quoted from the RFC. If your number disagrees with the RFC's, **your number
  wins and the RFC gets corrected** — say so plainly.

## The proof that is not optional

**This project does not ship a rule it has not watched go red.** The new
workflow must be **seen to fail** and then seen to pass, and the report must
show both. **The plant is never a tag in this repository's history** — use a
`workflow_dispatch` input against a crafted ref, or a scratch repository, and
say in the report which you used and what the red run's own output said.
