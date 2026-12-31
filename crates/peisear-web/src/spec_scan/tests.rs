use super::*;

fn only(v: Vec<String>, rule: &str) -> Vec<String> {
    v.into_iter()
        .filter(|m| m.starts_with(&format!("{rule}: ")))
        .collect()
}

fn real_input() -> Input {
    let root = repo_root();
    Input {
        maintained_docs: maintained_docs(),
        doc_comments: published_doc_comments(),
        requirements: fs::read_to_string(root.join("docs/specification/requirements.md"))
            .expect("read requirements.md"),
        external_design: fs::read_to_string(root.join("docs/specification/external-design.md"))
            .expect("read external-design.md"),
        workspace_version: workspace_version(),
    }
}

// ---------- rule 1: §10.N citations resolve to a real heading ----------

#[test]
fn heading_numbers_reads_the_maximal_digit_run() {
    let text = "### 10.4 Short\n\nprose\n\n### 10.47 Long\n";
    let h = heading_numbers(text);
    assert!(h.contains(&4));
    assert!(h.contains(&47));
    assert_eq!(h.len(), 2);
}

#[test]
fn heading_numbers_ignores_a_heading_not_at_the_start_of_the_line() {
    // Indented or quoted, never a real heading.
    let text = "> ### 10.4 Not a heading\n";
    assert!(heading_numbers(text).is_empty());
}

#[test]
fn section_citations_finds_every_occurrence_including_duplicates() {
    let text = "§10.20 is cited here and again, §10.20, and also §10.47.";
    assert_eq!(section_citations(text), vec![20, 20, 47]);
}

#[test]
fn section_citations_reads_the_maximal_digit_run_not_a_prefix() {
    // `§10.4` must not be read out of `§10.47`.
    let text = "see §10.47 for detail";
    assert_eq!(section_citations(text), vec![47]);
}

#[test]
fn a_dangling_citation_is_caught() {
    let input = Input {
        maintained_docs: vec![(
            "docs/specification/requirements.md".into(),
            "Cites §10.99 which does not exist. ### 10.1 Real heading\n".into(),
        )],
        doc_comments: vec![],
        requirements: "### 10.1 Real heading\n".into(),
        external_design: String::new(),
        workspace_version: String::new(),
    };
    let v = only(violations(&input), "rule 1");
    assert_eq!(
        v.len(),
        1,
        "expected exactly one rule 1 violation, got {v:?}"
    );
    assert!(v[0].contains("§10.99"));
}

#[test]
fn a_citation_with_a_real_heading_is_not_flagged() {
    let input = Input {
        maintained_docs: vec![(
            "docs/some-doc.md".into(),
            "See §10.1 for the history.\n".into(),
        )],
        doc_comments: vec![],
        requirements: "### 10.1 Real heading\n".into(),
        external_design: String::new(),
        workspace_version: String::new(),
    };
    assert!(only(violations(&input), "rule 1").is_empty());
}

#[test]
fn rule_1_is_scoped_to_docs_and_never_reaches_rfcs() {
    assert!(in_scope("docs/specification/requirements.md"));
    assert!(!in_scope(
        "docs/specification/history/peisear-0.19.1-requirements-en.md"
    ));
    assert!(!in_scope("rfcs/handoffs/some-round/SOME-001-a-handoff.md"));
    assert!(!in_scope("rfcs/accepted/018-some-rfc.md"));
}

#[test]
fn rule_1_is_green_on_the_real_tree_for_every_heading_that_exists() {
    // Every citation to a number that DOES have a ### 10.N heading must
    // never be flagged -- the positive half of rule 1, proven against
    // the real tree rather than only a synthetic Input.
    let input = real_input();
    let headings = heading_numbers(&input.requirements);
    let v = only(violations(&input), "rule 1");
    for m in &v {
        let n: u32 = m
            .split("§10.")
            .nth(1)
            .and_then(|s| s.split(',').next())
            .and_then(|s| {
                s.trim_end_matches(|c: char| !c.is_ascii_digit())
                    .parse()
                    .ok()
            })
            .expect("violation names a number");
        assert!(
            !headings.contains(&n),
            "{m} names a number that does have a heading"
        );
    }
}

/// `SPEC-001` round 2: the thirteen `docs/` citations to `§10.20`,
/// `§10.22`, `§10.23` and `§10.24` that round 1 found and the
/// architect's own review resolved -- all four were real, already-
/// closed defects recorded only in `requirements.md`'s own older
/// compact `§10.N | description | status` table, never promoted to
/// the `### 10.N` heading convention every neighbouring number
/// eventually received. Promoted (content kept to what the table row
/// and its own citing sentences already said, per the review's own
/// budget), so rule 1 asserts clean now rather than naming a known,
/// bounded, pending set -- the claim round 1 could not honestly make.
#[test]
fn rule_1_is_clean_on_the_real_tree() {
    let input = real_input();
    let v = only(violations(&input), "rule 1");
    assert!(v.is_empty(), "rule 1 found real dangling citations: {v:?}");
}

// ---------- rule 1's own excluded population: rfcs/, counted not enforced ----------

