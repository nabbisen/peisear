# RFC 037: A secret that cannot be printed

**Status**: **Accepted** 2026-12-13 by the owner — *"Both accepted with your
recommendations."* — on the document as proposed the same day, unamended, and
**its leg is authorized into `0.80.0`** in the same breath. *Proposed
2026-12-13 by the architect.*
*Publication authorized by the owner the same day — "Yes. Authorized." — on
the sequencing in `§7`: this document goes public as a proposal and **the fix
lands in the same release**. It was drafted and held privately first,
unpublished, because the timing of publishing it was his to decide and
pushing it would have been the architect deciding it for him.*
*Its acceptance authorizes the rule in `§3`, the new requirement in `§5`, the
scan in `§6`, and the application to the types named in `§2`. **It is not the
cut** (exit criterion 7), which stays the owner's separately.*
*Implemented by series [`081`](../handoffs/081-a-secret-that-cannot-be-printed/README.md).*

**This RFC changes shipped behaviour**, which `RFC 036 §7` forbids inside
series `080`. It is therefore **its own subject and its own series**, not an
amendment to that one: `080` keeps its bound, and `081` carries this work.

## Summary

**A type that carries a secret implements `Debug` by hand and redacts the
secret.** One rule, one pattern this project already uses, enforced by a
check rather than by review memory.

Today the promise *"a plaintext password never reaches the logs"* is held up
by **one integration test**, which `FIX-003` has just measured as failing
**9%** of the time at default parallelism. Nothing states the promise as a
requirement, and nothing prevents a leak by construction. **The product is
one `#[instrument]` or one `{form:?}` away from printing a password**, and
nothing in the repository would object.

## 1 — What is true today, measured 2026-12-13

**No secret is logged by any path I can find.** This is a hazard, not a leak,
and the distinction is the whole reason this can be published:

- **No `#[instrument]` attribute exists** in `crates/peisear-web/src` or
  `crates/peisear-auth/src`.
- **No `{:?}` formatting of a form or of a validation error** in
  `handlers/auth.rs`. `format_validation` (`handlers.rs:54`) copies
  validator's *messages*, never its values.
- **`error.rs` logs with `%` (`Display`), not `?`** — eight sites checked.
- **`SmtpConfig`'s own startup line names four fields individually**
  (`host`, `port`, `tls_mode`, `from`) and **never the password**
  (`peisear-notify/src/config.rs:279`).

**This measurement is a snapshot and the RFC's own case rests on it being
re-verified immediately before any publication.**

## 2 — The types, enumerated by instrument rather than by memory

A scan of every `struct` under `crates/*/src` with a field named for a
credential: **six**, of which **five derive `Debug`**.

| Type | Field | Assessment |
|---|---|---|
| `peisear-web/src/handlers/auth.rs:60` `RegisterForm` | `password` | **Plaintext. In scope.** |
| `peisear-web/src/handlers/auth.rs:102` `LoginForm` | `password` | **Plaintext. In scope.** |
| `peisear-notify/src/config.rs:186` `SmtpConfig` | `password` | **Plaintext, and `pub` in a crate published to crates.io** — a downstream consumer who writes `debug!("{config:?}")` leaks their own SMTP password with no warning from us. **In scope, and the most consequential of the four.** |
| `peisear-core/src/lib.rs:18` `User` | `password_hash` | Not plaintext, but an Argon2 hash is offline-attackable material. **In scope.** |
| `peisear-web/src/css_scan.rs:356` `Violation` | `token` | **Out of scope** — a CSS token. Named here so the next reader does not re-investigate it. |
| `peisear-storage/src/users.rs:21` `UserRow` | `password_hash` | Derives only `FromRow`. **No `Debug` to fix**, and nothing says that was deliberate. |

**And one the enumeration above could not see.**
`peisear-notify/src/dispatch.rs:63` `DispatchContext` is `pub`, holds
`Option<SmtpConfig>`, and derives **`Clone` only** — so there is nothing to
fix today. It is named here because **a field-name scan would never have
found it**: the secret is one type deeper. Adding `Debug` to it at any point
in the future would reintroduce the hazard silently, and `§6` is written the
way it is because of this one find.

## 2a — Correction, 2026-12-14: the enumeration was incomplete

**`RED-002`'s scan found a fifth type the table above missed**, on the day it
was built — which is the argument for `§6` making itself, one day after this
document was accepted.

`crates/peisear-web/src/handlers/settings.rs:172` **`ChangePasswordForm`**
derives `Debug` over **three** plaintext password fields —
`current_password`, `new_password`, `confirm_password` — in the handler whose
whole purpose is changing a password. **In scope**, and repaired by
`RED-004`.

**Why `§2` missed it**: the architect's enumerating regex anchored
`\b(password|secret|token|credential)` with a word boundary, which an
underscore does not provide, so `password` and `password_hash` matched while
`current_password` did not. **One character.** `§8` said a third blind spot
of the same family might exist and this document would not know; it did, and
a check is how it became known rather than a guess.

