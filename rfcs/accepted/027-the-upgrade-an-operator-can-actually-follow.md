# RFC 027: The upgrade an operator can actually follow

**Status**: **Accepted** 2026-12-03 by the owner, on the document as proposed
the same day, **with no amendment before acceptance** — as `RFC 026` was, and
unlike `RFC 024` (amended once) and `RFC 025` (twice), each on the owner's
philosophy review. *Stated as a comparison with those three, which is what was
checked, not as a claim about the whole series.*
*Proposed 2026-12-03 by the architect.*
*This is release-cycle entry criterion 1 for `0.74.0`, whose row in
`ROADMAP.md`'s *What ships next* was **authorized by the owner 2026-12-03**,
the same day it was proposed — the row, this document, and the cut being three
decisions, of which the cut is still outstanding.*
*Its acceptance decides three things this document resolved rather than handed
up: the colour rule in `§4.1`, the register's acceptance-only widening in
`§3`, and the retirement in `§5.2` — including `§5.3`, that no note is
backfilled and no standing upgrade rule is invented.*

---

## Summary

`0.73.0` gave peisear the ability to say which release it is. **The runbook
that needed it gives an operator exactly two instructions, and both of them
fail today.**

The first says to read the `version` field on the startup log line. The field
is written and cannot be found: the subscriber colours its output whether or
not anything is watching, so `version` and `=` are separated by escape
sequences and the exact command the runbook names matches nothing.

The second points at a *Per-version notes* section that says it is for
migrations warranting an operator's attention, says it is empty, has four
entries, and labels the newest one `(this release)` — about `0.10.1`,
**62 minor versions** ago.

> **Correction, 2026-12-03, at the `0.74.0` cut.** **The figure is 64, not
> 62, and every "62 minor versions" in this RFC and in series `072`'s own
> documents reads 64 at this release.** `62` was measured against a workspace
> at `0.72.0` and carried unchanged when the series' target became `0.74.0` —
> it was true when written and decayed, which is the failure this series'
> own README warns about in the words *"re-derive anything this document
> numbers"*. **Re-derived here rather than recomputed in the head**: the
> CHANGELOG and its `changelog/` archives record **67** released versions
> above `0.10.1`, spanning the minor numbers **11 through 74** with **no
> gaps** — **64** distinct minor versions, `0.74.0` included. *Nothing in
> `§5.2`'s decision moves*: the retirement rests on the section's two false
> self-descriptions, on `0018` being the one omission that warranted a note,
> and on the runbook already giving the same instruction twice elsewhere —
> none of which is a function of how stale the label is. This is the second
> figure of this architect's that this series has had to withdraw; the first,
> the `16 of 23` migration aggregate, is corrected in `§1.4`. **Both were
> decorative aggregates no decision rested on, which is the only reason
> neither cost anything.**

**Neither is a new feature. Both are this project saying something untrue to
the one reader who has to act on it**, which is the second sentence of the
owner's stated philosophy — *APIs and UI/UX for users not to be confused or
misunderstand* — applied to the operator rather than to a screen.

---

## §1 — the measurements this comes from

**§1.1 — the log field, measured on the released binary with the documented
command.** Not on a debug build, and not by reading the source.

`target/release/peisear` from the `0.73.0` tree, run in an empty directory
with a scratch database, stdout redirected to a file:

```
lines carrying ESC bytes:            5
grep -c 'version=0.73.0' out.log:    0
first line, escapes made visible:
  ^[[2m2026-12-02T21:54:19.292974Z^[[0m ^[[32m INFO^[[0m ^[[2mpeisear^[[0m^[[2m:^[[0m
  starting peisear ^[[3mversion^[[0m^[[2m=^[[0m0.73.0 ...
```

The field is present and the documented string is never contiguous.
`upgrade-runbook.md:190` tells the operator to *"check the `version` field on
its own startup log line"*; that instruction cannot be followed by any tool
that matches text.

