# `REL-0.74.0` — release candidate

**Series**: [`072`](./README.md). **Governing RFC**:
[`027`](../../accepted/027-the-upgrade-an-operator-can-actually-follow.md),
accepted 2026-12-03 without amendment. **Row**: authorized 2026-12-03.
**Prepared**: 2026-12-03 by the architect.

**This document is the architect's recommendation at exit criterion 7. The cut
is the owner's and has not been approved.** Nothing here tags, publishes,
creates a release, or commits the working-tree changes `§7` lists.

---

## §1 — what this release is

`0.73.0` taught an instance to say which release it is. `upgrade-runbook.md`
then gives an operator two instructions, and **both failed**.

**The first** said to read the `version` field on the startup log line. The
field was written and could not be searched for: the subscriber coloured its
output whether or not anything was watching, so in a captured log the text
`version=0.73.0` was never contiguous. **The second** pointed at a
*Per-version notes* section that announced it was empty, held four entries,
and called `0.10.1` *"this release"* — **64** minor versions on, measured
at this cut rather than carried (`§8`).

Two units, one each, both accepted in one round:

| Unit | Commit | What it did |
|---|---|---|
| `LOG-001` | `3eb0b03` | `with_ansi(std::io::stdout().is_terminal())`. Colour for a person, plain text for a file, a pipe or a journal. **Case 6's ANSI-stripping `sed` deleted** — the guard that had to erase the product's output before reading it now reads it raw |
| `OPS-001` | `8b7a024` | The *Per-version notes* section retired in favour of the CHANGELOG, which `changelog_scan` rule 6 machine-enforces per release. Deleted, not reworded. 6 insertions, 35 deletions, one file |

## §2 — exit criteria

| # | Criterion | State |
|---|---|---|
| 1 | One commit per handoff | **Met** — `3eb0b03`, `8b7a024` |
| 2 | fmt, clippy, full suite, captured logs | **Met** — §3 |
| 3 | Amendments applied (`DEC-028`) | **Met** — §5, both specifications |
| 4 | CHANGELOG records the *why* | **Met** — §5 |
| 5 | Affected documentation updated in the same release | **Met**, and the sweep found a second page — §5 |
| 6 | Tarball built, extraction verified | **Met** — §4, and in **both** directions |
| 7 | Release recommendation, owner approves | **Recommendation: cut.** The approval is the owner's and is not given |
| 8 | *What ships next* reconciled | **In the release commit**, not before it |

## §3 — criterion 2, measured

The full `DEC-007` block plus the four gates, run on the final tree after the
last edit. **35 integration targets derived from `cargo metadata`**, not
copied from `.github/CONTRIBUTING.md`'s own loop and not from a prior round:

```
integration targets: 35
commands run:         46
exit lines:           46
non-zero exits:        0
result lines:         53
tests passed (sum):  717
tests failed (sum):    0
tests ignored (sum):   0
```

Counted from the log by field rather than by eye. **The block was run
twice**: once when the Rust changes were final
(`.git-exclude/tmp/crit2-rel074.log`) and **again, in full, after the last
documentation edit** (`.git-exclude/tmp/crit2-rel074-final.log`), because the
markdown edited in between is read by three of the tests in it and a gate run
before the last edit proves nothing. **Both runs give the figures above,
identically.**

**717 is identical to `0.73.0`'s baseline, and that is expected rather than
suspicious**: `LOG-001`'s guard is a CI job step, not a `cargo test` target —
`test-cli-flags` Case 6 — and `OPS-001` changes no Rust at all. **A release
whose test total does not move is worth one sentence of explanation, not
silence.**

**CI, read per job against the full SHA**: `3eb0b03` — the tree both units
land on — is run `46985401137`, **success, 51/51**, with all seven of
that job's cases green — including *"Case 6 — the startup log line names the
version, as its first field"*, in its new `sed`-free form. **The job is
`test-cli-flags` in `test.yml` and appears in the run under its display name,
`--version / --help / an unrecognised argument (VER-001)`** — both are given
because a reader searching the run's job list for the YAML key finds nothing.
`52ce40d`, the markdown-only review-acceptance commit, was still in progress
when this was written; its `mdbook build (with link check)` had already
succeeded. **Not claimed**: CI on the final tree. `§7`'s changes are
uncommitted and reach CI when the release commit does, which is the gate to
read before tagging.

## §4 — criterion 6, walked on the extracted archive

Packaged the way `release.yml` packages it — binary alone into a scratch
`dist/`, `tar czf … -C dist peisear`, extracted elsewhere — and walked on the
extracted member, not on `target/release`:

```
archive members:               peisear      (one, at the root -- NFR-REL-002)
./peisear --version            exit 0   peisear 0.74.0
./peisear --help               exit 0   four parts, configuration URL included
./peisear --vrsion             exit 1   refused by name
./peisear <non-UTF-8 byte>     exit 1   refused by name, no panic

REDIRECTED to a file:
  ESC-carrying lines           0
  stdout / stderr lines        6 / 0
  first log line               starting peisear version=0.74.0 database=... addr=...
  grep -F "version=0.74.0"     pass -- WITH NO FILTERING STEP
  POST /register               303 with a session cookie
  GET /projects with it        200
  GET /projects without it     303
  listeners left               none

ATTACHED TO A TERMINAL (pty, test -t 1 confirming the stream):
  ESC-carrying lines           5
  first log line               ESC[2m…ESC[0m … starting peisear ESC[3mversion…
  listeners left               none
```