**`§1`'s measurement is unaffected** and was re-verified: nothing prints any
of these types. `ChangePasswordForm` has no `{:?}` call site and no
`#[instrument]` — the hazard was latent in this one exactly as in the other
four.

## 3 — The decision

**A type that can carry a secret implements `Debug` by hand, printing
`"[redacted]"` in that field's place.**

**Redact; do not remove the trait.** `SmtpConfig` is public API in a
published crate, and deleting a `Debug` impl breaks a downstream build for a
benefit a redacting impl already delivers. The same shape then applies
everywhere, which is the point: **one rule, no per-type judgement.**

**This project already made this decision once.** `Config` implements
`Debug` by hand, with `.field("jwt_secret", &"[redacted]")`
(`peisear-web/src/config.rs:101`), and `0.50.0`'s changelog records it in
the words this RFC is borrowing: *two hazards closed while neither was yet
leaking*. **What is proposed here is not a new idea; it is the same decision,
applied to the four types it was never applied to, and written down so the
fifth does not need a fifth decision.**

## 4 — What this does not do

- **It does not touch the hashing, the session, or any route.** No
  behaviour a user can observe changes.
- **It does not claim a leak exists.** `§1` is the measurement; a reviewer
  who finds otherwise has found something this RFC got wrong and should say
  so.
- **It does not retire the capture test.** That test watches for leaks a
  redacting `Debug` cannot prevent — a handler formatting the raw `String`
  itself. It becomes a **backstop** instead of the only line of defence,
  which is the point: a backstop may be imperfect; a sole defence may not.
- **It does not fix the capture test's flakiness.** That is `FIX-004`,
  governed by `RFC 036`, and it stays necessary.
- **It does not propose a general rule about what may be logged.** Only
  about what a type will print when asked.

## 5 — The requirement

**`NFR-SEC-009` — Secrets are not printable.** *(New.)*
A type that holds a credential in plaintext, or a hash of one, MUST NOT
expose it through `Debug` or `Display`. Where such a type is printable at
all, the implementation MUST be written by hand and MUST print a redaction
marker in place of the value.
*Source*: this RFC. *Status*: on acceptance, `Partial` until `§6`'s scan
exists, then `Implemented`. *Priority*: P1.

Appendix A's `NFR-SEC` row and the functional/non-functional totals move with
it, and `spec_scan`'s population changes by one — the same bookkeeping every
new requirement in this project carries.

## 6 — The check, because a rule nobody checks is a habit

`RFC 029` decided that a document which claims something checkable should be
checked. **Two rules, because one of them is not enough — `DispatchContext`
is the proof.**

1. **By field name.** A `struct` with a field whose name matches a credential
   pattern must not appear under a `#[derive(…)]` including `Debug`. False
   positives get an explicit, commented allow-list entry naming the type and
   the reason, as `css_scan::Violation` will need.
2. **By type.** A maintained registry names the secret-bearing types —
   `Config`, `SmtpConfig`, `User`, the two forms. **No struct holding a field
   of a registered type may derive `Debug`**, and every registered type must
   have a hand-written `Debug`. The registry is itself a claim the scan keeps
   honest, rather than a list someone remembers to update.

Rule 1 alone would have passed `DispatchContext` today and passed it again on
the day somebody adds `Debug` to it. **A transitive holder is the realistic
way this hazard comes back**, and a name-matching scan cannot see one.

**The scan is the deliverable, not the four edits.** Without it this RFC buys
one afternoon's tidiness and the next struct reintroduces the hazard.

## 7 — Sequencing, decided

The repository is public, and this document names where plaintext secrets
live. **It publishes no exploit** — `§1` measured that no path prints any of
them, re-verified immediately before publication — but it does tell a reader
where to look, and it is visible in the published source either way.

**The owner authorized publication on 2026-12-13 on this sequencing: the
proposal goes public now, and the fix lands in the same release.** So `§2`'s
table does not stand in a shipped release without the redaction beside it.
`.github/SECURITY.md` keeps the advisory question his; **nothing here is
being treated as an advisory**, because nothing leaks.

## 8 — Bounds

- `§1` is one pass over the logging call sites, by grep and by reading
  `error.rs` and `config.rs`. **A path I did not think to search would
  falsify it**, and the claim is only as good as that search.
- `§2`'s enumeration is a regex over `struct` bodies in `crates/*/src`. It
  would miss a secret in a field not named like one — a `String` called
  `value`, for instance — and it does not look at enums or tuple structs.
  **It did miss one**: `DispatchContext`, found only by re-verifying before
  publication, which is why `§6` has a second rule. A third blind spot of the
  same family may exist and this document would not know.
- Nothing here has been implemented, planted, or tested. **This is a
  proposal, and its own `§6` scan is the first thing that should be
  disbelieved until it is written and planted against.**
