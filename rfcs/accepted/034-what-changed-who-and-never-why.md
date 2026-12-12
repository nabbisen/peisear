# RFC 034: What changed, who, and never why

**Status**: **Accepted** 2026-12-10 by the owner — "Yes. Accepted." — on the
document as it stands after **two withdrawals made before acceptance**, both
on his second philosophy review: the notification trigger with `FR-COM-003`
(`§6`), and the `kind` column (`§2.4`). *Proposed 2026-12-10 by the architect,
accepted the same day.*
*Accepting it authorizes the four decisions in the Summary, the two
requirements in `§7.1`, the four amendments in `§7.2`, and the two phases in
`§8` — and it authorizes the **absences** as decisions too: no notification,
no kind, no second table, no moderation path, no search indexing.*
*This is **release-cycle entry criterion 1 for `0.79.0`**, now met: the
governing RFC is in `rfcs/accepted/`. The row was authorized 2026-12-10 with
the instruction that each of its elements be verified against his philosophy,
which is a different decision from this acceptance — and **neither is the
cut**, which is exit criterion 7 and still outstanding.*
*The implementer may start when criterion 3 is met — handoffs under
`rfcs/handoffs/078-…/`, whose `README.md` must name this file's path for
`DOCS-011`'s `entry_criterion_scan` to pass.*
**The one question this RFC handed up is now answered.** `§9`'s rider —
whose scheduling reason died when `§6` withdrew the trigger — was ruled on by
the owner **2026-12-11: it stays**, after the unit had already landed, so the
question he answered was whether to revert it. `§9` records the reasons and
the measured cost. Nothing else in this document is open.

