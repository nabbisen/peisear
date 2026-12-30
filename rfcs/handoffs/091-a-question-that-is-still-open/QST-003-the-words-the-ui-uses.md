# `QST-003` — The words the UI uses

**Round 2. May land before or after `QST-002`; both need `QST-001`.**

## The rule, and why it is not presentation polish

`RFC 050 D5`, verbatim:

> *"**The wording carries that argument, and is therefore part of the
> decision.** The UI says **answered** and **withdrawn**, never *closed*,
> because *closed* is the word the issue's own lifecycle owns. If a reader
> could read the question's state as a statement about the work, the design has
> failed `§2.5`'s test one level down rather than passing it."*

**So the vocabulary is the deliverable here, not a label on it.** A correct
implementation with the word *closed* on screen fails this unit.

## What the reader sees

- A comment that is a question is identifiable as one.
- An **asked** question reads as awaiting an answer, without implying anyone is
  late, slow, or at fault. `requirements.md §1.5` excludes appraisal; `RFC 034
  §2.1` refuses conversation as an indicator input.
- **answered** and **withdrawn** are distinguishable, because `D4` says the
  difference is *"the whole reason the state is worth having"*.
- **`Watch` remains the ceiling.** No new severity, no danger colouring. `§10.2`
  and `§10.10` are this project's record of getting that wrong twice.
- **State is not carried by colour alone** (`NFR-A11Y-*`; `§10.61`–`§10.63` are
  three releases of guards on exactly this).

## i18n

**Every string goes through `peisear-i18n`.** `NFR-LANG-*` requires it and no
hardcoded English or Japanese may enter a component. `peisear-core` must not
generate user-visible prose — `§10.8` closed that at `0.21.0` and it stays
closed.

**Add the keys to `external-design.md §10`, the message and vocabulary
catalogue**, in the same commit. A string that ships without a catalogue entry
is the drift two of this project's last three documentation releases existed to
correct.

## An open question on a `done` issue must render honestly

`RFC 050 D5` holds that an **open question on a `done` issue** is not only
legal but *"the more useful of the two: it is how something is wrong with
finished work gets said."* **The screen must not hide it, contradict it, or
imply the issue should be reopened.** `RFC 050 §6` makes no claim about how an
issue is reopened, and neither may this unit.

## Acceptance criteria

1. **No occurrence of a *closed* word on any question surface.** Assert it over
   rendered output, not over source — `FR-TEAM-002`'s own lesson at
   `requirements.md:1207` is that a literal-string grep of `peisear-web` cannot
   see a message that arrives through a key. Report the method.
2. `cargo test -p peisear-i18n` passes with the new keys byte-pinned, as
   `tests/rendering.rs` does for existing strings.
3. `cargo test -p peisear-web --test issue_comments` passes, with a rendered
   assertion for each of the three states.
4. A rendered assertion that an **asked question on a `done` issue** appears on
   the issue page.
5. `cargo test -p peisear-web --test touch_target` and the overflow gate pass —
   any new control is a control these guards read. State which gate pages your
   change appears on.
6. `cargo test -p peisear-web --lib` passes, which includes `docs_scan` and
   `prose_scan` over the catalogue entry you added.
7. `cargo fmt --all -- --check` exit 0.

## Out of scope

Transitions and permissions — `QST-002`. Requirement entries — `QST-005`. No
mention affordance, no threading, no digest: `RFC 050 §6`.
