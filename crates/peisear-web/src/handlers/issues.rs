//! Issue CRUD handlers including the board view with drag‑and‑drop
//! status updates.

use axum::{
    Form, Json,
    extract::{Path, Query, State},
    response::{IntoResponse, Redirect},
};
use peisear_core::{IssueStatus, Priority};
use peisear_i18n::{Locale, MessageKey};
use peisear_storage::{
    issues, metrics_snapshots, notifications as notif_store, project_health, projects, view_states,
};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    AppError, AppResult, AppState,
    components::{self, Column, t},
    extractors::{AuthUser, Requester},
    handlers::access,
};

/// Query parameters for the project detail page.
///
/// `view` selects board vs list view (existing). `status`,
/// `assignee`, and `sort` are Phase A Step 3 additions: they
/// drive filter and sort on the list view, persist as the
/// user's server-side default for that project, and round-trip
/// through breadcrumb back-links so the user returns to the
/// same filtered view.
///
/// All filter/sort fields are `Option<String>`. The interpretation
/// is:
///
/// - `None` (parameter not in URL) → fall back to the server-
///   stored default; if no default is stored, fall back to the
///   factory default declared in `factory_default()` below.
/// - `Some("")` (parameter present but empty, e.g. user picked
///   "all" from a dropdown that submits an empty value) → treat
///   as "no constraint" / "factory default".
/// - `Some(value)` → that value is the active filter/sort.
#[derive(Debug, Deserialize, Serialize, Default, Clone)]
pub struct ProjectViewQuery {
    pub view: Option<String>,
    pub status: Option<String>,
    pub assignee: Option<String>,
    pub sort: Option<String>,
    pub flash: Option<String>,
}

impl ProjectViewQuery {
    /// True if any filter/sort parameter (i.e. anything other than
    /// `view` and `flash`) was explicitly provided in the URL.
    /// When this is true we save the state as the user's new
    /// server-side default; when false we *load* the default and
    /// don't touch it.
    fn has_explicit_filter_or_sort(&self) -> bool {
        self.status.is_some() || self.assignee.is_some() || self.sort.is_some()
    }

    /// Merge query parameters with a previously-saved state.
    /// URL parameters always win where present; missing
    /// parameters inherit from `saved`. This is the
    /// "URL primary, server default secondary" merge described in
    /// peisear-feature-spec-v2.1 §4.4 / appendix decision A-3 = C.
    fn merge_with_saved(self, saved: ProjectViewQuery) -> ProjectViewQuery {
        ProjectViewQuery {
            view: self.view.or(saved.view),
            status: self.status.or(saved.status),
            assignee: self.assignee.or(saved.assignee),
            sort: self.sort.or(saved.sort),
            // `flash` is intentionally NOT inherited — it's a
            // one-shot UI message, not user preference.
            flash: self.flash,
        }
    }

    /// The shape we serialise into `user_view_states.state_json`.
    /// Only the persistence-worthy fields. `flash` and `view` are
    /// omitted: `flash` is one-shot, and `view` (board vs list)
    /// is already remembered by the user on a per-link basis via
    /// the breadcrumbs / nav buttons.
    fn to_persisted_json(&self) -> String {
        // Use a tiny anonymous type so we never accidentally
        // persist `flash` or `view`.
        #[derive(Serialize)]
        struct Persisted<'a> {
            status: Option<&'a str>,
            assignee: Option<&'a str>,
            sort: Option<&'a str>,
        }
        let p = Persisted {
            status: self.status.as_deref(),
            assignee: self.assignee.as_deref(),
            sort: self.sort.as_deref(),
        };
        // serde_json::to_string can't fail for a struct of
        // Option<&str>, but we still default defensively to "{}"
        // so a future schema bump doesn't crash live traffic.
        serde_json::to_string(&p).unwrap_or_else(|_| "{}".to_string())
    }

    /// Parse JSON we pulled from `user_view_states.state_json`.
    /// Returns a default-empty state if parsing fails — a corrupt
    /// row should not break the page render. The render will then
    /// fall back to factory defaults via `merge_with_saved`.
    fn from_persisted_json(json: &str) -> ProjectViewQuery {
        #[derive(Deserialize)]
        struct Persisted {
            #[serde(default)]
            status: Option<String>,
            #[serde(default)]
            assignee: Option<String>,
            #[serde(default)]
            sort: Option<String>,
        }
        match serde_json::from_str::<Persisted>(json) {
            Ok(p) => ProjectViewQuery {
                view: None,
                status: p.status,
                assignee: p.assignee,
                sort: p.sort,
                flash: None,
            },
            Err(_) => ProjectViewQuery::default(),
        }
    }
}

/// The set of valid sort orderings on the list view. Centralised
/// so the handler, component, and tests share the same vocabulary.
const SORT_PRIORITY: &str = "priority";
const SORT_CREATED: &str = "created";
const SORT_UPDATED: &str = "updated";

/// Apply `query.status`, `query.assignee`, and `query.sort` to a
/// raw issue list pulled from the DB. Returns a new Vec —
/// allocation cost is negligible at the team sizes peisear targets
/// (5–30 members), and an in-memory pass keeps the storage layer
/// out of UI concerns.
///
/// `status = ""` or unset → no status filter.
/// `assignee = "unassigned"` → only issues with no assignee.
/// `assignee = "<id>"` → only that user's issues.
/// `assignee = ""` or unset → no assignee filter.
/// `sort = "priority"` → urgent first, then high, medium, low,
///   stable on prior order within ties (so the storage default,
///   newest first, remains as the tiebreaker).
/// `sort = "created"` → newest first.
/// `sort = "updated"` → most-recently-updated first.
/// Unknown / missing → preserve the storage-layer default
///   ordering: `created_at DESC, rowid DESC` -- newest first, and
///   nothing else (`ORD-001`). The board's status columns are built
///   from `IssueStatus::all()`, not from this ordering, so it never
///   decides which column comes first.
fn apply_filter_and_sort(
    mut issues: Vec<peisear_core::Issue>,
    query: &ProjectViewQuery,
) -> Vec<peisear_core::Issue> {
    if let Some(s) = query.status.as_deref().filter(|s| !s.is_empty()) {
        issues.retain(|i| i.status.as_str() == s);
    }
    if let Some(a) = query.assignee.as_deref().filter(|s| !s.is_empty()) {
        if a == "unassigned" {
            issues.retain(|i| i.assignee_id.is_none());
        } else {
            let a_owned = a.to_string();
            issues.retain(|i| i.assignee_id.as_deref() == Some(&a_owned));
        }
    }
    match query.sort.as_deref() {
        Some(SORT_PRIORITY) => {
            // Stable sort preserves the storage-default order
            // among issues with equal priority. The severity order
            // itself lives in `Priority::severity_rank` (`PLAN-003`),
            // not here.
            issues.sort_by_key(|i| i.priority.severity_rank());
        }
        Some(SORT_CREATED) => {
            issues.sort_by_key(|i| std::cmp::Reverse(i.created_at));
        }
        Some(SORT_UPDATED) => {
            issues.sort_by_key(|i| std::cmp::Reverse(i.updated_at));
        }
        _ => {} // unknown/none → keep storage-layer order
    }
    issues
}

