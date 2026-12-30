//! `PERM-001` (`RFC 035` §2): every write route on the issue
//! surfaces now runs through `handlers::access::writable_project`
//! rather than the bare read check, `projects::find_accessible`.
//!
//! One named test per route (working rule 13: the assertion is the
//! response a request gets, not a document's table), each asserting
//! the three states `RFC 035` and `PERM-001`'s handoff both name:
//! a team **viewer** is refused (`403`), a team **member** is
//! allowed, and a **personal project's owner** is allowed (the
//! load-bearing branch `writable_project`'s doc comment names).

mod common;

use axum::http::StatusCode;
use common::auth::{TestUser, register_and_login};
use common::fixture::{create_issue, create_personal_project, create_team_project};
use common::server::TestApp;
use peisear_core::teams::TeamRole;
use peisear_core::{IssueStatus, Priority};
use peisear_storage::{issue_comments, issues, teams};

/// A team, its admin, one team-owned project, and one plain open
/// issue in it, authored by the admin. The session is left logged
/// in as the admin.
async fn team_project_with_issue(app: &TestApp) -> (String, String, String, String) {
    let admin = TestUser::new("owner");
    let admin_id = register_and_login(app, &admin).await;
    let team_id = crate::common::fixture::create_team_with_admin(&app.db, &admin_id, "Team").await;
    let project_id = create_team_project(&app.db, &admin_id, &team_id, "Proj").await;
    let issue_id = create_issue(&app.db, &project_id, &admin_id, "Issue").await;
    (admin_id, team_id, project_id, issue_id)
}

/// Registers a fresh user, adds them to `team_id` as `Viewer`, and
/// leaves the session logged in as them.
async fn add_viewer(app: &TestApp, team_id: &str) -> String {
    let viewer = TestUser::new("viewer");
    let viewer_id = register_and_login(app, &viewer).await;
    teams::add_member(&app.db, team_id, &viewer_id, TeamRole::Viewer)
        .await
        .expect("add viewer");
    viewer_id
}

/// Registers a fresh user, adds them to `team_id` as `Member`, and
/// leaves the session logged in as them.
async fn add_member(app: &TestApp, team_id: &str) -> String {
    let member = TestUser::new("member");
    let member_id = register_and_login(app, &member).await;
    teams::add_member(&app.db, team_id, &member_id, TeamRole::Member)
        .await
        .expect("add member");
    member_id
}

/// A fresh user who owns a personal project (`team_id` `None`) with
/// one plain open issue in it. The session is left logged in as
/// them. This is `RFC 035 §2`'s load-bearing branch: `role_for`
/// returns `None` for a project with no team, and a helper that
/// refused on `None` would refuse this exact owner.
async fn personal_owner_with_issue(app: &TestApp) -> (String, String, String) {
    let owner = TestUser::new("solo");
    let owner_id = register_and_login(app, &owner).await;
    let project_id = create_personal_project(&app.db, &owner_id, "Personal").await;
    let issue_id = create_issue(&app.db, &project_id, &owner_id, "Personal Issue").await;
    (owner_id, project_id, issue_id)
}

/// The issue's current `updated_at`, formatted as the optimistic-lock
/// stamp every write form/JSON body carries.
async fn lock_stamp(app: &TestApp, project_id: &str, issue_id: &str) -> String {
    issues::find(&app.db, issue_id, project_id)
        .await
        .expect("find issue")
        .updated_at
        .to_rfc3339()
}

/// Same as [`create_issue`], but with a `planned_start_at`/
/// `planned_end_at` already set — `change_schedule_move`'s own
/// precondition (`IssueHasNoScheduledStartMessage` otherwise).
async fn create_scheduled_issue(app: &TestApp, project_id: &str, author_id: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    let start = chrono::Utc::now() + chrono::Duration::days(1);
    let end = start + chrono::Duration::hours(1);
    issues::insert(
        &app.db,
        &id,
        project_id,
        author_id,
        issues::IssueFields {
            title: "Scheduled Issue",
            description: "Test issue body.",
            status: IssueStatus::Open,
            priority: Priority::Medium,
            effort: None,
            assignee_id: None,
            planned_start_at: Some(start),
            planned_end_at: Some(end),
        },
    )
    .await
    .expect("insert scheduled issue");
    id
}

