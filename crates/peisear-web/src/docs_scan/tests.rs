use super::*;

#[test]
fn the_repository_satisfies_the_live_rules() {
    let r = real();
    let v = run(&r);
    assert!(v.is_empty(), "docs scan violations:\n{}", v.join("\n"));
}

#[test]
fn rule_1_catches_a_crate_missing_from_the_readme() {
    let mut r = real();
    r.readme = r.readme.replace("`i18n`, ", "");
    let v = only(run(&r), "rule 1:");
    assert!(v.iter().any(|m| m.contains("peisear-i18n")), "got {v:?}");
}

#[test]
fn rule_1_catches_a_crate_missing_from_workspace_layout() {
    let mut r = real();
    r.workspace_layout = r.workspace_layout.replace("peisear-i18n", "");
    let v = only(run(&r), "rule 1:");
    assert!(
        v.iter()
            .any(|m| m.contains("workspace-layout.md") && m.contains("peisear-i18n")),
        "got {v:?}"
    );
}

#[test]
fn rule_1_catches_a_crate_missing_from_crate_boundaries() {
    let mut r = real();
    r.crate_boundaries = r.crate_boundaries.replace("peisear-i18n", "");
    let v = only(run(&r), "rule 1:");
    assert!(
        v.iter()
            .any(|m| m.contains("crate-boundaries.md") && m.contains("peisear-i18n")),
        "got {v:?}"
    );
}

#[test]
fn rule_1b_catches_a_stale_count_in_workspace_layout() {
    let mut r = real();
    r.workspace_layout =
        r.workspace_layout
            .replacen("seven published crates", "six published crates", 1);
    let v = only(run(&r), "rule 1b:");
    assert!(
        v.iter()
            .any(|m| m.contains("workspace-layout.md") && m.contains("6 published crates")),
        "got {v:?}"
    );
}

#[test]
fn rule_1b_catches_a_stale_count_in_docs_readme() {
    let mut r = real();
    r.docs_readme = r.docs_readme.replacen(
        "seven crates and what belongs",
        "six crates and what belongs",
        1,
    );
    let v = only(run(&r), "rule 1b:");
    assert!(
        v.iter()
            .any(|m| m.contains("docs/README.md") && m.contains("6 crates")),
        "got {v:?}"
    );
}

#[test]
fn rule_1b_catches_a_stale_count_in_crate_boundaries_intro() {
    let mut r = real();
    r.crate_boundaries = r.crate_boundaries.replacen(
        "six implementation crates plus a thin facade",
        "five implementation crates plus a thin facade",
        1,
    );
    let v = only(run(&r), "rule 1b:");
    assert!(
        v.iter()
            .any(|m| m.contains("intro") && m.contains("5 implementation crates")),
        "got {v:?}"
    );
}

#[test]
fn rule_1b_catches_a_stale_count_in_crate_boundaries_heading() {
    let mut r = real();
    r.crate_boundaries = r.crate_boundaries.replacen(
        "## The six implementation crates",
        "## The five implementation crates",
        1,
    );
    let v = only(run(&r), "rule 1b:");
    assert!(
        v.iter()
            .any(|m| m.contains("heading") && m.contains("5 implementation crates")),
        "got {v:?}"
    );
}

#[test]
fn rule_2_catches_a_stale_msrv_sentence() {
    let mut r = real();
    r.build_from_source = r
        .build_from_source
        .replace("1.88 or later", "1.85 or later");
    let v = only(run(&r), "rule 2:");
    assert!(v.iter().any(|m| m.contains("1.85")), "got {v:?}");
}

#[test]
fn rule_2_catches_a_stale_msrv_in_contributing() {
    let mut r = real();
    r.contributing = r.contributing.replace("1.88 or later", "1.85 or later");
    let v = only(run(&r), "rule 2:");
    assert!(
        v.iter()
            .any(|m| m.contains("CONTRIBUTING.md") && m.contains("1.85")),
        "got {v:?}"
    );
}

#[test]
fn rule_2_catches_a_stale_verify_block() {
    let mut r = real();
    r.build_from_source = r
        .build_from_source
        .replace("# rustc 1.88.x", "# rustc 1.85.x");
    let v = only(run(&r), "rule 2:");
    assert!(v.iter().any(|m| m.contains("rustc 1.85.x")), "got {v:?}");
}

#[test]
fn rule_3_catches_a_manifest_entry_that_does_not_exist() {
    let mut r = real();
    r.deployment = r.deployment.replace("app.css", "app-renamed.css");
    let v = only(run(&r), "rule 3:");
    assert!(v.iter().any(|m| m.contains("app-renamed.css")), "got {v:?}");
}

#[test]
fn rule_3_catches_a_static_file_missing_from_the_manifest() {
    let mut r = real();
    r.deployment = r.deployment.replace("    calendar.js\n", "");
    let v = only(run(&r), "rule 3:");
    assert!(
        v.iter()
            .any(|m| m.contains("static/calendar.js") && m.contains("not listed")),
        "got {v:?}"
    );
}

#[test]
fn rule_4_catches_a_documented_default_that_does_not_match_config_rs() {
    let mut r = real();
    let needle = table_default(&r.configuration, "BIND_ADDR").expect("BIND_ADDR row");
    r.configuration = r
        .configuration
        .replacen(&format!("`{needle}`"), "`0.0.0.0:9999`", 1);
    let v = only(run(&r), "rule 4:");
    assert!(v.iter().any(|m| m.contains("BIND_ADDR")), "got {v:?}");
}

#[test]
fn rule_4_catches_a_documented_boolean_default_that_does_not_match_config_rs() {
    let mut r = real();
    let needle = table_default(&r.configuration, "COOKIE_SECURE").expect("COOKIE_SECURE row");
    r.configuration = r.configuration.replacen(&format!("`{needle}`"), "`1`", 1);
    let v = only(run(&r), "rule 4:");
    assert!(v.iter().any(|m| m.contains("COOKIE_SECURE")), "got {v:?}");
}

/// `WIZ-002`'s own review, `§10.36`'s class: `literal_string_default`/
/// `literal_bool_default` anchor on `config.rs`'s own literal text
/// (`env::var("DATABASE_URL")`), and a refactor that moves that
/// literal -- a shared constant, a different call shape -- used to
/// make the lookup return `None`, which the `if let` above simply did
/// not match: zero violations, nothing examined. These three plant
/// exactly that shape, one call site at a time, and must see rule 4
/// name the missing variable rather than go quiet.
#[test]
fn rule_4_reports_rather_than_silently_skips_when_database_url_s_literal_moves() {
    let mut r = real();
    r.config_rs = r
        .config_rs
        .replace("env::var(\"DATABASE_URL\")", "env::var(DATABASE_URL_VAR)");
    let v = only(run(&r), "rule 4:");
    assert!(
        v.iter()
            .any(|m| m.contains("DATABASE_URL") && m.contains("call shape")),
        "got {v:?}"
    );
}

#[test]
fn rule_4_reports_rather_than_silently_skips_when_bind_addr_s_literal_moves() {
    let mut r = real();
    r.config_rs = r
        .config_rs
        .replace("env::var(\"BIND_ADDR\")", "env::var(BIND_ADDR_VAR)");
    let v = only(run(&r), "rule 4:");
    assert!(
        v.iter()
            .any(|m| m.contains("BIND_ADDR") && m.contains("call shape")),
        "got {v:?}"
    );
}

/// `CFG-001` moved the anchor from `env::var("COOKIE_SECURE")` to the
/// `resolve_cookie_secure` function's own name (see
/// `literal_bool_default`'s doc comment) -- this plants that
/// function's own literal moving, not the `env::var` call, which is
/// no longer what the rule reads.
#[test]
fn rule_4_reports_rather_than_silently_skips_when_cookie_secure_s_literal_moves() {
    let mut r = real();
    r.config_rs = r.config_rs.replace(
        "fn resolve_cookie_secure(",
        "fn resolve_cookie_secure_renamed(",
    );
    let v = only(run(&r), "rule 4:");
    assert!(
        v.iter()
            .any(|m| m.contains("COOKIE_SECURE") && m.contains("call shape")),
        "got {v:?}"
    );
}

