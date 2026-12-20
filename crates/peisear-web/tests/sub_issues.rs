//! Phase C PR1 sub-issue hierarchy tests.
//!
//! Coverage:
//!
//! 1. `list_in_project` returns top-level only — sub-issues
//!    don't appear on the project's main board / list (§8.5).
//! 2. The issue detail page renders the Sub-issues section
//!    for a top-level issue, and not for a sub-issue.
//! 3. Creating a sub-issue links it to the parent and the
//!    parent's detail page lists it.
//! 4. The 1-level constraint is enforced — POSTing to a
//!    sub-issue's `/sub-issues/new` form returns a 400 with
//!    a clear validation message.
//! 5. Sub-issues follow the parent's sprint —
//!    `sprint_for_issue` for a sub-issue returns the parent's
//!    sprint id even though the sub-issue has no
//!    `sprint_issues` row.
//! 6. The sprint-assignment endpoint refuses to assign a
//!    sprint directly to a sub-issue (POST returns 400 with
//!    "follow the parent's sprint" message).
//! 7. `CLR-001`: that same endpoint refuses a read-only member
//!    with 403 before it ever reaches the sub-issue check
//!    above — authorization runs ahead of resource-state
//!    validation, not behind it.
//!
//! These together establish that sub-issues exist, are
//! reachable through the right URLs, and can't be made to
//! violate the spec's hierarchy/sprint rules.

mod common;

use axum::http::StatusCode;
use common::auth::{TestUser, register_and_login};
use common::fixture::{create_issue, create_personal_project};
use common::server::TestApp;
use peisear_core::teams::TeamRole;
use peisear_storage::teams;

/// Insert a sub-issue under an existing parent via storage.
/// Returns the new sub-issue's id. Used by tests that need a
/// sub-issue but don't want to exercise the form-post path.
async fn insert_sub_issue_via_storage(
    app: &TestApp,
    project_id: &str,
    parent_id: &str,
    author_id: &str,
    title: &str,
) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    peisear_storage::issues::insert_sub_issue(
        &app.db,
        &id,
        project_id,
        parent_id,
        author_id,
        title,
        "",
        peisear_core::IssueStatus::Open,
        peisear_core::Priority::Medium,
        None,
        None,
    )
    .await
    .expect("insert sub-issue");
    id
}

#[tokio::test]
async fn list_in_project_returns_top_level_only() {
    // Project with 2 top-level issues and 2 sub-issues. The
    // list should return 2.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Proj").await;

    let parent1 = create_issue(&app.db, &project_id, &user_id, "Top 1").await;
    let _parent2 = create_issue(&app.db, &project_id, &user_id, "Top 2").await;
    let _sub1 = insert_sub_issue_via_storage(&app, &project_id, &parent1, &user_id, "Sub a").await;
    let _sub2 = insert_sub_issue_via_storage(&app, &project_id, &parent1, &user_id, "Sub b").await;

    let issues = peisear_storage::issues::list_in_project(&app.db, &project_id)
        .await
        .expect("list_in_project");
    assert_eq!(
        issues.len(),
        2,
        "list_in_project should return only top-level issues; got {} rows",
        issues.len()
    );
    for issue in &issues {
        assert!(
            issue.is_top_level(),
            "all returned issues must be top-level; got sub-issue {}",
            issue.id
        );
    }

    // Sanity check the sub-issue helper.
    let subs = peisear_storage::issues::list_sub_issues_of(&app.db, &parent1)
        .await
        .expect("list_sub_issues_of");
    assert_eq!(subs.len(), 2, "parent should have 2 sub-issues");
}

#[tokio::test]
async fn detail_page_renders_sub_issues_section_for_top_level() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Proj").await;
    let parent_id = create_issue(&app.db, &project_id, &user_id, "Big task").await;
    let _sub_id =
        insert_sub_issue_via_storage(&app, &project_id, &parent_id, &user_id, "Small step").await;

    let url = format!("/projects/{project_id}/issues/{parent_id}");
    let resp = app.server.get(&url).await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();

    assert!(
        body.contains(r#"aria-label="Sub-issues""#),
        "Sub-issues section missing on top-level issue detail"
    );
    assert!(
        body.contains("Small step"),
        "child sub-issue title missing from parent detail page"
    );
    assert!(
        body.contains("+ Add sub-issue"),
        "Add sub-issue affordance missing"
    );
}

