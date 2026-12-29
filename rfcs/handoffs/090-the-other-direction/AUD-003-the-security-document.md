# `AUD-003` — The security document

**Round 1. Eight corrections plus one paragraph the owner authorized.**
`docs/security/hardening.md`, 233 lines. Rows **18–24, 42**.

## Read this first

**Nothing in this unit is a vulnerability, and nothing here changes a
query, a token, a route or a policy.** Every item is a sentence that
describes the product incorrectly. The underlying security properties all
hold and are test-backed. If your measurement suggests otherwise on any
row, **stop and report it to the architect before committing anything** —
that would be a different kind of finding with a different timeline, and
this repository is public.

## What is wrong

**Row 18 — `:64-66`, the SQL-injection argument, three sentences and all
three fail.** It claims every query uses `?N` placeholders, that string
interpolation occurs nowhere, and offers *"a grep will confirm this."*
Production queries use **bare `?`** since `0.75.0`; **five** storage files
build query text with `let query = format!`; the grep now disconfirms the
claim.

What is true, and what the replacement should say: `NFR-SEC-001` is
narrow and correct — *"String interpolation **of user input** into SQL
MUST NOT occur"* — and that still holds. What `format!` inserts is a
**dialect-selected static predicate**, never user data, and
`placeholder_order` (`crates/peisear-storage/src/placeholder_order.rs`)
is a standing guard that every production query's placeholders read
left-to-right as bare `?`, with `dialect.rs` excluded by name. The
document widened its own requirement and then argued from the widened
version. **Write the narrow claim and name its guard.**

**Row 22 — `:128-133` quotes a query that does not exist.** The block is
presented as *"From peisear-storage::projects::update"* with `?3`/`?4`
and `updated_at = CURRENT_TIMESTAMP`. The real query at
`crates/peisear-storage/src/projects.rs:170-176` is:

```rust
let query = format!(
    r#"
    UPDATE projects
    SET name = ?, description = ?
    WHERE id = ? AND owner_id = ?
      AND {}
    "#,
```

Bare `?`, no `updated_at` (a trigger owns it), and a dialect predicate in
the `{}`. Quote the real thing or stop quoting.

**Row 19 — `:75`** calls `board.js` *"the one piece of hand-written
JS"*, inside the **XSS** section, which then argues about the safety of
that one file. There are **five** shipped scripts and `search.js` loads
on every page. The argument needs to cover what ships, not one fifth of
it.

**Row 20 — `:111`** states the JWT payload **is** `{sub, email, iat,
exp}`. `crates/peisear-auth/src/jwt.rs:64-83` has **five** fields: the
fifth is `ses`, carrying `#[serde(default)]` and the comment *"`SES-001`
(`RFC 024` §4.3): the session generation this token was issued under."*

**Row 21 — `:20-21` and `:112-114`** say a lost token is mitigated by
rotating `JWT_SECRET` and short TTL. Since `SES-001`, **logout revokes
server-side**: `handlers/auth.rs:190` calls
`users::advance_session_generation(&state.db, rid.as_str())`. The
mitigation is stronger than the document claims.

**Row 24 — `:172-176`** names SQLite and PostgreSQL on the refuse-to-start
path. MariaDB hits the same path.

**Row 23 — `:60-145`, the eight-subsection *What peisear does*, omits two
`Implemented` requirements.** `NFR-SEC-008` (`:3855`, no credential in
`argv` in a documented procedure, `strace`-confirmed against a real
server) and `NFR-SEC-009` (`:3882`, secrets are not printable, six named
redaction tests plus `secret_debug_scan` over the whole tree) are both
**`Implemented`** and appear nowhere. Add a subsection for each.

**Row 42 — `:18-19`, and it is the inverse direction in miniature.** The
threat model's second bullet says the local-user adversary is *"mitigated
by the systemd hardening directives, **not by peisear itself**"*.
`NFR-SEC-008` has contradicted that since `0.78.0` — its rationale is
literally that *"`argv` is readable by other local users"*, and peisear's
own documented procedures now keep credentials out of it. Correct the
parenthetical.

## The paragraph the owner authorized

`### Access control at the query level` describes `(owner_id,
project_id)` scoping and calls it *"defence in depth: two separate layers
have to fail"* — and explains it **purely as insurance against a
forgetful handler**. It never names the adversary it actually defends
against: **the authorised colleague**, a logged-in team administrator.

Eight `NFR-PRIV-*` entries defend against exactly that adversary, several
at **P0**. The one that states the boundary is **`NFR-PRIV-003 —
Administrative authority excludes personal data`** (`Implemented`), with
`NFR-PRIV-004` (*API is the security boundary; UI is not*),
`NFR-PRIV-005` (*Defence in depth at the storage layer*) and
`NFR-PRIV-008`'s automated authorisation regression tests behind it.

**Name the adversary in that section and cite `NFR-PRIV-003`.** One
paragraph edited. Do **not** add a bullet to the threat model, and do not
add a new section: the threat model stays at three bullets. The defence
is already described; what is missing is who it is a defence against.

**Why this is safe to publish, since the repository is public:** every
property here is `Implemented` and test-backed, so this documents a
defence the product **has**. It is not a disclosure. If while writing it
you find a case the scoping does **not** cover, that is the opposite
situation — stop, and report it to the architect rather than writing it
down.

## Acceptance criteria

1. Rows 18–24 and 42 each read true against the tree, each verified at the
   source file and line named above.
2. `:64-66` states `NFR-SEC-001`'s **narrow** property — interpolation of
   *user input* — and names `placeholder_order` as its guard. It does not
   claim interpolation is absent, and it does not invite a grep that
   disconfirms it.
3. `:128-133` either quotes `projects.rs:170-176` exactly as it stands or
   carries no quotation.
4. *What peisear does* has a subsection for `NFR-SEC-008` and one for
   `NFR-SEC-009`.
5. `### Access control at the query level` names the authorised colleague
   and cites `NFR-PRIV-003`. The threat model still has **three** bullets
   in *takes seriously*, with `:18-19`'s parenthetical corrected.
6. `cargo test -p peisear-web --lib` green after the last edit.
7. **No file under `crates/` is modified by this unit.** If one needs to
   be, that is a finding, not an edit.

## Out of scope

Database-level encryption — **declined on the record** by the owner,
2026-10-11, and the threat model's *Data at rest* bullet already states
the decision and names volume encryption as the control. Leave that
bullet alone except where row 24's backend list touches it.
