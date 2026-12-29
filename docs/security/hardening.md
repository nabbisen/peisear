# Security Hardening Notes

What peisear defends against by default, and what the operator is
expected to handle.

This document is about the **architectural and operational security
posture** of peisear. For reporting a vulnerability in peisear
itself, see [`.github/SECURITY.md`](https://github.com/nabbisen/peisear/blob/main/.github/SECURITY.md) (on
GitHub; outside this book).

## Threat model

peisear is a small self-hosted application. The threats it takes
seriously:

- **External attackers** accessing the HTTP endpoint (SQLi, XSS,
  CSRF, session hijacking, enumeration).
- **Local users on a shared host** with shell access (mitigated by
  the systemd hardening directives, **and since `0.78.0` by peisear
  itself**: `NFR-SEC-008` keeps credentials out of `argv` in every
  documented procedure, so a local `ps` cannot read one there).
- **A lost or compromised session token** (mitigated first by
  **logout, which revokes the session server-side** — `SES-001`,
  `handlers/auth.rs`'s `advance_session_generation` call invalidates
  every outstanding token for that session immediately, not just the
  one presented — and, if the secret itself is suspected
  compromised, by rotating `JWT_SECRET`, which invalidates every
  session at once).

Threats it does **not** try to handle on its own:

- **TLS termination.** Put a reverse proxy in front of peisear in
  production. **`BIND_ADDR` defaults to `127.0.0.1:3000`** (`RFC 017`
  §5, `0.53.0`) — loopback, so an otherwise-untouched instance behind a
  reverse proxy is not also reachable directly on port 3000,
  **bypassing the proxy and with it the TLS termination and rate
  limiting this section delegates to it.** The one place an open bind
  is correct is the container image, which sets
  `BIND_ADDR=0.0.0.0:3000` itself because the host's own port mapping
  is the boundary there. *Amended 0.53.0: the default changed from
  `0.0.0.0:3000` to `127.0.0.1:3000` — see the `0.53.0` changelog entry
  for the remedy if you relied on the previous default to reach an
  instance from another machine.*
- **Rate limiting.** Configure at the proxy (`limit_req_zone` in
  nginx, equivalents in HAProxy / Envoy / Caddy).
- **DDoS absorption.** Not peisear's job.
- **Data at rest.** `data/app.db`, its `-wal` and `-shm` siblings, and
  every backup taken from it are not encrypted by peisear.
  **Anything that can read that file has every user's personal
  sustainability data** — the load, rhythm and WIP figures
  `NFR-PRIV-001`'s inventory restricts to the person they describe —
  in the clear, on disk. **The control is volume encryption**: LUKS,
  `dm-crypt`, or your cloud provider's encrypted volume, applied
  underneath the database file rather than inside it. **Declined, on
  the record** (owner, 2026-10-11): database-level encryption.
  SQLCipher is a driver-stack change underneath `sqlx`; column-level
  encryption would break the equality comparisons the personal
  metrics are computed from (`NFR-CONC-002`'s own `updated_at`
  comparison is one of them). **This does not change with
  PostgreSQL or MariaDB** — neither core PostgreSQL nor MariaDB's
  own community build offers transparent data encryption, so volume
  encryption is the control on every backend peisear can be built
  against. This
  bullet documents a gap and names its mitigation; it is not a claim
  that peisear protects data at rest on its own.

## What peisear does

### SQL injection

All database access uses parameter binding through sqlx — bare `?`
placeholders in the source, rewritten per dialect (`$N` on
PostgreSQL, left as bare `?` on SQLite and MariaDB). `NFR-SEC-001`'s
requirement is narrow and exact: *"String interpolation **of user
input** into SQL MUST NOT occur"* — not an absence of interpolation
as such. Five `peisear-storage` files build query text with
`format!`, but only to splice in a **dialect-selected static
predicate**, never user data; `placeholder_order`
(`crates/peisear-storage/src/placeholder_order.rs`) is a standing
guard that every production query's placeholders still read
left-to-right as bare `?`, with `dialect.rs` itself excluded by name.

### XSS

Leptos's `view!{}` macro HTML-escapes every string interpolation by
default. User-controlled content (project names, issue titles,
descriptions, email addresses) is safe the moment it flows through
any component.

