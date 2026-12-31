# Series 091 — A question that is still open

**Series `091` is CLOSED. All seven units have landed and are accepted —
[`QST-005`](./QST-005-the-documents-this-release-owes.md) was the last one.
There is nothing in this series to take.** Seven units, three rounds. Do not
wait on a relay for this series: the next instruction arrives with the next
series, which is not open yet, because `0.88.0` has not been cut and the cut
is the owner's to approve.

**The release candidate is
[`REL-0.88.0`](./REL-0.88.0-release-candidate.md), prepared 2026-12-31.** It
carries the exit-criteria walk, the architect's recommendation at criterion 7,
one disclosed deviation on criterion 1, and what this release deliberately
does not fix. **It approves nothing**: the cut is exit criterion 7 and the
owner's alone.

**`QST-005` is accepted (`fbcb437`), and it went past its own criteria to
close a gap nobody had assigned.** Writing `external-design.md`'s Appendix C
row, it found that row could not honestly say *nothing changed*: `QST-002`'s
`answer`/`withdraw` routes and `QST-003`'s checkbox, badge and actions had
shipped and been accepted **with that document never amended for them** —
`§4.2` had no route rows and `SCR-11`'s layout still showed the 0.79.0 shape.
Verified: of this series' commits, only `00eac43` touched that document
before this unit, and only to add `§10.2`'s vocabulary entry. It fixed the
gap rather than only reporting it, which is the right call, and said plainly
that it was outside its criteria.

**Four corrections the architect made in the acceptance commit**, all in the
two specifications, none of them a defect in the unit's reasoning: `SCR-11`'s
diagram had its right border one column out on both new lines, so the
published box was torn; that diagram's own convention is that `[ X ]` quotes
the shipped label, and the checkbox was written *Ask a question* where the
product says **Ask this as a question** (two occurrences, both introduced
here, none anywhere else in `docs/`); the `[ Delete ]` annotation had acquired
*while asked*, which is false for `Delete`; and `§10.1`'s correction note
pointed at *"the assessment's own paragraph above, three lines up"* when the
paragraph naming six is this entry's opening one (`requirements.md:6000`–
`6003` at this commit, against the corrected sentence at `:6016`) — and the
paragraph actually labelled *Assessment* is a different one that does not
name six. A positional claim inside a note correcting a miscount is worth
getting right, so the note now names no distance at all.

**One residual found while checking this unit's citations, reported and not
repaired**: `RFC 034` `§2.4` contradicts itself in one sentence — *"**So the
first increment ships one plain kind** — and ships it behind a `kind` column
the **application** owns, following `0010`'s decision and not `0006`'s **and
it ships no column to record one.**"* The closing clause was appended at
`47711ac` (2026-12-10) when the column was withdrawn, and the clause it
contradicts was left standing; the document's six other mentions of that
column (lines 6, 60, 63, 122, 623, 1024) all name it as withdrawn, so this
is the one site that still asserts it ships. It predates this series, it is in an accepted RFC governing
`0.79.0`, and `§11`'s new note and `RFC 050 §6` both lean on *no `kind`
column exists* — so a reader who checks the citation finds a sentence saying
both. Not this unit's doing and not a blocker for this release; it needs the
owner's call on whether an accepted RFC is amended now or as errata.

**`QST-005`'s scope grew on 2026-12-31, before it started**: it also
carried **`§10.1`'s two wrong numbers**, found by `QST-004`. `§10.1` was in
no unit, and the addition was written down rather than folded in silently.

**Earlier correction, 2026-12-31**: this line once read *"start round 3:
`QST-005` and `QST-006`"* and left `QST-004` out. The rounds table carried it
all along, but **the imperative at the top is what gets read** — which is
very likely why `QST-004` arrived last.

