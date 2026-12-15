//! `RFC 040` §4 / `ISSUE-009`: peisear links exactly one `rustls`
//! crypto-provider backend. Two active at once on the same `rustls`
//! build means nothing resolves the ambiguity at the first real TLS
//! handshake, and `rustls` refuses to guess -- it panics, and because
//! that panic happens inside a `tokio::spawn`'d task
//! (`peisear-notify`'s `dispatch_loop`) that this workspace never
//! restarts, the whole notification subsystem dies silently on first
//! real use. Measured directly before the fix: `wasm-smtp-tokio`'s own
//! default features pulled `rustls` with `aws-lc-rs` while `sqlx`'s
//! `runtime-tokio-rustls` pulled the same `rustls` with `ring`.
//!
//! **The fix is a `Cargo.toml` feature selection, not a runtime call**
//! (root `Cargo.toml`'s own comment on the `wasm-smtp-tokio` line
//! explains why), so nothing here enforces the fix *today* -- it
//! enforces that it stays true. The next dependency bump that
//! re-introduces a second backend is a `cargo update` away and reads
//! nowhere as a review comment; this module reads the one place both
//! backends would actually have to appear to matter: `Cargo.lock`.
//!
//! Follows [`crate::entry_criterion_scan`]'s split: a pure
//! [`violations`] over an [`Input`], and a thin [`real`] that reads
//! the filesystem.

use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The two `rustls` crypto-provider backend crates this project has
/// ever linked (`ISSUE-009`'s own `cargo tree` evidence). If
/// `Cargo.lock` ever names more than one of these as a top-level
/// package, two backend features reach the one `rustls` build Cargo
/// unifies onto, and the defect this module exists to catch is back.
pub(crate) const CRYPTO_PROVIDER_PACKAGES: &[&str] = &["ring", "aws-lc-rs"];

/// Package names declared as `[[package]]` / `name = "..."` blocks in
/// a `Cargo.lock` text, in file order. A lockfile can carry more than
/// one version of the same crate; duplicates are kept, since this
/// scan only ever checks *presence*, not count.
pub(crate) fn locked_package_names(lockfile: &str) -> Vec<&str> {
    lockfile
        .split("[[package]]")
        .skip(1)
        .filter_map(|block| {
            block.lines().find_map(|line| {
                let line = line.trim();
                line.strip_prefix("name = \"")
                    .and_then(|rest| rest.strip_suffix('"'))
            })
        })
        .collect()
}

pub(crate) struct Input<'a> {
    pub lockfile: &'a str,
}

/// Non-empty only when more than one of [`CRYPTO_PROVIDER_PACKAGES`]
/// is locked at once.
pub(crate) fn violations(input: &Input) -> Vec<String> {
    let names = locked_package_names(input.lockfile);
    let present: Vec<&str> = CRYPTO_PROVIDER_PACKAGES
        .iter()
        .copied()
        .filter(|p| names.contains(p))
        .collect();
    if present.len() > 1 {
        vec![format!(
            "Cargo.lock links more than one rustls crypto-provider backend: {} \
             -- the first real TLS handshake panics (RFC 040 / ISSUE-009); \
             peisear links exactly one",
            present.join(", ")
        )]
    } else {
        Vec::new()
    }
}

pub(crate) fn real() -> String {
    fs::read_to_string(repo_root().join("Cargo.lock")).unwrap_or_default()
}

#[cfg(test)]
mod tests;
