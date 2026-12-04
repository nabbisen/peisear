//! Optimistic-lock conflict tests — verify that mutation
//! endpoints reject stale `client_updated_at` with 409 Conflict
//! per peisear-feature-spec-v2.1 §21.4 / Appendix E.3.
//!
//! ## Pattern
//!
//! Each test follows the same shape:
//!
//! 1. Create an entity (issue, sprint, project, capacity).
//! 2. Read its `updated_at` — call this `t0`.
//! 3. Make a successful update — entity's `updated_at` advances
//!    to `t1`.
//! 4. Try a second update sending `client_updated_at = t0` —
//!    this is "stale" because the actual current value is `t1`.
//! 5. Assert 409 Conflict.
//!
//! ## Why we read updated_at directly from the DB in tests
//!
//! The production code path that exposes `updated_at` to the
//! browser is the form's hidden input — i.e. an HTML-rendered
//! string. Parsing HTML in tests would be brittle and add a
//! dep. Reading the DB directly is the test's privilege: we
//! own both ends of the wire.

mod common;

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use common::auth::{TestUser, logout, register_and_login};
use common::fixture::{
    create_issue, create_personal_project, create_planned_sprint, create_team_with_admin,
};
use common::server::{TestApp, ensure_distinct_timestamp};

// -------------------------------------------------------------------
// Issue updates
// -------------------------------------------------------------------

/// `DIA-005` §5: `issues::update_guarded`'s `SET` clause binds eight
/// distinct fields (title, description, status, priority, effort,
/// assignee_id, planned_start_at, planned_end_at) plus `id`/
/// `project_id` in its `WHERE`. Every other test in this file (and
/// every other caller found) varies only `title`, holding the rest at
/// fixed values -- that can't catch two fields swapped with each
/// other. All eight get a new, distinct value here, read back after
/// the write.
#[tokio::test]
async fn issue_update_guarded_writes_all_eight_fields_to_their_own_new_values() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let other_user_id = {
        let other = TestUser::new("bob");
        let id = uuid::Uuid::new_v4().to_string();
        peisear_storage::users::insert(&app.db, &id, &other.email, "x", &other.display_name)
            .await
            .expect("insert other user");
        id
    };
    let issue_id = create_issue(&app.db, &project_id, &user_id, "Original title").await;

    let new_start = DateTime::parse_from_rfc3339("2027-05-01T09:00:00Z")
        .unwrap()
        .with_timezone(&Utc);
    let new_end = DateTime::parse_from_rfc3339("2027-05-02T17:00:00Z")
        .unwrap()
        .with_timezone(&Utc);
    let outcome = peisear_storage::issues::update_guarded(
        &app.db,
        &issue_id,
        &project_id,
        &user_id,
        peisear_storage::issues::IssueFields {
            title: "New title",
            description: "New description",
            status: peisear_core::IssueStatus::InProgress,
            priority: peisear_core::Priority::Urgent,
            effort: Some(5),
            assignee_id: Some(&other_user_id),
            planned_start_at: Some(new_start),
            planned_end_at: Some(new_end),
        },
        None,
    )
    .await
    .expect("update issue");
    assert!(
        matches!(outcome, peisear_storage::Guarded::Written(())),
        "expected an unconditional write to succeed"
    );

    let issue = peisear_storage::issues::find(&app.db, &issue_id, &project_id)
        .await
        .expect("find issue");
    assert_eq!(issue.title, "New title");
    assert_eq!(issue.description, "New description");
    assert_eq!(issue.status, peisear_core::IssueStatus::InProgress);
    assert_eq!(issue.priority, peisear_core::Priority::Urgent);
    assert_eq!(issue.effort, Some(5));
    assert_eq!(issue.assignee_id.as_deref(), Some(other_user_id.as_str()));
    assert_eq!(issue.planned_start_at, Some(new_start));
    assert_eq!(issue.planned_end_at, Some(new_end));
}

#[tokio::test]
async fn issue_update_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "Original title").await;

    // 1. Read t0
    let t0 = read_issue_updated_at(&app, &issue_id).await;

    // 2. Successful first update advances updated_at to t1.
    ensure_distinct_timestamp().await;
    let resp = post_issue_update(&app, &project_id, &issue_id, &t0, "First edit").await;
    assert_eq!(
        resp.status_code(),
        StatusCode::SEE_OTHER,
        "first update should redirect on success, got {}",
        resp.status_code()
    );

    // 3. Second update with the now-stale t0 must 409.
    let resp = post_issue_update(&app, &project_id, &issue_id, &t0, "Second edit").await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "second update with stale client_updated_at must return 409, got {}",
        resp.status_code()
    );
}

