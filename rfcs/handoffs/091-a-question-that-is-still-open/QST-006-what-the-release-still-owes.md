# `QST-006` — What the release still owes

**Round 3. May land before or after `QST-005`; they touch different
sections.** Four corrections found reviewing rounds 1 and 2, plus the one
measurement the round disclosed and nothing now holds.

**Three of the five items are corrections this release already owed** under
`DEC-028` — both specifications are amended *at each release, not
afterwards*. The fifth, item 4, is a design change; it is here on the
architect's judgement and the owner may strike it without affecting the rest.

**Nothing here is a defect in `QST-001`, `QST-002` or `QST-003`.** All three
are accepted as implemented, every gate reproduced. Items 1 and 5 exist
because the **acceptance criteria were incomplete**, not because a unit
missed them.

## Item 1 — `§6.5`'s counts are false (do this one first)

`requirements.md §6.5` reads *"**Current counts, re-measured with `ls`, not
carried forward from any number above: 24 … 25 … 26**"*. Measured today:
**25 / 26 / 27.** `QST-001`'s `0027` moved all three.

**Re-measure with `ls` yourself and write what you measure** — if you get
anything but 25/26/27, your measurement wins and you report the disagreement.

**Correct only that one sentence.** The dated entries above it (*At 0.28.0*,
*At 0.51.0*, …) are shipped historical records and are right as written;
`§10.43`'s class covers why they stay. Date the correction the way the
section already does — `*Corrected at 0.24.0*` is its own precedent.

**Do not add a check for these numbers.** The durable invariant — the three
directories agree except for `migration_drift.rs`'s two allowlists — is
already machine-checked there. `§6.5`'s numbers restate it in prose, and a
parser for that prose would be its own maintenance cost. Decided, not
overlooked.

## Item 2 — `external-design.md §10` credits a released version

The *Question state* entry `QST-003` added opens *"added `0.87.0`"*.
**`0.87.0` is tagged and released**; this ships in **`0.88.0`**.

Change it to `0.88.0`. Naming the in-flight release is this document's
convention — measured, 7 such phrasings exist and the other 6 each name the
release the thing actually shipped in.

**Why it happened, so it does not happen again**: the workspace version still
reads `0.87.0` until the cut, and `APX-001` in the same round builds a rule
that reads exactly that field. **The workspace version is not the release a
change ships in, before the cut.**

## Item 3 — one wrong interval in `spec_scan.rs`

The module-doc correction says `0.87.0`'s Appendix C rows were *"written five
days after that release's tag"*. Measured: the tag is 2026-12-30 08:08:50,
the rows are **11.1 h** and **11.4 h** later — **the same calendar day**.

Say *the same day, eleven hours after the tag*, or drop the interval and keep
*after its tag rather than at it*, which is the part carrying the argument.
**The rest of that correction is exactly right and must not be touched** — the
false sentence quoted in full with the correction beside it is what
`APX-001` was asked for.

## Item 4 — `set_question_state` is dead, and it is the one unguarded way in

**This item is a design change, not a correction.** It is the architect's
call and the owner may strike it; if struck, do items 1–3 and 5 and say so.

`QST-001` added `set_question_state`, whose own doc defers transition rules
to `QST-002`. `QST-002` then did not use it — it wrote three guarded
`UPDATE`s instead. Measured: **9 references, all inside its own tests; zero
production call sites.**

It is the only path that can write the column without a transition guard —
`answered` → `asked`, or `NULL`ing a live question, both of which
`transition` exists to refuse. The migration's `CHECK` constrains *values*,
not *transitions*; its own test at `issue_comments/tests.rs:277` says so.

**Give `insert` the initial question state; delete `set_question_state` and
`ask`.** Asking happens only at creation — `QST-003` renders the checkbox
nowhere else and `RFC 050` provides no later route — so `ask` guards a
transition that cannot occur, and it costs the feature its only non-atomic
write: `create_comment` does `insert` then `ask` as two statements with no
transaction, so a failure of the second leaves the comment posted as a plain
comment while the request errors. **The reader asked a question and the
product kept a remark.** One `INSERT` is atomic by construction. This
codebase uses transactions in 24 places and ships `dialect::Tx` for this
shape; one statement needs neither.

Afterwards exactly two question-state functions remain, `answer` and
`withdraw`, both guarded and both called.

**Delete the two `set_question_state` tests with it.** A test for a function
nobody calls is not coverage.

## Item 5 — the committed gate never posts a question

`QST-003` disclosed this and it is a real residual: the overflow gate's
shared fixture never posts a comment with `is_question`, so **the badge and
the Answer/Withdraw controls are not swept by CI**. They were measured once,
by a throwaway script that is not in the repository and will never run again.

**Post one question in `createFixtures`** so `issue_detail` carries a badge
and both controls at every width the gate already sweeps. Use the gate's own
`ADVERSARIAL_STRINGS` body, as the existing fixture comment does.

**Do not add new pages or widths.** The surfaces are already swept; what is
missing is the state. `RFC 029`'s own thesis is the reason this is worth one
fixture line.

## Acceptance criteria

1. `§6.5`'s three counts corrected and dated, re-measured with `ls` by this
   unit, and the report states the three numbers it measured.
2. `external-design.md §10`'s attribution reads `0.88.0`; the report confirms
   it checked that no **other** entry in that document names an unshipped
   release (measured, not assumed — there were 7 when this was written).
3. `spec_scan.rs`'s interval corrected; the quoted false sentence and its
   correction otherwise **byte-identical**, shown by `git diff`.
4. If item 4 is in scope: `grep -rn 'set_question_state'` over `crates/`
   returns **nothing**; `insert` carries the initial state; `create_comment`
   issues **one** write on the question path; and
   `cargo test -p peisear-web --test issue_comments` and
   `-p peisear-storage` both pass with the three transition behaviours
   unchanged — asking at creation, answering, withdrawing, and every illegal
   transition still refused.
5. `node browser-checks/overflow-gate.mjs` against a freshly built `peisear`:
   **0 failing cells, 0 non-local requests**, with the report stating the cell
   count and confirming a badge and both controls rendered on the swept pages.
6. `cargo test -p peisear-web --lib`, `cargo test -p peisear-web`,
   `cargo test -p peisear-storage`, and `cargo fmt --all -- --check` — real
   exit codes reported for each.
7. **`cargo test -p peisear-storage` alone cannot see the PostgreSQL version
   pin.** `migrate_reaches_version_27_from_a_fresh_database` is gated behind
   `#[cfg(all(feature = "postgres", not(feature = "sqlite")))]` and needs a
   live server; it is CI's job. If item 4 changes no migration, nothing here
   should move it — but **say in the report whether you expect it to**, and
   watch CI's postgres job to a job-level conclusion before calling this unit
   done. Round 1 landed red twice on exactly this.

## Out of scope

`§4.17`, `§11`, Appendix A and both Appendix C rows — `QST-005`'s, and this
unit must not touch them. No new requirement entry. No behaviour change beyond
item 4.
