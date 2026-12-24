# `IDX-001` — The index contributors read first is read by something

**Series [`088`](README.md). Not in flight — `SUR-001` first. Governed by
[`RFC 044`](../../accepted/044-a-convention-nobody-reads.md) `§5.2`.**

## 1 — What is wrong

`rfcs/README.md` is *"what new contributors read first"* by `RFC 000`'s own
words, and the index's **Conventions** say to update it *"in the same change"*
that moves a file between folders.

Measured 2026-12-24: **8 of 47 RFC files have no index entry** — `031`, `032`,
`033`, `039`, `040`, `041`, `042`, `043`, every one of them in `accepted/`.
The population is `accepted/` and `done/`; **`archive/` and `proposed/` are
empty**, and `rfcs/handoffs/` is not an RFC folder.

The roadmap row for this measured **4 of 33** on 2026-12-05, repaired all six
findings it had, and closed with *"nothing stops the seventh."* **The seventh
through fourteenth have happened.** Four of the eight are RFCs the architect
filed himself, which is the point: the convention is written, it is read by
nobody, and the person who wrote it breaks it.

**Re-derive all of this before you build anything** (`RFC 044 §6`). If your
count disagrees, **your count wins** and the RFC gets corrected.

## 2 — Task 1: the check

Every `NNN-slug.md` under `rfcs/accepted/` and `rfcs/done/` appears in
`rfcs/README.md`. **A directory walk and a substring test** — the row's own
words, and `entry_criterion_scan`'s shape.

- **Where it lives is yours to choose, with a reason in the report.**
  `entry_criterion_scan` already reads `rfcs/accepted/`, so the directory is
  already walked somewhere in `crates/peisear-web/src/`. Putting the rule
  beside a walk that exists is cheaper than a second walk; a separate module
  is clearer. **Measure the cost of both in lines and say which you chose.**
  Do **not** add a new crate, a new test harness, or a dependency.
- **The link direction is already green** — every index link resolves today —
  so the check that matters is the other one: every file present in the index.
  **Verify that the green direction is still green** and say so; do not build
  a check for it on the architect's word.
- **State the population in the failure message.** A red run must say which
  file is unlisted, not that a count disagrees.

## 3 — Task 2: the deletion, and the half of it that must not happen

The Conventions carry this line:

> Take the next free number when opening an RFC: **031**. *(Re-derive it from
> the folders rather than trusting this line — it has gone stale twice …)*

It reads **`031` while `043` is accepted and `044` is now in `accepted/`
too** — stale by thirteen when it was measured, and **stale on a line that
warns on its own face not to trust it.**

**Delete the next-free-number claim**, on `RFC 041`'s ranking of removal above
building a reader: a hand-maintained next-free-number *must* go stale, and the
folders answer the question exactly. Tell the reader to derive it — which is
what the parenthesis already tells them.

**But only that claim.** The same line records that **`023` is spent with no
file anywhere**, because a number was assigned, withdrawn into `DEC-060`, and
must never be reissued. **That is true, useful, and deleting it would throw
away the one fact on the line that no folder walk can reconstruct.** Keep it,
and keep it findable.

**This was caught in the philosophy check, not in the scope** — the first
version of this unit said *"the line is deleted"* and would have taken the
spent-number record with it. **Do not restore the wider deletion.**

## 4 — What is not yours

- **The eight missing entries are the architect's prose.** An index row here
  describes a decision the architect made, in his register. They will be in
  place before your check needs to pass. **If they are not, say so and stop**
  — do not write them, and do not make the check pass by narrowing it.
- The open question the roadmap row carried — *"whether checks on the RFC
  process belong in the same suite"* — **is already answered by a shipped
  check**: `entry_criterion_scan` reads `rfcs/accepted/` from `peisear-web`'s
  suite today. **It is not an open question and does not need raising.**

## 5 — Proof required

1. **The check seen to fail**: remove one entry from the index in your working
   tree, run it, **quote the failure message**, restore the entry. A rule this
   project has not watched go red is not shipped.
2. **The check seen to pass** against the repaired index.
3. **The count re-derived with the runner** after the repair, not carried from
   `§1` — `ls | wc -l` against the folders and the index, immediately before
   you write the number.
4. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --
   -D warnings`, and the documented per-target block (`DEC-007`: per crate and
   per target, **never** `cargo test --workspace`).
5. **The edited index read as rendered**, not as markdown — the Accepted
   section is a table, and a stray `|` inside a cell has broken a table in
   this repository before.

## 6 — What this unit does not do

- It does not touch any tag, any release, or any published artefact.
- It does not renumber, move or withdraw any RFC.
- It does not amend a requirement.
- It does not check `rfcs/handoffs/`, which is not an RFC folder.
