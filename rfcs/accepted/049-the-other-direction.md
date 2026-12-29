# RFC 049: The other direction

**Status**: **Accepted** 2026-12-29 by the owner, *"Accepted."* — on the
corrected text. **Proposed the same day**, and the first acceptance was
withdrawn by its own verification: the owner accepted the draft and asked
that it be checked against his philosophy, and the check found **four false
present-tense claims** about this repository and **one structural flaw**.
The flaw was that this document carried three *open questions* with
*default-if-no-decision* answers — which **entry criterion 2** does not
accept, since a default is the decision deferred onto whoever implements it.
All three are resolved under *Decisions*; measuring the first overturned its
own default and added `AUD-011` to series `090`. The four corrections are
recorded at `d8f70be`; the miscitation of `TT-007` is kept visible in
*References* rather than quietly repaired.
**Target**: 0.87.0
**Related spec sections**: `NFR-MNT-010`, `REQ-003`, `NFR-AREA-NNN` (the
persistent-state entries rule 10 already iterates)
**Last updated**: 2026-12-29

## Summary

Every documentation mechanism this project has runs in one direction.
`docs_scan`'s ten rules, `mdbook-linkcheck2`, the `DEC-028` sweep's pass 5
and `spec_scan` all take **a claim that is written down** and check it
against the tree. None of them asks the reverse question: *this is true of
the product — does the document that should say so, say so?*

A rule that reads a claim can only ever be as complete as the claims that
happen to be written. **Omission is invisible to it by construction, not by
narrowness** — widening any existing rule along its own axis catches none of
it. The architect's documentation audit of 2026-12-29 measured the cost: **45
corrections across 22 files**, underneath a complete and passing scan suite.
The oldest has stood **73 releases** — `overview.md` still said there was
*"no org or team concept yet"* after Teams shipped at `0.16.0`, and this
repository has **80 release tags**, `0.1.0` through `0.86.0`. Another: a
published operations page told an operator there was no liveness endpoint
while `GET /health` had shipped since the v0.2 migration and four workflows
requested it across **31** call sites.

This RFC decides **the direction**, and the one principle that makes it
mechanisable. Series `090` implements it as `docs_scan` rules **11** and
**12**.

## Design

### The principle: a population is obtained mechanically, and asserted

`REQ-003` bounds `docs_scan` — *"no rule here tries to judge prose, because
none that were tried reached the bar."* That bound is why the inverse
direction has never been attempted: asking *"does the document that should
say so, say so?"* appears to require deciding which documents **should**,
which is a judgement about prose.

It does not, provided a rule's population is obtained **mechanically** and
**asserted by its own test**. Two mechanical sources are available, and this
RFC uses one of each:

- **Derived from a property the document itself states** — rule 11 is in
  scope for a page exactly when that page already names a backend. Nothing
  is judged; the document selects itself.
- **Taken from the filesystem, with named exclusions** — rule 12 walks
  `docs/`, the way rule 3 already walks `static/`.

A hand-enumerated list is the third option and this RFC **rejects it**, for
rule 11, on measurement — see *Decisions*, 1. A list is one more thing that
must be kept true, by the same hands that let 45 claims drift; a derived
population cannot go stale.

Either way the rule **asserts its own population**, as rule 8 already does.
A rule whose population can silently shrink to nothing and still pass has
the defect this RFC exists to remove, one level up.

Every exclusion is **named and reasoned in the code**, the way rule 5's four
exceptions are. An exclusion widened to make a rule pass is the one move
this work must never make — and it is the specific failure `DOCS-005` was
warned about, citing `TT-007`, whose own coverage clause had read three
interactive tag names out of six.

### Rule 11 — every backend, or one named scope

> Every page that **names at least one** backend the register calls
> `Implemented` either **names every** such backend, or **declares the
> single backend it is scoped to**.

This is **rule 10 read backwards**. Rule 10 asks whether any document denies
a backend the register calls `Implemented`; rule 11 asks whether a document
that should name them all does. Same register, same runtime iteration over
`NFR-AREA-NNN — Persistent state on the <Backend> backend`, opposite
direction — so a fourth backend is covered automatically, exactly as rule 10
already manages.

