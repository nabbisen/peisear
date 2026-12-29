# `AUD-009` — Rule 11: every backend, or one named scope

**Round 3. Lands only once rounds 1 and 2 are green.** Row **35**.

## The rule

> Every document in rule 11's declared population either **names every
> backend the register calls `Implemented`**, or **states which single
> backend it is scoped to**.

This is **`docs_scan` rule 10 read backwards**. Rule 10 asks: *does any
document deny a backend the register calls `Implemented`?* Rule 11 asks
the inverse: *does a document that should name them all, name them all?*
Same register, same backend iteration, opposite direction.

## Why it is the right rule, and why only one

Every documentation mechanism this project has runs **document → tree**:
`docs_scan`'s ten rules, `mdbook-linkcheck2`, the `DEC-028` sweep's pass 5,
`spec_scan`. Each takes a claim that is written and checks it. **Omission
is invisible to all of them by construction.** Rounds 1 and 2 of this
series are 45 omissions and contradictions that a complete, working scan
suite could not see.

Rule 11 is the smallest thing that changes the direction, because it runs
on a list the project **already keeps and already iterates** — the
register's `NFR-AREA-NNN — Persistent state on the <Backend> backend`
entries, read at runtime, which is exactly what rule 10 does today. No new
source of truth, no new vocabulary.

The project's own passing example is `backup.md:1-12`, which names all
three backends in its first paragraph. Its failing example was
`upgrade-runbook.md`, which `AUD-002` repairs. **Write the rule so that
`backup.md` passes and pre-`AUD-002` `upgrade-runbook.md` fails** — both
checked by planting, not by reading.

## The hard part: the population

`REQ-003` bounds this module — *"no rule here tries to judge prose"*. A
rule cannot decide for itself whether a document *"gives a
backend-specific operational procedure"*. So **do not try**.

Follow rules 2, 3 and 4: the population is a **fixed, enumerated list of
documents named in the rule itself**, read into [`Input`] like the others.
What is read **at runtime** is the backend list, from the register — never
the document list.

Then, as rule 8 already does for its own population, **assert the
population**: a test that the enumerated documents all exist, so that a
renamed or deleted page fails loudly instead of silently dropping out of
coverage. A rule whose population can shrink to nothing and still pass is
the defect this series is about, one level up.

**Choosing the list is this unit's real design work**, and it is yours to
measure and justify, not to infer from this document. The census taken on
2026-12-29 is the starting evidence, not the answer — backend mentions per
document: `backup.md` 34, `install.md` 28, `scaling.md` 23,
`crate-boundaries.md` 13, `configuration.md` 10, `background-jobs.md` 3,
`hardening.md` 2, `guides/README.md` 1; and **zero** in
`upgrade-runbook.md`, `deployment.md`, `observability.md`,
`data-retention.md`, `first-run.md`, `docs/README.md` and all four
architecture pages.

A zero is not by itself a failure — a page with no operational commands
has nothing to scope. **Report the list you chose, the ones you excluded,
and the reason for each exclusion.** An exception must be named and
reasoned in the code, the way rule 5's four exceptions are.

## The scope declaration

A document opting out by scope needs a form the rule can read. Define
**one** fixed phrase shape, as rule 1b does for crate counts, and
document it in the rule's own comment so a future author can satisfy it
deliberately rather than by accident. Do not accept several shapes.

## Row 35 — the header summary comes current here

`docs_scan.rs:7-55`'s numbered summary runs 1–5, 7, 10. **Rules 6, 8 and
9 exist in the body** — `:922`, `:1002`, `:1056` — and the header says so
itself, in bold, and records that it was *"left as found and reported
rather than silently repaired alongside an unrelated unit's own commit."*

This unit is no longer unrelated: it adds rule 11 to that summary. **Bring
6, 8 and 9 into it at the same time.** This is housekeeping on a declared,
deferred gap, not the correction of a false claim — describe it that way
in the commit.

## Acceptance criteria

1. Rule 11 exists, is called from `violations`, and is in the header
   summary — **with 6, 8 and 9 now present too**.
2. `cargo test -p peisear-web --lib` green, including
   `docs_scan::tests::the_repository_satisfies_the_live_rules`. Run it
   after the last edit and read the real exit code, not a pipe's.
3. **Planted and watched failing, both ways**: one plant that removes a
   backend from a covered document, one that removes a scope declaration
   from a scoped one. Each named in the report with the message it
   produced. A rule nobody has seen fail is a rule nobody has tested.
4. `backup.md` passes unmodified.
5. The population is asserted by its own test, and every exclusion is
   named and reasoned in the code.
6. The backend list is read from the register at runtime. **Not
   hard-coded** — a fourth backend must be covered automatically, as rule
   10 already manages.
7. The rule lands **after** every round-1 and round-2 unit. If it reddens
   on arrival, the ordering was wrong, not the rule — say so rather than
   weakening the rule to fit.

## Out of scope

Judging prose. Rewriting rule 10. Any document edit — rounds 1 and 2 own
those; if rule 11 fails on a document when it lands, that is a finding
about ordering, and the fix belongs in the round-1 unit that owns the
document.
