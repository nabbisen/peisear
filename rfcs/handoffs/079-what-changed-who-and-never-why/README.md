# Series 079 — What changed, who, and never why

**Governing RFC**, accepted by the owner 2026-12-10 on the document as amended
twice the same day:

- [`rfcs/accepted/034-what-changed-who-and-never-why.md`](../../accepted/034-what-changed-who-and-never-why.md)
  — the whole series. `§5` is the design, `§7` the requirements, `§8` the two
  phases, and `§10` what it refuses.

**Release**: `0.79.0`, the same release series `078` served. Its row in
`ROADMAP.md`'s *What ships next* was authorized 2026-12-10, and the owner
authorized this sequence the same day: the write-permission leg first, this
second. **Neither is the cut.** The cut is exit criterion 7 and the owner
approves it separately, after the work.

**Why this series waited.** `FR-COM-001` is worded by delegation — *whoever
may modify an issue may comment on it* — so these units call the helper
series `078` introduced. Writing them earlier would have meant citing a
function that did not exist.

## Series state

**Series `079` is complete, `0.79.0` is released, and the next work is in
[`rfcs/handoffs/080-a-red-run-that-names-its-cause/`](../080-a-red-run-that-names-its-cause/README.md) — go there and take `FIX-001`.**

**Six units delivered, six accepted** —
`COM-004` on 2026-12-12 in one round, closing the series. **Do not start
another unit from this file.** What remains before `0.79.0` can be cut is
the architect's own: `requirements.md §10`'s register entry, the
`CHANGELOG`, `§10.25`'s stale derived count, criterion 2's evidence (which
must name both test flakes and how the green was obtained), the tarball, and
*What ships next*. The cut itself is exit criterion 7 and the owner approves
it separately.

**Two things this series leaves for the next one, both the architect's to
scope**: the fixture pool's acquire timeout (`tests/common/server.rs:96`,
which turned a CI job red on a clean tree this series), and `smoke.rs`'s
log-capture flake. A suite that needs a retry is a gate nobody can cite.

| Unit | What it does | Depends on | State |
|---|---|---|---|
| [`FEAT-001`](FEAT-001-two-features-exercised-by-nothing.md) | `RFC 034` `§8` phase 1: give `peisear-notify`'s `postgres` and `mariadb` features a test that runs | — | **Accepted** (`2cee365`, round 2 `dea284d`) |
| [`COM-001`](COM-001-one-table-and-what-it-must-not-touch.md) | `0026` in all three migration directories, the storage module, and the property that a comment does not advance `issues.updated_at` | — | **Accepted** (`c426c83`) |
| [`COM-002`](COM-002-the-conversation-on-the-issue.md) | The conversation section on `SCR-11` and the `POST` that writes to it | `COM-001` | **Accepted** (`e96a362`, round 2 `4a7ab6a`) |
| [`GATE-001`](GATE-001-the-comment-the-sweep-never-posts.md) | The overflow sweep's fixture never posts a comment, so what CI checks on the new card is its empty state | — | **Accepted** (`ac275b8`) |
| [`COM-003`](COM-003-removal-by-its-author.md) | Removal by the comment's author, behind the interstitial `§17.4` already requires (`SCR-33`) | `COM-002` | **Round 2 required** (`dffc883`) — see below |
| [`COM-004`](COM-004-the-documents-this-release-owes.md) | `RFC 034` `§7`'s two requirements and five amendments, and `external-design.md`'s two additions | `COM-003` | **Open** — see its own `§2b` |

**`FEAT-001` was independent of the other four**, and its original reason had
died before this series opened — it existed because the withdrawn
notification trigger would have leaned on that crate, and `RFC 034` `§9`
records that the gap it closes is real but independent. **The owner ruled on
2026-12-11 that it stays**, after it had already landed, so there is nothing
left to withdraw and no unit of this series waits on that question. `§9`
carries the reasons and the measured CI cost.

