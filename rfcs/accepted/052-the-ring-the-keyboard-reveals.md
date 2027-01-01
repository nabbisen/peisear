# RFC 052: The ring the keyboard reveals

**Status**: **Accepted** 2027-01-01 by the owner, *“Yes. Accepted.”*, proposed
the same day. From here it takes **errata, never scope** — the rule whose
misapplication to `RFC 051` is why this document exists.
**Target**: `0.89.0`.
**Supersedes**: `RFC 051` `D5`, and corrects `RFC 051 §2`.
**Related spec sections**: `NFR-A11Y-001`, `NFR-A11Y-005` (`§5.3`), `§10.62`.

## Summary

`RFC 051` decided to measure `NFR-A11Y-001`'s focus rings and prescribed **a
new gate file** to do it. That prescription was made without reading the gate
whose name answers the question. **This RFC strikes it.** The measurement
`RFC 051` wants already exists in this product; what is missing is a
population and a way of delivering focus. Nothing here changes what is
measured, the 3:1 threshold, the three-flow population, or `D4`'s status rule.

**Why this is a separate document and not a note inside `RFC 051`**: it takes
a decision away and adds a proof obligation, which is scope. `RFC 047`'s test
is *"Does this edit change what anyone must do?"* — and scope *"does not
belong in the accepted document at all"*.

## §1 — what `RFC 051 §2` should have said

**`contrast-gate.mjs` (`SWP-001`, series `068`, 533 lines) already measures a
focused outline's contrast at 3:1 against the ancestor chain excluding the
element.** Exactly, not approximately:

- its header names **WCAG 1.4.11, non-text, 3:1** as half its remit, alongside
  1.4.3;
- `borderScanExpr()` calls `el.focus()`, reads `csFocus.outlineColor`, and
  compares it against `paintBgChain(chainExcl)` — **the chain excluding the
  element** — failing below `need: 3`;
- every colour is resolved by `fillRect` + `getImageData`, **never by string
  parsing**, because `getComputedStyle` can hand back an `oklch(...)` string
  this Chrome will not normalise;
- it carries an `unpaintable` category for a colour the canvas refuses, and an
  exempt-and-log category for a boundary `EDG-002 §4` settled.

**So `RFC 051`'s `D2` and `D3` restate decisions this product made at `068`.**
They are not wrong and they are not withdrawn — they agree with the
implementation — but they were presented as open questions and they were not.

## §2 — what is actually missing

**The population.** `borderScanExpr()`'s selector is:

    '.input-bordered, .select-bordered, .textarea-bordered, .checkbox'

**Form controls only. Buttons and links are absent.** That is the whole of the
residue `NFR-A11Y-001` carries on ring visibility, and it is narrower than
`RFC 051 §1` implies.

**And the delivery of focus, which is the finding underneath.** Surveyed across
all **8** files in `browser-checks/`:

| File | real `Tab` | measures a ring | names `:focus-visible` |
|---|---|---|---|
| `drag-outcome-gate.mjs` | **yes**, 4 sites | **no** — zero `outline` mentions | no |
| `contrast-gate.mjs` | no | **yes**, 9 `outline` mentions | no |
| the other six | no | no | no |

**No gate in this product names `:focus-visible`.** An ordinary button's ring
exists *only* under that pseudo-class — the served rule is
`.btn:focus-visible{outline-style:solid;outline-width:2px;outline-offset:2px}`,
with **no `outline-color`** — and a browser is entitled to withhold
`:focus-visible` from programmatic focus. So widening the selector alone may
read buttons in a state with no ring at all and **skip them silently** at the
gate's own `outlineStyle !== 'none'` test: **a green gate over an empty
population**, which is the failure `RFC 051` was written against.

## §3 — the decisions this document asks for

### S1 — no new gate file

