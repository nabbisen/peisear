//! `IDX-001` (`RFC 044 §5.2`): every RFC file under `rfcs/accepted/` and
//! `rfcs/done/` appears in `rfcs/README.md`, the page `RFC 000` names as
//! what a new contributor reads first. **A directory walk and a substring
//! test** -- the handoff's own words, and [`entry_criterion_scan`]'s split
//! of a pure [`violations`] over an [`Input`] and a thin [`real`] that
//! reads the filesystem, so every rule is testable by constructing `Input`
//! directly.
//!
//! **A new module, not an addition to `entry_criterion_scan`.** That module
//! never walks `rfcs/accepted/` as a directory -- it only asks, for each
//! series' own linked path, whether that one path exists. Sharing the file
//! would save only its three-line `repo_root` helper, which every scan
//! module in this crate already carries its own copy of rather than share;
//! a separate module stays the established shape and costs about the same
//! either way.
//!
//! **Only the "file present in the index" direction is checked.**
//! `rfcs/README.md`'s own links already all resolve -- verified directly
//! (95 links, 2026-12-24, 0 dead) rather than taken on the row's word -- so
//! the direction worth a standing check is the other one.
//!
//! [`entry_criterion_scan`]: crate::entry_criterion_scan

use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The two folders this check's population is drawn from. `archive/` and
/// `proposed/` are excluded because both are empty today (confirmed
/// directly, not assumed) and `rfcs/handoffs/` is not an RFC folder at all
/// -- the handoff's own `§6`.
pub(crate) const FOLDERS: &[&str] = &["accepted", "done"];

pub(crate) struct Input {
    /// `(folder, filename)` for every `NNN-slug.md` file directly under
    /// `rfcs/accepted/` and `rfcs/done/`.
    pub(crate) files: Vec<(String, String)>,
    /// The raw text of `rfcs/README.md`.
    pub(crate) index_text: String,
}

/// Every file in `input.files` whose name is not a substring of
/// `input.index_text`, each message naming the folder and the file so a
/// red run states which population member is missing, not that a count
/// disagrees.
pub(crate) fn violations(input: &Input) -> Vec<String> {
    input
        .files
        .iter()
        .filter(|(_, name)| !input.index_text.contains(name.as_str()))
        .map(|(folder, name)| {
            format!("rfc index: rfcs/{folder}/{name} is missing from rfcs/README.md")
        })
        .collect()
}

pub(crate) fn real() -> Input {
    let root = repo_root();
    let rfcs = root.join("rfcs");
    let mut files = Vec::new();
    for folder in FOLDERS {
        let dir = rfcs.join(folder);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "md")
                && let Some(name) = path.file_name().and_then(|n| n.to_str())
            {
                files.push((folder.to_string(), name.to_string()));
            }
        }
    }
    files.sort();
    let index_text = fs::read_to_string(rfcs.join("README.md")).unwrap_or_default();
    Input { files, index_text }
}

#[cfg(test)]
mod tests;
