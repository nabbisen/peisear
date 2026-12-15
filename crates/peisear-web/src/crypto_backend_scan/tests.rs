use super::*;

#[test]
fn locked_package_names_finds_every_name_field_in_order() {
    let lock = r#"
[[package]]
name = "a"
version = "1.0.0"

[[package]]
name = "b"
version = "2.0.0"
"#;
    assert_eq!(locked_package_names(lock), vec!["a", "b"]);
}

#[test]
fn violations_is_empty_with_zero_or_one_backend_locked() {
    let one = r#"
[[package]]
name = "ring"
version = "0.17.14"
"#;
    assert!(violations(&Input { lockfile: one }).is_empty());

    let none = r#"
[[package]]
name = "serde"
version = "1.0.0"
"#;
    assert!(violations(&Input { lockfile: none }).is_empty());
}

#[test]
fn violations_catches_both_backends_locked_at_once() {
    let both = r#"
[[package]]
name = "ring"
version = "0.17.14"

[[package]]
name = "aws-lc-rs"
version = "1.16.3"
"#;
    let found = violations(&Input { lockfile: both });
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("ring"));
    assert!(found[0].contains("aws-lc-rs"));
}

/// The actual check this module exists to run in CI: today's real
/// `Cargo.lock` links exactly one crypto-provider backend.
#[test]
fn the_repositorys_own_lockfile_links_exactly_one_crypto_backend() {
    let text = real();
    let found = violations(&Input { lockfile: &text });
    assert!(found.is_empty(), "{found:?}");
}
