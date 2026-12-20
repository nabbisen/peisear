//! Search endpoint tests (Phase A Step 4, peisear-feature-spec
//! v2.1 §4.5).
//!
//! Two endpoints under test:
//!
//! - `GET /api/search?q=...` — JSON typeahead for the navbar.
//! - `GET /search?q=...&page=N` — HTML results page.
//!
//! Coverage focuses on the **scope and authorization invariants**
//! the spec spells out:
//!
//! - matches in projects the user can access
//! - matches in **open** issues only (status != done)
//! - LIKE meta-character escaping (a search for "100%"
//!   matches the literal `%`, not as a wildcard)
//! - the JSON shape includes URL fields the typeahead navigates to
//!
//! Cross-user isolation tests live in `auth_boundary.rs` once
//! the `/api/users/{id}/...` endpoints land in Phase B; for
//! search, the v2.1 invariant is that a user only sees their
//! own data, which we enforce via the access predicate in the
//! storage layer. Sharing a project between two users requires
//! teams (Phase C scope), so the bare minimum here is "Bob's
//! personal project doesn't appear in Alice's results."

mod common;

use axum::http::StatusCode;
use common::auth::{TestUser, register_and_login};
use common::fixture::{create_issue, create_personal_project};
use common::server::TestApp;

#[tokio::test]
async fn typeahead_returns_empty_for_blank_query() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    register_and_login(&app, &user).await;

    let resp = app.server.get("/api/search?q=").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    // Empty `q` → empty arrays, not 400. The client polls this
    // endpoint on every keystroke, including the moment the
    // user clears the box.
    assert!(body.contains(r#""projects":[]"#));
    assert!(body.contains(r#""issues":[]"#));
}

#[tokio::test]
async fn typeahead_finds_project_by_name() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let _project_id = create_personal_project(&app.db, &user_id, "Customer Portal").await;

    let resp = app.server.get("/api/search?q=Customer").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains(r#""name":"Customer Portal""#),
        "expected project hit in typeahead JSON: {body}"
    );
    // Should also include the URL the typeahead row links to.
    assert!(
        body.contains(r#""url":"/projects/"#),
        "typeahead missing URL field: {body}"
    );
}

#[tokio::test]
async fn typeahead_finds_open_issue_by_title() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Customer Portal").await;
    let _issue_id = create_issue(&app.db, &project_id, &user_id, "Login error on submit").await;

    let resp = app.server.get("/api/search?q=Login").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains(r#""title":"Login error on submit""#),
        "expected issue hit: {body}"
    );
    // The carried-over project name lets the dropdown show
    // "Open issue · Customer Portal" without a second round
    // trip per result.
    assert!(
        body.contains(r#""project_name":"Customer Portal""#),
        "issue hit missing project_name: {body}"
    );
}

#[tokio::test]
async fn typeahead_excludes_done_issues() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Project X").await;
    let _open = create_issue(&app.db, &project_id, &user_id, "alpha open").await;
    let done = create_issue(&app.db, &project_id, &user_id, "alpha done").await;
    sqlx::query(&peisear_storage::dialect::sql(
        r#"UPDATE issues SET status = 'done' WHERE id = ?1"#,
    ))
    .bind(&done)
    .execute(&app.db)
    .await
    .expect("mark done");

    let resp = app.server.get("/api/search?q=alpha").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();

    assert!(body.contains("alpha open"), "open issue should appear");
    assert!(
        !body.contains("alpha done"),
        "done issue must be excluded per spec §4.5 (search scope = open)"
    );
}

#[tokio::test]
async fn typeahead_does_not_leak_other_users_projects() {
    // Alice and Bob have their own personal projects with
    // similar names. Alice's search must not return Bob's.
    // The scope predicate in `peisear-storage::search` is
    // exercised here.
    let alice_app = TestApp::spawn().await;
    let alice = TestUser::new("alice");
    let alice_id = register_and_login(&alice_app, &alice).await;
    let _alice_project = create_personal_project(&alice_app.db, &alice_id, "Alice's Portal").await;

    // Bob has a personal project. We need Bob to actually exist
    // in the DB shared by alice_app, so we register Bob via the
    // same app's HTTP surface (which goes through the same DB
    // pool). We log out first so the cookie jar doesn't carry
    // Alice's session into Bob's registration.
    common::auth::logout(&alice_app).await;
    let bob = TestUser::new("bob");
    let bob_id = register_and_login(&alice_app, &bob).await;
    let _bob_project = create_personal_project(&alice_app.db, &bob_id, "Bob's Portal").await;

    // Re-login as Alice for the search. axum-test's saved-cookie
    // jar carries the latest session; since Bob just logged in,
    // we need to log Alice back in.
    common::auth::logout(&alice_app).await;
    common::auth::login(&alice_app, &alice).await;

    let resp = alice_app.server.get("/api/search?q=Portal").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains("Alice's Portal"),
        "Alice should see her own project"
    );
    assert!(
        !body.contains("Bob's Portal"),
        "Alice must NOT see Bob's personal project in search results"
    );
}

#[tokio::test]
async fn typeahead_handles_like_meta_characters() {
    // A search containing `%` must match the literal `%`, not
    // act as a wildcard. Without escaping, a search for "100%"
    // would `%100%%` as the pattern and match anything
    // containing "100".
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Project X").await;
    // One issue with literal "%", one without.
    let _with_pct = create_issue(&app.db, &project_id, &user_id, "Done 100% test").await;
    let _without = create_issue(&app.db, &project_id, &user_id, "Done 100 test").await;

    let resp = app.server.get("/api/search?q=100%25").await; // %25 = %
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(body.contains("Done 100% test"), "should match literal %");
    assert!(
        !body.contains("Done 100 test"),
        "must NOT match without %; that would mean LIKE meta wasn't escaped"
    );
}

#[tokio::test]
async fn results_page_renders_with_query() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Customer Portal").await;
    let _issue_id = create_issue(&app.db, &project_id, &user_id, "Login error").await;

    let resp = app.server.get("/search?q=Login").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(body.contains("Login error"), "results page missing issue");
    // Heading echoes the query, quoted (`format!("\"{q}\"")` in
    // `search.rs` -- text content, so the quotes render literally, not
    // as `&quot;`) -- not a bare `contains("Login")`, which the fixture
    // issue's own title ("Login error") already satisfies regardless
    // of whether the heading echoes anything at all (`TT-003` §5,
    // confirmed by planting: a hardcoded wrong heading value left the
    // unscoped check passing).
    assert!(
        body.contains(r#"font-mono">"Login""#),
        "results page heading should echo the query, quoted: {body}"
    );
    // Section headings present.
    assert!(body.contains("Projects"), "missing Projects section");
    assert!(body.contains("Open issues"), "missing Open issues section");
}

#[tokio::test]
async fn results_page_with_blank_query_renders_help_text() {
    // Direct navigation to /search with no query: render the
    // page so the user has a search box to type into. Don't
    // 400 — that would be hostile to anyone who bookmarks
    // /search.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    register_and_login(&app, &user).await;

    let resp = app.server.get("/search").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    // The page should render the empty-state help text and the
    // form itself.
    assert!(
        body.contains("Enter a search term"),
        "empty-query results page missing help text"
    );
    assert!(
        body.contains(r#"action="/search""#),
        "empty-query results page missing form"
    );
}

#[tokio::test]
async fn typeahead_does_not_leak_other_users_issues() {
    // Mirrors `typeahead_does_not_leak_other_users_projects`, but for
    // `search::open_issues_by_title` (`DIA-005` §5): Alice and Bob
    // each have an issue whose title shares a search word. Alice's
    // search must return only her own issue.
    let alice_app = TestApp::spawn().await;
    let alice = TestUser::new("alice");
    let alice_id = register_and_login(&alice_app, &alice).await;
    let alice_project = create_personal_project(&alice_app.db, &alice_id, "Alice Proj").await;
    let _alice_issue = create_issue(
        &alice_app.db,
        &alice_project,
        &alice_id,
        "Shared word alpha",
    )
    .await;

    common::auth::logout(&alice_app).await;
    let bob = TestUser::new("bob");
    let bob_id = register_and_login(&alice_app, &bob).await;
    let bob_project = create_personal_project(&alice_app.db, &bob_id, "Bob Proj").await;
    let _bob_issue = create_issue(&alice_app.db, &bob_project, &bob_id, "Shared word bravo").await;

    common::auth::logout(&alice_app).await;
    common::auth::login(&alice_app, &alice).await;

    let resp = alice_app.server.get("/api/search?q=Shared%20word").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains("Shared word alpha"),
        "Alice should see her own issue: {body}"
    );
    assert!(
        !body.contains("Shared word bravo"),
        "Alice must NOT see Bob's issue in search results: {body}"
    );
}

/// Bulk-inserts `n` open issues titled `"{prefix} {i}"`, `i` from
/// `0` to `n - 1`, in chunks — the per-row overhead of
/// `create_issue` would cost real time at the row counts `SRC-001`
/// needs (210, and separately 10,050) for no correctness these
/// tests depend on.
async fn bulk_create_issues(
    db: &peisear_storage::Pool,
    project_id: &str,
    author_id: &str,
    prefix: &str,
    n: i64,
) {
    const CHUNK: i64 = 500;
    let mut i = 0_i64;
    while i < n {
        let take = CHUNK.min(n - i);
        let mut sql =
            "INSERT INTO issues (id, project_id, author_id, title, status) VALUES ".to_string();
        for j in 0..take {
            if j > 0 {
                sql.push(',');
            }
            let idx = i + j;
            sql.push_str(&format!(
                "('{}','{}','{}','{} {}','open')",
                uuid::Uuid::new_v4(),
                project_id,
                author_id,
                prefix,
                idx
            ));
        }
        sqlx::query(&sql)
            .execute(db)
            .await
            .expect("bulk insert issues");
        i += take;
    }
}

/// Bulk-inserts `n` personal projects (no team) owned by
/// `owner_id`, named `"{prefix} {i}"`.
async fn bulk_create_projects(db: &peisear_storage::Pool, owner_id: &str, prefix: &str, n: i64) {
    const CHUNK: i64 = 500;
    let mut i = 0_i64;
    while i < n {
        let take = CHUNK.min(n - i);
        let mut sql = "INSERT INTO projects (id, owner_id, name) VALUES ".to_string();
        for j in 0..take {
            if j > 0 {
                sql.push(',');
            }
            let idx = i + j;
            sql.push_str(&format!(
                "('{}','{}','{} {}')",
                uuid::Uuid::new_v4(),
                owner_id,
                prefix,
                idx
            ));
        }
        sqlx::query(&sql)
            .execute(db)
            .await
            .expect("bulk insert projects");
        i += take;
    }
}

#[tokio::test]
async fn results_page_search_beyond_page_four_is_not_silently_cut() {
    // `SRC-001` / `BND-001`: storage clamps `limit` to `MAX_LIMIT`
    // (200). Before the fix, the handler asked for
    // `page * RESULTS_PER_PAGE + 1` rows from row zero every call,
    // so at page 4 that request (201) got clamped to 200 and the
    // clamp ate the sentinel row the handler fetches precisely to
    // answer "is there more" -- `has_more` read `false` while more
    // results existed and were never looked at. 210 matches is
    // the minimum that exercises this: page 4 must say there is a
    // 5th page, and page 5 must return the remaining 10 results,
    // not zero.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Deep Search Project").await;
    bulk_create_issues(&app.db, &project_id, &user_id, "ZetaIssueMatch", 210).await;

    // Page 4: rows 151-200 (ORDER BY rowid DESC => indices 59..10
    // of the insertion order), and a 5th page must still exist.
    let resp = app.server.get("/search?q=ZetaIssueMatch&page=4").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains("ZetaIssueMatch 59") && body.contains("ZetaIssueMatch 10"),
        "page 4 should show its 50-row window: {body}"
    );
    assert!(
        !body.contains("ZetaIssueMatch 9<") && !body.contains("ZetaIssueMatch 0<"),
        "page 4 must not leak page 5's rows"
    );
    assert!(
        body.contains("Next →"),
        "page 4 of 210 matches must report a next page exists (the pre-fix clamp made this false): {body}"
    );

    // Page 5: the remaining 10 results, not zero.
    let resp = app.server.get("/search?q=ZetaIssueMatch&page=5").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains("ZetaIssueMatch 9") && body.contains("ZetaIssueMatch 0"),
        "page 5 of 210 matches should show the remaining 10 results, not zero (the pre-fix clamp made this empty): {body}"
    );
    assert!(
        !body.contains("Next →"),
        "page 5 is genuinely exhausted (210 matches, 5 pages) and must not claim a 6th page: {body}"
    );
    assert!(
        !body.contains("Narrow your search"),
        "`SRC-002`: a genuinely exhausted list (210 matches, page 5 of 5) is not a capped one \
         and must not carry the MAX_PAGE notice: {body}"
    );
}

