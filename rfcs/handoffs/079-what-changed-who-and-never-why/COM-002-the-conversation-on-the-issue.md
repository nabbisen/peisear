# `COM-002` — The conversation on the issue

**Governing RFC**: [`rfcs/accepted/034-what-changed-who-and-never-why.md`](../../accepted/034-what-changed-who-and-never-why.md)
— accepted by the owner 2026-12-10. `§2.2` is who may read and write, `§2.3`
why it lives on the issue, `§5.4` the route, and `§7.1` the requirement this
unit must satisfy.
**Series**: [`079`](README.md). Depends on `COM-001`; `COM-003` depends on it.

## §1 — Where it goes

**On `SCR-11`, the issue's own screen** — a new `<section class="card …">` in
`crates/peisear-web/src/components/issues.rs`, in the same shape as the
sections already there. **As of `ae97fc9` the three nearest models are at
`:1963`, `:1975` and `:2041`**; verify at source, and note that `PERM-002`
edited this file after `RFC 034` measured it, so **`§1.5`'s description of the
page is older than the file**. The RFC calls the conversation *"a fourth
section"*; **count them yourself and report what you found** — working rule 6.

`RFC 034` `§2.3`: a communication sits **inside the work**, so it reaches a
reader through the surface the issue already has. **No new screen.**

**What it renders**: each comment's author, its instant, and its body, oldest
first, from `COM-001`'s list function — one query per page. Plain text, with
`min-w-0` and `break-words` so a pasted URL cannot tear the card (the
`LAYOUT-004` family is what that protects against; find how its siblings do
it rather than inventing classes). **No JavaScript**, per `DEC-021` — the
no-JS path is the only path this unit ships.

**No markdown rendering, and no HTML passthrough.** The body is user text and
is escaped like every other user value on this page. `peisear-i18n`'s
vocabulary guard covers *copy*, never user data — so the labels you add go
through it and the body never does.

## §2 — The write

**One route**: `POST …/issues/{iid}/comments`. `RFC 034` `§5.4`: validate,
insert, `303` back to the issue. That takes `app.rs` from **69** `.route(`
registrations to **70** — measured 2026-12-10 with
`grep -o "\.route(" crates/peisear-web/src/app.rs | wc -l`; `COM-003` adds
the second. **Re-measure rather than trusting this line.**

**Authorization is delegation, and this is the whole reason this series waited
for `078`.** The route calls `access::writable_project` — the helper series
`078` introduced — and **defines no second rule**. `FR-COM-001`'s own words:
*"The comment routes MUST apply the same access check as the issue's own
mutation and read routes, and MUST NOT define a second rule."* Reading the
conversation needs only read access, so the section renders for anyone the
issue renders for.

**What the write must not do** (`RFC 034` `§5.3`):

- **It must not advance `issues.updated_at`.** `COM-001` holds the property;
  this unit must not reintroduce it by touching the issue row on the way past.
- **It takes no `updated_at` stamp.** No hidden `client_updated_at` field, no
  `Guarded`, no `409` path. A new row cannot conflict with a stale read.
- **The issue page stays a read.** The `GET` gains a query, never a write.

**Validation**: the body is bounded at the 10,000 characters the description
field already carries (`FR-COM-001`). **A refusal must preserve what the user
typed** — `FR-COM-001`'s acceptance names
`a_body_over_the_limit_is_refused_and_the_input_is_preserved`, and a form that
loses a long comment on refusal fails this unit. An empty or whitespace-only
body is refused the same way.

**The i18n keys** you add — the section heading, the field label, the submit
control, the refusal messages — go in `en.rs`, `message.rs` with a doc comment
naming this unit, the fixture locale's exhaustive match, and
`MessageKey::all()`. **`page_title_scan.rs` hardcodes `MessageKey::all()`'s
length (764 as of `ae97fc9`) and will go red.** Update it from the runner's
own failure message, never by hand, with a provenance comment in the file's
existing style — `PERM-002` did exactly this one unit ago and is the model.

## §3 — How to prove it

New test file `crates/peisear-web/tests/issue_comments.rs`. **It will need a
line in `.github/CONTRIBUTING.md`'s `DEC-007` block and a matching `run:` job
in `.github/workflows/test.yml`** — `dec_007_fs_scan` and `dec_007_ci_scan`
will both go red until it does, exactly as they did for `PERM-001`. Run those
scans; editing what a gate reads means running that gate.

1. **`a_comment_renders_on_the_issue_page_oldest_first`** — `FR-COM-001`'s own
   acceptance clause.
2. **`a_body_over_the_limit_is_refused_and_the_input_is_preserved`** — the
   other clause. Assert the typed text is still in the response.
3. **`a_user_who_cannot_reach_the_issue_gets_the_same_404_for_its_comments`** —
   the concealment `FR-TEAM-004` already requires, applied to the new route.
4. **Delegation, asserted as behaviour and not as structure**: an actor the
   issue's own write routes refuse is refused here too, with the same status
   series `078` established — and an actor they accept is accepted here.
   Working rule 13: the evidence is the response.
5. **The issue's `updated_at` is unchanged** across a comment write, asserted
   through the route and not only in storage.
6. **Non-vacuity**, per the series' standing expectation: plant the missing
   access check, confirm the refusal tests fail red naming themselves, revert,
   say so.
7. **The gates that read rendered markup**, because this unit adds markup:
   the browser checks `PERM-002`'s package names, plus `touch_target` and
   contrast. Working rule 3.
8. **`cargo clippy --workspace --all-targets -- -D warnings`**,
   `cargo fmt --check`, the workspace suite, `cargo test -p peisear-i18n` —
   real exit codes, captured, never `| tail`'d.
9. **Say what you did not check.**

## §4 — What this unit is not

- **No removal control, no delete route.** `COM-003` owns those; a comment
  with no delete control is the correct intermediate state.
- **No edit affordance of any kind.** `RFC 034` `§4.1`.
- **No `issue_events` row, no notification, no `kind`.** The series README
  says why each.
- **No threading, no reply control, no mention parsing, no search indexing.**
- **No `/api/*` change.**
- **No requirement or specification edit.** `COM-004` owns the documents.
- **It does not bump a version, tag, or publish.**

## §5 — Reporting

Its own review-request package, a directory with a `README.md` as its entry
point. Report the section count you measured on the page and where you placed
the conversation, the `.route(` count before and after, each test's result
line, the `MessageKey::all()` figure the runner gave you, the plant that
proved the access check real, every gate's real exit code, and what you did
not check. **Append the commit and the job-level CI result before relaying
the path** — working rule 14.
