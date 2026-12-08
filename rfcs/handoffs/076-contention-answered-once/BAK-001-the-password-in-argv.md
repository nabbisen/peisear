# `BAK-001` — The password the page puts in `argv`

**Governing RFC**: `rfcs/accepted/032-the-page-that-protects-an-operators-data.md`,
accepted by the owner 2026-12-08.

## §1 — What is wrong

`docs/operations/backup.md` teaches the safe form and the unsafe form in
adjacent sections of the same 277-line page.

Its **MariaDB** section (lines 228–249) passes connection parameters explicitly,
exports the password to the environment, and **explains itself** — *"`MYSQL_PWD`
is narrower than `argv`, not a secret store"*.

Its **PostgreSQL** section, 60 lines earlier, documents at line 162:

```
pg_dump "$DATABASE_URL" --format=custom --file="peisear-$(date +%F).dump"
```

`DATABASE_URL` carries the password, so expanding it puts the credential in
`argv`, readable by any local user's `ps`, and in shell history. The same page
states the hazard in one section and walks into it in another. Line 170's `psql`
and line 171's `pg_restore` have the same shape.

**An operator who reads the whole page cannot tell which idiom this product
means.** That is the harm — a reader misled by the document's own
inconsistency, not a theoretical weakness.

## §2 — What to do

**One idiom for all three backends**: connection parameters explicit, password
supplied through the environment, and **the reason stated once for the whole
page** rather than twice in different words. The MariaDB section's existing
explanation is the better of the two; lift it to where it covers everything and
delete the duplicate framing.

`RFC 032` `§5` leaves the mechanism to you: `PGPASSWORD`, a mode-restricted
`.pgpass`, or discrete `PG*` variables. **The property is fixed, the flag list
is not.** Whichever you choose, the commands must still work against a
`DATABASE_URL` that carries query parameters (`?sslmode=require`) — `CON-004`'s
review found that case unproved once already, and lines 174–188 exist because of
it.

**Add `NFR-SEC-008`** as `RFC 032` `§3` words it. `argv`, `process list` and
`process table` appear on **0** lines of `requirements.md` today — this is a new
property, not a restatement. Re-derive any family or total counts.

## §3 — How to prove it

1. **The existing proof job must still pass.** `test.yml:1372` runs
   `backup.md`'s own PostgreSQL commands against a real server. If you change
   the commands, you change what that job runs — **working rule 3: editing a
   gate means running that gate.**
2. **Show the credential is absent from `argv`.** Not by reasoning: run the
   documented command and inspect the process's own arguments.
3. Confirm the restore half as well as the dump half.

## §4 — What this unit is not

- **It does not prove the SQLite procedure.** That is `BAK-002`.
- **It does not touch `scaling.md`, `background-jobs.md` or `guides/README.md`.**
  `RFC 032` `§4`.
- **It does not change how peisear itself reads `DATABASE_URL`.** This is a
  documentation and CI unit; no crate behaviour changes.

## §5 — Reporting

Its own review-request package. Name the mechanism you chose and why, and state
what you did not check.
