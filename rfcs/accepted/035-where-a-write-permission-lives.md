# RFC 035: Where a write permission lives

**Status**: **Accepted** 2026-12-10 by the owner — "Yes. Accepted." — on the
document as proposed the same day, unamended. *Proposed 2026-12-10 by the
architect.*
*Accepting it authorizes the one decision in the Summary, the helper's shape
in `§2` including its personal-project branch, the `403`/`404` split, the
unrendered controls in `§3`, the reversal in `§4`, and the three phases in
`§7` — and it authorizes `§8`'s refusals as decisions too: no new role, no
per-field permission, no change to `find_accessible`, no storage-layer
authorization.*
*This is **release-cycle entry criterion 1 for `0.79.0`'s first leg**, now
met. The owner authorized the release's sequence the same day — this leg, then
`RFC 034`'s conversation — and **neither decision is the cut**, which is exit
criterion 7.*
*The implementer may start when criterion 3 is met — handoffs under
`rfcs/handoffs/078-…/`, whose `README.md` must name an accepted RFC's path for
`DOCS-011`'s `entry_criterion_scan` to pass. That series is governed by **two**
accepted RFCs: this one for its first units, `RFC 034` for the conversation.*

**Citation rule, as in `RFC 034`**: a bare `§x` is **this document's** section.
Every reference to the requirements baseline is written
`requirements.md §x` in full. `SPEC §x` means the external Japanese
specification and appears only where that document is meant.

**Scope note, stated once.** This RFC decides the **shape** of a permission
check. It is deliberately not a description of any route's current behaviour:
the measurement that prompted it is in the architect's private record, and
`.github/SECURITY.md` governs when and how such a thing becomes public — *"the
date of the fix release"*, which is this release. Nothing here is an
invitation to read a gap out of it, and a reviewer who wants the measurement
should ask the owner rather than infer.

## Summary

**One decision.** This project already has a capability predicate
(`TeamRole::can_write()`), an error for refusing a write (`AppError::Forbidden`),
and a **written convention** for using them, recorded on
`peisear_storage::teams::role_for`:

> *"Handlers call this to learn the actor's role, test `can_manage_team()` or
> `can_write()`, and then write."*

The decision is that **every write route applies that convention through one
named helper, rather than each route remembering to apply it**, and that the
project's read check keeps meaning exactly what its name says.

- `projects::find_accessible` means **may read**. Unchanged, in name and in
  SQL.
- A new web-layer helper means **may write**. It applies the documented
  convention — `find_accessible`, then the actor's role, then
  `can_write()` — in one place, with the personal-project branch written out
  rather than implied.
- Every handler that writes project content, or renders a form whose only
  purpose is to write it, calls the helper. Every handler that reads keeps
  calling `find_accessible`.
- A refusal is `403`, matching the only precedent this product has for this
  refusal. Concealment of a project the actor cannot reach at all stays `404`,
  unchanged, per `requirements.md §7.1`'s matrix and `FR-TEAM-004`.
- The write controls a refused actor cannot use **are not rendered**, by the
  same means the sprint plan already uses.

## 1. What was measured

**The census is of call sites, read one at a time**, not of behaviour observed
at runtime; `§6` states what that leaves open.

**`projects::find_accessible` has 19 call sites in `peisear-web/src`**
(23 `grep` hits, four of them prose in doc comments — `requirements.md`'s
own lesson from series `077`, rule 12: separate code from comment and say
which you counted). By the handler that holds them:

| File | Sites | Handlers |
|---|---|---|
| `handlers/issues.rs` | 13 | `project_detail`, `health_indicator_basis`, `new_page`, `create`, `new_sub_issue_form`, `create_sub_issue`, `render_detail_or_edit`, `update`, `delete_confirm`, `delete`, `apply_status_change`, `apply_schedule_change`, `change_schedule_move` |
| `handlers/projects.rs` | 4 | `edit_page`, `update`, `delete_confirm`, `delete` |
| `handlers/calendar.rs` | 1 | `project_page` |
| `handlers/sprints.rs` | 1 | `assign_issue` |

**`TeamRole::can_write()` (`peisear-core/src/lib.rs:2242`, `Admin | Member`)
has five gates and one view flag**, all outside `issues.rs`:

- `sprints.rs:652`, `:878`, `:957` — three mutation gates, each
  `AppError::Forbidden`.
