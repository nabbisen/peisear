# SPEC-006 — The document nothing reads

**Series**: [`074`](./README.md) · **Governing RFC**:
[`029`](../../accepted/029-only-a-check-keeps-a-document-honest.md) `§3.1`
**Status**: open. One round expected.

## §1 — the finding

Measured 2026-12-05 over `crates/` with `--include='*.rs'`:

| Document | References in Rust source |
|---|---|
| `docs/specification/requirements.md` | **79** |
| `CHANGELOG` | **37** |
| `ROADMAP` | **7** |
| `docs/specification/external-design.md` | **0** |

`spec_scan` holds `requirements.md` to Appendix A's arithmetic and to its
agreement with every register entry. **Nothing reads `external-design.md` at
all.** Both documents are named by `DEC-028` as *the two specifications*, and
only one of them has ever been read by anything but a person.

**Three defects have come from that.** Its `Amended` field read
`2026-11-01 (0.60.0)` through three cuts. The `0.73.0` candidate claimed in
three places that the document owed nothing, wrongly. And `0.75.0` came within
one manual sweep of a third: `§1.1` asserted that nothing differs *"between the
two backends"* while this project was adding a third, and `Covers release`
still read `0.74.0`.

## §2 — what to build

**Both specifications' `Covers release` field must equal the workspace version
in `Cargo.toml`.** One check, applied to two documents.

This is not chosen because it is easy. It is chosen because it is the one
assertion in `external-design.md` that is **mechanical**, needs **no
judgement**, and has a **measured catch record**:

| Tag | workspace | `requirements.md` | `external-design.md` |
|---|---|---|---|
| `0.72.0` | `0.72.0` | `0.72.0` pass | `0.72.0` pass |
| `0.73.0` | `0.73.0` | **`0.72.0` FAIL** | `0.73.0` pass |
| `0.74.0` | `0.74.0` | **`0.72.0` FAIL** | `0.74.0` pass |
| `0.75.0` | `0.75.0` | `0.75.0` pass | `0.75.0` pass |

**Two real catches, zero false alarms, over four releases.** It would have
caught `requirements.md`'s drift at the first cut that caused it rather than
the third. **Re-derive this table before you rely on it** — the method is
`git show <tag>:<path>` for each of the three files, and your figures should
match these four rows.

Note which document passes throughout: `external-design.md`, whose field
carries a written statement of its own discipline. That is evidence the
statement helps and that **a check is what makes it binding** — so do not
remove either document's discipline paragraph when you add the check.

## §3 — what is NOT in scope, and one of them is explicit

- **The Appendix C row check is declined and must not be added.** `RFC 029`
  `§3.2`: both documents hold a row for the workspace version at **every** tag
  from `0.71.0` to `0.75.0`, so it would have caught nothing in 69 releases.
  The owner was asked and did not ask for it. **Adding it is an escalation.**
- **The `Amended` field is out of scope.** It moves only when something is
  amended, so a check needs a notion of *"was this document amended in this
  release"* — which is currently a person's judgement. `RFC 029` `§4` item 3 records
  this as revisitable **after** this unit, not inside it.
- **No rule about `external-design.md`'s content**, tables, or `§9`. Its only
  reader for everything else remains a person, and `§5` of the RFC says so
  rather than pretending otherwise.

## §4 — acceptance

1. A check in `peisear-web`'s scan suite asserts the equality in `§2` for
   **both** specifications, failing with a message that names the document, the
   field's value and the workspace version.
2. **It was seen to fail.** Plant a wrong `Covers release` **by copying the
   file**, not with `git checkout` or `git stash` — the tree is shared. Record
   the red output, restore, record the green.
3. The check's doc comment **states its own limit**: that it reads one header
   field, that it says nothing about whether the document's body is current,
   and that `Amended` and Appendix C are deliberately unchecked, with the
   reason for Appendix C being the measurement in `§3`.
4. Where the figure **79** or **0** is restated, your own re-measurement is
   quoted with its method, and any difference from `§1` is called out.
5. The gate you edited was **run**, red then green, not reasoned about.
