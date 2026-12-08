# MDB-010 — the install path nobody walked

**Governing requirement**: `NFR-REL-011` — *The documented install paths are
exercised*.
**Governing RFCs**: [`RFC 021`](../../accepted/021-what-supported-means.md) `§3`,
[`RFC 018`](../../accepted/018-the-postgresql-backend.md) P4 (`CON-001`'s own
precedent).
**Series**: [075](README.md). **Added 2026-12-08**, by the `0.77.0` release
candidate's own exit-criterion-3 sweep. **Authorized by the owner 2026-12-08.**
**The `0.77.0` cut is held until this unit is green.**

## §1 — what is actually wrong

`NFR-REL-011` requires that **every** install path
`docs/getting-started/install.md` offers be exercised end to end **by CI**, on
the artefact that path actually delivers, each reaching an **authenticated
session**. Its own words on why: *"The check is a job doing it, not a person
walking it before a release."*

`MDB-002` added a path to that document — `install.md:154`:

```
cargo install peisear --no-default-features --features mariadb
```

**Nothing walks it.** CI's three `--features mariadb` invocations are a `clippy`
pass and two `cargo test` runs; the release archives and the container image do
not carry this backend at all. So `0.77.0` documents an install command that
nothing has ever run to a running, authenticated instance.

`NFR-REL-011`'s status reads **Implemented**, and it was true until this
release. **Nothing in the entry's text is wrong — its subject changed.** That is
the failure mode `DEC-028` pass 2 exists to catch, and this is the architect's
own gap: `MDB-002` was accepted without it.

`MDB-002` did verify the command resolves against the published crate. That is
a different claim from *it installs, starts, and serves an authenticated
session*, and the weaker one.

## §2 — what to do

**There is already a job that does this, for the other non-default backend.**
`test.yml:1304`–`1340`, inside the PostgreSQL job: `cargo install --path` with
`--no-default-features --features postgres` to a scratch root, then a walk from
`$RUNNER_TEMP` that registers, asserts `303`, and asserts an authenticated
`/projects` is `200`. **Copy that shape.** Its own comment states the standard
this unit is held to: `CON-001` *"only proved a build booted"*, where
`NFR-REL-011` requires reaching an authenticated session.

Append two steps to **`test-mariadb-connection`** (`test.yml:1547`), after the
`backup.md` step that currently ends the job. That job already has a real
`mariadb:11` service container, so this unit adds no new service.

1. **Install the artefact the documented path delivers.**
   `cargo install --path crates/peisear --no-default-features --features mariadb --root "$HOME/install-walk-mariadb"`.
   `--path`, not `cargo install peisear`, for the same reason the PostgreSQL
   walk uses it: the job must test *this* tree, not the last published crate.
2. **Walk it from outside the repository.** `mkdir -p "$RUNNER_TEMP/install-walk-mariadb-run"`,
   `cd` there, then run `"$HOME/install-walk-mariadb/bin/peisear"`. Register with
   `curl --data-urlencode`, assert the status is **`303`**, then assert
   `/projects` with the saved cookie is **`200`**. `$RUNNER_TEMP` rather than a
   subdirectory of the checkout is what makes this *outside the repository*.

**Use a scratch database of its own**, created by the step —
`DATABASE_URL=mysql://root:mariadb@127.0.0.1:3306/install_walk` — not the job's
own `peisear_ci`. Two reasons: the suite's leftover rows could collide with the
walk's registration, and `127.0.0.1` rather than `localhost` for the reason the
`backup.md` step beside it already gives in its own comment.

**And fix one span in that job's comment while you are in it.** It currently
reads *"Measured: `mariadb -h localhost -P ...` without `-P` hits the Unix
socket"* — it shows the flag in the example while the clause says *without* it.
This was recorded as a nit at `MDB-009`'s acceptance rather than returned; it is
in the block you are editing, so it comes with the unit.

## §3 — how to prove it

**Working rule 1 applies**: expect this to go red the first time for a real
reason, and report that rather than absorbing it.

**Plant it red before trusting it.** Drop `--features mariadb` from the install
step, or point `DATABASE_URL` at a database that does not exist, and confirm the
step **fails** with a named error — then restore it. A walk that cannot fail has
not been shown to check anything (`§10.36`).

**Working rule 9** is how you prove it locally without `sudo`: an isolated
Podman store, `--network=host`, and the server's own `--port`. Run the two steps
by extracting the commands from the workflow, not by retyping them.

**Working rule 3** applies in full: `test.yml` is itself a gate's source, so
this unit is not done until **CI** is green on it — not until it is green on
your machine.

## §4 — what this unit is not

- **Not** a change to `install.md`. The documented path is correct; what is
  missing is a job that walks it.
- **Not** an amendment to `NFR-REL-011` or to Appendix A. The register is the
  architect's at the cut, and if this unit lands the status does not move.
- **Not** the archives or the container image. That they do not carry this
  backend is recorded and deliberate; `install.md` already says so.
- **Not** a second service container, and **not** a new job. Two steps in the
  job that already has the server.

## §5 — reporting

A review-request package under
`.git-exclude/review-request/MDB-010-the-install-path-nobody-walked/README.md`,
with `README.md` as its entry point. State the planted-red evidence and the CI
run id, and read the run's figures from the **job's own log** rather than from
the run's conclusion label.
