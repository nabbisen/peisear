//! A scan for what a scan can check (`DOCS-005`).
//!
//! `REQ-003` bounds this module: no rule here tries to judge prose, because
//! none that were tried reached the bar. What *is* mechanisable is "does the
//! number in this document match the number in that file," and that is the
//! whole design -- rules 1-10 each compare one document against a source
//! of truth read at runtime; rules 11 and 12 (`RFC 049`) run the opposite
//! direction, tree to document, catching what the first ten cannot see by
//! construction: an omission, rather than a wrong claim:
//!
//! 1. The crate set a document names, against `crates/*/` -- all three
//!    documents that enumerate the crate set (`README.md`,
//!    `workspace-layout.md`, `crate-boundaries.md`), as this rule always
//!    intended. **Rule 1b**, since `DOC-004`: the crate set's own
//!    *count*, in the four fixed phrase shapes the documents use for it
//!    -- `docs/README.md` included, which rule 1 itself still does not
//!    read (it has no crate to be missing; it only ever claims a count).
//! 2. MSRV claims, against `Cargo.toml`'s `rust-version` --
//!    `build-from-source.md` (`installation.md` until `FIV-004` split
//!    it from the Install page the MSRV sentence has nothing to do
//!    with) and, since `DOC-004`, `.github/CONTRIBUTING.md`, which
//!    cites it but carried its own copy of the number and had drifted
//!    independently.
//! 3. `deployment.md`'s *What to ship* manifest against `static/`'s actual
//!    contents, exhaustively in both directions: nothing the manifest
//!    lists is missing from `static/`, and nothing in `static/` is
//!    missing from the manifest.
//! 4. Documented environment-variable defaults, against `config.rs`'s
//!    `unwrap_or_else`/`unwrap_or` fallbacks.
//! 5. No document under `docs/`, no RFC, and no published doc comment
//!    cites the private area -- not only its gitignored path spelled out,
//!    but a citation written as the bare review-file name (`` `QA-002-
//!    review.md` §3 ``), the form this project actually uses and the one
//!    the original rule never saw (`GRD-003`) -- four named exceptions.
//!    Its population (hundreds of files under `docs/`, `rfcs/`, and
//!    `crates/*/src/`) is too large for this module's [`Input`] to hold
//!    cheaply the way rules 1-4's few fixed documents can, so its
//!    functions and tests sit apart from the other four, at the end of
//!    this file.
//! 6. `README.md`'s absolute `.../raw/main/<path>` image URLs, against
//!    the path actually existing in the tree.
//! 7. `.env.example`'s own uncommented `KEY=value` lines (`DIA-003`,
//!    0.54.0), against each key's own source -- `config.rs` for most,
//!    `main.rs`'s `tracing_subscriber::EnvFilter` fallback for
//!    `RUST_LOG`, `peisear-notify`'s `SmtpConfig` for `SMTP_PORT`. No
//!    tool here may read `.env*` directly; this rule's own test for
//!    the real file is the only reader it has, and the live assertion
//!    is deliberately plain -- see [`env_example_entries`]'s own doc
//!    comment for why a key with no fixed default (`JWT_SECRET`) is
//!    not the same case as one this rule simply does not recognise.
//! 8. `RFC 022` §3's rule (`CFG-003`): a documented environment
//!    variable whose own source discards a present-but-unusable value
//!    and falls back silently must say so, rather than reading as if
//!    every value were accepted.
//! 9. `README.md`'s Quick Start commands, against `install.md`'s own
//!    (`QS-002`) -- the same install path told two ways must agree.
//! 10. No document denies a backend's support while `requirements.md`'s
//!     governing status for that backend's `NFR-AREA-NNN — Persistent
//!     state on the <Backend> backend` entry reads `Implemented`
//!     (`SUP-005`), unless the denial names a past release. Iterates
//!     over whatever backends the register names, rather than a
//!     hard-coded list, so a future entry is covered automatically.
//! 11. The opposite of rule 10 (`RFC 049`): a page that names *any*
//!     backend the register calls `Implemented` must name *every* such
//!     backend, or declare the one it is scoped to in a fixed line.
//!     Same register, same backend iteration, opposite direction.
//! 12. Every `.md` page under `docs/`, excluding this rule's own named
//!     exclusions, is linked from `docs/README.md`; and every page
//!     `docs/README.md` links exists (`RFC 049`) -- rule 3's existing
//!     shape, aimed at a second pair, anchored on the filesystem rather
//!     than on `SUMMARY.md`.
//!
//! Rules 5, 10, 11 and 12 share one shape: each reads a population too
//! large for this module's [`Input`] to hold the way rules 1-4's few
//! fixed documents can, so each sits apart with its own functions and
//! its own live test, rather than inside [`violations`].
//!
//! **Rules 1 and 3 were not always this wide.** `DOCS-005` landed both as
//! half-rules, deliberately: `README.md`'s crate count and the manifest's
//! one already-true direction, with the other half asserted only in a
//! named test that documented the gap rather than landing the suite red
//! -- the trap `TT-007`'s own ordering note warns about, hitting a rule
//! against a tree a *later* handoff is what fixes. `DOC-001` (`0.51.0`)
//! is that later handoff: once `docs/architecture/` named `peisear-i18n`
//! and `deployment.md` named all eight files in `static/`, both halves
//! became assertable, the two gap-documenting tests were deleted, and
//! the rules above are what they always intended to be.
//!
//! **Rule 1b exists because rule 1 checks presence, never cardinality**
//! (`DOC-001`'s own review, finding F-3). `DOC-004` measured the claims
//! instead of assuming one rule would cover them: three documents, four
//! claims, two different denominators (the full crate set, and the
//! implementation crates alone, facade excluded) -- and `crate-boundaries.md`
//! also says "five of the six", "four of the other five" and "existing
//! five", subset counts a rule keyed on *any* number word near "crate"
//! would flag as violations. So rule 1b matches the four fixed phrase
//! shapes the real claims use, the same way rule 2 matches `**X.Y or
//! later**` rather than any number near "rust" -- declining the generic
//! version rather than shipping a rule with an exception list longer
//! than itself.
//!
//! **Rule 5 was not always this narrow.** It started as "no *committed*
//! file cites the path," which could never pass -- that version banned
//! `docs/specification/README.md`'s own sentence defining what
//! `.git-exclude/` is, and it banned every implementation handoff, which
//! is an execution record, not documentation. `DOC-002` (`RFC 019`,
//! `0.51.0`) found the rule the defect was actually about and this is
//! it: three documentation surfaces, four named exceptions, no `git`
//! shell-out, enforced rather than reported.
//!
//! **Rule 4's own bound**: the security error this rule is named for
//! (`hardening.md` once claimed `127.0.0.1:3000` was the default bind) was
//! a *prose* claim, not a table cell -- `docs/getting-started/
//! configuration.md`'s structured table is what this rule checks, because
//! a table cell is a number-to-number comparison and a sentence like "the
//! default-safe choice" is exactly the prose judgement `REQ-003` already
//! found unmechanisable. A regex keyed on the word "default" near a
//! `BIND_ADDR=` literal was tried and rejected here for the same reason
//! `REQ-003`'s own four candidates were: `hardening.md`'s current text
//! *quotes* the old wrong sentence in its own correction note, and a rule
//! that cannot tell a live claim from a quoted-for-correction one would
//! flag the fix itself. `hardening.md`'s prose stays pass 5's territory.

use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// ---------- rule 1: the crate set ----------

fn crate_dirs() -> Vec<String> {
    let mut out = Vec::new();
    for e in fs::read_dir(repo_root().join("crates"))
        .expect("crates/ exists")
        .flatten()
    {
        if e.path().is_dir() {
            out.push(e.file_name().to_string_lossy().to_string());
        }
    }
    out.sort();
    out
}

/// `peisear-i18n` -> `i18n`; `peisear` (the facade) -> `peisear`.
fn short_crate_name(dir: &str) -> &str {
    dir.strip_prefix("peisear-").unwrap_or(dir)
}

/// True if `doc` names `dir`, in either convention this project actually
/// uses: the full crate name as a plain substring (the architecture docs'
/// style, inside an ASCII tree or a backtick span), or the short name in
/// its own backtick span (`README.md`'s friendlier style).
fn mentions_crate(doc: &str, dir: &str) -> bool {
    doc.contains(dir) || doc.contains(&format!("`{}`", short_crate_name(dir)))
}

// ---------- rule 1b: the crate set's own cardinality (`DOC-004`) ----------
//
// Rule 1 asks "is each crate named"; it never asked "does the document's
// own claimed *count* match." `crate-boundaries.md` also says "five of
// the six", "four of the other five" and "existing five" -- subset
// counts, not claims about the crate set's own size -- so this does not
// match any number word near the word "crate": it matches the four
// fixed phrase shapes the documents actually use for the claim this
// rule is about, the same way rule 2 matches `**X.Y or later**` rather
// than any number near "rust".

/// A cardinal-number word, "one" through "ten" -- this workspace's crate
/// count is nowhere near needing more.
fn word_to_number(word: &str) -> Option<usize> {
    Some(match word {
        "one" => 1,
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "five" => 5,
        "six" => 6,
        "seven" => 7,
        "eight" => 8,
        "nine" => 9,
        "ten" => 10,
        _ => return None,
    })
}

/// The number word immediately before `marker` in `text`.
fn number_before(text: &str, marker: &str) -> Option<usize> {
    let idx = text.find(marker)?;
    let word = text[..idx].trim_end().rsplit(char::is_whitespace).next()?;
    word_to_number(word)
}

/// `workspace-layout.md`: "peisear is a Cargo workspace containing
/// {N} published crates".
fn published_crate_count(workspace_layout: &str) -> Option<usize> {
    number_before(workspace_layout, " published crates")
}

/// `docs/README.md`'s index line: "why there are {N} crates and what
/// belongs in each".
fn readme_index_crate_count(docs_readme: &str) -> Option<usize> {
    number_before(docs_readme, " crates and what belongs in each")
}

/// `crate-boundaries.md`'s intro: "peisear is split into {N}
/// implementation crates plus a thin facade".
fn implementation_crate_count_intro(crate_boundaries: &str) -> Option<usize> {
    number_before(
        crate_boundaries,
        " implementation crates plus a thin facade",
    )
}

/// `crate-boundaries.md`'s own "## The {N} implementation crates"
/// heading -- matched as a whole line, not a substring, so the subset
/// sentence at `crate-boundaries.md:115` ("five of the **six**
/// implementation crates") can never be mistaken for it: that line is
/// prose, not a `##` heading.
fn implementation_crate_count_heading(crate_boundaries: &str) -> Option<usize> {
    crate_boundaries.lines().find_map(|l| {
        let rest = l.strip_prefix("## The ")?;
        word_to_number(rest.strip_suffix(" implementation crates")?)
    })
}

// ---------- rule 2: the MSRV ----------

fn rust_version_major_minor(cargo_toml: &str) -> String {
    let after = &cargo_toml[cargo_toml
        .find("[workspace.package]")
        .expect("[workspace.package]")..];
    let line = after
        .lines()
        .find(|l| l.trim_start().starts_with("rust-version"))
        .expect("rust-version line");
    let full = line.split('"').nth(1).expect("quoted rust-version");
    let mut parts = full.split('.');
    format!(
        "{}.{}",
        parts.next().unwrap_or(""),
        parts.next().unwrap_or("")
    )
}

/// The `X.Y` out of a `**X.Y or later**` sentence.
fn bold_or_later(installation: &str) -> Option<String> {
    let marker = " or later**";
    let idx = installation.find(marker)?;
    let before = &installation[..idx];
    let start = before.rfind("**")? + 2;
    Some(before[start..].trim().to_string())
}

