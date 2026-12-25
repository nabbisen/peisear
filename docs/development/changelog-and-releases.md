# Changelog, release notes and tags

This is how release notes are written and found. It is a development workflow,
not something an operator needs; the operator's view of a release is
[`CHANGELOG.md`](https://github.com/nabbisen/peisear/blob/main/CHANGELOG.md) (on GitHub; outside this
book).

## One source, two copies

**`CHANGELOG.md` is the only place release notes are *written*.** Each release
has one section, in one file, and everything else is a copy of it — never a
second draft. Until `DEC-056` there was exactly one copy: a link. There are now
two, and both are derived from the section rather than written beside it.

**A release is four steps** (`DEC-056`, 2026-09-29): tag · push the tag ·
`cargo publish --workspace` · create the GitHub Release **with the version's
changelog section as its body**.

**Why a body and not only a link — and it is not verifiability.** The tag's
message carries a link pinned to the tag (below), and that link is
**immutable**: `blob/<tag>/CHANGELOG.md` is frozen at that commit, so archiving
older series later cannot change what it shows. **A Release body is the weaker
artefact on that axis** — it is editable at any time by anyone with write
access. What the body buys is **reach**: the Releases page, watch
notifications and the Atom feed show the body and never follow the link, and
anything reading releases programmatically reads the body. So the link is the
copy that cannot change and the body is the copy people actually see, and the
section both come from is the one thing anybody edits.

**Order matters.** Publish the crates *before* creating the Release, so the
Releases page never announces a version whose `cargo publish` failed. The tag
comes first because `cargo publish` runs from a worktree of it. **If the
publish fails, there is a tag and no Release** — which is the recoverable
state, since a tag can be superseded by the next version and a Release page
cannot be un-announced to a watcher.

**Between pushing the tag and running `cargo publish`, read the
`release-surfaces` workflow's run for that tag; if it is red, delete and
re-push the tag then** — the one moment it costs nothing, because nothing
has consumed it yet (`RFC 044`). This is the ceiling of what a check can do
for a tag: the message is written locally, git hooks are not shared by a
clone, and nothing in this repository runs between writing the tag and
pushing it, so detection after the push is all that is possible. It is a
step a person performs, not a guarantee.

**The Release's title is the bare version — `X.Y.Z`, nothing else.**
*Owner decision, 2026-10-10.* So:

```sh
gh release create X.Y.Z --title X.Y.Z --notes-file <the section> --verify-tag
```

**Why bare.** On a Release page the repository name is already in the
breadcrumb and the tag sits beside the title, so `peisear X.Y.Z` prints the
project name a reader has and the version twice. **The tag message is where
the name belongs** — a tag object travels alone (`git tag -n`, a bare clone),
and a Release page never does.

**The body's main heading carries the phrase, not the title.** *Owner
decision, 2026-12-24*, in his own words: *"However, simple introductory
phrases such as* what the pin is buying *are good because they are easy to
understand. The title format is simple X.Y.Z, but there may be a main
heading below it."* **This is permission, not a requirement** — his word was
*may*. The body is the version's own changelog section (below), so a
descriptive phrase lives as that section's heading rather than migrating
into the title it would otherwise duplicate. **No scan enforces this**, for
the same reason "Each release's section" (below) already gives for having no
required opening heading at all: a heading *mandate* is a format rule, and
format rules are the owner's — `crates/peisear-web/src/changelog_scan.rs`'s
own note recorded that such a convention was *"one decision and ten lines
away"*. He has now made the decision; his word being *may* rather than
*must* means the ten lines stay unwritten, since a scan that failed a
release for lacking a heading would enforce more than he asked for. **No
retrofit**: existing bodies are not back-filled (below), and a body that no
longer matched its changelog section would break `DEC-056`'s one-source
rule to fix something cosmetic.

**This was unwritten until 0.48.0, and that is the part worth recording.**
`DEC-056` specified the body and said nothing about the title, so the
architect typed `peisear X.Y.Z` from habit for **seven releases**
(0.41.0–0.47.0) and the owner noticed it on the page rather than in a
document. **All seven were retitled** — editing a Release title touches no
tag, no commit and no published crate, so unlike the `0.40.0` tag force-push
it costs nothing and leaves nothing mismatched. **An unwritten convention is
one that drifts**, which is why the format is here and not only in a habit.

