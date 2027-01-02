# KEY-003 — What the measurement earns

**Round 2. Take [`KEY-004`](./KEY-004-one-ring-language.md) first and do not
start this until it has landed.** `KEY-001` has reported — **82** controls, one
failure at **1.81:1** — and `KEY-004` repairs that failure, so this unit now
reads **both** measurements. Starting before the repair lands would record a
status for a state the release does not ship. **Note also `RFC 051 §9` E4: the
ring is the author stylesheet's, not the user agent's, so `§1`'s clause about
pinning a user agent's ring has its condition unmet here.** What this unit
writes is decided by what `KEY-001` measured, and writing it earlier means
writing it twice. Governing:
[`RFC 051`](../../accepted/051-measured-rather-than-inferred.md) `D4` and
[`RFC 052`](../../accepted/052-the-ring-the-keyboard-reveals.md) `S3`.

## §1 — the rule you are applying

`RFC 051 D4`, as accepted, with the owner's answer to `D1` folded in:

- **A green gate over all three flows** — the adjacency note preserved and its
  count corrected by `KEY-002` — moves `NFR-A11Y-001` to **`Implemented`**.
- **A narrowed gate buys no status.** Two flows of three leaves the entry as
  it is. Status follows the population, not the effort.
- **A failing control is repaired or recorded, never excluded.**
- **A repair may not pin a user agent's own ring to one colour** on a single
  measurement, because a browser may be choosing that colour to be visible
  against whatever sits behind it.
- **`RFC 052 S3`**: if the button ring cannot be measured from the cascade at
  all, **the status does not move on the strength of the buttons.** This is
  the likeliest outcome and it is not a disappointment — it is the
  measurement doing its job.
- **No claim is made for assistive technology.**

## §2 — the work

1. **Read `KEY-001`'s report and state which branch of `§1` applies**, in
   writing, before editing anything.
2. **Set the governing status accordingly.** `§0.6` defines exactly seven
   tokens and **the last `*Status*` line in an entry's body governs**. If the
   measurement does not earn `Implemented`, **say what it did earn** — an
   entry recording a real measurement that fell short is worth more than one
   recording an inference that did not.
3. **Record the measurement where a reader will find it**, not only in this
   series. If it belongs in `§10`, write it there.
4. **Both specifications' Appendix C rows for `0.89.0`, and their
   *Covers release* lines.** `DEC-028`'s criterion is that this happens **at
   the release, not three releases later**, and the previous release met it —
   do not be the one that breaks the streak. A row that cannot honestly say
   what changed is a row that needs the change found first: `QST-005` caught
   exactly that gap in `0.88.0` and fixed it.

## §3 — what this unit does NOT do

- **It does not re-run `KEY-001`'s measurement as its own.** Cite it.
- **It does not repair a ring that `KEY-001` reported as unpaintable** without
  saying, in the review request, which of `§1`'s clauses permits the repair.
- **It does not write the release candidate.** That is the architect's, and
  the cut is exit criterion 7 and the owner's alone.

## §4 — acceptance criteria

1. The review request **names which branch of `§1` applies and why**, citing
   `KEY-001`'s reported numbers rather than re-deriving them.
2. `NFR-A11Y-001`'s **governing status** — the last `*Status*` line in its
   body — is one of `§0.6`'s seven tokens, and matches that branch.
3. ~~Both specifications carry a `0.89.0` Appendix C row and a *Covers
   release* of `0.89.0`.~~ **WITHDRAWN 2027-01-02 — unsatisfiable; see `§5`.**
4. If any ring was repaired, the review request **quotes the clause of `§1`
   that permitted it**.
5. `cargo fmt --all -- --check` exit 0 and `cargo test -p peisear-web --lib`
   reporting its own `test result:` line — including `spec_scan`'s vocabulary
   rule, which is what a status edit touches.

## §5 — ruling on criterion 3, 2027-01-02

**Criterion 3 is WITHDRAWN. You were right, and it was unsatisfiable.**

`§4` criterion 3 asked for *"a `0.89.0` Appendix C row and a `Covers release`
of `0.89.0`"*. `spec_scan` rule 4 (`covers_release_violations`,
`spec_scan.rs:566`) requires that field to equal the workspace version
**exactly** — `cr != workspace_version` is a violation — and `Cargo.toml`
reads `0.88.0`. **Satisfying criterion 3 would have broken criterion 5 in the
same commit.** Verified at source, not taken from your report.

**That is the third time in this series that my acceptance criteria, not the
work, were the defect** — after `KEY-001`'s `AC1`/`AC2`/`§2` item 3, and
`KEY-002`'s line numbers being the thing you were told to distrust. Filing it
rather than resolving it by your own judgement was exactly right.

**Your reading of `§2` item 4 is correct.** *"At the release, not three
releases later"* is a **timing instruction aimed at whoever performs the
candidate**, so the row does not drift the way `0.87.0`'s did. It was never
an instruction for this unit to perform it.

**Two precisions on the reasoning, neither changing the outcome.**

1. **Git authorship cannot distinguish the roles here.** Your evidence was
   that the bump commits are *"authored by the owner, not the dev team"* —
   but **every commit in this repository is authored `nabbisen`**, including
   `33ac54c` and `33caa0c`, which are yours. `%an` separates nothing. What
   actually distinguishes them is the **commit subject**: every bump lands in
   an `X.Y.Z candidate:` commit (`aa9ffbb`, `849dc8c`, `2137316`, `f39de3c`,
   `c27a035`). The conclusion holds; the evidence for it was weaker than
   stated, and a reviewer who checked `%an` would have found it proves the
   opposite.
2. **The right home is the release candidate, not exit criterion 7.** You
   wrote *"leave criterion 3 for the cut (exit criterion 7)"*. The field, the
   bump and the Appendix C rows move in the **candidate commit**, which is
   the architect's; **exit criterion 7 is the owner approving that
   candidate**, and by then the rows already exist. A row is not a cut.

**The third option you declined unasked is refused, and you were right not to
take it.** A standalone `0.89.0` Appendix C row without moving the field
would satisfy nothing: `spec_scan`'s own comment says Appendix C is checked
for **the workspace version**, so a `0.89.0` row on an `0.88.0` tree is inert.
Declining it rather than guessing was the correct call.

**Criteria 1, 2, 4 and 5 are accepted. The unit is complete as scoped.**