#[test]
fn rule_6_catches_a_raw_url_naming_a_file_that_does_not_exist() {
    let mut r = real();
    r.readme = format!(
        "{}\n![missing](https://github.com/nabbisen/peisear/raw/main/docs/src/assets/screenshots/does-not-exist.png)\n",
        r.readme
    );
    let v = only(run(&r), "rule 6:");
    assert!(
        v.iter().any(|m| m.contains("does-not-exist.png")),
        "got {v:?}"
    );
}

/// `DIA-003` §2's own table, case 1: an uncommented key whose value
/// disagrees with config.rs's default fails.
#[test]
fn rule_7_catches_an_uncommented_default_that_disagrees_with_config_rs() {
    let mut r = real();
    r.env_example = format!("{}\nBIND_ADDR=0.0.0.0:3000\n", r.env_example);
    let v = only(run(&r), "rule 7:");
    assert!(v.iter().any(|m| m.contains("BIND_ADDR")), "got {v:?}");
}

/// `DIA-003` §2's own table, case 2: the same line, commented, passes
/// -- a commented line is documentation, not a live override.
#[test]
fn rule_7_passes_the_same_line_commented() {
    let mut r = real();
    r.env_example = format!("{}\n# BIND_ADDR=0.0.0.0:3000\n", r.env_example);
    let v = only(run(&r), "rule 7:");
    assert!(v.is_empty(), "got {v:?}");
}

/// `DIA-003` §2's own table, case 3: an uncommented key no known
/// source recognises fails, rather than being silently skipped.
#[test]
fn rule_7_catches_an_unrecognised_key() {
    let mut r = real();
    r.env_example = format!("{}\nFRONTEND_URL=https://example.com\n", r.env_example);
    let v = only(run(&r), "rule 7:");
    assert!(
        v.iter()
            .any(|m| m.contains("FRONTEND_URL") && m.contains("no known source")),
        "got {v:?}"
    );
}

/// `JWT_SECRET` has no default to disagree with -- the violation is
/// the line being uncommented at all, regardless of its value. This is
/// the shape of the original defect (`§10.40`, 0.53.0) this rule
/// exists to make checkable.
#[test]
fn rule_7_catches_jwt_secret_uncommented_with_any_value() {
    let mut r = real();
    r.env_example = format!(
        "{}\nJWT_SECRET=change-me-to-a-long-random-string\n",
        r.env_example
    );
    let v = only(run(&r), "rule 7:");
    assert!(v.iter().any(|m| m.contains("JWT_SECRET")), "got {v:?}");
}

/// A known key with no fixed default to compare -- required with no
/// fallback at all (`SMTP_HOST`) -- passes rather than being flagged,
/// since there is nothing for an uncommented value to silently
/// override.
#[test]
fn rule_7_passes_a_known_key_with_no_fixed_default() {
    let mut r = real();
    r.env_example = format!("{}\nSMTP_HOST=smtp.example.com\n", r.env_example);
    let v = only(run(&r), "rule 7:");
    assert!(v.is_empty(), "got {v:?}");
}

/// `SMTP_PORT` and `RUST_LOG` do have fixed defaults, from sources
/// other than `config.rs` -- confirms rule 7 reaches both, not just
/// the `peisear-web` ones.
#[test]
fn rule_7_catches_a_mismatched_default_from_a_non_config_rs_source() {
    let mut r = real();
    r.env_example = format!("{}\nRUST_LOG=debug\nSMTP_PORT=587\n", r.env_example);
    let v = only(run(&r), "rule 7:");
    assert!(v.iter().any(|m| m.contains("RUST_LOG")), "got {v:?}");
    assert!(v.iter().any(|m| m.contains("SMTP_PORT")), "got {v:?}");
}

// ---------- rule 8: RFC 022 §3's rule, enforced (`CFG-003`) ----------

/// `CFG-003` §2, seen red one of two ways: plant the exact pre-`CFG-
/// 002` `SMTP_TLS_MODE` shape back into the real line that replaced
/// it -- one literal `env::var("SMTP_TLS_MODE")`, same as before the
/// plant, so this exercises the shape-check in isolation from the
/// population check (`§2`'s other half, below).
#[test]
fn rule_8_catches_a_planted_silent_default_shape() {
    let mut r = real();
    r.notify_config_rs = r.notify_config_rs.replace(
        "env::var(\"SMTP_TLS_MODE\").ok().as_deref(),",
        "env::var(\"SMTP_TLS_MODE\").ok().and_then(|s| TlsMode::from_str_loose(&s)).unwrap_or_else(|| TlsMode::default_for_port(465)),",
    );
    let v = only(run(&r), "rule 8:");
    // Exactly one violation, naming only the planted line -- a real
    // first attempt at this predicate bounded its window by the next
    // `;` rather than the current line, and `from_values(...)`'s own
    // seven-argument call has no `;` until it closes, so that first
    // attempt let SMTP_TLS_MODE's planted `.unwrap_or_else(` leak
    // backwards onto the six lines above it, flagging SMTP_HOST/
    // SMTP_USER/SMTP_PASSWORD/SMTP_FROM_ADDRESS/SMTP_PORT alongside
    // the one real plant. This asserts the exact set, not merely that
    // SMTP_TLS_MODE is among whatever was found, so that regression
    // cannot return silently.
    assert_eq!(
        v,
        vec![
            "rule 8: peisear-notify's config.rs's SMTP_TLS_MODE discards a present-but-unusable \
             value (.ok()/.map(/.and_then() before falling back unconditionally \
             (.unwrap_or(/.unwrap_or_else() -- RFC 022 §3 requires a refusal, by name, for a \
             value that was present and could not be used, not a silent default"
                .to_string()
        ],
        "got {v:?}"
    );
}

/// The shape-check's own negative: `DATABASE_URL`'s and `BIND_ADDR`'s
/// real `env::var("X").unwrap_or_else(...)` lines sit two lines above
/// `COOKIE_SECURE`'s real call in the same file -- confirms the
/// statement-bounded window does not let a neighbour's absence-only
/// fallback make a different variable's call look safe, or make
/// those two look like violations themselves.
#[test]
fn rule_8_passes_the_real_tree_including_the_two_absence_only_fallbacks() {
    let r = real();
    let v = only(run(&r), "rule 8:");
    assert!(v.is_empty(), "got {v:?}");
}

/// `CFG-003` §2, seen red the other way: break rule 8's own anchor by
/// renaming one literal `env::var("SMTP_PORT")` call so the predicate
/// can no longer find it -- the right outcome is the population
/// assertion reporting the drop, not the shape-check silently
/// agreeing there is nothing wrong because it now examines nothing
/// about that call site at all (`§10.36` instance 6's class, in this
/// rule from the day it was written rather than discovered later).
#[test]
fn rule_8_reports_rather_than_silently_skips_when_a_literal_moves() {
    let mut r = real();
    r.notify_config_rs = r
        .notify_config_rs
        .replace("env::var(\"SMTP_PORT\")", "env::var(SMTP_PORT_VAR)");
    let v = only(run(&r), "rule 8:");
    assert!(
        v.iter()
            .any(|m| m.contains("examined") && m.contains("expected")),
        "got {v:?}"
    );
}

