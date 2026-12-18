# Changelog

All notable changes to peisear are documented in this file. **This file holds
the current series only**; older series are archived under
[`changelog/`](changelog/) and linked at the end. How release notes are written
and found is in
[`docs/development/changelog-and-releases.md`](docs/development/changelog-and-releases.md).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Security

- **Six types stopped being one careless `{:?}` away from a log line.**
  None was leaking today; closing a hazard while it is still cheap is the
  point, the same reasoning `0.50.0` applied to the database URL and the
  session-signing key. `Config` (`jwt_secret`), `SmtpConfig` (`password`),
  `User` (`password_hash`), `RegisterForm`, `LoginForm` and
  `ChangePasswordForm` (`password` fields) no longer derive `Debug` — each
  now hand-writes it, printing `[redacted]` in the credential's place.
  `SmtpConfig` is `pub` in a crate this project publishes: a downstream
  consumer's own `tracing::debug!(?config)` would have printed an
  operator's SMTP password, and can no longer. A standing check now fails
  the suite if a seventh such type ever derives `Debug` again, by field
  name or by holding one of these types directly. **What this does not
  change**: a handler that formats a raw `String` it was handed is
  outside what a type's own `Debug` can prevent — the capture test that
  already watches for exactly that stays in place, unretired.

## [0.79.0] — 2026-12-12

**Two things ship together, and the smaller one is the one to act on first.**
peisear could record what changed on an issue and who changed it, and had
nowhere to record **why** — so this release adds a conversation to the issue.
Building it meant writing down which roles may write to an issue at all, and
that is where a hole turned up: **a team viewer could create, edit, re-status
and delete issues in any project of a team they belong to.** The specification
has said since the baseline that a viewer cannot mutate team content; the
routes only ever checked whether the caller could *reach* the project. It is
fixed, it is described under **Security** below, and **operators running
0.78.0 or earlier with multi-member teams should upgrade.**

**The conversation itself is deliberately small.** A comment is plain text,
bounded at the same 10,000 characters the description field already carries.
Whoever may modify an issue may comment on it; whoever may read the issue may
read its comments; the author may remove their own, behind the same
confirmation screen every irreversible action in this product already uses.
There is no editing, no threading, no mentions, no kinds, no digests and no
notification — and two of those absences were decided twice, because a
notification trigger and a `kind` column were both written into the design and
then **withdrawn before any code existed**, on the owner's review of them
against this project's own philosophy.

**A comment does not touch the issue it is on.** Adding one leaves
`updated_at` byte-for-byte unchanged, so a conversation cannot make an issue
look edited, cannot disturb an optimistic-lock token, and cannot become a
second answer to *what happened to this issue*. That property is held by a
test, and the test was proved non-vacuous by planting the violation into the
insert and watching it fail.

### Added

- **A conversation on every issue.** The issue detail screen carries a
  *Conversation* card: every comment in chronological order with its author
  and time, and — for anyone who may modify the issue — a box to add one.
  Comments are plain text, trimmed, refused when empty, and bounded at 10,000
  characters; a refused comment re-renders the page with the draft still in
  the box rather than discarding what was typed. Comments are **not editable**
  (`FR-COM-001`, `RFC 034` §2.1, §4.1.)
- **Removal, by the comment's author, behind a confirmation screen.** A
  comment's author — and nobody else, team administrators included — may
  remove it, and the removal is confirmed on a server-rendered screen first,
  because it cannot be undone and nothing of the comment survives it. There is
  no tombstone and no "deleted by" marker: the row is gone. The author scope
  lives in the SQL `WHERE`, not in a comparison the next handler could forget
  to copy, so a non-author's attempt finds no row and reads as `404` rather
  than a refusal that would confirm the comment exists. (`FR-COM-002`,
  `RFC 034` §4.2; screen `SCR-33`.)
- **One new table, on all three backends.** `0026_issue_comments.sql` adds
  `issue_comments` to SQLite, PostgreSQL and MariaDB — the first migration
  since `0024` whose shape is identical on all three — with `ON DELETE
  CASCADE` from both the issue and the author, verified against real
  PostgreSQL and MariaDB servers in CI rather than assumed from the SQL.

### Security

- **A team viewer could create, edit, re-status and delete issues in any
  project of a team they belong to.** The roles are specified to carry
  increasing restriction on mutation, and the matrix in the specification says
  a viewer may do none of those three; every issue write route authorized
  through a check that asks whether the caller can **reach** the project, never
  what they may do in it. A viewer's deletion also cascaded to sub-issues, so
  the blast radius was a subtree rather than a row. **Personal projects were
  never affected.** Fixed by scoping the check to write access in the same
  place the read check already lives — one helper, one grep that shows every
  write route — and by no longer rendering write controls to an actor the
  server would refuse, since a control that refuses is worse than no control.
  **20 tests now pin it**: every write route, by form and by JSON, from the
  board, the list and the detail page, refused for a viewer and still
  available to a member and to a personal project's owner.
  `requirements.md §10.68` records how it was measured and what was observed;
  `FR-TEAM-002` moves from `Implemented` to `Met since 0.79.0` with the gap
  stated rather than quietly closed. (`RFC 035`, series `078`.)

### Changed

- **Write controls are no longer rendered to users who cannot use them.** On
  the issue list, the board and the issue detail screen, a viewer now sees the
  content and none of the controls that would have refused them. This is half
  of the fix above rather than a separate piece of polish.

### Internal

- **`peisear-notify`'s `postgres` and `mariadb` features are exercised by a
  test that runs.** Both compiled and neither was ever executed: CI ran the
  default `sqlite` build only, and the crate is published with both features
  selectable. The dispatch suite now runs against real PostgreSQL and MariaDB
  servers in CI, and a missing `DATABASE_URL` is a failure rather than a
  silently skipped test — a skip nobody sees is indistinguishable from a pass.
