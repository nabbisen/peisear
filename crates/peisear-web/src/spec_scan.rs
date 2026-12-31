//! The first mechanical reader `requirements.md` has ever had (`§10.42`,
//! `SPEC-001`). Two rules, following `docs_scan`'s own shape: a pure
//! [`violations`] function over an [`Input`], so each rule is plantable
//! without touching a real file.
//!
//! 1. **Every `§10.N` citation in a maintained document resolves to a
//!    real `### 10.N` heading in `requirements.md`.** "Maintained"
//!    means `docs/`, excluding the frozen `docs/specification/history/`
//!    snapshots -- the same exclusion `docs_scan`'s own rule 5 makes,
//!    for the same reason (a closed historical document is not rewritten
//!    to satisfy a guard written after it). **`rfcs/` is out of this
//!    rule's scope entirely**, not merely excluded from one directory
//!    within it: a closed handoff records what was believed when it was
//!    written (`[0.55.0]`'s own changelog section is the same
//!    principle, `0.53.0`'s precedent), and a dangling citation inside
//!    one is not a live defect to fix, only a historical fact to count.
//!    `SPEC-001` §3's own exit condition is that count, not a passing
//!    assertion over `rfcs/` -- see
//!    [`tests::rfcs_citations_to_the_four_numbers_are_counted_not_enforced`].
//! 2. **No four-digit, zero-leading `RFC 0` + three more digits
//!    reference outside `docs/specification/history/`.** This
//!    project's own live citation form pads its own small number to
//!    three digits, not four with a leading zero; the four-digit form
//!    is `docs/specification/history/`'s own, frozen, citation style
//!    for the pre-`v2.1` specification documents it preserves. Same
//!    population as rule 1's own documents,
//!    plus every published doc comment (`///`/`//!`) across
//!    `crates/*/src/` -- `docs_scan` rule 5's own reason for including
//!    doc comments in its population applies here too: a public, shipped
//!    comment is part of what a reader of this project's own published
//!    crates sees, the same specification surface in a different file
//!    format.
//!
//! **Both walk their own population**, not `docs_scan`'s: the two rules'
//! scope differs just enough from rule 5's own (`rfcs/` entirely absent
//! here, present with its own exclusions there) that sharing the walker
//! would need its own parameter for the difference -- the module doc's
//! own precedent (`scan_support`'s commentary on `collect_rs_files`/
//! `extract_hidden_field`) is that a straight-line directory walk is
//! safe to duplicate; only the shared, stateful, easy-to-get-wrong
//! parser (`strip_line_comments`) was worth consolidating.
//!
//! `SPEC-002` adds two more rules and a closed vocabulary, all read
//! from `requirements.md`'s own text already in [`Input`] -- Appendix A
//! is a section of that same document, not a separate population.
//!
//! (a) **Appendix A's own arithmetic**: each row's `Total` equals the
//!     sum of its own five status columns, and each of the two grand
//!     total rows equals the sum of its own member area rows. The check
//!     `§10`'s first row names directly -- "wrong in two compensating
//!     cells, so the total looked right" survives a total-only
//!     recomputation and does not survive reading every cell.
//! (b) **The table against the register's own real entries**: each
//!     area's `Total` equals the number of entries carrying that
//!     area's ID segment, and each status column equals the number of
//!     those entries whose own *governing* status -- the **last**
//!     `*Status*:` line in the entry's own body, not the first, per
//!     `FR-NAV-003`'s own amended-in-place shape -- maps to it.
//!     **The ID pattern is the 26 segments actually in use**
//!     (`FR_AREAS`/`NFR_AREAS`), not a character class:
//!     `(FR|NFR)-[A-Z]+-[0-9]+` matches none of the `NFR-A11Y-*`
//!     entries, since `A11Y` itself contains a digit, which is how the
//!     architect's own scoping measurement reached 58 of 69
//!     non-functional entries and did not notice until the two counts
//!     disagreed (`SPEC-002` §2, Trap 1). This rule
//!     [`requirement_entries`] splits on the last `-` before the
//!     numeric id instead, and separately asserts the **area-segment**
//!     population it found (exactly the 25 known segments in
//!     `FR_AREAS`/`NFR_AREAS`, checked below by [`appendix_violations`])
//!     so a pattern that matches an area this rule's own census does
//!     not expect is reported rather than silently folded in or
//!     dropped.
//!
//!     **The *entry-count* population is a different claim, asserted
//!     in a different place** (`DOC-009`, correcting an earlier
//!     version of this sentence that said "exactly 168 entries" here,
//!     as if `appendix_violations` checked it too -- it does not, and
//!     never has). The frozen entry count lives in
//!     [`tests::requirement_entries_is_184_on_the_real_tree`], a test
//!     that renames itself with the number each time the register
//!     changes (`169` at `0.59.0`, `170` at `0.61.0`, `173` then `174`
//!     at `0.72.0`/`0.73.0`, each with its own dated reason in that
//!     test's own comment) rather than a line inside this rule. A
//!     silent entry added without updating that test fails it, not
//!     this rule -- the guarantee is real, just not where the old
//!     sentence placed it.
//!
//! An entry's own span runs from its `**ID — Title**` marker to the
//! next such marker **or the next Markdown heading, whichever comes
//! first** -- not only the next marker. `NFR-CMP-006` is the case this
//! guards: the last `NFR-` entry before `## 6. Data requirements`, a
//! marker-only span runs on through every `*Status*:`-labelled line in
//! that section's own prose and `§9.1`'s test inventory, crediting
//! `NFR-CMP-006` with nine statuses it does not have. Its real entry
//! has exactly one. [`requirement_entries`]'s own tests prove this
//! directly rather than trusting the fix by inspection.
//!
//! **Vocabulary**: [`status_column`] closes the leading status token to
//! the five Appendix A columns (Implemented, Partial, Specified,
//! Deferred, Divergent), with its own mapping and reasoning in its doc
//! comment -- `Met`/`Met at` → Implemented was raised in `SPEC-002` §6
//! as a proposal rather than a decision, and `SPEC-002`'s own review
//! found it already settled in the document's own words since 0.43.0;
//! the rest are small, directly-justified calls, each checked against
//! the entry's own text and, where the document states its own
//! convention (`NFR-A11Y-001`, as of `SPEC-004`'s own edits
//! `:7422`-`:7423` -- this project's own README names a `file:line`
//! citation its most fragile form, and this doc comment has already
//! drifted twice), matched to it rather than guessed.
//!
//! **`SPEC-002` found rule (b) red in nine areas; `SPEC-004` re-derived
//! all nine from their own entries and rewrote the table, and rule (b)
//! is now clean on the real tree** -- see
//! [`tests::rule_b_is_clean_on_the_real_tree`]. `SPEC-002` §6 was
//! explicit that the red result was a finding to report, not a bug in
//! the rule to fix by editing the table; `SPEC-004` is that report
//! acted on, once the architect's review resolved the one thing
//! `SPEC-002` itself could not -- whether to keep the table at all
//! (`requirements.md`'s own re-pointed note, where `§3a` of
//! `SPEC-004`'s handoff asked it to be recorded).
//!
//! **One population this round leaves deliberately unchecked**: 24
//! `§10.N` numbers exist in both `requirements.md`'s older compact
//! register and the full `### 10.N` heading form (`SPEC-001` §1a); the
//! two use unrelated vocabularies (`Closed`/`Open`/`Closed in tree`
//! there, the five columns above here), so there is no cheap reuse of
//! [`status_column`] for them. Recorded, not built -- see
//! [`tests::the_24_dual_register_numbers_are_a_recorded_not_a_checked_population`].
//!
//! `SPEC-003` asked a different question of the same document: can a
//! scan tell a dated measurement (*"295 occurrences, measured
//! 2026-10-18"* -- true forever) from a present-tense claim (*"23
//! files"* -- true only while nothing changes)? **In isolation, no --
//! the two read identically.** `§10.34`/`REQ-003` already tried this
//! for a harder, adjacent question (does a requirement's *status*
//! still match the shipped code?) and the answer there was no, with
//! the evidence: four candidate text rules run against six historical
//! instances scored at best 4 of 6, one rule's zero false positives
//! were on zero opportunities, and two of the six needed a human
//! reading code against prose. That investigation is this module's own
//! precedent for not attempting a general version of the same thing
//! for counts.
//!
//! **Three shapes, not one rule:**
//!
//! - **A predicate already checked.** [`status_column`]'s own
//!   `NFR-MNT-005` is the model: *"live count zero, measured"* is
//!   enforced today by `test_harness_scan`, continuously, because it
//!   is a property ("no file violates this") rather than a count of
//!   named things. Nothing new needed here -- the shape already
//!   exists and already works.
//! - **One narrow, already-used annotation, surveyed in `SPEC-003`
//!   and wired up in `SPEC-005`.** [`test_count_citations`] finds
//!   every `` `name` ... (N tests) `` citation beside an
//!   `*Acceptance*:` line -- eight of them, naming six distinct
//!   integration-test binaries. **Three were wrong** when checked
//!   against `cargo test --test <name> -- --list` -- never a grep
//!   over `#[test]`, which agreed here but is not the trusted method:
//!   `view_state` read 5, is 9; `aggregate_privacy` read 12, is 13;
//!   `optimistic_lock` read 21, is 22. Fixed directly in
//!   `requirements.md` in `SPEC-003`. **Checked by a CI step, not a
//!   `cargo test` test** -- `SPEC-003` balked at spawning `cargo`
//!   from inside `cargo test` (nested invocation contends for the
//!   package-cache lock and would rebuild binaries a job has already
//!   built), and `SPEC-005`'s review agreed and placed the comparison
//!   in `test.yml` instead, the same idiom `0.56.0`'s boot smoke and
//!   `backup.md` step already use for a check that must run a
//!   process. [`tests::print_test_count_citations_for_ci`] is the
//!   one seam between the two: a `#[test]` that prints this
//!   function's own output, read by the step rather than
//!   re-implemented in shell.
//! - **Everything else stays Shape C, and is written down as such
//!   rather than quietly left unmentioned.** The vast majority of
//!   `requirements.md`'s own numeric claims are already dated by this
//!   project's existing, informal, long-used convention -- an inline
//!   version marker (*"measured 0.40.0"*, *"Amended (0.52.0)"*), a
//!   defect-class `### 10.N` entry's own closure line, or Appendix C's
//!   per-release row -- which already does the job a new formal
//!   annotation would duplicate. `§9.2`'s own `*"This list is known to
//!   be badly incomplete. Audited 2026-08-26; not yet corrected,
//!   deliberately"*` is this project's own best existing example of
//!   the discipline Shape C asks for: date the snapshot, say it is
//!   one, move on. **No scan reads any of this**, and that is the
//!   correct, honest state for prose this project already knows how
//!   to date without a parser's help.
//!
//! **`REQ-006` adds rule 3: an asserted enumeration, not a verdict.**
//! `§10.34`'s own investigation (above) already concluded no text rule
//! can judge whether a requirement's status is true against the
//! shipped code. Rule 3 does not try to -- it shortlists every entry
//! whose *governing* `*Status*:` clause itself contains a coverage-
//! absence phrase (`ABSENCE_CLAIM_PHRASES`), pins the six found on the
//! real tree 2026-11-03 (`KNOWN_ABSENCE_CLAIM_IDS`, each already read
//! by hand and resolved), and reports only a *change* to that
//! membership -- a new claim appearing, or a known one's wording
//! moving past the rule's own 500-character window. A human still
//! decides what each change means.
//!
//! **What this rule does not do, corrected 2026-11-03 by the architect
//! whose own claim was wrong.** `REQ-006`'s handoff told this round that
//! `§10.34`'s instance 12 (`FR-TEAM-005`) was one "the phrase pattern
//! could never have found at all", and the round recorded that here.
//! **It is false, and [`KNOWN_ABSENCE_CLAIM_IDS`] below disproves it**:
//! `FR-TEAM-005` is in that list, because this rule's own phrases *do*
//! match its status. What failed on instance 12 was not the shortlist but
//! the **verification** -- the architect grepped the test suite for the
//! status's literal words, and that test renders a message key and
//! compares against the render, so the words are in its output and never
//! in its source. **The lesson is about the second step, not the first:
//! this rule shortlists correctly and tells you nothing about whether a
//! claim is true.** A commit-history pass -- for any commit that adds
//! tests to satisfy requirements, check each requirement it names against
//! each test it added -- reaches statuses this rule cannot, because it
//! needs no phrase in the status at all; it stays a by-hand method, and
//! the architect ran it on 2026-11-03 over every requirement ID cited in
//! a test file, finding no instance this list does not already hold.
//!
//! **`SPEC-006` adds rule 4, and it reads a document this module never
//! has: `external-design.md`.** Both specifications' own `**Covers
//! release**:` field must equal the workspace version in `Cargo.toml`'s
//! `[workspace.package]` table. Measured against real history (`git show
//! <tag>:<path>` for each of `0.72.0`-`0.75.0`): `requirements.md`
//! drifted to `0.72.0` for two releases running (`0.73.0`, `0.74.0`)
//! before `DOC-009`/`REL-0.75.0` corrected it by hand, while
//! `external-design.md` passed at every one of those tags -- the field
//! this rule reads is the one place in that document any check has ever
//! looked, and the field's own written discipline (a sentence recording
//! when and why it last moved) is what makes the field worth reading at
//! all; this rule is what makes it binding rather than advisory.
//!
//! **The limit is deliberate, and stated here as well as in
//! [`covers_release`]'s own doc comment.** Rule 4 reads one header field
//! and nothing else. It says nothing about whether either document's
//! *body* is current -- that is still a person's job, same as before
//! this rule existed.
//!
//! **Appendix C's per-release row was out of scope at `SPEC-006`, on a
//! measurement that did not hold.** It read: *"measured across
//! `0.71.0`-`0.75.0`, both specifications hold a row for the workspace
//! version at every single tag -- a check with a zero-catch record over
//! 69 releases is cost with a story attached, and `RFC 029` §3.2
//! declined it on exactly that evidence."* **Corrected at `APX-001`,
//! `RFC 029` §7**: only five releases were measured there, not
//! sixty-nine, and re-measured across every tag from `0.21.0`, the harm
//! this rule exists to catch had already happened twice before `RFC
//! 029` was written (`requirements.md` has no row for `0.30.0` or
//! `0.31.0`; `external-design.md` is also missing `0.22.0` and
//! `0.23.0`) and a third time after it, in `0.87.0`'s own row in both
//! documents, written the same day, eleven hours after that release's
//! tag, rather than at it. `§3.2` is amended and rule 5,
//! [`appendix_c_violations`], is the check adopted in its place.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The version string `Cargo.toml`'s `[workspace.package]` table
/// declares, read as plain text -- the same anchor-then-line-scan
/// `changelog_scan::workspace_version` already uses, duplicated rather
/// than shared because each module wants a different return shape (this
/// one a bare string for rule 4's own exact-text comparison, that one a
/// parsed `(u32, u32, u32)` for its own series arithmetic) and both
/// halves are a few straight lines, not a parser worth consolidating.
pub(crate) fn workspace_version() -> String {
    let toml = fs::read_to_string(repo_root().join("Cargo.toml")).expect("read Cargo.toml");
    let after = &toml[toml
        .find("[workspace.package]")
        .expect("[workspace.package] in Cargo.toml")..];
    let line = after
        .lines()
        .find(|l| l.trim_start().starts_with("version"))
        .expect("workspace version line");
    line.split('"').nth(1).expect("quoted version").to_string()
}