/// `SPEC-001` §3: `rfcs/` is out of rule 1's scope entirely, so a
/// dangling `§10.N` citation inside a closed handoff is a historical
/// fact to count, not a live defect this rule asserts against. This
/// names the population and its count rather than only excluding it
/// silently -- `§10.36`'s own shape for a scope decision that hides
/// what it scoped out. Walks `rfcs/` directly (not through `in_scope`,
/// which already says no to every path under it) to measure the
/// excluded population on its own terms.
///
/// **Excludes this very series' own handoff directory**
/// (`050-the-specification-checks-itself/`), for the same reason rule
/// 2's own doc comment cannot cite a literal four-digit example: a
/// document describing the citation pattern in prose, to scope this
/// round, inevitably contains the same literal numbers as examples --
/// measured directly, first without this exclusion: the naive count
/// was **11**, not the expected 3, entirely from `SPEC-001`'s own
/// table and this series' own `README.md` both describing the
/// population rather than citing the numbers. Not yet closed history
/// either way -- this round is still open -- so excluding it is not
/// the shipped-history precedent rule 1 itself relies on; it is
/// simply not part of what the census was ever about.
///
/// **`PLC-003` (series `065`): 3 -> 4.** `rfcs/handoffs/065-the-colours-
/// no-class-writes/PLC-003-...md:120` cites `§10.23` once, a closed
/// handoff's own historical fact rather than a live defect (the same
/// reason rule 1 does not run over `rfcs/` at all) -- population
/// changed, so the recorded count moves with it, per this test's own
/// doc comment.
///
/// **4 -> 5 at the `0.67.0` candidate, and the second move in two
/// commits, both the architect's.** `REL-0.67.0-release-candidate.md`
/// cites `§10.23` for the same historical fact (`app.css`'s own stale
/// CDN comment, stale since `0.32.0`). Re-derived by hand rather than
/// incremented: three historical citations
/// (`011`'s candidate and `013`'s `LAYOUT-003` for `§10.24`, `014`'s
/// candidate for `§10.23`) plus those two -- five.
///
/// **`EDG-003` (`§10.63`): this count now shares `docs_scan` rule 5's
/// own exclusion of `rfcs/handoffs/`** (execution records, not
/// documentation) — the disagreement between the two scans' own
/// populations that reddened `main` twice at `0.67.0`, named above as
/// a candidate rather than worked around. The old filter (dropping
/// only `rfcs/handoffs/050-the-specification-checks-itself/`, this
/// series' own self-referential prose) is now redundant — it names a
/// subdirectory of `rfcs/handoffs/`, which the new filter already
/// drops wholesale — and is removed rather than kept beside it.
///
/// **5 -> 0.** Every one of the five citations this test's own history
/// recorded (`011`'s and `014`'s release candidates, `013`'s
/// `LAYOUT-003`, `PLC-003`'s own handoff, `0.67.0`'s own release
/// candidate) lived inside `rfcs/handoffs/` — re-walked by hand against
/// the remaining population (`rfcs/accepted/`, `rfcs/done/`,
/// `rfcs/README.md`) to confirm zero, not assumed from the arithmetic.
/// **Stated as the record it is, not deleted**: a dangling-citation
/// count of zero inside the two scans' now-shared population is still
/// a fact worth re-deriving the next time either scope changes, the
/// same reasoning `§10.36` gives for every other counted-not-enforced
/// population in this file.
#[test]
fn rfcs_citations_to_the_four_numbers_are_counted_not_enforced() {
    let root = repo_root();
    let mut files = Vec::new();
    walk_markdown_unfiltered(&root, &root.join("rfcs"), &mut files);
    files.retain(|(path, _)| !path.starts_with("rfcs/handoffs/"));
    let dangling: BTreeSet<u32> = [20, 22, 23, 24].into_iter().collect();
    let mut count = 0usize;
    for (_, text) in &files {
        for n in section_citations(text) {
            if dangling.contains(&n) {
                count += 1;
            }
        }
    }
    assert_eq!(
        count, 0,
        "SPEC-001 §3's own measured count of dangling-number citations inside rfcs/, now \
         sharing docs_scan rule 5's own exclusion of rfcs/handoffs/ (EDG-003, §10.63) -- a \
         historical record, not enforced; update this count only if the real population changed"
    );
}

fn walk_markdown_unfiltered(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk_markdown_unfiltered(root, &p, out);
        } else if p.extension().is_some_and(|e| e == "md")
            && let Ok(text) = fs::read_to_string(&p)
        {
            let rel = p
                .strip_prefix(root)
                .expect("under root")
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, text));
        }
    }
}

// ---------- rule 2: no four-digit RFC 0NNN reference outside history/ ----------

#[test]
fn four_digit_rfc_citations_matches_exactly_four_digits() {
    assert_eq!(four_digit_rfc_citations("RFC 0017 is old"), vec!["0017"]);
    assert!(four_digit_rfc_citations("RFC 018 is current").is_empty());
    assert!(four_digit_rfc_citations("RFC 00175 is five digits, not four").is_empty());
}

#[test]
fn a_four_digit_reference_in_a_maintained_doc_is_caught() {
    let input = Input {
        maintained_docs: vec![(
            "docs/some-doc.md".into(),
            "See RFC 0017 for the history.\n".into(),
        )],
        doc_comments: vec![],
        requirements: String::new(),
        external_design: String::new(),
        workspace_version: String::new(),
    };
    let v = only(violations(&input), "rule 2");
    assert_eq!(
        v.len(),
        1,
        "expected exactly one rule 2 violation, got {v:?}"
    );
    assert!(v[0].contains("RFC 0017"));
}

#[test]
fn a_four_digit_reference_in_a_published_doc_comment_is_caught() {
    let input = Input {
        maintained_docs: vec![],
        doc_comments: vec![(
            "crates/peisear-core/src/lib.rs".into(),
            "//! See RFC 0017.\n".into(),
        )],
        requirements: String::new(),
        external_design: String::new(),
        workspace_version: String::new(),
    };
    let v = only(violations(&input), "rule 2");
    assert_eq!(
        v.len(),
        1,
        "expected exactly one rule 2 violation, got {v:?}"
    );
}

#[test]
fn rule_2_is_green_on_the_real_tree() {
    // SPEC-001 §4: the four-digit form appears 43 times, every one of
    // them inside docs/specification/history/, which rule 1's own
    // `in_scope` already excludes -- this is the rule that is "green
    // today, which is the problem" until it has been seen to fail.
    let input = real_input();
    let v = only(violations(&input), "rule 2");
    assert!(
        v.is_empty(),
        "rule 2 found real four-digit citations: {v:?}"
    );
}

// ---------- SPEC-002: entry parsing and the governing status ----------

