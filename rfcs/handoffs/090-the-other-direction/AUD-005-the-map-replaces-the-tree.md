# `AUD-005` — The map replaces the tree

**Round 2. Write the map, then delete the tree — in that order, in one
commit.** `docs/architecture/workspace-layout.md`. Rows **7, 41**.

## Read this before you touch the file

**This is not a deletion, and delivering it as one reddens the build.**

`docs_scan` rule 1 runs `mentions_crate` over every `crates/*/` directory
against **three** documents, and `workspace-layout.md` is one of them.
Four of the seven crates — `peisear-i18n`, `peisear-core`,
`peisear-auth`, `peisear-notify` — are named **nowhere in that file
except inside the tree**. Only `peisear-storage` and `peisear-web`
survive, in `## Asset resolution`, and the facade matches on the bare
string. Delete lines 7–120 and rule 1 reports **four** violations.

Rule 1b is the same shape in reverse. Its `None` arm **pushes a
violation**, so line 3's *"peisear is a Cargo workspace containing seven
published crates"* is load-bearing: the sentence must survive, with a
number that matches `ls -1d crates/*/`.

And `## Asset resolution`, which this unit keeps, reads *"all eight under
`crates/peisear-web/static/`, **above**"*. Cut the tree and *above* points
at nothing.

So the sequence is: **write the crate-level map first, verify rule 1 and
1b still pass, then delete the tree, then fix the cross-reference.** One
commit, but that order inside it.

## Why the tree goes

It cannot be kept true and it claims to be. Measured 2026-12-29:

- **6 of 21** tracked top-level entries absent — `rfcs/`, `style/`,
  `browser-checks/`, `rust-toolchain.toml`, `.dockerignore`, `.vscode/`.
- `docs/specification/` absent from its own `docs/` subtree — the largest
  part of the documentation.
- Three migration directories shown as one `0001_initial.sql`.
- `peisear-storage` at **5 of 25** source files, described as *"sqlx +
  core only"* (it depends on `peisear-i18n`) with *"Pool alias
  (SqlitePool today)"* (there are three).
- `peisear-web`'s handlers at **4 of 16**, and the **21 `*_scan`
  modules** absent entirely.
- `peisear-core` as `lib.rs` alone with *"Deps: serde, chrono, thiserror
  only"* — **row 7**.

The two prose sections below the tree have stayed **exactly true** the
whole time, because they state **rules**: `## Module style` (no `mod.rs`,
so the file names are the module graph) and `## Asset resolution`
(migrations and static files embedded at compile time, the `include_dir!`
constraint, and why `static/` sits inside the crate). Rules do not rot
when a file is added. The tree states **contents**, and `ls` states
contents better and is never wrong.

Keep the `static/` enumeration's substance somewhere, though: those eight
files are the one part of the tree that is **correct**, and
`## Asset resolution` depends on the count.

## The three promises that come out with it

Three documents promise the page is exhaustive. All three change in this
commit, or the tree is gone and the promise is not:

- `docs/README.md:25-26` — *"every file, every directory, why it's there"*
- `docs/architecture/README.md:6-7` — *"every file in the tree and why
  it's there"*
- `docs/architecture/overview.md:74` — *"the file tree"* — **row 41**

Coordinate `docs/README.md:25-26` with `AUD-007`, which rewrites that
file. Whichever unit lands second must not reintroduce the promise.

## Acceptance criteria

1. The document names **all seven** crates, and `cargo test -p peisear-web
   --lib` is green — specifically rule 1 (four crates at risk) and rule 1b
   (the count sentence). Run it after the last edit and read the real exit
   code.
2. Line 3's count equals `ls -1d crates/*/ | wc -l`.
3. `## Module style` and `## Asset resolution` survive, and no sentence in
   either refers to content that is no longer in the file — search the
   file for *above*, *below* and *the tree* and check each hit.
4. The eight `static/` files remain discoverable from the document, and
   `## Asset resolution`'s *"all eight"* matches
   `ls -1 crates/peisear-web/static/ | wc -l`.
5. None of the three promises of exhaustiveness survives anywhere.
6. The map does **not** repeat row 7's wrong dependency list; take
   `peisear-core`'s dependencies from its `Cargo.toml`.
7. `mdbook-linkcheck2` green — `docs.yml`'s pinned versions. Any relative
   link you remove or add is gated there, and a link to a page not in
   `SUMMARY.md` fails the build.

## Out of scope

Generating the tree from the filesystem. A generator plus a gate is a
continuous maintenance cost bought to keep a page that `ls` already
serves better; the owner's standing preference is against exactly that
trade. If you disagree, report it — do not build it.

Renaming `docs/src/`. `book.toml` records why it must stay: the root
`README.md` points at it with an absolute URL pinned to `main`.
