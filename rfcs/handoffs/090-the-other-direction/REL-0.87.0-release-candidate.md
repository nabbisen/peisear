# `REL-0.87.0` — release candidate

**Series**: [`090`](./README.md). **Governing RFC**:
[`049`](../../accepted/049-the-other-direction.md), accepted 2026-12-29 —
**on its corrected text, not the text first accepted**. **Row**: authorized
2026-12-29. **Prepared**: 2026-12-30 by the architect.

**This document is the architect's recommendation at exit criterion 7. The
cut is the owner's and has not been approved.** Nothing here tags,
publishes, creates a release, or runs any of `DEC-056`'s four legs.

---

## §1 — what this release is

**The binary does not change. The documentation an operator reads to run it
was wrong in 45 places, and this release fixes them and makes the class
mechanically visible.** Fourth consecutive release with nothing user-visible.

**Every documentation check this project had ran in one direction**: it took
a claim that was *written* and tested whether it was true. **Omission was
invisible to all of them by construction** — a page that never mentions a
backend makes no claim to falsify. So a complete, passing scan suite is
exactly what you would expect to see while 45 wrong claims stood, and that
is what was seen.

**The most expensive one sent operators the wrong way.**
`docs/operations/observability.md` told a reader peisear has no liveness
endpoint, suggested polling `/login`, and invited them to open an issue
asking for one. `GET /health` has shipped since the v0.2 migration
(`d789503`), is
specified at `external-design.md:618`, and is requested by **four workflows
across 32 call sites**. **The oldest stood through the 73 tagged releases
after Teams completed at `0.16.0`** — `overview.md` still denied a team
concept. (Teams shipped across `0.14.0`–`0.16.0`; `0.16.0` to `0.86.0` is
74 tags inclusive, so 73 is the count *after* the release that completed it.
The convention is stated because the bare ratio did not state one.)

**`hardening.md` is a documentation defect and explicitly not a
vulnerability.** Its three-sentence SQL argument failed on all three
sentences because the page had widened its own requirement and argued from
the widened version. The property holds: `NFR-SEC-001` is narrow and
correct, only dialect-selected static predicates are interpolated, and
`placeholder_order` guards placeholder order. This is stated in the public
changelog, not only here, so a reader of the release notes cannot infer a
live exposure.

