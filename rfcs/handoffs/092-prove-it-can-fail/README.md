# Series 092 — Prove it can fail

**Series `092` is OPEN and `main` is GREEN again. One unit is outstanding:
[`KEY-003`](./KEY-003-what-the-measurement-earns.md) — take it now.** It reads
**both** measurements, `KEY-001`'s and `KEY-004`'s, and it is the last unit in
the series. Four units; three are accepted.

**[`KEY-004`](./KEY-004-one-ring-language.md) is ACCEPTED (`8c9941c`).** CI
re-verified directly: **56/56 and 2/2**. One file, `+41 −0`, one
comma-grouped rule, and a comment that states the mechanism and says
**“only `btn-primary` was measured”** in as many words — the
measured-versus-inferred distinction written in rather than implied.

**Criterion 3 was answered beyond what it asked, and that is the part worth
naming.** Asked whether any ring got *worse*, the unit did not infer it from
the exit code: it dumped all 82 controls' own measurements against the
pre-repair stylesheet and against the repair, then **compared by identity —
flow, page, tag, class, text — rather than by position**, and reported same 82
identities, **zero** decreases, **zero** category changes, and the known
failure moving **1.81:1 → 7.42:1**. Comparing by identity rather than index is
the difference between a comparison and a coincidence, and it was not asked
for.

**Two corrections the architect made in the acceptance commit**, both in
`app.css`, neither a defect in this unit's reasoning:

- **`EDG-001`'s own comment has been wrong since series `066`.** It reads
  *“the same sheet already knows better: … `.btn`/`a` ring in
  `currentColor`”*. **`.btn` does not.** The base `.btn` rings in
  `oklch(var(--bc)/1)` — `EDG-001`'s own value, so its conclusion held —
  while only `.btn-ghost`/`.btn-link`/`.btn.glass` use `currentColor` and the
  **eight filled variants ring in their own fill hue**. That false clause is
  plausibly where the architect's own *“the painted colour is the user
  agent's”* came from, and it is why this defect went unmeasured for 26
  releases. Corrected in place with a dated note, because leaving it would
  put two contradicting readings of one stylesheet 40 lines apart in one
  file.
- **The `README.md §3.5` citation, copied from `EDG-001`.** It **does**
  resolve — series `066`'s README numbers `§3` as a list, and item 5 is the
  judgement rule `EDG-001` leans on. The architect nearly reported it as
  dangling by greping for a `3.5` *heading*, which is the wrong spelling and
  the second time that mistake has nearly discredited a true citation. The
  item supporting **this** sentence is `§3` item 1, *“No new colour”*; the
  comment now cites `EDG-001`'s in-file intent instead, which says it plainly
  without a path a reader of a stylesheet cannot follow.

**[`KEY-001`](./KEY-001-the-ring-the-keyboard-reveals.md) is ACCEPTED
(`bbd4583`)** — all five of its `§6` conditions met at source, the three
proofs reported with what was *observed*, the gate catching a real defect on
its first real run, and its own watcher's false `SUCCESS` caught and fixed.
**Its measurement is what proved the architect's cascade claim false**; see
`RFC 051 §9` **E4** and `RFC 052 §6` **E1**.

**[`KEY-002`](./KEY-002-a-count-borrowed-from-the-neighbour.md) is ACCEPTED
(`33ac54c`)** — two wrong assertions removed, the six correct occurrences
untouched, `external-design.md` byte-identical, the status correctly left for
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
| 2 | ~~`KEY-004`~~ **accepted `8c9941c`** · **`KEY-003` outstanding** | **now** |

**The release candidate is not written yet** and is the architect's, not
yours. The cut is **exit criterion 7** and the owner's alone.
