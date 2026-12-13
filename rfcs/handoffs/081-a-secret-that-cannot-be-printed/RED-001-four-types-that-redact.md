# `RED-001` — Four types that redact

**Governing RFC**: [`rfcs/accepted/037-a-secret-that-cannot-be-printed.md`](../../accepted/037-a-secret-that-cannot-be-printed.md)
— `§2` is the list, `§3` the rule, `§4` the bounds.
**Series**: [`081`](README.md). `RED-002` depends on it.

## §1 — The four, with their measured locations

Re-verify each before you edit it; a line number is a claim.

| Type | Where | Field |
|---|---|---|
| `RegisterForm` | `crates/peisear-web/src/handlers/auth.rs:60` | `password` |
| `LoginForm` | `crates/peisear-web/src/handlers/auth.rs:102` | `password` |
| `SmtpConfig` | `crates/peisear-notify/src/config.rs:186` | `password` |
| `User` | `crates/peisear-core/src/lib.rs:18` | `password_hash` |

**Out of scope, named so you do not re-investigate**:
`peisear-web/src/css_scan.rs:356` `Violation.token` is a CSS token, not a
credential. `peisear-storage/src/users.rs:21` `UserRow` has no `Debug` to
fix. `peisear-notify/src/dispatch.rs:63` `DispatchContext` derives `Clone`
only — **leave it that way**; `RED-002`'s second rule is what keeps it that
way.

## §2 — The shape, which already exists in this repository

`peisear-web/src/config.rs:101` is the model:

```rust
impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("database_url", &self.loggable_database_url())
            .field("jwt_secret", &"[redacted]")
            .field("bind_addr", &self.bind_addr)
            .field("cookie_secure", &self.cookie_secure)
            .finish()
    }
}
```

**Follow it.** Drop `Debug` from the `derive` list, write the impl by hand,
name **every** field so a later field addition is a visible edit rather than
a silent omission, and print `"[redacted]"` for the secret. **Do not invent a
second marker spelling** — one project, one word.

**`User`'s field is a hash, not a plaintext password.** Redact it the same
way: an Argon2 hash is offline-attackable material, and a reader of a log
has no business with it either. **Do not** change what the field holds, what
it is called, or who can read it in code.

## §3 — What to watch for

- **`SmtpConfig` is `pub` in a published crate.** A hand-written `Debug` is
  not a breaking change; removing the trait would be. Keep the trait.
- **Check the derive list for each type before and after.** `Clone`, `Copy`,
  `Deserialize`, `Validate`, `PartialEq` and friends must survive untouched;
  only `Debug` moves from derived to hand-written.
- **`#[derive(Debug, Deserialize, Validate)]` on the forms also carries
  `Deserialize`** — the form still has to deserialise from the request body
  exactly as it does today, and `smoke.rs`'s registration tests are your
  check that it does.
- **Do not touch `Display`** unless one of these types implements it. If one
  does, it falls under the same rule and you should say so in your report.

## §4 — How to prove it

1. **A test per type** asserting that formatting it with `{:?}` does **not**
   contain a marker secret and **does** contain the redaction marker. Put
   them where that crate's own unit tests live — `peisear-notify` and
   `peisear-core` have their own `--lib` suites, and
   `crates/peisear-web/tests/` may not gain a new file (`dec_007_fs_scan`).
   **Assert both halves**: a test that only checks the absence of the secret
   would pass on an empty string, which is `§10.36`'s entire subject and the
   reason the capture test it backs has a population floor.
2. **The existing suites stay green**: `cargo test --workspace --locked --
   --test-threads=1`, real exit code, counted with the runner.
3. **`cargo clippy --workspace --all-targets -- -D warnings`** — a
   hand-written `Debug` is where `clippy` has opinions.
4. **Say what the production path does now**: run the binary once and confirm
   the startup lines still read as they did. `SmtpConfig::log_startup` names
   four fields individually and must keep doing exactly that.

## §5 — Bounds

- **No behaviour a user can observe changes.** No route, no screen, no
  hashing, no session.
- **Do not touch the capture test** (`smoke.rs:499`) or its sibling at `:848`.
- **Do not add the scan here.** That is `RED-002`, deliberately a separate
  unit so the scan is written against a tree it can be planted against rather
  than alongside the code it is meant to judge.
- **Do not edit `docs/specification/`.** That is `RED-003`.