/// Every `### 10.N` heading's own `N`, read from `requirements.md`'s own
/// text. A line must start (after trimming) with `### 10.` followed by
/// one or more ASCII digits -- the maximal digit run is the number, so
/// `### 10.47 ...` reads `47`, not `4` followed by stray `7`.
pub(crate) fn heading_numbers(requirements: &str) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    for line in requirements.lines() {
        let line = line.trim_start();
        if let Some(rest) = line.strip_prefix("### 10.") {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(n) = digits.parse() {
                out.insert(n);
            }
        }
    }
    out
}

/// Every `§10.N` citation's own `N` in `text`, in the order found,
/// duplicates included -- counting occurrences is part of what
/// `SPEC-001` §1's own census reports.
pub(crate) fn section_citations(text: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let marker = "§10.";
    let mut start = 0;
    while let Some(rel) = text[start..].find(marker) {
        let digit_start = start + rel + marker.len();
        let mut end = digit_start;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        if end > digit_start
            && let Ok(n) = text[digit_start..end].parse()
        {
            out.push(n);
        }
        start = digit_start.max(start + rel + marker.len());
        if end > digit_start {
            start = end;
        }
    }
    out
}

/// Every four-digit `RFC 0NNN` reference in `text` -- `RFC 0` followed
/// by exactly three more ASCII digits (four digits total, the first of
/// them a literal `0`), with nothing else digit-shaped on either side.
///
/// **The leading zero is the whole signal, not the digit count alone.**
/// This project's own citations are small numbers (`rfcs/accepted/`'s
/// own files run `014`–`020` today): the historical style pads them to
/// four digits with a leading zero, the live style to three without one
/// -- both are this project's own number, spelled two ways. A real IETF
/// RFC is a different thing this project also cites correctly
/// (`RFC 2119`, `RFC 5322`, `RFC 7538`, …) and is never small enough to
/// carry a leading zero. Matching "exactly four digits" alone, without
/// the leading-zero anchor, was tried first and wrongly flagged every
/// one of those real external citations -- found by running rule 2
/// against the real tree before trusting it, not by inspection.
pub(crate) fn four_digit_rfc_citations(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let marker = "RFC 0";
    let mut start = 0;
    while let Some(rel) = text[start..].find(marker) {
        let digit_start = start + rel + marker.len();
        let mut end = digit_start;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        // Three more digits after the leading `0` -- four in total --
        // and no further digit immediately after, so a longer run
        // (five digits or more) is not mistaken for this one.
        if end - digit_start == 3 {
            out.push(format!("0{}", &text[digit_start..end]));
        }
        start = if end > digit_start {
            end
        } else {
            start + rel + marker.len()
        };
    }
    out
}