/// Project detail page: renders either board (kanban) or list view.
///
/// Implements the URL-primary / server-default-secondary
/// filter+sort scheme from peisear-feature-spec-v2.1 §4.4:
///
/// 1. The handler reads `q` from the URL.
/// 2. It loads the user's saved default for this view (if any).
/// 3. It merges them: every URL-supplied field wins; fields the
///    URL omitted inherit from the saved default.
/// 4. It applies the merged filter/sort to the issue list before
///    rendering.
/// 5. If the URL itself supplied any filter/sort field, the
///    merged state is upserted as the user's new saved default.
///    A bare URL (no filter/sort) does NOT overwrite the saved
///    state — that would erase the user's preference every time
///    they navigated via a generic link.
pub async fn project_detail(
    AuthUser(user): AuthUser,
    Requester(rid): Requester,
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Query(q): Query<ProjectViewQuery>,
) -> AppResult<impl IntoResponse> {
    let project = projects::find_accessible(&state.db, &project_id, &user.id).await?;
    // `PERM-002` (`RFC 035` §3): the write controls this page renders
    // (the new-issue link, and the board/list status forms) are gated
    // on the same rule `PERM-001`'s route-level check enforces, read
    // here as a value rather than a refusal.
    let can_write = access::can_write_project(&state.db, &project, &user.id).await?;
    let all_issues = issues::list_in_project(&state.db, &project_id).await?;
    let assignees = issues::list_assignee_candidates(&state.db, &project_id).await?;
    let workload = issues::project_workload(&state.db, &project_id).await?;
    let raw_health = project_health::for_project(&state.db, &project_id).await?;
    // Phase 2 trend window: 7-14 days before now. We fetch
    // snapshots in this window, take their median score as the
    // "past baseline", and report Up / Down / Flat against today.
    // An empty list (no snapshots yet — first time the project is
    // viewed, or a fresh install) yields Trend::Unavailable, which
    // the UI hides.
    let past_snapshots = metrics_snapshots::recent_for_project(
        &state.db,
        &project_id,
        peisear_core::project_health::TREND_PAST_WINDOW_MIN_DAYS,
        peisear_core::project_health::TREND_PAST_WINDOW_MAX_DAYS,
    )
    .await?;
    // The function only needs the past score values, not the
    // full ProjectHealthRaw. The denormalised score column is
    // the right input here per the design rationale (today's
    // weights aren't applied to yesterday's data).
    let past_scores: Vec<u8> = past_snapshots.iter().map(|s| s.score_value).collect();
    let health = peisear_core::project_health::compute_report_with_trend(raw_health, &past_scores);

    // Step 3: merge URL with server-saved default.
    let view_key = view_states::project_issues_key(&project_id);
    let url_had_explicit = q.has_explicit_filter_or_sort();
    let saved = match view_states::get(&state.db, &rid, &view_key).await? {
        Some(json) => ProjectViewQuery::from_persisted_json(&json),
        None => ProjectViewQuery::default(),
    };
    let merged = q.merge_with_saved(saved);

    // Persist the merged state IF the URL contributed something.
    // A user navigating via a link without filter/sort must NOT
    // erase their previously chosen default.
    if url_had_explicit {
        let to_save = merged.to_persisted_json();
        view_states::upsert(&state.db, &rid, &view_key, &to_save).await?;
    }

    let filtered_issues = apply_filter_and_sort(all_issues.clone(), &merged);

    let mut columns: Vec<Column> = IssueStatus::all()
        .into_iter()
        .map(|s| Column {
            status: s,
            issues: Vec::new(),
        })
        .collect();
    // Board view's columns are NOT filtered — the board is the
    // user's mental map of all the work in the project, and
    // hiding columns based on a `status` filter would be
    // surprising. We apply filter only to the list view.
    for issue in &all_issues {
        if let Some(col) = columns.iter_mut().find(|c| c.status == issue.status) {
            col.issues.push(issue.clone());
        }
    }

    let view_mode = match merged.view.as_deref() {
        Some("list") => "list".to_string(),
        _ => "board".to_string(),
    };

    let unread_count = notif_store::unread_count_for_user(&state.db, &rid).await?;

    Ok(components::issues::render_project_detail(
        user,
        project,
        columns,
        view_mode,
        filtered_issues,
        assignees,
        workload,
        health,
        merged.flash,
        merged.status.unwrap_or_default(),
        merged.assignee.unwrap_or_default(),
        merged.sort.unwrap_or_default(),
        unread_count,
        can_write,
    ))
}

/// `HLT-001` (RFC 008 §1): the basis route. Renders exactly the
/// issue set behind one indicator's count — not a filter that
/// reconstructs it, the same set `project_health::for_project`
/// already computed. Recomputes the health raw fresh on every visit
/// (`§2.1`: "one authority for the membership of a set") rather than
/// carrying ids through the URL, so the route always reflects the
/// live set even if it has moved since the explanation row that
/// linked here was rendered.
///
/// `§2.4`: no separate access check beyond `find_accessible` — this
/// is a different view of the project's own issues, and every issue
/// in a project is visible to anyone who can access the project (no
/// per-issue ACL exists in this codebase beyond project membership).
///
/// An unknown slug, or an indicator with no issue-shaped basis
/// (`WipCompliance`, structurally — `§2.3`), both 404: neither has
/// anything to render, and a route that rendered an empty page for
/// `WipCompliance` specifically would itself be a tell.
pub async fn health_indicator_basis(
    AuthUser(user): AuthUser,
    Requester(rid): Requester,
    State(state): State<AppState>,
    Path((project_id, indicator_slug)): Path<(String, String)>,
) -> AppResult<impl IntoResponse> {
    let project = projects::find_accessible(&state.db, &project_id, &user.id).await?;
    let kind = peisear_core::project_health::IndicatorKind::from_slug(&indicator_slug)
        .ok_or(AppError::NotFound)?;
    let raw = project_health::for_project(&state.db, &project_id).await?;
    let basis_ids = raw.basis_for(kind).ok_or(AppError::NotFound)?.to_vec();

    let id_set: std::collections::HashSet<&str> = basis_ids.iter().map(String::as_str).collect();
    let basis_issues: Vec<peisear_core::Issue> =
        issues::list_all_in_project(&state.db, &project_id)
            .await?
            .into_iter()
            .filter(|i| id_set.contains(i.id.as_str()))
            .collect();

    let unread_count = notif_store::unread_count_for_user(&state.db, &rid).await?;

    Ok(components::issues::render_health_indicator_basis(
        user,
        project,
        kind,
        basis_issues,
        unread_count,
    ))
}

pub async fn new_page(
    AuthUser(user): AuthUser,
    Requester(rid): Requester,
    State(state): State<AppState>,
    Path(project_id): Path<String>,
) -> AppResult<impl IntoResponse> {
    let project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let assignees = issues::list_assignee_candidates(&state.db, &project_id).await?;
    let workload = issues::project_workload(&state.db, &project_id).await?;
    let unread_count = notif_store::unread_count_for_user(&state.db, &rid).await?;
    Ok(components::issues::render_issue_new(
        user,
        project,
        Priority::all().to_vec(),
        IssueStatus::all().to_vec(),
        assignees,
        workload,
        None,
        unread_count,
    ))
}

#[derive(Debug, Deserialize, Validate)]
pub struct IssueForm {
    #[validate(length(min = 1, max = 200, message = "Title is required (max 200 chars)."))]
    pub title: String,
    #[validate(length(max = 10_000, message = "Description too long (max 10,000 chars)."))]
    pub description: String,
    pub status: String,
    pub priority: String,
    /// Effort estimate as a string from the form `<select>`. The empty
    /// string means "not estimated" (`None`); any positive integer is
    /// passed through to storage. Validation lives in [`parse_effort`]
    /// rather than `validator` derives so the empty-string case is
    /// handled cleanly.
    #[serde(default)]
    pub effort: String,
    /// User id from the assignee `<select>`. The empty string means
    /// "unassigned" (`None`). Any non-empty value must match a user
    /// who is a valid candidate for this project — see
    /// [`validate_assignee`].
    #[serde(default)]
    pub assignee_id: String,
    /// RFC3339 timestamp captured when the edit form was rendered.
    /// Validated against the issue's current `updated_at` to detect
    /// concurrent edits per peisear-feature-spec-v2.1 §21.4. Optional
    /// only for backwards compat during the Phase A rollout window —
    /// after Step 5 lands fully, every form template embeds this as
    /// a hidden input. A missing value triggers an explicit conflict
    /// rather than silently bypassing the check.
    #[serde(default)]
    pub client_updated_at: String,
    /// `CAL-001` (RFC 002). `datetime-local` input value
    /// (`YYYY-MM-DDTHH:MM`) or empty for "no plan date set". Present
    /// on this shared struct but only read by [`update`] — the
    /// create form (handoff §1) does not render these two inputs, so
    /// `create`/`create_sub_issue` always pass `None` for both
    /// regardless of what (if anything) arrives here.
    #[serde(default)]
    pub planned_start_at: String,
    #[serde(default)]
    pub planned_end_at: String,
}