## Round 2 — `FEAT-001`, one item, and how it closed

**Closed 2026-12-11 by `dea284d`: 14 insertions, 41 deletions.** The
fixture's two non-SQLite bodies now call
`pool::connect_isolated_test_database()` unconditionally and panic when
`DATABASE_URL` is absent. Verified at the reviewer's own hand rather than
from the report: `env -u DATABASE_URL cargo test -p peisear-notify
--no-default-features --features postgres` now reads `0 passed; 3 failed`,
exit `101`, each panic naming `DATABASE_URL`, **with no `--nocapture`** —
where round 1 read `3 passed` and said nothing. CI `48686082335` is
`55/55` at job level, and at step level both real-server jobs still ran the
three dispatch tests green (`1.68s`, `1.91s`), so the panic path did not
become the CI path. One stale clause survives in the package's superseded
round-1 text (*"only widens the absent case"*, which nothing does now) —
said once here, not worth a round 3.

**The finding, kept on the record because the reasoning is reusable.**

**Delete the skip.** `fresh_pool()`'s `postgres` and `mariadb` bodies
currently return `Option` and print a `SKIPPED` line when `DATABASE_URL` is
absent. Make them call `pool::connect_isolated_test_database()`
unconditionally and return `(Pool, TestDatabase)`, and put the three tests
back to `let (pool, _guard) = fresh_pool().await;` — the `Option`, the three
`let Some(...) else { return }` blocks and both `eprintln!` blocks all go.
**The change removes code.**

**Why, in the unit's own terms.** `FEAT-001`'s handoff `§2` requires that *a
skip is visible* — "if a backend is not configured, the run must say so in
its output" (working rule 10). The package's own report measured that a bare
`cargo test -p peisear-notify --no-default-features --features postgres`
with no `DATABASE_URL` prints `3 passed` and nothing else, because `cargo
test` discards a passing test's output. That is not a harness limitation; it
is what choosing to skip costs. **And this workspace already decided the
question in writing**, in the doc comment of the very function the fixture
calls (`crates/peisear-storage/src/pool.rs`): *"Panics on any failure —
there is no legitimate way for a test to recover from being unable to set up
its own fixture, the same convention `TestApp::spawn`'s SQLite body already
uses."* Two rules for one question is the cost; the panic already names
`DATABASE_URL` and what to point it at, by default, with no `--nocapture`.

**And the risk the skip carries.** The harm `RFC 034` `§9` names is a feature
that compiles and never runs. CI sets `DATABASE_URL` in both jobs today —
confirmed at step level, `3 passed` in `0.90s` and `2.69s` against the real
servers, so nothing is vacuous now. But with a skip in the fixture, a later
edit that moves one of those `run:` lines to a job without a service
container leaves the step **green while testing nothing**: `§9`'s harm back,
with a passing check over it. A panic cannot regress that way. The cost — a
local `--features postgres` run with no server goes red — is already what
`peisear-storage`'s and `peisear-web`'s own suites do in that same
situation, so the skip buys consistency with nothing.

**If you think the skip is right, say why in the report rather than
re-submitting unchanged.** A disagreement with a reason is a legitimate
outcome; what cannot stand is the current shape together with the handoff's
own sentence that a skip must be visible.

**Everything else in `FEAT-001` is accepted**: the two `run:` lines and
where they sit, the reuse of the existing fixture rather than a second
mechanism, the feature-gated `TempDir` import, the closed-port plant that
proved the absent case is the only widened one, and running `dec_007_*`
rather than reasoning about it. The finding exists only because the report
stated the caveat itself.

## What `COM-001`'s acceptance establishes for the units after it

- **`0026_issue_comments.sql` is live in all three directories**, applied
  against real PostgreSQL 17 and MariaDB 11 in CI, with `migration_drift`
  green and no allow-list change. `COM-002` builds on the table as it
  stands; do not alter it.