- **The overflow sweep now posts a comment before it measures.** The
  browser-rendered gate builds its own fixture, and a new card that the
  fixture never populates is swept only in its empty state. The fixture posts
  a comment carrying an unbroken 64-character run from a user whose display
  name carries one too, so the card is measured adversarially in both fields
  at every width the gate checks.
- **The specification scan's area census gains its first new functional
  area.** `Issue conversation` is the first segment added since that census
  was written, which moved a boundary in the scan that had never moved before.

### Documentation

- `requirements.md` gains **§4.17 — Issue conversation** (`FR-COM-001`,
  `FR-COM-002`), the five amendments `RFC 034` carried (event capture's
  subject and one stale cross-reference, retention's limits, the *Comments*
  row leaving the deferred table, and the structural rows), and
  **§10.68**, the compliance-gap entry for the permission gap above.
- `external-design.md` gains **`SCR-33`** and a *Conversation section* under
  the issue detail screen, with both new routes in its own route table.
- The getting-started walkthrough names the conversation among the issue
  page's parts, in the text and in the screenshot's alt text, and
  `issue_detail.png` is regenerated — the only screenshot this release
  changes.
- **§10.25's own register row is corrected.** It claimed, in the present
  tense inside a row closed at `0.33.0`, that the overflow gate's fixture
  *"carries an unbroken run in every user-text field"* and that its list *"is
  eighteen pages"*. Both halves had moved, and the architect cited the row as
  current authority before checking it. The row now anchors both claims to the
  release that earned them and stops carrying a derived number in prose.

### What this release does not do

- **No notification, and no new channel.** A comment wakes nobody. Every
  notification this product sends today repeats something the *Me* screen
  already states, so a cooldown costs a repetition; a conversation's fact is
  visible nowhere else, so the same cooldown would drop the only signal
  silently. That asymmetry is recorded as a later increment's question rather
  than answered here.
- **The event log was not widened.** A comment is not an `issue_events` row;
  that table's `CHECK` constraint is untouched, and no table was rebuilt.
- **No retention policy is introduced.** `§6.4` now says plainly that
  user-written content is not an audit-oriented log and has no retention
  period, and names `issue_comments` as outside its subject. The open P2
  question that section carries stays open and untouched.
- **Comments are not searchable, not threaded, have no kinds, and cannot be
  edited.** Each is deferred by name in `§11` rather than left unsaid.
- **Two test flakes remain, and the release says so rather than claiming a
  clean suite.** One is a log-capture race in the smoke suite under
  parallelism; the other is a connection-pool acquire timeout at fixture
  setup, which turned a CI job red once during this release on a tree that was
  not at fault. The full suite passes, and it passed here — but a suite that
  can need a retry is a gate nobody should cite, so both are written down in
  `ROADMAP.md`'s *Unscheduled work* as the next release's first candidates
  rather than left as a remark in a review.

## [0.78.0] — 2026-12-10

**Contention, answered once instead of three ways.** When two people saved the
same thing at the same time, what peisear told them depended on which database
it was running against. On MariaDB a collision could surface as a raw error
`1020`, compensated for by a silent retry nobody could observe. On PostgreSQL a
blocked write **waited indefinitely** — there was no lock timeout set anywhere.
On SQLite the five-second busy timeout expired and the result was an opaque
`500`; `SQLITE_BUSY` was classified nowhere in the codebase at all.

None of that breached a requirement. `NFR-CONC-001` and `NFR-CONC-006` govern
what happens when a client's lock token **does not match** — they say nothing
about contention preventing a write from completing in the first place. **It
was the absence of a decision rather than a broken promise**, which is a
smaller thing and a different thing to fix.

This release makes the decision once: **one stated isolation level on every
backend that has one, and one answer to the caller — `503` with
`Retry-After`.** The compensation that existed to paper over the divergence is
deleted rather than extended, because once the divergence is gone there is
nothing left for it to compensate for.

Two other things ship with it. **The backup page stopped teaching the unsafe
form of a command in one section while teaching the safe form in another**, and
the default backend's backup procedure — the only one almost every operator
actually runs — is now executed by CI rather than merely published. And **one
public function nothing has ever called is removed**.

### Added

- **Contention has one answer: `503` with `Retry-After: 2`.** A lock, busy or
  `innodb_lock_wait` timeout that runs out is now classified on all three
  backends and answered deliberately, on both the HTML and `/api/*` surfaces —
  the API body carrying a new stable error code, `service_unavailable`. A `503`
  says *nothing went wrong, we could not finish, and this is when to ask
  again*; a `500` says *something broke and we do not know what*. Those are
  different sentences and the product had only been able to say the second one.
  The retry value is two seconds rather than the five the caller already
  waited: a `Retry-After` equal to the timeout reads as *wait exactly as long
  as we just made you wait*. (`NFR-CONC-009`, `RFC 031` §6.)
- **One stated isolation level, set explicitly rather than inherited.** Guarded
  transactions now run at `READ COMMITTED` on PostgreSQL and MariaDB, declared
  by the code that opens them instead of being whatever the vendor happened to
  default to. SQLite has no isolation level to set. This was measured rather
  than assumed, including the ordering: PostgreSQL refuses to change a
  transaction's level once it has run its first query, and MariaDB refuses to
  retarget a transaction already open — so its level is set on the connection
  *before* `BEGIN`, which is why that backend takes its own connection. Setting
  the same statement *after* `BEGIN` on MariaDB left the snapshot unchanged and
  error `1020` still fired; that difference was found on a real server, not
  reasoned about. (`NFR-CONC-008`, `RFC 031` §3.)
- **The default backend's backup procedure is now proved, not just printed.**
  A CI job runs `backup.md`'s own SQLite commands — the "Online backup",
  "Restore" and "Cold backup" sections, the `.backup` call, the key file's
  copy and the directory `cp -r` pair — against a real database file and reads
  the row back. PostgreSQL's and MariaDB's procedures were each already
  exercised by a job; the default backend, the one every released archive and
  container image builds against, was the unproved one. (`NFR-REL-013`,
  `RFC 032`.)
