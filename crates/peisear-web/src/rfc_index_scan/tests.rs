use super::*;

#[test]
fn the_repository_satisfies_the_rfc_index() {
    let v = violations(&real());
    assert!(v.is_empty(), "rfc index violations: {v:?}");
}

/// The population this check reads, re-derived with the runner rather
/// than quoted from `RFC 044 §1.3` (`§6`'s own requirement). 48 is a
/// measurement of today's tree, not a constant this test enforces.
#[test]
fn the_population_is_accepted_and_done_only() {
    let input = real();
    assert_eq!(
        input.files.len(),
        48,
        "re-derive this number from rfcs/accepted/ and rfcs/done/ if it disagrees -- this count, not the RFC's, wins"
    );
    assert!(
        input
            .files
            .iter()
            .all(|(folder, _)| FOLDERS.contains(&folder.as_str()))
    );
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
