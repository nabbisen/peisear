# `STO-002` — One owning page

**Governing RFC**: [`rfcs/accepted/038-which-storage-and-how-many-instances.md`](../../accepted/038-which-storage-and-how-many-instances.md)
— **`§4` is this unit**, `§5` is why it comes second, `§7` bounds it.
**Series**: [`082`](README.md). **Depends on `STO-001`.** `STO-003` depends
on this.

## §1 — The loop to close

- `docs/operations/scaling.md`, *"When SQLite isn't enough"*: its **first**
  headline sign is *"Multiple peisear instances would be useful (HA
  deployment, blue/green upgrades), but they can't share a SQLite file
  reliably"* — followed by *"**This is the PostgreSQL line.**"*
- `docs/operations/background-jobs.md`, *"Multiple peisear instances"*:
  *"Today peisear is a single-process deployment … each instance will run its
  own snapshot loop independently … The intended deployment is one process
  per database file; **PostgreSQL multi-instance is a
  [scaling](scaling.md) topic**."*

**A reader who asks "can I run two?" is sent from the page that raised the
idea to the page that defers it, and back.** Neither answers.

## §2 — The decision you are implementing

**Exactly one page owns the answer, and every other page links to it.**

Which page is yours to choose — **say why in the report.** The architect's
instinct is `background-jobs.md`, because the behaviour is the background
loops' and the detail belongs beside them; the argument for `scaling.md` is
that the reader arrives there first. **Either is defensible; two owners is
not**, and a third page repeating a summary is two owners wearing a hat.

## §3 — What the answer must contain

Written from `STO-001`'s measurement, not from the code and not from this
handoff:

1. **Whether running more than one instance against one database is
   supported**, in those words, so a reader does not have to infer it.
2. **What is duplicated**, per `STO-001`'s table, with the honest
   qualification that a race measured 3 times in 10 is stated as 3 in 10.
3. **What a reader who wants HA or blue/green should do instead, today.**
   This is the sentence that makes the page useful rather than merely
   accurate — and if the honest answer is "run one process and accept the
   restart window", say that plainly.
4. **The page's existing reassurance is false and must go.**
   `background-jobs.md` today tells the reader that duplicate snapshot rows
   are harmless — *"Median-based trend math handles this fine (it just means
   `n` is bigger)."* **Measured in `STO-001` and verified at review, that is
   not true of the burnout streak detector.**
   `consecutive_overload_days` (`crates/peisear-storage/src/user_burnout.rs:96-111`)
   counts a **run of rows**, newest-first — not elapsed days — and
   `OVERLOAD_STREAK_WATCH = 8` is documented as *"At the default 6-hour
   snapshot interval, 8 ≈ 2 days"* (`peisear-core/src/lib.rs:1770`) because
   the tick writes four rows a day. **Two instances write eight, so the
   watch threshold arrives in about one day instead of two** — a user is
   told they are in a sustained overload streak at half the intended dwell
   time. `STREAK_WINDOW_DAYS = 14` does not save it: a time window with
   twice the rows inside it. **This is a threshold moving, not `n` getting
   bigger**, and it happens in the one subsystem this product exists to be
   gentle in. Correct the sentence; do not soften it.
5. **The rate's scope is simultaneous starts with in-app delivery only.**
   `STO-001` round 1's 9-of-10 was measured with **no SMTP configured**, and
   **that qualifier is load-bearing** — round 2 found that the
   email-configured case cannot be characterised from the same number, and
   **a separate finding from it is open with the architect**. So: publish
   the 9-of-10 **with its qualifier**, say which deployment it describes —
   two processes started together, which is exactly what an orchestrator
   does — and **describe nothing about email delivery under two instances.**
   Two processes started hours apart tick hours apart forever after, and the
   24-hour cooldown then suppresses the second cleanly; that is worth a
   sentence, because it is the difference between a deployment and an
   accident.
6. **Nothing about SQLite versus PostgreSQL that `STO-001` did not
   measure.** If two instances duplicate notifications on PostgreSQL, that is
   not a PostgreSQL fault and the page must not read as though it were.

**And `scaling.md`'s own first bullet must stop promising what the owning
page then withholds.** It may still say a SQLite file cannot be shared — that
is true — but it may not present multiple instances as the reason to adopt
PostgreSQL if `STO-001` says the deployment is not supported. **Rewriting
that bullet is in scope; rewriting the rest of `scaling.md` is not.**

## §4 — Proof

1. **Every claim traceable to `STO-001`'s table.** Quote the number, not an
   adjective.
2. **`mdbook build docs/` exit 0**, and the book's link checking green — a
   new anchor and a changed heading are how a cross-page link rots.
3. **Walk the reader's path**: from `scaling.md`'s bullet to the answer in
   one hop, and from `background-jobs.md` to the same place. Say in the
   report which hops you walked **in the rendered book**, not in the
   markdown — this project has published a torn table for three releases
   because a check read the source and nobody opened the page.
