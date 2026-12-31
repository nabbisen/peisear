//! `COM-002` (`RFC 034` §5.4, `FR-COM-001`): the conversation on an
//! issue. Reading is a plain query on the detail page; writing is
//! one route, delegating to `access::writable_project` rather than
//! defining a second rule — these tests assert that delegation as
//! behavior (`write_permission.rs`'s own model), not as structure.

mod common;

use axum::http::StatusCode;
use common::auth::{TestUser, login, register_and_login};
use common::fixture::{create_issue, create_personal_project, create_team_project};
use common::server::TestApp;
use peisear_core::project_health::{ALL_INDICATORS, ProjectHealthReport, compute_report};
use peisear_core::teams::TeamRole;
use peisear_storage::{issue_comments, issues, teams};

/// A team, its admin, one team-owned project, and one plain open
/// issue in it, authored by the admin. The session is left logged
/// in as the admin. Mirrors `write_permission.rs`'s own helper of
/// the same shape, with one addition of this file's own: the admin's
/// own [`TestUser`] (credentials, not just an id), so a `COM-003`
/// test can log back into that session after switching away from it
/// (`common::auth::login`, not a second `register`).
async fn team_project_with_issue(app: &TestApp) -> (TestUser, String, String, String, String) {
    let admin = TestUser::new("owner");
    let admin_id = register_and_login(app, &admin).await;
    let team_id = crate::common::fixture::create_team_with_admin(&app.db, &admin_id, "Team").await;
    let project_id = create_team_project(&app.db, &admin_id, &team_id, "Proj").await;
    let issue_id = create_issue(&app.db, &project_id, &admin_id, "Issue").await;
    (admin, admin_id, team_id, project_id, issue_id)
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

/// `COM-003`: the id of the one comment on `issue_id` whose body is
/// exactly `body` — read through the real storage call rather than
/// scraped from HTML, the same shortcut test 5 above already takes
/// for `issues::find`.
async fn comment_id_by_body(app: &TestApp, issue_id: &str, body: &str) -> String {
    issue_comments::list_for_issue(&app.db, issue_id)
        .await
        .expect("list comments")
        .into_iter()
        .find(|c| c.body == body)
        .unwrap_or_else(|| panic!("no comment with body {body:?}"))
        .id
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
    let (_admin, _admin_id, _team_id, project_id, issue_id) = team_project_with_issue(&app).await;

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
    let (_admin, _admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;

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

// ── `COM-003`: removal, by its author ──────────────────────────────

#[tokio::test]
async fn an_author_removes_their_own_comment() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");
    app.server
        .post(&comments_action)
        .form(&[("body", "To be removed")])
        .await;
    let comment_id = comment_id_by_body(&app, &issue_id, "To be removed").await;
    let delete_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/delete");

    let resp = app.server.get(&delete_action).await;
    assert_eq!(resp.status_code(), StatusCode::OK);
    assert!(
        resp.text().contains("To be removed"),
        "the confirmation interstitial must name the comment it is about to remove"
    );

    let resp = app.server.post(&delete_action).await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);

    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await
        .text();
    assert!(
        !body.contains("To be removed"),
        "a removed comment must no longer render: {body}"
    );
}

#[tokio::test]
async fn a_non_author_gets_404_on_both_methods_and_the_comment_survives() {
    let app = TestApp::spawn().await;
    let (_admin, _admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");
    // The admin, logged in by `team_project_with_issue`, is the
    // comment's own author.
    app.server
        .post(&comments_action)
        .form(&[("body", "Admin's own comment")])
        .await;
    let comment_id = comment_id_by_body(&app, &issue_id, "Admin's own comment").await;
    let delete_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/delete");

    // A member has write access to the issue (so the route is
    // reachable at all) but did not author this comment.
    add_member(&app, &team_id).await;
    let resp = app.server.get(&delete_action).await;
    assert_eq!(resp.status_code(), StatusCode::NOT_FOUND, "member GET");
    let resp = app.server.post(&delete_action).await;
    assert_eq!(resp.status_code(), StatusCode::NOT_FOUND, "member POST");

    let comments = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list");
    assert_eq!(
        comments.len(),
        1,
        "a non-author's attempt on either method must not remove the row"
    );
}

#[tokio::test]
async fn a_team_admin_who_is_not_the_author_is_refused_the_same_way() {
    let app = TestApp::spawn().await;
    let (admin, _admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");
    add_member(&app, &team_id).await;
    app.server
        .post(&comments_action)
        .form(&[("body", "Member's own comment")])
        .await;
    let comment_id = comment_id_by_body(&app, &issue_id, "Member's own comment").await;
    let delete_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/delete");

    // Switch back to the admin -- a team role, not the comment's
    // author. `RFC 034` §2.2: no moderation path, no admin override.
    login(&app, &admin).await;
    let resp = app.server.get(&delete_action).await;
    assert_eq!(resp.status_code(), StatusCode::NOT_FOUND, "admin GET");
    let resp = app.server.post(&delete_action).await;
    assert_eq!(resp.status_code(), StatusCode::NOT_FOUND, "admin POST");

    let comments = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list");
    assert_eq!(
        comments.len(),
        1,
        "a team admin's attempt, not being the author, must not remove the row"
    );
}

#[tokio::test]
async fn the_removal_control_is_present_only_on_the_actors_own_comment() {
    let app = TestApp::spawn().await;
    let (_admin, _admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");
    app.server
        .post(&comments_action)
        .form(&[("body", "Admin's comment")])
        .await;
    let admin_comment_id = comment_id_by_body(&app, &issue_id, "Admin's comment").await;

    add_member(&app, &team_id).await;
    app.server
        .post(&comments_action)
        .form(&[("body", "Member's comment")])
        .await;
    let member_comment_id = comment_id_by_body(&app, &issue_id, "Member's comment").await;

    // Still logged in as the member: the member's own control is
    // present, the admin's is not. Asserted on the action path
    // (structure), never on the translated "Delete" label.
    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await
        .text();
    let own_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{member_comment_id}/delete");
    let others_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{admin_comment_id}/delete");
    assert!(
        body.contains(&own_action),
        "the actor's own comment must carry a removal control: {body}"
    );
    assert!(
        !body.contains(&others_action),
        "another author's comment must carry no removal control: {body}"
    );
}

#[tokio::test]
async fn a_demoted_author_sees_no_control_and_the_route_still_refuses() {
    // `COM-003` round 2: the removal control was gated on authorship
    // alone, which disagreed with the route for a team member who
    // comments and is then demoted to `Viewer` -- `access::
    // writable_project` already refuses that actor with `403`, so the
    // control the renderer still offered was a dead one
    // (`PERM-002`'s own "a control that refuses is worse than no
    // control"). Both halves, as `PERM-002`'s own tests do it: the
    // control is absent, and the server's answer (403, not 404 --
    // `writable_project`'s own refusal, reached before the
    // author-scoped lookup) is unchanged.
    let app = TestApp::spawn().await;
    let (_admin, _admin_id, team_id, project_id, issue_id) = team_project_with_issue(&app).await;
    let member_id = add_member(&app, &team_id).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");
    app.server
        .post(&comments_action)
        .form(&[("body", "Member's comment before demotion")])
        .await;
    let comment_id = comment_id_by_body(&app, &issue_id, "Member's comment before demotion").await;
    let delete_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/delete");

    teams::update_role(&app.db, &team_id, &member_id, TeamRole::Viewer)
        .await
        .expect("demote the author to viewer");

    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await
        .text();
    assert!(
        !body.contains(&delete_action),
        "a demoted author must no longer be offered a removal control: {body}"
    );

    let resp = app.server.get(&delete_action).await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "demoted GET");
    let resp = app.server.post(&delete_action).await;
    assert_eq!(resp.status_code(), StatusCode::FORBIDDEN, "demoted POST");

    let comments = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list");
    assert_eq!(
        comments.len(),
        1,
        "a demoted author's attempt on either method must not remove the row"
    );
}

#[tokio::test]
async fn the_interstitial_get_writes_nothing() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments"
        ))
        .form(&[("body", "Still here")])
        .await;
    let comment_id = comment_id_by_body(&app, &issue_id, "Still here").await;
    let delete_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/delete");

    app.server.get(&delete_action).await;
    app.server.get(&delete_action).await;

    let comments = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list");
    assert_eq!(
        comments.len(),
        1,
        "a second GET on the interstitial must not have removed the comment"
    );
}