/// The `X.Y` out of a `# <tool> X.Y.x` Verify-block comment line.
fn verify_block_version(installation: &str, tool: &str) -> Option<String> {
    let marker = format!("# {tool} ");
    let idx = installation.find(&marker)?;
    let rest = &installation[idx + marker.len()..];
    let end = rest.find(".x")?;
    Some(rest[..end].to_string())
}

// ---------- rule 3: the deployment manifest vs static/ ----------

fn static_files() -> Vec<String> {
    let mut out = Vec::new();
    for e in fs::read_dir(
        repo_root()
            .join("crates")
            .join("peisear-web")
            .join("static"),
    )
    .expect("crates/peisear-web/static/ exists")
    .flatten()
    {
        if e.path().is_file() {
            out.push(e.file_name().to_string_lossy().to_string());
        }
    }
    out.sort();
    out
}

/// The filenames nested under `static/` in `deployment.md`'s *What to
/// ship* tree -- the lines indented a level deeper than `static/` itself.
fn manifest_static_files(deployment: &str) -> Vec<String> {
    let Some(after) = deployment.find("## What to ship").map(|i| &deployment[i..]) else {
        return Vec::new();
    };
    let Some(start) = after.find("```") else {
        return Vec::new();
    };
    let rest = &after[start + 3..];
    let Some(end) = rest.find("```") else {
        return Vec::new();
    };
    let block = &rest[..end];
    let mut out = Vec::new();
    for line in block.lines() {
        if !line.starts_with("    ") {
            continue;
        }
        let trimmed = line.trim_start();
        let Some(ns) = trimmed.find(|c: char| c.is_ascii_alphanumeric()) else {
            continue;
        };
        let tail = &trimmed[ns..];
        let name = tail
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches('/');
        if !name.is_empty() {
            out.push(name.to_string());
        }
    }
    out
}

// ---------- rule 4: documented defaults vs config.rs ----------

/// The literal string inside `env::var("<var>").unwrap_or_else(|_| "...".to_string())`.
/// Scoped to a short window after the marker so a multi-line closure whose
/// first string literal is something else (`JWT_SECRET`'s warning text, not
/// its fallback value) is deliberately not matched -- callers must not rely
/// on this for a variable whose closure body isn't `"literal".to_string()`.
fn literal_string_default(config_rs: &str, var: &str) -> Option<String> {
    let marker = format!("env::var(\"{var}\")");
    let idx = config_rs.find(&marker)?;
    let rest = &config_rs[idx + marker.len()..];
    let window = &rest[..rest.len().min(120)];
    let start = window.find('"')? + 1;
    let after_start = &window[start..];
    let end = after_start.find('"')?;
    Some(after_start[..end].to_string())
}

/// `COOKIE_SECURE`'s own absence-case default, inside
/// `resolve_cookie_secure`'s `None` arm.
///
/// **Moved here by `CFG-001` (`RFC 022`).** Before that round this
/// anchored on `env::var("<var>")....unwrap_or(<bool>)` directly at
/// the call site in `Config::from_env` -- the same shape
/// [`literal_string_default`] still uses for `DATABASE_URL`/
/// `BIND_ADDR`, which never gained a refusal path. `COOKIE_SECURE`
/// did: a value the operator supplied and the type cannot use now
/// refuses (`ConfigError::InvalidCookieSecure`) rather than becoming
/// `false`, so the default and the refusal needed two sites, and
/// `.unwrap_or(false)` no longer exists anywhere near the `env::var`
/// call. Anchoring on the resolver function's own name, rather than
/// on `env::var`, is the same move [`rust_log_default`] already made
/// for the same reason.
fn literal_bool_default(config_rs: &str, resolver_fn_name: &str) -> Option<bool> {
    let marker = format!("fn {resolver_fn_name}(");
    let idx = config_rs.find(&marker)?;
    let rest = &config_rs[idx + marker.len()..];
    let window = &rest[..rest.len().min(300)];
    if window.contains("None => Ok(true)") {
        Some(true)
    } else if window.contains("None => Ok(false)") {
        Some(false)
    } else {
        None
    }
}

// ---------- rule 7: .env.example vs each key's own default ----------

/// `RUST_LOG`'s literal fallback in `main.rs` -- a different shape from
/// [`literal_string_default`]'s `env::var("X").unwrap_or_else(...)`.
///
/// **Moved by `CFG-001` (`RFC 022`), same reason as
/// [`literal_bool_default`]'s own move.** Before that round this
/// anchored on `tracing_subscriber::EnvFilter::try_from_default_env()`
/// directly, since that call read `RUST_LOG` and fell back in one
/// place with no `env::var("RUST_LOG")` to anchor on at all.
/// `try_from_default_env()` no longer appears in `main.rs`: a value
/// the operator set that `EnvFilter` cannot parse now refuses
/// (naming `RUST_LOG`) rather than being silently discarded, so the
/// read moved into `resolve_env_filter` and the refusal plus the
/// absence-case default moved into `build_env_filter`, which is the
/// one that still holds a literal default to anchor on.
fn rust_log_default(main_rs: &str) -> Option<String> {
    let marker = "fn build_env_filter(";
    let idx = main_rs.find(marker)?;
    let rest = &main_rs[idx + marker.len()..];
    let window = &rest[..rest.len().min(200)];
    let start = window.find('"')? + 1;
    let after_start = &window[start..];
    let end = after_start.find('"')?;
    Some(after_start[..end].to_string())
}

/// `SMTP_PORT`'s own absence-case default, inside
/// `resolve_smtp_port`'s `None` arm -- a numeric literal, not a
/// quoted string, so [`literal_string_default`] does not fit this
/// one either.
///
/// **Moved by `CFG-002` (`RFC 022`), same reason as
/// [`literal_bool_default`]'s own move (`CFG-001`).** Before that
/// round this anchored on `env::var("SMTP_PORT")....unwrap_or(465)`
/// directly at the call site in `SmtpConfig::from_env`: a present
/// value that fails to parse now refuses
/// (`SmtpConfigError::InvalidPort`) rather than becoming `465`, so
/// the default and the refusal needed two sites and `.unwrap_or(`
/// no longer sits near the `env::var` call. **Confirmed red before
/// being fixed**: this function returning `None` against the real
/// tree made `the_helpers_do_what_the_rules_assume`'s own real-source
/// guard fail loudly (`§10.36` instance 6's remedy firing, not a
/// vacuous pass) before this anchor was re-pointed.
fn smtp_port_default(notify_config_rs: &str) -> Option<u16> {
    let marker = "fn resolve_smtp_port(";
    let idx = notify_config_rs.find(marker)?;
    let rest = &notify_config_rs[idx + marker.len()..];
    let window = &rest[..rest.len().min(200)];
    let marker2 = "None => Ok(";
    let idx2 = window.find(marker2)?;
    let after = &window[idx2 + marker2.len()..];
    let end = after.find(')')?;
    after[..end].trim().parse().ok()
}

/// Every uncommented `KEY=value` line in `text` -- `.env.example`'s own
/// shape, and the only one this rule anticipates (`DIA-003` §3): a
/// `#`-prefixed line, after trimming, is documentation and out of
/// scope; everything else is read as `key=value` with no quoting, no
/// multi-line values, and no interpolation, because none of those
/// exist in this file today and this is not a general `.env` parser.
///
/// **Why `JWT_SECRET` is not simply "unknown" or "no default to
/// check."** Every other key either has a literal default this rule
/// can compare against, or has no default *by design* (`SMTP_HOST`
/// and its required siblings have none at all; `SMTP_TLS_MODE`
/// derives from `SMTP_PORT` rather than naming one) -- for those, an
/// uncommented value is not overriding anything, so there is nothing
/// for this rule to compare and it passes. `JWT_SECRET` is neither: it
/// has no literal default either, but its *correct* state when unset
/// is "generate one," and that is exactly the behaviour an uncommented
/// value silently replaces. The violation is not a mismatched value --
/// it is the line being uncommented at all, which is what the original
/// defect (`§10.40`, 0.53.0) actually was.
fn env_example_entries(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        out.push((key.trim().to_string(), value.trim().to_string()));
    }
    out
}

// ---------- rule 6: README.md's absolute image URLs ----------

const RAW_URL_PREFIX: &str = "https://github.com/nabbisen/peisear/raw/main/";

/// Every path named by a `.../raw/main/<path>` URL in `text`, in the
/// order they appear. Mechanical text splitting, same shape as rule 3's
/// manifest parse -- no network call, ever (`DOCS-008` §7's own
/// condition: "if rule 6 cannot be written without a network call, then
/// it is not rule 6 and should not be built"; it doesn't need one, since
/// the question is only "does this path exist in the tree", not "does
/// the URL resolve").
fn raw_url_paths(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(idx) = rest.find(RAW_URL_PREFIX) {
        let after = &rest[idx + RAW_URL_PREFIX.len()..];
        let end = after
            .find(|c: char| c == ')' || c == '"' || c == '\'' || c.is_whitespace())
            .unwrap_or(after.len());
        out.push(after[..end].to_string());
        rest = &after[end..];
    }
    out
}

/// The *Default* cell of `configuration.md`'s reference table row for `var`.
fn table_default(configuration: &str, var: &str) -> Option<String> {
    let marker = format!("`{var}`");
    let line = configuration
        .lines()
        .find(|l| l.trim_start().starts_with('|') && l.contains(&marker))?;
    let cells: Vec<&str> = line.split('|').collect();
    let cell = cells.get(2)?.trim();
    Some(cell.trim_matches('`').to_string())
}

// ---------- rule 8: RFC 022 §3's rule, enforced (`CFG-003`) ----------

/// Every literal `env::var("NAME")` call site, by its own variable
/// name, in the order found. **The rule's own population** (`§3`): if
/// this finds fewer or more occurrences than `EXPECTED_ENV_VAR_
/// LITERAL_SITES`/`KNOWN_ENV_VAR_NAMES` expect, that is reported in
/// [`violations`] rather than silently accepted, so a call site this
/// predicate loses the ability to see shows up as a changed count,
/// not as quiet.
fn env_var_literal_names(source: &str) -> Vec<String> {
    let marker = "env::var(\"";
    let mut out = Vec::new();
    let mut search_from = 0;
    while let Some(rel_idx) = source[search_from..].find(marker) {
        let idx = search_from + rel_idx;
        let name_start = idx + marker.len();
        let Some(end_rel) = source[name_start..].find('"') else {
            break;
        };
        out.push(source[name_start..name_start + end_rel].to_string());
        search_from = name_start + end_rel;
    }
    out
}

/// The twelve of `RFC 022`'s thirteen operator-facing variables that
/// a literal `env::var("NAME")` call in `config.rs`/`main.rs`/
/// `peisear-notify`'s `config.rs` actually names. **`RUST_LOG` is the
/// deliberate thirteenth, absent from this list** -- see
/// `silent_default_violations`'s own doc comment for why it cannot
/// be, and why that is a named gap rather than an oversight.
const KNOWN_ENV_VAR_NAMES: &[&str] = &[
    "DATABASE_URL",
    "JWT_SECRET",
    "BIND_ADDR",
    "COOKIE_SECURE",
    "PEISEAR_SETUP",
    "SMTP_HOST",
    "SMTP_USER",
    "SMTP_PASSWORD",
    "SMTP_FROM_ADDRESS",
    "SMTP_PORT",
    "SMTP_TLS_MODE",
    "SMTP_FROM_NAME",
];

