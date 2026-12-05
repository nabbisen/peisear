//! The changelog policy, checked (`docs/development/changelog-and-releases.md`).
//!
//! `CHANGELOG.md` is the one place release notes live, and it stays a readable
//! size by holding **the current series only**: older series are *moved*, never
//! copied, into one file each under `changelog/`. That arrangement is easy to
//! break silently -- a version left in two files, an archive nothing links to, a
//! document linking to a section that has since moved -- so the rules are read
//! from the files rather than trusted:
//!
//! 1. **Each version appears in exactly one file** across `CHANGELOG.md` and
//!    `changelog/*.md`.
//! 2. **`CHANGELOG.md` holds only the current series** -- the series of the
//!    workspace version. Before 1.0.0 a series is ten minor versions
//!    (0.1-0.9, 0.10-0.19, ...); from 1.0.0 it is one major version.
//! 3. **Each archive file holds one whole series**, the one its name says, and
//!    no `[Unreleased]`.
//! 4. **Every archive is linked from `CHANGELOG.md`, and every relative link
//!    in `CHANGELOG.md` or inside an archive itself resolves** (`DOCS-010`
//!    widened this from `CHANGELOG.md`'s own links only).
//! 5. **No markdown file links to a section that has moved**: a link into
//!    `CHANGELOG.md` or `changelog/*.md` with a `#fragment` must name a section
//!    that is in that file.
//! 6. **The workspace version has a dated section in `CHANGELOG.md` --
//!    or in a linked archive, when that version is already released**
//!    (`DOCS-010` widened this from `CHANGELOG.md` only).
//! 7. **Every released version — every real `git tag` — has a section
//!    somewhere**, `CHANGELOG.md` or an archive (`REL-0.55.0` round 2,
//!    `§10`: `b002284` removed `## [0.54.0]`'s heading while rewriting the
//!    section above it, and rules 1-6 all passed on the file that
//!    produced — none of them ask which versions *ought* to have a
//!    section, only whether the ones present are arranged consistently).
//!    Tags, never a hand-maintained list: the tag is the fact a release
//!    happened, and a list is a second place to forget one. This rule
//!    survives a future changelog archive unchanged — `homes` (rule 1's
//!    own map of every version to the file it lives in) already looks in
//!    both places, so widening where releases are recorded needs no
//!    change here.
//!
//!    **`DOCS-009`/`ISSUE-007`: a queued CI run can execute after a tag
//!    it does not contain.** `0.75.0` was tagged and pushed while an
//!    earlier commit's own CI run sat queued; by the time that run
//!    reached this rule, 46 minutes later, the tag already existed, and
//!    the rule failed a tree that was never meant to carry that
//!    section. **Rule 7 now skips a tag only when that tag's own commit
//!    is a strict descendant of the commit under test** — a release
//!    that had not happened yet as of this tree. A tag whose commit is
//!    an ancestor, is the same commit, or is unrelated (`0.2.0`, on
//!    early history unreachable from `main`, whose notes exist only in
//!    `changelog/0.1-0.9.md`) is still checked; only a genuinely future
//!    tag is skipped. **The limit stated plainly**: this rule reads the
//!    working tree's own changelog, never the tag's — a later commit
//!    that deletes an archive section still fails this rule for every
//!    tag whose notes lived there, exactly as before.
//!
//! **Every rule above is about the arrangement being self-consistent**, not
//! about how a section is written. A rule requiring a section to open with a
//! particular heading was removed before it took effect -- see the note above
//! [`violations`] -- because that is a format decision and format decisions are
//! the owner's.
//!
//! **Two widenings the owner decided on 2026-11-26, written here by
//! `DOCS-010`.** Rule 4 now follows an archive's own links, not only
//! `CHANGELOG.md`'s -- measured **18** dead on the tree before this round
//! (by occurrence, not unique target; the module's own prior figure of
//! **17** was itself stale, confirmed against the archive's unchanged
//! history), repaired per `docs/development/changelog-and-releases.md`'s
//! own decided form: a sibling archive file under `changelog/`, or an
//! absolute URL pinned to a tag. Five of those eighteen named
//! `docs/spec/peisear-feature-spec-v2.1.md`, which `git log --all` shows
//! this repository has never contained at any path -- de-linked rather
//! than repointed, since there is nothing to point at. One pre-`0.16.0`
//! batch of five has no tag to pin to at all (tagging started later in
//! this project's life); pinned instead to the commit that both wrote
//! that record and first added the pages it cites, which is a more
//! precise anchor than any tag would be.
//!
//! Rule 6 now also accepts the workspace version's dated section in a
//! **linked archive, when that version is already released** (a real
//! tag, read the same way rule 7 already does -- no new input, no
//! network). This is what makes `DEC-055`'s *"in its own commit"*
//! achievable for the first time: move first, and the version is still
//! untagged, so this clause does not yet apply and rule 6 keeps its full
//! force; move after tagging, and the archive now satisfies it. **The
//! residual this clause carries, named rather than discovered later**:
//! between a tag and the next version bump it would also accept a
//! premature rollover of the live series into an archive -- a smaller
//! window than the one it closes, since the previous state failed
//! `DEC-055`'s own move every ten releases without exception.
//!
//! **What this does not check**, so nobody reads more into a green run: that an
//! external URL (including the release-notes link in a tag message) resolves --
//! nothing here goes to the network; that a tag's message carries the link --
//! that is the release procedure, done by hand; whether a section's *content*
//! is any good; and links written in anything but inline markdown form
//! `[text](target)` (reference-style definitions are not read). Rule 7 reads
//! local `git tag` output (via [`released_tags`]) -- the same class of read as
//! every file this module already reads, not the network either.
//!
//! The rules are a pure function of text ([`violations`]) so each can be
//! **planted** by editing the real files in memory: a rule never seen to fail
//! is not evidence, and every one below has a test that breaks it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

