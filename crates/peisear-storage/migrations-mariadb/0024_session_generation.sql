-- 0024_session_generation.sql (MariaDB port, MDB-001)
--
-- Byte-identical intent to `migrations/0024_session_generation.sql`
-- -- see that file for the column's purpose, and
-- `migrations-postgres/0024_…` for the `migration_drift.rs`
-- numbering correction (`0024`, not the handoff's own `0023` --
-- already spent on this backend too, by this directory's own
-- `0023_rowid_surrogate_for_ordering.sql`).
--
-- `BIGINT`, not `INTEGER` (`CON-006`'s reasoning, carried to this
-- backend): see `0001`'s porting note. Same reasoning the
-- PostgreSQL port gives for the identical substitution.

ALTER TABLE users ADD COLUMN session_generation BIGINT NOT NULL DEFAULT 0;
