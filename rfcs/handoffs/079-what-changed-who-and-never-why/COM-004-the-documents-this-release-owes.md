# `COM-004` — The documents this release owes

**Governing RFC**: [`rfcs/accepted/034-what-changed-who-and-never-why.md`](../../accepted/034-what-changed-who-and-never-why.md)
— accepted by the owner 2026-12-10. **`§7.1` and `§7.2` are this unit,
verbatim.**
**Series**: [`079`](README.md). Depends on `COM-003`, because a status cannot
be written before the thing it describes exists.

**Transcribe, do not paraphrase.** `RFC 034` `§7.1` holds the two
requirements' text and their acceptance clauses; `§7.2` holds five
amendments. **This handoff deliberately does not restate them** — two copies
of a requirement drift, and the accepted document is the one that governs.
Read both sections at source and carry them across.

## §1 — The two requirements

`FR-COM-001` and `FR-COM-002`, from `RFC 034` `§7.1`, into
`docs/specification/requirements.md` at the section their ids belong to, with
`§0.5`'s id discipline (permanent, never renumbered) and `§0.6`'s status
vocabulary.

**`FR-COM-003`'s number stays free and unused.** It was withdrawn with the
notification trigger before acceptance; do not reuse the number and do not
fill the gap.

**`FR-COM-002`'s text is corrected at source — transcribe the correction, not
the proposal.** `RFC 034` `§7.1` now carries a dated note under that entry
(added 2026-12-12 at `COM-003`'s review) listing three things wrong with the
text as proposed: the requirement is one condition short (removal needs
authorship **and** current write access — `COM-003` round 2's own subject),
the refusal is **`404`** for a non-author and not the `403` written there, and
**neither test name it cites exists**. Two of the three were this architect's
own errors, not the implementation's; nothing shipped wrong, so write it as a
correction of record and do not call it a defect. **Read that note before you
write the entry**, and cite the test names the runner prints.

**Status discipline, which is the part that goes wrong.** `§0.6`:
`Implemented` means **shipped and covered by a test**. Write the status each
requirement has earned at the moment you write it, not the one the release
hopes for — and if an entry gains several status lines, `STAT-001` says the
**last** governs, so do not leave two that disagree.

## §2 — The five amendments

All five are in `RFC 034` `§7.2`. In outline, so you can see the shape before
reading them:

1. **`requirements.md §6.2`, its subject** — *comment addition* becomes
   recorded, **by the `issue_comments` row itself**, with `RFC 034` `§3` cited
   as the reason and the consequence stated: deleting a comment deletes the
   record of it.
2. **`requirements.md §6.2`, its stale pointer** — the *"no deadline attribute
   until `FR-CAL-003`"* clause cites the wrong entry. `§7.2` names the right
   one and says why this is **a stale cross-reference, not a defect**: nothing
   shipped wrong. Keep that distinction in the wording you write.
3. **`requirements.md §6.4`** — one sentence: user-written content is not an
   audit-oriented log and has no retention period, with `issue_comments` named
   as outside this requirement's subject. **The P2 question it does govern
   stays open and untouched.**
4. **`requirements.md §11`** — the *Comments* row leaves *Deferred and future
   requirements*, in the shape the RDBMS row used at `0.55.0`, naming what
   remains deferred: kinds, mentions, threading, digests, inbound e-mail,
   search coverage. **The *Webhook channel* row is untouched.**
5. **The structural rows** — `§6.1` an *Issue comment* entity, `§6.5` the one
   migration, `§7.1` the two routes, `§9.1` the new suite, **Appendix A** the
   two statuses, **Appendix B** the `KICK §3.3` traceability. And
   `docs/specification/external-design.md` gains **`SCR-33`** and a section
   under **`SCR-11`**.

## §2b — The user guide, added 2026-12-12 at `GATE-001`'s review

**This section was missing from this handoff and is the architect's own
scoping gap, not an extra demand.** Exit criterion 5 is *docs updated*, and
until now this unit's scope was the specification only.

**`docs/getting-started/first-run.md` enumerates the issue page's parts, in
two places, and both are now incomplete.** Line 90 reads *"title, status,
priority, effort, a description, and a place for sub-issues"*, and the
screenshot's own alt text on line 93 reads *"status control, priority and
effort, description, and sub-issues"*. The page has a fifth part after
`COM-002`. **Verify both lines at source before editing — line numbers go
stale, and that is this series' rule 14.**

- Add the conversation to the sentence and to the **alt text**. The alt text
  is an accessibility surface, not decoration: a reader who cannot see the
  image gets only that list.
- **Say what a comment is for in one clause at most.** `RFC 034` `§2.1` names
  two purposes this feature is *not* for; do not write a usage lesson into a
  getting-started page.
- **No new screenshot in this unit except one**, and it is the one that is
  this release's own: regenerate **`docs/src/assets/screenshots/issue_detail.png`**
  and **restore the other five**. `browser-checks/doc-screenshots.mjs`
  overwrites all six in place, and `GATE-001`'s review measured that **all
  six differ from the committed images**, deterministically, for a reason
  that predates this release (date-anchored content captured 2026-11-13/14).
  Those five are not this release's to change: `git restore` them and say in
  your report that you did.
- **The privacy floor is a named exit condition of this unit, not an
  afterthought.** A screenshot is not scanned by any guard. Before it is
  committed, state in your report that you opened the image and that it
  carries fixture data only — no local path, no hostname, no real address,
  nothing from the machine that captured it. If you cannot say that, do not
  commit the image and report why.
- `doc-screenshots.mjs` is **not** a CI gate (its own header says so), so
  nothing here is watched by a job. That makes the check above yours.

**Not yours, so do not touch it**: `requirements.md §10.25`'s own sentence
says the overflow gate's page list is *"eighteen pages"* and the runner says
**24**. `GATE-001`'s report found it and left it, correctly. It is the
architect's at the cut, with the register entry and the changelog.

## §3 — What is not yours

- **The `requirements.md §10` register entry this release owes, and the
  `CHANGELOG`.** Both are **the architect's at the cut**. Do not write
  either, and do not add a `0.79.0` changelog section — the series README
  says why, and the reason is not stylistic.
- **`FR-TEAM-002`'s status**, and anything else series `078` touched. Not
  this unit's.
- **Any requirement `RFC 034` did not propose.** `§10` lists what it refuses;
  none of it becomes a requirement here.

## §4 — How to prove it

The documents in this repository are checked by the code, so this unit's
proof is mostly *which scans you ran*:

1. **`spec_scan`, `docs_scan`, `prose_scan`, `changelog_scan`,
   `page_title_scan`, `alignment_scan`** — and any other `*_scan` whose
   subject you touched. `crates/peisear-web/src/` holds them; they are `lib`
   tests, so `cargo test -p peisear-web --lib` runs them. **Quote the
   `test result:` line.**
2. **`spec_scan`'s *Covers release* rule** asserts what release each
   specification document claims. If you change a document's coverage line,
   that scan is the one that will tell you; if you do not, say so
   deliberately rather than silently.
3. **`mdbook build` with the link check** — real exit code. Every new
   `§` reference and every `SCR-33` mention is a link that can dangle, and a
   `| tail` reports `tail`'s status, not the build's.
4. **Appendix A and B are tables.** `ask the renderer, not the source`: a
   table cell can be torn in the rendered book while the markdown looks fine.
   If you cannot render it, say that you could not.
5. **Re-read your own status lines against `§0.6` once more before
   reporting.** The architect's own acceptance criteria have been stale three
   times in this project's history; a status is the single most-copied line
   in these documents.
6. **Say what you did not check.**

## §5 — Reporting

Its own review-request package, a directory with a `README.md` as its entry
point. Report every document you touched and the amendment number it serves,
each requirement's status and why that status, every scan you ran with its
result line, whether you rendered the appendices, and what you did not check.
**Append the commit and the job-level CI result before relaying the path** —
working rule 14.
