# peisear — External Design Specification

**Document type**: External design (basic design)
**Document status**: Baseline
**Covers release**: `0.88.0` (**the first release in five that changes
something this document describes.** One leg — `RFC 050`, series `091`, seven
units — and what changed is one screen section and two routes. **`§4.2` gains
`POST …/comments/{comment_id}/answer` and `…/withdraw`**, each carrying the
same write-access check as the comment routes above them and **no author
check** (`D2`: whoever may modify the issue may close any question on it).
**`SCR-11`'s *Conversation* section**, written at `0.79.0`, gains the *Ask
this as a question* checkbox, the three-state badge — **Question**,
**Answered**, **Withdrawn**, never *closed* — and the `Answer`/`Withdraw`
actions, each shown only while the question is still `asked`. `§10.2` already
carried the vocabulary entry. **No new screen and no new HTTP status row**:
the `404` on a non-question comment is the same unnamed-resource shape `§9`'s
existing rows already cover.

**The honest part is when this was written.** The routes and the whole
question surface shipped and were accepted **without this document being
amended for them** — `§4.2` had no rows and `SCR-11` still showed the
`0.79.0` shape — and the gap was found by the series' last unit while writing
the Appendix C row below, because that row could not honestly say nothing
changed.

**And `SCR-05` said three shipped controls were planned.** *Mark all read*,
the silence-resume banner and the email opt-in prompt each read **Planned
(RFC 003)** in the Elements table, with two `← planned` annotations repeating
it, while all three ship and each is pinned by a named acceptance test.
`REQ-001` corrected the identical claim in `requirements.md` at **0.40.0** and
left this one standing — **the same claim repaired in one half of the source
of truth and not the other, for 48 releases.** Corrected here with the old
wording kept in a dated note beside the table. It was found by comparing the
two documents' status words mechanically, not by reading: **nothing checks
that agreement today**, and nothing checks that a label quoted in a diagram is
the label the product ships either, which is how `SCR-11`'s checkbox was
misquoted in this same release. Both checks are scheduled, not done. **And
`SCR-04`'s layout box was torn** — three lines one column wide of the other
twenty — found by sweeping every bordered block in both documents rather than
only the one being edited, and repaired with the columns re-measured
afterwards.)

**What did change is that this document is read by something.** Until
`0.76.0` **nothing in `crates/` referenced it at all** — measured
2026-12-05, `grep -rn 'external-design' crates/ --include='*.rs'` returned
**0**, against **79** for `requirements.md`. `SPEC-006` ended that:
`spec_scan` rule 4 now asserts this document's *Covers release* equals the
workspace version in `Cargo.toml`, and a plant proved it fails on the real
tree rather than only in its own tests. **Three defects had come from the
absence** — the *Amended* field frozen through three cuts, the `0.73.0`
candidate claiming in three places that this document owed nothing, and
`§1.1` asserting a two-backend population while a third was being added.
That third one was caught by a person at the `0.75.0` cut, one sweep away
from shipping. **This field passed at every tag from `0.72.0` to `0.75.0`
while `requirements.md`'s drifted two releases** — the difference was that
this one carried a written statement of its discipline, which is the
evidence that the sentence helps and the check is what makes it binding.
`RFC 029` `§3.2` **declines** an Appendix C row check for this document's
own table, measured to have caught nothing in 69 releases.

