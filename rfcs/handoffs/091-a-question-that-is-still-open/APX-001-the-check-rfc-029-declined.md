# `APX-001` — The check `RFC 029` declined

**Round 1. A rider on `0.88.0`, authorized 2026-12-30.** It shares no code with
the question work and is here because the finding arose while scoping this
release, and this project builds a guard in the series it was found in
(`§10.61`–`§10.63`).

**Governing**: [`RFC 029`](../../accepted/029-only-a-check-keeps-a-document-honest.md)
`§7`, amendment 1 — `§3.2` reversed on the owner's decision 2026-12-30.

## Why this exists

`RFC 029 §3.2` considered this exact check and declined it:

> *"Measured across `0.71.0`–`0.75.0`, **both documents have that row at every
> single tag** — the check would have caught **nothing**, ever… the harm it
> prevents has not once occurred in **69 releases**."*

**Five releases were measured; sixty-nine were claimed.** Measured 2026-12-30
against every tag from `0.21.0`:

| Document | Tags `0.21.0`+ | Rows in range | Missing |
|---|---:|---:|---:|
| `requirements.md` | 68 | 65 | **3** — `0.30.0`, `0.31.0`, `0.87.0` |
| `external-design.md` | 68 | 63 | **5** — those three plus `0.22.0`, `0.23.0` |

The harm had already happened before the RFC was written, and `0.87.0` is the
latest instance — **four releases after the check was declined because it would
never fire.** Rule 4 (`Covers release` equals the workspace version) shipped
alone, and `0.87.0` moved that field in both documents while leaving both
tables behind. The two rules are the same invariant from opposite ends.

## The rule

**Both specifications' Appendix C must hold a row for the workspace version.**

- Population: `docs/specification/requirements.md` and
  `docs/specification/external-design.md` — the same two documents rule 4
  reads, named the same way, for the same reason.
- The version: `Cargo.toml`'s `[workspace.package] version`, read by
  `spec_scan`'s existing helper. **Do not add a second reader** — rule 4's is
  there and a second one is a second thing to drift.
- A row means a table row in that document's `## Appendix C` section whose
  first cell is the version, with or without surrounding `**`. Both documents
  carry bolded cells (`**0.56.0**`, `**0.52.0**`) and both forms must count.

## What it must not do

**It does not read the row's content.** `RFC 029 §7.4` holds the scope at
existence. A row saying *"Nothing this document describes changed"* is a
complete row — `external-design.md`'s `0.86.0` and `0.85.0` rows both say
exactly that.

**It does not police earlier releases.** `0.22.0`, `0.23.0`, `0.30.0` and
`0.31.0` have no rows and are recorded as a measured gap in both documents'
`0.87.0` rows. **Do not write them**, and do not make the rule scan history —
it asserts one row for one version.

**It adds no new policy.** `RFC 029 §1`'s own constraint: these rules encode
decisions already taken.

## The prose this corrects

`spec_scan.rs`'s module doc currently states the declined position as fact:

> *"**Appendix C's per-release row is out of scope on purpose, not by
> oversight**: measured across `0.71.0`-`0.75.0`, both specifications hold a
> row for the workspace version at every single tag — a check with a zero-catch
> record over 69 releases is cost with a story attached, and `RFC 029` §3.2
> declined it on exactly that evidence."*

**Correct it; do not delete it.** Keep the old reasoning visible with its
correction beside it, the way the register does — `requirements.md §6.5`'s
*"Corrected at 0.24.0"* is the shape. A reader should be able to see that the
decline was correct procedure on false data.

## Ordering you need to know about

**Both `0.87.0` rows were written by the architect at `c5dbfcb` and this
commit, before this rule lands.** The workspace version is `0.87.0`, so without
them the rule would arrive red against a gap it did not cause. Re-measure
rather than trusting that sentence: if either row is missing when you start,
**stop and report** — do not write it yourself.

**This rule goes red at the version bump**, exactly as rule 4 does: when
`Cargo.toml` moves to `0.88.0`, both Appendix C rows must be written in the
same change. That is the behaviour being bought, not a defect. Say so in your
report so the release candidate is not surprised by it.

## Acceptance criteria

1. The rule is a pure function over an `Input`, plantable without touching a
   real file — `spec_scan`'s own existing shape, stated in its module doc as
   *"a pure [`violations`] function over an [`Input`], so each rule is
   plantable"*.
2. **The rule is observed failing before it is trusted**, by planting: remove
   the `0.87.0` row from each document in turn, in a plant and not in the tree,
   and show the rule reporting each. Both documents, separately — a rule that
   only reads one of them passes this criterion falsely.
3. A test asserts the rule's verdict on the **real tree** and passes.
4. `cargo test -p peisear-web --lib` passes, real exit code reported, with the
   new test named in the report.
5. `cargo fmt --all -- --check` exit 0, and `cargo clippy` clean on the
   workspace's own configuration.
6. The module doc correction is in the same commit as the rule.
7. The report re-states both documents' missing-row sets, measured by the unit,
   and says explicitly whether it agrees with the table above.

## Out of scope

Rule 4, which is unchanged. The four older missing rows. Anything about
`0.88.0`'s question state.