fn issue_form(title: &str, client_updated_at: &str) -> [(&'static str, String); 7] {
    [
        ("title", title.to_string()),
        ("description", String::new()),
        ("status", "open".to_string()),
        ("priority", "medium".to_string()),
        ("effort", String::new()),
        ("assignee_id", String::new()),
        ("client_updated_at", client_updated_at.to_string()),
    ]
}

// ── Route 1: GET /projects/{id}/issues/new (`new_page`) ──────────

#[tokio::test]
async fn viewer_is_refused_the_new_issue_form_member_and_personal_owner_are_not() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, _issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}/issues/new"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}/issues/new"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "member");

    let (_owner_id, personal_project_id, _personal_issue_id) =
        personal_owner_with_issue(&app).await;
    let resp = app
        .server
        .get(&format!("/projects/{personal_project_id}/issues/new"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "personal owner");
}

// ── Route 2: POST /projects/{id}/issues/new (`create`) ────────────

#[tokio::test]
async fn viewer_cannot_create_an_issue_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, _issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/new"))
        .form(&issue_form("Viewer's attempt", "irrelevant"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/new"))
        .form(&issue_form("Member's issue", "irrelevant"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "member");

    let (owner_id, personal_project_id, _personal_issue_id) = personal_owner_with_issue(&app).await;
    let resp = app
        .server
        .post(&format!("/projects/{personal_project_id}/issues/new"))
        .form(&issue_form("Owner's issue", "irrelevant"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "personal owner");

    let project_page = app
        .server
        .get(&format!("/projects/{personal_project_id}"))
        .await
        .text();
    assert!(
        project_page.contains("Owner's issue"),
        "the personal owner's issue (owner_id={owner_id}) must have actually been created: {project_page}"
    );
}

// ── Route 3: GET /projects/{id}/issues/{issue_id}/edit (`edit_page`) ─

#[tokio::test]
async fn viewer_is_refused_the_edit_page_member_and_personal_owner_are_not() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}/edit"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer on /edit");
    // Detail mode is a read and must stay unaffected -- `RFC 035` §2's
    // own distinction, carried into `render_detail_or_edit`.
    let resp = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::OK,
        "viewer on the read-only detail page must still see it"
    );

    add_member(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}/edit"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let resp = app
        .server
        .get(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/edit"
        ))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "personal owner");
}

// ── Route 4: POST /projects/{id}/issues/{issue_id} (`update`) ────────

#[tokio::test]
async fn viewer_cannot_update_an_issue_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/{issue_id}"))
        .form(&issue_form("Viewer's edit", "irrelevant"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let stamp = lock_stamp(&app, &project_id, &issue_id).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/{issue_id}"))
        .form(&issue_form("Member's edit", &stamp))
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let stamp = lock_stamp(&app, &personal_project_id, &personal_issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}"
        ))
        .form(&issue_form("Owner's edit", &stamp))
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "personal owner");
}

// ── Route 5: GET .../sub-issues/new (`new_sub_issue_form`) ───────────

#[tokio::test]
async fn viewer_is_refused_the_new_sub_issue_form_member_and_personal_owner_are_not() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!(
            "/projects/{project_id}/issues/{issue_id}/sub-issues/new"
        ))
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!(
            "/projects/{project_id}/issues/{issue_id}/sub-issues/new"
        ))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let resp = app
        .server
        .get(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/sub-issues/new"
        ))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "personal owner");
}

// ── Route 6: POST .../sub-issues/new (`create_sub_issue`) ────────────

#[tokio::test]
async fn viewer_cannot_create_a_sub_issue_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/sub-issues/new"
        ))
        .form(&issue_form("Viewer's sub-issue", "irrelevant"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/sub-issues/new"
        ))
        .form(&issue_form("Member's sub-issue", "irrelevant"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/sub-issues/new"
        ))
        .form(&issue_form("Owner's sub-issue", "irrelevant"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "personal owner");
}

// ── Route 7: GET .../delete (`delete_confirm`) ────────────────────

#[tokio::test]
async fn viewer_is_refused_the_delete_interstitial_member_and_personal_owner_are_not() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}/delete"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}/delete"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let resp = app
        .server
        .get(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/delete"
        ))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "personal owner");
}