/// The total literal `env::var("NAME")` call sites across the three
/// files rule 8 reads, today -- four in `config.rs` (`DATABASE_URL`,
/// `JWT_SECRET`, `BIND_ADDR`, `COOKIE_SECURE`), five in `main.rs`
/// (the same four as presence checks, plus `PEISEAR_SETUP`), seven in
/// `peisear-notify`'s `config.rs` (all `SMTP_*` but the two that are
/// never read via a literal at all, `SMTP_PORT`/`SMTP_TLS_MODE`'s own
/// *resolvers* are called with already-looked-up values -- the literal
/// reads are the seven arguments `from_env` passes to `from_values`).
const EXPECTED_ENV_VAR_LITERAL_SITES: usize = 16;

/// The discard-then-fallback window for one `env::var("…")` call,
/// starting at `idx` (the byte offset of its own `e`). **Bounded by
/// the next `;`, the next `,` at the same parenthesis depth the scan
/// started at, or an unmatched `)` that closes something opened
/// *before* `idx` -- whichever comes first** (`CFG-003` round 2).
///
/// **Not the current line.** Round 1 bounded this by the next `\n`,
/// which fixed its own false-positive bug (`from_values`'s own
/// argument lines leaking into one another) but, found by the
/// review planting the real `§10.51` defect verbatim rather than a
/// one-line reconstruction, left it blind to the shape every
/// historical defect actually had: a method chain wrapped across
/// several lines, with `.unwrap_or(` three lines below `env::var(`.
/// A same-depth-comma bound reaches across those lines (a wrapped
/// chain has no comma at its own depth before its own fallback)
/// while still closing before `peisear-notify`'s own `from_values(a,
/// b, c, …)` lets one argument's fallback leak onto its neighbours --
/// each argument's own window ends at the comma separating it from
/// the next, which sits at depth 0 relative to where that argument's
/// own scan began.
///
/// Depth is tracked only for `(`/`)`; it does not parse string
/// literals, so a `(`, `)`, or `,` *inside* a string would mislead it.
/// Verified rather than assumed: none of the three files this rule
/// reads contains one in any text near an `env::var` call today, and
/// this comment is where a future reader checks that again rather
/// than where it is silently still true.
fn silent_default_window(source: &str, idx: usize) -> &str {
    let rest = &source[idx..];
    let mut depth: i32 = 0;
    let mut end = rest.len();
    for (i, ch) in rest.char_indices() {
        if i >= 500 {
            end = i;
            break;
        }
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    end = i;
                    break;
                }
            }
            ',' | ';' if depth == 0 => {
                end = i;
                break;
            }
            _ => {}
        }
    }
    &rest[..end]
}

/// `RFC 022` §3's rule, enforced: a value the operator supplied and
/// the product cannot use must refuse, not silently default. The
/// shape this recognises -- `env::var("VAR")`, somewhere in
/// [`silent_default_window`]'s own reach a combinator that can
/// discard a present-but-unusable value (`.ok()`, `.map(`,
/// `.and_then(`), and *later in that same window* an unconditional
/// fallback (`.unwrap_or(` or `.unwrap_or_else(`) -- is exactly what
/// `COOKIE_SECURE`'s, `SMTP_PORT`'s and `SMTP_TLS_MODE`'s own
/// pre-`CFG-001`/`CFG-002` code looked like, in the actual multi-line
/// layout each one had, and exactly what their fixes replaced with a
/// `Result`-returning resolver that this shape cannot match (`.ok()`
/// or `.map(`/`.and_then(` may still appear at the call site, feeding
/// the looked-up value to the resolver, but no `.unwrap_or(` sits
/// anywhere near it any more).
///
/// **The census (`§3`, [`env_var_literal_names`]) is the guarantee
/// here; this predicate is the convenience, not the other way round**
/// (`CFG-003` round 2's own correction of round 1's doc comment,
/// which had this backwards) -- an in-place edit that keeps the
/// literal `env::var` site count unchanged is seen *only* by this
/// predicate. The census cannot see it at all, because nothing about
/// *how many* call sites exist changes when one of them is rewritten
/// in place, which is exactly what a reintroduction of `§10.51`'s own
/// defect looks like. So this predicate carries the whole of the
/// protection in precisely the case a regression would take, and
/// round 1's own claim that the census was a backstop for what this
/// predicate missed had the two roles reversed.
///
/// **What this still cannot see, named rather than left for a future
/// reader to assume covered**: `RUST_LOG`'s own shape before
/// `CFG-001` -- `tracing_subscriber::EnvFilter::try_from_default_
/// env()`, a library call that itself conflates absence and
/// parse-failure in its one `Err` variant, with no literal
/// `env::var("RUST_LOG")` anywhere in this codebase to anchor this
/// predicate on at all. A future variable resolved the same way (a
/// wrapping call, no literal `env::var` of its own) is invisible to
/// this shape-check and to `§3`'s own population, which only counts
/// literal `env::var` call sites -- a variable that never writes one
/// defeats both halves of this rule at once, and that is the one
/// residual gap this round's own report names rather than claims
/// closed.
fn silent_default_violations(label: &str, source: &str) -> Vec<String> {
    let discard_markers = [".ok()", ".map(", ".and_then("];
    let fallback_markers = [".unwrap_or(", ".unwrap_or_else("];
    let marker = "env::var(\"";
    let mut out = Vec::new();
    let mut search_from = 0;
    while let Some(rel_idx) = source[search_from..].find(marker) {
        let idx = search_from + rel_idx;
        let name_start = idx + marker.len();
        let Some(name_end_rel) = source[name_start..].find('"') else {
            break;
        };
        let var_name = &source[name_start..name_start + name_end_rel];
        let window = silent_default_window(source, idx);
        let discard_pos = discard_markers.iter().filter_map(|m| window.find(m)).min();
        let fallback_pos = fallback_markers.iter().filter_map(|m| window.find(m)).min();
        if let (Some(d), Some(f)) = (discard_pos, fallback_pos)
            && d < f
        {
            out.push(format!(
                "rule 8: {label}'s {var_name} discards a present-but-unusable value \
                 (.ok()/.map(/.and_then() before falling back unconditionally \
                 (.unwrap_or(/.unwrap_or_else() -- RFC 022 §3 requires a refusal, by name, \
                 for a value that was present and could not be used, not a silent default"
            ));
        }
        search_from = name_start + name_end_rel;
    }
    out
}

// ---------- rule 9: the README's Quick Start agrees with install.md (`QS-002`) ----------

/// Every non-comment, non-blank line inside a ` ```bash ` fenced block in
/// `text`, in the order found. **Not line-exact in the sense of ignoring
/// whitespace variance** -- each line is trimmed, but otherwise compared
/// verbatim, so a command reworded even slightly (a flag added, an
/// argument reordered) is a different line, by design: this rule checks
/// *correspondence*, and a command that no longer matches anything in
/// `install.md` is exactly what it exists to catch, not a false positive
/// to paper over with fuzzier matching.
fn bash_fence_command_lines(text: &str) -> Vec<String> {
    let fence_start = "```bash";
    let mut out = Vec::new();
    let mut search_from = 0;
    while let Some(rel) = text[search_from..].find(fence_start) {
        let after_marker = search_from + rel + fence_start.len();
        let Some(body_start_rel) = text[after_marker..].find('\n') else {
            break;
        };
        let body_start = after_marker + body_start_rel + 1;
        let Some(body_end_rel) = text[body_start..].find("```") else {
            break;
        };
        let body = &text[body_start..body_start + body_end_rel];
        for line in body.lines() {
            let line = line.trim();
            if !line.is_empty() && !line.starts_with('#') {
                out.push(line.to_string());
            }
        }
        search_from = body_start + body_end_rel + 3;
    }
    out
}

/// `README.md`'s `## Quick Start` section, from just after its own
/// heading to the next `## ` heading (or the end of the file). **The
/// anchor this rule depends on**: if `## Quick Start` is renamed, moved,
/// or removed, this returns `None` rather than quietly returning an
/// empty slice, so [`violations`] reports the lookup failing -- `§10.36`
/// instance 6's own class, repeated at every other anchor in this file,
/// applied here from the start rather than found the hard way a fourth
/// time (`CFG-003` round 1 found it the hard way; `QS-002`'s own handoff
/// names that as the mistake not to repeat).
fn quick_start_section(readme: &str) -> Option<&str> {
    let marker = "## Quick Start";
    let start = readme.find(marker)? + marker.len();
    let rest = &readme[start..];
    let end = rest.find("\n## ").map_or(readme.len(), |i| start + i);
    Some(&readme[start..end])
}

/// The number of command lines [`bash_fence_command_lines`] finds in
/// `README.md`'s own Quick Start section today -- three fenced blocks
/// (the prebuilt-binary extract-and-run, `docker run`, `cargo install`
/// plus the second invocation), five command lines in total. **This is
/// the population census (`§3`)**: a restructure that hides a command
/// from this rule (a fence retagged away from `bash`, a block moved
/// outside the section) changes this count rather than silently
/// changing nothing, the same shape as rule 8's own
/// `EXPECTED_ENV_VAR_LITERAL_SITES`.
///
/// **Was 7, through `QS-002`'s own review**: the `git clone`/`cargo
/// run` pair that used to sit at the end of this section, unheaded,
/// moved to its own `## Build from source` heading -- the README's own
/// closing sentence already said `install.md` *"covers all three paths
/// in full"* while the heading span held four, so the heading was what
/// disagreed with the document, not this rule. Those two commands are
/// still in the README; this rule simply no longer examines them (see
/// `QS-003` for what, if anything, checks that block against
/// `build-from-source.md`).
const EXPECTED_QUICK_START_COMMAND_COUNT: usize = 5;

// ---------- the four rules held in one Input, as a pure function ----------

pub(crate) struct Input<'a> {
    pub crate_dirs: Vec<String>,
    pub readme: &'a str,
    pub workspace_layout: &'a str,
    pub crate_boundaries: &'a str,
    pub docs_readme: &'a str,
    pub cargo_toml: &'a str,
    pub build_from_source: &'a str,
    pub contributing: &'a str,
    pub static_files: Vec<String>,
    pub deployment: &'a str,
    pub configuration: &'a str,
    pub install_md: &'a str,
    pub config_rs: &'a str,
    /// Does this repo-root-relative path exist? (rule 6 only.)
    pub exists: &'a dyn Fn(&str) -> bool,
    pub env_example: &'a str,
    pub main_rs: &'a str,
    pub notify_config_rs: &'a str,
}

