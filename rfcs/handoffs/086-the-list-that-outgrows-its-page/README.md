# Series 086 — The list that outgrows its page

**Series `086` is closed, 2026-12-21. Five units, five accepted first round** — `BND-001` in two rounds, the other four in one. **Nothing here is open and no further round is coming** — do not start work in this series again without a new handoff.

**What it delivered**: the first measurement this project has of its own list reads — **13 routes measured, 12 of them unchanged — 11 growing in bytes with no cap, 1 growing only in time**, one of them a 21 MB response and one a scan-cost surface whose bytes stay flat while its wall time grows fiftyfold — and **two riders that repaired a search which told every user with more than 200 matches that there were no more**. Plus a refusal reordered so a read-only member is refused rather than advised, and a test whose name claimed a property the product cannot guarantee.

**The habit that earned five first-round acceptances**: *the deliverable is the stated population, not the absence of hits* — and twice a unit **completed an instruction rather than following it literally** (`SRC-002` found a fourth place a `MessageKey` was needed; `CLR-001` measured five handlers the architect had only asserted). **`CLR-002` went one further and changed its own gate method after reading a correction the architect had made about his**: it waited on its full-suite run synchronously inside its own session rather than leaving a background task to a session boundary. **That is the series' best moment.**

**`CLR-001` was accepted first round and it turned one of the architect's assertions into a measurement.** The handoff said the other five `can_write()` handlers *"are already in this order"* — which came from a regex — and told the unit to report any that were not. **It read all five and stated each one's order**, so that sentence is now true because someone checked. **Do that with `CLR-002`'s population too**: it is told to search the whole tree for the old test name, and the deliverable is the stated population, not the absence of hits.

**Two rounds running, the baseline was taken with `git worktree add` plus a file copy, and both units committed their own work.** `CLR-001` also found the architect's own uncommitted edit to this file in the shared tree, left it alone, and said so — **correct**: silently committing someone else's dirty state is how a review loses track of who changed what.

**`SRC-002` was accepted first round, and it fixed both of the previous round's process notes without being told twice**: it committed its own work, and it took its *failing-first* baseline with `git worktree add` plus a **file copy** rather than by stashing another unit's state. **It also completed an instruction instead of following it literally** — the architect named three places a `MessageKey` must be added and there are four; the fourth, `tests/common/fixture_locale.rs`, would have stopped compiling. **And it improved on what was asked**: told *"one test"*, it amended the test that asserted the corner and added one assertion each to the two tests that already page a list to its true end, rather than seeding a fourth fixture for one assertion. **Say so in the report when you do that** — this one did, rather than leaving it in the diff.

**`BND-001` closed in two rounds, and its second round corrected the architect twice** — `handlers/projects.rs:48` is `new_page`'s route, not rung E's, and it proved that with a rendered control rather than an argument; and `/me` is a `308` to `/today`, so the page the architect named does not exist. **Eleven surfaces are now measured and every one is linear with no cap**, one of them a 21 MB response and one a scan-cost surface whose wall time grows 50× while its bytes stay flat. **That distinction is the unit's own and it is the most useful thing in either round.**

**`SRC-001` is accepted and its fix is committed.** Search pages in SQL now, and the type-ahead and both `FR-SCH-002` access-scoping tests pass unchanged. **One corner it leaves, and the architect is routing it to the owner rather than folding it in**: at the last navigable page with more than 10,000 matches, `has_more` draws a `Next →` whose target clamps back to the same page. The unit's own two assertions prove it — `contains("Next →")` and `assert_eq!(page_201_body, page_200_body)` — which is why no new measurement was needed. **`has_more` is not a statement about rows; it is the thing that draws a control**, and that is the lesson to carry into `CLR-001`: ask what the reader sees, not what the value means.

**What this series is for**: this project has 23 unbounded list reads and has
measured **nothing** about any of them — no row count, no rendered page, no
timing. The architect's first answer was to add a `LIMIT` to the one read he
happened to notice. **That answer named the wrong read and would have
silently hidden a user's own content.** This series measures first.

**Previously:** series `080` through `085` are all closed. Series `085`'s
four units were each accepted first round, and the habit that did it was
**finding what the project already says about a claim before judging the
claim** — `CLM-004` answered its own question that way, and `CLM-003`'s eight
repaired figures all reproduced at source because each was re-measured rather
than carried. The two units deferred out of `0.80.0` (`PIN-001`, `FIX-004`
round 3) are **do-not-start** until a new handoff says otherwise.

**Governing RFC**, accepted by the owner 2026-12-20, *"Accepted."*, proposed
the same day and unamended:

- [`rfcs/accepted/042-the-list-that-outgrows-its-page.md`](../../accepted/042-the-list-that-outgrows-its-page.md)
  — `§1` what was measured, `§2` the rule, `§3` the five things the owner's
  verification reversed (**all five the architect's own**), `§4` the
  measurement and its instrument, `§5` the two corrections, `§6` the proof
  required, `§7` the refusals, `§8` the bounds.

**Release**: `0.82.0`'s first and only leg. **Nothing here is urgent** —
`§8` says so plainly, and if the owner schedules a product subject ahead of
this leg, this series waits rather than racing it.

**The rule every unit here applies**, from `§2`:

> A list a user can grow is paginated or rendered whole — and it is **never
> silently cut**. Which one a surface is, is decided once, where decisions
> are recorded.

**It was applied to the architect first, and it cost him five answers.** The
scope he brought the owner proposed a declaration in a specification (a claim
nobody reads, one day after deleting fifty), five-year projections presented
as measurements, a ranking he had invented, a design decision handed to a
unit, and work in a file that is his and not yours. **All five were reversed
before this handoff was written** — `§3` is the table. **If a unit here finds
that something this series asks for is wrong, say so**; that is the sixth
instance of the same service, not a contradiction of the RFC.

| Unit | What it does | Depends on | State |
|---|---|---|---|
| [`BND-001`](BND-001-the-reads-nobody-has-measured.md) | Classify all **36** `fetch_all` reads by what grows them, then **measure** a seeded ladder — 100 / 1,000 / 10,000 rows — by **rendering** the user-grown surfaces, and report whether any is already past `NFR-PERF-001`'s declared 5–30-user scale. **No code changes, no specification edits, no `LIMIT`** | — | **Accepted, closed in two rounds** — 13 routes measured plus a control, `GET /settings` at **21.2 MB** / 10,000 rows, `/today` flat in bytes and 50× in time; corrected the architect twice. **The architect's own count of these routes was wrong in four places and is corrected at the `0.82.0` cut**, where he also found the numbers had been published nowhere and appended them to `RFC 042` |
| [`SRC-001`](SRC-001-the-next-link-that-lies.md) | **The rider.** Page search in SQL so the handler asks for the page it renders plus one sentinel, instead of asking for `page × 50 + 1` rows and having storage silently clamp it to 200. **Measure `peisear-storage`'s reverse dependencies before changing the signature** — it is a published crate — and **stop and report** if any dependent outside this workspace exists | — | **Accepted** — paged in SQL, 13 search tests green including all four type-ahead/scoping tests; one `MAX_PAGE` corner routed to the owner |
| [`SRC-002`](SRC-002-the-last-page-says-so.md) | **The second rider.** One new message at the last navigable page when more matches exist, replacing a `Next →` whose target clamps back to the same page. One `MessageKey`, one handler flag, one component branch, and **the `SRC-001` test that asserts the corner is amended** | `SRC-001`, met | **Accepted first round** `f106342` — and it found a fourth place the key was needed, which the handoff had not named |
| [`CLR-001`](CLR-001-the-refusal-in-the-wrong-order.md) | `sprints::assign_issue`: authorize before validating resource state, so a read-only member gets `Forbidden` rather than advice for something they also may not do. One block move, one new test | `BND-001` | **Accepted first round** `ce822b2` — CI 56/56 at the job level; and it measured the five sibling handlers the handoff had only asserted |
| [`CLR-002`](CLR-002-two-sessions-the-product-cannot-guarantee.md) | `smoke.rs`'s test name **and** doc comment, which claim two distinguishable sessions the product cannot guarantee inside one second | `CLR-001` | **Accepted first round** `360d371` — CI 56/56 at the job level; three remaining mentions of the old name, each correctly left alone, and the stale `ROADMAP.md` clause flagged rather than edited |

## What this series must not do

- **No pagination is implemented here.** Not for comments, not for issues,
  not behind a feature flag. If the ladder shows a surface past the declared
  scale, that is a product row for the owner — with an interface designed for
  it — and this series reports it rather than building it.
- **No `LIMIT` is added to any query.** The rule exists to refuse exactly
  that, because a bare `LIMIT` hides a user's own content with no way for
  them to tell.
- **No specification is amended.** If the measurement shows something a user
  should be told, the architect proposes that amendment afterwards.
- **Nothing in `ROADMAP.md`, `rfcs/`, `CHANGELOG.md` or `Cargo.toml` is
  touched.** The stray bold markers in `ROADMAP.md` are the architect's; the
  version is the architect's; `.github/SECURITY.md` is the **owner's**.
- **No check is added**, and no scan is extended.

## The one habit this series needs most

**Render it. Do not reason about it from the query.** Every figure in
`BND-001` must come from a command that was run and can be run again, named
in the report. A rung that was not run is reported as **not run** — this
project's most repeated failure is a partial measurement written up as a
total, and the ladder is exactly the shape that invites it.

And when a number decides something, **measure it twice**. `BND-001`'s whole
output is numbers that decide whether `0.82.0` has a product subject.

## Reporting

One package per unit, its own directory, `README.md` as the entry point:

```
.git-exclude/review-request/<UNIT>-<slug>/README.md
```

`BND-001`'s package carries its **seeding script** as well, so every rung can
be reproduced by the architect without rebuilding it.