- **A `DATABASE_URL` that carries no password is now handled, and proved
  separately.** The password-stripping procedure is exercised against **two**
  URL shapes against a real server: one carrying a credential, which must stay
  out of `argv`, and one carrying none, where the procedure must leave the
  environment alone instead of exporting the username as a password and
  overriding a `.pgpass` or peer-auth setup that already worked. The
  password-less case asserts on the environment rather than on `argv`, because
  for that shape `argv` is clean either way and an `argv` check would have
  passed without testing anything.

### Security

- **A documented procedure no longer puts the operator's password in `argv`.**
  `backup.md`'s PostgreSQL section told operators to run
  `pg_dump "$DATABASE_URL"`, which places the password in the process list —
  readable by other local users — and in shell history. Its MariaDB section
  had already used `MYSQL_PWD` and explained why. One published page was
  teaching the hazard and the remedy in adjacent sections. The PostgreSQL
  section now builds a password-stripped connection string and supplies the
  credential through `PGPASSWORD`. **The credential's absence from `argv` was
  confirmed with `strace -e trace=execve` against a real server**, for both
  the dump and the restore, rather than inferred from reading the script.
  (`NFR-SEC-008`, `RFC 032`.)

### Changed

- **On PostgreSQL, a blocked write now fails after five seconds instead of
  waiting forever.** Guarded transactions set `lock_timeout = '5s'`. This is a
  behaviour change in its own right and not only a side effect of the `503`
  above: before this release a write blocked behind another transaction's lock
  had **no bound at all** on this backend, so the request hung for as long as
  the lock was held. It now gives up at five seconds and the caller is told to
  retry. The number matches SQLite's existing `busy_timeout` rather than
  introducing a second one to justify separately.
- **On MariaDB, guarded transactions run at `READ COMMITTED` instead of
  `REPEATABLE READ`.** The practical effect is that error `1020`
  (`ER_CHECKREAD`) — a consistent-read error that MariaDB's default level plus
  `innodb_snapshot_isolation` could raise on a real collision — stops arising.
  **The optimistic lock does not depend on the isolation level**, which was
  measured rather than asserted: it is a conditional `UPDATE`, and a row-level
  conditional update is atomic at every isolation level — if the row moved, the
  `WHERE` fails and nothing is written. So the level was free to be chosen for
  consistency across backends rather than for safety.
- **The silent `1020` retry is deleted.** It had one definition and nine call
  sites, five in `user_capacities` and four in `sprints`, and logged nothing —
  an operator could not distinguish a deployment that never retried from one
  retrying on every request. With the isolation level stated, the condition it
  compensated for does not occur, so the compensation goes rather than gaining
  the logging it lacked. Deleting machinery was the point, not a bonus.
- **API clients that treat every 5xx alike will now see `503` where they saw
  `500`.** This is the one externally visible contract change in the release:
  `§9` of the external design specification gains a row, `§8.4` gains the
  `service_unavailable` error body, and both are additions rather than
  alterations — no existing status code, route or error body changed meaning.

### Removed

- **`peisear_storage::issue_events::days_since_last_status_change_per_in_flight_issue`.**
  A public function with **no callers anywhere in the workspace**. This is a
  breaking change to a published crate's API surface and is recorded here for
  that reason, which is the whole of why it needed the owner's approval rather
  than being a tidy-up.
  **Nothing has ever read a wrong answer from it**, because nothing read it at
  all — but it was the only remaining site carrying the shape that actually
  broke: a `TIMESTAMPDIFF(SECOND, …, NOW())` age computed **per row and then
  ordered against other rows**, whose one-second granularity made the
  staleness basis name the wrong issue at `0.77.0`. It was wrong in exactly
  that way for its whole life. Three live sites still use the same pair and
  none of them can be harmed by it — two are `>= ?` day thresholds inside a
  `SUM(CASE …)` and one is a single `MAX(…)` aggregate, so no per-row age is
  ever compared with another. **There was no sweep this function was left
  behind by**: `MDB-008` changed exactly one query, the one whose ages were
  ordered. Its own documentation also named a consumer it did not have:
  it claimed to serve long-stale detection, which computes staleness inline in
  its own query and never called this function.
  **Repairing it was the alternative and was declined on design, not cost**
  (`RFC 033` §2): both options were cheap. Fixing it would have made an
  uncalled function return a more precise number nobody reads, and kept a
  fourth MariaDB query body alive against every future change to the event
  schema and the dialect seam. Keeping a dead API correct is paying maintenance
  forever for something nothing calls.
  **Measured before being described as a risk**: `peisear-storage` has exactly
  three reverse dependencies on crates.io — `peisear-notify`, `peisear-web` and
  `peisear`, all of them this project's own — and `peisear` itself has none. No
  third party depends on this crate.

### Documentation

- **`observability.md` no longer tells you to page yourself for normal load.**
  Its HTTP-error-rate guidance said *"a 5xx spike is the signal"*, which after
  this release would wake someone up for contention the product answers
  deliberately. It now separates `500` from `503`, says which to alert on
  per-event and which only as a sustained rate, and records the asymmetry that
  comes with the change: only request paths classify contention, so the
  background snapshot tick still logs the same underlying condition at `error`
  while requests log it at `info`.
- **`scaling.md`'s contention lever says what happens when the timeout runs
  out.** The page advised tuning `busy_timeout` so contention *"waits instead
  of failing"* and never said what failing looked like. It now names the `503`
  and the fact that its **rate is the measurement** that answers this page's
  own question — whether write concurrency has outgrown the backend — and
  records that the five-second bound is no longer SQLite-only.
- **`backup.md`'s password guidance is stated once**, under its own heading,
  rather than explained a second time inside the PostgreSQL section, and its
  shared sentence is now true of both backends it covers.
- **Both specifications are amended at this release, and `external-design.md`
  needed it most.** Three amendments — the new error body, the new status row,
  and the contention message as a fixed text — were owed by a change that
  never touched that file. They were found at the cut by the specification
  sweep, by asking which entry's *subject* the release had changed rather than
  which entry it had edited.

