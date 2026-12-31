# `QST-004` — The four proofs

**Round 3. Lands only once rounds 1 and 2 are green.**

`RFC 050 §5` names four properties and this unit is exactly those four. **Each
is asserted, never assumed**, and the first is additionally proved non-vacuous
by planting the violation.

## Proof 1 — the issue's `updated_at` does not move

> *"A question's state change leaves the issue's `updated_at` **byte-for-byte
> unchanged**, held by a test and proved non-vacuous by planting the violation
> — the same property `0.79.0` established for adding a comment."*

**Byte-for-byte**, not *equal to the second*. `0021_updated_at_millisecond_precision`
exists because precision matters here, and `0017_updated_at_single_authority`
put `updated_at` under one authority via triggers (`NFR-CONC-003`).

**The plant is required, not optional.** Make the state change touch
`issues.updated_at`, watch the test go red, revert the plant, watch it go
green. A test never observed failing is a test whose subject is unproven —
`§10.17` is this project's standing record of assertions that pass while no
longer testing what they name.

Target: `cargo test -p peisear-web --test updated_at_authority`, which already
owns this property, plus `--test issue_comments`.

## Proof 2 — an open question on a `done` issue is legal

> *"An **open question on a `done` issue** is legal, asserted rather than
> assumed."*

`RFC 050 D5` calls this *"the more useful of the two"* states and `RFC 034
§2.5` already lets a done issue take comments. Assert the full cross product
both ways: an **asked** question on a `done` issue, and an **answered**
question on an `open` issue. `D5` declares both ordinary; a test that covers
one is half the proof.

## Proof 3 — closing requires an explicit action

> *"Closing requires an explicit action: no test may close a question by adding
> a comment."*

Read that clause twice: it constrains **the tests as well as the code**. A
fixture that closes a question as a side effect of posting a comment would make
proof 3 unfalsifiable. Assert that adding a comment to an issue leaves every
question on it in the state it was in.

## Proof 4 — no indicator value changes

> *"No indicator value changes when a question is asked, answered or
> withdrawn."*

`RFC 050 D6` is a refusal rather than an omission, grounded in `RFC 034 §2.1`,
`requirements.md §1.5` and pillar 3. **Assert it over computed indicator
values**, before and after each of the three transitions — not by grepping that
the code does not call the health module. A grep proves what the code says; this
proof is about what it computes.

Targets: `cargo test -p peisear-web --test health_explainability` and
`--test basis_route`, plus `cargo test -p peisear-core --lib`.

## Acceptance criteria

1. Four proofs, each with its own named test, listed in the report by name.
2. **Proof 1's plant is performed and reported**: the diff that broke it, the
   red output, and the green after reverting.
3. Proof 2 asserts **both** limbs of the cross product.
4. Proof 3 asserts the negative, and the report confirms no fixture in this
   unit closes a question by commenting.
5. Proof 4 compares **values**, and the report says which indicators were read
   and which were not. **Name every indicator in the set.**

   *Corrected 2026-12-31, after the unit landed.* This criterion read
   *"`FR-HLT-001`'s set is five indicators — name them."* **Five was wrong.**
   `ALL_INDICATORS` holds **six** — `Throughput`, `Staleness`, `Activity`,
   `BusFactor`, `LongStale`, `WipCompliance` — and `IndicatorKind` has
   exactly those six variants. `FR-HLT-001` itself names six properties and
   is right; the architect took "five" from `§10.1`'s `DEC-030` sentence
   without checking it. **The unit measured six, reported the discrepancy
   rather than matching either number, and held its proof over all six** —
   which is what the series' standing instruction asks for, and it is the
   reason `QST-005` now carries `§10.1`'s correction.
6. All of `cargo test -p peisear-web --test issue_comments`,
   `--test updated_at_authority`, `--test health_explainability`,
   `--test basis_route`, `cargo test -p peisear-web --lib`,
   `cargo test -p peisear-core --lib` pass, real exit codes reported.
7. `cargo fmt --all -- --check` exit 0.

## Out of scope

Changing behaviour. If a proof fails, **report it — do not fix it here.** A
unit that both writes the proof and silently repairs its subject leaves no
record that the subject was ever wrong.
