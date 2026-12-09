# Series 077 — The API nothing calls

**Governing RFC**, accepted by the owner 2026-12-09 on the document as proposed
the same day:

- [`rfcs/accepted/033-the-api-nothing-calls.md`](../../accepted/033-the-api-nothing-calls.md)
  — the whole series. One decision, one unit.

**Release**: `0.78.0`, the same release series `076` served. Its row in
`ROADMAP.md`'s *What ships next* was authorized 2026-12-08, and the owner
authorized this rider separately on 2026-12-09, ordering it **before the cut**.
**That is still not the cut.** The cut is exit criterion 7 and the owner
approves it separately, after the work. Nothing in this series authorizes a tag,
a publish, or a release.

**Why a second series inside one release.** Series `076`'s own *What is
deliberately not in this series* excludes this subject by name, and did so
because it had no governing RFC and the owner had not decided it. Both changed
on 2026-12-09. Appending a seventh unit to a series that explicitly excludes it
would make that exclusion list a lie; a short series of its own is the honest
shape, and `RFC 033` governs it alone.

## Series state

**One unit, delivered and accepted in review 2026-12-09. No unit of this series
is open.**

| Unit | What it does | Depends on |
|---|---|---|
| `API-001` **— done, accepted (2e2059e)** | Delete `issue_events::days_since_last_status_change_per_in_flight_issue` and the three things that must go with it | — |

**What the review found.** The deletion is complete (0 occurrences in the
workspace, from 4 in 3 files), the three references are repaired, the declined
sweep is proved absent — the only SQL in the diff is *deleted* from the removed
function — and every gate is green, including `rustdoc-links`, which the module
header edit put at risk. CI run `48297702020`: **54 of 54 jobs `success`,
`attempt=1`**, verified at job level, its two real-server jobs included.

**Better than asked**: the deleted function's comment carried the *content* of
the `PG-004` `§3` equivalence while both surviving comments only pointed at it,
so deleting it would have deleted the explanation. The unit moved the full
explanation into `project_health.rs` and had `user_burnout.rs` cite that query.
The crate now explains it once and cross-references it once.

**One paragraph retracted**: the unit reported the handoff's line range as wrong
by four lines and attributed the shift to series `076`. Measured at both
commits, the range was right and the file was untouched between them; `66`–`146`
is the range after the unit's own header edit. See the note in `API-001`'s
handoff. The deletion is unaffected.

**Corrected by the architect on review**, one line, gate re-run: the rewritten
module header had dropped the *surviving* helper's own rustdoc intra-doc link —
`rustdoc-links` denies broken links, not absent ones — and credited one of its
two call sites.

## Entry criteria, stated rather than assumed

1. **Governing RFC in `rfcs/accepted/`** — above, as a markdown link, which is
   what `entry_criterion_scan` resolves. A bare `rfcs/accepted/…` in prose names
   nothing to that check.
2. **No open question.** `RFC 033` leaves none. `§3` decides that no requirement
   is proposed and says why; `§4` lists what is out of scope; `§5` states the
   bounds of every measurement it rests on.
3. **This file and the unit handoff beside it.**
4. **`0.77.0`'s requirements amendments were applied** before series `076`
   opened; this series is inside the same release cycle and adds no amendment of
   its own.

## What is deliberately not in this series

- **Any change to a live query.** `RFC 033` `§1` measured the three surviving
  `TIMESTAMPDIFF(SECOND, …, NOW())` sites — `personal_metrics.rs:376` and
  `:574`, `user_burnout.rs:175` — and each one is unable to be harmed by the
  truncation. **Do not sweep them.** `§4` declines this explicitly.
- **`in_progress_seconds_for_issue`**, or anything else in `issue_events`. The
  module keeps its writer and its one live read helper.
- **A precision convention, or a check for one.** `RFC 033` `§3` explains why no
  grep can express the property: the three harmless sites carry the identical
  SQL text, so a scan that catches the hazard catches them too.
- **Re-opening `MDB-008`.** Its fix is correct and this series depends on it.

## Working rules

These are the rules this project has paid for. Each one is here because ignoring
it cost a round. Rules 1–8 carry forward from series `075`, 9–11 from `076`.
**Rule 12 is new, and it is the architect's own failure from scoping this
series.**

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
5. **An empty result is a fact about your filter.** A `--include=*.rs` the shell
   globbed away once reported *"0 call sites"* for a function with 18.
6. **Do not write a count into prose.** Derive a figure at run time, or delete
   the sentence rather than correcting it.
7. **A check may not decide what a person decides**, and a new check states its
   own limits in its own doc comment.
8. **What the RFCs decline stays declined.** See *What is deliberately not in
   this series* above. None of it is an oversight to helpfully fix. **This
   series is the one where that rule does the most work**: a deletion invites
   tidying everything it touches, and `RFC 033` `§4` draws the line.
9. **A real server is reachable when Podman looks broken, and no `sudo` is
   needed.** Isolated store (`--root`/`--runroot` under the scratch directory,
   `--storage-driver=vfs`) plus `--network=host` with the server's own
   `--port=<n>`. Clean up with **`podman unshare rm -rf` from the *default*
   store** — the files are userns-mapped, a plain `rm -rf` fails on all of them,
   and a `podman unshare chown` only remaps them to a subuid.
10. **A harness that printed nothing is not a negative result.** Make an
    experiment prove it ran: print the script's byte count, assert the output is
    non-empty, and say explicitly when a trial measured nothing. An error you
    cannot see is indistinguishable from an error that did not happen.
11. **A default read from a configuration file is not a default observed on the
    path you use.** `BAK-003` read `postgres:17`'s generated `pg_hba.conf` and
    concluded its own `trust` rule was belt and braces; a connection through a
    published port never presents loopback, so the rule was the only reason the
    step worked, and its own red CI run had already proved it. When a
    measurement decides whether a line can be deleted, exercise the line.
12. **A comment line is not a line of SQL.** Scoping this series, the architect
    counted `TIMESTAMPDIFF(` across the crate and reported a population **three
    times** the real one, because most of the matches were prose *about*
    `TIMESTAMPDIFF` inside the long `#[cfg]` comments this crate is full of. The
    figure was load-bearing — it decides whether this deletion is a straggler
    from a sweep or the only site of its shape. **When you count a construct in
    this crate, separate code from comment and say which you counted.**

## Reporting

One review-request package for the unit, its own directory with a `README.md` as
its entry point. Name the measurement and its method, not just the result: what
you ran, over what population, and **what you did not check**.
