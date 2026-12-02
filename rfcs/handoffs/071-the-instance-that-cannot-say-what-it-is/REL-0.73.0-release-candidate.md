# `REL-0.73.0` — release candidate

**Series**: `071` — [the instance that cannot say what it is](./README.md).
**Governing RFC**: [`RFC 026`](../../accepted/026-the-instance-that-cannot-say-what-it-is.md),
accepted by the owner 2026-12-01, without amendment.
**Units**: [`VER-001`](./VER-001-the-version-it-is-running.md) and
[`DOC-001`](./DOC-001-the-first-ten-minutes.md), independent, both accepted
2026-12-02 after one review round each.
**Row**: authorized 2026-11-30, re-scoped the same day, re-authorized on the
re-scoped text.
**Cut**: **not approved.** This document is the recommendation exit criterion 7
asks for; the decision is the owner's.

---

## 1. What this release is

An installed peisear could not tell anyone which release it was — while this
project's own `docs/operations/upgrade-runbook.md` instructs the operator that
*"CHANGELOG entries for each version you skip should be read"*, against
forward-only migrations and a rollback that loses writes.

**Measured on a real binary 2026-11-30**: `--version`, `--help`, `-V` and `-h`
each **bound a port and served** — exit 124 under a 6-second timeout in all
four cases, still serving — printing nothing, erroring nothing, and never
warning that the argument was ignored. **0** argument-parsing sites and **0**
uses of `CARGO_PKG_VERSION` across the workspace. The version survived only in
the archive filename, discarded at `tar xzf`.

`RFC 026` ordered the remedy **on the harm rather than on convention**: the
startup log line first, because the runbook needs the version of the instance
that is *running* and a flag reports one somebody still has and remembered to
ask; the two flags second; and an unrecognised leading-`-` argument **refused
by name**, because the defect was never only that `--version` printed nothing —
it was that a mistyped argument **looked like success**.

The second unit is the rest of the owner's question, *are the guides for new
users and installation kind and easy enough?* **They mostly are**, and
`RFC 026` `§2` records what is good so the release is not read as a verdict on
them.

## 2. Exit criteria

| # | Criterion | State |
|---|---|---|
| 1 | Every handoff reviewed and accepted, one commit per handoff | **Met in substance** — `VER-001` at `59769a1` with review fixups at `c81abad`; `DOC-001` at `57f5db0` with fixups at `35f60a4`. Two commits per unit because the review earned a second round; the criterion's own stated purpose is that a reviewer can tell one unit's work from another's, which holds. Dependency order is vacuous — the units share no file. Reviews private under `.git-exclude/reviewed/` |
| 2 | `fmt`, `clippy -D warnings`, full per-crate suite, captured logs | **Met** — §3 |
| 3 | Requirements amendments applied, nothing left `Divergent` without a gap entry | **Met** — §5 |
| 4 | `CHANGELOG.md` records the *why* | **Met**, with one caveat the policy itself names — see §5's last paragraph on the date |
| 5 | Affected documentation updated in the same release | **Met**, after a correction — this document first claimed *nothing owed* on `external-design.md` and was wrong; its `Covers release` field and Appendix C row are updated at every cut, amendment or not. See §5 |
| 6 | Tarball built and extraction verified | **Met** — §4 |
| 7 | Release recommendation issued; **owner approves** | **This document. Not approved.** |
| 8 | *What ships next* reconciled | **Not yet** — done in the release commit, per §7 |

## 3. Criterion 2, measured at this tree

Re-run **after the last edit**, on the tree this candidate proposes, rather
than carried from the units' own rounds.

| What | Result |
|---|---|
| `DEC-007`'s block | **46** commands — 42 test commands plus the four gates |
| non-zero exits | **0** |
| result lines | **53** |
| tests | **717 passed, 0 failed, 0 ignored** |
| integration targets | **35**, derived from `cargo metadata`, not from a hard-coded list |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| the same with `--no-default-features --features postgres` | exit 0 |
| `cargo build --release -p peisear` | exit 0 |
| `mdbook build docs` | exit 0, **0** warnings |

