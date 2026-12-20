# `SRC-002` — The last page says so

**Series** [`086`](README.md) · **Governing RFC**
[`042 §2`](../../accepted/042-the-list-that-outgrows-its-page.md) ·
**Second rider, authorized by the owner 2026-12-20**, on the corner
`SRC-001` left · **Depends on** `SRC-001` (accepted, `821c5ce`). **Open.**

## What is wrong, and it is the corner `SRC-001` made reachable

`SRC-001` fixed search's paging. One corner remains, and **`SRC-001`'s own
two passing assertions are its proof**:

```
page_200_body.contains("Next →")                  // asserted, passes
assert_eq!(page_201_body, page_200_body)          // asserted, passes
```

At `page = MAX_PAGE` (200) with more than 10,000 matches, `has_more` is
`true`, so `SearchSection` renders a `Next →` to `?page=201`
(`components/search.rs:149`, `let next_page = page + 1`) — and
`results_page` clamps 201 back to 200. **The link is live and following it
returns the identical page**, with no error and no explanation.

**`has_more` is not a statement about rows. It is the thing that draws a
control.** `SRC-001`'s note reasoned that *"`has_more` on page 200 correctly
says more exist"*, which is true of the data and wrong about the reader: a
reader does not see a boolean, they see a link that does nothing. **Carry
that distinction into this unit and into `CLR-001` after it.**

Before `SRC-001` this state was unreachable — nothing past page 4 had
results — so the corner is new, and a committed test currently asserts it.

## Why the obvious two fixes were refused

Stated so this unit does not re-propose them:

- **`has_more && page < MAX_PAGE` alone** removes the link, and then page 200
  ends with 50 matches unmentioned. **That is a silent cut**, the one thing
  `RFC 042 §2` forbids.
- **Raising or removing `MAX_PAGE`** moves the corner instead of closing it —
  the same reason `SRC-001` was told not to raise `MAX_LIMIT`. The cap exists
  by the handler's own doc comment, *"so a malicious or buggy caller can't
  trigger an arbitrarily large `OFFSET` scan"*.

**So the answer is to say it.** A cap is honest when the reader is told it is
a cap.

## What to do

**One new message.** `MessageKey::MoreMatchesBeyondLastPageMessage`, English:

> **There are more matches, but this list stops here. Narrow your search to
> reach them.**

Add it in the three places this crate requires — the enum in
`peisear-i18n/src/message.rs`, that file's own enumeration of every key with
a sample value, and the arm in `src/en.rs`. **`en` is the only locale in the
tree**; do not invent others.

**If `grammar_guard`, `language_guard`, `enumeration_guard` or
`no_hand_rolled_inflection` objects to the wording, report what it objects to
rather than rewording freely** — the sentence is the architect's, and a guard
disagreeing with it is a finding worth seeing.

**One flag, computed where `MAX_PAGE` already lives.** In
`handlers/search.rs::results_page`:

- the `has_more_*` passed to the view becomes `has_more_* && page < MAX_PAGE`,
  so the `Next` disappears exactly where the notice appears;
- a new per-category flag — `more_beyond_last_page_* = has_more_* && page >= MAX_PAGE` —
  is passed alongside it.

**The view stays dumb.** `SearchSection` takes the new flag and renders the
message **in place of** the `Next` link, inside the same nav block so
`Previous` still works. **Do not import `MAX_PAGE` into the component** —
the handler owns that constant, and a view that computes policy is the
coupling this project avoids.

## The test that currently asserts the corner must change

`results_page_deep_page_is_honest_at_ten_thousand_fifty_matches`
(`crates/peisear-web/tests/search.rs`, added by `SRC-001`) asserts
`contains("Next →")` at page 200. **That assertion is now wrong and this
unit changes it**: page 200 must carry the message and **no** `Next →`. Keep
its `assert_eq!(page_201_body, page_200_body)` — clamping is unchanged and
still correct.

## Proof required

- **Shown failing first**: the amended deep-page test must fail against the
  tree as committed at `821c5ce` and pass after. Say which assertion failed.
- Page **199** of the same query still shows `Next →` and **not** the
  message — the notice appears at the boundary and nowhere earlier.
- A query with **≤ 10,000 matches** paged to its true end shows **neither**
  `Next →` nor the message: a genuinely exhausted list is not a capped one,
  and the reader must not be told to narrow a search that already ended.
- `Previous` still renders on page 200.
- The i18n guards named above, plus `fmt`, `clippy --workspace --all-targets
  -- -D warnings`, and the full suite at `--test-threads=1`.
- **Commit your own work** — `SRC-001` arrived uncommitted and the architect
  committed it on acceptance; do not repeat that.

## What you must not do

- **No change to `MAX_PAGE`, `MAX_LIMIT`, `RESULTS_PER_PAGE`**, or to the
  storage layer at all. This unit touches the handler, the component, the
  i18n crate and one test.
- **No second message**, no "showing 10,000 of N" count — a count would need
  a `COUNT(*)` this project deliberately avoids on this path.
- **Do not edit `requirements.md`.** Report the amended and new test names so
  `FR-SCH-001`'s acceptance citation can carry them; that edit is the
  architect's.
- **Do not `git stash` another unit's work.** Plant by file copy, or
  `git worktree add` for a clean baseline.

## Reporting

`.git-exclude/review-request/SRC-002-the-last-page-says-so/README.md`