**Who.** The architect, on the owner's approval, alongside the tag and the
publish. The dev team never runs it.

**Existing releases are not back-filled.** 0.1.0–0.40.0 have no Release page
and do not get one: forty of them, for versions nobody is reading, on the
`Highlights` precedent — new practice from here, no retrofit.

What a reader follows from a tag is
a link in the tag's own message, below.

## Each release's section

Work lands under `## [Unreleased]` as it merges. At release the heading is
renamed to the version and dated (`## [0.41.0] — 2026-10-12`), and the section
is written up for a reader.

**The date is the day the release is tagged, not the day the candidate was
written.** From `0.52.0` to `0.59.0` these were the same day in all nine —
section date, tagger date and commit date — because approval came the day the
candidate did. `0.60.0` is the first where it did not: the section was written
2026-11-01, the owner approved the cut on 2026-11-03, and the architect found
the divergence **after** the tag was pushed and while the crates were
publishing. **It stands as tagged.** A tag moves only before its crates are
published, and re-dating `main` alone would leave the two copies disagreeing
about the one fact the heading carries. So the rule is the sentence above: **if
approval slips past the day the section was written, re-date the heading before
tagging** — one line of work. **Two releases have needed it.** `0.60.0` is the
one above, where the divergence was found too late and stands as tagged.
`0.85.0` is the first where the re-date happened in time: its section was
written 2026-12-24, the owner approved on 2026-12-26, and the heading was
re-dated to the day of its tag before leg 1.

**Nothing checks this.** `changelog_scan` requires the workspace version to
have a *dated* section and never compares that date to its tag's. A rule that
would is in reach — the scan already reads real `git tag`s for "every released
version has a section" — and it is a candidate in `ROADMAP.md`'s **What ships
next**, not a decision taken here.

Sections follow [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) —
`Added`, `Changed`, `Fixed`, `Security`, and this project's own `Internal`,
listing only those with something in them.

**There is no required opening heading.** A `### Highlights` rule was written
here and enforced by the scan; it came from another project's policy, no
decision here adopted it, and it was removed on 2026-09-25 before it took
effect. **What a section must do is what every release handoff already asks
of it**: lead with what a user can see, say plainly when nothing changed
rather than padding, and name this project's own mistakes rather than fixing
them quietly. Those are judgements a check cannot make, which is why the scan
checks the *arrangement* and not the prose.

If a Highlights convention is ever wanted it is one decision and ten lines —
see the note in `crates/peisear-web/src/changelog_scan.rs`.

## The tag carries the link

Release tags are **annotated**, and the message is two lines apart from the
subject: the subject `peisear X.Y.Z`, a blank line, then a link to
`CHANGELOG.md` **pinned to that tag**:

```sh
git tag -a X.Y.Z -F - <commit> <<'MSG'
peisear X.Y.Z

Release notes: https://github.com/nabbisen/peisear/blob/X.Y.Z/CHANGELOG.md
MSG
git push origin X.Y.Z
```

`git tag -n3 X.Y.Z` and GitHub's tag page then show where the notes are.

- **Pinned to the tag, not to `main`.** A link to `main` breaks the day older
  sections move (next part); a link to the tag never does, because at its tag a
  version is always the first dated section of `CHANGELOG.md`.
- **Write the tag after the changelog is final.** The link is only right if the
  tagged commit's `CHANGELOG.md` already holds the section. Tag the release
  commit, not one before it.
- **A tag moves only before its crates are published.** That is the whole
  rule, and **the boundary is publication, not the version number** — 0.x
  publishes to crates.io exactly as 1.x does, and the registry is immutable
  either way. A published `.crate` can be yanked but never replaced, so a tag
  that moves away from the commit it was built from leaves a permanent
  mismatch: a reader takes the version from crates.io, opens that tag in git,
  and gets different source.
  - **Before publishing**: re-make it freely. A pushed tag with nothing on
    crates.io is a candidate reference, not a release.
  - **After publishing**: the commit is fixed. **If the tag is wrong, the
    answer is the next version**, not a rewrite — a release whose tag names
    the wrong commit is a release to supersede.
- **Rewriting only a tag's message, after publishing, is the narrow middle
  case.** The commit correspondence survives, so the registry and the tag still
  agree; what breaks is smaller — two people with the same tag name holding
  different objects. **This is where `0.40.0` landed**: its tag was force-pushed
  after its crates were published, on the same commit, to add the link above.
  Harmless content, and still not something to do on purpose. It was left as it
  is because moving a tag twice is worse than the thing it would fix.
