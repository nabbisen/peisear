# `CLM-002` — the version in the security policy

**Governing RFC**: [`041 §4`](../../accepted/041-a-claim-nobody-reads.md).
**Files**: **none.** This unit writes nothing into the repository except its
own review package.

## §1 — What is wrong

`.github/SECURITY.md`'s *Supported versions* table reads:

| Version | Supported |
|---|---|
| 0.2.x | ✅ |
| < 0.2.x | ❌ |

`0.80.0` is published. **The most consequential reader this repository has —
someone deciding whether and how to report a vulnerability — is told the
supported version is seventy-eight minor releases behind the one they are
running.**

## §2 — Why the fix is not a correct number

Changing `0.2.x` to `0.80.x` produces a claim that must be rewritten at
every cut to stay true: **the same defect class, reset to zero.** And the
prose directly above the table already states the durable rule:

> Only the **most recent minor release** receives security fixes. Older
> versions will not be patched; users should upgrade.

**That sentence is the whole answer, and it cannot go stale.**

## §3 — What to do

**`.github/SECURITY.md` is the owner's file. Do not edit it.**

Produce, in the review package:

1. **The current text quoted exactly**, table and surrounding prose, with
   line numbers.
2. **The proposed result**, written out in full as it would read after the
   table is removed — so the owner approves a finished page, not a
   description of one.
3. **A measurement**: does any *other* file in this repository state a
   supported-version number, or promise which versions receive security
   fixes? `grep` for it and state what you searched and what you did not.
   **If another file carries the same claim, removing only the table leaves
   it live** — say so.
4. **One sentence on what is lost.** A table is scannable; a sentence is
   not. If you judge the removal makes the policy harder rather than easier
   to act on, **say that instead** — `§2` of the governing RFC was written
   after three of the architect's own answers were reversed, and this unit is
   where a fourth would be caught.

## §4 — Bounds

- **No edit to `.github/SECURITY.md`**, not even a whitespace fix.
- **No judgment about the policy itself** — which versions *should* be
  supported is the owner's to state. This unit is about a claim that is
  false, not about what the true claim should be.
- **No Security Advisory**, and nothing about the advisory process.