/// Parse a `datetime-local` input value as it arrives from a browser
/// form: `""` means "not set" (`None`); `YYYY-MM-DDTHH:MM` parses to
/// a UTC instant. RFC 002 §Out of scope / CAL-001 §2.5: this is a
/// naive stamp, not a time-zone conversion — the wall-clock digits
/// the user typed become the same digits in UTC, deliberately, until
/// the Phase E locale work adds real time-zone awareness. A value
/// typed by a user outside UTC will not display back as the same
/// wall-clock time they entered.
fn parse_planned_datetime(
    raw: &str,
    field: peisear_i18n::Field,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let naive = chrono::NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M")
        .map_err(|_| AppError::Validation(t(MessageKey::FieldMustBeDatetimeFormat { field })))?;
    Ok(Some(naive.and_utc()))
}

/// Parse an effort string as it arrives from a browser form.
///
/// `""` (the "—" preset) → `None` (not estimated).
/// `"3"` → `Some(3)`. Negative numbers, zero, and non-numeric strings
/// are validation errors.
fn parse_effort(raw: &str) -> Result<Option<i64>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let n: i64 = trimmed.parse().map_err(|_| {
        AppError::Validation(t(MessageKey::FieldMustBePositiveInteger {
            field: peisear_i18n::Field::EffortPoints,
        }))
    })?;
    if n <= 0 {
        return Err(AppError::Validation(t(
            MessageKey::FieldMustBePositiveInteger {
                field: peisear_i18n::Field::EffortPoints,
            },
        )));
    }
    Ok(Some(n))
}

/// Validate an assignee submission against the project's candidate set.
///
/// The empty string yields `None` (unassigned). Any non-empty value
/// must appear in the candidate list returned by
/// [`peisear_storage::issues::list_assignee_candidates`] — anything
/// else is a 400, not a silent fallback. Falling back to "unassigned"
/// on an unknown id would lose user-submitted data; rejecting forces
/// the client to refresh and try again.
async fn validate_assignee(
    pool: &peisear_storage::Pool,
    project_id: &str,
    raw: &str,
) -> Result<Option<String>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let candidates = issues::list_assignee_candidates(pool, project_id).await?;
    if candidates.iter().any(|c| c.id == trimmed) {
        Ok(Some(trimmed.to_string()))
    } else {
        Err(AppError::Validation(t(MessageKey::InvalidAssigneeMessage)))
    }
}

pub async fn create(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Form(form): Form<IssueForm>,
) -> AppResult<Redirect> {
    form.validate()
        .map_err(|e| AppError::Validation(super::format_validation(&e)))?;

    // Enforce access to the project.
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;

    let status = IssueStatus::parse(&form.status)
        .ok_or_else(|| AppError::Validation(t(MessageKey::InvalidStatus)))?;
    let priority = Priority::parse(&form.priority)
        .ok_or_else(|| AppError::Validation(t(MessageKey::InvalidPriority)))?;
    let effort = parse_effort(&form.effort)?;
    let assignee_id = validate_assignee(&state.db, &project_id, &form.assignee_id).await?;

    let id = uuid::Uuid::new_v4().to_string();
    issues::insert(
        &state.db,
        &id,
        &project_id,
        &user.id,
        issues::IssueFields {
            title: form.title.trim(),
            description: form.description.trim(),
            status,
            priority,
            effort,
            assignee_id: assignee_id.as_deref(),
            // The create form doesn't render plan-date inputs
            // (handoff §1) — always None here regardless of form.
            planned_start_at: None,
            planned_end_at: None,
        },
    )
    .await?;
    Ok(Redirect::to(&format!("/projects/{project_id}/issues/{id}")))
}

/// GET form for creating a sub-issue under a parent (Phase C
/// PR1, peisear-feature-spec-v2.1 §8.3). The form posts to the
/// sibling POST handler `create_sub_issue`. Like top-level
/// issue creation, the sub-issue can pick its own assignee,
/// priority, status, and effort. Sprint membership follows
/// the parent (no sprint picker in this form).
pub async fn new_sub_issue_form(
    AuthUser(user): AuthUser,
    Requester(rid): Requester,
    State(state): State<AppState>,
    Path((project_id, parent_issue_id)): Path<(String, String)>,
) -> AppResult<axum::response::Html<String>> {
    let project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let parent = issues::find(&state.db, &parent_issue_id, &project_id).await?;

    // Reject if parent is itself a sub-issue (nested sub-issues
    // not allowed). The trigger would catch this at the SQL
    // level, but bouncing here gives a better error.
    if parent.is_sub_issue() {
        return Err(AppError::Validation(t(
            MessageKey::SubIssueCannotNestLongMessage,
        )));
    }

    let assignees = issues::list_assignee_candidates(&state.db, &project_id).await?;
    let unread_count = notif_store::unread_count_for_user(&state.db, &rid).await?;
    Ok(components::issues::render_new_sub_issue_form(
        user,
        project,
        parent,
        assignees,
        unread_count,
    ))
}

/// POST handler for creating a sub-issue under a parent.
pub async fn create_sub_issue(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, parent_issue_id)): Path<(String, String)>,
    Form(form): Form<IssueForm>,
) -> AppResult<Redirect> {
    form.validate()
        .map_err(|e| AppError::Validation(super::format_validation(&e)))?;

    // Access check on the project.
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;
    // Existence + project-membership check on the parent.
    let parent = issues::find(&state.db, &parent_issue_id, &project_id).await?;
    if parent.is_sub_issue() {
        return Err(AppError::Validation(t(
            MessageKey::SubIssueCannotNestLongMessage,
        )));
    }

    let status = IssueStatus::parse(&form.status)
        .ok_or_else(|| AppError::Validation(t(MessageKey::InvalidStatus)))?;
    let priority = Priority::parse(&form.priority)
        .ok_or_else(|| AppError::Validation(t(MessageKey::InvalidPriority)))?;
    let effort = parse_effort(&form.effort)?;
    let assignee_id = validate_assignee(&state.db, &project_id, &form.assignee_id).await?;

    let id = uuid::Uuid::new_v4().to_string();
    issues::insert_sub_issue(
        &state.db,
        &id,
        &project_id,
        &parent_issue_id,
        &user.id,
        form.title.trim(),
        form.description.trim(),
        status,
        priority,
        effort,
        assignee_id.as_deref(),
    )
    .await?;
    // Redirect back to the parent so the user sees the new
    // sub-issue rendered in the parent's Sub-issues list.
    Ok(Redirect::to(&format!(
        "/projects/{project_id}/issues/{parent_issue_id}"
    )))
}

#[derive(Debug, Deserialize)]
pub struct DetailQuery {
    /// Legacy `?edit=1` parameter from before Phase B PR3.
    /// Triggers a 308 redirect to the new
    /// `/projects/{id}/issues/{issue_id}/edit` URL so that
    /// bookmarked links and external embeds continue to land on
    /// the edit form.
    pub edit: Option<u8>,
    pub flash: Option<String>,
    /// `CAL-004`: present when this page was reached from a calendar
    /// block (`components::calendar::render_block`'s own
    /// `return_qs`). Threads the calendar's view/date/surface into
    /// the move control, both to size its day `<select>` from the
    /// same window the calendar itself is showing and to carry the
    /// return trip (`FR-NAV-005`) in the move form's hidden fields.
    /// All three default sensibly (see
    /// `crate::handlers::calendar::parse_view`/`parse_anchor`) when
    /// absent — a direct visit to the issue page, not through the
    /// calendar.
    #[serde(default)]
    pub from_view: Option<String>,
    #[serde(default)]
    pub from_date: Option<String>,
    #[serde(default)]
    pub from_surface: Option<String>,
}