#[tokio::test]
async fn results_page_project_search_beyond_page_four_is_not_silently_cut() {
    // Mirrors the issue-search test above for
    // `search::projects_by_name`, confirmed by `BND-001` round 2 to
    // share the same defect.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    bulk_create_projects(&app.db, &user_id, "YottaProjMatch", 210).await;

    let resp = app.server.get("/search?q=YottaProjMatch&page=4").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains("YottaProjMatch 59") && body.contains("YottaProjMatch 10"),
        "page 4 should show its 50-row window: {body}"
    );
    assert!(
        body.contains("Next →"),
        "page 4 of 210 project matches must report a next page exists: {body}"
    );

    let resp = app.server.get("/search?q=YottaProjMatch&page=5").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains("YottaProjMatch 9") && body.contains("YottaProjMatch 0"),
        "page 5 of 210 project matches should show the remaining 10, not zero: {body}"
    );
    assert!(
        !body.contains("Next →"),
        "page 5 is genuinely exhausted and must not claim a 6th page: {body}"
    );
    assert!(
        !body.contains("Narrow your search"),
        "`SRC-002`: a genuinely exhausted list (210 matches, page 5 of 5) is not a capped one \
         and must not carry the MAX_PAGE notice: {body}"
    );
}

#[tokio::test]
async fn results_page_deep_page_is_honest_at_ten_thousand_fifty_matches() {
    // `BND-001`'s own search ladder used 10,050 seeded matches; this
    // repeats that scale as a committed test. Page 200 of 10,050
    // matches (50/page) has 100 rows left (9,951-10,050).
    //
    // Page 200 is also `MAX_PAGE` -- the handler's own pre-existing,
    // unchanged hard cap on navigable pages, there "so a malicious
    // or buggy caller can't trigger an arbitrarily large `OFFSET`
    // scan" (`handlers/search.rs` doc comment). `SRC-001` repairs
    // the *within-page-limit* silent cut; it does not touch
    // `MAX_PAGE` ("Do not lower `MAX_PAGE`" is explicit in its own
    // handoff). Before `SRC-002`, page 200 drew a `Next →` whose
    // target (page 201) clamps straight back to page 200 -- a live
    // link that returns the identical page. `SRC-002` replaces that
    // link with a message stating the cap, at `MAX_PAGE` only: page
    // 199 (one before the cap) must still show `Next →` and not the
    // message.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Ultra Deep Search Project").await;
    bulk_create_issues(&app.db, &project_id, &user_id, "OmegaDeepMatch", 10_050).await;

    let resp = app.server.get("/search?q=OmegaDeepMatch&page=199").await;
    resp.assert_status(StatusCode::OK);
    let page_199_body = resp.text();
    assert!(
        page_199_body.contains("Next →"),
        "page 199 of 10,050 matches is one before MAX_PAGE and must still offer Next: {page_199_body}"
    );
    assert!(
        !page_199_body.contains("Narrow your search"),
        "`SRC-002`'s notice only belongs at MAX_PAGE, not one page before it: {page_199_body}"
    );

    let resp = app.server.get("/search?q=OmegaDeepMatch&page=200").await;
    resp.assert_status(StatusCode::OK);
    let page_200_body = resp.text();
    assert!(
        page_200_body.contains("OmegaDeepMatch 99") && page_200_body.contains("OmegaDeepMatch 50"),
        "page 200 of 10,050 matches should show its 50-row window: {page_200_body}"
    );
    assert!(
        !page_200_body.contains("Next →"),
        "`SRC-002`: page 200 is MAX_PAGE with more matches beyond it, so the Next link -- which \
         would clamp back to this same page -- must be replaced, not drawn: {page_200_body}"
    );
    assert!(
        page_200_body.contains("Narrow your search"),
        "`SRC-002`: page 200 must say the cap is a cap, since more matches exist beyond it: {page_200_body}"
    );
    assert!(
        page_200_body.contains("← Previous"),
        "`SRC-002`: replacing Next with the cap notice must not disturb Previous: {page_200_body}"
    );

    // A page request past `MAX_PAGE` clamps to `MAX_PAGE`, same as
    // before `SRC-001` and `SRC-002` -- identical content to the
    // page=200 request above, not an empty or wrong page.
    let resp = app.server.get("/search?q=OmegaDeepMatch&page=201").await;
    resp.assert_status(StatusCode::OK);
    let page_201_body = resp.text();
    assert_eq!(
        page_201_body, page_200_body,
        "page 201 is past MAX_PAGE and must clamp to page 200's own content, unchanged by SRC-002"
    );
}

#[tokio::test]
async fn search_endpoints_require_authentication() {
    let app = TestApp::spawn().await;
    // No login.
    // /api/search uses ApiAuthUser → returns 401 + JSON
    // (Phase B PR2). The /search HTML page still uses
    // AuthUser → 303 redirect to /login.
    let resp = app.server.get("/api/search?q=foo").await;
    assert_eq!(
        resp.status_code(),
        StatusCode::UNAUTHORIZED,
        "/api/search unauth should be 401, got {}",
        resp.status_code()
    );

    let resp = app.server.get("/search?q=foo").await;
    assert_eq!(
        resp.status_code(),
        StatusCode::SEE_OTHER,
        "expected redirect for unauthed /search, got {}",
        resp.status_code()
    );
}
