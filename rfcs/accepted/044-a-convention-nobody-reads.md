# RFC 044: A convention nobody reads

**Status**: **Accepted** 2026-12-24 by the owner, *"Accepted. Proceed on the
next."*, proposed the same day and **unamended** — though not unchanged on its
way here: the owner authorized the row with *"Proceed after verifying carefully
it matches my fundamental philosophy"*, and **that verification struck three of
the architect's own claims about the remedy before this document was written**
(`§3`). *Proposed 2026-12-24 by the architect.*
*Scoped from a defect the owner found himself, on the published Releases page,
and reported in his own words: the release titles had changed since `0.80.0`.
The measurement widened it to seven, and found a second half he had not seen
that is worse because it cannot be edited (`§1`).*
*Its acceptance would authorize the rule in `§2` and the two units in `§5`.*
*It authorizes **no force-push of any tag** (`§7`), no retrofit of any release
body, and no change to `DEC-056`'s four legs beyond one sentence of procedure.*
*Implemented by series [`088`](../handoffs/088-a-convention-nobody-reads/README.md).*
*`0.85.0`'s first and only leg, and a small one — `§8`.*

---

## Summary

`RFC 041` ruled that **a claim about this repository is read by a check, or it
is removed**. This RFC is its sibling for **conventions**, and it exists
because the document that carries the first of them already drew the lesson
and drew it one notch short:

> **"An unwritten convention is one that drifts"** — which is why the format
> is here and not only in a habit.
> — `docs/development/changelog-and-releases.md`, recording the retitling of
> seven releases at `0.48.0`

**It was written. It drifted anyway.** Seven of forty-five release titles
departed from the owner's decision of 2026-10-10, four tag messages lost the
one thing that document says a tag exists to carry, and the RFC index —
*"what new contributors read first"* by `RFC 000`'s own words — is missing
eight of forty-seven RFCs with a next-free-number line stale by thirteen.
Every one of those conventions was written down, with its reason, in the file
that exists to carry it.

**So the lesson needs its last notch**: a convention about this repository is
read by a check, or it drifts — written or not.

## 1 — What was found, measured at source

### 1.1 The release title — the owner's finding, widened

Compared `name` to `tagName` across **all 45 releases**. **Seven** were not
the bare version:

| release | published | title as found |
|---|---|---|
| `0.61.0` | 2026-11-10 | `0.61.0 — the first screen a reader meets` |
| `0.70.0` | 2026-11-26 | `0.70.0 — the colour the browser actually paints` |
| `0.80.0` | 2026-12-19 | `peisear 0.80.0` |
| `0.81.0` | 2026-12-19 | `0.81.0 — a claim nobody reads` |
| `0.82.0` | 2026-12-21 | `peisear 0.82.0 — the list that outgrows its page` |
| `0.83.0` | 2026-12-21 | `peisear 0.83.0 — the contract the product states` |
| `0.84.0` | 2026-12-24 | `peisear 0.84.0 — what the pin is buying` |

The owner reported *"since `0.80.0`"*, which is what the first screen of the
page shows; `0.61.0` and `0.70.0` are older than that screen.

**The rule is his and it is written**: *"The Release's title is the bare
version — `X.Y.Z`, nothing else." Owner decision, 2026-10-10*, with the
command beside it and a reason — the repository name is in the breadcrumb and
the tag sits beside the title, so `peisear X.Y.Z` prints the name a reader
already has and the version twice.

**Corrected 2026-12-24**, on the owner's approval, ahead of this RFC.
Re-measured across all 45 afterwards: **0 titles differ from their tag, 0 are
empty**, every body and all five assets per release untouched.

### 1.2 The tag message — the half nobody reported, and it is permanent

The same document's next section, **"The tag carries the link"**, specifies an
annotated tag's message as the subject `peisear X.Y.Z`, a blank line, and a
link to `CHANGELOG.md` **pinned to that tag**, *because "a tag object travels
alone (`git tag -n`, a bare clone), and a Release page never does."*

Checked across **all 78 annotated tags**, each for a link pinned to **its own**
tag name:

| tag | subject | pinned notes link |
|---|---|---|
| `0.70.0`–`0.80.0` | `peisear X.Y.Z` | **present** |
| `0.81.0` | `peisear 0.81.0 — a claim nobody reads` | **absent** |
| `0.82.0` | `peisear 0.82.0 — the list that outgrows its page` | **absent** |
| `0.83.0` | `peisear 0.83.0 — the contract the product states` | **absent** |
| `0.84.0` | `peisear 0.84.0 — what the pin is buying` | **absent** |

`0.84.0`'s message is a **single line**. `git tag -n3 0.84.0` — the command
the document names as how a reader finds the notes — shows a phrase and no
path to them.

**A tag message cannot be edited.** Correcting these four means deleting and
re-pushing four tags that `cargo publish` has already built from, that a
Release points at, and that five binary assets apiece were built from. This
RFC **does not propose it** (`§7`).

