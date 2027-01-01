# KEY-004 — One ring language

**Round 2, and take it first: `main` is red.** Governing:
[`RFC 051`](../../accepted/051-measured-rather-than-inferred.md) `D4` and its
`§9` **E4**, and [`RFC 052`](../../accepted/052-the-ring-the-keyboard-reveals.md)
`§6` **E1**. Read both errata before starting — they correct the cascade claim
this series was scoped on.

## §1 — what `KEY-001` found, and what it means

`KEY-001` measured **82** buttons and links reached by a real `Tab` across
`NFR-A11Y-001`'s three flows. **Exactly one failed**: the filled
`btn-primary` submit in `components/notifications.rs`, at **1.81:1** against
what sits behind it, below WCAG 1.4.11's 3:1. `0` were unpaintable and
`:focus-visible` matched `82/82`.

**The mechanism, established after that measurement and recorded in
`RFC 051 §9` E4.** `daisyui.min.css` sets `outline-color`:

| Selector | `outline-color` | Against the page |
|---|---|---|
| `.btn` | `oklch(var(--bc)/1)` | **correct** — the value `EDG-001` chose for inputs |
| `.btn-primary` · `-secondary` · `-accent` · `-neutral` · `-info` · `-success` · `-warning` · `-error` | **its own fill hue** | **the defect** |
| `.btn-ghost` · `.btn-link` · `.btn.glass` | `currentColor` | page-appropriate |

**A filled variant draws its focus ring in the same colour as the button
itself**, and `outline-offset: 2px` paints that ring *outside* the control,
against the page. A ring the colour of the thing it surrounds cannot be
relied on to contrast with what is behind it. That is why 81 of 82 passed:
they were base, ghost, link or `<a>` controls.

## §2 — the work

**Extend `EDG-001`'s ring language to filled buttons, in
`crates/peisear-web/static/app.css`.** That rule is at `app.css:70`–`101`
and its own comment already states the intent you are completing: *"give
every focusable control in this product one ring language instead"*.
`.btn` was never added to it.

1. **One rule, not eight.** The mechanism is a single mechanism; write it
   once, the way `EDG-001` did, rather than per variant.
2. **Reasoning in the comment, as `EDG-001` and `EDG-002` both do** — what
   DaisyUI sets, why it fails against the page rather than against the
   button, and the measured figure `1.81:1` with `KEY-001` named.
3. **Say which variants were measured and which were not.** `btn-primary` is
   the only one `KEY-001` reached. The other seven carry the **same
   structural defect** and are covered by the same rule — **write that
   distinction into the comment.** Do not imply eight measurements where
   there was one.
4. **Re-run the gate to green**: `cargo build -p peisear` then
   `node browser-checks/contrast-gate.mjs`, and report the real exit code
   and the control count. It should read 82 controls and **0** failures.

## §3 — what this unit does NOT do

- **It does not move `NFR-A11Y-001`'s status.** That is `KEY-003`, which now
  reads **both** measurements: `KEY-001`'s and yours.
- **It does not touch `requirements.md`.**
- **It does not widen the gate's population.** `KEY-001` set that.
- **It does not fix `drag-outcome-gate.mjs`'s missing `import.meta.url`
  guard.** See `§5`.

## §4 — acceptance criteria

1. `app.css` gives filled `.btn` variants a focus-ring colour that is not the
   button's own fill, in **one** rule, with the reasoning and the
   measured-versus-inferred distinction in its comment.
2. `node browser-checks/contrast-gate.mjs` **exits 0** on your tree after
   `cargo build -p peisear`, and your report states the control count and the
   failure count read from its own output.
3. **You state whether any control's ring got *worse*.** The gate measures
   each ring against what is actually behind it, so a high-contrast ring on a
   tinted surface is a thing it can catch. If the run is green, say that it is
   green across all 82, not merely that the one known failure is gone.
4. `cargo fmt --all -- --check` exit 0, `cargo test -p peisear-web --lib`
   reporting its own `test result:` line, and
   `cargo clippy --workspace --all-targets -- -D warnings` exit 0.

## §5 — a residual, recorded and deliberately not assigned here

`KEY-001` had to **duplicate** `realTabPress` from `drag-outcome-gate.mjs`
rather than import it, because that file's `main()` runs unconditionally on
import — there is no `import.meta.url` guard — so importing it would start a
second server as a side effect. **That is a real finding and it is reported
rather than buried.** It is not assigned to this unit: adding the guard
changes a second gate's entry behaviour and deserves its own run rather than
riding along with a CSS repair while `main` is red. **Scheduled for the next
series**, and the architect owns that, not you.
