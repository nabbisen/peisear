# OPS-001 — the notes that are not there

**Series**: [`072`](./README.md). **Governing RFC**:
[`027`](../../accepted/027-the-upgrade-an-operator-can-actually-follow.md)
`§1.3`, `§1.4`, `§1.5`, `§5`. **Release**: `0.74.0`.
**One commit**, per exit criterion 1.

---

## §1 — what is wrong, read rather than summarised

`docs/operations/upgrade-runbook.md`, `## Per-version notes` (line 193),
opens:

> For migrations that warrant explicit operator attention, this section will
> accumulate notes. Empty so far means the migrations to date have been "safe
> additions" that don't require hand-holding.

**Four subsections follow it** — `0.10.0 → 0.10.1`, `0.9.0 → 0.10.0`,
`0.8.0 → 0.9.0`, `0.7.0 → 0.8.0` — and the newest is headed
`### 0.10.0 → 0.10.1 (this release)`.

**So the section states two things that are false**: that it is empty, which
it has not been since its first subsection was written, and that `0.10.1` is
the current release, which it has not been for **62 minor versions**.

## §2 — why it is retired rather than brought up to date

**Decided in `RFC 027` `§5.2`. The argument is maintenance cost, which is the
owner's stated axis**, and three measurements carry it:

1. **The CHANGELOG is machine-enforced; this section is enforced by nothing.**
   `changelog_scan` rule 6 fails the build when the workspace version has no
   dated section. Nothing anywhere reads `## Per-version notes`, which is why
   it rotted for 62 versions while claiming to be empty.
2. **The runbook already gives the same instruction twice, elsewhere.**
   Lines **75–76**: *"Read the CHANGELOG entry for the version you're
   upgrading to (and any versions you skipped)."* Lines **181–182**:
   *"CHANGELOG entries for each version you skip should be read."* The
   retired section is a **third** copy of an instruction the document already
   gives — and the copy that went stale.
3. **Retiring loses nothing measurable.** The audit (`RFC 027` `§1.4`) found
   **16** of the **23** migrations postdate `0.10.1`, and exactly **one**
   warrants a note by the section's own test: `0018_remove_issue_position`
   (0.38.0), an irreversible `DROP COLUMN` whose own comment records that
   issue lists consequently *"order by `created_at DESC` (newest first) and
   nothing else"*. **`0.38.0`'s CHANGELOG section is 94 lines, names that
   migration by filename, says it runs on start, states what is and is not
   lost, and documents the four ordering changes it caused.** The record this
   section would duplicate is better than the duplicate.

## §3 — the change

**Delete, do not reword.** A rewritten preamble still describing a section
nobody maintains is the same defect with better grammar.

1. **Remove the preamble paragraph** (*"For migrations that warrant… don't
   require hand-holding."*).
2. **Remove all four subsections**, `### 0.10.0 → 0.10.1 (this release)`
   through `### 0.7.0 → 0.8.0`, in full.
3. **Keep the `## Per-version notes` heading** and give it a short body: the
   per-release record is `CHANGELOG.md` and, for older series,
   [`changelog/`](../../../changelog/) — one file per series of ten minor
   versions — and the operator reads the entry for each version being
   skipped, which is what lines 75–76 and 181–182 already say. **Two or three
   sentences. No table.**
4. **Leave everything else in the file alone.** The backup step, the
   binary-swap description, the migrations-run-at-start statement, the
   rollback posture and the `0.73.0` sentence about finding your current
   version all stay exactly as they are.

**Before you delete, verify rather than assume** (`RFC 027` `§5.2` requires
this of the unit): confirm each of the four subsections' releases has a
section in the archives, by reading them — `0.7.0`, `0.8.0` and `0.9.0` in
`changelog/0.1-0.9.md`, `0.10.0` and `0.10.1` in `changelog/0.10-0.19.md`.
**Quote what you found.** If any is absent, **stop and escalate**: the
retirement's whole justification is that the record survives elsewhere.

## §4 — what must not change

- **No note is backfilled for `0018`** (`RFC 027` `§5.3`). Writing a note
  into a section this unit retires is writing in a room being closed.
- **No standing upgrade rule is invented.** A sentence about downgrading
  across a destructive migration would be **new scope**, it is unmeasured —
  nothing in this repository states a downgrade posture for `0018` — and
  inventing a claim at a documentation repair is how a document acquires
  something nobody checked. `ROADMAP.md`'s *Unscheduled work* is where it
  goes if the owner wants it.
- **No other page.** `CHANGELOG.md`, the archives and the rest of
  `docs/operations/` are untouched.
- **`requirements.md`.** Nothing in this unit touches the register.

## §5 — the gates this unit must run

`docs/SUMMARY.md:27` includes this page in the book, so:

- `mdbook build docs` — **exit 0 and 0 warnings**. This project has shipped a
  torn table cell for three releases behind a warning three rounds called
  cosmetic, so a warning is not cosmetic here.
- **The link check runs on the built book** (`docs.yml`'s own job), and this
  unit adds a relative link into `changelog/`. **Verify it resolves in the
  rendered HTML**, not only in the Markdown — ask the renderer, not the
  source. Note that `docs/README.md` records which repository files are
  deliberately outside the book; if a link into `changelog/` cannot resolve
  from inside it, say so and propose the alternative rather than leaving a
  broken link.
- `docs_scan` and the rest of the `peisear-web --lib` suite.
- The `DEC-007` block, quoted from the runner.

## §6 — what to hand back

One commit. In the review request, state:

1. What you read in the archives for each of the five releases, quoted —
   section present, and its own heading.
2. The rendered check from `§5`: the link resolving in the built HTML.
3. `mdbook build` exit code and warning count, read directly — `cmd; echo $?`,
   never through a pipe.
4. The `DEC-007` block's totals.
5. The exact lines you removed, so the review can confirm *delete, not
   reword*.
6. Anything in this document whose number you re-derived and found different.
