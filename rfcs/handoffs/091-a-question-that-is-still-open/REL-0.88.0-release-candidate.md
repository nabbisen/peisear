# `REL-0.88.0` — release candidate

**Series**: [`091`](./README.md), closed. **Governing RFC**:
[`050`](../../accepted/050-a-question-that-is-still-open.md), accepted
2026-12-30 by the owner, proposed the same day and **unamended**. **Row**:
authorized 2026-12-30 — *the row, not the cut*. **Prepared**: 2026-12-31 by
the architect.

**This document is the architect's recommendation at exit criterion 7. The
cut is the owner's and has not been approved.** Nothing here tags, publishes,
creates a release, or runs any of `DEC-056`'s four legs.

---

## §1 — what this release is

**The first release in five with something a user can see.** A comment on an
issue may now be asked as a question, and a question closes — *answered* or
*withdrawn* — by someone acting, never as a side effect of anything else.

Three properties carry the design, and each is a refusal as much as an
addition. **Closing is an action**: `updated_at` is held byte for byte when a
question closes, so closing a question is not editing a comment. **The state
is independent of the issue**: a question may be answered on an open issue
and asked on a closed one, because a question is one sentence inside the
discussion and not the container. **No indicator reads it**, because
`RFC 034 §2.1` refuses conversation as an indicator input, which pillar 3
(*Non-evaluative*) and `§1.5`'s exclusion of appraisal features make
normative rather than preferential.

**The ceiling is the point.** No second kind and **no `kind` column**; no
mentions, no threading, no digests, no per-comment notification, no editing,
no search over question state. `RFC 050 §6` fixes that ceiling and the units
were held to it.

One nullable column, migration `0027`, **byte-identical across all three
backend directories** — `migrations/`, `migrations-mariadb/` and
`migrations-postgres/` all carry sha256 `f3449edf98594267…`, one distinct
hash across the three.

---

## §2 — exit criteria

| # | Criterion | State |
|---|---|---|
| 1 | Every handoff reviewed and accepted, one commit per handoff in dependency order | **Met** on the criterion's own rationale; one deviation disclosed in §3 |
| 2 | `fmt`, `clippy -D warnings`, full per-crate suite, captured logs | **Met** — §4 |
| 3 | Requirements amendments applied; nothing `Divergent` without a gap entry | **Met** — §5 |
| 4 | `CHANGELOG.md` records the *why* | **Met** — §5 |
| 5 | Affected documentation updated in the same release | **Met**, bounded — §5 |
| 6 | Tarball built and extraction verified | **Met** — §6 |
| 7 | Release recommendation issued; **owner approves** | **This document. Not approved.** |
| 8 | *What ships next* reconciled | **Outstanding by design** — reconciled at the tag, not before the cut |

---

## §3 — criterion 1, and the deviation

The criterion's rationale is its test: *"Splitting review units without
splitting commits leaves the split notional — the reviewer cannot tell one
unit's work from another's."* So it governs the delivery commits, and each of
the seven units has its own, in dependency order:

`7858db1` `QST-001` · `9281566` `APX-001` · `9d43635` `QST-001` follow-up ·
`e2e7138` `QST-002` · `00eac43` `QST-003` · `387b290` and `70cd967`
`QST-006` · `deb8c0d` `QST-004` · `fbcb437` `QST-005`.

**No commit mixes two units' work**, so the split is not notional and the
criterion's stated property holds.

**The deviation, disclosed rather than resolved**: four of the seven
*acceptances* were recorded in one commit, `8f94525`, not four — `QST-001`,
`APX-001`, `QST-002` and `QST-003` together. `QST-006`'s is `db8b9c9`,
`QST-004`'s `92dbd53`, `QST-005`'s `1195a88`. If the criterion is read as
governing acceptance commits rather than delivery commits, that is a miss.
`8f94525`'s diff is `ROADMAP.md`, the new `QST-006` handoff and the series
README — no unit's work is inside it — so nothing is hidden by the bundling,
but the architect is not the one to decide which reading applies.