/// True if `rel` (repo-root-relative, forward slashes) is in either
/// rule's own population: a markdown file under `docs/`, excluding the
/// frozen `docs/specification/history/` snapshots. `rfcs/` is never in
/// scope here -- see this module's own doc comment.
fn in_scope(rel: &str) -> bool {
    rel.ends_with(".md")
        && rel.starts_with("docs/")
        && !rel.starts_with("docs/specification/history/")
}

/// Every in-scope markdown file, as `(repo-root-relative path, text)`.
fn maintained_docs() -> Vec<(String, String)> {
    let root = repo_root();
    let mut out = Vec::new();
    walk_markdown(&root, &root.join("docs"), &mut out);
    out.sort();
    out
}

fn walk_markdown(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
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
            walk_markdown(root, &p, out);
        } else if in_scope(&rel)
            && let Ok(text) = fs::read_to_string(&p)
        {
            out.push((rel, text));
        }
    }
}

/// Every `///` or `//!` line across `crates/*/src/` -- rule 2's own
/// doc-comment population, the same reason `docs_scan` rule 5 includes
/// them: a `//` implementation comment never reaches a published
/// crate's documentation. One file's lines are joined with `\n` so
/// [`four_digit_rfc_citations`] can scan the whole file as one string,
/// the same shape [`maintained_docs`]'s entries already have.
fn published_doc_comments() -> Vec<(String, String)> {
    let root = repo_root();
    let mut out = Vec::new();
    let Ok(crates) = fs::read_dir(root.join("crates")) else {
        return out;
    };
    for c in crates.flatten() {
        walk_doc_comments(&root, &c.path().join("src"), &mut out);
    }
    out.sort();
    out
}

fn walk_doc_comments(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk_doc_comments(root, &p, out);
            continue;
        }
        let Some(ext) = p.extension() else { continue };
        if ext != "rs" {
            continue;
        }
        let Ok(text) = fs::read_to_string(&p) else {
            continue;
        };
        let doc_lines: String = text
            .lines()
            .filter(|l| {
                let t = l.trim_start();
                t.starts_with("///") || t.starts_with("//!")
            })
            .collect::<Vec<_>>()
            .join("\n");
        if doc_lines.is_empty() {
            continue;
        }
        let rel = p
            .strip_prefix(root)
            .expect("under root")
            .to_string_lossy()
            .replace('\\', "/");
        out.push((rel, doc_lines));
    }
}