/// `STORE-001` (`RFC 018` P0): `NFR-CONC-001` has a window in which it
/// cannot do its job. SQLite's `CURRENT_TIMESTAMP` is whole-second;
/// `NFR-CONC-002` reuses `updated_at` as the lock token; so two writes to
/// the same row inside one second can leave the token unchanged, and a
/// client holding a stale token compares equal and is admitted. This
/// demonstrates the defect **through the handlers**, not just against
/// SQLite directly — a mechanism proven at the SQL layer and a defect
/// proven through the product are different claims, and this is the
/// latter.
///
/// Deliberately does **not** call `ensure_distinct_timestamp()` between
/// the two edits, unlike every sibling test in this file. That helper
/// exists specifically to keep every *other* optimistic-lock test clear
/// of this exact window — which is also the reason none of them has ever
/// exercised it. Must fail before `0021`'s migration lands and pass
/// after; a test that passes on the unfixed tree is testing something
/// else.
#[tokio::test]
async fn issue_edited_twice_in_the_same_second_with_the_same_token_must_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "Original title").await;

    // 1. Read T0.
    let t0 = read_issue_updated_at(&app, &issue_id).await;

    // 2. First edit, carrying T0. Succeeds; the trigger fires. Retried
    // (bounded, `REG-001` §3, the same fix `optimistic_lock_guards.rs`
    // uses): the trigger's own millisecond can coincidentally land on
    // exactly `.000`, in which case the post-edit token equals T0 and
    // there is nothing stale about T0 left to demonstrate. Each retry is
    // itself a legitimate edit against the freshly-read current token, so
    // it cannot change what this test checks, only how many tries it
    // took to get a token to check it against.
    let mut current = t0.clone();
    for attempt in 0.. {
        assert!(
            attempt < 20,
            "the trigger never produced a token distinct from t0"
        );
        let resp = post_issue_update(&app, &project_id, &issue_id, &current, "First edit").await;
        assert_eq!(
            resp.status_code(),
            StatusCode::SEE_OTHER,
            "first edit should succeed, got {}",
            resp.status_code()
        );
        current = read_issue_updated_at(&app, &issue_id).await;
        if current != t0 {
            break;
        }
    }

    // 3. Second, different edit, carrying T0 again — no sleep. If the
    // trigger's token did not move inside this same second, this spends
    // the same token twice.
    let resp = post_issue_update(&app, &project_id, &issue_id, &t0, "Second edit").await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "a token already spent in the same second must still be refused \
         (NFR-CONC-001); got {} — the second edit was admitted",
        resp.status_code()
    );

    // The conflict alone proves the lock; this proves what it protects —
    // the first edit's title must survive, not be silently overwritten.
    let title = read_issue_title(&app, &issue_id).await;
    assert_eq!(
        title, "First edit",
        "the first edit's title must not have been overwritten by the refused second edit"
    );
}

/// `QA-006` finding 1: the issue delete route now locks too.
#[tokio::test]
async fn issue_delete_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "Original title").await;

    let t0 = read_issue_updated_at(&app, &issue_id).await;

    ensure_distinct_timestamp().await;
    post_issue_update(&app, &project_id, &issue_id, &t0, "Renamed").await;

    let resp = app
        .server
        .post(&format!("/projects/{project_id}/issues/{issue_id}/delete"))
        .form(&[("client_updated_at", t0.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "delete with a stale client_updated_at must 409, got {}",
        resp.status_code()
    );

    let still_there = peisear_storage::issues::find(&app.db, &issue_id, &project_id).await;
    assert!(
        still_there.is_ok(),
        "a rejected delete must not remove the issue"
    );
}

/// `CAL-001` §2.4 (RFC 002): `planned_start_at`/`planned_end_at` join
/// the existing issue `UPDATE`'s `SET` clause rather than getting a
/// statement of their own. This test exists specifically because
/// `issue_update_with_stale_timestamp_returns_409` above never
/// touches the two new columns at all — it cannot catch a regression
/// where *only* a planned-dates edit escapes the lock.
///
/// **Not demonstrated failing first, unlike this project's usual
/// discipline for a guard correction — reported rather than forced.**
/// Splitting the two columns into a second `UPDATE` *inside this same
/// function* does not fail this test: `check_optimistic_lock` compares
/// the submitted timestamp against the row's live `updated_at`
/// *before any write runs*, and every request through this endpoint
/// resubmits title/status/etc. unconditionally, so the co-located
/// write's own `updated_at` touch still advances the clock on every
/// save regardless of whether the date columns share its statement.
/// Verified this empirically (a naive split still passes) before
/// writing this doc comment, rather than assuming it from the code.
///
/// The failure `§2.4` actually describes needs a genuinely decoupled
/// write path — one that does not go through this endpoint's lock
/// check at all (e.g. a future direct-write function CAL-002's
/// eventual drag-and-drop reschedule might add). Built a throwaway
/// function shaped exactly like that, called it directly to simulate
/// an out-of-band planned-date write, then submitted a normal edit
/// holding the pre-write timestamp: it returned 303 (silent success),
/// confirming the risk is real for *that* shape of mistake — evidence
/// captured, then the throwaway function deleted (see the review
/// request). Joining the columns into this statement is what makes
/// that shape of mistake structurally unreachable through the shipped
/// app today: there is no legitimate call site that writes planned
/// dates without going through this lock-checked statement. This test
/// still guards a real, narrower property — planned-date submissions
/// go through the same locked endpoint as everything else — even
/// though it has no naive-but-broken state reachable via this form to
/// demonstrate against.
#[tokio::test]
async fn issue_planned_dates_only_edit_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "Plan me").await;

    let t0 = read_issue_updated_at(&app, &issue_id).await;

    ensure_distinct_timestamp().await;
    let resp =
        post_issue_planned_dates_update(&app, &project_id, &issue_id, &t0, "2026-09-01T09:00")
            .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::SEE_OTHER,
        "first planned-dates-only edit should redirect on success, got {}",
        resp.status_code()
    );

    let resp =
        post_issue_planned_dates_update(&app, &project_id, &issue_id, &t0, "2026-09-02T09:00")
            .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "second planned-dates-only edit with stale client_updated_at must 409, got {}",
        resp.status_code()
    );
}