**And MariaDB is
deliberately absent from `§1.1`'s own system-context box**, unlike
PostgreSQL, which entered it at `0.59.0` on the stated condition that *“a
reader who follows this project's own getting-started documentation can now
reach a running instance”* whose database is that box. No such path reaches
MariaDB at `0.75.0`, by `RFC 028` `§6`'s own exclusions, so the condition
that admitted the second backend has not been met by the third. **The day it
is, this box gains a third one** — recorded here as this document's own
trigger rather than left for a later cut to rediscover. `RFC 026` `§7` still
names the one thing that **would** otherwise reach this document — a version
line in the authenticated interface — and `RFC 027` `§7` restates that it is
not proposed. **This field is updated at every cut, amendment or not.**)
**Supersedes**: [`history/peisear-0.19.1-external-design-en.md`](https://github.com/nabbisen/peisear/blob/main/docs/specification/history/peisear-0.19.1-external-design-en.md)
(on GitHub; excluded from this book, see `docs/README.md`),
retained unedited as the record of that release
**Language**: English (normative)
**Prepared**: 2026-10-07. This header no longer carries a separate
`Amended` field: nothing in `crates/` ever read it, it had gone stale once
on its own (frozen through three cuts, found and corrected by `SPEC-006`),
and Appendix C below already carries the same information, release by
release, in more detail and reliably — a reader asking what changed, and
when, reads Appendix C (`RFC 041` §3, `CLM-001`).
**Location**: `docs/specification/external-design.md`. **Normative**, English
only, placed 2026-09-24 (`DEC-020`, closed). See
[the directory README](./README.md) for how its citations resolve

> **Amendment note (0.21.0).** This document was three releases stale. 0.20.0,
> 0.20.1 and 0.21.0 all changed externally observable behaviour and none of
> them amended it, so the gaps in §17 described defects that had since been
> fixed while §10.3 quoted copy the product no longer shipped.
>
> That is worth naming rather than quietly correcting. **An external design
> document that lags the product stops being a specification and becomes a
> second, unreliable description of it** — and this one was cited as normative
> in three handoffs while §10.3's "MUST NOT be paraphrased" text had already
> been paraphrased in shipping code, with a byte-identity test asserting the
> new wording.
>
> The lag is mine. Amending this document is now an exit criterion of the
> release cycle (`DEC-028`), not a task that waits for a quiet week.

> **Amendment note (0.28.0).** Amended at the release, the **third**
> consecutive time. `DEC-028` has now been met three times running after being
> missed at 0.22.0, 0.23.0 and 0.24.0.
>
> **§5.2 and §14 change for every screen**: the muted text tier's floor moved
> from `/60` to `/70`. Measurement, not preference — 111 sites were below WCAG
> AA, and `/60` passed on the card background by **0.04** while failing on the
> page background. The cost is stated where the design is: the muted tier has
> **two** visible steps of grey where it had four, so a caption that used the
> lightest step now reads like one that used a middle one.
>
> **§15 gains a second live region.** Conflict and success announcements shared
> one polite region, so an edit conflict competed with routine confirmations on
> equal footing. Two regions now, chosen by outcome — and `settings.rs`'s
> conflict block deliberately keeps `aria-live="polite"`, because it renders on
> a fresh page load and nothing ever mutates it.
>
> **§6's sprint screens lose a chart below two contributors** — the burndown
> entirely, the completed-work chart's median line only. The totals stay.
> **Nothing on the page explains why**, and that is the design: naming the
> reason would disclose exactly what the suppression withholds.
>
> **What this document must not be read as saying.** Contrast now meets AA.
> **Touch targets do not** — 139 controls remain below this project's 44 px
> target, measured. The design pass is 0.30.0's, and it is a design pass rather
> than a resize because raising them changes the density of a tool whose screens
> are dense on purpose.

> **Amendment note (0.27.0).** Amended at the release, the **second**
> consecutive time — `DEC-028` has now been met twice running after being
> missed at 0.22.0, 0.23.0 and 0.24.0.
>
> **§15 gains the four destructive deletes**, and the reason belongs to this
> document rather than to the requirements: **§17.4's own fix created the
> window.** A delete used to be one `POST` from a page the user was looking at.
> This document specified a `GET` that names the consequence, a pause while the
> user reads, then a `POST` — and nothing bound the second to the state the
> first displayed. Two of the four deletes had no lock; they do now.
>
> That is worth stating plainly: a screen this document designed to make a
> destructive action safer opened a concurrency gap it did not mention. The gap
> was small and is closed. The lesson is that adding a step to a flow changes
> what the flow can observe, and this document is where that should have been
> noticed.
>
> **§4.2 records a narrowed request contract** — the two delete `POST`s now
> require `client_updated_at`. **§10.3 gains the cascade note**: the issue
> interstitial names the sub-issues that go with the issue, which
> `ON DELETE CASCADE` has removed since migration `0015` without the screen
> saying so.

> **Amendment note (0.25.0-0.26.0).** Amended at the release. `DEC-028` made
> this an exit criterion of the release cycle at 0.21.0; it was missed at
> 0.22.0, 0.23.0 and 0.24.0, and named as overdue at each. This is the first
> amendment that did not have to open by apologising for its own lag.
>
> **§17.4 closes, and the position this document took on it was wrong in two
> ways.** It proposed the interstitial for all nine destructive actions; four
> got it, because the other five are reversible through the interface and a
> vanishing dialog costs nothing that can be undone. And it proposed retaining
> `confirm()` as an enhancement that skips a round trip; that was dropped,
> because two confirmation mechanisms for one action — with the safe one
> reachable only when the other fails — is the shape that produced the gap.
>
> Both corrections came from implementation, not from re-reading this
> document. An external design that is never contradicted by what ships is
> not being read closely enough.

> **Amendment note (0.24.0), and the criterion above was missed three more
> times.** 0.22.0, 0.23.0 and 0.24.0 each shipped without amending this
> document. I named it as overdue at every one of those releases and did the
> release work first each time.
>
> That is worth stating plainly rather than quietly catching up: **an exit
> criterion that is announced and then skipped is not a criterion, it is an
> intention.** It survived four releases as one. Whether it should be enforced,
> dropped, or replaced by something cheaper is the owner's call; what it should
> not be is asserted again unchanged.
>
> This amendment covers all three releases at once. Six reserved routes became
> real, one route was removed, two design gaps closed, and one "planned" fixed
> text is now shipped copy.

---

## 0. Document control

### 0.1 Position in the development workflow

The project workflow is:

```
Requirement definition (planning, RFC)
  → External design (basic design)          ← this document
    → Internal design (detailed design)
      → Program design
        → Implementation
          → Testing
```

This document defines **what the system presents to the outside world**:
screens, routes, forms, messages, interface contracts, and externally
observable behaviour. It does not describe internal structure — crate
layout, module decomposition, algorithms, and persistence mechanics
belong to internal design.

The test for whether something belongs here: *could a user, an
integrator, or a black-box tester observe it?* If yes, it is external
design. If it is only visible by reading the source, it is internal.

### 0.2 Relationship to other documents

| Document | Relationship |
|---|---|
| `docs/src/requirements.md` | **Upstream.** Every design element here traces to one or more requirement identifiers (`FR-*`, `NFR-*`). |
| `docs/spec/peisear-feature-spec-v2.1.md` | **Upstream, canonical.** Screen intent and rationale. Cited as `SPEC §N`. |
| GUI External Specification v0.1 | **Superseded by this document.** See §18 for the specific points where it has gone stale. |
| `rfcs/0001`–`0005` | **Downstream for unbuilt work.** Screens marked *Planned* here are specified in detail there. |

### 0.3 Conventions

- Screens carry identifiers `SCR-NN`. Planned screens use `SCR-P-NN`.
- Requirement references appear as `→ FR-ISS-004`.
- Normative keywords (MUST / SHOULD / MAY) follow RFC 2119.
- **Implemented** means present in `0.19.1`. **Planned** means specified
  and accepted but not built.
- Route parameters are snake_case, matching `GUI §8`.

### 0.4 Scope of this document

**In scope**: system boundary, actors, screen inventory and transitions,
URL design, per-screen external specification, form contracts, the JSON
API contract, HTTP status semantics, message and vocabulary catalogue,
externally observable background behaviour, accessibility obligations
per screen, responsive behaviour, and externally visible concurrency
behaviour.

**Out of scope**: crate and module structure, database schema, query
design, algorithms for indicator computation, rendering internals,
test implementation.

---

## 1. System context

### 1.1 Boundary

peisear is a single self-hosted web application. Its persistent
state is one database, selected at build time — SQLite by default,
or PostgreSQL via the one documented install path
(`docs/getting-started/install.md`'s own "Running against PostgreSQL
instead", `RFC 021`, `0.59.0`). **Amended for `0.59.0`**: through
`0.58.1` this section described SQLite alone, on the condition
`0.55.0`'s own Appendix C row stated — *"the feature stays off by
default… no screen, route, state or copy changed"* — which held only
as long as no documented path reached the other backend. `0.59.0`
documented one, so the condition no longer holds; a reader who
follows this project's own getting-started documentation can now
reach a running instance whose database is the other box this
section always should have shown. **Beyond this section, and beyond
`§1.1`'s own SMTP entity row below, nothing else in this document
changes** — no screen, route, status code or copy string differs
between any of the three backends; the boundary they sit inside does.
*Amended `REL-0.75.0`: this read “between the two backends”, complete
until `MDB-001` added MariaDB at `0.75.0`. Re-checked rather than
recounted from the old sentence — the assertion holds for all three.*
Otherwise, the system still has no service-to-service dependencies at
runtime beyond an optional outbound SMTP relay.

```
        ┌──────────────────────────────────────────────┐
        │                                              │
  ┌─────┴──────┐   HTML over HTTP    ┌──────────────┐  │
  │  Browser   │◀───────────────────▶│              │  │
  │ (desktop / │   JSON over HTTP    │   peisear    │  │
  │  tablet /  │◀───────────────────▶│  (single     │  │
  │  mobile)   │                     │   process)   │  │
  └────────────┘                     │              │  │
                                     └──┬────────┬──┘  │
  ┌────────────┐   outbound SMTP        │        │     │
  │ SMTP relay │◀───────────────────────┘        │     │
  │ (optional) │                                 │     │
  └────────────┘                        ┌────────▼──┐  │
                                        │ Database  │  │
                                        │ (SQLite,  │  │
                                        │  single   │  │
                                        │  file, OR │  │
                                        │ PostgreSQL│  │
                                        │ a server  │  │
                                        │ it does   │  │
                                        │ not own)  │  │
                                        └───────────┘  │
        │                                              │
        └────────────── deployment host ───────────────┘
```

| External entity | Direction | Protocol | Notes |
|---|---|---|---|
| Browser (human user) | in / out | HTTP, HTML | Primary interface. Server-rendered. |
| Browser (script) | in / out | HTTP, JSON | Type-ahead search; personal-data reads. |
| SMTP relay | out | SMTP | Optional. Absence degrades gracefully; **a value the operator supplied that the product cannot use refuses startup instead, by name** (`SMTP_PORT`, `SMTP_TLS_MODE`) → `FR-NTF-008`, `§10.51` (closed, `0.60.0`). |
| Database — SQLite (default) | out | file I/O | Single file, selected by default and by every release artefact except the one `cargo install` command named above. The unit a backup captures, via `.backup` while running or a plain copy once stopped (`docs/operations/backup.md`) → `NFR-CMP-003`. |
| Database — PostgreSQL (selected at build time) | out | SQL over TCP | Reached only by `cargo install peisear --no-default-features --features postgres`; a server the process did not start and does not own, unlike the file above. One declared version, `postgres:17`. Backup is the operator's own means against their own instance (`docs/operations/backup.md`'s own PostgreSQL section) → `NFR-CMP-007`, the entry the owner created for this on 2026-10-31. |

### 1.2 Runtime context

The system runs as one process serving all routes. There is no separate
API server, no background worker process, and no message broker.
Periodic work (metric snapshots, notification dispatch) runs inside the
same process and is observable only through its effects — new
notifications and updated indicator values.

### 1.3 Client contexts

| Context | Support level | Design consequence |
|---|---|---|
| Desktop browser | Full | Primary target. All screens and flows. |
| Tablet browser | Full | Same layout, wider touch targets. |
| Mobile browser | Confirmation-first | Four flows MUST complete on a phone → `NFR-A11Y-006`. Planning-style screens degrade to a read view. |
| No JavaScript | Degraded but functional | Every flow MUST work without scripting. Scripting only enhances (type-ahead dropdown). → §6.8 |

The no-JavaScript position is a deliberate external commitment, not an
accident of the rendering approach. The search box submits as a plain
form; the dropdown is an enhancement layered on top.

---

## 2. Actors and permission model

### 2.1 Actors

| Actor | Description |
|---|---|
| **Anonymous** | Unauthenticated visitor. |
| **User** | Authenticated account holder, acting for themselves. |
| **Project owner** | User who created a personal project. |
| **Team viewer** | Team member with read access. |
| **Team member** | Team member with write access to team content. |
| **Team admin** | Team member with management rights over the team. |

### 2.2 The administrator boundary

The single most important external behaviour in this system:

> A team administrator has authority over **team membership and sprint
> lifecycle**. They have **no** authority to view another member's
> personal sustainability data. No screen, no route, and no API
> response exposes it.

This is enforced at the interface contract level and returns `403` —
identically for "not permitted" and "target does not exist", so that
probing cannot distinguish them. → `NFR-PRIV-003`, `NFR-PRIV-006`,
`FR-API-003`.

### 2.3 Permission summary by data class

| Data class | Anonymous | Self | Other member | Team admin |
|---|---|---|---|---|
| Own personal sustainability data | ✗ | ✓ | ✗ | ✗ |
| Own settings | ✗ | ✓ | ✗ | ✗ |
| Own notifications | ✗ | ✓ | ✗ | ✗ |
| Project issues (accessible project) | ✗ | ✓ | ✓ | ✓ |
| Project health aggregates | ✗ | ✓ | ✓ | ✓ |
| Team membership list | ✗ | ✓ (if member) | ✓ | ✓ |
| Team membership mutation | ✗ | ✗ | ✗ | ✓ |
| Sprint lifecycle transition | ✗ | ✗ | ✗ | ✓ |

---

## 3. Screen architecture

### 3.1 Global layout regions

Every authenticated screen renders inside a common shell:

```
┌────────────────────────────────────────────────────────────┐
│ [skip link — first focusable element]                      │
├────────────────────────────────────────────────────────────┤
│ HEADER (banner)                                            │
│   brand · NAV (nav, aria-label="Primary"):                 │
│     Me · Inbox · Projects · Teams ·                        │
│     Search [search box: role="search"]                     │
│   · account menu (Settings, sign out)                      │
│       sign out states its own scope (0.71.0)               │
├────────────────────────────────────────────────────────────┤
│ MAIN (main, id="main-content")                             │
│   ┌──────────────────────────────────────────────────────┐ │
│   │ breadcrumb trail                                     │ │
│   ├──────────────────────────────────────────────────────┤ │
│   │ page title · primary action                          │ │
│   ├──────────────────────────────────────────────────────┤ │
│   │ flash / error region                                 │ │
│   ├──────────────────────────────────────────────────────┤ │
│   │ page content                                         │ │
│   └──────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────┘

*Amended 0.61.0 (`NAV-001`).* This diagram showed a **sidebar `NAV`
column carrying Settings and omitting Search**, and a header reading
*brand · search · inbox · account*. Neither was what shipped after
`058`: the five entry points are a labelled row **inside the header**,
Search among them as a word beside its own box, and **Settings is not
one of them** — it sits in the account menu. Below `md` (768 px) the
five collapse behind one control labelled **Menu**, never the reader's
username. The diagram was not amended when the layout changed; it is
amended here, in the release that cuts that work.

*Amended 0.71.0 (`SES-001`, `RFC 024` §5 item 1).* **The account menu gains
a line of copy, and it is in the diagram because it is the only place in the
product where a reader is told what signing out reaches.** `0.71.0` makes
sign out end every session this account holds — the behaviour `FR-AUTH-003`
always required and no release before it delivered — and that scope is a
thing a reader can be surprised by *on another device*, after the fact. The
remedy is stated **where the action is taken**, beside the control, not
discovered later: shipped wording *"Signing out ends your sessions on every
device."* The line is non-interactive and is not a menu item; like the email
row above it, it is marked so that the menu's own hover and grid treatment
for clickable items does not imply otherwise.
```

Region obligations:

| Region | Element | Obligation |
|---|---|---|
| Skip link | `<a>` | MUST be the first focusable element and move focus to `#main-content`. |
| Header | `<header>` | Persistent. Carries search and unread count. **The row MUST fit the viewport at every width**: the account control shows the signed-in name and gives it up with an ellipsis only when the row cannot otherwise fit; nothing else in the row yields, and the control keeps its 44 px target (`LAYOUT-006`, `§17.8`). |
| User-supplied text | any | Titles, names and descriptions MUST NOT widen the page, however long an unbroken run they carry. Three shapes, three remedies — a flex or grid item carrying such text opts out of its content minimum *and* the text carries a break opportunity; an ordinary block needs the break opportunity only; a container that sizes itself to its text needs `overflow-wrap: anywhere` — recorded once in `components.rs` and observed by `§17.8`'s gate with a 64-character unbroken run in every user-text field of its fixture. |
| Search box | `<form role="search">` | MUST function without scripting (submits to `/search`). |
| Unread count | text | MUST be exposed as text, never colour alone → `NFR-A11Y-004`. |
| Page title row | `<h1>` beside the page's primary actions | MUST wrap rather than squeeze the title: when the row cannot fit both, the actions move below and the title keeps the full content width. No breakpoint — the row wraps when its content does not fit and not otherwise, and every control keeps its 44 px target (`LAYOUT-009`, 0.34.0). |
| Nav | `<nav>` | Current item marked `aria-current="page"`. |
| Main | `<main>` | Exactly one per page. |
| Breadcrumb | `<nav aria-label="Breadcrumb">` + ordered list | Present on all detail screens → `FR-NAV-003`. |
| Flash region | Authenticated shell: `role="alert"`. Public shell (`/login`, `/register`): **no role**. | **Corrected 0.71.0 to what ships** — `§5.3`'s amendment note (b) has the reading. This row stated a choice of two roles and a reservation (`alert` for immediate errors only); the authenticated renderer carries `role="alert"` on an ordinary success flash, the public one carries no role, and **nothing checks either**. Corrected rather than imposed: a flash arrives with its document, so announcement is not what a live region is for here. |

### 3.2 Navigation model

`SPEC §4.2` calls for five primary entry points: Today, Inbox,
Projects, Teams, Search. Since `0.61.0` (`NAV-001`) these are realised
as **all five, visibly named, in one `<nav aria-label="Primary">` row
inside the header** — four links and a search form whose own visible
word is *Search* beside the box. **Settings is not among them** and is
reached from the account menu. Below the `md` (768 px) threshold the
five collapse behind a single control labelled **Menu**.

*Amended 0.61.0.* This paragraph read *"four navigation links plus a
persistent search affordance in the header, with Settings additionally
present as a navigation link"*, which described the layout before
`058`: `Projects` reachable only through the brand link, `Today` and
`Teams` behind the reader's own username, `Inbox` an unlabelled glyph,
`Search` hidden below `sm`, and `Settings` exposed beside the five it
is not one of.

| Entry | Realisation | Responsibility |
|---|---|---|
| Me | nav link → `/today` | "What should I look at right now, about myself?" |
| Inbox | nav link → `/inbox` | "What has changed that I should know about?" |
| Projects | nav link → `/projects` | "Where is the work?" |
| Teams | nav link → `/teams` | "Who am I working with, and on what cycle?" |
| Search | nav search form, labelled *Search* → `/search` | "Take me to a specific thing." |
| Settings | **account-menu link** → `/settings` | Self-configuration. Not a primary entry in `SPEC` terms, and since `0.61.0` not in the primary row either. |

*Design note.* Search is a box rather than a link because its purpose
is to accept input immediately; routing the user to a search page first
would add a step to every lookup. **It carries a visible word as well as
the box** (`0.61.0`): a `placeholder` disappears the moment a reader
types, so it was never the label. Settings is the only route to capacity
and notification preferences, so it must be findable — but it is **not**
one of the five this section is about, and keeping it in the primary row
made the row say six things while the specification said five. It lives
in the account menu, which is where a reader looks for *their own*
settings, and the menu is labelled with the reader's name because that is
what the menu is about. **The five are labelled with words.**

### 3.3 Screen inventory

| ID | Screen | Route | Status | Requirements |
|---|---|---|---|---|
| SCR-01 | Landing / root | `/` | Implemented | `FR-AUTH-004` |
| SCR-02 | Login | `/login` | Implemented | `FR-AUTH-002` |
| SCR-03 | Register | `/register` | Implemented | `FR-AUTH-001` |
| SCR-04 | Me (personal dashboard) | `/today` | Implemented | `FR-PER-001/006/007` |
| SCR-05 | Inbox | `/inbox` | Implemented | `FR-NTF-004` |
| SCR-06 | Project list | `/projects` | Implemented | `FR-PROJ-001` |
| SCR-07 | Project create | `/projects/new` | Implemented | `FR-PROJ-001` |
| SCR-08 | Project detail | `/projects/{id}` | Implemented | `FR-PROJ-004`, `FR-HLT-005` |
| SCR-09 | Project edit | `/projects/{id}/edit` | Implemented | `FR-PROJ-001` |
| SCR-10 | Issue create | `/projects/{id}/issues/new` | Implemented | `FR-ISS-001` |
| SCR-11 | Issue detail (read) | `/projects/{id}/issues/{issue_id}` | Implemented | `FR-ISS-004/005` |
| SCR-12 | Issue edit | `/projects/{id}/issues/{issue_id}/edit` | Implemented | `FR-ISS-004` |
| SCR-13 | Sub-issue create | `…/issues/{issue_id}/sub-issues/new` | Implemented | `FR-SUB-004` |
| SCR-14 | Team list | `/teams` | Implemented | `FR-TEAM-001` |
| SCR-15 | Team create | `/teams/new` | Implemented | `FR-TEAM-001` |
| SCR-16 | Team detail | `/teams/{slug}` | Implemented | `FR-TEAM-001/005` |
| SCR-17 | Team edit | `/teams/{slug}/edit` | Implemented | `FR-TEAM-001` |
| SCR-18 | Sprint list | `/teams/{slug}/sprints` | Implemented | `FR-SPR-001` |
| SCR-19 | Sprint create | `/teams/{slug}/sprints/new` | Implemented | `FR-SPR-001` |
| SCR-20 | Sprint detail | `/teams/{slug}/sprints/{sprint_id}` | Implemented | `FR-SPR-001/003` |
| SCR-21 | Sprint edit | `/teams/{slug}/sprints/{sprint_id}/edit` | Implemented | `FR-SPR-001` |
| SCR-22 | Settings index | `/settings` | Implemented | `FR-SET-001` |
| SCR-23 | Notification preferences | `/settings/notifications` | Implemented | `FR-SET-003` |
| SCR-24 | Search results | `/search` | Implemented | `FR-SCH-001` |
| SCR-25 | Error page | (any) | Implemented | §10 |
| SCR-26 | Sprint plan | `/teams/{slug}/sprints/{sprint_id}/plan` | Implemented (0.22.0) | `FR-PLAN-001..005` |
| SCR-27 | Personal calendar | `/today/calendar` | Implemented (0.23.0) | `FR-CAL-001` |
| SCR-28 | Project calendar | `/projects/{id}/calendar` | Implemented (0.23.0) | `FR-CAL-002` |
| SCR-29 | Delete project — confirm | `/projects/{id}/delete` (GET) | Implemented (0.25.0) | RFC 010, §17.4 |
| SCR-30 | Delete issue — confirm | `…/issues/{issue_id}/delete` (GET) | Implemented (0.25.0) | RFC 010, §17.4 |
| SCR-31 | Delete sprint — confirm | `…/sprints/{sprint_id}/delete` (GET) | Implemented (0.25.0) | RFC 010, §17.4, `FR-SPR-002` |
| SCR-32 | Indicator basis — the issues behind one indicator | `/projects/{id}/health/{indicator}/basis` | Implemented (0.29.0) | RFC 008, `FR-HLT-007`, §17.2 |
| SCR-33 | Delete comment — confirm | `…/comments/{comment_id}/delete` (GET) | Implemented (0.79.0) | `RFC 034`, `FR-COM-002` |

*Renumbered at 0.24.0.* These carried provisional `SCR-P-*` identifiers while
planned. They now hold permanent ones, and the `SCR-P-*` forms are retired
rather than reused — a provisional identifier that outlives its provisional
state is a second name for one screen.

Capacity and WIP-limit management are sections within SCR-22 rather
than separate screens; their mutation endpoints are listed in §8.

**SCR-32 is one screen serving the indicators that have an issue-shaped
basis** (0.29.0, RFC 008). It lists the issues an indicator actually counted,
obtained from the computation that produced the count rather than re-derived
from a filter, so the number on SCR-08 and the list on SCR-32 **cannot**
disagree.

**The link and the route agree on one predicate**, which is the point of the
design: SCR-08 renders a basis link exactly when the indicator's basis set
exists and is non-empty, and the route answers 404 in exactly the cases where
no link would have been rendered. There is no reachable link that 404s and no
silently-working route with no link to it. `wip_compliance` is excluded
**structurally** — it returns no basis set at all, rather than being filtered
out at the link or checked for by name at the route → `NFR-PRIV-007`, §17.2.

**SCR-29 to SCR-31 are three screens serving four flows** (0.25.0, RFC 010).
The sprint interstitial covers both planned and completed sprints on one
route, and refuses an `Active` sprint outright rather than confirming it.
Each names the specific project, issue or sprint — a confirmation that says
"Are you sure?" without saying what is about to be deleted is a keystroke
collector, not a confirmation.

**They are screens, not dialogs, and that is the point.** §17.4's defect was
that the previous confirmation was a JavaScript dialog: without JavaScript
none ran and the delete proceeded. A server-rendered `GET` cannot fail that
way. The five **reversible** confirmations — leave team, remove member,
detach project, remove capacity row, silence all — keep their dialogs and
gain no screen, because each is undoable through the interface.

**SCR-33 joins them at 0.79.0, on the same shape** (`RFC 034` `§4.2`):
comment deletion is irreversible — no tombstone, no edit, `§4.1`/`§4.2`
— so it earns the server-rendered interstitial rather than the reversible
five's dialog, the same test `SCR-29` to `SCR-31` already apply.

### 3.4 Screen transition map

```
                          ┌──────────┐
                          │ SCR-01 / │
                          └────┬─────┘
                 unauthenticated│authenticated
                   ┌────────────┴────────────┐
                   ▼                         ▼
            ┌────────────┐            ┌────────────┐
            │ SCR-02     │◀──────────▶│ SCR-04     │
            │ Login      │            │ Today      │
            └─────┬──────┘            └─────┬──────┘
                  │                          │
            ┌─────▼──────┐      ┌────────────┼───────────┬──────────┐
            │ SCR-03     │      ▼            ▼           ▼          ▼
            │ Register   │  ┌────────┐  ┌────────┐  ┌────────┐ ┌────────┐
            └────────────┘  │ SCR-05 │  │ SCR-06 │  │ SCR-14 │ │ SCR-22 │
                            │ Inbox  │  │Projects│  │ Teams  │ │Settings│
                            └────────┘  └───┬────┘  └───┬────┘ └───┬────┘
                                            │           │          │
                                   ┌────────▼───┐  ┌────▼─────┐ ┌──▼──────┐
                                   │ SCR-08     │  │ SCR-16   │ │ SCR-23  │
                                   │ Project    │  │ Team     │ │ Notif.  │
                                   │ detail     │  │ detail   │ │ prefs   │
                                   └──┬───┬─────┘  └────┬─────┘ └─────────┘
                          ┌───────────┘   └──────┐      │
                          ▼                      ▼      ▼
                    ┌──────────┐          ┌──────────┐ ┌──────────┐
                    │ SCR-10   │          │ SCR-11   │ │ SCR-18   │
                    │ Issue    │─────────▶│ Issue    │ │ Sprint   │
                    │ create   │          │ detail   │ │ list     │
                    └──────────┘          └──┬────┬──┘ └────┬─────┘
                                             │    │         │
                                     ┌───────▼─┐ ┌▼───────┐ ▼
                                     │ SCR-12  │ │SCR-13  │ ┌──────────┐
                                     │ Issue   │ │Sub-iss.│ │ SCR-20   │
                                     │ edit    │ │ create │ │ Sprint   │
                                     └─────────┘ └────────┘ │ detail   │
                                                            └────┬─────┘
                                                                 │ (planned)
                                                            ┌────▼─────┐
                                                            │  SCR-26  │
                                                            │Sprint plan│
                                                            └──────────┘

  Search box (header, all screens) ──────▶ SCR-24 Search results
                                              │
                                              ├──▶ SCR-08 Project detail
                                              └──▶ SCR-11 Issue detail
```

Transition rules:

1. Any authenticated screen MUST reach any primary entry in one action
   (navigation is persistent).
2. Every detail screen MUST offer a breadcrumb path back to its parent
   and a back link → `FR-NAV-003`.
3. Creating an entity redirects to that entity's detail screen.
4. Mutating an entity redirects back to the screen the action began on,
   preserving filter and sort context → `FR-NAV-005`.
5. Unauthenticated access to a protected screen redirects to SCR-02
   with HTTP 303 → `FR-AUTH-004`.

---

## 4. URL design

### 4.1 Conventions

| Rule | Statement |
|---|---|
| Resource nesting | Paths mirror ownership: `/projects/{id}/issues/{issue_id}`. |
| Verbs as sub-paths | Mutations use a trailing verb segment: `/delete`, `/edit`, `/start`. |
| Mode as path, not query | Edit mode is `/edit`, never `?edit=1` → `FR-ISS-004`. |
| Filter and sort as query | View state is query parameters, so URLs remain shareable → `FR-NAV-005`. |
| Identifiers | Projects, issues, sprints use opaque ids; teams use human-readable slugs. |
| API namespace | JSON endpoints live under `/api/`. |

*Design note on mode-as-path.* A query parameter makes edit mode a
hidden state: refreshing, using browser-back, or opening in a new tab
all behave inconsistently. Making it a path segment means the URL fully
describes what the user is looking at.

### 4.2 HTML route table (implemented)

| Method | Route | Screen / action | Access |
|---|---|---|---|
| GET | `/` | SCR-01 landing / redirect | Any |
| GET | `/health` | Liveness probe (no UI) | Any |
| GET, POST | `/login` | SCR-02 | Anonymous |
| GET, POST | `/register` | SCR-03 | Anonymous |
| POST | `/logout` | End this account's sessions, on every device (0.71.0) | User |
| GET | `/today` | SCR-04 | Self |
| GET | `/inbox` | SCR-05 | Self |
| POST | `/inbox/mark-all-read` | Mark all read | Self |
| POST | `/inbox/{id}/read` | Mark one read | Recipient |
| POST | `/inbox/resume` | Resume notifications (0.24.0) | Self |
| POST | `/inbox/email-opt-in` | Answer the email opt-in (0.24.0) | Self |
| GET | `/today/calendar` | SCR-27 (0.23.0) | Self |
| GET | `/projects/{id}/calendar` | SCR-28 (0.23.0) | Project access |
| GET | `/projects` | SCR-06 | User |
| GET, POST | `/projects/new` | SCR-07 | User |
| GET | `/projects/{id}` | SCR-08 | Project access |
| GET | `/projects/{id}/health/{indicator}/basis` | SCR-32 — the issues behind one indicator (0.29.0). The slug parses for all six; **`wip_compliance` has no issue-shaped basis and answers 404** → §17.2 | Project access |
| GET, POST | `/projects/{id}/edit` | SCR-09 | Owner / admin |
| GET, POST | `/projects/{id}/delete` | SCR-29 (GET, 0.25.0), delete (POST); **POST requires `client_updated_at`** (0.27.0) | Owner / admin |
| GET, POST | `/projects/{id}/issues/new` | SCR-10 | Write access |
| GET, POST | `/projects/{id}/issues/{issue_id}` | SCR-11 (GET), update (POST) | Read / write |
| GET | `/projects/{id}/issues/{issue_id}/edit` | SCR-12 | Write access |
| POST | `/projects/{id}/issues/{issue_id}/status` | Status transition (edit form) | Write access |
| POST | `…/issues/{issue_id}/status/board` | Status change from the board | Write access |
| POST | `…/issues/{issue_id}/status/detail` | Status change from SCR-11 (0.25.0) | Write access |
| POST | `…/issues/{issue_id}/status/list` | Status change from SCR-08's list view (0.25.0) | Write access |
| GET, POST | `/projects/{id}/issues/{issue_id}/delete` | SCR-30 (GET, 0.25.0), delete (POST); **POST requires `client_updated_at`** (0.27.0) | Write access |
| GET, POST | `/projects/{id}/issues/{issue_id}/sub-issues/new` | SCR-13 | Write access |
| POST | `/projects/{id}/issues/{issue_id}/comments` | Post a comment (0.79.0); `is_question` checkbox marks it a question, starting `asked` (0.88.0, `RFC 050 D1`) | Write access |
| GET, POST | `/projects/{id}/issues/{issue_id}/comments/{comment_id}/delete` | SCR-33 (GET, 0.79.0), delete (POST); refuses a non-author `404`, a demoted author `403` | Write access, and the comment's own author |
| POST | `/projects/{id}/issues/{issue_id}/comments/{comment_id}/answer` | Close an asked question as answered (0.88.0, `RFC 050 D4`); refuses a non-question comment `404` | Write access, no author check — `D2` |
| POST | `/projects/{id}/issues/{issue_id}/comments/{comment_id}/withdraw` | Close an asked question as withdrawn (0.88.0, `RFC 050 D4`); same refusal as `answer` | Write access, no author check — `D2` |
| POST | `/projects/{project_id}/issues/{issue_id}/sprint` | Sprint assignment | Write access |
| GET | `/teams` | SCR-14 | User |
| GET, POST | `/teams/new` | SCR-15 | User |
| GET | `/teams/{slug}` | SCR-16 | Member |
| GET, POST | `/teams/{slug}/edit` | SCR-17 | Admin |
| POST | `/teams/{slug}/members` | Add member | Admin |
| POST | `/teams/{slug}/members/{user_id}/role` | Change role | Admin |
| POST | `/teams/{slug}/members/{user_id}/remove` | Remove member | Admin |
| POST | `/teams/{slug}/projects/{project_id}/unassign` | Detach project | Admin |
| GET | `/teams/{slug}/sprints` | SCR-18 | Member |
| GET, POST | `/teams/{slug}/sprints/new` | SCR-19 | Admin |
| GET | `/teams/{slug}/sprints/{sprint_id}` | SCR-20 | Member |
| GET, POST | `/teams/{slug}/sprints/{sprint_id}/edit` | SCR-21 | Admin |
| POST | `/teams/{slug}/sprints/{sprint_id}/start` | Begin sprint | Admin |
| POST | `/teams/{slug}/sprints/{sprint_id}/complete` | Complete sprint | Admin |
| GET, POST | `/teams/{slug}/sprints/{sprint_id}/delete` | SCR-31 (GET, 0.25.0), delete (POST); refuses an `Active` sprint | Admin |
| GET | `/teams/{slug}/sprints/{sprint_id}/plan` | SCR-26 (0.22.0) | Member, incl. `viewer` |
| POST | `/teams/{slug}/sprints/{sprint_id}/plan/add` | Move issue into sprint (0.22.0) | `admin` / `member` |
| POST | `/teams/{slug}/sprints/{sprint_id}/plan/remove` | Move issue out of sprint (0.22.0) | `admin` / `member` |
| GET | `/settings` | SCR-22 | Self |
| POST | `/settings/password` | Change password (0.72.0); re-issues this session | Self |
| POST | `/settings/wip-limit` | Set WIP limit | Self |
| POST | `/settings/capacity` | Create capacity period | Self |
| POST | `/settings/capacity/{id}` | Update capacity period | Self |
| POST | `/settings/capacity/{id}/close` | Close open-ended period | Self |
| POST | `/settings/capacity/{id}/delete` | Delete capacity period | Self |
| GET, POST | `/settings/notifications` | SCR-23 | Self |
| POST | `/settings/notifications/silence-all` | Silence all | Self |
| GET | `/search` | SCR-24 | User |
| GET | `/static/*` | Static assets | Any |

**On the four status routes.** One route per surface, not one shared route:
each surface's no-JavaScript fallback redirects to its own page, and a shared
route would have to guess which. `/status/board` predates the other two.
All four accept `client_updated_at` and answer `409` on a mismatch (§15).

**Each returns `200` with the new `updated_at`** where `/status/board`
formerly returned `204` (0.26.0). A client that applies the change in place
instead of reloading needs that value, or its next request carries a stale
`client_updated_at` and conflicts with itself.

**On the three `GET` delete rows.** The `GET` renders SCR-29 to SCR-31; the
`POST` is unchanged from before 0.25.0. A `GET` that deletes nothing and a
`POST` that deletes is the split §17.4 asked for.

**The two `POST`s narrowed at 0.27.0**, and this is the release's one
compatibility note. Both now require a `client_updated_at` form field:

| Request | Response |
|---|---|
| Form body carrying a matching `client_updated_at` | the delete proceeds |
| Form body carrying a stale value | `409` (§15) |
| Form body **omitting** the field | `400`, with a readable message |
| **No body at all** | `415`, from the extractor, **before any handler runs** |

The value is rendered as a hidden field on the confirmation screen, which is
where a caller adapting a script reads it from. The sprint delete route has
required it since before 0.25.0.

**A caller who scripted a delete against either route will find it stops
working.** That audience is probably empty — these are HTML form endpoints with
no documented contract — but §4.5 records a removed route and its reason for
the same class of reader, and a narrowed contract is the same obligation.

### 4.3 Redirect map

All redirects use **HTTP 308**, preserving the request method
→ `FR-NAV-002`.

| Legacy | Target | Introduced |
|---|---|---|
| `/me` | `/today` | Phase A |
| `/notifications` | `/inbox` | Phase A |
| `/notifications/mark-all-read` | `/inbox/mark-all-read` | Phase A |
| `/notifications/{id}/read` | `/inbox/{id}/read` | Phase A |
| `/projects/{id}/issues/{issue_id}?edit=1` | `…/{issue_id}/edit` | Phase B |

*Design note.* 301 was rejected because user agents historically
downgrade the method to GET on 301, which would silently convert a
bookmarked POST into a read. 308 has no such licence.

### 4.4 Reserved routes

| Route | Screen | Source |
|---|---|---|
| `/api/users/{user_id}/wip-limit` | API | `SPEC E.1` |
| `/api/users/{user_id}/calendar` | API | `SPEC E.1` |

*Emptied of HTML routes at 0.24.0.* The seven entries previously here all
shipped across 0.22.0–0.24.0 and moved to §4.2. One changed on the way:
RFC 003 reserved `/inbox/silence/resume`; it shipped as **`/inbox/resume`**,
matching `/inbox/mark-all-read`'s shape. The reservation is not preserved as a
redirect — a reserved route that was never live has no callers to keep.

### 4.5 Removed routes

| Route | Removed | Reason |
|---|---|---|
| POST `/settings/notifications/ack-global` | 0.24.0 | The email opt-in prompt moved to `/inbox`; the form this served no longer renders |

**No redirect, deliberately.** It was POST-only and reachable only from that
form, so nothing external can hold a link to it — §4.3's 308 rule exists for
addresses users may have bookmarked, and a POST endpoint is not one. Recorded
here rather than omitted, because a route disappearing from §4.2 with no
explanation reads as an error in this document.

---

## 5. Common elements and behaviour

### 5.1 Progressive disclosure

Secondary content is placed inside a native disclosure element,
collapsed by default → `FR-PER-007`, `NFR-A11Y-001`.

| Property | Specification |
|---|---|
| Mechanism | Native `<details>` / `<summary>`. No scripting. |
| Default state | Collapsed, unless a threshold condition applies. |
| Summary text | Describes what opening reveals, not "more". |
| Accessibility | Keyboard-operable by default; state exposed by the element. |

*Design note.* A native disclosure element was chosen over a scripted
accordion because it keeps the no-JavaScript commitment, is already
keyboard-operable, and is announced correctly by assistive technology
without extra attributes.

### 5.2 State badges and chips

| Family | Values | Presentation |
|---|---|---|
| Issue status | Open · In Progress · Done | Label + colour |
| Health state | Insufficient · Good · Watch | Label + glyph + colour → `NFR-LANG-002` |
| Trend | trending higher · stable · trending lower | Arrow glyph + text, neutral colour |
| Ownership | Personal · Team | Label |
| Sprint lifecycle | Planned · Active · Completed | Label |

Every badge MUST carry a text label. Colour is never the sole carrier
of meaning → `NFR-A11Y-004`.

**Severity ceiling.** No user-visible label may exceed `Watch`. The
words `Concern`, `danger`, and `failing` MUST NOT appear, and danger
colouring MUST NOT represent health state → `NFR-LANG-002`.
*Current implementation diverges; see §17.1.*

### 5.3 Flash and error presentation

| Kind | Carrier | Role | Persistence |
|---|---|---|---|
| Success flash | `?flash=` query parameter | `role="alert"` on the authenticated shell; **no role** on the public shell (`/login`, `/register`) | Until next navigation |
| **Session notice** | `?flash=` on `/login`, reached by 303 from any protected route | The public shell's renderer, as above | Until next navigation |
| Recoverable error | `?error=` query parameter or inline | `role="alert"` | Until corrected |
| Field validation | Inline, adjacent to field | `aria-describedby` | Until corrected |

Errors MUST preserve the user's input → `GUI §9`. A rejected form
re-renders with the submitted values intact.

*Amended 0.71.0 (`SES-001`, `RFC 024` §5).* **A fourth kind, and a
correction to the first row's `Role` column that this release's own sweep
found.** Two separate things, and the second is the older one.

**(a) The session notice is a kind of its own, which is why a row had to be
added rather than an existing one stretched.** It is not a success — nothing
the reader asked for succeeded — and it is not a recoverable error — there is
nothing to correct, no input to preserve, and no form to re-render. It states
that **a credential this reader still held has been invalidated somewhere
else**, and the only action available is to sign in again. It exists because a
bare 303 to `/login` is indistinguishable from an ordinary expiry and from
never having signed in, which would leave the reader to guess which of the
three happened (§9's new row; `RFC 024` §5 item 2). The shipped wording is:

> You were signed out because this session was ended on another device.

**Not** a §10.3 fixed text: no byte-identity test binds it, so unlike the two
footnotes there, this document quotes what ships rather than governs it. That
is stated rather than left implicit, because a quoted string nothing checks is
a string that drifts — the shape `§10.36` registers.

**(b) This row read `role="status"`, and no `?flash=` renderer has ever
carried that role.** Read at this cut rather than assumed. The authenticated
shell's flash (`components/layout.rs`'s `FlashBar`) is `role="alert"` with
`alert alert-info`. The public shell's (`components/auth.rs`'s `FlashInline`)
— the one this release now routes a security notice through — carries **no
role at all**, as `alert alert-warning`. The product's `role="status"` sites are
**eight**, counted at this cut: five JavaScript announcement regions for
in-place status changes (`#status-announcements`, `NFR-A11Y-008`, `QA-011`
§2) and three static regions stating a current value or a standing notice.
**Not one of them carries `?flash=`** — a different mechanism, a different
carrier and a different politeness.

**The document is corrected to the code, not the reverse**, and on the merits
rather than by default: a flash arrives *with* the document on a full page
load, and a live region exists to announce content **inserted** into a page
already on screen, so neither renderer is wrong about announcement. What was
wrong was the row — **one role claimed for two renderers, neither of which has
it**, through every release that shipped both. **Nothing checks this row**,
which is how it stayed wrong; the gap is recorded as unscheduled work rather
than closed with a check written at a cut.

