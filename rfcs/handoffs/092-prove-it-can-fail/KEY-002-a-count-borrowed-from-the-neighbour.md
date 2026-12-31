# KEY-002 — A count borrowed from the neighbour

**Round 1.** Governing: [`RFC 051`](../../accepted/051-measured-rather-than-inferred.md)
`D1`, and its **`§9` errata `E1` and `E2`, which you must read before you
touch anything** — `D1`'s own count is wrong and `E1` corrects it.

## §1 — the defect

`NFR-A11Y-001`'s normative sentence names **three** flows. Its status note
says *"all four flows"*. **The four is its neighbour's**: `NFR-A11Y-006 —
Mobile completion of key flows` names four in its own normative sentence —
*"reviewing and reading notifications; viewing `/today`; changing issue status
from the issue detail; viewing today's calendar"* — is `Met`, P1, and is the
requirement `external-design.md`'s mobile column points at.

**The two sets overlap in one member.** `NFR-A11Y-001`'s list-to-detail-to-back
and edit-and-cancel appear in none of `NFR-A11Y-006`'s other three.

The borrowing began at `QA-011` (post-`0.27.0`), whose own text reads *"The
requirement names four flows"*, and **nothing checks it**, which is how it
survived every release since.

## §2 — the scope, already triaged — read this before editing

**Exactly two occurrences are wrong, and six are correct.** The phrase
*four flows* occurs **five** times in `requirements.md` and **three** in
`external-design.md`. Verified at `0b451d0`:

| Site | Verdict |
|---|---|
| `requirements.md:3056` — *"across all four flows"* | **WRONG** — change it |
| `requirements.md:3068` — *"Adjacent, not in the four flows"* | **WRONG** — change it |
| `requirements.md:3488` | correct — `NFR-A11Y-006`'s own count. **Leave it** |
| `requirements.md:5629` | correct — cites `NFR-A11Y-006` by name. **Leave it** |
| `requirements.md:12175` | correct — that audit, and a frozen release row. **Leave it** |
| `external-design.md:537`, `:2878` | **a different sense entirely** — the four *destructive* flows that gained an interstitial at `0.25.0`. **Leave them** |
| `external-design.md:2259` | correct — points at `NFR-A11Y-006`. **Leave it** |

**Line numbers drift. Re-grep and re-triage on your own tree rather than
trusting these numbers** — and if your triage disagrees with this table,
**report that instead of acting on either**. A correction unscoped to every
place that states the thing is how this kind of repair goes wrong; a
correction that over-reaches and edits a correct sentence is how it goes
wrong in the other direction. Six of the eight are correct as written.

**Nothing outside the two specifications is corrected.** `QA-011` is where the
borrowing began, but **a handoff is a frozen record of what was asked, not a
document brought up to date** — the same holds for `rfcs/done/`, the other
handoffs, and the `history/` snapshot. **The origin is named, not rewritten.**

## §3 — the work

1. **Correct the two occurrences** so they state three, not four.
2. **Close the population sentence.** `RFC 051 D1` was accepted by the owner
   on 2027-01-01 with its question answered as put: *"Every primary flow"* is
   **defining**, not illustrative, and the three named flows are the
   population. **Say so in the entry**, so the next reader does not have to
   re-derive it from an em-dash apposition. `NFR-A11Y-006`, which closed its
   population in its own sentence with a semicolon list, is the shape to
   follow.
3. **Leave the adjacency note's substance alone.** `/settings` and sign-out
   stay outside the population, reachable through the header dropdown. Only
   its *count* is wrong.

## §4 — what this unit does NOT do

- **It does not move the status.** That is `KEY-003`.
- **It does not touch `NFR-A11Y-006`.** That requirement is correct and `Met`.
- **It does not touch `browser-checks/`.** `KEY-001` owns that this round.
- **It does not amend `QA-011`.** See `§2`.

## §5 — acceptance criteria

1. `requirements.md:3056` and `:3068` (as re-located on your tree) state
   **three**, and `NFR-A11Y-001` now **states that the three named flows are
   the population**.
2. **Every other occurrence of the phrase in both specifications is
   byte-identical to `0b451d0`.** Show this: `git diff --stat` on the two
   files, and a grep of the phrase with each hit's verdict.
3. Your review request states the count you measured in `NFR-A11Y-001` and the
   **command you ran to get it** — not a count read by eye. If it is not two,
   say so and stop.
4. `cargo fmt --all -- --check` exit 0 and `cargo test -p peisear-web --lib`
   reporting its own `test result:` line — **run because `spec_scan` reads
   `requirements.md`**, so this is the gate your edit touches, not an
   incidental one.