/// Every rule breach, each a sentence saying which rule and where.
pub(crate) fn violations(input: &Input) -> Vec<String> {
    let mut out = Vec::new();

    // Rule 1: every crate is named in each of the three documents that
    // enumerate the crate set.
    for (doc_name, doc) in [
        ("README.md", input.readme),
        ("workspace-layout.md", input.workspace_layout),
        ("crate-boundaries.md", input.crate_boundaries),
    ] {
        for dir in &input.crate_dirs {
            if !mentions_crate(doc, dir) {
                out.push(format!(
                    "rule 1: {doc_name} does not name crate {dir} (as `{}` or `{dir}`)",
                    short_crate_name(dir)
                ));
            }
        }
    }

    // Rule 1b: the crate set's own cardinality, in the four fixed phrase
    // shapes the documents actually use -- `DOC-004`.
    let total_crates = input.crate_dirs.len();
    let implementation_crates = input
        .crate_dirs
        .iter()
        .filter(|d| d.starts_with("peisear-"))
        .count();
    match published_crate_count(input.workspace_layout) {
        Some(n) if n != total_crates => out.push(format!(
            "rule 1b: workspace-layout.md claims {n} published crates, crates/ has {total_crates}"
        )),
        Some(_) => {}
        None => out.push(
            "rule 1b: workspace-layout.md has no \"N published crates\" sentence to check".into(),
        ),
    }
    match readme_index_crate_count(input.docs_readme) {
        Some(n) if n != total_crates => out.push(format!(
            "rule 1b: docs/README.md claims {n} crates, crates/ has {total_crates}"
        )),
        Some(_) => {}
        None => out.push(
            "rule 1b: docs/README.md has no \"N crates and what belongs in each\" sentence to check"
                .into(),
        ),
    }
    match implementation_crate_count_intro(input.crate_boundaries) {
        Some(n) if n != implementation_crates => out.push(format!(
            "rule 1b: crate-boundaries.md's intro claims {n} implementation crates, crates/ has {implementation_crates} (excluding the facade)"
        )),
        Some(_) => {}
        None => out.push(
            "rule 1b: crate-boundaries.md has no \"N implementation crates plus a thin facade\" sentence to check"
                .into(),
        ),
    }
    match implementation_crate_count_heading(input.crate_boundaries) {
        Some(n) if n != implementation_crates => out.push(format!(
            "rule 1b: crate-boundaries.md's \"## The {n} implementation crates\" heading does not match crates/'s {implementation_crates} (excluding the facade)"
        )),
        Some(_) => {}
        None => out.push(
            "rule 1b: crate-boundaries.md has no \"## The N implementation crates\" heading to check"
                .into(),
        ),
    }

    // Rule 2, live: MSRV claims match Cargo.toml -- build-from-source.md
    // (installation.md until FIV-004 split the page; the MSRV sentence
    // moved with it, since it's a build-time requirement, not something
    // the Install page's three paths need) and, since DOC-004,
    // CONTRIBUTING.md, which cites it but carries its own copy of the
    // number and drifted independently (`DOC-004` found it at 1.85
    // while Cargo.toml had moved to 1.88). Reworded to the same
    // `**X.Y or later**` shape so one parser serves both documents
    // rather than adding a second pattern.
    let msrv = rust_version_major_minor(input.cargo_toml);
    for (doc_name, doc) in [
        ("build-from-source.md", input.build_from_source),
        ("CONTRIBUTING.md", input.contributing),
    ] {
        match bold_or_later(doc) {
            Some(bold) if bold != msrv => out.push(format!(
                "rule 2: {doc_name}'s \"{bold} or later\" does not match Cargo.toml's rust-version {msrv}"
            )),
            Some(_) => {}
            None => out.push(format!(
                "rule 2: {doc_name} has no \"X.Y or later\" MSRV sentence to check"
            )),
        }
    }
    for tool in ["rustc", "cargo"] {
        match verify_block_version(input.build_from_source, tool) {
            Some(v) if v != msrv => out.push(format!(
                "rule 2: build-from-source.md's Verify block shows {tool} {v}.x, Cargo.toml says {msrv}"
            )),
            Some(_) => {}
            None => out.push(format!(
                "rule 2: build-from-source.md's Verify block has no `# {tool} X.Y.x` line to check"
            )),
        }
    }

    // Rule 3: deployment.md's manifest and static/ agree, in both
    // directions -- every file the manifest lists exists in static/, and
    // every file in static/ is listed in the manifest.
    let manifest = manifest_static_files(input.deployment);
    for name in &manifest {
        if !input.static_files.contains(name) {
            out.push(format!(
                "rule 3: deployment.md's manifest lists {name}, which is not in static/"
            ));
        }
    }
    for name in &input.static_files {
        if !manifest.contains(name) {
            out.push(format!(
                "rule 3: static/{name} is not listed in deployment.md's manifest"
            ));
        }
    }

    // Rule 4, live: documented defaults match config.rs. Each lookup
    // against config.rs's own literal text is asserted present before
    // it is trusted -- `WIZ-002`'s own review: `None` here used to
    // make the `if let` below simply not match, so a refactor that
    // moved the literal (a shared constant, a different call shape)
    // left this rule reporting zero violations while reading nothing,
    // `§10.36`'s own class.
    for var in ["DATABASE_URL", "BIND_ADDR"] {
        let Some(actual) = literal_string_default(input.config_rs, var) else {
            out.push(format!(
                "rule 4: no literal default found in config.rs for {var} -- has the call shape changed?"
            ));
            continue;
        };
        if let Some(documented) = table_default(input.configuration, var)
            && actual != documented
        {
            out.push(format!(
                "rule 4: configuration.md documents {var}'s default as `{documented}`, config.rs's is `{actual}`"
            ));
        }
    }
    match literal_bool_default(input.config_rs, "resolve_cookie_secure") {
        None => out.push(
            "rule 4: no literal default found in config.rs for COOKIE_SECURE -- has the call shape changed?"
                .into(),
        ),
        Some(actual) => {
            if let Some(documented) = table_default(input.configuration, "COOKIE_SECURE") {
                let actual_str = if actual { "1" } else { "0" };
                if actual_str != documented {
                    out.push(format!(
                        "rule 4: configuration.md documents COOKIE_SECURE's default as `{documented}`, config.rs's is `{actual_str}`"
                    ));
                }
            }
        }
    }

    // Rule 6, live: every README.md raw-URL image names a file that exists.
    for path in raw_url_paths(input.readme) {
        if !(input.exists)(&path) {
            out.push(format!(
                "rule 6: README.md's raw URL names {path}, which does not exist"
            ));
        }
    }

    // Rule 7: every uncommented .env.example key matches its own
    // source's default -- see env_example_entries's own doc comment
    // for JWT_SECRET's special case and why the SMTP siblings listed
    // alongside it are not treated the same way.
    for (key, value) in env_example_entries(input.env_example) {
        match key.as_str() {
            "DATABASE_URL" | "BIND_ADDR" => match literal_string_default(input.config_rs, &key) {
                Some(default) if default != value => out.push(format!(
                    "rule 7: .env.example sets {key}={value}, config.rs's default is {default}"
                )),
                Some(_) => {}
                None => out.push(format!(
                    "rule 7: .env.example sets {key}, but config.rs has no literal default for it to check against"
                )),
            },
            "COOKIE_SECURE" => match literal_bool_default(input.config_rs, "resolve_cookie_secure") {
                Some(default) => {
                    let default_str = if default { "1" } else { "0" };
                    if default_str != value {
                        out.push(format!(
                            "rule 7: .env.example sets COOKIE_SECURE={value}, config.rs's default is {default_str}"
                        ));
                    }
                }
                None => out.push(
                    "rule 7: .env.example sets COOKIE_SECURE, but config.rs has no literal default for it to check against"
                        .into(),
                ),
            },
            "RUST_LOG" => match rust_log_default(input.main_rs) {
                Some(default) if default != value => out.push(format!(
                    "rule 7: .env.example sets RUST_LOG={value}, main.rs's default is {default}"
                )),
                Some(_) => {}
                None => out.push(
                    "rule 7: .env.example sets RUST_LOG, but main.rs has no literal default for it to check against"
                        .into(),
                ),
            },
            "SMTP_PORT" => match smtp_port_default(input.notify_config_rs) {
                Some(default) if default.to_string() != value => out.push(format!(
                    "rule 7: .env.example sets SMTP_PORT={value}, peisear-notify's default is {default}"
                )),
                Some(_) => {}
                None => out.push(
                    "rule 7: .env.example sets SMTP_PORT, but peisear-notify has no literal default for it to check against"
                        .into(),
                ),
            },
            "JWT_SECRET" => out.push(
                "rule 7: .env.example sets JWT_SECRET (uncommented) -- it has no default to \
                 match (unset generates one on first run), so an uncommented value here is \
                 itself the violation, not a mismatch against one"
                    .to_string(),
            ),
            "SMTP_HOST" | "SMTP_USER" | "SMTP_PASSWORD" | "SMTP_FROM_ADDRESS"
            | "SMTP_FROM_NAME" | "SMTP_TLS_MODE" => {
                // Known to peisear-notify's SmtpConfig::from_env, and
                // deliberately not checked: the first four are
                // required with no fallback at all, FROM_NAME is
                // optional with none, and TLS_MODE derives from
                // SMTP_PORT rather than naming its own literal -- none
                // of the six has a fixed default this rule could
                // compare a value against.
            }
            other => out.push(format!(
                "rule 7: .env.example sets {other}, which no known source recognises"
            )),
        }
    }

    // Rule 8 (`CFG-003`, `RFC 022` §3): a present value this product
    // cannot use must refuse, not silently default. See
    // `silent_default_violations`'s own doc comment for the shape
    // this catches and, as importantly, what it cannot see.
    for (label, source) in [
        ("config.rs", input.config_rs),
        ("main.rs", input.main_rs),
        ("peisear-notify's config.rs", input.notify_config_rs),
    ] {
        out.extend(silent_default_violations(label, source));
    }

    // Rule 8's own population, asserted rather than assumed
    // (`§10.36`'s own class, in this file for the third time this
    // series): a rule examining fewer call sites than it used to,
    // silently, reports zero violations for the same reason as
    // examining none at all. Checked three ways, the same shape
    // `spec_scan` rule (b) already uses for its own area census.
    let examined: Vec<String> = [input.config_rs, input.main_rs, input.notify_config_rs]
        .iter()
        .flat_map(|s| env_var_literal_names(s))
        .collect();
    let examined_names: std::collections::BTreeSet<&str> =
        examined.iter().map(String::as_str).collect();
    let known_names: std::collections::BTreeSet<&str> =
        KNOWN_ENV_VAR_NAMES.iter().copied().collect();
    for name in &examined_names {
        if !known_names.contains(name) {
            out.push(format!(
                "rule 8: found a literal env::var(\"{name}\") call, not in this rule's own \
                 KNOWN_ENV_VAR_NAMES -- a new variable, or a rename. Check it against RFC 022 \
                 §3 by hand (does a present value it cannot use refuse?), then add it here"
            ));
        }
    }
    if examined_names.len() != known_names.len() {
        out.push(format!(
            "rule 8: examined {} distinct variable names across config.rs/main.rs/peisear-notify's \
             config.rs, KNOWN_ENV_VAR_NAMES has {} -- population narrower or wider than this \
             rule's own census",
            examined_names.len(),
            known_names.len()
        ));
    }
    if examined.len() != EXPECTED_ENV_VAR_LITERAL_SITES {
        out.push(format!(
            "rule 8: examined {} literal env::var(...) call sites across config.rs/main.rs/\
             peisear-notify's config.rs, expected {EXPECTED_ENV_VAR_LITERAL_SITES} -- a call \
             site was added, removed, or moved; update the census after checking what changed \
             against RFC 022 §3 by hand",
            examined.len()
        ));
    }

    // Rule 9 (`QS-002`): every command in README.md's Quick Start names a
    // path install.md offers. **Three bounds stated here rather than
    // left for a reader to assume covered** (the third found by the
    // review, not the round): this cannot check that a command *works*
    // (`NFR-REL-011`'s CI walks exercise two of the three install.md
    // paths; this rule only checks correspondence against the
    // documented text); it cannot check *order* -- a Quick Start that
    // listed the toolchain-free path last would still pass this rule,
    // and that bound is `QS-001`'s own territory, not this rule's
    // (`NFR-REL-007`'s new clause has both halves, and this rule is
    // only one of them); and it checks a command against install.md
    // *as a whole*, not against the matching option's own block -- a
    // Quick Start command that happened to match a line from a
    // different install.md path (the PostgreSQL variant, say) would
    // pass. That is weaker than "names a path install.md offers," which
    // is how both the handoff and this rule's own messages word it.
    match quick_start_section(input.readme) {
        None => {
            out.push("rule 9: README.md has no \"## Quick Start\" heading to check".to_string())
        }
        Some(quick_start) => {
            let readme_commands = bash_fence_command_lines(quick_start);
            let install_commands: std::collections::BTreeSet<String> =
                bash_fence_command_lines(input.install_md)
                    .into_iter()
                    .collect();
            for line in &readme_commands {
                if !install_commands.contains(line) {
                    out.push(format!(
                        "rule 9: README.md's Quick Start runs `{line}`, which install.md does \
                         not offer -- add the path there, or remove/move the command from the \
                         Quick Start"
                    ));
                }
            }
            if readme_commands.len() != EXPECTED_QUICK_START_COMMAND_COUNT {
                out.push(format!(
                    "rule 9: examined {} command lines in README.md's Quick Start, expected \
                     {EXPECTED_QUICK_START_COMMAND_COUNT} -- a fenced block was added, removed, \
                     retagged away from `bash`, or moved; update the census after checking what \
                     changed",
                    readme_commands.len()
                ));
            }
        }
    }

    out
}