type Version = (u32, u32, u32);

// The `Highlights` heading mandate was removed 2026-09-25 before it took
// effect. It came from another project's changelog policy, picked up from a
// tree in `.git-exclude/tmp/`, and no decision here adopted it -- a scan that
// fails `cargo test` unless a release section opens with a particular heading
// is a format rule, and format rules are the owner's. The rest of this module
// checks that the *arrangement* is self-consistent, which is a property, not a
// style. If a Highlights convention is ever wanted, it is one decision and ten
// lines away.

fn parse_version(s: &str) -> Option<Version> {
    let mut parts = s.split('.');
    let v = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    parts.next().is_none().then_some(v)
}

/// The series a version belongs to: `(major, 0)` from 1.0.0; before it,
/// `(0, minor / 10)`.
fn series_of(v: Version) -> (u32, u32) {
    if v.0 == 0 { (0, v.1 / 10) } else { (v.0, 0) }
}

/// The archive file stem for a series (`changelog/<stem>.md`).
fn series_stem(s: (u32, u32)) -> String {
    match s {
        (0, 0) => "0.1-0.9".to_string(),
        (0, d) => format!("0.{}0-0.{}9", d, d),
        (major, _) => format!("{major}.x"),
    }
}

/// GitHub's heading anchor: lowercase, keep alphanumerics, spaces, hyphens and
/// underscores, spaces become hyphens.
fn slug(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

#[derive(Debug)]
struct Section {
    /// `None` for `[Unreleased]`.
    version: Option<Version>,
    label: String,
    dated: bool,
    first_h3: Option<String>,
    slug: String,
}

/// Every `## [..]` section of a changelog file, outside code fences.
fn sections(text: &str) -> Vec<Section> {
    let mut out: Vec<Section> = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if let Some(rest) = line.strip_prefix("## [") {
            let Some(close) = rest.find(']') else {
                continue;
            };
            let label = rest[..close].to_string();
            let tail = &rest[close + 1..];
            out.push(Section {
                version: parse_version(&label),
                dated: has_iso_date_after_dash(tail),
                first_h3: None,
                slug: slug(line.trim_start_matches('#').trim()),
                label,
            });
        } else if line.starts_with("## ") {
            // Some other level-2 heading ("Earlier series"): ends the section.
            out.push(Section {
                version: None,
                label: String::new(),
                dated: false,
                first_h3: None,
                slug: slug(line.trim_start_matches('#').trim()),
            });
        } else if line.starts_with("### ")
            && let Some(last) = out.last_mut()
            && last.first_h3.is_none()
        {
            last.first_h3 = Some(line.trim().to_string());
        }
    }
    out.retain(|s| !s.label.is_empty() || s.version.is_some());
    out
}

