# `AUD-004` — The published landing pages

**Round 1. Ten corrections on the highest-visibility documents the project
has.** Rows **25–34**.

## Subject

The six `crates/*/README.md` files are what crates.io renders on each
crate's page, and `crates/peisear/src/lib.rs`'s header is what docs.rs
renders. They are read by more people than `docs/` is, and **nothing in
this project has ever scoped them**: `docs_scan` rule 1 reads the root
`README.md`, not these.

## What is wrong

**`peisear-storage/README.md` — five rows, the worst single document in
this series.**

- `:9-11` offers a choice between a feature flag *"or a
  `peisear-storage-postgres` crate"*. **No such crate has ever existed**,
  and the question was settled at `0.56.0` in favour of the flag. A
  reader on crates.io is being told the backend story is undecided.
- `:14` calls `Pool` *"swap preparation"*. There are **three real
  aliases** — `dialect.rs:201`, `:204`, `:210`, each a
  `pub type Pool = sqlx::{SqlitePool,PgPool,MySqlPool}`.
- `:18-20` lists **five** `StorageError` variants; there are **seven**.
  `Conflict` and `Validation` are absent.
- `:22` names **four** query modules; there are **19** `pub mod`.
- `:23` repeats row 18's `?N` claim — see `AUD-003` for the correct
  narrow statement, and use the same wording here so the two documents
  cannot drift apart again.

**`peisear-core/README.md:11-12`** gives the dependencies as serde,
chrono and thiserror. `Cargo.toml` adds **`peisear-i18n`**. This is the
**third** copy of a list `crate-boundaries.md:37-38` has already had
corrected once — row 7 in `AUD-005` is the second. When you fix it,
check whether a fourth exists.

**`peisear-i18n/README.md:19-21`** says core, notify and web depend on it
and omits **`peisear-storage`**. Measured: **4 of the 5 non-facade
crates** depend on `peisear-i18n`; only `peisear-auth` does not.

**`peisear-notify/README.md:3`** is `[peisear](../../README.md)` — **the
only relative link in any of the six crate READMEs**, and it is dead on
crates.io, which serves the file without its repository. The other five
carry four badges each and this one carries none. Make it an absolute
URL; whether to add the badges is a judgement call — say which you made.

**`crates/peisear/src/lib.rs:6`** says the implementation is *"split
across five sibling crates"*. There are **six**. This is published to
docs.rs and sits **outside** rule 1b's four fixed phrase shapes, which is
why no gate has ever read it.

**`crates/peisear-web/src/spec_scan.rs:79`** cites
`requirement_entries_is_174_on_the_real_tree`. The test is
`requirement_entries_is_182_on_the_real_tree`.

One correction to how the previous round framed this: the citation is not
*"dangling since the entry count passed 174"*. `tests` is `cfg(test)`, so
the path never resolved from a doc comment at **any** count. The defect is
the **number**, and it will drift again at the next population change —
note in your report whether a gate could read it, but do not build one
here.

## Acceptance criteria

1. Rows 25–34 each read true, each verified against the named source:
   `dialect.rs`, `StorageError`'s definition, `ls crates/*/src/*.rs`,
   `grep '^pub mod' crates/peisear-storage/src/lib.rs`, each crate's
   `Cargo.toml`.
2. The `?N` sentence in `peisear-storage/README.md:23` and the one in
   `hardening.md:64-66` say the **same** thing. Coordinate with `AUD-003`
   or land after it.
3. `peisear-notify/README.md` has no relative link.
4. `cargo test -p peisear-web --lib` green; `cargo test -p
   peisear-storage --lib` green. Per `DEC-007`, per crate and per target
   — not `cargo test --workspace`.
5. The counts you write are produced by a command, and the report names
   the command. Not read off this document.

## Out of scope

Republishing to crates.io. These files ship with the next release in the
ordinary way; nothing here is a release action.
