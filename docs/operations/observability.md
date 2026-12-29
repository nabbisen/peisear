# Observability

What to scrape, what to alert on, what's worth a dashboard tile.
peisear is small and the answer is "less than you might expect".

## Logging

peisear uses the [`tracing`](https://docs.rs/tracing) ecosystem,
formatted via `tracing-subscriber` with the `fmt` layer. The
log goes to **stdout**, with **ANSI colour when stdout is a
terminal and plain text when it is not** — a file, a pipe, a
journal, a log collector. That is what makes an exact search
work on a captured log, such as `grep "version=0.74.0"` for
the release an instance is running, which
[the upgrade runbook](upgrade-runbook.md) asks you to do.
Startup failures and the first-run notice are separate, and go
to **stderr**. For production, the recommended setup is to let
your supervisor (`systemd`, container runtime, etc.) capture
stdout / stderr as the log stream.

*Before `0.74.0` the colour was unconditional, so a captured
log carried escape sequences and `version=<v>` was not a
contiguous string in it; this page described the behaviour as
conditional on `stderr` before either half of that was true.*

### Levels

- **`info`** — startup, listening, shutdown, snapshot loop start /
  stop. Quiet in normal operation, **with one exception worth knowing
  about**: from 0.78.0, each request that gives up waiting for a
  database lock logs one `info` line,
  `contention: lock/busy timeout exhausted` (or the same with
  `(api)` on `/api/*`), carrying the driver's own error in an
  `error=` field. It is `info` and not `error` on purpose — see
  *HTTP error rate* below — so under heavy concurrent write load
  this level stops being quiet, and the volume of that one line is
  itself the signal.
- **`debug`** — per-tick snapshot pass summaries, request lines.
  Verbose.
- **`error`** — actual problems: per-row snapshot failures, request
  errors, database failures. Should be near-zero in normal
  operation.

The default filter (`info,sqlx=warn,hyper=warn,tower_http=info`)
hides `sqlx`'s and `hyper`'s noisier-than-helpful info-level
chatter while keeping our own at info. Override with
`RUST_LOG=...` if you want a different mix:

```bash
RUST_LOG=info,peisear_web=debug ./peisear   # see snapshot tick summaries
RUST_LOG=warn ./peisear                       # near-silent
RUST_LOG=debug ./peisear                      # everything (loud)
```

### Structured fields

Errors include structured key=value fields for the relevant
context. Example:

```
ERROR peisear_web::jobs: snapshot_loop: capture_one failed
  error=database is locked
  project_id=8a3f...
```

A log shipper that understands structured logs (Loki, Vector,
Filebeat, etc.) can index on those fields. The plain-text
formatter is the default; if you want JSON output for machine
ingestion, the `fmt` layer takes a `.json()` chainable —
that's a code change today, but a small one if your environment
needs it.

## Health checks

`GET /health` returns `200 ok` with no authentication —
[`deployment.md`](deployment.md), [`first-run.md`](../getting-started/first-run.md)
and `external-design.md`'s route table all describe the same endpoint
the same way: use it for load-balancer health checks, Kubernetes
liveness/readiness probes, and uptime monitoring.

- **Liveness and readiness**: `/health`. peisear's startup is "open
  the database, run migrations, listen"; a failed pool open or a
  failed migration exits the process before it ever answers, so
  there is no separate readiness state for the endpoint to
  distinguish from liveness.
- **Database health**: covered by the same probe — peisear opens a
  connection pool to the database at startup and exits before
  listening if that fails, on any of the three backends.

`/health` deliberately carries no version and nothing else: an
unauthenticated endpoint that told a stranger which release an
instance was running would tell them which advisories to try
(`requirements.md:4793`, `RFC 026 §4.3`). The operator who needs the
version has the log line (`grep "version=..."`, see *Logging* above)
or the binary itself.

## Alerting

The signals worth alerting on, in rough priority order:

### 1. Process not running

Standard service-level alert from your supervisor. systemd
restarts the process on crash; if it fails to start (most likely
because of a migration error after an upgrade), you want to know.

### 2. No successful snapshot tick in 24 hours

The snapshot loop is the easiest thing to silently miss. If the
tokio task panicked or got stuck, requests still serve, but trend
chips quietly turn into `Unavailable`. The signal is the absence
of `snapshot pass complete` log lines (debug-level) or the
absence of new `metrics_snapshots` rows.

A SQL-based check (run from monitoring):

```sql
SELECT (julianday('now') -
        julianday(MAX(captured_at))) * 24 AS hours_since_last_snapshot
  FROM metrics_snapshots;
```

Alert if `hours_since_last_snapshot > 24` and there are projects
with issues to snapshot. `julianday()` is SQLite's own date
arithmetic; against PostgreSQL or MariaDB, express the same check
with that backend's own interval or date-diff function against the
same `metrics_snapshots.captured_at` column.

### 3. Repeated `ERROR` in logs

Per-row snapshot failures are tolerated by the loop, but a sudden
spike in `ERROR` lines is operational signal. A simple
log-shipper rule like "more than 10 errors in 5 minutes" is a
fine starting point.

### 4. HTTP error rate

Standard reverse-proxy / load-balancer metric. peisear returns
4xx for unauth / not-found and 5xx for server errors.

**Split 500 from 503 before you alert on this.** From 0.78.0 the two
mean different things, and alerting on "5xx" alone pages you for the
one that is working as designed:

| Status | Means | Alert on it? |
|---|---|---|
| `500` | Something failed and peisear does not know what. | **Yes.** Should be near-zero. |
| `503` + `Retry-After: 2` | Contention — a request waited out the 5-second lock/busy timeout and gave up without completing. Nothing failed; retrying is correct. | **Not per-event.** Alert on a sustained *rate*. |

A `503` is not an error in the sense this page means elsewhere: the
database was healthy, the request was valid, and two writers wanted the
same rows. peisear answers it deliberately rather than returning an
opaque `500`, and the matching `info` log line is the same event seen
from the other side. **A handful under a burst is normal.** A `503`
rate that stays elevated is the signal, and what it is telling you is
that write concurrency has outgrown the backend — which is the question
[scaling.md](scaling.md) exists to answer, not an incident to
investigate.

**One asymmetry to be aware of**, because it means the same underlying
condition appears at two levels. Only *request* paths classify
contention. The background snapshot tick does not: a tick that loses a
lock still logs at `error` as
`snapshot_loop: capture_one failed error=database is locked`, the
example under *Structured fields* above. That is deliberate — there is
no caller to answer and the next tick retries anyway — but it does mean
a locked database can show up as `error` from the job and `info` from
requests in the same minute.

## Metrics

peisear does not export Prometheus / OpenTelemetry metrics today.
This is on the [scaling](scaling.md) discussion's roadmap; if
you need it now, a small middleware in `peisear-web::app`
exposing request counters / histograms is a contained addition.

The data points worth exposing eventually:

- HTTP request rate, latency, status-code distribution
- Snapshot tick duration and per-pass row counts
- Database query latency (sqlx instrumentation)
- WIP / capacity violations (already a per-user signal in
  `<HealthStrip>` but a Prometheus-reachable count is friendly
  to fleet-wide rollups)

## What to look at when debugging

A non-exhaustive checklist for "something feels wrong":

| Symptom | First thing to check |
|---|---|
| Trend chip stuck on `Unavailable` for a project that's been around for weeks | `SELECT COUNT(*) FROM metrics_snapshots WHERE project_id = ?` — if zero, the snapshot job hasn't run for this project. Check log for `snapshot_loop started`. |
| `/me` Sustainability panel never appears | The user must have at least one in-flight assigned issue *and* either an over-capacity streak or a stalled-issue streak. If neither, the panel is intentionally hidden. |
| Pace chip missing from `/me` | The user has no recently-done estimated issues, or the average days-per-point is below the display threshold (~0.05). See the comment in `peisear-web::components::me::format_skew`. |
| Long-stale count differs from intuition | Issues created with `status='in_progress'` directly have no `status_changed` event, so the long-stale clock falls back to `updated_at`. This is by design; see 0.8.0 CHANGELOG. |
| Snapshot rows growing faster than expected | Multiple peisear instances against the same database, perhaps. See [background-jobs.md](background-jobs.md). |
| A user's burnout panel mentions a streak after they've been on holiday | The over-capacity streak counts consecutive snapshots. If the user was over capacity right before the break and the next snapshot finds them still over (the holiday didn't *complete* anything), the streak persists. The intent is that the streak prompts reflection, not that it resets on calendar boundaries. |

## See also

- [background-jobs.md](background-jobs.md) — what the snapshot
  loop does, what it costs, when to expect log lines
- [data-retention.md](data-retention.md) — sizing and growth of
  the append-only tables
- [upgrade-runbook.md](upgrade-runbook.md) — what a startup log
  looks like during a migration
- [scaling.md](scaling.md) — when SQLite stops being enough