### 1.3 The RFC index — found while checking the first two

`rfcs/README.md`'s next-free-number line reads **`031`** while **`043`** is
accepted: **stale by thirteen**, in a line that warns on its own face to
re-derive rather than trust it, because *"it has gone stale twice."*

Counted over `accepted/` and `done/` — `archive/` and `proposed/` are empty,
and `rfcs/handoffs/` is not an RFC folder — **8 of 47 RFC files have no index
entry**: `031`, `032`, `033`, `039`, `040`, `041`, `042`, `043`, all of them
in `accepted/`. The roadmap row for this measured **4 of 33** on 2026-12-05,
repaired all six findings it had, and closed with **"nothing stops the
seventh."** The seventh through fourteenth have happened. **Four of the eight
are RFCs the architect filed himself.**

### 1.4 How a written rule drifts, which is the mechanism this RFC is about

The architect wrote `0.84.0`'s title by checking the convention **against the
previous release** — `gh release view 0.83.0 --json name` — rather than
against the document that defines it. `0.83.0` had been wrong since `0.82.0`,
which had been wrong since `0.81.0`. **A drifted predecessor is a convincing
source**, and copying it is how one wrong release becomes four. The same
mechanism produced the index: `029` was moved to `accepted/` without an index
entry *"in the commit that moves a file"*, as the index's own Conventions
require, and each later RFC followed the shape of the last.

## 2 — The rule

**A convention about this repository is read by a check, or it drifts.**

`RFC 041` ranks *removal* above *a reader* for claims, and that ranking is
kept here: **the first question about a drifting convention is whether it
should exist at all.** Applied to these three, honestly:

- **The title rule survives removal** — it is the owner's decision, with a
  stated reason, and it is now satisfied by all 45 releases.
- **The tag-message rule survives removal, and this is the answer that was
  not convenient.** Its basis is **true**: a tag object genuinely does travel
  alone, and `git tag -n3` in a bare clone reaches no Release page. The link
  is a small kindness to a reader nothing else serves. Four releases without
  it produced no complaint, which is evidence about *visibility*, not about
  *value*, and `RFC 021 §2` ranks invisible above oversold rather than above
  useful.
- **The next-free-number line does not survive removal** (`§5.2`). A
  hand-maintained next-free-number is a claim that *must* go stale; the
  folders answer the question exactly; it has gone stale three times now by
  its own admission plus this one.

## 3 — What the verification struck, and why it is in this RFC

The owner authorized the row and asked that it be verified against his
fundamental philosophy. **The verification struck three of the architect's own
claims about the remedy**, and they are recorded here rather than quietly
reworded:

1. **"Placed on tag push … in the workflow that already refuses an archive
   when `Cargo.toml` disagrees with the tag."** **No workflow triggers on a
   tag push.** `test.yml`, `docs.yml` and `env-example-walk.yml` are
   `push: branches: [main]`; `release.yml` and `image.yml` are
   `release: published`. Pushing `0.84.0` started **nothing**. So this is a
   **new file**, and `release.yml` sits at the opposite end of the process
   from where the guard was said to go.
2. **"The last moment a wrong tag is still free to delete and re-push."** The
   check would run *after* `git push origin <tag>`, so it helps only if the
   architect **waits for it** before `cargo publish` — and nothing proposed
   would make that happen. **The remedy rested on a new unwritten convention,
   which is the defect this RFC is named after, one level up.**
3. **A check prevents nothing here.** A tag is written locally at leg 1, git
   hooks are not shared by a clone, and nothing in this repository runs
   between writing and pushing. **Detection after the push is the ceiling.**
   What it buys is real and smaller than claimed: the *next* wrong tag is
   known within a minute, while the tag is still unconsumed, rather than three
   releases later.

And a fourth, which decides the placement: **the one placement the architect
could not ignore is `release.yml`, where a failure withholds the five
binaries.** That trades a user's problem for a maintainer's — a release with
no binaries is far worse for somebody trying to run peisear than a tag without
a link — and *"APIs and UI/UX for users not to be confused or misunderstand"*
rules it out. **The guard withholds nothing.**

## 4 — The owner's decision of 2026-12-24, and the question it closes

> "However, simple introductory phrases such as *what the pin is buying* are
> good because they are easy to understand. The title format is simple X.Y.Z,
> but there may be a main heading below it."

`changelog_scan.rs` carries, at lines 109–116, the record that a `###
Highlights` heading mandate was removed on 2026-09-25 because *"it came from
another project's changelog policy … and no decision here adopted it — a scan
that fails `cargo test` unless a release section opens with a particular
heading is a format rule, and **format rules are the owner's**"*, closing:
*"If a Highlights convention is ever wanted, it is one decision and ten lines
away."*

**He has made that decision, and his word was "may."** So the ten lines are
**not** written: permission is implemented by a documented convention, and a
scan that failed without a heading would exceed what he said. Nothing today
forbids one.