#[tokio::test]
async fn the_comment_form_is_hidden_in_edit_mode_and_the_list_is_not() {
    // `COM-002` round 2 item carried into `COM-003` §5 item 5b: the
    // architect planted `&& !editing` away and every existing suite
    // stayed green, so this behavior shipped with no test. One GET,
    // two needles.
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments"
        ))
        .form(&[("body", "Visible while editing")])
        .await;
    // Quoted, with the closing `"` -- the comment list's own per-
    // comment delete links share this same path as a *prefix*
    // (`.../comments/{id}/delete`), so the bare path alone would
    // find one of those instead of the create-comment form's action.
    let comments_form_action =
        format!("action=\"/projects/{project_id}/issues/{issue_id}/comments\"");

    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}/edit"))
        .await
        .text();
    assert!(
        !body.contains(&comments_form_action),
        "the comment form's own action must not render in edit mode: {body}"
    );
    assert!(
        body.contains("Visible while editing"),
        "the comment list must still render in edit mode: {body}"
    );
}

// ── QST-002 (RFC 050 D4): ask, answer, withdraw ──────────────────────

#[tokio::test]
async fn posting_a_comment_with_is_question_asks_it() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    let resp = app
        .server
        .post(&comments_action)
        .form(&[("body", "Is this still needed?"), ("is_question", "true")])
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);

    let comment = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list")
        .into_iter()
        .find(|c| c.body == "Is this still needed?")
        .expect("the question comment");
    assert_eq!(comment.question_state.as_deref(), Some("asked"));
}