struct Real {
    crate_dirs: Vec<String>,
    readme: String,
    workspace_layout: String,
    crate_boundaries: String,
    docs_readme: String,
    cargo_toml: String,
    build_from_source: String,
    contributing: String,
    static_files: Vec<String>,
    deployment: String,
    configuration: String,
    install_md: String,
    config_rs: String,
    env_example: String,
    main_rs: String,
    notify_config_rs: String,
}

fn real() -> Real {
    let root = repo_root();
    Real {
        crate_dirs: crate_dirs(),
        readme: fs::read_to_string(root.join("README.md")).expect("read README.md"),
        workspace_layout: fs::read_to_string(root.join("docs/architecture/workspace-layout.md"))
            .expect("read workspace-layout.md"),
        crate_boundaries: fs::read_to_string(root.join("docs/architecture/crate-boundaries.md"))
            .expect("read crate-boundaries.md"),
        docs_readme: fs::read_to_string(root.join("docs/README.md")).expect("read docs/README.md"),
        cargo_toml: fs::read_to_string(root.join("Cargo.toml")).expect("read Cargo.toml"),
        build_from_source: fs::read_to_string(
            root.join("docs/getting-started/build-from-source.md"),
        )
        .expect("read build-from-source.md"),
        contributing: fs::read_to_string(root.join(".github/CONTRIBUTING.md"))
            .expect("read CONTRIBUTING.md"),
        static_files: static_files(),
        deployment: fs::read_to_string(root.join("docs/operations/deployment.md"))
            .expect("read deployment.md"),
        configuration: fs::read_to_string(root.join("docs/getting-started/configuration.md"))
            .expect("read configuration.md"),
        install_md: fs::read_to_string(root.join("docs/getting-started/install.md"))
            .expect("read install.md"),
        config_rs: fs::read_to_string(root.join("crates/peisear-web/src/config.rs"))
            .expect("read config.rs"),
        // `.env.example` is public, committed, and part of the
        // documented start path -- not a `.env*` runtime config file.
        // No tool outside a compiled test may read it (DIA-003 §1);
        // this `fs::read_to_string` runs inside `cargo test`, the one
        // reader this rule can have.
        env_example: fs::read_to_string(root.join(".env.example")).expect("read .env.example"),
        main_rs: fs::read_to_string(root.join("crates/peisear/src/main.rs")).expect("read main.rs"),
        notify_config_rs: fs::read_to_string(root.join("crates/peisear-notify/src/config.rs"))
            .expect("read peisear-notify's config.rs"),
    }
}

fn run(r: &Real) -> Vec<String> {
    let root = repo_root();
    let exists = move |p: &str| root.join(p).exists();
    violations(&Input {
        crate_dirs: r.crate_dirs.clone(),
        readme: &r.readme,
        workspace_layout: &r.workspace_layout,
        crate_boundaries: &r.crate_boundaries,
        docs_readme: &r.docs_readme,
        cargo_toml: &r.cargo_toml,
        build_from_source: &r.build_from_source,
        contributing: &r.contributing,
        static_files: r.static_files.clone(),
        deployment: &r.deployment,
        configuration: &r.configuration,
        install_md: &r.install_md,
        config_rs: &r.config_rs,
        exists: &exists,
        env_example: &r.env_example,
        main_rs: &r.main_rs,
        notify_config_rs: &r.notify_config_rs,
    })
}

fn only(v: Vec<String>, rule: &str) -> Vec<String> {
    v.into_iter().filter(|m| m.starts_with(rule)).collect()
}

// ---------- rule 5: no document, RFC, or published doc comment cites a
// gitignored path (`DOC-002`, `RFC 019`) ----------
//
// Narrowed from "no committed file cites the path," which could never
// pass: that version banned `docs/specification/README.md`'s own
// sentence defining the convention, and it banned every handoff, which
// is an execution record, not documentation. The rule that matches the
// defect `RFC 019` actually found: no document under `docs/`, no RFC,
// and no published doc comment cites `.git-exclude/`.
//
// A pure filesystem walk, not a git shell-out. The old version needed
// `git`'s own tracked/ignored distinction because it scanned *every*
// tracked file, including source and config, and had to tell a
// genuinely untracked scratch file from one `.gitignore` merely
// excludes. This version scans three fixed, already-known locations
// (`docs/`, `rfcs/` minus `rfcs/handoffs/`, and `///`/`//!` lines under
// `crates/*/src/`), so there is nothing left for "no `.git` here" to
// mean -- the extracted-tree failure mode `REL-0.49.0` found the hard
// way does not exist for this rule any more.

/// This module's own path, repo-root-relative. The rule explains
/// itself in its own doc comments and test expectations, which
/// necessarily contain the string `.git-exclude` -- without this
/// exclusion the rule could never reach zero, because landing the file
/// that enforces the count raises it.
const SELF_PATH: &str = "crates/peisear-web/src/docs_scan.rs";

/// The other three named exceptions, each for its own reason: both
/// *define* the convention they are quoted for (one documents what
/// `.git-exclude/` is, in a table about what is normative; the other is
/// `RFC 019` itself, which proposed this very rule and quotes the
/// paths it governs -- the same self-reference as `SELF_PATH`, one
/// directory over). If this list needs a fifth entry, that is `§10.36`'s
/// own shape: a rule whose exception list keeps growing is a rule whose
/// subject is narrower than its name.
const GIT_EXCLUDE_RULE_EXCEPTIONS: &[&str] = &[
    "docs/specification/README.md",
    "rfcs/accepted/019-what-is-in-the-repository.md",
];

/// True if `rel` (repo-root-relative, forward slashes) is in rule 5's
/// population: a markdown file under `docs/` or `rfcs/`, excluding
/// `rfcs/handoffs/` (execution records, not documentation), the frozen
/// `docs/specification/history/` snapshots, and the four named
/// exceptions above.
fn in_rule_5_scope(rel: &str) -> bool {
    if rel == SELF_PATH || GIT_EXCLUDE_RULE_EXCEPTIONS.contains(&rel) {
        return false;
    }
    if rel.starts_with("docs/specification/history/") || rel.starts_with("rfcs/handoffs/") {
        return false;
    }
    rel.ends_with(".md") && (rel.starts_with("docs/") || rel.starts_with("rfcs/"))
}

/// Every markdown file under `docs/` and `rfcs/` that [`in_rule_5_scope`]
/// admits, as `(repo-root-relative path, text)`.
fn docs_and_rfcs_files() -> Vec<(String, String)> {
    let root = repo_root();
    let mut out = Vec::new();
    walk_rule_5_markdown(&root, &root.join("docs"), &mut out);
    walk_rule_5_markdown(&root, &root.join("rfcs"), &mut out);
    out.sort();
    out
}

fn walk_rule_5_markdown(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let rel = p
            .strip_prefix(root)
            .expect("under root")
            .to_string_lossy()
            .replace('\\', "/");
        if p.is_dir() {
            if rel == "rfcs/handoffs" || rel == "docs/specification/history" {
                continue;
            }
            walk_rule_5_markdown(root, &p, out);
        } else if in_rule_5_scope(&rel)
            && let Ok(text) = fs::read_to_string(&p)
        {
            out.push((rel, text));
        }
    }
}

/// Every `///` or `//!` line across `crates/*/src/`. A `//`
/// implementation comment never reaches a published crate's
/// documentation and is out of this rule's scope (`DOC-002` §5).
///
/// **A deliberate over-approximation of what rustdoc, and so docs.rs,
/// actually publishes, not a measurement of it** (`GRD-003 §3`): this
/// walks every `.rs` file under `crates/*/src/`, including the
/// `#[cfg(test)]`-gated scan modules and private submodules rustdoc
/// never renders. An over-approximation on a *ban* costs nothing --
/// there is no legitimate reason to write a citation of
/// `.git-exclude/` inside a test-only module either -- so this is not
/// narrowed to the published subset. Narrowing it would add attribute
/// parsing to a rule whose whole design is a filesystem walk, to
/// permit something nobody wants to write.
fn published_doc_comment_lines() -> Vec<(String, String)> {
    let root = repo_root();
    let mut out = Vec::new();
    let Ok(crates) = fs::read_dir(root.join("crates")) else {
        return out;
    };
    for c in crates.flatten() {
        walk_rule_5_doc_comments(&root, &c.path().join("src"), &mut out);
    }
    out.sort();
    out
}

fn walk_rule_5_doc_comments(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk_rule_5_doc_comments(root, &p, out);
            continue;
        }
        if p.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let rel = p
            .strip_prefix(root)
            .expect("under root")
            .to_string_lossy()
            .replace('\\', "/");
        if rel == SELF_PATH {
            continue;
        }
        let Ok(text) = fs::read_to_string(&p) else {
            continue;
        };
        let doc_lines: Vec<&str> = text
            .lines()
            .filter(|l| {
                let t = l.trim_start();
                t.starts_with("///") || t.starts_with("//!")
            })
            .collect();
        if !doc_lines.is_empty() {
            out.push((rel, doc_lines.join("\n")));
        }
    }
}

/// Occurrences, not distinct paths.
fn git_exclude_citations(files: &[(String, String)]) -> usize {
    files
        .iter()
        .map(|(_, text)| text.matches(".git-exclude").count())
        .sum()
}

/// True if `c` can appear inside the identifier token this needle looks
/// for -- a letter, a digit, `.` (`REL-0.51.0`'s own dots) or `-`
/// (`DEV-001-004`'s own multi-hyphen shape).
fn is_review_id_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '.' || c == '-'
}

/// True if `prefix` -- the token immediately before a `-review`/
/// `-review.md` suffix -- has the shape this project's own private-area
/// naming uses: an uppercase ID (`[A-Z][A-Z0-9]*`) followed by `-` and a
/// digit. `TT-003`, `I18N-005c`, `QA-001`, `REL-0.51.0` and
/// `DEV-001-004` all qualify; an ordinary hyphenated prose word
/// (`mid-review`, `design-review`) does not, because its first segment
/// is lowercase -- `§10.x`'s own residual note: this is what keeps the
/// needle from needing an exception list for prose that merely contains
/// the word "review".
fn is_review_id_shape(prefix: &str) -> bool {
    let Some(dash) = prefix.find('-') else {
        return false;
    };
    let id = &prefix[..dash];
    let first_upper = id.chars().next().is_some_and(|c| c.is_ascii_uppercase());
    let id_shape = first_upper
        && !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    if !id_shape {
        return false;
    }
    prefix[dash + 1..]
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_digit())
}

/// The private area's own naming suffixes this needle catches, each
/// tried with and without a trailing `.md` (`GRD-003 §4`).
///
/// **No census of that directory belongs here.** It is gitignored, it
/// grows every time a review is written, and no reader of this file can
/// check a number taken from it -- so a count copied in rots silently
/// and in the one direction that matters, by overstating coverage. What
/// this list is measured against is the *shape* below, not a tally: a
/// suffix is in this set because the naming convention uses it, and
/// [`is_review_id_shape`] decides the rest.
const REVIEW_FILE_SUFFIXES: &[&str] = &["review", "recommendation", "decisions", "decision"];

