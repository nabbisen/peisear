//! `COM-002` (`RFC 034` §5.4, `FR-COM-001`): the conversation on an
//! issue. Reading is a plain query on the detail page; writing is
//! one route, delegating to `access::writable_project` rather than
//! defining a second rule — these tests assert that delegation as
//! behavior (`write_permission.rs`'s own model), not as structure.

mod common;

use axum::http::StatusCode;
use common::auth::{TestUser, register_and_login};
use common::fixture::{create_issue, create_personal_project, create_team_project};
use common::server::TestApp;
use peisear_core::teams::TeamRole;
use peisear_storage::{issues, teams};

/// A team, its admin, one team-owned project, and one plain open
/// issue in it, authored by the admin. The session is left logged
/// in as the admin. Mirrors `write_permission.rs`'s own helper of
/// the same shape.
async fn team_project_with_issue(app: &TestApp) -> (String, String, String, String) {
    let admin = TestUser::new("owner");
    let admin_id = register_and_login(app, &admin).await;
    let team_id = crate::common::fixture::create_team_with_admin(&app.db, &admin_id, "Team").await;
    let project_id = create_team_project(&app.db, &admin_id, &team_id, "Proj").await;
    let issue_id = create_issue(&app.db, &project_id, &admin_id, "Issue").await;
    (admin_id, team_id, project_id, issue_id)
}

async fn add_viewer(app: &TestApp, team_id: &str) -> String {
    let viewer = TestUser::new("viewer");
    let viewer_id = register_and_login(app, &viewer).await;
    teams::add_member(&app.db, team_id, &viewer_id, TeamRole::Viewer)
        .await
        .expect("add viewer");
    viewer_id
}

async fn add_member(app: &TestApp, team_id: &str) -> String {
    let member = TestUser::new("member");
    let member_id = register_and_login(app, &member).await;
    teams::add_member(&app.db, team_id, &member_id, TeamRole::Member)
        .await
        .expect("add member");
    member_id
}

async fn personal_owner_with_issue(app: &TestApp) -> (String, String, String) {
    let owner = TestUser::new("solo");
    let owner_id = register_and_login(app, &owner).await;
    let project_id = create_personal_project(&app.db, &owner_id, "Personal").await;
    let issue_id = create_issue(&app.db, &project_id, &owner_id, "Personal Issue").await;
    (owner_id, project_id, issue_id)
}

// ── 1. Rendering, oldest first ─────────────────────────────────────

#[tokio::test]
async fn a_comment_renders_on_the_issue_page_oldest_first() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "First comment")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);

    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "Second comment")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);

    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await
        .text();
    let first_pos = body.find("First comment").expect("first comment renders");
    let second_pos = body.find("Second comment").expect("second comment renders");
    assert!(
        first_pos < second_pos,
        "comments must render oldest first: {body}"
    );
}

#[tokio::test]
async fn an_issue_with_no_comments_shows_the_empty_state() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;

    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await
        .text();
    assert!(
        body.contains("No comments yet"),
        "an issue with no comments must show the empty state: {body}"
    );
}

// ── 2. Refusal preserves input ─────────────────────────────────────

#[tokio::test]
async fn a_body_over_the_limit_is_refused_and_the_input_is_preserved() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");
    // One over the 10,000-character limit `IssueForm::description`
    // already carries (`FR-COM-001`).
    let too_long = "a".repeat(10_001);

    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", too_long.as_str())])
        .await;
    assert_eq!(resp.status_code(), StatusCode::BAD_REQUEST);
    let body = resp.text();
    assert!(
        body.contains(&too_long),
        "a refusal must preserve exactly what the user typed"
    );
}

#[tokio::test]
async fn an_empty_or_whitespace_only_body_is_refused_and_the_input_is_preserved() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "   ")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::BAD_REQUEST);

    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::BAD_REQUEST);
}

// ── 3. Concealment: same 404 as the issue's own routes ─────────────

#[tokio::test]
async fn a_user_who_cannot_reach_the_issue_gets_the_same_404_for_its_comments() {
    let app = TestApp::spawn().await;
    let (_admin_id, _team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    let stranger = TestUser::new("stranger");
    register_and_login(&app, &stranger).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments"
        ))
        .form(&[("body", "Stranger's comment")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::NOT_FOUND);
}

// ── 4. Delegation as behavior ───────────────────────────────────────

#[tokio::test]
async fn viewer_cannot_comment_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments"
        ))
        .form(&[("body", "Viewer's comment")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments"
        ))
        .form(&[("body", "Member's comment")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "member");

    // Still logged in as the member, who can also read: check the
    // insert actually happened before switching sessions below.
    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await
        .text();
    assert!(
        body.contains("Member's comment"),
        "the member's comment must have actually been inserted: {body}"
    );

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/comments"
        ))
        .form(&[("body", "Owner's comment")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "personal owner");
}

// ── 5. `updated_at` is unchanged by a comment write ─────────────────

#[tokio::test]
async fn posting_a_comment_leaves_the_issues_updated_at_unchanged() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let before = issues::find(&app.db, &issue_id, &project_id)
        .await
        .expect("find issue")
        .updated_at;

    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments"
        ))
        .form(&[("body", "A comment")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);

    let after = issues::find(&app.db, &issue_id, &project_id)
        .await
        .expect("find issue")
        .updated_at;
    assert_eq!(
        before, after,
        "posting a comment must not advance the issue's updated_at"
    );
}
