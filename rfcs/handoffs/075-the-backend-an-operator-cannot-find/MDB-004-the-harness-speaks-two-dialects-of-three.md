# MDB-004 — the harness speaks two dialects of three

**Governing RFCs**: [`RFC 028`](../../accepted/028-a-third-database-and-the-truth-about-the-second.md)
`§7` (the conformance leg), [`RFC 021`](../../accepted/021-what-supported-means.md)
`§3` condition 3.
**Series**: [075](README.md). **Blocks**: `MDB-005`, then `MDB-002`.
**Added 2026-12-06** from `MDB-003`'s Findings C, D and E.

## §1 — why this unit comes first

`MDB-003` ran `peisear-web`'s 35 derived targets against a real `mariadb:11`:
**20 pass, 15 fail.** Of those 15, four fail for reasons the product is not
responsible for — the test layer itself speaks SQLite and PostgreSQL and not
MariaDB. **Fix those first**, so that afterwards every remaining red target is a
product defect and the count means something.

| finding | site | real error |
|---|---|---|
| **E** | `crates/peisear-web/tests/calendar.rs:64`–`69` | `error[E0425]: cannot find value 'COLUMN_QUERY'` — two `const` branches, `sqlite` and `postgres`, no third. **The only target of 35 that fails to compile.** |
| **C** | `crates/peisear-web/tests/basis_route.rs:181` | `HY000/1210 "Incorrect arguments to mysqld_stmt_execute"` — `?1` reused twice becomes two bare `?`s on this backend, one bound value |
| **D** | `crates/peisear-web/tests/optimistic_lock_atomicity.rs:147`, `crates/peisear-web/tests/sprint_record.rs:135` | MariaDB's `CAST` has no `TEXT` target; it needs `CHAR` |

## §2 — what to do

1. **Finding E.** Give `COLUMN_QUERY` a `mariadb` branch:
   `information_schema.columns` with **bare `?`** placeholders, not
   PostgreSQL's `$1`/`$2`. The `postgres` branch models the shape; only the
   placeholder syntax differs.
2. **Finding C.** One call site, one line. `DIA-005` already swept every
   *production* site to bare `?` for exactly this reason and this test file was
   missed. `MDB-003` verified that `basis_route.rs:332`, `:426` and
   `today_panel.rs:267` use `?1` once each and are correct — **do not change
   them**, and confirm that yourself before touching anything.
3. **Finding D — extend `dialect::sql()`, do not branch the two helpers.**
   That function already owns this exact class of rewrite (`CAST(x AS BIGINT)`
   → `SIGNED`, added by `MDB-001`); a second mechanism beside it would be the
   *two rules for one input class* shape `RFC 022` was written against. Add
   `TEXT` → `CHAR` alongside `BIGINT` → `SIGNED`.
   **And record the limit in its doc comment**: `AS TEXT` appears **0** times
   under `crates/*/src`, so this rule exists for test call sites only. A reader
   must not conclude production emits it.

## §3 — acceptance

- **All 35 derived targets compile** under `--no-default-features --features mariadb`.
  This time the claim is reachable; `MDB-003` reported it false and was right to.
- The full population runs against a real `mariadb:11`, per-target outcomes
  reported. **Expect 15 − 4 = 11 still failing**, and report the real number:
  if it is not 11, that difference is itself a finding.
- `basis_route.rs:332`, `:426` and `today_panel.rs:267` are unchanged, and you
  say so.
- `dialect::sql()`'s doc comment records the `TEXT` → `CHAR` rule and names it
  as test-only.
- `cargo clippy --workspace --all-targets --no-default-features --features mariadb`
  — **newly possible once E is fixed.** Run it. If it is clean, say so; the CI
  step's `--lib --bins` narrowing can then be revisited, which is a finding to
  report, not a change to make here.

## §4 — what this unit does not do

- **Not Findings A or B.** Those are production SQL and are `MDB-005`'s. Leave
  the five `ON CONFLICT` sites and the two `ESCAPE '\'` sites alone.
- **No `MDB-002` claim**, no operations page, no `peisear-notify`, no check in
  `crates/`.
- **Do not fix `TestDatabase`'s `Drop`.** Carried item; name it if you meet it.
