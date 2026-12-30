# `QST-006` — What the release still owes

**Round 3. May land before or after `QST-005`; they touch different
sections.** Five items found reviewing rounds 1 and 2.

**Items 1 and 2 are corrections this release already owed** under `DEC-028` —
both specifications are amended *at each release, not afterwards*. **They
block the cut.** Items 3–5 do not.

**Nothing here is a defect in `QST-001`, `QST-002` or `QST-003`.** All three
are accepted as implemented and every gate figure in their reports was
reproduced. Items 1 and 5 exist because the **acceptance criteria were
incomplete**, not because a unit missed them.

**This unit was rewritten on 2026-12-31 after a second reading.** Three of its
own claims were wrong: item 1 prescribed the remedy that has already failed
twice, item 4 cited a count taken from `grep -c` lines, and item 5 named one
gate where three share a fixture. **Each correction is marked in place**, so
the first draft's reasoning stays visible rather than being quietly replaced.

## Item 1 — `§6.5`'s counts go, they are not corrected again

`requirements.md §6.5` reads *"**Current counts, re-measured with `ls`, not
carried forward from any number above: 24 … 25 … 26**"*. Measured with `ls`
today: **25 / 26 / 27.** `QST-001`'s `0027` moved all three.

**Delete the three numbers. Do not write 25/26/27 in their place.**

*(First draft of this unit said to correct them to 25/26/27 and explicitly
forbade anything further. That was the third application of a remedy that had
already failed twice, and it is reversed here.)*

**The history of this exact sentence is the argument.** It read *"Current
counts: 22 … 23"*, went stale when `0024_session_generation.sql` landed, and
stayed wrong for **four releases and four cuts** before anyone re-measured —
Appendix C records that. The fix then was to re-measure, write 23/24/24, and
add the words *re-measured with `ls`, not carried forward from any number
above*. **That promise is prose, and prose is not a mechanism**: `0025`,
`0026` and now `0027` have landed, and the sentence is wrong again while
still advertising its own freshness.

**This project has already decided what to do with a number like this.**
`0.81.0` removed the `Amended` header field *"rather than given a reader —
nothing in `crates/` read it, it had gone stale twice … and these rows
already carry the same claim with more detail."* Every clause fits here:
nothing reads these counts, they have gone stale twice, and `ls` carries the
same claim exactly.

**Keep the structural fact, which is the part worth stating**: the three
directories hold the same migrations except for `migrations-mariadb/`'s
`0025_update_of_fires_only_when_first.sql`, carried in `migration_drift.rs`'s
`MARIADB_ONLY` list. That claim is **machine-checked** and does not move when
a migration lands. The absolute counts are a restatement of `ls` with no
reader and a guaranteed expiry.

**No check is needed, because after this there is no number to check.** A
parser for that prose would have been a maintenance cost of its own; removing
the claim removes the need. **State the removal and its reason in the
section**, dated, the way `*Corrected at 0.24.0*` already does — a reader who
comes looking for a count should find out why it is not there.

## Item 2 — `external-design.md §10` credits a released version

The *Question state* entry `QST-003` added opens *"added `0.87.0`"*.
**`0.87.0` is tagged and released** (2026-12-30 08:08:50); the commit is
fourteen hours later and ships in **`0.88.0`**.

Change it to `0.88.0`.

**Measured, and bounded to what was measured**: that document holds **7**
`added X.Y.Z` phrasings. The other **6** name `0.21.0` (×2), `0.26.0`,
`0.62.0`, `0.71.0` and `0.78.0` — every one **strictly older than the
workspace version**, so none of them names a release that had not shipped.
This is the only one that does. *(The first draft claimed the other six "each
name the release the thing actually shipped in". That was an inference about
six separate features, not something measured; the bounded claim above is
what the measurement supports.)*

**Why it happened, so it does not happen again**: the workspace version still
reads `0.87.0` until the cut, and `APX-001` in the same round builds a rule
that reads exactly that field. **Before the cut, the workspace version is not
the release a change ships in.**

## Item 3 — one wrong interval in `spec_scan.rs`

The module-doc correction says `0.87.0`'s Appendix C rows were *"written five
days after that release's tag"*. Measured: the tag is 2026-12-30 08:08:50,
the rows **11.1 h** and **11.4 h** later — **the same calendar day**.

Say *the same day, eleven hours after the tag*, or drop the interval and keep
*after its tag rather than at it*, which is the part carrying the argument.
**The rest of that correction is exactly right and must not be touched** — the
false sentence quoted in full with the correction beside it is what `APX-001`
was asked for and it is well done.

## Item 4 — `set_question_state` is dead, and it is the one unguarded way in

`QST-001` added `set_question_state`, whose own doc defers transition rules
to `QST-002`. `QST-002` then did not use it — it wrote three guarded
`UPDATE`s instead.

**Measured as occurrences, not lines**: **12** in `crates/` — 9 in its own
tests, 3 in its own module (the definition and two doc references) — and
**0 callers anywhere outside that module.**

