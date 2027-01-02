# Changelog

All notable changes to peisear are documented in this file. **This file holds
the current series only**; older series are archived under
[`changelog/`](changelog/) and linked at the end. How release notes are written
and found is in
[`docs/development/changelog-and-releases.md`](docs/development/changelog-and-releases.md).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.89.0] — 2027-01-02 — the P0 nobody has pressed Tab on

**If you move through this product with a keyboard, a button was invisible
when you reached it.** Filled buttons drew their focus ring in their own fill
colour, so the ring sat on the button instead of standing out from it. On the
one that was measured — the email opt-in *Yes* — that ring came to
**1.81:1**, where **3:1** is the floor. You could tab onto it and not be able
to tell you had. It now rings at **7.42:1**, in the full-strength colour every
other focusable control in this product already used.

**One rule, eight variants, one measurement — and the numbers above belong to
that one measurement.** The repair covers all eight filled button styles
because the cause is structural, each one overriding the ring with its own
hue, not because eight were checked. `1.81:1` and `7.42:1` are
`btn-primary`'s, on its own background. What carries to the others is the
*colour*: after this change a focus ring no longer depends on the button's
fill at all, and that colour was measured at **17.21:1** and **14.05:1**
against this product's two page backgrounds when the same repair was made to
form controls at `0.70.0`.

**One live button was repaired without being measured, and it is the delete
confirmation.** This product renders exactly two of the eight filled styles:
`btn-primary`, in 44 places, and the solid `btn-error` on the *Delete* button
of the confirmation step. The new keyboard check walks three flows — opening
an issue and coming back, editing a field and cancelling, marking a
notification read — and **none of them is a destructive flow**, so it never
reaches that button. Its ring is repaired by the same rule and by the
reasoning above; it is **not** covered by the check, and measuring it is the
first thing scheduled after this release rather than something this release
claims to have done.

**The reason it lasted 19 releases is that the check could not see it.** This
product has had a rendered contrast gate since `0.70.0`, and it measured
focus rings by **asking a control to focus itself** and reading the four
form-control selectors it was written for. Neither half reaches a button:
`el.focus()` does not set `:focus-visible`, which is what a browser uses to
decide whether to paint a keyboard ring at all, and a button was never in the
selector list. The gate now **presses a real `Tab`** and measures whatever
the keyboard actually lands on — **82 buttons and links across three flows**
(opening an issue from the list and coming back, editing a field and
cancelling, marking a notification read). `:focus-visible` matched **82 of
82** under a real `Tab` and **none of 82** under the old method, which is the
measurement that explains the gap rather than merely asserting it.

**The accessibility requirement that covers keyboard operation is now
implemented rather than audited.** It had said since `0.27.0` that every
primary flow must be completable from the keyboard, and nothing had ever
exercised it with one.

**A count this requirement had borrowed from its neighbour is corrected.** It
described itself as covering *four flows*, a number that belonged to a
different requirement with a different set of flows overlapping it in exactly
one member. It has three, and the six other places in the specifications that
say *four flows* correctly — about that neighbour, or about the four
destructive flows that gained a confirmation step at `0.25.0` — were checked
and left alone.

**Two statements this project had published about its own stylesheet were
wrong, and both are corrected in place rather than quietly replaced.** The
`0.70.0` repair's comment claimed buttons already rang in `currentColor`;
they do not, and the eight filled variants were exactly the case it could not
see. The governing design note for this release claimed the painted ring came
from the browser and existed nowhere in the stylesheet; it comes from the
vendored sheet, which is why the repair is a stylesheet rule and not a
workaround.

**No requirement is added or removed** — the register stays at **184**
entries. Appendix A's accessibility row moves to **10 implemented** and **1
divergent**, and the non-functional totals to **70** and **3**, re-summed from
every entry's own status line rather than adjusted by the difference.
`§10.69` records the gap itself, so a reader of this document's findings
register meets it where such things live.

**What this release deliberately is not.** No new colour and no new theme
value — the ring reuses a strength the product already drew on a checkbox.
No screen, route or wording changes, which is why the external design
specification is untouched. No new gate file: the check that already exists
grew the population it should always have had. And no audit of screen-reader
announcement, which this requirement has never covered and still does not.

## [0.88.0] — 2026-12-31 — a question that is still open

**This is the first release in five with something you can see.** A comment on
an issue can now be marked as a **question**, and a question has a closing
condition of its own: it starts *asked*, and someone closes it explicitly as
**Answered** or **Withdrawn**.

**You mark it when you write it.** The comment form carries an *Ask this as a
question* checkbox, unchecked by default. Nothing infers a question from your
words — the checkbox is the only input, so a question mark in the body changes
nothing, and an unticked box leaves a plain comment.

**Closing is always an action, never a side effect.** Posting a later comment
does not close an earlier question, and it does not advance the issue's
`updated_at` — the guarantee commenting already carried at `0.79.0`, extended
to the two closing actions themselves. A test holds that byte for byte, and it
is sharp enough to catch a move inside the same second.