### What this release does not do

- **`NFR-REL-013` ships `Partial`, deliberately.** One line of `backup.md`
  remains unproved: the "Offsite rotation" `rsync` to a placeholder remote
  host. Proving it would mean inventing a real offsite target in order to
  demonstrate nothing peisear-specific. The requirement says so in its own
  status rather than claiming to be closed, and whether that line should
  instead be **removed** — on the project's own ranking that an invisible gap
  beats an oversold one — is an open question, not an oversight.
- **The specification sweep did not come back clean, so `§10.34` stays open.**
  It found seven things, and four of them were nobody's unit: a verification
  limit that had been false for fifty-eight releases while a **P1**
  requirement rested on it, that requirement's own status, a file-size
  measurement five releases stale whose trend had reversed, and the three
  `external-design.md` amendments above. That register closes after two
  consecutive clean sweeps. This is not one of them.
- **`NFR-REL-004` is still `Partial`**, now resting on one limit instead of
  two. The surviving one is that the suite passes **single-threaded** — 41 run
  lines in CI pin the thread count — so a developer running `cargo test`
  without `--test-threads=1` does not reproduce the run the gate performed.
  Whether a pinned-concurrency run satisfies that requirement's clause in full
  is left as the entry's open question rather than answered at a cut.
- **`NFR-MNT-004`'s drift is recorded rather than acted on.** The share of
  source files over 500 effective lines moved from 12.1% to 13.9% across five
  releases, reversing the direction the entry's `P3` was argued from. It stays
  `P3` on a restated basis — the three files that crossed are two test files
  and the one module they test, and this release caused none of it; the figures
  at `0.77.0` were already identical.
- **No migration, and nothing a user looks at changed.** No screen, route,
  template, static asset or on-screen copy was touched, which was measured
  rather than assumed and is why the documentation screenshots were not
  regenerated.
- **Carried, unfixed, and each for a stated reason**: `scaling.md`,
  `background-jobs.md` and `guides/README.md` remain silent about MariaDB
  rather than wrong about it; `TestDatabase`'s `Drop` still leaks throwaway
  databases and can manufacture local failures that CI does not see;
  `placeholder_order` still cannot read test files; `peisear-notify`'s
  `postgres` and `mariadb` features are still untested; the
  `proc-macro-error2` future-incompatibility warning is still emitted; and the
  documentation site's deployment is still wedged.

## [0.77.0] — 2026-12-08

**A backend an operator cannot find is not a backend.** MariaDB's storage layer
shipped at `0.75.0`: its own migration set, a third implementation of the
`dialect` seam, and a CI job against a real server. What it did not have was a
way in. `mariadb` appeared **0** times in `install.md`, `first-run.md` and
`README.md`, so the only people who could run it were the people who had read
the source.

Its CI job also ran the storage layer alone. This release made CI **derive** the
test population from `cargo metadata` instead of reading a hand-written list,
and that one change ran all of `peisear-web`'s integration suites against a real
MariaDB for the first time. **It found eleven pre-existing production defects,
every one shipped at `0.75.0` and invisible until the population ran.** Nothing
here is a regression; the release is what made them visible.

### Added

- **A documented install path for MariaDB.** `install.md` and
  `configuration.md` now carry it, with the version range declared and the
  environment variables documented where configuration is documented — the
  conditions `RFC 021` `§3` requires before a configuration may be described at
  all. The command resolves today against the published crate.
- **The per-backend test population is derived rather than remembered.**
  `RFC 030`: CI reads the integration targets from `cargo metadata`, refuses an
  empty derivation, invokes each target explicitly and accumulates failures
  instead of stopping at the first. PostgreSQL's own population had been a
  hand-written copy of the same 35 targets — exactly what `RFC 021` `§3`
  condition 3 prohibits, in that condition's own CI. Both backends now derive it.
- **The documented MariaDB install command is now walked by CI**, not merely
  published. A job installs the binary with
  `--no-default-features --features mariadb`, runs it from outside the
  repository against a database of its own, registers, and asserts an
  authenticated page — the bar `NFR-REL-011` sets for every install path this
  project documents, and the same one the PostgreSQL path has had to clear
  since `0.59.0`. This release documented that path and briefly did not walk it;
  the release was held until it did.
- **A backup story for MariaDB, with its commands proved rather than typed.**
  `docs/operations/backup.md` gains a MariaDB section and the requirements
  register gains `NFR-CMP-008`, on the terms `NFR-CMP-007` set for PostgreSQL.
  A new CI step runs **the page's own commands** against a real server on every
  push — dump, build the restore target the way the page tells an operator to,
  restore, confirm a known row reads back — on the precedent `CON-004` set when
  PostgreSQL's section was written.

### Fixed

- **Seven call sites emitted SQL MariaDB does not accept.** Five `ON CONFLICT`
  upserts needing `ON DUPLICATE KEY UPDATE`, two `ESCAPE` clauses whose
  backslash needed doubling, and the placeholder sites behind them. Production
  defects on a backend whose storage layer had already shipped.
- **Two triggers had never fired on this backend.** MariaDB accepts
  `BEFORE UPDATE OF <columns>` but honours it only when one of the named columns
  is the *first* assignment in the `SET` list. So on MariaDB a calendar edit
  could write `planned_end_at` before `planned_start_at` with no error, and a
  sub-issue could be re-parented past the nesting rule — both validations
  silently absent rather than failing loudly. The triggers are now unconditional,
  with their bodies unchanged.
- **A losing concurrent write was answered a server error instead of a
  conflict.** MariaDB raises `1020` (`ER_CHECKREAD`) where the other backends
  raise nothing, and it was translated nowhere, so a user who lost a race saw a
  500 rather than the conflict the optimistic-lock contract promises.
