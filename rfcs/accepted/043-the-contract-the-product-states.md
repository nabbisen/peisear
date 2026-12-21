# RFC 043: The contract the product states

**Status**: **Accepted** 2026-12-21 by the owner, *"Yes. Accepted."*, proposed
the same day and **unamended** — the fourth RFC in a row accepted as written.
*Proposed 2026-12-21 by the architect, on the owner's "Yes. Proceed.", from
the wreckage of a scope the owner had already accepted: he accepted a
three-unit `0.83.0` and then asked that each unit be verified against his
fundamental philosophy; **the verification struck all three**, and this RFC
is what survived it (`§3`).*
*Its acceptance authorizes the rule in `§2` and the two units in `§5`,
including **an edit to `.github/SECURITY.md`, which is the owner's file** —
`§5.2` says plainly what that edit is and offers to leave it to him.*
*It authorizes **no change to which arguments peisear accepts** (`RFC 026
§4.2` settled that and is not reopened), no new check, and no specification
amendment.*
*Implemented by series [`087`](../handoffs/087-the-contract-the-product-states/README.md).*
*`0.83.0`'s first and only leg, and a deliberately small one — `§8`.*

---

## Summary

**The product does not state a contract it does not keep.** Two places where
it does: a refusal message that enumerates what peisear accepts while
accepting and ignoring something outside the enumeration, and a security
policy whose supported-versions table says `0.2.x` against a published
`0.82.x` and contradicts its own prose two lines above. `RFC 041` made this
rule for claims **about** this repository; this one points it at the words
the product says **to a user**.

## 1 — What was found, measured at source

**(a) The CLI's refusal message overstates its own contract.**
`crates/peisear/src/main.rs:73` prints, on an unrecognised option:

> `Error: unrecognised argument {arg:?} -- peisear accepts --version/-V and --help/-h`

That is a **complete enumeration**, and the code enforces it **only for
arguments beginning with `-`** (`lib.rs:104`). A positional argument is
matched by `_ => {}` and **discarded**: `cli_action` returns `Serve`, and
`peisear /etc/peisear.toml` starts a server that read none of that file and
said nothing about it. **`RFC 026 §4.2` decided the behaviour deliberately** —
*"anything that is not a leading `-` is left alone, so no existing invocation
changes behaviour"* — and it also rejected a subcommand space. **The
behaviour is right. The sentence is wrong**, and `ROADMAP.md`'s own row for
this says so: what remains is *"at most one sentence's wording"*.

**(b) `.github/SECURITY.md` names a supported version nobody runs.** Its
prose states the rule correctly — *"Only the **most recent minor release**
receives security fixes"* — and two lines below, a table says:

| Version | Supported |
|---|---|
| 0.2.x | ✅ |
| < 0.2.x | ❌ |

**`0.2.x` has not been the most recent minor release since 2026**, and
`0.82.x` is published. A reporter checking which versions are fixed reads a
table that **does not list their version at all** and contradicts the
sentence above it.

**(c) `HELP_TEXT` was read and is correct.** `main.rs:20` lists two options
and the default bind address. **It claims no enumeration of accepted
arguments**, so it is not part of this population. Stating that is part of
the finding: the population is **three statements, two of them wrong**, not
"the CLI is bad".

## 2 — The rule

**A statement the product makes to a user about what it accepts or supports
is kept, or it is not made.**

Two corollaries, both of which decide something in `§5`:

1. **An enumeration is a promise.** *"peisear accepts X and Y"* says nothing
   else is accepted. If something else **is** accepted, the sentence is
   false even when the behaviour is intended.
2. **A restatement of a rule is maintenance the rule did not ask for.**
   `SECURITY.md`'s prose is the rule; its table is the same rule in a form
   that **goes stale at every cut**. The answer is **removal**, not an
   update — this is the `Amended` field's exact failure mode, deleted in
   `RFC 041`, and a table that must be edited 80 times to stay true was
   never worth having.

## 3 — What the verification struck, and why it matters here

The owner accepted a `0.83.0` of three units — a per-row-query population,
`/today`'s two N+1 loops, and `/teams/{slug}/sprints`'s summary loop — and
then asked for the philosophy check. **One question struck all three: what
bounds the row count each number was measured at, in the product's own
mechanics?**

| Struck | The bound that struck it |
|---|---|
| `/teams/{slug}/sprints`, measured 4 ms → **260–308 ms** | **A sprint is a time box** (`starts_on`/`ends_on`, one active per team). The number needed **10,000 sequential date ranges** — 27 years at one day each |
| `/today`'s two loops, measured 9.4 ms → **483.9 ms** | **Both loops are bounded by a date window in their own SQL** — 56 days for estimation skew, 28 for burnout drift. The number needed **10,000 issues completed inside 56 days**: 178 a day for two months. At five closures a day, the cost is **~14 ms and ~7 ms** |
| The population unit | The class it existed to bound is **already bounded** everywhere it was found |
| `/settings` at **21 MB**, the largest response in `RFC 042`'s appendix | **Capacity periods for one user may not overlap** (`user_capacities.rs:26`). 10,000 of them is 27 years at one day each |
| `/health/{indicator}/basis` at 2.7 MB — the architect's own candidate while writing this | **The owner's criterion, not the architect's**: if a **14.2 MB** board is whole by design, 2.7 MB of the same project's issues cannot need paging because nobody has argued wholeness for it |