**Three further facts, each measured rather than assumed**: the workspace has
**0** `with_ansi` call sites; `tracing-subscriber` is pinned at **0.3.23** and
its `fmt()` does **not** detect a terminal; and the log goes to **stdout** —
6 lines on stdout, 0 on stderr, in the same probe — so `stdout` is the stream
whose terminal-ness decides the question.

**§1.2 — the project's own guard already documents the defect it cannot fix.**
`test-cli-flags` Case 6, written at `0.73.0` to prove the log names the
version, has to strip ANSI first:

```
sed -r 's/\x1B\[[0-9;]*[a-zA-Z]//g'
```

A guard that must erase the product's output before it can read it is evidence
about the product, not about the guard.

**§1.3 — the runbook's second instruction, read rather than summarised.**
`## Per-version notes` opens:

> For migrations that warrant explicit operator attention, this section will
> accumulate notes. Empty so far means the migrations to date have been "safe
> additions" that don't require hand-holding.

Four subsections follow it. The newest is headed `### 0.10.0 → 0.10.1 (this
release)`. **So the section states that it is empty while holding four
entries, and states that `0.10.1` is the current release.**

**§1.4 — the audit, done before this document was written.** Whether notes are
*missing* was an open question, and entry criterion 2 does not allow one to be
carried into a series. **16 of the 23 migrations postdate `0.10.1`** —
`0008`–`0022` and `0024` — across ten releases, each dated by the first tag
containing the commit that added the file. **Bound**: many early migration
files share one commit date, so that attribution can distort which release
introduced an early one; the audit therefore judged **content**.

> **Correction, 2026-12-03, after acceptance — `16` is withdrawn.** `OPS-001`
> could not reproduce the count and said so instead of dropping it, and the
> reason holds: commit `e59f796` (*"the other changes in 0.9.0..0.16.0"*)
> **adds five migrations at once** — `0008`–`0012` — so
> `git describe --contains`, the method this audit used, files all five under
> `0.16.0`; and the retired section's own note places `0008`
> (`user_metrics_snapshots`) at **`0.10.0`**, which is *before* the boundary
> this paragraph counts from. **The defensible figure is at least 11 and at
> most 15**: `0013`–`0022` and `0024` are each attributed by a commit outside
> that batch and so reliably postdate `0.10.1`, while `0009`–`0012` cannot be
> placed by this method at all. **No decision in this document changes** —
> `§5.2` rests on `§1.5` and on the single migration `0018`, both of which
> `OPS-001` verified independently: the `0.38.0` section at **94** lines with
> `0018` named at line **124**. *Recorded here rather than edited away,
> because an accepted document's evidence is corrected in the open and its
> decisions are the owner's.*

On content, **one of them warrants a note by the section's own test and
has none**: `0018_remove_issue_position` (0.38.0), a plain `DROP COLUMN`,
irreversible, whose own comment records that issue lists consequently *"order
by `created_at DESC` (newest first) and nothing else"* — a change a team sees.
Two near-misses do not qualify: `0021_updated_at_millisecond_precision` states
*"No row's shape changes; no application code changes"*, and
`0024_session_generation` adds a column whose operator-relevant fact — that
upgrading signs nobody out — is already in `0.71.0`'s release notes.

**§1.5 — and the omission is already written down somewhere that is
enforced.** `0.38.0`'s CHANGELOG section is **94 lines** and names the
migration by filename, says *"It runs on start"*, states what is and is not
lost, and documents the four ordering changes it caused. **This is the fact
that decides `§5.2`**: the runbook's section is a duplicate of a record that
is both more complete and machine-enforced, and the duplicate is the copy that
rotted.

---

## §2 — what is already right, so this is not read as a verdict on the runbook

`upgrade-runbook.md` is 229 lines and the rest of it does its job. It states
the backup step before the upgrade, the binary-swap shape of an upgrade, that
migrations run at start, the rollback posture, and — since `0.73.0` —
**exactly how to find the version you are upgrading from**, which is the
instruction `§1.1` shows is unfollowable rather than wrong. The defect is two
statements and one colour rule, not a document that needs rewriting.

