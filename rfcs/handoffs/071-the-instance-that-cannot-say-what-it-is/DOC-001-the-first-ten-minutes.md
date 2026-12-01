# DOC-001 — the first ten minutes

**Series**: [`071`](./README.md). **Governing RFC**:
[`026`](../../accepted/026-the-instance-that-cannot-say-what-it-is.md) `§5`,
with the measurements in `§1` and what is already good in `§2`.
**Status**: open, not started.

---

## §0 — read this first

**The guides are mostly good, and this unit is the measured remainder, not a
verdict on them.** `RFC 026` `§2` lists what works and why — `README.md`'s
*"Nothing to install first"*, a 17-line `getting-started/README.md`,
`configuration.md`'s *"You don't have to write this file yourself"*,
`build-from-source.md` having withdrawn its own bad advice and said so, a
screenshot per step in `first-run.md`, and `install.md` saying in bold that
only Option C reaches PostgreSQL. **Do not rewrite any of that**, and do not
treat the five items below as licence to restructure the newcomer path.

Five repairs. Each is small. The whole unit is one commit.

## §1 — `first-run.md` loses its opening and its `## Launch` section

**The defect.** All three install options send the reader to that page
(`getting-started/README.md:10`, `install.md:124`, `docs/README.md:16`). It
opens *"With Rust installed"* — linking `build-from-source.md` — and
continues *"a working peisear instance is one command away"*, then a
`## Launch` section whose only commands are `cargo run --release -p peisear`
*"from the workspace root"* and the bare `cargo run --release` shorthand.
**Options A and B have no `cargo`, no workspace root, and a server already
running.** `docs/README.md:16` even describes the page as *build, launch,
register*.

**It is also duplicated.** `build-from-source.md:56` *"Get the code and run
it"* already carries the clone, `cp .env.example .env`, the same
`cargo run --release -p peisear`, the same resulting URL, **and** the note
that skipping the `.env` copy reaches the first-run wizard with *"the same
two questions"*.

**What to do.** Delete `first-run.md`'s lines from *"With Rust installed"*
through the end of the `## Launch` section, and open the page where the
reader actually is: **you have a server running at
`http://localhost:3000` — whichever way you started it — and here is what to
do in it.** Keep the page's existing `## The first-run questions` section as
the next thing, and point anyone who wants the build-from-a-checkout path at
`build-from-source.md`.

**One sentence moves rather than being deleted.** The build expectation —
*"the full dependency graph (Leptos plus axum plus sqlx is roughly 300
crates); expect ~10 minutes on a cold cache"*, with its *"subsequent runs are
fast, not instant"* qualification — is **true, useful, and absent from
`build-from-source.md`**. Move it there, into that file's own run section, so
the person who will actually wait those ten minutes is told.

**Keep the "no `.env` to create first" promise somewhere on the page.** It is
good and it is true for the terminal paths; `§2` is where its precision gets
fixed.

## §2 — `install.md`'s Option A gains the two first-run questions

**The defect.** `README.md` documents `./peisear` as *"asks two quick
questions on first run (enter twice for the defaults)"*. `install.md`'s
Option A shows the archive, the `tar xzf`, `./peisear` and the URL — and
nothing about the prompts. Its *What you'll see* says the server *"starts
with no configuration required"* and never mentions them. **The deeper guide
omits the newcomer's very first interaction with the product.**

**The number is two, and it is measured, not copied.**
`wizard::run_wizard` resolves exactly two prompt answers: the database path
(default `data/app.db`) and the bind address (default `127.0.0.1:3000`).
*`RFC 020` specified five; implementation narrowed it to two. Anyone writing
this sentence from the RFC rather than from the product would write the wrong
number — which is why this paragraph exists.*

**The qualification is what makes it true, and it is the part to get right.**
The wizard runs **only** when a human can answer and no configuration
exists (`should_run_wizard` = `can_prompt && !configuration_exists`;
`can_prompt` needs a terminal and the foreground). So:

- **Option A** (archive, run in a terminal): the two questions appear.
- **Option C** (`cargo install`, run in a terminal): the same.
- **Option B** (`docker run`): **never**. The container's stdin is not a
  terminal and the image sets `BIND_ADDR`, so the wizard is skipped by
  design — `RFC 020`'s own rule.

**So do not put the prompts in *What you'll see* as though they were
universal.** Put them in Option A (and Option C, if one line serves both),
and leave *What you'll see* describing what every path shares. A promise of
prompts to a container operator would be a new defect of exactly the kind
this unit is closing.

## §3 — four bare internal references become prose or links

None of these is a link and none is resolvable by someone who has read
nothing:

| where | reference | what to do |
|---|---|---|
| `install.md:66` | `RFC 018` | drop the identifier; say what is true — the backend is proven against a real PostgreSQL server in CI — and link [Scaling](../../../docs/operations/scaling.md) for the rest |
| `install.md:85` | `§10.48`, `SUP-001` | drop both identifiers; the sentence's point is that the command produces a binary carrying PostgreSQL's driver alone, which is sayable without either |
| `configuration.md:58` | `RFC 017` §4 | the generated-key behaviour is already described in that cell; the identifier adds nothing a reader can use. Drop it, or link `docs/security/hardening.md`, which documents the mechanism for readers |