**This walk covers both branches of the predicate, which neither the unit's
own evidence nor CI does.** Case 6 captures the log to a file, so everything
automated exercises the redirected half only; a hypothetical
`with_ansi(false)` would satisfy every check this project has. The pty half is
measured here, on the released artefact.

**Bound**: one platform, `x86_64-unknown-linux-gnu`, the only one this machine
builds natively; no PostgreSQL instance. The four other platform archives and
`NFR-REL-011`'s own jobs remain `release.yml`'s to produce and exercise.

## §5 — criteria 3, 4 and 5, and what the sweep found

**Criterion 4.** `CHANGELOG.md` gains `## [0.74.0] — 2026-12-03`: the lead
paragraph says what an operator tried and what happened, `### Fixed` and
`### Documentation` say what changed and why, and
`### What this release does not fix` names four things, the first being that
**nothing checks the log is still coloured for a person** — with the asymmetry
stated, because an unguarded direction that is recorded is different from one
nobody noticed. **The date is the tag day by policy**; if the cut lands later
the heading is re-dated.

**Criterion 3, `requirements.md`.** `NFR-REL-012`'s **acceptance** widens —
the version must be findable by the documented command, with no filtering
step — and **no new requirement number is spent and no `§10.x` entry opens**,
because the `MUST` already required it and what was missing was the
acceptance. The widening also records what no check covers. **Appendix A was
re-derived a third time and nothing moves**, which is stated explicitly so the
absence of movement is not read as a sweep that was skipped: an acceptance
field is not a status token, the Release row still reads
`12 / 10 / 1 / — / — / 1 undefined`, and the population is unchanged at **174**
entries, **102** functional and **72** non-functional. **The bound is written
into the document**: the twelve Release tokens were read individually, the
other eight categories were not re-read entry by entry, and `spec_scan`'s
assertion of the whole table against the real entries is a weaker check than
reading them — saying which one was used is the point.

**Criterion 3, `external-design.md`.** `Covers release` → `0.74.0`, with the
established *nothing is amended* parenthetical, and Appendix C gains the
`0.74.0` baseline row with `0.73.0` demoted. **This is the field the `0.73.0`
candidate claimed was owed nothing, on a truncated search, and the dev team
found it** — so it is updated here with nothing to report, which is what a
per-cut field is for. The neighbouring *Amended* field stays at 2026-11-28
(0.72.0) because nothing has been amended since, and that field going stale
through three cuts is `§10.36` instance 8.

**Criterion 5, and the second page.** `OPS-001` updated
`docs/operations/upgrade-runbook.md`, which is the unit. **The sweep then
found `docs/operations/observability.md` describing the rule this release
changes, and describing it wrongly in two ways at once**: it said the log
carries *"ANSI colour when stderr is a TTY"* — the **wrong stream**, since the
log is on stdout (measured, 6 lines to 0), and **a conditional that did not
exist** before this release, when colour was unconditional. Corrected to what
now ships, with one line recording that the page described the behaviour as
conditional before either half of that was true. **The adjacent claim was
checked rather than swept up**: `first-run.md`'s *"says so once, on `stderr`"*
is correct — `main.rs:216` is an `eprintln!` — and is left alone.

## §6 — what this release does not fix

Four things, all in the CHANGELOG in the reader's own words:

- **The colour-for-a-person branch is guarded by nothing.** Deliberate: a
  regression to colour-always fails Case 6, while plain-always costs a
  convenience no instruction depends on. On *Unscheduled work* with the
  asymmetry stated.
- **The version is still not visible in the interface.** `RFC 026` `§7` named
  it and `RFC 027` `§7` declines it again; it owes i18n work and a row in
  `external-design.md`.
- **The documentation site has not published since 2026-11-18** and is nine
  releases behind. Every route inside this repository was eliminated by
  measurement; what remains is the repository's Pages settings or GitHub
  itself, which is the owner's.
- **No SQLite-to-PostgreSQL converter**, unchanged and repeated because
  `0.73.0` is the release that told users the choice is one-way.

## §7 — what the release commit contains

**In the working tree now**, which is `git status --porcelain` as it stands
and not a list of intentions — **seven** modified files and this document,
untracked:

- `Cargo.toml` and `Cargo.lock` — `0.74.0` across **7** members, **0**
  occurrences of `0.73.0` left in the lock.
- `CHANGELOG.md` — the dated `[0.74.0]` section.
- `docs/specification/requirements.md` — the acceptance widening, the third
  re-derivation note, the Appendix C baseline row.
- `docs/specification/external-design.md` — `Covers release`, the Appendix C
  baseline row.
- `docs/operations/observability.md` — criterion 5's second page.
- `rfcs/accepted/027-the-upgrade-an-operator-can-actually-follow.md` — the
  dated correction of the `62 minor versions` figure (`§8` item 5). **An
  accepted RFC is amended here rather than left standing with a wrong
  number**, which is the same treatment `§1.4`'s `16 of 23` correction had.
