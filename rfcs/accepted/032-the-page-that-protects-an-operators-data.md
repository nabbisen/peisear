# RFC 032: The page that protects an operator's data

**Status**: **Accepted** 2026-12-08 by the owner — “Accepted.” — on the document as
proposed the same day, **with no amendment before acceptance**.
*Accepting it authorizes both of `§2`'s decisions and the two requirements in
`§3`.*
*Proposed 2026-12-08 by the architect.*
*This is release-cycle entry criterion 1 for `0.78.0`'s second leg, whose row in
`ROADMAP.md`'s *What ships next* was authorized 2026-12-08.*
*Short by intent. Criterion 1's own words: **"An RFC may be as short as its
decision"** — and the first version of the `0.78.0` row wrongly claimed this leg
needed no RFC at all, when the owner's settled ruling is that an RFC is required
and a register entry may not govern a series.*
**Author**: the architect. **Supersedes nothing.**
**Proposes two requirements** — `NFR-SEC-008` and `NFR-REL-013`, the first free
number in each family (`NFR-SEC` highest `007`, `NFR-REL` highest `012`).
**Related**: `RFC 029` (only a check keeps a document honest), `RFC 018` `§P4`,
`NFR-REL-011` (every install path is walked by CI), `CON-004`.

## §1 — Two things wrong with one page

`docs/operations/backup.md` is 277 lines and is the only place this product tells
an operator how to keep their data. Both findings were measured in the file,
2026-12-08.

**(a) It teaches the safe form and the unsafe form in adjacent sections.** Its
MariaDB section passes credentials explicitly and exports the password to the
environment (lines 228–249), and **explains itself** — *"`MYSQL_PWD` is narrower
than `argv`, not a secret store"*. Its PostgreSQL section, 60 lines earlier,
documents:

```
pg_dump "$DATABASE_URL" --format=custom --file="peisear-$(date +%F).dump"
```

`DATABASE_URL` carries the password, so expanding it puts the credential in
`argv`, where any local user's `ps` can read it, and in shell history. The page
states the hazard in one section and walks into it in another. **An operator who
reads the whole page cannot tell which idiom this product means**, and that is
the confusion axis rather than a theoretical weakness.

**(b) The default backend's only documented procedure is proved by nothing.**
CI proves `backup.md`'s PostgreSQL commands against a real server
(`test.yml:1372`) and its MariaDB commands against a real server (`:1656`).
There is no equivalent for SQLite's `sqlite3 ... ".backup ..."` (lines 30 and
93). **The two configurations almost nobody runs are proved; the default that
almost everybody runs is not.** Nothing suggests those commands are wrong —
the point is that nothing says they are right, and a backup procedure that has
silently stopped working is discovered at restore time.

## §2 — The decisions

**No documented procedure puts a credential in `argv`.** `backup.md`'s
PostgreSQL commands move to the same shape its MariaDB commands already use:
connection parameters explicit, password supplied through the environment, and
the reason stated **once** for the whole page rather than twice in different
words. One idiom across all three backends is the *clean* answer and the
smaller page.

**Every procedure the page documents is exercised by CI against a real instance
of its backend**, SQLite included. `RFC 029`'s principle is that only a check
keeps a document honest, and this page is the one where a stale instruction
costs an operator their data.

## §3 — Requirements

**`NFR-SEC-008` — No credential in `argv` in a documented procedure.** No
procedure documented for operators MAY place a password, token, or a URL
containing one, in a command's arguments. Credentials MUST be supplied through
the environment or a mode-restricted file. *Rationale*: `argv` is readable by
other local users; the specification said nothing about this — **`argv`,
`process list` and `process table` appear on 0 lines of `requirements.md`** —
while the page itself already explained the hazard. *Priority*: P2.

**`NFR-REL-013` — Every documented backup procedure is proved.** Every backup
and restore procedure `backup.md` documents MUST be exercised by CI against a
real instance of the backend it describes. *Rationale*: the exact shape of
`NFR-REL-011` for install paths, which exists because *"the check is a job
doing it, not a person walking it before a release"*. The two existing backup
proofs cite `CON-004` and a handoff section, so the practice had precedent but
no requirement — which is how the default backend came to be the unproved one.
*Priority*: P2.

## §4 — What this RFC does not do

- **It does not grow to `scaling.md`, `background-jobs.md` or `guides/README.md`.**
  Those are silent about MariaDB rather than wrong about it, and `RFC 021` `§2`
  ranks invisible above oversold. Their rows stay unscheduled.
- **It does not touch the contention leg.** That is `RFC 031`'s.
- **It does not claim the SQLite commands are broken.** It claims they are
  unproved, which is all that was measured.

## §5 — Bounds

- Both findings are from reading the file and the workflow, not from running
  either procedure. **No backup or restore was performed in preparing this RFC.**
- The `argv` exposure is stated as a local-user hazard. It was **not** measured
  on a running system here, and no claim is made about any specific platform's
  `ps` defaults.
- Whether `PGPASSWORD`, a `.pgpass` file, or discrete `PG*` variables is the
  right mechanism is left to the implementation unit; `§2` fixes the property,
  not the flag list.