- **The staleness basis named the wrong issue about one request in five.** A
  project-health table reported *“Newer issue”* as the oldest in-flight work.
  Bare `NOW()` truncates to the whole second and `TIMESTAMPDIFF(SECOND, …)`
  truncates its result again, so two issues created 1.1 s apart computed the
  **same** age, and a query with no `ORDER BY` let the engine's scan order pick
  the basis. Five rounds had recorded this as a flaky test. It was not.

### Changed

- `dialect.rs` gained the per-backend escape clause and the retry primitives the
  `1020` translation needs; the shared comparison behind the health basis now
  compares raw ages rather than whole days, which removes the same tie on every
  backend rather than only the one where it was visible.
- `RFC 028` carries two dated corrections. `§2.4`'s verification of
  `BEFORE UPDATE OF` was wrong — both its observations were single-column
  updates, which is what a broken implementation also produces — and `§3`'s
  first reason for preferring that syntax over a `<=>` guard is inverted: the
  guard is the correct, order-independent implementation.

### Documentation

- `architecture/crate-boundaries.md` enumerated the storage crate's Cargo
  features as `sqlite` and `postgres`. The third has existed since `0.75.0`, so
  the page a reader checks to understand the crate did not know the backend
  existed. Corrected, with a MariaDB paragraph and a capability-table row.
- Two live counts deleted from that page's prose, where this project's own rule
  is that counts do not belong in prose. One of them could not be reproduced
  from any target, which is the reason for the rule.

### What this release does not do

- **The release archives and the container image still do not carry this
  backend.** The documented path is `cargo install` with
  `--no-default-features --features mariadb`.
- **`scaling.md`, `background-jobs.md` and `guides/README.md` still describe
  only PostgreSQL** when they name a backend past SQLite. They are silent about
  MariaDB rather than wrong about it, and silence is the better failure of the
  two.
- **The `1020` retry is silent.** It retries without logging, so an operator
  cannot see contention happening, and an exhausted retry budget still answers a
  500 — at parity with SQLite's own expired `busy_timeout`, which is why it is
  recorded rather than claimed fixed here.
- **One guard cannot see test files.** The check that bans positional
  placeholders in production query text excludes test files by design, so the
  same defect shape can still enter through a harness.

## [0.76.0] — 2026-12-05

**Only a check keeps a document honest.** The previous release's own final
sweep found four documents asserting something false about themselves. None of
them was careless work, and every one had survived every earlier release. What
they had in common is that **no check read any of them**, so each had exactly
one reader — a person going through it by hand at a release — and that reader
missed all four.

This release gives three of those documents a reader, and fixes a fourth check
that was reading the wrong thing.

### Added

- **The external design specification is now read by something.** Until this
  release nothing in the source tree referenced it at all: a search of every
  Rust file returned **zero** mentions, against **79** for the requirements
  register. Three separate defects had come from that silence — a field frozen
  for three releases, a release candidate claiming in three places that the
  document owed nothing, and a sentence describing *“the two backends”* while a
  third was being added. The new check asserts that both specifications say
  which release they cover and that it is the version actually being built.
  Tried against history, it fails at exactly the two releases where that went
  wrong, and raises no false alarm on the releases where it did not.
- **The rule that a series may not start work before its governing design
  document is accepted is now checked.** It had been stated in prose, met by
  hand, and asserted by the same person it constrains. Its first subject is the
  file that introduced it, and it is not exempt from itself.

### Fixed

- **A release tag could fail the build of a commit that came before it.** The
  changelog check listed every tag in the repository and required each to have
  notes, without asking whether a tag was even reachable from the commit under
  test. When a queued job started running after a new release had been tagged,
  it checked a future tag against an older tree and failed a commit that was
  never wrong. This was **found and reported by the implementing team**,
  including the confirmation that no tag had been moved — which is the first
  thing a reader fears. A tag is now skipped only when it genuinely descends
  from the commit being tested.
  The narrower repair matters: simply ignoring unreachable tags would have
  stopped checking `0.2.0`, which sits on early history and whose notes exist
  only in an archive file — leaving that archive free to be deleted silently.
- **Eighteen dead links inside the changelog archives.** The link check read
  the main changelog's own links but never followed the links *inside* an
  archive, so every relative path carried along when a section was archived
  pointed nowhere. All eighteen are repaired, pinned so they cannot rot again;
  six cited a document this repository has never contained and are now plain
  text rather than links to nothing.
- **A dependency that had been withdrawn by its author** was carried in the
  lockfile through three releases, recorded each time and fixed by none of
  them. It is transitive — nothing here asks for it directly.

### Changed

- The changelog check now accepts a release's notes in an archive once that
  release is out, which is what makes the project's own archiving rule
  satisfiable. The one case this newly permits, and the window it leaves, is
  written down beside the rule rather than left for a later reader to discover.

### Documentation

- The requirements register's record of its own checking machinery was wrong,
  and wrong **because of this release**: it described the specification scanner
  as four rules with 39 tests, where this release's own work makes it five and
  51. Both figures were re-counted by running the tests, not by searching the
  source. A third figure in the same sentence was re-measured and left alone —
  it was already right, and checking only the obvious file would have reported
  it as stale.

### What this release does not do

- **Nothing here changes anything a user can see.** No screen, route, status
  code, copy string or API contract is touched. That is a real cost and it is
  recorded rather than argued away: a release of checks is justified here by
  four measured failures in a single release and one that reached the main
  branch, not by a general preference for guards.
- **One proposed check was deliberately not written.** Requiring each
  specification's change history to carry a row for the current release was the
  obvious companion to the check that was added. Measured across five releases,
  both documents already had that row every single time, so it would have
  caught nothing in 69 releases and was declined on that evidence.
- **MariaDB remains implemented and unsupported**, unchanged from the previous
  release and by the same four conditions.

## [0.75.0] — 2026-12-05

**A third database, and the truth about the second.** peisear has been able to
run on PostgreSQL since `0.59.0`. Its own front page said it could not — *“not
yet a supported configuration”* — and kept saying so for fifteen minor
versions while the requirements register recorded the opposite. This release
repairs that sentence, makes the contradiction impossible to repeat, and adds
a third backend: MariaDB.