/// The population both rules read, pre-walked so [`violations`] stays a
/// pure function over owned strings -- plantable with a synthetic
/// `Input` in a unit test, never by writing a temp file.
pub(crate) struct Input {
    /// Every in-scope `docs/` markdown file, `(path, text)`.
    pub maintained_docs: Vec<(String, String)>,
    /// Every published doc-comment file, `(path, joined doc lines)`.
    pub doc_comments: Vec<(String, String)>,
    /// `requirements.md`'s own text, for rule 1's heading set -- named
    /// separately rather than found by path inside `maintained_docs`,
    /// so a planted `Input` never has to fake a path match to be valid.
    pub requirements: String,
    /// `external-design.md`'s own text, for rule 4 -- named separately
    /// for the same reason `requirements` is: a planted `Input` states
    /// exactly the field rule 4 reads, not a whole file standing in for
    /// a path match.
    pub external_design: String,
    /// The workspace version `Cargo.toml`'s `[workspace.package]` table
    /// declares, as the literal string rule 4 compares each `Covers
    /// release` field against -- no numeric parsing, since both sides
    /// are already written as plain `X.Y.Z` text and a parse-then-
    /// reformat step would be a second place for the two to silently
    /// disagree about padding or form.
    pub workspace_version: String,
}

/// Every rule breach, each a sentence saying which rule, which file,
/// and which number.
pub(crate) fn violations(input: &Input) -> Vec<String> {
    let mut out = Vec::new();
    let headings = heading_numbers(&input.requirements);

    for (path, text) in &input.maintained_docs {
        for n in section_citations(text) {
            if !headings.contains(&n) {
                out.push(format!(
                    "rule 1: {path} cites §10.{n}, which has no ### 10.{n} heading in requirements.md"
                ));
            }
        }
        for rfc in four_digit_rfc_citations(text) {
            out.push(format!(
                "rule 2: {path} cites the four-digit form RFC {rfc}, outside docs/specification/history/"
            ));
        }
    }
    for (path, text) in &input.doc_comments {
        for rfc in four_digit_rfc_citations(text) {
            out.push(format!(
                "rule 2: {path} cites the four-digit form RFC {rfc} in a published doc comment"
            ));
        }
    }
    out.extend(appendix_violations(&input.requirements));
    out.extend(absence_claim_violations(&requirement_entries(
        &input.requirements,
    )));
    out.extend(covers_release_violations(
        "docs/specification/requirements.md",
        &input.requirements,
        &input.workspace_version,
    ));
    out.extend(covers_release_violations(
        "docs/specification/external-design.md",
        &input.external_design,
        &input.workspace_version,
    ));
    out.extend(appendix_c_violations(
        "docs/specification/requirements.md",
        &input.requirements,
        &input.workspace_version,
    ));
    out.extend(appendix_c_violations(
        "docs/specification/external-design.md",
        &input.external_design,
        &input.workspace_version,
    ));
    out
}

// =====================================================================
// `SPEC-006`: both specifications' own `Covers release` field against
// the workspace version -- `external-design.md`'s first reader other
// than a person.
// =====================================================================

/// The value inside the first backtick-quoted token after `**Covers
/// release**:` in a specification document's own header. `None` when
/// the field is missing or malformed, which [`covers_release_violations`]
/// reports as its own finding rather than silently treating as a pass.
fn covers_release(text: &str) -> Option<&str> {
    let after = text.split_once("**Covers release**:")?.1.trim_start();
    let quoted = after.strip_prefix('`')?;
    let end = quoted.find('`')?;
    Some(&quoted[..end])
}

/// Rule 4: `path`'s `Covers release` field must read `workspace_version`,
/// exactly. Reads one header field and nothing else -- not Appendix C's
/// per-release row, out of scope for the reasons in this module's own doc
/// comment above.
fn covers_release_violations(path: &str, text: &str, workspace_version: &str) -> Vec<String> {
    match covers_release(text) {
        None => vec![format!("rule 4: {path} has no Covers release field")],
        Some(cr) if cr != workspace_version => vec![format!(
            "rule 4: {path}'s Covers release reads `{cr}` but the workspace version is `{workspace_version}`"
        )],
        Some(_) => vec![],
    }
}

// =====================================================================
// `APX-001`, `RFC 029 §7`: Appendix C must hold a row for the workspace
// version. `RFC 029 §3.2` declined this exact check on a measurement
// taken across `0.71.0`-`0.75.0` and generalised to "not once ... in
// 69 releases"; re-measured across every tag from `0.21.0`, the harm
// had already occurred -- `requirements.md` is missing two rows this
// way (`0.30.0`, `0.31.0`) and `external-design.md` four (those two
// plus `0.22.0`, `0.23.0`) -- and a third, more recent instance is the
// reason this rule exists at all: `0.87.0`'s own row in both documents
// was written the same day, eleven hours after that release's tag,
// found only while scoping `0.88.0`. `§7` amends `§3.2` and adopts
// the check.
// =====================================================================

/// Does `text`'s own `## Appendix C` section hold a row whose first
/// cell, with or without surrounding `**`, is exactly `workspace_version`?
/// Reads existence only, never row content (`RFC 029 §7.4`): a row
/// saying "nothing this document describes changed" is complete. Does
/// not police any version but the current one -- the four older gaps
/// named above are a measured fact, not something this function (or
/// any later run of it) is asked to close.
fn appendix_c_has_row_for(text: &str, workspace_version: &str) -> bool {
    let Some((_, after)) = text.split_once("## Appendix C") else {
        return false;
    };
    after
        .lines()
        .take_while(|l| !l.starts_with("## "))
        .any(|line| {
            let Some(rest) = line.trim().strip_prefix('|') else {
                return false;
            };
            let Some(cell) = rest.split('|').next() else {
                return false;
            };
            cell.trim().trim_matches('*') == workspace_version
        })
}

/// Rule 5: `path`'s `## Appendix C` must hold a row for `workspace_version`.
fn appendix_c_violations(path: &str, text: &str, workspace_version: &str) -> Vec<String> {
    if appendix_c_has_row_for(text, workspace_version) {
        vec![]
    } else {
        vec![format!(
            "rule 5: {path}'s Appendix C has no row for {workspace_version}"
        )]
    }
}

// =====================================================================
// `SPEC-002`: Appendix A summed from its own rows, and checked against
// the entries. Both read `requirements.md`'s own text, already in
// `Input` for rule 1 -- no new population to walk.
// =====================================================================

/// The area segments this project's own `FR-`/`NFR-` IDs use, derived
/// from the data (`SPEC-002` §2's own Trap 1) rather than assumed from
/// a character class. `(FR|NFR)-[A-Z]+-[0-9]+` matches **none** of the
/// accessibility requirements, because `A11Y`'s own segment
/// contains a digit -- the architect's own first scoping measurement
/// hit this and silently examined 58 of 69 non-functional entries
/// before the two counts disagreed. [`requirement_entries`] never
/// matches on the segment's own character shape at all (it splits on
/// the literal `-` that always separates area from number, which
/// handles `A11Y` the same as any other segment); this list exists
/// only so [`violations`] can assert the *population* it found rather
/// than trust that finding = finding everything.
const FR_AREAS: &[&str] = &[
    "API", "AUTH", "CAL", "COM", "DM", "HLT", "ISS", "NAV", "NTF", "PER", "PLAN", "PROJ", "SCH",
    "SET", "SPR", "SUB", "TEAM",
];
const NFR_AREAS: &[&str] = &[
    "A11Y", "CMP", "CONC", "LANG", "MNT", "PERF", "PRIV", "REL", "SEC",
];