- **Tags before `0.40.0`** carry only `peisear X.Y.Z` and **are not rewritten**:
  39 force-pushes to add a link is the same mistake at scale, and every one of
  those releases is published.

## Keeping the file a readable size — `DEC-055`

**Decided 2026-09-25.** The arrangement below was implemented from another
project's policy before anyone here decided it. It is kept **on this
project's own reasoning**: `CHANGELOG.md` had reached 4,154 lines, the move is
verbatim and reversible, and the scan makes the arrangement checkable rather
than remembered. What is *not* inherited is anything about how a section reads.


`CHANGELOG.md` holds **the current series only**. Older series are **moved**,
never copied, into one file each under [`changelog/`](https://github.com/nabbisen/peisear/tree/main/changelog)
(on GitHub; outside this book), and
`CHANGELOG.md` ends with links to them.

- **Before 1.0.0 a series is ten minor versions** and their patches: 0.1–0.9,
  0.10–0.19, 0.20–0.29, and so on. It ends when the next series' first release
  ships: when 0.50.0 is released, 0.40–0.49 moves to `changelog/0.40-0.49.md`.
- **From 1.0.0 a series is one major version**: `changelog/1.x.md` when 2.0.0
  ships.
- **An archive is written once**, when its series ends, and is not edited
  afterwards. Each version appears in exactly one file. **One exception,
  added 2026-11-26: an archive may be corrected to make a link resolve, or to
  remove a link that never could** — and that commit's diff shows nothing but
  link targets. The prose is never touched.
- **A link in a changelog file is either a sibling under `changelog/` or an
  absolute URL pinned to a tag** (added 2026-11-26). This is what makes the
  two sentences above survivable: a relative path written to resolve from
  `CHANGELOG.md` at the repository root resolves nowhere once the section
  moves one directory deeper, so *verbatim* and *written once* would otherwise
  guarantee dead links at every rollover. **Measured at `0.70.0`'s own
  rollover: of 24 relative links under `changelog/`, 7 are each archive's own
  `../CHANGELOG.md` back-link and the other 18 — every one of them moved
  text — were dead.** (The figure recorded at the time read 17; re-derived
  by `DOCS-010`, by occurrence rather than unique target, and the one missed
  was always there, not a later addition — confirmed against the archive's
  own unchanged history.) Twelve resolve from the repository root but not
  from `changelog/`, and were repointed to an absolute URL pinned to the tag
  (or, for a 0.16.0-era batch cut before this project tagged every release,
  the commit) whose entry cites them; six name
  `docs/spec/peisear-feature-spec-v2.1.md`, a path `git log --all` shows this
  repository has never contained, so those were dead the day they were
  written and were de-linked rather than repointed. **All eighteen are
  repaired as of `DOCS-010`.**
- **The move is done with the release that starts the new series**, in its own
  commit, by moving the old sections verbatim.

**"In its own commit" has never survived on `main`, and that is worth
recording rather than rediscovering.** `0.50.0`'s own move (`ae431c5`) was
bundled into the single release commit. `0.60.0`'s was made as a genuinely
separate commit on its PR and then collapsed by this project's
squash-per-round convention — two commits on the branch, one on `main`, which
is closer to the letter of this rule than the precedent was. **The property
this sentence exists for is that the move is reviewable as pure deletion plus
pure addition**, and that is checkable from either shape: extract the moved
range from the parent commit's own `CHANGELOG.md` and `diff` it against the
new archive, as `REL-0.60.0`'s review did — 961 lines, byte-identical.

Whether `main`'s history should carry the move separately is a convention
question: the squash rule and this sentence cannot both hold literally, and it
is the owner's to settle if it ever matters. **Not settled here** — named so
the next series boundary, roughly ten releases away, starts from this
paragraph rather than from scratch.

**That boundary arrived at `0.70.0`, 2026-11-26, and the answer was first
measured and then settled. The measurement: `changelog_scan` made a separate
commit impossible to keep green, either way round.** Move first and the version is
still `0.69.0`, so rule 6 fails — `CHANGELOG.md` has no section for the
workspace version, because the section that was there has just left; that is
the exact shape `changelog_scan`'s own unit test plants as *"a version bump
with no section"*. Bump first and rule 2 fails ten times over — `CHANGELOG.md`
holds ten versions that are no longer in the current series, **which is the
failure the architect actually hit at this cut**, printed once per version,
rather than a shape he reasoned about. **So `0.70.0`'s move is in the
release commit**, and the reviewability this sentence exists for was checked
the way `REL-0.60.0`'s review checked it: the moved range extracted from the
parent commit's own `CHANGELOG.md` and `diff`ed against the new archive's
body — **959 lines, byte-identical**. **Settled by the owner 2026-11-26, and not by narrowing the sentence**, which
was the architect's recommendation and is withdrawn: **rule 6 is what was
wrong.** It demands the workspace version's dated section be in `CHANGELOG.md`
and nowhere else, which the mid-state of a move-first commit cannot satisfy by
construction. **Rule 6 gains one clause: the archive may hold that section
when the workspace version is already released — a real `git tag`**, which
rule 7 already reads, so no new input and no network. At the move-first
mid-state `0.69.0` is tagged and the commit is green; at a cut the version
being prepared is **untagged**, so rule 6 keeps its full force exactly where
it matters. **"In its own commit" then becomes true as written for the first
time**, and the sentence needs no narrowing at all.

Two things to carry to the next boundary rather than rediscover. **The move
commit also carries rule 5's pointer rewrites** — ten at this rollover, every
document that linked a section by name into `CHANGELOG.md` — which is part of
the move, not a violation of *pure deletion plus pure addition*. And the
clause has a **named residual**: between a tag and the next version bump it
would also permit a premature rollover of the live series. That is a smaller
hole than the one it closes, which forced the rule to be broken every ten
releases.

**The check is written, by `DOCS-010`.** The rule-6 clause, rule 4's widening
to archives and the 18-link repair landed together, each with its own plant.

**Known limit:** a link someone outside the project made to a section of
`CHANGELOG.md` on `main` stops working when its series moves. Links pinned to a
tag — including the one in every tag message — are not affected.

## What checks this

The rules that can be read from the files are checked by
`crates/peisear-web/src/changelog_scan.rs`, which runs under `cargo test` (and so
in CI's `peisear-web --lib` step). Each rule has a test that breaks it.

| Rule | Checked by | Status |
|---|---|---|
| Each version appears in exactly one file across `CHANGELOG.md` and `changelog/` | `changelog_scan` | in place |
| `CHANGELOG.md` holds only the current series (the workspace version's) | same | in place |
| Each archive holds one whole series, the one its name says, and no `[Unreleased]` | same | in place |
| Every archive is linked from `CHANGELOG.md`, and every relative link there resolves | same | in place |
| **Every link inside an archive itself resolves too, widened by `DOCS-010`** | same | in place — 18 dead links repaired |
| No markdown file links to a changelog section that is not in the file it names | same | in place |
| The workspace version has a dated section | same | in place |
| **…or in the linked archive, when that version is already released, widened by `DOCS-010`** | same | in place |
| Every released version (a real `git tag`) has a section somewhere | same | in place, since `REL-0.55.0` round 2 |
| ~~From 0.41.0, a dated section opens with `### Highlights`~~ | **nothing — withdrawn 2026-09-25 before it took effect** | **not a rule** |
| **A released version's section is dated the day its tag was made** | **nobody — by hand, and it diverged for the first time at `0.60.0`** | **not checked** |
| **The tag's message subject is `peisear X.Y.Z` and carries the release-notes link, pinned to that tag** | `.github/workflows/release-surfaces.yml` (`RFC 044`/`SUR-001`) | in place, on tag push — detects after the fact, cannot prevent (see "Order matters", above) |
| **The Release's title is the bare `X.Y.Z`** | same, on `release: published` | in place — and it drifted for seven releases before anyone wrote the rule down or checked it |
| An external URL (the tag's link) resolves | nobody — nothing here uses the network | not checked |
| The section is worth reading | a reader | not checkable |

A green `changelog_scan` says the files are arranged as this document says. It
does not say the tag has its link or the Release has its title — a green
`release-surfaces` run on the pushed tag and on the published Release says
that, separately (`RFC 044`/`SUR-001`).

## The specification sweep — `REQ-003`, `§10.34`

**Every release candidate sweeps the two specifications before it tags.**
`DEC-028` already requires that both are amended *at each release, not
afterwards*, and that the candidate does not tag until they are. This is the
part of that work which has repeatedly been skipped: not amending the entries
the release *touched*, but finding the ones it **closed without being
touched**.

Nine times a requirement's status has said one thing while the shipped code
said another — all nine the architect's. `REQ-003` tested four text rules
against six of them and **none reached the bar**; the full result is `§10.34`.
So this is a procedure, by hand, and the reason to trust it over a scan is
that **four of the first seven were caught exactly this way**: by a person reading
the specification against what had just shipped, which is what assembling a
candidate is.

**Five passes, in this order.** Passes 1–4 are over `requirements.md` and
`external-design.md`; **pass 5 is over the documents a reader outside this
repository meets**, added at 0.49.0 after four audits found what its absence
had cost:

1. **Every entry the release touched.** The easy half, and the only half that
   has reliably been done. Amend the status, and date the amendment.
   **Amend from the code, never from the entry's own words.** The first run of
   this procedure corrected `FR-DM-006` by reading the three places its own
   status named, counting them, and writing `Partial — three of four`; the
   file that would have shown it Met on all four was never opened. The entry's
   text is the thing under suspicion, so it is the one source the new status
   cannot come from (`§10.34`, eighth instance).
2. **Every entry whose status cites a scope that the release changed.** The
   failure mode in full: `FR-DM-001` was amended from five surfaces to four
   and reached Met, and `FR-DM-002` — a **P0**, one screen below it — kept a
   status written when two surfaces shipped, for five releases. Nothing in
   `FR-DM-002`'s own text was wrong. Its *subject* had changed.
3. **Rule (e), by hand**, which is what survives of `REQ-003`'s best scan:
   *does this stale-looking status cite a sibling requirement that is already
   clean?* It scored 4 of 6 and was rejected as a scan because its zero false
   positives were measured **on zero opportunities** — but by hand, on the
   handful of entries a release actually puts in play, it is a minute's work
   and it catches a real class.
4. **Anything that counts or summarises statuses.** A second record of the
   same facts drifts, and three of Appendix A's rows were stale at 0.43.0 —
   Accessibility by two whole entries. If a count cannot be re-derived, say in
   the document that it was not re-derived rather than leave it reading as
   current.

5. **The documents a reader outside this repository meets.** `README.md`,
   `docs/getting-started/`, `docs/operations/`, `docs/security/`,
   `docs/architecture/`, `.github/CONTRIBUTING.md`. **Passes 1–4 cover the two
   specifications and nothing else**, and four audits on 2026-10-11 found what
   that costs: a Quick Start whose first command cannot be run, an
   installation guide naming a toolchain that **cannot build the workspace**,
   a crate missing from the workspace diagram for **twenty-seven releases**,
   a deployment manifest listing two of eight files, and — worst — the
   **security** document claiming a default bind of loopback when the default
   binds every interface, in the same section that delegates TLS to a proxy
   the error makes bypassable.
   *The question for this pass is narrow on purpose*: **not** *is this
   document good*, but **does it still describe the code?** Every one of those
   findings was a correction that landed in a specification and never
   travelled.
   **Much of it is mechanisable and should not be done by eye.** A scan can
   compare a crate set, an MSRV, a file manifest and a config default against
   their sources — `DOCS-005` builds it. **What a scan cannot check is
   whether prose still describes a behaviour**, which is why this pass exists
   beside it rather than instead of it. **The screenshots under
   `docs/src/assets/screenshots/` are regenerated and looked at here too**
   (`node browser-checks/doc-screenshots.mjs`, `DOCS-004`/`DOCS-007`) — a
   stale screenshot looks authoritative in exactly the way a stale sentence
   does, and nothing else in this procedure reads pixels.

**Two things this procedure must not become.** It is not a re-audit of all 162
entries — `REQ-001` did that once and it is not a per-release cost. And a
sweep that finds nothing is reported as *swept, nothing found*, never left
silent: a pass with no output is indistinguishable from a pass not run, which
is the shape this whole class comes from.

**It is a `§3` gate item of every release-candidate handoff**, with its
findings named in the candidate report. `§10.34` closes when two consecutive
releases sweep clean; the first run, at 0.43.0, found **six** things — three
stale entries and three stale appendix rows — which is why it is not closed
on one trial.

**Nothing checks this.** It is a procedure, it is the architect's, and it is
recorded here so that skipping it is visible.