**This is not the projection `RFC 042 §3` rejected.** That was *"the realistic
row count at 5–30 users after one, three and five years"* — 36 guesses about
adoption. This asks what a row **is**, and the schema and the constants
answer it.

## 4 — `RFC 042`'s subject is closed, and one sentence of its record is owed

**Closed.** It found one defect — search silently cutting at page 4, real,
reachable, needing no scale at all — and `0.82.0` fixed it. Everything else
the ladder measured is **deliberately whole** (the board, the plan page) or
**structurally bounded** (`§3`). The only unbounded dimension is one thing
seen three times: **a project's own issue set**, two of whose three views are
the design-whole ones.

**The owed sentence.** `0.82.0`'s changelog says *"eleven grow in bytes
without any cap"*. That is **true of the query and misleading about the
route**. `RFC 042`'s appendix states its seeding plainly but not the bound
beside each number. **The architect's half of this release**, not a unit:
the appendix gains a bound column, and `0.83.0`'s notes say what the previous
release's numbers do and do not mean. **It is corrected in public, in the next
release's own notes, rather than edited quietly into the last one's.**

## 5 — Units

### 5.1 — `CTR-001`: the sentence, and the argument nobody is told about

**Two changes, no behaviour change to which arguments are accepted.**

1. **The message stops enumerating.** The refusal is about an **option**, so
   it says so, naming the two options it does accept without claiming they
   are the whole of what peisear takes.
2. **An ignored positional is reported.** `CliAction::Serve` carries the
   arguments it ignored; `main` logs one line per ignored argument beside
   `starting peisear`. **The server still starts** — `RFC 026 §4.2` is kept
   exactly — but `peisear /etc/peisear.toml` now says that it read nothing
   from it.

**Why the second change is in scope and not creep**: the sentence alone would
leave the actual confusion in place. A user who passes a config path is not
confused by the wording of a message they never see; they are confused by a
server that started as if they had typed nothing. **Fixing only the sentence
would be fixing the part that is easy to prove.**

**This changes a public type** — `CliAction::Serve` gains a field — in the
`peisear` crate. It is a binary crate, but it is published, so the changelog
says so under *Changed — API*, as `0.82.0` did for `peisear-storage`.

### 5.2 — `CTR-002`: the table, deleted

**Delete the supported-versions table from `.github/SECURITY.md`; keep the
prose.** Nothing else in that file changes.

**This file is the owner's.** Accepting this RFC is the confirmation that the
edit may be made. **If he would rather make it himself, this unit is struck
and the diff is handed to him instead** — it is three lines plus a heading,
and the release loses nothing but a commit.

## 6 — Proof required

- **`CTR-001`**: `cli_action`'s own test module gains cases for **the ignored
  set** — a positional, several positionals, a positional **after** a
  recognised option, and a non-Unicode byte sequence (the case `main.rs`'s
  comment already names, which must still serve and still not panic). **The
  ignored arguments are asserted as a value, not as a log line**, which is
  why they are carried on the variant rather than printed from inside
  `cli_action`.
- **`CTR-001`**: no test asserts the message's exact wording. **That is
  deliberate** — a test that pins a sentence's characters is a claim nobody
  reads, which is `RFC 041`'s own rule applied to this RFC's own proof.
- **`CTR-002`**: none. `SECURITY.md` is read by people, and the proof is that
  the sentence and the table no longer disagree because the table is gone.
- **Both**: `fmt`, `clippy -D warnings`, the full suite, and CI green per
  job on the unit's own commit.

## 7 — What this RFC does not do

- **It does not change which arguments peisear accepts.** `RFC 026 §4.2` is
  not reopened: no subcommands, no config-path argument, and a positional
  still serves.
- **It does not add a check** for either statement. The CLI's ignored set is
  read by a test because it is a value; the security policy is read by
  people, and a check that parses a markdown table to compare it with
  `Cargo.toml` would be a mechanism guarding a document this RFC is deleting
  half of.
- **It does not touch `RFC 042`'s design text**, only its appendix's
  presentation of numbers (`§4`), and that is the architect's half.
- **It paginates nothing**, and it does not reopen the board, the plan page or
  the basis route. `§3` records why.

## 8 — Bounds

**This is a small release and it is proposed as one.** Two units, one of them
three lines, plus the architect's half. The population in `§1` is **closed
and counted**: three self-descriptive statements, two wrong.

**Manufacturing a third unit to make `0.83.0` look like a release is the move
this project's philosophy refuses.** `0.82.0`'s subject closing honestly —
one real defect found, fixed, and the rest shown to be bounded or
deliberately whole — is worth more than a leg assembled to fill a number. If
the owner wants more in this release, **the candidates are listed in
`ROADMAP.md`'s *Unscheduled work*, and the architect's recommendation is that
none of them is ripe**: each needs either a design decision that is the
owner's, or a measurement whose instrument does not yet exist.
