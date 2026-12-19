# `CLM-004` — the baseline marker

**Governing RFC**: [`041 §2`](../../accepted/041-a-claim-nobody-reads.md) —
the rule itself, applied to an instance `CLM-001` found rather than one the
RFC had enumerated.
**Files**: `docs/specification/requirements.md`,
`docs/specification/external-design.md` — **one table row's label in each,
and nothing else.**

## §1 — Why this unit exists, and who found it

**`CLM-001` found it and correctly refused to fix it**, reporting it as an
incidental because its own bounds forbade touching Appendix C. The
architect traced it and it is real:

| Tag | `requirements.md` | `external-design.md` |
|---|---|---|
| `0.76.0` | `0.76.0 (this baseline)` | — |
| `0.77.0` | `0.77.0 (this baseline)` | `0.77.0 (this baseline)` |
| `0.78.0` | `0.78.0 (this baseline)` | `0.78.0 (this baseline)` |
| `0.79.0` | **`0.78.0`** | **`0.78.0`** |
| today, at `0.80.0` | **`0.78.0`** | **`0.78.0`** |

**The marker moved at every cut and then stopped — at `0.79.0`'s cut, the
same cut that left both `Amended` fields stale.** One missed step, three
symptoms. **The architect's own criterion 5 and 8 walk at `0.80.0`'s cut did
not catch it either**; a unit reading the document did.

## §2 — The decision: the marker is removed, not corrected

`RFC 041 §2`'s rule decides this without needing a new argument:

- **Nothing reads it.** Confirm this yourself rather than taking it:
  `grep -rn "this baseline" crates/`.
- **Something else already carries the claim, and has a reader.** The header
  says `**Covers release**: 0.80.0`, and `spec_scan` rule 4 fails the suite
  when that disagrees with the workspace version. **A reader asking which
  release this document currently is already has a field that cannot go
  stale silently.**

**So: delete the parenthetical `(this baseline)` from the row label in both
documents, and nothing else.** The row keeps its version, its bold, its
position and every word of its content.

**Do not "fix" it by moving the marker to `0.80.0`'s row.** That is the
answer this leg exists to stop giving: a marker that must be moved at every
cut, by hand, which is precisely what was not done twice.

## §3 — What to check before you remove it

**One question decides whether this unit is right, and you are expected to
answer it rather than assume**: does *"(this baseline)"* mean something the
header does **not** say — for instance, that this row is the point the
document was last *re-consolidated*, as distinct from the release it
currently covers? `0.19.1`'s row reads *"0.19.1 baseline"* and describes a
consolidation.

- **If the marker means "last re-consolidation"**, then it is not stale at
  all, this unit is **wrong**, and the right output is a report saying so
  with the evidence. **Say that.** `RFC 041 §2` exists because three of the
  architect's own first answers were reversed; a fourth is welcome.
- **If it means "the release this document is the baseline for"**, the
  movement history in `§1` settles it: it tracked the cut, so it is stale,
  and `§2` applies.

Read both documents' own prose about what *baseline* means before deciding,
and quote what you relied on.

## §4 — Proof required

1. **The grep showing nothing in `crates/` reads the marker.**
2. **Your answer to `§3`, with the text you relied on quoted.**
3. The diff: exactly one row label changed per document, **and the row's
   content byte-identical otherwise** — show it.
4. `spec_scan` and `docs_scan` green; `cargo fmt --check`;
   `mdbook build docs/` — **every exit code read directly**.
5. **The rendered Appendix C table for both documents**, not the markdown:
   this project has published a torn table cell before.

## §5 — Bounds

- **One parenthetical per document. Nothing else in Appendix C changes** —
  no row removed, shortened, reordered or reworded.
- **No new check.** Not for this marker and not for `Covers release`, which
  already has one.
- **No `§10` entry opened or closed.** If you think this warrants one, say so
  and leave it to the architect.
- **No product behaviour change.**
