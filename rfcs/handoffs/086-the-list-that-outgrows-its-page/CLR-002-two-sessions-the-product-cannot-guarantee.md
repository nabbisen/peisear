# `CLR-002` — Two sessions the product cannot guarantee

**Series** [`086`](README.md) · **Governing RFC**
[`042 §5.2`](../../accepted/042-the-list-that-outgrows-its-page.md) ·
**Depends on** `CLR-001`.

## Why this unit exists

`crates/peisear-web/tests/smoke.rs:319` carries this doc comment, above
`logging_out_on_one_device_refuses_the_other_devices_session`:

> *"Two independent sessions for the same account (simulating two devices),
> captured separately"*

`jwt::issue` builds `iat` in **whole seconds**, so two logins inside one
second produce an identical token — **measured byte-identical in the
`0.72.0` candidate's own release binary**. This is **accepted design**, not a
defect: `RFC 024 §4.5` recorded that there is no per-device `jti`, and no
requirement promises two devices distinguishable credentials.

So the test's name and comment claim a property **the product cannot
guarantee**: whether the two captured credentials differ depends on whether
the run straddles a second boundary. **The test is not wrong about what it
checks — it is wrong about what it establishes.**

**`PWD-002` already did this once**, for the sibling
`changing_the_password_refuses_the_other_devices_session`, renamed to
`changing_the_password_refuses_a_credential_issued_before_it`. Follow that
precedent.

## What to do

- Rename the test to state what it does establish — that a credential issued
  before the logout is refused after it — in the shape `PWD-002` used.
- **Correct the doc comment**, which is the larger half: it is the sentence
  that makes the claim, and a rename without it leaves the claim in place.
- **Update every citation of the old name**: `requirements.md`'s
  `*Acceptance*` fields cite test names, and so may `external-design.md` and
  the workflow files. Search the whole tree, including `.github/`, and state
  the population you searched.

## Proof required

- The renamed test passes.
- **The old name is absent from the entire tree**, shown by the search you
  ran, with the command named.
- Every requirement entry that cited the old name cites the new one, and its
  claim still reads true of what the test now establishes. **If a
  requirement's acceptance now reads oddly, report it rather than rewording
  the requirement** — requirement text is the architect's.
- `fmt`, `clippy --workspace --all-targets -- -D warnings`, full suite at
  `--test-threads=1`.

## What you must not do

- **Do not change `jwt::issue`**, do not add a `jti`, and do not add a sleep
  or any other device to force two distinct tokens. The design is accepted;
  this unit corrects a claim about it.
- Do not touch `FR-AUTH-003` or `FR-AUTH-006`'s own text beyond an
  `*Acceptance*` citation.

## Reporting

`.git-exclude/review-request/CLR-002-two-sessions-the-product-cannot-guarantee/README.md`
