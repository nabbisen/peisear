# `CLM-001` — the field and its chain

**Governing RFC**: [`041 §3`](../../accepted/041-a-claim-nobody-reads.md),
with `§7` items 1–3 and 5–6 as the proof required.
**Files**: `docs/specification/requirements.md`,
`docs/specification/external-design.md`,
`crates/peisear-web/src/spec_scan.rs` (**doc comment only**).

## §1 — What is wrong, and it is not that the field is stale

Both specifications carry an `**Amended**` header field with a chained
history. Each read `2026-12-10 (0.78.0)` going into `0.80.0`'s cut while
`0.79.0` had amended both — and `requirements.md` asserted, in the same
header, that the field *"moves only when something is amended, which at this
cut it is."* **The document said it had moved, and it had not.** The
architect corrected both fields at that cut; this unit removes the reason it
will happen again.

**The field had already been found six releases stale at `0.49.0`** and
corrected then, with a note asking that the next sweep check it rather than
assume. The next sweep did not, and nothing noticed for another thirty
releases. **That is the finding: not a stale value, but a claim with no
reader and a demonstrated one-release half-life.**

## §2 — Why deletion and not a check

Measured, and you should re-measure rather than take it:

- **Nothing in `crates/` reads the field.** `spec_scan`'s own module doc
  says so explicitly and calls it *"a different field making a different
  claim"*, marking it revisitable (`RFC 029 §4` item 3).
- **Appendix C's per-release row carries the same information with more
  detail, and is written reliably**, because writing it is part of the cut
  procedure. `spec_scan`'s doc records that across `0.71.0`–`0.75.0` **both
  specifications held a row for the workspace version at every single
  release**.

Two fields carry overlapping claims; one is maintained. A check would keep a
redundant field honest forever at a permanent cost. **The field goes.**

## §3 — What to do, in this order

1. **Build the coverage table first, and change nothing until it is done.**
   One row per release named in either chain: the release, what the chain
   says was amended, and whether Appendix C's row for that release names the
   same thing — `present`, `moved` (you added it to the row), or
   **`STOP`**.
2. **If any row is `STOP`, stop.** Report it and go no further: a fact that
   exists only in the chain must not be deleted, and whether it belongs in
   Appendix C is the architect's call, not this unit's.
3. **Remove the field from both specifications** — the header field, its
   whole chain, and **any sentence promising the field's own discipline**
   (`requirements.md` carries at least one; `external-design.md` carries its
   own version).
4. **Correct `spec_scan`'s doc comment**, which currently describes a field
   that will no longer exist, in both the module doc and
   `covers_release_violations`'s own comment. **Doc comment only — no rule
   changes, no behaviour change.**
5. **Say where the information now lives**, once, in each document's header:
   a reader who wants to know what changed when is pointed at Appendix C.

## §4 — Counting, and the trap in it

The word *Amended* occurs **49** times in `requirements.md` and **30** in
`external-design.md`. **Most of those are not the header field.** They are
per-entry notes of the form *"Amended 2026-11-11 (`NAME-001`, `060`,
0.62.0)"*, which belong to the entry they annotate and **stay**.

**Report both counts separately, before and after.** A single number for
both means the work was not done, and the architect will read it that way.

## §5 — Proof required

1. **The coverage table**, in the report, complete.
2. `grep -rn "Amended" crates/ docs/ rfcs/` after the removal, with every
   surviving mention enumerated and each justified as a per-entry note or as
   history (`rfcs/` holds accepted RFCs and is **not** edited by this unit).
3. **`spec_scan` green**, and the renamed/edited doc comment quoted in the
   report.
4. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D
   warnings`, the full suite, `mdbook build docs/` — **every exit code read
   directly, not through a pipe to `tail`**.
5. **The rendered book for both specification pages**, not the markdown.
   This project has published a torn table cell for three releases behind a
   warning that three rounds called cosmetic.

## §6 — Bounds

- **No Appendix C row is removed or shortened.** They are what makes this
  safe.
- **No other header field is touched** — `Covers release` has a reader and
  stays; `Document status`, `Supersedes`, `Prepared` and `Language` are out
  of scope for this unit even if one of them looks stale. **Report, do not
  remove.**
- **No `§10` entry is opened or closed.** If you believe this warrants one,
  say so in the report.
- **No product behaviour change.**