/// Read-only issue detail page (Phase B PR3 / B-3 split).
///
/// Edit mode now lives at the explicit
/// `/projects/{id}/issues/{issue_id}/edit` URL — this handler
/// always renders read-only. The `?edit=1` legacy parameter is
/// honoured via 308 redirect for backwards compatibility with
/// links bookmarked before 0.18.0.
pub async fn detail_page(
    user: AuthUser,
    rid: Requester,
    state: State<AppState>,
    path: Path<(String, String)>,
    Query(q): Query<DetailQuery>,
) -> AppResult<axum::response::Response> {
    use axum::response::IntoResponse;

    // Legacy ?edit=1 → 308 to new /edit URL. 308 (not 301) so a
    // future POST against the legacy URL with ?edit=1 keeps its
    // method intact — symmetric with the /me→/today migration
    // in 0.17.0.
    if q.edit == Some(1) {
        let (project_id, issue_id) = &path.0;
        let target = format!("/projects/{project_id}/issues/{issue_id}/edit");
        return Ok((
            axum::http::StatusCode::PERMANENT_REDIRECT,
            [(axum::http::header::LOCATION, target)],
        )
            .into_response());
    }

    Ok(render_detail_or_edit(
        user,
        rid,
        state,
        path,
        q.flash,
        q.from_view,
        q.from_date,
        q.from_surface,
        false,
    )
    .await?
    .into_response())
}

/// Edit-mode issue detail page (Phase B PR3 / B-3).
///
/// Same handler logic as `detail_page` but renders the edit
/// form. URL-driven edit mode means refresh, browser-history
/// back, and "Open in new tab" all behave consistently with the
/// user's mental model — `/edit` is a place, not a state hidden
/// inside a query parameter.
pub async fn edit_page(
    user: AuthUser,
    rid: Requester,
    state: State<AppState>,
    path: Path<(String, String)>,
    Query(q): Query<DetailQuery>,
) -> AppResult<impl IntoResponse> {
    // The legacy `?edit=1` on the new URL is harmless; we just
    // ignore it here. (No reason for it to appear, but graceful
    // is better than 400.)
    let _ = q.edit;
    render_detail_or_edit(
        user,
        rid,
        state,
        path,
        q.flash,
        q.from_view,
        q.from_date,
        q.from_surface,
        true,
    )
    .await
}

/// Shared rendering path for view and edit modes. Both endpoints
/// load the same data; the only difference is the
/// `is_edit_mode` flag passed to the renderer.
#[allow(clippy::too_many_arguments)]
async fn render_detail_or_edit(
    AuthUser(user): AuthUser,
    Requester(rid): Requester,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    flash: Option<String>,
    from_view: Option<String>,
    from_date: Option<String>,
    from_surface: Option<String>,
    is_edit_mode: bool,
) -> AppResult<axum::response::Html<String>> {
    // Detail mode stays a read on `find_accessible`; edit mode is a
    // write surface and goes through the same check its own form
    // submission will face (`RFC 035` §2).
    let project = if is_edit_mode {
        access::writable_project(&state.db, &project_id, &user.id).await?
    } else {
        projects::find_accessible(&state.db, &project_id, &user.id).await?
    };
    // `PERM-002` (`RFC 035` §3): edit mode's own route already proved
    // write access above, so `can_write` is trivially `true` there;
    // detail mode is a read reachable by anyone who can see the
    // project, so it needs the same check `PERM-001`'s route-level
    // helper applies, read here as a value instead of a refusal.
    let can_write = if is_edit_mode {
        true
    } else {
        access::can_write_project(&state.db, &project, &user.id).await?
    };
    let issue = issues::find(&state.db, &issue_id, &project_id).await?;

    let view = build_issue_detail_view(
        &state,
        user,
        &rid,
        project,
        issue,
        can_write,
        is_edit_mode,
        flash,
        from_view,
        from_date,
        from_surface,
        String::new(),
        None,
    )
    .await?;

    Ok(components::issues::render_issue_detail(view))
}

/// Everything `render_detail_or_edit` and `create_comment` (a refused
/// submission re-renders this same page, `RFC 034` `§7.4`'s form
/// contract) both need past the access check and the issue lookup,
/// which differ between the two callers and so stay with them. The
/// last two parameters are the comment form's own state: empty/`None`
/// on an ordinary visit, the submitted draft and its refusal message
/// when `create_comment` calls this on a validation failure.
#[allow(clippy::too_many_arguments)]
async fn build_issue_detail_view(
    state: &AppState,
    user: peisear_core::CurrentUser,
    rid: &peisear_auth::jwt::RequesterId,
    project: peisear_core::Project,
    issue: peisear_core::Issue,
    can_write: bool,
    is_edit_mode: bool,
    flash: Option<String>,
    from_view: Option<String>,
    from_date: Option<String>,
    from_surface: Option<String>,
    comment_draft: String,
    comment_error: Option<String>,
) -> AppResult<components::issues::IssueDetailView> {
    let project_id = project.id.clone();
    let issue_id = issue.id.clone();

    // `CAL-005`: the target is any day, chosen through a native date
    // input — not a `<select>` bounded by a window, per `CAL-004`'s
    // own §5 (a day-view visit offered exactly one option, making a
    // Move from it a no-op). `from_view`/`from_date` are still parsed
    // here, but only to normalise the return trip's hidden fields
    // (`FR-NAV-005`); nothing downstream uses them to size anything.
    // Absent context (a direct visit, not through a calendar block)
    // defaults to the same `Week`-anchored-on-today shape
    // `handlers::calendar`'s own pages already default to.
    let move_calendar_view = crate::handlers::calendar::parse_view(from_view.as_deref());
    let move_calendar_anchor = crate::handlers::calendar::parse_anchor(from_date.as_deref());
    let move_return_surface = if from_surface.as_deref() == Some("project") {
        "project".to_string()
    } else {
        "personal".to_string()
    };
    let assignees = issues::list_assignee_candidates(&state.db, &project_id).await?;
    let workload = issues::project_workload(&state.db, &project_id).await?;

    // Sub-issue context (Phase C PR1). Two pieces:
    //
    // 1. The sub-issues *of* this issue. Empty for sub-issues
    //    (they can't have children themselves), and for top-
    //    level issues that haven't been broken down yet.
    // 2. The parent issue, if this row *is* a sub-issue.
    //    Used for the breadcrumb "Project / Parent / This".
    //
    // Both lookups are cheap (single index hit each) so we run
    // them unconditionally rather than gating on the issue's
    // hierarchy state.
    let sub_issues = if issue.is_top_level() {
        peisear_storage::issues::list_sub_issues_of(&state.db, &issue_id).await?
    } else {
        Vec::new()
    };
    let parent_issue = if let Some(parent_id) = &issue.parent_issue_id {
        Some(peisear_storage::issues::find(&state.db, parent_id, &project_id).await?)
    } else {
        None
    };

    // Sprint options: only when the project belongs to a team
    // and that team has planned/active sprints. Personal
    // projects skip this entirely (sprints are a team feature).
    let (sprint_options, current_sprint_id) = if let Some(team_id) = &project.team_id {
        let all = peisear_storage::sprints::list_for_team(&state.db, team_id).await?;
        let opts: Vec<(String, String)> = all
            .into_iter()
            .filter(|s| !matches!(s.status, peisear_core::sprints::SprintStatus::Completed))
            .map(|s| (s.id, s.name))
            .collect();
        let cur = peisear_storage::sprints::sprint_for_issue(&state.db, &issue_id).await?;
        (opts, cur)
    } else {
        (Vec::new(), None)
    };

    let unread_count = notif_store::unread_count_for_user(&state.db, rid).await?;
    let comments = build_comment_views(&state.db, &issue_id).await?;

    Ok(components::issues::IssueDetailView {
        user,
        project,
        issue,
        priorities: Priority::all().to_vec(),
        statuses: IssueStatus::all().to_vec(),
        assignees,
        workload,
        sprint_options,
        current_sprint_id,
        sub_issues,
        parent_issue,
        flash,
        editing: is_edit_mode,
        can_write,
        move_context: components::issues::ScheduleMoveContext {
            return_view: move_calendar_view.as_str().to_string(),
            return_date: move_calendar_anchor.format("%Y-%m-%d").to_string(),
            return_surface: move_return_surface,
        },
        unread_count,
        comments,
        comment_draft,
        comment_error,
    })
}

