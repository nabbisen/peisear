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
4. **Nothing about SQLite versus PostgreSQL that `STO-001` did not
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