**`DEC-007`: 709 → 717** across the series — 709 at `0.72.0`, **715** after the
two units, **717** after the fixup round's two `cli_action` cases. Counted with
the runner, never by arithmetic on a diff.

**The link checker was confirmed to have run, not inferred from an exit code.**
`mdbook-linkcheck2` is on the path and `target/book/linkcheck` was produced —
the check this project learned to make after a missing checker hid behind a
passing gate for days.

**And the renderer was asked, not only the source.** In the built
`requirements.html`: **0** occurrences of `<td><p>`, Appendix A's Release row
renders as seven cells, and Appendix C's new baseline row as two. `ROADMAP.md`
is not part of the book, so its two new rows were checked by cell count at
source; the distribution is unchanged except for the rows this cut adds.

**Not claimed**: `CI` on the final tree. Nothing here is pushed — the gate edit
`3305bd4` is, and its run is reported separately; the amendments, the
CHANGELOG and the bump are in the working tree and reach CI with the release
commit.

## 4. Criterion 6 — the archive, extracted, and the property walked

Packaged the way `release.yml` packages it — the binary copied alone into a
scratch `dist/`, then `tar czf … -C dist peisear` — extracted elsewhere, and
walked on the **extracted** artefact rather than on `target/release`.

```
archive members:                     peisear          (one, at the root -- NFR-REL-002)
./peisear --version                  exit 0   peisear 0.73.0
./peisear --help                     exit 0   the four parts, configuration URL included
./peisear --vrsion                   exit 1   Error: unrecognised argument "--vrsion" -- ...
./peisear <a non-UTF-8 byte>         exit 1   refused by name, no panic
startup log, first line:             starting peisear version=0.73.0 database=... addr=...
POST /register                       303 with a session cookie
GET  /projects with that cookie      200
GET  /projects without it            303
listeners on the walk port after     none
```

**This is the release's own property on the artefact the release delivers**:
the extracted binary says which release it is without being started as a
server, says it again on every start, refuses a mistyped argument by name, and
still reaches an authenticated session. The version in the log line was matched
against `Cargo.toml`'s own value, not a literal.

**Bound of the walk, stated.** One platform — `x86_64-unknown-linux-gnu`, the
only one this machine builds natively. The other four archives are
`release.yml`'s to produce, and `NFR-REL-011`'s jobs are what exercise the
documented paths; this walk is criterion 6's extraction check, not a
substitute for either.

## 5. Criteria 3, 4, 5 and the `DEC-028` sweep

**`NFR-REL-012` is `Implemented`**, with an acceptance citation naming checks
that exist and bear the claim — which the first round's would not have. The
entry now records what each half of its evidence can and cannot show: the
eight `cli_action` unit tests establish the decision and can say nothing about
whether `main` performs it, and only the job can establish *without binding a
port*.

**`§10.67` is closed**, by `VER-001`, in the order the harm asked for. Its
closure records two things about its own evidence, because they outlast the
entry: the first guard for the port clause **could not fail**, and the log-line
clause — the requirement's *first* — was asserted **nowhere** until this sweep
asked what guarded each clause.

**Appendix A's Release row and the non-functional total are re-derived**, per
`DEC-028`, not decremented: the twelve `NFR-REL` entries' governing `*Status*`
lines read ten Implemented, one Partial (`004`), one Not defined (`005`), so
the row is `12 / 10 / 1 / — / — / 1 undefined` and the non-functional total's
Implemented column re-sums to `8+7+9+2+7+4+9+10+7 = 63` against 72 entries.
**Both this release's re-derivations found no stale cell**, and the second ran
because the first existed rather than because anything suggested a problem.

**Appendix C gains the `0.73.0` baseline row**, and `0.72.0` loses the
baseline marker.

