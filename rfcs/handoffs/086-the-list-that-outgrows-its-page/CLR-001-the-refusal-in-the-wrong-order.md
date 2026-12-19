# `CLR-001` — The refusal in the wrong order

**Series** [`086`](README.md) · **Governing RFC**
[`042 §5.1`](../../accepted/042-the-list-that-outgrows-its-page.md) ·
**Depends on** `BND-001`.

## Why this unit exists

`sprints::assign_issue` (`crates/peisear-web/src/handlers/sprints.rs:619`)
validates **resource state** before it authorizes. Of the six handlers that
gate on `can_write()`, it is the only one that does. A member with read-only
rights who posts to it is told:

> *"sub-issues follow the parent's sprint — change the parent's sprint"*

**which is advice for something they also may not do.** They should be
refused, and told they are refused.

**This is not a security defect, and the RFC says why**:
`projects::find_accessible` (`projects.rs:89`) requires ownership of a
personal project or team membership and returns `NotFound` otherwise, so the
actor already holds read access and the facts disclosed are visible on their
issue page. **Do not write it up as a leak.** If your own measurement
contradicts that reading, **say so** — that finding would outrank this unit.

## What to do

Move the authorization block — `team_id`, `teams::role_for`, `can_write()` —
**above** the sub-issue validation.

**The personal-project validation stays ahead of `role_for`**, because a
project with `team_id: None` has no team role to read; that `Validation` is
the correct answer there and it is not a disclosure, since only the owner of
a personal project reaches it at all.

Order after the change:

1. `find_accessible` — membership or ownership, else `NotFound`
2. `team_id`, else `Validation` (personal projects have no sprints)
3. `role_for` / `can_write()`, else `Forbidden`
4. the issue, and the sub-issue refusal

## Proof required

- **One new test**: a read-only member posting to this endpoint gets
  `Forbidden`, on a **sub-issue**, so it fails on the old order and passes on
  the new one. Show it failing against the unchanged handler first — a test
  that passes before the fix is not evidence of the fix.
- `cannot_assign_sprint_directly_to_sub_issue`
  (`crates/peisear-web/tests/sub_issues.rs:432`) **still passes unchanged**.
  It acts as a writer, so the reorder must not touch it; if it needed
  editing, stop and report, because that would mean the reorder changed a
  writer's behaviour.
- `fmt`, `clippy --workspace --all-targets -- -D warnings`, full suite at
  `--test-threads=1`.

## What you must not do

- No change to any message string, and no new `MessageKey`. The sub-issue
  message is correct **for a writer**; this unit changes who sees it, not
  what it says.
- No reordering in the other five `can_write()` handlers. They are already
  in this order; if you find one that is not, **report it** rather than
  fixing it here.

## Reporting

`.git-exclude/review-request/CLR-001-the-refusal-in-the-wrong-order/README.md`