#[test]
fn requirement_entries_stops_at_the_next_heading_not_only_the_next_marker() {
    // The heading-to-heading split artefact (`NFR-CMP-006`, documented at
    // requirements.md:6360-6400): a status-labelled line that belongs to
    // a non-entry section after the last entry in a group must not be
    // folded into that entry just because no further `**ID**` marker
    // appears before it.
    let text = "**NFR-X-001 — Title**\nBody. *Status*: Implemented.\n\n## 6. Next section\n\n*Status*: Not defined.\n";
    let entries = requirement_entries(text);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].status_token.as_deref(), Some("Implemented"));
}

#[test]
fn requirement_entries_handles_an_area_segment_containing_a_digit() {
    // Trap 1: `(FR|NFR)-[A-Z]+-[0-9]+` matches none of these. The real
    // parser splits on the last `-` before the numeric id, never on a
    // character class over the area segment.
    let text = "**NFR-A11Y-002 — Title**\n*Status*: Implemented.\n";
    let entries = requirement_entries(text);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].area, "A11Y");
    assert_eq!(entries[0].id, "NFR-A11Y-002");
}

#[test]
fn governing_status_token_is_the_last_one_in_the_body_not_the_first() {
    // `FR-NAV-003`'s own shape: an early status superseded by a later
    // correction, in the same entry body.
    let text = "**FR-X-001 — Title**\n*Status*: **Met at 0.46.0**.\nSome correction narrative.\n*Status*: Implemented. *Priority*: P2.\n";
    let entries = requirement_entries(text);
    assert_eq!(entries[0].status_token.as_deref(), Some("Implemented"));
}

#[test]
fn governing_status_token_matches_known_multi_word_tokens_before_falling_back() {
    assert_eq!(
        governing_status_token("*Status*: Not implemented — Phase E."),
        Some("Not implemented".to_string())
    );
    assert_eq!(
        governing_status_token("*Status*: **Met at 0.44.0**."),
        Some("Met at".to_string())
    );
    assert_eq!(
        governing_status_token("*Status*: Deferred."),
        Some("Deferred".to_string())
    );
}

/// `STAT-001` (`067`): a multi-status entry whose earlier line carries
/// no `superseded` marker before the next one is caught by name —
/// planted with a synthetic entry, the same "no real file" shape this
/// module's own doc comment says every rule here is built for, rather
/// than a scratch worktree.
#[test]
fn an_unmarked_superseded_status_is_caught() {
    let text = "**FR-X-001 — Title**\n*Status*: **Met at 0.46.0**.\nSome correction narrative.\n*Status*: Implemented. *Priority*: P2.\n";
    let entries = requirement_entries(text);
    let unmarked = unmarked_superseded_statuses(&entries);
    assert_eq!(unmarked, vec!["FR-X-001".to_string()]);
}

/// The same shape, marked — the guard reports nothing once the earlier
/// line carries the word, confirming the positive direction rather
/// than only the failing one.
#[test]
fn a_marked_superseded_status_is_not_caught() {
    let text = "**FR-X-001 — Title**\n*Status*: **Met at 0.46.0** (superseded below).\nSome correction narrative.\n*Status*: Implemented. *Priority*: P2.\n";
    let entries = requirement_entries(text);
    assert!(unmarked_superseded_statuses(&entries).is_empty());
}

