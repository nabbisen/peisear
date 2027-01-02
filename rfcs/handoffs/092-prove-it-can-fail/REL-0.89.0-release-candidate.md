# `REL-0.89.0` — release candidate

**Series**: [`092`](./README.md), closed. **Governing RFCs**:
[`051`](../../accepted/051-measured-rather-than-inferred.md), accepted
2027-01-01, amended once before its acceptance took effect and carrying four
errata; and [`052`](../../accepted/052-the-ring-the-keyboard-reveals.md),
accepted 2027-01-01, which **supersedes `RFC 051`'s `D5`** and corrects its
`§2`. **Row**: authorized 2027-01-01 — *the row, not the cut*. **Prepared**:
2027-01-02 by the architect.

**Status, 2027-01-02: the owner approved criterion 7 and the architect is
HOLDING the cut.** Approving, he asked for the release to be verified against
his fundamental philosophy. **It did not pass** — see `§8`. Told *"Fix them
carefully"*, the architect reopened series `092` with
[`KEY-005`](./KEY-005-the-button-the-gate-cannot-reach.md) and
[`KEY-006`](./KEY-006-a-rule-for-a-population-of-zero.md), and **this release
does not cut until both land**. Nothing here has tagged, published, created a
release, or run any of `DEC-056`'s four legs.

---

## §1 — what this release is

**A `P0` that nobody had ever pressed Tab on.** `NFR-A11Y-001` has required
since `0.27.0` that every primary flow be completable with the keyboard
alone. Nothing had ever exercised one with a keyboard. This release measures
all three flows, finds a real defect, repairs it, and leaves behind a gate
that presses a real `Tab`.

**What a user gets is a button they can see when they reach it.** The filled
buttons drew their focus ring in their own fill colour, so the ring sat on the
button instead of standing out from it. On the one control that was measured
— the email opt-in *Yes* — that came to **1.81:1** against a **3:1** floor.
You could tab onto it and not be able to tell you had. It now rings at
**7.42:1**, in the full-strength colour every other focusable control in this
product already used. **Both figures are `btn-primary`'s, on its own
background**, and the release says so rather than attributing them to eight
variants.

**The reason it lasted 19 releases is the more useful half.** A rendered
contrast gate has existed since `0.70.0`. It measured focus rings by asking a
control to focus itself and reading four form-control selectors — and
**neither half can reach a button**: `el.focus()` does not set
`:focus-visible`, which is what a browser consults before painting a keyboard
ring at all, and a button was never in the selector list. Both ends were
measured: `:focus-visible` matched **82 of 82** controls under a real `Tab`
and **0 of 82** under the old method. The gap is demonstrated, not asserted.

**The ceiling is stated as plainly as the repair.** One rule over eight
filled variants, of which **only `btn-primary` was measured** — the other
seven share the cause by construction, and the stylesheet's own comment says
so in those words so that nobody later reads the repair as eight
measurements. No new colour, no new theme value, no new gate file, no screen,
route or copy change, and no screen-reader audit, which this requirement has
never covered and still does not.

---

## §2 — exit criteria

| # | Criterion | State |
|---|---|---|
| 1 | Every handoff reviewed and accepted, one commit per handoff in dependency order | **Met** — §3 |
| 2 | `fmt`, `clippy -D warnings`, full per-crate suite, captured logs | **Met** — §4 |
| 3 | Requirements amendments applied; nothing `Divergent` without a gap entry | **Met** — §5 |
| 4 | `CHANGELOG.md` records the *why* | **Met** — §5 |
| 5 | Affected documentation updated in the same release | **Met** — §5 |
| 6 | Tarball built and extraction verified | **Met** — §6 |
| 7 | Release recommendation issued; **owner approves** | **Approved 2027-01-02. Cut HELD by the architect** — §8 |
| 8 | *What ships next* reconciled | **Outstanding by design** — reconciled at the tag |

---

## §3 — criterion 1

Four units, three rounds, each accepted in its own commit, in dependency
order. `KEY-004` was taken before `KEY-003` because `main` was red and
`KEY-003` reads both measurements.

| Unit | Delivered | Accepted |
|---|---|---|
| `KEY-001` — the ring the keyboard reveals | `bbd4583` | `5ae5c74` |
| `KEY-002` — a count borrowed from the neighbour | `33ac54c` | `de697da` |
| `KEY-004` — one ring language | `8c9941c` | `f5a1b6b` |
| `KEY-003` — what the measurement earns | `33caa0c` | `541e9a5` |

**`KEY-003`'s criterion 3 was withdrawn as unsatisfiable, by the architect,
on the dev team's finding.** It asked for a *Covers release* of `0.89.0`;
`spec_scan` rule 4 requires that field to equal the workspace version
**exactly**, so satisfying it would have broken the same unit's criterion 5.
It belonged to this candidate commit, and it is satisfied here. **Three of
this series' four units had defective acceptance criteria, all the
architect's** — recorded in each unit and not smoothed over.

---

