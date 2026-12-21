# `CTR-001` — the argument nobody is told about

Unit of series [087](README.md), governed by
[`RFC 043 §5.1`](../../accepted/043-the-contract-the-product-states.md).
**First unit. No dependency.**

## The defect, and what is *not* the defect

`crates/peisear/src/main.rs:73` prints, when an unrecognised **option**
arrives:

> `Error: unrecognised argument {arg:?} -- peisear accepts --version/-V and --help/-h`

**That sentence is a complete enumeration**, and `crates/peisear/src/lib.rs`
enforces it only for arguments beginning with `-`:

```rust
_ if arg.starts_with('-') => return CliAction::Reject(arg.to_string()),
_ => {}
```

A positional argument falls into `_ => {}`, is **discarded**, and
`cli_action` returns `Serve`. So `peisear /etc/peisear.toml` **starts a
server that read nothing from that file and said nothing about it.**

**The behaviour is not the defect and you must not change it.** `RFC 026
§4.2` decided it deliberately — *"anything that is not a leading `-` is left
alone, so no existing invocation changes behaviour"* — and separately
**rejected** a subcommand space. **No subcommands. No config-path argument.
A positional still serves.** If you find yourself wanting to refuse a
positional, stop and report instead.

## What to change

**Two things, and the second is the one that matters.**

1. **The message stops claiming an enumeration.** It is refusing an
   **option**, so it should say so and name the two options it accepts
   without implying they are the whole of what `peisear` takes. The exact
   wording is yours; it must not read as *"these are the only arguments
   peisear accepts"*, because that is false.
2. **An ignored positional is reported.** `CliAction::Serve` carries the
   arguments that were ignored, and `main` logs one line per ignored
   argument beside `starting peisear`. **The server still starts.**

**Why 2 is in the unit**: a user who passes a config path never sees the
refusal message — they see a server that started as if they had typed
nothing. **Fixing only the sentence would be fixing the part that is easy to
prove.**

## Shape, and one thing to get right

Put the ignored arguments **on the variant**, not in a `println!` inside
`cli_action`:

```rust
pub enum CliAction {
    Serve { ignored: Vec<String> },   // or an equivalent you can justify
    …
}
```

**Why**: `cli_action` is a pure function with its own test module
(`lib.rs:111`), and the proof this unit owes is *the ignored set as a value*.
A log line emitted from inside `cli_action` would need log capture to test —
and this project already carries one flaky log-capture test
(`smoke.rs`'s `a_distinctive_password_never_reaches_storage_or_logs`,
`ROADMAP.md`'s own `FIX-004`), which is reason enough not to add a second.

**`main.rs:59`'s `args_os()` and `to_string_lossy()` stay exactly as they
are.** Its comment explains why: `args()` panics on non-Unicode, and the
lossy conversion means *"a malformed flag is still refused by name and a
malformed positional still serves, exactly as documented -- neither
panics."* **That sentence must stay true after your change** — a malformed
positional now also gets reported, which is the only difference.

## This changes a published API

`CliAction` is `pub` in the `peisear` crate, which **is published to
crates.io**. Adding a field to `Serve` is a breaking change for anyone
matching on it. **Say so in your report**; the architect writes the changelog
entry under *Changed — API*, as `0.82.0` did for `peisear-storage`'s two
search functions. **Do not edit `CHANGELOG.md` yourself.**

## Proof required

In `cli_action`'s own test module:

- a single positional is ignored **and reported**;
- several positionals are **all** reported, in order;
- a positional **after** a recognised option still yields that option's
  action (`peisear --version foo` prints the version) — check the current
  behaviour first and preserve it;
- a non-Unicode byte sequence **serves and is reported**, and does not panic
  — the case `main.rs:51`'s comment already names;
- the existing cases (`no_arguments_serves`, the flag refusals) still pass
  **unedited**. If one needs editing, that is a behaviour change: stop and
  report.

**No test asserts the message's exact wording.** `RFC 043 §6` is explicit:
pinning a sentence's characters is a claim nobody reads, which is
`RFC 041`'s rule applied to this unit's own proof.

Then: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D
warnings`, the full workspace suite (**waited on inside your own session**,
the verdict read from `test result:` lines and not an exit status), and CI
green **per job** on your commit.

## Deliverable

A commit of your own, pushed, plus a review-request package at
`.git-exclude/review-request/CTR-001-the-argument-nobody-is-told-about/README.md`
reporting: the change, the wording you chose and why, the ignored-set shape,
the test cases with their results, the gate output, and **the fact that
`CliAction` is a published type**.