**A marked comment carries a badge — Question, Answered or Withdrawn — and
never says *closed*.** That word belongs to the issue's own lifecycle, and a
question that is *closed* on an issue that is *open* is a sentence nobody
should have to interpret. The two closing words also carry a distinction worth
having: a question that stopped mattering is **withdrawn**, not answered.

**A question's state and the issue's status are independent.** An asked
question on a `done` issue and an answered question on an `open` issue are both
ordinary. The state says *this sentence has been answered*, never *this work is
finished*.

**Whoever may modify the issue may close any question on it**, not the asker
alone. Comment permissions already follow the issue's own, and this release
adds no rule beside them.

**No indicator reads it** — not now, and not as an omission for a later release
to fill in. Conversation is refused as an indicator input, and a question
waiting for an answer is a signal a person reads, not a measurement something
scores you on.

**What this release deliberately is not.** No second comment kind and no `kind`
column. No mentions, no threading, no digests, no notification when a question
is asked or answered, no editing, and no search over comments. The storage is
**one nullable column** on `issue_comments`, added by migration `0027`,
byte-identical across the SQLite, PostgreSQL and MariaDB directories.

**Two requirements are added** — `FR-COM-003` (a comment may carry a question
state) and `FR-COM-004` (closing a question is explicit, and names how) —
taking the register from 182 entries to **184**. `requirements.md §11`'s
deferred *kinds* narrows to *kinds other than `question`*; every other kind a
comment might carry stays deferred.

**One older number is corrected.** `§10.1`'s `DEC-030` sentence called the
shipped health set *"the five-indicator set"* and `Dependency tightness` *"a
sixth indicator"*. There are six, so it would be the seventh. The decision
itself — ship without an indicator that has no data model behind it — is
unchanged; only its arithmetic was wrong, and it was wrong on the day it was
written rather than having gone stale.

**Three published statements that a shipped control was planned are
corrected.** `external-design.md`'s inbox screen listed *Mark all read*, the
silence-resume banner and the email opt-in prompt as **Planned (RFC 003)**,
and annotated two of them `← planned` in the layout sketch. All three ship:
the routes are live, the banner and the opt-in prompt landed at **0.24.0**,
and each is pinned by a named acceptance test. The requirements register had
already been fixed — `REQ-001` moved two of the three off *Specified (RFC
003)* at **0.40.0** — so the same claim was repaired in one half of the source
of truth and left standing in the other for 48 releases. *Mark all read* is
dated no further than *Implemented*, because the release that first satisfied
its hidden-when-nothing-unread half was not established and is not asserted.

**And `SCR-04`'s layout box was torn.** Three of its lines sat one column wide
of the other twenty, so the dashboard's *what to read first* panel broke its
own right border in the published page. Found by indexing the border glyph per
line and asserting one column — the same measurement that found `SCR-11`'s
tear earlier in this release, run this time across every bordered block in
both specifications rather than the one being edited. No rule sees box
geometry: the render check reads emphasis and link syntax, and is blind inside
a fenced block.

**And `requirements.md §0.3` now says what cannot be checked.** This register
was derived from documents that cannot be published, and the 0.19.1 snapshots
in `history/` are the consolidation of them rather than the sources, so
comparing today's document against those measures drift since consolidation
and never the faithfulness of the consolidation itself. A reader deserves to
know that the check is impossible rather than that there is nothing to check.
The same paragraph records that the readable part of the provenance was
compared against this register and the comparison was not empty, and names
what has no counterpart here — while stating plainly that it decides nothing:
`§11` is where deliberately-unscheduled scope lives, and none of it is there.

The `peisear-web` library suite goes **349 → 359**, and the `issue_comments`
integration suite holds **27**. Series `091`, seven units in three rounds,
governed by `RFC 050`.

## [0.87.0] — 2026-12-30 — the other direction

**If you run peisear, the binary is unchanged — but the documentation you
read to operate it was wrong in 45 places, and this release fixes them.** No
route, no screen, no API response, no message the binary prints, no
configuration: **the fourth release running with nothing user-visible**. What
changes is whether the pages you follow tell you the truth.

**The worst of them sent operators the wrong way.** The observability page
told you peisear has **no liveness endpoint**, suggested polling `/login`
instead, and invited you to open an issue asking for one. `GET /health` has
shipped since the v0.2 migration, is specified at `external-design.md:618`,
and is requested by **four CI workflows across 32 call sites**. Anyone who
followed that page built monitoring against a login form while the endpoint
they wanted was already there.

**The oldest correction had stood through 73 tagged releases**:
`docs/architecture/overview.md` denied that peisear has a team concept, while
Teams shipped across `0.14.0`–`0.16.0` — 73 being the number of tagged
releases after the one that completed it. Across 22 files, 45 claims were
measured against the tree and corrected — stale backend support, a tree
diagram replaced by a map, an index that had drifted from the pages it
lists, and a handoffs table that disproved what it stood beside.