/// `COM-002` round 2: `issue_comments::list_for_issue` now joins
/// `users` itself and carries `author_display_name` on the row, so
/// this is a plain mapping, not a lookup — no loop over distinct
/// author ids, no cache, nothing that can fail past the one query
/// above.
async fn build_comment_views(
    db: &peisear_storage::Pool,
    issue_id: &str,
) -> AppResult<Vec<components::issues::CommentView>> {
    let comments = peisear_storage::issue_comments::list_for_issue(db, issue_id).await?;
    Ok(comments
        .into_iter()
        .map(|c| components::issues::CommentView {
            id: c.id,
            author_id: c.author_id,
            author_display_name: c.author_display_name,
            created_at: c.created_at,
            body: c.body,
            question_state: c.question_state,
        })
        .collect())
}

/// `COM-002` (`RFC 034` §5.4). Deliberately not `#[derive(Validate)]`
/// like `IssueForm` above: a refusal must preserve exactly what was
/// typed (`§7.4`'s form contract), so this handler inspects
/// `form.body` directly rather than losing it behind a boolean
/// `validate()` failure.
#[derive(Debug, Deserialize)]
pub struct CommentForm {
    pub body: String,
    /// `QST-002` (`RFC 050` D4): checked means "ask this as a
    /// question", caused only by this explicit action at creation --
    /// never inferred from the body's own text. A checkbox's HTML
    /// convention: absent from the submission when unchecked, so
    /// `#[serde(default)]` is needed the same way `IssueForm::effort`
    /// and `::assignee_id` already need it above.
    #[serde(default)]
    pub is_question: Option<String>,
}

/// `FR-COM-001`: the write route. Access is delegation, not a second
/// rule — `access::writable_project` is the same check the issue's
/// own mutation routes apply, and the issue must belong to the named
/// project (`issues::find`'s own concealment) before the body is even
/// looked at. A refusal re-renders the full detail page with the
/// typed body and an inline message (`§7.4`'s form contract —
/// `AppError::Validation`'s generic error page, which every other
/// form on this page still goes through, cannot carry a long comment
/// back through it) rather than the `create`/`create_sub_issue`
/// model above.
pub async fn create_comment(
    AuthUser(user): AuthUser,
    Requester(rid): Requester,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    Form(form): Form<CommentForm>,
) -> AppResult<impl IntoResponse> {
    let project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let issue = issues::find(&state.db, &issue_id, &project_id).await?;

    let trimmed = form.body.trim();
    // Length is checked against the raw submission, the same bound
    // `IssueForm::description`'s own `#[validate(length(max =
    // 10_000))]` applies to its (also untrimmed) field; emptiness is
    // checked against the trimmed value, so whitespace-only is
    // refused too.
    let refusal = if trimmed.is_empty() {
        Some(t(MessageKey::CommentBodyRequiredMessage))
    } else if form.body.chars().count() > 10_000 {
        Some(t(MessageKey::CommentBodyTooLongMessage))
    } else {
        None
    };

    if let Some(message) = refusal {
        let view = build_issue_detail_view(
            &state,
            user,
            &rid,
            project,
            issue,
            true,
            false,
            None,
            None,
            None,
            None,
            form.body,
            Some(message),
        )
        .await?;
        return Ok((
            axum::http::StatusCode::BAD_REQUEST,
            components::issues::render_issue_detail(view),
        )
            .into_response());
    }

    let comment_id =
        peisear_storage::issue_comments::insert(&state.db, &issue_id, &user.id, trimmed).await?;
    if form.is_question.is_some() {
        // `QST-002`: the row [`insert`] just created is always fresh
        // (`question_state IS NULL`), so this cannot race any other
        // transition -- the only actor who could have touched it yet
        // is this same request.
        peisear_storage::issue_comments::ask(&state.db, &comment_id, &issue_id).await?;
    }

    Ok(Redirect::to(&format!("/projects/{project_id}/issues/{issue_id}")).into_response())
}

/// `QST-002` (`RFC 050` D4): an asked question becomes answered.
/// Scoped to the issue (`access::writable_project`, the same check
/// [`create_comment`]/[`delete_comment`] apply), never to the
/// comment's own author: `D2` — "whoever may modify the issue may
/// close any question on it" — is strictly wider than "the asker
/// alone", so no author comparison is made at all, unlike
/// [`delete_comment`]'s own `WHERE ... AND author_id = ?`.
/// [`peisear_storage::issue_comments::answer`]'s own guard is the
/// only check on which *comment*; this route's only job is which
/// *actor*.
pub async fn answer_comment(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id, comment_id)): Path<(String, String, String)>,
) -> AppResult<Redirect> {
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let _issue = issues::find(&state.db, &issue_id, &project_id).await?;
    peisear_storage::issue_comments::answer(&state.db, &comment_id, &issue_id).await?;
    Ok(Redirect::to(&format!(
        "/projects/{project_id}/issues/{issue_id}"
    )))
}

/// `QST-002` (`RFC 050` D4): an asked question becomes withdrawn.
/// Same shape as [`answer_comment`], the other of the two explicit
/// transitions out of `asked`.
pub async fn withdraw_comment(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id, comment_id)): Path<(String, String, String)>,
) -> AppResult<Redirect> {
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let _issue = issues::find(&state.db, &issue_id, &project_id).await?;
    peisear_storage::issue_comments::withdraw(&state.db, &comment_id, &issue_id).await?;
    Ok(Redirect::to(&format!(
        "/projects/{project_id}/issues/{issue_id}"
    )))
}

/// `COM-003`: the delete interstitial's own `entity_name` -- there is
/// no title to name, so a truncated preview of the comment's own body
/// stands in, per [`MessageKey::ConfirmDeleteHeading`]'s own
/// requirement 5 ("name the entity, not 'this item'").
fn comment_preview(body: &str) -> String {
    const MAX_CHARS: usize = 60;
    let trimmed = body.trim();
    let mut chars = trimmed.chars();
    let head: String = chars.by_ref().take(MAX_CHARS).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

/// `COM-003` (`RFC 034` §4.2, §5.4): the confirmation interstitial,
/// `GET`. Same `CONF-001` shape as [`delete_confirm`] above, but the
/// lookup itself is the authorisation: `issue_comments::find_own`
/// scopes by comment id, issue id and author id in SQL, so a
/// non-author (or the right author on the wrong issue) gets
/// `NotFound` here exactly as [`delete_comment`]'s own `POST` would --
/// this `GET` is no laxer than that `POST`. The write-access check
/// below still applies underneath: reaching this route at all
/// requires what `create_comment` requires.
pub async fn delete_comment_confirm(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id, comment_id)): Path<(String, String, String)>,
) -> AppResult<impl IntoResponse> {
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let _issue = issues::find(&state.db, &issue_id, &project_id).await?;
    let comment =
        peisear_storage::issue_comments::find_own(&state.db, &comment_id, &issue_id, &user.id)
            .await?;
    Ok(components::confirmation::render_delete_confirmation(
        user,
        comment_preview(&comment.body),
        t(MessageKey::ConfirmDeleteCommentNote),
        format!("/projects/{project_id}/issues/{issue_id}/comments/{comment_id}/delete"),
        format!("/projects/{project_id}/issues/{issue_id}"),
        Vec::new(),
        0,
    ))
}

/// `COM-003` (`RFC 034` §4.2, §5.4): removal, `POST`. The author
/// scope is in SQL (`issue_comments::delete`'s own three-key `WHERE`),
/// not compared here -- a non-author's attempt reads as `NotFound`,
/// the same answer a non-existent comment gets (`COM-001`'s own
/// convention). No moderation path, no admin override (`RFC 034`
/// §2.2): the write-access check below only confirms the actor may
/// reach this issue at all, the same check `create_comment` applies
/// -- it does not widen who may delete.
pub async fn delete_comment(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id, comment_id)): Path<(String, String, String)>,
) -> AppResult<Redirect> {
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let _issue = issues::find(&state.db, &issue_id, &project_id).await?;
    peisear_storage::issue_comments::delete(&state.db, &comment_id, &issue_id, &user.id).await?;
    let flash =
        super::percent_encode_query(&Locale::English.render(MessageKey::CommentDeletedFlash));
    Ok(Redirect::to(&format!(
        "/projects/{project_id}/issues/{issue_id}?flash={flash}"
    )))
}