## §4 — criterion 2, measured on the candidate tree

Run against the candidate tree with `git status --porcelain` **empty** at the
start of the run, not inferred from CI.

- `cargo fmt --all -- --check` — real exit **0**.
- `cargo clippy --workspace --all-targets -- -D warnings` — real exit **0**.
  One warning line in the log, the unrelated `proc-macro-error2 v2.0.1`
  future-incompatibility notice, which is a dependency's code.
- **Full per-crate suite under `DEC-007`** — 7 library targets and 45
  integration targets, **52 commands**, one per crate per target, never
  `cargo test --workspace`. **0 non-zero exits. 918 passed, 0 failed, 0
  ignored, across 52 `test result:` lines** — one verdict line per command, so
  no command produced none. Logs captured per command.
- **`spec_scan` rule 5 was planted at this bump**, not trusted from its own
  unit tests: removing `requirements.md`'s `0.89.0` Appendix C row turned
  `rule_5_is_clean_on_the_real_tree` red with *"rule 5:
  docs/specification/requirements.md's Appendix C has no row for 0.89.0"*,
  and restoring the copy returned the file byte-identical (sha256
  `349e346955c6d54f…`). That is this series' own discipline applied to the
  candidate.
- **`mdbook build docs` — real exit 0 and, after the repair in §7 below,
  zero warnings book-wide.**

**One defect was found by running the docs gate and would have shipped
otherwise — see §7.**

**CI, read at job level** on `ef02484` — the commit this recommendation
stands on — and not from a run-level status or a watcher's exit code: run
`53282165689` **56 of 56 success**, 0 skipped, 0 cancelled, 0 non-success, 0
pending; Docs run `53282165687` **2 of 2 success**. The verdict was taken from
the watcher's own output line, `NO JOB FAILED`, after its tally; three
watchers earlier in this series were stopped without a completion record, and
in each case the runs were re-queried by job rather than assumed.

**The tag does not belong on `ef02484`.** When the owner approved criterion 7
he asked for the release to be verified against his fundamental philosophy,
and that check found the overclaim recorded in §8 below: this document and
`CHANGELOG.md` both attributed one control's measured ratios to eight
variants, and neither named the delete button the gate cannot reach. Both are
corrected, so **the tag goes on the commit carrying those corrections**, not
on the one the recommendation was first written against — the same shape
`0.88.0` used, where the candidate was `aa9ffbb` and the tag went on
`11e615d` after its own walk had repaired what it found.

---

## §5 — criteria 3, 4 and 5

**Criterion 3.** `NFR-A11Y-001` moves `Audited (QA-011, post-0.27.0)` →
**`Implemented`**, its prior status line marked superseded in place per
`§0.6`'s rule that the last `*Status*` line governs. Appendix A's
*Accessibility* row moves **9 → 10** implemented and **2 → 1** divergent, the
non-functional totals **69 → 70** and **4 → 3**, **re-summed from each entry's
own governing status line rather than incremented by the delta**, per
`DEC-028`. The population is unchanged at **184**, asserted by
`requirement_entries_is_184_on_the_real_tree`. The one remaining divergence
in the row, `NFR-A11Y-005`, keeps its gap entry. **`§10.69` is new** and
records the mechanism rather than only the outcome.

**A count borrowed from a neighbour is corrected.** The entry described
itself as covering *four flows*; that four is **`NFR-A11Y-006`'s**, a
different set overlapping this one in exactly one member, and it had sat here
since `QA-011`. The real number is **three**. The other **six** occurrences
across both specifications were triaged individually and are **correct as
written** — four name or quote `NFR-A11Y-006`, and two in `external-design.md`
are a different sense entirely, the four destructive flows that gained an
interstitial at `0.25.0`. They **must not** be changed to match.

**Criterion 4.** `CHANGELOG.md`'s `0.89.0` section leads with what a user can
see, then gives the mechanism, the 26-release duration and the measured
`82/82` versus `0/82`, and states the ceiling — including that only one of
eight variants was measured.

**Criterion 5.** Both specifications' *Covers release* fields move to
`0.89.0` with their **descriptions rewritten, not merely renumbered**;
`§10.36` instance 8(a) is the defect where the version moved and the body
describing it stood still, and rule 4 reads the field but not the prose beside
it. Both Appendix C rows land in this release.
**`external-design.md` says that nothing it describes changed**, which is the
honest form of `APX-001` rather than an exemption from it: how a control's
edge is painted is a stylesheet fact measured in pixels, and that document's
own `0.70.0` row already said so for `EDG-001`'s identical repair.

---

## §6 — criterion 6, walked on the extracted archive

Built from the candidate tree for `x86_64-unknown-linux-gnu`, packaged by the
same steps `release.yml` uses. **This is the host triple only; the release
workflow's other targets are not cross-built here**, which is the same bound
every prior candidate carried.

- Tarball **8,686,646 bytes**, **one member at the root**: `peisear`.
- Extracted sha256
  `9da282ca7eeac4063decd9107694a92a4d8dbedcf37b9e948042f1e39e59a8db`,
  **identical** to the built binary.
