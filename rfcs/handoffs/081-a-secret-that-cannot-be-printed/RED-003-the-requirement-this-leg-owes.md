# `RED-003` — The requirement this leg owes

**Governing RFC**: [`rfcs/accepted/037-a-secret-that-cannot-be-printed.md`](../../accepted/037-a-secret-that-cannot-be-printed.md)
— `§5` is the requirement, and `§6`'s scan is what moves its status.
**Series**: [`081`](README.md). **Depends on `RED-002`.**

## §1 — The requirement, as `RFC 037 §5` states it

**`NFR-SEC-009` — Secrets are not printable.** *(New.)*
A type that holds a credential in plaintext, or a hash of one, MUST NOT
expose it through `Debug` or `Display`. Where such a type is printable at
all, the implementation MUST be written by hand and MUST print a redaction
marker in place of the value.
*Source*: `RFC 037`. *Priority*: P1.

**Its status is a measurement, not a choice.** `Implemented` means shipped
**and** covered by at least one automated test (`§0.6`). After `RED-001` and
`RED-002` that is true — say which test, by name, in the entry. If either
unit landed short of that, the status is `Partial` with the gap named.

## §2 — What moves with it

Every one of these is a count. **Derive each with a tool and state the
command**, rather than incrementing the number that is there:

- **`§5.5 NFR-SEC`** gains the entry, in `NFR-SEC-008`'s file order.
- **Appendix A**'s `NFR-SEC` row and the non-functional totals.
- **`spec_scan`'s population** changes by one; the scan itself tells you by
  how much when you run it.
- **`§0.6`'s own tables**, if they carry a requirement count.
- **Appendix C** gains a `0.80.0` row when the release is cut — **not in this
  unit** unless the cut has happened, and it has not.

**`spec_scan` rule 4** requires both specifications' *Covers release* to
equal the workspace version in `Cargo.toml`. **Do not change either field
here**; the version bump belongs to the release commit, and touching one of
the two fields alone is how `0.79.0`'s round turned that rule red.

## §3 — The external design document

Read it before deciding. `NFR-SEC-009` is about what a type prints to a log,
which is invisible to a user — **it probably owes `external-design.md`
nothing**. If you agree, say so in the report with the reason; if you find a
screen or an API surface it touches, say what and why. **Do not edit that
document just to have edited it.**

## §4 — The changelog

An `Unreleased`/`0.80.0` section entry under **Security** — worded as what
`RFC 037 §1` actually measured:

- **hazards closed while none was leaking**, the phrase `0.50.0` already
  used for the same decision;
- the types named;
- **`SmtpConfig`'s downstream consequence stated plainly**: a published
  crate handed out a `Debug` that would print an operator's SMTP password if
  they logged the struct, and no longer does;
- **and the limit**: this does not stop a handler that formats a raw
  `String`, which is what the capture test still watches for.

**Do not write that any leak was fixed.** None was found. The vocabulary
guard will reject the usual overclaiming words, and the accuracy matters more
than the guard.

## §5 — Bounds

- **No code changes.** If you find one that `RED-001` or `RED-002` missed,
  report it rather than fixing it here.
- **No version bump, no `Covers release` edit, no Appendix C row.**
- **No new requirement other than `NFR-SEC-009`**, and no register entry:
  nothing here is a compliance gap against a shipped promise.