/// `STAT-001`'s own population on the real tree: the three entries this
/// round found and marked (`FR-NAV-003`, `NFR-REL-009`, `NFR-REL-010`),
/// run **after** the edit, not before.
#[test]
fn every_superseded_status_line_is_marked_on_the_real_tree() {
    let input = real_input();
    let entries = requirement_entries(&input.requirements);
    let unmarked = unmarked_superseded_statuses(&entries);
    assert!(
        unmarked.is_empty(),
        "these entries carry more than one *Status*: line and at least one earlier \
         occurrence is not marked 'superseded' before the next one -- a reader going \
         top-down will stop at a status that is not the governing one:\n{}",
        unmarked
            .iter()
            .map(|id| format!("  {id}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn requirement_entries_is_184_on_the_real_tree() {
    // SPEC-002 §1: 99 FR + 71 NFR, matching Appendix A's own totals --
    // the population this whole round's checks depend on.
    //
    // 0.59.0: 168 -> 169, NFR-CMP-007 added on the owner's decision of
    // 2026-10-31. 0.61.0: 169 -> 170, NFR-A11Y-012 added with `FLOW-002`
    // (a page title names the page and the product), which this
    // assertion caught before Appendix A's own rule b did -- the same
    // order as last time. This assertion is why that addition could not land
    // quietly: it is the population assertion §10.36 exists to require,
    // and it went red before Appendix A's own rules did. Change it only
    // alongside a counted change to the specification itself.
    //
    // 0.72.0: 171 -> 173, FR-AUTH-006 (password change, Specified) and
    // FR-AUTH-007 (password reset, Deferred) added on the owner's
    // acceptance of RFC 025, 2026-11-27 -- the first entries in this
    // document sourced from an RFC since RFC 001, and the first new FR
    // numbers since the baseline. Renamed rather than silently
    // re-numbered, the same way migrate_reaches_version_24 was at 0.71.0:
    // a guard whose name states a population must say which one.
    // It went red first again, before Appendix A's rule b, which is the
    // third consecutive time that order has held.
    //
    // 0.73.0: 173 -> 174, NFR-REL-012 (a running instance states its
    // version, Specified) added on the owner's acceptance of RFC 026,
    // 2026-12-01 -- the second RFC-sourced addition in two releases, and
    // the first new NFR number since NFR-A11Y-012. Renamed with the
    // count, same rule as every change above: a guard whose name states
    // a population must say which one.
    //
    // 0.77.0: 174 -> 175, NFR-CMP-008 (Persistent state on the MariaDB
    // backend) added by `MDB-009`, on the trigger `NFR-CMP-004`'s own
    // `§6.5` amendment set at `REL-0.75.0` and `MDB-002` fired on
    // 2026-12-07 -- the sibling-entry shape `NFR-CMP-007` itself set as
    // precedent, decided by the owner's 2026-12-07 re-authorization of
    // the `0.77.0` ROADMAP row -- a row authorization and not the cut,
    // which `0.77.0` had not yet reached when this was decided (it was
    // tagged on 2026-12-08; tense corrected at the `0.78.0` cut, where
    // the original parenthetical's "has not been cut" had become false
    // while the distinction it exists to draw had not) -- rather than
    // left as the open question `MDB-002` named it. Renamed with the
    // count, same rule as every change above.
    //
    // 0.78.0 (series 076): 175 -> 176, NFR-CONC-008 (stated, equal
    // transaction isolation) added by `ISO-001`, on the owner's
    // 2026-12-08 acceptance of `RFC 031`. Renamed with the count, same
    // rule as every change above.
    //
    // 0.78.0 (series 076): 176 -> 177, NFR-CONC-009 (contention has one
    // answer) added by `ISO-003`, on the same 2026-12-08 acceptance of
    // `RFC 031`. Renamed with the count, same rule as every change
    // above.
    //
    // 0.78.0 (series 076): 177 -> 178, NFR-SEC-008 (no credential in
    // argv in a documented procedure) added by `BAK-001`, on the
    // owner's 2026-12-08 acceptance of `RFC 032`. Renamed with the
    // count, same rule as every change above.
    //
    // 0.78.0 (series 076): 178 -> 179, NFR-REL-013 (every documented
    // backup procedure is proved) added by `BAK-002`, on the same
    // 2026-12-08 acceptance of `RFC 032`. Renamed with the count,
    // same rule as every change above.
    //
    // 0.79.0 (series 079): 179 -> 181, FR-COM-001 (issue conversation)
    // and FR-COM-002 (removal, by its author, with current write
    // access) added by `COM-004`, on the owner's 2026-12-10 acceptance
    // of `RFC 034`. The first new *area* this population has ever
    // gained, not only new entries in an existing one -- `COM-001`
    // through `COM-003` shipped and are tested before either entry was
    // transcribed, so both open at `Implemented`, not `Specified`.
    // Renamed with the count, same rule as every change above.
    //
    // 0.80.0 (series 081): 181 -> 182, NFR-SEC-009 (secrets are not
    // printable) added by `RED-003`, on the owner's 2026-12-13
    // acceptance of `RFC 037`. Renamed with the count, same rule as
    // every change above.
    //
    // 0.88.0 (series 091): 182 -> 184, FR-COM-003 (a comment may carry
    // a question state) and FR-COM-004 (closing a question is
    // explicit, and names how) added by `QST-005`, on the owner's
    // 2026-12-30 acceptance of `RFC 050`. Renamed with the count, same
    // rule as every change above.
    let input = real_input();
    let entries = requirement_entries(&input.requirements);
    assert_eq!(entries.len(), 184, "expected 106 FR + 78 NFR entries");
    assert_eq!(
        entries.iter().filter(|e| e.id.starts_with("FR-")).count(),
        106
    );
    assert_eq!(
        entries.iter().filter(|e| e.id.starts_with("NFR-")).count(),
        78
    );
}

// ---------- SPEC-002 vocabulary: every real entry maps to a known column ----------

/// Closes `SPEC-002` §3: every one of the register's own entries'
/// governing status has a leading token this rule recognises, and that token maps
/// to one of Appendix A's five columns. Planted by construction -- an
/// entry with no recognised token is exactly what `rule vocab:` reports,
/// proven on the real tree rather than only in the synthetic case above.
#[test]
fn every_real_entry_s_governing_status_is_in_the_closed_vocabulary() {
    let input = real_input();
    let v = only(appendix_violations(&input.requirements), "rule vocab");
    assert!(v.is_empty(), "unmapped or missing status tokens: {v:?}");
}

#[test]
fn an_entry_with_an_unrecognised_status_token_is_caught() {
    let text = "**FR-X-001 — Title**\n*Status*: Experimental.\n";
    let v = only(appendix_violations(text), "rule vocab");
    assert_eq!(v.len(), 1);
    assert!(v[0].contains("FR-X-001"));
}

// ---------- SPEC-002 Trap 1: the rule asserts the population it examined ----------

#[test]
fn a_new_area_segment_outside_the_known_census_is_reported_not_silently_dropped() {
    let text = "**NFR-ZZZ-001 — Title**\n*Status*: Implemented.\n";
    let v = only(appendix_violations(text), "rule b");
    assert!(
        v.iter().any(|m| m.contains("ZZZ")),
        "a new area segment must be named, not silently excluded: {v:?}"
    );
}

#[test]
fn known_area_census_is_exactly_26_segments() {
    // 25 -> 26 at `COM-004`: `FR-COM` (`Issue conversation`), the
    // first new area segment since this census existed, added with
    // `FR-COM-001`/`-002` on the owner's acceptance of `RFC 034`.
    assert_eq!(FR_AREAS.len(), 17);
    assert_eq!(NFR_AREAS.len(), 9);
    assert_eq!(AREA_NAMES.len(), 26);
}

// ---------- SPEC-002 rule (a): Appendix A's own arithmetic ----------

#[test]
fn appendix_a_rows_reads_both_divergent_cell_shapes() {
    // Health's own "1 (+1 unimplemented)" cell sums to 2; a plain
    // "2 unimplemented" cell (Privacy's) sums to 2 as well.
    let text = "## Appendix A\n\n| Area | Total | Implemented | Partial | Specified | Deferred | Divergent |\n|---|---|---|---|---|---|---|\n| Health | 9 | 5 | 2 | — | — | 1 (+1 unimplemented) |\n| Privacy | 8 | 6 | — | — | — | 2 unimplemented |\n\n## Appendix B\n";
    let rows = appendix_a_rows(text);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].cells, [9, 5, 2, 0, 0, 2]);
    assert_eq!(rows[1].cells, [8, 6, 0, 0, 0, 2]);
}

#[test]
fn a_row_whose_columns_do_not_sum_to_its_total_is_caught() {
    // `§10`'s own first row: two compensating cell errors leave the
    // total looking right unless every cell is read, not only recomputed from the total.
    let text = "## Appendix A\n\n| Area | Total | Implemented | Partial | Specified | Deferred | Divergent |\n|---|---|---|---|---|---|---|\n| Authentication | 5 | 6 | — | — | — | — |\n| **Functional total** | **5** | **6** | **0** | **0** | **0** | **0** |\n\n## Appendix B\n";
    let v = only(appendix_violations(text), "rule a");
    assert!(
        v.iter().any(|m| m.contains("Authentication")),
        "expected the row's own arithmetic to be caught: {v:?}"
    );
}

#[test]
fn a_grand_total_not_matching_its_member_rows_is_caught() {
    let text = "## Appendix A\n\n| Area | Total | Implemented | Partial | Specified | Deferred | Divergent |\n|---|---|---|---|---|---|---|\n| Authentication | 5 | 5 | — | — | — | — |\n| **Functional total** | **9** | **9** | **0** | **0** | **0** | **0** |\n\n## Appendix B\n";
    let v = only(appendix_violations(text), "rule a");
    assert!(
        v.iter().any(|m| m.contains("Functional total")),
        "expected the grand total's own mismatch against its one member row to be caught: {v:?}"
    );
}

#[test]
fn rule_a_is_green_on_the_real_tree() {
    let input = real_input();
    let v = only(appendix_violations(&input.requirements), "rule a");
    assert!(
        v.is_empty(),
        "Appendix A's own arithmetic does not sum: {v:?}"
    );
}

// ---------- SPEC-002 rule (b): the table against the entries ----------

#[test]
fn a_real_entry_count_disagreeing_with_the_table_is_caught() {
    let text = "## Appendix A\n\n| Area | Total | Implemented | Partial | Specified | Deferred | Divergent |\n|---|---|---|---|---|---|---|\n| Authentication | 1 | 1 | — | — | — | — |\n\n## Appendix B\n\n**FR-AUTH-001 — A**\n*Status*: Implemented.\n**FR-AUTH-002 — B**\n*Status*: Implemented.\n";
    let v = only(appendix_violations(text), "rule b");
    assert!(
        v.iter()
            .any(|m| m.contains("Authentication") && m.contains("2 real entries")),
        "expected the per-area entry count mismatch: {v:?}"
    );
}

/// `SPEC-004`: the nine areas `SPEC-002` found rule (b) disagreeing
/// on are re-derived from their own entries and the table rewritten to
/// match -- `NFR-A11Y-009` corrected to `Deferred` first, which is why
/// Accessibility needed no cell change, only the entry fix. Both grand
/// totals recomputed from their sixteen/nine member rows, not adjusted
/// by the deltas (`§10`'s own first row: two compensating cell errors
/// left a total looking right). Rule (b) is now clean on the real
/// tree -- the same flip `SPEC-001` round 2 made for rule 1, once a
/// known, bounded violation set had an authorised fix rather than an
/// open escalation.
#[test]
fn rule_b_is_clean_on_the_real_tree() {
    let input = real_input();
    let v = only(appendix_violations(&input.requirements), "rule b");
    assert!(
        v.is_empty(),
        "rule b found real table/entry disagreements: {v:?}"
    );
}

// ---------- the 24 numbers in both the compact register and the full heading ----------

/// `SPEC-001` §1a / `SPEC-002` §3a, carried forward and closed here as
/// "record, do not build a second checker": `requirements.md` has 45
/// `### 10.N` heading entries and (pre-`SPEC-001` round 2) 28 rows in an
/// older compact register, 24 numbers in both. The two forms use
/// unrelated vocabularies -- the compact register's own values are
/// `Closed` / `Open` / `Closed in tree`, nothing like the `FR`/`NFR`
/// status columns this round's vocabulary closes -- so there is no
/// cheap reuse of `status_column` or `governing_status_token` for it;
/// a second parser and a second mapping would have to be built and
/// maintained for a population this round was not asked to restructure.
/// **Left as a known, unchecked, named population**: 24 `§10.N` numbers
/// whose compact-register row and full-heading entry could disagree on
/// status with nothing here to notice. Whoever retires the duplication
/// (folding the compact register into the heading form, or vice versa)
/// removes the gap by removing one of the two homes, not by building a
/// third rule to compare them.
#[test]
fn the_24_dual_register_numbers_are_a_recorded_not_a_checked_population() {
    // Not a behavioural assertion -- this test exists so the doc comment
    // above has a place to live next to the code it describes, per this
    // rule's own standing requirement that every rule's gaps are written
    // down where a reader will find them.
}

#[test]
fn rule_2_is_green_on_the_real_tree_regression_guard_for_spec_002_edits() {
    // SPEC-002 touched requirements.md's own §10.20 entry (§3b) and
    // added no new RFC 0NNN-shaped text; re-run alongside the new rules
    // so a regression in either shows up in the same suite.
    let input = real_input();
    assert!(only(violations(&input), "rule 2").is_empty());
}

// ---------- REQ-006: rule 3, the absence-claim census ----------

#[test]
fn absence_claim_window_is_capped_and_stops_at_priority() {
    let body = "*Status*: Implemented. *Priority*: P1.";
    assert_eq!(absence_claim_window(body), Some(" Implemented. "));

    let long_tail = format!("*Status*: Implemented.{}", "x".repeat(600));
    let w = absence_claim_window(&long_tail).unwrap();
    assert_eq!(w.len(), 500);

    assert_eq!(absence_claim_window("no marker here"), None);
}

#[test]
fn rule_3_is_clean_on_the_real_tree() {
    let input = real_input();
    let v = only(violations(&input), "rule 3");
    // Names what changed, like `rule_1`/`rule_b`'s own real-tree tests
    // above: this rule exists to tell a contributor *which* entry's
    // status moved, and a bare `is_empty()` reported only that one had.
    assert!(
        v.is_empty(),
        "rule 3 found absence-claim membership changes: {v:?}"
    );
}

/// `REQ-006` `§3`: seen red the first way -- a status that newly makes
/// a coverage-absence claim. **Built inside the entry it mutates**
/// (`FR-NAV-001`'s own Acceptance-plus-Status sentence, replaced as one
/// unique unit), not anchored on a neighbouring entry's own heading --
/// `QS-002`'s own lesson, named in this round's handoff `§3`, applied
/// from the start rather than found the hard way a second time.
#[test]
fn rule_3_catches_a_new_absence_claiming_status() {
    let mut input = real_input();
    // Re-anchored 2026-11-04 by the architect, whose own `FR-NAV-001`
    // amendment (`NAV-001`) rewrote the sentence this plant used to
    // replace -- and this test said so by name, `left: 0, right: 1`,
    // rather than silently planting nothing. That is the property
    // `REQ-006` `§3` asked for, working against the architect on its
    // first day. **The standing fragility is the literal itself**: any
    // status amendment can invalidate it, and statuses are the
    // most-amended lines in this document. Deriving the anchor instead
    // of hardcoding it is a candidate, recorded in `ROADMAP.md`.
    let before = "*Source*: `KICK \u{a7}3.4`. *Status*: Implemented. *Priority*: P0.";
    let after = "*Source*: `KICK \u{a7}3.4`. *Status*: Implemented, no test pins the binding rule. *Priority*: P0.";
    assert_eq!(
        input.requirements.matches(before).count(),
        1,
        "the plant's own anchor must be unique in the real file"
    );
    input.requirements = input.requirements.replacen(before, after, 1);
    let v = only(violations(&input), "rule 3");
    assert!(
        v.iter()
            .any(|m| m.contains("NFR-SEC-001") && m.contains("does not know about")),
        "got {v:?}"
    );
}

/// `REQ-006` `§3`: seen red the other way -- breaking this rule's own
/// anchor (every `**ID — Title**` marker) must report the lookup
/// failing, not report zero claims having examined nothing.
#[test]
fn rule_3_reports_rather_than_silently_skips_when_its_anchor_breaks() {
    let input = Input {
        maintained_docs: vec![],
        doc_comments: vec![],
        requirements: "No entry markers anywhere in this text at all.\n".to_string(),
        external_design: String::new(),
        workspace_version: String::new(),
    };
    let v = only(violations(&input), "rule 3");
    assert!(
        v.iter().any(|m| m.contains("found no FR-/NFR- entries")),
        "got {v:?}"
    );
}

/// The census is bidirectional: a known entry whose status is reworded
/// past the point of matching any phrase must be noticed, not silently
/// dropped from the list as if it had never been there.
#[test]
fn rule_3_notices_a_known_entry_leaving_the_census() {
    let entries = vec![ReqEntry {
        id: "FR-CAL-005".to_string(),
        area: "CAL".to_string(),
        status_token: Some("Implemented".to_string()),
        body: "*Status*: Implemented, pinned by a real test now. *Priority*: P1.".to_string(),
    }];
    let v = only(absence_claim_violations(&entries), "rule 3");
    assert!(
        v.iter()
            .any(|m| m.contains("FR-CAL-005") && m.contains("no longer matches")),
        "got {v:?}"
    );
}

// ---------- SPEC-003: the one population surveyed as a Shape B candidate ----------

#[test]
fn test_count_citations_finds_both_bold_and_plain_counts_across_a_line_break() {
    let text = "*Acceptance*: `view_state` test crate (5 tests), more.\n`x` test crate (**21**\ntests), `y` (4 tests).";
    let v = test_count_citations(text);
    assert_eq!(
        v,
        vec![
            ("view_state".to_string(), 5),
            ("x".to_string(), 21),
            ("y".to_string(), 4),
        ]
    );
}

/// `SPEC-003` §2: surveying `requirements.md`'s own numeric claims found
/// one narrow, recurring, already-in-use citation shape that is cheaply
/// and precisely checkable -- `` `name` ... (N tests) `` beside an
/// `*Acceptance*:` line, naming how many tests in a given integration
/// test binary back a requirement. **Three of these eight citations are
/// currently wrong** (`view_state` read 5, is 9; `aggregate_privacy`
/// read 12, is 13; `optimistic_lock` read 21, is 22 -- all three
/// verified with `cargo test --test <name> -- --list`, never a grep
/// over `#[test]`, and all three fixed in `requirements.md` directly as
/// part of this round). This test asserts the population this round
/// examined, so a ninth citation added later is noticed rather than
/// silently missed by a stale list.
///
/// **`FLOW-001` (`059`): both `undo_toast_attachment_scan` citations
/// moved 4 → 8** -- this round's own four new pause/resume tests, the
/// CI step that parses this test's own stdout caught the drift before
/// a human did (`cargo test -p peisear-web --test
/// undo_toast_attachment_scan -- --list`: 8), and this pin is updated
/// to match rather than the citation left stale.
///
/// **`FLOW-001` round 2: both citations moved 8 → 12** -- the round's
/// own four new tests pinning the two resume guards
/// (`resumeIfFocusNotInside`/`resumeIfPointerNotOver`), checked against
/// the runner *before* pushing this time (round 1's own §6 finding).
///
/// **`VIEW-003` (`060`): both citations moved 12 → 4** -- the toast
/// `undo_toast_attachment_scan` pinned is gone, replaced with a
/// relocatable live region, and the eight tests for the five-second
/// auto-remove timer's pause/resume behaviour went with the timer they
/// described rather than being ported to describe nothing. Checked
/// against the runner (`cargo test -p peisear-web --test
/// undo_toast_attachment_scan -- --list`: 4) before pushing.
///
/// **`FOCUS-001` (`060`): both citations moved 4 → 9** -- five new
/// tests backstopping the focus-restoration ladder `VIEW-003` deleted
/// and `FOCUS-001` restored (a source scan can see the restore call
/// exists; it cannot see where focus lands, which is
/// `drag-outcome-gate.mjs`'s own fourth property instead). Checked
/// against the runner (`cargo test -p peisear-web --test
/// undo_toast_attachment_scan -- --list`: 9) before pushing.
#[test]
fn test_count_citations_population_is_exactly_these_eight() {
    let input = real_input();
    let v = test_count_citations(&input.requirements);
    assert_eq!(
        v,
        vec![
            ("view_state".to_string(), 9),
            ("issue_edit_url".to_string(), 3),
            ("undo_toast_attachment_scan".to_string(), 9),
            ("aggregate_privacy".to_string(), 13),
            ("optimistic_lock".to_string(), 23),
            ("updated_at_authority".to_string(), 4),
            ("chart_equivalence".to_string(), 5),
            ("undo_toast_attachment_scan".to_string(), 9),
        ]
    );
}

/// `SPEC-005`: the CI step's own source of the cited counts. Run with
/// `--nocapture --exact`, this prints one `SPEC-005-CITATION <name>
/// <n>` line per citation `test_count_citations` finds in the real
/// `requirements.md` -- `spec_scan::test_count_citations` is the one
/// definition of the citation shape; the CI step parses this test's
/// stdout rather than re-implementing that pattern in shell. Asserts
/// nothing itself (the comparison happens in the step, against each
/// binary's own `cargo test -- --list`) -- a deliberately unusual
/// shape for a `#[test]`, chosen over a new public API or a second
/// parser per `SPEC-005` §6.
#[test]
fn print_test_count_citations_for_ci() {
    let input = real_input();
    for (name, n) in test_count_citations(&input.requirements) {
        println!("SPEC-005-CITATION {name} {n}");
    }
}

// ---------- SPEC-006: rule 4, external-design.md's first reader ----------

#[test]
fn covers_release_reads_the_first_backtick_quoted_token() {
    let text = "**Document status**: Baseline\n**Covers release**: `0.75.0` (amended)\n";
    assert_eq!(covers_release(text), Some("0.75.0"));
}

#[test]
fn covers_release_is_none_without_the_field() {
    assert_eq!(covers_release("No such field here.\n"), None);
}

#[test]
fn covers_release_is_none_when_the_value_is_not_backtick_quoted() {
    let text = "**Covers release**: 0.75.0 (not quoted)\n";
    assert_eq!(covers_release(text), None);
}

#[test]
fn a_mismatched_covers_release_is_caught() {
    let v = covers_release_violations(
        "docs/some-doc.md",
        "**Covers release**: `0.72.0` (stale)\n",
        "0.75.0",
    );
    assert_eq!(v.len(), 1);
    assert!(v[0].contains("docs/some-doc.md"));
    assert!(v[0].contains("`0.72.0`"));
    assert!(v[0].contains("`0.75.0`"));
}

#[test]
fn a_missing_covers_release_field_is_caught() {
    let v = covers_release_violations("docs/some-doc.md", "Nothing here.\n", "0.75.0");
    assert_eq!(v.len(), 1);
    assert!(v[0].contains("has no Covers release field"));
}

#[test]
fn a_matching_covers_release_is_not_flagged() {
    let v = covers_release_violations(
        "docs/some-doc.md",
        "**Covers release**: `0.75.0` (current)\n",
        "0.75.0",
    );
    assert!(v.is_empty());
}

/// The historical catch record `SPEC-006` §2 reports, re-derived here
/// rather than taken on trust: `requirements.md` drifted to `0.72.0` for
/// two releases running while `external-design.md` stayed correct. Reads
/// each file from its own tag with `git show <tag>:<path>`, the same
/// local, no-network read every other scan in this module already makes.
#[test]
fn rule_4_catch_record_matches_real_history() {
    fn at_tag(tag: &str, path: &str) -> String {
        let out = std::process::Command::new("git")
            .arg("show")
            .arg(format!("{tag}:{path}"))
            .current_dir(repo_root())
            .output()
            .expect("run git show");
        assert!(out.status.success(), "git show {tag}:{path} failed");
        String::from_utf8(out.stdout).expect("utf8")
    }
    let cases = [
        ("0.72.0", "0.72.0", "0.72.0", true, true),
        ("0.73.0", "0.73.0", "0.72.0", false, true),
        ("0.74.0", "0.74.0", "0.72.0", false, true),
        ("0.75.0", "0.75.0", "0.75.0", true, true),
    ];
    for (tag, workspace, expected_req, req_pass, design_pass) in cases {
        let req = at_tag(tag, "docs/specification/requirements.md");
        let design = at_tag(tag, "docs/specification/external-design.md");
        assert_eq!(
            covers_release(&req),
            Some(expected_req),
            "tag {tag}: requirements.md's own Covers release"
        );
        assert_eq!(
            covers_release_violations("requirements.md", &req, workspace).is_empty(),
            req_pass,
            "tag {tag}: requirements.md rule 4 pass/fail"
        );
        assert_eq!(
            covers_release_violations("external-design.md", &design, workspace).is_empty(),
            design_pass,
            "tag {tag}: external-design.md rule 4 pass/fail"
        );
    }
}

#[test]
fn rule_4_is_clean_on_the_real_tree() {
    let input = real_input();
    let v = only(violations(&input), "rule 4");
    assert!(v.is_empty(), "got {v:?}");
}

#[test]
fn workspace_version_reads_the_real_cargo_toml() {
    let v = workspace_version();
    assert!(
        v.split('.').count() == 3 && v.chars().all(|c| c.is_ascii_digit() || c == '.'),
        "got {v:?}"
    );
}

// ---------- APX-001: rule 5, Appendix C must hold a row for the ----------
// ---------- workspace version -------------------------------------------

#[test]
fn appendix_c_has_row_for_finds_an_unbolded_row() {
    let text = "## Appendix C\n\n| Version | Change |\n|---|---|\n| 0.75.0 | Something |\n";
    assert!(appendix_c_has_row_for(text, "0.75.0"));
}

#[test]
fn appendix_c_has_row_for_finds_a_bolded_row() {
    let text = "## Appendix C\n\n| Version | Change |\n|---|---|\n| **0.75.0** | Something |\n";
    assert!(appendix_c_has_row_for(text, "0.75.0"));
}

#[test]
fn appendix_c_has_row_for_is_false_without_a_matching_row() {
    let text = "## Appendix C\n\n| Version | Change |\n|---|---|\n| 0.74.0 | Something |\n";
    assert!(!appendix_c_has_row_for(text, "0.75.0"));
}

#[test]
fn appendix_c_has_row_for_is_false_without_an_appendix_c_section_at_all() {
    assert!(!appendix_c_has_row_for("No such section here.\n", "0.75.0"));
}

#[test]
fn appendix_c_has_row_for_does_not_read_past_the_next_heading() {
    // A row-shaped line that lives in a *different* section must not
    // satisfy rule 5 -- this is the exact shape `requirements.md`'s own
    // DEC-0xx tables take ("| 2 | 0.30.0 | ..." is not a row naming
    // 0.30.0 as *its own* version either, but this guards the simpler
    // mistake of reading the whole document instead of one section).
    let text = "## Appendix C\n\n| Version | Change |\n|---|---|\n| 0.74.0 | Something |\n\n\
                ## Appendix D\n\n| 0.75.0 | Not this section |\n";
    assert!(!appendix_c_has_row_for(text, "0.75.0"));
}

#[test]
fn a_missing_appendix_c_row_is_caught() {
    let text = "## Appendix C\n\n| Version | Change |\n|---|---|\n| 0.74.0 | Something |\n";
    let v = appendix_c_violations("docs/some-doc.md", text, "0.75.0");
    assert_eq!(v.len(), 1);
    assert!(v[0].contains("docs/some-doc.md"));
    assert!(v[0].contains("0.75.0"));
}

#[test]
fn a_present_appendix_c_row_is_not_flagged() {
    let text = "## Appendix C\n\n| Version | Change |\n|---|---|\n| **0.75.0** | Something |\n";
    assert!(appendix_c_violations("docs/some-doc.md", text, "0.75.0").is_empty());
}

/// The planted catch, both documents separately -- a rule reading only
/// one would pass this falsely. Removes the real tree's own `0.87.0`
/// row from each document's text (never the tree itself) and shows
/// rule 5 reporting each.
#[test]
fn rule_5_catches_a_planted_missing_row_in_either_document_separately() {
    let real = real_input();

    fn remove_row(text: &str, version: &str) -> String {
        text.lines()
            .filter(|l| {
                let Some(rest) = l.trim().strip_prefix('|') else {
                    return true;
                };
                let Some(cell) = rest.split('|').next() else {
                    return true;
                };
                cell.trim().trim_matches('*') != version
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    let planted_requirements = remove_row(&real.requirements, &real.workspace_version);
    let v = appendix_c_violations(
        "docs/specification/requirements.md",
        &planted_requirements,
        &real.workspace_version,
    );
    assert_eq!(
        v.len(),
        1,
        "requirements.md with its own row planted-removed must be caught, got {v:?}"
    );

    let planted_design = remove_row(&real.external_design, &real.workspace_version);
    let v = appendix_c_violations(
        "docs/specification/external-design.md",
        &planted_design,
        &real.workspace_version,
    );
    assert_eq!(
        v.len(),
        1,
        "external-design.md with its own row planted-removed must be caught, got {v:?}"
    );

    // Each document's own real row, untouched, must still pass -- the
    // plant above must not have silently removed more than one row.
    assert!(
        appendix_c_violations(
            "docs/specification/requirements.md",
            &real.requirements,
            &real.workspace_version,
        )
        .is_empty()
    );
    assert!(
        appendix_c_violations(
            "docs/specification/external-design.md",
            &real.external_design,
            &real.workspace_version,
        )
        .is_empty()
    );
}

#[test]
fn rule_5_is_clean_on_the_real_tree() {
    let input = real_input();
    let v = only(violations(&input), "rule 5");
    assert!(v.is_empty(), "got {v:?}");
}

/// Re-derives `APX-001`'s own measured gap, rather than taking the
/// handoff's table on trust (the series' own standing instruction).
/// Checked against the *current* tree, not each tag's own snapshot --
/// `0.87.0`'s row in both documents was added after its tag, so a
/// per-tag read of the tag itself would wrongly call it missing too.
#[test]
fn the_measured_appendix_c_gap_matches_the_handoffs_table_except_0_87_0() {
    let real = real_input();
    let in_range = |v: &str| {
        let mut parts = v.split('.');
        let major: u32 = parts.next().unwrap().parse().unwrap();
        let minor: u32 = parts.next().unwrap().parse().unwrap();
        let patch: u32 = parts.next().unwrap().parse().unwrap();
        major == 0 && (21..=87).contains(&minor) && patch == 0
    };
    let tags = std::process::Command::new("git")
        .args(["tag", "-l"])
        .current_dir(repo_root())
        .output()
        .expect("git tag -l");
    let tags = String::from_utf8(tags.stdout).expect("utf8");
    let mut missing_requirements: Vec<&str> = Vec::new();
    let mut missing_design: Vec<&str> = Vec::new();
    for tag in tags.lines().filter(|t| in_range(t)) {
        if !appendix_c_has_row_for(&real.requirements, tag) {
            missing_requirements.push(tag);
        }
        if !appendix_c_has_row_for(&real.external_design, tag) {
            missing_design.push(tag);
        }
    }
    // The handoff's own table, measured before 0.87.0's rows were
    // written: requirements.md missing 0.30.0, 0.31.0, 0.87.0;
    // external-design.md missing those three plus 0.22.0, 0.23.0.
    // 0.87.0 now has a row in both -- re-measured here, one fewer gap
    // in each than the handoff states.
    assert_eq!(missing_requirements, vec!["0.30.0", "0.31.0"]);
    assert_eq!(missing_design, vec!["0.22.0", "0.23.0", "0.30.0", "0.31.0"]);
}
