# MDB-002 — the door that does not exist

**Governing RFCs**: [`RFC 021`](../../accepted/021-what-supported-means.md) `§3`
conditions 1, 2 and 4, and
[`RFC 028`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md)
`§7`, which recommends the install path and the documentation as this release.
**Series**: [075](README.md). **Open — the last unit of `0.77.0`.**
*Unblocked 2026-12-07: condition 3 is met. The derived population is*
***35 of 35*** *on a real `mariadb:11` (run `47719085555`, 52 of 52 jobs),*
*after ten pre-existing production defects were found and fixed by*
*`MDB-003` through `MDB-007`.*

## §1 — the state you are changing

MariaDB's storage layer shipped at `0.75.0`: **25** migrations in
`migrations-mariadb/` (24 at `0.75.0`, plus `0025` from `MDB-006`), a third
`dialect.rs` implementation, and a real-server CI job that now runs the full
derived population. **Re-measured 2026-12-07** — every figure below is
unchanged from 2026-12-05, and the last row must stay that way:

| | `mariadb` mentions |
|---|---|
| `docs/getting-started/install.md` | **0** |
| `docs/getting-started/first-run.md` | **0** |
| `README.md` | **0** |
| all **9** pages of `docs/operations/` | **0** |

**The last row is the rule working and must stay 0 in this unit.** `RFC 021`
`§3`'s negative half: operations documentation may not exist for a
configuration that fails the four conditions, *"because the reader meets it
already believing they are running the thing"*. The PostgreSQL defect that
RFC was written to fix was exactly this — `backup.md` promising what
`install.md` could not deliver. **Do not write an operations page.** Once all
four conditions hold, one may be written; that is a separate decision.

## §2 — what to do

Meet conditions 1, 2 and 4. **Condition 3 is done** — `SUP-006` derived the
population and `MDB-003`–`MDB-007` made it pass, 35 of 35. You are writing
the sentence the other three conditions earn, and it is now true.

1. **Condition 1 — reachable.** `install.md` gains a MariaDB path such that
   *"a reader who has read nothing can get from `install.md` to a running
   instance in that configuration"*. Model it on the PostgreSQL path already
   there; that is the shape `RFC 021` produced.
2. **Condition 2 — variables documented where configuration is documented.**
   Not only in a crate's rustdoc, not only in a startup warning. Find MariaDB's
   own variables from the code, not from the PostgreSQL page, and report the
   population you searched.
3. **Condition 4 — version range declared.** `mariadb:11`, and nothing wider.
   `RFC 028` `§3` narrowed the owner's *"PostgreSQL or MariaDB"* to MariaDB
   only, MySQL excluded on measured grounds, and `mariadb:11` is the single
   version this project has run anything against. A wider range would be a
   feeling, which is what condition 4 exists to prevent.
4. **`README.md`'s backend paragraph.** It now describes PostgreSQL honestly,
   including that the published archives and bare `cargo install` build SQLite
   only. **That clause is true for MariaDB too** — keep it true and keep it
   visible; `RFC 028` `§1.4` is about a reader who could not separate the true
   half of a claim from the false half.
5. **The register.** Identify the requirement entry that governs this backend's
   support status and amend it. `NFR-CMP-007` is PostgreSQL's equivalent and
   closed at `0.59.0`, the release `RFC 021` defines *supported* in. **If no
   MariaDB entry exists, report that — do not invent an ID**, and do not record
   the status in a second place.

## §3 — acceptance

- Each of conditions 1, 2 and 4 quoted from `RFC 021` `§3`, with what you
  changed and the command that shows it.
- `grep -ic mariadb` over all 9 `docs/operations/` pages still returns **0**.
- The claim lands **only** if `SUP-006` is green. If it is not, this unit ships
  nothing and the series says why — a weakened claim is the defect `RFC 021`
  exists to prevent, not a compromise.
- The rendered pages read correctly, checked by rendering and not by reading
  the markdown.

## §4 — what this unit does not do

- **No operations page** (`§1`).
- **No claim that MariaDB is supported** beyond what the four conditions
  actually establish, and none at all while condition 3 is unmet.
- **No change to the install walk's default feature set.** The archives build
  SQLite only; that is a true statement and not this unit's to alter.