`backup.md`'s first paragraph is the project's own passing example and must
pass unmodified. `upgrade-runbook.md` before its correction is the failing
one: zero occurrences of either non-default backend across 200 lines, and
**every database command in it is `sqlite3`** — measured, 2 of them, beside
4 `systemctl` and 4 `cp` invocations that are backend-agnostic except the
rollback's own `cp data/app.pre-X.Y.Z.db` — in the one document in the tree
that can destroy data.

Its population is derived from the pages themselves and its scope
declaration is one fixed line — both settled under *Decisions*, 1 and 2,
rather than left to the implementing unit.

### Rule 12 — the index against the tree

> Every `.md` page under `docs/`, excluding the rule's own named exclusions,
> is linked from `docs/README.md`; and every page `docs/README.md` links
> exists.

Exhaustively in both directions — **rule 3's existing shape**
(`deployment.md`'s manifest against `static/`'s real contents) pointed at a
second pair.

The anchor is the **filesystem**, not `SUMMARY.md`. `SUMMARY.md` is complete
today — 31 pages on disk, 31 listed — and complete **by hand**: nothing
asserts that a page on disk appears in it, and `book.toml` enforces only the
other direction, failing a relatively-linked page that `SUMMARY.md` omits.
Anchoring on the tree also catches the realistic failure, where both
hand-kept surfaces miss the same new page.

### Ordering

**Corrections land before either rule.** A rule that reads a claim is red
while the claims are still wrong. **`docs_scan`'s own founding handoff
already settled this**: `DOCS-005` was told to *"land it after `DOCS-003`
and `DOCS-004`, because its rules encode the state those produce — a scan
written first would fail on day one and **acquire exceptions**, which is how
exception lists stop being counted."* The risk is not a red run; it is the
exception that gets added to clear one. A
documentation release that corrects the documents and ships no rule has
fixed this round and not the next one; one that ships the rule first lands
red. Both halves, in order, in one cut.

## Out of scope

- **Judging prose.** `REQ-003`'s bound is not relaxed here; it is honoured
  by declaring populations instead.
- **Generating any document from the filesystem.** A generator plus a gate
  is a continuous maintenance cost bought to keep a page that `ls` serves
  better.
- **Rewriting rule 10**, and **rules 6, 8 and 9's absence from the module
  header's own summary** — a declared, deferred gap that series `090`
  closes as housekeeping when the summary grows for rule 11.
- **`.github/CONTRIBUTING.md`.** The owner settled on 2026-11-11 that the
  maintainers' workflow stays out of the contributors' document; nothing
  here reopens it.
- **Gating any section index other than `docs/README.md`.**
  `operations/README.md` is correct today, and one rule on the one surface
  that drifted is the whole of this.

## Decisions

**All three design questions are resolved here rather than left to the
implementing unit.** Entry criterion 2 is whether an RFC's questions are
resolved, and it is the criterion this project has historically failed; a
*default-if-no-decision* is not a resolution, it is the decision deferred
onto whoever picks the unit up. The first draft of this RFC carried three
such defaults and one of them was wrong — the measurement below overturned
it.

**1. Rule 11's population is derived from the documents, not enumerated.**

> A page is in rule 11's population exactly when it **names at least one
> backend the register calls `Implemented`**. A page naming none states
> nothing backend-specific and has nothing to scope.

The first draft's preferred option was *"documents containing a shell
command that invokes a database client, enumerated explicitly."* **Measured
on this tree, that selects four operational pages and misses six real
instances.**

*Method, stated so it can be re-run*: lines matching `sqlite` / `postgres` /
`maria`, case-insensitive, over every `.md` page under `docs/` except
`docs/src/`, `docs/specification/history/` and the two specification
documents. Taken 2026-12-29 **with `AUD-001`'s corrections applied in the
working tree**, which is why `overview.md` already names all three.

