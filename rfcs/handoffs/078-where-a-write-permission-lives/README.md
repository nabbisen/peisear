# Series 078 — Where a write permission lives

**Governing RFC**, accepted by the owner 2026-12-10 on the document as proposed
the same day:

- [`rfcs/accepted/035-where-a-write-permission-lives.md`](../../accepted/035-where-a-write-permission-lives.md)
  — the whole series. One decision, two units.

**Release**: `0.79.0`. Its row in `ROADMAP.md`'s *What ships next* was
authorized 2026-12-10, and the owner authorized **this leg ahead of the
conversation** the same day. **That is not the cut.** The cut is exit
criterion 7 and the owner approves it separately, after the work. Nothing in
this series authorizes a tag, a publish, or a release.

**Why this leg comes before `RFC 034`'s conversation.** `FR-COM-001` is worded
by delegation — *whoever may modify an issue may comment on it* — so the
conversation inherits whatever the issue's own write check is. It should
inherit one worth inheriting. That is the whole of the ordering, and it is the
owner's decision, not a preference.

## Series state

## **This series is closed. Do not re-submit its packages.**

**Both units were delivered and accepted in review 2026-12-10, and their
reports were revised once and accepted again the same day (round 2). There is
no open unit here and nothing further to report on `PERM-001` or `PERM-002`.**

**If you have just read this because you were about to relay
`.git-exclude/review-request/PERM-001-…` or `PERM-002-…` again: that relay has
happened three times, and each time the work was already accepted.** The
packages are correct and need no further edit. **Your next unit is in a
different directory**, with its own `README.md` and its own governing RFC;
until such a directory exists, there is no open work in this series and the
right action is none. *This paragraph exists because this file previously
recorded status without naming an action, and "no unit is open" read as
"report what you have."*

**Both units delivered and accepted in review 2026-12-10. No unit of this
series is open.**

| Unit | What it does | Depends on |
|---|---|---|
| [`PERM-001`](PERM-001-the-rule-in-one-place.md) **— done, accepted (`2c799d1`)** | One helper applying the convention already documented on `teams::role_for`, adopted by every write route; a refusal is `403` | — |
| [`PERM-002`](PERM-002-controls-a-refused-actor-cannot-use.md) **— done, accepted (`13cd180`)** | No write control renders for an actor who cannot use it, on all three issue surfaces | `PERM-001` |

**What review verified independently.** `crates/peisear-storage/` is untouched
across both commits, so `find_accessible` is unchanged and
`ordering.rs:390` passes as it stood. The `DEC-007` population was
set-compared in both directions: **37 block targets, 37 test files, no
difference either way**. CI at job level, not by run label: **`48543431784`
55/55** and **`48547596586` 55/55** — and the 54-to-55 step corroborates
`PERM-001`'s new per-target job. `write_permission` **20/20**, workspace
`--lib` all green including `peisear-web` **296**, `cargo fmt --all --check`
exit 0.

**Three things both units did better than they were asked.**
`PERM-001` proved its own suite non-vacuous by planting a permissive helper
and confirming all fourteen viewer-`403` assertions failed red — nothing asked
for that, and it is the only evidence the suite is load-bearing; **it is now
expected of any unit whose subject is a refusal.** `PERM-001` also declined
the optional `sprints::assign_issue` simplification *with reasoning that
measurement confirms exactly* — that handler validates before it authorizes,
so adopting the helper there would turn a validation answer into a `403`.
`PERM-002` found two controls this series' own handoff never named (the
header's new-issue link, and `IssueCard`'s `draggable` pair) and gated both,
and its refactor of `writable_project` to delegate to `can_write_project`
**is better than `RFC 035` `§2`'s own sketch**: the boolean a page renders by
and the refusal a route enforces are now one code path and cannot drift.

**Three defects, all in reports rather than in code**, and a fourth that is
the architect's. `PERM-001` wrote *"all 35 green"* and `PERM-002` wrote *"all
32 green"* for a population of **37** — twice, in the series whose own rule 4
says count with the runner; coverage itself is proven by CI's per-target jobs,
so what is wrong is the claim. `PERM-002`'s package still reads *"not yet
committed"* and *"CI: to be filled in once pushed"* after both had happened.
And `PERM-002` reported three line *"drift"* labels that measurement refutes
— `PERM-001` never touched `components/issues.rs`, so nothing in it moved.
**All three were withdrawn in a round 2 of both reports**, with the
population corrected to 37 and the stale status replaced by the job-level CI
query — including the team's own note that a watcher killed by a session
boundary was *not* trusted and the query re-run instead, which is the right
handling and was not asked for.

**The fourth defect is this series' own handoff, and so is a fifth.** Three of
the eight anchors in `PERM-002` `§2` landed on a comment or on a continuation
line (`1818`, `1373`, `1650`), because they came from a `grep` truncated at
110 columns — which cannot tell code from comment, the subject of rule 12,
in the series that added rule 13. **And the architect's first review
overstated it**: it called `1818` a citation of the wrong thing, having
accepted the unit's own `2462` without measuring while correcting the other
two claims in the same review. Traced by symbol at `a987606`, the detail
control's `let status_form_action` is at **1819**, one line below that
anchor, and its form renders at **2327** in `IssueView`. The anchors were
off by one, not misplaced. Recorded in the round 2 review records; **a
reviewer's finding is a claim too, and this one was measured only where it
was doubted.**

**`PERM-001` is the security property and `PERM-002` is the design property.**
A release with only the first leaves a user walking into a refusal; a release
with only the second leaves the refusal unenforced. `RFC 035` `§3` puts both
in scope, in that order, and the order is not an invitation to stop after one.

## Entry criteria, stated rather than assumed