It is also the better design on its own terms. On a correct page — `0.79.0`,
which was never wrong — a reader sees the title `0.79.0` above a body heading
reading `[0.79.0] — 2026-12-12`: **the version twice, and nothing saying what
the release is.** His rule puts the version where it identifies and the phrase
where it describes.

## 5 — Units

### 5.1 `SUR-001` — the release surfaces say the version once, and something that describes the release

1. **Done already, ahead of this RFC** (`§1.1`): the seven titles are the bare
   version, approved by the owner 2026-12-24 and re-measured across all 45.
2. **The body's main heading carries the phrase**, written into
   `docs/development/changelog-and-releases.md` as the owner's decision of
   2026-12-24, **in his words and with the date**, beside the title rule it
   complements. **No scan** (`§4`).
3. **No retrofit of existing bodies**, on that page's own standing
   *"Existing releases are not back-filled"*, and because a body that no
   longer matched its changelog section would break `DEC-056`'s one-source
   rule to fix a cosmetic gap.
4. **One new workflow**, triggered on tag push, asserting that an annotated
   tag's subject is `peisear X.Y.Z` and that its message carries a notes link
   pinned to **its own** tag; the title-equals-tag assertion joins it on
   `release: published`. **It withholds nothing** and is deliberately not
   placed where it could block an archive (`§3`).
5. **One sentence of procedure**, not a fifth leg: after pushing the tag, read
   that run before publishing the crates, and if it is red, delete and
   re-push the tag **then** — the one moment it costs nothing. Written as
   **a step a person performs**, which is the ceiling of what CI can do for a
   tag, and not as a guarantee.

### 5.2 `IDX-001` — the index contributors read first is read by something

1. **Every RFC file under `accepted/` and `done/` appears in
   `rfcs/README.md`.** A directory walk and a substring test, in
   `entry_criterion_scan`'s shape. The eight missing entries are added in the
   same commit.
2. **The next-free-number claim is deleted, not corrected** — `§2`'s ranking,
   applied. **Only the claim**: the same line records that **`023` is spent
   with no file anywhere**, which is true, useful, and must not be thrown out
   with the stale half. The reader is told to derive the number from the
   folders, which is what the line already told them to do.
3. The row's one open question — *"this project has not yet decided whether
   [checks on the RFC process] belong in the same suite"* — **is already
   answered by a shipped check**: `entry_criterion_scan` reads
   `rfcs/accepted/` from `peisear-web`'s suite today. The precedent exists;
   the question dissolves rather than going to the owner.

## 6 — Proof required

- **`SUR-001`**: the new workflow must be **seen to fail** before it is
  trusted — this project does not ship a rule it has not watched go red. The
  plant is a scratch tag in a scratch repository or a `workflow_dispatch` run
  against a crafted ref, **never a tag in this repository's history**.
- The documented sentence and the heading convention are prose; their proof is
  that the next release follows them, which `0.85.0`'s own cut will show.
- **`IDX-001`**: the check must fail on a file removed from the index and pass
  on the repaired index, and the repaired count must be **re-derived with the
  runner**, not carried from `§1.3`.
- **Every count in `§1` is to be re-derived at implementation**, not quoted
  from here. Four of the architect's own filters reported facts about
  themselves during this scoping — one hid `NFR-REL-013` by dropping bold
  status lines, one read *"Met at 0.40.0"* as unsatisfied, one read *"Shipped
  in `0.78.0`"* as live work, and one counted the wrong rendered table.

## 7 — What this RFC does not do

- **It does not force-push any tag.** `0.81.0`–`0.84.0` stay as they are; the
  four are reported as permanently without their notes link, and the
  architect's standing authorization does not cover a force-push.
- It does not retrofit any release body or back-fill any heading.
- It does not mandate a heading — the owner's word was *may*.
- It does not change `DEC-056`'s four legs, beyond `§5.1`'s one sentence.
- It does not touch `.github/SECURITY.md`, any repository setting, or
  `NFR-REL-013`'s `rsync` line.
- It adds **no requirement**. The register stands at **182 entries**, **13
  genuinely open**, and after `0.84.0` closed `NFR-REL-004` there is no
  unsatisfied P0 or P1 but `FR-AUTH-007`, a recorded deferral.
- It does not take up the three sibling rows that also read *"the architect's,
  as its own small round"* — the register-citation guard and the flash-carrier
  roles have **no harm today** (0 of 99 citations dangle; *"nothing is wrong
  today"*), and bundling them is a named mistake in this project's history.

## 8 — Bounds

- **Titles**: all 45 releases; 0 have an empty title, so no false negative.
- **Tags**: all 78 annotated tags, each tested against a link pinned to its
  own name.
- **RFC index**: all 47 files in `accepted/` and `done/`.
- **Deliberately small.** Two units, one new workflow, one deletion, one
  documented sentence, and one convention of the owner's written down. The
  release ends with **fewer** places to type something wrong, which is the
  only shape that answers *"less is more"* for a defect of this kind.