pub async fn update(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    Form(form): Form<IssueForm>,
) -> AppResult<Redirect> {
    form.validate()
        .map_err(|e| AppError::Validation(super::format_validation(&e)))?;

    // Access check.
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;

    // Optimistic lock check (peisear-feature-spec-v2.1 §21.4).
    // We re-read the issue here for two reasons:
    //
    // 1. To get the canonical `updated_at` against which to
    //    compare the form's `client_updated_at`. Reading after
    //    the access check (rather than reusing a value from the
    //    page-render path) ensures we catch even rapid
    //    edit-edit-edit sequences from a single tab.
    //
    // 2. To produce a 404 if the row was deleted between the
    //    page render and the form submit, before we get to the
    //    update query.
    let issue_now = issues::find(&state.db, &issue_id, &project_id).await?;
    let stamp = crate::error::check_optimistic_lock(
        &form.client_updated_at,
        issue_now.updated_at,
        peisear_i18n::EntityKind::Issue,
        &issue_id,
    )?;

    let status = IssueStatus::parse(&form.status)
        .ok_or_else(|| AppError::Validation(t(MessageKey::InvalidStatus)))?;
    let priority = Priority::parse(&form.priority)
        .ok_or_else(|| AppError::Validation(t(MessageKey::InvalidPriority)))?;
    let effort = parse_effort(&form.effort)?;
    let assignee_id = validate_assignee(&state.db, &project_id, &form.assignee_id).await?;
    let planned_start_at = parse_planned_datetime(
        &form.planned_start_at,
        peisear_i18n::Field::PlannedStartDate,
    )?;
    let planned_end_at =
        parse_planned_datetime(&form.planned_end_at, peisear_i18n::Field::PlannedEndDate)?;

    crate::error::lock_outcome(
        issues::update_guarded(
            &state.db,
            &issue_id,
            &project_id,
            &user.id,
            issues::IssueFields {
                title: form.title.trim(),
                description: form.description.trim(),
                status,
                priority,
                effort,
                assignee_id: assignee_id.as_deref(),
                planned_start_at,
                planned_end_at,
            },
            Some(stamp),
        )
        .await?,
        peisear_i18n::EntityKind::Issue,
        &issue_id,
    )?;
    Ok(Redirect::to(&format!(
        "/projects/{project_id}/issues/{issue_id}"
    )))
}

/// `CONF-001`: the confirmation interstitial, `GET`. Same
/// authorisation as [`delete`]'s `POST` — project access via
/// `find_accessible`, nothing narrower (the `POST` doesn't check
/// the actor beyond that either).
pub async fn delete_confirm(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
) -> AppResult<impl IntoResponse> {
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let issue = issues::find(&state.db, &issue_id, &project_id).await?;
    // `QA-006` §3: the delete cascades to sub-issues
    // (`0015_sub_issues.sql`'s `ON DELETE CASCADE`), and the
    // childless-case note doesn't say so. One query, same one the
    // detail page's own Sub-issues section already runs.
    let sub_issue_count = issues::list_sub_issues_of(&state.db, &issue_id)
        .await?
        .len() as i64;
    let consequence = if sub_issue_count > 0 {
        Locale::English.render(MessageKey::ConfirmDeleteIssueCascadeNote { sub_issue_count })
    } else {
        Locale::English.render(MessageKey::ConfirmDeleteCannotBeUndoneNote)
    };
    Ok(components::confirmation::render_delete_confirmation(
        user,
        issue.title,
        consequence,
        format!("/projects/{project_id}/issues/{issue_id}/delete"),
        format!("/projects/{project_id}"),
        vec![(
            "client_updated_at".to_string(),
            issue.updated_at.to_rfc3339(),
        )],
        0,
    ))
}

#[derive(Debug, Deserialize, Default)]
pub struct IssueDeleteForm {
    /// `QA-006` finding 1 — see the identical field on
    /// `handlers::projects::ProjectDeleteForm` for the decision and
    /// its reasoning; it applies here unchanged. For the issue route
    /// specifically, this is what keeps the sub-issue count named in
    /// [`MessageKey::ConfirmDeleteIssueCascadeNote`] trustworthy: a
    /// stale confirmation could delete more (or fewer) sub-issues
    /// than the count the user actually confirmed.
    #[serde(default)]
    pub client_updated_at: String,
}

pub async fn delete(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    Form(form): Form<IssueDeleteForm>,
) -> AppResult<Redirect> {
    // Access check.
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let issue = issues::find(&state.db, &issue_id, &project_id).await?;
    let stamp = crate::error::check_optimistic_lock(
        &form.client_updated_at,
        issue.updated_at,
        peisear_i18n::EntityKind::Issue,
        &issue_id,
    )?;
    crate::error::lock_outcome(
        issues::delete_guarded(&state.db, &issue_id, &project_id, &user.id, Some(stamp)).await?,
        peisear_i18n::EntityKind::Issue,
        &issue_id,
    )?;
    let flash = super::percent_encode_query(&Locale::English.render(MessageKey::IssueDeletedFlash));
    Ok(Redirect::to(&format!(
        "/projects/{project_id}?flash={flash}"
    )))
}

// --- Kanban status-change endpoints: JSON (drag, DEV-001) and
// form (keyboard, DEV-002). Both are thin wrappers around
// `apply_status_change` — the lock check lives in exactly one
// place so the two entry points cannot drift apart, which is the
// defect DEV-001 exists to correct in the first place.

/// Validate the lock, parse the target status, and write it.
/// Shared by the JSON (`change_status`) and form
/// (`change_status_form`) entry points.
async fn apply_status_change(
    state: &AppState,
    user_id: &str,
    project_id: &str,
    issue_id: &str,
    status_str: &str,
    client_updated_at: &str,
) -> AppResult<chrono::DateTime<chrono::Utc>> {
    // Authorisation precedes concurrency.
    let _project = access::writable_project(&state.db, project_id, user_id).await?;

    let issue_now = issues::find(&state.db, issue_id, project_id).await?;
    let stamp = crate::error::check_optimistic_lock(
        client_updated_at,
        issue_now.updated_at,
        peisear_i18n::EntityKind::Issue,
        issue_id,
    )?;

    let status = IssueStatus::parse(status_str)
        .ok_or_else(|| AppError::Validation(t(MessageKey::InvalidStatus)))?;
    let updated_at = crate::error::lock_outcome(
        issues::update_status_guarded(
            &state.db,
            issue_id,
            project_id,
            user_id,
            status,
            Some(stamp),
        )
        .await?,
        peisear_i18n::EntityKind::Issue,
        issue_id,
    )?;
    Ok(updated_at)
}

#[derive(Debug, Deserialize)]
pub struct StatusChange {
    pub status: String,
    /// RFC3339 timestamp captured at page render, rendered into
    /// the card's `data-updated-at` attribute (`components/issues.rs`)
    /// and sent back by `static/board.js` on drop. Validated
    /// against the issue's current `updated_at` per §21.4 via
    /// [`crate::error::check_optimistic_lock`]. `#[serde(default)]`
    /// lets an absent field deserialize to `""` rather than
    /// rejecting the request at the extractor (422); the empty
    /// string is then rejected by the lock check itself (400),
    /// consistent with every other mutation path.
    #[serde(default)]
    pub client_updated_at: String,
}

/// The new lock value, returned on a successful status change so a
/// caller that does not reload the page — `board.js`'s drag path,
/// and `dm.js` (STATUS-002) — can make a second change without
/// its `client_updated_at` going stale. `board.js` predates this
/// field and never reads the body (only `res.status`/`res.ok`), so
/// adding it does not change that surface's behaviour.
#[derive(Debug, Serialize)]
pub struct StatusChangeResponse {
    pub updated_at: String,
}

