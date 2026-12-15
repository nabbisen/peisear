# Series 083 — The row before the send

**Governing RFC**, accepted by the owner 2026-12-15 via a direct instruction
to dev-team to follow the architect's decision request:

- [`rfcs/accepted/039-the-row-before-the-send.md`](../../accepted/039-the-row-before-the-send.md)
  — `§3` the ordering decision, `§4` the bounded timeout, `§5` the proof
  required, `§6` the refusals.

**Release**: `0.81.0`'s second leg, independent of series `082`'s first.

**One unit, and it is closed**: `RFC 039` and this series were drafted and
implemented together, in one pass, per the owner's own instruction — not
relayed from the architect to dev-team as a separate handoff step the way
every other series in this repository has been. The RFC's content is the
architect's own reasoning from
`.git-exclude/tasks/architect/024-a-send-that-never-returns.md`
(particularly its `§6` re-read, which withdrew the file's own first
recommendation after being checked against the owner's philosophy),
formalized rather than invented.

| Unit | What it does | Depends on | State |
|---|---|---|---|
| [`ROW-001`](ROW-001-the-row-before-the-send.md) | Insert the notification row before attempting email; bound the email send with a timeout | — | **Round 2 accepted. Take `§7` — round 3, correcting a bound the architect drew wrong: the post-insert block must read `is_network` too, or flipping it silently drops a channel** |

## What this series must not do

From `RFC 039 §6`:

- **No change to `dispatch_loop`'s own concurrency shape.**
- **No env var for the timeout** — a `const`.
- **No Security Advisory** — the architect's judgment, not this series' to
  revisit.

## Reporting

`.git-exclude/review-request/ROW-001-the-row-before-the-send/README.md` is
the package for this unit. A separate, unrelated defect surfaced while
building this unit's required test — reported on its own, not folded into
this series, since fixing it is outside `RFC 039`'s scope.
