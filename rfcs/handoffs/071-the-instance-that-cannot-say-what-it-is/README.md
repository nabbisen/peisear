# 071 — The instance that cannot say what it is

**Governing RFC**: [`rfcs/accepted/026-the-instance-that-cannot-say-what-it-is.md`](../../accepted/026-the-instance-that-cannot-say-what-it-is.md),
**accepted 2026-12-01** by the owner, without amendment.
**Two units**, independent of each other and reviewable separately:
[`VER-001`](./VER-001-the-version-it-is-running.md) — the version, in the log
line and in two flags — and [`DOC-001`](./DOC-001-the-first-ten-minutes.md) —
five documentation repairs in the newcomer path.
**Release**: `0.73.0` — **both units accepted 2026-12-02**, one review round each; the candidate is `REL-0.73.0-release-candidate.md` in this directory, and **the cut is the owner's and not yet approved**.

---

> **✓ All four entry criteria are met. Both units may start.**
> Criterion 1: `RFC 026` is in `rfcs/accepted/`, accepted 2026-12-01 — the
> path is named at the top of this file, which is the form the criterion's own
> machine check will read once that check is written. Criterion 2: the RFC's
> one open question is **resolved in the document**, not left to you —
> `§4.4`, `--help` names `configuration.md` and does not restate its
> variables. Criterion 3: this directory. Criterion 4: `0.72.0`'s amendments
> were applied at its own cut.
>
> **✓ The `0.73.0` row was authorized by the owner 2026-11-30, re-scoped the
> same day, and re-authorized on the re-scoped text.** Read the row as it
> stands now; its earlier text is kept above the re-scope **as the record of
> what was authorized first**, not as instruction.
>
> **What is *not* authorized is the cut.** Accepting an RFC, authorizing a row
> and approving a cut are three decisions in this project. The third has not
> been taken. `DEC-056`'s four legs — signed tag, pushed tag,
> `cargo publish --workspace`, `gh release create --verify-tag` — run only
> after exit criterion 7 and **never by the dev team**. Build, test, hand
> back.
>
> **⚠ The specification amendments for this series are already written, and
> that is unusual.** `NFR-REL-012` is in `requirements.md` reading
> **`Specified`**, Appendix A's Release row is re-summed, and `§10.67` is
> **open**. They were written at the RFC's acceptance, the same way
> `FR-AUTH-006` was at `RFC 025`'s. **So the entry you are implementing
> against already exists — read it, and do not write a second description of
> the same thing.** Moving `NFR-REL-012` from `Specified` to `Implemented`,
> and closing `§10.67`, happen **at the cut and are the architect's**, per
> `DEC-028`.

## What this series is

An installed peisear cannot tell anyone which release it is, and this
project's own operations guide instructs the operator to read the CHANGELOG
of every version they skip.

Measured on a real binary 2026-11-30: `--version`, `--help`, `-V` and `-h`
each **start a web server and bind a port** — exit 124 under a 6-second
timeout in all four cases, still serving — printing nothing, erroring
nothing, and never warning that the argument was ignored. The workspace
carries **0** argument-parsing sites and **0** uses of `CARGO_PKG_VERSION`.
The startup log names the database and the address and not the version.
`/health` returns `ok`. The version survives only in the archive filename,
discarded at `tar xzf`.

`RFC 026` orders the remedy on the harm rather than on convention: **the
startup log line first**, because `upgrade-runbook.md` needs the version of
the instance that is **running**, and the two flags second.

The second unit is the rest of the owner's question — *are the guides for new
users and installation kind and easy enough?* **They mostly are**, and
`RFC 026` `§2` records what is good so this series is not read as a verdict on
them. `DOC-001` is the measured remainder.

## Working rules for this series

These reach you only through this file, so they are stated rather than
assumed:

- **No new dependency.** Two flags do not earn `clap`; `RFC 026` `§4.2`
  decided this and says why. If you believe the refusal case needs a parser,
  that is an escalation, not an implementation decision.
- **No migration, no new column, no new route, no new screen.** Nothing in
  either unit touches storage or the router. `§7` of the RFC names the
  authenticated-interface version line as a **separate proposal** —
  deliberately not here.
- **Nothing on `/health`.** It is anonymous and `RFC 026` `§4.3` is the
  decision. Not an oversight to improve on.
- **A guard before a green run.** This project does not ship a rule it has
  not seen fail: plant each new assertion and **watch it fail** before
  trusting it. For `VER-001` the red state is today's binary, which is the
  easiest plant this series will ever get — use it.
- **Re-derive anything this document numbers.** Two handoffs in a row have
  carried a number that was wrong by one — `SES-001`'s migration index and
  `PWD-001`'s own step 5. Both were caught by the implementer. Do that again,
  and in particular **re-run the four-flag measurement yourself** against
  your own build before you fix it, so you know what red looks like here.
- **Quote the runner, not a grep**, for any count either unit states.
- **Mind the pipes.** `DOC-001` edits a Markdown **table cell** in
  `configuration.md`. An unescaped `|` ends a cell even inside a code span;
  `\|` is required. This project has shipped a torn table cell for three
  releases before.

## What the architect owes this series

- The row's authorization and the RFC's acceptance. **Both done** —
  2026-11-30 and 2026-12-01.
- `NFR-REL-012`, Appendix A's re-summed Release row, and `§10.67`.
  **Done at acceptance, 2026-12-01**, which is why the entry already exists
  for you to read.
- **At the cut, per `DEC-028`**: `NFR-REL-012` `Specified` → `Implemented`
  with its acceptance citation naming the tests that actually exist; `§10.67`
  closed; Appendix C's `0.73.0` row. **Still owed.**
- `external-design.md`: **this said "nothing owed" and was wrong — corrected
  2026-12-02.** Neither unit changes a screen, a route or a rendered state,
  which is true and is not the whole question: the document carries a
  **`Covers release`** field and an Appendix C row that are updated **at every
  cut, amendment or not** — `0.63.0` through `0.70.0` each read *"nothing in
  this document is amended"* under their own version number. Both are updated
  for `0.73.0` at the cut. Found by the dev team re-verifying the release
  candidate, against the architect who wrote the claim twice.
- The release recommendation at exit criterion 7, and the owner's approval of
  the cut. **Not yet.**

## Units

| ID | Handoff | What it is | Status |
|---|---|---|---|
| `VER-001` | [the version it is running](./VER-001-the-version-it-is-running.md) | The startup log line carries `CARGO_PKG_VERSION`; `--version` and `--help` print and exit `0` **before any port is bound**; an unrecognised leading-`-` argument is **refused by name** instead of silently starting a server. The decision lives in a pure function in `crates/peisear/src/lib.rs`, per `NFR-MNT-001`, with `main.rs` as the shell that performs it. Closes `NFR-REL-012`'s acceptance and `§10.67` | **Accepted** — `59769a1`, review fixups `c81abad`, accepted 2026-12-02 |
| `DOC-001` | [the first ten minutes](./DOC-001-the-first-ten-minutes.md) | Five repairs: `first-run.md` loses an opening and a `## Launch` section addressed to an audience nothing routes there (one sentence **moves** rather than being deleted); `install.md`'s Option A gains the two first-run questions **with the qualification that makes it true**; four bare internal references become prose or links; the PostgreSQL section moves below *What you'll see*; and one new sentence says the Option A/B/C choice commits that installation's data to SQLite | **Accepted** — `57f5db0`, review fixups `35f60a4`, accepted 2026-12-02 |

**Order**: either, or both at once — they share no file. One commit per unit,
per exit criterion 1.