#[tokio::test]
async fn detail_page_omits_sub_issues_section_for_sub_issue() {
    // A sub-issue's own detail page should NOT display the
    // Sub-issues section (one-level rule means it can't have
    // children).
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Proj").await;
    let parent_id = create_issue(&app.db, &project_id, &user_id, "Big task").await;
    let sub_id =
        insert_sub_issue_via_storage(&app, &project_id, &parent_id, &user_id, "Step").await;

    let url = format!("/projects/{project_id}/issues/{sub_id}");
    let resp = app.server.get(&url).await;
    resp.assert_status(StatusCode::OK);
    let body = resp.text();

    assert!(
        !body.contains(r#"aria-label="Sub-issues""#),
        "Sub-issues section must not appear on a sub-issue's own detail page"
    );
    // Breadcrumb should include the parent title.
    assert!(
        body.contains("Big task"),
        "parent title missing from sub-issue's breadcrumb"
    );
}

#[tokio::test]
async fn create_sub_issue_via_form_links_to_parent() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Proj").await;
    let parent_id = create_issue(&app.db, &project_id, &user_id, "Top").await;

    let url = format!("/projects/{project_id}/issues/{parent_id}/sub-issues/new");
    let resp = app
        .server
        .post(&url)
        .form(&[
            ("title", "Form-created sub"),
            ("description", "Some text"),
            ("status", "open"),
            ("priority", "medium"),
            ("effort", ""),
            ("assignee_id", ""),
        ])
        .await;
    // Successful form submission redirects (303 SEE_OTHER) back
    // to the parent detail.
    assert_eq!(
        resp.status_code(),
        StatusCode::SEE_OTHER,
        "create_sub_issue should redirect on success; got {}",
        resp.status_code()
    );

    // Verify parent now lists the new child.
    let parent_url = format!("/projects/{project_id}/issues/{parent_id}");
    let parent_resp = app.server.get(&parent_url).await;
    parent_resp.assert_status(StatusCode::OK);
    let parent_body = parent_resp.text();
    assert!(
        parent_body.contains("Form-created sub"),
        "newly created sub-issue not visible on parent detail page"
    );
}

#[tokio::test]
async fn cannot_create_sub_issue_under_a_sub_issue() {
    // The 1-level rule. Try POSTing to /sub-issues/new under
    // an issue that's already a sub-issue. Handler short-
    // circuits with a Validation error before SQL.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Proj").await;
    let parent_id = create_issue(&app.db, &project_id, &user_id, "Top").await;
    let sub_id = insert_sub_issue_via_storage(&app, &project_id, &parent_id, &user_id, "Sub").await;

    let url = format!("/projects/{project_id}/issues/{sub_id}/sub-issues/new");
    let resp = app
        .server
        .post(&url)
        .form(&[
            ("title", "Grandchild"),
            ("description", ""),
            ("status", "open"),
            ("priority", "medium"),
            ("effort", ""),
            ("assignee_id", ""),
        ])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::BAD_REQUEST,
        "trying to nest sub-issues should be rejected; got {}",
        resp.status_code()
    );
}

// -------------------------------------------------------------------
// `COV-001` §2 (`FR-SUB-002`/`FR-SUB-003`, `§10.35`). The three tests
// below exercise `0015_sub_issues.sql`'s other three `RAISE` branches
// -- same-project, self-parent, demote-with-children -- which
// `cannot_create_sub_issue_under_a_sub_issue` above does not touch.
//
// **No HTTP route reaches any of the three.** `create_sub_issue`
// scopes its own parent lookup to the URL's `project_id`
// (`issues::find(&db, &parent_issue_id, &project_id)`), so a
// cross-project parent 404s before the INSERT trigger ever runs.
// `demote_to_sub_issue`/`promote_to_top_level` (`issues.rs`) have no
// handler at all -- `IssueForm` carries no `parent_issue_id` field, so
// nothing in the running product can change an issue's parent once
// created. These three conditions are reachable only through a direct
// storage call, the same way this file's own `insert_sub_issue_via_storage`
// bypasses HTTP for fixture setup. Each test therefore asserts the
// `StorageError::Validation(MessageKey)` the storage layer returns --
// one hop past the raw `RAISE` string, at the exact point
// `translate_trigger_error` produces the value a route would render if
// one existed -- rather than asserting rendered HTML there is no page
// to render.
#[tokio::test]
async fn creating_a_sub_issue_under_a_different_projects_issue_is_rejected() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_a = create_personal_project(&app.db, &user_id, "Proj A").await;
    let project_b = create_personal_project(&app.db, &user_id, "Proj B").await;
    let parent_in_a = create_issue(&app.db, &project_a, &user_id, "Parent in A").await;

    let id = uuid::Uuid::new_v4().to_string();
    let result = peisear_storage::issues::insert_sub_issue(
        &app.db,
        &id,
        &project_b,
        &parent_in_a,
        &user_id,
        "Cross-project sub",
        "",
        peisear_core::IssueStatus::Open,
        peisear_core::Priority::Medium,
        None,
        None,
    )
    .await;

    match result {
        Err(peisear_storage::StorageError::Validation(key)) => {
            assert_eq!(
                key,
                peisear_i18n::MessageKey::SubIssueMustShareProjectMessage,
                "wrong message key for a cross-project sub-issue; got {key:?}"
            );
        }
        other => panic!("expected Validation(SubIssueMustShareProjectMessage), got {other:?}"),
    }
}

