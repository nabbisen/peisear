# `KEY-006` — A rule for a population of zero

**Series**: [`092`](./README.md), **reopened**. **Governing**: `RFC 049`'s
accepted principle — *a rule's population is obtained mechanically and
asserted by its own test, never inferred from prose*. **Round 4.** Take
[`KEY-005`](./KEY-005-the-button-the-gate-cannot-reach.md) **first**: it
measures the ring on a variant this unit keeps, and narrowing before
measuring would leave that measurement describing a stylesheet that no longer
exists.

---

## §1 — the finding

`KEY-004` repaired the focus ring on **eight** filled `.btn` variants. **This
product renders two of them** — `btn-primary` in 44 places and the solid
`btn-error` at `components/confirmation.rs:84`. `btn-secondary`, `-accent`,
`-neutral`, `-info`, `-success` and `-warning` appear **zero** times in
`crates/peisear-web/src/`.

**Six selectors are repaired for a population of zero, and nothing can ever
measure them** — no gate can focus a control the product does not render. So
the breadth is not defensive coverage; it is six lines a reader must
reconcile against a vendored sheet forever, and a permanent hole in any claim
that this product's focus rings are *measured*.

**The population was taken from DaisyUI's stylesheet, not from this
product's own usage** — which is precisely the inference `RFC 049` forbids,
committed in the series that cites `RFC 049`. `KEY-004` is not at fault: its
handoff told it the cause was structural across the eight, and it said in its
own comment that only one was measured. **The architect specified the
population and specified it from the wrong source.**

---

## §2 — the decision, and the alternative that was rejected

**Narrow the rule to the variants this product renders, and lock the rule's
selector list to that population with a test.**

The alternative — **keep all eight and add a guard asserting only that every
rendered variant is covered** — was considered and rejected. It is less churn
and it closes the same hole, but it leaves six dead selectors standing, and a
guard that permits extra coverage never tells anyone a new filled button
needs measuring. **The narrow form makes adding `btn-success` fail a test**,
which forces the measurement this series exists to require. *Less is more*,
and a rule that teaches the next author beats a rule that silently absorbs
them.

**If you disagree after measuring, say so and stop.** This is a design
decision with a real trade-off, and a reasoned objection from the tree is
worth more than compliance.

---

## §3 — the work

1. **Narrow `app.css`'s `KEY-004` rule** to the filled variants the product
   actually renders. Keep the comment's honesty about what was measured, and
   **add** the new figure `KEY-005` reports.
2. **Add a guard, in `css_scan`** — **no new file**; that module already
   extracts every class token the components write
   (`tokens_from_content`, `collect_rs_files`, `components_dir`) and already
   reads `app.css` (`stylesheet_text`). Assert that **the set of filled
   `btn-*` variants the components render equals the set the rule's selector
   list names.**

**The subtlety that decides this guard, named rather than left for you to
hit.** `btn-error` appears both as the solid form and as
`btn-outline btn-error` (`CLR-001` dropped the solid form at two sites at
`3.08:1`). **An outline variant is not a filled one**, and a token-set guard
that cannot tell them apart will either demand coverage for an outline button
or miss a filled one. The class list, not the token alone, carries that
information. **Measure how the existing extractor represents those sites
before choosing how to classify them**, and if the extractor cannot
distinguish them, **report that instead of working around it** — the
workaround would be a rule whose population is again inferred.

3. **Plant the guard.** Add a filled variant to a component that has none, or
   remove one selector from the rule, and confirm the guard **fails by name**.
   Restore and confirm byte-identical. A guard that has never failed is a
   claim, not a check.

---

## §4 — out of scope

- **Do not change any ring's colour or the repair's value.** `oklch(var(--bc) / 1)`
  is `EDG-001`'s and is settled; this unit changes *which selectors* carry it.
- **Do not touch `Cargo.toml`, either *Covers release* field, either
  Appendix C, or any requirement's status.** `spec_scan` rule 4 requires those
  fields to equal the workspace version exactly and the release candidate owns
  them.
- **Do not write or amend `CHANGELOG.md`.**
- **Do not add a variant to the product** to justify a selector.

---

## §5 — acceptance criteria

Each names who performs it.

1. **You**: the rendered-variant population re-derived **on your own tree, by
   the extractor rather than by grep**, and reported as a list with counts —
   with the outline-versus-filled classification stated and justified.
2. **You**: the narrowed rule shown, and the guard shown, with the guard's
   population coming from the extractor and **not** from a literal list
   duplicated beside it. A hardcoded array of variant names is the defect this
   unit is fixing, re-committed.
3. **You**: the plant of `§3.3` performed, its failure message quoted, and the
   restore confirmed byte-identical.
4. **You**: `cargo fmt --all -- --check` and `cargo test -p peisear-web --lib`
   at real exit 0, reported as real exit codes — the lib suite **is** the gate
   this edit touches, since the guard lives in it.
5. **You**: the browser contrast gate re-run to a real exit code after the
   narrowing, confirming no control's ring regressed, **compared by identity
   rather than by position** — the discipline `KEY-004` used unasked and which
   this unit inherits.

---

## §6 — what this unit is worth

It makes the stylesheet say exactly what the product is, and makes the next
person who adds a coloured button find out, from a failing test, that nobody
has measured its focus ring yet. **That is the whole lesson of `092`, written
into a guard instead of into a comment.**