---

## §4 — criterion 2, measured on `11e615d` itself

Run against the candidate tree, not inferred from CI, with the working tree
clean (`git status --porcelain` empty at the start of the run).

- `cargo fmt --all -- --check` — real exit **0**.
- `cargo clippy --workspace --all-targets -- -D warnings` — real exit **0**.
  One warning line in the log, the unrelated `proc-macro-error2 v2.0.1`
  future-incompatibility notice, which is a dependency's code.
- **Full per-crate suite under `DEC-007`** — seven library targets and 45
  integration targets, **52 commands**, one per crate per target, never
  `cargo test --workspace`. **0 non-zero exits. 918 passed, 0 failed, 0
  ignored, across 52 `test result:` lines** — one verdict line per command, so
  no command produced none. Logs captured per command.

**CI, read at job level** and not from a run-level status or a watcher's exit
code: run `52955962554` **56 of 56 success**, 0 skipped, 0 non-success, 0
pending; Docs run `52955962470` **2 of 2 success**.

**Two instrument failures during this round, both the architect's**, recorded
because the criterion rests on instruments. A watcher **exited 0 on a run
containing a failure** — its loop ended on `pending==0`, and concluded is not
green; the Docs run reported `notsuccess=1` and the script still returned 0.
And the commit it was watching, `363f151`, **broke the Docs gate**: a
`[history](./history/)` link failed `mdbook-linkcheck2`, because that checker
resolves links against files in the book and a directory is not one. `fmt`,
the library suite and the render check had all been run before that push;
`mdbook build docs` had not, in a commit whose only subject was documentation
and which added a link. Fixed at `11e615d`, with `mdbook build docs` run
locally to real exit **0**.

---

## §5 — criteria 3, 4 and 5

**Criterion 3.** Appendix A's `Divergent` column reads **0** functional and
**4** non-functional. The non-functional total line is byte-unchanged from the
`0.87.0` tag, so this release records no new divergence and the four carried
entries' compliance-gap records predate it. Functional totals were
**re-derived from each entry's own governing `*Status*` line** rather than
incremented — `106 | 103 | 1 | 1 | 1 | 0`, re-summed independently and matched
cell for cell.

**Criterion 4.** `CHANGELOG.md`'s `0.88.0` section gives the reasoning for
each decision, not the diff: why the checkbox is the only input, why closing
is an action and `updated_at` is held, why the badge never says *closed*, why
no indicator reads the state, and what the ceiling excludes. It also records
the three documentation corrections this release makes and why each was wrong.

**Criterion 5, and it is bounded.** Of seven mentions of *comment* or
*conversation* under `docs/` outside the two specifications, six are about
code comments. The one substantive page is
`getting-started/first-run.md:96–101`, whose prose and screenshot alt text
both remain accurate and make no claim about questions. **Its screenshot
predates the checkbox**, so it is incomplete rather than wrong; nothing checks
screenshot currency, and it was neither regenerated nor counted as a blocker.
Both specifications are amended in this release — `external-design.md` `§4.2`
and `SCR-11`, `requirements.md` `§4.17`, `§11`, Appendix A and `§0.3` — and
**both Appendix C rows land in the same commit as the version bump**, which is
what `APX-001` and `RFC 029 §7`'s rule 5 exist to require.

**Three documentation defects were found and fixed during the candidate
walk**, none of them in the units. `external-design.md`'s `SCR-05` said three
**shipped** controls were *Planned (RFC 003)*, where `REQ-001` had corrected
the identical claim in `requirements.md` at `0.40.0` and left this one
standing for 48 releases. `SCR-04`'s layout box was **torn** — three lines one
column wide of the other twenty. And `§0.3` now records what cannot be
checked: the `0.19.1` documents under `history/` are the *consolidation* of
the unopenable sources, so comparing today's register against them measures
drift since consolidation and never the faithfulness of the consolidation
itself.

---

## §6 — criterion 6, walked on the extracted archive

Built from the candidate tree; only three markdown files differ between the
build and `11e615d`, so the binary is the release binary.