#[tokio::test]
async fn demoting_an_issue_to_be_its_own_parent_is_rejected() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Proj").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "Solo").await;

    let result =
        peisear_storage::issues::demote_to_sub_issue(&app.db, &issue_id, &project_id, &issue_id)
            .await;

    match result {
        Err(peisear_storage::StorageError::Validation(key)) => {
            assert_eq!(
                key,
                peisear_i18n::MessageKey::IssueCannotBeOwnParentMessage,
                "wrong message key for self-parenting; got {key:?}"
            );
        }
        other => panic!("expected Validation(IssueCannotBeOwnParentMessage), got {other:?}"),
    }
}

#[tokio::test]
async fn demoting_an_issue_that_has_its_own_children_is_rejected() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Proj").await;
    let parent_with_children = create_issue(&app.db, &project_id, &user_id, "Has children").await;
    let _child =
        insert_sub_issue_via_storage(&app, &project_id, &parent_with_children, &user_id, "Child")
            .await;
    let other_top_level = create_issue(&app.db, &project_id, &user_id, "Other top level").await;

    // Try to demote `parent_with_children` -- which already has a
    // child -- under `other_top_level`. The 1-level/self-parent/
    // same-project checks all pass; only the demote-with-children
    // branch should fire.
    let result = peisear_storage::issues::demote_to_sub_issue(
        &app.db,
        &parent_with_children,
        &project_id,
        &other_top_level,
    )
    .await;

    match result {
        Err(peisear_storage::StorageError::Validation(key)) => {
            assert_eq!(
                key,
                peisear_i18n::MessageKey::CannotDemoteIssueWithSubIssuesMessage,
                "wrong message key for demoting an issue with children; got {key:?}"
            );
        }
        other => {
            panic!("expected Validation(CannotDemoteIssueWithSubIssuesMessage), got {other:?}")
        }
    }
}

/// `DIA-005` §5: `demote_to_sub_issue` binds `new_parent_id`, `id`,
/// `project_id` in that order. Every test above this one only
/// exercises a rejection path (self-parent, cross-project, has
/// children); none demotes successfully and reads the result back.
/// Two distinct top-level issues, so a swap between `new_parent_id`
/// and `id` would either set the wrong issue's parent or set the
/// child's own id as its own parent.
#[tokio::test]
async fn demoting_an_issue_sets_its_parent_to_the_named_target() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Proj").await;
    let child = create_issue(&app.db, &project_id, &user_id, "Will become a child").await;
    let parent = create_issue(&app.db, &project_id, &user_id, "Will become the parent").await;

    peisear_storage::issues::demote_to_sub_issue(&app.db, &child, &project_id, &parent)
        .await
        .expect("demote to sub-issue");

    let child_row = peisear_storage::issues::find(&app.db, &child, &project_id)
        .await
        .expect("find child");
    assert_eq!(
        child_row.parent_issue_id.as_deref(),
        Some(parent.as_str()),
        "the demoted issue's parent must be the named target, not itself or none"
    );
}

#[tokio::test]
async fn sub_issue_inherits_parent_sprint() {
    // Parent in sprint S → sub-issue's `sprint_for_issue`
    // returns S even though there's no sprint_issues row for
    // the sub-issue.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;

    // Sprint requires team. Create team + planned sprint.
    let team_id = common::fixture::create_team_with_admin(&app.db, &user_id, "Eng").await;
    let sprint_id = common::fixture::create_planned_sprint(&app.db, &team_id, "Sprint 1").await;

    // Need a team-scoped project, not personal. Create
    // directly via storage since fixture::create_personal
    // makes personal projects only.
    let project_id = uuid::Uuid::new_v4().to_string();
    peisear_storage::projects::insert(
        &app.db,
        &project_id,
        &user_id,
        "Team proj",
        "team-scoped",
        Some(&team_id),
    )
    .await
    .expect("insert team project");

    let parent_id = create_issue(&app.db, &project_id, &user_id, "Parent").await;
    let sub_id =
        insert_sub_issue_via_storage(&app, &project_id, &parent_id, &user_id, "Child").await;

    // Add parent to the sprint.
    peisear_storage::sprints::add_issue(&app.db, &sprint_id, &parent_id)
        .await
        .expect("add parent to sprint");

    // Sub-issue's sprint should be the parent's sprint.
    let resolved = peisear_storage::sprints::sprint_for_issue(&app.db, &sub_id)
        .await
        .expect("sprint_for_issue");
    assert_eq!(
        resolved.as_deref(),
        Some(sprint_id.as_str()),
        "sub-issue should follow parent's sprint; got {:?}",
        resolved
    );
}

