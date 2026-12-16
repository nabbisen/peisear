use super::*;

// ---------- rule logic, over directly-constructed `Input` ----------
//
// Deliberately not routed through `parse_structs` on a string fixture:
// a multi-line fixture with `#[derive(Debug)]` alone on its own line
// immediately above a `struct` line would, read back by this same
// scan's own `real()` walk of this very file, look exactly like a real
// violation embedded in source. Testing the rule logic on directly
// constructed `ParsedStruct` values side-steps that entirely -- see the
// module doc's own blind-spot list, and `tests::parse_structs_*` below
// for the (safely single-line) text-parsing tests.

fn plain(file: &str, name: &str, derives: &[&str], fields: &[(&str, &str)]) -> ParsedStruct {
    ParsedStruct {
        file: file.to_string(),
        name: name.to_string(),
        derives: derives.iter().map(|s| s.to_string()).collect(),
        fields: fields
            .iter()
            .map(|(n, t)| Field {
                name: n.to_string(),
                ty: t.to_string(),
            })
            .collect(),
    }
}

#[test]
fn a_clean_tree_has_no_violations() {
    let input = Input {
        structs: vec![
            plain(
                "crates/peisear-web/src/config.rs",
                "Config",
                &["Clone"],
                &[("jwt_secret", "String"), ("bind_addr", "SocketAddr")],
            ),
            plain(
                "crates/peisear-notify/src/dispatch.rs",
                "DispatchContext",
                &["Clone"],
                &[("db", "Pool"), ("smtp", "Option<SmtpConfig>")],
            ),
        ],
    };
    assert_eq!(violations(&input), Vec::<String>::new());
}

#[test]
fn rule_1_fires_on_a_debug_deriving_credential_named_field() {
    // `ContactForm`, not `LoginForm` -- a registered-type name here
    // would also trip rule 2's second half, muddying what this test
    // means to isolate.
    let input = Input {
        structs: vec![plain(
            "crates/example/src/lib.rs",
            "ContactForm",
            &["Debug", "Deserialize"],
            &[("email", "String"), ("password", "String")],
        )],
    };
    let v = violations(&input);
    assert_eq!(v.len(), 1, "{v:?}");
    assert!(v[0].starts_with("rule 1:"), "{v:?}");
    assert!(v[0].contains("ContactForm"), "{v:?}");
    assert!(v[0].contains("password"), "{v:?}");
}

#[test]
fn rule_1_does_not_fire_without_a_derived_debug() {
    let input = Input {
        structs: vec![plain(
            "crates/example/src/lib.rs",
            "LoginForm",
            &["Clone"],
            &[("password", "String")],
        )],
    };
    assert_eq!(violations(&input), Vec::<String>::new());
}

#[test]
fn rule_1_respects_the_allow_list() {
    let input = Input {
        structs: vec![plain(
            "crates/peisear-web/src/css_scan.rs",
            "Violation",
            &["Debug", "Clone"],
            &[("file", "String"), ("token", "String")],
        )],
    };
    assert_eq!(violations(&input), Vec::<String>::new());
}

/// `§3.4`: the allow-list must be non-vacuous. Remove the one entry
/// (by constructing the identical struct at a *different* file path,
/// since the list is keyed on file+struct+field) and show rule 1 fires
/// on exactly the shape the real allow-list entry suppresses.
#[test]
fn rule_1_fires_on_the_allow_listed_field_once_removed_from_the_list() {
    assert_eq!(
        ALLOW_LIST,
        &[("crates/peisear-web/src/css_scan.rs", "Violation", "token")],
        "this test's premise is that the allow-list has exactly this one entry"
    );
    let input = Input {
        structs: vec![plain(
            "crates/peisear-web/src/not_the_allow_listed_path.rs",
            "Violation",
            &["Debug", "Clone"],
            &[("file", "String"), ("token", "String")],
        )],
    };
    let v = violations(&input);
    assert_eq!(v.len(), 1, "{v:?}");
    assert!(v[0].contains("not_the_allow_listed_path.rs"), "{v:?}");
    assert!(v[0].contains("token"), "{v:?}");
}

#[test]
fn rule_2_first_half_fires_on_holding_a_registered_type_under_debug() {
    let input = Input {
        structs: vec![plain(
            "crates/peisear-notify/src/dispatch.rs",
            "DispatchContext",
            &["Debug", "Clone"],
            &[("db", "Pool"), ("smtp", "Option<SmtpConfig>")],
        )],
    };
    let v = violations(&input);
    assert_eq!(v.len(), 1, "{v:?}");
    assert!(v[0].starts_with("rule 2:"), "{v:?}");
    assert!(v[0].contains("DispatchContext"), "{v:?}");
    assert!(v[0].contains("SmtpConfig"), "{v:?}");
}

/// `§3.2`'s own required contrast: the same planted change that trips
/// rule 2 must **not** trip rule 1 -- `DispatchContext`'s fields
/// (`db`, `smtp`) match no credential pattern.
#[test]
fn the_same_dispatch_context_plant_does_not_trip_rule_1() {
    let input = Input {
        structs: vec![plain(
            "crates/peisear-notify/src/dispatch.rs",
            "DispatchContext",
            &["Debug", "Clone"],
            &[("db", "Pool"), ("smtp", "Option<SmtpConfig>")],
        )],
    };
    let v = violations(&input);
    assert!(
        v.iter().all(|m| !m.starts_with("rule 1:")),
        "rule 1 fired on a struct with no credential-named field: {v:?}"
    );
}