/// The unknown-name half of the census: a variable this rule finds
/// that `KNOWN_ENV_VAR_NAMES` does not list must be reported by name,
/// not silently folded into "the count changed."
#[test]
fn rule_8_reports_a_literal_env_var_not_in_the_known_census() {
    let mut r = real();
    r.notify_config_rs = format!(
        "{}\nfn extra() {{ let _ = env::var(\"SMTP_EXTRA_THING\"); }}\n",
        r.notify_config_rs
    );
    let v = only(run(&r), "rule 8:");
    assert!(
        v.iter()
            .any(|m| m.contains("SMTP_EXTRA_THING") && m.contains("KNOWN_ENV_VAR_NAMES")),
        "got {v:?}"
    );
}

/// `CFG-003` round 2 §3, plant 1: the real `SMTP_PORT` defect at
/// `c53e7bc`, verbatim (`git show c53e7bc:crates/peisear-notify/src/
/// config.rs`), added as a brand new site. Both halves fire: the
/// predicate names the variable, and the census reports the site
/// count moving (17, not 16) -- round 1's own plant only showed the
/// census half; this confirms the predicate also reaches the real,
/// multi-line layout once added as new code.
#[test]
fn rule_8_catches_the_real_four_line_smtp_port_shape_added_as_a_new_site() {
    let mut r = real();
    r.notify_config_rs = format!(
        "{}\nfn planted() {{\n    let port = env::var(\"SMTP_PORT\")\n        .ok()\n        \
         .and_then(|s| s.parse::<u16>().ok())\n        .unwrap_or(465);\n}}\n",
        r.notify_config_rs
    );
    let v = only(run(&r), "rule 8:");
    assert!(
        v.iter()
            .any(|m| m.contains("SMTP_PORT") && m.contains("discards")),
        "the predicate must name SMTP_PORT on the real multi-line layout: got {v:?}"
    );
    assert!(
        v.iter()
            .any(|m| m.contains("17") && m.contains("expected 16")),
        "the census must also report the site count moving: got {v:?}"
    );
}

/// `CFG-003` round 2 §3, plant 2 -- **this round's own acceptance
/// test**. The same real `SMTP_PORT` defect, planted *in place* over
/// the existing safe argument line, so the literal `env::var("SMTP_
/// PORT")` site count stays at 16. This is what a reintroduction
/// actually looks like, and it is the plant that passed silently
/// (`214 passed; 0 failed`, no rule 8 message at all) against round
/// 1's line-bounded window at `8b96a32`.
#[test]
fn rule_8_catches_the_real_four_line_smtp_port_shape_planted_in_place() {
    let mut r = real();
    r.notify_config_rs = r.notify_config_rs.replace(
        "env::var(\"SMTP_PORT\").ok().as_deref(),",
        "env::var(\"SMTP_PORT\")\n                .ok()\n                \
         .and_then(|s| s.parse::<u16>().ok())\n                .unwrap_or(465),",
    );
    let v = only(run(&r), "rule 8:");
    assert!(
        v.iter()
            .any(|m| m.contains("SMTP_PORT") && m.contains("discards")),
        "an in-place reintroduction of the real defect must be caught by the predicate, \
         with the site count unchanged: got {v:?}"
    );
}

/// Not asked for by name in `§3`'s own list, but the same measurement
/// for the fourth reachable historical shape (`RUST_LOG` has no
/// literal `env::var` at all, so it is the one structurally excluded,
/// named in the doc comment rather than tested here): `SMTP_TLS_
/// MODE`'s own real pre-fix shape at `c53e7bc`, planted in place.
#[test]
fn rule_8_catches_the_real_four_line_smtp_tls_mode_shape_planted_in_place() {
    let mut r = real();
    r.notify_config_rs = r.notify_config_rs.replace(
        "env::var(\"SMTP_TLS_MODE\").ok().as_deref(),",
        "env::var(\"SMTP_TLS_MODE\")\n                .ok()\n                \
         .and_then(|s| TlsMode::from_str_loose(&s))\n                \
         .unwrap_or_else(|| TlsMode::default_for_port(port)),",
    );
    let v = only(run(&r), "rule 8:");
    assert!(
        v.iter()
            .any(|m| m.contains("SMTP_TLS_MODE") && m.contains("discards")),
        "got {v:?}"
    );
}

/// `CFG-003` round 2 §3, plant 4: `COOKIE_SECURE`'s own real pre-fix
/// shape at `f2aea9b` (`git show f2aea9b:crates/peisear-web/src/
/// config.rs`), three lines, planted in place in `config.rs`.
#[test]
fn rule_8_catches_the_real_three_line_cookie_secure_shape() {
    let mut r = real();
    r.config_rs = r.config_rs.replace(
        "let cookie_secure = resolve_cookie_secure(env::var(\"COOKIE_SECURE\").ok().as_deref())?;",
        "let cookie_secure = env::var(\"COOKIE_SECURE\")\n            .map(|v| v == \"1\" || \
         v.eq_ignore_ascii_case(\"true\"))\n            .unwrap_or(false);",
    );
    let v = only(run(&r), "rule 8:");
    assert!(
        v.iter()
            .any(|m| m.contains("COOKIE_SECURE") && m.contains("discards")),
        "got {v:?}"
    );
}

/// `QS-002` `§1`: seen red the first way -- a command added to the
/// README's Quick Start that names no path install.md offers. **Planted
/// right after the section's own heading**, not against whatever
/// currently follows the section (`QS-002`'s own review, finding 2):
/// anchoring on a neighbouring heading stops planting anything the
/// moment that neighbour moves, which is exactly what this round's own
/// fix does to `## Features`.
#[test]
fn rule_9_catches_a_quick_start_command_with_no_matching_install_md_path() {
    let mut r = real();
    r.readme = r.readme.replace(
        "## Quick Start\n",
        "## Quick Start\n\n\
         **Or, from a package manager we don't actually publish to:**\n\n\
         ```bash\n\
         brew install peisear\n\
         ```\n",
    );
    let v = only(run(&r), "rule 9:");
    assert!(
        v.iter()
            .any(|m| m.contains("brew install peisear") && m.contains("does not offer")),
        "got {v:?}"
    );
}

/// `QS-002` `§1`: seen red the other way, the half that gets skipped --
/// breaking this rule's own anchor (`## Quick Start`) must report the
/// lookup failing, not report zero violations having examined nothing.
#[test]
fn rule_9_reports_rather_than_silently_skips_when_its_anchor_moves() {
    let mut r = real();
    r.readme = r.readme.replace("## Quick Start", "## Getting Going Fast");
    let v = only(run(&r), "rule 9:");
    assert!(
        v.iter()
            .any(|m| m.contains("no \"## Quick Start\" heading to check")),
        "got {v:?}"
    );
}

/// `QS-002` `§3`: the population census is itself plantable -- removing a
/// command from the Quick Start must change the examined count, not pass
/// silently because the one command this rule lost sight of happened to
/// have no install.md counterpart to flag either.
#[test]
fn rule_9_census_catches_a_command_disappearing_from_the_quick_start() {
    let mut r = real();
    r.readme = r.readme.replacen(
        "cargo install peisear\npeisear\n",
        "cargo install peisear\n",
        1,
    );
    let v = only(run(&r), "rule 9:");
    assert!(
        v.iter().any(|m| m.contains("examined 4 command lines")
            && m.contains(&EXPECTED_QUICK_START_COMMAND_COUNT.to_string())),
        "got {v:?}"
    );
}