/// Appendix A's own area names, in the table's own order, mapped to
/// the ID segment(s) that back them. Two segments feed one row only
/// for `Direct manipulation` (`DM`) -- every other row is one segment,
/// one area name, read directly from the table rather than guessed
/// from a naming convention (`Sub-issues` is not `SUB-ISSUES`, etc.).
const AREA_NAMES: &[(&str, &[&str])] = &[
    ("Authentication", &["AUTH"]),
    ("Navigation", &["NAV"]),
    ("Projects", &["PROJ"]),
    ("Issues", &["ISS"]),
    ("Sub-issues", &["SUB"]),
    ("Teams", &["TEAM"]),
    ("Sprints", &["SPR"]),
    ("Sprint planning", &["PLAN"]),
    ("Health", &["HLT"]),
    ("Personal", &["PER"]),
    ("Notifications", &["NTF"]),
    ("Search", &["SCH"]),
    ("Calendar", &["CAL"]),
    ("Settings", &["SET"]),
    ("API", &["API"]),
    ("Direct manipulation", &["DM"]),
    ("Issue conversation", &["COM"]),
    ("Privacy", &["PRIV"]),
    ("Concurrency", &["CONC"]),
    ("Accessibility", &["A11Y"]),
    ("Language", &["LANG"]),
    ("Security", &["SEC"]),
    ("Performance", &["PERF"]),
    ("Maintainability", &["MNT"]),
    ("Release", &["REL"]),
    ("Compatibility", &["CMP"]),
];

/// One `FR-`/`NFR-` requirement entry: its ID, area segment, and the
/// leading token of its own *governing* status -- the **last**
/// `*Status*:` occurrence in its body, not the first. `FR-NAV-003` is
/// the case this matters for: its own body carries `*Status*: **Met
/// at 0.46.0**` after its first paragraph and `*Status*: Implemented.
/// *Priority*: P2.` after the correction narrative that follows --
/// taking the first would report a status the entry's own later text
/// says is no longer current. **Say what this costs**: an entry whose
/// amendment narrates a change in prose without a second `*Status*:`
/// line is read as never having changed, which is correct only if
/// every status change is written this way -- true of every entry
/// checked while building this rule, not proven true of the whole
/// register.
pub(crate) struct ReqEntry {
    pub id: String,
    pub area: String,
    pub status_token: Option<String>,
    /// The entry's own full span, from just after its `**ID — Title**`
    /// marker to the boundary [`requirement_entries`] itself stops at.
    /// Added for `REQ-006`'s rule 3 -- [`governing_status_token`] only
    /// ever needed the first word after `*Status*:`; a rule that asks
    /// what the status *clause* says, not just its token, needs the
    /// text to search, and this is that text rather than a second
    /// re-walk of `requirements.md`.
    pub body: String,
}

/// Every `**FR-AREA-NNN — Title**` / `**NFR-AREA-NNN — Title**` entry
/// in `text`, each entry's own span running from its marker line to
/// the next such marker **or** the next Markdown heading (`#` through
/// `####`), whichever comes first.
///
/// **The heading boundary is the fix for a recorded, recurring
/// mistake, not a defensive extra.** `NFR-CMP-006` (Licence) is the
/// last `NFR-` entry before `## 6. Data requirements`; a span that
/// only stops at the next `**ID**` marker runs on through every
/// `*Status*:`-labelled line in `§6.2`–`§6.5` and `§9.1`'s own test
/// inventory, crediting (or blaming) `NFR-CMP-006` with all of them.
/// Recognised on sight, by the architect's own account, "the fourth
/// measurement... to fail in this thread by the same family of
/// error" (`requirements.md:6401`) -- a mistake this rule is built not
/// to repeat, not a hypothetical it guards against.
pub(crate) fn requirement_entries(text: &str) -> Vec<ReqEntry> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if let Some((kind, area, id)) = entry_marker(lines[i].trim()) {
            let mut body = String::new();
            let mut j = i + 1;
            while j < lines.len() {
                let t = lines[j].trim_start();
                if entry_marker(t.trim()).is_some() || is_markdown_heading(t) {
                    break;
                }
                body.push_str(lines[j]);
                body.push('\n');
                j += 1;
            }
            let _ = kind;
            out.push(ReqEntry {
                id,
                area,
                status_token: governing_status_token(&body),
                body,
            });
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn is_markdown_heading(trimmed_line: &str) -> bool {
    let hashes = trimmed_line.chars().take_while(|c| *c == '#').count();
    (1..=4).contains(&hashes) && trimmed_line.as_bytes().get(hashes) == Some(&b' ')
}

/// If `line` (already trimmed) is `**(FR|NFR)-AREA-NNN — Title**`,
/// its `(kind, area, id)` -- `id` is the whole `KIND-AREA-NNN` text.
/// Splits on the *first* `-` after the kind prefix and the *first*
/// space after that, which is enough: no area segment in use today
/// contains a `-`, and `NNN` is a pure digit run, so there is exactly
/// one `-` in `AREA-NNN` regardless of whether `AREA` itself contains
/// a digit (`A11Y-002` splits into `A11Y` and `002` the same way
/// `AUTH-001` splits into `AUTH` and `001`).
fn entry_marker(line: &str) -> Option<(&'static str, String, String)> {
    let inner = line.strip_prefix("**")?;
    let (kind, rest) = if let Some(r) = inner.strip_prefix("FR-") {
        ("FR", r)
    } else {
        let r = inner.strip_prefix("NFR-")?;
        ("NFR", r)
    };
    let space = rest.find(' ')?;
    let (area_and_num, after) = (&rest[..space], &rest[space..]);
    if !after.trim_start().starts_with("— ") || !line.trim_end().ends_with("**") {
        return None;
    }
    let dash = area_and_num.rfind('-')?;
    let (area, num) = (&area_and_num[..dash], &area_and_num[dash + 1..]);
    if area.is_empty() || num.is_empty() || !num.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((kind, area.to_string(), format!("{kind}-{area}-{num}")))
}

/// The leading token of the **last** `*Status*:` occurrence in
/// `body`, or `None` if it has none. Multi-word tokens this
/// vocabulary actually uses (`Met at`, `Not implemented`, `Not
/// defined`, `Partially implemented`) are matched before falling back
/// to a single word, and a leading `**` (every bold-wrapped status
/// value) is stripped first.
fn governing_status_token(body: &str) -> Option<String> {
    let marker = "*Status*:";
    let idx = body.rfind(marker)?;
    let after = body[idx + marker.len()..].trim_start();
    let after = after.strip_prefix("**").unwrap_or(after);
    const MULTI_WORD: &[&str] = &[
        "Met at",
        "Not implemented",
        "Not defined",
        "Partially implemented",
        "Expired at",
        "Measured and repaired",
    ];
    for token in MULTI_WORD {
        if after.starts_with(token) {
            return Some(token.to_string());
        }
    }
    let word: String = after
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    if word.is_empty() { None } else { Some(word) }
}

/// Appendix A's own column this `status_token` belongs under, per the
/// mapping `SPEC-002` §3 asks this round to settle and write down.
/// **Decided here, not escalated**, except the one case named below:
///
/// - `Implemented`, `Expired at` → **Implemented**. A requirement that
///   carried its own end condition and satisfied it for its whole term
///   is "this was true for as long as it needed to be" -- the same
///   claim `Implemented` makes, reached by a different route.
/// - `Audited`, `Measured and repaired` → **Divergent**, not
///   Implemented, matching the document's own convention rather than
///   a guess: `NFR-A11Y-001`'s own body is `Audited (...) -- no
///   structural failure found, with the qualification below`, and
///   `requirements.md`'s own 0.43.0 note (`:7422`-`:7423`, as of
///   `SPEC-004`'s own edits; line citations in this document drift,
///   per its own README) names that
///   exact entry as one of Accessibility's own Divergent two, for the
///   residual gap its own text admits ("What it cannot establish").
///   `NFR-A11Y-005`'s `Measured and repaired` carries the same shape
///   in its own words -- "neither fact is guarded. Both drift the
///   moment someone adds a `bg-*` container" -- a verified-but-
///   unguarded state, which this document's own prior author already
///   treated as Divergent rather than Implemented.
/// - `Partial`, `Partially implemented` → **Partial**. The same
///   status, spelled two ways (`SPEC-002` §3 finding 1) -- the one
///   `Partially implemented` occurrence is normalised to `Partial` in
///   `requirements.md` itself, so this mapping exists for robustness,
///   not because the spelling still varies.
/// - `Specified` → **Specified**.
/// - `Deferred` → **Deferred**.
/// - `Not implemented`, `Not defined` → **Divergent**. Both describe
///   the requirement's own behaviour or value not matching what the
///   specification calls for yet, the same shape `Divergent` already
///   names for every other entry in that column -- a design decision,
///   not a specification one, since it adds no new column and changes
///   no entry's own words.
/// - `Met`, `Met at` → **Implemented**. `SPEC-002` §6 raised this as a
///   proposal rather than a decision; `SPEC-002`'s own review found
///   the question was already settled, in the document's own words,
///   since 0.43.0 -- `requirements.md:7422` as of `SPEC-004`'s own
///   edits: *"`Met` is counted as `Implemented`."* Confirmed, not
///   proposed, as of that review.
fn status_column(token: &str) -> Option<&'static str> {
    match token {
        "Implemented" | "Expired at" => Some("Implemented"),
        "Partial" | "Partially implemented" => Some("Partial"),
        "Specified" => Some("Specified"),
        "Deferred" => Some("Deferred"),
        "Not implemented" | "Not defined" | "Audited" | "Measured and repaired" => {
            Some("Divergent")
        }
        "Met" | "Met at" => Some("Implemented"),
        _ => None,
    }
}

