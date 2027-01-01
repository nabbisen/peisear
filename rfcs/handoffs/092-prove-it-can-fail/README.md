# Series 092 — Prove it can fail

**Series `092` is OPEN, `main` is RED, and
[`KEY-004`](./KEY-004-one-ring-language.md) is the unit to take first — it is
what turns it green.** Then
[`KEY-003`](./KEY-003-what-the-measurement-earns.md), which now reads **both**
measurements. Four units, and `KEY-001` and `KEY-002` are done.

**[`KEY-001`](./KEY-001-the-ring-the-keyboard-reveals.md) is ACCEPTED
(`bbd4583`), and it is the best unit this series has produced.** All five of
`§6`'s conditions were met at source, the three proofs were performed and
reported with what was observed rather than that they were done, and **the
gate caught a real defect on its first real run** — so condition 2's synthetic
plant was not needed and the report says exactly that instead of claiming a
plant it did not make. The empty-population plant *was* performed for real,
reverted, and the original measurement reproduced identically. It also caught
its **own watcher** declaring a false `SUCCESS` (testing `.conclusion==""`
where `gh` reports `null`), fixed it, and re-verified the run directly — that
is the discipline this project has paid for sixteen times over.

**Two things it reported that the handoff did not ask for, both right**:
`realTabPress` had to be **duplicated** rather than imported, because
`drag-outcome-gate.mjs`'s `main()` runs unconditionally on import — recorded
as a residual in [`KEY-004 §5`](./KEY-004-one-ring-language.md) and scheduled
for the next series, not left in the diff; and `browser-checks/README.md` was
updated so `GATE-004`'s *“the fixture will not insert rows”* note does not
read as project-wide when it is now gate-specific.

**And `KEY-001`'s measurement proved the architect wrong, which is what it was
for.** This series was scoped on the claim that a button's ring colour *“is
the user agent's and exists nowhere in the cascade”*. **That was false.**
`daisyui.min.css` sets it on the plain `.btn` block — `oklch(var(--bc)/1)`,
`EDG-001`'s own value — and **every filled variant overrides it with its own
fill hue**, which is exactly why one control in 82 failed and 81 did not.
Corrected in `RFC 051 §9` **E4**, `RFC 052 §6` **E1**, the index, and
[`KEY-001 §1`](./KEY-001-the-ring-the-keyboard-reveals.md) itself — corrected
there rather than deleted, because you worked from it.

**[`KEY-002`](./KEY-002-a-count-borrowed-from-the-neighbour.md) is ACCEPTED
(`33ac54c`).** Its central claim was re-verified independently:
`requirements.md` still shows five occurrences of *four flows*, but the two
wrong assertions are gone and two of the five are now quotations inside your
own correction note — right, since a note saying the entry *read* that phrase
must contain it. Survivors byte-identical at `+13` lines,
`external-design.md` untouched, governing status correctly left for
`KEY-003`.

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
| 1 | ~~`KEY-001`~~ **accepted `bbd4583`** · ~~`KEY-002`~~ **accepted `33ac54c`** | closed |
| 2 | **`KEY-004` first — `main` is red** · then `KEY-003` | **now** |

**The release candidate is not written yet** and is the architect's, not
yours. The cut is **exit criterion 7** and the owner's alone.
