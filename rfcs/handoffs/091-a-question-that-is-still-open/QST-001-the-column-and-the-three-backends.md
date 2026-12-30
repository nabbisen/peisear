# `QST-001` — The column, and the three backends

**Round 1. Nothing else in this series can start until this lands.**

## The rule

`RFC 050` `D7`: a question is a **state on one comment**, 1:1 with it, with no
attributes of its own and no join. *"The smallest honest shape is one nullable
column on `issue_comments`, `NULL` meaning not a question."*

`D1` is the reason there is no second table: *"A second table would be a
container invented for a property."*

## The vocabulary — decided, not yours to choose

**`RFC 050` fixes the shape and two of the three values and does not name the
column.** It gives *answered* and *withdrawn* (`D4`) and leaves the still-open
state unnamed. **That gap is closed here by the architect rather than by this
unit**, and it is reported to the owner as a gap in `RFC 050`, who may reverse
it:

```sql
question_state TEXT NULL
    CHECK (question_state IS NULL
           OR question_state IN ('asked', 'answered', 'withdrawn'))
```

**Why `asked` and not `open`.** `issues.status` already uses `'open'`, and
`D5`'s entire argument is that a question's state must not be readable as a
statement about the work. Two columns both reading `open`, one about an issue
and one about a sentence inside it, is the confusion `D5` exists to prevent.
`asked` is the `0.88.0` row's own word for the state — *"asked, then answered
or withdrawn"*.

**Do not rename either of the two values `D4` fixes.** If you believe `asked`
is wrong, report it; do not substitute.

## Migration `0027`, on all three backends

`0026_issue_comments.sql` is your precedent: `requirements.md §6.5` records it
as *"the first migration since `0024` to apply identically on all three
backends, with no `POSTGRES_ONLY`/`MARIADB_ONLY` entry needed."* **This one is
the same**: a nullable `ADD COLUMN` with a `CHECK`, which every backend here
takes.

Write `0027_issue_comment_question_state.sql` into **all three** of
`crates/peisear-storage/migrations/`, `migrations-postgres/` and
`migrations-mariadb/`. `migration_drift.rs` asserts the three sets match
except for its own two allowlists; **do not add an entry to either allowlist.**
If the migration cannot be written identically for all three, stop and report —
that is a design question, not an implementation choice.

**`ALTER TABLE ADD COLUMN` is the cheap operation here and the RFC says why**
(`D7`): `0002`, `0003`, `0005`, `0011`, `0015` and `0016` already do it. Only
*constraint alteration* is expensive on SQLite, and this adds a column with its
own constraint rather than altering an existing one.

**Shipped migrations are append-only.** `0027` is new; do not edit `0026` or
anything below it.

## The storage layer

Extend `peisear-storage`'s comment module so the column can be read and
written. **Reads that do not care about the state must not change shape** — the
issue page's existing one-query-per-page read (`§5.2`'s order, the
`(issue_id, created_at)` index) stays one query.

**What is deliberately not stored** (`D7`): **who closed the question and
when.** Recording that would be a second answer to *what happened to this
issue*, which `RFC 034 §3` refuses by not widening `issue_events`. Do not add
it, and do not add an `issue_events` kind for a question.

## Acceptance criteria

1. `0027_issue_comment_question_state.sql` exists in all three migration
   directories and is **byte-identical** across them, verified by `sha256sum`
   and reported.
2. `migration_drift.rs`'s `POSTGRES_ONLY` and `MARIADB_ONLY` are **unchanged**,
   shown by `git diff` on that file being empty.
3. `cargo test -p peisear-storage --lib` and `cargo test -p peisear-storage`
   both pass, real exit code reported.
4. `cargo test -p peisear-web --lib` passes — this is the scan suite, including
   `migration_drift`'s own tests.
5. `cargo test -p peisear-web --test issue_comments` passes **unchanged**: this
   unit adds no behaviour, so every existing comment assertion must still hold.
6. `cargo fmt --all -- --check` exit 0.
7. The report states the migration count under each of the three directories,
   re-measured with `ls`, not carried from this document.

## Out of scope

Any route, handler, component or message. No user can reach this column when
this unit lands, and that is correct. `QST-002` and `QST-003` follow.
