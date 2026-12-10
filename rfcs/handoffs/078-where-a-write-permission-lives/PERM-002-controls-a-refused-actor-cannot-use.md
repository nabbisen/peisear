# `PERM-002` — Controls a refused actor cannot use

**Governing RFC**: [`rfcs/accepted/035-where-a-write-permission-lives.md`](../../accepted/035-where-a-write-permission-lives.md)
— accepted by the owner 2026-12-10. `§3` is the decision this unit executes.
**Series**: [`078`](README.md). Second of two units. **Depends on `PERM-001`**:
the flag this unit renders by and the refusal that unit enforces must agree,
and the only way to make them agree is to derive both from the same helper.

**The property, in one sentence**: *a write control is rendered only to an
actor the server would accept.* Not "mostly", and not "on the detail page".

## §1 — Why this is a unit and not a polish pass

A control that renders and then refuses is the confusion the owner's own
standing criterion forbids — *"APIs and UI/UX **for users not to be confused
or misunderstand** are also very important."* A viewer who is shown an edit
link, follows it, and meets a `403` has been told two different things by one
product.

**The precedent is in this codebase and it is exactly this shape**:
`sprints.rs:789` computes `can_move = role.can_write() && …`, the plan page
renders no move form without it, and `sprint_plan.rs:552`'s
`viewer_gets_read_only_plan_and_403_on_post` asserts **both halves in one
test** — the refused `POST` and the absent form. Copy that shape.

## §2 — What to thread, and where it lands

**One flag**, computed where `PERM-001`'s helper already answers the question,
carried into the view rather than recomputed in it. Do not call storage from a
component.

**The write controls on the issue surfaces, measured. Verify each line at
source** — these are claims, and `components/issues.rs` is 2,673 lines:

| Site | What renders there |
|---|---|
| `components/issues.rs:1812` | `edit_href` — the issue's edit link |
| `components/issues.rs:1816` | `delete_href` — the delete link |
| `components/issues.rs:1857` | `move_action` — `/schedule/move` |
| `components/issues.rs:1927` | the sub-issue creation form's action |
| `components/issues.rs:1650` | the sub-issue form's own action, on its page |
| `components/issues.rs:1105` | `status_form_action` — the shared status form |
| `components/issues.rs:1373` | the status control on the list surface |
| `components/issues.rs:1818` | the status control on the detail surface |

**So this unit spans three surfaces, not one** — detail, list and board all
render a status control, through `:1105`'s shared form and the two
surface-specific sites. **A unit that hides the detail page's controls and
leaves the list's has not delivered the property.** If your reading of those
sites finds a fourth surface, say so in your report and cover it.

**What must still render for a refused actor**: everything that is not a
write. The issue, its description, its status as a *value*, its sub-issues,
its schedule as a *value*, and the conversation when it exists. The sprint
plan's precedent is explicit about this — a viewer still sees the backlog;
they just cannot move anything. **Hiding information is a different and worse
failure than showing a dead control.**

## §3 — How to prove it

Extend `crates/peisear-web/tests/write_permission.rs` — the file `PERM-001`
creates — rather than starting another.

1. **One test per surface**, asserting **both halves** as
   `viewer_gets_read_only_plan_and_403_on_post` does: the control is absent
   from the body **and** the route refuses. Two assertions that cannot drift
   apart.
2. **The negative control**: a member on the same surface **sees** the
   control. A test that only asserts absence passes against a page that failed
   to render.
3. **A refused actor still sees the content** — assert at least one value the
   page must keep, per `§2`'s last paragraph.
4. **Assert on structure, not on a sentence.** Match the action or `href`
   (`/edit`, `/delete`, `/schedule/move`, `/sub-issues/new`, the status form's
   action), not visible copy — copy is translated and the vocabulary guard may
   rewrite it.
5. **`cargo clippy --workspace --all-targets -- -D warnings`**,
   `cargo fmt --check`, the full per-crate suite, and — because this unit
   edits rendered markup — the **browser-check and touch-target gates that
   read it**. Working rule 3: editing what a gate reads means running that
   gate. Real exit codes, captured; read the `test result:` line.
6. **Say what you did not check**, including any surface you decided was out
   of scope and why.

## §4 — What this unit is not

- **It does not change any server refusal.** `PERM-001` owns that. If you find
  a route this unit's flag says is refused and `PERM-001` allows, that is a
  finding to report, not a fix to make here.
- **It does not hide information**, only controls.
- **It does not restyle anything.** No class changes beyond removing a
  control, no layout work, no new component.
- **It does not touch the project edit link** (`components/issues.rs:49`).
  The series README says why and says to leave it.
- **It does not add a scan**, a requirement, or a `CHANGELOG` entry.
- **It does not bump a version, tag, or publish.**

## §5 — Reporting

Its own review-request package, a directory with a `README.md` as its entry
point. Report: each surface and what you asserted on it, both halves; which of
the eight sites above you changed and which you found already correct or
mis-stated; every gate's real exit code and `test result:` line; and what you
did not check. If you improved on anything here — including finding a surface
this handoff missed — say so explicitly rather than leaving it in the diff.
