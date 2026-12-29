# `AUD-007` — The index that cannot drift

**Round 2. Make `docs/README.md` exhaustive. `AUD-010` then makes it stay
that way.** Rows **16, 17, 40, 43**.

## Subject, and what this unit is *not*

`docs/README.md` is the book's introduction and, on GitHub, the landing
page for `docs/`. It is a **task-oriented** index: a *"You're running
peisear in production (or trying to)"* sentence per section, and a purpose
gloss per link telling a reader **which** page answers their question.

An earlier proposal was to replace the page lists with one link per
section. **That was withdrawn.** It would have deleted eighteen glosses —
the page's whole reason to exist — to repair six missing links, and
`docs/README.md:27-28` carries the sentence `docs_scan` rule 1b parses,
*"why there are **seven crates and what belongs in each**"*, which sits
inside the Architecture page list. Delete the lists and rule 1b takes its
`None` arm.

**The glosses are the deliverable. Add the missing pages; keep the
shape.**

## What is wrong

**Rows 16 and 17 — the index is incomplete.** Measured 2026-12-29: of
**24 content pages** (31 `.md` under `docs/`, less this file and six
section overviews), `docs/README.md` links **18**. The six absent:

- `operations/observability.md`
- `operations/upgrade-runbook.md`
- `operations/scaling.md`
- `operations/background-jobs.md`
- `operations/data-retention.md`
- `development/migrations.md`

**Five of the six are operations pages** — the same section and the same
bias as `AUD-002`. `docs/SUMMARY.md` lists all 31, and
`operations/README.md` lists all eight operations pages in Day-one /
Day-two order; this is the surface that drifted.

**Row 40 — `:41`** glosses `backup.md` as *"SQLite online backup and cold
copy"*, of the document whose own first paragraph names three backends.
It is the second copy of `AUD-002`'s row 14, in the navigation itself.

**Row 43 — `docs/book.toml:44-45`** says `docs/specification/history/` is
deliberately excluded *"per its own section of `docs/README.md`"*. The
word *history* occurs **0 times** in `docs/README.md`. The section that
explains the exclusion is **`docs/specification/README.md:15`**. Repoint
the comment. It is a false citation inside the configuration of the gate
itself — the fourth instance of this series' pattern, and the most
pointed one.

## What to add, beyond the six

- **`rfcs/` in *Elsewhere in the repo*.** Under the owner's decision of
  2026-11-11 (`d492319`), `rfcs/` holds **design records for the
  product**, which are legitimately a reader's business — as distinct from
  the maintainers' working process, which stays out of contributor-facing
  documents. Nothing in the book currently points at `rfcs/`.
- **Then `:98`'s count.** That line reads *"These six are repository
  files"*, one line below the list it counts. Adding `rfcs/` makes it
  seven. Do not leave an uncited count behind in the commit that creates
  it.

## One thing to resolve rather than assume

`docs/architecture/README.md:3` says *"The shape of peisear, in **four**
documents"* and lists four. `docs/README.md`'s Architecture section lists
**five** (the four plus `static-js-verification.md`) and `SUMMARY.md`'s
Architecture section lists **six** (adding the section README). The four
is defensible — the `architecture/` **directory** does hold four content
pages — but three nav surfaces give three numbers for one section.

**This is not stated here as a defect.** Decide it, make the three
consistent or deliberately different, and say which you chose and why.

## Acceptance criteria

1. All **24** content pages under `docs/` are linked from
   `docs/README.md`, each with a gloss in the style of the existing
   eighteen. Derive the 24 with a command and name it.
2. The sentence *"seven crates and what belongs in each"* survives
   somewhere in the file — rule 1b searches the whole document, so it need
   not stay in a list, but it must exist with the right number.
3. Row 40's gloss names three backends, or names none.
4. `book.toml:44-45` cites `docs/specification/README.md:15`.
5. `rfcs/` is in *Elsewhere in the repo* and `:98`'s count matches the
   list.
6. `cargo test -p peisear-web --lib` green — rule 1b reads this file.
7. `mdbook-linkcheck2` green. **Every link you add is gated**: a relative
   link to a `.md` not listed in `SUMMARY.md` fails the build, which is
   also a free check that `SUMMARY.md` really is complete.

## Out of scope

`SUMMARY.md` — measured complete, 31 of 31, and correct in all seven
sections. Do not restructure it. Its completeness is enforced by nothing,
which is `AUD-010`'s subject, not this unit's.

A process section in `.github/CONTRIBUTING.md`. The owner settled that on
2026-11-11: *"the development workflow of the owner, the architect and the
dev team must stay distinct from the workflow of the public as an open
source project."* `CONTRIBUTING.md` is **not** in series `090` at all.
