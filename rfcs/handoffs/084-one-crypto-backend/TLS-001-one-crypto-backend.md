# `TLS-001` — One crypto backend

**Governing RFC**: [`rfcs/accepted/040-one-crypto-backend.md`](../../accepted/040-one-crypto-backend.md)
— `§3` the feature change, `§4` the standing check, `§5` the proof
required, `§6` the refusals.
**Series**: [`084`](README.md). No dependency on series `083` — `0.81.0`'s
third leg.

## §1 — What to change

Root `Cargo.toml`: `wasm-smtp-tokio`'s dependency line gains
`default-features = false, features = ["mail-builder", "native-roots",
"ring"]`. Rebuild to let `Cargo.lock` drop `aws-lc-rs` and `aws-lc-sys`
from the graph.

A new standing check, reading `Cargo.lock` directly: if more than one of
the known `rustls` crypto-provider backend packages (`ring`,
`aws-lc-rs`) is locked at once, fail. Follow this crate's own
`violations`-over-`Input` / `real()` split (see
`entry_criterion_scan.rs` for the shape) so the rule is testable against a
planted lockfile text, not only against whatever the real one happens to
say today.

One new test in `peisear-notify`: an implicit-TLS send against a listener
that accepts the TCP connection and never replies must return an error,
not panic.

## §2 — What must not change

- No `CryptoProvider::install_default()` call anywhere — `RFC 040 §3`'s
  reasoning, not this unit's to revisit.
- No change to `peisear-storage`'s own crypto backend (`ring`, via
  `sqlx`) — this unit conforms `peisear-notify` to it.
- No Security Advisory — `RFC 040 §6`.

## §3 — Proof (`RFC 040 §5`)

1. The repository's own `Cargo.lock`, read by the new check, passes.
2. The check fails against a planted lockfile text naming both backend
   packages — proving it is not vacuously true.
3. The new implicit-TLS test passes, and is observed *not* to panic
   (confirmed by it failing cleanly before this unit's fix, and passing
   cleanly after).
4. Every existing test across `peisear-notify`, `peisear-storage`, and
   `peisear-web` still passes. `cargo clippy --workspace --all-targets --
   -D warnings` and `cargo fmt --check` stay clean.

## §4 — Bounds

- No change to any requirement, ROADMAP entry, or `README.md`.
- No change to `RFC 039`'s own ordering/timeout decisions.
- Anything found outside this unit's own scope while implementing it is
  reported, not silently fixed or silently routed around.

---

## §6 — Round 2: give the live check a floor

**Round 1 is accepted.** The feature change is right, `aws-lc-rs` and
`aws-lc-sys` are gone from the lock, and **the architect verified the one
backend feature you did not: `mariadb` resolves to `ring` alone**, so all
three install routes hold. The regression test panicked before the fix and
passes after, which is the falsifiable shape this project asks for.

### §6.1 — The check that can be right while examining nothing

```rust
pub(crate) fn real() -> String {
    fs::read_to_string(repo_root().join("Cargo.lock")).unwrap_or_default()
}
```

`the_repositorys_own_lockfile_links_exactly_one_crypto_backend` asserts only
that `violations` is empty. **`unwrap_or_default()` makes an unreadable
lockfile into `""`, and `violations("")` is empty** — so the one test
guarding the real repository **passes while examining nothing** as soon as
that path stops resolving: a crate rename, a directory move, a packaged
build where `../../Cargo.lock` is not there.

**`§10.36`, in the module whose whole purpose is to be the half of the fix
that lasts.** Close it with **one assertion** — prove the text was read
(`[[package]]` appears in it, or a plausible package count), or make `real()`
fail loudly instead of defaulting. Your choice; say which and why.

### §6.2 — One thing to write down, measured by the architect

**A lockfile scan cannot be planted-tested against the real `Cargo.lock`.**
Measured: a second backend appended to the real file, `grep -c` **1** before
`cargo test` and **0** after — **cargo rewrites the lockfile before the test
runs**, dropping a package nothing depends on.

**That vindicates your split**: the planted-*text* test is the only way to
prove this check is not vacuous, which is exactly what `violations(&Input)`
plus a thin `real()` gives. **Put that fact in the module's doc comment**, so
the next person does not spend an afternoon rediscovering it the way the
architect just did.

### §6.3 — Bounds

Nothing else. The feature selection, the scan's logic, its four tests and the
implicit-TLS regression test are all right and are not being reopened. No new
CI job — the scan already runs under a registered command.

**When round 2 is accepted this unit and series `084` are closed.**
