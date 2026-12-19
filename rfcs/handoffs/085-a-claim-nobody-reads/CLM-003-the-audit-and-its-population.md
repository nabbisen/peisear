# `CLM-003` — the audit, and its population

**Governing RFC**: [`041 §6`](../../accepted/041-a-claim-nobody-reads.md),
with `§7` items 4–6 as the proof required.
**Files**: pages under `docs/` only, and only where a statement is false.

## §1 — What this is for

The documentation has never been audited as a whole — only page by page, as
a unit happened to open one. **The evidence that a survey finds things no
check does is this project's own last fortnight**: `scaling.md` inviting
multi-instance in a second place, `background-jobs.md`'s lead paragraph
calling a shipped dispatcher future work, and `configuration.md`'s SMTP
section describing only the unset case. **All three were found by reading a
page from the top, not by any check.** The owner asked for this audit on
2026-12-16 and named the dev team as the right instrument for exactly that
reason.

## §2 — The population, and the floor

**Counted at proposal time: 32 markdown pages under `docs/` outside the
specification history.** That figure is the architect's and is **not to be
carried** — recount it with the same instrument before starting, state your
number, and if it disagrees, say so and investigate before reading anything.

**The floor** (`§10.36`'s shape, recorded fifteen times in this project):
your report states **pages read**, **pages skipped**, and **why** for each
skip. **A report that does not state its population is not accepted**, and a
report that reads a handful and concludes the documentation is current is
worse than no report at all.

## §3 — What counts, and what does not

- **Repair in-unit**: a statement a reader would act on that is **no longer
  true**. A command that no longer works, a count that has moved, a
  described behaviour the product no longer has, a path or flag that is
  gone, a cross-reference to something renamed.
- **Report, do not touch**: anything structural — organisation, modularity,
  duplication between pages, a page that should not exist, a page that
  should. **Reorganising documentation is not this unit's licence**, and the
  owner asked whether the pages *are* modular, which is a question to answer
  rather than a mandate to restructure.
- **Neither**: a wording preference. Not reported, not repaired. If you
  cannot say what a reader would do differently, it is not a finding.

## §4 — How to read, so the result means something

**Read each page from the top, as a reader does**, not by grepping for
suspicious words. Every one of the three findings above was invisible to a
targeted search and obvious to a reader at the first paragraph.

**For each false statement, record what made it false** — a release that
changed behaviour, a rename, a count that moved — because a page that went
stale at a release the project can name is evidence about the cut procedure,
not just about the page.

## §5 — Proof required

1. **The population, recounted with the runner**, stated as a number with
   the command that produced it; pages read and pages skipped, with reasons.
2. **A per-page table**: page, read yes/no, findings repaired, findings
   reported.
3. **For each repair**, the statement before and after, and what made it
   false.
4. `mdbook build docs/` — exit code read directly — and **the rendered page,
   not the markdown**, for every page whose prose changed.
5. `cargo fmt --check`, `clippy --workspace --all-targets -- -D warnings`
   and the full suite, since `docs_scan` reads these pages.

## §6 — Bounds

- **No page is created, deleted, renamed or moved.**
- **No restructuring**, including merging two pages that overlap — report it.
- **No change to `docs/specification/`** — `CLM-001` owns the two
  specifications this release touches, and the rest of that directory is out
  of scope for this unit.
- **No product behaviour change**, and no change to any check.
- **If the audit finds more than it can honestly repair in one round, stop
  and report.** A partial audit that says what it covered is a result; a
  complete-sounding audit that read half is the failure this project has
  recorded most often.
