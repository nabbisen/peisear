# `SUP-005` — the guard that fails today

**Series**: [`073`](./README.md). **Governing RFC**:
[`028`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md)
`§1.4`, `§5.6`. **Unit**: 2 of 3. **One commit.**

## §1 — why this exists

`DOC-008` repairs a claim that was true at `0.56.0` and false for the **15**
minor versions after `0.59.0` made it false. **Nothing in this repository read
that claim.** The owner found it by asking a question premised on it.

**This is `§10.34`'s class** — a document and the tree disagreeing — and this
project's answer to that class is a check, not a resolution to be more careful.
`DOC-008` without `SUP-005` is a repair with no guard, and the same sentence
can rot again at the next status change.

## §2 — where it goes, and the rule

> **Correction, 2026-12-04 (architect).** This section said *"as its sixth
> rule."* That was wrong: the module already implements rules `1, 1b, 2, 3,
> 4, 5, 6, 7, 8, 9`, three of which (`6`, `8`, `9`) its own summary
> comment omits, so the next open slot was **rule 10**. `SUP-005` reported
> the discrepancy instead of renumbering three unrelated entries, which was
> the right call; the rule shipped as rule 10. The stale number was the
> architect's, from reading the module's summary comment rather than its code.

**Add it to `crates/peisear-web/src/docs_scan/` as its next rule.** That
module is already the right home and its own doc comment says why:

> `REQ-003` bounds this module: no rule here tries to judge prose, because none
> that were tried reached the bar. What *is* mechanisable is "does the number in
> this document match the number in that file," and that is the whole design —
> five rules, each comparing one document against a source of truth read at
> runtime.

**This rule is that shape exactly**: it compares a *document's* support claim
against the *register's* status token, both read at runtime. It does not judge
prose.

**The rule.** For each backend the workspace can be built with, let the
register's governing status for that backend's requirement entry be the source
of truth. Then: **no document in scope may deny that backend's support while
the register says it is implemented.** Concretely, as of this round:

- Source of truth: `docs/specification/requirements.md`, the governing
  `*Status*` line of **`NFR-CMP-007`** (*Persistent state on the PostgreSQL
  backend*), which reads `Implemented`. Read it the way `spec_scan` already
  reads governing status lines — the **last** `*Status*` line in the entry,
  per `DEC-028`, not the first.
- Documents in scope: `README.md` and everything under `docs/`, **excluding
  `docs/specification/history/`**, plus `changelog/` **excluded**. A released
  note describes its release.
- The failing condition: a negative support assertion about that backend —
  the phrase family *"not yet a supported configuration"* / *"is not a
  supported configuration"* / *"not a supported configuration"*, case
  insensitive — appearing in an in-scope document **while** the register says
  `Implemented`, **unless** the sentence is explicitly scoped to a past
  release (see `§3`).

## §3 — the exception you must implement, and why it is not a loophole

`docs/specification/requirements.md` itself contains **two** sentences reading
*"PostgreSQL is not a supported configuration at 0.56.0"*. **Both are
correct**: they are dated statements about a past release inside entries that
explain when the situation changed. A rule that failed on them would be a rule
the project cannot keep, and an unkeepable rule gets switched off.

So the negative assertion is permitted **when the same sentence names a
release**. Implement that as narrowly as you can — a version token
(`N.N.N`) within the sentence is enough — and **state the bound in the test's
own comment**: this rule catches an undated denial, not every possible stale
claim. **Do not widen it to judge prose.** `REQ-003` is the boundary and it
was set because earlier attempts failed.

## §4 — the plant, which is the tree as it stands

**This project does not ship a rule it has not seen fail, and this is the
easiest red state it has ever had**: `README.md:149` carries the undated
denial right now, with `NFR-CMP-007` reading `Implemented`.

**Two acceptable orders, and you must say which you used.**

1. **Land `SUP-005` first**: write the rule, watch it fail on the current
   `README.md`, record the failure output, then `DOC-008` turns it green.
2. **`DOC-008` first**: then you must **capture the red run before its commit**
   — check out nothing, simply run the new test against the tree before the
   README edit is applied, or temporarily restore the sentence in a scratch
   copy the test is pointed at. **Do not `git checkout` or `git stash` the
   working tree to manufacture the red state.**

**A rule whose red state was never observed is not accepted in this project**,
whichever order you pick. Quote the failure, not a description of it.

## §5 — acceptance

1. The rule exists in `docs_scan`, is listed in that module's own doc comment
   alongside rules 1–5 (it documents its rules there; keep it accurate), and
   is named for what it checks.
2. **The red state is quoted in the report** — the actual assertion message,
   against the actual undated sentence.
3. It is green on the repaired tree.
4. The dated exception is implemented and **its bound is stated in a comment**
   in the test itself.
5. The rule reads `NFR-CMP-007`'s **governing** (last) `*Status*` line, and
   there is a test or a comment establishing that it would go quiet if the
   register ever said something other than `Implemented` — the rule must track
   the register, not hard-code today's answer.
6. `cargo test -p peisear-web --lib` green, and **the count moves** — report
   the before and after from the runner, not from arithmetic.
7. **Editing a gate means running that gate**: `docs_scan` is a CI gate's
   source, so the full `cargo test -p peisear-web --lib` must run, not only
   your new test by name.

## §6 — what this unit is not

- **Not a general staleness checker.** Five rules in this module compare a
  number to a source. Yours compares a status token to a source. Anything that
  needs to understand a sentence is out of scope by `REQ-003`.
- **Not a rule about MariaDB.** When `MDB-001` lands, MariaDB has no register
  entry yet — the architect owes that at the cut, per `DEC-028`. **Write the
  rule so it iterates over the backends the register knows about**, so MariaDB
  is covered automatically when its entry exists, and **do not** add a
  hard-coded MariaDB branch that asserts something no register entry supports
  yet.
- **Not permission to touch `requirements.md`.** You **read** it. The series
  README's warning stands.
