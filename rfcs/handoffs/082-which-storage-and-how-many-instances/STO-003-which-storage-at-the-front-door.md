# `STO-003` — Which storage, at the front door

**Governing RFC**: [`rfcs/accepted/038-which-storage-and-how-many-instances.md`](../../accepted/038-which-storage-and-how-many-instances.md)
— **`§3` is this unit**, `§5` is why it comes last, `§7` bounds it.
**Series**: [`082`](README.md). **Depends on `STO-002`.**

## §1 — What the owner observed, measured

`README.md` leads with *"One Rust binary, one SQLite file, no Node toolchain,
no external services"* (`:30`), and its first reason to use peisear is
*"**You own your data.** One SQLite file … No database server to operate"*
(`:43`). PostgreSQL and MariaDB appear once as a link (`:86`), and then at
`:147–162` **inside a block the README introduces as *"about the shape of the
code rather than the product"*** — where they are evidence that the crate
boundaries are clean.

**So a visitor evaluating peisear for a team service reads a SQLite product
with good internals, not a tracker with three storage backends.** The
substance exists in `scaling.md` and `install.md`; what is missing is any
sign at the front door that a decision exists.

## §2 — What to add

A short **Which storage?** section after the Quick Start. The architect's
draft, which you may improve — **say so if you do**:

> peisear runs on **SQLite**, **PostgreSQL** or **MariaDB** — one choice,
> made when you build or install, not something you switch later.
>
> - **SQLite (the default).** One file, no server to operate, `cp` to back
>   up. Right for a team on one machine. Every published binary, the
>   container image, and `cargo install peisear` are this.
> - **PostgreSQL or MariaDB.** Right when the database is already someone's
>   job: managed backups, point-in-time recovery, replication, or a database
>   your organisation already runs. Installed with `cargo install peisear
>   --no-default-features --features postgres` (or `mariadb`) — **the
>   prebuilt downloads do not contain them** — and both are proven against a
>   real server in CI.
>
> [Scaling] is the longer answer, including the signs that SQLite has stopped
> being enough.

## §3 — Three things to get exactly right

1. **The headline stays.** *"One Rust binary, one SQLite file"* is true of
   the default and is the product's character. This adds the choice beneath
   it; it does not dilute it, and `RFC 038 §7` forbids marketing PostgreSQL
   over SQLite.
2. **The published-artefact caveat is load-bearing.** Every archive, the
   container image, and a bare `cargo install peisear` are **SQLite only**.
   A reader who downloads a binary and tries to point it at PostgreSQL finds
   a compile-time feature, not a configuration switch — `install.md` says so
   and the README must not contradict it. **Verify it is still true** before
   you write it; do not inherit it from this handoff.
3. **Links follow the README's own convention.** It uses absolute
   `https://github.com/nabbisen/peisear/blob/main/…` URLs, not relative
   paths — a relative link in `README.md` renders on GitHub but not on
   crates.io, where this file is also the crate's front page.

**And the multi-instance sentence may not appear here at all** unless
`STO-002`'s answer supports it. If a reader needs that answer, the link to
`STO-002`'s owning page is how they get it.

## §4 — Proof

1. **The rendered page, not the markdown.** Check the section renders on
   GitHub's own view — a list inside a section, with the code spans intact.
   Say what you opened.
2. **Every link resolves**, including from the crates.io rendering's point of
   view (absolute URLs).
3. `cargo test -p peisear-web --lib` and `mdbook build docs/`.
4. **Count the README's claims about storage before and after**, and confirm
   none of the pre-existing ones became false by the addition.

## §5 — Bounds

- **No code change.**
- **No change to `install.md` or `scaling.md`** — `STO-002` owns the
  operations pages this round.
- **No new feature flag, no change to what the published artefacts build.**
  The caveat describes today's reality; changing that reality is a release
  decision and the owner's.

---

## §6 — Two things that changed while you were in `STO-002`

**`STO-002` is closed, so the page you link to exists.**
`docs/operations/background-jobs.md#multiple-peisear-instances` is now the
one owning answer to the multi-instance question, and `scaling.md` redirects
to it from two places. **If the README's new section needs to gesture at
"how many instances", it links there and says nothing itself.**

**And the README matters more than when this unit was written.** The
published documentation site has not deployed since 2026-11-18 — 27 days,
measured in `ISSUE-008`, and not this series' to fix. `README.md` is read
from `main` and from crates.io. **`main` is current by construction;
crates.io is not** — `crates/peisear/Cargo.toml:4` sets `readme =
"../../README.md"`, so the root README is the crate's front page there,
rendered from the **last published version**. **Corrected 2026-12-15**: an
earlier draft of this paragraph called both current, which is wrong about
crates.io and was the architect's error, not this unit's. That is not a
reason to widen this unit; it is a reason to get its three details in `§3`
exactly right, and to re-verify the published-artefact caveat rather than
inherit it, as `§3.2` already says.