- Tarball **8,684,264 bytes**, **one member at the root**: `peisear`.
- Extracted sha256
  `644e9ae80ba8cfb0d44467e70eff3990cad55f87d3c7738d894537b66d8d7d18`,
  **identical** to the built binary.
- `--version` → **`peisear 0.88.0`**, real exit **0**.
- `--help` → prints and exits, real exit **0**.
- `--not-a-real-flag` → refused **by name**, real exit **1**.
- **No listener on port 3000** afterwards; every probe ran under `timeout`.

---

## §7 — what this release does not fix

**`RFC 034 §2.4` contradicts itself in one sentence** and is **unchanged**:
*"So the first increment ships one plain kind — and ships it behind a `kind`
column the application owns, following `0010`'s decision and not `0006`'s
**and it ships no column to record one.**"* The closing clause was appended at
`47711ac` and the clause it contradicts was left standing. Bounded: the
document's six other mentions all name the column as withdrawn, `§11` cites
`§2.4` only for its test, which is in the undamaged block quote, and the
decision is stated correctly at `:118-124`, `:623` and `:1024`.

**It is not fixed here on purpose.** The owner authorized a correction and
then asked for it to be checked against his philosophy; that check found
three faults in the architect's own remedy — it proposed editing an
**accepted** RFC in place, three days after the opposite precedent was set in
`RFC 029 §7` (`+90 −0`, pure addition, with a false `§3.2` sentence left
standing); it overstated the urgency; and it was justified by *"one short
edit"*, an initial-cost argument aimed at the one section written to refuse
them. The question went back to the owner and **is unanswered**. `0.88.0` is
`RFC 050`'s release with its series closed, and `RFC 034` governs `0.79.0`.

**Two checks are scheduled and not written**, both for a unit in the next
series, because implementation is the dev team's. **Cross-document status
agreement** — no `external-design.md` row citing an `FR-`/`NFR-` id may carry
a status word contradicting that entry's governing status; verified ready
against 33 live rows, no exception list, reusing the tested
`governing_status_token`, and it fires today on the three `SCR-05` rows rather
than guarding a hypothetical. **Label agreement** — every `[ X ]` token in a
screen diagram resolving to a shipped string; measured at 14 distinct tokens
with 11 resolving, and **not ready**, because two placeholders would need
excluding and whether these diagrams quote or sketch is a convention question
to settle first.

**Not proposed: a box-geometry rule.** Two torn boxes in one day is a real
rate, but the measurement judges only single rectangles and would need the
multi-box architecture and flow diagrams excluded by hand. What the instances
argue for is re-measuring a box's columns when you edit it.

---

## §8 — the honest part

**`SCR-11` and `§4.2` were amended in this release for a surface that shipped
in it** — the routes and the whole question surface were accepted before
`external-design.md` was touched for them, and the gap was found by the
series' last unit while writing its Appendix C row, because that row could not
honestly say nothing changed.

**Four of the architect's corrections went into `QST-005`'s work**, all found
by measurement rather than reading: a torn `SCR-11` box, a misquoted checkbox
label, a `[ Delete ]` annotation that had acquired *while asked* (false for a
control gated on authorship), and a `§10.1` note pointing *"three lines up"*
at the wrong paragraph. The first two repairs of that box were each **off by
one**, caught by assertion before writing.

**And three extractors of the architect's own were wrong before the fourth was
right**, when measuring `SCR-05` — a false positive, a false negative and a
silent drop, all from `*Status*` lines that quote their own superseded values.
That is the problem `spec_scan`'s `governing_status_token` already solves and
is tested for, and it is the argument for the rule living there rather than in
a script.

**Recommendation: cut `0.88.0`.** Criteria 1–6 are met and evidenced above,
with criterion 1's acceptance-commit bundling disclosed in §3 for the owner's
reading; 7 is the owner's; 8 follows the tag.

**If approval slips past 2026-12-31**, the `CHANGELOG.md` heading must be
re-dated to the day of the tag before tagging.