/// `STAT-001` (`067`): every `*Status*:` occurrence in an entry's body
/// **except the last** — the one [`governing_status_token`] reads —
/// must have the literal word `superseded` somewhere between itself
/// and the next occurrence. **This is the exact shape the architect
/// read wrong three times before this round**: an earlier status line
/// left looking current, with nothing at that point in the text
/// telling a top-down reader otherwise. A population of four on the
/// real tree at this round's own writing (`FR-NAV-003`, `NFR-REL-009`,
/// `NFR-REL-010` — `NFR-CMP-007` was a fourth candidate the handoff's
/// own table named and this round's own re-measurement found carries
/// only one `*Status*:` line, not seven).
///
/// Returns every offending entry's own id, never a count alone —
/// `§10.36`'s own shape for naming what a scope decision would
/// otherwise hide.
fn unmarked_superseded_statuses(entries: &[ReqEntry]) -> Vec<String> {
    let marker = "*Status*:";
    entries
        .iter()
        .filter_map(|e| {
            let mut positions = Vec::new();
            let mut from = 0;
            while let Some(rel) = e.body[from..].find(marker) {
                positions.push(from + rel);
                from += rel + marker.len();
            }
            if positions.len() < 2 {
                return None;
            }
            for i in 0..positions.len() - 1 {
                if !e.body[positions[i]..positions[i + 1]].contains("superseded") {
                    return Some(e.id.clone());
                }
            }
            None
        })
        .collect()
}

/// One Appendix A row's own six numbers, in table order: `[Total,
/// Implemented, Partial, Specified, Deferred, Divergent]`.
pub(crate) struct AppendixRow {
    pub area: String,
    pub cells: [i64; 6],
}

/// Appendix A's own table, read as data. A cell is `—` (zero), a bare
/// count (`2 unimplemented`), or two counts together
/// (`1 (+1 unimplemented)`, `Health`'s own Divergent cell, the one row
/// that breaks a column's count into two named parts rather than one)
/// -- **every integer found in the cell, summed**, handles both
/// shapes without special-casing either: a bare count has one integer
/// to sum, and `1 (+1 ...)` sums to the `2` the row's own total
/// already requires. Checked against `Health`'s own row before
/// trusting it: `5+2+0+0+1=8`, not the `9` the row states, until the
/// parenthetical's own `1` is added too.
pub(crate) fn appendix_a_rows(text: &str) -> Vec<AppendixRow> {
    let Some(start) = text.find("## Appendix A") else {
        return Vec::new();
    };
    let rest = &text[start..];
    let end = rest[1..].find("\n## ").map(|p| p + 1).unwrap_or(rest.len());
    let mut out = Vec::new();
    for line in rest[..end].lines() {
        let line = line.trim();
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() != 7 {
            continue;
        }
        let area = cells[0].trim_matches('*').trim().to_string();
        if area.is_empty() || area == "Area" || cells[1].trim_matches('*').trim() == "Total" {
            continue;
        }
        if cells[1..].iter().all(|c| {
            c.chars()
                .all(|ch| ch == '-' || ch == ':' || ch.is_whitespace())
        }) {
            continue;
        }
        let mut row = [0i64; 6];
        for (k, cell) in cells[1..7].iter().enumerate() {
            row[k] = sum_integers(cell);
        }
        out.push(AppendixRow { area, cells: row });
    }
    out
}

fn sum_integers(cell: &str) -> i64 {
    let mut sum = 0i64;
    let mut current = String::new();
    for c in cell.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() {
            current.push(c);
        } else if !current.is_empty() {
            sum += current.parse::<i64>().unwrap_or(0);
            current.clear();
        }
    }
    sum
}

