# Series 082 — Which storage, and how many instances

**Governing RFC**, accepted by the owner 2026-12-14 on the document as
proposed, unamended:

- [`rfcs/accepted/038-which-storage-and-how-many-instances.md`](../../accepted/038-which-storage-and-how-many-instances.md)
  — `§3` is the README rule, `§4` the single-owner rule, **`§5` the ordering,
  which is as binding as the content**, `§6` what to do if the measurement
  finds something, `§7` the refusals, `§8` what the RFC is unsure about.

**Release**: `0.81.0`, its **first authorized leg** (2026-12-14). The rest of
that release is unscoped and the cut is separate.

**`STO-001` is closed, both rounds accepted — take `STO-002` next.**
Round 1 found the mechanism this series' own handoff failed to name: the
variance is not in edge detection but in the dispatch cooldown's
check-then-act. **Round 2 then falsified the architect's follow-up reading
outright** — it was not a wider window, and the unit said so plainly when
asked to. **Working rule 18 caught the architect twice in the series that
introduced it**, which is the rule working. **Round 2 also surfaced a
finding that is not about running two instances at all; it is with the
architect, and `STO-002` does not describe it.**

**Take `STO-001` first, and do not start `STO-003` early.** `RFC 038 §5` is
explicit: the measurement comes before the sentence, and the README section
may not ship ahead of the answer it would send readers toward.

| Unit | What it does | Depends on | State |
|---|---|---|---|
| [`STO-001`](STO-001-what-a-second-instance-does.md) | Measure what two instances against one database actually duplicate | — | **Closed, both rounds accepted** |
| [`STO-002`](STO-002-one-owning-page.md) | One page answers the multi-instance question; the others link to it | — | **Rounds 1–2 accepted. Take `§7` — the last round: one paragraph the architect missed, plus one operator-facing sentence** |
| [`STO-003`](STO-003-which-storage-at-the-front-door.md) | `README.md` gains a storage choice | `STO-002` | Waiting |

## The rule this series is built on

**The documentation says what was measured.** Not what the code looks like it
should do, not what would be reassuring, not what a reader hopes. If the
measurement is uncomfortable, the page says the uncomfortable thing, and
`RFC 038 §6` sends the product half of it back to the architect rather than
letting a documentation unit paper over it.

## What this series must not do

From `RFC 038 §7`:

- **No change to any backend's code, defaults, or feature flags.**
- **No new CI job.**
- **No claim that multi-instance is supported, and none that it is not**,
  beyond what `STO-001` measures.
- **No marketing of PostgreSQL over SQLite.** SQLite stays the default and
  stays right for most readers; this series is about a reader being able to
  tell which one is theirs.
- **Do not rewrite `scaling.md`'s or `install.md`'s substance.** They are
  good. `§4`'s single-owner rule is the only structural change.

## Working rules

1–17 carry over from series `079`–`081`. The ones that bite here:
**bounded measurement, bounded claim** (a page is a published claim, and this
series writes pages); **count with the runner**; and **report improvements
over instructions**.

**And one this series adds, from `RFC 038 §8`:**

18. **A mechanism read from code is a hypothesis.** `RFC 038 §1`'s
    notification race was reasoned out at source and has never been observed.
    Twice this month a source-read mechanism turned out differently when
    measured. **Measure it; do not confirm it.**

## Reporting

One package directory per unit under `.git-exclude/review-request/`, with
`README.md` as its entry point. Name real exit codes, count with the runner,
and run `mdbook build docs/` for any change under `docs/` — the book's link
checking is a gate, and a moved anchor is how a documentation change breaks
a page nobody looked at.