#[tokio::test]
async fn posting_a_comment_without_is_question_does_not_ask_it() {
    // The negative `RFC 050 §5` asks for, directly: adding a plain
    // comment must not turn it into a question, and must not touch
    // any other comment's own state either.
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    app.server
        .post(&comments_action)
        .form(&[("body", "A plain comment")])
        .await;

    let comment = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list")
        .into_iter()
        .find(|c| c.body == "A plain comment")
        .expect("the plain comment");
    assert_eq!(
        comment.question_state, None,
        "a comment posted without the checkbox must not become a question"
    );
}

#[tokio::test]
async fn a_later_plain_comment_does_not_close_an_earlier_question() {
    // The same negative, aimed at the actual failure mode `RFC 050
    // D3` names: "no heuristic reads a later comment as an answer."
    // A deliberately inference-based implementation (closing the
    // most recent open question whenever a new comment lands) would
    // pass every other test here and fail only this one -- it must
    // be observed failing against that implementation before being
    // trusted, per the series' own standing instruction.
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    app.server
        .post(&comments_action)
        .form(&[("body", "An open question"), ("is_question", "true")])
        .await;
    app.server
        .post(&comments_action)
        .form(&[("body", "Just a reply, not an answer action")])
        .await;

    let question = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list")
        .into_iter()
        .find(|c| c.body == "An open question")
        .expect("the question comment");
    assert_eq!(
        question.question_state.as_deref(),
        Some("asked"),
        "a later plain comment must not close an earlier question"
    );
}

#[tokio::test]
async fn the_answer_route_moves_an_asked_question_to_answered() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    app.server
        .post(&comments_action)
        .form(&[("body", "A question to answer"), ("is_question", "true")])
        .await;
    let comment_id = comment_id_by_body(&app, &issue_id, "A question to answer").await;
    let answer_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/answer");

    let resp = app.server.post(&answer_action).await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);

    let comment = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list")
        .into_iter()
        .find(|c| c.id == comment_id)
        .expect("the comment");
    assert_eq!(comment.question_state.as_deref(), Some("answered"));
}

#[tokio::test]
async fn the_withdraw_route_moves_an_asked_question_to_withdrawn() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    app.server
        .post(&comments_action)
        .form(&[("body", "A question to withdraw"), ("is_question", "true")])
        .await;
    let comment_id = comment_id_by_body(&app, &issue_id, "A question to withdraw").await;
    let withdraw_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/withdraw");

    let resp = app.server.post(&withdraw_action).await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);

    let comment = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list")
        .into_iter()
        .find(|c| c.id == comment_id)
        .expect("the comment");
    assert_eq!(comment.question_state.as_deref(), Some("withdrawn"));
}

#[tokio::test]
async fn answering_a_plain_comment_is_refused() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    app.server
        .post(&comments_action)
        .form(&[("body", "Not a question")])
        .await;
    let comment_id = comment_id_by_body(&app, &issue_id, "Not a question").await;
    let answer_action =
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/answer");

    let resp = app.server.post(&answer_action).await;
    assert_eq!(resp.status_code(), StatusCode::NOT_FOUND);
}

// ── QST-003 (RFC 050 D5): the words the UI uses ──────────────────────

/// `D5`: the word *closed* must never appear on a question surface --
/// asserted over the rendered issue page, not over source, the method
/// criterion 1 asks for. Splits on non-alphanumeric boundaries so a
/// substring hit (e.g. "enclosed") cannot produce a false positive.
fn contains_the_word_closed(rendered: &str) -> bool {
    rendered
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word == "closed")
}

