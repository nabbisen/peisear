# `QST-005` — The documents this release owes

**Round 3. Lands last, because it records what the other units did.**

## `requirements.md §4.17` — two entries

`RFC 050 §4` proposes two, beside `FR-COM-001`/`-002`:

- one that a comment **MAY** carry a question state;
- one that closing **MUST** be explicit and **MUST** name *answered* or
  *withdrawn*.

**The numbers are `FR-COM-003` and `FR-COM-004`.** `FR-COM-003` is free and
this is deliberate: `RFC 034` proposed it, the owner's second philosophy review
withdrew it with the notification trigger, and `RFC 034 §7.1` recorded that
*"no identifier is spent"* precisely so it could be used later. **Say in the
entry that the number was reserved this way** — a reader meeting `FR-COM-003`
in `0.88.0` after reading `RFC 034` must not think it is the withdrawn one.

**Write the status each entry has earned at the moment of writing**
(`§0.6`), not `Specified` to be moved later: rounds 1–3 ship and are tested
before this unit is transcribed, exactly as `FR-COM-001`/`-002` did at
`0.79.0`. **Name the test that asserts each entry** — `A requirement marked
`Implemented` names the test that asserts it` is the directory README's rule.

## `§11` — one amendment, narrow

`RFC 050 §4`: `§11`'s deferred list narrows **kinds** to *kinds other than
`question`*. **Mentions, threading, digests, inbound e-mail and search coverage
are untouched** — do not reword them, do not regroup them, do not remove the
*Webhook channel* row.

Follow the shape `§11` already uses for this: its `0.79.0` note begins *"Comments
removed from this table"* and names what remains deferred rather than deleting
a row. Amend, do not rewrite.

## `Appendix A` — one row and the totals

**Re-sum from each entry's own governing `*Status*` line**, per `DEC-028`'s
standing instruction, not by adding the delta. Measured on the tree before this
unit: *Issue conversation* reads `2 | 2 | — | — | — | —`, the functional total
`104 | 101 | 1 | 1 | 1 | 0`, and the population guard asserts **182**.

Two entries added makes the row `4`, and the functional total and population
move with it. **Do not write those numbers from this paragraph** — re-derive
them and report both the figures and the arithmetic, the way every
re-derivation note in that appendix does.

`FR_AREAS` and `AREA_NAMES` in `spec_scan.rs` **already carry `COM`** (added at
`0.79.0`, when the split boundary moved to `AREA_NAMES[..17]`). **No change is
needed there**; confirm it rather than assuming it.

## `spec_scan`'s population test

`requirement_entries_is_182_on_the_real_tree` is named for its number. Update
the assertion **and the test's own name** — a test called `_is_182_` asserting
184 is the class `§10.17` records, where an assertion keeps passing while no
longer testing what it names.

**`APX-001` landed in round 1 and also edits this file.** Rebase onto it; this
should be a constant and a name, not a conflict.

## Both `Appendix C` rows

`requirements.md` **and** `external-design.md` each need a `0.88.0` row.
`RFC 029 §7`'s check — live since `APX-001` — asserts exactly this against the
workspace version, so **the rows and the version bump land together or the gate
is red**. That is the behaviour the rider bought.

`external-design.md`'s row may well read *"Nothing this document describes
changed"* — check whether that is true, since `QST-003` adds user-visible
strings and `§10` is that document's catalogue. **If `QST-003` touched it, say
what changed.**

## `§10.1`'s two numbers — added 2026-12-31, before this unit started

**Scope added after this unit was written, and stated here rather than
assumed.** `QST-004` found it; `§10.1` was in no unit. This is recorded as an
addition because a criterion that quietly acquires a new subject stops
describing what the unit must do.

`§10.1`'s `DEC-030` sentence reads *"ship the **five-indicator set** this
assessment describes rather than hold the health feature for a **sixth
indicator** with no data model behind it"*. **Both numbers are wrong.** The
assessment's own paragraph, three lines above, names **six** implemented
indicators, and the code has exactly those six (`ALL_INDICATORS`,
`IndicatorKind`). So the shipped set is six, and `Dependency tightness` — the
one `DEC-030` declines — would be the **seventh**.

**This is not a record that was true when written**, so it does not get a
tense marker the way `Appendix C`'s `0.75.0` row keeps its `35`. Dated at
source: `WipCompliance` entered the code 2026-05-07, `§10.1`'s six-indicator
prose was written 2026-09-24, and the *"five-indicator set"* sentence was
written **2026-10-13** — three weeks after the paragraph it summarises
already said six.

**Correct the two numbers. Do not touch the decision.** `DEC-030`'s ruling —
ship without `Dependency tightness`, which has no data model behind it — is
sound and unchanged. **Keep the wrong wording visible** beside the
correction, per `docs/specification/README.md`.

**Bounded, and re-measure the bound yourself**: `grep -rnoiE 'five[- ]indicator|five indicators' docs/`
returned **exactly one** hit on 2026-12-31. **`FR-HLT-001` is correct and must
not be amended** — it names six properties, and the series README's rule that
this series does not amend it stands.

## Acceptance criteria

1. `FR-COM-003` and `FR-COM-004` exist under `§4.17`, each naming its asserting
   test, each stating the reserved-number history for `003`.
2. `§11`'s kinds row narrowed; `git diff` on `§11` shows **no other change**.
3. Appendix A's row and both totals re-derived, with the arithmetic in the
   note, and the report stating the method was re-summing rather than adding
   the delta.
4. `spec_scan`'s population test **renamed and re-asserted**, passing.
5. Both Appendix C rows present; `APX-001`'s rule passes on the real tree.
6. `cargo test -p peisear-web --lib` passes — `spec_scan`, `docs_scan`,
   `rfc_index_scan` and `entry_criterion_scan` all read what this unit edits.
7. `cargo fmt --all -- --check` exit 0, and the report gives every command's
   real exit code.
8. `§10.1`'s two numbers corrected, the `DEC-030` decision itself unchanged
   (shown by `git diff` touching only the figures and the added correction
   note), the wrong wording kept visible, and the one-hit `grep` bound
   **re-measured by this unit**. `FR-HLT-001` untouched.
9. The report states which sections of both specifications it read and which it
   did not.

## Out of scope

Any code behaviour. Any requirement outside `§4.17`. `FR-HLT-001` and every
`FR-NTF-*` entry are named by `RFC 050 §4` as **not amended, on purpose** — if
this unit finds itself editing either, it has left its scope.