1. **Governing RFC in `rfcs/accepted/`** — above, as a markdown link, which is
   what `DOCS-011`'s `entry_criterion_scan` resolves. A bare `rfcs/accepted/…`
   in prose names nothing to that check.
2. **No open question.** `RFC 035` leaves none inside this leg: `§2` decides
   the helper's shape including the branch that would otherwise be a worse
   defect than the one it replaces, `§4` records why two alternatives were
   refused, `§6` states the bounds of its census, and `§8` lists what is out
   of scope.
3. **This file and the two unit handoffs beside it.**
4. **`0.78.0`'s requirements amendments were applied** at that cut — it
   shipped `RFC 033`, which proposed no requirement, and both specification
   documents' *Covers release* and Appendix C were reconciled there. Two
   older amendments remain pending (`SPEC §33.2`, and `requirements.md
   §10.1`'s indicator set); both predate `0.78.0` and neither is this
   release's.

## What is deliberately not in this series

- **Any change to `projects::find_accessible`** — not its SQL, not its name,
  not its meaning. `RFC 035` `§8` decides this. `ordering.rs:390`'s
  `find_accessible_succeeds_through_team_membership_alone` must keep passing
  **unmodified**; if it needs editing, you have changed the read check and the
  unit is wrong.
- **Any change to the project or sprint paths that already comply.**
  `projects::update_guarded` and `delete_guarded` carry
  `WHERE id = ? AND owner_id = ?`; that scope is narrower than `can_write()`
  and stays narrower. `sprints::assign_issue` may adopt the helper where it
  open-codes the same sequence — that is a simplification, not a behaviour
  change, and it is optional. **Do not loosen either.**
- **A new role, or a per-field permission.** `can_write()` is one bit.
- **Storage-layer authorization, or the identity newtype.**
  `requirements.md §10.3` decided the barrier is the handler layer and the
  newtype is unscheduled. Not reopened here.
- **A scan enforcing the new rule.** This crate is full of self-checking
  `*_scan` modules and an allow-list scan over `find_accessible`'s call sites
  would fit the project's own idiom — *a guarantee belongs in a job that runs
  itself*. **`RFC 035` neither decided nor declined it**, so it is not yours
  to add; the architect will bring it as its own proposal. Adding it here
  would be an architect's decision taken inside a unit.
- **The project edit form's own visibility.** `components/issues.rs:49`
  renders `/projects/{id}/edit` for any member who can reach the project,
  while `projects::update_guarded`'s owner scope means a non-owner's save
  fails. That is a confusion to fix and it is **not a write-permission
  failure**, it is unmeasured, and it is out of this leg. Report it if you
  touch it; do not fix it.
- **The record of why this leg exists.** A `requirements.md §10` register
  entry, `FR-TEAM-002`'s status, and the `CHANGELOG` line all land in this
  release and are **the architect's at the cut, not a unit**. Their wording
  depends on a decision the owner has already made about timing and which
  `.github/SECURITY.md` governs. **Do not write any of the three**, and do not
  describe current behaviour in your report beyond what proving your unit
  requires.

## Working rules

These are the rules this project has paid for. Each one is here because
ignoring it cost a round. Rules 1–8 carry forward from series `075`, 9–11 from
`076`, 12 from `077`. **Rule 13 is new, and it is the architect's own failure
from scoping this series.**

1. **Report new red rather than absorbing it.** A defect you find is a finding
   to report, not a licence to widen the unit.
2. **Plant by copying files. Never `git checkout --`, `git stash`, or `git
   restore` a tree you do not solely own.** Rebuild the binary the check
   actually reads, or use `git worktree add` for a clean-tree baseline.
3. **Editing a gate means running that gate.** Reading its other call sites is
   not running it.
4. **Count with the runner, never with a grep.** `grep -c` counts lines, not
   occurrences. `cargo test --list` alone is not enough. `wc -l` the artefact
   before writing a number — including your own output.
5. **An empty result is a fact about your filter.**
6. **Do not write a count into prose.** Derive a figure at run time, or delete
   the sentence rather than correcting it.
7. **A check may not decide what a person decides**, and a new check states
   its own limits in its own doc comment.
8. **What the RFCs decline stays declined.** See the section above. None of it
   is an oversight to helpfully fix.
9. **A real server is reachable when Podman looks broken, and no `sudo` is
   needed.** Isolated store (`--root`/`--runroot` under the scratch directory,
   `--storage-driver=vfs`) plus `--network=host` with the server's own
   `--port=<n>`. Clean up with **`podman unshare rm -rf` from the *default*
   store**.
10. **A harness that printed nothing is not a negative result.** Make an
    experiment prove it ran.
11. **A default read from a configuration file is not a default observed on
    the path you use.** When a measurement decides whether a line can be
    deleted, exercise the line.
12. **A comment line is not a line of SQL.** When you count a construct in
    this workspace, separate code from comment and say which you counted —
    this series' own RFC had to do it: 23 `grep` hits over
    `find_accessible`, 19 of them code.
13. **A permission is read in the route, never in the matrix.**
    `requirements.md §7.1` is a table in a specification; what a request is
    allowed to do is whatever the handler and its storage call do. **The
    architect wrote a permission table into `RFC 034` `§2.2` from the matrix,
    without reading the routes, and it survived two reviews before a handoff
    forced the question.** When a unit of yours asserts who may do what, the
    evidence is a test that issues the request — not a document, and not this
    handoff's prose.

## Reporting

One review-request package per unit, each its own directory with a `README.md`
as its entry point. Name the measurement and its method, not just the result:
what you ran, over what population, and **what you did not check**. If you
improved on anything a handoff told you to do, say so explicitly rather than
leaving it in the diff.
