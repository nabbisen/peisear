# RFC 039: The row before the send

**Status**: **Accepted** 2026-12-15 by the owner, who pointed dev-team
directly at the architect's own decision request and asked that it be
followed — after an earlier round of that same request had already been
checked against his philosophy once and revised: its own re-read withdrew
the architect's first recommended fix, a single timeout, once one more
measurement showed a timeout alone bounds the stall without ending the
coupling it was meant to fix.
*Proposed 2026-12-14 by the architect, from a finding surfaced while
measuring `STO-001` (series `082`): a send that never returns.*
*Its acceptance authorizes the fix in `§3`, the bounded timeout in `§4`, and
the test in `§5`. It authorizes no change to the dispatch loop's own
concurrency shape and no Security Advisory — `§6`.*
*Implemented by series [`083`](../handoffs/083-the-row-before-the-send/README.md).*
*`0.81.0`'s second leg, independent of the first (series `082`) — `§7`.*

## Summary

**A notification is two things wearing one name, and the shipped code only
wrote one of them when both were due.** The `notifications` row is both the
audit log and the in-app artefact (`channel.rs`'s own doc comment: *"The
audit row inserted by `dispatch::process_event` **is** the in-app
artefact"*) — but it was written only **after** every channel, including
email, had been attempted. A mail host that accepted the TCP connection and
then said nothing held that row, and therefore the in-app notification every
user has by default, hostage to a send nobody but the mail host controlled,
with no bound on how long.

## 1 — What was measured

`crates/peisear-notify/src/dispatch.rs`'s `process_event` (0.79.0-era shape,
before this RFC) sent via every one of the user's channels in a loop, then
called `notif_store::insert` once, after the loop — `email`'s own attempt
always ran before the row existed.

**There is no timeout anywhere in the stack.** Neither `peisear-notify`'s
`email.rs`/`dispatch.rs` nor `wasm-smtp-tokio 0.9.3`'s own source contains a
single `timeout` or `Duration`. Measured directly against a listener that
accepts the TCP connection and never replies: **90 seconds, no error, no
retry, no notification row, the process otherwise alive and serving HTTP.**
No upper bound was found, and — before this RFC — there was none to find.

