# LOG-001 — the field a tool can match

**Series**: [`072`](./README.md). **Governing RFC**:
[`027`](../../accepted/027-the-upgrade-an-operator-can-actually-follow.md)
`§1.1`, `§3`, `§4`. **Release**: `0.74.0`.
**One commit**, per exit criterion 1.

---

## §1 — what is wrong, measured

`upgrade-runbook.md:189–191` tells an operator to find the version of a
running instance by checking *"the `version` field on its own startup log
line."* Measured on the **released** `0.73.0` binary — not a debug build —
in an empty directory with a scratch database and stdout redirected to a
file:

```
lines carrying ESC bytes:            5
grep -c 'version=0.73.0' out.log:    0
first line, escapes made visible:
  ^[[2m2026-12-02T21:54:19.292974Z^[[0m ^[[32m INFO^[[0m ^[[2mpeisear^[[0m^[[2m:^[[0m
  starting peisear ^[[3mversion^[[0m^[[2m=^[[0m0.73.0 ^[[3mdatabase^[[0m^[[2m=^[[0m...
```

`version` is wrapped in `ESC[3m…ESC[0m` and the `=` in `ESC[2m…ESC[0m`, so
the string the runbook names is never contiguous. **Re-run this yourself
before you fix it**, so you know what red looks like here — it is the whole
point of `§4`.

**Three supporting facts, each measured 2026-12-03**: the workspace has **0**
`with_ansi` call sites; `tracing-subscriber` is pinned at **0.3.23** and its
`fmt()` does **not** detect a terminal; the log is on **stdout** — 6 lines to
stdout, 0 to stderr, in the same probe.

## §2 — the change

`crates/peisear/src/main.rs`, the subscriber (one line added, currently
line 94):

```rust
tracing_subscriber::fmt()
    .with_env_filter(env_filter)
    .with_ansi(std::io::stdout().is_terminal())
    .init();
```

`use std::io::IsTerminal;` is **already imported** in that file — it is what
`main.rs:203` uses for the wizard. Do not add a second import and do not
move the existing one.

## §3 — the predicate, and why it is not the one this project already has

**There is prior art and it answers a different question. Read this before
you write the line.**

`TTY-001` (series `052`, *the terminal nobody is reading*) settled the
predicate for *can anyone answer a prompt*:
`stdin.is_terminal() && is_foreground`. The foreground check exists because
**a background job still has `is_terminal == true` on Unix**, so stdin alone
would have made a backgrounded instance sit waiting at a prompt nobody could
answer. `wizard::can_prompt` holds that logic and `main.rs:203` calls it.

**The colour question is not that question.**

- It is about **stdout**, because that is the stream the log is written to.
  `TTY-001`'s is about **stdin**, because that is the stream an answer would
  arrive on.
- **No foreground check belongs in it.** If an instance is backgrounded with
  stdout still attached to a terminal, a person is looking at that terminal
  and colour is correct. If it is backgrounded with output redirected — the
  ordinary case — stdout is not a terminal and the rule already says plain.
  Adding `is_foreground` here would remove colour from a case where it helps
  and change nothing in the case that matters.

**So the two predicates stay separate**, and `can_prompt` is not touched,
extended, generalised or called from the subscriber. **If you think they
should share code, stop and escalate** — the series README makes that an
escalation rather than a judgement call, because a single "is this a
terminal" helper serving two different questions is exactly the kind of
tidiness that makes the next change wrong.

## §4 — the plant, red before green, in this order

The red state is the build you have now, which is why this is the easiest
plant the series gets. **Do not reverse these steps.**

1. **Edit Case 6 first**, in `.github/workflows/test.yml`: delete the
   ANSI-stripping `sed -r 's/\x1B\[[0-9;]*[a-zA-Z]//g'` from the pipeline and
   assert the raw string instead — `grep -F "version=$EXPECTED"` against the
   captured log, with `$EXPECTED` still derived from
   `grep -m1 '^version' Cargo.toml` as it is today.
2. **Run that case against the unchanged binary and watch it fail.** Capture
   the failure. A rule nobody has seen fail is not evidence in this project.
3. **Then make the `§2` change.**
4. **Run Case 6 again and watch it pass**, on a real runner, not only
   locally — `test.yml` is a CI gate's own source, so the gate has to run.
5. **Re-run the whole `test-cli-flags` job**: all seven cases must stay
   green. Cases 1, 3 and 5 background the process and poll the port; Case 7
   feeds a non-UTF-8 argument. None of them should be affected, and
   confirming that is part of the unit.

**Report both runs** — the failure from step 2 and the pass from step 4 —
with the job's own output, in the review request.

## §5 — what must not change

- **The log's content.** `version` stays the **first** field,
  `DEFAULT_FILTER` is untouched, no field is added, removed or reordered.
  `RFC 026` `§4.1` decided what the line says five days ago and this unit
  does not reopen it.
- **The stream.** Nothing moves to stderr; the probe measured 0 lines there
  and that stays true.
- **No `NO_COLOR`, no `--no-color`, no configuration variable.** `RFC 027`
  `§6` names all three as considered and deliberately not taken: `is_terminal`
  covers the entire measured harm, and a second rule earns its place when
  something is measured that the first cannot answer. Adding one here is new
  scope.
- **No new dependency.**
- **`requirements.md`.** `NFR-REL-012`'s acceptance gains its matching clause
  **at the cut, by the architect** (`DEC-028`). Do not edit the register.

## §6 — what to hand back

One commit. In the review request, state:

1. The red run from `§4` step 2 and the green run from step 4, quoted from the
   job rather than described.
2. The seven `test-cli-flags` cases' outcomes after the change.
3. `cargo fmt --all -- --check` and both `clippy` invocations (default
   features, and `--no-default-features --features postgres`), exit codes
   read directly rather than through a pipe — `cmd; echo $?`, never
   `cmd | tail -1; echo $?`, which reports `tail`'s status and has hidden a
   failure in this project before.
4. The `DEC-007` block's own totals, quoted from the runner.
5. Anything in this document whose number you re-derived and found different.
