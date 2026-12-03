# 072 — The upgrade an operator can actually follow

**Governing RFC**: [`rfcs/accepted/027-the-upgrade-an-operator-can-actually-follow.md`](../../accepted/027-the-upgrade-an-operator-can-actually-follow.md),
**accepted 2026-12-03** by the owner, without amendment.
**Two units**, independent of each other and reviewable separately:
[`LOG-001`](./LOG-001-the-field-a-tool-can-match.md) — the version field a tool
can match — and [`OPS-001`](./OPS-001-the-notes-that-are-not-there.md) — the
runbook's retired per-version section.
**Release**: `0.74.0` — row **authorized 2026-12-03**, the same day it was
proposed; `RFC 027` **accepted 2026-12-03**, also the same day and without
amendment; **both units accepted 2026-12-03**, one review round each. **The
cut is the owner's and has not been asked for.**

---

> **✓ All four entry criteria are met. Both units may start.**
> Criterion 1: `RFC 027` is in `rfcs/accepted/`, accepted 2026-12-03 — the
> path is named at the top of this file, which is the form the criterion's own
> machine check will read once that check is written. Criterion 2: the RFC's
> three questions are **resolved in the document** — `§4.1` the colour rule,
> `§3` acceptance-only widening, `§5.2` the retirement — and the audit that
> the third one needed was done before the RFC was written, not deferred into
> this series. Criterion 3: this directory. Criterion 4: `0.73.0`'s
> amendments were applied at its own cut.
>
> **What is *not* authorized is the cut.** Accepting an RFC, authorizing a row
> and approving a cut are three decisions in this project, and only the first
> two have been taken. `DEC-056`'s four legs — signed tag, pushed tag,
> `cargo publish --workspace`, `gh release create --verify-tag` — run only
> after exit criterion 7 and **never by the dev team**. Build, test, hand
> back.
>
> **⚠ Do not touch `docs/specification/requirements.md`.** `NFR-REL-012`
> already exists and reads `Implemented`; `RFC 027` `§3` widens its
> **acceptance** by one clause, and that edit happens **at the cut and is the
> architect's**, per `DEC-028`. Neither unit spends a new `FR`/`NFR` number,
> and neither opens a `§10.x` entry — `§3` says why.

## What this series is

`0.73.0` gave an instance the ability to say which release it is. **The
runbook that needed it gives an operator two instructions, and this series is
the measurement that both of them fail.**

**The first** (`upgrade-runbook.md:189–191`) says to run `peisear --version`
against the binary you are replacing, *"or check the `version` field on its
own startup log line."* Measured on the **released** `0.73.0` binary, stdout
redirected to a file: **5** lines carry `ESC` bytes and
`grep -c 'version=0.73.0'` returns **0**, because the subscriber colours its
output whether or not anything is watching and `version` and `=` are each
wrapped in escapes. The field is written and the documented string is never
contiguous.

**The second** (`upgrade-runbook.md:193`) points at *Per-version notes*,
which states that it is for *"migrations that warrant explicit operator
attention"*, states that it is *"Empty so far"*, holds **four** entries, and
labels the newest `### 0.10.0 → 0.10.1 (this release)` — **62 minor
versions** after that stopped being true.

Neither is a feature. Both are this project telling its operator something
untrue, which is the owner's second sentence — *UI/UX for users not to be
confused or misunderstand* — applied to the person who has to act on it.

## Working rules for this series

These reach you only through this file, so they are stated rather than
assumed:

- **No new dependency.** One line of configuration on an existing subscriber
  is the whole mechanism.
- **Two predicates that look alike answer different questions. Do not unify
  them.** `TTY-001` (series `052`) settled *can anyone answer a prompt* as
  `stdin.is_terminal() && is_foreground`, and `main.rs:203` uses it. This
  series asks *should output be coloured*, which is about **stdout**, the
  stream the log is on — measured, 6 lines to stdout and 0 to stderr. **No
  foreground check belongs in the colour rule**, and `LOG-001` `§3` says why.
  If you believe the two should share code, that is an escalation, not an
  implementation decision.
- **A guard before a green run.** This project does not ship a rule it has
  not seen fail. For `LOG-001` the red state is the **current** build, which
  is the easiest plant this series gets — use it, in the order `LOG-001` `§4`
  fixes.
- **Editing a gate means running that gate.** `LOG-001` edits
  `.github/workflows/test.yml`, which is itself a CI gate's source. Reading
  the other call sites is not enough: the job has to run. `OPS-001` edits a
  page that `docs/SUMMARY.md:27` includes, so `mdbook build` **and** the link
  check apply to it.
- **Re-derive anything this document numbers.** Three handoffs in a row have
  carried a number that was wrong — and this series' own release row carried
  **5** where the measurement was **16**, corrected at authorization. Every
  figure here was measured on 2026-12-03; re-measure before you rely on one,
  and say so when it differs.
- **Quote the runner, not a grep**, for any count either unit states.
- **Delete, do not reword.** `OPS-001` removes two false statements by
  removing what carries them. A rewritten preamble that still describes a
  section nobody maintains is the defect with better grammar.

## What the architect owes this series

- The row's authorization and the RFC's acceptance. **Both done** —
  2026-12-03, the same day, as two decisions rather than one.
- The audit that `RFC 027` `§5.2` rests on. **Done before the RFC was
  written**: 16 of 23 migrations postdate `0.10.1`; one of them,
  `0018_remove_issue_position`, warrants a note by the section's own test and
  has none; `0.38.0`'s own 94-line CHANGELOG section already carries it.
- **At the cut, per `DEC-028`**: `NFR-REL-012`'s acceptance gains the
  matching clause; both specifications' Appendix C rows; `external-design.md`'s
  `Covers release` field, **which is updated at every cut whether or not
  anything is amended** — the thing this architect got wrong at `0.73.0` and
  the dev team found. **Still owed.**
- The release recommendation at exit criterion 7, and the owner's approval of
  the cut. **Not yet.**

## Units

| ID | Handoff | What it is | Status |
|---|---|---|---|
| `LOG-001` | [the field a tool can match](./LOG-001-the-field-a-tool-can-match.md) | `with_ansi(std::io::stdout().is_terminal())` on the subscriber in `main.rs`, so the log is coloured for a person and plain for everything else. Case 6 in `test-cli-flags` **loses its ANSI-stripping `sed`** and asserts the raw string instead — the guard getting simpler is the evidence. Nothing else about the line changes: `version` stays first, `DEFAULT_FILTER` is untouched, stderr stays empty | **Accepted** — `3eb0b03`, accepted 2026-12-03, one round, no changes requested |
| `OPS-001` | [the notes that are not there](./OPS-001-the-notes-that-are-not-there.md) | Retires `upgrade-runbook.md`'s *Per-version notes* section — a false preamble, a false release label, four entries whose releases are all in the CHANGELOG archives, and one 35-release-old omission the archives already record better. Replaced by a short pointer, **not** a reworded preamble. The runbook already gives the same instruction twice elsewhere, which is the measurement the retirement rests on | **Accepted** — `8b7a024`, accepted 2026-12-03, one round, no changes requested; **it also found the architect's `16 of 23` wrong, now withdrawn** |

**Order**: either, or both at once — they share no file. One commit per unit,
per exit criterion 1.