4. `cargo test -p peisear-web --lib` — documentation scans live there.

## §5 — Bounds

- **No code change.** None at all.
- **No `README.md` change** — `STO-003`.
- **Do not rewrite `scaling.md`'s or `install.md`'s substance** beyond `§3`'s
  last paragraph.
- **No new requirement.** If the measurement deserves one, that is the
  architect's call on `RFC 038 §6`.

---

## §6 — Round 2: close the contradiction this unit exposed

**Round 1 is accepted.** The owning section meets all six requirements, the
numbers carry their qualifiers, the email finding is named without its
mechanism, and **the argument for choosing `background-jobs.md` is better
than the architect's instinct was** — the answer needs vocabulary
`scaling.md` does not have. Reporting the `docs_scan` false positive instead
of quietly rewording around it is the habit this project keeps asking for.

**You were right to leave `§6`'s findings alone** — the handoff licensed
*"that bullet"*, singular and named. **Widening the bound is the architect's,
and this is it.** Three edits, and nothing else:

### §6.1 — `background-jobs.md` contradicts itself now

The new section cites the dispatcher as live. Two headings later:

- **`## What runs` opens *"One tokio task: `snapshot_loop`."*** `spawn_all`
  spawns **two** — `dispatch_loop` and `snapshot_loop`. **One accurate
  sentence naming both** is the whole fix here.
- **`## Future jobs` lists *"Notification dispatch … Ships with the planned
  notification surface work; see ROADMAP."*** It shipped. **Delete the
  bullet.** The cleanup bullet beside it is still genuinely future and stays.

**Do not rewrite `What runs` beyond naming the second loop.** Describing the
dispatcher properly — channels, preferences, the cooldown — is a page subject
of its own, and it is going to *Unscheduled work*, not into this leg.

### §6.2 — `scaling.md` invites it twice, not once

You named *"For multiple peisear processes against the same data: that needs
the PostgreSQL story above."* **The sentence above it does the same thing**:
a reverse proxy handles *"request distribution **if you do scale to multiple
peisear processes**"*. **Both go**, redirected the same way you redirected the
headline bullet. The proxy's real jobs — TLS, HTTP/2 — stay.

### §6.3 — Bounds

Unchanged: **no code change, no `README.md` change** (`STO-003`'s), no new
requirement, **nothing about the email finding** beyond the one sentence
already in the page. `install.md` still stays shut.

**Proof:** `mdbook build docs/` with its real exit code, both hops walked in
the rendered book again (the anchors move when headings do), and
`cargo test -p peisear-web --lib`. Say whether the `docs_scan` rule that
caught your first draft stayed quiet this time.

---

## §7 — Round 3: the last one, and the answer to your question

**Round 2 is accepted** — three hunks, nothing else, both hops re-walked in
the rendered book, `docs_scan` quiet. **And you asked the right question
instead of either widening or staying silent.**

**The answer: the lead paragraph was missed, not routed to *Unscheduled
work*.** The architect named three spots after reading two sections and never
swept the file. You found it by reading the page the way a reader does —
from the top.

**So the sweep was done before writing this**, across all of `docs/` with the
specification history excluded:

- **`background-jobs.md:3-8` is the only remaining false claim in the
  published documentation.**
- `workspace-layout.md:57`, `crate-boundaries.md:114` and
  `external-design.md:308` all describe the dispatch pipeline in the
  **present tense** and need nothing.

**That is why this is round 3 and not rounds 3, 4 and 5.**

### §7.1 — The lead paragraph

*"peisear runs a small background tokio task … Today this task is the
snapshot writer … Future tasks (optional cleanup, notification dispatch) will
live as siblings in `peisear-web::jobs`."*

Two tasks, and one of the two "future" examples shipped. **Same fix as
`What runs` got, same bound**: name both, keep it short, do not describe the
dispatcher's behaviour here. The cleanup example is still genuinely future
and stays.

### §7.2 — `### Disabling the task`, which is the architect's addition

That section tells an operator who wants to run *"without the background
job"* to comment out `jobs::spawn_all` and rebuild. **That line now stops two
loops.** Someone following it to stop snapshot rows also stops
**notification dispatch**, and nothing on the page says so.

**One sentence**, stating that commenting out `spawn_all` disables both and
that notifications stop with it. Not a redesign of the disabling story —
there is still no flag, and inventing one is not this unit's business.

### §7.3 — Bounds, last time

**No code change, no `README.md` change** (`STO-003`'s, and it is next), no
new requirement, **nothing about the email finding**. `install.md` stays
shut. Proof as before: real exit codes, the rendered page rather than the
markdown, and whether `docs_scan` stayed quiet.

**When round 3 is accepted this unit is closed and `STO-003` is open.**