#[test]
fn the_helpers_do_what_the_rules_assume() {
    assert_eq!(short_crate_name("peisear-i18n"), "i18n");
    assert_eq!(short_crate_name("peisear"), "peisear");
    assert!(mentions_crate("the `peisear-core` crate", "peisear-core"));
    assert!(mentions_crate("Seven crates: `core`, ...", "peisear-core"));
    assert!(!mentions_crate("Six crates: `auth`, ...", "peisear-i18n"));
    assert_eq!(
        bold_or_later("needs `rustc` **1.88 or later**."),
        Some("1.88".into())
    );
    assert_eq!(word_to_number("seven"), Some(7));
    assert_eq!(word_to_number("eleven"), None);
    assert_eq!(
        number_before(
            "peisear is split into six implementation crates plus a thin facade",
            " implementation crates plus a thin facade"
        ),
        Some(6)
    );
    // The subset sentences rule 1b must not match: no fixed phrase shape
    // appears in either, so none of the extractors find anything to flag.
    assert_eq!(
        implementation_crate_count_intro("Depends on five of the six implementation crates"),
        None
    );
    assert_eq!(
        implementation_crate_count_heading("four of the other five crates depend on it"),
        None
    );
    assert_eq!(
        implementation_crate_count_heading("## The six implementation crates"),
        Some(6)
    );
    assert_eq!(
        published_crate_count("containing seven published crates plus static assets"),
        Some(7)
    );
    assert_eq!(
        readme_index_crate_count("why there are\n  seven crates and what belongs in each"),
        Some(7)
    );
    assert_eq!(
        verify_block_version("# rustc 1.88.x ...   (or newer)", "rustc"),
        Some("1.88".into())
    );
    assert_eq!(
        literal_string_default(
            "env::var(\"DATABASE_URL\").unwrap_or_else(|_| \"sqlite://data/app.db\".to_string());",
            "DATABASE_URL"
        ),
        Some("sqlite://data/app.db".into())
    );
    assert_eq!(
        literal_bool_default(
            "fn resolve_cookie_secure(v: Option<&str>) -> Result<bool, ConfigError> {\n    \
             match v {\n        None => Ok(false),\n        Some(_) => todo!(),\n    }\n}",
            "resolve_cookie_secure"
        ),
        Some(false)
    );
    assert_eq!(
        table_default("| `BIND_ADDR` | `0.0.0.0:3000` | notes |", "BIND_ADDR"),
        Some("0.0.0.0:3000".into())
    );
    assert_eq!(
        manifest_static_files(
            "## What to ship\n\n```\n/var/lib/peisear/\n├── peisear\n└── static/\n    ├── app.css\n    └── board.js\n```\n"
        ),
        vec!["app.css".to_string(), "board.js".to_string()]
    );
    assert_eq!(
        raw_url_paths(
            "![a](https://github.com/nabbisen/peisear/raw/main/docs/a.png) and [b](https://github.com/nabbisen/peisear/raw/main/docs/b.png \"title\")"
        ),
        vec!["docs/a.png".to_string(), "docs/b.png".to_string()]
    );
    // `DOCS-008` review, F-1: rule 6 passes vacuously if `RAW_URL_PREFIX`
    // ever stops matching anything in README.md (a renamed repository, a
    // host change) -- the plant test can't catch that, since it builds
    // its own URL from the same literal. This is the guard: the real
    // README.md must still contain at least one URL the prefix matches.
    assert!(
        !raw_url_paths(&real().readme).is_empty(),
        "README.md has no raw_url_paths() match -- rule 6 would pass by matching nothing"
    );
    assert_eq!(
        rust_log_default(
            "fn build_env_filter(raw: Option<String>) -> Result<EnvFilter, RustLogError> {\n    \
             const DEFAULT_FILTER: &str = \"info,sqlx=warn\";\n    todo!()\n}"
        ),
        Some("info,sqlx=warn".into())
    );
    assert_eq!(
        smtp_port_default(
            "fn resolve_smtp_port(raw: Option<&str>) -> Result<u16, SmtpConfigError> {\n    \
             match raw {\n        None => Ok(465),\n        Some(v) => todo!(),\n    }\n}"
        ),
        Some(465)
    );
    assert_eq!(
        env_example_entries(
            "# comment\nBIND_ADDR=0.0.0.0:3000\n\n# JWT_SECRET=change-me\nFOO = bar \n"
        ),
        vec![
            ("BIND_ADDR".to_string(), "0.0.0.0:3000".to_string()),
            ("FOO".to_string(), "bar".to_string()),
        ]
    );
    // Same guard as rule 6's own, above: confirm each new parser finds
    // its real target rather than only a synthetic one, so a rename or
    // refactor in main.rs/peisear-notify that silently stops matching
    // is a failing assertion here, not a rule that quietly checks
    // nothing against the real sources.
    let real = real();
    assert_eq!(
        rust_log_default(&real.main_rs),
        Some("info,sqlx=warn,hyper=warn,tower_http=info".into()),
        "main.rs's RUST_LOG fallback no longer matches rust_log_default's own pattern"
    );
    assert_eq!(
        smtp_port_default(&real.notify_config_rs),
        Some(465),
        "peisear-notify's SMTP_PORT fallback no longer matches smtp_port_default's own pattern"
    );
    assert_eq!(
        env_var_literal_names("env::var(\"FOO\").ok(); env::var(\"BAR\").unwrap_or_default();"),
        vec!["FOO".to_string(), "BAR".to_string()]
    );
    assert!(
        silent_default_violations(
            "fragment",
            "env::var(\"X\").ok().and_then(|s| s.parse::<u16>().ok()).unwrap_or(465);"
        )
        .iter()
        .any(|m| m.contains('X'))
    );
    assert!(
        silent_default_violations(
            "fragment",
            "env::var(\"X\").unwrap_or_else(|_| \"d\".into());"
        )
        .is_empty(),
        "an absence-only fallback, with no discard combinator before it, must not be flagged"
    );
    assert!(
        silent_default_violations("fragment", "resolve_x(env::var(\"X\").ok().as_deref())?;")
            .is_empty(),
        "forwarding the looked-up value to a Result-returning resolver, with no local \
         .unwrap_or( at all, must not be flagged"
    );
    // `CFG-003` round 2 §2's own closure-comma case, checked rather
    // than assumed from the depth-tracking reasoning alone: a comma
    // inside a closure's own parameter list sits one depth deeper
    // than the chain's own, so it must not terminate the window
    // before the real `.unwrap_or(` is reached.
    assert!(
        silent_default_window(
            "env::var(\"X\").ok().and_then(|s, extra| s.parse().ok()).unwrap_or(1);",
            0,
        )
        .contains(".unwrap_or("),
        "a comma inside a closure's own parameter list is deeper than the chain's own depth \
         and must not end the window early"
    );
}

#[test]
fn a_planted_git_exclude_citation_is_counted() {
    let files = vec![(
        "x.md".to_string(),
        "see .git-exclude/foo and .git-exclude/bar".to_string(),
    )];
    assert_eq!(git_exclude_citations(&files), 2);
}

/// `DOC-002` §7: both halves of the scope boundary, proven on the
/// literal paths the rule reasons about -- a document in scope, a
/// handoff that must not be, and all four named exceptions.
#[test]
fn rule_5_scope_catches_a_document_and_excludes_a_handoff() {
    assert!(in_rule_5_scope("docs/architecture/workspace-layout.md"));
    assert!(in_rule_5_scope("rfcs/done/999-example.md"));
    assert!(
        !in_rule_5_scope("rfcs/handoffs/999-example/README.md"),
        "a handoff is an execution record, not documentation"
    );
    assert!(!in_rule_5_scope(SELF_PATH));
    assert!(!in_rule_5_scope("docs/specification/README.md"));
    assert!(!in_rule_5_scope(
        "docs/specification/history/peisear-0.20.0-requirements-en.md"
    ));
    assert!(!in_rule_5_scope(
        "rfcs/accepted/019-what-is-in-the-repository.md"
    ));
}

