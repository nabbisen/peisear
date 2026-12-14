# RFC 038: Which storage, and how many instances

**Status**: **Accepted** 2026-12-14 by the owner — *"Accepted."* — on the
document as proposed the same day, unamended. *Proposed 2026-12-14 by the
architect, from his own observation that `README.md` assumes SQLite while
some readers need an RDBMS for a full-fledged service.*
*Its acceptance authorizes the rule in `§3`, the single-owner rule in `§4`,
the ordering in `§5`, and the refusals in `§7`. It authorizes no requirement
and no code change.*
*Implemented by series [`082`](../handoffs/082-which-storage-and-how-many-instances/README.md).*
*Release-cycle entry criterion 1 for `0.81.0`, now **met**, whose **first
leg** the owner authorized 2026-12-14 on the shape this document carries.
**Accepting it was not the cut** (exit criterion 7).*

## Summary

**Two decisions, and the second is the one with a person's inbox behind it.**

1. **A reader is told, at the front door, that there is a storage choice** —
   and told which backend is theirs, with the honest caveat that every
   published artefact is SQLite-only.
2. **The multi-instance question has exactly one owning page, and its answer
   is measured before it is written.** Today two pages point at each other
   and neither answers; the behaviour they are pointing at has never been
   measured.

## 1 — What is true today, measured 2026-12-14

**The framing.** `README.md` leads with *"One Rust binary, one SQLite file,
no Node toolchain, no external services"* (`:30`), and its first reason to
use peisear is *"**You own your data.** One SQLite file … No database server
to operate"* (`:43`). PostgreSQL and MariaDB appear once as a link (`:86`),
and then at `:147–162` **inside a block the README itself introduces as
*"about the shape of the code rather than the product"*** — where they are
evidence that a new backend *"has a well-bounded place to land."*

**The substance is not missing.** `docs/operations/scaling.md` has *"When
SQLite is enough"* and *"When SQLite isn't enough"*;
`docs/getting-started/install.md` has full *"Running against PostgreSQL
instead"* and *"Running against MariaDB instead"* sections, each stating that
only `cargo install --no-default-features --features …` reaches them.
**What is missing is any sign at the front door that a decision exists.**

**The loop.** `scaling.md`'s *"When SQLite isn't enough"* opens with
*"Multiple peisear instances would be useful (HA deployment, blue/green
upgrades), but they can't share a SQLite file reliably"* and calls that
*"the PostgreSQL line."* `background-jobs.md`'s *"Multiple peisear
instances"* answers *"Today peisear is a single-process deployment … each
instance will run its own snapshot loop independently … The intended
deployment is one process per database file; PostgreSQL multi-instance is a
[scaling](scaling.md) topic."* **The reader is returned to the page that
sent them, and neither page says whether it works.**

**What a second instance would do, as far as the code says.**

- `jobs::spawn_all` (`crates/peisear-web/src/jobs.rs:71`) spawns **two**
  in-process loops per process — `dispatch_loop` and `snapshot_loop` — and
  the snapshot loop feeds the dispatcher over an in-process `mpsc` channel.
- `snapshot_loop` does not merely write rows: it **detects edges**
  (`jobs.rs:238–266`), comparing the prior snapshot against freshly computed
  state, and submits burnout overload/stalled events as notification
  candidates.
- The `notifications` table has **no `UNIQUE` constraint**
  (`0010_notifications.sql`: one `CREATE TABLE`, two non-unique indexes), so
  nothing in the schema would collapse a duplicate row.
- **Therefore whether two instances send one notification or two turns on a
  read-then-write race** between their snapshot loops: both may read the same
  prior row and both detect the same edge. **Nobody has measured it.**

`background-jobs.md` names the consequence it knows — duplicate snapshot
rows, *"the database grows faster than necessary"* — and does not mention
notifications at all.

## 2 — Why this is a design question

**A duplicate snapshot row is disk. A duplicate email is somebody's inbox**,
and this product's whole posture is that it tells a person about their own
overload *gently and once*. Documentation that invites a deployment whose
notification behaviour nobody has measured is the second axis — *not to be
confused or misunderstand* — failing at the point where it costs most.

## 3 — The decision: storage selection is a product question, answered at the
front door

`README.md` gains a short **Which storage?** section: the three backends, one
line each on who they are for, and the statement that **every published
archive, the container image, and a bare `cargo install peisear` are SQLite
only.** It links onward to `scaling.md` for the long answer.

**It may not claim that an RDBMS lets you run several instances** until `§5`
has measured what that does. Nothing in this RFC permits that sentence.

**The headline stays.** *"One Rust binary, one SQLite file"* is true of the
default and is the product's character; this adds the choice beneath it
rather than diluting it.

## 4 — The decision: one owning page

**The multi-instance question gets exactly one owning page, and every other
page links to it.** Which page is an editorial detail for the unit; **that
only one page answers it is the rule.** A reader who asks *"can I run two?"*
must reach an answer in one hop, not a cycle.

## 5 — Ordering: the measurement precedes the sentence

**First** measure what a second instance against one database actually
duplicates — snapshot rows only, or notification rows, or emails where SMTP
is configured. The deliverable is the answer; **an uncomfortable answer is as
complete as a reassuring one.**

**Then** write `§4`'s single answer, and `§3`'s README section.

`§3` does not technically depend on the measurement, and this RFC still
forbids splitting them: a README that newly points readers toward PostgreSQL,
published while the multi-instance question is unanswered, sends more people
at the one thing the documentation cannot answer.

## 6 — No requirement, no code change

**None proposed.** If the measurement in `§5` shows a second instance
duplicates notifications or emails, **that is a product finding and it comes
back to the architect** — it is not this leg's to fix, and it may deserve a
requirement of its own. This RFC decides what the documentation says and in
what order it is allowed to say it.

## 7 — What this does not do

- **No change to any backend's code, defaults, or feature flags.**
- **No new CI job.**
- **No claim that multi-instance is supported**, and no claim that it is
  not. The documentation will say what is measured.
- **No marketing of PostgreSQL over SQLite.** SQLite remains the default and
  the right answer for most readers; this is about a reader being able to
  tell which one they are.
- **It does not touch `install.md`'s or `scaling.md`'s existing substance**
  beyond the single-owner rule in `§4`.

## 8 — Bounds

- `§1`'s line numbers and quotations are one reading each, 2026-12-14.
- **The race in `§1` is read from code, not observed.** It is a hypothesis
  about a mechanism, exactly the kind this project has twice found to be
  wrong when measured — `§5` exists because of that, and a unit that assumes
  the race is real rather than measuring it has made the same mistake in the
  other direction.
- No deployment of two instances has been attempted by the architect. The
  measurement's method is the unit's to design and report.