| Page | Mentions | Client command | Derived rule | Enumerated rule |
|---|---|---|---|---|
| `backup.md` | 8 / 17 / 18 | yes | **passes** | in scope |
| `install.md` | 10 / 19 / 10 | yes | passes | in scope |
| `configuration.md` | 1 / 6 / 5 | yes | passes | in scope |
| `background-jobs.md` | 3 / 2 / 1 | no | passes | **missed** |
| `scaling.md` | 20 / 23 / 1 | no | passes | **missed** |
| `upgrade-runbook.md` | 6 / 0 / 0 | yes | **fails** | in scope |
| `deployment.md` | 4 / 0 / 0 | no | **fails** | **missed** |
| `data-retention.md` | 2 / 0 / 0 | no | **fails** | **missed** |
| `observability.md` | 1 / 0 / 0 | no | **fails** | **missed** |
| `first-run.md` | 2 / 0 / 0 | no | **fails** | **missed** |
| `operations/README.md` | 2 / 0 / 0 | no | **fails** | **missed** |
| `build-from-source.md` | 1 / 0 / 0 | no | **fails** | **missed** |
| `tailwind-local.md` | 0 / 0 / 0 | no | not in scope | not in scope |

Four of the derived rule's failures are already series `090`'s errata rows
13, 14, 15 and 40, found by hand. **A rule that reproduces by construction
what an audit found by hand is the right rule**; one that misses half of
them is a list with a rule wrapped round it.

**What this decision costs, and it is the reason to state it here rather
than discover it at round 3.** Over the whole page set the derived
population is **19 pages, of which 10 fail today**. Six are corrected by
series `090` as scoped — rows 13, 14, 15 and 40, plus `workspace-layout.md`
under `AUD-005` and `observability.md`'s backend coverage, which `AUD-002`
must now add on top of its `/health` rewrite. **Four are in no unit at
all**: `deployment.md` (4/0/0), `data-retention.md` (2/0/0),
`first-run.md` (2/0/0) and `build-from-source.md` (1/0/0). Each names
SQLite and neither other backend, so each is a real instance of exactly
what rule 11 exists to catch.

Series `090` therefore gains **`AUD-011`**, scoped to precisely those pages
— a list derived from this measurement, not invented — and `AUD-009` may
not land until it is green. Without it rule 11 arrives red and acquires an
exception, which is the one outcome `DOCS-005` warned about.

**The honest bound, stated because the rule cannot state it itself**: a
single passing mention satisfies rule 11. `scaling.md` names MariaDB once
against twenty and twenty-three for the others, and **passes**. The rule
stops *omission*; measuring depth is judging prose, which `REQ-003` forbids
and which this RFC does not attempt.

**2. The scope declaration is one fixed line.**

> `**Backend scope**: this page covers the <Backend> backend only.`

One shape, not several, following rule 1b's precedent of fixed phrase
shapes; `<Backend>` must match a backend name the register carries. It is a
whole line so it is greppable and so a reader meets it before the procedure,
not after. A page carrying it is exempt from naming the others and from
nothing else.

**3. Rule 12 reads the filesystem only; it does not read `SUMMARY.md`.**

A second anchor is a second thing to keep true, and the realistic failure is
both hand-kept surfaces missing the same new page — which only the
filesystem catches. `SUMMARY.md`'s own completeness is unasserted today and
stays that way; if it is ever worth gating, that is its own rule, not a
clause inside this one.

## References

- `REQ-003` and `DOCS-005` — `docs_scan`'s own bound and origin.
- `SUP-005` — rule 10, which rule 11 inverts.
- `RFC 022 §3` — rule 8, the precedent for a rule asserting its own
  population.
- `RFC 019 §5` — rule 5's scope and its named exceptions, the precedent for
  reasoned exclusions.
- `RFC 029 §3.4`/`§1.4(a)` — entry criterion 1, which is why this RFC exists
  before series `090` may start a unit; `RFC 044 §5.2` (`IDX-001`) for why
  this file also appears in `rfcs/README.md`.
- `DOCS-005` — the ordering: *"a scan written first would fail on day one
  and acquire exceptions."* The founding handoff of the module this RFC
  extends, and the reason corrections land first.
- `TT-007` (`§10.35`) — a coverage clause whose own population read three
  interactive tag names out of six. The precedent for asserting a
  population, and `DOCS-005`'s own citation for how exception lists stop
  being counted. **Not an ordering record** — this RFC's first draft cited
  it as one, wrongly.
- Series `090`, *the other direction* — the implementation, **eleven**
  units in three rounds, `AUD-011` added by Decision 1's own measurement.
