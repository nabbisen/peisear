# Series 082 — Which storage, and how many instances

**Governing RFC**, accepted by the owner 2026-12-14 on the document as
proposed, unamended:

- [`rfcs/accepted/038-which-storage-and-how-many-instances.md`](../../accepted/038-which-storage-and-how-many-instances.md)
  — `§3` is the README rule, `§4` the single-owner rule, **`§5` the ordering,
  which is as binding as the content**, `§6` what to do if the measurement
  finds something, `§7` the refusals, `§8` what the RFC is unsure about.

**Release**: `0.81.0`, its **first authorized leg** (2026-12-14). The rest of
that release is unscoped and the cut is separate.

**Series `082` is closed. All three units are accepted; nothing here is open,
and no further round is coming.** Do not start work in this series again
without a new handoff.

**What it delivered** (`0.81.0`'s first leg): a visitor is told at the front
door that a storage choice exists and what the downloads contain;
`background-jobs.md` owns the multi-instance answer, measured; `scaling.md`
redirects to it from both places it used to invite the deployment; and a
published reassurance that was **false** — *"median-based trend math handles
this fine"* — is corrected.

**Previously:**
`STO-002` ran three rounds, and the two findings that mattered most in it
came from the unit rather than the architect: `scaling.md`'s second
invitation to run multiple instances, and the lead paragraph that still
called the notification dispatcher future work. **Both were found by reading
the page the way a reader does, from the top.**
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
| [`STO-002`](STO-002-one-owning-page.md) | One page answers the multi-instance question; the others link to it | — | **Closed, three rounds accepted** |
| [`STO-003`](STO-003-which-storage-at-the-front-door.md) | `README.md` gains a storage choice | — | **Closed, accepted first round** |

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
