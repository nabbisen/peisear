# `RED-002` — The scan is the deliverable

**Governing RFC**: [`rfcs/accepted/037-a-secret-that-cannot-be-printed.md`](../../accepted/037-a-secret-that-cannot-be-printed.md)
— **`§6` is this unit**, and its last paragraph is why the unit exists:
*without it this RFC buys one afternoon's tidiness and the next struct
reintroduces the hazard.*
**Series**: [`081`](README.md). **Depends on `RED-001`.**

## §1 — Two rules, and the second is the one that was nearly missed

**Rule 1 — by field name.** A `struct` with a field whose name matches a
credential pattern must not appear under a `#[derive(…)]` that includes
`Debug`. False positives get an explicit, commented allow-list entry naming
the type and the reason. `css_scan::Violation` (`token`, a CSS token) is the
one known entry; **derive the rest yourself rather than trusting this list.**

**Rule 2 — by type.** A registry names the secret-bearing types — `Config`,
`SmtpConfig`, `User`, `RegisterForm`, `LoginForm`. Then:

- **no struct holding a field of a registered type may derive `Debug`**, and
- **every registered type must have a hand-written `Debug`** — that is, must
  not appear in a `derive` list containing `Debug`.

**Rule 1 alone is not enough, and the proof is in the tree**:
`peisear-notify/src/dispatch.rs:63` `DispatchContext` is `pub`, holds
`Option<SmtpConfig>`, and derives `Clone` only. A field-name scan sees
nothing there — not today, and not on the day somebody adds `Debug` to it.
**A transitive holder is the realistic way this hazard comes back.**

## §2 — Where it goes

With this project's other source scans in `crates/peisear-web/src/`, as a
module in the `--lib` target, following whichever of `spec_scan`,
`css_scan` or `dec_007_fs_scan` is the closest fit in shape. **Read one of
them before designing yours** — they already solve walking the tree, the
`repo_root()` question and the pure-function-plus-`real()`-input split this
project prefers, and matching them is cheaper than inventing a fourth style.

**Follow the separation those modules use**: a pure `violations(input) ->
Vec<String>` over data, plus a thin `real()` that reads the filesystem. It is
what makes a scan testable without planting on the real tree, and
`entry_criterion_scan.rs` is the shortest example.

## §3 — How to prove it, and a planted regression is required

1. **The scan is green on the real tree** after `RED-001`.
2. **Plant each rule separately and show it goes red**:
   - put `Debug` back into one redacted type's derive list → rule 2's second
     half fires;
   - add `Debug` to `DispatchContext`'s derive list → **rule 2's first half
     fires, and rule 1 does not** — show both results, because that contrast
     is the argument for having two rules at all;
   - add a `password: String` field to some struct that derives `Debug` →
     rule 1 fires.
   **Restore by file copy** after each, and show the tree clean.
3. **Unit tests over the pure function** for the cases above, so the rules
   are checked without planting on the real tree each time.
4. **The allow-list is non-vacuous**: show what happens when its one entry is
   removed — rule 1 must fire on `css_scan::Violation`. An allow-list nobody
   has seen fire is an allow-list that might be matching nothing.
5. `cargo test -p peisear-web --lib`, `fmt`, `clippy --workspace
   --all-targets -- -D warnings`: real exit codes, counted with the runner.

## §4 — What to be careful about

- **A regex over source text is a blunt instrument.** Say in your report what
  your scan cannot see — a secret in a field named `value`, an enum variant,
  a tuple struct, a type alias, a field of a type that holds a registered
  type *two* levels deep. `RFC 037 §8` already admits the family; your report
  should name the specific blind spots your implementation has, and they are
  a finding, not a failure.
- **Do not make the registry clever.** A literal list with a comment per
  entry beats inference, because the next reader has to trust it at a glance.
- **Do not let the scan pass by matching nothing.** Every rule needs a
  positive case in its tests, not only a negative one — the population-floor
  lesson (`§10.36`) applies to scans exactly as it does to assertions.

## §5 — Bounds

- **No production behaviour changes in this unit at all** — it adds a check.
- **Do not edit `docs/specification/`** (that is `RED-003`), and do not move
  `NFR-SEC-009`'s status yourself; report that the scan exists and let
  `RED-003` record it.
- **No new file under `crates/peisear-web/tests/`** (`dec_007_fs_scan`).