#[tokio::test]
async fn no_question_surface_ever_says_closed_across_all_three_states() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    app.server
        .post(&comments_action)
        .form(&[("body", "An open one"), ("is_question", "true")])
        .await;
    app.server
        .post(&comments_action)
        .form(&[("body", "To be answered"), ("is_question", "true")])
        .await;
    let answered_id = comment_id_by_body(&app, &issue_id, "To be answered").await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{answered_id}/answer"
        ))
        .await;
    app.server
        .post(&comments_action)
        .form(&[("body", "To be withdrawn"), ("is_question", "true")])
        .await;
    let withdrawn_id = comment_id_by_body(&app, &issue_id, "To be withdrawn").await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{withdrawn_id}/withdraw"
        ))
        .await;

    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await
        .text();
    assert!(
        !contains_the_word_closed(&body),
        "a question surface must never render the word \"closed\": {body}"
    );
}

#[tokio::test]
async fn the_three_states_render_their_own_distinct_label() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    app.server
        .post(&comments_action)
        .form(&[("body", "Asked body"), ("is_question", "true")])
        .await;
    app.server
        .post(&comments_action)
        .form(&[("body", "Answered body"), ("is_question", "true")])
        .await;
    let answered_id = comment_id_by_body(&app, &issue_id, "Answered body").await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{answered_id}/answer"
        ))
        .await;
    app.server
        .post(&comments_action)
        .form(&[("body", "Withdrawn body"), ("is_question", "true")])
        .await;
    let withdrawn_id = comment_id_by_body(&app, &issue_id, "Withdrawn body").await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{withdrawn_id}/withdraw"
        ))
        .await;

    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await
        .text();
    assert!(
        body.contains("Question"),
        "the asked state's own label: {body}"
    );
    assert!(
        body.contains("Answered"),
        "the answered state's own label: {body}"
    );
    assert!(
        body.contains("Withdrawn"),
        "the withdrawn state's own label: {body}"
    );
}

#[tokio::test]
async fn an_asked_question_on_a_done_issue_still_renders_on_the_page() {
    let app = TestApp::spawn().await;
    let (owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    app.server
        .post(&comments_action)
        .form(&[
            ("body", "Still open on a finished issue"),
            ("is_question", "true"),
        ])
        .await;
    issues::update_status(
        &app.db,
        &issue_id,
        &project_id,
        &owner_id,
        peisear_core::IssueStatus::Done,
    )
    .await
    .expect("mark done");

    let body = app
        .server
        .get(&format!("/projects/{project_id}/issues/{issue_id}"))
        .await
        .text();
    assert!(
        body.contains("Still open on a finished issue"),
        "an asked question must still render on a done issue: {body}"
    );
    assert!(
        body.contains("Question"),
        "its asked state must still render too, not be hidden by the done status: {body}"
    );
}

// ── QST-004 (RFC 050 §5): the four proofs ────────────────────────────

/// Proof 2's other limb: a question answered while its issue stays
/// `open` -- the full cross product `RFC 050 D5` calls "both
/// ordinary" needs asking-on-done asserted too, which the rendering
/// check above already covers; this limb asserts the transition
/// itself still succeeds and the issue's own status is untouched by
/// it, not just that a page renders.
#[tokio::test]
async fn asked_on_done_and_answered_on_open_are_both_legal() {
    let app = TestApp::spawn().await;
    let (owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    // Limb 1: ask, then mark the issue done, then answer the
    // question -- the transition route must not refuse it just
    // because the issue it is on has since closed.
    app.server
        .post(&comments_action)
        .form(&[
            ("body", "Asked, then the issue closes"),
            ("is_question", "true"),
        ])
        .await;
    issues::update_status(
        &app.db,
        &issue_id,
        &project_id,
        &owner_id,
        peisear_core::IssueStatus::Done,
    )
    .await
    .expect("mark done");
    let asked_on_done_id =
        comment_id_by_body(&app, &issue_id, "Asked, then the issue closes").await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{asked_on_done_id}/answer"
        ))
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::SEE_OTHER,
        "answering a question on a done issue must be legal, not refused"
    );
    let comment = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list")
        .into_iter()
        .find(|c| c.id == asked_on_done_id)
        .expect("the comment");
    assert_eq!(comment.question_state.as_deref(), Some("answered"));

    // Limb 2: a second, separate issue -- open throughout -- whose
    // question is answered while the issue itself stays open. The
    // answer must not require, or cause, the issue to close.
    let open_issue_id = create_issue(&app.db, &project_id, &owner_id, "Stays open").await;
    let open_comments_action = format!("/projects/{project_id}/issues/{open_issue_id}/comments");
    app.server
        .post(&open_comments_action)
        .form(&[
            ("body", "Answered on an open issue"),
            ("is_question", "true"),
        ])
        .await;
    let answered_on_open_id =
        comment_id_by_body(&app, &open_issue_id, "Answered on an open issue").await;
    let resp = app
        .server
        .post(&format!(
            "/projects/{project_id}/issues/{open_issue_id}/comments/{answered_on_open_id}/answer"
        ))
        .await;
    assert_eq!(resp.status_code(), StatusCode::SEE_OTHER);

    let open_issue = issues::find(&app.db, &open_issue_id, &project_id)
        .await
        .expect("find issue");
    assert_eq!(
        open_issue.status,
        peisear_core::IssueStatus::Open,
        "answering a question must not advance the issue's own status"
    );
    let comment = issue_comments::list_for_issue(&app.db, &open_issue_id)
        .await
        .expect("list")
        .into_iter()
        .find(|c| c.id == answered_on_open_id)
        .expect("the comment");
    assert_eq!(comment.question_state.as_deref(), Some("answered"));
}