- **`issue_comments::{insert, list_for_issue, delete}`** are the three
  functions the route layer calls. `delete` is author-scoped in SQL and
  reports `NotFound` for a non-author — `COM-003` builds its route on that,
  and must not add a second check that confirms the comment exists.
- **The `updated_at` property is now protected by a test that is not
  vacuous.** The review planted an `UPDATE issues SET updated_at ...` into
  `insert` and the dedicated test went red naming itself; restored by file
  copy, tree verified clean. **Do not add a stamp, a trigger, or a `Guarded`
  return to this table in any later unit** — that test is what will catch it.
- **A schema fact worth not re-deriving**: MariaDB 11.8 *does* honour the
  inline column-level `REFERENCES` form, unlike MySQL, which documents it as
  parsed and ignored. Measured against a real server for this very table:
  both constraints exist with `DELETE_RULE = CASCADE`, an orphan insert is
  refused `ERROR 1452`, and deleting either parent removes the comment. So
  `RFC 034` `§5.1`'s property 4 holds on all three backends, and the
  project's two existing FK spellings are both real.

## Round 2 — `COM-002`, two items, and how they closed

**Closed 2026-12-11 by `4a7ab6a`.** Item 1: `list_for_issue` joins `users`
and carries the name on the row; the loop, the `HashMap` and the
`AppError::Internal` branch are gone. **Protected, not just written**: the
architect planted the join's key away (`ON u.id = c.id`) and three of the
four storage tests went red, so a mis-keyed join cannot ship quietly — and
both real-server CI jobs on that commit ran all four green, which settles
`c.rowid` through a table alias on PostgreSQL and MariaDB as well as SQLite.
Item 2: `comments_action` is in both needle arrays of the test that owns the
property, count updated five → six, `write_permission` still `20 passed`.
The edit-mode observation was taken, with its reason in the code.

**One thing the round left unprotected, carried rather than sent back.** The
architect planted `&& !editing` away and every suite stayed green, so
nothing keeps the form hidden in edit mode. That is now **`COM-003` `§5`
item 5b** — one `GET`, two needles, beside the control-visibility test that
unit is already writing.

**The finding, kept on the record because the reasoning is reusable.**

**Item 1: one query per page, which is what this unit's own handoff asked
for.** `build_comment_views` issues `list_for_issue` **plus one
`users::find_by_id` per distinct author id**, with a hand-rolled `HashMap`
cache in the handler. Join `users` in `list_for_issue` instead and carry the
name on the row:

```sql
SELECT c.id, c.issue_id, c.author_id, c.body, c.created_at,
       u.display_name AS author_display_name
FROM issue_comments c JOIN users u ON u.id = c.author_id
WHERE c.issue_id = ? ORDER BY c.created_at, c.rowid
```

