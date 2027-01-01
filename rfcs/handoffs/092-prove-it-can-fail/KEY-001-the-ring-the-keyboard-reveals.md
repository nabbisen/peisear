# KEY-001 — The ring the keyboard reveals

**Round 1.** Governing: [`RFC 052`](../../accepted/052-the-ring-the-keyboard-reveals.md)
`S1`–`S3`, and [`RFC 051`](../../accepted/051-measured-rather-than-inferred.md)
`D1`–`D4`. **Read `RFC 052` first.**

## §1 — what this unit is for

`NFR-A11Y-001` is **P0** and names three flows that MUST be completable with
the keyboard alone. Nothing has ever driven them with a keyboard, and the
entry says so. Its stated residue is **focus-ring visibility**, which no
static mechanism can reach.

**Corrected 2027-01-01, by this unit's own measurement.** This paragraph read
*“for an ordinary button the served stylesheets set `outline-style`, `-width`
and `-offset` and no `outline-color`, so the painted colour is the user agent's
and exists nowhere in the cascade”*. **That was false.** `daisyui.min.css` sets
`outline-color` on the plain `.btn` block — `oklch(var(--bc)/1)`, `EDG-001`'s
own value — and **every filled variant overrides it with its own fill hue**,
which `outline-offset` then paints *outside* the control, against the page. The
sentence is corrected rather than deleted because you worked from it. The
conclusion held for a different reason: `var(--p)` cannot be resolved per theme
or composited against a background by reading a stylesheet. See `RFC 051 §9` E4.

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

## §6 — ruling on the blocking finding, 2027-01-01

**Your finding is correct, it is well traced, and holding the unit was the
right call.** Every structural claim in it was verified at source by the
architect before this ruling:

- `notif_store::insert` has **exactly one** production call site,
  `dispatch.rs:186`. Every other call site is under `tests/`, compiled only
  by `cargo test` and absent from the binary the gates run.
- `SNAPSHOT_INTERVAL` is `6 * 60 * 60`, hardcoded at `jobs.rs:52` and slept on
  at `:109`. No environment variable reads it.
- The only producers are the two burnout edge detectors, called only from
  `jobs.rs:241` and `:258`. `PROJECT_TREND_DECLINE` has no emitter — the
  product's own comment already says *"declared, no emitter"*.
- `notifications.rs:134` and `:185` are `has_unread.then(…)` and
  `has_items.then(…)`, so a zero-notification `/inbox` renders neither
  control.

**And the defect is in this handoff, not in your work.** `§3` item 1 told you
to derive every surface *"from the gate's own fixture machinery… over
HTTP"*. That clause assumed a fixture path existed for all three flows and
**was never checked**. Combined with `AC1`, `AC2` and `§2` item 3, it made
this unit **mutually unsatisfiable**: the gate would have to assert a
population of three, refuse to pass on an empty one, and reach a flow whose
HTTP-reachable population is structurally zero. **That is the architect's
error**, and it is the second time in this project that acceptance criteria
have been written so that satisfying one forces breaking another.

### The ruling: your option **A**

**Seed one `notifications` row directly into the gate's own ephemeral
database.** Your reasoning is accepted as written — it keeps *"an empty
population is an error"* true for every flow, needs no RFC language revisited,
and follows `QA-011`'s own precedent made repeatable.

**One piece of evidence in A's favour that your request did not claim**: all
**8** files in `browser-checks/` already use `child_process`. Spawning a
process is not a new kind of thing for these gates, so A does not introduce
one.

**B is refused** and not on grounds of invasiveness: a test-only HTTP seed
route is **production surface shipped to every operator for the benefit of
CI**, and this product's stated aim is to be *finally clean, safe and
secure*. A seeding endpoint is an attack surface that exists for no user.

**C is refused**: it weakens the one rule this series is named after, in the
release written to establish it.

### Conditions on A

1. **The gate creates the database it seeds.** It must **fail loudly** rather
   than write into a file that already exists. No gate run may touch a
   developer's or an operator's data.
2. **Use a kind that has an emitter** — one of the two burnout kinds. **Not
   `PROJECT_TREND_DECLINE`**: `enumeration_guard.rs` excludes it deliberately,
   and seeding it would make the fixture resemble something the product
   cannot produce.
3. **Say so in the gate's own output.** One line, naming that this row was
   inserted directly and why no HTTP path exists. `QA-011` flagged its own
   shortcut honestly; this is that, made permanent.
4. **The seed validates itself, and you must report observing it.** If the
   seeded row does not cause `/inbox` to render a *Mark read* control, the
   population is empty and the gate must fail. **That is `§2` item 3's plant
   performed for real rather than simulated** — do not also fake an empty
   population if this already demonstrates it; say which you did.
5. **Assert `sqlite3` is present, with an actionable message.** Your citation
   `test.yml:1979` is in the **backup-and-restore job**, not
   `browser-overflow-gate` — all four of that file's `sqlite3` uses are in
   that one job. The runner image is shared so CI is safe, but these gates
   also run on a developer's machine, and an unexplained failure there is a
   cost this condition removes for one line of code.

### Scope

**This stays inside `KEY-001`.** It is not a new unit: it is the fixture the
unit always needed, and the round does not change shape. Continue with flows 1
and 2 and `§2`'s proofs as you are already doing, then wire flow 3 and land
`AC2`'s count assertion — which, with a fixture for flow 3, is satisfiable as
written and is **not** relaxed.
