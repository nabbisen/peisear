# `AUD-002` — The operations pages

**Round 1. Five corrections, and two of them are the series' headline.**

## Subject

`docs/operations/observability.md`, `upgrade-runbook.md`,
`operations/README.md` and `docs/guides/README.md`. Rows **11–15**.

## What is wrong

**Row 11 — `observability.md:73-91` sends an operator somewhere worse than
what shipped.** Its *Health checks* section states there is no liveness
endpoint, recommends polling `/login` instead, and tells the reader to
open an issue if they want one.

`GET /health` exists. `app.rs:25` registers it under `// Public`;
`handlers/root.rs:14-16` is `pub async fn health() -> &'static str
{ "ok" }`; it has been there since **`d789503`, the v0.2 migration**.
`external-design.md:618` lists it as *"Liveness probe (no UI) | Any"*.
`deployment.md:177` and `first-run.md:136-140` both document it
correctly. **Four workflows request it, across 32 call sites** —
`release.yml`, `image.yml`, `test.yml` and `env-example-walk.yml`; first
occurrences at `release.yml:206`, `image.yml:100`, `test.yml:192`,
`env-example-walk.yml:131`. The four line numbers are entry points, not
the whole set.

An operator deploying behind Kubernetes is being told to file a request
for something that shipped around 84 releases ago, and to use an endpoint
that renders a full page in its place.

**One constraint on the rewrite, and it is a standing decision.**
`requirements.md:4793` records that `/health` **MUST NOT** carry the
version. Do not propose adding one, and do not describe the endpoint as
reporting anything beyond liveness.

**Do not touch `background-jobs.md:122`.** Its sentence — *"no dedicated
`/healthz` endpoint that reports on the job specifically"* — is **true**.
`/health` reports process liveness; it says nothing about the background
job. The two sentences look alike and only one of them is wrong.

**Row 13 — `upgrade-runbook.md` covers one backend of three, in the one
document in this tree that can destroy data.** Measured: **0**
occurrences of "postgres" or "mariadb" in 200 lines, and **8**
SQLite-specific lines — `:79`, `:98`, `:102`, `:133`, `:161`. **Every
*database* command is `sqlite3`**: 2 of them, beside 4 `systemctl` and 4
`cp` invocations that are backend-agnostic except the rollback's own
`cp data/app.pre-X.Y.Z.db`. Do not write that *every* command assumes
SQLite — it does not, and that was wrong in this handoff's first draft.

Either cover all three backends or **state in the first paragraph which
single backend the document is scoped to**. `backup.md:1-12` is the
project's own worked example of the second option and is the better model
for a runbook this size. Whichever you choose, rule 11 (`AUD-009`) will
read the result, so choose the one you can defend.

**Row 12 — `upgrade-runbook.md:9`, `:13`, `:138-141`** still tell the
reader to copy a `static/` directory beside the binary. Static files have
been embedded at compile time since `FIV-005` (`0.53.0`), via
`include_dir!` in `crates/peisear-web/src/static_assets.rs`. `:9` was
missed by the previous audit round; check all four sites.

**Row 14 — `operations/README.md:9-10`** introduces `backup.md` as *"your
SQLite database"* — of the document whose own first paragraph names three
backends. Row 40 is the same error repeated in `docs/README.md:41` and
belongs to `AUD-007`; fix this one here and leave that one there, so each
lands with the document it is in.

**Row 15 — `guides/README.md:11-14`** presents PostgreSQL as a capability
still to land. It shipped `0.56.0`; MariaDB `0.75.0`.

## Acceptance criteria

1. Rows 11–15 each read true against the tree.
2. The `/health` rewrite is checked against **all four** of the documents
   that already describe it — `external-design.md:618`,
   `deployment.md:177`, `first-run.md:136-140` — and says the same thing
   they do. A fifth description that disagrees with the other four is a
   worse outcome than the denial it replaces.
3. `background-jobs.md:122` is **unchanged**, and the report says so.
4. `observability.md` names every backend the register calls `Implemented`,
   or declares its scope in `RFC 049` Decision 2's shape. It currently
   mentions SQLite once and neither other backend, so it is one of rule
   11's 10 failures, and the `/health` rewrite alone does not clear it.
5. `requirements.md:4793`'s no-version decision is honoured and cited.
6. `upgrade-runbook.md` either names all three backends or declares its
   single scope in its first paragraph. State which, and why.
7. `cargo test -p peisear-web --lib` green after the last edit — rule 10
   reads these documents for backend denials.

## Out of scope

Adding a `/healthz` for the background job. `background-jobs.md:122`
names a real gap; whether to close it is a design question for the
architect, and it is **not** in `0.87.0`.
