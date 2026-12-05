# DOCS-009 — A tag that outran its own commit

**Series**: [`074`](./README.md) · **Governing RFC**:
[`029`](../../accepted/029-only-a-check-keeps-a-document-honest.md) `§3.3`
**Status**: open. One round expected. **This unit closes `ISSUE-007`, which the
dev team found and reported.**

## §1 — the finding, and the credit for it

`changelog_scan` rule 7 requires every tag to have a changelog or archive
section. `released_tags()` enumerates tags with `git tag --list` and **no
filter against the commit under test**. On 2026-12-05 a queued CI run began
executing roughly 46 minutes after it was created, by which time `0.75.0` had
been tagged and pushed; the run was testing `7f3b29a`, an earlier commit that
was never meant to carry that section, and rule 7 failed.

The dev team diagnosed this independently and reported it, **including the
confirmation from the tag object itself that the tag had not been force-moved**
— which is the alarming explanation a reader reaches for first, and ruling it
out was the useful half of the report.

## §2 — what to build

**Rule 7 skips a tag only when that tag's commit is a strict descendant of the
tree under test.** Measured over all **69** tags:

| Formulation | Changed on `main`'s tip | Skipped on `7f3b29a` |
|---|---|---|
| current — no filter | 0 | 0, hence the false failure |
| ancestry filter | **1** | 2 |
| **strict descendant only** | **0** | **1**, exactly the future tag |

## §3 — two alternatives are refused, and the measurement is why

- **A plain ancestry filter is refused.** It would **stop checking `0.2.0`**,
  commit `215f5f8`, which sits on early history unreachable from `main`, and
  whose notes exist **only** in `changelog/0.1-0.9.md`. Rule 7 is today the one
  thing standing between that archive section and silent deletion. Trading it
  away to fix a race is the wrong direction.
- **The report's own alternative is refused**, and this is not a criticism of
  the report. Comparing each tag against `git show <tag>:CHANGELOG.md` verifies
  that notes existed **when the tag was cut** — which is history. The property
  rule 7 exists for is that notes exist **now**, so that a later commit cannot
  delete an archive section and stay green.
- **Process is not the fix, and that is a ruling, not an opinion.** Pushing the
  tag only after the release commit's CI is green is a good habit and the
  architect will keep it. But **exit criterion 9 was drafted and withdrawn
  before first use**, on the owner's reading that *a guarantee belongs in a job
  that runs itself*, and `DEC-056` orders the release legs without mentioning
  the previous commit's CI. **The window is in the documented procedure, not in
  anyone's carelessness**, so it is closed in code.

## §4 — acceptance

1. Rule 7 skips a tag when, and only when, that tag's commit is a **strict
   descendant** of the commit under test. A tag on an unrelated branch is still
   checked; `0.2.0` is still checked.
2. **Re-derive the `§2` table yourself over all tags**, state your method, and
   report any row that differs. Confirm explicitly that your implementation
   changes **nothing** on `main`'s tip — a fix to a false failure that alters a
   true result is not this fix.
3. **A planted regression proves the skip is narrow**, not just that the suite
   is green: construct the `ISSUE-007` shape (a tag whose commit descends from
   the commit under test) and show rule 7 passing, then show that a tag with a
   genuinely missing section still **fails**.
4. The doc comment records the race in one or two sentences — a queued run can
   execute after a tag it does not contain — and states the limit: the rule
   reads the working tree's changelog, not the tag's.
5. The gate was **run**, red then green. Plant by copying files; the tree is
   shared.
