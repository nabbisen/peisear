# `ROW-001` — The row before the send

**Governing RFC**: [`rfcs/accepted/039-the-row-before-the-send.md`](../../accepted/039-the-row-before-the-send.md)
— `§3` is the ordering, `§4` the timeout, `§5` the proof required, `§6` the
refusals.
**Series**: [`083`](README.md). No dependency — `0.81.0`'s second leg,
independent of series `082`'s first.

## §1 — What to change

`crates/peisear-notify/src/dispatch.rs`'s `process_event`: split the
channel loop so every channel whose result is known without a network call
(today: `in_app`, `webhook`) sends first; insert the `notifications` row
with their real result; only then attempt `email`, bounded by a timeout.
On a successful email send after the row exists, update
`dispatched_via` to add it — a plain `UPDATE`, not a second insert.

`crates/peisear-notify/src/channel.rs`: wrap `email::send_email`'s call in
one `tokio::time::timeout`, a `const` duration. A timed-out send is a
`ChannelSendError`, handled exactly like any other channel failure already
is — logged, skipped, the row (already written) stands.

`crates/peisear-storage/src/notifications.rs`: one new function to apply
the post-insert update. Takes the full new channel list rather than
appending in SQL — this crate's dialect seam has never needed string
concatenation, and the caller already has the list in hand.

## §2 — What must not change

- `dispatch_loop`'s own shape: one sequential `mpsc` consumer. `RFC 039 §6`
  forbids making it concurrent.
- No env var for the timeout. A `const`.
- No change to any backend's schema beyond what `update_dispatched_via`'s
  own `UPDATE` needs — none; `dispatched_via` is an existing column.

## §3 — Proof (`RFC 039 §5`)

A test using a listener that accepts a TCP connection and never replies —
the same lever `STO-001`'s own measurement used — must show:

1. The in-app row appears without waiting anywhere near the timeout bound.
2. The send against that listener fails within a bound well short of the
   unbounded hang `024`'s own measurement found (90+ seconds, no upper
   bound).
3. The row is never updated to claim a channel that did not actually
   deliver.

Also required: every existing test in `peisear-notify`'s and
`peisear-storage`'s suites still passes, `cargo clippy --workspace
--all-targets -- -D warnings` (the exact CI gate) stays clean, and
`cargo fmt --check` stays clean.

## §4 — Bounds

- No change to any requirement, ROADMAP entry, or `README.md`.
- No Security Advisory — `RFC 039 §6`'s judgment, not this unit's to
  revisit.
- Anything found outside this unit's own scope while implementing it — a
  defect, a gap, a gate — is reported, not silently fixed or silently
  routed around.