#[tokio::test]
async fn cannot_assign_sprint_directly_to_sub_issue() {
    // POST to the sprint-assignment endpoint on a sub-issue's
    // URL should return 400 with the "follow the parent's
    // sprint" message.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;

    let team_id = common::fixture::create_team_with_admin(&app.db, &user_id, "Eng").await;
    let sprint_id = common::fixture::create_planned_sprint(&app.db, &team_id, "S1").await;

    let project_id = uuid::Uuid::new_v4().to_string();
    peisear_storage::projects::insert(&app.db, &project_id, &user_id, "TP", "tp", Some(&team_id))
        .await
        .expect("project insert");

    let parent_id = create_issue(&app.db, &project_id, &user_id, "P").await;
    let sub_id = insert_sub_issue_via_storage(&app, &project_id, &parent_id, &user_id, "C").await;

    let url = format!("/projects/{project_id}/issues/{sub_id}/sprint");
    let resp = app
        .server
        .post(&url)
        .form(&[("sprint_id", sprint_id.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::BAD_REQUEST,
        "direct sprint assignment to sub-issue should be 400; got {}",
        resp.status_code()
    );
}

#[tokio::test]
async fn viewer_assigning_a_sprint_to_a_sub_issue_is_forbidden_not_validation() {
    // `CLR-001`: `assign_issue` must authorize before it
    // validates resource state. A read-only member posting to
    // this endpoint on a sub-issue must get `403 Forbidden` --
    // not the sub-issue's "change the parent's sprint" message,
    // which is advice for something they also may not do.
    let app = TestApp::spawn().await;
    let admin = TestUser::new("alice");
    let admin_id = register_and_login(&app, &admin).await;

    let team_id = common::fixture::create_team_with_admin(&app.db, &admin_id, "Eng").await;
    let sprint_id = common::fixture::create_planned_sprint(&app.db, &team_id, "S1").await;

    let project_id = uuid::Uuid::new_v4().to_string();
    peisear_storage::projects::insert(&app.db, &project_id, &admin_id, "TP", "tp", Some(&team_id))
        .await
        .expect("project insert");

    let parent_id = create_issue(&app.db, &project_id, &admin_id, "P").await;
    let sub_id = insert_sub_issue_via_storage(&app, &project_id, &parent_id, &admin_id, "C").await;

    let viewer = TestUser::new("viewer");
    let viewer_id = register_and_login(&app, &viewer).await;
    teams::add_member(&app.db, &team_id, &viewer_id, TeamRole::Viewer)
        .await
        .expect("add viewer");

    let url = format!("/projects/{project_id}/issues/{sub_id}/sprint");
    let resp = app
        .server
        .post(&url)
        .form(&[("sprint_id", sprint_id.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::FORBIDDEN,
        "a read-only member must be refused before being told to change \
         the parent's sprint; got {} with body {}",
        resp.status_code(),
        resp.text()
    );
}

/// `QA-006` §3: `0015_sub_issues.sql` declares `parent_issue_id
/// REFERENCES issues(id) ON DELETE CASCADE`, and `pool.rs` sets
/// `foreign_keys(true)` — but a schema declaration is not proof the
/// pragma is actually in effect on every pooled connection. Confirmed
/// by deleting a parent through the real HTTP route before writing
/// any copy about it, per the handoff's explicit instruction: a
/// cascade that doesn't fire is a worse defect (orphaned rows) than
/// a confirmation screen that doesn't name it.
#[tokio::test]
async fn deleting_a_parent_issue_cascades_to_its_sub_issues() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Proj").await;

    let parent_id = create_issue(&app.db, &project_id, &user_id, "Parent").await;
    let sub1 = insert_sub_issue_via_storage(&app, &project_id, &parent_id, &user_id, "Sub 1").await;
    let sub2 = insert_sub_issue_via_storage(&app, &project_id, &parent_id, &user_id, "Sub 2").await;

    let parent = peisear_storage::issues::find(&app.db, &parent_id, &project_id)
        .await
        .expect("query parent issue");
    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/{parent_id}/delete"))
        .form(&[("client_updated_at", parent.updated_at.to_rfc3339().as_str())])
        .await;
    resp.assert_status(StatusCode::SEE_OTHER);

    assert!(
        peisear_storage::issues::find(&app.db, &sub1, &project_id)
            .await
            .is_err(),
        "sub-issue 1 must be gone once its parent is deleted"
    );
    assert!(
        peisear_storage::issues::find(&app.db, &sub2, &project_id)
            .await
            .is_err(),
        "sub-issue 2 must be gone once its parent is deleted"
    );
    assert!(
        peisear_storage::issues::find(&app.db, &parent_id, &project_id)
            .await
            .is_err(),
        "the parent itself must be gone"
    );
}
