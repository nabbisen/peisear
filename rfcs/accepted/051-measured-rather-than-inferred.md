# RFC 051: Measured rather than inferred

**Status**: **Accepted** 2027-01-01 by the owner, *“Yes. Accepted.”*, proposed
the same day and **amended once before acceptance took effect**. The first
acceptance came with *“verify carefully it matches my fundamental philosophy”*,
and that check **struck `D1` outright** — it had invented a flow to match a
count borrowed from another requirement — so the text went back and was accepted
again on this version. The amendment was made **in place while the document was
still in `proposed/`**; from here it takes **errata, never scope** (`RFC 047`).
**Entry criterion 1 is satisfied by this acceptance.** Approval of the release
itself is **exit criterion 7** and has not been asked for. The governing row for
`0.89.0` was authorized earlier the same day — **the row, not the cut** — after
an earlier subject for that release was authorized and withdrawn on the owner's
philosophy check. **Entry criterion 1 is not satisfied until this document is
accepted**, so no series may open on it. Approval of the release itself is
**exit criterion 7** and has not been asked for.
**Target**: 0.89.0
**Related spec sections**: `NFR-A11Y-001`, `NFR-A11Y-002`, `NFR-A11Y-005`
(`§5.3`), `§0.6`'s status vocabulary, `§10.61`–`§10.63`
**Last updated**: 2027-01-01

## Summary

`NFR-A11Y-001` is **P0** — *"product-defining; violating it makes the product
something else"* — and **has never been exercised**. Its own audit note says
so: *"No browser was available, so every row was assessed from real
server-rendered markup, **not driven with a keyboard**."* That audit was sound
for what it claimed, and it claimed **necessary conditions**. Its stated open
residue is *"that the focus ring is actually visible against each background at
each control's size."*

**The condition that forced that method is gone, and one gate in this
repository already presses a real `Tab` for exactly this reason.**

This RFC proposes driving the requirement's own flows with the keyboard and
measuring the ring where focus lands. **It proposes no new requirement, no new
dependency, no new gate framework, and no claim about assistive technology.**
What it decides is narrower than it sounds: **which flows**, **what "visible"
means**, **what the ring is measured against**, and **what status a green gate
may reach**.

## §1 — the measurement this comes from

**`NFR-A11Y-001` is the register's highest-priority entry whose governing
status is neither `Implemented` nor `Met`.** Measured 2027-01-01 across all
**184** entries by `§0.6`'s own rule — the **last** `*Status*` line in an
entry's body governs, which is what `spec_scan`'s `governing_status_token`
implements — it is the only **P0** in that set; `NFR-A11Y-005` is the only P1.
Its governing status is `Audited (QA-011, post-0.27.0) — no structural failure
found`, and `spec_scan` maps `Audited` to **Divergent**, with its reasoning
written out in that module rather than guessed here.

**Why the markup inference was sound.** `QA-011` established that DOM order
equals visual order, because `src/components/` contains no ordering classes at
all. **Re-measured 2027-01-01: still 0** — no `order-N`, no `order-first`/
`-last`/`-none`, no `flex-row-reverse`, no `flex-col-reverse`, anywhere in that
tree. The inference the audit drew was correct and remains correct.

**Why it cannot reach the residue, and why no static mechanism can.** Measured
2027-01-01:

- **`src/components/` styles no focus ring.** Every `focus:` utility in that
  tree sits on **two lines of `layout.rs`** (`:138`, `:166`), and both belong to
  the skip link revealing itself. No component carries a ring token at all.
- **The ring is a served-stylesheet property**: `daisyui.min.css` carries
  **69** `focus-visible` occurrences, `tailwind.css` **8**, `app.css` **1**.
- **And for buttons the served stylesheets do not settle it either.** Three rule
  blocks match `.btn` with `:focus-visible`. The ordinary one is
  `.btn:focus-visible{outline-style:solid;outline-width:2px;outline-offset:2px}`
  — **style, width and offset, and no `outline-color`**. Only the
  checked-checkbox and checked-radio variants carry a colour
  (`outline-color:var(--fallback-p,…)`); the third is a `.menu` rule ringing in
  `transparent`. **So the painted colour of an ordinary button's focus ring is
  the user agent's, decided at paint time.** Links are different and explicit:
  `a:focus-visible{outline:2px solid currentColor;outline-offset:2px}`.