**Round 1 and 2 status, 2026-12-31.** `QST-001`, `APX-001`, `QST-002` and
`QST-003` are **accepted as implemented**; every gate figure in their reports
was reproduced by the architect and matched. Two of their reports corrected a
false premise in this very document — `tests/rendering.rs` is not a byte-pin
suite, and English is the only shipped locale — and **both corrections stand;
the handoff was wrong.** Four findings came out of that review, none of them a
defect in those units; with one residual `QST-003` disclosed about its own
measurement, they are **`QST-006`'s five items**. **Two blocked the cut**, and
**`QST-006` has since landed and is accepted** (`70cd967`): both blockers are
closed — `§6.5` no longer states a migration count, and `external-design.md`
`§10` no longer credits a released version. It also fixed a **second** site
for the wrong interval that this handoff never named, and preserved the
`CHECK`-constraint test by rewriting it through a raw `UPDATE` once no Rust
API could write an illegal value. Neither was asked for; both are the right
call.

**`QST-004` is accepted (`deb8c0d`), and it caught a false figure in its own
handoff.** Criterion 5 said *"`FR-HLT-001`'s set is five indicators"*; the set
is **six**, the unit measured it, reported the discrepancy rather than
matching either number, and held proof 4 over all six. **That is exactly the
standing instruction working**, and it is why `QST-005` now carries `§10.1`.
The architect also re-planted proof 1 independently and watched it fail at
**971 ms** before restoring the file byte-identically — the test catches a
move inside the same second, which is what *byte-for-byte* was asking for.

**`QST-006` was itself rewritten once**, after the owner asked for a
philosophy check rather than the hasty way: three of its own claims were
wrong and are reversed in place, the first draft's reasoning left visible
beside each. **Read its item 1 carefully** — it now says to *remove* a number,
not to correct it, and that reversal is the point.

**Round 1 landed CI-red twice** (`QST-001`, then `APX-001` on top of it),
fixed by a follow-up commit. The failing assertion was a PostgreSQL migration
version pin that needs a live server and **cannot run locally** — the units'
gate discipline was not at fault and these criteria never named it. **Wait for
the previous unit's CI verdict before pushing the next**, so a commit does not
inherit a red it did not cause.

**Governing RFC**: [`RFC 050`](../../accepted/050-a-question-that-is-still-open.md),
accepted 2026-12-30 by the owner, *"Accepted."*, proposed the same day and
unamended. **Entry criterion 1 is satisfied by that file being there.**
`APX-001` additionally carries
[`RFC 029`](../../accepted/029-only-a-check-keeps-a-document-honest.md) `§7`.

**Release**: `0.88.0`, whose `ROADMAP.md` row was authorized 2026-12-30 — **the
row, not the cut**. Approval of the release is exit criterion 7, a separate
decision the owner has not been asked for. **Nothing in this series authorizes
a tag, a publish or a `gh release create`.**

## Why this series exists

`0.79.0` shipped one plain comment on an issue. `RFC 034 §2.4` set the test for
anything that follows it: *"A kind must change behaviour — it must give the
thing a closing condition, a trigger of its own, or a retrieval path. A kind
that changes nothing is a label."* By that test `report` was refused, `decision`
waits on search coverage, and **`question` is the only kind that passes**,
because it brings a closing condition: asked, then answered or withdrawn.

**This series is that increment and nothing past it.** `RFC 050 §6` is the
ceiling and it is short: no mentions, no threading, no digests, no
notification, no inbound e-mail, no search coverage, no second kind, no
conversation entity, no indicator, and **no `kind` column**.

**What closes is a question, never a conversation.** `RFC 034 §2.5` decided
that a communication has no closing of its own and inherits the issue's, and
`RFC 050 D5` is the argument that a *question* is different: it is one sentence
inside the discussion, not the container, so *this sentence has been answered*
says nothing about whether the work is finished.

## Three bounds that are not yours to move

