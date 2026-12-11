# `COM-003` — Removal, by its author

**Governing RFC**: [`rfcs/accepted/034-what-changed-who-and-never-why.md`](../../accepted/034-what-changed-who-and-never-why.md)
— accepted by the owner 2026-12-10. `§4.2` is the decision, `§5.4` the route,
`§4.1` why there is no edit beside it.
**Series**: [`079`](README.md). Depends on `COM-002`; `COM-004` depends on it.

## §1 — The decision this executes

**A comment is removed by its author, and by nobody else** — not by a team
admin, not by the issue's assignee, not by the project owner. `RFC 034` `§2.2`
decided there is **no moderation path**, and that is a decision, not a gap to
fill. A removal is **permanent**: there is no tombstone and no *"deleted by"*
marker, because threading is out of scope so no reply can dangle (`§4.2`).
**Deleting a comment deletes the record of it** — `§3` accepted that
consequence when it declined to duplicate the comment into `issue_events`.

## §2 — The routes

`RFC 034` `§5.4`: **one path, two methods** —
`…/issues/{iid}/comments/{cid}/delete`, **`GET` confirms and `POST` deletes**.
That takes `app.rs` to **71** `.route(` registrations, from the 70 `COM-002`
leaves (69 measured 2026-12-10). **Re-measure; do not trust this line.**

**The interstitial is required and already exists.** `requirements.md §17.4`
and `RFC 010` require a server-rendered confirmation for a destructive action
that is **not reversible through the interface**, and this one is not. Use
`components::confirmation::render_delete_confirmation` — its signature as of
`ae97fc9` is

```rust
render_delete_confirmation(
    user: CurrentUser, entity_name: String, consequence: String,
    confirm_action: String, cancel_href: String,
    hidden_fields: Vec<(String, String)>, unread_count: i64,
) -> Html<String>
```

— and `handlers/projects.rs`'s `delete_confirm` is the call site to read
first. **This screen is `SCR-33`**; `COM-004` adds it to the screen table.

**`hidden_fields` is empty for this route.** There is no `client_updated_at`
to carry: `RFC 034` `§5.3` decided a comment has no lock token, and inventing
one here would create the second lock surface the RFC refused.

**The consequence line must say what is true** — the comment is removed and
the record of it goes with it. Not *"this cannot be undone"* alone; say what
is lost. It is copy, so it goes through `peisear-i18n` and its vocabulary
guard, and `page_title_scan.rs`'s hardcoded `MessageKey::all()` length will go
red again — update it from the runner, with a provenance comment, as
`COM-002` and `PERM-002` both did.

## §3 — Authorization, and the one thing to get right

**Both methods apply the same check, and the check is the author's identity**,
through `COM-001`'s author-scoped storage call. **A non-author must get the
same answer a non-existent comment gets** — `NotFound`, not a refusal that
confirms the comment is there. That is why `COM-001` scopes the `DELETE` in
SQL rather than comparing in the handler, and the precedent is
`projects::delete_confirm`, whose doc comment exists to explain that its `GET`
must match its `POST` exactly.

**The `GET` must not be laxer than the `POST`.** A confirmation page served
to someone whose `POST` will be refused is the confusion series `078` spent
two units removing.

**And the write access check still applies underneath**: the comment lives on
an issue, so reaching the route at all requires what `COM-002` requires.
Author-only is narrower, and stays narrower.

## §4 — The control

The removal control renders **only on the actor's own comments**, for the same
reason `PERM-002` existed: a control that refuses is worse than no control.
Thread the comparison in the renderer from data the page already has — the
comment's `author_id` and the current user's id — and **do not add a storage
call to a component**.

## §5 — How to prove it

Extend `crates/peisear-web/tests/issue_comments.rs`; no new file.

1. **An author removes their own comment** — `GET` renders the interstitial,
   `POST` removes the row, the page no longer shows it.
2. **A non-author gets `404` on both methods**, not `403`, and the comment
   survives. Assert both methods and assert survival.
3. **A team admin who is not the author is refused** the same way — the
   no-moderation decision, asserted rather than assumed.
4. **The control is absent on other people's comments and present on your
   own**, both halves, as `PERM-002`'s tests do it. Assert on structure
   (the action path), never on translated copy.
5. **The interstitial is a `GET` that writes nothing** — a second `GET`
   leaves the comment there.
5b. **One assertion carried in from `COM-002`'s round 2, added here
   2026-12-11 because this unit already owns control visibility on this
   card**: the comment *form* is hidden in **edit mode** and the comment
   *list* is not (`(can_write && !editing)` in `IssueDetailPage`). That
   behaviour shipped with no test — the architect planted the gate away and
   every suite stayed green — so assert both halves on the edit URL, beside
   your own control-visibility test. One `GET`, two needles.
6. **Non-vacuity**: plant the author predicate away and confirm tests 2, 3
   and 4 fail red naming themselves. Revert, say so.
7. **`cargo clippy --workspace --all-targets -- -D warnings`**,
   `cargo fmt --check`, the workspace suite, `cargo test -p peisear-i18n`,
   and the markup-reading gates — real exit codes, captured, never
   `| tail`'d.
8. **Say what you did not check.**

## §6 — What this unit is not

- **No moderation path, and no admin override.** `RFC 034` `§2.2`.
- **No tombstone, no "deleted by" marker, no soft delete.** `§4.2`.
- **No edit control.** `§4.1`.
- **No `issue_events` row for the deletion**, and no notification.
- **No retention or purge job.** `§4.3`.
- **No requirement or specification edit.** `COM-004` owns the documents.
- **It does not bump a version, tag, or publish.**

## §7 — Reporting

Its own review-request package, a directory with a `README.md` as its entry
point. Report the `.route(` count, the status each actor got on each method,
how the control's visibility is decided and where, the plant that proved the
author scope real, every gate's real exit code, and what you did not check.
**Append the commit and the job-level CI result before relaying the path** —
working rule 14.