#[test]
fn rule_2_second_half_fires_when_a_registered_type_derives_debug_directly() {
    let input = Input {
        structs: vec![plain(
            "crates/peisear-notify/src/config.rs",
            "SmtpConfig",
            &["Debug", "Clone"],
            &[("host", "String"), ("password", "String")],
        )],
    };
    let v = violations(&input);
    // Both halves of rule 2 fire for this one struct (it is itself the
    // registered type, *and* -- irrelevant here, no other struct holds
    // it) rule 1 also fires on its own `password` field; assert the
    // registered-type-derives-Debug message specifically is present.
    assert!(
        v.iter()
            .any(|m| m.contains("registered type") && m.contains("SmtpConfig")),
        "{v:?}"
    );
}

#[test]
fn rule_2_second_half_does_not_fire_on_a_hand_written_debug() {
    let input = Input {
        structs: vec![plain(
            "crates/peisear-notify/src/config.rs",
            "SmtpConfig",
            &["Clone"],
            &[("host", "String"), ("password", "String")],
        )],
    };
    let v = violations(&input);
    assert!(v.iter().all(|m| !m.contains("registered type")), "{v:?}");
}

/// `type_mentions` must not match a type that merely starts with a
/// registered name -- `SmtpConfigError` is not `SmtpConfig`.
#[test]
fn holding_a_similarly_named_type_is_not_a_registered_type_match() {
    let input = Input {
        structs: vec![plain(
            "crates/example/src/lib.rs",
            "Outer",
            &["Debug"],
            &[("err", "SmtpConfigError")],
        )],
    };
    assert_eq!(violations(&input), Vec::<String>::new());
}

// ---------- text parsing, kept to single-line fixtures on purpose ----------
//
// A fixture split across physical lines, with `#[derive(Debug)]` alone
// on its own line directly above a `struct` line, would -- when this
// scan's own `real()` later reads *this* file's actual source text --
// look exactly like a real violation. Single-line fixtures can't: the
// attribute-collection pass in `parse_structs` only accepts a whole
// physical line that starts with `#[`, and a one-line fixture's
// preceding text is always this file's own `let fixture = "..."` code,
// which does not.

#[test]
fn parse_structs_reads_a_single_line_derive_and_fields() {
    let src = r#"#[derive(Debug, Clone)] pub struct Example { pub name: String, count: u32 }"#;
    let found = parse_structs("example.rs", src);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].name, "Example");
    assert_eq!(found[0].derives, vec!["Debug", "Clone"]);
    assert_eq!(found[0].fields.len(), 2, "{:?}", found[0].fields);
    assert_eq!(found[0].fields[0].name, "name");
    assert_eq!(found[0].fields[0].ty, "String");
    assert_eq!(found[0].fields[1].name, "count");
    assert_eq!(found[0].fields[1].ty, "u32");
}

#[test]
fn parse_structs_handles_a_generic_field_type_with_an_internal_comma() {
    let src = r#"struct Example { map: std::collections::HashMap<String, u32> }"#;
    let found = parse_structs("example.rs", src);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].fields.len(), 1, "{:?}", found[0].fields);
    assert_eq!(found[0].fields[0].name, "map");
    assert_eq!(
        found[0].fields[0].ty,
        "std::collections::HashMap<String, u32>"
    );
}

#[test]
fn parse_structs_strips_a_field_attribute_before_the_field_name() {
    let src = r#"struct Example { #[validate(email(message = "x, y"))] pub email: String }"#;
    let found = parse_structs("example.rs", src);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].fields.len(), 1, "{:?}", found[0].fields);
    assert_eq!(found[0].fields[0].name, "email");
    assert_eq!(found[0].fields[0].ty, "String");
}

#[test]
fn parse_structs_skips_tuple_and_unit_structs_without_panicking() {
    let src = "struct Tuple(String, u32); struct Unit;";
    let found = parse_structs("example.rs", src);
    for s in &found {
        assert!(s.fields.is_empty(), "{s:?}");
    }
}

#[test]
fn parse_structs_finds_nothing_in_a_file_with_no_struct() {
    let found = parse_structs("example.rs", "fn main() {}\n");
    assert!(found.is_empty());
}

// ---------- the real tree ----------

#[test]
fn the_real_registry_names_are_all_found_in_the_real_tree() {
    let input = real();
    for name in REGISTERED_TYPES {
        assert!(
            input.structs.iter().any(|s| s.name == *name),
            "registered type `{name}` was not found anywhere under crates/*/src -- \
             either it was renamed/moved, or this scan's parser missed it"
        );
    }
}

#[test]
fn the_real_tree_has_a_non_empty_population() {
    let input = real();
    assert!(
        input.structs.len() > 20,
        "only {} structs found -- this assertion would pass having examined almost nothing",
        input.structs.len()
    );
}

/// Once deliberately not an assertion that the real tree is clean --
/// `RED-002`'s own report found it was not, at the time: a fifth type,
/// `ChangePasswordForm`, still derived `Debug` over three plaintext
/// password fields, missed by the architect's own enumeration.
/// `RED-004` redacted it, so the reason this test was only a panic
/// check, not an assertion, is gone.
#[test]
fn the_real_tree_has_no_violations() {
    let found = violations(&real());
    assert!(found.is_empty(), "{found:?}");
}

/// A `#[derive(...)]` on its own line directly above `pub struct Foo {`
/// -- this project's own prevailing style, and the shape that was
/// broken until this test caught it: the backward attribute scan used
/// to stop at the struct line's own `pub` fragment, which is neither
/// blank nor attribute-shaped, before ever reaching the real attribute
/// line above it.
#[test]
fn parse_structs_finds_a_derive_on_its_own_line_above_pub_struct() {
    let src = "/// a doc comment\n#[derive(Debug, Deserialize, Validate)]\npub struct Example {\n    pub current_password: String,\n}\n";
    let found = parse_structs("example.rs", src);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].derives, vec!["Debug", "Deserialize", "Validate"]);
}
