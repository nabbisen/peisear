# Series 092 — Prove it can fail

**Series `092` is OPEN. One unit is outstanding right now:
[`KEY-001`](./KEY-001-the-ring-the-keyboard-reveals.md) — resume it, and read
its new [`§6`](./KEY-001-the-ring-the-keyboard-reveals.md) first, which rules
on your blocking finding.** Round 2 is
[`KEY-003`](./KEY-003-what-the-measurement-earns.md) and it **cannot start
until `KEY-001` reports**, because what it writes depends on what `KEY-001`
measures. Three units, two rounds.

**[`KEY-002`](./KEY-002-a-count-borrowed-from-the-neighbour.md) is ACCEPTED
(`33ac54c`). Nothing further is owed on it.** The architect re-verified its
central claim independently: `requirements.md` still shows five occurrences of
*four flows*, but **the two wrong assertions are gone and two of the five are
now quotations inside your own correction note** — which is right, since a note
saying the entry *read* that phrase must contain it. The three survivors are
byte-identical, shifted `+13` lines; `external-design.md` is untouched at
identical line numbers; and the governing status is correctly left alone for
`KEY-003`. CI is green on that commit: **56/56 and 2/2**.

**Two things in it went past what the handoff asked, and both were right.**
Closing the normative sentence into a semicolon list and recording the
open-versus-defining reading **in the requirement itself** was the shape asked
for, but separating *why the population is closed* from *why the count was
wrong* into two distinct notes was yours — they are genuinely two facts and
each now has one home. And re-triaging the eight occurrences independently
rather than trusting this handoff's line numbers is exactly what `KEY-002 §2`
asked for and is rarely actually done.

**`KEY-001`'s blocking finding is answered in that unit's `§6`: your option A,
with five conditions.** The finding was verified at source and **the defect was
in the handoff, not your work** — `§3` item 1's *"over HTTP"* clause assumed a
fixture path that does not exist, which made `AC1`, `AC2` and `§2` item 3
mutually unsatisfiable. That is the architect's error. `AC2` is **not**
relaxed; the fixture makes it satisfiable as written.

## The release

`0.89.0`. Governing RFCs:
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
| 1 | `KEY-001` (resume, see its `§6`) · ~~`KEY-002`~~ **accepted `33ac54c`** | **now** |
| 2 | `KEY-003` | when `KEY-001` has reported its measurement |

**The release candidate is not written yet** and is the architect's, not
yours. The cut is **exit criterion 7** and the owner's alone.
