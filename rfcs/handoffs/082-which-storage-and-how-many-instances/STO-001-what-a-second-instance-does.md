# `STO-001` — What a second instance does

**Governing RFC**: [`rfcs/accepted/038-which-storage-and-how-many-instances.md`](../../accepted/038-which-storage-and-how-many-instances.md)
— `§5` is the ordering this unit sits at the front of, `§6` what to do with
an uncomfortable answer, `§8` the warning that the mechanism below is a
hypothesis.
**Series**: [`082`](README.md). `STO-002` depends on it.

## §1 — The question, in one sentence

**When two peisear processes run against one database, what gets done
twice?**

`background-jobs.md` answers only part of it today: duplicate snapshot rows,
*"the database grows faster than necessary"*, trend math unaffected. **It
does not mention notifications**, and that is the half with a person's inbox
behind it.

## §2 — What the code says, which is a hypothesis and not your answer

Read at source 2026-12-14 for `RFC 038 §1`:

- `jobs::spawn_all` (`crates/peisear-web/src/jobs.rs:71`) spawns **two**
  in-process loops per process — `dispatch_loop` and `snapshot_loop` — and
  the snapshot loop feeds the dispatcher over an in-process `mpsc` channel.
  **Each process runs its own pair.**
- `snapshot_loop` **captures once immediately at startup**
  (`jobs.rs:105`) before entering its tick loop, so two processes started
  against one database each perform a full capture at once — **you do not
  need to change the 6-hour `SNAPSHOT_INTERVAL` to make this happen.**
- It does not only write rows: it **detects edges** (`jobs.rs:238–266`),
  comparing the prior snapshot against freshly computed state, and submits
  burnout overload/stalled events as notification candidates.
- `notifications` has **no `UNIQUE` constraint**
  (`crates/peisear-storage/migrations/0010_notifications.sql`), so nothing
  in the schema collapses a duplicate row.

**So the architect's hypothesis is a read-then-write race**: if both
processes read the same prior row before either writes, both detect the same
edge and both notify. **It may also be that the second process reads the
first's fresh row and detects nothing.** Working rule 18 applies: measure it,
do not confirm it.

## §3 — What to produce

A table a reader can act on, for **two processes against one database**:

| Artefact | Duplicated? | Measured how |
|---|---|---|
| `metrics_snapshots` rows | | |
| `notifications` rows | | |
| Email, where SMTP is configured | | |

Plus, for each row, **the method and the number of trials** — this is a race,
so "did not happen once" is not "does not happen". If you see duplication in
3 of 10 starts, the table says 3 of 10.

**PostgreSQL is the backend to measure on**, because it is the one the
documentation points a multi-instance reader toward. Say so, and say whether
you also looked at the others.

## §4 — Method notes, not a method

Yours to design; these save you time:

- **The startup capture is your lever** (`§2`). Two processes started close
  together against one database is the shape, and no rebuild is needed.
- **You need a user in a state that produces an edge** — an overload or
  stalled streak crossing the threshold `detect_burnout_overload_edge` /
  `detect_burnout_stalled_edge` look for. Seed it, and say what you seeded.
- **For email, do not send to a real server.** A local capture (a throwaway
  SMTP sink on `127.0.0.1`) is enough to see *whether* two messages leave;
  nothing here needs a real mailbox. If you cannot stand one up cheaply,
  **measure the `notifications` rows and say email is unmeasured** — that is
  an honest table, and better than a guessed row.
- `DispatchContext` carries `Option<SmtpConfig>`; with no SMTP configured the
  email half is simply absent, which is itself worth one line in the table.

## §5 — Bounds

- **No code change at all.** Not a `UNIQUE` index, not a leader election, not
  a guard. If the answer is bad, `RFC 038 §6` sends it to the architect as a
  product finding — **that is the correct outcome, not a failure of this
  unit.**
- **No documentation change.** `STO-002` writes the sentence; this unit
  produces the fact.
- **No new CI job.**
- Do not fold `STO-002` or `STO-003` into this round, however obvious the
  wording looks once you have the answer.

---

## §6 — Round 2: measure the window, not the mail

**Round 1 is accepted.** The table is real, the seed was verified to produce
the edge before being raced, and **you found the mechanism this handoff's
`§2` failed to name** — the variance is not in edge detection, which both
processes always win, but in the dispatch cooldown's own check-then-act.
That is working rule 18 catching the architect in the round that introduced
it, and it is reported as a measurement rather than dressed up as the
hypothesis being right. Say so when you report round 2: that find is the
unit's best work, not a footnote.

**One question remains, and it decides a sentence `STO-002` will publish.**

### §6.1 — Why the fourth row is not "unmeasured" but "worse"

`process_event` **sends before it inserts**: the cooldown lookup is at
`crates/peisear-notify/src/dispatch.rs:140`, `send_via_channel` for every
channel — **email included** — runs at `:166`, and `notif_store::insert`
only at `:191`, after that loop finishes.

**So the row whose absence lets the second process notify is written after
the first process's email round trip completes.** Your trials had no SMTP
configured, so that gap was the two local statements you measured at 3.4 ms.
**With SMTP configured it contains a TLS handshake and an SMTP dialogue.**

**The architect's reading is therefore that your 9 of 10 is a floor, not a
ceiling.** That reading is a code read, which by rule 18 makes it a
hypothesis — **yours to measure, not to confirm.**

### §6.2 — What to measure, and the lever

**Does a configured-but-slow email channel widen the duplication window, and
what is the rate then?**

You do **not** need a trusted certificate or a real mail server. Point SMTP
at a listener that accepts the TCP connection and never completes the
handshake — the send fails after its own timeout, is logged and skipped
(`dispatch.rs:167-186` treats both `Skipped` and `Err` as "carry on"), and
the insert happens after it either way. **That measures the window rather
than the mail**, which is the thing in question.

- Report the rate over at least as many trials as round 1 (10), and say what
  the listener did and what timeout you observed.
- **If the rate does not move, say so plainly.** That falsifies the
  architect's reading, and a falsified architect's reading is a good
  outcome, reported in those words.
- If you cannot make a hanging listener behave predictably, **say that and
  stop** — do not substitute a real server, and do not touch this machine's
  trust store for any reason.

### §6.3 — Still bounded

Unchanged from `§5`: **no code change, no documentation change, no new CI
job, and `STO-002`/`STO-003` stay out of this round.** The dispatch
ordering in `§6.1` is a fact about today's code, **not an invitation to
reorder it** — if it should change, that is the architect's to decide on
`RFC 038 §6`, after this series.
