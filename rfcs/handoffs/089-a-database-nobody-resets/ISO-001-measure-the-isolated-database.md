# `ISO-001` — measure the isolated database, on CI's own runner

**Series**: [`089`](README.md) — read its `§1` and `§3` before this file.
**Governs**: [`RFC 045 §7`](../../accepted/045-a-database-nobody-resets.md)'s
own fallback clause, and the owner's commission of 2026-12-26.
**This unit measures. It does not decide and it does not merge.**

## Why this exists

`RFC 045 §3` rejected moving `dialect::postgres_tests` and
`dialect::mariadb_tests` to `pool::connect_isolated_test_database` — a fresh,
uniquely-named, migrated database per test — in favour of fresh identifiers on
a shared one. **That rejection was the architect's and it is now in doubt on
four counts:**

1. **The cost figure was wrong.** It said `CREATE DATABASE` plus a migration
   **64 times per run**. The real number is **37** (18 PostgreSQL tests take a
   pool, 19 MariaDB). The figure was then used to reject the alternative.
2. **It was never compared against what the job already pays.**
   `peisear-web`'s integration harness calls `spawn` at **365 sites in the
   test sources** — a count of call sites, *not* of runtime invocations, so
   treat it as order-of-magnitude — and under the postgres and mariadb feature
   builds that path goes through `connect_isolated_test_database`. The
   rejected remedy may be adding roughly a tenth to a bill the same job
   already pays. **Nobody has measured it.**
3. **It quoted the owner's cost sentences and inverted them.** A per-run
   machine cost is the *initial* cost he says he does not care about; the
   *continuous* cost is the discipline every future test in those modules must
   remember, and only the fresh-identifier design has one.
4. **The sharing has since produced three races, not one** — the migration
   race `MIG-001` closed, PostgreSQL's `users_email_key` collision, and
   MariaDB's `1213` deadlock, which **fresh identifiers cannot close** because
   four of its nine failures already strike rows carrying a fresh UUID id and a
   fresh UUID email.

**No number in this series has ever come from CI's own runner.** `PIN-001`
said so plainly under *What was not measured*, `RFC 045` carries it as a
caveat, and `SED-001` and `MIG-001` were both dev-machine measurements. **This
unit ends that**, and that is half its value.

## The two questions, each in the environment that answers it

**Do not mix them.** The cost question and the correctness question want
opposite environments, which is why this series kept getting one of them
wrong.

| question | environment | why that one |
|---|---|---|
| **Does isolation cost too much?** | **CI's own runner**, via `workflow_dispatch` | It is the only environment whose cost matters. A 32-core dev machine's wall clock says nothing about a 4-core hosted runner |
| **Does isolation make the modules correct?** | **the dev machine, unpinned** | 32-way concurrency is the *harsher* test. If isolation holds there it holds on a smaller runner; the reverse does not follow |

## Step 1 — implement isolation, on a measurement branch

Branch from `main` — `measure/iso-001` or any name you prefer, stated in the
report. **It is never merged.**

Replace each module's `migrated_pool()` with
`crate::pool::connect_isolated_test_database()`, which already exists for both
backends (`pool.rs:390` mariadb, `pool.rs:492` postgres) and already returns a
migrated `TestDatabase`. **Follow an existing caller rather than inventing the
pattern** — `notifications/tests.rs:21`, `issue_comments.rs:166`,
`optimistic_lock_guards.rs:77` and `session_generation_write_race.rs:30` are
four in this same crate. Mind that `TestDatabase` owns its pool and the
existing callers bind it before calling `.pool()`.

**`seed_one_issue` stays exactly as it is.** Do not give any row a fresh
identifier in this unit. That is `SED-001` step 2's subject and the whole point
is to learn whether it is still needed — **changing both at once destroys the
measurement.**

## Step 2 — the correctness question, on the dev machine

Both modules, **unpinned, twice consecutively against the same server**, which
is the property `RFC 045 §2` exists to create:

```
cargo test -p peisear-storage --no-default-features --features postgres --lib
cargo test -p peisear-storage --no-default-features --features mariadb  --lib
```

Run each **twice without recreating the container**, because a second run
against a database that already ran them is the actual property. State how the
container was made and that it was *not* recreated between the two runs.

**Report the error census either way**, as `MIG-001` did: `1062`, `1213`,
`23505`, and panics by file and line. **Classify from your own log, never from
a figure in a document** — `MIG-001` carried `RFC 045 §4.2`'s `17 + 1` split
into a log that held `18 + 0`, and that document had made the same kind of
move first.

**If isolation does not make both modules green unpinned twice, say so and
stop.** That is a complete answer and it settles `§3` in the other direction.
It is not a failure of this unit.

## Step 3 — the cost question, on CI's own runner

**No workflow file changes, on this branch or anywhere.** `CI` already carries
`workflow_dispatch` (`test.yml:7`), so:

```
gh workflow run CI --ref <your-branch>
gh workflow run CI --ref main
```

**Both**, so the comparison is same runner class, same day, same cache weather.
Then read **each job's own step timestamps** — not the run's summary duration,
which has reported a queue as a hang in this project before — for these two
steps on each side:

- `cargo test -p peisear-storage --no-default-features --features postgres --lib ...`
- `cargo test -p peisear-storage --no-default-features --features mariadb --lib ...`

Report a four-cell table: each backend, shared versus isolated, seconds from
the step's own `startedAt` and `completedAt`. **Also report the whole job's
duration on each side**, because a per-step figure hides a cost that landed
elsewhere.

CI runs these lines **pinned**, and that is correct for this question: pinned
is the shape CI runs today, so it is the only honest cost baseline. **The
unpinned cost is `PIN-002`'s question, not this one** — do not edit the
workflow to get it.

## What is banned

- **Do not merge the branch**, and do not push anything to `main`.
- **Do not change any file under `.github/`**, on any branch.
- **Do not touch `seed_one_issue` or any row identifier** (`SED-001` step 2).
- **Do not touch `pool::migrate`, `pool::connect`, or
  `connect_isolated_test_database` itself.** If the helper needs a change to
  serve these modules, **that is a finding — report it and stop**, because it
  would mean the helper does not already do what `§3` assumed it does.
- **No retry, no sleep, no test reordering, no `--test-threads=1`.**
- **Do not delete `migrated_pool()` from `main`.** Nothing lands from this
  unit.

## Proof required

1. The branch name, and the diff — expected to be the two fixtures only.
2. **Step 2's four runs** (two backends × two consecutive runs), each with its
   `test result:` line and its error census, and how the server was made.
3. **Step 3's four cells plus two job durations**, read from step timestamps,
   with both run IDs named.
4. `cargo fmt --all -- --check`, and clippy for **all three** feature sets —
   default, `postgres`, `mariadb` — each exit 0. The default-feature line alone
   cannot lint these files, because `dialect.rs` compiles both modules out.
5. **Where every number was taken**, per run: which is CI's runner and which is
   the dev machine, and the dev machine's core count.

## What happens after

**Nothing lands on this unit's say-so.** If the numbers favour isolation, the
change to `RFC 045 §5.1` and `§3` is **scope**, and by
[`RFC 047`](../../proposed/047-errata-not-scope.md) scope goes in a new RFC for
the owner to accept — not an edit to `RFC 045`. If they do not, `SED-001` step
2 resumes as written. **Either way the decision is the owner's and the report
is what he decides on.**

Report to
`.git-exclude/review-request/ISO-001-measure-the-isolated-database/README.md`.
