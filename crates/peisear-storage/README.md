# peisear-storage

[![crates.io](https://img.shields.io/crates/v/peisear?label=me)](https://crates.io/crates/peisear)
[![crates.io](https://img.shields.io/crates/v/peisear-storage?label=peisear)](https://crates.io/crates/peisear-storage)
[![Rust Documentation](https://docs.rs/peisear-storage/badge.svg?version=latest)](https://docs.rs/peisear-storage)
[![Dependency Status](https://deps.rs/crate/peisear-storage/latest/status.svg)](https://deps.rs/crate/peisear-storage)

Persistence layer for [peisear](https://crates.io/crates/peisear).
SQLite (default), PostgreSQL and MariaDB are each a Cargo feature,
alternatives rather than additions, settled at `0.56.0` and `0.75.0`
respectively in favour of the feature flag — no sibling
`peisear-storage-postgres` crate exists or was ever shipped.

## API surface

The crate exposes:

- A `Pool` type alias — `sqlx::SqlitePool`, `sqlx::PgPool` or
  `sqlx::MySqlPool` depending on which backend feature is selected —
  so every query function in the crate takes `&Pool` regardless of
  backend.
- A `StorageError` enum carrying `Database`, `Migration`,
  `InvalidData`, `NotFound`, `Bootstrap`, `Conflict` and `Validation`
  variants — abstract over any specific backend's error vocabulary.
- 19 per-table query modules (`pool`, `users`, `projects`, `issues`,
  and others). All database access uses parameter binding — bare `?`
  placeholders, rewritten to PostgreSQL's `$N` form per dialect — and
  no **user input** is ever interpolated into query text; a handful
  of files splice in a dialect-selected static predicate with
  `format!`, never user data, under a standing guard
  (`placeholder_order`) that every production query's placeholders
  still read left-to-right.
- Embedded migrations via `sqlx::migrate!()`, baked into the binary
  at compile time.

## Example

```rust
use peisear_storage::{pool, projects};

let db = pool::connect("sqlite://data/app.db").await?;
pool::migrate(&db).await?;

let projects = projects::list_for_user(&db, "user-id").await?;
```