**Two rules follow, taking `docs_scan` from 10 to 12**, neither judging
prose (`REQ-003`'s bound), both deriving and asserting their own population,
neither carrying an exception: **rule 11**, every backend or one named
scope, over a population derived from the register; **rule 12**, the index
against the tree, both directions over 24 content pages.

## §2 — exit criteria

| # | state |
|---|---|
| 1 | **Met.** Eleven units, eleven commits, one per handoff, dependency order. |
| 2 | **Met.** CI `52628223325`: 56/56 `success`, 0 failure, 0 pending. §3. |
| 3 | **Nothing owed**, and measured as an empty diff. §5. |
| 4 | **Met.** `CHANGELOG.md` leads with the *why*. §5. |
| 5 | **Met** — the documentation *is* the release. |
| 6 | **Met**, walked on the extracted archive. §4. |
| 7 | **The owner's. Not approved.** |
| 8 | At the tag, not before. |

## §3 — criterion 2, measured

**CI run `52628223325` on `2bdbdec`: 56 of 56 jobs `success`, 0 failures, 0
pending.** Read by polling **jobs**, not the run's own `status`, and read
only after the last job finished — this series produced two 55-of-56 runs
with `cargo fmt` red, and a partial tally is not a pass.

That run covers the criterion on its own: `cargo fmt`, `cargo clippy`,
`cargo clippy (windows)`, and the per-crate and per-target suites in
`DEC-007`'s shape — `peisear-core / peisear-auth / peisear-storage /
peisear (lib tests)`, `peisear-notify`, `peisear-i18n`, **both** real-server
backend jobs, and some forty `peisear-web / <target>` jobs.

Re-measured locally after the last edit, reading the real exit code rather
than a pipe's: `cargo fmt --all -- --check` exits **0**; `cargo test -p
peisear-web --lib` is **`cargo real exit: 0`**, `349 passed; 0 failed; 0
ignored`; `spec_scan`'s own **52** pass with `0.87.0` in place.

## §4 — criterion 6, walked on the extracted archive

Packaged exactly as `.github/workflows/release.yml` does — `cargo build
--release -p peisear`, copy to `dist/peisear`, `tar czf … -C dist peisear`:

- Archive `peisear-0.87.0-x86_64-unknown-linux-gnu.tar.gz`, **8,654,588
  bytes**; member list is the bare `peisear`, no `dist/` prefix.
- Extracted **24,691,304 bytes**; SHA-256
  `f9686e72c127f5b3a9900d911071941722ec6db3eb840ca153f0bdf47451c93a`,
  **identical to the built binary**.
- **Walked the extracted member, not `target/release`** (`0.78.0`'s
  precedent): `--version` → `peisear 0.87.0`, exit 0; `--help` → exit 0;
  `--definitely-not-a-flag` → exit **1** with the enumerating refusal
  `CTR-001` installed. **Nothing was written beside the binary** — no data
  directory, no server started.

The release build emits one warning, `proc-macro-error2 v2.0.1`
future-incompat. **Pre-existing, not this release's**: that exact version is
in `0.86.0`'s lockfile. `Cargo.lock` changed **7 lines** here, the seven
workspace crates' versions, and **no dependency was bumped**.

## §5 — criteria 3, 4 and 5

**Criterion 3 — nothing owed, and that is measured.**
`docs/specification/requirements.md` **has not changed at all between the
`0.86.0` tag and this candidate** — an empty diff — so no requirement is
new, removed, or changed in status, and Appendix A's population guard stays
at **182** with its own test green in the run above. Rule 10's `0.75.0`
precedent is identical: a `docs_scan` rule enforces register entries rather
than adding one.

**What did change is the register's weight, and both specifications now say
so.** Rules 10 and 11 read `requirements.md` as their source of truth; rule
11 iterates every entry whose status reads `Implemented` to decide which
backends a page must name, reading `NFR-CMP-003` **by id** because SQLite's
entry never took the shape the others did. **A status word drifting there
now silently changes what a documentation gate enforces** — if `NFR-CMP-003`
stopped reading `Implemented`, rule 11 would stop requiring SQLite and
nineteen pages would pass while omitting it.

**`§10.42` was examined and deliberately not rewritten.** It reads
*"`docs_scan`'s six rules all target user-facing documents"*, which looks
like this release's own defect class sitting in the register. Of the nine
numbered rules that existed when it closed on 2026-11-03, **three** target
`config.rs`, `main.rs` and `.env.example` rather than documents. Nine minus
three is six. **A closed record that was right stays as it is.**

**Criterion 4** — the changelog leads with what the release means for
someone running peisear, names the `/health` denial and the 73-of-80
figure, and carries the `hardening.md` non-vulnerability statement.

## §6 — what this release does not fix

- **Rule 11 is satisfied by a path fragment.** `workspace-layout.md` passes
  on `migrations-postgres/`; the rule's own comment states the bound — *"a
  single passing mention satisfies the rule"* — which is `REQ-003` honoured,
  not evaded. A page can still pass while being thin.
- **Rule 12 does not read `SUMMARY.md`**, by `AUD-010` §3's judgement, which
  is the right one: `book.toml` already enforces the other direction, and
  two completeness claims in one rule is worse than one.
- `docs_scan` rules **6, 8 and 9** remain outside the header's own deferred
  set as before; nothing here changed them.
- Carried, untouched, and still open: the pagination residual;
  `ROADMAP.md`'s readability rows; the **117** requirement entries citing no
  mechanism; the series-vs-RFC number collisions (`046`, `0013`/`013`);
  `RFC 047`'s disposition; the four quoted dead links; `test.yml`'s stale
  gate comment; `NFR-REL-013`'s `rsync` line; `0.70.0`'s two cut records;
  `0.65.0`'s record in *What ships next*; `OWN-001`'s 32-database transient;
  `CLN-001`'s swallowed `KILL`/processlist errors.

## §7 — what the cut would do

On approval, and only then: `DEC-056`'s four legs — signed tag, push the
tag, `cargo publish --workspace --locked` (**seven** crates), and
`gh release create` with this release's changelog section as the body — then
criterion 8, removing `0.87.0`'s row from *What ships next*.

## §8 — the honest part

**Four defects in this series were the architect's, not the dev team's**,
and each was found by someone or something other than the person who made
it:

1. **Acceptance criterion 1 was wrong.** It required rules 11 and 12 to be
   called from `violations(&Input)`. Rules 5 and 10 are not, because a
   directory-walk population cannot live in `Input`'s fixed fields. Both
   units deviated and both were right.
2. **A scoping error**: *"the page is in a unit"* was treated as *"the
   page's gap is assigned."* Rows 14 and 15 assigned two failing pages to
   `AUD-002` for **different defects**, so both still failed rule 11 after
   `AUD-002` landed correctly.
3. **An instruction that could not be obeyed.** `AUD-011` said *"report,
   don't edit"* for pages other units owned, while rule 11 had to land green
   in the same series — leaving only a red gate or a forbidden exception.
   `AUD-009` broke the instruction and was right to.
4. **A dropped gate.** `cargo fmt --all -- --check` is carried by the unit
   handoffs of series `081`, `083`, `084` and `085` and appears **nowhere**
   in this series. Both round-3 reports listed their gates completely and
   neither listed the one that failed, because it was never asked for.

**Two things the dev team got wrong**, both in reports rather than code:
`AUD-009` called `guides/README.md` a new finding when it was in the
original measurement and in `AUD-011`'s own out-of-scope as row 15; and both
reports' closing boilerplate claimed *"CI watched to a verified job-level
conclusion"* while the job had not started. `AUD-010` §11 said the opposite,
correctly, in the same document.

**And two of the architect's own instruments misreported during this round.**
A `grep` for a *path* found nothing in a handoff that names the page by
*row number*, and very nearly produced an accusation of fabrication against
a true claim. A release build launched with `nohup … &` was reported by the
harness as *"exit code 0"* while cargo had been killed and no build had run;
it was relaunched properly and is the build `§4` measures.

**Recommendation: cut `0.87.0`.** Criteria 1–6 are met and evidenced above;
7 is the owner's.