**The paths in that table are relative to this handoff; use the correct
relative paths from the file you are editing.**

**⚠ `configuration.md:58` is inside a Markdown table cell.** An unescaped
`|` ends a cell **even inside a code span** — `\|` is required. This project
shipped a torn table cell for three releases, so check the **rendered**
output, not the source (`mdbook build` locally, or the `Docs` workflow).

**Keep every internal identifier that earns its place.** This is not a rule
against citations — `scaling.md` and the specification are full of them for
readers who want them. It is about four of them sitting in the two pages a
person reads before they have any idea what `SUP-001` could be.

## §4 — the PostgreSQL section moves below *What you'll see*

Today a reader on the happy path scrolls past `--no-default-features`,
additive Cargo features and a register citation to reach the screenshot of
success. Move `## Running against PostgreSQL instead` to **after**
`## What you'll see` and before `## Next`.

**Move it; do not rewrite it.** Two sentences in that section were repaired
on 2026-11-30 (the build is *refused rather than produced*; the integration
binary count is **35**) and both are correct as they stand.

## §5 — one new sentence: the choice commits the data

**This is the one piece of new scope in the series**, proposed after the
row's re-authorization and **authorized by the owner's acceptance of
`RFC 026`** (`§5` item 5, `§9` item 3).

The choice a newcomer makes in minute one — Option A, B or C — **commits that
installation's data to SQLite**, because the PostgreSQL feature is *"a second
backend to start fresh with, not a converter"*, and **`peisear migrate` does
not exist** (`scaling.md:145`, which is where that is stated today — an
operations page a newcomer has not read).

`install.md` already tells a reader **which** option reaches PostgreSQL. It
does not tell them the choice cannot be undone with their data in hand. Say
so, once, where the choice is made — at the top of the PostgreSQL section is
the natural home, since that is the only place the question arises.

**Tone matters here more than anywhere else in this unit.** This is not a
warning sticker and PostgreSQL is not the recommended path: the overwhelming
majority of self-hosters should take the default and never think about it
again (`scaling.md`'s own *"If you're comfortably inside that envelope, stop
reading. The right scaling work is the work you don't do."*). One plain
sentence, no bold, no caution admonition. Propose the wording; the architect
reviews it.

**Do not propose a converter, a migration path, or an issue template asking
for one.** `RFC 026` `§7` names `peisear migrate` as the thing that would
answer the harm and **deliberately does not propose it** — `scaling.md`'s own
trigger for it is operator feedback this project has not received.

## §6 — what is deliberately not in this unit

- **No restructuring** of the getting-started tree, no new page, no page
  renamed, no heading hierarchy changed beyond the one move in `§4`.
- **No new screenshots.**
- **Nothing about `--version` or `--help`** — that is `VER-001`, and it edits
  `upgrade-runbook.md` only. Two units, no shared file.
- **No second artefact set, no container tag, no runtime backend selection.**
  `RFC 026` `§6` decided this and the owner confirmed it by accepting.
- **No change to the two dated mentions of "34 integration binaries" in
  series `058`'s handoffs.** They are dated records and stay dated, the same
  way `0.53.0`'s own 33→34 sweep left its snapshots alone.

## §7 — the gates this unit must pass

- **`cargo test -p peisear-web --lib docs_scan`** — `docs_scan` reads `docs/`
  and has rules about the quick-start commands matching `install.md`'s own
  paths (rule 9) and about counts in `docs/README.md` (rule 1b). **Both are
  live rules over files you are editing.** Run it after every edit, not once
  at the end.
- **`cargo test -p peisear-web --lib spec_scan`** — every `§10.N` citation in
  `docs/` must resolve to a real heading. If you remove the `§10.48` citation
  you remove a reference, which is fine; if you add one, it must exist.
- **The `Docs` workflow / `mdbook build` with link checking** — the `§3`
  changes touch links, and `§4` moves a section other pages may link to by
  anchor. **Check for inbound anchor links to `#running-against-postgresql-instead`
  before moving it**, and quote what you found either way.
- **`cargo fmt --check`** — no Rust changes here, but the block runs anyway.

## §8 — escalate rather than decide

- If an inbound link anchors into the section `§4` moves, say so and stop —
  moving it may require updating the linking page, which is a different
  file's content and may not be yours.
- If `docs_scan` goes red on an edit you believe is correct, that is a
  finding about the rule or about the edit, and the architect wants to see it
  before either is changed. **Do not relax a scan rule to make a
  documentation edit pass.**
- If `§5`'s sentence cannot be written in one plain sentence without
  overstating the consequence, propose two candidate wordings rather than
  choosing the stronger one.
