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

---

## §6 — Round 2: make the rule a property, not a list

**Round 1 is accepted.** The order is right, the timeout is a `const` mapped
onto the existing error with no new variant, and **`dispatched_via` is
stricter than the architect's own leaning** — an email-only user's row
inserts **empty** rather than naming a channel that has not sent. The
10-second bound is argued rather than guessed, and the argument is better
than the 30 seconds the withdrawn draft mentioned. **Nothing in round 1 is
being changed.**

**One durability point, and it is about the next developer, not this code.**

`dispatch.rs` splits the channels with `.filter(|c| **c != channel_id::EMAIL)`
and its own comment says *"every other channel today is synchronous and
infallible"* — **true, and the comment knows the word *today* is doing the
work.** Meanwhile `channel.rs`'s webhook arm returns `Ok(())` from inside
that pre-insert loop, and its comment says the real implementation
*"POSTs"*.

**So the next network channel arrives on the wrong side of the insert**, and
the defect `RFC 039` just fixed comes back for webhook users — reintroduced
by someone doing exactly what the stub's comment tells them to do.

### §6.1 — What to change

**Name the rule as a property of the channel**: a small
`is_network(channel) -> bool` beside the channel ids, used for the split in
`dispatch.rs`, and the webhook stub pointing at it — *"when this becomes a
real POST, it belongs on the network side of `is_network`."*

Then adding the real webhook is **one line in the file the developer already
has open**, instead of a thing they have to remember about another file.

### §6.2 — Bounds

- **No behaviour change today.** `is_network` is true for `email` and false
  for `in_app` and `webhook`-as-a-stub; the split behaves exactly as it does
  now.
- **One test** that the predicate classifies today's three ids. Nothing else.
- **Not a rewrite**, not a new error variant, no change to the timeout, the
  ordering, or `dispatched_via`.
- **Nothing about `ISSUE-009`** — that is a separate subject with the
  architect and the owner, and it is **not** this unit's to fix even though
  it lands in the same file.

**When round 2 is accepted this unit is closed.**

---

## §7 — Round 3: the architect's bound was wrong, and this corrects it

**Round 2 is accepted** — `is_network` is where it should be, the webhook
stub points at it, behaviour is identical, one test. **You obeyed `§6.2`'s
"not a rewrite" exactly, and you reported the limit it left behind.** That
report is why this round exists.

### §7.1 — What the bound left behind

`is_network` governs only **exclusion** from the pre-insert loop. The
post-insert block still names `channel_id::EMAIL` literally.

**So trace the next developer.** The stub tells them a real POST *"belongs on
the network side of `is_network`"*. They flip it. Webhook leaves the
pre-insert loop — **and nothing sends it, because the post-insert block only
sends email.**

**Before round 2 a real webhook would at least have been attempted**, on the
wrong side of the insert — a latency defect. **After round 2, flipping the
one predicate the comment invites them to flip silently drops delivery
entirely**: a user who configured a notification receives nothing, and no
error is logged anywhere. **That is a worse failure than the one round 2
closed, and it is the architect's bound that put it there.**

### §7.2 — The edit, which removes a concept rather than adding one

Replace `if channels.contains(&channel_id::EMAIL)` with a loop over
`channels.iter().filter(|c| is_network(c))` — collect the successes, and run
**one** `update_dispatched_via` if any succeeded.

**Count the concepts**: today it is one loop, one predicate and one hardcoded
branch; after, it is two loops and one predicate. **Fewer, not more** — and
the flip the stub invites becomes genuinely one line.

### §7.3 — Bounds

- **Behaviour must be identical today**, while `is_network` is only email.
  Say how you confirmed that, not just that you did.
- **No change** to the ordering, the timeout, `dispatched_via`'s rule, or
  `is_network` itself.
- **One test** is enough if the existing ones already cover the email path:
  say which test proves a network channel is still attempted after the
  insert.
- Nothing about `ISSUE-009` / `RFC 040` — different series.

**This time round 3 closes the unit, and the reason the closing line moved is
recorded above rather than quietly.**
