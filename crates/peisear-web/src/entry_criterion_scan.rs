//! Entry criterion 1, checked (`DOCS-011`, `RFC 029` §3.4/§1.4(a)).
//!
//! A series directory under `rfcs/handoffs/` may not start a unit until its
//! governing RFC is accepted: its `README.md` must name a path under
//! `rfcs/accepted/` that exists. The owner settled this 2026-11-26. Until now
//! nothing checked it -- confirmed 2026-12-05 by `grep -rni 'entry criterion'
//! crates/ --include='*.rs'` returning 0 -- so it was stated in prose, met by
//! hand, and asserted in each series `README.md` by the architect, who is the
//! same person it constrains.
//!
//! **Floored at series `069`.** Measured against the record rather than
//! assumed: every series directory below `069` (`060`, `065`, `068` checked
//! directly, and none from `001` carries the pattern at all) names no
//! `rfcs/accepted/` path anywhere in its `README.md` -- the convention began
//! at `069` and did not apply retroactively. A floor below `069` would report
//! every earlier series as missing something it was never required to have.
//!
//! **What counts as "names a path"**: the first markdown link in the
//! `README.md` whose target resolves (relative to the README's own
//! directory, two levels under the repository root) to a path under
//! `rfcs/accepted/`. Prose that merely mentions `RFC 024` without a link does
//! not count -- every series at or above the floor happens to use a link for
//! this, and a prose-only mention would be a real gap, not a false alarm, if
//! one is ever found.
//!
//! **This check's first subject is the file that declares it.** Series
//! `074`'s own `README.md` names `rfcs/accepted/029-only-a-check-keeps-a-
//! document-honest.md`, and is not special-cased: it is read as one series
//! among the others, the same way every series after it will be.
//!
//! **What this does not check**: whether the named RFC's questions are
//! resolved (entry criterion 2, a judgement) or whether the path's *content*
//! says anything in particular -- only that it exists.

use std::fs;
use std::path::{Component, Path, PathBuf};

pub(crate) fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The leading run of ASCII digits in a directory name (`"069-..."` -> 69,
/// `"004a-..."` -> 4, `"0013-..."` -> 13). Every series directory this
/// project has ever used, including the duplicate-numbered ones below the
/// floor, starts this way.
pub(crate) fn series_number(dir_name: &str) -> Option<u32> {
    let digits: String = dir_name
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

/// The first markdown link target in `text` that names a path under
/// `accepted/` once resolved relative to `from_dir` (repo-root-relative,
/// e.g. `"rfcs/handoffs/069-the-session-that-cannot-be-ended"`).
pub(crate) fn named_accepted_path(from_dir: &str, text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(rel) = text[i..].find("](") {
        let start = i + rel + 2;
        let Some(end_rel) = text[start..].find(')') else {
            break;
        };
        let target = &text[start..start + end_rel];
        let target = target.split('#').next().unwrap_or(target);
        if !target.is_empty() && !target.contains("://") {
            let mut buf = PathBuf::from(from_dir);
            for c in Path::new(target).components() {
                match c {
                    Component::ParentDir => {
                        buf.pop();
                    }
                    Component::Normal(n) => buf.push(n),
                    _ => {}
                }
            }
            let resolved = buf.to_string_lossy().replace('\\', "/");
            if resolved.starts_with("rfcs/accepted/") {
                return Some(resolved);
            }
        }
        i = start + end_rel + 1;
        if i >= bytes.len() {
            break;
        }
    }
    None
}

/// The floor below which no series is a subject of this check -- see the
/// module doc comment for how it was confirmed against the record.
pub(crate) const FLOOR: u32 = 69;

pub(crate) struct Input<'a> {
    /// `(directory name, README.md text)` for every entry under
    /// `rfcs/handoffs/`, any floor.
    pub series: Vec<(String, String)>,
    /// Does this repo-root-relative path exist?
    pub exists: &'a dyn Fn(&str) -> bool,
}

/// Every rule breach, each naming the series and the path (or its absence).
pub(crate) fn violations(input: &Input) -> Vec<String> {
    let mut out = Vec::new();
    for (dir, text) in &input.series {
        let Some(n) = series_number(dir) else {
            continue;
        };
        if n < FLOOR {
            continue;
        }
        let from_dir = format!("rfcs/handoffs/{dir}");
        match named_accepted_path(&from_dir, text) {
            None => out.push(format!(
                "entry criterion 1: {dir}/README.md names no rfcs/accepted/ path"
            )),
            Some(path) if !(input.exists)(&path) => out.push(format!(
                "entry criterion 1: {dir}/README.md names {path}, which does not exist"
            )),
            Some(_) => {}
        }
    }
    out
}

pub(crate) fn real() -> Vec<(String, String)> {
    let root = repo_root();
    let handoffs = root.join("rfcs").join("handoffs");
    let Ok(entries) = fs::read_dir(&handoffs) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let path = e.path();
        if !path.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        let readme = path.join("README.md");
        if let Ok(text) = fs::read_to_string(&readme) {
            out.push((name, text));
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests;