---

## §3 — the requirement, and why no new number is spent

`NFR-REL-012` — *A running peisear instance MUST state the release it is, and
a delivered peisear binary MUST state the release it is without being started
as a server* — already covers this. **A field that the command the project's
own runbook gives cannot find is not stated to the reader the requirement
exists for.** So what widens is its **acceptance**, not its normative text:
the same discipline `NFR-A11Y-005`'s four widenings and `NFR-A11Y-010`'s two
were handled under, rather than a new number for a property already promised.

**The acceptance gains one clause**: the exact `grep version=<version>` on a
redirected log matches, with no filtering step. Case 6 is where that is
proven, and the proof is that **its `sed` is deleted** — the guard gets
simpler, which is the shape of evidence this project trusts.

**What this RFC does not do to the register**: it opens no `§10.x` entry.
The defect was named in `0.73.0`'s own *What this release does not fix* on the
day it shipped, and `§10.36`'s class is *a check whose reach is narrower than
its name* — Case 6's reach is exactly its name, and the sed is why.

---

## §4 — the mechanism

### §4.1 — the colour rule, decided

```rust
tracing_subscriber::fmt()
    .with_env_filter(env_filter)
    .with_ansi(std::io::stdout().is_terminal())
    .init();
```

**One line, and `IsTerminal` is already imported in `main.rs`.** Colour when a
human is watching; plain text when anything else is — a pipe, a file, a
journal, a container log driver, a monitoring agent.

**The cost, named rather than discovered**: GitHub Actions' own logs lose
colour, because stdout is not a terminal on a runner. **That is paid by this
project's maintainers and by no operator**, and it is the correct side of the
trade: a log that a person reads in colour is a convenience, a log that a tool
can match is the requirement.

**Why the probe is `stdout` and not `stderr`**: measured in `§1.1` — the
subscriber writes to stdout, 6 lines to 0.

### §4.2 — the plant, red before green

The red state exists today and is the released binary, which is the easiest
plant this project gets. The order is fixed: **run Case 6 without its `sed`
against the current build and watch it fail**, then make the change, then
watch it pass. A green run on a rule nobody has seen fail is not evidence
here.

### §4.3 — what must not change

**No new dependency.** **No change to the log's fields, order or filter** —
`version` stays first, `DEFAULT_FILTER` is untouched, and this RFC does not
reopen what the line says. **No `--no-color` flag and no `NO_COLOR`
handling** (`§6`). **Nothing on stderr.** The log's *content* was decided by
`RFC 026` `§4.1` five days ago and is not revisited here.

---

## §5 — the runbook

### §5.1 — the two false statements

The preamble's *"Empty so far"* is false and has been since the first
subsection was written. The heading `### 0.10.0 → 0.10.1 (this release)` is
false and has been for 62 minor versions. **Both are corrected by `§5.2`
removing them, not by rewording them.**

### §5.2 — retire the section, decided

**The *Per-version notes* section is retired**, and the runbook points at
`CHANGELOG.md` and its archives instead.

**The argument is maintenance cost, which is the owner's stated axis.** The
CHANGELOG has a **dated section per release, machine-enforced** —
`changelog_scan` rule 6 fails the build when the workspace version has no
dated section — and it carries each release's *why* plus its own *What this
release does not fix* list. The runbook's section is a second home for the
same facts, **enforced by nothing**, and the measurement in `§1.3`/`§1.4` is
what happens to such a home: 62 versions stale, one real omission, and two
statements about itself that are untrue.

**`§1.5` is why retiring loses nothing.** The single omission the audit found
is in `0.38.0`'s notes in more detail than a runbook note would have carried.
**Simple and clean rules are preferred as possible**, and two records of one
fact is not a clean rule; it is the one that rots.

