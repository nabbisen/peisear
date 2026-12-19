# Changelog

All notable changes to peisear are documented in this file. **This file holds
the current series only**; older series are archived under
[`changelog/`](changelog/) and linked at the end. How release notes are written
and found is in
[`docs/development/changelog-and-releases.md`](docs/development/changelog-and-releases.md).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.80.0] — 2026-12-19

**Two defects here were found by measuring something the code appeared to
say, and the measurement disagreed both times.** If you configure SMTP,
**upgrade**: on `0.79.0` and earlier, a mail host that accepts a TCP
connection and then goes quiet — a firewall `DROP`, a hung server — stalled
*every* notification for *every* user on that process, because nothing in
the send path had a timeout at all; and with the `mariadb` or `postgres`
feature built against a TLS mail host, the first send **panicked the
dispatcher** on a rustls provider that was never installed. Both are fixed.
If you do not configure SMTP, neither reached you, and the rest of this
release is a redaction hazard closed while it was still cheap, three
documentation pages that now answer *which storage?*, and a test suite whose
red runs name their own cause.

### Fixed

- **A notification is no longer withheld because the mail host went quiet.**
  The in-app notification — the row this product's interface renders, and
  the only channel enabled by default — is now written **before** any email
  is attempted, and an email send is given **10 seconds** for the whole
  exchange before it is abandoned and logged. Measured before it was
  believed: against a listener that accepts the connection and sends
  nothing, **no notification completed at all** in three trials at 15
  seconds, and one at 90 — the architect's reading of the code had assumed
  the send returns and the row followed late, and it does not. A single
  timeout alone would not have fixed this, because `in_app` delivery is
  itself a no-op whose whole substance *is* that row.
- **A TLS mail host no longer panics the notification dispatcher.** Two
  rustls crypto providers were reaching the build — `aws-lc-rs` through the
  SMTP client's defaults, `ring` through `sqlx` — and rustls 0.23 panics
  when two are present and none was installed explicitly. The build now
  resolves **one** provider, `ring`, on every feature combination including
  `mariadb`, and a check fails the suite if a second ever returns. Both TLS
  modes were affected, implicit and STARTTLS alike: the first review of this
  defect judged that STARTTLS users might never trigger it, and that was
  wrong — both paths build the same client config.
- **A test fixture now owns its own pool and its failures say why.** The
  fixtures borrowed production's SQLite pool settings, so a red CI run
  reported *"pool timed out while waiting for an open connection"* and could
  not distinguish a slow runner from a full `/tmp`. A long-standing flake in
  the password-capture test was **reproduced first and then repaired** —
  9.1% over 55 runs at default parallelism, 0 of 40 in isolation — and the
  cause was a process-global `tracing` interest cache, not the product.

### Security

- **Six types stopped being one careless `{:?}` away from a log line.**
  None was leaking today; closing a hazard while it is still cheap is the
  point, the same reasoning `0.50.0` applied to the database URL and the
  session-signing key. `Config` (`jwt_secret`), `SmtpConfig` (`password`),
  `User` (`password_hash`), `RegisterForm`, `LoginForm` and
  `ChangePasswordForm` (`password` fields) no longer derive `Debug` — each
  now hand-writes it, printing `[redacted]` in the credential's place.
  `SmtpConfig` is `pub` in a crate this project publishes: a downstream
  consumer's own `tracing::debug!(?config)` would have printed an
  operator's SMTP password, and can no longer. A standing check now fails
  the suite if a seventh such type ever derives `Debug` again, by field
  name or by holding one of these types directly. **What this does not
  change**: a handler that formats a raw `String` it was handed is
  outside what a type's own `Debug` can prevent — the capture test that
  already watches for exactly that stays in place, unretired.

### Documentation

- **The README now answers *which storage?* before a visitor has to guess.**
  It assumed SQLite throughout, which is the right default for a minimalist
  start and the wrong assumption for anyone running a full service on an
  RDBMS. A new section names all three backends, says which one the
  published artefacts are built with — **SQLite only**, which is the part a
  reader could previously discover only by having a build fail — and links
  the PostgreSQL procedure.
- **One page now owns the multi-instance answer.** *"Can I run two
  instances?"* was answered in three places and the operations page's own
  lead paragraph still described a shipped notification dispatcher as future
  work. The answer is now measured rather than reasoned: with two processes
  against one database, **3 of 3** metrics snapshots and **10 of 10** user
  snapshots duplicated, and the answer is to run one process and accept the
  restart window.
- **The SMTP section says what happens when a mail host misbehaves**, not
  only what happens when SMTP is unset — the two guarantees this release
  added are now where an operator configuring mail will read them.

### Internal

- `NFR-SEC-009` is recorded on **six named tests**, one per redacted type,
  rather than on the *"at least one automated test"* this project's own
  status vocabulary would have accepted.
- Appendix A's Security row and non-functional total are re-summed from each
  entry's governing status rather than incremented, and re-derived a second
  time at this cut.
- **These release notes start a new series, so the previous ten move out.**
  `0.70.0` to `0.79.0` are now in
  [`changelog/0.70-0.79.md`](changelog/0.70-0.79.md), moved word-for-word —
  **956 lines, ten sections**, verified by SHA-256 against the text removed
  rather than by eye, **identical but for one link target**: `0.70.0`'s own
  note pointed at `changelog/0.60-0.69.md`, which from inside `changelog/`
  resolves nowhere, so the href is repointed and the prose left alone —
  exactly the adjustment `0.70.0`'s own archive made in its turn. This file
  holds `0.80.0` onward.
- Both specifications' `Amended` fields were **one release stale** going into
  this cut — each read `0.78.0` while `0.79.0` had amended it, and
  `requirements.md` said in the same header that the field moves when
  something is amended. Both are corrected, with `0.79.0`'s amendments
  recorded rather than skipped.

### What this release does not do

- **It does not close `NFR-REL-004`.** The full suite still passes
  single-threaded, so the command a reader is told to run and the command CI
  runs are not yet the same. The unit that would have measured what the pin
  buys is deferred, and the requirement stays `Partial` with its reason
  restated rather than closed at a cut.
- **It does not close the password-capture test's sibling.** A ≈2.3%
  residual flake remains in one sibling test, named rather than quietly
  retried; no test was deleted, `#[ignore]`d, retried or quarantined to make
  this suite green.
- **It does not stop a handler from formatting a raw `String` it was
  handed.** That is outside what a type's own `Debug` can prevent, and the
  capture test that watches for exactly that stays in place, unretired.
- **It does not fix the documentation site's deployment.** `Docs` runs have
  been queueing behind a GitHub Pages deployment stuck in `waiting` since
  2026-11-21, so the published site is behind this release. The repository
  setting that would clear it is the owner's, not this release's.

## Earlier series

Older release notes are archived, one file per series of ten minor
versions:

- [0.70 to 0.79](changelog/0.70-0.79.md)
- [0.60 to 0.69](changelog/0.60-0.69.md)
- [0.50 to 0.59](changelog/0.50-0.59.md)
- [0.40 to 0.49](changelog/0.40-0.49.md)
- [0.30 to 0.39](changelog/0.30-0.39.md)
- [0.20 to 0.29](changelog/0.20-0.29.md)
- [0.10 to 0.19](changelog/0.10-0.19.md)
- [0.1 to 0.9](changelog/0.1-0.9.md)
