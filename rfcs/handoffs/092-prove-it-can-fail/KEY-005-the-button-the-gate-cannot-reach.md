# `KEY-005` — The button the gate cannot reach

**Series**: [`092`](./README.md), **reopened**. **Governing**: `RFC 051 D4`,
`RFC 052 S1`, `S2`. **Round 4.** Take this before
[`KEY-006`](./KEY-006-a-rule-for-a-population-of-zero.md) — that unit narrows
the rule this unit measures, and narrowing before measuring would leave the
measurement describing a stylesheet that no longer exists.

**Why this exists.** `0.89.0` was at exit criterion 7, approved, when the
owner asked for it to be verified against his fundamental philosophy. It does
not pass yet. The release's own gate **cannot reach the most destructive
control in the product**, and the release said nothing about it until that
check. This is the defect `092` exists to fix, one level down, in the release
named *Prove it can fail*. **The architect found it after recommending the
cut, which is late**; it is written down rather than smoothed over.

---

## §1 — the finding, measured

**This product renders two of DaisyUI's eight filled button styles.**

| Variant | Occurrences in `crates/peisear-web/src/` | Reached by `KEY-001`'s gate |
|---|---|---|
| `btn-primary` | **44** | **yes** — 82-control walk, measured `1.81:1` → `7.42:1` |
| solid `btn-error` | **1 rendering site** — `components/confirmation.rs:84` | **no** |
| `btn-secondary`, `-accent`, `-neutral`, `-info`, `-success`, `-warning` | **0** | n/a |

`components/confirmation.rs:84` is
`<button type="submit" class=grow("btn btn-error btn-sm")>` carrying
`MessageKey::DeleteButton` — **the confirm control of the interstitial the
four destructive flows gained at `0.25.0`**.

**`KEY-001`'s three flows are `list → detail → back`, `edit and cancel`, and
`mark a notification read`. None is destructive**, so the gate never visits
that button. `KEY-004` repaired its ring **from the mechanism, not from a
measurement**.

**The mechanism's reasoning does carry, and that is not the same as a
measurement.** After `KEY-004` a ring's colour no longer depends on the fill,
and `EDG-001` measured that colour at `17.21:1` (on `base-100`) and `14.05:1`
(on the page body). Expect this button to pass. **Expecting is the thing this
series refuses.**

**Note for your own triage**: `btn-error` also appears as
`btn-outline btn-error` (`projects.rs`, `issues.rs` — `CLR-001` dropped the
solid form at those sites at `3.08:1`). **An outline variant is not a filled
one** and is not this unit's subject; `confirmation.rs:60`'s comment records
the solid form there at `6.83:1` for its *fill*, which is the button's face,
not its focus ring. Re-derive this table on your own tree and **report a
disagreement instead of acting on either reading**.

---

## §2 — prove it can fail, first

`A11Y-006 §5`: *"Prove each check can fail. Before reporting that a flow
completes, break it and confirm the check notices."* `KEY-001` did this and
it is why its result is believable. Three proofs, **performed before the
measurement is reported**:

1. **The new flow actually arrives.** Assert the interstitial is on screen —
   its heading, or the `Delete` button's own text — before any `Tab` is
   pressed. A flow that silently fails to reach the page would report zero
   controls and look like a pass.
2. **The Delete button is in the measured population, by identity.** Report
   the control's tag, classes and text, and assert the class list contains
   `btn-error` **and not** `btn-outline`. A walk that reached the page but
   tabbed past the button proves nothing.
3. **The check can still fail on this flow.** Plant it: force the ring to a
   failing colour (or read against a deliberately wrong backdrop), confirm a
   **non-zero exit naming this control**, then restore and confirm the file
   is byte-identical. An empty-population pass is the failure mode `KEY-001`
   planted for, and a new flow is exactly where it recurs.

---

## §3 — the work

**Extend `browser-checks/contrast-gate.mjs`** — **no new gate file**
(`RFC 052 S1`) — to walk one additional path that reaches a destructive
confirmation interstitial, press a **real `Input.dispatchKeyEvent` `Tab`**
(`RFC 052 S2`, never `el.focus()`), and measure the focused ring the same way
the existing walk does: `getComputedStyle().outlineColor` against
`paintBgChain`, `fillRect` + `getImageData`, the same `need: 3`, the same
`unpaintable` and exempt-and-log categories.

**Reuse, do not re-implement.** `realTabPress` already exists in this file.
If reaching the interstitial needs a helper that
`drag-outcome-gate.mjs` also has, **do not duplicate it a third time** —
`KEY-004 §5` already records that file's missing `import.meta.url` guard as
why duplication happened once. Say what you chose and why.

**Report the measured figure whatever it is.** If it passes, say by how much.
If it fails, **stop and report** — that is a live contrast defect on a
destructive action, and what happens next is the architect's call, not a
repair you improvise.

---

## §4 — out of scope

- **`NFR-A11Y-001`'s flow population is unchanged at three.** `RFC 052 S4`
  fixes it and `RFC 051 D1` decided it; this unit adds a path a **gate**
  walks, not a flow the **requirement** names, and imposes **no new
  obligation on the product** (`RFC 052 §4`). Do not touch `D1`, `S4`, or the
  requirement's text.
- **Do not narrow the `app.css` rule** — that is `KEY-006`.
- **Do not move any requirement's status**, and do not touch `Cargo.toml`,
  either *Covers release* field or either Appendix C — `spec_scan` rule 4
  requires those to equal the workspace version exactly, and the release
  candidate owns them. `KEY-003`'s criterion 3 was withdrawn for demanding
  precisely this.
- **Do not write or amend `CHANGELOG.md`.** The architect folds your figure
  into the pending `0.89.0` section.

---

## §5 — acceptance criteria

Each names who performs it.

1. **You**: the three proofs of `§2` performed and reported with what was
   *observed*, including the planted failure's own message and the
   byte-identical restore.
2. **You**: the Delete button's focus-ring ratio measured and reported, with
   the backdrop it was measured against named, and its identity (tag, classes,
   text) shown.
3. **You**: the gate's total population reported before and after — the walk
   must still reach `KEY-001`'s **82** controls, and the new path's controls
   reported separately, so nobody has to infer which number grew.
4. **You**: `cargo fmt --all -- --check` and `cargo test -p peisear-web --lib`
   both at real exit 0, reported as their real exit codes. **`css_scan` reads
   `browser-checks/*.mjs`** (`browser_check_files`), so the lib suite is a
   gate this edit touches — run it, do not reason about it.
5. **You**: if the gate file changed, the gate itself re-run to a real exit
   code on your own tree, and that code reported.

---

## §6 — what this unit is worth

`0.89.0`'s headline is that a keyboard gate now measures what `Tab` actually
reaches. **Until this unit lands, that sentence is true of three flows and
silent about the one control whose misuse cannot be undone.** The cut is held
until it does.
