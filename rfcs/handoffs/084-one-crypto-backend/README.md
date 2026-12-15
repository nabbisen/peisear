# Series 084 — One crypto backend

**Governing RFC**, accepted by the owner 2026-12-15 via a direct instruction
to dev-team to follow the architect's decision request — the same shape of
authorization series `083` used:

- [`rfcs/accepted/040-one-crypto-backend.md`](../../accepted/040-one-crypto-backend.md)
  — `§3` the feature change, `§4` the standing check, `§5` the proof
  required, `§6` the refusals.

**Release**: `0.81.0`'s third leg, sequenced ahead of whatever else that
release still carries — every release until this ships carries a
notification subsystem that stops dead, silently, on the first real send.

**One unit, drafted and implemented together, in one pass**, the same
process note series `083` recorded: `RFC 040`'s content is the architect's
own reasoning from a decision request, formalized rather than invented,
after a defect the dev team found incidentally (not sought) while building
`083`'s own required test.

| Unit | What it does | Depends on | State |
|---|---|---|---|
| [`TLS-001`](TLS-001-one-crypto-backend.md) | Pin `peisear-notify`'s SMTP transport to the one `rustls` crypto-provider backend `peisear-storage` already requires; add a standing `Cargo.lock` check; add the implicit-TLS regression test | — | **Round 1 accepted. Take `§6` — round 2, one assertion: the live lockfile check has no floor, so it passes while examining nothing if the path ever stops resolving** |

## What this series must not do

From `RFC 040 §6`:

- **No `CryptoProvider::install_default()` call anywhere.**
- **No Security Advisory.**
- **No change to `peisear-storage`'s own backend choice.**

## Reporting

`.git-exclude/review-request/TLS-001-one-crypto-backend/README.md` is the
package for this unit.
