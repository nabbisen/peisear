# Overview

peisear is a small, typed, self-hosted web application. It aims to be
big enough to be genuinely useful and small enough that one person
can read and reason about the whole thing.

## Stack

| Layer | Choice |
|---|---|
| Language | Rust 1.88+ (Edition 2024) |
| Web | `axum` 0.8 |
| Async | `tokio` |
| Storage | `sqlx` 0.8 — SQLite (default, WAL, FKs on), PostgreSQL (`0.56.0`) or MariaDB (`0.75.0`) |
| UI | `leptos` 0.8 (SSR-only feature) — server-rendered reactive components |
| Styling | Tailwind CSS + daisyUI, vendored into `static/` since `0.32.0` — no CDN |
| Auth | `jsonwebtoken` 9, `argon2` 0.5, HTTP-only cookies |
| Validation | `validator` 0.18 |

## Request lifecycle, in one diagram

```
    browser ─┬─► axum Router ─► extractor (AuthUser, MaybeAuthUser)
             │                   │
             │                   └─► verifies session cookie via
             │                       peisear-auth::jwt, then loads user
             │                       via peisear-storage::users
             │
             └─► handler (16 files under handlers/, e.g. auth, projects,
                  issues, root)
                  │
                  ├─► reads/writes via peisear-storage queries
                  ├─► constructs props (CurrentUser, Project, Issue…)
                  └─► returns Leptos view rendered to HTML
                         (components/* → RenderHtml::to_html)
```

The critical property: each arrow crosses exactly one crate boundary,
and that boundary has an explicit error type
([Crate boundaries](crate-boundaries.md) covers the details).

## Key non-stack choices

- **Templates are Rust.** Leptos `#[component]` functions with typed
  props replace what would be `.html.tera` or `.html.askama` files in
  a conventional stack. Auto-escaping is on; props are compile-time
  checked.
- **Migrations are embedded.** `sqlx::migrate!()` bakes the SQL into
  the binary at compile time — no separate migration tool, no runtime
  filesystem lookup.
- **One binary, one file — with SQLite.** `target/release/peisear` +
  `data/app.db` is the whole deployable artifact when the default
  `sqlite` feature is selected; with `postgres` or `mariadb` the
  database is a separate server, not a local file. `static/` is
  embedded into the binary at compile time (`FIV-005`, 0.53.0), not
  shipped alongside it, for all three backends — `cargo install
  peisear` and a release archive both publish the binary alone.
- **Configuration is env-vars-only.** No config file format, no TOML
  parsing; see [Configuration](../getting-started/configuration.md).

## What peisear is not

- **Not a multi-tenant SaaS.** Access control is per user, not per
  tenant; Teams (`0.14.0`–`0.16.0`) group users and projects within a
  single install, they are not separate tenants.
- **Not primarily an API server.** There are six JSON endpoints — four
  under `/api/`: search, plus the read-only burnout/capacity/
  notifications endpoints under `/api/users/{user_id}/…`
  (`FR-API-001`, `Implemented`, `P1`) — plus kanban status change and
  schedule change in `handlers/issues.rs` — but everything else is
  classical server-rendered HTML with form POSTs.
- **Not yet reactive client-side.** Leptos is used in SSR mode only.
  See [Leptos SSR](leptos-ssr.md) for the rationale and
  [../guides/hydration-upgrade.md](../guides/hydration-upgrade.md) for
  the upgrade path.

## Where to next

- [Workspace layout](workspace-layout.md) — the crate graph
- [Crate boundaries](crate-boundaries.md) — the module theory
