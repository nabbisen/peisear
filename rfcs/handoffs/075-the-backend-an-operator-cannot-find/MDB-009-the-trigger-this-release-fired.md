# MDB-009 — the trigger this release fired

**Series**: [`075`](README.md). **Governing RFC**:
[`021`](../../accepted/021-what-supported-means.md) `§3`, and
`NFR-CMP-004`'s own recorded trigger.
**Found by**: the `MDB-002` review.
**Status**: **authorized 2026-12-07; returned 2026-12-08 for a second
round. See `§5`, which is the whole of what is left.** The first version
of this unit asked for prose and a register entry only — the same two
artefacts PostgreSQL's own round produced before `CON-004` came back and
added the step that executes them. `§2` item 5 is that step, and because
it changed what the unit costs the owner **re-authorized the `0.77.0`
row on 2026-12-07** rather than the row being quietly edited.

> **Corrected 2026-12-08.** Until now this header still read *"waiting
> on the owner … do not start it until that is answered"* while the
> series README, written the same day the owner answered, read
> *"Authorized 2026-12-07 and it is next."* **The README was right and
> this file was stale — the architect updated the row and not the unit.**
> The dev team read the README as superseding, started the work, and
> reported the contradiction rather than hiding behind it. That reading
> was correct.

## §1 — the obligation

`NFR-CMP-004`'s amendment history, in the register's own words:

> **MariaDB's own trigger is the same one and has not fired.** The day
> a documented install path reaches MariaDB, this register owes a
> `Persistent state on the MariaDB backend` entry on exactly the terms
> `NFR-CMP-007` carries, and `docs/operations/backup.md` owes the
> section that goes with it.

**`MDB-002` fired it.** `install.md` now carries "Running against
MariaDB instead", and the published crate has exposed
`--features mariadb` since `0.75.0` (crates.io index, verified: `0.76.0`
publishes `features = [default, mariadb, postgres, sqlite]`).

Measured 2026-12-07, all 9 `docs/operations/` pages: `backup.md` is
sqlite 6 / postgres 11 / **mariadb 0**, with a 67-line `## PostgreSQL`
section. `scaling.md` is 20 / 19 / **0**.

**This is not a data-loss trap** — `backup.md` opens with *"Everything
from here down to PostgreSQL is about the SQLite backend"* and routes
`--features postgres` readers onward, so nobody is misled into backing
up a file their backend does not have. **It is a routing sentence that
names two backends where three are now installable.**

## §2 — what to do

1. **`backup.md` gains a `## MariaDB` section**, modeled on
   `## PostgreSQL` and in the same posture: the backup unit is the
   operator's own server, backed up by the operator's own means,
   peisear coordinates nothing for a server it did not start.
2. **One genuinely backend-specific fact belongs in it**, and it is the
   reason the section is not just boilerplate: on this backend there is
   **no `jwt_secret` file beside the database**, because `install.md`'s
   own MariaDB path requires `JWT_SECRET` to be set explicitly (no
   filesystem path to persist a generated key beside). So unlike
   SQLite — where the page's own "the backup unit is the directory, not
   the database file alone" rule exists — the backup unit here is the
   database alone, and the signing key lives in the operator's
   environment. State that plainly; an operator who does not know it
   will either worry about a file that is not there or lose sessions on
   a restore.
3. **Update the page's opening routing sentence** to name all three
   backends rather than two.
4. **Open `NFR-CMP-008 — Persistent state on the MariaDB backend`**,
   on exactly `NFR-CMP-007`'s terms. **The architect assigns that ID**
   — `NFR-CMP-007` is the current highest, verified — so you are not
   inventing one. Amend `NFR-CMP-004`'s note once more to record that
   the trigger has now fired and been honoured, rather than leaving
   `MDB-002`'s "condition 1 is met, the register still owes nothing"
   standing after it stops being true.
5. **A CI step proves this section's own commands against a real
   server**, and this is the item that makes the unit worth doing rather
   than worth recording. **The precedent is this repository's own, and it
   is the most recent one for exactly this situation**: when PostgreSQL
   got its `backup.md` section, `CON-004` (`RFC 018` P4) did not stop at
   prose — `test.yml` carries a step named *"backup.md's own PostgreSQL
   commands, proved against a real server"* which dumps, builds the
   restore target **the way the document tells an operator to**, restores,
   and asserts a known row reads back. Its own comment records why the
   first version was not enough: it *"proved the dump/restore mechanism
   without ever proving the case the document exists to warn about."*
   Write the MariaDB equivalent in that idiom:
   - Reuse the `mariadb:11` service this leg already stands up
     (`test.yml`, `MARIADB_ROOT_PASSWORD` / `MARIADB_DATABASE=peisear_ci`).
   - **Expect a client-install step.** PostgreSQL's needed one pinned to
     the service container's own major version; budget the same for
     `mariadb-dump`/`mariadb` rather than assuming the runner ships them.
   - Dump, create the restore target **exactly as the section instructs**,
     restore, and assert a row written before the dump reads back after it.
   - **Plant red before trusting it**: break one documented command and
     watch the step fail, then restore it. A step that cannot fail is not
     a check.

