# VER-001 — the version it is running

**Series**: [`071`](./README.md). **Governing RFC**:
[`026`](../../accepted/026-the-instance-that-cannot-say-what-it-is.md) `§3`,
`§4.1`–`§4.5`. **Requirement**: `NFR-REL-012`, already written and reading
**`Specified`**. **Register**: `§10.67`, open.
**Status**: open, not started.

---

## §1 — what is wrong, measured

Measured 2026-11-30 against a real release build, on `127.0.0.1`:

| invocation | what happens |
|---|---|
| `peisear --version` | binds a port, serves, never exits — **124** under a 6-second timeout |
| `peisear --help` | the same |
| `peisear -V` | the same |
| `peisear -h` | the same |

No version, no help, no error, **and no warning that the argument was
ignored**. Static confirmation: **0** hits across `crates/` for `env::args`,
`args_os`, `clap`, `argh`, `structopt`, `lexopt`, `getopts`; **0** uses of
`CARGO_PKG_VERSION`.

**The defect is not the missing output. It is that a mistyped argument starts
a server**, which is the worst available behaviour because it looks like
success — and it is why `NFR-REL-012`'s acceptance has three clauses rather
than two.

**The harm is not developer convenience.**
`docs/operations/upgrade-runbook.md` tells the operator that *"CHANGELOG
entries for each version you skip should be read"*, against forward-only
migrations and a rollback that loses writes. That instruction cannot be
followed by anyone who does not already know which version they are on, and
the version is in no log, no endpoint and no flag — only in the archive
filename, which `tar xzf` discards.

## §2 — what already exists, so none of this is re-litigated

Read these before writing anything.

- **`crates/peisear/src/main.rs`** is `#[tokio::main] async fn main() ->
  ExitCode` matching on `run()`. Its own doc comment records why it returns
  `ExitCode` and prints `Display` rather than `Debug` (`FIV-001` round 2):
  so a carefully written error message reaches the terminal as the message
  and not as a struct dump. **Every failure in this file prints
  `eprintln!("Error: {e}")` and returns `ExitCode::FAILURE`.** One shape, and
  you will reuse it.
- **The startup log line** is a single `tracing::info!` with
  `database = %config.loggable_database_url()` and
  `addr = %config.bind_addr`, message `"starting peisear"`. The comment above
  it (`SEC-001` §1) records that the database URL is redacted **at the
  source** so that a future second startup line cannot reintroduce the leak.
  **That is why the version goes on this line and not on a new one.**
- **`crates/peisear/src/lib.rs`** is the facade crate's library — 63 lines,
  re-exports, one doctest. It is where a pure, testable function belongs
  (`NFR-MNT-001`).
- **`cargo test -p peisear`** is in `DEC-007`'s block **without `--lib`**, and
  `.github/CONTRIBUTING.md` explains why: it is the line that picks up the
  facade's doctest. **So unit tests you add to `crates/peisear/src/lib.rs`
  are already run by an existing command** — you are not adding a 43rd.
  Confirm that yourself rather than taking it from this document.
- **`resolve_env_filter()`** runs first in `main` today and **can fail**
  (`CFG-001`, `RFC 022` §3).
- **`dotenvy::dotenv()`** is called by `run()` (`WIZ-004`).

## §3 — the steps

**Step 1 — the decision, as a pure function in `crates/peisear/src/lib.rs`.**

Something of this shape, named as you see fit:

```rust
pub enum CliAction { Serve, PrintVersion, PrintHelp, Reject(String) }
pub fn cli_action<I, S>(args: I) -> CliAction
where I: IntoIterator<Item = S>, S: AsRef<str>
```

- It takes the arguments **after** the program name — the caller passes
  `std::env::args().skip(1)`, so the function never has to know about
  `argv[0]`.
- `--version` or `-V` → `PrintVersion`. `--help` or `-h` → `PrintHelp`.
- **No arguments at all → `Serve`.**
- **Anything else beginning with `-` → `Reject(that argument)`.**
- **Anything else not beginning with `-` → `Serve`**, unchanged. Today any
  such invocation starts the server, and this unit is not the place to start
  rejecting positional arguments nobody documents.
- If several are given, the **first** recognised one wins; say so in the doc
  comment, because it is a decision and not an accident.

This is the function that gets unit tests. `NFR-MNT-001` is the requirement
it satisfies, and it is why the logic does not live inline in `main`.

**Step 2 — perform it at the very top of `main`, before anything else.**

Before `resolve_env_filter()`, before the subscriber, before
`dotenvy::dotenv()`, before `Config::from_env()`. **`--version` must not be
able to fail for a reason unrelated to what it was asked** — if it ran after
`resolve_env_filter`, a bad `RUST_LOG` would break it, which is exactly the
class of defect this unit exists to close.

- `PrintVersion` → print to **stdout**, return `ExitCode::SUCCESS`.
- `PrintHelp` → print to **stdout**, return `ExitCode::SUCCESS`.
- `Reject(arg)` → print to **stderr** in this file's existing
  `eprintln!("Error: {e}")` shape, naming the unrecognised argument **and the
  two it does know**, and return `ExitCode::FAILURE`.

