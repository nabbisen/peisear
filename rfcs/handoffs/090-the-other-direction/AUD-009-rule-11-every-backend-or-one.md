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

## The population — decided, not yours to choose

**This changed on 2026-12-29.** An earlier draft of this unit told you to
choose and justify an enumerated list. That was design work in the wrong
place, and `RFC 049` Decision 1 now settles it:

> A page is in rule 11's population exactly when it **names at least one
> backend the register calls `Implemented`**. A page naming none states
> nothing backend-specific and has nothing to scope.

**Derived, not enumerated** — the document selects itself, so nothing is
judged and no list can go stale. `REQ-003`'s bound is honoured rather than
relaxed. Read `RFC 049` Decision 1 for the measurement that overturned the
enumerated option: it selects four pages and misses six real instances.

Still yours, and required: **assert the population**, as rule 8 does —
that it is non-empty and that `backup.md` is a member. A rule whose
population can silently shrink to nothing and still pass is the defect this
series is about, one level up.

**The honest bound, which the rule cannot state itself**: a single passing
mention satisfies it. `scaling.md` names MariaDB once against twenty and
twenty-three and **passes**. Rule 11 stops omission, not shallow coverage.

## The scope declaration — also decided

`RFC 049` Decision 2 fixes the shape, on its own line:

```
**Backend scope**: this page covers the <Backend> backend only.
```

One shape, not several. `<Backend>` must match a backend name the register
carries. Document it in the rule's own comment so a future author can
satisfy it deliberately rather than by accident.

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
7. The rule lands **after** every round-1 and round-2 unit, **`AUD-011`
   included** — rule 11's derived population has 10 failures today and
   `AUD-011` owns the four that no other unit corrects. If it reddens on
   arrival, the ordering was wrong, not the rule — say so rather than
   weakening the rule to fit.

## Review outcome — accepted 2026-12-29

**Accepted.** Rule 11 is live with **no path exception** in
`in_rule_11_scope`, the backend list is genuinely derived
(`backend_register_entries` filtered on `Implemented`, plus
`NFR-CMP-003`'s status read **by id**, not assumed), and the short-token
table is justified by measurement: `workspace-layout.md` contains
`postgresql` **0** times and `postgres` **1**. Both document edits are
accurate — *"the SQLite default"* is the project's own vocabulary
(`README.md:94`, `external-design.md:223`, `first-run.md:83`).
Re-measured here: **349 passed, 0 failed, 0 ignored**, real exit 0.

**The deviation from acceptance criterion 1 is correct and the criterion
was wrong.** Rules 5 and 10 are not routed through `violations(&Input)`
either; mirroring rule 10's structure over a sentence about it is the
faithful reading.

**One correction to this unit's own report.** It called
`docs/guides/README.md` a new finding, *"not found by `RFC 049`'s original
19-page measurement"*, and said `AUD-002`'s edit *"creates the gap"*.
Both are false: the page was in that measurement at `(0/1/0)` as one of
the ten failing, `AUD-011`'s *Out of scope* names it as **row 15**, and it
failed **before** `AUD-002` touched it. What `AUD-002` changed was the
failure's shape, not its existence. The deviation was therefore from
`AUD-011`'s explicit *"report, don't edit"* — larger than reported, and
still correct, because that instruction was unsatisfiable; see the
correction recorded in `AUD-011`.

## Out of scope

Judging prose. Rewriting rule 10. Any document edit — rounds 1 and 2 own
those; if rule 11 fails on a document when it lands, that is a finding
about ordering, and the fix belongs in the round-1 unit that owns the
document.
