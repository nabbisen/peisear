# Series 076 — Contention, answered once instead of three ways

**Governing RFCs**, both accepted by the owner 2026-12-08 on the documents as
proposed the same day:

- [`rfcs/accepted/031-contention-answered-once.md`](../../accepted/031-contention-answered-once.md)
  — the contention leg.
- [`rfcs/accepted/032-the-page-that-protects-an-operators-data.md`](../../accepted/032-the-page-that-protects-an-operators-data.md)
  — the backup leg.

**Release**: `0.78.0`, whose row in `ROADMAP.md`'s *What ships next* the owner
authorized 2026-12-08. **The row, not the cut.** The cut is exit criterion 7 and
the owner approves it separately, after the work. Nothing in this series
authorizes a tag, a publish, or a release.

## Series state

**All six units delivered and accepted in review 2026-12-09** — five scoped at the
start, and `BAK-003` opened by the review of `BAK-001` and closed the same day.
**No unit of this series is open.**
Two legs, which did not depend on each other.

| Unit | Leg | What it does | Depends on |
|---|---|---|---|
| `ISO-001` **— done, accepted (86fd4d3)** | contention | `begin_guarded` sets `READ COMMITTED` explicitly; `NFR-CONC-008`; prove `1020` cannot arise **against this product's own query shapes** | — |
| `ISO-002` **— done, accepted (64dbea0)** | contention | Delete `should_retry_stale_lock`, its 9 call sites, and the tests that exist to exercise the retry | `ISO-001` |
| `ISO-003` **— done, accepted (365aeec)** | contention | Contention answers `503` with `Retry-After` on all three backends; map `SQLITE_BUSY`; `NFR-CONC-009` | `ISO-001` |
| `BAK-001` **— done, accepted (281ac43)** | backup | `backup.md`'s PostgreSQL commands stop putting a credential in `argv`; one idiom for all three backends; `NFR-SEC-008` | — |
| `BAK-002` **— done, accepted (7f7c9d5)** | backup | SQLite's backup procedure is proved by CI against a real file; `NFR-REL-013` | — |
| `BAK-003` **— done, accepted (d6c28d6)** | backup | `PGPASSWORD` must not be set to the username when `DATABASE_URL` carries no password; same `NFR-SEC-008`, no new requirement; **the blocker on cutting `0.78.0` is cleared** | — |

**The measurement is already done and is in `RFC 031` `§2`.** Do not re-derive
it. A real `mariadb:11` server (`11.8.10-MariaDB`) was measured at
`REPEATABLE-READ` with `innodb_snapshot_isolation = 1`; `1020` was reproduced as
shipped; both `READ COMMITTED` and `innodb_snapshot_isolation=OFF` stopped it;
and the conditional `UPDATE` refused a stale token and accepted a current one
under both levels. **What that measurement did not establish** is in `RFC 031`
`§9`, and closing one of those bounds is `ISO-001`'s actual job: the matrix used
a synthetic collision, **not this product's own queries**, and no suite was run
under either lever.

## What is deliberately not in this series

- **The retry path's observability, and `teams::`'s two unhandled call sites.**
  `RFC 031` `§8`: both dissolve once `ISO-002` lands. Writing a unit to log a
  retry that is about to be deleted is the waste the RFC's own argument forbids.
  They return as scope only if `§3` is reversed.
- **Any change to the optimistic lock.** `RFC 031` `§2` measured it as
  isolation-independent. Do not touch it.
- **`scaling.md`, `background-jobs.md`, `guides/README.md`.** `RFC 032` `§4`:
  silent about MariaDB rather than wrong about it, and `RFC 021` `§2` ranks
  invisible above oversold.
- **Deleting `issue_events::days_since_last_status_change_per_in_flight_issue`.**
  Still not this series'. **Corrected 2026-12-09**: this entry said *"the owner
  has not decided it"*, and he has — he authorized the rider that day, ordering
  it before the cut. It is `RFC 033`'s subject — accepted 2026-12-09 — and
  **series `077`**, not a seventh unit here; this series' two legs are
  unaffected. Leave it alone.

## Working rules

These are the rules this project has paid for. Each one is here because ignoring
it cost a round. Rules 1–8 carry forward from series `075`; 9 and 10 are new,
and both are the architect's own failures from this round's scoping.

1. **Report new red rather than absorbing it.** A defect you find is a finding
   to report, not a licence to widen the unit.
2. **Plant by copying files. Never `git checkout --`, `git stash`, or `git
   restore` a tree you do not solely own.** Rebuild the binary the check
   actually reads, or use `git worktree add` for a clean-tree baseline.
3. **Editing a gate means running that gate.** `BAK-002` edits
   `.github/workflows/test.yml`, which *is* a gate. Reading the other call sites
   is not running it.
4. **Count with the runner, never with a grep.** `grep -c` counts lines, not
   occurrences. `cargo test --list` alone is not enough. `wc -l` the artefact
   before writing a number — including your own output.
5. **An empty result is a fact about your filter.** This round produced three
   of them: a `--include=*.rs` that the shell globbed away and reported *"0 call
   sites"* for a function with 18, a requirement-family scan that matched no
   headings, and a history-table filter that missed `**0.76.0 (this baseline)**`
   because of the bold. None was a fact about the product.
6. **Do not write a count into prose.** Derive a figure at run time, or delete
   the sentence rather than correcting it.
7. **A check may not decide what a person decides**, and a new check states its
   own limits in its own doc comment.
8. **What the RFCs decline stays declined.** See *What is deliberately not in
   this series* above. None of it is an oversight to helpfully fix.
9. **A real server is reachable when Podman looks broken, and no `sudo` is
   needed.** The host's store is pinned to `overlay`, which refuses btrfs, and
   `/dev/net/tun` exists with its module unloaded, so rootless networking dies.
   Work around both with an **isolated store** (`--root`/`--runroot` under the
   scratch directory, `--storage-driver=vfs`) and **`--network=host`** with the
   server's own `--port=<n>`. **Clean the store up with `podman unshare rm -rf`
   from the *default* store** — the files are userns-mapped, so a plain `rm -rf`
   fails on every one of them, and a `podman unshare chown` only remaps them to
   a subuid. *The architect hit this wall again this round even though series
   `075`'s rule 9 already said `podman unshare rm`; it is restated here with the
   `chown` dead end named, because a rule you have to reconstruct is a rule that
   did not reach you.*
10. **A harness that printed nothing is not a negative result.** This round's
    first isolation experiment ran three trials, printed no session output, and
    would have read as *"`1020` does not arise"*. No SQL had run: `podman exec`
    without `-i` dropped the heredoc and an empty script executed. **Make an
    experiment prove it ran** — print the script's byte count, assert the output
    is non-empty, and say explicitly when a trial measured nothing. An error you
    cannot see is indistinguishable from an error that did not happen.

11. **A default read from a configuration file is not a default observed on
    the path you use.** `BAK-003` read `postgres:17`'s generated
    `pg_hba.conf`, saw `host all all 127.0.0.1/32 trust`, and concluded its
    own explicit `trust` rule was belt and braces — *"this step would pass
    by accident regardless of which network path the connection takes"*. It
    would not: a connection arriving through a published port presents the
    forwarder's address, never loopback, so those lines are inert and the
    rule is the only reason the step works. **Its own red CI run already
    said so** — `fe_sendauth: no password supplied` is impossible if a
    default trusted the path. When a measurement decides whether a line can
    be deleted, exercise the line, do not read the file beside it.

## Reporting

One review-request package per unit, each its own directory with a `README.md`
as its entry point. Name the measurement and its method, not just the result:
what you ran, over what population, and **what you did not check**.
