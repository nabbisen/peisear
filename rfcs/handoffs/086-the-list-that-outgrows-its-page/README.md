# Series 086 — The list that outgrows its page

**`BND-001` is in its second round — read its own file's *Round 2* section and do only what it lists.** The first package is accepted except for one claim: four of the six reads it reported as having no route have routes, and `GET /me` — which renders two account-lifetime aggregates — was never laddered. **Its search finding is real and confirmed at source**, with one correction that makes it worse, and **the fix is not this series' work.**

**`SRC-001` is open now and does not wait for `BND-001`** — a **rider the owner authorized 2026-12-20** on `BND-001`'s finding: search's *Next* link stops at 200 results and reports that nothing more exists. **It is the only code change in this series**, and `RFC 042 §2`'s *never silently cut* is exactly what it repairs.

**After `BND-001` closes:** The governing RFC was **accepted by the owner
2026-12-20**, *"Accepted."*, unamended. `BND-001` is open; `CLR-001` and
`CLR-002` follow it in order. **Nothing in `crates/` changes in `BND-001` at
all** — it is a measurement unit, and its deliverable is numbers.

**This series could not exist until the RFC was accepted, and a check
enforced that.** The architect created this directory early and
`entry_criterion_scan` failed on him: entry criterion 1, the owner's rule of
2026-11-26, says a series directory may not exist until its `README.md` names
an RFC under `rfcs/accepted/`. **The rule used to be met by hand by the
architect, who is the same person it constrains**; it is read by a check now,
and the check caught him. Mentioning it here because the same discipline
applies to you: **the gate is the authority, not the person who wrote the
handoff.**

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
| [`BND-001`](BND-001-the-reads-nobody-has-measured.md) | Classify all **36** `fetch_all` reads by what grows them, then **measure** a seeded ladder — 100 / 1,000 / 10,000 rows — by **rendering** the user-grown surfaces, and report whether any is already past `NFR-PERF-001`'s declared 5–30-user scale. **No code changes, no specification edits, no `LIMIT`** | — | **Second round, 2026-12-20** — Part A, the B.A–B.I rungs, the search ladder and the gates are **accepted and must not be redone**; the round is bounded to the four reads whose routes it missed and the `/me`, `/settings`, `/teams` rungs |
| [`SRC-001`](SRC-001-the-next-link-that-lies.md) | **The rider.** Page search in SQL so the handler asks for the page it renders plus one sentinel, instead of asking for `page × 50 + 1` rows and having storage silently clamp it to 200. **Measure `peisear-storage`'s reverse dependencies before changing the signature** — it is a published crate — and **stop and report** if any dependent outside this workspace exists | — | **Open — authorized rider, 2026-12-20** |
| [`CLR-001`](CLR-001-the-refusal-in-the-wrong-order.md) | `sprints::assign_issue`: authorize before validating resource state, so a read-only member gets `Forbidden` rather than advice for something they also may not do. One block move, one new test | `BND-001` | **Not started** |
| [`CLR-002`](CLR-002-two-sessions-the-product-cannot-guarantee.md) | `smoke.rs`'s test name **and** doc comment, which claim two distinguishable sessions the product cannot guarantee inside one second | `CLR-001` | **Not started** |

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