/// Both halves again, this time against the real tree rather than
/// literal strings -- `rule_5_scope_catches_a_document_and_excludes_a_
/// handoff` proves the predicate; this proves the *walker* applies it
/// correctly to what is actually on disk, which a predicate test alone
/// cannot: a directory-traversal bug would still pass that one.
#[test]
fn rule_5_population_includes_docs_and_rfcs_but_excludes_handoffs() {
    let files = docs_and_rfcs_files();
    assert!(
        files.iter().any(|(p, _)| p.starts_with("docs/")),
        "expected at least one real docs/ file in rule 5's population"
    );
    assert!(
        files
            .iter()
            .any(|(p, _)| p.starts_with("rfcs/") && !p.starts_with("rfcs/handoffs/")),
        "expected at least one real rfcs/ file (not a handoff) in rule 5's population"
    );
    assert!(
        !files.iter().any(|(p, _)| p.starts_with("rfcs/handoffs/")),
        "rfcs/handoffs/ is an execution record, not documentation, and must not appear"
    );
    assert!(
        !files
            .iter()
            .any(|(p, _)| p == "docs/specification/README.md"),
        "the definition row's own document must be excepted"
    );
}

/// Live, not `#[ignore]`d. `DOC-002` closed the path-spelling gap (19
/// citations); `GRD-003` closes the bare-file-name gap the path needle
/// could never see (64 citations across 21 files, the same shape
/// `§10.36` names: a rule named for a subject and keyed on a string
/// enforces the string). Both needles summed here -- a citation that
/// spells the path and one that spells the bare name are the same
/// defect under this rule's own name.
#[test]
fn no_document_rfc_or_published_doc_comment_cites_a_private_file() {
    let mut files = docs_and_rfcs_files();
    files.extend(published_doc_comment_lines());
    let path_count = git_exclude_citations(&files);
    let review_count = review_file_citation_count(&files);
    assert_eq!(
        path_count, 0,
        "{path_count} citations to .git-exclude/ remain outside the named exceptions"
    );
    assert_eq!(
        review_count, 0,
        "{review_count} bare review-file-name citations remain -- extract the substance \
         or re-point to a published handoff, never publish the private file itself"
    );
}

/// `GRD-003 §4` constraint 2: both house-style spellings, with and
/// without `.md`, must be caught.
#[test]
fn review_file_citations_catches_both_spellings() {
    let with_md = "see `QA-002-review.md` §3 for the reasoning";
    let without_md = "see `QA-002-review` §3 for the reasoning";
    assert_eq!(review_file_citations(with_md), vec!["QA-002-review.md"]);
    assert_eq!(review_file_citations(without_md), vec!["QA-002-review"]);
}

/// `GRD-003 §4` constraint 3 and `§1`'s own residual: an ordinary
/// hyphenated prose word ending in "review" must not match, and must
/// not need an exception list to exclude -- the identifier-shape check
/// on the prefix is what does this, not a name on a list.
#[test]
fn review_file_citations_does_not_match_ordinary_prose() {
    let text = "the author is mid-review; this needs a design-review before merge";
    assert!(
        review_file_citations(text).is_empty(),
        "an ordinary lowercase-prefixed word ending in -review must not match: {:?}",
        review_file_citations(text)
    );
}

/// A longer word built on the suffix (`reviewed`/`reviewing`/`reviewer`)
/// must not match -- the right-hand boundary check, not just the left.
#[test]
fn review_file_citations_does_not_match_a_longer_word_on_the_suffix() {
    let text = "QA-002-reviewed this already; QA-002-reviewer noted it; QA-002-reviewing now";
    assert!(
        review_file_citations(text).is_empty(),
        "a longer word built on the suffix must not match: {:?}",
        review_file_citations(text)
    );
}

/// Widened past `-review` alone (`GRD-003 §4`'s residual): the private
/// area's other real suffixes, `-decision`/`-decisions`/
/// `-recommendation`, measured against its own listing, not assumed.
#[test]
fn review_file_citations_catches_the_widened_suffixes() {
    let text = "`ISSUE-006-decision.md` says one thing, `DOC-900-decisions` another, \
                `QA-900-recommendation.md` a third";
    let mut found = review_file_citations(text);
    found.sort();
    let mut expected = vec![
        "ISSUE-006-decision.md".to_string(),
        "DOC-900-decisions".to_string(),
        "QA-900-recommendation.md".to_string(),
    ];
    expected.sort();
    assert_eq!(found, expected);
}

/// `GRD-003 §10`'s own exit condition: the widened rule must be shown
/// failing on a planted citation, not merely passing because nothing
/// was ever tried against it.
#[test]
fn a_planted_bare_review_citation_is_caught() {
    let files = vec![(
        "x.md".to_string(),
        "see `QA-999-review.md` §1 and `TT-999-review` §2".to_string(),
    )];
    assert_eq!(review_file_citation_count(&files), 2);
}

// ---------- rule 10: SUP-005 ----------

#[test]
fn persistent_state_backend_title_reads_the_register_s_own_naming_convention() {
    assert_eq!(
        persistent_state_backend_title(
            "**NFR-CMP-007 — Persistent state on the PostgreSQL backend**"
        ),
        Some("PostgreSQL".to_string())
    );
    assert_eq!(
        persistent_state_backend_title("**NFR-CMP-006 — Licence**"),
        None
    );
    assert_eq!(
        persistent_state_backend_title("Persistent state on the PostgreSQL backend"),
        None,
        "prose mentioning the phrase without the entry marker must not match"
    );
}

#[test]
fn backend_support_statuses_reads_the_governing_last_status_line_not_the_first() {
    let body = "\
**NFR-CMP-007 — Persistent state on the PostgreSQL backend**

*Status*: Not implemented. First attempt, reverted.

*Added (0.59.0)* — made real.

*Status*: Implemented. *Priority*: P1.

**NFR-CMP-006 — Licence**

*Status*: Implemented.
";
    let out = backend_support_statuses(body);
    assert_eq!(
        out,
        vec![("PostgreSQL".to_string(), Some("Implemented".to_string()))],
        "the entry's own last *Status* line must win, and the next entry's \
         Licence line must not be credited to PostgreSQL's span: {out:?}"
    );
}

/// Acceptance criterion 5: the rule must track the register, not hard-code
/// today's answer. If the governing status ever reads anything other than
/// the bare word `Implemented` -- `Partial`, `Not defined`, `Deferred`,
/// anything -- [`governing_status_word`] returns that other word, and
/// [`backend_support_denials`] below goes quiet for that backend even
/// though a denying sentence is present.
#[test]
fn backend_support_denials_goes_quiet_when_the_register_is_not_implemented() {
    let requirements_md = "\
**NFR-CMP-007 — Persistent state on the PostgreSQL backend**

*Status*: Partial. *Priority*: P1.
";
    let docs = vec![(
        "README.md".to_string(),
        "A PostgreSQL backend exists, not yet a supported configuration.".to_string(),
    )];
    let v = backend_support_denials(requirements_md, &docs);
    assert!(
        v.is_empty(),
        "a non-Implemented governing status must silence the rule for that backend: {v:?}"
    );
}

/// The dated exception (`SUP-005 §3`), stated narrowly: a bare `N.N.N`
/// version token anywhere in the same window is enough to read a denial
/// as a dated record rather than a live claim. This is the exact shape
/// of `requirements.md`'s own two correct sentences ("PostgreSQL is not
/// a supported configuration at 0.56.0") -- not every possible way of
/// dating a claim, only this one.
#[test]
fn backend_support_denials_exempts_a_sentence_naming_a_release() {
    let requirements_md = "\
**NFR-CMP-007 — Persistent state on the PostgreSQL backend**

*Status*: Implemented.
";
    let docs = vec![(
        "requirements.md".to_string(),
        "PostgreSQL is not a supported configuration at 0.56.0, until this entry.".to_string(),
    )];
    let v = backend_support_denials(requirements_md, &docs);
    assert!(
        v.is_empty(),
        "a sentence naming a release must be exempt: {v:?}"
    );
}

