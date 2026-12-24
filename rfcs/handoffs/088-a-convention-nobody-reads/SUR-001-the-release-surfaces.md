# `SUR-001` — The release surfaces say the version once, and something that describes the release

**Series [`088`](README.md). In flight. Governed by
[`RFC 044`](../../accepted/044-a-convention-nobody-reads.md) `§5.1`.**

## 1 — What is wrong, and what is already fixed

A release speaks in three places: the **Release title**, the **Release body**,
and the **tag message**. The rule in all three is one sentence — *the version
identifies, the phrase describes, and the link is what a tag carries* — and
all three had drifted.

- **Title**: fixed already, 2026-12-24. **Do not touch.**
- **Tag message**: `0.81.0`–`0.84.0` carry the phrase as their subject and
  **no notes link at all**. `0.84.0`'s is a single line. **Permanent — see the
  README. Not yours to fix.**
- **Body**: every release body opens with its changelog heading, so a correct
  page today (`0.79.0`) shows the title `0.79.0` above a heading reading
  `[0.79.0] — 2026-12-12` — **the version twice and nothing saying what the
  release is.** That is the half this unit closes going forward.

## 2 — Task 1: write down the owner's decision of 2026-12-24

In `docs/development/changelog-and-releases.md`, beside the title rule it
complements (*"The Release's title is the bare version — `X.Y.Z`, nothing
else." Owner decision, 2026-10-10*), record the owner's decision of
**2026-12-24**, **in his words and with the date**:

> "However, simple introductory phrases such as *what the pin is buying* are
> good because they are easy to understand. The title format is simple X.Y.Z,
> but there may be a main heading below it."

What the prose must carry:

- The title stays the bare version; **the phrase's home is a main heading in
  the body**, which is the changelog section that becomes the Release body.
- **It is permission, not a requirement** — his word was *may*. Say so
  explicitly, so a later reader does not turn it into a mandate.
- **Why no check**: `changelog_scan.rs` lines 109–116 already record that a
  heading mandate is a format rule and format rules are the owner's, and that
  such a convention is *"one decision and ten lines away"*. He made the
  decision; the ten lines stay unwritten because *may* does not support them.
  **Cite that note so the next reader finds the reasoning, not just the
  outcome.**
- **No retrofit**: existing bodies are not back-filled, on that page's own
  standing *"Existing releases are not back-filled"*, and because a body that
  no longer matched its changelog section would break `DEC-056`'s one-source
  rule to fix something cosmetic.

## 3 — Task 2: one new workflow, which withholds nothing

**No workflow in this repository triggers on a tag push** — verified:
`test.yml`, `docs.yml` and `env-example-walk.yml` are `push: branches:
[main]`; `release.yml` and `image.yml` are `release: published`. Pushing the
`0.84.0` tag started nothing. **Re-verify this before you write the file**;
if it has changed, your measurement wins.

So this is a **new file**. Suggested name `.github/workflows/release-surfaces.yml`
— pick a better one if you have a reason and say why.

**Triggers and assertions:**

| trigger | assertion |
|---|---|
| `push` on a version tag | the annotated tag's **subject** is exactly `peisear <tag>` |
| `push` on a version tag | the tag's **message** contains `Release notes: https://github.com/nabbisen/peisear/blob/<tag>/CHANGELOG.md`, pinned to **its own** tag |
| `release: published` | the Release's `name` equals its `tag_name` |

**Reading the tag message is the part with a trap in it.** `actions/checkout`
does not reliably give you an annotated tag's *message* — a shallow or
ref-specific fetch can leave you with the commit it points at and no tag
object. **The architect's preference, which you may overturn with a
measurement**: read it through the API instead of the working tree —
`gh api repos/{owner}/{repo}/git/ref/tags/<tag>` for the object SHA, then
`gh api repos/{owner}/{repo}/git/tags/<sha>` for `.message`. That has no
checkout subtleties at all. **If you use `git` instead, prove the message is
actually there** rather than assuming the fetch brought it.

**Hard constraints:**

- **It withholds nothing.** No `needs:` relationship to `release.yml` or
  `image.yml`, no asset upload, no asset deletion, no gating of either. A red
  run sits beside a complete release.
- **An unannotated tag is not a failure of this check** — say what it does
  instead, and why.
- **The four existing tags will fail it.** The check runs on *new* tag pushes
  only, so they never reach it — **confirm that is true of your trigger** and
  say so in the report. Do not add an exemption list; if your design needs
  one, that is a finding to report.

## 4 — Task 3: one sentence of procedure, not a fifth leg

`DEC-056`'s four legs stay four. Add **one sentence** to the documented
procedure: after pushing the tag, **read that run before publishing the
crates**, and if it is red, **delete and re-push the tag then** — the one
moment it costs nothing, because nothing has consumed it yet.

**Write it as what it is.** A check cannot prevent a wrong tag message: the
tag is written locally, git hooks are not shared by a clone, and nothing in
this repository runs between writing and pushing. **Detection after the push
is the ceiling, and this sentence is a step a person performs, not a
guarantee.** `RFC 044 §3` records that the first version of this unit claimed
otherwise and was struck for it. **Do not restore the stronger claim.**

## 5 — Proof required

1. **The workflow seen to fail.** Not optional, and **never with a tag in this
   repository's history**. Use a `workflow_dispatch` input against a crafted
   ref or a scratch repository. **Quote the red run's own output** — the
   assertion message, not a summary of it — and say which route you used.
2. **The workflow seen to pass** on a correctly-shaped tag message.
3. **Both exit codes read from the run itself**, not from a wrapper or a
   launcher. A verdict is a line in the output.
4. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --
   -D warnings`, and the documented per-target block from
   `.github/CONTRIBUTING.md` — **per crate and per target, never
   `cargo test --workspace`** (`DEC-007`).
5. `mdbook build docs` for the edited page, and **read the rendered output**,
   not the markdown. A table cell torn by a stray `|` has shipped here before.
6. **No requirement is amended by this unit.** If you think one should be,
   report it.

## 6 — What this unit does not do

- It does not retitle anything, touch any tag, or propose a force-push.
- It does not add a changelog scan rule or mandate a heading.
- It does not change `DEC-056`'s four legs beyond `§4`'s sentence.
- It does not touch `.github/SECURITY.md` or any repository setting.
- It writes **no** index entries — that is `IDX-001`'s neighbourhood and the
  architect's prose.