*Design note.* Flash state travels in the URL rather than a session
cookie so that a redirect-after-post is idempotent, the resulting page
is bookmarkable without a phantom message, and private-browsing
sessions behave identically.

### 5.4 Empty states

Empty states MUST explain what the area is for and what the user could
do next, without implying that emptiness is a deficiency
→ `NFR-LANG-001`, `GUI §9`.

| Screen | Empty message intent |
|---|---|
| Project list | Explain that projects hold issues; offer creation. |
| Issue list | Explain the list will fill as work is recorded. |
| Sub-issues | Explain that breaking work down is optional and what it enables. |
| Inbox | State that nothing needs attention. No praise, no urging. |
| Health strip | State that indicators appear once there is enough activity. |

### 5.5 Focus behaviour

| Situation | Focus destination |
|---|---|
| Page load | Document start; skip link first focusable. |
| Skip link activated | `#main-content`. |
| Form validation failure | First field in error. |
| Disclosure opened | Remains on the summary element. |
| Post-action redirect | Page start; flash region announced. |

### 5.6 Keyboard operation

Every flow MUST complete with the keyboard alone → `NFR-A11Y-001`.
Interactive controls are real interactive elements — links for
navigation, buttons for actions — so that native keyboard behaviour
applies without additional handling.

The status segment on SCR-11 is deliberately non-interactive in this
release; it is a display of state, and the edit route is the mutation
path → `FR-ISS-006`.

### 5.7 Touch targets

All interactive elements MUST present at least 44 × 44 CSS pixels of
**target** area → `NFR-A11Y-007`. This applies especially to status badges
in lists, disclosure toggles, and inbox rows.

*Amended at 0.30.0 by `DEC-049` (RFC 012).* Two clauses were implicit and are
now explicit, because their absence is what left this section unenforceable:

- **Target ≠ visible bounds.** The target is the area that responds to a pointer
  or touch. A control may satisfy this by **expanded hit area** rather than by
  growing. Three controls in the product satisfy it by growing
  (`confirmation.rs:53`/`:58`, `issues.rs:825`, all `min-h-11 min-w-11` over a
  small size class); both mechanisms conform, and which one a surface takes is a
  layout decision with no accessibility consequence.
- **Targets MUST NOT overlap.** Expanding two adjacent controls into each other
  produces a region where a tap resolves to whichever element is stacked above —
  **worse than the small target it replaced**, because it is wrong rather than
  merely difficult. A size floor without this clause manufactures the defect it
  was adopted to prevent.

**Status at 0.31.0: conforming for class-carrying controls. Amended 2026-09-08
(`DEC-050`).** All 139 such controls reach a 44 px target and
`touch_target_scan` enforces it with no exception list.

**Amended again, 0.51.0 (`DEC-049` as amended by `DOC-005 §3.1`) — the
clause 4 presumption is withdrawn.** `DEC-049` presumed a `Grow` cluster
inside a positive-`gap` container needs no further verification against
clause (2) (adjacency) "at any gap value" — it said nothing about
clause (1)'s own target shape, and the round that first rendered the
product's pictures rather than only its markup found a `Grow`'d plain-text
element's label sitting at the top of its 44 px box, not centred, inside
that same `gap` row. **One mechanism cannot serve both the controls
`Grow` already fit and a bare label needing its own centring without
breaking a third shape that was already correct** — a `Grow`'d link or
button already made a flex container by its own other classes (`btn`,
`badge`, an explicit `flex`) would have its own layout flipped by a
blanket fix, since the vendored stylesheet resolves a later `inline-flex`
rule over an earlier `flex` one regardless of class order on the element.
`components::grow_text` is the second mechanism: the touch target plus
`inline-flex items-center`, for a plain text element only. `Grow` keeps
its original meaning.

**The "unassessed, not passing" limit has been measured and removed.** It was
not narrow: an account menu on every page, `<summary>` disclosure toggles at
16 px — which this very section names — breadcrumbs, and the indicator basis
links. The rule now covers **every** interactive element, with **one declared
exception**: a link inside a block of running text, marked as such in the markup.
Across ten pages exactly one control qualified.

**Target still means target, not visible size** — these reach 44 px by padding
the interactive row, not by enlarging type. See `§17.7`.

### 5.8 Behaviour without JavaScript

| Feature | With script | Without script |
|---|---|---|
| Search | Type-ahead dropdown (`search.js`) | Form submit to `/search` |
| Kanban board | Drag a card between columns (`board.js`) | Per-card status buttons that post and reload |
| Status change, all three surfaces | Applied in place, 5-second undo (`dm.js`, `board.js`) | Form posts, page reloads at the new status |
| Destructive deletes (4) | Identical — a server-rendered confirm screen | Identical |
| Reversible confirmations (5) | `confirm()` dialog | No dialog; the action proceeds and is undoable |
| All other forms | Identical | Identical |
| All navigation | Identical | Identical |

No flow depends on scripting.

**That sentence was false for four releases and is true again from 0.25.0.**
Destructive deletes confirmed through `onsubmit="return confirm(…)"`. Without
JavaScript the handler never ran and the delete proceeded **unconfirmed** —
the no-script path was not degraded, it was more dangerous. See §17.4.

**The ordering rule, and where it now shows.** `DEC-021` permits JavaScript
only as an enhancement over a working no-JavaScript path, and requires that
path to ship **first**. 0.25.0 shipped the status control as plain forms on
the issue list and issue detail; 0.26.0 layered the in-place update over it.
So the row above is not a fallback retro-fitted to an enhancement — it is the
thing that shipped, with the enhancement added a release later.

**Where the fallback stops.** Falling back to a native form submit is correct
**before** the server has applied the change and wrong after: re-submitting an
applied change would send it twice. Past the point where the response confirms
the change landed, a client-side failure is announced rather than retried.

**What the automated suite does and does not cover here.** The right-hand
column is tested — the harness drives HTTP and every no-script path is
asserted. The left-hand column is not: `dm.js`, `board.js` and `search.js` are
never executed by any test. Recorded in the requirements baseline as `§10.15`.
The mitigation is the structure of this table rather than a test: a total
failure of those files degrades to the tested column.

---

### 5.9 List order

**Every list-bearing screen states the order it presents its items in.** Added
at 0.38.0; see `§17.9` for why it was absent and what that cost.

Stated **once here** rather than repeated per screen, because the four defects
`§10.29` records all came from an order being expressed in more than one place
or in none.