**Why, in the project's own terms rather than the reviewer's taste.** Where
this codebase needs rows plus a user's display name, it joins `users` in SQL
in the storage layer — `issues.rs:866` (`assignee_candidates`), `issues.rs:946`
(the workload query's `GROUP BY u.id, u.display_name`),
`personal_metrics.rs:232` and `:459`. The only `users::find_by_id` calls in
the web layer are for the **current user** (`extractors.rs`, `settings.rs`),
single-row by nature. So the loop is the first per-row user lookup in the
product, on its hottest read, for a table `RFC 034` `§4.3` says grows without
bound.

**The change removes code**: the loop, the `HashMap`, and the
`AppError::Internal("comment author not found")` branch — which your own
report argues nothing can exercise, since `author_id` is `NOT NULL REFERENCES
users(id) ON DELETE CASCADE`. The architect measured that cascade against a
real MariaDB server during `COM-001`'s review, so the inner join cannot
silently drop a row.

**Verified before being asked of you**: `c.rowid` resolves through the alias
on SQLite and still breaks a same-millisecond tie by insertion order (probed
on an in-memory database with two comments sharing a millisecond), and the
other two backends carry `rowid` as a real column — so `§5.2`'s read order is
unchanged. **`COM-001` is accepted, not frozen**: extending one of its three
functions is not altering its table, which is what "do not alter it" above
meant. **The storage tests must run against both real backends again**, since
this changes a query.

**Item 2: the sixth write control is not in `PERM-002`'s list.**
`write_permission.rs`'s
`viewer_sees_no_detail_write_controls_but_keeps_the_required_values_member_does`
enumerates **five** write-control needles on the issue detail page, asserts
each absent for a viewer and present for a member. This unit added a
**sixth** control to that page and did not add it there. `RFC 035` `§3` and
all of `PERM-002` are that property, one unit ago, on this exact page.

**The behaviour is already right** — the architect measured it with a
temporary test appended to your own file (never a new file: that would turn
`dec_007_fs_scan` red), and a viewer sees no comment form while a member
does. So this is **coverage, not a defect**: add the comment action to that
test's needle array and to its negative control. Two lines, in the test that
already owns the property.

**One observation, not an item.** The comment form renders in **edit mode**
(measured: the action is present on `…/issues/{id}/edit`). No other write
*form* sits beside the edit form today, and a user with unsaved edits who
posts a comment loses them to the `303` — the same loss the sub-issue link
already reaches, so this is one more trigger for an existing hazard, not a
new one. `(can_write && !editing)` would be one line. **Your call; take it
or decline it with a reason in the report.**

**Accepted outright, so round 2 does not revisit it**: the delegation itself
and its three states, the `404` concealment, the `updated_at` property
asserted through the route, `§7.4`'s form contract — which no other form in
this product honours, correctly reported and correctly left alone — the route
count, the `DEC-007` wiring and its new job, the seven i18n keys and the
population taken from the runner's own message, and the overflow you found by
measuring your own markup instead of trusting the sweep. **One slip worth a
sentence**: the report says the `peisear-i18n` suites are "all 5" and names
five; there are **six** binaries, `no_hand_rolled_inflection` being the
sixth. All six are green, so nothing was hidden — but it is a population
count written from memory, in the series whose rule 4 is that.

## Entry criteria, stated rather than assumed

1. **Governing RFC in `rfcs/accepted/`** — above, as a markdown link, which is
   what `DOCS-011`'s `entry_criterion_scan` resolves.
2. **No open question inside this increment.** `RFC 034` decides the schema
   (`§5.1`), the read order (`§5.2`), what a write must not do (`§5.3`), the
   routes (`§5.4`), editability and deletion (`§4`), retention (`§4.3`) and
   the role rule (`§2.2`). What it defers it names in `§6.5` and `§10`, with
   what would reverse each.
3. **This file and the five unit handoffs beside it.**
4. **`0.78.0`'s requirements amendments were applied** at that cut. Two older
   amendments remain pending (`SPEC §33.2`, `requirements.md §10.1`'s
   indicator set); both predate `0.78.0` and neither is this release's.

## What is deliberately not in this series

Each of these is a decision in the accepted RFC, not an omission. **`RFC 034`
is four decisions not to build, and a handoff is where such decisions quietly
come back** — a unit that "also records the comment event" or "also notifies
the assignee" would undo one without anyone deciding to.

- **No `issue_events` row for a comment, and no change to that table.**
  `RFC 034` `§3`. All twenty reads of that log filter one kind; widening the
  `CHECK` would mean a table rebuild on the default backend, which this
  project has never done in a migration. **The `issue_comments` row is the
  record.** Do not add an event, and do not write a sentence into
  `previous_value`/`new_value`.
- **No notification, of any kind, on any path.** `RFC 034` `§6`. The trigger
  and `FR-COM-003` were withdrawn by the owner's own philosophy review. **Do
  not emit, do not add a `kind`, do not touch `peisear-notify`'s dispatch** —
  `FEAT-001` adds a *test* to that crate and nothing else.
- **No `kind` column and no comment types.** `RFC 034` `§2.4`.
- **No editing, no `edited_at`, no tombstone.** `RFC 034` `§4.1`, `§4.2`.
- **No threading, mentions, digests, inbound e-mail, or search coverage.**
  `RFC 034` `§10`; `COM-004` records them as named deferrals.
- **No retention period for comments**, and `requirements.md §6.4` is not
  widened beyond the one sentence `COM-004` adds. `RFC 034` `§4.3`.
- **No `/api/*` change.** `RFC 034` `§5.4`.
- **No second lock surface.** A comment takes no `updated_at` stamp, because
  a new row cannot conflict with a stale read (`RFC 034` `§5.3`).
- **No change to any existing route's authorization.** The comment routes
  call series `078`'s helper and define no second rule. If you believe an
  existing route's check is wrong, that is a finding to report, not a unit to
  widen.
- **The release's own record** — a `requirements.md §10` register entry and
  the `CHANGELOG` — is **the architect's at the cut**, not a unit.
  `COM-004` carries the requirement and specification amendments; it does not
  write the register entry or the changelog.

## What `GATE-001`'s acceptance settled, and two corrections it earned

- **The sweep now fails if `COM-002`'s fix goes away**, which is the only
  thing this unit was for. Measured three times independently and agreeing to
  the pixel: `COM-002`'s throwaway script, `GATE-001`'s own round, and the
  architect's — `issue_detail` overflowing **196px at 320** and **126px at
  390** with the fix planted away, `0 failing cells` of `120` with it
  restored. The comment is posted on the same session that registers with the
  adversarial display name, so the author half — the half that actually
  overflowed — is covered without a new fixture field.
- **Correction to `GATE-001`'s own handoff, found by the unit and confirmed
  by the architect**: it named six gates as sharing `createFixtures`. **Three
  do not.** Only `contrast-gate.mjs`, `occlusion-gate.mjs` and
  `doc-screenshots.mjs` import it; `undo-mousedown-trap.mjs` and
  `drag-outcome-gate.mjs` build their own, and `disclosure-marker-gate.mjs`
  shares only the CDP harness. Running all six anyway was right; so was
  saying which was which.
- **Correction to the authority that opened the unit**: `requirements.md`
  `§10.25` says the gate's page list is *"eighteen pages"*. The runner says
  **24**. The clause that mattered — *an unbroken run in every user-text
  field* — was true and is what this unit restored, but the count beside it
  was stale, and the architect quoted that sentence as authority without
  checking its second half. **The fix is the architect's at the cut**, and it
  is to stop writing a derived number into prose rather than to replace 18
  with 24 — rule 6, in the register entry that was being cited to enforce
  the rules.
- **The published screenshots all drift, and that is not this release's
  doing.** `GATE-001` ran `doc-screenshots.mjs`, found all six images differ
  from the committed ones, proved the difference deterministic across two
  runs, attributed it to date-anchored content captured 2026-11-13/14,
  committed nothing and restored the directory. `COM-004` `§2b` now takes
  **one** of those images — `issue_detail.png`, this release's own — and
  leaves the other five alone.

## `COM-004` is accepted — the series closes, 2026-12-12

One round. The transcription carries `FR-COM-002`'s **corrected** text with
the correction recorded in the entry rather than substituted silently, and
**every one of the nine test names it cites exists** — checked against the
runner's own `--list`, which is the failure the architect put into `RFC 034`
two days earlier and this unit did not reinherit.

**The gate you edited was planted.** `spec_scan.rs` moved its
functional/non-functional boundary (`AREA_NAMES[..16]` → `[..17]`) for the
first time since that rule existed, and a positional boundary is exactly
what passes while meaning nothing — so *Issue conversation* was moved to the
end of `AREA_NAMES` with the split index left alone:
`rule_a_is_green_on_the_real_tree` **failed**. The boundary is guarded and
your change is sound. Nothing in it loosens a check; both population
assertions were tightened with provenance.

**The numbers were re-measured, not read.** Appendix A's functional segment
re-summed by tool: 17 rows, **104** total and **101** implemented, both as
declared; all 26 rows sum to **181**, the exact population `spec_scan`
asserts. Migration counts by `ls`: **24 / 25 / 26**. `§9.1`'s row says 14
tests and the runner says `14 tests, 0 benchmarks`.

**The screenshot was opened and read, not taken on your account** — the
privacy floor was a named exit condition. Fixture data only: "Demo Account",
*Website Launch*, the sample issue and comment. No e-mail, no local path, no
hostname, no real name, nothing from the capturing machine. The floor holds,
and exactly one `.png` is in the diff.

**Rendered output read from the built HTML, not the markdown**: Appendix A's
new row is a seven-cell `<tr>`, the functional total renders
`104 | 101 | 1 | 1 | 1 | 0`, `§4.17` is a heading, the user guide's `<img>`
alt text carries *conversation*, and **no paragraph on that page contains a
pipe run** — nothing torn.

**Reporting the route-table addition instead of leaving it in the diff** is
the standard this series asked for, and the two additions you declined are
justified by precedent. Both correct.

## `COM-003` is accepted — round 2 closed 2026-12-12

The fix is `(can_write && c.author_id == current_user_id)`, the same split
the comment form beside the list already used, and the new test asserts all
three halves: the href is absent, **both** methods still answer `403`, and
the row survives. More than was asked for, and `403` rather than `404` is
right for that actor — `writable_project` refuses before the author-scoped
lookup runs. The architect planted the fix away and **that test failed red,
naming itself**, with the dead link visible in its panic output: it is not
vacuous. 14 passed restored.

**Your CI account was read at source, not taken.** Attempt 1 of
`48912503405` was 55/56 on `peisear-web / sprint_plan`; the architect read
that job's own log — three panics at `tests/common/server.rs:96`, *"pool
timed out while waiting for an open connection"*, `30 passed; 3 failed` in
89.76s. Your account is accurate, reproducing locally before calling it a
flake was the right order, and re-running one job instead of re-pushing was
the right call. **That is a second flake family, not the `smoke.rs` one** —
it is pool acquisition at fixture setup, and it is now the architect's to
scope, not yours.

**What review found beyond the unit** is in the head of this file: the
requirement `COM-004` is about to transcribe does not match what you built,
in three ways, two of them the architect's own errors. Corrected at source.

### The item, for the record

**A demoted author was offered a control the route refuses.** Round 1 gated
the removal control on authorship alone while both methods call
`access::writable_project` underneath. Measured at review with a temporary
test appended to your own file — never a new file, which would turn
`dec_007_fs_scan` red — and restored by copy:

```
PROBE demoted_author_sees_delete_control=true
PROBE get_on_offered_control=403 Forbidden
PROBE post_on_offered_control=403 Forbidden
```

**Accepted in round 1 and not revisited**: the three-key SQL scoping and
the `GET` that is no laxer than the `POST`, extending `COM-001`'s `delete`
with its reason written down, the admin case as its own test, both plants —
you found the predicate lives in two places and planted both, which the
handoff had not anticipated — the real-server runs you were not asked for,
the route count, and the markup gates with `contrast-gate`'s element count
moving 4908 → 4913, which is how a reader can tell the gate actually saw
the new links.

**Item 5b closed, and better than specified.** The carried instruction said
"two needles"; you found that the create-form action path is a **prefix** of
every per-comment delete href, so a bare `contains` would have passed
against broken rendering, and asserted `action="…"` with the closing quote
instead. That correction is worth more than the assertion it fixed.

**Your one open question, answered rather than left for you.** The
60-character `comment_preview` in the confirmation heading **is** covered
against an adversarial body, by inheritance: `overflow-gate.mjs` sweeps
`delete_interstitial` for issue 2, whose title carries the full
64-character `UNBROKEN_RUN`, at 320px, and that cell passes — measured again
this round, 120 cells, 0 failing. A 64-char unbroken token already wraps in
that heading, so a 60-char preview cannot be worse. **No action needed.**

**One pre-existing thing, so you do not chase it**:
`render_delete_confirmation`'s `unread_count` is a literal `0` in the issue
and project interstitials and the real count only in the sprint one, so the
navbar badge reads zero on three pages. Two of three were wrong before this
unit; it followed the handler next door. Recorded as a candidate.

## Working rules

Rules 1–8 carry forward from series `075`, 9–11 from `076`, 12 from `077`,
13 from `078`. **Rules 14 and 15 are new and both are the architect's own
failures from series `078`.**

1. **Report new red rather than absorbing it.**
2. **Plant by copying files. Never `git checkout --`, `git stash`, or `git
   restore` a tree you do not solely own.**
3. **Editing a gate means running that gate.**
4. **Count with the runner, never with a grep.** `wc -l` the artefact before
   writing a number. **Both of series `078`'s packages wrote a wrong
   population count** — 35 and 32, against 37 — for a figure one command
   settles: `ls crates/peisear-web/tests/*.rs | wc -l`.
5. **An empty result is a fact about your filter.**
6. **Do not write a count into prose.** Derive it at run time, or delete the
   sentence.
7. **A check may not decide what a person decides**, and a new check states
   its own limits in its own doc comment.
8. **What the RFCs decline stays declined.** The section above is the list.
9. **A real server is reachable when Podman looks broken, and no `sudo` is
   needed.** Isolated store under the scratch directory,
   `--storage-driver=vfs`, `--network=host`. Clean up with
   `podman unshare rm -rf` from the *default* store. **`FEAT-001` is where
   this rule earns its place in this series.**
10. **A harness that printed nothing is not a negative result.**
11. **A default read from a configuration file is not a default observed on
    the path you use.**
12. **A comment line is not a line of code.** Series `078` proved this twice
    over: the architect's handoff anchored three of eight citations on a
    comment or a continuation line, because the `grep` behind them was
    truncated at 110 columns.
13. **A permission is read in the route, never in the matrix.** The evidence
    is a test that issues the request.
14. **A status line goes stale the moment the thing it describes moves.**
    `PERM-002`'s package said *"not yet committed"* and *"CI: to be filled in
    once pushed"* after both had happened, so its reviewer had to supply its
    own CI verdict. **Append the commit and the job-level CI result after the
    push, before relaying the path.**
15. **Measure the claim you like as hard as the one you doubt.** The
    architect's own `PERM-002` review corrected two line claims by
    measurement and accepted a third — the one that flattered its own
    finding — without measuring, and was wrong. This applies to a reviewer
    and to a unit equally.

16. **A control is gated by every condition its route checks, not by the
    narrowest one.** `COM-003` round 1 gated the removal link on authorship
    while the route checked write access *and* authorship, so a demoted
    author got a link that answered `403`. Second instance in two series
    (`PERM-002` was the first), so it is a rule now: when you render a
    control, enumerate what the handler refuses on — all of it — and the
    test names the actor the extra condition excludes.

**One more, which is not a rule but a standing expectation**, set by
`PERM-001` and not by any handoff: **if your unit's subject is a refusal or an
absence, prove your own tests non-vacuous.** Plant a permissive helper or a
missing guard, confirm each assertion fails red naming itself, revert, and say
so. A test that passes against the broken version proves nothing.

## Reporting

One review-request package per unit, each its own directory with a `README.md`
as its entry point. Name the measurement and its method: what you ran, over
what population, and **what you did not check**. Append the commit and the
job-level CI result before relaying. If you improved on anything a handoff
told you to do, say so explicitly rather than leaving it in the diff.