**One security document is corrected, and it is a documentation defect and
explicitly not a vulnerability.** `docs/security/hardening.md` argued for the
project's SQL safety in three sentences, and all three were wrong about their
own scope — it had widened its own requirement and then argued from the
widened version. **The security property itself holds**: `NFR-SEC-001` is
narrow and correct, only dialect-selected static predicates are interpolated,
and a dedicated guard enforces placeholder order. Nothing was exposed; a page
was overclaiming.

**Why this kept happening, and what now prevents it.** Every documentation
check this project had ran in one direction: it took a claim that was
*written* and tested whether it was true. **Omission was invisible to all of
them by construction** — a page that simply never mentions a backend makes no
claim to falsify, so a complete, passing scan suite is exactly what you would
expect to see while these 45 claims stood. `RFC 049` turns the direction
around, and it does so without asking any rule to judge prose, which `REQ-003`
bounds them from doing. Two rules follow, taking `docs_scan` from 10 to 12:

- **Rule 11 — every backend, or one named scope.** A page that names any
  backend the register calls `Implemented` must name every one of them, or
  declare in one fixed line the single backend it covers. The population is
  **derived, not listed**: a page is in scope exactly when it names a backend,
  so no list can go stale. At the start of the work that population was 19
  pages, **10 of them failing**.
- **Rule 12 — the index against the tree.** Every content page under `docs/`
  is linked from `docs/README.md`, and every link there resolves — both
  directions, over the 24 content pages. A link checker can only check the
  links that are there; it can never see a missing one.

**Both rules derive their own population from the register and the filesystem
and assert it in their own tests**, so a population that quietly shrank to
nothing would fail rather than pass silently. Neither carries an exception,
and the corrections land **before** either rule does — a scan written first
would have failed on day one and acquired exceptions, which is how exception
lists stop being counted.

**No requirement is new, none is removed, and none changes status.** The
register did not change at all this release. What changed is its weight: two
rules now read it as their source of truth, so a status word drifting there
would silently change what a documentation gate enforces.

The test suite goes **327 → 349**. Series `090`, eleven units in three
rounds, governed by `RFC 049`.

## [0.86.0] — 2026-12-29 — the pin comes off

**If you run peisear, nothing in this release changes for you.** No route, no
screen, no API response, no message the binary prints, no configuration —
**the third release running with nothing user-visible**. What changes is what
`cargo test` means for anyone who contributes.

**Until this release, CI ran its whole test suite pinned to one thread, and a
contributor running `cargo test` was not running the gate.** The pin was
added years of releases ago to hold together something nobody had looked at
since: two `peisear-storage` test modules shared one physical database on the
real-server backends and wrote **hand-written, fixed primary keys** into it,
so any two of those tests running at once collided on a unique constraint.
One flag made that invisible, and kept three separate races invisible with
it.

**The fixture now owns its isolation instead.** Each of those tests gets its
own database for its own use, created and dropped around it, so nothing is
shared and nothing needs resetting. With the reason for the pin gone, the pin
is gone: from **all 47 command lines** in `.github/workflows/test.yml` and
**both** in `.github/CONTRIBUTING.md`. A contributor's unpinned `cargo test`
is now the same run the gate performs.

**Three things had to be true first, and each was measured rather than
assumed.** The isolated databases had to actually be cleaned up — they were
not, and the cleanup that was supposed to run had never run, because it was
spawned onto a runtime that was dropped before it could be polled. The
modules had to stop sharing. And the rule *a test owns its database* needed
something that would catch a violation: the storage suite now runs **twice in
the same job, against a server nothing resets between the two runs**, which
was shown to work by planting a test that bypassed isolation on purpose and
watching the second run fail by name.

**What it cost.** The release's own first cost figure was **withdrawn** when
it turned out to have been read across two CI runs: the same step, on commits
that never touched it, varies from 14s to 48s on this runner, so a difference
of a few seconds measured that way measures the runner. Re-taken with both
arms inside one job on one container, with the order flipped between two
pairs: **pinned 12s against unpinned 4s**, on the one step measured. That is
one step, not the whole suite, and it is stated as such.

### Added

- **A reader for the isolation rule.** `peisear-storage`'s library tests run
  twice in the same CI job under each real-server backend, against a service
  container that is never recreated between the two runs. A test that writes
  to a name another test used can pass once by luck; it cannot pass twice.
- **A standing bound, written where the next person will read it**: no
  MariaDB test shares a database, and none may be added. MariaDB's migration
  advisory lock is inert, so the shape that is merely slow on PostgreSQL
  would deadlock there.

### Changed

- **The two `peisear-storage` dialect test modules own their databases**,
  through the same per-test database mechanism `peisear-web`'s own tests
  already used. Their migration once-guard is deleted: a test that owns its
  database migrates only its own.
- **`TestDatabase`'s cleanup actually runs.** It had been spawning a detached
  task that `#[tokio::test]` dropped the runtime out from under; it now
  blocks on a dedicated thread. On MariaDB, dropping a database also means
  killing the sessions still holding it first — `DROP DATABASE` alone hangs.
