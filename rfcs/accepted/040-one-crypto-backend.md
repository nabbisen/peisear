# RFC 040: One crypto backend

**Status**: **Accepted** 2026-12-15 by the owner, who pointed dev-team
directly at the architect's own decision request and asked that it be
followed — the same shape of authorization `RFC 039` used, after the same
decision request had already been reviewed and the correction folded in:
the architect's own re-verification found the defect *worse* than first
reported, not narrower.
*Proposed 2026-12-15 by the architect, from `ISSUE-009` — a defect the dev
team found incidentally while building `ROW-001`'s required test for
`RFC 039`, reported on its own rather than fixed, because choosing a
crypto backend was judged not theirs to make unilaterally.*
*Its acceptance authorizes the feature change in `§3`, the standing check in
`§4`, and the test in `§5`. It authorizes no runtime
`CryptoProvider::install_default()` call and no Security Advisory — `§6`.*
*Implemented by series [`084`](../handoffs/084-one-crypto-backend/README.md).*
*`0.81.0`'s third leg, sequenced ahead of whatever else that release still
carries — `§7`.*

## Summary

**Every published `peisear` binary links one `rustls` with two
crypto-provider backends, and nothing chooses between them.** `rustls`
refuses to guess, so the first real TLS handshake panics — in either TLS
mode, against any server that actually answers — and because that panic
happens inside a background task nothing restarts, the entire notification
subsystem dies silently, for every user, until the process restarts. This
RFC pins the build to the one backend `peisear`'s own database layer
already requires, and adds a standing check so a future dependency change
cannot bring the second one back unnoticed.

## 1 — What was found, and the correction that followed it

`peisear-notify` depends on `wasm-smtp-tokio` for SMTP delivery, whose own
default features pull `rustls` with the `aws-lc-rs` crypto-provider
backend. `peisear-storage` depends on `sqlx`'s `runtime-tokio-rustls`
feature, which pulls the same `rustls` with `ring`. Cargo's feature
unification puts both features on the one `rustls` build that ships in
every `peisear` binary — confirmed directly against the exact feature set
every release artefact builds, and confirmed that nothing anywhere in the
workspace calls `rustls::crypto::CryptoProvider::install_default()`.
`rustls` itself refuses to resolve the ambiguity, and the first TLS
handshake panics.

**The dev team's own report judged this narrower than it is**: that an
operator using STARTTLS might never trigger the handshake at all, if their
mail host's greeting line never arrived. Verified at source during review:
`wasm-smtp-tokio`'s STARTTLS path and its implicit-TLS path both resolve to
the identical builder call that panics — STARTTLS panics the moment a real
server actually answers, not only when a server stalls. **In this tree,
the email channel cannot deliver to any real mail server, in either TLS
mode.** Not "most managed providers" — every working configuration.

## 2 — Why this is a dev-team report and not a dev-team fix

Picking a crypto-provider backend has consequences beyond the panic it
stops: which backend ships in every binary, what that does to build time
and binary size, and whether a future platform target this project
supports needs one over the other. None of that is implied by `RFC 039`'s
own scope, and a developer fixing their own test's crash is not the same
authority as a decision about what the shipped binary links. Reported, with
options, and left to the architect and owner — the same boundary
`feedback_design_questions_go_to_the_architect` already draws.

## 3 — The decision: `ring`, by feature selection, not by a runtime call

`wasm-smtp-tokio`'s dependency line gains `default-features = false,
features = ["mail-builder", "native-roots", "ring"]`. `native-roots` is
re-added explicitly because it was the other half of the crate's own
`default = ["native-roots", "aws-lc-rs"]`; `ring` replaces `aws-lc-rs`
outright — the crate offers it as `ring = ["tokio-rustls/ring"]`, so this
is a complete substitution, not a partial one. `aws-lc-rs` and its own
`aws-lc-sys` (a large C/assembly build) leave the dependency graph
entirely, for every release target.

**Why a feature selection and not a startup
`CryptoProvider::install_default()` call**:

- **One crypto stack in the binary, not two plus a runtime decision about
  which one wins.**
- **It aligns on the backend `sqlx` already requires**, so the binary
  carries the one it cannot avoid rather than adding the one it can.
- **Correct by construction, not correct at runtime.** A startup call is a
  thing that must keep being called, from every entry point, before
  anything else touches TLS — a dependency that adds a second early-init
  path and forgets the call reintroduces the panic silently. A feature
  selection cannot be half-wired.

## 4 — The decision: a standing check, not a one-time fix

**Flipping the feature fixes today's lock. The next TLS-using dependency,
or the next `cargo update`, can reintroduce a second backend silently —
nobody reads a lockfile diff closely enough to notice one more crate
appearing.** So the rule this RFC actually settles is: *peisear links
exactly one `rustls` crypto-provider backend, and a build that carries two
is a defect* — enforced by a check against `Cargo.lock` itself, the one
place both backends would actually have to appear for the defect to be
real. Without the check, this fix is one dependency bump from being undone,
silently, until an operator's notifications stop.

## 5 — Proof required

1. **The actual, current `Cargo.lock` passes the check** — not a
   hypothetical one; the check must read the repository's own lockfile and
   find exactly zero or one of the known backend packages present, never
   both.
2. **The check catches a planted violation** — a lockfile text naming both
   backend packages must fail it, proving the check is not vacuously true.
3. **One test that an implicit-TLS send against a listener that accepts
   the connection returns an error rather than panicking** — the test this
   project did not have, and the one that would have caught this before a
   release. `rustls`'s panic happens before any network I/O on the implicit
   path, so this is a direct reproduction of the exact failure mode, not an
   indirect one.
4. Every existing test across `peisear-notify`, `peisear-storage`, and
   `peisear-web` still passes; `cargo clippy --workspace --all-targets --
   -D warnings` and `cargo fmt --check` stay clean.

## 6 — What this RFC does not do

- **No `CryptoProvider::install_default()` call anywhere.** `§3` explains
  why a feature selection was chosen instead.
- **No Security Advisory.** Triggering this requires the operator's own
  SMTP configuration, not an attacker's action; there is no data exposure
  and no authentication effect; `send_email` still has exactly one caller,
  reached only from the background dispatch loop, so no request path can
  panic from this. The judgment is unchanged from `RFC 039 §6`'s, applied
  to a defect found in the same subsystem.
- **No claim about any release before this one.** Whether an earlier
  version's dependency graph carried the same collision was not
  researched; "has never worked" is not a claim this RFC makes, only that
  it does not work in the configuration measured.

## 7 — Why its own leg, and why ahead of whatever else `0.81.0` carries

**Not folded into `RFC 039`'s own series**: `RFC 039` is an ordering
decision; this is a decision about what the binary links. One decision per
document is how this repository stays readable, and `RFC 039`'s own
benefit to email users is invisible until this lands, which is a reason to
sequence this near it, not a reason to merge the two documents.

**Ahead of whatever else `0.81.0` still carries**: every release until this
ships carries a notification subsystem that stops dead, silently, on the
first real send. `0.80.0`'s own cut does not depend on this landing first —
nothing in that release touches this path — but a release cut after this
was known and before it shipped would be cut in full knowledge of carrying
it.

## 8 — Bounds

- This document does not restate `ISSUE-009`'s or `RFC 039`'s own severity
  reasoning in full where `§1`, `§2`, and `§6` already summarize the parts
  that bear on this decision; the private record each came from is the
  authority for anything not repeated here.
- No change to `peisear-storage`'s own backend choice (`ring` via `sqlx`)
  — this RFC conforms the notification layer to the storage layer's
  existing requirement, not the other way around.
