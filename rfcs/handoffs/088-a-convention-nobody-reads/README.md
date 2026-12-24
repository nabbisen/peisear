# Series 088 — A convention nobody reads

**Series `088` is open, and [`SUR-001`](SUR-001-the-release-surfaces.md) is in
round 2 as of 2026-12-24 — round 1 was not accepted, for two lines.**
[`IDX-001`](IDX-001-the-index-read-by-something.md) still follows it.
**One unit in flight at a time, as always.**

## `SUR-001` round 2 — do exactly this

**1. The `release-title` job evaluates a release title as shell. Fix it.**

```yaml
name="${{ github.event.release.name }}"
```

A Release title is **free-form text**, and interpolated into `run:` it is
executed. Reproduced locally against the script your file generates:

| title | what your job does |
|---|---|
| `0.85.0` | passes, correctly |
| `peisear 0.85.0 "quoted"` | **misreports it** as `peisear 0.85.0 quoted` — bash eats the quotes, so the error message whose one job is to state the title states a different one |
| `x$(id -u)y` | **executes it** — the substitution ran, the value became `x1000y` |

**This is not a shipped vulnerability and your round-2 report should say so
plainly**: titles here are set by the architect, the workflow is
`permissions: contents: read`, and no title of that shape has ever been
published. **It is blocking because the unit's whole purpose is a check that
reports a release surface accurately**, and for one class of wrong title it
reports a different one while for another it runs the content.

**The fix is the pattern your own file already uses one job above.**
`tag-message` does this correctly — `tag="${GITHUB_REF#refs/tags/}"` by
parameter expansion, the token through `env:`. Do the same:

```yaml
env:
  RELEASE_NAME: ${{ github.event.release.name }}
  RELEASE_TAG: ${{ github.event.release.tag_name }}
run: |
  if [ "$RELEASE_NAME" != "$RELEASE_TAG" ]; then
```

**Re-prove the `release-title` job — seen to fail and seen to pass.** It is
the job both of its proofs exercised, so both are now stale. **Keep the
scratch repository until those two runs are done.**

**2. "Four scratch tags" is three.** `git/refs/tags` reports `1.2.3`, `1.2.4`,
`1.2.5`, all annotated. Two Releases is right. **This is the thing this file
told you in the imperative** — *a count in a report is a claim; count with the
runner immediately before writing the number* — and it is the first report
that was told. Nothing downstream depends on it, which is the only reason it
is a note and not the finding.

**3. Everything else in round 1 stands. Do not redo it.** The documentation
half is accepted as written, including the two `What checks this` rows you
updated beyond the handoff and reported — those rows would have been false the
moment the unit landed, and reporting it rather than leaving it in the diff is
exactly right. The tag-message job, the API route, the no-checkout decision,
the withholds-nothing construction and the procedure sentence are all
accepted. **The struck claim was not restored, which was the thing most
likely to go wrong here.**

**4. One thing you did not check, now checked — you do not need to repeat
it.** Your proofs used scratch tags only, so nothing showed the check's
behaviour on a **PGP-signed** tag object. Run against this repository's real
tags: `0.80.0` passes (subject exact, link present) and `0.84.0` fails
correctly. The signature block **is** inside the API's `.message` and breaks
neither assertion, because the subject is line 1 and the link test is a
substring. **The check is sound on the real artefact.**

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