- **`NFR-REL-004` corrected.** The requirement's gate-evidence entry still
  told contributors that running `cargo test` without the pin does not
  reproduce the gate. With the pin gone that sentence is backwards, and the
  entry now says so, dated, rather than being quietly rewritten.

### Removed

- **`--test-threads=1`**, from every command line in
  `.github/workflows/test.yml` (47) and `.github/CONTRIBUTING.md` (2).
- **The migration once-guard** in both dialect test modules, made redundant
  by per-test databases rather than deleted on taste.

## [0.85.0] — 2026-12-26 — a convention nobody reads

**If you run peisear, nothing in this release changes for you.** No route, no
screen, no API response, no message the binary prints, no configuration. What
changes is what a release *page* says, and this is the first release whose own
heading carries a phrase instead of leaving it in the title.

**The owner found it himself, on the published Releases page**: the titles had
changed. Measured across all 45 releases, **seven** were not the bare version
his decision of 2026-10-10 asks for — and that decision was written down in
`docs/development/changelog-and-releases.md` precisely because the same drift
had already happened once, for seven releases, before anyone wrote it down.
**It was written. It drifted anyway, by the person reading that document to
make releases** — who checked the convention against the previous release
rather than against the rule, four releases running.

**The half nobody reported is worse, and it is permanent.** That same document
asks an annotated tag's message to carry the subject `peisear X.Y.Z` and a
link to the release notes pinned to that tag, because a tag object travels
alone and a Release page never does. **Four tags — `0.81.0` through `0.84.0` —
carry a phrase as their subject and no link at all**, and `0.84.0`'s message
is a single line. `git tag -n3 0.84.0` shows a reader nothing about where the
notes are. A tag message cannot be edited, and correcting these would mean
re-pushing tags that crates were published from, so **they stay as they are
and this release does not propose otherwise.**

### Added

- **A check on the three statements this repository makes about a release's
  own surfaces.** On a tag push, an annotated tag's subject must be exactly
  `peisear X.Y.Z` and its message must carry its own tag-pinned notes link; on
  a published Release, the title must equal the tag. **It withholds nothing** —
  no binary, no image, nothing a user came for is gated on it, because a
  release with no archives is far worse for somebody trying to run peisear
  than a tag without a link. It **detects** and cannot prevent: a tag is
  written locally and nothing here runs between writing it and pushing it, so
  the documented procedure gained one sentence rather than a fifth step, and
  that sentence says plainly it is a step a person performs.
- **A check that the index a new contributor reads first lists every RFC.**
  Eight of forty-seven were missing, with four of those filed by the architect
  himself in the commit that was supposed to add them. The population is
  derived by walking `rfcs/` rather than naming folders, so an RFC parked in
  any folder — `proposed/` included — is caught instead of silently skipped.

### Changed

- **A release's descriptive phrase now belongs in the body's main heading, not
  the title.** *Owner decision, 2026-12-24*, and **it is permission, not a
  requirement** — his word was *may*. No check enforces it: this project
  already recorded that a heading mandate is a format rule and that format
  rules are the owner's, so his permission is implemented as a documented
  convention and the ten lines that were priced for a mandate stay unwritten.
  **Existing release bodies are not back-filled.**
- **The seven release titles are the bare version again.** Editing a Release
  title touches no tag, no commit and no published crate, which is why this
  was done on approval rather than scheduled as work.

### Removed

- **The RFC index no longer tells you the next free number.** It named `031`
  while `043` was accepted — stale by thirteen, on a line that warned on its
  own face not to trust it, and stale twice before that. Two further
  hand-maintained enumerations on the same line went with it. **What a folder
  walk cannot reconstruct was kept**: `023` is spent with no file anywhere,
  because a number was assigned, withdrawn, and must never be reissued.

## [0.84.0] — 2026-12-24

**If you run peisear, nothing in this release changes for you.** No route,
no screen, no API response, no message the binary prints, no configuration.
It is worth saying first rather than leaving you to read to the end for it.

**What it changes is what this project can honestly claim about its own
gates.** One requirement — *"formatting, linting, and the full test suite
MUST pass before a release is cut"* — had been recorded as only partly met
since at least `0.19.1` — the oldest frozen baseline this repository keeps,
where it already reads `Partial` — on the strength of a note that said the
test suite passes
single-threaded because one crate shares a database file between its tests,
and that a developer running `cargo test` would therefore be trapped. **Both
halves of that note were false**, and both were measured false rather than
argued away. The shared file had been replaced with a per-test temporary
directory in August. The trap describes a command this project's own
contributor guide forbids in bold, for a measured reason about peak link
memory — and the command it tells you to run instead carries the same
concurrency setting CI uses, on exactly the same targets.

**So the release removes a claim instead of building something to check
it**, and then measures what the concurrency setting is actually worth: 39
test targets, 20 unpinned runs each, 780 runs with no failures. Two of 45
pinned command lines genuinely need the setting, and not for a concurrency
reason — two storage test modules share one database and collide on
hand-written row IDs, where a per-test database already exists elsewhere in
the same crate. That gap is now recorded as a known rough edge, with the fix
named. **The setting itself is untouched**; whether it should go is a
question for a later release.