/// Rule (a) and rule (b), both over `requirements.md`'s own text.
fn appendix_violations(requirements: &str) -> Vec<String> {
    let mut out = Vec::new();
    let rows = appendix_a_rows(requirements);
    let entries = requirement_entries(requirements);

    // Rule (a): each row's own Total equals the sum of its own five
    // status columns -- `§10`'s own first row, "wrong in two
    // compensating cells, so the total looked right", is exactly what
    // this catches: two wrong cells that cancel do not survive a
    // recomputation that reads every cell, only one that reads the
    // total alone.
    for row in &rows {
        let [total, implemented, partial, specified, deferred, divergent] = row.cells;
        let sum = implemented + partial + specified + deferred + divergent;
        if sum != total {
            out.push(format!(
                "rule a: Appendix A's {} row totals {total} but its own five columns sum to {sum}",
                row.area
            ));
        }
    }
    // The two grand-total rows additionally equal the sum of their
    // own constituent area rows -- found by splitting on the known
    // functional/non-functional area-name sets rather than by
    // position, since a reordered table must not silently pass this.
    // `..17`, not `..16`: `COM-004` added `Issue conversation` as this
    // list's seventeenth functional row, after `Direct manipulation`
    // and before the first non-functional row (`Privacy`) -- the first
    // new area since this rule was written, so this boundary had never
    // moved before.
    let functional_names: std::collections::HashSet<&str> =
        AREA_NAMES[..17].iter().map(|(n, _)| *n).collect();
    check_grand_total(&rows, "Functional total", &functional_names, &mut out);
    let non_functional_names: std::collections::HashSet<&str> =
        AREA_NAMES[17..].iter().map(|(n, _)| *n).collect();
    check_grand_total(
        &rows,
        "Non-functional total",
        &non_functional_names,
        &mut out,
    );

    // Rule (b): the population examined, asserted rather than assumed
    // -- `SPEC-002` §2's own Trap 1. If a future area segment is not
    // in `FR_AREAS`/`NFR_AREAS`, its entries are still found (parsing
    // never gated on the known list) but their area never matches any
    // `AREA_NAMES` row, so they are reported here rather than
    // silently excluded from every area/status count below.
    let known_areas: std::collections::HashSet<&str> =
        FR_AREAS.iter().chain(NFR_AREAS.iter()).copied().collect();
    let examined_areas: std::collections::BTreeSet<&str> =
        entries.iter().map(|e| e.area.as_str()).collect();
    for area in &examined_areas {
        if !known_areas.contains(area) {
            out.push(format!(
                "rule b: entries use area segment {area}, not in this rule's own FR_AREAS/NFR_AREAS -- a new area, or a stale list"
            ));
        }
    }
    if examined_areas.len() != known_areas.len() {
        out.push(format!(
            "rule b: examined {} distinct area segments, expected {} -- population narrower or wider than this rule's own census",
            examined_areas.len(),
            known_areas.len()
        ));
    }

    // Rule (b): each area's Total in Appendix A equals the number of
    // real entries with that area.
    for (area_name, segments) in AREA_NAMES {
        let Some(row) = rows.iter().find(|r| r.area == *area_name) else {
            out.push(format!("rule b: Appendix A has no row named {area_name}"));
            continue;
        };
        let count = entries
            .iter()
            .filter(|e| segments.contains(&e.area.as_str()))
            .count() as i64;
        if count != row.cells[0] {
            out.push(format!(
                "rule b: {area_name} has {count} real entries, Appendix A's own Total says {}",
                row.cells[0]
            ));
        }
        // Each status column equals the number of entries in this
        // area whose own governing status maps to it.
        for (col_idx, col_name) in [
            "Implemented",
            "Partial",
            "Specified",
            "Deferred",
            "Divergent",
        ]
        .into_iter()
        .enumerate()
        {
            let mapped = entries
                .iter()
                .filter(|e| segments.contains(&e.area.as_str()))
                .filter(|e| e.status_token.as_deref().and_then(status_column) == Some(col_name))
                .count() as i64;
            if mapped != row.cells[col_idx + 1] {
                out.push(format!(
                    "rule b: {area_name}'s own entries mapped to {col_name} number {mapped}, Appendix A says {}",
                    row.cells[col_idx + 1]
                ));
            }
        }
    }

    // Vocabulary closure: every entry's own governing status must be
    // one this rule recognises -- an entry with none, or with a token
    // `status_column` does not map, is reported by name rather than
    // silently excluded from every count above.
    for e in &entries {
        match &e.status_token {
            None => out.push(format!("rule vocab: {} has no *Status*: line at all", e.id)),
            Some(t) if status_column(t).is_none() => out.push(format!(
                "rule vocab: {} has an unmapped status token {t:?}",
                e.id
            )),
            _ => {}
        }
    }

    out
}

fn check_grand_total(
    rows: &[AppendixRow],
    total_name: &str,
    member_names: &std::collections::HashSet<&str>,
    out: &mut Vec<String>,
) {
    let Some(total_row) = rows.iter().find(|r| r.area == total_name) else {
        out.push(format!("rule a: Appendix A has no {total_name} row"));
        return;
    };
    let mut sums = [0i64; 6];
    for row in rows {
        if member_names.contains(row.area.as_str()) {
            for (sum, cell) in sums.iter_mut().zip(row.cells.iter()) {
                *sum += cell;
            }
        }
    }
    if sums != total_row.cells {
        out.push(format!(
            "rule a: {total_name} reads {:?} but its own member rows sum to {:?}",
            total_row.cells, sums
        ));
    }
}

// =====================================================================
// Rule 3 (`REQ-006`, `§10.34`): an asserted enumeration of the
// requirement entries whose *governing* `*Status*:` clause itself
// makes a coverage-absence claim ("no test", "untested", …) -- the
// shape `docs_scan` rules 8 and 9 already use, not a census of
// `requirements.md` as a whole, and not a judge of whether each claim
// is true. `REQ-003`/`§10.34`'s own conclusion stands: no text rule
// can decide that. This one shortlists; a person still decides.
// =====================================================================

/// The nine phrasings `REQ-006`'s own calibration read (`§2` of its
/// handoff) confirmed worth keeping, out of the architect's original
/// seven plus two more found live on the real tree. **Not the full
/// calibration set**: `no scan`, `nobody checks`, `not checked`, `by
/// hand` and `no CI job` were also tried against the real tree and
/// each matched only unrelated prose once [`absence_claim_window`]'s
/// own 500-character cap was in place -- `no scan` in `FR-DM-006`'s
/// own aside about a DOM-order scan's limits, `by hand` in `NFR-SEC-
/// 004`'s note about a *reader* retyping a placeholder, `not verified`
/// in `NFR-A11Y-007`'s own WCAG-exception caveat, three sentences and
/// several hundred characters from that entry's own `*Status*:`
/// marker. Excluded, named rather than silently dropped, so a future
/// reader does not re-propose them assuming nobody tried.
const ABSENCE_CLAIM_PHRASES: &[&str] = &[
    "no test",
    "not pinned",
    "nothing asserts",
    "nothing pins",
    "nothing checks",
    "unpinned",
    "untested",
    "no guard",
    "nothing guards",
];