/// `SUP-005`'s own plant: the tree as it stands. `README.md:149` denies
/// PostgreSQL's support with no version named, while the register reads
/// `Implemented` -- this is the literal shape of the real red state,
/// not a paraphrase of it, confirmed live below by
/// `no_in_scope_document_denies_a_backend_the_register_says_is_implemented`.
#[test]
fn backend_support_denials_catches_the_undated_denial_shape() {
    let requirements_md = "\
**NFR-CMP-007 — Persistent state on the PostgreSQL backend**

*Status*: Implemented.
";
    let docs = vec![(
        "README.md".to_string(),
        "A PostgreSQL backend now has real code behind it, selectable at build time \
         (`--features postgres`) and proven against a real server in CI — not yet a \
         supported configuration, and not reachable from any published archive."
            .to_string(),
    )];
    let v = backend_support_denials(requirements_md, &docs);
    assert_eq!(v.len(), 1, "got {v:?}");
    assert!(
        v[0].contains("rule 10:") && v[0].contains("PostgreSQL"),
        "got {v:?}"
    );
}

/// Acceptance criterion 5 and `SUP-005 §6`'s own instruction: the rule
/// must iterate over whatever backends the register names, not a
/// hard-coded PostgreSQL branch -- demonstrated here with a backend the
/// register has never heard of, the same shape a future MariaDB entry
/// will take once `DEC-028`'s cut adds it.
#[test]
fn backend_support_denials_is_generic_over_any_backend_the_register_names() {
    let requirements_md = "\
**NFR-CMP-099 — Persistent state on the FooDB backend**

*Status*: Implemented.
";
    let docs = vec![(
        "docs/example.md".to_string(),
        "FooDB exists, but is not a supported configuration today.".to_string(),
    )];
    let v = backend_support_denials(requirements_md, &docs);
    assert_eq!(v.len(), 1, "got {v:?}");
    assert!(v[0].contains("FooDB"), "got {v:?}");
}

#[test]
fn negative_support_phrase_occurrences_matches_all_three_forms_without_double_counting() {
    let text = "not yet a supported configuration. is not a supported configuration. \
                not a supported configuration.";
    let found = negative_support_phrase_occurrences(text);
    assert_eq!(found.len(), 3, "got {found:?}");
    assert_eq!(found[0].0, "not yet a supported configuration");
    assert_eq!(found[1].0, "is not a supported configuration");
    assert_eq!(found[2].0, "not a supported configuration");
}

#[test]
fn contains_version_token_requires_three_digit_groups() {
    assert!(contains_version_token(
        "shipped at 0.56.0 and never revisited"
    ));
    assert!(!contains_version_token(
        "shipped in release 56 and never revisited"
    ));
    assert!(!contains_version_token(
        "version 0.56 is close but only two groups"
    ));
}

#[test]
fn in_sup_005_scope_admits_readme_and_docs_but_excludes_history_and_non_markdown() {
    assert!(in_sup_005_scope("README.md"));
    assert!(in_sup_005_scope("docs/operations/scaling.md"));
    assert!(!in_sup_005_scope("docs/specification/history/0.50.0.md"));
    assert!(!in_sup_005_scope("docs/architecture/diagram.png"));
    assert!(!in_sup_005_scope("changelog/0.70-0.79.md"));
    assert!(!in_sup_005_scope("rfcs/accepted/028-a-third-database.md"));
}

/// Live, not `#[ignore]`d. `SUP-005 §4`'s own plant: at the time this
/// test was written, `README.md:149` denies PostgreSQL's support with
/// no version named, while `NFR-CMP-007`'s governing status reads
/// `Implemented` -- this must fail here first, quoted in the round's
/// own report, before `DOC-008`'s edit turns it green.
#[test]
fn no_in_scope_document_denies_a_backend_the_register_says_is_implemented() {
    let requirements_md =
        fs::read_to_string(repo_root().join("docs/specification/requirements.md"))
            .expect("read requirements.md");
    let docs = sup_005_scope_files();
    let v = backend_support_denials(&requirements_md, &docs);
    assert!(v.is_empty(), "rule 10 violations:\n{}", v.join("\n"));
}

// ---------- rule 10, round 2: the review's own finding 1 ----------
//
// `SUP-005`'s review found the shipped rule's exemption window (a flat
// ±300 bytes either side of the phrase) exempted a live denial on the
// strength of a version token belonging to an *unrelated* claim a few
// hundred bytes away in the same paragraph -- the real,
// pre-`DOC-008` `crate-boundaries.md` paragraph, planted verbatim
// below, not paraphrased. Narrowed to the denial's own sentence, with
// a table-row exception for `requirements.md`'s own Appendix-C rows,
// which carry their version in the row's first cell, not in the
// denial's own sentence.

/// The worst case the review named: a denial sentence with no version
/// token of its own, immediately preceded by an unrelated sentence that
/// has one. The shipped (±300-byte) rule exempted this; it must not any
/// more.
#[test]
fn backend_support_denials_catches_a_denial_next_to_an_unrelated_sentence_naming_a_version() {
    let requirements_md = "\
**NFR-CMP-007 — Persistent state on the PostgreSQL backend**

*Status*: Implemented.
";
    let docs = vec![(
        "docs/architecture/crate-boundaries.md".to_string(),
        "**As of 0.56.0, the conformance suite `RFC 018` P4 asked for exists and is \
         green**: this crate's own storage suite and `peisear-web`'s 37 lock tests run \
         against a real PostgreSQL server in CI, on every push, with no test helper left \
         hardcoding a `sqlite://` pool. **Still off by default and not a supported \
         configuration**: selecting `postgres` is additive, mutually exclusive with \
         `sqlite`, and an operator who does not choose it sees no change; 298 of \
         `peisear-web`'s 335 integration tests still never run against PostgreSQL, among \
         them the only tests proving two **P0** privacy controls, and no release \
         documents an install path."
            .to_string(),
    )];
    let v = backend_support_denials(requirements_md, &docs);
    assert_eq!(
        v.len(),
        1,
        "the denial's own sentence names no version -- a prior sentence's unrelated \
         0.56.0 must not exempt it: {v:?}"
    );
    assert!(v[0].contains("PostgreSQL"), "got {v:?}");
}

/// The table-row half of the review's own fix: a dated Appendix-C-style
/// row whose version sits in the row's first cell, hundreds of bytes
/// from the denial phrase in the same (very long) row -- too far for
/// even the shipped ±300-byte window, which is exactly why this shape
/// needs its own rule rather than a wider window.
#[test]
fn backend_support_denials_exempts_a_table_row_whose_version_sits_far_from_the_phrase() {
    let requirements_md = "\
**NFR-CMP-099 — Persistent state on the FooDB backend**

*Status*: Implemented.
";
    let padding = "filler text ".repeat(40); // ~480 bytes, wider than the old ±300 window
    let row = format!(
        "| **0.56.0** | FooDB | {padding}Running peisear on FooDB is still not a \
         supported configuration {padding}|"
    );
    let docs = vec![("docs/specification/requirements.md".to_string(), row)];
    let v = backend_support_denials(requirements_md, &docs);
    assert!(
        v.is_empty(),
        "a dated Appendix-C row must stay exempt however far its version sits from the \
         phrase, as long as both are in the same row: {v:?}"
    );
}

/// The same row shape, but the phrase's own row carries no version at
/// all -- no cell to exempt it, so this must still be caught.
#[test]
fn backend_support_denials_catches_a_table_row_with_no_version_in_it() {
    let requirements_md = "\
**NFR-CMP-099 — Persistent state on the FooDB backend**

*Status*: Implemented.
";
    let row = "| **unreleased** | FooDB | Running peisear on FooDB is still not a \
               supported configuration |"
        .to_string();
    let docs = vec![("docs/specification/requirements.md".to_string(), row)];
    let v = backend_support_denials(requirements_md, &docs);
    assert_eq!(v.len(), 1, "got {v:?}");
}