Five shipped scripts are hand-written JS, not one — `search.js`
(loaded on every page), `board.js`, `calendar.js`, `dm.js` and
`plan.js`. Four of the five (`board.js`, `calendar.js`, `dm.js`,
`plan.js`) read data from `data-*` attributes or `.textContent`,
never building an HTML or JS string from it. `search.js` is the
exception: it builds the typeahead dropdown's markup and assigns it
via `innerHTML`, so every interpolated value is passed through its
own `escapeText`/`escapeAttr` first — belt-and-braces on top of the
`/api/search` response already being safely serialised, per the
comment at its own call site. None of the five emits user content
into a JavaScript code position (`eval`, `new Function`, or a string
later executed as code).

### CSRF

All state-changing routes are `POST` and require the `it_session`
cookie. That cookie is set with `SameSite=Lax`, which means the
browser does **not** send it on cross-site non-navigation requests.
Combined with the lack of a wildcard CORS policy, this closes the
classical cross-site form-submission attack.

If you run peisear under a scheme that weakens this (e.g. wrapping it
in an iframe from a different origin), you're outside the
defaults' safety net.

### Password storage

Argon2id via the official `argon2` crate, with the crate's default
parameters (19 MiB memory, t=2, p=1). Salts are generated per hash
with `OsRng`. The hash is stored alone (no pepper), so rotating the
`JWT_SECRET` does not require a password rehash.

### Session cookies

The `it_session` cookie carries a JWT signed with `JWT_SECRET`:

| Attribute | Value |
|---|---|
| `HttpOnly` | always |
| `SameSite` | `Lax` |
| `Secure` | when `COOKIE_SECURE=1` |
| `Path` | `/` |
| `Max-Age` | 7 days |

The JWT payload contains `{ sub: user_id, email, iat, exp, ses }` —
`ses` is the session generation the token was issued under
(`SES-001`, `RFC 024` §4.3). On every authenticated request, peisear
re-fetches the user row from the database — so deleting a user
invalidates their sessions immediately, without waiting for the JWT
to expire.

### Timing-attack mitigation on login

If the submitted email doesn't match any user, peisear **still**
performs an argon2id verification against a fixed dummy hash. This
equalises the response time between "wrong password" and "no such
user", so an attacker can't enumerate registered email addresses by
looking at response latency.

### Access control at the query level

All mutations scope by `(owner_id, project_id)`. For example:

```rust
// From peisear-storage::projects::update_guarded, which projects::update calls
let query = format!(
    r#"
    UPDATE projects
    SET name = ?, description = ?
    WHERE id = ? AND owner_id = ?
      AND {}
    "#,
    crate::dialect::stale_guard(5)
);
```

Even if a handler forgot to verify ownership, the query would simply
affect zero rows — that's defence against a forgetful handler. But
the adversary this scoping actually matters against is the
**authorised colleague**: a logged-in team administrator whose UI
never offers another member's project, but whose browser can still
be pointed at any id. `NFR-PRIV-003` — *"No route, UI or API, MUST
exist by which an administrator can read another member's personal
data"* — is the requirement this satisfies, backed by `NFR-PRIV-004`
(the API, not the UI, is the security boundary), `NFR-PRIV-005`
(storage functions verify identity themselves, not only the handler)
and `NFR-PRIV-008`'s automated authorisation regression tests.

### Error surface

`AppError::Internal`, `AppError::Database`, and related variants
render a generic "An internal error occurred" to the client while
logging the detail at `tracing::error!` level internally. Database
errors never leak table names, constraint names, or row contents to
the HTTP response.

### No credential in `argv`

`NFR-SEC-008`: no procedure this project documents for operators may
place a password, token, or a URL containing one, in a command's
arguments — `argv` is readable by any other local user via the
process table. `backup.md`'s PostgreSQL and MariaDB sections both
supply the database password through an environment variable
(`PGPASSWORD`) rather than embedding it in the command line,
confirmed directly via `strace -e trace=execve` against a real
server, for both the dump and restore commands and for both a
password-bearing and a password-less `DATABASE_URL`, not inferred
from reading the script.

### Secrets are not printable