/// Every bare review-file citation in `text`: a token ending in one of
/// [`REVIEW_FILE_SUFFIXES`] (with or without a trailing `.md`), bounded
/// on the left by a non-identifier character (or the start of `text`)
/// and on the right by a non-alphanumeric character (or the end of
/// `text`) -- so `-reviewed`/`-reviewer`/`-reviewing` never match --
/// whose prefix has [`is_review_id_shape`]. This is the needle
/// `GRD-003` widens rule 5 with: a citation written as the bare file
/// name (`` `QA-002-review.md` §3 ``) spells no path at all, so the
/// literal `.git-exclude` match in [`git_exclude_citations`] has never
/// seen one.
///
/// **Stated residual, not discovered later**: a private file whose name
/// does not reach a digit immediately after its first hyphen is not
/// caught. That is a compound prefix (`DOCS-AUDIT-...`, `DM-TEST-...`,
/// `FR-DM-...`, `CHANGELOG-POLICY-...`) or a lowercase word in that
/// position, and as of 2026-10-14 it is **nine** of the files in the
/// private area, not the four the first measurement reported -- which
/// counted the files whose *suffix* this list matches and read that as
/// the needle's coverage. Five more end in a listed suffix and still
/// fail [`is_review_id_shape`]. Not catchable without an exception
/// list, which the rule's own design forbids growing. None is cited in
/// rule 5's population today -- checked, and demonstrated by planting
/// four of them in a doc comment and watching this rule still report
/// clean. If one ever is cited, this is where it goes uncaught.
fn review_file_citations(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for suffix in REVIEW_FILE_SUFFIXES {
        let needle = format!("-{suffix}");
        let mut search_from = 0;
        while let Some(rel) = text[search_from..].find(needle.as_str()) {
            let dash_pos = search_from + rel;
            let after_suffix = dash_pos + needle.len();
            let end = if text[after_suffix..].starts_with(".md") {
                after_suffix + 3
            } else {
                after_suffix
            };
            let right_boundary_ok = text[end..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric());
            if right_boundary_ok {
                let mut start = dash_pos;
                while start > 0 {
                    let c = text[..start].chars().next_back().expect("non-empty");
                    if is_review_id_token_char(c) {
                        start -= c.len_utf8();
                    } else {
                        break;
                    }
                }
                let prefix = &text[start..dash_pos];
                if is_review_id_shape(prefix) {
                    out.push(text[start..end].to_string());
                }
            }
            search_from = after_suffix;
        }
    }
    out
}

/// Occurrences, not distinct IDs -- the same shape
/// [`git_exclude_citations`] reports in. Added to that count, this is
/// rule 5's own enforced total (`no_document_rfc_or_published_doc_
/// comment_cites_a_private_file`, below).
fn review_file_citation_count(files: &[(String, String)]) -> usize {
    files
        .iter()
        .map(|(_, text)| review_file_citations(text).len())
        .sum()
}

// ---------- rule 10: no document denies a backend's support while the
// register says it is implemented (`SUP-005`) ----------
//
// `DOC-008`'s own defect: `README.md` denied PostgreSQL's support for
// 15 minor versions after `NFR-CMP-007`'s governing status read
// `Implemented`, and nothing read either side of that disagreement.
// `REQ-003`'s bound holds here exactly as it does for the other nine:
// this compares a status *token*, read from `requirements.md` at
// runtime, against a *phrase family*, found by substring match -- it
// never parses the sentence around either side, and it does not try
// to tell a true claim from a false one in general, only an undated
// denial from a dated one.
//
// Iterating by the register's own entry-title shape (`**NFR-AREA-NNN
// — Persistent state on the <Backend> backend**`), not a hard-coded
// backend list, is what lets a future entry -- MariaDB's, still owed
// at this series' own cut, per `DEC-028` -- get covered the moment it
// exists, with no second branch to remember to add.

/// The three ways this project's own prose has denied a backend's
/// support, longest first so a scan can match without re-finding a
/// shorter phrase inside a longer one it already matched (`"is not a
/// supported configuration"` contains `"not a supported
/// configuration"` three characters in).
const NEGATIVE_SUPPORT_PHRASES: &[&str] = &[
    "not yet a supported configuration",
    "is not a supported configuration",
    "not a supported configuration",
];

/// True if `line` (already trimmed) opens a `**FR-...**`/`**NFR-...**`
/// entry -- used here only as a *boundary*, the same way
/// `spec_scan::entry_marker` is, so [`backend_register_entries`] below
/// knows where one entry's body ends and stops reading `*Status*:`
/// lines that belong to the next one. Deliberately not a re-export of
/// `spec_scan`'s own (private) `entry_marker`: that function also
/// extracts and validates the area/number split, which this rule never
/// needs, so re-implementing the boundary check alone keeps this rule's
/// parsing independent of `spec_scan`'s, per this module's own
/// standalone-rule convention (rule 5 does the same).
/// A local copy of `spec_scan`'s own boundary check (that function is
/// private to its own module, and this rule's parsing is deliberately
/// independent of `spec_scan`'s -- see [`is_requirement_entry_marker`]'s
/// own doc comment).
fn is_markdown_heading(trimmed_line: &str) -> bool {
    let hashes = trimmed_line.chars().take_while(|c| *c == '#').count();
    (1..=4).contains(&hashes) && trimmed_line.as_bytes().get(hashes) == Some(&b' ')
}

fn is_requirement_entry_marker(line: &str) -> bool {
    let Some(inner) = line.strip_prefix("**") else {
        return false;
    };
    let after_kind = inner
        .strip_prefix("FR-")
        .or_else(|| inner.strip_prefix("NFR-"));
    let Some(rest) = after_kind else {
        return false;
    };
    rest.contains("— ") && line.trim_end().ends_with("**")
}

/// The `KIND-AREA-NNN` id out of a `**KIND-AREA-NNN — Title**` marker
/// line -- a local, independent copy of `spec_scan::entry_marker`'s own
/// id extraction, kept apart for the same reason
/// [`is_requirement_entry_marker`] is its own copy. Built only for
/// [`governing_status_word_agrees_with_spec_scan_s_own_governing_status_token`]'s
/// own cross-check (`SUP-005` review §3's recommendation): matching this
/// rule's per-backend entry to `spec_scan::requirement_entries`' own
/// `ReqEntry` for the same id, so the two modules' independently
/// implemented "last `*Status*:` wins" readers can be checked against
/// each other on the real register rather than trusted to agree.
fn requirement_entry_id(line: &str) -> Option<String> {
    if !is_requirement_entry_marker(line) {
        return None;
    }
    let inner = line.strip_prefix("**")?;
    let (kind, rest) = if let Some(r) = inner.strip_prefix("FR-") {
        ("FR", r)
    } else {
        (
            "NFR",
            inner
                .strip_prefix("NFR-")
                .expect("checked by the marker test above"),
        )
    };
    let space = rest.find(' ')?;
    let area_and_num = &rest[..space];
    let dash = area_and_num.rfind('-')?;
    let (area, num) = (&area_and_num[..dash], &area_and_num[dash + 1..]);
    if area.is_empty() || num.is_empty() || !num.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(format!("{kind}-{area}-{num}"))
}

/// If `line` is a `**NFR-AREA-NNN — Persistent state on the <Backend>
/// backend**` marker, the backend's own name as the register spells
/// it (`"PostgreSQL"` today). The register's established naming
/// convention for "this backend has a register entry" -- not this
/// rule's invention.
fn persistent_state_backend_title(line: &str) -> Option<String> {
    if !is_requirement_entry_marker(line) {
        return None;
    }
    let marker = "Persistent state on the ";
    let idx = line.find(marker)?;
    let after = &line[idx + marker.len()..];
    let suffix = " backend**";
    let end = after.find(suffix)?;
    Some(after[..end].to_string())
}

/// The leading word of the **last** `*Status*:` occurrence in `body`,
/// or `None` if it has none -- the same *governing*-status rule
/// `spec_scan::governing_status_token` reads (`DEC-028`: the last
/// occurrence, not the first), deliberately narrowed to one word.
/// This rule only ever needs to tell `Implemented` from everything
/// else -- `Partial`, `Not defined`, `Deferred`, anything -- so reading
/// one word is enough, and it is what makes acceptance criterion 5 true:
/// if the register's status for a backend ever reads anything other
/// than the bare word `Implemented`, this returns that other word (or
/// part of it) and the comparison below goes quiet for that backend,
/// with no hard-coded "Implemented" string to fall out of sync.
fn governing_status_word(body: &str) -> Option<String> {
    let marker = "*Status*:";
    let idx = body.rfind(marker)?;
    let after = body[idx + marker.len()..].trim_start();
    let after = after.strip_prefix("**").unwrap_or(after);
    let word: String = after
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    if word.is_empty() { None } else { Some(word) }
}

/// Every backend the register knows about, from `requirements.md`'s
/// own `**NFR-AREA-NNN — Persistent state on the <Backend> backend**`
/// entries, each paired with its own id and governing status word. An
/// entry ends at the next requirement marker or the next Markdown
/// heading (`#` through `####`), the same boundary
/// `spec_scan::requirement_entries` uses and for the same recorded
/// reason: a span that only stops at the next marker credits one entry
/// with every `*Status*:`-labelled line all the way to the next section
/// heading.
fn backend_register_entries(requirements_md: &str) -> Vec<(String, String, Option<String>)> {
    let lines: Vec<&str> = requirements_md.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if let Some(backend) = persistent_state_backend_title(trimmed) {
            let id = requirement_entry_id(trimmed)
                .expect("a persistent-state marker is a requirement-entry marker, with an id");
            let mut body = String::new();
            let mut j = i + 1;
            while j < lines.len() {
                let t = lines[j].trim_start();
                if is_requirement_entry_marker(t) || is_markdown_heading(t) {
                    break;
                }
                body.push_str(lines[j]);
                body.push('\n');
                j += 1;
            }
            out.push((id, backend, governing_status_word(&body)));
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// [`backend_register_entries`], with the id dropped -- the shape
/// this rule's own `backend_support_statuses_reads_the_governing_last_status_line_not_the_first`
/// test asserts against, which has no id of its own to check.
/// [`backend_support_denials`] reads [`backend_register_entries`]
/// directly since `SUP-005` round 3's review (`§3`): it needs the id,
/// to name the entry in its own violation message.
fn backend_support_statuses(requirements_md: &str) -> Vec<(String, Option<String>)> {
    backend_register_entries(requirements_md)
        .into_iter()
        .map(|(_, backend, status)| (backend, status))
        .collect()
}

/// Every occurrence of the negative-support phrase family in `text`,
/// as `(phrase, byte_start, byte_end)`, left to right, longest phrase
/// first at each position so the three overlapping forms never produce
/// two hits for one real occurrence. `to_ascii_lowercase` preserves
/// both byte length and UTF-8 boundaries (it only rewrites ASCII
/// bytes), so offsets found in the lowercased copy index `text` itself
/// correctly.
fn negative_support_phrase_occurrences(text: &str) -> Vec<(&'static str, usize, usize)> {
    let lower = text.to_ascii_lowercase();
    let mut phrases: Vec<&'static str> = NEGATIVE_SUPPORT_PHRASES.to_vec();
    phrases.sort_by_key(|p| std::cmp::Reverse(p.len()));
    let mut out = Vec::new();
    let mut i = 0;
    'outer: while i < lower.len() {
        for phrase in &phrases {
            if lower[i..].starts_with(phrase) {
                out.push((*phrase, i, i + phrase.len()));
                i += phrase.len();
                continue 'outer;
            }
        }
        let step = text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        i += step;
    }
    out
}

/// True if `window` contains a bare `N.N.N` version token -- three
/// digit groups separated by single dots, nothing else required
/// around them. `SUP-005 §3`'s own bound, implemented as narrowly as
/// asked: a version token, not a date, not the word "release", is what
/// turns a denial into a dated record rather than a live claim.
fn contains_version_token(window: &str) -> bool {
    let bytes = window.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let mut j = i;
            let mut groups = 0;
            loop {
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                groups += 1;
                if j < bytes.len()
                    && bytes[j] == b'.'
                    && j + 1 < bytes.len()
                    && bytes[j + 1].is_ascii_digit()
                {
                    j += 1;
                } else {
                    break;
                }
            }
            if groups >= 3 {
                return true;
            }
            i = j.max(i + 1);
        } else {
            i += 1;
        }
    }
    false
}

