# Series 081 — A secret that cannot be printed

**Governing RFC**, accepted by the owner 2026-12-13 on the document as
proposed, unamended, with its leg authorized into `0.80.0` in the same
breath:

- [`rfcs/accepted/037-a-secret-that-cannot-be-printed.md`](../../accepted/037-a-secret-that-cannot-be-printed.md)
  — `§2` is the type list, `§3` the rule, `§5` the requirement, `§6` the two
  scan rules, `§4` what this must not do, `§8` what the RFC itself is unsure
  about.

**Release**: `0.80.0`, as its **second** authorized leg. Series
[`080`](../080-a-red-run-that-names-its-cause/README.md) is the first and is
still live — `FIX-004` and `PIN-001` are open there. **The two series do not
share a file.** `080` is barred from changing shipped behaviour; **this one
is the leg that changes it.**

**`RED-001` is accepted (`4e76659`, reviewed 2026-12-14, no amendment). Take
`RED-002` next.** Its `§3.2` is the part that matters: plant each rule
separately and show that adding `Debug` to `DispatchContext` fires the type
rule and **not** the name rule — that contrast is the argument for having two
rules at all. `RED-003` records what the other two did.

*`RED-001` corrected this series' own handoff: `RED-001 §1`'s line numbers
pointed at each `#[derive]` line rather than the `struct` line, off by one in
all four. Said plainly in the report rather than worked around — that is what
the working rules ask for.*

| Unit | What it does | Depends on | State |
|---|---|---|---|
| [`RED-001`](RED-001-four-types-that-redact.md) | Hand-written `Debug` on the four secret-bearing types | — | **Accepted** `4e76659`, no amendment |
| [`RED-002`](RED-002-the-scan-is-the-deliverable.md) | The two scan rules and the type registry | `RED-001`, met | **Open** |
| [`RED-003`](RED-003-the-requirement-this-leg-owes.md) | `NFR-SEC-009`, Appendix A, and the release's own documents | `RED-002` | Waiting |

## The one rule, stated once

**A type that can carry a secret implements `Debug` by hand and prints
`"[redacted]"` in that field's place.** Redact; do not remove the trait —
`SmtpConfig` is `pub` in a crate this project publishes, and deleting its
`Debug` breaks a downstream build for a benefit a redacting impl already
delivers.

**This is not a new idea.** `Config` already does it
(`peisear-web/src/config.rs:101`, `.field("jwt_secret", &"[redacted]")`), and
`0.50.0`'s changelog records that work in the words this series is borrowing:
*two hazards closed while neither was yet leaking.* You are applying one
decision to the types it was never applied to.

## What this series must not do

From `RFC 037 §4`:

- **Nothing a user can observe changes.** No route, no screen, no hashing, no
  session behaviour.
- **It does not retire the capture test.** `a_distinctive_password_never_reaches_storage_or_logs`
  stays exactly as it is — it watches for leaks a redacting `Debug` cannot
  prevent, and its flakiness is series `080`'s `FIX-004`, not yours.
- **No claim that a leak existed.** `RFC 037 §1` measured that no path prints
  any of these types today. **If your work finds otherwise, stop and report
  it to the architect before committing** — that would be a different kind of
  finding with a different procedure, and `.github/SECURITY.md` makes the
  advisory question the owner's.
- **No general rule about what may be logged.** Only about what a type prints
  when asked.

## Working rules

1–17 carry over from series `079` and `080`. The ones this series will lean
on hardest: **a plant proves a check is not vacuous**, **count with the
runner**, and **report improvements over instructions** — if you find a
cleaner shape than a handoff suggests, say so in the report rather than
leaving the architect to find it in the diff.

## Reporting

One package directory per unit under `.git-exclude/review-request/`, with
`README.md` as its entry point. Name the real exit codes, count with the
runner, and append the commit and the **job-level** CI result before
relaying.
