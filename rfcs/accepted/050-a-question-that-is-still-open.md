# RFC 050: A question that is still open

**Status**: **Accepted** 2026-12-30 by the owner, *“Accepted.”*, proposed the
same day and **unamended**. The governing row for `0.88.0` was authorized
earlier the same day — the row, not the cut — after a philosophy check removed
from it a claim this document now refuses outright (`§2` D6: conversation is
not an indicator input). **Entry criterion 1 is satisfied by this acceptance.**
Approval of the release itself is **exit criterion 7** and has not been asked
for.
**Target**: 0.88.0
**Related spec sections**: `FR-COM-001`, `FR-COM-002` (`§4.17`), `§11`'s
deferred list, design pillar 3 (`§1.6`), `§1.5`'s *Out of scope*, `FR-HLT-001`
**Last updated**: 2026-12-30

## Summary

This product can hold *why* a change happened. It cannot hold **a question
waiting for an answer**.

`RFC 034 §2.4` already decided which kind may come next, and why. Its test —
*"A kind must change behaviour — it must give the thing a closing condition, a
trigger of its own, or a retrieval path. A kind that changes nothing is a
label"* — refuses `report` (it changes nothing), puts `decision` behind search
(nothing indexes comments), and finds `question` *"earns a later increment, and
is the only kind that does"*, because it brings a closing condition.

**This RFC designs that closing condition and nothing else.** It adds no
entity, no notification, no indicator, no mention, no thread, and no second
kind.

## §1 — What exists today, measured at source 2026-12-30

### §1.1 One flat table, and no search over it

`0026_issue_comments.sql` is a single table on `issues` — `id`, `issue_id`,
`author_id`, `body`, `created_at` — with no `kind`, no `edited_at` and no
tombstone, each absence carrying its own reason in the migration's comment.
**There is no conversation entity**: a conversation is the set of rows sharing
an `issue_id`, not an object.

Measured across the workspace: **28** references to `issue_comments`. The
production readers are `list_for_issue` on the issue page and the author-scoped
`find_own` and `delete` in `handlers/issues.rs`; the remainder are the storage
module itself, its tests, and four test files elsewhere.
**`components/search.rs` does not reference it at all**, which is the measured
form of `§2.4`'s reason for putting `decision` behind search.

### §1.2 The inbox has a producer — and the first measurement of this said it did not

`notifications::insert`'s only **literal** call sites are four tests. That is
not the whole picture: `peisear-notify/src/dispatch.rs:186` calls it through
the alias `use peisear_storage::{… notifications as notif_store …}`, and
`peisear-web/src/jobs.rs` drives that path from the background job. **So the
inbox is fed in production.**

This is recorded rather than quietly corrected, because the architect's first
pass concluded the opposite from a grep that could not see an aliased import.
A claim about what calls a function is only as wide as the spelling it searched.

### §1.3 Two kinds can arrive, and both are about a person, not about work

`all_user_facing()` returns exactly `[BURNOUT_OVERLOAD, BURNOUT_STALLED]`.
`PROJECT_TREND_DECLINE` is declared with **no emitter**, and its own doc
comment says to add it back to `all_user_facing` when someone builds one.
Both kinds that can arrive are personal-sustainability edges. **Nothing in the
inbox today is a work event**, which is the relevant fact for `§3` below.

### §1.4 Issue status is three values

`0001_initial.sql:36`: `CHECK (status IN ('open', 'in_progress', 'done'))`.

One citation is corrected here rather than carried. `RFC 034 §2.5` writes
*"Reopening exists and is a separate decision (`DEC-053`)"*. Measured,
`DEC-053` is the **sprint** reopen decision, recorded in
`rfcs/done/013-the-sprint-record.md` and accepted 2026-09-24, where *"reopen
discards"* the sprint record. **Whether an issue reopen is governed by it is
not established here, and nothing in this RFC rests on it.**

### §1.5 What `§11` still defers

`requirements.md §11` names the remainder explicitly, after `RFC 034`
amendment 4 removed the old one-row label: **kinds, mentions, threading,
digests, inbound e-mail, and search coverage.** This RFC narrows exactly one
word of that list and leaves the rest standing.

## §2 — The decision: a question is a state on one sentence

**D1 — A question is a comment with a question state. No new entity.** The
state is 1:1 with the comment, has no attributes of its own, and needs no
join. A second table would be a container invented for a property.

**D2 — Who may close follows `§2.2`'s delegation and defines nothing new.**
The asker may close their own question; whoever may modify the issue may close
any question on it. `§2.2`'s rule is *"whoever may modify an issue may comment
on it, and whoever may read the issue may read its comments"*, and nothing
about comments defines its own permissions. This keeps that true.

**D3 — Closing is explicit and never inferred.** No heuristic reads a later
comment as an answer. Design pillar 3 is normative in `requirements.md §1.6` —
*"the product states facts and leaves interpretation and judgement to the
user"* — and an inferred answer is the product interpreting.

**D4 — Closing names how, in two values: *answered* or *withdrawn*.** No free
text. A question that stops mattering is withdrawn, not answered, and the
difference is the whole reason the state is worth having.