| Surface | Order | Obligation |
|---|---|---|
| Issue list (`SCR-08`), default | **Newest first.** No status grouping | The board is the status-grouped view; a second grouping rule on the list would be redundant, and `status` is TEXT so ordering by it was alphabetical |
| Issue list, explicit sort | `priority` (urgent → low), `created`, `updated` | Severity comes from `Priority::severity_rank`, never from the stored string. Ties keep the default order |
| Board columns (`SCR-08`) | Columns **Open, In progress, Done**; within a column, **newest first** | Column order is the lifecycle, from `IssueStatus::all()`, never from SQL |
| Sprint issue list (`SCR-20`, and the plan's sprint column) | **Open, In progress, Done**; within each, **assignment order, oldest first** | Grouped, unlike the issue list, because a sprint has no board beside it and *what is left* is the question the screen answers. Status order comes from `IssueStatus::lifecycle_rank` |
| Sprint-plan backlog | **Project name, then severity urgent → low, then newest first** | |
| Inbox (`SCR-05`) | **Newest first** | |
| Project list (`SCR-06`), search results | **Most recently updated first** | |
| Sub-issues (`SCR-11`) | **Creation order, oldest first** | The order they were defined in |
| Capacity history (`SCR-22`) | **Oldest first** | |

**Two obligations that apply to all of them.**

1. **An order must be total.** Every ordering above resolves ties to a single
   arrangement — timestamps carry a `rowid` tiebreak in the matching direction,
   because the stored resolution is one second and a burst would otherwise be
   arranged by whatever the query plan happened to do.
2. **An order must not be carried by a value's spelling.** Severity and
   lifecycle are ranks, expressed once each in `peisear-core`. Ordering a TEXT
   column and relying on its alphabetical order is what `§10.29` records.

### 5.10 Section order on a screen

**A screen's first content is the reader's own work. Analysis about that
work is one line until the reader asks for it.** Added at 0.62.0, from
unit three of the accessibility sequence the owner set on 2026-11-04 —
*"one by one with time we need: App base layout(s), user workflows, and
each view."*

Stated **once here**, for the same reason `§5.9` gives: the defects this
rule exists for came from an order expressed in more than one place or in
none. A requirements entry (`FR-NAV-006`) cites this section rather than
restating it.

**What this governs**, and what it measured before it was written — every
figure from the shipped build, at 1280 × 900 and 390 × 844:

| Surface | First content | Collapsed to one line by default | Pinned by |
|---|---|---|---|
| Project board and list (`SCR-08`) | the board's first column, the list's first row | **Project health** — the headline is the highest-precedence non-Good indicator's own sentence, or one neutral line | `health_block_is_collapsed_by_default` |
| Project board and list (`SCR-08`) | as above | **Workload** — one static line, because this strip has no per-slot sentence to choose from and a derived one would either count people over capacity (a score by another name) or name a person (`NFR-PRIV-002`) | `workload_strip_is_collapsed_by_default` |
| Me (`SCR-04`) | the reader's own load | **rhythm** always; **sustainability** self-expands only at a watch threshold | `FR-PER-007`, `today_folds_rhythm_panel_by_default` |
| Issue detail (`SCR-11`) | its own `<h1>`, a quarter of a screen down at both widths | **nothing — the screen holds no disclosure at all**, measured 2026-11-11 | — |

**Four obligations.**

1. **The one visible line is a sentence, never a score.** `FR-HLT-008`
   forbids a single aggregate as the headline representation of project
   health; a collapsed summary showing the composite would be that
   under another name.
2. **At most one callout, by strict precedence, and none manufactured in
   a healthy state.** This is `FR-PER-006`'s discipline, already written
   for `SCR-04` and now applied to the project screens: *a manufactured
   callout in a healthy state is noise that trains the user to ignore
   the slot.*
3. **Collapse, not relocation.** Moving a block below the work would
   make a reader who wants it scroll past everything. One line at the
   top is findable and costs nothing.
4. **The collapsed height does not move with the data.** Measured at a
   constant **44 px** for both project-screen blocks, across two
   fixtures and both widths, against 536–913 px (health) and 126–160 px
   (workload) when open. The state is **not persisted**: a reader who
   expanded a block once and forgot should not have the collapse
   silently restored.

**What this does not govern.** Ten other `<details>` elements across the
product are neither governed here nor guarded. They are a set, and a set
is decided once, deliberately — not absorbed into this rule because the
shape happens to match.

## 6. Screen specifications

Each screen is specified as: purpose · entry points · access · layout ·
elements · states · actions · messages · privacy · accessibility.

---

### SCR-02 · Login

**Purpose.** Authenticate an existing account holder.
**Entry.** SCR-01 when unauthenticated; any protected route (303
redirect); **any protected route when the credential this reader still
holds was issued under an ended session** (303 carrying §5.3's session
notice — `§9`, added 0.71.0); link from SCR-03.
**Access.** Anonymous.

**Layout.**

```
┌────────────────────────────────┐
│  Sign in                       │
│  ┌──────────────────────────┐  │
│  │ Email        [_________] │  │
│  │ Password     [_________] │  │
│  │            [ Sign in ]   │  │
│  └──────────────────────────┘  │
│  Need an account? Register     │
└────────────────────────────────┘
```

**Elements.**

| Element | Type | Obligation |
|---|---|---|
| Email | `input[type=email]` | Required; explicit `<label>`, not placeholder-only. |
| Password | `input[type=password]` | Required. |
| Submit | `button[type=submit]` | Primary action. |
| Register link | `<a>` | To SCR-03. |

**States.** Default · validation error · authentication failure ·
**signed out elsewhere** (0.71.0).

**Messages.** Authentication failure MUST NOT disclose which field was
wrong → `FR-AUTH-002`. A single neutral message covers both cases.

*Amended 0.71.0 (`SES-001`).* **A fourth state, and the first one this
screen reaches without the reader having done anything on it.** The other
three are consequences of what the reader just typed or just tried; this one
is a consequence of an action taken on another device, possibly minutes
earlier. It renders as §5.3's session notice above the form, and the form
itself is in its default state — **no field is pre-filled**, including the
email address, because this screen cannot know the reader is the same person
who was signed out. The notice says what happened; it does not name an
account, which would disclose one to whoever is holding the browser now.

**Accessibility.** Labels associated with inputs; error linked by
`aria-describedby`; submit reachable by keyboard.

---

### SCR-03 · Register

**Purpose.** Create an account.
**Access.** Anonymous.

**Elements.** Email (required) · display name (required) · password
(required, minimum 8 characters) · submit · link to SCR-02.

**Validation.** → §8. Password length is enforced server-side and
stated up front, not only on failure.

**Post-condition.** Successful registration establishes a session and
redirects to SCR-04.

**Design note.** The email opt-in prompt is deliberately **not** shown
here. It appears after the user's first notification, so the decision
is made with knowledge of what a notification looks like
→ `FR-NTF-007`. *Planned; RFC 003.*

---

### SCR-04 · Today (personal dashboard)

**Purpose.** Answer, for the signed-in user only: *is my current
workload sustainable, and is there anything I should look at first?*
**Entry.** Navigation; post-login redirect; `/me` (308).
**Access.** Self only. No parameterised form of this screen exists;
there is no route by which one user requests another's dashboard
→ `NFR-PRIV-001`.

**Layout.**

```
┌──────────────────────────────────────────────────────┐
│ My dashboard                                         │
│ Personal metrics for {name}. Visible only to you.    │
├──────────────────────────────────────────────────────┤
│ ┌── what to read first (0 or 1) ──────────────────┐  │
│ │ {title}                                         │  │
│ │ {one supporting sentence}                       │  │
│ └─────────────────────────────────────────────────┘  │
├──────────────────────────────────────────────────────┤
│ RIGHT NOW                            (always open)   │
│   WIP  [3 / 5]      Load  [12 pt]                    │
├──────────────────────────────────────────────────────┤
│ ▸ Rhythm                            (collapsed)      │
│     Throughput · Long-stale · Pace                   │
├──────────────────────────────────────────────────────┤
│ ▸ Sustainability                (opens on signal)    │
│     Overload streak · Stalled · Drift · Switching    │
├──────────────────────────────────────────────────────┤
│ ▸ What do these mean?               (collapsed)      │
└──────────────────────────────────────────────────────┘
```

**Panel obligations.**

| Panel | Default | Rationale |
|---|---|---|
| What to read first | Rendered only when a condition matches | At most one; none when nothing applies → `FR-PER-006` |
| Right now | Always visible | Most actionable, smallest surface → `FR-PER-007` |
| Rhythm | Collapsed | Reference material, not first-glance |
| Sustainability | Self-opening at watch threshold | Surfaces itself precisely when relevant |
| What do these mean? | Collapsed | Explanation on demand |

**Callout precedence.** Exactly one, chosen in strict order:

1. Sustained burnout signal (overload streak or stalled assignment at
   or beyond its watch threshold).
2. WIP strictly greater than the effective limit.
3. One or more long-stale assigned issues.
4. Otherwise: **no callout is rendered.**

*Design note.* Two callouts compete for the same attention and dilute
each other; a callout manufactured for a healthy state teaches the user
that the slot is noise. Silence in the healthy case is what makes the
slot trustworthy in the unhealthy one.

**Privacy.** The subtitle states "Visible only to you." No aggregate
across users appears anywhere on this screen.

**Accessibility.** Callout is `role="note"` with an accessible name;
panels are native disclosures; every metric carries a text label
alongside its badge.

---

### SCR-05 · Inbox

**Purpose.** Present notifications addressed to the signed-in user.
**Access.** Self only; individual notification actions are restricted
to the recipient → `FR-NTF-009`.

**Layout.**

```
┌──────────────────────────────────────────────────────┐
│ Inbox                            [ Mark all read ]   │  ← hidden when nothing unread
├──────────────────────────────────────────────────────┤
│ ┌ Notifications are silenced.   [ Resume ] ┐         │  ← 0.24.0, shown only while silenced
│ └──────────────────────────────────────────┘         │
├──────────────────────────────────────────────────────┤
│ ● {kind}   {factual body}                {relative}  │
│ ○ {kind}   {factual body}                {relative}  │
└──────────────────────────────────────────────────────┘
```

**Elements.**

| Element | Status | Notes |
|---|---|---|
| Notification row | Implemented | Unread marked by glyph + text, not colour alone |
| Mark one read | Implemented | POST, recipient only |
| Mark all read | Implemented | Hidden when nothing unread → `FR-NTF-005` |
| Silence-resume banner | Implemented (0.24.0) | Shown only while silenced → `FR-NTF-006` |
| Email opt-in prompt | Implemented (0.24.0) | After first notification → `FR-NTF-007` |

*Corrected 2026-12-31 (0.88.0).* All three rows above read **Planned (RFC
003)**, and the two diagram annotations read **← planned**, while all three
controls ship: `POST /inbox/mark-all-read` and `POST /inbox/resume` are routed
at `app.rs:60` and `:65`, the banner and the opt-in prompt landed with
`INBOX-001` at **0.24.0**, and each is pinned by a named acceptance test. The
register had already been corrected — `FR-NTF-005` and `FR-NTF-006` were moved
from *Specified (RFC 003)* to **Met** by `REQ-001` at **0.40.0**, and
`FR-NTF-007` has read *Implemented (0.24.0)* since it shipped — so **the same
claim was repaired in one half of the source of truth and left standing in the
other for 48 releases.** `Mark all read` is dated no further than
*Implemented*: its route has existed since 0.17.0, but the release that first
satisfied the hidden-when-nothing-unread limb was not established here and is
not asserted. Found by a cross-document status comparison, not by reading; the
check that would have caught it does not exist yet.

**Messages.** Notification bodies are factual descriptions. Severity is
limited to Info and Watch → `FR-NTF-003`.

**Design note on the resume banner.** The setting to un-silence already
exists under notification preferences, but a user who silenced
notifications weeks ago is unlikely to remember where that lives. The
banner puts the reversal where the consequence is felt.

---

### SCR-06 · Project list

**Purpose.** Enumerate accessible projects and provide entry to each.
**Access.** Projects the user owns or that belong to their teams.

**Elements.** Ownership filter (all / personal / team) · project rows
(name, ownership badge, compact health, issue count, updated) · create
action.

**States.** Populated · empty (supportive message + creation
affordance).

---

### SCR-08 · Project detail

**Purpose.** Support one judgement: *what is the state of this project,
and what should I open next?* → `FR-PROJ-004`.

**Layout.**

```
┌──────────────────────────────────────────────────────┐
│ Projects › {project}                                 │
│ {project name}     [Personal|Team]        [ Edit ]   │
├──────────────────────────────────────────────────────┤
│ HEALTH                                               │
│   [Score badge] {summary sentence}   [trend]         │  ← see §17.1
│   ▸ Indicators                                       │
│       • {plain-language explanation}                 │
│       • {plain-language explanation}                 │
│       [chip] [chip] [chip] [chip] [chip] [chip]      │
├──────────────────────────────────────────────────────┤
│ ISSUES        [filter] [sort]        [ New issue ]   │
│   ○ {title}         {status} {priority} {assignee}   │
│   ○ {title}         {status} {priority} {assignee}   │
└──────────────────────────────────────────────────────┘
```

**Health section obligations.**

| Element | Obligation |
|---|---|
| Indicator set | Six indicators covering completion trend, staleness, activity, concentration, long-stale work, WIP compliance → `FR-HLT-001` |
| Explanations | One plain-language sentence per non-healthy indicator; none for healthy or insufficient → `FR-HLT-005` |
| Explanation tone | Descriptive only; no evaluation, no directive → `FR-HLT-006` |
| Trend | Direction only, neutral colour → `FR-HLT-004` |
| Composite | Equal weight beside the individual indicators; no headline score → `FR-HLT-008` *(diverges; §17.1)* |
| Basis link | Route from each indicator to the issues it counted, plus its threshold stated inline → `FR-HLT-007`. **Five of six indicators; `wip_compliance` is excepted** and offers no link, because its basis is one person's assignment load → `NFR-PRIV-007`. **History is deferred** for the same reason → §17.2 |

**Issue list obligations.**

- Only top-level issues appear → `FR-SUB-006`.
- Filter and sort persist across navigation and are reflected in the
  URL → `FR-NAV-005`.
- The issue list remains the visually dominant region; analysis must
  not crowd it → `GUI §9`.

---

### SCR-11 · Issue detail (read mode)

**Purpose.** Present one issue for reading and provide routes to act on
it. This screen never mutates.

**Layout.**

```
┌──────────────────────────────────────────────────────┐
│ Projects › {project} › {issue}                       │
│  ── or, for a sub-issue ──                           │
│ Projects › {project} › {parent} › {sub-issue}        │
├──────────────────────────────────────────────────────┤
│ {issue title}                    [ Edit ] [ Delete ] │
│                                                      │
│ ┌ Open ┬ In Progress ┬ Done ┐   ← display only       │
│ └──────┴─────────────┴──────┘                        │
│                                                      │
│ {priority} {effort} {assignee} · created · updated   │
├──────────────────────────────────────────────────────┤
│ {description}                                        │
├──────────────────────────────────────────────────────┤
│ SUB-ISSUES                    [ + Add sub-issue ]    │  ← top-level only
│   {status} {title}                                   │
│   {status} {title}                                   │
├──────────────────────────────────────────────────────┤
│ SPRINT   [ select ▾ ]  [ Save ]                      │  ← top-level, team only
├──────────────────────────────────────────────────────┤
│ CONVERSATION                                         │  ← 0.79.0, RFC 034
│   {author} {instant}         [ Question ]            │  ← badge, 0.88.0, if asked
│   {body}      [ Delete ] [ Answer ] [ Withdraw ]     │  ← Delete: author. Answer/Withdraw: write access, while asked
│   [ textarea ]                                       │  ← write access, not editing
│   [ ] Ask this as a question            [ Comment ]  │  ← 0.88.0, unchecked by default
└──────────────────────────────────────────────────────┘
```

**Status segment.**

| Property | Specification |
|---|---|
| Content | All three statuses, always all shown |
| Active state | `aria-pressed="true"` on exactly one segment |
| Interaction | **None.** Display only in this release → `FR-ISS-006` |
| Mutation route | The Edit action → SCR-12 |
| Grouping | `role="group"` with an accessible name |

*Design note.* Showing all three statuses rather than only the current
one lets the reader see the whole lifecycle and where this issue sits
in it. The affordance is deliberately inert until the
direct-manipulation phase; shipping the layout early lets it settle
without promising an interaction that does not yet exist.

**Sub-issues section.**

| Condition | Presentation |
|---|---|
| Top-level, has children | Listed with status badge and link |
| Top-level, no children | Explanatory text plus add action |
| Is itself a sub-issue | **Section absent entirely** → `FR-SUB-001` |

**Sprint section.**

| Condition | Presentation |
|---|---|
| Top-level issue in a team project | Sprint selector with save |
| Sub-issue | **Selector absent.** Sprint follows the parent → `FR-SUB-007` |
| Personal project | Absent; sprints are a team feature → `FR-PROJ-002` |

*Design note.* Offering a sprint selector on a sub-issue would imply an
independence it does not have. The parent's sprint governs; changing it
there propagates.

**Breadcrumb.** A sub-issue's trail includes its parent as a link
→ `FR-NAV-004`.

**Privacy.** No personal sustainability data appears here, including
for the assignee.

**Conversation section** (0.79.0, series `079`, `RFC 034`; `FR-COM-001`,
`FR-COM-002`).

| Condition | Presentation |
|---|---|
| Has comments | Listed oldest first, each with author, instant, body |
| No comments | Explanatory text, no comments listed |
| Read access only (no write access) | List renders; the comment form is **absent** — reading needs only read access, by delegation (`FR-COM-001`), the write form does not |
| Write access, read mode | List, then the comment form |
| Write access, edit mode (`SCR-12`) | List; **the comment form is absent** — no write form sits beside the edit form, by the same reasoning `§7.4`'s own form contract states for every other write control on this screen |
| A comment authored by the current user, author still has write access | That comment's own row carries a `Delete` action → `SCR-33` |
| A comment authored by another user, or by a now-demoted former author | No `Delete` action on that row |
| Write access, read mode, not editing | The comment form carries an *Ask this as a question* checkbox (`is_question`), unchecked by default |
| A comment is marked a question | Its row carries a badge — **Question**, **Answered**, or **Withdrawn**, never *closed* — `§10.2` |
| A comment's question state is `asked`, and the viewer has write access | That row also carries `Answer` and `Withdraw` actions, regardless of who asked it — `D2`: whoever may modify the issue may close any question on it, not the asker alone |
| A comment's question state is `answered` or `withdrawn`, or it is a plain comment | No `Answer`/`Withdraw` action on that row |

**Question state** (0.88.0, series `091`, `RFC 050`; `FR-COM-003`, `FR-COM-004`).
One sentence inside the conversation, not the conversation's own closedness
— `D5` — so it renders independently of the issue's own status: an asked
question on a `done` issue still carries its badge and actions, and an
answered question on an `open` issue advances nothing about the issue.
Closing is always an explicit `Answer`/`Withdraw` action; no plain comment
ever changes another comment's question state.

*Design note.* The removal control is gated on two conditions, not one:
authorship, and current write access to the project. A control shown
on write access alone would offer a demoted author (a team member
removed to `Viewer` after commenting) a link the route refuses — a
control that refuses is worse than no control, the same reasoning
`§13`'s own touch-target and `§17` gap entries apply elsewhere on this
screen.

**No tombstone, no "deleted by" marker.** A removed comment is gone
from this list entirely, not replaced with a placeholder — `RFC 034`
`§4.2`. No edit control exists on this screen or any other: comments
are not editable (`§4.1`).

---

### SCR-12 · Issue edit

**Purpose.** Modify one issue.
**Access.** Write access to the project.

**Elements.** Title · description · status (select) · priority ·
effort · assignee · concurrency token (hidden) · save · cancel.

**Concurrency.** The form carries the value the client observed when
rendering. On submit the server compares it; a mismatch is rejected
with a conflict response rather than silently overwriting
→ `NFR-CONC-001`, §11.

**Design note.** The status control here is a select, not the segment
from SCR-11. The segment is a read affordance; converting it into the
edit control would blur the read/write separation the URL split
establishes → `FR-ISS-006`.

---

### SCR-13 · Sub-issue create

**Purpose.** Create a child issue under a parent.
**Access.** Write access; the parent MUST be top-level.

**Elements.** Title · description · status · priority · effort ·
assignee · submit · cancel (returns to parent).

**Deliberate omission.** No sprint selector. The sub-issue inherits its
parent's sprint → `FR-SUB-007`.

**Guard.** Requesting this screen for a parent that is itself a
sub-issue is refused with a validation message explaining the
one-level rule and suggesting a sibling instead → `FR-SUB-001`.

**Post-condition.** Redirects to the **parent's** detail screen, so the
user sees the new child in place.

**Explanatory copy.** "This sub-issue follows its parent's sprint. You
can give it its own assignee, status, priority, and effort." — states
both the constraint and the freedom.

---

### SCR-16 · Team detail

**Purpose.** Show membership, team projects, and sprint entry.
**Access.** Members only. Non-members MUST NOT learn whether the team
exists → `FR-TEAM-004`.

**Sections.** Header (name, own role, edit if admin) · members (table;
invite and role controls for admins) · team projects · sprints link ·
**privacy footnote**.

**Privacy footnote (fixed text, MUST appear).**

> Project trends and workload distribution are visible to all members.
> Personal sustainability data (burnout panel, /today) is visible only
> to the individual concerned. Admin is a management role, not an
> oversight role.

→ `FR-TEAM-005`. This wording is normative and MUST NOT be paraphrased.

---

### SCR-20 · Sprint detail

**Purpose.** Show one sprint's scope, progress, and lifecycle controls.

**Lifecycle controls.** `planned` → **Start**; `active` → **Complete**;
`completed` → **Reopen sprint** (0.39.0, `DEC-053`), beside Delete. All three
are plain forms carrying the sprint's lock value, administrator only, and
**none has a confirmation interstitial** — each is reversible by its
counterpart, which is `RFC 010`'s rule rather than an exception to it.

**A completed sprint's two halves are labelled** (0.39.0, `DEC-054`):
*Summary at completion* over the captured figures, *Issues in this sprint now*
over the live list. **They disagree by design** — an issue carried out of a
completed sprint leaves the list while the captured figures still count it —
and the headings exist so that reads as two statements rather than as a
contradiction. Neither heading appears on a sprint that is not completed.

**Sections.** Header (name, lifecycle badge, admin actions) · summary
(committed, completed, in flight, carried over) · burndown · issue
list.

**Chart rules.**

| Rule | Rationale |
|---|---|
| No ideal line | An ideal line converts a plan into a standard to fall short of |
| No prediction line | Prediction becomes an expectation |
| No completion-rate emphasis | → `NFR-LANG-001` |
| Caption states what the chart does *and does not* show | → `FR-HLT-007` family |
| Tabular equivalent | Both charts carry a data table and a textual summary (0.29.0) → `NFR-A11Y-003`. The summary **inherits `NFR-PRIV-007`'s suppression** rather than restating it: where the chart is suppressed, the table and summary are absent too, not populated from the same data by another path |

**Vocabulary.** Unfinished work is "carried over" — a factual
description, never shortfall → `FR-SPR-003`.

**Lifecycle.** Transitions occur only by explicit administrator action
→ `FR-ISS-007`, `FR-SPR-001`. Completed sprints preserve their
historical values.

**Issue list.** Top-level issues only, so each unit of work is counted
once → `FR-SUB-008`.

---

### SCR-22 · Settings

**Purpose.** Self-configuration. Every value here belongs to the
signed-in user and is visible to nobody else → `FR-SET-001`.

**Sections.**

| Section | Contents |
|---|---|
| Profile | Display name, email |
| Change password (0.72.0) | Current password, new password, confirmation; states its own sign-out scope before the control is used |
| WIP limit | Personal concurrent-work limit; default and effect explained |
| Capacity | Period rows: points, optional start and end, note; add / edit / close / delete |
| Notifications | Link to SCR-23 |

**Changing the password (0.72.0).** Placed **second, immediately after
Profile** — identity beside identity — rather than last: `§5.10` governs
destructive confirmations and does not reach this screen, so the ordering
is a design choice and is recorded as one. The current password is asked
and verified before the new one is accepted → `FR-AUTH-006`. **The screen
states the scope before the control is used, not after**: changing the
password signs the account out of every *other* device and keeps this one.
On success the user stays on this screen with a flash saying so, and the
response **re-issues this session's own credential** — `§4.2`'s `/logout`
row is the all-or-nothing counterpart, and this is the half that keeps the
browser you are using. Three rejections are stated in text, each naming
its own cause: a wrong current password, a confirmation that does not
match, and a new password below the length `FR-AUTH-001` sets for
registration. **Naming the wrong field is deliberate here and departs from
`§9`'s sign-in neutrality**: `FR-AUTH-002`'s neutral framing exists to
defeat account enumeration at sign-in, and on an authenticated screen
there is no account to enumerate.

**Capacity rules.** Periods MUST NOT overlap; a rejected submission
explains the overlap in text, not only visually. Open-ended periods can
be closed on a chosen date rather than deleted, preserving history.

**Concurrency.** Capacity mutations carry a concurrency token
→ `NFR-CONC-001`.

---

### SCR-24 · Search results

**Purpose.** Locate a project or open issue by name.
**Access.** Results restricted to the user's accessible scope
→ `FR-SCH-002`.

**Behaviour.** Blank query renders guidance rather than an error.
Results group projects and issues. Completed issues are excluded from
type-ahead but appear in full results → `FR-SCH-003`.

**Planned.** Sub-issue results should show parent context
→ `FR-SUB-010` (RFC 003).

---

### SCR-26 · Sprint plan (0.22.0)

**Purpose.** Assign many issues to a sprint in one session
→ `FR-PLAN-001`.

```
┌───────────────────────────┬──────────────────────────┐
│ BACKLOG                   │ SPRINT ITEMS             │
│ [project▾][priority▾][…]  │ committed: 24 pt         │
│                           │ capacity hint: ~30       │
│ {title}  5pt  [→ Sprint]  │ {title}  8pt [← Backlog] │
│ {title}  3pt  [→ Sprint]  │ {title}  5pt [← Backlog] │
└───────────────────────────┴──────────────────────────┘
```

Obligations: button-driven moves, **and since 0.35.0 a drag beside them**
→ `FR-PLAN-002`, whose two halves are now both shipped; filters in
the URL → `FR-PLAN-003`; capacity hint advisory only → `FR-PLAN-004`;
team-scoped backlog → `FR-PLAN-005`; top-level issues only
→ `FR-SUB-006`; completed sprints render read-only → `FR-SPR-004`.

---

### SCR-27 / SCR-28 · Calendar (0.23.0)

**Purpose.** Place issues on a time axis — personal axis for one's own
assigned work, project axis for a project's work → `FR-CAL-001/002`.

| Property | Personal axis | Project axis |
|---|---|---|
| Content | Own assigned issues, all projects | Project's top-level issues |
| Sprint band | Absent | Active sprints overlapping the window |
| Privacy footnote | "Private to you" | Fixed calendar note → `FR-CAL-008` |
| Views | Day · week · month, in the URL | Same |

**Prohibitions (normative).** No occupancy rate, no week-over-week
comparison, no free-hours total, no derived efficiency figure of any
kind → `FR-CAL-007`. Crowding MAY be indicated quietly; emptiness MUST
NOT be marked at all → `FR-CAL-005`.

**Direct manipulation (0.36.0).** On the **day view only**, a block may be
dragged to reschedule the appointment: both planned timestamps move by one
delta, so the duration — and therefore the block's height — is unchanged. It
moves, it does not resize. The week and month views are unchanged, and the
calendar carries **no on-page control** for this: the plain path is the issue's
own edit form, which is also the path on a phone, since drag-and-drop does not
fire for touch (RFC 004 cross-cutting requirement 10).

**Permanent exclusion.** No team-axis calendar exists or will
→ `FR-CAL-006`.

*Design note.* The asymmetry between crowding and emptiness is the
design. Flagging a full day helps someone notice over-commitment.
Flagging an empty day tells them their time is being audited — which is
the oversight posture the product refuses.

---

## 7. Form contracts

| Form | Route | Method | Required | Validation | Success |
|---|---|---|---|---|---|
| Login | `/login` | POST | email, password | Valid email; password present | → SCR-04 |
| Register | `/register` | POST | email, display name, password | Password ≥ 8 | → SCR-04 |
| Project create | `/projects/new` | POST | name | Name present; team eligibility | → SCR-08 |
| Project edit | `/projects/{id}/edit` | POST | name, token | Edit permission | → SCR-08 |
| Issue create | `…/issues/new` | POST | title | Title 1–200; description ≤ 10 000 | → SCR-11 |
| Issue edit | `…/issues/{iid}` | POST | title, token | As create; concurrency | → SCR-11 |
| Issue status | `…/issues/{iid}/status` | POST | status, token | One of open / in_progress / done | Event appended; refresh |
| Sub-issue create | `…/sub-issues/new` | POST | title | As create; parent must be top-level | → parent SCR-11 |
| Sprint assignment | `…/issues/{iid}/sprint` | POST | sprint_id (optional) | Completed sprint rejected; sub-issue rejected | Refresh SCR-11 |
| Change password (0.72.0) | `/settings/password` | POST | current, new, confirmation | Current verified; new ≥ 8; confirmation matches | Refresh SCR-22; every other session ends, this one re-issued |
| Capacity create | `/settings/capacity` | POST | points, dates | No overlap; valid range | Refresh SCR-22 |
| Capacity edit | `/settings/capacity/{id}` | POST | points, token | As create; concurrency | Refresh SCR-22 |
| Capacity close | `…/{id}/close` | POST | date, token | Date required | Refresh SCR-22 |
| WIP limit | `/settings/wip-limit` | POST | limit | Positive integer | Refresh SCR-22 |
| Team create | `/teams/new` | POST | name | Slug collision handled | → SCR-16 |
| Member add | `/teams/{slug}/members` | POST | email, role | Existing user; valid role | Refresh SCR-16 |
| Role change | `…/members/{uid}/role` | POST | role | Last-admin guard | Refresh SCR-16 |
| Sprint create | `/teams/{slug}/sprints/new` | POST | name, start | Valid range | → SCR-20 |
| Sprint start | `…/{sid}/start` | POST | token | Only one active per team | Becomes active |
| Sprint complete | `…/{sid}/complete` | POST | token | Must be active | Becomes completed |
| Mark read | `/inbox/{id}/read` | POST | — | Recipient only | Row becomes read |
| Notification prefs | `/settings/notifications` | POST | preferences | Valid channel and severity | Refresh SCR-23 |

**Universal form rules.**

1. Mutations of owned entities carry a concurrency token; omission is
   rejected → `NFR-CONC-005`.
2. Rejected submissions re-render with input preserved.
3. Validation messages are factual and non-directive → `NFR-LANG-001`.
4. Destructive actions require confirmation.
5. Successful mutation redirects rather than re-rendering, so refresh
   does not resubmit.

---

## 8. External API design

### 8.1 Conventions

| Property | Specification |
|---|---|
| Namespace | `/api/` |
| Format | JSON request and response |
| Methods | GET only in this release (read-only) |
| Authentication | Session cookie, as for HTML |
| Unauthenticated | `401` with JSON body — never an HTML redirect → `FR-AUTH-005` |
| Cross-user | `403`, including for administrators and for non-existent targets → `FR-API-003` |
| Field naming | snake_case; stable machine-readable codes → `FR-API-004` |
| Shape stability | Response types are defined independently of internal types → `FR-API-005` |

*Design note on 401 versus redirect.* A JSON client receiving an HTML
login page cannot parse it and cannot distinguish authentication
failure from corruption. Separating the two error surfaces is what
makes the API usable from a script.

*Design note on 403 for missing targets.* Returning 404 for a
non-existent user would let an unauthenticated prober enumerate
accounts by status code. All refusals present identically.

### 8.2 Endpoints

| Method | Endpoint | Returns | Access |
|---|---|---|---|
| GET | `/api/users/{user_id}/burnout` | Burnout signals | Self only |
| GET | `/api/users/{user_id}/capacity` | Capacity rows and effective value | Self only |
| GET | `/api/users/{user_id}/notifications` | Recent notifications and unread count | Self only |
| GET | `/api/search?q=` | Type-ahead matches | User scope |

Reserved: `/api/users/{user_id}/wip-limit`, `/api/users/{user_id}/calendar`
→ `FR-API-006`.

### 8.3 Response shapes

**Burnout** — signals appear only when meaningfully raised; each
carries a stable `code` so clients need not parse human labels.

```json
{
  "user_id": "…",
  "indicator": "watch",
  "signals": [
    { "code": "overload_streak",     "value": 9,  "label": "…" },
    { "code": "stalled_assigned",    "value": 21, "label": "…" },
    { "code": "estimation_drift",    "value": "…", "label": "…" },
    { "code": "cognitive_switching", "value": "…", "label": "…" }
  ],
  "computed_at": "…"
}
```

`indicator` observes the severity ceiling → `NFR-LANG-002`.

**Capacity**

```json
{
  "user_id": "…",
  "effective_today": 20,
  "rows": [
    { "id": "…", "points": 20, "period_start": null,
      "period_end": null, "note": null, "updated_at": "…" }
  ]
}
```

**Notifications**

```json
{
  "user_id": "…",
  "unread_count": 3,
  "items": [
    { "id": "…", "kind": "burnout_overload", "severity": "watch",
      "body": "…", "read": false, "created_at": "…" }
  ]
}
```

### 8.4 Error bodies

```json
{ "error": "unauthorized", "message": "…" }
{ "error": "forbidden",    "message": "…" }
{ "error": "validation",   "message": "…" }
{ "error": "conflict",     "message": "…",
  "entity_type": "issue", "entity_id": "…",
  "current_updated_at": "…" }
{ "error": "service_unavailable", "message": "…" }
```

The `error` value is a stable code. The `message` is human-readable and
subject to the vocabulary rules in §10.

*`service_unavailable` added 0.78.0 (`ISO-003`, `RFC 031` §6,
`NFR-CONC-009`).* Returned when contention prevented a guarded
transaction from completing — a lock, busy or `innodb_lock_wait` timeout
exhausted — and **accompanied by a `Retry-After` header**, which no other
error body in this section carries. It is flat, like `unauthorized` and
`validation`, rather than structured like `conflict`: a conflict tells
the caller *what* to reconcile and with which `current_updated_at`, while
contention has nothing to reconcile and one thing to say, which is *when
to try again*. **The distinction this code exists to draw** is that the
request did not fail — it did not complete, and repeating it unchanged is
a correct response (`§9`).

---

## 9. HTTP status semantics

| Situation | Status | Body | Requirement |
|---|---|---|---|
| Success (read) | 200 | Content | — |
| Success (mutation) | 303 | Redirect | §7 rule 5 |
| Renamed route | 308 | Redirect, method preserved | `FR-NAV-002` |
| Unauthenticated, HTML | 303 → `/login` | Redirect | `FR-AUTH-004` |
| Unauthenticated, API | 401 | JSON | `FR-AUTH-005` |
| **Credential revoked, HTML** | 303 → `/login?flash=` | Redirect carrying §5.3's session notice | `FR-AUTH-003` |
| **Credential revoked, API** | 401 | JSON | `FR-AUTH-003` |
| Cross-user personal data, **named by a user id** | 403 | JSON / page | `FR-API-003` |
| Cross-user personal data, **named by a resource id** | 404 | Page | Identical whether the row is absent or another user's, so it enumerates neither accounts nor rows — `GUI §3.4`'s access-safe denial. Measured 2026-09-23 |
| Non-existent user's data | 403 | Identical to above | `NFR-PRIV-006` |
| Non-member team request | 404 | Page | `FR-TEAM-004` |
| Validation failure | 400 | Re-rendered form / JSON | §7 |
| Concurrency conflict | 409 | Structured | `NFR-CONC-006` |
| **Contention — a lock, busy or `innodb_lock_wait` timeout exhausted** | **503**, with `Retry-After: 2` | Neutral page / JSON `service_unavailable` (§8.4) | `NFR-CONC-009` |
| Unexpected failure | 500 | Neutral page | §10 |

*Amended 0.71.0 (`SES-001`, `RFC 024` §5).* **Two rows are added, and the
distinction they draw is the whole point of the release.** Until `0.71.0` a
credential that had been signed out was indistinguishable, to this table, from
a credential that was never valid — because it *was* still valid. Now a
credential can **verify and still be refused**: its signature holds, it has
not expired, and the session generation it was issued under is no longer the
subject's current one.

**The HTML row is a different landing from `Unauthenticated, HTML`**, and
deliberately so. Both reach `/login`, but a bare redirect leaves the reader
unable to tell *being signed out elsewhere* from *an expiry* from *never
having signed in*, so this case carries §5.3's session notice and the other
two do not. **The API row is identical to `Unauthenticated, API`**, and that
is accepted rather than overlooked: a 401 JSON body has nowhere to put a
flash, and an API caller has no reader to inform. The asymmetry is between
what the two surfaces can carry, not between two judgements.

*Amended 0.78.0 (`ISO-003`, `RFC 031` §6, `NFR-CONC-009`).* **One row is
added, and the reason it belongs in this table is that it is the first
5xx this product returns deliberately.** Until `0.78.0` contention
reached the caller as `Unexpected failure` — the row below it — because a
lock, busy or `innodb_lock_wait` timeout arrived as a generic database
error and nothing classified it; `SQLITE_BUSY` was mapped nowhere at all.
That was not a breach of any contract in this table. It was **the absence
of a decision**, and `RFC 031` §6 made it.

**The status is chosen against the row below, not beside it.** A `500`
says *something went wrong and we do not know what*. A `503` with
`Retry-After` says *nothing went wrong, we could not finish, and this is
when to ask again*. The two are indistinguishable to a caller only if the
product declines to tell them apart, which is what it had been doing.

**`Retry-After: 2`, and the number is reasoned rather than round.** Every
guarded transaction here is a handful of local statements with no external
I/O, so the transaction that won the race is expected to release its lock
well inside a second. Two seconds clears that with margin while staying
visibly **shorter than the 5-second timeout the caller already waited** —
a `Retry-After` equal to that timeout would read as *wait exactly as long
as we just made you wait*, which is a restatement rather than a signal.

**It is one row, not two, and that is the deliberate part.** Unlike the
`0.71.0` pair above, the HTML and API surfaces answer this case
identically in status, header and meaning; only the body's shape differs,
as it does for every other row here. **This is also the one row in this
table that is not a judgement about the request** — the caller did
nothing wrong and is not being refused. **Which is why no row above it
moved**: `409` still governs a token mismatch under `NFR-CONC-006`, and
contention preventing completion at all was never that.

**Pressing sign out on an already-ended session lands on the HTML row**, by
construction — `/logout` is itself a protected route, so the same refusal
produces the same polite `/login` landing, and no error screen exists or is
needed for it.

*Note on 403 versus 404.* Personal data uses 403 uniformly so that
existence is not disclosed. Team membership uses 404 so that a
non-member cannot confirm a team exists. The two rules differ because
what is being concealed differs: in the first case the resource's
existence is implied by the request itself; in the second it is not.

---

## 10. Message and vocabulary catalogue

### 10.1 Prohibited vocabulary (normative)

*Amended at 0.21.0.* This table is enforced, not merely stated. Every
user-visible string renders from `peisear-i18n`'s message table, and a test
walks every entry against this list. Two clarifications now govern how the
list is read — `requirements.md` §1.7.1 (a term is prohibited in every
inflection and casing) and §1.7.2 (prohibited in **use**, permitted in
**mention**: this document names these terms in order to prohibit them, which
is not a violation).

MUST NOT appear in any user-visible string:

| Category | Examples |
|---|---|
| Evaluation | "good progress", "bad pace", "performance is increasing/decreasing" |
| Judgement | "concerning trend", "underperforming", "failing to meet" |
| Direction | "you should…", "you must…" |
| Industry evaluative | "velocity" |
| Ranking | "ranking", "top performer" |
| Achievement pressure | completion-rate or attainment-rate emphasis |
| Failure framing | "Failed to update", "Error: outdated version" |

### 10.2 Preferred vocabulary

| Instead of | Use |
|---|---|
| velocity | completed work this period |
| behind / incomplete | carried over |
| active work | in flight |
| performance up/down | trending higher / trending lower |
| (admin capability) | this is a management role, not an oversight role |
| (personal data) | private to you |
| closed (for a question comment) | answered / withdrawn |

**Question state** — added `0.88.0` (`QST-003`, `RFC 050 D5`). A comment's
`question_state` renders as **Question** (asked), **Answered**, or
**Withdrawn** — never *closed*, which is the word the issue's own lifecycle
owns (`IssueStatus`'s `Open`/`InProgress`/`Done`). *"If a reader could read
the question's state as a statement about the work, the design has failed
§2.5's test one level down rather than passing it"* — `D5`, quoted rather
than paraphrased, since the paraphrase is the risk this entry exists to
avoid. One plain, neutral badge for all three states (no severity palette:
`D6` — this is not a `FR-HLT-001` indicator, and `Watch` is this product's
own ceiling for anything that is one). **No byte-identity test holds these
three words** — unlike the two footnotes below, the exact label text is not
itself normative, only its absence of *closed* is (`issue_comments.rs`'s own
`no_question_surface_ever_says_closed_across_all_three_states`, asserted
over rendered output, not source).

### 10.3 Fixed texts

**Team detail footnote** — normative, MUST NOT be paraphrased:

> Privacy note: project trends and workload distribution are visible to all
> team members. Personal sustainability data (your burnout panel, your
> dashboard) remains visible to you only — admin role is a management role,
> not an oversight role.

*Amended at 0.21.0.* The text above is what ships. The 0.19.1 wording of this
clause was different, was marked MUST NOT be paraphrased, and had already been
paraphrased in code before this document declared it fixed.

**The document was corrected to the code, not the reverse**, on the merits:
the shipped text addresses the reader in the second person, which is the
product's voice everywhere else, and names the surface a user recognises
("your dashboard") instead of a URL path (`/today`) that appears in no
sentence a user reads. The 0.19.1 phrasing — "the individual concerned" — is
the register of a policy document, not of a product that claims this data is
private *to you*.

`FR-TEAM-005` binds this string, and `peisear-i18n`'s
`team_privacy_footnote_renders_byte_identically` asserts it verbatim. **A
change to this text is a change to a test and to a normative requirement, in
that order.**

**Project calendar footnote** — shipped at 0.23.0, no longer planned:

> Calendar note: this view shows planned issue work for this project.
> Personal schedules are not aggregated here. Each member's individual
> calendar is private to that person.

*Amended at 0.23.0.* RFC 002 carried a **different** "do not paraphrase"
version of this same string — one sentence shorter, dropping the clause that
actually states the guarantee. This document's text won, and a byte-identity
test in `peisear-i18n` now holds it, as `FR-TEAM-005`'s footnote has.

That is the second time two of our documents carried conflicting normative
versions of one string. The first (the team footnote) was found *after* the
code had already diverged; this one was found before anything was built, which
is the only difference that matters — and it is the reason a fixed text without
a test is only a wish.

**The claim has to survive the implementation, not just the document.** A
project calendar labelling each block with a person would make this footnote
false while leaving it on the page, so `CAL-002` forbids the assignee on any
block and a test asserts it.

**Concurrency conflict** — shipped at 0.20.0, no longer planned. States that
another member changed the item first and that the latest state is now shown.
Neutral tone, neutral colour, no failure vocabulary → `FR-DM-005`.

*Amended at 0.21.0.* Two defects in this surface are worth recording, because
both were in the mechanism rather than the wording:

- **0.20.0** — the message rendered as `"validation failed: {message}"`. The
  error type's `Display` impl, written for logs, was reachable from the user
  path through a fallthrough.
- **0.21.0** — the same defect on the sibling `Conflict` variant, rendering
  `"conflict: {message}"` to every user who hit a conflict, including
  duplicate-email registration. Found while converting copy, not while
  reviewing errors.

The fix was structural: every variant now has an explicit user-facing arm and
there is no catch-all, so a future variant cannot inherit log wording by
default. **Copy can be correct in the table and wrong on the screen**; §10.4's
tone rules constrain what is written, not what a fallthrough appends to it.

**Contention** — shipped at 0.78.0 (`ISO-003`, `RFC 031` §6,
`NFR-CONC-009`). States that the server is busy and that the reader may
try again in a moment. Neutral tone, no failure vocabulary, and
**retryable rather than broken** → §10.1's *Failure framing* row, which
forbids exactly the *"Failed to update"* register this message would
otherwise have fallen into. The `/api/*` surface carries its own sibling
key rather than a reworded reuse of this one, the convention every other
`Api*` message key already follows.

**The wording is deliberately not reproduced here, and that is this
section's own lesson applied to itself.** Two entries above record the
only two times this project shipped conflicting normative versions of one
string, both because the text lived in a document as well as in the code.
`MessageKey::ServiceUnavailableMessage` and its `Api*` sibling are the
single home of these two sentences. **What holds them is a test, and it
is a narrower test than the footnotes above get**: the vocabulary guard
(`shipped_and_fixture_tables_contain_no_prohibited_vocabulary`) renders
**every** key of `MessageKey::all()` in both the shipped English table
and the fixture locale and asserts no prohibited phrase appears, so
§10.1's rule is enforced over this message by machine from the day it
landed. **There is no byte-identity test**, unlike
`FR-TEAM-005`'s footnote and the calendar footnote — so this entry claims
**no** *MUST NOT be paraphrased* status, because nothing would catch a
paraphrase. Stated rather than left to be inferred from its absence: the
tone is guarded, the exact sentence is not.

*Recorded with this entry rather than inside it: this message is the
direct beneficiary of the structural fix described just above.* It is a
new error variant, and the reason it could not ship rendering
`"service unavailable (contention): …"` to a reader is that the
catch-all those two defects came through no longer exists. **The
0.20.0 and 0.21.0 defects were the cost of a fallthrough; this is the
first new user-facing error message to arrive after it was removed, and
it was correct on the screen without anyone having to notice.**

**Where it is deliberately *not* stated.** This sentence is the whole of
what a reader is told, and `RFC 031` §6 declines to explain contention to
them — no lock, no backend, no timeout, no retry count. A reader who
retried successfully needs none of it, and a reader who did not is not
helped by vocabulary they cannot act on. The mechanism is the operator's
concern and lives in `docs/operations/observability.md`, which `0.78.0`
amended for exactly that reason.

*Amended at 0.26.0.* The board's three status-change sentences — its conflict
notice, its stale-page notice and its unavailable notice — had been authored
**inside `static/board.js`** since before this project had a vocabulary guard.
They now live in `peisear-i18n`'s message table with the rest of the copy,
moved byte-exact, and they passed §10.1's check without a reword.

**They were never excluded from that check. The check had only ever read
Rust.** `prose_scan` covers `crates/**`; nothing looked at `static/*.js` until
0.26.0, when `static_js_scan` was added. Two named limits on it: `search.js`
is excluded pending a rendering mechanism, and it does not catch a single word
standing alone — it looks for two or more.

Copy that had never been checked turning out to be fine is the true and
slightly anticlimactic outcome, and it is recorded that way rather than as a
correction, because the finding is about the guard's reach and not about the
words.

**Undo's two failure modes are distinct copy** (0.26.0). A `409` inside the
5-second window says another member changed the issue; any other failure says
the change could not be completed. Conflating them told users someone else had
changed the issue when nobody had — `STATUS-002` round 1, corrected before
release. `board.js` had drawn this distinction since 0.20.0; the new surfaces
initially did not.

**Delete confirmation consequences** — three texts, one per shape, added
0.25.0 and completed 0.27.0:

> Project: *"All its issues will be deleted too. This cannot be undone."*
> Issue with sub-issues: *"This issue has N sub-issues. Deleting it deletes
> all of them too. This cannot be undone."* (singular branch for one)
> Issue without, and both sprint cases: *"This cannot be undone."*

*Amended at 0.27.0.* The issue interstitial shipped at 0.25.0 with the bare
*"This cannot be undone."* while `issues.parent_issue_id` had been
`ON DELETE CASCADE` since migration `0015`. The project screen named its
cascade from the first day; the issue screen did not, on a route that also
cascades. **A confirmation that names the entity but not its children names
the smaller half** — and this document's §17.4 position was that the
interstitial exists to state what will be deleted, so the omission contradicted
the reason the screen was built.

**The count is what makes this a §15 concern.** A number is only true when it
is read, so the sentence is trustworthy only if nothing can add or remove a
sub-issue between the `GET` that renders it and the `POST` that acts on it.
That is why the issue delete gained an optimistic lock in the same change, not
a release later.

**The singular branch is this project's first pluralised count in prose.**
`PointsValue`, `NavBellCount` and `UnreadOfTotalStatus` all sidestep the
problem by not putting a number inside a sentence. Both branches are exercised
by `MessageKey::all()`, so the vocabulary guard reads each.

### 10.4 Message tone rules

1. State facts; leave interpretation to the reader.
2. Never attribute a state to a person's quality.
3. Empty is not a deficiency.
4. Errors describe what happened and what would resolve it.
5. No celebration on completion → `FR-DM-007`.

---

## 11. Externally observable background behaviour

### 11.1 Notification generation

```
periodic snapshot
      │
      ▼
 threshold crossed from below?  ──no──▶ nothing
      │yes
      ▼
 cooldown active for this user × kind?  ──yes──▶ nothing
      │no
      ▼
 record notification  ──▶  deliver in-app
                      └─▶  deliver by email (if configured and opted in)
```

| Property | Specification | Requirement |
|---|---|---|
| Trigger | Edge only — the moment of crossing, not the duration | `FR-NTF-001` |
| Cooldown | 24 hours per user × kind | `FR-NTF-002` |
| Severity | Info and Watch only | `FR-NTF-003` |
| Channels | In-app always; email when configured and opted in | `FR-NTF-008` |
| Kinds | Personal overload; personal stalled work | `SPEC §29.2` |

*Design note.* Edge triggering is what makes the product quiet. A
level-triggered design would re-notify while a condition persists,
which trains the user to ignore notifications — and a notification
stream that is ignored provides no protection at all.

### 11.2 Degradation without SMTP

| Condition | Externally observable behaviour |
|---|---|
| SMTP unconfigured | Warning at startup; in-app delivery continues normally |
| SMTP configured, unreachable | Send failure logged; in-app delivery unaffected |
| SMTP configured with a value the product cannot use (`0.60.0`) | **Server refuses to start, naming the variable** |

No user-facing error is raised for a *failure to send* mail; the
in-app channel is authoritative for that case. **A malformed
`SMTP_PORT` or `SMTP_TLS_MODE` is not a mail failure and is not
covered by that sentence** — it stops the server before any channel,
in-app or otherwise, exists to be authoritative over (`0.60.0`,
`RFC 022`, `§10.51`).

**Checked for `0.59.0` (`SUP-004` changed the startup warning's own
text — see `REL-0.59.0` §4): that row needed no change.** It
described the externally observable *category* of behaviour (a
warning fires, in-app delivery is unaffected), not the warning's own
wording, and `SUP-004` changed only the wording — naming none of the
seven variables instead of four and pointing at the documentation —
not whether a warning fires or what it does to delivery. **`0.60.0`
is different**: it adds a third, externally observable condition this
table did not have a row for at all, and the sentence beneath the
table was written before that condition existed and read as though
it covered every case of "the product could not use SMTP" — it did
not.

---

## 12. External data view

Entities as the user perceives them. Physical schema is internal
design.

| Entity | User-visible attributes | Externally visible rules |
|---|---|---|
| Project | Name, description, ownership, health, issues | Personal or team-scoped; sprints only for team projects |
| Issue | Title, description, status, priority, effort, assignee, parent, timestamps | One level of nesting; sub-issue shares the parent's project and sprint |
| Team | Name, slug, members, projects, sprints | Cannot lose its last administrator |
| Sprint | Name, goal, dates, lifecycle, issues | One active per team; transitions are explicit; completed is immutable |
| Capacity period | Points, optional range, note | Periods must not overlap |
| Notification | Kind, severity, body, read state, time | Visible only to its recipient |

**Sub-issue rules as the user experiences them:**

1. Any top-level issue may be broken into sub-issues.
2. A sub-issue cannot itself be broken down.
3. A sub-issue belongs to its parent's project.
4. A sub-issue has its own assignee, status, priority, and effort.
5. A sub-issue is scheduled with its parent, not separately.
6. Completing every sub-issue does **not** complete the parent
   → `FR-SUB-005`.
7. Deleting a parent deletes its sub-issues.

*Design note on rule 6.* The parent usually carries integration or
review work that no child represents. Automatic completion would close
work that has not been done, and would take a decision away from the
person best placed to make it.

---

## 13. Accessibility obligations by screen

Every screen is accepted against six axes → `NFR-A11Y-001..008`.

| Screen | Keyboard | Focus | Screen reader | Colour | Mobile | Live |
|---|---|---|---|---|---|---|
| SCR-02/03 Auth | Required | First error | Labels, error association | n/a | Required | n/a |
| SCR-04 Today | Required | Panel summaries | Callout named; metrics labelled | Badge + text | **Required** | n/a |
| SCR-05 Inbox | Required | Row order | Unread stated as text | Glyph + text | **Required** | On mark-read |
| SCR-06 Projects | Required | Row order | Row purpose clear | Badge + text | Required | n/a |
| SCR-08 Project | Required | Disclosure | Indicator state as text; basis link and inline threshold (0.29.0) | Badge + glyph | Required | n/a |
| SCR-11 Issue | Required | Action order | Segment `aria-pressed`; group named | Badge + text | **Required** | n/a |
| SCR-12 Issue edit | Required | First error | Field labels; error association | n/a | Required | n/a |
| SCR-16 Team | Required | Table order | Footnote read in order | Badge + text | Required | n/a |
| SCR-20 Sprint | Required | Chart alternative | Caption + tabular data + summary (0.29.0) | Pattern + colour | Required | n/a |
| SCR-22 Settings | Required | First error | Overlap explained in text | n/a | Required | n/a |
| SCR-24 Search | Required | Result order | Result count announced | n/a | Required | On type-ahead |

**Required** in the mobile column marks the four flows that MUST
complete on a phone → `NFR-A11Y-006`.

---

## 14. Responsive behaviour

| Breakpoint | Layout |
|---|---|
| ≥ 1024 px | Full shell; multi-column where specified |
| 640–1023 px | Navigation collapses to a toggle; content single-column |
| < 640 px | Single column; tables become stacked rows; planning-style screens degrade to read-only |

| Screen | Mobile behaviour |
|---|---|
| SCR-04 Today | Panels stack; callout stays first; disclosures remain usable |
| SCR-05 Inbox | Full function; row targets ≥ 44 px |
| SCR-08 Project | Health strip wraps; issue list becomes stacked rows |
| SCR-11 Issue | Full function including status display and sub-issue list |
| SCR-26 Sprint plan | Columns stack; move actions remain, drag does not |
| SCR-27/28 Calendar | Day view is the mobile default; month becomes a chronological list |

---

## 15. Externally visible concurrency behaviour

| Step | Behaviour |
|---|---|
| 1 | The rendered form carries the value observed at render time. |
| 2 | On submit, the server compares it with the stored value. |
| 3 | Match → the mutation proceeds; the stored value advances. |
| 4 | Mismatch → `409`; **the entity is not modified**. |
| 5 | The user is told another member changed it first, and the current state is shown. |
| 6 | No automatic retry. No override option exists → `NFR-CONC-004`. |

Applies to: issue update and status change, project update, sprint
update and lifecycle transitions, capacity period mutations, and — from
**0.27.0** — **all four destructive deletes** (project, issue, planned
sprint, completed sprint).

**On the deletes specifically.** Step 1 is the confirmation screen's hidden
`client_updated_at` field rather than an edit form's, and step 4's "the entity
is not modified" means the entity is **not deleted**: the user returns to a
confirmation that has gone stale and re-reads what they are about to remove.

The window this closes is one **this document created**. Before `§17.4`'s fix a
delete was a single `POST` from a page in front of the user. The interstitial
introduced a `GET`, a pause, and a `POST` — and for two of the four routes
nothing bound the third step to what the first displayed. It matters most on
the issue route, where the confirmation names a **count** of sub-issues
(§10.3): a count is only true at the moment it is read, and the lock is what
carries that truth to the moment it is acted on.

Does not apply to: pure association changes such as sprint membership,
where convergent last-write-wins yields a coherent result either way
→ `NFR-CONC-007`.

*Design note on the absence of override.* An override would let one
member discard another's edit without seeing it. Requiring re-read
before re-submission is a simpler invariant and a safer one, and it
avoids handing administrators a privileged overwrite that would sit
badly with the management-not-oversight principle.

---

## 16. Traceability

| Requirement area | Realising sections |
|---|---|
| `FR-AUTH-*` | §6 SCR-02/03, §7, §9 |
| `FR-NAV-*` | §3.2, §3.4, §4.3, §5.3 |
| `FR-PROJ-*` | §6 SCR-06/08/09 |
| `FR-ISS-*` | §6 SCR-10/11/12, §7 |
| `FR-SUB-*` | §6 SCR-11/13, §12 |
| `FR-TEAM-*` | §6 SCR-16, §10.3 |
| `FR-SPR-*` | §6 SCR-20 |
| `FR-PLAN-*` | §6 SCR-26 |
| `FR-HLT-*` | §6 SCR-08 |
| `FR-PER-*` | §6 SCR-04 |
| `FR-NTF-*` | §6 SCR-05, §11 |
| `FR-SCH-*` | §3.2, §6 SCR-24 |
| `FR-CAL-*` | §6 SCR-27/28 |
| `FR-API-*` | §8 |
| `NFR-PRIV-*` | §2.2, §2.3, §6 SCR-04, §9 |
| `NFR-CONC-*` | §15 |
| `NFR-A11Y-*` | §5.5–5.7, §13 |
| `NFR-LANG-*` | §5.2, §10 |

---

## 17. Known design gaps

Carried forward from `requirements.md` §10, restated as external-design
consequences.

### 17.1 Health presentation exceeds the severity ceiling — **closed at 0.20.1**

The project detail screen rendered a headline score ("Score N / 100"), exposed
a severity above `Watch`, and used danger colouring for it. All three
contradicted `SPEC §28.2`, `§28.4`, `§28.5` and `GUI §9`, and were recorded as
violations of `FR-HLT-008` and `NFR-LANG-002`.

**The position held: the implementation was brought to the specification, and
the specification was not relaxed.** SCR-08 now renders the composite at equal
weight with the other indicators, with no 0–100 figure, no severity label above
`Watch`, and no danger colour.

*Closed across two releases, which is the part worth recording.* 0.20.0 fixed
the badges and glyphs by attaching the clamp to the type they render from.
0.20.1 fixed the **summary sentence directly beneath them**, which selected
from the internal four-state model and had never passed through that type — a
third instance of the same violation, on the same screen, missed by a release
whose purpose was to correct the first two.

The closing fix is structural rather than local: the two message-table entries
capable of naming an unclamped severity were deleted, so no caller in any
crate can construct such a sentence. **A ceiling enforced on a render path
holds for that path; a ceiling enforced on the vocabulary holds everywhere.**

### 17.2 Explainability affordances incomplete — **closed, partially**, at 0.29.0

Two obligations in this document were unimplemented:

- **Indicator basis route** (SCR-08): no path from an indicator to its
  underlying issues, calculation, and history → `FR-HLT-007`.
- **Chart alternatives** (SCR-20): no tabular equivalent or textual
  summary → `NFR-A11Y-003`.

**`NFR-A11Y-003` is met in full.** Both sprint charts carry a table and a
summary, and both inherit the suppression rather than reimplementing it.

**`FR-HLT-007` is met on two limbs of three.** Basis and calculation ship;
**history does not**, and will not until an indicator's time series can be
shown without showing one contributor's history with it — the same ground
`NFR-PRIV-007` suppressed the sprint chart on at 0.28.0.

**And one indicator is excepted rather than served.** `wip_compliance` has no
basis route: the issues behind it are one person's assignment load, and a link
labelled "see the issues behind this" that discloses exactly what
`NFR-PRIV-007` withholds would be a privacy hole wearing an accessibility
label. The route returns 404 for it. That exception is the owner's amendment
and is recorded in the requirement itself, not only here.

**This entry is closed and the condition it blocks is not fully met.** The
Definition of Done's "Explainable" item moves to *"Met, with `FR-HLT-007`'s
history limb outstanding"* — not to *"Met"*.

*Worth recording: the first design for the basis route was wrong.* It was to
be query filters over the existing issue list; **three of the six indicators
could not be expressed as a filter**, and building the missing filters would
have put the staleness clock in two places. The shipped design returns each
indicator's membership from the computation that produced its count, so a
count and its basis cannot disagree. It was caught by the implementer
reproducing the architect's table before building on it.

### 17.3 Inbox affordances pending — **closed at 0.24.0**

Mark-all-read, the silence-resume banner, and the deferred email opt-in
were specified in §6 SCR-05 and RFC 003 but not built.

*Closed at 0.24.0* (RFC 003 as rewritten, handoff `INBOX-001`) — with a
correction to this entry's own premise. **Mark-all-read was already built**,
at 0.9.0–0.16.0, hide-when-zero included. It was listed as pending here and in
RFC 003, and in both cases nobody checked. The other two shipped.

The email opt-in is the one worth recording: it did not move because the inbox
was a nicer home. The settings-page prompt could be answered **before the user
had received any notification**, which is precisely the state `FR-NTF-007`
exists to prevent, so the old surface was a standing violation and was removed
rather than kept alongside the new one.

---

### 17.4 Destructive actions lose their confirmation without JavaScript — **closed at 0.25.0**

*Added at 0.21.0.*

Nine destructive actions — project delete, issue delete, team leave, member
removal, project detach, two sprint deletes, capacity-row removal, and
silence-all — confirm via `onsubmit="return confirm('…')"`. With JavaScript
unavailable the handler never runs and **the action proceeds without any
confirmation at all**.

This contradicts §7 rule 4 (destructive actions are confirmed) and inverts
`DEC-021`, which permits JavaScript only as progressive enhancement over a
working no-JS path. Here the no-JS path is not degraded; it is more dangerous
than the enhanced one.

**External design position.** Confirmation belongs in a server-rendered
interstitial — a `GET` that states what will be deleted and a `POST` that does
it — with the `confirm()` dialog retained only as an enhancement that skips a
round trip. That shape needs an owner decision before it is specified here,
because it adds a screen to five flows.

Recorded rather than fixed in 0.21.0: the nine strings are copy, and this is
not a copy defect. They are allowlisted in `prose_scan.rs` with that reasoning
attached, so the exclusion is visible in the code rather than only here.

*Closed at 0.25.0* (RFC 010, handoff `CONF-001`), and the shape shipped is
**not** the one proposed above.

**Four of the nine, not nine of nine.** The interstitial went to project
delete, issue delete, planned-sprint delete and completed-sprint delete —
three screens, SCR-29 to SCR-31, since the two sprint cases share a route.
The other five — leave team, remove member, detach project, remove capacity
row, silence all — are **reversible through the interface**, so a dialog that
vanishes without JavaScript costs nothing that cannot be undone. Confirming
them on a server-rendered screen would have added a round trip to five flows
to protect against an outcome the user can reverse in one click.

**The `confirm()` dialog was not retained as a skip-the-round-trip
enhancement** on the four. Keeping it would mean two confirmation mechanisms
for one action, with the safe one reachable only when the other fails — which
is the shape that produced this gap. The four confirm on a screen, always.

**One behaviour beyond confirmation.** The sprint route refuses an `Active`
sprint outright rather than confirming it, and says to complete the sprint
first (`FR-SPR-002`). The route had accepted any status, so a team's running
sprint could be deleted with one confirmation. That was found while building
the interstitial, not by the design that asked for it.

*Verification*: `confirmation` suite, 11 tests — four interstitials, the
active-sprint refusal, and assertions that the five reversible cases were
left alone.

### 17.5 Assignment is limited to the project owner — **closed at 0.22.0**

*Added at 0.21.0.*

In a team-owned project, the assignee control offers exactly one person — the
project owner — and submitting any other user is rejected as a validation
error. Team members cannot be assigned work in their own team's projects.

Externally this looks like a nearly-empty dropdown rather than an error, so it
reads as "nobody else is available" rather than as a defect. The per-user
workload strip on the same screen shows one chip for the same reason, and
every non-owner's personal sustainability surfaces are permanently empty
because nothing can be assigned to them.

**External design position.** The assignee set for a team-owned project is its
team's membership plus the owner; for a personal project, the owner alone.

*Closed at 0.22.0* (RFC 009, handoff `TEAM-001`), with `viewer` excluded —
read-only on team projects by the team schema's own design.

**The privacy question this entry raised was withdrawn, not answered.** RFC 009
held the per-user workload strip behind an owner decision on whether more than
one row should be visible to all team members. `NFR-PRIV-002` already permits
sharing workload distribution, and `ISSUE-003` had already ruled it holds
regardless of how many members a surface lists. There was no gate to defer
behind, and the deferral was additionally incoherent: the strip iterates
whatever the query returns, so "make the two queries agree" and "do not widen
the consumers" could not both hold.

### 17.6 The enhanced path is executed by no test — **partially closed with a named remainder**, 0.81.0

*Added at 0.26.0.* §5.8's left-hand column — type-ahead, drag, in-place status
change, the undo toast, the client's `409` handling — lives in `static/*.js`,
and the test harness drives HTTP without executing scripts. Every behaviour in
that column is verified by reading and by hand.

The right-hand column is tested in full, and that is the mitigation rather
than a consolation: `DEC-021` makes every entry in the left column an
enhancement over a tested entry in the right, so a total failure of those
files degrades to asserted behaviour rather than to nothing.

**Recorded here rather than left implicit** because this document's readers
infer coverage from the absence of a caveat, and 0.26.0 is the first release
where user-visible behaviour ships in code no gate executes. Requirements
baseline `§10.15`.

***Amended at 0.81.0 (`CLM-003`, series `085`), and the sentence it replaces
had been false for far longer than the audit that found it supposed.*** This
entry read *"Not scheduled: closing it means a headless browser in CI"* —
**a headless browser has run in CI since `0.33.0`** (`browser-checks/cdp.mjs`,
added 2026-09-10; six gates are wired at
`.github/workflows/test.yml:157-162`), and **two of those gates have executed
behaviour from this very column since `0.44.0` and `0.47.0`** — each measured
by the first tag containing the commit that added it, not inferred from the
audit's own dates:

- **the undo toast** — `browser-checks/undo-mousedown-trap.mjs`, which drives
  a real `mousedown`-plus-movement on the Undo control across the draggable
  surfaces (`board.js`, `plan.js`, `calendar.js`), the browser's own
  drag-versus-click decision being the thing no text scan can observe;
- **drag** — `browser-checks/drag-outcome-gate.mjs`, which drives one real
  drop per surface on `calendar.js` and `plan.js` and reads back the live
  region's outcome text, the stored drop effect and post-undo focus. **That
  gate cites `§10.15` itself**, so the gap this entry records was already
  being closed by name.

**So the deferral survived thirty-six releases after the thing it waited for
arrived, and thirteen after the first gate executed this column's own
behaviour.** The audit reported *"roughly two months"*; measured against the
release history it is nearer four, and the longer figure is the one that
matters — this entry is in the document a reader consults to learn what is
covered.

**The remainder, named rather than left as "every behaviour"**: type-ahead,
in-place status change, and the client's own `409` handling. Those three are
still verified by reading and by hand, and that is what this entry now
claims. **It was found by a documentation audit reading the page, not by any
check** — and the deferral it removed was of a thing that had already
arrived.

---

### 17.7 Touch targets do not conform — **closed with a named population**, 0.32.0

**139 interactive elements do not present a 44 × 44 px target** → `§5.7`,
`NFR-A11Y-007`. Open since 0.19.1; the oldest condition in the Definition of
Done and the last unmet limb of *"Reach"*.

*Amended rather than merely re-stated at 0.30.0 (`DEC-049`, RFC 012).* The
requirement was unverifiable in one direction and misleading in another, and any
pass run against its previous wording would have inherited both faults:

- It said *"touch target"* while reading as visible size, so conformance looked
  like a density decision it never was.
- It stated a bare size floor with no adjacency clause — which, applied
  literally by expanding hit areas, **creates overlapping targets**, a worse
  defect than the one it fixes.

`§5.7` now states both clauses. **Nothing about the 139 has changed**; what
changed is that the rule they fail is now one a guard can enforce.

**Exactly three controls conform** — `confirmation.rs:53`, `confirmation.rs:58`
(raised by `QA-015` because the pair sat 32 px apart with one of them
irreversible) and `issues.rs:825`, the board card's status buttons. That last
one matters to the record: the board is the densest surface in the product, it
has carried 44 px targets for releases, and it was cited in this RFC's own first
draft as the reason a uniform floor could not work.

**Closed in 0.31.0.** All 139 controls reach a 44 px target — 136 by growing,
three checkboxes by a `<label>` wrap that keeps each box at its native 24 px.
The value has one home in Rust, and a structural guard makes a control without
it unconstructible, with no exception list.

**The named limit was measured at 0.32.0 and removed** (`DEC-050`, `TT-004`). It
was not narrow: an account menu on every page, `<summary>` disclosure toggles at
16 px — which `§5.7` names by hand — breadcrumbs, and the indicator basis links.
The rule now covers **every** `<a>`, `<button>` and `<summary>`, with **one
declared exception** (a link inside running text, marked in the markup; exactly
one site) and **three call sites excluded by design**: the calendar's event chips,
whose block height is proportional to an appointment's duration and would
misrepresent the schedule at a 44 px floor, and the per-indicator "why" toggle,
which at 44 px would dominate the health data it annotates.

**Clause (2) has no open gap for anything now in the tree**: `Grow` inside a
positive `gap` is structurally safe, and the single `Expand` — the checkbox
label — participates in layout, so it keeps the same protection. Full
verification of the clause in general still wants rendered geometry, which is
`§17.6`'s question and does not arrive before 0.32.0.

*What this entry cost to close, recorded because the outcome hides it.* Two
architect recommendations were reversed by evidence already in the tree — the
density objection, and the mechanism preference — and three of the four review
rounds across `TT-002` and `TT-003` corrected gaps in the handoffs rather than
in the work.

---

### 17.8 The rendered layout is observed by one assertion — **one property gated**, 0.33.0; the rest open

**`§17.6` says the enhanced path is executed by no test. This is its
counterpart, and nobody had written it down**: no test in this project observes
what the browser actually lays out.

The suite drives HTTP and reads markup. It can assert that a class is present in
a response; it cannot assert that the element is 44 px, that the page does not
scroll sideways, or that two controls do not overlap.

**Three defects at 0.32.0 came from this gap**, found in three days by one
inspection with a headless browser — and a fourth entry that turned out to be
the inspection's own error:

| | |
|---|---|
| `§10.18` | every authenticated page scrolled sideways when the signed-in email was long |
| `§10.20` | the project toolbar could not wrap below 390 px |
| `§10.19` | the adjacency guarantee was narrower than `DEC-049` claimed |
| ~~`§10.21`~~ | *withdrawn 2026-09-10 — **not a defect**, a measurement artefact of my own sweep: unrendered content inside a closed `<details>` still reports layout geometry* |
| `§10.24`, `§10.25` | thirteen surfaces overflowed on unbreakable user text, in three shapes with non-interchangeable remedies — found by the gate's own fixture as each field gained an unbroken run, and by pages as they joined its list |
| `§10.26` | every page overflowed a 320 px phone for a 21-character display name — found by the gate's first run at 320 |

**None was reachable by any discipline already in use.** The markup is correct in
every case; the defects live in what the layout engine does with it.

**It also cleared a worry**, which is worth recording because a gap that only
ever produces bad news gets treated as an alarm: the vertical-centring concern
across 57 inputs and selects was measured and dismissed.

**One property is gated, and only one.** `BROWSER-001` (0.33.0, RFC 011 step 4,
`DEC-048`) asserts `scrollWidth <= clientWidth` on **eighteen rendered pages at
five widths** (320, 390, 768, 1280, 1920), reporting every failing cell rather
than the first. It is **a CI job, not a `cargo test`**: a CDP-driven Rust test
would have put Chromium on every contributor's `cargo test --workspace`,
including `DEC-007`'s three-run gate before every release. It is a gate on the
footing `fmt` and `clippy` already have, and it is **not counted** in the
project's test inventory. It was **watched red before it was trusted**: four
planted defects — `§10.18`'s cause, `§10.20`'s, `§10.24`'s and `§10.26`'s —
each fail it, each restored and rebuilt before the next.

*Decision (`DEC-007`)*: `cargo test --workspace` MUST run per-crate and
per-target as well — `.github/CONTRIBUTING.md`'s own command block —
not inferred from a single workspace-wide run, and the release gate
runs the whole block **three consecutive times**. Per-crate/per-target
isolation exists because a test suffering a name collision or a shared
resource conflict can still pass inside the full workspace run while a
narrower invocation exposes it (`rfcs/done/005-quality-consolidation.md`'s
own finding — a clock-derived temp-path collision in `peisear-storage`
passed every workspace run and failed the moment it ran alone). Three
consecutive runs rather than one are the flake floor: a test that fails
one run in three is a defect the first pass alone cannot distinguish
from noise.

**What the gate sees is exactly its fixture and its page list, and 0.33.0 showed
this four times.** The gate was green on a tree with three overflow defects
because its fixture title had a space at every point; green on two more pages
because they were not in its list; green on two subtitles because its fixture
*display name* had a space at every point; green on the sprint pages because it
had no sprint. Each correction was to the fixture or the list, watched red first. The fixture now carries a long unbreakable email, a
190-character title, and a 64-character unbroken run in the title, project name,
team name, display name, sprint name and sprint goal. **A reader of a green
run should read the coverage line beside it**, not the word "gate".

**Deliberately one assertion.** Rendered target size is step 4's second-ranked
candidate and is more sensitive to browser version. **Overlap is last, and as
of 2026-09-16 it is decided rather than deferred: it does not become a second
assertion.** `TT-005` measured it instead — every interactive pair, four
widths, `<details>` closed and open, on two trees three releases apart — and
found **one** overlap class in the product: `join`-grouped segmented buttons
sharing a 1 px column, which is the collapsed border that makes them look like
one control. A gate assertion for overlap would therefore ship with a `join`
exception on its first day, and an exception list in a gate is the weakening
pattern `touch_target_scan`'s own doc names. The requirement carries the carve-
out instead (`NFR-A11Y-007`, amended), where it can be read.

**Overlap measurement has now produced three artefacts and one fact**, which is
the other half of the reason: a closed `<details>` reporting geometry it does
not occupy (`§10.21`), a dropdown's close-animation `scale(0.95)` reading
41.8 px for a 44 px control, and the two `<summary>` pairs `§10.19` recorded and
`TT-005` withdrew. The fact is the `join` seam. **A measurement whose false
positives outnumber its findings three to one is not a gate candidate**, and
saying so is worth more than a fourth attempt.

One assertion proved stable before a second was considered; the second is now
declined on evidence. Nothing here observes overlap, size as rendered, or
anything visual.

`ASSET-001` is what made any of it possible: `DEC-048` condition 1 forbids a gate
that can fail because a CDN is slow, and until 0.32.0 every page fetched CSS from
two of them.

**The mitigating property**: every finding so far has been a degradation, not a
failure. Pages remained usable, links worked, forms submitted. That is `DEC-021`'s
posture holding, and it is why this is recorded rather than treated as urgent.

## 18. Supersession of the prior GUI specification

The GUI External Specification v0.1 remains valuable for component
naming (`GUI §8`), element roles (`GUI §4`), and acceptance criteria
(`GUI §9`). It has gone stale in four respects, all resolved in favour
of this document:

| Point | GUI v0.1 | This document | Reason |
|---|---|---|---|
| Personal dashboard route | `/me` | `/today` | Renamed in Phase A; `/me` 308-redirects |
| Inbox route | `/notifications` | `/inbox` | Renamed in Phase A; legacy 308-redirects |
| Navigation entries | Dashboard, Projects, Teams, Notifications, Settings | Me, Inbox, Projects, Teams, Search (+ Settings) | `SPEC §4.2` five-entry model |
| Cross-user personal data | "Return 404 or access-safe denial" (`GUI §3.4`) | **403 where the request names a user; 404 where it names a resource** | `SPEC Appendix E.2`. *Corrected 2026-09-23: this row read "403, uniformly", and "uniformly" was wrong — the capacity-row mutations return 404. The enumeration argument that justifies 403 applies to a **user id** in the path, where 403-versus-404 would distinguish a real account from a fake one; it does not apply to a **row** id, where 404 is returned identically for absent and not-yours and so reveals nothing. The behaviour is right in both shapes; the word was the defect* |

Additionally, the GUI specification predates and therefore does not
cover: the sub-issue hierarchy (SCR-13, §12), the read/edit URL split
(SCR-11/12), the status segment (SCR-11), the Today panel structure
(SCR-04), search screens (SCR-24), and the calendar and sprint-plan
surfaces (SCR-26..28).

---

## Appendix A — Screen-to-requirement index

| Screen | Primary requirements |
|---|---|
| SCR-02 Login | `FR-AUTH-002` |
| SCR-03 Register | `FR-AUTH-001`, `FR-NTF-007` |
| SCR-04 Today | `FR-PER-001`, `FR-PER-006`, `FR-PER-007`, `NFR-PRIV-001` |
| SCR-05 Inbox | `FR-NTF-004..007`, `FR-NTF-009` |
| SCR-06 Projects | `FR-PROJ-001`, `FR-PROJ-003` |
| SCR-08 Project detail | `FR-PROJ-004`, `FR-HLT-001..009`, `FR-SUB-006`, `FR-NAV-005` |
| SCR-11 Issue detail | `FR-ISS-004..007`, `FR-SUB-001`, `FR-SUB-007`, `FR-NAV-004` |
| SCR-12 Issue edit | `FR-ISS-004`, `NFR-CONC-001` |
| SCR-13 Sub-issue create | `FR-SUB-001..004`, `FR-SUB-007` |
| SCR-16 Team detail | `FR-TEAM-001..005`, `NFR-PRIV-003` |
| SCR-20 Sprint detail | `FR-SPR-001..003`, `FR-SUB-008`, `NFR-A11Y-003` |
| SCR-22 Settings | `FR-SET-001`, `FR-PER-002`, `FR-PER-003`, `FR-AUTH-006` (0.72.0) |
| SCR-24 Search | `FR-SCH-001..004` |
| SCR-26 Sprint plan | `FR-PLAN-001..005` |
| SCR-27/28 Calendar | `FR-CAL-001..008` |
| SCR-29 Delete project — confirm | `FR-PROJ-001`, §7 rule 4 |
| SCR-30 Delete issue — confirm | `FR-ISS-001`, §7 rule 4 |
| SCR-31 Delete sprint — confirm | `FR-SPR-001`, `FR-SPR-002`, §7 rule 4 |

*Corrected at 0.26.0.* These three rows read `SCR-P-01` and `SCR-P-02/03`
until now. §3.3 retired those provisional identifiers at **0.24.0**, saying in
the same breath that "a provisional identifier that outlives its provisional
state is a second name for one screen" — and the second name then survived in
**eight** other places: this appendix, §3.4's transition map, both §6 screen
headings (still marked *(planned)* for screens that shipped at 0.22.0 and
0.23.0), two §14 rows, two §16 traceability rows, and §18. All corrected here.

Renumbering a table is not finished until every index into it has been
followed. The 0.24.0 amendment renamed the definition and left the references,
which is the same defect as a route table that no longer matches the router —
and it survived a release whose own note was about this document being stale.

## Appendix B — Route-to-screen index

Implemented routes are listed in §4.2; reserved routes in §4.4. Every
route in §4.2 maps to exactly one screen in §3.3 or to a mutation
action documented in §7.

### 17.9 The order a list presents its items in was specified nowhere — **opened and closed at 0.38.0**

This document is the record of what the product presents. Through 0.37.0 it
stated, for every list-bearing screen, **what the list contains and not the
order it is in.**

Four orderings were wrong at once (`§10.29` in the requirements): the issue
list led with Done issues, the sprint-plan backlog put `high` below `low`, a
sprint's issues led with Done, and 22 timestamp orderings carried no tiebreak.
**None of them was a divergence from this document**, because this document
said nothing for them to diverge from — so a reader checking the implementation
against the external design would have found it conformant on every one.

That is the same shape as `§17.8` and `§10.27` in a third place: **a property
nobody stated cannot be checked by anything**, whether the checker is a gate,
a test or a person reading the specification.

**Closed in the same release it opened.** `§5.9` now states the order of every
list-bearing screen, as an obligation rather than a description, so the next
wrong ordering is a divergence a reader can find. It is **one table rather than
a line per screen**, deliberately: all four defects came from an order being
expressed in more than one place or in none, and a per-screen line would have
been nine places to disagree. `§5.9` also carries the two rules underneath the
four — that an order must be total, and that it must not be carried by a
value's spelling.

**What this does not close**: nothing verifies these lines. They are
obligations a reader can check, in a document a reader can read — which is one
more than existed before and fewer than a test. `§17.6` and `§17.8` remain the
entries about what is executed by nothing.

## Appendix C — Change history

| Version | Change |
|---|---|
| GUI v0.1 | Original GUI external specification, based on `0.16.0` |
| 0.88.0 | **One screen section amended, two routes added.** One leg, `RFC 050`, series `091`, seven units in three rounds. `SCR-11`'s *Conversation* section (0.79.0) gains the question checkbox, the three-state badge, and the `Answer`/`Withdraw` actions `QST-002`/`QST-003` shipped; `§10.2` already carried the vocabulary entry (`QST-003`, added at its own cut). **`§4.2` gains two routes**: `POST …/comments/{comment_id}/answer` and `…/withdraw`, same write-access check as the comment routes above them, no author check (`RFC 050 D2`). **No new screen, no new HTTP status row** — `answer`/`withdraw`'s `404` on a non-question comment is the same unnamed-resource shape `§9`'s existing rows already cover, not a new case. **Found while writing this row, not by either shipping unit's own report**: `QST-002` and `QST-003` landed and were accepted without this document's route table or `SCR-11`'s layout being amended for them — the gap this unit, landing last to record what the others did, exists to close |
| 0.87.0 | **Nothing this document describes changed.** One leg, `RFC 049`, series `090`, eleven units in three rounds — no route, screen, form field, API response, HTTP status or user-visible string changed, **the fourth consecutive release with nothing user-visible**, and this one documentation-only: this document's own text was untouched, the release commit moving the *Covers release* field alone. **What the release turned on is a page contradicting this document and this document being right.** Its `GET /health` entry at `:618` specifies an endpoint `docs/operations/observability.md` had been telling operators does not exist — long enough that four CI workflows request it across 32 call sites while the page invited readers to file an issue asking for it. **This row was added 2026-12-30, after the cut, and is the defect it records**: the release moved the field and not this table. `RFC 029` `§3.2` declined the check that would have caught it on the measurement that *“both documents have that row at every single tag”* across `0.71.0`–`0.75.0`; measured across every tag from `0.21.0`, **this document is missing `0.22.0`, `0.23.0`, `0.30.0`, `0.31.0` and `0.87.0`** — five, against `requirements.md`'s three. `§3.2` is amended and the check adopted (`RFC 029 §7`, `APX-001`). The four older rows are left unwritten rather than reconstructed from outside by someone who did not run those releases |
| 0.86.0 | **Nothing this document describes changed.** One leg, `RFC 048`, series `089`, six units — no route, screen, form field, API response, HTTP status or user-visible string changed, **the third consecutive release with nothing user-visible**. Recorded with one precision rather than the usual shorthand: the work is test fixtures and CI configuration, but **not** all of it is `#[cfg(test)]` code — `TestDatabase` in `pool.rs` is deliberately ungated so `peisear-web`'s integration binaries can compile the crate in non-test mode, so that type and its `Drop` ship in the library. Nothing a user can reach touches either. |
| 0.85.0 | **Nothing this document describes changed.** One leg, `RFC 044`, series `088`, two units — both checks on this repository's own conventions rather than on the product. The only user-visible surface is the Releases page: titles are the bare version again, and a body may now open with a heading saying what the release is about, *owner decision 2026-12-24*, **permission rather than a requirement**. A publication convention, not an external interface. |
| 0.84.0 | **Nothing this document describes changed.** One leg, `RFC 036`, series `080` reopened, two units — and both are invisible from outside the repository: `FIX-004` round 3 touched `peisear-web`'s test fixture and its two capture tests, `PIN-001` touched prose in `requirements.md`. No route, form field, API response, HTTP status, copy string or terminal message; **no screenshot regenerated and none owed**. Recorded because the row's own rule is that a release with nothing to amend here says so rather than being absent — the release's subject is `NFR-REL-004` moving `Partial` → `Implemented`, which lives in the other specification |
| 0.83.0 | **No screen changed, and none is owed.** One leg, `RFC 043`, series `087`: no route, form field, API response, HTTP status or rendered page was touched, and **no screenshot is regenerated**. **What changed is what the binary says at a terminal.** The refusal for an unrecognised option stopped claiming `--version` and `--help` are everything peisear accepts; and **an argument that is accepted and ignored is now logged**, one line per argument immediately before `starting peisear`, with the server starting exactly as before — so a caller who passed a config path is told it was not read instead of being left to assume it was. **Which arguments peisear accepts did not change** (`RFC 026 §4.2` stands: no subcommands, no config-path argument, a positional still serves) |
| 0.82.0 | **One screen changed, and it is the one that paginates.** One leg, `RFC 042`, series `086`. **Search's results screen** paged correctly to the end for the first time: past page 4 of a result set over 200 matches, *Next* used to vanish while thousands of matches remained, and pages beyond rendered empty. **One new user-visible string** — *"There are more matches, but this list stops here. Narrow your search to reach them."* — shown at the last navigable page **where *Next* used to be**, with *Previous* unaffected. It exists because removing the link alone would have been a silent cut of the matches past `MAX_PAGE × 50`, and raising the cap would have moved the corner rather than closed it: **a cap is honest when the reader is told it is a cap.** **One status change elsewhere**: a sprint assignment refused for lack of write rights now answers **403** rather than **400** with a writer's advice. **No other screen, route, form field, API response or HTTP status changed, and no screenshot is regenerated** — the results screen's layout is unchanged and the new sentence occupies the line the link occupied |
| 0.81.0 | **One section amended, and it had been deferring something that already existed.** One leg, `RFC 041`, series `085`. **`§17.6`** read *"executed by no test — open"* and deferred closure behind *"a headless browser in CI"*. **One has run since `0.33.0`**, and two gates have driven behaviour from that section's own column since `0.44.0` and `0.47.0` — the undo toast through a real `mousedown`-plus-movement across the draggable surfaces, and drag through one real drop per surface reading back the live region, the drop effect and post-undo focus; **the second cites `§10.15` by name**, the baseline entry the section itself references. Heading now reads **partially closed with a named remainder**, and the remainder is named: type-ahead, in-place status change, the client's `409` handling. **Found by a documentation audit reading the page, not by any check**, and the deferral had outlived the thing it waited for by thirty-six releases. **The `Amended` field and its chain are removed**, as is Appendix C's `(this baseline)` marker, for the reasons `requirements.md`'s header gives. **This table is newest-first again** and **the duplicate `0.78.0` row is removed** — the same confusion, the same cut. **No screen, route, form field, API response, HTTP status or user-visible string changed**, and no screenshot is regenerated |
| 0.80.0 | **Nothing in this document is amended** — no screen, route, form field, API response, HTTP status or user-visible string changed, measured rather than assumed. Five legs (`080`–`084`; `RFC 036`–`RFC 040`), whose subjects are a `Debug` impl's output, a background dispatcher's ordering, a TLS backend's resolution and three documentation pages. **The one change a reader might expect to land here does not**: the in-app notification is a row this interface already renders, and only the point at which the dispatcher writes it moved, not its content. **No screenshot regenerated**, for the same reason as `0.78.0`: nothing changed a screen. |
| 0.79.0 | **One new screen, one new section, two new routes.** `SCR-33` — the comment-removal confirmation, the fourth screen of a shape this document already describes (`SCR-29`–`SCR-31`), reached for the same reason: the action is not reversible through the interface. `SCR-11` gains a *Conversation* section, and `§4.2`'s route table gains the comment `POST` and the removal `GET`/`POST` pair. **The permission change is visible here too**: write controls are no longer rendered to an actor the server would refuse, so a viewer's list, board and detail screens carry the content and none of the controls. One screenshot regenerated (`issue_detail.png`); the other five deliberately left, since they drift on date-anchored content alone |
| 0.78.0 | **The first 5xx this product returns deliberately — and the release that caused it never opened this file.** Two series — `076`'s six units and `077`'s one; `RFC 031`, `RFC 032`, `RFC 033`. `ISO-003` gave contention one answer on all three backends, **`503` with `Retry-After: 2`**, where a lock, busy or `innodb_lock_wait` timeout had reached the caller as an opaque `500` and `SQLITE_BUSY` was classified nowhere at all. **Three amendments, all of them one decision arriving in the three places this document states a contract**: `§8.4` gains the `service_unavailable` error body — flat, not structured like `conflict`, because contention has nothing to reconcile and one thing to say; `§9` gains its row, argued against the `500` below it rather than beside the `409` above it, and no row above it moved; `§10.3` gains the message beside **Concurrency conflict**, **claiming no *MUST NOT be paraphrased* status** because no byte-identity test exists for it — the vocabulary guard covers its tone over every `MessageKey::all()` entry, and that is all, which this entry says rather than leaves to be inferred. Its wording is deliberately **not** copied into this document, which is the lesson of the two drifted normative strings §10.3 already records, applied to itself. **All three were found at the cut by the `DEC-028` sweep's pass 2, not written by any unit** — the release amended `requirements.md` alone and would have tagged that way, which is `requirements.md` `§10.36` instance 7's exact shape, caught this time by the procedure written for it instead of by a reader afterwards. **No screen, route, template, asset or copy rendered on a screen changed** — measured, not assumed, and the reason the documentation screenshots were not regenerated |
| 0.77.0 | **Nothing in this document is amended, and one change deserves saying so explicitly.** Series `075`, ten units. `MDB-007` changed what a losing concurrent write receives on the MariaDB backend — a conflict where it had been answered a `500` — but that is this document's contract being **honoured** rather than altered: the conflict response was already specified, and MariaDB alone failed to produce it, because error `1020` was translated nowhere. No screen, route, status code, copy string or API contract specified here changes. |
| 0.76.0 | **Nothing in this document is amended** — no screen, route, status code, copy string or API contract changed. Recorded because the release's subject reaches this document another way: `SPEC-006` gave it its **first machine reader** (`spec_scan` rule 4, equality between *Covers release* and the workspace version), after a measurement found **0** references to this file anywhere in `crates/` against 79 for `requirements.md`, with three defects traced to that absence. *Amended* deliberately does **not** move at this cut. |
| 0.75.0 | **`§1.1` is amended — a count, and the smallest real amendment this table records.** That section asserted that no screen, route, status code or copy string differs *“between the two backends”*; series `073` added a third (`MDB-001`, MariaDB behind `--features mariadb`), so the sentence named a population that had stopped being complete. **The assertion itself was re-checked and holds for all three** — it was the count that was wrong, not the claim. **MariaDB is deliberately *not* added to `§1.1`'s own system-context box.** PostgreSQL entered that box at `0.59.0` on a stated condition — that a reader following this project's own getting-started documentation could reach a running instance whose database it is. `RFC 028` `§6` excludes a published archive, a container tag and a getting-started path for MariaDB, so that condition is unmet by the third backend and the box still shows two. **The day a documented path reaches it, this box gains a third** — recorded as this document's own trigger. Nothing else here is amended: a build-time storage backend reaches none of the screen inventory, URL design, form contracts, JSON API contract, HTTP status semantics, message catalogue or per-screen accessibility `§0.4` puts in scope. |
| 0.74.0 | **Nothing in this document is amended, and this is the first cut since the field above was repaired where that was checked before the claim was written rather than after.** Series `072` closed `RFC 027`: the `version` field in the startup log was coloured whether or not anything was watching, so the command `upgrade-runbook.md` gives an operator matched nothing — measured on the released `0.73.0` binary, `grep -c 'version=0.73.0'` returning **0** against **5** `ESC`-carrying lines — and the runbook's *Per-version notes* section claimed to be empty while holding four entries, the newest labelling `0.10.1` *"(this release)"*. **Re-read at this cut**: `§0.4` puts screens, URLs, forms, the JSON API, HTTP semantics, messages and accessibility in scope and neither terminal output nor `docs/operations/` in any of them; `§9`'s table governs rejections a reader meets on a screen, and a log line's colour is not one. **No screen, route, state or copy changed.** `RFC 026` `§7` names the surface that would change this — a version line in the authenticated interface — and `RFC 027` `§7` declines to propose it again, so the first row this document owes on the subject remains owed by a later release. |
| 0.73.0 | **Nothing in this document is amended, and the release's one new surface is one it does not describe.** Series `071` closed `§10.67`: an installed peisear could not say which release it was, while `upgrade-runbook.md` instructs the operator to read the CHANGELOG of every version they skip. Measured on a real binary 2026-11-30 — `--version`, `--help`, `-V` and `-h` each **bound a port and served**, exit 124 under a 6-second timeout, printing nothing. The remedy is the startup log line first, the two flags second, and an unrecognised leading-`-` argument refused by name. **Re-read at this cut**: `§0.4` puts screens, URLs, forms, the JSON API, HTTP semantics, messages and accessibility in scope and terminal output in none of them, so `--help`'s four printed lines are governed by `RFC 026` `§4.4` and by no row here; `§9`'s table is about rejections a user meets on a screen, and a refused command-line argument is not one. **No screen, route, state or copy changed.** `RFC 026` `§7` names the surface that would change this — a version line in the authenticated interface — and does not propose it, so the first row this document owes on the subject is still owed by a later release. **And this row exists because the first draft of `0.73.0`'s own release candidate said *nothing owed* here and was wrong**: that claim rested on a truncated search, and the field above is updated at every cut whether or not anything is amended, which `0.63.0` through `0.70.0` each demonstrate. Found by the dev team's independent re-verification of the candidate, not by the architect who wrote it |
| 0.72.0 | **The password a user can change — and the second consecutive amendment to this document, after a run of eight that amended nothing.** `SCR-22` gains a fifth section (change password), placed **second, immediately after Profile**; the position is a design choice and is recorded as one, because `§5.10` governs destructive confirmations and does not reach this screen. The section's own paragraph states the sign-out scope **before the control is used** — every other device out, this one kept — and the re-issue of this session's credential, which is the counterpart to `§4.2`'s `/logout` row from `0.71.0`. `§8` gains the route (`POST /settings/password`) and the form; the screen-to-requirement table gains `FR-AUTH-006`. **What is deliberately absent, and why, since an absence is the thing a later reader cannot reconstruct**: no new `§9` row, because all three rejections are ordinary validation errors that table already expresses; and no second use of `§5.3`'s **session notice**, so that flash kind keeps the single meaning `0.71.0` gave it (`RFC 025` `§5`). **One departure from `§9`'s sign-in neutrality is stated rather than implied**: the rejections name which field was wrong, because `FR-AUTH-002`'s neutrality defeats account enumeration at *sign-in* and an authenticated screen has no account to enumerate — the architect's own instruction requiring neutrality here was **withdrawn at review**, on the dev team's proposed copy being right | 
| 0.71.0 | **The session that cannot be ended — and the first amendment to this document since `0.62.0`.** Series `069`, **one round** (`SES-001`), governed by `RFC 024`: **the first series in seven to meet the release cycle's entry criterion 1**. `FR-AUTH-003` is P0 and read `Implemented` — *a user MUST be able to end their session, after which protected routes are inaccessible with the prior credentials* — and `logout` removed the client's own cookie and touched no storage. **Measured against `cfa45d9`, the `0.70.0` release commit**: the same credential replayed after a `303` logout returned **200** on `/projects`, `/today` and `/api/search`, and would have for the rest of its seven-day life, with no way for the user or the operator to shorten it. **Four sections change here, and each one is a state or a surface this document could not previously express.** `§9` gains **Credential revoked, HTML** (`303 → /login?flash=`) and **Credential revoked, API** (`401`): until this release a signed-out credential was indistinguishable, to that table, from one that was never valid — because it *was* still valid. `§5.3` gains a fourth kind, the **session notice**: not a success (nothing the reader asked for succeeded) and not a recoverable error (nothing to correct, no input to preserve), reaching the reader as a flash on `/login` because a bare redirect there cannot be told apart from an expiry or from never having signed in. `SCR-02` gains a fourth state and a fourth entry path, **the first it reaches without the reader having done anything on this screen**, with no field pre-filled — not even the email address, which this screen cannot assume belongs to whoever is holding the browser now. `§3.1`'s diagram and `§4.2`'s `/logout` row record the one line of new copy (*"Signing out ends your sessions on every device."*, stated beside the control rather than discovered on another device) and an action whose reach is now written down. **Two pre-existing claims were found wrong by this cut's own sweep and corrected to what ships**: `§5.3`'s `Role` column and `§3.1`'s flash-region obligation both named `role="status"`, and **no `?flash=` renderer has ever carried it** — the authenticated shell's is `role="alert"` with `alert alert-info`, the public shell's carries no role at all, and the product's **eight** `role="status"` sites, counted at this cut, are five JavaScript announcement regions for in-place changes (`NFR-A11Y-008`) and three static value or notice regions — **none of them a `?flash=` carrier**. Corrected on the merits, not by default: a flash arrives **with** its document, and a live region exists to announce an insertion into a page already on screen. **Nothing checks either row**, which is how both stayed wrong through every release that shipped both renderers; the absent check is recorded as unscheduled work rather than written at a cut. **What this release does not change here**: the revocation is account-wide by construction, so this document states no per-device or per-session scope, and there is still **no password change or reset on any screen** — a reader who believes their password is compromised can now genuinely end every session, which is a partial remedy and is not the missing one. |
| 0.70.0 | **Nothing in this document is amended, and one rendered appearance changed inside a treatment it never specified.** Series `068` built `contrast-gate.mjs`, which measures what the browser paints rather than what a stylesheet declares, and it found the **selected** segment of `SCR-08`'s Board/List switcher at **3.87:1** against WCAG 1.4.3's 4.5. The repair **removed** `.btn-active` rather than adding a colour. **Re-read at this cut**: `SCR-08`'s own rows state what the screen renders and in what order; **no section states how a selected segment is filled**, and the selected state still reads as a filled segment beside transparent siblings — the same treatment two other controls in that component already use. The release's own subject is a check and a rule (`requirements.md`'s `NFR-A11Y-005`: source is total and approximate, rendered is exact and fixture-bounded), neither of which is an external-design statement. No screen, route, state or externally observable copy changed |
| 0.69.0 | **Nothing in this document is amended, and what it already said is why.** Series `067` wired `disclosure-marker-gate.mjs` into CI — a check, never run by anything but a person typing its name, over the thirteen `<summary>` controls' own marker and 44×44 target. **Both properties are already specified here**: `§5.1` fixes the mechanism as native `<details>`/`<summary>` with no scripting, and the target-size rule names *“disclosure toggles”* among the surfaces it applies to — both re-read at this cut. The release adds the **confirmation**, not the property, and a confirmation belongs to the gate inventory rather than to an external-design statement. The other two rounds corrected `requirements.md`'s own reading rule (`§0.6`, `§10.64`) and added an anonymous post-publish pullability check to `image.yml`. No screen, route, state or externally observable copy changed |
| 0.68.0 | **Nothing in this document is amended, and the check that says so names what it read.** Series `066` raised the focus ring (67 controls) and the resting boundary (70) of every form control from `base-content/20` — **1.52:1** — to **17.21:1** and **6.42:1**, against WCAG 1.4.11's 3:1. **This document states neither**: `§5.5 Focus behaviour` is a table of focus *destinations* (page load, skip link, validation failure, disclosure, post-action redirect) and `§5.6` requires every flow to complete with the keyboard — **both re-read, neither stating how a focus indicator looks** — and no section anywhere describes a control's border. The repairs change the appearance of a state this document requires to exist, not the state itself; no screen, route, state or externally observable copy changed. `requirements.md`'s `§10.63` carries the finding, and `NFR-A11Y-010` — widened there rather than duplicated — is where the criterion lives |
| 0.67.0 | **Nothing in this document is amended, and the check that says so names what it read.** Series `065` repaired eighteen sites below WCAG AA and re-floored eight more by changing colours **this document does not state**: `input::placeholder`'s own grey, `.menu-title`'s `/40`, and `.table :where(thead,tfoot)`'s `/60`, all applied by the served stylesheets rather than by any class a component writes. This document's only live mentions of a placeholder are `§3`'s design note — *a `placeholder` disappears the moment a reader types, so it was never the label* — and the `SCR`-level rows requiring an explicit `<label>` rather than placeholder-only; **both re-read, neither touched, and neither contradicted** by a repair that only darkens the hint text. The muted tier's `/60` → `/70` move appears in Appendix C's own `0.28.0` row as history, not as a live design statement, so there is nothing there to amend either. No screen, route, state or externally observable copy changed. `requirements.md`'s `§10.62` carries the finding |
| 0.66.0 | **Nothing in this document is amended, and the check that says so names what it read.** Series `064` repaired fifteen sites whose text fell below WCAG AA — seven destructive affordances, five links, two headings, one status line — by **removing** a semantic colour at each and adding none. This document states no colour for any of them: its only colour rules are **`§3.1`**'s *unread count … never colour alone* (`NFR-A11Y-004`) and **`SCR-05`**'s notification row (*unread marked by glyph + text, not colour alone*), **both located by reading the document rather than cited from memory, and both untouched**, and it describes no link styling and no destructive-action colour. No screen, route, state or externally observable copy changed; the interstitial `§17.4` requires for a destructive delete is unchanged, and its own confirm button — the one red that passes, at 6.83:1 — is exactly where this release left the colour. `requirements.md`'s `§10.61` carries the full finding, including that the defect stood behind a **P1** recorded `Met` because its acceptance read one of the theme's four token families |
| 0.65.0 | **Nothing in this document is amended, and the check that says so was run rather than assumed.** Series `063` changed the rendered size of 30 pieces of small print across five screens and **this document describes no text sizes at all** — `§5.9` governs the order of items within a list and `§5.10` the order of a screen's own sections; neither reaches type. No screen, route, state or externally observable copy changed: the only strings touched were class tokens. **What does belong here is this document's own record of itself.** The same sweep found two defects in it, both the architect's: its **`Amended`** field read `2026-11-01 (0.60.0)` while `0.62.0` had added `§5.10` and rewritten `§3.1`/`§3.2`/`SCR-04` to read `Me` — two releases stale, in the field `§10.36` instance 7 asked every later sweep to check; and the three newest rows of this very table (`0.62.0`, `0.63.0`, `0.64.0`) sat **above** its header and delimiter, so the pinned `mdbook` rendered them as paragraph text with literal pipes rather than as rows — **measured by rendering the fragment, not inferred**. Three consecutive cuts prepended a row that way and the sweep's own evidence, *a row exists*, could not tell the difference. Both repaired here; `requirements.md`'s `§10.36` instance 8 carries the full finding, and this document is two thirds of what it is about |
| 0.64.0 | **No screen, route, state or copy changed.** Sixty text sites across three screens move up one step in the type scale, and **this document describes no text sizes at all** — `font-size`, *typography*, *text size* and *type scale* appear nowhere in it, which is itself the finding `§10.60` of `requirements.md` opened on. `§5.10` governs **section order**, which no size change touches; no route, no state, no screen's content and no string of copy is altered. **Stated rather than left silent**, on `0.59.0`'s own lesson below: this row exists because the release happened, not because the content changed, and *"nothing for this document to amend"* is a finding that has to be written down to be distinguishable from a sweep nobody ran. **Deliberately not amended either**: this release decided that **no requirement should govern text size**, so there is no new rule here to describe to a reader of this document |
| 0.63.0 | **No screen, route, state or copy changed, and the copy exception is agreement alone.** `0.63.0` repairs three defects without touching anything this document describes: a `<summary>`'s missing `::marker` is a rendering defect against `NFR-A11Y-007`'s affordance, not a change to any screen's content; seventeen counted sentences now read *"1 issue"* where they read *"1 issues"*, which is the same sentence saying the same thing correctly; and the site header's search field and account control stop overlapping at 768–800 px, which restores the layout `§3.1` already describes rather than altering it. **Stated rather than left silent**, on `0.59.0`'s own lesson below: this row exists because the release happened, not because the content changed, and *"nothing for this document to amend"* is a finding that has to be written down to be distinguishable from a sweep nobody ran |
| 0.62.0 | **`§5.10` is added — a real content change, and the rule unit three existed to earn.** *A screen's first content is the reader's own work; analysis about that work is one line until the reader asks for it.* Stated **once**, for the same reason `§5.9` gives, with the surfaces it governs, four obligations and the measurements behind them — including that a collapsed block is **44 px and constant**, not a figure that moves with the data — and an explicit statement of what it does **not** govern: the ten other `<details>` elements, which are a set to be decided once rather than absorbed by resemblance. `FR-NAV-006` cites this section rather than restating it. **`§3.1`'s layout diagram, `§3.2`'s responsibility table and `SCR-04`'s own screen name all read `Me`**, following `NAME-001`; the route does not move and `FR-NAV-002`'s redirects are untouched |
| 0.61.0 | **`§3.1`'s layout diagram and `§3.2`'s navigation model are amended — a real content change, not a header bump.** Both described a **sidebar `NAV` column carrying Settings and omitting Search**, with a header reading *brand · search · inbox · account*. That is not what `058` shipped on 4 November: the five entry points `FR-NAV-001` names are one labelled row **inside the header**, Search among them as a visible word beside its own box, **Settings is not one of them** (it is in the account menu), and below 768 px the five collapse behind one control labelled **Menu**, never the reader's username. `§3.2`'s own design note justified Settings-in-navigation in terms the product now contradicts, and is rewritten. **The document was not amended when the layout changed**; it is amended in the release that cuts that work, which is `0.59.0`'s own lesson about both specifications' record of themselves, applied one release later before it could become a register entry. `§3.3`'s screen inventory needed no change: no screen was added, removed or rerouted |
| 0.60.0 | **`§11.2` and `§1.1`'s own SMTP entity row are amended — a real content change, not a "nothing to amend" row.** `RFC 022`, three work rounds (`CFG-001`–`CFG-003`, two sent back a round); full accounting in `requirements.md`'s own `0.60.0` row above the equivalent point in that document. `§11.2 Degradation without SMTP` had exactly two conditions, both degrading; this release adds a third, **refusing** one — `SMTP_PORT`/`SMTP_TLS_MODE` set to a value the product cannot use now stops the server, by name, rather than degrading — and the sentence beneath the table (*"no user-facing error is raised for mail failure"*) was true of a *failure to send* and not of this, so it is amended to say so rather than left to be read as broader than it was. `§1.1`'s own SMTP entity row carried the stale half of the same fact — *"a malformed value degrades the same way without saying so"*, which stopped being true the moment `CFG-001`/`CFG-002` shipped — corrected to name the refusal. **`§1.1`'s own PostgreSQL entity row and the rest of `§1.1` are untouched** — checked, not assumed: this release selects no backend and changes no screen, route or boundary. **`§10.51` is cited, not restated**, closed at this baseline on a plant rather than a feeling. |
| 0.59.0 | **`§1.1` is amended — the one row in this document's own history where "nothing for this document to amend" does not hold, and the reason is this document's own.** `RFC 021`, four work rounds (`SUP-001`–`SUP-004`); full accounting in `requirements.md`'s own `0.59.0` row above the equivalent point in that document. What belongs here: `0.55.0`'s own row below stated the condition under which a second storage backend changed nothing this document describes — *"the feature stays off by default"* — and `SUP-003` wrote a documented, walked PostgreSQL install path into `docs/getting-started/install.md`, removing that condition. `§1.1`'s prose, boundary diagram and external-entities table now name both backends rather than one; `§11.2`'s SMTP degradation row and its own SMTP entity row were checked against `SUP-004`'s changed startup-warning text and found to need no change (the wording moved, the externally observable category did not) or to need only a citation (`§10.51`), stated in writing either way rather than left silent. **This document's own `Covers release` header and Appendix C baseline marker had drifted** — unamended since `0.57.0` below, through two releases, three different answers across both specifications to which release each covers — found and repaired at this cut (`requirements.md`'s own `§10.36` instance 7 carries the full finding; this document is half of what it is about). `0.58.0` and `0.58.1` backfilled below, each marked and dated, from `CHANGELOG.md`'s own sections — not written as though produced at their own cuts. **`§1.1`'s PostgreSQL entity row cites `NFR-CMP-007`**, the entry the owner created on 2026-10-31; it was written here first as a pending choice between that entry and `NFR-CMP-003`, and resolved the same day the decision arrived, so this document never shipped the pending form. |
| 0.58.1 | *Backfilled 2026-10-31 (`REL-0.59.0` §3), from `CHANGELOG.md`'s own `[0.58.1]` section, reached from this document's own scope sentence rather than assumed from `0.53.0`'s precedent.* **No screen, route, state or copy changed.** This release's subject is `should_run_wizard`'s own predicate (`PEISEAR_SETUP`, then a terminal, then — on Unix — the kernel's own foreground-process-group test) and the release workflow's own walk steps, neither of which this document describes: it covers the running application's screens, routes and HTTP behaviour, not which launch-environment signal decides whether a terminal prompt runs, or how a CI job proves an archive. The one-line stderr notice a backgrounded start now prints (*"A terminal is attached, but this process cannot read it right now…"*) is terminal output at startup, the same exception `0.53.0`'s own row already drew for a startup log line, not a screen. **Nothing here for this document to amend.** |
| 0.58.0 | *Backfilled 2026-10-31 (`REL-0.59.0` §3), from `CHANGELOG.md`'s own `[0.58.0]` section, reached from this document's own scope sentence rather than assumed from `0.53.0`'s precedent.* **No screen, route, state or copy changed.** This release's subject is the first-run wizard (`RFC 020`) — two terminal questions with working defaults, three terminal statements, a written `.env` — all of it terminal output at startup rather than a screen, the same exception `0.53.0`'s own row already drew for a single startup line, extended here to a short interactive sequence of the same kind. `BIND_ADDR` gaining single-parse, named validation in `Config::from_env` is an internal error-message improvement at a path this document has never tracked (it covers the running application's own HTTP behaviour, not a config-loading error a misconfigured deployment would see once, before the server exists for a browser to reach). **Nothing here for this document to amend.** |
| 0.57.0 | **No screen, route, state or copy changed.** This release's subject is `spec_scan`, a mechanical reader for `requirements.md` and this document's own `§10.N` citations — Appendix A's columns summed from its own rows, a status vocabulary closed to a known list, and eight `*Acceptance*: \`name\` (N tests)` citations checked against the test runner. None of it is externally observable application behaviour: the guard reads two documents and a CI log, it does not touch `src/`. **This document's own role in the series**: the citations into `requirements.md`'s `§10.N` register this document carries (thirteen of them dangling, across both specifications) are resolved by `SPEC-001`'s promotion of the four missing headings, not by an edit here — a citation naming a real heading was already correct prose, only the heading was missing. **Nothing here for this document to amend.** |
| 0.56.0 | **No screen, route, state or copy changed, same reason as `0.55.0`'s own row below.** `RFC 018` P4 closes the conformance suite and writes the operations story: both backends now run the storage suite and the 37 lock tests in CI, `project_health`'s own `HAVING` query is fixed, and `backup.md`/`scaling.md` gain PostgreSQL sections — none of it is externally observable application behaviour. The one borderline case, checked rather than assumed: the fourteen call sites `CON-005` moved onto `dialect`'s own transaction seam are a storage-layer mechanism change (which lock a write takes, not what it does), and the handler-level behaviour each one guards — a stale-token refusal, a status-transition check — is unchanged, confirmed by the same assertions passing unmodified on both backends. `NFR-CMP-003`'s restatement is a specification-text change, not an application one. **Nothing here for this document to amend.** |
| 0.55.0 | **No screen, route, state or copy changed, same as `0.54.0`'s own row below — for the opposite reason this time.** `RFC 018` P3 plus the queries (`PG-001`–`PG-004`) give the `postgres` feature real code behind every part of it, but this document covers the running application's externally observable behaviour, and choosing a different storage engine changes none of it: the same screens, routes, HTTP status semantics and copy render whichever backend is selected, by construction (`peisear-storage`'s own public shape is backend-agnostic; see its crate root). The feature stays off by default — an operator who does not select it sees nothing this document would need to describe differently, and one who does sees the identical application this document already describes. `RFC 018` P4, the conformance suite, is where a divergence between backends — if one is ever found — would become this document's problem; none is known today. **Nothing here for this document to amend.** |
| 0.54.0 | **No screen, route, state or copy changed.** This release's subject is the dialect seam (`RFC 018` P1 + P2) and a documentation guard, neither of which this document describes: it covers the running application's screens, routes and HTTP behaviour, not the storage layer's internal error-matching mechanism or which database backends a crate's `Cargo.toml` can select. The coded `RAISE` text migration `0022` adds (`DIA-001`) changes how a trigger failure is *matched* (a bracketed code, not the raw string) — `translate_trigger_error` still produces the same `MessageKey`, so the worded message a user sees is unchanged. The `postgres` feature publishing for the first time (`DIA-002`) has no implementation behind it — selecting it panics on first connection — so there is no second backend for this document to describe yet; `RFC 018` P3 is where one would appear here. `docs_scan` rule 7 (`DIA-003`) checks `.env.example` against source, which this document has never tracked. **Nothing here for this document to amend.** |
| 0.53.0 | **No screen, route, state or copy changed.** This release's subject is the first five minutes of installing and starting peisear — a generated signing key, three install paths, a container image, and `static/` embedded into the binary — none of which this document describes: it covers the running application's screens, routes and HTTP behaviour, not how a copy of it comes to be running. `GET /static/*` (§4.2) is still "Static assets", "Any" — what changed is the mechanism serving it and the response headers it now carries (an `ETag`, `Cache-Control: no-cache`), and this document has never tracked response headers at that granularity. The one place a user could notice anything is the one line of plain-English output after a successful bind, naming the URL to open — which is terminal output at startup, not a screen, the same exception `0.50.0`'s own row already drew for a startup log line. **Nothing here for this document to amend.** |
| 0.52.0 | **No screen, no route, no status code, no copy string, no state.** `GRD-001`–`GRD-003` (the guard-infrastructure series this document's own sibling, `requirements.md`, carries in full) touched a shared scan helper, fifteen test-only files, and a documentation-citation guard — none of them externally observable, and none of them this document's subject. This row is short because there is nothing else to say. |
| 0.51.0 | **One screen property changes, and `§1.1`'s own data-flow table gets a correction.** `§5.7`'s touch-target clause 4 — a `Grow` cluster needs no further verification — is amended: `DOC-005` found a `Grow`'d plain-text label sitting uncentred at the top of its 44 px box, and `components::grow_text` (the touch target plus `inline-flex items-center`) is the second mechanism this forced, for the 41 sites that are a bare label rather than a control already made a flex container by its own other classes. **A reader notices this on any project page** — the capacity hint beside `WORKLOAD` now sits level with it, not above — and on the sprint plan, whose own Backlog row no longer overflows a 320 px phone. Neither screen's own shape changed; what changed is a class composition underneath it. `§1.1`'s external-entities table corrected: *"backup is a file copy"* restated as what `NFR-CMP-003`'s own amendment says — the file is the unit, `.backup` while running, a plain copy once stopped. **No route, no new screen, no copy string.** |
| 0.50.0 | **No screen, route, state or copy changed.** This release's subject is the storage contract and the process boundary, neither of which this document describes: a lock token's resolution, a commit's fsync guarantee, a startup log line, a security document's threat model, and a test-register entry. The one place a user could notice anything is the startup log, which is not a screen. **Nothing here for this document to amend.** |
| 0.49.0 | **One word, on every screen.** The navbar brand and seven page-title suffixes read **"Issue Tracker"** since before this document existed; they read **`peisear`** now (`RFC 016`, lowercase, matching the crate). **No layout, route, state or interaction changed** — this is the one release in this document's history whose only visible change is a string, repeated. **Three screens are pictured for the first time**: the board, the list view and an issue detail now have a generated screenshot in `README.md` and `docs/getting-started/first-run.md`, captured by the same harness that drives the browser gates rather than hand-taken — **the screens themselves are unchanged**; what changed is that a reader can now see one without running the product. **Not drawn from this document**: the fixture strings and the issue-detail caption the first captures got wrong were found by looking at the pictures, not by reading this specification — this document describes the product's screens, not a documentation script's test data |
| 0.48.0 | **One thing a phone reader will feel, on one screen.** Moving an issue between the sprint plan's two columns previously returned the reader to the **top** of a page they were partway down — measured at **1292 px of 3078** on a 390 × 844 viewport, with a row they had been looking at ending 1990 px below the fold. The plan's move redirects now carry a **fragment** naming the row's own element, so the reader lands with **the row they acted on in view**, in whichever column it moved to. **No screen, control, route or copy changed** — the row gained an `id` attribute and the redirect gained a `#fragment`; nothing is drawn differently. **What this is not**: the reader's previous scroll position is *not* restored, deliberately — after a move the row is in the other column, so restoring the old position would return them to where it no longer is. **And the calendar is unchanged**: there, a moved block leaves the day being viewed entirely, so a fragment has nothing to point at and the existing *“Moved to …”* banner remains that surface's answer |
| 0.47.0 | **No screen, route, state or copy changed.** Every change is a test or a gate. **What it establishes about two screens is new, though**: on the **calendar day view** and the **sprint plan**, a drag's outcome announcement is now **measured** rather than assumed — a browser gate drives a real drop and reads the live region's text, so a reader relying on an announcement after a drag has that behaviour pinned on both surfaces for the first time. The same gate measures **where Tab goes after a drop**: on both surfaces, to the undo toast's own button. **One structural fact surfaced and is worth a designer's attention**: a calendar block has **one** focusable descendant, so Tab from it reaches Undo directly — a **sprint plan row has two**, its title link and its keyboard move button, so Undo follows the *button*. Nothing was changed for it; it is recorded because it is the kind of difference a future control added to either surface would disturb |
| 0.46.0 | **One screen gains the navigation every other detail screen already had.** The **team detail** page hand-rolled its own breadcrumb — two items, `/teams` and the team's name — and carried **no back link at all**, no `/today` root and no `aria-current="page"`. `FR-NAV-003` requires *a breadcrumb trail **and** a back link*; that screen satisfied the first only. It now routes through the same two shared helpers project, issue and sprint detail use, so its trail reads **Today → Teams → *this team*** and a **Back to teams** link sits beneath it. **Found by writing the test meant to prove the requirement was covered** — the test failed on *no `<nav>` present*, because there was none. **Nine `<textarea>`s gained a touch-target declaration** (new issue, sub-issue, issue edit, project new/edit, sprint new/edit, team new/edit); all nine already measured **222 × 106** at 320 px, so nothing a reader can see changed, and the declaration exists so a future short one cannot pass on this tree's good luck. **No other screen, route, state or copy changed**; one new string, *Back to teams*, through the message table |
| 0.45.0 | **One new control, on one screen, and the rule it satisfies was written before it.** The **issue detail page** gains a **Move** card in its schedule area: a label, a native `<input type="date">` and a **Move** button, with helper text saying *the length stays the same*. It sits beside the edit form's two absolute `datetime-local` fields and does a **different** job — the calendar already teaches *drag = move* against *open and edit = set*, and this mirrors that distinction rather than duplicating either. **A calendar block's link now carries the view and date it came from**, so a Move returns the reader to the window they were looking at rather than to a default. **`SCR-20` is unchanged**: no grid, no view, no drag and no block geometry is touched — the control is deliberately *not* in the grid, because a block's height is its duration and a 44 × 44 px control cannot fit there. **`FR-DM-002` now passes on all four surfaces.** Five new strings, all through the message table. Measured: the input **152 × 44**, the button **64 × 44**, 29 px clear below, named browser; the overflow gate **120 cells** with the control present |
| 0.44.0 | **No screen changed, and a rule about screens did.** `DEC-059` (RFC 015) adds one clause to `FR-DM-002`: a keyboard equivalent MUST be offered **by the element that carries the pointer affordance** — on it, or one activation away — and MUST **perform the same action rather than require the user to reconstruct its effect**. **That clause is the external-design-facing half of this release**, because it is the test every future direct-manipulation surface is held to, and it is checkable by inspection with no instrumentation. Measured against it: the board, the issue list and detail, and the sprint plan **pass**; `SCR-20`'s calendar **fails both halves** — its reschedule equivalent is three activations away, not one, and the issue edit form's two absolute `datetime-local` fields make the user compute the new end time, where the drag shifts both ends by one delta. **The remedy is designed and scheduled, not pending**: RFC 015 Option A, a purpose-built move control one activation from the block, with the server computing both timestamps so the duration survives — **0.45.0**. **Nothing in the product changed in this release**: every change is a test, a CI job, a lockfile bump past two yanked crates, or this document's own record |
| 0.43.0 | **Nothing a user can see changed, and this row says what was checked to establish that.** Every change under `components/`, `static/` and `peisear-i18n` since `0.42.0` is **two doc-comment renumbers** (`NFR-A11Y-009` → `NFR-A11Y-011`) and one doc link; no screen, route, state, control or string moved. The handler changes thread the sealed identity type of `DEC-058` through nine handlers — verified behaviour-preserving in `PRIV-002` and `PRIV-003`'s reviews, with the job's SQL left byte-identical as the evidence that the set of users it visits cannot have changed. **What this baseline records instead is a finding about this document's subject.** `FR-DM-002` (keyboard parity, **P0**) and `FR-DM-006` (undo window) were both recorded complete over *two* direct-manipulation surfaces while **four** ship: the sprint-planning drag (0.35.0) and the calendar block drag (0.36.0) have **no keyboard test and no undo evidence**, and `calendar.rs` carries no form, button or select at all — its keyboard equivalent appears to be the issue detail's `planned_start_at` field, which is evidence and not verification. Both statuses are now `Partial`. **No screen changed; what changed is that two shipped screens are no longer recorded as verified when they were not** |
| 0.42.0 | **Every page gains a first element, and two charts change colour.** A **skip link** is now the first thing in the DOM of both shells — hidden until focused, `position: fixed` so the navbar cannot obscure it, reading *Skip to main content* and landing on `<main id="main" tabindex="-1">`. It replaces **eleven Tab presses** with one press and an activation, and it works with scripting off, which is why it was chosen over focusing `main` on load. **The sprint plan had two `main` landmarks** and now has one; the inner wrapper was never semantic. **Both charts' series are re-coloured** to separate at 3 : 1 or better — one pair of single-hue values shared by the burndown and the completed-work bars, where there were four tuned separately. The captions, the tabular equivalents and the median line are untouched, and the existing caption's *"Numbers describe what happened — they don't grade it"* is what settled whether a darker bar reads as a verdict. **The account menu's four links draw a focus ring** where they drew one in transparent. **No screen, route, state or copy changed** beyond the skip link's own one new string |
| 0.41.0 | **One control gains a button and one moves in the DOM; no screen, route or state changed.** The team members table's role `<select>` no longer submits on change — it gains an explicit **Save**, which also means the role can be changed **without JavaScript for the first time**: the form previously had no submit control at all, so `onchange` was its only commit. The **undo toast** moves from the end of `<body>` to sit beside the control that was acted on, so it is the next Tab stop rather than fifteen; it is drawn in the same place and its rect is unchanged at every width. `/settings/notifications` **loses a row** — a notification kind with no emitter was being offered preferences, and its presence also held back the *everything is silenced* banner until a user silenced something that could not arrive. **`SCR-22` and `SCR-16` are the screens affected.** Documentation is now published as a site (`DEC-057`) and each release carries its changelog section on its GitHub Release page (`DEC-056`) |
| 0.40.0 | **No screen, route, state or copy changed.** Three surfaces stop overflowing on user text: the sprint plan's backlog filter, whose project and assignee `<select>`s took their longest option's width (729 px and 626 px inside a 320 px viewport), and the assignee name wherever it appears — the board card, the workload chip and issue detail — which **overflowed a 1280 px desktop**, the second desktop overflow after `§10.27`'s. Both are `§10.25`'s classes on elements rather than text nodes: a `<select>` yields to `min-w-0`; a `badge` needs `wrap-anywhere` **and** `h-auto`, because a fixed-height pill spills a wrapped name over its neighbour — a defect no overflow measurement sees, found by looking at the rendering. **What changed for a reader of this document is the coverage behind it**: `BROWSER-001` went 95 → 120 cells, and `§17.8`'s caveat is now the register's `§10.32` — a page can only overflow on content it renders, and this fixture three times did not render the branch a defect sat behind |
| 0.39.0 | **`SCR-20` gains a third lifecycle control and two headings.** A completed sprint's page offers **Reopen sprint** beside Delete — a plain form, no interstitial, because it is reversible — and labels its two halves: *Summary at completion* over figures that no longer move, and *Issues in this sprint now* over a list that still can. **The pair exists because the two disagree by design**: an issue carried out of a completed sprint leaves the list while the captured figures still count it, and a page showing both without saying which is which would read as a contradiction. **One surface shows less**: the velocity median on `SCR-19` is suppressed unless a single sprint in the window had two contributors, where the union of contributors used to decide it. **No route is removed**; `POST …/sprints/{id}/reopen` is added. The overflow gate reaches **nineteen** pages, a completed sprint's detail page having been added rather than swapped for the planned one, whose plan page carries the backlog and its drag controls |
| 0.38.0 | **Six surfaces change the order in which they present their items, and none of them changes what it contains.** The issue list no longer leads with Done issues — it is newest first; each board column reads newest first where it read oldest first; the sprint-plan backlog reads urgent, high, medium, low, where `high` sorted **last, below low**; a sprint's issues read Open, In progress, Done, where Done led; lists of items created in the same second read newest first instead of backwards; and `sort=priority`'s tie order follows the new storage order. **`§17.9` opens and closes in the same release**: this document stated the *contents* of every list and the *order* of none, which is why four wrong orderings were invisible to anyone checking the implementation against it. §6's list-bearing screens now carry an order line. **No screen, route, status code or copy string changed**, and the one behaviour change that is not presentation is the capacity overlap check, which now refuses concurrent overlapping saves rather than storing both |
| 0.37.0 | No externally observable behaviour changed. The status table's cross-user rows, split at 0.36.0 into *named by a user id* (403) and *named by a resource id* (404), are now **asserted** rather than only measured: three tests make the cross-user attempt on the capacity-row mutations and one covers the unauthenticated case for two more endpoints |
| 0.36.0 | **`SCR-27`/`SCR-28`'s day view gains a drag to reschedule** — one action, one view: the day view is the only one whose vertical axis is time, so a drag distance means a duration. The block's markup becomes a wrapper carrying identity and position around the same `<a>`, which keeps its `href` and its `bg-primary/15` — the latter because that class is the key `touch_target_scan` uses to recognise `DEC-050`'s duration-proportional exclusion. **No new interactive element**, so the exclusion is not extended. A reschedule can conflict, and the page reloads showing the current state rather than overwriting the other writer's change |
| 0.35.0 | **`SCR-26`'s obligation line changes for the first time since 0.22.0**: button-driven moves *and* drag, rather than "not drag", now that `FR-PLAN-002`'s deferred half has shipped. The screen's responsive row — *"columns stack; move actions remain, drag does not"* — was written before the drag existed and is **correct as written**, which is worth recording: it anticipated the touch limit that RFC 004 has now made a cross-cutting requirement. Nothing else about the screen's externally observable behaviour changed: the same two endpoints, the same permissions, the same filters in the URL |
| 0.34.0 | **§3.1's page-title-row obligation is now met on every page that has one** (`LAYOUT-009`): a header pairing a title with actions wraps rather than squeezing the title, and the actions move below only when the row cannot fit. Three headers; a sweep of every `justify-between` row found no fourth. **§17.8 gains a decision rather than a deferral**: overlap does not become a second gate assertion, because measuring it has produced three artefacts to one fact, and the one fact — a `join` group's 1 px seam — is deliberate, so the assertion would ship with an exception on its first day. The requirement carries the carve-out instead, where a reader can find it |
| 0.33.0 | **The rendered layout is observed by a check for the first time** (`§17.8`): one assertion, eighteen pages, five widths, a CI job outside the suite. **§3.1 gains two obligations the product already had to meet and never wrote down**: the header row fits the viewport at every width, with the account control's name the only thing that yields; and user-supplied text never widens the page, in either of the two shapes it can fail in. Both came from defects — nine surfaces on unbreakable text (`§10.25`), every page at 320 px for a 21-character name (`§10.26`) — and both are now observed by the gate rather than asserted by this document alone. **The release's lesson is the gate's own**: three times it was green on a defect in front of it, because what it sees is exactly its fixture and its page list |
| 0.32.0 | **Front-end assets are served by the application, not by two CDNs** (`DEC-051`). Measured with both blocked, the product had been rendering **unstyled** — `.btn` 44 px → 17 px, Times New Roman, the account menu unable to collapse — while `NFR-CMP-002` claimed self-hostable. 451 KB of runtime JIT compiler became 14 KB of static CSS; DaisyUI is vendored as the prebuilt stylesheet it already is. **§17.7 closes with a named population**, not a named limit: `§5.7`'s rule now covers every `<a>`, `<button>` and `<summary>`, with one **declared** exception and three call sites excluded by design — the calendar's event chips, whose block height is proportional to an appointment's duration and would misrepresent the schedule at a 44 px floor, and the per-indicator *why* toggle. **§17.8 opens**: the rendered layout is observed by no test, the counterpart to §17.6 that nobody had written down |
| 0.29.0 | Fourth consecutive amendment at the release — `DEC-028`'s criterion has now been met every release since 0.26.0. **§17.2 closes, partially**, and the word carries weight: `NFR-A11Y-003` is met in full, `FR-HLT-007` on two limbs of three, with history deferred and one indicator excepted rather than served. §3.3 gains SCR-32 and §4.2 one route. SCR-08's basis obligation and SCR-20's tabular obligation are both rewritten from *not implemented* to what shipped. **The design recorded here is the second one**: the first — query filters over the issue list — could not express three of the six indicators, and was caught by the implementer reproducing this document's own table before building on it. Two acceptance-axis rows lose their `(gap §17.2)` marks |
| 0.28.0 | Third consecutive amendment at the release. The muted text floor moves `/60` → `/70` across every screen — 111 sites measured below AA, with the four-steps-to-two cost stated rather than implied. §15 gains an assertive live region beside the polite one, conflict announcements moving to it. The sprint burndown and the completed-work chart's median line are suppressed below two distinct contributors, with **no copy explaining the absence** — the explanation would disclose what the suppression withholds. States plainly that touch targets remain below this project's own 44 px target at 139 controls |
| 0.27.0 | Amended at the release for the second consecutive time. §15 gains all four destructive deletes — and the window it closes is one **this document created**, since §17.4's interstitial introduced a `GET`/pause/`POST` where a single `POST` had been. §4.2 records the narrowed request contract on the two delete routes, with all four request shapes and their responses. §10.3 gains the three delete-confirmation consequences, including the issue cascade the 0.25.0 screen omitted on a route that has cascaded since migration `0015`, and this project's first pluralised count in prose |
| 0.26.0 | Covers 0.25.0 and 0.26.0, amended **at the release rather than three releases later** — the first time `DEC-028`'s criterion has been met since it was written. §17.4 closes, and the shape that shipped is not the one this document proposed: four flows gain a server-rendered interstitial (SCR-29 to SCR-31), the other five keep their dialogs because each is reversible, and the `confirm()` dialog was **not** retained as an enhancement on the four. §3.3 gains three screens; §4.2 gains three `GET` halves and three status routes, and records that `change_status` now answers `200` with the new `updated_at` where `/status/board` answered `204`. §5.8 is rewritten per surface — its "no flow depends on scripting" line had been false for four releases, which is what §17.4 was. §17.6 opens: the enhanced path is executed by no test. §10.3 records the board's three sentences moving into the message table, and undo's two distinct failure messages. **0.24.0's `SCR-P-*` retirement is finished** — the provisional identifiers had survived in eight places, including two §6 headings still marked *(planned)* for screens that shipped at 0.22.0 and 0.23.0 |
| 0.25.0 | Covered by the 0.26.0 amendment above rather than separately: the two releases are one design change, shipped in the order `DEC-021` requires — the no-JavaScript path at 0.25.0, the enhancement over it at 0.26.0 |
| 0.24.0 | Covers 0.22.0, 0.23.0 and 0.24.0 in one amendment, the criterion having been missed at each. §3.3's three `SCR-P-*` provisional identifiers become `SCR-26/27/28` and the provisional forms are retired. Six reserved HTML routes move to §4.2 — RFC 003's `/inbox/silence/resume` shipped as `/inbox/resume`. New §4.5 records the one removed route and why it gets no redirect. §10.3's calendar footnote moves from planned to shipped, with the note that RFC 002 carried a conflicting normative version of it. §17.3 and §17.5 close; §17.5's privacy question was withdrawn rather than answered |
| 0.21.0 | §10.1 records that the vocabulary table is now enforced by test rather than by convention, and points at `requirements.md` §1.7.1/§1.7.2. §10.3's team footnote corrected **to the shipped copy**, with the reasoning; the concurrency-conflict text moves from planned to shipped and carries two mechanism defects. §17.1 closes. §17.4 (destructive confirmation without JavaScript) and §17.5 (assignment limited to the project owner) open |
| 0.19.1 | Consolidated external design at `0.19.1`: screen identifiers assigned; routes reconciled with shipped implementation; sub-issue, edit-split, status-segment, search, calendar, and sprint-plan surfaces added; 403-not-404 rule corrected; requirement traceability established; design gaps recorded |