/// `SUP-005` review §3's recommendation, widened per round 2's own
/// review (`§3`'s "optional refinement"): `docs_scan::governing_status_word`
/// and `spec_scan::governing_status_token` implement `DEC-028`'s own
/// "last `*Status*:` wins" rule twice, independently, on purpose (per
/// each one's own doc comment). The risk named is silent divergence.
/// Round 2's own version of this test matched only the one backend
/// entry `requirements.md` names today (`NFR-CMP-007`) -- accurate, but
/// an `n = 1` guard reading as "every entry." `spec_scan::requirement_entries`
/// already walks all 174, so there is no reason this test should see
/// fewer: for **every** entry, `docs_scan`'s one-word answer must be a
/// prefix of whatever `spec_scan`'s own (possibly multi-word) token
/// reads for that same entry's own `body`, at no extra code -- both
/// readers run on the one span `spec_scan::requirement_entries` already
/// found.
#[test]
fn governing_status_word_agrees_with_spec_scan_s_own_governing_status_token() {
    let requirements_md =
        fs::read_to_string(repo_root().join("docs/specification/requirements.md"))
            .expect("read requirements.md");
    let entries = crate::spec_scan::requirement_entries(&requirements_md);
    assert!(
        !entries.is_empty(),
        "requirements.md names no requirement entry to check against"
    );
    for entry in &entries {
        let our_word = governing_status_word(&entry.body);
        match (&our_word, &entry.status_token) {
            (None, None) => {}
            (Some(ours), Some(theirs)) if theirs.starts_with(ours.as_str()) => {}
            _ => panic!(
                "rule 10's own governing_status_word disagrees with \
                 spec_scan::governing_status_token for {} ({}): ours = {our_word:?}, \
                 spec_scan's = {:?}",
                entry.id, entry.area, entry.status_token
            ),
        }
    }
}

// ---------- rule 11: every backend, or one named scope (`RFC 049`) ----------

#[test]
fn rule_11_known_backends_reads_the_register_including_sqlite() {
    let requirements_md =
        fs::read_to_string(repo_root().join("docs/specification/requirements.md"))
            .expect("read requirements.md");
    let backends = rule_11_known_backends(&requirements_md);
    assert!(
        backends.contains(&"SQLite".to_string())
            && backends.contains(&"PostgreSQL".to_string())
            && backends.contains(&"MariaDB".to_string()),
        "expected SQLite, PostgreSQL and MariaDB, got {backends:?}"
    );
}

#[test]
fn rule_11_known_backends_is_generic_over_any_backend_the_register_names() {
    let requirements_md = "\
**NFR-CMP-003 — Single-file database (SQLite backend)**
*Status*: Implemented.

**NFR-AREA-050 — Persistent state on the Fourth backend**
*Status*: Implemented.
";
    let backends = rule_11_known_backends(requirements_md);
    assert!(
        backends.contains(&"Fourth".to_string()),
        "a new register entry using the established title shape must be picked up \
         with no code change, got {backends:?}"
    );
}

#[test]
fn rule_11_known_backends_drops_sqlite_if_its_own_status_is_not_implemented() {
    let requirements_md = "\
**NFR-CMP-003 — Single-file database (SQLite backend)**
*Status*: Deferred.
";
    let backends = rule_11_known_backends(requirements_md);
    assert!(
        !backends.contains(&"SQLite".to_string()),
        "got {backends:?}"
    );
}

#[test]
fn rule_11_scope_declaration_reads_the_one_fixed_shape() {
    let doc = "Some prose.\n\n**Backend scope**: this page covers the SQLite backend only.\n\nMore prose.\n";
    assert_eq!(
        rule_11_scope_declaration(doc),
        Some("SQLite".to_string())
    );
    assert_eq!(rule_11_scope_declaration("No declaration here."), None);
}

/// `backup.md:1-12`, the project's own passing example (`RFC 049`): all
/// three backends named, no scope declaration needed.
#[test]
fn backend_omissions_passes_backup_md_s_own_first_paragraph() {
    let backends = vec![
        "SQLite".to_string(),
        "PostgreSQL".to_string(),
        "MariaDB".to_string(),
    ];
    let doc = "\
peisear backs up however your database is stored. On SQLite, a file
copy; on PostgreSQL, pg_dump; on MariaDB, mysqldump.
";
    let docs = vec![("docs/operations/backup.md".to_string(), doc.to_string())];
    let v = backend_omissions(&backends, &docs);
    assert!(v.is_empty(), "got {v:?}");
}

/// `upgrade-runbook.md` before `AUD-002`'s correction, planted
/// verbatim as the handoff's own failing example: SQLite named, the
/// other two never mentioned, no scope declaration.
#[test]
fn backend_omissions_catches_the_pre_aud_002_upgrade_runbook_shape() {
    let backends = vec![
        "SQLite".to_string(),
        "PostgreSQL".to_string(),
        "MariaDB".to_string(),
    ];
    let doc = "\
Stop the service, copy the SQLite database file, apply the new
binary, run sqlite3 .dump if you need a sanity check, then restart.
";
    let docs = vec![(
        "docs/operations/upgrade-runbook.md".to_string(),
        doc.to_string(),
    )];
    let v = backend_omissions(&backends, &docs);
    assert_eq!(v.len(), 1, "got {v:?}");
    assert!(v[0].contains("upgrade-runbook.md"));
    assert!(v[0].contains("SQLite"));
}

/// A page scoped to one backend by the fixed declaration passes even
/// though it names only that one.
#[test]
fn backend_omissions_passes_a_validly_scoped_page() {
    let backends = vec![
        "SQLite".to_string(),
        "PostgreSQL".to_string(),
        "MariaDB".to_string(),
    ];
    let doc = "\
**Backend scope**: this page covers the SQLite backend only.

Everything below assumes a single SQLite file.
";
    let docs = vec![("docs/operations/scoped.md".to_string(), doc.to_string())];
    let v = backend_omissions(&backends, &docs);
    assert!(v.is_empty(), "got {v:?}");
}

/// Planted failure, criterion 3's second half: the scope declaration
/// is removed from an otherwise-identical page that still names only
/// one backend -- must fail now that nothing excuses the omission.
#[test]
fn backend_omissions_catches_a_single_backend_page_once_its_scope_declaration_is_removed() {
    let backends = vec![
        "SQLite".to_string(),
        "PostgreSQL".to_string(),
        "MariaDB".to_string(),
    ];
    let doc = "Everything below assumes a single SQLite file.\n";
    let docs = vec![("docs/operations/scoped.md".to_string(), doc.to_string())];
    let v = backend_omissions(&backends, &docs);
    assert_eq!(v.len(), 1, "got {v:?}");
    assert!(v[0].contains("scoped.md"));
}

#[test]
fn backend_omissions_catches_a_scope_declaration_naming_an_unknown_backend() {
    let backends = vec!["SQLite".to_string(), "PostgreSQL".to_string()];
    let doc = "\
**Backend scope**: this page covers the DB2 backend only.

SQLite notes here.
";
    let docs = vec![("docs/operations/weird.md".to_string(), doc.to_string())];
    let v = backend_omissions(&backends, &docs);
    assert_eq!(v.len(), 1, "got {v:?}");
    assert!(v[0].contains("DB2"));
}

/// A page naming none of the known backends is outside the
/// population and produces nothing (`RFC 049` Decision 1: "states
/// nothing backend-specific and has nothing to scope").
#[test]
fn backend_omissions_is_silent_on_a_page_naming_no_backend() {
    let backends = vec!["SQLite".to_string(), "PostgreSQL".to_string()];
    let docs = vec![(
        "docs/guides/hydration-upgrade.md".to_string(),
        "Nothing about databases here.".to_string(),
    )];
    let v = backend_omissions(&backends, &docs);
    assert!(v.is_empty(), "got {v:?}");
}

