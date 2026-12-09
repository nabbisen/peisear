# RFC 033: The API nothing calls

**Status**: **Accepted** 2026-12-09 by the owner — "Accepted." — on the document
as proposed the same day, **with no amendment before acceptance**.
*Accepting it authorizes `§2`'s decision and the three obligations `§2` attaches
to it.*
*Proposed 2026-12-09 by the architect.*
*The **scope** was authorized separately, earlier the same day: the owner chose
"rider first, then cut" when asked what a bare "Authorized." authorized. That
settled **whether** this happens and **in which order**; this acceptance settles
**what** happens. **Neither is the cut**, which is exit criterion 7 and a third
decision still outstanding.*
*This is release-cycle entry criterion 1 for `0.78.0`'s rider, recorded in
`ROADMAP.md`'s *What ships next* row authorized 2026-12-08.*
*Short by intent. Criterion 1's own words: **"An RFC may be as short as its
decision."***
**Author**: the architect. **Supersedes nothing.**
**Proposes no requirement**, and `§3` says why rather than leaving it unsaid.
**Related**: `MDB-008` (the precision pair, series `075`), `MDB-001`
(MariaDB's query bodies), `PG-004` `§3` (the age-in-days equivalence),
`RFC 029` (only a check keeps a document honest).

## §1 — What is actually there, measured at source 2026-12-09

`peisear-storage::issue_events::days_since_last_status_change_per_in_flight_issue`
is `pub`, 81 lines including its doc comment (`issue_events.rs:70`–`150`), and
**nothing calls it**. Four occurrences in the whole workspace, each read rather
than counted by shape: the definition, one rustdoc intra-doc link in the
module header (`:10`), and two prose cross-references in sibling modules
(`project_health.rs:72`, `user_burnout.rs:123`). Its sibling in the same module,
`in_progress_seconds_for_issue`, has **2** real call sites, so the module itself
stays either way.

`peisear-storage` is published: **68 versions on crates.io, latest `0.77.0`**,
and **3 reverse dependencies — `peisear-notify`, `peisear-web` and `peisear`,
all at `0.77.0` and all this project's own** (re-measured 2026-12-09 against the
crates.io API, not carried from the row). So it is a callable published API with
no third-party caller anywhere.

**And the framing this rider was scheduled under is wrong, which changes the
argument rather than the conclusion.** `ROADMAP.md`'s unscheduled row says the
function *"still carries the precision pair `MDB-008` removed next door"*,
which reads as a straggler left behind by a sweep. **There was no sweep.**
Measured across every production `.rs` file in the workspace — comment lines
separated from SQL, because the first count of this included comments and was
three times too high:

| Site | Shape of the value | Can second-truncation change an answer? |
|---|---|---|
| `project_health.rs:155`–`156` | per-row age **ordered against other rows** | **It did** — this is the one `MDB-008` fixed, to `MICROSECOND`/`NOW(6)` |
| `personal_metrics.rs:376` | `>= ?` day threshold inside `SUM(CASE …)` | No — shifts a day-scale boundary by under a second, and no row identity is attached to the compared value |
| `personal_metrics.rs:574` | same shape | No |
| `user_burnout.rs:175` | one `MAX(…)` aggregate | No |
| `issue_events.rs:136` | **this function**: per-row `(issue_id, days)` | **It is the shape that broke** — and it has never been wrong, because nothing calls it |

So `TIMESTAMPDIFF(SECOND, …, NOW())` survives at **three live production sites
besides this one**, `MDB-008` changed exactly **one** query, and it changed that
one because its values were *ordered against each other* — not because the pair
is wrong everywhere. Each of the three live sites was read, and none of them
orders or equality-compares two of these values.

**That leaves this function as the only remaining site whose shape is the one
`MDB-008` fixed.** It returns a `days` value per issue id — the thing a caller
would sort, which is exactly how the staleness basis came to name the wrong
issue. It is latent rather than live for one reason only: there is no caller.

