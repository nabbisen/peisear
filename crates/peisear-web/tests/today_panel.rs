//! Phase B PR3 (B-1) `/today` panel collapsing + "what to read
//! first" callout tests.
//!
//! What the page should look like after PR3:
//!
//! 1. The "Right now" section (WIP / Load) is always visible —
//!    most-actionable, smallest surface.
//! 2. The "Rhythm" section (Throughput / Long-stale / Pace) is
//!    folded inside `<details>` and closed by default.
//! 3. The "Sustainability" / burnout panel keeps its existing
//!    self-folding behaviour (auto-opens when there's a watch
//!    signal).
//! 4. A callout — "what to read first" — appears above the
//!    Right now section ONLY when the priority chain in
//!    `compute_read_first` matches:
//!    - sustained burnout; or
//!    - WIP over the user's effective limit; or
//!    - long-stale issues count > 0.
//!
//!    On a baseline empty/healthy account no callout renders.
//!
//! For a freshly-registered user with no issues and no
//! capacity, the callout should not appear (long_stale_count =
//! 0, current_wip = 0). This is the default-quiet behaviour we
//! want.

mod common;

use axum::http::StatusCode;
use common::auth::{TestUser, register_and_login};
use common::server::TestApp;

#[tokio::test]
async fn today_renders_with_right_now_panel_visible() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    register_and_login(&app, &user).await;

    let resp = app.server.get("/today").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();

    // "Right now" section is always-visible — its heading is
    // outside any <details> wrapper. Spot-check via the heading
    // text + aria-label.
    assert!(
        body.contains(r#"aria-label="Current load""#),
        "Right now section missing"
    );
    assert!(body.contains(">Right now<"), "Right now heading missing");
}

#[tokio::test]
async fn today_folds_rhythm_panel_by_default() {
    // Rhythm is inside a <details> with no `open` attribute.
    // Browsers render <details> closed by default, so the
    // section's labels (Throughput / Long-stale / Pace) are
    // present in the HTML (so screen readers can find them
    // and the user can click to expand) but the visual surface
    // starts collapsed.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    register_and_login(&app, &user).await;

    let resp = app.server.get("/today").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();

    // Locate the Rhythm <summary> — distinctive aria-label.
    assert!(
        body.contains("Rhythm — open to see throughput"),
        "Rhythm summary aria-label missing"
    );

    // Inside Rhythm: Throughput is one of the chips. Confirms
    // the content rendered (just hidden visually). Scoped to the
    // chip's own `<div title="Issues you have moved to Done">`,
    // not a bare `body.contains("Throughput")` -- the page's own
    // glossary section (`ThroughputGlossaryDefinition`, further
    // down the same page) independently renders the word
    // "Throughput" too, so an unscoped check stayed green with the
    // chip's own label blanked out (`TT-003` §5, confirmed by
    // planting).
    let chip_marker = r#"title="Issues you have moved to Done""#;
    let chip_at = body.find(chip_marker).expect("throughput chip present");
    let chip_end = body[chip_at..]
        .find("</div>")
        .map(|i| chip_at + i)
        .expect("throughput chip div has a closing </div>");
    let chip = &body[chip_at..chip_end];
    assert!(
        chip.contains("Throughput"),
        "Throughput chip absent from Rhythm: {chip}"
    );

    // Confirm `<details>` doesn't have `open` attribute on
    // the Rhythm section. We look for the specific summary
    // aria-label and check the surrounding <details> tag.
    // A simple scan: there's a `<details ` immediately
    // preceding the summary; if that opening tag carries
    // `open`, the test fails.
    if let Some(idx) = body.find("Rhythm — open to see throughput") {
        // Walk backwards to find the most recent `<details`.
        let prefix = &body[..idx];
        let last_details = prefix
            .rfind("<details")
            .expect("details tag before Rhythm summary");
        // The full opening tag ends at the next `>`.
        let tag_end = prefix[last_details..]
            .find('>')
            .map(|n| last_details + n)
            .expect("details tag should close");
        let opening_tag = &prefix[last_details..tag_end];
        assert!(
            !opening_tag.contains(" open"),
            "Rhythm <details> should be closed by default; found open attribute: {opening_tag:?}"
        );
    }
}