/// ` — 2026-09-25` after the closing bracket.
fn has_iso_date_after_dash(tail: &str) -> bool {
    let t = tail.trim_start();
    let t = t
        .strip_prefix('—')
        .or_else(|| t.strip_prefix('-'))
        .unwrap_or(t)
        .trim_start();
    let b: Vec<char> = t.chars().take(10).collect();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == '-',
            _ => c.is_ascii_digit(),
        })
}

/// Inline markdown link targets `](target)`, outside code fences.
fn link_targets(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let mut rest = line;
        while let Some(at) = rest.find("](") {
            let after = &rest[at + 2..];
            let Some(end) = after.find(')') else { break };
            out.push(after[..end].trim().to_string());
            rest = &after[end + 1..];
        }
    }
    out
}

/// Resolve `target` (a relative link with an optional `#fragment`) against the
/// directory of `from`, to a repo-root-relative path and the fragment.
fn resolve(from: &str, target: &str) -> Option<(String, Option<String>)> {
    if target.is_empty()
        || target.starts_with('#')
        || target.contains("://")
        || target.starts_with("mailto:")
    {
        return None;
    }
    let (path, frag) = match target.split_once('#') {
        Some((p, f)) => (p, Some(f.to_string())),
        None => (target, None),
    };
    let mut buf = PathBuf::from(from);
    buf.pop();
    for c in Path::new(path).components() {
        match c {
            Component::ParentDir => {
                buf.pop();
            }
            Component::Normal(n) => buf.push(n),
            _ => {}
        }
    }
    Some((buf.to_string_lossy().replace('\\', "/"), frag))
}

pub(crate) struct Input<'a> {
    /// The text of `CHANGELOG.md`.
    pub changelog: &'a str,
    /// `(file name, text)` for each `changelog/*.md`.
    pub archives: Vec<(String, String)>,
    /// The workspace package version.
    pub workspace_version: Version,
    /// Does this repo-root-relative path exist?
    pub exists: &'a dyn Fn(&str) -> bool,
    /// `(repo-relative path, text)` of every other markdown file.
    pub docs: Vec<(String, String)>,
    /// Every version this repository has tagged as released (`git tag`,
    /// not a hand-maintained list — `REL-0.55.0` round 2, `§10`: a tag is
    /// the fact that a release happened, and a list is a second place to
    /// forget one), paired with whether that tag's own commit is a
    /// **strict descendant** of the commit under test — a release that
    /// had not happened yet as of this tree (`DOCS-009`/`ISSUE-007`).
    /// The ancestry check is a `git merge-base` read, done by [`real`]
    /// outside this pure function, so a test can plant either shape —
    /// a future tag, or an ordinary one with a missing section —
    /// without touching real git state.
    pub released_versions: Vec<(Version, bool)>,
}