/// Drag-and-drop entry point (`board.js`), and the fetch-based
/// enhancement (`dm.js`, STATUS-002). JSON body in, JSON body out
/// — `200` with the new lock value on success, so the caller can
/// update in place rather than reloading.
pub async fn change_status(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    Json(body): Json<StatusChange>,
) -> AppResult<Json<StatusChangeResponse>> {
    let updated_at = apply_status_change(
        &state,
        &user.id,
        &project_id,
        &issue_id,
        &body.status,
        &body.client_updated_at,
    )
    .await?;
    Ok(Json(StatusChangeResponse {
        updated_at: updated_at.to_rfc3339(),
    }))
}

#[derive(Debug, Deserialize)]
pub struct StatusChangeForm {
    pub status: String,
    /// Same field, same validation, as [`StatusChange::client_updated_at`]
    /// — see that doc comment. A plain HTML form cannot omit a
    /// field the way a hand-built JSON body can, but a form
    /// stripped of its hidden input (or replayed from a stale
    /// page) still needs to fail the same way, hence the same
    /// `#[serde(default)]` treatment here.
    #[serde(default)]
    pub client_updated_at: String,
}

/// Keyboard-operable entry point (per-card form on the board,
/// DEV-002 / `FR-DM-002`). Plain form POST — no JavaScript
/// involved — so the response is a redirect (Post/Redirect/Get)
/// rather than a bare status code, landing the user back on the
/// board.
pub async fn change_status_form(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    Form(body): Form<StatusChangeForm>,
) -> AppResult<Redirect> {
    apply_status_change(
        &state,
        &user.id,
        &project_id,
        &issue_id,
        &body.status,
        &body.client_updated_at,
    )
    .await?;
    // The board view carries no filter/sort dimensions of its own
    // beyond `view=board` (those belong to the list view — see
    // `ProjectViewQuery`), so preserving "filter and sort context"
    // here (`FR-NAV-005`) means returning to board mode, not losing
    // it to the default view.
    Ok(Redirect::to(&format!("/projects/{project_id}?view=board")))
}

/// `STATUS-001` (RFC 004a step 1): the issue detail page's status
/// segment, no longer inert. Route shape (b) per the handoff's §5 —
/// one form-POST route per surface, mirroring [`change_status_form`]'s
/// board pattern, rather than (a)'s single generalised route: the
/// three surfaces' redirect targets aren't uniformly derivable from
/// `project_id`/`issue_id` alone (the list's needs to carry its
/// filter/sort state forward too, §4/(a) below), so one route per
/// surface is the smaller change here, exactly as (b) is described.
///
/// Reuses [`StatusChangeForm`] as-is: the detail page's redirect
/// target has no filter/sort state to preserve, so it needs nothing
/// [`change_status_form`]'s own form body doesn't already have.
pub async fn change_status_form_detail(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    Form(body): Form<StatusChangeForm>,
) -> AppResult<Redirect> {
    apply_status_change(
        &state,
        &user.id,
        &project_id,
        &issue_id,
        &body.status,
        &body.client_updated_at,
    )
    .await?;
    Ok(Redirect::to(&format!(
        "/projects/{project_id}/issues/{issue_id}"
    )))
}

#[derive(Debug, Deserialize)]
pub struct StatusChangeListForm {
    pub status: String,
    #[serde(default)]
    pub client_updated_at: String,
    /// The three view/filter/sort dimensions the list toolbar form
    /// already sends as plain `GET` query parameters
    /// (`ProjectViewQuery`'s `status`/`assignee`/`sort`) — round-
    /// tripped here as hidden fields so a status change doesn't lose
    /// the row's current filtered view. Named `filter_*` rather than
    /// reusing `status`/`assignee`/`sort` directly: this form already
    /// has a `status` field naming the *target* issue status, and
    /// reusing the name for the filter would collide.
    ///
    /// Not a caller-supplied redirect target (`CONF-001` §3.3's
    /// concern, restated in this handoff's §5): the destination path
    /// is always `/projects/{project_id}`, derived from the route's
    /// own parameter. These three values only ever become query
    /// parameters on that fixed path — the same values a user could
    /// type into the URL bar directly and already can, via the
    /// toolbar form above them on the same page.
    #[serde(default)]
    pub filter_status: Option<String>,
    #[serde(default)]
    pub filter_assignee: Option<String>,
    #[serde(default)]
    pub sort: Option<String>,
}

/// `STATUS-001`: the issue list's per-row status control. See
/// [`change_status_form_detail`] for why this is a second route
/// rather than one generalised route.
pub async fn change_status_form_list(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    Form(body): Form<StatusChangeListForm>,
) -> AppResult<Redirect> {
    apply_status_change(
        &state,
        &user.id,
        &project_id,
        &issue_id,
        &body.status,
        &body.client_updated_at,
    )
    .await?;

    let mut query = format!("/projects/{project_id}?view=list");
    if let Some(s) = body.filter_status.as_deref().filter(|s| !s.is_empty()) {
        query.push_str(&format!("&status={}", super::percent_encode_query(s)));
    }
    if let Some(a) = body.filter_assignee.as_deref().filter(|a| !a.is_empty()) {
        query.push_str(&format!("&assignee={}", super::percent_encode_query(a)));
    }
    if let Some(s) = body.sort.as_deref().filter(|s| !s.is_empty()) {
        query.push_str(&format!("&sort={}", super::percent_encode_query(s)));
    }
    Ok(Redirect::to(&query))
}

// --- Day-view drag-and-drop reschedule (`CAL-003`, RFC 004d D-3): a
// JSON endpoint modelled directly on `/status` (handoff §2b/§3.1),
// since D-4's plan-drag substep had no lock and this one does. The
// lock check is the one shared function every mutation path uses
// (requirement 3); parsing is the same `parse_planned_datetime` the
// edit form uses, not a second parser (§2c/§3.1).

/// Validate the lock, parse both planned timestamps, and write them
/// together. Shared shape with [`apply_status_change`] above, and
/// deliberately the only entry point into [`issues::update_schedule`]
/// so the lock check cannot drift between a JSON caller and some
/// future form caller the way `DEV-001` found it had for status.
///
/// Returns `(updated_at, time_label, announcement)` — **the
/// announcement sentence is rendered here too, in full**, extending
/// §3.6's own principle ("the time label comes from the server...
/// rather than being formatted in JavaScript") to the sentence that
/// wraps it. `calendar.js` cannot enumerate every possible time the
/// way `dm.js`'s `movedTo` table enumerates three statuses, so the
/// alternative would be composing "Rescheduled to " + a raw value in
/// the script — fixed English word order baked into a `.js` file,
/// exactly what this codebase's i18n discipline exists to prevent
/// elsewhere. One `t()` call here keeps sentence construction where
/// `peisear-i18n` owns it.
async fn apply_schedule_change(
    state: &AppState,
    user_id: &str,
    project_id: &str,
    issue_id: &str,
    planned_start_at_str: &str,
    planned_end_at_str: &str,
    client_updated_at: &str,
) -> AppResult<(chrono::DateTime<chrono::Utc>, String, String)> {
    // Authorisation precedes concurrency, same order every other
    // mutation path here uses.
    let _project = access::writable_project(&state.db, project_id, user_id).await?;

    let issue_now = issues::find(&state.db, issue_id, project_id).await?;
    let stamp = crate::error::check_optimistic_lock(
        client_updated_at,
        issue_now.updated_at,
        peisear_i18n::EntityKind::Issue,
        issue_id,
    )?;

    let planned_start_at =
        parse_planned_datetime(planned_start_at_str, peisear_i18n::Field::PlannedStartDate)?;
    let planned_end_at =
        parse_planned_datetime(planned_end_at_str, peisear_i18n::Field::PlannedEndDate)?;

    let updated_at = crate::error::lock_outcome(
        issues::update_schedule_guarded(
            &state.db,
            issue_id,
            project_id,
            planned_start_at,
            planned_end_at,
            Some(stamp),
        )
        .await?,
        peisear_i18n::EntityKind::Issue,
        issue_id,
    )?;

    // §3.6: the label is computed here, once, from the values this
    // handler just validated and wrote — not reformatted a second
    // time in JavaScript from data the client already has reason to
    // distrust mid-drag. Shares the exact function `components::
    // calendar` renders every block's own time text with.
    let time_label = crate::components::calendar::time_label_for(planned_start_at, planned_end_at);
    let announcement = t(MessageKey::CalendarRescheduledAnnouncement {
        time_label: time_label.clone(),
    });

    Ok((updated_at, time_label, announcement))
}

