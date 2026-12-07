# Install

Three ways to get `peisear` running. Pick the one that fits — each
ends the same way, at the same URL.

## Option A: download a prebuilt binary

Every [GitHub Release](https://github.com/nabbisen/peisear/releases)
carries five archives, one per platform:

| Platform | Archive |
|---|---|
| Linux (x86_64) | `peisear-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux (arm64) | `peisear-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| macOS (Apple Silicon) | `peisear-<version>-aarch64-apple-darwin.tar.gz` |
| macOS (Intel) | `peisear-<version>-x86_64-apple-darwin.tar.gz` |
| Windows (x86_64) | `peisear-<version>-x86_64-pc-windows-msvc.zip` |

Download the one that matches your machine, then extract it — the
archive's root holds the binary alone, no subdirectory to `cd` into:

```bash
tar xzf peisear-*-x86_64-unknown-linux-gnu.tar.gz
./peisear
#   → http://localhost:3000
```

Run this way, in a terminal, with nothing configured yet, `./peisear`
asks two quick questions first — where the database should live and
what address to bind — and writes a `.env` for you; press enter twice
to keep the defaults shown in brackets. See
[First run](first-run.md#the-first-run-questions) for exactly what
that looks like. (This doesn't happen in Option B below: a
container's stdin isn't a terminal, and the image sets `BIND_ADDR`
itself.)

(On Windows, extract the `.zip` and run `peisear.exe` from a terminal
in the same folder.)

## Option B: `docker run`

```bash
docker run -p 3000:3000 -v ./data:/data ghcr.io/nabbisen/peisear
#   → http://localhost:3000
```

`-v ./data:/data` is what makes the database and the generated signing
key survive a container restart — see
[Deployment](../operations/deployment.md) for the full picture,
including the working-directory note that applies to every shape, not
only this one.

## Option C: `cargo install`, if you already have Rust

```bash
cargo install peisear
peisear
#   → http://localhost:3000
```

Run with nothing configured yet, this asks the same two first-run
questions Option A's own `./peisear` does, above.

This compiles from source via `crates.io` and installs into
`~/.cargo/bin/`. If you don't have a Rust toolchain yet, Option A or B
above gets you running without installing one — Option C is for
someone who already has `rustc` and `cargo` on hand, not a reason to
go get them. (If you want to read or change the code rather than just
run it, see [Build from source](build-from-source.md) instead — that
path clones the repository and builds from a checkout, which this one
does not.)

## What you'll see

Whichever of Options A–C you took on the default, SQLite path, the
server starts with no configuration required — `JWT_SECRET` is
generated on first run and persisted beside the database (see
[Configuration](configuration.md) if you want to set one yourself, or
need to point at a different database). On the PostgreSQL or MariaDB
paths below, you set `DATABASE_URL` and `JWT_SECRET` yourself before
you get here, so this is where that explicit start lands you too.
Either way, register an account, and you land on an empty project
list:

![The empty projects page right after registering: "No projects yet," with a "Create your first project" button](../src/assets/screenshots/projects_empty.png)

That's the moment this page exists to get you to — the server is up
and you're looking at it. The walkthrough from here — creating a
project, dragging cards between columns, planning a sprint, your own
`/today` dashboard — is in [First run](first-run.md), with its own
screenshots of what each of those actually looks like once there's
something in it.

## Running against PostgreSQL instead

Whichever option you picked above commits this installation's data
to SQLite: PostgreSQL here is a second backend to start fresh with,
not something you can convert to afterward.

**Only Option C reaches it.** The five archives in Option A and the
container image in Option B are all built against SQLite only — the
same way `cargo install peisear` above is, by default. PostgreSQL is
a real, proven backend — `peisear-storage`'s own suite and all 35
`peisear-web` integration binaries run against a real server in CI,
unfiltered; see [Scaling](../operations/scaling.md) for when you'd
reach for it — reached today by building from source with the feature
named instead of the default:

```bash
cargo install peisear --no-default-features --features postgres
DATABASE_URL=postgres://user:password@host:5432/dbname JWT_SECRET=$(openssl rand -base64 48) peisear
#   → http://localhost:3000
```

**`--no-default-features` is not optional here — leave it off and the
build fails.** `peisear`'s own `postgres` feature adds the PostgreSQL
driver; it does not remove the SQLite one, since Cargo features are
additive. A build carrying both is **refused rather than produced**:
`peisear-storage` stops the compile with *"`sqlite` and `postgres` are
alternatives, not additions"* and names the correct command in the
error itself. So the cost of getting this wrong is a failed install
that tells you what to type, never a binary that is quietly the wrong
shape. The command above produces a binary that links PostgreSQL's
driver alone.

**No wizard on this path.** The first-run wizard ([First
run](first-run.md)) only ever writes a SQLite `.env`; a PostgreSQL
`DATABASE_URL` has no filesystem path to persist a generated signing
key beside; either way, this backend expects both `DATABASE_URL` and
`JWT_SECRET` set explicitly before the first start, not discovered
interactively. [Configuration](configuration.md) covers `DATABASE_URL`'s
own PostgreSQL form; [Scaling](../operations/scaling.md) covers why you
would reach for this at all.

**Proven against `postgres:17`.** That is the one version this
project's own CI and this claim are both measured against — a range
of one, stated as what was actually run rather than a guess at what
the PostgreSQL ecosystem supports more broadly.

## Running against MariaDB instead

A third backend, same shape as PostgreSQL above: start fresh with it,
not something you convert an existing SQLite or PostgreSQL
installation to.

**Only Option C reaches it, the same way as PostgreSQL.** The five
archives in Option A and the container image in Option B are built
against SQLite only. MariaDB is a real, proven backend —
`peisear-storage`'s own suite and all 35 `peisear-web` integration
binaries run against a real server in CI, unfiltered — reached by
building from source with the feature named instead of the default:

```bash
cargo install peisear --no-default-features --features mariadb
DATABASE_URL=mysql://user:password@host:3306/dbname JWT_SECRET=$(openssl rand -base64 48) peisear
#   → http://localhost:3000
```

**`--no-default-features` is not optional here either**, for the same
reason PostgreSQL's own paragraph above gives: `sqlite`, `postgres`
and `mariadb` are alternatives, not additions, and a build asking for
more than one is refused at compile time rather than produced in a
quietly wrong shape. The command above produces a binary that links
MariaDB's driver alone.

**No wizard on this path either**, for the same reason PostgreSQL's
own paragraph gives above: the first-run wizard only ever writes a
SQLite `.env`, and this backend has no filesystem path to persist a
generated signing key beside, so `DATABASE_URL` and `JWT_SECRET` are
both set explicitly before the first start. `DATABASE_URL` takes
MariaDB's own form, the `mysql://` scheme — `sqlx`'s MariaDB support
lives in its MySQL driver, which is also the scheme a real MariaDB
server's own client tools accept.

**Proven against `mariadb:11`.** That is the one version this
project's own CI and this claim are both measured against — a range
of one, the same reasoning as PostgreSQL's own paragraph above, not a
guess at what the broader MariaDB (or MySQL) ecosystem supports.
MySQL itself is not claimed: this project has run nothing against it.

## Next

[Configuration](configuration.md) to set up `JWT_SECRET`, `BIND_ADDR`,
or a different database path, if the defaults above aren't what you
want; then [First run](first-run.md) for the full walkthrough.