/// Every rule breach, each a sentence saying which rule and where.
pub(crate) fn violations(input: &Input) -> Vec<String> {
    let mut out = Vec::new();
    let current = series_of(input.workspace_version);
    let main_sections = sections(input.changelog);

    // Rule 1: each version in exactly one file.
    let mut homes: BTreeMap<Version, Vec<String>> = BTreeMap::new();
    for s in &main_sections {
        if let Some(v) = s.version {
            homes.entry(v).or_default().push("CHANGELOG.md".into());
        }
    }
    for (name, text) in &input.archives {
        for s in sections(text) {
            if let Some(v) = s.version {
                homes
                    .entry(v)
                    .or_default()
                    .push(format!("changelog/{name}"));
            }
        }
    }
    for (v, files) in &homes {
        if files.len() != 1 {
            out.push(format!(
                "rule 1: version {}.{}.{} appears {} times ({})",
                v.0,
                v.1,
                v.2,
                files.len(),
                files.join(", ")
            ));
        }
    }

    // Rule 2: CHANGELOG.md holds only the current series.
    for s in &main_sections {
        if let Some(v) = s.version
            && series_of(v) != current
        {
            out.push(format!(
                "rule 2: CHANGELOG.md holds {}.{}.{}, which is not in the current series ({}); it belongs in changelog/{}.md",
                v.0,
                v.1,
                v.2,
                series_stem(current),
                series_stem(series_of(v))
            ));
        }
    }

    // Rule 3: each archive is one whole series, the one its name says.
    for (name, text) in &input.archives {
        let stem = name.strip_suffix(".md").unwrap_or(name);
        for s in sections(text) {
            match s.version {
                None if s.label == "Unreleased" => out.push(format!(
                    "rule 3: changelog/{name} has an [Unreleased] section"
                )),
                Some(v) if series_stem(series_of(v)) != stem => out.push(format!(
                    "rule 3: changelog/{name} holds {}.{}.{}, which belongs to {}",
                    v.0,
                    v.1,
                    v.2,
                    series_stem(series_of(v))
                )),
                _ => {}
            }
        }
    }

    // Rule 4: every archive linked from CHANGELOG.md; every relative link in
    // CHANGELOG.md **or in an archive** resolves. Widened to the archives'
    // own links by `DOCS-010` (the owner settled this 2026-11-26) -- until
    // then rule 4 read only CHANGELOG.md's own text, so a dead link inside
    // an archive (every one `DEC-055`'s own moves carried, measured at 18)
    // was invisible to it.
    let targets = link_targets(input.changelog);
    let resolved: Vec<(String, Option<String>)> = targets
        .iter()
        .filter_map(|t| resolve("CHANGELOG.md", t))
        .collect();
    for (name, _) in &input.archives {
        let want = format!("changelog/{name}");
        if !resolved.iter().any(|(p, _)| *p == want) {
            out.push(format!(
                "rule 4: CHANGELOG.md does not link changelog/{name}"
            ));
        }
    }
    let mut rule_4_sources: Vec<(String, &str)> =
        vec![("CHANGELOG.md".to_string(), input.changelog)];
    for (name, text) in &input.archives {
        rule_4_sources.push((format!("changelog/{name}"), text.as_str()));
    }
    for (from, text) in &rule_4_sources {
        for target in link_targets(text) {
            let Some((path, _)) = resolve(from, &target) else {
                continue;
            };
            if !(input.exists)(&path) {
                out.push(format!(
                    "rule 4: {from} links {target}, resolved to {path}, which does not exist"
                ));
            }
        }
    }

    // Rule 5: no link into a changelog file names a section that is not in it.
    let mut slugs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    slugs.insert(
        "CHANGELOG.md".into(),
        main_sections.iter().map(|s| s.slug.clone()).collect(),
    );
    for (name, text) in &input.archives {
        slugs.insert(
            format!("changelog/{name}"),
            sections(text).into_iter().map(|s| s.slug).collect(),
        );
    }
    let mut all_docs: Vec<(String, &str)> = input
        .docs
        .iter()
        .map(|(p, t)| (p.clone(), t.as_str()))
        .collect();
    all_docs.push(("CHANGELOG.md".into(), input.changelog));
    for (name, text) in &input.archives {
        all_docs.push((format!("changelog/{name}"), text.as_str()));
    }
    for (from, text) in all_docs {
        for target in link_targets(text) {
            let Some((path, Some(frag))) = resolve(&from, &target) else {
                continue;
            };
            if let Some(known) = slugs.get(&path)
                && !known.contains(&frag)
            {
                out.push(format!(
                    "rule 5: {from} links {path}#{frag}, but no such section is in that file (moved?)"
                ));
            }
        }
    }

    // Rule 6: the released version has a section and that section is dated,
    // in CHANGELOG.md -- or, widened by `DOCS-010` (the owner settled this
    // 2026-11-26), in a linked archive **provided the version is already
    // released**. The Highlights half of this rule was removed with the
    // mandate above, and `HIGHLIGHTS_FROM` went with it -- this comment
    // named it for two releases after it stopped existing.
    match main_sections
        .iter()
        .find(|s| s.version == Some(input.workspace_version))
    {
        None => {
            let in_a_released_archive = input
                .released_versions
                .iter()
                .any(|(v, _)| *v == input.workspace_version)
                && input.archives.iter().any(|(_, text)| {
                    sections(text)
                        .iter()
                        .any(|s| s.version == Some(input.workspace_version) && s.dated)
                });
            if !in_a_released_archive {
                out.push(format!(
                    "rule 6: no section for the workspace version {}.{}.{} in CHANGELOG.md or a released archive",
                    input.workspace_version.0, input.workspace_version.1, input.workspace_version.2
                ));
            }
        }
        Some(s) if !s.dated => out.push(format!("rule 6: the section for {} has no date", s.label)),
        Some(_) => {}
    }

    // Rule 7: every released version (a real tag) has a section somewhere —
    // CHANGELOG.md or an archive. `homes` (rule 1, above) already maps every
    // version either file names to where it lives; a released version
    // missing from it is a version that lost its notes. A tag whose own
    // commit is a strict descendant of the tree under test is a release
    // that had not happened yet as of this tree (`DOCS-009`/`ISSUE-007`)
    // and is skipped, not checked.
    for (v, is_future) in &input.released_versions {
        if *is_future {
            continue;
        }
        if !homes.contains_key(v) {
            out.push(format!(
                "rule 7: tag {}.{}.{} has no section in CHANGELOG.md or an archive",
                v.0, v.1, v.2
            ));
        }
    }
    out
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn workspace_version() -> Version {
    let toml = fs::read_to_string(repo_root().join("Cargo.toml")).expect("read Cargo.toml");
    let after = &toml[toml
        .find("[workspace.package]")
        .expect("[workspace.package] in Cargo.toml")..];
    let line = after
        .lines()
        .find(|l| l.trim_start().starts_with("version"))
        .expect("workspace version line");
    let v = line.split('"').nth(1).expect("quoted version");
    parse_version(v).expect("semantic version")
}

/// Every markdown file in the repo other than the changelog files, skipping
/// build output, git internals and the untracked working area.
fn other_markdown() -> Vec<(String, String)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                if matches!(
                    name.as_str(),
                    "target" | ".git" | ".git-exclude" | "node_modules"
                ) {
                    continue;
                }
                walk(root, &p, out);
            } else if name.ends_with(".md") {
                let rel = p
                    .strip_prefix(root)
                    .expect("under root")
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel == "CHANGELOG.md" || rel.starts_with("changelog/") {
                    continue;
                }
                if let Ok(text) = fs::read_to_string(&p) {
                    out.push((rel, text));
                }
            }
        }
    }
    let root = repo_root();
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    out.sort();
    out
}

