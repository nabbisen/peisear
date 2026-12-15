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