**MariaDB runs, and it is not a supported configuration.** That is not
hedging; it is the project's own definition. `RFC 021` says a backend is
supported when four things are true, and the one that matters most here is
that CI must exercise it *on the same population it exercises the default
on*. MariaDB's CI job runs the storage crate's own tests against a real
`mariadb:11` server — every migration applied from scratch, all eleven
trigger rules proved red and green, the lock token advancing — but not the
thirty-five end-to-end suites PostgreSQL has run against since `0.56.0`. The
other three conditions are unmet by the same deliberate choice: no published
archive, no container tag, and nothing in the getting-started guide that
reaches it. So the code is there, the register says so plainly, and the
documentation does not invite you to run your data on it yet.

### Added

- **A MariaDB backend**, selectable at build time with
  `--no-default-features --features mariadb`: a third migration set, a third
  implementation of the six items the storage dialect seam carries, the same
  five validation codes raised through `SIGNAL SQLSTATE`, and a CI job that
  proves them against a real server rather than a mock.

### Fixed

- **`README.md` no longer denies that PostgreSQL is supported.** The sentence
  was true when it was written at `0.56.0` and false from `0.59.0`. It now
  points at the install guide for how to run it instead of restating a status
  that belongs to the register — and two further statements of the same
  staleness, both in `docs/architecture/crate-boundaries.md`, went with it,
  including a test count that had been wrong since the suite closed the gap it
  described.
- **A data-corruption hazard, before it could ever ship.** Adding MariaDB
  meant discovering that it has no placeholder numbering at all: `?` is
  positional, where SQLite's `?2` and PostgreSQL's `$2` name an argument slot
  wherever they sit in the query. Twenty-six places in the code relied on
  that. The obvious port would have failed loudly at ten of them and, at
  sixteen, bound the wrong value to the wrong column while erroring at
  nothing. **No shipped release was ever wrong** — both existing backends
  address by number — but the fix landed as its own release-blocking change,
  ahead of any MariaDB code, with a test at every one of the twenty-six sites
  that fails if the values are reordered.
- **Two measured figures in the requirements register that had gone stale
  four releases ago**: the migration range and the per-directory counts, both
  wrong since `0.71.0` and both missed by the four cuts in between. They now
  read 23, 24 and 24, measured from the directories themselves.

### Changed

- **No document may deny a backend's support while the register says it is
  implemented.** This is now a mechanical rule rather than a habit: it reads
  the register's own governing status word, is generic over any backend named
  there, and names the register entry in its own failure message. It was
  written against the broken `README.md` and watched failing before the fix
  landed.
- **Every production query's placeholders now read strictly left to right**,
  one order on all three backends, with a guard so the twenty-seventh site
  cannot reintroduce the old shape.

### Documentation

- `docs/development/migrations.md` records that its own expiry condition was
  met at `0.59.0` — `migrations-postgres/` is append-only, and no shipped
  migration's checksum has ever changed, measured rather than assumed.
  `migrations-mariadb/` carries the same rule from its first file.
- The security hardening note on data at rest now covers all three backends,
  none of which offers transparent data encryption in the builds peisear uses.
- The placeholder guard now documents what it **cannot** see: it reads literal
  query text, so a placeholder a function returns and a call site interpolates
  is outside it. The limit is written down rather than left to be discovered,
  because a guard whose boundary is unstated reads as a guarantee it does not
  give.

### What this release does not do

- **It does not ship MariaDB to anyone who installs peisear normally.** Every
  published archive, the container image and a plain `cargo install peisear`
  still build SQLite only.
- **It does not let you choose a backend at runtime**, and it does not add a
  second container tag or archive set. Those were considered and refused, with
  reasons, in `RFC 026` `§6` and `RFC 028` `§6`.
- **It does not convert an existing database to another engine.** There is
  still no migration path from SQLite to PostgreSQL or MariaDB, and nothing
  here starts one.
- **It does not close two gaps it found.** The notification crate's PostgreSQL
  feature is exercised by nothing in CI — three of its tests fail under it
  today and no run notices — and its MariaDB feature is in the same position.
  And the integration test harness cleans up its scratch databases with a
  fire-and-forget task that can lose the race against process exit, leaking
  them on a developer's own server. Both are recorded rather than fixed.

## [0.74.0] — 2026-12-03

**The upgrade an operator can actually follow.** `0.73.0` taught peisear to
say which release it is. Its own upgrade guide then gives you two
instructions, and this release is what happened when both were tried.

The first says to read the `version` field on the startup log line. The field
was there and you could not search for it: peisear coloured its log output
whether or not anybody was watching, so in a file or a journal the text
`version=0.74.0` was never one piece of text — invisible escape codes sat
between the word and the number. It reads correctly to a person and matched
nothing. The second points at a *Per-version notes* section that announced it
was empty, had four entries, and called `0.10.1` *"this release"* —
sixty-four minor versions after that stopped being true.

### Fixed

- **The version in the log can now be found by searching for it.** peisear
  colours its log when a person is watching a terminal and writes plain text
  when anything else is reading — a file, a journal, a log collector, a script.
  `grep "version=0.74.0"` now does what the upgrade guide says it does.
  Nothing about the line itself changed: the version is still the first thing
  on it.

### Documentation

- **The upgrade guide's *Per-version notes* section is gone, and points at the
  release notes instead.** It claimed to be empty while holding four entries,
  and the newest of them described `0.10.1` as the current release. The guide
  already told you twice to read the release notes for every version you skip;
  this was a third copy of that instruction, and the one nobody had maintained.
  **Nothing is lost**: everything those four entries said is in this file and
  its archives, in more detail — including the one upgrade in the whole
  history that genuinely needed an operator's attention, `0.38.0`, which
  dropped a column and changed the order issue lists are shown in, and whose
  own notes run to ninety-four lines.

### What this release does not fix