struct Real {
    changelog: String,
    archives: Vec<(String, String)>,
    docs: Vec<(String, String)>,
    version: Version,
    released_versions: Vec<(Version, bool)>,
}

/// Every tag this repository carries that parses as a bare `X.Y.Z` (every
/// release tag this project has ever cut has; nothing else does), paired
/// with the commit it points to. Local `git for-each-ref`, not the network —
/// the same class of read as this module's own file reads, and the honest
/// source `REL-0.55.0` round 2 asked for: the tag is the fact a release
/// happened, so a hand-maintained list is a second place to forget one.
/// `%(*objectname)` is the commit a signed or annotated tag dereferences to
/// (every tag this project has cut since `DEC-056`); `%(objectname)` is used
/// instead when that is empty, which is a lightweight tag pointing at the
/// commit directly.
fn released_tags() -> Vec<(Version, String)> {
    let output = std::process::Command::new("git")
        .arg("for-each-ref")
        .arg("--format=%(refname:short) %(objectname) %(*objectname)")
        .arg("refs/tags")
        .current_dir(repo_root())
        .output()
        .expect("run git for-each-ref refs/tags");
    assert!(output.status.success(), "git for-each-ref refs/tags failed");
    let text = String::from_utf8(output.stdout).expect("git for-each-ref output is UTF-8");
    let mut out = Vec::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(name) = parts.next() else { continue };
        let Some(v) = parse_version(name) else {
            continue;
        };
        let object = parts.next().expect("tag has an objectname");
        let commit = match parts.next() {
            Some(deref) if !deref.is_empty() => deref.to_string(),
            _ => object.to_string(),
        };
        out.push((v, commit));
    }
    // A shallow checkout (`actions/checkout`'s own default) sees no tags at
    // all and `git for-each-ref` still exits 0 with empty output -- rule 7
    // would then silently check nothing, exactly the gap this round found
    // in CI (`test.yml`'s own job now requests `fetch-depth: 0` for
    // this reason). This project has released far more than zero
    // versions, so an empty list here means the checkout, not reality --
    // panic loudly rather than let the rule pass by proving nothing.
    assert!(
        !out.is_empty(),
        "git for-each-ref returned no parseable version tags -- this checkout \
         is almost certainly shallow (needs fetch-depth: 0), not a repository \
         with zero releases"
    );
    out
}