- `sprints.rs:789` — `can_move`, the flag that stops a non-writer being shown
  controls they cannot use. `:768` records the one route deliberately without
  a gate and why.
- `projects.rs:52`, `:106` — one filter and one gate.

**And `issues.rs` calls it nowhere.** Zero occurrences in 2,673 lines, against
13 `find_accessible` sites of which, by reading each handler:

- **two are pure reads** — `project_detail`, `health_indicator_basis`;
- **one is mixed** — `render_detail_or_edit`, read in detail mode and a write
  form in edit mode;
- **three render a form whose only purpose is a write** — `new_page`,
  `new_sub_issue_form`, `delete_confirm`;
- **seven write** — `create`, `create_sub_issue`, `update`, `delete`,
  `apply_status_change`, `apply_schedule_change`, `change_schedule_move`.

**Two surfaces already comply, by two different routes**, which is why this
RFC is about one surface and not an audit:

- **Project writes are scoped in SQL**: `projects::update_guarded` and
  `delete_guarded` both carry `WHERE id = ? AND owner_id = ?`, so a non-owner
  reaches neither. `projects::delete_confirm` adds an explicit
  `project.owner_id != user.id → NotFound` *after* `find_accessible`, with a
  doc comment explaining that it exists to match the storage scope exactly.
- **Sprint writes follow the convention**: `assign_issue` calls
  `find_accessible`, then `role_for`, then `can_write()`, refusing with
  `Forbidden` — and `sprint_plan.rs:552`'s
  `viewer_gets_read_only_plan_and_403_on_post` pins both halves, the `403`
  and the absent controls.

**So the convention, the predicate, the error and the precedent all exist.**
What does not exist is a single place to apply them, which is the whole of
this RFC.

## 2. The decision

A helper in the web crate — authorization lives at the handler layer in this
codebase by design, which `requirements.md §10.3` settled and re-settled:

```rust
/// May this actor *write* project content? The documented convention
/// on `teams::role_for`, applied once. `find_accessible` keeps meaning
/// "may read" and is unchanged.
pub(crate) async fn writable_project(
    db: &Pool,
    project_id: &str,
    user_id: &str,
) -> AppResult<Project> {
    let project = projects::find_accessible(db, project_id, user_id).await?;
    match project.team_id.as_deref() {
        // Personal project: `find_accessible`'s own `WHERE` already
        // proved `owner_id = user_id`. There is no role to consult,
        // and consulting one would refuse the owner.
        None => Ok(project),
        Some(team_id) => match teams::role_for(db, team_id, user_id).await? {
            Some(role) if role.can_write() => Ok(project),
            _ => Err(AppError::Forbidden),
        },
    }
}
```

**The personal branch is the part worth writing out.** `role_for` returns
`None` for a project with no team, so a helper that refused on `None` would
refuse every personal project's own owner. The sprint handlers do refuse on
`None` and are right to, because a sprint always belongs to a team; an issue
does not. **A helper that got this wrong would be a worse defect than the one
it replaces**, and it is the reason this is a stated decision rather than a
line of code in a handoff.

**Who calls it**: the seven writes, the three write-rendering `GET`s, and
`render_detail_or_edit` **in edit mode only** — detail mode stays a read.
`sprints::assign_issue` may adopt it in place of its open-coded sequence,
which is a simplification and not a behaviour change; `projects.rs`'s four
sites keep their owner scope, which is narrower than `can_write()` and must
stay narrower.

**What a refusal returns.** `403`, because the actor can reach the issue and
is being refused one action on it — the sprint plan's precedent, and the
honest answer. `404` stays the answer for a project the actor cannot reach at
all: that is concealment, it is `FR-TEAM-004`'s, and nothing here touches it.

**The `RACE-003` window is accepted here too**, on the same reasoning
`role_for`'s own doc comment gives: the role is read point-in-time, a change
committed in the gap is not seen by the action in flight, and closing it would
mean holding a write lock across a handler body. This RFC inherits that
acceptance rather than reopening it.

## 3. The half a user sees

A control that is rendered and then refuses is the confusion the owner's own
standing criterion forbids — *"APIs and UI/UX **for users not to be confused
or misunderstand** are also very important."* **No `requirements.md §1.6`
principle is cited for this**: principle 2 is *Minimal by Default* and
principle 6 is *Privacy-aware*, neither of which is about a control that
refuses, and an earlier draft of this section cited principle 6 wrongly. The
authority here is the owner's sentence and the precedent below. So the same change threads a
**`can_write` flag** into the issue views and renders no write control without
it: no edit link, no status control, no delete, no sub-issue form, no schedule
control. The precedent is `can_move` (`sprints.rs:789`), and its test asserts
both halves — the refused `POST` **and** the absent form.

