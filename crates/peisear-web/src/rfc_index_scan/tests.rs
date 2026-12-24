use super::*;

#[test]
fn the_repository_satisfies_the_rfc_index() {
    let v = violations(&real());
    assert!(v.is_empty(), "rfc index violations: {v:?}");
}

/// A floor, not a count: every RFC folder population grows over time (an
/// RFC population, unlike `spec_scan`'s hard requirement count, is meant
/// to), so asserting an exact number reddens this test on the next RFC.
/// What the number was really buying -- catching `real()` silently
/// returning nothing, since it `continue`s past an unreadable folder --
/// is what `assert!(!is_empty())` buys directly, without going stale.
#[test]
fn the_population_is_not_empty_and_excludes_handoffs() {
    let input = real();
    assert!(!input.files.is_empty());
    assert!(input.files.iter().all(|(folder, _)| folder != "handoffs"));
}

#[test]
fn a_file_present_in_the_index_is_not_a_violation() {
    let input = Input {
        files: vec![(
            "accepted".to_string(),
            "031-contention-answered-once.md".to_string(),
        )],
        index_text: "...[Contention](./accepted/031-contention-answered-once.md)...".to_string(),
    };
    assert!(violations(&input).is_empty());
}

#[test]
fn a_file_absent_from_the_index_names_the_folder_and_file() {
    let input = Input {
        files: vec![("accepted".to_string(), "999-nope.md".to_string())],
        index_text: "nothing here names it".to_string(),
    };
    let v = violations(&input);
    assert_eq!(v.len(), 1);
    assert!(v[0].contains("rfcs/accepted/999-nope.md"));
    assert!(v[0].contains("is missing from rfcs/README.md"));
}

#[test]
fn only_the_missing_file_is_named_not_the_whole_population() {
    let input = Input {
        files: vec![
            ("accepted".to_string(), "031-x.md".to_string()),
            ("done".to_string(), "999-nope.md".to_string()),
        ],
        index_text: "...031-x.md...".to_string(),
    };
    let v = violations(&input);
    assert_eq!(
        v,
        vec!["rfc index: rfcs/done/999-nope.md is missing from rfcs/README.md"]
    );
}
