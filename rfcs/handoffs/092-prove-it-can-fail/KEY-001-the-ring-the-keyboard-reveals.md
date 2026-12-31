# KEY-001 — The ring the keyboard reveals

**Round 1.** Governing: [`RFC 052`](../../accepted/052-the-ring-the-keyboard-reveals.md)
`S1`–`S3`, and [`RFC 051`](../../accepted/051-measured-rather-than-inferred.md)
`D1`–`D4`. **Read `RFC 052` first.**

## §1 — what this unit is for

`NFR-A11Y-001` is **P0** and names three flows that MUST be completable with
the keyboard alone. Nothing has ever driven them with a keyboard, and the
entry says so. Its stated residue is **focus-ring visibility**, which no
static mechanism can reach: for an ordinary button the served stylesheets set
`outline-style`, `-width` and `-offset` and **no `outline-color`**, so the
painted colour is the user agent's and exists nowhere in the cascade.

**This unit replaces an inference with a measurement.** It does not decide
whether the product passes. It makes the question answerable.

## §2 — do this first, and do not skip it

**Prove the check can fail before you trust a single number from it.**
`A11Y-006 §5` is the precedent; `RFC 052 S2` makes it an obligation.

Concretely, and in this order:

1. **Establish whether `:focus-visible` matches a real `Tab` press but not
   `el.focus()`** on a `.btn` in this Chrome. **This is unmeasured.** `RFC 052`
   deliberately does not assert it — it is a reason to use a real key event,
   not a finding. Measure it and write down what you saw.
2. **Plant a failure and watch the gate catch it.** Force a control's ring to
   a colour you know is below 3:1 against its background, confirm the gate
   reports it, then remove the plant. A gate that has never been seen to fail
   is worth nothing.
3. **Plant an empty population and watch the gate refuse to pass.** Point the
   new population at a selector that matches nothing and confirm the run does
   **not** report success. This is the specific failure `RFC 051` was written
   against and `RFC 052 §2` predicts for this change.

**Report all three in your review request, with what you observed**, not only
that you did them.

## §3 — the work

**Extend `browser-checks/contrast-gate.mjs`. Do not add a gate file**
(`RFC 052 S1`). The helpers you need exist there: `paintLayer`,
`paintBgChain`, `contrastOf`, `ancestorChain`, `describe`, `isVisible`, and
the `unpaintable` and exempt-and-log categories.

1. **A population for `NFR-A11Y-001`'s three flows** — list → detail → back,
   edit and cancel, mark a notification read. The controls those flows
   traverse include **buttons and links**, which `borderScanExpr()`'s selector
   omits. **Derive the surfaces from the gate's own fixture machinery and from
   `drag-outcome-gate.mjs`, which already builds a project and issues over
   HTTP** — do not hard-code a page list taken from this handoff, which names
   none deliberately. **Assert the gate's own count of flows is three**
   (`RFC 051 D1`), in the gate, so the number cannot drift without failing.
2. **Deliver focus with `Input.dispatchKeyEvent`**, the mechanism
   `drag-outcome-gate.mjs`'s `realTabPress` already uses — **not**
   `el.focus()` (`RFC 052 S2`).
3. **Measure, and report every value.** Assert ≥ 3:1 where the resolved
   `outline-color` is paintable. Where it is not — the expected outcome for a
   ring whose colour no stylesheet names — route it to the existing
   `unpaintable` category and **report it**. **It must not fall out of the
   population silently** (`RFC 052 S3`).
4. **Update the CI job's own name** in `.github/workflows/test.yml` so it
   names what the job now covers. Its name is a list and readers use it as
   one. The step itself already exists — `node browser-checks/contrast-gate.mjs`
   — so no new step is needed if you extend that file.

## §4 — what this unit does NOT do

- **It does not move `NFR-A11Y-001`'s status.** That is `KEY-003`, round 2,
  and it depends on what you measure.
- **It does not repair a failing ring.** If something fails, report it.
  `RFC 051 D4` forbids pinning a user agent's ring to one colour on a single
  measurement, because a browser may be choosing that colour to be visible
  against whatever is behind it.
- **It does not touch `requirements.md`.** `KEY-002` owns that file this
  round; two units writing one file is how a round loses a change.
- **It makes no claim about assistive technology.** A ring is not a screen
  reader.

## §5 — acceptance criteria

1. `browser-checks/contrast-gate.mjs` measures focus rings on **buttons and
   links** reached across `NFR-A11Y-001`'s three flows, with focus delivered
   by `Input.dispatchKeyEvent`, and **no new gate file exists**.
2. The gate **asserts its own count** of the flow population, and that
   assertion fails if the count is not three.
3. A control whose resolved `outline-color` is unpaintable is **reported** and
   is **not** silently excluded; the run does not report success on an empty
   population.
4. `§2`'s three proofs were performed, and your review request states **what
   was observed in each**, including the `:focus-visible` measurement.
5. `.github/workflows/test.yml`'s job name names what the job now covers.
6. **`node browser-checks/contrast-gate.mjs` was run on your tree and its exit
   code is reported as the real one** — run it after `cargo build -p peisear`,
   which is what the CI job does before it. `RFC 052` changed the mechanism
   precisely because the gate exists; a change to it that was never run is not
   a change.
7. `cargo fmt --all -- --check` exit 0, `cargo test -p peisear-web --lib`
   reporting its own `test result:` line, and
   `cargo clippy --workspace --all-targets -- -D warnings` exit 0 — each
   **read from the command's own output**, not from a pipeline's last status.