/// Every line's leading Markdown blockquote marker (`>` or `> `)
/// stripped, then every run of whitespace -- including the newlines
/// between lines -- collapsed to one space. `README.md`'s own red
/// sentence is this rule's own reason both passes exist: it sits
/// inside a `>` admonition block, hard-wrapped as `**not yet a
/// supported` / `> configuration**` across two lines, so a literal
/// substring search on the raw file text misses it twice over -- once
/// for the wrap, and again because the second line's own content does
/// not start at its first character but after `> `. Caught here by
/// running, by its own account, against `README.md` before trusting
/// this rule: the live test passed on its first two attempts, which
/// were wrong, because the search ran on first un-normalized and then
/// blockquote-unaware text. Byte length changes under this transform,
/// so the phrase search and the window it produces both run on the
/// normalized copy throughout -- never mixed with offsets into the
/// original.
///
/// A second return value rides along: `line_of[byte_offset]` is the
/// index into `text.lines()` that produced the byte at `byte_offset`
/// in the first return value. One entry per *byte* of the output (not
/// per `char`), so it stays
/// aligned with the byte offsets [`negative_support_phrase_occurrences`]
/// finds and slices with. Built for [`exemption_window`]'s own use: it
/// needs to know, for a phrase match in the flattened text, which
/// *original* line(s) it came from, something flattening alone throws
/// away.
fn normalize_whitespace_tracked(text: &str) -> (String, Vec<usize>) {
    let mut out = String::with_capacity(text.len());
    let mut line_of = Vec::with_capacity(text.len());
    let mut last_was_space = true;
    for (line_idx, line) in text.lines().enumerate() {
        let line = line
            .strip_prefix("> ")
            .or_else(|| line.strip_prefix('>'))
            .unwrap_or(line);
        for c in line.chars() {
            if c.is_whitespace() {
                if !last_was_space {
                    out.push(' ');
                    line_of.push(line_idx);
                }
                last_was_space = true;
            } else {
                out.push(c);
                for _ in 0..c.len_utf8() {
                    line_of.push(line_idx);
                }
                last_was_space = false;
            }
        }
        if !last_was_space {
            out.push(' ');
            line_of.push(line_idx);
            last_was_space = true;
        }
    }
    (out, line_of)
}

/// The window `backend_support_denials` tests for a version token in,
/// for one phrase occurrence at normalized-text byte range
/// `[start, end)`. **Narrowed from a flat ±300-byte window**
/// (`SUP-005`'s own review, finding 1): that window exempted
/// `crate-boundaries.md`'s pre-`DOC-008` denial on the strength of a
/// version token belonging to an *unrelated* claim a few hundred bytes
/// away in the same paragraph -- the right answer on the one real
/// instance it was checked against, for the wrong reason, and the
/// wrong answer on the other real instance (missed entirely, found by
/// `DOC-008` reading the file by hand instead).
///
/// **Two cases, not one.** If the occurrence sits entirely inside a
/// single source line that is itself a Markdown table row (`line_of`
/// resolves both ends to the same original line, and that line, blockquote
/// marker stripped, starts with `|`), the whole row is the window --
/// `requirements.md`'s own Appendix-C rows carry their version in the
/// row's *first cell*, not in the denial's own sentence, so a
/// same-sentence-only rule would wrongly flag a correctly dated
/// historical record. Otherwise the window is the denial's own
/// sentence: the span back to the nearest preceding `.`/`!`/`?` (or the
/// start of the text) and forward to the next one (or the end) in the
/// normalized text. Measured against both real denials this release
/// fixed, and against `requirements.md`'s dated sentences and Appendix-C
/// rows, before being trusted (`SUP-005` review §1's own table).
fn exemption_window<'a>(
    normalized: &'a str,
    line_of: &[usize],
    raw_lines: &[&str],
    start: usize,
    end: usize,
) -> std::borrow::Cow<'a, str> {
    if end > start
        && let (Some(&first), Some(&last)) = (line_of.get(start), line_of.get(end - 1))
        && first == last
        && let Some(&raw) = raw_lines.get(first)
    {
        let stripped = raw
            .strip_prefix("> ")
            .or_else(|| raw.strip_prefix('>'))
            .unwrap_or(raw);
        if stripped.trim_start().starts_with('|') {
            return std::borrow::Cow::Owned(stripped.to_string());
        }
    }
    let sentence_start = rfind_sentence_terminator(normalized, start).map_or(0, |i| i + 1);
    let sentence_end =
        find_sentence_terminator(normalized, end).map_or(normalized.len(), |i| i + 1);
    std::borrow::Cow::Borrowed(&normalized[sentence_start..sentence_end])
}

/// True if the `.`/`!`/`?` at byte offset `idx` in `text` ends a
/// sentence. **A `.` with a digit immediately after it never does** --
/// `requirements.md`'s own dated sentences name their version as
/// `0.56.0`, two periods, each followed by a digit, and a sentence
/// boundary search that could not tell those from a real full stop
/// would cut the window off in the middle of the very token
/// [`exemption_window`] exists to find. `!` and `?` never appear inside
/// a version number in this project's prose, so they are always
/// terminators.
fn ends_sentence(text: &str, idx: usize) -> bool {
    let bytes = text.as_bytes();
    if bytes[idx] != b'.' {
        return true;
    }
    !bytes.get(idx + 1).is_some_and(u8::is_ascii_digit)
}

/// The byte offset of the nearest sentence-ending `.`/`!`/`?` at or
/// before `before_end`, scanning backward -- `None` if the text up to
/// there has none.
fn rfind_sentence_terminator(text: &str, before_end: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = before_end;
    while i > 0 {
        i -= 1;
        let b = bytes[i];
        if matches!(b, b'.' | b'!' | b'?') && ends_sentence(text, i) {
            return Some(i);
        }
    }
    None
}

/// The byte offset of the nearest sentence-ending `.`/`!`/`?` at or
/// after `from`, scanning forward -- `None` if the text from there has
/// none.
fn find_sentence_terminator(text: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        let b = bytes[i];
        if matches!(b, b'.' | b'!' | b'?') && ends_sentence(text, i) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// `SUP-005`'s own check: for each backend the register knows about
/// and whose governing status reads `Implemented`, no document in
/// `docs` may deny its support without a version token in
/// [`exemption_window`]'s own sentence-or-table-row window. Whether the
/// denial *names this backend at all* is still asked over a flat
/// ±300-byte window (wide enough to span `README.md`'s own red
/// sentence, where the backend's name sits roughly 140 characters
/// before the phrase) -- that question is "which backend is this
/// denial about," not "is it dated," and `SUP-005`'s review (finding 1)
/// only asked the dated-ness window to narrow, not this one. Runs on
/// [`normalize_whitespace_tracked`]'s output, not the raw document
/// text -- see that function's own doc comment for why. `String::from_utf8_lossy`
/// on the byte window rather than `&str` slicing, so a cut that lands
/// inside a multi-byte character (an em dash, say) never panics -- it
/// only ever widens what the window shows, never what it hides.
///
/// **Names the entry's own id in the violation message** (`SUP-005`
/// round 3's review, `§3`): `requirement_entry_id` was computed since
/// round 2 for a test's own id-matching and never read by production
/// code, which is the residue that finding named. Reading it here
/// instead of saying "the register" tells the reader which one of
/// `requirements.md`'s entries to go read, out of however many the
/// register names.
fn backend_support_denials(requirements_md: &str, docs: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    for (id, backend, status) in backend_register_entries(requirements_md) {
        if status.as_deref() != Some("Implemented") {
            continue;
        }
        for (path, raw_text) in docs {
            let raw_lines: Vec<&str> = raw_text.lines().collect();
            let (text, line_of) = normalize_whitespace_tracked(raw_text);
            let bytes = text.as_bytes();
            for (phrase, start, end) in negative_support_phrase_occurrences(&text) {
                let name_window_start = start.saturating_sub(300);
                let name_window_end = (end + 300).min(bytes.len());
                let name_window =
                    String::from_utf8_lossy(&bytes[name_window_start..name_window_end]);
                if !name_window
                    .to_ascii_lowercase()
                    .contains(&backend.to_ascii_lowercase())
                {
                    continue;
                }
                let dated_window = exemption_window(&text, &line_of, &raw_lines, start, end);
                if contains_version_token(&dated_window) {
                    continue;
                }
                out.push(format!(
                    "rule 10: {path} denies {backend}'s support (\"{phrase}\") with no version \
                     named, while {id}'s governing status for it reads Implemented"
                ));
            }
        }
    }
    out
}

/// True if `rel` (repo-root-relative, forward slashes) is in `SUP-005`'s
/// scope: `README.md` itself, or any Markdown file under `docs/` other
/// than the frozen `docs/specification/history/` snapshots. `changelog/`
/// is never under `docs/`, so it needs no explicit exclusion here --
/// the handoff names it anyway for the same reason this rule's dated
/// exception exists: a released note describes its own release.
fn in_sup_005_scope(rel: &str) -> bool {
    if !rel.ends_with(".md") {
        return false;
    }
    if rel == "README.md" {
        return true;
    }
    if rel.starts_with("docs/specification/history/") {
        return false;
    }
    rel.starts_with("docs/")
}

/// Every file [`in_sup_005_scope`] admits, as `(repo-root-relative
/// path, text)` -- `README.md` plus a walk of `docs/`, the same shape
/// [`docs_and_rfcs_files`] uses for rule 5's own population, scoped to
/// this rule's own smaller tree.
fn sup_005_scope_files() -> Vec<(String, String)> {
    let root = repo_root();
    let mut out = Vec::new();
    if let Ok(text) = fs::read_to_string(root.join("README.md")) {
        out.push(("README.md".to_string(), text));
    }
    walk_sup_005_markdown(&root, &root.join("docs"), &mut out);
    out.sort();
    out
}

fn walk_sup_005_markdown(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let rel = p
            .strip_prefix(root)
            .expect("under root")
            .to_string_lossy()
            .replace('\\', "/");
        if p.is_dir() {
            if rel == "docs/specification/history" {
                continue;
            }
            walk_sup_005_markdown(root, &p, out);
        } else if in_sup_005_scope(&rel)
            && let Ok(text) = fs::read_to_string(&p)
        {
            out.push((rel, text));
        }
    }
}

// ---------- rule 11: every backend, or one named scope (`RFC 049`) ----------
//
// Rule 10 asks whether any document denies a backend the register calls
// `Implemented`. Rule 11 asks the opposite: does a document that names
// any such backend name every one of them, or declare in one fixed
// line which single backend it covers? Same register, same backend
// iteration (`backend_register_entries`, below), opposite direction.
//
// The population is derived, not enumerated (`RFC 049` Decision 1): a
// page is in scope exactly when it names at least one backend. Nothing
// here judges prose depth -- a single passing mention satisfies the
// rule, by the same decision.