### Fixed

- **The test suite's last known intermittent failure is gone.** Two tests
  check that a password never reaches the logs, and they used to depend on
  a per-test warm-up request that was really working around the way
  `tracing` caches whether anyone is listening to a given log statement.
  One registration, made once per test process, replaces both warm-ups:
  **410 runs at full concurrency, no failures**, against a measured ≈2.3%
  before. This is a test-only change — nothing about what peisear logs, or
  when, is different.

### Removed

- **A development dependency and the twelve-line comment warning about
  it.** With the warm-ups gone, `tracing-core` is no longer needed directly;
  the tests reach it through `tracing`, as everything else does. The comment
  existed to warn that a future major version of that crate would break the
  work-around silently — a hazard that no longer exists because the
  work-around no longer does.

### Documentation

- **`NFR-REL-004` moves from `Partial` to `Implemented`**, with the
  reasoning and the measurements beside it, and the specification's
  known-limits section no longer carries a limit for it to rest on. The
  correction records which half of that section's earlier re-read was
  checked against the code and which half was only re-read — because the
  half that was merely read is the one that stayed wrong for a year.
- **A stale count is replaced by a pointer rather than a newer count.** The
  requirement used to name "41 run lines"; it had drifted to 45. It now
  points at the workflow file those lines live in, the same correction an
  adjacent section received for the same reason.

## [0.83.0] — 2026-12-22

**If you have ever passed peisear an argument and watched it start as though
you had typed nothing, that is fixed.** `peisear /etc/peisear.toml` has
always started a server that read nothing from that file and said nothing
about it — and the error message you got for a mistyped *option* claimed, in
the same breath, that `--version` and `--help` were all peisear accepts.
Neither statement was true. **This release is small on purpose**: two places
where the product said something about itself that it did not keep, and a
correction to what the previous release's own numbers mean.

### Fixed

- **An ignored argument is now reported.** peisear accepts and ignores
  anything that does not begin with `-` — deliberately, so that no existing
  invocation changes behaviour — but it said nothing about having done so.
  It now logs one line per ignored argument, in order, immediately before
  `starting peisear`: *"ignoring unrecognised positional argument"*. **The
  server still starts, and which arguments are accepted has not changed.**
- **The refusal message stopped overstating its own contract.** Refusing an
  unrecognised option used to print *"peisear accepts --version/-V and
  --help/-h"* — a complete enumeration, enforced only for arguments
  beginning with `-`. It now names what it is actually refusing: *"… is not
  a recognised option — peisear's recognised options are --version/-V and
  --help/-h"*.

### Removed

- **The security policy's supported-versions table.** `.github/SECURITY.md`
  said `0.2.x` was supported, against a published `0.82.x`, and
  **contradicted its own prose two lines above** — which already said, and
  still says, that only the most recent minor release receives security
  fixes. **The table is deleted rather than corrected**: the prose is the
  rule, and a table restating it buys one release of truth and eighty of
  staleness.

### Changed — API (breaking, library users only)

- **`CliAction::Serve` carries the arguments it ignored.** `peisear`'s
  `CliAction` is a public type, so code matching `CliAction::Serve` by name
  without `..` no longer compiles. **No effect on running peisear, its HTTP
  API, its database or its configuration** — this is the binary crate's own
  argument parsing, and the field exists so that the ignored set can be
  tested as a value rather than scraped out of a log line.

### Documentation

- **`RFC 042`'s appendix now states what bounds each number it published, and
  the correction is owed in public.** `0.82.0`'s notes said eleven measured
  routes *"grow in bytes without any cap"*. **That is true of the queries and
  misleading about the routes.** Most of those growth dimensions are bounded
  by something the product already does: **a sprint is a time box**, so the
  10,000-sprint rung is 27 years of sequential ranges; **capacity periods for
  one user may not overlap**, so the 21 MB settings page needed 10,000
  non-overlapping periods; and **`/today`'s two per-issue loops are bounded
  by a date window in their own SQL** — 56 days and 28 — so its 484 ms needed
  10,000 issues completed inside 56 days. **One dimension is genuinely
  unbounded and reachable**: a project's or a team's own issue set, and two
  of its three views are deliberately whole rather than paginated.
  **`0.82.0` found one real defect in all of this — search, silently cutting
  at page 4 — and fixed it.**

### What this release does not do

- **It still does not paginate anything but search**, and after the bounds
  above, it does not propose to. Whether a board that renders a whole project
  should keep doing so is a design question, and the numbers to answer it are
  published.
- **It does not change which arguments peisear accepts.** No subcommands, no
  config-path argument; a positional argument still serves, and now says it
  was ignored.

## [0.82.0] — 2026-12-21