// ── Route 8: POST .../delete (`delete`) ───────────────────────────

#[tokio::test]
async fn viewer_cannot_delete_an_issue_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/{issue_id}/delete"))
        .form(&[("client_updated_at", "irrelevant")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");
    assert!(
        issues::find(&app.db, &issue_id, &project_id).await.is_ok(),
        "a refused delete must not have deleted the issue"
    );

    add_member(&app, &team_id).await;
    let stamp = lock_stamp(&app, &project_id, &issue_id).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/{issue_id}/delete"))
        .form(&[("client_updated_at", stamp.as_str())])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "member");
    assert!(
        issues::find(&app.db, &issue_id, &project_id).await.is_err(),
        "the member's delete must have actually deleted the issue"
    );

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let stamp = lock_stamp(&app, &personal_project_id, &personal_issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/delete"
        ))
        .form(&[("client_updated_at", stamp.as_str())])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "personal owner");
}

// ── Route 9: POST .../status (`change_status`, JSON) ──────────────

#[tokio::test]
async fn viewer_cannot_change_status_by_json_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/{issue_id}/status"))
        .json(&serde_json::json!({
            "status": "in_progress",
            "client_updated_at": "irrelevant",
        }))
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let stamp = lock_stamp(&app, &project_id, &issue_id).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/{issue_id}/status"))
        .json(&serde_json::json!({
            "status": "in_progress",
            "client_updated_at": stamp,
        }))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let stamp = lock_stamp(&app, &personal_project_id, &personal_issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/status"
        ))
        .json(&serde_json::json!({
            "status": "in_progress",
            "client_updated_at": stamp,
        }))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "personal owner");
}

// ── Route 10: POST .../status/board (`change_status_form`) ────────

#[tokio::test]
async fn viewer_cannot_change_status_from_the_board_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/status/board"
        ))
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", "irrelevant"),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let stamp = lock_stamp(&app, &project_id, &issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/status/board"
        ))
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", stamp.as_str()),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let stamp = lock_stamp(&app, &personal_project_id, &personal_issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/status/board"
        ))
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", stamp.as_str()),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "personal owner");
}

// ── Route 11: POST .../status/detail (`change_status_form_detail`) ─

#[tokio::test]
async fn viewer_cannot_change_status_from_the_detail_page_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/status/detail"
        ))
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", "irrelevant"),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let stamp = lock_stamp(&app, &project_id, &issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/status/detail"
        ))
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", stamp.as_str()),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let stamp = lock_stamp(&app, &personal_project_id, &personal_issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/status/detail"
        ))
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", stamp.as_str()),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "personal owner");
}

// ── Route 12: POST .../status/list (`change_status_form_list`) ────

#[tokio::test]
async fn viewer_cannot_change_status_from_the_list_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/status/list"
        ))
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", "irrelevant"),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let stamp = lock_stamp(&app, &project_id, &issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/status/list"
        ))
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", stamp.as_str()),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let stamp = lock_stamp(&app, &personal_project_id, &personal_issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/status/list"
        ))
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", stamp.as_str()),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "personal owner");
}

// ── Route 13: POST .../schedule (`change_schedule`, JSON) ─────────

#[tokio::test]
async fn viewer_cannot_change_schedule_by_json_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;
    let tomorrow = (chrono::Utc::now() + chrono::Duration::days(1))
        .format("%Y-%m-%d")
        .to_string();

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/schedule"
        ))
        .json(&serde_json::json!({
            "planned_start_at": format!("{tomorrow}T09:00"),
            "planned_end_at": format!("{tomorrow}T10:00"),
            "client_updated_at": "irrelevant",
        }))
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let stamp = lock_stamp(&app, &project_id, &issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/schedule"
        ))
        .json(&serde_json::json!({
            "planned_start_at": format!("{tomorrow}T09:00"),
            "planned_end_at": format!("{tomorrow}T10:00"),
            "client_updated_at": stamp,
        }))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "member");

    let (_owner_id, personal_project_id, personal_issue_id) = personal_owner_with_issue(&app).await;
    let stamp = lock_stamp(&app, &personal_project_id, &personal_issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/schedule"
        ))
        .json(&serde_json::json!({
            "planned_start_at": format!("{tomorrow}T09:00"),
            "planned_end_at": format!("{tomorrow}T10:00"),
            "client_updated_at": stamp,
        }))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "personal owner");
}