/// `NFR-CMP-003`'s title ("Single-file database (SQLite backend)")
/// does not follow the "Persistent state on the `<Backend>` backend"
/// shape [`persistent_state_backend_title`] parses -- SQLite was never
/// "added" the way PostgreSQL and MariaDB each were, so its register
/// entry was never given that shape. Rule 11 still needs SQLite in its
/// backend list, so this reads `NFR-CMP-003`'s own governing status by
/// id, the same "last `*Status*:` line wins" rule every other entry
/// here gets, rather than assuming a backend this foundational is
/// permanently `Implemented`.
fn requirement_entry_body(requirements_md: &str, id: &str) -> Option<String> {
    let lines: Vec<&str> = requirements_md.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if is_requirement_entry_marker(trimmed)
            && requirement_entry_id(trimmed).as_deref() == Some(id)
        {
            let mut body = String::new();
            let mut j = i + 1;
            while j < lines.len() {
                let t = lines[j].trim_start();
                if is_requirement_entry_marker(t) || is_markdown_heading(t) {
                    break;
                }
                body.push_str(lines[j]);
                body.push('\n');
                j += 1;
            }
            return Some(body);
        }
        i += 1;
    }
    None
}

/// Every backend this register calls `Implemented`, for rule 11's own
/// population and pass/fail checks -- [`backend_register_entries`]'s
/// own list (every "Persistent state on the `<Backend>` backend"
/// entry, the shape both PostgreSQL's and MariaDB's entries use, and
/// the shape a future fourth backend would too) plus `SQLite`, read by
/// id rather than hard-coded as always-on. **Not hard-coded** in the
/// sense that matters: a future backend added the way the other two
/// were is covered the moment its entry exists, with no second branch
/// to remember to add.
fn rule_11_known_backends(requirements_md: &str) -> Vec<String> {
    let mut out: Vec<String> = backend_register_entries(requirements_md)
        .into_iter()
        .filter(|(_, _, status)| status.as_deref() == Some("Implemented"))
        .map(|(_, backend, _)| backend)
        .collect();
    if requirement_entry_body(requirements_md, "NFR-CMP-003")
        .and_then(|body| governing_status_word(&body))
        .as_deref()
        == Some("Implemented")
    {
        out.push("SQLite".to_string());
    }
    out
}

/// The search token this rule looks for when asking whether a document
/// names `backend` at all -- `RFC 049` Decision 1's own measurement
/// method ("lines matching sqlite/postgres/maria, case-insensitive"),
/// kept as an explicit, reasoned table rather than each backend's own
/// full register name: `workspace-layout.md`'s asset-resolution bullet
/// names the `migrations-postgres/` directory, never the word
/// "PostgreSQL" in full, and `RFC 049`'s own measurement counted that
/// as a pass, not a gap to create by tightening the match. A backend
/// with no entry here (a hypothetical fourth) falls back to its own
/// full register name -- still derived from the register, never a
/// literal this function would need editing to add.
fn rule_11_match_token(backend: &str) -> String {
    match backend {
        "SQLite" => "sqlite",
        "PostgreSQL" => "postgres",
        "MariaDB" => "maria",
        other => return other.to_ascii_lowercase(),
    }
    .to_string()
}

/// `RFC 049` Decision 2's one fixed scope-declaration line, if `doc`
/// carries it -- the backend name between the two fixed halves of the
/// sentence, not validated against the register here (the caller
/// checks that separately, so an unknown name is its own violation
/// rather than silently accepted or silently invisible).
fn rule_11_scope_declaration(doc: &str) -> Option<String> {
    for line in doc.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("**Backend scope**: this page covers the ")
            && let Some(backend) = rest.strip_suffix(" backend only.")
        {
            return Some(backend.to_string());
        }
    }
    None
}

/// The backends `rule_11_match_token` finds named in `text`, as a
/// subset of `backends` -- preserving `backends`' own order, so a
/// violation message lists them in the register's own order rather
/// than discovery order.
fn rule_11_backends_named(backends: &[String], text: &str) -> Vec<String> {
    let lower = text.to_ascii_lowercase();
    backends
        .iter()
        .filter(|b| lower.contains(&rule_11_match_token(b)))
        .cloned()
        .collect()
}

/// `RFC 049`'s own check: every page in `docs` that names at least one
/// of `backends` either names every one of them, or carries a valid
/// [`rule_11_scope_declaration`] naming one of `backends`. A page
/// naming none of them is outside the population and produces nothing
/// -- "states nothing backend-specific and has nothing to scope"
/// (`RFC 049` Decision 1's own words).
fn backend_omissions(backends: &[String], docs: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    for (path, text) in docs {
        let named = rule_11_backends_named(backends, text);
        if named.is_empty() || named.len() == backends.len() {
            continue;
        }
        if let Some(scoped) = rule_11_scope_declaration(text) {
            if backends.contains(&scoped) {
                continue;
            }
            out.push(format!(
                "rule 11: {path} declares backend scope \"{scoped}\", which is not a backend \
                 the register calls Implemented"
            ));
            continue;
        }
        let missing: Vec<&String> = backends.iter().filter(|b| !named.contains(b)).collect();
        out.push(format!(
            "rule 11: {path} names {} but not {}, with no backend-scope declaration",
            named.join(", "),
            missing
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        ));
    }
    out
}

/// True if `rel` (repo-root-relative, forward slashes) is in `RFC 049`
/// rule 11's population scope: a `.md` page under `docs/`, excluding
/// `docs/src/` (not book content, per `book.toml`'s own note), and
/// `docs/specification/history/` (frozen, deliberately outside the
/// book) -- the same two exclusions [`in_sup_005_scope`] makes for
/// rule 10 -- plus, unlike rule 10, the two specification documents
/// themselves (`RFC 049` Decision 1's own stated method: prose about
/// what a backend requires is not the same claim as a page describing
/// how to run one, and `requirements.md`/`external-design.md` are this
/// rule's own source of truth, never its subject).
fn in_rule_11_scope(rel: &str) -> bool {
    if !rel.ends_with(".md") || !rel.starts_with("docs/") {
        return false;
    }
    if rel.starts_with("docs/src/") || rel.starts_with("docs/specification/history/") {
        return false;
    }
    rel != "docs/specification/requirements.md" && rel != "docs/specification/external-design.md"
}

/// Every file [`in_rule_11_scope`] admits, as `(repo-root-relative
/// path, text)` -- the same walk shape [`sup_005_scope_files`] uses,
/// scoped to rule 11's own smaller tree (`docs/` only; rule 10 also
/// reads `README.md`, which names backends in an entirely different
/// register-support sense rule 11 does not check).
fn rule_11_scope_files() -> Vec<(String, String)> {
    let root = repo_root();
    let mut out = Vec::new();
    walk_rule_11_markdown(&root, &root.join("docs"), &mut out);
    out.sort();
    out
}

fn walk_rule_11_markdown(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let rel = p
            .strip_prefix(root)
            .expect("under root")
            .to_string_lossy()
            .replace('\\', "/");
        if p.is_dir() {
            if rel == "docs/specification/history" || rel == "docs/src" {
                continue;
            }
            walk_rule_11_markdown(root, &p, out);
        } else if in_rule_11_scope(&rel)
            && let Ok(text) = fs::read_to_string(&p)
        {
            out.push((rel, text));
        }
    }
}

// ---------- rule 12: the index against the tree (`RFC 049`) ----------
//
// Rule 3's existing shape -- exhaustively in both directions -- aimed
// at a second pair: every `.md` page under `docs/` is linked from
// `docs/README.md`, and every page `docs/README.md` links exists.
// `mdbook-linkcheck2` already enforces the second direction at build
// time; this rule's own value is the first one, which no build step
// can see, because a link check can only check the links that are
// there.

/// Every relative (non-`http`/`https`) `.md` link target named in
/// `text`, with any `#anchor` stripped, in the order found -- the same
/// mechanical text-splitting shape rule 6's `raw_url_paths` and rule
/// 3's manifest parse both use.
fn relative_md_links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("](") {
        let after = &rest[start + 2..];
        let Some(end) = after.find(')') else {
            break;
        };
        let target = &after[..end];
        let without_anchor = target.split('#').next().unwrap_or(target);
        if !target.starts_with("http://")
            && !target.starts_with("https://")
            && without_anchor.ends_with(".md")
        {
            out.push(without_anchor.to_string());
        }
        rest = &after[end..];
    }
    out
}

/// True if `rel` (repo-root-relative, forward slashes) is in `RFC 049`
/// rule 12's population: a `.md` page under `docs/`, excluding --
/// named and reasoned, same discipline as rule 5's four --
/// `docs/src/` (not book content, per `book.toml`'s own note),
/// `docs/specification/history/` (frozen, deliberately outside the
/// book), the six section `README.md` files (`docs/README.md`'s own
/// sections *are* those overviews -- each is reached from
/// `docs/README.md` as a section heading, not as one more link in a
/// list a reader would expect this rule to require), `docs/README.md`
/// itself (the subject of the rule, not a member of its own
/// population), and `docs/SUMMARY.md` (`mdbook`'s own navigation file,
/// not a content page -- and the handoff's own text names
/// `book.toml`'s existing enforcement of the *other* direction against
/// this exact file: "a relatively-linked `.md` that is not in
/// `SUMMARY.md` fails the build").
fn in_rule_12_scope(rel: &str) -> bool {
    if !rel.ends_with(".md") || !rel.starts_with("docs/") {
        return false;
    }
    if rel.starts_with("docs/src/") || rel.starts_with("docs/specification/history/") {
        return false;
    }
    !matches!(
        rel,
        "docs/README.md"
            | "docs/SUMMARY.md"
            | "docs/architecture/README.md"
            | "docs/getting-started/README.md"
            | "docs/guides/README.md"
            | "docs/operations/README.md"
            | "docs/security/README.md"
            | "docs/specification/README.md"
    )
}

/// Every repo-root-relative path [`in_rule_12_scope`] admits, under
/// `docs/` -- the same walk shape [`walk_rule_11_markdown`] uses,
/// scoped to rule 12's own exclusions.
fn rule_12_scope_files() -> Vec<String> {
    let root = repo_root();
    let mut out = Vec::new();
    walk_rule_12_markdown(&root, &root.join("docs"), &mut out);
    out.sort();
    out
}

fn walk_rule_12_markdown(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let rel = p
            .strip_prefix(root)
            .expect("under root")
            .to_string_lossy()
            .replace('\\', "/");
        if p.is_dir() {
            if rel == "docs/specification/history" || rel == "docs/src" {
                continue;
            }
            walk_rule_12_markdown(root, &p, out);
        } else if in_rule_12_scope(&rel) {
            out.push(rel);
        }
    }
}

/// Direction one: every page in `population` (repo-root-relative) is
/// named by one of `docs_readme`'s own relative `.md` links (resolved
/// against `docs/`, since every such link in the real file is written
/// relative to `docs/README.md`'s own location -- none today climbs
/// out with `../`).
fn index_omissions(docs_readme: &str, population: &[String]) -> Vec<String> {
    let linked: Vec<String> = relative_md_links(docs_readme)
        .into_iter()
        .map(|l| format!("docs/{l}"))
        .collect();
    population
        .iter()
        .filter(|p| !linked.contains(p))
        .map(|p| format!("rule 12: docs/README.md does not link {p}"))
        .collect()
}

/// Direction two: every relative `.md` link `docs_readme` names
/// resolves to a real file under `root`.
fn index_dead_links(root: &Path, docs_readme: &str) -> Vec<String> {
    relative_md_links(docs_readme)
        .into_iter()
        .map(|l| format!("docs/{l}"))
        .filter(|p| !root.join(p).is_file())
        .map(|p| format!("rule 12: docs/README.md links {p}, which does not exist"))
        .collect()
}

#[cfg(test)]
mod tests;