#[tokio::test]
async fn today_renders_no_callout_for_fresh_user() {
    // A fresh user — no issues, no capacity, no burnout
    // history — should see the dashboard without a "what to
    // read first" callout. This is the default-quiet
    // behaviour from V2.1 §0.3.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    register_and_login(&app, &user).await;

    let resp = app.server.get("/today").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();

    assert!(
        !body.contains(r#"aria-label="What to read first""#),
        "fresh user should not see a 'what to read first' callout"
    );
}

/// `PER-001` (`FR-PER-006`, `§10.35`). The precedence chain itself
/// (`compute_read_first`, `components/me.rs`) is unit-tested directly
/// -- see `read_first_tests` in that module for the four conditions,
/// three tie-breaks and two boundaries. A pure-function test proves
/// nothing about rendering, so this is the one HTTP case: WIP over the
/// user's limit, the cheapest signal to fixture honestly (no capacity
/// row, no burnout history, no timestamp back-dating -- just four
/// in-progress issues assigned to self, which pushes `current_wip` (4)
/// past `DEFAULT_WIP_LIMIT` (3)). Asserts the *count* of callouts, not
/// merely the presence of the expected one -- "at most one" is the
/// requirement's own clause, and a count of 1 is the only assertion
/// that could fail against a page rendering more than the chain's
/// single `Option` allows.
#[tokio::test]
async fn today_renders_exactly_one_callout_when_wip_is_over_the_limit() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = common::fixture::create_personal_project(&app.db, &user_id, "Proj").await;

    for i in 0..4 {
        peisear_storage::issues::insert(
            &app.db,
            &uuid::Uuid::new_v4().to_string(),
            &project_id,
            &user_id,
            peisear_storage::issues::IssueFields {
                title: &format!("In-progress {i}"),
                description: "",
                status: peisear_core::IssueStatus::InProgress,
                priority: peisear_core::Priority::Medium,
                effort: None,
                assignee_id: Some(&user_id),
                planned_start_at: None,
                planned_end_at: None,
            },
        )
        .await
        .expect("insert issue");
    }

    let resp = app.server.get("/today").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();

    let occurrences = body.matches(r#"aria-label="What to read first""#).count();
    assert_eq!(
        occurrences, 1,
        "expected exactly one 'what to read first' callout once WIP is over \
         the limit, found {occurrences}; body: {body}"
    );
    assert!(
        body.contains("WIP is over your limit."),
        "expected the WIP callout's own title to be the one rendered; body: {body}"
    );
}

/// `COV-001` §3 (`FR-PER-007` clause 3, `§10.35`). The sustainability
/// panel's `<details open=any_watch>` (`me.rs:507`) is real,
/// deliberate code — untested in either state before this. Both tests
/// below use the same signal (`stalled_assigned_max_days`, the
/// "stalled-assigned streak" burnout indicator, `user_burnout.rs`),
/// which falls back to an issue's own `updated_at` when it carries no
/// `status_changed` event — the only one of the two streak signals
/// reachable without the periodic snapshot job. `updated_at` is
/// trigger-maintained (`NFR-CONC-003`) and the maintaining trigger
/// (`0017_updated_at_single_authority.sql`) only fires `WHEN
/// OLD.updated_at = NEW.updated_at` — i.e. only when an UPDATE left it
/// untouched — so an UPDATE that sets it explicitly, as these tests do
/// directly against the pool, is not immediately overwritten; this is
/// the same backdoor the trigger's own design leaves open for a
/// migration backfill, used here for a fixture instead.
///
/// Finds the Sustainability `<section aria-label="Sustainability">`'s
/// own `<details` tag, the same scoping discipline
/// `today_folds_rhythm_panel_by_default` already uses for the Rhythm
/// section above — walking from a unique anchor to the tag's own `>`
/// rather than a bare substring search of the whole page.
fn sustainability_details_opening_tag(body: &str) -> &str {
    let section_marker = body
        .find(r#"aria-label="Sustainability""#)
        .expect("Sustainability section present");
    let rest = &body[section_marker..];
    let details_start = rest
        .find("<details")
        .expect("details tag after the Sustainability heading");
    let tag_end = rest[details_start..]
        .find('>')
        .map(|n| details_start + n)
        .expect("details tag should close");
    &rest[details_start..tag_end]
}

/// Insert an issue assigned to `user_id`, then back-date its
/// `updated_at` by `days_ago` days -- directly against the pool,
/// bypassing every storage function, since none of them may write
/// this column (`NFR-CONC-003`).
async fn insert_issue_stalled_for_days(
    app: &TestApp,
    project_id: &str,
    user_id: &str,
    title: &str,
    days_ago: i64,
) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    peisear_storage::issues::insert(
        &app.db,
        &id,
        project_id,
        user_id,
        peisear_storage::issues::IssueFields {
            title,
            description: "Test issue body.",
            status: peisear_core::IssueStatus::InProgress,
            priority: peisear_core::Priority::Medium,
            effort: None,
            assignee_id: Some(user_id),
            planned_start_at: None,
            planned_end_at: None,
        },
    )
    .await
    .expect("insert issue");

    let stale_at = chrono::Utc::now() - chrono::Duration::days(days_ago);
    sqlx::query(&peisear_storage::dialect::sql(
        "UPDATE issues SET updated_at = ?1 WHERE id = ?2",
    ))
    .bind(stale_at)
    .bind(&id)
    .execute(&app.db)
    .await
    .expect("back-date updated_at");

    id
}

#[tokio::test]
async fn sustainability_panel_self_expands_at_the_watch_threshold() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = common::fixture::create_personal_project(&app.db, &user_id, "Proj").await;

    // STALLED_WATCH_DAYS is 14; 20 clears it.
    insert_issue_stalled_for_days(&app, &project_id, &user_id, "Old one", 20).await;

    let resp = app.server.get("/today").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();

    let tag = sustainability_details_opening_tag(&body);
    assert!(
        tag.contains(" open"),
        "sustainability panel should self-expand once the stalled-assigned \
         streak reaches its watch threshold; opening tag: {tag:?}"
    );
}

