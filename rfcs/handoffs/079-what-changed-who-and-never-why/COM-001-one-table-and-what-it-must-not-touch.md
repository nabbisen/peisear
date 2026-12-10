# `COM-001` — One table, and what it must not touch

**Governing RFC**: [`rfcs/accepted/034-what-changed-who-and-never-why.md`](../../accepted/034-what-changed-who-and-never-why.md)
— accepted by the owner 2026-12-10. `§5.1` is the schema, `§5.2` the read
order, `§5.3` the two properties a write must hold, and `§3` is the decision
this unit must not quietly reverse.
**Series**: [`079`](README.md). `COM-002` depends on it.

## §1 — The migration

**`0026_issue_comments.sql`, in all three directories.** Verified at source
2026-12-10: the highest existing number is `0024_session_generation.sql` in
`migrations/` and `migrations-postgres/`, and
`0025_update_of_fires_only_when_first.sql` in `migrations-mariadb/` — so
**`0026` is free in all three** and the same number lands in each, which is
what keeps `migration_drift.rs` quiet. **Re-verify before writing the file**;
a number is a claim.

The SQLite form, from `RFC 034` `§5.1`:

```sql
CREATE TABLE issue_comments (
    id         TEXT PRIMARY KEY,
    issue_id   TEXT NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    author_id  TEXT NOT NULL REFERENCES users(id)  ON DELETE CASCADE,
    body       TEXT NOT NULL,
    created_at DATETIME NOT NULL
                 DEFAULT (strftime('%Y-%m-%d %H:%M:%f', 'now'))
);
CREATE INDEX idx_issue_comments_issue ON issue_comments(issue_id, created_at);
```

**Do not transcribe this into the other two dialects from memory.** Take
`0006_issue_events.sql`'s own triple as the model — it is the closest
existing shape (`TEXT`/`DATETIME` vs `TEXT`/`TIMESTAMPTZ` vs
`VARCHAR(36)`/`DATETIME(6)`) — and carry the millisecond precision that
`0021` established for this project's timestamps. **The three files must
agree in name and in meaning, not in text.**

**`PG-004`'s `rowid` surrogate applies to this table**, because `§5.2`'s read
orders by `created_at, rowid`. Check what `0023_rowid_surrogate_for_ordering.sql`
did for the nine tables it covers and do the same thing here, in the same
place — the PostgreSQL and MariaDB forms need their own surrogate column for
that tiebreak to exist at all. **If you conclude this table does not need one,
say so with the reason**; do not leave the question unanswered.

**Do not touch `migration_drift.rs`'s allow-lists.** The same number in all
three directories is precisely the case that needs no entry. If the drift test
goes red, the migration numbering is wrong — not the test.

## §2 — The storage module

`crates/peisear-storage/src/issue_comments.rs`, declared where its siblings
are. Three functions, no more:

- **insert** — one `INSERT`, one table. **It takes no `updated_at` stamp and
  returns no `Guarded`**: a new row cannot conflict with a stale read, and
  `RFC 034` `§5.3` decides this. Do not add a lock surface.
- **list for an issue** — `WHERE issue_id = ? ORDER BY created_at, rowid`,
  oldest first, served by `idx_issue_comments_issue`. `§5.2` explains the
  tiebreak and names its one caveat; nothing to do about the caveat, but do
  not invert the order.
- **delete, scoped to its author** — `WHERE id = ? AND author_id = ?`, so a
  non-author's attempt is `StorageError::NotFound` rather than a refusal that
  confirms the comment exists. **This is the project's own idiom**:
  `projects::delete_guarded` carries `WHERE id = ? AND owner_id = ?` for
  exactly this reason. `COM-003` builds the route on it.

Give the module a doc comment that states what the table is *for* — it is the
`requirements.md §6.2` record of a comment's addition, which `RFC 034` `§3`
decided deliberately not to duplicate into `issue_events` — and states the
consequence that decision carries: **deleting a comment deletes the record of
it.**

## §3 — The property this unit exists to protect

**A comment MUST NOT advance `issues.updated_at`.** That column is the
optimistic-lock token, so a comment that bumped it would turn somebody else's
open edit form into a `409`. `RFC 034` `§5.3`.

**This is a test, not a comment in the code.** Insert a comment on an issue
whose `updated_at` you have read, read it again, assert it is byte-identical.
If the project's `updated_at` triggers are structured so that this cannot
happen, **the test still belongs here**, because what protects the property
is nothing written down today.

## §4 — How to prove it

1. **The three migrations apply, on all three backends.** The suites that run
   against real PostgreSQL and MariaDB servers are the evidence; working rule
   9 has the invocation if you need the servers locally.
2. **`migration_drift.rs` passes with no allow-list change.** Quote its
   result line.
3. **Storage tests**: insert then list returns the row; two comments come back
   oldest-first; the author-scoped delete removes its own row and **returns
   `NotFound` for a non-author**; the `updated_at` property above.
4. **Non-vacuity, per the series' standing expectation.** Plant the
   author-scoped delete without its `author_id` predicate and confirm the
   non-author test fails red naming itself. Revert, and say so.
5. **`cargo clippy --workspace --all-targets -- -D warnings`**,
   `cargo fmt --check`, the workspace suite, and `cargo test -p
   peisear-storage` — real exit codes, captured, never `| tail`'d.
6. **Say what you did not check**, including any backend you could not reach
   and why.

## §5 — What this unit is not

- **It writes no `issue_events` row and does not touch that table.**
  `RFC 034` `§3`. The comment row is the record.
- **It adds no `kind` column**, no `edited_at`, no tombstone, no second table.
- **It emits no notification** and does not touch `peisear-notify`.
- **It adds no route, no component, and no i18n key.** `COM-002` owns those.
- **It adds no retention logic.** `RFC 034` `§4.3`: comments have no
  retention period and the table grows without bound, which is stated rather
  than solved.
- **It does not bump a version, tag, or publish.**

## §6 — Reporting

Its own review-request package, a directory with a `README.md` as its entry
point. Report the migration numbers you verified and against what, the
`rowid` surrogate decision and its reason, every test's result line, the
plant that proved the author scope real, and what you did not check.
**Append the commit and the job-level CI result before relaying the path** —
working rule 14.