- This document, untracked.

**Not in the tree, and added only if the cut is approved**: `ROADMAP.md`'s
criterion-8 reconciliation of the `0.74.0` row to a `—` cut row, written
**inside** the release commit as the previous two cuts did. *An earlier draft
of this section listed it among the uncommitted changes, which was a claim
about a file this candidate has not touched.*

## §8 — the honest part

**Every wrong figure in this round was the architect's. They are listed
below with who caught each, and deliberately not totalled** — two earlier
drafts of this very sentence carried a tally, and both got it wrong: the
first said *"three of them not by him"*, which inverts the truth, and the
second fixed the attribution while the list beneath it was still growing. **A
count of the round's wrong counts, written in the same pass that is still
finding them, is the same defect one level up.** So: who caught what, and
nothing summed.

1. **`16 of 23` migrations postdate `0.10.1`** — wrong, and it was published
   in three places before `OPS-001` could not reproduce it and said so.
   One commit adds five migrations across seven releases, so the method could
   not attribute them, and the retired section's own note places `0008` before
   the boundary. Withdrawn; **at least 11 and at most 15** is the bound. The
   decision never rested on the aggregate.
2. **`5 of 23`** — the figure that `16` replaced, wrong the same way, caught
   by the architect's own audit at authorization.
3. **`external-design.md` holds 0 occurrences of *stdout***, written in a
   sentence containing the word *stdout*; and the first repair of that
   sentence added more occurrences of *terminal* than the count it stated.
   The claim is now bounded to the **2,525**-line normative body, where the
   four counts are **0, 0, 0, 0**, and **no whole-file figure is given at
   all** — a count of a word that the sentence stating it keeps adding to is
   a number that changes as it is written.
4. **The criterion-6 walk failed on its first run** — `POST /register` → 415
   — and that was the walk script sending multipart where the endpoint takes
   urlencoded. **The product was never wrong; the instrument was.** Fixed and
   the whole walk re-run, so `§4` is one coherent run rather than a repaired
   transcript.
5. **`62 minor versions` since `0.10.1` was labelled *"this release"*** —
   **the figure is 64**, and this one was caught by the architect while
   checking this document's own arithmetic, with the cut not yet asked for.
   `62` was measured correctly against a workspace at `0.72.0` and **carried
   unchanged when the series' target became `0.74.0`** — not a method error
   like the first two, but **decay**, which is the failure this series'
   README warns against in its own words, *"re-derive anything this document
   numbers"*, three lines above a rule the architect then broke. Re-derived
   from the CHANGELOG and its archives: **67** recorded versions above
   `0.10.1`, minor numbers **11 through 74**, no gaps, **64** distinct minor
   versions. Corrected in `CHANGELOG.md`, in `requirements.md`'s baseline
   row and in `§1` above; **a dated correction is recorded in `RFC 027`**,
   which governs the series, rather than editing each of the four published
   places silently.
6. **`ROADMAP.md`'s `§7` entry in an earlier draft of this document** listed
   the file among the working tree's uncommitted changes when this candidate
   has never touched it. Corrected in `§7`, which now reproduces
   `git status` rather than a list of intentions.

**What the pattern says about this release.** `0.73.0`'s lesson was that the
product was right while its evidence was wrong three times. **This round's is
narrower and worse: the product and the units' evidence were right, and what
kept failing was the architect's own counting — about migrations, about
occurrences of a word, about elapsed versions, and about the errors
themselves.** Every one was a **decorative aggregate that no decision rested
on**, which is the only reason the round cost nothing: `§5.2`'s retirement
turns on two false self-descriptions and one omission, `§4.1`'s colour rule
turns on a redirected log carrying escapes, and neither moves if any of these
figures moves.

**The one thing worth generalising**, since it is now the round's recurring
shape: **a count stated in prose decays or self-references, and a count a
gate re-derives does not.** `spec_scan` has asserted the Appendix A
arithmetic on every run for forty-odd releases without drifting once. The
figures that failed here were all in sentences, re-measured only when someone
thought to. That is a case for the guard-rule round already recommended as
next, and it is an observation rather than a proposal — **`0.74.0` does not
fix it, and this candidate does not ask to.**

**What is genuinely verified**: 717 tests over 46 commands with 0 non-zero
exits; the release property walked on the extracted artefact in both
directions; `mdbook` clean; both specifications amended and the amendments
checked by their own gates; and the one measurement the retirement rests on —
`0018` named in `0.38.0`'s own 94-line section — confirmed independently by
the dev team and by the architect, matching to the line.

**Recommendation: cut `0.74.0`.** On approval: commit the release commit, push
it, confirm its CI green, then `DEC-056`'s four legs — signed tag, pushed tag,
`cargo publish --workspace`, `gh release create 0.74.0 --title 0.74.0
--notes-file <the section> --verify-tag` — and reconcile *What ships next* per
criterion 8. If the cut lands on a day other than 2026-12-03, the CHANGELOG
heading is re-dated first.