#[tokio::test]
async fn sustainability_panel_stays_closed_below_the_watch_threshold() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = common::fixture::create_personal_project(&app.db, &user_id, "Proj").await;

    // Below STALLED_WATCH_DAYS (14): the panel renders (there is a
    // streak to report) but must not have self-expanded.
    insert_issue_stalled_for_days(&app, &project_id, &user_id, "Recent one", 3).await;

    let resp = app.server.get("/today").await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();

    let tag = sustainability_details_opening_tag(&body);
    assert!(
        !tag.contains(" open"),
        "sustainability panel must stay closed while the stalled-assigned \
         streak is below its watch threshold; opening tag: {tag:?}"
    );
}

/// `DIA-005` §5: `personal_metrics::for_user_in_project`'s `WIP_QUERY`
/// binds the activity-window interval string and the long-stale
/// numeric threshold as two distinct marks (the real bug this unit
/// found and fixed had them sharing one PostgreSQL parameter number,
/// which a real server rejects outright -- `42846`, "cannot cast type
/// bigint to interval" -- but a silent scramble of either value would
/// only be caught by actually reading both counts back). One
/// recently-done issue and one long-stalled issue, each contributing
/// to exactly one of the two counts, discriminates the pair.
#[tokio::test]
async fn for_user_in_project_reports_recent_done_and_long_stale_as_distinct_counts() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = common::fixture::create_personal_project(&app.db, &user_id, "Proj").await;

    // Recently done: moved to `done` just now, well inside the
    // activity window.
    let done_id = uuid::Uuid::new_v4().to_string();
    peisear_storage::issues::insert(
        &app.db,
        &done_id,
        &project_id,
        &user_id,
        peisear_storage::issues::IssueFields {
            title: "Done recently",
            description: "",
            status: peisear_core::IssueStatus::Open,
            priority: peisear_core::Priority::Medium,
            effort: None,
            assignee_id: Some(&user_id),
            planned_start_at: None,
            planned_end_at: None,
        },
    )
    .await
    .expect("insert done-to-be issue");
    let issue = peisear_storage::issues::find(&app.db, &done_id, &project_id)
        .await
        .expect("query issue");
    match peisear_storage::issues::update_status_guarded(
        &app.db,
        &done_id,
        &project_id,
        &user_id,
        peisear_core::IssueStatus::Done,
        Some(issue.updated_at),
    )
    .await
    .expect("mark done")
    {
        peisear_storage::Guarded::Written(_) => {}
        other => panic!("expected a fresh write to land, got {other:?}"),
    }

    // Long-stale: in progress, untouched well past the window.
    insert_issue_stalled_for_days(&app, &project_id, &user_id, "Stalled one", 30).await;

    let subject_id =
        peisear_storage::subjects::SubjectId::from(&common::auth::requester_id_for(&user_id));
    let metrics =
        peisear_storage::personal_metrics::for_user_in_project(&app.db, &subject_id, &project_id)
            .await
            .expect("query personal metrics")
            .expect("user exists");

    assert_eq!(
        metrics.recent_done_count, 1,
        "exactly one issue was moved to done inside the activity window"
    );
    assert_eq!(
        metrics.long_stale_count, 1,
        "exactly one in-flight issue is long-stale"
    );
}

