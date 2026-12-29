# Series 090 — The other direction

**Series `090` is CLOSED, 2026-12-30.** All eleven units are committed,
one commit each in dependency order, and all eleven are reviewed and
accepted. **Nothing further is asked of the dev team.**

**CI is green: run `52628223325` on `2bdbdec` reports 56 of 56 jobs
`success`, 0 failures, 0 pending** — read by polling jobs, not the run's
own status, and confirmed only once the last job finished rather than from
a partial tally. That run is this series' captured log, and it satisfies
**exit criterion 2** in full on its own: `cargo fmt`, `cargo clippy`,
`cargo clippy (windows)`, and the per-crate and per-target suites in
`DEC-007`'s shape — `peisear-core / peisear-auth / peisear-storage /
peisear (lib tests)`, `peisear-notify`, `peisear-i18n`, both real-server
backend jobs, and some forty `peisear-web / <target>` jobs.

**`structural guards` reported `success`**, so rules 11 and 12 are
confirmed beyond the local runner. **The first two attempts were red, on
`cargo fmt`** — 55 of 56 jobs green, that one failing on both `aab8d37`
and `1b5124c`, over five purely mechanical diffs in round 3's own
`docs_scan.rs` and `docs_scan/tests.rs`.

**That omission is the architect's.** `cargo fmt --all -- --check` is a CI
job (`.github/workflows/test.yml:28`), it is carried by the unit handoffs
of series `081`, `083`, `084` and `085`, and it appears **nowhere in this
series** — not in these standing instructions, not in any unit. Both
round-3 units listed their gates carefully and completely; neither listed
the one that failed, because it was never asked for. A gate absent from
the handoff is a gate the dev team cannot be faulted for missing.
Formatting applied by the architect, `cargo fmt --all`; `cargo test -p
peisear-web --lib` re-measured after it at **349 passed, 0 failed, 0
ignored**, real exit 0.

**Standing instruction for every future unit, from here on**: run `cargo
fmt --all -- --check` and report its real exit code alongside the test
gate. It is the cheapest gate in the repository and the only one this
series lost.

Eleven units, in three rounds, and **the
order is load-bearing**: every correction lands
before either rule does. A rule that reads a claim goes red while the
claims are still wrong, so `AUD-009` and `AUD-010` are last — the ordering
`DOCS-005` set for this very module: *"a scan written first would fail on
day one and acquire exceptions."* Nothing in this series authorizes a tag, a
publish or a release; the cut is **exit criterion 7** and the owner's
alone.

This series is the whole of `0.87.0`'s documentation scope, authorized by
the owner on 2026-12-29. It carries **45 corrections across 22 files**,
two restructurings, one security-document edit, and **two new `docs_scan`
rules — 11 and 12**, which are the first rules in this project that run
**tree → document** instead of document → tree. It is governed by
[`RFC 049`](../../accepted/049-the-other-direction.md), **accepted
2026-12-29**, which satisfies entry criterion 1 (`RFC 029 §3.4`).

## Why this series exists

Every documentation mechanism this project has runs in one direction.
`docs_scan`'s ten rules, `mdbook-linkcheck2`, the `DEC-028` sweep's pass 5
and `spec_scan` all take **a claim that is written down** and check it
against the tree. None of them asks the reverse question: *this is true of
the product — does the document that should say so, say so?*

A rule that reads a claim can only ever be as complete as the claims that
happen to be written. **Omission is invisible to it by construction, not
by narrowness** — widening any existing rule along its own axis would not
have caught one item below. That is why a complete, passing scan suite left
all of this standing — the oldest of them for **73 releases**, measured
against this repository's 80 release tags (`overview.md` still denied a team
concept after Teams shipped at `0.16.0`).

The three findings that show the cost, and they are the three to read
first:

- **`observability.md` tells an operator there is no liveness endpoint**,
  recommends hitting `/login` instead, and says to open an issue for one.
  `GET /health` is public, returns `200 ok`, has shipped since the **v0.2**
  migration, is in `external-design.md:618`, is documented correctly in
  `deployment.md` and `first-run.md`, and **four workflows curl it**
  (`release.yml:206`, `image.yml:100`, `test.yml:192`,
  `env-example-walk.yml:131`). `AUD-002`.
- **`upgrade-runbook.md` contains zero occurrences of "postgres" or
  "mariadb"** across 200 lines, and **every database command in it is
  `sqlite3`** (2 of them, beside 4 backend-agnostic `systemctl` and 4 `cp`)
  — in the one document in this tree that can destroy data. `AUD-002`.
- **`peisear-storage`'s crates.io landing page is wrong in five ways**,
  including a `peisear-storage-postgres` crate that never existed. These
  are the highest-visibility documents the project publishes. `AUD-004`.

Note what the project already does right, because it is the model for
rule 11: `backup.md:1-12` names all three backends in its first
paragraph, and `install.md` and `scaling.md` do the same. The documents
edited **when** a backend landed are correct. The ones that merely
*became* wrong are not.

## One correction that is not a defect

`hardening.md:64-66` argues that SQL injection is impossible because
every query uses `?N` placeholders and interpolation occurs nowhere, and
offers *"a grep will confirm this."* All three sentences now fail:
production queries use **bare `?`** since `0.75.0`, **five** storage files
build query text with `let query = format!`, and the grep disconfirms it.

**The security property still holds and this is not a vulnerability.**
`NFR-SEC-001` is correct and narrow — *"String interpolation **of user
input** into SQL MUST NOT occur"* — and only dialect-selected static
predicates are interpolated, with `placeholder_order` standing guard over
placeholder order. The document widened its own requirement and then
argued from the widened version. Fix the prose; do not touch the queries.
`AUD-003`.

## Rounds

**Round 1 — the corrections. Every unit here lands before round 3.**

| Unit | Subject | Errata rows |
|---|---|---|
| [`AUD-001`](./AUD-001-the-architecture-pages.md) | `docs/architecture/` — overview, crate boundaries, Leptos SSR | 1–6, 8, 9, 10 |
| [`AUD-002`](./AUD-002-the-operations-pages.md) | `docs/operations/` and `guides/` — the `/health` denial, the one-backend runbook | 11–15 |
| [`AUD-003`](./AUD-003-the-security-document.md) | `docs/security/hardening.md` in full, plus its access-control paragraph | 18–24, 42 |
| [`AUD-004`](./AUD-004-the-published-landing-pages.md) | `crates/*/README.md`, `peisear/src/lib.rs`, `spec_scan.rs` | 25–34 |
| [`AUD-008`](./AUD-008-the-repository-surfaces.md) | `infra/`, `Cargo.toml`, `style/tailwindcss/` | 36–39 |

**Round 2 — the two restructurings. After round 1, before round 3.**

| Unit | Subject | Errata rows |
|---|---|---|
| [`AUD-005`](./AUD-005-the-map-replaces-the-tree.md) | `workspace-layout.md`: **write the map, then delete the tree** | 7, 41 |
| [`AUD-006`](./AUD-006-the-handoffs-table.md) | `rfcs/README.md`: **retire the table and correct what it proved** | 44, 45 |
| [`AUD-007`](./AUD-007-the-index-that-cannot-drift.md) | `docs/README.md` becomes exhaustive | 16, 17, 40, 43 |
| [`AUD-011`](./AUD-011-the-pages-rule-11-will-fail.md) | The four pages rule 11 fails that no other unit corrects | — |

**Round 3 — the rules. Last, and only once rounds 1 and 2 are green.**
`AUD-009` depends on `AUD-011` specifically: rule 11's derived population
has **10 failures today**, and without `AUD-011` four of them survive into
round 3 and the rule arrives red.

| Unit | Subject | Errata rows |
|---|---|---|
| [`AUD-009`](./AUD-009-rule-11-every-backend-or-one.md) | **Rule 11** — every backend, or one named scope | 35 |
| [`AUD-010`](./AUD-010-rule-12-the-index-against-the-tree.md) | **Rule 12** — `docs/README.md`'s link set against `docs/` | — |

## Two instructions that apply to every unit here

**Re-measure at source before you correct.** Every figure below was
measured on 2026-12-29 against `bb34bea`. If your measurement disagrees
with the table, **your measurement wins and the unit says so** — report
the discrepancy rather than editing to match this document. That is the
whole subject of this series.

**State what you checked and what you did not.** A row you corrected
without opening the source it claims about is a claim with no citation,
which is the defect class this series exists to close.

**Say whether you swept the document or only its listed rows.** Each unit
below names specific rows, and correcting exactly those is enough to pass
it. But omission is this series' whole subject, so the report must say which
of the two it did — *"the nine rows, and the rest of the document not
read"* is a complete answer and a useful one; silence is not. `AUD-001`
raised this: its work was correct and its report did not state the bound.

## The 45 corrections

Measured 2026-12-29 against `bb34bea`. "Wrong" is the document's present
claim; "Right" is what the tree says.

| # | File | Line(s) | Wrong | Right |
|---|---|---|---|---|
| 1 | `docs/architecture/overview.md` | 14 | Storage is `sqlx` + SQLite | three backends, `0.56.0` / `0.75.0` |
| 2 | `docs/architecture/overview.md` | 16 | styling via CDN | vendored in `static/` since `0.32.0` |
| 3 | `docs/architecture/overview.md` | 29 | `handlers/{auth,projects,issues,root}.rs` | 16 files under `handlers/` |
| 4 | `docs/architecture/overview.md` | 50–51 | binary + `data/app.db` is the artifact | SQLite only |
| 5 | `docs/architecture/overview.md` | 60–63 | no org or team concept yet | Teams shipped `0.14.0`–`0.16.0` |
| 6 | `docs/architecture/overview.md` | 64–65 | not an API server, one JSON endpoint | six, and `FR-API` is `Implemented` `P1` |
| 7 | `docs/architecture/workspace-layout.md` | 43 | `peisear-core` deps: serde, chrono, thiserror only | `peisear-i18n` too |
| 8 | `docs/architecture/crate-boundaries.md` | 131 | `peisear-web` depends on all four above | five; its own `:154-157` agrees |
| 9 | `docs/architecture/crate-boundaries.md` | 201 | a new crate alongside the existing five | six implementation crates |
| 10 | `docs/architecture/leptos-ssr.md` | 39–41 | only JS is `board.js`, ~2 KB, board view only | five files, 72,806 B, `search.js` every page |
| 11 | `docs/operations/observability.md` | 73–91 | no liveness endpoint; use `/login`; open an issue | `GET /health`, public, since `v0.2` |
| 12 | `docs/operations/upgrade-runbook.md` | 9, 13, 138–141 | binary plus a `static/` directory to copy | embedded since `FIV-005` |
| 13 | `docs/operations/upgrade-runbook.md` | 79, 98, 102, 133, 161 | every **database** command assumes SQLite, and the rollback copies a SQLite file | three backends; scope or cover each |
| 14 | `docs/operations/README.md` | 9–10 | `backup.md` is about your SQLite database | it covers three backends |
| 15 | `docs/guides/README.md` | 11–14 | PostgreSQL is a capability still to land | shipped `0.56.0`; MariaDB `0.75.0` |
| 16 | `docs/README.md` | 39–43 | 3 of 8 `operations/` pages | eight |
| 17 | `docs/README.md` | 76–81 | omits `development/migrations.md` | two development pages |
| 18 | `docs/security/hardening.md` | 64–66 | every query `?N`; no interpolation anywhere | bare `?`; `format!` in five files; `placeholder_order` is the guard |
| 19 | `docs/security/hardening.md` | 75 | the one piece of hand-written JS | five shipped scripts |
| 20 | `docs/security/hardening.md` | 111 | payload is `{sub, email, iat, exp}` | five fields, incl. `ses` (`0.71.0`) |
| 21 | `docs/security/hardening.md` | 20–21, 112–114 | token loss mitigated by `JWT_SECRET` rotation | logout revokes server-side (`SES-001`) |
| 22 | `docs/security/hardening.md` | 128–133 | `?3`/`?4` and `updated_at = CURRENT_TIMESTAMP` | bare `?`, trigger-owned, guard predicate |
| 23 | `docs/security/hardening.md` | 60–145 | eight subsections | `NFR-SEC-008`/`009` absent |
| 24 | `docs/security/hardening.md` | 172–176 | SQLite and PostgreSQL | MariaDB hits the same path |
| 25 | `crates/peisear-storage/README.md` | 9–11 | feature flag *or* a `peisear-storage-postgres` crate | feature flag, settled `0.56.0` |
| 26 | `crates/peisear-storage/README.md` | 14 | `Pool` is swap preparation | three real aliases, `dialect.rs:201/204/210` |
| 27 | `crates/peisear-storage/README.md` | 18–20 | five `StorageError` variants | seven; `Conflict`, `Validation` absent |
| 28 | `crates/peisear-storage/README.md` | 22 | four query modules | 19 `pub mod` |
| 29 | `crates/peisear-storage/README.md` | 23 | `?N`, no interpolation | as #18 — and on crates.io |
| 30 | `crates/peisear-core/README.md` | 11–12 | deps: serde, chrono, thiserror | `peisear-i18n` too |
| 31 | `crates/peisear-i18n/README.md` | 19–21 | core, notify, web depend on it | `peisear-storage` too |
| 32 | `crates/peisear-notify/README.md` | 3 | `[peisear](../../README.md)` | dead on crates.io; the only relative link |
| 33 | `crates/peisear/src/lib.rs` | 6 | split across five sibling crates | six; published to docs.rs |
| 34 | `crates/peisear-web/src/spec_scan.rs` | 79 | `…requirement_entries_is_174…` | `…_182_…` |
| 35 | `crates/peisear-web/src/docs_scan.rs` | 7–55 | numbered summary runs 1–5, 7, 10 | rules 6, 8, 9 exist in the body — **declared in the header itself and deliberately deferred**: housekeeping, not a false claim |
| 36 | `style/tailwindcss/README.md` | 112 | CDP driver is at `.git-exclude/tools/cdp.mjs` | `browser-checks/cdp.mjs`, committed |
| 37 | `infra/README.md` | 11 | once the `storage-postgres` crate lands | no such crate; a feature flag |
| 38 | `infra/README.md` | 20–21 | four workflows | six |
| 39 | `Cargo.toml` | 7–9 | future crates: PostgreSQL backend, … | shipped |
| 40 | `docs/README.md` | 41 | `backup.md` is SQLite online backup and cold copy | it covers three backends — second copy of #14 |
| 41 | `docs/architecture/overview.md` | 74 | `workspace-layout.md` is "the file tree" | third promise of exhaustiveness (`AUD-005`) |
| 42 | `docs/security/hardening.md` | 18–19 | local users mitigated "not by peisear itself" | `NFR-SEC-008` since `0.78.0` |
| 43 | `docs/book.toml` | 44–45 | `history/` excluded "per its own section of `docs/README.md`" | `docs/specification/README.md:15`; "history" occurs **0×** in `docs/README.md` |
| 44 | `rfcs/README.md` | 18 | `handoffs/` is "keyed by RFC number" | own sequence; **20 of 41** rows read *not RFC-governed* |
| 45 | `rfcs/README.md` | 172–173 | state "inherited from the RFC number they are keyed to" | same — and `AUD-006` deletes the only disproof |

## Checked and clean — do not re-derive these

Recorded so that the next round does not spend measurement on them:

- **Both specifications.** *Covers release* reads `0.86.0` in each,
  Appendix C rows present, `spec_scan`'s 182-entry guard green, nothing
  `Divergent` without a `§10` entry, and `external-design.md`'s route
  table correct on every route sampled. Not censused — see *Out of scope*.
- **`docs/SUMMARY.md`** — **31 pages on disk, 31 listed, exactly
  complete.** It is correct in all seven sections. Its completeness is
  **not** enforced by anything, which is `AUD-010`'s subject.
- **`docs/operations/backup.md:1-12`** — correct, and the model for
  rule 11.
- **`overview.md`'s stack table**, every row but #1 and #2 — axum 0.8,
  tokio, leptos 0.8 `ssr`, jsonwebtoken 9, argon2 0.5, validator 0.18,
  Rust 1.88, Edition 2024 all match `[workspace.dependencies]`.
- **`docs/src/assets/`** — all eight images present. `book.toml` records
  why the misleading `src/` name must **not** be renamed: the root
  `README.md` points at it with an absolute URL pinned to `main`. **Leave
  it.**
- **`crates/peisear-web/README.md`** and **`crates/peisear-auth/README.md`**
  — accurate.
- **`scaling.md:211-212`**, *"future Team / organisation features"* — a
  hierarchical organisation tier above flat Teams genuinely does not
  exist. **Leave it.**
- **`background-jobs.md:122`** — *"no dedicated `/healthz` endpoint that
  reports on the job specifically"* is **true as written**. It is the
  sibling sentence in `observability.md` that is wrong. **Do not touch
  this line**; `AUD-002` says why.
- **`.env.example`** — gated by rule 7; deferred to the gate rather than
  re-read.
- **`docs/specification/history/`** — frozen and correctly described.

## Out of scope, recorded as such

`requirements.md` (11,986 lines) and `external-design.md` (2,807) were
checked **on the specific claims this series touches** and on their
release headers — **not censused**. An earlier sample of 16 of 182 entries
found no discrepancy; that is a sample, not a clean bill, and the 117
entries citing no mechanism remain an open item from an earlier round.
Individual RFCs and handoffs under `rfcs/` were not read for content, per
`RFC 019`'s own ruling that handoffs are execution records.

`ROADMAP.md` is not in this series.