**`ExitCode::FAILURE` and not a `2`.** A usage-specific exit code is the
conventional choice elsewhere; this file has exactly one failure shape today
and *"simple and clean rules are preferred"* beats matching a convention from
tools this binary is not. If you think the distinction earns its keep,
escalate rather than add it.

**Step 3 — the version string.**

`env!("CARGO_PKG_VERSION")`, **not `option_env!`**. Cargo always sets it, and
a silent `unknown` is the failure this unit exists to end. Print it as
`peisear <version>` — the name, a space, the version, a newline, nothing
else — so it is greppable and so a reader who runs it in a pipe gets one
line.

**Step 4 — the log line gains one field.**

```rust
tracing::info!(
    version = %env!("CARGO_PKG_VERSION"),
    database = %config.loggable_database_url(),
    addr = %config.bind_addr,
    "starting peisear"
);
```

**First field, deliberately**: the thing an operator is scanning the log for
should not be behind the two fields that are already there.

**Step 5 — `--help`'s text, which `RFC 026` `§4.4` already settled.**

It prints, and nothing more:

1. one line saying what peisear is;
2. the two arguments it accepts, with one-line descriptions;
3. the URL it serves by default;
4. **one line pointing at `docs/getting-started/configuration.md`** for
   configuration.

**It does not list the environment variables.** `RFC 019`'s rule is that a
thing is stated once, in the document it governs, at a location the other
mentions point to, and `configuration.md` is that document. A `--help` that
listed them would be a second home that drifts from the first. **Do not
improve on this** — it is a decision, with a reason, taken by the owner's
acceptance.

Propose the exact wording; the architect reviews it. Keep it under a dozen
lines: a reader who needs more has the link.

## §4 — the tests, red before green

**Plant first.** The red state is today's binary, so this is the cheapest
plant this project has had:

1. **Before changing anything**, build and run all four invocations yourself
   and record what you see. You should reproduce exit 124 under a timeout
   with the server still answering. **If you do not, stop and escalate** —
   something differs between your tree and the measurement above, and that
   matters more than the fix.
2. **Unit tests on `cli_action`**, in `crates/peisear/src/lib.rs`'s own test
   module: each recognised flag, the empty case, a positional argument, an
   unrecognised `-` argument, and the several-arguments precedence rule you
   documented. These are the tests that make the decision checkable.
3. **An end-to-end assertion that no port is bound.** This is the clause a
   unit test cannot reach, and it is the one that was false. The existing
   model to follow is `test.yml`'s **Cases 1–7** for the first-run wizard,
   which drive the real binary (some under a pty) and assert on what it does.
   Add a case in that family: run the built binary with `--version` under a
   timeout, assert it **exits 0**, assert stdout contains the workspace
   version, and assert **nothing is listening** on the port it would have
   bound. Then the same for `--help`, and one for an unrecognised argument
   asserting a non-zero exit and the message on stderr.
   - **Derive the expected version from `Cargo.toml` in the step**, never
     hard-code it, or the case goes red at every release for the wrong
     reason.
   - `release.yml` already proves the binary can be run from an extracted
     archive; this is the same shape against the built binary.
4. **Re-run `DEC-007`'s full 42-command block** and quote the counts, per
   exit criterion 2. Expect the test count to rise by the unit tests you
   added; `cargo test -p peisear` is the line that will show them.

## §5 — the documentation this change makes wrong

**`docs/operations/upgrade-runbook.md`'s *Skipping versions* section.** It is
the file that carries the instruction this unit exists for, and it currently
gives the operator no way to follow it. Add the way: how to ask a binary
(`peisear --version`) and how to ask a running instance (the startup log
line). **Two sentences, in that section, no new section.**

**Nothing else.** `README.md`, `install.md` and `first-run.md` make no claim
about either flag today, so none of them is wrong — and `DOC-001` is already
editing two of those files, so adding to them here would collide with it.
Propose it if you disagree; do not do it silently.

## §6 — what is deliberately not in this unit

- **No `clap`, no argument-parsing crate** (`RFC 026` `§4.2`).
- **No `peisear version` subcommand** — there are no subcommands
  (`RFC 026` `§7`).
- **Nothing on `/health`** (`RFC 026` `§4.3`). It is anonymous.
- **No version in the interface** — the authenticated settings line is a
  separate proposal with i18n and `external-design.md` consequences
  (`RFC 026` `§7`).
- **No rejection of positional arguments.**
- **No change to `NFR-REL-012`'s status or `§10.67`'s state.** Those are the
  architect's at the cut, per `DEC-028`.

## §7 — escalate rather than decide

- If you find that handling the flags at the top of `main` cannot work
  because something earlier is load-bearing — say what, and stop.
- If `cargo test -p peisear` turns out **not** to run your unit tests, that is
  a `DEC-007` gap and an escalation: a test nothing runs is worse than no
  test, because it reads as cover (`§10.36`'s own class).
- If the end-to-end case cannot assert "nothing is listening" cleanly in the
  runner, say so with what you tried — **do not** replace it with an
  assertion that the process exited, which is the narrower claim and the
  reason this defect survived in the first place.
