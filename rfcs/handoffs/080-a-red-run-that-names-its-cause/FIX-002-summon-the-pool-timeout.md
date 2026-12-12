# `FIX-002` — Summon the pool timeout, or say you could not

**Governing RFC**: [`rfcs/accepted/036-a-red-run-that-names-its-cause.md`](../../accepted/036-a-red-run-that-names-its-cause.md)
— `§4` is the rule this unit exists to satisfy.
**Series**: [`080`](README.md). **Depends on `FIX-001`**, whose message is
the instrument this unit reads.

## §1 — The one observation there is

CI run `48912503405`, attempt 1, job `peisear-web / sprint_plan`: three tests
panicked at `crates/peisear-web/tests/common/server.rs:96` —
*"connect test pool at /tmp/peisear-web-it-…: pool timed out while waiting
for an open connection"* — `30 passed; 3 failed` in 89.76s. The commit's diff
was one boolean in a renderer. Re-running that job alone was green.

**That job runs `--test-threads=1`** (`.github/workflows/test.yml:1020`). So
whatever this is, **it is not test parallelism**, and a unit that starts by
reducing concurrency is measuring the wrong thing.

## §1a — Amendment, 2026-12-12: the ground moved under this unit

**`FIX-001` landed at `111ac5c` and changed the number this failure is about.**
The fixture no longer uses production's **5-second** acquire timeout; it uses
sqlx's own **30-second** default, with its reason written beside it. That
unit was right to make the change and right to refuse to call it a fix, and
this amendment is the architect's, not a fault of theirs — **but it has a
consequence this unit must not walk into.**

1. **The configuration that produced the only observation there is no longer
   exists in the tree.** Reproduce against the recorded condition — a
   **5-second** acquire timeout — because that is what run `48912503405`
   actually ran under. Plant it by file copy, as a condition, and restore.
2. **Then measure the current configuration separately.** Whether a
   30-second acquire timeout still admits the failure is a different question
   with a different answer, and both answers are useful.
3. **A green CI run after `111ac5c` is not evidence about the old
   configuration**, and this unit's report must not offer one as if it were.
   If the flake never recurs from here, we will not know from that fact alone
   whether it was understood or merely made less likely — and `0.80.0`'s
   changelog will have to say so in those words.

## §2 — The two leads, and what they are not

Both are from the RFC's `§1`, and the RFC calls them leads deliberately:

- **The fixture ran on a 5-second acquire timeout** (production's SQLite
  value), six times tighter than the PostgreSQL branch's default.
- **The database lives under `/tmp`**, and the fixture's own comment already
  names a full `/tmp` as a failure mode it cannot distinguish.

**Neither has been measured to produce the failure.** If your work shows
either one is not the cause, that is a finding worth the round on its own.

## §3 — What this unit must produce

**One of these two, and either is a complete unit:**

**(a) A reproduction.** A way to make the failure happen on demand — a
harness that fails deterministically, a planted condition that produces the
same panic, or a documented environment in which it occurs **at a measured
rate** (say how many runs out of how many, not "sometimes"). With a
reproduction in hand, state the mechanism in one paragraph, and **stop
there**: whether to change a number is the next unit's question, not this
one's.

**(b) An honest negative.** What you tried, what each attempt measured, and
what remains untried. **A harness that printed nothing is not a negative
result** (series `079` working rule 10) — a negative is a run that executed
the thing and observed it not failing, with the count.

**What will not be accepted**: a changed pool value and a green CI run
offered as evidence. A flake is green most of the time by definition, and
`RFC 036 §4` is explicit.

## §4 — Where to look first, in this order

1. **Read `FIX-001`'s new message on a real failure if one occurs** — the
   first instrument this project has for telling these cases apart.
2. **Free space on the runner's `/tmp` during a full CI job.** GitHub's
   runners are not generous, ~34 integration files each create a temp
   database, and several jobs' artefacts share the disk. Measure it; do not
   assume it.
3. **Connect latency under IO load.** The failure is at connect, not at
   query. A SQLite connect runs this project's own `PRAGMA` set
   (`pool.rs`'s `opts`) — time it on a loaded machine.
4. **Whether anything leaks connections across tests.** `TestDatabase`'s
   `Drop` being fire-and-forget is already a known rough edge in
   `ROADMAP.md`'s *Unscheduled work*; it is listed for PostgreSQL/MariaDB,
   and whether it has a SQLite analogue here is worth one measurement.

**All four are starting points. The unit is the measurement, not the list.**

## §5 — Bounds

- **Change nothing in production** (`RFC 036 §7`). If you find a production
  defect, report it; do not fix it here.
- **No new CI job, no new workflow.**
- **No retry, no quarantine, no `#[ignore]`.**
- Do not assume this and `smoke.rs`'s flake share a cause; `FIX-003` is a
  separate unit for that reason.
