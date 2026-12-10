# `PERM-001` — The rule in one place

**Governing RFC**: [`rfcs/accepted/035-where-a-write-permission-lives.md`](../../accepted/035-where-a-write-permission-lives.md)
— accepted by the owner 2026-12-10. `§2` is the decision this unit executes;
`§1` is the census it rests on and `§6` bounds that census as a **reading, not
a run**, which is why `§3` of this handoff asks you to assert the behaviour
with requests rather than with either document's table.
**Series**: [`078`](README.md). First of two units; `PERM-002` depends on it.

## §1 — The helper

New module `crates/peisear-web/src/handlers/access.rs`, declared in
`handlers.rs` beside the others. `RFC 035` `§2` gives the shape; reproduce its
behaviour, not necessarily its exact lines:

```rust
pub(crate) async fn writable_project(
    db: &Pool,
    project_id: &str,
    user_id: &str,
) -> AppResult<Project> {
    let project = projects::find_accessible(db, project_id, user_id).await?;
    match project.team_id.as_deref() {
        None => Ok(project),
        Some(team_id) => match teams::role_for(db, team_id, user_id).await? {
            Some(role) if role.can_write() => Ok(project),
            _ => Err(AppError::Forbidden),
        },
    }
}
```

**Three things about it are load-bearing.**

1. **The personal branch returns `Ok` without consulting a role.**
   `teams::role_for` returns `None` where there is no team, so a helper that
   refused on `None` unconditionally would refuse **every personal project's
   own owner** — a worse defect than the one this unit closes.
   `find_accessible`'s own `WHERE` has already proved `owner_id = user_id` on
   that branch; there is nothing left to check. `sprints.rs` does refuse on
   `None` and is right to, because a sprint always has a team. **Do not copy
   that branch from `sprints.rs` without this difference.**
2. **It returns the `Project`**, so a call site that needs the project does
   not fetch it twice.
3. **It is a point-in-time read and that window is accepted.** `RACE-003`, and
   the reasoning is in `teams::role_for`'s own doc comment: a role changed
   between the read and the write is not seen by the action in flight. **Do
   not try to close it**, and do not add a transaction around a handler body.

Give it a doc comment that says what it means (*may this actor write project
content*), names the convention it applies, and states the `RACE-003`
acceptance — working rule 7.

## §2 — Where it is called

**Measured call sites of `projects::find_accessible` in
`crates/peisear-web/src/handlers/issues.rs`, with the handler that holds each.
Verify every line number at source before editing** — a line number in a
handoff is a claim, and this project has shipped wrong ones.

**These seven write. All adopt the helper:**

| Line | Handler |
|---|---|
| 492 | `create` |
| 570 | `create_sub_issue` |
| 824 | `update` |
| 943 | `delete` |
| 980 | `apply_status_change` |
| 1228 | `apply_schedule_change` |
| 1382 | `change_schedule_move` |

**These three render a form whose only purpose is a write. All adopt the
helper**, because a form that cannot be submitted is `PERM-002`'s subject and
a form served to someone who may not write is this unit's:

| Line | Handler |
|---|---|
| 353 | `new_page` |
| 536 | `new_sub_issue_form` |
| 895 | `delete_confirm` |

**One is mixed — `render_detail_or_edit` (727).** Edit mode adopts the helper;
detail mode stays a read on `find_accessible`. The flag that distinguishes
them already exists in that handler.

**Three of those names are shared helpers, not route handlers, and that is
useful rather than awkward.** Measured callers: `render_detail_or_edit` (716)
has **two** (665, 698), `apply_status_change` (971) has **four** (1045, 1083,
1118, 1170), `apply_schedule_change` (1217) has **two** (1319, 1415). A helper
call placed in the shared function covers every route that reaches it, in one
place, which is this RFC's whole argument applied one level down. **So the
count of adopting call sites is eleven; the count of adopting routes is
larger, and this handoff deliberately does not state it** — the architect has
not verified the route-to-handler mapping in `app.rs` line by line, and a
number he has not measured is not a number you should test against. Derive the
route list from `app.rs` yourself and **state it in your report**; working rule
6.

**Two are pure reads and must not change** — `project_detail` (213) and
`health_indicator_basis` (322).

**Outside `issues.rs`**: `calendar.rs:202` (`project_page`) is a read and does
not change. `projects.rs`'s four sites keep their owner scope, which is
narrower. `sprints.rs:627` (`assign_issue`) already open-codes this exact
sequence; replacing it with the helper is an **optional** simplification — if
you take it, prove the behaviour is identical, including that it still refuses
on `None`, which for a sprint it must.

## §3 — How to prove it

A new test file, `crates/peisear-web/tests/write_permission.rs`. **Not
`auth_boundary.rs`** — that file's own header scopes it to personal-data API
endpoints under `SPEC §11.5`, and this is project-content authorization.

The harness already builds everything needed; `sprint_plan.rs:552` is the
model, including that `register_and_login` switches the cookie jar to the new
user's session.

1. **A viewer is refused on every route that reaches an adopting call site**,
   with the status `RFC 035` `§2` decided: **`403`**. One named test per
   route — not a loop whose failure names nothing. This is working rule 13 in
   practice: the assertion is the response, not either document's table.
2. **A member is still allowed** on every one of those routes. Without this, a
   unit that refused everyone would pass test 1.
3. **A personal project's owner is still allowed** on every one of those
   routes. This is `§1`'s load-bearing branch and the one a plausible
   implementation gets wrong.
4. **A non-member still gets `404`, not `403`.** Concealment is
   `FR-TEAM-004`'s and this unit must not convert it into a disclosure that
   the project exists. If any existing test asserts that shape, say which.
5. **`ordering.rs:390` passes unmodified.** Quote its result line. If you
   edited it, the read check changed and the unit is wrong.
6. **`cargo clippy --workspace --all-targets -- -D warnings`**,
   `cargo fmt --check`, and **the full per-crate suite** — real exit codes,
   captured, never `| tail`'d, which reports `tail`'s status. Read the
   `test result:` line for the verdict.
7. **Say what you did not check.** The census in `RFC 035` `§1` covers
   `peisear-web/src` only; if you looked no wider, say so.

## §4 — What this unit is not

- **It does not change `find_accessible`**, in any respect.
- **It does not render or hide anything.** Every view stays as it is; the
  controls are `PERM-002`.
- **It does not touch the project or sprint owner scopes**, and does not
  loosen them.
- **It does not add a scan**, a requirement, or a `CHANGELOG` entry. The
  series README says who owns each.
- **It does not describe current behaviour in its report** beyond the test
  results that prove the unit. The series README says why.
- **It does not bump a version, tag, or publish.**

## §5 — Reporting

Its own review-request package, a directory with a `README.md` as its entry
point. Report: the route list you derived from `app.rs`, how you
derived it, and the status each route returned for viewer, member and personal
owner; the real exit code of every gate and the
`test result:` line; whether you adopted the optional `sprints.rs`
simplification and what you did to prove it; and what you did not check. If
you improved on anything here, say so explicitly rather than leaving it in the
diff.
