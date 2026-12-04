use super::*;

fn src_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// `DIA-005` §6: no production query text in this crate may carry a
/// numbered placeholder. Planted red against the real tree before
/// this test existed (see the unit's own report for the quoted
/// failure) -- this is the green half of that plant, run on every
/// `cargo test`, on every backend, so a 27th site cannot land
/// unnoticed the way the 26 did.
#[test]
fn no_production_query_carries_a_numbered_placeholder() {
    let violations = scan(&src_dir());
    assert!(
        violations.is_empty(),
        "{} production call site(s) carry a numbered placeholder, which MariaDB's \
         positional `?` cannot execute correctly -- see DIA-005:\n{}",
        violations.len(),
        violations
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// The scanner itself, proven against small fixtures before trusting
/// it on the real tree -- the usual order for a guard in this series.
#[test]
fn scan_literals_finds_a_numbered_placeholder_in_a_raw_string_only() {
    let text = r####"
        /// A comment mentioning ?1 is not a query and must not count.
        // Neither is a line comment with ?2.
        /* nor a block comment with ?3 */
        const X: &str = r#"SELECT * FROM t WHERE id = ?1"#;
        const Y: &str = "WHERE a = ?2 AND b = ?3";
    "####;
    let hits = scan_literals(text);
    let numbers: Vec<usize> = hits.iter().map(|(line, _)| *line).collect();
    assert_eq!(
        hits.len(),
        3,
        "expected exactly the three literal occurrences (one raw, two regular), got {hits:?}"
    );
    assert_eq!(numbers, vec![5, 6, 6], "wrong lines flagged: {numbers:?}");
}

#[test]
fn scan_literals_ignores_an_escaped_quote_inside_a_regular_string() {
    // A string containing an escaped quote must not end the literal
    // early -- if it did, the `?4` below would be misread as bare
    // code and missed.
    let text = r#"const X: &str = "a \" b ?4";"#;
    let hits = scan_literals(text);
    assert_eq!(
        hits.len(),
        1,
        "escaped quote broke literal tracking: {hits:?}"
    );
}

#[test]
fn is_out_of_scope_excludes_dialect_rs_and_test_files() {
    assert!(is_out_of_scope(std::path::Path::new("src/dialect.rs")));
    assert!(is_out_of_scope(std::path::Path::new(
        "src/dialect/tests.rs"
    )));
    assert!(is_out_of_scope(std::path::Path::new(
        "src/dialect/postgres_tests.rs"
    )));
    assert!(is_out_of_scope(std::path::Path::new(
        "src/dialect/mariadb_tests.rs"
    )));
    assert!(is_out_of_scope(std::path::Path::new(
        "src/optimistic_lock_guards/tests.rs"
    )));
    assert!(!is_out_of_scope(std::path::Path::new("src/issues.rs")));
    assert!(!is_out_of_scope(std::path::Path::new("src/projects.rs")));
}

/// The plant this unit's own report quotes: a real site, reverted to
/// its pre-`DIA-005` numbering, must be caught by the real scan
/// against the real tree -- not a synthetic fixture standing in for
/// one.
#[test]
fn the_real_scan_catches_a_reintroduced_numbered_placeholder() {
    let real_file = src_dir().join("teams.rs");
    let real_text = std::fs::read_to_string(&real_file).expect("read teams.rs");
    assert!(
        !scan(&src_dir())
            .iter()
            .any(|v| v.file.ends_with("teams.rs")),
        "teams.rs must be clean before this test plants a defect in a copy of it"
    );

    let planted = real_text.replacen(
        "UPDATE projects SET team_id = ? WHERE id = ?",
        "UPDATE projects SET team_id = ?2 WHERE id = ?1",
        1,
    );
    assert_ne!(
        planted, real_text,
        "the text to replace was not found -- update this test"
    );
    let hits = scan_literals(&planted);
    assert!(
        !hits.is_empty(),
        "planting a reverted numbering should have produced at least one hit"
    );
}