// ── Route 14: POST .../schedule/move (`change_schedule_move`) ─────

#[tokio::test]
async fn viewer_cannot_move_a_scheduled_issue_member_and_personal_owner_can() {
    let app = TestApp::spawn().await;
    let (admin_id, team_id, project_id, _plain_issue_id) = team_project_with_issue(&app).await;
    let issue_id = create_scheduled_issue(&app, &project_id, &admin_id).await;
    let target_date = (chrono::Utc::now() + chrono::Duration::days(2))
        .format("%Y-%m-%d")
        .to_string();

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/schedule/move"
        ))
        .form(&[
            ("target_date", target_date.as_str()),
            ("client_updated_at", "irrelevant"),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");

    add_member(&app, &team_id).await;
    let stamp = lock_stamp(&app, &project_id, &issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/schedule/move"
        ))
        .form(&[
            ("target_date", target_date.as_str()),
            ("client_updated_at", stamp.as_str()),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "member");

    let (owner_id, personal_project_id, _personal_issue_id) = personal_owner_with_issue(&app).await;
    let personal_issue_id = create_scheduled_issue(&app, &personal_project_id, &owner_id).await;
    let stamp = lock_stamp(&app, &personal_project_id, &personal_issue_id).await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{personal_project_id}/issues/{personal_issue_id}/schedule/move"
        ))
        .form(&[
            ("target_date", target_date.as_str()),
            ("client_updated_at", stamp.as_str()),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "personal owner");
}

// ── Non-member concealment (`FR-TEAM-004`): `404`, never `403` ────
//
// `writable_project`'s first action is `find_accessible`, unchanged
// by this unit -- a non-member fails there, before the role branch
// this unit added is ever reached. `confirmation.rs`'s
// `authorisation_matches_the_corresponding_post_per_route` already
// holds this for `delete_confirm`/`delete`; these two cover a write
// route and a JSON route the existing suite does not.

#[tokio::test]
async fn a_non_member_gets_404_not_403_on_create() {
    let app = TestApp::spawn().await;
    let (_admin_id, _team_id, project_id, _issue_id) = team_project_with_issue(&app).await;

    let stranger = TestUser::new("stranger");
    register_and_login(&app, &stranger).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/new"))
        .form(&issue_form("Stranger's issue", "irrelevant"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_non_member_gets_404_not_403_on_the_json_status_route() {
    let app = TestApp::spawn().await;
    let (_admin_id, _team_id, project_id, issue_id) = team_project_with_issue(&app).await;

    let stranger = TestUser::new("stranger");
    register_and_login(&app, &stranger).await;
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/{issue_id}/status"))
        .json(&serde_json::json!({
            "status": "in_progress",
            "client_updated_at": "irrelevant",
        }))
        .await;
    assert_eq!(resp.status_code(), StatusCode::NOT_FOUND);
}

// ── Reads stay reads ───────────────────────────────────────────────
//
// `RFC 035` §2 does not touch `find_accessible`; this is the direct
// evidence that the pure-read sites `project_detail` and
// `health_indicator_basis` were correctly left alone.

#[tokio::test]
async fn a_viewer_still_reads_the_project_page_and_the_health_basis() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, _issue_id) = team_project_with_issue(&app).await;
    add_viewer(&app, &team_id).await;

    let resp = app.server.get(&format!("/projects/{project_id}")).await;
    assert_eq!(resp.status_code(), StatusCode::OK, "project_detail");

    let resp = app
        .server
        .get(&format!("/projects/{project_id}/health/staleness/basis"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK, "health_indicator_basis");
}

// ── `PERM-002` (`RFC 035` §3): controls a refused actor cannot use ──
//
// `PERM-001` proved the route; this proves the half a user sees --
// a control is rendered only to an actor the server would accept.
// One test per surface, each asserting both halves on the same
// request sequence (absence of the control for a viewer, the route
// still refusing a viewer's POST regardless of what rendered), a
// negative control (a member sees exactly the control the viewer did
// not, ruling out a test that would also pass against broken
// rendering), and that a refused actor still sees at least one value
// the page must keep. Assertions are on structure (`href`/`action`
// substrings), never on translated copy.

#[tokio::test]
async fn viewer_sees_no_board_write_controls_member_does_and_the_route_still_refuses() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;
    let status_action = format!("/projects/{project_id}/issues/{issue_id}/status/board");
    let new_issue_href = format!("/projects/{project_id}/issues/new");

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}?view=board"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK);
    let body = resp.text();
    for needle in [
        status_action.as_str(),
        "draggable=\"true\"",
        "draggable=\"false\"",
        new_issue_href.as_str(),
    ] {
        assert!(
            !body.contains(needle),
            "a viewer must see no board write control -- found {needle:?}: {body}"
        );
    }
    assert!(
        body.contains(&format!("data-issue-id=\"{issue_id}\"")),
        "a viewer must still see the issue card itself: {body}"
    );

    let resp = app
        .server
        .post(&status_action)
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", "irrelevant"),
        ])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::FORBIDDEN,
        "the route itself still refuses a viewer regardless of what rendered"
    );

    // Negative control: a member sees exactly the controls the viewer
    // did not, ruling out a test that would pass against rendering
    // that is simply broken for everyone.
    add_member(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}?view=board"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains(&status_action),
        "a member must see the board status form: {body}"
    );
    assert!(
        body.contains("draggable=\"true\""),
        "a member must see the drag affordance: {body}"
    );
    assert!(
        body.contains(&new_issue_href),
        "a member must see the new-issue link: {body}"
    );
}

