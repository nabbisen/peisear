//! `RED-002` (`RFC 037 §6`): the check `§6`'s last paragraph says this RFC
//! needs or it "buys one afternoon's tidiness and the next struct
//! reintroduces the hazard." `RED-001` hand-redacted four types' `Debug`
//! impls by inspection; nothing kept that true five minutes later.
//!
//! **Two rules**, because one is not enough and the proof is in the tree:
//!
//! 1. **By field name.** A `struct` with a field whose name matches a
//!    credential pattern ([`CREDENTIAL_FIELD_PATTERNS`]) must not derive
//!    `Debug`. False positives get an explicit, commented [`ALLOW_LIST`]
//!    entry; `css_scan::Violation.token` is the one known one.
//! 2. **By type.** [`REGISTERED_TYPES`] names the secret-bearing types
//!    this project has decided on. No struct holding a field of a
//!    registered type may derive `Debug`, and every registered type must
//!    itself have a hand-written `Debug` (never appear in a `derive` list
//!    containing `Debug`). `peisear-notify::dispatch::DispatchContext` is
//!    `pub`, holds `Option<SmtpConfig>`, and derives `Clone` only — a
//!    field-name scan alone sees nothing there, not today and not the day
//!    somebody adds `Debug` to it. That is what rule 2 is for.
//!
//! Follows [`crate::entry_criterion_scan`]'s split: a pure [`violations`]
//! over an [`Input`], and a thin [`real`] that reads the filesystem, so
//! every rule is testable by constructing `Input` directly rather than by
//! planting on the real tree.
//!
//! ## What this cannot see (`§4` of the handoff)
//!
//! This is a text scanner, not a type-checker, over `crates/*/src/**/*.rs`:
//!
//! - **A secret in a field the pattern doesn't name** — e.g. a field
//!   literally called `value` or `payload` holding a credential. The
//!   patterns are deliberately blunt and literal, not inferred.
//! - **Enum variants and tuple structs.** Only `struct Name { field: Ty,
//!   ... }` bodies are parsed; `struct Name(Ty);`, `struct Name;`, and
//!   `enum` variants (including struct-like variants) are not examined at
//!   all — not flagged, not counted.
//! - **Type aliases.** `type Alias = SmtpConfig;` is invisible to rule 2;
//!   a struct holding `field: Alias` is not seen as holding a registered
//!   type.
//! - **A field whose type holds a registered type *two levels deep*** —
//!   rule 2 only looks at the field's own written type text for a
//!   registered name, so `struct Outer { middle: Middle }` where
//!   `Middle` itself holds a `SmtpConfig` is invisible unless `Middle`'s
//!   own fields are scanned in their own right (which they are, as their
//!   own struct — but `Outer` is not flagged just because `Middle` is).
//! - **A derive attribute split across a line boundary in an unusual
//!   way**, or one preceded by other attributes this scanner doesn't
//!   recognise as non-terminating. Found none in this tree; not proven
//!   impossible.
//!
//! These are findings about this scan's own reach, not failures — `§4`
//! asks for them to be named, not closed.