**If you have ever searched this product and been told there was nothing
more, you may have been told wrong.** Past the fourth page of a search
matching more than 200 things, the *Next* link disappeared and the pages
beyond it came back empty — with, in the case that found this, **9,850
matches still unseen**. The search itself was correct and the access scoping
was correct; what was wrong was that two pieces of code, each sensible and
each documented, disagreed about who was counting. This release fixes that,
and tells you plainly when a list has reached its last page instead of
letting the link vanish.

### Fixed

- **Search stopped silently cutting its own results at page 4.** The storage
  layer clamped every caller's row limit to **200**. The web handler asked
  for `page × 50 + 1` rows from row zero and used the one extra row to answer
  *is there anything beyond this page*. Those two rules are each reasonable;
  together, **at page 4 the request for 201 rows came back as 200, the extra
  row was gone, and the handler concluded there was no page 5** — then pages
  5 through 200 remained reachable by hand and rendered **nothing**, because
  the handler discarded the first `offset` rows of a result set the clamp had
  already truncated. Search now pages in SQL, fetching one page per query at
  the correct offset, so the sentinel row is never the one the clamp eats.
  **Found by a unit that was forbidden to change any code**, while measuring
  how this product renders long lists.

### Added

- **A list that has reached its end now says so.** At the last navigable page
  of a result set — page 200 — search shows *"There are more matches, but
  this list stops here. Narrow your search to reach them."* where the *Next*
  link would be. *Previous* is unaffected. **Removing the link alone would
  have been the same silent cut in a new place**, and raising the cap would
  have moved the corner rather than closed it: a cap is honest when the
  reader is told it is a cap.

### Changed

- **A refusal in the wrong order.** Assigning a sprint directly to a
  sub-issue is rejected — correctly, since a sub-issue takes its sprint from
  its parent. But the check for *is this a sub-issue* ran **before** the check
  for *may this person write here*, so a read-only member received **400**
  and the advice to *"change the parent's sprint instead"* — advice for
  something they also may not do. Authorization now runs first: a member who
  may write still gets **400** and that advice, and a member who may not gets
  **403** and no account of the resource. **The rule did not change; the
  order in which two correct refusals were tried did.** The other five
  handlers of this shape were read and were already in this order.

### Changed — API (breaking, library users only)

- **`peisear-storage`'s two search functions each take one more argument.**
  `search::projects_by_name` and `search::open_issues_by_title` now take
  `offset: i64` after `limit`, because paging is the caller's question to ask
  and the clamp was the wrong place to answer it. **No effect on running
  peisear, on its HTTP API, on its database schema, or on any configuration**
  — this concerns only code that links the crate directly. Callers pass `0`
  for the previous behaviour.

### Internal

