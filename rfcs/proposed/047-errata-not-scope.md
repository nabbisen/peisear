# RFC 047: An accepted RFC takes errata, never scope

**Status**: **Proposed** 2026-12-26 by the architect, on the owner's
*"Accepted as recommended."* to the recommendation that this rule be written
down. **It amends [`RFC 000`](../done/000-rfc-lifecycle-policy.md)**, which is the
lifecycle policy and sits in `done/`. It is a separate document rather than an
edit to that one **because an edit to `RFC 000` would be the exact thing this
RFC forbids** — a change of obligation made inside a document that was already
agreed. The rule's first test is itself.

## Summary

An RFC in `accepted/` may be corrected. It may not be re-scoped. Today nothing
distinguishes the two, and the result is that **`accepted/` can say "accepted"
about text nobody accepted.**

## 1 — What happened, measured

[`RFC 045`](../accepted/045-a-database-nobody-resets.md) was accepted on
2026-12-26 with *"Yes. Accepted."*, on text proposed the same day. By the end
of the following day **nine of its twenty sections had amended bodies and two
more had been added outright** — eight carrying dated amendment markers, two
carrying strikethrough. Among the changes, and all of them the architect's:

- **`§5.3` added an entire unit**, `MIG-001`, which the owner had never read
  when he accepted the document.
- **`§6` struck a proof obligation** and re-assigned it to a different unit.
- **`§5.1` changed a unit's scope** by striking an exclusion clause.
- **`§5.2` gained a proof item**; **`§8` gained a bound.**
- **`§4.1` spent three commits asserting the opposite of `§3`**, because the
  fold that withdrew `RFC 046` updated four sections and left that one.

Each edit was individually recorded and individually defensible. **The
cumulative effect is that acceptance stopped being a property of the text.**
`RFC 000` says the folder is the source of truth for an RFC's state; a folder
that says "accepted" about re-scoped text is not a source of truth, it is a
label.

## 2 — The rule

**One test, and it is the whole rule:**

> **Does this edit change what anyone must do?**

- **No → errata.** It belongs in the accepted document, dated, with the
  superseded text left legible. A corrected census, a measurement, a
  classification read from a log, *"this was inferred, not read"*, a repaired
  link, a typo. Errata add knowledge; they take nothing away and demand
  nothing new.
- **Yes → scope.** It does not belong in the accepted document at all. A unit
  added or removed, an order changed, a proof obligation struck or added, a
  ban narrowed or widened, a bound altered. **Scope goes in a new RFC that
  amends or supersedes** — `RFC 000` already provides both — **or the document
  goes back for re-acceptance on its current text.**

**Either route ends at the owner.** That is the point of the rule: a scope
change is a decision, and decisions are his.

## 3 — What this costs, honestly

**It costs a document.** A series that discovers something mid-flight will
sometimes need a second RFC where today it needs a paragraph. That is the cost
and it is real.

**It buys the thing the project is actually built on.** Every governing
decision here lives in a markdown file; if those files drift from what was
agreed, nothing else in the process means anything. The continuous cost of the
current practice is borne by every future reader of `accepted/`, who must
reconstruct the agreement from strikethroughs. **This is `0.86.0`'s own
lesson applied to the register that records `0.86.0`.**

## 4 — What this does not do

- **It does not forbid recording measurements in an accepted RFC.** That is
  errata and it is how an RFC earns its keep as a record.
- **It does not require a new RFC for a typo or a dead link.**
- **It is not enforced by anything.** Nothing in this repository can tell an
  errata edit from a scope edit, and this RFC does not pretend otherwise —
  which is a weakness, because *"readable by a machine rather than written
  down"* is this project's own stated preference (`RFC 045 §2`). **A partial
  check is conceivable** — assert that an `accepted/` file whose content
  changed after its `Accepted` date carries a dated marker — but it cannot
  classify the change, and designing it is not this RFC's business.
  **Recorded as a known gap, not solved.**
- **It adds no requirement** and does not touch the requirements register.
- **It changes nothing a user runs**, and nothing in `.github/`.

## 5 — Bounds

**It applies from acceptance forward, not retroactively.** The one document
already in this state is `RFC 045`, and the remedy for that one is
re-acceptance on its current text, requested separately. **No other accepted
RFC is audited by this document** — whether the rest of `accepted/` and `done/`
drifted the same way is unmeasured here, and saying otherwise would be the
error this series keeps recording.