The remedy is **three** tokens, not the two the row claims: `SECOND` →
`MICROSECOND`, `NOW()` → `NOW(6)`, and `86400.0` → `86400000000.0`.

## §2 — The decision

**Delete `days_since_last_status_change_per_in_flight_issue`.** Not fix it.

Both options are cheap, so cost does not decide this and must not be the
argument. **Design does.** Fixing it would make a function nothing calls return
a more precise number nothing reads, and would leave the project maintaining a
fourth MariaDB query body — one of three per-backend `#[cfg]` arms — against
every future change to the event schema, the dialect seam and the precision
convention, forever, for an API with no caller inside the workspace and no
caller outside it. **Keeping a dead API correct is paying maintenance for
something nothing uses**, which is what *less is more* forbids. Deleting it is
also the answer that does not drag an audit behind it: "apply the same fix"
quietly implies the other three sites should be swept too, and `§1` measured
that they should not.

**What the deletion must carry with it**, because a deletion that leaves
dangling references is worse than the function:

1. The module header's rustdoc intra-doc link (`issue_events.rs:10`) must be
   rewritten, not merely unlinked — the `rustdoc-links` CI job reads it.
2. The two prose cross-references (`project_health.rs:72`,
   `user_burnout.rs:123`) cite this function as the place the age-in-days
   equivalence is explained. They must name a surviving site instead. A citation
   that resolves to nothing is the document-honesty family, and a code comment
   is not exempt from it.
3. `CHANGELOG.md` records it as a **public API removal** under `Removed`, with
   the reason, under `0.78.0`.

**This is a breaking change to `peisear-storage`'s public surface**, and it is
recorded as one even though the measurement says no third party is affected. The
version is pre-`1.0`, where a minor bump may break; the honesty of the changelog
entry does not depend on who is reading it.

## §3 — Requirements: none, and why

No requirement is proposed. `RFC 029`'s principle is that only a check keeps a
document honest, so the absence of one here is stated rather than passed over:

**The property worth keeping is about the *shape of use*, not about text, and a
source scan cannot read it.** "No per-row age that a caller may order is
computed with second precision" is the real rule. The three surviving sites use
the identical SQL text (`TIMESTAMPDIFF(SECOND, …, NOW())`) and are measurably
harmless, so any grep that catches the hazard also catches them, and any grep
narrow enough to spare them catches nothing. A gate that must be suppressed at
three of four matches is not a gate.

Writing one anyway would be this project's own named failure of shipping a rule
it has not seen fail. The durable record is this RFC's `§1` table instead — the
first place the population is stated with each site's shape rather than implied.

## §4 — What this RFC does not do

- **It does not change any live query.** The three surviving
  `TIMESTAMPDIFF(SECOND, …, NOW())` sites are measured harmless in `§1` and are
  left exactly as they are. Sweeping them is not authorized, not needed, and
  would be the scope growth the stopping rule exists to prevent.
- **It does not touch `in_progress_seconds_for_issue`** or anything else in
  `issue_events`. The module keeps its writer and its one live read helper.
- **It does not re-open `MDB-008`.** That fix is correct and this document
  depends on it.
- **It does not propose a precision convention for the crate.** If one is ever
  wanted it is its own subject, and `§3` says why a check could not enforce this
  one.

## §5 — Bounds

- **The call count is a workspace measurement**, by name across every `.rs` file
  in `crates/`, test files included — four occurrences, each one read. It cannot
  see a caller outside this repository; what stands in for that is the crates.io
  reverse-dependency measurement, which is a statement about **published crates
  that declare a dependency**, not about anyone's private tree.
- **No query in `§1`'s table was executed in preparing this RFC.** Each row is
  the shape of the SQL and of the Rust that consumes it, read at source. The one
  row that is a measurement of behaviour — `project_health.rs`'s — is
  `MDB-008`'s own, against a real server, and is cited rather than repeated.
- **"Harmless" in `§1` means the truncation cannot change the value a caller
  acts on**, for the three sites as they are consumed **today**. It is not a
  guarantee about a future caller, and `§3` is explicit that nothing enforces it.
