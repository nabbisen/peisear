# `GATE-001` — The comment the sweep never posts

**Governing documents**: `requirements.md` `§10.25` and the `LAYOUT-004`
family; `RFC 034` only insofar as `COM-002` is what created the gap.
**Series**: [`079`](README.md). **Independent** of `COM-002`'s round 2 and of
`COM-003`/`COM-004` — it touches `browser-checks/`, not `crates/`.
**Opened by the architect 2026-12-11, at `COM-002`'s review.** It is not a
finding against that unit: its handoff asked that the gates be *run*, and
they were.

## §1 — What is true today, and why it is a gap rather than a preference

`COM-002` added a user-text field — a comment's body — and a second piece of
user text beside it, the author's display name. **Its own round measured
196px of overflow at 320px and 126px at 390px** on that markup, diagnosed it
as `LAYOUT-004` shape A, fixed it, and re-measured clean. All of that was done
with **a throwaway script that reused `overflow-gate.mjs`'s own
`createFixtures`**, deleted afterwards. The standing sweep still never posts a
comment, so what CI checks on that card is its **empty state**.

**The project's own register is what makes this a gap.** `requirements.md`
`§10.25`'s state sentence records the `LAYOUT-004` family as closed with:
*"the gate's fixture carries an unbroken run in every user-text field and its
list is eighteen pages."* As of `e96a362` that sentence is **not true in
tree** — there is a user-text field the fixture does not reach. This unit's
subject is making the sentence true again, not adding a check someone fancied.

**Re-verify all of this before changing anything**: that `createFixtures`
still posts no comment, that the widths are still `[320, 568], [390, 844],
[768, 1024]`, and what the cell count actually is (the file says the gate
"stays at 120 cells" — `COM-002`'s package reported 120, so a changed count
is a fact you must report, not absorb).

## §2 — What to do

**Give the fixture a comment, with both of its user-text fields
adversarial**: a body carrying an unbroken run of the same shape every other
user-text field in that fixture already carries, and an author whose display
name has no soft-wrap opportunity. The author half is the one that actually
broke, so a fixture that plants only the body would have passed the defect
`COM-002` found.

**Post it the way a user does.** `createFixtures` already registers, logs in
and creates a project and an issue; the comment route is
`POST /projects/{id}/issues/{issue_id}/comments` with one field, `body`. Do
not insert into the database behind the route.

**The coupling this unit must not break, named rather than discovered**:
`browser-checks/doc-screenshots.mjs` imports `createFixtures` from
`overflow-gate.mjs`, so a fixture change can change **published
documentation screenshots**. Check whether it does. If a screenshot changes,
say so explicitly in your report with the page named — and **nothing you
publish may carry anything from the local environment**: a screenshot is not
scanned by any guard, so the privacy floor here is yours to hold as a named
exit condition, not an afterthought.

**`drag-outcome-gate.mjs` has its own `createFixtures`** and is not the one to
edit. Confirm which gates import which before touching either.

## §3 — How to prove it

1. **Watch it fail first.** Revert `COM-002`'s `min-w-0`/`break-words`/
   `shrink-0` fix in `components/issues.rs` — by file copy, never
   `git checkout` — run the extended sweep, and quote the failing cells and
   their pixel overflow. **A gate that cannot fail is not a gate**, and this
   unit's whole claim is that the sweep now reaches that markup. Restore, and
   say so.
2. **The full sweep green after restoring**, with the cell count quoted
   before and after this unit's change.
3. **Every browser gate that shares the fixture**, not only the overflow one
   — `occlusion`, `contrast`, `disclosure-marker`, `undo-mousedown-trap`,
   `drag-outcome`, and `doc-screenshots` if it is wired into CI. Working
   rule 3: editing what a gate reads means running that gate.
4. **`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D
   warnings`, and the workspace suite** — real exit codes, never `| tail`'d.
   A `browser-checks/` edit should move none of them, which is itself worth
   stating.
5. **Say what you did not check**, including any gate you could not run and
   why.

## §4 — What this unit is not

- **It fixes no layout.** `COM-002` already fixed the defect; this makes the
  fix permanent. If the extended sweep finds a *second* overflow, report it
  as a finding and stop — do not fold a fix into this unit.
- **It does not extend the gate's page list** and does not add a width.
- **It does not touch `requirements.md`.** `§10.25`'s sentence becomes true
  again by this change; recording that is `COM-004`'s or the architect's at
  the cut, not a `browser-checks/` unit's.
- **It does not touch the description field's own identical risk**, which
  `COM-002`'s report named as pre-existing and dormant. One subject per unit;
  that one is a candidate, recorded, not yours.
- **It does not bump a version, tag, or publish.**

## §5 — Reporting

Its own review-request package, a directory with a `README.md` as its entry
point. Report the fixture change, the red you watched first with its pixel
figures, the cell count before and after, every gate you ran with its real
verdict, whether any documentation screenshot changed, and what you did not
check. **Append the commit and the job-level CI result before relaying the
path** — working rule 14.