**That is the structural argument.** A scan of component tokens cannot see a
ring the components do not carry; a scan of the served stylesheets cannot see a
colour the stylesheets do not state. `NFR-A11Y-005` `§10.62` already names this
exact blind spot for text colour — *"a colour no component class token itself
carries, which the first two mechanisms cannot see at all"*. **The focus ring
is the same blind spot one property over**, and for buttons it is worse,
because the value is absent from the cascade rather than merely indirect.

## §2 — what already exists, so nothing is re-litigated on feasibility

**Three of the four pieces are already in this repository.**

- **A real browser in CI.** `browser-checks/` holds **eight** `.mjs` files: a
  CDP harness (`cdp.mjs`), a screenshot tool (`doc-screenshots.mjs`), and
  **six gates that CI runs**, in one job, after `cargo build -p peisear`.
- **Real keyboard input, already proven here.** `drag-outcome-gate.mjs` defines
  `realTabPress`, which dispatches `Input.dispatchKeyEvent` as a
  `rawKeyDown`/`keyUp` pair with `key: 'Tab'`, and asserts on **two** surfaces
  that *"Tab from the acted-on row lands on the undo button"*. It dispatches a
  real `Enter` the same way. **Its own stated reason is this RFC's title**: that
  Tab order should be *"measured rather than inferred"*.
