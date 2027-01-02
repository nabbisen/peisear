# peisear — Software Requirements Specification

**Document status**: Baseline
**Covers release**: `0.89.0` (**the P0 nobody has pressed Tab on.** One leg,
`RFC 051` with `RFC 052` superseding its `D5`, series `092` — four units in
three rounds. **No requirement is new, none is removed, and the population
stays at 184**, asserted by `spec_scan`'s own
`requirement_entries_is_184_on_the_real_tree` rather than by reading this
document.

**`NFR-A11Y-001` moves `Audited (QA-011, post-0.27.0)` → `Implemented`**, and
it is the first time anything exercised it with a keyboard. Its prior status
line is marked superseded in place, per `§0.6`'s rule that the last `*Status*`
line governs and earlier ones are annotated rather than deleted. Appendix A's
*Accessibility* row moves **9 → 10** implemented and **2 → 1** divergent
(`NFR-A11Y-005` alone remains), the non-functional totals **69 → 70** and
**4 → 3** — **re-summed from each entry's own governing `*Status*` line rather
than incremented by the delta**, per `DEC-028`, with the arithmetic shown in
the appendix.

**A count this entry had borrowed from its neighbour is corrected.** It
described itself as covering *four flows*; that four is **`NFR-A11Y-006`'s**,
a different set overlapping this one in exactly one member, and it had sat
here since `QA-011`. The real number is **three**. The other **six**
occurrences of *four flows* across both specifications were triaged
individually and are **correct as written** — four name `NFR-A11Y-006` or
quote it, and two in `external-design.md` are a different sense entirely, the
four destructive flows that gained an interstitial at `0.25.0`. They **must
not** be changed to match.

**`§10.69` is new** and records the mechanism, not only the outcome: a
rendered contrast gate has existed since `0.70.0` and could not reach a
button, because `el.focus()` does not set `:focus-visible` and the four
form-control selectors never named one. Measured at both ends —
`:focus-visible` matched **82/82** under a real `Tab` and **0/82** under the
old method — so the gap is demonstrated rather than asserted.

**This document's Appendix C row lands in this release and
`external-design.md`'s says that nothing it describes changed**, which is the
honest form of `APX-001` and `RFC 029 §7`'s rule 5 rather than an exemption
from it: a focus ring's colour is not an external-design fact, and that
document's own `0.68.0` row already said so for the identical repair.)

**The subject of this release is that `0.75.0` found four documents
asserting something false about themselves, and no check read any of them.**
`SPEC-006` gives the field you are reading its first machine reader:
`spec_scan` rule 4 asserts that both specifications' *Covers release* equals
the workspace version in `Cargo.toml`. Tested against history it fails at
`0.73.0` and `0.74.0` — exactly the drift the paragraph below describes — and
raises no false alarm at `0.72.0` or `0.75.0`. **`RFC 029` `§3.2` declines a
second check** on its own measurement: an Appendix C row check would have
caught nothing in 69 releases, so it was not written.

**This field is updated at every cut, amendment or not, and it had stopped
at `0.72.0`.** `0.73.0` and `0.74.0` each amended this document in their own
release commit — 122 and 44 insertions, measured — and neither moved this
field, so for two releases a reader was told the baseline covered a release
two behind the Appendix C rows below. Unlike the same field in
`external-design.md`, this one carried no statement of its own discipline;
it does now, and that is the whole repair. **And from `0.76.0` the
discipline is no longer only a sentence**: `spec_scan` rule 4 reads this
field and fails the suite when it disagrees with the workspace version, so
the two-release drift described here cannot recur silently.

**Earlier releases' own summaries are not repeated here.** This field described `0.66.0` through `0.72.0` in a chain that grew at each cut; that is Appendix C's job, and every release named in it has its own row there. Removed at `REL-0.75.0`, deliberately and recorded, so the removal is a decision a reader can see rather than a gap)
**Supersedes**: [`history/peisear-0.20.0-requirements-en.md`](https://github.com/nabbisen/peisear/blob/main/docs/specification/history/peisear-0.20.0-requirements-en.md)
(on GitHub; excluded from this book, see `docs/README.md`),
and through it
[`history/peisear-0.19.1-requirements-en.md`](https://github.com/nabbisen/peisear/blob/main/docs/specification/history/peisear-0.19.1-requirements-en.md)
(on GitHub; excluded from this book, see `docs/README.md`).
Both retained unedited as the record of their releases
**Language**: English (normative)
**Prepared**: 2026-07-27. This header no longer carries a separate
`Amended` field: nothing in `crates/` ever read it, it had gone stale twice
on its own (six releases, found and corrected at `0.49.0`; one release
again, found and corrected going into `0.80.0`'s own cut), and Appendix C
below already carries the same information, release by release, in more
detail and reliably — a reader asking what changed, and when, reads
Appendix C (`RFC 041` §3, `CLM-001`).
**Location**: `docs/specification/requirements.md`. **This document is the
normative source of truth** — English only, placed 2026-09-24 (`DEC-020`,
closed). See [the directory README](./README.md) for how its citations
resolve

> **Amendment note (0.20.0).** This baseline differs from 0.19.1 in two ways
> that deserve to be read before the requirements themselves.
>
> **Nine recorded statuses were wrong.** Not out of date — wrong when written.
> Five P0 or P1 requirements were annotated `Implemented` or `Deferred` while
> the code did the opposite, and nothing checked. The release this baseline
> covers exists to correct them. They are marked below and catalogued in §10.
>
> **A status is a claim, and claims need evidence.** Where a requirement is now
> marked `Implemented`, it is because a named test asserts it, not because it
> was believed. Where no test exists, the status says so.

> **Amendment note (0.21.0).** §1.7 gains two clarifications (§1.7.1, §1.7.2).
> Both were found by implementers who hit an ambiguity in the requirement and
> escalated it rather than resolving it locally — which is the behaviour the
> constraint needs in order to stay enforceable, and the reason both are
> recorded with their instances rather than as abstract wording changes.
>
> §10.8 closes. §10.13 opens: the integration-test harness collides with
> itself, and the isolation procedure adopted to make gate results trustworthy
> is what kept it invisible.

> **Amendment note (0.22.0).** `§10.11` and `§10.13` both close. `§10.11` had
> been open across four releases: in a team-owned project only the owner could
> be assigned an issue, so per-person sustainability signals were empty for
> every other member. It failed by showing nothing rather than by erroring,
> which is how it survived a compliance pass and this baseline's own first two
> editions.
>
> `NFR-PRIV-002`'s caveat — that it described something which had never fully
> existed — is discharged.
>
> **This file is now the single living baseline, not one snapshot per
> release.** `0.19.1` and `0.20.0` stay frozen: the first is the owner's
> handoff artefact, the second is the compliance-pass record the owner
> reviewed. Beyond those, a fresh 2,200-line near-duplicate per release costs
> more than it returns — nothing has ever been read out of the `0.21.0`
> snapshot, and Appendix C plus the gap register already carry what changed
> and when. This file is renamed at each release instead of copied.

> **Amendment note (0.23.0).** No gap opens or closes. `§10.5` — the calendar
> schema reduced from the spec's four date columns to two — moves from a
> recorded intention to a shipped fact, and its "revisit if a firm deadline
> must be distinguished from a soft estimate" clause becomes the live question
> rather than a hypothetical.
>
> Two facts this release established that the register has no column for.
> **A downgrade across a schema migration fails to start**:
> `sqlx::migrate!` does not tolerate an applied migration absent from its
> embedded list, and the binary migrates unconditionally, so recovery is a
> restore from a pre-migration backup rather than a live downgrade. And **the
> calendar surfaces carry no per-person aggregate at all** — which is why
> RFC 001's withdrawn capacity hint did not recur on a surface that lays
> people's planned work on a time axis.

> **Amendment note (0.25.0-0.26.0).** Two releases, one theme: **the
> plain path was the dangerous one, and it had to be built before the
> enhanced one.**
>
> Four destructive deletes confirmed through a JavaScript dialog bound to
> the submit event. Without JavaScript that handler never ran and the
> delete proceeded **unconfirmed** — the degraded path was more dangerous
> than the enhanced path, which is the inverse of what progressive
> enhancement is for. External design `§17.4` closes with server-rendered
> interstitials. The five reversible confirmations are deliberately
> unchanged: each is undoable through the interface, so a dialog that can
> vanish costs nothing that cannot be undone.
>
> `FR-DM` moves from one shipped surface out of five to two, and from
> `Deferred` to `Implemented` on five of its seven requirements — but
> **only for the surfaces that ship**. The register's habit of reading a
> requirement's status as global is exactly what let `FR-DM-002` be
> violated unnoticed at 0.19.1; the statuses below name their surfaces.
>
> **Two things were found by planting rather than by reading**, and
> neither would have failed a test: the board's three error sentences had
> never been reached by the vocabulary guard, because that guard only ever
> read Rust; and the board's `<script>` tag could be deleted with the whole
> suite green. Both are closed. The second is recorded as `§10.14`.
>
> Two more are open. `§10.15`: **the JavaScript that now carries the
> in-place update, the undo, and the fallback is not executed by any
> test** — the harness drives HTTP and does not run scripts. And
> `§10.16`, found writing this amendment: **none of the four structural
> guards has a CI job.** `prose_scan`, `static_js_scan`,
> `test_harness_scan` and `dec_007_scan` all live in
> `peisear-web --lib`, which `.github/workflows/test.yml` never runs and
> `DEC-007`'s own command block omits. They run under
> `cargo test --workspace`, which is in the release gate three times —
> so no release has shipped without them — but a pull request that
> reintroduces any of those four defect classes passes CI.

> **Amendment note (0.27.0).** Two user-visible changes, and a release spent
> checking the checkers.
>
> **The finding this release exists for is about this document's own
> apparatus.** `find_violations` — the guard behind `NFR-LANG-001`, **P0** —
> walks `MessageKey::all()`, a hand-maintained list. **Five live `aria-label`
> variants were absent from it**, so the check that holds all copy to §1.7 had
> never read them. They were correct. Nothing would have said otherwise.
>
> That is the same defect this baseline's first edition was written to correct
> — a status asserted and never checked — relocated from the requirements into
> the machinery that checks them. `§10.16` closes and four more entries in the
> register now describe the verification apparatus rather than the product.
>
> **Two changes a self-hoster can see**: a stale delete confirmation now
> answers `409` rather than deleting what changed while it was on screen, and
> the issue confirmation names the sub-issues that go with it. The first
> narrows a request contract — see `§7.1`.
>
> **What this release is not.** `RFC 005`'s accessibility axes — colour
> contrast, keyboard navigation, mobile completion — remain unstarted.
> Definition of Done item 5 stays **Not verified**, and eight consecutive
> quality handoffs went to guard infrastructure instead. That is a scheduling
> fact, recorded here because a register of what checking found says nothing
> about what was never checked.

> **Amendment note (0.28.0).** RFC 005 completes. Fourteen sections, twenty-one
> handoffs, and the release that closes it is the one whose changelog says the
> product is **not** WCAG AA compliant.
>
> **What Phase E was for, in the end.** It began as an audit of the product and
> became an audit of the apparatus that checks it. Nine of its fourteen
> sections turned out to describe work already done, already reverted, or aimed
> at the wrong requirement — including one that proposed re-adding a
> suppression this project had deliberately removed. **Reconciling each section
> against the code before dispatching it is the single practice that produced
> the most value**, and it produced it by preventing work rather than by
> completing it.
>
> **The findings that mattered were about claims, not code.** A P0 vocabulary
> guard that had never read five live strings. Four structural guards that had
> never run in CI. An `Implemented` status on `NFR-CONC-003` while the
> application wrote the column two authorities were supposed to prevent. A
> cited acceptance test that cannot fail. `§10.3`'s entry describing a codebase
> that has not existed for some time.
>
> **`§9.2` now opens with a warning rather than a list**, and that is the
> honest state: 125 requirements marked `Implemented`, 40 citing evidence, 15
> of those 40 overstating it, and a 15-item sample of the 85 uncited finding 8
> with no test at all. The correction is not scheduled, deliberately — the
> owner's direction was to diagnose before editing, and a document made
> consistent before it is understood would lose the only evidence of how it
> drifted.
>
> **Two commitments outlive RFC 005 and are named rather than absorbed**: the
> touch-target design pass (139 controls, and the requirement itself
> may be what changes), and the citation-drift diagnosis.

> **Amendment note (0.29.0).** RFC 008 ships and `§10.4` closes — **partially**,
> after nine releases open and three slips.
>
> **The word "partially" is doing real work and this document should not let it
> soften.** `NFR-A11Y-003` is met in full. `FR-HLT-007` is met on two limbs of
> three; **history is deferred**, and one of its six indicators is **excepted**
> rather than met. Definition of Done item 3 moves — the first of the five
> conditions to move outright since 0.19.1 — and moves to *"Met, with one limb
> outstanding"*, not to *"Met"*.
>
> **Two designs in this release were wrong first and are recorded that way.**
> The basis route was to be query filters on the issue list; three of six
> indicators could not be expressed that way, and building the missing filters
> would have put the staleness clock in two places. And RFC 011's plan to shrink
> the untested JavaScript rested on a count of mine that turned out to be
> `return` and `throw` statements counted as decisions — the rule it most wanted
> to move is the one rule that cannot move.
>
> **Both were caught by an implementer reproducing an architect's table before
> building on it**, which is the practice this project has now had produce its
> largest single saving twice.
>
> **`§10.3` also closed this cycle**, narrowed and guarded after nine releases
> of an entry describing a codebase that no longer existed.

---

## 0. Document control

### 0.1 Purpose of this document

This is the consolidated, English-language requirements baseline for
peisear. Until now the requirements existed across six documents in two
languages — two Japanese kickoff briefs, a 2,388-line Japanese feature
specification, an English GUI external specification, and two
progress-reflecting documents. That spread makes it difficult to answer
"what must be true of this product?" without cross-reading all six.

This document consolidates them into one normative, traceable
requirements set. It does not replace the feature specification, which
remains the canonical description of *screens and behaviour* and is
cited throughout as `SPEC §N`. It replaces the ad-hoc requirement lists
that were embedded in briefs and handoff summaries.

### 0.2 Audience

- Implementers picking up unstarted work.
- Reviewers checking whether a change satisfies or violates a requirement.
- QA deriving test cases.
- The project owner, when deciding whether a proposed feature belongs.

### 0.3 Source documents

| Ref | Document | Language | Role |
|---|---|---|---|
| `KICK` | Project development brief — Minimum Issue Management System | JA | Original scope, tech stack, MVP, project conventions |
| `BRIEF` | Extension brief — project-health optimisation and human burndown prevention (V2.1) | JA | Purpose, non-goals, design principles, metric intent |
| `SPEC` | peisear feature specification v2.1 (2,388 lines) | JA | Screen/behaviour specification — the widest of the six, and **provenance like the rest** |
| `GUI` | peisear GUI External Specification v2.1 | EN | Component hierarchy, form contracts, URL/permission matrix, naming rules |
| `V3` | Extension brief V3 (state at 0.19.0) | JA | Implementation-reflecting revision of `BRIEF` |
| `DIGEST` | Project state digest (0.19.0) | JA | Decisions, open questions, implicit assumptions |

**None of these six is a source of truth, and none of them can be
opened.** They are **provenance**: the material these requirements were
derived from, named so a reader can see where a rule came from. **This
document is the normative source of truth** (`DEC-020`, closed
2026-09-24), and `DEC-015` is the separate commitment that nothing
else, in any language, ever joins it. So every requirement below
states its own content, and a `SPEC §…` tag records ancestry rather
than standing in for an explanation. The directory
[README](./README.md) carries the same table and the same rule.

*Corrected 2026-12-30.* The `SPEC` row above read **Canonical**
screen/behaviour specification, and this paragraph read *"Where `SPEC`
and an implementation decision diverge, this document records the
divergence explicitly in §10 rather than silently preferring one."*
Both outlived `DEC-020`'s closure by three months, and both
contradicted the **Location** block in this document's own front
matter — *"**This document is the normative source of truth** — English
only, placed 2026-09-24 (`DEC-020`, closed)"* — some 200 lines above.
`DEC-015` was cited in neither place. **The old wording is kept here
rather than replaced silently**, because what it cost is worth reading:
a reader who believed it would conclude that an unrecorded `SPEC`
obligation still binds this product, and that the §10 promise is
auditable from this repository — which it is not, and was never meant
to be, `SPEC` being unpublished by `DEC-020`'s own finding that no such
document could be produced. **The architect reached exactly that
conclusion**, read `§0.3` as authority, held `0.88.0`'s authorized row
on it, and reverted the hold on reading the directory README that had
answered it since 2026-09-24 (`537e671`, reverted by `4b6f790`). The
promise is not reworded but **withdrawn**: `§10` records what checking
has found against the requirements as written, which is the only thing
it was ever able to record.

*Measured 2026-12-31 (0.88.0).* Two facts about the derivation above,
recorded because the question *could a requirement have been lost?* has
been asked of this document and the answer was not in it. **First,
fidelity is not auditable from this repository.** `SPEC`, `GUI` and
`KICK` cannot be opened, and the 0.19.1 documents under
`history/` are the **consolidation** of them — Appendix C's
own row for that baseline says so — so comparing this document against
those checks drift since consolidation and never the faithfulness of
the consolidation itself, both sides inheriting any transcription error
equally. A reader meeting *"none of them can be opened"* above should
read it as *the check is impossible*, not as *there is nothing to
check*. **Second, the readable part of the provenance was compared
against this register, and the comparison was not empty.** These
product areas appear in it with no counterpart here: project
milestones, release scopes, a project activity log, and a guided
onboarding path. These are implemented narrower than it asks: backlog
readiness states and a project-level backlog, bulk actions beyond
sprint assignment, named and shareable saved views, a timeline view,
project overview cards, and project export. **No decision is recorded
on any of them, and this paragraph is not one** — it states a
measurement, and promises, schedules and declines nothing; `§11` holds
what was accepted in principle and deliberately not scheduled, and none
of these is there. `DEC-015` settles which document governs. It does
not say that everything worth requiring was captured, and the sources
were first read and counted three months after `DEC-020` closed.

### 0.4 Normative keywords

Interpreted per RFC 2119:

- **MUST** / **MUST NOT** — absolute requirement. A violation is a defect.
- **SHOULD** / **SHOULD NOT** — strong recommendation; deviation requires
  a recorded rationale.
- **MAY** — genuinely optional.

### 0.5 Requirement identifier scheme

`<CLASS>-<AREA>-<NNN>`

- `CLASS` — `FR` (functional) or `NFR` (non-functional).
- `AREA` — three-to-four letter domain code (`AUTH`, `ISS`, `PRIV`, …).
- `NNN` — zero-padded sequence within the area.

Identifiers are permanent. A withdrawn requirement is marked
`Withdrawn` and retained, never renumbered or deleted.

### 0.6 Status vocabulary

| Status | Meaning |
|---|---|
| `Implemented` | Shipped and covered by at least one automated test. |
| `Implemented (untested)` | Shipped, but no automated test asserts it. |
| `Partial` | Some but not all acceptance criteria are met. |
| `Specified` | Fully specified, design accepted, not yet built. |
| `Deferred` | Accepted as a requirement, deliberately postponed to a named phase. |
| `Divergent` | Implementation exists but contradicts the requirement — see §10. |
| `Withdrawn` | No longer a requirement; retained for history. |

**When an entry carries more than one status line, the last one in its
own body governs** — the same rule `spec_scan`'s own
`governing_status_token` implements (`body.rfind` on the marker, not
the first match), stated here for the first time rather than left to
exist only in that one file's Rust (`STAT-001`, `067`). An earlier
status line is kept on the record, the same reason `§0.5` keeps a
withdrawn identifier rather than deleting it; it is marked `superseded`
at the point a later line replaces it, and a reader going top-down
should look for that word before citing the first line reached.

### 0.7 Priority vocabulary

| Priority | Meaning |
|---|---|
| `P0` | Product-defining. Violating it makes the product something else. |
| `P1` | Required for the product to be usable and trustworthy. |
| `P2` | Materially improves the product; schedulable. |
| `P3` | Desirable; may never be built. |

---

## 1. Product overview

### 1.1 Purpose

peisear is a self-hostable project and issue management service for
individuals and small teams. Its distinguishing purpose is stated in
`SPEC §1`:

> The primary aim is **not** "getting tasks finished", but **delivering
> the observation and awareness needed to keep a project — and the
> people in it — sustainable**.

Ordinary issue trackers make two questions invisible until they become
crises: *how is this project trending?* and *am I overloaded?* peisear
exists to make both visible, quietly, without converting the answers
into judgement.

### 1.2 Core value commitments

From `SPEC §1`, restated as product-level commitments that constrain
every requirement in this document:

| Commitment | Meaning |
|---|---|
| **Does not judge** | No "on track", "behind", "grade", or ranking vocabulary anywhere. |
| **Does not chase** | Notifications are edge-triggered and cooled down; the product is quiet by default. |
| **Protects the individual** | Personal sustainability data is visible only to its subject. |
| **Is understandable** | Every number exposes its basis; every state transition has a visible human trigger. |

### 1.3 Intended users

- **Solo developers** who want visibility into a single project's state.
- **Small to mid-sized teams** (roughly 5–30 people) where an
  administrator can reasonably know every member.
- **Organisations that value sustainability** over short-term sprint
  completion.

### 1.4 Explicitly non-intended users

`SPEC §1` names these as uses the product deliberately does not serve.
They are recorded here because they bound the requirement set: a feature
request that only makes sense for one of these users is out of scope by
construction.

- **Large-enterprise resource management.** A different class of tool
  fits better.
- **Individual productivity maximisation.** It conflicts with the
  non-evaluative design.
- **Manager-led monitoring of members.** The administrator role is a
  *management* role, never an *oversight* role.

### 1.5 Scope

**In scope.** Self-hosted single-binary deployment; user accounts and
sessions; personal and team projects; issues with one level of
sub-issues; teams, membership roles, and sprints; project-health
indicators; personal sustainability indicators; edge-triggered
notifications with an inbox; global search; a read-only JSON API for
personal data; server-side-rendered HTML UI.

**Out of scope.** Performance review, appraisal, or ranking features;
continuous monitoring; automatic reassignment or work throttling;
multi-tenant SaaS operation; SSO / IdP / IdaaS integration (future
phase); CI/CD and cloud-platform integration (future phase); a
team-axis calendar (permanently excluded — see `FR-CAL-006`).

### 1.6 Design pillars

`SPEC §2` defines three pillars. They are normative and appear as
non-functional requirements in §5.

1. **ABDD — Accessible by Default.** Accessibility is an acceptance
   criterion of each screen specification, not a final inspection pass.
2. **Minimal by Default.** One screen, one purpose. Secondary
   information is collapsed and hidden by default.
3. **Non-evaluative.** The product states facts and leaves
   interpretation and judgement to the user.

`BRIEF §0.3` adds three further operating principles:

4. **Insight on Demand.** Advanced analysis is opened explicitly.
5. **Human-in-the-loop.** The system proposes; a human decides and acts.
6. **Privacy-aware.** Personal logs are disclosed minimally.

### 1.7 Prohibited and preferred vocabulary (normative)

`SPEC §3` makes vocabulary a hard constraint, not a style preference.
This table is normative for all user-visible strings, including empty
states, tooltips, notification bodies, error messages, and conflict
toasts.

**MUST NOT appear in user-visible text:**

- "performance is increasing / decreasing"
- "good progress", "bad pace"
- "you should X", "you must X"
- "concerning trend", "underperforming", "failing to meet"
- "velocity" (industry term carrying evaluative connotation)
- emphasis on completion rate or achievement rate
- "ranking", "top performer"
- "Failed to update", "Error: outdated version" (`SPEC §21.4.6`)

**Preferred forms:**

- "trending higher" / "trending lower" (direction only)
- "completed work this period" (instead of velocity)
- "X carried over" (factual description)
- "in flight" (work continuing)
- "this is a management role, not an oversight role"
- "private to you"

#### 1.7.1 The prohibition covers the term, not the exact string (normative)

*Added at 0.21.0.*

A term in the list above is prohibited **in every inflection and casing**:
plural, possessive, participle, gerund, and any capitalisation.
`"top performers"`, `"ranked"`, `"rankings"` and `"Velocity"` are prohibited
because `"top performer"`, `"ranking"` and `"velocity"` are.

**Naming convention, stated once so the rest of this document is not read as
breaking its own rule.** The prohibition governs **what the product says**:
copy, headings, labels, `aria` text, flashes and release notes. The sprint
listing's chart is headed *"Completed work this period"* and its table is
labelled *"Completed sprint values"*; **the product never says the word.**
This document's prose, the codebase's identifiers (`VELOCITY_MEDIAN_WINDOW`,
`VelocityTableAriaLabel`) and its comments use *velocity chart* as the internal
name for that surface, because it is what every reader of the code calls it and
a second name would be worse than the tension. **A message key may be named for
it; its value may never contain it**, which is the distinction the sentence
above draws and `en.rs`'s module doc enforces.

This is a clarification, not a widening. It states what the requirement always
meant; the base forms were written as examples of a concept, not as a match
list.

**Why it needed saying.** I18N-001's guard transcribed the list literally —
correctly, because a guard that guesses at inflections diverges from the
requirement it enforces, which is worse than a known gap. The implementer
reported the gap rather than closing it in the guard, and that was the right
call: **the enforcement must not get ahead of the rule.** So the rule moves
first, here, and the guard follows.

*Consequence for `peisear-i18n`*: `find_violations` matches case-insensitively
and covers regular inflections of each listed term. Irregular forms are listed
explicitly. Where a listed term has a legitimate non-evaluative homograph, that
is a finding to escalate, not a suppression to add.

#### 1.7.2 Prohibited in use, permitted in mention (normative)

*Added at 0.21.0.*

§1.7 governs text that **addresses the user in the product's own voice**. It
does not prohibit *naming* a term in order to discuss it.

- **Prohibited (use)**: any user-visible string that describes the user's work
  in these terms — screens, empty states, tooltips, notification bodies, error
  messages, conflict toasts, API message fields.
- **Permitted (mention)**: text whose subject is the vocabulary rule itself —
  this document, `CHANGELOG.md` entries describing a §1.7 defect and its fix,
  code comments, RFCs, review packages, and the guard's own term list.

**Why it needed saying.** The rule was written for the product's voice and then
applied to everything the project writes, which made three defect-corrections
awkward to describe honestly:

1. **DEV-009** — a changelog entry for a fixed §1.7 violation could not name
   the phrase that was fixed without appearing to violate the rule.
2. **REL-0.20.1** — the implementer paraphrased two corrected sentences rather
   than quoting them, and noted that neither old wording actually contained a
   prohibited term, so quoting would not have been a violation either way.
   They paraphrased anyway rather than make that judgment in shipped copy, and
   flagged it. Their own review package *did* quote the wording, on the
   grounds that a review package is not user-facing — drawing exactly the
   distinction this clause now makes.
3. **REL-0.21.0** — a changelog draft used two prohibited terms as
   illustrations inside the guard's own description. Reworded, because an
   equivalent phrasing existed, and rewording beat leaving an open question
   that did not need to exist.

Three implementers hit the same ambiguity and none of them resolved it
locally. That is the behaviour a normative constraint needs, and it is why the
clause is written here rather than settled in a review.

**The boundary, stated so it is not stretched.** A changelog is a mention
surface *when its subject is the rule*. It is a use surface when it describes
the user's work. "Corrected a badge that displayed a completion score" is
mention; "improved your completion score display" is use, and prohibited. If a
sentence is arguable, it is use — the default protects the reader.

*Consequence*: the guard covers the message table, which is use by
construction. Mention surfaces are not scanned, and `prose_scan.rs` does not
scan them either. Neither is an oversight.

---

## 2. Stakeholders and roles

| Role | Definition | Key limitation |
|---|---|---|
| Anonymous | Unauthenticated visitor | Sees only landing, login, register |
| Personal user | Authenticated user acting outside a team | Owns personal projects |
| Team viewer | Team member with read access | Cannot mutate team content |
| Team member | Team member with write access | Cannot manage membership or sprint lifecycle |
| Team admin | Team member with management rights | **MUST NOT** read another member's personal sustainability data |

The final row is the single most important constraint in this document.
`SPEC §11.3` and `§11.5.2` state it as an invariant: administrative
authority over a team does not include authority to read members'
personal data. It is enforced at the API layer, not only in the UI.

---

## 3. Glossary

| Term | Definition |
|---|---|
| **ABDD** | Accessible by Default by Design. The six-axis accessibility acceptance framework (`SPEC §30`). |
| **Composite** | The aggregate health indicator derived from the individual indicators. |
| **Edge-triggered** | Fires only at the moment a threshold is first crossed, not while the condition persists. |
| **Effort** | Estimated size of an issue in story points. |
| **In flight** | An issue in `open` or `in_progress` status; deliberately used instead of evaluative alternatives. |
| **Insufficient** | Health state meaning "not enough data to classify" — not a negative judgement. |
| **Optimistic lock** | Concurrency control comparing a client-supplied `updated_at` against the stored value, rejecting mismatches with 409. |
| **Personal sustainability data** | Capacity, WIP limit, burnout streaks, estimation drift, cognitive switching, `/today`, personal calendar, notification history and preferences. |
| **Sub-issue** | An issue nested exactly one level beneath a parent issue in the same project. |
| **Top-level issue** | An issue with no parent. |
| **Watch** | The highest severity peisear displays. See `NFR-LANG-002` (Watch ceiling). |
| **WIP** | Work in progress; count of the user's in-flight assigned issues. |

---

## 4. Functional requirements

Each requirement gives: statement, rationale, source, acceptance
criteria, status, priority. Verification references appear in §9.

### 4.1 Authentication and session — `FR-AUTH`

**FR-AUTH-001 — Account registration**
The system MUST allow a visitor to register with an email address, a
display name, and a password. Passwords MUST be stored only as an
Argon2 hash.
*Source*: `KICK §3.1`, `GUI §5`. *Acceptance*: registration succeeds
with password ≥ 8 characters; no plaintext password is persisted or
logged. *Status*: Implemented. *Priority*: P0.

**The second clause had zero evidence before `SES-001` (`069`,
`0.71.0`)** — *"no plaintext password is persisted or logged"* matched
nothing in `tests/` or `peisear-auth` (`RFC 024` §2). Measured true,
not assumed: a distinctive marker password left **0** occurrences in
the stored row, **0** in tracing output captured at `debug` for the
registering request, and the ≥8-character rule held. Now a real test,
`a_distinctive_password_never_reaches_storage_or_logs` (`smoke.rs`),
planted against the storage half (bypassing the hash step is caught by
name) — no equivalent plant exists for the log half, because nothing
in the request path ever logs the field at all; see that test's own
doc comment.

**FR-AUTH-002 — Login and session establishment**
The system MUST authenticate a registered user by email and password and
establish a server-verified session carried in an HTTP-only cookie.
*Source*: `KICK §3.1`, `KICK §4.4`. *Acceptance*: valid credentials
produce a session; invalid credentials do not disclose which field was
wrong. *Status*: Implemented. *Priority*: P0.

**FR-AUTH-003 — Logout**
The system MUST allow a user to end their session, after which protected
routes are inaccessible with the prior credentials.
*Source*: `KICK §3.1`. *Acceptance*:
`a_credential_captured_before_logout_is_refused_after_it_html_and_api`
(`smoke.rs`), covering an HTML route (303 to `/login`) and an
`/api/*` route (401 JSON) — both rejection shapes
`verified_requester_id` produces. *Status*: Implemented (`SES-001`,
series `069`, `0.71.0`). *Priority*: P0.

**This entry read `Implemented` while the sentence above was false,
and its own acceptance citation was the reason nobody noticed**
(`RFC 024` §2, `§10.66`, `§10.36` instance 10). `logout` removed the
client's own cookie and touched no storage; the credential kept
working for the rest of its 7-day lifetime, on every route, including
`/api/*`. The citation, `logout_clears_session_and_redirects`, drove a
cookie-jar client that logged out and then asked for a protected route
**with no cookie** — it verified that the client forgot the
credential, never that the credential itself stopped working. Fixed by
`RFC 024`'s own mechanism (a session generation on `users`, advanced by
`logout`, checked in `verified_requester_id` — the one place every
extractor funnels through) and replaced with a test that replays the
captured, still-held credential and asserts it is refused. **The status was never moved to
`Divergent`, and that is a deliberate departure from the handoff's own
instruction** (`SES-001` `§6`, which asked for it until the fix landed):
the gap and its repair landed in the same round, so a status true for the
span of one commit would have recorded nothing a reader could use, and
`§10.66` — opened and closed in this release — is the durable record exit
criterion 3 asks for. Reviewed and accepted as written, 2026-11-27.

**FR-AUTH-004 — Unauthenticated HTML access**
Unauthenticated requests to protected HTML routes MUST redirect to the
login page (HTTP 303), not return an error page.
*Source*: `GUI §6`. *Acceptance*: `unauthenticated_projects_redirects_to_login`
and `auth_boundary`'s `/today` equivalent — **two routes as a deliberate
sample, not as the population.** Redirection is enforced by the shared
`AuthUser` extractor (`extractors.rs`), a `FromRequestParts` implementation
every protected HTML route goes through, so this is **one structural
property** rather than per-route logic repeated and separately fallible.
*Citation clarified 0.46.0 (`REQ-005`, `§10.35`)*: the field named one route
against a text saying *"protected HTML routes"*, which reads as a gap of
dozens. **It is a sample of a structural guarantee** — and saying so is the
difference between a citation a reader can trust and one they have to
re-derive. `§10.35` records the general form: *a population-to-citation ratio
overstates risk when the mechanism is structural.*
*Status*: Implemented. *Priority*: P1.

**FR-AUTH-005 — Unauthenticated API access**
Unauthenticated requests to `/api/*` MUST return HTTP 401 with a JSON
body. They MUST NOT return an HTML redirect.
*Rationale*: a JSON client receiving HTML markup cannot parse the
response and cannot distinguish authentication failure from corruption.
*Source*: `SPEC §11.5.1`, `SPEC Appendix E.2`. *Acceptance*:
`unauthed_api_users_returns_401_not_redirect`, plus
`capacity_and_notifications_endpoints_unauthenticated_return_401` and
`search`'s own 401 test — **four `/api/*` routes across three tests.**
*Status*: Implemented. *Priority*: P0.
*Citation corrected 0.46.0 (`REQ-005`, `§10.35`)*: the field named **one**
test against a text whose population is an explicit wildcard, `/api/*`. The
dev team's finding, in its own words: **"the code covers the population, the
citation doesn't."** Nothing was uncovered; the field simply under-reported
what it had. **The reason to fix a citation that under-reports** is that the
next reader audits the gap rather than the requirement — which is what
happened here, twice, before it was read correctly.

**FR-AUTH-006 — Password change**
A signed-in user MUST be able to change their own password. The current
password MUST be required and verified before the new one is accepted. On
success, **every other session of that account MUST become invalid, and the
session that made the change MUST remain valid** — the user is not signed out
of the browser they are using. The new password MUST be subject to the same
constraints registration applies (`FR-AUTH-001`).
*Rationale*: `FR-AUTH-003` lets a user end every session, which answers a
stolen **credential**. It does not answer a stolen **password**: whoever knows
it signs straight back in. `0.71.0`'s own release notes said so, naming this
as *a partial remedy and not the missing one*.
*Source*: `RFC 025`, accepted 2026-11-27 by the owner. Not derived from
`SPEC`, `BRIEF` or `KICK` — **none of them specifies password management at
all**, which is why this is a new entry rather than a widened acceptance.
*Status*: **Implemented** — `PWD-001`, series `070`, 0.72.0.
*Acceptance*: five tests in `smoke.rs`, covering the handoff's own six
acceptance points (the last one folds two: plaintext absence and the
Argon2 check share one request, so one test states both rather than
registering a second user to split them), each planted and watched fail
against the pre-`PWD-001` tree before this round's own fix landed (confirmed
in a worktree copy, not assumed): `changing_the_password_works_and_the_
acting_session_survives` (the acting session's own cookie keeps working,
the rule this entry's own amendment exists for); `changing_the_password_
refuses_a_credential_issued_before_it` (a still-held, never-replayed
credential issued under the superseded generation is refused on both the
HTML and `/api/*` rejection shapes, `§9`'s own pair from `0.71.0`
— **renamed at this cut, and the old name is why**: it read
`changing_the_password_refuses_the_other_devices_session`, and
`jwt::issue` stamps `iat` in whole seconds, so two logins for one account
inside one second produce a byte-identical token. The product cannot mint
two distinguishable sessions within a second, so no test can show that a
*distinct* second session died; what every such test shows, which is what
this requirement asks, is that a credential from before the change is
refused. Measured twice on release binaries, 2026-11-28); `the_old_password_no_longer_signs_in_and_the_new_one_does`;
`a_wrong_current_password_is_refused_and_changes_nothing` (byte-identical
hash, unmoved `session_generation` — a rejection that bumped the generation
would log the user out for a typo); `a_distinctive_new_password_never_
reaches_storage_or_logs_and_is_argon2` (plaintext absent from a log capture
asserted non-empty, the new hash Argon2 and different from the old one —
`§10.36` instance 13 below is this same test's own predecessor, found while
building this one).
*Priority*: P1.
*Note on the invalidation rule, which was amended before acceptance.*
`RFC 025` first required **every** session to end, *including the one that
made the change*, returning the user to sign-in. That inverts this entry's own
second sentence: an attacker holding a stolen cookie cannot supply the current
password, which is the entire reason it is asked, so the acting session is the
legitimate user's and is the one session that must survive. The corrected rule
is also smaller — no `/login` detour, no second copy string, and `§5.3`'s
session-notice flash keeps the single meaning `0.71.0` gave it. `RFC 025 §6`
records the withdrawn version.

**FR-AUTH-007 — Password reset**
A user who cannot sign in MUST be able to regain access to their account
without an operator's intervention, by proving control of the address the
account was registered with.
*Rationale*: `FR-AUTH-006` serves the user who can still sign in. A user who
cannot has no path at all, and on a self-hosted instance there is no operator
command either.
*Source*: `RFC 025`, accepted 2026-11-27 by the owner.
*Status*: **Deferred** — accepted as a requirement, postponed to **a release
after the three prerequisites in `RFC 025` §4.3 are met**, each of which is a
round in its own right. **No release number is assigned, and that is stated
rather than implied**: claiming one would be the drift `§10.36` collects.
The three, measured 2026-11-27: **(a)** SMTP is optional here — `FR-NTF-008`
(P1) requires this product to run with it unconfigured, and `§1.1` calls the
relay *optional*, so a user told *"check your email"* on a mail-less instance
waits forever; the affordance must be absent where it cannot work.
**(b)** Nothing in this product rate-limits anything — 0 hits for
`rate_limit`, `ratelimit`, `governor`, `tower-governor`, `leaky bucket` or
`throttl*` across every crate's `.rs` and `.toml` — and a reset endpoint
without one is a mail cannon pointed at a stranger. **(c)** With the
affordance correctly absent, a locked-out user on a mail-less instance needs
an operator action that **does not exist**: one binary target, `src/` holding
only `lib.rs` and `main.rs`, no subcommand parsing. `§2.2`'s administrator
boundary does not cover this — it governs a *team* administrator's authority
over membership and sprint lifecycle, not instance operation.
*Priority*: P1.

### 4.2 Navigation and information architecture — `FR-NAV`

**FR-NAV-001 — Five primary entry points**
The primary navigation MUST expose exactly five entry points: Me,
Inbox, Projects, Teams, Search.
*Rationale*: `SPEC §4.1` records that the previous seven-entry
navigation diluted the user's sense of where to start.
*Source*: `SPEC §4.2`.
*Acceptance*: `navbar.rs`'s
`the_five_required_entries_are_all_visible_in_the_primary_nav` — all five
render, **by their own `MessageKey`**, inside the primary `<nav>`'s own block
at full width; `settings_is_not_among_the_five` keeps the sixth entry this
requirement does not list out of that block.
*Status*: **Met in the markup (`NAV-001`, 2026-11-04); met on the page
(`CSS-001`, 2026-11-07)** — the five are a visible, labelled row at full
width, collapsing below `md` behind one control labelled with a word rather
than the reader's username.
*Status corrected 2026-11-07.* It read **Met** from 2026-11-04, and the
acceptance above — a render test over the markup — passed throughout. The
page did not: `hidden md:flex` had no `md:flex` rule in the shipped
stylesheet, so the primary `<nav>` computed `display: none` at **every**
width, including 1920, and a reader saw one control labelled *Menu*. The
markup met this requirement for three days while the product did not
(`§10.52`, which is also why this line now names both dates). The
acceptance is unchanged and still correct for what it checks; what it
cannot check is whether a class the markup carries has a rule behind it.
*Acceptance corrected 2026-11-04.* It read *"navigation renders five
entries"* — **the requirement restated**, which `§10.35`'s own table already
listed as a clause nobody can check, *"including its author."* And it was
unverified in fact: **none of the five was visibly named at every width.**
`Inbox` was an 18 px glyph with no word, `Projects` was reachable only
through the brand link, `Today` and `Teams` sat in the dropdown behind the
reader's own username, `Search` was `hidden sm:block`, and `Settings` — not
one of the five — was exposed alongside them. **The status said
`Implemented` for twenty-two releases on an acceptance clause that could not
have contradicted it.** *The reading this now records*: **expose** means
visible and named, without an interaction — the architect's design decision,
on the owner's question about readers whose acuity and short-term recall are
both declining, for whom a menu costs a two-step interaction plus
remembering that the menu is behind their own name.
*Amended 2026-11-11 (`NAME-001`, `060`, 0.62.0): the first word is `Me`,
not `Today`.* **The route does not move** — `/today` stays and
`FR-NAV-002`'s 308 redirects are untouched; this is the label, not the
destination. `external-design §3.2` already gave this entry point's own
responsibility as *"What should I look at right now, about myself?"*, so
the page was right and the word was wrong. The alternative — renaming the
page to *Today* — was considered and rejected, because it would make the
product's own name agree with an expectation the page does not meet,
leaving the reader nothing to correct it with. **The product renamed
`/me` to `/today` at 0.17.0 and no published document records why**; this
amends the label back and leaves that decision's route alone.
*Priority*: P1.

**FR-NAV-002 — Renamed route compatibility**
Routes renamed during redesign MUST continue to resolve via HTTP 308
permanent redirect. HTTP 301 MUST NOT be used.
*Rationale*: 308 preserves the request method, so a bookmarked or
externally-issued POST is not silently downgraded to GET.
*Source*: `SPEC Appendix D.1`; decision `DEC-004`. *Acceptance*:
`/me`→`/today`, `/notifications`→`/inbox`, and
`?edit=1`→`/edit` each return 308 with a correct `Location`.
*Status*: Implemented. *Priority*: P1.

**FR-NAV-003 — Breadcrumb and back affordance**
Detail screens MUST provide a breadcrumb trail and a back link to the
parent context.
*Source*: `SPEC §4.4`. *Acceptance*: `breadcrumb` test crate —
`project_detail_breadcrumb_starts_with_today`,
`issue_detail_breadcrumb_full_chain`,
`sprint_detail_breadcrumb_full_chain` and
`team_detail_breadcrumb_full_chain`. **All four detail screens**, each
asserting the `/today` root, `aria-current="page"` on the current node, and
the back link.
*Status*: **Met at 0.46.0** (`COV-001`, `NAV-001`) — **superseded below;
the governing line, further down, agrees in substance but is the one
that counts** (`STAT-001`, `067`).
*Corrected twice **within this release**, and the second correction found a
defect the first had framed as missing proof.* `REQ-005`'s amendment first
made this entry read *"team detail and sprint detail render breadcrumbs and
neither is asserted anywhere — a coverage gap, not a citation one."* **The
clause was not false and the framing was**, and it was written from
`REQ-004`'s summary without opening `teams.rs`. **Nothing wrong ever
shipped** — `COV-001` found the defect before this release was cut, which is
the argument for amending as the work closes rather than at the tag.
**`TeamDetailPage` (`teams.rs:205`–`379`) renders no back link at all.** It
hand-rolls `<div class="breadcrumbs">` with two items — `/teams` and the
team's name (`:306`) — and calls **neither** `render_breadcrumb` **nor**
`render_back_link`, so it carries no `/today` root and no `aria-current="page"`
either. This requirement's sentence has **two conjuncts** — *a breadcrumb
trail **and** a back link* — and that screen satisfies the first only.
**So this was the requirement unmet on one screen, not a test that was never
written**, and it was found by writing the test meant to prove coverage: *a
test asserting the current markup would have passed while proving nothing.*
**`NAV-001` closed it at 0.46.0**, routing the page through both helpers and
deleting the hand-rolled markup rather than adding a back link beside it. The
test was **written first and seen to fail against the unmodified page** — on
`aria-label="Breadcrumb" present`, because there was no `<nav>` there at all.
`render_back_link` needed a fourth `NavSection` variant, and the second
exhaustive match over that enum was **found by the compiler**, not by a
search.
*The `Partial` status above lasted two days* — the shortest-lived in this
document, and the right outcome for a defect found by its own coverage
test.
*Why it is not a structural sample like `FR-AUTH-004`*: each detail screen
builds its own trail, so an untested screen is an unverified behaviour — and
on this one, an unmet one.
*Status*: Implemented. *Priority*: P2.

**FR-NAV-004 — Parent-aware breadcrumb for sub-issues**
A sub-issue's breadcrumb MUST include its parent issue as a navigable
link, between the project and the sub-issue itself.
*Source*: `SPEC §15.2`. *Acceptance*:
`detail_page_omits_sub_issues_section_for_sub_issue` asserts the parent
title is present. *Status*: Implemented. *Priority*: P2.

**FR-NAV-005 — Context retention for filter and sort**
List filter and sort state MUST persist across navigation. The URL is
the primary carrier; a per-user server-side default is secondary.
*Rationale*: `SPEC §5.3` — returning from a detail screen to a list that
has forgotten its filter breaks the user's train of thought.
*Source*: `SPEC §5.3`. *Acceptance*: `view_state` test crate (**9**
tests, corrected `SPEC-003`: this read 5, drifted as tests were added
without the citation moving), including that an explicit filter
becomes the user's default and that a URL parameter overrides the
saved default. *Status*: Implemented. *Priority*: P2.
*A second carrier added beside it at 0.48.0, deliberately outside this
requirement's scope.* `NAV-002` appends a **`#fragment`** to the sprint
plan's two move redirects, so a reader returns to the row they acted on
rather than to the top of a long page. **The fragment goes after the query
string and never instead of it**, and it is **outside this requirement's
carrier by construction**: a browser never transmits a fragment, so it cannot
participate in filter or sort state the server reads. *Recorded so the two
parts of the URL are not later conflated* — this entry governs the query
string; the fragment governs where the viewport lands.
*Applied beyond its letter at 0.45.0, and the distinction kept.* `CAL-004`'s
move control carries the calendar's `view` and `date` through the issue page
and rebuilds the calendar URL on redirect, so a keyboard move returns the user
to the window they came from. **That follows this requirement's principle —
the URL is the primary carrier, and returning to a screen that has forgotten
its state breaks the user's train of thought — but not its letter**, which
governs *list filter and sort*. A calendar's view and anchor date are
navigation state, not a filter. **The requirement is not widened here**: it is
recorded so the application is not later claimed as coverage, and so the
calendar's return trip has a stated owner if it breaks. *The context is
carried as typed fields rebuilt server-side, never as a caller-supplied
redirect target.*

**FR-NAV-006 — What a screen shows before it is asked**
A screen's first content MUST be the reader's own work; analysis about
that work MUST be collapsed to a single line until the reader expands it.
*Rationale*: on a phone, a project's list view opened with **no work at
all** on screen — the first row began at 89 % of the viewport, behind
nineteen controls — and the board's first column three-quarters of the
way down. Measured 2026-11-11 on the shipped build, which is also where
the numbers in the cited section come from.
*Source*: derived (`VIEW-001` and its round 2, `060`). **The rule itself
is stated once, in `external-design §5.10`**, with the surfaces it
governs, the four obligations it carries and the measurements behind
them; this entry cites that section and does not restate it — `RFC 019`'s
own rule for a decision with one home.
*Acceptance*: `health_explainability`'s
`health_block_is_collapsed_by_default` and
`workload_strip_is_collapsed_by_default`, each asserting the outer
`<details>` after its section's own `aria-label` carries no `open`
attribute; `today_panel`'s `today_folds_rhythm_panel_by_default` for the
sibling screen `FR-PER-007` already governed.
*Status*: **Met at 0.62.0** (`VIEW-001`, `VIEW-001 r2`) for the project
board and list, and at 0.40.0 (`FR-PER-007`) for `/today`. **Issue detail
holds no disclosure at all**, so it meets this entry by having nothing to
collapse — stated because a screen that cannot fail a test is not
evidence, and that measurement is in `§5.10`'s own table rather than
asserted here.
*Priority*: P2.
*What this entry does not reach.* Ten other `<details>` elements are
neither governed nor guarded. They are a set, to be decided once; this
requirement is not widened to cover them by resemblance.

### 4.3 Projects — `FR-PROJ`

**FR-PROJ-001 — Project lifecycle**
Users MUST be able to create, view, edit, and delete projects.
*Source*: `KICK §3.2`. *Status*: Implemented. *Priority*: P0.

**FR-PROJ-002 — Personal and team projects**
A project MUST be either personal (owned by a user, no team) or
team-scoped (associated with a team). Team features such as sprints
MUST be unavailable on personal projects.
*Source*: `SPEC §7.3`. *Acceptance*: assigning a sprint to an issue in a
personal project is rejected with a validation error.
*Status*: Implemented. *Priority*: P1.

**FR-PROJ-003 — Access control**
A user MUST only access projects they own or that belong to a team they
are a member of.
*Source*: `GUI §6`. *Status*: Implemented. *Priority*: P0.

**FR-PROJ-004 — One decision per screen**
The project detail screen MUST present the project's state such that a
single primary judgement is supported, with secondary analysis collapsed.
*Source*: `SPEC §13.1`, pillar "Minimal by Default".
*Status*: Implemented. *Priority*: P2.

### 4.4 Issues — `FR-ISS`

**FR-ISS-001 — Issue lifecycle**
Users MUST be able to create, list, view, update, and delete issues
within an accessible project.
*Source*: `KICK §3.3`. *Status*: Implemented. *Priority*: P0.

**FR-ISS-002 — Issue attributes**
An issue MUST carry: title, description, status
(`open` / `in_progress` / `done`), priority, position, effort
(optional), assignee (optional), timestamps, and parent reference
(optional).
*Source*: `SPEC §8.1`. *Acceptance*: **3 of the 9 attributes carry an
asserted constraint** — title 1–200 characters, description ≤ 10,000
characters (`GUI §5`), and effort, when present, a positive integer. **The
other six are schema-shaped**: `status` by its column and the vocabulary
guard, `assignee` by a foreign key *and separately by `FR-ISS-003`'s own
acceptance*, `timestamps` by migration `0017`'s trigger, `parent reference`
by `0015`'s triggers *(whose own coverage is `FR-SUB-002`/`-003`'s gap)*, and
`position` — **which no longer exists**, removed by `ORD-001` at 0.38.0
(migration `0018`). *Status*: Implemented. *Priority*: P0.
*Citation clarified 0.46.0 (`REQ-005`, `§10.35`)*: the field listed three
length-and-type checks under a text naming **nine** attributes, without
saying which three or what holds the rest. **It now says both** — and saying
*schema-shaped* is a claim about where the constraint lives, not a claim that
something tests it.
**And the normative sentence is stale in its own right**: it still requires an
issue to carry **`position`**, a column `ORD-001` deleted seven releases ago
along with `Issue.position` from `peisear-core`'s public API. **Amending a
P0's normative text is the owner's**, so it is flagged here and not changed:
the attribute list should lose `position`. *Found while correcting the
acceptance — which is `§10.34`'s own argument for reading an entry's text
against the code rather than its neighbours.*

**FR-ISS-003 — Unassigned is a normal state**
An issue without an assignee MUST be a valid, unremarkable state, and
deleting a user MUST NOT delete their issues — ownership returns to the
pool.
*Rationale*: backlog items are routinely unassigned; cascading deletion
would destroy project history when a person leaves.
*Source*: `SPEC §8.1`. *Acceptance*: assignee foreign key uses
`ON DELETE SET NULL`. *Status*: Implemented. *Priority*: P1.

**FR-ISS-004 — Separate read and edit URLs**
The issue detail screen MUST expose read mode and edit mode at distinct
URLs (`…/issues/{id}` and `…/issues/{id}/edit`). The legacy `?edit=1`
query form MUST 308-redirect to the edit URL.
*Rationale*: edit mode is a place, not a hidden state — refresh,
browser-back, and open-in-new-tab must all behave predictably.
*Source*: `SPEC §14.3`. *Acceptance*: `issue_edit_url` test crate
(3 tests). *Status*: Implemented. *Priority*: P2.

**FR-ISS-005 — Status segment control**
The issue detail screen MUST display all three statuses as a segmented
control with the current status indicated, conveying the active state
through `aria-pressed` in addition to visual styling.
*Source*: `SPEC §22.2`. *Acceptance*: `status_segment` test crate; all
three labels present; exactly one segment carries `aria-pressed="true"`.
*Status*: Implemented. **The segment became a mutation path at 0.25.0**
(`STATUS-001`); it renders as a form whose buttons post, so the control
that was display-only is now the control that changes status.
*Priority*: P2.

**FR-ISS-006 — Status segment is display-only until Phase D**
Until the direct-manipulation phase, the status segment MUST NOT mutate
state on click; status changes go through the edit form.
*Rationale*: shipping the affordance early without the interaction lets
the layout settle without promising behaviour that does not yet exist.
*Source*: decision `DEC` in `SPEC §27` phasing. *Acceptance*:
`edit_form_keeps_existing_select_widget`. *Status*: **Expired at 0.25.0 —
satisfied for its whole term.** This requirement carried its own end
condition, and Phase D's first substep reached it. The segment mutates
state now, deliberately.
*What survives its expiry*: the edit form is a **separate, older** path and
still uses `<select name="status">`. `edit_form_keeps_existing_select_widget`
was kept and re-purposed to guard against a future change that collapses the
two paths by putting the segment into edit mode — so the test outlives the
requirement it was written for, with its reason rewritten rather than
inherited. *Priority*: P2.

**FR-ISS-007 — Explicit state transitions only**
Issue and sprint state transitions MUST result from an explicit user
action. The system MUST NOT transition state automatically.
*Source*: `BRIEF §0.2`, `GUI §9`. *Status*: Implemented. *Priority*: P0.

### 4.5 Sub-issue hierarchy — `FR-SUB`

**FR-SUB-001 — One level of nesting**
An issue MAY have sub-issues. A sub-issue MUST NOT have sub-issues of
its own. This MUST be enforced at the database layer, not only in
application code.
*Rationale*: `SPEC §8.3` chose the parent-id model precisely to keep the
hierarchy shallow and promotions cheap; deep trees would reintroduce the
navigation complexity the model avoids.
*Source*: `SPEC §8.3`, `SPEC Appendix C`. *Acceptance*: database
triggers reject nesting on both INSERT and UPDATE;
`cannot_create_sub_issue_under_a_sub_issue` returns 400.
*Amended (0.55.0, `PG-003`)*: this entry's own wording — "the database
layer", not "the SQLite database layer" — already held for a second
engine without needing a word changed. `migrations-postgres/0022_…`
carries the same depth check, raising `ERRCODE 'PE001'`, asserted on
`MessageKey` against a real server
(`dialect::postgres_tests::eleven_triggers_exist_and_none_of_them_are_foreign_key_internals`,
`translate_trigger_error_maps_all_four_remaining_validations`).
*Status*: Implemented. *Priority*: P0.

**FR-SUB-002 — Same-project constraint**
A sub-issue MUST belong to the same project as its parent.
*Source*: `SPEC §8.3`. *Acceptance*:
`creating_a_sub_issue_under_a_different_projects_issue_is_rejected`
(`sub_issues`), asserting the typed
`StorageError::Validation(MessageKey)` that `translate_trigger_error`
produces from the trigger's `RAISE`.
*Citation corrected 0.46.0 (`COV-001`, `§10.35`)*: this read **"trigger-
enforced"**, which names a mechanism **class** and no artefact — and
`REQ-004` found that **nothing in the suite had ever fired this condition**.
The trigger was real throughout; what did not exist was any executed
assertion. **There is no HTTP route that reaches it**: `create_sub_issue`
scopes `issues::find` to the URL's own `project_id`, so a cross-project parent
**404s before the trigger runs**. The test therefore asserts at the storage
boundary, one hop past the raw `RAISE` string, where the value a route *would*
render is produced.
*Citation corrected 0.54.0 (`DIA-001`)*: read *"migration `0015`'s `RAISE`"*
— migration `0022` now `DROP`s and re-`CREATE`s this trigger with a
bracketed-code `RAISE` text (matched by `trigger_error_code`, not by the
prose), so `0015` is where the trigger was born, not what currently defines
it. `translate_trigger_error` itself moved to `peisear-storage::dialect` in
the same round.
*Amended (0.55.0, `PG-003`)*: the same project-mismatch check now
exists on PostgreSQL too, raising `ERRCODE 'PE002'` rather than a
bracket, asserted on the identical `MessageKey`
(`dialect::postgres_tests::translate_trigger_error_maps_all_four_remaining_validations`).
*Status*: Implemented. *Priority*: P1.

**FR-SUB-003 — No self-parenting and no demotion with children**
An issue MUST NOT be its own parent. An issue that already has children
MUST NOT be demoted into a sub-issue (which would create a two-level
chain); its children must be promoted first.
*Source*: derived from `FR-SUB-001`. *Acceptance*:
`demoting_an_issue_to_be_its_own_parent_is_rejected` and
`demoting_an_issue_that_has_its_own_children_is_rejected` (`sub_issues`), both
asserting the typed `StorageError::Validation(MessageKey)`.
*Citation corrected 0.46.0 (`COV-001`, `§10.35`)*: as `FR-SUB-002` above —
**"trigger-enforced" named no artefact and nothing had fired either
condition**, while the sibling clause in the same file, same migration and
same trigger pair was correctly tested. That adjacency is what let the gap
read as covered. **Neither condition is reachable by any route**:
`demote_to_sub_issue` and `promote_to_top_level` have **no handler** —
`IssueForm` carries no `parent_issue_id` field — so the storage boundary is
where the assertion belongs until one exists.
*Amended (0.55.0, `PG-003`)*: both conditions now exist on PostgreSQL
too — self-parent raises `ERRCODE 'PE003'`, demote-with-children
raises `ERRCODE 'PE004'` — asserted on the identical `MessageKey`s
(`dialect::postgres_tests::translate_trigger_error_maps_a_real_self_parent_violation`,
`translate_trigger_error_maps_all_four_remaining_validations`).
*Status*: Implemented. *Priority*: P1.

**FR-SUB-004 — Independent attributes**
A sub-issue MUST be able to carry its own assignee, status, priority,
and effort, independent of its parent.
*Source*: `SPEC §8.3`, `SPEC §38.2`. *Status*: Implemented. *Priority*: P1.

**FR-SUB-005 — No automatic parent completion**
When every sub-issue reaches `done`, the parent MUST NOT automatically
become `done`.
*Rationale*: `SPEC §8.6` — the parent frequently carries integration or
review work that no child represents. A suggestion affordance is a
future extension; automatic transition is not.
*Source*: `SPEC §8.6`. *Status*: Implemented (by absence). *Priority*: P0.

**FR-SUB-006 — Top-level-only aggregate views**
Project list, board, and kanban views MUST show only top-level issues.
Sub-issues appear in their parent's detail screen.
*Source*: `SPEC §8.5`. *Acceptance*:
`list_in_project_returns_top_level_only`. *Status*: Implemented.
*Priority*: P1.

**FR-SUB-007 — Sub-issues follow the parent's sprint**
A sub-issue MUST take its sprint membership from its parent. Direct
sprint assignment to a sub-issue MUST be rejected.
*Rationale*: scheduling a parent and its children separately would
double-count effort against a sprint's commitment.
*Source*: project decision recorded in `DIGEST` (answer to design
question Q3), refining `SPEC §8.3`. *Acceptance*:
`sub_issue_inherits_parent_sprint`;
`cannot_assign_sprint_directly_to_sub_issue` returns 400;
`viewer_assigning_a_sprint_to_a_sub_issue_is_forbidden_not_validation`
returns **403**.
*Status*: Implemented. *Clarification (0.82.0, `CLR-001`)*: *rejected* does
not mean *rejected for this reason*. Until this release the handler tested
whether the target was a sub-issue **before** testing whether the actor could
write, so a read-only member was told to *"change the parent's sprint"* —
advice for something they also may not do. Authorization now runs first: a
writer still gets `400` and this message, and an actor without write rights
gets `403` and no account of the resource. **The requirement's own text is
unchanged and was never wrong**; what was wrong was the order in which two
correct refusals were tried.
*Priority*: P1.

**FR-SUB-008 — Sub-issues excluded from sprint listings**
Sprint detail listings MUST include only top-level issues, so each unit
of work is counted once.
*Source*: derived from `FR-SUB-007`. *Status*: Implemented. *Priority*: P1.

**FR-SUB-009 — Parent deletion cascades**
Deleting a parent issue MUST delete its sub-issues.
*Rationale*: matches the user's mental model ("delete the parent, the
whole subtree goes") and avoids dangling references. Users who want to
keep children promote them first.
*Source*: implementation decision, migration `0015`.
*Acceptance*: `sub_issues::deleting_a_parent_issue_cascades_to_its_sub_issues`
— a parent with two sub-issues deleted through the real `POST` route, all three
rows gone. *Status*: **Implemented and verified (0.27.0)**. *Priority*: P2.
*Note*: the test was written before the copy that describes the cascade, on the
reasoning that a confirmation naming a consequence must not be written until
the consequence is demonstrated. Had the cascade not fired, the defect would
have been orphaned sub-issues — worse than the missing sentence, and invisible
to a reader of either.

**FR-SUB-010 — Sub-issue search visibility**
Sub-issues MUST be discoverable through search. Search results SHOULD
indicate the parent context.
*Source*: `SPEC §38.1`. *Status*: **Met** — `search_result_shows_parent_for_sub_issue_and_omits_for_top_level`.
*Priority*: P2.
*Correction (0.40.0, `REQ-001`)*: read *Partial — sub-issues are searchable;
parent breadcrumb in results is Specified (RFC 003)*. The breadcrumb ships.

### 4.6 Teams and membership — `FR-TEAM`

**FR-TEAM-001 — Team lifecycle and membership**
Users MUST be able to create teams, and administrators MUST be able to
add members and change roles.
*Source*: `KICK`, `SPEC §9.1`, `GUI §5`. *Status*: Implemented.
*Priority*: P1.

**FR-TEAM-002 — Role model**
The system MUST support the roles admin, member, and viewer, with
increasing restriction on mutation.
*Source*: `GUI §6`. *Status*: **Met since 0.79.0** (recorded `Implemented`
from the baseline until 0.79.0, when `PERM-001`/`PERM-002` made it true of
the viewer role — `write_permission`'s 20 tests). Before that, *increasing
restriction on mutation* held for admin and member but not for a viewer on
any issue write route; `§10.68` records what was reachable and how it was
measured. *Priority*: P1.

**FR-TEAM-003 — Last-admin guard**
The system MUST prevent a team from losing its last administrator.
*Source*: `GUI §5`. *Status*: **Met** (recorded Implemented (untested) until 0.40.0; `REQ-001`) — `race_guards`' four last-admin tests. **Atomic only since 0.39.0** (`RACE-001`); it was false under concurrency before. *Priority*: P2.

**FR-TEAM-004 — Non-member concealment**
A non-member requesting a team detail screen MUST NOT learn whether the
team exists.
*Source*: `GUI §6`. *Status*: **Met** (recorded Implemented (untested) until 0.40.0; `REQ-001`) — probe: a non-member gets byte-identical 404 bodies for an existing and a nonexistent team, on four routes. **Timing not measured**. *Priority*: P1.

**FR-TEAM-005 — Privacy footnote**
The team detail screen MUST display, as fixed text, a note stating that
project trends and workload distribution are visible to all members,
that personal sustainability data is visible only to the individual, and
that admin is a management role rather than an oversight role.
*Source*: `SPEC §11.4`, `SPEC §29.6`. *Acceptance*: the string
"management role, not an oversight role" appears on the team detail
screen. *Status*: **Met** (recorded Implemented (untested) until 0.40.0; `REQ-001`) — the footnote renders on a member's team page. **Covered by two tests, and neither alone covers this *Acceptance* clause.** The words are byte-pinned in `peisear-i18n` (`tests/rendering.rs:105`); `the_team_privacy_footnote_renders_on_the_team_screen_for_every_role` (`aggregate_privacy.rs:587`) asserts the **rendered** `TeamPrivacyFootnote` appears on `/teams/{slug}` for **admin, member and viewer** — so it pins that the key reaches that screen, not what it says, and the i18n test pins what it says. **Pinned since 0.41.0** (`REQ-002`, `edea18c`), confirmed load-bearing twice by plant: removing the paragraph fails it, and rendering the footnote for admins only fails it **on the member's screen**, which is this requirement's own reader. *Clause corrected 2026-11-03: it read **No web test asserts it on the screen** for twenty-two releases — `§10.34` instance 12. The architect's grep searched `peisear-web` for the literal words *"management role, not an oversight role"*; the test renders the message key and compares against that, so the words are in its output and never in its source. **A literal-string needle could not have found this test, and the conclusion drawn from its silence was published twice.*** *Priority*: P1.

### 4.7 Sprints — `FR-SPR`

**FR-SPR-001 — Sprint lifecycle**
A sprint MUST progress through `planned` → `active` → `completed`, with
each transition triggered by an explicit administrator action. **A completed
sprint MAY be returned to `active` by an explicit administrator action
(*reopen*)**; no other backward transition exists.
*Source*: `SPEC §9.1`, `SPEC §17.3`. *Status*: Implemented; **reopen added at
0.39.0** (`DEC-053`). *Priority*: P1.
*Amendment (0.39.0, `DEC-053`) — why a backward transition exists at all.*
`SPRINT-001` and `SPRINT-002` close `FR-SPR-004` in all three directions, and
closing it fully means a sprint completed **by mistake** can never be
corrected: its figures are wrong and frozen. The owner accepted reopen as the
answer rather than leaving a completed sprint's membership editable. The
distinction the decision rests on: **a correction becomes a deliberate,
visible state change someone performed, instead of a silent edit to a finished
record.** Reopen therefore does not weaken `FR-SPR-004` — it is what makes
enforcing it tolerable. `FR-SPR-002` binds it: a reopen is refused while the
team has another active sprint, on the same rule and the same atomicity as
`start`.

**FR-SPR-002 — One active sprint per team**
A team MUST have at most one active sprint at a time.
*Source*: `GUI §5`. *Status*: **Met** — enforced atomically and tested since
0.39.0 (`RACE-001`). *Priority*: P2.
*Correction (0.39.0)*: this read `Implemented (untested)`, and the second word
was doing more work than it could carry. The rule was enforced by a read on
one connection followed by a write on another, with no transaction between
them, so **twelve simultaneous starts left six active sprints** — measured, not
inferred. `RACE-001` put the check and the write under one `BEGIN IMMEDIATE`;
`race_guards` now covers both the concurrent case and the sequential refusal
naming the active sprint. **`untested` was the accurate half of the old
status**, and an untested P2 invariant held for four months by a check that
did not hold it is the argument for `§10.17`'s entry.

**FR-SPR-003 — Carry-over is factual, not failure**
Work not completed within a sprint MUST be described neutrally
("X carried over"), never as failure or shortfall.
*Source*: `SPEC §3` vocabulary table. *Status*: Implemented.
*Priority*: P1.

**FR-SPR-004 — A completed sprint's record is fixed**
**What a sprint reported when it completed MUST NOT change afterwards**: its
committed and completed totals, its counts, its carried-over figures and its
burndown series. The record MUST be captured at completion and read from the
capture thereafter; it MUST NOT be recomputed from current data
(`DEC-054`, RFC 013). Only `FR-SPR-001`'s explicit reopen discards it, and a
reopened sprint captures afresh when completed again.
**Membership is deliberately not frozen.** An issue may leave a completed
sprint — that is `FR-SPR-003`'s carry-over, the designed path for unfinished
work — and the captured record is unaffected by its leaving.
*Rationale*: editing a completed sprint rewrites history and corrupts
trend data.
*Source*: derived; RFC 001 requirement 8. *Status*: **Met at 0.39.0**
(`SPRINT-001`, `SPRINT-002`). *Priority*: P2.
*Correction (0.39.0) — twice, and the second is larger.* The old status read
*"Specified (the planning screen enforcing this is unbuilt)"*, locating the
omission in one unbuilt screen when **three shipped routes** reached it, none
of them that screen: the issue form's unassign branch, `plan_remove`, and
`add_issue`'s upsert, which moves a membership and so removes it from whatever
sprint held it.
**Then the requirement itself turned out to be the wrong mechanism.** Its old
text protected *membership*, which is **one of four inputs** to the figures it
exists to protect: `summary` computes `completed_points` from each member's
**current** `status`, and `burndown` from `status`, `effort` and `updated_at`.
**A completed sprint's record therefore drifted with no membership change at
all** — carry an issue over, finish it a month later, and the completed
sprint's completed total rises. Two handoffs written against the old wording
(`SPRINT-001`, `SPRINT-002`) would have blocked the product's designed
carry-over flow to buy a guarantee neither could deliver; the dev team stopped
the second before writing code, having measured the flow it would break. RFC
0013 replaced the mechanism. **A rationale is worth more than the sentence
built on it**, and the rationale here — *"editing a completed sprint rewrites
history and corrupts trend data"* — was right throughout. Measured on the shipped product, a completed sprint recording
`committed 15 / completed 8 / 3 issues` read `0 / 0 / 0` after three ordinary
unassigns, and `12 / 2` after one issue was assigned elsewhere. **A requirement
whose status blames an unbuilt screen is not read as describing routes that
exist** — the same failure `FR-DM-001` recorded twice, in a second
requirement. The status now names what was checked rather than what was
missing.
*Sequencing note*: `SPRINT-001` closed two of the three routes and the third
stayed open for one handoff, during which a user was told *"Cannot remove
issues from a completed sprint"* by one control while another did exactly
that. **A protection that can be walked around is worse than none**, because
the message asserts a guarantee the product does not keep; `SPRINT-002` is
scheduled in the same release for that reason.

### 4.8 Sprint planning screen — `FR-PLAN`

**FR-PLAN-001 — Bulk sprint assignment screen**
The system MUST provide `/teams/{slug}/sprints/{sprint_id}/plan` with a
backlog column and a sprint-items column, allowing issues to be moved
between them without visiting each issue.
*Rationale*: `SPEC §17.1` — assigning twenty candidates one at a time
during a planning session is prohibitive friction.
*Source*: `SPEC §17`. *Status*: **Met** —
`plan_page_renders_two_columns_for_planned_sprint`,
`add_to_sprint_via_button_succeeds`.
*Priority*: P2.
*Correction (0.40.0, `REQ-001`)*: read *Specified (RFC 001, target 0.20.0)*.

**FR-PLAN-002 — Button-based moves before drag**
The first implementation MUST provide button-driven moves. Drag and drop
is deferred to the direct-manipulation phase.
*Source*: `SPEC §38.1`. *Status*: **Implemented in both halves** — buttons at
0.22.0 (`PLAN-001`), drag at 0.35.0 (`PLAN-002`, RFC 004c / D-4).
*Priority*: P2.

**This requirement was fulfilled rather than superseded, and the order it
named is the reason the drag was cheap.** Because the button path already
existed and worked, the drag is an enhancement over an endpoint that was
already correct, and RFC 004's requirement 0 — a working no-JavaScript path
ships first — was satisfied before `PLAN-002` began. **The buttons remain**,
as the keyboard path, the no-JavaScript path and the touch path: HTML
drag-and-drop does not fire for touch input (RFC 004's cross-cutting
requirement 10), so the drag reaches a pointer and nothing else.

**FR-PLAN-003 — Backlog filtering**
The backlog column MUST be filterable by project, priority, and
assignee, with filter state reflected in the URL.
*Source*: `SPEC §17.2`, RFC 001. *Status*: **Met** (recorded Specified until 0.40.0; `REQ-001`) — `filter_round_trip_narrows_backlog_and_survives_move`. *Priority*: P2.

**FR-PLAN-004 — Capacity hint is advisory**
The sprint column MUST show committed effort and MAY show a capacity
hint. The hint MUST be presented as guidance, never as a hard limit or
a target to hit.
*Rationale*: `SPEC §17.3` explicitly marks this "not a hard limit"; a
limit would convert planning into a quota.
*Source*: `SPEC §17.3`. *Status*: **Met on the MUST limb; the MAY limb is
not built, which is not an outstanding obligation.** The sprint column shows
committed effort — `CommittedTotalLabel` is built at
`components/sprint_plan.rs:93` and rendered at `:149` — and it is **pinned by
`committed_total_matches_sum_of_effort` (`sprint_plan.rs:504`)**, which sums
effort across the sprint's issues and asserts the total reads `13 pt`. No
capacity hint is rendered, and a **MAY** not exercised is a choice, not a gap;
the clause that matters — never a hard limit or a target — cannot be
violated by a hint that does not exist. *Clause corrected 2026-11-03: this read
a bare **Specified** for twenty-two releases while its mandatory half shipped
and was tested — `§10.34` instance 10, and the resolution of the `FR-PLAN-004`
clause `§10.16` recorded as outstanding: the status now says which reading it
is recording against, per limb.* *Priority*: P2.

**FR-PLAN-005 — Team-scoped backlog**
The backlog MUST draw only from team-scoped projects, excluding members'
personal projects.
*Source*: RFC 001 open question 1, resolved. *Status*: **Met** (recorded Specified until 0.40.0; `REQ-001`) — probe: a personal project's issue is absent from the backlog, a team project's present. **Pinned since 0.41.0** by `a_personal_projects_issue_is_not_in_the_team_backlog` (`sprint_plan.rs`), which asserts the absence on the rendered page *and* in the storage read. *Clause corrected 2026-11-03: it read **No test pins the exclusion** for twenty releases after `REQ-002` (`edea18c`) pinned it — `§10.34` instance 8, found by checking the sentence against the suite instead of reading it.*
*Priority*: P2.

### 4.9 Project health — `FR-HLT`

**FR-HLT-001 — Indicator set**
The system MUST compute a set of project-health indicators covering, at
minimum: work completion trend, staleness of in-flight work, recent
activity, concentration of work on individuals, long-stale work, and
WIP-limit compliance.
*Source*: `BRIEF §1.1`, `SPEC §28.1`. *Status*: Implemented —
see §10.1 for divergence from the indicator names in `SPEC §28.1`.
*Priority*: P1.

**FR-HLT-002 — Normalisation**
Each indicator MUST normalise to a 0.0–1.0 scale where 0.0 is the
problematic end and 1.0 the healthy end, absorbing any direction
inversion during normalisation, and MUST clip extreme values so a single
outlier cannot dominate.
*Source*: `BRIEF §4.3`. *Status*: Implemented. *Priority*: P1.

**FR-HLT-003 — Insufficient data is not a negative state**
When data is inadequate, the indicator MUST report `Insufficient` rather
than failing to compute or rendering as a poor score.
*Source*: `BRIEF §4.2`. *Status*: Implemented. *Priority*: P1.

**FR-HLT-004 — Trend direction**
Each indicator MUST expose a trend derived from a 7–14 day median
window, expressed as direction only (higher / stable / lower) in neutral
colours.
*Source*: `SPEC §28.5`. *Status*: Implemented. *Priority*: P2.

**FR-HLT-005 — Human-language explanation**
When an indicator is in a non-healthy state, the system MUST present a
plain-language sentence describing what is happening, in place of raw
computed values.
*Rationale*: `SPEC §28.6.2` — "3 issues haven't moved in over two weeks"
is actionable; "long_stale_ratio = 0.30 (−15)" is not.
*Source*: `BRIEF §4.4`, `SPEC §28.6`. *Acceptance*: **none — see below.**
*Status*: **Implemented, unverified** (was `Implemented` with a citation that
did not hold). *Priority*: P1.

*Citation withdrawn 2026-08-26 (`QA-018`).* This cited
`health_explainability`'s `human_explanation_omits_good_indicators`. After its
fixture that test's body is:

```rust
if body.contains("Throughput") {
    // Either way the test passes; this is a smoke check.
    let _ = body;
}
```

Beyond a status assertion it **asserts nothing about explanations and cannot
fail for any response the server could produce.** The behaviour is implemented
and correct on inspection; the evidence named for it was not evidence.

*What a real test would assert*, recorded so the next attempt does not repeat
the original's hesitation — its own comment declined to pin wording, which is
why it pinned nothing: force a deterministic non-healthy indicator; assert an
explanation row exists for it; assert healthy and insufficient indicators
produce none; and assert the row contains no `identifier = value` form, which
is the *"in place of raw computed values"* clause as an absence.

*This needs no browser.* The explanations are server-rendered and the existing
HTTP harness already receives them — it is a fixture-control problem, not a
rendering one, and must not be scheduled behind `§10.15`'s browser question.

*Re-confirmed 2026-11-25 (`STAT-001`, `067`), not verified.* This series'
own subject is a reading rule, not a new test — read
`crates/peisear-web/tests/health_explainability.rs`'s own
`human_explanation_omits_good_indicators` (the cited test named above)
directly: it is still the identical smoke-check body quoted at
`QA-018`, unchanged since. Writing the real test the paragraph above
("What a real test would assert") already describes is feature work
this round did not take on; the status stays `Implemented, unverified`
rather than being softened on the strength of a citation that still
does not hold.

**FR-HLT-006 — Explanation neutrality**
Explanation text MUST be descriptive and MUST NOT contain evaluative
words or directives.
*Source*: `SPEC §3`, `NFR-LANG-001`. *Status*: **Implemented and
guarded** — `find_violations` runs over every `MessageKey` in
`MessageKey::all()`, which includes all seven `IndicatorExplanation*`
keys. *Wording corrected 2026-11-03: this read `Implemented (untested —`
and then spent sixty words reversing its own first three, on a **P0**. A
status that needs a parenthetical to contradict itself is read at a
glance as the thing it denies — the `§10.34` class without a false fact
in it. The history it was carrying is kept below, where history belongs.
(Original note: **corrected 0.40.0 (`REQ-001`): a guard does exist** — `find_violations` runs over every `MessageKey` in `MessageKey::all()`, which includes all seven `IndicatorExplanation*` keys. The old text read *"no automated vocabulary guard exists"*, and it was the **only** finding of that audit in the dangerous direction: a recorded gap that is not there invites someone to build the guard a second time.)* *Priority*: P0.

**FR-HLT-007 — Indicator basis is traceable**
Each indicator MUST offer a route to its basis: the underlying issue
list, the calculation, and recent history — not only a tooltip.
*Source*: `SPEC §28.3`, Definition of Done `§41.3`. *Acceptance*:
`basis_route` — **a basis test for each of the five non-excepted indicators**
(`throughput`, `staleness`, `activity`, `bus-factor`, `long-stale`), each
asserting its basis set **exactly**; plus the excepted indicator's own
absence test and a 404 edge case.
*Acceptance corrected 0.47.0 (`HLT-003`, `§10.35`)*: this cited *"5 tests"*
against a population of five non-excepted indicators, and **two were
covered**. `linked_indicators_render_distinguishing_basis_links` — **plural**
— exercised Throughput alone, which is why this entry read like a legitimate
sample for six releases; it is now widened to all five. *The shared
`health_indicator_basis` handler is **not** a reason to sample one and trust
the rest*: `basis_for` forks per kind, returning a different field for each,
so three untested kinds were three untested computations.
*Two traps recorded, because either would have produced tests that pass and
prove nothing.* **`basis_for` returns `Some(&[])` for an empty set** on the
five, and `None` only for the excepted one — so these routes answer **200
with nothing listed, never 404**, and a 404 assertion would pass against a
slug typo. And **the slugs are hyphenated** (`bus-factor`, `long-stale`): an
earlier pass reported two of them untested after grepping the underscored
forms, which was the right answer from the wrong needle.
*And widening the plural test found a rule nobody had written down*: a
non-empty basis is **not** sufficient for a basis link to render, because
`human_explanation` returns `None` for `Good` and `Insufficient`, and a basis
link only exists on an explanation row. **Found by running the test and
reading the failure**, not by reasoning about it. *Status*: **Partial (`HLT-001`,
post-0.28.0) — two of three limbs.** Basis and calculation ship; **history is
deferred.** *Priority*: P2. *Spelling normalised (`SPEC-002`): this line read
"Partially implemented" until now, the same status as every other `Partial`
entry spelled a second way.*

*Amended (RFC 008 §2, owner-approved 2026-08-27)*: this read *each* indicator
MUST offer a route to its basis. **WIP compliance is excepted**, because its
basis is *which assignees are over their limit* and a WIP limit is named in
`NFR-PRIV-001`'s own inventory as visible only to its subject. A blanket MUST
that cannot be met for one of six cases is a requirement that gets quietly
not-met; the exception is carved, its reason recorded, and a test asserts the
absence.

**The exception is structural rather than special-cased.** The design returns
each indicator's basis *set* from the computation that produced its count; WIP
compliance's basis is users, not issues, so its computation returns nothing and
the route has nothing to render. A future contributor cannot helpfully "fix"
the asymmetry without inventing a users-shaped basis first.

*Why the design is not a filter.* The first attempt was to link to the issue
list with query parameters. **Three of six indicators cannot be expressed that
way** — `status` matches exactly one value where in-flight is two, every sort is
descending, and staleness uses an event-aware clock rather than a column
compare. Reproducing that logic in the web layer would have put the staleness
clock in two places and let them drift invisibly: the indicator says four, the
link shows three. **The count is now the length of its own membership**, so the
two cannot disagree.

*History, deferred and why.* An indicator's history is a time series, and for a
project with one active contributor it is that person's history — the shape
`NFR-PRIV-007` suppressed at 0.28.0. Building it needs `QA-017`'s contributor
predicate and its own audit.

**FR-HLT-008 — Composite is not a headline score**
The composite indicator MUST be displayed alongside the individual
indicators at equal weight. The system MUST NOT present a single
aggregate score as the headline representation of project health, and
MUST NOT render a 0–100 gauge or progress bar.
*Rationale*: `SPEC §28.4` — a headline score invites the user to stop at
the number instead of reading the indicators that would tell them what
to do.
*Source*: `SPEC §28.4`, `SPEC §28.6.2`. *Acceptance*:
`health_presentation_has_no_headline_score`,
`composite_renders_beside_indicators_not_as_a_headline`. *Status*:
**Implemented (0.20.0)** — the score badge is retired; the composite
renders as one chip among the six, inside the same disclosure, keeping its
trend and summary sentence but carrying no number. *Priority*: P1.

**FR-HLT-009 — Computation and presentation are separate concerns**
Internal computation MAY use arbitrary statistical sophistication.
Presentation MUST NOT expose scores, gauges, percentages of achievement,
rankings, or evaluative colour contrast.
*Rationale*: `SPEC §28.6` — accuracy is the source of the product's
value and is invisible to the user; the constraint applies to
presentation only.
*Source*: `SPEC §28.6`. *Status*: **Met** —
`health_presentation_has_no_headline_score`, and the explanation text's
separation is covered by `FR-HLT-006`'s vocabulary guard.
*Correction (0.40.0, `REQ-001`)*: this read *Partial — the separation holds for
explanation text but not for the score badge (see `FR-HLT-008`)*. That clause
contradicted `FR-HLT-008`, which records that badge **retired at 0.20.0** and
cites `health_presentation_has_no_headline_score`. Both could not be current.
**`FR-HLT-008` is the accurate one** — the badge is gone — so the exception is
withdrawn and this requirement holds without it. Two entries disagreeing about
the same shipped fact is the failure `§10.17` records; a reader resolving it
either way got a different product.
*Priority*: P1.

### 4.10 Personal sustainability — `FR-PER`

**FR-PER-001 — Personal dashboard**
The system MUST provide `/today`, showing the authenticated user's own
current load, work rhythm, and sustainability signals.
*Source*: `BRIEF §2.2`, `SPEC §12`. *Status*: Implemented. *Priority*: P0.

**FR-PER-002 — WIP limit and overage detection**
The system MUST track the user's in-flight assigned issue count against
an effective WIP limit and indicate when the count exceeds it. The
default limit is 3, adjustable per user.
*Source*: `BRIEF §1.2`. *Status*: Implemented. *Priority*: P1.

**FR-PER-003 — Capacity periods**
The user MUST be able to define capacity in points, optionally scoped to
a date period, with overlapping periods rejected.
*Source*: `BRIEF §1.2`, `GUI §5`. *Status*: Implemented. *Priority*: P1.

**FR-PER-004 — Burnout signals**
The system MUST derive, for the individual only: an overload streak
(consecutive snapshots over capacity) and a stalled-assignment measure
(age of the oldest in-flight assigned issue).
*Source*: `BRIEF §1.2`, `SPEC §11.1`. *Status*: Implemented. *Priority*: P1.

**FR-PER-005 — Estimation drift**
The system MUST expose the user's tendency toward under- or
over-estimation, framed as an aid to planning realism and never as a
performance measure.
*Source*: `BRIEF §1.3`. *Status*: Implemented. *Priority*: P2.

**FR-PER-006 — Single "what to read first" callout**
`/today` MUST surface at most one prioritised callout, chosen by a
strict precedence chain: sustained burnout signal, then WIP over limit,
then long-stale assigned work. If none applies, no callout is rendered.
*Rationale*: `SPEC §12` and the Minimal-by-Default pillar — two
simultaneous callouts dilute both; a manufactured callout in a healthy
state is noise that trains the user to ignore the slot.
*Source*: `SPEC §12.2`, `BRIEF §0.3`. *Acceptance*: `me.rs`'s
`read_first_tests` module — **four conditions in isolation, three tie-breaks,
and both boundaries** — plus `today_panel`'s
`today_renders_exactly_one_callout_when_wip_is_over_the_limit`, which asserts
the rendered **count**, and `today_renders_no_callout_for_fresh_user` for the
empty case. *Status*: Implemented.
*Acceptance corrected 0.47.0 (`PER-001`, `§10.35`)*: this cited **only**
`today_renders_no_callout_for_fresh_user` — **the case where nothing applies**
— for a requirement whose content is a **precedence chain**. Nothing exercised
the chain.
**The code has four conditions, not the three the sentence above names**:
burnout is two (`overload_streak_days`, then `stalled_assigned_max_days`),
then WIP, then long-stale. **And two boundaries its own comments call
deliberate**: WIP uses strict `>`, because *being exactly at the limit is the
limit, not over it*, and `long_stale_count >= 1` is permissive on purpose. A
test using *well over* passes equally against `>=`, so the boundary is the
only assertion that pins the stated meaning.
*Why the tie-breaks are the requirement and not an extra.* **A chain is only
a chain where two conditions compete**; four isolated tests would exercise
four independent conditions. Each tie-break test was verified by **inverting
the corresponding pair of arms** and confirming it catches the inversion.
*The at-most-one clause is asserted as a count*, not as the presence of the
expected callout — which would pass against a page rendering all four.
*Priority*: P1.

**FR-PER-007 — Secondary panels collapsed by default**
On `/today`, the rhythm panel MUST be collapsed by default; the current
load panel MUST remain always visible; the sustainability panel MUST
self-expand only when a signal reaches its watch threshold.
*Source*: `SPEC §12.2`, Definition of Done `§41.4`. *Acceptance*:
`today_folds_rhythm_panel_by_default`. *Status*: Implemented.
*Priority*: P1.

**FR-PER-008 — Pace framed as approximate**
Any pace or cycle-time figure MUST be presented as a coarse
approximation with an explicit caution against over-interpretation.
*Source*: `BRIEF §1.3`, `SPEC §12`. *Status*: Implemented. *Priority*: P2.

### 4.11 Notifications and inbox — `FR-NTF`

**FR-NTF-001 — Edge-triggered dispatch**
Notifications MUST fire only at the moment a threshold is first crossed,
not repeatedly while the condition holds.
*Source*: `SPEC §29.1`. *Status*: Implemented. *Priority*: P0.

**FR-NTF-002 — Cooldown**
The system MUST suppress repeat notifications of the same kind to the
same user within a 24-hour cooldown window.
*Source*: `SPEC §29.1`. *Status*: Implemented. *Priority*: P1.

**FR-NTF-003 — Severity ceiling**
Notification severity MUST be limited to `Info` and `Watch`. A
`Concern` severity MUST NOT be introduced.
*Source*: `SPEC §29.1`, Definition of Done `§41.2`. *Status*:
Implemented. *Priority*: P1.

**FR-NTF-004 — Inbox**
The system MUST provide `/inbox` listing the user's notification
history, visually distinguishing unread from read.
*Source*: `SPEC §19`. *Status*: Implemented. *Priority*: P1.

**FR-NTF-005 — Mark all read**
The inbox MUST offer a prominent action to mark all notifications read,
hidden when there are none unread.
*Source*: `SPEC §19.3`. *Status*: **Met** (recorded Specified (RFC 003) until 0.40.0; `REQ-001`) — `POST /inbox/mark-all-read`; probe: the control is absent with nothing unread, present with one. **Pinned by `mark_all_read_is_offered_only_while_something_is_unread` (`inbox_refinements.rs:385`)**, which asserts `action="/inbox/mark-all-read"` is **absent** on an empty inbox and present once something is unread — both limbs, in one test named after the property. *Clause corrected 2026-11-03: it read **The hidden-when-none limb is untested** — `§10.34` instance 11, and the fourth in two days. Found by the first bounded probe of the status census, not by reading.* *Priority*: P2.

**FR-NTF-006 — Silence-all and its release affordance**
The user MUST be able to silence all notifications. When silenced, the
inbox MUST display a pinned banner offering single-click resume.
*Rationale*: `SPEC §29.3.2` — a user who silenced notifications months
ago should not have to remember where the setting lives.
*Source*: `SPEC §29.3.2`. *Status*: **Met** —
`banner_absent_by_default_present_after_silence_absent_after_resume`.
*Priority*: P2.
*Correction (0.40.0, `REQ-001`)*: read *Partial — silence-all exists in
settings; the pinned inbox banner is Specified (RFC 003)*. The banner ships.

**FR-NTF-007 — Deferred email opt-in**
The email opt-in prompt MUST appear only after the user has received
their first in-app notification, not at registration.
*Rationale*: `SPEC §29.3.1` — asking before the user has seen what a
notification looks like requests a decision without information.
*Source*: `SPEC §29.3.1`, `SPEC §19.4`. *Status*: **Implemented (0.24.0)**
— RFC 003 as rewritten, handoff `INBOX-001`. *Acceptance*:
`inbox_refinements` tests 5 and 6. *Priority*: P2.
*Note*: the settings-page prompt this replaced could be answered before the
user had received anything, which is the state this requirement exists to
prevent. Moving it was therefore a correction, not only a relocation — and
the old route was removed rather than left as a second, non-compliant path.

**FR-NTF-008 — Graceful degradation without SMTP**
With SMTP unconfigured, the system MUST log a warning at startup and
continue operating with in-app notifications. With SMTP configured but
unreachable, send failures MUST be logged without disrupting in-app
delivery.
*Source*: `SPEC §29.5`. *Status*: Implemented. *Priority*: P1.

**FR-NTF-009 — Recipient-only access**
Notification records and actions MUST be accessible only to their
recipient.
*Source*: `SPEC Appendix E.1`, `GUI §5`. *Status*: Implemented.
*Priority*: P0.

### 4.12 Search — `FR-SCH`

**FR-SCH-001 — Global search**
The system MUST provide search across projects and open issues the user
can access, with a type-ahead affordance and a full results screen.
*Source*: `SPEC §4.5`, `SPEC §6.7`. *Acceptance* (added 0.82.0, `SRC-001`
and `SRC-002` — this entry carried none before):
`results_page_search_beyond_page_four_is_not_silently_cut`;
`results_page_project_search_beyond_page_four_is_not_silently_cut`;
`results_page_deep_page_is_honest_at_ten_thousand_fifty_matches`.
*Status*: Implemented. *Amendment (0.82.0, `RFC 042`)*: **a full results
screen is one a reader can page to the end of.** Until this release the
handler asked storage for `page × 50 + 1` rows from row zero on every
request while storage silently clamped any request to `MAX_LIMIT = 200`, so
**at page 4 the clamp ate the sentinel row** the handler fetches to answer
*is there more* — and a searcher who only clicked *Next* was told 200
results were all there were, with thousands more matching and never looked
at. Measured by rendering, at 10,050 seeded matches. Search now pages in
SQL, one page per query, and at the last navigable page — `MAX_PAGE`, 200 —
it **states that it is a cap** rather than showing a `Next` whose target
returns the same page. The governing rule is `RFC 042 §2`: *a list a user
can grow is paginated or rendered whole, and it is never silently cut.*
*Priority*: P1.

**FR-SCH-002 — Access scoping**
Search MUST NOT return projects or issues the requesting user cannot
access.
*Source*: `SPEC §11.5`. *Acceptance*:
`typeahead_does_not_leak_other_users_projects`. *Status*: Implemented.
*Priority*: P0.

**FR-SCH-003 — Completed work excluded from type-ahead**
Type-ahead MUST exclude issues in `done` status.
*Rationale*: type-ahead serves navigation to active work.
*Source*: `SPEC §4.5`. *Acceptance*: `typeahead_excludes_done_issues`.
*Status*: Implemented. *Priority*: P2.

**FR-SCH-004 — Literal matching of special characters**
Search MUST treat pattern meta-characters in user input literally.
*Source*: security hardening; `KICK §7`. *Acceptance*:
`typeahead_handles_like_meta_characters`; storage-level escape unit
tests. *Status*: Implemented. *Priority*: P1.

### 4.13 Calendar — `FR-CAL`

**FR-CAL-001 — Personal calendar**
The system MUST provide `/today/calendar`, showing only issues assigned
to the authenticated user, across all their projects.
*Source*: `SPEC §16`, `SPEC §10.2`. *Status*: **Met** —
`personal_calendar_renders_only_my_issues`.
*Priority*: P2.
*Correction (0.40.0, `REQ-001`)*: read *Specified (RFC 002, target 0.21.0)*.
*Withdrawn (`SPEC-004`): superseded.* `/today/calendar` is a real route
(`app.rs`, handler in `handlers/calendar.rs`) and the entry's own named
test, `personal_calendar_renders_only_my_issues`, passes against the
tree today. This entry's own four siblings (`FR-CAL-002`, `-004`,
`-005`, `-008`) each carry the identical note and all four went
`Specified` → `Met` at this same `REQ-001`; this one read as the single
exception that went the other way, and the tree says it did not. The
status above (`Met`) is correct; the correction note is the stale
artefact, left in place rather than deleted, per this document's own
convention for a claim that no longer holds (`§10.47`).

**FR-CAL-002 — Project calendar**
The system MUST provide `/projects/{id}/calendar`, showing the
project's top-level issues on a time axis.
*Source*: `SPEC §16`. *Status*: **Met** (recorded Specified until 0.40.0; `REQ-001`) — `project_calendar_requires_access`, `sub_issues_appear_on_neither_axis`. *Priority*: P2.

**FR-CAL-003 — Planned time attributes**
Issues MUST carry optional planned start and planned end timestamps to
support calendar placement.
*Source*: `SPEC §38.1`. *Status*: **Implemented** — migration `0016` at
0.23.0; **written by a second path since 0.36.0**, the day view's
drag-to-reschedule (`CAL-003`, RFC 004d / D-3), which moves both timestamps
by one delta through a narrow endpoint beside the edit form. Note the scope
reduction recorded in §10.5. *Priority*: P2.

**The ordering constraint lives in the schema, not in a handler**, and this is
worth recording because a handoff of mine asserted the opposite. Migration
`0016` originally created `issues_planned_range_check_insert`/`_update`,
which abort when both dates are set and the end precedes the start;
**migration `0022` (`DIA-001`, 0.54.0) `DROP`s and re-`CREATE`s both with a
bracketed-code `RAISE` text**, same condition, so `0016` is no longer what a
reader of the live schema would find defining them. `translate_trigger_error`
(now in `peisear-storage::dialect`) maps that to a worded message.
*Amended (0.55.0, `PG-003`)*: `migrations-postgres/0022_…` carries
the same condition as a PostgreSQL trigger function, raising
`ERRCODE 'PE005'`; `translate_trigger_error`'s PostgreSQL body reads
that code directly (no bracket to parse on this backend) and
produces the identical `MessageKey`
(`dialect::postgres_tests::translate_trigger_error_maps_all_four_remaining_validations`,
proved against a real server). The ordering constraint now lives in
the schema on every backend, not in a handler on any — SQLite and
PostgreSQL since `0.56.0`, MariaDB since `0.75.0` (`MDB-001`, the same
rule among its eleven, proved against a real server). **Neither writing path re-checks it** — the edit
form because the trigger is the authority, and the reschedule because moving
both timestamps by one delta cannot invalidate an ordering that was already
valid.

**FR-CAL-004 — Sprint band on project axis only**
The project calendar MUST overlay a band for active sprints overlapping
the visible window. The personal calendar MUST NOT show sprint bands.
*Source*: `SPEC §16.3`, `SPEC §16.4`. *Status*: **Met** (recorded Specified until 0.40.0; `REQ-001`) — `sprint_band_only_for_active_sprint`; probe: no band on the personal axis. *Priority*: P2.

**FR-CAL-005 — Empty time is not penalised**
The calendar MUST NOT fill, highlight, or comment on unscheduled time.
Crowding MAY be indicated quietly; emptiness MUST NOT be.
*Rationale*: `SPEC §10.4` — an asymmetric design. Flagging gaps converts
a planning aid into a pressure instrument.
*Source*: `SPEC §10.4`, `SPEC §16.3`. *Status*: **Met** (recorded Specified until 0.40.0; `REQ-001`) — probe: no *empty*/*free*/*gap* copy on any calendar. **Pinned since 0.41.0** by `an_unscheduled_day_carries_no_comment_and_no_fill` (`calendar_surfaces.rs`), which asserts no fill, no state colour or tooltip, no chip or badge, and the date and nothing else. *Clause corrected 2026-11-03: it read **No test asserts an unscheduled day carries no comment** for twenty releases, while the test that asserts exactly that is named after the sentence — `§10.34` instance 9, and the same `REQ-002` commit pinned this and `FR-PLAN-005` together.* *Priority*: P1.

**FR-CAL-006 — No team-axis calendar**
The system MUST NOT provide a team-axis calendar.
*Rationale*: `SPEC §11.3` — aggregating members' schedules is exactly
the oversight capability the product refuses to build. This exclusion is
permanent, not deferred.
*Source*: `SPEC §11.3`, `SPEC §10.2`. *Status*: Implemented (by
absence). *Priority*: P0.

**FR-CAL-007 — No efficiency metrics**
The calendar MUST NOT display occupancy rate, week-over-week comparison,
free-hours totals, or any derived efficiency figure. Factual enumeration
of scheduled items is permitted.
*Rationale*: `SPEC §16.6` lists these explicitly, including the
seemingly benign "free time: 4 hours", because a positive framing is
still pressure.
*Source*: `SPEC §16.6`. *Status*: **Met at 0.40.0** (`CAL-004`).
*Priority*: P0.
*History*: this read *Specified — RFC 002 mandates a guard test asserting
these strings are absent* while **the behaviour already held and the guard
checked something else**: it asserted no `%`, no `" of "`, no ratio — real, and
not the named concepts, so *occupancy* or *free hours* could have appeared in
words carrying no quantity and the P0 guard would have stayed green.
`CAL-004` added the concept terms (including `SPEC §16.6`'s own
*"free time: 4 hours"*), each demonstrated by a plant.
**What the guard covers**: the served HTML of both calendars across three views
and two anchors, and every English `MessageKey`. **What it does not**: a
synonym — *"lightly booked"* passes — an unrendered state, a page added later,
or copy a script writes. Third instance of `§10.28`'s family and the first on a
P0.

**FR-CAL-008 — Calendar privacy footnote**
The project calendar MUST display fixed text stating that the view shows
planned issue work and that personal schedules are not aggregated.
*Source*: `SPEC §11.4`. *Status*: **Met** (recorded Specified until 0.40.0; `REQ-001`) — `both_footers_render_byte_identically`. *Priority*: P1.

### 4.14 Settings — `FR-SET`

**FR-SET-001 — Self-scoped settings**
All settings screens MUST operate only on the authenticated user's own
configuration.
*Source*: `GUI §6`, `SPEC Appendix E.1`. *Status*: Implemented.
*Priority*: P0.

**FR-SET-002 — Profile and settings separation**
Identity-facing profile data and behavioural settings SHOULD be
presented as distinct areas.
*Source*: `SPEC §20`. *Status*: Implemented. *Priority*: P3.

**FR-SET-003 — Notification preferences**
The user MUST be able to configure notification delivery per kind and
channel.
*Source*: `SPEC §20.1`. *Status*: Implemented. *Priority*: P2.

### 4.15 JSON API — `FR-API`

**FR-API-001 — Personal data endpoints**
The system MUST expose read-only JSON endpoints for the authenticated
user's burnout signals, capacity, and notifications, under
`/api/users/{user_id}/…`.
*Source*: `SPEC §11.5.1`. *Status*: Implemented. *Priority*: P1.

**FR-API-002 — Self-only authorisation**
These endpoints MUST return data only when the path `user_id` equals the
authenticated user's id.
*Source*: `SPEC §11.5.1`. *Acceptance*: **the refusal** —
`auth_boundary`'s `burnout_endpoint_walls_off_other_users` (`:123`),
`capacity_endpoint_walls_off_other_users` (`:155`) and
`notifications_endpoint_walls_off_other_users` (`:172`), each registering a
second user, requesting the first user's data and asserting **403**; plus
`self_can_read_own_*` returning 200 for the permitted case. *Status*:
Implemented. *Priority*: P0.
*Citation corrected 0.46.0 (`REQ-005`, `§10.35`).* This cited **only**
`self_can_read_own_*` — the **positive** case — for a requirement whose force
is a **prohibition**: *return data only when the path `user_id` equals the
authenticated user's*. **A test that self can read its own data does not test
that another cannot.** All three refusals were present and uncited, so the
defect was the citation and never the coverage — but on a **P0** the
distinction is worth stating: the field now names the half that carries the
MUST.

**FR-API-003 — Cross-user requests return 403**
A request for another user's personal data MUST return 403, including
when the requester is a team administrator, and including when the
target user does not exist.
*Rationale*: `SPEC Appendix E.2` — returning 404 for a non-existent user
would leak account existence to a probing client, so all refusals
present identically.
*Source*: `SPEC §11.5.2`, `SPEC Appendix E.2`. *Acceptance*:
`*_walls_off_other_users`, `team_admin_cannot_read_member_personal_data`.
*Status*: Implemented. *Priority*: P0.

**FR-API-004 — Stable machine-readable codes**
JSON responses MUST carry stable field and code identifiers that clients
can branch on without parsing human-readable labels.
*Source*: implementation decision `DEC-008`. *Status*: Implemented.
*Priority*: P2.

**FR-API-005 — Wire shape decoupled from internal types**
API response types MUST be defined independently of internal domain
types so that internal refactoring does not silently change the
contract.
*Source*: implementation decision. *Status*: Implemented. *Priority*: P2.

**FR-API-006 — WIP-limit and calendar endpoints**
`GET /api/users/{user_id}/wip-limit` and
`GET /api/users/{user_id}/calendar` are specified in `SPEC Appendix E.1`.
*Status*: Specified — not implemented. The absence of a user-scoped
endpoint of this shape was recorded as the reason one authorisation test
remained disabled. **Corrected 0.40.0 (`REQ-001`): no `#[ignore]` exists in
the tests** — 0.37.0's `PRIV-001` withdrew that test and the aside outlived it.
The status itself is accurate: only `burnout`, `capacity` and `notifications`
are routed.
*And the published documentation is accurate too — recorded 2026-11-03,
because an architect's `0.61.0` proposal said it was not.* That proposal's
headline was that these two paths are *"named in `SPEC Appendix E.1`, published
in this repository's own specification"*, so **a consumer reading our own
documentation gets a 404**. Both halves are false, and the documents that say
so are the ones being cited. **`SPEC` is not published and is not a source of
truth** — `docs/specification/README.md:46` says exactly that of `SPEC`,
`KICK`, `BRIEF`, `V3` and `GUI`: provenance, named so a reader can see where a
rule came from, held outside this repository. And what *is* published says the
right thing in two places: `external-design.md` §4.4 is headed **Reserved
routes** and lists both, and §8.2's endpoint table lists the four that exist
and then **`Reserved: /api/users/{user_id}/wip-limit,
/api/users/{user_id}/calendar → FR-API-006`**. A reader of the specification is
told these are reserved; a reader of this entry is told *Specified — not
implemented*; the product routes neither. **The product and every published
document agree, and the disagreement was in the proposal.** Nothing here is
outstanding except the feature itself, which is a **P2** nobody has asked for.
*Priority*: P2.

### 4.16 Direct manipulation — `FR-DM`

**FR-DM-001 — Four direct-manipulation surfaces**
The system SHOULD provide direct manipulation for: status change from a
list, kanban column drag, calendar block drag, and sprint-planning drag.
*Amended 2026-09-24, owner-approved*: this read **five** surfaces and
included *issue list reordering*. That fifth surface is retired — see the
Status note. The other four are unchanged and all four ship, so the
amendment closes this requirement rather than narrowing it to stay open.
*Source*: `SPEC §21.2`, `SPEC §39`. *Acceptance*: `status_control` (13),
`board_keyboard` (7). *Status*: **Met** — all four surfaces ship. Kanban column
drag has shipped since approximately 0.6.0; status change from the issue
list and issue detail shipped at 0.25.0 (no-JS path) and 0.26.0 (in-place),
RFC 004a; sprint-planning drag (D-4) shipped at 0.35.0, RFC 004c; calendar
block drag (D-3) shipped at 0.36.0, RFC 004d. **Issue list reordering (D-5) is
retired by owner decision, 2026-09-24** — four of the five surfaces ship and
the fifth will not be built. The product already answers *what is next* with
priority bands, sprint membership and planned dates, and the sprint is the
better answer: named, shared, time-boxed, and on a page of its own. A manual
order would be a second answer to the same question with no name in the UI
and no visible provenance, and RFC 004's cross-cutting requirement 10 means
that on a phone it would be per-row buttons rather than a drag. `ORD-001`
(0.38.0) removes the `position` column the surface would have used.
**Revisit if** a user asks for manual ordering, or if the sprint-plan
backlog's filters prove insufficient for grooming; reversing costs the same
migration, inverted.
*Priority*: P2.
*Correction*: recorded `Deferred` at 0.19.1 while one of its five surfaces
was in production. That misstatement is what allowed `FR-DM-002` to be
violated unnoticed — a requirement believed dormant is not checked. The
per-surface breakdown above exists so the same reading cannot recur.
*Correction (2026-09-24)*: **it recurred anyway, in this requirement, and
the per-surface breakdown did not prevent it.** Between 0.35.0 and 0.38.0
this entry read `two of five` and described D-3 and D-4 as Deferred with
`no substep RFC written`, while both RFCs were written, accepted and
shipped — and their RFCs sat in `accepted/` for four releases after the
fact. A finer-grained record is still a record: it prevents a wrong
*reading*, not a stale *writing*. What the first correction should have
added, and this one does, is the obligation: **a release that ships a
surface amends this line in the same change.**

**FR-DM-002 — Keyboard parity**
Every direct-manipulation action MUST have a keyboard equivalent
producing the identical effect. A mouse-only action MUST NOT exist.
**The equivalent MUST be offered by the element that carries the pointer
affordance — on it, or one activation away — and MUST perform the same action
rather than require the user to reconstruct its effect.**
*Clause added 2026-10-08 by `DEC-059` (RFC 015), in force from 0.44.0.*
*Rationale*: `SPEC §32` treats the keyboard path as the contract and the
pointer path as an enhancement.
*Source*: `SPEC §21.3.1`, `SPEC §32`. *Acceptance*: `board_keyboard` (7),
`status_control` (13), **`move_produces_the_identical_stored_row_as_the_equivalent_drag`**
(`calendar_surfaces`). *Status*: **Met at 0.45.0** (`CAL-004`, `CAL-005`,
`DEC-059`) — all four surfaces pass the clause, the calendar last.
The board's keyboard path landed at 0.20.0. D-1's surfaces shipped their
no-JavaScript form path **first**, at 0.25.0, and the 0.26.0 enhancement
was layered over it — so the keyboard path was never the thing being added
afterward. In force and unmet for any future surface until that surface
ships its keyboard path first. *Priority*: P0.
*Corrected 0.43.0 — the seventh instance of the architect's status drift, and
the first found by a sweep rather than by the dev team.* This read
**"Implemented for both shipped surfaces"**, written when two surfaces shipped.
`FR-DM-001` was amended at 0.38.0 to four surfaces and reached **Met — all
four surfaces ship**; this entry was not touched, so for five releases a **P0**
claimed completeness over half of what it governs while its own sibling, one
screen above it, said four. **That is precisely the shape `REQ-003` concluded
no mechanical rule catches**: a stale status whose sibling is already clean.
*What is established and what is not.* `sprint_plan.rs` carries post forms and
button controls beside its drag affordances, so a keyboard path plausibly
exists. `calendar.rs` carries **no form, button or select at all**, and its
equivalent appears to be the issue detail's `planned_start_at`
`datetime-local` field — `calendar.rs`'s own doc comment says the drag shares
that field's parse helper and its empty-means-unset convention. **That is
evidence, not verification.** *Identical effect* is this requirement's word,
and a field that sets a start time is not self-evidently equivalent to a drag
that may set start and end together. And **no test covers either surface**:
the suite holds exactly one keyboard test, `board_keyboard`, and the
acceptance line above names only it and `status_control`.
*Measured at 0.44.0, and both 0.43.0 guesses were wrong in opposite
directions.*
**The sprint plan reaches parity by construction**, not by inspection:
`plan.js:453` builds its request body as
`new URLSearchParams(new FormData(form))` — **the drag's body *is* the row
form's body**, so no field one path sends is a field the other omits, and the
move button is a real `<button type="submit">` whose submit the drag's
listener never intercepts. `can_move` gates the drag attachment and the
button through **one** call in one function, so the negative case cannot
disagree either. (The two do not always post the same *URL*: `plan.js:474`
posts the destination column's server-rendered URL rather than
`form.action`, because a confirmed move leaves the row's own form stale until
`syncRowForm` catches it up. Identical effect therefore holds **because
`syncRowForm` exists** — worth stating, because a keyboard user with no
JavaScript always submits a server-rendered action that was never stale.)
**The calendar's equivalent exists, is locked, and is not on the surface.**
Both write paths call `check_optimistic_lock` against the same
`client_updated_at` — `update` at `issues.rs:752` and `apply_schedule_change`
at `:1130` — so the asymmetry suspected at 0.43.0 **does not exist**. What
does exist is the cost: **77 Tab and Enter keystrokes across three pages** to
reach the point of submission, landing on a fourth, *plus* typing two
absolute timestamps and **computing the second by hand**, because the drag
shifts both ends by one delta (`calendar.js:313-319`) and the form edits two
independent values. `calendar.rs` renders no form, button or select at all.
*Why this is `Partial` and not `Met`.* The literal reading is satisfied — the
effect is reachable and no action is mouse-only. **Recording `Met` on that
reading would make this requirement unable to fail**: any field editable on
any screen would satisfy it. The other three surfaces put the keyboard path
where the pointer affordance is, and nobody argued for an off-surface
equivalent until one existed by default.
*The clause, and why it took three drafts (`DEC-059`, RFC 015).* The first
two both measured **distance** — *"without navigating to another screen"*,
then *"from the surface, in one step"*. The first admitted exactly one design,
because **a block's height is its duration** and no 44 × 44 px control fits
in the grid; the second was ambiguous on *step* and anchored to a screen when
the thing a pointer user acts on is an **element**. Both missed the fault that
decides this entry: **the user has to reconstruct the effect.** The drag
shifts both ends of a block by one delta; the issue edit form presents two
independent absolute fields and leaves the user to compute the second. A
clause about distance would pass a purpose-built control three screens deep
and fail a perfect one two activations away. **Distance is the symptom.**
*How the calendar fails it, by inspection and nothing else.* Its reschedule
equivalent is **three activations** from the block, not one — block link,
then the issue's Edit link, then the form — and the form **requires
reconstruction**. Either half alone would be enough.
*Met at 0.45.0, and how the clause is satisfied.* `CAL-004` puts a **move
control on the issue detail page**, one activation from the calendar block,
and `CAL-005` made its target a native **date input**. The user supplies **a
day, never a timestamp**: the handler computes a whole-day delta from the
issue's current start and applies **the identical delta to both ends**
(`change_schedule_move`, `handlers/issues.rs`), so the duration survives and
**there is nothing to reconstruct** — the half of the clause the issue edit
form fails and will keep failing, correctly, because two absolute fields have
no length to preserve from. It calls `apply_schedule_change`, the same
function the drag's JSON endpoint calls, so the stored row is identical **by
construction and not by agreement**: the acceptance test above starts two
issues from the same values, moves one by form and drags the other to the
same day, and compares the stored timestamps.
*Two design points worth keeping, because both were decided against the
obvious answer.* **The control is not on the calendar block**, where RFC
0015's Option A first put it: no 44 × 44 px control fits in the grid
(`§2` of that RFC), and retargeting the block's existing link would have
served the keyboard path by **taking the pointer user's route to the issue
away**. One activation to the issue page is what the clause asks for, and it
costs no one anything. **And the target is not a windowed `<select>`** of the
days the calendar was showing, which is what the RFC sketched: in a day-view
context that window held **exactly one option — the current day — so a Move
was a no-op**, and the day view is the likeliest way a user reaches a
specific block. The window was an artefact of where the user happened to
click rather than a constraint they chose. Replacing it with a date input
dissolved RFC 015 §8's *how many options* question instead of answering it,
removed the control's coupling to the calendar's own windowing, and removed
the overflow risk a date-labelled `<select>` carried.
*Correction*: recorded `Deferred` at 0.19.1. A deferred requirement cannot
be violated — but because `FR-DM-001`'s drag surface had shipped, this one
was in force and unmet: the board's status change had no keyboard path at
all. `DEC-021` now requires the no-JS path to ship *before* the pointer
affordance, so the ordering cannot recur. **0.25.0 and 0.26.0 are the first
release pair to execute that ordering deliberately.**

**FR-DM-003 — Optimistic update with rollback**
Direct manipulation SHOULD apply the change to the interface
immediately and reconcile with the server afterward, reverting the
interface if the server rejects the change.
*Source*: `SPEC §21.3.2`. *Status*: **Implemented on all four surfaces**
(`board.js`, `dm.js`, `plan.js`, `calendar.js`), measured 0.44.0.
**Not executed by any test** (`§10.15`): the endpoints, the response shape
and the fallback path are asserted; the scripts are not run. *Priority*: P2.

**FR-DM-004 — Conflict handling on 409**
On a conflict the interface MUST revert the optimistic change, notify
the user in neutral language, refetch the entity, and re-render the
current state. It MUST NOT retry automatically.
*Source*: `SPEC §21.4.5`. *Status*: **Implemented on the three surfaces
that can conflict; the fourth has no `409` to handle** — measured 0.44.0.
`board.js`, `dm.js` and `calendar.js` each read the conflict status and
apply the revert-and-notify outcome. **The sprint plan does not, and
correctly so**: `plan_add`/`plan_remove` carry **no** `client_updated_at`
(`PlanAddForm`, `handlers/sprints.rs:853`) and call no lock, because
membership is a join-table row whose presence or absence is the whole state
— `issues.updated_at` is not written by either direction. `plan.js:454-466`
says so where it decides what a success looks like: the endpoints return a
**303**, so *"there is no lock value to hand back, unlike `/status`"*, and
anything that is not an opaque redirect reaches `fallback()`.
The `409` path is asserted at the endpoint (`optimistic_lock`,
`status_control`); the client's revert-and-reload is subject to `§10.15`. *Priority*: P1.
*Note*: `STATUS-002`'s review added cross-cutting requirement 2a to RFC 004
— falling back to a native form submit is correct **before** the server has
applied the change and wrong after. A blanket fail-open would have re-sent
an applied change.

**FR-DM-005 — Conflict message vocabulary**
Conflict messages MUST state that another member changed the item first
and that the latest state is now shown. They MUST NOT use failure or
error vocabulary, and MUST NOT use danger colouring.
*Source*: `SPEC §21.4.6`, `SPEC §21.4.8`. *Status*: **Implemented**
(0.26.0). All conflict copy now lives in `peisear-i18n`'s message table
and is subject to `NFR-LANG-001`'s guard. *Gap recorded 0.41.0 (`A11Y-003`), not scheduled*: **undo exists only on the
pointer path.** The board's, sprint plan's and calendar's keyboard routes are
the per-item move buttons, which are **native form POSTs** — measured, pressing
one navigates and shows no toast at all. So on those surfaces a keyboard user
has the action **without** its undo.
**This is not a `FR-DM-002` violation** and an earlier draft of `A11Y-003`
claimed it was: the move buttons produce the identical *effect*, and undo is a
separate affordance. What is missing is undo's **consistency across surfaces**
— which is `RFC 004b` open question 3's own argument for building undo at all:
*the inconsistency is visible to any user who uses both surfaces.*
**The answer, if it is ever taken, is RFC-sized**: the redirect's flash carries
an *Undo* form button — no JavaScript, no timer, first in `main`, working with
scripting off, and **server-rendered, so `§10.15`'s permanent gap would not
cover it**. It needs a route to reverse a status change and a sprint-membership
change, something to carry the prior value, lock semantics on a reversal, and
`JS-003`'s classification for its failure case. `A11Y-003`'s §3 is its first
page.
*Priority*: P1.
*Correction*: the board's three sentences were authored **inside
`static/board.js`** from before this project had a vocabulary guard, and
the guard only ever read Rust — so they were never excluded from the check,
merely never reached by it. Moved byte-exact at 0.26.0 (`BOARD-001`) and
they passed without a reword. `static_js_scan` now covers `static/*.js`,
with `search.js` excluded pending a rendering mechanism, and with one named
blind spot: it does not catch a single word standing alone.

**FR-DM-006 — Undo offer**
A completed direct manipulation SHOULD offer an undo affordance **beside
the element it acted on**, and that offer **MUST NOT expire on a clock**.
It ends when the reader acts on it, when the next outcome replaces it, or
when the reader leaves the page. **Activating it MUST leave focus on a
control the reader can continue from** (`NFR-A11Y-002`'s ladder), never
on `body`.
*Source*: `SPEC §39.2`, **amended at 0.62.0 — see the amendment note
below, which is where this entry stops matching its source.**
*Acceptance*: `undo_toast_attachment_scan` (**9**) — a source scan —
plus `browser-checks/undo-mousedown-trap.mjs` for the click-not-drag
property, and `browser-checks/drag-outcome-gate.mjs`, which since
`FOCUS-001` pins **four** properties on two of the four surfaces: the
stored effect over HTTP, the live region's text, **Tab from the acted-on
element reaching Undo**, and **where focus lands once Undo is pressed**.
*Status*: **Met at 0.62.0** (`VIEW-003`, `FOCUS-001`) — one message with
its Undo, rendered in the live region beside the acted-on element, on
all four surfaces.

*Amended 2026-11-12 (`VIEW-003`, `FOCUS-001`, `060`): the window is
gone, and that is a change to this requirement's own letter.* `SPEC
§39.2` asks for *"a brief undo affordance (approximately five
seconds)"*, and this entry carried that duration from 0.44.0. **A timed
affordance is WCAG 2.2.1 Timing Adjustable with no exception that
applies**, and 0.61.0 met the criterion by making the clock pause for a
reader engaging with it (`FLOW-001` and its round 2 — two sources, one
latch, eleven states). `VIEW-003` removed the clock instead. **The
property every one of those mechanisms existed to protect — that the
offer is still there when the reader reaches it — is now true by
construction rather than maintained**, and the pause/resume pair, its
truth table and its eight tests went with the timer rather than being
ported. The duration is not reinstated by a future round without
amending this clause first.

*And the amendment opened a P1 for a day, named here rather than
smoothed over.* Deleting the toast also deleted `A11Y-004`'s focus
ladder, because `VIEW-003`'s own handoff instructed it — reasoning about
the toast *taking* focus and not about the Undo control *receiving* it.
Activating Undo left `document.activeElement` on `body`, measured
2026-11-12 on the issue-detail surface. `FOCUS-001` restored the ladder
in all four scripts, `§10.57` records the class, and the fourth gate
property above exists so that this cannot recur silently. **It never
reached a release.**
*Superseded 2026-11-12, and kept because the reasoning is why the
mechanism changed.* At 0.61.0 this entry gained a pause/resume clause:
five seconds that did not stop for a reader reaching toward them is
**WCAG 2.2.1 Timing Adjustable (Level A)** with no exception that
applies, and the reader the owner named when authorizing this sequence —
someone whose pointer and eyes move slowly — is the one it cost. The
affordance was also drawn in the corner furthest from the control that
caused it, about 700 px away on a 1280 px screen, so the five seconds
were spent finding it. **That round deliberately did not change the
duration or the toast's position**, recording where an outcome and its
undo belong as a view question. `VIEW-003` then answered it by removing
both, which is why the clause above no longer mentions a window at
all: *the defect the pause existed to manage stopped existing.*
*And the first attempt shipped a half of it.* Round 1 gave the two
sources — pointer and focus — **one piece of state**, so releasing
either resumed the countdown while the other still held: measured on
the real plan surface, Tab to Undo and then move the pointer across the
toast and away, and the timer restarted **under the reader's own
keyboard focus**. Round 2 made each handler ask the DOM for the other
source's live truth (`!toast.contains(document.activeElement)` on
`mouseleave`; `!toast.matches(":hover")` on `focusout`) and clear any
running timer before starting a new one. Verified across the whole
eleven-state truth table, both release orders included.
*Corrected twice, and the second correction reverses the first.*
Until 0.43.0 this read **"Implemented for both shipped surfaces"** and then
named **three** places in the same sentence, contradicting itself in nine
words, while `FR-DM-001` had said **four** since 0.38.0. 0.43.0's sweep
caught the contradiction and recorded `Partial — three of four`.
**That was wrong too.** Measured at 0.44.0, every surface carries a real
`<button type="button">` with the undo label and a `setTimeout(…, 5000)`
window — `dm.js:209`, `calendar.js:244`, `plan.js:309`, `board.js:187` — all
four reachable by Tab as the acted-on element's own next sibling, none
`disabled` or `tabindex="-1"`. *(Those four line numbers were current
at 0.44.0 and are not maintained; since 0.61.0 the window is created by
each script's own `startAutoRemoveTimer`, and the pause pair sits beside
it. Read the function, not the line.)* The `mousedown` guard that `A11Y-005` made
necessary is present on exactly the three draggable surfaces and absent on
the one with no drag source to guard against.
*What pins this status, and what it does not pin* (`DM-TEST-001`,
`DM-TEST-002`, 0.44.0). Two instruments, and the split between them matters:
**`undo_toast_attachment_scan`** (9 tests) reads `static/*.js` and asserts
that `showUndoInline` still appends the undo button and the message text into
the live region, and attaches that region onto the element the function was
**given** — bound to the function's own first parameter, so a rename cannot
slip past it. **It is a source scan and nothing more**: it pins what the four
scripts are *written* to do, not what a browser does. If that chain were
correct and something else detached the region afterwards, all four would
still pass. *Rewritten at `VIEW-003` (round 3 of `060`, 0.62.0): the test count moved
from 12 to 4 when the toast this scan pinned was replaced with a relocatable
live region carrying Undo beside the acted-on element, and the five-second
auto-remove timer was deleted outright — the eight tests this scan used to
carry for the timer's pause/resume behaviour are gone with it, not ported.
**Then 4 to 9 at `FOCUS-001`**, which added the per-file conditional
restore-on-activation this entry's own clause now requires.
That round's own note said the rest of this entry still described the toast
as current and was stale pending the architect's pass; **that pass ran
2026-11-12 and this entry is rewritten above**, so the warning is
discharged rather than carried.*
*Count corrected at `FOCUS-001` (0.62.0): 4 → 9 — five tests added as a
backstop for the focus-restoration ladder `VIEW-003` deleted and `FOCUS-001`
restored (a source scan can see the restore call exists; it cannot see
where focus lands once a browser runs it, which is `drag-outcome-gate.mjs`'s
own fourth property instead).*
**`browser-checks/undo-mousedown-trap.mjs`** pins the one runtime property a
scan cannot see — that a real `mousedown` plus a small movement on the undo
button is read as a click and not a drag-start, which is `A11Y-005`'s defect
— across the three draggable surfaces.
*Updated 0.47.0 (`GATE-006`): the Tab order is now measured on two surfaces of
four.* Until then **no instrument walked the Tab order in a browser**, so
*"Undo is the next Tab stop"* was an inference from DOM attachment — recorded
here as `§10.15`'s class rather than left behind a `Met`, and **scheduled off
the strength of that record**: `GATE-005` ranked it second of four candidates
precisely because it closed a gap this document had already written down and
nothing had acted on.
**`drag-outcome-gate.mjs` now dispatches a real `Input.dispatchKeyEvent` Tab
from the acted-on control and reads `document.activeElement`**, on
`calendar.rs` and `sprint_plan.rs`. **The board and the issue list/detail
remain inference**, and that is the honest remainder.
*One structural fact the measurement exposed, which no scan could have.* The
anchor differs by surface: a calendar block has **one** focusable descendant,
so Tab from it reaches Undo — but a plan row has **two**, the title link and
its own keyboard move button, so Undo follows the **button**.
`toastOrigin`'s `row.querySelector("button, a")` returns the **link**, because
a comma-separated selector matches in **document order** rather than in the
order its parts are written. That is correct for `toastOrigin`'s actual job —
returning focus to *something* in the row when the toast closes — and **is
not a claim about Tab order from that element**, which is exactly the kind of
distinction a DOM-order scan cannot make.
*The scan was renamed before this entry cited it.* It shipped as
`undo_dom_order.rs` with tests named *"…undo lands right after…"* — a runtime
claim over three substring checks, while the file's own doc comment stated the
limit correctly. The names were the thing a failure report shows alone, and
`§10.28` is the precedent for treating a documentation-versus-mechanism
mismatch as worth fixing rather than explaining.
*Why the first correction was wrong, which is the part worth keeping.* The
architect corrected this entry **because it was stale**, counted the three
places the entry's own text named, saw that four surfaces ship, and wrote
`Partial — three of four`. **`calendar.js` was never opened.** The sweep's
first run reproduced the exact failure the sweep exists to catch: the status
of an entry already being edited was updated **from the entry's text rather
than from the code**. Recorded as `§10.34`'s eighth instance.
Undo's own failure modes are split: a `409` inside the window says another
member changed the issue; any other failure says the change could not be
completed. Conflating them told users someone else had changed the issue
when nobody had (`STATUS-002` round 1). Subject to `§10.15`.
*Priority*: P2.

**FR-DM-007 — No celebratory feedback**
Completion feedback MUST remain factual. Celebration, congratulation,
or achievement framing MUST NOT be used.
*Source*: `SPEC §23.5`, `SPEC §25.2`. *Status*: **Implemented** (0.26.0) —
the shipped completion copy is `Moved to Done.` and its siblings, held to
§1.7 by the message table's guard rather than by review. *Priority*: P1.

### 4.17 Issue conversation — `FR-COM`

New at 0.79.0 (series `079`, `RFC 034`), replacing the *Comments* row
`§11`'s *Deferred and future requirements* carried since the baseline
(`§11`'s own note below records the move).

**FR-COM-001 — Issue conversation**
A user who may **modify** an issue MUST be able to add a plain-text
comment to it, bounded at the 10,000 characters the description field
already carries, and every user who may **read** the issue MUST be
able to read its comments in chronological order. **The comment routes
MUST apply the same access check as the issue's own mutation and read
routes, and MUST NOT define a second rule.** Comments MUST NOT be
editable, and adding one MUST NOT advance the issue's `updated_at`.
*Rationale*: `§2.1` of `RFC 034` — the product records what changed and
who, and had nowhere to record why.
*Source*: `KICK §3.3` (optional), this section's own prior *Comments*
row, `RFC 034`.
*Acceptance*: `issue_comments` suite —
`a_user_who_cannot_reach_the_issue_gets_the_same_404_for_its_comments`
(the concealment `FR-TEAM-004` already requires, applied to the comment
routes) and `a_comment_renders_on_the_issue_page_oldest_first`;
`posting_a_comment_leaves_the_issues_updated_at_unchanged`, asserting the
stored token byte-for-byte across the post;
`a_body_over_the_limit_is_refused_and_the_input_is_preserved`, the limit
**and** `§7.4`'s form contract in one assertion.
*Clause (c) above was first written in `RFC 034` as "body length bounded
at 10,000 characters", which is the requirement restated rather than an
acceptance test — caught before it was filed, by reading the rule it had
to satisfy rather than remembering it.*
*Status*: Implemented. *Priority*: P2.

**FR-COM-002 — A comment is removed by its author, with current write access, and confirmed first**
A comment MUST be deletable by its author, and only while that author
still has write access to the project, and by no other user including a
team administrator; the deletion MUST be confirmed on a server-rendered
screen before it happens.
*Rationale*: `§2.2` of `RFC 034` — `FR-TEAM-005`'s *"management role, not
an oversight role"* applied to the one content type that is attributable
speech; `§17.4` — the action is not reversible through the interface.
*Source*: `RFC 010`, `§17.4`, `FR-TEAM-005`, `RFC 034` `§4.2`.
*Acceptance*: `issue_comments` suite —
`a_team_admin_who_is_not_the_author_is_refused_the_same_way` and
`a_non_author_gets_404_on_both_methods_and_the_comment_survives` (**404**,
and the row still there, for a non-author including a team administrator
— the author scope lives in SQL per `§5.3`'s own convention, so a
non-author's request finds no row; a `403` would confirm the comment
exists to someone not entitled to know it);
`a_demoted_author_sees_no_control_and_the_route_still_refuses` (**403**,
from the write-access check, for an author who has lost write access — a
different actor, reached by a different check, before authorship is even
read); `an_author_removes_their_own_comment` and
`the_interstitial_get_writes_nothing`, asserting the `GET` interstitial
names the comment and only the `POST` performs the removal.
*This entry's text was corrected in `RFC 034` `§7.1` before it was ever
filed here* (2026-12-12, at `COM-003`'s own round-2 review): the proposal
read "by its author and by no other user", one condition short of what
`COM-003`'s round 2 made observable — authorship **and** current write
access, not authorship alone; it named `403` as the non-author refusal,
where the shipped behaviour is `404`; and it cited two test names the
shipped suite does not use. Two of the three were this document's own
errors, not the implementation's — nothing shipped wrong. The text above
is the corrected one, not the proposal; caught before filing, the same
as `FR-COM-001`'s clause (c) above.
*Status*: Implemented. *Priority*: P2.

**FR-COM-003 — A comment may carry a question state**
A comment MAY be marked as a question when it is created, and when
marked MUST carry one of three states — *asked*, *answered*, or
*withdrawn* — starting at *asked*. The state is a property of the
comment itself, not a second entity, and has no attributes of its own.
An open question on a `done` issue and an answered question on an
`open` issue are both legal: the state says nothing about the issue's
own status. No indicator MAY read this state: it is a signal a person
reads, not a measurement.
*Rationale*: `RFC 050` `D1` — the state is 1:1 with the comment and
needs no join, so a second table would be a container invented for a
property. `D5` — a question is one sentence inside the discussion, not
the container, so its own state and the issue's are independent; the
same argument `§2.5` already made for the issue's own lifecycle, one
level down. `D6` — not an indicator input, and this is a refusal rather
than an omission: `RFC 034 §2.1`, `requirements.md §1.5` (performance
review, appraisal and ranking out of scope) and design pillar 3
(`requirements.md §1.6`) are all already normative; this entry adds
nothing to them, it confirms the question state does not touch them.
*Source*: `RFC 050 §4`, `D1`, `D5`, `D6`, `D7`.
*Acceptance*: `issue_comments` suite —
`posting_a_comment_with_is_question_asks_it` and
`posting_a_comment_without_is_question_does_not_ask_it` (the state is
opt-in, never inferred from the body);
`asked_on_done_and_answered_on_open_are_both_legal` (`D5`'s cross
product, both limbs); `no_indicator_value_changes_across_any_question_transition`
(`D6`, over the real computed health report, not a grep for absence of
a call).
*This identifier was reserved, not assigned, at 0.79.0.* A different
requirement was proposed under this number there — *unread
conversation is notified once, not per comment* — and was withdrawn
2026-12-10 with the notification trigger it would have governed
(`RFC 034 §7.1`). `§0.5`'s identifiers are spent at acceptance, not at
proposal, so the number stayed free rather than entering this register
as a `Withdrawn` row: nothing was ever accepted to retain history for.
**A reader meeting `FR-COM-003` here must not take it for that
withdrawn one** — this is a different requirement, filed under the
same free number.
*Status*: Implemented. *Priority*: P2.

**FR-COM-004 — Closing a question is explicit, and names how**
Closing a question MUST be an explicit action, never inferred from a
later comment: adding a plain comment MUST NOT change the state of any
existing question, and MUST NOT advance the issue's `updated_at`, the
same guarantee `FR-COM-001` already gives for adding a plain comment,
extended here to the `answer`/`withdraw` transitions themselves.
Closing MUST name how it closed — *answered* or *withdrawn* — with no
free text, and the UI MUST use those two words, never *closed*: that
word belongs to the issue's own lifecycle. The two closing routes MUST
apply the same access check as the issue's own mutation route and MUST
define no rule of their own: the asker may close their own question,
and whoever may modify the issue may close any question on it.
*Rationale*: `RFC 050` `D2` — who may close follows `§2.2`'s delegation
and defines nothing new: *"whoever may modify an issue may comment on
it, and whoever may read the issue may read its comments"*, applied
without exception. `D3` — closing is explicit and never inferred,
because an inferred answer is the product interpreting, and design
pillar 3 (`requirements.md §1.6`) is normative. `D4` — closing names
how, in two values, because a question that stops mattering is
withdrawn, not answered, and the difference is the whole reason the
state is worth having. The wording itself carries `D5`'s argument, so
it is part of this decision, not presentation polish.
*Source*: `RFC 050 §4`, `D2`, `D3`, `D4`, `D5`.
*Acceptance*: `issue_comments` suite —
`the_answer_route_moves_an_asked_question_to_answered` and
`the_withdraw_route_moves_an_asked_question_to_withdrawn`;
`answering_a_plain_comment_is_refused` (no question to close);
`a_later_plain_comment_does_not_close_an_earlier_question` and its
`QST-004` strengthening across all three states,
`a_later_plain_comment_leaves_every_question_state_unchanged`;
`question_transitions_leave_the_issues_updated_at_byte_for_byte_unchanged`,
proved non-vacuous by planting the violation and observing it fail
before reverting (`RFC 050 §5`);
`no_question_surface_ever_says_closed_across_all_three_states` and
`the_three_states_render_their_own_distinct_label` (the wording
clause, `D5`).
*Status*: Implemented. *Priority*: P2.

---

## 5. Non-functional requirements

### 5.1 Privacy and authorisation — `NFR-PRIV`

This is the product's defining constraint set. A violation here is not a
bug of degree; it changes what the product is.

**NFR-PRIV-001 — Personal data inventory**
The following MUST be treated as personal data visible only to its
subject: capacity settings; WIP limit; burnout streaks; estimation
drift; cognitive switching; the entire `/today` dashboard; the personal
calendar; notification history; notification preferences.
*Source*: `SPEC §11.1`. *Status*: Implemented. *Priority*: P0.

**NFR-PRIV-002 — Aggregate data inventory**
The following MAY be shared within a project or team: project health
indicators and trends; workload distribution; project-calendar issue
listings; sprint committed / completed / carried-over counts; sprint
charts.

"Workload distribution" means each member's volume of in-flight work. It
MUST NOT include another member's capacity value, WIP limit, or any state
derived from either — including badge colour, glyph, tooltip, or
annotation. Where this inventory and `NFR-PRIV-001` appear to overlap,
**`NFR-PRIV-001` governs**: an explicit P0 inventory beats a general P1
permission.
*Source*: `SPEC §11.2`; scope clarified by `DEC-019`. *Decision
(`DEC-019`)*: "workload distribution" is in-flight volume only, not
anything capacity-derived — `SPEC §11.2` named the inventory but left
the boundary implicit, and `NFR-PRIV-001`'s own P0 inventory (capacity
settings, WIP limit, burnout streaks) is exactly the material a reader
could otherwise have read "workload distribution" as including.
*Acceptance*: `workload_privacy` test crate — four negative checks on the response body
(capacity denominator, *over capacity*, *strained*, `badge-error`) **plus,
from 0.46.0, a positive assertion on the workload strip's `title=`**: it
renders the permitted name-and-in-flight-count shape and nothing else.
*Added by `COV-001` (`§10.35`), and the reason it is positive rather than a
fifth negative.* The prohibition names four vectors; three are covered by
those negatives, one (**glyph**) has **no implementation to test**, and the
**tooltip** was compliant and unasserted. Both the audit and its review first
recorded the cause as *"the helper scans body text and an attribute is not
body text"* — **false**: the helper takes `resp.text()`, the raw HTML, and
sees attribute values. The actual gap was its **finite vocabulary**, so
capacity-derived text in new wording would pass. **Demonstrated, not argued**:
a literal `"(5/5 pt)"` planted in the tooltip failed *both* checks; a
vocabulary-evading `"nearing their limit"` failed **only** the new one. *Status*: Implemented (0.20.0).
*Priority*: P1.
*Correction*: the unclarified wording was resolved in the code's favour
without a decision — the project detail screen and both issue forms
rendered `{in_flight}/{capacity} pt`, an over-capacity annotation, and a
capacity-derived danger badge to anyone with project access. See §10.7.
*Caveat discharged 0.22.0*: this requirement described something that had
never fully existed — `project_workload` could return only the project
owner (§10.11). RFC 009 corrected the query, so "workload distribution"
now means what the requirement says and what the shipped `FR-TEAM-005`
footnote already promised team members.

**NFR-PRIV-003 — Administrative authority excludes personal data**
No route, UI or API, MUST exist by which an administrator can read
another member's personal data.
*Source*: `SPEC §11.3`, `SPEC §11.5.2`, Definition of Done `§41.1`.
*Acceptance*: `team_admin_cannot_read_member_personal_data`.
*Status*: Implemented. *Priority*: P0.

**NFR-PRIV-004 — API is the security boundary; UI is not**
Authorisation MUST be enforced at the API layer. Hiding an element in
the interface is a usability optimisation and MUST NOT be relied upon as
a protection.
*Rationale*: `SPEC §11.5` — browser developer tools, `curl`, and direct
HTTP requests bypass the interface entirely.
*Source*: `SPEC §11.5.4`. *Status*: Implemented. *Priority*: P0.

**NFR-PRIV-005 — Defence in depth at the storage layer**
Storage functions handling personal data SHOULD additionally accept the
requesting user's identity and verify it, so that a handler-layer
oversight does not become a disclosure.
*Source*: `SPEC §11.5.4`. *Status*: **Met at 0.43.0** (`PRIV-002`, `PRIV-003`)
— 36 of 40, and the remaining four cannot take an identity.
*Correction (0.41.0, `REQ-002`)*: this read *Not implemented — verification
exists at the handler layer only*, which **`§10.3` had already contradicted at
`QA-021` (2026-08-26)** by counting the functions that do scope on the
subject's identity. The register was corrected and this entry was not, so the
document disagreed with itself for eight releases. **Re-counted 0.41.0**: of 40
storage functions handling personal data, **36 take an identity and scope on
it** — `notifications` 14/14, `user_capacities` 13/13, `view_states` 3/3,
`personal_metrics` 2/2, `user_burnout` 1/1, `user_metrics_snapshots` 2/3,
`users` 1/4 (the three that do not are the authentication path, where no caller
identity exists yet, and one job-side aggregate over all users).
*Which reading this status records*: **accept an identity and scope on it.**
The stronger reading — *verify the identity is the requester's* — is **0 of 40
and cannot be otherwise**, because the parameter is a `&str` and storage cannot
tell a session's id from any other; `§10.3`'s newtype direction is what would
change that. The old status was written against the stronger reading while the
code satisfied the weaker, and said neither.
*Priority*: P2.
*Partly met 0.43.0 (`DEC-058`, RFC 014, `PRIV-002`)*: identity is now a type
only a cryptographically-verified token can construct, so personal-data
storage refuses anything else **at compile time** — **for 25 of the 36
functions.** The stronger reading above is satisfied for those and remains
unsatisfiable for the other eleven, which stay on `&str` because **the
snapshot job is a subject with no requester**: it iterates users on a
schedule, so there is no request to seal an identity from. Three of the six
personal-data modules — `personal_metrics`, `user_burnout`,
`user_metrics_snapshots` — are entirely in that eleven.
*`PRIV-003` closes it* with a second sealed type for the subject, which
`DEC-058` decision 2 provided for (*"one, until a second is needed"*) and
whose premise — that requester and subject are the same value everywhere —
the implementation falsified. **The boundary this protects already holds** — two independent
barriers, measured at `QA-021` and recounted here — so what changes is that it
cannot be broken by inattention, not that a hole closes.
*Met at 0.43.0, and what the status now means.* `PRIV-003` landed the subject
type, and **`user_id: &str` returns zero results across all six personal-data
modules** — re-measured against the tree at `219cbca` rather than carried over
from the review that first reported it. So all 36 functions that take an
identity take a **sealed** one, and the stronger reading above — *verify the
identity is the requester's* — holds for all 36 rather than for 25.
**The four that remain are not a shortfall and will not close**: three are the
authentication path, where no caller identity exists yet because establishing
one is what the call does, and one is a job-side aggregate over all users.
A requirement that cannot reach 40 of 40 is Met at 36 of 36. Recording
`Partial` of it would be the mirror of the false `Implemented` this entry was
corrected for — a status that misdirects attention, in the direction that
wastes it rather than the direction that hides a hole.
*What this does not claim.* Five modules outside the six — `users`, `issues`,
`search`, `projects`, `teams` — still take `user_id: &str` in **ten** places.
They sit outside this requirement because `NFR-PRIV-001`'s inventory puts them
outside *personal data*, **not because they were measured and found safe.**
Whether that boundary is still right is a separate question, and this entry
does not answer it.

**NFR-PRIV-006 — Refusals do not disclose existence**
Authorisation refusals MUST NOT reveal whether the requested resource
exists.
*Source*: `SPEC Appendix E.2`. *Status*: Implemented. *Priority*: P0.

**NFR-PRIV-007 — Aggregates must not be reversible to individuals**
*Amendment (0.39.0, `SPRINT-005`) — the floor is evaluated per sprint, on the
basis captured at completion.* Two changes, both narrowing what is shown.
**(a)** A completed sprint's trajectory is gated on the contributors it had
**when it completed**, captured with its record (`DEC-054`), not on current
membership and status. Before this, work done after completion could raise the
count and **begin disclosing a per-person trajectory that had been correctly
hidden** — the disclosure this requirement exists to prevent, arriving with
nobody deciding it; and work leaving could hide a trajectory that was
legitimately shown. **(b)** An aggregate over several sprints passes only if
**at least one of them clears the floor on its own**, rather than on the union
of their contributors. The union reading showed a median across sprints that
were each one person's output, which is reversible per sprint; measured on a
realistic fixture, one team's three-sprint median line is now suppressed and
nothing else changed. Contributor **identities are deliberately not stored** —
the captured basis is a count and an unassigned flag, and the two-contributor
floor stays in code where policy can change.
Aggregate displays MUST NOT permit reconstruction of individual personal
data. Where a team is small enough that an aggregate resolves to one
person, the aggregate SHOULD be suppressed.
*Rationale*: `SPEC §11.5.3` — a workload chip covering exactly one
member is that member's personal data wearing an aggregate's clothing.
*Source*: `SPEC §11.5.3`. *Acceptance*: `aggregate_privacy` (13 tests,
corrected `SPEC-003`: this read 12).
*Status*: **Implemented (`QA-016`, `QA-017`, post-0.27.0)** — the first
instance of this requirement ever to ship. *Priority*: P2.
*Scope correction (0.20.0)*: a suppression was added to the workload chips
during DEV-003 on the strength of this requirement, then withdrawn. It was
a misapplication: this requirement concerns *aggregates* that inadvertently
resolve to an individual. **A chip labelled with a person's name is not an
aggregate** — it is individual workload, governed by `NFR-PRIV-002`.
Suppressing it at one member would not have protected privacy; because
`project_workload` returns at most one row (§10.11), it would have
silently disabled the surface on every project in existence.
The requirement itself stood unimplemented until after 0.27.0. **Its
prediction was correct**: "when one is built — sprint charts and health trends
are the likely candidates — this is the requirement it must satisfy." Both
candidates existed by 0.27.0 and neither had been looked at.

*Implemented after 0.27.0* (`QA-016` audit, `QA-017` implementation).

**What ships**: below two distinct contributors, the sprint burndown does not
render and the velocity chart's median reference line does not render. **The
sprint-end totals stay** — the aggregate survives; only the trajectory and the
computed statistic go.

**The predicate is distinct contributors, not team size**, and the distinction
is the substance. In a one-person team the only viewer of the burndown is its
subject; hiding it protects nobody. The case that engages this requirement is a
five-person team where one person completed all of a sprint's work and their
day-by-day pattern is shown to the other four — including anyone holding
`viewer`, which the audit confirmed sees both charts. Every prior discussion,
including this entry's own scope correction, reached for team size because it
was the number available.

**Unknown counts as fewer than two.** An unassigned completed issue makes the
true count unknowable, so the trajectory is suppressed. Whether that fires on
the common case **could not be checked** — no production data exists — and the
absence of the check was reported rather than a finding invented from it.
Revisit when there is real usage.

**Corrected from the audit's own first framing**: it is not true that nothing
else exposes completion timing. The issue list renders each issue's
`updated_at`, so a crude completed-by-day series is assemblable by hand. What
the burndown adds is **reliability** — `updated_at` moves on any edit and has
no guaranteed relation to the done-transition. The velocity chart's median is
the stronger case: no proxy exists for it at all, and unlike the burndown it
has no degenerate instance.

**Nothing explains the absence, by design.** Copy naming the reason would
disclose what the suppression withholds; a test asserts no such copy appears.
The principle, which took two review rounds to state properly:
**conditionally rendered copy is not the trap — condition-revealing copy is.**

**NFR-PRIV-008 — Automated authorisation regression tests**
Every endpoint in the personal-data inventory MUST have automated tests
asserting 403 for another user, 403 for an administrator, and 401 for an
unauthenticated caller.
*Source*: `SPEC §11.5.5`, `SPEC Appendix E.5`. *Status*: **Met** (`PRIV-001`,
0.37.0) — every endpoint whose cross-user request is *constructible* now
carries the assertions this requirement asks for.
*Priority*: P1.

*The count was five, not the seven I first reported.* My audit said the
administrator case existed only against `burnout`; it has covered all three
`/api/users/{id}/…` endpoints since 2026-05-07, and I missed it because my
search window stopped four lines short of the assertions. The implementer
checked rather than inherited, and declined to add a duplicate that would have
made the count match the claim while changing no coverage.

**The five that were genuinely missing**: the unauthenticated case for
`capacity` and `notifications`, and the cross-user attempt on all three
`/settings/capacity/{id}` mutations. **Every one covered behaviour already
measured correct** — regression tests for properties that held, not fixes.

**They are load-bearing, and the plant that showed it also measured `§10.3`'s
claim for the first time.** With `user_capacities::find`'s ownership scoping
removed the three tests still pass; with every `user_id` predicate in that file
removed they all fail, `303` where `404` belongs. So the handler's check and
the storage layer's own scoping refuse independently — `§10.3` asserted *"two
independent barriers"* from reading the code, and this is that claim
demonstrated.

**The earlier wording pointed at an unfinished audit and that was misleading.**
RFC 005 §1's audit completed at 0.27.0 and found no reachable boundary; what it
did not leave behind was a test for every endpoint it checked. **Every
behaviour the missing assertions would cover was measured in 2026-09-23 and is
correct** — they are regression tests for properties that hold.

**The shortfall, and the classification that makes it finite.** A cross-user
test is writable only where a cross-user request is *constructible*:

| class | how data is named | cross-user constructible | missing |
|---|---|---|---|
| identity in the path (`/api/users/{id}/…`) | another user's id | yes | the administrator and unauthenticated cases for `capacity` and `notifications`; both exist once, against `burnout` |
| a **resource** id in the path | another user's row | yes | the cross-user attempt on all three `/settings/capacity/{id}` mutations; `/inbox/{id}/read` has one |
| nothing in the path | impossible to express | **no** | nothing — the unauthenticated case is the only assertion this requirement can ask of them |

**The middle class was missed because `auth_boundary.rs`'s own module doc
describes it as the third**, saying cross-user POST *"isn't expressible"*
against the settings mutations. It is: they take a row id, and naming another
user's row is the attempt. True of `/settings/wip-limit`, false of the capacity
routes. `PRIV-001` corrects it.

### 5.2 Concurrency and data integrity — `NFR-CONC`

**NFR-CONC-001 — Optimistic locking on owned entities**
Every mutation of an entity owned by a single record MUST carry the
client's observed `updated_at` and MUST be rejected with 409 if it does
not match the stored value.
*Source*: `SPEC §21.4.2`. *Acceptance*: `optimistic_lock` test crate (**23**
tests), `optimistic_lock_atomicity` (**14**), `board_keyboard`,
`confirmation`. *Count corrected 0.45.0*: this read **16**, the figure at
0.20.0, and drifted as `DM-TEST-001` and `CAL-004` each added a path-agreement
test. All four counts re-measured by running the crates; the other three were
right. *Corrected again (`SPEC-003`): this read 21, drifted by one more
test since 0.45.0.* *Corrected again (`DIA-005`): this read 22, drifted by
one more test when `issue_update_guarded_writes_all_eight_fields_to_their_
own_new_values` was added as `issues.rs::update_guarded`'s discriminating
placeholder-order test.* *Status*: Implemented (0.20.0); **extended to all
four destructive deletes at 0.27.0**; **made atomic at 0.39.0** (`RACE-002`).
*Priority*: P0.
*Extension (0.39.0, `RACE-002`) — the comparison happens inside the write.*
Until 0.39.0 the handler read `updated_at`, compared it, and then wrote, with
nothing atomic across the three, so two requests carrying the same valid stamp
both passed. **Measured, the outcome differed by route**: a project edit
answered all eight racing saves `303` and stored one — seven people told they
had saved — while issue edits answered `500`, their deferred transaction dying
on the write's upgrade rather than returning the conflict it owed. All thirteen
locking paths now compare atomically: six as a `WHERE` predicate on the single
statement, seven — those with a state check, an overlap check or an event diff
to keep consistent — by holding the write lock from the stamp's read to the
commit.
*Still thirteen at 0.45.0, and checked rather than assumed.* `CAL-004` added a
locking **route** (`change_schedule_move`), which calls
`apply_schedule_change` — **already one of the thirteen**, as the calendar
drag's own entry point. A path here is a locking *write site*, which is what
the six-and-seven split above describes; a new caller of an existing site adds
a route, not a path. Recorded because the next reader counting routes will get
fourteen.
*Limit of the stamp, stated because this requirement states a guarantee.*
`updated_at` has **one-second resolution**, and `0017`'s trigger sets it to
`CURRENT_TIMESTAMP`, which within the same second equals the value it replaces.
**So a row whose previous write landed in the current second does not move its
stamp, and a second save holding that stamp is indistinguishable from a fresh
one and is accepted.** Reproduced directly. This is a property of the version
value, not of how it is compared; it predates 0.39.0 and is unchanged by it.
The lock refuses a **stale page** — the case it exists for, minutes or hours
old — every time. It does not refuse **two saves inside one request window** on
a row someone else has just written. Closing it needs a finer version stamp: a
millisecond column or a counter, a schema and stored-format change declined for
now on the reasoning `ORD-002` §3 used for `created_at`.
*Narrowed (0.50.0, `STORE-001`).* The schema change declined above is the
change `0021` makes: the seven triggers this requirement depends on
(`0014`'s four, `0017`'s three) now stamp `updated_at` at **millisecond**
resolution rather than whole-second. Reproduced through the real handlers
both before and after: the demonstration test failed on the unfixed tree
and passes on this one. **Say the residual plainly, because this
requirement states a guarantee**: the window shrank from one second to
one millisecond — it did not close. Two writes to the same row inside the
same millisecond still share a token, which is the same defect at a
thousandfold-smaller scale, not a different one. See `NFR-CONC-002`'s own
precision paragraph for what the token's resolution now guarantees.
*Extension (0.27.0, `QA-006`)*: two of the four destructive deletes —
project and issue — took no lock at all, while sprint and capacity delete
did. `RFC 010`'s confirmation interstitial had widened the window this
protects: a delete used to be one `POST` from a page in front of the user,
and became `GET` → read → `POST`, with nothing binding the second to the
state the first displayed. All four now lock. The audit that found it also
found **five** routes carrying a lock and no test naming that route, and one
route (`/settings/capacity/{id}/close`) absent from the audit table and the
suite alike.
*Correction*: recorded `Implemented` at 0.19.1 and was not — the kanban
status endpoint accepted and applied lock-free mutations, and the shipped
client never sent a lock value, so every board drag bypassed the contract
for four releases. See §10.6.

**NFR-CONC-002 — Reuse of `updated_at`; no version column**
Conflict detection MUST use the existing `updated_at` column rather than
introducing a separate version column.
*Rationale*: `SPEC §21.4.3` — the column exists on every major entity
and is already trigger-maintained, so no migration or dual-write path is
needed.
*Source*: `SPEC §21.4.3`. *Status*: Implemented. *Priority*: P1.
*Precision (0.50.0, `STORE-001`/`SEC-001`/`REG-001`)*: reusing a column
means the lock token inherits that column's own resolution, and since
`0021` **that resolution is one millisecond, not one second.** So two
writes to one row inside the same millisecond still share a token, and
the second is admitted — accepted as this requirement's own residual
rather than closed (`NFR-CONC-001`'s own amendment states it from the
guarantee's side). Not hypothetical: this is a real, if rare (roughly
one-in-a-thousand by the format's own arithmetic) coincidence a trigger's
fraction can land on exactly `.000`, which several tests in this codebase
were found comparing against as though it could not happen (`§10.36`).
The only way to close the residual rather than shrink it again is a
counter rather than a clock, which remains outside this requirement's
own text.
*Precision, PostgreSQL (0.55.0, `PG-002`/`PG-003`, same release)*: the
ported schema types every `updated_at`-shaped column `TIMESTAMPTZ`,
and `CURRENT_TIMESTAMP` measured against a real server carries
**microsecond** precision — finer than the millisecond SQLite's own
`0021` needed, confirmed by sampling twenty consecutive reads rather
than cited from documentation
(`pool::tests::postgres_current_timestamp_resolution_is_finer_than_a_millisecond`,
proved in CI against a real `postgres:17` service). `PG-002` measured
this column-type ceiling before a trigger existed to spend it; `PG-003`,
landing in this same release, is where one does — `bump_updated_at`
(`NFR-CONC-003`'s own amendment, below), using `clock_timestamp()`
rather than `CURRENT_TIMESTAMP` for exactly this requirement's reason.
The residual above (same-instant coincidence) is real on PostgreSQL
too, narrower by three further orders of magnitude than SQLite's own
one-in-a-thousand, measured the same way: a dedicated test writing
twice to one row inside one transaction and asserting the lock token
still advances
(`dialect::postgres_tests::two_writes_in_one_postgres_transaction_still_advance_the_lock_token`).

**NFR-CONC-003 — `updated_at` maintained by the database**
The application MUST NOT write `updated_at`; database triggers MUST
maintain it, so the lock value has exactly one authority.
*Source*: implementation decision `DEC-013`, migrations `0014`, `0017`.
*Acceptance*: `updated_at_authority` (4 tests) and
`peisear-web`'s `updated_at_authority_scan`. *Status*: **Implemented
(`QA-019`, post-0.27.0)**. *Priority*: P1.
*Amended (0.55.0, `PG-003`)*: this entry's own wording — "database
triggers", not "SQLite triggers" — already held for a second engine.
`migrations-postgres/0021_…` gives PostgreSQL its own single
authority, one shared trigger function (`bump_updated_at`) reused
across all seven tables rather than SQLite's seven separate bodies,
each mutating `NEW` directly in a `BEFORE UPDATE` trigger rather than
issuing a second `UPDATE` statement — a PostgreSQL-idiomatic
simplification this schema's own shape permits, not a change to what
the requirement asks for. **Measured, not assumed**: `clock_timestamp()`
is used rather than `CURRENT_TIMESTAMP`/`NOW()`, because the latter
freezes at the transaction's own start — two writes to the same row
inside one transaction would otherwise share a lock token, the same
defect `0021`'s SQLite half fixed at the whole-second level, now
avoided at the transaction level too
(`dialect::postgres_tests::two_writes_in_one_postgres_transaction_still_advance_the_lock_token`).

*Decision (`DEC-013`)*: one authority rather than two conventions kept
in step by discipline. The alternative was application code and a
trigger agreeing because every `UPDATE` carried the column and review
caught any new write site that didn't — which is exactly what had
already failed, twice, on the two tables this requirement's own
guarantee protects most (below). The payoff repeated at `STORE-001`:
moving the column's own precision from one second to one millisecond
touched **seven trigger bodies in one migration**, not an audit of
every application call site that might have copied the clause by hand.

*Correction*: this read `Implemented` from 0.17.0 and **was not**. `0014`
added the column and a bump trigger to the four entities that lacked the
column; `projects` and `issues` had carried it since `0001`, so the trigger
convention arrived after those two tables and never went back for them.
Application code wrote `updated_at` in **five** places across three tables —
four `UPDATE … SET` clauses and one `INSERT … VALUES` — and no trigger
existed for `issues`, `projects` or `user_view_states`. **Two authorities, on
the two entities `NFR-CONC-001` most protects.** Found by `QA-018`'s audit of
this document's own claims, not by anything failing.

*Why it mattered while the lock still worked.* Every `optimistic_lock` test
passed throughout. The exposure was prospective: `issues.rs` already had two
`SET` sites, and a third mutation path added without the clause would leave the
column stale — so a later stale-lock check **passes when it must reject**. That
is `§10.6` exactly: a silent bypass, no error, no log line. Demonstrated during
review by dropping the new trigger, at which point a stale `client_updated_at`
returns `303` where it must return `409`.

*A mechanism the fix nearly broke.* `issues::update_status` returned the new
timestamp via `RETURNING updated_at`, and `STATUS-002` hands that value to the
client as its next lock. **`RETURNING` reflects the row as modified by its own
statement, not by an `AFTER` trigger's nested `UPDATE`** — verified directly in
`sqlite3` — so removing the application write would have returned a value the
row had already moved past, and the next in-place status change would have
taken a spurious `409`. The dev team hit this before writing the migration and
stopped. `update_status` now reads the value back in the same transaction; the
round trip `RETURNING` was introduced to avoid is the price of one authority.

*Guarded*: `SET updated_at =` (widened from `updated_at = CURRENT_TIMESTAMP`
at `DOC-007`, to catch any right-hand side — `?`, a literal, `datetime('now')`,
or the migrations' own `strftime(...)` idiom) may not appear anywhere under
`peisear-storage/src/`, excluding `*/tests.rs` and `*/tests/*` by path.

*Amended (0.51.0) — the guard's own limit, stated rather than left
implicit.* The needle matches `SET updated_at =` **only when `updated_at`
is the first column named after `SET`.** This codebase writes
multi-column `UPDATE`s with `updated_at` *not* first —
`issues.rs:496`, `user_capacities.rs:476`, `teams.rs:312` all set other
columns before it — so an application write added as a second or later
column in one of those statements would not be seen. **No live
violation**: searched directly, nothing under `peisear-storage/src/`
writes `updated_at` outside a trigger today. **A guard whose coverage is
narrower than the requirement it cites should say so here, not only in
the scan's own doc comment**, which is this entry's own job in
`0.51.0`. Widening the needle itself — the span between `SET` and
`WHERE` is a small state machine, the same order of complexity as
`NFR-LANG-001`'s indentation parse — is not done here; stating the
limit precisely enough to act on is.

**NFR-CONC-004 — No force overwrite**
The system MUST NOT provide an option to override a detected conflict.
*Rationale*: `SPEC §21.4.4` — a privileged overwrite would sit badly
with the management-not-oversight principle, and "re-read, then decide"
is a simpler and safer invariant.
*Source*: `SPEC §21.4.4`. *Status*: Implemented. *Priority*: P0.

**NFR-CONC-005 — Missing lock value is rejected**
A mutation request omitting the lock value MUST be rejected rather than
processed unguarded.
*Source*: `SPEC Appendix E.3.1`. *Acceptance*:
`issue_update_with_missing_client_updated_at_is_rejected` (form path),
`issue_status_change_with_missing_client_updated_at_is_rejected` and
`…_with_empty_…` (JSON path), `keyboard_status_change_with_missing_token_is_rejected`.
*Status*: Implemented (0.20.0); the two delete routes joined this class at
0.27.0 — `client_updated_at` is `#[serde(default)]`, so an absent field
deserializes to `""` and is rejected as a `400`, and a request with no body at
all is rejected as `415` by the extractor before the handler runs.
*Priority*: P1.
*Correction*: as `NFR-CONC-001`. The 0.19.1 acceptance test covered the
form path only; the JSON path — the one the shipped client used — was
tested for a *stale* value but never a *missing* one. Coverage claims are
now recorded per path where an endpoint has multiple entry points.

**NFR-CONC-006 — Structured conflict response**
A 409 response MUST include the entity type, entity identifier, and the
current `updated_at`, so a client can present accurate state.
*Source*: `SPEC Appendix E.3.3`. *Status*: Implemented. *Priority*: P2.

**NFR-CONC-007 — Join tables exempt**
Pure association tables MAY be exempt from optimistic locking, with the
exemption documented at the point of mutation.
*Rationale*: an association carries no independent `updated_at`, and
convergent last-write-wins yields a coherent pairing either way.
*Source*: implementation decision. *Status*: Implemented. *Priority*: P2.

**NFR-CONC-008 — Stated, equal transaction isolation**
Every supported backend MUST run guarded transactions at one stated
isolation level, set explicitly by `begin_guarded` rather than inherited
from a vendor default, and the level MUST be recorded in the
specification: `READ COMMITTED`, on PostgreSQL and MariaDB (SQLite has no
isolation level to set). Measured, not assumed: before this requirement,
this crate set no isolation level anywhere, and MariaDB's own
`REPEATABLE READ` default, combined with `innodb_snapshot_isolation=1`
(on since MariaDB 11.6), let a real collision through the product's own
`user_capacities::update_guarded`/`delete_guarded` pairing raise a raw
`1020` rather than the clean zero-rows-affected outcome `READ COMMITTED`
gives it.
*Rationale*: `RFC 031` §1 — the level each backend ran at was whatever its
vendor chose, undocumented and backend-divergent, rather than a stated
invariant any later change could rely on.
*Source*: `RFC 031`, accepted 2026-12-08 by the owner.
*Status*: **Implemented** — `ISO-001`, series `076`.
*Priority*: P2.

**NFR-CONC-009 — Contention has one answer**
When contention prevents a guarded transaction from completing, the
response MUST be `503` with `Retry-After` on every supported backend,
and MUST NOT be an opaque 500.
*Rationale*: `RFC 031` §6 — before this requirement, a lock/busy-timeout
failure reached `StorageError::Database`, was logged as "database error",
and became an opaque `Internal` (`500`): not a breach of the optimistic-lock
contract (`NFR-CONC-001`/`NFR-CONC-006` govern a token mismatch, not
contention preventing completion at all), but the absence of a decision.
`SQLITE_BUSY` was mapped nowhere at all before this unit.
*Source*: `RFC 031`, accepted 2026-12-08 by the owner.
*Status*: **Implemented** — `ISO-003`, series `076`.
*Priority*: P2.

### 5.3 Accessibility — `NFR-A11Y`

Accessibility requirements are acceptance criteria per screen, not a
final audit (`SPEC §30`).

**NFR-A11Y-001 — Keyboard completeness**
The following MUST be completable with the keyboard alone: list to
detail to back; edit and cancel; marking a notification read. **These
three are the population** — the requirement's original wording read
*"every primary flow — \[the three\] —"*, an em-dash apposition that
could be read as defining or illustrative; closed as defining by the
owner's decision of 2027-01-01 (`RFC 051` `D1`), since an open
population on a P0 is a requirement no test could ever satisfy.
*Source*: `SPEC §30.1`. *Status*: **Audited (`QA-011`, post-0.27.0) — no
structural failure found**, with the qualification below **(superseded below
— the residue this note names is now measured, and the governing line is
further down, `KEY-001`/`KEY-004`, series `092`)**. *Priority*: P0.
*How it was audited, which matters as much as the result.* No browser was
available, so **every row was assessed from real server-rendered markup, not
driven with a keyboard.** That establishes necessary conditions — native
interactive elements, explicit `type`, no `tabindex="-1"`, no `aria-hidden` on
anything focusable, no `onclick`-only stand-in — across all three flows, and it
is sound here for a reason worth recording: **`src/components/` contains no
ordering classes at all**, no `order-N`, no `flex-row-reverse`, so DOM order
equals visual order and tab order can be inferred from markup. In a reordering
codebase the same assessment would be worth little.
*What it cannot establish*: that the focus ring is actually visible against
each background at each control's size. That is the open residue.
*Why nothing was found.* Not luck. `DEV-002`/`FR-DM-002` built the board's
keyboard equivalent because a mouse-only drag was not enough, and
`STATUS-001`/`STATUS-002` did the same for the list and detail surfaces under
`DEC-021`'s no-JavaScript-path-first rule. The audit corroborates work already
done rather than discovering that nothing was wrong.
*Adjacent, not in the three flows*: `/settings` and sign-out are reachable only
through the header's DaisyUI dropdown, which opens on `:focus-within` and is
therefore keyboard-reachable — but it is their only path.
*Correction (2027-01-01, `KEY-002`)*: this entry's status note twice read
*"four flows"* (here, and in the adjacency note above) where the
requirement's own sentence names three — the count was borrowed from
its neighbour, `NFR-A11Y-006`, which genuinely names four in its own
sentence and is a different population, overlapping only in
notifications. The borrowing began at `QA-011`, whose own text reads
*"The requirement names four flows"*, and nothing checked it until now
(`RFC 051` `§9` `E1`/`E2`).
*Measured and repaired (2027-01-02, `KEY-001`/`KEY-004`, series `092`,
`§10.69`).* The open residue above — whether the focus ring is actually
visible against each background — is now closed by a real, `Tab`-driven
measurement rather than inferred from markup: `browser-checks/contrast-
gate.mjs` reaches **82** buttons/links across all three flows (list → detail
→ back = 57; edit and cancel = 12; mark a notification read = 13), focus
delivered by a real `Input.dispatchKeyEvent` `Tab` press, never `el.focus()`,
and asserts ≥3:1 (WCAG 1.4.11) against the ancestor chain excluding the
element. `:focus-visible` matched **82/82**. One control failed on the
gate's first real run — the email opt-in "Yes" button, `1.81:1` — and
`KEY-004` repaired it in `app.css`, in one rule across all eight filled
`.btn` variants, re-measured at **7.42:1**; the other 81 controls are
unaffected, compared by identity rather than position. **`RFC 051 D4`'s own
clause forbidding a repair that pins a user agent's ring to one colour on a
single measurement does not apply**: `RFC 051 §9 E4` found this ring is the
author stylesheet's (`daisyui.min.css`), not the user agent's, so that
clause's own condition is unmet. **Nor does `RFC 052 S3`'s likeliest-outcome
clause** — the ring was measurable from the cascade, not unmeasurable, which
is why the status moves rather than staying put on the strength of an
unmeasurable button. **No claim is made here for assistive technology**:
every number above is a pixel contrast ratio and a CSS pseudo-class match,
nothing about what a screen reader announces. *Status*: **Implemented** —
`KEY-001` (`bbd4583`)/`KEY-004` (`8c9941c`), series `092`.
*Priority*: P0.

**NFR-A11Y-002 — Focus management**
After a **change made within the current document** — a control replaced in
place, an element removed, a region re-rendered without navigating — focus MUST
be on a named element: the control that was acted on, its replacement, or a
named recipient stated at the call site. It MUST NOT be on `body` and MUST NOT
be off-screen.
*A full-document navigation is not a mode change.* The browser places focus at
the document on every load; reading navigation in would make this requirement
unsatisfiable by construction. **What a navigation owes instead is
`NFR-A11Y-011`.**
*Source*: `SPEC §30.1`. *Status*: **Met at 0.41.0** — all eight in-document
sites `A11Y-001` measured now hold, four of them having been fixed by
`A11Y-004` and `A11Y-005` in that same release. **Scope of the claim**: the
eight are D-1's status change on issue detail and on the list, the calendar
drag, the board drag, the sprint-plan drag, and the undo offer's own endings
on each of those surfaces. **Not measured**: a validation error re-render,
which is a full-document response and therefore `NFR-A11Y-011`'s; any browser
other than Chrome; and a real screen reader. *Priority*: P1.
*Diverged on `main` 2026-11-11, restored 2026-11-12, and **never
released** — the sequence is kept because the gap it left is now a
permanent gate property.* `VIEW-003` replaced the undo toast with a relocatable live
region, and the offer now ends by `region.textContent = ""` — which
removes the **focused** Undo button from the document. Measured on the
issue-detail status surface with real key events: Tab reaches Undo in
three presses, Enter activates it, and `document.activeElement` is
**`BODY`**, immediately and after the request settles. That is this
entry's own named defect, on a path this entry counts among its eight.
**The cause is an architect's instruction**: `VIEW-003`'s handoff said
*"`removeToast`'s focus restoration has no counterpart once the control
never moves focus in the first place. Delete it; do not port it"* —
true of the toast *taking* focus, and false of the Undo control
*receiving* it, which is the same round's own Tab-order property.
Measured on **one** of the four surfaces when found; the other three
carried the identical two lines. **`FOCUS-001` restored the ladder in all
four scripts**, and the architect re-measured focus over time rather than
at one instant: as shipped it rests on the acted-on row's own origin
control at 0, 100, 300, 800, 1500 and 2500 ms, where removing the
deferred restore puts it on `body` from 100 ms on. `drag-outcome-gate`
now pins that as its **fourth** property, so this entry's claim is
checked on every run rather than re-argued. `§10.57` records the class.
*Editing note (0.41.0)*: this status read **Partial — 4 sites of 8 hold** two
lines above a paragraph saying all four were closed. **Third instance of one
habit of mine**: amending an entry by adding a correction while leaving the
`*Status*` field as it was — after `FR-HLT-009` and this entry's own measured
paragraph. The fix is not a check; it is to treat the status field as part of
the correction rather than its neighbour.
*What was measured, and then fixed in the same release*: `A11Y-001` found
D-1's status change and the calendar drag keeping focus on the acted-on
control, and the **board drag**, the **sprint-plan drag** and **both ways the
undo toast ends** dropping focus to **`body`** — the moved or removed node
being the focused one. **Nothing was ever sent off-screen.**
**`A11Y-004` and `A11Y-005` closed all four**, and `0.62.0` rebuilt the
same property on a different mechanism. The **live region** carrying the
outcome and its Undo sits beside the element it acted on, and activating
Undo returns focus **if focus was inside that region** — an unconditional
restore would take focus from someone who had moved on, which is 0.41.0's
own reasoning and still holds. Where the origin is gone, a named ladder
applies: the origin, then the first control still inside the same holder, then
`main` with `tabindex="-1"`. **Focus does not land on `body` on any measured
path.** The one case that cannot be caught is the holder itself being removed
while focus is inside it — focus is lost at the removal, before any
handler runs — and no path in the product does that.
*Reworded 2026-11-12 (`DEC-028` pass 3).* This paragraph said *"the toast
now sits beside the control"* for a toast `VIEW-003` deleted. **The
mechanism's name was stale; the property was not** — which is why the
ladder, the conditionality and the uncatchable case all survive the
rewrite unchanged.
*Amended 0.41.0*: the paragraph above previously described the four failures
as current. **They were fixed by two handoffs in the release that recorded
them**, and this line was not updated with them — the obligation `FR-DM-001`
states, broken inside a single release by the person who wrote it.
*Correction (0.41.0)*: read `Partial.` and nothing else. A status with no
statement of what is partial cannot be checked and cannot be wrong, which is
why this sat unexamined through four releases that added mode changes.
`§10.17`'s shape, in a P1.

**NFR-A11Y-011 — Where a navigation leaves the reader**
*Renumbered 2026-10-07 (`REQ-003`)*: added at 0.41.0 as **`NFR-A11Y-009`**,
which **was already in use** by *Keyboard shortcuts* below — a P3 item dating
to the 0.19.1 baseline. I did not check the identifier was free. The older
entry keeps the number: it is cited in two superseded baselines under
`history/`, which are **retained unedited as the record of their own
releases** and therefore cannot be corrected, and in `RFC 005` and `QA-011`.
**0.41.0's and 0.42.0's changelog sections still say `NFR-A11Y-009`** and are
left as written — a release section records what was said at the time, and the
published GitHub Release bodies carry the same text.
After a form POST that redirects, the resulting page MUST offer a way to reach
its main content without traversing the navigation: a skip link, a focused
`main` landmark, or a focused status region carrying the outcome.
*Rationale*: separated from `NFR-A11Y-002` at 0.41.0 because the two were being
argued as one and the argument hid a real problem. `A11Y-001` measured **41
state-changing routes**, of which every one that is a native POST leaves focus
on `body` with the page scrolled to the top; reaching the first control in
`main` then costs **11 Tab presses**, or 10 on a phone board, and **no skip
link exists**. On a phone this also discards the reader's position — 605 px
becomes 0 on a 1,697 px page.
*Source*: derived; `SPEC §30.1`'s intent. *Status*: **Met at 0.42.0**
(`A11Y-006`) — a skip link, first in the DOM of both shells, hidden until
focused, landing on `<main id="main" tabindex="-1">`. **Eleven Tab presses
became one press and an activation**, measured on every page the audit had
measured at eleven, and **identical with scripting disabled**, which is why a
skip link was chosen over focusing `main` on load. *Priority*: P2.
*What is still not met and belongs to no requirement*: the reader's scroll
position is still discarded by a POST — 605 px becomes 0 on a phone. The same
mechanism, a different remedy, and `A11Y-006` was told not to attempt it.


**NFR-A11Y-012 — A page title names the page and the product**
Every rendered page's `<title>` MUST name the page and MUST end with the
product name, and a destination reached from the primary navigation MUST
carry **the navigation's own word** as that page's name.
*Rationale*: a title is the only thing that survives into a tab strip, a
bookmark, a history list and a screen reader's window list, and three of
this product's own screens were called nothing but **`Calendar`**,
**`Notifications`** and **`My dashboard`** there — none of which says
which application they belong to, and two of which any other open tab
might also be using. The second half is the same defect one level up:
a reader who clicks **Inbox** and arrives at **Notifications** is asked
to hold two names for one place, which is the cost `058` was authorized
to remove from the navigation itself. **WCAG 2.4.2 Page Titled** is the
adjacent criterion; it asks that a title describe topic or purpose, and
this entry adds the two properties that criterion does not reach —
identifying the product, and agreeing with the control that led here.
*Source*: derived (`FLOW-002`, `059`); `FR-NAV-001` names the five words
this entry makes the destinations answer to.
*Acceptance*: `nav_destination_naming` — **five** live-render tests that
read the **actual `<title>` of a running instance** at `/today`,
`/inbox`, `/projects`, `/teams` and `/search` (the last with no query,
the state a reader reaches by clicking the word), strip the product
suffix **by panicking if it is absent**, and compare what is left to the
navigation's own `MessageKey`; plus `page_title_scan`'s **two** tests —
the suffix helper always appends, and **no `MessageKey` already carries
the suffix** (walked over `MessageKey::all()`'s whole asserted
population, so `Base` cannot double it). The third, `Today`'s own pending
pair, was **deleted** by `NAME-001` in the same change that made its
condition true, which is what that test was written to require.
*Status*: **Met at 0.61.0** (`FLOW-002`) for four of the five, **and for
the fifth at 0.62.0** (`NAME-001`, `060`). The suffix
is applied **once**, in `Base`, the single place `<title>` is rendered —
so a title built from user text (`team_name`, `sprint_name`, a
confirmation page's own heading) gets it by construction, which a
per-string convention could not guarantee. Measured across sixteen
authenticated pages and the public sign-in page: all carry it, none
twice.
*Priority*: P2.
*The fifth was deliberately not met until 0.62.0, and was pinned as
pending rather than left silent*: `/today` was reached by the word
`Today` and titled `My dashboard`. Renaming the **page** was in
`FLOW-002`'s first scope and was withdrawn before the round started —
`components/me.rs` renders no issue at all, so that rename would have
traded *two names for one place* for *one name making a promise the page
does not keep*. `page_title_scan`'s own
`today_is_pending_the_content_decision_not_yet_fixed` asserted the two
**differ**, and was deleted by `NAME-001` in the same change that made
them agree — the deliberate-gap shape working exactly as written.
**The gap closed from the other side than that test expected**: not by
giving `/today` new content, but by moving the **nav word** to `Me`,
which the page's own title already answered to (`FR-NAV-001`, amended
the same day). The content question — whether `/today` should carry the
day's planned work above its metrics — is untouched by this and remains
the owner's.

**NFR-A11Y-003 — Screen reader equivalence for charts**
Every chart MUST provide a one-sentence summary label, a two-to-three
sentence textual summary, and a tabular equivalent of its data.
*Source*: `SPEC §31.1`. *Acceptance*: `chart_equivalence` (5 tests).
*Status*: **Implemented (`HLT-002`, post-0.28.0).** *Priority*: P1.

*Correction*: this read *"Not implemented"* while **the first of its three
parts already existed** — both charts carried a `role="img"` with an
`aria-label`. What was missing was the textual summary and the tabular
equivalent, and the bar chart's label named *what kind of chart it is* rather
than what it shows.

*A caption is not a summary.* The completed-work chart already carried prose
explaining its **encoding**; this requirement asks for the **finding**. Both
now exist and do different jobs.

*What the tables had to not do.* A tabular equivalent is the easiest possible
way to undo `NFR-PRIV-007`'s suppression, in three distinct ways: the
burndown's table would outlive its chart, the velocity table's median row would
restore the statistic its line was suppressed to withhold, and a summary
sentence could state a median that neither shows. Each is gated by **the same
predicate as the thing it accompanies** — the burndown's table lives inside
`render_burndown`, and the median row and clause both read `show_median`. No
second predicate exists to drift.

**NFR-A11Y-004 — Meaning not carried by colour alone**
**Colour MUST NOT be the only carrier of a state.** A text label satisfies
this; an icon satisfies it; colour with neither does not.
In charts, series MUST be separable without relying on hue.
*Source*: `SPEC §30.1`, `SPEC §31.2`. *Status*: **Met at 0.41.0** — audited
`A11Y-001`: every state-bearing surface across 21 pages carries a text label,
and **both charts are single-hue (240), so neither relies on hue at all.**
*Priority*: P1.
*Correction (0.42.0) — I recorded this as Partial against a sentence I had just
written, which the product satisfies.* The 0.41.0 amendment replaced
*"colour-blind-safe patterning MUST be used in charts"* with *"series MUST be
separable without relying on hue"*, and then carried `A11Y-001`'s finding — the
series are separated by **lightness** at 1.77 : 1 — into the status as a
failure. **Lightness is not hue**, so the finding does not bear on this
sentence; the charts cannot confuse a colour-blind reader, which is what this
requirement is for.
**The finding is real and belongs elsewhere.** A 1.77 : 1 separation between
two series, with one bar at 1.86 : 1 against its background, is a **contrast**
problem — and `NFR-A11Y-005` covers **text only**, which is why `A11Y-001`
reported that *"contrast between chart series is not required by anything in
the record."* It is now `NFR-A11Y-010`. **Fourth instance of one editing habit
of mine**: a status written against the finding rather than against the
sentence it sits under.
*Amendment (0.41.0)*: read *"State MUST be conveyed by label **and** icon"*.
Taken literally, priority, issue status, sprint status and team role all fail
while carrying a plain English word naming the state — and the codebase had
quietly taken **both** readings, health chips carrying a glyph because of this
requirement and nothing else doing so. **Settled toward the rationale in the
title.** Requiring an icon beside a word that already names the state buys
nothing a user can name.
*What was measured*: every state-bearing surface across 21 pages carries a text
label; only the health chips also carry an icon; the board's column dot is
colour-only but sits beside the column's own heading, so it is decoration.
**The charts are the gap**: both are single-hue (240) and separate their two
series by **lightness alone** — 1.77 : 1 on the burndown, 2.09 : 1 on the
completed-work bars, with one bar at 1.86 : 1 against its background — and
carry no patterning but the median's dash. **A tabular equivalent exists for
both and does not close this**: it satisfies `NFR-A11Y-003` by making the data
reachable, and does nothing for a reader who can see the chart and cannot
separate two pale blues.

**NFR-A11Y-010 — Non-text contrast**
Graphical objects needed to understand a view, and the boundaries of
interactive controls, MUST reach **3:1** against what they are distinguished
from — an adjacent series, a neighbouring element, or their own background.
*Rationale*: WCAG 2.2 SC 1.4.11 is a separate criterion from 1.4.3 (text,
4.5 : 1), and this project had only the latter. `NFR-A11Y-004` asks whether
meaning survives the loss of **hue**; this asks whether it survives low
**contrast**, which is a different reader and a different failure.
*Source*: derived; added 0.42.0 after `A11Y-001` measured the gap and
`NFR-A11Y-004`'s 0.41.0 wording was found not to cover it.
*Status*: **Met at 0.42.0** (`A11Y-007`) for chart series — both charts
separate their series at **3.40 : 1** and the worst series-to-background
pairing at **4.22 : 1**, where they were 2.09 / 1.77 and 1.86. One pair of
single-hue values is shared by both charts where four were tuned separately,
and every figure was produced by **two independent OKLab→sRGB conversions
agreeing to the 8-bit value**. **Widened and met again at 0.68.0**
(`EDG-001`–`EDG-003`) for the other half of this entry's own first
sentence — *the boundaries of interactive controls* — unmeasured since the
words were written here at 0.42.0: every `.input`/`.select`/`.textarea`/
`.checkbox` boundary (70 sites) read **1.52 : 1** on a card and **1.50 : 1**
on the page body, and every one of their own focus rings (67 sites) read
the same **1.52 : 1**/**1.50 : 1** — both against this entry's own 3:1, and
both the only thing saying a field exists or where the keyboard landed.
Raised to **6.42 : 1**/**5.24 : 1** (the boundary, `base-content/70`) and
**17.21 : 1** (the ring, full `base-content` — the tier
`.checkbox:focus-visible` already used), both tiers the product already
had, no new colour. `contrast_scan`'s `boundary_leak_scan` (`§10.63`) holds
the mechanism: `§10.62`'s own static acknowledgement, one property over
(`border-color`/`outline-color` rather than `color`), naming what beats
each reachable below-3:1 rule rather than computing a ratio.
**Widened and met a third time at 0.70.0** (`SWP-001`, series `068`,
`§10.65`): `browser-checks/contrast-gate.mjs` renders the fixture's 24
pages at five widths and reads the real painted pixel for both this
entry and `NFR-A11Y-005` together — the figures `§10.63` named from the
stylesheet are confirmed directly rather than only argued from it, over
217 repaired-family elements, and a planted regression on each
property (text, border) is watched failing before being trusted.
*Priority*: P1 — same reader `NFR-A11Y-005` protects, and the same product
decision: a chart nobody can read, or a control nobody can see the edge of
or find with a keyboard, is not there.
*Scope, stated so this is checkable*: chart series, the median reference
line, any element whose shape or position carries meaning, and — since
0.68.0 — the resting boundary and the focus indicator of `.input`/
`.select`/`.textarea`/`.checkbox`, **measured directly in a rendered
sweep since 0.70.0** rather than argued from the stylesheet alone — the
broader population of every visibly-bordered element is counted by
that sweep and not asserted on, so this scope stays the repaired
families, not widened by the tool that measures it. It does **not**
restate `NFR-A11Y-005` for text, and `contrast_scan`'s
`text-base-content/{10..60}` rule is that requirement's, not this
one's. **Card and alert borders, `.radio`/`.toggle` (zero sites
today), and the focused border left under its own ring on purpose**
(`EDG-002 §4`: `.input:focus` outranks the bare class on specificity,
so the ring alone carries the focus state, checked by screenshot, and
confirmed by `contrast-gate.mjs`'s own logged-not-failed reading of it
every run) **are named and out** — `rfcs/handoffs/066-the-edges-nobody-
can-see/README.md §4`.
*What is not claimed*: no audit of every graphical or interactive element
has been done. Two charts and the four form-control families above were
measured; the figure for anything else — a card border, an alert border, a
future `.radio`/`.toggle` site — is unknown, and a status that said
otherwise would be the shape `§10.17` records.

**A finding against the handoff's own recommendation, not a quiet
substitution.** `EDG-003`'s own handoff (`rfcs/handoffs/066-the-edges-
nobody-can-see/EDG-003-the-fifth-way-a-colour-escapes.md §2`) recommended
adding a new sibling, `NFR-A11Y-013 — Non-text contrast`, the next free
number in the family. **This entry already carries that exact title and
WCAG 1.4.11's own criterion, and its own first sentence has named "the
boundaries of interactive controls" since 0.42.0** — the gap `EDG-001`–
`EDG-003` closed was that half of this sentence standing unmeasured, not
that no entry existed to measure it against. A second entry of the same
name would have duplicated this one rather than closing the gap it names.
Widened here instead: no new number spent, so `Appendix A`'s Accessibility
row (still twelve entries) and `spec_scan`'s 171-entry population are both
unchanged by this round — recorded in `§10.63` as the correction it is.

**NFR-A11Y-005 — Contrast**
Text and background combinations MUST meet WCAG AA (4.5:1).
*Source*: `SPEC §40.1`. *Acceptance*: `peisear-web`'s `contrast_scan` —
three mechanisms, not restated as the requirement widens, each closing
a gap the one before it could not see. `text-base-content/{10..60}`
may not appear under `src/components/**` (the muted-tier floor), **and
no `text-{family}`/`link-{family}` semantic colour, nor `btn-outline`
paired with `btn-{family}`, may appear there either** (`§10.61`), both
subject to their own named, measured exclusions. **And no
`components/**`-reachable element may meet a below-`/70` text colour
through a rule the *served stylesheets* apply by element/pseudo-element
selector or by a component's own baked-in class — a colour no
component class token itself carries, which the first two mechanisms
cannot see at all** (`§10.62`): every such rule in `tailwind.css`/
`daisyui.min.css`/`app.css` must be named in a static acknowledgement
(what beats it) or a named exemption (WCAG 1.4.3's inactive-component
carve-out), or the scan fails. *Status*: **Measured and repaired
(`QA-012`, `QA-013`, post-0.27.0; `CLR-001`–`CLR-003`, series `064`,
0.66.0; `PLC-001`–`PLC-003`, series `065`, 0.67.0)** — was *Not
verified* from 0.19.1 through 0.27.0. **Widened a fourth time at
0.70.0** (`SWP-001`, series `068`) — not a fifth static mechanism, but
`browser-checks/contrast-gate.mjs`, the rendered check the four static
mechanisms above were each built in place of (`§10.62`, `§10.63`
neither one built it; `§10.65` is where it lands). *Priority*: P1.

**The authority rule this acceptance has needed since its first static
mechanism, stated once rather than left implicit** (`068/README.md`
§1): *source is total and approximate — every one of the four
mechanisms above reads a class token or a stylesheet rule in every
component file, rendered or not; rendered is exact and
fixture-bounded — `contrast-gate.mjs` reads only what the fixture's 24
pages actually paint, at five widths. Where they disagree, the
renderer is right about what it reached, and silent about the rest.*
Neither supersedes the other: the brand dot is a named, counted
exclusion in `contrast_scan` **and** a real sub-4.5:1 value in a
rendered sweep, and both are correct statements about two different
things — the token is banned-with-an-exception; the pixel is what the
exception says it may be.

*The floor was never the whole story, and this is the second time that
sentence has had to be said.* `/70` governs what a component's own
class writes. `§10.61` governs *which colour families* a component
may write in a text position. `§10.62` governs a colour **no
component class writes at all** — the stylesheet applies it by
selector, and a component's only part in it is emitting the element or
reusing a class written for something else (`.menu-title`, `.table`'s
own `thead`/`tfoot`). Three mechanisms, three different kinds of gap,
one requirement.

*What was found, corrected 0.66.0.* "The theme's own tokens were never
the problem" was true of `base-content` (`base-content` on `base-100`
is 17.21:1) and **false of `success`, `error` and `primary`** —
`§10.61` measured all three below AA against every real background
this theme defines, and fifteen shipped sites used one of them on
text or a link, **every destructive action in the product among
them**. The sentence generalised past the one family it had actually
measured; see `§10.61` for the full account. **The 130 opacity
modifiers this project applied to `base-content`** were also a real,
separate problem, and 111 sites sat below AA on that account. `/70` is
now the floor: 6.36:1 on `base-100`, 5.76:1 on `base-200`, 5.15:1 on
`base-300`.

*Why a floor rather than a repair.* `/60` measured **4.54:1 on `base-100` — a
pass by 0.04** — while failing at 4.23:1 on `base-200`, where three real uses
sat: the login and register subtitle, the first text a new user reads. A muted
tier that passes by four hundredths is one theme adjustment from failing with
nothing to report it.

*A correction to the rule, found by the implementer.* Bare `opacity` composites
the element's whole rendering **including an inherited colour that already
carries alpha**; `text-base-content/N` does not, since a nested colour replaces
an inherited one. Three nested sites therefore fell outside the arithmetic —
one at **2.64:1, worse than the `/30` tier the rule bans outright**. Found by
checking all 21 bare-opacity sites individually rather than sampling.

*The limit, stated rather than implied.* The guard bans a modifier range. It
does **not** know which background a passing modifier sits over, and does not
cover bare `opacity` at all — `opacity` is not a text property, and separating
text from non-text needs rendering (`§10.15`). Every tinted background in the
tree is enumerated and passing, and no sub-floor bare `opacity` remains, but
**neither fact is guarded**. Both drift the moment someone adds a `bg-*`
container.

*The measurement expires.* It holds for `daisyui@4.12.14`'s `corporate` theme
and nothing else. Full table, resolved token values, and the tightest margin —
**4.97:1 on a `bg-primary/25` hover state**, which no screenshot or static
analysis would catch — in RFC 005 §4.

**NFR-A11Y-006 — Mobile completion of key flows**
The following MUST be completable on a phone: reviewing and reading
notifications; viewing `/today`; changing issue status from the issue
detail; viewing today's calendar.
*Source*: `SPEC §33.1`. *Status*: **Met** — verified 2026-09-10.
*Priority*: P1.

**Verified by driving each flow to completion on a phone-sized viewport**, not by
confirming the pages render. Three viewports (320 × 568, 390 × 844, 414 × 896),
touch events rather than synthetic clicks, with `elementFromPoint` asserting the
tap lands on the intended control. **Status change verified on both paths** —
`dm.js`'s in-place update *and*, with scripting disabled, the native form
(`DEC-021`): a phone user with a broken script still completes it. Every check
was **broken first** and confirmed to notice, and the run reproduces.

*Route to this status, recorded because the instrument mattered more than the
answer.* `A11Y-006` was handed out three times and its results never reproduced
between environments — 15/15 in one, 7/15 in another, unchanged across two
correct-looking fixes. **A verification whose answer depends on where it runs
certifies nothing, and that is as true of its passes as its failures.** The
architect verified it directly instead, finding three defects in the
architect's own checks before the answer was believed.

**What is not covered**: only the four flows this requirement names; one browser
engine; emulated touch rather than a real device, so a soft keyboard, focus-time
viewport resizing and pointer imprecision are unmodelled.

**NFR-A11Y-007 — Touch target size**
Interactive elements MUST present a touch target of at least 44 × 44 CSS
pixels. **The target is the area that responds to a pointer or touch, which
need not equal the control's visible bounds** — a control may satisfy this by
expanded hit area rather than by visible size.
Touch targets of distinct interactive elements **MUST NOT overlap**, **except
where two controls are members of one segmented group whose adjacent borders are
deliberately collapsed** — a `join` cluster — in which case they share a 1 px
column by design. *Amended 2026-09-16 (`TT-005`, `§10.19`).* The carve-out is
narrow on purpose: it requires that the pair belong to the same group, so a tap
on the seam reaches an adjacent member of the group the user was aiming at
rather than an unrelated control. Measured: `elementFromPoint` assigns the
column to one member at all 25 sample points across it.
Conformance with the size clause MUST be enforced by a structural guard over
the component source. **A control that reaches 44 px by growing, inside a
container with a positive CSS `gap`, satisfies the adjacency clause without
further verification** — the layout engine applies the gap independent of the
child's box size. **That argument covers gap-separated clusters and nothing
else**, which is narrower than this entry claimed until 2026-09-06: measured in
a browser, `join`-grouped buttons overlap by 1 px across their full 44 px height
because `join` collapses adjacent borders with a **negative margin**, not a gap.
That is the one overlap in the product, and the clause above now carves it out.
*This entry also claimed two `<summary>`/control pairs overlapping by larger
amounts; they were **withdrawn 2026-09-16** as unreproducible on the tree they
were measured from. See `§10.19`.* A control that reaches 44 px by expanded hit area MUST do so
through an element that participates in layout (a wrapping `<label>`, or padding
on the control), never an overlay that escapes flow, and MUST come with a
demonstrated clearance. Remaining cases are verified by inspection per surface
until rendered-geometry measurement is available (`§10.15`).

**Amended 2026-09-08 by `DEC-050` (RFC 012). The named limit is removed, because
it was measured and it was not narrow.**

The requirement now reads: **every interactive element** presents a 44 × 44 px
target; **the sole exception is a link inside a block of running text, which MUST
be declared as such in the markup**.

*What the limit used to say, and why it went.* It said the count and the guard
covered controls carrying a DaisyUI sizing class, and that everything else was
*"unassessed, not passing"* — with WCAG's inline-link exception *probably*
covering the text links. Measured across ten pages, **exactly one** sub-44
control was a link inside running text. The rest were the account menu on every
page (four links at 34 px, sign-out at 19 px), `<summary>` disclosure toggles at
**16 px** — which external design `§5.7` names by hand — breadcrumb and back
links at 20 px, the navbar brand at 28 px, and **`FR-HLT-007`'s own indicator
basis links at 17 px**. A limit that size is a hole.

**Verification rests on two things and the guard is only one of them.**
*The guard's population was narrower than this requirement — `§10.35`,
closed for this entry by `TT-007` at 0.46.0.* **The guard now reads all six
tag names** — `<a>`, `<button>`, `<summary>`, `<input>` other than
`type="hidden"`, `<select>`, `<textarea>` — and **every site on the tree is
in one of three states**: it declares a target through `grow()`, it is a
`type="hidden"` input excluded by reading the attribute, or it is a bare
control inside a wrapping `<label>` that declares one. **No element is
uncounted**, and the one named exception is still the one site it was. The
nine `<textarea>`s, which the widened population newly covered, were measured
in Chromium at 320 px — smallest **222 × 106** — and cleared 44 × 44 before
any declaration; they carry one anyway, so a future `rows="1"` sibling cannot
pass on this tree's good luck.
*What the original gap was.* `touch_target_scan` reads `<a>`, `<button>` and
`<summary>`: **161 elements in `components/`. It does not read `<input>`
(70), `<select>` (28) or `<textarea>` (9) — 107 more, two of every five.**
This requirement says *every interactive element*, and cites that guard.
0.45.0 recorded the gap at the one `<input>` `CAL-004` had just added, which
satisfies the requirement **on a browser measurement rather than on the
guard**; the size of it was not measured then and so was understated.
**Exposure is 17 visible elements with no declared target** — 3 inputs, 5
selects and all nine `<textarea>`s — since 32 of the 107 are `type="hidden"`
and 58 declare one through `grow()` anyway. **This entry's `Met` was never suspended** — it read
Met on a counted population, and the count was simply the wrong population.
`REQ-004` then asked whether any **other** entry's acceptance is narrower than
its own text: **seven more, none a compliance finding**, with this one the
only instance so far where the shape mattered in practice.

`touch_target_scan` proves a **declaration is present** in the source. It cannot
prove the declaration **works**: `min-h-11` on an inline element does nothing,
and a source scan would pass it while the rendered target stayed 20 px.
Conformance therefore requires the guard **and** measurement in a browser, and
this entry says so rather than letting a green guard read as a claim about the
rendered product — which is the shape `QA-009` found when `MessageKey::all()`
was missing five live `aria-label` variants the P0 guard had never read.

*Amended (0.52.0) — `alignment_scan`'s own coverage, stated here rather
than left in the scan's doc comment.* `DOC-005` added `alignment_scan`
(0.51.0) to hold the `grow()`/`grow_text()` split this entry's
amendment depends on. **Both of its tests iterate quoted string
literals, so a call whose argument is an identifier is invisible to
them.** Measured: `grow(` has **171** call sites and **176** literal
arguments — the five `let`-bound `grow(if … else …)` calls
(`calendar.rs:375`, `issues.rs:54`, `:59`, `:1087`, `:1939`) carry two
each, and all ten are skipped because no enclosing tag can be
attributed, which the module doc names. `grow_text(` has **41** call
sites and **37** literal arguments: four take a constant,
`grow_text(MENU_FOCUS_RING)` at `layout.rs:312`–`315`. **So the
grow-text guard examines 37 of 41 sites, and that limit is named
nowhere** — the scan's own comment records it leaving the `grow` test
(*"`MENU_FOCUS_RING`'s four sites moved to `grow_text`"*) without
recording that it arrived in the other. **No live violation**: all four
are `<a>` elements, and the test only fires on a form control. *Figures stale 2026-11-12, and the reason is worse than the drift.*
`DISC-001` moved three `<summary>` call sites from `grow_text(` to
`grow(`, so both totals above changed by three. **But they cannot simply
be decremented, because this entry never says what it counted.** Three
measurements of the same quantity disagree today: this entry's **41**,
the `DISC-001` round's **36** (grepped over `crates/peisear-web/src/components/`),
and the architect's **49** (over `crates/peisear-web/src/`). None is
wrong; they are three populations wearing one name. **A count whose
denominator is unstated is not a measurement**, and re-deriving these
figures means first writing down the population — which is a round, not
an edit, and is in `ROADMAP.md`'s *Unscheduled work* with that reasoning.
Until then these two numbers are historical, dated 0.52.0, and no gate
reads them. Widening
the needle to resolve a constant to its value is not done here; stating
what the guard does not look at is. Same shape, and the same remedy, as
`NFR-CONC-003`'s own first-column limit at 0.51.0.

*Source*: `SPEC §33.2`. *Status*: **Met with a named, counted population** (`TT-004`, 0.32.0). Every
`<a>`, `<button>` and `<summary>` in `src/components/` reaches 44 × 44 or carries
the one declared exception — **one site**, the notifications footer link that
completes a sentence.

**Three call sites are excluded, by design, and all three named in the guard as
well as here** (*this read "three … both by design, and both named" until
0.45.0 — the list grew to three and the sentence counting it did not*):

- **The calendar's event chips** (`calendar.rs`, two sites). The day view's block
  height is `top:{}%;height:{}%`, proportional to the appointment's real
  duration. **A 44 px floor would make a fifteen-minute meeting occupy the same
  space as a two-hour one — misrepresenting the schedule the view exists to
  show.** That is not a density objection; it is the control's meaning.
- **The per-indicator "why" toggle** (`issues.rs::indicator_row`, one site,
  rendering up to seven times per project at 134 × 16 px each). At 44 px the
  disclosure controls become the row's dominant element rather than the health
  data they annotate.

*Route to this status, recorded because it took three corrections.* At 0.31.0
this read *met with a named limit*; the limit was measured (2026-09-08) and was
not narrow — an account menu on every page, `<summary>` toggles at 16 px,
breadcrumbs, and `FR-HLT-007`'s own basis links. `DEC-050` removed it. The guard
then had to be corrected three times: a name-based allowlist that accepted
`class=cls` on sight, a binding-follow that checked whether `grow(` appeared
rather than whether every path took it, and finally a **code shape** that makes
the property structural — `grow(if … { "a" } else { "b" })`. **Each bypass was
demonstrated by planting it and watching the suite stay green.** Was *not verified, failing at 139 controls* — re-measured 2026-08-27 against `daisyui@4.12.14`'s own resolved
control heights, not estimated. *Priority*: P1.

| Class | Resolved | Uses | Overridden to 44 | **Below 44** |
|---|---|---|---|---|
| `btn-sm` | 2rem / 32 px | 64 | 2 | **62** |
| `btn-xs` | 1.5rem / 24 px | 18 | 1 | **17** |
| `input-sm` | 2rem / 32 px | 29 | 0 | **29** |
| `select-sm` | 2rem / 32 px | 21 | 0 | **21** |
| `input-xs` | 1.5rem / 24 px | 5 | 0 | **5** |
| `select-xs` | 1.5rem / 24 px | 2 | 0 | **2** |
| `checkbox` | 1.5rem square / 24 px | 3 | 0 | **3** |
| **Total** | | **142** | **3** | **139** |

**Closed by RFC 012** (built, releasing in 0.31.0) — `TT-001` (audit), `TT-002` (application),
`TT-003` (guard). All 139 controls reach a 44 px target: 136 by growing, three
by a `<label>` wrap that keeps each checkbox's own 24 px box. The 44 px fact has
**one home** (`components::TOUCH_TARGET`), and `touch_target_scan` makes a
sizing-class site without it, and a bare checkbox without its wrap,
**unconstructible** — with no exception list, because `TT-002` round 2 removed
the last three hardcoded literals precisely so none would be needed.

**"With a named limit" is doing real work.** The guard keys off sizing classes
and the `checkbox` class. Plain `<a>` links — breadcrumbs, whole-card links,
inline text links — carry neither, so they are **outside the counting method,
not inside it and passing**. WCAG's inline-link exception probably covers the
text links; that is asserted and not verified. The release note says so rather
than claiming WCAG conformance the guard does not cover.

*Historical, from before the closure:*

**Three controls in the product complied**, each a small size class overridden by
`min-h-11 min-w-11`: `confirmation.rs:53` and `:58` (Cancel and Delete, raised
by `QA-015`) and the status button inside `IssueCard`
(`components/issues.rs:827` at the time of writing). Nothing asserts any of them
— see §9.1.

*Cited by symbol as well as line since 2026-08-27.* This one control has been
cited at three different line numbers across three documents — `:760`, `:825`
and `:827` — none of them wrong when written, all shifted by unrelated commits.
`TT-001` caught it. A bare line number in a durable document is a citation that
rots on every commit above it.

*This entry was re-measured 2026-08-27, before the touch-target design pass was scoped
on it. It was wrong in three places, two of which cancelled.*

1. The status line read **139**, the prose read **149**, and the table summed
   to 149. They could not all be right.
2. The `checkbox` row counted **string matches, not controls** — `grep` returns
   the doc comment at `notification_preferences.rs:20`, and matches
   `type="checkbox"` and `class="checkbox"` separately on each of the same
   three inputs. There are **three** checkbox controls, not ten.
3. **Three controls carrying a small size class are overridden to 44 px** by
   `min-h-11 min-w-11`, and were counted as failing. The old table had no
   column for an override, so it could not express them.

**The corrected total is 139, and the previously stated 139 was right by
accident** — reached by omitting the checkboxes entirely (−3) while also
missing the three overrides (+3). Two errors of equal size in opposite
directions.

**This is why the figure was re-derived rather than carried forward.** A number
that survives because its errors cancel stops surviving the moment either is
fixed alone, and the design pass was about to be scoped on it. The claim
*"exactly one control complies"* was wrong for the same reason: it predates
`QA-015` raising two more, and was never re-checked.

**The published 0.28.0 changelog's figure of 139 is therefore correct** and
needs no amendment.

**Amended 2026-08-27 by `DEC-049` (RFC 012). `SPEC §33.2` amendment pending**,
recorded the way `DEC-030` records `§28.1`'s.

`SPEC §33.2`'s 44 px is **WCAG 2.2 AAA** (2.5.5). The **AA** criterion is 2.5.8
— 24 × 24 with a spacing exception. `§33.2` took the stricter figure and dropped
the exception that makes the standard workable in dense interfaces, and nothing
in the record shows that was considered rather than assumed. Measured against
AA, **zero controls fail on size**; all 139 failures are against a self-imposed
AAA bar.

**The 44 px is kept and the rule is repaired, rather than the bar being
lowered.** Amending to AA — or to a two-tier rule, 44 px where a mis-tap is
costly and 24 px elsewhere — was considered and rejected, and **not for
strictness**. Both rest on the spacing exception, which is a claim about
**rendered geometry** and cannot be evaluated from source. No test this project
owns can answer it, and whether to acquire one is `§10.15`'s open question,
deferred to 0.32.0. Either would write into this document a conformance claim
that can only be asserted and never checked — `§10.15`'s gap promoted into the
requirement. `touch_target_scan`'s own doc comment states the consequence: a
rule that cannot be checked gets weakened until it passes.

The two-tier rule fails again and worse: it makes **conformance itself vary by
surface**, and needs the judgement *"is a mis-tap costly here"* re-made for
every control ever added, checkable by nothing. Under `DEC-049` only the
**mechanism** varies — grow the control, or expand its hit area.

*One argument in this entry's previous version was wrong and is recorded rather
than removed.* It read: *"a Kanban card whose status buttons are 44 px tall is a
different card."* **Those buttons are already 44 px** — the status button inside
`IssueCard` (`components/issues.rs:827` at the time of writing),
`btn-ghost btn-xs min-h-11 min-w-11`, two per card, shipped since before the
question was raised. The densest surface in the product was already compliant
and is not worse for it. The objection also mistook *target* for *visual size*,
which the amended clause now makes explicit.

**What the amendment costs, stated because clause 2 is not decoration.** Two
32 px controls 4 px apart, each expanded to a 44 px target, have **overlapping**
hit areas, and a tap in the overlap resolves to whichever is stacked above —
worse than a small target, because it is wrong rather than merely difficult. A
size floor without an adjacency clause manufactures the defect it was adopted to
prevent.

**NFR-A11Y-008 — Live region announcements**
Dynamic changes MUST be announced through an appropriate live region;
conflict notifications MUST use an assertive region.
*Source*: `SPEC §21.4.8`. *Acceptance*:
`status_control::both_surfaces_render_a_polite_and_an_assertive_status_region`
 for the regions' **presence**, plus
**`browser-checks/drag-outcome-gate.mjs`** for their **content** on the two
surfaces a Rust test cannot reach. *Status*: **Implemented (`QA-011`,
post-0.27.0); acceptance completed 0.47.0 (`GATE-006`)**. *Priority*: P1.
*Why this needed a browser gate at all — `§10.35`, `§10.15`.*
Four scripts write into exactly **two** region pairs: `issues.rs`'s, reached
by `dm.js` (`:76`, `:81`) and `board.js` (`:52`, `:57`) and **covered** by the
test above; and `calendar.rs`'s and `sprint_plan.rs`'s, reached by
`calendar.js` (`:78`, `:83`) and `plan.js` (`:81`, `:86`) and **covered by
nothing**. The regions are empty in the server-rendered HTML — the text
arrives from a running script — so **no Rust test can assert that an
announcement happened**, only that the element exists. **`GATE-006` closed
that at 0.47.0**: one script, port `4175`, wired as the browser job's third
step, asserting on each surface **the drop's stored effect, then the region's
outcome text, then the undo toast's Tab order**. For roughly ten months this
entry's mechanism was **narrower than its text** — `§10.35`'s own class — and
it is recorded here rather than left for the next audit.
*The assertions' precision is calibrated rather than maximal*: the plan
surface's text is asserted **exactly**, because its fixture makes the
direction deterministic; the calendar's as a **prefix**, because the full
string embeds a server-computed time label the gate does not reproduce.
**Asserting the stable part of a value you do not control** is the opposite of
building an expectation from the code under test (`§10.17`).
*A population figure corrected twice before it was right.* `REQ-004` counted
**five** live-region files; the architect carried that forward as *three
untested surfaces*; `GATE-005` measured **two**. `notifications.rs`'s
`role="status"` sections are **not** in this requirement's scope at all —
they are server-rendered `<section>`s gated on booleans the handler already
computed (`:54-57`, `:71-74`), present or absent at initial render, and **a
Rust test can cover them**. Each step had carried the previous count forward
without re-deriving it.
*What a gate here can and cannot do, so the next reader does not over-ask.*
`cdp.mjs` **can** observe that a region received text — `eval` reading
`textContent` before and after an action, on primitives already in use. It
**cannot** observe that a screen reader announced it; that needs the
accessibility tree or a real assistive technology, and is **not** proposed.
*Correction*: this read "Deferred with Phase D" while D-1 and D-2 had shipped
at 0.25.0 and 0.26.0 — so it was in force and unmet, the same shape as
`FR-DM-002` at 0.19.1: a requirement believed dormant is not checked. Both
`board.js` and `dm.js` announced **every** outcome, success and conflict alike,
into one `role="status"` region — polite. Now two regions, chosen by outcome.
*Note*: `settings.rs`'s conflict block keeps `aria-live="polite"` deliberately.
It renders on a fresh `GET` after a redirect and nothing ever mutates it, so
`aria-live` is inert there; the reason is recorded in the code rather than only
here.

**NFR-A11Y-009 — Keyboard shortcuts**
The system SHOULD provide list navigation shortcuts (`j` / `k` for
movement, `Enter` for detail), which MUST NOT intercept keystrokes while
focus is in a text input.
*Source*: `BRIEF §3.4`, `SPEC §32`. *Status*: Deferred — Phase E.
*Corrected (`SPEC-004`): this read "Not implemented", which a text
rule reads as Divergent; the document's own 0.43.0 re-derivation note
already named this entry as Accessibility's Deferred one. The prose
was wrong, not the rule.* *Priority*: P3.

### 5.4 Language, tone, and locale — `NFR-LANG`

**NFR-LANG-001 — Non-evaluative vocabulary**
All user-visible text MUST conform to §1.7. This applies to numbers,
charts, notification bodies, empty states, validation messages, and
conflict notices.
*Source*: `SPEC §3`, `SPEC §28.6.3`. *Acceptance*: `peisear-i18n`'s
`find_violations` over the message table; `prose_scan` and
`static_js_scan` in `peisear-web`'s library tests. *Status*:
**Implemented, with an automated guard** — the "Implemented by
convention; no automated guard exists" this line carried until 0.26.0
had been wrong since **0.21.0**, when RFC 006 shipped the message table
and the vocabulary guard. *Priority*: P0.
*What the guard covers, precisely*: copy is held in `peisear-i18n`'s
message table and checked against §1.7 there, so a violation is
unconstructible rather than merely absent. `prose_scan` fails the build
on user-visible English authored in Rust instead; `static_js_scan` does
the same for `static/*.js` from 0.26.0. Two named limits: `search.js` is
excluded pending a rendering mechanism, and the JavaScript scan does not
catch **a single word standing alone** — it looks for two or more.
*Correction*: this status is the reason `§10.16` matters. The guard is
real, and until it has a CI job it does not run on a pull request.

**NFR-LANG-002 — Watch ceiling in presentation**
No user-visible severity label MUST exceed `Watch`. The vocabulary
`Concern`, `danger`, and `failing` MUST NOT appear in the interface, and
danger colouring MUST NOT be used to represent health state.
*Rationale*: `SPEC §28.2` and `GUI §9` state this as an absolute
interface ceiling. Internal computation may model finer gradations
(`SPEC §28.6.1`); presentation must not expose them.
*Source*: `SPEC §28.2`, `GUI §9`. *Acceptance*:
`health_presentation_clamps_concern_to_watch_vocabulary` —
case-insensitive, isolates the summary paragraph, sweeps the whole page,
and asserts the fixture actually reaches `Concern` before checking
anything, so it cannot pass hollow. **Observed failing before the fix.**
*Status*: **Implemented (0.20.1)**. *Priority*: P0.

*Correction 1 (0.20.0)*: the 0.19.1 record named one violating surface
(the project health strip, §10.2). There was a second — `/today` could
render `✗` and danger colouring for a user's own WIP or long-stale
state, on the page every user lands on after login, and that surface
appeared in no gap record. Both are now clamped at the render boundary:
the four-state internal model is preserved for computation, but
`HealthIndicator` no longer carries a badge method, so an unclamped
**badge** render fails to compile. See §10.2, §10.10.

*Correction 2 (`ISSUE-006`)*: there was a third. `project_health::summarize`
rendered `"{label} is a concern."` into the summary paragraph beneath the
health heading — prose, not a badge, so the `DisplayHealthState` clamp
never touched it. **Closed in 0.20.1** (`DEC-046`, handoff I18N-004) by
deleting the two `Concern`-shaped message keys from `peisear-i18n`
outright, so a sentence naming a state above `Watch` cannot be
constructed by any caller in any crate.

> **This requirement has been recorded as satisfied while violated three
> times.** 0.19.1 named one surface when there were two; 0.20.0 named two
> when there were three; and the 0.20.0 release was recommended on that
> basis. The first was inherited. The second and third are mine.
>
> The cause each time was the same: the clamp was applied to *the sites
> someone thought to check* rather than to *the type every rendering path
> must pass through*, and the test guarding it —
> `health_presentation_clamps_concern_to_watch_vocabulary` — matched a
> **capitalised** substring, so it passed against a page rendering
> "is a concern" in lowercase prose. A guard never observed failing is
> not evidence.
>
> Do not mark this `Implemented` again without a test that has been seen
> to fail.

**NFR-LANG-003 — Single interface language**
Interface strings MUST NOT mix languages. Code, comments, and
documentation MUST be English.
*Source*: `SPEC §34.1`, `KICK §7`. *Status*: Partial — audit is Phase E.
*Priority*: P2.

**NFR-LANG-004 — Locale-aware formatting**
Dates and numbers SHOULD be formatted per locale.
*Source*: `SPEC §34.2`. *Status*: Not implemented. *Priority*: P3.

**NFR-LANG-005 — Full internationalisation deferred**
Complete multi-language support is a future major-version concern; the
architecture SHOULD avoid decisions that would preclude it.
*Source*: `SPEC §34.1`, `KICK §7`. *Status*: Deferred. *Priority*: P3.

### 5.5 Security — `NFR-SEC`

**NFR-SEC-001 — Injection resistance**
All database access MUST use parameter binding. String interpolation of
user input into SQL MUST NOT occur.
*Source*: `KICK §3.4`. *Status*: Implemented. *Priority*: P0.

**NFR-SEC-002 — Output escaping**
User-supplied content MUST be escaped on render.
*Source*: `KICK §3.4`. *Status*: Implemented (framework-provided).
*Priority*: P0.

**NFR-SEC-003 — Password storage**
Passwords MUST be stored only as Argon2 hashes.
*Source*: `KICK §2.1`. *Status*: Implemented. *Priority*: P0.

**NFR-SEC-004 — No secrets in repository or release artefact**
Credentials MUST NOT appear in source, configuration, or release
archives. Deployment secrets are supplied by the environment, or
generated and persisted locally, with the environment variable taking
precedence when set.
*Amended (0.53.0)* — `RFC 017` §4's review: the original second
sentence read as the whole rule, and a development-only default used
when configuration was absent satisfied it on that reading while
violating the first. The reading that makes the status mean something
is in `§10.40`, which this amendment follows rather than precedes —
a status set against unamended text is the ambiguity that entry is
about.
*Source*: project convention. *Status*: **Implemented** (0.53.0 round
2) — see the closing amendment below; previously **Divergent**, half
closed, with the half that was left the documented path.
`crates/peisear-web/src/config.rs`'s literal fallback **is** deleted:
`JWT_SECRET` unset now generates 32 random bytes, persists them beside
the resolved database path, and fails loudly rather than falling back
on either a missing-and-unwritable or a damaged key file (`FIV-001`,
0.53.0). **But `.env.example` still ships an uncommented
`JWT_SECRET=change-me-to-a-long-random-string`**, `Config::from_env`
loads `.env` through `dotenvy`, and `README.md`,
`.github/CONTRIBUTING.md` and `docs/getting-started/configuration.md`
all instruct the reader to copy it — so the documented path sets the
variable to a published literal and the generated branch never runs.
See `§10.40`, reopened.

*Amended again (0.53.0), owner's ruling 2026-10-14* — **what remains
is not this requirement's subject.** A placeholder the user actively
copies and installs is a usability defect; the credential this entry
forbids was the literal used *silently* by a user who did nothing, and
that one is deleted. The entry is still `Divergent` only because the
product currently says nothing at all to a user who installs the
placeholder — not because a credential is in source. *Closing*:
`FIV-001` round 2's **startup refusal** — the placeholder is rejected
with a named remedy rather than used. The architect had downgraded this
to a warning over upgrade breakage; the owner restored it the same day,
*"Refuse is acceptable. You don't have to consider on migration now,
for there is no production use yet"*, which removes the only cost the
downgrade rested on. **Refusal is also what this requirement's own
reading needs**: a value refused is not a credential, only a value used
is. **Commenting the line out in `.env.example` ships with it or
neither ships** — a refusal against an uncommented example file makes
`cp .env.example .env` fail for every new user, which is `§10.40`'s
defect inverted rather than closed. Automated scanning remains advisory
and not yet wired.

*Amended again (0.53.0 round 2) — closed.* The owner applied the
one-line fix no tool here could, and went further: every variable in
`.env.example` is now commented out, each shown at its own built-in
default, so a copied file changes nothing and can never hand anyone a
setting they did not choose (`be9e2fa`) — `BIND_ADDR=0.0.0.0:3000` was
found still uncommented alongside `JWT_SECRET` and fixed in the same
commit. **Walked, not assumed**: `Env Example Walk` against `main`,
run [38974525616](https://github.com/nabbisen/peisear/actions/runs/38974525616) —
`RESULT: started`, bound `127.0.0.1:3000`, printed `→
http://localhost:3000`. The documented `cp .env.example .env` path now
reaches a working instance; the refusal this entry's own closing
clause named stays in the code, protecting anyone who later
uncomments the line and types the placeholder back in by hand.
Automated scanning remains advisory and not yet wired.

*Amended (0.54.0, `DIA-003`) — automated scanning now wired.*
`docs_scan`'s rule 7 compares every uncommented `KEY=value` in
`.env.example` against its own source of truth — `config.rs`'s literal
or table default for most keys, `main.rs`'s `RUST_LOG` fallback,
`peisear-notify`'s `SMTP_PORT` default — and fails on any disagreement,
any key it does not recognise, or `JWT_SECRET` uncommented at all
(which has no default to compare against; the correct state is unset).
This is a standing `cargo test` guard, not the one-off
`workflow_dispatch` walk `§10.40` closed on — a future hand-edit that
reintroduces an uncommented secret or a stale default now fails the
suite rather than waiting for the next owner-driven walk. *Priority*: P0.

**NFR-SEC-005 — No `unsafe` code**
Project code MUST NOT use `unsafe`. Any future use requires explicit
review and recorded justification.
*Source*: decision `DEC-010`. *Status*: Implemented. *Priority*: P1.

**NFR-SEC-006 — Vetted cryptographic dependencies**
Authentication and cryptographic primitives MUST come from maintained
upstream crates rather than bespoke implementations.
*Source*: `KICK §2.1`. *Status*: Implemented. *Priority*: P0.

**NFR-SEC-007 — Dependency review**
New dependencies SHOULD be reviewed for licence, maintenance status, and
security posture. `Cargo.lock` MUST be committed.
*Source*: project convention. *Status*: Implemented. *Priority*: P2.

**NFR-SEC-008 — No credential in `argv` in a documented procedure**
No procedure documented for operators MAY place a password, token, or a
URL containing one, in a command's arguments. Credentials MUST be
supplied through the environment or a mode-restricted file.
*Rationale*: `argv` is readable by other local users; the specification
said nothing about this — `argv`, `process list` and `process table`
appeared on 0 lines of this document before this entry — while
`backup.md` itself already explained the hazard, in one section while
walking into it in another.
*Source*: `RFC 032`, accepted 2026-12-08 by the owner.
*Status*: **Implemented** — `BAK-001`, series `076`. `backup.md`'s
PostgreSQL section now builds a password-stripped connection string
and supplies the password through `PGPASSWORD`, the same property its
MariaDB section already had; the credential's absence from `argv` was
confirmed directly via `strace -e trace=execve` against a real
`postgres:17` server, for both the dump and the restore commands, not
inferred from reading the script. *`BAK-003`, same series*: the parse
that strips the password is proved against **two** `DATABASE_URL`
shapes, not one — a password-bearing URL, whose credential must stay
out of `argv`, and a URL with **no** password, where the procedure
must leave the environment alone rather than export the username as
`PGPASSWORD` and override a credential (`.pgpass`, peer auth) that
already worked. Each shape has its own CI step against a real server;
the password-less one asserts on the environment rather than on
`argv`, because for that shape `argv` is clean either way.
*Priority*: P2.

**NFR-SEC-009 — Secrets are not printable**
A type that holds a credential in plaintext, or a hash of one, MUST NOT
expose it through `Debug` or `Display`. Where such a type is printable
at all, the implementation MUST be written by hand and MUST print a
redaction marker in place of the value.
*Source*: `RFC 037`. *Status*: **Implemented** — `RED-001` hand-wrote a
redacting `Debug` for `Config` (`jwt_secret`), `SmtpConfig` (`password`),
`User` (`password_hash`), `RegisterForm` and `LoginForm` (`password`
each); `RED-004` closed the fifth type the architect's own enumeration
had missed, `ChangePasswordForm` (`current_password`, `new_password`,
`confirm_password`, all three) — and `secret_debug_scan` (`RED-002`)
now asserts, over the whole real tree, that no sixth exists:
`secret_debug_scan::tests::the_real_tree_has_no_violations`. Six tests
assert the redaction itself, one per type, named rather than left to
"at least one automated test" alone: `peisear-web`'s
`config::tests::debug_never_prints_the_jwt_secret_or_the_dsn_password`,
`handlers::auth::redaction_tests::register_form_debug_redacts_the_password`,
`handlers::auth::redaction_tests::login_form_debug_redacts_the_password`,
and `handlers::settings::redaction_tests::change_password_form_debug_redacts_all_three_fields`;
`peisear-notify`'s `config::tests::smtp_config_debug_redacts_the_password`;
and `peisear-core`'s `tests::users_debug_redacts_the_hash`.
*Priority*: P1.

### 5.6 Performance and scale — `NFR-PERF`

**NFR-PERF-001 — Target scale**
The system MUST perform acceptably for teams of roughly 5–30 users on a
single node with SQLite. Horizontal scaling is out of scope.
*Source*: `SPEC §1`, `KICK §1`. *Status*: Implemented. *Priority*: P1.

**NFR-PERF-002 — Server-rendered first paint**
Screens MUST be server-rendered so that first paint does not depend on
client-side hydration.
*Source*: `KICK §2.2`. *Status*: Implemented. *Priority*: P1.

**NFR-PERF-003 — Query support for hierarchy and status**
Frequent access paths — top-level issues by project and status, children
of a parent — MUST be index-supported.
*Source*: migration `0015` design. *Status*: Implemented (partial
indices). *Amendment (0.40.0, `PERF-002`)*: "index-supported" holds, but **which index
depends on whether the install has statistics.** On the linked SQLite (3.46.0),
a **fresh** database uses the partial `idx_issues_top_level` for the top-level
issue query; once `PRAGMA optimize` has written sampled statistics — which
`PERF-002` made happen on connection close — the planner prefers
`idx_issues_project`, and the read is no slower (paired 3.35 → 2.80 ms). **So
the partial index is not what a used install ends up using for that read.**
A related fact worth stating beside it: **without statistics, which plan ships
depends on which SQLite is linked** — 3.53.4 makes the opposite choice on the
same database — so a `libsqlite3-sys` bump can change plans with no change in
this repository. That is the second reason `PERF-002` exists, after the
WIP-violators query.
*Priority*: P2.

**NFR-PERF-004 — Analysis is not on the default path**
Expensive analysis MUST be disabled or simplified by default, and
computed on demand.
*Source*: `BRIEF §8`. *Status*: Implemented. *Priority*: P1.

### 5.7 Maintainability — `NFR-MNT`

**NFR-MNT-001 — Pure, testable computation**
Metric computation MUST be implemented as pure functions in the domain
crate, free of database dependencies.
*Source*: `BRIEF §3.1`, decision `DEC-001`. *Status*: Implemented.
*Priority*: P1.

**NFR-MNT-002 — Crate boundaries**
The workspace MUST separate domain computation, storage, authentication,
notification, and web presentation.
*Source*: decision `DEC-001`. *Status*: Implemented — each of the five
concerns above is its own crate.
*Amended (0.52.0) — the count is removed rather than corrected.* This
read *"Implemented (six crates)"* and there have been **seven** since
`peisear-i18n` landed; three other places in this document say seven,
so the document contradicted itself. **The number is not this entry's
to carry**: the crate set's membership and its count are already
guarded against `crates/` itself, by `docs_scan` rules 1 and 1b, in the
three documents that enumerate them — and `DOC-001` corrected exactly
this omission in those three at `0.51.0` while this copy, which no rule
reads, went on saying six. A fourth copy would need a fourth guard; a
fact stated once needs none.
*Priority*: P2.

**NFR-MNT-003 — Module layout**
Rust 2018+ module style MUST be used (`foo.rs` beside `foo/`); `mod.rs`
MUST NOT be introduced.
*Source*: project convention. *Status*: Implemented. *Priority*: P3.

**NFR-MNT-004 — File size discipline**
A source file exceeding 300 effective lines SHOULD be considered for
splitting; exceeding 500 effective lines, strongly so.
*Source*: project convention. *Status*: Partial — **re-measured at the 0.78.0
cut, 2026-12-10**: of **137** `src` files, **19 exceed 500 effective lines**
(largest `message.rs`, **2,262**) and **18** more exceed 300. *Priority*: P3.
*Was: re-measured at the 0.73.0 cut, 2026-12-02 — 132 files, 16 over 500,
largest 2,258, 18 more over 300. Was: re-measured 0.46.0 — 86 files, 11 over
500, largest 2,106, 11 more over 300. Was: measured 0.40.0 (`REQ-001`) — 85
files, 10 over 500, largest 2,088, 11 more over 300.*

**The 0.78.0 re-measurement reverses the direction the 0.73.0 note argued
this entry's `P3` from, and that is the finding.** That note rested the
priority explicitly on a proportion rather than on the raw counts —
*"this is the measurement that decides the priority"* — and reported the
share over 500 effective lines **improving**, `12.8% → 12.1%`. Five
releases on it is **13.9%** (19/137), and the share over 300 is
**27.0%** (37/137) against that note's `25.8%`. So the stricter
threshold moved **+1.8 points the wrong way**, not a fifth of a point the
right way.
**This release is not the cause, and saying so is part of the
measurement.** The same instrument on the `0.77.0` tree returns
**137 files, 19 over 500, 37 over 300, 27.0% and 13.9%** — identical to
`0.78.0` on every figure. `0.78.0` added no `src` file and removed none
(every `crates/*/src` change in it is a modification), pushed no file
across 500, and moved only `message.rs`, by four effective lines, for
two new message keys. **The three files that crossed 500 did so in the
`0.74.0`–`0.77.0` window**: `dialect/mariadb_tests.rs`, `dialect.rs` and
`spec_scan/tests.rs`, and none dropped back below. Four cuts' sweeps did
not look, which is why the figures were five releases stale rather than
one.
**`P3` is nevertheless kept, on the restated basis**: +1.8 points at the
stricter threshold across five releases, on a tree that grew 4% by file
count, is drift rather than deterioration, and all three crossings are
*test* files plus the one dialect module the two of them test. **What is
retired is the 0.73.0 note's conclusion, not its method** — the method
found this, by being re-run.
*The instrument was validated before the comparison was made, not after.*
The 0.78.0 measurement was first run against the `0.73.0` tree (from
`git archive`, this tree untouched) and reproduced that note's figures
**exactly** — 132, 16, 18, 2,258, 25.8%, 12.1% — so the delta above is a
change in the tree and not a change in how it was counted. That check
exists because the trap recorded immediately below cost a
re-measurement once already.
**The 0.73.0 note follows, in its own words and superseded on its
conclusion by the block above.** Its figures and its reasoning are left
unedited, because the block above is an argument *with* it and editing it
would erase what that argument is against; its present tense is the
`0.73.0` cut's, not this one's.

**The 0.46.0 figures were 26 releases stale, and the claim they carried had to
be re-derived rather than repeated.** That note read *"the figure barely moved
in six releases, and that is the finding"*, and kept this entry at P3 **on the
strength of its own re-measurement rather than on the assumption that a
deferred item is getting worse** — which is the right instinct and the reason
the staleness was findable at all.
**In absolute terms it moved a great deal**: files 86 → 132, over 500 11 → 16,
over 300 in total 22 → 34, the largest 2,106 → 2,258.
**In the terms the requirement is actually about, it did not move at all** —
and this is the measurement that decides the priority rather than the raw
counts. The share of `src` files over 300 effective lines is **25.6% → 25.8%**
(22/86 → 34/132), and the share over 500 is **12.8% → 12.1%** (11/86 →
16/132). The tree grew by 46 files and the discipline held to within a fifth
of a percentage point, slightly improving at the stricter threshold. **So this
entry stays P3, now on a firmer basis than before**: not *the numbers barely
moved*, which is no longer true, but *the proportion they describe is flat
while the tree grew by 53%*.
*The counting trap this re-measurement nearly fell into, recorded as a
warning to the next one.* `ROADMAP.md`'s *Unscheduled work* carried these same
figures from 2026-11-28 and framed them as **"a 55% rise in the population the
requirement is about"**, which reads as deterioration. It is arithmetically
true and substantively misleading: the population rose, the ratio did not. A
requirement about *whether files are too long* is answered by a proportion,
and that row — the architect's own — stated the numerator's growth without the
denominator's.
*A measurement trap worth recording, because the architect fell into it before
re-measuring.* A raw `wc -l` over the same files gives **18** over 500, not
11 — this entry counts **effective** lines (non-blank, not comment-only), and
`§10.15`-adjacent files like `touch_target_scan.rs` are heavily commented.
Comparing a raw count to this entry's figure reads as drift from 10 to 18 and
is simply a different measurement. **The definition is part of the number.**

**NFR-MNT-005 — Test organisation**
Tests MUST be separated from implementation files. In-file `#[test]`
modules inside implementation source MUST NOT be used.
*Source*: project convention. *Status*: **Implemented** (`0.52.0`) —
**live count zero, measured**: every workspace `.rs` file under
`crates/*/src/` carrying a `#[test]`/`#[tokio::test]` function now
either declares `#[cfg(test)] mod tests;` and keeps the test functions
in a sibling `tests.rs`, or is itself wholly tests, named for its
subject rather than `tests.rs` (`peisear-core/src/notifications/
enumeration_guard.rs`, `peisear-web/src/components/me/
read_first_tests.rs`). The owner settled kind 2 on 2026-10-13: move
them. See `§10.37`, closed.
*Amended (0.52.0) — where a **guard** lives is not constrained by this
entry, and the inconsistency reported against it is declined.* `GRD-002`
raised that `peisear-i18n` keeps its guards in `crates/peisear-i18n/
tests/` while every other crate keeps them under `src/`, and recommended
preferring `src/` workspace-wide **because a `tests/` file only runs if
that crate's `DEC-007` block line omits `--lib`**. The architect agreed
in review and was wrong to: **that hazard is already closed
mechanically.** `dec_007_fs_scan` asserts every `crates/*/tests/*.rs`
has a line in the block that runs it, and `dec_007_ci_scan` asserts
every block line has a CI job — filesystem → block → CI, the composed
guarantee `§10.16` was reopened for. **Demonstrated, not reasoned**: a
test file planted at `crates/peisear-core/tests/` — a crate whose block
line carries `--lib` — fails that scan by name. A placement convention
would therefore buy nothing a guard does not already enforce, and would
cost a rule to maintain and a move to review. **Either location is
correct**; this entry's own rule (no `#[test]` inside an implementation
file) is what constrains, and it is satisfied both ways.
*Priority*: P2.

**NFR-MNT-006 — Tests validate specification, not code shape**
Test cases MUST derive from design specifications rather than mirroring
the implementation.
*Source*: project convention. *Status*: Implemented. *Priority*: P1.

**NFR-MNT-007 — Formatting and linting gates**
`cargo fmt --check` and `cargo clippy … -D warnings` MUST pass.
Formatting MUST run once after implementation completes, and the
formatted output MUST NOT then be hand-revised.
*Source*: `KICK §5.3`, project convention. *Status*: **Implemented
(0.20.0)** — and true for the first time. *Priority*: P1.
*Correction*: recorded `Implemented in CI` at 0.19.1. CI had **never
passed**: five runs, all failures, `fmt` and `clippy` red on every push
since the workflow was introduced, while all fourteen test and build jobs
passed throughout. 44 files had never been run through `cargo fmt` at all.
Cleared across DEV-006 (formatting), DEV-007 (`peisear-storage`, 21
findings), DEV-008 (`peisear-web`, 4) and DEV-005 item A (7 more unlocked
by the MSRV raise). See §10.9.
*Note*: "clippy clean" means clean modulo eight pre-existing
`#[allow(clippy::too_many_arguments)]` suppressions in `peisear-web` —
not that no function in the crate has too many arguments.

**NFR-MNT-008 — Error propagation**
`unwrap()` SHOULD be avoided in favour of propagated `Result` values.
*Source*: `KICK §5.3`. *Status*: Implemented. *Priority*: P2.

**NFR-MNT-009 — Decisions recorded with rationale**
Changelog entries MUST record why a change was made, not only what
changed.
*Source*: project convention. *Status*: Implemented. *Priority*: P2.

**NFR-MNT-010 — RFC lifecycle for significant change**
Significant changes MUST be specified in an RFC before implementation,
and the RFC MUST be retained after implementation as a rationale record.
*Source*: project convention; `rfcs/README.md`. *Status*: Implemented.
*Priority*: P2.

### 5.8 Release and packaging — `NFR-REL`

**NFR-REL-001 — Semantic versioning**
Releases MUST follow semantic versioning, with a single version shared
across the workspace.
*Source*: project convention. *Status*: Implemented. *Priority*: P1.

**NFR-REL-002 — Archive naming and layout**
Release archives MUST be named with the version suffix and MUST unpack
with files at the archive root, without an intermediate directory.
*Source*: project convention. *Status*: Implemented. *Priority*: P2.
*Amended (0.53.0, `FIV-005`)*: the archive's root MUST contain the
release binary **and nothing else** — no `static/` directory beside
it. `static/`'s eight files are embedded into the binary at compile
time (`§10.41`), so an archive that also carried a `static/` directory
would carry the same bytes twice, once inside the binary and once
beside it, for nothing any running instance reads.

*Amended (0.53.0, `FIV-002`)*: `.tar.gz` for the four Unix targets,
`.zip` for Windows — the requirement was silent on format, and this
is the near-universal convention for a Rust binary release (the same
choice ripgrep, fd and most of the ecosystem make), not a second
ambiguity being quietly resolved. **This entry's status now rests on
an extraction, not an assumption**: `.github/workflows/release.yml`'s
`workflow_dispatch` path, exercised against the `0.52.0` tag
2026-10-15, produced five archives (`x86_64-unknown-linux-gnu`,
`aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`,
`x86_64-apple-darwin`, `x86_64-pc-windows-msvc`), each downloaded and
extracted: one file at the archive root in every case (`peisear` or
`peisear.exe`), named with the `0.52.0` version suffix, no
intermediate directory. The `x86_64-unknown-linux-gnu` binary was also
run directly (this machine's own architecture) and answered `GET
/health` with `200`. **Still unexercised**: the `release: published`
upload path itself — `gh release upload`, gated on that event, cannot
fire without a real Release, and this round does not cut one. What
would show it working: the next real 0.53.0 (or later) Release, its
own Actions run for this workflow showing the `Attach to Release` step
green, and the five assets visible on the Release page afterward.

**NFR-REL-003 — Release cadence**
Releases MUST be cut at logical boundaries — a resolved RFC, a completed
theme, or a finished compliance pass — rather than per work session. A
release MAY span multiple sessions.
*Source*: project convention. *Status*: Implemented. *Priority*: P2.

**NFR-REL-004 — Gate evidence before release**
Formatting, linting, and the full test suite MUST pass before a release
is cut.
*Source*: project convention. *Status*: **Implemented (0.84.0)** — §9.4
no longer carries a limit for this entry to rest on. *Priority*: P1.
*Status re-read at the 0.78.0 cut, 2026-12-10 (pass 3, rule (e)): still
`Partial`, and now resting on **one** of `§9.4`'s two limits rather than
two.* That section's first limit — no browser tooling, naming
`FR-DM-004` and `FR-DM-002` — is false, and both requirements it names
read `Implemented`; `§9.4` records the measurement. The limit that
survives is the second, and it is wider than `§9.4` had it: the suite
passes **single-threaded**, on every run line in
`.github/workflows/test.yml` that carries `--test-threads=1` — a count
derived from that file, not fixed here, since a number written into this
exact sentence is what went stale before (**41**, stated 2026-12-10,
confirmed drifted to **45** by `PIN-001`, 2026-12-24 — `§10.25` was
corrected for the same thing in `0.79.0`) — so *"the full test suite MUST
pass"* is satisfied by a run whose concurrency is pinned, and a
developer running `cargo test` without `--test-threads=1` does not
reproduce it. **`PIN-001` (2026-12-24) measured which of those lines the
pin actually buys**: unpinned and clean at 20 runs each — the `smoke`
flake `FIX-004` round 3 had just closed included — for every default-
feature `peisear-web`/`peisear-notify` line and for both cross-backend
`peisear-web`-integration-target loops (postgres, mariadb). The two
lines that do fail unpinned, reproducibly, are `peisear-storage`'s own
`--lib` run under each of `postgres`/`mariadb` — not from the test
harness's own concurrency, but because `dialect::postgres_tests` and
`dialect::mariadb_tests` share one physical database across every test
in the module and insert fixed row IDs, so parallel tests in that one
module collide on a unique-constraint. **Deliberately not closed at this
cut on the architect's own reading**: whether a pinned-concurrency run
satisfies a **P1** clause in full is this entry's open question, not a
measurement, and the cut is the wrong moment to answer it by fiat.
*Carried, with the false half of its basis removed.*
*Closed at the 0.84.0 cut, 2026-12-24 — and the sentence above is right that
a cut is the wrong moment to answer this **by fiat**, which is why it was
left open for six releases and is now answered on a measurement instead.*
**The other half of the basis was false too.** `§9.4`'s second limit named a
mechanism `QA-001` removed on 2026-08-12 and a trap for a command
`.github/CONTRIBUTING.md` forbids in bold; both are measured and struck
there. **With no limit left, the question becomes whether a pinned run
narrows what this gate witnesses — and `PIN-001` measured that it does
not**: 39 targets at 20 unpinned runs each, 780 runs, 0 failures, 0
pool-acquire timeouts. The only 2 of 45 lines that need the pin need it
because two `peisear-storage` test modules share one physical database and
collide on hand-written primary keys — **a fixture's isolation gap, carrying
its own *Unscheduled work* row and a named fix, not a product defect the pin
conceals.** The clause requires formatting, linting and the full test suite
to pass before a release is cut; all three pass at every cut with captured
logs, and **concurrency is not in the clause**. Read against its own text
rather than against an interpretation imported from a limit that no longer
holds, it is met, and it takes the status vocabulary of its own sibling
`NFR-MNT-007`, the formatting-and-linting half of the same gate.
**What this status does not claim**: that the suite is green at any
concurrency — it is not, on those two lines; that every target is proved
parallel-safe — 20 runs is 20 runs, and the entry above says so; or that the
pin should be removed, which is a later release's question under its own RFC.

*That later release arrived — 0.86.0, 2026-12-29, `RFC 048 §5.3`, `PIN-002`.*
**The pin is gone**, from all 47 command lines in `.github/workflows/test.yml`
and both in `.github/CONTRIBUTING.md`, so three statements in this entry are
now historical rather than current, and are corrected here rather than
rewritten above. **One of them inverts.** *"A developer running `cargo test`
without `--test-threads=1` does not reproduce it"* was true when written and
is now backwards: CI no longer pins, so an **unpinned** run is the one that
reproduces the gate. The count *"derived from that file"* is **zero** — the
sentence deliberately fixed no number, which is why it drifted into falsity
without ever stating a wrong one. And *"the suite is green at any concurrency
— it is not, on those two lines"* no longer holds: `OWN-001` moved both
`dialect` modules onto `pool::connect_isolated_test_database()`, removing the
shared database and the hand-written primary keys that collided, and
`PIN-002` then measured **both lines green unpinned, twice consecutively on
both backends against a server that was not recreated, with a zero
`1062`/`1213`/`23505` census and zero leaked databases**. The fixture gap
this entry correctly refused to call a product defect was closed as a
fixture, not papered over. **What is still not claimed**: that every target
is proved parallel-safe — `PIN-001`'s 39 targets at 20 unpinned runs each is
still 20 runs each, and a cost figure for the removal exists for exactly one
step (`peisear-storage --features postgres --lib`, pinned 12s against
unpinned 4s, both arms inside one CI job with the order flipped between two
pairs), not for the documented block as a whole. *`§10`'s own note at the
`0.21.0`-era entry — "every integration target runs in its own job with
`--test-threads=1`, so CI has no concurrency to expose" — reads in the
present tense and is historical for the same reason; it is left as the record
of why that defect escaped CI at the time.*

**NFR-REL-005 — Reproducibility**
The release procedure SHOULD be reproducible and verifiable.
*Source*: derived. *Status*: Not defined. *Priority*: P2.

**NFR-REL-006 — Required project files**
The repository MUST contain `LICENSE`, `NOTICE`, `TERMS_OF_USE.md`,
`ROADMAP.md`, `CHANGELOG.md`, and CI configuration. Licence text MUST
NOT be reproduced in `README.md`.
*Source*: project convention. *Status*: Implemented. *Priority*: P2.
*What this requires and what it deliberately does not — 0.48.0.* It requires
the repository to **contain** these files. **A stale file satisfies it**, and
one did: `ROADMAP.md` asserted that its *current plan* was a release sequence
ending at `0.27.0` while `0.47.0` shipped — **twenty minor versions** past the
part the document itself labelled current. `ROADMAP-001` retired those
sections in place and added an **Unscheduled work** table for quality gaps on
shipped work, which neither `§10.x` (defect classes) nor `§11` (deferred
features) covers.
**A currency `MUST` was considered and declined.** The dev team's reason is
the one that generalises: *a second, differently shaped freshness obligation
on a second document duplicates the specification sweep rather than extending
it* — and the sweep already re-reads every requirement each release.
**Recorded so nobody later closes this gap by adding an unmeasurable
clause.**

**NFR-REL-007 — Documentation structure**
`README.md` MUST remain concise and follow the ordering: hero, overview,
why/when, quick start, features or design notes, links to full
documentation. **The quick start MUST offer at least one path that
reaches a running instance without a language toolchain, and any path
that needs one MUST say so in the line that introduces it.** Full documentation MUST live under `docs/`, organised by
reader persona, and MUST build as an mdbook site.
*Source*: project convention. *Status*: **Met at 0.41.0** (`DOCS-001`) —
`docs/book.toml`, `docs/SUMMARY.md`, and `.github/workflows/docs.yml`
deploying to Pages from `main` with a link check that fails the build.
*Priority*: P2.
*Amended (`QS-001`, 2026-11-01) — the quick start's contents, not only
its position.* **Raised by the owner, twice**: the Quick Start offered
two paths and both needed Rust, one also `git`, while
`docs/getting-started/install.md` had offered two toolchain-free paths
since `0.53.0` — a prebuilt binary and `docker run`. Seven releases of
the front door contradicting the install page, and **this entry is why
nothing caught it**: it governed the README's *ordering* and said
nothing about what the quick start must contain, so `DEC-028`'s
five-pass sweep had nothing to check, correctly, every release.
`FIV-004` wrote `install.md`'s three options and did not carry them to
the README; `§10.41` quoted this exact block as *"the instruction a
first-time reader is most likely to follow"* and closed on a different
defect inside the same four lines. The lapse is the architect's.
*Status* unmoved: the structural half was and remains `Met`, and the
new clause is met by the same commit that adds it.
**What enforces the new clause: nothing yet.** It is a property a
reader can check and a scan could check; `QS-002` is that scan, and
until it lands this clause is prose (`§10.36`'s standing question).
Said here so the clause is not read as implying a guard that does not
exist.
*Correction (0.41.0, `DOCS-001`) — this was recorded `Implemented` and neither
half of it was true.* It required documentation *"under `docs/src` in an
mdbook-compatible structure"*. Documentation lived under `docs/architecture/`,
`docs/operations/` and their siblings — **not `docs/src`** — and there was **no
`book.toml` and no `SUMMARY.md`**, so nothing was mdbook-anything. Only
*organised by reader persona* held. **The second false `Implemented` in three
releases**, after `FR-HLT-006`'s claimed-but-existing guard, and the direction
that costs most: nobody checks a requirement they believe is done.
*Amended, not merely corrected*: `DEC-057` chose to extend `docs/` in place
rather than move every page under `docs/src`, so that no existing file moves
and no inbound link breaks. The requirement now describes the shape that was
built and the obligation that matters — **it builds as a site** — rather than a
directory name. The fossil of the old wording is `docs/src/assets/`, which
holds the logo and is not the book's source.
*How it survived `REQ-001`*: that audit read the 26 entries whose status claims
incompleteness, plus a sweep of every acceptance citation. This entry says
`Implemented` and cites no acceptance target, so it sat among the 89 the sweep
said nothing about — **the limit `REQ-001` stated in its own words, producing
its first confirmed instance.**

**NFR-REL-009 — Released artefacts**
Every published GitHub Release MUST carry the five per-platform
archives, named and laid out per `NFR-REL-002`. **The check is the
artefact being there**, not a workflow existing that would produce it.
*Source*: `FIV-002`'s own escalation, 2026-10-15, raised by the round
rather than written by it. *Status*: **Implemented** — no Release has
ever carried one, and `0.53.0` is the first that can. **(superseded
below — written before the first Release existed; the governing line
is further down)** (`STAT-001`, `067`). *Why this
requirement exists rather than being folded into `NFR-REL-002`.* That
entry governs an archive's **shape if one exists**; it cannot be
violated by producing none. A Release published with all five matrix
jobs red would satisfy it completely. **This is `NFR-REL-008`'s own
precedent reused**: that entry was added at 0.41.0 because *"no
requirement governed the one artefact this project publishes without
authoring"*, and the gap here is the same shape — a published artefact
nothing requires to exist. *Closing*: the first Release whose own run
of `.github/workflows/release.yml` attaches five assets, verified by
reading the Release, not the workflow. **The upload path is
unexercised as of 0.53.0's preparation** (`workflow_dispatch` never
satisfies its `github.event_name == 'release'` guard), which is
precisely why this entry is `Divergent` rather than `Implemented` on
the strength of a green matrix. *Closed 2026-10-17 — the first real Release.* `DEC-056`'s four legs ran
against tag `0.53.0` (`bef4708`), the Release fired
`.github/workflows/release.yml` on `release: published` for the first time ever,
and the artefact is there: five archives attached to
https://github.com/nabbisen/peisear/releases/tag/0.53.0, each
version- and target-suffixed, flat, 7.7–9.0 MB
(`gh release view 0.53.0 --json assets`). **Verified by reading the
artefact, not the workflow**, which is what this entry's own check
requires. *Status*: **Implemented** (0.53.0) — *the mechanism, and
read the `0.58.1` note immediately below before citing this token:
the property lapsed at `0.58.0`, and that Release can never carry
five.*
*Note (0.58.1 candidate) — this requirement held for one release and
then did not.* `0.58.0`'s own Release carried four archives, not
five: the Windows walkthrough timed out before the upload/attach
steps could run, the exact cause `§10.49` closes. Closing this entry
once, at 0.53.0, did not make its own check a standing one — reading
the asset list is required at every Release, not only the first.
**Not reopened by this note**: the check this entry states is
unchanged and the defect is `§10.49`'s own, not a second instance of
this requirement's absence; the note exists so a reader of this entry
alone is not left believing the property has held continuously since
0.53.0. Re-verified by `0.58.1`'s own leg 8 — reading
`gh release view 0.58.1 --json assets`, not the workflow's exit code,
the same means this entry's own closing used — which this candidate
does not run; that is the architect's, after the owner approves the
cut.
*Re-verified 2026-10-29, at the cut.* `gh release view 0.58.1 --json
assets` returns **five** archives, each `state=uploaded`, one per
target in `install.md`'s own table — `x86_64-unknown-linux-gnu`,
`aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`,
`x86_64-apple-darwin` and `x86_64-pc-windows-msvc` (the `.zip`
`0.58.0` dropped), 7.7–9.1 MB. **Read from the asset list, not from
the workflow's conclusion**, which is this entry's own standing
check; the `Release` run's five jobs were also green, but that is not
what satisfies this requirement. The property holds at `0.53.0` and
`0.58.1` and does not hold at `0.58.0`, permanently.
*Priority*: P2.

**NFR-REL-010 — Published container image**
Every published GitHub Release MUST have a correspondingly-tagged image
on `ghcr.io`. **The check is the tag existing in the registry**, not a
workflow existing that would push it.
*Source*: `FIV-003`'s own escalation, 2026-10-15, raised by the round
rather than written by it — the same escalation `FIV-002` made that
became `NFR-REL-009`, and granted for the same reason. *Status*:
**Divergent** — no image has ever been published, and `0.53.0` is the
first Release that can publish one. **(superseded below — written
before the first Release existed; the governing line is further
down)** (`STAT-001`, `067`). *Why a second entry rather than
widening `NFR-REL-009`.* That entry is about archives attached to a
Release; this is about a tag in a different registry, pushed by a
different workflow, and either can be absent while the other is
present. One entry covering both would be satisfied by half of it.
*Closing*: the first Release whose own run of
`.github/workflows/image.yml` pushes a tag, verified by pulling it.
**The publish path is unexercised** — its `github.event_name ==
'release'` guard cannot fire from `workflow_dispatch`, the same
honest gap `NFR-REL-009` carries. *Closed 2026-10-17 — the first real Release.* `DEC-056`'s four legs ran
against tag `0.53.0` (`bef4708`), the Release fired
`.github/workflows/image.yml` on `release: published` for the first time ever,
and the artefact is there: `ghcr.io/nabbisen/peisear` lists
`["0.53.0","latest"]`, read anonymously from the registry's own
`/v2/.../tags/list`. **Verified by reading the
artefact, not the workflow**, which is what this entry's own check
requires. *Status*: **Implemented** (0.53.0).
*Priority*: P2.

*Re-verified 2026-11-25 (`IMG-001`), and a misreading corrected rather
than a status fixed.* **This entry already read `Implemented` — series
`067`'s own `README.md §1.2` and `IMG-001`'s own handoff both quoted
this entry's superseded opening sentence ("no image has ever been
published") as its current status, without reading to the same
paragraph's own later correction above.** `spec_scan`'s
`governing_status_token` (the entry's own *last* status line, not its
first — the exact rule this misreading ignored) already
resolved it to `Implemented`, and `rule_b_is_clean_on_the_real_tree`
already passed on the unmodified tree; `Appendix A`'s own `| Release |`
row's one `Divergent` entry is `NFR-REL-010`'s own escalation sibling
`NFR-REL-005` (*Reproducibility*, `Not defined`), not this one.
**Re-measured anyway, since a correct status is not evidence that
stops needing re-checking**: anonymous token, no credentials (the
property this entry asserts is *public* pullability, not that a
credentialed client can see it), `https://ghcr.io/v2/nabbisen/peisear/tags/list`
read twice, independently, moments apart — both reads return
`["0.53.0","latest","0.54.0","0.55.0","0.56.0","0.57.0","0.58.0","0.58.1","0.59.0","0.60.0","0.61.0","0.62.0","0.63.0","0.64.0","0.65.0","0.66.0","0.67.0","0.68.0"]`,
**not** the eight tags (`0.61.0` onward) `README.md §1.2` quoted.
Every manifest from `0.53.0` through `0.68.0` resolves `200` with the
registry's own OCI/Docker `Accept` headers. **No gap exists** between
the first publish and today: `image.yml`'s 24 runs (`git log`/`gh run
list`, cross-checked) show the workflow succeeding on `release:
published` for every tag from `0.53.0` onward, the file itself
unchanged since `FIV-003` (three commits, confirmed by `git log
--follow`), and every one of those tags is still live. The one real,
checkable shape change in the registry's own data — `0.53.0`–`0.60.0`
resolve a plain `docker.distribution.manifest.v2+json`; `0.61.0`
onward resolve an OCI image index wrapping the same single `amd64`
image plus a BuildKit provenance-attestation manifest
(`platform: unknown/unknown`) — is the hosted runner's own Docker/
BuildKit default changing provenance behaviour, external to this
unchanged workflow file, and affects neither pullability nor this
entry's own claim. **Where this was checked and found not to explain
the quoted narrower list**: the workflow source (unchanged), the run
history (matches the oldest-run date and count both documents already
cite), and the registry twice. Why the quoted command returned eight
tags rather than eighteen is not established by anything this round
could find; said plainly rather than guessed at.

**NFR-REL-011 — The documented install paths are exercised**
Every install path `docs/getting-started/install.md` offers MUST be
exercised end to end **by CI**, on the artefact that path actually
delivers — the archive extracted and run, the image pulled and run,
the installed binary run from outside the repository — each reaching
an authenticated session. **The check is a job doing it**, not a
person walking it before a release.
*Source*: the owner's own reading of `0.53.0`'s three install defects,
2026-10-15. *Status*: **Implemented** (`FIV-007`, 2026-10-17; **re-verified and amended
2026-12-08 at `0.77.0`, `MDB-010` — see the dated note at the end of this
entry**) — see
the closing amendment below; briefly **Partial**, corrected
2026-10-17 at `DEC-056` leg 3 (`§10.44`), before that: `image.yml` walks the container
path on every run (*"Walk it — register, create a project"*, then
volume persistence); `release.yml` builds and uploads five archives
and **never extracts one**; `cargo install` is covered only by a
unit-level asset test, not by running an installed binary.
*Why this is a requirement and not a release-cycle checklist item.*
It was first drafted as exit criterion 9 — *walk the documented start
before every tag* — and withdrawn before first use. **A property worth
guaranteeing is not a ritual someone performs**: a human walk varies,
degrades, and produces prose that cannot distinguish *nothing wrong*
from *nobody looked* (`§10.36`), which is the same argument `QA-001`
used to retire a repeated run in favour of `test_harness_scan`. The
property itself is not in doubt — **a reader following a written
instruction must reach a working instance**, which is the owner's own
*"UI/UX for users not to be confused or misunderstand"* applied to the
first thing anyone does.
*What it governs that its siblings do not.* `NFR-REL-009` and
`NFR-REL-010` require the artefacts to **exist**; `NFR-CMP-002`
requires the system to be self-hostable. **None of them requires the
documented instructions to work.** 0.53.0 found three defects in that
gap — an install that shipped no assets (`§10.41`), a documented copy
that installed a published placeholder (`§10.40`), and an
expected-output block naming an address the binary no longer binds —
each invisible to every gate because every gate tested the product
rather than the path a reader is told to take.
*Closing*: `release.yml` extracting its own archive and running it, as
`image.yml` already does for the image, and the same for an installed
binary — **in 0.53.0, with the release**.
*The deferral this entry carried for one day, and why it was wrong.*
It first read *"deliberately not in 0.53.0 — changing the release
workflow days before cutting a release is risk where the consequence
is highest."* **That caution was never measured.** This project's own
method removes it: every workflow change this release has been
exercised by `workflow_dispatch` against a real ref before it could
ever run on a Release — `FIV-002` did it three times, `FIV-003` three
times. A step proven by dispatch is not a step taken on faith at the
tag. **And the release whose subject is the install paths should not
ship with its own install paths half-guarded**; deferring the guard to
the next release would leave 0.53.0 relying for one cycle on exactly
the human walk this entry exists to replace.
*Amended (0.53.0) — both missing jobs built and proven by
`workflow_dispatch` against a real ref, not taken on faith at the tag.*
`release.yml`'s own matrix gained a *"Walk it"* step, one per target,
right after packaging: the archive the job just built is extracted
into a scratch directory and the binary run from it to a register →
authenticated-`/projects` round trip, the same shape `image.yml`
already used. Run against `main`
([38755896213](https://github.com/nabbisen/peisear/actions/runs/38755896213)):
all five targets — `x86_64-unknown-linux-gnu`,
`aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`,
`x86_64-apple-darwin`, `x86_64-pc-windows-msvc` — answered `register:
303` (the Windows step follows the redirect rather than asserting the
status directly, `-MaximumRedirection 0` throws instead of returning
it on `pwsh` 7's `Invoke-WebRequest`, measured against a first, failing
dispatch) and `authenticated /projects: 200`. A second job,
`test-install-walk`, was added to `test.yml`: `cargo install --path
crates/peisear --root` a scratch directory, then the installed binary
run from `$RUNNER_TEMP` — outside the checkout — to the same register
→ authenticated round trip. Run on `main`
([38755897465](https://github.com/nabbisen/peisear/actions/runs/38755897465)):
`register: 303`, `authenticated /projects: 200`. **`image.yml`'s own
walk was already running on every build**, so all three documented
paths are now each exercised by a job, on every push, pull request and
release build, not by a person walking them before a tag.

*Note (0.53.0 round 2) — the build-from-source / contributor path is
deliberately not folded in here.* `REL-0.53.0`'s review asked whether
`NFR-REL-011` should widen to cover it, since
`.github/workflows/env-example-walk.yml` now walks exactly that path
too. **No.** This entry's own text names the paths
`docs/getting-started/install.md` offers — a newcomer with no Rust and
no prior setup — and build-from-source is a different document, for a
different reader, who already has a toolchain and is choosing to
build rather than install. Widening the requirement's own scope to
absorb a fourth, differently-audienced path mid-cleanup is the kind of
decision this project reserves for a round that proposes it on
purpose, not one that inherits it from a workflow that happens to now
assert on it. The walk stands on its own merit as a regression guard
for the contributor path; it does not need this entry's authority to
justify existing.
*Corrected 2026-10-17 — the `cargo install` job tests a near-miss.*
This entry requires each path to be exercised **on the artefact that
path actually delivers**. `install.md`'s Option C is
`cargo install peisear`, which resolves `peisear-web` from crates.io;
the CI job runs `cargo install --path crates/peisear`, which has the
whole workspace beside it. The difference is not academic: the
crates.io form **does not build at all** at 0.53.0 (`§10.44`), and the
job was green throughout. **Two of three paths are genuinely
exercised** — the archive and the image are built and run as a reader
receives them. Option C is not, and this entry said `Partial` until it
was.

*Closing amendment (`FIV-007`, 2026-10-17).* `static/` moved inside
`crates/peisear-web/`, the crate that embeds it (`§10.44`'s own
remedy), and `cargo publish --workspace --dry-run` was added as a CI
job in `test.yml` — the one command that builds every crate from its
own package rather than from the workspace, which is what `--path`
could never do before publication and `cargo install peisear` could
never do before the version exists on crates.io. **This is not the
same claim Option C's own job makes** — it does not run the installed
binary, it proves the binary *can be built at all* from what
`cargo publish` would actually upload, which is the specific thing
that was false. Reproduced directly before trusting it: an isolated
worktree of the pre-fix commit (`aed04b8`) hit the exact original
error (`"…/package/peisear-web-0.53.0/../../static" is not a
directory`); the fixed tree does not. Run for real on `main`
([39008240205](https://github.com/nabbisen/peisear/actions/runs/39008240205)):
all seven crates `Verifying`, all seven `aborting upload due to dry
run` — cold, roughly 4.5 minutes, cached (`Swatinem/rust-cache`) on
every run after. **All three install paths are now genuinely
exercised**: the archive and image jobs run the artefact a reader
receives; `cargo install --path` plus this dry run together cover
`cargo install peisear`'s two halves — resolving from crates.io
(this job) and running the result (that job) — since the former
cannot be tested pre-publication any other way and the latter already
was. Re-run after the move, against the same commit:
`release.yml`'s five targets
([39008241938](https://github.com/nabbisen/peisear/actions/runs/39008241938))
and `image.yml`'s walk
([39008243647](https://github.com/nabbisen/peisear/actions/runs/39008243647))
both still answer `register: 303` / `authenticated /projects: 200` —
moving `static/` broke nothing else.

*Amendment (`SUP-003`, 0.59.0) — a fourth path, reached by a fourth
command on the artefact it actually is.* `docs/getting-started/install.md`
documents a second shape of `cargo install`: `--no-default-features
--features postgres`, the only install path that reaches PostgreSQL
(`RFC 021` §4 condition (1), unblocked by `SUP-002` proving the suite
first). **Status unchanged, Implemented** — this is the same
requirement applied to a path this document now offers, not a new
property: `test.yml`'s postgres job gained `cargo install --path
crates/peisear --no-default-features --features postgres` to a
scratch root, then the installed binary run from `$RUNNER_TEMP` —
outside the checkout, the same shape the SQLite install walk already
used — to a register → authenticated-`/projects` round trip against
the job's own real server. Run for real
([40993219816](https://github.com/nabbisen/peisear/actions/runs/40993219816),
job `peisear-web and peisear-storage (postgres feature, real
server)`): both new steps `success`, `register: 303`,
`authenticated /projects: 200`. **Not a fifth path and not a second
artefact set**: the archives and the container image are unchanged,
SQLite only — this amendment is Option C's own second command, walked
the same way Option C's first one already was.
*Priority*: P1.


**Amended `0.77.0`, 2026-12-08 (`MDB-010`).** This entry was **false for the
length of one unreleased release**, and the release candidate's own `DEC-028`
pass 2 is what found it. `MDB-002` (`7065be5`) added a fifth documented install
path — `cargo install peisear --no-default-features --features mariadb` — and
for eight commits nothing walked it: the other `--features mariadb` invocations
in CI are a `clippy` pass and two `cargo test` runs, none of which reach a
running instance, and neither the archives nor the container image carry that
backend. **Nothing in this entry's text was wrong. Its subject had changed**,
which is the failure mode that pass exists to catch, and the gap was the
architect's: `MDB-002` was accepted without it. `MDB-010` (`ddfd1a9`) closes it
with the fifth walk, modelled on `SUP-003`'s PostgreSQL walk and asserting the
same two things from the job's own log — `register: 303`, then
`authenticated /projects: 200` (CI run `48023151237`, 52 of 52 jobs,
`attempt=1`, read at step level). **The status does not move**, because no
release ever cut while it was false: `MDB-002` and `MDB-010` are both inside
`0.77.0`, and the cut was held until the second landed.
**All five paths this document's `install.md` offers are now walked**: the
archive extracted and run (`release.yml`, since `DEC-056` leg 3), the image
pulled and run (`image.yml`), and `cargo install` in each of its three feature
shapes — default, `postgres` (`SUP-003`), and `mariadb` (`MDB-010`).
*Bound, recorded rather than claimed closed*: every `cargo install` walk uses
`--path` against the tree under test, not the published crate, so none of them
exercises what an operator actually downloads. The published crate does declare
the `mariadb` feature from `0.75.0` (verified against the registry index on
2026-12-08), so the documented command resolves; that it resolves is a weaker
claim than that it builds and serves, and no check makes the stronger one.

**NFR-REL-008 — Published API documentation**
The seven published crates' API documentation MUST build with no
unresolved intra-doc links, and that MUST be enforced by an automated
gate that documents every workspace member in one run.
*Source*: `DOCS-002`. *Status*: **Met at 0.43.0** (`DOCS-002`) —
`.github/workflows/test.yml`'s `rustdoc-links` job runs
`cargo doc --workspace --no-deps --keep-going` under
`-D rustdoc::broken_intra_doc_links`, and the local command is documented
in `.github/CONTRIBUTING.md`'s pre-pull-request checklist beside
Formatting and Linting. *Priority*: P2.

*Why this requirement exists rather than being folded into `NFR-REL-007`.*
That requirement governs the mdbook site, which is prose we write for
readers we chose. This governs an artefact **nobody here writes and
nobody here was reading**: `docs.rs` builds these crates on publication,
so every unresolved link has been live in the API documentation of every
released version since it was introduced. `DOCS-002` found **ten**, two
of them functions renamed without the module documentation that names
them, and they had accumulated across the project's whole life because
`clippy --all-targets` does not check doc links and `cargo doc` was in no
gate. The requirement is phrased as *the published documentation builds
clean*, not *the links are correct*, because the first is checkable and
the second is a judgement.

**Two clauses carry the cost of the mistakes made finding this.**
*"in one run"* is `--keep-going`: without it `cargo doc` stops scheduling
crates at the first failure, and the architect's own first count was taken
from a run that aborted before reaching `peisear-web` — reported as nine
links when there were ten, and as 23 issues when 18 were distinct, three
of the 23 being per-crate summary lines. *"every workspace member"* is
why the gate cannot be a per-crate job. A gate whose scope is narrower
than the artefact it claims to cover reports clean about what it never
looked at, which is `§10.16`'s shape in a different artefact.

**`rustdoc::private_intra_doc_links` is deliberately not denied**, and
this is a decision rather than a deferral. Eight public doc comments
cross-reference private implementation detail — a SQL CTE constant,
private validation and parse helpers, the i18n `t` helper — for a reader
who is already in the source. None of the eight should become public API
to satisfy a lint, and denying it would make the build red on purpose.
The exemption is recorded in the job's own comment, where the lint is
configured, rather than in a review the repository does not contain.

**NFR-REL-012 — A running instance states its version**
A running peisear instance MUST state the release it is, and a delivered
peisear binary MUST state the release it is without being started as a
server.
*Source*: `RFC 026` §3, accepted by the owner 2026-12-01; reached by the
owner's question of 2026-11-30 — whether the new-user and installation
guides are kind and easy enough — rather than by a gate.
*Status*: **Implemented** (`VER-001`, 0.73.0) — the startup log line
carries `version` as its **first** field; `--version`/`-V` and
`--help`/`-h` print to stdout and return `ExitCode::SUCCESS` from the
top of `main`, ahead of the env filter, the subscriber,
`dotenvy::dotenv()` and `Config::from_env`, so neither can fail for a
reason unrelated to what it was asked; an unrecognised leading-`-`
argument is refused by name with `ExitCode::FAILURE`. The decision is
`cli_action`, a pure function in `crates/peisear/src/lib.rs`
(`NFR-MNT-001`), with `main` as the shell that performs it.
**Was Specified** (`RFC 026`, 2026-12-01), when none of it existed:
measured on a real binary 2026-11-30, `--version`, `--help`, `-V` and
`-h` each **bound a port and served**, printing nothing and never
exiting (exit 124 under a 6-second timeout, still serving, in all four
cases), with **0** argument-parsing sites and **0** uses of
`CARGO_PKG_VERSION` in the workspace.
*Acceptance*: the startup log line names the version; `--version` and
`--help` each print and exit `0` **without binding a port**; and an
unrecognised leading-`-` argument is **refused by name with a non-zero
exit rather than ignored**. **Checked by** `test.yml`'s `test-cli-flags`
job — Case 6 starts the real binary, waits for `/health` and requires
`starting peisear version=<v>` with the version derived from
`Cargo.toml`; Cases 1, 3 and 5 drive `--version`, `--help` and an
unrecognised argument and **poll port 3000 while the process is still
alive**; Case 7 passes a literal non-UTF-8 byte and requires a refusal
rather than a panic — and by the eight `cli_action` unit tests in
`crates/peisear/src/lib.rs`, which `DEC-007`'s existing bare
`cargo test -p peisear` line already runs.
*What each half of that evidence can and cannot show, recorded because
the first implementation of this very check got it wrong.* The unit
tests establish the **decision** — which arguments mean what, and that
the first recognised one wins — and can say nothing about whether `main`
performs it. Only the job can establish the *without binding a port*
clause, and **a foreground capture cannot**:
`out=$(timeout 6 peisear --version)` returns only once the process has
exited, so a `curl` afterwards finds the port free **even against a
binary that bound it for its entire run**. That is not hypothetical —
the first version of these cases did exactly this and passed against the
pre-`VER-001` binary; it was caught at review rather than by the runner.
The cases now background the process and poll while it is alive, which
fails against that binary (`bound=1`, exit 124) and passes against this
one. **And the log-line clause was asserted nowhere at all** until this
release's own `DEC-028` sweep asked what guarded each clause: grepping
the tree for the message `starting peisear` found one hit, `main.rs`
itself. Case 6 is that clause's first guard, and it was planted against
the pre-`VER-001` binary before being trusted.
*Widened at 0.74.0 (`LOG-001`), and the widening is the point of that
release.* **A field that the project's own runbook cannot find is not
*stated* to the reader this requirement exists for.** Measured on the
released `0.73.0` binary with stdout redirected to a file, **5** lines
carried `ESC` bytes and `grep -c 'version=0.73.0'` returned **0**:
`version` was wrapped in `ESC[3m…ESC[0m` and the `=` in
`ESC[2m…ESC[0m`, so the string `upgrade-runbook.md` names was never
contiguous. So the first clause now requires that the version be
**findable by the documented command** — `grep "version=<v>"` on a
redirected log, with **no filtering step** — and `with_ansi` keys on
`std::io::stdout().is_terminal()`, stdout being the stream the log is
on (measured: 6 lines to stdout, 0 to stderr). **Checked by Case 6
with its ANSI-stripping `sed` deleted**, which is the whole evidence:
the guard that previously had to erase the product's output before
reading it now reads it raw. **What no check covers, stated rather
than discovered**: the *other* branch — that output is still coloured
when a terminal **is** attached — was measured at review under a real
pty (**5** `ESC`-carrying lines, `test -t 1` confirming the stream)
and is guarded by nothing in CI. The asymmetry is deliberate and is
recorded in `ROADMAP.md`'s *Unscheduled work*: a regression to
colour-always fails Case 6, while a regression to plain-always costs a
convenience no instruction depends on.
*No new requirement number is spent, and no `§10.x` entry opens.* The
`MUST` above already required this; what widened is the acceptance, as
`NFR-A11Y-005`'s four widenings and `NFR-A11Y-010`'s two did before it.
*Priority*: P1.

*What it governs that its siblings do not.* `NFR-REL-001` requires
semantic versioning and one version across the workspace;
`NFR-REL-009` and `NFR-REL-010` require the artefacts to **exist**;
`NFR-REL-011` requires the documented install paths to **work**.
**None of them requires an artefact to say which release it is** — the
same shape of gap `NFR-REL-011` itself was written to close one level
up, where the artefacts existed and nothing required their instructions
to work. `§10.67` is the entry for what that gap has already cost.

*Why the acceptance names the log line first, and the flags second.*
The harm is `docs/operations/upgrade-runbook.md`'s own instruction —
*"CHANGELOG entries for each version you skip should be read"* — which
needs the version of the instance that is **running**, against
forward-only migrations and a rollback that loses writes. A flag reports
a binary somebody still has and remembered to ask; the log line records
every start of every instance without anyone remembering anything, and
the version otherwise survives only in the archive filename, discarded
at `tar xzf`. `RFC 026` §4.1.

*Why the third clause is not a nicety.* Today's defect is not only that
`--version` prints nothing: it is that the binary **silently starts a
server instead**, which is the worst available behaviour because it
looks like success. A fix that printed a version and still ignored
`--mistyped` would leave that behaviour in place, so the refusal is part
of the requirement rather than a courtesy on top of it. It is the shape
this product already uses where it refuses well — `peisear-storage`'s
`compile_error!` naming the correct feature combination, and `Config`
naming `JWT_SECRET` when a PostgreSQL URL has no filesystem path to
persist a generated key beside.

*Why not `/health`, recorded so it is not added later as an
improvement.* That route is anonymous — `image.yml`'s own walk curls it
with no cookie — and a version on an unauthenticated endpoint tells a
stranger which advisories to try against an instance they have only just
found. The operator who needs the version has the log line and the
binary. `RFC 026` §4.3.

**NFR-REL-013 — Every documented backup procedure is proved**
Every backup and restore procedure `backup.md` documents MUST be
exercised by CI against a real instance of the backend it describes.
*Rationale*: the exact shape of `NFR-REL-011` for install paths, which
exists because *"the check is a job doing it, not a person walking it
before a release."* The two existing backup proofs (PostgreSQL,
MariaDB) cited `CON-004` and a handoff section, so the practice had
precedent but no requirement — which is how the default backend, the
only one any released archive or container image builds against,
came to be the unproved one.
*Source*: `RFC 032`, accepted 2026-12-08 by the owner.
*Status*: **Partial** — `BAK-002`, series `076`. `test-backup-sqlite`
now exercises the SQLite "Online backup" and "Restore" sections (the
`.backup` command plus the key file's `cp`, round-tripped) and the
"Cold backup" section's own `cp -r` pair, against a real database
file. PostgreSQL's and MariaDB's own dump/restore procedures are
already exercised. **What this status does not claim**: the "Offsite
rotation" section's `rsync -a ... offsite:/backups/peisear/` line
names a placeholder remote host — proving it would require inventing
a real offsite target to prove nothing peisear-specific about, so it
stays unexercised; its own `.backup` call and `find -mtime +30
-delete` retention line are mechanically identical to pieces already
proved elsewhere in this job, but the line itself is not. This
requirement is not fully `Implemented` while that line exists
undocumented as an exception — stated here rather than silently
claimed closed.
*Priority*: P2.

### 5.9 Compatibility and portability — `NFR-CMP`

**NFR-CMP-001 — Rust edition and MSRV**
The project MUST target Rust edition 2024 and MUST declare a minimum
supported Rust version. The toolchain SHOULD be pinned in-repository, and
the declared MSRV MUST be exercised by an automated build.
*Source*: `KICK §7`; extended by `DEC-044`/`DEC-045`. *Status*:
**Implemented (0.20.0)** — MSRV `1.88.0`, `rust-toolchain.toml` pins
`1.97.1`, and a dedicated CI job builds the workspace at the MSRV.
*Priority*: P2.
*Decision (`DEC-044`/`DEC-045`)*: the toolchain pin and the declared MSRV
are two different numbers on purpose. The pin (`rust-toolchain.toml`)
reproduces exactly what CI builds against; the MSRV is the compatibility
floor the project advertises downstream (`DEC-047`: all seven crates
publish, so it is a public signal, not an internal choice) — and per
`DEC-045`, the MSRV is **a documentation fact, not a commitment that
blocks raising it**, which is why unlocking seven MSRV-gated clippy lints
was a side effect nobody had to schedule separately. The two drifting
apart unexercised is exactly the defect the correction below records.
*Correction*: the declared MSRV of `1.85` was **false** — the dependency
tree had drifted past it and 1.85 could not build the workspace at all.
Nothing had ever exercised the claim.

Two distinctions this requirement now carries deliberately:

- **The pinned toolchain and the MSRV are different things.** The pin
  (`1.97.1`) exists for determinism of `fmt` and `clippy`; the MSRV
  (`1.88.0`) is the floor for building from source. Pinning development to
  the MSRV would put every contributor on the oldest supported compiler.
- **The MSRV is set by the dependency tree, not chosen.** It drifts upward
  on `cargo update`. The CI job exists to surface that drift the day it
  happens rather than three months later, which is how the false claim
  survived. Per `DEC-045`, MSRV is a documentation fact rather than a
  compatibility commitment — but it is also a **tooling input**: raising it
  unlocked seven MSRV-gated clippy lints, which is not obvious in advance.

**NFR-CMP-002 — Self-hosted cross-platform operation**
The system MUST be self-hostable and MUST NOT depend on a specific
cloud provider.
*Source*: `KICK §7`. *Status*: **Implemented, and verified without network
egress** (`ASSET-001`, 0.32.0). *Priority*: P1.

*Amended (0.53.0, `FIV-003`)*: a container image is a second hosting
shape this entry now covers, checked against, not assumed to inherit
the bare binary's own verification automatically. **What carries
over**: the image embeds the identical binary `ASSET-001` already
verified egress-free (`static/` compiled in since `FIV-005`, SQLite
bundled, no CDN reachable or reached) — the container boundary adds no
new network dependency, since nothing about packaging a binary into an
image changes what that binary does at runtime. **What was and was not
tested here**: the image was built and walked with normal runner
network access, not with egress to the public internet specifically
blocked and re-measured the way `ASSET-001`'s own browser-level test
blocked the two CDNs. The claim above rests on the binary being
unchanged, not on a second, container-specific egress measurement —
named as the boundary of what this round checked, not folded into the
status as if it had been re-run.

*This status rested on an untested assumption until 2026-09-08.* Measured with
both CDNs blocked, the application rendered **unstyled**: `.btn` 44 px → 17 px,
the type falling back to Times New Roman, the account menu unable to collapse.
Every guarantee RFC 012 established was contingent on `cdn.jsdelivr.net` and
`cdn.tailwindcss.com` being reachable **by the end user's browser** — which a
self-hoster does not control and an air-gapped deployment does not have.

**Nothing was broken** — every link, form and flow worked; `DEC-021`'s posture
held and the no-CSS path was a working document. **The claim was simply never
checked**, and the requirement said Implemented.

`DEC-051` vendored both into `static/`. Verified across fourteen pages with both
CDNs blocked: identical rendering, three stylesheets, 44 px controls, no
overflow.

**NFR-CMP-003 — Single-file database (SQLite backend)**
On the SQLite backend, persistent state MUST reside in a single file.
Taken while peisear runs, a backup of that file MUST go through
SQLite's own `.backup` command; taken while it is stopped, a plain
file copy of it is correct. `docs/operations/backup.md` MUST state and
keep stating that distinction.
*Source*: `KICK §2.3`. *Status*: Implemented. *Priority*: P2.
*Amended (0.51.0)*: the previous wording — *"so that backup is a file
copy"* — was imprecise in exactly the direction `backup.md`'s own "The
wrong way" section warns against: a plain `cp` against the live file,
without coordinating with the running writer, produces an incomplete
snapshot (the main file without its WAL/SHM). `external-design.md §1.1`'s
own external-entities table ("Single file; backup is a file copy →
`NFR-CMP-003`") restated the same imprecision and is corrected
alongside this entry. `README.md` already said `.backup`, correctly,
and is unaffected.
*Amended (0.53.0) — the backup unit becomes the directory, not the
file* (`RFC 017` §4's own words). The database remains a single SQLite
file, and the `.backup`-while-running / plain-copy-while-stopped
distinction above is about that file and is unchanged. But `FIV-001`
adds a generated signing-key file (`jwt_secret`) beside it when
`JWT_SECRET` is not set explicitly, and the database and the key that
validates its sessions belong together: a restore of the database
without the key is not an error, but it invalidates every session that
existed at backup time. `docs/operations/backup.md`'s cold backup is
now a directory copy; its online backup is `.backup` for the database
plus a plain `cp` of the key file, which carries no live-coordination
requirement because it is written once and never modified after
generation.
*Amended (0.56.0) — scoped to the SQLite backend, and the sibling
question raised, not answered*: `RFC 018` P4 restates this entry's own
title and opening sentence as what the requirement has always actually
described — a property of the SQLite backend specifically — now that a
second backend (`CON-001`–`CON-003`, this release) has real code and a
real CI service behind it; everything required above is unchanged and
applies to the SQLite backend exactly as written. **What, if anything,
this entry requires of the PostgreSQL backend's persistent state is
not decided here.** PostgreSQL is not a supported configuration at
0.56.0 (`docs/operations/scaling.md`) — nothing runs against it outside
CI's own recreated-per-run service container, and a backup requirement
written for a configuration nobody operates would describe nothing
real. Proposed, for the owner to decide, not assumed: the day a
PostgreSQL install path is documented (`ROADMAP.md`'s P5), this entry
should gain a PostgreSQL clause reading *"the operator's own instance,
backed up by the operator's own means (`pg_dump`, WAL archiving, or a
managed provider's own snapshot), and `docs/operations/backup.md` MUST
say so"* — peisear coordinates nothing for a server it did not start
and does not own, the same posture `NFR-CMP-002`'s own self-hosting
requirement already takes toward the operating system underneath it.
Silence on PostgreSQL until P5 is deliberate, named here so it is
raised rather than rediscovered, not an oversight this entry already
has one of (`§10.34`'s own class).
*Opened at 0.56.0 — what this requires of the PostgreSQL backend —
and **closed at 0.59.0 by the owner's decision**, 2026-10-31.*
Scoping this entry to SQLite left `peisear`'s requirements silent
about persistent state on the other backend. Two shapes for closing
that silence were proposed, one day apart and never put side by side,
which is why the question survived four releases: the **clause** in
the 0.56.0 amendment above, and a **sibling entry** proposed to the
owner on 2026-10-21. The owner chose the sibling entry on the
architect's recommendation — `NFR-CMP-003` is titled for SQLite, so a
PostgreSQL clause inside it would contradict its own title, and the
sibling's text was the more complete of the two.
**`NFR-CMP-007 — Persistent state on the PostgreSQL backend` is that
entry**, and it governs the question this paragraph left open.
**The clause proposed in the 0.56.0 amendment above is withdrawn**,
named here so it is not later read as still owed: its substance lives
in `NFR-CMP-007`, in that entry's own words rather than as a second
copy here. Nothing about SQLite in this entry changes.
*Why it closed at 0.59.0 and not earlier.* The 0.56.0 amendment set
its own trigger — *"the day a PostgreSQL install path is
documented"* — and `SUP-003` documented one on 2026-10-30. Until
2026-10-31 this entry's own *"Silence on PostgreSQL until P5 is
deliberate"* had stopped being true of a live state, and `0.59.0`
would otherwise have shipped a supported configuration whose
persistent state no requirement governed.

**NFR-CMP-004 — Forward-only migrations**
Schema migrations MUST be forward-only and numbered sequentially. A
defective migration MUST be corrected by a further forward migration.
*Source*: implementation decision. *Status*: **Implemented
(0001–0024, three backends)** — re-derived 2026-12-04 (`REL-0.75.0`)
from the three directories themselves. **Numbered sequentially on each
backend, not jointly**, measured:

| Directory | Files | Numbers |
|---|---|---|
| `migrations/` (SQLite) | 23 | `0001`–`0022`, `0024` — **`0023` absent** |
| `migrations-postgres/` | 24 | `0001`–`0024` |
| `migrations-mariadb/` | 24 | `0001`–`0024` |

**What *"numbered sequentially"* requires, stated because SQLite's set
now has a gap and the word alone does not settle it.** It governs the
order migrations are applied in and forbids reusing or lowering a
number; it does not require the integer set to be contiguous. SQLite
skips `0023` because `0023_rowid_surrogate_for_ordering.sql` is a
backend-only migration — PostgreSQL's at `0.55.0`, MariaDB's at
`0.75.0`, for the same reason in both cases (neither engine exposes an
implicit `rowid`) and nothing for SQLite to apply. The requirement is
met on all three.

*Corrected again (`REL-0.75.0`): this read `(0001–0023)` with
`“SQLite… sequential through 0022, and PostgreSQL's… through 0023”`.
Both halves went stale at `0.71.0`, when `0024_session_generation.sql`
landed on every backend then current (`1372883`, 2026-11-26, tagged
`0.71.0` on 2026-11-27) — **four releases and four cuts ago**. This is
the second time this entry has drifted by the same mechanism: its own
note above records being corrected at `0.59.0` after stopping at
`0001–0015` “through eight further migrations.” A status that carries a
measured range is only as good as the cut that re-measures it, and
`REL-0.71.0` through `REL-0.74.0` did not.*
*Priority*: P1.

**NFR-CMP-005 — Additive schema evolution**
Existing tables SHOULD be extended with nullable columns rather than
restructured, so that existing rows remain valid without backfill.
*Source*: migration `0014` / `0015` practice. *Status*: Implemented.
*Priority*: P2.

**NFR-CMP-006 — Licence**
The project MUST be distributed under Apache-2.0, attributed to the
author.
*Source*: project convention. *Status*: Implemented. *Priority*: P1.

**NFR-CMP-007 — Persistent state on the PostgreSQL backend**
On the PostgreSQL backend, peisear MUST NOT require, configure or
coordinate any backup mechanism for a server it did not start and does
not own. `docs/operations/backup.md` MUST state that the operator's own
means — `pg_dump`/`pg_restore`, WAL archiving and point-in-time
recovery, or a managed provider's own snapshot mechanism — are the
backup path, and MUST state that the backup unit is the database
alone: no signing-key file is generated beside a PostgreSQL connection
string, so the directory-shaped unit `NFR-CMP-003`'s own 0.53.0
amendment introduced does not apply here.
*Source*: proposed to the owner 2026-10-21 (`NFR-CMP-003`'s own open
question at 0.56.0); **decided by the owner 2026-10-31**, at this
release's cut, in the sibling-entry shape rather than as a clause
inside `NFR-CMP-003`. *Status*: Implemented. *Priority*: P2.
*Added (0.59.0)* — **on the trigger `NFR-CMP-003` set for itself.**
That entry reserved this decision for the owner *"the day a PostgreSQL
install path is documented"*; `SUP-003` documented one on 2026-10-30,
and until this entry existed `0.59.0` would have shipped a supported
configuration whose persistent state no requirement governed, with
`docs/operations/backup.md` carrying a PostgreSQL section no
requirement required.
**Why a sibling entry and not a clause in `NFR-CMP-003`.** The owner's
decision, on the architect's recommendation: `NFR-CMP-003` is titled
*"Single-file database (SQLite backend)"* and was scoped to SQLite
deliberately at 0.56.0, so a PostgreSQL clause inside it would
contradict its own title — and one entry per backend, each titled for
what it governs, stops that entry growing a fifth amendment note. The
clause proposed there at 0.56.0 is **withdrawn by name** in that entry
rather than left to be rediscovered.
**The second sentence is stronger than the proposal's own wording, and
it was corrected against the code rather than copied.** The 2026-10-21
proposal said `backup.md` must state that *"no generated signing-key
file exists on this backend"*, which is true but understates what
happens: `config.rs`'s own `database_file_path` accepts only a
`sqlite://` URL, so on PostgreSQL an unset `JWT_SECRET` does not
silently skip key generation — **startup refuses, by name**: *"JWT_SECRET
is not set, and DATABASE_URL (…) has no filesystem path to persist a
generated signing key beside. Set JWT_SECRET explicitly."* So
`JWT_SECRET` is effectively mandatory on this backend, which is why
`docs/getting-started/install.md`'s own PostgreSQL command sets it
inline, and why the backup unit is the database alone rather than a
directory.
*Evidence*: `docs/operations/backup.md`'s own PostgreSQL section states
all three obligations today — the operator's own means and peisear
coordinating nothing for a server it does not own; the three named
techniques; and *"No generated signing-key file exists on this backend
to back up"* with the explicit-`JWT_SECRET` consequence. The entry is
therefore `Implemented` on arrival: the specification is catching up to
documentation that was already correct, which is the whole of what this
release's `RFC 021` was about one level down.
**Its own bound, stated rather than implied**: like `NFR-CMP-003`'s own
*"MUST state and keep stating"*, **nothing mechanical checks these
sentences.** They are obligations a reader can verify in a document a
reader can read, and `§10.36`'s standing question applies — if
`backup.md` lost them, no gate in this project would notice. Named here
so the absence of a check is a known bound and not an assumption.

**NFR-CMP-008 — Persistent state on the MariaDB backend**
On the MariaDB backend, peisear MUST NOT require, configure or
coordinate any backup mechanism for a server it did not start and does
not own. `docs/operations/backup.md` MUST state that the operator's own
means — `mariadb-dump`/`mariadb`, binary-log-based point-in-time
recovery, or a managed provider's own snapshot mechanism — are the
backup path, and MUST state that the backup unit is the database
alone: no signing-key file is generated beside a MariaDB connection
string, so the directory-shaped unit `NFR-CMP-003`'s own 0.53.0
amendment introduced does not apply here.
*Source*: `NFR-CMP-004`'s own `§6.5` amendment (`REL-0.75.0`) set this
entry's trigger, in the same words as `NFR-CMP-003`'s own 0.56.0
trigger for `NFR-CMP-007` — *"the day a documented install path
reaches MariaDB"*. `MDB-002` fired it on 2026-12-07; decided and opened by the
owner's 2026-12-07 re-authorization of the `0.77.0` ROADMAP row (not a
cut — `0.77.0` has not been cut), in the sibling-entry shape
`NFR-CMP-007` itself set as precedent. *Status*: Implemented.
*Priority*: P2.
*Added (0.77.0)* — **on the trigger `NFR-CMP-004` set for itself,
honoured rather than left standing.** `MDB-002`'s own amendment to
`NFR-CMP-004` (above) reported the trigger half-fired — a documented
install path, no sibling entry — by that unit's own explicit choice,
naming the question as the owner's to decide rather than resolving it
unilaterally. `MDB-009` is that decision: follow `NFR-CMP-007`'s own
precedent rather than diverge from it, on exactly its terms.
**Why a sibling entry and not a clause elsewhere.** `NFR-CMP-007`
itself already settled this question for the project — one entry per
backend, each titled for what it governs — at 0.59.0; this entry
follows that precedent rather than re-deriving it.
**The signing-key fact was already corrected against the code, by
`NFR-CMP-007`'s own review.** `config.rs`'s `database_file_path`
accepts only a `sqlite://` URL — true of `mysql://` the same way it is
true of `postgres://` — so an unset `JWT_SECRET` on MariaDB does not
silently skip key generation, it refuses startup by name, the same
message `NFR-CMP-007`'s entry quotes.
`docs/getting-started/install.md`'s own MariaDB command sets `JWT_SECRET` inline for the
same reason its PostgreSQL command does.
*Evidence*: `docs/operations/backup.md`'s own MariaDB section states
all three obligations — the operator's own means and peisear
coordinating nothing for a server it does not own; the three named
techniques; and *"No generated signing-key file exists on this backend
to back up"* with the explicit-`JWT_SECRET` consequence. The entry is
therefore `Implemented` on arrival, the same shape `NFR-CMP-007` itself
was.
**Its own bound, stated rather than implied, and narrower than it
looks.** `test.yml`'s new step (`MDB-009`, modeled on `CON-004`) proves
the *commands* `backup.md`'s MariaDB section names actually round-trip
against a real server — it does not prove the *prose* keeps stating
the three obligations above. That half of the bound is exactly
`NFR-CMP-007`'s own: **nothing mechanical checks the sentences
themselves.** If `backup.md` lost them while the commands stayed
correct, the new step would stay green and nothing in this project
would notice. Named here so the narrower, still-real bound is not
mistaken for the wider one the new step might appear to close.

---

## 6. Data requirements

### 6.1 Core entities

| Entity | Key attributes | Notable invariants |
|---|---|---|
| User | id, email, display name, password hash, timestamps | Email unique; hash never plaintext |
| Project | id, owner, name, description, optional team, timestamps | Personal (no team) or team-scoped |
| Issue | id, project, author, title, description, status, priority, position, effort?, assignee?, parent?, timestamps | One level of nesting; same-project parent |
| Team | id, name, slug, description?, timestamps | Slug unique |
| Team membership | team, user, role, joined, timestamps | Last admin protected |
| Sprint | id, team, name, goal?, start, end, status, timestamps | At most one active per team |
| Sprint–issue association | sprint, issue, assigned timestamp | Top-level issues only |
| User capacity | id, user, points, period start?, period end?, note?, timestamps | Periods must not overlap |
| Issue event | id, issue, project, actor?, kind, from, to, timestamp | Append-only |
| Metrics snapshot | project or user scope, computed values, timestamp | Enables trend recomputation |
| Notification | id, user, kind, severity, body, read state, timestamps | Recipient-only access |
| Issue comment | id, issue, author, body, created_at | Immutable (no `edited_at`); deletable by its author only, which removes the row entirely — no tombstone; cascades when its issue or author is deleted |

### 6.2 Event capture

`BRIEF §4.1` requires that indicators derive from recorded events. The
system MUST record: issue creation; status change; comment addition;
assignee change; completion; effort change; deadline change.
*Status*: Implemented for creation, status, assignee, effort, and
completion. **Comment addition is recorded — by the `issue_comments` row
itself** (migration `0026`, `RFC 034` `§5.1`), deliberately not
duplicated into this table: `RFC 034` `§3` found every production read
of `issue_events` filters one kind, and widening its `CHECK` would need
a rebuild this project has never done in a migration. The comment row
is the record; deleting a comment deletes the record of it. Deadline
change remains not yet applicable. **The clause naming why cited the
wrong entry**, corrected here (`RFC 034` `§7.2` amendment 2): it read
"no deadline attribute until `FR-CAL-003`", but `FR-CAL-003` has read
Implemented since 0.23.0 and deliberately supplies no deadline. The
right citation is **`§10.5`** — `RFC 002` dropping `due_date` from
`SPEC §38.1`'s four date columns — and that entry's own revisit
condition. A stale cross-reference, not a defect: nothing shipped
wrong; corrected now because this release rewrites the line anyway.

### 6.3 Recomputation

Aggregations MUST be recomputable from retained history rather than
depending solely on incrementally maintained totals.
*Source*: `BRIEF §3.3`. *Status*: Implemented via snapshot tables.

### 6.4 Retention

Audit-oriented logs MUST have a defined retention period, distinct from
operational-improvement history.
*Source*: `BRIEF §2.5`, `BRIEF §8`. *Status*: Not defined — proposed
default is 30 days for audit records and 90 days for issue events
(RFC 005). *Priority*: P2.
**User-written content is not an audit-oriented log and has no
retention period** (`RFC 034` `§4.3`, amendment 3): `issue_comments` is
outside this requirement's own subject. The P2 question above — this
requirement's own retention default — stays open and untouched; this
sentence narrows what the question governs, not when it is answered.

### 6.5 Migration inventory at this baseline

`0001` initial schema · `0002` issue effort · `0003` issue assignee ·
`0004` user capacity · `0005` personal limits · `0006` issue events ·
`0007` metrics snapshots · `0008` user metrics snapshots ·
`0009` user capacities · `0010` notifications · `0011` teams ·
`0012` sprints · `0013` user view states ·
`0014` `updated_at` columns and auto-bump triggers ·
`0015` sub-issue column, partial indices, and constraint triggers.

`0016` calendar planned-date columns (`FR-CAL-003`) — **applied at 0.23.0**.

*Corrected at 0.24.0*: an earlier version of this line also reserved `0017`
for the deferred email opt-in state (`FR-NTF-007`). **No such migration
exists or is needed.** RFC 003's first version proposed
`users.email_opt_in` / `email_opt_in_prompted_at`; its rewrite found both
facts already held by the `notification_preferences` global row, and
`FR-NTF-007` shipped at 0.24.0 with no schema change at all. `0017` is
unreserved and free.

The reservation was mine, and it survived in this document for four
releases after the design that needed it was discarded — which is the same
shape as the defects §10 records, in the register's own housekeeping.

*At 0.28.0*: **`0017_updated_at_single_authority.sql`** — the first migration
since `0016` at 0.23.0. Three triggers, on `issues`, `projects` and
`user_view_states`, giving `updated_at` one authority (`NFR-CONC-003`).

**Rollback is not forward-fix.** A downgrade to 0.27.0 **fails to start**:
`sqlx::migrate!` does not tolerate an applied migration absent from its
embedded list, and the binary migrates unconditionally. Recovery is a restore
from a pre-migration backup. The triggers themselves are harmless to the older
binary — `0014`'s `WHEN` clause keeps a trigger inert while application code
writes the column, which is what 0.27.0 does — so the obstacle is `sqlx`'s
bookkeeping, not the schema.

`0018` is the next free number.

*At 0.27.0*: **no migration.** None of 0.25.0, 0.26.0 or 0.27.0 touched
`crates/*/migrations`. `0016` remains the most recent, and `0017` remains
free. All three are forward-fix only, with no schema change to reverse.

`0015`'s `ON DELETE CASCADE` on `issues.parent_issue_id` is unchanged and was
**demonstrated** for the first time at 0.27.0 (`FR-SUB-009`). It had been
relied on since 0.19.1 and asserted by nothing — a schema guarantee the
application depended on, with `foreign_keys(true)` set on the pool and no test
proving either half.

*At 0.51.0*: **no migration, the second release running.** `0021`
(`STORE-001`/`SEC-001`/`REG-001`, 0.50.0) remains the most recent — the
first since `0020` in ten releases, per the 0.50.0 baseline row below.
This section's own entries stop short of `0018`–`0021`; backfilling
them is not this round's work.

*At 0.52.0*: **no migration, the third release running.** `0021`
remains the most recent, unchanged from the note above.

*At 0.59.0*: **brought current, and an asymmetry named for the first
time.** `0018`–`0021`'s own backfill, declined above as not that
round's work, stays declined — this note does not reach back past
`0022`. **`0022_trigger_error_codes.sql`** (`0.54.0`, `DIA-001`):
`RAISE` text matched by a bracketed code rather than the prose string,
on every backend — SQLite and PostgreSQL from `0.54.0`, MariaDB from
`0.75.0`, where the same five codes `PE001`–`PE005` are raised through
`SIGNAL SQLSTATE` instead. *Amended `REL-0.75.0`: this read “on both
backends”.* **`0023_rowid_surrogate_for_ordering.sql`**
(`0.55.0`, `PG-004`) **exists under `migrations-postgres/` and, since
`0.75.0` (`MDB-001`), `migrations-mariadb/` — not under `migrations/`,
nothing for SQLite to apply.** *Amended `REL-0.75.0`: this read
“exists only under `migrations-postgres/` — PostgreSQL only”, true
from `0.55.0` until MariaDB's own set landed. InnoDB exposes no
implicit `rowid` either, so MariaDB needs the same surrogate for the
same nine queries, by `AUTO_INCREMENT` rather than
`GENERATED ALWAYS AS IDENTITY`.* SQLite gives every
table an implicit `rowid`; nine production queries lean on it as a
same-second ordering tiebreak, and PostgreSQL has no equivalent of
its own, so this migration adds a real `GENERATED ALWAYS AS IDENTITY`
column named `rowid` to the nine tables those queries touch, and
MariaDB the same nine by `AUTO_INCREMENT` — the only migration this
project has shipped for some backends and not all of them, carried as a
named, reasoned exception in `migration_drift.rs`'s own `POSTGRES_ONLY`
and, since `0.75.0`, `MARIADB_ONLY` lists rather than as a gap the
drift guard would otherwise flag.

**Current counts, measured with `ls` on 2026-12-04, not carried forward
from any number above: 23 under `crates/peisear-storage/migrations/`
(SQLite), 24 under `migrations-postgres/`, 24 under
`migrations-mariadb/`.**

**A third backend exists at `0.75.0`, and it is not a supported
configuration.** `MDB-001` added `migrations-mariadb/`, a third
implementation of the dialect seam's six items, the eleven trigger rules
carrying `PE001`–`PE005` through `SIGNAL SQLSTATE`, and a
`test-mariadb-connection` CI job. **`RFC 021`'s four conditions for
*supported* are not met**, and the gap is not a documentation oversight:
condition (3) requires CI to exercise the backend *“on the same
population it exercises the default on”*, and MariaDB's job deliberately
runs `peisear-storage --lib` only — not the **38**-target `peisear-web`
conformance suite PostgreSQL has had since `0.56.0` (**`35` until `0.81.0`'s
own audit re-counted it with the mechanism CI itself uses**; this is body text
making a present-tense claim, so it is corrected rather than carried). Conditions (1),
(2) and (4) are unmet by the same decision: `RFC 028` `§6` excludes a
published artefact, a container tag and a getting-started path, so
nothing in the getting-started documentation reaches MariaDB and no
version range is declared for it.

**So no sibling entry opens here.** `NFR-CMP-007 — Persistent state on
the PostgreSQL backend` exists because `NFR-CMP-003` set itself a
trigger — *“the day a PostgreSQL install path is documented”* — and
`SUP-003` fired it at `0.59.0`, at which point `0.59.0` would otherwise
have shipped a supported configuration whose persistent state no
requirement governed. **MariaDB's own trigger is the same one and has
not fired.** The day a documented install path reaches MariaDB, this
register owes a `Persistent state on the MariaDB backend` entry on
exactly the terms `NFR-CMP-007` carries, and
`docs/operations/backup.md` owes the section that goes with it. Stated
here so a later cut inherits the trigger rather than rediscovering the
question.

*Amended `REL-0.75.0` on three counts.* This read “the one migration
… for one backend and not the other”, which two of three backends now
carry; and “Current counts: 22 … 23”, which **went stale at `0.71.0`**
when `0024_session_generation.sql` landed — the same drift, in the same
release, as `NFR-CMP-004`'s own range above, and missed by the same four
cuts. A sentence that says *“measured with `ls`, not carried forward”*
is a claim about the cut that wrote it, not a property the number keeps.

*Amended `MDB-002` (`0.77.0`).* `install.md` now documents a MariaDB
path — half of the trigger named above (*“the day a documented install
path reaches MariaDB”*) is now true. **Still no sibling entry opens
here.** `MDB-002`'s own handoff states directly that no operations
page is written in this unit, and the other half of the trigger —
`docs/operations/backup.md` gaining the section a `Persistent state on
the MariaDB backend` entry would govern — is that page. So this
amendment reports the state rather than resolving it: condition 1 of
`RFC 021` `§3` is now met for MariaDB, and the backup-page half of
`NFR-CMP-007`'s own precedent has not been pulled, by this unit's own
explicit choice, not an oversight. **This diverges from PostgreSQL's
own history**, where `SUP-003` documenting an install path and
`NFR-CMP-007` opening were the same event — named here rather than
silently reconciled one way or the other, since deciding whether
MariaDB's case should follow that precedent or not is not this unit's
call. No `NFR-CMP-0XX` ID is invented; per the register's own rule and
this unit's handoff alike, that is a later decision's to make, once an
operations page exists to govern.

*Amended `MDB-009` (`0.77.0`).* The question `MDB-002` named rather
than resolved is now answered: `NFR-CMP-007 — Persistent state on the
MariaDB backend` opens as `NFR-CMP-008` — not an invented ID, but the
one `NFR-CMP-007`'s own entry names as the next, per its own
precedent — and `docs/operations/backup.md` gains the `## MariaDB`
section that entry's obligations govern. **The trigger this note has
carried since `REL-0.75.0` has now fired and been honoured in the same
release**, closing the gap PostgreSQL's own history did not have.
Nothing about this note's own account of *why* no sibling entry opened
in `MDB-002`'s own unit changes — that choice was correct when made, and
remains so; what changes is that the later decision this note always
said was owed has now been made.

*At 0.79.0 (series `079`, `COM-001`, `RFC 034` `§5.1`).*
**`0026_issue_comments.sql`** — one table, `issue_comments`, the first
migration since `0024` to apply identically on all three backends, with
no `POSTGRES_ONLY`/`MARIADB_ONLY` entry needed. A composite
`(issue_id, created_at)` index carries `§5.2`'s own read order, one
query per issue page. **`migrations-mariadb/`'s one extra entry over
the other two** is `0025_update_of_fires_only_when_first.sql`, already
carried in `migration_drift.rs`'s own `MARIADB_ONLY` list before this
release and unrelated to this migration.

*Removed at 0.88.0*: this sentence previously stated the three
directories' absolute counts, re-measured with `ls`. The same move was
already made once before — this exact sentence read *"Current counts:
22 … 23"*, went stale for four releases and four cuts until 0.75.0
re-measured it to 23/24/24, and was wrong again by this release, now
that `0025`, `0026` and `0027` have landed. Re-measuring a third time
would only restate `ls` with no reader and a guaranteed next
expiry — the structural fact above is what a reader actually needs,
and `migration_drift.rs` already checks it by machine. No replacement
count is written here; run `ls crates/peisear-storage/migrations*/`
against each of the three directories for the current figure.

---

## 7. External interface requirements

### 7.1 URL and permission summary

Authoritative matrix: `GUI §6`. Summarised, with post-redesign paths:

| URL | Anonymous | Personal user | Team viewer | Team member | Team admin |
|---|---|---|---|---|---|
| `/`, `/login`, `/register` | View | Redirect | Redirect | Redirect | Redirect |
| `/today` (was `/me`) | No | Own only | Own only | Own only | Own only |
| `/today/calendar` | No | Own only | Own only | Own only | Own only |
| `/inbox` (was `/notifications`) | No | Own only | Own only | Own only | Own only |
| `/projects` | No | Accessible | Accessible | Accessible | Accessible |
| `/projects/{id}` | No | If accessible | Read | Read/write | Manage |
| `/projects/{id}/issues/{iid}` | No | If accessible | Read | Read/write | Manage |
| `/projects/{id}/issues/{iid}/edit` | No | If accessible | No | Yes | Yes |
| `/projects/{id}/issues/{iid}/status` | No | If accessible | No | Yes | Yes |
| `/projects/{id}/issues/{iid}/status/{board\|detail\|list}` | No | If accessible | No | Yes | Yes |
| `/projects/{id}/delete` **(GET confirms, POST deletes)** | No | Owner only | No | No | Manage |
| `/projects/{id}/issues/{iid}/delete` **(GET confirms, POST deletes)** | No | If accessible | No | Yes | Yes |
| `/teams/{slug}/sprints/{sid}/delete` **(GET confirms, POST deletes)** | No | Member only | No | No | Manage |
| `/projects/{id}/issues/{iid}/sub-issues/new` | No | If accessible | No | Yes | Yes |
| `/projects/{id}/issues/{iid}/comments` | No | If accessible | No | Yes | Yes |
| `/projects/{id}/issues/{iid}/comments/{cid}/delete` **(GET confirms, POST deletes)** | No | If accessible | No | Yes | Yes |
| `/projects/{id}/calendar` | No | If accessible | Read | Read | Read |
| `/teams/{slug}` | No | Member only | Read | Read | Manage |
| `/teams/{slug}/sprints/{sid}` | No | Member only | Read | Read/write | Manage |
| `/teams/{slug}/sprints/{sid}/plan` | No | Member only | Read | Read/write | Read/write |
| `/settings*` | No | Own only | Own only | Own only | Own only |
| `/search` | No | Own scope | Own scope | Own scope | Own scope |
| `/api/users/{uid}/*` | 401 | Self only | Self only | Self only | Self only |

**On the three `delete` rows (0.25.0, RFC 010).** `GET` renders a
server-side interstitial naming the specific project, issue or sprint;
`POST` performs the delete and is unchanged. The `GET` half exists because
the previous confirmation was a JavaScript dialog bound to the submit
event: **without JavaScript no confirmation ran at all**, so the degraded
path was more dangerous than the enhanced one. The sprint route additionally
refuses an `Active` sprint (`FR-SPR-002`).

**On the comment routes (0.79.0, `RFC 034`).** `…/comments` applies the
same access check as the issue's own mutation route, by `FR-COM-001`'s
own delegation — no second rule. **On the comment delete route, this
table's own grain runs out: authorship narrows every column above `No`,
and no role column can express that.** Authorship is a property of the
specific comment named in the URL, not of the requesting user's role,
so a non-author's request — a team administrator's included — finds no
row in the author-scoped lookup and answers `404` (`FR-COM-002`); an
author who has lost write access is refused `403` by the access check
above it, before authorship is even read — a different actor, reached
through a different column of this very table. No moderation path and
no admin override (`RFC 034` `§2.2`).

**On the four status rows (0.25.0-0.26.0, RFC 004a/004b).** One route per
surface rather than one shared route, so a surface's fallback and its
redirect target are its own. `/status/board` predates the others.
`change_status` returns `200` with the new `updated_at` where it returned
`204`, because a client that continues without reloading needs that value
to keep its `client_updated_at` fresh.

### 7.2 HTTP status semantics

| Situation | Status | Notes |
|---|---|---|
| Unauthenticated, HTML route | 303 | Redirect to login |
| Unauthenticated, `/api/*` | 401 | JSON body |
| Authenticated, another user's personal data | 403 | Including administrators |
| Authenticated, non-existent user's personal data | 403 | Deliberately indistinguishable from the above |
| Validation failure | 400 | Neutral message; input preserved |
| Optimistic-lock mismatch | 409 | Structured body per `SPEC E.3.3` |
| Renamed route | 308 | Method preserved |

### 7.3 Mutation contract

Every owned-entity mutation MUST carry the client's observed
`updated_at`. Absence MUST be rejected (`NFR-CONC-005`). The server
compares, then either updates and returns the new timestamp, or returns
409 with the current timestamp, entity type, and entity identifier.

### 7.4 Form contract

`GUI §5` is authoritative. Validation MUST preserve user input on
failure (`GUI §9`), and messages MUST follow §1.7.

### 7.5 Naming conventions

`GUI §8` is authoritative: page components `{Domain}{Purpose}Page`;
forms `{Entity}{Action}Form`; read-only panels `{Entity}{Purpose}Panel`;
small status elements `{Meaning}Badge` / `{Meaning}Chip`; route
parameters in snake_case; boolean UI state prefixed `is_` / `has_` /
`can_`.

---

## 8. Definition of Done

`SPEC §41` fixes five completion conditions. Current assessment:

| # | Condition | Requirement anchors | Assessment |
|---|---|---|---|
| 1 | **Privacy maintained** — personal data boundaries hold in UI and API | `NFR-PRIV-001..008` | **Met** (0.37.0), having read *Largely met* since 0.19.1. `NFR-CONC-003` **corrected after 0.27.0** — it read `Implemented` while the application wrote `updated_at` on the two entities the optimistic lock most protects. `NFR-PRIV-007` **implemented after 0.27.0** — its first instance since the requirement was written. **RFC 005 §1's authorisation audit completed at 0.27.0 and found no reachable boundary** — every endpoint carrying personal data or a per-user mutation now has its check named and, where a cross-user attempt is constructible, a test. *Gaps, restated 2026-09-23 because the previous list had gone stale in both
directions.* **Storage-layer defence in depth is not a gap** — `§10.3` was reconciled at 0.28.0 and its entry now reads *"entry was wrong"*: the outcome `SPEC §11.5.4` prescribes was already achieved by scoping, with two independent barriers, and the guard that was genuinely missing was added. **Aggregate suppression is not a gap** — `NFR-PRIV-007` is Implemented with six acceptance tests. **`NFR-PRIV-008` closed at 0.37.0** (`PRIV-001`): five assertions — not the seven I first counted, see that requirement — every one covering behaviour already measured correct, and demonstrated load-bearing by planting. **With it, this row reaches Met**: the boundaries were audited at 0.27.0 and found unreachable, and every constructible cross-user request now has a test that fails if the barriers come down |
| 2 | **Quiet by design** — edge-triggered, cooled down, not chasing | `FR-NTF-001..003`, `FR-NTF-006..007` | **Met.** Silence-resume and the opt-in prompt shipped at 0.24.0 (RFC 003) |
| 3 | **Explainable** — indicators state what they do and do not show | `FR-HLT-005..009`, `NFR-A11Y-003` | **Met, with one limb outstanding** (0.29.0). Basis routes and calculation disclosures ship; chart tables and summaries ship. **`FR-HLT-007`'s history limb is deferred** on `NFR-PRIV-007` grounds, and WIP compliance is excepted from the basis route for the same reason. `FR-HLT-005`'s own acceptance citation was withdrawn at 0.28.0 — its cited test cannot fail — so the condition rests on implemented-and-inspected behaviour there rather than on a test |
| 4 | **Light by default** — analysis does not obstruct basic use | `FR-PER-006..007`, `FR-PROJ-004` | **Met.** One-click status change shipped at 0.25.0 (no-JS) and 0.26.0 (in place, with undo) on the issue list, issue detail and board |
| 5 | **Reach** — keyboard, screen reader, and mobile flows succeed | `NFR-A11Y-001..007` | **Met** (2026-09-10) — **the first time this row has read "Met", and it has been open since 0.19.1.** Mobile completion (`NFR-A11Y-006`) verified by driving all four named flows to completion at three phone viewports, both status paths. `NFR-A11Y-007` is met **with three call sites excluded by design and recorded** — a met requirement with documented exceptions, not an unmet one. *Prior wording, and the route:* Touch targets (`NFR-A11Y-007`) are met with a named, counted population — three call sites excluded by design, one declared exception — and the rule is now structurally guarded across every `<a>`, `<button>` and `<summary>`, not the class-carrying subset. **`NFR-A11Y-006` remains open**: a browser inspection found all four flows render and operate at 390 × 844, which is evidence the Phase E audit will probably pass and **is not that audit**. *This row was moved to this wording at 0.31.0 on an unmeasured claim, held on 2026-09-08 when the claim was measured and failed, and moved here once — deliberately not twice.* Earlier detail: Keyboard (`NFR-A11Y-001`) audited with no structural failure — from markup, not browser-driven. Contrast (`NFR-A11Y-005`) measured and repaired across 111 sites. Live regions (`NFR-A11Y-008`) implemented. Chart equivalence (`NFR-A11Y-003`) met in full at 0.29.0 (§10.4). **Touch targets (`NFR-A11Y-007`) met with a named limit and guarded** in 0.31.0 (RFC 012): all 139 controls reach 44 px, the fact has one home, and the guard makes its absence unconstructible — plain `<a>` links stay outside the counting method, unassessed rather than passing. **Still open: mobile completion (`NFR-A11Y-006`).** *Open since 0.19.1 and the oldest condition in this table; this is the first time it has moved.* It moves to **met-with-an-outstanding-limb, not to met** — the same distinction item 3 drew at 0.29.0, and for the same reason: the word is worth nothing if it is spent early |

---

## 9. Verification and traceability

### 9.1 Test inventory at this baseline

Measured per target on 2026-08-27 at `0.28.0`, not carried forward.

| Suite | Tests | Primary requirements verified |
|---|---|---|
| `auth_boundary` | 16 | `FR-AUTH-002/005`, `FR-API-002/003`, `NFR-PRIV-003/006`; **bulk-route parity** — `mark-all-read` asserted in both directions (`QA-007`, `QA-008`) |
| `optimistic_lock` | 16 | `NFR-CONC-001/005` — **per entry point**, and from 0.27.0 per *route*: every locking route has a `409` test naming it |
| `issue_comments` | 14 | `FR-COM-001/002`, `RFC 034` — new at 0.79.0 (series `079`); the comment delete route's own interstitial is this suite's, not `confirmation`'s row below |
| `confirmation` | 13 | RFC 010, external design `§17.4`; the four interstitials, the active-sprint refusal, and the `POST`-without-`GET` boundary per route |
| `smoke` | 12 | `FR-AUTH-003/004`, `FR-NAV-002`, `FR-PER-001`; `search.js` referenced in the app shell |
| `status_control` | 12 | `FR-ISS-005/006`, `FR-DM-001/003/004/006`, RFC 004a |
| `sprint_plan` | 12 | `FR-SPR-*`, RFC 001 |
| `calendar_surfaces` | 10 | `FR-CAL-*`, RFC 002 |
| `search` | 9 | `FR-SCH-001..004` |
| `health_explainability` | 9 | `FR-HLT-005/008`, `NFR-LANG-002` |
| `assignee_candidates` | 8 | `FR-ISS-004`, `NFR-PRIV-002`, RFC 009 |
| `sub_issues` | 8 | `FR-SUB-001/006/007`, **`FR-SUB-009`** — the cascade, verified at 0.27.0 |
| `calendar` | 7 | Migration `0016`, both triggers, the two window queries |
| `inbox_refinements` | 7 | `FR-NTF-005..007`, RFC 003 |
| `board_keyboard` | 6 | `FR-DM-002`, `NFR-A11Y-001/004` — **not `NFR-A11Y-007`; see below** |
| `view_state` | 5 | `FR-NAV-005` |
| `workload_privacy` | 4 | `NFR-PRIV-001/002` |
| `issue_edit_url` | 3 | `FR-ISS-004` |
| `today_panel` | 3 | `FR-PER-006/007` |
| `breadcrumb` | 2 | `FR-NAV-003` |
| `status_segment` | 2 | `FR-ISS-005/006` |
| `board_card_lock_value` | 1 | `NFR-CONC-001`, `DEC-052` — every board card renders a non-empty lock value, per card; RFC 011 step 3's replacement (`LOCK-001`, 0.33.0) |
| `peisear-web` library | 14 | `NFR-LANG-001` (`prose_scan`, now over **all** of `src/`; `static_js_scan`, now recursive), `FR-NTF-003`, `§10.13` (`test_harness_scan`), `DEC-007` block parity (`dec_007_scan`) and **CI parity** (`dec_007_ci_scan`) |
| `peisear-i18n` | 17 | `NFR-LANG-001`, `NFR-LANG-003`, `FR-HLT-006`, `NFR-PRIV-001`; **`MessageKey::all()`'s own completeness**, the fourteen label enums, and non-Latin script in the English renderer |
| `peisear-notify` | 6 | `FR-NTF-001/002/003` |
| `peisear-core` library | **3** | The notification kind and channel constant lists — **this crate had zero tests in every release before 0.27.0** |
| `peisear-storage` library | 2 | `FR-SCH-004` |
| `peisear` facade | 1 | binary wiring — a doctest, not a unit test |

Totals: **187 web integration test functions, 0 disabled**, plus 53 library and
crate-level tests — **240 active at the 0.29.0 tag**, **254 at the 0.31.0 tag**,
**255** at the 0.32.0 tag (`TT-004`'s one guard test), and **256** at the time of
writing (`LOCK-001`'s one test).

**The count is flat across 0.32.0 and that is the point of the release.**
`LAYOUT-001`, `LAYOUT-002` and `ASSET-001` added **no tests at all**, because
nothing in this suite can observe rendered layout — which is `§10.18`'s finding
and the reason RFC 011 step 4 exists.

**Across 0.37.0 it grew by four, to 272, and nothing else changed at all** —
`PRIV-001`'s authorisation assertions, in two existing files. **Every one
covers behaviour that was already correct**, which is what a regression test
is for; the plant that proved them load-bearing is in that handoff's review.

**Across 0.36.0 it grew by eleven, to 268** — `CAL-003`'s, across the two
existing files it extended, so `DEC-007`'s command block did not change. They
assert the new endpoint (including a conflict routed through the real shared
lock function rather than a hand-written `409`), the day view's markup, and the
copy island. **None performs a drag**, for the same reason as `PLAN-002`'s six.

**Across 0.35.0 it grew by six, to 262** — all of them `PLAN-002`'s, in the
existing `sprint_plan` file, so `DEC-007`'s command block did not change.
**None of the six performs a drag**: they assert the rendered markers, the copy
island and the server. That is the most this suite can assert about a pointer
gesture, and `§10.15` is why it is not more.

**Across 0.34.0 it did not move at all, and neither did product behaviour.**
`LAYOUT-009` changed three class strings; `TT-005` was a measurement and
deliberately produced no guard (`§17.8` records why overlap is not gated);
`TT-006` changed a doc comment. A release can be worth cutting and add nothing
to this table.

**Across 0.33.0 it grew by one while nine layout defects were fixed**, and that
is also the point. `LAYOUT-003` through `LAYOUT-007` added no tests, because the
layout is now observed by `BROWSER-001`'s gate — **nineteen** pages at five widths,
one assertion, a CI job outside this inventory by design (external design
`§17.8`). A `cargo test` that reads markup cannot see what those fixes changed;
the gate can, and was watched go red on each of them.

(225 at 0.28.0; 207 at 0.27.0; 178 at 0.26.0; 172 at 0.25.0; 151 at 0.24.0;
144 at 0.23.0; 125 at 0.22.0; 104 at 0.21.0; 82 at 0.20.0; 65 active with 1
disabled at 0.19.1.)

**Pinned-CSS questions are answerable from the repository.** `contrast_scan` and
`touch_target_scan` assert values resolved from `daisyui@4.12.14`, and since
`ASSET-001` (0.32.0) **that exact file is `static/daisyui.min.css`** — tracked,
shipped, and the same bytes the product serves. A resolved-value question is a
`grep` away and is never *"unanswerable without network access"*.

*Superseded convention, kept because it explains the guards' older wording.*
Before vendoring, the guards reasoned about a file that was not in the
repository, and this section pointed at a scratch copy outside the repository.
`TT-001` had found sub-passes reporting resolved-value questions as unanswerable
without checking whether that copy existed. **The guards now name the shipped
file**, so the question cannot arise in that form again.

**`peisear-web`'s library target now carries twelve scan modules** —
`contrast_scan`, `dec_007_ci_scan`, **`dec_007_fs_scan`**, `dec_007_scan`,
`dm_fallback_boundary_scan`, `one_encoder_scan`, `prose_scan`, `static_js_scan`,
`test_harness_scan`, `touch_target_scan`, `untrusted_id_scan`,
`updated_at_authority_scan`. Each makes one defect class unconstructible rather
than merely absent, and each was added because a defect of that class had
already been found.

`dec_007_fs_scan` is new in 0.31.0 (built, unreleased) and closes `§10.16`'s reopening.
`touch_target_scan` grew from banning one class to enforcing the whole of
`NFR-A11Y-007`'s size clause — see `§10.17` for what its own review found.

**A coverage claim in this table was unbacked, corrected 2026-08-26.**
`board_keyboard`'s row listed `NFR-A11Y-007` (44 × 44 touch targets) among what
it verifies. It does not. Its six tests assert the form's route, the lock
token, the reachable target statuses, accessible names and vocabulary —
**nothing anywhere in the suite asserts a touch-target dimension**, including
on `issues.rs:661`, the single control in the product that carries
`min-h-11 min-w-11`.

The claim predates this edition and I carried it forward when rewriting §9.1 at
0.27.0 rather than checking it. It is the defect class this baseline's first
edition was written to correct, committed in the section that records how
verification is claimed.

**209 at the time of writing, not 207.** The two beyond the release are
`QA-011`'s live-region test and `QA-013`'s `contrast_scan`, both landed after
the tag. The table above is the release state; this line is the tree state, and
the difference is named rather than folded in — a baseline that silently
absorbs post-tag work stops being able to say what shipped.

**Twenty-nine added since the `0.26.0` tag.** Recorded from the tag rather than
from any intermediate state, because a release counts from the last release —
an earlier draft of `REL-0.27.0`'s handoff took its figure from the post-tag
count in this section's previous edition and was three short. Caught in review
by the implementer, who queried it rather than reverse-engineering a subset
that would fit.

**The 0.21.0 caveat on this inventory is withdrawn at 0.22.0.** It read: these
counts come from per-crate and per-target runs, and under a single
`cargo test --workspace` the suite fails roughly one run in two for reasons
unrelated to any requirement (§10.13). That is fixed. The counts above hold
under both procedures, and three consecutive `cargo test --workspace` runs
were made part of the release gate at 0.22.0.
*Withdrawn 2026-10-15 (`§10.43`, owner-authorized)*: that practice is
retired, measured at **0 of 6** detections on a quiet machine. **This
sentence is left standing with its correction rather than deleted** —
it is the record of why the gate existed, and a reader meeting the
0.22.0 note elsewhere should find out here that it no longer holds.

**A convention adopted at 0.26.0 from `QA-004`, discharged at 0.27.0.** The
facade's single test is a doctest, so `cargo test -p peisear --lib` reports
zero for it; that crate had no line in the `DEC-007` command block at all, and
two release candidates' per-target tables carried a count no command produced.
Both that line and `cargo test -p peisear-web --lib` are now in the block, and
**both are now in CI** — see `§10.16`.

Two conventions adopted at 0.20.0, both from defects this release found:

1. **Coverage is recorded per entry point, not per requirement.** An
   endpoint reachable by more than one route (`change_status` takes JSON
   and form) needs a test per route. Recording it per requirement is what
   let `NFR-CONC-005` read as covered while the path the shipped client
   used was untested. **0.27.0 tightened this**: `QA-006` found five routes
   with a working lock and no test naming that route, plus one route
   (`/settings/capacity/{id}/close`) in neither the audit table nor the suite.
2. **A test crate without a CI job does not exist.** All thirteen were
   swept against `.github/workflows/test.yml` during DEV-009; all thirteen
   have one. **This convention was itself unenforced until 0.27.0** — see
   `§10.16` — and is now asserted by `dec_007_ci_scan`, target by target.

### 9.2 Requirements without automated verification

> **This list is known to be badly incomplete. Audited 2026-08-26 (`QA-018`);
> not yet corrected, deliberately.**
>
> This document carries **162** requirement blocks. **125** are marked
> `Implemented`: **40** cite an acceptance test, **85** cite nothing. This
> section names **three**.
>
> **Of the 40 citations, 15 do not verify what they claim** — 8 partial, 7 not
> at all. In every case traced, the underlying code is correct and the citation
> overstates what the test checks. `FR-HLT-005` is the extreme: its cited test
> cannot fail (see §4.9).
>
> **Of the 85 without a citation, a 15-item sample found 8 with no test at all,
> 4 partial, 2 holding.** That is a sample and is labelled one; it is not
> extrapolated. But it points the opposite way from the comfortable
> explanation, which was that most have tests nobody cited.
>
> **Why this is recorded rather than fixed.** Correcting 15 citations and
> expanding this list would make the document consistent without establishing
> why it became inconsistent. The owner's direction was to diagnose before
> acting, and that is the right order: every one of the 15 was written once,
> when its requirement was annotated, and nothing has ever re-read a citation
> against the test it names. **This document has guards for its claims about
> the code and none for its claims about itself** — the same asymmetry `§10.16`
> had, one level up.
>
> **The diagnosis landed 2026-08-27 and its rule is adopted — see `§9.5`.** The
> 15 are not yet corrected: the rule governs from adoption forward, and this
> list is still a floor rather than a count. **Read a citation written before
> 2026-08-27 as a pointer, not as evidence.**

The following are implemented but unverified, and are the highest-value
targets for new tests: `FR-TEAM-003` (last-admin guard), `FR-TEAM-004`
(non-member concealment), `FR-TEAM-005` (privacy footnote).

**`NFR-A11Y-005` left this list post-0.27.0** and is the first entry ever to
leave it by **measurement** rather than by a test being written — the guard
that now holds it (`contrast_scan`) enforces a range derived from an audit, and
the audit itself is not reproducible by the suite. Recorded that way in §5.3:
what is guarded is narrower than what was measured.

**`FR-SUB-009` left this list at 0.27.0** — the cascade is now demonstrated by
a test written *before* the copy that describes it. Three of the original seven
have now gone, each for a different reason: a guard shipped at 0.21.0 and this
section did not notice for five releases (`FR-HLT-006`, `NFR-LANG-001`); a
guard shipped with the feature (`FR-SPR-002`, 0.25.0); and one was demonstrated
because a handoff required it before dependent copy could be written.

**Three left this list.** `FR-HLT-006` and `NFR-LANG-001` were listed as
having no vocabulary guard; one shipped at **0.21.0** (RFC 006) and this
line did not notice for five releases. `FR-SPR-002` gained one at 0.25.0 —
the `confirmation` suite asserts an `Active` sprint cannot be deleted.

A list of "implemented but unverified" that is itself unverified is the
register's own defect class, and this is its second instance after §6.5's
`0017` reservation.

### 9.3 Disabled tests

**None.** `cross_user_settings_post_returns_403` was **withdrawn** at
0.20.0 with recorded cause: no user-scoped POST endpoint exists, because
settings mutations are self-scoped by session rather than addressed by
`user_id` in the path, so the boundary it asserted cannot exist. It should
be reinstated if `FR-API-006` lands.

Withdrawn rather than left `#[ignore]`d, because **an ignored test on a
privacy boundary reads like coverage that does not exist.**

### 9.4 Evidence

A clean cold-cache run of every gate was captured at 0.20.0: `cargo fmt
--check` (exit 0), `cargo clippy --workspace --all-targets -- -D warnings`
(exit 0), and the full per-crate test suite (0 failures). The release
artefact was verified by extraction, checksum, and file-count parity with
the committed tree, and the extracted copy builds.

This closes `RSK-001`, outstanding since 0.19.1.

**Correction to the 0.19.1 record.** That baseline stated the missing
cold-cache run "does not indicate a known failure". **That was false.**
Continuous integration had failed on every push since it was introduced —
five runs, zero successes — with `fmt` and `clippy` red throughout. The
risk was never "evidence not captured"; it was "gates red and unobserved".
The sentence propagated through handoff documents for three months.

The lesson is recorded rather than the incident: *absence of evidence was
reported as evidence of absence.* Where this baseline now says a gate
passes, a captured log says so.

**Known verification limits at 0.20.0**, stated rather than implied:

- Drag rollback (`FR-DM-004`) and keyboard operability (`FR-DM-002`) are
  verified through the HTTP contract each path produces, plus code review
  — not by driving real drag or Tab/Enter input in a browser. No such
  tooling is available in the development environment.
- ~~The `peisear-notify` suite passes only single-threaded; a shared SQLite
  file makes it flake under parallel execution. CI's `--test-threads=1`
  masks this, which makes it a trap for anyone running `cargo test`
  naively.~~ **Struck at `0.84.0`: false in both halves, measured.** See
  below.

*Both limits re-read at the 0.78.0 cut, 2026-12-10, by that release's own
`DEC-028` sweep (pass 3, rule (e)) — because `NFR-REL-004` cites this
section as the live reason it is `Partial`, and a **P1** requirement
should not rest on a list nobody has checked for fifty-eight releases.*

**The first limit is no longer true, and it was the stronger of the
two.** *"No such tooling is available in the development environment"*
has been false since `RFC 011` bought it: **six** browser gates run in
CI on the same footing as `fmt` and `clippy`, in one job —
`overflow-gate`, `undo-mousedown-trap`, `drag-outcome-gate`,
`occlusion-gate`, `disclosure-marker-gate` and `contrast-gate` — all
driven through `browser-checks/cdp.mjs` against a real Chromium, with no
npm dependency. **The drag case this limit names specifically has its own
gate**: `drag-outcome-gate.mjs` performs one drop per surface on
`calendar.js` and `plan.js` and asserts the drop's **stored effect read
back over HTTP**, the live region's announced text, the undo control's
Tab order, and — after activating Undo with a **real key event** — that
focus is not `document.body`. Both requirements this limit names now read
`Implemented`: `FR-DM-004`, and `FR-DM-002`, whose keyboard operability
stopped resting on the architect's judgement at `0.44.0`.
**What survives of it is narrower and worth keeping**: these gates
dispatch **synthetic** pointer and drag events through CDP, not a human's
mouse. That is a real limit on what they witness. It is not the absence
of tooling.

**The second limit was called *true, and understated* here until
`0.84.0`. It is false in both halves, and this paragraph is the
correction.** What it asserted was a mechanism and a trap.

**The mechanism does not exist.** *"A shared SQLite file"* was true of
`peisear-notify` until `QA-001` (2026-08-12, `d0a11fc`, `2178f3c`), which
replaced the clock-named directory with a **per-test** `tempfile::TempDir`
in `dispatch_integration.rs`'s own `fresh_pool()` — the same defect, and the
same fix, as `peisear-web`'s `TestApp::spawn`. **Measured 2026-12-22**,
unpinned, on the `0.83.0` tree: both `peisear-notify` test binaries, 30 runs
each, **0 failures** in 720 test executions. `PIN-001` measured the same
line again at **20 of 20** unpinned. Thirty runs cannot distinguish 0% from
~3%; what they settle is the sentence, since P(0 in 30) at the flakiness it
implies is about 0.06%.

**And the trap is a command this project forbids.**
`.github/CONTRIBUTING.md` says in bold *"Run tests per crate and per
target, not `cargo test --workspace` in one shot"* (`DEC-007`, measured:
**31,799 MiB** peak link memory against the per-target block's **19,550
MiB**) — and that block **carries the pin**. Compared by script 2026-12-22:
CI's **38** pinned `peisear-web` targets and the guide's **38** are the same
set, neither holding one the other lacks, with the same pinned
`peisear-notify` line and the same **6** genuine unpinned runs. **The
command a reader is told to run already is the command CI runs**, pin
included. There is no naive command being documented to be trapped by.

**What `PIN-001` then measured, 2026-12-24** — 39 targets, 20 unpinned runs
each, **780 runs, 0 failures, 0 pool-acquire timeouts**: the pin is
load-bearing on **2** of the 45 lines, and not for a concurrency reason.
`peisear-storage`'s `--lib` run under `postgres` and under `mariadb` fail
unpinned because `dialect::postgres_tests` and `dialect::mariadb_tests` take
`DATABASE_URL` straight from the environment instead of `CON-003`'s
`connect_isolated_test_database`, so a module's tests share one physical
database and collide on hand-written primary keys. **That is a test
fixture's isolation gap, not a limit on what this suite witnesses about the
product**, and it is recorded as its own row in `ROADMAP.md`'s *Unscheduled
work* with the fix named. The other 43 lines cost between **1.9x and 12.2x**
(median ≈4.4x) and buy nothing a 20-run sample can see.

**So this section no longer carries a limit, and `NFR-REL-004`'s status
moved at `0.84.0` on that.** The lesson the 0.19.1 correction above records
applies to this entry too, one layer up: *absence of evidence was reported as
evidence of absence* became **a limit nobody re-read against the code it
names**. The `0.78.0` sweep corrected the first limit by measuring it and
carried the second by reading it; that sweep was the architect's, and
recording which half it checked is the point.

---

### 9.5 What an acceptance clause must name (normative)

*Adopted 2026-08-27 by the owner, from the `QA-018` audit and its diagnosis.*

> **An acceptance clause MUST name something that is not the requirement.**
>
> A test function, a test crate, a file, an exact rendered string, a concrete
> observable value. **If the clause can be derived from the requirement text
> alone, it is not evidence — it is the requirement, twice.**

**Naming the mechanism does not satisfy this.** *"trigger-enforced"*,
*"`validator` derives"*, *"the FK carries `ON DELETE CASCADE`"* all name an
implementation. An implementation's existence is not proof that anything
exercises it — `QA-006` found `ON DELETE CASCADE` correct and untested, and
wrote the test before the copy that described it.

#### Why this rule and not a rule about care

The 40 clauses in this document divide cleanly, and not by how carefully they
were written:

| | |
|---|---|
| *"navigation renders five entries"* | the requirement, restated — **does not hold** |
| *"title 1–200 characters, description ≤ 10,000"* | restated — **does not hold** |
| *"trigger-enforced"* | the mechanism — **does not hold** |
| `breadcrumb` test crate | locatable — **holds** |
| `self_can_read_own_*` | locatable — **holds** |
| the exact string *"management role, not an oversight role"* | locatable — **holds** |
| `308` with exact `Location`s | locatable — **holds** |

A restatement cannot be checked by anyone, including its author, because
checking it means checking the requirement against itself. **The failing
clauses were not written carelessly; they were written in a form no amount of
care could make checkable.**

#### What this rule does not reach

It constrains the **shape** of a citation, not its **truth**. `FR-HLT-005`
named a real suite and a real function whose body was
`if body.contains("Throughput") { let _ = body; }` — locatable, and evidence of
nothing. **No textual rule reaches that**, and this section does not pretend
otherwise. Whether a named test asserts its requirement stays a review
question.

#### Status of the two recommendations this rule arrived with

- **Correcting the 15 clauses that restate their requirements**: not done. The
  rule governs from adoption; the backlog is separate and is the architect's.
- **A guard enforcing the rule**: not built, and not to be built before
  `DEC-020`. *(Superseded 2026-09-24: this document is now tracked at
  `docs/specification/`, so a scan over it can reach it.)* When it lived in
  the private working area a scan over it could not
  run in the workspace suite as the seven code guards do. **Building one that
  cannot run in CI would be the fifth instance of the defect Phase E spent
  itself closing** (`§10.16`).

Until then this is enforced the way every other document rule in this project
is: at review.

## 10. Compliance gaps

Divergences between this requirements baseline and the shipped
implementation, discovered by direct comparison of `SPEC §28` and
`GUI §9` against the code. They are recorded here rather than resolved
silently in either direction.

### 10.1 Indicator set differs from the specification

`SPEC §28.1` names six indicators: WIP load, Long-stale, Pace, Effort
balance, Dependency tightness, Composite. The implementation provides
Throughput, Staleness, Activity, Bus factor, Long-stale, and WIP
compliance, with the composite carried as an aggregate score.

Four map closely (WIP load ↔ WIP compliance; Long-stale ↔ Long-stale;
Pace ↔ Activity and Throughput; Effort balance ↔ Bus factor).
**Dependency tightness has no implementation** and no supporting data
model — issues carry no dependency relationships.

*Assessment*: the divergence is substantive but defensible; the shipped
set measures what the available event data supports. Two resolutions are
open: revise `SPEC §28.1` to the implemented set, or specify an issue
dependency model and add the indicator. `FR-HLT-001` is written to the
implemented set pending that decision.

*Decision (`DEC-030`)*: ship the six-indicator set this assessment
describes rather than hold the health feature for a seventh indicator
with no data model behind it — the four close mappings already cover
what `SPEC §28.1` asked for in substance, and `Dependency tightness`
needs issue dependencies to exist as data before it can be computed at
all, which is a separate feature, not a health-indicator gap.
`SPEC §28.1`'s own amendment stays pending (recorded the way this
entry is), open rather than resolved, since closing it either way is
the still-open choice above, not a foregone one.

*Correction (0.88.0, `QST-005`)*: this decision sentence read *"ship
the **five-indicator set** this assessment describes rather than hold
the health feature for a **sixth indicator** with no data model behind
it."* Both numbers were wrong. This entry's own opening paragraph
already names **six** implemented indicators (Throughput,
Staleness, Activity, Bus factor, Long-stale, WIP compliance),
matching the code (`peisear_core::project_health::ALL_INDICATORS`,
six `IndicatorKind` variants) — so the shipped set is six, not five,
and `Dependency tightness`, the one this decision declines, is the
**seventh** it would make, not the sixth. Found by `QST-004` (series
`091`), which needed to name `FR-HLT-001`'s indicator set for its own
proof and measured it directly rather than trusting this sentence.
**Not a record that was true when written**: dated at source,
`WipCompliance` entered the code 2026-05-07 (`a3b4b88`), this section's
own six-indicator prose above was written 2026-09-24 (`c0ba02b`), and
this sentence was written 2026-10-13 (`38b9bb5`, `DOC-006`) — three
weeks after the paragraph it was meant to summarise already said six.
**The decision itself is unchanged**: ship without `Dependency
tightness`, which has no data model, still stands — only its
arithmetic was wrong. `FR-HLT-001` is untouched by this correction; it
already names six properties and needed no amendment.

### 10.0 How to read this register at 0.29.0

Gaps are recorded rather than resolved silently in either direction, and
**closed gaps stay here with their resolution**. A register that only lists
open items cannot show whether a class of defect recurs.

| Gap | State at 0.37.0, updated as work lands |
|---|---|
| §10.1 indicator set differs from `SPEC §28.1` | Decided (`DEC-030`), amendment pending |
| §10.2 health presentation exceeds the ceiling | **Closed** |
| §10.3 storage-layer authorisation absent | **Narrowed and guarded** — 0.28.0+; entry was wrong |
| §10.4 explainability affordances incomplete | **Closed, partially** — 0.29.0; history deferred |
| §10.5 calendar schema scope reduced | Open, deliberate — **shipped as designed** at 0.23.0 |
| §10.6 kanban endpoint bypassed the optimistic lock | **Closed** |
| §10.7 capacity disclosed to non-subjects | **Closed** |
| §10.8 domain crate generates user-visible prose | **Closed** — 0.21.0 |
| §10.9 `fmt`/`clippy` had never passed | **Closed** |
| §10.10 `/today` rendered danger colouring | **Closed** |
| §10.11 workload and assignee queries return only the owner | **Closed** — 0.22.0 |
| §10.12 health **summary prose** names the unclamped state | **Closed** — 0.20.1 |
| §10.13 the integration-test harness collides with itself | **Closed** — 0.22.0 |
| §10.14 the board's script tag was guarded by nothing | **Closed** — after 0.26.0 |
| §10.15 the shipped JavaScript is executed by **almost** no test | Open; **the gap is permanent, its size is not** — 820 lines in three files when declared permanent at 0.33.0, 1,663 in five at 0.37.0, **1,909 in five at 0.44.0**. The old rationale ("a failure is immediate and local") was falsified by `PLAN-002` round 1, which passed every gate and reached review. **0.44.0 added the first gate that executes these scripts** — `undo-mousedown-trap.mjs`, **one property on three surfaces**, which is why the title now says *almost* and why the entry stays open. RFC 011's refusal to buy a **harness** is unchanged. Two required evidence runs remain, each having caught one defect no gate could — see `docs/static-js-verification.md` |
| §10.16 the four structural guards have no CI job | **Closed** — 0.27.0; **reopened and re-closed** in 0.31.0 |
| §10.17 assertions keep passing while no longer testing what they name | Open, **recorded not scheduled** — 11 instances found and fixed in 0.31.0 |
| §10.18 authenticated pages scroll horizontally when the signed-in email is long | **Closed** — `LAYOUT-001`, 0.32.0 |
| §10.20 the project-detail toolbar does not fit a phone | **Closed** — `LAYOUT-002`, 0.32.0 |
| §10.21 an empty-text anchor overlaps the issue-row link by 314 px | **Closed, not a defect** — my own measurement artefact, 2026-09-10 |
| §10.22 the touch-target guard was bypassable three ways | **Closed** — `TT-004` rounds 1-3, 0.32.0; each bypass demonstrated by planting |
| §10.23 the product's CSS is loaded from two CDNs at runtime | **Closed** — `ASSET-001`, 0.32.0; vendored, verified with both CDNs blocked |
| §10.24 the board's columns overflow at 320 px on an unbreakable issue title | **Closed** — `LAYOUT-003`, 0.33.0; `min-w-0` + `break-words`, each alone insufficient |
| §10.25 unbreakable user text overflows **thirteen** surfaces, in **three shapes** with non-interchangeable remedies | **Closed in tree** — found 2026-09-12 by `LAYOUT-003`'s sweep; `LAYOUT-004` five sites, `LAYOUT-005` two, `LAYOUT-007` three, `LAYOUT-008` five (the sprint pages — one overflowing at 1280 — and the issue form's workload chips, the **third shape**, reached only by `overflow-wrap: anywhere`); each handoff's gate pages watched red first; the rule recorded once with three rows; **at 0.33.0** the gate's fixture carried an unbroken run in every user-text field and its list was eighteen pages. **Both halves of that sentence were read as current by a later reviewer and both had moved**: the list is whatever `browser-checks/overflow-gate.mjs` builds today and its size is printed by the run, not fixed here — writing a derived number into prose is what made this row stale — and *every user-text field* stopped being true the moment a new one shipped. It did, at 0.79.0: the issue comment body was swept only in its empty state until `GATE-001` made the fixture post one. 0.33.0, amended 2026-12-12 |
| §10.26 every page overflows a 320 px phone when the display name is 21 characters | **Closed in tree** — `LAYOUT-006` (`468e7bd`), 0.33.0; a **third mechanism** (our own `flex-none`, not `min-width: auto`); the name truncates only when the row cannot fit; 320 px landed (`188056e`, 70/70) and plant D holds it: 14 cells, all at 320 |
| §10.27 page header rows squeeze the title instead of wrapping — sprint detail's `h1` is 54 px wide and eleven lines deep at 320 px with an ordinary name | **Closed in tree** — found 2026-09-12 by `LAYOUT-008`'s package (§5); `LAYOUT-002`'s mechanism on a header. `LAYOUT-009` (`b458943`, `fbe5a6b`, both after the 0.33.0 cut) wraps all **three** headers of this shape — issue detail, sprint detail, team detail: the actions move below only when the row cannot fit, and the title keeps the full content width. A sweep of every `justify-between` row found no fourth. **Passed the overflow gate throughout**, before and after. 0.34.0 |
| §10.28 the touch-target guard's module doc denies the exception list the module has carried since `TT-004` | **Closed** — `TT-006`, 0.34.0; doc only, the count unmoved, and the old paragraph's own prediction recorded rather than overwritten |
| §10.19 the adjacency guarantee is narrower than recorded | **Closed** — `TT-005`, 0.34.0. The `join` 1 px seam is real, deliberate and now carved out of the clause; the two `<summary>` pairs are **withdrawn**, unreproducible on `221e074`, the tree they were measured from, with the probe validated by a plant on that same tree |

Twenty-three closed; §10.1, §10.3 and §10.5 decided or deliberate; **two open: §10.15 and §10.17** — both open by decision rather than by schedule, and both recorded as such. Of the six closed by 0.20.0/0.20.1, **five were not
recorded as gaps at
0.19.1 at all** — they were requirements annotated as satisfied. That is the
pattern this release exists to break, and §10.0 exists so the next reader can
see whether it held.

**It did not hold at 0.20.0.** §10.12 was found days after this baseline was
written, by the same means as the others — someone reading the code for an
unrelated reason. §10.2 and §10.10 were closed while a third instance of the
same violation, on the same screen, went unexamined.

**At 0.21.0 it held in one direction and not the other.** No new instance of
the ceiling violation appeared, and §10.8 closed. But §10.13 is the same
pattern in a new place: a defect sitting under a green gate, invisible because
of how the gate was run rather than because nobody looked. Six of the thirteen
entries in this register were found by someone reading code for an unrelated
reason; §10.13 was found by running a command nobody had been asked to run.

The register is a list of what checking found. It is not evidence about what
checking would find next.

**At 0.26.0 the pattern shifts, and not in a comfortable direction.** §10.14
and §10.16 were both found by looking at what the guards do *not* cover, rather
than at what the code does — and both are cases where the project's own
apparatus reads as more complete than it is. A guard with no CI job, and a
comment claiming a test that does not exist, are the same defect as a
requirement annotated `Implemented` while the code does the opposite. This
baseline's first edition was written to correct twelve of those in the
requirements. Three of the last three entries are that same shape in the
verification apparatus itself.

§10.15 is different and worth separating: it is not a false claim of coverage
but a true statement of its absence, recorded before anyone could infer
otherwise.

It was corrected in **0.20.1**, and the correction differs from its
predecessors in a way worth recording: the constraint now lives on the message
table rather than on the render sites, so the violation is unconstructible
rather than merely absent, and the guarding test was **observed failing** before
it was trusted. Those two properties — constraint on the type, guard seen red —
are what distinguish a closed gap from one that will reopen.

### 10.2 Health presentation contradicts the Watch ceiling and the no-score rule

Three related contradictions, all in project-health presentation:

1. **A headline score is rendered.** The project detail screen displays
   "Score N / 100" as a badge. `SPEC §28.4` and `SPEC §28.6.2`
   explicitly prohibit this form, naming "Total Health Score: 72/100"
   and 0–100 gauges as examples of what not to build. Violates
   `FR-HLT-008`.
2. **A severity above `Watch` is reachable in presentation.** The health
   state model includes `Concern`, and explanation text is generated for
   it. `SPEC §28.2` limits displayed vocabulary to
   Insufficient / Good / Watch, and `GUI §9` states "No UI label exceeds
   `Watch` severity". Violates `NFR-LANG-002`.
3. **Danger colouring is used.** `Concern` maps to an error badge
   class. `SPEC §28.5` requires neutral colours only and forbids
   red/green win-lose contrast. Violates `NFR-A11Y-004` and
   `NFR-LANG-002`.

*Assessment*: these are the most significant gaps in this document.
They sit precisely on the product's defining commitment — item 1 invites
the user to stop at a number, and items 2 and 3 reintroduce the
alarm vocabulary the design excludes. `SPEC §28.6` anticipated exactly
this failure mode by separating computation from presentation: the
internal model *may* keep `Concern` for accuracy, but the presentation
layer must clamp it.

*Recommended resolution* (implementation change, not specification
change): retain the internal four-state model; clamp presentation to
three states by mapping `Concern` to `Watch` at the render boundary;
replace the score badge with the composite indicator rendered at equal
weight beside the others, carrying a note that the composite alone is
not the answer. This is a contained change in the health strip component
and the badge-class mapping.

### 10.3 Storage-layer authorisation not implemented

`SPEC §11.5.4` prescribes defence in depth: storage functions handling
personal data should accept the requesting user's identity and verify
it, so that a handler oversight does not become a disclosure. The
implementation verifies at the handler layer only (`require_self`).

*Assessment at 0.19.1*: the current boundary is correct and tested; this is a
resilience gap rather than an open hole. Scheduled with the Phase E
authorisation audit (`NFR-PRIV-005`).

*Reconciled 2026-08-26 (`QA-021`). **The assessment above was wrong in the
direction that matters, and the gap is narrower than nine releases of this
entry have implied.***

"Verifies at the handler layer only" is not what the code does. **Every storage
function handling this document's own personal-data inventory takes the
subject's identity and scopes on it** — `user_capacities` 10/10, `notifications`
14/14, `view_states` 3/3, `personal_metrics` 2/2, `user_burnout` 1/1,
`user_metrics_snapshots` 2/3. The exceptions are a job-side aggregate and the
three auth-path functions in `users.rs`, where no caller identity exists yet.

**And no handler passes a caller-supplied identity to personal-data storage.**
The three `/api/users/{user_id}/*` endpoints call `require_self` and then pass
the **session** identity; the path value is validated and discarded, reaching
neither storage nor the response body.

So the outcome `SPEC §11.5.4` prescribes was already achieved by a different
route, with **two independent barriers** rather than the one this entry
described.

*What was actually missing*: scoping is not verification —
`for_user(pool, user_id)` returns whatever user it is handed — so nothing
**guarded** that a future handler would keep passing the session id. Closed by
two assertions: every `Path(` extraction in `api_users.rs` binds the name
`user_id`, and that name reaches nothing but `require_self`.

*The direction, for whoever opens this entry next.* Both the narrow guard's
weakness and the impossibility of a broader one have **one cause**: nothing in
this codebase distinguishes an identity `Path` parameter from a resource one.
Every extraction is a `String`, and identity-ness lives in a variable's name. A
**newtype** closes both at once — unconfusable with a resource id, findable
structurally, and refusable by a storage signature at compile time. It touches
every handler signature and is not scheduled. **It is a better answer than
threading a requester parameter through thirty storage functions**, which is
what this entry's original framing implied and what nine releases of readers
would have built.

*A scheduling failure, recorded because the register is where it would
otherwise be invisible.* This entry said "scheduled with the Phase E
authorisation audit". RFC 005 had no section for it, `QA-007` excluded it
explicitly, and Phase E completed without it. It was picked up only because
`QA-020` closed the last section and the carry-overs were counted.

*Status*: **Partial — the barriers hold and are now guarded; the type-level
remedy is not built.**

### 10.4 Explainability affordances incomplete — **closed, partially**, at 0.29.0

Two `SPEC` requirements in the explainability family were unimplemented:

- `FR-HLT-007` — no "what this is based on" link or detail view exists;
  indicators offer a sentence but no route to the underlying issue list,
  calculation, or history.
- `NFR-A11Y-003` — existing charts do not provide tabular equivalents or
  textual summaries.

*Assessment at 0.19.1*: both are named in Definition of Done item 3, so this
condition cannot be considered met until they land.

*Closed at 0.29.0* (RFC 008, handoffs `HLT-001` and `HLT-002`), **and the
word to read carefully is "partially".**

`NFR-A11Y-003` is met in full. **`FR-HLT-007` is met on two limbs of three** —
basis and calculation ship; **history is deferred**, because an indicator's
history is a time series and for a one-contributor project it is that person's
history, which `NFR-PRIV-007` suppressed at 0.28.0 on the sprint screen. It
returns with `QA-017`'s predicate or not at all.

**And `FR-HLT-007` was narrowed rather than met for one indicator.** WIP
compliance offers no basis route; its basis is personal data. That amendment
was the owner's and is recorded in the requirement itself.

**So this entry is closed and the condition it blocks is not fully satisfied.**
That is an uncomfortable pair to write down and it is the accurate one:
Definition of Done item 3 moves from *"Partially met"* to *"Met, with
`FR-HLT-007`'s history limb outstanding"*, not to *"Met"*.

*Two things this closure cost, recorded because neither is visible from the
outcome.* The first design — link the issue list with query filters — was
**wrong on three of six indicators** and would have produced links pointing at
sets the indicators do not count. It was caught by the implementer reproducing
the architect's own table before building, which the handoff asked for and
which is the practice that prevented the defect. The second design returns each
indicator's membership from the computation that produced its count, so a count
and its basis **cannot** disagree.

### 10.5 Calendar schema scope reduced — **shipped as designed**, 0.23.0

`SPEC §38.1` lists four date columns (`start_date`, `due_date`,
`planned_start_at`, `planned_end_at`). RFC 002 reduces this to two
planned-time columns, reasoning that `start_date` duplicates the date
part of `planned_start_at` and that carrying both `due_date` and
`planned_end_at` invites ambiguity about which is authoritative.

*Assessment*: a deliberate, recorded narrowing. It is listed here so the
divergence from `SPEC` is not mistaken for an oversight. Revisit if a
firm deadline must be distinguished from a soft estimate.

*Shipped at 0.23.0* (RFC 002, handoff CAL-001) with the two columns as
designed. The entry stays open rather than closing: the divergence from
`SPEC §38.1` is now a shipped fact rather than a plan, and the revisit
condition — a firm deadline distinguished from a soft estimate — is a live
product question a user can now actually run into, having plan dates but no
due date. Closing this would suggest the question was answered; it was
deferred, and the schema is now the thing deferring it.

### 10.6 Kanban status endpoint bypassed the optimistic lock — **closed**

`POST /projects/{id}/issues/{issue_id}/status` accepted a mutation with no
lock value and applied it, behind a comment describing a "Phase A rollout
window" that had closed three releases earlier. The shipped `board.js`
never sent one, so **every board drag in production bypassed the contract**.

`NFR-CONC-001` and `NFR-CONC-005` were both recorded `Implemented`. The
acceptance test covered the form path only.

*Closed at 0.20.0* (DEV-001): the bypass is removed, both entry points
share one lock check, and the client sends and handles the value. Four
tests, two of which fail against the prior code with a silent `204` where
a rejection belongs.

### 10.7 Capacity disclosed to non-subjects — **closed**

The project detail screen and both issue forms rendered another person's
capacity value, over-capacity annotation, and a capacity-derived danger
badge to anyone with project access. `NFR-PRIV-001` makes capacity
self-only; `NFR-PRIV-002` permits "workload distribution". The ambiguity
was resolved in the code's favour without a decision.

*Closed at 0.20.0* (DEV-003, `DEC-019`): only in-flight load remains.
`NFR-PRIV-002`'s scope is now explicit.

### 10.8 The domain crate generates user-visible prose — **closed**, 0.21.0

`peisear-core::Indicator::human_explanation()` returned English sentences,
so the computation crate performed presentation. This sat badly with
`FR-HLT-009` and `NFR-MNT-001`, and it meant a vocabulary guard over the
web layer alone would have a hole exactly where `FR-HLT-006` applies.

*Closed at 0.21.0* (RFC 006 §D3, handoffs I18N-002 and I18N-006): the domain
emits a message key plus typed parameters; presentation renders it.
`peisear-storage` followed in I18N-006 — its user-facing `Validation` and
`Conflict` variants carry a `MessageKey` rather than a `String`, rendered at
the `peisear-web` boundary.

The gap was wider than this entry said. It named one function; the survey
found `IndicatorKind::description()`, `DisplayHealthState::glyph()`'s state
word across four call sites, fifteen `peisear-storage` strings, and the
burnout endpoint's JSON label prose. Each was found by someone converting the
surface next to it, which is the argument for collecting copy in one place
restated as a fact about this register: **an entry naming one instance of a
pattern is an estimate, and this one was low by an order of magnitude.**

### 10.9 Formatting and lint gates had never passed — **closed**

`NFR-MNT-007` was recorded `Implemented in CI`. CI had failed on every push
since introduction — five runs, zero successes — with `fmt` and `clippy`
red throughout while every test and build job passed. 44 files had never
been run through `cargo fmt`.

*Closed at 0.20.0* across DEV-006, DEV-007, DEV-008 and DEV-005 item A: 32
findings in total, and the first workspace-wide `clippy -D warnings` exit 0
in the project's history.

Recorded despite closing immediately, because a P1 gate was red and
unobserved for three months across four releases, and the register is where
that stays visible.

### 10.10 `/today` rendered a severity above `Watch` — **closed**

§10.2 named the project health strip. It was not the only surface:
`classify_wip` and `classify_long_stale` reach `Concern` under ordinary
conditions, so **`/today` could render `✗` and danger colouring for a
user's own sustainability state** — the page every user lands on after
login, and the surface the product's thesis rests on. Recorded nowhere.

*Closed at 0.20.0* (DEV-004), structurally: `HealthIndicator` no longer
carries a badge method, so an unclamped render cannot compile.

### 10.11 Workload and assignee queries return only the project owner — **closed**, 0.22.0

`project_workload` and `list_assignee_candidates` both join
`projects p ON p.owner_id = u.id`, so neither can return a non-owner. The
second is used as a **write-path validator**, so an issue in a team project
**cannot be assigned to a team member**.

Consequences, none previously recorded:

- `FR-ISS-002` — the assignee attribute is inoperative for team projects.
- `FR-HLT-001` — the concentration indicator (bus factor) computes over a
  population that can only contain one person.
- `NFR-PRIV-002` — "workload distribution" describes something that has
  never existed.
- `FR-PER-002`/`FR-PER-004` — personal sustainability signals cannot
  receive team work for anyone but the project owner. **The product's
  differentiating feature does not function for non-owners in a team
  context.**

Plausibly stale since teams landed: `ROADMAP.md` records
`list_assignee_candidates` shipping in 0.4.0 as *"today: the project owner;
when team support lands, all team members"*. Teams landed; the query was
never revisited.

*Not corrected in 0.20.0.* Pre-existing, not a regression, and fixing it is
a behaviour change with open design questions — do members with no work
appear with a zero row? Do personal projects differ? Does the validator
widen to team membership, or to a distinct "may be assigned" concept?

**Requires an RFC, and bears on RFC 001** (sprint planning, 0.22.0), which
filters the backlog by assignee and shows capacity hints across team
members. Both are close to meaningless while only one person can hold an
assignment.


*Closed at 0.22.0* (RFC 009, handoff TEAM-001). Both queries now derive from
one shared candidate expression — the project's owner plus any `admin` or
`member` of its team — so they cannot drift apart again. A user removed from a
team keeps issues already assigned to them, so the candidate set is a subset of
the workload set rather than equal to it.

**What the delay cost.** The defect was reachable by every non-owner in every
team project, and it made the product's central feature — per-person
sustainability signals — permanently empty for them, because nothing could ever
be assigned to them. It failed by showing nothing rather than by erroring,
which is why it survived two releases, an external design document, this
baseline, and a compliance pass. `list_assignee_candidates`'s doc comment
promised team support was coming; it had been saying that since before teams
shipped in 0.11.0, so the defect read as a scheduled limitation.

**Two defects in the governing RFC were found by the implementer**, both by
following the handoff rather than the RFC and reporting the difference: §D1's
sample SQL had no role filter and would have made every `viewer` an assignee,
and the privacy section forbade widening `project_workload`'s consumers while
requirement 2 forced it. Both corrected in the RFC.

### 10.12 Health summary prose named the unclamped state — **closed**, 0.20.1

`project_health::summarize` renders `"{label} is a concern."` and
`"{first} is a concern; {second} also needs attention."` into the summary
paragraph beneath the health heading — always visible, not inside the
collapsed disclosure.

**Third instance of the §10.2 violation, on the same screen.** §10.2 named
the score badge and the badge-level `Concern` mapping; §10.10 named
`/today`'s badges. Both were closed by `DisplayHealthState`, which governs
**badge and glyph rendering**. `summarize` produces prose and never passed
through it.

Two reasons it survived the release that was correcting it:

1. **The clamp was attached to a type used by badges**, not to every path
   that renders a state. DEV-004's scope named the badge layer; the
   function writing the sentence directly beneath it was not in scope, and
   nothing forced the question.
2. **The guarding test matched a capitalised substring.**
   `health_presentation_clamps_concern_to_watch_vocabulary` checks
   `body.contains("Concern")`. The prose says "concern" lowercase,
   mid-sentence. The test passed against a page that violated the
   requirement, and was accepted in review on that basis.

Two further defects were found in the same survey and are fixed alongside,
being template/value mismatches rather than ceiling breaches:

- BusFactor's `active_assignees <= 1` case rendered *"solo of in-flight
  work is concentrated on one person."* — a percentage template fed a
  non-percentage value. Reachable from the **default state of any freshly
  created project**.
- WipCompliance rendered *"N over of active assignees are over their WIP
  limit."* — the same mismatch, milder.

*Closed in 0.20.1* (`DEC-046`, handoff I18N-004) — and the fix went further
than specified. I asked for `summarize` to take `DisplayHealthState`, which
would have made the violation unrepresentable in **one function's input**.
The implementer instead **deleted the two `Concern`-shaped message keys from
`peisear-i18n` entirely**, making it unrepresentable in the **message
table's output** — so no caller, in any crate, present or future, can
construct such a sentence.

The ceiling test is now case-insensitive, isolates the summary paragraph,
sweeps the whole page, asserts the fixture genuinely reaches `Concern` so it
cannot pass hollow, and **was observed failing** against the defect before
the fix landed.

Both sentence defects fixed; the WipCompliance case was reproduced live
first, having been reported as source-derived rather than verified.

### 10.13 The integration-test harness collides with itself under parallel runs — **closed**, 0.22.0

`TestApp::spawn` (`crates/peisear-web/tests/common/server.rs:35`) names its
temporary database directory from `SystemTime::now().as_nanos()` alone. Two
tests entering `spawn` within the same clock tick — across threads in one
target, or across targets running concurrently — receive the **same directory
and the same `test.db`**. `create_dir_all` succeeds on an existing directory,
so nothing signals the collision; the second arrival fails on `connect` or
`migrate` with `SqliteError { code: 5, message: "database is locked" }`.

Reproduced at 0.21.0 and, on the same command, at **0.20.1** — so it predates
this release and no shipped code is involved. Roughly one failure per two
`cargo test --workspace` invocations, on a varying test each time
(`issue_status_change_with_empty_client_updated_at_is_rejected`,
`cannot_assign_sprint_directly_to_sub_issue`, and others).

**Why it was never seen.** `DEC-007` requires per-crate runs and every
`peisear-web` integration target individually, precisely for isolation. That
procedure never triggers the collision, so every gate log this project has
captured is honest and green. The defect is only visible under the one command
nobody was asked to run.

That is the finding worth keeping: **an isolation procedure adopted to make
results trustworthy also hid a defect in the thing producing them.** A gate set
should include at least one run under the conditions a contributor will
actually use.

**The failure rate is a property of the machine, not of the defect.** Measured
at 3/6 by the implementer and observed repeatedly by the reviewer on the same
day; on the same machine hours later, with the pre-fix harness restored, it
reproduced **0 times in 24 runs** across four command shapes. The difference is
load — the failing runs were interleaved with compilation.

That matters for how the gap is closed. A repeated-run gate is a
**probabilistic** detector whose sensitivity depends on conditions nobody
controls, so it cannot be the guard for this class; a structural test that the
harness does not derive a path from the clock is deterministic and is. It also
means **CI could never have caught this**: every integration target runs in its
own job with `--test-threads=1`, so CI has no concurrency to expose.

**Not release-blocking for 0.21.0** — test-only, pre-existing, no user-visible
surface.

*Closed at 0.22.0* (RFC 005 §9, handoff QA-001), in both crates —
`peisear-notify`'s `fresh_pool` carried the identical defect and was found
while fixing the first. `tempfile::TempDir` replaces both clock-derived names
and removes the directories on drop, closing the `/tmp` accumulation that came
with the same code.

**The guard is structural, not a repeated run.** The handoff asked for a
repeated `cargo test --workspace` in the gate set; measurement showed that
detects this defect at a rate set by machine load, so a test now scans every
`crates/*/tests/**.rs` file for the co-occurrence of `SystemTime::now()` and
`create_dir_all` and fails deterministically. Proven against a planted
regression in four separate files across three review rounds, including two
that no watch list named.

`DEC-007`'s procedure was also written into `.github/CONTRIBUTING.md` — the
first time it has existed outside an internal, gitignored handoff. That is the
part of this entry most likely to still matter in a year. Fix at the opening of 0.22.0: derive the suffix from process id plus
an atomic counter as well as the clock, or use a crate that guarantees a unique
directory, and add a repeated-workspace-run check to the gate set so the class
cannot return silently.

**A second property of that repeated-run gate, found 2026-08-27 during
`JS-003` round 2 and recorded here because this is the entry that created the
gate.** Three consecutive `cargo test --workspace` runs failed at the same
point with `SIGSEGV` in `peisear-notify`'s `dispatch_integration` — a target
untouched by that round. It is **not a defect and not noise**, and both halves
matter:

- **It is free memory, not load and not concurrency.** With ~3 GB free the same
  test binary segfaulted 5 times out of 5 run standalone, including under
  `--test-threads=1`. Once free memory rose to ~14 GB it passed 6 of 6 — with
  the machine's load average *higher* than during the failures. Under memory
  pressure a thread-stack page allocation can fail and surface as `SIGSEGV` in
  whatever frame happened to touch the new page; here it faulted inside
  `PathBuf::as_ref` under `tokio::fs::create_dir_all`, an innocuous frame with
  no unsafe code near it.
- **`cargo test -p <crate>` builds a different binary from
  `cargo test --workspace`** — different hash, different feature resolution.
  So *"it passes under `-p`"* can never by itself clear a workspace failure.
  That reasoning was offered in good faith and compared two artefacts.

**The distinguishing evidence is whether the same binary passes once memory
frees** — not whether it passes in isolation, and not whether it passes on a
fourth attempt. Retrying to green without establishing which of those is true
would convert this gate into the thing §10.13 exists to prevent: a green result
that means less than it appears to. Stopping and reporting was the correct
response, and is recorded as such.

---

### 10.14 The board's script tag was guarded by nothing — **closed**, after 0.26.0

`crates/peisear-web/src/components/issues.rs:142` emits
`<script src="/static/board.js" defer>`. Deleting that line and changing
nothing else left **`cargo test --workspace` reporting 178 passing**. The board
would have shipped with no drag-and-drop and no undo, and every gate green.

Found by planting during `REL-0.26.0`'s review, not by reading. `search.js`
carried the same gap with wider reach — its tag is in the app shell, so it is
on every authenticated page.

**A comment asserted the opposite.** `status_control.rs:485` said the board's
tag was pinned by `boards_per_card_control_renders_unchanged`; that test
asserts the board's route and never looks for `board.js`. This is the second
time in this project a document has described a test's coverage and been wrong
about it — the first cost RFC 003 a rewrite. **A comment is the one artefact
here with no guard**, which is the whole reason this entry names the mechanism
rather than only the defect.

*Closed after 0.26.0* (RFC 005 §12, handoff `QA-003`): three HTTP-level
assertions, one per file, each asserting `defer` as well as `src`, each proven
against its own planted deletion. A scan over `static/` was rejected — it would
extend itself to a fourth file for free but would pass on a tag emitted inside
a branch that never renders, which is most of what can go wrong. The residual
— a fourth JavaScript file added later gets no assertion automatically — is
recorded in the guarding test's own doc comment rather than built for.

---

### 10.15 The shipped JavaScript is executed by almost no test — **open; the gap is permanent, its size is not**

> **Three gates now, 0.47.0 (`GATE-006`).** `drag-outcome-gate.mjs` joins the
> overflow gate and the mousedown trap in the same CI job, on port `4175`,
> and it is the first to assert **what the scripts do** rather than how the
> browser treats them: on `calendar.js` and `plan.js`, that a drop's stored
> effect lands, that the live region **receives** its outcome text, and that
> the undo toast is the next Tab stop. **Three properties across two of the
> five files**, against 1,909 lines — so *almost* still holds, and the entry
> stays open. **What changed is that the residue is now named rather than
> uncounted**: the remainder is this entry's own paragraph below, and a real
> OS-level drag gesture, declined with its capability gap recorded.

> **Amended 2026-10-08 (0.44.0), and the title changed with it.** This read
> *"executed by no test"* for eighteen releases and that is no longer true.
> **`browser-checks/undo-mousedown-trap.mjs` executes the shipped scripts in
> a real browser** (`DM-TEST-001` item 6, wired by `DM-TEST-002` §2 into the
> job the overflow gate already pays for). Caught by the 0.44.0 sweep's
> **pass 2** — *entries whose status cites a scope the release changed* —
> which is the pass that exists because nothing in this release touched this
> entry.
>
> **What it covers is one property on three surfaces**: that a real
> `mousedown` plus a small pointer movement on the undo button is read as a
> click and not a drag-start, which is `A11Y-005`'s defect. `dm.js` is
> excluded because its target has no `draggable` ancestor and so has no trap
> to guard against. **Measured 0.44.0: five files, 1,909 lines.** Against
> that, one property on three of them is close to nothing — hence *almost*,
> and hence the entry stays open.
>
> **This does not reverse RFC 011.** That RFC weighed a JavaScript **test
> harness** and declined it, and the decision stands. This is a single-purpose
> script on the CDP harness the overflow gate already uses, written because
> the property is one **no source scan can observe** — the browser's own
> drag-versus-click decision. The distinction to keep: *a gate for a named
> property a scan cannot reach* is not *a harness for the scripts*.
>
> **The named remainder, recorded 0.47.0 (`GATE-005`) so it is not
> re-proposed.** A **real, OS-level drag gesture** — native
> `dragstart`/`dragover`/`drop` produced by low-level pointer input rather
> than an in-page synthetic `DragEvent` — **needs a CDP domain `cdp.mjs` does
> not wrap**: `Input.setInterceptDrags`/`Input.dispatchDragEvent`, confirmed
> absent. Building it is **adding a capability**, not writing a script against
> existing ones. **Declined, not deferred by silence**: a gate on the drop's
> *stored effect*, using the synthetic-`DragEvent` technique
> `undo-mousedown-trap.mjs` already relies on for its own setup, closes most
> of what it would at a fraction of the cost — and the residue, native
> drag-detection fidelity, has **no known instance of mattering in this
> project**. **If it is ever wanted, that is the owner's capability decision.**
>
> **And the companion instrument is a scan, not an execution.**
> `undo_toast_attachment_scan` (9 tests) reads `static/*.js` and pins what
> `showUndoInline` is **written** to do. It is in this entry's class, not out
> of it: if the chain were correct and something else detached the region, it
> would still pass. `FR-DM-006` names both instruments and this limit in its
> own acceptance line, so a reader meeting that `Met` is not left to infer
> coverage from it — the inference this entry exists to prevent. *Count
> corrected at `VIEW-003` (0.62.0), then again at `FOCUS-001` (0.62.0) —
> see the note beside `FR-DM-006`'s own citation above.*

0.26.0 is the first release where user-visible behaviour lives in code the test
suite never runs. `static/dm.js` and `static/board.js` carry the in-place
status update, the 5-second undo, the conflict path, and the fallback to the
plain form. The harness drives HTTP; it does not execute scripts.

What the suite does assert: the endpoints these scripts call, the response
shape they depend on (`200` with `updated_at`), the copy they render, the
`<script>` tags that load them (§10.14), and the no-JavaScript path that works
without them. What it cannot assert is that the scripts do what they say.

**This is stated in the changelog as a fact rather than a caveat**, and it is
recorded here rather than left implicit, because the alternative is a reader
inferring coverage from a green gate — the same inference §10.13 punished.

> **Amended 2026-09-24. The paragraph below is kept as written and it is no
> longer accurate.** It called the residue "DOM mechanics, where a failure is
> immediate and local rather than subtle and conditional", and it described
> three scripts. Both halves have been overtaken, and the second one was
> falsified rather than merely outgrown.
>
> **The body doubled in four releases.** At 0.33.0, when this was declared
> permanent: three files, 820 lines. At 0.37.0: **five files, 1,663 lines** —
> `plan.js` (`PLAN-002`, 0.35.0) and `calendar.js` (`CAL-003`, 0.36.0) together
> are larger than the three that preceded them.
>
> **And a failure in it was neither immediate nor local.** `PLAN-002` round 1
> shipped a row marker that never flipped, so a second drag of the *same* row
> was silently refused until a page reload. It passed `fmt`, `clippy`, 262
> tests, `BROWSER-001` at 90/90 and a four-screenshot evidence run, and arrived
> as a finished package. Behind it sat a stale form action that would have
> diverged the client from the server **with a toast reporting success** —
> subtle and conditional, the two words the old paragraph used to say this
> could not happen.
>
> **What does not change: the decision not to buy a tool.** RFC 011 weighed a
> JavaScript harness and declined it, and nothing here reverses that. What
> changes is the honest description of what is being carried, and the
> recording of what has actually caught something.
>
> **The compensating controls, and the evidence for each.** Two required
> evidence runs have each caught one defect that no gate could:
>
> | control | what it caught |
> |---|---|
> | **the no-reload sequence run** — act on the same element twice, then undo, then reload once and confirm the server agrees | `PLAN-002` round 1's marker, above. A run that reloads between actions verifies two first actions, not a round trip |
> | **the before-and-after rendering check** — computed style for the same data, before and after a markup change | `CAL-003`'s `h-full`, a class never used in this codebase, so the purged stylesheet had never emitted it and a block's height silently collapsed from 59.875 px to 20 px |
>
> Both are now written down in `docs/static-js-verification.md`, alongside
> the rest of the documentation, rather than living in whichever handoff
> last remembered to ask. *It lived beside the files it governs until
> `STATIC-001` (0.38.0): `static/` is served in full, so a document about
> what the suite does not cover would have been a public URL on every
> deployment.*
>
> *One figure corrected in passing: I said in review that the sequence run had
> caught a defect "twice". It has caught one. The second catch was the
> rendering check — a different instrument.*

*Scheduled 2026-08-27, RFC 011; reviewed at 0.32.0; the programme complete at
0.33.0.* **The entry stays open, permanently and by decision.** What remains in
the three scripts is DOM mechanics: the movable policy moved (`JS-003`), the
fallback boundary's shape is pinned (`JS-002`), step 3 was withdrawn because the
rule it would have covered was a client-side cover for a server guarantee now
asserted directly (`DEC-052`, `LOCK-001`), and step 4 bought a browser for
layout, not for this residue. A residue that cannot shrink further is recorded
as such rather than re-scheduled; the earlier wording below is kept as the
route.

**The approach is to shrink it rather than buy a tool to point at it.** Policy
becomes data in the JSON island the scripts already read, tested in Rust. What
remains uncovered is DOM mechanics, where a failure is immediate and local
rather than subtle and conditional.

That is this project's own pattern inverted back: RFC 006 moved copy to a
message table, `QA-019` moved `updated_at` to one authority, `HLT-001` returned
the set rather than re-deriving it. **Move the fact to where it can be checked
— do not add a checker where the fact is.** A browser harness would be the
first time this project chose the second.

#### The argument this entry used to make was wrong

*Corrected at 0.29.0 by `JS-001`, and left visible rather than quietly
rewritten.* This entry read:

> `dm.js` measures 36 decision points against 24 DOM operations — it is more
> *policy* than mechanics.

**The 36 was mine and it was wrong.** It counted `return` and `throw`
statements as decisions. `JS-001` traced every branch in all three scripts:

| | decisions | guard clauses | mechanics | **movable** | DOM ops |
|---|---|---|---|---|---|
| `dm.js` at 0.28.0 | 23 | 12 | 5 | **6** | 24 |
| `board.js` at 0.28.0 | 22 | 12 | 1 | **9** | 29 |
| `dm.js` at 0.29.0 | 23 | 12 | 9 | **2** | 25 |
| `board.js` at 0.29.0 | 25 | 12 | 12 | **1** | 29 |

So these files were **more than half guard clauses**, not "more policy than
mechanics." The premise the shrink plan was sold on did not survive its own
first audit — and the audit was commissioned precisely because the plan rested
on an estimate, with the handoff saying in as many words that finding the
movable fraction small would be the most useful outcome it could have.

**And the one rule this entry most wanted to move cannot move.** `dm.js`'s
fallback boundary — *falling back to a native submit is correct before the
server has applied the change and wrong after* — is not a value anywhere. It is
a fact about which `catch` is nested inside which. Extracting it to a flag would
make it legible and no more testable, because the branch would stay in
JavaScript and a Rust test would assert something no shipped code consults.
**Legibility is not testability**, and that distinction is the most useful thing
this gap has produced.

`JS-002` therefore pinned the *shape* instead: `dm_fallback_boundary_scan`
asserts that `applyChange` exists, carries a `try` at its **own** depth, and
never calls `fallback(`. It does not test that the boundary works — it makes the
flattening that would break it unconstructible, the same claim
`test_harness_scan` makes about clock-derived temp paths. **Named limit**: a
*narrowed* top-level `try` still passes; closing that needs a second
depth-counting pass, and it is recorded in the module's own doc comment rather
than only in the RFC.

#### What actually moved

**0.29.0, `JS-003`** — the `409`/other-failure/malformed-body classification was
written three times across the two scripts and once in Rust, where it is true.
It now lives in the copy island both scripts already read, built by one shared
function, with `conflictStatus` derived from a real `AppError::
OptimisticLockConflict` rather than written as a literal. **The literal `409`
appears in neither `.js` file.**

**Combined movable sites: 15 → 3.** A real reduction, not a recount — what
remains is correctly mechanics, because once the policy is data the script only
looks up, the lookup *is* mechanics.

Two of the three residual sites sit behind the fallback boundary that does not
survive extraction; the third is `board.js`'s stale-lock-value guard at drop
time, a separate concern. **None is a realistic candidate for a further move**,
which is a more useful thing to know than the count.

`JS-003` also closed a latent defect it did not set out to find: `board.js`
passed a malformed `2xx` body over in silence, leaving the card moved and its
lock value stale, so the *next* drag would surface an unexplained conflict.
`dm.js` announced the same case. One rule now, two actions — different because
only one surface has a form to fall back to.

**That fix required new copy, and the reason is worth keeping.** The obvious
move was to reuse the existing *"could not be completed"* message. It asserts
two things the code cannot support: the server returned `2xx`, so the mutation
may well have applied, and the reload that same outcome triggers can show the
card in its **new** column moments after announcing it was returned to the old
one. `BoardUnconfirmedMessage` and `StatusChangeUndoUnconfirmedMessage` say only
what is known — *"may not have completed"*. An assertive live region stating a
false outcome is a worse failure than the silence it replaced, and this product
is scrupulous about that everywhere else (`FR-HLT-005`/`006`, `NFR-LANG-002`).

**On the counts in the table above.** The DOM-operation figure is
**measurement-method sensitive**: `dm.js` reads 24 or 25 depending on the grep,
across a re-read in which no DOM call was added or removed. Do not treat a ±1
as a regression. It is recorded because the alternative is someone re-deriving
it later, getting the other number, and looking for a change that never
happened.

#### Remaining schedule

| Step | Release | What |
|---|---|---|
| 1, 1b | 0.29.0 | ✅ Inventory; pin the fallback boundary's shape |
| 2 | 0.30.0 | ✅ One authority for response classification (`JS-003`) |
| 3 | ~~0.31.0~~ **withdrawn** (`DEC-052`) | `board.js`'s stale-card rule was **mis-classified**: not policy, but a client-side cover for a server guarantee — every board card carries a non-empty lock value. `LOCK-001` (0.33.0) asserts that guarantee directly, one test, scoped per card. **`search.js` remains excluded** — its two "movable" rules fail the *purpose*: the server has no query-length floor, so moving `MIN_QUERY_LENGTH` would **invent** a second authority rather than remove one |
| 4 | 0.32.0 (decided), **0.33.0 (shipped)** | ✅ **Answered, and the premise inverted.** A browser buys little for the JavaScript residue and a great deal for **layout** — four defects in three days, none reachable otherwise. `BROWSER-001` gates horizontal overflow: **eighteen pages × five widths** after `BROWSER-002`, `LAYOUT-005` and `LAYOUT-008`, one assertion, **a CI job rather than a `cargo test`**, so no contributor's workspace run needs a browser. Watched red by four planted defects before it was trusted. **What it sees is exactly its fixture and its page list** — four times in 0.33.0 that was the gap (`§10.25`) |

Step 2 shipped in 0.30.0. *An earlier edit to this entry said it "landed
in 0.29.0 rather than 0.30.0 — the only item on this plan to arrive early."
That was wrong*: `JS-003` merged after the 0.29.0 release commit. The original
0.30.0 target was correct and the correction introduced the error, in both this
entry and RFC 011's own schedule table.

**One question step 4 should carry, added 2026-08-27.** Every reloading outcome
announces into an assertive live region and then immediately tears the document
down. Whether a screen reader finishes speaking first is not answerable by
source reading or by any test here, it is **pre-existing** rather than
introduced, and `NFR-A11Y-008` is the requirement those announcements exist to
satisfy. *Announced* is not *heard*. It is exactly the sort of thing a harness
could settle and this project's current tools cannot, so it belongs in the
evidence when the browser question is re-asked rather than in a backlog nobody
re-reads.

The mitigating property, unchanged throughout, is `DEC-021`: every JavaScript
path is an enhancement over a server-rendered path that is tested, so a total
failure of these files degrades to tested behaviour rather than to nothing.

---

### 10.16 The four structural guards have no CI job — **closed** 0.27.0, **reopened and re-closed** in 0.31.0

§9.1 states the convention adopted at 0.20.0: **a test crate without a CI job
does not exist.** `.github/workflows/test.yml` has a job for each of the
twenty `peisear-web` integration targets, and for `peisear-core`,
`peisear-auth`, `peisear-storage`, `peisear-i18n` and `peisear-notify`. It has
**no job running `cargo test -p peisear-web --lib`**, and none running
`cargo test -p peisear`.

That is where every structural guard this project has built actually lives:

| Guard | What it makes unconstructible | Runs in CI |
|---|---|---|
| `prose_scan` | user-visible English inside Rust (RFC 006) | **No** |
| `static_js_scan` | the same inside `static/*.js` (`BOARD-001`) | **No** |
| `test_harness_scan` | §10.13's clock-derived temp paths | **No** |
| `dec_007_scan` | the `DEC-007` block drifting from the workspace (`QA-004`) | **No** |

`DEC-007`'s command block in `.github/CONTRIBUTING.md` omits the same line, so
a contributor following the documented procedure does not run them either. They
execute only under `cargo test --workspace` — which **is** part of the release
gate, three times, so no release has shipped without them. The exposure is
per-pull-request and per-contributor, not per-release.

**`dec_007_scan` does not catch this, and the reason is already recorded.**
RFC 005 §13 notes the guard asserts each member appears as `-p <name>` but not
that the flags on that line are right for the crate. `peisear-web` appears
twenty times, via `--test` lines. This is that limit's first live instance
rather than a hypothetical, and it argues the limit is worth less tolerance
than it was given.

*Closed at 0.27.0* (RFC 005 §14, handoff `QA-005`). `peisear-web --lib` gained
a dedicated job named for the four guards it runs, so a red check names the
cause rather than the command; the facade joined the existing `test-libs` job,
whose comment already anticipated doctests. Both lines were added to the
`DEC-007` block.

**The fix that mattered was not the job.** `dec_007_scan` passed throughout,
because it asserted a crate's name appears in the block and `peisear-web`
appeared twenty times via `--test` lines — none of which run its own library
target. The guard now requires a line that is **not** a `--test <target>` line,
which generalises: any future member reached only through `--test` lines trips
the same assertion.

**And the block is now pinned to CI**, target by target (`QA-008`, `QA-009`).
Deleting the lib job, deleting any one of the twenty per-target jobs, or
disabling one with `if: false` each fail a test. `continue-on-error: true` does
not, deliberately: it means the job *runs* and its failure is not enforced,
which is a question about enforcement rather than coverage, and folding it in
would silently redefine what this guard claims.

Each step of that was found by planting the next-most-realistic way the
apparatus could lie, and each was found only because the previous one was
closed.

**Reopened 2026-08-27, found by `TT-002` and verified in review.** The guards
that closed this entry check **block → CI** — every target named in
`CONTRIBUTING.md`'s `DEC-007` block has a matching CI run line. **Nothing
checked filesystem → block.**

So a new `crates/*/tests/*.rs` file got no loop entry and no CI job, *silently*,
and ran only under `cargo test --workspace` — **which is the exact exposure this
entry was opened to describe.** Verified by deleting `touch_target`'s lines from
`CONTRIBUTING.md`: all three existing scans stayed green.

`TT-002` hit this and wired its own test file in by hand. The gap was that
nothing would have said otherwise.

**Re-closed in 0.31.0** by `dec_007_fs_scan`: every `crates/*/tests/*.rs`
appears in the `DEC-007` block. Combined with the existing block→CI scan, that
gives **filesystem → CI transitively**, which is the actual guarantee and is
stated in the module's own doc comment because it is not obvious from either
scan alone.

**One exemption, and it was verified rather than asserted.** A crate whose block
line is a bare `-p <crate>` needs no per-file entry, because that command
already runs every integration binary it has; only `peisear-web`'s per-target
shape needs each file named. The dev team confirmed this was load-bearing by
commenting out `peisear-i18n`'s bare line, watching all four of its files report
missing, and restoring it. **An exemption nobody has tried to break is a hole
with a comment next to it.**

*What this entry has now demonstrated twice:* a guard's own scope is a claim
about the product, and the scope is where the next gap opens — not in the rule.

---

> **Counts in prose, 0.40.0 (`REQ-001`).** The audit found four acceptance
> citations carrying stale test counts — `view_state` 5 → 9,
> `aggregate_privacy` 6 → 12, `status_control` 12 → 13, `board_keyboard` 6 → 7.
> They are corrected, and the shape is this entry's: **a number in prose goes
> stale on every release and nothing notices.** The counts are kept rather than
> removed because they make a citation checkable at a glance, and `REQ-001`'s
> sweep — which resolves every named target and could be extended to compare
> counts — is the thing that would keep them honest. Whether that sweep becomes
> a standing check is not decided.

> **A status that does not say which reading it assumes, 0.40.0 (`REQ-001`).**
> The audit's more valuable half was six requirements whose text admits two
> readings, where the recorded status silently took one. **`FR-SPR-004` was in
> that class and it cost two handoffs** — one shipped to `main` and half
> reverted, one written and withdrawn unbuilt. The others: `FR-CAL-007`'s
> *"these strings"* (fixed, `CAL-004`); `NFR-PRIV-005`'s *"Not implemented"*,
> which takes the stronger reading of *SHOULD additionally accept and verify*
> while several storage functions do scope by the caller; `FR-PLAN-004`, a
> **MAY** feature recorded as `Specified`, so an optional thing never built
> reads as a mandatory thing outstanding; and `NFR-A11Y-002`/`NFR-A11Y-004`,
> whose bare *"Partial."* states nothing to check against.
>
> **The obligation this adds**: where a requirement admits two readings, the
> status says which one it is recording against. Adding it to the four above is
> not scheduled — `NFR-A11Y-002` and `-004` need an audit to say anything at
> all, and that is a larger thing than a wording fix.
>
> **`FR-PLAN-004` resolved 2026-11-03, and leaving it unscheduled cost more
> than the wording fix would have.** Its status now reads per limb: the
> **MUST** half ships and is pinned, the **MAY** half is not built. It was
> filed here as a known two-reading status in 0.40.0 and left for twenty-two
> releases, during which it read as a mandatory thing outstanding — and it was
> carried as a candidate for release work on exactly that reading, twice, the
> second time into a `0.61.0` proposal. **"Not scheduled" was the right call
> for `NFR-A11Y-002`/`-004`, which need an audit; it was the wrong call for an
> entry needing one sentence.** `§10.34` instance 10 records it, and the
> distinction this adds is that a *filed* defect and a *missed* one are not the
> same failure: the first is a scheduling decision and can be reconsidered on
> its cost.

### 10.17 Assertions keep passing while no longer testing what they name — **open**, recorded at 0.31.0

**Eleven integration-test assertions were passing on markup other than their
own subject.** Found by `TT-003`'s sweep, each confirmed by planting a real
defect and watching the existing assertion stay green.

**Every one of them was correct when written.** None was broken by a commit.
They decayed because the page grew a *second* source of the string they checked:

| The check | What started also producing it |
|---|---|
| `contains("5") && contains("pt")` — a user's capacity | the Tailwind CDN URL `cdn.tailwindcss.com/3.4.15`, on every authenticated page |
| the Cancel link's `href="/projects"` | the navbar's own brand link, on every authenticated page |
| the breadcrumb's `/today` entry | the navbar's account-dropdown menu |
| the status segment's "Open"/"In Progress"/"Done" labels | `JS-003`'s copy island, added to the same page |
| the list row's `name="status"` | the filter toolbar's own `<select name="status">` |
| the Rhythm chip's "Throughput" | the same page's glossary section |
| a burndown cell's value `8` | the chart SVG's own y-axis tick labels |
| the board card's `min-h-11` | `TT-002`'s 139 other controls carrying the identical pair |

**This is a distinct class from anything else in this register.** `§10.13` is
tests colliding with each other. `§10.15` is code no test executes. This is
**tests that execute, pass, and no longer test what their name says** — and the
suite reports the same number either way.

**No gate detects it and none plausibly could.** A test that passes is
indistinguishable, from the outside, from a test that passes for the right
reason. The only detector found is the one this project already uses for
everything else: **plant the defect the assertion exists to catch, and confirm
it fails.** Every one of the eleven was found that way; two further candidates
were planted, found correctly scoped, and reported as clean.

**Recorded, not scheduled.** There is no work item here — the eleven are fixed,
and a rule saying *"scope every assertion"* would be advice, not a guard. What
this entry is for is the next person writing `body.contains(...)`: the string
you are checking may not be unique to the thing you are checking, it may not
have been unique for some time, and **nothing will tell you.**

*The two mechanisms seen so far are worth naming*, because both are ordinary
and neither looks like a hazard while you are doing it: **adding copy to a
shared page** (the copy island, the glossary, the navbar), and **making many
controls identical** (`TT-002`'s own 139). A feature that makes the product more
consistent makes its assertions less specific, and that is not a trade anyone
weighs at the time.

---

**An expectation built by the function under test — `COV-001`, 0.46.0.** The
sharpest instance of this class so far, and it never shipped: a test for
`NFR-PRIV-002`'s tooltip asserted the rendered `title=` against
`Locale::English.render(MessageKey::WorkloadTitle { … })`. **A capacity leak
planted inside that same arm left the test green**, because both sides of the
comparison were produced by the code being checked. Rewritten to a literal —
the choice `assert_no_capacity_leak` already makes for its four banned
strings.
**The instrument that caught it is worth more than the fix**: planting into
**the thing the expectation is derived from**, rather than into the code under
test. A test whose expectation shares a source with its subject cannot fail
for the reason it names, and no amount of planting into the *subject* reveals
that. Found by the dev team in its own draft, before review.

**An instrument that read past its own subject — `GATE-006`, 0.47.0.** A
browser gate's stored-effect check reported a drop as having failed when it
had succeeded. The cause was in the check:
`after.split('id="backlog-heading"')[1].slice(0, 2000)` took a **fixed
2000-character window**, which against an *empty* backlog's short "no issues"
copy **ran past `</section>` and read the next section's content as the
backlog's own**. Bounded to `</section>` instead of a character count, and the
drop had been working throughout.
**This is the class's inverse and belongs beside it.** `§10.17`'s usual shape
is an assertion that cannot fail; this is one that **failed for a reason
outside its subject** — a false positive rather than a false negative, and the
more dangerous direction in a gate, because it accuses the product. **Caught
by reading what the check actually scraped**, and reported as the gate's bug
rather than escalated as the product's.

### 10.18 Authenticated pages scroll horizontally when the signed-in email is long — **closed** by `LAYOUT-001`, 0.32.0

**Horizontal overflow on every authenticated page, at every viewport width** —
but **only for accounts whose email address is long and has no break
opportunity.** Measured on a live instance by stripping the fix:

| Address length | Overflow |
|---|---|
| 21 chars | **0** |
| 33 chars | **49 px** |
| 47 chars | **137 px** |

*The conditional half of that sentence was missing when this entry was first
written, and the omission was mine.* The original read *"~17 px on every
authenticated page, at every viewport width"* and *"it has shipped in every
release"*, generalised from **one** scratch account whose address happened to be
~30 characters. I saw a stable number across three viewport widths and read
"independent of viewport" as "independent of everything." **The dev team varied
the input and found the dependence** — the discipline this project applies to
guards, applied to a finding.

**Cause**: `li.menu-title` in the account dropdown (`components/layout.rs`)
wraps the user's email. It is a flex item, and **a flex item's default minimum
width is its content's minimum**; an email has no spaces, and `.`/`@` are not
break opportunities, so its minimum is the whole string. When that exceeds the
menu's `w-48`, the `<li>` escapes the `<ul>` instead of shrinking.

**`visibility: hidden` is why the escape reaches the scroll extent, and is not
why it escapes.** A closed dropdown keeps its box; that part of the original
diagnosis held. `dropdown-end` was suspected and is **not** at fault —
`inset-inline-end: 0` right-aligns the closed menu correctly at every width.

**Fixed** by `min-w-0 overflow-hidden` on the `<li>` and `truncate` on the span,
which also stops a long email spilling past the menu's border when it is *open*.

It is worth being exact about why nothing caught it:

- **No test in this project can observe it.** It is a layout fact, and the suite
  drives HTTP and reads markup.
- **`§10.15` is not it.** That gap is about JavaScript being unexecuted. This is
  CSS, executed correctly, doing what it is specified to do.
- **Source review cannot find it.** Nothing in the markup is wrong. The defect
  is in what `visibility: hidden` does and does not do, which is a fact about
  the layout engine, not about this file.

*Severity is low* — every affected page is usable and nothing is unreachable.
**Its value is as evidence**: it is the first defect this project has found that
no discipline already in use could have found, and it was found in the first
hour of looking at the rendered product.

**And its correction is the second piece of evidence.** A browser found the
defect; a browser *and a varied input* found what actually caused it and how
narrow it was. Looking once is better than not looking. Looking once and
generalising from a single account is how the overclaim in the first version of
this entry happened.

---

### 10.19 The adjacency guarantee is narrower than recorded — **closed**, `TT-005`, 0.34.0

> **Closed 2026-09-16, and half of the entry below is withdrawn.** The `join`
> row is real and reproduces on every tree tried. **The two `<summary>` rows
> are withdrawn**: they could not be reproduced on `HEAD`, and — the step that
> settles it — they could not be reproduced on **`221e074`, the 2026-09-06 tree
> they were measured from**, rebuilt and served with the CDN stylesheets it
> shipped with, styling confirmed applied before each measurement. Two
> independent probes, four widths, `<details>` closed and open, board and list.
> Zero non-`join` pairs on either tree.
>
> The instrument was validated on **both** trees by planting a `<summary>`
> overlap of computed size and finding it — 244 × 22.5 px on `HEAD`, 244 × 16 px
> on `221e074`, the second being 16 px because `TT-004` had not yet grown that
> summary. So the probe sees this exact pair shape on that tree when one exists.
>
> **This is `§10.21`'s shape a second time**, and the lesson is the same one:
> an overlap number produced by a geometry sweep is not evidence until the
> sweep has been shown to find a known positive on the same tree. `§10.21` was
> one artefact; two makes it a pattern, and it is why `§17.8` now records a
> decision not to gate overlap.
>
> **What produced the original numbers is still not identified.** `TT-005`'s
> package offers hidden content inside a closed `<details>`, which matches the
> heights (16 px and 5 px) and not the widths (34.7 and 20.2 against 95.1,
> 112.5, 133.9). A 16 px height is simply an ungrown `<summary>`, so that half
> of the match is weak evidence. Recorded as unexplained rather than explained,
> because the difference matters.
>
> **The remedy is in the requirement, not the product.** `NFR-A11Y-007`'s
> adjacency clause now carves out members of one segmented group with
> deliberately collapsed borders. A rule that fails on a correct tree gets
> weakened until it passes; naming the case is the alternative to that.
>
> *Original entry, left as written:*

`DEC-049` clause 4 says a grown control inside a container with a positive CSS
`gap` satisfies the adjacency clause with no further verification. **That is
true, and it is not the whole tree.**

Measured across eight pages, comparing every pair of interactive bounding boxes:
five pages have **zero** overlaps; three have real ones.

| Overlap | Where |
|---|---|
| `join-item` ↔ `join-item`, **1 px × 44 px** | project detail, board, issue detail |
| `<summary>` ↔ `a.block`, **34.7 × 16 px** | project detail, board |
| `<summary>` ↔ `button.btn-xs`, **20.2 × 5 px** | project detail, board |

**Why the reasoning missed it.** `TT-001` §3.2 established that a positive
flex/grid `gap` cannot be consumed by a growing child. Correct — and **`join`
does not use a gap. It collapses adjacent borders with a negative margin**, so
two 44 px targets share a 1 px column by design. The argument was promoted into
`DEC-049` as though it covered every adjacency in the tree; it covers
gap-separated clusters.

**Practical severity is very low.** A 1 px seam between visually contiguous
segmented buttons harms nobody, and this is what WCAG's own spacing exception
exists to tolerate. **The recorded guarantee was still wrong**, and a
requirement that overstates what has been verified is the specific failure this
register exists to prevent.

The `<summary>` pairs are larger and less obviously benign; they are worth a
look before anyone asserts they are harmless.

---

### 10.21 An empty-text anchor overlaps the issue-row link — **closed, not a defect**

*Recorded 2026-09-08 as a 314 × 36.5 px overlap, content-dependent and open.*
**Re-measured 2026-09-10: it is not a defect. It was my measurement.**

**The anchor is a health-indicator basis link inside a closed `<details>`.** Its
`innerText` reads empty because it is not rendered — which is why it looked like
an "empty-text anchor" — and `getBoundingClientRect` **still reports the geometry
it would occupy if opened.** `TT-004` had already found this exact artefact and
corrected for it with `checkVisibility({checkVisibilityCSS: true,
checkOpacity: true})`. **My sweep predated that correction and never gained it.**

Measured both ways, same page, same fixture:

| | 390 px | 1280 px |
|---|---|---|
| No visibility filter (as I ran it) | 4 overlaps | 8 overlaps |
| With `checkVisibility` | **1** | **1** |

The survivor at both widths is `join-item ↔ join-item`, 1 × 44 px — `§10.19`'s
known, benign border collapse. **So the tree has exactly one overlap, and it is
the one already understood.**

*This is the third false reading my own measurements have produced.* The other
two were escaping errors during `ASSET-001`, caught before they reached a record.
**This one reached the register and stood for two days.** The pattern is the same
each time: a matcher or filter I had not validated against a known positive, used
to check someone else's work — and here the correction was already in the project,
found by `TT-004`, and I did not apply it.

**It changes a downstream judgement.** RFC 011 step 4 ranked an overlap gate last
because *"its measurement artefacts are not understood."* They now are: one
artefact class — unrendered content reporting layout geometry — with a one-call
fix, and with it applied the tree is clean but for a 1 px seam. **An overlap gate
is more tractable than step 4 assumed.**
---

### 10.25 Unbreakable user text overflows thirteen surfaces, in three shapes — **closed in tree**, 0.33.0; found 2026-09-12

A title, project name, team name or display name containing a long run with no
space widened the page on nine surfaces. **The defects come in two shapes whose
remedies are not interchangeable**, and that — not the count — is the finding:

| Shape | What is too wide | Remedy | Sites |
|---|---|---|---|
| **A** | the *box* — a flex or grid item whose `min-width: auto` lets its content set its size | `min-w-0` **and** a break opportunity; `break-words` alone is defined not to affect min-content size | board columns (`§10.24`), issue detail `h1`, team detail's wrapper, the navbar's menu title (`§10.18`) |
| **B** | the *text* — an ordinary block whose box is already right | `break-words` only; `min-w-0` is a no-op | both delete interstitials, search rows, teams list, project calendar, the `/today` and `/settings` subtitles |
| **C** | the *container* — `inline-flex` (or any shrink-to-fit box) sizing itself to its text's min-content | `overflow-wrap: anywhere` on the text — the one property that adds break opportunities to min-content; `min-w-0` and `break-words` are both inert | the issue form's workload chips (`LAYOUT-008`) |

**Applying the wrong remedy is silent in both directions**, and one site in
committed code already carried the wrong one before this work. The rule is
recorded once, in `components.rs`, and deliberately not source-guarded: which
text is user-supplied is not a property a scan can read from a class string.
**The guard is the gate's fixture** — and that is where the three lessons of
this entry came from:

- `BROWSER-001` was green on a tree with three of these defects because its
  fixture title had a space at every point (`BROWSER-002`).
- It was green on project calendar and team detail because neither was in its
  page list (`LAYOUT-005`).
- It was green on the two subtitles because its fixture *display name* had a
  space at every point (`LAYOUT-007`).

**What the gate sees is exactly its fixture and its page list.** The fixture now
carries a 64-character unbroken run in the issue title, project name, team name
display name, sprint name and sprint goal; the list is **nineteen** pages
(eighteen until 0.39.0, when `SPRINT-005` added a completed sprint's detail
page so the gate could reach the reopen control and the two record headings —
a page added, not swapped, since the planned sprint's plan page carries the
backlog and its drag controls).

**`overflow-wrap: anywhere` was tested as a single universal remedy and
rejected**: with every existing remedy stripped it clears nine of thirteen
sites alone and fails on a `line-clamp` title and on a `<select>`. One class
would move the exception list, not remove it.

*State*: all thirteen sites closed in tree (`§10.24`, `LAYOUT-004`, `LAYOUT-005`,
`LAYOUT-007`, `LAYOUT-008`), each watched red then green. A sweep of every
route at four widths with an unbroken run in every user-text field found no
further site (2026-09-12).

### 10.26 Every page overflows a 320 px phone when the display name is 21 characters — **closed in tree** by `LAYOUT-006`, 0.33.0

Found by `BROWSER-002`'s first run at 320 px: every page, 24 px, a constant.
**A third mechanism**, neither of `§10.25`'s shapes — nothing unbreakable, a
navigation row whose combined content minimum exceeded the viewport because its
right-hand block was `flex-none`, our own class. `min-w-0` was inert at every
level of the nesting until that was removed, which the dev team established by
injection rather than by reading.

The design decision, made in the handoff rather than in the code: **the account
control shows the name at every width and gives it up with an ellipsis only when
the row cannot otherwise fit** — no breakpoint, no character limit, nothing
hidden on phones. The touch target's own 44 px floor is what the name cannot
shrink past. Measured: truncated at 320 only; whole at 360 and above; an
80-character name whole at 1280.

**This is the defect 320 px exists to catch**: with the new fixture the board
defect that originally justified the width already fails at 390, so the width's
case is this entry, not `§10.24`. The gate holds it — the pre-fix navbar planted
back in fails fourteen cells, all at 320, none elsewhere.

### 10.27 Page header rows squeeze the title instead of wrapping — **closed in tree**, `LAYOUT-009`, 0.34.0; found 2026-09-12

Sprint detail's header is a flex row — title left, actions right — that never
wraps. With an **ordinary** sprint name at 320 px the title column is 54 px
wide and the `h1` runs eight lines; at 390, four. Issue detail has the same
shape and gives a 43-character title 143 px and four lines at 320, which
`LAYOUT-004`'s review accepted as existing layout without measuring it.

Not `§10.25`: nothing here is unbreakable. It is `§10.20`'s mechanism — a row
that cannot wrap — on a header, and it **passes the overflow gate**, because
nothing overflows and nothing is clipped. Worth recording for that reason
alone: 90 green cells say the page does not scroll sideways, and say nothing
about whether it reads.

The decision is in `LAYOUT-009`: when the row cannot fit both, the actions
drop below the title; no breakpoint. **Closed in tree at 0.34.0** across all
three headers of this shape — issue detail and sprint detail (`b458943`),
team detail (`fbe5a6b`). Measured with ordinary names: at 320 px each title
goes from 54–193 px and three to eleven lines to the full content width and
two lines, with every control still 44 px. Desktop is untouched on issue
detail and team detail; on sprint detail the actions drop at 768 px too,
because four controls and a title do not share a line there — accepted,
since the alternative is the breakpoint this decision rules out.

**A sweep of every `justify-between` row in `components/` found no fourth
site**, and the two exclusions that needed checking were checked rather than
read off the markup: the inbox row pairs a control with *system copy* (a
notification's title is rendered from the message table with no user-supplied
parameter, at both of its two constructors), and the sprint-plan rows bound
their title with `truncate` inside `min-w-0 flex-1` — one line, ellipsised,
the breadcrumb's strategy. The teams and sprints list rows pair user text
with a **badge**, not an action: the title keeps 71–74 % of the row against
sprint detail's 19 %, and the row itself is the link.

### 10.28 The touch-target guard's doc denies its own exception list — **closed**, `TT-006`, 0.34.0; found 2026-09-12

`touch_target_scan.rs`'s module doc says **"No exception list"** in bold, and
adds that needing one *"is a finding to report, not a line to add"*. Since
`TT-004` the module has carried `is_named_escalation_exclusion`, two
class-string arms covering the three call sites `DEC-050` excluded by design.

**The list is not the defect.** It was escalated as a finding, decided by the
owner, kept to two entries, and documented with a reason per arm and a note
that closing either is a decision rather than the guard's to make — all of
which is what the denied paragraph asked for. It sits 470 lines below that
paragraph, which never mentions it.

**The defect is that the guard's own description is stricter than the guard**,
in the file a reader opens to learn what the rule is. `§10.14` was a script tag
guarded by nothing; `§10.16` was a comment claiming a test that did not exist.
This is the same class pointed at the apparatus rather than the product, and it
was found by reading the guard for an unrelated reason — which is how six of
this register's entries were found.

`TT-006` corrected the paragraph and the count did not move. It splits the claim
the way the code does — the size clause needs no allowances, the coverage clause
has one declared exception and two named escalation exclusions — keeps the
`checkbox-xs` reasoning, points at the predicate, and **records the old
paragraph's own prediction coming true** rather than overwriting it: a future
change did need an allowance, it was reported as a finding, the decision was
taken, and a line was added. The failure was the denial, not the list.

### 10.29 An `ORDER BY` whose terms do not determine an order — **closed**, `ORD-001`/`PLAN-003`/`ORD-002`/`ORD-003`, 0.38.0; found 2026-09-23

Four ordering defects in two days, in two shapes with one cause: **a query
asked to order by something that does not carry the order it looks like it
carries.**

**Shape one — a TEXT column ordered as though alphabetical order meant
something.** Three instances:

| where | term | what users saw |
|---|---|---|
| the default issue list | `status ASC` | SQLite orders `done, in_progress, open` — **Done at the top, Open at the bottom** |
| the sprint-plan backlog | `priority DESC` | `urgent, medium, low, high` — **`high` last, below `low`**, on the screen for choosing what to work on next |
| a sprint's issue list | `status ASC` | Done first, on both surfaces that render it |

**Shape two — a timestamp with one-second resolution, and SQLite returns ties
in scan order, oldest first.** **22 orderings carried no tiebreak**, of which
three resolved *a user's current capacity* with `… DESC LIMIT 1` and so
returned the **superseded** value rather than merely a wrong order.

> **Correction, 2026-09-24, from `REL-0.38.0`'s review.** This paragraph read
> *"Every `DESC` ordering therefore read backwards within a tie. 22 sites."*
> **That is wider than the evidence.** 22 orderings lacked a tiebreak; how many
> *rendered* backwards was never measured, and at least one did not — the
> dev team drove the released 0.37.0 binary and found the team sprint list
> already newest-first, because a reverse walk of `idx_sprints_team_dates`
> returns ties in `rowid DESC` by accident of the plan. Reproduced: three
> sprints sharing a `created_at`, ordered `starts_on DESC, created_at DESC`
> with no tiebreak, come back newest first. The tiebreak is still right there —
> it makes an accident of the query plan into a stated property — but it
> changed no rendered order. **The defect this entry records is that the terms
> did not determine an order, which is true of all 22; what each one displayed
> was measured for four of them.** This is the eighth conclusion in that
> release cycle written wider than its search, and the only one written inside
> the entry recording that shape.

**None of this was found by the suite, and none of it could have been.** The
first was found by reading `position` during a design review of a different
feature; the second by enumerating the first's blast radius; the third and
fourth by the dev team while implementing the second. **No test referenced
`position` at all**, and none pinned any of the four orders — which is why
three of them had shipped since `PLAN-001` or earlier and one since `0001`.
`§10.27`'s lesson in a third place: a gate that checks a property cannot see a
property nobody stated.

**The register's own shape held again.** Three of the four were found by the
dev team, two of them by declining to follow an instruction of mine that was
wrong — `ORD-001`'s §6 asserted a before-state that was not true, and
`ORD-002`'s §1 enumerated two column names while calling the result *every
timestamp ordering*. The fourth, `issues_in_sprint`, was found and
**deliberately left alone** as a different defect rather than folded into a
timestamp handoff.

**What closes it.** Severity and status order are each written exactly once, in
`Priority::severity_rank` and `IssueStatus::lifecycle_rank`, in Rust, because a
SQL `CASE` would write the order a second time in a second language. Every
timestamp ordering carries an explicit `rowid` tiebreak in the matching
direction — including the two `ASC` sites that were correct only by accident,
which are now correct on purpose. `position`, which ordered two surfaces by a
number nobody chose, is gone.

**No fourth instance of shape one exists**: every `ORDER BY` in `crates/` was
enumerated case-insensitively and classified, and the Rust sorts with it. The
remaining non-numeric orderings are names, where alphabetical *is* the meaning,
and one role ordering written as an explicit SQL `CASE` — correct today, and
the shape to watch on the day anything in Rust needs role order.

**Not closed by a new check**, deliberately. Three instances in one file family,
all now fixed, with the enumeration recorded above, is a smaller thing than a
guard that would have to understand which columns carry meaning in their
sort order.

**What it did close is a gap in the record.** The external design specification
— the document describing what each screen presents — stated the *contents* of
every list and the *order* of none, so not one of these four was a divergence
from it and a reader checking the implementation against it would have found
every screen conformant. `§17.9` there opened and closed at 0.38.0; `§5.9` now
states each surface's order, once, as an obligation. **Nothing verifies those
lines** — they are readable, not executable, which is one more than existed and
fewer than a test.

### 10.30 A comment asserted a concurrency guarantee the code did not provide — **closed**, `CAP-001`, 0.38.0; found 2026-09-24

`user_capacities`'s module doc said the window between its overlap check and
its INSERT *"could"* admit a concurrent writer, and then closed it: **"for
peisear's single-process / WAL-serialized-write model this window is zero in
practice."** It was not zero. Twelve simultaneous saves stored **six**
overlapping rows — a state the same file, and migration `0009`, both describe
as impossible.

**The reasoning was wrong in a specific and instructive way.** WAL serializes
write *transactions*. The check was a `SELECT` on one pooled connection and the
INSERT a separate statement on another, with no transaction across them, so
there was nothing for WAL to serialize. The comment named the right hazard and
then dismissed it with a property that does not apply.

**The comment is the defect, not the race.** An acknowledged gap invites a
second look; a gap declared closed does not, and this one was declared closed
in `0009` and left for six releases. `§10.16` was a comment claiming a test
that did not exist and `§10.28` a guard's doc stricter than the guard — **this
is the third of that family and the first where the false claim was about
runtime behaviour rather than about the apparatus.**

**What closes it.** `insert` and `update` open `BEGIN IMMEDIATE`, take the
write lock *before* the check, and commit both together. The comment now opens
with **Correction**, quotes the retracted claim, states what WAL does and does
not serialize, and cites the measurement — the old claim left visible, which is
the more useful half.

**The survey it prompted found four more instances of the shape**, one of them
a guard whose failure leaves a team with no administrator, and one the
optimistic lock itself. Those are `RACE-001` and `RACE-002`, 0.39.0. **This
entry stays closed**; what the survey found is not this defect recurring but
the same mistake made independently in four places, which is the argument for
fixing them as a family rather than one at a time.

### 10.31 A deferred transaction failed writes that shared nothing — **closed**, `CAP-001`/`RACE-001`/`RACE-002`, 0.39.0; found 2026-09-24

A read-then-write transaction opened with a plain `BEGIN` is **deferred**: the
first `SELECT` takes a read snapshot and the write tries to upgrade to the
write lock. If another writer committed in between, SQLite fails the upgrade at
once with `SQLITE_BUSY_SNAPSHOT`, which **the busy timeout does not retry.**

**The cost was not the lost update it was found looking for.** Measured on the
issue write path: 64 concurrent status changes on **64 different issues**,
sharing no row —

| shape | result |
|---|---|
| deferred `BEGIN` | **6–16 of 64 succeeded; 48–58 failed** |
| `BEGIN IMMEDIATE` | **64 of 64 succeeded**, in 79–104 ms |

So the product answered a server error to three writes in four in a burst, on
rows with nothing in common, and the user was owed neither an error nor a
conflict. `RACE-002` §2 measured the user-visible half: eight racing issue
edits returned seven `500`s where a conflict was owed, while a project edit
returned eight `303`s and stored one.

**This reframes every performance number in the three handoffs that closed it.**
`CAP-001`, `RACE-001` and `RACE-002` each reported `BEGIN IMMEDIATE` as several
times slower than what it replaced under a saturating burst. On the paths that
were deferred read-then-write, **the faster baseline was faster because it gave
up**; the honest comparison is 104 ms against a failure. On the three
`RACE-001` sites, which were not in a transaction at all, the slowdown is
like-for-like and was reported as such.

**Closed, and the property is now stated.** Every read-then-write in
`peisear-storage` takes `BEGIN IMMEDIATE`; the three remaining plain `begin()`
calls (`teams::insert`, `issues::insert`, `issues::insert_sub_issue`) each
**begin with a write**, so they take the lock on their first statement and
cannot fail this way. **Nothing tests that**, and the obligation is therefore a
reader's: a transaction whose first statement is a `SELECT` and whose later
statement writes must be `IMMEDIATE`. `§17.9`'s lesson in a second place — the
rule is written down, which is one more than before and fewer than a check.

### 10.32 The gate's fixture does not exercise the branches its pages contain — **open**, recorded at 0.40.0

`BROWSER-001` sweeps nineteen pages at five widths. **A page can only overflow
on content it is rendering**, and the fixture has three times been found not to
render the branch a defect was sitting behind:

| found by | the branch the fixture did not reach |
|---|---|
| `GATE-001` (0.40.0) | the completed sprint had **no issues**, so its list was swept empty |
| `LAYOUT-010` (0.40.0) | the team had **no projects**, so the plan page's two `<select>`s held only *All projects* and *Anyone* — 729 px of unbreakable option text on a page the gate had swept since `BROWSER-001` |
| `LAYOUT-011` (0.40.0) | the issues are **unassigned**, so no assignee badge has ever rendered — 441 px, overflowing a **1280 px desktop** |

And a fourth, found while fixing the third and not yet behind a known defect:
**no fixture issue has planned dates**, so the calendar pages render **no
blocks**.

**Each was found by changing the fixture for another reason**, not by looking.
`LAYOUT-010`'s was the sharpest: the gate had reported 90 then 95 green cells
on that page for eleven releases, and could not have failed on it.

**This is `§10.27`'s lesson at one remove.** There, a gate could not see a
property nobody had stated. Here it sees the property and is pointed at data
that cannot exhibit it — **the check is right and its input is thin**, which
reads identically from the outside: a green cell.

**Why it stays open.** The remedy is not a rule; it is the discipline of asking
*what does this page render only sometimes?* for each of nineteen pages, and
`GATE-002` does that once for the branches now known. **It does not prevent the
fifth.** Making the fixture exercise every branch of every page is a larger
thing than the gate is worth, and a fixture that grew without bound would slow
every run for surfaces nobody has reason to doubt.

**What would close it** is a way to tell, from the artefact rather than from
someone remembering, that a swept page rendered the element it was swept for —
the shape of `GATE-001`'s fixture throwing when a title is absent, generalised.
Not designed, not scheduled; recorded so the fifth instance is not a surprise.

**Closing note, 0.40.0 — the campaign stops at `GATE-004`.** Five fixture
changes shipped in one release, **each one finding the next**: an empty sprint,
a team with no projects, unassigned issues, two unvisited calendar layouts, an
empty inbox. That is the pattern this entry warns about being run rather than
resisted. **After `GATE-004`, an unrendered branch or unvisited layout is
recorded in `browser-checks/README.md` and not chased** unless a defect turns
up behind it. **`GATE-004` was itself the rule's first test and was withdrawn
under it**: the inbox cannot be populated through any route — its only emitters
are the snapshot job's burnout detectors, which need an edge between snapshots
days apart — **and its rows carry no user text at all**, being fixed copy with
a count. The branch was not merely unreachable; it was worth less than the
handoff claimed, which was written from what the page sounded like rather than
from what it renders. Two are already on that list: a second assignee *name* (which
needs the team project's pages) and the team project's board, list and
calendar.

**The cost side got two numbers and they change the argument.** `GATE-002`
measured +3% for five cells, inside the run-to-run spread; `GATE-003` +11% for
twenty, outside it — about **+0.5% per cell** on a five-second gate. **Run time
is not what limits this fixture**; the cost of *writing* and reasoning about
each branch is, which is why the stopping rule above is about attention rather
than seconds.

**And one thing a green cell here still does not mean.** The gate asserts
`scrollWidth <= clientWidth` and nothing else. `GATE-003` added the calendar's
day view — where `CAL-003`'s `h-full` silently collapsed a block from 59.875 px
to 20 px — and that defect would **still** not be caught: it is vertical. The
gate now *visits* that layout; it does not *check* it in the sense a reader
would assume. `§10.15`'s two required evidence runs remain the only thing that
would.

### 10.33 A doc comment named an item that does not exist — **closed**, `DOCS-002`, 0.43.0; found 2026-10-07

Ten intra-doc links in the published API documentation resolved to nothing.
Seven named a path that was never valid from where the comment sat — a type
used fully-qualified in code and linked bare, a function described from a
module it does not live in. Two named functions that had been **renamed**
while the module documentation describing them was not. Three described a
shape the code no longer has: a constant that had been split into two, a
method on an enum that never carried one, and a function whose work had been
folded into a sibling's upsert.

**This class is not `§10.30`.** That entry is a comment asserting a guarantee
the code did not provide — a claim about behaviour, which only a reader who
knows the subsystem can falsify. These were **mechanically checkable for the
project's whole life and never checked**: one `cargo doc` invocation finds all
ten in seconds. The defect is therefore not in the comments. It is that
`clippy --all-targets` does not check doc links, `cargo doc` was in no gate,
and nobody had looked — so the only artefact the project publishes without
writing it accumulated ten defects with no mechanism that could have
complained. `NFR-REL-008` now requires the gate; `DOCS-002`'s round 2 put the
same command in `.github/CONTRIBUTING.md`, because a gate that exists only in
CI teaches a contributor about itself by turning red.

**Why this is worth a register entry when the remedy was one CI job.** The
detection was the whole difficulty and the fix was trivial, which is the
inverse of most entries here, and the shape recurs: an artefact the project
emits rather than authors, with no gate because nobody reads it. The register
already holds `§10.16` (a gate narrower than what it claims to cover) and
`§10.15` (code executed by no test). This is the third form — **an output
nobody reads and nothing checks** — and the question it leaves behind is which
other published artefacts are in that state.

**The technique this produced, which transfers.** The tenth link,
`AppError::into_response`, is not fixable as a path: rustdoc's `Type::method`
syntax searches inherent items and enum variants, not trait impls, and
`<Type as Trait>::method` is unsupported (rust-lang/rust#74563). Importing the
trait for rustdoc's benefit resolves the link and then fails
`clippy -D warnings` as an unused import, correctly. **The answer is to link
the type and name the trait in prose** — `[`crate::AppError`]`'s
`IntoResponse` impl — which resolves, renders as a real anchor, and still says
what the code does. Two further sites were found in the same shape while
reviewing (`DisplayHealthState`'s `From` impl); one was left naming the
inherent `clamp` it delegates to, as a recorded decision rather than a defect.
The general rule: **when the link cannot name the method, link the type.**
Never add an import to satisfy a documentation tool.

### 10.43 A rule whose stated reason had never been measured — **two audited 2026-10-15 on the owner's instruction; one held, one retired**

The owner, 2026-10-15, on hearing two rules flagged as unmeasured:
*"Yes. Proceed."* Both are in `.github/CONTRIBUTING.md`; both had
carried a justification in prose for releases without a number behind
it. **The outcome is one of each, which is the point of auditing
rather than assuming.**

**`DEC-007`'s per-crate block — the claim holds, and now has a date.**
Its stated reason is that *"peak linker memory stays bounded this
way"*. Measured with dependencies pre-built and every member's sources
touched, so both shapes relink the same code, under a `systemd-run`
scope with `MemoryAccounting=1`: `cargo test --workspace --no-run`
peaked at **31,799 MiB**; the block at **19,550 MiB**. **12.2 GiB
lower, 38% less.** Caveats recorded with it: cgroup `memory.peak`
includes page cache, so the absolutes overstate linker RSS; and the
block's figure is a maximum over ~39 invocations sharing one scope,
biasing it upward and the gap conservative. **A rule can be old and
right**, and the audit's value is that this one is no longer taken on
faith.

**The "run `cargo test --workspace` three times" recommendation —
retired.** The evidence was already in the same file, two paragraphs
above it: `QA-001`'s own measurement of that practice found **3 of 6**
runs failing on a loaded machine and **0 of 6** on a quiet one, *with
the defect fully present both times*, and a separate measurement in
this document (`§4585`'s neighbourhood) identifies the determining
variable as **free memory** — at ~14 GB free the command passed 6 of 6
with the defect present. On a machine with memory to spare the
practice detects nothing and costs half an hour.

**What makes it a relic rather than merely weak.** Its own revision
clause read *"re-measure and adjust the count if a new defect's
observed rate suggests three isn't enough"* — a condition that could
only fire on a defect the practice had itself caught. **No defect in
this project's record is attributed to it.** A rule that specifies its
own retirement in terms of an event it must produce can only persist;
it has no feedback loop, and nothing about the passage of time can
ever count against it.

**What this leaves openly unguarded, which is the honest half.** A
flake arising from two tests interacting at runtime is exactly what the
per-crate isolation hides, and nothing detects that class now. It is
named in `CONTRIBUTING.md` as a gap rather than papered over, because
`§10.36`'s objection applies to the retired practice as much as to any
scan: a check that cannot distinguish *nothing wrong* from *nothing
examined* is worse than a stated absence.

**Authorized by the owner, 2026-10-15.** Retiring a standing rule is a
decision, not a tidy-up; the architect measured and proposed, the owner
authorized, and this line is where that is recorded rather than implied
by a commit.

**And the retirement immediately proved the other half of `§10.42`'s
point.** `§5` of this document carried *"three consecutive
`cargo test --workspace` runs are now part of the release gate"* — a
present-tense claim about a gate that had just stopped existing. It was
found by grepping for the retired phrase, and **no scan planned for
0.57.0 would have caught it**: it is prose semantics, `REQ-003`'s own
class. The sweep has real work that automation will not cover, which is
exactly why `§10.42` argues for narrowing what the sweep must carry
rather than replacing it.

**The class, which is what this entry is for.** `§10.42` records a
finding read past its evidence. This is its neighbour: **a reason
recorded in prose, never measured, and therefore never falsifiable.**
Both survive the same way — by being quoted rather than re-run. The
remedy is the same in both cases and it is cheap: **when a rule states
why it exists, the statement carries a measurement and a date, or it
is a belief.**

### 10.44 A crate that builds in the workspace and cannot be published — **closed**, `FIV-007`, 0.53.0; found 2026-10-17 by `0.53.0`'s own publish dry run, at leg 3

`cargo publish --workspace --dry-run`, run from a detached worktree of
the `0.53.0` tag as `DEC-056` leg 3 requires:

> ```
> error: proc macro panicked
>   --> src/static_assets.rs:30:30
>    |
> 30 | static STATIC_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../static");
>    |
>    = help: message: "…/package/peisear-web-0.53.0/../../static" is not a directory
> error: failed to verify package tarball
> ```

**`peisear-web` 0.53.0 cannot be published.** `cargo package` extracts
the crate to `target/package/peisear-web-0.53.0/` and compiles it
there to verify it; `../../static` does not exist at that location,
because `static/` sits at the **workspace** root and **Cargo cannot
include files outside a package directory**. Measured at the tag:
`cargo package -p peisear-web --list` → **zero** `static/` entries, and
no `include` directive in any manifest.

**And the same defect breaks the release's own headline fix.**
`cargo install peisear` resolves `peisear-web` **from crates.io**, so
it would build the same tarball and fail the same way. `§10.41` closed
on *"`cargo install peisear` installs an application with no
stylesheets"*; the remedy made the crate unbuildable from its own
published form instead. **`§10.41` is not reopened** — its defect is
genuinely fixed for every path that has the workspace — but the fix
reached publication and stopped.

**Why five gates and three walks missed it.** Each tested something
adjacent:

| check | what it actually exercised |
|---|---|
| `cargo package -p peisear --list` | the **facade**'s file list, not `peisear-web`'s, and a list, not a build |
| `FIV-005`'s installed-binary walk | `cargo install --path`, which has the workspace beside it |
| `NFR-REL-011`'s CI job | the same `--path`, for the same reason |
| the archive and image walks | binaries built **in** the workspace |
| `DEC-007`, clippy, rustdoc | the workspace, always |

**Not one of them built the crate from its own package.** The single
command that does is `cargo publish --dry-run`, and it was in no gate
and in no handoff's gate list — including the ones the architect
wrote. **`DEC-056` leg 3 is where it finally ran, which is the last
possible moment and after the tag was already pushed.**

**`NFR-REL-011` is wrong as a result, and is corrected with this
entry.** Its text says each path is exercised *"on the artefact that
path actually delivers"*. `cargo install peisear` delivers a crates.io
tarball; the job tests `--path`. That is a near-miss of the documented
path, and a near-miss is what this register exists to name.

*Remedy*: `static/` moves inside the crate that embeds it, since no
`include` can reach out of a package — with every scan that resolves
it repointed. *Guard*: `cargo publish --workspace --dry-run` as a CI
job, not a checklist line; it is a command, so it belongs where
commands run. **Both are `FIV-007`.**

*Closed (`FIV-007`, 2026-10-17).* `static/` moved to
`crates/peisear-web/static/`, inside the crate whose `include_dir!`
embeds it. **No `Cargo.toml` `include` was added** — the remedy above
assumed one would be needed; measured instead with `cargo package -p
peisear-web --list`, every git-tracked file under the crate directory
(`static/`'s eight included) ships by Cargo's own default, with no
`include`/`exclude` in the manifest at all. Adding one would have been
actively wrong: `include` is a whitelist, and one naming only
`static/**` would have dropped every `src/**.rs` file from the
tarball. Five other readers of the old path repointed:
`static_js_scan.rs` and its own test file (each independently
resolved `../../static`), `dm_fallback_boundary_scan.rs`,
`docs_scan.rs` rule 3, `undo_toast_attachment_scan.rs`; `deployment.md`
needed no change, since its own manifest already described the built
artefact, not the source tree. Reproduced the original error directly
in an isolated worktree of the pre-fix commit before trusting the fix,
then `cargo publish --workspace --dry-run` against the fixed tree: all
seven crates `Verifying`, all seven `aborting upload due to dry run`.
Run for real on `main`
([39008240205](https://github.com/nabbisen/peisear/actions/runs/39008240205)),
now a permanent `test.yml` job (`publish-dry-run`), on every push and
pull request — not `workflow_dispatch`-only, per this round's own
instruction not to leave an expensive check silently opt-in. `NFR-REL-011`
returns to `Implemented` (see that entry's own closing amendment).

### 10.45 The generated signing key was never added to `.gitignore` — **closed**, 0.54.0; found 2026-10-18 at `DEC-056` leg 1

`FIV-001` (0.53.0) made `Config::from_env` generate 32 random bytes and
**persist them in a file named `jwt_secret` beside the resolved
database** when `JWT_SECRET` is unset. `.gitignore` already covered
`*.db`, `*.db-journal`, `*.db-shm` and `*.db-wal`. **It covered
nothing for a file with no extension**, and no rule was added for the
new one.

**Found when the architect's own `git add -A` staged
`data/jwt_secret`** — a real signing key, committed in `23d3adc` and
pushed to a public repository, caught at the pre-flight check before
`0.54.0`'s tag. The key was generated by a local run against a scratch
database; no deployed instance has ever used it, and 0.53.0 and
0.54.0 both generate their own per install. **The exposure is nil and
the defect is not.**

**`NFR-SEC-004` reads *"Credentials MUST NOT appear in source"*, and
one did** — not through the path that entry has been about all week
(`.env.example`'s placeholder, closed at 0.53.0), but through a file
the product itself creates. **`§10.40` closed the credential the
project shipped; this is the credential the project writes.**

**Why no guard saw it.** Every check that could have is aimed
elsewhere: `.gitignore`'s own rules were written for the database,
`docs_scan` rule 7 reads `.env.example`, and the `.env*` deny rule
protects a path this file is not on. **A secret with no extension, in
a directory nobody ignored, in a project whose every other secret-
shaped thing is guarded.**

**Remedy**: `jwt_secret`, `**/jwt_secret` and `data/` ignored —
matched by name anywhere, because the file lands beside whatever
`DATABASE_URL` resolves to, which is not always `data/`. Untracked
with `git rm --cached` in the same commit.

**What is deliberately *not* done, and is the owner's to revisit**:
the blob stays in history. Rewriting a public repository's history
costs every clone and every fetch, to remove a 32-byte value that
authenticates nothing anywhere. **If that trade is ever worth making
it is the owner's call**, and the key would be worth rotating only if
an instance had used it — none has.

**The class.** `§10.40`'s lesson was that a requirement whose wording
cannot decide what counts as a credential carries a status nobody
earned. This is its sibling: **a project can guard every credential it
knows about and still have no rule for the one its own code
invents.** When a release adds a file that holds a secret, the
ignore rule is part of that change, not a thing someone notices later.

### 10.46 A list of test names cannot tell *green* from *examined nothing* — **closed**, `CON-002`, 0.56.0; found 2026-10-20 while scoping the same round

The PostgreSQL CI job ran four `- run:` lines, each a `cargo test
--lib <exact name>` or `<module path>::`. **Measured**: `cargo test -p
peisear-storage --lib a-test-name-that-does-not-exist-anywhere` prints
*"0 passed; 0 failed; 0 ignored"* and **exits 0**. So each of those
four lines stops examining anything the moment its own target is
renamed, moved or deleted, and the job stays green — **`§10.36`'s own
class**, a check that cannot distinguish *nothing wrong* from *nothing
examined*, found inside the very round `RFC 018` P4 opened to prove
both backends green on one suite.

**Not four defects — one shape, the same four times.** The contrast
that bounds it: `cargo test -p peisear-web --test
<file-that-does-not-exist>` **exits 101**, because a missing `--test`
target is a build error, not an empty filter. The ~35 other
PostgreSQL-free invocations in this project's CI use exactly that
form and are unaffected; the exposure was these four lines only,
measured before concluding it was CI-wide.

**Closed by removing the name, not by adding a check for it.** The
four filtered lines are replaced with one unfiltered `cargo test -p
peisear-storage --no-default-features --features postgres --lib` —
there is no longer a name for anything to drift from. 46 of the 48
tests that compile under `postgres` now run there; the remaining two
(`pool::tests`'s own SQLite-specific pair — `sqlite_stat1`'s
query-planner statistics, and the whole-second-vs-millisecond
timestamp duality `0021` exists to fix, neither of which has a
PostgreSQL equivalent to assert) are named and `#[cfg(feature =
"sqlite")]`-gated in their own doc comments, a bounded claim rather
than a silent exclusion.

### 10.42 A finding about one checkable property, read as a verdict on all of them — **closed** 2026-11-03, raised by the owner 2026-10-15

The owner, 2026-10-15: *"My concern is that outdated, nonsensical rules
may still be in place — relics from the work of architects who, in the
past, created unrealistic designs — and that these rules are now
holding us back."*

**The relic found by asking is not a predecessor's. It is `REQ-003`'s
own conclusion, read far past what it proved.** `§10.34` records that
finding: four candidate rules against six historical instances, the
best scoring 4 of 6, *"no text rule detects it"*. **That is true, and
it is about one thing — whether a prose status word matches reality.**

It has since been doing duty as *the specification cannot be
machine-checked*, and the evidence that this is wrong was produced in
three days of 0.53.0's own reviews:

| defect | mechanically checkable? |
|---|---|
| `NFR-MNT-002` said *"six crates"*; there are seven | yes — `docs_scan` rule 1's own needle, pointed at this file |
| Appendix A wrong in two compensating cells, so the total looked right | yes — five lines of arithmetic over its own rows |
| `§10.41`'s heading deleted; its body absorbed into `§10.40` | yes — the citation scan already scheduled for 0.57.0 |
| a citation to `§13` where the section was `§15` | yes — same scan |
| *"uncommitted"* written where *"uncommented"* was meant | no — and this is the only one |

**Four of five, and not one of them is a status-drift defect.**
`REQ-003` was right about the class it measured and has been applied to
a class it never tested.

**What makes this the project's most expensive relic.** `requirements.md`
is the most-edited and most-authoritative document here, and **no
automated check reads it for its own consistency** — `docs_scan`'s six
rules all target user-facing documents. Its only guard is `DEC-028`'s
five-pass human sweep. That sweep's own record is in this document:
*"Ten entries have now been stale in this document, nine of them the
architect's."*

**And it is the same argument the architect just used against a
criterion of their own.** Exit criterion 9 was withdrawn on 2026-10-15
because a recurring human walk *"varies, degrades, and produces prose
that cannot distinguish nothing wrong from nobody looked."* **Every
word of that applies to the five-pass sweep**, which is older, larger,
and has a documented failure record the walk never had.

**The remedy is not to replace the sweep.** `REQ-003` stands: status
semantics need a reader. The remedy is to **stop the sweep being the
only guard** — each mechanical property moved into a check is one
fewer thing a person must catch by eye, and the sweep gets to spend
its attention on the part that genuinely needs judgement.

*Scheduled*: a `spec_scan` over this document's own checkable
properties, with `0.57.0`'s citation scan as its first rule. The
bounds matter as much as the rules — **a scan that tries to read a
status word is `REQ-003`'s rejected design rebuilt**, and must be
refused on the same evidence.

**Closed 2026-11-03 — delivered, including the bound.** `spec_scan`
shipped at `0.57.0` with the citation scan as **rule 1** and has grown
to **five rules** (1, 2, 3, 4 and b) with **51 tests** and **eight** CI
steps reading this document. *Amended 2026-12-05 (`0.76.0`): this read
**four rules** and **39 tests**, measured when `REQ-006` added rule 3, and
went stale at the cut that added rule 4 — `SPEC-006`'s own. Both figures
re-counted with the runner, not grepped. The **eight** was re-measured and
is right: 7 steps in `test.yml` and 1 in `env-example-walk.yml`, and a count
of `test.yml` alone returns 7, which is how a correct figure gets
“corrected”.* Its first run found more wrong than
expected and all of it measured: thirteen dangling `§10.N` citations,
nine of Appendix A's twenty-five areas stale, a status vocabulary spelled
two ways, and three of eight test-count citations wrong on the live tree.
**So *"no automated check reads it for its own consistency"* has not been
true since `0.57.0`**, and this entry stayed open only because nobody
re-read it after the thing it scheduled had shipped — which is `§10.34`'s
own class applied to the register rather than to a requirement, and the
architect's.

**The bound held, and that is the part worth recording.** `REQ-006`
(2026-11-03) added rule 3, a census of the statuses that claim an absence
of coverage. **It judges nothing**: it pins a membership and reports a
*change* to it, leaving every verdict to a reader, with `REQ-003`'s
evidence cited in its own doc comment as the reason. The temptation this
entry warned about was live — the round was handed a rationale claiming
the phrase pattern could not have found one instance, recorded it, and the
rule's own pinned list disproved it eight lines below. **Caught in review,
corrected, and the two steps separated: a rule may shortlist; only a
reader may decide.**

**What is deliberately not closed, so the closing is not read as wider
than it is.** The five-pass sweep remains the only guard for status
*semantics*, exactly as this entry intended — `REQ-003` still stands for
the class it measured. What changed is that the sweep is **no longer the
only guard for anything mechanical**, which is all this entry asked for.
`§10.34` stays open by decision and is where status drift lives; this
entry's own question — *is a relic rule holding us back?* — is answered:
it was, the relic was `REQ-003`'s conclusion over-applied, and it has been
narrowed to the class it proved.

### 10.47 A review accepted a claim's bound without testing it — **closed**, `CON-005`, 0.56.0; found 2026-10-20 in `CON-002`'s own review

`§10.42`'s own class, found inside the series its first instance was
written about. `0.55.0`'s `lib.rs` crate-root docs and
`CHANGELOG.md`'s `[0.55.0]` section both said the remaining
PostgreSQL suite failures were *"not because a production query is
wrong."* Read narrowly, *"every production query runs"* survives — a
transaction-control statement is not a query, and `PG-004`'s own
placeholder and date-function work held. **The explanatory clause did
not**: it was measured only against the failures whose cause was a
`sqlite://` test helper, and asserted as the cause of *all* of them.
There was a second cause in production code — fourteen call sites
open SQLite's `BEGIN IMMEDIATE`, a syntax error on PostgreSQL, so no
guarded write ran there at all — and it was not examined before the
sentence was written.

**This is not only the round's overstated claim; it is the review's
missed bound.** The architect accepted `PG-004`'s claim in review
without testing it, which is where a finding about one checkable
property, read as a verdict on all of them, should have been caught.
Recorded here for that reason, not only for the sentence it is about.

**What moved and what did not.** `lib.rs`'s crate-root doc is
corrected (above, this round). `CHANGELOG.md`'s already-shipped
`[0.55.0]` section is left exactly as written — shipped history is not
rewritten, `0.53.0`'s own precedent — and `[0.56.0]`'s own section
states the correction when it is written. Closes when `CON-005`'s
transaction seam does.

**Closed, 0.56.0** (found while recomputing this document for
`CON-004`, not this round's own subject): `CON-005` closed at
`e0ca773` — all fourteen call sites carry the seam, all four
mechanisms proven necessary by a test seen to fail without them. The
entry's own named condition is met.

### 10.34 A requirement's status said one thing while the release said another — **open by decision**, `REQ-003`, 0.43.0; twelve instances — and four of them are one commit

Twelve times the architect recorded a status that the shipped code contradicted.
Every one **understated** what ships or overstated what is complete within a
scope that had since changed; none hid a defect from a user. *(That sentence
is still true of these twelve, and `§10.52` is why it needed checking: on
2026-11-07 a status in this family did hide a defect from a user —
`FR-NAV-001` read **Met** while the primary navigation computed
`display: none` at every width. It is counted there, not appended here, so
this entry's own invariant stays an invariant rather than becoming an
average.)* The cost is where
attention goes: *nobody checks a requirement they believe is done*, which is
how `NFR-REL-007` and `FR-HLT-006` each carried a false `Implemented` for
several releases.

The characterisation that survived testing is narrow: **the architect updates
the statuses of the entries being edited and misses the ones the work actually
closed.** `FR-DM-002` is the clearest instance — `FR-DM-001` was amended one
screen above it and reached Met, and this entry, a **P0**, kept a status
written when half as many surfaces shipped.

**`REQ-003` asked whether a machine can catch this, and the answer is no.**
Four candidate text rules were run against the six historical instances with
their false-positive counts over all 162 entries. The investigation is worth
more than the scan would have been, and three of its findings are why:

- **`Not met` contains the word `met`.** A closure-word search counts a
  status's own staleness as evidence of its freshness — two of six first-pass
  hits were spurious for that reason alone, found by *running* the rule and
  reading its hits rather than by reasoning about the regex.
- **The best rule scored 4 of 6 and was argued down by the dev team that wrote
  it.** Its zero false positives were *on zero opportunities*: no live entry
  has both a stale-shaped status and a sibling citation, so the rule had never
  had the chance to be wrong. A zero without its denominator reads as
  precision.
- **Two instances are outside what any text rule reaches.** One needs source
  code cross-referenced against a prose claim about which screen enforces
  something; the other needs to know that **lightness is not hue** — a fact
  about colour, not a string shape.

**Instances 8 and 9, found 2026-11-03 — and the cost arrived before the
correction did.** `FR-PLAN-005` and `FR-CAL-005` (a **P1**) each carried a
clause denying that a test pinned the behaviour: *"No test pins the
exclusion"* and *"No test asserts an unscheduled day carries no comment"*.
`REQ-002` (`edea18c`, released at `0.41.0`) pinned **both**, in a commit whose
own subject line is *pin the four limbs `REQ-001` moved to Met on a probe* —
and one of the tests is named `an_unscheduled_day_carries_no_comment_and_no_fill`,
the sentence the status denies. **Twenty releases, and every `DEC-028` sweep in
them, read past it.**

**What makes these two worth more than a count.** This entry says the cost is
*where attention goes*, and that was abstract until this day: the architect had
just written `FR-PLAN-005`'s missing test into a proposed `0.61.0` round —
work to build a test that had existed since `0.41.0` — and found the clause
false only while measuring the proposal. **A status that understates what ships
does not merely waste a reader; it buys work that is already done.** Both
clauses are corrected above, from the suite rather than from the entries.

**Instance 11, found by the census's own first bounded probe — and the
probe took ten minutes.** `FR-NTF-005`'s status read *"The hidden-when-none
limb is untested"*. `mark_all_read_is_offered_only_while_something_is_unread`
(`inbox_refinements.rs:385`) asserts that limb **first**, before the other
one: the control is absent on an empty inbox, present once something is
unread. **A test named after the property its status denies, for the third
time in two days** (`FR-CAL-005`, `FR-PLAN-004`, now this). The probe that
found it was a pattern over the file's 185 `*Status*` clauses, which is
**not** the remedy this entry rejected — `REQ-003` showed text rules cannot
*decide* these, and this one did not decide anything: it produced three
candidates and a person checked each against the runner. **A rule that
cannot be trusted to judge can still be trusted to shortlist**, and that
distinction is what makes the census tractable where `REQ-003` found a scan
impossible.

**The same probe found a second shape this entry had not separated.**
`FR-HLT-006`, a **P0**, read `Implemented (untested —` and then spent sixty
words reversing its own first three words: **no false fact, but read at a
glance as the thing it denies.** Reworded above.

**So the census's output is three-valued, not two**: the claim is false
(correct the status), the claim is true (write the test, or record the gap
with a reason), or the claim is accurate but reads as its opposite (reword).
Only the first is an instance of this entry. **`FR-HLT-005` illustrates the
middle bucket** — its own *Acceptance* clause reads *"none — see below"*, an
absence stated on purpose.

> **This passage first used `FR-TEAM-005` as that middle illustration,
> asserting *"and that is **true**"*. It was false, and it is now instance
> 12 — corrected 2026-11-03 by `REQ-005`, the round commissioned to write
> the test that already existed.** The architect had grepped `peisear-web`
> for the literal words *"management role, not an oversight role"*; the test
> renders the message key and compares against **that**, so the words live
> in its output and never in its source. **An absence concluded from a
> literal-string search, in the entry whose whole subject is absences
> concluded without checking** — and published twice before the round that
> was supposed to act on it read the file instead.

**Instances 8, 9, 11 and 12 are one commit, and that is the sharpest thing
this entry has learned.** `edea18c` — *"`REQ-002`: pin the four limbs
`REQ-001` moved to Met on a probe"*, shipped at `0.41.0` — added exactly
four tests:

| test | requirement | instance |
|---|---|---|
| `a_personal_projects_issue_is_not_in_the_team_backlog` | `FR-PLAN-005` | 8 |
| `an_unscheduled_day_carries_no_comment_and_no_fill` | `FR-CAL-005` (**P1**) | 9 |
| `mark_all_read_is_offered_only_while_something_is_unread` | `FR-NTF-005` | 11 |
| `the_team_privacy_footnote_renders_on_the_team_screen_for_every_role` | `FR-TEAM-005` (**P1**) | 12 |

**Four for four.** Every limb that commit pinned kept a status denying it,
for twenty-two releases. So this is not four independent misses, which is
how the count reads: **it is one omission with four faces** — the tests were
written and the four statuses they existed to satisfy were never touched,
in a commit whose own subject line says what it was for.

**And it tells us why the recorded remedy did not catch them.** This entry's
remedy is a person reading the specification against *what has just
shipped*, which is what assembling a release candidate is — and it found
four of the first seven. It cannot find these, because by the next release
`edea18c` was no longer what had just shipped. **A `DEC-028` sweep reads the
release in front of it; a status stranded by a previous release is invisible
to every sweep thereafter.** Twenty-two of them read past these four.

**Which makes the instrument obvious, and it is not a phrase pattern.**
Three of these four were found by grepping status prose, and the fourth was
missed by exactly that method because its test names no literal from the
status. **The sharper instrument is the commit**: for any commit that adds
tests in order to satisfy requirements, check every requirement it names
against every test it added. `REQ-006` carries this.

**Instance 10, found the next morning while measuring the replacement
proposal — and it was predicted in writing before it was found.**
`FR-PLAN-004` carried a bare *Status: Specified* while its **MUST** limb
shipped and was pinned: the sprint column renders the committed total
(`components/sprint_plan.rs:149`) and
`committed_total_matches_sum_of_effort` has asserted its arithmetic since
the test was written. Only the **MAY** limb — the capacity hint — was never
built, and `§10.16` had already recorded in 0.40.0 that this entry is a
**MAY** recorded as `Specified`, *"so an optional thing never built reads as
a mandatory thing outstanding"*, and that fixing it was **not scheduled**.
**So the defect was known, written down, correctly characterised, and left
for twenty-two releases** — which is a different failure from the nine above
it. Those were missed. This one was *filed*.

**And the same morning produced the inverse, which this entry had not seen
before.** Nine instances understated what ships; instance 10 was filed and
left. The tenth-and-a-half — recorded in `FR-API-006` rather than counted
here, because it is a claim about a *document*, not a status — ran the other
way: the architect's `0.61.0` proposal asserted that two reserved API paths
were **published in this repository's own specification**, making a release
out of a 404 that no reader can reach. `SPEC` is provenance held outside the
repository and `docs/specification/README.md:46` says so in one line; the
published external design calls both paths **Reserved** in two places. **The
direction is new and the method is identical: a sentence about a document,
written without opening the document.** Nine understatements and one
overstatement share one remedy — read the source, not the summary — and the
overstatement is the more expensive kind, because an understated status wastes
work that was already done while an overstated one spends a release on work
that was never owed.

**The remedy is procedural, and the evidence for it is in how the instances
were caught.** Four of the first seven were found by a person reading the specification
against what had just shipped — which is exactly what assembling a release
candidate is. The procedure is recorded in
`docs/development/changelog-and-releases.md` and is a `§3` gate item of every
candidate handoff. Rule (e)'s shape survives as one line of it, by hand rather
than as a scan: *does this stale-looking status cite a sibling requirement that
is already clean?*

**The ninth run found three amendments and zero status corrections — the
amendments are the result, not a lesser one.** `0.51.0`'s own code change
is narrow (`components::grow_text`, 41 call sites; one truncation fix;
nine decision statements already landed in a prior round of this baseline
and now carried into it), and **pass 1** found three requirements whose
*text*, not status, undersold or overstated what the code and the guards
actually do: `NFR-CMP-003`'s *"backup is a file copy"* read as the
technique `docs/operations/backup.md`'s own "The wrong way" section
forbids while running, corrected to name the unit and the two correct
techniques; `NFR-CONC-003`'s `updated_at_authority_scan` citation said
nothing about the needle's own first-column-only reach, found measuring
`DOC-005`'s own call-site count and stated here rather than left implicit
in the scan's doc comment; `§10.37` recorded `DOC-007`'s own kind-1/kind-2
split, which resolves the letter of `NFR-MNT-005` for nine files and
leaves the other fourteen to the owner's `project-instructions-rust.md`.
**Pass 2** found one sibling: `§1.1`'s external-entities table in
`external-design.md` repeated `NFR-CMP-003`'s own imprecision and is
corrected alongside it. **Pass 3** found nothing further — no other
requirement cites `grow()`/`grow_text()`, the authority scan, or
`NFR-MNT-005`'s file count. **Pass 4 found no Appendix A row to
change**: no status moved — `NFR-CMP-003` and `NFR-CONC-003` stay
`Implemented`, `NFR-MNT-005` stays `Divergent`, all three amended in
text only. **Pass 5** re-read `README.md`, `docs/getting-started/`,
`docs/operations/backup.md` (this release's own correction read back as
an operator would), `docs/security/hardening.md`, `docs/architecture/`
and `.github/CONTRIBUTING.md`: nothing this release shipped contradicts
any of them. The four screenshots were reopened — two show the
alignment fix directly (`board.png`, `issue_detail.png`), one shows the
sprint-plan fix (`sprint_plan.png`, new this release), and all four were
confirmed free of anything private or local before being committed
(`DOC-005 §6`).

**The eighth instance is the procedure's own first run, and it is the most
useful one.** `FR-DM-006` was corrected at 0.43.0 *because the sweep found it
stale* — and the correction was wrong. The architect read the entry's own
text (*"the board, the issue list and issue detail"*), counted three, knew
four surfaces ship, and wrote `Partial — three of four`. **`calendar.js` was
never opened**; it holds a real undo button and the same five-second window as
the other three, so the entry was Met and is recorded so at 0.44.0.
*What this says about the remedy.* The procedure's weakness is **not
coverage** — the sweep looked in the right place and found the right entry.
It is that **correcting a status invites reading the status**, and the record
is the one source a status must not be derived from. Pass 1 of the procedure
is therefore amended: *amend from the code, never from the entry's own
words* — the entry's text is the thing under suspicion. `FR-DM-002`'s
measurement at 0.44.0 found the same thing in the other direction: 0.43.0
guessed the sprint plan unverified when it is parity **by construction**, and
guessed a lock asymmetry on the calendar that **does not exist**.

**The eighth run found two entries squarely in scope, one entry found by a
reviewer rather than by this procedure, and an appendix row the first two
left stale.** 0.50.0's code narrows a window `NFR-CONC-001` states as a
guarantee and changes the resolution `NFR-CONC-002` reuses, so **pass 1**
amended both: `NFR-CONC-001` gets the residual stated plainly — the window
shrank from one second to one millisecond, it did not close — and
`NFR-CONC-002` gets a precision paragraph saying what the token's new
resolution does and does not guarantee. **Pass 2** found nothing further:
no other entry cites `updated_at`'s resolution, `0021`'s triggers, or
`synchronous`, so no sibling's scope moved. **Pass 3** found nothing —
`NFR-CONC-003`, the one sibling a reader would check, already reads
correctly and cites nothing this release touched. **Found by `REG-001`'s
review, not by this procedure, and corrected here because a status is not
a design decision that should wait for its own sweep**: `NFR-MNT-005` read
`Implemented` while 25 files and 79 in-file tests contradicted its text —
**`§10.37`** opens, the status moves to `Divergent`, and which way the rule
itself should go is left to `0.51.0`. **Pass 4**: Appendix A's
Maintainability row read 9 Implemented, 1 Partial, 0 Divergent; corrected
to 8/1/1, and the non-functional total's Implemented and Divergent columns
move with it. Concurrency's row is unaffected — `NFR-CONC-001` and
`-002` stay `Implemented`; a precision paragraph is not a status change.
**Pass 5** re-read `README.md`, `docs/getting-started/`,
`docs/operations/backup.md` (this release's own addition, read back as an
operator would), `docs/security/hardening.md` (likewise), `docs/architecture/`
and `.github/CONTRIBUTING.md`: nothing this release shipped contradicts
any of them. One pre-existing, unrelated mismatch noted rather than fixed
— `docs/getting-started/first-run.md`'s sample startup line attributes the
log to `peisear_web`, `docs/operations/upgrade-runbook.md`'s to `peisear`,
and the code's own target is `peisear` (`main.rs`); neither sample shows a
credential, so this release's own redaction work is unaffected, and
correcting a label neither this release touched nor broke is left alone
rather than picked up as a side effect of being noticed. The three
screenshots were reopened; nothing in this release changed a screen, so
there was nothing to find.

**The seventh run found no entry to amend, and one piece of this document's
own metadata six releases stale.** 0.49.0's actual code change is narrow — a
brand string, a new `#[cfg(test)]` module, four one-line published
descriptions — and passes 1 through 3 found nothing in this document that
claims anything about any of them: no requirement describes the interface's
own brand string (so none was wrong, and none needed correcting — the gap is
recorded in this baseline row, not here, since adding a new requirement is
not this procedure's job), and `NFR-CMP-001` (MSRV) and `NFR-CMP-002`
(self-hosted, no CDN) already stated the true, current facts the getting-
started documentation had drifted from — `installation.md` was wrong, not
this document. **Pass 4 found the header above.** This document's own
**`Amended`** field read `2026-10-07 (0.42.0)` going into this round — six
releases behind **`Covers release`**, which has moved at every intervening
baseline. `external-design.md`'s own header moves both fields together each
time; this one stopped moving six releases ago and nobody noticed, because
nothing reads `Amended` the way a reader reads `Covers release`. **Corrected
to `2026-10-11 (0.49.0)`, and recorded here so the next sweep checks whether
it moved rather than assuming it does.**

**The sixth run found nothing new, and two claims it had to check before
saying so.** 0.48.0's pass 2 named four entries citing something this release
touched, and **both substantive ones survived, which is the result**:
`FR-DM-004`'s *"`plan_add`/`plan_remove` carry no `client_updated_at`… the
endpoints return a 303"* — `NAV-002` appended a fragment and changed neither
the status code nor the absence of a lock; and `NFR-A11Y-011`'s *"the
published GitHub Release bodies carry the same text"* — **all seven Release
titles were rewritten this release and no body was touched**, confirmed by
line count before and after (0.41.0: 128 lines, unchanged). *That second one
is the kind of claim a reader would assume had broken*, which is why checking
it mattered more than the result.
`FR-NAV-005` and `NFR-REL-006` are pass 1's, amended above. *And the fourth
hit was `NFR-CMP-006` again* — the **Licence** entry, the heading-to-heading
split artefact, recognised on sight for the third release running rather than
re-derived.
*Pass 4 found no Appendix A row to change*: no status moved.

**The fifth run found one thing, and the release itself had falsified it.**
0.47.0's pass 2 — *entries whose status cites a scope the release changed* —
found `FR-DM-006` claiming, twice, that **no instrument walks the Tab order in
a browser**, so *"Undo is the next Tab stop"* was an inference. **`GATE-006`
measures it** on two of the four surfaces. The entry is amended to say which
two and to keep the remainder honest.
*Worth noting because it is the first time this has run forwards.* That
inference was recorded as `§10.15`'s class **rather than hidden behind a
`Met`**, and `GATE-005` then ranked closing it **second of four candidates
precisely because the document already said it was missing**. A limit written
down became a scheduled fix; the sweep's job here was only to notice the
sentence had gone stale once it was.
*Pass 4 found no Appendix A row to change* — no status moved this release,
only acceptances. *And pass 2's one false lead was recognised rather than
re-derived*: `browser-checks` appeared to be cited by **`NFR-CMP-006`**, the
Licence entry, which is the same heading-to-heading split artefact recorded at
0.46.0.

**The fourth run found nothing new, which is the first time that has
happened.** 0.46.0's sweep: pass 1's entries were all amended as the work
closed; **pass 2 found that every entry citing a mechanism this release
changed had already been amended by that work** — `touch_target_scan` by
`NFR-A11Y-007`, `workload_privacy` by `NFR-PRIV-002`, `NavSection` by
`FR-NAV-003`; pass 3 found no stale status citing a clean sibling beyond
`FR-SUB-002`/`-003`, already handled; and **pass 4 found no Appendix A row to
change**, because this release moved *acceptances and tests* rather than
statuses — `FR-NAV-003` went `Implemented` → `Partial` → `Met` inside the
release and ends where the row already had it.
*Reported as swept-and-clean rather than left silent*, per the procedure's own
rule that a pass with no output is indistinguishable from a pass not run.
*One method artefact worth recording, because it nearly produced a finding.*
Pass 2's search for *which entries cite this mechanism* attributed
`touch_target_scan`, `workload_privacy` and `today_panel` to **`NFR-CMP-006`**
— the **Licence** entry. The architect's heading-to-heading split gives the
**last entry before the document's non-entry sections** everything that
follows it, so `NFR-CMP-006` absorbs §6's tables and §9.1's test inventory.
**Caught by reading the result rather than trusting it**, and the fourth
measurement of the architect's to fail in this thread by the same family of
error.

**The third run, and the first that found nothing of its own class.** 0.45.0's
sweep found **four** things and **none was a stale requirement status**:
`NFR-CONC-001`'s acceptance citing **16** `optimistic_lock` tests when the
crate holds **21**; `NFR-A11Y-007` saying *"three call sites are excluded,
**both** by design, and **both** named"*, a list that grew while the sentence
counting it did not; that guard's population excluding `<input>`, which this
release added one of; and `FR-NAV-005` being relied on by the calendar's
return trip though its letter governs *list filter and sort*. **Three of the
four are counts or populations rather than statuses** — which is what pass 4
is for, and the first evidence that pass 1's amendment-from-the-code rule is
holding, since no entry this release touched was left stale.
*One thing the sweep checked and left alone, recorded so it is not
re-litigated*: `NFR-CONC-001`'s *"thirteen locking paths"*. `CAL-004` added a
locking **route**, not a path — it calls a write site already among the
thirteen. A reader counting routes will get fourteen and be wrong.

**The second run's own tally, recorded because the first run's was.** 0.44.0's
sweep found **four** things: `§10.15`'s title and its state-table row (pass 2
— the release changed that entry's scope and touched nothing in it),
`FR-DM-003` and `FR-DM-004` (pass 4, below), and **a missing 0.43.0 row in
this document's own release history** — the previous release shipped without
one and nobody noticed, which is pass 4 catching the pass-4 omission of the
run before it.

**The second run found what the first run walked past.** At 0.44.0, pass 4 —
*anything that counts or summarises statuses* — re-derived Appendix A's
direct-manipulation row and so had to read all seven `FR-DM` statuses.
**`FR-DM-003` and `FR-DM-004` still carried the same stale phrase**,
*"Implemented for both shipped surfaces"*, from the same 0.38.0 amendment
that stranded `FR-DM-002` and `FR-DM-006`. **All four siblings were stale and
the first run corrected two of them**, because pass 1 reaches the entries a
release touched and nothing in 0.43.0 touched `-003` or `-004`. Measured from
the code: `-003`'s optimistic rollback is on all four surfaces, and `-004`'s
`409` handling is on the three that can conflict — the sprint plan carries no
lock at all, by design, because membership is a join-table row and nothing
writes `issues.updated_at`. **Ten entries have now been stale in this
document, nine of them the architect's.**

**The entry stays open, and the first run of the procedure is why.** Sweeping
0.43.0 found **three more stale entries and three stale appendix rows** —
`FR-DM-002` (P0), `FR-DM-006`, `NFR-PRIV-005`, and the Accessibility, Release
and Privacy counts in Appendix A, which had drifted by two entries, one entry
and a closed `Partial` respectively. A procedure that finds six things on its
first run has not yet shown what its steady-state rate is, and closing this
entry now would be recording a remedy as proven on one trial. **It closes when
two consecutive releases sweep clean**, which is a stopping rule and not a
deferral.

### 10.35 A requirement's cited acceptance is narrower than the requirement — **closed**, `TT-007`/`REQ-004`/`REQ-005`/`COV-001`/`NAV-001`/`PER-001`/`HLT-003`/`GATE-005`/`GATE-006`, 0.46.0–0.47.0; found 2026-10-09

`NFR-A11Y-007` says **every interactive element** presents a 44 × 44 px touch
target — the named limit was removed at `DEC-050` *"because it was measured and
it was not narrow"*. It cites `touch_target_scan` as the mechanism. **That
guard reads three tag names**: `TAG_NAMES: [&str; 3] = ["a", "button",
"summary"]` (`touch_target_scan.rs:649`).

Measured in `components/`, 2026-10-09:

| | in the guard's population | outside it |
|---|---|---|
| `<a>` 91, `<button>` 43, `<summary>` 12 | **146** | |
| `<input>` 70, `<select>` 23, `<textarea>` 9 | | **102** |

*Figures corrected by `TT-007`, which was told not to trust them.* The
architect's first count came from a raw `grep` and **included elements
mentioned inside `//` comments** — five `<select>`s that are prose about the
element (`sprint_plan.rs:194`, `projects.rs:90`, `issues.rs:941/971/976`),
and thirteen `<a>`/`<button>` likewise. **The token was matched, not the
meaning.** The proportion survived — **41% outside** — and was right by luck
rather than arithmetic.

**Two of every five interactive elements in this product are outside the
population of the guard its requirement names as acceptance**, and the
requirement reads `Met`. `CAL-004` walked past the edge of it at 0.45.0 by
adding an `<input>` which satisfies the requirement **on a browser
measurement** rather than on the guard — recorded in that entry at the time,
with the size of the gap unmeasured and therefore understated.

**Exposure was smaller than the population, and both numbers mattered.** Of
the 102: **32 are `type="hidden"`** and are not touch targets at all; **58
declare a target anyway** through `grow()`. The architect's heuristic put the
remainder at 17; **on measurement it was 9.** The three `<input>`s it flagged
are bare checkboxes inside `<label class=grow(…)>` — the wrap this guard's
**sizing** clause already required and its **coverage** clause had never seen.
**Closed by `TT-007` at 0.46.0**: the guard reads all six tags,
`type="hidden"` is excluded **by reading the attribute** rather than by an
exception list of 32 entries, the pre-existing wrapping-label check was reused
rather than reinvented, and the nine `<textarea>`s — measured in Chromium at
320 px, smallest **222 × 106** — all cleared 44 × 44 before any declaration.
**They were given `grow()` anyway**, because the measurement is true of *those
nine today* and says nothing about a tenth with `rows="1"`; exempting the tag
would promote a fact about this tree into a rule about the tag, which is
`§10.19`'s own lesson.

**Why this is not `§10.15`, `§10.16` or `§10.17`.** The code is not unexecuted
(`§10.15`): the guard runs. There is no missing CI job (`§10.16`): it has one.
The assertions do not pass for the wrong reason (`§10.17`): they pass for
exactly the right reason, over exactly the elements they name. **The defect is
that a requirement cites as its acceptance a mechanism narrower than its own
normative text**, and nothing in this document cross-checks the two. A reader
sees `Met`, follows the acceptance, finds a green guard, and stops.

**`REQ-004` answered the open question at 0.46.0: this is a class.** Of 165
entries, **48 carry an `*Acceptance*`** and 117 do not. Of the 48: 32 cover
their text, **4 are narrower and disclose it in their own prose**, 1 is out of
force, 4 could not be resolved in the time available — named as *unresolved*
rather than scored — and **7 are narrower and had never disclosed it**.
**The audit judged none of the seven a compliance finding**, on inspection of
each. **One of them was**, and `COV-001` found it at 0.46.0 by writing the
test meant to prove the coverage: `FR-NAV-003`'s team detail renders **no back
link at all**, which the requirement's own sentence requires in its second
conjunct. *The architect's own citation fix had framed that entry as a
coverage gap, from `REQ-004`'s summary, without opening `teams.rs`.*
**So the honest tally is twelve entries and one live compliance defect** —
corrected here rather than left at *zero*, because the defect is an argument
**for** the audit and burying it would waste the finding. **`NAV-001` closed
it at 0.46.0** and `FR-NAV-003` is Met; the defect stays recorded, because
*an audit of coverage that turned up a compliance defect* is the strongest
thing this entry has to say about why the audit was worth commissioning. `NFR-A11Y-007`
remains the instance where the **narrow-acceptance shape itself** mattered in
practice.

*The finding behind the findings, and why a ratio is not a defect count.* **A
population-to-citation ratio overstates risk when the mechanism is structural
and understates it when the citation names no artefact at all.** `FR-AUTH-004`
cites one route for a property enforced by a shared `FromRequestParts`
extractor — two routes are a legitimate *sample*, not a gap repeated per
route. `FR-SUB-002`'s `*Acceptance*: trigger-enforced` names a mechanism
**class**, and **three of its four trigger conditions correspond to zero
executed assertions anywhere**, while the fourth — same file, same migration,
same trigger pair — is correctly tested. That is the shape which makes a
reader assume coverage by association.

**Four of the seven are citation defects rather than coverage defects**
(`FR-AUTH-004`, `FR-AUTH-005`, `FR-ISS-002`, and half of `FR-NAV-003`): the
code covers the population and the field does not say what covers it. Those
are the architect's to correct. **Three are real coverage gaps** —
`FR-SUB-002`/`-003`'s three trigger conditions, `FR-PER-007`'s third clause,
and `NFR-A11Y-008`'s three untested live-region surfaces.

**`REQ-005` resolved the four at 0.46.0, and all four are `Narrower`.** So the
class's full extent is **twelve entries and zero live compliance defects** —
**five citation defects**, corrected in this release (`FR-API-002`,
`FR-AUTH-004`, `FR-AUTH-005`, `FR-ISS-002`, and half of `FR-NAV-003`), and
**seven coverage gaps**, of which `NFR-A11Y-008` is deferred by decision.

*`NFR-PRIV-002`'s category count is five, not six.* Settled from the text's
own punctuation: semicolons separate categories, `and` and `/` join sub-parts
within one, and reading six requires treating the single `and` differently
from every `/` with nothing in the text to justify it.

**Two method findings worth more than the table, both about reading a label
instead of the thing it labels:**

- **A test named in the plural covering one case.**
  `linked_indicators_render_distinguishing_basis_links` exercises
  **Throughput and nothing else** — verified by extracting every indicator
  slug in its body. `FR-HLT-007` therefore reads like a legitimate sample and
  is **2 of 5**; the architect's own handoff predicted it would be a sample,
  on the strength of that name. This is `§10.34`'s eighth-instance mechanism
  in a **test name** rather than a status field, and it is why `REQ-004`'s
  method insists on reading the mechanism's *code*.
- **A guard with a finite vocabulary, mistaken twice for a blind one.**
  `NFR-PRIV-002` names four prohibited vectors; three are asserted and one
  (glyph) has **no implementation to test**. The tooltip is compliant by
  inspection and **not asserted**. *Both the audit and the architect's review
  of it first recorded the reason as “`assert_no_capacity_leak` scans body
  text, and an attribute is not body text” — which is false.* That helper
  takes `resp.text()`, the **raw HTML**, and substring-matches over all of it,
  attribute values included; a tooltip rendering any of its four banned
  strings would fail today. **The real gap is that its vocabulary is finite
  and nothing pins what the tooltip *does* contain**, so capacity-derived
  text in new wording would pass. The fix is therefore a **positive**
  assertion about the tooltip's shape, not a fifth negative over the same
  strings. **Recorded because the wrong reason survived two readings and
  would have produced a test that added nothing.**

**Screening the 117 entries that cite no mechanism at all is a third
question** (`NFR-REL-007`'s) and is deliberately not folded in here.

**All seven coverage gaps are now closed or carried, at 0.47.0.** Four were
closed by test at 0.46.0 (`COV-001`), one was the compliance defect
(`NAV-001`), and the last three — held back because **each needed a decision
about what a test should assert** — resolve here: `FR-PER-006`'s chain
(`PER-001`, ten tests), `FR-HLT-007`'s three indicators (`HLT-003`, and the
plural-named test widened), and `NFR-A11Y-008` — which **cannot** be closed
by a Rust test and whose acceptance now **states its own limit** pending
`GATE-006`'s browser gate. **Holding those three was the right call**: written
against current behaviour they would have produced three tests that pass and
prove little, and for `NFR-A11Y-008` a region-exists assertion cited as
acceptance would have rebuilt this entry's own defect one release after
naming it.
*The audit's own population figures were corrected three times across this
thread*, each by the next reader measuring rather than carrying forward: the
guard's element counts (a raw grep counted elements named inside comments),
the `<textarea>` exposure (17 → 9), and the live-region surfaces
(five files → three untested → **two**). **The class this entry names is a
mechanism narrower than a requirement; the discipline it taught is that a
count narrower than its own definition behaves the same way.**
**Closed at 0.47.0.** `GATE-006` built the one mechanism no Rust test could
be: a browser gate asserting that `calendar.rs`'s and `sprint_plan.rs`'s live
regions **receive** their outcome text, alongside the drop's stored effect and
the undo toast's Tab order — the last of which replaces a standing inference
`COV-001` had written down and nothing had scheduled against.

**What the class cost to close, for the next reader deciding whether such an
audit is worth commissioning**: two releases, nine work items, **twelve
register entries** examined, five citations corrected, seven coverage gaps
shut, **one live compliance defect** found and fixed — and **zero** of the
defects were in product behaviour that users were meeting, except that one.
*An audit whose yield is mostly documentation is not a wasted audit*: the one
compliance defect was found **by writing a test to prove coverage**, which is
the only route that would ever have found it.

**And one closing observation about instruments, which outlived the class.**
Every figure in this thread that mattered was wrong at least once, and each
was wrong the same way — **the instrument's scope did not match what it
claimed to measure**: a `grep` counting elements named inside comments; an
entry split that truncated long entries and undercounted 48 as 45; a
live-region population carried from five files to three surfaces to **two**; a
slug grepped with underscores where the code uses hyphens; a fixed
2000-character window over HTML that **ran past `</section>` and read the next
section as its subject**, reporting a product defect that did not exist. **The
class this entry names is a mechanism narrower than its requirement. The
habit it exposed is that a measurement narrower, or wider, than its own
definition fails in exactly the same way** — and the only reliable remedy
found was the one every item here eventually used: **measure it a second way,
and state what was checked.**

### 10.36 A check that cannot tell *nothing wrong* from *nothing examined* — **open; a question to ask of every green check**, `REG-001`, 0.50.0; found 2026-10-11

**Adjacent to `§10.17` and not the same.** There, an assertion is wrong. Here,
the assertion is right and **its input is empty for a reason it never asks
about**, so it reports success having looked at nothing.

**Fifteen** instances, all measured. The first five were all from the two
releases before 0.50.0; instances 6 through 10 are later, and **the count in
this sentence is corrected each time a row is added** rather than left
reading *five* over a longer table, which would be this entry's own
class applied to this entry.

| # | Instance | How it ended |
|---|---|---|
| 1 | Rule 5 read "no git here" as "no citations" — `git -C <dir> ls-files` answers against an *enclosing* repository, so every extracted tree under a gitignored path returned zero | Found by running the release gate (`9dd7900`) |
| 2 | Rule 6 passed by matching nothing — a hardcoded URL prefix that would stop matching if the repository ever moved | Fixed at `11f7704` |
| 3 | The self-path test passed vacuously after a rename — an absent path is trivially absent | Fixed in `DOCS-008` §3 |
| 4 | A redactor exercised only on input with nothing to redact | Avoided in `SEC-001` §1, by instruction |
| 5 | The round-trip test stopped catching truncation while a flake was being fixed — both sides of the comparison lost the same digits | `REG-001` §2, **introduced after this class was named** |
| 6 | `docs_scan` rule 4's own `config.rs` lookup anchors on literal text (`env::var("DATABASE_URL")`); sharing a constant between `config.rs` and `wizard::env_file` moved that literal, and the `if let` consuming the lookup's `Option` simply did not match — zero violations, nothing examined | Found running the full suite after the change, before shipping it (`WIZ-002`); reverted, and the rule now asserts each lookup itself succeeded rather than trusting it |
| 7 | **`DEC-028`'s sweep reported run over both specifications while one of them was never touched.** `external-design.md` received no amendment at 0.58.0 or 0.58.1 (last commit `692c20f`, the 0.57.0 cut); `requirements.md`'s Appendix C has no row for 0.57.0, 0.58.0 or 0.58.1; both documents' headers have read *Covers release: `0.53.0`* since 2026-10-15, through six releases. **The evidence of the sweep is a document edit, and no edit is indistinguishable from a sweep that found nothing to edit** — 0.54.0 through 0.57.0 each wrote an Appendix C row saying *"no screen, route, state or copy changed"*, so the row is owed by the release happening, not by the content changing. 0.58.1's candidate searched the document for that release's new identifiers, found zero hits, and inferred no amendment was owed; the search was right and the inference was not. No guard exists: `spec_scan`'s four rules read `§10.N` citations, the four-digit `RFC` form and Appendix A's arithmetic and census, and none reads a document header | Found by the architect while assembling `REL-0.59.0`, 2026-10-31; repaired at that cut (`REL-0.59.0` §3), and a `spec_scan` rule for it is a `ROADMAP.md` candidate rather than scheduled. **The lapse is the architect's**, in both candidates and both reviews |
| 8 | **The same class again, three cuts later, in three places at once — and instance 7's own instruction to check went unfollowed.** Found by the `0.65.0` candidate's own `DEC-028` sweep, 2026-11-21, by reading the two documents rather than by any check. **(a)** `requirements.md`'s header read **`Covers release: 0.64.0`** while its parenthetical described `0.63.0`'s three closures, named `0.62.0` as *"the release before it"*, and ended *"implementation through `0.63.0`"* — the version moved at the cut and the body did not. **(b)** Both documents' **`Amended`** field read `2026-11-01 (0.60.0)` while `0.62.0` had amended `FR-DM-006`, closed `NFR-A11Y-012`'s last exception and added `external-design §5.10` — two releases stale, in the very field instance 7 above says it recorded *"so the next sweep checks whether it moved rather than assuming it does"*. Two sweeps did not. **(c)** In **both** documents the three newest Appendix C rows (`0.62.0`, `0.63.0`, `0.64.0`) sat **above** the table's header and delimiter lines, so they were not rows at all: rendered with the pinned `mdbook 0.5.4`, the fragment comes out as `<p>\| <strong>0.64.0 (this baseline)</strong> \| …` — paragraph text with literal pipes, in the published book, for three releases. **Measured by rendering, not reasoned from the CommonMark table rule.** The shape is this entry's own: the sweep's evidence is *a row exists* and *a header names a version*, and neither can tell a row inside a table from a row above it, or a version bump from a description that moved with it | All three repaired at the `0.65.0` candidate: the header rewritten, both `Amended` fields corrected with the release that actually amended them, and nine rows relocated below their delimiters in the two documents. **The lapse is the architect's**, in three consecutive cuts and in every candidate and review that accepted them — instance 7 was his too, and its remedy was a sentence asking the next sweep to look |
| 9 | **Three rules at once whose only evidence is a person following them, found at the `0.70.0` cut, 2026-11-26, and all three the architect's.** **(a)** *The tag carries the link* (`changelog-and-releases.md`) requires every release tag's message to carry a `CHANGELOG.md` URL pinned to that tag; **`0.68.0`'s and `0.69.0`'s tag bodies are empty**, and `0.61.0`/`0.62.0` carry a different shape, while every other tag from `0.40.0` on is correct — so a regression, not an unimplemented rule, and **nothing reads a tag message**, although `changelog_scan` rule 7 already shells out to `git tag`. **(b)** `DEC-055`'s archive move relocates a section one directory deeper, which breaks every relative link written inside it: **four broken in `changelog/0.60-0.69.md`** at this very cut and **three in `changelog/0.50-0.59.md` since it was written at `0.60.0`**, unnoticed for ten releases. `changelog_scan` rule 4 resolves `CHANGELOG.md`'s links and **does not read an archive's at all**; rule 5 reports only a *fragment* that no longer exists. **(c)** CI's `rustdoc-links` job renders the public half of the workspace, so a doc link written **on a private item** is never resolved — **two are broken on this tree**. **The shape all three share is the narrower half of this entry's own class**: not a check that examines nothing, but a check whose reach is narrower than its name, so a reader takes its green for a claim it never made. Found by reading the artefacts — the tag objects, the moved file's links, rustdoc's output — and in (a) and (c) by the architect predicting what a tool would say and then measuring that it says otherwise | **None is fixed at this cut, deliberately.** (a) is unrewritable after publication by that document's own rule and `0.40.0`'s precedent, so `0.70.0`'s tag is written correctly and the two empty ones stand; (b) is a conflict between `DEC-055`'s *verbatim* and *written once* sentences that only the owner can settle, so the move was made strictly verbatim (**959 lines, byte-identical to the parent's own copy**) and all four links left broken and counted rather than quietly repaired; (c) is pre-existing. **All three are `ROADMAP.md` candidates with their populations measured**, and the checks are small in every case — which is the point: what was missing was somebody reading the artefact, not somebody able to |
| 10 | **`FR-AUTH-003`'s own acceptance — the fourth instance of this class in two days, and the first with a P0 product defect behind it rather than a tooling or documentation gap.** `logout_clears_session_and_redirects` (`smoke.rs`) drove a cookie-jar client: logged out, then asked for `/projects` **with no cookie**, and asserted a redirect. **It verified that the client forgot the credential. It never asked whether the credential still worked.** The credential kept working for the rest of its 7-day lifetime, on every route, including `/api/*` — `RFC 024` §2's own measurement, against a debug build of the `0.70.0` release commit | Fixed by `SES-001` (`069`, `0.71.0`): replaced with `a_credential_captured_before_logout_is_refused_after_it_html_and_api`, which replays the captured, still-held credential rather than observing an empty jar, over both an HTML route (303) and an `/api/*` route (401) |
| 11 | **Two rows of `external-design.md` describing the flash carrier, both naming a role no renderer has ever carried — found at the `0.71.0` cut, 2026-11-27, by the `DEC-028` sweep this release owed that document.** `§5.3`'s `Role` column read `role="status"` for `?flash=`, and `§3.1`'s region-obligation row read *`role="status"` or `role="alert"`, `alert` reserved for immediate errors*. **Neither is what ships, and neither has been for as long as both renderers have existed**: the authenticated shell's flash (`FlashBar`) is `role="alert"` with `alert alert-info` — on an ordinary success flash, which that reservation forbids — and the public shell's (`FlashInline`, the one `0.71.0` now routes a security notice through) carries **no role at all**. **Counted rather than asserted**: the product has **eight** `role="status"` sites — five JavaScript announcement regions for in-place changes (`#status-announcements`, `NFR-A11Y-008`) and three static regions stating a current value or a standing notice — and **not one of them is a `?flash=` carrier**. A different mechanism, a different carrier, read by a different check. **This instance is the narrow half of the class in its purest form: the reach of what reads these rows is a person, and the rows are normative.** It is instance 9's shape, one release later, in the document instance 7 was about | **Corrected at the cut, not guarded** — both rows now state what ships, with the reason the correction went that way rather than the other (a flash arrives *with* its document; a live region announces an insertion into a page already on screen, so neither renderer is wrong about announcement — the rows were wrong about the renderers). **The check is absent and is recorded as absent**: a scan reading the rendered role out of the two flash components is a round with a plant, not an edit at a cut, and it is in `ROADMAP.md`'s *Unscheduled work* beside the three rules `0.70.0`'s instance 9 left there. **Open** |
| 12 | **My own criterion-2 evidence row in `REL-0.71.0`, and the proof that its reach was narrower than its name is that an independent reader widened it in writing.** The row read *CI on `c42171d` — 50 jobs, 0 not-success, read per job*. **Literally true**: `test.yml`'s workflow is named `CI` and it was green on every commit cited. **But two push-triggered workflows run on `main`** — `CI` and `Docs` — and the row named one, said nothing about the other, and so invited exactly one reading. **An independent re-verification at this same tree then made that reading and recorded it as a property of the tree**, from a single `gh run list --limit 1`-shaped read of the one workflow the row named. **The tree did not have that property**: `Docs` concluded `cancelled` on `1770697` and `c42171d` and was `pending` on `efdcd40`. **That second party's inference is the measurement**: a row whose name is wider than its reach does not fail, it gets believed | **Nothing was actually broken, and finding that out is what makes this an instance rather than a defect.** Read per job across both workflows: `mdbook build (with link check)` is **success** on all three commits, and **every** non-success conclusion comes from `Deploy to GitHub Pages` alone — the Pages deployment wedged since 2026-11-18 that `ROADMAP.md`'s *Unscheduled work* already records, and which `docs.yml` moved the `pages` lock off workflow level on 2026-11-21 specifically so it could not stop the link check. The design worked; the row describing it did not. **Fixed in the candidate at the cut**: criterion 2's evidence now names both push-triggered workflows, states the deploy job as the sole source of every non-success, and says `0.70.0`'s own release commit was tagged in the same state. **And the same class turned up a second time in the same document, which is recorded here rather than given its own number.** That candidate's walk said *no PostgreSQL instance was started here* — narrow enough to be true, wide enough to be read as a gap in the release, and read that way in writing by the same independent re-verification. **It is not a gap**: `test.yml` runs `peisear-web and peisear-storage (postgres feature, real server)` against a real server, `success` on all four commits the candidate cites, read per job. The first occurrence overstated what was green; the second understated it. **Same defect, opposite direction**, which is the useful thing about having both: the fault is not optimism, it is a caveat whose reach is not stated. **Closed** |
| 13 | **`a_distinctive_password_never_reaches_storage_or_logs` (`SES-001`, `0.71.0`) asserts a captured log buffer never contains a marker password, and never asserts the buffer held anything at all.** Named in the `PWD-001` handoff itself, not found independently: a dropped subscriber guard, a misconfigured filter, or a request that never reached the handler would all leave `logged` empty, and `!logged.contains(marker_password)` passes on an empty string exactly as readily as on a real capture. The architect's own probe (`RFC 024` §2) measured **854** bytes there, so the floor is real; nothing in the test checked it | Fixed at `PWD-001`: both the original test and its own new sibling (`a_distinctive_new_password_never_reaches_storage_or_logs_and_is_argon2`, which starts with the floor already in place rather than needing a second round to add it) now assert `logged.len() > 100` before the absence check — a conservative floor, not pinned to 854, so an unrelated change to `tower_http`'s own span fields doesn't fail a test about plaintext passwords |
| 14 | **This document's own evidence field, found at the `0.72.0` cut, 2026-11-28.** `PWD-002` renamed a test, and `FR-AUTH-006`'s `*Acceptance*` field went on citing the old name — which after the rename resolved to **nothing in the tree** except a doc comment explaining the rename. **CI stayed green at 50/50 across the renaming commit**, because no check reads an acceptance citation. **Measured at the cut**: `*Acceptance*` fields carry **66** backticked identifiers and **0** of them are resolved by anything. `spec_scan`'s existing rule reads *per-file test counts* against `cargo test -- --list` (a CI step, `print_test_count_citations_for_ci`), which is why a rename is invisible to it: the count did not move. The class exactly — an evidence field that cannot tell *the cited test proves this* from *the cited test does not exist* | **The citation is corrected here; the check is not written, and that is stated rather than implied.** The remedy is a scan resolving every backticked identifier in an `*Acceptance*` field against the test inventory the existing CI step already collects, and this project does not ship a rule it has not seen fail, so it needs a plant — a round, not an edit at a cut. Recorded in `ROADMAP.md`'s *Unscheduled work* as the architect's. **And the shape of this instance is not the one `PWD-002` `§7` promised**, which was *a requirement whose own `MUST` the code leaves a window in*; that is a code defect, recorded in `FR-AUTH-006`'s own note and this release's Appendix C row, and it is not this register's class |
| 15 | **A gate printed the evidence for three releases and three rounds read it as cosmetic — including two of the architect's own candidates — and the defect was in instance 8's own cell.** `mdbook build` has been printing *unclosed HTML tag `<p>` found in `specification/requirements.md` while exiting TableCell* and **exiting `0`**. Instance 8 above quotes the fragment it is about, and **GFM ends a table cell on an unescaped `\|` even inside a code span**, so that cell rendered torn in the published book: a literal backtick, an empty `<p></p>`, the cell closed early, and the remainder of the sentence rendered as the **next column's content**. The entry about rows that are not rows was itself not a row. **Found at the `0.72.0` cut by rendering the page** — after this same cut had already written down the opposite conclusion, *mdbook's scanner does not honour code spans, the output is fine*, from reading the source alone. Population measured across both specifications: **1**. Neither `mdbook build`'s exit code nor its job name (*mdbook build (with link check)*) can tell a clean book from one with a torn row | **The pipes are escaped at this cut and the warning is gone — 0 occurrences, which is the proof the warning was never cosmetic.** The missing check is a scan for unescaped pipes inside code spans on table rows, recorded in `ROADMAP.md`'s *Unscheduled work* with the wrong trace kept beside the right one, because the wrong one is the instructive part: the source was read, the conclusion was written, and **the renderer was not asked** |

**Instance 5 is the one worth stating plainly.** The class was already written
down and under review when a careful round reintroduced it anyway, while
fixing something else. The rule is not "remember this"; it is a question to
ask of a green check: **what did it examine, and how would I know if the
answer were nothing?**

**Instance 6 is still the only one of the nine caught by the change that would have
caused it, before that change shipped, rather than after.** *This sentence read
**seven** while the table already held eight, from the `0.65.0` cut until the
`0.70.0` one — a count beside a table nothing reads, which is this entry's own
class a third time and is corrected here rather than quoted; the count sentence
above it carries the standing instruction that the count moves when a row does,
and this second count was not covered by it.* And the refactor
it broke was itself the better code: sharing one constant between a writer
and a reader is a real improvement over two independent literals that could
drift, and it was blocked only by a guard that reads source text rather than
a shared symbol. **That is a cost of this project's own text-reading guards,
worth recording rather than a reason to decline the refactor forever** —
the next guard of this shape should expect to need the same population
assertion rule 4 now carries, not avoid the literal it reads.

**Decided 2026-10-14, at `FIV-001` round 3's review — the register
gets a guard, and it is a citation check rather than a numbering
check.** `§10.41`'s heading was deleted by an edit to `§10.40` and no
gate could see it (`FIV-001` round 3 `§15`). The obvious remedy is a
`docs_scan` rule asserting `### 10.N` headings are unique and
consecutive. **Round 3's own report argued that shape down, correctly,
and the architect had proposed it**: `§10.41` was the *last* heading in
the document, so its deletion left `…, 10.39, 10.40` — consecutive,
unique, and clean. **The cheap guard passes the exact incident it was
proposed for.**

What would have failed is a check on the other side of the reference:
`ROADMAP.md` and `FIV-005` both cited `§10.41` in prose while no such
heading existed. **So the rule is: every `§10.N`-shaped citation across
`docs/` and `rfcs/handoffs/` must have a matching `### 10.N` heading.**
It is a predicate, not a list, so it does not drift; the numbering
assertion comes nearly free once the heading extraction exists and is
worth adding **as a second assertion, never as the whole rule**.

**Its own bound, stated so it is not mistaken for completeness**: an
entry that nothing cites can still be deleted silently. The rule
catches a reader following a reference to nothing, which is the
failure that costs someone time — not every possible loss.

**Not in 0.53.0.** Scheduled with the carried `RFC 0NNN` citation rule,
which is the same class and the same scanner; `ROADMAP.md` carries
which release.

### 10.37 `NFR-MNT-005`'s status said one thing while 79 tests said another — **closed**, `REG-001`'s review / `GRD-002`, 0.50.0–0.52.0; found 2026-10-11

**Measured, not estimated.** `NFR-MNT-005` says *"in-file `#[test]` modules
inside implementation source MUST NOT be used"* and had read `Implemented`.
**25 files under `crates/*/src/` carry in-file test attributes, holding 79
`#[test]`/`#[tokio::test]` functions** — including `docs_scan`,
`touch_target_scan`, `prose_scan`, `changelog_scan`,
`updated_at_authority_scan`, and `pool.rs`'s own tests, added this release.

~~**The practice is almost certainly right and the requirement almost
certainly wrong, not the code.** A scan reading the source tree needs
`env!("CARGO_MANIFEST_DIR")`, which only resolves inside the crate being
scanned; a unit test of a private helper cannot live in `tests/`, which
only sees a crate's public surface. Both are reasons this requirement
never anticipated when it was written.~~ **Corrected, `GRD-002`
(0.52.0)**: the constraint on `tests/` (the top-level integration-test
directory, which only sees a crate's public surface) is real, but it was
never the only place a test can live. `src/<mod>/tests.rs` — a sibling
file inside the same crate's `src/` tree — resolves `CARGO_MANIFEST_DIR`
exactly as the implementation file beside it does and sees everything
`src/` sees, including private items. The argument above was a claim
about `tests/` specifically, read as a claim about every alternative to
the same file; checked against the fifteen files it was supposedly
impossible for, it held for none of them.

**This is `§10.35`'s family seen from the other end** — not a citation
narrower than a requirement, but a requirement whose text the shipped
practice has contradicted for many releases without anyone's status
field saying so.

*Correction, `DOC-007` — and the correction was measured on a tree that
had already moved (`REL-0.51.0` review).* `DOC-007` reported **84**
against the survey's 79, as a whole-line attribute match "across the
same 25 files". At `0.50.0` (`f5323f6`), the tree the 25 were surveyed
on, that needle gives **78** across **23** files — the other two of the
25 declare a `#[cfg(test)]` module with no test function of their own,
so they can hold none. The 84 counts the **six** tests `DOC-004` added
to `docs_scan` at `9018906`, earlier in this same release and before
`932dc5d` moved kind 1: 78 + 6 = 84. The survey's own 79 was very nearly
right — 78, plus one doc-comment mention at `docs_scan.rs:41`. **A
figure re-measured on a later tree and dated to the earlier one is
`§10.36`'s family**: the number was real, the thing it described was not
the thing it named, and because it arrived labelled *measured* it
displaced a figure that was closer.

*The live figure, at `0.51.0`*: **15 files hold 60 in-file tests** — the
fourteen kind-2 modules below (58, up from 50 as their own guards grew)
plus `alignment_scan` (2), which **did not exist at `0.50.0`** and is
therefore a fifteenth file rather than one of the fourteen. `9 + 14 + 2
= 25` is the survey's arithmetic and stays true of the survey. **The
divergent set did not simply shrink**: this release resolved nine and
wrote one.

**Status corrected to `Divergent` at 0.50.0, the rule left open.** A
status is a claim about what is true and should not wait on a design
decision; which way the **rule** should go — narrow the text to carve
out source-reading scans and unit tests of private items, or move 79
tests into `tests/` — is `0.51.0`'s reconciliation.

**0.51.0 resolves kind 1, leaves kind 2 open.** `DOC-007` classified the
25 files: **9** carried real implementation code alongside their tests
(kind 1) and **14** were test-only modules with nothing to separate
tests *from* — `docs_scan`, `touch_target_scan`, `prose_scan`,
`changelog_scan`, `updated_at_authority_scan`,
`optimistic_lock_guards` among them — plus **2** files (kind 3)
declaring a `#[cfg(test)] mod` with no test function of its own.
Kind 1 moved to `src/<mod>/tests.rs`, closing the letter of the text
for those 9. Kind 2 was the open question: **a module that *is* a test
has nothing to separate tests from**, so whether it violates this
requirement's *intent* at all — not merely its literal text — read as a
different question than kind 1's, pending the owner's own
`project-instructions-rust.md`, outside this repository.

**Closed, `GRD-002` (0.52.0): the owner settled it on 2026-10-13 — move
them.** Measured against the files, not argued from their shape: every
one of the fifteen (the fourteen surveyed, plus `alignment_scan`,
written after the survey) turned out to have helper functions beside
its tests — from 1 to 29 — so "nothing to separate tests from" was
never checked against the files it was asserted of. All fifteen split
into `<name>.rs` + `<name>/tests.rs`, the same shape kind 1 already
used, at zero build cost (same lib binary, same compile unit).
`NFR-MNT-005` moves to `Implemented`, live count zero, measured. **The
general lesson, stated once because this release family met it twice**:
an argument for why something cannot be done is a claim about the
files, and is checked against the files — `§10.36`'s own question asked
of a reason instead of a result.

**One inconsistency left for the owner, not settled here**: the two
files that were already separated before this release —
`peisear-core/src/notifications/enumeration_guard.rs` and
`peisear-web/src/components/me/read_first_tests.rs` — both satisfy
`NFR-MNT-005`'s text (no implementation file carries their tests) but
are named for their subject rather than `tests.rs`, and
`peisear-i18n`'s own equivalent guard lives at
`peisear-i18n/tests/enumeration_guard.rs` instead of beside
`peisear-core`'s in `src/`. Both placements individually work:
`peisear-core` has no `tests/` directory and its CI job runs `--lib`
only, so a `tests/` file there would silently never run (the file's own
doc comment states this); `peisear-i18n`'s own `CONTRIBUTING.md` line
has no `--lib`, so its `tests/` file does run. Whether the workspace
should prefer one shape consistently is the architect's call, not
this round's; `GRD-002`'s review records a recommendation.

### 10.38 A shared helper's duplication call had no home to be wrong in — **closed**, `GRD-001`, 0.52.0; found 2026-10-13

**No requirement governs helper duplication.** `QA-002` (0.25.0) chose to
duplicate `strip_line_comments` across the scan modules rather than
share it — *"small enough that sharing costs more than it saves"* — and
that call was recorded in a handoff
(`rfcs/handoffs/004b-direct-manipulation-board/BOARD-001-board-copy-and-parity.md`)
and cited as precedent in two source comments
(`peisear-web/tests/status_control.rs`, `peisear-web/src/contrast_scan.rs`),
never in either specification — `RFC 019 §3`'s exact shape, found by
the same question this release's `GRD-001` round asked of a different
helper. No `NFR-MNT-0XX` entry is about duplication at all; this entry
is the rule's home, not a new requirement invented to hold it.

**The call was wrong for this one helper, found by what it cost.** Six
copies of `strip_line_comments` existed: five identical,
`line.split("//").next()`, and one — `alignment_scan`'s, written
independently in `0.51.0` — correct, tracking quote state so a `//`
inside a real string literal is not read as a comment start. Five
component files carry `xmlns="http://www.w3.org/2000/svg"`; every naive
copy truncated those lines mid-literal, corrupting quote-pairing for the
rest of the file. `touch_target_scan`'s answer for those five files was
not wrong, it was unrelated to the question, and it reported clean
either way — `§10.36`'s shape, in a guard `NFR-A11Y-007` depends on.

**The distinction, stated once, here:**

> **A straight-line helper may be duplicated. A parser may not.**
> `collect_rs_files` and `extract_hidden_field` read one thing and
> return it; a second copy is either right or obviously wrong.
> `strip_line_comments` carries state across a line and has edge cases,
> so six copies were six chances to be wrong *differently* — and were:
> five shared one bug and the sixth, written later and independently,
> did not have it. Duplication's real cost is not the lines. It is that
> a defect found in one copy does not reach the others, and no single
> copy tells you how many siblings are wrong.

`QA-002`'s reasoning was sound for the cost it priced and did not
anticipate this one — not an error to correct, a case the original call
did not cover. **Reversed for this helper only**: `strip_line_comments`
now lives once, in `peisear-web/src/scan_support.rs`, called from all
six sites. `collect_rs_files` and `extract_hidden_field` stay
duplicated under the rule above, not exempted from it.

### 10.39 A rule named for a subject and keyed on a string enforces the string — **closed**, `GRD-003`, 0.52.0; found 2026-10-14

**Not `§10.36`'s family, though it looks like it at a glance — cross-referenced, not reused.** `§10.36` is about a check that examined nothing and so could not tell *nothing wrong* from *nothing examined*. Rule 5 (`DOC-002`, `RFC 019`) examined plenty: every document under `docs/`, every RFC, every published `///`/`//!` line. It answered a real question and the question was the wrong one — it matched the literal gitignored path, and this project's own house style for citing a private file is the bare file name (an ID like `QA-002` with a `-review` tail, `.md` or not, next to a section number), which spells no path at all. The rule was not blind; it was keyed on a spelling nobody uses for the thing it was built to ban.

**The evidence is a population the path needle could not see.** `DOC-002` (`0.51.0`) closed 19 citations of the path spelling, in the same files, at the same time, as **64** citations of the bare-name spelling — 60 in published doc comments across 18 files, 4 in documents across 3 files, naming 29 distinct private files. The round that counted the spelling inherited the same boundary the rule matched on, so the larger population was never in view. *Corrected once already, in this baseline's own `0.51.0` row (Appendix C): the figures first measured there (60 across 25 files, 27 doc comments, 31 named files) were themselves a partial count written up as a total — found and restated before this round started, not by it.*

**The needle.** A token ending `-review`, `-decision`, `-decisions`, or `-recommendation` (each tried with and without a trailing `.md`), whose prefix has the shape this project's own private-area naming uses — an uppercase ID followed by `-` and a digit (`TT-003`, `I18N-005c`, `REL-0.51.0`). This is what tells a real citation (`QA-002` plus a `-review.md` tail) apart from an ordinary hyphenated prose word like `mid-review` or `design-review` without an exception list: the prefix shape, not a name on a list. See `docs_scan.rs`'s own `review_file_citations`/`is_review_id_shape` for the implementation and its tests.

**The residual, stated rather than discovered later — and restated, because the first statement of it was wrong.** A private file whose name does not reach a digit immediately after its first hyphen is not caught: a compound prefix (`DOCS-AUDIT-...`, `DM-TEST-...`, `FR-DM-...`, `CHANGELOG-POLICY-...`) or a lowercase word in that position. As of 2026-10-14 that is **nine** files, not the four first reported. **The error is instructive and is the reason this entry exists**: the first measurement counted the files whose *suffix* the needle's list matches — 224 of 228 — and read that as the needle's coverage. Its actual coverage is 219 of 228, because five names end in a listed suffix and still fail the identifier-shape test. *A count of one half of a two-part test, reported as the test's own.* Not catchable without an exception list the rule's own design forbids growing. **No instance of the residual is named here**, because naming one would be a citation of a private file in this document, uncatchable precisely for being the residual — the first draft of this entry did exactly that, and the architect's review caught it. None is cited anywhere in rule 5's population today — checked, and *demonstrated*: four of the nine planted in a doc comment of an extracted tree, and the rule still reported clean. **Measured by the needle itself, not by the private directory's own listing** (which only the owner's tree has, and which a published crate or an extracted worktree never sees): **0** caught-shape citations remain, both spellings, as of this entry.

**Out of scope, deliberately**: `DOC-002 §5`'s own line — a `//` comment never reaches a published crate's documentation, and `crates/*/tests/` is never walked for doc comments at all, since cargo never publishes an integration-test binary to docs.rs. **Measured directly — twice, because the first two measurements of it were both wrong**: **45** occurrences across **21** files. The handoff's own estimate (16 across 11) dropped doc-comment lines inside `crates/*/tests/` from both surfaces; the round's correction of it (25 across 14) undercounted differently and transposed the two halves. Measured: **19** under `crates/*/src/` across 9 files, of which **9** are this rule's own planted fixtures in `docs_scan/tests.rs`; **26** under `crates/*/tests/` across 12 files, `peisear-web/tests/sprint_plan.rs` alone carrying 10. Reported, not swept in — and the three attempts at this one number are the clearest evidence in this entry for why a figure that decides nothing still gets measured twice.

### 10.40 A P0 forbidding credentials in source, with the session signing key in source — **closed**, `FIV-001` + `REL-0.53.0` round 2, 0.53.0; found 2026-10-14 while scoping `0.53.0`

`NFR-SEC-004` reads *"Credentials MUST NOT appear in source,
configuration, or release archives"*, Priority **P0**, and has read
*Implemented* throughout. `crates/peisear-web/src/config.rs:31` is:

> ```rust
> let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|| {
>     tracing::warn!("JWT_SECRET is not set; falling back to a development-only default. ...");
>     "dev-only-insecure-change-me".to_string()
> });
> ```

**On any instance started without `JWT_SECRET`, that published literal
is the key that signs session cookies.** It is in a public repository
and in every crates.io copy of the source. Session forgery against such
an instance needs nothing but the string.

**Why the status survived.** The entry's second sentence — *"Deployment
secrets are supplied by the environment"* — reads as the whole rule, and
under it a development-only default is not a deployment secret and the
entry is satisfied. Under the first sentence it is not. **The entry is
ambiguous, and the ambiguity is what let a published signing key sit
beside an `Implemented` P0 for the life of the fallback.** This is not
a status that drifted from a measurement; no measurement was ever taken,
because the requirement did not say what would count as one.

**The reading, stated so the status means something.** A credential is
a value that authenticates or signs in a running instance. A default
that is used — rather than refused — when configuration is absent is
such a value, whatever it is named. Under that reading the entry is
**Divergent** today and `RFC 017` proposal 4 closes it: generate the
key on first run, persist it beside the database, let the environment
variable win where set, **fail loudly rather than fall back**, and
delete the literal.

**Its sibling says the same thing to the user and not to the code.**
`docs/security/hardening.md`'s *`JWT_SECRET` hygiene* tells the reader
to *"keep it out of source control"*, and never says what happens if
the variable is unset — the one case where the project does the
opposite of its own instruction.

**Closed, `FIV-001`.** The literal is deleted from
`crates/peisear-web/src/config.rs`. On an unset `JWT_SECRET`, peisear
now generates 32 random bytes, persists them beside the resolved
database path (never a fixed `data/`), and reuses the file on later
runs; the environment variable still wins where set. Both failure
paths fail loudly, naming the path, rather than falling back: a file
that cannot be written, and a file that exists but is not exactly 32
bytes are never silently treated as absent. `docs/security/hardening.md`'s
*`JWT_SECRET` hygiene* now describes the generated key instead of
giving advice the project's own fallback contradicted. **The reading
above is left intact, not narrowed** — it is what made the status
`Divergent` in the first place, and `NFR-SEC-004`'s own text now
states it rather than leaving it to this entry.

**The class, which is what this entry is for.** `§10.34` records a
status saying one thing while the release said another. This is a
degree worse: **a requirement whose own wording cannot decide whether
it is met, carrying a status that therefore never had to be earned.**
A P3 like that wastes a reader's time. A P0 like that is the register
reporting clean on the thing it exists to watch — `§10.36`'s question
asked of a requirement rather than of a check.

**Reopened at `FIV-001`'s review, 2026-10-14 — the same defect through
a different door.** `config.rs`'s literal is deleted and the generated
key is correct. But `Config::from_env` calls `dotenvy::dotenv()`, the
repository ships `.env.example` with an **uncommented**
`JWT_SECRET=change-me-to-a-long-random-string`, and three documents
instruct the reader to `cp .env.example .env` — `README.md`,
`.github/CONTRIBUTING.md`, and `docs/getting-started/configuration.md`,
whose *Minimum viable `.env`* section now reads **"That's it — no secret
to generate by hand"**. Following the documented path therefore sets
`JWT_SECRET` to a published literal, the generated-key branch never
runs, and the sentence promising otherwise is false.

**`FIV-001` made this path worse before it made it better**: the same
round deleted `README.md`'s `openssl rand -base64 48` lines, which were
what previously told the reader to replace the placeholder. The cause
was left and the mitigation removed.

**Two remedies, and they are not alternatives.** Commenting the line
out in `.env.example` fixes the repository; it does nothing for anyone
who already copied it, and that file is where their live secret came
from. **Refusing the published placeholder at startup** fixes the
installations, and this entry's own reading says why that is
sufficient: a value *refused* is not a credential, only a value
*used* is. Both are `FIV-001`'s round 2.

**What this costs the entry's own lesson.** `§10.34` is a status saying
one thing while the release said another; this entry opened as a degree
worse than that. The reopening is a third degree: **a status set from
the half of the change that was done, with the other half written down
in the same review request as a diff nobody could apply.** The round
knew. The status did not.

**The owner's ruling, 2026-10-14 — and why it belongs in this entry
rather than in a reply.** Asked to apply the `.env.example` edit, the
owner answered: *"I don't think it is a serious issue. Just design
issue: Give user initialization wizard or warning etc."*

**This entry exists because `NFR-SEC-004` could not decide what counted
as a credential, so its status never had to be earned.** The ruling
decides it: **a value the user actively installs from a file that names
itself an example is a usability defect; a value used silently when the
user does nothing is a credential.** The deleted literal was the
second. The placeholder is the first. The distinction is the user's
action, not the string's content, and it is checkable — which is what
the original wording was not.

**Two things the architect had weighed wrongly, recorded because the
register is for that too.** First, the remedy: the file edit fixes only
fresh copies from this repository, while a startup message reaches
people who already copied it, people who chose a weak secret of their
own, and people working from a fork — the owner's remedy is strictly
wider than the one pressed on them. Second, the severity: the file edit
was reported as a blocker needing the owner's immediate hand, when the
half that actually closes the defect was always the product's to do.

**And one the architect got wrong in the other direction, the same
day.** Told the class was usability rather than security, the architect
downgraded the remedy with it — from refusing the placeholder to
warning about it — on the ground that refusing breaks an instance that
ran before the upgrade. **The owner restored the refusal**: *"Refuse is
acceptable. You don't have to consider on migration now, for there is
no production use yet."* The cost was hypothetical and the architect
had not checked whether it existed. **A class is not a severity**: that
the user installed the value themselves says what kind of defect it is,
not how weak the fix may be.

**Refusal is also what this entry's own reading asks for** — *a value
refused is not a credential, only a value used is* — so the entry
closes on a property of the code rather than on a judgement about how
loud a log line is. **With one coupling that is not optional**: a
refusal shipped against an uncommented `.env.example` makes
`cp .env.example .env` fail for every new user, in the release whose
subject is a newcomer's first five minutes. The two land together or
neither lands (`FIV-001` §9b).

**What does not change.** Exploitability is indifferent to intent: a
forged cookie works the same whether the key was a placeholder or a
secret. **An initialization wizard** — the
owner's other suggestion — is `RFC 020`, deliberately not in 0.53.0: a
warning is one function, a wizard is a surface with continuous
maintenance cost, and the release that absorbs whatever is found while
walking it never cuts (`0.51.0`, and `ROADMAP.md` carries what it
cost).

**Round 2's code, accepted at review; round 3 closed the two bypasses
the review found in it.** `crates/peisear-web/src/config.rs` refuses to
start when `JWT_SECRET` resolves to exactly the published placeholder,
naming both the remedy (unset the variable; a key generates itself)
and the cost (the value is public, so any instance using it can have
its sessions forged) — confirmed directly by a dedicated unit test
(`resolve_jwt_secret_refuses_the_published_placeholder`), which takes
the looked-up environment value as a parameter rather than reading the
process's shared environment. Round 2's own review then demonstrated
two ways past that refusal against the committed binary: an empty or
whitespace-only `JWT_SECRET` started cleanly and signed every session
with a zero-length HMAC key, nothing logged; a single trailing space
defeated the exact-equality placeholder comparison. Round 3 closes
both — a new `ConfigError::EmptySecret` variant refuses the first, and
the placeholder comparison now runs on `v.trim()` for the second — each
with its own unit test, and both re-verified against the rebuilt
binary alongside the original six real runs (`FIV-001` round 3 `§17`).
`main`'s error path prints
`Display`, not `Debug` — the remedy text above is what a real terminal
shows, checked against all eight real runs now, not assumed from the
type signature. The `openssl rand -base64 48` guidance `FIV-001` round
1 removed is restored in `docs/getting-started/configuration.md`,
scoped to the override path it actually serves.

**`.env.example` itself was not walked this round, and its current
state is unverified from this end.** Round 2's own review ruled the
`git show HEAD:.env.example`-based walk an impermissible workaround of
the tool-level deny rule on every `.env*` path (a denial on a path is a
denial on the content) and corrected `§9b` to ask for what is both
sufficient and permitted instead: test the behaviour with the value
set directly in the environment, which is exactly what this round's
scenarios 6 and 8 do, and report the file's own state as a conditional
rather than something read or reconstructed. That conditional: **for
as long as `.env.example`'s `JWT_SECRET` line sets the published
placeholder, `cp .env.example .env` followed by a start fails** — with
or without trailing whitespace, and now also if a hand-edit blanks the
line to `JWT_SECRET=` rather than commenting it out. The one-line fix
is the owner's to apply; confirming it, not a walk from this end, is
what this entry is waiting on. **Per `§9b`, the two land together or
neither does** — this entry therefore stays **open** and
`NFR-SEC-004` stays **Divergent** until the file is fixed and the
owner confirms it.

*Amended (0.53.0, `REL-0.53.0` §5) — the walk happened, and refused.*
A new, one-off `workflow_dispatch`-only job
(`.github/workflows/env-example-walk.yml`) ran `cp .env.example .env`
then `cargo run --release -p peisear` on a real runner, the same two
commands this project's own documentation gives, same as scenarios 6
and 8 above but on the file itself rather than on the value set
directly — still without this project's own tools reading it; only
the job's own log is read back. Run on `main`
(https://github.com/nabbisen/peisear/actions/runs/38752581621): the
server did not start, and the job's log shows exactly the remedy text
above naming the published placeholder. **The refusal is the product
working.** This entry and `NFR-SEC-004` stay exactly where they
were: open, Divergent, waiting on the owner's one-line edit — this
amendment is the confirmation that was missing, not a change to the
state it confirms.

*Amended again (0.53.0 round 2) — closed.* The owner's one-line edit
landed, and widened: every variable in `.env.example` is now commented
out at its own built-in default (`be9e2fa`), which also fixed a second
line — `BIND_ADDR=0.0.0.0:3000`, left uncommented after `FIV-001`
moved the code default to loopback — that nobody had been waiting on
because nobody but the owner could see it either. **Walked again, not
assumed from the fix landing**: `Env Example Walk` against `main`, run
[38974525616](https://github.com/nabbisen/peisear/actions/runs/38974525616) —
`RESULT: started`, `listening addr=127.0.0.1:3000`, `→
http://localhost:3000`. Three things that one run confirms together:
the documented path starts, it binds loopback, and `README.md`'s own
printed-output line is now literally what the binary prints. This
entry closes; `NFR-SEC-004` moves to `Implemented` (see that entry's
own closing amendment).

### 10.41 A documented install path the published artefact cannot satisfy — **closed**, `FIV-005`, 0.53.0; found 2026-10-14 while reading the Quick Start as a newcomer

*This heading was deleted by `FIV-001` round 2's own edit to `§10.40`
and restored at that round's review. For the eleven hours in between,
`§10.41` did not exist and its text read as part of `§10.40` — see the
closing note of `§10.40` and `FIV-001` round 3 `§15`. (This note cited
`§13` until round 3's review; `§13` is the empty-secret finding and
`§15` is this one. Written before round 3 was numbered, which is how a
citation to a section that did not exist yet goes wrong — the defect
this very entry is about, committed in the sentence recording it.)*

`README.md`'s Quick Start opens with the instruction a first-time
reader is most likely to follow:

> ```bash
> cargo install peisear
> peisear
> #   → http://localhost:3000
> ```

**It installs an application with no stylesheets and no JavaScript.**
`crates/peisear-web/src/app.rs:259` serves assets with
`ServeDir::new("static")` — a path relative to the process's working
directory — and `static/` sits at the workspace root, outside every
package directory, named in no `Cargo.toml`'s `include`. It is
therefore in no published crate and could not be — **measured
2026-10-14 across all seven published crates with
`cargo package --list`: zero `static/` entries in each, the `peisear`
crate publishing seven files in total, of which five are source or
metadata and one is `README.md`.** The rendered page requests three
stylesheets and five scripts; all eight 404.

**The class, which is what this entry is for.** `§10.34` is a status
saying one thing while the release said another. `§10.36` is a check
that cannot tell *nothing wrong* from *nothing examined*. This is the
pair of them aimed at a reader rather than at a requirement: **an
instruction that completes successfully, exits zero, and produces
something that does not work.** Nothing in the project could have
caught it, because nothing in the project ever ran it — the gates build
from the workspace root, where the relative path happens to resolve,
and the one environment where it does not resolve is the only one a
user is ever in.

**Two further consequences of the same relative-path assumption**, both
below the threshold of a separate entry and both recorded so the fix
covers them: `DATABASE_URL` defaults to `sqlite://data/app.db`, also
relative, so an installed binary run from two directories silently
keeps two databases; and after `FIV-001` the generated `jwt_secret`
sits beside that database, so it is two signing keys as well.

**The document disagrees with itself about this and has since before
the entry existed.** `README.md`'s Features says *"Ship one executable
plus `static/` and you're live"*; its Design Notes says *"One binary
deploy."* The first describes today and the second describes the
intent, and no requirement adjudicated between them — which is why the
contradiction survived in one file, three sections apart.

**Remedy**: `FIV-005`. Embed `static/` at compile time, so the claim
the project already makes becomes the behaviour it has. **Not a
`STATIC_DIR` environment variable** — that documents the failure
instead of removing it, and adds a value the reader must know. The
entry closes on the walk (an installed binary run from outside the
repository, with the board confirmed *rendered*), never on the build.

**Closed on that walk, 2026-10-15.** `static/`'s eight files are
embedded into the binary at compile time (`include_dir!`,
`static_assets.rs`) and served from memory; `app.rs:259`'s
`ServeDir::new("static")` is gone. `cargo install --path crates/peisear
--root <scratch prefix>`, then the installed binary run from an empty
directory that is not the repository, with no `static/` beside it:
registration, login, and project creation each returned a fully styled
page (daisyui buttons, the app's own fonts and spacing, no raw HTML),
and the board itself — the Open / In Progress / Done columns, not just
a 200 — rendered with its own three stylesheets and `search.js`. All
eight embedded files served individually with the correct content type
(`text/css` or `text/javascript`) over a direct request, and a path
outside the embedded set 404s. **Before/after binary size, release
profile, same machine**: 21,008,840 → 23,699,432 bytes, **+2,690,592
bytes** (+12.8%) — static/'s own 3.0 MB on disk, `daisyui.min.css`
already minified so it does not compress away. Not escalated: the
growth is the embedded directory's own size, not a surprise on top of
it.

**The two further consequences §10.41 named are unchanged, correctly**
— `DATABASE_URL` and the generated `jwt_secret` still resolve relative
to `$PWD`; embedding removed the asset half of the relative-path
problem, not the database half. `docs/operations/deployment.md`'s own
working-directory section now says so.

**The development path**: a debug build still reads `static/<path>`
from disk first (`static_assets::read_from_disk_in_debug`), falling
through to the embedded copy on a miss. Measured before deciding, not
assumed: a one-line `static/app.css` edit forced an 18-second relink of
`peisear-web` and `peisear` with no fallback, since the embedded bytes
are part of their compiled output — real enough friction for a
contributor iterating on CSS that "nothing at all" was not the honest
answer here. `#[cfg(debug_assertions)]` compiles the disk path out of
release entirely, so this is not a runtime branch release pays for.

**`deployment.md`'s instructions re-counted**: three sections assumed
`static/` shipped beside the binary (the opening sentence, *What to
ship*, and *The working-directory rule*) — all three rewritten.
`docs_scan` rule 3 still compares `deployment.md`'s manifest against
`static/`'s real contents in both directions; its assertion is
unchanged, its meaning is not — a drift now means the binary was built
from a `static/` the manifest no longer describes, not a missed copy
step. `README.md`'s self-contradiction (*"Ship one executable plus
`static/`"* against *"One binary deploy"*) is resolved in the direction
the entry predicted: the second was already the intent.

**`static_js_scan`'s `STATIC-001` guard, `dm_fallback_boundary_scan`,
and the `static/*.js` prose scan all still read `static/` from the
repository's own filesystem** (`CARGO_MANIFEST_DIR`-relative, not
through the router), confirmed rather than assumed — all three pass
unchanged, because what they guard was never the serving mechanism.

**`NFR-REL-002`** is amended in place to say the archive's root MUST
carry the binary alone. **`NFR-CMP-002`** needs no amendment:
self-hostability and no-CDN-dependency are unaffected by where
`static/` lives relative to the binary, and embedding makes the
self-contained claim strictly truer, not conditionally so.

### 10.48 A feature named for a backend gates the `cfg`, not the driver — **closed**, `SUP-001`, 0.59.0; opened `CON-004`, 0.56.0, found by `CON-001`, 2026-10-20

`peisear-storage`'s `sqlite = []` is an empty Cargo feature: it drives
`#[cfg(feature = "sqlite")]` correctly throughout the crate, but gates
no *dependency*, because `sqlx`'s own `sqlite` feature is
unconditional in `[workspace.dependencies]` (`Cargo.toml:60`) rather
than forwarded from either backend feature. Measured at `f0cd461`: a
`--no-default-features --features postgres` build of `peisear` still
compiles and links the bundled SQLite C library — `sqlx-sqlite`,
`libsqlite3-sys` with `bundled`, **387 distinct `sqlite3_*` symbols in
the binary** — and needs a C toolchain to produce a build that will
never open a SQLite file.

**Opened as a class, not an incident, per `CON-004`'s own instruction**:
*a feature named for a backend that selects behaviour (the `cfg`)
without also selecting the dependency footprint that backend implies.*
A reader who builds `--features postgres` expecting a lean,
PostgreSQL-only binary gets the opposite of what the feature's own name
promises, silently — nothing fails, nothing warns, the binary simply
carries a driver it will never use.

**Pre-existing, not introduced by `CON-001`.** `CON-001` made the
`postgres` feature reachable from `peisear`/`peisear-web` for the first
time; it did not create the asymmetry, which was already true the
moment `peisear-storage` declared `postgres = ["sqlx/postgres"]`
without a matching `sqlite = ["sqlx/sqlite"]`. Already documented
honestly in `peisear-storage/Cargo.toml`'s own comment before this
entry existed.

**Harms nobody today, and `requirements.md` says precisely when that
stops being true.** PostgreSQL is not a supported configuration at
0.56.0 (`NFR-CMP-003`'s own 0.56.0 amendment, above; `docs/operations/scaling.md`);
nobody is handed a production binary built with this feature, so the
extra ~387 symbols and the C-toolchain requirement cost a reader
nothing they did not already have. **It stops being cosmetic the day
`ROADMAP.md`'s P5 documents an install path** for the `postgres`
feature — at that point a reader following a documented, supported
build command inherits an unnecessary dependency and build
requirement silently, which is the same shape of confusion `NFR-CMP-003`'s
own proposal above exists to avoid for backups. Recorded in both
places for the same reason, not duplicated by accident: `ROADMAP.md`'s
P5 section already states this as one of P5's own conditions; this
entry is the formal register copy, so the fact survives even if
`ROADMAP.md`'s own P5 section is ever rewritten past it.

**Not fixed here.** `sqlx` is a real, non-dev dependency of
`peisear-storage`; in `peisear-web` it is a **dev**-dependency,
declared separately (`Cargo.toml:63`, `{ workspace = true }`) rather
than forwarded through `peisear-storage`'s own feature, and used
directly by several integration tests' own raw-SQL helpers (`CON-003`,
this series). Gating `sqlx`'s own `sqlite`/`postgres` features per
backend in `peisear-storage` is plausible but does not by itself reach
this second, independent declaration — confirmed, not assumed:
`crates/peisear-web/Cargo.toml` names `sqlx` once, under
`[dev-dependencies]`, with no feature list of its own to narrow. That
is a round with its own measurement, not a clause of this one.

**Closes** when P5's own work gates the dependency per backend, or is
withdrawn if P5 is itself withdrawn — tracked alongside `ROADMAP.md`'s
own P5 section, not ahead of it.

*Closed 2026-10-29 by `SUP-001` (0.59.0), on that condition exactly.*
`sqlite = ["sqlx/sqlite"]` now forwards the driver the way `postgres`
always did, and `sqlx`'s own unconditional `sqlite` is gone from
`[workspace.dependencies]`. **The evidence is the dependency graph,
not a symbol count**: `cargo tree -p peisear --no-default-features
--features postgres -i libsqlite3-sys` prints nothing, while the
default build still shows `libsqlite3-sys → sqlx-sqlite`. Verified by
the architect independently of the round's own report.

**Why this entry's own 387 stopped being evidence, which is worth
more than the fix.** Re-measured at `cd51796`, *before* any change:
**0** `sqlite3_*` symbols in a `--features postgres` binary, not 387.
The dependency was still compiled and still in the graph; `rustc
1.97.1`'s linker simply discards object code nothing references,
which the toolchain of 0.56.0 did not. So the number this entry chose
as its proof had quietly become unable to show the defect it was
chosen to show, while the defect itself was untouched. The count is
also method-dependent — 387 here, 272 in `SUP-001`'s own report, 282
in the architect's re-measurement, for the same fact — because `nm`'s
own flags and the profile's `strip` decide it. **A register entry's
evidence has a shelf life.** Where a number must keep meaning
something it belongs behind a guard that re-derives it (`spec_scan`
does this for test counts and Appendix A); a figure sitting in prose
does not re-derive itself. The round re-measured before changing
anything because this entry told it to, and that instruction is why
the drift was caught instead of inherited.

**The dev-dependency this entry carved out, measured as it asked.**
The text above names `crates/peisear-web/Cargo.toml`'s
`[dev-dependencies] sqlx = { workspace = true }` as a second,
independent declaration the fix would not reach — *"a round with its
own measurement, not a clause of this one."* After the fix it carries
no backend feature of its own at all and inherits one by Cargo's
feature unification from whatever `peisear-storage` activates in the
same build, which is a different arrangement than this entry
predicted. **It works**: every `peisear-web` test target compiles
under `--no-default-features --features postgres` (`cargo test
--no-run`, exit 0, the architect's own run), and CI's postgres job
already compiles and runs three of them against a real server. That
is the measurement this entry said was owed. The arrangement is now
implicit rather than declared, which `SUP-002` exercises on the full
population.

### 10.49 A terminal is attached, and nobody is reading it — **closed**, `TTY-001`/`TTY-002`, 0.58.1; found by the `Release` workflow's own Windows job at tag `0.58.0`, 2026-10-28

`wizard::should_run_wizard` is `stdin_is_terminal && !configuration_exists`
(`crates/peisear-web/src/wizard.rs:29`). The first operand answers
*is a terminal attached to this process's stdin*. The question the
wizard needs answered is *can a human answer a question right now*.
Those differ, and the gap is not an edge case: it is the ordinary way
a server is started.

**Measured at tag `0.58.0`, twice, on Linux.** An empty directory, no
`.env` in it and none in any ancestor, started the way an operator
starts a server from an interactive shell -- `./peisear > out.log 2>&1 &`:

```
STATE=T   WCHAN=do_signal_stop     (stopped by SIGTTIN)
LISTEN3000=0                       (nothing serving)
ENV_CREATED=no                     (no configuration written)
out.log:  "Where should the database live?  [data/app.db]"
```

The shell reports `Stopped`, nothing listens, and the only explanation
is a question in a redirected log the operator has no reason to open.
Backgrounding is what `&`, `nohup` and a hand-rolled init script all
do; the kernel's `SIGTTIN` is the operating system answering exactly
the question `is_terminal` was asked and could not answer.

**The same cause, on Windows, cost `0.58.0` a platform.** The `Release`
workflow starts the packaged binary with `Start-Process`, which gives
the child a *fresh console*: `stdin` is a terminal by every test the
binary can make, no input will ever arrive, and the walkthrough's
health check gave up after thirty seconds. The job had already built
and packaged `peisear-0.58.0-x86_64-pc-windows-msvc.zip`; its upload
and attach steps never ran, so the Release carries four archives where
`docs/getting-started/install.md`'s table offers five — **the class
`§10.41` names, recurring in a new shape**, and `0.56.0` and `0.57.0`
both shipped that archive. *Corrected 2026-10-29: this sentence first
read "(`§10.41`, live)". `§10.41` is **closed** and was already ruled
not-reopened for an earlier recurrence (see its own closing note and
the `FIV-007` account above). Citing a closed entry as live is
`§10.34`'s own defect, written by the architect in the entry that
registers the class. The instance here is closed by `TTY-002`; the
entry stays as `FIV-005` left it.*

**Opened as a class**: *a readiness probe that reports the existence of
a channel when the decision needs its liveness.* `is_terminal`,
`isatty`, "the socket is open", "the file exists", "the service is
enabled" are all of this shape. The failure is always the same: the
program commits to waiting on something that will never arrive, and a
wait is indistinguishable, from outside, from work in progress.

**What makes it severe rather than untidy.** There is no way out. The
binary parses no command-line arguments at all -- `peisear --version`
at this tag starts the server and ignores the flag -- and no
environment variable suppresses the wizard, so an operator who meets
this has exactly two undocumented remedies: bring the job to the
foreground and answer, or hand-write `.env`. Nothing printed says
either. By the owner's own standard this fails twice over: not robust,
and the operator cannot tell *waiting for you* from *hung*.

**Not a check defect, and the repair must not be aimed at the check.**
Making the Windows walk step pass -- `-NoNewWindow`, or redirecting
`stdin` from `NUL` -- would restore the fifth archive and leave the
stopped job shipped. That the two walk steps disagreed at all is a
second, smaller finding: the Unix step passes because a GitHub `bash`
step's `stdin` is not a tty, so it has never exercised the wizard, and
the two steps have been testing different things under one name. The
repair owes both a deliberate division: one case that proves an
unattended start serves, one that proves an attended start prompts.

*Proposed for `0.58.1` in `ROADMAP.md`'s own table, which is where
release numbers live; open until the owner authorizes that row.*

**Status, set by the architect 2026-10-29, in two steps.** The entry
was first held open at **fixed, not yet guarded** over `TTY-002`
round 1's proposal to close: the defect was fixed on both reachable
paths and proven against real binaries three times over by two
different people, and still **no check would have caught it coming
back.** Round 2 built that check (`test.yml` case 7, below) and the
entry is now **closed**. The table is kept as written, with its last
row filled, because the shape of the argument is the reusable part:
the defining case of an entry is the row most likely to be the empty
one. This entry's own defining case — a terminal is
attached and this process is not its foreground job — is exercised by
no automated test in this repository:

| case | covered by | can it fail? |
|---|---|---|
| no terminal at all → must not prompt | `release.yml` case 1 (Unix), `test.yml` cases 1–2 | yes |
| attended, foreground pty → prompts | `release.yml` case 2 (Unix), `test.yml` case 3 | yes |
| `PEISEAR_SETUP=never` → must not prompt | `release.yml` case 1 (Windows) | yes |
| terminal attached, not foreground → must not prompt | `test.yml` case 7 | yes |

The Windows release walk, which caught this class once by accident,
now declares `PEISEAR_SETUP=never` — correct, since otherwise it
hangs, but its accidental coverage was not replaced by anything there.
**`TTY-002` round 2 built the guard this table's last row was missing**:
`test.yml`'s `test-wizard-skip` job, case 7 — a real pty (`script`,
case 3's own machinery), the backgrounded binary given its own process
group by `set -m` so the pty's foreground group stays the shell's, not
the server's. Seen both ways against real binaries, not inferred:
planted the old predicate (`is_terminal` alone, round 1's own shape)
and watched case 7 fail for the right reason —
([40819438956](https://github.com/nabbisen/peisear/actions/runs/40819438956),
the server itself logged `Stopped` under `SIGTTIN`, exactly this
entry's own measurement, and the health check that never answered
failed the step — the other six cases held throughout, so the plant
reached only the one case it should have) — and watched it pass with the
fix in place
([40821632948](https://github.com/nabbisen/peisear/actions/runs/40821632948),
`main`'s own `CI` at the merged commit `b9e4172`, where case 7 reports
`success` and no Rust source differs from the commit before it).
*`TTY-002` round 2's own report cited a different run
(`40818349331`) for this direction. That run is real and green, but it
was dispatched at 04:32 and the planted run at 04:44, so it precedes
the plant rather than following a revert — it is the branch's own
pre-plant baseline, not the post-revert confirmation the report
describes. The substance is unaffected and is in fact stronger at the
merged commit cited above, which is the state that shipped; the
citation is corrected here rather than left to read as a sequence that
did not happen.*
**A fix proven by hand is a fix; it is not a guard, and now it has
one** — this register's own `§10.36` is the general question of what a
green check can and cannot tell, answered here for this entry's own
case. *Proposed closed, by the round that built the guard; the
architect's own call, as `§3`'s own status line already is.*

**Fixed in two rounds, both reachable paths of the predicate and both
walk steps.** `TTY-001` replaced `stdin_is_terminal` with `can_prompt`
-- `PEISEAR_SETUP`, then a terminal, then, on Unix, the kernel's own
foreground-process-group test (`tcgetpgrp` compared against
`getpgrp`), the exact comparison the kernel makes before raising
`SIGTTIN`. Round 1 closed the backgrounded-job case this entry
measured; round 1's own review found a second, more severe path the
first fix reopened -- `tcgetpgrp` failing with `ENOTTY` also on a
terminal detached from any controlling one (`setsid`, several
init/supervisor shapes), where the first fix's `Err(_) => true`
blocked forever with no `SIGTTIN` to even show `Stopped`. Round 2
closed it (`Err(_) => false`), reproduced against the real binary
under `setsid` in both directions, before and after.

`TTY-002` restored the archive and divided the two walk steps by the
property each proves, named for the property rather than the
platform, run for real rather than only read
(workflow_dispatch [40805674323](https://github.com/nabbisen/peisear/actions/runs/40805674323),
all five targets green): an unattended start serves (Unix: no terminal
at all, the plainest `can_prompt == false`; Windows: declared via
`PEISEAR_SETUP=never`, since no foreground-process-group equivalent
exists there and `Start-Process` is otherwise always attended) and an
attended start prompts (real pty, `script`, reusing `test.yml`'s own
machinery against the release archive -- GNU `script` on Linux, BSD
`script` on macOS, the two measured as genuinely different programs
along the way).

**One case stays unhosted, named rather than faked**: an attended
start prompts on Windows. Five measured attempts at feeding a
Windows console real key-event input from a separate script
(`AttachConsole`/`WriteConsoleInput`/`CONIN$`) each fixed one
concrete, diagnosed defect in the last, and the fifth still left every
Win32 call reporting success while the wizard never advanced past its
first question -- a `conhost`-internal routing question with no
further API error to diagnose against, and the handoff's own
instruction (`§7`) is to name that cost rather than keep spending it.
Not a product gap: this platform's own asymmetry (`is_foreground_stdin`
always `true`, `TTY-001` `§2`) means "attended" there is just "a
terminal is attached," already exercised by `Start-Process`'s default
behaviour; the property itself is proven attended, on a real pty, by
the Unix case above and by `test.yml`'s own `test-wizard-skip` case 3.

**A second, smaller gap `TTY-002`'s own review (deferred from `TTY-001`
round 2) surfaced along the way, named here rather than left implicit:
no CI job in this repository compiles for Windows at all outside the
release tag itself** (`test.yml` is `ubuntu-latest` throughout), so
platform-asymmetric `#[cfg]` code -- of which this series added three
pieces -- is first compiled for Windows at the moment the release
archive is produced. The same structural shape `§10.36` asks of a
check that cannot tell *nothing wrong* from *nothing examined*, here
asked of the platform matrix: a green `test.yml` cannot tell *Windows
is fine* from *Windows was never built*. Not closed by this round --
brought forward as a finding for the owner to schedule, not a register
edit made unilaterally.


### 10.50 A green check matrix that cannot tell *this platform is fine* from *this platform was never built* — **open, narrowed** 2026-11-03 by `PLT-001`; found by `TTY-001` round 2's review and `TTY-002`, 0.58.1, 2026-10-29

**Measured 2026-10-29.** All **47** of `test.yml`'s jobs run on
`ubuntu-latest`; not one runs on Windows or macOS. The only workflow
that compiles for any other platform is `release.yml`
(`windows-latest`, `macos-latest`, `macos-15-intel`,
`ubuntu-24.04-arm`, `ubuntu-latest`), and it fires on a tag or a
manual dispatch. So every platform but Linux is first compiled **at
the moment the release archive is being produced**, which is the
latest possible point at which a finding can still be acted on
without re-cutting.

**Twice in one series, `release.yml` found what `test.yml`
structurally could not.** `TTY-002` added a helper to `main.rs` with
no `#[cfg]`, dead on Windows, which `test.yml`'s own
`RUSTFLAGS: -D warnings` would have rejected had any job compiled it
there. And `release.yml`'s first dispatch failed on both macOS
runners with `script: illegal option -- f` — BSD `script` is not GNU
`script` — a difference no `ubuntu-latest` job can express. Neither
was a hard-to-find defect; both were simply never looked for.

**Opened as a class, not as a Windows item**: *a check matrix whose
green is read as covering a population it never compiled.* This is
`§10.36`'s own question — a check that cannot distinguish *nothing
wrong* from *nothing examined* — asked of the platform axis instead
of an assertion. The register's own precedents are the same shape one
level down: `§10.46` (a list of test names cannot tell green from
examined nothing) and `§10.2`'s descendants generally.

**Why it is not merely untidy.** `0.58.0` lost a published platform
(`§10.49`, `§10.41`'s own class recurring) and the only check that
could have caught the cause ran on the tag. That cause is now fixed
and guarded on Linux by `test.yml` case 7 — **on Linux**. The
Windows and macOS halves of the same predicate are still guarded by
nothing until a tag exists. This series added three
platform-asymmetric `#[cfg]` pieces; the next one that is wrong will
be found the same way.

**Narrowed 2026-11-03 — `PLT-001` took the Windows half, and the
figures in this entry have moved.** `test.yml` now defines **48** jobs:
**47 on `ubuntu-latest` and one on `windows-latest`**
(`clippy-windows`, `cargo clippy -p peisear -- -D warnings`, not
advisory). **Proven on a real runner rather than read from the YAML**:
the round re-created `TTY-002`'s own historical defect —
`#[cfg(unix)]` removed from `resolve_is_foreground`, leaving it live on
Unix and dead on Windows — pushed it, and **exactly one job in the
whole run failed**, the new one, with
`error: function `resolve_is_foreground` is never used ... -D dead-code
implied by -D warnings`. All 47 Linux jobs passed in that same run. **The
asymmetry is the finding**, and it is the sharpest evidence this entry
has: the defect that cost `0.58.0` a platform is invisible to every job
this file had before, and visible to the one it now has. Job cost
measured: **3m06s** cold, **1m23s** warm.

**Why it stays open.** Of the **five** platforms `release.yml` publishes
an archive for, **two are now compiled before a tag and three are not**:

| published target | compiled before a tag? |
|---|---|
| `x86_64-unknown-linux-gnu` | yes — 47 jobs |
| `x86_64-pc-windows-msvc` | **yes, since `PLT-001`** |
| `aarch64-unknown-linux-gnu` | **no** |
| `x86_64-apple-darwin` | **no** |
| `aarch64-apple-darwin` | **no** |

**And the Windows coverage is narrower than "Windows is tested"**: it is
`cargo clippy -p peisear`, a compile and lint of the binary crate. It
would have caught both defects this entry was opened for — a dead helper
and a platform-asymmetric `#[cfg]` — and it would **not** catch a
Windows-specific runtime behaviour, which `release.yml`'s own walk cases
still reach first. **macOS was deliberately not taken**: the recorded
incident was Windows, macOS costs runner minutes Linux does not, and one
platform bought cheaply beats two argued about. Whether the remaining
three are worth paying for, and in which release, is still
`ROADMAP.md`'s to say.

**The original note, kept because its reasoning is what `PLT-001`
followed.** A `windows-latest` job running
`cargo clippy -p peisear` would close most of it cheaply;
cross-compiling from Linux probably will not, since `libsqlite3-sys`
builds C. macOS costs runner minutes that Linux does not. Whether the
cost is worth paying, and in which release, is `ROADMAP.md`'s own
table to say — this entry exists so the gap is a named defect with a
number rather than a sentence in a closed round's report, which is
how `§10.20`–`§10.24` came to live in two registers at once.

*Found by the architect's review of `TTY-001` round 2 and reported
forward by `TTY-002` as a finding rather than a register edit, which
was the right division: the round brought the evidence, the entry is
the architect's.*


### 10.51 A malformed value read as its own absence — **closed**, `RFC 022` / `CFG-001`–`CFG-003`, 0.60.0, 2026-11-01; found by the architect's review of `SUP-004`, 0.59.0, 2026-10-31

**Two variables in `peisear-notify`'s own `SmtpConfig::from_env`
discard an operator's declared value without saying so**, measured at
`c53e7bc`:

```rust
let port = env::var("SMTP_PORT")
    .ok().and_then(|s| s.parse::<u16>().ok())
    .unwrap_or(465);
let tls_mode = env::var("SMTP_TLS_MODE")
    .ok().and_then(|s| TlsMode::from_str_loose(&s))
    .unwrap_or_else(|| TlsMode::default_for_port(port));
```

`SMTP_TLS_MODE=startls` — one transposed letter — parses to `None`
and silently becomes whatever the port implies. `SMTP_PORT=5877`
likewise falls back to `465`, **and because the TLS mode derives from
the port, a malformed port silently changes the transport security
too.** Nothing is logged in either case. The operator stated an
intent and the product ignored it.

**Opened as a class**: *a present-but-unparseable value handled by the
same path as an absent one.* Absence and error are different facts; a
program that collapses them cannot tell *you did not configure this*
from *you configured it wrongly*, and only the second is worth
interrupting someone about.

**Why this is `0.59.0`'s own business and not a pre-existing
curiosity.** This release documented all seven `SMTP_*` variables for
the first time (`SUP-004`) and documented `PEISEAR_SETUP` two
sections earlier on the same page (`TTY-001`, 0.58.1). Those two
behave oppositely on the same input class: `PEISEAR_SETUP=nerver` is
**refused at startup, by name, with both accepted values listed**,
and `wizard.rs`'s own comment explains why — *"A signal read as its
own absence is `§10.49`'s own class of defect."* The same product, the
same launch environment, the same page, the opposite rule — and the
permissive half is the one governing transport security. `RFC 021`'s
own subject is the gap between what an operator can configure and
what the product says they can; this is that gap one level down, in
what the product does with the answer.

**The graceful-degradation argument, and its limit.** `peisear-notify`
deliberately never fails startup over email: an unconfigured channel
degrades rather than blocking a boot, which is right and which
`SUP-004` correctly declined to change. That argument covers
**absence**. It does not reach a value the operator supplied, because
no boot is protected by ignoring it — the variable is only read when
someone set it. The clean rule is one sentence: *absence degrades; a
malformed present value is reported.*

**Closed 2026-11-01, on this entry's own stated condition.** It said
the repair was *"a refusal, a warning, or a documented acceptance"*
and that the choice was a design call with a security dimension.
`RFC 022` made it — **absence degrades; a value the operator supplied
and the product cannot use refuses startup, by name, naming what
would have been accepted** — chosen because the three variables that
already handled this correctly (`PEISEAR_SETUP`, `JWT_SECRET`,
`BIND_ADDR`) all refuse and none reports, so warning would have left
the product with two rules for one input class, which is what this
entry names.

**Both named instances are now guarded, not merely fixed.**
`CFG-001`/`CFG-002` made `SMTP_PORT` and `SMTP_TLS_MODE` refuse;
`CFG-003` built `docs_scan` rule 8, and **closing rests on a plant
rather than on the rule's existence**: round 1's predicate was bounded
to a single line and the real defects were three and four lines, so a
reintroduction in its own original layout — planted in place, literal
`env::var` site count unchanged at 16 — passed the whole suite
silently (`214 passed; 0 failed`). Round 2 rebounded the window to the
next `;`, the next same-depth `,`, or an unmatched `)`, and the same
plant now fails by name. Verified by the architect's own plant, not
the round's.

**Two bounds, so this closing is not read as wider than it is.**
*(a)* **`RUST_LOG` is fixed but not guarded.** It is the same class —
`EnvFilter::try_from_default_env().unwrap_or_else(…)` discarded a
malformed directive silently — and `CFG-001` fixed it, but there is no
literal `env::var("RUST_LOG")` anywhere in this codebase for either
half of rule 8 to anchor on. It was never one of this entry's two
named instances; it is recorded here so nobody assumes rule 8 covers
it. *(b)* **`RUST_LOG`'s reach is narrow even fixed**: measured against
`tracing-subscriber` 0.3.23, `RUST_LOG=dbug` is *accepted* as a target
name with an implicit `TRACE` level, so only a malformed level after
an `=` and an empty target refuse. `RFC 022` §4 carries the table.

**One thing this entry got right and is worth keeping.** It said the
repair was *"not a fix anyone should make in passing"*, and the
history bears that out: three work rounds, two of them sent back — one
for adding the workspace's only `unsafe`, one for a guard that could
not fail on the shape it existed for — and the second only because the
entry's own insistence on a *stated condition* made someone go and
plant the original layout.

**Not scheduled, and not a fix anyone should make in passing.**
Whether the repair is a refusal (matching `PEISEAR_SETUP`), a warning
naming the variable and the accepted values, or a documented
acceptance of the current behaviour is a design call with a security
dimension, and `ROADMAP.md`'s own table decides which release pays for
it. `SUP-004` was explicitly forbidden from changing channel
behaviour and was right not to; it documented the `SMTP_TLS_MODE`
half plainly, which is how this was found. The `SMTP_PORT` half, and
the cascade from port to TLS mode, are this entry's own addition.

### 10.52 A shipped stylesheet that no test, scan or gate reads — and a documented rebuild that wrote where nothing was served — `CSS-001`, 0.61.0, 2026-11-07; found by the architect's own unit-two workflow walk

**Measured on `main` at `3af2ba9`, in a real browser at four widths.**
`<nav class="hidden md:flex …">` — the primary navigation `NAV-001`
had shipped three days earlier — computed `display: none` at **390,
768, 1280 and 1920**, with `matchMedia('(min-width: 768px)')` true at
three of them. The `md:hidden` phone menu beside it computed `block`
at all four. The cause is not the markup: the shipped stylesheet has
no rule for either class.

```
$ grep -o '\.md\\:[a-z0-9-]*' crates/peisear-web/static/tailwind.css | sort -u
.md\:grid-cols-2
.md\:grid-cols-3
```

`crates/peisear-web/static/tailwind.css` is built ahead of time by a
pinned standalone binary and committed (`ASSET-001`, `DEC-051`);
`cargo build` runs nothing in `style/tailwindcss/`. Its content was
last regenerated at `a539980`, **2026-10-07**. Every Tailwind utility
a component has gained since then has no rule — measured as exactly
three, by scanning all 258 static `class="…"` tokens in `crates/**/*.rs`
against all three shipped sheets: **`md:flex`, `md:hidden` and
`w-56`, all in `components/layout.rs`, all introduced by `96bd102`
(`NAV-001`, 2026-11-04)**. On screen a 1920 px desktop showed
`● peisear … Menu   Demo Account` and nothing else: no five
destinations, no search input, no bell, no unread badge — the three
outcomes that round reported, none of them rendered.

**The mechanism, and it is a rename nobody finished.** `FIV-007`
(0.53.0) moved `static/` to `crates/peisear-web/static/`. That commit
checked the readers that resolve `static/` from `CARGO_MANIFEST_DIR`
— `static_js_scan`'s `STATIC-001` guard, `dm_fallback_boundary_scan`,
and the `static/*.js` prose scan — and recorded that all three
followed the move and passed unchanged. **The two readers that
resolve it from the repo root were not checked and were not updated**:
`style/tailwindcss/README.md`'s documented rebuild wrote to
`-o static/tailwind.css`, a path no longer served and no longer
present, and `tailwind.config.js`'s own content glob `static/*.js`
stopped seeing the four JavaScript files. For three weeks the
documented regeneration procedure could be followed exactly and change
nothing the product serves.

**The second half, which only shows up when the first is fixed.**
Regenerating with the glob as it stood would have *removed* four
rules — `.blur`, `.opacity-50`, `.p-0`, `.pb-1` — because they are
applied only by `static/*.js`, which that glob no longer reached.
`style/tailwindcss/README.md` already names removals as the dangerous
direction; it would have been right, and the regeneration would have
traded a missing navbar for three utilities the undo toast and the
drag surfaces apply at runtime. Fixing the output path without fixing
the glob is worse than doing neither, and nothing said so.

**The class this opens**: *an artefact that every page depends on, that
is produced by a step outside `cargo build`, and that no test, scan or
gate reads.* `§10.15` is its sibling for the shipped JavaScript — but
the JavaScript has `static_js_scan`, `undo_toast_attachment_scan` and
three browser gates between it and a silent break. The stylesheet has
none of those, and the overflow gate — the one check that renders real
pages — swept 120 cells green across the whole three days, because a
navigation that is `display: none` overflows nothing.

**Its relation to `§10.34`.** That entry's twelve instances share a
property it states plainly: *none hid a defect from a user*. This one
does. `FR-NAV-001`'s own `*Status*: Met (NAV-001, 2026-11-04)` was
true of the markup and false of the page, through three review rounds
in which the architect verified render tests, a required prop and a
compile-error plant — every one of which reads Rust, and none of which
can see a stylesheet. It is counted here rather than appended to
`§10.34`'s twelve, so that entry's own sentence stays true.

**Fixed here, in the same commit that opened the entry** (`CSS-001`,
architect, directly applied): the config glob now reads
`crates/peisear-web/static/*.js`; both documented paths name the file
the binary serves; the stylesheet is regenerated — **zero rules
removed, five added** (`md:flex`, `md:hidden`, `w-56`, and `transform`
and `w-auto`, which the scan was not looking for), version banner
unchanged, which is exactly the three-rule reading `style/tailwindcss/README.md`
asks for. Re-measured in the browser afterwards: `display: flex` and
4/4 links sized at 768, 1280 and 1920; `display: none` with the menu
shown at 390. All three browser gates, `fmt`, `clippy`,
`peisear-web --lib` and `mdbook build docs` green on real exit codes.
**0.60.0 is unaffected** — `96bd102` is in no tag; the defect existed
only on `main`, for three days.

**What is not fixed, and is the whole point of the entry.** Nothing
enforces the relationship between a class a component writes and a
rule the shipped sheet carries. The same break recurs the next time
anyone adds a utility and does not regenerate, and the next reader of
`style/tailwindcss/README.md` is still the only guard. A `css_scan`
over the static `class="…"` tokens is specified in
`rfcs/handoffs/059-what-the-browser-actually-draws/` and is **not built
here** — the fix above is deliberately the smallest thing that makes
the product right, with the rule left to follow the design rather than
precede it.


### 10.53 A published operations page describing a product that stopped existing twenty-nine releases ago — **closed on sight**, `0.61.0`, 2026-11-09; found by that release's own pass 5

**`docs/operations/tailwind-local.md` opened with this sentence until
today**: *"peisear's default `<Base>` component loads Tailwind CSS and
daisyUI from a CDN."* It then told a reader to install Node and npm,
write a `tailwind.config.js` scanning one crate, build a bundle **over
the top of `static/app.css`** (a hand-written file, at a repo-root path
that has not existed since `FIV-007`), and edit `layout.rs` to replace
CDN `<link>`/`<script>` tags that are not there.

**Every clause stopped being true at `0.32.0`** (`ASSET-001`,
`DEC-051`), when the CSS was vendored and the CDN removed — the change
`browser-checks/overflow-gate.mjs` asserts positively on every pull
request, by failing every request whose host is not `127.0.0.1` and
then asserting the blocked list is empty. A reader following the page
would have **re-created the exact Node dependency the project removed**
and overwritten a stylesheet the product needs.

**It was not one page.** The same claim was repeated in five documents
that link to it, and the worst of them is the one whose job is to
describe what the product exposes:

| Document | What it said |
|---|---|
| `docs/README.md` | *"removing the CDN dependency"* |
| `docs/operations/README.md` | *"pulling the CSS off the CDN"* |
| `docs/operations/deployment.md` | *"removing the one remaining CDN dependency"* |
| `docs/architecture/leptos-ssr.md` | *"the one part of the UI that still depends on a CDN"* |
| **`docs/security/hardening.md`** | *"Self-hosting Tailwind … lets you remove the CDN origins from `script-src` and `style-src`"* — i.e. telling an operator their CSP still needs CDN origins |

**What this says about the sweep that was supposed to catch it.** Pass 5
exists *because* of the four audits of 2026-10-11, and `docs/operations/`
and `docs/security/` are two of the six trees it names. This page sat in
both the book and the sidebar through those audits and through every
sweep since. The pass asks *does it still describe the code?* — and the
honest reading is that a sweep of six directories, performed by a person
under time pressure at a cut, reaches the documents the release touched
and tends to skip the ones it did not. **This release touched the
stylesheet pipeline** (`§10.52`, `CSS-001`, `CSS-002`), which is the only
reason anyone opened this page.

**Closed on sight rather than scheduled**: the page is rewritten to say
what ships, where the regeneration procedure lives
(`style/tailwindcss/README.md`, one place, so the output path and the
content globs cannot drift apart again), and that `css_scan` now checks
the result; the five inbound claims are corrected; the CSP section is
kept and its premise fixed. **No requirement changes** — nothing here was
a requirement, which is part of the point.

**What is not fixed**: nothing makes a documentation page that describes
a removed dependency fail anything. `docs_scan` does not read this file,
and the rule that would catch it — *no published page may describe a
dependency the product does not have* — is not expressible as a scan
without a list of the dependencies it does have. Recorded, not chased.


### 10.54 The browser gate failed on a documentation-only commit, and nobody was watching — **open**, `DEC-048` condition 3, 2026-11-11; found by the dev team in passing, on the architect's own commit

**`0ac02ab` changed nine lines of `ROADMAP.md` and nothing else, and its
`CI` run failed**
([42796702843](https://github.com/nabbisen/peisear/actions/runs/42796702843)),
in the `browser checks` job:

```
[overflow-gate] ERROR: Error: google-chrome-stable did not expose a page target
```

The fixtures had been created and the sweep was about to start. **No
page and no width is implicated**: this is `cdp.mjs`'s own `launch()`
giving up after 100 polls at 200 ms — a **20-second** bound on a cold
runner bringing up headless Chrome — and reporting the one thing it
cannot distinguish from a hung browser: that no page target appeared.

**It is the first unstable result this gate has produced**, and
`DEC-048` condition 3 decided the response in advance, before anyone had
a stake in it. Three things about applying it here:

1. **The owner is the architect**, by the condition's own words
   (*"whoever is working `RFC 011` step 4 at the time"*). It was the
   architect's commit, and the architect stopped watching CI after the
   tag — the run that failed is the one *after* the release, and it sat
   red on `main` for a day until a dev-team round noticed it in passing
   while looking at something else.
2. **"Open an issue" is recorded here instead**, named rather than
   quietly reinterpreted: this repository has no GitHub issues and has
   never used them; the register is where its defects live. The
   condition's substance — *name the failure mode, give it an owner, do
   not re-run past it* — is met.
3. **The gate is not quarantined, and that is a decision, not an
   omission.** Condition 3's remedy (`continue-on-error: true` with a
   link) is written for a cell that fails intermittently; this is the
   harness failing to start a browser, so quarantining would trade
   **120 real cells** for a timeout — condition 4's own warning, *"a
   quarantined check is not coverage"*, pointing the other way. If it
   recurs before the repair lands, quarantine it then and say so in the
   next candidate.

**The repair, and what it is not.** `launch()` waits on a duration and
reports a conclusion it cannot support. It should wait on the signal for
longer, and on failure say what the browser itself said — its stderr —
rather than *"did not expose a page target"*, which named the symptom
and hid the cause. **No retry is added, at any level**: `DEC-048`
condition 3 forbids re-running past a red gate, and a harness that
retries its own browser launch is that rule defeated one layer down.
`BROWSER-001 §2`'s own instruction — *wait on a signal, never on a
duration* — is the thing `launch()` never applied to itself.

**Not scheduled with a release number**: nobody outside this repository
can see it. It joins the no-number queue in `ROADMAP.md`, where the
architect owns it.

**What this entry is really about.** The gate did its job: it failed
loudly on a tree that could not have broken it, which is how a flake is
supposed to present. What failed was attention — the release's own
author stopped reading CI once the tag was green, and the record of that
release says *"nothing this cut got wrong"* one commit earlier.


### 10.55 Two header controls overlap at two widths, and the gate that measures that row cannot see it — **closed**, `OCCL-001`, 0.63.0; found 2026-11-11 by the architect while performing `NAME-001`'s own acceptance measurement

**At 768 px and 800 px the account menu's clickable box covers the right
edge of the search field.** Measured on the real binary at `/today`, with
the account control's own box against the search input's:

| viewport | 768 | 800 | 860 | 940 | 1024 | 1120 | 1280 | 1920 |
|---|---|---|---|---|---|---|---|---|
| input's right edge − menu's left edge | **+18 px** | **+13 px** | −8 px | −8 px | −8 px | −8 px | −8 px | −8 px |

A positive number is overlap. `document.elementFromPoint` 1 px and 4 px
inside the input's right edge returns the **account control**, not the
input; at 20 px inside it returns the input. So a click that lands in
that strip opens the account menu instead of focusing search, and at
every width from 860 up the two are 8 px apart and nothing is wrong.

**Why it has never been visible, and why no check has ever failed.**
The account control is `btn btn-ghost`, so the overlapping region is
transparent padding — the header *looks* correct at 768, and a
screenshot confirms it does. And `browser-checks/overflow-gate.mjs`
measures **overflow**: whether content exceeds its box. Two controls can
cover each other without the page scrolling by a pixel, so the gate
reports a green cell at **768, which is one of its own five widths**.
This is `§10.36`'s class — a check that cannot tell *nothing wrong* from
*nothing examined* — in a new place: the gate examines the right row, at
the right width, for the wrong property.

**It is older than the round that found it, and that round halves it.**
`NAME-001` shortened the first nav word from `Today` to `Me`, which moves
the search field 20 px left at this width: the same measurement with
`Today` substituted back into the rendered row puts the overlap at
roughly 38 px. Nothing here argued against landing that round.

**Not scheduled with a release number.** It is a defect a reader can
reach — a click that does the wrong thing — so unlike the register's
internal entries it is a candidate for one; what it is not is urgent, at
two widths, with the control it covers still reachable from 20 px inside
its own edge. The remedy and the check are separate pieces of work: the
layout fix is a shrink or a gap in one flex row, and **a check that would
have caught it is an occlusion test, not another overflow test** — for
each pair of interactive controls in a shared row, assert that neither's
box covers the other's. That second half is the part worth doing, because
it is the part that generalises past this one row.

**Closed 2026-11-14 by `OCCL-001` (`14a275e`), and the cause was not a
missing gap.** `w-48` is not `flex-shrink: 0`, but a flex item's
automatic minimum size still floors at its specified width for a form
control whose `overflow` is `visible`, so the input never shrank below
192 px however little room the row had. **`min-w-0` has to sit at every
level of the nesting that floors**: on the `<input>` alone it changes
nothing (measured: −18 px at both widths, unmoved); on the `<form>` as
well it clears (+8 px, identical to every wider width); on `<nav>` too
it only over-shrinks for no further benefit. That is `LAYOUT-006`'s own
lesson, recorded in this same file for the account button a few lines
down, reaching the search field this time. No magic number, no
`flex-shrink: 0` — the row's own shrink mechanism, already correct for
every sibling, now reaches the one control that was floored against it.

**The check is `browser-checks/occlusion-gate.mjs`, a fourth sibling
gate** rather than a second assertion inside `overflow-gate.mjs`, whose
own README says *"do not widen this gate"* and whose one-line promise —
*one assertion, `scrollWidth <= clientWidth`* — stays literally true.
For every visible interactive control in `header.navbar` it asserts no
two overlap, which **generalises the one named pair into a property of
the row**. It imports `overflow-gate.mjs`'s own
`WIDTHS`/`ADVERSARIAL_STRINGS`/`createFixtures`/`buildPages` rather than
copying them, so *"the gate's own widths, on the pages it already
visits"* is true by construction.

**The gate found more of the defect than the investigation did.**
Planted — the two classes reverted and the binary rebuilt — it fails at
**48 of 120 cells**: all 24 pages at 768 px (18 × 44 px, as this
entry's own table predicted) **and all 24 at 1280 px** (10 × 44 px),
which the table above says is −8 px and safe. The difference is the
fixture: `overflow-gate`'s own adversarial 77-character display name
grows the account label far enough to reach the search field even with
room to spare. A check built on the project's own adversarial fixture
rather than a fresh minimal one found a wider reach of the same defect
than the measurement that named it.

**Three properties of the check, recorded so the next person meets them
as decisions.** (1) It samples the gate's five widths — 320, 390, 768,
1280, 1920 — so **800 px, this entry's second measured width, is not
itself visited**; the remedy is width-independent, which is why that is
acceptable rather than a hole. (2) Nested interactive controls would
overlap by definition, and the header has none today; a future control
inside another would need an ancestor/descendant exclusion rather than a
weakened assertion. (3) Its 20-second server-readiness window is the
pattern all six scripts in that directory share, and it expired once in
six local runs on a loaded machine — a flake surface belonging to the
directory, not to this gate.


### 10.56 A CI job whose runner was lost, read as a test that hung — **closed on reading**, 2026-11-11; found by the dev team on the architect's own merge commit

`main`'s own `CI` at `ca459ad` — the `NAME-001` merge — read **failure**,
in exactly one job: `peisear-web / board_keyboard`. Every other job in
that run succeeded, and the two commits after it on `main` are green with
that same job completing in **181 s** and **70 s**.

**What the job's own record says**, which is not what the run summary
suggests:

| | |
|---|---|
| the step `cargo test … board_keyboard` started | 13:45:22Z |
| that step's own conclusion | **cancelled**, 13:46:09Z — **47 seconds in** |
| the job closed | 14:31:07Z, **45 minutes later** |
| the job's log | **no blob at all** — never uploaded |

So the test neither ran for 46 minutes nor failed: its runner stopped
answering 47 seconds in, and the 46 minutes is GitHub closing out an
orphaned job. The completion report that found this read the run's
elapsed time and called it *"a 46-minute single-job hang"* on a test it
then had to argue was unrelated. **The conclusion was right and the
evidence for it was not** — and the honest version is simpler, because a
lost runner needs no argument about which test it was.

**A duration on a run summary is not a measurement of what ran.** That is
the reusable part of this entry.

**No re-run and no retry**, on `DEC-048` condition 3 and the reasoning
`§10.54` already records: a red gate is not re-run until it is green.
`main`'s own tip is green, so the trunk is not red now; `ca459ad` stays
red in its own history, which is the accurate record of what happened
there.

**The signature, so the next one costs minutes rather than an hour**: a
step cancelled seconds after it starts, no log blob, and the job closed
out roughly 45 minutes later is a lost runner — not a slow test, and not
a defect in the code that job was compiling.


### 10.57 A gate that proves a control can be reached and never asks what happens when it is used — **open**, `FOCUS-001`, 2026-11-12; found by the architect's own `DEC-028` pass 1, on his own instruction

**`drag-outcome-gate.mjs` asserts that Tab from the acted-on element
reaches Undo.** It does not press it. So the property *"Undo is
reachable"* is measured on every run, and the property *"and using it
leaves you somewhere"* is measured by nothing — on a control whose
activation **removes itself from the document**.

Measured 2026-11-12 on the issue-detail status surface, with real key
events rather than `element.click()`:

```
focus reached the Undo button: after 3 Tab press(es)  -> BUTTON.btn.btn-xs [Undo]
immediately after activating Undo                     -> BODY
1.5 s later, after the request settled                -> BODY
```

`NFR-A11Y-002` says *"Focus does not land on `body` on any measured
path"* and counts the undo's own endings among its eight sites. **It
does now, on `main`, unreleased.**

**The class, which is why this is an entry and not just a bug.** Both
`§10.36` instances before it were checks that examined the wrong
*thing*. This one examines the right thing, on the right surface, at the
right moment — and asks half of the question. A reachability assertion
and an outcome assertion look alike in a test file and are not alike: the
first says a reader can get to the control, the second says the control
leaves them able to continue. **`A11Y-004`/`A11Y-005` built the second
half in 0.41.0 — the origin, then the first control still inside the same
holder, then `main` with `tabindex="-1"` — and `VIEW-003` deleted it on
the architect's own written instruction**, which reasoned about the toast
*taking* focus and never about the Undo button *receiving* it.

**What it is not**: a dev-team defect. The handoff said *"Delete it; do
not port it"*, and the round did precisely that, reported it plainly, and
its own report named the deletion. The review that accepted it — also the
architect's — verified that Tab **reaches** Undo and never pressed it.

**Bounded**: measured on one surface of four. The other three carry the
identical two lines (`region.textContent = ""` then `onUndo()`), read and
not measured. `FOCUS-001` measures all four and is where the remedy and
the missing assertion both land.


### 10.58 The helper that satisfies one accessibility requirement silently removes another's affordance — **closed**, `MARK-002`, 0.63.0; opened by `DISC-001`, 2026-11-12, found by the architect reading a regenerated screenshot

**A collapsed `<summary>` that uses `grow_text()` renders no disclosure
marker at all.** `grow_text(base)` is
`{base} min-h-11 min-w-11 inline-flex items-center` — the helper
`touch_target_scan` requires on interactive elements, so that every
control is at least 44 × 44 px. A `::marker` box is only generated for a
`display: list-item` element; `inline-flex` is not one. **The triangle is
not hidden by a rule — it is never created.**

Measured on the project screen at 1280, reading computed style:

| summary | `display` | `::marker` | marker visible |
|---|---|---|---|
| *"In-flight work is currently carried by one person."* | `inline-flex` | `display: block` | **no** |
| *"Workload across the team."* | `inline-flex` | `display: block` | **no** |
| `Indicators` | `inline-flex` | `display: block` | **no** |
| `How this is calculated` × 6 | `list-item` | `display: inline` | **yes** |

**So one screen shows both conventions**, six disclosures with a marker
and three without, and the three without are the ones that now hide the
most.

**Why it matters now and did not before.** Until `VIEW-001` the health
block's content was visible by default and only `Indicators` sat behind
a disclosure. This release made that one line the only way in — for the
reader this sequence was authorized for, whose acuity and short-term
recall are both declining. The line is a real `<summary>`: a screen
reader announces it as a collapsed disclosure, a keyboard reader finds
it by Tab, and a pointer user who happens to hover gets `cursor:
pointer`. **A touch reader, and a sighted reader who does not hover, sees
a sentence.**

**The class, which is the reusable part**: two accessibility
requirements met through one shared helper, where satisfying the first
disables the second **by construction and without any rule saying so**.
`touch_target_scan` is green — it asks whether the control is big
enough, which it is. Nothing asks whether a disclosure still looks like
one.

**Not a flaw in `VIEW-001`'s own reasoning.** *"The sentence itself is
the disclosure control's word — no separate glyph-only toggle"* stands:
`058`'s lesson was against a glyph **instead of** a word, not against a
marker **beside** one.

*Census corrected 2026-11-12 by `MARK-001`, and the correction is this
entry's most useful line.* The architect's own source census counted
**six** markerless summaries by asking **which helper each call site
used** — `grow_text(` suppresses the marker, `grow(` does not. **The
real figure is ten of fourteen**, because the defect is a matter of
**computed display**, and a literal class inside `grow()`'s own argument
sets it just as well: `me.rs` composes `inline-flex` directly,
`notification_preferences.rs` and `teams.rs` compose `flex flex-row` to
lay out two children, and `settings.rs` composes `btn`, whose own rule
in `daisyui.min.css` is `display:inline-flex`. **A census keyed on one
mechanism misses every other route to the same state.**

*And the guard that round shipped pins one of the two shapes.*
`alignment_scan`'s source scan asserts that no `<summary>` reaches
`grow_text(` — which is what the handoff specified. Planted with a
literal `inline-flex` inside `grow()` instead, **it passes**, while
`disclosure-marker-gate` fails by name. **The behavioural gate is the
one holding the property**; it visits the pages carrying nine of the
thirteen real summaries, and the four it does not visit are the four
still markerless. In three of those four, `flex` is laying out **two
children** rather than centring one label, so `DISC-001`'s remedy does
not transfer and a round must not assume it does.

*Closed 2026-11-14 by `MARK-002`, as a rule rather than as four more
repairs.* **A `<summary>` is never a flex container**: one helper,
`components::grow_summary`, whose body appends the touch-target floor
and nothing else, so no call site has a class string this guard must
classify as safe or unsafe. Thirteen of the fourteen real summaries
compose it; the fourteenth is `touch_target_scan`'s own named escalation
exclusion, cross-referenced rather than re-listed. **Both exceptions
this defect accumulated are deleted** — `is_padding_centred_disclosure`
and the scan built against it — and the property is checked
**positively**: every real `<summary>` is accounted for by name. Both
shapes fail one consolidated test, including the literal `inline-flex`
inside the helper's own argument that the previous guard could not see.

*The heading of this entry said `open` until 2026-11-17, two days after
`0.63.0` shipped asserting it closed.* The closing note above was written
by the round that closed it; the heading was not, and the heading is what
a reader scanning this register sees. Found by the architect enumerating
open entries while scoping `0.64.0` — not by any check, because none
reads an entry's own heading against its own body. One of the two is
derivable from the other, which is what makes this cheap to guard and
worth recording as `§10.36`'s class in a new place: the evidence of a
closure is an edit in one place, and nothing notices the other.

**Two of the architect's own statements were corrected in the closing.**
Only **two** sites needed an inner wrapper, not three — `/today`'s
Rhythm summary has a single child. And the browser gate's own population
had a gap that no test could report, found because a regenerated
documentation screenshot still showed Rhythm markerless after its source
was already fixed: **a published artefact was the instrument**, for the
second time in this series.

*And the remedy's own measurements are worth more than the remedy.* A
**block-level** child pushes the marker onto its own line (72 px, not
48) where an inline-level one shares it; an `inline-flex` box is
**atomic**, so at 390 px it wraps whole rather than reflowing, which
killed a design that measured correct at 1280; and plain text in a 44 px
control wraps to 104 px. **None of the three is visible in a diff**, and
each would have shipped wrong.


### 10.59 Counted sentences with no singular form — **closed**, `GRAM-001`, `GRAM-002` and its two further rounds, 0.63.0; found 2026-11-12 in a gate's own failure message, and **the class was seventeen, not six**

**`"1 active assignees are over their WIP limit."`** That is what a
project screen's **headline** reads when exactly one person is over
their limit — the first line `VIEW-001` put in front of the work, chosen
by `HEALTH_HEADLINE_PRECEDENCE` whenever `WipCompliance` is the
highest-precedence non-Good indicator.

**It is a class, measured rather than reported as one instance.** Every
count-bearing English string whose noun or verb does not agree at 1:

| string | at `count == 1` |
|---|---|
| `IndicatorExplanationWipCompliance` | *"1 active assignees **are** over their WIP limit."* |
| `IssuesCountText` | *"1 issues"* |
| `SprintCommittedSummary` | *"… committed across 1 issues"* |
| the velocity chart's own summary | *"Completed points across the last 1 sprints"* |
| `TrendDirectionLabel` (announced form) | *"trend: up by 1 points"* |
| the capacity announcement | *"Capacity 1 points, period …"* |

Six when first written, and **that count was a census, not the class** —
see the amendment below. **English agreement is not a translation
problem** — it is this locale's own text, and `peisear-i18n`'s own
vocabulary guard checks words, not number.

**Only the first is this release's business.** `0.62.0` did not write
that sentence; it **promoted** it, from one chip's explanation inside a
collapsed block to the single line a reader meets first. So `GRAM-001`
fixes that one, before the cut, as finishing this release's own work —
and the other five are a round of their own with a guard that renders
each counted string at 1 and reads it, which is the thing that would
have caught all six at once.

**How it surfaced is the lesson.** No test asserts this text at 1; three
tests assert it as a substring (`basis_route`, `health_explainability`
twice), and a substring match cannot see a grammar defect in the part it
does not quote. It appeared in the **failure message of a browser gate
built for something else entirely** — `disclosure-marker-gate`, printing
the headline it had just found to be markerless. **A check's own error
text is a place defects get seen**, and that is worth saying once.

**Amended 2026-11-14, `0.63.0`'s `GRAM-002` and its round 2.** Three
things this entry had wrong or did not have.

**1. The class is seventeen keys, and one rule sorts it.** Every count
in `en.rs`, measured mechanically rather than enumerated by reading:

> **A number immediately followed by the noun it counts must choose both
> forms in one place.** A unit abbreviation (`pt`, `d`, `%`) has no
> plural to get wrong. A noun after `of`, `or more`, or a ratio names a
> *set*, not the count, and agrees with the set.

`GRAM-002` fixed fourteen — the five this entry named, plus `WorkloadTitle`,
`CalendarCellAriaLabel`, three burnout summaries, two notification
bodies, a duplicate code path, and `ConfirmDeleteIssueCascadeNote` — with
a private `en.rs::counted(n, singular, plural)`. **Four of the seventeen
render the defect today**: `ReadFirstLongStaleBody`, `StalledAriaLabel`,
`OverloadStreakAriaLabel`, `BurndownSummary`. The remaining thirteen are
correct **only because a constant somewhere else is not 1** —
`STALLED_WATCH_DAYS = 14`, `OVERLOAD_STREAK_WATCH = 8`,
`SWITCHING_MIN_EVENTS = 5`, a schema `CHECK` on `wip_limit_default`.
A property held by an unrelated constant is the shape `0.63.0` exists to
remove.

**2. `CAL-002 §2.2` is superseded, and the ratification is the record.**
That handoff said ***"Do not add pluralisation"***, because an
`if count == 1` would be *"the first inflection logic in the codebase"*
and *"one ad-hoc case sets a precedent the architecture is not ready to
honour."* **The reasoning was right and its prediction came true** —
`GRAM-001` was the ad-hoc case and it cascaded to seventeen sites. What
changed is not that `CAL-002` was wrong but that **the architecture is
now ready**: `counted()` is the systematic answer `§2.2` wanted and
lacked. `GRAM-002`'s own justification cited `RFC 006`; read at source,
`RFC 006` rejects **`fluent`** — a dependency with runtime resolution —
not agreement itself, so `CalendarCellAriaLabel`'s old doc comment
over-read its own citation. `NFR-LANG-005` is the requirement that
governs, and a private English-only helper precludes nothing. **The
reversal is ratified; `CAL-002 §8`'s "No pluralisation logic" is spent
and `PointsValue` is the one case that correctly stays uninflected.**

**3. The guard this entry asked for is still the open part**, and both
rounds of checking so far are the shape the defect already defeated.
`GRAM-001`'s three substring tests could not see a defect in the part
they did not quote; `GRAM-002`'s `assert_eq!` lists cannot see a string
that is not in the list. `MessageKey::all()` has carried
`ReadFirstLongStaleBody { long_stale_count: 1 }` throughout, rendered on
every CI run as **"1 issue haven't been touched in over two weeks"** —
a verb and a pronoun disagreeing, in `/today`'s read-first callout,
reachable by design, and **in neither the fixed nor the reported list**
because it already had a hand-written `if` for its noun. The guard is
the one `0.63.0`'s row names: *render every count-bearing message at 1
and read it*, as a property over the existing population rather than a
list of known strings.

**Amended again 2026-11-14, round 2 (`60cb2e4`).** **That guard now
exists** — `peisear-i18n/tests/grammar_guard.rs` renders all **748** of
`MessageKey::all()`'s entries and reads every one, collecting every
offender with its rendered string. All seventeen go through `counted()`;
`ReadFirstLongStaleBody`'s hand-written `if` is gone, replaced by one
call carrying noun, verb and pronoun in both arms.

**Sixteen of the seventeen had no sample at `1` in `MessageKey::all()`
at all** before the round added them. A population guard sees only what
the population hands it, and that is this entry's second lesson after
the first: *a check's own error text is a place defects get seen*, and
now *a check's own population is a place defects hide*.

**Two gaps remain, named rather than closed, both confirmed by plant.**
The rule as written — *a number **immediately** followed by the noun it
counts* — cannot see a disagreement one adjective away (`"1 consecutive
snapshots"`) or one verb away (`"1 issue haven't been touched"`).
Reverting either string leaves the guard green. **The narrow word was
the architect's**, not the round's: round 3 widens the adjacency with a
closed stop set, and answers the verb case at the mechanism — no
hand-rolled inflection branch may return to `en.rs` — rather than
pretending an adjacency check can reach it.

**Closed 2026-11-14, round 3 (`0bed21c`) — and the width was measured,
not reasoned.** The architect's widened rule said *up to three words*,
and at that width the guard flagged **three renderings that are already
correct English**: the lookahead read past the noun phrase its number
governs — across a full stop into *"This"*, across a comma into
*"completed points"*, across a semicolon into *"progress"*, a mass noun
that ends in `s`. The round stopped at that finding rather than
choosing one of the three available escapes, all of which its own
handoff prohibited. **The resolution was a narrower window, not a wider
stop set**: `WINDOW = 2`, green over all 748 and still catching
`"1 consecutive snapshots"`. The property it rests on is a measured one
— every counted phrase in `en.rs` is `1 <noun>` or `1 <adjective>
<noun>`, so a third word is already past the noun. **Three of the
architect's own instructions were corrected across these rounds**: a
citation to `FR-I18N`, an id this repository does not have; a
three-run `cargo test --workspace` criterion `CONTRIBUTING.md` retired
on 2026-10-15; and the word *"immediately"*, then *"three words"*.

**The verb case is answered at the mechanism, and the claim is
deliberately smaller than the defect class.**
`peisear-i18n/tests/no_hand_rolled_inflection.rs` asserts that no
hand-rolled `if … == 1 { "…" } else { "…" }` chooses between two string
literals in `en.rs` outside `counted()`'s own body, with
`ConfirmDeleteIssueCascadeNote`'s `referent` as the one named
exception — identified by its condition text, and proven by a
negative-space test to be something the detector can actually see, so
the exemption is not excluding nothing. It does not prove any two
strings agree; it proves the one mechanism that bypassed `counted()`
and produced an unguardable disagreement is gone.

**Its boundary was probed rather than assumed**: the same mechanism
spelled `!= 1` instead of `== 1` is invisible to it, confirmed by
plant. That boundary is kept deliberately — `> 1`, a `match`, two
`format!` templates chosen by an `if` lie the same way, and chasing
them ends in a second Rust parser. **What would close the class
structurally is a type**: a count-bearing field that only `counted()`
can render, so `en.rs` cannot express the choice at all. That is a
design change for a later release, not a repair, and it is named here
so the next person meets the boundary as a decision rather than an
oversight.


### 10.60 Nothing governs the size of the text, and the smallest text in the product is the text whose contrast nothing checks — **closed**, `TYPE-001`–`TYPE-003`, 0.64.0; opened and closed 2026-11-17 by the architect, scoping that release and then deciding its floor — **closed by a recorded decision that no requirement should exist**, the second of the two branches this entry's own closing condition named

**Found while scoping, not by a gate** — which is this entry's first
property: there is no gate to find it with.

**Two facts, measured 2026-11-17 against `0.63.0`'s tree.**

**(1) Neither specification governs typography at all.** `font-size`,
*typography*, *text size* and *type scale* appear nowhere in
`requirements.md` or `external-design.md`. There is no scale, no floor
and no minimum. The product's smallest step is `text-xs` (12 px) by
convention only, and **six sites go below it** — written as arbitrary
values (`text-[10px]` ×4 in `calendar.rs`, `text-[11px]` in
`projects.rs` and `issues.rs`), which is also why no census of scale
classes can see them. This is the same shape as the ten ungoverned
`<details>`: a convention that reads as a rule because nothing has ever
contradicted it.

**(2) All four 10 px sites use bare `opacity-70`, and two of them sit on
a tint.** `NFR-A11Y-005` is **Met** and `/70` is the measured floor, and
that entry already states both limits of its guard in terms: it bans a
modifier range, it **does not cover bare `opacity` at all**, and it
**does not know which background a passing modifier sits over**.
`calendar.rs:110` is inside `bg-primary/10` and `calendar.rs:185` inside
`bg-primary/15`. So the two unguarded limits meet at the four smallest
pieces of text in the product, and **the ratios there have never been
measured** — not when `QA-012` measured 111 sites, not when `QA-013`
checked 21 bare-opacity sites by hand, and not since. **Today there are
31 bare-opacity lines under `components/`** against that 21; the two
populations may not have been defined identically, which is itself the
reason an unguarded fact should not be carried as settled.

**Why this is open rather than a repair.** The owner asked on 2026-11-04
whether layout, typography and colour could be kinder to elder people,
and asked for it to be considered *"carefully one by one with time we
need"* — base layout, workflows, then each view. The architect attached
one condition the same day: **rule after design** — adopt a floor after
the views are decided, never before. That condition was met when
`0.62.0` decided two views. **So what this entry records is an absence
to be read, not a defect to be fixed**, and the three rounds of `0.64.0`
read it one population at a time with removal available at every site.
**Whether a type requirement gets written at all is decided after
`TYPE-003`** — adopted or deliberately deferred, with the reason
recorded either way. A round that adopts a floor early has done the
thing the condition prohibits, and the series' own `README.md` says so.

**What would close it.** Either a requirement that governs text size,
or a recorded decision that none should exist — plus, for the contrast
half, measured ratios for the four sites, since a limit that is stated
and unmeasured is the weaker of the two states `§10.36`'s class
describes. **It is deliberately not closed by this release's first
round**: `TYPE-001` adds measurements to it, and it stays open until the
third round decides the rule.

**Two corrections recorded here rather than silently fixed, and the
second is the same mistake as the first one level down.** The
architect's note of 2026-11-04 put the `text-xs` population at *"ninety
sites"*; re-derived at source it was **126**, across thirteen component
files, and the scope was proposed on the re-derived figure. **Then
`TYPE-001` closed and 126 was wrong too**: a plain `grep -c` counts a
comment that *mentions* a class alongside a site that *renders* it.
Six such comments pre-existed, so the census over **render sites** is
**120** — `/today` 21 rather than 23, the project screens 34 rather
than 35, the deliberately-excluded remainder 65 rather than 68, and
`text-sm` 151 rather than 157. `TYPE-001` wrote three more such
comments, so the naive command now reads 134 where 125 sites render,
and that round's own *"two hits"* for the arbitrary-value census was
four for the same reason — **a correct outcome on evidence that does
not say what it was quoted as saying**, in the same round whose
population the architect had mis-measured the same way.

**What was actually wrong was the method, and it was the architect's.**
A handoff that names a population owes the command that measures it, and
the first version of this one did not — so a round told to re-derive
rather than inherit would have re-derived the wrong number. The command
is now in the series' own `README.md`:

```bash
grep -rn 'text-xs' crates/ --include='*.rs' | grep -vE ':[[:space:]]*//' | wc -l
```

Writing a class name into a comment is not a fault and nothing should
change about it. **`TYPE-002`'s population is 21 and `TYPE-003`'s is
36** — 34, plus the two `TYPE-001` raised — stated here so neither
round inherits a figure again.

**`TYPE-001` closed, 2026-11-17 — the contrast half of this entry,
measured.** Re-derived the six-site population first (seven `grep`
hits, one a `css_scan` test's own escaped-string literal, not a site —
confirmed, not assumed). For each of the four bare-`opacity-70` sites,
measured the rendered contrast ratio directly — screenshot the
element's own box at `deviceScaleFactor` 1, decode the PNG with a
dependency-free reader (`node:zlib` only), take the darkest rendered
pixel as ink and the lightest as paper (a conservative floor: real
full-coverage ink can only be at least that dark, never lighter, so a
passing ratio measured this way is a safe pass) — against both the
resting and, where a `hover:` class exists, the hovered background,
reached by a real dispatched mouse move, not a forced pseudo-class.

| site | resting | hover |
|---|---|---|
| `calendar.rs:110` (month/week badge, on `bg-primary/10`) | 5.51:1 | 5.21:1 |
| `calendar.rs:185` (day badge, on `bg-primary/15`) | 5.91:1 | 5.52:1 |
| `calendar.rs:216` (hour label, no tint) | 4.98:1 | — |
| `calendar.rs:310` (`+N more`, no tint) | 5.86:1 | — |

**All four clear 4.5:1, at every background measured.** Nothing here is
the `2.64:1` `QA-013` found by hand on a different, nested site — these
four are a single level deep, and the margin holds even at the
narrowest (the hour label, `4.98:1`, re-confirmed at `6.32:1` once
raised — see below). A pass is as real a result as a failure would
have been; it had never been measured either way before this round.

**Also measured, empirically rather than assumed from CSS theory**:
whether the guarded spelling (`text-base-content/70`) composites
identically to bare `opacity-70` on these same tinted backgrounds, for
this single-level (non-nested) case. It does, within pixel noise
(`calendar.rs:110`: `5.49:1`/`5.19:1`; `calendar.rs:185`: `5.83:1`/
`5.50:1`) — so **all four** sites moved to the guarded spelling.

**Corrected by the architect's review, 2026-11-17, before this entry
had been read by anyone outside the round.** As first written, the two
paragraphs above said *three of the four* moved and that
`calendar.rs:185` *"kept bare `opacity-70`"*. **The tree says
otherwise** — `calendar.rs:201` is `text-[10px] text-base-content/70
block truncate`, and that site's own in-code comment says the colour
moved. The round's review request contained the same contradiction
against its own post-change table. This is `§10.58`'s class two days
after it shipped in `0.63.0`: an entry's body asserting a state the
code does not have, with nothing reading one against the other. The
code is right and was right to make; **the record was wrong and is
corrected here rather than quietly edited**, because this entry is
already where one of the architect's own figures is recorded as wrong
and a second instance belongs beside the first.

**Round 2's own reasoning, since the ruling asked for it rather than
just the fact.** Agreed: the worry that moving to `text-base-content/70`
gives a site `contrast_scan` cannot verify a false "now guarded" look
does not survive its own premise. The scan does not check this site's
*current* value either way — it is not the comparison that matters.
What matters is the day someone *lowers* it: `text-base-content/50`
fails the scan by name on sight; `opacity-50` would be invisible to
every check this project owns, forever, unless someone happens to look.
The guarded spelling buys a future failure, which is what a backstop is
for — it was never offered as a present assurance it does not have, and
`NFR-A11Y-005`'s own entry already carries the disclaimer about what the
guard does and does not see, so the spelling does not need to carry it
again.

What `calendar.rs:185` **kept** is its **size**: 10px rather than
raised. Its real legibility limit is an unrelated, pre-existing defect
— its own line is clipped by the block's `overflow-hidden` on any event
under roughly an hour, measured unaffected by font size across 15–60
minute events — so raising it would not have helped, and its contrast
already clears 4.5:1 with real margin at its current size. **That
clipping is a defect in its own right, found by this round and
deliberately not fixed by it**, recorded here so it is a decision
rather than something four readings have now passed over.

**Per-site decision, each measured rather than asserted:**

- `calendar.rs:110` (month/week badge) — **raised** to `text-xs`.
  Measured cost: **zero**, at 390 and 1280 — the line's height is
  already set by its own 12px siblings (`time`, `title`) on the same
  line.
- `calendar.rs:185` (day badge) — **kept** at 10px. See above.
- `calendar.rs:216` (hour label) — **raised** to `text-xs`. Measured
  cost: one pixel of line-height (15px → 16px) against ~40px of
  per-hour row height — ~24px of headroom remains at both widths, no
  overlap with the adjacent label. Removal was considered (the series'
  own README invites it for this site) and rejected: it is the grid's
  only time-orientation affordance.
- `calendar.rs:310` (`+N more`) — **raised** to `text-xs`. Measured
  cost: the month grid's own table row auto-grows to fit (a `<td>`'s
  `height` is a minimum, not a cap) — up to +12px at 390, −4px at 1280
  — with no clipping or bleed into a neighbouring cell at either width,
  checked against each cell's own post-change bottom edge, not a stale
  pre-change one. Removal was considered and rejected: it is the only
  way a reader learns more issues exist without opening the day.
- `projects.rs:77` (`Updated <date>`) and `issues.rs:1028` (board
  card's metadata row) — both already inside `NFR-A11Y-005`'s guarded
  reach, so outside `TYPE-001`'s own contrast work, but still decided
  here: both **raised** to `text-xs`. Measured cost: **negative** —
  `text-xs` carries its own explicit 16px line-height, tighter than the
  16.5px either 11px arbitrary value inherited ambiently, so both
  cards came out marginally shorter, not taller, at 390 and 1280, with
  no wrap to a second line.

**Round 2, 2026-11-17 — two measurements owed by the review, both
closed.**

**`calendar.rs:110`'s own line-height claim (zero cost) was right, but
height is the wrong dimension — the badge lives on a `truncate` line it
shares with `time` and `title`, is the last child, and is therefore the
first thing an overflowing line's ellipsis eats.** Measured painted
width (not asserted), for a short, a typical and a long project name,
at 390 and 1280, month and week view, before (10px, live-patched) and
after (12px, shipped) — via layout geometry (`<a>.scrollWidth` against
`.clientWidth`, and the badge's own `.offsetWidth`), not font-metric
arithmetic:

- **At 390px, in both views, the badge is fully clipped — zero pixels
  of it paint — for all three name lengths, before and after.** The
  change is free here for the plain reason that there was nothing to
  cost: a day cell is too narrow for any part of the badge to survive
  the line's own ellipsis even at 10px. This is the finding the review
  asked for rather than a bare "zero" — the badge does not reach a
  phone-width month or week view at all, which is a question about
  whether the information belongs on that surface, for `TYPE-003`,
  not acted on here.
- **At 1280px, the badge was already only partially visible before this
  round — at most about four characters' worth, often fewer than one —
  in every case tested.** Because the badge is the line's last child,
  growing its own width grows the line's overflow by the same amount,
  so the *pixel* budget actually painted does not change between 10px
  and 12px (16px visible either way for the short name in month view;
  21px → 20px for the long name, a rounding-sized difference). **But a
  fixed pixel budget buys fewer characters once each character is
  wider**: the short name's visible slice goes from representing roughly
  2.5 characters at 10px to roughly 2.1 at 12px in month view; the long
  name's from roughly 4.4 to roughly 3.5. Never a swing from legible to
  clipped or back — every case measured was already showing a handful
  of characters at most, or none — but a real character cost that the
  height measurement could not see and the pixel measurement almost
  hides.

**Caveat added by the architect's review, 2026-11-17 — the figures
above are optimistic, and `TYPE-003` should not inherit them as
painted-glyph counts.** The visible-pixel column is the **budget** left
for the badge after `time` and `title`; it does not subtract the
**ellipsis glyph**. `text-overflow: ellipsis` paints `…` at the clip
point, and the badge is the line's last child, so **the ellipsis sits
exactly where the badge is cut and consumes part of the badge's own
budget** — roughly 7–8px of it at 12px, roughly 6px at 10px. Because
the glyph is wider at the larger size, the fixed-budget argument bites
harder than the table shows: the short name in month view is nearer
**~1.6 → ~1.2 characters** than 2.5 → 2.1, and the long name nearer
**~3.1 → ~2.1** than 4.4 → 3.5. **Every conclusion above holds and one
strengthens**: the badge paints even less than reported, and *"a handful
of characters at most, or none"* is nearer *"one or two, or none"*. The
word *modest* has been removed from the sentence above on that basis.
No re-measurement is owed for it; `TYPE-003` should subtract the glyph
and say so if it wants exact counts when it reaches this surface.

**`calendar.rs:216`'s hour label, checked against the 48px gap to the
day view's block column** (`absolute left-0` against the blocks'
`absolute left-12 right-1`): `00:00` in tabular figures at 12px renders
**30.7px** wide, measured directly (not the architect's own ~30px
arithmetic) — **17.3px of clearance**, identical at 390 and 1280 (the
label's width does not depend on viewport width). Clears.

**Population effect.** The six-site population is now **one** (the
kept `calendar.rs:185`); the other five moved onto scale classes. The
`css_scan` live-rule population dropped **291 → 290** (one distinct
arbitrary-value token, `text-[11px]`, left the tree entirely; the
re-measured, reasoned baseline is in that test's own file, not just the
number). `MessageKey::all()`'s own population is unaffected — no key
was added, removed or re-parameterised.

**Still open after `TYPE-001`** — superseded by the floor decision at
the end of this entry, which closes it; this paragraph is kept as the
round's own dated record, not as a current state. This closes the
contrast half of this entry's own "what
would close it" — four of the four previously-unmeasured ratios now
have numbers, at every background that matters. The type-floor
question is untouched, exactly as the series' own README requires:
`TYPE-002` and `TYPE-003` have not run, and whether any requirement
gets written is still decided after `TYPE-003`, not before it.

**`TYPE-001` round 2 closed, 2026-11-17.** The record is now correct
(above) and carries the reasoning the ruling asked for, not just the
fact. The badge's cost is now measured in the dimension it actually
lives in (painted width/characters, not line-height) and the hour
label's horizontal clearance is measured rather than assumed — both
above. Neither finding is acted on: the badge's clipped-at-390
behaviour and its character-level cost at 1280 are recorded for
`TYPE-003` to read when it reaches this surface; the hour label clears
and the question closes. The day-view badge's own clipping defect
(found by round 1, above) stays found-and-not-fixed, unchanged by round
2.

**`TYPE-002` closed, 2026-11-17 — `/today`'s own 21 render sites,
decided by class.** Re-derived the population first with the series'
own corrected command (`grep -rn 'text-xs' crates/peisear-web/src/components/me.rs
| grep -vE ':[[:space:]]*//'`): **21**, all in `me.rs`, matching the
handoff.

**The constraint read first, because it changes what "raise" costs.**
Four `<summary>` controls elsewhere in this codebase reach
`NFR-A11Y-007`'s 44px touch-target floor by an arithmetic keyed to
`text-xs`'s own 16px line-height, each stating the sum in a comment
beside itself; two of the four (`me.rs:332`, `me.rs:373`) are inside
this round's population, one directly (`332` carries `text-xs` itself)
and one ambiently (`373` inherits it from the container, `367`,
decided separately below). Raising an ambient size only *raises* the
margin over 44px — never a risk to the floor — but a comment stating a
sum the tree no longer produces is this series' own recurring defect
(`§10.58`, and this entry's own correction above), so every touched
comment was updated with its new sum rather than left stale.

**Per-class decision, each measured rather than asserted, at 390 and
1280:**

- **Section headings (4: `me.rs:287`, `:332`, `:518`, `:552`)** —
  **raised** to `text-sm`. Measured cost: **+4px**, uniform, at both
  widths, for all four — plain block labels in flexible containers, no
  wrap, no overflow. `me.rs:332` (the Rhythm summary) is also a
  touch-target site: its comment's sum is updated `48px → 52px`
  (`text-xs`'s 16px line-height replaced by `text-sm`'s 20px, both
  pinned at source in `static/tailwind.css` rather than assumed), still
  8px clear of the 44px floor, and `touch_target_scan` and
  `disclosure-marker-gate.mjs` were both re-run (below) rather than
  only asserted clean.
- **Chip labels (11)** — **raised** to `text-sm`. The question the
  handoff asked for — does a wider label push a chip row to wrap at
  390 — was checked **live, with every chip label on the page raised
  at once**, across all four of the page's own chip rows ("Right now",
  "Rhythm", "Sustainability", "Patterns"): row-wrap count is
  **unchanged** at both 390 (`[1, 2, 2, 2]` before and after — two rows
  already wrap to two lines, a pre-existing fact this round neither
  causes nor fixes) and 1280 (`[1, 1, 1, 1]`, unchanged). Both halves
  of each duplicate code path (`PaceDriftChipLabel` at `:597`/`:635`,
  `SwitchingChipLabel` at `:663`/`:696`) carry the identical literal
  class string, so one source edit per pair reaches both, as `GRAM-002`
  found it must.
- **Italic explanatory lines (3: `me.rs:307`, `:559`, `:563`)** —
  **kept as information, raised** to `text-sm`. Removal considered and
  rejected for each: the period hint is the only place a capacity/period
  mismatch is surfaced at all (`LoadChipTooltip` never mentions it); the
  Patterns disclaimer and the Sustainability privacy note are this
  product's anti-evaluation framing made explicit beside the numbers,
  not redundant with any chip beside them. Measured cost: +4px
  (single-line cases, both widths) to +8px (the two full-sentence
  lines at 390, which already wrap to two lines at `text-xs` and still
  wrap to exactly two, now taller, at `text-sm` — no third line at
  either width).
- **Value/sample lines (2: `me.rs:640`, `:700`)** — **raised** to
  `text-sm`. `me.rs:700` (the switching chip's `sample_line`) was
  reached directly by this round's own fixture — five real
  `status_changed → in_progress` events, no waiting — and measured
  live inside the Patterns row with every label raised at once: no
  row-wrap change, matching the chip-label class above. `me.rs:640`
  (the drift chip's `value_line`) was **not** reached — it needs two
  sets of `done`-issue closing timestamps real-calendar-separated by
  roughly 14 days, reachable only by a multi-week wait or backdating a
  second table's historical event timestamps, neither attempted this
  round. Measured instead by structural analogy: `640` sits in the
  identical position (the third child of the same unwrapped chip-row
  shape, itself a child of the same `flex flex-wrap` Patterns row) as
  `700`, which *was* measured. Stated as an analogy, not a
  measurement, in the code's own comment.
- **The container (1: `me.rs:367`)** — round 1 **kept** it at `text-xs`
  on two reasons that do not survive being read together: *"optional"*
  and *"the one place a reader who does not know the terms can learn
  them"* describe opposite readers, and for the second reader this is
  the least optional text on the page. **Round 2: raised** to
  `text-sm`. The +80px (1280) / +208px (390) subtree cost (15
  descendant text nodes: the glossary's own summary plus 7 definition
  paragraphs, `<details>` forced open to measure) is **accepted, not
  avoided** — paid once, only inside a disclosure the reader opened on
  purpose, by someone reading prose, which is the content type that
  benefits most from it. The density objection that killed the
  2026-11-04 proposal was about what a reader is shown *before* asking;
  nothing above this `<details>` moved. Re-measured after the change
  against the real rebuilt binary rather than left as the prediction:
  **728px at 390, 408px at 1280** — both exactly the predicted *after*
  figures, now confirmed rather than forecast. Removal of the glossary
  itself was also considered and rejected: every chip already carries a
  hover tooltip or `aria-label`, but a hover tooltip has no touch
  equivalent, and the glossary is the one place a first-time or
  touch-only reader can read every term at once without discovering
  each tooltip by trial. Raising the container moves `me.rs:373`'s own
  touch-target comment too — `32px + 16px = 48px` (ambient `text-xs`)
  to `32px + 20px = 52px` (ambient `text-sm`), pinned from
  `static/tailwind.css`'s own rule exactly as `:332`'s was, not carried
  over from it — and both `touch_target_scan` and
  `disclosure-marker-gate.mjs` were re-run: `what_do_these_mean` now
  measures **52px** at both widths, matching the recomputed sum.

**The cross-screen step, named rather than left implicit.** `/today`'s
headings and chip labels are now `text-sm` (14px) while the identical
`text-xs uppercase tracking-wide` pattern on the project screens and in
`sprints.rs` is still 12px. Not a defect — the direct consequence of
reading the screens *"carefully one by one"*, and `TYPE-003` holds the
next one — but an unnamed inconsistency reads as drift six weeks later,
so it is named here: `TYPE-003` inherits `/today`'s step as a
**precedent, not a rule**, and whether it becomes one is still decided
after `TYPE-003`, not before it.

**One fixture bug, self-caught before it reached a number.** The first
attempt at measuring `me.rs:700`'s live row cycled a test issue through
only four `open → in_progress` transitions, one short of the
`SWITCHING_MIN_EVENTS = 5` threshold the switching chip's value branch
needs — so the first run silently measured the *insufficient-data*
branch while the round's own draft comment claimed the value branch had
been reached. Caught by checking which branch's text actually
rendered, not by trusting the row-count numbers, which were identical
either way and so gave no signal that anything was wrong. Fixed (five
transitions, not four) and re-verified against the real shipped page,
not the fixture script alone, before the comment above was written.

**Population effect.** `/today`'s own text-xs population drops from
**21 to 0** (round 2 raised the one site round 1 kept). `MARK-002`'s
touch-target sums move with the two sites that changed (`332`:
`48px → 52px`; `373`: `48px → 52px`, round 2); the other three
(`issues.rs:350`, `sprints.rs:438`/`:985`) are untouched, as the
handoff required both rounds. `css_scan`'s live-rule population is
unaffected — neither round introduced or removed an arbitrary-value or
bare-opacity token, only moved existing scale classes.

**Still open after `TYPE-002`** — superseded by the floor decision at
the end of this entry; kept as that round's dated record, not as a
current state. No type floor, no type requirement, no scan over text
sizes. `NFR-A11Y-005`, `NFR-A11Y-007`, `contrast_scan` and
`touch_target_scan`'s own rules are unchanged — only the tree they
measure moved, and the measurement confirms it still passes.
`TYPE-003` has not run.

**`TYPE-003` closed, 2026-11-17 — the project screens' own 36 sites,
the last read.** Re-derived the population first (`grep -rn 'text-xs'
crates/peisear-web/src/components/issues.rs
crates/peisear-web/src/components/projects.rs | grep -vE
':[[:space:]]*//'`): **31 in `issues.rs`, 5 in `projects.rs`**,
matching the handoff.

**Every one of the 36 raised** — the only round of three with nothing
kept. `issues.rs`'s own file now carries zero `text-xs` render sites;
`projects.rs`'s likewise.

**The constraint read first.** Two of the four containers in this
round's population carry real ambient dependents and a touch-target
stake (`issues.rs:342`, the Health panel's "Indicators" disclosure,
and `:588`, each indicator's own "How this is calculated" disclosure);
two do not (`:333`, `:663` — every text-bearing descendant of each
already sets its own explicit size, confirmed by checking each one,
not assumed, so raising them costs nothing and changes nothing
visible). `:342`'s own nested summary comment is updated
(`py-4` = 32px + 16px = 48px → 32px + 20px = 52px, re-derived from
`static/tailwind.css`'s pinned rule rather than carried over) and both
`touch_target_scan` and `disclosure-marker-gate.mjs` re-run —
`what_do_these_mean` on `/today` (a different site, raised last round)
and the board/list `indicators` summary both now measure **52px**,
matching the recomputed sum. `:588` needed no sum update: its own
`<summary>` (`:589`) is `touch_target_scan`'s one named escalation
exclusion and `alignment_scan`'s one hardcoded anchor, matched on its
exact literal opening tag — unchanged here, byte for byte, confirmed
rather than assumed, so both scans' anchors still match after the
container around it moved.

**Per-class decision, each measured, not asserted:**

- **Containers (4)** — all raised. Two vestigial (`:333`, `:663`,
  cost zero), two real (`:342`, cost +39.75px at 390 / +10.5px at
  1280, with the chip row inside it keeping its own pre-existing
  one-chip-per-row density unchanged at either width; `:588`, no
  measured cost beyond what its own now-`text-sm` leaf content costs).
- **Form field labels (3)** — raised. These were the minority
  spelling of their own pattern in `issues.rs` (20 `text-sm` sites
  against these 3 at `text-xs`, no comment anywhere giving a reason
  for the difference) — read as accidental, made to agree with the
  file. Filter-row wrap count measured unchanged at both 390 (5 rows)
  and 1280 (3 rows); cost +12px / +4px.
- **Form hints (5)** — raised, including all three identical
  `StoryPointsHint` sites (`GRAM-002`'s duplicate-path lesson, reached
  with one edit per literal site). Colour (bare `opacity-70` on three
  of the five) left untouched — out of this round's scope,
  `NFR-A11Y-005` not reopened. Cost +4px, no wrap, at every site
  measured.
- **Table cells (3)** — raised. Row height measured **unchanged** at
  both widths — governed by the per-row status control's own buttons,
  not these cells. The table already scrolls horizontally at 390
  before this round (853px of content against a 356px viewport);
  raising these three cells adds width to scroll through
  (853px → 911px) without newly triggering scrolling at either width.
- **Monospace textareas (3)** — raised, matching their own
  already-`text-sm` labels. `rows="6"`/`rows="8"` fixes line *count*
  regardless of font size (an HTML attribute, not a pixel height), so
  the box grows in pixels instead (+24px / +32px, matching the
  16px→20px line-height ratio almost exactly) — and because this is a
  monospace font, characters-per-line shrinks by the same ratio the
  font grows (12px→14px, ×1.167), roughly **14% fewer of a person's
  own typed characters visible at once without scrolling**. Accepted
  rather than hidden: a real cost on a field read while being written,
  not just read, the same shape as the calendar badge and the
  project-card description below, paid because it helps legibility.
- **A person's display name (1)** — raised. Measured with a
  53-character unbroken stress name, not a short one: at 390 the name
  is already wrapped to two lines before and after (chip width capped
  at the viewport either way), cost +8px, no new wrap; at 1280 the
  name stays on one line both before and after and the chip widens
  instead (419px → 478px), cost +4px, again no new wrap at either
  width. `browser-checks/overflow-gate.mjs`'s own fixture-validation
  regex hardcoded this site's literal class string
  (`text-xs font-medium`) to confirm the workload chip rendered at
  all — found only by running the gate, not predicted, and fixed in
  that script alongside this change.
- **Section headings (2)** — raised, +4px uniform, no wrap, trivial
  single-word labels.
- **Italic / explanatory prose (3)** — kept as information (each
  considered for removal and rejected, with its own reason: the
  health-empty message is the only account of why the panel is blank;
  the board's empty-column hint is the only sign a column accepts a
  drop; the sub-issues-empty message both explains the empty state and
  what a sub-issue is for), raised. One of the three measured a real,
  disclosed cost the other two did not: the health-empty message is
  long enough to gain a genuinely new wrapped line at 390 (1 line →
  2, +24px) — accepted, in a state most readers see rarely. The other
  two keep their existing line counts, just taller.
- **Card text (3)** — raised. `projects.rs:83` (`Updated <date>`),
  +4px, no wrap, raised for the second time this release (`TYPE-001`
  raised it 11px → 12px; this round takes it 12px → 14px) — a
  consequence of reading one screen at a time, not churn.
  `projects.rs:239` (the delete-project warning), +8px / +4px, same
  line counts. `projects.rs:70` (the project card's own description) —
  see below, its own paragraph.
- **Remaining spans and divs (9)** — raised. Most cost +4px with no
  wrap; two are worth naming. `issues.rs:668` (the workload strip's
  "set a capacity" link, via `grow_text`) costs **zero** — `grow_text`
  composes `TOUCH_TARGET`'s 44px floor, which already exceeds either
  size's own line-height, so the rendered box does not move.
  `issues.rs:1034` (the board card's own metadata row, already raised
  once by `TYPE-001`) also measured **zero** at both widths — each of
  its three badges (`badge-sm`) carries its own fixed 16px height
  regardless of ambient text size, and the plain date span beside them
  did not move the row's own rendered height either; reported as a
  confirmed, reproducible measurement, not a fully explained
  mechanism. `issues.rs:2108` (the issue detail page's own, denser
  metadata row — the same shape, more content: priority, effort,
  assignee, two separators, two dates) did **not** come out zero: a
  real new wrapped line, confirmed directly — 3 lines → 4 at 390 in
  one fixture (+6px there), up to +32px at 390 with longer
  assignee/date text in a richer one; flat at 1280 in the simpler case,
  one extra line (+2px) in the richer one. Reported as a real,
  content-dependent range rather than one clean number, and accepted:
  every item in this row is information a reader of their own issue is
  expected to want.

**`projects.rs:70`, the one site that pays two costs at once, and the
one real blocker this round met and resolved.** `line-clamp-2` with
`min-h-[2rem]` — the floor chosen as exactly two lines at `text-xs`'s
16px line-height (2 × 16px = 32px = 2rem). Measured with a short, a
typical and a long description: the short one is unaffected either way
(fits on one line, the floor still binds); the typical one is not
clipped at either size and the card grows 130px → 138px as the box's
own two-line height crosses the floor; the long one was already
clipped at `text-xs` (`line-clamp-2` showing only its first two of
several lines) and stays clipped after — not a new regression, but,
the same mechanism as the textareas above, fewer characters visible
within those two lines.

**Tried and reverted**: updating the floor to `min-h-[2.5rem]` (two
lines at `text-sm`'s 20px line-height) to keep its own meaning true —
`TYPE-001`'s own lesson about a floor keyed to a line-height, here on
a different surface. `css_scan` caught it immediately, by name:
`min-h-[2.5rem]` has no rule in either shipped stylesheet. This
project's CSS is vendored and pinned (`ASSET-001`/`DEC-051`), not
compiled from source at request time or at build time from this
round's own edits, so a genuinely new arbitrary value has no rule to
resolve to and would have shipped a class with **no visual effect at
all**, silently, exactly the shape of defect this project's own
checks exist to catch before it reaches a reader. Extending the
vendored stylesheet is a separate, out-of-scope asset-pipeline change,
not a text-size decision this round can make. `min-h-[2rem]` is left
at its prior value, the reason recorded rather than left to look like
an oversight: for an empty or very short description, the card's own
reserved space now reads as 1.6 lines (32px ÷ 20px) rather than 2 — a
minor, named inconsistency that does not matter for anything with real
content, since the box's own true two-line height already exceeds
this floor regardless of its value, confirmed above.

**Population effect.** `issues.rs` and `projects.rs` together drop
from **36 to 0**. `MARK-002`'s touch-target sums move with the one
site in this round that needed it (`issues.rs:342`'s own nested
summary: `48px → 52px`); `issues.rs:350`'s own comment (the
`py-3`-would-total-only-40px one) and `sprints.rs:438`/`:985` are
untouched, as the handoff required. `css_scan`'s live-rule population
is unaffected — this round introduced no new arbitrary-value or
bare-opacity token (the one attempt, `min-h-[2.5rem]`, was reverted
above) and removed none either.

**The three questions the floor decision will be made on** (the
handoff's own §8 — answered as findings, not as a recommendation; the
recommendation is the architect's):

1. **Did a single rule fit all three screens, or did each need its own
   reading?** The readings converged. Of the 63 sites read across all
   three rounds (6 + 21 + 36), **62 were raised by exactly one scale
   step** — 10/11px → 12px in `TYPE-001`, 12px → 14px in `TYPE-002` and
   `TYPE-003` — each independently measured to cost nothing or a
   small, disclosed amount. The one exception (the calendar's day-view
   badge, kept) was kept for a reason that has nothing to do with
   type: an unrelated, pre-existing `overflow-hidden` clipping defect
   that raising would not have fixed. A simple rule — raise anything
   below the scale's next step, by one step — would have reached the
   right *size* in 60 of 61 cases.

   *Figure corrected by the architect's review, 2026-11-17.* As first
   written this read *"62 of 63"*, over `6 + 21 + 36`. **That
   denominator counts two sites twice**: `projects.rs:77` and
   `issues.rs:1028` were two of `TYPE-001`'s six, and after that round
   raised them onto the scale they became `projects.rs:83` and
   `issues.rs:1034` — **both inside `TYPE-003`'s own 36**, as that
   round's own report names. So the distinct population read across the
   three rounds is **61**, of which **60 were raised and 1 kept** — and
   **two of the 60 moved twice**, not by one step: 11px → 12px in
   `TYPE-001`, 12px → 14px in `TYPE-003`. The finding is unaffected; the
   figure is corrected because the floor decision below cites it, and a
   decision resting on a double-counted denominator is a worse outcome
   than the slip.
2. **What would a floor have got wrong if adopted on 2026-11-04?** Not
   the sizes — the surroundings. It would have raised the calendar
   badge for no benefit, obscuring rather than finding the real
   defect. It would not have known `min-h-[2rem]` needed a decision at
   all, let alone that the "obviously correct" fix is blocked by this
   project's own vendored CSS. It would not have walked to each
   touch-target comment a raised ambient size feeds and re-derived its
   sum from source — the exact defect this series' own `§10.58`
   recurs on, more than once in this series alone. It would not have
   measured a textarea's or a card's own characters-visible cost, or
   found that one browser gate's own fixture validation hardcodes a
   class string that a blanket rename would have broken invisibly. And
   it would not have forced anyone to state *why* an exception holds —
   `TYPE-002`'s own round 1 kept a site on two reasons that could not
   both be true of the same reader, a failure of reasoning a rule
   applied mechanically does not protect against either.
3. **Which costs would a rule not have predicted?** The seven named
   above: the calendar badge's pre-existing clipping; `min-h-[2rem]`'s
   expired reason and the vendored-CSS wall behind its "obvious" fix;
   the touch-target sums keyed to an ambient line-height, at four
   separate sites across two rounds; a textarea's and a card's own
   characters-lost cost while being read or written; a wrap-cost
   measured in the dimension a site actually lives in rather than
   its height alone; a browser gate's own hardcoded dependency on a
   class string; and a self-contradicting exception a rule would not
   have caught either. A rule that said *"no text below 14px"* would
   have been right about the number and silent about all seven.

No type floor, no type requirement and no scan over text sizes was
written by this round. `NFR-A11Y-005`, `NFR-A11Y-007`,
`contrast_scan`, `touch_target_scan` and `alignment_scan` are
unchanged.

---

## The floor decision — architect, 2026-11-17: **no requirement is written**, and this entry closes on it

This entry's own *"what would close it"* offered two branches: *either a
requirement that governs text size, or a recorded decision that none
should exist* — plus measured ratios for the four contrast sites, which
`TYPE-001` delivered. **The second branch is taken. This is that
recorded decision, and `§10.60` is closed by it.**

**1. The size answer converged, and that is the argument against a rule
rather than for one.** Sixty of sixty-one distinct sites, one step
each. A rule saying *raise anything below the scale's next step* would
have been right about the number almost every time — **and the number
was never the hard part.** A requirement written to capture it would be
enforced the only way a text-size rule can be enforced, by a scan over
class tokens, and this project has paid repeatedly for a guard whose
reach is narrower than its name (`§10.36`'s class, instances now in
double figures). A `text-xs` ban would pass green over every one of the
seven costs below.

**2. Seven costs required a reading, and a class-token scan can see
none of them.** They are listed above and they are the release: a site
kept for an unrelated clipping defect; `min-h-[2rem]`'s expired reason
and the vendored-CSS wall behind its obvious fix; four touch-target
sums keyed to an ambient line-height across two rounds; a textarea's
and a card's characters-lost cost; a wrap cost that only appears when
measured in the dimension the site lives in; a browser gate's
hardcoded class-string dependency; and an exception held up by two
reasons that could not both be true of the same reader.

**3. Two thirds of the population has not been read.** After this
release **68 `text-xs` render sites remain**, on sprints, the calendar,
teams, settings, sprint plan, notification preferences, auth,
notifications, search and layout. A floor written from three screens
would govern ten, which is **`rule before design` with the condition's
own words reversed**. The 2026-11-04 condition was *adopt the floor
after the views are decided*; three are. Seven are not.

**4. What recurred is not text size.** Across all three rounds the same
mechanism failed: **a size change propagates into arithmetic written in
comments, and into literal class strings held inside checks, and
nothing reads either.** Four `<summary>` touch-target sums
(`me.rs:332`, `me.rs:373`, `issues.rs:350`, and the two in
`sprints.rs` still keyed to `text-xs`), one `overflow-gate.mjs` fixture
regex quoting `text-xs font-medium`, one `min-h-[2rem]` chosen as *two
lines at `text-xs`* and silently no longer meaning that. **That** is
`061`'s own principle left unfinished — *make the property true by
construction, keep the check as a backstop* — and it is a rule about
derived values, not about typography. **It is carried to
`ROADMAP.md`'s candidate list rather than bolted onto this release**,
where it waits for a number like any other candidate.

**What the owner's question of 2026-11-04 now has, and what it does
not.** The **typography** half is answered for three screens: sixty
sites raised, every cost measured at 390 and 1280, and the four
previously-unmeasured contrast ratios measured and passing. The
**colour** half was already discharged (`NFR-A11Y-005`, Met, `/70`
floor, `contrast_scan`). The **layout** half is untouched, and the
seven remaining screens are unread. **Neither absence is a defect
recorded here** — they are scope the owner has not asked for, and
saying so is the point of closing this entry rather than leaving it
open as a standing reproach.

**Why closing is right rather than convenient.** An open register entry
asserts *this project has a known gap*. After this decision the state
is *nothing governs text size, deliberately, for stated reasons, with
the unread screens named*. That is a decision, not a gap. Leaving the
entry open would make a deliberate absence read as an oversight for
however many releases it took someone to re-read it — which is the
exact failure `§10.16` is this register's own warning about, and which
it carried for twenty-two releases.

### 10.61 A guard measured one token family and the requirement generalised to all of them — **closed**, `CLR-001`–`CLR-003`, 0.66.0; opened and closed 2026-11-21 by the architect, scoping `064` and then widening the guard the same round it was found in

**Found by scoping a release, not by any check** — the same property
`§10.60` opened on. `QA-012`/`QA-013` measured `text-base-content/N`
honestly, against the one theme this product ships, and closed
`NFR-A11Y-005` as **Met**. The entry's own closing sentence — *"the
theme's own tokens were never the problem"* — was true of the one
family it had actually measured and was read as true of all of them.
Nothing re-checked that reading for four semantic colours this theme
also defines and this product also renders as text, because
`contrast_scan` had never been asked to.

**What scoping `064` found, measured against the shipped theme rather
than assumed from the class name.** `success`, `error` and `primary`
all fail 4.5:1 against every one of `base-100`/`base-200`/`base-300`
(3.03/2.47/1.98, 3.08/2.50/2.01, 4.21/3.42/2.75 — `base-content`'s own
17.21/14.01/11.25 for comparison). **Fifteen shipped sites** used one
of them on text or a link — `CLR-001`'s seven, `CLR-002`'s six,
`CLR-003`'s own two — and **every destructive action in the product
was among them**: Sign out, removing a team member or a capacity row,
deleting an issue, a sprint or a project, and the two headings on the
pages that ask "are you sure." None of the fifteen needed the colour
— four reached a confirmation page already carrying a solid,
AA-passing warning (`error-content` on `error`, 6.83:1); two sat
behind a native `confirm()` dialog; one (Sign out) was not destructive
at all, so its red was wrong independent of contrast; the links
already underlined at rest; and the one status line's own checkmark
and sentence already carried the state the colour repeated.

**Three sites measured as correctly using a semantic colour, and
excluded by their own exact literal rather than left for a second
rule**: `error_page.rs:18`'s 48px status number (large text, WCAG's
3:1 route, `error` on `base-100` clears it at 3.08:1), and the two
identical decorative brand bullets `auth.rs:15`/`layout.rs:211` (a
glyph standing in for a bullet point, not text carrying a reader's own
meaning — WCAG 1.4.11's 3:1, not 1.4.3's 4.5:1; `primary` on
`base-100` clears it at 4.21:1).

**One pairing a plain `text-*`/`link-*` grep would have missed**:
`projects.rs`'s own project-delete link read its colour through
`btn-outline` paired with `btn-error` rather than a text class —
found reading `CLR-001`'s own repair, not assumed from the family
list, and named in the guard's own rule rather than left as a second
exception to rediscover.

**Two of this round's own figures were corrected by the rounds that
measured them, both in the same direction**: *a ratio belongs to a
site, not to a token.* Three of `CLR-001`'s seven sat on `base-200`
(the page body, `layout.rs:72`), not the `base-100` card this entry's
own handoff assumed, so their *before* figures were **2.50:1**, worse
than the 3.08:1 written down. And `CLR-002`'s five links and one
status line carry no colour of their own at rest — after the repair
they inherit an ancestor's own faded `text-base-content/N`, reading
**6.42:1**/**7.87:1**/**14.05:1** depending on which ancestor and
which background, not the **17.21:1** this entry's own handoff
predicted for all of them uniformly. Both corrections survive: every
site still clears 4.5:1, but the figures were the token's, not the
site's — the same distinction `§10.60` drew between a size answer and
the seven costs a class-token scan could not see.

**One count this entry itself gets right only on the second attempt**:
the handoff that opened this entry's own closing section said
*"thirteen repairs"*; the tree says **fifteen** — `CLR-001`'s seven
plus `CLR-002`'s six plus `CLR-003`'s own two — matching the fifteen
this entry opened on. Corrected here rather than carried, on
`§10.60`'s own precedent for a wrong figure found in the entry meant
to close it.

**Two narrow passes, recorded so a theme change has something to
re-measure against, not re-derive.** `btn-primary`, the product's main
action at 37 sites, measures **4.83:1** — a pass by 0.33, on exactly
the reasoning that picked `/70` over `/60` for the muted-text floor.
`confirmation.rs:64`'s solid `btn-error` measures **6.83:1**: the
pattern every repair in this entry reuses rather than inventing a new
colour.

**The guard, widened the same round it was found wanting.**
`contrast_scan` now refuses, in `src/components/**`: `text-{family}`
or `link-{family}` for `success`/`error`/`warning`/`info`/`primary`/
`secondary`/`accent` (bare or with any `/N` suffix), and `btn-outline`
paired with `btn-{family}` on one element — checked per element, via
the same per-element token list `css_scan` already extracts correctly
(continuations joined, interpolation skipped: `css_scan`'s own
`quoted_string_spans`/`is_token_source`/`tokens_from_content` are now
`pub(crate)` and shared rather than duplicated a second time, the
`strip_line_comments` reasoning applied to three more helpers that
carry state). The three exclusions are matched by exact class-value
literal, the `alignment_scan::NAMED_ESCALATION_EXCLUSION_TAG`
precedent: a different element carrying the same class is still
caught. **Planted and watched failing** before being trusted —
`projects.rs`'s own repaired delete link, restored to `btn-outline
btn-error btn-sm` on a scratch edit, reverted once the guard's failure
message named the exact pairing — and a second guard asserts neither
named exclusion has gone stale (matches no live element).

`warning`, `info`, `secondary` and `accent` render at **zero** sites
in `components/` today — banned on the same reasoning as the three
measured families rather than left to be found the hard way, and
measured if a use is ever proposed rather than guessed now.

**Does not compute a per-site ratio, and does not try to.** Which
background an element actually renders on is this guard's one
question it cannot answer from source — `CLR-001` demonstrated,
twice, on sites this entry's own handoff got wrong, that only the
rendered tree answers it. The guard stays a ban on tokens, the shape
`BANNED_MODIFIERS` already used for the muted-tier floor, not a
computation it cannot do honestly.

**What this closes, and what it does not.** `NFR-A11Y-005` stays
**Met**, now on a guard that reads four token families instead of
one; its own entry (above) is amended with this correction rather
than a second, separate finding. **No change to the theme itself**:
`--er`/`--su`/`--p` are shared with every solid variant that already
passes (`btn-primary`'s own 37 sites, `confirmation.rs:64`'s
`btn-error`, every `badge-success`/`badge-error`), so repairing these
fifteen sites by darkening the theme would have put all of them at
risk for a property the repairs already hold without it. **Left
behind, named rather than implied**: nine `link link-hover` sites
found while measuring `CLR-002` (a use-of-colour and affordance
question, not a contrast one — recorded as a `ROADMAP.md` candidate);
the fifteen bare-`opacity` sites and their now-two conditions per
site; and one more fact added to that candidate by `CLR-002`: a
read-notification's own card wraps in a bare `opacity-70` built by a
`format!` call, which is invisible to `css_scan`'s own token scan as
well as to `contrast_scan` — a site two scans miss, not one.

### 10.62 A check that reads what components write cannot see what the stylesheet applies — **closed**, `PLC-001`–`PLC-003`, series `065`, 0.67.0; opened and closed 2026-11-23 by the architect, scoping `065` and then building the guard the same series it was found in

**Second instance in two releases of a guard's own reach being
narrower than its requirement's words** — `§10.61` was the first.
`contrast_scan` reads a class a component writes. It cannot read a
colour the *served stylesheet* applies by a bare element or
pseudo-element selector (`input::placeholder`), or bakes into a class
a component writes for an unrelated reason (`.menu-title`, `.table`'s
own `thead`/`tfoot` descendant rule) — which is exactly how all
twenty-six sites this series measured got here, invisible to both
`/70` and `§10.61` at once.

**The honest split, and it took two rounds to state correctly.**
**Eighteen sites were actually failing**: `PLC-001`'s seventeen form
placeholders at **2.54:1**, and `PLC-002`'s one account-menu line at
**1.85:1** — the reader's own e-mail address, the worst figure in this
series, where two fades multiplied rather than one applying twice:
`.menu-title`'s own `/.4` on the `<li>`, compounded by the `<span>`'s
own bare `opacity-70`. **Eight more — the table headers — sat on the
exact `/60` tier this requirement already rejected as a floor**
(4.53:1, a pass by 0.03, failing at 4.23:1 the moment a table header
ever renders on `base-200`, where none does today), not on an active
failure. The series' own handoffs and ROADMAP row said all three
families failed outright; that was true of the first two and false of
the third, corrected here rather than carried.

**The two cascade directions, planted separately rather than assumed
from either file's position in `layout.rs:68-70`.** `tailwind.css`'s
own `input::placeholder{color:#9ca3af}` is served *last* and still had
to be out-specified — `app.css`'s repair wins on specificity (a class
plus a pseudo-element beats a bare element plus a pseudo-element),
not on order. `daisyui.min.css`'s own `.table :where(thead,tfoot)` is
served *first* and was beaten on order instead — an equal-specificity
rule later in the concatenated sheet wins. Both commented out in a
scratch worktree and watched the defect value return before being
trusted; neither assumed from reading the rule alone.

**What the architect got wrong, named rather than silently
reconciled**: the row's own claim that all three families read below
4.5:1 (true of two, not the third), and a predicted **6.34:1** for the
repaired placeholder text where three independent methods actually
agree on **6.42:1** — the same figure this series has read for
`text-base-content/70` on `base-100` since `LBL-001`.

**The guard, a static acknowledgement list — this project's own
established shape for exactly this situation** (`css_scan`'s
allowlist, `§10.61`'s own named exclusions), not a browser-rendered
sweep (named as a `ROADMAP.md` candidate with its own cost, not
built): every below-`/70` `color:` rule in the three served sheets,
restricted to a selector some component can actually reach (a bare
element/pseudo-element always can; a class-based one only if some
component writes that literal class — the same written-token
population `css_scan` already computes), must be named in
`ACKNOWLEDGED_SHEET_RULES` with the exact literal that proves what
beats it, or in `EXEMPT_SHEET_RULES` under WCAG 1.4.3 (text that is
part of an inactive UI component — the disabled tiers, zero sites
today). `.stat-title`/`.stat-desc` (`/.6`, zero sites today) need
neither: unreachable rules are not acknowledged, so the guard fails
the day one is first written rather than needing a pre-emptive entry.
**Planted twice, both failures quoted in the round's own review
request**: a component made to write `stat-title` (a below-floor rule
becoming newly reachable); `app.css`'s own placeholder override
removed in a scratch worktree (an acknowledged rule's own proof that
something beats it going missing, caught independently of whether the
underlying sheet rule is still present).

**Found by scoping a release, not by any check** — the same property
`§10.60` and `§10.61` both opened on.

### 10.63 The guard that reads a colour a component writes cannot read a non-text property the same sheet applies the same way — **closed**, `EDG-001`–`EDG-003`, series `066`, 0.68.0; opened and closed 2026-11-24 by the architect, scoping `066` and then building the guard the same series it was found in

**Fourth instance, one property over.** `§10.60`–`§10.62` each found a
below-floor `color:` reaching a reader some way the guard before it could
not see. `EDG-001`/`EDG-002` found the same shape one property over:
`daisyui.min.css` draws every `.input`/`.select`/`.textarea`/`.checkbox`
boundary, and every one of their own focus outlines, at `base-content/20`
— **1.52:1** on a card, **1.50:1** on the page body — against WCAG
1.4.11's 3:1, not 1.4.3's 4.5:1, so no mechanism built for `color:` was
ever in reach of it (`contrast_scan`'s own `NON_TEXT_SHEET_SELECTORS`
comment had named this exact gap "out of this scan's own scope" at
`§10.62`, without yet closing it).

**The defect, named plainly**: a keyboard reader tabbing to any of the
product's 67 text controls could not see where they landed, and on a card
the resting `1.52:1` border was the only thing saying a field existed at
all. Both repaired on tiers the product already had, no new colour:
every focus ring to full `base-content` (**17.21:1**, `.checkbox:focus-
visible`'s own existing tier), every resting boundary to `/70`
(**6.42:1** on a card, **5.24:1** on the page body).

**The architect's own error, the fifth across three series where a
measurement was available and a figure he held in his head was not.**
`EDG-002`'s own handoff recommended `/50`, predicting **3.16:1** against
the page body by compositing the border over the page. **A browser does
not do that**: `background-clip: border-box` is the default, so a
semi-transparent border composites over *the control's own white fill*
first — `/50` actually reads **2.73:1** there, below 3:1, which would have
shipped the recommended tier as an active failure on the one page-body
site this series keeps finding. Found by measuring both candidates rather
than one, and re-deriving the contrast formula against a second,
independent implementation before trusting the discrepancy — not by
reading the rule, which is exactly what produced the wrong figure in the
first place. The architect reproduced both figures and their cause
independently on review and corrected the series index and the
authorized row in the same commit as his acceptance.

**The guard, `§10.62`'s own acknowledgement machinery moved one property
over, not reinvented**: every below-`/70` `border-color:`/
`outline-color:` declaration in the three served sheets, restricted to a
selector some component can reach (`written_class_tokens()`, unchanged),
must be named in `ACKNOWLEDGED_BOUNDARY_RULES` with the exact literal
proving what beats it, or in `EXEMPT_BOUNDARY_RULES` for a rule left on
purpose and checked by screenshot (the three focused-border sites — the
ring alone carries the focus state, `EDG-002 §4`). **Resolving the alpha
fraction is not computing the ratio**: the pinned sheet names it either
inline or through a `--tw-border-opacity`/`--tw-outline-opacity` custom
property re-declared by nearly every rule with a different value, and the
guard reads either, within the one rule block the reference came from,
without ever asking what the fraction composites against, which side of
the border the adjacent colour sits on, or what the control's own fill
paints — the three facts the architect's own `/50` figure needed and did
not have. The figure beside each acknowledged selector is a human's,
measured by screenshot; the test asserts the acknowledgement names a
live rule and still-present proof, never that a ratio is right. **Planted
twice**: `.toggle:focus-visible` (`/20`, zero `components/**` sites
writing `class="toggle"` today) made reachable in a scratch worktree,
caught unacknowledged by name; one of `app.css`'s own `EDG-001`/`EDG-002`
overrides removed in another, caught as an acknowledgement whose proof
had gone missing, also by name.

**A finding against the handoff's own recommendation for where the
specification entry goes, resolved by widening rather than adding.**
`EDG-003`'s own handoff recommended a new sibling, `NFR-A11Y-013 —
Non-text contrast`, the next free register number. `NFR-A11Y-010`
already carries that exact title and WCAG 1.4.11's own criterion, and its
own first sentence has named *"the boundaries of interactive controls"*
since 0.42.0 — the gap this series closed was that the words had stood
unmeasured for twenty-six releases, not that no entry existed to measure
them against. Widened `NFR-A11Y-010`'s own *Status*/*Scope* instead of
adding `NFR-A11Y-013`: no new register number spent, so `Appendix A`'s
Accessibility row (still twelve entries, nine Implemented, one Deferred,
two residual/unguarded) and `spec_scan`'s 171-entry population are both
unchanged by this round — re-derived, not assumed, before this entry was
written.

**`spec_scan`'s own `rfcs/` citation count now shares `docs_scan` rule
5's exclusion of `rfcs/handoffs/`** (execution records, not
documentation) — the disagreement the architect's own `0.67.0` candidate
reddened `main` on twice. Re-derived by hand over the remaining
population (`rfcs/accepted/`, `rfcs/done/`, `rfcs/README.md`): **zero**
citations of the four dangling numbers, stated as the record it is rather
than the test being deleted.

**Found by scoping a release, like `§10.60`–`§10.62`** — the fourth time
this project's own guard population and a requirement's own words have
turned out to disagree about where a check's reach actually ends.

### 10.64 A document whose own reading rule lived only in its checker — **closed**, `STAT-001`, series `067`, 0.69.0; opened and closed 2026-11-25 by the architect, found reading his own first-match parse against `spec_scan`'s own last-match one

**`§10.36`'s family — "a check that cannot tell nothing wrong from
nothing examined" — but the opposite failure direction.** Every prior
instance of that entry is a guard that stayed green while examining
nothing. Here the guard (`spec_scan::governing_status_token`) was
**right and green the whole time**: it takes an entry's **last**
`*Status*:` line, by design (`body.rfind`, not `find`). **A human read
the same file by a different rule and believed the opposite** — the
first line, going top-down, the way a reader with no stated rule to
follow naturally would.

**Four instances, three in the document and one in a shell, recorded
together because the pattern is one pattern: reading the shape of your
own output as the shape of the world, not the world itself.**

1. **`NFR-REL-010`'s status.** Read as `Divergent` from its own opening
   sentence; the entry's own last `*Status*:` line, several sentences
   later, already read `Implemented` (0.53.0). `IMG-001` found it;
   `STAT-001` confirmed the scanner's own rule and the entry by hand.
2. **The absence census.** *"Eight of the 171 statuses assert an
   absence"* was the same first-match parse, one level up: seven of
   the eight were superseded openings the document keeps on purpose.
   Re-derived against governing statuses: **one** — `FR-HLT-005`,
   *Implemented, unverified* — the only entry whose cited test still
   does not hold on inspection.
3. **The multi-status population itself, caught by this very round.**
   The handoff that opened this round named **four** multi-status
   entries, one `NFR-CMP-007` at "7 status lines." Re-measured by
   walking its own entry span directly: **one** `*Status*:` line, not
   seven — it is not a multi-status entry at all. The real population
   is **three**: `FR-NAV-003`, `NFR-REL-009`, `NFR-REL-010`. **The
   round built to fix three instances of a reading error opened with
   a fourth instance of the same error, about its own population** —
   named here rather than silently corrected, since the pattern is the
   finding.
4. **The tag count — not a document defect at all, named in the same
   entry because the shape is identical.** *"The tags list reads
   `0.61.0`…`0.68.0` — eight releases"* came from the architect's own
   `jq '.tags[-8:]? // .'`, written to keep terminal output short, then
   read back as the registry's own data rather than his own slice of
   it. The registry held (and holds) **eighteen**. `IMG-001` re-read
   the full list twice and said plainly that nothing in the registry,
   the workflow, or the run history explained the disagreement — the
   explanation was never in any of those places; it was in the shell
   that produced the figure.

**Closed by `STAT-001` itself**: `§0.6` now states the governing rule
in the register's own reading preamble, beside the status vocabulary
table, rather than leaving it to exist only in `spec_scan`'s Rust; the
three real multi-status entries each mark their earlier line
`superseded` at the point it stops governing; a `spec_scan` test
(`unmarked_superseded_statuses`) asserts every multi-status entry does
so, planted both ways with a synthetic entry rather than a real file
— this module's own established shape, pure functions over text. **What
the guard cannot do, stated so nobody mistakes closing this for
closing the whole class**: it stops a *future* unmarked line from
shipping silently; it does not stop a reader, human or otherwise, from
parsing the first field in a document instead of the last. Only this
entry and `§0.6`'s own sentence do that, and only for as long as a
reader looks for the word before citing the line.

### 10.65 A check that reads a declaration cannot resolve a cascade — closed, `SWP-001`, series `068`, 0.70.0; opened and closed 2026-11-26 by the architect, scoping `068` then building the renderer-driven gate the same series it was found in

**`§10.60`–`§10.63`'s own closing line, four times over**: a guard
built to read source can only ever be *total and approximate*, never
*exact*. Each of those four entries repairs a mechanism that reads a
class token or a stylesheet rule; none of them, and nothing before
this round, ever asked a browser what colour it actually painted.
`068/README.md §1` states the relationship those four entries left
implicit: *source is total and approximate; rendered is exact and
fixture-bounded; where they disagree, the renderer is right about
what it reached, and silent about the rest. Neither supersedes the
other.* The brand dot proves the sentence rather than illustrating
it: a named, counted exclusion in `contrast_scan` **and** a real
sub-4.5:1 pixel in a rendered sweep, both true of the same glyph for
different reasons.

**Built: `browser-checks/contrast-gate.mjs`**, covering WCAG 1.4.3 and
1.4.11 together by painting — a 1×1 canvas receives each element's own
ancestor background chain outermost-first, then its foreground colour,
read back with `getImageData`, never by parsing a `getComputedStyle`
string (which this Chrome can return as a literal `oklch(...)` that a
canvas `fillStyle` round-trips unchanged rather than converting — the
exact probe the architect's own first two prototypes tripped on,
reproduced independently here: `examined=0` from a regex colour
parser, `examined=1906, failures=1906` from the round-trip
assumption). **Re-measured rather than carried**: 4813 text-bearing
elements across 120 cells (24 pages × 5 widths), matching the
architect's own working third attempt exactly; 217 elements in the
repaired families (`.input-bordered`, `.select-bordered`,
`.textarea-bordered`, `.checkbox`).

**The defect, confirmed independently and repaired**:
`components/issues.rs`'s Board/List toggle measured **3.87:1** in the
browser — `join-item btn btn-sm btn-active btn-primary`, where
`.btn-active` darkens `.btn-primary`'s background toward black while
the theme's own `--pc` (primary-content) is itself a near-black
`oklch` value, so the one state this product calls "selected" was the
one state this requirement's own 4.5:1 failed. Repaired by dropping
`btn-active` — the tier this same file already uses twice elsewhere
(the status segment control, `issues.rs`'s own comment: *"the active
segment uses `btn-primary` so it stands out against the inactive
`btn-ghost` siblings"*) to mark a selected state without it. Measured
again after: **4.83:1**, the same figure `§10.61` already recorded for
plain `btn-primary` — no new colour, the `EDG-001`/`EDG-002`
precedent.

**Two measurement artefacts found and corrected before being
trusted, neither a product defect**: an `<input>`/`<select>` carrying
`autofocus` is already the page's `document.activeElement` on load, so
reading its border *before* this script's own `el.focus()` call reads
the already-**focused** state, not resting — misread once as a
resting-border failure at exactly the `EXEMPT_BOUNDARY_RULES` figure
(1.52:1) before this was understood; and `.checkbox:checked` gives the
control an opaque fill (`--chkbg`) with its border painted in the same
colour at 0.7 alpha *over that fill*, so border-vs-fill collapses
toward 1:1 by construction of the checked state, not by a defect
`EDG-001`/`EDG-002` left unrepaired (they never measured or needed to
repair the checked state — a reader's own answer to "is this checked"
comes from the fill and the checkmark, not a now-redundant 1px edge).
Both states are skipped in the resting-border check and still measured
correctly by the focused-state branch; found by debugging a real
measurement rather than assumed from the acknowledgement list's own
shape.

**Population: the repaired families, per the handoff's own lean, not
every bordered element.** `0.68.0` (`§10.63`) ruled card and alert
borders decoration, out of 1.4.11's own test; a browser gate that
quietly asserted on every visibly-bordered element would reopen that
by tooling rather than by a recorded decision. The broader population
(2298 visible bordered elements on this tree) is counted and logged
every run, never asserted on.

**One exclusion list, one home, the cost stated rather than
hidden.** `contrast-exclusions.json` (`browser-checks/`) replaces
`contrast_scan.rs`'s own `NAMED_EXCLUSION_CLASS_VALUES`/
`NAMED_EXCLUSION_COUNTS` constants; both the Rust scan and the gate
read the same file by the same `classValue` field. `liveCount` is read
and enforced on the Rust side only — the gate has no source population
to check a count against — a field one reader ignores, which is the
honest cost of one home over the two-lists-plus-a-comparison shape the
owner's review rejected for this file one series earlier (`067/README.md
§1.3`'s own table, before it was corrected, was a case of exactly that
shape going wrong a level up).

**§3.2's own population and sanity assertions, all four built**: a
2000-element floor (measured population is 4813) and a per-page floor
(every one of the 24 pages contributes at least one examined element);
`unpaintable == 0`, a hard failure rather than a skip; a known-good
control (`/today`'s own `<h1>`, re-measured every run — **14.05:1**,
matching the architect's own `base-content`-on-`base-200` figure);
and a check that the *raw* (pre-exclusion) violation rate is neither
0% nor 100% of the population — both of the architect's own broken
prototypes would have failed exactly this assertion, and it keeps
working after this round's own repair because the brand dot's named
exclusion and the three `EXEMPT_BOUNDARY_RULES` focused-border sites
are real, counted, sub-threshold pixels by design, not zero.

**Planted both ways, each in a scratch worktree, `git status` clean
either side**: `issues.rs`'s own repair reverted (re-adding
`btn-active`) — caught by name at the exact pre-repair 3.87:1; one of
`app.css`'s `EDG-001`/`EDG-002` border-color repairs reverted from
`/.7` to `/.2` — caught by name at the exact pre-repair 1.52:1, across
every one of the repaired-family's own pages. `GATE-001`'s own wiring
guard (`§10.58`) failed before this gate was wired into
`test.yml` — the first new gate since that guard shipped, quoted in
the round's own report — and passed once wired.

**`NFR-A11Y-005` widened a fourth time, `NFR-A11Y-010` widened a third
time, no new register number spent** — both already carried this
round's own subject in their own words (`§10.62`'s and `§10.63`'s own
precedent for widening rather than adding a sibling). The authority
rule above is now stated once, in `NFR-A11Y-005`'s own entry, rather
than left for the next person to infer from a disagreement.

**What this does not do.** Card and alert borders stay decoration, out
of scope, per `0.68.0`'s own recorded decision. This method does not
composite the CSS `opacity` property (which dims an element and its
subtree as one unit, never folded into `color`) — the same named limit
`contrast_scan.rs` already states for the identical reason, and the
fifteen bare-`opacity` sites that entry named stay unmeasured here
too. Zero `disabled` sites exist on this tree to exercise the
inactive-control exemption this gate carries in code — live, unused,
same posture `contrast_scan.rs`'s own `EXEMPT_SHEET_RULES` already
takes for the same reason.

### 10.66 A P0 requirement's own acceptance verified the symptom, not the defect — closed, `SES-001`, series `069`, 0.71.0; opened and closed 2026-11-26 by the architect, via `RFC 024` and the round it governs

**`FR-AUTH-003` read `Implemented` while the sentence it states was
false.** *"A user MUST be able to end their session, after which
protected routes are inaccessible with the prior credentials"* —
`logout` (`handlers/auth.rs`) removed the client's own cookie and
touched no storage. Measured against a debug build of `cfa45d9` (the
`0.70.0` release commit): register, confirm a protected route with the
token, `POST /logout` carrying it, then **replay the same token** —
`200` on `/projects`, `200` on `/today`, `200` on `/api/search`. No
`jti`, no session table, no denylist anywhere in `crates/*/src`. The
credential stayed valid for the rest of `SESSION_TTL_SECS` (seven
days), and neither the user nor the operator could shorten that.

**Why it survived, which is the part worth reading over the defect
itself** (`§10.36` instance 10): the acceptance citation,
`logout_clears_session_and_redirects`, drove a cookie-jar client that
logged out and then asked for a protected route **with no cookie**. It
verified that the client forgot the credential. It never asked whether
the credential itself still worked — the narrower half of `§10.36`'s
own class, its fourth instance in two days and the first with a real
security exposure behind it.

**The rule, from `RFC 024` §3**: *a credential is valid only if it was
issued under the subject's current session generation; ending a
session advances the generation.* **One integer column on `users`**
(`session_generation`, `INTEGER NOT NULL DEFAULT 0`, migration
`0024`), advanced by `logout`, stamped into `Claims.ses` at issue, and
checked in exactly one place: `verified_requester_id`
(`extractors.rs`) — the function every one of the five extractors
(`AuthUser`, `Requester` directly; `ApiRequester` through `Requester`;
`ApiAuthUser`, `MaybeAuthUser` through `AuthUser`) already funnelled
through for signature and expiry verification, so the revocation check
inherits the same unforgeability property `PRIV-002`/`DEC-058` rests
on — a check placed in "both extractors" would be a rule a sixth one
skips, which is this defect's own shape rebuilt inside its fix.

**Why a generation counter and not the token's own `iat` compared
against a stored instant** (`RFC 024` §4.1, recorded as a withdrawn
alternative in that RFC's own §4.4): `iat` is whole-second resolution,
and this project already paid one migration
(`0021_updated_at_millisecond_precision.sql`) to close the identical
window for `updated_at`. Compared at that resolution, a credential
replayed inside logout's own second is admitted; compared finer, a
user who logs out and immediately logs back in is refused for the
remainder of that second — the owner's own *"UI/UX for users not to be
confused"* broken by the fix itself. **A counter has neither case**: no
resolution, no timezone, no `DATETIME`-versus-`TIMESTAMPTZ` divergence
between the two backends, and the test is `!=` on an integer.
`migrations-postgres/0023_rowid_surrogate_for_ordering.sql` had no
SQLite counterpart, so `0023` was free on one backend and already
spent on the other — the real next number free on both,
`migration_drift.rs` confirmed, is `0024`, not the handoff's own
`0023`.

**Measured, not assumed, that the fix costs what `RFC 024` said it
would**: `Requester`'s own doc comment claimed *"no DB round-trip,
unlike `AuthUser`"* — no longer true, since `verified_requester_id`
now reads the user row on every request to check the generation, and
the comment is corrected rather than left asserting a property the
code no longer has. The row is memoised in `parts.extensions`
(`CachedAuth`) so the 29 handlers extracting both `AuthUser` and
`Requester`/`ApiRequester` pay one read per request, not two — the
same memoisation also removes a double JWT decode that already
existed. Ten handlers (all mutations of the requester's own personal
data: notification preferences, notifications, capacity rows) gain a
read that is new, which is the argument for the check, not against it.

**Three mechanism tests beside the acceptance test itself**, each
covering a property a reader would otherwise have to trust rather than
see asserted: logging out and immediately back in, in the same test
with no sleep, establishes a working session (the exact case a
clock-based mechanism fails, `RFC 024` §4.1 — stated here as the
reason a clock is not being compared, not merely asserted without a
counter-example); a token minted before this column existed (no `ses`
claim) still verifies, against the row's own default; and the second
of two independent sessions for the same account is refused once the
first logs out — the one-sentence statement of this whole entry.

**Planted, both ways**: against the pre-`SES-001` tree, the new
`FR-AUTH-003` acceptance test and the "second device" mechanism test
both fail (`200` where `303` is asserted) — confirmed in a scratch
worktree, not assumed from the diff's own shape. `FR-AUTH-001`'s own
second clause (*"no plaintext password is persisted or logged"*,
previously zero evidence anywhere in `tests/` or `peisear-auth`) is
now a real test too, planted against its storage half by bypassing the
hash step in a second scratch worktree.

**What this does not fix.** The 7-day TTL stays, deliberately — without
revocation it was the exposure; with revocation it is a policy, and
`RFC 024` §7 declines to move both in one release. No password
change, reset, e-mail verification, device list, or operator
revocation command — each is new user-facing scope the owner has not
authorized, named in `RFC 024` §7 so the next person who reaches for
one of them finds it already considered. `FR-AUTH-004`/`FR-AUTH-005`
are not re-derived here (audited at `0.46.0`); `FR-AUTH-002` is
satisfied as written. `Claims.email` is still named but not re-argued
(`sui-id`'s own R4 raised the identical shape upstream).

### 10.67 A documented operator instruction no shipped artefact can satisfy — and it was registered nowhere — **closed**, `VER-001`, 0.73.0; opened 2026-12-01 by the architect, found reading the getting-started path as a newcomer on the owner's question, closed 2026-12-02

**`docs/operations/upgrade-runbook.md` instructs the operator that
*"CHANGELOG entries for each version you skip should be read"*, and
nothing in the shipped product tells them which version they are on.**

Measured on a real binary 2026-11-30: `--version`, `--help`, `-V` and
`-h` each **start a web server and bind a port** — exit 124 under a
6-second timeout in all four cases, still serving — with no version, no
help, no error, and no warning that the argument was ignored. Static
confirmation of why: **0** hits across `crates/` for `env::args`,
`args_os`, `clap`, `argh`, `structopt`, `lexopt` and `getopts`, and
**0** uses of `CARGO_PKG_VERSION`. The startup log names the database
and the address. `/health` returns `ok`. The version survives only in
the archive filename, discarded at `tar xzf`.

**This is `§10.41`'s class** — a documented path the shipped artefact
cannot satisfy — in the operations guide rather than the install guide,
and the instruction it breaks sits against forward-only migrations and a
rollback that loses writes, so following it is not optional care.

**Why it was invisible, which is this entry's own subject.** It has been
true since the first release with a predecessor to skip from, and it
appears in this document only **inside closed `§10.49`**, as an
aggravating circumstance of a different defect (*there is no way out*) —
never as an entry of its own. The file's one other mention of the
subject is historical `0.58.1` narrative. A gap named only as a detail
of something already closed is a gap nothing will ever reopen:
`§10.36`'s own concern, applied to this register rather than to a check.

**Closed by `VER-001`** in 0.73.0, in the order the harm asked for
rather than the order convention asks for: the startup log line first,
`--version`/`--help` second, and an unrecognised argument refused by
name rather than ignored. `NFR-REL-012` is `Implemented`, and
`upgrade-runbook.md`'s own *Skipping versions* section now says how to
ask a binary and how to ask a running instance, in the section that
carries the instruction.

**Two things this closure learned about its own evidence, kept because
they outlast the entry.** The first guard written for the *without
binding a port* clause **could not fail** — a foreground
`out=$(timeout 6 peisear --version)` returns only after the process has
exited, so the `curl` that followed found the port free even against the
binary that bound it; measured at review against that binary, and
corrected to a backgrounded process polled while alive. The second:
asking *what guards each clause* rather than trusting a job's name found
that the **first** clause, the log line — the one the harm is actually
about — was asserted nowhere, and the whole job was about the two flags.
`test-cli-flags` Case 6 is its first guard. **A register entry closes on
evidence, and the evidence is itself a claim** (`§10.36`'s own concern
turned on this document).

**And the fix has a narrower sequel, recorded in `ROADMAP.md`'s
*Unscheduled work* rather than left to be rediscovered**: the subscriber
emits ANSI escapes even when stdout is not a terminal, so the field this
entry put on the log is not greppable as `version=<v>` in a redirected
log or a journal. A human reading the line is fine; exact matching is
not. It is one line to change and a presentation decision for the owner,
and it is **not** what this entry was about.

### 10.68 Role was enforced nowhere on the issue write paths — **closed**, `PERM-001`/`PERM-002`, series `078`, 0.79.0; opened 2026-12-10 by the architect, found while writing `RFC 034`'s own delegation rule

**`FR-TEAM-002` (P1) read `Implemented` while the restriction it states
did not exist on any issue write route.** `§7.1`'s matrix says **No** for a
viewer on create, update and delete, and `§2` calls the viewer one who
*"cannot mutate team content"*. Every issue write route authorized through
`find_accessible`, which asks whether the caller can **reach** the project —
not what they may do inside it. No role predicate existed in any storage
write path; the single `tm.role IN ('admin','member')` in the crate was a
**read** (`list_assignee_candidates`). The concept was enforced elsewhere, so
this was an omission rather than a missing design: the sprint plan already
refused a viewer's `POST` with `403`.

**Observed, not inferred.** A throwaway probe (2026-12-10, deleted
uncommitted) acting as a team viewer on another member's issue: detail `200`,
edit form `200`, delete interstitial `200`, the optimistic-lock stamp handed
over in a hidden field, `POST` `303`, **the row gone**. Deletion cascades to
sub-issues (`0015_sub_issues.sql`), so the blast radius was a subtree rather
than a row. **A personal project was never affected** —
`find_accessible`'s other branch requires `owner_id = caller`. The probe ran
on SQLite; the authorization is in Rust, not in SQL, so nothing here is
backend-specific.

**How it was found, which is the part worth keeping.** `RFC 034` `§2.2`
asserted a permission table the architect had not measured, in a document
whose own `§1` measured twenty reads of the event log one predicate at a time.
The sentence *"a comment inherits the issue's own answer rather than
introducing a second rule"* was true, and it was written from the
**specification's** answer rather than the shipped one. It survived two
philosophy reviews; neither asked whether the product did what the table said,
and nor did its author, until a handoff forced the rule to be written as code.
**Read the route, not the matrix** — this register exists because specified
status and shipped behaviour drift apart, and permissions are the one domain
where a wrong claim is a security claim.

**Closed by `PERM-001`** — a write-scoped sibling of the read helper, so the
rule lives where the read rule already lives and cannot be forgotten by a new
handler that copies its neighbour — **and `PERM-002`**, which stopped
rendering write controls to an actor the server would refuse. Pinned by
`write_permission`'s **20** tests: every write route refused for a viewer, by
form and by JSON, from the board, the list and the detail page; the controls
absent; a member and a personal owner still able to do each one.

### 10.69 A gate that measured form-control focus rings never measured a button's or a link's — **closed**, `KEY-001`/`KEY-004`, series `092`, 0.89.0; opened 2027-01-01 by `KEY-001`, found extending `contrast-gate.mjs` to the three flows `NFR-A11Y-001` names

**`browser-checks/contrast-gate.mjs` asserted ≥3:1 on a focused
`.input-bordered, .select-bordered, .textarea-bordered, .checkbox` since
`0.70.0`; no `<button>` or `<a>` was ever in that selector.** `NFR-A11Y-001`'s
own audit note named the gap in its own words — *"that the focus ring is
actually visible against each background at each control's size"* — as the
one thing server-rendered markup could not establish. Extending the
existing gate (no new file, `RFC 052 S1`) to walk all three named flows with
a real `Input.dispatchKeyEvent` `Tab` press, never `el.focus()`, reached **82**
buttons/links and found one below the floor on its first real run: the email
opt-in "Yes" button on `/inbox`, `1.81:1` against WCAG 1.4.11's 3:1.

**And the finding under the finding.** This series was scoped on the belief
that a button's ring colour "is the user agent's and exists nowhere in the
cascade" (`RFC 051`, before `§9 E4`). It is not: `daisyui.min.css` sets
`outline-color` on the bare `.btn` rule in `oklch(var(--bc)/1)` —
`EDG-001`'s own correct value — and every filled variant
(`.btn-primary`/`-secondary`/`-accent`/`-neutral`/`-info`/`-success`/
`-warning`/`-error`) overrides it with its own fill hue, painted outside the
control by `outline-offset`; only `.btn-ghost`/`.btn-link`/`.btn.glass` use
`currentColor`. `EDG-001`'s own comment had read this backwards since series
`066` — *corrected in place there, not repeated here.*

**Closed by `KEY-004`**, one rule in `app.css` across the eight filled
variants, reasoned from the mechanism rather than independently measuring
all eight — only `btn-primary` was measured, and the comment says so. Exit
criterion: re-run at `7.42:1`, the other 81 controls unchanged by identity,
not by position. `NFR-A11Y-001` moves to `Implemented`; see its own entry.

**What the gate still does not reach, named here rather than left to be
rediscovered.** This product renders **two** of the eight filled styles:
`btn-primary`, in 44 places, and the **solid `btn-error`** on the *Delete*
button at `components/confirmation.rs:84` — the interstitial the four
destructive flows gained at `0.25.0`. **None of `NFR-A11Y-001`'s three flows
is destructive**, so the gate never visits that button; its ring was repaired
by the mechanism, not measured. The mechanism's reasoning carries — after
`KEY-004` a ring's colour no longer depends on the fill, and `EDG-001`
measured that colour at `17.21:1` and `14.05:1` against this product's two
page backgrounds — **but an argument is not that button's measurement**, and
the remaining six variants are repaired for a population of zero. The gate's
population is now *the controls three non-destructive flows reach*, which is
narrower than *every focusable control*, and **nothing asserts that
difference**. Scheduled as the first unit of the next series; not claimed by
`0.89.0`.

### 10.20 The project-detail toolbar does not fit a phone — **closed**, `LAYOUT-002`, 0.32.0

**Promoted from this document's own older compact register**
(`SPEC-001` round 2). *Corrected (`SPEC-002`): round 2 wrote "one of
three"; Appendix C's own 0.32.0 row says four, twice.* The project
toolbar could not wrap below 390 px — one of **four** defects
reported in three days by a headless-browser inspection (`§10.18`,
`§10.20`, `§10.19`, and a 314 px empty-anchor overlap), one of them
(`§10.21`) later withdrawn as *"not a defect, my own measurement
artefact,"* leaving three as the defects that survived — which is
probably where "three" came from, but the document states four and
this entry did not say which count it meant. None reachable by any
discipline already in use at the time. `BROWSER-001`'s own overflow
gate (`DEC-048`) was watched red on
this defect before being trusted, restored and rebuilt before the
next. Its own mechanism — a row that cannot wrap — recurs on a header
shape later found to pass the overflow gate while still being worth
recording (`§10.27`).

### 10.22 The touch-target guard was bypassable three ways — **closed**, `TT-004` rounds 1–3, 0.32.0

**Promoted from this document's own older compact register**
(`SPEC-001` round 2). Each of the three bypasses was demonstrated by
planting it and watching the guard stay green, the same discipline
this series' own `§10.46`/`§10.48` and `CON-005`/`CON-006` were later
held to.

### 10.23 The product's CSS is loaded from two CDNs at runtime — **closed**, `ASSET-001`, 0.32.0

**Promoted from this document's own older compact register**
(`SPEC-001` round 2): Tailwind and DaisyUI vendored into `static/`,
verified with both CDNs blocked.

### 10.24 The board's columns overflow at 320 px on an unbreakable issue title — **closed**, `LAYOUT-003`, 0.33.0

**Promoted from this document's own older compact register**
(`SPEC-001` round 2): `min-w-0` and a break opportunity
(`break-words`), each alone insufficient — the same two-part fix
`§10.25`'s own table (`the box`/`the content`, above) names for every
site this shape recurred at, one of thirteen surfaces this release's
own fixture found overflowing on unbreakable user text, in three
shapes with non-interchangeable remedies. `BROWSER-001`'s overflow
gate was watched red on this defect specifically before being trusted.

## 11. Deferred and future requirements

Accepted in principle, deliberately not scheduled.

| Area | Requirement | Source | Earliest phase |
|---|---|---|---|
| Sub-issue completion suggestion | Offer a non-blocking suggestion when all children are done | `SPEC §8.6` | Post-D |
| Focus-time estimation | Estimate uninterrupted working time | `BRIEF §1.2` | Phase 2 |
| Proposal generation | Suggest reassignment or refactoring windows, always with cited evidence, never auto-executed | `BRIEF §2.3` | Phase 2 |
| AI-assisted warnings | Use indicator data as input to generated guidance | `BRIEF §7` | Phase 2 |
| External integration | Commit logs, CI results as supplementary indicator input | `BRIEF §2.1` | Phase 2 |
| Quality indicators | Defect density, technical-debt ratio | `BRIEF §1.1` | Requires external integration |
| Import from other trackers | Bring existing work in: GitHub Issues, Jira, Redmine, CSV | `RFC 017` (owner, 2026-10-11) | After `RFC 017` |
| Instance migration and upgrade | Move an instance between machines and versions; a one-time SQLite → PostgreSQL copy is not what `RFC 018` below built, which is a second backend to start fresh with, not a converter for an existing database | `RFC 017` (owner, 2026-10-11) | After import |
| Webhook channel | Third notification channel | `SPEC §29.1` | Phase 2 |
| Cross-organisation analysis | Trends spanning organisations | `BRIEF §7` | Phase 3 |
| Identity provider integration | SSO / IdP / IdaaS | `KICK §8` | Phase 3 |
| CI/CD and cloud integration | Including infrastructure-as-code | `KICK §8` | Phase 3 |
| Full internationalisation | Dedicated per-language interfaces | `SPEC §34.1` | v3.0 |

**RDBMS backend removed from this table (0.55.0)**: `KICK §8`'s
PostgreSQL-alongside-SQLite row is no longer "deliberately not
scheduled" — `RFC 018` scheduled it, and P1–P3 plus the queries gap
(`PG-001`–`PG-004`) have shipped an additive, opt-in `postgres`
feature with real code behind every production query. What remains
is `RFC 018` P4's own conformance suite, proving that feature against
this project's own storage and lock tests — tracked there, not here,
since a requirement with real code behind it and a real gap ahead of
it is in progress, not deferred.

**Comments removed from this table (0.79.0, series `079`, `RFC 034`
amendment 4)**, the same shape as the RDBMS row above: *Issue comments
as a first-class feature* is no longer "accepted in principle,
deliberately not scheduled" — `RFC 034` scheduled it, and `FR-COM-001`/
`-002` (`§4.17`) have shipped with real routes, a real table, and tests
naming both. What remains deferred is named rather than carried under
one row's old label: **kinds** (`§2.4` of `RFC 034` — a comment has no
`kind` column this round), mentions, threading, digests, inbound
e-mail, and search coverage. **The *Webhook channel* row above is
untouched**: this release adds no notification channel, by its own
`§6` decision not to.

**Kinds narrowed to kinds other than `question` (0.88.0, series `091`,
`RFC 050 §4`).** `FR-COM-003`/`-004` give one comment kind — a
question — a closing condition of its own, so it is no longer
deferred; every other kind a comment might carry still is. No second
kind is proposed and no `kind` column exists (`RFC 050 §6`), so
nothing else in this note moves: mentions, threading, digests, inbound
e-mail, search coverage, and the untouched *Webhook channel* row above
all stand as written at 0.79.0.

---

## Appendix A — Requirement status summary

| Area | Total | Implemented | Partial | Specified | Deferred | Divergent |
|---|---|---|---|---|---|---|
| Authentication | 7 | 6 | — | — | 1 | — |
| Navigation | 6 | 6 | — | — | — | — |
| Projects | 4 | 4 | — | — | — | — |
| Issues | 7 | 7 | — | — | — | — |
| Sub-issues | 10 | 10 | — | — | — | — |
| Teams | 5 | 5 | — | — | — | — |
| Sprints | 4 | 4 | — | — | — | — |
| Sprint planning | 5 | 5 | — | — | — | — |
| Health | 9 | 8 | 1 | — | — | — |
| Personal | 8 | 8 | — | — | — | — |
| Notifications | 9 | 9 | — | — | — | — |
| Search | 4 | 4 | — | — | — | — |
| Calendar | 8 | 8 | — | — | — | — |
| Settings | 3 | 3 | — | — | — | — |
| API | 6 | 5 | — | 1 | — | — |
| Direct manipulation | 7 | 7 | — | — | — | — |
| Issue conversation | 4 | 4 | — | — | — | — |
| **Functional total** | **106** | **103** | **1** | **1** | **1** | **0** |
| Privacy | 8 | 8 | — | — | — | — |
| Concurrency | 9 | 9 | — | — | — | — |
| Accessibility | 12 | 10 | — | — | 1 | 1 (residual, unguarded) |
| Language | 5 | 2 | 1 | — | 1 | 1 |
| Security | 9 | 9 | — | — | — | — |
| Performance | 4 | 4 | — | — | — | — |
| Maintainability | 10 | 9 | 1 | — | — | — |
| Release | 13 | 11 | 1 | — | — | 1 undefined |
| Compatibility | 8 | 8 | — | — | — | — |
| **Non-functional total** | **78** | **70** | **3** | **0** | **2** | **3** |

Counts are indicative; the authoritative status is the per-requirement
annotation in §4 and §5.

**Re-derived at 0.89.0 (series `092`), one row and the total: Accessibility,
on `NFR-A11Y-001` moving from `Audited` (counted as `Divergent`) to
`Implemented`** (`KEY-001`/`KEY-004`; full account in this document's own
`§10.69` and `NFR-A11Y-001`'s own entry). **No entry is added or removed**, so
`spec_scan`'s population assertion stays at **184**. Re-summed from each
entry's own governing `*Status*` line rather than incremented by the delta,
per `DEC-028`'s standing instruction: the row is `12 | 10 | — | — | 1 | 1
(residual, unguarded)` — `NFR-A11Y-005` alone remains the Divergent one, its
own `Measured and repaired` unchanged by this unit. The non-functional
total re-sums across its nine rows to `70` Implemented, `3` Divergent — the
column sums being `8+9+10+2+9+4+9+11+8 = 70` Implemented and
`0+0+1+1+0+0+0+1+0 = 3` Divergent, the other seven rows' own cells
unchanged, re-read rather than assumed.

**Re-derived at 0.88.0 (series `091`), one row and the total: Issue
conversation, on `FR-COM-003`/`-004` being added** (`QST-005`, the
owner's 2026-12-30 acceptance of `RFC 050`). Both entries' own
governing `*Status*` line reads `Implemented` — `QST-002` through
`QST-004` shipped and are tested before this entry was ever
transcribed, so the row opens at `Implemented` rather than at
`Specified` and moving later, per `§0.6`'s own instruction. **Re-summed
from each entry's own governing `*Status*` line rather than incremented
by the delta**, per `DEC-028`'s standing instruction: the row is `4 | 4
| — | — | — | —`, and the functional total re-sums across its
seventeen rows to `99+4=103` Implemented, `103+1+1+1+0=106` in total —
the column sums being `6+6+4+7+10+5+4+5+8+8+9+4+8+3+5+7+4 = 103`
Implemented and `7+6+4+7+10+5+4+5+9+8+9+4+8+3+6+7+4 = 106` in total,
the other sixteen rows' own cells unchanged, re-read rather than
assumed — against `spec_scan`'s own population assertion, now **184**
(106 functional, 78 non-functional, non-functional row unchanged by
this addition).

**Re-derived at 0.84.0 (series `080`), one row and the total: Release, on
`NFR-REL-004` moving from `Partial` to `Implemented`** — the only status
change this release makes, and the only P0/P1 entry in the register that was
neither satisfied nor a deliberate deferral when it was scoped. **No entry is
added or removed**, so `spec_scan`'s population assertion stays at **182**.
Re-summed from each entry's own governing `*Status*` line rather than
incremented by the delta, per `DEC-028`'s standing instruction:
`NFR-REL-001/002/003/004/006/007/008/009/010/011/012` read `Implemented`
(**eleven**), `NFR-REL-013` alone reads `Partial` (**one**, the `rsync`
offsite line), and `NFR-REL-005` reads `Not defined` — `11 | 1 | — | — | 1
undefined`, total `13`. The non-functional total re-sums across its nine
rows to `69+3+0+2+4 = 78` — the column sums being
`8+9+9+2+9+4+9+11+8 = 69` Implemented and `8+9+12+5+9+4+10+13+8 = 78` in
total, against `spec_scan`'s own 182-entry population assertion. **What
moved it is `§9.4`, not this entry**: the section it cited as the live reason
it was `Partial` no longer carries a limit, both halves of the surviving one
having been measured false.

**Re-derived at 0.80.0 (series `081`), one row and the total: Security,
on `NFR-SEC-009` being added** (`RED-003`, the owner's 2026-12-13
acceptance of `RFC 037` on the document as proposed). Re-summed from
each entry's own governing `*Status*` line rather than incremented by
the delta, per `DEC-028`'s own standing instruction: all **nine**
`NFR-SEC` entries read `Implemented`, so the row is `9 | 9 | — | — | —
| —`, and the non-functional total re-sums across its nine rows to
`68+4+0+2+4 = 78` — the column sums being
`8+9+9+2+9+4+9+10+8 = 68` Implemented and
`8+9+12+5+9+4+10+13+8 = 78` in total, against `spec_scan`'s own
182-entry population assertion.

**Re-derived at 0.79.0 (series `079`), a new row and the total: Issue
conversation, on `FR-COM-001`/`-002` being added** (`COM-004`, the
owner's acceptance of `RFC 034`, 2026-12-10). **The first new area
segment this table has ever carried**, not merely a new entry in an
existing row — `FR_AREAS`/`AREA_NAMES` in `spec_scan.rs` both gained
`COM`, and the functional/non-functional split boundary that rule reads
(`AREA_NAMES[..17]`, not `[..16]`) moved for the first time since it
was written. Both entries' own governing `*Status*` line reads
`Implemented` — `COM-001` through `COM-003` shipped and are tested
before this entry was ever transcribed, so the row opens at
`Implemented` rather than at `Specified` and moving later, per `§0.6`'s
own instruction to write the status earned at the moment of writing.
The row is `2 | 2 | — | — | — | —`, and the functional total re-sums
across its seventeen rows to `99+2=101` Implemented, `101+1+1+1+0=104`
in total — the other sixteen rows' own cells unchanged, re-read rather
than assumed — against `spec_scan`'s own population assertion, now
**181** (104 functional, 77 non-functional, non-functional row
unchanged by this addition).

**Re-derived at 0.78.0 (series 076), one row and the total:
Release, on `NFR-REL-013` being added** (`BAK-002`, the owner's
2026-12-08 acceptance of `RFC 032`). Re-summed from each entry's own
**governing** `*Status*` line (`§0.6`'s "last line governs" rule —
`NFR-REL-010` carries two and its governing line reads `Implemented`,
not the `Divergent` its opening paragraph states) rather than
incremented by the delta, per `DEC-028`'s own standing instruction:
`NFR-REL-001/002/003/006/007/008/009/010/011/012` all read
`Implemented` (**ten**), `NFR-REL-004` and the new `NFR-REL-013` read
`Partial` (**two**), and `NFR-REL-005` reads `Not defined` (the row's
one `undefined` entry) — `10 | 2 | — | — | 1 undefined`, total
`13`. The non-functional total re-sums across its nine rows to
`67+4+0+2+4 = 77` — the column sums being
`8+9+9+2+8+4+9+10+8 = 67` Implemented and
`8+9+12+5+8+4+10+13+8 = 77` in total, against `spec_scan`'s own
179-entry population assertion.

**Re-derived at 0.78.0 (series 076), one row and the total:
Security, on `NFR-SEC-008` being added** (`BAK-001`, the owner's
2026-12-08 acceptance of `RFC 032`). Re-summed from each entry's own
`*Status*` line rather than incremented by the delta, per `DEC-028`'s
own standing instruction: all **eight** `NFR-SEC` entries read
`Implemented`, so the row is `8 | 8 | — | — | — | —`, and the
non-functional total re-sums across its nine rows to
`67+3+0+2+4 = 76` — the column sums being
`8+9+9+2+8+4+9+10+8 = 67` Implemented and
`8+9+12+5+8+4+10+12+8 = 76` in total, against `spec_scan`'s own
178-entry population assertion.

**Re-derived at 0.78.0 (series 076), one row and the total:
Concurrency, on `NFR-CONC-009` being added** (`ISO-003`, the owner's
2026-12-08 acceptance of `RFC 031`). Re-summed from each entry's own
`*Status*` line rather than incremented by the delta, per `DEC-028`'s
own standing instruction: all **nine** `NFR-CONC` entries read
`Implemented`, so the row is `9 | 9 | — | — | — | —`, and the
non-functional total re-sums across its nine rows to
`66+3+0+2+4 = 75` — the column sums being
`8+9+9+2+7+4+9+10+8 = 66` Implemented and
`8+9+12+5+7+4+10+12+8 = 75` in total, against `spec_scan`'s own
177-entry population assertion.

**Re-derived at 0.78.0 (series 076), one row and the total:
Concurrency, on `NFR-CONC-008` being added** (`ISO-001`, the owner's
2026-12-08 acceptance of `RFC 031`). Re-summed from each entry's own
`*Status*` line rather than incremented by the delta, per `DEC-028`'s
own standing instruction: all **eight** `NFR-CONC` entries read
`Implemented`, so the row is `8 | 8 | — | — | — | —`, and the
non-functional total re-sums across its nine rows to
`65+3+0+2+4 = 74` — the column sums being
`8+8+9+2+7+4+9+10+8 = 65` Implemented and
`8+8+12+5+7+4+10+12+8 = 74` in total, against `spec_scan`'s own
176-entry population assertion.

**Re-derived at 0.77.0, one row and the total: Compatibility, on
`NFR-CMP-008` being added** (`MDB-009`, the owner's decision at this
release's cut). Re-summed from each entry's own `*Status*` line rather
than incremented by the delta, per `DEC-028`'s own standing
instruction: all **eight** `NFR-CMP` entries read `Implemented`, so
the row is `8 | 8 | — | — | — | —`, and the non-functional total
re-sums across its nine rows to `64+3+0+2+4 = 73` — the column sums
being `8+7+9+2+7+4+9+10+8 = 64` Implemented and
`8+7+12+5+7+4+10+12+8 = 73` in total, against `spec_scan`'s own
175-entry population assertion, which went red on the addition first,
the same order `§10.36` has held every time this table has been
checked.

**Re-derived at 0.73.0, one row and the total: Release, on
`NFR-REL-012` being added** (the owner's acceptance of `RFC 026`,
2026-12-01). Re-summed from each entry's own **governing** `*Status*`
line rather than incremented by the delta, per `DEC-028`: the eleven
pre-existing `NFR-REL` entries read **nine** Implemented (`001`, `002`,
`003`, `006`, `009`, `010`, `011`, plus `007` and `008`, whose
*"Met at 0.43.0"* maps to that column by this document's own convention
since 0.43.0), **one** Partial (`004`) and **one** Not defined (`005`,
the cell's own *"1 undefined"*) — exactly what the row already stated,
so the only movement at acceptance was the new entry's own `Specified`,
making the row read `12 / 9 / 1 / 1 / — / 1 undefined`.

**Re-derived again at the 0.73.0 cut**, 2026-12-02, when `VER-001` moved
`NFR-REL-012` from `Specified` to `Implemented`. Re-derived rather than
decremented, per `DEC-028`: the twelve entries' governing `*Status*`
lines now read **ten** Implemented, **one** Partial (`004`) and **one**
Not defined (`005`), so the row reads
`12 / 10 / 1 / — / — / 1 undefined`, summing to 12. The non-functional
total's Implemented column becomes `8+7+9+2+7+4+9+10+7 = 63` and its
Specified column empties to `0`, so the total re-sums as
`63+3+0+2+4 = 72`, against `8+7+12+5+7+4+10+12+7 = 72` entries in all.
**Both re-derivations found no stale cell**, which is worth stating in a
document where two of their predecessors did — and the second one was
run because the first one existed, not because anything suggested a
problem.

**Re-derived a third time at the 0.74.0 cut**, 2026-12-03. **Nothing
moves**, and the reason is recorded so the absence of movement is not
read as a sweep that was skipped: `0.74.0`'s only register change is
`NFR-REL-012`'s **acceptance**, widened by `LOG-001`, and an acceptance
field is not a status token. The twelve Release entries' governing
`*Status*` lines still read **ten** Implemented, **one** Partial
(`004`) and **one** Not defined (`005`) — `12 / 10 / 1 / — / — / 1
undefined` — and the population is unchanged at **174** entries,
**102** functional and **72** non-functional, which `spec_scan`'s own
hard assertion also checks on every run. **The bound on this
re-derivation, stated because the sweep's value is in what it
measures**: the Release row's twelve tokens were read individually; the
other eight categories were not re-read entry by entry at this cut,
because no entry outside `REL` was edited and `spec_scan` asserts the
whole table against the real entries on every run — which is a weaker
check than reading them, and saying which one was used is the point.

**Re-derived at 0.59.0, one row and the total: Compatibility, on
`NFR-CMP-007` being added** (the owner's decision of 2026-10-31,
closing `NFR-CMP-003`'s own open question). Re-summed from each
entry's own `*Status*` line rather than incremented by the delta, per
`DEC-028`'s own standing instruction: all **seven** `NFR-CMP` entries
read `Implemented`, so the row is `7 | 7 | — | — | — | —`, and the
non-functional total re-sums across its nine rows to
`61+3+0+2+4 = 70` — the column sums being `8+7+8+2+7+4+9+9+7 = 61`
Implemented and `8+7+11+5+7+4+10+11+7 = 70` in total. The previous
re-derivation of this same row, at 0.56.0 below, found a stale cell
the table did not know it had; this one found none.

**Re-derived at 0.53.0, four times, same release: the Release and
Security rows and the non-functional total, from each entry's own
`*Status*` line, not hand-adjusted.** The candidate moved
`NFR-REL-011` (Partial → Implemented); round 2 moved `NFR-SEC-004`
(Divergent → Implemented, `§10.40` closed on the owner's fix and a
second, previously-unwalked confirmation run); `DEC-056` leg 3 moved
`NFR-REL-011` back (Implemented → Partial, `§10.44` found); `FIV-007`
moved it a third time (Partial → Implemented again, `§10.44` closed).
Each time the whole row and total were re-summed from source rather
than edited by the delta alone, per `DEC-028`'s own instruction not to
trust that a cell change can't hide a third, uncaught drift. They did
not: Release sums to its own total (`7+1+3=11`), Security to its own
(`7+0=7`), and the non-functional total to its own
(`54+5+0+2+8=69`).

**Re-derived again at 0.56.0, one row: Compatibility, triggered by
`CON-004`'s own `NFR-CMP-003` amendment.** The table read `6 | 5 | 1`
(five Implemented, one Partial); all six `NFR-CMP` entries' own
`*Status*` lines read **Implemented**, none Partial — a fourth stale
cell this table did not know it had, caught only because this round's
own edit happened to touch the same requirement. Corrected to `6 | 6 |
—`, and the non-functional total moved with it, re-summed from its own
eight other rows plus the corrected one, not patched by the delta
alone: `57+4+0+2+6=69`. **The other eight non-functional rows were not
re-derived this round** — the same bound the 0.43.0 sweep already
states above applies here too; they are left as they stood.

**Three rows of this table were stale at 0.43.0, and the table is why.**
Accessibility read 9 entries with **none** Implemented, when eleven exist and
eight are Met or Implemented — `NFR-A11Y-010` and `-011` were added and
`-002`, `-004` reached Met without the row being touched. Release read 7.
Privacy carried a `Partial` that `PRIV-003` closed. A hand-maintained count of
statuses is a second record of the same facts, and a second record drifts —
which is this document's own `REQ-003` problem reproduced in an appendix.
**What was re-derived, and what was not.** Six rows: Accessibility, Release,
Privacy and the non-functional total at 0.43.0, then **Direct manipulation
and the functional total at 0.44.0** — each counted from the `*Status*` line
of every entry in its area. Re-deriving the direct-manipulation row is what
found `FR-DM-003` and `FR-DM-004` still carrying *"Implemented for both
shipped surfaces"*, **two entries the 0.43.0 sweep looked at this very table
and missed**, which is the argument for pass 4 being a pass of its own rather
than a tidy-up after pass 1. The **other fifteen rows were not re-derived**
and may carry the same drift;
they are left as they stood rather than re-stated with more confidence than
they have earned. `Met` is counted as `Implemented`; `NFR-A11Y-001`
(*Audited*) and `-007` (verified by inspection pending `§10.15`) are the two
in Accessibility's last column, and `NFR-A11Y-009` is the Deferred one.
**Whether this table should be kept, derived from the entries by a scan, or
dropped is the owner's decision** — it is recorded as an open question in the
0.43.0 candidate rather than settled here.

**Re-derived at `SPEC-004` (0.57.0), nine rows: Sub-issues, Sprints,
Sprint planning, Health, Notifications, Calendar, Privacy,
Accessibility and Language — each counted from every one of its
entries' own *governing* status, the last `*Status*:` line in the
entry's own body (`SPEC-002`'s own decision, for entries amended in
place rather than re-stated).** Seven of the nine had never been
re-derived since this document existed; Privacy and Accessibility
were, at 0.43.0, and drifted afterward — `NFR-PRIV-005`/`-007`/`-008`
all closed to `Met`/`Implemented` since, and `NFR-A11Y-009`'s own
status read `Not implemented`, a text rule's Divergent, when this
same paragraph already named it the Deferred one; fixed in the entry
itself (`Deferred — Phase E.`) rather than in the rule. Both grand
totals re-summed from their sixteen and nine member rows respectively,
not adjusted by the deltas, per `DEC-028`'s own standing instruction:
functional `99 | 96 | 1 | 2 | 0 | 0`, non-functional `69 | 60 | 3 | 0 |
2 | 4`. `spec_scan`'s own rule (b) checks every cell above against the
168 entries directly from here on, which is what makes the next
answer to the question above cheap to act on, whichever way it goes.

**That question is answered for 0.57.0, and only for 0.57.0: *keep*.**
`ROADMAP.md`'s own 0.57.0 row authorises *"Appendix A's columns summed
from its own rows"*, which presupposes a table that exists and is
hand-written — generating it needs no such check, and dropping it
leaves nothing to sum. **Whether to drop this table or generate it
instead remains open for a later release**; a table a scan has just
verified true is cheaper to delete or replace than one nobody
trusted, so this round leaves that choice easier to make, not harder,
for whoever makes it.

**`FR-DM` at 0.26.0 needs its row read carefully.** Five Implemented and two
Partial does **not** mean five of seven behaviours work everywhere. It means
each of those requirements is satisfied **on the two surfaces that ship**:
the kanban board, and status change from the issue list and issue detail.
`FR-DM-001`'s five surfaces are two shipped and three unwritten; `FR-DM-002`
is in force and unmet the moment a fourth surface adds a pointer affordance
before its keyboard path.

*The paragraph above describes 0.26.0 and is kept as written, because it is
labelled as a reading of that release's row.* **It is no longer the current
state**, and saying so here is cheaper than rewriting a dated note into
something undated. As of 0.43.0: `FR-DM-001` is **four** surfaces, not five,
and all four ship (amended 0.38.0, D-5 retired). The warning it gives has
since come true twice over — the third and fourth surfaces shipped at 0.35.0
and 0.36.0, and `FR-DM-002`'s keyboard parity and `FR-DM-006`'s undo window
are established for neither. Both statuses were corrected to `Partial` at
0.43.0; see those entries.

Reading `FR-DM`'s status as global is not a hypothetical misreading — it is
the specific one recorded at 0.19.1, where `Deferred` on a shipped surface
let `FR-DM-002` be violated for four releases without anyone checking.

## Appendix B — Traceability to source documents

| Source | Contributes |
|---|---|
| `KICK` | `FR-AUTH-*`, `FR-PROJ-*`, `FR-ISS-001..003`, `FR-COM-*` (`§3.3`, optional), `NFR-SEC-*`, `NFR-CMP-*`, `NFR-MNT-*`, `NFR-REL-*` |
| `BRIEF` | `FR-HLT-*`, `FR-PER-*`, §1.6 principles, `NFR-PRIV` intent, §6.2 event capture |
| `SPEC` | `FR-NAV-*`, `FR-SUB-*`, `FR-NTF-*`, `FR-CAL-*`, `FR-DM-*`, `NFR-PRIV-*`, `NFR-CONC-*`, `NFR-A11Y-*`, `NFR-LANG-*`, §8 |
| `GUI` | §7 interface requirements, form and naming contracts, `NFR-LANG-002` |
| `V3` | Phase structure, implemented-state annotations |
| `DIGEST` | Decision records, `FR-SUB-007`, open questions |

## Appendix C — Requirements change history

| Version | Change |
|---|---|
| V1 (`KICK`) | MVP scope: authentication, projects, issues, minimal UI |
| V2.0 (`SPEC`) | Five-entry navigation, sub-issue hierarchy, calendar, sprint planning, direct manipulation, ABDD as acceptance criteria |
| V2.1 (`SPEC`, `BRIEF`) | API-level authorisation invariants, optimistic locking, computation/presentation separation, sub-issue completion suggestion as future work |
| V3 (`V3`) | Reconciliation with implemented state through 0.19.0 |
| 0.19.1 baseline | Consolidation into English normative requirements; identifiers assigned; §10 compliance gaps recorded |
| 0.20.0 | Compliance pass. Nine recorded statuses corrected — five of them P0 or P1 requirements annotated as satisfied while the code did the opposite. `NFR-PRIV-002` scoped (`DEC-019`); `NFR-CMP-001` extended with the toolchain/MSRV distinction (`DEC-044`/`DEC-045`); `NFR-LANG-005` rescheduled to 0.21.0 (`DEC-022`). §10 gains a state table and six new entries, five of which close in this release. Test inventory 65 → 82 active, 0 disabled. `RSK-001` closed |
| 0.89.0 | **The P0 nobody has pressed Tab on.** One leg, `RFC 051` with `RFC 052` superseding its `D5`, series `092`, four units in three rounds (`KEY-001`–`KEY-004`). **No requirement is new, none is removed, and the population stays at 184.** `NFR-A11Y-001` moves `Audited (QA-011, post-0.27.0)` → **`Implemented`** — the first time anything exercised it with a keyboard — its prior status line marked superseded in place per `§0.6`. Appendix A's *Accessibility* row **9 → 10** implemented and **2 → 1** divergent, the non-functional totals **69 → 70** and **4 → 3**, re-summed from each entry's own governing `*Status*` line per `DEC-028`. The entry's *four flows* was **`NFR-A11Y-006`'s count, borrowed since `QA-011`**; the real number is **three**, and the six other occurrences across both specifications were triaged individually and are correct as written. **`§10.69` is new**: a rendered contrast gate has existed since `0.70.0` and could not reach a button, because `el.focus()` does not set `:focus-visible` and its four form-control selectors never named one — measured at both ends, `:focus-visible` matching **82/82** under a real `Tab` and **0/82** under the old method. The repair is one stylesheet rule over the eight filled `.btn` variants, **`1.81:1` → `7.42:1`**, with only `btn-primary` measured and the comment saying so. |
| 0.88.0 | **A question that is still open.** One leg, `RFC 050`, series `091`, seven units in three rounds (`QST-001`–`QST-006`, `APX-001`). **`§4.17` gains two entries**: `FR-COM-003` (a comment may carry a question state) and `FR-COM-004` (closing a question is explicit, and names how), both `Implemented` — `QST-002` through `QST-004` shipped and are tested before either was transcribed. `FR-COM-003`'s own text records that the number was reserved, not assigned, at 0.79.0: a different, withdrawn requirement held it there and no identifier was ever spent on it. **`§11` is amended**: *kinds* narrows to *kinds other than `question`* — `question` now has the closing condition that made it pass `RFC 034 §2.4`'s own test, and every other kind stays deferred, untouched, alongside mentions, threading, digests, inbound e-mail and search coverage. **Appendix A**: *Issue conversation* `2 → 4`, functional total re-sums `104 → 106`, population `182 → 184` — re-summed from each entry's own governing status, not incremented. `spec_scan`'s population test is renamed with the count, the same rule every prior addition followed. **`§10.1`'s `DEC-030` sentence is corrected**: it read *"the five-indicator set… a sixth indicator"*, both wrong — the paragraph above it already named six implemented indicators and the code (`ALL_INDICATORS`) has exactly those six, so `Dependency tightness` is the **seventh**, not the sixth. **Not a record that was true when written**: the sentence was drafted 2026-10-13, three weeks after this section's own six-indicator prose, and five months after the sixth indicator (`WipCompliance`) entered the code. Found by `QST-004`, which needed `FR-HLT-001`'s real indicator set for its own proof and measured it rather than trusting this sentence; `DEC-030`'s decision — ship without `Dependency tightness` — is unchanged, only its arithmetic was wrong, and `FR-HLT-001` itself is untouched, correct as written. **`§10.1` was in no unit until this one**: the series README records the addition in writing, since a criterion that quietly acquires a new subject stops describing what the unit must do. **This row and `external-design.md`'s own `0.88.0` row land together**, the behaviour `APX-001`'s rule (`RFC 029 §7`) exists to require |
| 0.87.0 | **The other direction.** One leg, `RFC 049`, series `090` — **eleven units in three rounds**. **No requirement is new, none is removed, none changes status, and Appendix A's population guard stays at 182**, confirmed by `spec_scan`'s own 182-entry test passing in CI run `52628223325`; this document showed an **empty diff** between the `0.86.0` tag and that release's own *Covers release* field. The release corrected **45 statements across `docs/`** that were false about the product, the binary unchanged — the fourth consecutive release with nothing user-visible. **What it changed about this document is its weight, not its text**: `docs_scan` gains rules 11 and 12, which run tree to document and catch what the first ten cannot see, and rules 10 and 11 read this register's `Implemented` statuses to decide which backends a page must name — `NFR-CMP-003` **by id**, its entry never having taken the shape the others did. A status word drifting here now silently changes what a documentation gate enforces, so `§10.42`'s relic (nothing reads this document for its own consistency) has a consequence it did not have when it closed. **This row was added 2026-12-30, after the cut, and is the defect it records.** `0.87.0` amended the *Covers release* field and not this table, breaking that field's own stated invariant — *“that is Appendix C's job, and every release named in it has its own row there”*. **`RFC 029` `§3.2` declined exactly the check that would have caught it**, on a measurement taken across `0.71.0`–`0.75.0` and generalised to *“not once … in 69 releases”*: **`0.30.0` and `0.31.0` have no row either** — each is mentioned only inside other releases' rows — so the harm had already occurred twice before that RFC was written, and a third time here. Found while scoping `0.88.0`, and written rather than quietly filled in |
| 0.86.0 | **The pin comes off.** One leg, `RFC 048`, series `089`, **six units**, two of which deliberately never landed — `SED-001`'s step 2 cancelled on its own measurement and `ISO-001` branch-only by design. **No requirement is new, removed, or changed in status, and Appendix A's population guard stays at 182.** One entry corrected: `NFR-REL-004`'s gate evidence said a contributor running `cargo test` without `--test-threads=1` does not reproduce the gate, which **inverted** when `PIN-002` removed that flag from all 47 CI command lines and both in `CONTRIBUTING.md`; corrected by a dated appended note, not rewritten. `RFC 045` is **Superseded by `RFC 048`**, `RFC 046` was **withdrawn at its own philosophy check**, and `RFC 047` remains **proposed and undecided**. |
| 0.85.0 | **A convention nobody reads.** One leg, `RFC 044`, series `088`, two units. **No requirement is new, removed, or changed in status, and the population guard stays at 182** — the release adds two checks and deletes one claim, and a sweep of this document for `SUR-001`, `IDX-001`, `RFC 044` and `release-surfaces` returns nothing. Recorded because the register's evidence rests on release conventions that had drifted: seven Release titles departed from the owner's decision of 2026-10-10 and **four tags carry no link to the notes at all**, which cannot be repaired because a tag message cannot be edited. |
| 0.84.0 | **What the pin is buying.** One leg, `RFC 036`, series `080` **reopened** — the two units the owner deferred out of `0.80.0` rather than cancelled, `FIX-004` round 3 and `PIN-001`, **both accepted first round**; the series closes with five units, four of them accepted at first review. **No requirement is new or removed — population stays 182 — and exactly one changes status**: `NFR-REL-004` `Partial` → `Implemented`, the only P0/P1 entry here that was neither satisfied nor a deliberate deferral. **What moved it is `§9.4`, whose surviving limit was false in both halves.** Its mechanism — *"a shared SQLite file"* in `peisear-notify` — was replaced by a per-test `TempDir` at `QA-001` on **2026-08-12**, four months before the `0.78.0` sweep re-read the sentence and carried it; measured here at 30 unpinned runs of both binaries, 0 failures. Its trap — *"anyone running `cargo test` naively"* — names a command `.github/CONTRIBUTING.md` forbids **in bold** (`DEC-007`, 31,799 MiB peak against 19,550), and that documented block **carries the pin** on the same 38 targets CI pins, compared by script, with the same 6 unpinned lib runs. **That sweep was the architect's**: it corrected the first limit by measuring and carried the second by reading, which is why the correction names which half it checked. **`PIN-001` then measured what the pin buys** — 39 targets × 20 unpinned runs, **780 runs, 0 failures, 0 pool-acquire timeouts** — and found it load-bearing on **2 of 45 lines**, not for concurrency but because `dialect::postgres_tests` and `dialect::mariadb_tests` take `DATABASE_URL` straight from the environment instead of `CON-003`'s per-test database and collide on hand-written primary keys; a fixture's gap, now its own *Unscheduled work* row. The other 43 cost **1.9×–12.2×** (median ≈4.4×) and buy nothing a 20-run sample can see. **`FIX-004` round 3 replaced two per-test warm-ups with one registered `Dispatch`** and deleted the `tracing-core` dev-dependency with them — 410 unpinned runs, 0 failures. **The release removes a false basis instead of building a reader for it** (`RFC 041`'s rule, applied to a requirement), and **does not touch the pin**: that is a later release's question under its own RFC |
| 0.83.0 | **The contract the product states.** One leg, `RFC 043`, series `087`, **two units, two accepted first round**. **No requirement is new, none changes status, and none is amended** — population stays **182**. **That is the finding, not an omission**: neither statement this release repaired was ever specified here. The CLI's refusal printed *"peisear accepts --version/-V and --help/-h"* — a complete enumeration — while anything not beginning with `-` was **accepted, discarded and never mentioned**, so `peisear /etc/peisear.toml` started a server that read none of it. `RFC 026 §4.2` had settled that behaviour deliberately, so **the sentence was the defect**, and the unit also made the ignored argument **reported** rather than fixing only the half that was easy to prove. `.github/SECURITY.md`'s supported-versions table said `0.2.x` against a published `0.82.x` and contradicted its own prose two lines above; it is **deleted, not corrected**, because the prose is the rule. **`HELP_TEXT` was read and left alone because it was already true** — which is why the population is three statements with two wrong. **And the scope this release was supposed to be was struck in full.** The owner authorized three units on 2026-12-21 and asked that each be verified against his philosophy; **all three fell to one question — what bounds the row count each number was measured at — and two of the architect's own pagination candidates fell with them** (`RFC 043 §3`). `RFC 042`'s appendix now carries the bound beside each number |
| 0.82.0 | **The list that outgrows its page.** One leg, `RFC 042`, series `086`, **five units, five accepted first round**. **No requirement is new and none changes status**; Appendix A unchanged; population stays **182**. **`FR-SCH-001` carried no `*Acceptance*` field at all** before this release — the entry for the product's search, `P1` and `Implemented` since it shipped, cited nothing. It now cites three tests and carries the amendment the work earned: **a full results screen is one a reader can page to the end of.** The defect it records sat between two correct-looking pieces of code, each with a doc comment explaining itself, neither aware of the other: storage clamped every caller's limit to `MAX_LIMIT = 200` silently, and the handler asked for `page × 50 + 1` rows precisely so one sentinel row could answer *is there more*. **At page 4 the clamp ate the sentinel**, and a searcher who only clicked *Next* was told 200 results were all there were. **Found by a measurement unit that was forbidden to change code**, at 10,050 seeded matches, and confirmed by arithmetic at source before anything was written. **`FR-SUB-007` gains `viewer_assigning_a_sprint_to_a_sub_issue_is_forbidden_not_validation` and a clarification**: *rejected* does not mean *rejected for this reason*. A read-only member was told to *"change the parent's sprint"* — advice for something they also may not do — because the handler tested the resource before it tested the actor. **The entry's own text was never wrong.** **Thirteen list-rendering routes were measured and twelve are unchanged**: eleven grow in bytes with no cap — a project page at **14.2 MB** and a settings page at **21 MB**, both at 10,000 rows — and one grows only in time, its bytes flat within 30 across a hundredfold increase while its wall clock grows fiftyfold. **`RFC 042 §7` forbade acting on them in this leg**, and the numbers are the owner's to schedule against. **The appendix carrying them was added to that RFC at this cut**, because the measurement this release is named for had been accepted into a private review package and published nowhere. **The architect's own answers were reversed five times before this RFC was published**, all five by the verification the owner ordered, and `§3` records them rather than the conclusions |
| 0.81.0 | **A claim nobody reads.** One leg, `RFC 041`, series `085`, four units (`CLM-001`–`CLM-004`). **No requirement is new and none changes status**; Appendix A unchanged; population stays **182**. **The `Amended` header field and its chain are removed** rather than given a reader — nothing in `crates/` read it, it had gone stale twice (six releases to `0.49.0`, one release into `0.80.0`'s cut), and these rows already carry the same claim with more detail and are written reliably because writing them is part of the cut. **Appendix C's `(this baseline)` marker is removed** on the same rule: `Covers release` carries that claim and `spec_scan` rule 4 reads it. **And this table is newest-first again.** `0.79.0`'s and `0.80.0`'s rows had been inserted **below** the newest row instead of above it — the same missed step, at the same cut, that froze both of the above. **The second `0.78.0` row is removed here, and its premise was false**: it read *"Added at `0.79.0`'s cut, because `0.78.0` did not add it"*, and the `0.78.0` tag contains that release's own row. What happened is that whoever wrote the note looked for a plain `0.78.0` row, saw only one carrying `(this baseline)`, and concluded it was missing — **so a row recording an omission that never happened was itself created by the marker this release removes.** Its facts (four new requirements, Appendix A's non-functional total `73 → 77`) are carried by the row above it. **Body text: `§6.5`'s `35`-target conformance suite reads `38`**, re-counted with the mechanism CI itself uses; **the `0.75.0` row keeps `35`**, which was exactly right when written — measured, that tag holds 35 integration-test files — and gains a tense marker instead. **Nothing in this release was found by a check.** Each instance was found by someone reading a document, and two of them after the architect's own criterion 5 and 8 walk at `0.80.0`'s cut had missed them |
| 0.80.0 | **A secret that cannot be printed, and a notification that no longer waits on the mail.** Five legs — `080` (`FIX-001`–`FIX-004`), `081` (`RED-001`–`RED-004`), `082` (`STO-001`–`STO-003`), `083` (`ROW-001`), `084` (`TLS-001`); `RFC 036`–`RFC 040`. **One requirement is new**: `NFR-SEC-009`, `Implemented` on six named tests and a standing scan — and **the scan is what found the fifth credential-carrying type**, which the architect's own enumeration had missed. **Appendix A**: Security `8 → 9`, non-functional total `77 → 78`, re-summed from each entry's governing status and re-derived at this cut; population `181 → 182`. **`NFR-REL-004` stays `Partial`** with its reason restated, because `PIN-001` — the unit that would have measured the pin — is **deferred out of this release**, as is `FIX-004` round 3. **Two defects here were found by measurement that contradicted a reading of the code**: a notification that never completed at all against a mail host which accepts a connection and goes quiet (nothing in the path had any timeout), and a rustls panic that fires on **both** TLS modes rather than only one. **No requirement changed status other than the new one. No migration.** |
| 0.79.0 | **The conversation, and the permission that should have been there to govern it.** Two series — `078`'s two units (`PERM-001`, `PERM-002`) and `079`'s six (`FEAT-001`, `COM-001`–`COM-004`, `GATE-001`); `RFC 034`, `RFC 035`. **`§4.17` is new** — the first functional area this document has gained since its baseline — carrying `FR-COM-001` and `FR-COM-002`, both `Implemented`, and recording that `FR-COM-003`'s identifier stays unspent because it was withdrawn before acceptance. **`FR-TEAM-002` moves `Implemented` → `Met since 0.79.0`** and **`§10.68` opens and closes**: role was enforced nowhere on the issue write paths, found while writing `RFC 034`'s own delegation rule, measured by probe before it was reported. **Five amendments** (`§6.2` twice, `§6.4`, `§11`, the structural rows). **Appendix A** gains an *Issue conversation* row and the functional total re-sums `102 → 104`. **`§10.25`'s row is corrected**: two present-tense claims inside a row closed at `0.33.0`, both of which had moved, and one of which was cited as current authority before being checked |
| 0.78.0 | **Contention, answered once instead of three ways.** Two series — `076`, **six units** (`ISO-001`–`ISO-003`, `BAK-001`–`BAK-003`) and `077`, **one** (`API-001`); `RFC 031`, `RFC 032`, `RFC 033`. **Four requirements are new**: `NFR-CONC-008` (one stated isolation level, `READ COMMITTED`, set explicitly on both backends that have one — MariaDB's own default plus `innodb_snapshot_isolation` had been letting a real collision raise a raw `1020`), `NFR-CONC-009` (contention answers `503` with `Retry-After` on all three backends instead of an opaque `500`; `SQLITE_BUSY` had been mapped nowhere at all), `NFR-SEC-008` (no credential in `argv` in any documented procedure — confirmed by `strace -e trace=execve` against a real server, for two `DATABASE_URL` shapes, not inferred from the script) and `NFR-REL-013` (**`Partial`** — every documented backup procedure proved, with the one `rsync` line it does not cover named in its own status rather than claimed closed). **`API-001` deletes a public function and adds no requirement**, by decision: `RFC 033` `§3` records that the property is about shape of use, not text a rule can read. Appendix A: Concurrency `7 → 9`, Security `7 → 8`, Release `12 → 13`, non-functional total `73 → 77` — re-summed from each entry's governing status by the units, then **re-derived independently at this cut**, which reproduced the table cell for cell at a population of 179. **This release's own `DEC-028` sweep found seven things and so `§10.34` does not close**, and four of them were nobody's unit: `§9.4`'s first verification limit, false for fifty-eight releases while a **P1** rested on it; `NFR-REL-004`'s status, re-read and carried on one limit instead of two; `NFR-MNT-004`'s figures, five releases stale with the proportion its `P3` was argued from reversed `12.1% → 13.9%`, measured against the `0.73.0` tree with the same instrument to prove the delta was the tree and not the count; and **three amendments owed to `external-design.md`**, which this release had not touched at all — the exact shape `§10.36` instance 7 records. **No migration. No screen, route, template, asset or copy on a screen changed** — measured, which is why the documentation screenshots were not regenerated |
| 0.77.0 | **A backend an operator cannot find is not a backend.** Series `075`, **ten units** (`SUP-006`, `MDB-002`–`MDB-010`); `RFC 030`, `RFC 028` `§7`, `RFC 021` `§3`. **`NFR-CMP-008` is new** — persistent state on the MariaDB backend, on the trigger `NFR-CMP-004` set for itself and `MDB-002` fired, in the sibling-entry shape `NFR-CMP-007` established for PostgreSQL. `NFR-CMP-004`'s `§6.5` note amended. **`NFR-REL-011` carries a dated note and does not move**: this release documented a fifth install path and for eight commits nothing walked it, which `DEC-028` pass 2 found and `MDB-010` closed before the cut — nothing in that entry's text was wrong, its subject had changed. Appendix A: Compatibility `7 → 8`, non-functional total `72 → 73`, both re-summed from the entries' own governing status rather than incremented. **Eleven pre-existing production defects fixed**, every one shipped at `0.75.0` and invisible until `RFC 030` made CI derive the test population instead of reading a hand-written list. |
| 0.76.0 | **Only a check keeps a document honest.** Series `074`'s four units; `RFC 029`. **No requirement is new and none changes status**; Appendix A is unchanged. What is amended is `§10.34`'s closure note, which had gone stale **at this release's own hand** — `spec_scan` read as four rules with 39 tests where the runner now counts **five** and **51**. The *Covers release* field above gains its **first machine reader** (`spec_scan` rule 4, equality with the workspace version), after drifting two releases at `0.73.0`–`0.74.0` for want of one. `RFC 029` `§3.2` **declines** an Appendix C row check for this table, measured to have caught nothing in 69 releases. |
| 0.75.0 | **A third database, and the truth about the second.** Series `073`, **four units** (`DOC-008`, `SUP-005`, `DIA-005`, `MDB-001`), governed by `RFC 028` — the **fifth** consecutive series to meet entry criterion 1. **No requirement is new and none changes status.** The register change is `NFR-CMP-004`'s, **re-derived rather than carried**: its status read `(0001–0023)` and described two backends' sequences, and both halves went stale at `0.71.0` when `0024_session_generation.sql` landed — **four releases and four cuts** before this one re-measured. `§6.5`'s *“Current counts: 22 … 23”* drifted in the same release for the same reason; both now read from `ls` on 2026-12-04: **23 / 24 / 24** across `migrations/`, `migrations-postgres/`, `migrations-mariadb/`, SQLite's set skipping `0023` because the `rowid` surrogate is a backend-only migration on the two engines that lack an implicit one. **MariaDB is implemented and is not a supported configuration**, by `RFC 021`'s own four conditions — CI exercises it on `peisear-storage --lib`, not the 35-target population PostgreSQL **had at that release**, and `RFC 028` `§6` excludes the artefact, tag and getting-started path the other three conditions need; `§6.5` records the trigger that would open its own `Persistent state` entry, unfired. Of the release's other three units, `DOC-008` repaired `README.md`'s denial that PostgreSQL is supported — **false for 15 minor versions** while `NFR-CMP-007` read `Implemented` — and `SUP-005` made that class mechanical: no in-scope document may deny a backend's support while the register says `Implemented`, the rule reading the register's own governing word rather than a frozen answer. `DIA-005` renumbered **26 call sites in 9 files** so every production query's placeholders read strictly left to right, after `MDB-001`'s own probing found that MariaDB has no placeholder numbering at all and the obvious port would have bound the wrong value to the wrong column at 16 of them **without erroring** — a hazard that was never live, since both shipped backends address by number. |
| 0.74.0 | **The upgrade an operator can actually follow.** Series `072`, **two independent units** (`LOG-001`, `OPS-001`), governed by `RFC 027` — the **fourth** consecutive series to meet entry criterion 1. **No requirement is new and none changes status**: `NFR-REL-012`'s **acceptance** widens, which is this release's whole register change and is why no number is spent and no `§10.x` entry opens. `0.73.0` gave an instance the ability to say which release it is; `upgrade-runbook.md` then gives an operator two instructions and **both failed**. **The first, measured on the released `0.73.0` binary with stdout redirected**: `5` lines carried `ESC` bytes and `grep -c 'version=0.73.0'` returned **0**, because the subscriber coloured its output whether or not anything was watching and `version` and `=` were each wrapped in escapes — the field was written and the documented string was never contiguous. `with_ansi(std::io::stdout().is_terminal())` closes it, and **the evidence is that Case 6's ANSI-stripping `sed` is deleted**: a guard that had to erase the product's output before reading it now reads it raw. **The second**: the runbook's *Per-version notes* section stated that it was for migrations warranting an operator's attention, stated that it was **empty**, held **four** entries, and labelled the newest *"(this release)"* — about `0.10.1`, **64** minor versions on. Retired rather than reworded, because the runbook already gave the same instruction **twice** elsewhere and the CHANGELOG's per-release section is machine-enforced by `changelog_scan` rule 6 while that section was enforced by nothing. **Two measurements of this architect's were wrong and were withdrawn in the round that found them**: the audit behind the retirement first said **5** of 23 migrations postdate `0.10.1`, then **16**, and both are withdrawn — one commit (`e59f796`) adds five migrations across seven releases, so `git describe --contains` cannot attribute them, and the retired section's own note places `0008` before the boundary; **at least 11 and at most 15** is the defensible bound, and the decision never rested on the aggregate but on `0018` and on `0.38.0`'s own 94-line section, both verified by the dev team. **And what no check covers is stated rather than discovered**: the colour-when-a-terminal-is-attached branch was measured at review under a real pty and is guarded by nothing, the asymmetry being that colour-always fails Case 6 while plain-always costs only a convenience. |
| 0.73.0 | **The instance that cannot say what it is.** Series `071`, **two independent units** (`VER-001`, `DOC-001`), governed by `RFC 026` — the **third** consecutive series to meet entry criterion 1. **`NFR-REL-012` is new and `Implemented`, and `§10.67` opens and closes.** An installed peisear could not tell anyone which release it was, while this project's own `upgrade-runbook.md` instructs the operator that *"CHANGELOG entries for each version you skip should be read"* — against forward-only migrations and a rollback that loses writes. **Measured on a real binary 2026-11-30**: `--version`, `--help`, `-V` and `-h` each **bound a port and served** — exit 124 under a 6-second timeout in all four cases, still serving — printing nothing and never warning that the argument was ignored; **0** argument-parsing sites and **0** uses of `CARGO_PKG_VERSION` across the workspace; the version surviving only in the archive filename, discarded at `tar xzf`. **The remedy is ordered on the harm rather than on convention**: the startup log line **first**, because the runbook needs the version of the instance that is *running* and a flag reports one somebody still has and remembered to ask; the two flags second; and an unrecognised leading-`-` argument **refused by name**, because the defect was never only that `--version` printed nothing — it was that a mistyped argument **looked like success**. The decision lives in `cli_action`, a pure function in the facade crate (`NFR-MNT-001`), with `main` as the shell that performs it, ahead of the env filter so `--version` cannot fail for a reason unrelated to what it was asked. **No new dependency**: two flags did not earn `clap`, and `RFC 026` `§4.2` says why. **`§4.4` resolved the row's one open question inside the document rather than handing it up** — `--help` names `configuration.md` and does not restate its variables, on `RFC 019`'s stated-once rule. **`RFC 026` `§6` also decided what does not ship**: no PostgreSQL container tag, no second archive set, no runtime backend selection. The architect had **recommended** the tag and **withdrew it** on the owner's instruction to verify it against the philosophy — chiefly because `NFR-REL-011` would make a published image a **fifth** documented install path, owing a PostgreSQL service and a second complete walk forever, and because it helps the wrong user: `scaling.md` frames the subject as *moving from* SQLite, so the realistic PostgreSQL operator already has data and there is no converter. **In its place, one sentence** in `install.md` saying that the Option A, B or C choice commits that installation's data to SQLite. **`DOC-001` is the rest of the owner's question** — are the guides for new users and installation kind and easy enough? **They mostly are**, and `RFC 026` `§2` records what is good so this release is not read as a verdict on them. Five measured repairs: `first-run.md` loses an opening and a `## Launch` section addressed to an audience nothing routes there, with its build-time sentence **moved** to `build-from-source.md` rather than deleted; `install.md`'s Option A gains the two first-run questions **with the qualification that makes them true** (never in Option B's container, whose stdin is not a terminal and whose image sets `BIND_ADDR`); four bare internal references become prose or links; and the PostgreSQL section moves below *What you'll see*. **`DEC-007`: 709 → 717.** **This release's honest part is its own evidence, three times over.** The first guard written for `NFR-REL-012`'s *without binding a port* clause **could not fail**: a foreground `out=$(timeout 6 peisear --version)` returns only once the process has exited, so the `curl` that followed found the port free **even against the binary that bound it for its whole run** — measured at review against that binary, and corrected to a backgrounded process polled while alive. Asking *what guards each clause* rather than trusting the job's name then found that the **first** clause, the log line, was asserted **nowhere**: grepping the tree for the message `starting peisear` returned one hit, `main.rs` itself. `test-cli-flags` Case 6 is that clause's first guard, planted against the pre-`VER-001` binary before being trusted. And a non-Unicode argument **panicked** at exit 101, because `std::env::args()` unwraps, contradicting `cli_action`'s own documented claim that a positional argument serves unchanged; `args_os()` read lossily fixes it, and Case 7 passes a literal non-UTF-8 byte so reverting that one line is no longer invisible. **`NFR-MNT-004`'s figures are re-derived here after 26 releases** — **132** `src` files, **16** over 500 effective lines, **18** more over 300, largest **2,258** — and the entry **stays P3 on the ratio rather than on the raw counts**: the share over 300 moved **25.6% to 25.8%** while the tree grew by 53%, so the absolute rise that `ROADMAP.md` had described as deterioration was the numerator without the denominator. **What it does not fix.** The startup log field this release makes load-bearing is **not greppable** as `version=<v>`, because the subscriber emits ANSI escapes even when stdout is not a terminal — a human reading the line is fine, exact matching is not, and the one-line remedy is a presentation decision recorded as the owner's. `upgrade-runbook.md`'s *Per-version notes* still ends at `0.10.1` and calls it *"this release"*, 62 minor versions stale, directly below the two sentences `VER-001` added. There is still no converter and no `peisear migrate`, named in `RFC 026` `§7` and deliberately not proposed. And the version is still absent from the authenticated interface, which `§7` names as a separate proposal owing i18n and `external-design.md` work. |
| 0.72.0 | **The password a user can change.** Series `070`, **two rounds** (`PWD-001`, `PWD-002`), governed by `RFC 025` — the **second** consecutive series to meet entry criterion 1, after six that did not. **`FR-AUTH-006` (password change) is new and `Implemented`; `FR-AUTH-007` (password reset) is new and `Deferred`** with three measured prerequisites — SMTP is optional in this product, nothing here rate-limits anything (0 hits for `rate_limit`/`RateLimit`/`governor` across every crate's `src`), and a correctly-hidden reset affordance leaves a locked-out user on a mail-less instance needing an operator action that does not exist. **A reset that silently cannot deliver is worse than no reset**, which is why the half that ships is the half a signed-in user can complete. Appendix A's Authentication row moves 5 → 7 entries and the functional total 100 → 102. **The normative rule was amended before acceptance and the amendment is the whole design**: `RFC 025` first required *every* session to end including the acting one, dropping the user at `/login` for doing the right thing, which inverts its own step 2 — an attacker with a stolen cookie cannot supply the current password, so the acting session is the one that must survive. **`PWD-002` is this release's honest part.** The re-issued session's generation was computed from the row read *before* the write, and between that read and the write sit two Argon2 operations — **measured 16.6 ms** (verify 8.3 + hash 8.3, release build, warm, five iterations) — so a concurrent `logout` landing in the window left the response's own cookie one generation behind the row and signed the acting session out on its next request, contradicting this entry's own second `MUST`. **The cause was the architect's handoff**, whose step 5 told the implementer to take the generation from *"the value you just wrote"* when the statement produced no such value. Closed by `RETURNING session_generation`, walked on the linked SQLite before being handed over (committed `9` where the stale arithmetic says `8`), with `users` carrying **0** of the schema's **11** triggers so `issues.rs`'s own `RETURNING` rejection does not transfer. **Two test names were found claiming more than the product can exhibit**: `jwt::issue` stamps `iat` in whole seconds, so two logins for one account inside one second produce a byte-identical token — measured twice on release binaries. One was renamed here; the second, in `SES-001`, is recorded as unscheduled because no register entry cites it. **`§10.36` gains instances 14 and 15**, both this document's own: its acceptance field, and a cell of `§10.36` itself that had been rendering **torn** in the published book because an unescaped `\|` inside a code span ends a GFM table cell — `mdbook build` printed that warning and exited `0` through three releases, and three round reports, two of them this architect's own candidates, called it cosmetic without rendering the page. Escaped here; the warning is gone | 
| 0.71.0 | **The session that cannot be ended.** Series `069`, **one round** (`SES-001`), governed by `RFC 024` — **the first series in seven to meet the release cycle's entry criterion 1**, and the first since the owner ruled that an RFC is required and a register entry may not govern a series. **`FR-AUTH-003` is P0, read `Implemented`, and was not**: `logout` removed the client's own cookie and touched no storage, so a replayed credential kept working on every route, `/api/*` included, for the rest of `SESSION_TTL_SECS` — **seven days**, with nothing the user or the operator could do to shorten it. Measured against `cfa45d9`, the `0.70.0` release commit: register → `303` with a session cookie, `GET /projects` **200**, `POST /logout` → `303` clearing the cookie, then the **same token replayed** → `/projects` **200**, `/today` **200**, `/api/search` **200**. **Its own acceptance test is why five releases of sweeps never saw it**: `logout_clears_session_and_redirects` drove a cookie-jar client, logged out, then asked for `/projects` **with no cookie** — it verified that the client forgot the credential, never that the credential stopped working. **`§10.36` instance 10**, and that register's first with a real security exposure behind it. **Fixed with a session generation, not a clock.** One integer column on `users` (`0024_session_generation.sql`, `INTEGER` on SQLite and **`BIGINT`** on PostgreSQL), advanced by `logout`, stamped into the token at issue, and checked in **exactly one place** — `verified_requester_id`, the choke point all five extractors already funnel through, with the read memoised in `parts.extensions` so no route pays for it twice. **The mechanism was reversed by the RFC's own review, and the withdrawn one is recorded rather than deleted** (`RFC 024` §4.4): a stored instant compared against the token's own whole-second `iat` was recommended first — by the architect — and withdrawn on the owner's philosophy review once `0021_updated_at_millisecond_precision.sql`'s own header proved it reproduces the identical sub-second window that migration had already been paid to close for `updated_at`. **No `0.70.0` credential is refused by the upgrade**, by construction and by test: the column is `DEFAULT 0` and `Claims.ses` is `#[serde(default)]`, so a token minted before the claim existed deserialises as the generation every row starts at. Three mechanism tests prove the counter where a clock would have failed — an immediate re-login after logout works, a pre-column token still verifies, and the second of two sessions for one account is refused once the first logs out. **`FR-AUTH-001`'s second clause gains its first real test** — no plaintext password persisted or logged — found with **zero prior evidence anywhere in the repository**; the architect's own probe in a throwaway worktree measured **854 bytes** captured by its log half, carrying the `tower_http` span for the very `POST /register`, so it examines the right thing today. **Two names the dev team re-derived against the handoff, both corrections to the architect**: `0024`, not the handoff's `0023` — PostgreSQL's `0023` is already spent on a backend-only migration and `migration_drift.rs` compares full filenames, so the first number free on **both** sides is 24; and `session_generation`, not the RFC's own prose `sessions_epoch`, because *epoch* reads as a timestamp to anyone who has not read §4.1, which is the exact confusion a counter exists to avoid. **`DEC-007`: 699 → 703.** **`§10.36` gains a third instance at this cut, 12, and it is in the candidate's own criterion-2 evidence row** — which read *CI … 50 jobs, 0 not-success* while **two** push-triggered workflows run on `main`, named one, and was then read by an independent re-verification as a statement about the tree. Read per job across both: `mdbook build (with link check)` is success on every commit, and every non-success comes from `Deploy to GitHub Pages` alone — the wedge `ROADMAP.md` already records, which `docs.yml` deliberately cannot block the link check. Nothing was broken; the row describing it was. **At the cut, 2026-11-27**, `external-design.md` is amended for the first time since `0.62.0` (`§9` two rows, `§5.3` a fourth flash kind, `SCR-02` a fourth state, `§3.1` and `§4.2` one line each), **and that sweep found two claims in it that were already wrong** — `§5.3`'s `Role` column and `§3.1`'s flash-region obligation both naming `role="status"` for a carrier no `?flash=` renderer has ever had — corrected to what ships, with the missing check recorded as unscheduled work rather than written at a cut. **What it does not fix**: there is still **no password change or reset on any screen** (0 hits for `password` in the router and in `handlers/settings.rs`), so ending every session is now genuinely available and is a partial remedy, not the missing one; revocation is account-wide, with no per-device scope; and two nits stay with the round, neither blocking — the log-half absence assertion has no population floor, and three tests capture the credential as `cookies().iter().next()`, the *first* cookie rather than the session cookie by name. |
| 0.70.0 | **The colour the browser actually paints.** Series `068`, **one round** (`SWP-001`). **`NFR-A11Y-005` is widened a fourth time and `§10.65` opens and closes.** Four releases taught `contrast_scan` to read a **declaration** — a muted class token, a semantic family, a sheet rule, a border property — and **no declaration resolves a cascade**: `§10.52`'s `<nav>` read as visible and computed `display: none`, and `EDG-002`'s own measurement put a recommended `/50` border at **2.73:1** where it had been predicted at 3.16, because a translucent border composites over the control's **own fill**. `EDG-003`'s guard was therefore built **deliberately unable to compute a ratio**. This release builds the check that reads the pixel: `browser-checks/contrast-gate.mjs`, covering **WCAG 1.4.3 and 1.4.11 together** over 24 pages × 5 widths, painting each background layer and then the foreground on a 1×1 canvas so the **renderer** performs every colour conversion and every alpha composite. **It found one defect four source mechanisms cannot see**: `components/issues.rs`'s Board/List switcher drew its **selected** segment — `join-item btn btn-sm btn-active btn-primary` — at **3.87:1** against 4.5, because `.btn-active` darkens `.btn-primary` toward black while this theme's `--pc` is itself near-black. **Repaired by removing `btn-active`**, not by adding a colour: plain `btn-primary` measures **4.83:1**, the tier 37 other sites already use, and `css_scan`'s class population moved **287 → 286** with the reason recorded beside the number. **The rule this release writes down matters more than the gate**: **source is total and approximate; rendered is exact and fixture-bounded; where they disagree the renderer is right about what it reached and silent about the rest.** The fixture builds **24** URLs against **68** `.route(` registrations, and the brand dot is a **named exclusion** in one check and a **4.21:1 failure** in the other — both correct, which is why the sentence had to exist. The two exclusions now live in **one JSON file both readers read**, replacing a Rust constant pair, with the cost stated: `liveCount` is a field the gate ignores. **And the gate asserts its own population**: an examined floor, `unpaintable == 0`, a known-good control pair, and **a 0% or 100% failure rate as an error in itself** — each planted and watched failing. That requirement came from the architect's own three failed prototypes, which reported `examined=0, failures=0` from a parser that matched nothing, then **1906 of 1906** because Chrome round-trips `oklch()` through canvas `fillStyle` unchanged. **`GATE-001`'s wiring guard caught this gate before it was wired**, its first real case. **No migration. `DEC-007`: 699, unchanged** — every new assertion lives in the gate, which that block does not count. **What it does not fix**: CSS `opacity` is still not composited (the same named limit `contrast_scan` already carries), card and alert borders stay decoration with the broader **2,298**-element population logged and never asserted on, and `0.68.0`'s own four text candidates are untouched **At the cut, 2026-11-26, `§10.36` gains instance 9**: three rules whose only evidence is a person following them, all three the architect's — a release tag's own message (`0.68.0`'s and `0.69.0`'s bodies are empty against a documented shape every tag from `0.40.0` on otherwise carries), a relative link inside a changelog section that `DEC-055`'s archive move relocates (**four broken by this cut's own rollover, three already broken since `0.60.0`**), and a doc link written on a private item, which CI's `rustdoc-links` job cannot see (**two broken**). **None is fixed here, each for a stated reason**, and the rollover itself was made strictly verbatim and verified byte-identical (959 lines) rather than repaired in passing. Two stale counts inside `§10.36` were corrected with it, one of them that entry's own. |
| 0.69.0 | **The gate that never ran, and the rule that lived only in the checker.** Series `067`, three rounds. **`§0.6` gains the register's own reading rule and `§10.64` opens and closes.** `browser-checks/disclosure-marker-gate.mjs` enforces `§10.58` over **thirteen** `<summary>` controls — `display: list-item` and ≥44×44, which `touch_target_scan` cannot see because it reads which helper a summary was given, never the computed style. **`git log -S` finds no commit that ever wired it**, and an exhaustive pass over every tracked script outside `crates/` shows it was the only gate absent from every workflow, while two source comments, five passages here and eight handoffs cited it as a required re-run. **A human typing its name was the only thing that had ever run it.** Now a CI step, passing on the runner, with a guard that fails when any `browser-checks/*.mjs` is neither wired nor named exempt — whose population is deliberately **not** a `*-gate.mjs` glob, because `undo-mousedown-trap.mjs` is a wired gate that does not match one. **And the architect was wrong twice more, in the same way each time.** This release's proposal claimed `NFR-REL-010` read `Divergent` (*“no image has ever been published”*) and that eighteen months of tags were eight. **The entry's governing status read `Implemented` throughout** — an entry's **last** `*Status*:` line governs, which is what `spec_scan::governing_status_token` has always implemented (`rfind`) and what **no sentence in this document said** until now; his parser took the first. The registry holds **eighteen** tags from `0.53.0`; his command ended `jq '.tags[-8:]'` and he read his own slice as the list. **`rule_b` was green throughout** — the checker was stating the right value while the proposal was written over it. A third instance: his multi-status census said `NFR-CMP-007` carried seven status lines; its span ends at a `##` heading his own regex ignored, and it carries **one**. **So `§0.6` now states which line governs**, the **three** real multi-status entries (`FR-NAV-003`, `NFR-REL-009`, `NFR-REL-010`) mark their earlier line inline, a `spec_scan` rule fails when a fourth lands unmarked, and **`§10.64` records all four instances — three in this document and one in the architect's shell — because the pattern is the finding: reading the shape of one's own output as the shape of the world.** `IMG-001` also built what was genuinely missing: an **anonymous** post-publish pullability check in `image.yml`, since a push log proves a push and not that anyone can pull. **No migration. `DEC-007`: 696 → 699.** **What it does not fix**: `FR-HLT-005` stays `Implemented, unverified` with what verification would take stated rather than its wording softened; a guard cannot stop a reader parsing the first field, only `§0.6` can, and only for a reader who looks; and the **browser-rendered contrast sweep remains unbuilt, named a fifth time** |
| 0.68.0 | **The edges nobody can see.** Series `066`, three rounds (`EDG-001`–`EDG-003`). **`NFR-A11Y-010` is widened rather than duplicated, and `§10.63` opens and closes.** Three releases taught `contrast_scan` to read *text* colour; **WCAG 1.4.11** governs the rest, and this product had never measured it: **67 focus rings and 70 control boundaries all drew at `base-content/20`** — **1.52:1** on a card, 1.50:1 on the page body, against **3:1**. A keyboard reader could not see where they were, and on a card the only thing saying a field existed was a line at one and a half to one. Rings raised to **full `base-content`** (17.21:1), boundaries to **`/70`** (6.42:1 / 5.24:1), both tiers the product already had. **The architect's recommended `/50` would have shipped failing**: a semi-transparent border composites over the control's **own white fill** (`background-clip: border-box`), so `/50` reads **2.73:1** against the page body — `EDG-002` measured both candidates, re-derived the formula against a second implementation before trusting the discrepancy, and chose `/70` as the only valid one. **And the architect's recommended new requirement already existed**: `NFR-A11Y-010 — Non-text contrast` has named *"the boundaries of interactive controls"* since `0.42.0`, measured only for chart series; `EDG-003` read the document before writing, widened that entry's `*Status*`/`*Scope*` to record both halves, and spent no register number — Appendix A unchanged, `spec_scan`'s 171 confirmed green before and after. **`contrast_scan` gains a fourth mechanism**: boundary and focus colours in the served sheets, restricted to selectors a component can reach, each **acknowledged with the literal that beats it** or **exempt with a visually-checked reason**; **planted twice and watched failing both ways**, the first plant re-run independently at the candidate. **It deliberately does not compute ratios** — that arithmetic needs `background-clip` semantics, the element's own fill and which side of the border the adjacent colour sits on, which is exactly where the `/50` figure went wrong, and the code says so. **Every one of the four mechanisms exists because a colour escaped a guard whose requirement's words covered it**; `§10.63` carries that table. **The `rfcs/` citation tax ended**: `spec_scan`'s counted population now shares `docs_scan` rule 5's own exclusion of `rfcs/handoffs/` and asserts **0**, re-derived by hand on both sides, after reddening `main` three times at `0.67.0`. **No migration. `DEC-007`: 691 → 694.** **What it does not fix**: card and alert borders (decoration beside a shadow, out by 1.4.11's own test), `.radio`/`.toggle` (zero sites, now guarded against rather than pre-empted), the four recorded text candidates, and the **browser-rendered contrast sweep — named for the third time** |
| 0.67.0 | **The colours no class writes.** Series `065`, three rounds (`PLC-001`–`PLC-003`). **`NFR-A11Y-005` amended a second time in two releases; `§10.62` opened and closed.** `0.66.0` taught the contrast check to read all four of the theme's colour families — **and it reads only the classes a component writes.** Eighteen shipped sites got their colour from the served stylesheets instead: **seventeen form placeholders at 2.54:1** (`input::placeholder`, in both sheets) and **the account menu's own e-mail line at 1.85:1**, the worst text in the product, where `.menu-title`'s `/40` multiplied with the span's own `opacity-70`. **Eight table headers at 4.53:1** were repaired with them — a **pass by 0.03**, on the `/60` tier this requirement itself rejected when it chose the floor, and failing the moment a table renders on the page body; *this release's own row and index first claimed they failed outright, and `PLC-002` measured otherwise — the overstatement was the architect's.* **Every repair removes or re-floors a colour; none adds one**, and the theme is untouched. **A tenth rule nobody had named** turned up in the enumeration `PLC-003` ran instead of trusting the three families it was scoped on: `input::-moz-placeholder`, which the first round's own override never reached — **fixed although this environment is Chromium-only and cannot render it**, because the defect ships to readers regardless of what the project can sample. **`contrast_scan` now carries three mechanisms**: the `/70` muted floor, `§10.61`'s semantic-family ban, and this release's sheet-leak guard — below-floor rules in the pinned sheets, restricted to selectors a component can reach, each **acknowledged with what beats it** or **exempt with its reason in the code** (WCAG 1.4.3 for the disabled tiers). **Planted twice and watched failing both ways** — a newly reachable class, and an acknowledgement whose override had vanished — and both plants re-run independently at the candidate. What it cannot do is resolve a cascade in general; the browser-rendered sweep that could is **named as a candidate, not built**. **Both cascade directions were planted rather than read**: `tailwind.css` is served last and had to be out-specified; `daisyui.min.css` is served first and was beaten on order. **No migration. `DEC-007`: 689 → 691.** **What it does not fix**: the 21 remaining smallest-text sites, the nine `link link-hover` sites, the fifteen bare-`opacity` sites, the `xs` control tier — and a Pages deployment wedged since 2026-11-18 that GitHub refuses to cancel |
| 0.66.0 | **The colours the guard cannot see.** Series `064`, three rounds and four reports (`CLR-001`–`CLR-003`). **`NFR-A11Y-005` is amended and `§10.61` opens and closes** — the first release since `0.62.0` to amend an entry at all. **Fifteen shipped sites rendered text below WCAG AA** while that **P1** stood recorded `Met`: seven destructive affordances (every delete in the product, plus Sign out, which is not destructive and wore the colour anyway), five links including the sign-in ↔ register pair a new reader meets first, two headings, and one status line. The cause is structural rather than careless: `contrast_scan` read **one** of the four token families this theme defines, and the entry's own closing sentence — *"the theme's own tokens were never the problem"* — was true of `base-content` and read as true of all of them. Measured against the one theme the product ships (`data-theme="corporate"`, hardcoded): `success` **3.03:1**, `error` **3.08:1**, `primary` **4.21:1** on `base-100`, worse on `base-200`/`base-300`, against `base-content`'s **17.21:1**. **All fifteen repaired with patterns the product already owned** — a plain `btn-ghost` or `btn-outline` inheriting `base-content`, a `link` whose own underline carries the affordance, `base-content` for the status line — so **no colour was added and the theme was not touched**: darkening `--er`/`--su`/`--p` would have repaired these fifteen and put 37 passing `btn-primary` sites and every solid badge at risk. **`contrast_scan` now reads all four families**, banning `text-{family}`, `link-{family}` and `btn-outline` paired with `btn-{family}`, with **three sites excluded by their own exact class value** and each exclusion **paired with its exact live count** (1 and 2) so a later site cannot inherit an exemption written for a glyph. **Planted and watched failing twice** — once on the banned shape, once on the count — and both plants re-run independently by the architect. **What the rounds corrected in the architect's own handoffs, three times**: that a ratio belongs to a site and not to a token (three sites sat on `base-200`, so their real figures were **2.50:1**, not 3.08:1); that the repaired links inherit an ambient `/70` and read **6.42:1** rather than a uniform 17.21:1; and an arithmetic slip of *thirteen repairs* where the total is fifteen. **And one environment limit found and worked around honestly**: this measurement environment reports `(hover: hover): false`, so every daisyUI hover rule is unreachable here — the hover ratios were obtained by reading the declaration from the pinned sheet and applying its paintable value directly, and the architect verified the limit independently. **No migration. `DEC-007`: 687 → 689** (two new guard tests). **What it does not fix**: nine `link link-hover` sites with no underline at rest (an affordance question, recorded); the fifteen bare-`opacity` sites, one of which compounds a card's own `format!`-built fade and is invisible to two scans rather than one; the `xs` control tier; and the 21 remaining smallest-text sites |
| 0.65.0 | **Two sizes for one job.** Series `063`, four rounds and six reports (`LBL-001`, `SIZE-001`–`SIZE-003`). **No requirement is amended and none is added**, and `§10.60` stays closed — the series was repeatedly in a position to write the type rule that entry declined to write, and did not: every site was decided by what it sits beside, and the two sets that have no counterpart elsewhere in the product (eight stat captions, five chart captions) were **decided as a set and recorded** rather than generalised into a floor. **30 of 47 in-scope smallest-text sites raised across five screens; 17 left with a stated reason each; census 68 → 38.** The release's own finding is that `0.64.0` **created** the split it closes: measured against that tag, `label-text-alt text-xs` ran **12 → 7** and `label-text-alt text-sm` **0 → 5**, so the hint class was uniform until three screens were read and seven were not. Both label conventions are now settled product-wide — a form label's overriding `text-xs` **deleted** (daisyUI's own `.label-text` already says 14 px, so the fix was removal, not replacement) and every hint raised to match the label and control in its own row. **Two guards changed shape rather than gaining exceptions**: `overflow-gate.mjs` stopped quoting a presentation class to validate its own fixture (a literal that had already drifted once and by then matched seven sites) and matches a **named hook** instead; `css_scan`'s allowlist-integrity test was **widened** to a second kind of consumer, both file sets asserted non-empty, and the rename it exists to catch was **planted** to prove it. **One colour conversion was tried and reverted on measurement**: inside `alert-warning`, which supplies its own `--wac` foreground, the guarded spelling is a hue change and not a spelling change — `opacity-80` reads **9.01:1** against `text-base-content/80`'s **6.61:1** — so the bare spelling ships, the exception is recorded at the site, and the bare-`opacity` candidate now carries **two** conditions per site rather than one. **`§10.36` gains instance 8**, found by this cut's own sweep: three defects in these two documents' own headers and change history, all the architect's, none visible to any gate — including three releases of Appendix C rows placed above their table's header, which the pinned `mdbook` renders as paragraph text with literal pipes. **No migration. `DEC-007`: 687, unchanged** — re-measured at the candidate with the runner (42 commands, 0 non-zero exits, 0 failures). **What it does not fix**: the 21 out-of-scope smallest-text sites (`calendar.rs`, both notification surfaces, `search.rs`, `layout.rs`); the `xs` control tier (19 `btn-xs`, 3 `select-xs`); the 54 `label-text text-sm` tokens redundant with their own component class; and a GitHub Pages deployment wedged in `waiting` since 2026-11-18 that GitHub refuses to cancel by any route — `docs.yml`'s `pages` lock moved onto the deploy job so a wedge costs the deployment and no longer the book's own link check |
| 0.64.0 | **The smallest text on the screen, read one screen at a time — and the decision not to write a rule about it.** `§10.60`, **opened and closed in this release**: nothing in either specification governs text size, and the four sub-12 px sites in `calendar.rs` used bare `opacity-70`, which `NFR-A11Y-005`'s own entry says its guard does not cover, two of them over `bg-primary` tints it cannot see either. **Those four ratios were measured for the first time and all four clear 4.5:1** (`5.51`/`5.91`/`4.98`/`5.86` resting), measured as rendered with a conservative sampling floor and hover reached by a real dispatched mouse move. **Sixty of sixty-one distinct sites raised one step**, every cost measured at 390 and 1280; the one kept (`calendar.rs:185`) was kept on a reason that is not about type — its own line is clipped by the block's `overflow-hidden` under roughly an hour, at either size, now recorded as found-and-not-fixed. **No requirement is added, none amended, and that is this release's own decision rather than an omission**: `§10.60` closes on the second branch of its own closing condition, *a recorded decision that none should exist*, because the size answer converged (which is the argument against a rule, not for one), seven costs needed a reading that a class-token scan cannot do, and 68 sites on seven unread screens would have been governed by a rule written from three. **What recurred is not text size** — it is that a size change propagates into arithmetic written in comments and into literal class strings held inside checks, and nothing reads either: four `<summary>` touch-target sums, one `overflow-gate.mjs` fixture regex, one `min-h-[2rem]` that silently stopped meaning *two lines*. Carried to `ROADMAP.md` as a candidate, deliberately not bolted on here. **Five rounds across three reads, two of them second rounds, and four architect corrections**: a published entry that said three of four sites moved when all four had, every population figure inflated by a `grep -c` that counted comments as sites, an unmeasured *"already fully legible"* claim in the entry recording the testing of exactly that claim, and a headline figure that double-counted two sites. **No migration. `DEC-007`: 687, unchanged — no test added or removed by any of the five rounds** |
| 0.63.0 | **The checks that could not see it.** Three defects a reader could meet, all shipped, **each invisible to every gate this project owned for a structural reason** — and in each case the repair makes the property true by construction, with the new check as a backstop rather than the mechanism. **No requirement amended, none added**, and the only user-visible copy change is agreement. `MARK-001`/`MARK-002` (`§10.58`, closed): ten `<summary>` controls rendered no marker because the 44 × 44 touch-target helper appends a `display` value that stops a `<summary>` being a list item; thirteen of fourteen now compose `grow_summary`, which **cannot** contribute one, and **both previous exceptions are deleted** rather than widened. `GRAM-002` and its two further rounds (`§10.59`, closed): **seventeen** counted sentences, not the six this register first named, now choose both forms in one place; the one in `/today`'s own callout had the right noun and the wrong verb. `OCCL-001` (`§10.55`, closed): a form control floors at its specified width at every level of nesting that floors, so the row's own shrink never reached the search field. **Four new checks, each watched failing on its own defect**, none pulling in a dependency — and each one's reach is recorded as a decision: the grammar check sees agreement only within two words of the number, the source check sees `== 1` and not `!= 1`, the occlusion gate samples five widths and 800 px is not one of them. **Three of the architect's own instructions were corrected by the rounds**: a citation to an id this repository does not have, an acceptance criterion `CONTRIBUTING.md` had retired, and a rule whose load-bearing word was wrong twice. **No migration. `DEC-007`: 676 → 687** |
| 0.62.0 | **What a screen shows before you ask it anything.** Unit three of the accessibility sequence: `VIEW-001` and its round 2 collapse the project screens' health and workload blocks to one line each — **44 px, constant across fixtures and widths** — with `external-design §5.10` stating the section-order rule once and **`FR-NAV-006`** citing rather than restating it. `VIEW-003` deletes the corner toast outright: one outcome, one place, the undo in the row it belongs to. **`FR-DM-006` is amended away from its own source's duration** — `SPEC §39.2` asks for *"approximately five seconds"*, and the clock is gone rather than paused, so WCAG 2.2.1's property holds by construction instead of being maintained by a pause/resume latch. `NAME-001` makes `/today`'s nav word `Me`, and **`NFR-A11Y-012` reaches Met for all five** destinations. **Five register entries opened while assembling the candidate**, more than any previous cut: `§10.55` (two header controls overlap at 768–800 px, which `overflow-gate` cannot see because it measures overflow and not occlusion), `§10.56` (a lost CI runner read as a 46-minute hang — *a duration on a run summary is not a measurement of what ran*), **`§10.57`** (a **P1**: `VIEW-003` deleted the undo's focus restoration on the architect's own written instruction, and `drag-outcome-gate` proved Undo could be **reached** without ever pressing it — restored by `FOCUS-001`, never released), `§10.58` (the 44 × 44 touch-target helper appends `inline-flex`, which stops a `<summary>` being a list item and so deletes its `::marker` — one accessibility requirement's helper disabling another's affordance, fixed by `DISC-001`), and `§10.59` (six counted sentences with no singular form; `GRAM-001` fixes the one this release promoted to a headline). **No migration. `DEC-007`: 666 → 676** |
| 0.61.0 | **The first screen a reader meets.** Units one and two of the accessibility sequence the owner authorized on 2026-11-04 — *“one by one with time we need: App base layout(s), user workflows, and each view”* — cut together: `058` (`NAV-001` and two rounds) and `059` (`CSS-002`, `FLOW-001` and its round 2, `FLOW-002`), plus `CSS-001`, applied directly by the architect. **`FR-NAV-001`'s five entry points are a visible, labelled row**, the bell carries the word *Inbox* with an accessible name that matches it, and the unread badge is right on all 26 `AppShell` sites rather than 14 — enforced by a **required prop**, so the twelve omissions were named by the compiler rather than re-derived by hand. **`NFR-A11Y-012` is added**: a page title names the page and the product, and a destination answers to the navigation's own word — Met for four of five, with `/today` pinned as pending by a test rather than left silent. **`§10.52` opens and is fixed in the same cut**, and it is the sharpest entry of the release: the committed stylesheet had no rule for the three classes `NAV-001` shipped, so the new navigation computed `display: none` at **every** width — measured in a browser at 390, 768, 1280 and 1920 — while three review rounds of render tests, a required prop and a compile-error plant all passed, because every one of them reads Rust and none can see a stylesheet. The cause was `FIV-007`'s own rename: it checked the three readers that resolve `static/` from `CARGO_MANIFEST_DIR` and not the two that resolve it from the repo root, so the documented rebuild wrote where nothing is served. **No released version carried it** — three days on `main` only. `css_scan` now checks 291 class tokens against the three shipped sheets, with 2 named JavaScript hooks; the architect's own plant showed the exact population assertion is the only thing that sees a silently broken extractor (291 → 100 with zero violations). **`external-design.md §3.1`/`§3.2` are amended in the same cut**: both described a sidebar navigation carrying Settings and omitting Search, which is not what shipped — the 0.59.0 lesson about both specifications' own record of themselves, applied before it could become an entry. **Two of this release's own directions were reversed before the row was authorized**, both the architect's: *delete the undo's five-second timer* (false — two toasts overlap and cover each other's Undo, so the timer is what keeps that rare), and *rename `/today`'s heading* (held — it would trade a mismatch for a broken promise). **And the dev team caught two of its own by planting**: an allowlist check that stayed green through the rename it existed for (`.js-status-form` is a prefix of `.js-status-form-renamed`), and a naming test that compared two hand-declared constants and never read the file it was about. `DEC-007`: **642 → 666**. **What it does not fix**: `/today`'s name and its contents (the owner's own open question); where an outcome and its undo belong; unit three, each view, not started; `§10.15`, `§10.50`, `§10.32`, carried |
| 0.60.0 | **What the product does with what the operator typed.** `RFC 022`, three work rounds against three scoped (`CFG-001`–`CFG-003`, two sent back a round — an `unsafe` block round 1 introduced; a guard that could not fail on the shape it existed for). One rule, generalised across the whole configuration surface: absence degrades; a value the operator supplied and the product cannot use refuses startup, by name, naming what would have been accepted — the three variables that already behaved this way (`PEISEAR_SETUP`, `JWT_SECRET`, `BIND_ADDR`) extended to the four that had not (`COOKIE_SECURE`, `RUST_LOG`, `SMTP_PORT`, `SMTP_TLS_MODE`). `§10.51` — opened by the architect's own review of `SUP-004` at `0.59.0` — **closes here, cited not restated**: both its named instances are guarded against reintroduction in the layout they actually had, proven by plant; `RUST_LOG` is fixed by the same release but is the entry's own named exception, not guarded the same way (no literal `env::var` for the guard to anchor on). **`NFR-REL-007`** — amended yesterday by `054`'s own `QS-001`, cited not restated: the Quick Start's new clause is met by this release's own front-door fix, landed under `[Unreleased]` and folded into this cut since it had no release number of its own; what enforces the clause is still a reader, since `QS-002` has not started and this release does not wait for it. **The `RFC 022` status question, asked rather than left unasked**: no `FR-*`/`NFR-*` entry needs to name it as governing. The likely neighbourhood, `NFR-SEC-*`, was read in full — none of its seven entries governs a session cookie's own `Secure` attribute or any config-refusal behaviour, and the three variables `RFC 022` generalises from (`PEISEAR_SETUP`, `JWT_SECRET`, `BIND_ADDR`) were themselves never elevated to a requirement of their own when their own RFCs (`017`, `020`) shipped them — this project's convention for this class is a register entry plus an RFC citation, not a new or amended `FR`/`NFR`, and `RFC 022` follows that convention rather than breaking it. **`§6.5`/`NFR-CMP-004`**: no migration this release; the 22/23 counts and the asymmetry stand unchanged, re-checked rather than assumed stable. **`docs_scan` rule 8** (`CFG-003`) enforces the rule above itself, and is green on the real tree, stated as a measurement — `cargo test -p peisear-web --lib`, `the_repository_satisfies_the_live_rules` and all eight `rule_8_*` tests passing. **What this release does not fix, named rather than implied**: `NFR-REL-007`'s new clause shipping unenforced (`QS-002`, open); `RUST_LOG` fixed but not guarded; `§10.50`; `§10.32`; an attended start unproven on Windows; `SMTP_TLS_MODE`'s five undocumented aliases. `DEC-007`: **629, unchanged at the candidate** — re-measured with the runner (294 per-crate + 335 integration, 0 failed); no `.rs` test file differs from `cb70f01`, consistent with this cut's own work being documentation, `CHANGELOG.md` and the specifications. |
| 0.59.0 | **Configurations the product actually supports, and both specifications' own record of themselves repaired in the same cut.** `RFC 021`, four work rounds (`SUP-001`–`SUP-004`). **`SUP-001`**: `peisear-storage`'s `sqlite = []` forwarded no dependency; `sqlite = ["sqlx/sqlite"]` now matches `postgres`'s own forwarding, and `sqlx`'s unconditional `sqlite` is out of `[workspace.dependencies]` — `cargo tree` confirms `libsqlite3-sys` gone from a `--features postgres` build. The entry's own 387-symbol figure had already decayed to 0 before the fix, through linker dead-code elimination; re-measured because `§10.48` said to, closed on its own stated condition regardless. **`SUP-002`**: all 33 `peisear-web` integration binaries run against a real `postgres:17` in CI, unfiltered — 30 for the first time — nine real defects found and fixed (raw SQLite-only `?N` placeholders in test code; a `SELECT DISTINCT`/`ORDER BY` incompatibility; `SUM(...)` decoded as non-nullable where `NULL` is correct over zero rows; a `SELECT 1` literal at the wrong integer width; a SQLite-only `PRAGMA`; raw string timestamp binds against a `timestamp with time zone` column; a same-second fixture that held by SQLite's coarser clock alone; a named collation PostgreSQL has none of; a test that opened `BEGIN IMMEDIATE` directly instead of the real production lock seam) — none of the 33 genuinely backend-specific. `RFC 021` §5 (end the backend) was on the table until this round; it is not the outcome. **`SUP-003`**: the one install path that reaches PostgreSQL is `cargo install --no-default-features --features postgres` — `--no-default-features` confirmed required, since Cargo features are additive and the bare feature name alone silently relinks the driver `SUP-001` removed. `install.md`, `configuration.md`, `backup.md` and `scaling.md` reconciled against what now exists; `NFR-REL-011` amended with a real CI walk for the new path. **`SUP-004`**: all seven `SMTP_*` documented in `configuration.md`'s new "Email (SMTP)" section; the startup warning, which named four as though they were the set, now names none and points at the documentation. `docs_scan` rule 4's own reach over the seven measured by planting a wrong default and watching the suite stay green, not by reading the rule — reported as a finding, not widened. **The cut's own second subject**: assembling it found both specifications' `Covers release` header and Appendix C baseline marker had drifted — `external-design.md` unamended since `0.57.0`, this document's own Appendix C missing rows for `0.57.0`/`0.58.0`/`0.58.1`, three different answers across two documents to which release each covers. Repaired here: both headers to `0.59.0`, the three missing rows below backfilled and marked as such, `external-design.md §1.1` no longer describing a single-backend product now that this release's own install path removes `0.55.0`'s own condition for that description. Recorded as `§10.36` instance 7, the lapse the architect's own, in both candidates and both reviews that accepted them. **`§6.5`/`NFR-CMP-004`** amended with the current migration counts (22 SQLite, 23 PostgreSQL) and the asymmetry named. **What this release does not fix, both open and unscheduled**: `§10.51` — `SMTP_PORT` and `SMTP_TLS_MODE` each discard a malformed value silently where `PEISEAR_SETUP` refuses one by name on the same page, and because the TLS mode derives from the port, a malformed port silently changes transport security too; and `§10.50`, cited rather than restated — no CI job in this repository compiles for any platform but Linux outside the release tag. `DEC-007`: **601, unchanged across all four work rounds** — no test added or removed by any of `SUP-001`–`SUP-004`, measured fresh with the runner at the candidate **`NFR-CMP-007 — Persistent state on the PostgreSQL backend` is added**, on the owner's decision of 2026-10-31 — the sibling-entry shape rather than a clause inside `NFR-CMP-003`, whose own open question from 0.56.0 closes with it and whose competing clause proposal is withdrawn by name. It closed on the trigger that entry set for itself, *"the day a PostgreSQL install path is documented"*, which `SUP-003` fired on 2026-10-30: without it this release would have shipped a supported configuration whose persistent state no requirement governed, `backup.md` carrying a PostgreSQL section no requirement required. `Implemented` on arrival — `backup.md` already stated all three obligations — so the specification is catching up to documentation that was already correct, which is `RFC 021`'s own subject one level down. Its second obligation was **corrected against the code rather than copied from the proposal**: an unset `JWT_SECRET` on this backend does not silently skip key generation, it refuses startup by name, so the backup unit is the database alone. **Appendix A's Compatibility row and the non-functional total re-derived from each entry's own `*Status*` line** (7|7 and 70|61|3|0|2|4), and `spec_scan`'s own 168-entry population assertion went red on the addition before Appendix A's rules did — which is the population assertion `§10.36` exists to require, working. |
| 0.58.1 | *Backfilled 2026-10-31, from `CHANGELOG.md`'s own `[0.58.1]` section and the register entries it cites — not written as though produced at this row's own cut (`REL-0.59.0` §3).* **The terminal nobody is reading.** `RFC 020` §7 (amended), `§10.49`, two series rounds (`TTY-001`, `TTY-002`; `TTY-002` earning a round of its own after its first review found the fix proven by hand but not yet guarded). `should_run_wizard`'s own predicate asked whether a terminal was attached, not whether anyone could answer it: `stdin_is_terminal` replaced with `can_prompt` — `PEISEAR_SETUP` first, then a terminal, then, on Unix, the kernel's own foreground-process-group test (`tcgetpgrp` against `getpgrp`, the same comparison it makes before raising `SIGTTIN`). The same cause cost `0.58.0` its own Windows archive; the release walkthrough divided into two cases named for the property each proves — an unattended start serves, an attended start prompts — and `test.yml` gained case 7, the first automated check for `§10.49`'s own defining case, seen red on a planted predicate and green at the commit that shipped. `0.58.0`'s own `CHANGELOG` claim ("skipped entirely where a prompt would be an outage") was wrong in a third shape, corrected forward rather than rewritten. **What it does not deliver**: an attended start prompting stays unproven on Windows, five diagnosed attempts named in `release.yml`'s own comment; no CI job in this repository compiles for Windows outside the release tag (`§10.50`, opened this release). `DEC-007`: **601, unchanged** |
| 0.58.0 | *Backfilled 2026-10-31, from `CHANGELOG.md`'s own `[0.58.0]` section and the register entries it cites — not written as though produced at this row's own cut (`REL-0.59.0` §3).* **The first thing it says.** `RFC 020`: a start with no configuration asks two questions with working defaults, makes three statements, and writes the `.env` it describes, so the file and the explanation cannot disagree — skipped where a prompt would be an outage, in the two shapes tested at this tag (no terminal, configuration already exists; a third, a terminal attached and unreadable, was not, and cost this release its own Windows archive — `§10.49`, closed at `0.58.1`). Five rounds against three scoped (`WIZ-001`–`WIZ-005`), two added under the standing exception for a release-blocking defect. `RFC 020` §2's own test of itself, answered honestly: one of the three defects that motivated the RFC is prevented (`§10.40`, already closed at `0.53.0`, so this release makes the copy step unneeded rather than fixing something open); the other two — documentation drifting from the binary's own output, an install producing no assets — are untouched, a prose/code gap and a packaging defect a wizard runs too late to see, respectively. `BIND_ADDR` gains single-parse, named validation in `Config::from_env`. **What this release does not prove**: seven `SMTP_*` variables remain documented nowhere operator-facing (closed at `0.59.0`); the wizard is proven on a runner's pty, not inside the published container image; two questions cover two of the four variables `Config::from_env` reads. `DEC-007`: **586, unchanged across the release's own five rounds** |
| 0.57.0 | *Backfilled 2026-10-31, from `CHANGELOG.md`'s own `[0.57.0]` section — not written as though produced at this row's own cut (`REL-0.59.0` §3).* **`requirements.md` is this project's most-edited document, and until this release nothing mechanical had ever read it.** `spec_scan`, a new guard module following `docs_scan`'s own shape: two citation rules (every `§10.N` resolves to a real heading; no four-digit `RFC 0NNN` reference outside the frozen history directory), Appendix A's own arithmetic and its census against the 168 real requirement entries, a closed status vocabulary, and eight test-count citations held to the runner — seven CI steps, one per cited binary, each checked against `cargo test --test <name> -- --list` rather than a grep. **The first reading found more wrong than expected, all four measured and fixed**: thirteen dangling `§10.N` citations (real entries in an older compact register, never promoted to the heading convention); nine of Appendix A's twenty-five areas stale, re-derived from the 168 entries' own governing status; `Partial`/`Partially implemented` normalised to one spelling, `Met` confirmed as `Implemented`'s synonym; three of eight test-count citations wrong on the live tree, corrected with the runner. **Nothing a user runs changed** — every file this release touches is the guard module itself, its own tests, `test.yml`, and the two specification documents. `DEC-007`: unchanged by this release's own work (the guard reads the documents, it does not change what runs) |
| **0.56.0** | **The claim that both backends work, made by something that would notice if they did not — plus the operations story a second backend implies.** `RFC 018` P4, the phase's own last one, scoped as four rounds and closed in six: two production defects the series' own widening surfaced earned rounds of their own rather than being folded into the ones that found them. **`CON-001`**: the feature passthrough — `peisear`/`peisear-web` gain the `postgres` Cargo feature `peisear-storage` already had, a CI boot smoke starting `peisear` against a real server for the first time, no install path documented. **`CON-002`**: the storage suite runs unfiltered in CI (46 of 48, two SQLite-specific exceptions named and gated) rather than by a name list that could not tell *green* from *examined nothing* — and escalated the defect that reshaped the series. **`CON-005`** (three rounds): the fourteen call sites that opened SQLite's own `BEGIN IMMEDIATE` — a syntax error on PostgreSQL, so no guarded write ran there at all before this — replaced by `dialect`'s own transaction seam, all four mechanisms proven necessary by a test seen to fail without them; round 3's own first proof attempt passed while reverted, was investigated rather than trusted, and reported. **`CON-006`**: every integer column in `migrations-postgres/` widened from PostgreSQL's 4-byte `INTEGER` to `BIGINT` (`issues.effort` among them — no issue could be read on PostgreSQL before this), a no-allow-list predicate seen red with every offender named and green after, and a second-order defect the widening itself caused (`SUM(int4)` promotes to `int8`, `SUM(int8)` to `numeric`) found by the real-server suite and fixed the same round. **`CON-003`** (two rounds): database-per-test isolation (`peisear_storage::pool::TestDatabase`) gives PostgreSQL the per-test guarantee a fresh SQLite temp file already gave for free, the storage suite and all 37 lock tests (not 26 — the handoff's own population table undercounted one file's test attribute form) now green on both backends in CI, and a `project_health` query PostgreSQL rejects (a `SELECT`-list alias inside `HAVING`) fixed inline with the module's first unit test — the broader alias class explicitly left open. **`CON-004`**: `backup.md` gains a PostgreSQL section whose every command ran against a real server before being written down (now a permanent CI step), `scaling.md` rewritten against the tree, `NFR-CMP-003` (below) scoped to the SQLite backend without loosening what it requires. **This release's own falsification, walked with real binaries**: `cargo install peisear --version 0.55.0` from crates.io into a scratch root, a real account registered, `/projects` confirmed authenticated; this candidate built and run against that same database with no feature flag changed — **the migration count did not move** (`_sqlx_migrations`, `MAX(version)`: 22 before, 22 after), and the *original* 0.55.0-issued session cookie authenticated `/projects` again, same body, not a `401`. `migrations/` (SQLite) confirmed byte-identical to the `0.55.0` tag (`git diff 0.55.0..HEAD -- crates/peisear-storage/migrations/`, empty). **What this release does not prove**: 298 of `peisear-web`'s 335 integration tests have never run against PostgreSQL, among them the only tests proving `NFR-PRIV-007`'s contributor floor and `NFR-PRIV-001`'s capacity visibility, both **P0**; the `SELECT`-list-alias-in-`HAVING` class is closed at the one occurrence the crate has, not as a class — thirty of the thirty-three integration files above have never rendered against the backend at all; `peisear-storage`'s `sqlite = []` feature gates the `cfg` and not `sqlx`'s own driver dependency, so a `--features postgres` build still links SQLite's bundled C library (`§10.48`); no supported PostgreSQL version range is declared. **Running peisear on PostgreSQL is still not a supported configuration** — same five archives, same container tag, `cargo install peisear` still SQLite, no install command anywhere. `DEC-007`: **515, unchanged across this release's own six rounds** — not 514 → 515; `0.55.0`'s own row (below) carried a stale figure this release found and corrected, confirmed by measuring the literal `0.55.0` tag fresh rather than trusting its own written number. Measured fresh here too, zero failures across three consecutive runs |
| 0.55.0 | **A second backend that runs, and the first release where an existing user should see nothing move.** `RFC 018` P3 plus the queries, four rounds (`PG-001`–`PG-004`). **`PG-001`**: `pool::connect`/`migrate` replace `DIA-002`'s `unimplemented!()` stubs with a real connection and real migration application, pool options chosen against a real server, a PostgreSQL service joining CI, and a URL-scheme check both directions (a SQLite build rejects an unambiguous `postgres://`/`postgresql://` URL; a PostgreSQL build requires one) found across three rounds, the first two narrower than the real shape SQLite's own `sqlx::SqliteConnectOptions::from_str` has always accepted. **`PG-002`**: all 22 migrations ported to `migrations-postgres/`, the `migrate!` embed made dialect-aware, a filename-level drift guard between the two directories (`§2`'s own bound: agreement on which migrations exist, not on their SQL content), and `NFR-CONC-002` gains PostgreSQL's own measured precision (below). **`PG-003`**: all eleven triggers re-implemented, the five validation codes carried as a real `ERRCODE` rather than SQLite's bracketed message prefix, a PostgreSQL `translate_trigger_error` sibling, and the one shared fact both backends' code tables encode (five validations, one order, one `MessageKey` each) hoisted so neither table can drift without a test on its own side catching it. **`PG-004`**: a gap in `RFC 018`'s own phase table, found at scoping rather than at `P4` — 295 `?N`/bare-`?` placeholders (295 by the round's opening measurement; 284 by its closing one, five sites' second occurrence having moved into a function call, not five left untranslated) translated through one parser rather than 295 judgement calls, six genuinely divergent constructs each justified and proved against a real server (SQLite's date functions, the optimistic-lock guard's text/numeric timestamp normalisation, `sprint_records`'s upsert), and a gap the handoff never named — nine production queries lean on SQLite's implicit `rowid` as a same-second tiebreak, closed by a new, PostgreSQL-only migration (`0023`) rather than a placeholder SQLite does not need. **This release's own falsification, walked with real binaries, in the opposite direction from `0.54.0`'s**: `cargo install peisear --version 0.54.0` from crates.io into a scratch root, a real account registered, `/projects` confirmed authenticated; this candidate built and run against that same database with no feature flag changed — **the migration count did not move** (`_sqlx_migrations`, `MAX(version)`: 22 before, 22 after), and the *original* 0.54.0-issued session cookie authenticated `/projects` again, identical page content, not a `401`. **What this release does not prove**: `RFC 018` P4's conformance suite does not exist, so this crate's own storage and lock tests have not run against a real PostgreSQL server as a whole — only the targeted set `PG-001`–`PG-004` each proved; this crate's own test *helpers*, several of which hardcode a `sqlite://` pool, make `cargo test --features postgres --lib` fail outside that targeted set, which is a test-infrastructure gap `P4` closes, not a production defect; `NFR-CMP-003` (below) is deliberately left describing a single SQLite file, unamended, since `RFC 018` puts a second backend's documentation obligation at `P4` and this release ships no conformance proof for it to document. **No migration applied to a shipped SQLite database — the first of these four rounds not to be. `DEC-007`: 500 → 514 across this release's own four rounds (500 → 505, `PG-001`'s three; 505 → 509, `PG-002`; 509 → 511, `PG-003`'s two; 511 → 514, `PG-004`), measured fresh, zero failures across three consecutive runs.** *Corrected (`REL-0.56.0`, found re-measuring the tagged commit directly rather than trusting this row): the true figure was already **515**, not 514. `REL-0.55.0` round 2 added `changelog_scan::tests::a_release_tag_with_no_heading_in_either_file_is_found` (`§10`'s own planted regression test) after round 1's own evidence was captured at 120 for `peisear-web --lib`; the completion report's final "514/514/514" carried round 1's own saved logs forward rather than re-measuring the state that was actually tagged, which already had 121 there and 515 overall. Confirmed by checking out the literal `0.55.0` tag into a clean worktree and running the full block fresh — not assumed from this row, which is the defect this correction is about.* |
| 0.54.0 | **The dialect seam, and the first release to ask an existing database to upgrade.** `RFC 018` P1 + P2, three independent rounds (`DIA-001`–`DIA-003`). **`DIA-001`**: the four sub-issue/planned-date triggers' `RAISE` text is matched by a bracketed code (`[E_SUB_ISSUE_DEPTH]` and four siblings), not the prose string — `0015`/`0016` are restored byte-for-byte to their `0.53.0` content after an in-place edit broke a real upgrade (`sqlx` refuses a migration whose checksum no longer matches one a database already applied), and a new, additive migration `0022` `DROP`s and re-`CREATE`s the same four triggers with the coded text. The both-directions guard reads `sqlite_master` live rather than naming a migration file, so a future migration is covered automatically. **`DIA-002`**: `peisear-storage` publishes a `postgres` Cargo feature for the first time — off by default, additive-but-mutually-exclusive with `sqlite` — and a new `dialect` module owns the `Pool`/`Database`/`Tx`/`Connection` type aliases and the trigger-error translation moved out of `issues.rs`. **It has no implementation behind it**: selecting it compiles and links, proving the type seam, and panics on first connection, since `pool::connect`/`migrate`'s postgres branches are `unimplemented!()` stubs — `RFC 018` P3 is where real code replaces them. **`DIA-003`**: `docs_scan` rule 7 makes the `.env.example`-matches-`config.rs` check `0.53.0`'s `§10.40` closed by a one-off `workflow_dispatch` walk into a standing `cargo test` guard. **This release's own gate, walked with real binaries rather than a test harness**: `cargo install peisear --version 0.53.0` from crates.io into a scratch root, a real account registered, `/projects` confirmed authenticated; the 0.54.0 candidate built and run against that same database — it started, applied `0022` (confirmed against the live `_sqlx_migrations` table), and the *original* 0.53.0-issued session cookie still authenticated against `/projects`, identical page content, not a `401`. **What this release does not prove**: the `postgres` feature's dialect seam compiles and links, per `DIA-002` above, but no PostgreSQL code exists to run against a real server — `RFC 018` P3 is unstarted. `NFR-REL-009`/`-010`/`-011` stay `Implemented` from `0.53.0` and are not re-earned here; they move back if this release's own `DEC-056` legs fail to reproduce the artefacts they cite. **One migration, the first a shipped database has ever been asked to apply. `DEC-007`: 486 → 500, measured fresh, zero failures across three consecutive runs** |
| 0.53.0 | **The first five minutes, and what still isn't proven by this candidate.** `RFC 017`, six `FIV` rounds. The published `JWT_SECRET` fallback is deleted — a key is generated and persisted beside the database, startup refuses the `.env.example` placeholder and an empty secret, `BIND_ADDR` defaults to loopback (`FIV-001`). Three real install paths ship: a per-platform archive on every Release, built natively with no third-party action (`FIV-002`); a `ghcr.io` container image running as root with the tradeoff reasoned in its own Dockerfile comment (`FIV-003`); `static/` embedded into the binary, closing `§10.41` (`FIV-005`). `install.md` replaces a page that only described building from source, and one plain-English line after a successful bind names the URL to open (`FIV-004`); `/today` is captured for the first time (`FIV-006`). `NFR-REL-011` closes: `release.yml` now extracts and runs its own archive on all five targets and a new `test-install-walk` job does the same for `cargo install`, both proven by `workflow_dispatch` before this candidate, not taken on faith at the tag. **Round 2, same release: `§10.40` closes and `NFR-SEC-004` reaches `Implemented`.** The candidate's own one-off walk (`cp .env.example .env`, then start, without this project's own tools ever reading the file) first showed a refusal naming the published placeholder — correct, and reported rather than routed around. The owner then applied the fix directly, and further: every `.env.example` variable is now commented out at its own built-in default, closing a second, previously-unnoticed line (`BIND_ADDR=0.0.0.0:3000`) in the same commit. A second walk against the fixed file started cleanly, bound loopback, and printed the exact line `README.md` already promised. **What this release does not prove**: `NFR-REL-009` and `NFR-REL-010` stay `Divergent` — the archive-upload and image-publish steps fire only on `release: published`, which no `workflow_dispatch` run can satisfy, so they are shipped and dispatch-tested but not yet exercised by a real Release. `DEC-007`: **486, unchanged across the release** — no `.rs` file differs from `0.52.0`; every change here is workflow YAML, specification prose, or documentation. **`DEC-056` leg 3, after the tag: `peisear-web` could not be published.** `include_dir!("$CARGO_MANIFEST_DIR/../../static")` reached outside the crate's own package directory — invisible to every gate above because every one of them built in the workspace, where the path resolves, and `cargo publish --dry-run` is the only command that builds a crate from its own package instead (`§10.44`). `cargo install peisear` would have failed identically from crates.io. **`FIV-007` closes it**: `static/` moves to `crates/peisear-web/static/`, five other readers of the old path repointed, no `Cargo.toml` `include` needed (measured: every git-tracked file under a crate ships by Cargo's own default), and `cargo publish --workspace --dry-run` becomes a permanent `test.yml` job rather than a checklist line. `NFR-REL-011`, corrected to `Partial` when leg 3 found this, returns to `Implemented`. **State after `FIV-007`**: the `0.53.0` tag exists and is pushed; crates.io is still at `0.52.0`; no GitHub Release exists yet. The four legs resume at leg 3. |
| **0.52.0** | **Nothing a user can see changed, and nothing they run differently — the third release running with none.** `GRD-001`–`GRD-003` accepted. Every changed `.rs` line under `crates/` since `0.51.0` is a doc comment, a `#[cfg(test)]` module, or a test file — measured directly (`git diff --name-only 0.51.0..HEAD`, then every non-blank, non-`//`/`///`/`//!` line counted per file): 33 files move, every one of them a `#[cfg(test)]` scan module or its `tests.rs`, plus `lib.rs`'s own two `#[cfg(test)]` lines. **What changed is the checking.** `strip_line_comments` existed in six copies; five truncated `xmlns="http://…"`, corrupting quote-pairing on five component files `NFR-A11Y-007`'s own guard reads — one copy now, the one that was already correct (`GRD-001`, `§10.38`). Fifteen files that were wholly tests now use `project-instructions-rust.md`'s own shape; `NFR-MNT-005` reaches `Implemented`, live count zero, measured (`GRD-002`, `§10.37` closed). `docs_scan` rule 5 matched only the literal gitignored path; this project's own house style for a private citation is the bare file name, which spelled no path at all — **64** such citations sat in published doc comments and in this document itself while the rule reported clean. Cleared by extraction, never by publishing the private file; the needle widened to a shape with no filesystem dependency (`GRD-003`, `§10.39`). **What this release does not fix**: the widened needle's own residual (nine privately-named files it cannot match by shape — stated with the number after the first statement of it undercounted, `§10.39`); 45 occurrences across 21 files left out of scope by design (`//` comments, `crates/*/tests/`); and the carried `peisear-i18n`/`peisear-core` guard-location question, **declined** rather than resolved toward either placement — the hazard the recommendation rested on is already closed by `dec_007_fs_scan`/`dec_007_ci_scan`, demonstrated by a planted test file the scan catches by name (`NFR-MNT-005`'s own amendment). `components.rs`'s own stale call-site count (136) corrected to the measured 212. **No migration, the third release running. Test inventory 442 → 451** |
| 0.51.0 | **Documentation accuracy — and two things that are not documentation, scoped in anyway.** `DOC-001` through `DOC-007`, `RFC 019` accepted. **Two user-visible fixes**: a 44 px touch target was applied without centring its content — `grow_text()` composes the touch target plus `inline-flex items-center` for the 41 plain-text sites that needed it (`DOC-005`), distinct from `grow()`'s 171 sites, which stay as they were — and the sprint plan's own Backlog row no longer overflows a 320 px phone, a truncation gap latent since the panel was always swept empty. **The front door describes the product**: `README.md`'s hero, overview and features said *"issue tracking"*; the requirements say the aim is keeping a project — and the people in it — sustainable, and the backup bullet no longer teaches the technique `docs/operations/backup.md`'s own "The wrong way" section forbids (`DOC-003`). **The documents that describe the code now agree with it**: three documents omitted `peisear-i18n` from the crate set (`DOC-001`); nineteen citations pointed into the project's gitignored private area, closed per `RFC 019`'s own ruling that a link there is either missing documentation or a useless link (`DOC-002`); and **nine decisions a requirement cites were stated nowhere at all** — `DEC-013`, `DEC-049` named specifically, `DEC-049` amended with its presumption clause (`DOC-005 §3.1`'s own helper split) marked withdrawn rather than silently rewritten (`DOC-006`, `RFC 019 §3`). **The guards grew to match**: rule 1b now checks the crate *count*, not only the names; rule 2 reads `.github/CONTRIBUTING.md` too; rule 5 is narrowed to documents and switched on; a new `alignment_scan` caught six sites misclassified by its own first pass, the day it was written (`DOC-005`). **Test organisation reconciled in part**: nine files whose tests sat inside their own implementation moved to `src/<mod>/tests.rs`; `NFR-MNT-005`'s status stays `Divergent` — fifteen test-only files (fourteen surveyed plus the new `alignment_scan`) are an open question for the owner's `project-instructions-rust.md` (`§10.37`, `DOC-007`). **This document's own `updated_at_authority_scan` citation gets its coverage limit stated** (`NFR-CONC-003`): the needle catches only a first-column `SET updated_at =`, no live violation, widening it left undone. **This release is not documentation-only** — say so plainly, since beat one is a UI fix and a layout fix. **What this release does not fix**: `strip_line_comments` is copied into **six** scans and **five** carry a naive `split("//")` that corrupts quote-pairing on five component files carrying a URL string — the sixth, `alignment_scan`'s, is already string-aware, so the carried round is five copies adopting one that works (found measuring `DOC-005`'s own count; guard infrastructure rather than documentation); and **rule 5 cannot see the commonest form of what it bans** — it scans published doc comments too, but matches on the gitignored path itself, which a citation written as a bare review-file name never spells; the surfaces it scans carry **64** such citations across **21** files — 60 in published doc comments across 18 files, four in documents, **two of them in this one** — naming **29** files that exist only in the private area, and the rule reports clean (`§10.36`, in the guard `RFC 019` asked for). *Corrected after 0.51.0 shipped: the figures first stated here (60 across 25, 27 doc comments, 31 files) were a partial count written up as a total — the same defect in the measurement as in the rule.* **No migration, the second release running. Test inventory 431 → 442** |
| 0.50.0 | **What a committed write means, and what leaves the process.** `NFR-CONC-001`'s own stale-page window — one whole second, reproduced directly — narrows to one millisecond: `0021` moves the seven triggers `0014`/`0017` added to millisecond-resolution `strftime`, demonstrated through the real handlers both before (fails) and after (passes) the migration. **The residual is stated, not claimed closed**: two writes inside one millisecond still share a token, and `NFR-CONC-002` gains a precision paragraph saying so. A committed write now fsyncs on every commit (`synchronous = FULL`) rather than at the next checkpoint — **measured, not assumed**, about 2 ms on a ~440 ms write path on NVMe, after a first, implausible result was read as a measurement-order artefact rather than published. **Two hazards closed while neither was yet leaking**: the database URL is redacted at the source before the startup line logs it, and `Config` no longer derives `Debug` over the session-signing key. **Data at rest joins the threat model for the first time** — the asset named, volume encryption named as the control, the owner's declined alternatives (SQLCipher, column-level encryption) on the record. **`§10.36` opens and names its own sixth-instance candidate in the same release**: a check that can be right about its assertion and still examine nothing, reintroduced while fixing a flake, caught in review before shipping — the round's clearest argument for why the entry exists. **`NFR-MNT-005`'s status corrects to `Divergent`** against 25 files and 79 in-file tests its text prohibits (`§10.37`); the rule itself — which side is wrong — is `0.51.0`'s. **One migration, the eleventh, the first since `0020` in ten releases. Test inventory 421 → 431** |
| 0.49.0 | **Four audits on one day, over the documentation a user reads, the documentation a contributor reads, the three design documents, and the security/privacy posture, independently reached the same remedy**: *the documents outside this repository never get swept.* `DOCS-003` through `DOCS-008` are that remedy, in four rounds: the start path fixed (the Quick Start's tarball, the unbuildable MSRV, the CDN claim ASSET-001 had already removed seventeen releases earlier, crates.io's ten dead links — six wrong sentences, none a product defect), three generated screenshots replacing prose with pictures a harness regenerates rather than a person maintains, a six-rule scan (`docs_scan.rs`, bounded by `REQ-003`'s own finding that prose cannot be mechanised — a crate set, an MSRV, a file manifest, config defaults, gitignored citations, and `README.md`'s image URLs, each checked against its own source, nothing else attempted), and the images read back by a human, which is how two rounds' fixture language and one contradicted caption were found — a scan reads text, not pixels. **Mid-sequence, `RFC 016`: the interface had never said its own name.** The navbar and seven page titles read *"Issue Tracker"* since before this document's own baseline; they read `peisear` now, lowercase, matching the crate, and the four published one-line descriptions (two `Cargo.toml`s, the `lib.rs` doc comment, `book.toml`) follow, worded from the RFC's own hero draft and marked provisional — `README.md`'s own repositioning is deliberately **not** in this release. **No requirement in this document described the brand string before this release, so none needed correcting — only none existed to be wrong.** **What this release does not fix, named rather than left to be discovered**: `docs/architecture/`'s two documents and `docs/README.md` still omit `peisear-i18n`; `deployment.md`'s manifest still lists two of `static/`'s eight files; 132 committed citations still point at the project's gitignored private working area (measured fresh with a `git grep` for that path, excluding this module's own file), not the 126 first measured or the 130 reported after; and the sprint plan's own fixture sweeps the overflow gate's 24-page set with two empty panels, unpopulated because every candidate issue a handoff could reach ends up in a different, completed sprint — all `DOCS-006`'s, `0.50.0`. **No migration. Test inventory 407 → 421**, fourteen tests, all `docs_scan`'s. |
| 0.48.0 | **Where unscheduled work lives, and one loss a phone reader actually feels.** `ROADMAP.md` asserted that its *current plan* was the Milestones and Release-sequence sections — **a sequence ending at `0.27.0`, twenty minor versions behind the release that shipped the day before**. Not a stale-file complaint: **the way work is chosen had changed** — handoffs, this register, the sweep — and the roadmap never moved with it. Retired in place, with the Release-cycle section explicitly kept because it *is* still current, and **an `Unscheduled work` table added** for quality gaps on shipped work, which `§10.x` (defect classes) and `§11` (deferred features) both correctly exclude. **The symptom that found it is the argument for it**: the architect had been reciting that list from memory, and of its items **one did not exist** — *"`FR-DM-005`'s keyboard undo"*, carried across many releases, where `FR-DM-005` is *Conflict message vocabulary* and `Implemented`, and no keyboard-undo requirement exists anywhere — while **another was recorded only under a gitignored path**. **Then the POST landing was measured** rather than described: on a 390 × 844 phone, a sprint-plan move discarded **1292 px of 3078**, with a row the reader could see ending 1990 px below the fold; an issue **create** lost nothing, landing on the new object. **And the fix split in two, which was the finding.** A fragment anchor fixes the sprint plan — `NAV-002`, no script, after the query string and never instead of it, so **the row you acted on is on screen** (not *your scroll position restored*: returning the reader to 1292 would put them where the row no longer is). **It cannot fix the calendar**, whose subject **leaves the landing page**, so a fragment has nothing to target and `CAL-006`'s flash is already that remedy — *a uniform “fragment on every redirect” would have looked solved and done nothing for the case that raised it.* **Also: the GitHub Release title format, unwritten since `DEC-056`**, typed from habit for seven releases until the owner saw it on the page; now the bare `X.Y.Z`, documented with the fourth leg, and **all seven existing releases retitled — titles touch no tag, commit or crate, so unlike `0.40.0`'s force-push nothing is left mismatched.** **No migration. Test inventory 405 → 407** |
| 0.47.0 | **The three gaps that needed a judgement, not a test — and `§10.35` closes.** Held back from 0.46.0 on purpose: written against current behaviour they would have produced three tests that pass and prove little, which is the class's own defect. **`FR-PER-006` cited one test — the case where *nothing* applies — for a requirement whose content is a precedence chain.** The code has **four** conditions, not the three its sentence names (burnout is two), and two boundaries its comments call deliberate: strict `>` on WIP, *because being exactly at the limit is the limit*, and `long_stale_count >= 1`. **A chain is only a chain where two conditions compete**, so each tie-break was verified by **inverting the corresponding pair of arms**, and the at-most-one clause is asserted as a rendered **count** rather than as the presence of the expected callout. **`FR-HLT-007` reaches five of five non-excepted indicators**; the test whose plural name made it read like a sample for six releases is widened, and widening it **found a rule nobody had written down** — a non-empty basis is not sufficient for a basis link, because `human_explanation` returns `None` for `Good`, learned by running the test and reading the failure. **`NFR-A11Y-008` gets a browser gate**, the only mechanism matching its text: its regions are empty in server-rendered HTML, so no Rust test can assert an announcement happened. `GATE-005` asked whether one could be built and answered **yes** — correcting the architect's population from three surfaces to **two** on the way, `notifications.rs`'s regions being server-rendered and out of scope. `GATE-006` built it: one script, port `4175`, the browser job's **third** gate, asserting the drop's stored effect, the region's text, and the **undo toast's Tab order** — which closes a standing inference this document had written down and nothing had acted on. **A real OS-level drag gesture is declined on the record**, with its CDP capability gap named so nobody re-proposes it. **Two instrument failures are recorded rather than quietly fixed**: a gate's fixed 2000-character window over HTML that **ran past `</section>` and accused the product of a defect it did not have**, and a risk the architect made structural that **the dev team found already false** in a script they re-read in full. **No migration. Test inventory unchanged at 405** — the gate is not a Rust test |
| 0.46.0 | **A defect class opens and is audited end to end in one release.** `NFR-A11Y-007` says *every interactive element* presents a 44 × 44 px touch target and cited as its acceptance a guard reading **three tag names of the six that matter** — **146 elements in its population, 102 outside, two of every five.** The requirement read `Met`, the guard was green, and both were true. `§10.35` opens for the class: **a requirement's cited acceptance narrower than the requirement**, which is none of `§10.15` (the code runs), `§10.16` (the job exists) or `§10.17` (the assertions pass for exactly the right reason over exactly the elements they name). **`TT-007` widened the guard** — `type="hidden"` excluded by reading the attribute rather than by a 32-entry exception list, the nine newly-covered `<textarea>`s measured at **222 × 106** minimum on a 320 px phone and given a declaration anyway, *because a measurement true of today's tree is not a rule about the tag*. **Then `REQ-004` asked whether one instance was a class.** It is: of 165 entries, **48 cite a mechanism**; 32 cover their text, 4 disclose their own narrowness, 4 were named **unresolved rather than scored**, and **seven were narrower and had never said so**. `REQ-005` resolved the four. **The finding behind the findings**: a population-to-citation ratio **overstates** risk when the mechanism is structural — `FR-AUTH-004` cites one route for a shared `FromRequestParts` extractor, which is a *sample* — and **understates** it when the citation names no artefact, as `FR-SUB-002`'s *"trigger-enforced"* did while **three of its four trigger conditions had zero executed assertions** beside a correctly-tested sibling. **Five citation defects corrected, six coverage gaps closed by test, and one turned out to be a compliance defect**: writing the test meant to prove `FR-NAV-003`'s coverage found team detail with **no back link at all**, which its second conjunct requires — an audit of coverage that found a live defect, which is the strongest argument for having run it. **Three gaps are deliberately deferred** (`FR-PER-006`, `FR-HLT-007`, `NFR-A11Y-008`): each needs a judgement about *what* a test should assert, and `NFR-A11Y-008`'s regions are script-updated, so a Rust test asserting a region *exists* would build `§10.35`'s own defect one release after recording it. **No migration. Test inventory 383 → 392** |
| 0.45.0 | **The `P0` closes, on a clause written one release earlier to make it closable.** `FR-DM-002` reaches **Met** on all four direct-manipulation surfaces, the calendar last. The control is a **move** affordance on the issue detail page, one activation from a calendar block: the user supplies **a day, never a timestamp**, and the handler applies the **identical whole-day delta to both ends**, so the duration survives and **there is nothing to reconstruct** — the half of the clause the issue edit form fails and will keep failing, correctly, because two absolute fields have no length to preserve from. It calls the same `apply_schedule_change` the drag's JSON endpoint calls, so the stored row is identical **by construction, not by agreement**, which the acceptance test shows by moving one issue through the form and dragging another to the same day. **RFC 015 closes with two of its own choices varied**, both recorded in its `§9`: the control is **not on the calendar block**, because no 44 × 44 px control fits in a grid where a block's height *is* its duration and retargeting the block's link would have taken the pointer user's route to the issue away; and the target is **not a windowed `<select>`**, because in a day-view context that window held **exactly one option — the current day — so a Move was a no-op**. The dev team measured that and escalated rather than inventing a wider window for one of three views. **Replacing the window with a date input dissolved an open question instead of answering it** and removed 100 net lines. **The sweep's third run found four things and none was a stale status** — a test count citing 16 where 21 exist, a sentence counting *both* of *three*, a guard population excluding the `<input>` this release added, and a requirement applied beyond its letter. **No migration. Test inventory 376 → 385 → 383**, the fall deliberate: three day-count tests were **deleted rather than adapted** when their subject stopped existing |
| 0.44.0 | **The release where a P0 stopped resting on the architect's judgement.** `FR-DM-002` read `Partial` because the architect said so; `DEC-059` (RFC 015) gives it a clause — the equivalent must be **offered by the element carrying the pointer affordance** and must **not require the user to reconstruct its effect** — and the calendar now fails a written test rather than an opinion. **The clause took three drafts and the first two measured the wrong thing**: both bounded *distance*, and distance is the symptom; reconstruction is the defect. The second draft also admitted exactly one design, because **a calendar block's height is its duration** and no 44 × 44 px control fits in the grid — a rule doing the architecture's job, which the owner's philosophy forbids. **`FR-DM-006` reaches Met on all four surfaces, reversing a correction made one release earlier.** That correction was the sweep's own first run: the entry was corrected *because* it was stale, its three named places were counted, four surfaces were known to ship, and `Partial — three of four` was written — **`calendar.js` was never opened.** Pass 1 of the procedure is amended for it: **amend from the code, never from the entry's own words.** **Pass 4 then caught two the first run walked past**: `FR-DM-003` and `-004` carried the same stale phrase from the same 0.38.0 amendment, so all four `FR-DM` siblings were stale and the first run corrected two — the argument for pass 4 being a pass of its own. **Ten entries have now been stale in this document, nine of them the architect's.** **`§10.15`'s title changes after eighteen releases**: `undo-mousedown-trap.mjs` executes the shipped scripts in a real browser for **one property on three surfaces**, out of 1,909 lines in five files — *almost* no test, not no test, and RFC 011's refusal to buy a harness is unchanged. Nine new tests, **367 → 376**, and the one named `undo_dom_order` was renamed before the requirement cited it, because its name claimed a runtime fact over three substring checks. **No migration; no screen, route, state or copy changed** |
| 0.43.0 | **Identity becomes a type, and the sweep that found what the releases left behind runs for the first time.** `NFR-PRIV-005` reaches **Met** under `DEC-058`/RFC 014: `user_id: &str` returns **zero results across all six personal-data modules**, so all 36 functions that can take an identity take a **sealed** one and the stronger reading holds for all 36 rather than 25. **The four that remain cannot close** — three are the authentication path, where establishing an identity *is* the call, and one is a job-side aggregate. **The boundary already held**, measured twice; what changed is that it cannot be broken by inattention. **`DOCS-002` closes ten broken links in the published API documentation** — `docs.rs` builds these seven crates, so each was live in every released version, and **nothing had ever looked**: `clippy --all-targets` does not check doc links and `cargo doc` was in no gate. The architect's own counts were wrong twice, from a run that **aborted before reaching `peisear-web`**. **`NFR-REL-008` is new**, because no requirement governed the one artefact this project publishes without authoring. **`§10.33`** records the class; **`§10.34`** records the status-drift class and `REQ-003`'s answer that **no text rule detects it** — four rules against six historical instances, the best scoring 4 of 6 and argued down by the dev team that built it, because its zero false positives were measured **on zero opportunities**. The remedy is a four-pass procedure run by hand at every candidate, and **its first run found six things**. **No migration. Test inventory 369 → 367** — two fewer, deliberately: `PRIV-002` deleted a 212-line text-pattern guard whose property the type system now holds everywhere. *This row was added at 0.44.0; 0.43.0 shipped without one, found by the sweep's pass 4.* |
| 0.42.0 | **The release that finished what the audit started.** `A11Y-001` had turned two unfalsifiable P1 statuses into statements and left three measured gaps; all three close here. **`NFR-A11Y-011` is met by a skip link** — eleven Tab presses to reach the content on every page becomes one press and an activation, and the skip link was chosen over the requirement's other two options because **it is the only one that works without JavaScript**, which a remedy for *reaching content* must. **`NFR-A11Y-010` is new**: WCAG 1.4.11's 3 : 1 for graphical objects, which this project had only for text — added because `NFR-A11Y-004`'s own 0.41.0 rewording turned out not to cover the finding it had been given as a status. Both charts now separate at **3.40 : 1** where they were 1.77 and 2.09, within a single hue so `NFR-A11Y-004` stays Met, every figure measured by **two independent colour conversions** agreeing to the 8-bit value. The account menu's focus ring was **drawn in transparent** and measured at **1.22 : 1**; it now reuses the appearance the other ten stops on that page already draw. **Two corrections to this document's own editing** are recorded in the entries rather than quietly applied: `NFR-A11Y-002`'s status contradicted its own body, and `NFR-A11Y-004`'s was written against a finding rather than against the sentence it sat under — **the third and fourth instances of one habit**, amending an entry by adding a correction and leaving the `*Status*` field as it was. **No migration. Test inventory unchanged at 369** — four handoffs, and the only new assertions are ones that replaced a check that had gone stale |
| 0.41.0 | **The release where two P1 requirements stopped being unfalsifiable.** `NFR-A11Y-002` and `NFR-A11Y-004` both recorded `Partial.` and nothing else — no statement of what was partial, so nothing could be checked and nothing could ever be wrong. `A11Y-001` audited both and **found two defects behind them**: the team role `<select>` committed on `onchange`, so **a keyboard user moving Admin → Viewer demoted the member to Member on the way** and landed on `body`; and **undo was not on the keyboard path at all** — 15 Tab presses to reach it on the issue list inside a five-second window. Both closed. `NFR-A11Y-002` now governs changes *within a document* and names what focus must be on; **`NFR-A11Y-011` is split out of it** for what a navigation owes, which is where `body` plus eleven Tab presses and no skip link actually lives. `NFR-A11Y-004`'s *"label **and** icon"* is settled toward its own title — **colour is never the only carrier** — with the charts recorded as the remaining gap: single-hue, separated by lightness at 1.77 : 1, and a tabular equivalent that answers a *different* requirement. **`NFR-REL-007` was a false `Implemented`** — it required documentation under `docs/src` in an mdbook structure and neither half was true — the second in three releases, and **the first confirmed instance of the blind spot `REQ-001` stated in its own words.** `DEC-057` publishes `docs/` as a site; `DEC-056` puts the changelog section on each GitHub Release; `DEC-055` keeps the changelog archive. **A notification kind that can never fire stopped being offered a preference row** — and stopped holding back the *everything is silenced* banner. **No migration. Test inventory 352 → 369** |
| 0.40.0 | **The release where the record was checked against the code rather than trusted.** `REQ-001` audited every requirement whose status is a claim: **sixteen were stale**, all understating what ships — three `Specified` entries picked at random before the audit was even commissioned were all shipped. **One was in the dangerous direction**: `FR-HLT-006` recorded that no automated vocabulary guard exists, and one does. **Two entries contradicted each other** about whether the health score badge still exists. The audit's more valuable half was **six requirements whose text admits two readings** where the status silently took one — the shape that cost two handoffs at `FR-SPR-004` a release earlier, now an obligation beside `§10.17`. **Three layout defects**, all on user text in containers that could not shrink: the sprint plan's filter `<select>`s (729 px in a 320 px viewport, on a page the gate had swept green for eleven releases) and the assignee badge, which **overflowed a 1280 px desktop**. **`§10.32` opens**: the gate's fixture had three times not rendered the branch a defect sat behind, and the fixture grew 95 → 120 cells across four changes, each finding the next — with a stopping rule, tested and applied at `GATE-004`, which was withdrawn under it. **`FR-CAL-007`, a P0, reaches Met**: its behaviour always held while its mandated guard checked a different property. `PRAGMA optimize` runs on connection close — **not for the 7× it buys on one query, but because install shapes cannot be predicted**. **No migration. Test inventory 346 → 352** |
| 0.39.0 | **A completed sprint's figures stop moving, and the requirement that was supposed to stop them is replaced.** `FR-SPR-004` protected *membership*, which is **one of four inputs** to the figures it exists to protect — `summary` reads each member's current `status`, `burndown` its `status`, `effort` and `updated_at` — so a completed sprint drifted when a carried-over issue was finished a month later. Two handoffs written against the old wording would have blocked carry-over, the designed path for unfinished work; **the dev team stopped the second before writing code, having measured the flow it would break**, and half of the first was reverted. RFC 013 (`DEC-054`) **captures the record at completion**; reopen (`DEC-053`) discards it so a sprint completed by mistake can be corrected. **Five check-then-write races close**, among them the last-admin guard — two administrators leaving at once left a team with **no administrator** — and **the optimistic lock itself**, which compared a value the handler had read earlier. `§10.31` records why the transactions they replaced were *failing* unrelated concurrent writes, which reframes their cost. **`NFR-PRIV-007` narrows twice**: a completed sprint's trajectory is gated on the contributors it had at completion, and an aggregate passes only if one sprint clears the floor alone. **Test inventory 297 → 346**; the overflow gate 90 → 95 cells |
| 0.38.0 | **`FR-DM-001` is amended from five direct-manipulation surfaces to four and reaches Met.** Issue-list reordering (D-5) is **retired by owner decision** rather than built — the product already answers *what is next* with priority bands, sprint membership and planned dates, and the sprint is the better answer; a manual order would have been a second answer with no name in the UI and no visible provenance, and RFC 004's requirement 10 makes the affordance per-row buttons on a phone. **RFC 004 closes at four of five.** `ORD-001` removes the `position` column it would have used (migration `0018`, and `Issue.position` leaves `peisear-core`'s public API). **Four ordering defects close as one shape** (`§10.29`): a TEXT column ordered alphabetically as though that meant severity or lifecycle, three times, and 22 timestamp orderings carrying no tiebreak, three of which resolved a user's current capacity and returned the **superseded** value. **One concurrency defect closes** (`§10.30`): the capacity overlap check and its write were not atomic, and the comment saying that could not happen was wrong about what WAL serializes. `FR-DM-001` also carries a **second correction** — its own per-surface breakdown, added so a stale reading could not recur, was itself stale for four releases, and the entry now states the obligation the first correction omitted. **The suite found none of the five defects**; 272 → 297 tests. `DEC-020` closed at 0.38.0 and this document moved into the repository |
| 0.37.0 | **Definition of Done item 1 — privacy — reaches Met**, having read *Largely met* since 0.19.1; the second-oldest condition in that table to move, after item 5 at 0.33.0. **No product behaviour changed, not a line.** `NFR-PRIV-008` closes with five authorisation assertions — **not the seven the audit first counted**: two were already covered since May and the implementer checked rather than inherited, declining a duplicate that would have matched the claim while changing no coverage. **The classification is the transferable part**: a cross-user test is writable only where a cross-user request is *constructible* — an identity in the path, a resource id in the path, or nothing at all — and the middle class was missed because `auth_boundary.rs`'s own doc described it as the third. **That claim had also been published**, in 0.20.0's entry, saying the boundary *"cannot exist"*; the withdrawal it justified was right and the reason was half wrong, and 0.37.0's entry says both. **Planting measured something `§10.3` had only asserted from reading**: the handler's ownership check and the storage layer's own scoping refuse independently, two barriers, either one sufficient |
| 0.36.0 | **The calendar's day view gains a drag**, and with it a third surface acquires the optimistic-lock conflict path (`FR-CAL-003`'s second writing path). Two of the D-3 sketch's three actions were cut at acceptance for reasons the project's own rules gave — the empty-cell action has no plain-form path, and a resize handle cannot carry `NFR-A11Y-007`'s floor inside a fifteen-minute block without breaking the proportionality `DEC-050` protects. **Unlike the sprint plan, this page has no on-page control at all**, so a failure announces and reloads rather than falling back, and the plain path is the issue's own edit form. **Two corrections came out of the work**: a handoff of mine claimed no ordering rule existed on the planned dates when migration `0016`'s triggers enforce one — a conclusion one scope wider than the search that produced it, the fourth of that shape recorded here — and the rendering check the handoff required caught `h-full` missing from the vendored stylesheet, a class never used in this codebase before, which had silently collapsed the block's height from 59.875 px to 20 px while every other computed property matched. **The overflow gate would never have seen it**, which is `§10.27`'s lesson in a second place. **Test inventory 262 → 268** |
| 0.35.0 | **The feature backlog resumes.** The sprint plan gains a drag between its two columns (`FR-PLAN-002`'s second half, deferred since 0.22.0 and named in the requirement itself): the move applies on the client and the request follows, with a five-second undo. **The buttons stay and are still the only path on a phone** — HTML drag-and-drop does not fire for touch, which RFC 004 now carries as cross-cutting requirement 10 so no later substep claims otherwise. The reconciliation that preceded it found a real defect of its own: **the remove form omitted three filter fields its own handler accepted**, so a button-driven removal silently dropped the backlog filter while an addition kept it. **Test inventory 256 → 262, and none of the six performs a drag** — the gesture is executed by no test, which is `§10.15` and not a gap this release opened. Two rounds: round 1 passed every gate and still shipped a defect a *sequence* would catch and a *state* would not, which is now a standing verification requirement in the handoff rather than a lesson |
| 0.34.0 | **The release where the record got the same treatment as the code.** One user-visible fix — page headers that pair a title with actions now wrap rather than squeezing the title, worst case a sprint title in a **54 px column eleven lines deep** at 320 px with an ordinary name (`§10.27`, `LAYOUT-009`). Nothing overflowed before or after, which is why 0.33.0's new gate was green on it throughout — **a page can pass an overflow gate and still be unreadable**, and that is the sentence this entry exists to leave behind. **And two corrections.** `§10.19`'s two disclosure-toggle overlaps were **withdrawn**: unreproducible on `HEAD` and unreproducible on `221e074`, the 2026-09-06 tree they were measured from, by two probes each validated on that tree by planting an overlap of known size. What produced the original numbers is recorded as **unidentified**, because it is. `§10.21` was one such artefact; three makes overlap measurement a technique this project distrusts on evidence, and `§17.8` now declines it as a gate assertion rather than deferring it. The second correction was **published**: 0.31.0's changelog called the adjacency guarantee *"structurally guaranteed for every control now in the tree"*, and there is one overlap — a `join` group's deliberate 1 px seam. `NFR-A11Y-007` carries the carve-out; the word that was wrong was *every*. **Test inventory 256, unchanged, and no product behaviour was added either** |
| 0.33.0 | **The release where the rendered layout is observed by a check for the first time**, and the release that showed how narrow such a check is. `BROWSER-001` (RFC 011 step 4, `DEC-048`): one assertion, `scrollWidth <= clientWidth`, eighteen pages at five widths, a CI job outside the suite by design, driven by a dependency-free CDP harness. It was watched red by four planted defects before it was trusted. **Four times it was green on a defect in front of it** — a fixture title with a space at every point (`BROWSER-002`), two pages absent from its list (`LAYOUT-005`), a fixture display name with a space at every point (`LAYOUT-007`), no sprint in the fixture at all (`LAYOUT-008`) — and each time the correction was to the fixture or the list, red first. **Thirteen surfaces overflowed on unbreakable user text in three shapes with non-interchangeable remedies** (`§10.25`), one of them on a 1280 px desktop, fixed and the rule recorded once; **every page overflowed a 320 px phone for a 21-character display name** (`§10.26`), a third mechanism, fixed by letting the name yield and nothing else. **RFC 011 is complete**: step 3 withdrawn as mis-classified (`DEC-052`) and replaced by a direct assertion of the server guarantee it was covering for (`LOCK-001`); `§10.15` becomes permanent by decision. **Definition of Done item 5 → Met**, the oldest row in that table, open since 0.19.1: `NFR-A11Y-006` verified by the architect directly after three dev-team rounds failed to reproduce between environments — four flows, three viewports, emulated touch, both status paths, every check broken first. **Test inventory 255 → 256**, one test for nine defects, and flat is again the point |
| 0.32.0 | **The release where we looked at the rendered product**, and the first whose largest findings came from outside the test suite entirely. A browser inspection — headless Chromium over CDP, no dependency, on a machine that already had it — produced four defects in three days, **none reachable by any discipline this project had**: every authenticated page scrolled sideways when the signed-in email was long (`§10.18`, a flex item's content-based minimum, not the dropdown's position); the project toolbar could not wrap (`§10.20`); the adjacency guarantee was narrower than `DEC-049` claimed, because `join` collapses borders with a negative margin rather than a gap (`§10.19`); and a 314 px empty-anchor overlap that only appears once a project has issues (`§10.21`, open). It also **cleared** the vertical-centring worry across 57 inputs and selects, which was mine. **`NFR-A11Y-007`'s named limit was measured and was not narrow** — an account menu on every page, `<summary>` toggles at 16 px that external design `§5.7` names by hand, and `FR-HLT-007`'s own basis links — so `DEC-050` replaced it with one rule and one **declared** exception, and the guard was corrected three times before it held: a name-based allowlist, then a binding-follow that checked presence rather than path, then a code shape that makes the property structural. **Each bypass was demonstrated by planting it and watching the suite stay green.** **Definition of Done item 5 moved** — the oldest condition in that table, unmoved since 0.19.1 — to *"Met, with mobile completion outstanding"*, having been put there at 0.31.0 on an unmeasured claim, held when the claim failed, and moved **once**. And `ASSET-001` brought Tailwind and DaisyUI in from two CDNs (`DEC-051`): a self-hosted instance with no egress had been rendering **unstyled** — 44 px controls at 17 px, Times New Roman — while `NFR-CMP-002` said *Implemented*. 451 KB of runtime JIT compiler became 14 KB of static CSS. **Test inventory 254 → 255, and flat is the point**: three of the four handoffs added no tests, because nothing here observes layout |
| 0.29.0 | **RFC 008 ships and `§10.4` closes — partially**, after nine releases open and three slips. Health indicators disclose their thresholds inline and link to the issues they counted (SCR-32, one new route). Both sprint charts gain a data table and a textual summary, **inheriting 0.28.0's suppression rather than carrying a second copy of it**. `NFR-A11Y-003` is met in full; `FR-HLT-007` on two limbs of three, **history deferred** and `wip_compliance` **excepted** — its basis is one person's assignment load, and the exception is structural, not a name-check at the route. **Definition of Done item 3 moves** — the first of the five conditions to move outright since 0.19.1 — to *"Met, with one limb outstanding"*, not to *"Met"*. Item 5 is corrected here: it had still listed `NFR-A11Y-003` as open. **Two designs were wrong first and are recorded that way** — the basis route as query filters (three of six indicators inexpressible) and RFC 011's movable-rule count (mine; `return`/`throw` counted as decisions) — **both caught by the implementer reproducing an architect's table before building on it**, now twice this project's largest single saving. Test inventory 225 → 240, 0 disabled; eleven scan modules. `§10.3` also closed this cycle. The 139 sub-44px controls remain, with that design pass at 0.30.0 |
| 0.28.0 | **RFC 005 completes** — fourteen sections, twenty-one handoffs. Secondary text darkened in 111 places after measurement found that many below AA (the theme's tokens were never the problem; the 130 opacity modifiers this project applied to them were). Conflict announcements moved to an assertive live region — `NFR-A11Y-008` had read "Deferred with Phase D" while D-1 and D-2 had shipped, so it was in force and unmet. Four controls resized where a mis-tap could not be undone. Sprint trajectories suppressed below two contributors — `NFR-PRIV-007`'s first implemented instance. **`updated_at` given one authority** (migration `0017`, the first since 0.23.0): `NFR-CONC-003` had read `Implemented` while the application wrote the column on the two entities the optimistic lock most protects. `§10.3` narrowed and guarded after nine releases of an entry that described a codebase which no longer existed. `§9.2` opens with a warning rather than a list. Test inventory 207 → 225 at the tag, 0 disabled. **The changelog says the product is not WCAG AA compliant**; 139 controls remain below the 44 px target, with that pass at 0.30.0 |
| 0.27.0 | Two user-visible changes and a release spent checking the checkers. All four destructive deletes now take an optimistic lock (`NFR-CONC-001` extended); the issue confirmation names its sub-issue cascade, and `FR-SUB-009` leaves §9.2's unverified list. **The finding**: `MessageKey::all()` — the list `find_violations` walks — was missing **five live `aria-label` variants**, so a **P0** guard had never read them. They were correct. `§10.16` closes: four structural guards had never run in CI, and the `DEC-007` block is now pinned to `test.yml` target by target. Five new guard modules; `peisear-core` gains its first tests ever. Test inventory 178 → 207 active, 0 disabled. **RFC 005's accessibility axes remain unstarted** |
| 0.26.0 | RFC 004a step 2 and RFC 004b — status changes apply in place with a 5-second undo on all three surfaces, and the board's three error sentences move into the message table byte-exact. `FR-DM` goes from 0 Implemented to 5, on two surfaces of five. **Two defects found by planting, neither of which would have failed a test**: the vocabulary guard had only ever read Rust, so copy in `static/*.js` was never reached by it (`static_js_scan` now covers it, with a named single-word blind spot); and the board's `<script>` tag could be deleted with the whole suite green (`§10.14`). `§10.15` opens and is not scheduled — the shipped JavaScript is executed by no test. `§10.16` opens — the four structural guards have no CI job. Test inventory 172 → 178 active at the tag, 181 after `QA-003`/`QA-004`, 0 disabled |
| 0.25.0 | RFC 010 and RFC 004a step 1. Four destructive deletes gain server-rendered confirmation interstitials, closing external design `§17.4`; the five reversible confirmations are deliberately left as dialogs. The issue detail page and issue list gain a **working** status control — the detail page had rendered three status-shaped buttons that did nothing since before 0.19.1. `FR-ISS-006` expires, satisfied for its whole term. An active sprint can no longer be deleted (`FR-SPR-002`). Test inventory 151 → 172 active, 0 disabled |
| 0.24.0 | RFC 003, the inbox refinements — shipped from a **rewritten** RFC, the first this project has returned to `proposed/` rather than amended. `FR-NTF-007` Specified → Implemented, with no schema change: the migration its first design needed was found unnecessary. §6's reservation of `0017` withdrawn — it had outlived the design that needed it by four releases. Test inventory 144 → 151 active, 0 disabled |
| 0.23.0 | RFC 002, the calendar surfaces. `§10.5`'s reduction from four date columns to two ships as designed. The project's first schema migration since the release cycle was formalised, and the first release whose rollback row is not "forward-fix only" — a downgrade across `0016` fails to start. Test inventory 125 → 144 active, 0 disabled |
| 0.22.0 | RFC 009 and RFC 001. `§10.11` closes after four releases: a team member could not be assigned an issue in their own team's project, so per-person sustainability signals were empty for every non-owner. `§10.13` closes. `NFR-PRIV-002`'s caveat discharged. The sprint planning page ships minus RFC 001's capacity hint, withdrawn as the product's first `NFR-PRIV-007` case. Test inventory 104 → 125 active, 0 disabled. This file becomes the single living baseline rather than one snapshot per release |
| 0.21.0 | RFC 006: the message table and the vocabulary guard. §1.7 gains §1.7.1 (inflection and casing) and §1.7.2 (use versus mention) — both raised by implementers who escalated an ambiguity rather than resolving it locally. §10.8 closes; §10.13 opens. Test inventory 82 → 104 active, 0 disabled. `DEC-047` settles registry publication: all seven crates publish, and `NFR-CMP-001`'s MSRV is therefore a public compatibility signal, not an internal choice |

No identifier was renumbered, withdrawn, or reused. Every change is to
text, status, priority, schedule, or the gap register (§0.5).