- `--version` → **`peisear 0.89.0`**, real exit **0**.
- `--help` → prints and exits, real exit **0**.
- `--not-a-real-flag` → refused **by name**, real exit **1**.
- **No listener on port 3000** afterwards; every probe ran under `timeout`.

---

## §7 — the defect this candidate found, and fixed

**`requirements.md` carried a broken link reference into the published book,
and only the renderer could see it.** `KEY-002` had written the requirement's
original wording as *"every primary flow — [the three] —"*. In markdown
`[the three]` is a link reference, so `mdbook` reported *Potential incomplete
link* and the published page would have rendered it as a dangling reference
rather than as the quoted words.

**`cargo test`, `fmt`, `clippy` and the render check all pass on it**, and
the Docs CI job exits 0 because this is a warning and not an error — so
nothing in the pipeline would have stopped it. It was found by running
`mdbook build docs` locally for criterion 2, which is the only instrument
that reads this file the way a reader does.

Repaired by escaping the brackets, so the quoted text renders exactly as
written. **Bounded**: this was the **only** warning in the entire book, and
after the repair the book builds with **zero**.

---

## §8 — what this release does not fix

- **`RFC 047` — "an accepted RFC takes errata, never scope" — is still
  `proposed/`** while being cited as the rule, including by this series. It
  governed the withdrawal of `RFC 051`'s `E3` and has no standing of its own.
- **`RFC 034 §2.4` contradicts itself in one sentence** and is unchanged.
- **The delete confirmation button was repaired without being measured, and
  the new check does not reach it.** This product renders exactly **two** of
  the eight filled styles: `btn-primary`, in **44** places, and the **solid
  `btn-error`** on the *Delete* button at `components/confirmation.rs:84` —
  the interstitial the four destructive flows gained at `0.25.0`. `KEY-001`'s
  three flows are list→detail→back, edit-and-cancel and mark-notification-read;
  **none is destructive**, so the gate never visits that button, and `KEY-004`
  repaired its ring on the strength of the mechanism alone. The reasoning is
  sound — after the repair a ring's colour no longer depends on the fill, and
  `EDG-001` measured that colour at **17.21:1** and **14.05:1** against this
  product's two page backgrounds — but **that is an argument, not this
  button's measurement**, and the six variants the product never renders are
  repaired for a population of zero. **This is the same shape as the defect
  this series exists to fix**: a gate green over everything it walks, blind to
  the control that matters most. **Measuring it is
  [`KEY-005`](./KEY-005-the-button-the-gate-cannot-reach.md) and the six dead
  selectors are
  [`KEY-006`](./KEY-006-a-rule-for-a-population-of-zero.md) — the cut is held
  until both land.** The owner's answer to this finding was *"Fix them
  carefully"*, not *schedule them*. **Neither needs a new RFC**: `RFC 052 S4`
  fixes the *requirement's* flow population and `§4` adds no product
  obligation, so neither governs which pages a gate may visit to measure a
  ring; `S1` (no new gate file) and `S2` (a real key event) already govern it.
- **`drag-outcome-gate.mjs` has no `import.meta.url` guard**, so `main()` runs
  on import and `realTabPress` had to be duplicated rather than shared.
  Recorded in `KEY-004 §5`, deliberately unassigned, and the architect's to
  schedule.
- **`§10`'s index table is stale** — 28 rows for 68 entries, headed *"State at
  0.37.0"*.
- **Six quoted dead `rfcs/` links** remain, authorized as one errata commit
  and still deferred.
- **Nothing checks cross-document status agreement**, which is how the
  borrowed count in §5 survived since `QA-011`, and nothing checks that a
  label quoted in a diagram is the label the product ships. Both are
  scheduled and neither is done.

---

## §9 — the honest part

**The gate this release leaves behind caught the architect's own published
claim on its first real run.** `RFC 051` stated that the painted ring came
from the user agent and existed nowhere in the cascade. It comes from the
vendored stylesheet, where the base `.btn` rings in the very value the repair
uses and each filled variant overrides it with its own hue. The error came
from a grep that matched only blocks containing `:focus-visible`. It is
corrected in `RFC 051 §9 E4`, `RFC 052 §6 E1`, both index rows and
`KEY-001 §1` — and it was **`EDG-001`'s comment, wrong since series `066`,
that seeded it**, which is why that comment is corrected in place rather than
left to mislead the next reader.

**Three of four units in this series had acceptance criteria that were
defective, all written by the architect.** One assumed a fixture path that
does not exist, one rested on line numbers the unit was told to distrust, and
one demanded a field move a machine rule forbids until the version bumps. The
dev team filed each rather than guessing, and each is recorded in the unit it
broke.

**What this release is really buying is not one button.** It is that the
keyboard path of a `P0` is now measured by something that presses a real
`Tab`, on a product whose contrast gate had been green for nineteen releases
while never once reaching a button.