/// `DIA-005` §5: the global (no-project) sibling of the test above,
/// same discriminating shape -- this is the exact query a real
/// `postgres:17` server rejected earlier in this unit when the
/// interval-cast and the numeric comparison shared one parameter
/// number.
#[tokio::test]
async fn for_user_global_reports_recent_done_and_long_stale_as_distinct_counts() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = common::fixture::create_personal_project(&app.db, &user_id, "Proj").await;

    let done_id = uuid::Uuid::new_v4().to_string();
    peisear_storage::issues::insert(
        &app.db,
        &done_id,
        &project_id,
        &user_id,
        peisear_storage::issues::IssueFields {
            title: "Done recently",
            description: "",
            status: peisear_core::IssueStatus::Open,
            priority: peisear_core::Priority::Medium,
            effort: None,
            assignee_id: Some(&user_id),
            planned_start_at: None,
            planned_end_at: None,
        },
    )
    .await
    .expect("insert done-to-be issue");
    let issue = peisear_storage::issues::find(&app.db, &done_id, &project_id)
        .await
        .expect("query issue");
    match peisear_storage::issues::update_status_guarded(
        &app.db,
        &done_id,
        &project_id,
        &user_id,
        peisear_core::IssueStatus::Done,
        Some(issue.updated_at),
    )
    .await
    .expect("mark done")
    {
        peisear_storage::Guarded::Written(_) => {}
        other => panic!("expected a fresh write to land, got {other:?}"),
    }

    insert_issue_stalled_for_days(&app, &project_id, &user_id, "Stalled one", 30).await;

    let subject_id =
        peisear_storage::subjects::SubjectId::from(&common::auth::requester_id_for(&user_id));
    let metrics = peisear_storage::personal_metrics::for_user_global(&app.db, &subject_id)
        .await
        .expect("query personal metrics")
        .expect("user exists");

    assert_eq!(
        metrics.recent_done_count, 1,
        "exactly one issue was moved to done inside the activity window"
    );
    assert_eq!(
        metrics.long_stale_count, 1,
        "exactly one in-flight issue is long-stale"
    );
}
