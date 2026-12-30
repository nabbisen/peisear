# `QST-002` — Asked, answered, withdrawn

**Round 2. Lands only once `QST-001` is green.**

## The rule

Three transitions, all explicit, all caused by a person:

- A comment is **asked** as a question when its author says so at creation.
- An asked question becomes **answered**, by explicit action.
- An asked question becomes **withdrawn**, by explicit action.

`RFC 050 D3`: *"Closing is explicit and never inferred. No heuristic reads a
later comment as an answer."* Design pillar 3 is normative at
`requirements.md §1.6` — *"the product states facts and leaves interpretation
and judgement to the reader"* — and `FR-ISS-007` already requires explicit
state transitions for issues. **Nothing in this unit may infer a state from
another comment, a timestamp, an issue status change, or anything else.**

## Who may act — defined here, defining nothing new

`RFC 050 D2`: the asker may close their own question; **whoever may modify the
issue may close any question on it.** That is `RFC 034 §2.2`'s existing rule —
*"whoever may modify an issue may comment on it, and whoever may read the issue
may read its comments"* — and `D2`'s whole point is that nothing about
questions defines its own permissions.

**Reuse the existing permission path.** `§10.68` records that role was enforced
nowhere on the issue write paths until `PERM-001`/`PERM-002` at `0.79.0`; the
guard those units built is what this unit calls, not a second check beside it.
If you find yourself writing a new authorisation predicate, stop and report.

## The routes

Follow the shape already there, read at source in `app.rs:262-271`:

```text
POST /projects/{id}/issues/{issue_id}/comments
POST /projects/{id}/issues/{issue_id}/comments/{comment_id}/delete
```

**The URL design is `external-design.md §4`'s, not this unit's.** Add what the
transitions need under the existing comment path and no more. **Form-driven
POST with a redirect** — this product's primary flows carry no JavaScript, and
`§10.15` is the standing record of what shipped JavaScript costs here.

**No confirmation interstitial.** `§17.4` requires one for *deletion*, which is
irreversible and removes the row. Answering or withdrawing a question changes
one column and is reversible by the same control, so an interstitial would be
friction with nothing behind it. **If you think a transition here is
irreversible, you have found a design error — report it rather than adding a
confirmation.**

## What must not happen

- **No notification.** `RFC 034 §6`'s trigger was withdrawn on the owner's
  second philosophy review, and `RFC 050 §6` carries that forward. No row in
  `notifications`, no `notification_preferences` kind, nothing.
- **No `issue_events` row.** `RFC 034 §3` refuses to widen it; `QST-001` says
  the same.
- **No change to `issues.updated_at`.** `QST-004` proves this; do not rely on
  that unit to discover it — write the paths so it is true.
- **No indicator read or write.** `RFC 050 D6`: *"An unanswered question does
  not feed `FR-HLT-001` or anything else."*

## Acceptance criteria

1. `cargo test -p peisear-web --test issue_comments` passes, with new
   assertions for all three transitions, each named in the report.
2. `cargo test -p peisear-web --test write_permission` passes, extended to
   cover: the asker closing their own question; a user who may modify the issue
   closing another's question; and a user who may read but not modify being
   refused. **Each of the three asserted, not assumed.**
3. `cargo test -p peisear-web --test auth_boundary` passes unchanged.
4. **A test shows that adding a comment does not close a question** — the
   negative `RFC 050 §5` asks for, and it must be observed failing against a
   deliberately inference-based implementation before it is trusted.
5. `grep` for `notifications` and `issue_events` in this unit's diff returns
   nothing; the report states that explicitly.
6. `cargo test -p peisear-web --lib`, `cargo test -p peisear-web`, and
   `cargo fmt --all -- --check` all pass with real exit codes reported.
7. The report names every route added and quotes the permission predicate it
   reused rather than describing it.

## Out of scope

Wording and rendering — `QST-003`. The four proofs — `QST-004`. Requirement
entries — `QST-005`.