**Decided**: the work extends `contrast-gate.mjs`. A new file would duplicate
`paintLayer`, `paintBgChain`, `contrastOf`, `ancestorChain`, the `unpaintable`
category and the non-degenerate-population check — five mechanisms that exist
and are already trusted by a CI job. `RFC 051 D5`'s *"a new gate file"* is
**struck**. Its second half — that the CI job's own name must be updated to
name what it now covers — **stands**, because that job's name is a list and a
reader uses it as one.

### S2 — focus is delivered by a real key event, and the method is proved able to fail first

**Decided**: focus for this measurement is delivered by
`Input.dispatchKeyEvent`, the mechanism `drag-outcome-gate.mjs` already uses,
**not** by `el.focus()`.

**And before any result from it is believed, the check is broken and observed
to notice.** This is `A11Y-006 §5`'s standing precedent in this repository:
*"Prove each check can fail. Before reporting that a flow completes, break it
and confirm the check notices."* **Whether `:focus-visible` matches a real
`Tab` but not `el.focus()` is unmeasured as of this document** — it is the
first thing the series measures, and this RFC deliberately does not assert it.

### S3 — an unpaintable ring is reported, never skipped

**Decided**: if a control's resolved `outline-color` is a value the canvas
refuses — which is the expected outcome for a ring whose colour the author
stylesheets never set — it goes to the existing `unpaintable` category **and
is reported**. It does not fall out of the population silently, and the gate
does not pass by virtue of having measured nothing.

**This is the one outcome that would change what the release can claim.** A
ring painted by the user agent, in a colour no stylesheet names, cannot be
asserted against 3:1 by reading the cascade; `RFC 051 D4` already forbids
pinning it to one colour on a single measurement. **If that is what the
measurement finds, the release reports it and `NFR-A11Y-001`'s status does not
move on the strength of the buttons.** Said here so it is not discovered as a
disappointment later.

### S4 — the three flows are unchanged

**Decided**: nothing here touches `RFC 051 D1`. The population is the three
flows `NFR-A11Y-001`'s own sentence names, as the owner accepted on
2027-01-01, and `D4`'s status rule governs unchanged.

## §4 — what this does not do

- **It does not re-decide the threshold or the mechanism.** `068` decided
  both; `§1` records that `RFC 051` should have said so.
- **It does not widen any requirement.** No new obligation on the product.
- **It does not claim the button ring is invisible.** That is unknown, and
  `S3` says what happens if it cannot be measured at all.

## §5 — the decision this document asks for

**Accept this RFC**, which strikes `RFC 051 D5`, settles `S1`–`S4`, and lets
series `092` open on a mechanism that exists. `RFC 051` remains the governing
RFC for `0.89.0` and entry criterion 1 is already satisfied by it; this
document changes the mechanism, not the release.

## §6 — errata

### E1 — 2027-01-01: `§2`'s cascade claim, corrected

`§2` says an ordinary button's `:focus-visible` rule carries *"no
`outline-color`"*. **True of that rule, and misleading about the cascade.**
`daisyui.min.css` sets `outline-color` on the plain `.btn` block —
`oklch(var(--bc)/1)`, the value `EDG-001` chose for inputs — and **every
filled variant overrides it with its own fill hue**
(`.btn-primary{outline-color:oklch(var(--p)/1)}`, and the same for
`-secondary`, `-accent`, `-neutral`, `-info`, `-success`, `-warning`,
`-error`); `.btn-ghost`, `.btn-link` and `.btn.glass` use `currentColor`.
See `RFC 051 §9` E4 for the full table and the mechanism.

**`S1`–`S4` are unaffected.** `S2`'s reason for using a real key event was
never the colour — it was whether `:focus-visible` matches at all, and
`KEY-001` measured that it does, **82/82**, under a real
`Input.dispatchKeyEvent` `Tab` and **not** under `el.focus()`. `S3`'s
unpaintable category stands and measured **0**. What changes is only why a
rendered measurement was required: not because the colour is absent from the
cascade, but because `var(--p)` cannot be resolved per theme or composited
against a background by reading a stylesheet.
