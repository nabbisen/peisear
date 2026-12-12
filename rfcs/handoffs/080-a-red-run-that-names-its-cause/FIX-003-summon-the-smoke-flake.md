# `FIX-003` — Summon the `smoke.rs` flake, or say you could not

**Governing RFC**: [`rfcs/accepted/036-a-red-run-that-names-its-cause.md`](../../accepted/036-a-red-run-that-names-its-cause.md)
— `§4`, the same rule `FIX-002` works under.
**Series**: [`080`](README.md). Independent of `FIX-001` and `FIX-002`;
`PIN-001` depends on this one.

## §1 — What is claimed, and by whom

`a_distinctive_password_never_reaches_storage_or_logs`
(`crates/peisear-web/tests/smoke.rs:499`) has been named as an intermittent
failure in **every** review package of series `079`, and fired once on a
dev-team `cargo test --workspace --locked` run during that series.

**The architect has never reproduced it**: that target run in isolation at
default parallelism three times (`24 passed` each) and the full workspace
suite twice on 2026-12-12 (exit 0, **60** `test result: ok` blocks). So the
evidence for this flake is *reports*, and the evidence against reproducing it
easily is *five runs*. **Neither is strong. Say which you have.**

**Start by establishing the failure exists in a form you can see**, including
its actual assertion and message. Nobody has written down which assertion
fails. That sentence is the first deliverable.

## §2 — What the test does, so you do not have to rediscover it

It installs a **thread-local** `tracing` subscriber
(`tracing::subscriber::set_default`, not `set_global_default`) writing into a
shared buffer, registers a user over HTTP with a marker password, drops the
guard, and asserts both that the marker never appears **and** that the
capture is not implausibly small — a population floor added because an empty
capture would otherwise pass having examined nothing.

The file's own comment states the assumption the floor protects:
`#[tokio::test]` defaults to a current-thread runtime, so the guard "stays
live across the `.await` below without crossing threads", and
`TestApp::spawn`'s postgres path may already have installed a global
subscriber. **Those are the sentences to test first** — an assumption written
in a comment is exactly the kind of claim this project keeps finding false.

## §3 — What this unit must produce

The same two shapes `FIX-002` offers, and either is complete:

**(a) A reproduction** — deterministic, planted, or documented at a measured
rate — plus the mechanism in one paragraph. **Then stop.** Whether the remedy
is a different capture strategy, a serialisation the test states about
itself, or something else is a decision for the architect with your
measurement in hand.

**(b) An honest negative** — what you ran, how many times, under what
concurrency, on what machine, and what it did instead of failing. Include
whether the failure has been seen by anyone during this series.

**Not acceptable**: making the test pass "more reliably" by relaxing the
population floor. That floor exists because an empty capture passing is the
exact defect this project has already recorded once (`requirements.md
§10.36`'s class). Weakening it would trade a flake for a test that cannot
fail.

## §4 — Bounds

- **No `#[ignore]`, no retry wrapper, no quarantine, no deletion.** If the
  test must not run beside its siblings, that is a property of the test and
  it belongs in the test — and it needs the measurement in `§3` first.
- **No change to production logging** (`RFC 036 §7`). If you find that the
  product logs something it should not, that is a security finding and it
  goes to the architect immediately, not into this unit's diff.
- **No new file under `crates/peisear-web/tests/`** (`dec_007_fs_scan`).