/// The text [`ABSENCE_CLAIM_PHRASES`] is matched against: up to 500
/// characters after an entry's own **last** `*Status*:` marker (the
/// same governing-status rule [`governing_status_token`] uses), cut
/// earlier at the next `*Priority*:` if one appears first. `None` if
/// the entry's body has no `*Status*:` marker at all -- the anchor
/// [`violations`] reports failing by name rather than treating as a
/// clean zero.
///
/// **The cap is load-bearing, not cosmetic** (the same shape as
/// `docs_scan`'s own `silent_default_window`): an unbounded window run
/// to the next entry's own marker crosses into whichever unrelated
/// aside, amendment, or historical quotation happens to follow a
/// heavily-amended entry's `*Status*:` line -- `NFR-A11Y-007`'s own
/// 44px-touch-target entry runs over 150 lines between its `*Status*:`
/// and its own `*Priority*:`, and without this cap a search across
/// that whole span finds `not verified` in a sentence about a WCAG
/// exception the entry's governing status says nothing about.
fn absence_claim_window(body: &str) -> Option<&str> {
    let marker = "*Status*:";
    let idx = body.rfind(marker)?;
    let start = idx + marker.len();
    let cap = (start + 500).min(body.len());
    let mut end = cap;
    while end < body.len() && !body.is_char_boundary(end) {
        end += 1;
    }
    let window = &body[start..end];
    Some(match window.find("*Priority*:") {
        Some(p) => &window[..p],
        None => window,
    })
}

/// Every requirement ID whose own [`absence_claim_window`] contains at
/// least one of [`ABSENCE_CLAIM_PHRASES`], in the order
/// [`requirement_entries`] finds them.
fn absence_claiming_ids(entries: &[ReqEntry]) -> Vec<&str> {
    entries
        .iter()
        .filter(|e| {
            absence_claim_window(&e.body).is_some_and(|w| {
                let low = w.to_ascii_lowercase();
                ABSENCE_CLAIM_PHRASES.iter().any(|p| low.contains(p))
            })
        })
        .map(|e| e.id.as_str())
        .collect()
}

/// Today's shortlist, pinned (`REQ-006`, 2026-11-03) -- every one read
/// by hand and found to be a resolved, historical mention, not a live
/// gap: `FR-TEAM-003`/`FR-TEAM-004`/`FR-PLAN-005`/`FR-CAL-005` carry
/// `REQ-001`'s own boilerplate parenthetical ("recorded Implemented
/// (untested) until 0.40.0") ahead of a status that is, in each case,
/// now backed by a named test; `FR-HLT-006`'s own correction narrative
/// quotes the exact wrong text it replaced (`` `Implemented
/// (untested —` ``); `FR-TEAM-005`'s carries the same boilerplate
/// ahead of `REQ-005`'s own two-test-split correction. **This list is
/// not a verdict that nothing here is a defect** -- it is a record of
/// what was already checked, so the next change to any of these six
/// is what the rule below actually watches for.
const KNOWN_ABSENCE_CLAIM_IDS: &[&str] = &[
    "FR-CAL-005",
    "FR-HLT-006",
    "FR-PLAN-005",
    "FR-TEAM-003",
    "FR-TEAM-004",
    "FR-TEAM-005",
];

/// Rule 3, over `requirements.md`'s own entries -- already walked for
/// rule (b) above, so no new population to collect.
fn absence_claim_violations(entries: &[ReqEntry]) -> Vec<String> {
    let mut out = Vec::new();
    if entries.is_empty() {
        out.push(
            "rule 3: requirement_entries found no FR-/NFR- entries in requirements.md -- has \
             the \"**ID — Title**\" marker shape changed?"
                .to_string(),
        );
        return out;
    }
    let found: BTreeSet<&str> = absence_claiming_ids(entries).into_iter().collect();
    let known: BTreeSet<&str> = KNOWN_ABSENCE_CLAIM_IDS.iter().copied().collect();
    for id in &found {
        if !known.contains(id) {
            out.push(format!(
                "rule 3: {id}'s governing *Status* clause now makes a coverage-absence claim \
                 this census does not know about -- check it against the test suite and the \
                 commit that pinned (or did not pin) it by hand, then add it to \
                 KNOWN_ABSENCE_CLAIM_IDS once checked"
            ));
        }
    }
    for id in &known {
        if !found.contains(id) {
            out.push(format!(
                "rule 3: {id} is in KNOWN_ABSENCE_CLAIM_IDS but its governing *Status* clause \
                 no longer matches any phrase in ABSENCE_CLAIM_PHRASES -- remove it from the \
                 census if the wording simply moved past the 500-character window, or leave it \
                 removed if the status itself was reworded"
            ));
        }
    }
    out
}

// =====================================================================
// `SPEC-003`: the one numeric-claim shape surveyed as a Shape B
// candidate. Not wired into `violations` -- see the module doc.
// =====================================================================

/// Every `` `name` ... (N tests) `` citation in `text`, in document
/// order: a backtick-quoted identifier followed, within a short span
/// that may cross one line break and may bold-wrap the digits, by `(N
/// tests)` or `(N test)`. Each tuple is `(name, n)`.
///
/// Deliberately narrow: this is the exact shape `requirements.md`
/// already uses for its own `*Acceptance*: \`crate\` (N tests)`
/// citations, not a general "count near an identifier" matcher. A
/// citation that drops the parenthetical count to continue a list --
/// *"`optimistic_lock` test crate (21 tests), `optimistic_lock_atomicity`
/// (14), `board_keyboard`, `confirmation`"* -- is not found by this
/// function; its own count was checked by hand for this round
/// (`cargo test --test optimistic_lock_atomicity -- --list`: 14,
/// matching) rather than taught to a parser for one occurrence.
pub(crate) fn test_count_citations(text: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(tick) = text[i..].find('`') {
        let name_start = i + tick + 1;
        let Some(name_end_rel) = text[name_start..].find('`') else {
            break;
        };
        let name_end = name_start + name_end_rel;
        let name = &text[name_start..name_end];
        if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            let after = &text[name_end + 1..];
            let window_end = (name_end + 1 + 60).min(bytes.len());
            let mut we = window_end;
            while we < bytes.len() && !text.is_char_boundary(we) {
                we += 1;
            }
            let window = &text[name_end + 1..we];
            if let Some(paren) = window.find('(') {
                let rest = &window[paren + 1..];
                let digits: String = rest
                    .trim_start_matches('*')
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if !digits.is_empty() {
                    let after_digits = &rest.trim_start_matches('*')[digits.len()..];
                    let after_digits = after_digits.trim_start_matches('*').trim_start();
                    if after_digits.starts_with("test") && !window[..paren].contains('`') {
                        // Nothing else between the name and the count --
                        // not a different identifier's own citation.
                        if let Ok(n) = digits.parse() {
                            out.push((name.to_string(), n));
                        }
                    }
                }
            }
            let _ = after;
        }
        i = name_end + 1;
    }
    out
}

#[cfg(test)]
mod tests;