**What replaces it** is the smallest honest thing: a short *Per-version notes*
replacement that says the per-release record lives in `CHANGELOG.md` and its
archives, names the archive index, and keeps the existing sentence telling the
operator to read the notes for each version being skipped. **Four existing
subsections are deleted, not moved**: `0.7.0` through `0.10.1` are all in
`changelog/0.1-0.9.md` and `changelog/0.10-0.19.md` already, which the unit
verifies by reading those files rather than by assuming it.

### §5.3 — what this leaves undone, on purpose

**No note is backfilled for `0018`.** Backfilling one note into a section this
RFC retires would be writing in a room being closed. **And no standing
upgrade rule is added** — a sentence about downgrading across a destructive
migration would be *new scope*, it is unmeasured today (nothing in this
repository states a downgrade posture for `0018`), and inventing one at a
documentation repair is how a document acquires a claim nobody checked.
Recorded in `ROADMAP.md`'s *Unscheduled work* instead if the owner wants it.

---

## §6 — alternatives, named so they are not rediscovered

**`NO_COLOR` or a `--no-color` flag.** The convention is real and would
compose with `§4.1` later. It is **not taken now**: `is_terminal` covers the
entire measured harm, and a second rule earns its place when something is
measured that the first cannot answer. *Less is more* applies to a rule as
much as to a design.

**Leave the colour and change the runbook's instruction** — tell the operator
to pipe through `sed` first. Rejected: it makes the product's own output a
thing the documentation must apologise for, and it spreads the workaround from
one CI case into the operator's hands.

**`with_ansi(false)` unconditionally.** Rejected: it takes colour from the
interactive case, which is the one place it helps, for no measured gain.

**Keep the per-version section and maintain it per release.** Rejected on
`§5.2`'s argument. It adds a per-release obligation to a release cycle that
already has eight exit criteria, for a duplicate of an enforced record — and
the evidence that it will not be maintained is that it was not, for 62
versions, while its own preamble claimed it was empty.

**Make the per-version section machine-checked instead of retiring it.**
Rejected as the wrong direction: a check that forces an entry per release
would make every release write a note saying *nothing to do*, which is noise
with a build failure attached.

---

## §7 — what this RFC does not claim

- **It does not claim the log line is unreadable to a person.** It reads
  correctly in a terminal, in colour, and always has. The defect is matching,
  not legibility.
- **It does not claim operators have been harmed.** No report exists; nothing
  in this document rests on one. The harm is that an instruction the project
  itself gives cannot be followed.
- **It does not claim the per-version section is missing many notes.** The
  audit found **one**, and `§1.4` states its own bound on
  migration-to-release attribution — including the 2026-12-03 correction
  withdrawing that paragraph's aggregate altogether.
- **It does not touch `--version`, `--help`, the refusal path, or
  `cli_action`.** Those shipped at `0.73.0` and are measured working.
- **It does not propose the authenticated-interface version line.**
  `RFC 026` `§7` named that and deliberately did not propose it; it owes i18n
  work and a row in `external-design.md`, and nothing here changes that.
- **It does not resolve the Pages deployment.** The published documentation is
  frozen at 2026-11-18 and every route inside this repository has been
  eliminated by measurement; that remains the owner's, in its own row.

---

## §8 — the decision this document asks for

**Accept, amend, or reject.** Accepting it:

1. decides the colour rule as `§4.1` states it, with `§4.2`'s plant order and
   `§4.3`'s boundaries;
2. decides that `NFR-REL-012` widens by **acceptance only**, with no new
   requirement number and no `§10.x` entry (`§3`);
3. decides the retirement in `§5.2`, including that no note is backfilled and
   no standing upgrade rule is invented (`§5.3`);
4. and leaves the cut where it belongs — exit criterion 7, a separate
   decision, not implied by this one.

**Two units are expected to follow**, independent and reviewable separately:
the colour rule with Case 6's simplification, and the runbook's retirement
with its verification that the four deleted subsections exist in the
archives. The series directory is `rfcs/handoffs/072-the-upgrade-an-operator-can-actually-follow/`,
and **it is not written until this document is accepted and moved to
`rfcs/accepted/`**, because entry criterion 1 requires its `README.md` to name
a path that exists.
