# `BAK-002` — The default backend's unproved procedure

**Governing RFC**: `rfcs/accepted/032-the-page-that-protects-an-operators-data.md`.

## §1 — What is wrong

CI proves `backup.md`'s PostgreSQL commands against a real server
(`.github/workflows/test.yml:1372`) and its MariaDB commands against a real
server (`:1656`). **There is no equivalent for SQLite** — the procedure at
`backup.md:30` and the scripted form at `:93`:

```
sqlite3 /var/lib/peisear/data/app.db ".backup /var/lib/peisear/backups/app-$(date +%F).db"
```

**The two configurations almost nobody runs are proved. The default that almost
everybody runs is not.**

Nothing here claims those commands are wrong. The claim is that nothing says
they are right — and a backup procedure that has silently stopped working is
discovered at restore time, which is the worst moment available.

**Why it happened is worth knowing**: the two existing proofs cite `CON-004` and
a handoff section. They rest on precedent, not on a requirement. Install paths
have `NFR-REL-011`; backup procedures had nothing, so the default backend's
absence was nobody's failing check.

## §2 — What to do

**A job that performs the documented SQLite procedure against a real database
file and restores from the result.** It needs no service container, which is
part of why its absence is hard to justify.

The walk should be the document's own commands, not a paraphrase: a seeded
database, the `.backup` command exactly as written, then a restore proved by
reading data back. `backup.md:62` warns that the key file has no snapshot
equivalent — read that paragraph before deciding what the walk covers, and keep
the walk to what the page actually documents.

**Add `NFR-REL-013`** as `RFC 032` `§3` words it: every backup and restore
procedure `backup.md` documents MUST be exercised by CI against a real instance
of the backend it describes. It is `NFR-REL-011`'s shape, deliberately — *"the
check is a job doing it, not a person walking it before a release."*

**Then check the requirement you just added is true**, for all three backends,
not only the one you worked on. If any documented procedure is still unproved
after this unit, `NFR-REL-013` is false on the day it ships and must say so.

## §3 — How to prove it

1. **Working rule 3**: this edits `.github/workflows/test.yml`, which is a gate.
   Reading it is not running it.
2. **Plant red first.** Break the procedure deliberately — a wrong path, a
   truncated file — and show the job fails. A green job that cannot go red
   proves nothing. **Plant by copying files** (working rule 2).
3. State the job's runtime, so the cost of the check is on the record.

## §4 — What this unit is not

- **It does not change `backup.md`'s SQLite commands.** If the walk shows they
  are wrong, that is a finding to report — and a significant one.
- **It does not touch the PostgreSQL or MariaDB jobs**, beyond whatever
  `NFR-REL-013`'s own verification turns up.
- **It does not add a backup feature to the product.** The product has no backup
  command and this unit does not give it one.

## §5 — Reporting

Its own review-request package. Report the planted-red evidence, the job's
runtime, and the three-backend check on `NFR-REL-013`.