use crate::scan_support::strip_line_comments;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The secret-bearing types this project has decided on (`RFC 037 §6`,
/// rule 2). A literal list, not inferred — `§4`'s own instruction: a
/// reader has to be able to trust this at a glance, not trace an
/// inference rule.
pub(crate) const REGISTERED_TYPES: &[&str] = &[
    "Config",       // peisear-web::config::Config -- jwt_secret
    "SmtpConfig",   // peisear-notify::config::SmtpConfig -- password
    "User",         // peisear-core::User -- password_hash
    "RegisterForm", // peisear-web::handlers::auth::RegisterForm -- password
    "LoginForm",    // peisear-web::handlers::auth::LoginForm -- password
];

/// Field-name substrings (case-insensitive) rule 1 treats as naming a
/// credential. Deliberately blunt (`§4`): this catches every field
/// `RED-001` redacted (`password`, `password_hash`, `jwt_secret`) at the
/// cost of one known false positive, `css_scan::Violation.token`.
pub(crate) const CREDENTIAL_FIELD_PATTERNS: &[&str] =
    &["password", "secret", "token", "credential"];

/// `(file, struct name, field name)` triples known to match a rule-1
/// pattern for a reason other than carrying a secret. Every entry needs
/// its reason in the comment beside it, per `§4`. Non-vacuity (this list
/// actually matters) is asserted by
/// [`tests::rule_1_fires_on_the_allow_listed_field_once_removed_from_the_list`].
pub(crate) const ALLOW_LIST: &[(&str, &str, &str)] = &[(
    "crates/peisear-web/src/css_scan.rs",
    "Violation",
    "token",
    // a CSS class token examined by `css_scan`, not a credential.
)];

#[derive(Debug, Clone)]
pub(crate) struct Field {
    pub(crate) name: String,
    pub(crate) ty: String,
}

#[derive(Debug, Clone)]
pub(crate) struct ParsedStruct {
    pub(crate) file: String,
    pub(crate) name: String,
    pub(crate) derives: Vec<String>,
    pub(crate) fields: Vec<Field>,
}

pub(crate) struct Input {
    pub(crate) structs: Vec<ParsedStruct>,
}

fn is_credential_field(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    CREDENTIAL_FIELD_PATTERNS
        .iter()
        .any(|pattern| lower.contains(pattern))
}

fn allow_list_reason(file: &str, struct_name: &str, field_name: &str) -> bool {
    ALLOW_LIST
        .iter()
        .any(|(f, s, fld)| *f == file && *s == struct_name && *fld == field_name)
}

/// `name` as a whole identifier inside `ty` — `"SmtpConfig"` matches
/// `Option<SmtpConfig>` and `crate::config::SmtpConfig` but not
/// `SmtpConfigError`.
fn type_mentions(ty: &str, name: &str) -> bool {
    let bytes = ty.as_bytes();
    let mut start = 0;
    while let Some(pos) = ty[start..].find(name) {
        let idx = start + pos;
        let before_ok = idx == 0 || !is_ident_byte(bytes[idx - 1]);
        let after_idx = idx + name.len();
        let after_ok = after_idx >= bytes.len() || !is_ident_byte(bytes[after_idx]);
        if before_ok && after_ok {
            return true;
        }
        start = idx + 1;
        if start >= ty.len() {
            break;
        }
    }
    false
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn holds_registered_type(ty: &str) -> Option<&'static str> {
    REGISTERED_TYPES
        .iter()
        .copied()
        .find(|name| type_mentions(ty, name))
}

/// Every rule-1/rule-2 breach this `Input` contains, each message naming
/// the rule, the file, the struct and the field so a reader can go
/// straight to the source.
pub(crate) fn violations(input: &Input) -> Vec<String> {
    let mut out = Vec::new();

    for s in &input.structs {
        let derives_debug = s.derives.iter().any(|d| d == "Debug");
        if !derives_debug {
            continue;
        }
        for f in &s.fields {
            if is_credential_field(&f.name) && !allow_list_reason(&s.file, &s.name, &f.name) {
                out.push(format!(
                    "rule 1: {}::{} derives Debug and has a credential-named field `{}`",
                    s.file, s.name, f.name
                ));
            }
            if let Some(held) = holds_registered_type(&f.ty) {
                out.push(format!(
                    "rule 2: {}::{} derives Debug and holds registered type `{held}` in field `{}`",
                    s.file, s.name, f.name
                ));
            }
        }
    }

    for name in REGISTERED_TYPES {
        for s in &input.structs {
            if s.name == *name && s.derives.iter().any(|d| d == "Debug") {
                out.push(format!(
                    "rule 2: registered type {}::{} derives Debug directly",
                    s.file, s.name
                ));
            }
        }
    }

    out
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Every workspace member's `src/` directory, named directly rather than
/// discovered from `Cargo.toml` — the same literal-list-over-inference
/// preference `§4` asks for the registry itself, applied to the
/// population this scan walks.
fn crate_src_dirs(root: &Path) -> Vec<PathBuf> {
    [
        "peisear-i18n",
        "peisear-core",
        "peisear-auth",
        "peisear-storage",
        "peisear-notify",
        "peisear-web",
        "peisear",
    ]
    .iter()
    .map(|name| root.join("crates").join(name).join("src"))
    .collect()
}

/// A single combined bracket-depth delta for `(`, `[`, `{`, `<` (+1) and
/// their closers (-1); everything else is 0. Good enough for struct
/// field lists, which hold no `<`/`>` comparison operators — only
/// generic brackets.
fn depth_delta(c: char) -> i32 {
    match c {
        '(' | '[' | '{' | '<' => 1,
        ')' | ']' | '}' | '>' => -1,
        _ => 0,
    }
}

/// Byte index just past the `{` that opens `name`'s field list, found by
/// scanning forward from `from` for the first `{` or `;` at depth 0 —
/// i.e. not inside a generic parameter list's own brackets. `None` if
/// neither appears (malformed or truncated input). A `;` found first
/// means a unit or tuple struct — not a named-field body, not parsed.
fn struct_body_start(text: &str, from: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in text[from..].char_indices() {
        match c {
            '{' if depth == 0 => return Some(from + i + 1),
            ';' if depth == 0 => return None,
            _ => depth += depth_delta(c),
        }
    }
    None
}

/// The byte range `[start, end)` of `name`'s field-list body, given
/// `start` is the index just past its opening `{` ([`struct_body_start`]).
/// Tracks the same combined depth, plus string-literal state so a brace
/// inside a `"..."` default-value-like literal can't end the body early
/// — none exist in struct field lists today, but field attributes can
/// carry string literals (`#[validate(email(message = "..."))]`) that
/// must not be mistaken for code.
fn struct_body_end(text: &str, start: usize) -> usize {
    let mut depth = 1i32;
    let mut in_str = false;
    let mut chars = text[start..].char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if in_str {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '}' if depth == 1 => return start + i,
            _ => depth += depth_delta(c),
        }
    }
    text.len()
}

/// Top-level (depth-0, outside string literals) comma-separated segments
/// of `body` — one per field, attributes and all.
fn top_level_fields(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut current = String::new();
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if in_str {
            current.push(c);
            match c {
                '\\' => {
                    if let Some(next) = chars.next() {
                        current.push(next);
                    }
                }
                '"' => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => {
                in_str = true;
                current.push(c);
            }
            ',' if depth == 0 => {
                out.push(std::mem::take(&mut current));
            }
            c => {
                depth += depth_delta(c);
                current.push(c);
            }
        }
    }
    if !current.trim().is_empty() {
        out.push(current);
    }
    out
}

/// Strips every leading `#[...]` attribute from a field entry (balanced
/// bracket tracking, so `#[validate(custom(function = "..."))]`'s own
/// nested parens don't end the attribute early), then strips a leading
/// `pub` or `pub(...)` visibility. What remains is `name: Type`, or
/// empty if the entry was blank (a trailing comma, or an entry made of
/// doc comments alone — [`strip_line_comments`] already blanked those).
fn strip_field_prefix(entry: &str) -> String {
    let mut rest = entry.trim_start();
    loop {
        let trimmed = rest.trim_start();
        if let Some(after) = trimmed.strip_prefix("#[") {
            let mut depth = 1i32;
            let mut end = after.len();
            for (i, c) in after.char_indices() {
                depth += depth_delta(c);
                if depth == 0 {
                    end = i + 1;
                    break;
                }
            }
            rest = &after[end..];
            continue;
        }
        rest = trimmed;
        break;
    }
    let rest = rest.trim_start();
    let rest = rest
        .strip_prefix("pub")
        .map(str::trim_start)
        .unwrap_or(rest);
    let rest = if let Some(after) = rest.strip_prefix('(') {
        let mut depth = 1i32;
        let mut end = after.len();
        for (i, c) in after.char_indices() {
            depth += depth_delta(c);
            if depth == 0 {
                end = i + 1;
                break;
            }
        }
        after[end..].trim_start()
    } else {
        rest
    };
    rest.to_string()
}

/// One field entry (`name: Type`, attributes and visibility already
/// stripped) into a [`Field`], or `None` if there's no top-level `:` —
/// an attribute-only or blank entry.
fn parse_field(entry: &str) -> Option<Field> {
    let body = strip_field_prefix(entry);
    let colon = body.find(':')?;
    let name = body[..colon].trim().to_string();
    let ty = body[colon + 1..]
        .trim()
        .trim_end_matches(',')
        .trim()
        .to_string();
    if name.is_empty()
        || !name
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_')
    {
        return None;
    }
    Some(Field { name, ty })
}

/// The derive names (e.g. `["Debug", "Clone"]`) in `#[derive(...)]`,
/// wherever it falls in the attribute text — there can be more than one
/// attribute between a doc comment and the struct keyword.
fn derive_names(attrs: &str) -> Vec<String> {
    let Some(start) = attrs.find("derive(") else {
        return Vec::new();
    };
    let after = &attrs[start + "derive(".len()..];
    let mut depth = 1i32;
    let mut end = after.len();
    for (i, c) in after.char_indices() {
        depth += depth_delta(c);
        if depth == 0 {
            end = i;
            break;
        }
    }
    after[..end]
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Every named-field `struct` in `file`'s content, with the derive list
/// immediately preceding it (if any) and its parsed fields. Tuple and
/// unit structs are skipped ([`struct_body_start`] returns `None` for
/// them) — a named blind spot, not a silent miscount.
pub(crate) fn parse_structs(file: &str, raw: &str) -> Vec<ParsedStruct> {
    let stripped = strip_line_comments(raw);
    let mut out = Vec::new();
    let mut search_from = 0usize;

    while let Some(rel) = stripped[search_from..].find("struct ") {
        let kw_start = search_from + rel;
        // Only a real `struct` keyword at a word boundary, not e.g. a
        // trailing substring of some other identifier.
        let boundary_ok = kw_start == 0 || !is_ident_byte(stripped.as_bytes()[kw_start - 1]);
        if !boundary_ok {
            search_from = kw_start + "struct ".len();
            continue;
        }

        // Collect every attribute line between the last non-attribute,
        // non-blank line and this `struct` keyword's own line, so
        // `derive_names` sees every `#[derive(...)]` in between.
        //
        // The struct keyword's own line usually carries only a `pub`/
        // `pub(...)` visibility modifier before it (`pub struct Foo {`)
        // -- that fragment is neither blank nor attribute-shaped, so it
        // must not be mistaken for the line that ends the backward
        // scan. Only look at this same-line prefix for an attribute
        // that was written on the *same* line as `struct` itself
        // (`#[derive(Debug)] pub struct Foo {`); otherwise start the
        // backward line scan from the line above.
        let line_start = stripped[..kw_start].rfind('\n').map_or(0, |i| i + 1);
        let same_line_prefix = stripped[line_start..kw_start].trim();
        let mut pending_attrs = if same_line_prefix.contains("#[") {
            format!("{same_line_prefix}\n")
        } else {
            String::new()
        };
        let mut attr_lines = Vec::new();
        for line in stripped[..line_start].lines().rev() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.starts_with("#[") || trimmed.starts_with("#!") {
                attr_lines.push(line);
                continue;
            }
            break;
        }
        attr_lines.reverse();
        pending_attrs.push_str(&attr_lines.join("\n"));

        let name_start = kw_start + "struct ".len();
        let name_end = stripped[name_start..]
            .find(|c: char| !is_ident_byte(c as u8))
            .map(|i| name_start + i)
            .unwrap_or(stripped.len());
        let name = stripped[name_start..name_end].to_string();

        let derives = derive_names(&pending_attrs);

        let fields = match struct_body_start(&stripped, name_end) {
            Some(body_start) => {
                let body_end = struct_body_end(&stripped, body_start);
                top_level_fields(&stripped[body_start..body_end])
                    .iter()
                    .filter_map(|entry| parse_field(entry))
                    .collect()
            }
            None => Vec::new(),
        };

        if !name.is_empty() {
            out.push(ParsedStruct {
                file: file.to_string(),
                name,
                derives,
                fields,
            });
        }

        search_from = name_end;
    }

    out
}

pub(crate) fn real() -> Input {
    let root = repo_root();
    let mut files = Vec::new();
    for dir in crate_src_dirs(&root) {
        collect_rs_files(&dir, &mut files);
    }
    files.sort();

    let mut structs = Vec::new();
    for path in &files {
        let Ok(raw) = fs::read_to_string(path) else {
            continue;
        };
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        structs.extend(parse_structs(&rel, &raw));
    }
    Input { structs }
}

#[cfg(test)]
mod tests;
