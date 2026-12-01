# RFC 026: The instance that cannot say what it is — and the newcomer's first ten minutes around it

**Status**: **Accepted** 2026-12-01 by the owner, on the document as proposed
the same day, **with no amendment before acceptance** — unlike the two
before it, `RFC 024` (amended once) and `RFC 025` (twice), each on the
owner's philosophy review. *Stated as a comparison with those two, which is
what was checked, not as a streak over the whole series.* *Accepting it confirms `§6` (no second container tag, no second
archive set, no runtime backend selection) and authorizes `§5`'s fifth item,
the one piece of new scope it carries.*
*Proposed 2026-12-01 by the architect.*
*This is release-cycle entry criterion 1 for `0.73.0`, whose row in
`ROADMAP.md`'s *What ships next* was authorized 2026-11-30 and
**re-authorized the same day** after a philosophy review reversed the
architect's own ranking of its contents.*
*Numbered 026, re-derived from the folders rather than trusted: `000`–`013`
and `015` are in `done/`, `014`, `016`–`022`, `024` and `025` in `accepted/`,
`023` is spent with no file anywhere (the withdrawn branching policy), and
`proposed/` was empty.*
**Author**: the architect. **Supersedes nothing.**
**Proposes one new requirement** — `NFR-REL-012`, the first free number in
that family — and **opens one register entry**, `§10.67`, for the gap it
closes.
**Related requirements**: `NFR-REL-001` (semantic versioning, `Implemented`),
`NFR-REL-009` (released artefacts), `NFR-REL-010` (published container
image), `NFR-REL-011` (the documented install paths are exercised),
`NFR-CMP-007` (PostgreSQL's persistent state).
**Related RFCs**: `RFC 017` (the first five minutes — the install paths this
one reads as a newcomer), `RFC 020` (the first thing it says — the first-run
wizard), `RFC 021` (what "supported" means — the document `§6` is decided
against).

---

## Summary

**An installed peisear cannot tell you which version it is**, and the
project's own operations guide requires exactly that.

Measured on a real binary 2026-11-30: `--version`, `--help`, `-V` and `-h`
each **start a web server and bind a port** — exit 124 under a 6-second
timeout in all four cases, still serving — with no version, no help, no
error, and no warning that the argument was ignored. The workspace has **0**
argument-parsing sites and **0** uses of `CARGO_PKG_VERSION`. The startup log
names the database and the address and not the version. `/health` returns
`ok`. Meanwhile `upgrade-runbook.md:181` instructs the operator that
**"CHANGELOG entries for each version you skip should be read"**, against
forward-only migrations and a rollback that loses writes — an instruction
nobody can follow without knowing where they are. The version survives only
in the archive filename, discarded at `tar xzf`.

**This is `§10.41`'s class live** — a documented path the shipped artefact
cannot satisfy — and it is registered nowhere: it appears only inside closed
`§10.49`, as an aggravating circumstance of a different defect.

The remedy this RFC proposes is **the startup log line first and the flags
second**, in that order and for that reason: a flag reports a binary you
still have, and the harm is about the instance that is **running**.

Four documentation defects in the same newcomer path ride with it (`§5`),
and one question the owner asked during scoping — *can users select the DB
system flexibly?* — is **decided here rather than left open**: no second
container tag, no second archive set, no runtime selection (`§6`).

---

## §1 — the measurements this comes from

All taken 2026-11-30 unless dated otherwise, and each one re-derived at
source for this document rather than carried from the row.

**(1) The version, four ways, on a real binary.** `--version`, `--help`,
`-V`, `-h`: each binds the port and serves. Not one of them prints anything
or exits. Static confirmation of why: **0 hits** across `crates/` for
`env::args`, `args_os`, `clap`, `argh`, `structopt`, `lexopt` and `getopts`;
`main.rs` is `#[tokio::main] async fn main() -> ExitCode` matching on
`run()`, with no argument handling anywhere in the call graph. **0 hits** for
`CARGO_PKG_VERSION`.

**(2) The startup log line exists and is one field short.**
`crates/peisear/src/main.rs:177` is a single `tracing::info!` with
`database = %config.loggable_database_url()` and `addr = %config.bind_addr`,
message `"starting peisear"`. Its own comment records that the database URL
is **redacted at the source** rather than inline, so that a future second
startup line cannot reintroduce the leak (`SEC-001` §1) — which makes this
line, and not a new one, the right place for a third field.

**(3) `first-run.md`'s opening addresses an audience nothing routes there.**
All three install options send the reader to that page
(`getting-started/README.md:10`, `install.md:124`, `docs/README.md:16`), and
it opens *"With Rust installed"* — linking `build-from-source.md` —
*"a working peisear instance is one command away"*, followed by a `## Launch` section whose only
commands are `cargo run --release -p peisear` *"from the workspace root"*,
with *"~10 minutes on a cold cache"*. **Options A and B have no `cargo`, no
workspace root, and a server already running.** `build-from-source.md:56`
*"Get the code and run it"* already carries that launch, the `.env.example`
alternative, and the same two first-run questions — **so this is duplicated
content in the wrong file**, and it is the first thing a newcomer reads after
succeeding.

**(4) `install.md` is less kind than the `README.md` that hands off to it.**
`README.md` documents `./peisear` as *"asks two quick questions on first run
(enter twice for the defaults)"*. `install.md`'s Option A shows the URL and
nothing else, and its *What you'll see* says the server *"starts with no
configuration required"* without ever mentioning the prompts — the deeper
guide omitting the newcomer's very first interaction. **Two is the right
number, measured rather than copied**: `wizard::run_wizard` resolves exactly
two prompt answers, the database path (default `data/app.db`) and the bind
address (default `127.0.0.1:3000`). *`RFC 020` specified five; implementation
narrowed it to two, the same kind of variation `RFC 015` §9 records for
itself. Nothing here is wrong — but anybody writing this sentence from the
RFC rather than from the product would write "five".*

**(5) Four bare internal references in newcomer pages**, none a link and none
resolvable by someone who has read nothing: `RFC 018` (`install.md:66`),
`§10.48` and `SUP-001` (`install.md:85`), `RFC 017` (`configuration.md:58`).

**One flow point, smaller than the five.** `install.md`'s *Running against
PostgreSQL instead* sits **before** *What you'll see*, so a reader on the
happy path scrolls past `--no-default-features`, additive Cargo features and
`§10.48` to reach the screenshot of success.

**Not measured, and stated as such rather than claimed.** `install.md`'s
Option B uses a relative bind mount, `-v ./data:/data`. Docker is not
installed on the machine this was measured on, so whether older Docker
versions accept a relative path was **not** verified, and this RFC does not
assert it is broken.

---

## §2 — what is already good, so this is not read as a verdict on the guides

The owner's question was whether the new-user and installation guides are
kind and easy enough. **They mostly are**, and recording that is part of
answering honestly rather than only listing defects:

- `README.md`'s Quick Start opens *"Nothing to install first"*, offers three
  paths, and tells each one what its own first start does.
- `docs/getting-started/README.md` is **17 lines** and three steps.
- `configuration.md` leads with *"You don't have to write this file
  yourself."*
- `build-from-source.md` **withdrew its own system-wide symlink advice** and
  says why.
- `first-run.md`'s walkthrough carries a screenshot per step.
- `install.md`'s PostgreSQL section opens, in bold, with **"Only Option C
  reaches it"** and names the archives and the image as SQLite only — the
  one place a reader could be misled about backends, and it is not.

The defects in `§1` are the measured remainder, not the shape of the whole.

---

## §3 — the requirement this proposes

**`NFR-REL-012` — A running instance states its version.**

> A running peisear instance MUST state the release it is, and a delivered
> peisear binary MUST state the release it is without being started as a
> server.
>
> *Acceptance*: the startup log line names the version;
> `--version` and `--help` each print and exit `0` **without binding a
> port**; an unrecognised leading-`-` argument is refused by name with a
> non-zero exit rather than ignored.

**Why a requirement and not only a fix.** `NFR-REL-001` already requires
semantic versioning and a single workspace version, and `NFR-REL-009`/`-010`
require the artefacts to exist — **none of them requires the artefact to say
which release it is**, which is the same gap `NFR-REL-011` had to be written
for one level up: the artefacts existed and nothing required the documented
instructions to work. The version is the one fact every upgrade, every bug
report and every CHANGELOG instruction depends on, and it is currently
unobtainable from a running instance by design rather than by oversight.

**`§10.67` opens with it**, and closes in this release. The entry's subject
is not the missing flag: it is that **a `MUST`-shaped instruction in
`upgrade-runbook.md` has been unsatisfiable since the first release that had
a predecessor to skip from**, and that the gap was visible inside a closed
register entry without ever being registered as one of its own.

*Priority*: **P1**. Not P0 — nothing is unsafe and no data is at risk; the
cost is an operator who cannot follow their own runbook.

---

## §4 — the mechanism

### §4.1 — the log line first

Add one field to the existing `tracing::info!` in `crates/peisear/src/main.rs`:

```rust
tracing::info!(
    version = %env!("CARGO_PKG_VERSION"),
    database = %config.loggable_database_url(),
    addr = %config.bind_addr,
    "starting peisear"
);
```

**Why this is first and not the flag.** The harm in `§1` is
`upgrade-runbook.md:181`, which needs the version of the instance that is
**running**. A flag reports a binary somebody still has and remembered to
ask; the log line records every start of every instance without anyone
remembering anything, and it lands in whatever the operator already keeps.
`env!` rather than `option_env!`: `CARGO_PKG_VERSION` is always set by Cargo,
and a silent `unknown` would be the exact failure this RFC exists to end.

**It goes on this line rather than a new one**, per the `SEC-001` §1 comment
already sitting above it.

### §4.2 — `--version` and `--help`, printing and exiting

Both print to stdout and exit `0` **before any port is bound, any
configuration is resolved, and any database is opened** — so neither can
fail for a reason unrelated to what it was asked.

**No argument-parsing dependency.** Two flags do not earn `clap` and its
graph; *Less is more* applies to the dependency list as much as to the
design, and this product's whole promise is one binary. The handling is a
match on the process's own arguments, in `peisear`'s `main.rs`, before
`run()` does anything.

**An unrecognised leading-`-` argument is refused, not ignored.** This is the
part that matters most and the part a minimal fix would miss: today's defect
is not only that `--version` prints nothing, it is that **it silently starts
a server instead**, which is the worst available behaviour because it looks
like success. The refusal names the two arguments the binary knows and exits
non-zero — the same shape this product already uses where it refuses well:
`peisear-storage`'s `compile_error!` naming the correct feature combination,
and `Config`'s refusal naming `JWT_SECRET` when a PostgreSQL URL has no
filesystem path to persist a generated key beside.

**A bare `peisear` with no arguments is unchanged.** Anything that is not a
leading `-` is left alone, so no existing invocation changes behaviour.

### §4.3 — where the version must not go, and why

**Not `/health`.** It is anonymous — `image.yml`'s own walk curls it with no
cookie — and a version on an unauthenticated endpoint tells a stranger which
advisories to try against an instance they have only just found. The
philosophy's own *safe and secure* is the deciding clause, and the operator
who needs the version has the log line and the binary.

**Not the first-run wizard's output.** It runs once, before the instance has
a history, and `RFC 020`'s own rule is that it is skipped entirely when
configuration exists or stdin is not a terminal — so it is the one surface
guaranteed absent exactly when an upgrade happens.

### §4.4 — the one open question, resolved rather than handed up

Release-cycle entry criterion 2 requires open questions to be resolved, or
defaulted and recorded. The row named one: **should `--help` list the
environment variables `configuration.md` documents, or name that page and
stop?**

**Resolved: name the page and stop.** `RFC 019`'s rule is that a thing is
stated **once, in the document it governs, at a location the other mentions
point to**, and `configuration.md` is that document — it already leads with
*"You don't have to write this file yourself"* and carries every variable
with its default and its meaning. A `--help` that lists them creates a second
home that will drift from the first, which is a continuous maintenance cost
the owner weighs above initial cost. The smaller one is also the one that
cannot be wrong.

So `--help` prints: what peisear is, the two arguments it accepts, the URL it
will serve on by default, and one line pointing at `configuration.md`.

### §4.5 — the test, red before it is green

Per this project's standing rule, **nothing here ships on a rule that has not
been seen to fail.** The planted state is today's: a test asserting that
`--version` exits `0` and prints a version without binding a port is red
against the current binary, and must be watched failing before the fix lands.

---

## §5 — the documentation repairs, with their exact scope

Each of these is a documentation change in the same newcomer path, and
**none of them is a release of its own** — they ride with `§4` rather than
earning a number.

1. **`first-run.md` loses its opening and its `## Launch` section**
   (`§1`'s defect 3), replaced by an opening that is true for all three
   install options: you have a server running, here is what to do in it, and
   the cargo path is `build-from-source.md`'s. **One sentence moves rather
   than being deleted** — the *"roughly 300 crates; expect ~10 minutes on a
   cold cache"* expectation, which is real and which
   `build-from-source.md` does not currently state.
2. **`install.md`'s Option A gains the two first-run questions**, matching
   `README.md`, and **the qualification that makes it true**: the questions
   appear when a terminal runs it with no configuration present, which is
   Options A and C — **the container never meets the wizard** (`RFC 020`'s
   own skip rule), so *What you'll see* must not promise prompts to Option B.
3. **The four bare references become links or prose** (`§1`'s defect 5).
   `RFC 018` and `SUP-001` are internal identifiers a newcomer cannot
   resolve and does not need: the sentence should say what is true — the
   backend is proven against a real server in CI — and link `scaling.md` for
   the rest. `§10.48` likewise.
4. **The PostgreSQL section moves below *What you'll see***, so the happy
   path reaches the screenshot of success before the backend detour.
5. **One sentence that is new scope, and is named as such.** The choice a
   newcomer makes in minute one — Option A, B or C — **commits that
   installation's data to SQLite**, because the PostgreSQL feature is *"a
   second backend to start fresh with, not a converter, and `peisear migrate`
   does not exist"* (`scaling.md:145`). Today that irreversibility is stated
   **only** in an operations page the newcomer has not read. `install.md`
   tells them which option reaches PostgreSQL; it does not tell them the
   choice cannot be undone with their data in hand. **This is the architect's
   recommendation and it was proposed after the row's re-authorization**, so
   accepting this RFC is what authorizes it.

---

## §6 — the database question, decided

The owner asked, while this row was being scoped: *"Is it able for users to
select DB system flexibly?"* and then, on the architect's recommendation of a
PostgreSQL container tag: *"The tag, perhaps. Verify carefully it matches my
fundamental philosophy."*

**Verified, and the recommendation is withdrawn. No second container tag, no
second archive set, no runtime backend selection.**

**Nothing is broken.** `RFC 021` is the document that defines the word, and
all four of its conditions hold for PostgreSQL: it is reachable from the
getting-started documentation (Option C, with `install.md` saying in bold
that only Option C reaches it); its variables are documented where
configuration is documented; CI exercises it on the same population as the
default — **35 of 35** `peisear-web` integration targets, counted from
`cargo metadata` and matched name-by-name against the postgres job's own
`--test` selectors; and its version range is declared, `postgres:17`, a range
of one stated as such. `NFR-REL-011`'s `SUP-003` amendment walks that install
path to an authenticated session in CI.

**The tag's cost is not its build.** `NFR-REL-011` requires every path
`install.md` offers to be exercised **by a job, on the artefact that path
actually delivers, reaching an authenticated session**. A published,
documented PostgreSQL image is a **fifth path**: `image.yml` has no
`services:` block at all today, so it would owe a PostgreSQL service, a
container run able to reach it, and a second complete walk — register,
authenticated `/projects`, volume persistence — **forever**, on top of a
second roughly 300-crate `docker build`. The Image workflow's last eight
release runs took 6m20s to 8m00s of run wall-clock as a single job.

**Its own document names a trigger that has not fired.** `scaling.md` says a
second archive set or container tag *"is its own, separate proposal, not
implied by this one"*, and then says what would start it: *"an issue
describing your scale and timeline is welcome."* There is none.

**And it helps the wrong user**, which is the design objection rather than
the cost one. `scaling.md:5` frames the whole subject as *"moving from SQLite
to PostgreSQL"*, so the realistic PostgreSQL operator **already has data**,
and there is no converter. A tag shortens day one for someone who chose
PostgreSQL before having anything to lose, and does nothing for the operator
that document is actually about. **That is why `§5`'s fifth item is the
answer in the tag's place**: it does not make the right choice easier, it
makes the choice visible at the minute it is made.

**What asking the question got right.** P5's *What would earn it* in
`ROADMAP.md` names the sequence — the full integration suite on both
backends, then a documented and walked `cargo install` path, *"and only then
the question of a second archive set and container tag"* — and **both
prerequisites are closed and measured**, so asking was in sequence rather
than drift. The answer is still not yet.

---

## §7 — alternatives, named so they are not rediscovered

- **The version in the authenticated interface** (a settings-page line, or
  the shell footer). This is the most complete answer — it survives the log
  rotating and needs no shell access — and it is **not proposed here**: it
  is a screen change, so it owes i18n catalogue entries in every shipped
  language, an `external-design.md` amendment at the cut under `DEC-028`, and
  a decision about who may see it. Worth proposing on its own; not worth
  bundling into a release whose subject is the first ten minutes.
- **`clap`.** Rejected in `§4.2`. If a third argument is ever wanted the
  trade changes, and that is the round to revisit it in.
- **A `peisear version` subcommand** rather than a flag. Rejected: there are
  no subcommands, and inventing a verb space for one noun is more surface
  than `--version`, which is also what every reader will try first.
- **Runtime backend selection** — the only thing that would literally answer
  *select flexibly*. Rejected: it would trade away the compile-time typing
  and the `dialect` seam that `CON-005` and `PG-004` just finished proving,
  which is flexibility bought with the property this project spent six rounds
  establishing.
- **A converter, `peisear migrate`.** The thing that would actually answer
  the harm behind the owner's question, and **deliberately not proposed**:
  it is real work, and `scaling.md`'s own trigger for it is operator feedback
  this project has not received. Named here so it is not rediscovered.
  **`ROADMAP.md`'s *Server-migration support* is not it** — that entry is
  host-to-host with the SQLite file as the unit, a different move.
- **Doing nothing.** Defensible for `§5`'s items, which are improvements.
  **Not defensible for `§4`**: an instruction in the operations guide cannot
  be followed, which is a defect in the shipped product and the second of the
  two triggers that may earn a release number.

---

## §8 — what this RFC does not claim

- **It does not claim the guides are poor.** `§2` records what is good,
  measured, and the four defects are the remainder.
- **It does not grade `RFC 020`.** The wizard asking two questions where the
  RFC sketched five is implementation narrowing a design, not drift.
- **It does not settle how long a log line survives.** The startup line
  answers *"what is running"* for anyone who keeps logs; the authenticated
  surface in `§7` is the answer for everyone else, and it is a separate
  proposal on purpose.
- **It does not touch the PostgreSQL feature, the dialect seam, or any
  artefact set.** `§6` is a decision not to.
- **It does not assert anything about Docker's handling of relative bind
  mounts**, which was not measurable where this was written.

---

## §9 — the decision this document asks for

1. **Accept `NFR-REL-012`** as worded in `§3`, and `§10.67` with it.
2. **Accept the mechanism in `§4`** — log line first, two flags second, an
   unrecognised argument refused by name, nothing on `/health`, and `--help`
   pointing at `configuration.md` rather than restating it.
3. **Accept the five documentation repairs in `§5`**, the fifth of which is
   **new scope added after the row's re-authorization** and is therefore part
   of what accepting this RFC authorizes.
4. **Confirm `§6`** — no container tag, no archive set, no runtime
   selection — or overrule it, in which case `§6` becomes its own RFC rather
   than a paragraph in this one, because a fifth install path carries
   obligations this release is not scoped to take on.

On acceptance this file moves to `rfcs/accepted/`, which is release-cycle
entry criterion 1 for `0.73.0`; handoffs under
`rfcs/handoffs/071-the-instance-that-cannot-say-what-it-is/` are criterion 3
and follow.
