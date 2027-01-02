# Series 092 — Prove it can fail

**Series `092` is REOPENED, and `0.89.0`'s cut is HELD.** Two units are
outstanding. Take them in this order:

1. **[`KEY-005`](./KEY-005-the-button-the-gate-cannot-reach.md)** — measure
   the focus ring on the **Delete** confirmation button, which this series'
   own gate never reaches.
2. **[`KEY-006`](./KEY-006-a-rule-for-a-population-of-zero.md)** — narrow
   `KEY-004`'s rule to the filled variants this product actually renders, and
   lock that population with a test.

**`KEY-005` first.** `KEY-006` narrows the rule `KEY-005` measures, and
narrowing before measuring would leave the measurement describing a
stylesheet that no longer exists.

**Why the series reopened, stated plainly.** `0.89.0` reached exit criterion
7, the owner approved it, and asked for it to be verified against his
fundamental philosophy. **It did not pass.** The release's own gate cannot
reach the most destructive control in the product — the solid `btn-error`
*Delete* button at `components/confirmation.rs:84` — because none of
`NFR-A11Y-001`'s three flows is destructive; and `KEY-004`'s rule repairs
**eight** variants of which this product renders **two**, so six are repaired
for a population of zero, taken from DaisyUI's sheet rather than from the
product's usage. **That is the population inference `RFC 049` forbids,
committed in the series that cites `RFC 049`, and it was the architect who
specified it.** The owner's instruction was *"Fix them carefully"*, so they
are being fixed before the release rather than scheduled after it.

**This needs no new RFC**, checked rather than assumed: `RFC 052 S4` fixes
**the requirement's** flow population, and `§4` adds *"no new obligation on
the product"* — neither governs which pages a **gate** may visit to measure a
ring. `RFC 052 S1` (no new gate file) and `S2` (a real key event) already
govern the work.

**Rounds 1–3 are closed and all four of their units are accepted**
(`KEY-001` `bbd4583`, `KEY-002` `33ac54c`, `KEY-004` `8c9941c`, `KEY-003`
`33caa0c`). Nothing in them is reopened; read them for context, not for work.

**One thing this series leaves undone, and it is the first unit of the next
one.** The product renders **two** of the eight filled button styles:
`btn-primary`, in 44 places, and the **solid `btn-error`** on the *Delete*
button at `components/confirmation.rs:84`. **None of the three flows is
destructive**, so the gate never reaches that button — `KEY-004` repaired its
ring from the mechanism, and the mechanism's reasoning carries, but an
argument is not a measurement. **The gate's population is now *what three
non-destructive flows reach*, not *every focusable control*, and nothing
asserts the difference.** That is the same shape as the defect this series
existed to fix, which is why it is written down here and in `§10.69` rather
than left for someone to find. The architect caught it while verifying the
release against the owner's philosophy, **after** recommending the cut.

**What this series did, in one line**: a **P0** that had never been exercised
with a keyboard now has a rendered gate over all three of its flows, a real
defect found and repaired, and a borrowed count corrected — and the gate
caught the architect's own false claim about the cascade on its first run.

**[`KEY-004`](./KEY-004-one-ring-language.md) is ACCEPTED (`8c9941c`)** — one
rule, all eight filled variants, and a before/after comparison done **by
identity rather than by position**, which was not asked for.
**[`KEY-001`](./KEY-001-the-ring-the-keyboard-reveals.md) is ACCEPTED
(`bbd4583`)** — 82 controls, `:focus-visible` matched 82/82, one real failure
at `1.81:1`, three proofs reported with what was *observed*.
**[`KEY-002`](./KEY-002-a-count-borrowed-from-the-neighbour.md) is ACCEPTED
(`33ac54c`)** — two wrong assertions removed, the six correct occurrences
untouched.

**Corrections the architect made across this series' acceptances**, all
recorded rather than left in a diff: `EDG-001`'s comment had claimed since
series `066` that *"`.btn` … ring[s] in `currentColor`"*, which is false and
is plausibly where the architect's own cascade error came from; `KEY-004`'s
copied `README.md §3.5` citation was repointed (it **does** resolve — `§3` is a
list and item 5 is the judgement rule — but the supporting item is item 1);
and `KEY-003`'s argument from **git authorship** proves nothing here, since
every commit in this repository is authored `nabbisen`, its own included —
the commit *subject* is what distinguishes a candidate.