#[derive(Debug, Deserialize)]
pub struct ScheduleChange {
    /// `datetime-local` shape (`YYYY-MM-DDTHH:MM`), same as
    /// [`IssueForm::planned_start_at`] — parsed by the same
    /// [`parse_planned_datetime`], not a second format. Empty string
    /// is never expected in practice (a block being dragged always
    /// has a start), but `#[serde(default)]` keeps a missing/blank
    /// field on the same "fails through validation, not the
    /// extractor" path every other field on this struct already
    /// takes, rather than a bare 422.
    #[serde(default)]
    pub planned_start_at: String,
    /// Same shape; empty means "no end date" (the half-open case,
    /// `CAL-002` must-have 5) and is preserved rather than rejected —
    /// a reschedule shifts whatever the issue already had.
    #[serde(default)]
    pub planned_end_at: String,
    /// RFC3339 timestamp from the dragged block's own
    /// `data-updated-at` (`components/calendar.rs`). Same
    /// `#[serde(default)]` treatment as [`StatusChange::client_updated_at`]
    /// — see that field's doc comment.
    #[serde(default)]
    pub client_updated_at: String,
}

/// The new lock value, the server-formatted time label, and the
/// full success announcement — all returned so `calendar.js` never
/// formats a timestamp or composes a sentence itself (§3.1/§3.6).
#[derive(Debug, Serialize)]
pub struct ScheduleChangeResponse {
    pub updated_at: String,
    pub time_label: String,
    pub announcement: String,
}

/// `POST /projects/{project_id}/issues/{issue_id}/schedule` —
/// `calendar.js`'s drag-and-drop entry point. `CAL-004` gives this a
/// form sibling after all — [`change_schedule_move`], on the issue
/// page rather than the day view itself (RFC 015 §0): the day view
/// still has no plain control of its own to fall back to, but the
/// keyboard equivalent `FR-DM-002`'s clause asks for doesn't have to
/// live on the same screen as the pointer affordance, only one
/// activation from it.
pub async fn change_schedule(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    Json(body): Json<ScheduleChange>,
) -> AppResult<Json<ScheduleChangeResponse>> {
    let (updated_at, time_label, announcement) = apply_schedule_change(
        &state,
        &user.id,
        &project_id,
        &issue_id,
        &body.planned_start_at,
        &body.planned_end_at,
        &body.client_updated_at,
    )
    .await?;
    Ok(Json(ScheduleChangeResponse {
        updated_at: updated_at.to_rfc3339(),
        time_label,
        announcement,
    }))
}

#[derive(Debug, Deserialize)]
pub struct ScheduleMoveForm {
    /// `YYYY-MM-DD`, one of the `<select>` options the issue page
    /// rendered — a day, never a timestamp (RFC 015 §5's clause:
    /// nothing for a keyboard user to reconstruct). The server below
    /// computes both new timestamps from it and the issue's current
    /// ones.
    pub target_date: String,
    /// Same field, same validation, as [`StatusChangeForm::client_updated_at`]
    /// — see that doc comment.
    #[serde(default)]
    pub client_updated_at: String,
    /// `FR-NAV-005`: the calendar state to return to, echoed back
    /// from the hidden fields the issue page rendered from its own
    /// query parameters (`handlers::issues::DetailQuery`). Typed
    /// fields, not a caller-supplied URL — `change_status_form_list`'s
    /// own pattern, restated for the calendar's two surfaces instead
    /// of the list's filter/sort state.
    #[serde(default)]
    pub from_view: Option<String>,
    #[serde(default)]
    pub from_date: Option<String>,
    #[serde(default)]
    pub from_surface: Option<String>,
}

/// `POST /projects/{project_id}/issues/{issue_id}/schedule/move` —
/// the keyboard-operable move control `CAL-004` adds to the issue
/// page. Computes the target day's timestamps server-side (the whole
/// point: nothing for the client to reconstruct) and calls
/// `apply_schedule_change`, the exact function the day view's own
/// drag already shares its lock and parsing with — so a Move
/// produces the identical stored row a drag of the same intent would
/// (`FR-DM-002`'s clause, the acceptance this handoff is for).
pub async fn change_schedule_move(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((project_id, issue_id)): Path<(String, String)>,
    Form(body): Form<ScheduleMoveForm>,
) -> AppResult<Redirect> {
    // Authorisation precedes reading anything about the issue — the
    // same order `apply_status_change`/`apply_schedule_change` use,
    // and the reason it has to happen here too rather than only
    // inside `apply_schedule_change` below: that call happens after
    // this handler has already read `issue_now` for the current
    // start/end to compute the target from.
    let _project = access::writable_project(&state.db, &project_id, &user.id).await?;
    let issue_now = issues::find(&state.db, &issue_id, &project_id).await?;
    let current_start = issue_now
        .planned_start_at
        .ok_or_else(|| AppError::Validation(t(MessageKey::IssueHasNoScheduledStartMessage)))?;

    let target =
        chrono::NaiveDate::parse_from_str(&body.target_date, "%Y-%m-%d").map_err(|_| {
            AppError::Validation(t(MessageKey::FieldMustBeDateFormat {
                field: peisear_i18n::Field::MoveTargetDate,
            }))
        })?;
    // Whole-day delta, applied to both ends identically — this is
    // the duration-preservation the clause asks for, not a side
    // effect of it: a pair of absolute `datetime-local` fields (the
    // edit form) cannot carry "preserve the length", because setting
    // two absolute values has no length to preserve from
    // (`FR-DM-002-measurement-review.md` §5's ruling). A day delta
    // can, because it is the same delta applied to both ends.
    //
    // A `None` end shifts to `None` — `Option::map` is a no-op on
    // `None` by construction, which is this handoff's answer to
    // §2.2's edge case: there is nothing to reconstruct for an issue
    // whose block has no visible end, because nothing about the end
    // changes at all.
    let delta_days = target
        .signed_duration_since(current_start.date_naive())
        .num_days();
    let new_start = current_start + chrono::Duration::days(delta_days);
    let new_end = issue_now
        .planned_end_at
        .map(|e| e + chrono::Duration::days(delta_days));

    apply_schedule_change(
        &state,
        &user.id,
        &project_id,
        &issue_id,
        &new_start.format("%Y-%m-%dT%H:%M").to_string(),
        &new_end
            .map(|e| e.format("%Y-%m-%dT%H:%M").to_string())
            .unwrap_or_default(),
        &body.client_updated_at,
    )
    .await?;

    // `FR-NAV-005`: rebuilt server-side from typed fields, never a
    // caller-supplied URL (`CONF-001` §3.3's concern, restated in
    // `CAL-004` §2.4). The redirect target itself is unchanged by
    // `CAL-006` — returning the user where they came from is correct;
    // what was missing is the message, added below.
    let view = crate::handlers::calendar::parse_view(body.from_view.as_deref());
    let anchor = crate::handlers::calendar::parse_anchor(body.from_date.as_deref());
    let base = if body.from_surface.as_deref() == Some("project") {
        format!("/projects/{project_id}/calendar")
    } else {
        "/today/calendar".to_string()
    };
    // `CAL-006`: a day view's own window is one day, so a successful
    // Move can take its subject out of the page the user lands back
    // on entirely — without this, that reads as a deletion. One-shot,
    // the same treatment `ProjectViewQuery::merge_with_saved` already
    // documents for `flash`: never inherited, never carried forward by
    // `render_nav`'s own prev/next/view links. Names the day the issue
    // moved to, not that the length was kept — the user asked for a
    // move, and the length not changing is the control's own promise,
    // not news.
    let flash =
        super::percent_encode_query(&Locale::English.render(MessageKey::CalendarMovedToFlash {
            date_label: new_start.format("%A, %B %-d").to_string(),
        }));
    Ok(Redirect::to(&format!(
        "{base}?view={}&date={}&flash={flash}",
        view.as_str(),
        anchor.format("%Y-%m-%d")
    )))
}
