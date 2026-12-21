# `CTR-002` — the table that restates the rule

Unit of series [087](README.md), governed by
[`RFC 043 §5.2`](../../accepted/043-the-contract-the-product-states.md).
**Depends on `CTR-001`.** Three lines plus a heading.

## The defect

`.github/SECURITY.md` states the rule correctly in prose:

> Only the **most recent minor release** receives security fixes. Older
> versions will not be patched; users should upgrade.

and then, two lines below, contradicts it with a table:

| Version | Supported |
|---|---|
| 0.2.x | ✅ |
| < 0.2.x | ❌ |

**`0.82.x` is published.** A person who found a vulnerability and wants to
know whether their version is fixed reads a table that **does not list their
version at all** and disagrees with the sentence above it.

## What to change

**Delete the table and its `## Supported versions` heading's table only —
keep the prose paragraph.** Nothing else in the file changes: not the
reporting channels, not the response times, not the wording of the prose.

**The answer is deletion rather than correction** (`RFC 043 §2`, corollary 2):
the prose *is* the rule, and the table restates it in a form that **goes
stale at every cut**. Correcting it to `0.82.x` buys a true table for one
release and a false one for the next eighty. That is the `Amended` field's
failure mode, deleted in `RFC 041`.

Keep the `## Supported versions` heading itself if the paragraph reads
naturally under it; **that is your judgement and you should say which you
chose.**

## This file is the owner's

**`.github/SECURITY.md` belongs to the repository owner.** Accepting
`RFC 043` is his confirmation that this edit may be made — `§5.2` offered to
leave it to him and he accepted the RFC as written. **If he says otherwise
before you commit, this unit is struck** and the diff goes to him instead;
the architect will tell you if that happens.

**Do not touch anything else under `.github/`.** The workflows, `CONTRIBUTING.md`
and the issue templates are out of scope.

## Proof required

**None automated, and that is deliberate** (`RFC 043 §7`): a check that
parsed a markdown table to compare it with `Cargo.toml` would be a mechanism
guarding the very thing this unit deletes. The proof is that the sentence and
the table no longer disagree, because the table is gone.

Still run, because the repository's gates are the repository's gates:
`cargo fmt --check`, `clippy -D warnings`, the full suite, `mdbook build
docs/`, and CI **per job** on your commit. **State that you expect them all
to be unaffected and then report what they actually said** — a markdown file
outside `docs/` is read by no gate here, and saying so is part of the
deliverable.

## Deliverable

A commit of your own, pushed, plus a review-request package at
`.git-exclude/review-request/CTR-002-the-table-that-restates-the-rule/README.md`
reporting: the diff, whether you kept the heading and why, the gate results,
and **one sentence confirming you changed nothing else in `.github/`**.