It is the only path that can write the column without a transition guard:
`answered` → `asked`, or `NULL`ing a live question, both of which
`transition` exists to refuse. The migration's `CHECK` constrains *values*,
not *transitions*; its own test at `issue_comments/tests.rs:277` says so.

**Give `insert` the initial question state; delete `set_question_state` and
`ask`.** Asking happens only at creation — `QST-003` renders the checkbox
nowhere else and `RFC 050` provides no later route — so `ask` guards a
transition that cannot occur, and it costs the feature its only non-atomic
write: `create_comment` does `insert` then `ask` as two statements, so a
failure of the second leaves the comment posted as a plain comment while the
request errors. **The reader asked a question and the product kept a
remark.** One `INSERT` is atomic by construction and needs no transaction.

*(The first draft said "this codebase uses transactions in 24 places and
ships `dialect::Tx` for this shape". **24 was wrong** — it counted lines
matching `begin()` **or** `.commit()`. Measured as occurrences, non-test
storage source has **6** `begin()` calls. `dialect::Tx` does exist. The
argument does not rest on the count either way: folding the state into the
`INSERT` means no transaction is needed at all, which is why that route is
preferred over wrapping two statements in one.)*

Afterwards exactly two question-state functions remain, `answer` and
`withdraw`, both guarded and both called. **Delete the two
`set_question_state` tests with it** — a test for a function nobody calls is
not coverage.

**One flag, not an instruction**: `set_question_state` is `pub` in a published
crate. Removing it is a breaking change to `peisear-storage`'s surface, which
a `0.x` minor release may make. If you think something outside this workspace
could depend on it, **stop and report** rather than deciding that here.

## Item 5 — the committed gate never posts a question, and three gates share its fixture

`QST-003` disclosed this and it is a real residual: the overflow gate's
shared fixture never posts a comment with `is_question`, so **the badge and
the Answer/Withdraw controls are not swept by CI**. They were measured once,
by a throwaway script that is not in the repository and will never run again.

**Post one question in `createFixtures`**, using the gate's own
`ADVERSARIAL_STRINGS` body as the existing fixture comment does, so
`issue_detail` carries a badge and both controls at every width already swept.

**`createFixtures` is not the overflow gate's alone.** Measured:
`contrast-gate.mjs:411` and `occlusion-gate.mjs:152` both
`import('./overflow-gate.mjs')` and call `createFixtures(ADVERSARIAL_STRINGS)`.
**Changing that fixture changes the pages three committed CI gates sweep**,
and the new badge is new rendered content that the contrast gate will measure
for contrast and the occlusion gate for overlap. *(The first draft named only
the overflow gate and told you not to add pages or widths. The instruction
stands; the omission was that two other gates read the same fixture.)*

**So run all three**, and treat a red in contrast or occlusion as this unit's
own work, not as someone else's gate breaking: `badge-ghost` on the comment
row is a colour pair nobody has measured yet. If a contrast ratio fails,
**report it before changing a token** — the ceiling rules in `§10.2`/`§10.10`
are not yours to reinterpret.

## Acceptance criteria

1. `§6.5`'s three counts **removed**, the structural MariaDB fact kept, the
   removal stated and dated in the section. The report quotes the sentence
   before and after. **No number replaces them**; if you believe one should,
   report that instead of writing it.
2. `external-design.md §10`'s attribution reads `0.88.0`, and the report
   states how many `added X.Y.Z` phrasings that document holds and that no
   other names a release at or above the workspace version — **re-measured by
   this unit**, not carried from this file.
3. `spec_scan.rs`'s interval corrected, with the quoted false sentence and its
   correction otherwise **byte-identical**, shown by `git diff`.
4. `grep -ro 'set_question_state' --include='*.rs' crates/` returns
   **nothing**; `insert` carries the initial state; `create_comment` issues
   **one** write on the question path; and
   `cargo test -p peisear-web --test issue_comments` plus
   `cargo test -p peisear-storage` pass with every transition behaviour
   unchanged — asking at creation, answering, withdrawing, and every illegal
   transition still refused.
5. **All three browser gates run against a freshly built `peisear`** —
   `node browser-checks/overflow-gate.mjs`, `contrast-gate.mjs` and
   `occlusion-gate.mjs` — each reporting its own cell count, 0 failures and 0
   non-local requests, with confirmation that a badge and both controls
   rendered on the swept pages.
6. `cargo test -p peisear-web --lib`, `cargo test -p peisear-web`,
   `cargo test -p peisear-storage`, `cargo fmt --all -- --check` — real exit
   codes reported for each.
7. **`cargo test -p peisear-storage` cannot see the PostgreSQL version pin.**
   `migrate_reaches_version_27_from_a_fresh_database` is gated behind
   `#[cfg(all(feature = "postgres", not(feature = "sqlite")))]` and needs a
   live server; it is CI's job. Nothing here should move it — but **say in the
   report whether you expect it to**, and watch CI's postgres job to a
   job-level conclusion before calling this unit done. Round 1 landed red
   twice on exactly this.

## Out of scope

`§4.17`, `§11`, Appendix A and both Appendix C rows — `QST-005`'s, and this
unit must not touch them. No new requirement entry. No behaviour change beyond
item 4. **No new gate, page or width.**