#[tokio::test]
async fn viewer_sees_no_list_write_controls_member_does_and_the_route_still_refuses() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;
    let status_action = format!("/projects/{project_id}/issues/{issue_id}/status/list");
    let new_issue_href = format!("/projects/{project_id}/issues/new");

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}?view=list"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK);
    let body = resp.text();
    for needle in [status_action.as_str(), new_issue_href.as_str()] {
        assert!(
            !body.contains(needle),
            "a viewer must see no list write control -- found {needle:?}: {body}"
        );
    }
    assert!(
        body.contains("Issue"),
        "a viewer must still see the issue's own row: {body}"
    );

    let resp = app
        .server
        .post(&status_action)
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", "irrelevant"),
        ])
        .await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN);

    // Negative control.
    add_member(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}?view=list"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK);
    let body = resp.text();
    assert!(
        body.contains(&status_action),
        "a member must see the list row's status form: {body}"
    );
    assert!(
        body.contains(&new_issue_href),
        "a member must see the new-issue link: {body}"
    );
}

#[tokio::test]
async fn viewer_sees_no_detail_write_controls_but_keeps_the_required_values_member_does() {
    let app = TestApp::spawn().await;
    let (admin_id, team_id, project_id, _plain_issue_id) = team_project_with_issue(&app).await;
    // Scheduled, not plain: this is the only issue shape that
    // exercises the move card's own read-only fallback (`RFC 035`
    // §2's "its schedule as a value" must still render).
    let issue_id = create_scheduled_issue(&app, &project_id, &admin_id).await;
    let edit_href = format!("/projects/{project_id}/issues/{issue_id}/edit");
    let delete_href = format!("/projects/{project_id}/issues/{issue_id}/delete");
    let status_action = format!("/projects/{project_id}/issues/{issue_id}/status/detail");
    let move_action = format!("/projects/{project_id}/issues/{issue_id}/schedule/move");
    let sub_issue_href = format!("/projects/{project_id}/issues/{issue_id}/sub-issues/new");
    // `COM-002` round 2: the comment form's own action is a sixth
    // write control on this page, the same property `PERM-002`
    // established one unit ago for the other five.
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    add_viewer(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK);
    let body = resp.text();
    for needle in [
        edit_href.as_str(),
        delete_href.as_str(),
        status_action.as_str(),
        move_action.as_str(),
        sub_issue_href.as_str(),
        comments_action.as_str(),
    ] {
        assert!(
            !body.contains(needle),
            "a viewer must see no detail write control -- found {needle:?}: {body}"
        );
    }
    assert!(
        body.contains("Scheduled Issue"),
        "a viewer must still see the issue's own title: {body}"
    );

    let resp = app
        .server
        .post(&status_action)
        .form(&[
            ("status", "in_progress"),
            ("client_updated_at", "irrelevant"),
        ])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::FORBIDDEN,
        "status/detail still refuses regardless of what rendered"
    );
    let resp = app
        .server
        .post(&move_action)
        .form(&[
            ("target_date", "2026-12-20"),
            ("client_updated_at", "irrelevant"),
        ])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::FORBIDDEN,
        "schedule/move still refuses regardless of what rendered"
    );

    // Negative control: a member sees every one of the six controls
    // the viewer did not.
    add_member(&app, &team_id).await;
    let resp = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await;
    assert_eq!(resp.status_code(), StatusCode::OK);
    let body = resp.text();
    for needle in [
        edit_href.as_str(),
        delete_href.as_str(),
        status_action.as_str(),
        move_action.as_str(),
        sub_issue_href.as_str(),
        comments_action.as_str(),
    ] {
        assert!(
            body.contains(needle),
            "a member must see the detail write control -- missing {needle:?}: {body}"
        );
    }
}

