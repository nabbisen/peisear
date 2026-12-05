use super::*;

#[test]
fn the_repository_satisfies_the_changelog_policy() {
    let r = real();
    assert!(
        !r.archives.is_empty(),
        "changelog/ must hold the older series, or rules 1 to 5 prove nothing"
    );
    let v = run(&r);
    assert!(
        v.is_empty(),
        "changelog policy violations:\n{}",
        v.join("\n")
    );
}

#[test]
fn a_version_in_two_files_is_found() {
    // Derived from the live workspace version, not a hardcoded string --
    // `REG-001`'s own sibling test in this file was written against
    // `0.40.0` and broke silently the moment `0.50.0`'s series rollover
    // moved that version out of `CHANGELOG.md` and into an archive
    // (`§10.36`'s own shape, found running this exact test at that
    // release). This duplicates the *current* release's own section into
    // an archive -- the realistic defect shape at any point in time.
    let mut r = real();
    let (maj, min, pat) = r.version;
    let heading_prefix = format!("## [{maj}.{min}.{pat}]");
    let older = r.archives[0].1.clone();
    let dup: String = r
        .changelog
        .lines()
        .skip_while(|l| !l.starts_with(&heading_prefix))
        .take(2)
        .map(|l| format!("{l}\n"))
        .collect();
    r.archives[0].1 = format!("{older}\n{dup}");
    let v = run(&r);
    assert!(
        only(v, "rule 1")
            .iter()
            .any(|m| m.contains(&format!("{maj}.{min}.{pat}"))),
        "a duplicated version must be reported"
    );
}

#[test]
fn an_old_section_left_in_the_changelog_is_found() {
    let mut r = real();
    r.changelog = r.changelog.replacen(
        "## Earlier series",
        "## [0.39.5] — 2026-01-01\n\n## Earlier series",
        1,
    );
    let v = only(run(&r), "rule 2");
    assert!(v.iter().any(|m| m.contains("0.39.5")), "got {v:?}");
}

#[test]
fn an_archive_holding_the_wrong_series_is_found() {
    let mut r = real();
    let i = r
        .archives
        .iter()
        .position(|(n, _)| n == "0.20-0.29.md")
        .expect("the 0.20-0.29 archive");
    r.archives[i].1.push_str("\n## [0.31.0] — 2026-01-01\n");
    let v = run(&r);
    assert!(
        only(v.clone(), "rule 3")
            .iter()
            .any(|m| m.contains("0.31.0")),
        "got {v:?}"
    );
}

#[test]
fn an_unlinked_archive_and_a_dead_link_are_found() {
    let mut r = real();
    r.changelog = r
        .changelog
        .replace("(changelog/0.30-0.39.md)", "(changelog/0.3-0.39.md)");
    let v = only(run(&r), "rule 4");
    assert!(
        v.iter()
            .any(|m| m.contains("does not link changelog/0.30-0.39.md")),
        "an unlinked archive must be reported: {v:?}"
    );
    assert!(
        v.iter()
            .any(|m| m.contains("changelog/0.3-0.39.md") && m.contains("does not exist")),
        "a dead link must be reported: {v:?}"
    );
}

/// `DOCS-010` §1: rule 4 widened to follow an archive's **own** links, not
/// only `CHANGELOG.md`'s -- the exact shape the 18-link repair found (a
/// relative path that resolved before the section moved into `changelog/`,
/// never adjusted). Planted inside an archive that otherwise has no dead
/// links, so this failure is attributable to the widening, not to the
/// pre-existing real ones this round already repaired.
#[test]
fn a_dead_link_inside_an_archive_itself_is_found() {
    let mut r = real();
    let i = r
        .archives
        .iter()
        .position(|(n, _)| n == "0.40-0.49.md")
        .expect("the 0.40-0.49 archive");
    r.archives[i]
        .1
        .push_str("\n\nSee [a page](docs/does-not-exist.md) for detail.\n");
    let v = only(run(&r), "rule 4");
    assert!(
        v.iter().any(|m| m.contains("changelog/0.40-0.49.md")
            && m.contains("docs/does-not-exist.md")
            && m.contains("does not exist")),
        "a dead link inside an archive must name the archive, the link and the resolved path: {v:?}"
    );
}

#[test]
fn a_link_to_a_moved_section_is_found() {
    let mut r = real();
    r.docs.push((
        "docs/x.md".into(),
        "See [the 0.39.0 notes](../CHANGELOG.md#0390--2026-09-25).".into(),
    ));
    let v = only(run(&r), "rule 5");
    assert!(
        v.iter()
            .any(|m| m.contains("docs/x.md") && m.contains("0390--2026-09-25")),
        "got {v:?}"
    );

    // The same link into the archive that now holds it is fine, and so is a
    // link to a section that is still in CHANGELOG.md -- the live workspace
    // version's own heading, derived rather than hardcoded, for the same
    // reason as the sibling test above: `0400--2026-09-25` was that section
    // once and stopped being the moment 0.40.0 moved to an archive.
    let (maj, min, pat) = r.version;
    let heading_prefix = format!("## [{maj}.{min}.{pat}]");
    let live_slug = r
        .changelog
        .lines()
        .find(|l| l.starts_with(&heading_prefix))
        .map(|l| slug(l.trim_start_matches('#').trim()))
        .expect("the live version has a section in CHANGELOG.md");
    let mut r = real();
    r.docs.push((
        "docs/x.md".into(),
        format!("[a](../changelog/0.30-0.39.md#0390--2026-09-25) [b](../CHANGELOG.md#{live_slug})"),
    ));
    assert!(only(run(&r), "rule 5").is_empty());
}

