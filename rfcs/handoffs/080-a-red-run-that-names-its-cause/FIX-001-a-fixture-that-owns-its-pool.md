# `FIX-001` — A fixture that owns its pool, and a failure that names itself

**Governing RFC**: [`rfcs/accepted/036-a-red-run-that-names-its-cause.md`](../../accepted/036-a-red-run-that-names-its-cause.md)
— accepted by the owner 2026-12-12. `§3` is this unit's whole subject, `§7`
is what it may not touch.
**Series**: [`080`](README.md). `FIX-002` depends on it.

## §1 — What is true today, measured 2026-12-12

- `TestApp::spawn` builds its database with `pool::connect`
  (`crates/peisear-web/tests/common/server.rs:94`) — **the production
  constructor**. Its SQLite branch sets `max_connections(8)` and
  `acquire_timeout(Duration::from_secs(5))`
  (`crates/peisear-storage/src/pool.rs:171`). The PostgreSQL branch
  deliberately keeps sqlx's defaults, whose acquire timeout is **30 seconds**.
- The production caller is `crates/peisear/src/main.rs:247`. **That path does
  not change in this unit.**
- `grep -rn "pool::connect("` across `crates/*/src` and `crates/*/tests`
  reports **18** call sites in **16** files, most of them in-crate test
  modules. **That is the architect's count and it is a starting point, not
  your scope** — derive the real list yourself and report it, the same way
  series `078` was told to derive its route list rather than inherit one.

## §2 — The decision you are implementing

Two sentences from `RFC 036 §3`:

1. **A test fixture configures its own pool**, in the test support layer,
   with its values written beside the reason for them. It does not inherit
   numbers chosen for an operator's 5–30-user single-node deployment.
2. **The fixture's failure names its cause.** When it cannot build its
   database, the panic carries the path, the configured acquire timeout, and
   the free space on the filesystem that path is on.

## §3 — What the message must make distinguishable

`tests/common/server.rs` already says, about its own `/tmp` database, that a
`500` *"can mean `/tmp` filled, not a broken lock"*. One line below it, a
failed connect panics with a path and sqlx's own text and nothing else. After
this unit, a reader of a red job must be able to tell these apart **from the
panic alone**:

- the filesystem holding the test database is full or nearly so;
- the connect exceeded the acquire timeout while space was ample;
- something else failed, with sqlx's own error carried through unchanged.

**Do not invent a classification of sqlx errors.** Carry the error verbatim
and add the facts around it; the reader does the telling apart, which is
cheaper and cannot go stale.

## §4 — Bounds, from `RFC 036 §7`

- **`pool::connect` keeps its production values.** No shipped behaviour
  changes in this unit — not one pool number, not one route.
- **You may not claim this fixes the flake.** It is justified on its own
  terms: a fixture that borrows production's limits has inherited a decision
  taken for a different purpose, and a panic that cannot name its cause costs
  every future reader the same guess. **If your report says this makes the
  timeout go away, it will come back for a round.** `FIX-002` is where that
  question lives, and it needs the message this unit builds.
- **Pick your numbers with a reason beside them, and prefer a documented
  default to a tuned one.** `pool.rs`'s own PostgreSQL comment states the
  project's rule in one line: *"an unchanged default with a reason beats a
  tuned number without one."*
- **No new file under `crates/peisear-web/tests/`** — `DEC-007`'s
  `dec_007_fs_scan` reads that directory and a new target turns it red. Work
  inside `tests/common/`.

## §5 — How to prove it

1. **The fixture still works**: the full `peisear-web` integration set, per
   target, real exit codes, counted with the runner.
2. **The message is non-vacuous, proved by planting**, which is this
   project's standing expectation for a unit whose subject is a failure path:
   - point the fixture at a path on a filesystem with no space (a small
     `tmpfs` you mount under the scratch directory, or any path you can make
     fail) and show the panic naming the free space;
   - set the fixture's acquire timeout to something that cannot be met and
     show the panic naming the timeout;
   - restore **by file copy**, never `git checkout`, and show the tree clean
     afterwards.
3. **Say what the production path does now**: run the binary once and confirm
   `main.rs:247` still connects with production's own values, so the report
   can state that nothing shipped moved rather than implying it.

## §6 — What this unit is not

- Not a fix for either flake, and not a reproduction of one.
- Not a change to `NFR-REL-004` or to any document under
  `docs/specification/`.
- Not a change to `.github/workflows/test.yml`.