**The in-app channel is a no-op** (`channel.rs`: *"The audit row... is the
in-app artefact. Nothing to send."*), so the row **is** the in-app
notification. Inserting it after email means:

> The in-app notification — the channel every user has by default
> (`DEFAULT_CHANNELS = &[IN_APP]`) and opted into nothing to get — was
> withheld until an email that somebody else opted into had finished being
> attempted.

**And `dispatch_loop` drains its channel one event at a time** (`while let
Some(event) = rx.recv().await { process_event(&ctx, &event).await }` —
nothing concurrent, nothing spawned), so one stuck send stalled every other
user's notification too, of every kind, not just the one user's email.

**This has nothing to do with running more than one `peisear` process.** It
was found while measuring `STO-001`, but a single instance with SMTP
configured and one user opted into email has the identical exposure, and it
has shipped in every release carrying the notification subsystem.

## 2 — Why a timeout alone was not the fix

The architect's first-written recommendation (`024 §3`) was one bounded
`tokio::time::timeout` around the whole send. Re-read against the project's
own stated philosophy — judged on design first, cost second — that
recommendation did not survive: **a timeout bounds how long the in-app
notification is withheld. It does not stop it being withheld.** With a
30-second bound and a merely slow mail host, every user's in-app notice
would still wait behind an email nobody asked for. The coupling would
survive the fix.

**The defect is the ordering, not the missing clock.** A bounded clock on
top of the wrong order is a tunable band-aid on a design that still ties a
default, local, synchronous guarantee to an optional, external, unbounded
one.

## 3 — The decision: write the row, then attempt the channels that might not return

**`process_event` sends every channel whose outcome is known without a
network round trip first, inserts the row with their real result, and only
then attempts email.** Today that is exactly `in_app` (a no-op) and
`webhook` (a log stub) — both synchronous, both infallible. Nothing about
this RFC requires that remaining true forever; it requires that whichever
channels can stall a network call happen **after** the row the in-app inbox
reads already exists.

**If email succeeds afterward**, the row is updated to say so —
`notifications.dispatched_via` gains `email` via a plain `UPDATE`, not a
second insert. **If email fails or times out**, the row already reflects
the truth: the user was notified in-app; email simply did not also happen.
No channel's failure can make the in-app notification arrive late, and no
row ever claims a delivery that has not occurred.

**One question this RFC decides, named by the architect rather than
pre-decided (`024 §6.4`)**: `dispatched_via` after the update names exactly
the channels that actually delivered — never a channel whose send has not
yet resolved. The row inserted before email is attempted carries only what
delivered synchronously; the row is never written claiming email before
email has actually succeeded.

## 4 — The decision: a bounded timeout on the send that can still stall

**The email send (connect, login, send, quit — the whole of
`email::send_email`) is wrapped in one `tokio::time::timeout`, a `const`
measured in seconds, not an env var.** `§3`'s reordering removes the
*consequence* of an unbounded send stalling the in-app channel; it does not
remove the unbounded send itself, and `dispatch_loop`'s own sequential
drain means a second user's event still waits behind the first user's stuck
email attempt if nothing bounds it. The ordering is the design; the timeout
is the bound that makes a sequential loop safe to keep.

**A `const`, not an env var**: nothing has suggested anyone needs to tune
it, and a knob is a support and documentation cost forever for a value
nobody has asked to change.

## 5 — Proof required

**Testable with a listener that accepts and never replies** — the same
shape the measurement in `§1` used. The unit must show, with that listener:

1. The in-app row appears without waiting anywhere near the timeout bound —
   proving the reorder, not merely that something eventually happens.
2. The send against that listener returns an error (not success, not a
   hang) within a bound well short of what `§1` measured as unbounded.
3. A notification row is never updated to claim a channel that did not
   actually deliver.

## 6 — What this RFC does not do

- **No change to `dispatch_loop`'s own concurrency shape.** A sequential
  consumer is the right size for this workload; making it concurrent would
  be a bigger design for a smaller return than the ordering fix above.
- **No Security Advisory.** Triggering this deliberately requires being the
  operator's own configured mail host, or on-path and able to hold a
  connection open; the impact is delayed or lost delivery of a non-critical
  subsystem — no data exposure, no authentication effect, no request-path
  impact (`channel::send_email` has exactly one caller, reached only from
  the background dispatch loop — no HTTP handler can hang on it). `024 §6.5`
  keeps this judgment on the re-read; `.github/SECURITY.md` remains the
  owner's file and this remains his call to revisit.
- **No claim about SQLite, PostgreSQL, or MariaDB specifically.** The defect
  is in application code common to all three backends.

## 7 — Why its own leg, and why `0.81.0`

**Not series `082`**: `RFC 038 §7` forbids any code change in that series,
and `§6` sends exactly this kind of product finding back to the architect
rather than letting a documentation unit absorb it. Folding this in would
break the rule `082` exists to demonstrate.

**`0.81.0`, as its second leg, independent of the first**: the defect is
shipped, silent, and cheap to fix once named correctly, and nothing about
series `082`'s own cut depends on this landing first or after. `0.80.0` was
already carrying two legs and two cut-blockers when this was proposed;
widening a release close to its own cut is how a cut slips.

## 8 — Bounds

- `§1`'s measurements are the dev team's own, from the same measurement
  round that found the mechanism `STO-001`'s own review names, and
  re-verified independently by the architect — both are on the record even
  though the record itself stays private, per the architect's own
  disclosure judgment.
- This document does not itself restate the disclosure reasoning in full;
  that judgment — no Security Advisory, held privately until this RFC
  existed to fix it in the open — is the authority for that question, not a
  summary of it repeated here.
