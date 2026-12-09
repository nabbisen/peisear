# `BAK-003` — The URL that carries no password

**Governing RFC**: [`rfcs/accepted/032-the-page-that-protects-an-operators-data.md`](../../accepted/032-the-page-that-protects-an-operators-data.md)
— the same RFC `BAK-001` served. This unit repairs `BAK-001`'s own
mechanism; it opens no new subject.
**Found in review** of `BAK-001` (`281ac43`), 2026-12-09.
**`0.78.0` must not be cut before this lands.**

## §1 — What is wrong

`BAK-001` took the operator's password out of `argv`, and did it well —
proved by `strace` at `execve`, with a negative control. But the parse it
published assumes `DATABASE_URL` always carries a password, and it does
not check.

Run the published block (`backup.md:186`–`191`) against a URL with no
password:

```
in:  postgres://peisear@localhost:5432/peisear
     PGPASSWORD=peisear        <-- the username, exported as the password
```

`${userinfo#*:}` returns the whole string when there is no colon.

**This is a valid peisear configuration**, not a malformed one:
`pool::connect` checks only the scheme (`is_a_postgres_url`) and hands
the rest to `PgConnectOptions::from_str`. An operator on peer or ident
authentication, or with a `.pgpass`, or with `PGPASSWORD` already set in
their environment, has exactly this URL.

**And for that operator the new procedure is worse than the old one.**
`PGPASSWORD` takes precedence over `.pgpass`, so exporting the username
overrides a credential that works, and `pg_dump` fails with an
authentication error against a URL that works everywhere else in their
setup. The previous `pg_dump "$DATABASE_URL"` form would have succeeded.

A second, weaker case: a literal `@` inside the password yields
`PGPASSWORD=p` and a mangled `postgres://peisear@ss@…` URL. A URL must
percent-encode `@`, so this one is partly operator error — but the page
warns about neither case, and its prose asserts *"`DATABASE_URL` itself
carries the password"* without ever testing it.

**Why `BAK-001`'s proof missed it**: every measurement, the negative
control included, used a password-bearing URL — and that is still the
only shape the CI step exercises.

## §2 — What to do

**Set `PGPASSWORD` only when there is a password to set.** A `case` on
whether `userinfo` contains a colon is enough; leave the environment
untouched when it does not, so `.pgpass`, peer auth and an
already-exported `PGPASSWORD` all keep working.

**Say what happens in that case**, in the page's own voice and in one or
two sentences — a URL with no password means the credential comes from
somewhere else, and this procedure must not overwrite it. Keep it inside
the existing `## Keeping the password out of argv` section rather than
adding a new one; `RFC 032` `§2`'s "stated once" is the property to
preserve.

**Decide the `@` case explicitly rather than by omission.** Either warn
that the URL must be percent-encoded, or handle it. **Warning is
probably the right answer** — a shell parse that handles arbitrary
unencoded userinfo is more machinery than the page should carry, and
`less is more` applies to a documented procedure as much as to code.
State whichever you choose and why.

## §3 — How to prove it

1. **Extend the existing PostgreSQL CI step to a password-less URL.**
   The step already proves the password-bearing round trip; it must now
   prove that a URL without a password does **not** get the username
   exported, and that the dump still succeeds (the service container's
   own `trust`/`md5` configuration decides how; make the intent explicit
   in the step rather than relying on whichever default the image has).
2. **Keep `BAK-001`'s `strace` assertion intact** for both shapes — the
   password must still be absent from `argv` in the case where one
   exists.
3. **Run the parse against the four shapes** in `BAK-001`'s review table
   and report what each yields, so the fix is shown on the cases that
   failed and not only on the one that passed.
4. **Working rule 3**: this edits `.github/workflows/test.yml`, a gate.
   Running it is the proof; reading it is not.

## §4 — What this unit is not

- **It does not revisit the mechanism.** `PGPASSWORD` plus a
  password-stripped connection string stays; `RFC 032` `§5` left the
  choice open and `BAK-001` made it with a reason that holds.
- **It does not touch MariaDB's commands or the SQLite walk.**
- **It does not change how peisear reads `DATABASE_URL`.** Documentation
  and CI only, exactly as `BAK-001` was.

## §5 — Reporting

Its own review-request package with a `README.md` entry point. Report
what each of the four URL shapes now yields, and what you did not check.
