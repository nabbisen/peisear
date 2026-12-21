# Series 087 — The contract the product states

**`CTR-001` is open. Start it now.** [`CTR-001`](CTR-001-the-argument-nobody-is-told-about.md)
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
| [`CTR-001`](CTR-001-the-argument-nobody-is-told-about.md) | The refusal message stops enumerating, **and an ignored positional argument is reported**. No change to which arguments are accepted | — | **Open — start here** |
| [`CTR-002`](CTR-002-the-table-that-restates-the-rule.md) | Delete `.github/SECURITY.md`'s supported-versions table; keep its prose | `CTR-001` | Waiting |

**Not a unit, and the architect's own**: `RFC 042`'s appendix gains a bound
beside each measured number, and `0.83.0`'s release notes state what
`0.82.0`'s figures do and do not mean. **Do not edit `RFC 042`, `ROADMAP.md`,
`CHANGELOG.md` or either specification.**