**`NFR-MNT-004`'s figures are re-derived after 26 releases** — 132 `src`
files, 16 over 500 effective lines, 18 more over 300, largest `message.rs` at
2,258 — and **the entry stays P3 on the ratio rather than the raw counts**: the
share of files over 300 effective lines moved **25.6% → 25.8%** and over 500
**12.8% → 12.1%** while the tree grew by 46 files. `ROADMAP.md`'s own row had
called the absolute rise *"a 55% rise in the population the requirement is
about"*, which is the numerator without the denominator; that row is corrected
here too, and the correction is of the architect's own text.

**`external-design.md`: amended, and the first draft of this document said
*nothing owed* and was wrong.** The correction is recorded here rather than
quietly applied, because the wrong claim was the architect's and the find was
not.

*What the first draft said*: that the file contains **0** occurrences of
*terminal*, *stdout*, *command line* or *CLI*, so `--help` is not a surface it
describes. **The second half is right and the first half is false**: the file
carries **8** occurrences of *terminal*, all inside Appendix C rows for
`0.53.0`, `0.58.0` and `0.58.1`. The grep behind that sentence was read
through `head -12`, and every visible hit was the substring `cli` inside
*client* and *clickable* — **a truncated search written up as a total**, which
is the failure this architect has recorded against himself more than any
other. Found by the dev team's independent re-verification of this candidate.

*What following it then found, which neither check had looked for*: this
document carries a **`Covers release`** field, and it is updated **at every
cut whether or not anything is amended** — measured across the releases that
amended nothing, `0.63.0` through `0.70.0`, each of which reads
*"Covers release: `<that version>` (**nothing in this document is
amended**…)"*. Its Appendix C likewise carries a row per release, including
those. **So criterion 5 was not met when this document first claimed it.**

*What is now done*: the `Covers release` field reads `0.73.0` with the
established *nothing is amended* parenthetical, stating what `§0.4` puts in
scope and the measured counts correctly this time; Appendix C gains the
`0.73.0` baseline row and `0.72.0` loses the marker. **The neighbouring
`Amended` field is deliberately left at 2026-11-28 (0.72.0)**, because nothing
was amended — and that field going stale through three cuts is `§10.36`
instance 8, so leaving it is the rule rather than an oversight.

*What is still true from the first draft*: `§0.4`'s scope is the web surface;
neither unit changes a screen, a route or a rendered state; and `--help`'s
printed lines are governed by `RFC 026` `§4.4` and by no row in that
document.

**Documentation updated in the same release** (criterion 5): `install.md`,
`first-run.md`, `build-from-source.md`, `configuration.md`, `docs/README.md`
by `DOC-001`, and `upgrade-runbook.md`'s *Skipping versions* section by
`VER-001`.

**The CHANGELOG section is dated 2026-12-02, and the policy says the date is
the day the release is tagged, not the day the candidate was written.** If the
cut is approved on a later day, the heading is re-dated in the release commit.
This is written down because `0.60.0` is the release where that divergence was
found **after** the tag was pushed, and `docs/development/changelog-and-releases.md`
carries the rule because of it.

## 6. What this release does not fix

- **The log field this release makes load-bearing is not greppable.** The
  subscriber emits ANSI escapes even when stdout is not a terminal, so
  `grep 'version=0.73.0'` does not match a redirected log or a journal, though
  the line reads correctly to a person. **Found by writing the check** — Case 6
  has to strip the escapes — rather than by reading the code. One line fixes
  it (`.with_ansi(std::io::stdout().is_terminal())`, and `IsTerminal` is
  already imported there), **but it drops the colour from every CI log too**,
  since a runner's stdout is not a terminal either, so it is a presentation
  decision and it is the owner's. In *Unscheduled work*.
- **`upgrade-runbook.md`'s *Per-version notes* still stops at `0.10.1` and
  calls it *"this release"***, 62 minor versions stale — directly below the two
  sentences `VER-001` added. The honest remedy is probably to retire the
  section in favour of the CHANGELOG rather than owe a note at every cut, which
  is a scope decision and the owner's. In *Unscheduled work*.
- **Nothing automated covers the `args_os()` call site** — until this cut. The
  residual recorded at `VER-001`'s fixup review as the architect's is closed
  here by Case 7, which passes a literal non-UTF-8 byte to the built binary.