**The server refusal is the security property; the hidden control is the
design property. Both are in scope, in that order** — a handoff that delivers
only the second has delivered nothing, and one that delivers only the first
has delivered something a user will walk into.

## 4. What else was considered

- **A write-scoped sibling in storage** — `find_writable`, with
  `role IN ('admin','member')` in the `WHERE`. **This was the architect's
  recommendation to the owner before the census and is withdrawn by it**: it
  would put the role rule in SQL while `TeamRole::can_write()` is its declared
  home, giving one rule two homes and hardcoding today's answer in SQL text. A role added later would be correct in Rust and wrong in
  SQL. *Reported as a reversal rather than quietly replaced.*
- **The convention repeated at each site**, as `sprints.rs` does it. Correct
  wherever it is written, and the reason this RFC exists is that a rule a
  handler must remember to re-apply is a rule that a new handler copying its
  neighbour will not have. One helper is one grep.
- **Storage-layer enforcement**, per `SPEC §11.5.4`. `requirements.md §10.3`
  already decided this, twice: the barrier is the handler layer, and the
  remedy it wants is an identity newtype that touches every handler
  signature and is not scheduled. Not reopened here.

## 5. Requirements

**No new requirement.** `FR-TEAM-002` already states the roles carry
*"increasing restriction on mutation"*; this change is that requirement being
true of one more surface, not a new one.

**The release that carries this change also reconciles the record** —
`FR-TEAM-002`'s status, a `requirements.md §10` register entry, and a
`CHANGELOG` line that says what changed rather than *"improved permissions"*.
**Their text is written at the cut and not here**, because `.github/SECURITY.md`
sets when it becomes public and the owner authorized that sequence on
2026-12-10. *An RFC that scheduled the words would publish them early.*

## 6. Bounds

- **The census is a reading, not a run.** Every classification above comes
  from reading the handler that holds the call site. No request was issued
  against a running instance for this document, with one exception the
  architect holds privately. **A handoff must therefore assert the refusal
  with a test rather than with this RFC's table.**
- **It covers `peisear-web/src` only.** The other eight matches in the
  workspace are tests and one doc comment in `peisear-storage/src/lib.rs`;
  no other crate calls the function. Nothing was measured about any surface
  that does not go through it.
- **`requirements.md §7.1`'s matrix was taken as the specification, not
  verified line by line.** It names three refusals for the viewer role on an
  issue; this RFC's helper covers every write route, which is a superset, so
  the matrix is satisfied without the matrix having been audited.
- **`can_write()` is `Admin | Member` today.** If a role is ever added, this
  helper is the one place that has to be reconsidered — which is the property
  `§4` chose it for.

## 7. Phases

1. **The helper, the call sites, the `403`, and the tests.** Series `078`'s
   first unit, **before** `RFC 034`'s conversation, because `FR-COM-001`
   delegates to the issue's own check and would otherwise inherit it unfixed.
2. **The `can_write` flag and the unrendered controls**, with a test
   asserting both halves on one surface, as `sprint_plan.rs` does.
3. **`RFC 034`'s conversation**, unchanged by this RFC except that it now
   delegates to a check worth delegating to.

*Which release these land in is `ROADMAP.md`'s to say, per `rfcs/README.md`.
The owner authorized the sequence on 2026-12-10; the row is updated with it.*

## 8. What this does not do

- **No new role, and no per-field permission.** `can_write()` is one bit.
- **No change to `find_accessible`** — not its SQL, not its name, not its
  meaning. `ordering.rs:390`'s
  `find_accessible_succeeds_through_team_membership_alone` keeps passing
  unchanged, and that is a property worth keeping: the read check is correct.
- **No change to the project or sprint paths that already comply.** The
  `owner_id` scope on project writes stays, and stays narrower.
- **No storage-layer authorization** (`requirements.md §10.3`), and no
  identity newtype.
- **No audit of surfaces that do not call `find_accessible`.** Out of scope
  and unmeasured — stated rather than implied.
- **No reproduction of any current behaviour, here or in any handoff.**