/// `DM-TEST-001` item 3 — calendar lock parity. `update` (the issue
/// edit form, `issues.rs:752`) and `change_schedule` (the day view
/// drag's JSON endpoint, via `apply_schedule_change`, `issues.rs:1144`)
/// call the exact same `check_optimistic_lock` against the same
/// `client_updated_at`, so a stale stamp must produce the identical
/// conflict status on both — an agreement that holds today only
/// because both call sites happen to call the same function
/// (`FR-DM-002-measurement-review.md` §2: *"two independently-written
/// call sites that agree because two authors made the same
/// choice"*), not because one calls the other. This asserts the two
/// statuses *against each other*, not just against a hardcoded `409`
/// twice — the shape that actually catches the two drifting apart if
/// either call site's status mapping is ever changed on its own.
///
/// `CAL-004` §3: extended rather than given a third copy —
/// `change_schedule_move` (the keyboard move control's own form)
/// calls the identical `apply_schedule_change` the other two already
/// agree through, so the same stale `t0` is asserted against it too.
#[tokio::test]
async fn update_change_schedule_and_schedule_move_agree_on_a_stale_locks_status() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "Reschedule me").await;

    let t0 = read_issue_updated_at(&app, &issue_id).await;

    // A real reschedule through the drag's own JSON endpoint advances
    // `updated_at`, making `t0` stale for everything that follows.
    ensure_distinct_timestamp().await;
    let resp = post_schedule_change(
        &app,
        &project_id,
        &issue_id,
        &t0,
        "2026-09-01T09:00",
        "2026-09-01T10:00",
    )
    .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::OK,
        "the first reschedule should succeed, got {}",
        resp.status_code()
    );

    // The drag's own endpoint, retried with the now-stale `t0`.
    let schedule_status = post_schedule_change(
        &app,
        &project_id,
        &issue_id,
        &t0,
        "2026-09-02T09:00",
        "2026-09-02T10:00",
    )
    .await
    .status_code();

    // The issue edit form, with the identical stale `t0` against the
    // identical issue.
    let form_status =
        post_issue_planned_dates_update(&app, &project_id, &issue_id, &t0, "2026-09-03T09:00")
            .await
            .status_code();

    // The keyboard move control's own form — the issue already has a
    // `planned_start_at` from the first, successful reschedule above,
    // so the move handler's defensive "no scheduled start" check
    // never fires here.
    let move_status = post_schedule_move(&app, &project_id, &issue_id, &t0, "2026-09-04")
        .await
        .status_code();

    assert_eq!(
        schedule_status,
        StatusCode::CONFLICT,
        "the drag's own endpoint must reject a stale lock, got {schedule_status}"
    );
    assert_eq!(
        form_status, schedule_status,
        "the issue edit form must return the identical conflict status the \
         drag's endpoint returns for the same stale lock -- today they agree \
         only because both call the same check_optimistic_lock, not because \
         one calls the other (FR-DM-002-measurement-review.md §2)"
    );
    assert_eq!(
        move_status, schedule_status,
        "the move control's form must return the identical conflict status \
         too -- it calls the same apply_schedule_change the drag endpoint \
         does, not a copy of the lock check"
    );
}

#[tokio::test]
async fn issue_update_with_missing_client_updated_at_is_rejected() {
    // Submitting without any client_updated_at must not silently
    // bypass the lock. The handler returns 400 (validation
    // error: not a valid RFC3339 string) for an empty value —
    // either 400 or 409 is acceptable here as long as it's NOT
    // a 303 (silent success).
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "T").await;

    let resp = post_issue_update(&app, &project_id, &issue_id, "", "edited").await;
    assert!(
        resp.status_code() == StatusCode::BAD_REQUEST || resp.status_code() == StatusCode::CONFLICT,
        "missing client_updated_at must be rejected (got {})",
        resp.status_code()
    );
}

#[tokio::test]
async fn issue_status_change_with_stale_timestamp_returns_409() {
    // The kanban DnD JSON endpoint accepts client_updated_at in
    // its JSON body (Phase A Step 5). Stale value → 409.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "T").await;

    let t0 = read_issue_updated_at(&app, &issue_id).await;

    // Move to in_progress with valid t0 to advance updated_at.
    ensure_distinct_timestamp().await;
    let resp = post_status_change(&app, &project_id, &issue_id, &t0, "in_progress").await;
    assert_eq!(
        resp.status_code(),
        // `STATUS-002` §3: the endpoint now returns 200 + the new
        // `updated_at`, not a bare 204 -- `board.js` only ever
        // checked `res.status === 409`/`!res.ok`, so this was
        // confirmed not to be a behaviour change for that surface.
        StatusCode::OK,
        "first status change should succeed (got {})",
        resp.status_code()
    );

    // Now try to move to done with stale t0 — must 409.
    let resp = post_status_change(&app, &project_id, &issue_id, &t0, "done").await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "stale client_updated_at on status change must 409, got {}",
        resp.status_code()
    );
}

#[tokio::test]
async fn issue_status_change_with_missing_client_updated_at_is_rejected() {
    // Regression test for §10.6: the kanban status endpoint used to
    // accept a request with no client_updated_at at all and apply the
    // mutation silently (Phase A rollout bypass that outlived Phase A
    // by three releases). A missing lock value must be rejected like
    // any other mutation path (`NFR-CONC-005`), and the row must be
    // left unchanged.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "T").await;

    let url = format!("/projects/{project_id}/issues/{issue_id}/status");
    let resp = app
        .server
        .post(&url)
        .json(&serde_json::json!({ "status": "in_progress" }))
        .await;

    assert_eq!(
        resp.status_code(),
        StatusCode::BAD_REQUEST,
        "missing client_updated_at on status change must be rejected with 400, got {}",
        resp.status_code()
    );

    let body = resp.text();
    assert!(
        !body.contains("Failed") && !body.contains("Error:"),
        "rejection message must not use failure vocabulary, got: {body}"
    );

    let status_after = read_issue_status(&app, &issue_id).await;
    assert_eq!(
        status_after, "open",
        "a rejected status change must not mutate the row"
    );
}