- **The version is not in the authenticated interface.** `RFC 026` `§7` names
  it as a separate proposal owing i18n and `external-design.md` work.
- **There is still no converter and no `peisear migrate`.** Named in `§7` and
  deliberately not proposed; `scaling.md`'s own trigger for it is operator
  feedback this project has not received.
- **No PostgreSQL container tag, no second archive set, no runtime backend
  selection** — `RFC 026` `§6`, confirmed by the owner's acceptance, after the
  architect **withdrew his own recommendation** of the tag on verifying it
  against the philosophy.

## 7. What the release commit contains

One commit, on approval, in the shape `0.72.0`'s took:

- `Cargo.toml` and `Cargo.lock` to `0.73.0` (7 member versions in the lock).
- `CHANGELOG.md`'s `[0.73.0]` section, re-dated if the day has moved.
- `docs/specification/requirements.md` — `NFR-REL-012` `Implemented`,
  `§10.67` closed, Appendix A re-derived, Appendix C's baseline row,
  `NFR-MNT-004` re-measured.
- `ROADMAP.md` — the `0.73.0` row reconciled to a cut row per **exit criterion
  8**, plus the two *Unscheduled work* rows this cut opened and the correction
  to the `NFR-MNT-004` row.
- This document and the series `README.md`.

Then `DEC-056`'s four legs, and **only then**: signed tag · push the tag ·
`cargo publish --workspace` · `gh release create 0.73.0 --title 0.73.0
--notes-file <the section> --verify-tag`.

**`RFC 026` is deliberately *not* moved to `rfcs/done/`**, although that folder
means *shipped* and `rfcs/README.md` says in bold that the folder is the source
of truth. Moving it would break the series `README.md` path that **entry
criterion 1** requires to be under `rfcs/accepted/` — the collision is real,
it already misstates ten RFCs, and it is recorded in *Unscheduled work* as the
owner's wording decision rather than resolved quietly at a cut.

## 8. The honest part

**This release's own evidence was wrong twice, and both were found by looking
rather than by a runner.**

The first guard written for `NFR-REL-012`'s *without binding a port* clause
could not fail. A foreground `out=$(timeout 6 peisear --version)` returns only
once the process has exited, so the `curl` that followed found the port free
**even against the binary that bound it for its entire run** — demonstrated at
review by extracting the case's own logic and running it against that binary.
The dev team had reported it in good faith as *the clause no unit test
reaches*.

Then, at this sweep, asking *what guards each clause* rather than trusting the
job's name found that the **first** clause — the log line, the one the harm is
actually about — was asserted nowhere at all: grepping the tree for the message
`starting peisear` returns one hit, `main.rs` itself. The job was named for the
flags and had only ever checked the flags.

**Both were the architect's to catch and one was the architect's to cause**: the
handoff asked for an end-to-end assertion on the port and did not ask for one
on the log line, which is the clause it had itself put first.

A third, smaller: a non-Unicode argument **panicked** at exit 101, because
`std::env::args()` unwraps — contradicting `cli_action`'s own doc comment,
which says a positional argument serves unchanged. Found on the release binary
during review, fixed with `args_os()` read lossily, and now guarded.

**And a fourth, in this document rather than in the product.** Its first
draft claimed `external-design.md` owed nothing, on a grep read through
`head -12` whose every visible hit was `cli` inside *client*. The file has
eight occurrences of *terminal*, and — the part the grep could never have
answered — a `Covers release` field that is updated **at every cut**, which
`0.63.0` through `0.70.0` each demonstrate by reading *nothing in this
document is amended* under their own version number. **Criterion 5 was
claimed before it was met.** Found by the dev team re-verifying this
candidate; corrected in §5, with the amendment applied.

**What that pattern says about the release.** The product is right; the
evidence needed four rounds of looking, and the fourth was somebody else's. Each new check was planted against a
real binary before being trusted — the pre-`VER-001` build for the log clause
and the port clause, and `bf68d4f` for the panic — rather than against a
hand-made approximation of the old behaviour, which is the only way a plant is
worth anything.