**One post-acceptance correction, 2026-12-10, by the architect**, made while
opening that series and reported to the owner the same day: `§2.2` rested on
the premise that a comment could *inherit the issue's own answer* about who
may write, and `§7.1`'s `FR-COM-001` carried an acceptance clause built on a
role list. **The premise was not measured before it was written.** The rule is
now expressed by **delegation** — whoever may modify the issue may comment on
it — which is correct whatever the issue routes enforce, and the clause that
depended on the role list is withdrawn. *The measurement behind this is in the
architect's private record, not here, because what it found about an existing
route is the owner's to decide how to record* (`§11`'s last bound).
*Numbered 034, re-derived from the folders rather than trusted: `000`–`013` and
`015` in `done/`, `014`, `016`–`022` and `024`–`033` in `accepted/`, `023` spent
with no file anywhere, `archive/` empty — `033` is the highest number used and
`proposed/` was empty when this was filed.*
**Author**: the architect. **Supersedes nothing.**
**How to read a section reference here.** A bare `§x` is **this document's**
section. Where this document happens to have a section with the same number as
the one being cited, the specification's is written out — `requirements.md
§6.2`, `requirements.md §7.1`, `requirements.md §11` — because this RFC cites
that document on nearly every page and *"§6.2"* would otherwise mean two
things in one file. External-design sections (`§17.4`) and compliance-register
entries (`§10.5`) collide with nothing here and stay bare.
**Proposes two new requirements** — `FR-COM-001` and `FR-COM-002`, a new area
code in the `FR` class — **and amends three existing
sections**: `requirements.md §6.2` (event capture, twice — once for its subject and once for a
stale pointer), `§6.4` (retention: what it does *not* cover), and `requirements.md §11` (the
*Comments* row leaves the deferred table).
**Answers the five axes the owner named on 2026-12-05** — roles, workflows,
kinds, purposes, lifecycle — in `§2`, one subsection each, **and the
enumeration of kinds is treated as one of the questions rather than as given**.
**Two things this document first proposed are withdrawn, 2026-12-10, before
acceptance, on the owner's second philosophy review** — *"I did not understand
what your concern was. Consider carefully with my fundamental philosophy."*
The **notification trigger** and `FR-COM-003` with it (`§6`), and the
**`kind` column** (`§2.4`). Both were the architect's own additions and both
were structure added before the design needed it — **but not for the same
reason, and saying so would be the tidier claim rather than the true one.**
The `kind` column was bought with a **future-cost argument**, which is
literally the instrument the owner's first verification instruction removed
from the `0.79.0` row. The trigger was not a cost argument at all: it was
**built ahead of any evidence of the harm it addressed**, and what it cost was
not initial work but the **reliability of a surface that is reliable today**
(`§6.3`). The withdrawals are recorded in place rather than deleted, with what
replaced them.
**Related**: `requirements.md §6.2` (`BRIEF §4.1`'s event list), `requirements.md §11`'s *Comments* row
(`KICK §3.3`, optional) and its *Webhook channel* row (Phase 2),
`FR-NTF-001`/`FR-NTF-002`/`FR-NTF-003`/`FR-NTF-006`/`FR-NTF-009` (the
notification contract — which `§6` decided to leave untouched rather than
honour by extension),
`FR-TEAM-002` (the role model), `FR-TEAM-005` (*"a management role, not an
oversight role"*), `requirements.md §7.1` (the permission matrix), `§7.3`/`NFR-CONC-005` (the
optimistic lock), `§17.4` and `RFC 010` (how an irreversible action is
confirmed here), `RFC 008`/`§10.4` (`FR-HLT-007`'s deferred history limb),
`§10.5` (`RFC 002` dropping `due_date`), `§10.25`/`§10.29` (unbreakable user
text; an `ORDER BY` that does not determine an order), `PG-004` (the `rowid`
surrogate), `MDB-001` (the drift guard's allow-lists), `NTF-001` (a declared
kind with no emitter), `RFC 019` (a fact stated once, in one home).

---

## Summary

This product records **what** changed and **who** changed it, and has nowhere
to put **why**. That is the whole subject. An issue carries a title, a
description its author wrote once, a status, an assignee, an effort estimate
and a position in a sprint; everything that happened to it afterwards is five
kinds of event row, and a human reason for any of it lives in somebody's
memory or in another product.

The increment this RFC governs gives a reason somewhere to live: **a
chronological conversation on the issue itself, written by the people who may
already write to that issue, read by the people who may already read it.**

Four decisions carry the weight, and each of them is a decision not to build
something:

1. **The comment event is not written to `issue_events`, and its `CHECK`
   constraint is not widened** (`§3`). Every one of the **20** production
   reads of that table filters `event_type = 'status_changed'`; four of the
   five kinds it is written with have **no reader at all**. Widening the
   constraint would mean this project's first table rebuild in a migration, on
   its default backend, against an append-only history table, to write a row
   nothing selects — and the only thing it would buy is a surviving trace of a
   comment its author deleted, which is an oversight artefact in a product
   whose own requirements say administrative authority is *"a management role,
   not an oversight role"*.
2. **A comment is not editable** (`§4`). It is deleted by its author behind
   the server-rendered confirmation `§17.4` already requires for actions the
   interface cannot reverse, and there is no edit, no `edited_at`, no
   tombstone, and no second lock surface. Threading is out of scope, so a
   deleted comment leaves no dangling reply.
3. **No kinds ship — not a vocabulary, and not a column to hold one**
   (`§2.4`). A kind must change behaviour — give the thing a closing
   condition, a trigger, or a retrieval path — or it is a label. By that test
   *report* fails outright, *question* earns a later increment as the only
   kind with a closing condition of its own, and *decision* waits on search
   coverage. **The `kind` column this document first proposed is withdrawn**:
   a column written by nothing but its default is not a design, and `§1.3`'s
   own measurement says adding one later is a plain `ALTER TABLE ADD COLUMN`,
   which four migrations in this repository already do. Only *constraint*
   alteration is hard here, which is decision 1's subject.
4. **No notification, and the trigger is withdrawn from this increment**
   (`§6`). Every kind this product sends today is a reminder of something the
   user can also see on `/today`, so the 24-hour cooldown drops a *second*
   telling. A conversation's fact is visible nowhere else, so the same
   cooldown would drop **the only signal, silently and without a record** —
   making the inbox's rule *you will be told, except when you will not*. The
   kind whose condition **persists**, and which the cooldown therefore
   throttles honestly, is *question* — so the trigger belongs with that kind,
   not with the plain conversation.

The schema this adds is **one table** (`§5`). That is a consequence of the
four decisions, **not a reason for any of them**, and `§5.5` says why a count
could never have governed this: the table-count ceiling the `0.79.0` row
carried would have been **met** by the version of this design that widens the
`CHECK` and rebuilds `issue_events` on SQLite — the one dangerous thing the
increment could have done.

---

## §1 — What exists today, measured at source 2026-12-10

Against `main` at `921b097`, working tree clean.

### §1.1 Nothing answers *what happened to this issue* — including the thing the row said does

**The `0.79.0` row's first design property reads "the history pane already
answers it". There is no history pane.** Measured: `issue_events` is named in
**0** files under `crates/peisear-web/src/` — no handler, no component, no
template reads it. Every read is a storage-layer indicator query, and
`requirements.md` `§10.4` records the reason in its own words: `FR-HLT-007` is
met *"on two limbs of three"* and **history is deferred**, because an
indicator's history is a time series which for a one-contributor project is
that person's own, suppressed by `NFR-PRIV-007`.

So the hazard the property exists to prevent **inverts**. A conversation on an
issue would not be a *second* place answering what happened to it; it would be
the **first** — and the risk is the opposite one: that a conversation becomes
the de facto history while four of the five recorded event kinds stay
invisible. `§2.1` states the purpose that keeps those two apart, and `§10`
records that this RFC does not build the history surface.

**This is the row's own claim corrected by measurement, not a disagreement
about design.** It was carried from the scoping, where it read as self-evident.

### §1.2 Every read of the event log filters one kind, and four kinds have no reader

**20** production reads of `issue_events`, counted twice — by reading each one
and again with `grep -c` per file, across five modules — `project_health.rs` (3),
`user_burnout.rs` (9), `personal_metrics.rs` (6), `sprints.rs` (1),
`issue_events.rs` (1), plus the two `in_progress_seconds_for_issue` call sites
in `personal_metrics.rs:167` and `user_burnout.rs:350`, which call a helper
rather than read the table themselves. **All 20 filter
`event_type = 'status_changed'`.** Not one of them reads the table without
that predicate.

Two consequences, and they point in opposite directions:

- **A new event kind cannot perturb any existing indicator.** That is a
  measurement, not an assumption — there is no unfiltered read for a new row
  to leak into.
- **`created`, `assignee_changed`, `effort_changed` and `deleted` are written
  and read by nothing.** The write sites are real (`issues.rs:239`, `:311`,
  `:493`, `:508`, `:522`, `:624`, `:787`) and the five `kind` constants
  (`issue_events.rs:25`–`29`) mirror the migration's `CHECK` exactly. The
  table is written with five kinds and consumed for one.

### §1.3 The event log's own comment promises what its constraint forbids — and the project already decided this question the other way, twice

`0006_issue_events.sql` carries, in its schema rationale:

> Future event types ('priority\_changed', 'title\_changed', etc.) land
> additively without schema change.

**They do not.** Thirty-seven lines further down the same file (`:56`
against `:93`) it writes
`event_type TEXT NOT NULL CHECK (event_type IN ('created', 'status_changed',
'assignee_changed', 'effort_changed', 'deleted'))`, and the three backends are
**identical** on this point — verified in `migrations/`,
`migrations-postgres/` and `migrations-mariadb/` `0006`, which differ only in
key and timestamp types. A sixth value is refused by the constraint, and
SQLite cannot alter a constraint at all.

**The same question was answered the other way four migrations later, with its
reasoning written down.** `0010_notifications.sql` on `notifications.kind`:

> Kept as a free-form TEXT (not an enum) because new kinds ship continuously
> and a CHECK list would be brittle. The application owns the kind
> vocabulary.

And `peisear-core`'s `kind` module says the same from the code side: *"Free-form
strings in the database (so new kinds don't require a migration)."*

**And the project has already priced a SQLite rebuild and declined it.**
`0021_updated_at_millisecond_precision.sql`, in *What this migration
deliberately does not touch*: changing the `DEFAULT CURRENT_TIMESTAMP` on 19
`updated_at` columns *"would mean twelve table rebuilds (SQLite cannot alter a
column default without one)"*, and it chose not to. So the `0.79.0` row's fact
— **this project has never rebuilt a table in a migration** — stands, and it is
not for want of meeting the question: `0018_remove_issue_position.sql` removes
a column with a plain `ALTER TABLE issues DROP COLUMN position;`, and `0021`
weighed a rebuild explicitly and refused.

### §1.4 Nothing in this product can send a notification from a request

- **`DispatchTx` exists only inside `crates/peisear-web/src/jobs.rs`.**
  Created at `jobs.rs:73`, moved into `snapshot_loop` at `:83`, dropped at
  `:115` to close the channel. It is **not** in application state, and **0**
  handlers hold one. Every notification this product has ever sent was
  detected by a periodic tick comparing a prior snapshot against a current one.
- **The cooldown drops the event before anything is recorded.**
  `dispatch.rs:140`–`151` queries `last_dispatched_at_for_user_kind` and
  returns `skipped: Some("inside cooldown window")` — **before** the
  `notif_store::insert` at `:192`. So a suppressed notification leaves no
  inbox row and no audit row. `COOLDOWN_HOURS = 24`
  (`peisear-core/src/lib.rs:2162`), keyed on `(user_id, kind)`.
- **Exactly two kinds are emitted, and the `0.79.0` row spelled them wrong.**
  The emitted kinds are **`burnout_overload`** and **`burnout_stalled`**
  (`edge.rs`, two `detect_*_edge` helpers); the row's *"`overload_streak` and
  `stalled_assigned`"* are the metric field names
  (`overload_streak_days`, `stalled_assigned_max_days`) that feed them. The
  count of two is right. A **third** kind, `project_trend_decline`, is
  declared, labelled and linked with **no emitter** (`NTF-001`), and is named
  with its reason in `kind::all_user_facing()`'s own exclusion list.
- **Three guards already bind a new kind**, and a fourth rule rides with them:
  `peisear-core::notifications::enumeration_guard` (a new `pub const` must be
  in `all_user_facing()` or named in `KIND_EXCLUDED_FROM_ALL_USER_FACING` with
  a reason), `peisear-web`'s
  `every_declared_notification_kind_has_a_label` (a kind with no i18n label
  fails), and `peisear-notify`'s
  `edge::tests::every_emitted_kind_is_user_facing`. The rule:
  `PROJECT_TREND_DECLINE`'s own doc comment records that a kind absent from
  `all_user_facing()` has **no preference row**, so *Silence all* does not
  reach it and `FR-NTF-006`'s banner will not say everything is silenced.

### §1.5 What an issue's screen already is

- **SCR-11** (*Issue detail (read)*, `/projects/{id}/issues/{issue_id}`)
  composes **three** `<section class="card …">` blocks with an `<h2>` and an
  `aria-label` each — *Schedule move*, *Sub-issues*, and the sprint picker.
  A fourth block of the same shape is this increment's surface; the screen
  table in `external-design.md` has **32** rows (`SCR-01`–`SCR-32`) and needs
  no new one for it.
- **User text is plain and escaped.** Descriptions render as `{text}` through
  Leptos, with `maxlength="10000"` on the `<textarea>` at three sites. There
  is no Markdown renderer anywhere in the workspace, so a comment body
  introduces **no new rendering surface**.
- **Unbreakable user text has a convention**: `min-w-0` on the flex item plus
  `break-words` on the text, documented in `components.rs`'s module header and
  used **9** times in `components/issues.rs` alone (`§10.25`, `§10.26`).
- **Ordering has a convention too**: `ORDER BY …, rowid` — implicit on SQLite,
  and added as `BIGINT GENERATED ALWAYS AS IDENTITY` / `BIGINT AUTO_INCREMENT
  UNIQUE` on the nine tables that need it by `PG-004`'s
  `0023_rowid_surrogate_for_ordering.sql`, which exists in
  `migrations-postgres/` and `migrations-mariadb/` **only**, under a named
  exception in `migration_drift.rs`'s `POSTGRES_ONLY` and `MARIADB_ONLY`
  allow-lists. The reason is this exact hazard: SQLite's whole-second
  `CURRENT_TIMESTAMP` lets a burst of same-second rows *"read backwards"*.
- **16** tables, **no** comment table of any kind; **69** `.route(`
  registrations in `app.rs`; `peisear-i18n` ships English only
  (`NFR-LANG-005`) behind an exhaustive `MessageKey` enum, so every new string
  is a compiler-checked key.

---

## §2 — The five axes

The owner named five on 2026-12-05 and asked that they be *"considered very
carefully instead of taking a hasty way"*. One subsection each. Where a
document this repository holds decides an axis, it decides it — `§2.2` is
almost entirely `requirements.md §7.1` and `requirements.md §2` of the requirements, read rather than invented.

### §2.1 Purposes and goals — and the two this is not for

**The purpose: so that the reason for a change lives next to the work it
changed.** `issue_events` records that an issue moved to `in_progress` at a
time, by a person. Nothing in this product can hold *because the API we were
waiting on shipped* — and that sentence is the one a person returning to the
issue in March needs.

Two non-purposes, stated because each would quietly reshape the feature:

- **Not a status report.** `BRIEF §4.1`, through `requirements.md §6.2`, requires that
  indicators derive from **recorded events**; design pillar 3 is
  *Non-evaluative*. A hand-written account of progress is a second answer to a
  question the product answers by observation, and the first thing it would
  do is disagree with the indicators.
- **Not an indicator input.** No indicator derives from conversation, and this
  RFC proposes none. A count of who wrote most is evaluative in exactly the
  way `requirements.md §1.5`'s *Out of scope* list and pillar 3 refuse, and it would make
  writing something a user is measured by.

### §2.2 User roles — who may write, read and remove

**The rule is one sentence, and it delegates rather than enumerates:
whoever may modify an issue may comment on it, and whoever may read the issue
may read its comments.** Nothing about comments defines its own permissions.

| Role | On an issue they can reach | May read the conversation | May write | May remove |
|---|---|---|---|---|
| Anonymous | no access | No | No | No |
| Personal user | own project | Yes | Yes | own comments |
| Team viewer | per `requirements.md §7.1`: **Read** | Yes | **Whatever that route grants** | own comments |
| Team member | **Read/write** | Yes | Yes | own comments |
| Team admin | **Manage** | Yes | Yes | **own comments only** |

**Why the viewer row delegates instead of saying *No*.** `requirements.md
§7.1`'s matrix is the specification of who may mutate an issue, and
`requirements.md §2` adds that a viewer *"cannot mutate team content"*. **A
comment restating that list would make comments the only surface that asserts
it** — and a surface that asserts a rule its neighbours do not is the
confusion this philosophy forbids, in the form a user actually meets it: a
refusal here beside a control that works one card up. Delegation is also the
wording that stays true if the enforcement of that list ever changes, in
either direction, **without amending this requirement**.

*This replaced a flat "viewer: No" after acceptance. The original was written
from the matrix without measuring what the issue routes enforce — the
measurement, and what it found, is in the architect's private record and is
the owner's to decide how to record.*

Two further things this fixes rather than leaves implied:

1. **Comments add no permission of their own**, in either direction: they
   neither grant a reader a write nor withhold a write from someone the issue
   already grants it to.
2. **An admin has no authority over another person's words.** `FR-TEAM-005`
   requires the team screen to say, as fixed text, that admin is *"a
   management role, not an oversight role"*, and `requirements.md §2` calls its final row
   *"the single most important constraint in this document"*. Deleting
   somebody else's sentence is oversight. **The named consequence: this
   increment ships no moderation path**, and on a self-hosted instance the
   operator's database is the only remedy. That is stated here rather than
   discovered later, and `§10` records that a moderation design is not this
   RFC's.
3. **A personal project's conversation has one participant.** The feature is
   team-shaped; on a personal project it degrades to a notebook, which costs
   nothing and is worth knowing before anyone measures adoption.

### §2.3 Workflows — a communication sits inside the work

The owner's axis, taken literally: there is **no** surface where a
conversation is the subject. There is no conversation list, no `/messages`, no
project-wide feed, no unread centre.

- **One new section on SCR-11**, a fourth card of the shape the three existing
  ones have, below the sub-issues block: the conversation oldest-first, then
  the write form.
- **The write form is a plain `POST`**, no JavaScript — which also means the
  increment adds nothing to `§10.15`, the one gap this project has recorded as
  permanent (*"the shipped JavaScript is executed by almost no test"*), and
  nothing for `static_js_scan` to allowlist. `DEC-021` requires the no-JS path
  to ship first; here it is the only path.
- **No new route pattern**: the comment lives under the issue's own URL, so
  authorisation is the issue's authorisation and a reader who can reach the
  work can reach what was said about it. `§5.4` lists the two routes.
- **Nothing is collapsed by default.** Design pillar 2 (*Minimal by Default*)
  hides *secondary* information; the conversation is not information *about*
  the issue, it is part of it. The explainability panels pillar 2 governs stay
  where they are.

### §2.4 Kinds — the enumeration is the question, and this is the test

The owner named *a decision, a report, a question,* and *etc.* The *etc.* is
the reason this cannot be answered by adopting a list. So, the test, written
once:

> **A kind must change behaviour** — it must give the thing a closing
> condition, a trigger of its own, or a retrieval path. **A kind that changes
> nothing is a label**, and a label on a sentence is a decoration the writer
> has to think about and the reader has to interpret.

Applied to the three he named:

| Kind | What it would change | Verdict |
|---|---|---|
| **Report** | nothing | **Refused.** `§2.1`: progress is derived from events here, not reported. A *report* kind invites the second answer this product is built to avoid |
| **Question** | a **closing condition** — asked, then answered or withdrawn; and an unanswered one is a legitimate sustainability signal in a product that already notices stalling | **Earns a later increment**, and is the only kind that does. Its closing condition is also the honest answer to `§2.5`'s *closing* |
| **Decision** | a **retrieval path** — its whole purpose is being found later | **Waits on search.** `FR-SCH` indexes issues and projects; this increment does **not** index comments (`§10`), so a *decision* kind would promise findability the product cannot deliver |

**So the first increment ships one plain kind** — and ships it behind a `kind`
column the **application** owns, following `0010`'s decision and not `0006`'s
**and it ships no column to record one.**

*The first version of this document proposed `kind TEXT NOT NULL DEFAULT
'note'`, no `CHECK`, with the vocabulary owned by `peisear-core` — and
justified it by a future cost: that adding the column later would force
somebody to invent a value for every existing row. **Withdrawn 2026-12-10 on
the owner's second philosophy review, because that justification contradicts
this document's own measurement.*** `§1.3` is about altering a **constraint**,
which SQLite cannot do; adding a **column** is a plain `ALTER TABLE ADD
COLUMN`, which `0002`, `0003`, `0005`, `0011`, `0015` and `0016` already do
against `issues`, `users` and `projects`. And the retrofit question answers
itself: a `NULL` kind on an older row means *written before kinds existed*,
which is true and needs no invention.

**What is left is the rule rather than the reservation**: when a kind arrives
it arrives with the behaviour that earns it — a closing condition for
*question*, a retrieval path for *decision* — and that increment designs its
own storage, which may well not be one `TEXT` column. **A column with one
constant value is speculative structure bought with an initial-cost argument,
which is precisely the instrument the owner's first verification instruction
removed from the `0.79.0` row.** The same test, applied twice, removes the same
kind of thing twice.

### §2.5 Beginning, triggers, closing — a lifecycle that is the issue's

**Beginning.** A person writes on an issue. There is no *start a conversation*
action, because a conversation with no work attached is the chat surface
`requirements.md §1.5` puts out of scope.

**Closing.** A communication here has **no closing of its own; it inherits the
issue's.** The work is open, in flight, or done, and the product already says
which. Inventing a second state machine beside it would mean a conversation
that is *closed* on an issue that is *open*, which is a sentence no user should
have to interpret. What genuinely needs a closing condition is a **question**
— and that is `§2.4`'s reason for making *question* the kind that earns the
next increment rather than this one.

Two consequences, both decided:

- **A done issue still takes comments.** Refusing them would make *done* mean
  *sealed*, and the first thing anyone wants to say about finished work is
  that something is wrong with it. Reopening exists and is a separate
  decision (`DEC-053`).
- **A deleted issue takes its conversation with it** (`§5.3`).

**Triggers — none, and `§6` is the whole argument.** The increment's rule is
one sentence: **comments live on the issue, and the issue is where you read
them.** It is simple, it is true, and nothing silently fails to happen. A
notification was proposed and is withdrawn, because the only kind this
subsystem could carry honestly is one whose condition persists, and a plain
comment's does not.

**So this increment reaches a reader who opens the issue, and nobody else, and
that is stated as the bound it is.** Two things follow and both are the next
RFC's (`§6.5`): how a waiting communication reaches someone who is not
looking, and **mentions** — the only mechanism that would let a writer address
a third person, out of scope here (`§10`) and the caveat the scoping raised
against its own out-list.

---

## §3 — The constraint: `issue_events` is not widened, and the comment event lives in the comment

**Decision: a comment writes no row to `issue_events`. The `CHECK` constraint
is not widened, not dropped, and not enforced in code instead. No table is
rebuilt.**

The three options the `0.79.0` row handed to this RFC, priced:

| Option | What it costs on the default backend |
|---|---|
| **Widen the `CHECK`** to admit a sixth value | SQLite cannot alter a constraint: it means the create-copy-drop-rename rebuild SQLite's own `ALTER TABLE` procedure prescribes, on an append-only history table, **plus** the same change in `migrations-postgres/` and `migrations-mariadb/` |
| **Drop the `CHECK`** and enforce the kind set in Rust | **Identical cost.** Dropping a constraint is altering one; SQLite refuses both the same way. This option was offered in the row as the cheaper alternative and it is not cheaper at all |
| **Keep the comment event out of the table** | One new table, no `ALTER`, no rebuild, no constraint anywhere near the history log |

Cost is not what decides it, and must not be the argument. **Design does, and
the measurement in `§1.2` is the argument**: the only thing a widened
constraint would buy is a row that **no query selects** — 20 of 20 reads
filter `status_changed` — and the only thing that row would outlive is the
comment itself.

**Which is to say: the sole function of a comment event in `issue_events`
would be to preserve a trace of a sentence its author deleted.** Build it and
this product acquires its first record kept specifically because a user asked
for something to be gone — in a product whose requirements make *"a management
role, not an oversight role"* fixed text on a screen (`FR-TEAM-005`), whose
`§1.6` principle 6 is *Privacy-aware*, and whose `requirements.md §1.5` puts continuous
monitoring out of scope. The riskiest migration this project would ever
ship, to build the one artefact its own philosophy argues against.

**And the comment row is the record `requirements.md §6.2` asks for.** `requirements.md §6.2` requires that the
system *record* comment addition; a comment row carries its author, its issue
and the instant it was written, which is that event, stated once, in its own
home (`RFC 019`'s rule). Writing it in two places would create two records of
one fact that **can disagree** — and `§3`'s own argument is the case where they
would: the comment gone, the event remaining.

**What this decision does not claim.** It does not make the event log complete,
and `requirements.md §6.2`'s amendment in `§7.2` says what it says rather than more:
`issue_events` holds status-shaped history and the conversation holds
conversation, and a future unified timeline must read both. It cannot avoid
reading both in any case: `issue_events` has **no body column**, and
`previous_value`/`new_value` are the from-and-to of a changed field. Putting a
sentence in `new_value` would be the seam that reads clean and is not — the
column's own documented meaning, overloaded, in the table whose 20 readers all
assume otherwise. **It is refused explicitly here so that nobody has to decide
it again at implementation time.**

---

## §4 — Editable, retained, deleted

### §4.1 A comment is not editable

**Decision: no edit. No `edited_at`. No edit form.**

- **A silent edit changes the meaning of what is already written below it.**
  That is the `§1.7` family of harm — a user misunderstanding something
  through no fault of their own — and it is undetectable by the reader, which
  makes it the worst shape of it.
- **Marking an edit does not dissolve the problem, it adds surface.** An
  honest edit needs the marker *and* the optimistic lock, because `§7.3` is
  unconditional: *"Every owned-entity mutation MUST carry the client's observed
  `updated_at`"* (`NFR-CONC-005`). So editability costs a column, a form, a
  second lock surface, a 409 path and a conflict string — for a sentence
  nobody has to publish in the first place.
- **Append-only is this product's own idiom** for anything that records what
  happened: `issue_events` is append-only by design, and the sprint record is
  captured at completion and discarded on reopen (`DEC-054`, `DEC-053`).

### §4.2 Deletion, by its author, behind the confirmation `§17.4` already requires

A comment may be deleted **by its author**, and by nobody else (`§2.2`).

`§17.4`'s rule is read as written rather than generalised: an interstitial went
to the four destructive actions that are **not reversible through the
interface**, and five reversible ones were deliberately left with none.
Deleting a comment is not reversible. So it gets the established shape — a
`GET` that names what will be deleted and a `POST` that does it — which means
**one new screen of a kind this project has three of** (`SCR-29`–`SCR-31`),
reusing `components/confirmation.rs`'s existing `ConfirmDeletePage`.

**That is not a violation of the `0.79.0` row's property (b).** A confirmation
interstitial is not a place a communication reaches a reader; it is the
project's settled answer to an irreversible action, and building a second
answer inline would be the *two mechanisms for one action* shape `§17.4`
closed.

**The row is removed, not tombstoned.** Threading is out of scope, so there is
no reply to dangle, and a tombstone would be a state to render, a string to
write and a decision to carry forever in exchange for marking a gap in a list
that is allowed to have gaps.

### §4.3 Retention: `requirements.md §6.4` is not widened, and that is the decision

`requirements.md §6.4` requires *audit-oriented logs* to have a defined retention period,
distinct from operational-improvement history, and has read *"Not defined"* at
**P2** since this document existed, with `RFC 005`'s proposed defaults of 30
and 90 days.

**A comment is neither.** It is not a log and it is not derived — it is content
a person wrote on purpose, and deleting it on a timer would destroy the one
thing this increment exists to keep (`§2.1`: the reason, still there in
March). So **comments have no retention period**, `requirements.md §6.4`'s subject is not
widened to cover them, and `§7.2`'s amendment says so **in `requirements.md §6.4` itself** —
because the failure mode the scoping named is real: an increment that ships
without deciding retention inherits an undefined default rather than a design,
and the next reader of `requirements.md §6.4` would have to guess whether its silence includes
the new table.

The honest cost, stated: **the table grows without bound**, in a self-hosted
product, bounded only by the fact that humans type the rows and by
`FR-COM-001`'s length limit. `requirements.md §6.4`'s own P2 question — a retention period for
the *audit* records it does govern — is untouched and still open.

---

## §5 — The conversation: schema, routes, and the one property each must hold

### §5.1 One table

`0026_issue_comments.sql`, in **all three** migration directories.

**The number is `0026`, not `0025`.** `migrations-mariadb/` already holds
`0025_update_of_fires_only_when_first.sql` (`MDB-006`, MariaDB-only), and
`migration_drift.rs` compares the three directories by **filename**, with
`POSTGRES_ONLY`/`MARIADB_ONLY` as the only permitted asymmetries. A `0025` on
two sides and a `0026` on the third fails that guard; `0026` on all three
passes it. Versions need not be contiguous: `migrations/` itself already
jumps `0022` to `0024` — `0023` is the two ported backends' own (`PG-004`)
— and that gap has shipped in every release since `0.71.0`, when
`0024_session_generation.sql` landed with `RFC 024`.

SQLite (`migrations/`):

```sql
CREATE TABLE issue_comments (
    id         TEXT PRIMARY KEY,
    issue_id   TEXT NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    author_id  TEXT NOT NULL REFERENCES users(id)  ON DELETE CASCADE,
    body       TEXT NOT NULL,
    created_at DATETIME NOT NULL
                 DEFAULT (strftime('%Y-%m-%d %H:%M:%f', 'now'))
);

CREATE INDEX idx_issue_comments_issue ON issue_comments(issue_id, created_at);
```

With, per backend: `VARCHAR(36)` keys and `DATETIME(6) … CURRENT_TIMESTAMP(6)`
on MariaDB; `TEXT` keys and `TIMESTAMPTZ … CURRENT_TIMESTAMP` on PostgreSQL —
the two engines whose defaults are already sub-second — **plus the `rowid`
surrogate** (`BIGINT GENERATED ALWAYS AS IDENTITY` / `BIGINT AUTO_INCREMENT
UNIQUE`) in the table body on those two, since `§5.2` orders by it and
`PG-004` put it on the nine tables that do.

**No `kind` column** — withdrawn with its justification in `§2.4`.

Six properties the schema must hold, each with its reason:

1. **No `updated_at`, no trigger.** Nothing mutates a row (`§4.1`), so the
   column would be a lock token for a lock that cannot be taken — and `0021`
   shows what a timestamp column costs once seven triggers depend on it.
2. **Millisecond precision from the start.** SQLite's `CURRENT_TIMESTAMP` is
   whole-second, and `0021` declined to change 19 existing defaults because
   *"SQLite cannot alter a column default without one [a rebuild]"*. This is a
   new table with no legacy, so it is defined right once — the same `strftime`
   expression `0021` put in its seven triggers, whose format `sqlx-sqlite`'s
   `chrono` decode already parses first.
3. **A determinate order** (`§5.2`), because `§10.29` is this project's own
   register entry for an `ORDER BY` whose terms do not determine one.
4. **`ON DELETE CASCADE` on both parents.** `issues.author_id` already
   cascades from `users`, so a departed user's issues go with them; their
   comments going too is the same trade one table over, and it keeps
   `author_id` `NOT NULL` so no screen ever renders an authorless sentence.
   Deleting an issue removes the conversation about it (`§2.5`) — unlike
   `issue_events`, whose `ON DELETE SET NULL` exists to keep an indicator's
   history, and no indicator reads this (`§2.1`).
5. **No body column anywhere else.** `§3`'s refusal of `new_value`.
6. **No column this increment does not read.** The withdrawn `kind` is the
   worked example; `§3`'s argument against a row nothing selects is the same
   argument one layer down.

### §5.2 Reading it

`SELECT … FROM issue_comments WHERE issue_id = ? ORDER BY created_at, rowid` —
oldest first, the order a conversation is read in, with `rowid` as the
tiebreak `PG-004` exists to provide and `§10.29` exists to demand. One query
per issue page, served by `idx_issue_comments_issue`.

*The one caveat, named because `0023`'s own comment names it*: SQLite reuses
the `rowid` of a deleted highest row, so the tiebreak can invert a pair —
which here needs two comments written in the same **millisecond** with a
delete between them, and the leading term is what makes that tie nearly
unreachable rather than the tiebreak. PostgreSQL's identity sequence and
MariaDB's `AUTO_INCREMENT` never reuse a value, so neither carries it.

### §5.3 Writing it: what a comment must not do

**A comment MUST NOT advance `issues.updated_at`.** That column is the
optimistic-lock token (`§7.3`, `NFR-CONC-002`), so a comment that bumped it
would make a 409 out of somebody else's open edit form — and `0006`'s own
rationale names this exact hazard from the other side (*"`updated_at` … is
overwritten by any row update"*). The insert touches one table and takes no
lock, because there is nothing to lock: a new row cannot conflict with a
stale read.

**And the issue page stays a read.** The withdrawn trigger (`§6`) needed
per-user read state, which meant the issue-page `GET` acquiring a write path —
on a single-writer default backend, in a product with a whole register family
about contention (`§10.30`, `§10.31`, `CAP-001`, `RACE-001`, and `0.78.0`'s own
subject), to power a notification the cooldown might then drop. With the
trigger withdrawn, **the hottest read in the product gains no writer**, which
is a robustness property rather than a saving.

### §5.4 Routes

Two, both under the issue's own path, taking the registration count from 69 to
**71**:

| Route | Method | Who | Shape |
|---|---|---|---|
| `…/issues/{iid}/comments` | `POST` | write access to the issue (`§2.2`) | validate, insert, `303` back to the issue |
| `…/issues/{iid}/comments/{cid}/delete` | `GET` confirms, `POST` deletes | the comment's author only | `§17.4`'s interstitial, `ConfirmDeletePage`, `SCR-33` |

`requirements.md §7.1`'s matrix gains both rows; `external-design.md`'s screen table gains
`SCR-33` and `SCR-11` gains the section. **No change to `/api/*`** — it is a
read-only JSON API for personal data (`FR-API`) and a conversation is neither.

### §5.5 Why the row's ceiling could not have governed this

The `0.79.0` row carried *"at most one new table"* until the owner's
verification instruction removed it. **This design satisfies it** — one table
— **and so would the version of this design that widens the `CHECK` and
rebuilds `issue_events` on SQLite**, which is the single dangerous thing the
increment could have done. A count cannot see the difference; the three
properties can, and `§3` is the property doing the work.

**The honest correction to this section.** Its first version argued the swap
was vindicated because the design needed a *second* table, which the ceiling
would have forbidden. That second table was the withdrawn trigger's read state
(`§6`), so the argument is gone and **the count and the properties now agree
on the number** — which is the point worth keeping: *they agreed and would
still have been wrong*, because the thing to check was never how many tables
there are. One table is where this landed, not what it was aiming at.

---

## §6 — The trigger, and why it is not in this increment

**Withdrawn 2026-12-10, before acceptance, on the owner's second philosophy
review.** The first version of this document proposed it as phase 3 and then
asked the owner to choose between phases 1–3 and phases 1–2 — **an open
question handed up in place of a decision, with the concern underneath it left
unstated.** This section is the concern, stated, and the decision it leads to.
`FR-COM-003` is withdrawn with it (`§7.1`), and so is the second table it
needed.

### §6.1 What was proposed

A notification kind `conversation_waiting` at `Info` severity, emitted by the
existing snapshot loop when a user had unread conversation on an issue they
author or are assigned, cleared when they opened that issue, backed by a
second table `issue_comment_reads(user_id, issue_id, last_read_at)` — shaped
so that `FR-NTF-001`'s edge rule and `FR-NTF-002`'s 24-hour cooldown were
**honoured rather than amended**. That much was right, and it is why the
proposal survived its own first review: it broke no requirement.

### §6.2 What it misses, measured 2026-12-10

**Every notification this product sends today is a second telling of
something the user can already see — and the first telling is the same
crossing, not merely the same number.** `components/me.rs:85`'s
`compute_read_first` builds `/today`'s **Read first** panel by testing
`overload_streak_days >= OVERLOAD_STREAK_WATCH` (`:92`) and
`stalled_assigned_max_days >= STALLED_WATCH_DAYS` (`:101`) — **the same two
constants the two emitters compare against** in `peisear-notify`'s
`edge.rs` — and both figures are rendered again lower on the page (`:499`,
`:536`). So when the cooldown drops one of those notifications — and `§1.4`
measured that it drops it **before any row is written**, leaving no inbox row
and no audit row — what is lost is a repeat of something the page this product
is built around is already saying in its own words.

**`conversation_waiting` would be the first kind whose fact is visible nowhere
else.** A sentence written to you sits on one issue page among all the issues
you are on, and **by this increment's own design there is no surface that
aggregates it** (`§2.3`: no feed, no conversation list, no unread centre). So
the identical cooldown behaves completely differently: it would not delay a
reminder, it would drop **the only signal there was**.

### §6.3 Why that is a design failure and not a cost one

The inbox is trustworthy today in a specific, simple way: **if nothing is
there, nothing crossed a threshold.** Every kind in it is edge-triggered on a
condition the user can confirm elsewhere, so the cooldown costs a repetition.

Adding a kind that is *usually* delivered replaces that rule with **"you will
be told, except when you will not, and nothing records which happened"** — and
a reader cannot tell *nobody wrote to me* from *I was throttled* without
opening every issue they are on, which is exactly the work a notification
exists to save. **That is the owner's second clause — *APIs and UI/UX for
users not to be confused or misunderstand* — failing on a surface that
satisfies it today**, and the confusion is of the undetectable kind: the user
has no way to discover that something was withheld.

**And it is worse than the absence it was meant to fix.** Without the
notification the rule is simple and true — *comments live on the issue, and
the issue is where you read them* — and `§2.3` puts the conversation on a page
its readers already visit. *Simple and clean rules are preferred as possible*
is the owner's own; this would have traded a true simple rule for a false one,
and bought the trade with a second table and a write on the product's hottest
read (`§5.3`).

### §6.4 The shape it should have, which is a later increment's

`§2.4`'s test already located the kind whose condition **persists**: a
**question**. An unanswered question is still unanswered tomorrow — which is
the shape this subsystem detects (a state, not an event), the shape the
cooldown throttles **honestly** (told once a day, and the thing is still true,
still visible, still actionable), and the shape whose *closing* is the owner's
own fifth axis rather than an invention.

A plain comment has none of that. It is an event, and **this product's
notification subsystem does not carry events** — `§1.4` is the measurement
(nothing can enqueue one from a request) and `§6.3` is why forcing it to would
cost more than it returns.

**So the trigger belongs with the *question* kind and not with the plain
conversation**, and that ordering falls out of the design rather than out of a
budget: the conversation, then the kind that has a closing condition, then the
trigger built for *that*. **Attaching a notification to this increment was the
architect's own addition**, and the owner's instruction to consider it against
his philosophy is what removed it.

### §6.5 What a later RFC must answer, so this is deferred and not merely dropped

1. **How a waiting communication reaches someone who is not looking** —
   without a per-comment ping (`§1.4`: four changes to a P0 and a P1, and the
   cooldown exemption turns the inbox into a stream) and without an
   *unreliable* kind (`§6.3`).
2. **Whether per-user read state is needed at all.** Once the condition
   persists, *answered* is a property of the **question**, not of each
   reader — so the second table may dissolve along with the problem it was
   invented for. **That possibility is itself the evidence that it was
   premature**, not merely unbuilt.
3. **Mentions**, which are the only mechanism that would let a writer address
   someone the work does not already name, and which are out of scope here
   (`§10`).
4. **Whether `all_user_facing()` and its three guards** (`§1.4`) are the right
   seam for a kind a user might want to silence per issue rather than
   per kind.

**Nothing in `§5` depends on any of this.** The increment is honest without
it, because the comment and not the notification is the delivery (`§2.5`) —
and the bound is stated rather than discovered: **this reaches a reader who
opens the issue, and nobody else.**

## §7 — Requirements

### §7.1 Proposed

**`FR-COM-001` — Issue conversation**
A user who may **modify** an issue MUST be able to add a plain-text comment to
it, bounded at the 10,000 characters the description field already carries,
and every user who may **read** the issue MUST be able to read its comments in
chronological order. **The comment routes MUST apply the same access check as
the issue's own mutation and read routes, and MUST NOT define a second rule.**
Comments MUST NOT be editable, and adding one MUST NOT advance the issue's
`updated_at`.
*Rationale*: `§2.1` — the product records what changed and who, and has
nowhere to record why.
*Source*: `KICK §3.3` (optional), `requirements.md §11`'s *Comments* row, `RFC 034`.
*Acceptance*: (a) `issue_comments` suite —
`a_user_who_cannot_reach_the_issue_gets_the_same_404_for_its_comments` (the
concealment `FR-TEAM-004` already requires, applied to the new routes) and
`a_comment_renders_on_the_issue_page_oldest_first`; (b)
`posting_a_comment_leaves_the_issues_updated_at_unchanged`, which asserts the
stored token byte-for-byte across the post; (c)
`a_body_over_the_limit_is_refused_and_the_input_is_preserved`, which is the
limit **and** `§7.4`'s form contract in one assertion.
*Clause (c) was first written as "body length bounded at 10,000 characters",
which is the requirement restated — `§9.5`'s own table lists "description ≤
10,000" as an example of a clause that **does not hold**. Caught before this
was filed, by reading the rule it had to satisfy rather than remembering it.*
*Status*: **Specified** (`RFC 034`). *Priority*: **P2**.

**`FR-COM-002` — A comment is removed by its author, and confirmed first**
A comment MUST be deletable by its author and by no other user, including a
team administrator, and the deletion MUST be confirmed on a server-rendered
screen before it happens.
*Rationale*: `§2.2` — `FR-TEAM-005`'s *"management role, not an oversight
role"* applied to the one content type that is attributable speech; `§17.4` —
the action is not reversible through the interface.
*Source*: `RFC 010`, `§17.4`, `FR-TEAM-005`, `RFC 034` `§4.2`.
*Acceptance*: `issue_comments` suite —
`an_admin_cannot_delete_another_members_comment` (403, and the row still
there), and `deleting_a_comment_confirms_on_a_screen_first` asserting the
`GET` interstitial names the comment and the `POST` performs it.
*Status*: **Specified** (`RFC 034`). *Priority*: **P2**.

**Corrected 2026-12-12, at `COM-003`'s review, before this entry is
transcribed into `requirements.md`.** Three parts of the text above do not
match what `COM-003` built, and two of the three are this document's own
errors rather than the implementation's. `COM-004` writes the corrected
text, not the text above; nothing shipped wrong, so this is a correction of
record, not a defect.

1. **"by its author and by no other user" is one condition short.**
   Removal requires authorship **and** write access to the project at the
   time of the request: `access::writable_project` runs before the
   author-scoped lookup, so an author demoted to viewer keeps no removal
   path. That follows from `§2.2`'s delegation, which this entry left
   implicit; `COM-003`'s round 2 made it observable, and the renderer now
   hides the control for exactly that actor. The shipped requirement must
   state both conditions.
2. **The refusal is `404`, not the `403` written above** — for a
   non-author, team administrator included. `§5.3`'s own convention is
   that the author scope lives in SQL, so a non-author's request finds no
   row and reads as `NotFound`; a `403` would confirm the comment exists
   to someone not entitled to know it. The implementation is right and
   this acceptance line was wrong. (`403` *is* the answer a demoted
   author gets, from the write-access check above it — a different actor
   and a different reason.)
3. **Neither test name above exists.** The shipped suite names them
   `a_team_admin_who_is_not_the_author_is_refused_the_same_way`,
   `an_author_removes_their_own_comment`,
   `the_interstitial_get_writes_nothing`, and
   `a_demoted_author_sees_no_control_and_the_route_still_refuses`. Cite
   the names the runner prints.

**`FR-COM-003` — withdrawn before acceptance, and no identifier is spent**
A third requirement was proposed here — *unread conversation is notified once,
not per comment* — and is **withdrawn 2026-12-10** with the trigger it
governed (`§6`). **No `FR-COM-003` is proposed**, so the number stays free
rather than entering `§0.5`'s permanent register as a `Withdrawn` row: an
identifier is spent when a requirement is **accepted**, and this one never
was. The design question it was an answer to is `§6.5`'s, and belongs to the
increment that ships the *question* kind.

*Recorded here rather than deleted, because a reader of `§6` should be able to
see what the withdrawal cost: one requirement that broke no existing one, and
a mechanism whose unreliability no requirement forbade.*

### §7.2 Amendments this carries

1. **`requirements.md §6.2`, its subject.** *Comment addition* moves from *"not yet applicable
   (no comment feature)"* to recorded — **by the `issue_comments` row itself**,
   which carries author, issue and instant, **deliberately not duplicated into
   `issue_events`**, with `RFC 034` `§3` cited as the reason and the
   consequence stated: deleting a comment deletes the record of it.
2. **`requirements.md §6.2`, its stale pointer.** The clause *"no deadline attribute until
   `FR-CAL-003`"* is wrong in its citation and right in its conclusion:
   `FR-CAL-003` has read **Implemented** since `0.23.0` and deliberately does
   not supply a deadline. It should cite **`§10.5`** — `RFC 002` dropping
   `due_date` from `SPEC §38.1`'s four date columns — and that entry's own
   revisit condition. **A stale cross-reference, not a defect: nothing shipped
   wrong.** It rides here because this release rewrites the line anyway, which
   is the `0.79.0` row's own reasoning.
3. **`requirements.md §6.4`.** One sentence: user-written content is not an audit-oriented log
   and has no retention period; the `issue_comments` table is named as outside
   this requirement's subject (`§4.3`). The P2 question it does govern stays
   open and untouched.
4. **`requirements.md §11`.** The *Comments* row leaves *Deferred and future requirements*,
   the way the RDBMS row did at `0.55.0`, with the same shape of note: it is no
   longer *"accepted in principle, deliberately not scheduled"*, and what
   remains deferred is named — kinds (`§2.4`), mentions, threading, digests,
   inbound e-mail, and search coverage. The *Webhook channel* row is
   **untouched**: this increment adds no channel, which is the `0.79.0` row's
   property (c).
5. **`requirements.md §6.1`** gains an *Issue comment* entity row; **`requirements.md §6.5`** the one
   migration; **`§7.1`** the two routes; **`§9.1`** the new suite;
   **Appendix A** the two statuses; **Appendix B** the `KICK §3.3`
   traceability. `external-design.md` gains `SCR-33` and a section under
   `SCR-11`.

---

## §8 — Phases, and their order

`rfcs/README.md`'s rule: an RFC states its phases and their order; which
release a phase lands in is `ROADMAP.md`'s to say.

| Phase | What | Why here |
|---|---|---|
| **1** | **The rider** (`§9`): give `peisear-notify`'s `postgres` and `mariadb` features a test that runs | **Independent of the rest** — a published crate with two features nothing exercises. Its original reason (the trigger would lean on this crate) was withdrawn with `§6`; `§9` records that |
| **2** | **The conversation**: `0026`, the storage module, the SCR-11 section, the two routes, `SCR-33`, the i18n keys, `FR-COM-001`/`FR-COM-002`, the `§7.2` amendments | The increment's subject, and the whole of it |

**Both in `0.79.0`. There is no third phase and no choice to make.**

*The first version of this section had three phases and ended by asking the
owner to pick between "phases 1–3" and "phases 1–2 only". **That was not a
question he should have been asked**: a phase the architect recommends and
simultaneously offers to drop is a concern that has not been stated, and
`§6` is that concern — once stated, it decides. The release sequence is the
architect's to bring ready; what the owner authorizes is the row, and what he
accepts is this document.*

---

## §9 — The rider: two features exercised by nothing

**The carried claim was *"three of its tests fail under postgres"*. It is true
and its framing was wrong**, corrected by measurement 2026-12-10:
`cargo check -p peisear-notify --no-default-features --features postgres` →
**exit 0**, and the same for `mariadb`. The three failures are
`tests/dispatch_integration.rs:65` hard-coding a `sqlite` URL that a
`postgres` build then **correctly refuses** —
`Bootstrap("this build was compiled with the postgres feature, but the URL
does not start with postgres:// or postgresql:// (got \"sqlite\")")`. **That is
the product's own bootstrap guard working as designed**, and *defect* would be
the wrong word for it.

**The harm is that the dispatch path has no test at all on two of three
backends of a published crate.** CI runs `cargo test -p peisear-notify`, which
is the default `sqlite` feature; 19 tests build under each of the other two
and none of them runs anywhere.

**Decision: give the two features the smallest honest test** — the URL comes
from the harness rather than from a literal, so each feature's dispatch path
is exercised against the backend it was compiled for, and the guard that
refuses a mismatched URL is asserted rather than tripped over.

**And the reason it was scheduled here has changed, which is recorded rather
than glossed.** The `0.79.0` row recommends it *"because the triggers axis is
about to lean on that crate harder than anything has"* — and `§6` withdrew the
trigger, so **that reason is gone.** What is left stands on its own and is
smaller: a **published** crate ships two features that nothing anywhere
exercises, and `peisear-notify` is where a later increment's trigger (`§6.5`)
will be built. It is no longer a consequence of this increment's design; it is
an independent gap the owner has already authorized for this release, and it
should be read that way rather than as something the conversation work
requires.

**Ruled on 2026-12-11: it stays.** The unit landed in `main` as `2cee365`
with its round 2 as `dea284d`, so the question put to the owner was no
longer whether to build the rider but whether to revert it, and the
recommendation he accepted was to keep it. The reasons of record, each
measured rather than argued: the unit ships **no product code** (the diff is
one test file and two `run:` lines; `dispatch.rs` is untouched), the gap is
real on its own evidence (`peisear-notify` is published at `0.78.0` with
both features selectable and neither exercised), it brings the one crate
that sat outside this project's real-server posture inside it, and the
recurring cost is **4.5s and 5.4s** of CI — measured in run `48686082335`,
inside two jobs that run 13 and 18 minutes and already own the service
containers those steps reuse. **So `§8` phase 1 ships in `0.79.0`**, and
this paragraph closes the only open question this RFC handed up.

---

## §10 — What this RFC does not do

- **It does not build the history surface.** `FR-HLT-007`'s history limb stays
  deferred on `§10.4`'s privacy reasoning, and `§1.1`'s correction is a
  statement about what exists, not a proposal to change it.
- **It does not widen, drop, or touch `issue_events`** in any way (`§3`), and
  it does not put a sentence in `previous_value`/`new_value`.
- **It does not ship kinds, nor a column to hold one** (`§2.4`): no
  *decision*, no *report*, no *question*, and no `kind` column — that column
  was proposed here and withdrawn.
- **It sends no notification** (`§6`), adds no notification kind, no read
  state, and no second table, and it leaves the issue page a pure read
  (`§5.3`).
- **It does not ship mentions, threading, digests, inbound e-mail, reactions,
  attachments, or a chat surface.** `requirements.md §1.5` already puts a chat surface out of
  scope; the rest are absent by this RFC's decision and are named so that
  their absence is readable as a decision.
- **It does not index comments in search.** `FR-SCH`'s scoping and its
  *"own scope"* privacy rule are their own design, and `§2.4` makes this the
  reason a *decision* kind waits.
- **It does not touch the notification subsystem at all** — no channel
  (`requirements.md §11`'s *Webhook channel* stays deferred), no amendment to `FR-NTF-001` or
  `FR-NTF-002`, no `DispatchTx` in application state, and no new kind for
  `all_user_facing()` and its three guards to carry.
- **It does not add a moderation path** (`§2.2`), and it does not give an
  administrator any authority over another user's words.
- **It does not change `/api/*`.**
- **It does not propose an indicator, a metric, or a snapshot field** derived
  from conversation (`§2.1`).
- **It does not define a retention period for anything**, including the audit
  records `requirements.md §6.4` does govern (`§4.3`).

---

## §11 — Bounds

- **Every figure in `§1` is a measurement of this repository at `921b097` on
  2026-12-10**, by reading each site rather than counting shapes: the 20
  `issue_events` reads and their predicates, the 0 references under
  `peisear-web/src/`, the 16 tables, the 69 routes, the three sections on
  SCR-11, the 9 `break-words` uses. Where the `0.79.0` row and the
  measurement disagree — the history pane (`§1.1`) and the two kind spellings
  (`§1.4`) — **the measurement is what this RFC uses**, and the row is
  corrected rather than quietly dropped.
- **No query in this document was executed against any database.** The schema
  claims are reads of migration files; the precision claims are `0021`'s own
  measurements, cited rather than repeated; the `postgres`/`mariadb` compile
  results in `§9` are two `cargo check` runs on 2026-12-10, which is a
  statement about compilation and not about behaviour on a real server.
- **`KICK §3.3` is cited and has not been read.** `§0.3` lists `KICK` among
  this project's Japanese source documents and `git ls-files` matches none of
  them; the citation travels through `requirements.md §11`'s *Comments* row, which is the
  authority this repository holds. The scoping that preceded this RFC recorded
  the architect escalating an external-document question the record already
  answered, and `§2` is written to need no document this repository lacks.
- **The five axes are answered from this repository and from the owner's words
  on 2026-12-05, not from a user study.** Nobody has used this feature,
  because it does not exist; `§2.4`'s test is a design rule, and the first
  real evidence about kinds will arrive after phase 2 ships.
- **`§6` is a decision not to build, argued from two measurements and one
  design rule.** The measurements are `/today`'s *Read first* panel testing the
  same two constants the emitters test, and the cooldown returning before the
  insert; the rule is that a notification whose fact is visible nowhere else
  cannot be throttled honestly. **What is not measured is how often the
  withheld case would actually arise** — that needs a running instance with
  real conversation, which is the evidence `§6.5` will have and this document
  does not. The decision is therefore reversible on evidence, and `§6.5` names
  what would reverse it.
- **The permission rule in `§2.2` is stated by delegation and was not derived
  from reading the issue routes until after acceptance.** What the routes
  enforce was measured 2026-12-10 while opening series `078`; the result is in
  the architect's private record and is deliberately **not** in this document,
  because it concerns an **existing** route rather than this increment, and
  **whether and when to record it in a public document is the owner's
  decision, disclosure being the first question rather than the second.** The
  delegation wording is correct either way, which is why this RFC needs no
  further amendment when he decides.
- **`§7.1`'s acceptance clauses name tests that do not exist yet.** They are
  written to `§9.5`'s rule — each names a function or an observable value
  rather than restating its requirement — and `§9.5`'s own limit applies: a
  named test asserting its requirement is a review question, which a clause
  cannot settle.
