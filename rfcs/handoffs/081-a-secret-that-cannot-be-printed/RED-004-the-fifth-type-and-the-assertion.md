# `RED-004` — The fifth type, and the assertion the scan owes

**Governing RFC**: [`rfcs/accepted/037-a-secret-that-cannot-be-printed.md`](../../accepted/037-a-secret-that-cannot-be-printed.md)
— `§2a` is the correction this unit repairs, `§3` the rule, `§6` the check.
**Series**: [`081`](README.md). **`RED-003` waits on this one.**

*Opened 2026-12-14 at `RED-002`'s review, which asked whether the remedy
should follow immediately or wait. It follows immediately, and it brings the
assertion with it — because those two are one thing, not two.*

## §1 — The fifth type

`crates/peisear-web/src/handlers/settings.rs:172` `ChangePasswordForm`:
`current_password`, `new_password`, `confirm_password`, all `String`, under
`#[derive(Debug, Deserialize, Validate)]`.

**`RED-001`'s remedy, applied identically** — drop `Debug` from the derive,
hand-write it naming **every** field, print `"[redacted]"` for all three.
One test, **both halves asserted** (marker absent, marker present), in the
same place `RED-001` put its two (`handlers/`'s own inline `#[cfg(test)]`
module; no new file under `crates/peisear-web/tests/`).

**Three fields, three distinct markers in the test** — a test that only
proves one of the three is redacted would pass while two leaked.

## §2 — The assertion, which is the real subject

`the_real_tree_scan_runs_without_panicking` must become an assertion that
`violations(&real())` is **empty**. `RED-002` was right not to write it
while the tree was dirty, and right to say so in a doc comment rather than
loosen the check. **Once `§1` lands, the reason is gone.**

- Keep `the_real_tree_has_a_non_empty_population` — the population floor is
  what stops the new assertion from passing on an empty scan.
- **Do not** add an allow-list entry for `ChangePasswordForm`. The
  allow-list is for things that are not secrets; this is three of them.
- Name the new test so it says what it asserts, and leave the old doc
  comment's history in a sentence: a reader should be able to see that this
  test was once deliberately not an assertion and why it is one now.

**Then plant once more**: with the assertion in place, put `Debug` back on
`ChangePasswordForm` and show **the real-tree test** fail — not just the
rule-logic tests. That is the proof that the check now guards the tree
rather than only its own fixtures.

## §3 — Proof

1. `cargo test -p peisear-web --lib` — real exit code, counted with the
   runner. It should be **321** (317 + three field assertions folded into
   one test, plus the renamed real-tree test) — **do not trust that
   arithmetic, report what the runner says.**
2. The plant in `§2`, with the restore by file copy and the tree shown clean
   after.
3. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D
   warnings`, and `cargo test --workspace --locked -- --test-threads=1`.
4. **Confirm `§1`'s type has no `{:?}` call site** before and after, so the
   report can repeat `RFC 037 §1`'s claim honestly rather than inherit it.

## §4 — Bounds

- **No other production change.** If the scan finds a sixth type while you
  work, **report it and stop** — a second surprise deserves its own round and
  its own measurement, not a quiet extra commit.
- **No change to `docs/specification/`** — `RED-003`'s subject, now
  unblocked by this unit.
- **No change to the scan's rules.** The rules are right; only the real-tree
  test changes.
