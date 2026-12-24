# Series 088 — A convention nobody reads

**`SUR-001` is accepted and closed.**
**[`IDX-001`](IDX-001-the-index-read-by-something.md) is in round 2 as of
2026-12-24 — round 1 was not accepted, for three small edits.** **Two of the
three are the architect's errors, not yours**, and are named as such below.

## `IDX-001` round 2 — three edits, nothing structural

**1. The bullet says it does not state the number, and then states it.** After
your edit it reads *"The next free number … is derived from the folders, **not
stated here**"* and then, in the same parenthetical: *"**Taken today: `000`–`022`
and `024`–`029`**"* and *"**`014`, `016`–`022` and `024`–`030` are in
`accepted/`**"*. Measured today: taken is `000`–`022` and `024`–`044`, and
`accepted/` holds **29** files. **So the sentence went and the claim stayed**,
staler than when `RFC 044 §1.3` measured it — a reader who trusts *"Taken
today"* takes `030`, spent for weeks.

**Drop those enumerations. Keep the `023`/`DEC-060` fact verbatim**, which is
still the one thing no folder walk reconstructs.

**This is the handoff's fault, not yours.** It said *"delete the
next-free-number claim … but only that claim"* and justified the keep by
naming `023` — and `023`'s fact lives inside the same parenthetical, so "only
that claim" read as "keep the parenthetical". **It should have said: keep the
`023`/`DEC-060` fact, drop the enumerations.** **And you found it anyway** —
your report names both clauses, calls them *"hand-maintained enumerations of
the same kind … also stale today"*, and leaves them because the scope was
explicit. **Reporting it instead of folding it in was the right call and is
why this is a round 2 and nothing more.**

**2. `FOLDERS` hard-codes a point-in-time fact.**

```rust
/// `archive/` and `proposed/` are excluded because both are empty today …
pub(crate) const FOLDERS: &[&str] = &["accepted", "done"];
```

Both **are** empty today — and `RFC 044` itself sat in `proposed/` this
morning. The Conventions require the index to be updated in the change that
moves a file, which includes a move **into** `proposed/`, so a future proposed
RFC that is never indexed makes this check report green. **A hand-maintained
folder list justified by what is empty today, inside the check whose job is to
stop point-in-time facts from drifting — the same disease as edit 1, one layer
down.**

**Derive it: walk every directory under `rfcs/` except `handoffs/`.** That
cannot go stale and is shorter than the comment defending the constant.
**Also the handoff's fault** — it specified two folders and excluded only
`handoffs/`. You implemented the spec.

**3. One comment contradicts the line beneath it.**

```rust
/// 48 is a measurement of today's tree, not a constant this test enforces.
assert_eq!(input.files.len(), 48, …);
```

It is **exactly** a constant the test enforces, and every RFC added from now on
reddens it. **Make it a floor, not a count** — assert the derivation is not
empty, which is the only thing the number was really buying (`real()`
`continue`s past an unreadable folder, so an empty population would otherwise
run green, and `RFC 030` already ruled against reporting green on an empty
derivation). The index check itself catches omissions. `spec_scan`'s hard
`182` is a different case: a requirement population is meant to be stable, an
RFC population is meant to grow. **Then the comment becomes true.**

## What round 1 got right, and must not be redone

- **The check's shape**: pure `violations(&Input)` over a thin `real()`, a
  failure message naming the member rather than a count, five tests. Keep all
  of it.
- **You corrected the handoff's premise and measured it.**
  `entry_criterion_scan` does **not** walk `rfcs/accepted/` — it resolves one
  named path per series. The handoff said it "already reads `rfcs/accepted/`",
  which described something narrower. **Checking the architect's premise
  instead of inheriting it is the habit this series asked for**, and it decided
  the new-module choice correctly.
- **Your link measurement is right**: 95 relative links, 0 dead, arrived at
  independently and matching.
- **`b147966`** — the empty commit correcting your own mislabelled subject,
  unprompted, with the reasoning stated. **That is the right instinct.**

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