- **Nothing checks that the log is still coloured for a person.** The check
  that matters is covered: if peisear ever goes back to colouring output that
  nothing is watching, the test that greps for the version fails. The other
  direction — losing colour in a terminal — would be caught by nobody, and is
  left that way on purpose, because it costs a convenience rather than an
  instruction you follow.
- **The version is still not visible in the interface.** You can ask the
  binary or read the log; a signed-in user cannot see it on a screen.
  Unchanged from `0.73.0` and still a separate piece of work.
- **The documentation site has not published since 18 November**, and is
  stuck in a hosting state its own interface refuses to clear. What you are
  reading in the repository is current; the site is nine releases behind.
- **There is still no way to move existing data from SQLite to PostgreSQL** —
  no converter, and no `peisear migrate`.

## [0.73.0] — 2026-12-02

**The instance that cannot say what it is.** peisear's own upgrade guide tells
you to read the CHANGELOG entry for every version you skip — and nothing
peisear shipped would tell you which version you were on. `--version` and
`--help` printed nothing: they **started a web server**, served, and never
exited. The version survived only in the name of the archive you downloaded,
which `tar xzf` throws away.

It says so now, in the two places that matter: every start writes the version
on its first log line, and the binary answers `--version` and `--help` without
starting anything.

### Added

- **`peisear --version` and `peisear --help` print and exit.** `-V` and `-h`
  too. Neither starts a server or binds a port, so you can ask a binary what
  it is *before* you run it — which is what the upgrade guide needs you to be
  able to do.
- **Every start names the version in its log.** The first line now reads
  `starting peisear version=0.73.0 database=… addr=…`, so a running instance
  records which release it is without anyone having to remember to ask. This
  is the half that matters for upgrades: a flag tells you about a binary you
  still have and thought to ask about, and the log tells you about the
  instance that is actually running.

### Changed

- **A mistyped argument is refused instead of ignored.** `peisear --vrsion`
  used to start a server as though nothing were wrong, which is the worst of
  the available behaviours because it looks like success. It now prints what
  it did not recognise, names the two arguments it does understand, and exits
  with a failure status.

### Documentation

- **The first-run guide no longer opens by telling you to build from source.**
  All three install paths send you there, and two of them have no Rust
  toolchain, no workspace directory, and a server already running. It now
  starts where you actually are. The ~10-minute first-build warning moved to
  the build-from-source page, which is where the people who will wait those
  ten minutes are.
- **The install guide mentions the two questions peisear asks on first run**,
  which the README had promised and the deeper guide left out — and says where
  they do *not* appear: in the container, whose input is not a terminal.
- **The install guide says your choice of install path commits that
  installation's data to SQLite.** It already told you which option reaches
  PostgreSQL; it did not tell you the choice is one-way, because PostgreSQL
  here is a second backend to start fresh with rather than something you can
  convert to afterwards.
- **Internal identifiers are gone from the two pages people read first.**
  `RFC 018`, `§10.48`, `SUP-001` and `RFC 017 §4` meant nothing to a new
  reader; they are plain sentences now, or links to the page that explains the
  thing.
- **The upgrade runbook says how to find out which version you are upgrading
  from** — ask the binary, or read the log line.

### What this release does not fix

- **The version is not visible in the interface.** You can ask the binary or
  read the log; a signed-in user cannot see it on a screen. That is a separate
  piece of work with translation and design consequences.
- **The log line's version is awkward to match exactly.** peisear colours its
  log output even when it is being written to a file or a journal, so an exact
  `grep version=0.73.0` does not match, although the line reads correctly to a
  person. A one-line change would fix it; it is a decision about how the
  product presents itself and has not been made yet.
- **The upgrade runbook's per-version notes still stop at `0.10.1`.** The
  guide asks you to read what changed in each version you skip, and that
  section of it has not been maintained since; this CHANGELOG and its archives
  are the complete record.
- **There is still no way to move existing data from SQLite to PostgreSQL** —
  no converter, and no `peisear migrate`. Unchanged from before, and repeated
  here because this is the release that tells you the choice is one-way.

## [0.72.0] — 2026-11-28

**The password a user can change.** `0.71.0` made *Log out* genuinely end
every session on every device, and its own notes had to say that this was **a
partial remedy and not the missing one**: ending sessions answers a stolen
*credential*, and nothing in this product answered a stolen *password* —
whoever knew it signed straight back in. There was no way to change a
password anywhere in peisear, and no requirement asking for one.

There is now. Settings gains a **Change password** section, placed second,
right after Profile. You enter your current password and a new one; every
*other* device signed in as your account is signed out immediately, and the
browser you used stays signed in. The screen says so **before** you use it,
not afterwards.

### Security

- **You can now change your password from Settings, without being
  signed out.** Enter your current password and a new one; every
  *other* device signed in as your account is signed out
  immediately, and the one you used to make the change stays
  signed in. `0.71.0` let you end every session if you thought your
  password had been seen; this is the other half — whoever knew
  that password no longer can.

### What this release does not fix

- **There is still no way to reset a forgotten password.** Changing
  one requires signing in and knowing the current password; someone
  locked out entirely still has no path back in. That is a separate,
  larger piece of work, recorded as a requirement but not yet built.

## [0.71.0] — 2026-11-27

**The session that can be ended.** Until this release, pressing "Log out"
removed your browser's own copy of the credential and did nothing else. **The
credential itself kept working** — for the rest of its week-long life, on
every page and every API route — so anyone who still held a copy still held
the account. There was nothing on the server to end, and no setting an
operator could use to shorten it.

**Nothing caught it, because the check that was supposed to prove logout
worked never asked the question.** It logged out and then asked for a page
**with no credential at all**, and found it was refused. That proves the
browser forgot. It never asked whether the credential had stopped working.

**Logging out now ends the session on the server**, for every account that
credential belonged to and on every device signed in as it, immediately. The
account menu says so beside the control, rather than leaving it to be
discovered on another device. Signing back in works straight away, and
upgrading signs nobody out.

### Security

