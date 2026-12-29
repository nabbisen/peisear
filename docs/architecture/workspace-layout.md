# Workspace Layout

peisear is a Cargo workspace containing seven published crates and an
`infra/` directory.

**This page is a map, not a tree.** It states the crate graph and the
two rules below, which are true by construction and do not rot; it
does not enumerate files, because a file list goes stale the moment a
module is added or split and nothing re-derives it. For the real
contents of any directory, `ls` is always current and this page does
not try to compete with it.

## The crates, by dependency

| Crate | Depends on (internal) | Owns |
|---|---|---|
| `peisear-i18n` | none — the one leaf | Every user-visible string: `MessageKey`, `Locale::render`, the §1.7 vocabulary guard |
| `peisear-core` | `peisear-i18n` | Pure domain types: `User`, `Project`, `Issue`, `IssueStatus`, `Priority`, `CurrentUser` |
| `peisear-auth` | none | Password hashing (argon2id), JWT issue/verify, `AuthError` |
| `peisear-storage` | `peisear-auth`, `peisear-core`, `peisear-i18n` | Persistence: `StorageError`, the `Pool` alias, per-table query modules, three migration sets |
| `peisear-notify` | `peisear-core`, `peisear-i18n`, `peisear-storage` | Notification dispatch: detection → filter/cooldown → per-channel send |
| `peisear-web` | `peisear-core`, `peisear-auth`, `peisear-i18n`, `peisear-storage`, `peisear-notify` | The HTTP surface — axum, Leptos, handlers, components. Library-only |
| `peisear` | `peisear-core`, `peisear-auth`, `peisear-storage`, `peisear-notify`, `peisear-web` | The facade: `[[bin]] name = "peisear"`, re-exports four of the five as `peisear::{core,auth,storage,web}` |

See [Crate boundaries](crate-boundaries.md) for the rule each
dependency enforces and why the split exists — this table is the
current graph, not the rationale behind it.

Outside `crates/`: `docs/` (this book), `rfcs/` (RFCs and handoffs),
`style/` (Tailwind build tooling), `browser-checks/` (headless-Chromium
verification scripts), `infra/` (Dockerfile, compose, Terraform, GitHub
Actions anticipated — see
[infra/README.md](https://github.com/nabbisen/peisear/blob/main/infra/README.md)),
and the usual root files (`Cargo.toml`, `README.md`, `CHANGELOG.md`,
`ROADMAP.md`, `.github/`, …).

## Module style

The source tree follows the Rust 2018+ module layout. A module `foo`
is declared in `src/foo.rs`, and any submodules live alongside it in
`src/foo/`. There are **no `mod.rs` files** — a glance at the file
names alone tells you the module graph.

## Asset resolution

- **Migrations** are embedded at compile time via `sqlx::migrate!()`,
  relative to the `peisear-storage` crate's `CARGO_MANIFEST_DIR`, so
  the binary ships with them baked in. Three directories, one per
  backend: `migrations/` (SQLite, the default), `migrations-postgres/`,
  `migrations-mariadb/`.
- **Static files** — eight, all under `crates/peisear-web/static/`:
  `app.css`, `board.js`, `calendar.js`, `daisyui.min.css`, `dm.js`,
  `plan.js`, `search.js`, `tailwind.css` — are embedded into the
  binary at compile time (`crates/peisear-web/src/static_assets.rs`,
  via `include_dir!`, `FIV-005`, 0.53.0) and served from memory, with
  no runtime dependency on the server's working directory. `cargo
  install peisear` and a release archive both publish the binary
  alone — `static/` is not a separate directory to place beside it.
  `static/` lives inside this crate, not at the workspace root
  (`FIV-007`, 0.53.0): `include_dir!` cannot reach outside the
  package directory it is compiled in, which `cargo publish`'s own
  verification build enforces and nothing else in this project's
  gates did until that command ran. See
  [../operations/deployment.md](../operations/deployment.md).

## Next

- [Crate boundaries](crate-boundaries.md) — why the split, and the
  rule each boundary enforces
- [Leptos SSR](leptos-ssr.md) — why `src/components/` exists at all
