# `DOC-008` — the front door tells the truth

**Series**: [`073`](./README.md). **Governing RFC**:
[`028`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md)
`§1.4`. **Unit**: 1 of 3. **One commit.**
**Independent of `SUP-005` and `MDB-001`, and ships regardless of either.**

## §1 — the defect, measured

`README.md` lines 144–155 carry this, inside the *One workspace, seven thin
crates* block:

> A PostgreSQL backend now has real code behind it, selectable at build time
> (`--features postgres`) and proven against a real server in CI — **not yet a
> supported configuration**, and not reachable from any published archive,
> container image, or `cargo install peisear`, which all still build SQLite
> only; see [ROADMAP.md](…#postgresql-backend) for what shipped, what didn't,
> and what it actually required…

**The bolded clause is false, and has been for 15 minor versions.**

- `git log -S` places that paragraph at **`0.56.0`** — commit `4f65dea`,
  2026-10-22 — when it was **true**.
- **`NFR-CMP-007`** (*Persistent state on the PostgreSQL backend*) was added
  at **`0.59.0`** and its governing status line reads **`Implemented`**.
  `RFC 021` — accepted 2026-10-29 with `0.59.0`, under the owner's recorded
  direction *"make PostgreSQL real"* — is where the word *supported* is
  **defined** for this project.
- **`docs/operations/scaling.md:106` states the opposite in the same
  repository**: *"**Running peisear on PostgreSQL is a supported configuration
  as of `0.59.0`**" (`RFC 021`)*.
- Counted from `CHANGELOG.md` and its `changelog/` archives: **16** recorded
  minor numbers from 59 through 74, no gaps — **15 minor versions shipped after
  the claim stopped being true**.

**The harm is not hypothetical.** On 2026-12-03 the owner asked whether
peisear supports only SQLite. **He was reading this paragraph.** Anyone
evaluating peisear for a team reads the same file first.

**The rest of the sentence is TRUE and must stay true.** Re-measured
2026-12-03: `release.yml:138` builds `cargo build --release -p peisear` and
`infra/docker/Dockerfile:21` builds `cargo build --release -p peisear` — both
at **default features**, so the five archives and the container image are
SQLite only, and bare `cargo install peisear` is too. **The problem is that a
reader cannot separate the true half from the false one.**

## §2 — what to change

**One paragraph, and the mechanism is *point, do not repeat*.**

`ROADMAP.md`'s `### PostgreSQL backend` section says of itself:

> This is now the single place that assessment is stated; `README.md` and
> `docs/operations/scaling.md` each carry one sentence pointing here rather
> than repeating it.

**`README.md` breaks that convention by repeating a status**, and then failed
to maintain the copy. So:

1. **Remove the support-status assertion from `README.md` entirely.** Do not
   replace *"not yet a supported configuration"* with *"a supported
   configuration"* — that is the same defect with the opposite value, and it
   will go stale the next time the status moves.
2. **Keep the two facts that are this document's own**: PostgreSQL is
   selectable at build time with `--features postgres`, and **the published
   archives, the container image and bare `cargo install peisear` are SQLite
   only**. State the second plainly; it is the thing a reader actually needs
   from the front door.
3. **Point at the one place that states the status** — `install.md`'s own
   *"Running against PostgreSQL instead"* for how to get it, and keep the
   existing `ROADMAP.md#postgresql-backend` link for the assessment.
4. **`RFC 019`'s stated-once rule governs the wording**: a thing is stated
   once, in the document that governs it. The status is the register's;
   reachability is the front door's.

## §3 — the sweep

**Every non-historical document, checked for support-status assertions.** The
architect found this one by reading; the unit's job is to establish there are
no others.

- **In scope**: `README.md`, everything under `docs/` **except**
  `docs/specification/history/`, `.github/CONTRIBUTING.md`, and the `rfcs/`
  tree's accepted documents **only where they assert a present-tense status**
  (an RFC recording what was true at its own date is a dated record, not a
  stale claim — leave it).
- **Out of scope and deliberately left dated**: `changelog/` and
  `docs/specification/history/`. This is the same treatment `0.53.0`'s
  33-to-34 sweep and `0.73.0`'s own sweep applied; a released note describes
  its release.
- **Do not touch `docs/specification/requirements.md`.** It carries two lines
  reading *"PostgreSQL is not a supported configuration at 0.56.0"* — both
  **explicitly dated to `0.56.0`** and therefore correct. Leaving them is the
  right call, and the series README's warning about this file applies
  regardless.
- **Report the population you searched and the terms you searched for**, not
  only the hits. A sweep written up as a total when it was a sample is this
  project's most-recorded reporting failure, and this release has two withdrawn
  figures of the architect's for exactly that reason.

## §4 — acceptance

1. `README.md` contains **no** assertion of a configuration's support status,
   and still tells a reader (a) that PostgreSQL is selectable at build time and
   (b) that every published artefact is SQLite only.
2. The claim that archives, image and bare `cargo install` are SQLite only is
   **re-verified against `release.yml` and `infra/docker/Dockerfile` in this
   round**, and the report quotes the lines.
3. The sweep's population and terms are reported, with hits and non-hits.
4. `cargo test -p peisear-web --lib` green — `docs_scan` reads `README.md` for
   the crate set and its count, so a careless edit to that block will fail
   rule 1/1b, which is the behaviour you want.
5. `mdbook build docs` green **with the link check**, since any link you touch
   under `docs/` is inside the book and `docs/` is the book root — full URLs
   are required for anything outside it.
6. **No `.git-exclude/` path in anything you write**; `docs_scan` rule 5
   enforces it.

## §5 — what this unit is not

- **Not the guard.** `SUP-005` is the check that would have caught this, and
  **it must see the red state** — coordinate: either it lands first, or it
  captures the failing run before your commit. Say in your report which
  happened.
- **Not MariaDB.** Do not mention MariaDB anywhere in `README.md` or `docs/`.
  `MDB-001` ships the implementation and the documentation for it is **a later
  release's** (`RFC 028` `§7`). A front door that advertises an engine before
  its conformance leg exists is the defect this very unit is fixing, pointed
  the other way.
- **Not a rewrite of the crate-set block.** The surrounding sentences about
  seven thin crates are accurate; `docs_scan` rule 1 checks them against
  `crates/*/` and they pass.