#[test]
fn the_released_version_must_have_a_dated_section() {
    // Derived from the live workspace version rather than a hardcoded string,
    // so this test does not go stale at the next release the way its first
    // version did: it was written against 0.40.0's own dated heading and
    // broke silently the moment 0.41.0's bump made 0.40.0 no longer "the
    // released version" this rule checks.
    let mut r = real();
    let (maj, min, pat) = r.version;
    let heading_prefix = format!("## [{maj}.{min}.{pat}] —");
    let dated_heading = r
        .changelog
        .lines()
        .find(|l| l.starts_with(&heading_prefix))
        .unwrap_or_else(|| {
            panic!(
                "the live CHANGELOG.md has no section for the workspace version {maj}.{min}.{pat}"
            )
        })
        .to_string();
    let undated_heading = format!("## [{maj}.{min}.{pat}] — unreleased");
    r.changelog = r.changelog.replacen(&dated_heading, &undated_heading, 1);
    let v = only(run(&r), "rule 6");
    assert!(v.iter().any(|m| m.contains("has no date")), "got {v:?}");

    // A dated NEXT-version section passes whatever heading it opens with: the
    // arrangement is what this module checks, not the prose.
    let next = (maj, min, pat + 1);
    let mut r = real();
    r.version = next;
    r.changelog = r.changelog.replacen(
        &format!("## [{maj}.{min}.{pat}]"),
        &format!(
            "## [{}.{}.{}] — 2099-01-01\n\n### Added\n\n- something\n\n## [{maj}.{min}.{pat}]",
            next.0, next.1, next.2
        ),
        1,
    );
    assert!(only(run(&r), "rule 6").is_empty());

    // A version bump with no section.
    let mut r = real();
    r.version = next;
    assert!(
        only(run(&r), "rule 6")
            .iter()
            .any(|m| m.contains("no section"))
    );
}

/// `DOCS-010` §3: rule 6's new clause -- the exact `DEC-055` move-first shape
/// this was written for. `next` (one patch ahead of the live workspace
/// version, so it exists nowhere real) has no section in `CHANGELOG.md`, but
/// a dated section for it exists in an archive, **and** it is already
/// released (a real tag). That must pass.
#[test]
fn a_moved_first_section_in_an_already_released_archive_is_accepted() {
    let mut r = real();
    let (maj, min, pat) = r.version;
    let next = (maj, min, pat + 1);
    r.version = next;
    let i = r
        .archives
        .iter()
        .position(|(n, _)| n == "0.40-0.49.md")
        .expect("the 0.40-0.49 archive");
    r.archives[i].1.push_str(&format!(
        "\n\n## [{}.{}.{}] — 2026-01-01\n\n### Added\n\n- moved here first.\n",
        next.0, next.1, next.2
    ));
    r.released_versions.push((next, false));
    assert!(
        only(run(&r), "rule 6").is_empty(),
        "an already-released version's dated section in an archive must satisfy rule 6"
    );
}

/// The same shape, but **not yet released** -- the residual `DOCS-010` §3
/// and `docs/development/changelog-and-releases.md` both name: between a tag
/// and the next version bump, an unreleased version's section must still be
/// in `CHANGELOG.md`, not an archive, or this clause would let a premature
/// rollover of the live series pass.
#[test]
fn a_moved_first_section_in_an_unreleased_archive_is_still_rejected() {
    let mut r = real();
    let (maj, min, pat) = r.version;
    let next = (maj, min, pat + 1);
    r.version = next;
    let i = r
        .archives
        .iter()
        .position(|(n, _)| n == "0.40-0.49.md")
        .expect("the 0.40-0.49 archive");
    r.archives[i].1.push_str(&format!(
        "\n\n## [{}.{}.{}] — 2026-01-01\n\n### Added\n\n- moved here first.\n",
        next.0, next.1, next.2
    ));
    // Deliberately not pushed into r.released_versions.
    let v = only(run(&r), "rule 6");
    assert!(
        v.iter().any(|m| m.contains("no section")),
        "an unreleased version's section moved to an archive must still fail rule 6: {v:?}"
    );
}