#[tokio::test]
async fn issue_status_change_with_empty_client_updated_at_is_rejected() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Test").await;
    let issue_id = create_issue(&app.db, &project_id, &user_id, "T").await;

    let resp = post_status_change(&app, &project_id, &issue_id, "", "in_progress").await;

    assert_eq!(
        resp.status_code(),
        StatusCode::BAD_REQUEST,
        "empty client_updated_at on status change must be rejected with 400, got {}",
        resp.status_code()
    );

    let body = resp.text();
    assert!(
        !body.contains("Failed") && !body.contains("Error:"),
        "rejection message must not use failure vocabulary, got: {body}"
    );

    let status_after = read_issue_status(&app, &issue_id).await;
    assert_eq!(
        status_after, "open",
        "a rejected status change must not mutate the row"
    );
}

// -------------------------------------------------------------------
// Project updates
// -------------------------------------------------------------------

#[tokio::test]
async fn project_update_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Original").await;

    let t0 = read_project_updated_at(&app, &project_id).await;

    ensure_distinct_timestamp().await;
    let resp = post_project_update(&app, &project_id, &t0, "First rename", "desc1").await;
    assert_eq!(
        resp.status_code(),
        StatusCode::SEE_OTHER,
        "first project rename should redirect on success, got {}",
        resp.status_code()
    );

    let resp = post_project_update(&app, &project_id, &t0, "Second rename", "desc2").await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "second project rename with stale timestamp must 409, got {}",
        resp.status_code()
    );
}