**D5 — The cross product is legal, and this is the argument `§2.4` asserted
without making.** `§2.5` refused a *conversation* state because a conversation
is the issue's whole discussion: a container whose closedness would contradict
the container's, giving *"a conversation that is closed on an issue that is
open… a sentence no user should have to interpret."* A **question** is one
sentence inside that discussion, and *this sentence has been answered* says
nothing about whether the work is finished. So an **open question on a `done`
issue** and an **answered question on an `open` issue** are both ordinary, and
the first is the more useful of the two: it is how *something is wrong with
finished work* gets said, which `§2.5` already protects by letting a done issue
take comments.

**The wording carries that argument, and is therefore part of the decision.**
The UI says **answered** and **withdrawn**, never *closed*, because *closed*
is the word the issue's own lifecycle owns. If a reader could read the
question's state as a statement about the work, the design has failed `§2.5`'s
test one level down rather than passing it.

**D6 — Not an indicator input, and this is a refusal rather than an
omission.** `RFC 034 §2.1` states it: *"Not an indicator input. No indicator
derives from conversation, and this RFC proposes none."* `requirements.md
§1.5` puts **performance review, appraisal, or ranking** out of scope, and
pillar 3 is normative. **An unanswered question does not feed `FR-HLT-001` or
anything else.** `§2.4` calls it *a signal*; a signal a person reads on the
issue is not a number a person is measured by, and the distinction is the
feature.

**D7 — One column, and the argument for it rather than the assumption.**
`§2.4` warns that the increment *"designs its own storage, which may well not
be one `TEXT` column"*. Measured against that: the state has no attributes,
so the smallest honest shape is **one nullable column on `issue_comments`**,
`NULL` meaning *not a question* — which is the same retrofit answer `§2.4`
gave for kinds, *"written before kinds existed, which is true and needs no
invention"*. Adding a column is a plain `ALTER TABLE ADD COLUMN`, which
`0002`, `0003`, `0005`, `0011`, `0015` and `0016` already do.

**What is deliberately not stored: who closed it and when.** Recording that
would be a second answer to *what happened to this issue*, which `RFC 034 §3`
refuses by not widening `issue_events`. It is named here so the owner can
reverse it as a decision rather than discover it as a gap.

## §3 — `§6.5`'s four deferred questions, decided rather than defaulted

`RFC 049`'s own acceptance was withdrawn for carrying *default-if-no-decision*
answers, which entry criterion 2 does not accept. These are decisions.

1. **How a waiting communication reaches someone who is not looking** —
   **not in this increment, and for a positive reason.** `§1.3` measures that
   nothing in the inbox today is a work event; the first work event to arrive
   there should arrive with the reach design, not ahead of it. The question
   kind is honest without reach because the bound is stated: *a question
   reaches a reader who opens the issue, and nobody else* — `§2.5`'s own bound,
   unchanged.
2. **Whether per-user read state is needed at all** — **it is not, and this
   increment is the evidence.** `§6.5` predicted it: *"Once the condition
   persists, answered is a property of the question, not of each reader."*
   That is exactly D1. No per-comment read state is proposed, and the table
   `§6.5` called premature is not built.
3. **Mentions** — **stay deferred, unchanged.** They are the only mechanism
   that would let a writer address someone the work does not already name, and
   nothing here needs one.
4. **Whether `all_user_facing()` and its three guards are the right seam** —
   **not decided here, because this increment emits nothing.** Deciding a
   notification seam while proposing no notification would be the speculative
   structure D7 refuses.

## §4 — Requirements

**Proposed**: two entries under `§4.17`, beside `FR-COM-001`/`-002` — one that
a comment MAY carry a question state, and one that closing MUST be explicit
and MUST name *answered* or *withdrawn*.

**Amended**: `§11`'s deferred list narrows **kinds** to *kinds other than
`question`*. Mentions, threading, digests, inbound e-mail and search coverage
are untouched.

**Not amended, and said so on purpose**: `FR-HLT-001` and every `FR-NTF-*`
entry. If this RFC's implementation touches either, it has left its scope.

## §5 — Proof required

- A question's state change leaves the issue's `updated_at` **byte-for-byte
  unchanged**, held by a test and proved non-vacuous by planting the
  violation — the same property `0.79.0` established for adding a comment.
- An **open question on a `done` issue** is legal, asserted rather than assumed.
- Closing requires an explicit action: no test may close a question by adding
  a comment.
- No indicator value changes when a question is asked, answered or withdrawn.

## §6 — What this RFC does not do

No mentions, threading, digests, notification, inbound e-mail or search
coverage. No second kind. No conversation entity. No indicator. No claim about
how an issue is reopened. **No `kind` column**: the state proposed here is a
question's state, and a vocabulary of kinds remains deferred by `§11`.

## §7 — Bounds

- **Nothing here is urgent.** No instance in `§1` is a live exploit, a failing
  gate or a user-visible defect, and `RFC 041 §9`'s rule applies: if the owner
  judges another subject should come first, this waits.
- **Two claims in `§1` correct an earlier measurement of the architect's**
  (`§1.2`'s aliased import, `§1.4`'s `DEC-053` citation) and are kept visible
  rather than repaired silently.
- **What was not measured**: no screen was walked and no rendered output was
  read for this document. Every claim above is read from source files or from
  an accepted RFC, and nothing here rests on how a page looks.