- **A ring-contrast instrument and a threshold, already chosen.** `EDG-001`
  (series `066`) measured DaisyUI's own `.input:focus{outline-color:
  oklch(var(--bc)/.2)}` at **1.52:1** on `base-100` and ~**1.51:1** on the page
  body, against **WCAG 1.4.11's 3:1 for a control's own state** — *"and a focus
  ring is exactly that"* — and overrode it to full `base-content`. It recorded
  at the time that `.checkbox:focus-visible` rings at **17.21:1** and that
  `.btn`/`a` ring in `currentColor`. **That last clause is right for links and
  not established for buttons**, per `§1`: no stylesheet here sets a button's
  ring colour. Recorded as an imprecision in a code comment, not a wrong claim
  in a requirement.

**The missing piece is the one this release adds**: nothing drives the
requirement's own flows, and nothing measures the ring where focus lands.

**The precedent is this requirement's own neighbour.** `NFR-A11Y-005` went
*Not verified* (0.19.1–0.27.0) → three static mechanisms → **widened at
`0.70.0` with a rendered browser check** (`SWP-001`, series `068`), *"not a
fifth static mechanism"*, once the static ones could not see the rest.
**`NFR-A11Y-001` is one step behind on the same road.**

## §3 — the decisions this document asks for

### D1 — the flow population is **three**, and the “four” belongs to another requirement

**The first draft of this section got this wrong, and the error is instructive
enough to keep.** It read the requirement's sentence as three items, read the
audit note's *"all four flows"* as authoritative, and **invented a fourth flow**
— *"edit a field and save"* — to reconcile them. It then presented that as a
decision derived from `RFC 049`'s principle that *a rule's population is
obtained mechanically and asserted by its own test, never inferred from prose*.
**Inventing a member to match a count is that principle's exact opposite.**

**What the measurement shows.** `NFR-A11Y-001`'s normative sentence names
**three** flows: *list to detail to back*, *edit and cancel*, *marking a
notification read*. The **four** comes from its neighbour. `NFR-A11Y-006 —
Mobile completion of key flows` names four in its own normative sentence —
*"reviewing and reading notifications; viewing `/today`; changing issue status
from the issue detail; viewing today's calendar"* — is `Met`, P1, and is the
requirement `external-design.md` points at: *"**Required** in the mobile column
marks the four flows that MUST complete on a phone → `NFR-A11Y-006`"*.
**The two sets are not the same**: they overlap in notifications alone, and
`NFR-A11Y-001`'s list-to-detail-to-back and edit-and-cancel appear in neither of
`NFR-A11Y-006`'s remaining three.

**So a P0's status note has carried a neighbouring P1's flow count since
`QA-011` (post-0.27.0)**, in **three** places inside `NFR-A11Y-001` — twice as
*"all four flows"* and once as *"adjacent, not in the four flows"* — and
**nothing checks it**, which is how it survived every release since.

**Decided**: the population is the **three** the requirement's own sentence
names, the gate asserts its own count of three, and **this release corrects the
three occurrences of the wrong count** in that entry.

1. **list → detail → back**
2. **edit and cancel**
3. **mark a notification read**

**`/settings` and sign-out stay outside it**, as the entry already says —
reachable only through the header's DaisyUI dropdown, which opens on
`:focus-within`. The correction changes that note's *count*, not its substance.

**One thing in this decision is the owner's and not the architect's.** The
sentence reads *"**Every** primary flow — [the three] —"*, and an em-dash
apposition can be defining or illustrative. Closing it at three reads it as
defining. **That is a narrowing of an apparently open obligation on a P0**, and
narrowing it silently through a gate's scope would be the worse way to do it.
`NFR-A11Y-006`, which closed its population in its own sentence with a
semicolon list, is the shape this entry should have had. **The architect's
position**: read it as defining and say so in the entry, because an open
population on a P0 is a requirement no test can ever satisfy, and three named
flows measured beats "every flow" inferred. **Decided by the owner 2027-01-01**, accepting this
RFC on the question as put: *“every primary flow”* is **defining**, the three
named flows are the population, and the entry says so. The illustrative reading
is recorded as what was offered and not taken.

### D2 — "visible" means a measured ratio, not the presence of an outline

**Decided**: ≥ **3:1**, WCAG 1.4.11, the same threshold and the same reasoning
`EDG-001` already used in this product — reused rather than re-chosen.

**Why not the weaker assertion.** "An outline exists" is exactly what
`.btn:focus-visible` already guarantees, and `§1` shows that tells us nothing
about whether anyone can see it. An unmeasurable assertion is how `QA-011`
acquired this residue in the first place, and repeating it would be the defect
rather than the fix.

### D3 — the ring is measured against what it is drawn against

**This is the detail that makes the measurement correct or wrong, so it is
decided here and not left to the gate's code.** `outline-offset: 2px` places
the ring **outside** the control. The relevant background is therefore **what
sits behind the control at that offset**, not the control's own fill — which for
a filled button is a different colour, and may be a different colour on each
screen the control appears on.

**Decided**: the gate samples the painted pixels at the ring's own position and
compares them with the painted pixels immediately outside it, per control, on
the screen the flow actually reaches. **Not** a token-level computation, which
is the thing `§1` establishes cannot work.

### D4 — what a green gate may do to the status, and what it may not

**Decided**: on a green gate over the whole of D1's population — **all three
flows** — with the adjacency note preserved and its count corrected,
`NFR-A11Y-001` becomes **`Implemented`** — the condition this
clause carried is met, D1's reading having been accepted 2027-01-01 —
`§0.6`'s own definition is *"shipped and covered by at least one automated
test"*, and this would be that test.

**And three things it may not do**, stated now so they are not negotiated at a
cut:

- **A narrowed gate buys no status.** If the gate covers two of the three
  flows, the entry stays as it is. Status follows the population, not the
  effort.
- **A failing control is fixed or recorded, never excluded.** If a ring fails
  3:1, the release either repairs it — `EDG-001` is the precedent, a colour
  override in `app.css` with its reasoning in the comment — or records the
  failure as a compliance gap. **It does not become an exclusion** so the gate
  can be green.
- **And a repair may not replace a user agent's own ring with a fixed colour
  on one measurement.** `§1` establishes that an ordinary button's ring colour
  comes from the user agent, not from this product. A browser that chooses that
  colour may be choosing it **to be visible against whatever is behind it**, and
  pinning it to one value would defeat that on every background except the one
  measured. **Unmeasured, and stated as a constraint rather than a finding**:
  where the failing ring is one this product's own stylesheets colour, repair it
  as `EDG-001` did; where it is the user agent's, **record it and bring it**
  rather than override it in the same release.
- **No status may be claimed for assistive technology.** This requirement is
  about the keyboard. `NFR-A11Y-002` owns focus management and is already
  `Met at 0.41.0`; announcement is neither entry's subject.

### D5 — a new gate file, and the CI job's own name

**[Superseded 2027-01-01 — see `§9` E3 and `RFC 052`. The decision below is
left exactly as accepted; this line is a pointer, not a change to it.]**

**Decided**: a new `browser-checks/` gate rather than an extension of
`drag-outcome-gate.mjs`, whose subject is drag outcomes and the undo control.
**And the CI job's name is updated in the same change**, because that job's name
enumerates its gates and `ROADMAP.md`'s *Unscheduled work* already records an
instance of such labels understating what they run.

## §4 — what this release does not do

- **It does not widen `NFR-A11Y-001`.** Its **normative sentence is unchanged**.
  What this release does change in that entry is **a count that was always
  wrong** (D1) and, if the owner accepts D1's reading, one sentence saying the
  three named flows are the population. **Neither adds an obligation**; the
  first removes a borrowed number and the second closes an open one.
- **It does not touch `NFR-A11Y-005`**, which is `Measured and repaired` and
  already has its rendered gate. No contrast mechanism is added.
- **It adds no dependency.** `cdp.mjs` and Node are already what the six
  existing gates run on.
- **It makes no claim about screen readers, magnification, reduced motion, or
  colour-blind rendering.** Each is a different requirement or none.
- **It does not audit `/settings` or sign-out**, per D1.

## §5 — what the product says

**No user-visible string changes, and no screen changes**, unless D4's second
clause fires and a ring colour is repaired — in which case the change is a
stylesheet override with its measurement in its own comment, exactly as
`EDG-001` and `PLC-001` did, and the release says so in `CHANGELOG.md` in those
terms.

**`requirements.md` changes in one place**: `NFR-A11Y-001`'s status line and
the record of how it moved, including **the population D1 fixes** so that a
later reader does not have to re-derive "four" from a sentence that reads as
three.

## §6 — alternatives, named so they are not rediscovered

- **A fifth static mechanism.** Refused in `§1` on measurement, not on taste:
  for an ordinary button the ring's colour is **absent from the cascade**, so
  no static reading of components or stylesheets can produce it. This is the
  same conclusion `NFR-A11Y-005` reached at `0.70.0` one property over.
- **Asserting that an outline exists.** Refused in D2 — already guaranteed,
  already uninformative.
- **Driving all screens rather than the requirement's flows.** Refused: the
  population would then be the architect's rather than the requirement's, which
  is how an acceptance criterion inherits a scope nobody authorized.
- **A human keyboard walk instead of a gate.** Named and not chosen, and this
  is the one the owner may reverse. A gate runs on every push and a walk
  happens once; but a machine pressing `Tab` is **not** a person using the
  product, and no gate establishes that the experience is good. **The
  architect's position**: the gate replaces an inference with a measurement and
  is strictly better evidence than what the entry rests on today, so it should
  carry the status — and if the owner wants a human walk as well, it is a
  separate record and not a gate.
- **Taking the audit note's “four” and enumerating four flows.** **This RFC's
  own first draft, withdrawn on the owner's philosophy review** the day it was
  accepted. It invented *“edit a field and save”* to reach four, and cited
  `RFC 049` while doing the thing `RFC 049` forbids. **Recorded rather than
  deleted**, the same way `RFC 025 §6` records the draft this architect's
  predecessor had reversed there.
- **Fixing the button ring colour first, without a gate.** Refused: it would
  repair a thing nobody has measured, on a prediction about what a browser
  paints. The gate is the measurement; the repair, if any, follows it.

## §7 — what this RFC does not claim

- **It does not claim the ring is currently invisible.** `§1` establishes that
  the colour is **not determined by this product's stylesheets** for ordinary
  buttons, which is a statement about the cascade and **not** a measurement of
  what Chrome paints. Whether any control fails 3:1 is **unknown until the gate
  runs**, and the first run is that measurement.
- **It does not claim `QA-011` was wrong.** It was right about what it
  measured and explicit about what it could not.
- **It does not claim the three flows are every keyboard path**, only that they
  are the population `NFR-A11Y-001`'s own sentence names.
- **It does not claim `NFR-A11Y-006` is wrong.** That requirement names its four
  flows correctly, in its own sentence, and is `Met`. What is wrong is
  `NFR-A11Y-001` having borrowed its count.

## §8 — the decision this document asks for

**Accept this RFC**, which satisfies entry criterion 1 for `0.89.0` and settles
D1–D5. The row is already authorized; the cut is exit criterion 7 and is not
asked for here.

## §9 — errata

**Appended, not edited.** The sentences below are left standing in `§3`; this
section corrects them. That is the precedent `RFC 029 §7` set — appended
`+90 −0`, with the sentence it corrects left in place — and the practice
`RFC 047` proposes to codify. **`RFC 047` is still in `proposed/`**, so it is
cited here as a proposal and not as authority; the authority is the precedent.

### E1 — 2027-01-01: `D1`'s *"three places"* is wrong; the count is **two**

`D1` states that the borrowed count is wrong *"in **three** places inside
`NFR-A11Y-001`"* and glosses that as *"twice as 'all four flows' and once as
'adjacent, not in the four flows'"*. **That gloss is self-contradicting** —
it describes three sites while naming two — and the measurement gives **two**.
The word *four* occurs **exactly twice** in that entry's 25 lines
(`requirements.md:3047`–`3071` at `bc73aed`):

| Line | Text | Verdict |
|---|---|---|
| `3056` | *"across all four flows"* | **wrong** — the population is three |
| `3068` | *"Adjacent, not in the four flows"* | **wrong** — same borrowed count |

**This errata is the same defect `D1` is about**, committed in the sentence
describing it: a prose count written beside its own list without being run.
It is recorded rather than quietly fixed for that reason.

### E2 — 2027-01-01: the triaged population, which `D1` did not state

`D1` names the defect but never bounds it, and a correction unscoped to
*every place that states the thing* is how such a repair goes wrong. The exact
phrase *four flows* occurs **five** times in `requirements.md` and **three** in
`external-design.md`. **Two of those eight are wrong — both above.** The other
six are **correct as written and MUST NOT be changed**:

- `requirements.md:3488` — `NFR-A11Y-006`'s own *"only the four flows this
  requirement names"*. Its count.
- `requirements.md:5629` — `NFR-CMP-008`'s compliance table, which says
  *"Mobile completion (`NFR-A11Y-006`) verified by driving all four named
  flows"*. Cites the right requirement.
- `requirements.md:12175` — a release-history row, *"four flows, three
  viewports, emulated touch, both status paths"*. `NFR-A11Y-006`'s audit, and
  a frozen record besides.
- `external-design.md:537` and `:2878` — **a different sense entirely**: the
  four *destructive* flows that gained a server-rendered interstitial at
  `0.25.0`. Nothing to do with keyboard or mobile.
- `external-design.md:2259` — the mobile column's marker, which points at
  `NFR-A11Y-006` by name.

**Outside the two specifications, nothing is corrected.** `QA-011` is where
the borrowing began — *"The requirement names four flows"* — but a handoff is
a frozen record of what was asked, not a document that is brought up to date;
the same holds for `rfcs/done/`, the other handoffs, and the `history/`
snapshot. **The origin is named, not rewritten.**

### E3 — 2027-01-01: withdrawn from this document; it was scope, filed as errata

**What stood here was 70 lines and it did not belong in this document.** It
struck `D5` and replaced the mechanism that decision prescribes. By `RFC 047`'s
one-line test — *"Does this edit change what anyone must do?"* — that is
**scope**: errata *"take nothing away and demand nothing new"*, and `RFC 047`
lists **"a proof obligation struck or added"** among the things that are scope.
It took `D5` away and demanded a new proof obligation. Scope *"does not belong
in the accepted document at all"*.

**Both routes agree, which is why this is acted on rather than argued.**
`RFC 047` is still `proposed/`, so its test does not bind; the authority is
precedent, and the precedent cited in this section's preamble — `RFC 029 §7`,
appended `+90 −0` — appended a **measurement**. **This repository has no
precedent for withdrawing a decision by errata.**

**And leaving it would have built the defect this architect reported against
`RFC 034 §2.4`**: a document asserting a thing and its negation at the same
level, `D5` saying *build a new gate file* and `§9` saying *do not*. That
residual is on record as needing the owner's call. Creating a second one, in a
document accepted the same day, is not a trade this project makes.

**Its substance is unchanged, was accepted 2027-01-01, and lives in
[`RFC 052`](./052-the-ring-the-keyboard-reveals.md)**, as decisions
rather than as a note: the gate that already measures a focused outline at 3:1,
the selector that omits buttons and links, the fact that no gate in this
product names `:focus-visible`, and the obligation to prove the check can fail
before it is trusted. **The removed text is in this repository's history at
`39d0929`.** Nothing is lost; it is filed where a decision can be accepted or
refused.

### E4 — 2027-01-01: the ring colour is the author stylesheet's, not the user agent's

**Found by `KEY-001`'s measurement, which is what this RFC was for.** `§1`'s
bounded statement is true — `.btn:focus-visible{outline-style:solid;
outline-width:2px;outline-offset:2px}` carries no colour — but **the
inference drawn from it is false**, and it was published as *"the painted
colour is the user agent's and exists nowhere in the cascade"*.

**It is in the cascade, on the plain `.btn` block and on every filled
variant.** Measured in `daisyui.min.css` by taking every rule block whose
selector names `.btn` and whose body names `outline`:

| Selector | `outline-color` |
|---|---|
| `.btn` | `oklch(var(--bc)/1)` — **the exact value `EDG-001` chose for inputs** |
| `.btn-primary` · `-secondary` · `-accent` · `-neutral` · `-info` · `-success` · `-warning` · `-error` | **its own fill hue** — `oklch(var(--p)/1)` and so on |
| `.btn-ghost` · `.btn-link` · `.btn.glass` | `currentColor` |
| `.btn:focus-visible` | **none** — style, width and offset only |

**So the defect has a mechanism, and it is a better finding than the one this
RFC reasoned from.** The base `.btn` ring is already correct. **A filled
variant overrides it with the button's own fill colour**, and
`outline-offset: 2px` paints that ring *outside* the control, against the
page. A ring drawn in the same hue as the thing it surrounds cannot be relied
on to contrast with what is behind it. That is why, of **82** buttons and
links `KEY-001` reached by a real `Tab`, **exactly one failed**: the filled
`btn-primary` submit, at **1.81:1**. The other 81 were base, ghost, link or
`<a>` controls whose ring resolves to `--bc` or to a page-appropriate
`currentColor`.

**Why the conclusion still stands.** A static mechanism could read
`outline-color:oklch(var(--p)/1)` out of the sheet, but it cannot resolve
`var(--p)` per theme, and it cannot composite the result against whatever
sits behind the control. **The rendered measurement was still required** —
for the right reason this time.

**And `D4`'s repair constraint is not weakened, it is unmet.** That clause
forbids replacing *"a user agent's own ring"* with a fixed colour on one
measurement. **The ring is not the user agent's**, so the condition never
obtains and the clause has nothing to say here. Correcting a fact that leaves
a conditional clause intact while showing its condition unmet **changes
nothing anyone must do**, which is why this is errata and not scope under
`RFC 047`'s test — the distinction this document got wrong once already
(see `§9` E3).

**This is the fourth claim about this one area published without reading two
layers down**, the failure recorded against `D5` in `§9` E3 repeating itself
one property over. The grep behind it matched only rule blocks containing
`:focus-visible`; the colour lives on the block that does not.