#[test]
fn in_rule_11_scope_excludes_history_src_and_the_specification_documents() {
    assert!(in_rule_11_scope("docs/operations/scaling.md"));
    assert!(!in_rule_11_scope(
        "docs/specification/history/0.50.0.md"
    ));
    assert!(!in_rule_11_scope("docs/src/assets/logo.png"));
    assert!(!in_rule_11_scope("docs/specification/requirements.md"));
    assert!(!in_rule_11_scope(
        "docs/specification/external-design.md"
    ));
    assert!(!in_rule_11_scope("README.md"));
    assert!(!in_rule_11_scope("rfcs/accepted/049-the-other-direction.md"));
}

/// The population itself, asserted rather than assumed (`RFC 049`'s
/// own acceptance criterion, same shape as rule 8's
/// `examined {n} distinct variable names`): non-empty, and `backup.md`
/// -- the project's own passing example -- is a member.
#[test]
fn rule_11_population_is_non_empty_and_includes_backup_md() {
    let requirements_md =
        fs::read_to_string(repo_root().join("docs/specification/requirements.md"))
            .expect("read requirements.md");
    let backends = rule_11_known_backends(&requirements_md);
    assert!(
        !backends.is_empty(),
        "rule 11 found no Implemented backend in the register"
    );
    let docs = rule_11_scope_files();
    assert!(
        !docs.is_empty(),
        "rule 11's scope walk found no page under docs/"
    );
    let population: Vec<&String> = docs
        .iter()
        .filter(|(_, text)| !rule_11_backends_named(&backends, text).is_empty())
        .map(|(path, _)| path)
        .collect();
    assert!(
        !population.is_empty(),
        "rule 11's population is empty against the live tree"
    );
    assert!(
        population
            .iter()
            .any(|p| p.as_str() == "docs/operations/backup.md"),
        "backup.md should be in rule 11's population, got {population:?}"
    );
}

/// Live, not `#[ignore]`d. `RFC 049`'s own measurement found 10
/// failures in a 19-page population at the time series `090` opened;
/// rounds 1 and 2 correct every one -- no exclusion here beyond
/// [`in_rule_11_scope`]'s own named three. Finding an exception needed
/// to keep this test green is this series' own warning sign
/// (`DOCS-005`: "the risk is not a red run; it is the exception that
/// gets added to clear one"), so none is added; see `AUD-009`'s report
/// for the one residual this test found on arrival and the fix landed
/// for it in the same commit.
#[test]
fn no_in_scope_page_omits_a_backend_the_register_says_is_implemented() {
    let requirements_md =
        fs::read_to_string(repo_root().join("docs/specification/requirements.md"))
            .expect("read requirements.md");
    let backends = rule_11_known_backends(&requirements_md);
    let docs = rule_11_scope_files();
    let v = backend_omissions(&backends, &docs);
    assert!(v.is_empty(), "rule 11 violations:\n{}", v.join("\n"));
}

// ---------- rule 12: the index against the tree (`RFC 049`) ----------

#[test]
fn relative_md_links_skips_absolute_urls_and_strips_anchors() {
    let text = "\
See [Install](getting-started/install.md) and
[CHANGELOG](https://github.com/nabbisen/peisear/blob/main/CHANGELOG.md)
and [a section](operations/backup.md#reclaim-disk).
";
    assert_eq!(
        relative_md_links(text),
        vec![
            "getting-started/install.md".to_string(),
            "operations/backup.md".to_string(),
        ]
    );
}

#[test]
fn in_rule_12_scope_excludes_its_six_named_exclusions() {
    assert!(in_rule_12_scope("docs/operations/scaling.md"));
    assert!(!in_rule_12_scope("docs/README.md"));
    assert!(!in_rule_12_scope("docs/SUMMARY.md"));
    assert!(!in_rule_12_scope("docs/architecture/README.md"));
    assert!(!in_rule_12_scope("docs/getting-started/README.md"));
    assert!(!in_rule_12_scope("docs/guides/README.md"));
    assert!(!in_rule_12_scope("docs/operations/README.md"));
    assert!(!in_rule_12_scope("docs/security/README.md"));
    assert!(!in_rule_12_scope("docs/specification/README.md"));
    assert!(!in_rule_12_scope("docs/src/assets/logo.png"));
    assert!(!in_rule_12_scope(
        "docs/specification/history/0.50.0.md"
    ));
}

/// Criterion 3, plant 1: a page exists under `docs/` that
/// `docs/README.md` never links.
#[test]
fn index_omissions_catches_an_unlinked_page_added_under_docs() {
    let docs_readme = "- [Install](getting-started/install.md)\n";
    let population = vec![
        "docs/getting-started/install.md".to_string(),
        "docs/operations/new-page.md".to_string(),
    ];
    let v = index_omissions(docs_readme, &population);
    assert_eq!(v.len(), 1, "got {v:?}");
    assert!(v[0].contains("docs/operations/new-page.md"));
}

/// Criterion 3, plant 2: a link is removed from `docs/README.md`,
/// leaving a page on disk with nothing pointing at it.
#[test]
fn index_omissions_catches_a_link_removed_from_docs_readme() {
    let docs_readme = "- [Install](getting-started/install.md)\n";
    let population = vec![
        "docs/getting-started/install.md".to_string(),
        "docs/operations/backup.md".to_string(),
    ];
    let before = index_omissions(
        "- [Install](getting-started/install.md)\n- [Backup](operations/backup.md)\n",
        &population,
    );
    assert!(before.is_empty(), "got {before:?}");
    let after = index_omissions(docs_readme, &population);
    assert_eq!(after.len(), 1, "got {after:?}");
    assert!(after[0].contains("docs/operations/backup.md"));
}

#[test]
fn index_omissions_passes_when_every_population_page_is_linked() {
    let docs_readme = "- [Install](getting-started/install.md)\n- [Backup](operations/backup.md)\n";
    let population = vec![
        "docs/getting-started/install.md".to_string(),
        "docs/operations/backup.md".to_string(),
    ];
    let v = index_omissions(docs_readme, &population);
    assert!(v.is_empty(), "got {v:?}");
}

#[test]
fn index_dead_links_catches_a_link_to_a_page_that_does_not_exist() {
    let root = repo_root();
    let docs_readme = "- [Install](getting-started/install.md)\n- [Ghost](operations/ghost.md)\n";
    let v = index_dead_links(&root, docs_readme);
    assert_eq!(v.len(), 1, "got {v:?}");
    assert!(v[0].contains("docs/operations/ghost.md"));
}

#[test]
fn index_dead_links_passes_when_every_link_resolves() {
    let root = repo_root();
    let docs_readme = "- [Install](getting-started/install.md)\n- [Backup](operations/backup.md)\n";
    let v = index_dead_links(&root, docs_readme);
    assert!(v.is_empty(), "got {v:?}");
}

/// The population itself, asserted rather than assumed (criterion 5),
/// mirroring rule 8's and rule 11's own population tests: non-empty,
/// and a page from each section is a member.
#[test]
fn rule_12_population_is_non_empty_and_includes_a_page_from_each_section() {
    let population = rule_12_scope_files();
    assert!(
        !population.is_empty(),
        "rule 12's scope walk found no page under docs/"
    );
    for expect in [
        "docs/getting-started/install.md",
        "docs/architecture/overview.md",
        "docs/operations/backup.md",
        "docs/security/hardening.md",
        "docs/specification/requirements.md",
        "docs/development/migrations.md",
    ] {
        assert!(
            population.iter().any(|p| p == expect),
            "expected {expect} in rule 12's population, got {population:?}"
        );
    }
}

/// Live, not `#[ignore]`d.
#[test]
fn the_index_names_every_page_and_every_page_it_names_exists() {
    let root = repo_root();
    let docs_readme =
        fs::read_to_string(root.join("docs/README.md")).expect("read docs/README.md");
    let population = rule_12_scope_files();
    let mut v = index_omissions(&docs_readme, &population);
    v.extend(index_dead_links(&root, &docs_readme));
    assert!(v.is_empty(), "rule 12 violations:\n{}", v.join("\n"));
}