## The release

`0.89.0`. **The candidate is written and is with the owner at exit criterion
7**: [`REL-0.89.0`](./REL-0.89.0-release-candidate.md). It is a
recommendation, not a cut, and nothing in it tags, publishes or releases.

Governing RFCs:
[`RFC 051` — Measured rather than inferred](../../accepted/051-measured-rather-than-inferred.md),
accepted 2027-01-01, and
[`RFC 052` — The ring the keyboard reveals](../../accepted/052-the-ring-the-keyboard-reveals.md),
accepted the same day, which **strikes `RFC 051`'s `D5`**. Read `RFC 052`
first: it is shorter and it is the one that tells you what to build. Read
`RFC 051 §9` for the errata, which matter — `D1`'s own count was wrong, and
`§9 E3` records a section that was withdrawn from that document.

**The subject**: `NFR-A11Y-001` — keyboard completeness — is **P0**, and it
has never been exercised with a keyboard. Its audit note says so in its own
words: *"no browser was available, so every row was assessed from real
server-rendered markup, not driven with a keyboard"*. It claims **necessary
conditions** and says it claims only those, with focus-ring visibility named
as the residue it could not reach.

## The one rule this series is named after

**Prove each check can fail before you believe it.** `A11Y-006 §5` is the
precedent and it is worth quoting in full here, because that unit wrote it
after having a finding of its own withdrawn:

> **Prove each check can fail.** Before reporting that a flow completes, break
> it and confirm the check notices. **This is planting, applied to an audit.**

**`KEY-001` does this first, before it measures anything.** A gate that
reports green because its population turned out to be empty is the specific
failure `RFC 051` was written against, and `RFC 052 §2` explains exactly how
this one could do that.

## What is already true, so you do not rediscover it

- **`contrast-gate.mjs` already measures a focused outline at 3:1** against
  the ancestor chain *excluding* the element, resolving every colour by
  `fillRect` + `getImageData`. You are extending it, not replacing it.
- **Its selector is form controls only** —
  `.input-bordered, .select-bordered, .textarea-bordered, .checkbox`. Buttons
  and links are absent. That is the gap.
- **`drag-outcome-gate.mjs` already presses a real `Tab`** via
  `Input.dispatchKeyEvent`, at two surfaces. That is the mechanism to reuse.
- **No file in `browser-checks/` names `:focus-visible`.** An ordinary
  button's ring exists only under it.
- **`src/components/` styles no focus ring at all.** Every `focus:` utility in
  that tree is on two lines of `layout.rs`, both the skip link.

## Working rules

- **`DEC-007`**: tests run **per crate and per target**, never
  `cargo test --workspace`.
- **`cargo fmt --all -- --check` before every commit.** It is a real CI job
  (`test.yml:28`) and a handoff's silence about a gate is not permission to
  skip it.
- **If you edit a file that a CI gate runs, run that gate**, not only the
  suite. For `KEY-001` that means `node browser-checks/contrast-gate.mjs`
  itself.
- **Report an improvement over these instructions.** If you find a better
  approach than a unit prescribes, take it and **say so explicitly** — do not
  leave it to be found in the diff. `RFC 052` exists because the architect
  prescribed building something that already existed; this series has no
  standing to be precious about its own suggestions.
- **Report, do not publish.** Review requests go in your own package with
  `README.md` as its entry point.

## Rounds

| Round | Units | Opens |
|---|---|---|
| 1 | ~~`KEY-001`~~ **accepted `bbd4583`** · ~~`KEY-002`~~ **accepted `33ac54c`** | closed |
| 2 | ~~`KEY-004`~~ **accepted `8c9941c`** | closed |
| 3 | ~~`KEY-003`~~ **accepted, criterion 3 withdrawn** | closed |
| 4 | **`KEY-005` first, then `KEY-006`** | **now** |

**The release candidate is not written yet** and is the architect's, not
yours. The cut is **exit criterion 7** and the owner's alone.