/// `QA-006` finding 1: the project delete route now locks too.
#[tokio::test]
async fn project_delete_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let project_id = create_personal_project(&app.db, &user_id, "Original").await;

    let t0 = read_project_updated_at(&app, &project_id).await;

    ensure_distinct_timestamp().await;
    post_project_update(&app, &project_id, &t0, "Renamed", "desc").await;

    let resp = app
        .server
        .post(&format!("/projects/{project_id}/delete"))
        .form(&[("client_updated_at", t0.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "delete with a stale client_updated_at must 409, got {}",
        resp.status_code()
    );

    let still_there =
        peisear_storage::projects::find_accessible(&app.db, &project_id, &user_id).await;
    assert!(
        still_there.is_ok(),
        "a rejected delete must not remove the project"
    );
}

// -------------------------------------------------------------------
// Sprint lifecycle
// -------------------------------------------------------------------

#[tokio::test]
async fn sprint_start_with_stale_timestamp_returns_409() {
    // Workflow:
    // 1. Create team + planned sprint, read its `updated_at` (t0).
    // 2. Edit the sprint (e.g. rename) so its `updated_at`
    //    advances to t1 — this simulates a concurrent edit
    //    landing between page render and form submit.
    // 3. POST `/start` with `client_updated_at = t0`. Must 409.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let team_id = create_team_with_admin(&app.db, &user_id, "Engineering").await;
    let sprint_id = create_planned_sprint(&app.db, &team_id, "Sprint 1").await;
    let team_slug = read_team_slug(&app, &team_id).await;

    let t0 = read_sprint_updated_at(&app, &sprint_id).await;

    // Concurrent edit: bump updated_at by editing the sprint.
    // Going through the storage layer is enough — we don't need
    // to exercise the form path here.
    ensure_distinct_timestamp().await;
    let today = chrono::Utc::now().date_naive();
    let ends = today + chrono::Duration::days(14);
    peisear_storage::sprints::update(&app.db, &sprint_id, "Sprint 1 (renamed)", None, today, ends)
        .await
        .expect("rename sprint");

    // Now try to start with the stale t0.
    let url = format!("/teams/{team_slug}/sprints/{sprint_id}/start");
    let resp = app
        .server
        .post(&url)
        .form(&[("client_updated_at", t0.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "stale client_updated_at on /start must 409 (got {})",
        resp.status_code()
    );
}

/// `QA-006` §4: `/edit` and `/complete` share `/start`'s lock check
/// (all three call `check_optimistic_lock` against the same sprint
/// row) but neither had a test naming its own route — RFC 005 §2's
/// table recorded `/start`'s test as covering `/edit` "analogously",
/// which is coverage of the requirement, not of the entry point
/// (`NFR-CONC-005`'s own gap, restated: a shared code path is not the
/// same claim as a tested route).
#[tokio::test]
async fn sprint_edit_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let team_id = create_team_with_admin(&app.db, &user_id, "Engineering").await;
    let sprint_id = create_planned_sprint(&app.db, &team_id, "Sprint 1").await;
    let team_slug = read_team_slug(&app, &team_id).await;

    let t0 = read_sprint_updated_at(&app, &sprint_id).await;

    ensure_distinct_timestamp().await;
    let today = chrono::Utc::now().date_naive();
    let ends = today + chrono::Duration::days(14);
    peisear_storage::sprints::update(&app.db, &sprint_id, "Sprint 1 (renamed)", None, today, ends)
        .await
        .expect("rename sprint");

    let url = format!("/teams/{team_slug}/sprints/{sprint_id}/edit");
    let resp = app
        .server
        .post(&url)
        .form(&[
            ("name", "Sprint 1 (edited again)"),
            ("starts_on", &today.to_string()),
            ("ends_on", &ends.to_string()),
            ("client_updated_at", t0.as_str()),
        ])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "stale client_updated_at on /edit must 409 (got {})",
        resp.status_code()
    );
}

/// `SPRINT-004`: `/reopen` locks like `/start` and `/complete`, and
/// `optimistic_lock`'s per-route convention wants a test naming the route.
#[tokio::test]
async fn sprint_reopen_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let team_id = create_team_with_admin(&app.db, &user_id, "Engineering").await;
    let sprint_id = create_planned_sprint(&app.db, &team_id, "Sprint 1").await;
    let team_slug = read_team_slug(&app, &team_id).await;
    peisear_storage::sprints::start(&app.db, &sprint_id)
        .await
        .expect("start sprint");
    peisear_storage::sprints::complete(&app.db, &sprint_id)
        .await
        .expect("complete sprint");

    let t0 = read_sprint_updated_at(&app, &sprint_id).await;

    // Concurrent edit: bump updated_at by renaming the sprint.
    ensure_distinct_timestamp().await;
    let today = chrono::Utc::now().date_naive();
    let ends = today + chrono::Duration::days(14);
    peisear_storage::sprints::update(&app.db, &sprint_id, "Sprint 1 (renamed)", None, today, ends)
        .await
        .expect("rename sprint");

    let resp = app
        .server
        .post(&format!("/teams/{team_slug}/sprints/{sprint_id}/reopen"))
        .form(&[("client_updated_at", t0.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "stale client_updated_at on /reopen must 409 (got {})",
        resp.status_code()
    );
    let status: String = sqlx::query_scalar(&peisear_storage::dialect::sql(
        "SELECT status FROM sprints WHERE id = ?1",
    ))
    .bind(&sprint_id)
    .fetch_one(&app.db)
    .await
    .unwrap();
    assert_eq!(status, "completed", "a refused reopen changes nothing");
}

/// See `sprint_edit_with_stale_timestamp_returns_409` — same gap,
/// `/complete` half.
#[tokio::test]
async fn sprint_complete_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let team_id = create_team_with_admin(&app.db, &user_id, "Engineering").await;
    let sprint_id = create_planned_sprint(&app.db, &team_id, "Sprint 1").await;
    let team_slug = read_team_slug(&app, &team_id).await;
    peisear_storage::sprints::start(&app.db, &sprint_id)
        .await
        .expect("start sprint");

    let t0 = read_sprint_updated_at(&app, &sprint_id).await;

    ensure_distinct_timestamp().await;
    let today = chrono::Utc::now().date_naive();
    let ends = today + chrono::Duration::days(14);
    peisear_storage::sprints::update(&app.db, &sprint_id, "Sprint 1 (renamed)", None, today, ends)
        .await
        .expect("rename sprint");

    let url = format!("/teams/{team_slug}/sprints/{sprint_id}/complete");
    let resp = app
        .server
        .post(&url)
        .form(&[("client_updated_at", t0.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "stale client_updated_at on /complete must 409 (got {})",
        resp.status_code()
    );
}

/// See `sprint_edit_with_stale_timestamp_returns_409` — same gap,
/// `/delete` half. `sprint_plan.rs::delete_refuses_an_active_sprint`
/// posts to this same route but asserts the `Active`-status 400, not
/// a stale-lock 409 — a different requirement, not this one.
#[tokio::test]
async fn sprint_delete_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let team_id = create_team_with_admin(&app.db, &user_id, "Engineering").await;
    let sprint_id = create_planned_sprint(&app.db, &team_id, "Sprint 1").await;
    let team_slug = read_team_slug(&app, &team_id).await;

    let t0 = read_sprint_updated_at(&app, &sprint_id).await;

    ensure_distinct_timestamp().await;
    let today = chrono::Utc::now().date_naive();
    let ends = today + chrono::Duration::days(14);
    peisear_storage::sprints::update(&app.db, &sprint_id, "Sprint 1 (renamed)", None, today, ends)
        .await
        .expect("rename sprint");

    let url = format!("/teams/{team_slug}/sprints/{sprint_id}/delete");
    let resp = app
        .server
        .post(&url)
        .form(&[("client_updated_at", t0.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "stale client_updated_at on /delete must 409 (got {})",
        resp.status_code()
    );

    let still_there = peisear_storage::sprints::find_by_id(&app.db, &sprint_id)
        .await
        .expect("query sprint");
    assert!(
        still_there.is_some(),
        "a rejected delete must not remove the sprint"
    );
}

// -------------------------------------------------------------------
// Capacity period edits
// -------------------------------------------------------------------

#[tokio::test]
async fn capacity_period_edit_with_stale_timestamp_returns_409() {
    // Parallel to issue_update test: create row, edit once with
    // valid t0, edit again with the now-stale t0 → 409.
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let row_id = create_capacity_row(&app, &user_id, 8).await;

    let t0 = read_capacity_updated_at(&app, &row_id).await;

    ensure_distinct_timestamp().await;
    let resp = post_capacity_update(&app, &row_id, &t0, 10).await;
    assert_eq!(
        resp.status_code(),
        StatusCode::SEE_OTHER,
        "first capacity update should redirect on success, got {}",
        resp.status_code()
    );

    // Second update with the now-stale t0 must 409.
    let resp = post_capacity_update(&app, &row_id, &t0, 12).await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "second capacity update with stale client_updated_at must return 409, got {}",
        resp.status_code()
    );
}

/// See `sprint_edit_with_stale_timestamp_returns_409` — same gap,
/// `settings::delete_capacity`: locks, has an existing 409 sibling
/// (`capacity_period_edit_with_stale_timestamp_returns_409`) on the
/// update route, but its own `/delete` route had no test naming it.
#[tokio::test]
async fn capacity_delete_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let row_id = create_capacity_row(&app, &user_id, 8).await;

    let t0 = read_capacity_updated_at(&app, &row_id).await;

    ensure_distinct_timestamp().await;
    let resp = post_capacity_update(&app, &row_id, &t0, 10).await;
    resp.assert_status(StatusCode::SEE_OTHER);

    let resp = app
        .server
        .post(&format!("/settings/capacity/{row_id}/delete"))
        .form(&[("client_updated_at", t0.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "stale client_updated_at on /delete must 409, got {}",
        resp.status_code()
    );

    let still_there = peisear_storage::user_capacities::find(
        &app.db,
        &common::auth::requester_id_for(&user_id),
        &row_id,
    )
    .await
    .expect("query capacity row");
    assert!(
        still_there.is_some(),
        "a rejected delete must not remove the capacity row"
    );
}

/// `QA-006` §4: `POST /settings/capacity/{id}/close` locks
/// (`settings::close_capacity`) but was in neither RFC 005 §2's
/// table nor the test suite — a genuinely missing row and a missing
/// test, not the `/edit`/`/complete` shape (which had a lock and a
/// sibling-route test, just not one naming their own route).
#[tokio::test]
async fn capacity_close_with_stale_timestamp_returns_409() {
    let app = TestApp::spawn().await;
    let user = TestUser::new("alice");
    let user_id = register_and_login(&app, &user).await;
    let row_id = create_capacity_row(&app, &user_id, 8).await;

    let t0 = read_capacity_updated_at(&app, &row_id).await;

    ensure_distinct_timestamp().await;
    let resp = post_capacity_update(&app, &row_id, &t0, 10).await;
    resp.assert_status(StatusCode::SEE_OTHER);

    let resp = app
        .server
        .post(&format!("/settings/capacity/{row_id}/close"))
        .form(&[
            ("period_end", "2026-12-31"),
            ("client_updated_at", t0.as_str()),
        ])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::CONFLICT,
        "stale client_updated_at on /close must 409, got {}",
        resp.status_code()
    );
}

// -------------------------------------------------------------------
// Capacity routes — cross-user (`PRIV-001`, `NFR-PRIV-008` coverage
// audit)
// -------------------------------------------------------------------
//
// `auth_boundary.rs`'s module doc used to say settings mutations are
// "session-scoped, not addressed by `user_id` in the path, so
// cross-user POST isn't expressible against them today" -- true of
// `/settings/wip-limit` (no path parameter at all), false of these
// three: `/settings/capacity/{id}` names a *resource* id, and naming
// another user's row is exactly the cross-user request. It's expected
// to 404, not 403 -- `update_capacity`/`close_capacity`/
// `delete_capacity` all re-read the row through `user_capacities::
// find(&state.db, &user.id, &row_id)`, scoped by `(user_id, id)`
// together, so a row that exists but belongs to someone else and a
// row that doesn't exist at all produce the identical `NotFound` --
// the same access-safe denial `/inbox/{id}/read` (`auth_boundary.rs`)
// already returns for a different resource, not something decided
// fresh here.
//
// **Each test proves the owner's identical request succeeds first.**
// All three routes require `client_updated_at`; a request missing or
// mismatching it fails validation (400/409) before the ownership
// check in `find` is ever reached, so a refusal alone would prove
// nothing about ownership specifically. Bob's own request below
// always carries the row's *real*, current lock value -- one that
// would succeed if it reached the write -- so a 404 is legible as
// "this row isn't yours," not "your lock is stale."

/// `POST /settings/capacity/{id}` (`update_capacity`).
#[tokio::test]
async fn capacity_update_walls_off_another_user() {
    let app = TestApp::spawn().await;
    let owner = TestUser::new("alice");
    let owner_id = register_and_login(&app, &owner).await;
    let row_id = create_capacity_row(&app, &owner_id, 8).await;

    // Owner succeeds first.
    let t0 = read_capacity_updated_at(&app, &row_id).await;
    let resp = post_capacity_update(&app, &row_id, &t0, 10).await;
    resp.assert_status(StatusCode::SEE_OTHER);

    let t1 = read_capacity_updated_at(&app, &row_id).await;
    logout(&app).await;
    let bob = TestUser::new("bob");
    register_and_login(&app, &bob).await;

    let resp = post_capacity_update(&app, &row_id, &t1, 99).await;
    assert_eq!(
        resp.status_code(),
        StatusCode::NOT_FOUND,
        "bob must not be able to update alice's capacity row; got {}",
        resp.status_code()
    );

    let still_alices = peisear_storage::user_capacities::find(
        &app.db,
        &common::auth::requester_id_for(&owner_id),
        &row_id,
    )
    .await
    .expect("query capacity row")
    .expect("row still exists");
    assert_eq!(
        still_alices.points, 10,
        "bob's rejected update must not have changed alice's capacity row -- \
         a refusal that still mutated would pass a status assertion alone"
    );
}

/// `POST /settings/capacity/{id}/close` (`close_capacity`).
#[tokio::test]
async fn capacity_close_walls_off_another_user() {
    let app = TestApp::spawn().await;
    let owner = TestUser::new("alice");
    let owner_id = register_and_login(&app, &owner).await;
    let row_id = create_capacity_row(&app, &owner_id, 8).await;

    // Owner succeeds first.
    let t0 = read_capacity_updated_at(&app, &row_id).await;
    let resp = app
        .server
        .post(&format!("/settings/capacity/{row_id}/close"))
        .form(&[
            ("period_end", "2026-06-30"),
            ("client_updated_at", t0.as_str()),
        ])
        .await;
    resp.assert_status(StatusCode::SEE_OTHER);

    let t1 = read_capacity_updated_at(&app, &row_id).await;
    logout(&app).await;
    let bob = TestUser::new("bob");
    register_and_login(&app, &bob).await;

    let resp = app
        .server
        .post(&format!("/settings/capacity/{row_id}/close"))
        .form(&[
            ("period_end", "2099-01-01"),
            ("client_updated_at", t1.as_str()),
        ])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::NOT_FOUND,
        "bob must not be able to close alice's capacity row; got {}",
        resp.status_code()
    );

    let still_alices = peisear_storage::user_capacities::find(
        &app.db,
        &common::auth::requester_id_for(&owner_id),
        &row_id,
    )
    .await
    .expect("query capacity row")
    .expect("row still exists");
    assert_eq!(
        still_alices.period_end,
        chrono::NaiveDate::from_ymd_opt(2026, 6, 30),
        "bob's rejected close must not have changed alice's period_end"
    );
}

/// `POST /settings/capacity/{id}/delete` (`delete_capacity`). Two
/// rows: row A proves a well-formed delete-by-owner succeeds and is
/// gone afterward; row B is bob's attack target, a *different*,
/// still-existing row, so a 404 there can only mean ownership, not
/// the row simply being absent (`§4`: the 404 is identical either
/// way, so proving the row *survives* is the assertion that
/// disambiguates them).
#[tokio::test]
async fn capacity_delete_walls_off_another_user() {
    let app = TestApp::spawn().await;
    let owner = TestUser::new("alice");
    let owner_id = register_and_login(&app, &owner).await;

    let row_a = create_capacity_row(&app, &owner_id, 8).await;
    let t0_a = read_capacity_updated_at(&app, &row_a).await;
    let resp = app
        .server
        .post(&format!("/settings/capacity/{row_a}/delete"))
        .form(&[("client_updated_at", t0_a.as_str())])
        .await;
    resp.assert_status(StatusCode::SEE_OTHER);
    assert!(
        peisear_storage::user_capacities::find(
            &app.db,
            &common::auth::requester_id_for(&owner_id),
            &row_a
        )
        .await
        .expect("query capacity row")
        .is_none(),
        "alice's own delete must have removed row A -- the positive half of the pair"
    );

    let row_b = create_capacity_row(&app, &owner_id, 12).await;
    let t0_b = read_capacity_updated_at(&app, &row_b).await;
    logout(&app).await;
    let bob = TestUser::new("bob");
    register_and_login(&app, &bob).await;

    let resp = app
        .server
        .post(&format!("/settings/capacity/{row_b}/delete"))
        .form(&[("client_updated_at", t0_b.as_str())])
        .await;
    assert_eq!(
        resp.status_code(),
        StatusCode::NOT_FOUND,
        "bob must not be able to delete alice's capacity row; got {}",
        resp.status_code()
    );

    let still_there = peisear_storage::user_capacities::find(
        &app.db,
        &common::auth::requester_id_for(&owner_id),
        &row_b,
    )
    .await
    .expect("query capacity row");
    assert!(
        still_there.is_some(),
        "bob's rejected delete must not have removed alice's row B"
    );
}

// -------------------------------------------------------------------
// Helpers
// -------------------------------------------------------------------

/// Read the issue's current `updated_at` directly from the DB
/// and format it as RFC3339. This matches the string the
/// production handler writes into the form's hidden input via
/// `chrono::DateTime::to_rfc3339()`.
async fn read_issue_updated_at(app: &TestApp, issue_id: &str) -> String {
    let (updated_at,): (DateTime<Utc>,) = sqlx::query_as(&peisear_storage::dialect::sql(
        r#"SELECT updated_at FROM issues WHERE id = ?1"#,
    ))
    .bind(issue_id)
    .fetch_one(&app.db)
    .await
    .expect("read updated_at");
    updated_at.to_rfc3339()
}

/// Read an issue's current `status` column directly from the DB,
/// so a rejection test can assert the mutation did not apply.
async fn read_issue_status(app: &TestApp, issue_id: &str) -> String {
    let (status,): (String,) = sqlx::query_as(&peisear_storage::dialect::sql(
        r#"SELECT status FROM issues WHERE id = ?1"#,
    ))
    .bind(issue_id)
    .fetch_one(&app.db)
    .await
    .expect("read issue status");
    status
}

/// Read an issue's current `title` column directly from the DB — `STORE-001`'s
/// own demonstration asserts this rather than only the status code, so a
/// lock that returns 409 but still lets the write through is caught too.
async fn read_issue_title(app: &TestApp, issue_id: &str) -> String {
    let (title,): (String,) = sqlx::query_as(&peisear_storage::dialect::sql(
        r#"SELECT title FROM issues WHERE id = ?1"#,
    ))
    .bind(issue_id)
    .fetch_one(&app.db)
    .await
    .expect("read issue title");
    title
}

/// Read project's current updated_at as RFC3339, parallel to
/// `read_issue_updated_at`.
async fn read_project_updated_at(app: &TestApp, project_id: &str) -> String {
    let (updated_at,): (DateTime<Utc>,) = sqlx::query_as(&peisear_storage::dialect::sql(
        r#"SELECT updated_at FROM projects WHERE id = ?1"#,
    ))
    .bind(project_id)
    .fetch_one(&app.db)
    .await
    .expect("read project updated_at");
    updated_at.to_rfc3339()
}

/// POST `/projects/{project_id}/edit` with a given
/// `client_updated_at` and a new name+description.
async fn post_project_update(
    app: &TestApp,
    project_id: &str,
    client_updated_at: &str,
    new_name: &str,
    new_description: &str,
) -> axum_test::TestResponse {
    let url = format!("/projects/{project_id}/edit");
    app.server
        .post(&url)
        .form(&[
            ("name", new_name),
            ("description", new_description),
            ("team_id", ""),
            ("client_updated_at", client_updated_at),
        ])
        .await
}

/// POST `/projects/{project_id}/issues/{issue_id}` with the
/// minimum form fields needed to satisfy validation. Title is
/// the only field the test changes; everything else is held
/// constant so the test asserts the lock check, not other
/// behaviour.
async fn post_issue_update(
    app: &TestApp,
    project_id: &str,
    issue_id: &str,
    client_updated_at: &str,
    new_title: &str,
) -> axum_test::TestResponse {
    let url = format!("/projects/{project_id}/issues/{issue_id}");
    app.server
        .post(&url)
        .form(&[
            ("title", new_title),
            ("description", "test body"),
            ("status", "open"),
            ("priority", "medium"),
            ("effort", ""),
            ("assignee_id", ""),
            ("client_updated_at", client_updated_at),
        ])
        .await
}

/// POST `/projects/{project_id}/issues/{issue_id}` changing only
/// `planned_start_at`, holding every other field constant. Title
/// matches `create_issue`'s fixture value so this is genuinely a
/// planned-dates-only edit, not a disguised title change.
async fn post_issue_planned_dates_update(
    app: &TestApp,
    project_id: &str,
    issue_id: &str,
    client_updated_at: &str,
    planned_start_at: &str,
) -> axum_test::TestResponse {
    let url = format!("/projects/{project_id}/issues/{issue_id}");
    app.server
        .post(&url)
        .form(&[
            ("title", "Plan me"),
            ("description", "test body"),
            ("status", "open"),
            ("priority", "medium"),
            ("effort", ""),
            ("assignee_id", ""),
            ("planned_start_at", planned_start_at),
            ("planned_end_at", ""),
            ("client_updated_at", client_updated_at),
        ])
        .await
}

/// POST the kanban status-change JSON endpoint with a given
/// client_updated_at. Returns the response so the caller
/// asserts on its status code.
async fn post_status_change(
    app: &TestApp,
    project_id: &str,
    issue_id: &str,
    client_updated_at: &str,
    new_status: &str,
) -> axum_test::TestResponse {
    let url = format!("/projects/{project_id}/issues/{issue_id}/status");
    app.server
        .post(&url)
        .json(&serde_json::json!({
            "status": new_status,
            "client_updated_at": client_updated_at,
        }))
        .await
}

/// POST the day view drag's own JSON endpoint,
/// `/projects/{project_id}/issues/{issue_id}/schedule`, with a given
/// `client_updated_at`. Parallel to `post_status_change` above.
async fn post_schedule_change(
    app: &TestApp,
    project_id: &str,
    issue_id: &str,
    client_updated_at: &str,
    planned_start_at: &str,
    planned_end_at: &str,
) -> axum_test::TestResponse {
    let url = format!("/projects/{project_id}/issues/{issue_id}/schedule");
    app.server
        .post(&url)
        .json(&serde_json::json!({
            "planned_start_at": planned_start_at,
            "planned_end_at": planned_end_at,
            "client_updated_at": client_updated_at,
        }))
        .await
}

/// `CAL-004`: POST the keyboard move control's own form,
/// `/schedule/move`. Parallel to `post_schedule_change` above;
/// requires the issue to already carry a `planned_start_at` (the
/// move handler's own defensive check).
async fn post_schedule_move(
    app: &TestApp,
    project_id: &str,
    issue_id: &str,
    client_updated_at: &str,
    target_date: &str,
) -> axum_test::TestResponse {
    let url = format!("/projects/{project_id}/issues/{issue_id}/schedule/move");
    app.server
        .post(&url)
        .form(&[
            ("target_date", target_date),
            ("client_updated_at", client_updated_at),
        ])
        .await
}

// ── Sprint helpers ─────────────────────────────────────────

/// Read a sprint's `updated_at` directly from the DB and
/// format as RFC3339, matching what the production handler
/// puts in form hidden inputs.
async fn read_sprint_updated_at(app: &TestApp, sprint_id: &str) -> String {
    let (updated_at,): (DateTime<Utc>,) = sqlx::query_as(&peisear_storage::dialect::sql(
        r#"SELECT updated_at FROM sprints WHERE id = ?1"#,
    ))
    .bind(sprint_id)
    .fetch_one(&app.db)
    .await
    .expect("read sprint updated_at");
    updated_at.to_rfc3339()
}

/// Read a team's slug from the DB. Tests that create a team
/// only know its id; the URL needs the slug, and computing it
/// from the team name is fragile (special chars, dedup), so
/// we just look it up.
async fn read_team_slug(app: &TestApp, team_id: &str) -> String {
    let (slug,): (String,) = sqlx::query_as(&peisear_storage::dialect::sql(
        r#"SELECT slug FROM teams WHERE id = ?1"#,
    ))
    .bind(team_id)
    .fetch_one(&app.db)
    .await
    .expect("read team slug");
    slug
}

// ── Capacity helpers ───────────────────────────────────────

/// Insert a capacity period row directly via storage. Used
/// over the form path because we don't need to exercise form
/// validation here — just need a row to lock against.
async fn create_capacity_row(app: &TestApp, user_id: &str, points: i64) -> String {
    peisear_storage::user_capacities::insert(
        &app.db,
        &common::auth::requester_id_for(user_id),
        points,
        None,
        None,
        None,
    )
    .await
    .expect("insert capacity row")
}

/// Read a capacity row's `updated_at`, RFC3339-formatted.
async fn read_capacity_updated_at(app: &TestApp, row_id: &str) -> String {
    let (updated_at,): (DateTime<Utc>,) = sqlx::query_as(&peisear_storage::dialect::sql(
        r#"SELECT updated_at FROM user_capacities WHERE id = ?1"#,
    ))
    .bind(row_id)
    .fetch_one(&app.db)
    .await
    .expect("read capacity updated_at");
    updated_at.to_rfc3339()
}

/// POST `/settings/capacity/{row_id}` with a given
/// client_updated_at and a new points value. Holds period and
/// note constant — only points changes — so the test asserts
/// on the lock check rather than other validation.
async fn post_capacity_update(
    app: &TestApp,
    row_id: &str,
    client_updated_at: &str,
    new_points: i64,
) -> axum_test::TestResponse {
    let url = format!("/settings/capacity/{row_id}");
    let points_str = new_points.to_string();
    app.server
        .post(&url)
        .form(&[
            ("points", points_str.as_str()),
            ("period_start", ""),
            ("period_end", ""),
            ("note", ""),
            ("client_updated_at", client_updated_at),
        ])
        .await
}