**No indicator derives from this.** `RFC 034 §2.1` refuses conversation as an
indicator input, `requirements.md §1.5` excludes performance review, appraisal
and ranking, and design pillar 3 (*Non-evaluative*) is normative at
`requirements.md §1.6`. **If a change here touches `FR-HLT-001` or any
`FR-NTF-*` entry, the unit has left its scope** (`RFC 050 §4`) — stop and report
rather than proceeding.

**The words are part of the decision, not presentation polish.** The UI says
**answered** and **withdrawn**, never *closed* — *closed* is the word the
issue's own lifecycle owns (`RFC 050 D5`). A reader who can read the question's
state as a statement about the work means the design failed `§2.5`'s test one
level down instead of passing it.

**Nothing here is urgent.** `RFC 050 §7`: no instance is a live exploit, a
failing gate or a user-visible defect. `RFC 041 §9` applies — if the owner
judges another subject should come first, this waits. Do not treat any unit
here as time-pressured.

## Rounds

### Round 1 — the column, and an unrelated guard

| Unit | Subject |
|---|---|
| [`QST-001`](./QST-001-the-column-and-the-three-backends.md) | Migration `0027` and the storage layer: one nullable column on `issue_comments`, identical on all three backends |
| [`APX-001`](./APX-001-the-check-rfc-029-declined.md) | **Rider.** `spec_scan`: Appendix C must hold a row for the workspace version, in both specifications |

`APX-001` shares no code with the question work and may land in either order
within the round. It is in round 1 because it also edits `spec_scan.rs`, which
`QST-005` touches in round 3; landing the new rule first leaves `QST-005` a
one-constant change.

### Round 2 — behaviour, once the column exists

| Unit | Subject |
|---|---|
| [`QST-002`](./QST-002-asked-answered-withdrawn.md) | The write paths: ask, answer, withdraw — explicit only, permissions following `RFC 034 §2.2` and defining nothing new |
| [`QST-003`](./QST-003-the-words-the-ui-uses.md) | Rendering and `peisear-i18n`: the state on the comment, in the vocabulary `D5` fixes |

### Round 3 — proof, and the documents

| Unit | Subject |
|---|---|
| [`QST-004`](./QST-004-the-four-proofs.md) | `RFC 050 §5`'s four required proofs, each asserted rather than assumed, the first proved non-vacuous by planting |
| [`QST-005`](./QST-005-the-documents-this-release-owes.md) | `FR-COM-003`/`-004`, the `§11` amendment, Appendix A, and **both** Appendix C rows |
| [`QST-006`](./QST-006-what-the-release-still-owes.md) | `§6.5`'s stale counts **removed** rather than corrected a third time, an attribution naming a released version, a wrong interval, dead storage API, and the fixture three gates share |

## Four instructions that apply to every unit here

**Re-measure at source before you build.** Every figure in these units was
measured 2026-12-30 against `c5dbfcb`. **If your measurement disagrees, your
measurement wins and the unit says so** — report the discrepancy rather than
editing to match this document. The architect published three wrong figures on
2026-12-30 alone; this document is not a more reliable witness than the tree.

**State what you checked and what you did not.** A claim with no citation is
the defect class two of this project's last three documentation releases
existed to close.

**Run the gates and report their real exit codes.** `cargo fmt --all --
--check` before every commit, and the test targets each unit names — **per
crate and per target, never `cargo test --workspace`** (`DEC-007`). Read the
exit code of the command itself, not of a pipe's last stage.

**Watch a new test fail before you trust it.** A test that has never been
observed red is a test whose subject is unproven. `RFC 050 §5` requires this
explicitly for the `updated_at` proof; apply it to every assertion you add.

## What this series must not become

A second conversation feature. The ceiling in `RFC 050 §6` is the whole list,
and `§4`'s *"Not amended, and said so on purpose"* names `FR-HLT-001` and every
`FR-NTF-*` entry. **Four of `RFC 034`'s own decisions were decisions not to
build something**, and this series inherits all four.
