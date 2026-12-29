# First Run

You have a peisear instance running at `http://localhost:3000` —
whichever way you started it. **No `.env` to create first**: in a
terminal with nothing configured yet, peisear asks two quick
questions on its first start and writes one for you — see
[The first-run questions](#the-first-run-questions) below for what
that looks like, and for what happens the other ways. Here's what to
do once it's up.

**The wizard below sets up SQLite only.** If you're running a
PostgreSQL or MariaDB build, set `DATABASE_URL` yourself first (see
[Configuration](configuration.md)) — a configured instance skips the
wizard entirely, and everything from "First account" on applies the
same way regardless of backend.

Building from a checkout instead of running an archive or the
container? See [Build from source](build-from-source.md) for that
path.

## The first-run questions

With no `.env` and nothing set in the environment, you'll see this
before anything else — holding enter for both keeps the defaults
shown in brackets:

```
  No configuration found. Setting up a new instance.

  Where should the database live?  [data/app.db]
  What address should it listen on?  [127.0.0.1:3000]
    (press enter to keep it private to this machine)

  A signing key has been generated and saved to data/jwt_secret.
  Back it up with the database.

  Cookies are not marked Secure. Set COOKIE_SECURE=1 when peisear is served over HTTPS.

  Written to .env — edit it any time, or delete it to start over.
```

Then you should see:

```
2026-04-24T… INFO peisear: starting peisear database=sqlite://data/app.db addr=127.0.0.1:3000
2026-04-24T… INFO peisear: listening addr=127.0.0.1:3000
  → http://localhost:3000
```

The questions above are skipped for two different reasons, and it
matters which one applies to you:

**If a `.env` already exists**, or any of `DATABASE_URL`,
`JWT_SECRET`, `BIND_ADDR`, `COOKIE_SECURE` is already set in the
environment, you are already configured and land straight on the log
lines above. This is also what a container, a systemd unit, or CI
sees — nothing there sets these variables either, but each supplies
its own configuration some other way before the process starts, or is
fine with the defaults.

**If nothing is configured and nobody can answer**, peisear starts
with the defaults instead of asking — it does **not** hang. This
covers a process with no terminal at all (the case above), and also a
terminal that is attached but unattended: starting peisear with `&`,
`nohup`, or from an init script backgrounds it, and a backgrounded
job cannot read the terminal it is still attached to. **Only in that
last case** — a terminal is there, but this process cannot read it —
peisear says so once, on `stderr`, and names `PEISEAR_SETUP=never` as
the way to make that choice deliberate next time. See
[Configuration](configuration.md) for `PEISEAR_SETUP`'s own two
values, and for what each variable means and how to change one
afterward.

Open <http://localhost:3000>.

## First account

1. Click **Create one** on the login page to reach `/register`.
2. Fill in an email, display name, and a password of at least 8
   characters.
3. On submit you're redirected to `/projects` with an active session.

On the SQLite default, the database lives at `./data/app.db` and its
parent directory is auto-created on first run; on PostgreSQL or
MariaDB it's whatever `DATABASE_URL` points at. Either way, migrations
execute before the server starts accepting connections.

## First project, first issue

1. On `/projects` click **New project**. Name it, optionally describe
   it, submit.
2. You land on the project detail page in **Board** view. Click
   **New issue** to create one.

   ![A project's board view: issue cards grouped into Open, In Progress and Done columns](../src/assets/screenshots/board.png)
3. Submitting **New issue** takes you straight to that issue's own
   detail page — title, status, priority, effort, a description, a
   place for sub-issues, and a conversation, for the reason a change
   happened rather than a status report.

   ![An issue's detail page: status control, priority and effort, description, sub-issues, and conversation](../src/assets/screenshots/issue_detail.png)
4. Back on the board, drag issue cards between the *Open* /
   *In Progress* / *Done* columns to change their status. The card
   moves immediately — the drag-and-drop uses a JSON POST to
   `/projects/{id}/issues/{issue_id}/status` in the background — and
   an undo affordance appears for five seconds in case you dragged the
   wrong card. The page only reloads if the server reports a conflict
   (someone else moved the same card first) or is unreachable.
5. Click **List** in the view toggle for a dense tabular view of every
   issue in the project, with filters for status, assignee, and sort
   order.

   ![The same project in list view: a filterable, sortable table of every issue](../src/assets/screenshots/list.png)

Open <http://localhost:3000/today> once you've assigned yourself an
issue or two. It's empty before that point — there's nothing personal
to show yet — but with even one assigned issue it has a WIP count and
a load figure, which is the one moment that page explains itself
rather than needing a tour.

## Planning a sprint

Sprints belong to teams, not to a single project — a team can pull
issues from any of its projects into one sprint.

1. On `/teams` click **New team**. Name it, submit; you land on the
   team's own detail page as its admin.
2. From there, create a project under the team (same **New project**
   form as before, now with the team pre-selected) and add an issue or
   two to it.
3. Click **Sprints**, then **New sprint**. Name it, set a start and
   end date, submit.
4. The sprint's **Plan** page is a two-column view: **Backlog** on the
   left (every open, top-level issue across the team's projects not
   already committed to an active sprint) and **Sprint Items** on the
   right. Move an issue between them with its row's own button, or by
   dragging it across.

   ![A sprint's plan page: an uncommitted issue in Backlog, a committed one in Sprint Items](../src/assets/screenshots/sprint_plan.png)

## Health check

A trivial `/health` endpoint returns `200 ok` without authentication.
Use it for load balancers, uptime probes, and readiness gates:

```bash
curl -fsS http://localhost:3000/health
# ok
```

## Next

- [Architecture overview](../architecture/overview.md) — what you just ran
- [Deployment](../operations/deployment.md) — putting it on a real server
- [Security hardening](../security/hardening.md) — what's already protected
