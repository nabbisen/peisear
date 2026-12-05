# RFC 029: Only a check keeps a document honest

**Status**: **accepted 2026-12-05** by the owner, without amendment — proposed
the same day. **The acceptance confirms `§3.2`**: the owner was asked in `§6.2`
to say so if the Appendix C row check was wanted anyway, and did not, so
accepting this RFC as written adopts its own recommendation — **that check is
NOT adopted**, on the measurement that it would have caught nothing in 69
releases. This reading is recorded because a bare *"Accepted."* answers the
document as written, and this document declines something.
**Author**: the architect.
**Origin**: not an owner's direction. This comes from the `0.75.0` cut's own
findings and from the `ROADMAP.md` row the owner authorized on 2026-12-05.
**That row is authorized and this RFC is now accepted. Those were two
decisions; the third — approving the cut — is taken at exit criterion 7 and is
not implied by either.**

---

## Summary

`0.75.0` found four documents asserting something false about themselves. Each
had survived every earlier cut. The common property is not carelessness: **in
every case no check read the document**, so its only reader was a person
sweeping by hand at a cut, and a person sweeping by hand is the mechanism that
failed four times.

This RFC proposes **three units** and deliberately not more: give
`external-design.md` a reader; correct a check that reads the wrong thing
(`ISSUE-007`); and write the three checks the owner settled on 2026-11-26 and
nobody has written.

**Each proposed check is reported with what it would actually have caught on
real history. One of them would have caught nothing, and that is stated in
`§3.2` rather than bundled with the others.**

## §1 — the measurements this comes from

### §1.1 One of the two specifications is read by nothing

Measured 2026-12-05, on `crates/` with `--include='*.rs'`:

| Document | References in Rust source |
|---|---|
| `docs/specification/requirements.md` | **79** |
| `CHANGELOG` | **37** |
| `ROADMAP` | **7** |
| `docs/specification/external-design.md` | **0** |

`spec_scan` holds `requirements.md` to Appendix A's own arithmetic and to its
agreement with every register entry. **Nothing reads `external-design.md` at
all** — not its `Covers release` field, not its `Amended` field, not its
per-release Appendix C row, not its `§9` or `§5.3` tables.

**Three defects have come from that absence.** `§10.36` instance 8: the
`Amended` field read `2026-11-01 (0.60.0)` through three cuts. The `0.73.0`
candidate claimed the document owed nothing, in three places, wrongly. And
`0.75.0` came within one manual sweep of a third: `§1.1` asserted that no
screen, route, status code or copy string differs *"between the two
backends"* while this project was adding a third, and the `Covers release`
field still read `0.74.0`.

### §1.2 The same release proved the pattern three more times

- **`requirements.md`'s own `Covers release` had stopped at `0.72.0`**, while
  `0.73.0` and `0.74.0` each amended that document in their own release commit
  — **122** and **44** insertions, from `git show --stat`. Unlike the same
  field in `external-design.md`, it carried no statement of its own
  discipline, and no check reads either.
- **`NFR-CMP-004`'s migration range and `§6.5`'s directory counts were wrong
  from `0.71.0`** — four releases, four cuts — because no check reads a
  migration count. The entry's own note records being corrected once before,
  at `0.59.0`, *"measured rather than carried forward"*. It then drifted again
  by the same mechanism.
- **`spec_scan.rs` carried `168` entries and `eleven` `NFR-A11Y-*` entries in
  its own doc comment** where the register holds **174** and **12**
  (`DOC-009`). The module whose entire job is catching stale numbers in the
  specification had stale numbers, because nothing checks a doc comment.

### §1.3 A check that reads the wrong thing

`changelog_scan` rule 7 requires every tag to have a changelog section. It
enumerates tags with `git tag --list` and **no filter on the commit under
test**, so on 2026-12-05 a queued CI run that began executing ~46 minutes
after it was created checked the newly pushed `0.75.0` tag against `7f3b29a`,
an earlier commit that was never meant to carry that section, and failed. The
dev team found and reported this as an issue, including the confirmation —
from the tag object itself — that the tag had **not** been force-moved, which
is the alarming explanation a reader would reach for first.

### §1.4 Three settled rules with no code

The owner settled three things on 2026-11-26 and the checks were never
written. Re-confirmed 2026-12-05: **`grep -rni 'entry criterion' crates/
--include='*.rs'` returns 0**, and all **6** occurrences of `rfcs/accepted`
in Rust source are scope lists and doc comments, not a check. The three are
(a) entry criterion 1 — a series `README.md` must name an existing path under
`rfcs/accepted/`, floored at series `069`; (b) `changelog_scan` rule 4 widened
to archives; (c) `changelog_scan` rule 6 widened by one clause.

## §2 — what this is not

**Not a proposal that documents stop being written by hand.** Every amendment
in `0.75.0` was a judgement a check cannot make: whether *"numbered
sequentially"* permits a gap, whether a third backend has earned a register
entry. The claim is narrower: **a document's own mechanical self-assertions —
which release it covers, whether it has a row for that release — are not
judgements, and a person is the wrong reader for them.**

**Not a proposal to check everything.** `§3.2` declines one of the three
checks that were obvious candidates, on the evidence.

## §3 — the decision: three units

### §3.1 Unit A — something reads `external-design.md`

**The check that earns its place**: both specifications' `Covers release`
field must equal the workspace version in `Cargo.toml`.

Tested against real history, which is the whole argument for it:

| Tag | workspace | `requirements.md` | `external-design.md` |
|---|---|---|---|
| `0.72.0` | `0.72.0` | `0.72.0` — pass | `0.72.0` — pass |
| `0.73.0` | `0.73.0` | **`0.72.0` — FAIL** | `0.73.0` — pass |
| `0.74.0` | `0.74.0` | **`0.72.0` — FAIL** | `0.74.0` — pass |
| `0.75.0` (tip) | `0.75.0` | `0.75.0` — pass | `0.75.0` — pass |

**Two real catches, zero false alarms, over four releases.** It would have
found `requirements.md`'s drift at the first cut that caused it rather than
at the third. Note which document passes throughout: `external-design.md`,
whose field carries a written discipline — which is evidence that the
statement helps and the check is what makes it binding.

### §3.2 What is deliberately NOT proposed, on the measurement

*"Appendix C must hold a row for the workspace version"* was the other obvious
candidate. Measured across `0.71.0`–`0.75.0`, **both documents have that row
at every single tag** — the check would have caught **nothing**, ever. It
guards a real property, and the harm it prevents has not once occurred in 69
releases. **It is not proposed.** A check with no demonstrated catch is cost
with a story attached, and this project has a standing ruling against those.

### §3.3 Unit B — `ISSUE-007`: rule 7 skips only future tags

Rule 7 should skip a tag **only when that tag's commit is a strict descendant
of the tree under test**. Measured over all **69** tags:

| Formulation | Changed on `main`'s tip | Skipped on `7f3b29a` |
|---|---|---|
| current — no filter | 0 | 0, hence the false failure |
| ancestry filter | **1** | 2 |
| **strict descendant only** | **0** | **1**, exactly the future tag |

**The ancestry filter is refused and the measurement says why**: it would stop
checking `0.2.0`, commit `215f5f8`, on early history unreachable from `main`,
whose notes exist **only** in `changelog/0.1-0.9.md`. Rule 7 is today the one
thing standing between that archive section and silent deletion; trading it
away to fix a race is the wrong direction. **The report's own alternative** —
compare each tag against `git show <tag>:CHANGELOG.md` — fails from the other
side: it verifies that notes existed when the tag was cut, which is history,
not the property the rule is for.

**Process is not the fix.** Pushing the tag only after the release commit's
CI is green is a good habit and the architect will keep it. But exit criterion
9 was drafted and **withdrawn before first use** on the owner's own reading,
because *a guarantee belongs in a job that runs itself*, and `DEC-056` orders
the release legs without mentioning the previous commit's CI — so the window
is in the documented procedure, not in anyone's carelessness.

### §3.4 Unit C — the three settled rules get their code

(a), (b) and (c) from `§1.4`. **The decisions are already made**; what is
missing is the code and its tests. This unit writes no new policy.

*Amended 2026-12-05, when series `074` was opened: **this became two units, so
the series has four and not three.** Grouping (a), (b) and (c) as one unit
groups them by **when they were decided**, and `ROADMAP.md` already records the
better split, reached when the first guard scoping was reviewed and reversed —
these are "three small rounds … **split by what they actually are rather than
by when they were decided**": `changelog_scan` and `DEC-055` finished, entry
criterion 1's own scan, and the flash-role check. So (b) and (c) are `DOCS-010`
and (a) is `DOCS-011`, while the flash-role check stays outside this series by
that same ruling. **The scope of this RFC is unchanged**; unit granularity is
the architect's. Recorded here rather than left standing, because an accepted
RFC that miscounts its own units is the defect this RFC exists to prevent.*

## §4 — alternatives considered and refused

1. **Leave `external-design.md` unread and sweep harder at each cut.** This is
   the status quo and it has failed three times, the most recent of which was
   caught only because `0.75.0` happened to change the sentence's subject.
2. **Have `spec_scan` treat both specifications identically.** Rejected as
   scope: `requirements.md`'s rules are about a register of numbered entries,
   which `external-design.md` does not have. The shared property is the header
   field, and that is what `§3.1` takes.
3. **Check the `Amended` field too.** Not proposed in this RFC. *Amended* moves
   only when something is amended, so the check needs a notion of "was this
   document amended in this release", which means reading git history for a
   property a person currently decides. Left out rather than guessed at; it can
   be revisited once `§3.1` is in place.

## §5 — what this RFC does not claim

- **Not that these four defects were harmless.** Three were, in the sense that
  no shipped artefact was ever wrong. The fourth, `ISSUE-007`, produced a red
  CI run on `main` and cost two investigations.
- **No claim about how often a CI queue delays a run past a tag push.** One
  instance is measured. One instance is not a rate.
- **No claim that the register's `*Acceptance*` identifier citations are
  sound.** That candidate's figures were measured 2026-12-03, have not been
  re-taken, and are deliberately excluded from this RFC's scope.
- **No claim that `§3.1`'s check is sufficient** for `external-design.md`. It
  is the one assertion in that document which is mechanical, has a measured
  catch record, and needs no judgement. Everything else in it still has a
  person as its only reader, and this RFC does not pretend otherwise.

## §6 — the decision asked for

**Accept, amend or decline this RFC.** Specifically:

1. **`§3.1`** — both specifications' `Covers release` must equal the workspace
   version. Two measured catches.
2. **`§3.2`** — the Appendix C row check is *not* adopted, on zero catches in
   69 releases. **If you want it anyway, say so**; the argument against it is
   evidence, not principle.
3. **`§3.3`** — rule 7 skips strict descendants only.
4. **`§3.4`** — the three settled rules get their code, with no new policy.

Accepting this RFC does not approve a cut, and does not fix which release the
units land in beyond the authorized `0.76.0` row.
