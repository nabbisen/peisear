# Roadmap

This document lays out where peisear is going, in three time
horizons. The Cargo workspace layout is deliberately designed so that
each roadmap item lands in one well-defined crate — see
[docs/architecture/crate-boundaries.md](docs/architecture/crate-boundaries.md)
for the mapping.

**How work is chosen today**: a handoff under `rfcs/handoffs/`, an
entry closing in the `§10.x` defect-class register, or the
specification sweep that reads every requirement's status and
acceptance each release. **The architect schedules from these and the
owner authorizes the result** — see **What ships next**, below. Not
from a release sequence fixed in advance. The Milestones and Release sequence
sections below were that fixed sequence, agreed 2026-08-01 and current
through `0.27.0` (shipped) — they are retained as history, like the
phase narrative that follows them immediately, and are superseded for
everything after. The Release cycle section's entry/exit criteria are
unaffected by this and remain how a release is cut today. See
**Unscheduled work**, below, for the kind of work this plan never had
a place for.

## Near-term

### v2.1 spec implementation (phases A–E — historical record)

The v2.1 feature specification (`SPEC`) defines a UI/UX overhaul (5-entry
navigation, sub-issue hierarchy, calendar, direct-manipulation surfaces, plus
the review-driven additions in §11.5 / §21.4 / §28.6). It rolls
out across five phases, one per minor release:

> **`SPEC` is provenance, not a published document**, and this paragraph
> linked to it as `docs/spec/peisear-feature-spec-v2.1.md` until 2026-11-03 —
> **a path that has never existed in this repository.**
> `docs/specification/README.md` says what `SPEC` is and that it is neither
> published nor a source of truth; `docs/specification/requirements.md` and
> `external-design.md` are. The link is removed rather than repointed, because
> there is nothing to point it at, and the fact it was asserting is stated once
> in the place that owns it. **Nothing caught this for the life of the file**:
> `mdbook-linkcheck2` checks the book, and `ROADMAP.md` is not in the book —
> see the candidate list under **What ships next**.

- **Phase A — Information architecture** *(0.17.0, shipped
  2026-05-03)*. 5-entry navigation (`/me` → `/today`,
  `/notifications` → `/inbox` with HTTP 308 permanent
  redirects — 308 over 301 preserves POST method on the two
  legacy POST endpoints), consolidated breadcrumb/back-link
  components, list filter+sort persistence (URL-primary,
  server view_state secondary), global search (LIKE % over
  project + open-issue scope, typeahead 8 / results 50),
  optimistic-lock contract for issue and project mutations
  (entities whose `updated_at` column predates 0.17.0) plus
  schema preparation (migration 0014) for the four
  remaining tables.
- **Phase B — Key screens** *(0.18.0, shipped 2026-05-03)*.
  `/today` panel collapsing + "what to read first" callout
  (B-1), project-health explainability (B-2), issue-detail
  edit-mode URL split with 308 legacy redirect (B-3), status
  segment UI on the detail page — display-only ahead of the
  Phase D direct-manipulation rollout (B-4). Personal-data
  API endpoints (`/api/users/{id}/burnout`,
  `/api/users/{id}/capacity`,
  `/api/users/{id}/notifications`) ship with `ApiAppError` /
  `ApiAuthUser` and §11.5 self-access enforcement (admin role
  does NOT bypass — verified by integration test). Closes the
  optimistic-lock rollout: `Sprint::updated_at`,
  `Team::updated_at`, `TeamMembership::updated_at`, and
  `CapacityRow::updated_at` are now plumbed through the
  storage SELECTs and into handler-level lock checks for
  sprint, team, membership, and capacity mutations. With
  Phase B done, every domain-entity mutation honours the
  §21.4 contract.
- **Phase C — Missing surfaces** *(in progress, 0.19.0+)*.
  - **PR1 — Sub-issue hierarchy** *(0.19.0, shipped 2026-
    05-04)*. parent_id approach per §8.3 / §8.4: nullable
    `parent_issue_id` column on `issues`, partial indices for
    top-level / parent-children query shapes, two triggers
    enforcing 1-level-only + same-project + no-self-reference
    + no-demotion-with-children. New routes
    `/projects/{id}/issues/{issue_id}/sub-issues/new` (GET
    form + POST create); detail page renders Sub-issues card
    on top-level issues with "+ Add sub-issue" affordance.
    Sprint follow-parent rule: sub-issues inherit the
    parent's sprint without a separate `sprint_issues` row;
    direct sprint assignment to sub-issues is rejected (400).
    Sprint detail listing filters to top-level only so effort
    isn't double-counted. 7 new integration tests cover the
    hierarchy, sprint-follow, and validation paths.
  - **PR2 — Sprint planning page** *(target: 0.20.0)*.
    `/teams/{slug}/sprints/{id}/plan` with backlog → sprint
    list-based assignment UI. (DnD lands in Phase D.)
    Detailed design: [`rfcs/001-sprint-planning-page.md`](./rfcs/done/001-sprint-planning-page.md).
  - **PR3 — Calendar surfaces** *(target: 0.21.0)*.
    `/today/calendar` (personal axis) and
    `/projects/{id}/calendar` (project axis). No team axis
    per §10.2. Read-only display in this PR; DnD is Phase D.
    Detailed design: [`rfcs/002-calendar-surfaces.md`](./rfcs/done/002-calendar-surfaces.md).
  - **PR4 — Inbox refinements** *(target: 0.22.0)*.
    Notification preferences UI, mark-all-read, snooze.
    Detailed design: [`rfcs/003-inbox-refinements.md`](./rfcs/done/003-inbox-refinements.md).
- **Phase D — Direct manipulation** *(target: 0.23.0)*. The
  five direct-manipulation surfaces (status click toggle,
  kanban DnD, calendar DnD, sprint-plan DnD, list reorder)
  rolled out in five sub-steps D-1 through D-5.
  Detailed design: [`rfcs/004-direct-manipulation.md`](./rfcs/done/004-direct-manipulation.md).
- **Phase E — Quality consolidation** *(now 0.27.0)*.
  ABDD QA + Security QA. The §11.5 authorization assertions
  and §21.4 optimistic-lock assertions reach full coverage on
  all relevant endpoints. WCAG AA contrast, mobile completion
  for the four key flows, language consistency.
  Detailed design: [`rfcs/005-quality-consolidation.md`](./rfcs/done/005-quality-consolidation.md).

*Phase target versions above are historical. The milestone and release
tables below were the plan from 2026-08-01 through `0.27.0` and are
retained as history too — see the note at the top of this document
for how work is chosen now.*

---

## Milestones (historical — superseded at `0.27.0`)

Releases are the unit of delivery; milestones are the unit of goal.

| ID | Milestone | Met when | Releases |
|---|---|---|---|
| **M1** | Trustworthy foundation | Nothing the documents claim is untrue, and a mechanism keeps it that way | 0.20.0, 0.21.0 |
| **M2** | Planned surfaces complete | The three designed-but-unbuilt surfaces ship | 0.22.0–0.24.0 |
| **M3** | Definition of Done reachable | SPEC §41 conditions 3 and 5 become achievable rather than blocked | 0.25.0 |
| **M4** | Direct manipulation | The five surfaces gain pointer affordances over working no-JS paths | 0.26.0 |
| **M5** | Audit consolidation | Accessibility and security verified across everything shipped | 0.27.0 |

M1 comes first because every later milestone adds surfaces that
M1's mechanisms then police — the vocabulary guard in particular.
Building M2 first would mean auditing it twice.

## Release sequence (historical — superseded at `0.27.0`)

| Version | Content | RFC | Milestone |
|---|---|---|---|
| **0.20.0** | Compliance pass — four P0/P1 corrections | [007](./rfcs/done/007-compliance-pass.md) | M1 |
| **0.21.0** | i18n architecture + vocabulary guard | [006](./rfcs/done/006-i18n-architecture.md) | M1 |
| **0.22.0** | Sprint planning page | [001](./rfcs/done/001-sprint-planning-page.md) | M2 |
| **0.23.0** | Calendar surfaces | [002](./rfcs/done/002-calendar-surfaces.md) | M2 |
| **0.24.0** | Inbox refinements | [003](./rfcs/done/003-inbox-refinements.md) | M2 |
| **0.25.0** | Explainability — indicator basis, chart alternatives | 008 *(to write)* | M3 |
| **0.26.0** | Direct manipulation | [004](./rfcs/done/004-direct-manipulation.md) | M4 |
| **0.27.0** | Quality consolidation | [005](./rfcs/done/005-quality-consolidation.md) | M5 |

Development continues in the 0.x series; no 1.0 transition is
scheduled. That is an owner decision and is not inferable from RFC
completion or architecture maturity.

**Sprint planning is fixed at 0.22.0.** It has slipped twice — behind
the compliance pass, then behind i18n. Each displacement was right on
its own; the pattern is not. Any further displacement is an explicit
decision, not a side effect.

## What ships next

**The architect maintains this table; the owner authorizes it.**
`0.64.0` was authorized 2026-11-17, on the proposal in its own row, the
same day it was proposed — **the row, not the cut** — and **cut
2026-11-18** on the owner's approval at exit criterion 7, the next day.
**Its row is removed here per exit criterion 8**: a shipped release is
history, and its record is `changelog/0.60-0.69.md`'s own `[0.64.0]` section and
Appendix C's baseline row, not this table. **What it decided is worth
carrying even though its row is not**: the release read sixty of
sixty-one smallest-text sites across three screens and then **declined
to write the rule it was scoped to consider**, closing `§10.60` on a
recorded decision that no requirement should govern text size — because
the size answer converged, because seven of its costs needed a reading
no class-token scan can do, and because 68 sites on seven unread screens
would otherwise have been governed by a rule written from three.
**`rule after design` survived its own first test by producing no
rule.** It answers the
**typography** half of the owner's own 2026-11-04 question, on the
condition the architect attached to it that day and which unit three met;
its measurements were re-derived at source rather than taken from that
note, and **the note's own figure was wrong by a third** — *"ninety
sites"* against a census of 120. **Every population figure in the row as first
written has since been corrected**, and the method was the fault rather
than the arithmetic. Two went on the day it was authorized, by
re-deriving rather than re-reading: the sites are across **thirteen**
component files, not fourteen, and the excluded remainder is an exact
figure, not an approximate one. **The rest went the same day, after
`TYPE-001` closed**: every census had been taken with a plain `grep -c`,
which counts a comment that *mentions* a class alongside a site that
*renders* it — so 126 became **120**, `/today`'s 23 became **21**, the
project screens' 35 became **34** (and **36** after that round raised
two more), 68 became **65**, and `text-sm`'s 157 became **151**. **A row
that names a population owes the command that measures it**, and the
first version of this one did not; the series' own `README.md` now
carries the command. **This row promises a read and
deliberately does not promise a floor**: whether a type requirement is
written at all is decided after its third round, which is written into
the row and into the series' own `README.md` so that a round cannot
quietly adopt one. `0.63.0` was authorized 2026-11-12, on the proposal in its own row, the
same day `0.62.0` was cut — **the row, not the cut** — and **cut
2026-11-15** on the owner's approval at exit criterion 7, three days
later, which is the gap those two decisions are meant to have. **Its
row is removed here per exit criterion 8**: a shipped release is
history, and its record is `changelog/0.60-0.69.md`'s own `[0.63.0]` section and
Appendix C's baseline row, not this table. **Its own scope was
re-scoped once, after authorization and before any of it shipped** —
`MARK-001` closed by finding the architect's census wrong (ten
markerless disclosures, not six) and the row was rewritten around the
lesson that produced, *make the property true by construction and keep
the check as a backstop*, rather than around four more repairs.
`0.62.0` was authorized 2026-11-10, on the proposal recorded below the
table — the row, not the cut — and **re-authorized 2026-11-11** when its
own reading produced two decisions outside the scope first authorized.
**A row that changes after authorization is re-authorized, not quietly
edited**, which is the rule this table already carried; that was its
first use. **`0.62.0` was cut 2026-11-12** on the owner's approval at
exit criterion 7, and **its row is removed here per exit criterion 8**:
a shipped release is history, and its record is `changelog/0.60-0.69.md`'s own
`[0.62.0]` section and Appendix C's baseline row, not this table.
Authorized by the owner 2026-10-14, as it stood then; `0.58.1`
authorized 2026-10-28, on the four-part proposal recorded in its own
row. `0.59.0` authorized 2026-10-29, on the proposal recorded in its
own row; `0.60.0` authorized 2026-10-31, on the **revised** proposal in
its own row, the first version having been withheld and the
architect's own rule reversed before it was accepted, and **cut
2026-11-03** — **including the architect's recommended direction for
PostgreSQL, which is to make it real rather than end it.**
**`0.61.0` had no row between 2026-11-03 and 2026-11-07**: the architect
withdrew that day's proposal after finding its headline content — a
published promise the published documents do not make — did not exist,
and the recommendation that replaced it, **no number until there is
something an installed user would notice**, was **accepted by the owner
the same day**. **`0.61.0` was authorized 2026-11-07 and
cut 2026-11-10**, on the fourth proposal, two of whose own directions
the architect reversed between proposing and authorizing — see the note
below the table. **Its row is removed here, per exit criterion 8**: a
shipped release is history, and its record is `changelog/0.60-0.69.md`'s own
`[0.61.0]` section and Appendix C's baseline row, not this table.
What satisfies the 2026-11-03 rule is a defect in the shipped product's
own navigation, measured in a browser rather than argued (`§10.52`).
**The authorization is of the row. The cut is a separate decision, at
Release cycle exit criterion 7, and nothing below has been approved for
release.**
**A row marked *Proposed* carries no authorization** — it is the
architect's recommendation, in the one place release numbers live,
waiting for a yes or a no. It is
reconciled before every release is cut (Release cycle, exit criterion
8), which is what stops it becoming the fixed sequence retired above —
and a row that changes after authorization is re-authorized, not
quietly edited.

**Authorizing a row is not approving a cut, and this is the one place that
says so.** They are two decisions, days or weeks apart, and until 2026-11-03
each was named once in a different document with nothing relating them: the
owner **authorizes a row** here — this scope, under this number, is the work
to do — and the owner **approves the cut** separately, against a release
recommendation, at **Release cycle, exit criterion 7**. The second is not
implied by the first; a candidate can be built, reviewed and still not cut.
**Written down because the architect conflated them in this file**: a reply
authorizing the `0.61.0` *row* was recorded as an authorization of the
*release*, held as a credit *"returned unspent"* and *"available"*, which is
not a thing either decision produces — corrected above on the owner's
clarification the same day. `DEC-056`'s four legs run only after criterion 7,
never on a row's authorization.

**Release numbers live here and nowhere else.** An RFC states its
phases and their order; which release a phase lands in is this table's
to say. Two documents carrying the same number is how the retired
sequence above went twenty minor versions stale.

| Release | Theme | Governing RFC | State |
|---|---|---|---|
| `0.89.0` | **The P0 nobody has pressed Tab on.** `NFR-A11Y-001` — *every primary flow MUST be completable with the keyboard alone* — is **P0**, *“product-defining; violating it makes the product something else”*, and is **the register's highest-priority entry whose governing status is neither `Implemented` nor `Met`**. Its status is **`Audited (QA-011, post-0.27.0) — no structural failure found`**, which `spec_scan` maps to **Divergent**, and the entry's own method note says so plainly: *“No browser was available, so every row was assessed from real server-rendered markup, **not driven with a keyboard**”*, establishing **necessary conditions** and saying so. Its stated open residue is *“that the focus ring is actually visible against each background at each control's size”*. **The condition that forced that method no longer holds.** `browser-checks/` now holds **eight** gates over a CDP harness (`cdp.mjs`), CI runs them in one job, and `drag-outcome-gate.mjs` already dispatches **real key events** through `Input.dispatchKeyEvent`, in its own `realTabPress`, asserting on two surfaces that *“Tab from the acted-on row lands on the undo button”*. Its own reason for doing so is the whole point of this row: that Tab order is *“measured rather than inferred”* — **the one distinction `QA-011` could not make** — and it was built for the board's keyboard equivalent (`FR-DM-002`). **The precedent is this requirement's own neighbour**: `NFR-A11Y-005` went *Not verified* → three static mechanisms → **widened at `0.70.0` with a rendered browser check, once the static ones could not see the rest**. `NFR-A11Y-001` is one step behind on that same road, and **this release is that step and nothing past it**. **The ceiling**: the four flows the requirement itself names — list → detail → back, edit and cancel, marking a notification read — driven with the keyboard alone, plus the focus-ring residue. **No new dependency, no new gate framework, no widening of the requirement, and no screen-reader claim**: this entry is about the keyboard, and asserting anything about assistive-technology announcement would be a different requirement wearing this one's number. **Two questions the governing RFC must answer and this row does not**: **(1)** what *“the focus ring is visible”* is asserted **as** — a measured ratio against each control's own background, in `contrast_scan`'s existing vocabulary, or something weaker — because an unmeasurable assertion is exactly how `QA-011` acquired this residue; **(2)** whether a green gate may move this entry's status at all, since `/settings` and sign-out are **adjacent to, not inside**, the four flows, so the entry's own scope has to be read before its status is touched. **What it does not touch**: `NFR-A11Y-005` is `Measured and repaired` and already has its rendered gate; this row adds no contrast mechanism. | **[`RFC 051` — Measured rather than inferred](rfcs/accepted/051-measured-rather-than-inferred.md)**, **accepted 2027-01-01** by the owner, *“Yes. Accepted.”*, proposed the same day this row was authorized. `051` was the next free number: `050` was the highest in use and `023` is unavailable, having been used once and withdrawn. **It is in `proposed/`, so entry criterion 1 is still not satisfied and no series may open until the owner accepts it.** **Amended once before that acceptance took effect**, on his philosophy check, which struck `D1` outright, and **accepted again on the amended text the same day**. **Entry criterion 1 is satisfied.** It decides four things and adds no requirement: the flow population is the **three** `NFR-A11Y-001`'s own sentence names — **the *“four”* in its status note is `NFR-A11Y-006`'s count for a different and non-identical set, borrowed since `QA-011` and wrong in **two** places ever since, triaged against six other occurrences of the phrase in the two specifications that are correct as written**, and `D1`'s first draft invented a fourth flow to reconcile them — *“visible”* as ≥ 3:1 (WCAG 1.4.11, the threshold `EDG-001` already chose here), what the ring is measured against, and what status a green gate may reach. **Its `D5` was struck the same day by [`RFC 052` — The ring the keyboard reveals](rfcs/accepted/052-the-ring-the-keyboard-reveals.md), accepted 2027-01-01, *“Yes. Accepted.”*** — `RFC 051` prescribed a new gate file, and `contrast-gate.mjs` (`SWP-001`, series `068`) **already measures a focused outline at 3:1 against the ancestor chain excluding the element**. What is missing is the **population** — its selector is form controls only, **no buttons and no links** — and the **delivery of focus**: **no gate in this product names `:focus-visible`**, under which an ordinary button's ring solely exists, so widening the selector alone could read buttons with no ring and skip them silently. `RFC 052` decides the work extends that gate, that focus is delivered by a real key event with the check **proved able to fail first**, and that an unpaintable ring is **reported, never skipped** — with the status **not** moving on the strength of the buttons if their ring cannot be measured from the cascade at all. **`RFC 051` remains the governing RFC; entry criterion 1 is satisfied by it.** | **Authorized** 2027-01-01 by the owner, *“Yes. Authorized.”*, proposed the same day — **the row, not the cut**. Approval of the release itself is **exit criterion 7**, a separate decision not yet asked for, and nothing here authorizes a tag, a publish or a `gh release create`. **An earlier subject for this release — a request rate limiter at the credential boundary — was authorized 2027-01-01 and withdrawn by the architect the same day on the owner's philosophy check, and that authorization does not carry to this row.** It was withdrawn on three counts, each recorded rather than quietly dropped: its mechanism could not be built without breaking the anti-enumeration posture `auth.rs`'s phantom verification and `RFC 025 §4.2`'s *“byte-identical… same timing class”* both already require; the mail-amplification harm it cited is answered inside the same RFC by `§4.2`'s *“one outstanding reset per account, which bounds abuse by construction”*; and it called `FR-AUTH-007` the register's highest-priority unmet requirement, which **this row's own subject disproves**. Authorizing this row is the owner's and is separate from approving the cut at exit criterion 7. |

**This table held no proposed row at the moment of the `0.78.0` tag on
2026-12-10** — the **fourth** consecutive cut in that state — **and it holds one
again from later the same day**, when the owner asked for `0.79.0` to be scoped
against his own philosophy. That row is the communication surface, which had been
recorded under Medium-term and deliberately *not* proposed through those four
cuts, because he directed on 2026-12-05 that it be considered carefully rather
than hastily. **The run of four is therefore the direction being followed, and
ending it is not a reversal**: the restraint was about not rushing a design, and
what ends it is a request to scope one. The row states a **ceiling** rather than a
feature list for that reason, and its governing `RFC 034` is still unwritten — so
*whether* is settled and *what* is not, which is the order the owner's own
instruction puts them in.

**It holds none again from `0.82.0`'s cut on 2026-12-21**, which is the
fifth cut in that state and the first since the run of four ended. **Nothing
below has been proposed for a release**, and the *Cut records* section now
carries twelve releases.

**And none again from `0.83.0`'s cut on 2026-12-22**, the sixth cut in that
state and the second running. **Nothing below has been proposed for a
release**, and *Cut records* now carries thirteen.

**At the moment of the `0.85.0` tag this table held no proposed row**, and the
running count above stops at `0.83.0` because **no paragraph was added here at
`0.84.0`'s cut** — criterion 8 moved that row and did not extend this record.
Measured at this cut rather than carried: *Cut records* holds **21 record
paragraphs for 20 releases**. The two reasons for the difference are both
reported and neither is repaired here, because editing a historical record is
the owner's call and neither is this release's subject: **`0.70.0` has two
records** — a one-line entry added when the eleven moved at `0.82.0`, sitting
above the full record that moved at `0.71.0` — and **`0.65.0`'s record is still
in *What ships next* rather than in *Cut records***, which is the one place
exit criterion 8 has visibly not been applied.

**`0.78.0` took two days and seven units across two series against a row
authorized for five**, and the shape of the overrun is the opposite of the
release below it: nothing in it was a defect the release discovered in the
product. **Two of the seven units were opened by a review of another unit**,
and the second series existed because the first's own exclusion list named the
subject, so appending to it would have made that list false. Recorded as a
fact, not a virtue — but the distinction is worth keeping, because `0.77.0`'s
six extra units came from a backend nobody had exercised and `0.78.0`'s two
came from reading its own work.

**`0.77.0` took four days and ten units against a row authorized
for four**, which is the opposite of the release below it and is recorded the
same way: as a fact, not a virtue. What made it long was that deriving the test
population turned a backend nobody had exercised into eleven production defects
that had already shipped, and the last unit existed because the release
falsified a requirement of its own halfway through.

**The state at the `0.76.0` tag on 2026-12-05 was the same** — the same state
it was in at the `0.75.0` tag earlier the same day. `0.76.0` was
proposed, authorized, governed, built and cut inside one day, which is fast
and is recorded as a fact rather than a virtue: the whole of its scope was
work already decided (two of the three rules the owner settled on 2026-11-26,
and an issue the dev team had already diagnosed), so nothing in it needed a
new decision beyond authorizing the row and accepting `RFC 029`.

**One carried item is fixed and two are not.** `pin-project-lite 0.2.17`,
yanked and in the lock since `0.73.0`, is replaced by `0.2.19` in `0.76.0`'s
own commit — recorded by three cuts and fixed by the fourth. **Bounded claim**:
that was the one yanked crate on the record, and the lock's other 455 packages
were **not** swept, so this is not a statement that nothing else in it is
yanked. Still unfixed and still the first places to look: `peisear-notify`'s
`postgres` and `mariadb` features exercised by nothing in CI (three of its
tests fail under `postgres` today and no run notices), and the integration
harness leaking scratch databases through a fire-and-forget cleanup (**measured 2026-12-06**: one `peisear-storage --lib` run against a real `mariadb:11` left **6** `peisear_it_*` databases behind, so this is now a number rather than a suspicion). Appendix
A's `Divergent` column still names four entries of which none is divergent.

**A third row left it on 2026-12-07 by being scheduled rather than done**:
`NFR-CMP-004`'s fired trigger, which the owner re-authorized into `0.77.0`
as the re-scoped `MDB-009`. Its record is that row and series `075`'s own
README. The table is for what is pending and unscheduled, so a row that has
become authorized work would make it lie in the same direction the two below
would have.

**Two rows left *Unscheduled work* below by being done rather than
rescheduled** — `ISSUE-007` (`DOCS-009`) and all three of the 2026-11-26
rules, (a) by `DOCS-011` and (b) and (c) by `DOCS-010`. Their record is the
`0.76.0` CHANGELOG section and series `074`'s own README; the table is for
what is pending, so keeping them there would have made it lie in the other
direction. **The flash-role check is the one guard round of the original three
that remains**, and it is still unscheduled.

It held no proposed row from the `0.74.0` cut on 2026-12-03 until
`0.75.0` was proposed the same day, and none from the `0.73.0` cut on
2026-12-02 until `0.74.0` was proposed the next day; in each case the gap is a
state rather than an omission — the scope is the architect's to bring and the owner's to authorize,
and nothing is written here until it is brought. *Unscheduled work* below is
where the candidates live; a release is scoped from that list, the `§10.x`
register and the specification sweep, not from a sequence fixed in advance.
**Four of the candidates carried on that list died on re-measurement during
this scoping** — recorded in the rows themselves, because a candidate that
decays silently is how this table went twenty minor versions stale once
before.


**`0.72.0`'s first scoping is withdrawn, 2026-11-27, and this paragraph is the
record of why rather than a quiet edit.** The owner asked for the scope to be
reviewed against his own philosophy. **Reviewing it found three flaws, all of
them the architect's, and the honest outcome was again reversing his own
recommendation** — the third time that prompt has produced that result.

**The first scoping was seven units of guard work** — entry criterion 1's own
scan, `changelog_scan` rules 4 and 6 with an 18-link repair, the flash-role
check, a missing population floor in a test, a cookie-capture correction, and
an apt-scoping fix in CI. Every figure in it was measured and three carried
figures were corrected by it; **that work is real and is kept, below, in
*Unscheduled work*.** What was wrong was proposing it as a release.

**Flaw one: not one of those seven units changes anything a user can see,
while two things fail the philosophy's second sentence today.** The published
documentation site describes a product two releases old, and a user whose
password may have been seen has no action available at all. A release that
ships only guards, while those stand, has the ordering backwards.

**Flaw two: the row's own justification was a cost argument wearing a design
argument's clothes.** It read *"nothing in this row needs a new requirement or
a new owner decision beyond authorizing the row itself, which is why it is
proposed as one release"*. That is a sentence about what is **easy to
approve**, and the philosophy is explicit that design and user confusion are
judged **before** cost. This is the same mistake that produced the philosophy
note in the first place, made again.

**Flaw three: "less is more" fails outright.** `0.70.0` was one mechanism;
`0.71.0` was one property. The withdrawn row was a governance scan, two
changelog rules, a document sentence, a link repair, a browser check, a test
assertion, a test refactor and a workflow fix, with a title stretched over
them doing the work that coherence should do. **And it had a concrete cost**:
rule 6's new clause carries a named residual — between a tag and the next
version bump it would permit a premature rollover of the live series — which
deserves its own attention and would not have received it as item (c) of
seven.

**So the guards are not a release theme. They are three small rounds that ride
along with releases whose themes are user-facing**, split by what they
actually are rather than by when they were decided: `changelog_scan` and
`DEC-055` finished (rules 4 and 6, the 18-link repair, the one new sentence);
entry criterion 1's own scan; and the flash-role check. **Two of the seven are
not rounds at all** — a one-line population floor and a two-site cookie
capture, both in `smoke.rs`, which belong in the first round that touches that
file; and the apt-scoping fix is one line in a workflow.

**GitHub Pages stays out of every row, and the case for its urgency collapsed
when the owner asked what it was for.** The first scoping argued it must not
wait for a release and then filed it where things wait — a contradiction
inside one proposal. **Asked for the goal, the honest answer was that the harm
did not survive measurement**: `docs/getting-started/` is byte-identical
between the published site and `HEAD`, so no reader is misled; `NFR-REL-011`,
which that row cited, is about CI exercising install paths and not about a
published site at all; and `README.md` points readers at `docs/README.md` on
`main` rather than at the site. **The real trigger — a stuck deployment
blocking the link check for three days — was fixed on 2026-11-21**, and what
was carried into two release candidates afterwards was the residue of a solved
problem, restated with borrowed urgency. The row now says that, keeps the four
eliminated causes because those are durable, and claims nothing more.

**`0.65.0` was cut 2026-11-21**, on the owner's approval at exit criterion 7
against `REL-0.65.0`; **its row is removed from the table above per exit
criterion 8**, and the paragraphs below are kept as the record of how it was
scoped. **What shipped matched what was authorized**, with one thing the row
did not anticipate: the cut's own `DEC-028` sweep found three defects in the
two specifications' own headers and change history, all the architect's, and
repaired them in the release (`§10.36` instance 8).

**`0.65.0`'s scope, measured rather than asserted.** Proposed 2026-11-18,
the same day `0.64.0` was cut, on the owner's own instruction to scope it.
**The trigger was that instruction, not a defect** — stated plainly rather
than dressed up as one. Every **P1** requirement remains Met or Implemented
except `NFR-REL-004` (§9.4's evidence limitation), and the architect's own
search for a user-facing defect in what `0.64.0` shipped found none. What
qualifies this row under the 2026-11-03 rule is its **content**: a reader
sees larger labels and hints on five screens, and the product stops
carrying two sizes for one job.

**The census, with the command that measures it** — a row that names a
population owes the command, which `0.64.0` learned by publishing five
inflated figures taken with a plain `grep -c`:

```bash
grep -rn 'text-xs' crates/ --include='*.rs' | grep -vE ':[[:space:]]*//' | wc -l
```

**68 render sites remain**, across ten component files. **In scope: 47** —
`sprints.rs` 20, `teams.rs` 10, `sprint_plan.rs` 5, `settings.rs` 8,
`auth.rs` 4. **Out of scope: 21** — `calendar.rs` 11,
`notification_preferences.rs` 4, `notifications.rs` 3, `search.rs` 2,
`layout.rs` 1.

**The finding that makes this a row rather than a chore.** The product has
two sizes for the same job, and **the line between them is not a design
decision — it is which screens have been read.** Measured product-wide,
render sites only: `label-text text-sm` **54** against `label-text
text-xs` **8**; `label-text-alt text-sm` **5** against `label-text-alt
text-xs` **7**. All five larger hints are in `issues.rs` and
`projects.rs` — the screens `TYPE-003` read. All seven smaller ones are on
screens nobody has read (`teams.rs` 3, `sprints.rs` 2, `settings.rs` 1,
`auth.rs` 1), and so are all eight small form labels (`settings.rs` 5,
`sprint_plan.rs` 3). **`0.64.0` did not leave a rule; it left a
majority** — and carrying that boundary another release makes the
inconsistency **authored rather than inherited**.

**And for the hints, `0.64.0` did not inherit the split — it created
it.** Measured against the `0.63.0` tag rather than remembered
(`git grep -c` at the tag, so those figures count comment lines too and
are an upper bound): `label-text-alt text-xs` **12 → 7** and
`label-text-alt text-sm` **0 → 5**. **Before `0.64.0` the hint class was
uniform**; the five sites that round read moved up, the seven it did not
read stayed, and the product has had two sizes for one hint ever since.
The form labels are the gentler case — the majority already stood at
**51 to 11** before that release, and raising the three in its path left
**54 to 8** with every remaining small one on a screen nobody has read.
**This row's content is `0.64.0`'s own unfinished edge**, which is the
most honest thing that can be said for it and the reason it is proposed
rather than left as a candidate.

**No new type rule, and the one condition that would reopen the question.**
`§10.60` closed on a recorded decision that no requirement should govern
text size, because the size answer converged. This row applies the
existing majority and writes nothing new. **If a round finds the right
answer differs site by site on these screens**, that is evidence the other
way: the round says so in its own report rather than adopting a floor
quietly, and `§10.60` is reopened by a recorded decision or not at all.

**Eight sites whose contrast nothing has ever checked.** In scope,
`text-xs` meets a bare `opacity-*` at eight sites — `sprints.rs:531`,
`sprints.rs:1163`, `teams.rs:169`, `teams.rs:184`, `teams.rs:538`,
`settings.rs:81`, `settings.rs:205`, `auth.rs:92`. `NFR-A11Y-005`'s own
entry states the limit in terms: `contrast_scan` **does not cover bare
`opacity` at all**. `0.64.0` measured four such sites and all four passed;
these are eight, at the smallest size in the product, and the rounds
measure them rather than reason about them.

**Two traps in this row's own path — and a correction to this table's own
candidate list.** `sprints.rs:436` and `sprints.rs:983` each state `py-4 =
32px + text-xs's own 16px line-height = 48px` in a comment nothing reads,
and raising those screens invalidates both. **The 44 px floor itself is not
at risk, and the candidate list said otherwise:** `grow_summary()` composes
`TOUCH_TARGET` (`min-h-11 min-w-11` = `2.75rem` = 44 px) and
`alignment_scan` enforces that every real `<summary>` reaches that one
helper — with one bare `<summary>` excluded by its exact literal tag
(`issues.rs:650`, outside this row). So these are **explanatory comments
that go stale, not a requirement held together by arithmetic**, and the
candidate entry framing them as `061`'s principle left unfinished was
wrong about which mechanism holds the property. It also listed **five**
locations as four, and three of the five (`me.rs:347`, `me.rs:409`,
`issues.rs:385`) were re-derived to `text-sm` at `0.64.0` and are correct
today. **Two remain, both in `sprints.rs`, both in this row's path.**

The second trap is real and has already fired once.
`browser-checks/overflow-gate.mjs:538` validates that the board fixture
rendered a workload chip by quoting the literal `text-sm font-medium` —
a literal `0.64.0` broke on a round that never touched the gate, and a
class that now matches **seven** sites in `issues.rs` rather than one, so
it is both coupled and less specific than when it was written.
**Recommended direction: delete the coupling rather than check it** — give
the chip (`issues.rs:717`) a named hook and have the gate match that.
`css_scan` already tracks named JavaScript hooks, so the hook is checkable,
no size round can break it, and **no new scan is added**. That answers the
candidate list's three undecided shapes by choosing none of them: the
arithmetic is explanatory and needs correcting rather than deriving, and
the one real coupling is removed rather than guarded.

**The rounds, and how the 47 partition.** Four rounds, one handoff series,
opened on authorization and not before:

| round | what it reads | sites |
|---|---|---|
| `LBL-001` | both label conventions, product-wide, decided once — the four `settings.rs` points-table column headings measured **first**, a table being the one place a step up can widen rather than grow | 15 |
| `SIZE-001` | `sprints.rs`'s remaining body and meta text, and its two stale comment sums | 18 |
| `SIZE-002` | `teams.rs`'s remaining 7 and `sprint_plan.rs`'s remaining 2, and the gate coupling above | 9 |
| `SIZE-003` | `settings.rs`'s remaining 2 and `auth.rs`'s remaining 3 — including the sign-in page's own flash message, the front door at 12 px | 5 |

15 + 18 + 9 + 5 = **47**, which is the in-scope census above. Method
unchanged from `062`: every cost **measured at 390 px and 1280 px** rather
than assumed, **removal is on the table in every round**, and a site may be
left where raising it would not fix what is actually wrong with it —
`0.64.0` raised sixty of sixty-one, and **this row does not promise a
uniform raise either**.

**Deliberately not in this row, each with its reason.** The **21 remaining
sites** (`calendar.rs`, both notification surfaces, `search.rs`,
`layout.rs`): non-form text whose costs are calendar density and
navigation chrome rather than convention, decided after this row shows what
the read costs — `062`'s own stopping discipline. **`/today`'s content**,
whether the first screen carries the day's planned work above its metrics:
the owner's open question, and **not a defect** — `NFR-A11Y-012` has been
Met for all five destinations since `0.62.0`, when `NAME-001` moved the
navigation word to **Me** rather than renaming the page. It is new scope
that reopens a **P0** (`FR-PER-001`) against a **P1** (`FR-PER-007`), so it
deserves its own row after the owner's decision, not a place inside someone
else's theme. **`§10.32`'s unrendered fixture branches**: that entry's own
stopping rule says an unrendered branch is recorded in
`browser-checks/README.md` and **not chased** unless a defect turns up
behind it, so scheduling it would run the campaign the entry resists.
**`§10.57`'s remaining two surfaces**: the remedy shipped — all four undo
surfaces carry the restore ladder (`dm.js`, `board.js`, `calendar.js`,
`plan.js`, each guarded by `hadFocus`) — and what is open is gate coverage
on two of the four, which is internal and carries no number.
**`proc-macro-error2`**: see **Unscheduled work**, whose remedy sentence is
corrected there today.

### Cut records

**Every release whose row has been removed from the table above, newest
first.** `0.70.0`'s record moved here at the `0.71.0` cut; the eleven above
it moved here at `0.82.0`, the **second half of the owner's housekeeping
subject of 2026-12-16** — the first half was `RFC 041 §5`'s compression
pass. **Nothing is abridged**: each reads as it did in its cell, with the
Governing RFC and State columns labelled rather than lost.

**The table above now holds only open and proposed rows**, which is what a
reader opens a plan for. **The sentence that stood here until `0.81.0`'s cut
claimed this was done "per the practice that keeps exactly one cut row in
*What ships next*" — a practice stated once, at the `0.71.0` cut, and
followed never again while the table grew to eleven.** It was corrected at
that cut rather than deleted, because it was the only thing explaining why
one record sat down here. **It is now true in a different form, and the form
is the owner's**: the history is here, the plan is above, and exit criterion
8 moves a shipped row to this section rather than merely deleting it.

**`0.88.0` was cut 2026-12-31** on the owner's approval at exit criterion 7
against `REL-0.88.0-release-candidate`, *“Approved.”*, and **its row is removed
from the table above per exit criterion 8**. **No re-date was needed** — the
changelog heading already read the day of the tag, the third cut running where
that rule had nothing to do. All four `DEC-056` legs: **signed tag** (`Good
signature`, key `25757DA6…`, tagging `0aa7d97` = `HEAD`), **pushed and confirmed
at the remote** — remote tag object `cc4c957` identical to the local one and
dereferencing to `0aa7d97`, with **GitHub's own verification reading `verified:
true, reason: valid`** rather than only the local `gpg` —
`cargo publish --workspace --locked` exit 0 with **all seven crates verified one
at a time against crates.io and none yanked**, and the Release published
`draft=false prerelease=false` at 14:18:17Z with the bare version as its title
and this release's changelog section as its body, **byte-identical at 5,526
bytes with nothing to normalise**, where `0.87.0`'s differed by GitHub's appended
trailing newline. On the tagged commit: **CI 56/56** and **Docs 2/2**, re-derived
from the jobs API with every job's own `head_sha` checked against `0aa7d97`
rather than taken from the watcher that first reported them. On the release
event: **Release 5/5 with five assets `uploaded`**, **Image 1/1**, and
`Release surfaces`'s title job `success` (``Release '0.88.0': title matches its
tag.``). **No leg needed repair and no job needed a re-run.**

**The guard was read between legs 2 and 3, where `0.87.0`'s own record says it
belongs.** That record discloses that at the previous cut it ran after leg 4, as
a report where the two cuts before it had made it a gate, and that the ordering
was *“the architect's to keep rather than to rediscover”*. It was kept.
`Release surfaces` ran on the tag push as run `52979805708`: tag-message job
`success`, title job correctly `skipped` on a push event — and it was read
**before `cargo publish` started**, which is the last moment a wrong tag message
can still be fixed, because a tag moves only before its crates publish.

**Theme — the one kind that earns its own behaviour.** `RFC 034 §2.4` sets the
test that anything following `0.79.0`'s plain comment must pass — *“a kind must
change behaviour… a kind that changes nothing is a label”* — and `question` is
the only kind that passes it, because it brings a closing condition: asked, then
answered or withdrawn. **This release is that increment and nothing past it**,
over `question_state` with `asked` rather than `open`, because `issues.status`
already owns that word and the two must not be confusable. **It is the first
release in five with something a user can see.**

**Three documentation corrections rode with it that were not in the row when it
was authorized**, and all three came out of the documentation audit the owner
asked for rather than out of a unit. `SCR-05` recorded three controls as
**`Planned (RFC 003)` when all three had shipped** — *Mark all read*, the
silence-resume banner and the email opt-in prompt, the latter two at `0.24.0`.
**The claim stood for 48 releases, `0.41.0` through `0.87.0` inclusive with
`0.58.1` among them**: `REQ-001` repaired the requirements half at `0.40.0`, so
that is when a screen's own table began to contradict the register it cites.
**The span since the controls themselves shipped is a longer figure** and is not
what the 48 counts. `SCR-04`'s layout box
was torn by one column on two lines. And **`§0.3` now records two facts about
this document's own derivation**, the load-bearing one being that **the fidelity
of the `0.19.1` consolidation to its unopenable ancestors is not auditable from
this repository** — written as prose rather than a list, deliberately, so that no
reader can take it for a roadmap. **No decision is recorded on any of the areas
it names.**

**What the release does not fix is named in its own candidate, §7.** `RFC 034
§2.4` still contradicts itself about the withdrawn `kind` column, and the
architect's question on whether to leave it as written or amend it in a later
release **is still open and is the owner's**. The two `spec_scan` rules the
review produced are the next series' and not this one's: cross-document status
agreement is **verified ready**, and label agreement is **measured and explicitly
not ready**. **Criterion 1 was met on its own rationale and its one deviation is
disclosed rather than resolved**: seven units landed as seven delivery commits in
dependency order with no commit mixing two units' work, but **four acceptances
were bundled into `8f94525`**, whose diff is the ROADMAP, one handoff and the
series README and contains no unit work — recorded in the candidate's §3 for the
owner's reading.

**`0.87.0` was cut 2026-12-30** on the owner's approval at exit criterion 7
against `REL-0.87.0-release-candidate`, *“Yes. Approved.”*, and **its row is
removed from the table above per exit criterion 8**. **No re-date was needed** --
the changelog heading already read the day of the tag, the second cut running
where that rule had nothing to do. All four `DEC-056` legs: **signed tag**
(`Good signature`, key `25757DA6…`, tagging `a53be32` = `HEAD`, message in the
same shape as `0.85.0`'s and `0.86.0`'s real tags), **pushed and confirmed at the
remote** — remote tag object `2bdd6c2` identical to the local one and
dereferencing to `a53be32`, with **GitHub's own verification reading `verified:
true, reason: valid`** rather than only the local `gpg` —
`cargo publish --workspace --locked` exit 0 with **all seven crates verified one
at a time against crates.io and none yanked**, and the Release published `draft=false
prerelease=false` at 01:14:21Z with the bare version as its title and this
release's changelog section as its body, **identical once GitHub's appended
trailing newline is normalised** (4,060 against 4,061 bytes). On the tagged
commit: **CI 56/56**, re-derived from the jobs API rather than taken from the
watcher that reported it and with the jobs' own `head_sha` checked against
`a53be32`, and **Docs 2/2**. On the release event: **Release 5/5 with five assets
`uploaded`**, `Release surfaces` title job `success` (``Release '0.87.0': title
matches its tag.``) and **Image 1/1**. **No leg needed repair and no job needed a
re-run** — unlike `0.86.0`, whose fifth asset took one.

**The guard was read, and read in the wrong place.** `Release surfaces` ran on
the tag push as run `52652238046`: tag-message job `success`, its own line
``tag '0.87.0': subject and notes link both correct.``, and the title job
correctly `skipped` on a push event. **`0.85.0` and `0.86.0` both read that guard
between legs 2 and 3**, which is the last moment a wrong tag message can still be
fixed, because a tag moves only before its crates publish. **At this cut it was
read after leg 4.** The verdict was good and nothing is damaged, but it ran as a
report where the two cuts before it had made it a gate, and that ordering was the
architect's to keep rather than to rediscover.

**One instrument lied about the publish and was caught before it was written
down.** The crates.io check printed `yanked=?` for all seven crates, `?` being
its own fallback for a missing field — but **jq's `//` treats `false` as empty
exactly as it treats `null`**, so a correct `false` read as absent. Re-read with
`has("yanked")` it is `false` on all seven. Recorded because it is the same shape
as `grep -c`'s exit 1 on a zero count and `tail`'s status standing in for
`cargo`'s: **a falsy value reported as a missing one.**

**Criterion 2 was corroborated independently, by the team that did not write
it.** The dev team re-measured the candidate's §3 claims and returned `56/56
success, 0 failure` on run `52628223325` and `cargo fmt --all — --check` exit 0,
bounding its own scope unprompted (*“No other claim in the candidate was
re-measured here”*) and restating the role boundary without being asked — the
four legs are the architect's on approval, *“never the dev team's, regardless of
outcome”*. **The run they re-verified is `2bdbdec`'s, which is exactly what §3
cites and is not evidence about the tagged commit**; `a53be32`'s own 56/56 above
is. **Their corroboration is carried here rather than amended into the
candidate**, because a new commit on the candidate would have restarted the very
CI run the cut was waiting on.

**At the moment of the `0.87.0` tag this table held no row proposed beyond the
release being cut**, as at `0.86.0`'s and `0.85.0`'s. **Measured at this cut
rather than carried, and with the definition stated**: counting the paragraphs
that *open* a record — a line beginning ``**`<version>` was cut`` — *Cut
records* holds **23 of them for 22 releases** with `0.87.0`'s added, `0.66.0`
through `0.87.0` with `0.70.0` twice. **`0.86.0`'s record gives 23 for 22 as the
count at its own cut, and that is one too many**: `0.85.0`'s recorded 21 for 20
progresses to 22 for 21, which is what the tree measures at `0.86.0`. The
likeliest cause is that it counted **`0.65.0`'s record, which the next clause of
that same sentence says is still in *What ships next***. **It is reported and not
repaired**, for the reason `0.85.0`'s paragraph already gives: editing a
historical record is the owner's call. Both standing differences are unchanged --
**`0.70.0` has two records**, and **`0.65.0`'s record is still in *What ships
next*** rather than here, the one place exit criterion 8 has visibly not been
applied.

**The four cells below read as they did in the table.** The State cell was
written on 2026-12-29, before criterion 7, so its sentence that approval of the
release itself *“has not been asked for and has not given”* was true on the day it
was written; the approval that answers it is recorded at the top of this record.

**Row label** — **`0.87.0`** — *proposed 2026-12-29, **row authorized the same day**, **its governing RFC accepted earlier the same day on corrected text***

**The other direction.** Series `090`, **eleven units** in three rounds, governed by [`RFC 049`](rfcs/accepted/049-the-other-direction.md). **45 documentation corrections across 22 files**, two restructurings, one paragraph in `hardening.md`, and **`docs_scan` rules 11 and 12** — the first in this project to run **tree → document** instead of document → tree. **Every mechanism here reads a claim that is written**, so omission is invisible to all of them by construction rather than by narrowness, and widening any existing rule along its own axis catches none of it: a complete, passing scan suite left these standing, the oldest for **73 of this repository's 80 releases** (`overview.md` denied a team concept after Teams shipped at `0.16.0`). The sharpest is a published operations page telling an operator there is **no liveness endpoint**, recommending `/login` and saying to open an issue, while `GET /health` has shipped since the v0.2 migration, sits in `external-design.md:618`, and is requested by **four workflows across 32 call sites**. **`hardening.md:64-66` is a documentation defect and not a vulnerability** — its three-sentence SQL argument fails on all three sentences, while `NFR-SEC-001`'s narrow property holds and `placeholder_order` guards it; the document had widened its own requirement and argued from the widened version. **Corrections land before either rule** (`DOCS-005`: *“a scan written first would fail on day one and acquire exceptions”*), so rounds 1 and 2 are the substance and round 3 is what stops the class recurring. **`AUD-011` exists because the RFC's own measurement found the series could not have made rule 11 green**: its derived population is 19 pages, **10 failing today**, four of them in no unit at all. **Measured at the cut, 2026-12-30**: **no requirement is new, none is removed and none changes status** — `docs/specification/requirements.md` did not change at all between the `0.86.0` tag and the candidate, an empty diff, so **Appendix A is unaffected and its population guard stays at 182**. What did change is the register's *weight*: rules 10 and 11 read it as their source of truth, so a status word drifting there would silently change what a documentation gate enforces. No migration.

**Governing RFC** — `RFC 049`, which is what the cell held: unlike `0.86.0`'s, this cell carried no link, the link to [`RFC 049` — The other direction](rfcs/accepted/049-the-other-direction.md) sitting in the Theme cell's first sentence instead.

**State at the cut** — **Authorized** 2026-12-29 by the owner, *“Yes. Authorized.”*, **proposed the same day** — the row, not the cut. Approval of the release itself is **exit criterion 7** and a separate decision the owner has not been asked for and has not given. **Nothing in this row authorizes a tag, a publish or a `gh release create`** (`DEC-056`'s four legs). The governing RFC was accepted earlier the same day, on its corrected text: entry criterion 1 is satisfied and `cargo test -p peisear-web --lib` reads **327 passed, 0 failed**.


**`0.86.0` was cut 2026-12-29** on the owner's approval at exit criterion 7
against `REL-0.86.0-candidate`, *"Authorized on the tag and publish when
ready."*, and **its row is removed from the table above per exit criterion 8**.
**No re-date was needed** — the changelog heading already read the day of the
tag, the first cut since `0.85.0` where that rule had nothing to do. All four
`DEC-056` legs: **signed tag** (`Good signature`, key `25757DA6…`, tagging
`2137316` = `HEAD`, message **byte-identical in shape** to `0.85.0`'s real tag
and to `changelog-and-releases.md`'s literal template), pushed and confirmed at
the remote, **the guard read between legs 2 and 3** — `Release surfaces` run
`52425666604`, tag-message job `success` and the title job correctly `skipped`
on a tag event — `cargo publish --workspace` exit 0 with **all seven crates
verified one at a time against crates.io and none yanked**, and the Release
published `draft=false prerelease=false` at 01:35:27Z with the bare version as
its title and this release's changelog section as its body, **byte-identical
once GitHub's appended trailing newline is normalised** (4,138 against 4,139
bytes), which the check's second job then confirmed (`Release surfaces` run
`52426290430`, title job `success`). CI 56/56 and Docs 2/2 on the tagged
commit; Image 1/1.

**One leg needed repair, and it was infrastructure rather than this release.**
`Release` first came back **4 of 5 builds** and the Release page carried **four
assets** where `0.85.0` carries five: `aarch64-apple-darwin` was missing, so
Apple Silicon had no binary. **Read from the job's own record rather than its
duration**, that job had **no runner and zero steps** and was closed out
24m45s later, while `x86_64-apple-darwin` built the same tree successfully —
the two differ only in label (`macos-latest` against `macos-15-intel`). A
re-run of **only the failed job** produced it: 5/5 builds, **five assets
`uploaded`**, matching `0.85.0`.

**One defect in this row's own text was found while moving it, and repaired in
the same commit.** Cell 1 read `philosophy check, **re-sequenced`, a `**`
closing one word late, which left the rendered cell carrying **two stray
literal asterisks** and the intended italic span broken — published that way
since the row was written on 2026-12-26. **The architect's own render check
could not see it**: it counted `<strong>`/`<em>` pairs and literal `**`, and
these were single `*`. The check now strips code spans and counts stray single
asterisks, and every document written in this release was re-read through it:
all clean, and the row's one remaining asterisk is the literal `*_scan` inside
a code span, which is correct.

**At the moment of the `0.86.0` tag this table held no proposed row**, as at
`0.85.0`'s. **Measured at this cut rather than carried**: *Cut records* now
holds **23 record paragraphs for 22 releases**. The two reasons for the
difference are unchanged and still the owner's call — **`0.70.0` has two
records**, and **`0.65.0`'s record is still in *What ships next*** rather than
here, the one place exit criterion 8 has visibly not been applied.

**Row label** — **`0.86.0`** — *proposed 2026-12-26, **row authorized the same day**, **basis corrected the same day at the philosophy check**, **re-sequenced the same day on `SED-001`'s measurement**, **and its second RFC withdrawn the same day at a second philosophy check***

**Two test modules' correctness depends on a precondition nobody states, and this project decided in writing that it must not.** `pool.rs:458` rejected a shared, truncated database because *“correctness would depend on `test.yml`'s own `--test-threads=1` rather than on the fixture itself”*. **`dialect::postgres_tests` and `dialect::mariadb_tests` are that case — but the precondition is not the flag.** Each calls its own `migrated_pool()`, which connects to `DATABASE_URL` and runs `migrate()` and nothing else (`postgres_tests.rs:19-25`); `seed_one_issue` gives `users` and `projects` an `ON CONFLICT DO NOTHING` but inserts `issues` under a **hand-written id with no such clause** (`:109-128`); and **no migration anywhere contains `TRUNCATE` or `DROP TABLE`**. **So the real precondition is “the database you point at has never run this suite before”**, and in CI that holds only because the service container is discarded with the job, as the fixture's own comment at `pool.rs:528` says. **The harm nobody has written down**: `peisear-storage`'s backend tests **cannot be run twice** against a persistent server. A contributor with a local PostgreSQL gets a green first run and a red second, and the second looks like flakiness. Continuous, and confusing in exactly the way *“for users not to be confused or misunderstand”* names. **The answer is already in this crate, one file over, and costs nothing**: `con005_transaction_seam_tests.rs:48-61` uses the same shared database and says why it is safe — *“every row these tests create carries a fresh UUID, so … there is nothing to reset between runs”*. **`PIN-001`'s 43-of-45 evidence still stands for the other lines** — 780 runs, 0 failures, 0 pool-acquire timeouts — **with the caveat this row first dropped and now carries: every number in that package is from a dev machine and none from CI's own runner**, which that unit stated plainly under *What was not measured*.

**Governing RFC** — **[`RFC 045` — A database nobody resets](rfcs/archive/045-a-database-nobody-resets.md)**, **accepted 2026-12-26** by the owner, *“Yes. Accepted.”*, proposed the same day and **unamended** — a decision separate from this row's authorization earlier the same day, and the one `entry_criterion_scan` requires before series `089` may exist. Implemented by series [`089`](rfcs/handoffs/089-a-database-nobody-resets/README.md), **open 2026-12-26** with `SED-001` in flight. **Its number was derived from the folders** — `044` is the highest present across all four — rather than from an index line, which is the habit `0.85.0` made checkable rather than hoped for. **A second RFC joined it 2026-12-26 and was withdrawn the same day**: **[`RFC 046` — A lock nobody takes](rfcs/archive/046-a-lock-nobody-takes.md)**, **proposed** that day with the owner's authorization to write it, *“Yes.”* — **then `Withdrawn` before acceptance**, when the owner answered *“Yes. However, verify carefully it matches my fundamental philosophy.”* and **the verification struck its justification, its remedy and one of its own figures** — all four claims the architect's. **Its measurement survives and is folded into `RFC 045`** at `§2.1` (the companion rule), `§4.2` (the measurement), `§5.3` (the unit `MIG-001`) and `§8` (the bound), so **one RFC governs one series** and no second series is opened. `SED-001`'s step-1 measurement found a failure `RFC 045` could not place, and the review traced it to a mechanism neither document had: **on MariaDB, `sqlx` asks for a migration lock, MariaDB refuses the negative timeout it hardcodes with a *warning* rather than an error, and the `NULL` that would have reported it is discarded** — so **every caller of `pool::migrate` migrates unlocked, `crates/peisear/src/main.rs:263` included.** Measured at a `mariadb:11` server, the tag CI pins. **That reasoning was itself struck.** It rested on this being a *product* defect; it is not. **`NFR-PERF-001` — P1, Implemented — is *“teams of roughly 5–30 users on a single node with SQLite. Horizontal scaling is out of scope.”*** The product calls `pool::migrate` **once per process** and is not exposed in the shape this project supports; **the fixture calls it 19 times**, which the product never does. With the production framing gone, the two findings are **one subject — what a test may assume about a database it shares** — and *“less is more”* says one document, which is what `RFC 045` now is. **`RFC 045` is no longer unamended**: it carries `§1.1`'s short census, `§3`'s struck claims, the fold's four sections, and on 2026-12-26 a further round from `MIG-001`'s review — a new `§4.3`, a struck third bullet at `§6`, two rewritten residuals at `§7`, a corrected `§5.1` scope and a new bound at `§8`. **One of those corrections is a paragraph the withdrawal itself left behind**: `§4.1` went on asserting that the lock finding was a product defect and was *not* folded in, two sections before the text saying the opposite. Found by a hand scan, like the two dead links the same withdrawal left — **nothing in this repository checks `rfcs/` for stale cross-references or broken links**, which belongs with the documentation-wide audit already open with the owner.

**State at the cut** — **Row authorized 2026-12-26 with *“verify carefully each of them matches my fundamental philosophy”*, and the check struck three of this row's own claims before the RFC was written.** **Struck**: that the two modules *“collide in parallel”* — each colliding id appears exactly once per module and the two never run in one process, so **the collision is across runs, not within one**, and `PIN-001`'s method confirms it ran each backend line *“once pinned and once unpinned”* against one container, the pinned run seeding the rows the unpinned run tripped on; that **the pin keeps them green** — a fresh container does, and a second *pinned* run would fail the same way; and that **reversing the order ships a red CI** — it cannot redden a job whose database is new each time, and that was the row's stated risk and the architect's error. **The remedy changed with them.** The row proposed `connect_isolated_test_database` for every test in both modules: **`CREATE DATABASE` plus a full migration 37 times per run** — **corrected 2026-12-26 from 64**, which counted every test in both modules (33 and 31) instead of the ones that take a pool: `migrated_pool()` is called 18 times in `postgres_tests` and 19 in `mariadb_tests`, and the other 27 are synchronous tests that touch no database. **The conclusion is unchanged — 37 is still a recurring cost and fresh identifiers still win — but the figure that carried it was the architect's and was wrong by 27**, on every job and every local run, forever. Against *“I don't care initial cost so much but do care about maintenance cost (continuous)”* and *“less is more”*, **fresh UUIDs win**: one edit, no recurring cost, and the pattern this crate already chose for the identical case. **Corrected shape, in order**: (1) **measure first on a fresh database** — both backend `--lib` lines pinned and unpinned **and a second consecutive run of each**, the measurement that decides the rest and which nobody has taken; (2) fresh UUIDs in both modules' seeding; (3) **then** the flag leaves `.github/workflows/test.yml` and `.github/CONTRIBUTING.md` **in one commit**, or the documented command and CI's diverge. **What it does not do**: it does not touch `pool::connect`'s product defaults (`RFC 031`'s neighbourhood), adds no requirement, and changes nothing a user runs — **the third consecutive release with no user-visible change**, which is the owner's to weigh. **Two siblings declined rather than bundled**: the changelog **re-dating rule**, which nothing reads and which `changelog-and-releases.md` says a check for *“is in reach”* — the obvious `0.87.0`, kept out because folding a convention check into the release after the one about convention checks is the bundling this project has twice recorded as a mistake; and `0.85.0`'s two `ROADMAP.md` record findings, which belong with the documentation-wide audit already open with the owner. **The corrected shape's step (1) has now been taken, and it re-sequenced the row.** `SED-001` measured all eight cases on fresh databases and **stopped at step 1**, correctly: `RFC 045 §1` is **confirmed on three axes of four** — PostgreSQL pinned and unpinned, and MariaDB pinned, each pass a first run and fail a second on the exact ids the first inserted — **and the fourth produced neither outcome `§4` anticipated**, 19 of 62 failing inside the fixture's own `.expect("migrate")` with no duplicate key on any seeded row. **Three further claims of this row's and its RFC's were struck at review, all the architect's**: the report's own explanation that PostgreSQL holds a protection MariaDB lacks (**both backends take a lock; only one can fail silently**); `RFC 045 §1.1`'s population, **short by one** — MariaDB seeds a sixth id, `i-move-parent`, so its second run fails 6 of 62; and **the `SED-001` handoff's command table, which specified an invocation that cannot compile** while the CI-matching shape sat in `test.yml:1284`, a file the same series already cited. **One struck claim was also earned back**: the philosophy check struck *“reversed, it ships a red CI”* for resting on no evidence, and the evidence now exists — but for the inert migration lock, not for row identity. The strike was right; the conclusion it discarded is true for a cause nobody had found. **New order, authorized 2026-12-26**: (1) **`RFC 046`'s lock**, because `PIN-002` exists to remove `--test-threads=1` and that pin is currently the only thing keeping MariaDB migrations safe in CI; (2) **`RFC 045 §5.1` step 2**, fresh identifiers, unblocked by the measurement `046` requires; (3) **`PIN-002`**. **A second philosophy check, the same day, struck four more claims — every one the architect's — and withdrew the RFC that carried them.** **Struck**: that the harm is a production one, argued from rolling restarts and second containers while **`NFR-PERF-001` (P1, Implemented) puts horizontal scaling out of scope** and the product migrates **once per process**; that it would be **the first user-visible change in four releases**, when in a single-node deployment there is never a second migrator, so the refusal path **could never fire** — a user-visible change offered to the owner that no supported deployment would ever see; that a rule stated for peisear could be implemented for **one backend of three**, excusing **SQLite, the default and the only backend that requirement names**, whose `sqlx` migration lock is a literal `Ok(())`; and the **cost figure above**, 64 corrected to 37. **The remedy shrank with them**: from MariaDB locking code, `set_locking(false)`, a startup refusal and a new error variant — permanently, guarding an unsupported configuration — to **one once-guard in two test fixtures**. No product change, no new API, **no new `StorageError` variant** (`peisear-web/src/error.rs:216` matches that enum exhaustively, with no wildcard arm, so a variant is not free), and **nothing user-visible after all** — so this stays **the third consecutive release with no user-visible change**. **Final order, set 2026-12-26**: (1) **`MIG-001`**, `RFC 045 §5.3`, the migration runs once; (2) **`SED-001` step 2**, fresh identifiers; (3) **`PIN-002`**, the pin leaves last, because it is currently the only thing keeping MariaDB migrations safe in CI. **One thing is recorded rather than fixed**: `sqlx`'s migration lock is inert on MariaDB and absent on SQLite, and peisear is safe from that only because of `NFR-PERF-001`. `RFC 045 §8` names it as a prerequisite should that requirement ever change. **`MIG-001` landed 2026-12-26 as `729674b`** and did exactly what it was for: zero panics at `migrated_pool()`'s own `.expect("migrate")`, down from 18 of 62, on two fresh containers. **Removing it exposed two further races underneath, both pre-existing, neither this series'**: on PostgreSQL a **constraint-coverage gap** — `ON CONFLICT (id) DO NOTHING` does not cover `users_email_key`, and `email` is `UNIQUE` in both backends' `0001_initial.sql` — and on MariaDB an **InnoDB `1213` deadlock**, the same signature `§7` had already recorded as unexplained from one test, now 9 of 62 twice. **The second one breaks the obvious plan**: four of those nine strike rows that already carry a fresh UUID id *and* a fresh UUID email, so **fresh identifiers cannot close it** and `SED-001` step 2 will not. **Two further architect errors, both mine, both found on review**: `RFC 045 §6`'s third bullet asked `MIG-001` for the unpinned-green cell — *a state of the world after the fix*, in the slot where *what the unit must do* belongs — when that cell has three independent causes and the unit was scoped to one; and `SED-001` step 2's own scope excused every row carrying `ON CONFLICT DO NOTHING`, **which is exactly the row that now fails**, reproducing the bug under test inside the remedy. Both corrected; the cell moves to `PIN-002`. **So `PIN-002` may shrink**: if closing MariaDB's deadlock needs a retry, a sleep or a reorder — all banned by this RFC — then **that one line stays pinned and `§5.2` records why**, which is cleaner than a race made rarer. **That is a scope change and it is the owner's to authorize.** **He authorized it, 2026-12-26, *“Accepted as recommended.”* — and the decision went further than the shrink.** **`RFC 045 §3`'s central design choice is reopened.** It rejected `pool::connect_isolated_test_database` for these two modules, quoting *“I don't care initial cost so much but do care about maintenance cost (continuous)”* and *“less is more”* — **and inverted both.** A per-run `CREATE DATABASE` is a machine cost, which is the initial cost; the continuous cost is the discipline every future test must remember, and **only the fresh-identifier design has one**. Isolation needs no once-guard, no identifier discipline, no reader test and no pin, so it is **fewer mechanisms, not more**. The rejection also rested on **64 `CREATE DATABASE` per run, really 37**, never compared against what the job already pays — `peisear-web`'s harness calls `spawn` at **365 sites in the test sources** (call sites, not runtime invocations, so order-of-magnitude) and under these feature builds that path is isolation already. **It is what `peisear-web`, `peisear-notify` and four `peisear-storage` modules use for these very backends; the two dialect modules are the holdouts, not the precedent** — so this row's own phrase *“the crate's own existing answer”* was wrong about which answer that is. **[`ISO-001`](rfcs/handoffs/089-a-database-nobody-resets/ISO-001-measure-the-isolated-database.md) is in flight** and is **the first number in this series from CI's own runner**, the caveat `PIN-001` stated and every unit since has carried. It needs no workflow change. **`SED-001` step 2 is paused** rather than spent on a design that may be deleted. **And the document practice changed too**: `RFC 045` took amendments to **nine of its twenty sections plus two added outright after the owner accepted it**, including a unit he had never read, so **[`RFC 047`](rfcs/proposed/047-errata-not-scope.md) is proposed** — *an accepted RFC takes errata, never scope* — and **`RFC 045` is back for re-acceptance on its current text**, with a *What you are accepting* block stating all seven obligations in one place. **`ISO-001` reported the same day and its measurement reversed the series' own design.** Every figure reproduced at source — the first unit here where nothing failed verification. **Both backends green unpinned, twice consecutively against a server that was not recreated** (76/76, 62/62), with **zero** `1062`, `1213` or `23505`: **all three races closed at once.** Cost on **CI's own runner**, the first such number in this work: **+3s** PostgreSQL, **+12s** MariaDB per step, against a rejection that rested on 64 when it was 37. The diff is **24 lines smaller**, because isolation deletes `MIG-001`'s own guard. **So `PIN-002` no longer shrinks** — MariaDB unpins after all, and the architect's recommendation to leave it pinned is withdrawn by the measurement that answered it. **One thing the unit did not look at, found on review and not new**: isolated databases are **not cleaned up** — **32 leaked per `--lib` run on PostgreSQL, 64 after two, zero cleaned**, because `TestDatabase::drop` spawns a detached task that `#[tokio::test]` never polls. Documented since at least 2026-12-06 at `pool.rs:526-533`, `RFC 042 §7`, and **this file's own `:340` and `:2255`**, where the recorded figure is **6** and the leak is recorded **manufacturing reds that are not there**. **The uncomfortable part is governance, not code**: `RFC 042 §7` deferred that fix because the leak is *“contributor-only”*, while **`RFC 045` exists because of a contributor-only problem** — this row's own second cell says a contributor gets a green first run and a red second. `:2255` re-ranked it for that reason and left it **“Architect to schedule.”** at the `0.78.0` tag, and **the architect did not schedule it, then wrote a series about the same contributor.** **[`RFC 048`](rfcs/accepted/048-a-test-owns-its-database.md) is proposed** on the owner's *“Your recommendation is accepted.”*: it **supersedes `RFC 045`**, states one rule — *a test either owns its database, or writes only rows it alone names* — and orders the work **cleanup first, isolation second, unpin third**, because adopting isolation before the cleanup would trade a second run that fails honestly for one that passes while the server quietly accumulates databases that later manufacture a failure. **`SED-001` step 2 is cancelled**, not deferred. It was accepted 2026-12-26 — *“Yes. Accepted.”* — and **the philosophy check that followed found three false statements in it**, so it is **back for acceptance on corrected text rather than moved to `accepted/`**: changing a rule after acceptance is the practice `RFC 047` and its own `§1` forbid. **The rule now names one design**, with fresh-identifier sharing kept as a **named, enumerated exception** rather than an equal second option, because the accepted wording invited the next test to take the branch the measurement had just rejected. **`§2.1` was asserting the opposite of the code**: it said migrate-once *continues to bind* for the tests that still share, while `con005_transaction_seam_tests.rs:55` migrates the shared database **once per test, seven tests, unguarded**, and `pool/tests.rs:490` an eighth time — **eight concurrent migrators once `PIN-002` removes the pin**, holding only because `pg_advisory_lock` is real and `con005` is PostgreSQL-only, and **a deadlock if MariaDB ever gained the same shape**. And **`§7`'s census was a partial search written up as a total, which is this architect's most-recorded error**: `con005` was called *the remaining holdout* when three `pool/tests.rs` tests share that same database — one of them, `migrate_reaches_version_26_from_a_fresh_database`, **writing `_sqlx_migrations` and conforming to neither form of the rule**, under a name that says *fresh* about a database that is not. All four are now enumerated in the document, with the three-line fix for the third named and deliberately **not** taken in this release. **`CLN-001`'s proof changed too**: a `Drop`-based cleanup cannot survive a kill, a `Ctrl-C` or a cancelled job, and the harm at `:2255` is accumulation *across* runs, so the unit must now either prove an **interrupted** run leaves zero or record that gap — and the leak figures themselves, **32 and 64, were taken on `measure/iso-001`**, so they are the numbers `OWN-001` produces, not today's, which was never measured. **The architect also now recommends against `RFC 047` as written**, having verified it: the one reason it gives for being a separate document — that editing `RFC 000` would be what it forbids — **fails on its own text**, which scopes the rule to `accepted/` while `RFC 000` sits in `done/`; and it writes a rule down and admits *“it is not enforced by anything”* in a repository holding **21 `*_scan` modules, four of which already read `rfcs/` at runtime**. That is the same discipline-as-mechanism this row's own `RFC 048 §3` condemns, adopted for the process on the day it was condemned for the tests. **Recommendation, not decision — `RFC 047`'s fate is the owner's.** **One more thing the check found, and it is a cost already paid**: unit ids here are scoped to nothing. Series `076` used `ISO-001`–`ISO-003`; this series reused **`ISO-001`** three weeks later, and `RFC 048 §5.2` was about to reuse **`ISO-002`**, which has a live handoff under `rfcs/handoffs/076-contention-answered-once/`. That unit is **renamed `OWN-001`** — `CLN-001`, `PIN-002` and `OWN-001` all checked free. The architect's private review notes are keyed on the bare id, so **the 2026-12-26 note almost certainly overwrote the 2026-12-09 one**; it cannot be proved, those notes being outside the repository with no history, and it is stated as near-certain rather than as fact. **`RFC 048 §9` records it; no remedy is proposed, because the scope that would fix it is the owner's to choose.** **Accepted a second time 2026-12-27, with the same instruction to verify it against the owner's philosophy, and the second check found three more false statements — all of them, like the first three, present-tense claims about the repository carrying no citation.** The RFC's own **title** still read *"or names its own rows"*, offering as equals the two designs the first correction had just stopped offering as equals, and `rfcs/README.md` carried that stale form; the file name never did. **`§2` claimed the rule already had a reader** — `test.yml` runs each backend `--lib` line once (`:1284`, `:1780`), so the repeated run is something `§5.3` must add, behind the very unit `§8` permits to stop the release, meaning the rule could be in force with nothing reading it. **`§8`'s bar read *"400-odd call sites"* against a real figure of 19** (`connect_isolated_test_database`, 8 files; `peisear-web`'s harness holds the handle in `TestApp`'s private `_test_database` field, so no test touches it), so the clause guarding the release could never fire; it is now stated against the contract rather than a count, and `§3`'s unsourced *~365* is withdrawn. `§5.1` now answers the half of `RFC 042 §7`'s dismissal that matters — that the leak is contributor-only. **Corrected in `proposed/` and returned for acceptance a third time rather than moved on text that changed.** **Accepted 2026-12-27 on that corrected text — *“Yes.”* — and moved.** [`RFC 048`](rfcs/accepted/048-a-test-owns-its-database.md) is in `accepted/`; [`RFC 045`](rfcs/archive/045-a-database-nobody-resets.md) is **Superseded by RFC 048** in `archive/`, with its Status naming the replacement per `RFC 000`; series `089`'s README was repointed in the **same commit**, because `entry_criterion_scan` resolves a series through the first link in its README that lands under `rfcs/accepted/`. The inbound link sweep `RFC 000` requires was run in that commit too: **13 stale references across 9 files**, counted from the diff rather than from recollection — the commit message itself says *10 across 8*, written from recollection and wrong, and it cannot be amended because the commit is pushed and a force-push is not authorized. **That is the sixth uncited count in this row's own subject**, committed in the commit that records the other five. **The acceptance carried one change of scope, which the owner approved: the rule's reader moves out of `PIN-002` and into `OWN-001`**, so the repeated `--lib` run — the only thing that distinguishes a test owning its database from one depending on a database nobody reset — lands in the same commit that starts enforcing the rule, rather than third, behind the unit `§8` permits to stop the release. `RFC 041`'s accepted rule is the precedent: a claim about this repository is read by a check, or it is removed. **Series `089` is open and `CLN-001` is handed over** at `rfcs/handoffs/089-a-database-nobody-resets/CLN-001-the-cleanup-actually-runs.md`, with the two-part proof `§5.1` requires and the stop condition stated against the contract rather than a count. **The series keeps the slug of the RFC it has outlived** — `089-a-database-nobody-resets` is `RFC 045`'s own slug — because renaming it would break every inbound link and the path the dev team reads; recorded here rather than silently tolerated. **`CLN-001` accepted 2026-12-28** (`e72030d`, `9d2c74a`), and it is the strongest unit this series has produced. `TestDatabase::drop` handed its work to `tokio::spawn` on the *caller's* runtime, which `#[tokio::test]` drops the instant the test returns, so the cleanup was queued and never polled; it now runs on a dedicated thread whose own runtime the `Drop` joins synchronously. **Three defects, two of them found only because the unit verified wider than its handoff asked**: the first fix leaked 14 of 14 on PostgreSQL until `DROP DATABASE … WITH (FORCE)` stopped it racing the server's own backend teardown; the join itself then **deadlocked `peisear-web`'s `smoke` suite forever**, because `pool.close().await` can need the very current-thread runtime the `Drop` is parked on, fixed by a plain synchronous `drop(pool)`; and MariaDB then hung on a metadata lock an idle session held, found by **CI's own runner after a six-hour job timeout** and fixed by killing that database's sessions before the drop. Scope held exactly — `pool.rs` only, both `Drop` bodies, **zero call-site changes**, so the handoff's stop condition was never reached. **Verified by the architect at source**: `git diff --stat` one file, +117/−36; CI run `52242920491` **56/56 jobs success, `sums=YES`**, tallied per job; proof part 1 met across seven runs including all 38 `peisear-web` targets under both backends, and proof part 2 met **as a recorded gap** — `SIGKILL` leaves 13 databases, because no `Drop` runs under a kill. **One figure the report did not carry, measured by the architect from CI's own API**: the MariaDB job went 19 m 30 s to 22 m 24 s, of which about **79 s** is attributable to the cleanup (steps 7, 8 and 9) against **71 s** on an unrelated release-build step — **one pair of runs on a noisy runner, so an indication, not a measurement**; `PIN-002` absorbs it rather than a new unit opening. **And a stale claim in a gate's own source, found while reviewing and flagged by the dev team first**: `test.yml`'s MariaDB web-targets step carries *“20/35 pass… `main` stays red here until those findings are resolved, deliberately”*, written 2026-12-06 in `fb7c256` — and that step has concluded **`success` on 7 of the last 8 CI runs on `main`**, the exception being the dev team's own round-2 bug. `869700c`, `b9fe361` and `f45f9a2` resolved what it was waiting on and nobody updated it. **`RFC 041`'s subject exactly** — a claim about this repository is read by a check, or it is removed — and it is the owner's to schedule, not this series'. **`OWN-001` handed over the same day**, carrying one hazard `CLN-001` created: a discarded handle (`let (pool, _)`) now destroys the database before the test body runs, where until 2026-12-28 the same mistake was harmless. **`OWN-001` accepted 2026-12-28** (`5b039df`). Three files, exactly the ones allowed: both dialect test modules and `test.yml` (**+20/−0**, pure addition). `migrated_pool()` returns `(Pool, TestDatabase)`, `MIG-001`'s once-guard is deleted, and **all 37 call sites — 18 plus 19 — bind `_db`, with `grep -c 'let (pool, _) ='` returning 0**, so that hazard never landed. `pool.rs` and `pool/tests.rs` untouched, leaving `§7`'s named holdout alone. **The reader was shown to read, not asserted to**: a test planted to bypass isolation passed its first run and **failed by name on the second** — `23505` on PostgreSQL, `1062` on MariaDB — then was removed with its marker tables. CI run `52287630171` **56/56 jobs success, `sums=YES`**, verified by run id. **Reviewing it produced a finding against this document rather than against the unit.** Their CI step figures are accurate and they correctly compared them to nothing; comparing them is what is unsound. **The same PostgreSQL `--lib` step read 41s, 14s and 48s across four runs on three commits that never touched it** — a 3.4× spread — while `clippy` in the same job swung 20s to 95s in the same two-mode pattern, and the cache control is **inverted**: the 8–9s restores are the slow runs. So **`RFC 048 §4`'s cost leg is withdrawn as not established** — `+3s`/`+12s` cannot be read out of a band three times its width — and **the architect's own `+79 s` for `CLN-001` is withdrawn with it**. The adoption is unaffected: it rests on three closed races, −24 lines, and `§3`'s continuous-cost argument, none of which is a timing. **`PIN-002` now owns producing a cost figure and must take both arms inside one job**, the shape `OWN-001` just built. **One anomaly carried forward rather than smoothed**: `OWN-001` read 32 leaked databases on its MariaDB container with no test process running; five rechecks within 10s read 0, it never recurred, and it appears in none of its eight measured pairs — `PIN-002` is told to count before and after every run and to capture the server's process list if it recurs. **`PIN-002` handed over the same day as the series' last unit**, with the pin count reconciled at source: `PIN-001` measured 45 pinned lines, `OWN-001` added 2, and `grep` now finds 47 commands plus one comment mention — and the **2 load-bearing lines `PIN-001` named** must be answered by name before any are removed. **`PIN-002` accepted 2026-12-29** (`7cec5ef`), closing series `089` at **six units, two of which deliberately never landed**. `--test-threads=1` is gone from **all 47 command lines** in `test.yml` and **both** in `CONTRIBUTING.md`; two files, `+53/−53`, **no crate file touched at all**, and the repeated `--lib` run survives with only the pin removed from it. CI run `52312670007` **56/56 success**, with both previously load-bearing jobs individually green. **The two lines `PIN-001` measured as load-bearing unpin cleanly**: 76 and 62 passed, twice consecutively, both backends, server not recreated, census `1062`/`1213`/`23505` all zero and zero leaked databases — the fixture gap `NFR-REL-004` correctly refused to call a product defect was closed as a fixture. **The cost figure was finally taken properly**: both arms inside one job on one container, two pairs with the order flipped — **pinned 12s against unpinned 4s in both pairs regardless of which ran first** (steps 9–12 of job `161769416561`, read back at source). The same job's two pre-existing pinned copies read **38s then 11s**, a ~27 s first-run effect that would have swamped any uncontrolled pair, which is exactly what the flipped order was built to avoid. **Bounded by them, not by me**: one step, one job, a difference seen twice, not a distribution. **Both findings this review produced are against the architect's own handoff.** First, it scoped the removal to two files and never asked what *else* asserts the pin: `docs/specification/requirements.md`'s `NFR-REL-004` entry still told contributors that *"a developer running `cargo test` without `--test-threads=1` does not reproduce it"* — now **inverted**, since an unpinned run is what reproduces the gate — and still said the suite *"is not"* green on those two lines, which `PIN-002` measured green. **Corrected by a dated appended note**, which is that entry's own convention, not by rewriting it; four of the six tree-wide hits were checked and are **correct as written** (two past-tense source comments, a local-reproduction note, and frozen `history/`). Second, the handoff told the unit to replace the roadmap's **4.7×–9.7×** extrapolation, which is **unsatisfiable**: that figure sits in `0.85.0`'s shipped `State at the cut` row and measures a *different thing* — a dev-machine per-target ratio across the `peisear-web` block, not one CI step of `peisear-storage --lib`. **A 3× on one step replaces nothing**, and that figure stands. **`0.86.0` is the third consecutive release with nothing user-visible** and is ready for the owner's cut at exit criterion 7.


**`0.85.0` was cut 2026-12-26** on the owner's approval at exit criterion 7
against `REL-0.85.0-candidate`, and **its row is removed from the table above
per exit criterion 8**. **The heading was re-dated before leg 1, not after**:
the section was written 2026-12-24 and approved 2026-12-26, and
`changelog-and-releases.md` requires the re-date before tagging because a tag
moves only before its crates publish. **This is the second release ever to need
that rule and the first to apply it in time** — `0.60.0` found the divergence
while the crates were publishing and stands as tagged — so that page's claim to
be the only one was corrected in the same commit (`67db02e`). All four
`DEC-056` legs: signed tag (`Good signature`, key `25757DA6…`, tagging
`67db02e`), pushed and confirmed at the remote, **the guard this release added
read between legs 2 and 3** — `Release surfaces` run `51868826003`, whose own
line was ``tag '0.85.0': subject and notes link both correct.``, **the first
time that check has passed on a real release tag** — `cargo publish --workspace
--locked` exit 0 with **seven crates verified one at a time against crates.io**
and none yanked, and the release published `draft=false prerelease=false` at
00:12:18Z with this release's changelog section as its body and **the bare
version as its title**, which the check's second job then confirmed on
publication (`Release '0.85.0': title matches its tag.`, run `51869140003`).
Release 5/5 with **five assets `uploaded`**, Image 1/1, CI 56/56 and Docs 2/2
on the tagged commit. **Row label** — **`0.85.0`** — *proposed 2026-12-24, **row authorized the same day***

**A convention this project wrote down, and then drifted anyway.** `RFC 041` ruled that a *claim* about this repository is read by a check or removed; these are **conventions**, and the document carrying the first of them closes its own record with *"an unwritten convention is one that drifts"* — which is the diagnosis this release corrects, because **both of these were written, with reasons, and drifted a second time after being repaired once.** **Instance one, reported by the owner and widened by measurement**: the Release title. His decision of 2026-10-10 is written in `docs/development/changelog-and-releases.md` with the command spelled out and a reason — the repository name is in the breadcrumb and the tag sits beside the title, so `peisear X.Y.Z` prints the name a reader has and the version twice. Measured over **all 45 releases**, **7 titles are not the bare version**, two of them older than the screen he was reading (`0.61.0`, `0.70.0`). The same document records that this happened once before — seven releases retitled at `0.48.0` — and says the format was written down *so that it would stop*. **The half he has not seen is worse and is permanent**: that document's next section specifies the tag message as `peisear X.Y.Z`, a blank line, and a notes link pinned to that tag, *because a tag object travels alone and a Release page never does*. **Four tags — `0.81.0` through `0.84.0` — carry the phrase as their subject and no link at all**, and `0.84.0`'s is a single line, so `git tag -n3 0.84.0` shows a reader nothing about where the notes are. A tag message cannot be edited; correcting them means a force-push of four tags that crates were published from, **which is outside the architect's authorization and is not proposed here**. They are reported as permanent. **Instance two, found while checking the first**: `rfcs/README.md`, *"what new contributors read first"*, carries a next-free-number line reading `031` when `043` is accepted — **stale by thirteen** — and **8 of 47 RFC files have no index entry**. The roadmap row for this measured 4 of 33 on 2026-12-05, repaired all six findings, and closed with *"nothing stops the seventh"*. The seventh through fourteenth have happened, and four of the eight are RFCs the architect filed himself. **Chosen by harm, not by shared shape.** Three sibling rows also say *"the architect's, as its own small round"*, and bundling them is a named mistake in this project's history — the flash-carrier row records that bundling it with the changelog rules was one of the three flaws the `0.72.0` philosophy review found. The two declined have **no harm today**: 0 of 99 register citations dangle, and the flash-carrier row's own basis says *"nothing is wrong today"*. The two chosen are the two that drifted again.

**Governing RFC** — **[`RFC 044` — A convention nobody reads](rfcs/accepted/044-a-convention-nobody-reads.md)**, **accepted 2026-12-24** by the owner, *"Accepted. Proceed on the next."*, proposed the same day and **unamended** — though not unchanged on its way there: he authorized this row with *"Proceed after verifying carefully it matches my fundamental philosophy"*, and **that verification struck three of the architect's own claims about the remedy before the RFC was written** (`§3`). The sibling of `RFC 041` for **conventions** rather than claims. **Its number was re-derived from the folders**, not taken from the index's own next-free-number line, which reads `031` and is one of this release's findings. Implemented by series [`088`](rfcs/handoffs/088-a-convention-nobody-reads/README.md), **open 2026-12-24** with `SUR-001` in flight.

**State at the cut** — **Row authorized 2026-12-24**, *"Authorized."*, with the governing RFC accepted the same day and **series `088` closed the same day — two units, both accepted at round 2**. **`SUR-001`**: the owner's decision written down as permission rather than a mandate, the ten lines `changelog_scan.rs` priced left unwritten, one new workflow reading the tag message's subject and pinned notes link on tag push and the Release title on publication while **withholding nothing**, and one sentence of procedure that calls itself detection rather than prevention. **`IDX-001`**: every RFC file read into the index by a derived folder walk, and the next-free-number claim **deleted** with both of its enumerations, keeping the `023`/`DEC-060` fact no folder walk reconstructs. **Round 1 of each was blocked, and only one of the three blockers was the dev team's** — a Release title interpolated into a shell, so `$(id -u)` ran instead of being reported. `IDX-001`'s two were the handoff's own: a scope reading *"only that claim"* when the claim had two more forms three clauses later, and a folder list the handoff itself specified from what was empty that morning. The owner asked for `0.86.0`; the newest release is `0.84.0`, so **the next release is `0.85.0` and this row carries that number** — sequence is the architect's to set, and a plan table that skips a number is the kind of thing this release is about. Nothing in the scope depends on which release carries it. **Two units.** `SUR-001`: **the seven titles are already corrected** — approved by the owner and applied 2026-12-24, ahead of the unit, because the document's own record says editing a title touches no tag, no commit and no published crate, and because leaving seven wrong titles published while a release is scoped around them would be absurd. Re-measured afterwards across **all 45 releases: 0 titles differ from their tag, 0 are empty**, every body and all five assets per release untouched. **What is left in this unit is the part a title edit cannot do**: the phrase's home becomes the body's main heading, written up as **the owner's decision of 2026-12-24** in his own words; **no scan**, because his word was *may* and `changelog_scan.rs` already records that a heading mandate is a format rule and **format rules are the owner's**; **no retrofit** of existing bodies, on the page's standing *"existing releases are not back-filled"*; and **one new workflow** asserting the tag message's subject and its own pinned notes link on tag push, with the title assertion joining it on `release: published`. **Three claims the architect first wrote here were wrong and are withdrawn at the philosophy check**: no workflow triggers on a tag push today — `test.yml` and its siblings are `branches: [main]` — so this is a new file and not a few lines added to `release.yml`, which fires at the opposite end of the process; a check cannot **prevent** a wrong tag message, only **detect** one after the push, because the tag is written locally and git hooks are not shared by a clone; and the one placement the architect could not ignore is the one that **withholds the five binaries**, which trades a user's problem for a maintainer's and is ruled out by *"UI/UX for users not to be confused"*. **The guard withholds nothing**, and the documented procedure gains one sentence — read that run before publishing the crates, and if it is red delete and re-push the tag then, the one moment it costs nothing — **written as a step a person performs rather than a guarantee.** `IDX-001`: every RFC file appears in the index, checked by a directory walk and a substring test in `entry_criterion_scan`'s shape; **the next-free-number claim is deleted rather than corrected**, on `RFC 041`'s removal-before-a-reader ranking, because a hand-maintained next-free-number is a claim that must go stale and the folders already answer it exactly — **but only that claim**: the same line records that `023` is spent with no file anywhere, which is true, useful and must not be thrown away with the stale half. The check's population is **`accepted/` and `done/` only** — `archive/` and `proposed/` are empty and `rfcs/handoffs/` is not an RFC folder — and all **8 of 47** unlisted files are in `accepted/`. The row's one open question — whether checks on the RFC process belong in the product's suite — **is already answered by a shipped check**, since `entry_criterion_scan` reads `rfcs/accepted/` from that suite today. **Adds no requirement.** The register stands at **182 entries**, **13 genuinely open**, and after `0.84.0` closed `NFR-REL-004` there is **no unsatisfied P0 or P1** but `FR-AUTH-007`, a recorded deferral.


**`0.84.0` was cut 2026-12-24** on the owner's approval at exit criterion 7
against `REL-0.84.0-candidate`, and **its row is removed from the table above
per exit criterion 8**. All four `DEC-056` legs: signed tag (`Good signature`,
key `25757DA6…`, tagging `3f62a8b`), pushed and confirmed by `git ls-remote`,
`cargo publish --workspace --locked` exit 0 with **seven crates verified one at
a time against crates.io** and none yanked, and the release published
`draft=false prerelease=false` at 03:52 UTC with this release's changelog
section as its body. **Row label** — **`0.84.0`** — *proposed 2026-12-22, **row authorized the same day***, with *“verify carefully each of them matches my fundamental philosophy”*. **One fact worth keeping
with the record**: across the whole release — eight commits, twelve files —
**not one file under `crates/*/src` changed**, so the shipped binary's source
is identical to `0.83.0`'s and the seven crates published carry unchanged
source. Criterion 6 was a version probe rather than a behaviour walk for that
reason, and the candidate said so before the approval rather than after.
**And the candidate was pushed twice**: `c27a035`, then `3f62a8b`, because the
architect's own changelog dated the `Partial` from `0.20.0` when the `0.19.1`
baseline already reads `Partial` — understating how long the claim went
unchecked is the one thing this release should not do, so the recommendation
was made against the second tree and the first was recorded rather than cited.

**Theme** — **What the pin is buying.** `NFR-REL-004` — *gate evidence before release* — is **the only P0/P1 entry in the register that is neither satisfied nor a deliberate deferral**, measured 2026-12-22 across all 182 entries, and its own text names the question rather than answering it: *“whether a pinned-concurrency run satisfies a P1 clause in full is this entry's open question, not a measurement, and the cut is the wrong moment to answer it by fiat.”* So this release measures it. **Two units already written and twice deferred by the owner rather than cancelled**, both in series `080`: **`FIX-004` round 3** plants the registered `Dispatch` the architect measured at review — **0 failures in 250 runs** against the committed tree's **≈2.3%** — and answers whether the warm-ups can then go away, which would delete the `tracing-core` dev-dependency — **and not, as this row first claimed, a silent failure mode**: both capture tests carry `PWD-001 §4 item 5`'s population floor, whose own comment says it exists so the assertion cannot *“pass having examined nothing”*, so a blinded capture fails loudly. Corrected 2026-12-22 at the philosophy check; the `Cargo.toml` comment says otherwise and the unit corrects it; **`PIN-001`** runs each pinned target **without** the pin and reports a per-target table. **The population re-derived at source today**: **72** non-comment `cargo test` lines, **45** pinned (38 `peisear-web` targets, 1 `peisear-notify`, 2+2 per-backend, 2 loops), **27** not — of which **6** are genuine runs, all lib targets that spawn no server. **And one finding the scope turned up**: `§9.4`'s surviving limit, the stated basis of that `Partial`, names *“a shared SQLite file”* in `peisear-notify` that `QA-001` replaced with a per-test `TempDir` on **2026-08-12** — four months before the `0.78.0` sweep re-read the sentence and carried it. **That sweep was the architect's**, and it corrected the sibling limit by measuring while carrying this one by reading.

**Governing RFC** — **`RFC 036` — [accepted 2026-12-12](rfcs/accepted/036-a-red-run-that-names-its-cause.md)** by the owner, *“Accepted.”*, unamended. **No new RFC and no new series**: `§3` is the fixture's contract, `§4` *a reproduction precedes a repair*, `§6` the disposal this release serves, `§7` what the series may not do. Entry criteria 1 and 3 are met **at source today** — the RFC is in `accepted/` and both handoffs exist with their bars written, `FIX-004`'s in its own `§8`. Series [`080`](rfcs/handoffs/080-a-red-run-that-names-its-cause/README.md) would be **reopened** on authorization, in the imperative at the top of its `README.md`, rather than copied into a new directory to satisfy a form.

**State at the cut** — **Proposed 2026-12-22 on the owner's instruction to scope against his philosophy; the row is not authorized and the cut is a separate decision.** **What it does not do, stated before authorization rather than at the recommendation**: it **does not remove the pin** — `§7` bars workflow edits here and `§6` reserves the disposal for the architect at the cut — so if the table shows the pin load-bearing, the honest outcome is `NFR-REL-004` staying `Partial` on a **measured** basis instead of a false one, with `0.85.0` scoped on the table. It touches nothing in `.github/`, adds no test target, changes nothing any test asserts, and leaves `connect_test_pool` exactly as `FIX-001` left it. **One risk the handoffs do not name**: removing the pin makes the pool-acquire timeout recorded in *Unscheduled work* **more** likely, not less, so `PIN-001`'s table must record a pool-timeout panic separately from a test-logic failure or it answers neither question. **Raising the harness's acquire budget is deliberately out of scope** — `FIX-002` reported that the CI condition could not be reproduced, and changing a constant with a green run as proof is what `§4` exists to refuse. **Row authorized 2026-12-22 with *“verify carefully each of them matches my fundamental philosophy”*, and the check struck the premise rather than the units.** `FIX-004`'s own review `§4` — the architect's — said the exposure *“is on the unpinned `--workspace` run, which is precisely the run `NFR-REL-004` is about”*. **`.github/CONTRIBUTING.md` forbids that command in bold** (`DEC-007`, measured: 31,799 MiB peak against the per-target block's 19,550 MiB) **and the documented block carries the pin** — compared by script 2026-12-22: **38 pinned `peisear-web` targets in CI, 38 in the guide, neither direction holding one the other lacks**, the same pinned `peisear-notify`, and the same six genuine unpinned runs. So the command a reader is told to run already **is** CI's command, pin included, and `§9.4`'s *“trap for anyone running `cargo test` naively”* names a command this project forbids. **The units keep their place on a different and measured argument**: the pin is a **4.7×–9.7×** tax on test execution in the documented block (`auth_boundary` 4.93s→0.90s, `sprint_plan` 8.10s→1.54s, `write_permission` 13.55s→1.39s, `smoke` 6.55s→1.40s, the runner's own figures, one unpinned roll each), paid by every contributor and at every exit criterion 2 — and `CON-003` already moved isolation **out** of the pin and into the fixture, in writing (`pool.rs:458`). **Both handoffs are amended rather than handed over as written**: `FIX-004` must leave the file with **one** warming mechanism rather than two, and `PIN-001`'s question is re-posed and bounded — 20 runs a target, 100 more wherever one fails, the duration pair recorded, pool timeouts counted apart from test-logic failures. **Both units are accepted first round and series `080` is closed** — `FIX-004` round 3 (`d705020`, 2026-12-23): one registered `Dispatch` replaced two warm-ups, a `rebuild_interest_cache()` call and the `tracing-core` dev-dependency, **410 unpinned runs, 0 failures**. `PIN-001` (`73e6cf7`, 2026-12-24): **780 runs, 0 failures, 0 pool-acquire timeouts**, the pin load-bearing on **2 of 45 lines** and not for a concurrency reason — now its own *Unscheduled work* row. **The architect's half closed `NFR-REL-004`**: `§9.4`'s surviving limit struck as false in both halves, the entry moved `Partial` → `Implemented` on the measurement rather than by fiat, Appendix A's Release row re-summed to **eleven `Implemented`, one `Partial`, one undefined**, and **two *Unscheduled work* rows corrected** — both pool-timeout rows were measured against a 5s budget `FIX-001` replaced with 30s on 2026-12-12, after both occurrences, so their own remedy had already shipped. Awaiting the cut, which is exit criterion 7 and the owner's.

**`0.83.0` was cut 2026-12-22** on the owner's approval at exit criterion 7 against `REL-0.83.0-candidate`, and **its row is removed from the table above per exit criterion 8**. All four `DEC-056` legs: signed tag (`Good signature`, key `25757DA6…`), pushed and confirmed by `git ls-remote` at `265532b`, `cargo publish --workspace --locked` exit 0 with **seven crates verified one at a time against crates.io**, and the release published `draft=false prerelease=false` with this release's changelog section as its body. **Theme** — **The contract the product states.** **A statement the product makes to a user about what it accepts or supports is kept, or it is not made** — `RFC 041`'s rule turned outward, from claims about this repository to the product's own words. **Two statements are wrong and one is fine, and the population is closed at three.** The CLI's refusal message enumerates *"peisear accepts --version/-V and --help/-h"* while a positional argument is **accepted, discarded and never mentioned** — `peisear /etc/peisear.toml` starts a server that read none of it. `.github/SECURITY.md`'s supported-versions table reads **`0.2.x` ✅ against a published `0.82.x`** and contradicts its own prose two lines above. `HELP_TEXT` was read and **claims no enumeration**, so it is not in scope. **Two units**: `CTR-001` stops the sentence enumerating **and** reports the ignored argument (the second half is what actually ends the confusion — a user who passes a config path never sees the message, they see a server that started as if they had typed nothing); `CTR-002` **deletes** the table and keeps the prose, because the prose is the rule and the table restates it in a form that goes stale at every cut. **`SECURITY.md` is the owner's file**: accepting the RFC is the confirmation, and if he would rather make the edit himself the unit is struck and the diff is handed over. **Deliberately small, and proposed as small** — `RFC 043 §8`

**Governing RFC** — **`RFC 043` — [The contract the product states](rfcs/accepted/043-the-contract-the-product-states.md)**, **accepted by the owner 2026-12-21**, *"Yes. Accepted."*, proposed the same day and **unamended** — the fourth in a row accepted as written. Its acceptance authorizes the rule, the two units and **the `.github/SECURITY.md` edit, which is the owner's file** (`§5.2` offered to leave it to him and he accepted as written; if he says otherwise before the unit commits, `CTR-002` is struck and the diff goes to him). It authorizes **no change to which arguments peisear accepts** (`RFC 026 §4.2` stands), no new check and no specification amendment. Implemented by series [`087`](rfcs/handoffs/087-the-contract-the-product-states/README.md), **open 2026-12-21** with `CTR-001` in flight

**State at the cut** — **The scope the owner accepted on 2026-12-21 was struck in full by the philosophy check he ordered the same day — all three units, and two of the architect's own pagination candidates with them.** One question did it: **what bounds the row count each number was measured at, in the product's own mechanics?** `/teams/{slug}/sprints`'s 260–308 ms needed **10,000 sequential sprint time boxes** (27 years at one day each). `/today`'s **483.9 ms** needed **10,000 issues completed inside 56 days** — 178 a day for two months — because **both of its loops are bounded by a date window in their own SQL** (56 days and 28), which the architect missed by reading the loop and not the query feeding it; at five closures a day the cost is **~14 ms and ~7 ms**. `/settings`'s **21 MB**, the appendix's largest number, needed **10,000 non-overlapping capacity periods for one user**, which the storage layer forbids overlapping. And the architect's own fresh candidate, the health-indicator basis at 2.7 MB, fell **on the owner's criterion rather than his**: if a 14.2 MB board is whole by design, 2.7 MB of the same project's issues cannot need paging because nobody has argued wholeness for it. **So `RFC 042`'s subject is closed**: it found one defect — search silently cutting at page 4, real and needing no scale at all — `0.82.0` fixed it, and everything else it measured is deliberately whole or structurally bounded. **The one sentence this owes**: `0.82.0`'s changelog says *"eleven grow in bytes without any cap"*, which is **true of the query and misleading about the route**. `RFC 042`'s appendix gains a bound beside each number and `0.83.0`'s notes say what the previous release's figures do and do not mean — **corrected in public, in the next release's own notes, rather than edited quietly into the last one's**. That is the architect's half

**`0.82.0` was cut 2026-12-21** on the owner's approval at exit criterion 7 against `REL-0.82.0-candidate`, and **its row is removed from the table above per exit criterion 8**. All four `DEC-056` legs: signed tag (`Good signature`, key `25757DA6…`), tag pushed and confirmed by `git ls-remote`, `cargo publish --workspace --locked` exit 0 with **seven crates verified one by one against crates.io**, and the release published `draft=false prerelease=false` with this release's changelog section as its body. **Theme** — **The list that outgrows its page.** **23 of this project's 36 list reads carry no `LIMIT`, and nothing has been measured about any of them** — not a row count, not a rendered page, not a timing. **The candidate that reached the owner was wrong twice over**: it named `issue_comments::list_for_issue`, which grows more slowly than almost anything else on the list, and the fix it proposed — a bare `LIMIT` — would have **silently hidden a user's own comments**, which is *"users not to be confused or misunderstand"* read literally. **The scale is already declared**: `NFR-PERF-001`, *roughly 5–30 users on a single node with SQLite*, `P1` and `Implemented`. **Only `search` paginates anywhere**, and its own bound is `page * RESULTS_PER_PAGE + 1` with `.skip(offset)` in memory, so paging deeper fetches more rows rather than the same number. **Two small corrections ride with it**, each standing on its own: `sprints::assign_issue` is the only one of six `can_write()` handlers that validates resource state **before** authorizing, so a read-only member is told *"change the parent's sprint"* — advice for something they also may not do; and a `smoke.rs` test's name and doc comment claim *"two independent sessions"* the product **cannot guarantee** inside one second, by accepted design (`RFC 024 §4.5`).

**Governing RFC** — **`RFC 042` — [The list that outgrows its page](rfcs/accepted/042-the-list-that-outgrows-its-page.md), proposed and [accepted by the owner 2026-12-20](rfcs/accepted/042-the-list-that-outgrows-its-page.md), *"Accepted."*, unamended** — the third in a row accepted as written, and the second where the verification he ordered had already reversed its author's own answers first. **Five, this time.** **One rule**: *a list a user can grow is paginated or rendered whole — and it is **never silently cut**; which one a surface is, is decided once, where decisions are recorded.* `§4` measures before it decides: a seeded ladder of **100 / 1,000 / 10,000** rows, **rendered** rather than reasoned about, answering one question — is any surface already past the declared scale, or does the declared scale cover everything the product does today? **Either answer is a result.** `§7` implements no pagination, adds no check, amends no specification and touches no session; `§8` says nothing here is urgent, and that if the ladder finds a surface past the scale, **that becomes the product subject and this RFC's remainder waits behind it**.

**State at the cut** — **Row authorized 2026-12-20; the RFC accepted the same day, and **series [`086`](rfcs/handoffs/086-the-list-that-outgrows-its-page/README.md) is open — `BND-001` starts there**.** `entry_criterion_scan` — the check that reads **entry criterion 1**, the owner's rule of 2026-11-26 — **failed on this architect the moment the series directory appeared**: a series under `rfcs/handoffs/` may not exist until its `README.md` names an RFC in `rfcs/accepted/`. Its own module doc anticipated this, noting the rule had been *"met by hand, and asserted in each series `README.md` by the architect, who is the same person it constrains"*. **It is now read by a check, and the check caught the person who wrote it.** The series opens on acceptance, not before. **The owner's verification reversed five things in the architect's own scope**, and the RFC is written on the corrected basis: a declaration in `external-design.md` that nothing would read (**the `Amended` field's failure mode, one day after deleting it**); **36 five-year projections** presented as measurements; a ranking of the reads the architect had **invented**; a design decision and a specification amendment handed to a **unit**; and work in `ROADMAP.md`, which is the **architect's** file and where one of the two stray `**` sits in a cell he compressed the day before. **The release went from four units to three** as a result. **A rider, authorized 2026-12-20 on `BND-001`'s finding**: `SRC-001` — **search's *Next* link stops at 200 results and reports that nothing more exists.** Storage clamps every caller's limit to `MAX_LIMIT = 200` silently (`search.rs:54`); the handler fetches `page × 50 + 1` precisely so one sentinel row can answer *is there more*; **at page 4 the clamp eats the sentinel** and `has_more` reads `200 > 150 + 50` → `false` while fifty results are on screen and thousands more match. **Measured by `BND-001` at 10,050 seeded matches and then confirmed at source by arithmetic.** Two correct-looking pieces of code, each with a doc comment explaining itself, neither aware of the other. **The harm lands on the ordinary clicking user**, not on a URL editor — the empty pages at 5 and beyond need someone editing the URL. **The fix pages in SQL**, one page per query plus a sentinel, which also removes the fetch that grows with depth; `MAX_LIMIT` stays as the per-page bound its own doc comment already describes. **It is a `LIMIT`, and it is the rule satisfied rather than bent** — `RFC 042` forbids a silent cut, not a bounded read, and search is the paginated surface. **`peisear-storage` is published, so the signature change is breaking**: the unit re-measures reverse dependencies first, as `API-001` did, and stops if any lies outside this workspace. **A second rider, authorized the same day on the corner the first one left**: `SRC-002` — at the last navigable page, `has_more` still drew a `Next →` whose target **clamps back to the same page**, which `SRC-001`'s own two passing assertions prove (`contains("Next →")` and `assert_eq!(page_201_body, page_200_body)`). **`has_more` is not a statement about rows; it is the thing that draws a control** — the unit reasoned about the data and not about the reader. **Removing the link alone would be a silent cut** of the matches past 10,000, and raising `MAX_PAGE` moves the corner as raising `MAX_LIMIT` would have, so **the answer is to say it**: one message, shown where the `Next` used to be. A cap is honest when the reader is told it is a cap. **Five units now**: `BND-001` measures and changes no code; `CLR-001` reorders the refusal with one new test that must be shown failing against the unchanged handler first; `CLR-002` renames a test and corrects the comment that makes its claim. **The architect's half**: this RFC; the two stray `**`, fixed by **rendering** through pinned `mdbook 0.5.4` with code spans stripped rather than by counting; and **the owner's housekeeping second half** — eleven cut summaries out of this table — **done early in the leg, not at the cut**, since it rewrites a file every release touches. **One honest condition, stated before the work rather than after it**: if `BND-001` finds nothing past the declared scale, `0.82.0` is a small release — one handler reorder, one test's name, two markdown markers, a file reorganisation and a decision — **and the changelog will say that plainly rather than inflating it**.

**`0.81.0` was cut 2026-12-20 and its row is removed here, per exit criterion 8** — proposed 2026-12-19, **row authorized the same day**, `RFC 041` accepted the same day **unamended**, approved for release 2026-12-20 against `REL-0.81.0-candidate`. One leg, series `085`, **four units, four accepted first round**. **A claim nobody reads.** **What it decided is worth carrying even though its row is not.** **(1) The rule.** *A claim about this repository is read by a check, or it is **removed** — and removal is the first answer, not the fallback.* A check is machinery with a continuous maintenance cost; proposing one per stale claim answers initial cost and worsens the cost the owner says he cares about. **Two of the four instances were removed, one was corrected, one is the owner's to decide, and no check was added.** **(2) The rule was first applied to its author.** The verification the owner ordered reversed **three of the architect's own answers**, each of them *add a reader* where the rule says *remove the claim*: `Amended` should be deleted rather than given a scan; `SECURITY.md`'s table deleted rather than corrected; and a property he had written as governing open rows was falsified by his own measurement, three of the four longest cells being **closed cut summaries**. **(3) Nothing here was found by a check.** Each of the four instances was found by someone **reading** a document, and two of them by a unit after the architect's own criterion 5 and 8 walk at `0.80.0`'s cut had missed them. **Three had frozen at the same cut**, `0.79.0`'s. **(4) A document can create the defect it reports.** The duplicate `0.78.0` Appendix C row recorded *"Added at `0.79.0`'s cut, because `0.78.0` did not add it"*, and the `0.78.0` tag contains that row: whoever wrote the note looked for a plain row, saw only one carrying `(this baseline)`, and concluded it was missing. **A row recording an omission that never happened was created by the marker this release removes.** **(5) A deferral can outlive the thing it waits for.** `§17.6` deferred closure behind *"a headless browser in CI"* for **thirty-six releases** after one started running. **(6) Length is not content, and the converse is a judgment.** `§5`'s pass took the table from **151,251** to **121,355** characters, one state cell from **23,811** to **5,452**, and **deliberately left `0.71.0`'s row at 11,103** because it is a `P0` reproduction and its four-way verification. **What it did not do**: `.github/SECURITY.md` still reads `0.2.x` against a published `0.81.x` — **the most consequential stale claim this release found**, since its reader is deciding whether to report a vulnerability; the replacement is drafted and the decision is the owner's, and the changelog says so rather than implying the release fixed it. **`§10`'s register was not read cover to cover** — at 11,832 lines it is larger than the other 31 pages combined, and the audit said so rather than implying coverage it did not have. **No check was added**, deliberately. **Nothing under `crates/` changed behaviour**: the only edit there all leg was a doc comment.

**`0.80.0` was cut 2026-12-19 and both its row and `0.81.0`'s are removed here, per exit criterion 8** — `0.81.0`'s three delivered legs having been folded into this release on the owner's decision of 2026-12-16, because nothing was branched and a tag ships both rows' scope whatever its number says. Five legs, five RFCs (`036`–`040`), **thirteen units delivered and two deferred**. **A secret that cannot be printed, and a notification that no longer waits on the mail.** **What it decided is worth carrying even though its rows are not.** **(1) A mechanism read from code is a hypothesis.** Working rule 18 was written during this release and falsified two of the architect's own readings inside it: a notification was assumed to be *delivered late* against a silent mail host and in fact **never completed at all** (0 of 3 at 15 s), which reversed the recommended fix from a bare timeout to insert-first *plus* a bound; and a review judged STARTTLS users might escape the rustls panic when **both** TLS modes build the same client config. Neither error would have been caught by reading more carefully — only by measuring. **(2) A check that cannot fail is not a check.** `RED-002`'s scan found a fifth credential-carrying type the architect's own enumeration had missed, and its real-tree test was *deliberately* not an assertion while that type stood; `RED-004` closed the type and made it assert, verified by a plant that reproduced the failure and restored byte-identical. **The population floor and the assertion are both required** — `§10.36`'s shape, now satisfied for that scan. **(3) Nothing reads `Amended`.** Both specifications carried that field one release stale into this cut, while `requirements.md` asserted in the same header that it moves when something is amended. `spec_scan` rule 4 reads *Covers release* and nothing reads its neighbour, which is the limit `RFC 029 §3.2` accepted deliberately and this cut is the first evidence against. **What it did not do, each stated in the release's own notes rather than inferred**: `NFR-REL-004` stays `Partial` with `PIN-001` deferred; a ≈2.3% residual flake remains in one sibling test, named and not retried, with `FIX-004` round 3 deferred; and the published documentation site is behind this release because the Pages deployment has been wedged in `waiting` since 2026-11-21 on a repository setting that is the owner's. **Gates at the cut**: `fmt` 0, `clippy -D warnings` 0, **859 passed / 0 failed** over 60 result blocks single-threaded, `mdbook` 0, and criterion 6 walked — one entry at the archive root, extracted binary byte-identical by SHA-256, reporting `peisear 0.80.0`.

**`0.79.0` was cut 2026-12-12 and its row is removed here, per exit criterion 8** — proposed 2026-12-10, **row authorized 2026-12-10**, its **first leg (`RFC 035`) authorized the same day**, the `peisear-notify` **rider ruled to stay 2026-12-11** after it had already landed, and **cut approved 2026-12-12 at exit criterion 7**. **The conversation, and the permission that should have been there to govern it.** peisear could record what changed on an issue and who changed it, and had nowhere to record **why**. Writing the rule for who may comment meant writing down who may write to an issue at all — and **that is where a hole turned up**: a team viewer could create, edit, re-status and delete issues in any project of a team they belong to, with the deletion cascading to sub-issues, while `§7.1`'s matrix had said **No** on all three since the baseline. It was found by asking whether the product did what a table in the architect's own RFC asserted, and **observed by probe before it was reported**. `RFC 035` fixed it first, ahead of the feature that would have inherited it: the write check lives where the read check already lives, and controls a refused actor cannot use stop being rendered. `§10.68` opens and closes in this release and `FR-TEAM-002` moves to **`Met since 0.79.0`**, with the gap stated rather than quietly closed. **Then the conversation itself, deliberately small**: plain text bounded at the description's own 10,000 characters, readable by anyone who may read the issue, writable by anyone who may modify it, removable only by its author and only while they still have write access, behind the confirmation screen `§17.4` already requires (`SCR-33`). **A comment does not advance the issue's `updated_at`** — held by a test proved non-vacuous by planting the violation. **Four of the design's load-bearing decisions were decisions not to build something**, and two of them — a notification trigger and a `kind` column — were **withdrawn from the accepted RFC before any code existed**, on the owner's own philosophy review. **Eight units across two series, all accepted; three took a second round, and a ninth subject — the overflow gate's fixture never posting a comment — was opened at a review rather than at scoping.** `requirements.md` gains **`§4.17`**, the first new functional area since its baseline, and both specifications' change histories gain the **`0.78.0` row that release never wrote**. **What it refuses**: no notification, no kinds, no editing, no threading, no mentions, no digests, no retention policy, and no widening of `issue_events`' `CHECK`. **What it carries forward honestly**: two test flakes — a log-capture race and a connection-pool acquire timeout at fixture setup, the latter having turned a CI job red once on an innocent tree — are **recorded in *Unscheduled work* with the architect's recommendation that they lead the next release**, because a suite that can need a retry is a gate nobody should cite — and because scheduling a row is the owner's decision, not a claim a cut may make for him.

**`0.78.0` was cut 2026-12-10 and its row is removed here, per exit criterion 8** — proposed 2026-12-08, **row authorized 2026-12-08**, the dead-API **rider authorized 2026-12-09 and ordered before the cut**, and **cut approved 2026-12-10 at exit criterion 7**. **Contention, answered once instead of three ways.** What a user was told when two people saved the same thing depended on which database was underneath: MariaDB could surface a raw `1020` behind a silent retry, PostgreSQL had **no lock bound at all** and simply waited, and SQLite's expired `busy_timeout` became an opaque `500` with `SQLITE_BUSY` classified nowhere. **None of it breached a requirement** — `NFR-CONC-001` and `-006` govern a token mismatch, not contention preventing completion — so it was *the absence of a decision*, which is a smaller and different thing to fix. Now one stated isolation level on every backend that has one, and one answer: **`503` with `Retry-After`**. The compensation that papered over the divergence is **deleted**, one definition and nine call sites, because once the divergence is gone there is nothing left to compensate for. With it: `backup.md` stopped teaching the unsafe form of a command in one section and the safe form in another, the **default backend's** backup procedure is executed by CI rather than published and assumed, and one public function nothing has ever called is removed.

**Governing RFC** — [`RFC 031`](rfcs/accepted/031-contention-answered-once.md) for the contention leg, [`RFC 032`](rfcs/accepted/032-the-page-that-protects-an-operators-data.md) for the backup page, and [`RFC 033`](rfcs/accepted/033-the-api-nothing-calls.md) for the rider — **all three accepted by the owner on the day they were proposed**, and all three entry criterion 1 met before any unit started. `RFC 032` exists because the first version of this row claimed the backup leg *“needs no design document”*, which contradicts the owner's own settled ruling that a register entry may not govern a series; written short, as criterion 1 permits — *“an RFC may be as short as its decision.”*

**State at the cut** — **Shipped.** **Seven units across two series, and nothing open in either**: `076` with six (`ISO-001`–`003`, `BAK-001`–`003`) and `077` with one (`API-001`). **Two of the seven were opened by a review rather than by scoping, and both closed the same day** — `BAK-003`, because `BAK-001`'s published parse exported the *username* as `PGPASSWORD` for a URL carrying no password and would have overridden a working `.pgpass`, found by **running** the published block rather than reading it and never released; and the second series, because `076`'s own exclusion list named the dead API, so a seventh unit there would have made that list a lie. **The cut's own `DEC-028`/`REQ-003` sweep found seven things and `§10.34` therefore does not close** — and four were written by no unit: `external-design.md` owed **three** amendments the release never gave it (`ISO-003` put a status code, a response header and a stable API error code on the contract that document owns, while all seven units amended `requirements.md` alone — `§10.36` instance 7's exact shape, caught this time by the procedure written for it instead of by a reader afterwards); `§9.4`'s first verification limit, **false for fifty-eight releases** while **P1** `NFR-REL-004` rested on it, naming two requirements that now read `Implemented` and a tooling absence contradicted by six wired browser gates; that limit's surviving sibling, true but understated (`--test-threads=1` on **41** run lines, not one crate); and `NFR-MNT-004`'s figures, five releases stale with the proportion its `P3` was argued from **reversed** `12.1% → 13.9%` — measured as **not this release's doing**, the `0.77.0` tree returning identical figures under an instrument first validated by reproducing the `0.73.0` note's own numbers. Pass 5 caught `observability.md` telling operators *“a 5xx spike is the signal”*, which after this release pages someone for load the product answers deliberately and logs at `info`. Appendix A was re-derived independently of the units' four notes and reproduced the table **cell for cell** at a population of 179. **Criterion 2**: `fmt` and `clippy --workspace --all-targets -D warnings` clean, the `DEC-007` block's 43 invocations all exit 0 at **785 passed, 0 failed**, and CI **54 of 54 jobs `success` at `attempt=1`** on the candidate commit, read per job. **Criterion 6** walked the **extracted** tarball member, not `target/release`. Recorded against the architect: a `**`-parity count read as a markup defect when the row was simply using nested emphasis — resolved by **rendering** it rather than counting — and a grep slice's parity read as the text's, the same *shape of my own output* error twice in one round.

**`0.77.0` was cut 2026-12-08 and its row is removed here, per exit criterion 8** — proposed 2026-12-05, **row authorized the same day**, **re-authorized 2026-12-07** when `MDB-009` joined it, and **cut approved 2026-12-08 at exit criterion 7**. **A backend an operator cannot find is not a backend.** `MDB-001` shipped MariaDB's storage layer at `0.75.0`; what it lacked was a way in and a CI population. `RFC 030` made CI **derive** the per-backend test population from `cargo metadata` instead of reading a hand-written list — and that one change, running `peisear-web`'s suites against a real MariaDB for the first time, **found eleven pre-existing production defects, every one shipped at `0.75.0`**: seven call sites emitting SQL MariaDB does not accept, two triggers that had never fired on that backend, a losing concurrent write answered a `500` instead of a conflict, and a project-health basis that named the wrong issue about one request in five — the last of which five rounds had recorded as a flaky test. An operator can now install, configure and back up this backend, with **every documented command proved against a real server** rather than typed and assumed, and `RFC 021` `§3`'s four conditions are met.

**Governing RFC** — [`RFC 028`](rfcs/accepted/028-a-third-database-and-the-truth-about-the-second.md) for the MariaDB legs — its `§7` already **“recommends the conformance leg, the install path and the documentation as a separate release”**, which is this row, so the theme was scoped by an accepted RFC before it was proposed here. **And [`RFC 030`](rfcs/accepted/030-the-population-no-one-has-to-remember.md), accepted 2026-12-05**, for the leg `RFC 028` does not reach: it names CI, the population and `install.md` **zero** times, and how the suite population is determined changes PostgreSQL's job as well as MariaDB's, so it was a decision of its own. `RFC 030` derives that population from `cargo metadata` rather than listing it, which is why this release makes the workflow **smaller** while giving MariaDB parity. Written short, as criterion 1 permits — *“an RFC may be as short as its decision”*.

**State at the cut** — **Shipped.** Four decisions taken separately across four days, which is this file's own rule working: the row authorized 2026-12-05, **re-authorized 2026-12-07** when the architect measured that a MariaDB backup section written as prose alone would be the first since `CON-004`'s precedent that nothing executes, **`MDB-010` authorized 2026-12-08 with the cut held**, and the **cut approved 2026-12-08**. **Ten units, not the four the row was authorized for** — six were opened mid-series on the dev team's own findings. **The tenth exists because the release broke a requirement it wrote**: `MDB-002` documented a fifth install path and nothing walked it, against `NFR-REL-011`'s *“the check is a job doing it, not a person walking it before a release”*. The architect's recommendation at exit criterion 7 was **not to cut**; the owner authorized the unit and the hold instead, and the cut followed the same day once `MDB-010` was green at job and step level. **Criterion 2 was measured three times**, each after an edit that invalidated the run before it, with identical figures: 35 derived integration targets, 48 commands, 0 non-zero exits, 783 passed. Recorded against the architect: an asserted runner image measured against rather than verified and caught by the dev team, a filter's empty result read as a fact about the repository, and an entry's first `Status` line read as its current one.

**`0.76.0` was cut 2026-12-05 and its row is removed here, per exit criterion 8** — proposed 2026-12-05, **row authorized the same day**, `RFC 029` **accepted the same day** without amendment, series `074` opened and closed the same day with four units (`SPEC-006`, `DOCS-009`, `DOCS-010`, `DOCS-011`). Theme: *only a check keeps a document honest*. `ISSUE-007` closed by `DOCS-009`.

**Governing RFC** — **`RFC 029` — [Only a check keeps a document honest](rfcs/accepted/029-only-a-check-keeps-a-document-honest.md)**, proposed and **accepted by the owner 2026-12-05**, without amendment — the acceptance adopting the document as written, **including `§3.2`, where it declines a check** on the measurement that an Appendix C row check would have caught nothing in 69 releases. Entry criterion 1 met, and from this release **that criterion is itself checked** (`DOCS-011`).

**State at the cut** — **Shipped.** Three decisions taken separately and all on 2026-12-05: row authorized, `RFC 029` accepted, **cut approved at exit criterion 7**. The RFC proposed three units and the series opened **four** — `§3.4`'s three settled rules split into `DOCS-010` and `DOCS-011` on this file's own recorded grounds, with scope unchanged.

**`0.75.0` was cut 2026-12-05 and its row is removed here, per exit criterion 8** — proposed 2026-12-03, **row authorized the same day**, **re-scoped twice that day** (the second time after authorization, because the `14 RETURNING clauses` the previous scoping turned on was the architect's figure and there is **1**), `RFC 028` accepted 2026-12-03, **cut approved 2026-12-05 at exit criterion 7**. It shipped MariaDB as a third build-time backend — **implemented and deliberately not a supported configuration**, by `RFC 021`'s own four conditions: CI exercises it on `peisear-storage`'s own library tests, not the 35-target population PostgreSQL has had since `0.56.0`, and `RFC 028` `§6` excludes the archive, the container tag and the getting-started path the other three conditions need. **Five units, not the three the row was authorized for**: `DIA-005` was opened mid-series on the dev team's own finding that MariaDB has no placeholder numbering at all — the obvious port would have bound the wrong value to the wrong column at 16 of 26 call sites **without erroring**, a hazard no release ever carried because both shipped backends address by number — and `DOC-009` was opened after `MDB-001`'s acceptance, the candidate holding its own criterion 7 for it. `DOC-008` repaired `README.md`'s denial that PostgreSQL is supported, **false for 15 minor versions**, and `SUP-005` made that class mechanical. **The cut also found four measured figures in the requirements register stale since `0.71.0`** — the migration range and the per-directory counts — missed by the four cuts between, and `requirements.md`'s own `Covers release` field stopped at `0.72.0` through two releases that amended it. All four are re-derived and the field now states its own discipline.

**Governing RFC** — **`RFC 028` — [A third database, and the truth about the second](rfcs/accepted/028-a-third-database-and-the-truth-about-the-second.md)**, proposed and **accepted by the owner 2026-12-03**, without amendment — the acceptance confirming `§3`, MariaDB only, with MySQL excluded on measured grounds. Entry criterion 1 met: the file is in `rfcs/accepted/` and series `073`'s `README.md` names that path.

**State at the cut** — **Shipped.** Three decisions taken separately: row authorized 2026-12-03, `RFC 028` accepted 2026-12-03, **cut approved 2026-12-05 at exit criterion 7**. *This cell and the one before it were restored 2026-12-05 at the `0.76.0` cut: the row had been written with **two** cells in a four-column table, so its `Governing RFC` and `State` were torn into the `Theme` cell and rendered as one run-on paragraph. Found by counting pipes per row, which is now how this table is checked before a cut — the architect's own defect, and the same class the `0.76.0` release exists to make mechanical.*

**`0.74.0` was cut 2026-12-03 and its row is removed here, per exit criterion 8** — proposed 2026-12-03, **row authorized the same day**, `RFC 027` **accepted the same day** without amendment, **both units accepted the same day** with one review round each, and **cut 2026-12-03** on the owner's approval of the release recommendation. **The upgrade an operator can actually follow**: the `version` field in the startup log is findable by the command the runbook names, and the runbook's stale *Per-version notes* section is retired. **No requirement is new and none changes status** — `NFR-REL-012`'s acceptance widens, and no `§10.x` entry opens. **The upgrade an operator can actually follow.** `0.73.0` gave an instance the ability to say which release it is. **The runbook gives an operator exactly two instructions, and this release is the measurement that both of them fail.** **Instruction one, `upgrade-runbook.md:190`** — *"run `peisear --version` against the binary you're about to replace, or check the `version` field on its own startup log line."* **Measured 2026-12-03 on the released `0.73.0` binary**, run with stdout redirected to a file: **5** lines carry `ESC` bytes, and `grep -c 'version=0.73.0'` returns **0**. The field is there and is not readable — `version` is wrapped in `ESC[3m…ESC[0m` and the `=` in `ESC[2m…ESC[0m`, so the string the runbook names is never contiguous. `tracing_subscriber::fmt()` at the pinned **0.3.23** does not detect a terminal, and the workspace has **0** `with_ansi` call sites. **This is not a cosmetic residual**: it is the one half of `NFR-REL-012` that answers *what is running right now*, and the project's own `test-cli-flags` Case 6 has to strip ANSI with `sed -r 's/ESC\[[0-9;]*[a-zA-Z]//g'` to assert anything at all, so the guard already documents the defect it cannot fix. **Instruction two, `upgrade-runbook.md:193`** — the *Per-version notes* section. **Its own preamble says it is for *"migrations that warrant explicit operator attention"* and that it is *"Empty so far"*, and four subsections follow it**, the newest headed `### 0.10.0 → 0.10.1 (this release)` — a published operations document asserting that `0.10.1` is the current release, **62 minor versions** after it stopped being so, in the section an operator is told to read before upgrading. **What is deliberately not claimed here**: that notes are *missing*. **The audit was then done at authorization rather than left to the unit, because entry criterion 2 requires the open question resolved before an RFC is written** — and it corrects this row's own arithmetic. The schema carries **23** migrations, and **at least 11 and at most 15** of them postdate `0.10.1` — **not the 5 this row first said, nor the 16 that replaced it**, both withdrawn: `0013`–`0022` and `0024` are each attributed by a commit outside the bulk early history and so reliably postdate it, across **nine** releases (`0.16.0`, `0.17.0`, `0.19.0`, `0.23.0`, `0.28.0`, `0.38.0`, `0.39.0`, `0.50.0`, `0.54.0`, `0.71.0`), each dated by the first tag containing the commit that added the file. **The 16 was found wrong by `OPS-001` and withdrawn 2026-12-03**: commit `e59f796` (*"the other changes in 0.9.0..0.16.0"*) adds **five** migrations at once, `0008`–`0012`, so `git describe --contains` files all five under `0.16.0`, and the retired section's own note places `0008` at `0.10.0`, before the boundary; `0009`–`0012` cannot be placed by that method at all. **This is the architect's second wrong figure found by the dev team in two days**, the `0.73.0` criterion-5 claim being the first, and in both cases the aggregate was not what the decision rested on — which is why the audit judged **content**, not dates. **Read on content, the section is not merely mislabelled.** `0018_remove_issue_position` (0.38.0) is a plain `DROP COLUMN` — irreversible, and its own comment records that issue lists consequently *"order by `created_at DESC` (newest first) and nothing else"*, a change a team sees. **By the section's own test that warrants a note, and it has none.** The other two candidates do not: `0021_updated_at_millisecond_precision` states *"No row's shape changes; no application code changes"*, and `0024_session_generation` adds a column whose operator-relevant fact — that upgrading signs nobody out — is already in `0.71.0`'s own release notes. **So the section carries a false preamble, a false release label, and one measured omission 35 releases old that nobody has reported.**

**Governing RFC** — **`RFC 027` — [The upgrade an operator can actually follow](rfcs/accepted/027-the-upgrade-an-operator-can-actually-follow.md), proposed and **accepted by the owner 2026-12-03**, without amendment.** **Entry criterion 1 is met**: the file is in `rfcs/accepted/` — *the folder is the source of truth for an RFC's state* — and the series `README.md` names that path. **It was written after the row's authorization and not before**, which is the sequence `0.72.0` taught: an RFC written against a scope that is then withdrawn is wasted work. **All three of the questions this row named are resolved inside it rather than handed up**, as entry criterion 2 requires: the colour rule is `with_ansi(std::io::stdout().is_terminal())` with its one cost named, `NFR-REL-012` widens by **acceptance only** with no new number and no `§10.x` entry, and the *Per-version notes* section is **retired** in favour of the CHANGELOG — decided on the measurement that `0.38.0`'s notes already carry the audit's one omission in 94 lines, while the runbook's copy is enforced by nothing. **Accepting it is the second of the three decisions.** Entry criterion 1 requires the series `README.md` to name a path under `rfcs/accepted/` that **exists**, floored at series `069`. Writing that RFC is the architect's next act **if this row is authorized** — deliberately not before, because the row's scope is the owner's to settle first and `0.72.0` is the precedent for what happens when an RFC is written against a scope that is then withdrawn. **What the RFC will have to decide, stated now so authorizing the row is not authorizing an unknown**: (a) **the ANSI rule**, where the architect's recommendation is `with_ansi(std::io::stdout().is_terminal())` — colour when a human is watching, plain when anything else is, which is the behaviour every long-lived server tool converges on, and `IsTerminal` is **already imported** in `main.rs`; its one named cost is that GitHub Actions' own logs lose colour, since stdout is not a terminal there, and that is a price paid by this project's maintainers rather than by any operator. (b) **Whether `NFR-REL-012` needs new normative text or only a widened acceptance** — the architect's reading is **acceptance only**, since the requirement already says an instance MUST *state* its version and a field a documented command cannot find is not stated, which is the same discipline `NFR-A11Y-005` and `NFR-A11Y-010` were widened under rather than renumbered. (c) **Maintain or retire the per-version section**, on the audit's evidence rather than ahead of it.

**State at the cut** — **Three decisions on one day** — the row's authorization, `RFC 027`'s acceptance and the **cut, 2026-12-03** — unusual for this file and recorded as such, with both units built, reviewed and accepted in between. **The one-day gap after `0.73.0` was the recommendation rather than an accident**: `0.73.0` published an instruction — read the `version` field on the startup log line — against a binary in which it did not work, so every uncut day extended a false published claim. **Criterion 2 at the cut: 717 passed, 0 failed** over 46 commands, run **twice** — once when the Rust was final, again in full after the last documentation edit, identical. **Criterion 6 walked the extracted archive in both directions**, which neither the units' evidence nor CI does: redirected, **0** escape-carrying lines with `grep -F "version=0.74.0"` passing unfiltered; under a real pty, **5** and the colour kept. **Criterion 5 found a page the handoffs had not named**: `observability.md` described the log as carrying *"ANSI colour when stderr is a TTY"* — **the wrong stream**, the log being on stdout (measured, 6 lines to 0), under a conditional that did not exist before this release. **Four candidates were re-measured while scoping this row and none survived**, which is why none is in it: the **Pages deployment** (its own harm statement had been true on 2026-11-27 and stopped being true when `DOC-001` landed); the **register's acceptance citations** (**99** citations, **88** distinct identifiers over **53** fields, **0** broken once resolved against the real functions and `cargo metadata`'s 42 test targets — *the guard is absent, the damage is nil*); the **POST-landing residual**, recorded in its own row as narrower than measured and unconfirmed; and **the instructive one** — a *"redacting `Debug`"* item the architect carried **in his own working notes** as a candidate **was not a row in this file and never had been**, the work having existed since `SEC-001 §2`. **A carried note is not a record**, and the only reason it surfaced was checking the list instead of the memory of it. **Six of the architect's own figures were wrong in this round**, every one listed in the candidate's honest section: the `16 of 23` migration aggregate (caught by the dev team), the `5 of 23` it replaced, a count of *stdout* occurrences written in a sentence containing the word, a repair of that sentence that added more occurrences than it counted, **`62 minor versions` which was 64** — measured correctly against `0.72.0` and carried unchanged when the target moved — and **a tally of those errors that was itself wrong twice**. **Every one was a decorative aggregate no decision rested on**, which is the only reason the round cost nothing, and the reason the candidate states the bound of every count it makes. **Deliberately not in this row**: the `external-design.md` guard rules, the register's citation resolver, the flash-role check and the three rules settled 2026-11-26 — **bundling internal rules with a user-facing release was one of the three flaws the `0.72.0` philosophy review found**, and `0.73.0` refused the same bundle for the same reason. **What it deliberately did not fix**: the colour-for-a-person branch is guarded by nothing; the version is still not visible in the interface; the documentation site had not published since 2026-11-18; and there is still no SQLite-to-PostgreSQL converter. ***Compressed at `0.81.0` (`RFC 041 §5`) from 5,620 characters; decisions, findings and the six wrong figures kept, the pre-cut authorization bookkeeping and the proposed next-round sequence dropped as answered.***

**`0.73.0` was cut 2026-12-02 and its row is removed here, per exit criterion 8** — proposed 2026-11-30, **row authorized the same day** and **re-scoped and re-authorized that day**, `RFC 026` **accepted 2026-12-01**, and **cut 2026-12-02** on the owner's approval of the release recommendation. **The instance that cannot say what it is**: `NFR-REL-012` new and `Implemented`, `§10.67` closed. **The newcomer's first ten minutes.** Proposed 2026-11-30 after the owner asked whether the new-user and installation guides are kind and easy enough. **They mostly are, and this row is the measured remainder** — what is good is recorded here so the row is not read as a verdict on the whole: `README.md`'s Quick Start opens *Nothing to install first*, gives three paths, and tells each one what its own first start does; `docs/getting-started/README.md` is **17 lines** and three steps; `configuration.md` leads with *You don't have to write this file yourself*; `build-from-source.md` withdrew its own system-wide symlink advice and says why; and `first-run.md`'s walkthrough carries a screenshot per step. **Four defects, each measured rather than argued.** **(1) `first-run.md`'s first 27 lines address an audience nothing routes there.** All three install options are sent to that page (`getting-started/README.md:10`, `install.md:124`, `docs/README.md:16`), and it opens *With Rust installed* and then a `## Launch` section whose only command is `cargo run --release -p peisear` *from the workspace root*, with *~10 minutes on a cold cache*. **Options A and B have no `cargo`, no workspace root, and a server already running** — `docs/README.md:16` even names the page *build, launch, register*. `build-from-source.md` already carries its own launch section, so this is content in the wrong file, and it is the **first** thing a newcomer reads after succeeding. **(2) `install.md` is less kind than the `README.md` that hands off to it.** The README documents `./peisear` as *asks two quick questions on first run (enter twice for the defaults)*; `install.md`'s Option A shows only the URL, and its *What you'll see* says the server *starts with no configuration required*, never mentioning the prompts — so the deeper guide omits the newcomer's very first interaction. **(3) Nothing tells an installed user which version they are running, and the operations guide requires it.** **Measured on a real binary 2026-11-30**: `--version`, `--help`, `-V` and `-h` each **start a web server and bind a port** — exit 124 under a 6-second timeout in all four cases, still serving — with no help, no version, no error, and no warning that the flag was ignored. The workspace has **0** argument-parsing sites and **0** `CARGO_PKG_VERSION`; `/health` returns `ok`; the startup log prints database and address and no version. Meanwhile `upgrade-runbook.md:181` reads *CHANGELOG entries for each version you skip should be read*, which cannot be done without knowing where you are — and the version survives only in the archive filename, discarded at `tar xzf`. **This is `§10.41`'s class live** — a documented path the shipped artefact cannot satisfy — in the operations guide rather than the install guide, **and it is registered nowhere as a gap**: it appears only inside closed `§10.49` as an aggravating circumstance of a different defect (*there is no way out*), and this file's one other mention is historical `0.58.1` narrative. **(4) Four bare internal references in newcomer pages**, none of them links and none resolvable by a newcomer: `RFC 018`, `§10.48` and `SUP-001` in `install.md`, `RFC 017` in `configuration.md`. **One flow point, smaller than the four**: `install.md`'s PostgreSQL section sits **before** *What you'll see*, so a reader on the happy path scrolls past `--no-default-features`, additive Cargo features and `§10.48` to reach the screenshot of success. **Not measured, and stated as such rather than claimed**: `install.md`'s Option B uses a relative bind mount, `-v ./data:/data`; Docker is not installed on this machine, so whether older Docker versions accept a relative path was **not** verified and this row does not assert it is broken. **What earns the number is (3), the only one of the four in the shipped binary**; 1, 2, 4 and the flow point are documentation repairs that ride with it rather than a release of their own. **Deliberately not in this row**: the three `changelog_scan`/entry-criterion rules, the flash-role check, and instances 14 and 15's scans. Bundling internal rules with a user-facing release was one of the three flaws the `0.72.0` philosophy review found, and *Less is more* applies to a row as much as to a design.

**Governing RFC** — **`RFC 026` — [The instance that cannot say what it is](rfcs/accepted/026-the-instance-that-cannot-say-what-it-is.md)**, proposed and **accepted by the owner 2026-12-01**, without amendment. **Entry criterion 1 is met** — the folder is the source of truth for an RFC's state, and the file is in `rfcs/accepted/`; the series `README.md` under `rfcs/handoffs/071-the-instance-that-cannot-say-what-it-is/` names that path, which is the form the criterion's own machine check will read once written. **Accepting it also confirmed `§6`** (no second container tag, no second archive set, no runtime backend selection) **and authorized `§5`'s fifth item**, the one piece of new scope the RFC carried. It proposes `NFR-REL-012`, opens `§10.67`, resolves the row's one open question rather than handing it up (entry criterion 2: `--help` names `configuration.md` and does not restate it, on `RFC 019`'s stated-once rule), and **decides the database question in `§6`** instead of carrying it. **One item in it is new scope** — `§5`'s fifth, the sentence saying the Option A/B/C choice commits that installation's data to SQLite — **so accepting the RFC is what authorizes that**, which is this row's own re-authorization rule applied to the RFC rather than evaded by it.

**State at the cut** — **Three decisions on three days**, which is this file's own rule working rather than a formality: the row authorized 2026-11-30 (**re-scoped and re-authorized the same day**), `RFC 026` accepted 2026-12-01, **cut 2026-12-02**. **Shipped**: the startup log line carries the version, `--version`/`--help` print and exit without binding a port, an unrecognised argument is refused by name, and five documentation repairs. **Criterion 2 at the cut: 717 passed, 0 failed** over 46 commands, 0 non-zero exits; criterion 6 walked on the extracted archive, one member at the root. **Four reversals, and they are why this row is kept rather than deleted.** **(1) The row's own ranking rule was an invented criterion.** It said *"what earns the number is (3), the only one of the four in the shipped binary"* — the owner's criterion is confusion and clean design, and by it the row had ranked a missing CLI flag above the only onboarding question a user cannot answer without a compiler. **The remedy was aimed at the symptom too**: `--version` reports a binary you still have, while `upgrade-runbook.md:181` needs the version of the instance that is **running** — so the log line is the fix and the flag is convention. Log first, flag second; the row had only the flag. **(2) A PostgreSQL container tag was recommended and then withdrawn**, on four measurements the first recommendation never made: `image.yml` has **no `services:` block**, so `NFR-REL-011` would owe a fifth walked path — service, container run, register, authenticated `/projects`, volume persistence — **forever**, on top of a second ~300-crate build, against Image runs of **6m20s–8m00s** (run wall-clock, not per-step); `scaling.md`'s own stated trigger for the proposal is operator feedback and **none exists**; the realistic PostgreSQL operator **already has data** and there is no converter, so a tag shortens day one for someone with nothing to lose and does nothing for the operator that document is about; and two published tags with different operating models is the one confusion the tag list does not have. **(3) *"The design is still not clean"* was taste wearing the owner's words** — the second invented criterion, one paragraph after the first was corrected. Measured against `RFC 021`, the document that defines *supported*, **all four conditions hold**, including the architect's own falsified hypothesis that `install.md` fails to say which option reaches which backend: it opens in bold with **"Only Option C reaches it"**. CI exercises **35 of 35** `peisear-web` integration targets, derived from `cargo metadata` and compared name-by-name against the postgres job's own selectors. **(4) This row said nothing was owed on `external-design.md`, and that was wrong** — corrected at the cut. Neither unit changed a screen, which is true and not the whole question: that document's `Covers release` field and Appendix C row move **at every cut whether or not anything is amended**. **Found by the dev team's independent re-verification of the release candidate**, following a sentence whose evidence was a grep read through `head -12` where every visible hit was `cli` inside *client* — **a truncated search written up as a total**, this architect's most-recorded failure. **And criterion 5 was claimed in this row, and in the candidate, before it was met.** **What replaced the tag, and it is the row's one piece of new scope**: one sentence in `install.md` saying the Option A/B/C choice **commits that installation's data to SQLite**, because the irreversibility was documented only in the operations guide a newcomer has not read. **A converter (`peisear migrate`) is named here and deliberately not proposed** — it is the thing that would answer the harm, it is real work, and its own trigger is feedback this project has not received. Named so it is not rediscovered. **Both units were sent back once, and the substance of both rounds was evidence rather than product**: the dev team's own port assertion **could not fail** (the pre-`VER-001` binary bound the port and exited 124, and the trailing `curl` passed anyway); `NFR-REL-012`'s first clause was guarded by nothing; and a non-UTF-8 argument **panicked at exit 101** against `cli_action`'s own doc comment. All three closed with a plant against a real binary — `bound=1, code=124` against the genuine pre-fix binary, `bound=0, code=0` against the shipped tree. **Two measurements this row makes and bounds**: the two migration sets are at trigger parity, **11 in each, the same 11 names**, compared by name — **SQL semantics were not compared and this row does not claim they were**; and `34 → 35` integration binaries was corrected in `install.md` and `scaling.md`, with series `058`'s handoff snapshots **left dated**. **One residual, recorded rather than sent back**: nothing automated covers the `args_os()` call site, so reverting that one line would be caught by nothing — one line of product code against a permanent CI case per argument shape, not part of `NFR-REL-012`'s acceptance, and therefore the architect's to fold into a round that already touches `test.yml`. ***Compressed at `0.81.0` (`RFC 041 §5`) from 23,811 characters. What it decided, every reversal, and every measurement a decision rests on are kept; the authorization bookkeeping, the round-by-round review detail and the run IDs are not — those live in the commits, the reviews and `changelog/0.70-0.79.md`'s own `[0.73.0]` section.***

**`0.72.0` was cut 2026-11-28 and its row is removed here, per exit criterion 8** — proposed 2026-11-27, **re-scoped the same day** after the owner's philosophy review withdrew the first scoping entirely (the paragraph below this table is that record), **row authorized 2026-11-28**, and **cut the same day** on the owner's standing approval at exit criterion 7. **The password a user can change**: `FR-AUTH-006` new and `Implemented`, `FR-AUTH-007` new and `Deferred` with three measured prerequisites. **Two rounds, and the second one exists because of the architect's own handoff**: `PWD-001` built the feature; `PWD-002` closed a **measured 16.6 ms** window — two Argon2 operations wide — in which a concurrent `logout` signed the user out of the browser `FR-AUTH-006` promises to keep signed in, because step 5 of the handoff told the implementer to take the generation from *"the value you just wrote"* when the statement produced no such value. `RETURNING session_generation` closed it. **The hold was about the register, not the window**: the requirement would have shipped `Implemented` with a `MUST` measurement contradicted, citing a test that could not show what the citation claimed. **`§10.36` gains instance 14** — the renamed test left the acceptance citation resolving to nothing and CI stayed green at 50/50, because **0 of the 66** identifiers in acceptance fields are checked against the test inventory. Both specifications amended at the cut per `DEC-028`: `SCR-22`'s fifth section with its position argued rather than assumed, `§8`'s route and form, the screen-to-requirement table, and Appendix C in both.

**Governing RFC** — `RFC 025` — [The password a user can change](rfcs/accepted/025-the-password-a-user-can-change.md), accepted 2026-11-27

**State at the cut** — **Shipped.** Three decisions taken separately, on two days, which is this file's own rule working rather than a formality: the RFC's acceptance (2026-11-27), the row's authorization (2026-11-28) and the cut (2026-11-28, on *"the cut is authorized if ready"* — and the architect's answer the first time he was asked was **not ready**, naming `PWD-002` and his own `DEC-028` work as what stood between).

**`0.71.0` was cut 2026-11-27 and its row is removed here, per exit criterion 8** — proposed 2026-11-26, **row authorized the same day**, its **mechanism amended and the amendment authorized** the same day, `RFC 024` **accepted** the same day (entry criterion 1, met for the first time in seven series), and **approved for release 2026-11-27 against `REL-0.71.0`**. **What shipped is what was authorized**, with three things the row did not anticipate, all the architect's and all found at the cut: `external-design.md` was owed its first amendment since `0.62.0` and got four sections of it; that sweep found **two normative rows already wrong** — `§5.3`'s `Role` column and `§3.1`'s flash-region obligation both naming `role="status"` for a carrier no `?flash=` renderer has ever had (`§10.36` instance 11); and the candidate's own criterion-2 evidence row named one of two push-triggered workflows and was read as naming the tree, twice and in opposite directions (`§10.36` instance 12). **The security property was verified four independent ways**: `SES-001`'s own tests, the full 42-command `DEC-007` block (703 passed, 0 failed), the architect's walk replaying this row's own published reproduction against the binary extracted from the release tarball — `/projects` **303**, `/today` **303**, `/api/search` **401**, landing on `/login?flash=…` — and an independent re-verification's walk against a separately built binary. **The row's own scope, kept as the record of how it was scoped:** **The session that cannot be ended.** **`FR-AUTH-003` (P0) says a user MUST be able to end their session, *"after which protected routes are inaccessible with the prior credentials"*. Its status reads `Implemented`. It is not.** Measured 2026-11-26 against a debug build of `cfa45d9`, the `0.70.0` release commit, on `127.0.0.1`: register → `303` with `Set-Cookie: it_session=<231 chars>`; `GET /projects` with that token → **200**; `POST /logout` carrying it → `303` and `Set-Cookie: it_session=; Max-Age=0`; then the **same token replayed** → `/projects` **200**, `/today` **200**, `/api/search` **200**. `logout` (`handlers/auth.rs:121`) builds an empty cookie and removes it from the jar, and that is all it does — **there is no `jti`, no session table, no denylist, nothing server-side to end** (grep over `crates/*/src`: the only `blocklist` hits are two comments in `config.rs` about a configuration value). So the credential stays valid for the rest of `SESSION_TTL_SECS`, which `jwt.rs:28` sets to **7 days**, and neither the user nor the operator has any way to shorten that. **The product has no password change or reset at all** — 0 hits for `password` in the router and 0 in `handlers/settings.rs` — so a user who believes their password is compromised has no action available either. **Why it survived five releases of accessibility sweeps and three of guard-hardening**: the acceptance citation, `logout_clears_session_and_redirects` (`smoke.rs:158`), drives a cookie-jar client — it logs out, then asks for `/projects` **with no cookie**, and asserts a redirect. **It verifies that the client forgot the credential, never that the credential stopped working**, which is `§10.36`'s class in its narrower half, the one `§10.36` instance 9 named at the `0.70.0` cut: a check whose reach is narrower than its name. This makes **four** instances of that half in two days, and the first with a **P0 product defect** behind it rather than a tooling gap. **The second item, same family, same class, one test**: `FR-AUTH-001`'s acceptance has two clauses and **nothing in the repository names the second** — *"no plaintext password is persisted or logged"* has zero matches for `plaintext` across `tests/` and `peisear-auth`. **Measured rather than assumed, and the product is clean**: registering with a distinctive marker password under `RUST_LOG=debug`, that string appears **0 times** in the SQLite file, 0 times in the log and 0 times anywhere under the data directory, and the ≥ 8-character rule holds (7 characters → `400`, 8 → `303`). **True, and evidenced by nobody** — which is the distinction worth shipping a test for, not a fix. **What the fix costs, measured rather than estimated, because this decides the design.** `AuthUser` (`extractors.rs:60`) **already reads the user row on every request**, with a comment saying exactly why — *"so deleted or altered accounts are immediately invalidated rather than waiting for the JWT to expire"* — so the project already bought a per-request read for this very purpose. Census by handler signature across `handlers/*.rs`: **33 take `AuthUser` only, 29 take both, 10 take `Requester` only, 10 take neither** (public). So **62 of the 72 authenticated handlers already make a read of that row** — but that only makes the check free if the check lives *inside* `AuthUser`, and it must not: it belongs in `verified_requester_id` (`extractors.rs:22`), the single function all five extractors funnel through and the one `PRIV-002`/`DEC-058`'s unforgeability already rests on, so that a sixth extractor written next year cannot go around it. **Put it there, hand that row to `AuthUser` in place of its own second `find_by_id`, and memoise it in `parts.extensions` for the 29 handlers that extract both** (which already decode the JWT twice today), and the per-request arithmetic is: 33 unchanged at one read, 29 unchanged at one, **ten going from none to one**, ten public routes untouched. The ten, named, because they are the whole cost: `notification_preferences::{save_preferences,silence_all}`, `notifications::{resume,email_opt_in,mark_read,mark_all_read}`, `settings::{insert_capacity,update_capacity,delete_capacity,close_capacity}`. **Every one of the ten mutates the requester's own personal data**, which is precisely where a revoked session must not be honoured, so the ten are the argument for the check rather than against it. **What is traded is `Requester`'s documented no-I/O property, not its safety property**: `PRIV-002`/`DEC-058` makes `RequesterId` unforgeable because only `jwt::verify` can construct one, and adding a revocation read does not touch that; the doc comment's *"no DB round-trip, unlike `AuthUser`"* is a performance note, and it stops being true for those ten. **The mechanism, amended 2026-11-26 after the owner asked for the three open decisions to be reviewed against his philosophy — and the review changed it**: a single `users` column holding a **session generation**, `INTEGER NOT NULL DEFAULT 0`, advanced by `logout`; the generation the token was issued under travels in `Claims` (read with `#[serde(default)]`, so tokens minted by `0.70.0` keep working instead of logging every user out at upgrade); a request whose generation differs from the row's is refused. **Nothing is compared but two integers.** **What was withdrawn, and why it matters more than the field it saved**: the first recommendation reused the token's `iat` against a stored instant — no new claim, which read as the smaller change. `iat` is whole seconds (`jwt.rs:71`), and **this project has already paid a migration for exactly that comparison**: `0021_updated_at_millisecond_precision.sql` exists because SQLite's whole-second `CURRENT_TIMESTAMP` left *"two writes to the same row inside one second"* admitting a stale optimistic-lock token, red-then-green against `optimistic_lock.rs`'s `issue_edited_twice_in_the_same_second_with_the_same_token_must_409`. Reused here it gives a choice of three defects: a replay inside the logout's own second admitted; or, compared finer, **a user who logs out and immediately logs back in refused and sent back to the login page** — the owner's second sentence broken by the fix; or either way, an NTP step backwards refusing new credentials for the length of the step. **A counter has no resolution, no timezone, no `DATETIME`-versus-`TIMESTAMPTZ` difference between the two backends, and no boundary to test.** One column, one migration, no new table, nothing to prune — **zero continuous maintenance**, which is the owner's stated axis, and one fewer thing that can be wrong, which is ahead of it. The alternative, a `sessions` table keyed by a `jti`, buys per-device revocation and costs a growing table that must be swept forever, **for a precision the product has no way to express**: there is one Log out button and no device list. **Its UX consequence must be stated in the product's own words rather than discovered**: pressing Log out ends that user's sessions everywhere. For a self-hosted tracker that is both the safer default and the less surprising one — the surprising behaviour is the current one, where logging out leaves you logged in on the machine you walked away from. **And it does not foreclose the table**: a generation check and a later per-device `jti` compose, so the cheap mechanism now is not a decision against the precise one later. **`jwt`'s own module boundary moves by exactly one field, deliberately.** `Claims` is private and its doc comment records that nothing outside ever read anything but `.sub`; revocation needs the generation, so `verify` returns one more value — a value, not the struct, keeping `DEC-058`'s shape. **And the product must say what it does, in two places, not one**: on the Log out control (*it ends your sessions everywhere*) and **on the other device**, which today gets a bare `303` to `/login` with nothing to distinguish a revocation from an expiry or from never having signed in — `login_page` already takes `?flash=` (`auth.rs:26`) and `one_encoder_scan` already governs how copy reaches it, so this is wording and a redirect target, not machinery. **No new `FR`/`NFR` number is spent**: `FR-AUTH-003`'s normative text already requires this, so what widens is its **acceptance**, which is the same discipline as `NFR-A11Y-005`'s four widenings and `NFR-A11Y-010`'s two. **`§10.66` opens** (the gap, and `FR-AUTH-003` recorded `Divergent` until it closes — exit criterion 3 requires the entry for exactly that), and **`§10.36` gains instance 10**, the cause rather than the defect. **The 7-day TTL stays and the row says so on purpose**: without revocation it was the exposure, with revocation it is a policy, and changing both in one release would make neither measurable. **Deliberately not in this row**: password change and reset, e-mail verification, a device or session list, an operator revocation command, and any `sui-id`/OIDC delegation — each is new user-facing scope the owner has not asked for, and the first two need an e-mail flow this release would have to invent. R1 of `sui-id`'s own RP contract asks an embedder for exactly this revocation property, so the work is not wasted if that question ever reopens, but **this row is peisear's own defect and is scoped as such, not as preparation for an upstream that is not scheduled**. **Trigger**: the rule's second one — a defect in the shipped product, measured rather than argued, and the first one this project has found against a **P0**

**Governing RFC** — —

**State at the cut** — **No number assigned — awaiting new user-facing scope from the owner, or a defect in the shipped product**


**`0.70.0` was cut 2026-11-26 and its row is removed here, per exit criterion 8** — proposed 2026-11-25, authorized the same day, **revised and re-authorized 2026-11-26** after the owner asked for the architect's own scope to be reviewed against his philosophy, approved for release 2026-11-26 against `REL-0.70.0`. **What it decided is worth carrying even though its row is not.** `contrast-gate.mjs` renders **24 pages × 5 widths = 120 cells** of the product's own fixture, paints each background layer and then the foreground on a 1×1 canvas, and **reads the pixel back** — so the *renderer* performs every colour conversion and composite, which is the only route of four that works. It examined **4,813** text-bearing elements and **217** elements in the families `0.68.0` repaired, **focused every one of them**, and finished with **0 unacknowledged failures and 0 unpaintable** in about 16 seconds. **It found one real defect that no source mechanism can see**: `join-item btn btn-sm btn-active btn-primary`, the selected segment of a project's board/list control, at **3.87:1** against 4.5 — opaque text on an opaque fill, two tokens applied by two different rules, while `contrast_scan` was 8/8 on that same tree. **The repair removes a class rather than adding a colour**: `btn-active` darkens `btn-primary` toward black while its own foreground token is already near-black, so dropping it restores the highlighted-tab look the product already uses elsewhere, at **4.83:1**. **The gate's hardest requirements come from the architect's own failures, not his success** — three prototypes each returned a confident wrong answer: `examined=0, failures=0` from a regex colour parser that matched nothing (*which reads exactly like the product passes*), then **1,906 of 1,906** because Chrome round-trips `oklch()` through canvas `fillStyle` unchanged, then the pixel route. So the gate asserts **its own population floor, `unpaintable == 0`, a known-good control pair, and treats a 0% or 100% failure rate as an error in itself**, and each of the four was planted and watched failing. **The two checks now have a stated authority rule**: when the rendered check and a source mechanism disagree, the rendered one governs, written into `NFR-A11Y-005` rather than left to whoever reads the two outputs — and the exclusion list both of them read has **one home**, `browser-checks/contrast-exclusions.json`, instead of two copies. **`NFR-A11Y-005` and `NFR-A11Y-010` were widened a fourth and a second time rather than given siblings**, `§10.65` opened and closed, and **no new register number was spent**. **And the scope was wrong when the owner authorized it, and he caught it by asking rather than by reading**: *"review them carefully with my fundamental philosophy"* found three flaws, all in the architect's shape rather than in his measurement — a fifth source mechanism with a sixth piece of machinery to police a two-entry list, **no stated answer to which check is right when two disagree**, and a text/non-text split that paid for one browser harness twice. **What shipped is one round instead of three.** **Two of the architect's own predictions were wrong again and both were caught by measuring before either reached a document**: a checked `.checkbox`'s fill, predicted at about 4.2:1 and measured at **17.21:1**, and which doc links rustdoc would flag. That second one leaves a new candidate below — **CI's `rustdoc-links` job cannot see private items' doc links, and two are broken on the tree**. **The previous cut's record follows, on the same footing**: **`0.69.0` was cut 2026-11-25 and its row is removed here, per exit criterion 8** — proposed, authorized and approved for release the same day, against `REL-0.69.0`. **What it decided is worth carrying even though its row is not.** `disclosure-marker-gate.mjs` guards thirteen `<summary>` controls' own marker and 44×44 target — properties `touch_target_scan` cannot see — and **`git log -S` found no commit that had ever wired it**, while two source comments, five register passages and eight handoffs cited it as a required re-run. It now runs in CI and passes on the runner, with a guard whose population is deliberately **not** a `*-gate.mjs` glob, because `undo-mousedown-trap.mjs` is a wired gate that does not match one. `image.yml` gained an **anonymous** post-publish pullability check, since a push log proves a push and not that a stranger can pull. `§0.6` now states the register's own reading rule — **an entry's last `*Status*:` line governs**, which `spec_scan` had implemented by `rfind` for releases and no sentence had ever said — the three real multi-status entries mark their earlier line inline, and `§10.64` opened and closed. **And the architect was wrong four times in one release, three of them in this file.** He reported eight registry tags (there are eighteen; his command ended `jq '.tags[-8:]'` and he read his own slice as the list), `NFR-REL-010` as `Divergent` (its governing status read `Implemented` throughout; his parser took the **first** `*Status*:` line), eight statuses asserting an absence (**one**), and `NFR-CMP-007` as carrying seven status lines (**one**; its span ends at a `##` heading his regex ignored). **`rule_b` was green the whole time** — the project's own checker was stating the right value while the proposal was written over it. **Two of the release's three rounds exist only because of those errors, and all three were things the project needed.** `§10.64` names all four instances, the architect's own shell included, because the pattern is the finding: reading the shape of one's own output as the shape of the world. **This row's standing rule is unchanged** and the candidate list below is what `0.69.0`'s own proposal was chosen from. **The previous cut's record follows, on the same footing**: **`0.68.0` was cut 2026-11-24 and its row removed here per the same criterion** — proposed 2026-11-23, authorized and approved for release 2026-11-24, against `REL-0.68.0`. A shipped release is history, and its record is `changelog/0.60-0.69.md`'s own `[0.68.0]` section and both specifications' Appendix C baseline rows, not this table. **What it decided is worth carrying even though its row is not**: three releases had taught the contrast check to read *text* colour, and **WCAG 1.4.11 governs the rest** — **67 focus rings and 70 control boundaries all drew at `base-content/20`, 1.52:1 against 3:1**, so a keyboard reader could not see where they were and, on a card, a line at one and a half to one was the only thing saying a field existed. Rings raised to **full `base-content`** (17.21:1), boundaries to **`/70`** (6.42:1 / 5.24:1), **both tiers the product already had**. `contrast_scan` gained a **fourth mechanism**, planted twice and watched failing both ways, which **deliberately does not compute ratios** — and **every one of its four parts exists because a colour escaped a guard whose requirement's words covered it** (`§10.63` carries that table). **`NFR-A11Y-010` was widened rather than duplicated**: it had named *"the boundaries of interactive controls"* since `0.42.0` and had only ever been measured for chart series. **Two of the architect's own instructions in this series were load-bearing and wrong** — a `/50` tier that reads **2.73:1** because a border composites over the control's own fill, and a recommended new requirement that already existed — **the first of his errors in four series that would have changed what shipped**, both caught by a round reading the thing itself rather than the sentence handed to it. And the `rfcs/` citation count that reddened `main` three times at `0.67.0` now shares `docs_scan` rule 5's own exclusion and asserts zero. **This row's standing rule is unchanged** and the candidate list below is what `0.68.0`'s own proposal was chosen from; **its trigger is the rule's second one — a defect in the shipped product**, measured rather than argued, and the first one this project has found against a **non-text** criterion. **`0.67.0` was cut 2026-11-23 and its row is removed here, per exit criterion 8** — proposed 2026-11-22, authorized 2026-11-23 (**the row**), approved for release the same day against `REL-0.67.0` (**the cut**). A shipped release is history, and its record is `changelog/0.60-0.69.md`'s own `[0.67.0]` section and both specifications' Appendix C baseline rows, not this table. **What it decided is worth carrying even though its row is not**: `0.66.0` taught the contrast check to read all four of the theme's colour families, **and it reads only the classes a component writes** — so **eighteen shipped sites** took their colour from the served stylesheets instead and nothing could see them: seventeen placeholders at **2.54:1** and the account menu's own e-mail line at **1.85:1**, the worst text in the product, where two fades multiplied. **Eight table headers at 4.53:1 were re-floored with them** — a pass by 0.03 on the `/60` tier this requirement itself rejected; *the row as authorized claimed they failed outright, and the round measured otherwise.* **Every repair removes or re-floors a colour and none adds one**; the theme is untouched because those same tokens are what make 37 `btn-primary` sites and every solid badge pass. `contrast_scan` gained a **third mechanism** — sheet-applied colours, each acknowledged with what beats it or exempt with its reason — **planted twice and watched failing both ways**, and a tenth below-floor rule nobody had named (`input::-moz-placeholder`) was found by enumerating the sheets rather than trusting the three families the row was scoped on, and fixed although this environment cannot render it. **And three red `main`s on the way, all the architect's**, all in one counted population over `rfcs/`: the first unwatched, the second caught by the watcher, the third caused by the sentence explaining the second. The content was never affected; the structural cause is the candidate recorded below. **This row's standing rule is unchanged** and the candidate list below is what `0.67.0`'s own proposal was chosen from; **its trigger is the rule's second one — a defect in the shipped product**, measured rather than argued, and the second instance in two releases of the same class one layer down. **`0.66.0` was cut 2026-11-22 and its row is removed here, per exit criterion 8** — proposed and authorized 2026-11-21 on the owner's own instruction to scope it (**the row**), approved for release the next day against `REL-0.66.0` (**the cut**). A shipped release is history, and its record is `changelog/0.60-0.69.md`'s own `[0.66.0]` section and both specifications' Appendix C baseline rows, not this table. **What it decided is worth carrying even though its row is not**: **fifteen shipped sites rendered text below WCAG AA while `NFR-A11Y-005` (P1) stood recorded `Met`** — every destructive action in the product among them — because that entry's acceptance check read **one** of the four colour families the shipped theme defines, and its own closing sentence (*"the theme's own tokens were never the problem"*) was true of `base-content` and read as true of all of them. **All fifteen were repaired by removing a colour rather than adding one**, the theme left untouched because those same tokens are what make 37 `btn-primary` sites and every solid badge pass, and **the one red that passes was left exactly where it was**: the confirm button on the step that deletes, 6.83:1. `contrast_scan` now reads all four families with three exclusions held **by exact class value and by exact count**, both guards planted and watched failing, **and both plants re-run independently at the candidate**. **Five of the architect's own figures or instructions were corrected by the rounds** — a ratio asserted against the wrong background, an after-figure that ignored ambient opacity, a hover measurement this environment cannot produce, *thirteen* repairs where the total is fifteen, and a stale `DEC-007` figure his own review had let through — **and two more he caught in the cut's own sweep**, including two invented section numbers in a specification header. **This row's standing rule is unchanged** and the candidate list below is what `0.66.0`'s own proposal was chosen from; this row's standing rule is unchanged, and **`0.66.0`'s own trigger is the rule's second one — a defect in the shipped product**, measured rather than argued. **`0.65.0` was cut 2026-11-21 and its row is removed here, per exit criterion 8** — proposed and authorized 2026-11-18 on the owner's own instruction to scope it (**the row**), approved for release 2026-11-21 against `REL-0.65.0` (**the cut**, a separate decision, three days later). A shipped release is history and its record is `changelog/0.60-0.69.md`'s own `[0.65.0]` section and both specifications' Appendix C baseline rows, not this table. **What it decided is worth carrying even though its row is not**: series `063` read the five screens `0.64.0` left, raised **30 of 47** in-scope sites, left **17** with a stated reason each, and **wrote no type rule** — `§10.60` stayed closed through four rounds that each had the standing to reopen it. Its own finding was that **`0.64.0` created the split it closes**: measured against that tag, the hint class had been uniform until three screens were read and seven were not, so the inconsistency was authored rather than inherited. Two sets with no counterpart elsewhere in the product (eight stat captions, five chart captions) were **decided as sets and recorded**, reopened only if another screen grows the same pattern. **Six recorded reasons in the series were wrong and corrected in place, three of them the architect's**, and the cut's own `DEC-028` sweep found three more in the two specifications' own headers and change history — all three the architect's, now `§10.36` instance 8, including three releases of Appendix C rows that **were not rows**, placed above their own table header and rendered as paragraph text in the published book. **This row's standing rule is unchanged** and the candidate list below is what `0.65.0`'s own proposal was chosen from. Otherwise: **No release number is assigned (`0.64.0` was cut 2026-11-18 and its row removed per exit criterion 8; `0.63.0` the same, 2026-11-15), by the architect's recommendation of 2026-11-03 which the owner accepted the same day** — *it held for four days, was resolved by the `0.61.0` row (authorized 2026-11-07, cut 2026-11-10, removed from this table by exit criterion 8), applied again from `0.62.0` on, and was resolved a second time by the `0.63.0` row — three defects in the shipped product, which is the rule's own second trigger rather than its first*: the next number waits for something an installed user would notice — new user-facing scope from the owner, or a defect in the shipped product. Every **P1** requirement is Met or Implemented except `NFR-REL-004`, whose gap is §9.4's evidence limitation, so the user-facing obligations written down are discharged and a further one is the owner's to set. **This is a stated position, not an empty table.** **Outside this table, and deliberately**: `rfcs/handoffs/054-the-front-door/` was authorized with **no release number** and **closed 2026-11-03, three rounds against one scoped** — each of the last two found by the round before it, `QS-001` absorbed by `0.60.0`'s own sweep and `QS-002`/`QS-003` sitting under `[Unreleased]` for whichever release is cut next — `README.md` on `main` is what GitHub serves the moment it merges, so the Quick Start fix does not wait for a cut and does not get one of its own. It lands under `[Unreleased]` and whichever release is cut next picks it up in its own `DEC-028` sweep. Raised by the owner 2026-10-31: the Quick Start offered two paths and both needed Rust, while `install.md` had offered two toolchain-free ones since `0.53.0`. **`056`'s three rounds (closed), `057`'s two, the `spec_scan` baseline rule, the changelog section-date check and the link check outside the book carry no release number**, on `054`'s own precedent of 2026-10-31: they are internal, `main` is what a reader gets, so they land under `[Unreleased]` and whichever release is cut next picks them up in its own `DEC-028` sweep. They are candidates for *work*, not for a *number*. Remaining candidates, in no order: **nothing checks a release tag's own message, and the documented shape has been unmet for two releases — both the architect's** — `changelog-and-releases.md` §*The tag carries the link* requires the subject `peisear X.Y.Z`, a blank line and `Release notes: https://github.com/nabbisen/peisear/blob/X.Y.Z/CHANGELOG.md`, **pinned to the tag so it survives a `DEC-055` archive move**. Measured across all tags 2026-11-26: **`0.68.0` and `0.69.0` have empty bodies** — no pointer at all, the rule simply not followed at either cut — and `0.61.0`/`0.62.0` carry a different shape (*"Full section: CHANGELOG.md [0.61.0]."*, a path and not a pinned URL). Every tag from `0.40.0` to `0.67.0` except those four is correct, so this is a regression and not an unimplemented rule. **They are not rewritten**, on that document's own rule: the crates are published, and `0.40.0`'s force-pushed message is the recorded precedent for why rewriting one is *"not something to do on purpose"*. **`0.70.0`'s own tag is written to the documented shape**, and the gap is that the only reader of the rule is whoever remembers it — `changelog_scan` already shells out to `git tag` for its rule 7, so reading each tag's message is the same call it already makes, and the class is `§10.36`'s: a rule whose evidence is a person following it. **Note the dependency**: the link is pinned to the tag precisely so that an archive move cannot break it, which is the candidate below one layer down; **a relative link inside a changelog section breaks when `DEC-055` moves that section into an archive, and nothing checks it** — the link was written to resolve from `CHANGELOG.md` at the repository root, and the archive sits one directory deeper. **Re-measured across all seven archives 2026-11-26, and the first figure was wrong**: the candidate read *four broken in `changelog/0.60-0.69.md`* and *three in `changelog/0.50-0.59.md`* — **seven** — because it looked only at the two newest archives. **The real count is 17, and the shape matters more than the count.** Of 24 relative links under `changelog/`, **7 are each archive's own `../CHANGELOG.md` back-link**, written in place by the header template and fine — and **every one of the other 17, each of them moved text, is dead**. Twelve resolve from the repository root but not from `changelog/` (five in `0.10-0.19.md` to `docs/operations/*`, three in `0.50-0.59.md`, four in `0.60-0.69.md`), and **five resolve from nowhere at all**: `docs/spec/peisear-feature-spec-v2.1.md`, cited five times in `0.10-0.19.md`, a path `git log --all` shows **this repository has never contained** — those were dead the day they were written, which no move can explain. **So the move breaks 100% of the relative links it carries**: not drift, deterministic. **`changelog_scan` rule 4 checks that every link in `CHANGELOG.md` resolves and does not check an archive's links at all**, and rule 5 only reports a *fragment* that no longer exists in a changelog file, so a path that resolves nowhere passes both. **Settled by the owner 2026-11-26, and not by narrowing *verbatim*, which was the architect's first recommendation and is withdrawn**: what is wrong is not the sentence but **location-dependent paths in a document that moves**. The rule is that **a link in a changelog file is either a sibling under `changelog/` or an absolute URL pinned to a tag** — the same reasoning the tag-message rule above already uses, *pinned to the tag so it survives a `DEC-055` archive move* — after which *verbatim* and *written once* both hold literally and permanently, and no future rollover can break anything. **One-time repair**: the twelve pinned to the tag of the release whose entry cites them (a historical record should cite the tree it describes), the five de-linked to plain text with the citation kept, since a path that never existed cannot be pinned. **`DEC-055` gains exactly one sentence** — an archive may be corrected only to make a link resolve or to remove one that never could, and that commit's diff shows nothing but link targets. **Then rule 4 widens to archives**, which closes this class for good and is checkable offline: `changelog_scan` already shells out to `git tag`, so a pinned URL's version can be verified against a real tag without the network. **CI's `rustdoc-links` job cannot see private items' doc links** — `test.yml:91` runs `cargo doc --workspace --no-deps --keep-going`, which renders the **public** half of the workspace, so a doc comment written **on a private item** is never rendered and its links are never resolved — and **two are genuinely broken on the tree today**, one on a private `static` (`static_assets.rs:41`) and one on a private `fn` (`calendar.rs:128`): `crate::static_js_scan` and `super::super::handlers::issues::parse_planned_datetime`. Found 2026-11-26 while reviewing `SWP-001`, by the architect predicting rustdoc would flag two stale references it replaced and then measuring that it does not. **Pre-existing and not that round's**, and the class is `§10.36`'s in a new place — **a gate whose reach is narrower than its name**: it is named for doc links and checks the public half of them. The widening is one flag, `--document-private-items`, and the decision is what the widened job then reports across the whole workspace, which nobody has measured. **It is not the lint that job already un-denies on purpose**: `rustdoc::private_intra_doc_links` covers a *public* comment pointing at a private item, which eight comments here do deliberately, and the job's own header says so. This is the other direction, and nothing covers it; **a size change propagates into arithmetic written in comments and into literal class strings held inside checks, and nothing reads either** — `0.64.0`'s own finding, and the one thing that recurred in all three of its rounds. **Measured again 2026-11-18 while scoping `0.65.0`, and this entry was wrong twice over.** It said *four* `<summary>` touch-target sums and listed *five* locations; and of those five, three (`me.rs:347`, `me.rs:409`, `issues.rs:385` — the lines `me.rs:332`, `me.rs:373` and `issues.rs:350` have since moved) were re-derived to `text-sm` at `0.64.0` and are correct today. **Two stale sums remain, both in `sprints.rs`** (`436`, `983`), both still keyed to `text-xs`. It also named the wrong mechanism: **the 44 px floor is not held by the arithmetic at all** — `grow_summary()` composes `TOUCH_TARGET` (`min-h-11 min-w-11` = `2.75rem` = 44 px) and `alignment_scan` enforces that every real `<summary>` reaches that one helper, one bare `<summary>` excepted by its exact literal tag (`issues.rs:650`). So this is not `061`'s principle left unfinished: **the property is already true by construction**, and what goes stale is prose. What is left is **two comments to correct, one real coupling to delete** (`overflow-gate.mjs:538`, which quotes `text-sm font-medium` after `0.64.0` moved it, a class now matching seven sites in `issues.rs`; the fix is a named hook on `issues.rs:717`, not a new scan), and one `min-h-[2rem]` (`projects.rs:97`) whose expired reason is already recorded in its own comment. **All three are inside `0.65.0`'s proposed row**, so this ceases to be a standing candidate if that row is authorized; **the `xs` control tier** — **18** `btn-xs` render sites and **2** `select-xs` remain while `input-xs` is **0**. *This entry read **19** and **3**, and re-measuring at 2026-11-26 shows those two figures were **not decay but wrong when written**: the same command (`grep -rn` over `components/`, comment-only lines excluded) returns 18 and 2 both at `HEAD` and at `f8be759`, `LBL-001`'s own commit, and `git log -S` finds no commit between that removed one of either. `input-xs` genuinely moved, 5 → 0, exactly as recorded. **A source comment in `settings.rs` still asserts `btn-xs` has 19 render sites**, and another beside it asserts 3 — which is `0.64.0`'s own standing finding, arithmetic written in comments that nothing reads, caught here by the figure it got wrong* (`LBL-001`, 2026-11-18, which raised the five `settings.rs` inputs as clusters and left the buttons beside them at 12 px, with the reason stated in both cards rather than left implicit). Raising the tier is a product-wide control-density decision across screens series `063` does not read, so **it is deliberately not that series'**; a set is decided once, after the screens are read; **a counted population over `rfcs/` that every handoff moves** — `spec_scan`'s `rfcs_citations_to_the_four_numbers_are_counted_not_enforced` counts citations of four dangling register numbers across `rfcs/`, **including `rfcs/handoffs/`**, while `docs_scan` rule 5 excludes that directory by name as *execution records, not documentation*. So a handoff or release candidate that mentions one of those four numbers moves a counted population and turns CI red: **it happened twice in two commits at `0.67.0`, both the architect's** (`PLC-003`'s own handoff and then the release candidate, each citing `§10.23` for the same historical fact). Each time the honest fix was to re-derive the population by hand and move the number with its reason — which is what the test's own message asks for — but **the recurrence is structural, not careless**: whether this count should share rule 5's own exclusion is a decision rather than a cleanup. Small, and the cost is a red `main` each time someone writes a document; **nine links with no underline at rest** — `link link-hover` removes the underline and shows it on hover, so those links are distinguished from their surroundings by position alone until pointed at (`teams.rs:512`, `sprints.rs:1129`, `search.rs:183`/`:192`, `issues.rs:762` and four more). Found 2026-11-21 while measuring `0.66.0`'s own links, and **deliberately not in that series**: it is a use-of-colour and affordance question rather than a contrast one, and **WCAG F73 only bites for a link inside a block of text** — several of these are standalone card titles and pagination controls, where it does not apply. The work is to read each one in place and decide per site, which is a set, not a sweep; **the two spellings of a faded foreground** — `text-base-content/70` at **149** render sites against bare `opacity-70` at **22**, measured in `components/` 2026-11-18. `NFR-A11Y-005`'s guard reads the first and **cannot read the second at all**, so a measured-once `opacity` site is unchecked at the next change — `§10.60` moved all four of its own sites to the guarded spelling on measured evidence that the two composite identically at single nesting depth, and `LBL-001` round 2 moves six more. **The remaining sixteen are a set, not a sweep**, and they now carry **two** conditions per site rather than one. The first is `§10.60`'s single-level check (bare `opacity` fades an element *and its subtree*; the `/70` colour fades text only). **The second was measured 2026-11-21 by `SIZE-003` and corrects a sentence three rounds and both architect handoffs had carried forward as general**: does the element's colour come from a **component token**? At `settings.rs:81` it did — `alert-warning` sets its own `--wac` foreground — and the spellings were **not** equivalent there: bare `opacity-80` measured **9.01:1** against `text-base-content/80`'s **6.61:1**, a 2.4-point drop and a hue change, both still clearing AA. **That conversion was reverted** and the exception recorded at the site. So where a component token supplies the colour, the guarded spelling is a **colour change, not a spelling change**, and it has to be argued on appearance and contrast rather than waved through as equivalent; **the two boundaries `0.63.0`'s own guards name in `§10.59` and `§10.55`** — a count-bearing field that only `counted()` can render, which would close the agreement class by construction rather than by a check that sees two words past the number, and an ancestor/descendant exclusion in the occlusion gate for the day the site header first nests one interactive control inside another; both are small, neither is urgent, and both are written into the closed entries so a later release meets them as decisions rather than as oversights; **`QS-002`** — the `docs_scan` rule that would enforce `NFR-REL-007`'s new clause (the Quick Start must offer a toolchain-free path, said in the line that introduces any path that needs one); written and open, and `0.60.0` ships without it, the clause enforced by a reader rather than a check for one release (`§10.36`'s class); **`SMTP_TLS_MODE`'s seven spellings for two modes** — `implicit`/`implicit_tls`/`smtps`/`tls` and `starttls`/`start_tls`/`submission`, found reviewing `CFG-002`; the variable was documented for the first time at 0.59.0 naming only `implicit` and `starttls`, so five are undocumented and were never promised. Not narrowed in 0.60.0, on `RFC 022` §5's own constraint that a set keeps accepting what works today — breaking a working deployment in the refusing direction is worse than the untidiness. Deprecating five aliases is a decision with its own release, and it is untidiness with a compatibility cost rather than a defect, so no register entry; **`§10.32`** — `BROWSER-001` sweeps nineteen pages at five widths and its fixture cannot render four branches those pages contain (a completed sprint with no issues, a team with no projects, no assignee badge, no calendar blocks); three of the four hid real overflows, one of them 441 px on a 1280 px desktop, and each was found by changing the fixture for another reason rather than by looking, so the gate reported green cells for eleven releases on a page it could not have failed on; **`§10.51`** — **closed at `0.60.0`**, `SMTP_PORT` and `SMTP_TLS_MODE` no longer discard a malformed value silently, guarded against reintroduction by `docs_scan` rule 8; `RUST_LOG`, fixed by the same release but not guarded the same way, recorded in that entry's own closing note rather than carried here as open; **a `spec_scan` rule reading both specifications' headers and both Appendix C baseline markers against the version being cut** — `§10.36` instance 7, which went three releases undetected because the evidence of a `DEC-028` sweep is a document edit and no edit reads the same as a sweep that found nothing to edit; **no clippy step under any feature combination** — **CLOSED, and this entry was stale when `0.70.0` shipped carrying it.** It read: *"`test.yml:39` is the only clippy invocation and it runs default features, so clippy's own lints never reach the `postgres`-only code paths … and two lines to fix"*. Measured 2026-11-26 while scoping `0.71.0`: **`test.yml` holds three clippy invocations**, and the one this candidate asked for exists — `test.yml:1063`, `cargo clippy --workspace --all-targets --no-default-features --features postgres -- -D warnings`, landed by `DIA-004` inside the postgres job, with a comment saying in so many words that it is the only invocation that compiles those bodies. The third is `test.yml:65`, `clippy-windows`. **Removed rather than carried**, and the lapse is the architect's: nothing re-read this line for the releases between; **a `changelog_scan` rule comparing a released version's section date to its own tag's date** — `0.60.0` is the first release whose two disagree (section 2026-11-01, tag 2026-11-03, because the owner's approval came two days after the candidate was written and the architect did not re-date the heading before tagging); the scan already reads real `git tag`s for its "every released version has a section" rule, so the date comparison is the same read, and `docs/development/changelog-and-releases.md` now carries the rule by hand and names it unchecked; **the status census** — every `*Status*` clause in `requirements.md` that asserts an absence, checked against the runner rather than read; raised by four corrections in two days (`§10.34` instances 8, 9 and 10, plus the inverse recorded in `FR-API-006`), three of them found by hand while measuring a release proposal and one of them a **P1**. Bounded and checkable: the population is one file's status lines, the oracle is `cargo test --list` and the suite itself, and the output is a correction or a confirmation per clause. **This is the one piece of the withdrawn `0.61.0` that survived both reviews**, and it is internal; **a filed defect left unscheduled is this entry's own warning** — `§10.16` filed `FR-PLAN-004` correctly in 0.40.0, called the fix unscheduled, and the entry then read as a mandatory thing outstanding for twenty-two releases and was twice carried as candidate release work on that reading; **nothing checks a relative link outside the book** — `mdbook-linkcheck2` runs over `docs/` via `docs/book.toml`, and `README.md`, `ROADMAP.md`, `CHANGELOG.md` and `TERMS_OF_USE.md` are not in `docs/SUMMARY.md`, so their links have never been checked by anything. Measured 2026-11-03 across all four files (relative, non-anchor targets only): **one dead link, and it was `ROADMAP.md`'s link to the `SPEC` document the whole Near-term section is built on** — a path that never existed here, because `SPEC` is provenance held outside the repository. Fixed in place; the check that would have caught it is four files added to a linkcheck step, and `054` is the precedent for treating the front door as read by strangers; **`cp .env.example .env` is documented on two pages and nothing exercises it automatically** — found verifying `QS-003`, which added the second page. `.github/workflows/env-example-walk.yml` genuinely asserts the documented copy-and-run path (non-zero exit if it does not reach a listening server, since `0.53.0` round 2), but it is **`on: workflow_dispatch:` only, with a required `ref`**, and its entire history is **three manual dispatches, the last 2026-10-16** — before `0.57.0`, `0.58.x`, `0.59.0` and `0.60.0`. So the project's own tooling cannot read `.env.example` by the owner's permission rule, and the one job that walks it has not run in four releases: **the command is asserted by a gate that is not running**, which is `§10.36`'s class in a new place — not a check that examines nothing, but a check that examines nothing *because nobody triggered it*. `§10.40` describes the job accurately; **the architect's `QS-003` handoff said it ran on every push, and that was corrected in place.** The fix is a trigger, not a new job — a `push` on paths touching `.env.example` or the two pages that document it, or a schedule — and the reason it is a decision rather than two lines is that `NFR-REL-011` deliberately excludes this reader, so widening what runs automatically touches a scope that entry already settled. **Corrected 2026-11-18: this candidate was stale when it was last carried, and is now closed.** `WLK-001` landed exactly that trigger — `push`, scoped to the paths that can break it, with the workflow's own header recording that it does not widen `NFR-REL-011` — and the walk has run on `main` since, most recently run `43006627465` on 2026-11-11, **green**. It is removed from this list rather than carried; **`spec_scan` rule 3's plant is anchored on a hardcoded sentence from `requirements.md`**, and statuses are the most-amended lines in that document — the architect's own `FR-NAV-001` amendment invalidated it within a day of its landing. **It failed loudly and by name** (`the plant's own anchor must be unique in the real file`, `left: 0`), which is `REQ-006` `§3`'s property working, so this is a maintenance cost rather than a hole: re-anchoring is two lines. Deriving the anchor from the document instead of quoting it would end the recurrence; two lines against a few, and not urgent while the failure is this legible; the `file:line` citation convention (37 occurrences, the class demonstrated twice during 0.57.0); an attended start unproven on Windows; and `§10.50` — **whose statement here was stale and is corrected 2026-11-26**: it read *"no CI job compiling for Windows outside the release tag"*, and `PLT-001` took the Windows half on 2026-11-03. `test.yml:56`'s `clippy-windows` job runs `cargo clippy -p peisear -- -D warnings` on `windows-latest`, which is the remedy that entry names for itself. **What is open is macOS**, deliberately, on that entry's own reasoning about runner minutes — and `§10.50` in `requirements.md` has read **open, narrowed** since the day it moved, so the register was right and this line was the drift

**`0.70.0` was cut 2026-11-26**, on the owner's approval at exit criterion 7
against `REL-0.70.0`; **its row is removed from the table above per exit
criterion 8**, and the paragraphs below are kept as the record of how it was
scoped — **including the shape the owner's philosophy review found wrong in
them**, which was revised where it stands rather than deleted.

**`0.70.0`'s scope, measured by building it rather than by predicting it.**
Proposed 2026-11-25, **authorized the same day and revised and re-authorized
2026-11-26 — the row, not the cut** (`Release cycle`, exit criterion 7 is a
separate decision, against a release recommendation, and it was taken
2026-11-26). **Every figure below came from
running a prototype against the real product today**, not from reasoning
about what a sweep would find — because the last release's proposal was
wrong in two of its three parts, and both errors were the architect reading
his own tooling's output as the world.

**1. What the four source mechanisms cannot do, stated structurally.**
`contrast_scan` reads a muted class token (`§10.59`), a semantic family used
as text (`§10.61`), a colour a stylesheet applies with no class involved
(`§10.62`), and a boundary or focus property (`§10.63`). **All four read a
declaration. None resolves a cascade**, and `EDG-003`'s own guard was
deliberately told *not* to compute ratios, because that arithmetic needs
`background-clip` semantics, the element's own fill, and which side of a
border the adjacent colour sits on. `§10.52` is the precedent: a `<nav>`
that read as visible in the file computed `display: none` at four widths in
a real browser.

**2. The prototype, and what it measured.**

```
cells=120 (24 pages x 5 widths)   examined=4813   failures=130
skips: noText=8310 invisible=1547 disabled=0 unpaintable=0
self-check: <h1> 14.05:1, fg [24,26,42] (--bc #181a2a) on bg [232,232,232] (--b2 #e8e8e8)
runtime: 16.5s   (the five-gate browser job currently takes 3m42s)
```

**130 failures, two distinct shapes:**

| ratio | need | site | instances |
|---|---|---|---|
| **3.87:1** | 4.5 | `join-item btn btn-sm btn-active btn-primary` — `issues.rs:58`/`:65`, the **selected** segment of the board/list control, 14px | 10, on 2 pages |
| **4.21:1** | 4.5 | `<span class="text-primary">●</span>` — `auth.rs:15`, `layout.rs:211`, the brand dot, 18px | 120, on all 24 pages |

**The first is a real defect that no source mechanism can see.** It is
opaque-on-opaque — `primary-content` text on a `primary` fill, two tokens
applied by two different rules. `§10.61` bans a semantic family used as a
*text* colour; this is a button's own background. `§10.62` reads sheet
colours **below the muted floor**; these are fully opaque. **`contrast_scan`
is 8/8 on the very tree where this reads 3.87:1.**

**The second validates the prototype rather than accusing the product.** The
brand dot is already in `NAMED_EXCLUSION_CLASS_VALUES` with an exact live
count, and that list's own doc comment states **4.21:1** in those words. An
independent route — rendered pixels, not source — reproduced the
document's own number. **A gate shipped without the same exclusion fails on
its first run for a reason the project has already decided.**

**3. The prototype's three failures are the design specification.**

| attempt | what it reported | why it was wrong |
|---|---|---|
| 1 | `examined=0, failures=0` | a regex colour parser matched nothing. **Zero examined reads exactly like "everything passes."** |
| 2 | `examined=1906, failures=1906` | **Chrome round-trips `oklch()` through canvas `fillStyle` unchanged** — the normalisation trick does not convert, so every colour parsed as three meaningless numbers |
| 3 | `examined=4813, failures=130` | correct: paint each background layer, then the text colour, on a 1×1 canvas and **read the pixel** — the renderer does every conversion and every alpha composite |

**Each wrong attempt produced a confident number.** A rendered sweep that
cannot tell *nothing wrong* from *nothing examined* is `§10.36` with a
browser attached. **Recommendation**: the gate asserts its own population
the way `overflow-gate` asserts 120 cells and `css_scan` asserts `(287, 3)`
— a floor on elements examined, `unpaintable == 0`, a known-good control
pair, and **a 0% or 100% failure rate as a hard error in itself**.

**4. The anti-drift design, reusing what exists.** The gate needs the same
named exclusions `contrast_scan` carries, and two hand-kept lists drift.
**`css_scan::browser_check_files()` already walks `browser-checks/` and is
already `pub(crate)`** — `GATE-001` made it so for exactly this kind of
cross-module reuse. **Recommendation**: a Rust test asserting the gate's own
exclusion list and `NAMED_EXCLUSION_CLASS_VALUES` name the same class
values, read from the `.mjs` file rather than duplicated by hand.

**5. What this release is not.** **Text only — WCAG 1.4.3.** A rendered
**non-text** sweep (1.4.11: borders, outlines, focus rings as the browser
composites them) is the obvious sibling and **is not in this scope**: it
needs its own measurement, and `EDG-001`/`EDG-002` already repaired the
control boundaries by hand-measurement. Naming it here as a follow-on with
its own prototype is the opposite of what this file did to the rendered
text sweep for eleven mentions.

**~~Rounds, proposed. Three~~ — REVISED 2026-11-26, and re-authorized the
same day.** The owner authorized the row on 2026-11-25 and asked for it to be
reviewed *"carefully with my fundamental philosophy."* **Three flaws, all in
the architect's own shape rather than in the measurement:**

1. **A fifth mechanism, and a sixth piece of machinery to police it.** The
   existing exclusion state is **two entries with two exact counts**
   (`NAMED_EXCLUSION_CLASS_VALUES`, `NAMED_EXCLUSION_COUNTS`), in one file
   that has changed in **seven commits** across its whole life. It is cheap
   *because* it is small and single-homed. The proposal gave the gate its own
   list in `.mjs` and then a Rust test to keep the two equal — **three places
   to write a future exclusion, to guard two entries.**
2. **The sweep cannot be the authority, and the proposal never said what it
   is.** The fixture builds **24 URLs**; `app.rs` carries **68 `.route(`
   registrations** (the share of those that render a page is unmeasured —
   this is a bound, not a ratio). The four source mechanisms read every class
   token in every component, rendered or not. So **source is total and
   approximate; rendered is exact and fixture-bounded** — and calling the
   sweep "a fifth mechanism" would have left five checks with no written
   answer to *which is right when they disagree*. That is not hypothetical:
   the brand dot is a **named exclusion** in one and a **4.21:1 failure** in
   the other.
3. **The text/non-text split builds the harness twice.** Fixture, composite
   and colour conversion are shared; the criteria differ only in which CSS
   property is read. And `EDG-003`'s guard was deliberately built **not to
   compute ratios** because source cannot — deferring 1.4.11 leaves it
   approximating for another release and pays the integration cost twice.

**The revised scope: one round, both criteria, one exclusion list with two
readers.**

- **One gate**, `browser-checks/contrast-gate.mjs`, covering **WCAG 1.4.3
  (text) and 1.4.11 (non-text) together**, importing `overflow-gate`'s own
  `WIDTHS`/`createFixtures`/`buildPages` rather than a second copy — the
  `occlusion-gate` precedent.
- **One exclusion home**: a small JSON file both readers read — `contrast_scan`
  in Rust (`serde_json` is already a dependency of `peisear-web`) and the gate
  in Node. **Not** two lists plus a comparison test. The honest cost, stated
  rather than hidden: this **moves a working, shipped, two-entry list**, which
  touches a guard that currently passes.
- **The authority rule written once**, in `NFR-A11Y-005`: source is total and
  approximate, rendered is exact and fixture-bounded; where they disagree the
  renderer is right about what it reached and silent about the rest.
- **The one real defect repaired**: `join-item btn btn-sm btn-active
  btn-primary` — `components/issues.rs`'s own selected segment of the
  Board/List control — **3.87:1** at 14px.

**What the architect's own three broken prototypes specify**, and it is the
part that matters most: `examined=0, failures=0` from a colour parser that
matched nothing; `1906/1906` because **Chrome round-trips `oklch()` through
canvas `fillStyle` unchanged**; and the correct route, **painting each layer
on a 1×1 canvas and reading the pixel**, so the renderer performs every
conversion and every composite. **The gate must assert its own population and
sanity — an `examined` floor, `unpaintable == 0`, a known-good control pair,
and a 0% or 100% failure rate as a hard error in itself.**

**Deliberately not in this row**: the 17 in-scope small-text sites, the 19
`opacity` sites, the nine `link link-hover` sites, the `xs` tier,
`FR-HLT-005`'s unverified status, `proc-macro-error2`, and the wedged Pages
deployment.

---

**`0.69.0` was cut 2026-11-25**, on the owner's approval at exit criterion 7
against `REL-0.69.0`; **its row is removed from the table above per exit
criterion 8**, and the paragraphs below are kept as the record of how it was
scoped — **including the two claims in them that were false**, corrected in
place where they stand rather than deleted.

**`0.69.0`'s scope, measured rather than asserted.** Proposed 2026-11-25,
**authorized the same day — the row, not the cut** (`Release cycle`, exit
criterion 7 is a separate decision, against a release recommendation).
Every figure below was taken at the tree on that date,
with the command that produces it, because four of this file's own carried
candidates were wrong when `0.65.0` was scoped and **three of four were
wrong again here** (below).

**The trigger is the rule's second one — a defect in the shipped product —
and this time the defect is in what the project says about itself.** Three
releases hardened what the guards *read*. This one is about two things that
were never executed at all.

**1. A gate that has never run.**
`browser-checks/disclosure-marker-gate.mjs` enforces `§10.58` over
**thirteen** `<summary>` controls — `display: list-item` and ≥44×44 at two
widths — which `touch_target_scan` **cannot** see, by its own documented
limit: it reads which helper a `<summary>` was given, never the style the
browser computes from it.

```bash
git log -S 'disclosure-marker-gate' -- .github/workflows/test.yml   # no commits
for f in $(git ls-files | grep -E '\.(mjs|sh|py)$' | grep -v '^crates/'); do
  printf '%-45s %s\n' "$f" "$(grep -rl "$(basename $f)" .github/workflows/)"
done
```

**No commit ever wired it**, and the second command — every tracked script
outside `crates/`, not a sample — shows it is the **only** gate absent from
every workflow. `doc-screenshots.mjs` is absent *deliberately*, and
`browser-checks/README.md` says so in its own words; `cdp.mjs` is the shared
library.

**It is cited as authority by things that cannot invoke it**: two
source-code comments (`components/me.rs:358`,
`components/issues.rs:386`) telling a future editor it re-runs when those
lines change, five places in the requirements register, and eight handoffs
across series 061–065 listing it as a required re-run. **A human typing its
name is the only thing that has ever run it.**

**Run at this proposal — exit 0**, every one of the thirteen passing at both
widths (`[disclosure-marker-gate] all thirteen checkable summaries … >=44x44,
at both widths`), alongside `overflow-gate` (120 cells, 0 failing) and
`occlusion-gate` (120 cells, 0 failing) as a control. **So this wires a
passing gate, not a failing one** — the cheap moment, and the honest one.
Its port is `4233`, distinct from the four in CI (`4173`, `4174`, `4175`,
`4177`), so it joins that job without the collision the README warns about —
and that README's own sentence, *"the four scripts default to different
ports"*, is now incomplete.

**The machinery to stop this recurring already exists and nothing joins it
up**: `dec_007_ci_scan::test_yml_run_lines()` already parses `test.yml`'s
`run:` lines, and `css_scan` already walks `browser-checks/` and panics if
it finds no `*.mjs` at all. **Recommendation**: one test asserting every
`browser-checks/*-gate.mjs` appears in a `test.yml` run line, with a named
exclusion list carrying its reason — the shape `PLC-003` and `EDG-003`
already established for acknowledgements.

**2. ~~A status that asserts an absence, and has been false for eight
releases.~~ — CORRECTED 2026-11-25 by `IMG-001`, which re-measured it.**

This proposal claimed: *"`NFR-REL-010 — Published container image` reads
`*Status*: **Divergent** — no image has ever been published`. The image is
published and publicly pullable, and has been for eight releases … It is the
only genuinely `Divergent` entry of the 171."*

**Two errors, both the architect's own, and both from reading a tool's
output instead of the thing it describes.**

1. **"Eight releases."** The registry holds **eighteen** tags — `0.53.0`
   through `0.68.0`, plus `latest`. The command in this proposal ended
   `jq -c '.tags[-8:]? // .'`, **a slice he wrote himself and then read as
   the whole list**. `IMG-001` returned the full list twice and could not
   explain the disagreement from the registry, the workflow source or the
   run history — correctly, because the explanation was in the architect's
   shell, not in any of them.
2. **"`Divergent`."** `NFR-REL-010` carries **two** `*Status*:` lines: a
   superseded opening, and the governing `**Implemented** (0.53.0)`.
   **`spec_scan::governing_status_token` resolves an entry by
   `body.rfind("*Status*:")` — the last line, by design.** The architect's
   own parser took the first. `rule_b` cross-checks Appendix A against
   governing statuses and **was green throughout**; the project's own
   scanner was stating the correct value while this row was written over
   it. Appendix A's `| Release |` row contains **no `Divergent` at all** —
   `NFR-REL-004` is `Partial`, `NFR-REL-005` is `Not defined`, and that
   row needed no change.

**What was genuinely missing, and what `IMG-001` built instead**: nothing
ever asked the registry. `image.yml` proves a push at the moment it ran; the
entry's property is that the image is *publicly pullable*. The round added
an **anonymous** post-publish check — no job credentials, since a
credentialed call would pass on a private package and prove the wrong thing
— with the registry's full `Accept` set, asserting both manifest `200` and
membership in `tags/list`, planted failing on a nonexistent tag and passing
on a real one. **Re-run by the architect at review**: `0.68.0` → `200` and
present; `0.999.99-does-not-exist` → `404` and absent.

**3. ~~The population behind both: eight of the 171 statuses assert an
absence.~~ — CORRECTED 2026-11-25.** That table came from the **same
first-match parse**. Re-derived against **governing** statuses it is
**one**: `FR-HLT-005`, *Implemented, unverified*. The other seven were
superseded openings the document keeps on the record deliberately.

**What is actually there, measured**: **four** of 171 entries carry more
than one `*Status*:` line — `FR-NAV-003`, `NFR-REL-009`, `NFR-REL-010` and
`NFR-CMP-007` (seven lines) — and only **one** of the four marks its earlier
status as superseded near the line itself. **The rule that the last one
governs is stated nowhere in the document; it exists only in `spec_scan`'s
Rust.** A reader reading top-down meets the superseded value first, which is
precisely what happened here, twice, to the person who wrote the row.

**Recommendation**: make the document state its own reading rule, mark the
three unmarked earlier statuses as superseded, verify `FR-HLT-005`'s one
real absence claim, and open a register entry for *a document whose reading
rule lived only in its checker*. Small, and it closes the trap that cost
this release two thirds of its scope.

**Three of four carried candidates were wrong again, and one of them
shipped in a changelog.**

- **"The 21 remaining smallest-text sites"** — the `063` census's **21 is
  its *out-of-scope* column** (`calendar.rs` 11,
  `notification_preferences.rs` 4, `notifications.rs` 3, `search.rs` 2,
  `layout.rs` 1). **The architect carried the excluded population as the
  remaining work** — through `0.67.0`'s candidate, `0.68.0`'s candidate,
  this file's own row, and `changelog/0.60-0.69.md`'s shipped `[0.68.0]` section
  (*"Twenty-one pieces of small print still read at 12px"*). Re-derived with
  the census's **own** command (`grep -rn 'text-xs' crates/ --include='*.rs'
  | grep -vE ':[[:space:]]*//' | wc -l`): **39** render sites, of which
  **in scope: 17** (`sprints.rs` 13, `teams.rs` 2, `sprint_plan.rs` 2) —
  and **one hit is not a render site at all**, `contrast_scan.rs:718`'s own
  acknowledgement literal. The census's own standing instruction said this
  would happen: *"if a figure here disagrees with the tree, the tree is
  right and this file is wrong."*
- **"Fifteen bare-`opacity` sites"** — **19** by the same method
  (`sprints.rs` 5, `calendar.rs` 5, `issues.rs` 4, `notifications.rs` 3,
  `settings.rs` 1, `projects.rs` 1). **No derivation for "fifteen" exists
  anywhere in the repository** — searched; the figure has no source.
- **The `xs` control tier, "18/2"** — now `btn-xs` **23**, `badge-xs`
  **11**, `input-xs` **3**, `select-xs` **3**.
- **"Nine `link link-hover` sites"** — **9**. The only one that held.

**`proc-macro-error2`, re-measured**: three direct parents today —
`leptos_macro 0.8.16`, `reactive_stores_macro 0.4.2`, and `syn_derive 0.2.0`
via `rstml 0.12.1`. `leptos` **0.8.23** is available against the pinned
`0.8.19`, and `syn_derive 0.2.0` **is** its own latest. So an upgrade can
remove at most one of three paths and **cannot clear the warning** — the
candidate's old remedy stays wrong, now with the version numbers beside it.

**The browser-rendered contrast sweep is named here for the fifth time, and
that is the finding about this file.** `PLC-001` wanted it, `PLC-003` wanted
it, `EDG-003`'s row wanted it, `0.68.0`'s candidate wanted it — and the
architect's own `/50` error, the one that would have shipped a failing fix,
is exactly what it would have caught. **A candidate deferred five times is
not a candidate; it is a decision nobody has made.** **Recommendation**: it
is not a line in another release's *deliberately not in this row* list but
its own release, scoped on its own terms, and the architect will bring that
scope as `0.70.0`'s proposal rather than name it a sixth time.

**Rounds, proposed.** Three, one handoff series, opened on authorization:
the gate and the guard that keeps gates wired; `NFR-REL-010` and the check
that asks the registry; the eight absence statuses and `§10.36`'s next
instance. **Deliberately not in this row**: the 17 in-scope small-text
sites, the 19 `opacity` sites, the `xs` tier, the nine `link link-hover`
sites — all text or type questions, and all now carrying a figure that was
re-derived rather than carried.

---

**`0.68.0` was cut 2026-11-24**, on the owner's approval at exit criterion 7
against `REL-0.68.0`; **its row is removed from the table above per exit
criterion 8**, and the paragraphs below are kept as the record of how it was
scoped — including the recommended tier the rounds proved wrong.

**`0.68.0`'s scope, measured rather than asserted.** Proposed 2026-11-23,
the same day `0.67.0` was cut, on the owner's own instruction to scope it.
**Its trigger is a defect in the shipped product**, and it is the first this
project has measured against a **non-text** criterion: three releases of
contrast work all read *text*, and `contrast_scan`'s own doc comment says so
in terms.

**What was measured.** Tokens resolved from the pinned sheets, composited
over the product's own backgrounds, the same method the last two releases
used:

| what the sheet draws | resolved | on `base-100` | on `base-200` |
|---|---|---|---|
| `.input-bordered`/`.select-bordered`/`.textarea-bordered`/`.checkbox` border — `base-content/20` | `#d1d1d4` | **1.52:1** | **1.50:1** |
| `.input:focus`/`.select:focus`/`.textarea:focus` **outline** — the same `/20` | `#d1d1d4` | **1.52:1** | **1.50:1** |
| *for comparison*, `base-content/30` | `#bababf` | 1.93:1 | 1.89:1 |
| **`base-content/50`** — the first tier that passes | `#8c8c94` | **3.34:1** | **3.16:1** |
| `.checkbox:focus-visible` outline — full `base-content` | `#181a2a` | **17.21:1** | 14.01:1 |

**WCAG 1.4.11 asks 3:1** for the visual information needed to identify a
control and its states. A focus indicator is such information.

**And the fill does not rescue the boundary**: these controls paint
`base-100`, so a field on a white card is **1.00:1** against its own
surround and **1.23:1** on the grey page body. On a card, **the 1.52:1
border is the only thing that says a field is there.**

**The populations, counted**: `input-bordered` **35**, `select-bordered`
**23**, `textarea-bordered` **9**, `checkbox` **3** — **70 bordered
controls**. Of those, **67** (every input, select and textarea) also carry
the `/20` focus ring; the three checkboxes already have the strong one.

**The product contains the remedy twice over, which is why this row adds no
new colour.** The vendored sheet is internally inconsistent: a checkbox's
focus ring is full `base-content` while a text field's is `/20`, and
`.btn`/`a` rings use `currentColor` — so the fix is the product's own
stronger pattern applied to the controls that lack it. Borders land on
`/50`, the first tier that clears 3:1 on both backgrounds; **the ring
matters more than the border** and should land stronger still, which is a
decision for the round with a measurement rather than a preference.

**The cascade, and it is `PLC-002`'s direction rather than `PLC-001`'s.**
These rules live in `daisyui.min.css`, served **first**, so an
equal-specificity rule in `app.css` wins on order — and `.input:focus`
carries a pseudo-class, so an override must match its specificity rather
than merely its selector. **Verify in a browser; `§10.52` is why neither
direction is believed from the file.**

**The guard would be a fourth mechanism, and it is harder than the third.**
The three in place all ask *what colour is this text*. A non-text check must
also know *which property* (border, outline, background) and *which adjacent
colour* the comparison is against — and `PLC-001` already showed that only
the rendered tree answers the second reliably. **Recommendation**: extend
`PLC-003`'s acknowledgement machinery to boundary and focus colours for
control classes the product writes, with the same *acknowledged with what
beats it* shape; and **name the browser-rendered sweep again** — it is now
the second mechanism that would be better served by it, which strengthens
that candidate rather than this row.

**Also folded in, because it has cost three red `main`s**: `spec_scan`'s
counted population of dangling-number citations across `rfcs/` **includes
`rfcs/handoffs/`**, which `docs_scan` rule 5 excludes by name as *execution
records, not documentation*. **Recommendation: exclude it there too**, matching
rule 5, and re-derive the constant — one line plus a number, and it ends a
recurring tax on writing a document. The architect broke `main` three times
on it at `0.67.0`.

**Deliberately not in this row.** The **21** remaining smallest-text sites,
the **nine** `link link-hover` sites, the **fifteen** bare-`opacity` sites,
the **`xs` control tier** — recorded candidates, all text or type questions.
**Card and alert borders** (`border-base-300` at ~1.3:1, `border-error/30`,
`hover:border-primary`) — measured and out: each is decoration beside a
shadow or a filled surface, not the sole identifier of a control, which is
the test 1.4.11 actually applies. **`/today`'s content** remains the owner's
own open question.

**Rounds, proposed.** Three, one handoff series, opened on authorization:
`EDG-001` the 67 focus rings (the half a keyboard reader feels first);
`EDG-002` the 70 boundaries; `EDG-003` the guard, the specification work,
one register entry, and the `rfcs/` exclusion above.

**`0.67.0` was cut 2026-11-23**, on the owner's approval at exit criterion 7
against `REL-0.67.0`; **its row is removed from the table above per exit
criterion 8**, and the paragraphs below are kept as the record of how it was
scoped — including the one claim in them the rounds corrected.

**`0.67.0`'s scope, measured rather than asserted.** Proposed 2026-11-22,
the same day `0.66.0` was cut, on the owner's own instruction to scope it.
**Its trigger is a defect in the shipped product** — the rule's own second
one — and it is `0.66.0`'s class one layer down: that release taught the
contrast check to read all four of the theme's colour families, **and the
check reads only the classes a component writes.** It cannot see a colour
the stylesheet applies by element or bakes into a component class.

**What was measured.** Tokens resolved from the pinned sheets, composited
over the product's own backgrounds, the conversion checked against daisyUI's
published hexes (the same method `0.66.0` used):

| what | where it comes from | resolved | on `base-100` | on `base-200` |
|---|---|---|---|---|
| form placeholders | `input::placeholder` in **both** served sheets | `#9ca3af` | **2.54:1** | **2.07:1** |
| the account menu's email line | `.menu-title` (`base-content/40`) **plus** that site's own `opacity-70` | `#bebfc3` | **1.84:1** | — |
| every table header | `.table :where(thead, tfoot)` (`base-content/60`) | `#74767f` | **4.53:1** | **4.25:1** |
| *the floor this project chose* | `base-content/70` | `#5d5f6a` | 6.34:1 | — |

**AA is 4.5:1.** So: 17 placeholder sites fail outright; the account menu's
own email line is the **worst text in the product at 1.84:1**; and every
table header sits on the `/60` tier that **`NFR-A11Y-005`'s own entry
rejected** when it chose the floor — *"`/60` measured 4.54:1 on `base-100`
— a pass by 0.04 — while failing at 4.23:1 on `base-200`"* — which is
exactly what the sheet applies to `thead`, and on `base-200` it fails by
measurement rather than by argument.

**The populations, counted rather than estimated**: placeholders at **17**
sites across seven files (`issues.rs` 4, `teams.rs` 4, `settings.rs` 3,
`projects.rs` 2, `sprints.rs` 2, `search.rs` 1, `layout.rs` 1);
`.menu-title` at **1** site (`layout.rs:383`); `<thead>` at **8** sites
across 11 tables. In the two served sheets, **109 selectors** set a text
colour below the `/70` floor; the product reaches **three** of those
families today, which is why this row is three families and not 109.

**The repairs, and the one trap that decides how they are written.** No new
colour: every repair lands on `base-content/70`, the floor this project
already measured and chose, so `contrast_scan`'s existing rule and this
one agree by construction. **But the cascade is a trap, and it is the same
shape as `§10.52`**: the sheets are served `daisyui.min.css` → `app.css` →
**`tailwind.css` last**, and `tailwind.css` carries the bare
`input::placeholder{color:#9ca3af}`. A rule added to `app.css` with the same
selector **loses** — later sheet, equal specificity. The override must
out-specify it (`.input::placeholder`, a class the product writes at 35
input and 9 textarea sites), and **the round must verify it in a browser
rather than reasoning from the file**, which is what `§10.52` exists to
insist on.

**The guard, and the decision it needs.** The class is now stated twice over:
*a check that reads what components write cannot see what the stylesheet
applies.* The bounded shape — and the one this row recommends — is a scan
over the three served sheets for text-colour declarations resolving below
`/70`, **restricted to selectors the components can actually reach** (an
element or pseudo-element selector, or a class token a component writes),
which is the intersection `css_scan` already computes for its own
population. 109 selectors become the three families above, and a fourth
would fail the gate on the day a component first writes the class that
carries it. **Deliberately excluded, with the reason**: the disabled tiers
(`.input:disabled` and friends at `/40`, `.menu li.disabled` at `/30`) —
WCAG 1.4.3 exempts text that is part of an inactive user-interface
component, so they are named in the scan's own exclusions rather than
silently skipped.

**`NFR-A11Y-005` is amended a second time in two releases**, and that is
worth saying plainly rather than hiding in a status line: at `0.66.0` its
acceptance learned to read four colour families; here it learns that a
colour can arrive without a class at all. One register entry opens for the
class and closes with the repair.

**Also found while measuring, and small enough to fold in**: `app.css`'s own
header comment says *"Tailwind's play CDN covers the bulk of styling"*. The
product stopped loading CSS from a CDN at `0.32.0` (`§10.23`), and that file
is the first thing anyone reads before editing the project's only own
stylesheet. Corrected in the round that touches it.

**Deliberately not in this row.** The **21** remaining smallest-text sites,
the **nine** `link link-hover` sites, the **fifteen** bare-`opacity` sites
and the **`xs` control tier** — all recorded candidates, none of them a
contrast failure, and this row is about one defect class rather than a
sweep of everything adjacent. `/today`'s content remains the owner's own
open question.

**Rounds, proposed.** Three, one handoff series, opened on authorization:
`PLC-001` the 17 placeholders and the cascade trap; `PLC-002` the account
menu's email line and the eight table headers; `PLC-003` the guard, the
amendment, the entry, and `app.css`'s own stale comment.

**`0.66.0` was cut 2026-11-22**, on the owner's approval at exit criterion 7
against `REL-0.66.0`; **its row is removed from the table above per exit
criterion 8**, and the paragraphs below are kept as the record of how it was
scoped. **What shipped matched what was authorized**, down to the site count:
fifteen failing sites found by scoping, fifteen repaired.

**`0.66.0`'s scope, measured rather than asserted.** Proposed 2026-11-21,
the same day `0.65.0` was cut, on the owner's own instruction to scope it.
**Unlike `0.65.0`, this row's trigger is the rule's own second one**: a
defect in the shipped product, and a **P1** requirement recorded `Met` that
is not met.

**What was measured, and how.** The product serves one theme —
`data-theme="corporate"`, hardcoded at `layout.rs:63` — so its tokens are
the product's reality rather than one configuration among many. Resolving
them from the pinned `static/daisyui.min.css` and converting OKLCh → sRGB →
relative luminance (conversion checked against daisyUI's own published
hexes: `#00a96e`, `#ff5861`):

| foreground | on `base-100` | on `base-200` | on `base-300` |
|---|---|---|---|
| `success` `#00a96e` | **3.03:1** | 2.47:1 | 1.98:1 |
| `error` `#ff5861` | **3.08:1** | 2.50:1 | 2.01:1 |
| `primary` `#4d6eff` | **4.21:1** | 3.42:1 | 2.75:1 |
| `base-content` `#181a2a` | 17.21:1 | 14.01:1 | 11.25:1 |

**AA needs 4.5:1** for normal text, 3:1 for large text (≥24 px, or ≥18.66 px
bold). So every use of a semantic colour *as a text colour* on a base
background fails, and `base-content` — the only family
`NFR-A11Y-005`'s own check and its `QA-012`/`QA-013` measurement ever
looked at — passes comfortably. **The entry's sentence *"the theme's own
tokens were never the problem"* is true of one token and false of three.**

**The fifteen failing sites, by family** (census by every spelling that puts
a semantic colour on text, not by one grep — `text-*`, `link-*`, and
`btn-outline` paired with a colour):

| family | sites | measured |
|---|---|---|
| destructive buttons — `btn-ghost btn-sm text-error` ×4, `btn-ghost btn-xs text-error` ×2, `btn-error btn-outline btn-sm` ×1 | **7** | 3.08:1 |
| `link-primary` — the sign-in ↔ register cross-links, a notifications settings link, a notification target, an issue's basis link | **5** | 4.21:1 |
| `text-error` headings — `projects.rs:286` (16 px medium), `confirmation.rs:56` (18 px semibold, just under the bold large-text threshold) | **2** | 3.08:1 |
| `text-xs text-success` — the e-mail opt-in status line | **1** | 3.03:1 |

**Three sites use these colours and pass**, and they are named so the round
does not "fix" them: `error_page.rs:18`'s 48 px status number (large text,
3:1 → 3.08:1), and the two `text-primary` brand bullets, which are
decorative glyphs rather than text.

**Two narrow passes worth recording rather than leaving to be rediscovered.**
`btn-primary` — the product's main action, **37 sites** — measures
**4.83:1**: a pass by 0.33, on exactly the reasoning `NFR-A11Y-005` used to
choose a `/70` floor over `/60` (*"a muted tier that passes by four
hundredths is one theme adjustment from failing with nothing to report
it"*). And daisyUI's solid variants pass properly: `error-content` on
`error` **6.83:1**, `success-content` on `success` **6.93:1**.

**The repairs this row recommends, and why they add no new colour.** The
product already contains an AA-safe pattern for each family, so the fix is
the majority applied rather than a new colour language — the same shape
`0.65.0` used, and `app.css` stays as it is (16 lines, two rules, no colours
of its own):

- **destructive buttons** → solid `btn-error` (`confirmation.rs:64` already
  does this, 6.83:1), or keep the ghost and drop the colour, measured both
  ways;
- **`link-primary`** → plain `link`, which underlines and inherits
  `base-content` (17.21:1); the affordance stays, the colour goes;
- **`text-error` headings** → the round decides between `base-content` with
  the card's own `border-error/30` carrying the warning, and making the
  heading large enough for the 3:1 rule (`confirmation.rs:56` at 20 px bold
  qualifies and would pass at 3.08:1);
- **the success status** → `badge badge-success` (6.93:1), a pattern already
  in the product.

**The guard, and the decision it needs.** `contrast_scan` bans
`text-base-content/{10..60}` and nothing else. Two shapes were considered:
**ban a semantic colour in a text position** (`text-*`, `link-*`,
`btn-outline` + a colour), with a named exclusion list for the three
measured passes; or **compute each site's ratio from the pinned tokens**.
**Recommendation: the ban**, because it is this project's own precedent (a
tier is banned rather than measured per site) and because the hard half of
computing — *which background does this element actually sit on* — is a
limitation `NFR-A11Y-005`'s entry already records for the `/70` floor. The
measured ratios go into the entry so a theme change has something to
re-measure against.

**`NFR-A11Y-005` is amended by this row**, not merely cited: its acceptance
names a check that cannot see three of the four token families, and its
*"never the problem"* note is wrong as written. One register entry opens
for the class — *a guard measured one family and the requirement generalised
to all of them* — and closes with the repair.

**Deliberately not in this row.** The **21** remaining smallest-text sites
(`calendar.rs` 11, the two notification surfaces 7, `search.rs` 2,
`layout.rs` 1) — a type question, not a colour one, and the row that reads
them should read them as a set. The **`xs` control tier** — and its recorded
figures are corrected here: **18** `btn-xs` and **2** `select-xs` render
sites, not 19 and 3; the earlier count included `touch_target_scan.rs`'s own
ban-list strings, which is this table's own decay again. Note that two of
this row's destructive buttons are `btn-xs`: **their size is not this row's
business, only their colour.** The **fifteen bare-`opacity` sites**, whose
two conditions `0.65.0` recorded. And **semantic borders** —
`border-error/30`, `border-info/40`, `hover:border-primary` — measured and
out of scope: each is card or alert decoration, or a hover affordance that
comes with a shadow, never the sole indicator of a control's boundary, so
WCAG 1.4.11's 3:1 is not implicated the way a form field's only border would
be.

**Rounds, proposed.** Three, one handoff series, opened on authorization:
`CLR-001` the seven destructive buttons (the family with the worst ratio and
the clearest existing precedent); `CLR-002` the five links and the success
status; `CLR-003` the two headings, the guard, the amendment and the entry.

**Found while opening the series, 2026-11-18 — the scope is unchanged, so
this is a note rather than a re-authorization.** Reading the two vendored
stylesheets instead of reasoning from the class names: daisyUI's own
`.label-text` is **`.875rem/1.25rem`** — **identical to `.text-sm`** — and
its `.label-text-alt` is **`.75rem/1rem`**, **identical to `.text-xs`**
(`static/daisyui.min.css`; `static/tailwind.css` is served last, so at equal
specificity its rule wins — the cascade `layout.rs:34` already depends on).
So **three classes are doing the work of one**: the eight small form labels
carry a `text-xs` that *overrides a component class which already says
14 px*, and the seven small hints carry a `text-xs` that is simply
**redundant** with `.label-text-alt`'s own 12 px. For the labels the fix is
therefore a **deletion**, not a replacement; for the hints the decision is
genuine — 14 px on all twelve (what `0.64.0` did to the five it read, by
overriding) or 12 px on all twelve (delete the redundant token and revert
those five). **Removal is on the table in that round in both directions**,
and `LBL-001` owns the decision. **Scope, screens and site count are
untouched by this**, which is why the row above is not re-authorized; a
change to any of those would be.

**One thing this release deliberately does not clean up, and it is new.**
The **54** sites that read `label-text text-sm` carry a token that is
**redundant with `.label-text`'s own size** — they render identically with
or without it. Deleting it would change nothing a reader can see, would
touch screens this row does not read, and the question it raises (whether a
size class should be written beside a component class that already sets the
size) is a convention worth deciding once rather than as a 54-site drive-by.
**Recorded as a candidate, not scheduled**, and named here so the rounds do
not take it on their own initiative.

**Why a number now, when the rule above says to wait.** That rule asks for
*something an installed user would notice*, and the architect's own answer on
2026-11-03 was that nothing qualified. What qualifies now is already on `main`
and measured in a browser rather than argued: at 1920 px a reader saw
`● peisear … Menu   Demo Account` and nothing else — no five destinations, no
search box, no unread badge — because the committed stylesheet had no rule for
the classes `NAV-001` shipped (`§10.52`, fixed in `838fb24`). After that fix
the same reader sees five named destinations and a search box at every width
above `md`. `059` adds three rounds in the same register: an undo that stops
expiring after five seconds, destinations that answer to their own names, and
the guard that makes the stylesheet checkable.


**`0.62.0`'s scope, and what reading the specification did to it.** The
owner's sequence puts **each view** third, after the base layout and the
workflows, and the obvious proposal was *"make `/today` show the day's
work"* — the open question `059` left. **That proposal does not
survive its own requirement.** `FR-PER-001` is a **P0** and says `/today`
shows *"the authenticated user's own current load, work rhythm, and
sustainability signals"*; `FR-PER-007` (**P1**) says in terms that the
rhythm panel **MUST** be collapsed by default and the sustainability
panel **MUST** self-expand only at a watch threshold, sourced to the
**Minimal-by-Default pillar** and Definition of Done `§41.4`. The
collapsed panels `059` reported as *the home screen's substance hidden*
are **specified behaviour**, and adding the day's work to that page is a
scope change to a P0, not a fix.

**So the `/today` question changes shape rather than going away**, and it
is the owner's: the name promises the day and the page delivers the
day's *state*. Three ways out — rename the heading to **Today** and let
the word mean *how your work is going today*; change what `/today`
shows, which reopens a P0; or keep two names for one place.
**Recommendation: the first**, on `FR-PER-001`'s own words. It also
unblocks `FLOW-002`'s held-back half, which `page_title_scan` currently
pins as pending.

**What this row is scoped to instead, measured rather than asserted.**
There are **18 `<details>` across six views**, two of them open by
default, and **exactly one requirement governs any of it** —
`FR-PER-007`, for `/today` alone. The other thirteen are ad-hoc. And on
the project board at 1280×900, in the screenshot that ships in the
README, **the first column header sits about 610 px down and the first
issue card's title about 650 px** — a reader sees roughly **seventy per
cent of the viewport** before the first piece of work, all of it
breadcrumbs and health analysis. **Nothing governs that order**:
`external-design §5.9` states the order of items *within* lists, and
`FR-HLT-008` the composite's weight *within* the health block; neither
reaches the vertical order of a screen's own sections. Checked in both
documents rather than assumed — twice, after `/today` taught the lesson
an hour earlier.

**Deliberately not in this row**: the thirteen ungoverned disclosures as
a census (they are a set, and a set is decided once, after two views
have shown what the rule should be); `/today` itself, which waits on the
question above; and the demoted contrast-and-size floor, which is
adopted **after** the views are decided, never before — rule after
design, the correction the owner made on 2026-11-04.

**Two of this row's own directions were reversed before it was
authorized, by the architect's re-reading at the owner's request on
2026-11-07.** `FLOW-001` had said *delete the undo's 5-second timer, it
is less code than pausing it* — false, and measurably so: each surface
builds its own fixed-position toast in the same corner, nothing clears
another element's, and two of them print over each other with the
earlier **Undo** covered and unreachable. The timer is the only thing
keeping that rare, so the round now pauses it on hover and on focus and
does nothing else. `FLOW-002` had said rename `/today`'s heading to
*Today* — held back, because `components/me.rs` renders no issue at
all, and a page named for the day that shows two metric chips makes a
promise where it used to make a mismatch. **Both corrections make the
round smaller**, and both came from asking what the result is rather
than what the diff looks like.

**This is the fourth `0.61.0` proposal, and the first whose headline was
measured before it was written.** The three before it were withdrawn — two on
2026-11-03 for leading with claims the cited documents disproved, and the
earlier pair for assembling a release by defect *shape* rather than by subject.
The difference here is not confidence: it is that the headline was read off a
running browser at four widths and a screenshot, and the fix is already pushed.

**What this row does not include, named rather than implied**: whether
`/today` should carry the day's planned work above its metrics (an open
question for the owner, in `059`'s own README — the data is already computed
for the calendar); unit three of the accessibility sequence (each view), which
is not written; and the view-level reading `059`'s README records so it is not
lost — a home screen whose substance sits behind three closed disclosures in
the smallest, faintest text on the page.

**A `0.61.0` proposal written and withdrawn the same day — 2026-11-03.** The
first one was *"a check that cannot fail is not a check"*: `QS-002`, `§10.32`,
a `spec_scan` baseline rule and two one-line CI gaps, assembled because all
four share `§10.36`'s failure *shape*. The owner asked for it to be reviewed
against this project's fundamental philosophy and it did not survive, on three
counts, all the architect's:

1. **Its `§10.32` round is the campaign `§10.32` itself forbids.** The four
   branches it named were added to the fixture at `0.40.0` (`GATE-001`–
   `GATE-003` and `LAYOUT-011`'s); the entry stays open for a different reason
   — nothing tells you *from the artefact* that a swept page rendered what it
   was swept for, and that remedy is *"not designed, not scheduled"* — and
   from `GATE-004` an unrendered branch is **"recorded in
   `browser-checks/README.md` and not chased"** unless a defect appears behind
   it. **The round was proposed from this table's own candidate sentence, which
   had been stale for twenty releases, rather than from the entry.**
2. **Two of its four rounds should carry no release number at all**, on the
   `054` precedent three days older than the proposal — see the note above the
   candidate list.
3. **Nothing in it was for a user.** The last release whose subject is a screen
   a user of this tracker uses is **`0.46.0`** (a team page's breadcrumb and a
   working back link); the fourteen since have been install paths, backends,
   configuration, documentation and the project's own checks — all defensible,
   none of them the second half of the owner's philosophy. Assembling a release
   by defect *shape* produced one with no subject a reader can read.

**Recorded rather than quietly replaced**, on this project's own convention for
its mistakes: the first proposal is the fourth time the architect has brought a
recommendation that reversed on reading the entry it rested on, which is why
the row above names what each of its own claims was measured against.

**And the replacement was withdrawn the same day, 2026-11-03, because its
headline did not exist — after the owner had authorized its row.** *The
architect first recorded that as an authorization of the release, "returned
unspent" and "available"; the owner's clarification the same day was that the
**cut** was never what had been authorized, and the two-decision rule is now
written above the table rather than assumed. Attributing a decision to the
owner that the owner did not make is the worst-placed instance of this day's
three claims-without-a-source, because the other two misread a document and
this one misread a person.* The second proposal — *"where the specification
and the product disagree"* — led with
`FR-API-006`: two API paths *"named in `SPEC Appendix E.1`, published in this
repository's own specification"* and routed nowhere, **so a consumer reading
our own documentation gets a 404.** Both halves are false, and the documents
that disprove them are the ones being cited:

- **`SPEC` is not published and is not a source of truth.**
  `docs/specification/README.md:46` says so in one line, of `SPEC` together
  with `KICK`, `BRIEF`, `V3` and `GUI`: provenance, named so a reader can see
  where a rule came from, held outside this repository. No consumer can read
  `Appendix E.1`. **The architect's own link to that document, at the head of
  this file's Near-term section, was dead** — to a path that has never
  existed here.
- **What is published says the right thing, twice.** `external-design.md`
  §4.4 is headed **Reserved routes** and lists both paths; §8.2 lists the four
  endpoints that exist and then **`Reserved: … → FR-API-006`**. The
  requirement itself reads *Specified — not implemented*. **The product and
  every published document agree.** The disagreement was in the proposal.

**So the release's stated content was a defect that does not exist, and
count 3 above stands against the second proposal as well** — with the
outward half void, nothing in it was for a user either. **Twice in one day a
release was assembled from the register rather than from the product, and the
register cannot say what a user is missing, because it is a record of what we
noticed.**

**What the measurement did find is the reason not to assign a number at all.**
Every **P1** requirement in `requirements.md` is Met or Implemented except
`NFR-REL-004`, whose gap is §9.4's evidence limitation — a process
requirement, not a screen. *(Bounded claim: a scripted pass over the file's
`*Priority*: P1` entries and their recorded statuses, which reads the statuses
as written — and three of those statuses were wrong as written this week, so
the census under the candidate list is the thing that would make this number
trustworthy.)* On that reading **the user-facing obligations this project has
written down are discharged**, the remaining candidates are internal or
deliberately deferred, and the next release for a *user* needs a **new
requirement** — which is the owner's to set, not the architect's to invent
from a defect register.

**The architect's recommendation, therefore: no `0.61.0` yet — and the owner
accepted it on 2026-11-03.** The status census and the link check join the
no-number queue under `[Unreleased]`, where `054`'s precedent already puts
internal work, and **the next number is assigned when there is something an
installed user would notice** — either new scope from the owner or a defect
found in the shipped product. A release cut to honour a number is the opposite
of *less is more*.

**What this accepted recommendation commits the architect to, stated so it is
not re-litigated from memory.** The no-number queue is *work*, not a holding
pen: it is scheduled as rounds under `[Unreleased]` and reconciled at exit
criterion 8 of whichever release is eventually cut, so none of it waits on a
number. And **the next release for a user starts with the owner, not with this
file** — the register records what we noticed, and twice in one day it was
mistaken for a backlog of what users are missing. When the owner sets new
user-facing scope, or a defect is found in what is installed, the architect
brings a numbered row for it; until then the number stays unassigned and this
section says so plainly rather than looking empty.

**Two candidates named in the second proposal did not survive their own surface
reads either, and both reads were owed before they became rounds**:
`FR-PLAN-004` is a **status correction, not work** — its **MUST** limb ships
at `components/sprint_plan.rs:149` and is pinned by
`committed_total_matches_sum_of_effort`, and its **MAY** limb is a choice, not
a gap (`§10.34` instance 10; `§10.16` had filed it correctly in 0.40.0 and
called the fix unscheduled). And **`FR-HLT-007`'s history limb is a deliberate
deferral with a privacy rationale, not drift**: an indicator's history is a
time series, and for a project with one active contributor it is that person's
history — the shape `NFR-PRIV-007` suppressed at 0.28.0 — so it needs
`QA-017`'s contributor predicate and an audit of its own. It is removed from
the candidate list; a scoped deferral is not a disagreement between the
specification and the product.

**What ships next for the dev team — authorized by the owner 2026-11-03 with
no release number, as `rfcs/handoffs/056-checked-against-the-thing-it-describes/`
(`DIA-004`, `REQ-005`, `REQ-006`, one in flight at a time).** The three were
**revised the same day** after the owner asked for them to be reviewed against
this project's philosophy: they did not survive as proposed, and the lead item
is new.
The first proposal was: the status census, `FR-TEAM-005`'s test, the clippy
feature gap. What measuring them found:

**The clippy item fixes nothing, and measuring it was the whole value.**
`cargo clippy --workspace --all-targets --no-default-features --features
postgres -- -D warnings` is **already green — exit 0, zero diagnostics**,
run here rather than assumed. So the two lines are a regression guard, not
a repair, and calling it *"the one item about the product's compiled code"*
oversold it. **But running it surfaced a false claim in published
rustdoc.** `dialect.rs`'s own module comment says *"**No `#[cfg(feature =
"postgres")]` anywhere outside this module and `pool.rs`**"*, naming five
files that touch dialect-dependent types and asserting *"None of the
fourteen occurrences carries a `#[cfg]`."* Measured across
`crates/peisear-storage/src` (grep for `feature = "postgres"`, attribute
and comment lines alike): **thirteen sites in six files**, and they are
**production code, not tests** — `user_burnout.rs` (3),
`personal_metrics.rs` (3), `metrics_snapshots.rs` (1) each carry a
**second, postgres-only SQL body** (`const QUERY`, or a `format!`ed `sql`)
for the health and sustainability queries; `optimistic_lock_guards.rs` (2),
`sprints.rs` (2), `issue_events.rs` (1) and `lib.rs` (1) carry more, and
four of those six files are not among the five the comment names. **A
contributor who trusts that comment will not look for the second query to
keep in step** — two SQL bodies per query, in the product's own domain
logic, with a published comment saying they do not exist. That is the
owner's *maintenance cost (continuous) and serious risk* clause, not a
tidiness item, and it is recorded nowhere.

**Revised, in this order:**

1. **The dialect seam's own claim.** Correct `dialect.rs`'s comment against
   what the code holds, and — the substantive half — decide whether seven
   postgres-only query bodies living outside the two files said to own them
   are the intended design or drift that accumulated behind a comment
   nobody re-read. **The clippy two-liner lands here as this round's
   regression guard**, with its *green today* stated so nobody reads it as
   a fix.
2. **`FR-TEAM-005`'s missing screen test** — and it is the **only one of
   the three that is for a user**: the footnote tells a reader that admin
   is a management role rather than an oversight one, which is the *not to
   be confused or misunderstand* clause in as plain a form as this product
   has. A **P1** whose own *Acceptance* has named the assertion all along.
   Two bounds: it must be written to `§10.17`'s standard, since eleven
   assertions in this suite once passed on markup other than their own
   subject; and **it is one of 28** — `requirements.md` has 51
   `*Acceptance*` clauses and 28 name no test identifier at all. I picked
   this one because I stumbled on it, and **the other 27 are unaudited,
   not cleared.**
3. **Pin the absence claims, instead of sweeping 185 of them.** The census
   as first proposed was a one-time read of every `*Status*` clause — a
   snapshot that goes stale the next time a status is written, which is the
   shape this project rejects on its own doctrine: *the defect is not the
   instances, it is a rule that was never written down.* The durable form
   is the one `docs_scan` rules 8 and 9 already use and this project
   already trusts: **an asserted enumeration** of the status clauses that
   claim an absence, so adding one becomes a deliberate act and an
   existing one cannot be forgotten. A one-time read is still owed, but to
   **calibrate what the pattern misses**, not as the deliverable.
   *(Considered and rejected: a rule routing coverage claims into
   `*Acceptance*`, where CI already checks citations. It dies on
   measurement — only 51 of 185 entries have an `*Acceptance*` clause, so
   that "clean rule" is a 134-entry migration wearing a rule's clothes.)*

**What the review says about the proposer, not the proposal.** Two of the
original three were *a check for something already fixed by hand* — the
exact shape I rejected by name three days ago when withdrawing the first
`0.61.0`, and reintroduced here under a different heading. The one item
that was not is the one I ranked second and called small. **The lead item
exists only because the owner asked, and because asking made me run a
command instead of repeating a sentence I had written twice.**

**Proposed 2026-11-03, after `056` closed and the dev team reported —
correctly — that nothing was open.** Verified: **zero** rounds marked open
in any series. Of the seven open register entries, one closes on reading
(`§10.42`, below) and one is clearly the strongest piece of work this
project has outstanding.

**`057` — a gate that is not watching. Two rounds, no release number — **accepted by the owner 2026-11-03** and written as `rfcs/handoffs/057-a-gate-that-is-not-watching/` (`PLT-001`, `WLK-001`, one in flight at a time). **No RFC and no requirement amendment**: the RFC numbering is at `022` and `057` is a handoff series; `§10.50`/`§10.36` already name the class, and `NFR-REL-009` already promises the artefact a user cares about — what is wrong here is *when we find out it cannot be built*, a cost and a risk rather than a promise, so folding it into an entry whose own text says *"the check is the artefact being there"* would blur the distinction that entry exists to draw.**

1. **`§10.50`: a `windows-latest` job in `test.yml`.** All **47** of that
   workflow's jobs run on `ubuntu-latest`; **not one** runs on Windows or
   macOS. The only workflow that compiles any other platform is
   `release.yml`, which fires on a tag — **so every platform but Linux is
   first compiled at the moment the release archive is being produced**,
   the latest point at which a finding can still be acted on without
   re-cutting. **This is not hypothetical twice over**: `0.58.0` lost a
   published platform to this class, and in one series `release.yml` found
   two defects `test.yml` structurally could not — a helper with no
   `#[cfg]`, dead on Windows, which `-D warnings` would have rejected had
   any job compiled it there; and `script: illegal option -- f`, because
   BSD `script` is not GNU `script`. **The entry names the cheap remedy
   itself** — a `windows-latest` job running `cargo clippy -p peisear`
   closes most of it, cross-compiling from Linux will not because
   `libsqlite3-sys` builds C, and macOS costs runner minutes Linux does
   not — and it says in terms that **whether to pay, and when, is this
   table's to say.** It is worth paying: five archives ship to users,
   `.zip` among them, and the only thing standing between a Windows user
   and a broken artefact today is that the tag build happens to be read.
   **Windows first, macOS deliberately not yet** — the recorded incident
   was Windows, and one platform bought cheaply beats two argued about.
2. **The `env-example-walk` trigger — the architect's decision, now
   made.** `.github/workflows/env-example-walk.yml` genuinely asserts the
   documented copy-and-run path (non-zero exit if it does not reach a
   listening server, since `0.53.0` round 2), but it is
   **`on: workflow_dispatch:` only**, with a required `ref`, and its whole
   history is **three manual dispatches, the last 2026-10-16** — before
   `0.57.0`, `0.58.x`, `0.59.0` and `0.60.0`. Meanwhile `QS-003` made
   `cp .env.example .env` documented on a **second** page. **Decision: give
   it a `push` trigger scoped to the paths that can break it** —
   `.env.example`, the configuration sources, and the two pages that
   document the command — rather than every push or a schedule. It is a
   real gate that is simply not running; a path filter makes it run exactly
   when its own inputs change. **This does not widen `NFR-REL-011`**, whose
   `0.53.0` round 2 decision excluded this reader and said in terms that
   the walk *"stands on its own merit as a regression guard… it does not
   need this entry's authority to justify existing."*

**Why this is not the shape the owner's review removed on 2026-11-03.**
That proposal bundled four items because they shared `§10.36`'s failure
*shape*, and three of them were checks for defects already fixed by hand.
**Neither of these is.** Both are live gaps on **shipped artefacts**: a
platform axis that has already cost a published archive, and an assertion
that exists and is not running. Nothing here is a check for something
already repaired.

**Closed on reading rather than scheduled: `§10.42`**, the entry the owner
raised on 2026-10-15 asking whether relic rules were holding the project
back. Its scheduled remedy — *a `spec_scan` over this document's own
checkable properties* — shipped at `0.57.0` and now runs four rules, 39
tests and eight CI steps, and **its stated bound held**: `REQ-006`'s rule 3
shortlists and judges nothing, on `REQ-003`'s own evidence. The entry
stayed open only because nobody re-read it after the thing it scheduled had
shipped. **The answer to its question is yes, a relic was holding us
back** — `REQ-003`'s conclusion over-applied — **and it has been narrowed
to the class it proved.** The five-pass sweep remains the only guard for
status *semantics*, deliberately.

**Still not recommended**, and still on *less is more* rather than merit:
the `spec_scan` baseline rule, the `changelog_scan` section-date rule and
the link check outside the book. Each is a check for something already
fixed by hand.

**One item in the no-number queue is owned and not optional**:
`§10.54`, the browser gate's first unstable result —
`google-chrome-stable did not expose a page target` on a
documentation-only commit, `DEC-048` condition 3, **the architect's** by
that condition's own words. The repair is `cdp.mjs`'s `launch()`: wait
on the signal for longer, and on failure report the browser's own
stderr instead of a conclusion the harness cannot support. **No retry,
at any level.** The gate is deliberately **not** quarantined — see the
entry for why, and for what to do if it recurs before the repair lands.

**One candidate added at `0.61.0`'s cut, on the same footing**: a
`changelog_scan` rule that a release section may not carry the same
`###` heading twice. `[Unreleased]` carried **two `### Fixed` sections**
for several days before the cut merged them, and nothing noticed —
`changelog_scan` checks where versions live and whether links resolve,
not the shape of a section. **Not recommended either**, for the same
reason as the three above: it is a check for something already fixed by
hand, and the thing that caught it was assembling a release.

**The accessibility work, reconsidered 2026-11-04 on the owner's second
reading — and the architect's own lead recommendation is withdrawn.** The
owner asked whether layout, typography and colour could be kinder to **elder
people**, listing **view layout first**. The first proposal answered **colour**
first, typography second, and put the layout read **last, labelled
unmeasured** — because colour is the part a scan can compute. *"Good trial on
direction. However, we have to consider carefully one by one with time we
need… App base layout(s), user workflows, and each view."*

**Three things were wrong, and the second is the serious one.**

1. **The owner's first bullet was ranked last.** The ranking followed what was
   measurable, not what was asked.
2. **The recommended rule points the wrong way.** It would have forbidden the
   muted tier below 14 px — and the effect of that, applied to the ninety
   sites, is to **enlarge ninety pieces of currently-quiet secondary
   information**, twenty of them on `/today`, the first screen a user sees
   after signing in. **That makes the busiest screens denser.** *Less is more*
   points at **removing** what the reader does not need, not at making it
   bigger. **A rule cannot decide whether information belongs on a screen; only
   a read of that screen can.** The rule was a mechanical remedy offered for a
   design question, which is the shape the owner's review removed once already
   on 2026-11-03.
3. **It was batched into three rounds** of one release. The owner asked for one
   at a time, with the time each needs.

**What the base layout actually does, measured from source — and it is the
answer to the first bullet.** Three shells in `components/layout.rs`:
**`Base`** (the document), **`AppShell`** (authenticated), **`PublicShell`**
(login, register, error — no navbar). **68 routes** inherit one of them, so a
decision here changes every screen at once. `AppShell` renders
`SkipLink → Navbar → main[FlashBar + children]`. And inside `Navbar`:

| element | visible by default? |
|---|---|
| brand link → **`/projects`** | yes, with text |
| search input | **`hidden sm:block`** — not below the `sm` breakpoint |
| bell → `/inbox` | yes, **icon-only**: an 18 px SVG with an `aria-label` and no visible word |
| `/today`, `/teams`, `/inbox`, `/settings`, sign out | **no — all five sit inside one `dropdown-content`**, behind the user's own name |

**So "what is visible by default" has a specific answer: the primary
navigation is not.** Phase A's *5-entry navigation* exists — and four of its
five destinations are one interaction behind a menu whose label is the
reader's own username, which is the least predictable place to look for
"where do I go". The only always-visible destination is the brand, and it
leads to `/projects`, which is not one of the five. The one control that is
always visible and *is* a destination carries **no word at all**.

**Which corrects what *less is more* means here.** The base layout has already
applied "less" — by **hiding**. That buys a quieter bar and charges a two-step
interaction plus a memory burden. For a reader whose acuity and short-term
recall are both declining, **less to decode** is the goal, and a visible row of
labelled links decodes faster than a dropdown even though it is *more on
screen*. **Hiding is not simplifying.** That is a design judgement for the
owner, and it is the first one worth making.

**The sequence, in the owner's own three terms and in the owner's order. One
unit per round, no batch, no release number yet.**

1. **App base layout(s) — authorized 2026-11-04 and written as
   `rfcs/handoffs/058-where-do-i-go/` (`NAV-001`, one round).** The three
   shells and the navbar, because 68 routes inherit them and this is where one
   decision reaches every screen. **And the finding sharpened on reading the
   requirement**: `FR-NAV-001` is a **P1** stating that the primary navigation
   **MUST expose exactly five entry points — Today, Inbox, Projects, Teams,
   Search** — its status is `Implemented`, and its *Acceptance* is the
   sentence *"navigation renders five entries"*, which `§10.35`'s own table
   already records as **a restatement nobody can check**. So nothing has ever
   verified the five. Measured against the source: **none of the five is
   visibly named at every width**; `Inbox` is an unlabelled 18 px glyph,
   `Projects` is reachable only through the brand link, `Today` and `Teams`
   are in the dropdown, `Search` is `hidden sm:block`, and **`Settings` is
   exposed although it is not one of the five.**

   **The architect's design decision, which the previous entry wrongly handed
   up**: *expose* means **visible and named, without an interaction**. Design
   authority is the architect's; the owner authorizes scope. The five become a
   labelled row, the bell keeps its badge and gains its word, `Projects` stops
   depending on a logo, `Settings` moves to the user dropdown with Sign out,
   and below the collapse threshold the five sit behind one control labelled
   with a **word** rather than the reader's username. The round also writes the
   **locatable** acceptance the requirement has never had.
2. **User workflows.** The paths across those views — register → first project
   → board, and the daily loop through `/today`. **Not measured.** `§10.15`
   records that this project does not execute rendering; `browser-checks`
   already sweeps 19 pages at 5 widths, so the fixture exists and the reading
   does not.
3. **Each view, in the order the evidence gives.** The ninety sites are not a
   defect list — they are a **map of where secondary information has
   accumulated**: `me.rs` **20**, `sprints.rs` **18**, `issues.rs` **18**,
   `teams.rs` **10**, then a tail of ten files with four or fewer. **Fifty-six
   of the ninety are in three files**, and the densest is the screen a user
   opens first. In each view the question is *does the reader need this at
   all* — and only then, if it stays, how it should read.

**The conjunction rule is not discarded; it is demoted.** `text-xs` with the
muted tier is still the least legible thing this product renders, and the
measurement stands (**90** sites at 12 px and 5.15–6.36:1, against a
`NFR-A11Y-005` bar of AA that the project already exceeds to **AAA** on touch
targets). But it belongs **after** the views are decided, as a floor that stops
the next drift — **rule after design, not instead of it.** Adopting it first
would have frozen ninety decisions nobody had made.

**This is order, not dates.** A row's number changes when something
lands ahead of it, and the change is recorded here rather than argued
from memory.

**Shipped and removed from this table**: `0.52.0` (the guards
themselves) on 2026-10-14. A row leaves when the release is **cut**;
what it contained is in `CHANGELOG.md` and in the specification's own
baseline rows, which is where release history belongs.

**Shipped 2026-11-03**: `0.60.0` (what the product
does with what the operator typed) — `RFC 022`, three work rounds
against three scoped (`CFG-001`–`CFG-003`, two of them sent back a
round: an `unsafe` block round 1 introduced, and a guard that could
not fail on the shape it existed for). One rule, stated once and
applied to the whole configuration surface: absence degrades; a
malformed present value refuses startup, by name, naming what would
have been accepted — generalising the shape `PEISEAR_SETUP`,
`JWT_SECRET` and `BIND_ADDR` already had to the four that had not,
`COOKIE_SECURE`, `RUST_LOG`, `SMTP_PORT`, `SMTP_TLS_MODE`. `§10.51`
closes with it, on a plant rather than a feeling. **`README.md`'s own
front door**, authorized separately and with no release number of
its own (`054`), lands under this cut since it merged first and had
nowhere else to go. **`DEC-055`'s own archive rollover falls due**:
ten versions move to `changelog/0.50-0.59.md`, the first move since
`0.50.0`. **What it does not fix**: `NFR-REL-007`'s new clause ships
enforced by a reader, not a check — `QS-002` is open and this
release does not wait for it; `RUST_LOG` fixed but not guarded (no
literal `env::var` for `docs_scan` rule 8 to anchor on); `§10.50`;
`§10.32`; an attended start unproven on Windows; `SMTP_TLS_MODE`'s
five undocumented aliases, deliberately not narrowed.
`changelog/0.60-0.69.md`'s own `[0.60.0]` section carries this in full. **Cut
2026-11-03**, on the owner's approval: tag `0.60.0` at `66741ae`,
signed (`gpg: Good signature`, the same key as `0.59.0`), its message
carrying the tag-pinned release-notes link — and that link read back
from the API rather than assumed, `CHANGELOG.md` at `ref=0.60.0`
resolving with `[0.60.0]` as the first dated section in it; **seven
crates on crates.io** at `0.60.0`, none yanked, each confirmed by its
own per-crate registry query — six `Published` lines again covered
seven crates, `peisear-auth` and `peisear-i18n` batched onto one, so
the line count would have read as six; **five per-platform archives
on the GitHub Release**, read from the asset list and compared **as a
set** against `install.md`'s own target table, none extra and none
missing, the `x86_64-pc-windows-msvc` `.zip` among them; the Release
body diffed against the section as it stands in the *tagged*
`CHANGELOG.md`, identical across 114 lines, with the extraction rule
itself validated first by reproducing `0.59.0`'s live body byte for
byte; `ghcr.io/nabbisen/peisear` at `0.60.0` and `latest` under one
digest (`sha256:56eb9d21`), `latest` moved off `0.59.0`'s, and
`0.59.0` (`sha256:0a5a7474`) and `0.58.1` (`sha256:1057c422`)
unchanged. All four `DEC-056` legs verified against the registries
themselves rather than from their workflows' own exit codes.

**What this cut itself got wrong**: the section is dated **2026-11-01**
and the tag is **2026-11-03** — the first divergence in at least nine
releases, where section date, tagger date and commit date had been the
same day every time. The architect wrote the date into the candidate
and did not re-date the heading when approval came two days later,
finding it only after the tag was pushed and while the crates were
publishing. **Left as tagged**, on this project's own rule that a tag
moves only before its crates are published, and because re-dating
`main` alone would leave the tagged copy and `main` disagreeing about
the one fact the heading carries. The rule it should have followed,
and the unchecked row that admits nothing enforces it, are now in
`docs/development/changelog-and-releases.md`; a `changelog_scan` rule
that would catch it is a candidate above.

**Shipped 2026-10-31**: `0.59.0` (configurations the product actually
supports) — `RFC 021`, in four work rounds (`SUP-001`–`SUP-004`).
PostgreSQL is a configuration peisear says it supports, and now means
it: `§10.48` closed (the feature forwards the driver it names, not
only the `cfg`), all 33 `peisear-web` integration binaries run
against a real `postgres:17` in CI unfiltered (nine real defects
found and fixed, none of the 33 genuinely SQLite-specific), one
documented install path (`cargo install
--no-default-features --features postgres`), one declared version
(`postgres:17`). All seven `SMTP_*` variables documented where
configuration is documented; the startup warning no longer teaches a
subset of four. **`NFR-CMP-007` is added**, on the owner's
decision of 2026-10-31 — `NFR-CMP-003` reserved that question for the
owner on the trigger this release fired, and without it 0.59.0 would
have shipped a supported configuration whose persistent state no
requirement governed. **This release's own second subject**: both
specifications' record of themselves had drifted — `external-design.md`
unamended since `0.57.0`, both Appendix C baselines stale, three
different answers to which release each document covers — found
while assembling this cut and repaired in it, backfilled rows marked
as backfilled rather than written as though produced at their own
cuts (`§10.36` instance 7). `external-design.md §1.1` no longer
describes a single-backend product, the condition `0.55.0`'s own row
stated for that description having been removed by this release's own
install path. **What it does not fix**: `§10.51` (opened by this
release — `SMTP_PORT`/`SMTP_TLS_MODE` discard a malformed value
silently where `PEISEAR_SETUP` refuses one by name); `§10.50` (no CI
job compiles for Windows outside the release tag); an attended start
unproven on Windows; PostgreSQL's one-version range; the wizard
writing a SQLite `.env` only; the container image's wizard unproven
inside the image itself. `CHANGELOG.md`'s own `[0.59.0]` section
carries this in full. **Cut 2026-10-31**: tag `0.59.0` at `602ae80`, signed
(`gpg: Good signature`), its message carrying the tag-pinned
release-notes link; **seven crates on crates.io** at `0.59.0`, none
yanked, each confirmed by its own per-crate registry query rather
than from the publish command's exit code — which mattered here,
because `peisear-auth` and `peisear-i18n` published on one line
together, so six `Published` lines cover seven crates and the line
count would have read as five; **five per-platform archives on the
GitHub Release**, read from the asset list and matched against
`install.md`'s own target table with no extra and none missing, the
`x86_64-pc-windows-msvc` `.zip` among them; `ghcr.io/nabbisen/peisear`
at `0.59.0` and `latest` under one digest (`sha256:0a5a7474`), with
`0.58.1`'s own digest unchanged (`sha256:1057c422`). All four
`DEC-056` legs verified against the registries themselves rather
than from their workflows' own exit codes, and the archive count read
from the asset list — the check `0.58.0` taught, whose own record was
one sentence away from claiming five when the Release carried four.

**Shipped 2026-10-29**: `0.58.1` (the terminal nobody is reading) —
`RFC 020` §7 (amended), `§10.49`, in two series rounds against two
scoped (`TTY-001`, `TTY-002`; `TTY-002` earning a round of its own
after its first review found the fix proven by hand but not yet
guarded). `should_run_wizard`'s own predicate asked whether a
terminal was attached, not whether anyone could answer it:
`stdin_is_terminal` replaced with `can_prompt` — `PEISEAR_SETUP`
first, then a terminal, then, on Unix, the kernel's own
foreground-process-group test (`tcgetpgrp` against `getpgrp`, the
same comparison it makes before raising `SIGTTIN`). The same cause
cost `0.58.0` its own Windows archive (`Start-Process`'s console is a
terminal nobody will ever type into); the release walkthrough is now
two cases named for the property each proves — an unattended start
serves, an attended start prompts — and `test.yml` gained case 7, the
first automated check for this entry's own defining case, seen red on
a planted predicate and green at the commit that shipped.
**`0.58.0`'s own `CHANGELOG` claim was wrong in a third shape**,
corrected forward in `[0.58.1]` rather than rewritten. **Nothing a
configured instance runs moved** — the predicate change is reached
only where no configuration exists, the same cases `WIZ-001`'s own
suite already proved untouched. **What it does not deliver**: an
attended start prompting stays unproven on Windows, five diagnosed
attempts named in `release.yml`'s own comment; no CI job in this
repository compiles for Windows outside the release tag, carried as a
finding for the architect's own next proposal. `CHANGELOG.md`'s own
`[0.58.1]` section carries this in full. **Cut 2026-10-29**: tag `0.58.1` at `60a0684`, signed
(`gpg: Good signature`); seven crates on crates.io, none yanked;
**five per-platform archives on the GitHub Release**, one per target
in `install.md`'s own table, the `x86_64-pc-windows-msvc` `.zip`
among them; `ghcr.io/nabbisen/peisear` at `0.58.1` and `latest`
under one digest (`sha256:1057c422`), with `0.58.0`'s own digest
unchanged. All four `DEC-056` legs verified against the registries
themselves rather than from their workflows' own exit codes — and
the archive count read from the asset list, which is the check
`0.58.0` taught: that release's record was one sentence away from
claiming five when the Release carried four.

**Shipped 2026-10-28**: `0.58.0` (the first thing it says) — `RFC 020`,
in five rounds against three scoped (`WIZ-001`–`WIZ-005`, two of them
added under the standing exception after reviewing the shipped wizard
against the owner's own philosophy, each time finding a real defect).
A first run with no configuration asks two questions with working
defaults — where the database lives, what address to listen on — and
makes three statements — the generated signing key and where it is,
the cookie flag and how to turn it on over TLS, the `.env` written and
where — then writes the file it describes, so the file and the
explanation cannot disagree. Skipped where a prompt would be an
outage **in the two shapes it was tested in** -- no terminal, or
configuration already exists -- proven by a CI walk including a real
pty. **It is not skipped in a third shape, and that is a defect this
release shipped**: see the cut record below. **`RFC 020` §2's own test of itself,
answered honestly**: one of the three defects that motivated this RFC
is prevented — `§10.40`, a copied `.env.example` placeholder, cannot
happen on a path that never copies that file — and that defect was
already closed in 0.53.0, so what this release adds is that the copy
step is no longer needed, not a fix for something open. The other two
are untouched: documentation drifting from the binary's own output is
a prose/code gap a wizard does not read or write, and an install
producing no assets is a packaging defect a wizard runs too late to
see. **Nothing a configured instance runs moved** — the piped and
terminal/configured CI cases assert byte-identical startup output to
before this release, and `WIZ-001`'s own predicate and `WIZ-004`'s
`listening`-wait were each seen to fail on a planted regression at
least once this series. **What it does not deliver**: seven `SMTP_*`
variables remain documented nowhere operator-facing, only in
`peisear-notify`'s own rustdoc; the wizard is proven on a GitHub
runner's pty, not inside the published container image, which is the
one place `WIZ-001` said the difference matters most; the two
questions cover two of the four variables `Config::from_env` reads —
`JWT_SECRET` is generated, `COOKIE_SECURE` a commented statement, both
deliberately not configured by a question. `CHANGELOG.md`'s own
`[0.58.0]` section carries this in full.
**Cut 2026-10-28, incompletely**: tag `0.58.0` at `54512ba`, signed;
seven crates on crates.io; `ghcr.io/nabbisen/peisear` at `0.58.0` and
`latest` (one digest, `sha256:4bd0dcde`, under both tags). All four
`DEC-056` legs verified against the registries themselves rather than
from their workflows' own exit codes. **Four per-platform archives,
not five.** `docs/getting-started/install.md`'s own table offers
`peisear-<version>-x86_64-pc-windows-msvc.zip`; the `0.58.0` Release
does not carry it, and `0.56.0` and `0.57.0` both did. This is
the class `§10.41` names — an install path the artefact cannot
satisfy — recurring in a new shape, and a platform regression. (That
entry is **closed** and stays closed; it was already ruled
not-reopened for an earlier recurrence. The wording here first said
"`§10.41` ... live", which cited a closed entry as open — corrected
2026-10-29.)

*Why it is missing, and the defect behind it.* The `Release` workflow's
Windows job built and packaged the archive, then failed its own
walkthrough: `Start-Process` gives the child a fresh console, so
`stdin` is a terminal, so the wizard ran, so the process sat at *Where
should the database live?* until the health check gave up after thirty
seconds. The upload and attach steps never ran. **The cause is not
Windows.** Measured twice on Linux at this tag, in an empty directory
with no `.env` and none above it, started the way an operator starts a
server -- `./peisear > out.log 2>&1 &` from an interactive shell:
`STATE=T`, `WCHAN=do_signal_stop` (stopped by `SIGTTIN`), nothing
listening on 3000, no `.env` written, and the only trace a question in
a log file. `should_run_wizard` is `stdin_is_terminal && !configuration_exists`,
and `stdin_is_terminal` answers *is a terminal attached*, not *can a
human answer now*. A background job, and a detached Windows console,
are both terminals nobody is reading. There is no escape hatch: no
flag, no environment variable -- the binary parses no arguments at all
-- so an operator who meets this has no documented way past it but to
answer in the foreground or hand-write `.env`, and nothing on screen
says so. Registered as `§10.49`; `0.58.1` is proposed above.

*The commit that first wrote this paragraph's place in the file is
titled "0.58.0 released", which at the time it was not; the title is
pushed history and is corrected here rather than rewritten.*

**Shipped 2026-10-24**: `0.57.0` (the specification checks itself) —
`§10.42`'s own argument, acted on, in five rounds (`SPEC-001`–`SPEC-005`,
two of them added after the series was scoped as three). `spec_scan`
reads `requirements.md` and `external-design.md` mechanically for the
first time: the two citation rules, Appendix A checked against its own
rows and against the 168 real entries, the status vocabulary closed,
and eight test-count citations held to the runner. **The first reading
found more wrong than expected**: thirteen dangling `§10.N` citations,
nine stale Appendix A areas, a vocabulary with two spellings of one
status and no column for another, and three wrong test counts of
eight — all four found and fixed in this release. **Nothing a user
runs moved** — every file this release touches is the guard module
itself, its own tests, `test.yml`, and the two specification documents.
**Cut 2026-10-24**: tag `0.57.0` at `12c94a2`, signed; seven crates on
crates.io; five per-platform archives on the GitHub Release;
`ghcr.io/nabbisen/peisear` at `0.57.0` and `latest`. All four
`DEC-056` legs verified against the registries themselves rather than
from their workflows' own exit codes.

**Shipped 2026-10-17**: `0.53.0` (the first five minutes), all four
`DEC-056` legs, seven crates on crates.io, five archives on the
Release and `ghcr.io/nabbisen/peisear` at `0.53.0` and `latest`.

**Shipped 2026-10-22**: `0.56.0` (the conformance suite and the
operations story) — `RFC 018` P4, in six rounds (`CON-001`, `CON-002`,
`CON-005`, `CON-006`, `CON-003`, `CON-004`; scoped as four, two more
earned rounds of their own after production defects the series' own
widening surfaced). Both backends now green on `peisear-storage`'s own
suite and the 37 lock tests, in CI, on every push; `NFR-CMP-003`
restated for the SQLite backend. **Nothing an existing SQLite operator
runs moved** — `DEC-007` at 515 unchanged across the whole series,
`migrations/` byte-identical to `0.55.0`, walked from a real `0.55.0`
install. **What it does not deliver**: PostgreSQL is still not a
supported configuration — 298 of `peisear-web`'s 335 integration tests
have never run against it, among them the only tests proving two
**P0** privacy controls; `CHANGELOG.md`'s own `[0.56.0]` section states
this plainly, as the release whose subject is a second backend should.
**Cut 2026-10-22**: tag `0.56.0` at `d259dcc`, signed; seven crates on
crates.io; five per-platform archives on the GitHub Release;
`ghcr.io/nabbisen/peisear` at `0.56.0` and `latest`. All four
`DEC-056` legs verified against the registries themselves rather than
from their workflows' own exit codes.

**Shipped 2026-10-20**: `0.55.0` (a second backend that runs) —
`RFC 018` P3 and the queries its own phase table had no home for, in
four rounds. All four `DEC-056` legs: seven crates on crates.io, five
archives on the Release, `ghcr.io/nabbisen/peisear` at `0.55.0`.
**Nothing an existing SQLite operator runs moved** — the migration
count was 22 before the candidate and 22 after, walked from a real
0.54.0 install. **What it does not deliver**: `peisear` has no
`[features]` section, so every archive, the image and
`cargo install peisear` build SQLite only; the backend is real code
reachable by building `peisear-storage` yourself, and `RFC 018` P4 is
where the conformance suite and the operations story land.

**Shipped 2026-10-18**: `0.54.0` (the dialect seam), `RFC 018` P1 + P2
— coded trigger errors (`0022`, matched by bracketed code rather than
prose), the `postgres` feature publishing for the first time (no
implementation behind it yet; `RFC 018` P3 is where one lands), and
`docs_scan` rule 7. All four `DEC-056` legs: seven crates on crates.io,
five archives on the Release, `ghcr.io/nabbisen/peisear` at `0.54.0`
and `latest`. **The first release this project has ever asked an
existing database to upgrade** — `0022`, walked from a real 0.53.0
install from crates.io before the tag and again independently at
review, with the original session's cookie still authenticating after.

*This sentence was written by the candidate, before the legs ran, and
is true only because they then succeeded.* `0.53.0`'s note two
paragraphs down records the same thing going the other way. **A row
leaves, and a "shipped" line lands, when the release is cut** — and
this is the second release where the candidate did it at the
candidate. The next `REL-` handoff states it as an exit condition
rather than a warning in prose.

**Its row was removed on 2026-10-15, restored on 2026-10-17, and
removed again when the release was actually cut.** The candidate removed it under exit criterion 8, which
says *as of the tag* — and legs 1 and 2 did run, so the tag exists.
But `DEC-056` is four legs and leg 3 failed (`§10.44`): nothing was
published and no Release was created. **A row leaves when the release
is cut, not when the tag is written**, and criterion 8 is reconciled
at the cut rather than at the first leg. Recorded rather than quietly
restored, because for two days this table said a release had shipped
that had not — and the second removal, above, is the one that was
earned.

**Why `RFC 017` moved off 0.52.0, kept for the record.** `RFC 018 §8` was written when the
answer was *"0.51.0 is documentation accuracy and 0.52.0 is `RFC
0017`"*. 0.51.0 then found two things it could not absorb: a helper
five guards had copied naively, so that `touch_target_scan` — a guard
`NFR-A11Y-007` depends on — reported clean on five files it could not
read, and a rule enforcing the spelling of what it bans rather than the
thing. Both are guard infrastructure, both were named in 0.51.0's own
changelog as carried, and **a guard that cannot see its subject should
not queue behind a release about installation.** The cost is named
rather than hidden: every row below moves one release later, and
`RFC 018`'s P1 now waits three releases longer than it needs to rather
than two.

## Release cycle

### Entry — before implementation starts

1. Governing RFC is in `rfcs/accepted/`. **An RFC may be as short as its
   decision** — nothing here requires the length of a large one, and a short
   RFC in `accepted/` meets this criterion exactly as a long one does.
2. Its open questions are resolved, or defaulted and recorded.
3. Handoffs exist under `rfcs/handoffs/NNN-slug/`.
4. The previous release's requirements amendments have been applied.

**Criterion 1 was unmet and unmentioned for six consecutive series** —
`063`–`068`, the releases `0.65.0` through `0.70.0`, which cite no RFC
anywhere in their directories and nowhere waive the criterion. All six were
the architect's. **And the practice is older and wider than those six, which
is the part worth being accurate about**: `rfcs/README.md` labels **19 of the
41 handoff series its index lists "Not RFC-governed"**, openly, going back to
series `013` — and that index **stops at `036` while 75 series directories
exist**, so it describes well under half of them and the real proportion is
unmeasured. So what was new in `063`–`068` was the **silence**, not the practice —
and the ruling below ends the practice itself from series `069` on, which is
why the check is floored there rather than applied backwards. **The owner settled the question it raised on 2026-11-26:
an RFC is required; a register entry may not govern a series.** The reasoning
is the gate's purpose — criterion 7 is the owner's gate *after* the work, and
criterion 1 is his only gate *before* it, so admitting a document the
architect writes himself alongside the work would leave him his own authority
before the fact. *What ships next*'s column header, which read **Governing
document** and was the entire surface of the disagreement, now reads
**Governing RFC**.

**And the criterion is to become machine-checked rather than remembered**:
a series directory's `README.md` must name a path under `rfcs/accepted/` that
exists, **floored at series `069`** so that `063`–`068` stay on the record
rather than being papered over by a baseline. **Written and shipped at `0.76.0`** as `DOCS-011`'s
`entry_criterion_scan`, 9 tests — this line read *“scheduled, not yet written”*
until 2026-12-05, one release after it was written. It follows the same ruling as
the withdrawn criterion 9 below: a guarantee belongs in a job that runs itself.

### Exit — before the release is cut

1. Every handoff reviewed and accepted, and committed as **one commit per
   handoff, in dependency order**. Splitting review units without splitting
   commits leaves the split notional — the reviewer cannot tell one unit's
   work from another's.
2. `cargo fmt --check`, `cargo clippy -D warnings`, and the full
   per-crate test suite pass, **with captured logs**.
3. Requirements amendments applied; nothing left recorded
   `Divergent` without a compliance-gap entry.
4. `CHANGELOG.md` records the *why*, not only the what.
5. Affected documentation updated in the same release.
6. Tarball built and extraction verified.
7. Release recommendation issued; **owner approves**. **This is the cut
   approval, and it is not the same decision as authorizing the row in
   What ships next** — see the note above that table.
8. **What ships next** reconciled — the shipped row removed, the
   remaining rows' numbers and blockers correct as of the tag.
*There is no criterion 9.* One was drafted on 2026-10-15 — *walk the
documented start before every tag* — and **withdrawn before first use,
on the owner's reading of this project's own philosophy**. The property
it wanted is real and is now `NFR-REL-011`, enforced by CI rather than
by a person: a reader following a written instruction must reach a
working instance. **A guarantee belongs in the specification and in a
job that runs itself, not in a checklist someone remembers.** The
reasoning, including what the first draft got wrong, is in that
entry.

Criterion 2 is the one that has historically failed. It is a gate,
not an aspiration.

## Unscheduled work

Known rough edges on things already shipped — not a handoff yet, and
not a deferred future feature (`§11` of the requirements specification
covers those: features accepted in principle but not built, a
different thing from a known imperfection in what already ships).
Each line: what, why it isn't scheduled yet, and whose call it is.

| What | Why not now | Whose call |
|---|---|---|
| **Two `peisear-storage` test modules share one physical database and collide on hand-written primary keys — the only thing `--test-threads=1` is measurably buying.** Measured by `PIN-001`, 2026-12-24: of the **45** pinned run lines in `test.yml`, **43** are clean unpinned at 20 runs each (780 runs, 0 failures, 0 pool-acquire timeouts) and **2** fail reproducibly — `peisear-storage --lib` under `postgres` and under `mariadb`. **The cause is not concurrency.** `dialect::postgres_tests` and `dialect::mariadb_tests` each call their own `migrated_pool()`, which reads `DATABASE_URL` straight from the environment rather than `CON-003`'s `connect_isolated_test_database`, so every test in the module shares one database; several insert rows under fixed, hand-written primary keys (`"i-not-first"`, `"i-self-parent"`, `"i-parent-1"`), and run in parallel two of them collide on the primary-key constraint. Read at source at review (`postgres_tests.rs:19-21`). | **The answer already exists one module over**, which is what makes this small: `connect_isolated_test_database` is the per-test database `CON-003` built for exactly this shape, and `pool.rs:458` records why — a shared truncated database was rejected there because *“correctness would depend on `test.yml`'s own `--test-threads=1` rather than on the fixture itself”*. These two modules are the case that decision did not reach. **Not folded into `0.84.0`**: `RFC 036 §7` bars this series from shipped-behaviour and workflow changes, and the fix is only worth making beside the decision it enables — **whether the pin comes off**, which is a later release's question under its own short RFC and needs `.github/workflows/test.yml` and `.github/CONTRIBUTING.md` to move in one commit or the documented command and CI's diverge. **Nothing in the product is affected**: this is two test modules' fixtures, and the pin means no release has ever run them in the failing shape. | **The architect's to scope, the owner's to schedule**, and it is the one piece of deferred work `0.84.0` created rather than closed |
| **`ROADMAP.md` records the history but has stopped being readable as a plan.** The owner raised this 2026-12-16 and the file measures him right: its four longest table cells are **29,747**, **12,701**, **11,103** and **10,013** characters — single lines, each built by *appending* a correction to the claim it corrects rather than replacing it, so a reader must reconstruct the current state from a sediment of dated notes. **Exit criterion 8 already removes a row at its own cut**, so the structural half of this exists; what is missing is a rule for what a row may accumulate while it is open. | **The architect's recommendation, for the owner to schedule**: one rule — *a row states the decision and its current state; a correction replaces the claim it corrects, and the superseded measurement goes to the release's own CHANGELOG entry or goes away* — plus one pass applying it. **Not a rewrite of the history**: the cut-time summaries are the history and they stay. Scoping it is the architect's; the pass itself is architect work, not the dev team's, because every judgment in it is about what a decision now means. | **Owner** to schedule; architect to scope and to do |
| **The documentation has never been audited as a whole, only page by page as a unit happened to open one.** The owner raised this 2026-12-16: are the pages modular, current, and free of stale or wrong statements? **The evidence that a survey would find more is this week's own record** — three false statements were found by reading a page from the top rather than by any check: `scaling.md` inviting multi-instance in a second place, `background-jobs.md`'s lead paragraph calling a shipped dispatcher future work, and `configuration.md`'s SMTP section describing only the unset case. **Population, counted**: 32 markdown pages under `docs/` outside the specification history. | **The architect's recommendation, for the owner to schedule**: a leg of its own with a governing RFC, because an unbounded *"audit everything"* is the scope this project's stopping rule exists to prevent. The RFC decides three things — **what counts as stale** (a statement a reader would act on that is no longer true, not a wording preference), **report versus repair** (a false statement is repaired in-unit; anything structural is reported and scheduled), and **a counted population with a floor**, so the audit cannot pass having read almost nothing. **The dev team is the right instrument**, exactly as the owner suggested: every one of this week's three findings came from a unit reading a page the way a reader does. | **Owner** to schedule; architect to scope; **dev team to execute** |
| **`background-jobs.md`'s *"What runs"* describes a background surface that is one release behind the code.** Its opening sentence is *"One tokio task: `snapshot_loop`"* and `jobs::spawn_all` spawns **two**; `STO-002` round 2 corrects that sentence and deletes the *"Notification dispatch … Ships with the planned notification surface work"* bullet, which describes shipped code as future. **What round 2 deliberately does not do** is describe the dispatcher properly — its channels, the per-user preferences, the 24-hour cooldown, the one-event-at-a-time consumer — which is what the section would need to be true rather than merely not false. | Found by `STO-002` and **correctly left alone**: the handoff licensed one named bullet, and a documentation unit that rewrites two sections because it noticed them is the scope growth the stopping rule exists to prevent. The minimal corrections were authorized by the architect at review; the rest is a page subject of its own. | Architect to schedule; it belongs to whichever unit next has a reason to open that page, not to a round of its own |
| **A bare `apt-get update` in the PostgreSQL gate makes that job depend on every repository in GitHub's runner image.** Measured 2026-12-14 from the job's own step log: run `49205774312`, step *"Install a pg_dump/pg_restore matching the service container's own major version"*, `E: Failed to fetch https://packages.microsoft.com/ubuntu/26.04/prod/dists/resolute/InRelease  403  Forbidden` → `exit code 100`, on a commit whose diff was an RFC correction and three handoff files. **The repository is in the runner image; this project neither adds it nor uses it.** The step adds the PGDG repository and then runs a bare `sudo apt-get update`, which apt treats as fatal when any configured repository fails. Re-running the job alone was green, so the 403 was transient. | **One occurrence, and a re-run cleared it** — so this is a hardening note, not a defect: scoping the update to the list file the step just wrote (`-o Dir::Etc::sourceparts=/dev/null -o Dir::Etc::sourcelist=…/pgdg.list`) would make the step depend only on the repository it needs, without masking a failure of *that* one. Not done here because `RFC 036 §7` bars series `080`'s units from touching the workflow, and a gate edit must be run as a gate — which for this step means CI, with its own service container. | Architect to schedule; it belongs to whichever unit next touches that step, the same way the stale *"20 of 35 targets"* comments do |
| **CORRECTED 2026-12-24 at `0.84.0`: the budget this row is measured against is no longer the harness's.** `FIX-001` (`111ac5c`, 2026-12-12) gave the fixture `acquire_timeout = 30s` — `SqlitePoolOptions`' own default, left in place for a stated reason — in place of `pool::connect`'s **5s**, which is the *product* default tuned for a 5–30-user node. **Both occurrences below predate that change**, so the arithmetic in this row (5.14s against a 5s budget) describes a harness that no longer exists, and **this row's own proposed remedy — *raise the acquire budget for the test harness specifically* — shipped in the same release that recorded the row.** `PIN-001` measured **0 pool-acquire timeouts in 780 unpinned runs** on the 30s harness, counted in their own column apart from test-logic failures. **The architect cited this row at `PIN-001`'s handoff without checking that `FIX-001` had moved the number**, which is how it survived two releases. **The history below is kept as written.** **The test fixture's connection pool times out acquiring a connection, and it turned a CI job red on an innocent tree.** Measured 2026-12-12 from the job's own log: three `sprint_plan` tests panicked at `crates/peisear-web/tests/common/server.rs:96` with *"pool timed out while waiting for an open connection"*, `30 passed; 3 failed` in 89.76s, on a commit whose diff was one boolean in a renderer. Re-running that one job was green. | A suite that can need a retry is a gate nobody should cite, and exit criterion 2 is the one that has historically failed — so this is the architect's recommendation for the **first** unit of the next release rather than a line to carry. It is not scheduled because a release row is the owner's to authorize. | **Owner** to schedule; architect to scope |
| **RESOLVED 2026-12-24 at `0.84.0`** by `FIX-004` round 3: one `tracing::Dispatch` registered for the process's lifetime in `TestApp::spawn`, never anyone's default, so no callsite caches `Interest::never()` for lack of a claimant — **410 unpinned runs, 0 failures**, against a measured ≈2.3% residual after rounds 1–2 and ≈9% before them. Two per-test warm-ups, a `rebuild_interest_cache()` call and the `tracing-core` dev-dependency went with it. **The history below is kept as written.** **`smoke.rs`'s log-capture race, the other flake this project has learned to expect.** `a_distinctive_password_never_reaches_storage_or_logs` fails intermittently under default parallelism and passes single-threaded; it was named in every review package of series `079` and fired once more during it. | Same reason as the row above, and the same recommendation: the two together are what makes a full-suite claim need a caveat. Reproducing it reliably is the first piece of work, not fixing it. | **Owner** to schedule; architect to scope |
| **Three labels in a gate file understate or misstate what the gate runs.** Two comments say *“20 of 35 targets pass”* and all 35 now pass — `.github/workflows/test.yml:1487` and `:1661`. **And the MariaDB job is *named* `peisear-storage (mariadb feature, real server)` while its own step at `:1798` derives every `peisear-web` integration target from `cargo metadata` and runs all of them against a real server** — found 2026-12-15 while verifying `STO-003`'s claim that *“both are proven against a real server in CI”*, which turned out to be **truer than the job's own name**. Corroborated three ways: `ISO-001`'s CI log reads *“all 35 peisear-web integration targets passed under mariadb”*, and `ISO-002` and `ISO-003` swept 35/35 and 36/36 against both real servers. | Found by `ISO-001`, which **correctly declined to edit it on a tangent** — it is unrelated to isolation and the unit would have widened. It is a false statement in a **gate file**, where a reader looking for current coverage is most likely to trust it. | Architect to schedule; a one-line correction, but it belongs to whichever unit next touches that step rather than to a round of its own |
| **`backup.md`'s “Offsite rotation” `rsync` line is the one documented procedure CI does not prove**, which is why `NFR-REL-013` ships **`Partial`** rather than `Implemented`. | `BAK-002` surveyed the page section by section and recorded the gap in the requirement's own status line rather than claiming the requirement true — the right call. Proving the line means inventing a real remote target and proving something about `rsync`, not about peisear. | **Still the owner's, and now named inside a requirement rather than only here.** `0.78.0` created `NFR-REL-013` (`BAK-002`, `RFC 032`) and shipped it **`Partial`** precisely so this line is a *stated exception* instead of a silent gap: the requirement's own status says which line is unproved and why proving it would mean inventing a real offsite target to demonstrate nothing peisear-specific. The architect put the alternative — **remove the line**, on `RFC 021` `§2`'s ranking of invisible above oversold — to the owner at the `0.78.0` recommendation, 2026-12-10, and it was not answered; the cut was approved with `Partial` standing, which is honest either way and blocks nothing. Open, and still the owner's call rather than the architect's. |
| **MariaDB's isolation level is set with `SET SESSION`, so a pooled connection carries it after the guarded transaction ends.** The two production transactions that bypass `begin_guarded` — `teams.rs:281` and `users.rs:137` — therefore run at a level that depends on connection reuse history. | **Measured in review: neither depends on it.** `teams::create` is two `INSERT`s with no read; `change_password` reads only its own uncommitted write, as its own doc comment states. So there is **no failure scenario** — but `NFR-CONC-008`'s “one stated level” is true of *guarded* transactions specifically. A `PoolOptions` `after_connect` hook would make it uniform across all 17 transaction sites and cost one round trip per *connection* instead of per *transaction*; `pool.rs` has no such hook. | Architect to schedule if ever; a design note for whoever next touches `pool.rs`, explicitly **not** a correction to `ISO-001` |
| **RESOLVED 2026-12-21 at `0.83.0`, and this row said otherwise for a day.** The one sentence this row's own last clause left open — *“what remains is at most one sentence's wording”* — is what `CTR-001` rewrote under `RFC 043`: the refusal now reads *“is not a recognised **option** -- peisear's recognised options are…”*, which enumerates flags rather than arguments, and every positional argument the server ignores is now **logged by name, in order, before `starting peisear`** — verified in the packaged binary at that release's exit criterion 6. Criterion 8 reconciled the plan table at the cut and did not reach this table; marked here 2026-12-22 while scoping `0.84.0`. **The history below is kept as written.** **A positional argument is silently ignored and the server starts, while the binary's own message states a complete contract.** Measured 2026-12-08 on `0.77.0`'s extracted release archive: anything beginning with `-` is refused by name and exits `1` (`--vrsion`, `-x`, `--<0xFF>`), but `peisear foo`, `peisear /etc/passwd` and a bare `0xFF` byte are **ignored** and the server starts — exit `124` under `timeout`, having logged `starting peisear`. The refusal message reads *“peisear accepts --version/-V and --help/-h”*, which is a complete enumeration the code enforces only for dash-prefixed arguments. So `peisear serve`, or a config path a reader expects to be read, gets a server that started and ignored them. | Pre-existing and shipped in every release carrying this binary; **found by `0.77.0`'s exit-criterion-6 walk rather than by any check**, which is the point — no automated check walks the released artefact's argument surface. The `0.74.0` candidate's own `exit 1  refused by name` line is consistent with the flag-shaped case and is **not** contradicted; what no walk had covered is the positional case. Not folded into `0.77.0`: found after the population went green, and unrelated to MariaDB. | **Withdrawn 2026-12-08, and this row is the correction.** It was moved into `0.78.0` on the owner's second axis, then measured against `RFC 026` `§4.2`, which decided exactly this: *“Anything that is not a leading `-` is left alone, so no existing invocation changes behaviour”*, and which separately **rejected** a subcommand space. The behaviour conforms to its governing document; what the architect called a defect was a contract he had inferred from the refusal message instead of reading. **What remains is at most one sentence's wording** — whether *“peisear accepts --version/-V and --help/-h”*, printed while refusing a flag, could be read as enumerating every accepted argument rather than every accepted flag. Not scheduled, and not a defect |
| **The PostgreSQL install walk carries the collision hazard its MariaDB sibling removed.** `MDB-010` gave the MariaDB walk a scratch `install_walk` database of its own; the PostgreSQL walk (`test.yml:1304`, `SUP-003`) reuses the job's own `DATABASE_URL` and registers a fixed address — `postgres-walk@example.com` — into the same database the integration suite has just finished using. | Low probability, because the suite's own addresses are generated, and nothing has failed on it. It is the same class the newer unit avoided, and the asymmetry is now visible in one file. **Recorded here because the `MDB-010` review and its commit message both said it was recorded here and it was not** — the row is the correction. | Architect to schedule; changing the PostgreSQL job to tidy after a MariaDB unit was not scope the owner authorized |
| **`backup.md`'s SQLite procedure is not executed anywhere.** Measured 2026-12-07: `test.yml` proves `backup.md`'s PostgreSQL commands against a real server (`CON-004`), and **nothing runs the SQLite ones** — no `sqlite3 … ".backup …"`, no `VACUUM INTO`, no restore, in any workflow. It is the page's main body and the default backend's only documented procedure, and it predates `CON-004` by many releases. | Found while re-scoping `MDB-009`, and deliberately not folded into it: `MDB-009` is about the backend this release makes installable, and widening it to the default backend's procedure would be the scope growth the stopping rule exists to prevent. No measurement says the SQLite commands are wrong — `sqlite3 ".backup"` is a single documented call, far simpler than a `pg_dump`/`pg_restore` round trip — so this is an unproved claim, not a known defect. | **Shipped in `0.78.0` (`BAK-002`, `NFR-REL-013`), 2026-12-10.** `test-backup-sqlite` now runs this page's own "Online backup", "Restore" and "Cold backup" commands against a real database file and reads the row back, key file included. The requirement it created ships **`Partial`**, naming the one line still unproved — the "Offsite rotation" `rsync` to a placeholder host — rather than claiming closure. |
| **`backup.md` tells a PostgreSQL operator to put their password in `argv`.** Its PostgreSQL section documents `pg_dump "$DATABASE_URL"`, and `DATABASE_URL` carries the password, so it lands in the process list and in shell history. Found 2026-12-08 while reviewing `MDB-009`, whose own CI step **declines** the equivalent (`MYSQL_PWD` rather than `-p`) with an inline comment saying why — *“keeps the secret out of the process list.”* So after `MDB-009` the two sections will differ: MariaDB's documents the safer form, PostgreSQL's the exposed one. | Shipped and pre-existing — `pg_dump` has accepted this shape since the section was written, and nothing is broken. It is a hygiene asymmetry, not a defect, and the fix touches a shipped operations page plus the CI step that proves it, so it is not a one-line change. Under the stopping rule it was found after the population went green. **Deliberately not folded into `MDB-009`**: that unit is about the backend this release makes installable. | **Shipped in `0.78.0` (`BAK-001`, `NFR-SEC-008`, `RFC 032`), 2026-12-10.** The PostgreSQL section now builds a password-stripped connection string and passes the credential through `PGPASSWORD`, and the absence from `argv` was confirmed with `strace -e trace=execve` against a real server for both the dump and the restore rather than inferred. **The round found a second shape nobody had scoped**: a `DATABASE_URL` carrying *no* password, where the first fix exported the username as `PGPASSWORD` and would have overridden a working `.pgpass` — caught by running the published block, fixed in `BAK-003`, never released. |
| **`scaling.md` is 19 PostgreSQL mentions to 0 MariaDB, and the architect's judgment is that it is not owed a section in `0.77.0`.** `MDB-009` item 6 required the dev team to *measure and report* this page rather than write it, and they did: every lever past SQLite — replication, point-in-time recovery, a managed backup story, multiple instances sharing data — is framed exclusively as *“the PostgreSQL line”*, so a MariaDB reader at the strain edge SQLite's own signs describe cannot tell from this page whether MariaDB is a lever they have. **The `0.77.0` criterion 5 sweep found two more pages of the same shape**, measured 2026-12-08 across every page under `docs/`: `operations/background-jobs.md` (1 PostgreSQL mention, 0 MariaDB — *“PostgreSQL multi-instance”* as the only named multi-instance story) and `guides/README.md` (1 / 0 — an illustrative list of optional capabilities naming the PostgreSQL backend). Both are **silent about MariaDB rather than wrong about it**, which is why neither blocked the cut; `architecture/crate-boundaries.md` was in the same sweep and *was* wrong — it enumerated the storage crate's Cargo features without `mariadb` — so it was corrected inside `0.77.0` instead. | **`NFR-CMP-004`'s trigger names `backup.md` and only `backup.md`**, so nothing obliges this page in this release, and by `RFC 021` `§2`'s own ranking the page is *silent* about MariaDB rather than wrong about it — invisible, not oversold, which that ranking calls the better failure. Writing it would also be the scope growth the stopping rule exists to prevent, one round after the owner re-authorized the row for a reason that was measured. | **Still open at the `0.78.0` tag, and not written.** `0.78.0` edited this page — its contention lever now names the `503` and records that the five-second bound reaches all three backends — but **the MariaDB silence is untouched**, and that was deliberate: the release's subject was contention, and writing a backend-comparison section inside it would be the scope growth the stopping rule exists to prevent. Unchanged in substance: the page is *silent* about MariaDB rather than wrong about it, which `RFC 021` `§2` ranks the better failure. Architect to schedule; the report that would start it already exists. |
| **Four questions `MDB-007` left open, one subject.** (a) The `1020` retry is **silent** — 9 retry sites, 0 logging calls, measured 2026-12-07 — so an operator cannot tell a deployment that never retries from one retrying nine times a request. (b) **What any backend should answer a caller whose contention budget is exhausted.** MariaDB's tenth retry and SQLite's expired 5-second `busy_timeout` both land on `StorageError::Database` → `Internal("database error")` → a `500`, and `SQLITE_BUSY` is handled nowhere; a deterministic conflict is available instead. (c) **The isolation divergence**: measured 2026-12-07, `mariadb:11` defaults to `REPEATABLE-READ` and PostgreSQL to `READ COMMITTED`, this crate sets no isolation level anywhere, and `1020` is a *consistent-read* error — so the retry may be compensating for a divergence removable at its source, in the same `begin_guarded` body that already sets `innodb_lock_wait_timeout`. **Not asserted, to be measured.** (d) `teams::update_role`/`remove_member` take the same `lock_scope` and have no staleness outcome, so `1020` there is still a `500` | **`0.77.0` is green and its stopping rule says ship.** None of these is needed for the derived population to pass or for `RFC 021` `§3`'s four conditions. (b) and (c) are design questions that touch every backend's guards, not MariaDB patches, and (c) in particular is the question `RFC 028` `§2` would have caught had it thought to look | **Answered in `0.78.0` by `RFC 031`, accepted 2026-12-08, and all four are closed, 2026-12-10.** (c) first, because it decided the rest: one stated isolation level, `READ COMMITTED`, set explicitly on both backends that have one — measured against real servers, including the finding that MariaDB will not retarget a transaction already open, so its level is set before `BEGIN`. (b) `503` with `Retry-After`, on all three backends, with `SQLITE_BUSY` classified for the first time. (a) **dissolved rather than answered** — with the divergence gone the retry had nothing left to compensate for, so `ISO-002` deleted it, one definition and nine call sites, and an absent retry needs no logging. (d) likewise: `teams::update_role` and `remove_member` both open through `begin_guarded`, so they take the same level, and `1020` stops **arising** rather than being mapped. |
| **`placeholder_order` cannot see test files.** Production query text may carry no `?N` at all, and the guard enforces that. Test files legitimately use `?N` — it is the convention `dialect::sql` exists to rewrite — so they are excluded by `is_out_of_scope`, and the correct rule for them is the weaker *strictly sequential, no reuse*. **The hazard is demonstrated twice in series `075`**: `MDB-004`'s Finding G (a reused `?1`, a loud error) and `MDB-005`'s third finding (an out-of-order `?2, ?3, ?1`, which bound a status string against an `id` column, matched zero rows and **failed silently**). Measured 2026-12-07 across **186** `.rs` files and **98** literals containing a `?N`: no instance remains today — the 12 non-sequential sequences are 11 deliberate fixtures in the `dialect` and `placeholder_order` modules plus `project_health.rs`'s documented, `cfg`-gated exemption. So this is recurrence risk, not a present defect | **Not required for the derived population to go green**, which is what `0.77.0`'s stopping rule makes the release's end. Folding it in would extend that row a fourth time, which is the thing the rule exists to stop | **Still open at the `0.78.0` tag.** Not folded into that release: its subject was contention and the backup page, and this is recurrence risk in a guard's scope rather than a present defect — the measurement still shows no live instance. Architect to schedule; the owner's only call here is the stopping rule itself. |
| **A published API still carries the precision pair `MDB-008` removed next door.** `issue_events::days_since_last_status_change_per_in_flight_issue` computes with bare `NOW()` and `TIMESTAMPDIFF(SECOND, …)` — the exact pair that made the staleness basis name the wrong issue. `MDB-008` reported it as dead code and the grep is right: **0** callers in the workspace (4 occurrences — one definition, three mentions in comments). But the function is `pub`, and **`peisear-storage` is itself published to crates.io: 67 versions, latest `0.76.0`**, in lockstep with the main crate. So it is a shipped, callable API, and *“nothing live to be wrong”* is a wider sentence than the workspace-scoped grep that supports it. | No release has served a wrong answer from it, because nothing in the product calls it — this is a latent inaccuracy in an API surface, not a defect in peisear. The remedy is a **design choice rather than a fix**: apply the same change, or retire an API nothing uses — and removing a `pub` item from a published crate is a breaking change for anyone downstream, so it is not a free deletion. Found after the population went green, so the stopping rule sends it on. | **Shipped in `0.78.0` (`API-001`, `RFC 033`), 2026-12-10 — the function is deleted and this row is closed.** Recorded in the changelog under **`Removed`**, because it is a breaking change to a published crate's API surface; measured first, against crates.io, as three reverse dependencies, all this project's own, and none on `peisear` itself. **Scheduled 2026-12-09, and this row was superseded by the series.** The owner authorized the rider, ordering it before the cut, and accepted **`RFC 033` — *the API nothing calls*** the same day. **Series `077`, unit `API-001`.** It decides deletion. **Two things this row got wrong, both corrected there by measurement rather than by reading**: *“the two-token change”* is three tokens (`SECOND` → `MICROSECOND`, `NOW()` → `NOW(6)`, `86400.0` → `86400000000.0`), and *“still carries the precision pair `MDB-008` removed next door”* implies a sweep this project never ran. `MDB-008` changed **one** query, because that query's per-row ages were **ordered against each other**; `TIMESTAMPDIFF(SECOND, …, NOW())` survives at **three** live production sites, each one read and each measurably unable to be harmed — two `>= ?` day thresholds inside a `SUM(CASE …)`, one single `MAX(…)` aggregate. What that leaves is the sharper argument for the same conclusion: this dead function is the **only** remaining site carrying the orderable per-row shape that broke, and it has never been wrong for one reason only — there is no caller. Also re-measured against crates.io 2026-12-09: **68** versions, latest **`0.77.0`**, not the 67/`0.76.0` this row recorded. |
| **`TestDatabase`'s `Drop` is fire-and-forget, and the leak makes local runs lie.** Measured 2026-12-07: a single review round's repeated MariaDB runs left **56** `peisear_*` databases on one server, and on that server `peisear-storage --features mariadb --lib` reported **1 failed** (`moving_a_sub_issue_alone_to_another_project_is_refused_on_this_backend`, MariaDB error `1062`). Against a fresh server, the same commit and the same command: **53 passed, 0 failed**, matching CI exactly. | Previously carried as a tidiness item — wasted space on a throwaway container. The measurement above is the reason to re-rank it: the leak manufactures **reds that are not there**, and this series spent five rounds mistaking a real defect for a flake. A harness that produces false reds is the same hazard pointing the other way. Not scheduled into `0.77.0` because it changes nothing a user can see and the release is at its gate. | **Still open at the `0.78.0` tag.** Not folded into that release, for the reason it was not folded into `0.77.0`: it changes nothing a user can see. The re-ranking stands — a harness that manufactures reds that are not there is the same hazard as one that hides real ones. Architect to schedule. |
| **POST landing on long pages — the calendar's half only.** A mutation that redirects to a page the acted-on subject has **left** lands the reader at the top with the subject nowhere in view. **Measured** (`POST-001`, 0.48.0): the calendar Move loses 231 px of a 1289 px view **and the block itself**. *The sprint-plan half is fixed* — `NAV-002` (0.48.0) appends a fragment to the row's own id, so after a move **the row you acted on is on screen** (measured: `scrollY` 1292 → 2177, the browser clamping to the page end with the row in view). **That is a different promise from *your scroll position is preserved*, and deliberately so**: restoring 1292 would return the reader to where the row no longer is. | **A fragment cannot fix the calendar case** — it targets an element, and the subject is not on the landing page. `CAL-006`'s flash naming the new day is already that case's remedy, so what remains is only the **residual** scroll loss when a calendar mutation leaves its subject in view — narrower than what was measured, and unconfirmed. | Owner, whether the residual is worth anything at all. |
| **A dependency contains code a future Rust will reject, and nothing fails on it.** `cargo` reports `proc-macro-error2 v2.0.1` as *"code that will be rejected by a future version of Rust"* on every build, including both clippy invocations CI runs. It reaches this project **transitively through `leptos 0.8.19`** — `leptos_macro` and `reactive_stores_macro` both depend on it — so it is not a direct dependency and not removable here. **Found 2026-11-18 while running `0.64.0`'s own criterion-2 gates and reading the log rather than the exit code**, and recorded in no document before that. **`-D warnings` cannot catch it**: it is emitted by `cargo`, not by `rustc` as a lint, so both clippy commands exit 0 with the warning present — a warning whose guard's name suggests it would be caught and is not, which is `§10.36`'s own class on a build tool rather than a check. | **Not ours to fix, and the remedy named here was wrong — measured 2026-11-18 against crates.io rather than assumed.** `leptos_macro` **did** drop the dependency, at **0.8.20** (shipped in `leptos 0.8.23`, 2026-10-31: 22 normal dependencies became 21, the one removed being exactly this crate). **It still reaches the graph by two other paths**: `reactive_stores_macro 0.4.2`, and `syn_derive 0.2.0` — which is `syn_derive`'s **own latest published version** — so **no `leptos` upgrade silences it** and nothing in this project can. Nothing breaks today and the rejection is a future Rust's, not the pinned `rust-version = "1.88.0"`. Worth watching rather than scheduling: the honest action now is that it is written down, since the thing that made it invisible for an unknown number of releases was that nobody had read a passing gate's log. `cargo report future-incompatibilities` names the detail on demand. | Architect's, to raise again if a `leptos` upgrade lands or a Rust release sets a date. |
| **117 requirement entries citing no mechanism at all.** `REQ-004` (0.46.0) audited the 48 of 165 entries that cite a mechanism; the other 117 were its denominator, not its subject. Whether any of the 117 hide a `§10.35`-shaped gap — acceptance narrower than the requirement — is unaudited, not cleared. | Deliberately not commissioned: `REQ-004` was scoped to the entries it could audit without a second investigation's worth of work. | Owner, to decide whether and when to commission the audit. |
| **Two call-site counts with no stated population.** `NFR-A11Y-007`'s own 0.52.0 amendment says `grow(` has **171** call sites and `grow_text(` **41**, as the measured bound on `alignment_scan`'s coverage. `DISC-001` moved three sites between them 2026-11-12, and re-deriving the figures showed the real problem: **three measurements of the same quantity disagree** — 41 (the entry), 36 (grepped over `src/components/`), 49 (over `src/`) — because the entry never records which files it counted. Decrementing by three would make a wrong number differently wrong. | The fix is to state the population and then re-derive, which is a round with a guard rather than an edit; nothing reads these figures today, so they are historical rather than load-bearing | The architect's |
| **Two normative rows about the flash carrier that no check reads, and both were wrong.** `external-design.md` `§5.3`'s `Role` column read `role="status"` for `?flash=`, and `§3.1`'s region-obligation row read *`role="status"` or `role="alert"`, `alert` reserved for immediate errors*. **Neither describes either renderer**: the authenticated shell's flash is `role="alert"` with `alert alert-info` — on an ordinary success flash, which that reservation forbids — and the public shell's, which `0.71.0` now routes a security notice through, carries no role at all. Found by `0.71.0`'s own `DEC-028` sweep, 2026-11-27, and **corrected there**; `§10.36` instance 11 is the durable record. | **The rows are true now; what is absent is anything that would catch the next drift.** A check has to read a *rendered* role out of two components, which puts it in `contrast-gate.mjs`'s family rather than a source scan — and this project does not ship a rule it has not seen fail, so it needs a plant. That is a round, not an edit at a cut, which is the same reason the three rules above are waiting. Nothing is wrong today. | **The architect's**, as its **own** small round rather than folded into the changelog rules above — a rendered role is `contrast-gate.mjs`'s family, not a source scan, and bundling it with changelog rules was one of the three flaws the `0.72.0` philosophy review found. |
| **A doc comment that denies a parity the schema has.** `peisear-storage`'s PostgreSQL `migrate()` reads *"`migrations-postgres/` mirrors every SQLite migration's version number and intent, but omits every `CREATE TRIGGER`/`DROP TRIGGER` statement — all 11 of this schema's triggers are `PG-003`'s"*, and then *"A PostgreSQL database this function has migrated has every table, column and index the SQLite one has, and none of the triggers."* **Measured 2026-11-30: both sets create the same 11 triggers under the same 11 names** — `migrations-postgres/0021_…` carries the seven `*_updated_at`, `0022_…` the four guards. The comment was true when `PG-002` wrote it and was superseded by `PG-003`; nothing updated it. | **Nothing reads it and nothing is wrong in the product** — but it is the first place anyone checks whether the two backends carry the same schema, and it currently answers *no*, which is `§10.34`'s shape in a doc comment rather than a requirement. A one-paragraph correction stating the parity as measured; it belongs in a round already touching `peisear-storage` rather than an edit of its own. **Bound of the comparison, stated**: names and counts, never SQL semantics — `migration_drift::mismatches` is filename-level by its own round's instruction. | The architect's, at the next round that touches `peisear-storage`. |
| **RESOLVED 2026-12-19, and not by anything this project did.** The Pages deployment that had not succeeded since 2026-11-18 cleared when the run holding the lock finally terminated: **run `44281512009`, `waiting` for 27 days, now reads `completed` / `failure`**, and **six consecutive `Docs` runs have deployed successfully** since 08:04Z on 2026-12-19. **Measured at the reader's end rather than at the API's**: the published site serves `last-modified: Sat, 19 Dec 2026 11:31:44 GMT`, and `operations/background-jobs.html` **no longer contains the "Median-based trend" sentence** — `0` occurrences, against the measurably-false reassurance it had been publishing. **The harm is gone and the action that was pending is moot.** **What the record teaches, kept because the row was wrong four times and each correction is the point:** **(1)** The first write-up claimed a harm that did not exist, withdrawn 2026-11-27 when the owner asked **what it was for**. **(2)** The 2026-11-27 conclusion *"nothing is holding the lock"* was withdrawn in turn — deployment objects reaching `error` in two seconds are **not** the run that holds the group, and the two accounts coexisted rather than contradicted. **(3)** *"`main` is current by construction"* was true of GitHub and **false of crates.io**: `crates/peisear/Cargo.toml:4` sets `readme = "../../README.md"`, so the root README is the crate's front page there, rendered from the **last published version**. That correction reversed a recommendation about pairing release legs. **(4)** A `timeout-minutes` on the deploy job was never the remedy it looked like — **27 days in `waiting` is itself the evidence** that GitHub's queue timers do not govern that state, and nothing measured whether a job timeout applies to a job that never starts. **It self-cleared instead, after 31 days.** **The residual, stated rather than closed**: nothing prevents a recurrence. `docs.yml` still carries `concurrency: {group: pages, cancel-in-progress: false}` and no `timeout-minutes`, which is the setting that let one hung run queue every later one behind it. **The architect proposes nothing new** — the event cost 31 days of stale publishing and resolved itself, `cancel-in-progress: false` exists to avoid interrupting a live deploy, and the measured alternative was already shown not to govern this state. **If the owner wants recurrence closed rather than accepted, `cancel-in-progress: true` is the one lever, and it is his.** ***Compressed at `0.81.0` (`RFC 041 §5`) from 6,895 characters, and its current state replaces four layers of correction rather than being appended to them — which is the rule this row is the reason for.*** | **None — the subject is closed.** What remains is a judgment, not work: whether a recurrence is accepted or closed by `cancel-in-progress: true`. **The earlier cost analysis is retained in one line because it was itself a correction**: the first write-up overstated the cost three ways — the trigger (a blocked link check) had already been fixed on 2026-11-21 and stayed green, `NFR-REL-011` was the wrong citation, and the site is not the reader's primary route. | **The owner's, and only if he wants it closed rather than accepted** — the lever is a repository workflow setting, and the architect does not change those. |
| **Two sessions for one account established in the same second are the same bearer token — measured 2026-11-28, and the first time this project has written it down.** `jwt::issue` builds `Claims` from the subject, the e-mail, the session generation, `exp` and `iat`, and `iat` is `now` in **whole seconds** (`jwt.rs:95`). So two logins inside one second produce identical claims and an identical signature. **Measured in a walk of the `0.72.0` candidate's own release binary**: register device A, log in device B, compare — the tokens were byte-identical. **It is a consequence of an accepted design, not a defect**: `RFC 024` `§4.5` already recorded that there is no per-device `jti`, and neither `FR-AUTH-003` nor `FR-AUTH-006` promises two devices distinguishable credentials. **What is new is the sharper sentence**, which `§4.5`'s own wording does not imply. | **Nothing is wrong and nothing is unproven about either requirement** — every credential issued under a superseded generation is refused, which is all they require, and that was measured. **What it costs is evidence, not safety**: a test cannot demonstrate that a *distinct* second session was revoked, because the product cannot mint two distinguishable tokens inside one second. `PWD-001`'s own `changing_the_password_refuses_the_other_devices_session` is named for a property it therefore cannot establish — `§10.36`'s class in a new shape, a name describing something **the product cannot exhibit** rather than something the check failed to look at. **The remedy is a rename, not machinery** (`changing_the_password_refuses_a_credential_issued_before_it`), which also survives a later `jti` unchanged. A per-device `jti` would close it properly and is the same question `RFC 024` `§4.5` deferred; it is not scheduled and this line does not schedule it. | **The architect's, and the first half is done.** The rename landed in `PWD-002` (`0.72.0`): `changing_the_password_refuses_a_credential_issued_before_it`, with `FR-AUTH-006`'s own acceptance citation corrected at the cut. **A second instance was found by the dev team in that round and is **fixed at `0.82.0`** (`CLR-002`, series `086`): `logging_out_refuses_a_credential_issued_before_it`, with the doc comment that made the claim rewritten rather than only the name — and the unit found that `PWD-002`'s own sibling comment cited the old identifier **wrapped across a line break inside backticks**, which is this file's `§10.36` shape again. The original text of this clause read *"is not fixed"* until that cut**: `smoke.rs`'s `logging_out_on_one_device_refuses_the_other_devices_session` (`SES-001`, `FR-AUTH-003`) carries the same claim in its name *and in its doc comment*, which reads *"Two independent sessions for the same account… captured separately"* — and the `0.72.0` walk measured both logins yielding one byte-identical token. **Not a blocker and deliberately not fixed at a cut**: no register entry cites it (`FR-AUTH-003` cites `a_credential_captured_before_logout_is_refused_after_it_html_and_api`, which is sound), so it rides with the next round touching `smoke.rs`'s session tests. The `jti` question stays the owner's to reopen or leave. |
| **A CI setup step whose failure surface is far wider than its purpose.** `test.yml`'s *Install a pg_dump/pg_restore matching the service container's own major version* runs `sudo apt-get update` under `shell: bash -e` to add the PGDG repository, so **any** apt source on the runner image failing kills the job before a test runs. **Measured 2026-11-27 on `e50769c`**: `packages.microsoft.com/ubuntu/26.04/prod` — a source **pre-installed on the GitHub runner image, which this project never adds** — returned **403 Forbidden**, apt read it as *“no longer signed”*, `apt-get update` exited **100**, and the `peisear-web and peisear-storage (postgres feature, real server)` job reported `failure` having executed **zero** tests. 49 of 50 jobs were green; re-running that one job passed, so the 403 was transient. **The step needs exactly one repository — the one it adds itself** — and today depends on every source the image ships. **A second instance of the same shape, same day, different job — recorded here on 2026-11-27 because one occurrence each was not yet a pattern. It is one now, and the pool timeout has its own row below**, after a second occurrence in a different job on 2026-12-09. `wizard skip/run detection (WIZ-001)` failed on `2a81117`, a **markdown-only** commit, with `Error: pool timed out while waiting for an open connection` while starting the binary backgrounded with a terminal attached (case 7, exit code 7). **Classified by measurement rather than called flaky on one data point**: re-running that same job on the same tree passed — 50 jobs, 0 not-success — and the next commit, `45d6a88`, passed the same job first time. So the tree was never wrong and the job said it was. **Both of today's failures are a CI job reporting failure having proven nothing about the product**, one from a third-party apt source and one from a SQLite pool timing out under a start shape only CI uses. | **Not a `§10.36` instance, and the difference matters**: this check does not report success having examined nothing, it reports **failure having examined nothing**. It is loud, not silent, so it cannot be mistaken for a pass — which is why it waits rather than blocks. The remedy is one line, scoping the update to the file the step wrote (`-o Dir::Etc::sourcelist=sources.list.d/pgdg.list -o Dir::Etc::sourceparts=- -o APT::Get::List-Cleanup=0`), so the step's reach equals its purpose. **But it is a gate edit**, which by this project's own rule must be pushed and watched rather than reasoned about — and when this was written a push would have staled `REL-0.71.0`'s measured tree, which is the one thing a candidate cannot survive. **That reason expired when `0.71.0` shipped and the line is still unapplied**, which is the honest status rather than a standing justification. | **The architect's**, one line in a workflow, to fold into the next round that touches CI. Not a round of its own and not a release item. |
| **CORRECTED 2026-12-24 at `0.84.0`, and this is the second of two rows on one subject.** See the fixture-pool row above: `FIX-001` replaced the harness's 5s acquire budget with 30s on 2026-12-12, after both occurrences recorded here, so the diagnosis below is measured against `pool.rs:172`'s **product** default rather than against the harness this row is about. **Its own remedy has shipped**, and `PIN-001` measured 0 pool timeouts in 780 unpinned runs. **The history below is kept as written.** **A SQLite pool acquire timeout fails a CI job having proven nothing, and it is now a pattern rather than an incident.** The harness panics in `tests/common/server.rs:96` — `pool::connect` on a **brand-new, empty** SQLite file in a temp dir — with `pool timed out while waiting for an open connection`. **Two occurrences, measured, in two different jobs, and in both the commit's only change was documentation.** (1) 2026-11-27, `2a81117`, a markdown-only commit, job `wizard skip/run detection (WIZ-001)`. (2) 2026-12-09, `46c2786`, whose only `.rs` change is **four lines inside a `//!` module doc comment**, job `peisear-web / issue_edit_url`, test `detail_url_renders_read_only` — 53 of 54 jobs green, and the **same** job green on `2e2059e` one commit earlier in a 54-of-54 run. **The tree was proved right both times by the same method**: re-running the failed job on the unchanged tree passed — `attempt=2`, **54 of 54 jobs `success`** — and locally the test passes 3 for 3 in 0.79s. | **The budget is the suspect and that is as far as the measurement goes.** The job's own step timestamps put the failure **5.14s** after the test binary started, against `pool.rs:172`'s `acquire_timeout(Duration::from_secs(5))` — consistent with the first connection to a cold file exceeding a five-second budget on a loaded runner, **not** with a slow query. **Nothing further is diagnosed**: no runner-level I/O measurement was taken, and no claim is made about which of `tempfile`'s directory, the runner's disk, or `sqlx`'s own pool fill is slow. It stays unscheduled because it is **loud rather than silent** — a job that reports failure having examined nothing cannot be mistaken for a pass, which is the distinction the row above draws. **What makes it worth a row now**: with a cut imminent it is the shape that strands a candidate, because a release candidate's measured tree cannot survive a push, so the only remedy available mid-candidate is a job re-run. | **The architect's.** Either raise the acquire budget for the test harness specifically — the harness, not `pool::connect`'s own product default, which is a decision `RFC 031`'s neighbourhood would govern — or leave it and re-run. **Not a product defect**: no operator has met this, and the two occurrences are a test harness connecting to a file it has just created. |
| **The register cites its evidence by name and nothing resolves the names — and **re-measured 2026-12-03, none of the names is broken today**, which is the bound this row was missing. **88** distinct identifiers across **53** `*Acceptance*` fields all resolve, once resolved against the real universe: function and type names in `crates/**/*.rs` **and** the **42** test-target names `cargo metadata` reports. **The architect's first pass today reported 9 broken and then 3, both wrong** — the first scanned lowercase identifiers only, the second omitted test targets, and `calendar_surfaces` and `status_segment` are both real targets. **So the gap is the guard, not live damage**, which is why it was not in the `0.74.0` row and belongs with the internal-truth round after it.** `requirements.md`'s `*Acceptance*` fields carry **99** identifier citations across **90** distinct names — test functions, scan modules, test targets — and **0** are checked against anything. **The figure published at the `0.72.0` cut was 66 and does not reproduce**, re-derived 2026-11-28 by bounding each `*Acceptance*` field to its own paragraph inside `§4`–`§5` and counting snake_case tokens: the cut's number was taken from an unbounded read that both swallowed neighbouring prose and missed line-wrapped names, which is the same **bounded measurement, bounded claim** failure this architect has recorded against himself before — and it was found only because scoping re-measured a figure instead of carrying it. Demonstrated live at the `0.72.0` cut, not argued: `PWD-002` renamed a test, `FR-AUTH-006`'s citation went on naming the old one, the name resolved to **nothing in the tree** except the doc comment explaining the rename, and **CI stayed green at 50/50** across that commit. `spec_scan`'s existing rule reads *per-file test counts* against `cargo test -- --list` through a CI step (`print_test_count_citations_for_ci`), which is exactly why a rename is invisible to it — the count never moved. `§10.36` instance 14. | **The remedy is *not* as small as this row first said, and two constraints were discovered by running the resolution rather than by writing the rule — 2026-11-28.** **(1) The population is clean today: 0 of the 99 citations genuinely dangle.** Four do not resolve to a function, test target or module, and all four are legitimate: `session_generation`, `project_id` and `parent_issue_id` are **column names**, and the fourth is `FR-AUTH-006`'s own `changing_the_password_refuses_the_other_devices_session` — which appears there only inside an explicit *"it read …"* clause documenting `PWD-002`'s rename. **So the check must distinguish use from mention, or every documented rename fires a false red** — and this document already has the vocabulary for that distinction in `§1.7.2`, *prohibited in use, permitted in mention*, which is where the rule should borrow its shape. **(2) Three citations are split across a line break inside their own backticks**, so a scan that reads a line at a time resolves them to nothing; the field must be unwrapped before resolution. Neither constraint was anticipated when this row was written, and together they are why *"small"* was the wrong word. The plant is still the work. A scan resolving each backticked identifier in an `*Acceptance*` field against the inventory that CI step already collects, with the legitimate non-test shapes (scan modules, test targets, column names) either resolved too or listed and defended. This project does not ship a rule it has not seen fail, so it needs a planted red — a round, not an edit at a cut, which is why the citation was corrected at `0.72.0` and the check was not. | **The architect's**, as its own small round; it belongs beside the three `changelog_scan`/entry-criterion rules above, which wait for the same reason. |
| **A requirement's own measured bound is 26 releases stale, and its argument for staying unscheduled rests on that bound.** `NFR-MNT-004` (*File size discipline*, P3) records *re-measured 0.46.0: of **86** `src` files, **11 exceed 500 effective lines** (largest `message.rs`, **2,106**) and **11** more exceed 300*, and argues from it that **the figure barely moved in six releases, and that is the finding** — explicitly staying P3 *on the strength of its own re-measurement rather than on the assumption that a deferred item is getting worse*. **Re-derived 2026-11-28 using the entry's own definition** (non-blank, not comment-only — the entry warns that *the definition is part of the number*, and this measurement matches it): **132** `src` files, **16** over 500, **18** more in the 301–500 band, largest `message.rs` at **2,258**. So over 26 releases files rose **86 → 132**, the over-500 count **11 → 16**, and the over-300 total **22 → 34** — a **55%** rise in the population the requirement is about. **Corrected at the 0.73.0 cut, 2026-12-02, and the correction is of this row itself.** That sentence gives the numerator's growth without the denominator's. Re-measured there: the share of `src` files over 300 effective lines is **25.6% to 25.8%** (22/86 to 34/132), and over 500 **12.8% to 12.1%** (11/86 to 16/132). The tree grew by 46 files and the proportion held to within a fifth of a percentage point, improving slightly at the stricter threshold. **A requirement about whether files are too long is answered by a ratio**, so nothing deteriorated and the absolute rise was the wrong frame — *bounded measurement, bounded claim*, applied to a row that measured the right quantity and then described the wrong one. | **The figure is stale; whether the requirement should move is a separate question, and this row does not answer it.** A P3 `SHOULD` whose basis sentence is no longer true is `§10.34`'s class — a requirement saying one thing while the tree says another — not a defect in the product. **The amendment belongs at a cut, not here**: `DEC-028` amends both specifications at each release, so this is recorded for the next release's own `DEC-028` sweep rather than edited into the entry outside one. **What a round would owe beyond the arithmetic** is the thing the entry already half-knows: nothing reads these figures, so re-deriving them by hand every 26 releases reproduces the staleness. A census the specification scan derives would end it. | **The architect's. The amendment is done** — applied at the `0.73.0` cut, 2026-12-02, with the figures re-derived at source and the priority re-argued on the ratio rather than on the stale *barely moved*. **What stays open is the only durable part**: nothing reads these figures, so re-deriving them by hand every 26 releases reproduces the staleness, and a census the specification scan derives would end it — to propose as a scan only if the owner wants the figures load-bearing at all. |
| **The RFC index goes stale silently, and `RFC 000` already names the checks that would catch it.** `rfcs/README.md` is *“what new contributors read first”* by that RFC's own words, and its `§Optional CI invariants` list the checks: every RFC under `rfcs/` is listed in the index, every relative link resolves, no number is duplicated. None is implemented. Measured 2026-12-05 by hand: **4 of 33** RFC files had no index entry — `021`, `022`, `029` and `015` — and two notes were stale, the next-free-number line reading `026` when `029` was taken and `025`'s folder named as `proposed/` when it is in `accepted/`. **`029` was mine from the same session**: the index's own Conventions say to update it in the commit that moves a file, and I moved `029` to `accepted/` without doing so. All six are fixed; nothing stops the seventh. | **The link direction is already green, so the check that matters is the other one** — every file present in the index — which is a directory walk and a substring test, the same shape as `entry_criterion_scan`. Small, but it is a check on the RFC process rather than on the product, and this project has not yet decided whether those belong in the same suite. | **The architect's**, as a small round beside the other scan rules |
| **Two rules about where an RFC lives cannot both be kept as written, and the folder that is *"the source of truth"* currently misstates ten RFCs.** `rfcs/README.md` says in bold that **the folder is the source of truth for an RFC's state** and that where the folder and the file's own `Status` disagree, **the folder wins**; its layout block then defines `done/` as **shipped** and `accepted/` as *review complete; implementer may start*. **Measured 2026-12-02 at the `0.73.0` cut**: `accepted/` holds **11** files and `done/` holds **19**, and **10 of the 11 in `accepted/` describe work that has shipped** — eight with a shipped release named in the index itself (`014` 0.43.0, `016` 0.49.0, `017` 0.53.0, `018` 0.50.0 onward, `019` 0.51.0, `020` 0.58.0, `024` 0.71.0, `025` 0.72.0) and two absent from the index altogether while naming a shipped release in their own `Status` line (`021` with 0.59.0, `022` with 0.60.0). So by its own stated rule the repository says ten shipped designs are still waiting for an implementer. **`RFC 026` was deliberately left in `accepted/` at this cut rather than moved**, which is the next paragraph's reason. | **The two rules collide, and that is why this is not a tidy-up.** Release-cycle **entry criterion 1** requires a series directory's `README.md` to name a path **under `rfcs/accepted/`** that exists, **floored at series `069`** — and it is to become machine-checked. Series `069`, `070` and `071` each name `accepted/024`, `accepted/025` and `accepted/026`. **Moving a shipped RFC to `done/`, which the layout rule requires, breaks exactly those links and the check that is coming.** Keeping it in `accepted/` satisfies criterion 1 and contradicts the layout rule. **Neither rule is wrong and neither can be applied alone**, so the fix is a wording decision — most plausibly that criterion 1 accepts `accepted/` **or** `done/`, since what it is really asking is *an RFC exists and was accepted before work started*, and a shipped RFC satisfies that more strongly rather than less. **What this is not**: it is not a defect in any release, nothing in the product depends on it, and the drift is open rather than hidden — the index's own *Shipped in* column states it release by release. | **The owner's**, because it changes the wording of an entry criterion and the criteria are his gate. The architect's to apply afterwards, together with the two missing index rows (`021`, `022`) and whichever moves the decision implies — and **before** criterion 1's machine check is written, since the check would otherwise be built on the collision rather than on the decision. **Corrected 2026-12-22: the check was written and shipped at `0.76.0`** (`entry_criterion_scan`, 9 tests), as the Release cycle section above says twenty-five lines from here — so it was already built on the collision when this clause was written. **The collision is now enforced rather than latent**: moving any shipped RFC to `done/`, which the layout rule requires, breaks a green check. That raises the cost of deciding late and changes nothing about whose decision it is. |
| **RESOLVED 2026-12-21 at `0.82.0` — and there were three, not two, because the architect added one the day before.** Re-measured by **rendering** `ROADMAP.md` through the pinned `mdbook 0.5.4` into a scratch book and stripping code spans, the instrument this row itself named: **three** literal `**` survived into the HTML. **(1)** The unclosed opener before the bare `RFC 026` link, as recorded. **(2)** The orphaned closer after *"the lead item is new."*, as recorded — and it is **split across two source lines**, which is why every single-line search for it today returned nothing until the render found it: `§10.36`'s line-at-a-time blindness, in the hunt for `§10.36`'s own instance. **(3)** An orphaned closer in the `0.82.0` row's own state cell, written **2026-12-20 by the architect**, ten days after this row was filed. All three are balanced and the re-render returns **0**. **The instrument question is now settled by measurement, against the architect's first guess.** A source-level count of `**` per cell — which he ran today before rendering — reported **three odd-parity rows (274, 279, 2128) and none of them was a rendered defect**, while **missing all three that were**: code-span globs like `crates/**/*.rs` are legitimate `**`, and a cell can be even-parity and still render a stray. **Six wrong answers out of six.** Source counting is not a weaker instrument here; it is the wrong one. | **The two markers are cosmetic and sit in rows describing already-shipped releases**, and repairing them means editing single lines of ~3,500 characters for a pair of asterisks, which is not work a release cut should absorb. The orphaned row was different in kind — it was current information a reader could not read as a row — so it was fixed and this row records both halves rather than only the convenient one. **Nothing checks any of this**: `ROADMAP.md` is not in the mdbook, so the link-check job never renders it, and the only reader is GitHub. | **The architect's, and a candidate rather than this release's work.** `RFC 029 §3.2` declined a check for this file's sibling on the grounds that it *"would have caught nothing in 69 releases"*. **That argument no longer holds for this one**: the defect recurred within ten days, by the hand of the person who filed the row. **The architect's recommendation is a render-based CI step** — render `ROADMAP.md` through the `mdbook` the docs job already installs, strip code spans, fail on a surviving `**`; roughly six lines, no new tooling — **and explicitly not a source-level scan**, which today's measurement shows is wrong six ways. **Not folded into `0.82.0`**: the markers were in scope, a new gate was not, and this is the owner's to schedule. |
| **The colour rule's human-facing half is guarded by nothing, and that is a choice rather than an oversight.** `LOG-001` (0.74.0) keys the startup log's colour on `stdout.is_terminal()`. **Both halves were measured at review, 2026-12-03** — under a real pty (`script -q -c`, with `test -t 1` confirming the stream), **5** lines carry `ESC`; redirected, **0** do and `version=<v>` is contiguous. **But every check in CI exercises only the redirected half**: Case 6 captures the log to a file, which is what the unit's own red and green runs did too, so a hypothetical `with_ansi(false)` would satisfy every automated check this project has. | **Low, and asymmetric in the project's favour, which is the whole reason it is only a line here.** A regression to colour-always breaks `version=` contiguity and **Case 6 fails** — the defect that created `RFC 027` cannot return unnoticed. A regression to plain-always costs an operator colour in a terminal, which is a convenience nobody follows an instruction from. **So the unguarded direction is the harmless one.** A pty case in CI would close it for the price of another job step shelling out to `script`; *Less is more*, and this is recorded rather than built. | **The architect's**, if a round ever touches `test-cli-flags` again — and worth folding in then rather than on its own. |
| **The forward-looking plan carries eleven releases of closed history, and the owner named this.** *What ships next* holds the `0.81.0`-through-`0.71.0` cut summaries in the same table as the open rows, **about 90,000 characters of it after `§5`'s compression**, so a reader opening the plan to learn what ships next scrolls past eleven releases that already shipped. The owner's subject of 2026-12-16 asked for a plan *"clear and organized with the latest status and situation, **as well as the history up to that point**"* — both halves, which is why this is a **move, not a deletion**: the records go to the prose section below where `0.70.0`'s already sits, unabridged, and the table keeps only open and proposed rows. **Found at `0.81.0`'s cut**, when the sentence claiming a one-cut-row practice turned out to be false of the table it describes. | **Medium, and it is organization rather than correctness** — every character is already accurate and nothing in it is stale; the cost is a reader's, each time they open the plan. **It is also the second half of the owner's own housekeeping subject**, the first half being `§5`'s compression, which is done. | **The owner's to schedule**, as a row — it rewrites the structure of a file every release touches, so it is not something to fold into another leg's cut. The architect's recommendation is **yes, as its own small row**, and **not** urgent: `RFC 041 §9`'s bound applies to it too, and a product subject should come first. |

Add a line here when a quality gap on already-shipped work surfaces
and has nowhere else to live. Not everything belongs in this table —
a gap that already has a clear fix should become a handoff instead of
waiting here.

---

## Historical detail and deferred notes

Shipped-feature histories, and options considered and deliberately
not scheduled. Kept because the reasoning is worth more than the
list — an option rejected for a recorded reason does not need
re-deriving later.

#### Test infrastructure (preparation, in 0.16.0 → 0.17.0)

- e2e basecost: `axum-test 20` workspace dev-dep, shared
  helpers in `peisear-web/tests/common/` (Rust convention),
  `tests/smoke.rs` covering the existing happy paths,
  `tests/auth_boundary.rs` and `tests/optimistic_lock.rs`
  with `#[ignore]`d test inventory that gets unblocked Phase
  by Phase as endpoints land.
- CI: `.github/workflows/test.yml` runs `cargo fmt`, clippy
  with `-D warnings`, each test crate in a separate runner
  job (the combined link step OOMs the default 7 GB runner),
  and `cargo build --workspace`.

#### List filter/sort future enhancements (post-Phase A)

Phase A Step 3 (0.17.0) ships a deliberately small filter/sort
vocabulary on the project-detail issue list: status, assignee,
and sort by priority / created / updated. The schema-less
`user_view_states.state_json` shape is designed to grow without
migrations — these are the candidates a future release should
consider:

- **Priority filter** — pair with the existing priority sort,
  e.g. "show only high+ priority items". Requires only a new
  query parameter and a `retain` predicate.
- **Due-date filter** — depends on Phase C adding the
  `due_date` field to issues (per spec §8.1). Once that lands,
  filters like "due this week" / "overdue" / "no due date"
  become natural.
- **Sub-issue visibility toggle** — Phase C introduces the
  parent/child issue hierarchy. The list view will need a
  toggle: "show top-level only" vs "flatten with indentation".
- **Multi-select filters** — e.g. "in_progress AND open" as
  one filter view. Requires the URL param to accept comma-
  separated values; the `apply_filter_and_sort` predicate
  becomes `contains` instead of `==`.
- **Saved query presets** — let a user name and re-select
  multiple filter combinations ("My this-week view"). This is
  a UI affordance over the same `user_view_states` storage,
  with the key extended from `project_issues:{id}` to
  `project_issues:{id}:preset:{name}`.
- **Sort direction toggle** — currently sort is one-way per
  key. Adding `?dir=asc|desc` is a small enhancement that
  doubles the available orderings.
- **Reset semantics revisit** — the current Reset link
  inherits the saved default rather than wiping it (rationale
  in 0.17.0 changelog). If user testing surfaces confusion,
  consider an explicit "Clear my saved default" affordance
  next to Reset.
- **Apply other lists**: extend the same scheme to
  `/teams/{slug}/sprints/{id}` issue table (Phase B/C scope).

#### Global search future enhancements (post-Phase A)

Phase A Step 4 (0.17.0) ships a deliberately simple global
search: LIKE `%q%` over project names and open issue titles,
fixed scope, no ranking. The endpoint surface is stable enough
that future enhancements can land underneath without breaking
the typeahead's JSON shape:

- **Result ranking** — currently results are ordered by
  `updated_at DESC`. A future revision could score by name
  match position (prefix > substring > fuzzy) and recency,
  but only after user testing surfaces a real ordering
  problem at scale.
- **Search descriptions / comments** — currently only project
  names and issue titles are searched. Description-body
  matches surface a long tail of false positives in early
  testing; revisit when issue templates settle and
  descriptions are more uniformly structured.
- **Search closed (done) issues** — Phase A excludes
  `status = done` from typeahead. A separate "Search archive"
  surface or a "Show completed too" checkbox on /search could
  open this up without polluting the live-work typeahead.
- **Search teams and sprints** — Phase A scope is
  project + open issue. Once Phase C lands sub-issues and
  the calendar, broaden search to those too.
- **FTS5 migration** — at higher data volumes (10k+ issues),
  LIKE goes from "milliseconds" to "noticeable". Migration
  to SQLite FTS5 with the trigram tokenizer (handles
  Japanese without a morphological analyser) is the natural
  upgrade. Plan the migration so the storage-layer API
  (`projects_by_name`, `open_issues_by_title`) stays the
  same — handlers and components shouldn't have to change.
- **`/` keyboard shortcut** to focus the navbar search input
  globally. A small UX win; deferred to Phase E (ABDD QA)
  where keyboard shortcuts are reviewed holistically.
- **Recent searches** — server-side per-user history with a
  small dropdown on focus. Useful for quickly re-running a
  filter; the storage shape (key/value JSON) is already
  there in `user_view_states`.
- **Search on mobile** — the navbar input is hidden below
  the `sm` breakpoint in 0.17.0 because it competes with
  the user menu for space. Phase E mobile QA will rework
  this (likely a drawer-mounted search).

#### Optimistic-lock future enhancements (post-Phase A/B)

0.17.0 ships optimistic-lock for issue and project
mutations using `updated_at` as the version field. 0.18.0
extends it to sprint / team / team-membership / capacity.
Beyond that:

- **Conflict-resolution UI** — today, a 409 surfaces an
  error page asking the user to refresh and re-apply.
  A future revision could render a side-by-side diff
  ("their version" / "your edit") and let the user merge.
  Useful for long-form fields like issue descriptions; less
  useful for status/priority where the right move is
  usually "their change wins, mine moves on".
- **Toast notification for conflict on direct-manipulation
  surfaces** — Phase D's drag-and-drop and inline edits
  produce 409s the user can't reasonably anticipate. A
  toast with "Refresh — someone changed this" is a better
  UX than an error page when the user didn't even click
  Save.
- **`/api/*` JSON conflict response** — the `IntoResponse`
  for `AppError::OptimisticLockConflict` currently always
  emits HTML. The structured shape from spec appendix
  E.3.3 (`{error, message, current_updated_at,
  entity_type, entity_id}`) is wired into the type already;
  Phase B/D will plumb an `ApiAppError` sibling type for
  `/api/*` mutation handlers so conflicts there return JSON
  for client-side handling.
- **Same-second race window** — SQLite's `CURRENT_TIMESTAMP`
  is whole-second precision, so two writes inside the same
  second land with equal `updated_at` values and the lock
  can't tell them apart. This is rare in practice but not
  zero. Mitigation options: (1) switch to `strftime('%s%f')`
  for sub-second precision in the trigger, (2) add an
  explicit `version BIGINT` column that increments on each
  UPDATE. The integration tests use a 1.1s sleep
  (`ensure_distinct_timestamp`) to side-step the issue;
  production traffic almost never sees it. Revisit if user
  reports surface concrete instances.
- **Lock for delete operations** — 0.17.0 doesn't gate
  DELETE endpoints (issue delete, project delete) on
  `client_updated_at`. Their contention model differs:
  the user clicked Delete deliberately, and a stale read
  on a row about to be deleted just raises NotFound on the
  next mutation rather than overwriting work. Adding the
  lock here would convert a NotFound into a Conflict, which
  is arguably more accurate but doesn't add user-visible
  value. Revisit if there's evidence that delete races
  cause real surprise.

### Workload fairness

A cluster of features that together let a team distribute work
without one person silently drowning.

- **Per-issue effort estimates** — *shipped in 0.3.0.* Storage migration
  `0002_issue_effort.sql` adds `effort INTEGER NULL CHECK (effort > 0)`
  on `issues`; `core::Issue` carries an `Option<i64>` field; web
  renders a `<select>` of Fibonacci-scale presets (1, 2, 3, 5, 8, 13)
  with `—` as "not estimated" on the new/edit forms, plus a compact
  badge on board cards and a column in list view.
- **Per-issue assignee** — *shipped in 0.4.0.* Storage migration
  `0003_issue_assignee.sql` adds `assignee_id TEXT NULL` with
  `ON DELETE SET NULL` against `users(id)`; new storage query
  `list_assignee_candidates` returns the eligible users for a project
  (today: the project owner; when team support lands, all team members);
  `core::Issue` carries an `Option<String>`; web renders an assignee
  selector on new/edit forms, a ghost badge on cards, and an
  "Assignee" column in list view.
- **Per-period capacity limits per assignee** — *capacity primitive
  shipped in 0.5.0; period support shipped in 0.12.0.* The
  `user_capacities` table with optional `period_start` /
  `period_end` is now the source of truth; see the 0.12.0
  CHANGELOG entry for the migration story.
- **Project-health score** — *shipped in 0.6.0.* Three indicators
  (Throughput, Oldest in-flight, Activity-14d) rendered as a strip
  on the project detail page, sharing a `HealthIndicator` palette
  (`Good` / `Watch` / `Concern`) with the workload chips. Pure
  SQL aggregates over `issues`, no migration. The deliberately
  *non*-shipped item is a single composite 0–100 score: forming
  one would require uncalibrated weights, and shown numbers tend
  to be optimised against rather than understood.

### Health & burnout extension (active)

Per the V2.1 brief, this is the current concentrated investment.
Phase 1 ships in **0.7.0** (composite project-health score, three
new health indicators, personal dashboard, WIP limits,
accessibility uplift). Phase 2 and beyond:

*Reviewed against the shipped product 2026-12-05: of the seven bullets
below, five were already marked shipped, Sprints had shipped and was
not marked, and Roles remains open.*

- **`issue_events` table** for precise transition history.
  *Shipped in 0.8.0.* Append-only log written transactionally
  alongside every issue mutation. Long-stale detection and
  personal estimation skew now use event-based dwell time
  with graceful fallback to the 0.7.0 calendar-time
  approximation for legacy issues.
- **`metrics_snapshots` table + nightly aggregation** to give
  trends. *Shipped in 0.9.0.* Background tokio task runs every
  six hours, captures one snapshot per active project. Trend
  uses the median of recent (7-14 day) snapshots as the past
  baseline. `Trend::Up { delta } / Down { delta } / Flat /
  Unavailable` rendered next to the composite score.
- **`user_burnout` storage + core module** sibling to
  `personal_metrics`, sharing the `HealthIndicator` palette.
  *Phase 1 shipped in 0.10.0; Phase 2 shipped in 0.11.0.* Four
  indicators live: sustained-overload streak, stalled-assigned
  streak, estimation drift trend (median dwell-per-point recent
  vs. older half of a 28-day window), and cognitive switching
  pattern (median pickups per active day). The first two have a
  `Watch` palette ceiling; the latter two render in neutral
  palette because they are descriptive rhythm, not warnings.
  No `Concern` branch exists in any classifier.
- **Period-scoped capacity.** *Shipped in 0.12.0.* New
  `user_capacities` table replaces `users.capacity_points`; rows
  have optional `period_start` / `period_end`. Periods may not
  overlap (application-layer enforced). `/settings` UI provides
  CRUD with a "Close on date" helper for closing open-ended
  rows when adding new periods. Today's effective capacity
  resolves through `user_capacities::effective_for_user`. The
  Load chip on `/me` shows a "(this period)" hint when the
  active row has period bounds. Migration is destructive: the
  old column is dropped after data is moved into the new table.
- **Sprints**. *Shipped in 0.15.0.* Team-scoped and variable-length
  (Jira-style): a sprint carries a name, a goal and start/end dates,
  issues attach through a join table, and an admin marks it complete.
  Auto-rolling cadence is deferred to Phase 2. `0012_sprints.sql`
  records why the scope is the team and not the project: a sprint is a
  **team's** time-boxed unit of planning.
  Of what this bullet originally anticipated, **velocity-stddev** and
  **per-sprint completion ratios** are still to come; burndown and
  velocity have code.
  *Corrected 2026-12-05: this bullet described sprints as future work,
  and as project-scoped.*
- **Roles**: manager / neutral-third-party scopes with their own
  `/me/{user_id}` (or aggregated dashboard) views. **Not shipped** — no
  such route exists. The permission model this was to arrive beside
  already did: teams and a `team_members.role` column
  (`admin`/`member`/`viewer`) shipped in **0.14.0**, the same release as
  the privacy floor below.
  **Which of the two shapes this takes is the open question** — per-user
  views or aggregate-only. *Privacy & access control evolution* sets the
  floor it may not cross, and already lists an **Anonymous aggregation
  surface** among the decisions to make as the team feature matures;
  that is this bullet's aggregated reading.
  *Corrected 2026-12-05: this bullet said teams were planned.*
- **Notification surfaces**. *Shipped in 0.13.0 (Phase 1).
  Real email delivery shipped in 0.16.0.*
  `notifications` and `notification_preferences` tables back
  an inbox at `/notifications` (with the navbar bell + unread
  badge) and a preferences page at `/settings/notifications`
  (with smart defaults and a one-question first-login email
  prompt). Three channels through a `Channel`-shaped
  abstraction: in-app via audit row; **email via the
  wasm-smtp 0.9 family (real delivery as of 0.16.0)**;
  webhook still a log stub awaiting per-user URL UI.
  Edge-triggered detection with a 24-hour cooldown.
  Architecture: snapshot loop and dispatch loop are
  independent tokio tasks connected by
  `mpsc::channel<DispatchEvent>`. The dispatch pipeline now
  lives in its own crate, `peisear-notify`, so transport
  dependencies (SMTP today, webhook HTTP client tomorrow,
  AI digests later) don't bleed into the web crate's
  compile graph.

  **Email integration**: *Shipped in 0.16.0.* Real SMTP
  delivery via the wasm-smtp 0.9 family (`wasm-smtp` core,
  `wasm-smtp-tokio` Transport adapter, `wasm-smtp-cloudflare`
  kept in tree as future option, plus `mail-builder` for
  RFC 5322 / MIME composition). Both implicit TLS (port 465)
  and STARTTLS (port 587) are supported. SMTP credentials
  read from environment (operator territory). Graceful
  degradation when unconfigured: in-app channel continues
  working; email send attempts fail with a logged warning
  and the audit row records `dispatched_via` without
  `email`.

  **Phase 2 notification candidates (deferred):**
  - HTML email (`multipart/alternative`). `mail-builder`
    makes adding HTML straightforward when a use case
    appears.
  - Connection pooling (multi-message sessions on a single
    SMTP connection — `wasm-smtp` already supports this in
    its API; we'd refactor our send path).
  - Digest mode (bundle multiple notifications per day or
    per week into one email).
  - Per-team `From:` address override.
  - Webhook channel real implementation (per-user URL UI
    + outbound HTTP client).
  - `project_trend_decline` notification kind detection.
  - Per-page nav unread badge coverage (today the badge is
    in the navbar bell only).

The foundation laid in 0.3.0–0.7.0 oriented toward this
trajectory; Phase 2 (events 0.8.0 → snapshots 0.9.0 → user
burnout 0.10.0 → drift & switching 0.11.0 → period-scoped
capacity 0.12.0 → notification surfaces 0.13.0) realises the
core of it. The remaining items above (sprints, roles,
AI assistance) are now a sequence of thin layers on top of
the foundation rather than further structural work.

### AI assistant per user

A per-user helper that can summarise issues, suggest labels, and
draft responses. Lands as a new `peisear-ai` crate sitting
alongside the existing four and depending on `peisear-core` plus an
async HTTP client. The web crate wires it in via a toggleable panel.
Provider-agnostic by design (Anthropic, OpenAI, local models via
OpenAI-compatible endpoint).

### Inline editing and optimistic updates

*Deferred.* Two technical paths exist:

1. **Leptos hydration**: full reactive client. Requires a wasm32
   build target, a client-side bundle, and a substantial change to
   the way `peisear-web` ships assets. Highest fidelity, highest
   complexity. See [docs/guides/hydration-upgrade.md](docs/guides/hydration-upgrade.md)
   for the migration path that was sketched.
2. **HTMX-style hypermedia partials**: server returns small HTML
   fragments on edit. Single ~12KB JS dependency, no WASM toolchain,
   straightforward additive endpoints. Lower fidelity (no shared
   client state across cells), much lower complexity. Future-compatible
   with path 1 since the markup stays HTML-attribute-driven.

The decision between the two is postponed in favour of the
**Health & burnout extension** above, which has been raised to the
top of the work queue per the user's direction. Inline editing
returns to the queue once health/burnout is in users' hands.

## Medium-term

Bigger moves that require more scaffolding but are well-scoped.

### Communication support (the owner's direction, 2026-12-05)

**Raised by the owner**: *“Communication is very important in team projects”*, with
the instruction that it be worked through carefully — *“we have to consider very
carefully on the communication support instead of taking a hasty way”*. Sequenced
**after `0.77.0`** by his direction. **No design is proposed here, deliberately.**

**The axes he named, which the eventual RFC has to answer and not assume:**

- **User roles** — who may write, read, and close.
- **Workflows** — how a communication sits inside the work rather than beside it.
- **Kinds of communication** — a decision, a report, a question are not one thing
  with one shape; he named these three *“etc.”*, so the enumeration is itself a
  question.
- **Purposes and goals** — what each kind is *for*, which is the test of whether it
  should exist at all.
- **Beginning, triggers, and closing** — a lifecycle, not a stream. What opens one,
  what wakes it, and what ends it.

**What the product provides today, measured 2026-12-05** (16 tables in the SQLite
schema; comments checked four ways — tables, routes, storage modules, i18n):

- **Notification plumbing, built and under-used.** `notifications` and
  `notification_preferences`, an in-app inbox with unread count, pagination,
  mark-read and per-kind silencing, and an e-mail channel. **Only two kinds are
  ever dispatched** — `overload_streak` and `stalled_assigned` — both built by the
  background job and addressed to the person they are about. **No user can send a
  notification to anyone.**
- **`issue_events`**, append-only, with `actor_id` and `event_type`, surfaced as a
  history pane. It records **what** changed and **who**, never **why**.
- **Teams**: `teams` and `team_memberships` (`admin`/`member`/`viewer`) — the
  structure people work inside, with no channel in it.
- **Single-author text**: an issue's `title` and `description`, a project's
  `description`, a sprint's `goal`. Editable; no reply, no attribution beyond the
  event log.
- **Absent**: comments — **0** tables, **0** routes, **0** storage modules. No
  mentions, threads, replies or digests.

**Two things that look like prior refusals and are not**, both checked before this
was recorded: *Out of scope*'s *“no wikis, no calendars, no chat”* names chat as a
separate surface, which a comment on an issue is not; and `RFC 005`'s *“Comments
are out of scope, as they always were”* is about **code** comments inside a
non-Latin-script guard.

**And one thing that is already a carried requirement rather than a new idea**:
`requirements.md` `§6.2`, from `BRIEF §4.1`, says the system **MUST** record
*“issue creation; status change; **comment addition**; assignee change; completion;
effort change; deadline change”*, and its own status reads *“implemented for
creation, status, assignee, effort, and completion. Comment and deadline events are
not yet applicable (**no comment feature**…)”*. So the founding brief already lists
comment addition among the events indicators derive from, and `§6.2` cannot be
fully met while the feature is absent.

### Search refinement (future revisit)

The Phase A search shipping in 0.17.0 is deliberately the simplest
working version: SQL `LIKE %query%` against `projects.name`,
`projects.description`, and open issues' `title` / `description`
columns; typeahead returning 8 hits, results page returning 50
with pagination. This is enough to make peisear navigable while
the project's scale remains in the "individual contributor +
small team" regime the product is designed for.

Three threads to revisit when the product or its scale changes:

- **Search engine**: SQLite **FTS5** is the obvious next step
  if `LIKE %…%` becomes too slow or misses too much. Adopting
  it adds three things: a virtual-table schema mirror per
  searchable entity, INSERT / UPDATE / DELETE triggers to keep
  the mirror in sync, and a tokenizer choice. The tokenizer is
  the real decision: the default whitespace tokenizer doesn't
  index Japanese (no spaces, so an entire issue body becomes
  one token), so Japanese support requires either the built-in
  `trigram` tokenizer or an external morphological analyzer
  (mecab / lindera). `trigram` is the lower-cost path and is
  what to plan for first, with the constraint that queries
  shorter than 3 characters won't hit the index. We also need
  to confirm Cloudflare D1's FTS5 support if peisear ever runs
  on D1 — sqlite extension support there has been a moving
  target. Not a near-term need; revisit when issue counts cross
  the order of 10⁵ per project, or when users start asking for
  ranked relevance instead of substring matching.

- **Search scope**: Phase A intentionally limits search to
  projects and *open* issues, not closed issues, sub-issues,
  sprints, or teams. The scope was chosen to keep the
  typeahead responsive and to match the most common query —
  "what was that issue about X". Revisit as user feedback
  accumulates: closed-issue search is the most-likely-asked
  extension; sprint and team search would matter once a single
  account has dozens of either. Sub-issue search becomes
  meaningful after Phase C lands the sub-issue hierarchy.

- **Result-count defaults & UI/UX**: typeahead 8 / results
  page 50 is a starting point chosen by gut, not measurement.
  Things to revisit once we have real usage signal: whether
  typeahead 8 is a useful preview or just truncation noise,
  whether the results page benefits from facets (project,
  status, assignee), whether keyboard navigation + recent
  history needs surface real estate beyond the current
  dropdown, and whether mobile typeahead deserves its own
  treatment rather than the desktop layout shrunk down. None
  of this is urgent; flagged so it isn't forgotten under
  "we shipped search, done".

### PostgreSQL backend

**`RFC 018`, accepted 2026-10-11, is the assessment this section used to
defer to a future RFC.** This is now the single place that assessment is
stated; `README.md` and `docs/operations/scaling.md` each carry one
sentence pointing here rather than repeating it.

**The shape: a feature flag, not a sibling crate.** A `backend` feature
flag on `peisear-storage`, swapping the `Pool` type alias between
`SqlitePool` and `PgPool`, with the dialect-specific SQL confined to one
module per backend. A sibling `peisear-storage-postgres` crate was the
other option on the table and is rejected: it would carry a second copy
of 137 query function signatures to keep in step with nothing but
discipline holding them together, the same shape this project has
already ruled against twice elsewhere.

**The reason is server stability and security first, extensibility
second** (owner's own ordering) — **not** scale. `NFR-PERF-001`'s 5–30
users on a single node is unchanged and PostgreSQL does not widen it.

- **What PostgreSQL genuinely buys**: point-in-time recovery and
  replication (SQLite has neither, at any configuration — the strongest
  item), failure isolation (the database is a separate process; an
  application crash, upgrade or replacement never puts the data file in
  the blast radius), and concurrent writers via MVCC (SQLite admits one
  writer at a time).
- **What it does not buy, and is available sooner without it**: crash
  safety (already there — WAL plus `foreign_keys`) and durability on
  power loss (`synchronous = FULL`, landed at 0.50.0, P0b below — no
  backend needed for either).
- **Security runs the other way on one box.** For a single-node
  self-hosted install, SQLite has no network surface, no credentials and
  no second daemon to patch; PostgreSQL adds all three. What it buys
  instead is *separation* — the data stops being a file the
  application's own user can copy wholesale — which matters once the
  database runs somewhere the application's host cannot read, and is
  largely theoretical on one box with both services and one `.env`.
  **The documentation must say separation and recoverability, never
  "more secure."** Encryption at rest is not a differentiator either way
  — neither engine has it; volume encryption is the control on both,
  before and after this lands (`SEC-001`, 0.50.0).
- **Extensibility, uncontested**: full-text search without `LIKE
  '%…%'`, `LISTEN`/`NOTIFY` for the notification dispatcher instead of
  in-process polling, richer types, read replicas.

**The contracts underneath the type boundary are implemented as of
0.55.0, and the triggers were the real work:**

- **Eleven `CREATE TRIGGER` statements** across four migrations carry
  two requirement families — `NFR-CONC-003` (`updated_at` has exactly
  one authority, seven triggers) and `FR-SUB-001..003` (sub-issue
  invariants enforced at the database layer, not only in application
  code, two triggers; two more validate planned dates). `FR-SUB-001` is
  explicit that application-level enforcement is not sufficient, so
  these were **ported, not replaced** (`PG-003`, 0.55.0) — two
  implementations of one invariant, on two engines, each verified by
  its own real-server tests; `P4`'s conformance suite is where the same
  tests run against both in CI as one suite, not yet done.
- `issues::translate_trigger_error` used to string-match SQLite `RAISE`
  message text to produce validation errors, which would not have
  survived a port in any form. Replaced by coded errors (`PG-003`) —
  `ERRCODE` on PostgreSQL, a bracketed prefix on SQLite — raised by
  both backends and translated on the code, not the prose.
- SQLite's `CURRENT_TIMESTAMP` **was** whole-second, which would have
  given the two backends different concurrency characteristics on the
  same code. **Closed already**: `0021` (`STORE-001`, 0.50.0) moved the
  lock token to millisecond precision before this backend work begins,
  so the divergence this bullet used to warn about does not carry
  forward.
- `NFR-CMP-003` requires state in a single file so that backup is a
  file copy. PostgreSQL does not remove that guarantee for SQLite
  users, but it does create a second supported topology with a
  different operational story — restated to say *for the SQLite
  backend* once a second one ships.

**Schedule**: P0 and P0b (the lock-token fix and the `synchronous`
measurement, both scheduled whether or not this backend ever ships)
landed at **0.50.0**. P1 (coded errors) and P2 (the dialect seam, no
PostgreSQL code yet) were originally slated for 0.53.0, then moved one
release later by the 0.51.0 guard-infrastructure delay recorded above
— P1/P2 **shipped at 0.54.0**; P3 plus the queries gap scoping found
(`PG-001`–`PG-004`) **shipped at 0.55.0**. P4 (the conformance suite,
both backends green in CI, the operations story rewritten) is
**0.56.0**. **SQLite stays the default and loses nothing at every
phase** — a condition of the acceptance, enforced at each gate.

**P4 does not make PostgreSQL a supported deployment, and that is
deliberate.** It makes the backend selectable at build time, proves
the storage crate's own suite and the optimistic-locking tests
against it, and writes the operations story. It leaves 298 of
`peisear-web`'s 335 integration tests never having run against
PostgreSQL — among them `aggregate_privacy` and `workload_privacy`,
which are the only tests anywhere proving `NFR-PRIV-007`'s
contributor floor and `NFR-PRIV-001`'s (**P0**) capacity
visibility, both enforced by SQL that `PG-004` rewrote per backend.
No release documents an install path while that is true, because
`NFR-REL-011` would then require CI to walk it and the walk would
certify an unverified P0 control.

**This paragraph describes 0.56.0 and was superseded at `0.59.0`. It is
kept as history; the live account is `docs/operations/scaling.md`.**
**Re-read 2026-11-30 when the owner asked whether a user can choose the
database flexibly — and the architect's own first correction of it, the
same day, was wrong and is withdrawn here.** That correction said the
rule *no release documents an install path while that is true* **was not
kept**. It was kept exactly. `RFC 021` (`SUP-001`–`SUP-004`, `0.59.0`)
satisfied the condition and *then* documented the path: `SUP-002` put all
of `peisear-web`'s integration binaries against a real `postgres:17`
unfiltered, including both **P0** privacy controls this paragraph names;
`SUP-001` removed the dead SQLite driver from a `postgres` build
(`libsqlite3-sys` gone, confirmed by `cargo tree`); `SUP-003` documented
the one install path and amended `NFR-REL-011` with a real CI walk for
it; and the specification was amended in the same cut —
**`NFR-CMP-007 — Persistent state on the PostgreSQL backend` was added
on this entry's own stated trigger**, *the day a PostgreSQL install path
is documented*, so no supported configuration ever shipped with its
persistent state ungoverned. **The project executed its own plan; the
architect read a stale paragraph and reported drift that had not
happened.** The withdrawn sentence is left named rather than deleted
because mistaking a kept rule for a broken one is the more damaging
error in this role.

**What would earn it — a P5, not scheduled**: the full
`peisear-web` integration suite against both backends, after which
a documented and walked `cargo install` path, and only then the
question of a second archive set and container tag. Writing it down
here so the step is taken deliberately rather than reached by drift
from a passthrough that already exists.

**The dead driver was closed by `SUP-001` at `0.59.0`, on this entry's
own stated condition.** `peisear-storage`'s `sqlite` reads
`sqlite = ["sqlx/sqlite"]` and the workspace's `sqlx` carries
`default-features = false` without `sqlite`, so across every manifest
`sqlx/sqlite` is enabled from exactly one place and a
`--no-default-features --features postgres` build cannot pull the
bundled C library in. `0.59.0`'s own record notes the 387-symbol figure
had already decayed to **0** through linker dead-code elimination before
the fix, and that it was re-measured and closed on its stated condition
regardless. The paragraph below is history.

**P5 also carried the dead driver, and this is why.** `peisear-storage`'s
`sqlite = []` is an empty feature: it gates `#[cfg(feature =
"sqlite")]` and not the dependency, because `sqlx`'s own `sqlite`
feature is unconditional in `[workspace.dependencies]`. Measured at
`f0cd461`, a `--no-default-features --features postgres` build of
`peisear` links the bundled SQLite C library — 387 distinct
`sqlite3_*` symbols in the binary — and needs a C toolchain to
compile it, on a build that will never open a SQLite file. It is
pre-existing and documented in `peisear-storage/Cargo.toml`'s own
comment; `CON-001` made it reachable rather than causing it, and it
harms nobody while no install path exists. **It stops being
cosmetic the day P5 documents one**, so it is a condition of P5 and
not a loose end.

### OIDC / IDaaS integration

Land the OIDC verifier alongside the JWT code in `peisear-auth`
behind a feature flag. The web crate grows an OIDC callback
handler; the rest of the architecture is unchanged. Supports
discovery, PKCE, and refresh flows.

**Requires a security review, not only a feature flag.** This
modifies the authentication boundary, and the authorization
boundary above it (`NFR-PRIV-003` — no administrator read path to
member personal data) is the project's central guarantee. Any
identity-provider integration must demonstrably preserve it,
including where the provider supplies group or role claims that
might be mistaken for authorization.

### Team model (Phase 1: flat teams)

The 0.14.0 design adopts the **Linear-style flat team** approach
discussed in design notes: optional teams that small users can
ignore entirely. `team_id` on projects is nullable (a project
without a team is a *personal project*, owned by its creator
just as today). Users can join multiple teams; each membership
carries a `role` (`admin` / `member` / `viewer`).

Role extensibility (future):

- The 3-tier `admin / member / viewer` set is what 0.14.0
  ships. The schema reserves `role TEXT` (not `enum`) so
  future fixed roles (e.g. `billing` for paid hosted
  scenarios, `security_manager` for compliance) can be added
  without migration.
- Custom roles (per-team named roles with selectable
  capability sets) are an open design question — Linear has
  no equivalent today; GitHub Enterprise does. We'd add
  `team_roles` + `team_role_capabilities` tables only if
  operator feedback justifies the complexity. Until then,
  the three fixed values cover the design intent.

Phase 2 candidates (deferred):

- **Sub-teams** (one-level parent / nested teams). Linear
  added this in 2025; we'd consider it after observing
  operator usage of flat teams. The data model already
  reserves `team_id` for this — adding `parent_team_id`
  later is non-breaking.
- **Per-team configuration**: cycle / sprint / label
  defaults inherited by projects in the team.

### Privacy & access control evolution

V2.1 §2.5 ("集計と個別を混同しない") sets the boundary that
0.14.0 ships: project-level metrics are visible to all team
members; per-user signals (burnout panel, personal dashboard)
are visible to that user only. The team admin role is
**political** (manage members, configure team settings), not
**surveilling** (read other people's burnout / dwell time /
streak data).

Future considerations on this surface:

- **Per-team privacy policy**. A team could opt for a stricter
  posture ("burnout panels are silent across the team")
  without needing user-by-user opt-out. Default is the 0.14.0
  posture (member workload visible, individual signals
  private); admins of a team might restrict further but never
  loosen below this floor.
- **Per-user privacy controls**. A user could opt to hide
  their per-user workload chip from team members (the
  workload section on a project page would render as
  "Hidden by user" rather than the load number). The
  in-flight points are still computed and the user still
  sees their own; what's suppressed is team-mates' visibility.
- **Anonymous aggregation surface**. A project's overall
  health composes individual workload signals; a future view
  could show only the *aggregate* without naming specific
  users (median/p90 instead of per-user chips). Useful where
  the team is large enough that individual chips create
  pressure.
- **Deletion + retention semantics**. Deleting a user
  currently `ON DELETE CASCADE`s their snapshots and
  notifications. We should document and surface this as the
  user's privacy guarantee: leaving a team is a clean
  forget. Today's behaviour is correct; the surfacing is
  what's missing.
- **Audit trail visibility**. `issue_events` records actor_id
  for every event; admins should not be able to retroactively
  reconstruct who did what beyond what the issue's
  history-pane already shows. A privacy-conscious
  admin-tooling layer would expose less, not more.

These are not 0.14.0 work — the Phase 1 floor (project
metrics public to team, individual private) is the design
this release ships against. They are **the privacy decisions
we will need to make as the team feature matures**, recorded
here so they don't get lost when the team feature does start
demanding answers.

### Exports and imports

CSV, JSON, and GitHub-compatible Markdown. Lands in `peisear-web` as
a cluster of new handlers; the heavy lifting (SQL → struct → format)
is storage + core.

### Server-migration support

A planned and supported way to move an entire peisear installation
from one host to another. Distinct from *Exports and imports*
above (which targets per-project data leaving the system in
neutral formats); this is about the operator picking up the whole
state and putting it down somewhere else.

The current story is "stop the process, scp the SQLite file and
the env vars to the new box, start the process there". That works
but is undocumented as a supported path and has sharp edges
around session continuity (JWT secret) and asset paths. Concrete
work to make this a first-class feature:

- **Bundled export.** A `peisear export <path>` subcommand that
  produces a single archive (`.tar.zst` is the obvious choice)
  containing: a hot-copy of the SQLite database via
  `sqlite3 ".backup"`; a manifest with the version, schema
  revision, and a checksum; and the contents of `static/` if it
  has been customised. Specifically excludes secrets — those
  must be redeployed out-of-band, see below.
- **Bundled import.** Mirrored `peisear import <path>` that
  validates the manifest version against the running binary,
  refuses to overwrite a non-empty database without a force flag,
  and applies the archive transactionally (move the existing
  file aside, write the new one, run pending migrations, swap
  back on success).
- **Secrets-out-of-band by design.** `JWT_SECRET` is *not* in the
  bundle. Migrating the secret moves all live sessions across
  with it; rotating it forces every user to re-authenticate.
  Both are defensible, neither is universally correct. The
  documentation surfaces the choice and the operator decides.
  Argon2 password hashes are in the database itself, so the
  password file moves with the export — that's correct.
- **Encrypted archive option.** For environments where the
  archive lives on intermediate storage (S3, a desktop, a
  thumb drive), an `--encrypt-with` flag taking a public key
  produces an age-encrypted tar so the archive is not readable
  in transit. Plain-text export remains the default for
  trusted-network migrations where encryption is overhead.
- **Cross-version compatibility window.** The manifest's schema
  revision lets the new binary know whether it can run pending
  migrations on the imported database (yes within the
  forward-compatible window; refuse with a clear message if
  someone tries to import a 0.12.0 archive into a 0.11.0 binary).
- **Documentation.** A new `docs/operations/migrate-host.md`
  walks through the full sequence including the secrets
  decision, with rollback notes consistent with
  [upgrade-runbook.md](docs/operations/upgrade-runbook.md).

The deliberate alternative to a bundle command is to keep saying
"the database file is the migration unit, here's how to copy it
safely". That's documented in `backup.md` today and works. The
case for shipping a dedicated tool is mostly that it removes the
foot-guns (forgot to stop the process; copied a partial WAL;
missed the static directory). Which path we pick depends on
whether operator feedback says "the manual way is fine" or "we
keep getting bitten". Currently leaning toward the bundle
command, but holding off until at least one operator has made a
real cross-host migration and reports back.

### Deployment guide expansion in `docs/`

*Shipped in 0.10.1.* `docs/operations/` now includes
`background-jobs.md`, `data-retention.md`, `upgrade-runbook.md`,
`observability.md`, and `scaling.md`. The operations README is
organised into "Day-one" (deployment, backup, Tailwind
self-hosting) and "Day-two" (the new five) sections.

## Long-term / vision

Directional commitments, not promises.

### CI/CD and IaC support

The `infra/` directory is the staging ground. Eventually:

- **`infra/docker/`** — scratch-based container image built in CI.
- **`infra/compose.yaml`** — end-to-end local environment including
  PostgreSQL once that backend lands.
- **`infra/terraform/`** — minimal IaC for a single-node VM
  deployment with TLS, backups, and health probes.
- **`infra/github/`** — GitHub Actions workflows for test, lint,
  build, and release.
- **`infra/k8s/`** — Helm chart or kustomize overlay for clusters.

### Pluggable backends beyond relational

Object storage for attachments, a search index (Meilisearch or
PostgreSQL full-text), maybe a message queue for outbound
notifications. Each would be a new crate alongside `peisear-storage`.

### Plugin interface

A thin stable contract — probably WebAssembly component model —
letting operators add custom fields, validations, or sidebar panels
without forking peisear itself.

## Out of scope

A few things peisear has deliberately decided not to become:

- **A swiss-army project suite.** No wikis, no calendars, no chat.
  If you need them, integrate them.
- **A SaaS.** peisear is self-hosted. There will be no
  peisear.cloud.
- **A mobile app.** The web UI is responsive; a native app isn't in
  scope.

## Contributing to the roadmap

If a feature you want isn't here, or if a priority seems wrong,
please open a discussion issue. Roadmap changes are public by
design — see [.github/CONTRIBUTING.md](.github/CONTRIBUTING.md).