// ── Routes 7, 8: POST .../comments/{comment_id}/answer and /withdraw
// (`QST-002`, `RFC 050` D2, D4) ─────────────────────────────────────
// "Whoever may modify the issue may close any question on it" --
// strictly wider than "the asker alone", so both the asker and a
// second member (who never asked it) must succeed, and a viewer
// must still be refused, the same trio every other route above
// asserts.

/// The id of the one comment on `issue_id` whose body is exactly
/// `body` -- read through the real storage call, the same shortcut
/// `issue_comments.rs`'s own test file already takes.
async fn comment_id_by_body(app: &TestApp, issue_id: &str, body: &str) -> String {
    issue_comments::list_for_issue(&app.db, issue_id)
        .await
        .expect("list comments")
        .into_iter()
        .find(|c| c.body == body)
        .unwrap_or_else(|| panic!("no comment with body {body:?}"))
        .id
}

#[tokio::test]
async fn the_asker_can_answer_their_own_question_another_member_can_too_a_viewer_is_refused() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    // The asker: a fresh team member, not the admin.
    let _asker_id = add_member(&app, &team_id).await;
    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "Asker's own question"), ("is_question", "true")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);
    let comment_id = comment_id_by_body(&app, &issue_id, "Asker's own question").await;
    let answer_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/answer");

    let resp = app.server.post(&answer_action).await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "the asker");

    // A second question, answered by a *different* member -- D2's
    // wider rule, not the asker alone.
    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "A second question"), ("is_question", "true")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);
    let second_id = comment_id_by_body(&app, &issue_id, "A second question").await;
    let second_answer_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{second_id}/answer");

    add_member(&app, &team_id).await;
    let resp = app.server.post(&second_answer_action).await;
    assert_eq!(
        resp.status_code(),
        StatusCode::SEE_OTHER,
        "a different member"
    );

    // A viewer may not close anything, regardless of who asked.
    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "A third question"), ("is_question", "true")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);
    let third_id = comment_id_by_body(&app, &issue_id, "A third question").await;
    let third_answer_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{third_id}/answer");

    add_viewer(&app, &team_id).await;
    let resp = app.server.post(&third_answer_action).await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");
}

#[tokio::test]
async fn the_asker_can_withdraw_their_own_question_another_member_can_too_a_viewer_is_refused() {
    let app = TestApp::spawn().await;
    let (_admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    let _asker_id = add_member(&app, &team_id).await;
    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "Asker's own question"), ("is_question", "true")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);
    let comment_id = comment_id_by_body(&app, &issue_id, "Asker's own question").await;
    let withdraw_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/withdraw");

    let resp = app.server.post(&withdraw_action).await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER, "the asker");

    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "A second question"), ("is_question", "true")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);
    let second_id = comment_id_by_body(&app, &issue_id, "A second question").await;
    let second_withdraw_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{second_id}/withdraw");

    add_member(&app, &team_id).await;
    let resp = app.server.post(&second_withdraw_action).await;
    assert_eq!(
        resp.status_code(),
        StatusCode::SEE_OTHER,
        "a different member"
    );

    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "A third question"), ("is_question", "true")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);
    let third_id = comment_id_by_body(&app, &issue_id, "A third question").await;
    let third_withdraw_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{third_id}/withdraw");

    add_viewer(&app, &team_id).await;
    let resp = app.server.post(&third_withdraw_action).await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "viewer");
}