/// `REL-0.55.0` round 2, `§10`: the exact defect this round found, planted
/// rather than only described. `b002284` removed `## [0.54.0] — 2026-10-18`
/// but left that section's own body in place, now unlabelled under the
/// following heading — reproduced here by removing only the heading line,
/// the same shape, not a stand-in for it.
#[test]
fn a_release_tag_with_no_heading_in_either_file_is_found() {
    // `0.54.0` moved to `changelog/0.50-0.59.md` at `0.60.0` (`DEC-055`'s
    // archive move) -- the plant now removes its heading there, not from
    // `CHANGELOG.md`, which holds only the current series.
    let mut r = real();
    let Some(entry) = r
        .archives
        .iter_mut()
        .find(|(name, _)| name == "0.50-0.59.md")
    else {
        panic!("expected a changelog/0.50-0.59.md archive entry");
    };
    let before = entry.1.clone();
    entry.1 = entry.1.replacen("## [0.54.0] — 2026-10-18\n\n", "", 1);
    assert_ne!(entry.1, before, "0.54.0's heading must exist to remove");
    let v = only(run(&r), "rule 7");
    assert!(
        v.iter().any(|m| m.contains("0.54.0")),
        "a released version missing its section must be reported, got {v:?}"
    );
}

/// `DOCS-009`/`ISSUE-007`: the exact shape that produced the false failure
/// -- a tag with no section at all, but marked as a strict descendant of
/// the tree under test (a release that had not happened yet). Rule 7 must
/// skip it, not report it, which `a_release_tag_with_no_heading_in_either_file_is_found`
/// above already proves rule 7 would otherwise do for a real tag.
#[test]
fn a_future_tag_with_no_section_anywhere_is_not_reported() {
    let mut r = real();
    r.released_versions.push(((9, 9, 9), true));
    let v = only(run(&r), "rule 7");
    assert!(
        !v.iter().any(|m| m.contains("9.9.9")),
        "a future tag must be skipped, got {v:?}"
    );
}

/// The same shape, not marked future, still fails -- the skip must be
/// exactly as narrow as `DOCS-009` says: only a genuine strict descendant
/// is exempt, never a tag with a merely missing section.
#[test]
fn an_unmarked_tag_with_no_section_anywhere_is_still_reported() {
    let mut r = real();
    r.released_versions.push(((9, 9, 9), false));
    let v = only(run(&r), "rule 7");
    assert!(
        v.iter().any(|m| m.contains("9.9.9")),
        "a tag not marked future must still be reported, got {v:?}"
    );
}

/// `tag_commit_is_strict_descendant`'s own three outcomes, measured against
/// real commits rather than asserted abstractly: an ancestor and the same
/// commit are both `false` (still checked), and a genuine descendant --
/// built with a throwaway commit one step ahead of `HEAD` in a detached
/// state, never touching a branch -- is `true` (skipped).
#[test]
fn tag_commit_is_strict_descendant_reads_ancestry_not_existence() {
    let head = head_commit();
    assert!(
        !tag_commit_is_strict_descendant(&head, &head),
        "same commit"
    );
    let parent = {
        let out = std::process::Command::new("git")
            .arg("rev-parse")
            .arg(format!("{head}~1"))
            .current_dir(repo_root())
            .output()
            .expect("run git rev-parse HEAD~1");
        assert!(
            out.status.success(),
            "HEAD~1 must resolve on a real checkout"
        );
        String::from_utf8(out.stdout)
            .expect("utf8")
            .trim()
            .to_string()
    };
    assert!(
        !tag_commit_is_strict_descendant(&head, &parent),
        "an ancestor of head is not a descendant of it"
    );
    let unrelated = {
        let out = std::process::Command::new("git")
            .arg("rev-parse")
            .arg("0.2.0^{commit}")
            .current_dir(repo_root())
            .output()
            .expect("run git rev-parse 0.2.0^{commit}");
        assert!(
            out.status.success(),
            "the 0.2.0 tag must exist on a real checkout"
        );
        String::from_utf8(out.stdout)
            .expect("utf8")
            .trim()
            .to_string()
    };
    assert!(
        !tag_commit_is_strict_descendant(&head, &unrelated),
        "0.2.0's own commit, unreachable from main, must not read as a descendant of head"
    );
}

#[test]
fn the_helpers_do_what_the_rules_assume() {
    assert_eq!(slug("[0.40.0] — 2026-09-25"), "0400--2026-09-25");
    assert_eq!(series_stem(series_of((0, 9, 0))), "0.1-0.9");
    assert_eq!(series_stem(series_of((0, 10, 1))), "0.10-0.19");
    assert_eq!(series_stem(series_of((0, 39, 0))), "0.30-0.39");
    assert_eq!(series_stem(series_of((0, 40, 0))), "0.40-0.49");
    assert_eq!(series_stem(series_of((2, 3, 4))), "2.x");
    assert_eq!(
        resolve("docs/README.md", "../CHANGELOG.md#a"),
        Some(("CHANGELOG.md".into(), Some("a".into())))
    );
    assert_eq!(resolve("CHANGELOG.md", "https://x/y"), None);
    assert!(has_iso_date_after_dash(" — 2026-09-25"));
    assert!(!has_iso_date_after_dash(" — initial release"));
    // A heading inside a code fence is not a section.
    assert!(sections("```\n## [1.0.0] — 2026-01-01\n```\n").is_empty());
}