6. **Check `scaling.md` and report.** It is 19 postgres mentions to 0
   MariaDB. Whether it owes a section too is a judgment the architect
   will make from your measurement — **report what a MariaDB reader
   finds there; do not write it**.

## §3 — acceptance

- `backup.md` has a `## MariaDB` section and a routing sentence naming
  three backends.
- `NFR-CMP-008` exists on `NFR-CMP-007`'s terms; `NFR-CMP-004`'s note
  is current rather than contradicted by the page beside it.
- `docs_scan` passes — it is the suite that catches a document claiming
  what `requirements.md` does not say.
- **The new CI step exists, is green, and has been seen red.** Report
  what breaking a documented command does to it. `RFC 029` — *only a
  check keeps a document honest* — asks that each proposed check be
  reported with what it would actually have caught; what this one would
  have caught is a `backup.md` MariaDB section that was never run.
- `mdbook build` exits 0 with `linkcheck` clean, and the **rendered**
  output is checked, not the markdown.
- **No claim beyond the four conditions.** The word *supported* is used
  of MariaDB only where `RFC 021` `§3`'s four conditions make it true,
  and `MDB-002` deliberately never applied it at all — match that
  restraint unless the register entry's own terms require the word.

## §4 — what this unit does not do

- **Not `MDB-008`.** The staleness defect blocks the cut; this does
  not, and `MDB-008` goes first regardless of how the scope question is
  answered.
- **No new operations page.** One section in an existing page, not a
  new file.
- **No `scaling.md` edit.** Measure and report only.

## §5 — second round, 2026-12-08

**Items 1–4 and 6 are accepted as delivered.** Do not revisit them. The
register work, the counts, the rendered-HTML check and `scaling.md`'s
measurement all stand; the review names what was good in them.

**Item 5 is correct as drafted, and the architect has already proven
it** — green on `mariadb:11.8.10`, and red twice (restore line deleted;
assertion changed to `43`). Both uncertainties you declined to guess
past resolved in your favour, so neither needs further work:

- **Ubuntu 24.04's unpinned `mariadb-client` is `1:10.11.14`** — an
  *older* client than the 11.8 server — and the full round trip passes
  with it. No version-matched install is needed; `pg_dump`'s own
  restriction has no MariaDB counterpart here.
- `MYSQL_PWD` is genuinely honoured: a wrong value gives *"Access
  denied … (using password: YES)"*, an unset one *"(using password:
  NO)"*.

### What is required before this is committed

1. **The page must document the command the step actually runs.**
   `backup.md` tells the operator `-p"<password>"`; the step passes no
   `-p` and uses `MYSQL_PWD`, and its own comment says why — *"keeps the
   secret out of the process list."* So the documented form is the one
   thing CI never executes, which is exactly `CON-004`'s defect class
   this unit exists to apply. PostgreSQL's step runs `pg_dump
   "$DATABASE_URL"`, which is literally what its section documents; this
   half of that parity is missing.
   **The architect's decision: the document adopts the step's form**,
   not the reverse — the `MYSQL_PWD` shape, derived from the operator's
   own `DATABASE_URL`, with one sentence on the residual limit (an
   environment variable is readable by the same user and by root: better
   than `argv`, not a secret store). One documented way, and it is the
   proven one. **Do not touch PostgreSQL's section** — `pg_dump
   "$DATABASE_URL"` exposes a password in `argv` too, and that is
   recorded for `0.78.0` rather than folded in here.
2. **Three sentences treat a cut that has not happened as having
   happened.** `requirements.md` (*"decided and opened by the owner at
   this release's cut"*), `spec_scan/tests.rs` (same phrase), and this
   unit's own amendment (*"at `MDB-002`'s own cut"*). `0.77.0` is not
   cut; the owner **re-authorized the ROADMAP row on 2026-12-07**, and
   `MDB-002` is a unit with no cut of its own. The ROADMAP carries a
   dedicated paragraph on this exact conflation, written because the
   architect committed it. Replace all three with the decision that
   actually happened, and its date.
3. **One comment's reason does not apply to the commands it
   annotates.** *"`localhost` means the Unix socket"* is true — measured,
   `-h localhost` with no `-P` fails on
   `/run/mysqld/mysqld.sock` — but every command in the step carries
   `-P`, and with `-P` the client goes over TCP and arrives as
   **`root@::1`**. Keep `-h 127.0.0.1`; the real reason to prefer it is
   that `localhost` would make the step depend on the server's grants
   covering the IPv6 loopback.
4. **Re-prove the step after editing it, and see it red once
   deliberately.** The architect's proof above covers the commands *as
   drafted*, not as revised, so it does not discharge this. Working rule
   **9**, new in the series README, is how to get a real server without
   `sudo` — and it is there because this unit stalled on a wall the
   architect had already climbed and failed to write down.
