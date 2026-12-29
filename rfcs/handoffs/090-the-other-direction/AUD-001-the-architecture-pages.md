# `AUD-001` — The architecture pages

**Round 1. Nine corrections across three documents.** Series `090`'s
README carries the measurements; re-derive each at source before editing.

## Subject

`docs/architecture/overview.md`, `crate-boundaries.md` and `leptos-ssr.md`
describe a product that has moved on. Rows **1–6, 8, 9, 10**.

`workspace-layout.md` is **not** in this unit. Its row 7 and its three
promises of exhaustiveness belong to `AUD-005`, which replaces the
document's body; correcting a line this series is about to delete would be
work done twice.

## What is wrong

**`overview.md` — six rows.** Two of them contradict the **normative**
specification, not merely the code:

- `:14` calls storage `sqlx` + SQLite. There are **three** backends:
  `default = ["sqlite"]`, `postgres`, `mariadb`, with **three dialect
  bodies and three migration directories**.
- `:16` says styling comes from a CDN. Vendored into `static/` since
  `0.32.0`; `components/layout.rs:68-70` serves `/static/daisyui.min.css`,
  `/static/app.css`, `/static/tailwind.css`, and **no CDN URL appears in
  any crate** except three scan modules' own prose.
- `:29` names four handler files. There are **16** under `handlers/`.
- `:50-51` gives binary + `data/app.db` as the artifact — true of SQLite
  alone.
- `:60-63` says there is no organisation or team concept yet.
  `storage/teams.rs` exists and `app.rs:79-80` routes `/teams` and
  `/teams/new`; Teams shipped `0.14.0`–`0.16.0`.
- `:64-65` says peisear is not an API server and has one JSON endpoint.
  There are **six**: four under `/api/` (search, burnout, capacity,
  notifications) plus two in `issues.rs` (board status `:1280`, schedule
  change `:1554`). And `requirements.md §4.15` is a whole `FR-API`
  section whose `FR-API-001` is **`Implemented` `P1`**. This row
  contradicts a normative requirement — correct the document, and if you
  conclude the requirement is the wrong one, that is a finding for the
  architect, not an edit.

**`crate-boundaries.md` — two rows, and the document already disagrees
with itself.** `:131` says `peisear-web` depends on *"all four above"*
while five are described above it, and its own `:154-157` says five.
`:201` says *"the existing five"* where there are six implementation
crates.

**`leptos-ssr.md:39-41` — one row, wrong on three counts.** It says the
only hand-written JavaScript is `board.js`, roughly 2 KB, loaded on the
board view. Measured: **five `.js` files, 72,806 bytes in total**,
`board.js` alone **12,802**, and `search.js` is loaded on **every page**
via `components/layout.rs`.

## Acceptance criteria

1. Rows 1–6, 8, 9 and 10 each read true against the tree, and the unit's
   report states the command or file that proves each.
2. `cargo test -p peisear-web --lib` is green — rule 1 and rule 1b both
   read `crate-boundaries.md`'s crate set **and its two cardinality
   phrases**, so an edit to `:131` or `:201` can redden them. Run the gate
   after the last edit, and read the real exit code, not a pipeline's.
3. The crate counts you write match `ls -1d crates/*/` — **seven**
   directories, six implementation crates plus the facade — not a figure
   carried from this document.
4. No row is corrected without the source being opened. Say which you
   opened.

## Review outcome — accepted 2026-12-29

**Accepted.** All nine corrections verified independently at source by the
architect: 16 handler files, four read-only `/api/` routes, `FR-API-001`
exact at `requirements.md:1846-1850`, and five JS files summing to
**72,806 bytes** with every per-file count matching. Row 8 was checked
hardest, because *"all four above"* → *"all five above"* could have swapped
one false claim for another: `peisear-web/Cargo.toml` really does depend on
all five, and exactly five `### peisear-*` headings precede `:129`.

**Three things it did better than this handoff asked**, recorded rather
than left in the diff: row 5 separated *tenancy* from *grouping*, keeping
*"Not a multi-tenant SaaS"* true instead of deleting the bullet; row 4 made
the artifact bullet backend-conditional; row 6 hedged to *"Not primarily an
API server"* rather than removing a true-in-spirit statement.

**Its blocking finding was right and the fault was the architect's.** Series
`090` had no governing RFC, so entry criterion 1 failed. Resolved by
`RFC 049`, accepted 2026-12-29; `cargo test -p peisear-web --lib` now reads
**327 passed, 0 failed**. **Commit this unit.**

**One wording fix to fold into that commit**: in `overview.md`'s *"Not
primarily an API server"* bullet, the `FR-API-001` citation sits where it
can be read as covering `/api/search` too. It covers only burnout, capacity
and notifications. Move or narrow the citation; the fact is right.

## Out of scope

The requirements register. `FR-API-001`'s status is a fact this unit
cites, not one it changes. `workspace-layout.md`, per above.