/// The commit the checked-out tree under test is at. Local `git rev-parse`,
/// the reference point [`tag_commit_is_strict_descendant`] measures every
/// tag's own commit against.
fn head_commit() -> String {
    let output = std::process::Command::new("git")
        .arg("rev-parse")
        .arg("HEAD")
        .current_dir(repo_root())
        .output()
        .expect("run git rev-parse HEAD");
    assert!(output.status.success(), "git rev-parse HEAD failed");
    String::from_utf8(output.stdout)
        .expect("git rev-parse output is UTF-8")
        .trim()
        .to_string()
}

/// True when `tag_commit` is a **strict** descendant of `head` — `head` is
/// an ancestor of `tag_commit`, and the two are not the same commit. This is
/// the `DOCS-009`/`ISSUE-007` test: a tag whose own commit had not happened
/// yet as of the tree under test. An ancestor, the same commit, or an
/// unrelated commit (`0.2.0`, on early history unreachable from `main`) is
/// `false` — still checked by rule 7, not skipped.
fn tag_commit_is_strict_descendant(head: &str, tag_commit: &str) -> bool {
    if head == tag_commit {
        return false;
    }
    std::process::Command::new("git")
        .arg("merge-base")
        .arg("--is-ancestor")
        .arg(head)
        .arg(tag_commit)
        .current_dir(repo_root())
        .status()
        .expect("run git merge-base --is-ancestor")
        .success()
}

fn real() -> Real {
    let root = repo_root();
    let changelog = fs::read_to_string(root.join("CHANGELOG.md")).expect("read CHANGELOG.md");
    let mut archives = Vec::new();
    for e in fs::read_dir(root.join("changelog"))
        .expect("changelog/ exists")
        .flatten()
    {
        let name = e.file_name().to_string_lossy().to_string();
        if name.ends_with(".md") {
            archives.push((name, fs::read_to_string(e.path()).expect("read archive")));
        }
    }
    archives.sort();
    let head = head_commit();
    let released_versions = released_tags()
        .into_iter()
        .map(|(v, commit)| (v, tag_commit_is_strict_descendant(&head, &commit)))
        .collect();
    Real {
        changelog,
        archives,
        docs: other_markdown(),
        version: workspace_version(),
        released_versions,
    }
}

fn run(r: &Real) -> Vec<String> {
    let root = repo_root();
    let exists = move |p: &str| root.join(p).exists();
    violations(&Input {
        changelog: &r.changelog,
        archives: r.archives.clone(),
        workspace_version: r.version,
        exists: &exists,
        docs: r.docs.clone(),
        released_versions: r.released_versions.clone(),
    })
}

fn only(v: Vec<String>, rule: &str) -> Vec<String> {
    v.into_iter().filter(|m| m.starts_with(rule)).collect()
}

#[cfg(test)]
mod tests;
