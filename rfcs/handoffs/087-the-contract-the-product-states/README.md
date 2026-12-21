# Series 087 — The contract the product states

**Series `087` is closed, 2026-12-22. Two units, two accepted first round.** **Nothing here is open and no further round is coming** — do not start work in this series again without a new handoff.

**What it delivered**: the product no longer states a contract it does not keep in either of the two places where it did. The CLI's refusal names an *option* instead of enumerating everything peisear accepts, **and an ignored positional argument is now reported** — so `peisear /etc/peisear.toml` says it read nothing from that file instead of starting as though nothing had been typed. `.github/SECURITY.md`'s supported-versions table is **deleted**, leaving the prose that was already the rule. The third statement, `HELP_TEXT`, was read and left alone **because it was already true** — which is why the population is three statements with two wrong, not "the CLI is bad".

**Both units proved the half that no test covers.** `CTR-001` built the binary and ran it; `CTR-002` read the rendered file and said what it now says. **That is the habit this series earned** — when `RFC 043 §7` deliberately declines an automated proof, what stands in for it is looking at the real thing and reporting what was seen.

**And the thing to carry forward**: both reports reached a right conclusion through a premise that was checkable and wrong — *"the four flag-only tests"* listing five, and *"no version number appears anywhere in the file"* when line 9 says *"has not yet reached 1.0"*. **In a series whose rule is that a statement is kept or it is not made, a report's own statements earn the same standard.**

**`CTR-001` was accepted first round, and the thing that earned it was not in the handoff.** The handoff's proof requirements are scoped to `cli_action`, a pure function — but **the half that actually ends the confusion lives in `main`, which no test covers**. The unit built the binary and ran it, and its report shows the real thing: the new refusal wording, `--version` still winning ahead of a trailing positional, both ignored arguments logged in order immediately before `starting peisear`, and the server reaching `listening`. **Do that with `CTR-002` too** — the proof there is also not automated (`RFC 043 §7` says so deliberately), so what stands in for it is reading the rendered file and saying what it now says.

**One habit from series `086` that `CTR-001`'s report missed, and `CTR-002` must not.** `CTR-001` renamed two test functions and did not state whether anything cited the old names. **The architect ran that sweep — zero citations anywhere in the tracked tree, so the rename was safe** — but `CLR-002` established one series ago that **a rename's deliverable includes the population searched for the old name**, because `requirements.md`'s `*Acceptance*` fields cite test names and a doc comment once cited one wrapped across a line break. **State the population, not the absence of hits.**

**And a count in a report is a claim**: `CTR-001`'s report says *"the four flag-only tests"* and then lists five. The five names were right and all five were verified untouched; the word was not.
is the first and larger unit; [`CTR-002`](CTR-002-the-table-that-restates-the-rule.md)
follows it and is three lines plus a heading. **One unit in flight at a time, as always.**

**Governed by [`RFC 043`](../../accepted/043-the-contract-the-product-states.md),
accepted 2026-12-21, unamended.** `0.83.0`'s first and only leg, and
**deliberately a small release** — `RFC 043 §8`. Two units is the whole series;
**do not look for a third**, and if you find something while working, report it
rather than folding it in.

**The rule this series carries**: *a statement the product makes to a user
about what it accepts or supports is kept, or it is not made.* `RFC 041`'s
rule pointed outward — from claims about this repository to the product's own
words to a user.

## What you are joining, and why it is small

**The owner accepted a three-unit `0.83.0` on 2026-12-21 and then asked the
architect to verify each unit against his fundamental philosophy. The check
struck all three**, plus two of the architect's own pagination candidates. One
question did it: **what bounds the row count each number was measured at, in
the product's own mechanics?** A sprint is a time box, so the sprints page's
260–308 ms needed 10,000 sequential date ranges. Capacity periods for one user
may not overlap, so `/settings`' 21 MB needed 10,000 of them. And `/today`'s
two N+1 loops are **bounded by a date window in their own SQL** — 56 days and
28 — so its 483.9 ms needed 10,000 issues completed inside 56 days, where five
closures a day costs about 14 ms. **The architect had read the loop without
reading the query feeding it.**

**`RFC 042`'s subject is therefore closed** and this series is not about
lists. `RFC 043 §3` holds the full table of what was struck; read it before
you wonder why the obvious next step was not taken.

## Working rules for this series

1. **One unit in flight.** `CTR-002` starts when `CTR-001` is accepted.
2. **Commit your own work** and push it; read CI **per job**
   (`gh run view <id> --json jobs`), not by the top-level label.
3. **Never `git checkout`, `git stash` or `git restore` a tree you do not
   solely own.** `git worktree add` for a clean baseline, plus a file copy.
   Two units in series `086` did exactly this and both were accepted first
   round.
4. **Scratch target directories under `.git-exclude/tmp/` via
   `CARGO_TARGET_DIR`.** Never `/tmp` — it is tmpfs here.
5. **Wait on a background run inside your own session** — a blocking loop that
   greps the completed log after the process exits. `CLR-002` did this after
   reading the architect's own admission that a background suite died at a
   session boundary, and it was the best moment of series `086`.
6. **The deliverable is the stated population, not the absence of hits.** This
   series' population is **three statements, two of them wrong**
   (`RFC 043 §1`), and `HELP_TEXT` is the one that is fine. **If you touch the
   message surface, say what you read, not only what you changed.**
7. **Report an improvement over the handoff explicitly.** If you find a better
   shape than the one specified, say so in the report rather than leaving the
   architect to find it in the diff.

## Units

| Unit | What it does | Depends on | State |
|---|---|---|---|
| [`CTR-001`](CTR-001-the-argument-nobody-is-told-about.md) | The refusal message stops enumerating, **and an ignored positional argument is reported**. No change to which arguments are accepted | — | **Accepted first round** `ad14790` — 10 tests, CI 56/56 at the job level, and it proved the untested half by running the real binary |
| [`CTR-002`](CTR-002-the-table-that-restates-the-rule.md) | Delete `.github/SECURITY.md`'s supported-versions table; keep its prose | `CTR-001` | **Accepted first round** `c13bf57` — five lines deleted, nothing else in the repository touched, CI 56/56 at the job level |

**Not a unit, and the architect's own**: `RFC 042`'s appendix gains a bound
beside each measured number, and `0.83.0`'s release notes state what
`0.82.0`'s figures do and do not mean. **Do not edit `RFC 042`, `ROADMAP.md`,
`CHANGELOG.md` or either specification.**