- **The first measurement this project has of its own list rendering.**
  `peisear-storage`'s 36 route-reachable list queries were classified, and
  every one that grows with a user's own data was driven through its real
  route against a seeded database with the **rendered response measured** —
  bytes *and* wall time. **Thirteen routes, plus a control.** One of them is
  the search defect above, fixed here; **the other twelve are unchanged, and
  eleven of them grow in bytes without any cap** — a single project page
  returns **14.2 MB** at 10,000 issues and the settings page returns
  **21 MB**. The twelfth grows only in time: `/today`'s response stays within
  **30 bytes** across a hundredfold increase in data while its wall clock goes
  from 9 ms to **484 ms**, because the cost is a per-issue query behind a
  figure rather than the bytes it prints. **A byte-count ladder would have
  called that page flat.** Every number is published, with its method, in
  [`RFC 042`'s appendix](rfcs/accepted/042-the-list-that-outgrows-its-page.md)
  — **nothing was changed in response to them**, because what to do about
  twelve surfaces is a decision to make on evidence and not a thing to do
  quietly during a measurement.
- **A test name that claimed something the product cannot do.** A logout test
  called itself *"on one device refuses the other device's session"*, but
  tokens carry whole-second `iat` and no per-device identifier, so two logins
  inside one second are **the same token** — the second session it claimed to
  prove was never there. Renamed to
  `logging_out_refuses_a_credential_issued_before_it`, which is what its
  assertions actually establish; the assertions are untouched.
- **The roadmap is a plan again.** Eleven records of already-shipped releases
  moved out of the forward-looking table into a *Cut records* section,
  nothing abridged; the table holds only open and proposed work and is **half
  the size** it was two releases ago. Three bold markers that rendered
  literally in the published tables are fixed — one of them written by the
  architect ten days after he filed the report about the other two.
- **The specification's search entry cited no test at all** before this
  release, and now cites three.

### What this release does not do

- **It does not paginate anything but search.** Twelve of the thirteen
  measured routes are unchanged and still grow with your data. If you are running
  peisear within its stated scale — roughly 5–30 people on one node — this is
  a number to know, not a thing to act on today.
- **It does not raise search's 200-page ceiling.** 10,000 results remain
  reachable by paging; beyond that, the product now says so rather than
  pretending otherwise.

## [0.81.0] — 2026-12-20

**Nothing in this release changes the product.** It is a release about
whether this repository's own documents say what is true — and the four
things it found were all found by someone *reading* a document, never by a
check. If you run peisear, the only part that reaches you is the
documentation: eight false statements in the published guides are corrected,
including one page whose entire premise had expired.

### Documentation

- **Eight false statements repaired, across a population read in full.** All
  **32** pages under `docs/` outside the specification history were read top
  to bottom, not grepped. The corrections: the architecture overview said
  **Rust 1.85+** where the workspace requires **1.88** — a reader installing
  1.85 off that table got a toolchain that cannot build; one page counted
  five implementation crates where there are six; `main.rs` was described as
  *"a fifteen-line bootstrap"* and is **432** lines; the migrations guide
  named two migration directories and there are **three**; a background-jobs
  page sent readers to a *"~150 line"* file that is **273**; and the
  integration-suite count read **35** in three places where the mechanism CI
  itself uses reports **38**.
- **One page had expired entirely.** `wasm-smtp-starttls-extension-request.md`
  presented STARTTLS as a gap in an upstream crate, with two proposed
  designs. **Upstream shipped the first design nearly verbatim, and peisear
  already calls it** — a reader today would have filed a duplicate request or
  concluded peisear cannot use port 587. The page keeps its original text as
  the record of what was asked and why, with a status note at the top.

### Changed

- **The specifications stopped carrying a claim nothing read.** Both
  documents had an `Amended` header field with a long chain of past
  amendments. **It is removed, not corrected.** Nothing in the codebase ever
  read it; it had gone stale twice on its own, by six releases and then by
  one; and each document's Appendix C already records the same information
  release by release, in more detail, because writing that row is part of
  every release cut. **Where two claims overlap and only one is maintained,
  this project now removes the other rather than building something to watch
  it.**
- **Appendix C's "(this baseline)" marker is removed** on the same rule, and
  **both tables are newest-first again** — two releases' rows had been
  inserted below the newest row instead of above it. A duplicate row created
  by that confusion is removed too, and **its premise was false**: it
  recorded an omission that never happened.
- **`external-design.md §17.6` no longer defers behind something that
  already exists.** It said closing its testing gap *"means a headless
  browser in CI"*; one has run **since `0.33.0`**, and two gates have driven
  behaviour from that section's own column since `0.44.0` and `0.47.0`. The
  entry now reads *partially closed with a named remainder*, and names it.
- **`ROADMAP.md` is readable as a plan again** — **151,251 characters of
  table down to 121,355**, with one release row's state cell going from
  **23,811** characters to **5,452**. Every reversal, finding and
  decision-bearing measurement is kept; authorization bookkeeping and
  round-by-round review detail are not, because the commits and the
  changelog already hold them. **One row was deliberately left long**: it
  records a `P0` reproduction and its four-way verification, and the rule
  removes sediment rather than substance.

### Fixed

- **The documentation site publishes again.** A GitHub Pages deployment had
  been stuck since 2026-11-18, so the published site served a 31-day-old
  build — including, for the last four days, a sentence this project had
  already measured to be false. **It cleared on its own**: the run holding
  the lock finally terminated, and the site is current again as of
  2026-12-19. **No change in this repository fixed it**, and nothing
  prevents a recurrence; the setting that would is named in the roadmap.

### What this release does not do

- **It does not change `.github/SECURITY.md`.** Its *Supported versions*
  table still names `0.2.x` against a published `0.80.x`, which is false and
  is the most consequential stale claim this release found — the reader it
  misleads is someone deciding whether to report a vulnerability. **The
  replacement text is drafted and the decision is the maintainer's**, because
  which versions receive security fixes is a policy statement, not a
  documentation repair.
- **It adds no check.** Two of the four stale claims were removed instead,
  and a reader asking why will find the reasoning in `RFC 041` rather than in
  a new rule.
- **It does not read `§10`'s compliance register cover to cover.** At 11,832
  lines that document is larger than the other 31 pages combined, and the
  audit said so rather than implying coverage it did not have.

## [0.80.0] — 2026-12-19

**Two defects here were found by measuring something the code appeared to
say, and the measurement disagreed both times.** If you configure SMTP,
**upgrade**: on `0.79.0` and earlier, a mail host that accepts a TCP
connection and then goes quiet — a firewall `DROP`, a hung server — stalled
*every* notification for *every* user on that process, because nothing in
the send path had a timeout at all; and with the `mariadb` or `postgres`
feature built against a TLS mail host, the first send **panicked the
dispatcher** on a rustls provider that was never installed. Both are fixed.
If you do not configure SMTP, neither reached you, and the rest of this
release is a redaction hazard closed while it was still cheap, three
documentation pages that now answer *which storage?*, and a test suite whose
red runs name their own cause.

### Fixed

- **A notification is no longer withheld because the mail host went quiet.**
  The in-app notification — the row this product's interface renders, and
  the only channel enabled by default — is now written **before** any email
  is attempted, and an email send is given **10 seconds** for the whole
  exchange before it is abandoned and logged. Measured before it was
  believed: against a listener that accepts the connection and sends
  nothing, **no notification completed at all** in three trials at 15
  seconds, and one at 90 — the architect's reading of the code had assumed
  the send returns and the row followed late, and it does not. A single
  timeout alone would not have fixed this, because `in_app` delivery is
  itself a no-op whose whole substance *is* that row.
- **A TLS mail host no longer panics the notification dispatcher.** Two
  rustls crypto providers were reaching the build — `aws-lc-rs` through the
  SMTP client's defaults, `ring` through `sqlx` — and rustls 0.23 panics
  when two are present and none was installed explicitly. The build now
  resolves **one** provider, `ring`, on every feature combination including
  `mariadb`, and a check fails the suite if a second ever returns. Both TLS
  modes were affected, implicit and STARTTLS alike: the first review of this
  defect judged that STARTTLS users might never trigger it, and that was
  wrong — both paths build the same client config.
- **A test fixture now owns its own pool and its failures say why.** The
  fixtures borrowed production's SQLite pool settings, so a red CI run
  reported *"pool timed out while waiting for an open connection"* and could
  not distinguish a slow runner from a full `/tmp`. A long-standing flake in
  the password-capture test was **reproduced first and then repaired** —
  9.1% over 55 runs at default parallelism, 0 of 40 in isolation — and the
  cause was a process-global `tracing` interest cache, not the product.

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

### Documentation

- **The README now answers *which storage?* before a visitor has to guess.**
  It assumed SQLite throughout, which is the right default for a minimalist
  start and the wrong assumption for anyone running a full service on an
  RDBMS. A new section names all three backends, says which one the
  published artefacts are built with — **SQLite only**, which is the part a
  reader could previously discover only by having a build fail — and links
  the PostgreSQL procedure.
- **One page now owns the multi-instance answer.** *"Can I run two
  instances?"* was answered in three places and the operations page's own
  lead paragraph still described a shipped notification dispatcher as future
  work. The answer is now measured rather than reasoned: with two processes
  against one database, **3 of 3** metrics snapshots and **10 of 10** user
  snapshots duplicated, and the answer is to run one process and accept the
  restart window.
- **The SMTP section says what happens when a mail host misbehaves**, not
  only what happens when SMTP is unset — the two guarantees this release
  added are now where an operator configuring mail will read them.

### Internal

- `NFR-SEC-009` is recorded on **six named tests**, one per redacted type,
  rather than on the *"at least one automated test"* this project's own
  status vocabulary would have accepted.
- Appendix A's Security row and non-functional total are re-summed from each
  entry's governing status rather than incremented, and re-derived a second
  time at this cut.
- **These release notes start a new series, so the previous ten move out.**
  `0.70.0` to `0.79.0` are now in
  [`changelog/0.70-0.79.md`](changelog/0.70-0.79.md), moved word-for-word —
  **956 lines, ten sections**, verified by SHA-256 against the text removed
  rather than by eye, **identical but for one link target**: `0.70.0`'s own
  note pointed at `changelog/0.60-0.69.md`, which from inside `changelog/`
  resolves nowhere, so the href is repointed and the prose left alone —
  exactly the adjustment `0.70.0`'s own archive made in its turn. This file
  holds `0.80.0` onward.
- Both specifications' `Amended` fields were **one release stale** going into
  this cut — each read `0.78.0` while `0.79.0` had amended it, and
  `requirements.md` said in the same header that the field moves when
  something is amended. Both are corrected, with `0.79.0`'s amendments
  recorded rather than skipped.

### What this release does not do

- **It does not close `NFR-REL-004`.** The full suite still passes
  single-threaded, so the command a reader is told to run and the command CI
  runs are not yet the same. The unit that would have measured what the pin
  buys is deferred, and the requirement stays `Partial` with its reason
  restated rather than closed at a cut.
- **It does not close the password-capture test's sibling.** A ≈2.3%
  residual flake remains in one sibling test, named rather than quietly
  retried; no test was deleted, `#[ignore]`d, retried or quarantined to make
  this suite green.
- **It does not stop a handler from formatting a raw `String` it was
  handed.** That is outside what a type's own `Debug` can prevent, and the
  capture test that watches for exactly that stays in place, unretired.
- **It does not fix the documentation site's deployment.** `Docs` runs have
  been queueing behind a GitHub Pages deployment stuck in `waiting` since
  2026-11-21, so the published site is behind this release. The repository
  setting that would clear it is the owner's, not this release's.

## Earlier series

Older release notes are archived, one file per series of ten minor
versions:

- [0.70 to 0.79](changelog/0.70-0.79.md)
- [0.60 to 0.69](changelog/0.60-0.69.md)
- [0.50 to 0.59](changelog/0.50-0.59.md)
- [0.40 to 0.49](changelog/0.40-0.49.md)
- [0.30 to 0.39](changelog/0.30-0.39.md)
- [0.20 to 0.29](changelog/0.20-0.29.md)
- [0.10 to 0.19](changelog/0.10-0.19.md)
- [0.1 to 0.9](changelog/0.1-0.9.md)