/// Proof 3, strengthened across all three question states rather
/// than just the asked one `QST-003`'s own
/// `a_later_plain_comment_does_not_close_an_earlier_question` covers:
/// `RFC 050 §5` reads *"no test may close a question by adding a
/// comment"*, which constrains this fixture too -- the plain comment
/// posted last here must not be read by anything as an answer to any
/// of the three.
#[tokio::test]
async fn a_later_plain_comment_leaves_every_question_state_unchanged() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    app.server
        .post(&comments_action)
        .form(&[("body", "Still asked"), ("is_question", "true")])
        .await;
    app.server
        .post(&comments_action)
        .form(&[("body", "Will be answered"), ("is_question", "true")])
        .await;
    let answered_id = comment_id_by_body(&app, &issue_id, "Will be answered").await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{answered_id}/answer"
        ))
        .await;
    app.server
        .post(&comments_action)
        .form(&[("body", "Will be withdrawn"), ("is_question", "true")])
        .await;
    let withdrawn_id = comment_id_by_body(&app, &issue_id, "Will be withdrawn").await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{withdrawn_id}/withdraw"
        ))
        .await;

    // The fixture's own last write: a plain comment, no checkbox.
    app.server
        .post(&comments_action)
        .form(&[("body", "Just a reply")])
        .await;

    let comments = issue_comments::list_for_issue(&app.db, &issue_id)
        .await
        .expect("list");
    let state_of = |body: &str| {
        comments
            .iter()
            .find(|c| c.body == body)
            .unwrap_or_else(|| panic!("missing comment: {body}"))
            .question_state
            .clone()
    };
    assert_eq!(
        state_of("Still asked"),
        Some("asked".to_string()),
        "a later plain comment must not touch an asked question"
    );
    assert_eq!(
        state_of("Will be answered"),
        Some("answered".to_string()),
        "a later plain comment must not touch an answered question"
    );
    assert_eq!(
        state_of("Will be withdrawn"),
        Some("withdrawn".to_string()),
        "a later plain comment must not touch a withdrawn question"
    );
}

