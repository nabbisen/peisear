# `AUD-010` — Rule 12: the index against the tree

**Round 3. Lands after `AUD-007`.** The last unit in series `090`.

## The rule

> Every `.md` page under `docs/`, excluding the rule's own named
> exclusions, is linked from `docs/README.md`; and every page
> `docs/README.md` links exists.

**Exhaustively in both directions** — which is **rule 3's existing shape**
(`deployment.md`'s *What to ship* manifest against `static/`'s real
contents, both ways) pointed at a second pair. Not a new kind of rule: the
same kind, aimed at the surface that has no gate.

## Why this and not a restructuring

`docs/README.md` had drifted to **18 of 24** content pages. The reason it
drifted, and would drift again whatever shape it were given, is that **a
link check can only check the links that are there. It can never see a
missing one.** `mdbook-linkcheck2` validates every link in the file and
reported nothing, correctly, for all six absences.

`SUMMARY.md` is complete — 31 of 31, measured — and it is complete **by
hand**. Nothing asserts that a page on disk appears in it. `book.toml`
enforces only the other direction: a relatively-linked `.md` that is not
in `SUMMARY.md` fails the build. So the tree is the anchor here, not
`SUMMARY.md`.

Pointing the rule at the **filesystem** rather than at `SUMMARY.md` also
means it catches the case where both hand-kept surfaces miss the same new
page, which is the realistic failure.

## Design notes

**The exclusions are where this rule will go wrong.** On 2026-12-29 the
set was: `docs/src/` (not book content — `book.toml` records why that
directory keeps its misleading name), `docs/specification/history/`
(frozen, and deliberately outside the book), the six section `README.md`
files (`docs/README.md`'s own sections *are* those overviews), and
`docs/README.md` itself. **Name and reason each one in the code**, as rule
5 does with its four. An exclusion that is merely convenient today becomes
a hole nobody can see.

**Assert the rule's own population**, as rule 8 does: if the page count
can fall to zero and the rule still passes, it has the same blindness it
was written to remove.

Consider whether the rule should also read `SUMMARY.md`, so that a page on
disk missing from **both** surfaces fails once rather than twice. That is
a judgement call — decide it, implement one, and say which and why.

## Acceptance criteria

1. Rule 12 exists, is called from `violations`, and is in the header
   summary — which `AUD-009` has already brought current.
2. `cargo test -p peisear-web --lib` green, including
   `docs_scan::tests::the_repository_satisfies_the_live_rules`.
3. **Planted and watched failing, both ways**: one plant adding an
   unlinked page under `docs/`, one plant removing a link from
   `docs/README.md`. Both named in the report with the message produced.
4. Every exclusion is named and reasoned in the code.
5. The population is asserted by its own test.
6. `AUD-007` has landed and is green first. If rule 12 reddens on arrival,
   report the gap rather than widening an exclusion to absorb it —
   **widening an exclusion to make a rule pass is the one move this
   series exists to prevent.**

## Review outcome — accepted 2026-12-29

**Accepted, and it landed clean** — the commit touches only
`docs_scan.rs` and `tests.rs`, no document edit, zero residual. The
population arithmetic is exact: 35 `.md` under `docs/`, minus 3 history,
6 section `README.md`s, `docs/README.md` and `docs/SUMMARY.md` = **24**,
the same 24 `AUD-007` derived. Re-measured: `82 passed; 0 failed` in
`docs_scan`, **349 passed, 0 failed, 0 ignored** overall, real exit 0.

**The `SUMMARY.md` judgement in §3 is right and is the better design.**
Reading it would put two independent completeness claims in one rule and
duplicate an enforcement `book.toml` already performs, for no case rule 12
alone misses. One rule, one surface.

**Nit**: §2 is headed *"The six exclusions"* over **five** bullets, and
says `SUMMARY.md` went *"beyond the handoff's own named five"* — this
handoff named **four**. The code is correct; the prose miscounts. Recorded
only because this series exists because uncited counts drifted.

## Out of scope

Restructuring `docs/README.md` — `AUD-007` owns its content, and this rule
only reads it. Restructuring `SUMMARY.md`. Gating `operations/README.md`
or any other section index: it is correct today, and one rule on the one
surface that drifted is the whole of this unit. If a section index drifts
later, that is a later rule.
