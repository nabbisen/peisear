# DOCS-011 — The criterion that checks itself

**Series**: [`074`](./README.md) · **Governing RFC**:
[`029`](../../accepted/029-only-a-check-keeps-a-document-honest.md) `§3.4`
**Status**: open. One round expected.
**The decision here is already the owner's, taken 2026-11-26.**

## §1 — the finding

**Entry criterion 1** requires that a series' governing RFC exists in
`rfcs/accepted/` and is named by the series `README.md`, before any unit of
that series may start. Nothing checks it.

Re-confirmed 2026-12-05: `grep -rni 'entry criterion' crates/ --include='*.rs'`
returns **0**, and all **6** occurrences of `rfcs/accepted` in Rust source are
scope lists and doc comments, not a check. The criterion is stated in prose, met
by hand, and asserted in each series README by the architect — who is the same
person it constrains.

## §2 — what to build

**A series `README.md` must name a path under `rfcs/accepted/` that exists.**
The owner's settled scope has a **floor at series `069`**: earlier series are
not subjects of this check. Confirm that floor against the record before you
rely on it, and **report rather than assume** if what you measure disagrees —
`rfcs/handoffs/` holds far more series than any index of them lists, and that
gap is already on the record.

## §3 — what is NOT in scope

- **`changelog_scan` rules 4 and 6 are `DOCS-010`.** Settled the same day as
  this one; not the same work.
- **No check on what the RFC *says***, only that the named path exists. Whether
  an RFC's questions are resolved is entry criterion 2 and it is judgement.
- **No change to the criterion itself.** If the criterion as written cannot be
  checked without being reinterpreted, that is an **escalation to the
  architect**, not a reinterpretation you make.

## §4 — the recursion, named up front

**This check's first subject is the file that declares it.** Series `074`'s own
README names `rfcs/accepted/029-only-a-check-keeps-a-document-honest.md`, and
once this check exists it will read that line.

That is intended, and it is the honest test of the unit: **the check must pass
on this series' README without being told about it** — no allowlist, no
special-case for `074`, no skip for the series that introduced it. If you find
it cannot be done without a special case, **stop and escalate**; the architect
owes this series that resolution, and a special case silently added would make
the first check of the criterion exempt the first file it is meant to govern.

## §5 — acceptance

1. A check in `peisear-web`'s scan suite reads each series `README.md` at or
   above the floor, extracts the `rfcs/accepted/` path it names, and fails when
   that path is missing or does not exist — naming the series and the path.
2. **It was seen to fail**, with a plant made **by copying files**: point a
   series README at a nonexistent accepted RFC, record red, restore from your
   copy, record green.
3. It passes on **every** series at or above the floor as the tree stands, with
   `074` among them and **not** special-cased. If any series at or above the
   floor fails, that is a finding to **report** — it may be a real gap in the
   record rather than a bug in your check, and the architect decides which.
4. The floor is **stated in the doc comment with its reason**, so a later reader
   does not read a green run as covering series `001`–`068`.
5. The gate was **run**, red then green.