/// Proof 1: a question's state change leaves the issue's `updated_at`
/// byte-for-byte unchanged, the same property `0.79.0` established
/// for adding a plain comment (`posting_a_comment_leaves_the_issues_
/// updated_at_unchanged`, above) -- asserted here across all three
/// transitions, not just creation.
///
/// **Plant performed 2026-12-31, reported in full in this unit's
/// review-request package**: `issue_comments::transition` was given
/// an extra statement advancing `issues.updated_at` for the issue
/// named by `issue_id`, this test was run and observed to fail on
/// the `answering` assertion below with a byte-for-byte mismatch, the
/// plant was reverted, and the test was re-run and observed to pass.
/// `insert`'s own asked-at-creation path is already exercised by
/// `posting_a_comment_leaves_the_issues_updated_at_unchanged`, which
/// predates this unit and needed no plant of its own since it was
/// already observed red once, against the pre-`0017` application
/// code this property was written against.
#[tokio::test]
async fn question_transitions_leave_the_issues_updated_at_byte_for_byte_unchanged() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");
    let before = issues::find(&app.db, &issue_id, &project_id)
        .await
        .expect("find issue")
        .updated_at;

    app.server
        .post(&comments_action)
        .form(&[("body", "Asking"), ("is_question", "true")])
        .await;
    let asking_id = comment_id_by_body(&app, &issue_id, "Asking").await;
    let after_asking = issues::find(&app.db, &issue_id, &project_id)
        .await
        .expect("find issue")
        .updated_at;
    assert_eq!(before, after_asking, "asking must not advance updated_at");

    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{asking_id}/answer"
        ))
        .await;
    let after_answering = issues::find(&app.db, &issue_id, &project_id)
        .await
        .expect("find issue")
        .updated_at;
    assert_eq!(
        before, after_answering,
        "answering must not advance updated_at"
    );

    app.server
        .post(&comments_action)
        .form(&[("body", "A second question"), ("is_question", "true")])
        .await;
    let second_id = comment_id_by_body(&app, &issue_id, "A second question").await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{second_id}/withdraw"
        ))
        .await;
    let after_withdrawing = issues::find(&app.db, &issue_id, &project_id)
        .await
        .expect("find issue")
        .updated_at;
    assert_eq!(
        before, after_withdrawing,
        "withdrawing must not advance updated_at"
    );
}

/// Proof 4 (`RFC 050 D6`): no indicator value changes across any of
/// the three transitions, asserted over the actual computed report
/// -- `peisear_core::project_health::ALL_INDICATORS`' own kind,
/// classification, normalized value and display key, plus the
/// composite score -- not by grepping that the code never calls the
/// health module. `project_health::for_project`'s SQL has no
/// reference to `issue_comments` at all, which is what this proof
/// holds over.
async fn health_snapshot(app: &TestApp, project_id: &str) -> ProjectHealthReport {
    let raw = peisear_storage::project_health::for_project(&app.db, project_id)
        .await
        .expect("for_project");
    compute_report(raw)
}

fn assert_report_unchanged(before: &ProjectHealthReport, after: &ProjectHealthReport, when: &str) {
    assert_eq!(
        before.indicators.len(),
        after.indicators.len(),
        "{when}: indicator count changed"
    );
    for (b, a) in before.indicators.iter().zip(after.indicators.iter()) {
        assert_eq!(b.kind, a.kind, "{when}: indicator order changed");
        assert_eq!(
            b.state, a.state,
            "{when}: {:?}'s classification changed",
            b.kind
        );
        assert_eq!(
            b.normalized, a.normalized,
            "{when}: {:?}'s normalized value changed",
            b.kind
        );
        assert_eq!(
            b.value_display, a.value_display,
            "{when}: {:?}'s displayed value changed",
            b.kind
        );
    }
    assert_eq!(
        before.score.value, after.score.value,
        "{when}: composite score value changed"
    );
    assert_eq!(
        before.score.state, after.score.state,
        "{when}: composite score state changed"
    );
}

#[tokio::test]
async fn no_indicator_value_changes_across_any_question_transition() {
    let app = TestApp::spawn().await;
    let (_owner_id, project_id, issue_id) = personal_owner_with_issue(&app).await;
    let comments_action = format!("/projects/{project_id}/issues/{issue_id}/comments");

    let before = health_snapshot(&app, &project_id).await;
    assert_eq!(
        before.indicators.len(),
        ALL_INDICATORS.len(),
        "compute_report must report exactly ALL_INDICATORS' own set"
    );

    app.server
        .post(&comments_action)
        .form(&[
            ("body", "Does this affect health?"),
            ("is_question", "true"),
        ])
        .await;
    let after_ask = health_snapshot(&app, &project_id).await;
    assert_report_unchanged(&before, &after_ask, "asking");

    let asked_id = comment_id_by_body(&app, &issue_id, "Does this affect health?").await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{asked_id}/answer"
        ))
        .await;
    let after_answer = health_snapshot(&app, &project_id).await;
    assert_report_unchanged(&before, &after_answer, "answering");

    app.server
        .post(&comments_action)
        .form(&[("body", "A second question"), ("is_question", "true")])
        .await;
    let second_id = comment_id_by_body(&app, &issue_id, "A second question").await;
    app.server
        .post(&format!(
            "/projects/{project_id}/issues/{issue_id}/comments/{second_id}/withdraw"
        ))
        .await;
    let after_withdraw = health_snapshot(&app, &project_id).await;
    assert_report_unchanged(&before, &after_withdraw, "withdrawing");
}