`NFR-SEC-009`: a type holding a credential in plaintext, or a hash of
one, must not expose it through `Debug` or `Display` — and where
printing it at all is unavoidable, the implementation prints a
redaction marker instead of the value. Five types carry a hand-written
redacting `Debug`: `Config` (`jwt_secret`), `SmtpConfig` (`password`),
`User` (`password_hash`), `RegisterForm`/`LoginForm` (`password`), and
`ChangePasswordForm` (`current_password`, `new_password`,
`confirm_password`). `secret_debug_scan` asserts over the whole tree
that no sixth type exists without the same treatment.

## What the operator does

### TLS

Terminate TLS at a reverse proxy. Set `COOKIE_SECURE=1` so the
session cookie is only sent over HTTPS. Set HSTS at the proxy.

### `JWT_SECRET` hygiene

**Generated automatically; there is nothing to set.** `RFC 017` §4
(`0.53.0`): on first run, if `JWT_SECRET` is unset, peisear generates
32 random bytes, writes them to a file named `jwt_secret` beside the
database file (`mode 0600` on Unix — Windows has no equivalent
permission bit to set, so the file relies on the filesystem's own
default ACL there), and reuses that file on every later run. Losing
the file logs out every existing session, the same consequence as
rotating a manually-configured secret.

**The file must be backed up with the database.** `NFR-CMP-003`'s
backup unit is the database's own directory, not just the `.db` file —
see [`../operations/backup.md`](../operations/backup.md). A restore
that brings back the database without the key file it was running
against still works (a new key is generated on the next start), but
invalidates every session that existed at backup time.

**This whole generated-file mechanism is the SQLite backend's.**
`NFR-CMP-003` is scoped to it explicitly as of 0.56.0. PostgreSQL and
MariaDB have no database file to generate a key beside — `JWT_SECRET`
MUST be set explicitly on either, or the server refuses to start; see
[`../operations/scaling.md`](../operations/scaling.md).

**Setting `JWT_SECRET` explicitly still works and still wins** — for a
multi-instance deployment sharing one secret, or an operator who
prefers to manage it themselves. Keep it out of source control if you
do. Rotate on suspected compromise, by deleting the generated file (or
changing the explicit variable) — every existing session is
invalidated the moment the secret changes, which is the same property
either path has.

### Security headers

A reasonable baseline at the reverse proxy:

```
Strict-Transport-Security: max-age=63072000; includeSubDomains; preload
X-Content-Type-Options: nosniff
X-Frame-Options: DENY
Referrer-Policy: strict-origin-when-cross-origin
Content-Security-Policy: default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'self'; frame-ancestors 'none';
Permissions-Policy: accelerometer=(), camera=(), geolocation=(), gyroscope=(), magnetometer=(), microphone=(), payment=(), usb=()
```

The `'unsafe-inline'` on `style-src` accommodates inline `style=`
attributes emitted by some Leptos components. **No CDN origin is needed
in `script-src` or `style-src`**: every stylesheet and script is served
by the binary from memory, and has been since `0.32.0`
(`ASSET-001`) — see
[../operations/tailwind-local.md](../operations/tailwind-local.md).
*Corrected 2026-11-09 (`§10.53`): this paragraph told a reader that
self-hosting Tailwind was something they could still do to drop CDN
origins, in the document whose job is to describe what the product
actually exposes.*

### Rate limiting

The login endpoint in particular is worth a request-per-second limit
at the proxy. Something like nginx's `limit_req_zone` or HAProxy's
`stick-table` is the right tool.

### Operating system hardening

The systemd unit in [../operations/deployment.md](../operations/deployment.md)
includes `NoNewPrivileges`, `ProtectSystem=strict`,
`MemoryDenyWriteExecute`, and a zeroed `CapabilityBoundingSet`. Those
directives narrow the blast radius if the process is somehow
exploited, without requiring any changes to peisear itself.

### Backups

Don't forget them. See [../operations/backup.md](../operations/backup.md).

## Reporting vulnerabilities

If you find a security issue in peisear, please report it privately
via the process described in
[`.github/SECURITY.md`](https://github.com/nabbisen/peisear/blob/main/.github/SECURITY.md) (on GitHub;
outside this book).
