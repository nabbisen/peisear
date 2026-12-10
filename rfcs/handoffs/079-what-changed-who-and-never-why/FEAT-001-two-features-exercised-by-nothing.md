# `FEAT-001` — Two features exercised by nothing

**Governing RFC**: [`rfcs/accepted/034-what-changed-who-and-never-why.md`](../../accepted/034-what-changed-who-and-never-why.md)
— accepted by the owner 2026-12-10. `§9` is this unit, `§8` phase 1 places it.
**Series**: [`079`](README.md). Independent of the other four units — take it
first or last; nothing waits on it and it waits on nothing.

**Read `§9` before starting.** It records that **this unit's original reason
is gone**: the rider existed because the withdrawn notification trigger would
have leaned on `peisear-notify`, and the gap it closes is real but
independent. **If the owner withdraws it, stop** — that is his call, not a
reason to hurry.

## §1 — What is true today, measured

`crates/peisear-notify/Cargo.toml` declares three features:

```
default  = ["sqlite"]
sqlite   = ["peisear-storage/sqlite"]
postgres = ["peisear-storage/postgres"]
mariadb  = ["peisear-storage/mariadb"]
```

**The crate has exactly one test file** —
`crates/peisear-notify/tests/dispatch_integration.rs` — and its fixture
builds a **hard-coded SQLite URL**:

```rust
let url = format!("sqlite://{}/test.db", temp_dir.path().display());
let p = pool::connect(&url).await.unwrap();
```

So under `--features postgres` or `--features mariadb` that fixture asks a
backend for a `sqlite://` URL, and the connect **correctly refuses**. The
crate is published with two features **nothing exercises**, and the apparent
failures under them are the fixture's own URL, not a defect in the crate.

**Verify all of this at source before changing anything** — including whether
the file is still the only test and whether the URL is still built that way.
These are claims and this project has shipped wrong ones.

## §2 — What to do

**The property: each declared feature has at least one test that runs under
it and means something.** Not "compiles under it" — `cargo check` is already
clean under all three and proves nothing about behaviour.

**The architect's recommended shape**, so this is not an open question handed
to you: make the fixture's URL come from the environment the way the rest of
this workspace's multi-backend tests already do, and skip rather than fail
when no server is configured for the feature being built. **Find that
existing pattern first** — `peisear-web`'s own contention and lock suites run
against real PostgreSQL and MariaDB servers in CI, and whatever they use to
locate a server is the pattern to reuse, not a new one to invent. If reading
them suggests a better arrangement, take it and **say so in your report**.

**What must stay true:**

- **The default build is unchanged.** `cargo test -p peisear-notify` with no
  features given must still run the same assertions it runs today, against a
  temporary SQLite file, with no server and no environment variable needed.
- **A skip is visible.** A test that silently passes because it did nothing
  is worse than the gap this unit closes — working rule 10. If a backend is
  not configured, the run must say so in its output.
- **No change to dispatch behaviour.** This unit touches test scaffolding and
  `Cargo.toml` metadata if needed. **It does not touch
  `peisear-notify/src/dispatch.rs`**, does not add a notification kind, and
  does not emit anything. The series README says why that line is hard here.

## §3 — How to prove it

1. **Run the suite under each feature** and quote the `test result:` line for
   each: default, `--features postgres`, `--features mariadb`. Three lines,
   not a summary sentence.
2. **Prove the new path actually reaches a server.** A test that passes
   against PostgreSQL must fail if pointed at nothing — plant a bad URL,
   confirm the failure names itself, revert, and say so (the standing
   expectation in the series README).
3. **Podman, if you need a server locally**: working rule 9 has the exact
   invocation, including the cleanup that a plain `rm -rf` cannot do. This is
   the unit in this series where that rule earns its place.
4. **CI must exercise what you added.** If the feature runs need a job,
   `DEC-007`'s own scans will tell you — `dec_007_fs_scan` and
   `dec_007_ci_scan` are the pair that caught `PERM-001`, and the fix is a
   line in `.github/CONTRIBUTING.md`'s block and a matching `run:` in
   `.github/workflows/test.yml`. **Run those scans; editing what a gate reads
   means running that gate.**
5. **`cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo fmt --check`, and the workspace suite** — real exit codes,
   captured, never `| tail`'d. Read the `test result:` line for every
   verdict.

## §4 — What this unit is not

- **It is not a notification.** Nothing is emitted, no kind is added, no
  dispatch path changes.
- **It does not widen the crate's API** or add a feature.
- **It does not change the other three series units**, which do not depend on
  it.
- **It does not bump a version, tag, or publish.**

## §5 — Reporting

Its own review-request package, a directory with a `README.md` as its entry
point. Report the three `test result:` lines, what the fixture reads now and
where that pattern came from, the plant that proved the backend path real,
every gate's real exit code, and what you did not check. **Append the commit
and the job-level CI result before relaying the path** — working rule 14.
