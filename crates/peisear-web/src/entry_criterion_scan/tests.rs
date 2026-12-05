use super::*;

fn exists_in(root: &std::path::Path) -> impl Fn(&str) -> bool + '_ {
    move |rel: &str| root.join(rel).exists()
}

#[test]
fn the_repository_satisfies_entry_criterion_1() {
    let root = repo_root();
    let series = real();
    let exists = exists_in(&root);
    let input = Input {
        series,
        exists: &exists,
    };
    let v = violations(&input);
    assert!(v.is_empty(), "entry criterion 1 violations: {v:?}");
}

/// `DOCS-011` §4: the check's first subject is the file that declares it --
/// series `074`'s own `README.md`. Asserted directly, rather than only
/// implied by the all-series test above passing, so a future reader does not
/// have to infer that this specific series was never special-cased.
#[test]
fn series_074_is_checked_like_any_other() {
    let root = repo_root();
    let series = real();
    assert!(
        series
            .iter()
            .any(|(name, _)| name == "074-only-a-check-keeps-a-document-honest"),
        "series 074 must be among the series this check reads"
    );
    let exists = exists_in(&root);
    let input = Input {
        series,
        exists: &exists,
    };
    let v = violations(&input);
    assert!(
        !v.iter().any(|m| m.contains("074-")),
        "series 074 must pass without a special case: {v:?}"
    );
}

#[test]
fn series_number_reads_the_leading_digits() {
    assert_eq!(
        series_number("069-the-session-that-cannot-be-ended"),
        Some(69)
    );
    assert_eq!(series_number("004a-direct-manipulation-status"), Some(4));
    assert_eq!(series_number("0013-the-sprint-record"), Some(13));
    assert_eq!(series_number("not-a-number"), None);
}

#[test]
fn named_accepted_path_finds_the_first_link_under_accepted() {
    let text = "See [other](../../handoffs/073-x/README.md) first, then \
                [`rfcs/accepted/024-x.md`](../../accepted/024-x.md) and later \
                [`rfcs/accepted/999-y.md`](../../accepted/999-y.md).";
    assert_eq!(
        named_accepted_path("rfcs/handoffs/069-the-session-that-cannot-be-ended", text),
        Some("rfcs/accepted/024-x.md".to_string())
    );
}

#[test]
fn a_prose_only_mention_is_not_a_named_path() {
    let text = "Entry criterion 1 is met: RFC 024 is in rfcs/accepted/, accepted.";
    assert_eq!(
        named_accepted_path("rfcs/handoffs/069-the-session-that-cannot-be-ended", text),
        None
    );
}

fn run(series: Vec<(String, String)>) -> Vec<String> {
    let exists = |_: &str| true;
    let input = Input {
        series,
        exists: &exists,
    };
    violations(&input)
}

#[test]
fn a_series_below_the_floor_is_not_checked() {
    let v = run(vec![(
        "068-the-colour-the-browser-actually-paints".to_string(),
        "no mention of any RFC at all".to_string(),
    )]);
    assert!(
        v.is_empty(),
        "a pre-floor series must not be a subject: {v:?}"
    );
}

#[test]
fn a_floor_series_with_no_named_path_is_found() {
    let v = run(vec![(
        "069-test".to_string(),
        "no mention of any RFC at all".to_string(),
    )]);
    assert!(
        v.iter()
            .any(|m| m.contains("069-test") && m.contains("names no rfcs/accepted/ path")),
        "got {v:?}"
    );
}

#[test]
fn a_series_naming_a_path_that_does_not_exist_is_found() {
    let exists = |p: &str| p != "rfcs/accepted/999-nope.md";
    let input = Input {
        series: vec![(
            "069-test".to_string(),
            "[`rfcs/accepted/999-nope.md`](../../accepted/999-nope.md)".to_string(),
        )],
        exists: &exists,
    };
    let v = violations(&input);
    assert!(
        v.iter()
            .any(|m| m.contains("rfcs/accepted/999-nope.md") && m.contains("does not exist")),
        "got {v:?}"
    );
}

#[test]
fn a_series_naming_a_path_that_exists_is_accepted() {
    let v = run(vec![(
        "069-test".to_string(),
        "[`rfcs/accepted/024-x.md`](../../accepted/024-x.md)".to_string(),
    )]);
    assert!(v.is_empty(), "got {v:?}");
}
