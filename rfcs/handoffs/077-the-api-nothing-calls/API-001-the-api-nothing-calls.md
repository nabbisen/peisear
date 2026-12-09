# `API-001` — Delete the API nothing calls

**Governing RFC**: [`rfcs/accepted/033-the-api-nothing-calls.md`](../../accepted/033-the-api-nothing-calls.md)
— accepted by the owner 2026-12-09. `§2` is the decision this unit executes.
**Series**: [`077`](README.md). One unit, no dependencies.
**This is a deletion, and deletions invite tidying.** Working rule 8 does more
work here than anywhere: `RFC 033` `§4` draws the line and it is not yours to
move.

## §1 — What to delete

`crates/peisear-storage/src/issue_events.rs`, lines **70–150** as of `c84887a`:
the doc comment beginning *"For each in-flight (`open` / `in_progress`) issue in
`project_id`"* through the closing `}` of
`days_since_last_status_change_per_in_flight_issue`. **Verify the range at
source before cutting it** — a line number in a handoff is a claim, and this
project has shipped wrong ones.

> **Recorded after review, 2026-12-09.** The unit reported this range as wrong
> by four lines — `66`–`146` at its own start commit `dbf8adf`, *"the shift
> fully explained by series `076`'s intervening commits"*. **Measured at both
> commits, the function ran `70`–`150` at each, and `git log` lists no commit
> touching this file between them**; `076`'s commits all precede `c84887a`. The
> range above was right. `66`–`146` is the range *after the unit's own module
> header edit*, which is net −4 lines — a real observation attributed to someone
> else's commits. The deletion itself was correct and is unaffected. **Retracted
> here so the series' record does not carry a correction that measurement
> refutes** — the three times this team has corrected an architect instruction
> and been right are worth more when the record tells them apart.

It is `pub`, it is published, and **nothing calls it**: four occurrences in the
workspace, which `RFC 033` `§1` lists individually. Three of those four are the
references `§2` below makes you repair; the fourth is the definition.

**One more fact, and it is why this is a deletion rather than a repair.** The
module header calls it a read helper *"used by long-stale detection"*, and its
own doc comment says *"the `project_health` long-stale path falls back to the
0.7.0 `updated_at`-based approximation when this query has no entry for a given
issue"*. **Long-stale detection does not call it.** `project_health::for_project`
computes staleness inline in its own `IN_FLIGHT_QUERY`, with its own `COALESCE`
fallback. So the function is not merely uncalled — its documentation names a
consumer it does not have. Do not preserve either sentence anywhere.

## §2 — What must go with it

A deletion that leaves a dangling reference is worse than the function. All
three are in `RFC 033` `§2` and all three are required.

1. **`issue_events.rs:9`–`14` — the module header's rustdoc intra-doc link.**
   Item 2 currently introduces *"Read helpers"*, plural, and links both
   `[`days_since_last_status_change_per_in_flight_issue`]` and
   `[`in_progress_seconds_for_issue`]`. After the deletion there is one read
   helper. **Rewrite the item to describe the one that remains** — do not merely
   unbracket the dead name, and do not leave the plural. **The `rustdoc-links`
   CI job reads this**; working rule 3 applies, so run it.

2. **Two prose cross-references that cite the deleted function as where the
   `PG-004` `§3` age-in-days equivalence is explained.**
   - `project_health.rs:71`–`72`: *"the same `julianday` age-diff equivalence as
     `issue_events::days_since_last_status_change_per_in_flight_issue`"*.
   - `user_burnout.rs:121`–`123`: *"the same … equivalence as
     `issue_events::days_since_last_status_change_per_in_flight_issue`, proved
     the same way"*.

   **The property to hold: no citation resolves to nothing, and exactly one
   code site is the canonical home of that explanation.** Two comments cannot
   both point at a third that no longer exists.

   **The architect's recommended shape**, so this is not an open question handed
   to you: make `project_health.rs` the canonical code home — it already carries
   the full explanation — citing `PG-004` `§3` and nothing else, and have
   `user_burnout.rs` cite `project_health.rs`. If reading the three comments
   suggests a better arrangement, take it and **say so in your report**; what is
   not acceptable is a comment that names a symbol the crate no longer has.

3. **The CHANGELOG entry is *not* yours.** `RFC 033` `§2` requires a `Removed`
   entry recording a public API removal, and in this project `CHANGELOG.md` is
   written by the architect in the release commit — every entry in it since
   `0.71.0` arrived that way, bar one. **Do not add a `0.78.0` section.** Report
   the removal in your own package and the architect carries it into the
   changelog at the cut.

## §3 — How to prove it

1. **The deletion is complete**: 0 occurrences of the symbol anywhere in
   `crates/`, test files included. Count with a runner or a `grep -o`, not
   `grep -c`, and state the population you searched (working rules 4 and 12).
2. **`cargo clippy --workspace --all-targets -- -D warnings` is clean.** A
   deletion can orphan an import or a helper; if it does, say which and remove
   it as part of the deletion rather than leaving a suppression.
3. **`cargo fmt --check`, the full per-crate test suite, and `mdbook build`** —
   real exit codes, captured, not `| tail`'d (that reports `tail`'s status).
4. **The `rustdoc-links` job**, because `§2` item 1 edits what it reads.
5. **The three remaining `TIMESTAMPDIFF(SECOND, …, NOW())` sites are untouched.**
   Show the diff touches `issue_events.rs`, `project_health.rs`'s comment and
   `user_burnout.rs`'s comment, and no SQL literal anywhere. `RFC 033` `§4`
   declines the sweep; proving you did not do it is part of the unit.

## §4 — What this unit is not

- **It does not change any live query**, in this crate or elsewhere.
- **It does not touch `in_progress_seconds_for_issue`** or `insert_event`.
- **It does not add a requirement or a check.** `RFC 033` `§3` decided both,
  with reasons; neither is an omission to fill in.
- **It does not bump a version, tag, publish, or write a changelog.**

## §5 — Reporting

Its own review-request package, a directory with a `README.md` as its entry
point. Report the symbol count after deletion with the population you searched,
what you did with each of the three references and why, the real exit code of
every gate, and **what you did not check**. If you improved on anything this
handoff told you to do, say so explicitly rather than leaving it in the diff —
three rounds running, the dev team has corrected an architect instruction, and
each time saying so was worth more than the fix.
