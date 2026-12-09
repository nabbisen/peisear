# Backup

**Everything from here down to [PostgreSQL](#postgresql) is about the
SQLite backend** — peisear's default, and the only backend any
released archive or container image builds against. If you installed
with `--features postgres` (a supported configuration since `0.59.0`
via `cargo install`; see [`scaling.md`](scaling.md) and
[Install](../getting-started/install.md)), skip to that section. If
you installed with `--features mariadb` (reached the same way, via
`cargo install`; see [Install](../getting-started/install.md)'s own
"Running against MariaDB instead"), skip to the
[MariaDB](#mariadb) section instead.

peisear's persistent state lives in the database file and, if
`JWT_SECRET` is not set explicitly, a generated signing-key file beside
it (`jwt_secret`, `RFC 017` §4, `0.53.0`). **The backup unit is the
directory, not the database file alone** — the database and the key
that validates its sessions belong together, and a restore of one
without the other is a restore that logs everyone out. Backup is
still cheap and restore still obvious — there are two right ways and
one wrong way.

## Online backup (while peisear is running)

SQLite in WAL mode — which peisear enables on startup — allows
**concurrent readers during writes**, so a read-only snapshot while
the server is live is safe:

```bash
sqlite3 /var/lib/peisear/data/app.db ".backup /var/lib/peisear/backups/app-$(date +%F).db"
cp /var/lib/peisear/data/jwt_secret /var/lib/peisear/backups/jwt_secret-$(date +%F) 2>/dev/null || true
```

`.backup` produces a single-file database snapshot that is internally
consistent, the same guarantee as before. The key file is written once
at generation and never modified after, so a plain `cp` of it is
always safe regardless of server state — the `|| true` is only there
because the file doesn't exist at all when `JWT_SECRET` is set
explicitly, which is not a failure. Wrap both in a cron job or a
systemd timer and copy the output offsite.

## Cold backup (while peisear is stopped)

If you can afford the downtime, the simplest strategy is also the
most correct — and now a directory copy, not a single file:

```bash
systemctl stop peisear
cp -r /var/lib/peisear/data/ /var/lib/peisear/backups/data-$(date +%F)/
systemctl start peisear
```

The server stops holding the WAL and SHM files, the database
consolidates, and a plain recursive `cp` gets a consistent copy of the
database **and** the key file beside it.

## The wrong way

**Do not `cp` the live `app.db` file while the server is running.**
Without coordinating with the running sqlite writer, you'll capture
the main file without its associated WAL/SHM, producing an incomplete
snapshot. Use `.backup` (above) instead — the key file has no such
restriction and may be `cp`'d live.

## Restore

Restoration is the obverse of the cold copy — **restore the database
and the key file together**, from the same backup:

```bash
systemctl stop peisear
cp /var/lib/peisear/backups/data-2026-04-23/app.db /var/lib/peisear/data/app.db
cp /var/lib/peisear/backups/data-2026-04-23/jwt_secret /var/lib/peisear/data/jwt_secret 2>/dev/null || true
systemctl start peisear
```

No migration step is required: the backup captures the schema along
with the data, and peisear's embedded migrations know how to
no-op-forward from whatever version that backup had. **Restoring the
database without its key file is not an error** — peisear generates a
new one on the next start — but it invalidates every session that
existed at backup time, same as a deliberate `JWT_SECRET` rotation.

## Offsite rotation

A simple daily-weekly-monthly rotation strategy:

```bash
#!/bin/bash
# /etc/cron.daily/peisear-backup
BACKUP_DIR=/var/lib/peisear/backups
STAMP=$(date +%F)
sqlite3 /var/lib/peisear/data/app.db ".backup ${BACKUP_DIR}/app-${STAMP}.db"
find "$BACKUP_DIR" -name 'app-*.db' -mtime +30 -delete
rsync -a "${BACKUP_DIR}/" offsite:/backups/peisear/
```

Adjust the retention and offsite target to match your needs.

## Durability of a single write

Separate from backups, which protect against losing history: peisear
fsyncs the write-ahead log **on every commit** (`synchronous = FULL`,
measured and chosen in `STORE-002`/`RFC 018` P0b). A change that
reports success survives a power cut or an OS crash immediately
after — it does not depend on the next backup running.

**Measured cost**: about 2 ms on a ~440 ms fixture-building write path,
on NVMe. **On storage where `fsync` is slow** — a network-backed volume,
a spinning disk, anything without a power-loss-protected write
cache — the trade is different; the guarantee is the same, the latency
it costs is not.

**This is not configurable.** There is deliberately no environment
variable for it: a lever that makes a safety property optional is
worse than not having the property documented at all — a knob here
could silently trade away a durability guarantee. If you need
`synchronous = NORMAL`'s fewer-fsync profile for a workload this
product's size doesn't anticipate, that is a question for an issue,
not an environment variable.

## What's NOT in the backup

- **An explicitly-set `JWT_SECRET` environment variable.** If you set
  it yourself rather than letting peisear generate one, it lives in
  your infrastructure-as-code or secrets manager, not in `data/`, and
  is on you to back up separately. The *generated* key file, when
  there is one, is in `data/` and is covered above.
- **`static/` assets**. They come from the release tarball; there's
  no point backing them up.
- **Per-session data**. The JWT is signed with the current signing
  key, generated or explicit; if the key changes, all existing
  sessions invalidate. This is intentional.

## Keeping the password out of `argv`

**PostgreSQL and MariaDB, both below, connect with a password-bearing
connection string. Supply that password through the environment,
never as a command-line argument or as part of a URL passed on the
command line** — anything on the command line lands in `argv`,
readable by any other local process for as long as this one runs
(`ps`, `/proc/<pid>/cmdline` on Linux), and in your shell history
afterward. The environment is not a secret store either — the same
process's environment is still readable by that same user and by
root (`/proc/<pid>/environ` on Linux) — but it keeps the password out
of those two specific places, which is what the commands below
guarantee, stated once here rather than twice in different words for
each backend.

**If your own connection string carries no password at all** — peer
or ident authentication, a `.pgpass` file, or a credential you have
already exported as `PGPASSWORD`/`MYSQL_PWD` yourself — the commands
below leave the environment untouched rather than exporting your
username as a password: never export a credential you don't have.

## PostgreSQL

**A supported configuration since `0.59.0`**, reached by `cargo
install peisear --no-default-features --features postgres` — see
[Install](../getting-started/install.md)'s own "Running against
PostgreSQL instead." Proven against a real server across the full
`peisear-web` suite in CI, not only the storage layer; see
[`scaling.md`](scaling.md) for what that proof does and does not
mean (one declared version, `postgres:17`; the archives and the
container image still do not carry this backend).

**The backup unit is the operator's own PostgreSQL instance, backed up
by the operator's own means — peisear coordinates nothing for a server
it did not start and does not own.** This is the same posture
`NFR-CMP-002` already takes toward the operating system underneath
peisear: self-hostable, not self-managing everything beneath it. A
managed provider's own snapshot mechanism, a `pg_dump`/`pg_restore`
pair run by the operator, or WAL archiving and point-in-time recovery
configured on the server itself, are all the operator's choice to make
and the operator's own documentation to follow — not peisear's,
because peisear never configures the server, only connects to it.

**If you want a logical dump anyway**, `pg_dump`/`pg_restore` work
against whatever `DATABASE_URL` already names, with no peisear-specific
step — but `DATABASE_URL` itself carries the password, so passing it
straight through puts that password in `argv` (see
[above](#keeping-the-password-out-of-argv)). Pull the password out
into `PGPASSWORD` and pass `pg_dump`/`psql`/`pg_restore` a connection
string with the password removed instead — everything else
`DATABASE_URL` carries (scheme, user, host, port, database name, and
any query parameters such as `?sslmode=require`) passes through
unchanged, since only the `user:password@` segment is touched:

```bash
proto="${DATABASE_URL%%://*}"
rest="${DATABASE_URL#*://}"
userinfo="${rest%%@*}"
after_at="${rest#*@}"
case "$userinfo" in
  *:*) export PGPASSWORD="${userinfo#*:}" ;;
esac
NO_PASSWORD_URL="${proto}://${userinfo%%:*}@${after_at}"

pg_dump "$NO_PASSWORD_URL" --format=custom --file="peisear-$(date +%F).dump"
```

**The `case` matters**: without it, a `DATABASE_URL` that carries no
password (`postgres://peisear@host:5432/db`, exactly the "no password
at all" case named [above](#keeping-the-password-out-of-argv)) would
have `${userinfo#*:}` return `userinfo` unchanged when there is no
colon to strip — exporting your own **username** as `PGPASSWORD`,
which then overrides a working `.pgpass` or peer-auth credential and
breaks a connection that worked everywhere else in your setup. The
`case` leaves the environment alone instead, exactly when there is
nothing in the URL to pull out of it.

**If the password itself contains a literal `@`, percent-encode it in
`DATABASE_URL`** (`%40` in place of `@`) before running these
commands. The parse above splits on the first unescaped `@`, the same
way any URL parser must; an unescaped `@` inside the password is
already invalid in the URL itself, not a new restriction these
commands add, and handling it here would need more machinery than a
documented shell snippet should carry.

Restore into a fresh, empty database (never the live one a server is
still serving from) — same connection details as `$NO_PASSWORD_URL`
above, a different database name, so there is nothing new to
configure:

```bash
psql "$NO_PASSWORD_URL" -c "CREATE DATABASE peisear_restored"
pg_restore --dbname "<the same \$NO_PASSWORD_URL above, with peisear_restored in place of the database name>" "peisear-2026-04-23.dump"
```

**If `DATABASE_URL` carries query parameters** (`?sslmode=require`,
say — the normal shape against a managed provider, and the one case
this pattern must not be automated past): the parsing above keeps
them untouched in `$NO_PASSWORD_URL`, since it only ever touches the
segment before `@`. Building the restore target still means changing
only the database-name segment of `$NO_PASSWORD_URL`, by hand — a
blind `bash` string transform like
`${NO_PASSWORD_URL%/*}/peisear_restored` drops everything from the
last `/` onward — the database name **and** the query parameters
together — and the restore then connects with neither, which can
simply fail rather than fail loudly.

Both commands were run against this project's own CI service
container (`postgres:17`) before this section was written, including
a full round trip — seed a row, dump, create a fresh database,
restore into it, confirm the row reads back — not merely typed and
assumed to work, and with **`DATABASE_URL` carrying `?sslmode=disable`**
(harmless against a container that speaks no TLS), so the round trip
proves the query-parameter-preserving case this section exists to
describe, not only the dump/restore mechanism in isolation.

**No generated signing-key file exists on this backend to back up.**
`JWT_SECRET` must already be set explicitly for peisear to have started
at all on PostgreSQL (`scaling.md`'s own PostgreSQL note) — there is no
`jwt_secret` file beside a PostgreSQL connection string, so unlike the
SQLite sections above, a PostgreSQL backup is the database alone. Keep
the explicit `JWT_SECRET` value backed up the same way you back up any
other secret in your infrastructure-as-code or secrets manager — it
is not peisear's to back up, the same way it is not generated by
peisear here.

## MariaDB

Reached the same way PostgreSQL above is: `cargo install peisear
--no-default-features --features mariadb` — see
[Install](../getting-started/install.md)'s own "Running against
MariaDB instead." Proven against a real server across the full
`peisear-web` suite in CI, not only the storage layer (one declared
version, `mariadb:11`; the archives and the container image still do
not carry this backend).

**The backup unit is the operator's own MariaDB instance, backed up by
the operator's own means — peisear coordinates nothing for a server it
did not start and does not own.** The same posture `NFR-CMP-002`
already takes toward the operating system underneath peisear, and the
same posture the PostgreSQL section above takes: self-hostable, not
self-managing everything beneath it. A managed provider's own snapshot
mechanism, a `mariadb-dump`/`mariadb` logical dump pair run by the
operator, or binary-log-based point-in-time recovery configured on the
server itself, are all the operator's choice to make and the
operator's own documentation to follow — not peisear's, because
peisear never configures the server, only connects to it.

**If you want a logical dump anyway**, `mariadb-dump`/`mariadb` take
connection details as flags rather than as a single URL the way
PostgreSQL's `pg_dump`/`psql` accept `DATABASE_URL` directly — read
the host, port, user, password and database name out of your own
`DATABASE_URL` (`mysql://user:password@host:port/dbname`) and pass
them explicitly, the password through `MYSQL_PWD` rather than `-p`
(see [above](#keeping-the-password-out-of-argv)).

```bash
export MYSQL_PWD="<password>"
mariadb-dump -h <host> -P <port> -u <user> <dbname> > "peisear-$(date +%F).sql"
```

Restore into a fresh, empty database (never the live one a server is
still serving from) — same connection details, a different database
name, so there is nothing new to configure:

```bash
export MYSQL_PWD="<password>"
mariadb -h <host> -P <port> -u <user> -e "CREATE DATABASE peisear_restored"
mariadb -h <host> -P <port> -u <user> peisear_restored < "peisear-2026-04-23.sql"
```

`.github/workflows/test.yml`'s own "backup.md's own MariaDB commands,
proved against a real server" step runs the same round trip — seed a
row, dump, create a fresh database, restore into it, confirm the row
reads back — on every push, the same precedent PostgreSQL's equivalent
step set (`CON-004`, `RFC 018` P4): the commands above are not merely
typed and assumed to work, they are the ones CI itself runs.

**No generated signing-key file exists on this backend to back up.**
`JWT_SECRET` must already be set explicitly for peisear to have started
at all on MariaDB ([Install](../getting-started/install.md)'s own
MariaDB note) — `config.rs`'s `database_file_path` recognises only a
`sqlite://` URL, so a `mysql://` one has no filesystem path to persist
a generated key beside, the same way a PostgreSQL one does not. So
unlike the SQLite sections above, a MariaDB backup is the database
alone. Keep the explicit `JWT_SECRET` value backed up the same way you
back up any other secret in your infrastructure-as-code or secrets
manager — it is not peisear's to back up, the same way it is not
generated by peisear here.

## Next

- [Deployment](deployment.md) — where `/var/lib/peisear/data/` came from
- [../security/hardening.md](../security/hardening.md) — `JWT_SECRET`
  rotation as a compromise-recovery primitive