- **Pressing "Log out" now actually ends the session, everywhere.**
  Until now, it only removed the browser's own copy of the
  credential — anyone who still had it (a copied cookie, a browser
  left signed in) could keep using it for the rest of its normal
  week-long lifetime. Logging out now invalidates that credential on
  the server, immediately, on every device signed in as that
  account.

### Changed

- The account menu now says, next to "Sign out", that it ends
  sessions on every device — the one thing about logging out that
  used to be a surprise.
- Signing in again right after signing out works immediately, with
  no delay.

### What this release does not fix

- **There is still no way to change or reset your password.** No
  screen in the product does it. Someone who thinks their password
  has been seen can now genuinely end every session this account
  holds, which is worth having and is **not** the thing that is
  missing — whoever knows the password can sign in again straight
  away.
- **Signing out is all or nothing.** There is no list of the devices
  signed in as you, and no way to end one of them while keeping
  another. Ending a session ends them all.
- **Upgrading does not sign anybody out.** A credential issued by
  the previous version keeps working until it expires or until the
  next sign-out, on purpose: an upgrade that logged out every user
  of every self-hosted instance would be a worse surprise than the
  one this release removes.

## [0.70.0] — 2026-11-26

**The colour the browser actually paints.** Four releases taught this
project's own checks to read colour out of the source: a class name, a
family of theme colours, a stylesheet rule, a border setting. **Every one of
them reads what was written down. None of them asks the browser what colour
ended up on the screen** — and the project had already learned, on a
navigation bar that read as visible in the file and was invisible in a real
window, that those two answers are not the same.

**This release asks the browser.** Every page the product's own test
fixture can build is now rendered at five window widths and the real colour
is read back out of the picture, for text and for the outline of a control
alike. **It found one place where a reader would have struggled**: the
highlighted half of the board/list switch on a project. Everything else it
flagged was a colour this project had already looked at, decided about, and
written the reason down for — which is the result that says the new check is
measuring the product rather than arguing with it.

### Fixed

- **Four releases taught the specification's own static check to read a
  class name or a stylesheet rule for colour contrast. None of them
  ever asked a browser what colour it actually painted.** A new
  check now renders every page the product's own test fixture builds
  and reads the real colour back — covering both text contrast and
  the contrast of a control's own border and focus outline together,
  in one pass. It found one real site this way: the selected view on
  a project's board/list toggle read below the readable threshold,
  fixed by reusing the same highlighted-tab look already used
  elsewhere in the product rather than inventing a new colour.
- The one list naming which two sites are deliberately excluded from
  the contrast check now has a single home that both the specification
  check and the new rendered check read, instead of being duplicated.
- **These release notes start a new series, so the previous ten move
  out.** `0.60.0` to `0.69.0` are now in
  [`changelog/0.60-0.69.md`](changelog/0.60-0.69.md), moved
  word-for-word, and this file holds `0.70.0` onward. The move was
  checked by comparing the moved text against the previous release's own
  copy of it: 959 lines, identical to the byte.

### What this release does not fix

- **The new check sees only the pages the test fixture can build.** Four
  situations the product can really be in — a finished sprint with no work
  in it, a team with no projects, an unassigned item, a day with nothing
  planned — cannot be set up by that fixture, so no colour on those screens
  has been looked at this way. Known, written down, and the reason the older
  source-reading checks stay in place rather than being replaced.
- **A tick in a checkbox is not measured by anything.** Once a checkbox is
  ticked, the filled square is what a reader sees as its edge, and the new
  check deliberately steps past the edge it had when empty. The filled
  square itself is measured by no check. It was measured by hand for this
  release and is comfortably readable; what is missing is something that
  keeps watching it.
- **Fading text by fading the whole element is still unreadable to both
  checks.** Nineteen places in the product dim a piece of text by dimming
  everything inside it, which neither the source check nor the new rendered
  one can account for.
- **The lines around cards and panels are still treated as decoration**,
  the previous release's decision, left exactly where it was rather than
  quietly reopened by a new check that could now reach them.
- **A documentation check cannot see links written on internal items**, and
  two such links are broken today. Not caused by this release and not fixed
  by it — a check whose reach is narrower than its name.
- **The smaller text and size items remain**: seventeen pieces of small
  print still at 12px, nine links invisible until pointed at, and the
  small-control size tier.
- **One requirement still says its own evidence does not hold.** The
  human-language explanation on the health view is implemented and the test
  meant to prove it does not really test it. The status says *unverified*
  and stays that way.
- **Moving release notes into an archive breaks the links written inside
  them.** A link written in a release note points at a path from this file's
  position; once the note moves one directory deeper, it no longer resolves.
  **Four links in the notes moved this release are broken by the move**
  (twice to the install guide, once to the build guide, once to the previous
  archive), and **three in the previous archive have been broken the same way
  since it was written on 1 November** and went unnoticed. The rule for
  these archives says a moved note is moved word-for-word and an archive is
  never edited after it is written, which is exactly what makes the breakage
  unavoidable without changing that rule — so the links are left broken,
  counted and reported here rather than quietly repaired. Nothing checks for
  this, which is the other half of the problem.
- **Two earlier releases' tags do not point at their notes.** Every release
  tag is supposed to carry a link to the notes for that exact version, so
  that someone landing on the tag can find them. `0.68.0`'s and `0.69.0`'s
  carry nothing. They are left alone on purpose — those versions are already
  published, and changing a published tag is worse than the gap it closes.
  This release's tag carries the link.
- **The documentation site has not published since 18 November**, stuck in a
  hosting state its own interface refuses to cancel.

## Earlier series

Older release notes are archived, one file per series of ten minor
versions:

- [0.60 to 0.69](changelog/0.60-0.69.md)
- [0.50 to 0.59](changelog/0.50-0.59.md)
- [0.40 to 0.49](changelog/0.40-0.49.md)
- [0.30 to 0.39](changelog/0.30-0.39.md)
- [0.20 to 0.29](changelog/0.20-0.29.md)
- [0.10 to 0.19](changelog/0.10-0.19.md)
- [0.1 to 0.9](changelog/0.1-0.9.md)
