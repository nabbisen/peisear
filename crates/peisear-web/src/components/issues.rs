//! Project detail (board + list view) and issue CRUD pages.

use axum::response::Html;
use leptos::prelude::*;

use super::{Column, layout::AppShell};
use crate::error::AppError;
use peisear_core::{
    AssigneeOption, CurrentUser, DisplayHealthState, Issue, IssueStatus, Priority, Project,
    UserLoad,
    project_health::{
        HealthScore, Indicator, IndicatorKind, ProjectHealthRaw, ProjectHealthReport,
    },
};
use peisear_i18n::{Field, IssueStatusLabel, Locale, MessageKey, NavSection, TrendDirectionLabel};

use super::{grow, grow_summary, grow_text, t};

/// Project-detail page: header + board/list view toggle.
#[component]
pub fn ProjectDetailPage(
    user: CurrentUser,
    project: Project,
    columns: Vec<Column>,
    view_mode: String,
    all_issues: Vec<Issue>,
    assignees: Vec<AssigneeOption>,
    workload: Vec<UserLoad>,
    health: ProjectHealthReport,
    flash: Option<String>,
    /// Currently-applied status filter, e.g. "open" /
    /// "in_progress" / "done". Empty string = no filter.
    active_status: String,
    /// Currently-applied assignee filter: a user id, the literal
    /// string "unassigned", or empty for no filter.
    active_assignee: String,
    /// Currently-applied sort key: "priority" / "created" /
    /// "updated". Empty string = storage-default order.
    active_sort: String,
    unread_count: i64,
    /// `PERM-002` (`RFC 035` §3): whether this actor may write this
    /// project's content. Gates the "New issue" link here, and the
    /// board/list status forms one level down.
    can_write: bool,
) -> impl IntoView {
    let title = t(MessageKey::ProjectDetailPageTitle {
        project_name: project.name.clone(),
    });
    let is_board = view_mode == "board";

    let board_link = format!("/projects/{}?view=board", project.id);
    let list_link = format!("/projects/{}?view=list", project.id);
    // Project edit: `components/issues.rs:49`'s own known gap
    // (series `078` README) — left exactly as-is, not this unit's.
    let edit_link = format!("/projects/{}/edit", project.id);
    let new_issue_link = format!("/projects/{}/issues/new", project.id);
    let calendar_link = format!("/projects/{}/calendar", project.id);
    let project_id = project.id.clone();
    let project_id_for_board = project.id.clone();
    let project_id_for_list = project.id.clone();
    let project_id_for_health = project.id.clone();

    // `SWP-001` (`068`): no `btn-active`. `.btn-primary.btn-active`
    // darkens the background toward black (`color-mix(... 90%, #000)`),
    // and `--pc` (primary-content) in the pinned theme is itself a
    // near-black oklch value -- the combination measured **3.87:1** in
    // a rendered sweep, below WCAG 1.4.3's 4.5:1. Plain `btn-primary`
    // (no `-active`) is the tier this same file already uses to mark a
    // selected segment without it (the status toggle below, and on
    // the issue-detail page) -- reused here rather than inventing a
    // colour, the `EDG-001`/`EDG-002` precedent.
    let board_classes = grow(if is_board {
        "join-item btn btn-sm btn-primary"
    } else {
        "join-item btn btn-sm btn-ghost"
    });
    let list_classes = grow(if is_board {
        "join-item btn btn-sm btn-ghost"
    } else {
        "join-item btn btn-sm btn-primary"
    });

    let desc_node = if project.description.is_empty() {
        ().into_any()
    } else {
        view! {
            <p class="text-sm text-base-content/70 max-w-3xl">{project.description.clone()}</p>
        }
        .into_any()
    };

    let name_for_breadcrumb = project.name.clone();
    let name_for_header = project.name.clone();

    let breadcrumb = super::breadcrumb::render_breadcrumb(vec![
        super::breadcrumb::BreadcrumbItem::link(t(MessageKey::ProjectsSectionName), "/projects"),
        super::breadcrumb::BreadcrumbItem::current(name_for_breadcrumb),
    ]);
    let back_link = super::breadcrumb::render_back_link(NavSection::Projects, "/projects");

    view! {
        <AppShell title=title user=user flash=flash unread_count=unread_count>
            {breadcrumb}
            {back_link}
            <div class="flex flex-wrap items-start justify-between gap-3 mb-4">
                <div class="min-w-0">
                    <h1 class="text-2xl font-semibold tracking-tight truncate">{name_for_header}</h1>
                    {desc_node}
                </div>

                <div class="flex flex-wrap items-center gap-2">
                    <div class="join">
                        <a href=board_link class=board_classes>{t(MessageKey::ViewToggleBoard)}</a>
                        <a href=list_link class=list_classes>{t(MessageKey::ViewToggleList)}</a>
                    </div>
                    <a href=calendar_link class=grow("btn btn-ghost btn-sm")>
                        {t(MessageKey::CalendarBreadcrumbWord)}
                    </a>
                    <a href=edit_link class=grow("btn btn-ghost btn-sm")>{t(MessageKey::EditWord)}</a>
                    // `PERM-002`: a refused actor sees no link into a
                    // form the route would refuse to accept.
                    {can_write.then(|| view! {
                        <a href=new_issue_link class=grow("btn btn-primary btn-sm")>{t(MessageKey::NewIssueLabel)}</a>
                    })}
                </div>
            </div>

            <HealthStrip health=health project_id=project_id_for_health/>

            <WorkloadStrip workload=workload/>

            // `QA-011` §2 (`NFR-A11Y-008`, RFC 005 §5): two regions, not
            // one — a single `role="status"` region previously carried
            // both a success announcement ("Moved to Done.") and a
            // conflict/unavailable one ("Another member changed this
            // issue first."), and those two want opposite politeness.
            // `board.js` (board mode) and `dm.js` (list mode,
            // `STATUS-002`) both read both ids, whichever script is
            // actually loaded on this page; each already distinguishes
            // success from conflict/unavailable at every call site, so
            // this only changes which element a given `announce*` call
            // targets. Both empty (and hidden) until a script writes to
            // them.
            //
            // Polite — a successful status change; does not interrupt.
            <div id="status-announcements" role="status" class="text-sm text-base-content/70 mb-2 empty:hidden"></div>
            // Assertive — conflict (409) or unavailable (any other
            // failure, including no lock value to submit at all): the
            // user's action did not take effect and the page state may
            // have changed under them, so this interrupts.
            <div id="status-announcements-assertive" role="alert" class="text-sm text-base-content/70 mb-2 empty:hidden"></div>

            {if is_board {
                view! { <BoardView project_id=project_id_for_board columns=columns assignees=assignees.clone() can_write=can_write/> }.into_any()
            } else {
                view! {
                    <ListView
                        project_id=project_id_for_list
                        issues=all_issues
                        assignees=assignees.clone()
                        active_status=active_status
                        active_assignee=active_assignee
                        active_sort=active_sort
                        can_write=can_write
                    />
                }.into_any()
            }}

            // DnD script is loaded only in board mode. `data-project-id`
            // on the board div is how the JS picks up which project it
            // belongs to, avoiding string-interpolated inline JS. The
            // copy island (`BOARD-001`) is read by `board.js` at load,
            // same as `dm.js` reads its own.
            {is_board.then(|| view! {
                <div id="board-root" data-project-id=project_id.clone() class="hidden"></div>
                {render_board_copy_assets()}
                <script src="/static/board.js" defer=true></script>
            })}

            // `dm.js` enhances the list's per-row status forms
            // (`STATUS-002`); it has nothing to enhance in board
            // mode, where status changes go through the drag path
            // above instead.
            {(!is_board).then(render_status_enhancement_assets)}
        </AppShell>
    }
}

/// `VIEW-001`: precedence order for the project screen's collapsed
/// health headline, proposed here for the architect to accept or
/// reorder when the round closes (series `060` README, "the decision
/// this round implements"). Ranked by how directly a reader can act
/// on it *today* — never by weight or severity, which would make the
/// composite a sort key in disguise (`FR-HLT-008`):
///
/// 1. `WipCompliance` — someone is over their limit right now. The
///    project-level analogue of `/today`'s own burnout escalation
///    (`FR-PER-006`): it names a person's current load, not a shape
///    of the backlog.
/// 2. `Staleness` — the oldest in-flight issue's age points at one
///    specific item a reader can open and act on immediately.
/// 3. `LongStale` — the same shape as `Staleness`, widened from one
///    issue to a share of the backlog: still a concrete cleanup
///    target, one step more diffuse.
/// 4. `BusFactor` — a concentration risk. Real, but structural: a
///    reader cannot resolve it by clicking one issue today.
/// 5. `Throughput` — a lifetime ratio over the whole project; a
///    trend worth noticing, not a today-action.
/// 6. `Activity` — lowest precedence: a quiet window is not on its
///    own a problem (a project can simply be between sprints), so
///    it is the signal least worth leading with.
const HEALTH_HEADLINE_PRECEDENCE: [IndicatorKind; 6] = [
    IndicatorKind::WipCompliance,
    IndicatorKind::Staleness,
    IndicatorKind::LongStale,
    IndicatorKind::BusFactor,
    IndicatorKind::Throughput,
    IndicatorKind::Activity,
];

/// `VIEW-001`: the project screen's collapsed health headline — one
/// line, a sentence, never a score (`FR-HLT-008`). Walks
/// [`HEALTH_HEADLINE_PRECEDENCE`] and returns the first indicator's
/// own [`Indicator::human_explanation`] — `FR-HLT-005`'s
/// plain-language sentence, which already exists per indicator; this
/// round's only addition is choosing one — or the single neutral
/// line when nothing applies, which is `FR-PER-006`'s "no
/// manufactured callout in a healthy state" transposed to this
/// screen.
fn compute_health_headline(indicators: &[Indicator], raw: &ProjectHealthRaw) -> MessageKey {
    for kind in HEALTH_HEADLINE_PRECEDENCE {
        if let Some(explanation) = indicators
            .iter()
            .find(|i| i.kind == kind)
            .and_then(|i| i.human_explanation(raw))
        {
            return explanation;
        }
    }
    MessageKey::HealthSummaryHealthy
}

/// Project-level health indicators. Three stats — Throughput,
/// Staleness, Activity — each rendered as a labelled chip with a
/// Project-level health summary. Per the V2.1 brief §1.1 and
/// the user's UI/UX guidance:
///
/// - Composite 0–100 score is the headline.
/// - One natural-language sentence summarises which indicator(s)
///   are pulling the score down.
/// - Per-indicator breakdown is collapsed by default into a
///   `<details>` so the standard board view stays uncluttered
///   ("Minimal by Default", §0.3).
/// - Indicator chips reuse the `Indicator` shape; adding a new
///   metric only requires a new entry in
///   `peisear_core::project_health::ALL_INDICATORS` — UI here
///   does not change.
///
/// Empty projects (no issues yet) skip the section entirely
/// rather than show "Insufficient" chips that explain nothing.
///
/// **`VIEW-001`**: the whole section — heading, summary sentence,
/// `Indicators` disclosure, chips — is now itself wrapped in one
/// outer `<details>`, collapsed by default. Its `<summary>` is
/// [`compute_health_headline`]'s own sentence, which doubles as the
/// disclosure control's word (`058`'s own lesson: never a glyph
/// alone). Expanding it reveals exactly the block that shipped
/// before this round, unchanged. No persistence (series README):
/// the collapsed state does not survive a reload, so a reader who
/// expanded it once and forgot does not have the defect silently
/// restored on their next visit.
#[component]
fn HealthStrip(health: ProjectHealthReport, project_id: String) -> impl IntoView {
    if health.raw.total_issues == 0 {
        // `TYPE-003` (`§10.60`): kept as information -- considered for
        // removal and rejected, since nothing else on this page says
        // why the health panel is blank. Raised to `text-sm`; measured
        // cost: a genuinely new wrapped line at 390 (this message is
        // long enough to cross that threshold, unlike the board's own
        // "Drop issues here" and the sub-issues empty message below,
        // which keep their existing line counts) -- accepted rather
        // than hidden, in an empty state most readers see rarely.
        return view! {
            <section class="mb-3">
                <div class="text-sm text-base-content/70 italic">
                    {t(MessageKey::HealthEmptyMessage)}
                </div>
            </section>
        }
        .into_any();
    }

    // `VIEW-001`: computed before `health.indicators` is consumed
    // below — the one line a reader sees collapsed. Reads `raw` and
    // borrows `indicators`, so it must run before the `into_iter()`
    // a few lines down.
    let headline = t(compute_health_headline(&health.indicators, &health.raw));

    // §17.1 / FR-HLT-008: no headline score, no 0-100 figure
    // anywhere in health presentation. The composite keeps its
    // state badge, trend chip, and summary sentence — it just
    // renders as one more chip alongside the individual
    // indicators (composite_row below) instead of a separate,
    // more prominent box carrying a number.
    let summary = Locale::English.render(health.score.summary.clone());

    // Phase B PR3 (B-2): explainability — collect human-language
    // sentences describing each indicator that's not at Good.
    // The list is computed before consuming `health.indicators`
    // for the chip row below. `human_explanation` takes `raw`
    // (I18N-002) so its typed parameters come from the same raw
    // numbers `format_value` uses, not a pre-formatted string.
    //
    // `HLT-001` (RFC 008 §1): each explanation row also carries a
    // basis link when `raw.basis_for(kind)` names a non-empty set —
    // "the link belongs to the claim", so it only appears where
    // there's a claim (a Watch/Concern explanation) to substantiate.
    // `WipCompliance` returns `None` from `basis_for` structurally
    // (RFC 008 §2.3) and so never reaches this branch with a link —
    // this is `HLT-001` §3's guarded invariant.
    let explanation_pairs: Vec<(peisear_core::project_health::IndicatorKind, String)> = health
        .indicators
        .iter()
        .filter_map(|i| {
            i.human_explanation(&health.raw)
                .map(|key| (i.kind, Locale::English.render(key)))
        })
        .collect();
    let has_explanations = !explanation_pairs.is_empty();
    let explanation_rows = explanation_pairs
        .into_iter()
        .map(|(kind, text)| render_explanation_row(kind, text, &health.raw, &project_id))
        .collect_view();

    let composite_chip = composite_row(&health.score);
    let indicator_rows = health
        .indicators
        .into_iter()
        .map(indicator_row)
        .collect_view();

    view! {
        <section class="mb-4" aria-label=t(MessageKey::ProjectHealthSectionLabel)>
            // `VIEW-001`: the single collapsed line. The summary's own
            // text *is* the disclosure control's word — no separate
            // glyph-only toggle (`058`'s lesson) — and it is exactly
            // the plain-language sentence `compute_health_headline`
            // chose, never a score.
            <details class="text-sm">
                // `MARK-002`: `grow_summary(...)`, the only helper a
                // `<summary>` may take -- it appends only `TOUCH_TARGET`
                // and never a display class, so the native `::marker`
                // (which needs `display: list-item`, the UA default for
                // a `<summary>`) survives. `py-3` (12px) above and below
                // `text-sm`'s own 20px line-height reaches 44px via
                // padding, not a flex box, so the target is not
                // weakened to restore the affordance.
                <summary class=grow_summary("cursor-pointer text-base-content/80 hover:text-base-content py-3")>
                    {headline}
                </summary>
                // `TYPE-003` (`§10.60`): raised from `text-xs` --
                // measured cost zero. Every text-bearing descendant
                // (the `<h3>` just below, the `<p>` summary, the nested
                // `<details>`) already sets its own explicit size, so
                // nothing here actually inherits this container's
                // ambient value -- confirmed by checking each one, not
                // assumed. Raised anyway, for the same reason a vestigial
                // class is worth tidying: it keeps the wrapper's own
                // intent legible to the next reader.
                <div class="mt-2 text-sm">
                    <div class="flex items-center gap-2 mb-1">
                        // `TYPE-003`: raised from `text-xs`, +4px at
                        // both 390 and 1280, no wrap -- a plain,
                        // single-word heading.
                        <h3 class="text-sm uppercase tracking-wide text-base-content/70">
                            {t(MessageKey::HealthHeading)}
                        </h3>
                    </div>

                    <p class="text-sm text-base-content/70 mb-2">{summary}</p>

                    // `TYPE-003` (`§10.60`): raised from `text-xs` to
                    // `text-sm`. Unlike the vestigial wrapper above,
                    // this one has real ambient dependents (the
                    // explanation list below, and every chip and
                    // bare-summary nested inside it that sets no size
                    // of its own) -- measured cost +39.75px at 390 and
                    // +10.5px at 1280 with a real non-Good indicator's
                    // explanation sentence rendering through it. The
                    // chip row just below (composite + six indicators)
                    // keeps its own row count unchanged at both widths
                    // -- a pre-existing one-chip-per-row density this
                    // round neither causes nor fixes.
                    <details class="text-sm">
                        // `MARK-002`: `grow_summary(...)`, same
                        // reasoning as the outer summary above, measured
                        // separately because this one sits in a
                        // `text-sm` (20px line-height) context, not
                        // `text-xs` -- `py-3` (24px) would total only
                        // 44px here, exactly on the floor rather than
                        // clear of it; `py-4` (32px) reaches 52px, re-derived
                        // from `static/tailwind.css`'s own
                        // `.text-sm{line-height:1.25rem}` rather than
                        // carried over from this container's own prior
                        // `text-xs` sum (`py-4` = 32px + 16px = 48px).
                        // `touch_target_scan` and `disclosure-marker-gate.mjs`
                        // both re-run.
                        <summary class=grow_summary("cursor-pointer text-base-content/70 hover:text-base-content py-4")>
                            {t(MessageKey::IndicatorsSummaryLabel)}
                        </summary>
                        // Phase B PR3 (B-2): human-language
                        // explanation list. Each non-Good indicator
                        // contributes a sentence describing what's
                        // happening, in the user's own terms ("3 issues
                        // haven't moved in over two weeks") rather than
                        // the score's terms ("long_stale_ratio = 0.3").
                        // Per decision B-E5, readability beats
                        // calculation transparency.
                        //
                        // The list comes before the chip row so the
                        // user reads the story first, then can
                        // double-check against the numbers if they
                        // want.
                        {has_explanations.then(|| view! {
                            <ul class="mt-2 ml-4 list-disc text-base-content/80 leading-relaxed space-y-1">
                                {explanation_rows}
                            </ul>
                        })}
                        // The composite sits first but at the same visual
                        // weight as the six individual indicators —
                        // FR-HLT-008 requires "alongside", not "above".
                        <div class="mt-2 flex flex-wrap items-center gap-3">
                            {composite_chip}
                            {indicator_rows}
                        </div>
                    </details>
                </div>
            </details>
        </section>
    }
    .into_any()
}

/// One explanation `<li>`, with a basis link when `raw.basis_for`
/// names a non-empty set (`HLT-001` §2, RFC 008 §1). The link goes
/// on the explanation row, not the chip — the sentence is the
/// claim, the link belongs to the claim.
///
/// `WipCompliance` reaches this function like every other indicator
/// (it has an explanation sentence) but `raw.basis_for` returns
/// `None` for it structurally, so the `.then()` below never
/// executes for it — no special-casing here, the guard lives in
/// `ProjectHealthRaw::basis_for` itself (`HLT-001` §2.3).
fn render_explanation_row(
    kind: peisear_core::project_health::IndicatorKind,
    text: String,
    raw: &peisear_core::project_health::ProjectHealthRaw,
    project_id: &str,
) -> impl IntoView {
    let has_basis = raw.basis_for(kind).is_some_and(|ids| !ids.is_empty());
    let basis_href = format!("/projects/{project_id}/health/{}/basis", kind.slug());
    let basis_aria = t(MessageKey::IndicatorBasisLinkAriaLabel {
        label: kind.to_i18n_label(),
    });
    let basis_text = t(MessageKey::IndicatorBasisLinkText);
    view! {
        <li>
            {text}
            {has_basis.then(|| view! {
                " "
                // `FIV-006` round 2 §10: `link-hover` underlines only
                // on hover, so at rest this read as an unmarked
                // continuation of the sentence it follows -- unlike
                // the `<details>` chips beside it, which carry a
                // native disclosure triangle at rest. `link` gives it
                // the same always-visible affordance `auth.rs`'s
                // "Create one"/"Sign in" links and
                // `notifications.rs`'s settings link already use;
                // this is the one call site that needed it, not a
                // sweep of the other nine `link-hover` uses, whose
                // own position (a project name, a team name, a
                // search result) already reads as a link without it.
                //
                // `CLR-002`: `link-primary` dropped. `.link` itself
                // underlines at rest (confirmed in the pinned sheet),
                // which is what this comment's own "always-visible
                // affordance" actually rests on, not the colour --
                // WCAG F73's 3:1-against-surrounding-text route
                // already passed here (`#4d6eff` vs `base-content`
                // `#181a2a`: 4.09:1), so the colour was never the
                // affordance; it just failed its own 4.5:1 floor
                // against the background. This anchor has no colour
                // of its own, so at rest it inherits the enclosing
                // `<ul>`'s own `text-base-content/80` (`issues.rs`,
                // the explanation list, not this file's own `text-xs`
                // sites) -- and that list sits directly on this page's
                // body (`HealthStrip` has no card of its own), so the
                // background is `base-200`, not `base-100`: measured
                // **3.42:1 -> 7.87:1** (`base-content/80` on
                // `base-200`, confirmed by render, not the series'
                // own `base-100` headline figure).
                <a href=basis_href class=grow("link inline-flex items-center") aria-label=basis_aria>
                    {basis_text}
                </a>
            })}
        </li>
    }
}

/// Render the trend indicator next to the score. `Unavailable`
/// returns nothing — no past data, nothing to compare. Otherwise
/// renders an arrow + signed delta with `aria-label` for screen
/// readers.
///
/// We do not colour-code the trend itself: improvement and
/// decline are inherently neutral facts, and the score state
/// (Good / Watch / Concern) already conveys the absolute
/// health. Adding a colour to the trend would push toward
/// performance-evaluation territory, which V2.1 §0.2 declines
/// to encourage.
fn render_trend_chip(trend: peisear_core::project_health::Trend) -> impl IntoView {
    use peisear_core::project_health::Trend;
    let (glyph, label, aria) = match trend {
        Trend::Unavailable => return view! { <span class="hidden"></span> }.into_any(),
        Trend::Flat => (
            "→",
            t(MessageKey::TrendLabelFlat),
            t(MessageKey::TrendAriaFlat),
        ),
        Trend::Up { delta } => (
            "↑",
            t(MessageKey::TrendLabel {
                direction: TrendDirectionLabel::Up,
                delta,
            }),
            t(MessageKey::TrendAriaLabel {
                direction: TrendDirectionLabel::Up,
                delta,
            }),
        ),
        Trend::Down { delta } => (
            "↓",
            t(MessageKey::TrendLabel {
                direction: TrendDirectionLabel::Down,
                delta,
            }),
            t(MessageKey::TrendAriaLabel {
                direction: TrendDirectionLabel::Down,
                delta,
            }),
        ),
    };
    // `TYPE-003` (`§10.60`): raised to `text-sm`. Not reached by this
    // round's own fixture (`Trend::Unavailable` hides this chip
    // entirely without a historical health snapshot) -- measured by
    // structural analogy instead: a plain single-word-scale inline
    // span, the same shape as `:544`'s composite label just below,
    // which *was* measured (+4px, both widths, no wrap).
    view! {
        <span class="text-sm text-base-content/70 ml-1"
              role="group"
              aria-label=aria.clone()
              title=aria>
            <span aria-hidden="true">{glyph}</span>
            " " {label}
        </span>
    }
    .into_any()
}

/// Render the composite score as one more chip, at the same visual
/// weight as [`indicator_row`]'s output — `FR-HLT-008` requires it
/// sit alongside the individual indicators, not above them as a
/// headline, and carry no 0–100 figure. It keeps its state badge
/// (clamped to the `Watch` ceiling) and its trend chip.
fn composite_row(score: &HealthScore) -> impl IntoView {
    let state = DisplayHealthState::from(score.state);
    let badge_class = format!("badge badge-sm {}", state.badge_class());
    let glyph = state.glyph();
    let aria_label = t(MessageKey::CompositeAriaLabel {
        state: state.to_i18n_label(),
    });
    let trend_chip = render_trend_chip(score.trend);
    view! {
        <div class="flex items-center gap-2 px-2 py-1 rounded border border-base-300 bg-base-100"
             role="group"
             aria-label=aria_label.clone()
             title=aria_label>
            // `TYPE-003`: raised to `text-sm`, measured cost +4px at
            // both 390 and 1280, no wrap.
            <span class="text-sm text-base-content/70">{t(MessageKey::CompositeLabel)}</span>
            <span class=badge_class>
                <span aria-hidden="true">{glyph}</span>
            </span>
            {trend_chip}
        </div>
    }
}

/// `HLT-001` §4 (RFC 008 §4): each indicator's classification
/// thresholds, read from `peisear-core`'s named `classify_*`
/// constants rather than retyped — the same constants
/// `classify_throughput`/`classify_staleness`/etc. compare against,
/// so a threshold changed in one place is never stale in the other.
fn calculation_text(kind: peisear_core::project_health::IndicatorKind) -> MessageKey {
    use peisear_core::project_health as ph;
    use peisear_core::project_health::IndicatorKind;
    match kind {
        IndicatorKind::Throughput => MessageKey::IndicatorCalculationThroughput {
            good_pct: ph::THROUGHPUT_GOOD_PCT,
            watch_pct: ph::THROUGHPUT_WATCH_PCT,
        },
        IndicatorKind::Staleness => MessageKey::IndicatorCalculationStaleness {
            watch_days: ph::STALENESS_WATCH_DAYS,
            concern_days: ph::STALENESS_CONCERN_DAYS,
        },
        IndicatorKind::Activity => MessageKey::IndicatorCalculationActivity {
            good_count: ph::ACTIVITY_GOOD_COUNT,
            watch_count: ph::ACTIVITY_WATCH_COUNT,
            window_days: ph::ACTIVITY_WINDOW_DAYS,
        },
        IndicatorKind::BusFactor => MessageKey::IndicatorCalculationBusFactor {
            watch_pct: ph::BUS_FACTOR_WATCH_PCT,
            concern_pct: ph::BUS_FACTOR_CONCERN_PCT,
        },
        IndicatorKind::LongStale => MessageKey::IndicatorCalculationLongStale {
            watch_pct: ph::LONG_STALE_WATCH_PCT,
            concern_pct: ph::LONG_STALE_CONCERN_PCT,
            window_days: ph::LONG_STALE_THRESHOLD_DAYS,
        },
        IndicatorKind::WipCompliance => MessageKey::IndicatorCalculationWipCompliance {
            watch_pct: ph::WIP_COMPLIANCE_WATCH_PCT,
            concern_pct: ph::WIP_COMPLIANCE_CONCERN_PCT,
        },
    }
}

/// Render one indicator chip (label + value + state badge with
/// glyph), plus a collapsed calculation disclosure (`HLT-001` §4).
/// The glyph + aria-label combination satisfies the "color-only"
/// anti-pattern check.
fn indicator_row(ind: Indicator) -> impl IntoView {
    let state = DisplayHealthState::from(ind.state);
    let badge_class = format!("badge badge-sm {}", state.badge_class());
    let glyph = state.glyph();
    // I18N-004: the indicator's name no longer lives on `Indicator`
    // itself (`IndicatorKind::label()` removed) — rendered here via
    // the same MessageKey `summarize`'s sentences use.
    let label_text = Locale::English.render(MessageKey::IndicatorName {
        label: ind.kind.to_i18n_label(),
    });
    let value_text = Locale::English.render(ind.value_display.clone());
    let aria_label = t(MessageKey::IndicatorAriaLabel {
        label: ind.kind.to_i18n_label(),
        value: Box::new(ind.value_display),
        state: state.to_i18n_label(),
    });
    // `HLT-001` §4: thresholds only, not current inputs — the
    // inputs are already on the page as the explanation sentence's
    // own numbers (RFC 008's acceptance note).
    let calculation_summary = t(MessageKey::IndicatorCalculationSummaryLabel);
    let calculation_text_rendered = t(calculation_text(ind.kind));
    view! {
        <div class="flex items-center gap-2 px-2 py-1 rounded border border-base-300 bg-base-100"
             role="group"
             aria-label=aria_label.clone()
             title=aria_label>
            // `TYPE-003`: raised to `text-sm`, same measured cost as
            // `composite_row`'s own label just above.
            <span class="text-sm text-base-content/70">{label_text}</span>
            <span class=badge_class>
                <span class="mr-1" aria-hidden="true">{glyph}</span>
                {value_text}
            </span>
            // `TYPE-003` (`§10.60`): the container raised to `text-sm`
            // -- safe per that handoff's own §3: the `<summary>` just
            // below is `touch_target_scan`'s one named escalation
            // exclusion (`is_named_escalation_exclusion`) and
            // `alignment_scan`'s one hardcoded anchor
            // (`NAMED_ESCALATION_EXCLUSION_TAG`), matched on its own
            // *literal* opening tag -- unchanged here, byte for byte,
            // so both scans' anchors still match. It carries no
            // `grow_summary(...)` and so is not subject to the 44px
            // floor at all; raising this container only changes the
            // ambient size its own un-sized children (the summary
            // text, the `<p>` below it) read at -- not anything a
            // touch-target comment states.
            <details class="text-sm">
                <summary class="cursor-pointer text-base-content/70 hover:text-base-content">
                    {calculation_summary}
                </summary>
                <p class="mt-1 text-base-content/70 max-w-xs">{calculation_text_rendered}</p>
            </details>
        </div>
    }
}

/// A horizontal strip of per-user load chips, one per assignee
/// candidate. Renders an empty `<div>` when there is no in-flight
/// work to show.
///
/// Shows only in-flight load, never a capacity value or a state
/// derived from one (`NFR-PRIV-001`, `DEC-019`): another member's
/// capacity, WIP limit, or over/under-capacity standing must not
/// reach this surface in any form — text, colour, or attribute. A
/// chip labelled with a person's name and their in-flight load is
/// not an aggregate that could resolve to an individual — it *is*
/// individual workload, which `NFR-PRIV-002` permits sharing
/// regardless of how many members the strip lists (`ISSUE-003`
/// ruling: an earlier `NFR-PRIV-007` single-member suppression here
/// was a misapplication of that requirement and has been removed).
///
/// **`VIEW-001` round 2**: collapses behind one line by default, the
/// same shape `HealthStrip` uses — a `<details>` whose `<summary>` is
/// [`MessageKey::WorkloadSummaryLabel`], expanding to exactly the
/// heading, the capacity link, and the chip row that shipped before
/// this round. The line is static rather than chosen from a
/// precedence chain: see that key's own doc comment for why a
/// derived one-line state here would have to invent either a count
/// (a score by another name) or a name (not what this strip is for).
#[component]
fn WorkloadStrip(workload: Vec<UserLoad>) -> impl IntoView {
    let any_signal = workload.iter().any(|u| u.in_flight_issues > 0);
    if !any_signal {
        return view! { <div class="hidden"></div> }.into_any();
    }

    let chips = workload
        .into_iter()
        .map(|u| {
            let label = t(MessageKey::PointsValue {
                points: u.in_flight_points,
            });
            let title = t(MessageKey::WorkloadTitle {
                display_name: u.display_name.clone(),
                in_flight_issues: u.in_flight_issues,
            });
            view! {
                <div class="flex items-center gap-2 px-2 py-1 rounded border border-base-300 bg-base-100"
                     title=title>
                    // `LAYOUT-011`: the name is user text in a chip that is a flex item
                    // of a wrapping row. Measured: `min-w-0` on the chip, or
                    // `break-words` on the name, each change nothing; `wrap-anywhere`
                    // alone clears it (`§10.25` shape C -- min-content is what is
                    // too wide, and only `anywhere` counts toward it).
                    // `TYPE-003` (`§10.60`): raised to `text-sm`.
                    // Measured with an unbroken 53-character stress
                    // name: at 390 the name is already wrapped to two
                    // lines before and after (the chip's own width is
                    // capped at the viewport either way) -- cost +8px,
                    // no new wrap. At 1280 the name stays on one line
                    // both before and after; the chip grows wider
                    // (419px -> 478px) to fit the longer single line
                    // rather than wrapping -- cost +4px, again no new
                    // wrap introduced at either width.
                    // `SIZE-002`: `workload-chip-name` is a named
                    // hook, not a style -- `overflow-gate.mjs` used to
                    // match this span by quoting `text-sm
                    // font-medium` literally, which already broke
                    // once in `0.64.0` and now matches seven sites in
                    // this file. The hook carries no rule of its own
                    // (`css_scan`'s `JS_HOOK_ALLOWLIST`), so a later
                    // size round cannot break the gate by raising
                    // this span again.
                    <span class="workload-chip-name text-sm font-medium wrap-anywhere">{u.display_name}</span>
                    <span class="badge badge-sm badge-ghost">{label}</span>
                </div>
            }
        })
        .collect_view();

    view! {
        <section class="mb-4" aria-label=t(MessageKey::WorkloadHeading)>
            <details class="text-sm">
                // `MARK-002`: same reasoning as `HealthStrip`'s own
                // outer summary -- `grow_summary(...)` keeps the
                // native `list-item` display (and its marker), `py-3`
                // reaches 44px with `text-sm`'s own line-height.
                <summary class=grow_summary("cursor-pointer text-base-content/80 hover:text-base-content py-3")>
                    {t(MessageKey::WorkloadSummaryLabel)}
                </summary>
                // `TYPE-003`: raised from `text-xs`, same vestigial
                // finding as `HealthStrip`'s own outer wrapper -- every
                // descendant (the `<h3>`, the `<a>` via `grow_text`,
                // each chip's own display-name span) already sets its
                // own explicit size, so this container's ambient value
                // has no real dependent; confirmed, not assumed.
                // Measured cost zero.
                <div class="mt-2 text-sm">
                    <div class="flex items-center gap-2 mb-1">
                        // `TYPE-003`: raised, +4px both widths, no wrap.
                        <h3 class="text-sm uppercase tracking-wide text-base-content/70">
                            {t(MessageKey::WorkloadHeading)}
                        </h3>
                        // `TYPE-003`: raised -- measured cost **zero**
                        // at both widths. `grow_text` composes
                        // `TOUCH_TARGET` (`min-h-11 min-w-11`), and
                        // that 44px floor already exceeds either
                        // size's own line-height, so the rendered box
                        // does not move.
                        <a href="/settings" class=grow_text("text-sm link link-hover opacity-70")>
                            {t(MessageKey::WorkloadSetCapacityLink)}
                        </a>
                    </div>
                    <div class="flex flex-wrap items-center gap-2">{chips}</div>
                </div>
            </details>
        </section>
    }
    .into_any()
}

/// Inline hint shown below the issue form, summarising current
/// in-flight workload per assignee candidate. SSR-only: this is a
/// static snapshot rendered at request time.
///
/// Shows only in-flight load, never a capacity value or a state
/// derived from one (`NFR-PRIV-001`, `DEC-019`) — the projected
/// "would this push someone over capacity" annotation this hint
/// used to show for the selected assignee is removed; it disclosed
/// another member's capacity standing regardless of whether that
/// member happened to be the viewer. Renders an empty `<div>` when
/// there's nothing to show (see [`WorkloadStrip`]'s doc comment on
/// why there is no single-member suppression here either —
/// `ISSUE-003` ruling).
#[component]
fn WorkloadHint(workload: Vec<UserLoad>) -> impl IntoView {
    if workload.is_empty() {
        return view! { <div class="hidden"></div> }.into_any();
    }

    let chips = workload
        .into_iter()
        .map(|u| {
            let snapshot = t(MessageKey::PointsValue {
                points: u.in_flight_points,
            });
            view! {
                <span class="inline-flex items-center gap-1">
                    // `LAYOUT-008` shape C — see the "two shapes, two
                    // remedies" note in `components.rs`. The chip row is
                    // `inline-flex`, which is shrink-to-fit: it sizes to
                    // its content's min-content, and neither `min-w-0` on
                    // any item nor `break-words` on the name changes what
                    // the name contributes to that (measured: 182 at 320
                    // for all three). `wrap-anywhere` does, because its
                    // soft-wrap opportunities count toward min-content —
                    // the one respect in which it differs from
                    // `break-word`.
                    <span class="text-base-content/70 wrap-anywhere">{u.display_name}</span>
                    <span class="badge badge-xs badge-ghost">{snapshot}</span>
                </span>
            }
        })
        .collect_view();

    // `TYPE-003` (`§10.60`): raised from `text-xs` -- a real ambient
    // dependent, unlike the two vestigial containers above: the
    // per-person name/snapshot chips just above inherit this
    // container's own size. Measured cost +12px at 390, +4px at 1280.
    view! {
        <div class="text-sm text-base-content/70 -mt-1">
            <span class="font-medium mr-2">{t(MessageKey::WorkloadHintLabel)}</span>
            <span class="inline-flex items-center gap-3 flex-wrap">{chips}</span>
        </div>
    }
    .into_any()
}

#[component]
fn BoardView(
    project_id: String,
    columns: Vec<Column>,
    assignees: Vec<AssigneeOption>,
    /// `PERM-002` (`RFC 035` §3): threaded to each [`IssueCard`].
    can_write: bool,
) -> impl IntoView {
    view! {
        <div class="grid gap-3 md:grid-cols-3" id="board">
            {columns.into_iter().map(|column| {
                let status_dot = match column.status.as_str() {
                    "open" => "w-2 h-2 rounded-full bg-info",
                    "in_progress" => "w-2 h-2 rounded-full bg-warning",
                    _ => "w-2 h-2 rounded-full bg-success",
                };
                let status_slug = column.status.as_str();
                let label = t(MessageKey::IssueStatusName {
                    label: column.status.to_i18n_label(),
                });
                let count = column.issues.len();
                let is_empty = column.issues.is_empty();
                let project_id = project_id.clone();
                let assignees_for_col = assignees.clone();
                view! {
                    // `LAYOUT-003`: `min-w-0` opts this grid item out of
                    // the default `min-width: auto` — its content's
                    // minimum — which an unbreakable run in an issue
                    // title sets to the whole run, pushing the column
                    // out of the grid below 768px where the board is a
                    // single column (`LAYOUT-001`'s mechanism, on a
                    // grid item instead of a flex item). Pairs with
                    // `break-words` on the card title: measured, this
                    // one alone leaves the title cut mid-word, and
                    // `break-words` alone does nothing at all, since
                    // `overflow-wrap: break-word` is defined not to
                    // affect min-content intrinsic size.
                    <section class="bg-base-100 border border-base-300 rounded-lg flex flex-col min-h-[200px] min-w-0">
                        <header class="flex items-center justify-between px-3 py-2 border-b border-base-300">
                            <div class="flex items-center gap-2">
                                <span class=status_dot></span>
                                <h2 class="text-sm font-medium">{label}</h2>
                            </div>
                            <span class="badge badge-ghost badge-sm">{count}</span>
                        </header>
                        <div class="p-2 flex-1 flex flex-col gap-2 column-drop"
                             data-status=status_slug>
                            {column.issues.into_iter().map(|issue| {
                                view! { <IssueCard project_id=project_id.clone() issue=issue assignees=assignees_for_col.clone() can_write=can_write/> }
                            }).collect_view()}
                            // `TYPE-003` (`§10.60`): kept as information
                            // (removal considered -- this is the only
                            // affordance telling a reader the empty
                            // column accepts a drop, which an empty
                            // column alone does not say), raised to
                            // `text-sm`. Measured cost +4px at both
                            // widths, no new wrap -- a short line.
                            {is_empty.then(|| view! {
                                <div class="text-sm text-base-content/70 text-center py-4 italic">
                                    {t(MessageKey::EmptyBoardHint)}
                                </div>
                            })}
                        </div>
                    </section>
                }
            }).collect_view()}
        </div>
    }
}

/// Look up an assignee's display name by id. Returns the literal id
/// when no candidate matches — that happens if the assignee was once
/// a team member who has since been removed (the FK ON DELETE SET NULL
/// keeps that from happening for the project owner today, but the
/// graceful fallback prepares us for the team feature where former
/// members may still appear historically).
fn assignee_label<'a>(id: &'a str, assignees: &'a [AssigneeOption]) -> &'a str {
    assignees
        .iter()
        .find(|a| a.id == id)
        .map(|a| a.display_name.as_str())
        .unwrap_or(id)
}

/// `STATUS-002` (RFC 004a step 2): the JSON island `dm.js` reads at
/// load time, plus its own `<script>` tag. `dm.js` authors no prose
/// of its own — `prose_scan` covers `components/` and `handlers/`
/// only, so a string baked into a `.js` file is outside its reach
/// (§6) — so every string the enhancement can show is rendered here,
/// through `peisear-i18n`, and read back by this element's id.
/// `inner_html` (the pattern `layout.rs`'s `tailwind.config` script
/// already uses) rather than a text-node child: the content is JSON,
/// not markup, and every value in it is server-authored copy, never
/// user data, so there is nothing here for `inner_html` to need
/// escaping from.
/// `JS-003` (RFC 011 step 2): the response-classification lookup
/// both scripts read instead of encoding `409`/other-failure/
/// malformed-body themselves — one shared builder, not two similar
/// `outcomes` literals, so `conflictStatus` (and the shape itself)
/// cannot drift between `dm.js`'s island and `board.js`'s the way
/// the classification used to be written three times across the two
/// files.
///
/// The message and `reload` flag per outcome are **surface-specific**
/// and supplied by each caller — the two scripts do not act
/// identically on the same classification (`dm.js`'s undo always
/// reloads; `board.js`'s plain-`unavailable` case does not, since
/// reverting the card in place is already enough), and that
/// difference is real, not duplication (§4: "keep the rule in one
/// place; do not force the actions to match").
///
/// **`unconfirmed` does *not* reuse `unavailable`'s copy** — the original
/// design did, and it was wrong: `unavailable`'s copy asserts the change
/// *failed*, which the code cannot support when the server returned `2xx`
/// and the outcome is merely unconfirmed — it may well have applied. This
/// product does not assert what it does not know (`NFR-LANG-002`,
/// `FR-HLT-005`/`006`), so `unconfirmed` gets its own message, specified at
/// each call site.
///
/// `conflictStatus` comes from [`AppError::conflict_status_code`],
/// never written out as a literal here.
pub(super) fn response_outcomes(
    conflict_message: String,
    conflict_reload: bool,
    unavailable_message: String,
    unavailable_reload: bool,
    unconfirmed_message: String,
    unconfirmed_reload: bool,
) -> serde_json::Value {
    serde_json::json!({
        "conflictStatus": AppError::conflict_status_code(),
        "conflict": { "message": conflict_message, "reload": conflict_reload },
        "unavailable": { "message": unavailable_message, "reload": unavailable_reload },
        "unconfirmed": { "message": unconfirmed_message, "reload": unconfirmed_reload },
    })
}

fn render_status_enhancement_assets() -> impl IntoView {
    let copy = serde_json::json!({
        "movedTo": {
            "open": t(MessageKey::StatusChangedAnnouncement { status: IssueStatusLabel::Open }),
            "in_progress": t(MessageKey::StatusChangedAnnouncement { status: IssueStatusLabel::InProgress }),
            "done": t(MessageKey::StatusChangedAnnouncement { status: IssueStatusLabel::Done }),
        },
        "undoLabel": t(MessageKey::UndoButtonLabel),
        // `dm.js`'s undo has no in-place recovery path (no card to
        // revert, no form left to resubmit), so every outcome reloads
        // — unchanged from its pre-`JS-003` behaviour, now data
        // instead of an unconditional `window.location.reload()`.
        "outcomes": response_outcomes(
            t(MessageKey::StatusChangeUndoConflictMessage),
            true,
            t(MessageKey::StatusChangeUndoUnavailableMessage),
            true,
            t(MessageKey::StatusChangeUndoUnconfirmedMessage),
            true,
        ),
    })
    .to_string();

    view! {
        <script type="application/json" id="status-enhancement-copy" inner_html=copy></script>
        <script src="/static/dm.js" defer=true></script>
    }
}

/// `BOARD-001` (RFC 004b / D-2): `board.js`'s copy island, same
/// pattern as [`render_status_enhancement_assets`] above — three
/// strings that used to be authored inside `board.js` itself
/// (`RELOAD_MESSAGE`/`CONFLICT_MESSAGE`/`UNAVAILABLE_MESSAGE`, moved
/// byte-exact into `peisear-i18n`), plus the "moved to" announcement
/// and the Undo label the board's new undo toast needs — the same
/// two keys `dm.js` already uses, not new ones, since the copy is
/// identical in meaning.
fn render_board_copy_assets() -> impl IntoView {
    let copy = serde_json::json!({
        "reloadMessage": t(MessageKey::BoardReloadMessage),
        "movedTo": {
            "open": t(MessageKey::StatusChangedAnnouncement { status: IssueStatusLabel::Open }),
            "in_progress": t(MessageKey::StatusChangedAnnouncement { status: IssueStatusLabel::InProgress }),
            "done": t(MessageKey::StatusChangedAnnouncement { status: IssueStatusLabel::Done }),
        },
        "undoLabel": t(MessageKey::UndoButtonLabel),
        // `JS-003` §4: `board.js`'s plain-`unavailable` case does not
        // reload (reverting the card in place is enough); `conflict`
        // and the new `unconfirmed` outcome both do — the latter was
        // a silent `return` before this handoff, which left the
        // dragged card's `data-updated-at` stale and the optimistic
        // move never reverted (confirmed by reading `board.js:135`
        // and `:220` before this change; see the review package).
        "outcomes": response_outcomes(
            t(MessageKey::BoardConflictMessage),
            true,
            t(MessageKey::BoardUnavailableMessage),
            false,
            t(MessageKey::BoardUnconfirmedMessage),
            true,
        ),
    })
    .to_string();

    view! {
        <script type="application/json" id="board-copy" inner_html=copy></script>
    }
}

#[component]
fn IssueCard(
    project_id: String,
    issue: Issue,
    assignees: Vec<AssigneeOption>,
    /// `PERM-002` (`RFC 035` §3): gates the keyboard status form and
    /// the card's own `draggable` attribute — the same shape
    /// `sprint_plan.rs`'s `can_move` precedent gates both a move
    /// form and `draggable` on. The drag path's own refusal is
    /// `PERM-001`'s route-level `403`; this is the half a user sees
    /// (`RFC 035` §3), so an actor who cannot write sees neither
    /// drag affordance nor keyboard form.
    can_write: bool,
) -> impl IntoView {
    let href = format!("/projects/{}/issues/{}", project_id, issue.id);
    let badge = format!("badge badge-sm {}", issue.priority.badge_class());
    let date = issue.updated_at.format("%m-%d").to_string();
    let issue_id = issue.id.clone();
    // The optimistic-lock value the page rendered this card with.
    // `board.js` reads it and sends it back on drop (DEV-001); the
    // keyboard status form below sends the same value in a hidden
    // field (DEV-002). §21.4 rejects a status change whose value no
    // longer matches the stored row, on either path — both go
    // through the single `apply_status_change` lock check.
    let updated_at = issue.updated_at.to_rfc3339();
    let updated_at_for_form = updated_at.clone();
    let effort_node = issue.effort.map(|e| {
        let label = t(MessageKey::PointsValue { points: e });
        view! {
            <span class="badge badge-sm badge-outline" title=t(MessageKey::EffortEstimateTooltip)>
                {label}
            </span>
        }
    });
    let assignee_node = issue.assignee_id.as_ref().map(|aid| {
        let name = assignee_label(aid, &assignees).to_string();
        view! {
            // `LAYOUT-011` shape C (`components.rs`): a badge is `inline-flex`, so it
            // takes its width from the name's min-content. Measured: `min-w-0` and
            // `max-w-full` each leave 53px/18px of overflow; `wrap-anywhere` clears
            // it; and it needs `h-auto` (the badge's fixed 1rem height would let
            // a wrapped name spill out of the pill); without vertical padding a one-line badge is the same 1rem as before.
            <span class="badge badge-sm badge-ghost wrap-anywhere h-auto" title=t(MessageKey::FieldLabel { field: Field::Assignee })>
                {name}
            </span>
        }
    });

    // Keyboard-operable status control (DEV-002, `FR-DM-002`): one
    // submit button per status other than the card's current one.
    // Plain form POST, no scripting (`DEC-021`). Each button names
    // both the issue and the target status so a screen-reader user
    // stepping through a column doesn't hear "Done, Done, Done"
    // with no idea which issue each belongs to.
    let status_form_action = format!("/projects/{}/issues/{}/status/board", project_id, issue.id);
    let title_for_status = issue.title.clone();
    let current_status = issue.status;
    // `PERM-002` (`RFC 035` §3): "its status as a *value*" must still
    // render for a refused actor even with the form hidden — same
    // colour mapping the sub-issue list below already uses for a
    // read-only status.
    let status_readonly_label = t(MessageKey::IssueStatusName {
        label: current_status.to_i18n_label(),
    });
    let status_readonly_class = format!(
        "badge badge-sm {}",
        match current_status {
            IssueStatus::Open => "badge-ghost",
            IssueStatus::InProgress => "badge-primary",
            IssueStatus::Done => "badge-success",
        }
    );
    let status_buttons = IssueStatus::all()
        .into_iter()
        .filter(|s| *s != current_status)
        .map(|target| {
            let label = t(MessageKey::IssueStatusName {
                label: target.to_i18n_label(),
            });
            let aria_label = t(MessageKey::MoveIssueAriaLabel {
                issue_title: title_for_status.clone(),
                target: target.to_i18n_label(),
            });
            view! {
                <button
                    type="submit"
                    name="status"
                    value=target.as_str()
                    class=grow("btn btn-ghost btn-xs px-2 normal-case")
                    aria-label=aria_label>
                    {label}
                </button>
            }
        })
        .collect_view();

    // `PERM-002` (`RFC 035` §3): same shape `sprint_plan.rs`'s
    // `can_move` precedent uses — a refused actor gets neither drag
    // source. `None` on the outer div reverts to a plain div's own
    // default (not draggable); `None` on the inner `<a>` reverts to
    // a link's own browser default, harmless once the outer div no
    // longer initiates a drag at all.
    let card_draggable = can_write.then_some("true");
    let link_draggable = can_write.then_some("false");

    view! {
        // The outer element carries the drag identity
        // (`board.js` matches `.issue-card`, reads
        // `data-issue-id`/`data-updated-at`, and drags this whole
        // node). It must be the draggable unit rather than the
        // inner `<a>`, because a `<form>` cannot nest inside an
        // `<a>` (invalid HTML) — the link and the form are siblings
        // here, both children of this div, so dragging moves them
        // together and the two controls stay paired after a drop.
        <div
            class="issue-card bg-base-100 border border-base-300 hover:border-primary rounded-md p-3 shadow-sm cursor-grab active:cursor-grabbing transition"
            data-issue-id=issue_id
            data-updated-at=updated_at
            draggable=card_draggable>
            // `draggable="false"`: an <a href> is draggable by
            // browser default. Without this, dragstart still
            // bubbles to the outer div's listener (so the drop
            // logic works), but the drag itself is a link drag —
            // carrying the href in dataTransfer and showing the
            // link ghost — since two nested drag sources now
            // exist (DEV-002-005-review.md §1.3). This makes the
            // outer div the sole drag source.
            <a href=href class=grow("block") draggable=link_draggable>
                // `break-words` gives the unbreakable run a break
                // opportunity so the clamped two lines still read as
                // the title, rather than being cut mid-word at the
                // box edge by `line-clamp-2`'s own `overflow: hidden`
                // (`LAYOUT-003`; see the column's `min-w-0`).
                <div class="text-sm font-medium line-clamp-2 break-words">{issue.title}</div>
                // `TYPE-001` (`§10.60`): raised from 11px.
                // Measured cost: none -- `text-xs`'s own explicit 16px
                // line-height is tighter than the 16.5px this arbitrary
                // value inherited ambiently, so the card is marginally
                // shorter, not taller; the row did not wrap to a second
                // line at either 390 or 1280.
                // `TYPE-003` (`§10.60`): raised a second time this
                // release, from `text-xs` to `text-sm` -- a direct
                // consequence of reading one screen at a time, not
                // churn. Measured cost **zero** at both widths, same
                // as the first raise: the row's three badges
                // (priority, effort, assignee) each carry `badge-sm`'s
                // own fixed `16px` height regardless of the ambient
                // text size, and the plain date span beside them does
                // not move the row's own rendered height either,
                // confirmed directly rather than assumed -- the exact
                // mechanism is not fully explained and is reported as
                // a measurement, not a theory.
                <div class="flex items-center justify-between gap-2 mt-2 text-sm text-base-content/70">
                    <div class="flex items-center gap-1 flex-wrap">
                        <span class=badge>{t(MessageKey::PriorityName { label: issue.priority.to_i18n_label() })}</span>
                        {effort_node}
                        {assignee_node}
                    </div>
                    <span>{date}</span>
                </div>
            </a>
            {if can_write {
                view! {
                    <form
                        method="post"
                        action=status_form_action
                        class="flex flex-wrap items-center gap-1 mt-2 pt-2 border-t border-base-300">
                        <input type="hidden" name="client_updated_at" value=updated_at_for_form/>
                        {status_buttons}
                    </form>
                }.into_any()
            } else {
                view! {
                    <div class="flex items-center gap-1 mt-2 pt-2 border-t border-base-300">
                        <span class=status_readonly_class>{status_readonly_label}</span>
                    </div>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn ListView(
    project_id: String,
    issues: Vec<Issue>,
    assignees: Vec<AssigneeOption>,
    /// Active status filter (empty = "all").
    active_status: String,
    /// Active assignee filter (user id, "unassigned", or empty).
    active_assignee: String,
    /// Active sort key.
    active_sort: String,
    /// `PERM-002` (`RFC 035` §3): gates each row's status form.
    can_write: bool,
) -> impl IntoView {
    let is_empty = issues.is_empty();
    let toolbar_action = format!("/projects/{project_id}");
    let reset_href = toolbar_action.clone();
    let assignees_for_toolbar = assignees.clone();
    view! {
        <>
        // Filter & sort toolbar. Submits as a normal HTML GET
        // form: the browser appends the chosen values as query
        // parameters on the project URL, and the handler parses
        // them out of `ProjectViewQuery`. This is the URL-primary
        // half of v2.1 §4.4. The handler also persists the
        // selection as the user's saved default for this project.
        //
        // No JavaScript: a plain `<select onchange="form.submit()">`
        // would be slightly nicer UX but adds JS for marginal
        // gain. The "Apply" button keeps the page accessible to
        // any user agent.
        <form method="get" action=toolbar_action
              class="flex flex-wrap items-end gap-2 mb-3"
              aria-label=t(MessageKey::FilterSortAriaLabel)>
            // Hidden field so toolbar submission keeps us in list
            // view. Without this, picking a filter would bounce
            // the user back to the board view default.
            <input type="hidden" name="view" value="list"/>

            // `TYPE-003` (`§10.60`): this file's own filter-toolbar
            // labels (Status, Assignee, Sort by) were the minority
            // spelling of their own pattern -- 20 `label-text text-sm`
            // sites elsewhere in this file against these 3 at
            // `text-xs`, with no comment anywhere explaining a
            // deliberate reason for the difference. Read as accidental
            // and raised to `text-sm`, making the file agree with
            // itself. Measured live, all three raised at once: the
            // toolbar's own row-wrap count is unchanged at both 390
            // (5 rows before and after) and 1280 (3 rows before and
            // after); cost +12px at 390 across the three, +4px at
            // 1280.
            <label class="form-control">
                <div class="label py-0">
                    <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Status })}</span>
                </div>
                <select name="status" class=grow("select select-sm select-bordered")>
                    <option value="" selected=active_status.is_empty()>{t(MessageKey::AllStatusesOption)}</option>
                    {IssueStatus::all().into_iter().map(|s| {
                        let s_str = s.as_str().to_string();
                        let selected = active_status == s_str;
                        let label = t(MessageKey::IssueStatusName { label: s.to_i18n_label() });
                        view! {
                            <option value=s_str.clone() selected=selected>{label}</option>
                        }
                    }).collect_view()}
                </select>
            </label>

            // `LAYOUT-007` shape A — see the "two shapes, two remedies"
            // note in `components.rs`. A `<select>`'s intrinsic width is
            // its widest `<option>`, and these options are display
            // names, so one unbroken name sets this flex item's
            // content-based minimum and takes the whole filter row off a
            // 320px screen. `break-words` is the no-op here: nothing
            // wraps inside a `<select>`. The sibling status and sort
            // filters need nothing — their options are our own strings.
            <label class="form-control min-w-0">
                <div class="label py-0">
                    <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Assignee })}</span>
                </div>
                <select name="assignee" class=grow("select select-sm select-bordered")>
                    <option value="" selected=active_assignee.is_empty()>{t(MessageKey::AnyoneOption)}</option>
                    <option value="unassigned"
                            selected={active_assignee == "unassigned"}>
                        {t(MessageKey::UnassignedOption)}
                    </option>
                    {assignees_for_toolbar.into_iter().map(|a| {
                        let a_id = a.id.clone();
                        let selected = active_assignee == a_id;
                        view! {
                            <option value=a_id selected=selected>
                                {a.display_name}
                            </option>
                        }
                    }).collect_view()}
                </select>
            </label>

            <label class="form-control">
                <div class="label py-0">
                    <span class="label-text text-sm">{t(MessageKey::SortByFieldLabel)}</span>
                </div>
                <select name="sort" class=grow("select select-sm select-bordered")>
                    <option value="" selected=active_sort.is_empty()>{t(MessageKey::SortDefaultOption)}</option>
                    <option value="priority"
                            selected={active_sort == "priority"}>{t(MessageKey::FieldLabel { field: Field::Priority })}</option>
                    <option value="created"
                            selected={active_sort == "created"}>{t(MessageKey::SortRecentlyCreatedOption)}</option>
                    <option value="updated"
                            selected={active_sort == "updated"}>{t(MessageKey::SortRecentlyUpdatedOption)}</option>
                </select>
            </label>

            <button type="submit" class=grow("btn btn-sm btn-primary")>{t(MessageKey::ApplyButton)}</button>
            // "Reset" links back to the bare list URL with no
            // filter/sort params. Per the handler logic, a bare
            // URL does NOT clear the saved server default — the
            // user would need to explicitly choose "All / Anyone
            // / Default" and click Apply to overwrite the saved
            // state. This is a deliberate trade-off: the
            // alternative ("clicking Reset wipes saved state")
            // would conflict with users navigating via generic
            // links, who would otherwise lose their filter
            // every time.
            <a href=reset_href class=grow("btn btn-sm btn-ghost")
               aria-label=t(MessageKey::ResetFilterAriaLabel)>
                {t(MessageKey::ResetLink)}
            </a>
        </form>

        <div class="card bg-base-100 border border-base-300">
            <div class="overflow-x-auto">
                <table class="table table-sm">
                    <thead>
                        <tr>
                            <th>{t(MessageKey::FieldLabel { field: Field::Title })}</th>
                            // `STATUS-001`: widened from `w-32` to fit
                            // the three-segment status control (was
                            // static text before).
                            <th class="w-52">{t(MessageKey::FieldLabel { field: Field::Status })}</th>
                            <th class="w-28">{t(MessageKey::FieldLabel { field: Field::Priority })}</th>
                            <th class="w-20">{t(MessageKey::FieldLabel { field: Field::EffortPoints })}</th>
                            <th class="w-32">{t(MessageKey::FieldLabel { field: Field::Assignee })}</th>
                            <th class="w-32">{t(MessageKey::UpdatedColumnHeading)}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {issues.into_iter().map(|issue| {
                            let href = format!("/projects/{}/issues/{}", project_id, issue.id);
                            let pri_class = format!("badge badge-sm {}", issue.priority.badge_class());
                            let updated = issue.updated_at.format("%Y-%m-%d %H:%M").to_string();
                            let priority_text = t(MessageKey::PriorityName { label: issue.priority.to_i18n_label() });
                            let effort_text = match issue.effort {
                                Some(e) => t(MessageKey::PointsValue { points: e }),
                                None => t(MessageKey::NoValuePlaceholder),
                            };
                            let assignee_text = match issue.assignee_id.as_ref() {
                                Some(aid) => assignee_label(aid, &assignees).to_string(),
                                None => t(MessageKey::NoValuePlaceholder),
                            };

                            // `STATUS-001`: per-row status control,
                            // route shape (b) — `/status/list`,
                            // mirroring `/status/board`. Hidden
                            // `filter_status`/`filter_assignee`/`sort`
                            // round-trip this row's own current view
                            // state back into the redirect, the same
                            // three dimensions the toolbar form above
                            // already sends as plain query
                            // parameters — not a caller-supplied
                            // redirect *target* (that stays
                            // `/projects/{project_id}`, derived from
                            // the route), just the same filter values
                            // a user could type into the URL bar
                            // regardless.
                            let status_form_action =
                                format!("/projects/{}/issues/{}/status/list", project_id, issue.id);
                            let status_client_updated_at = issue.updated_at.to_rfc3339();
                            let status_group_label = t(MessageKey::IssueStatusGroupAriaLabel {
                                issue_title: issue.title.clone(),
                            });
                            let current_status = issue.status;
                            // `PERM-002` (`RFC 035` §3): "its status
                            // as a *value*" must still render for a
                            // refused actor with the form hidden.
                            let status_readonly_label = t(MessageKey::IssueStatusName {
                                label: current_status.to_i18n_label(),
                            });
                            let status_readonly_class = format!(
                                "badge badge-sm {}",
                                match current_status {
                                    IssueStatus::Open => "badge-ghost",
                                    IssueStatus::InProgress => "badge-primary",
                                    IssueStatus::Done => "badge-success",
                                }
                            );
                            let status_segments = IssueStatus::all().into_iter().map(|s| {
                                let is_current = s == current_status;
                                let pressed = if is_current { "true" } else { "false" };
                                let cls = grow(if is_current {
                                    "join-item btn btn-xs btn-primary"
                                } else {
                                    "join-item btn btn-xs btn-ghost"
                                });
                                let label = t(MessageKey::IssueStatusName { label: s.to_i18n_label() });
                                view! {
                                    <button type="submit"
                                            name="status"
                                            value=s.as_str()
                                            class=cls
                                            aria-pressed=pressed>
                                        {label}
                                    </button>
                                }
                            }).collect_view();

                            view! {
                                <tr class="hover">
                                    <td>
                                        <a href=href class=grow("link link-hover font-medium inline-flex items-center")>
                                            {issue.title}
                                        </a>
                                    </td>
                                    <td>
                                        {if can_write {
                                            view! {
                                                // `class="js-status-form"` and the two `data-*`
                                                // attributes are `dm.js`'s hook (`STATUS-002`):
                                                // it needs the project/issue ids to build the
                                                // JSON endpoint's URL without parsing `action`,
                                                // which points at `/status/list`, not `/status`.
                                                <form method="post" action=status_form_action
                                                      class="js-status-form"
                                                      data-project-id=project_id.clone()
                                                      data-issue-id=issue.id.clone()>
                                                    <input type="hidden" name="client_updated_at" value=status_client_updated_at/>
                                                    <input type="hidden" name="filter_status" value=active_status.clone()/>
                                                    <input type="hidden" name="filter_assignee" value=active_assignee.clone()/>
                                                    <input type="hidden" name="sort" value=active_sort.clone()/>
                                                    <div class="join" role="group" aria-label=status_group_label>
                                                        {status_segments}
                                                    </div>
                                                </form>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <span class=status_readonly_class>{status_readonly_label}</span>
                                            }.into_any()
                                        }}
                                    </td>
                                    <td><span class=pri_class>{priority_text}</span></td>
                                    // `TYPE-003` (`§10.60`): raised to
                                    // `text-sm`. Row height measured
                                    // unchanged at both 390 and 1280 --
                                    // governed by the per-row status
                                    // control's own `join` buttons, not
                                    // by these cells. The table
                                    // (`.overflow-x-auto` above) already
                                    // scrolls horizontally at 390
                                    // before this round (content
                                    // 853px against a 356px viewport);
                                    // raising these three cells adds
                                    // width to scroll through
                                    // (853px -> 911px) but does not
                                    // newly trigger scrolling at either
                                    // width -- it already scrolled at
                                    // 390, and still does not at 1280
                                    // (1118px content fits a 1118px
                                    // viewport exactly).
                                    <td class="text-sm text-base-content/70">{effort_text}</td>
                                    <td class="text-sm text-base-content/70">{assignee_text}</td>
                                    <td class="text-sm text-base-content/70">{updated}</td>
                                </tr>
                            }
                        }).collect_view()}
                        {is_empty.then(|| view! {
                            <tr>
                                <td colspan="6" class="text-center py-8 text-base-content/70 italic">
                                    {t(MessageKey::EmptyIssueListMessage)}
                                </td>
                            </tr>
                        })}
                    </tbody>
                </table>
            </div>
        </div>
        </>
    }
}

/// Form for creating a new issue under a project.
#[component]
pub fn IssueNewPage(
    user: CurrentUser,
    project: Project,
    priorities: Vec<Priority>,
    statuses: Vec<IssueStatus>,
    assignees: Vec<AssigneeOption>,
    workload: Vec<UserLoad>,
    flash: Option<String>,
    unread_count: i64,
) -> impl IntoView {
    let title = t(MessageKey::IssueNewPageTitle {
        project_name: project.name.clone(),
    });
    let back_link = format!("/projects/{}", project.id);
    let submit_action = format!("/projects/{}/issues/new", project.id);
    let name_for_breadcrumb = project.name.clone();
    let back_link_for_breadcrumb = back_link.clone();

    view! {
        <AppShell title=title user=user flash=flash unread_count=unread_count>
            <div class="max-w-2xl mx-auto">
                <div class="breadcrumbs text-sm mb-2"><ul>
                    <li><a href="/projects" class=grow_text("")>{t(MessageKey::ProjectsSectionName)}</a></li>
                    <li><a href=back_link_for_breadcrumb class=grow_text("")>{name_for_breadcrumb}</a></li>
                    <li>{t(MessageKey::NewIssueLabel)}</li>
                </ul></div>

                <h1 class="text-xl font-semibold mb-4">{t(MessageKey::NewIssueLabel)}</h1>

                <div class="card bg-base-100 border border-base-300 shadow-sm">
                    <form method="post" action=submit_action class="card-body gap-3">
                        <label class="form-control w-full">
                            <div class="label py-1"><span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Title })}</span></div>
                            <input type="text" name="title" required=true maxlength="200" autofocus=true
                                   class=grow("input input-bordered input-sm w-full")
                                   placeholder=t(MessageKey::NewIssueTitlePlaceholder)/>
                        </label>

                        // `TYPE-003` (`§10.60`): raised to `text-sm`,
                        // matching this field's own label (already
                        // `text-sm`, like 20 of this file's 23
                        // `label-text` sites) -- the same "make the
                        // file agree with itself" reasoning as the
                        // filter toolbar's labels. Measured, not
                        // assumed: `rows="6"` fixes the box's own LINE
                        // COUNT regardless of font size (the HTML
                        // attribute, not a pixel height), so the box
                        // grows in pixels instead -- +24px, matching
                        // the 16px->20px line-height ratio almost
                        // exactly. Because this is a monospace font,
                        // raising 12px -> 14px (a ×1.167 factor) also
                        // shrinks characters-per-line by the
                        // reciprocal, roughly 14% fewer of a person's
                        // own typed characters visible at once without
                        // scrolling -- a real cost, accepted rather
                        // than hidden, on a field that is read while
                        // being written, not just read.
                        <label class="form-control w-full">
                            <div class="label py-1"><span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Description })}</span></div>
                            <textarea name="description" rows="6" maxlength="10000"
                                      class=grow("textarea textarea-bordered textarea-sm w-full font-mono text-sm")
                                      placeholder=t(MessageKey::NewIssueDescriptionPlaceholder)></textarea>
                        </label>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <label class="form-control w-full">
                                <div class="label py-1"><span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Status })}</span></div>
                                <select name="status" class=grow("select select-bordered select-sm w-full")>
                                    {statuses.into_iter().map(|s| {
                                        let selected = s.as_str() == "open";
                                        let label = t(MessageKey::IssueStatusName { label: s.to_i18n_label() });
                                        view! {
                                            <option value=s.as_str() selected=selected>{label}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </label>

                            <label class="form-control w-full">
                                <div class="label py-1"><span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Priority })}</span></div>
                                <select name="priority" class=grow("select select-bordered select-sm w-full")>
                                    {priorities.into_iter().map(|p| {
                                        let selected = p.as_str() == "medium";
                                        let label = t(MessageKey::PriorityName { label: p.to_i18n_label() });
                                        view! {
                                            <option value=p.as_str() selected=selected>{label}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </label>

                            <label class="form-control w-full">
                                <div class="label py-1">
                                    <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::EffortPoints })}</span>
                                    // `TYPE-003` (`§10.60`): one of
                                    // three identical `StoryPointsHint`
                                    // sites rendered from three separate
                                    // code paths (new issue, sub-issue,
                                    // edit) -- `GRAM-002`'s own lesson
                                    // about reaching every branch of a
                                    // duplicate path, not just the first
                                    // found. Raised to `text-sm`,
                                    // colour spelling (bare `opacity-70`)
                                    // left untouched -- out of this
                                    // round's scope, `NFR-A11Y-005` not
                                    // reopened. Measured cost +4px at
                                    // both widths, no wrap; same for
                                    // all three.
                                    <span class="label-text-alt text-sm opacity-70">{t(MessageKey::StoryPointsHint)}</span>
                                </div>
                                <select name="effort" class=grow("select select-bordered select-sm w-full")>
                                    <option value="" selected=true>{t(MessageKey::NoValuePlaceholder)}</option>
                                    {peisear_core::EFFORT_PRESETS.iter().map(|n| {
                                        view! {
                                            <option value=n.to_string()>{n.to_string()}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </label>

                            <label class="form-control w-full">
                                <div class="label py-1">
                                    <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Assignee })}</span>
                                </div>
                                <select name="assignee_id" class=grow("select select-bordered select-sm w-full")>
                                    <option value="" selected=true>{t(MessageKey::NoValuePlaceholder)}</option>
                                    {assignees.into_iter().map(|a| {
                                        view! {
                                            <option value=a.id>{a.display_name}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </label>
                        </div>

                        <WorkloadHint workload=workload/>

                        <div class="card-actions justify-end mt-2">
                            <a href=back_link class=grow("btn btn-ghost btn-sm")>{t(MessageKey::CancelButton)}</a>
                            <button type="submit" class=grow("btn btn-primary btn-sm")>{t(MessageKey::CreateIssueButton)}</button>
                        </div>
                    </form>
                </div>
            </div>
        </AppShell>
    }
}

/// Form for creating a new sub-issue under a parent issue
/// (Phase C PR1, peisear-feature-spec-v2.1 §8.3).
///
/// Mirrors `IssueNewPage` but:
///
/// - Posts to the parent's `/sub-issues/new` endpoint, so the
///   handler can wire the new row to its parent at insert
///   time.
/// - Has no Sprint picker — sub-issues follow the parent's
///   sprint (decision: parent sprint follow-up rule), so
///   exposing a separate selector here would imply
///   independence the system doesn't actually grant.
/// - The breadcrumb threads through the parent: Projects →
///   Project → Parent issue → "New sub-issue", so the user
///   can navigate up either way.
/// - The "Cancel" link returns to the parent detail page,
///   not the project board, since that's where the user came
///   from.
#[component]
pub fn SubIssueNewPage(
    user: CurrentUser,
    project: Project,
    parent: Issue,
    priorities: Vec<Priority>,
    statuses: Vec<IssueStatus>,
    assignees: Vec<AssigneeOption>,
    flash: Option<String>,
    unread_count: i64,
) -> impl IntoView {
    let title = t(MessageKey::SubIssueNewPageTitle {
        parent_title: parent.title.clone(),
    });
    let project_href = format!("/projects/{}", project.id);
    let parent_href = format!("/projects/{}/issues/{}", project.id, parent.id);
    let submit_action = format!(
        "/projects/{}/issues/{}/sub-issues/new",
        project.id, parent.id
    );
    let project_name = project.name.clone();
    let parent_title = parent.title.clone();
    let parent_href_for_cancel = parent_href.clone();

    view! {
        <AppShell title=title user=user flash=flash unread_count=unread_count>
            <div class="max-w-2xl mx-auto">
                <div class="breadcrumbs text-sm mb-2"><ul>
                    <li><a href="/projects" class=grow_text("")>{t(MessageKey::ProjectsSectionName)}</a></li>
                    <li><a href=project_href class=grow_text("")>{project_name}</a></li>
                    <li><a href=parent_href class=grow_text("")>{parent_title}</a></li>
                    <li>{t(MessageKey::NewSubIssueLabel)}</li>
                </ul></div>

                <h1 class="text-xl font-semibold mb-1">{t(MessageKey::NewSubIssueLabel)}</h1>
                <p class="text-sm text-base-content/70 mb-4">
                    {t(MessageKey::SubIssueNewPageIntro)}
                </p>

                <div class="card bg-base-100 border border-base-300 shadow-sm">
                    <form method="post" action=submit_action class="card-body gap-3">
                        <label class="form-control w-full">
                            <div class="label py-1">
                                <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Title })}</span>
                            </div>
                            <input type="text" name="title" required=true maxlength="200" autofocus=true
                                   class=grow("input input-bordered input-sm w-full")
                                   placeholder=t(MessageKey::NewSubIssueTitlePlaceholder)/>
                        </label>

                        <label class="form-control w-full">
                            <div class="label py-1">
                                <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Description })}</span>
                            </div>
                            // `TYPE-003`: raised to `text-sm`, same
                            // reasoning and the same measured cost as
                            // the new-issue form's own description
                            // field above.
                            <textarea name="description" rows="6" maxlength="10000"
                                      class=grow("textarea textarea-bordered textarea-sm w-full font-mono text-sm")
                                      placeholder=t(MessageKey::NewSubIssueDescriptionPlaceholder)></textarea>
                        </label>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            <label class="form-control w-full">
                                <div class="label py-1">
                                    <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Status })}</span>
                                </div>
                                <select name="status"
                                        class=grow("select select-bordered select-sm w-full")>
                                    {statuses.into_iter().map(|s| {
                                        let selected = s.as_str() == "open";
                                        let label = t(MessageKey::IssueStatusName { label: s.to_i18n_label() });
                                        view! {
                                            <option value=s.as_str() selected=selected>{label}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </label>

                            <label class="form-control w-full">
                                <div class="label py-1">
                                    <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Priority })}</span>
                                </div>
                                <select name="priority"
                                        class=grow("select select-bordered select-sm w-full")>
                                    {priorities.into_iter().map(|p| {
                                        let selected = p.as_str() == "medium";
                                        let label = t(MessageKey::PriorityName { label: p.to_i18n_label() });
                                        view! {
                                            <option value=p.as_str() selected=selected>{label}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </label>

                            <label class="form-control w-full">
                                <div class="label py-1">
                                    <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::EffortPoints })}</span>
                                    // `TYPE-003`: the second of the
                                    // three `StoryPointsHint` sites --
                                    // see the new-issue form's own
                                    // comment above.
                                    <span class="label-text-alt text-sm opacity-70">{t(MessageKey::StoryPointsHint)}</span>
                                </div>
                                <select name="effort"
                                        class=grow("select select-bordered select-sm w-full")>
                                    <option value="" selected=true>{t(MessageKey::NoValuePlaceholder)}</option>
                                    {peisear_core::EFFORT_PRESETS.iter().map(|n| {
                                        view! {
                                            <option value=n.to_string()>{n.to_string()}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </label>

                            <label class="form-control w-full">
                                <div class="label py-1">
                                    <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Assignee })}</span>
                                </div>
                                <select name="assignee_id"
                                        class=grow("select select-bordered select-sm w-full")>
                                    <option value="" selected=true>{t(MessageKey::NoValuePlaceholder)}</option>
                                    {assignees.into_iter().map(|a| {
                                        view! {
                                            <option value=a.id>{a.display_name}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </label>
                        </div>

                        <div class="card-actions justify-end mt-2">
                            <a href=parent_href_for_cancel class=grow("btn btn-ghost btn-sm")>{t(MessageKey::CancelButton)}</a>
                            <button type="submit" class=grow("btn btn-primary btn-sm")>{t(MessageKey::CreateSubIssueButton)}</button>
                        </div>
                    </form>
                </div>
            </div>
        </AppShell>
    }
}

/// Issue detail page. Read-only by default; the parent `editing`
/// parameter switches to the edit form. Phase B PR3 (B-3) split
/// view and edit modes into separate URLs:
/// `/projects/{id}/issues/{issue_id}` for view, `/edit` suffix for
/// edit. The legacy `?edit=1` query parameter 308-redirects to
/// the new edit URL.
#[component]
pub fn IssueDetailPage(
    user: CurrentUser,
    project: Project,
    issue: Issue,
    priorities: Vec<Priority>,
    statuses: Vec<IssueStatus>,
    assignees: Vec<AssigneeOption>,
    workload: Vec<UserLoad>,
    sprint_options: Vec<(String, String)>,
    current_sprint_id: Option<String>,
    /// Sub-issues of this issue (Phase C PR1).
    sub_issues: Vec<Issue>,
    /// The parent issue if this row is a sub-issue. None for
    /// top-level issues.
    parent_issue: Option<Issue>,
    flash: Option<String>,
    editing: bool,
    move_context: ScheduleMoveContext,
    unread_count: i64,
    /// `PERM-002` (`RFC 035` §3): whether this actor may write this
    /// project's content. Always `true` in edit mode (the route
    /// already proved it); the real value in detail mode, which is
    /// reachable by anyone who can read the project.
    can_write: bool,
    /// `COM-002`: the conversation, oldest first.
    comments: Vec<CommentView>,
    /// `COM-002`: the comment form's textarea value — empty on an
    /// ordinary visit, the submitted body on a refusal re-render.
    comment_draft: String,
    /// `COM-002`: set only when a comment submission was just
    /// refused.
    comment_error: Option<String>,
) -> impl IntoView {
    let title = t(MessageKey::IssueDetailPageTitle {
        issue_title: issue.title.clone(),
        project_name: project.name.clone(),
    });
    let project_href = format!("/projects/{}", project.id);
    let issue_href = format!("/projects/{}/issues/{}", project.id, issue.id);
    // Phase B PR3 (B-3): edit URL is explicit, not a query
    // parameter. Refresh, browser-back, and "Open in new tab"
    // now consistently land on the right mode.
    let edit_href = format!("/projects/{}/issues/{}/edit", project.id, issue.id);
    // `CONF-001`: `GET` here renders the confirmation interstitial,
    // `POST` performs the delete — same path, so this href also
    // serves as the originating control's link target.
    let delete_href = format!("/projects/{}/issues/{}/delete", project.id, issue.id);
    // `STATUS-001`: the detail segment's own form action, route
    // shape (b) — one route per surface, mirroring `/status/board`.
    let status_form_action = format!("/projects/{}/issues/{}/status/detail", project.id, issue.id);
    let submit_action = issue_href.clone();
    let project_name_for_breadcrumb = project.name.clone();
    let project_href_for_breadcrumb = project_href.clone();
    let issue_title_for_breadcrumb = issue.title.clone();

    let body = if editing {
        view! {
            <IssueEditForm
                submit_action=submit_action
                issue=issue.clone()
                issue_href=issue_href
                priorities=priorities
                statuses=statuses
                assignees=assignees.clone()
                workload=workload
            />
        }
        .into_any()
    } else {
        view! {
            <IssueView
                issue=issue.clone()
                assignees=assignees.clone()
                edit_href=edit_href
                delete_href=delete_href
                status_form_action=status_form_action
                can_write=can_write
            />
        }
        .into_any()
    };

    // `CAL-004`: the move control, one activation from the calendar
    // block that landed here — only when the issue has something to
    // move. Visually distinct from `IssueEditForm`'s two absolute
    // `datetime-local` fields above (edit mode only): that form
    // *sets* two timestamps; this *moves* the existing span, keeping
    // its length, and says so (§2.3).
    let move_action = format!("/projects/{}/issues/{}/schedule/move", project.id, issue.id);
    let move_client_updated_at = issue.updated_at.to_rfc3339();
    let move_card = issue.planned_start_at.map(|current_start| {
        // `CAL-005`: the issue's current day is the sensible default
        // — it shows where the block is now, so a user changing the
        // field sees what they are changing from, the same reasoning
        // `IssueEditForm`'s own `datetime-local` defaults already
        // follow.
        let default_value = current_start.format("%Y-%m-%d").to_string();
        // `PERM-002` (`RFC 035` §3): this card is the *only* place
        // the detail page renders the schedule as a value at all —
        // hiding it entirely for a refused actor would violate "its
        // schedule as a value" must still render. A refused actor
        // gets the value without the form, same idiom as
        // `MessageKey::CreatedAt`/`UpdatedAt`.
        if !can_write {
            return view! {
                <section class="card bg-base-100 border border-base-300 shadow-sm mt-4"
                         aria-label=t(MessageKey::ScheduleMoveHeading)>
                    <div class="card-body py-3">
                        <p class="text-sm text-base-content/70">
                            {t(MessageKey::ScheduleReadOnlyLabel { formatted: default_value })}
                        </p>
                    </div>
                </section>
            }
            .into_any();
        }
        view! {
            <section class="card bg-base-100 border border-base-300 shadow-sm mt-4"
                     aria-label=t(MessageKey::ScheduleMoveHeading)>
                <div class="card-body py-3">
                    <h2 class="text-sm font-medium">{t(MessageKey::ScheduleMoveHeading)}</h2>
                    // `TYPE-003` (`§10.60`): raised to `text-sm`.
                    // Measured cost +8px at 390 (two lines, both
                    // taller, same count), +4px at 1280 (one line).
                    <p class="text-sm text-base-content/70 mt-0.5 mb-2">
                        {t(MessageKey::ScheduleMoveHelperText)}
                    </p>
                    <form method="post" action=move_action
                          class="flex items-center gap-2 flex-wrap">
                        <input type="hidden" name="client_updated_at" value=move_client_updated_at/>
                        <input type="hidden" name="from_view" value=move_context.return_view.clone()/>
                        <input type="hidden" name="from_date" value=move_context.return_date.clone()/>
                        <input type="hidden" name="from_surface" value=move_context.return_surface.clone()/>
                        <label class="text-sm font-medium" for="move-target-date">
                            {t(MessageKey::FieldLabel { field: Field::MoveTargetDate })}
                        </label>
                        <input type="date" id="move-target-date" name="target_date"
                               value=default_value
                               class=grow("input input-bordered input-sm w-auto")/>
                        <button type="submit" class=grow("btn btn-ghost btn-sm")>
                            {t(MessageKey::ScheduleMoveButton)}
                        </button>
                    </form>
                </div>
            </section>
        }
        .into_any()
    });

    let has_sprint_options = !sprint_options.is_empty();
    let sprint_action = format!("/projects/{}/issues/{}/sprint", project.id, issue.id);
    let current_sprint_for_select = current_sprint_id.clone();
    let sprint_options_view = sprint_options
        .into_iter()
        .map(|(id, name)| {
            let selected = current_sprint_for_select.as_deref() == Some(id.as_str());
            view! {
                <option value=id selected=selected>{name}</option>
            }
        })
        .collect_view();
    let no_sprint_selected = current_sprint_id.is_none();
    // Phase C PR1: sub-issues don't get their own sprint
    // selector — they follow the parent's sprint per
    // peisear-feature-spec-v2.1 §8.5. The sprint membership is
    // still visible on the detail page (rendered in the meta
    // row up top), so the user can see what sprint they're in;
    // they just can't change it from this page. To re-sprint
    // a sub-issue, the user changes the parent's sprint
    // (which propagates).
    let show_sprint_picker = has_sprint_options && issue.is_top_level();

    // Phase C PR1: sub-issue card. Top-level issues with no
    // children get a "+ Add sub-issue" affordance; ones with
    // children get the list. Sub-issues themselves don't show
    // this section at all (1-level rule means they can't have
    // children).
    let new_sub_issue_href = format!(
        "/projects/{}/issues/{}/sub-issues/new",
        project.id, issue.id
    );
    let sub_issues_card = if issue.is_top_level() {
        Some(view! {
            <section class="card bg-base-100 border border-base-300 shadow-sm mt-4"
                     aria-label=t(MessageKey::SubIssuesLabel)>
                <div class="card-body py-3">
                    <div class="flex items-center justify-between mb-2">
                        <h2 class="text-sm font-medium">{t(MessageKey::SubIssuesLabel)}</h2>
                        // `PERM-002`: the sub-issues list itself stays
                        // visible regardless (`RFC 035` §2's "its
                        // sub-issues" must still render); only this
                        // link into a form the route would refuse
                        // needs gating.
                        {can_write.then(|| view! {
                            <a href=new_sub_issue_href class=grow("btn btn-ghost btn-xs")>
                                {t(MessageKey::AddSubIssueLink)}
                            </a>
                        })}
                    </div>
                    {if sub_issues.is_empty() {
                        // `TYPE-003` (`§10.60`): kept as information
                        // (removal considered -- this both explains the
                        // empty state and tells a reader what a
                        // sub-issue is for, which the "+ Add sub-issue"
                        // link alone does not), raised to `text-sm`.
                        // Measured cost +16px at 390, +8px at 1280 --
                        // same line count at both sizes (this message
                        // already wraps across several lines at
                        // `text-xs`), just taller, no new wrapped line.
                        view! {
                            <p class="text-sm italic text-base-content/70">
                                {t(MessageKey::SubIssuesEmptyMessage)}
                            </p>
                        }.into_any()
                    } else {
                        let project_id_for_links = project.id.clone();
                        view! {
                            <ul class="divide-y divide-base-200">
                                {sub_issues.into_iter().map(|si| {
                                    let detail_href = format!(
                                        "/projects/{}/issues/{}",
                                        project_id_for_links, si.id
                                    );
                                    let status_badge_class = format!(
                                        "badge badge-xs {}",
                                        match si.status {
                                            IssueStatus::Open => "badge-ghost",
                                            IssueStatus::InProgress => "badge-primary",
                                            IssueStatus::Done => "badge-success",
                                        }
                                    );
                                    let status_label = t(MessageKey::IssueStatusName {
                                        label: si.status.to_i18n_label(),
                                    });
                                    let aria = t(MessageKey::SubIssueAriaLabel {
                                        title: si.title.clone(),
                                        status: si.status.to_i18n_label(),
                                    });
                                    view! {
                                        <li class="py-2 flex items-center gap-2"
                                            aria-label=aria>
                                            <span class=status_badge_class>
                                                {status_label}
                                            </span>
                                            <a href=detail_href class=grow_text("text-sm hover:underline flex-1")>
                                                {si.title}
                                            </a>
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        }.into_any()
                    }}
                </div>
            </section>
        })
    } else {
        None
    };

    // `COM-002` (`RFC 034` §2.3): a fourth card, the shape
    // `sub_issues_card` above already has, placed below it per the
    // RFC's own ordering. The list renders for every reader
    // (`FR-COM-001`: reading needs only read access, "no second
    // rule"); only the write form below it is `can_write`-gated,
    // the same split `sub_issues_card`'s own "+ Add sub-issue" link
    // uses.
    let comments_action = format!("/projects/{}/issues/{}/comments", project.id, issue.id);
    // `COM-003` `§4`, round 2: the removal control renders only on
    // the actor's own comments *and* only when they can still write
    // this project -- `can_write` alone, gated on authorship alone,
    // disagreed with the route for a demoted author (a team member
    // who comments, then is demoted to `Viewer`): the control still
    // rendered, and both methods still answered `403`, a dead control
    // `PERM-002`'s own "a control that refuses is worse than no
    // control" already named. Compared here, from data the page
    // already has -- `user` is this request's own actor -- rather
    // than a storage call inside the component.
    let current_user_id = user.id.clone();
    let comment_list = if comments.is_empty() {
        view! {
            <p class="text-sm italic text-base-content/70">
                {t(MessageKey::CommentsEmptyMessage)}
            </p>
        }
        .into_any()
    } else {
        view! {
            // `LAYOUT-004` shape A, found by measurement, not assumed:
            // `.card-body` is `display:flex; flex-direction:column`
            // (daisyUI), so this `<ul>` is itself a flex item --
            // without `min-w-0` an unbreakable run inside a comment's
            // body set its min-content width and overflowed the card
            // sideways at 320/390px (planted and measured directly,
            // not read from source: see the review-request report).
            // `break-words` alone on the `<p>` below is the no-op half
            // of the pair without this.
            <ul class="divide-y divide-base-200 min-w-0">
                {comments.into_iter().map(|c| {
                    let instant = c.created_at.format("%Y-%m-%d %H:%M").to_string();
                    let aria = t(MessageKey::CommentAriaLabel {
                        author: c.author_display_name.clone(),
                        instant: instant.clone(),
                    });
                    let delete_control = (can_write && c.author_id == current_user_id).then(|| {
                        let href = format!(
                            "/projects/{}/issues/{}/comments/{}/delete",
                            project.id, issue.id, c.id
                        );
                        let delete_aria = t(MessageKey::DeleteCommentAriaLabel {
                            author: c.author_display_name.clone(),
                            instant: instant.clone(),
                        });
                        view! {
                            <div class="mt-1">
                                <a href=href aria-label=delete_aria
                                   class=grow_text("text-xs link link-hover")>
                                    {t(MessageKey::DeleteButton)}
                                </a>
                            </div>
                        }
                    });
                    // `QST-003` (`RFC 050` D5): identifiable as a
                    // question, distinguishable by wording alone --
                    // one plain, neutral badge for all three states,
                    // never a severity palette (`D6`: this is not an
                    // indicator).
                    let question_badge = match c.question_state.as_deref() {
                        Some("asked") => Some(t(MessageKey::QuestionAskedLabel)),
                        Some("answered") => Some(t(MessageKey::QuestionAnsweredLabel)),
                        Some("withdrawn") => Some(t(MessageKey::QuestionWithdrawnLabel)),
                        _ => None,
                    }
                    .map(|label| {
                        view! {
                            <span class="badge badge-ghost badge-sm ml-2">{label}</span>
                        }
                    });
                    // `QST-002` `D2`: reused permission is
                    // `can_write` alone, with no author comparison --
                    // strictly wider than [`delete_control`]'s own
                    // gate above, and only while the question is
                    // still open (`transition`'s own guard refuses
                    // either route once it is not).
                    let question_actions =
                        (can_write && c.question_state.as_deref() == Some("asked")).then(|| {
                            let answer_action = format!(
                                "/projects/{}/issues/{}/comments/{}/answer",
                                project.id, issue.id, c.id
                            );
                            let withdraw_action = format!(
                                "/projects/{}/issues/{}/comments/{}/withdraw",
                                project.id, issue.id, c.id
                            );
                            let answer_aria = t(MessageKey::AnswerQuestionAriaLabel {
                                author: c.author_display_name.clone(),
                                instant: instant.clone(),
                            });
                            let withdraw_aria = t(MessageKey::WithdrawQuestionAriaLabel {
                                author: c.author_display_name.clone(),
                                instant: instant.clone(),
                            });
                            view! {
                                <div class="mt-1 flex gap-3">
                                    <form method="post" action=answer_action>
                                        <button type="submit" aria-label=answer_aria
                                                class=grow_text("text-xs link link-hover")>
                                            {t(MessageKey::AnswerQuestionButton)}
                                        </button>
                                    </form>
                                    <form method="post" action=withdraw_action>
                                        <button type="submit" aria-label=withdraw_aria
                                                class=grow_text("text-xs link link-hover")>
                                            {t(MessageKey::WithdrawQuestionButton)}
                                        </button>
                                    </form>
                                </div>
                            }
                        });
                    view! {
                        <li class="py-2" aria-label=aria>
                            // `LAYOUT-004` shape A: this row is a flex
                            // item itself, so the display name needs
                            // both `min-w-0` and `break-words` -- an
                            // author name with no soft-wrap
                            // opportunity (measured directly: a
                            // fixture display name, no `min-w-0`,
                            // overflowed the page at 320/390px before
                            // this).
                            <div class="flex items-baseline gap-2 text-xs text-base-content/70">
                                <span class="font-medium min-w-0 break-words">{c.author_display_name}</span>
                                <span class="shrink-0">{instant}</span>
                                {question_badge}
                            </div>
                            <p class="text-sm break-words">{c.body}</p>
                            {delete_control}
                            {question_actions}
                        </li>
                    }
                }).collect_view()}
            </ul>
        }
        .into_any()
    };
    // `COM-002` round 2 observation, taken: hidden in edit mode. No
    // other write *form* sits beside the edit form; posting a
    // comment from there would discard unsaved edits to the 303, the
    // same hazard the sub-issue link already reaches but with no
    // reason to add a second trigger for it on a form this unit
    // itself introduces. The list above still renders -- reading
    // stays available while editing.
    let comment_form = (can_write && !editing).then(|| {
        let error_block = comment_error.map(|msg| {
            view! {
                <div role="alert" class="alert alert-warning text-sm mt-3">
                    <span>{msg}</span>
                </div>
            }
        });
        view! {
            <form method="post" action=comments_action class="mt-3">
                <label class="form-control w-full">
                    <div class="label py-1">
                        <span class="label-text text-sm">{t(MessageKey::CommentBodyFieldLabel)}</span>
                    </div>
                    <textarea name="body" maxlength="10000" rows="3"
                              class=grow("textarea textarea-bordered textarea-sm w-full")>
                        {comment_draft}
                    </textarea>
                </label>
                {error_block}
                <div class="card-actions items-center justify-between mt-2">
                    // `QST-002` (`RFC 050` D3): the one explicit
                    // action that asks a comment as a question --
                    // nothing downstream infers this from the body.
                    <label class=grow("inline-flex items-center gap-2 text-sm cursor-pointer")>
                        <input type="checkbox" name="is_question" value="true" class="checkbox"/>
                        <span>{t(MessageKey::AskQuestionCheckboxLabel)}</span>
                    </label>
                    <button type="submit" class=grow("btn btn-primary btn-sm")>
                        {t(MessageKey::PostCommentButton)}
                    </button>
                </div>
            </form>
        }
    });
    let comments_card = view! {
        <section class="card bg-base-100 border border-base-300 shadow-sm mt-4 min-w-0"
                 aria-label=t(MessageKey::CommentsSectionHeading)>
            <div class="card-body py-3 min-w-0">
                <h2 class="text-sm font-medium mb-2">{t(MessageKey::CommentsSectionHeading)}</h2>
                {comment_list}
                {comment_form}
            </div>
        </section>
    };

    let sprint_card = show_sprint_picker.then(|| view! {
        <section class="card bg-base-100 border border-base-300 shadow-sm mt-4"
                 aria-label=t(MessageKey::SprintAssignmentLabel)>
            <div class="card-body py-3">
                <form method="post" action=sprint_action
                      class="flex items-center gap-2 flex-wrap">
                    <label class="text-sm font-medium" for="sprint-select">{t(MessageKey::SprintFieldLabel)}</label>
                    <select id="sprint-select" name="sprint_id"
                            class=grow("select select-bordered select-sm flex-1 min-w-[14rem]")
                            aria-label=t(MessageKey::SprintSelectAriaLabel)>
                        <option value="" selected=no_sprint_selected>{t(MessageKey::NoSprintOption)}</option>
                        {sprint_options_view}
                    </select>
                    <button type="submit" class=grow("btn btn-ghost btn-sm")>{t(MessageKey::SaveButton)}</button>
                </form>
                // `TYPE-003` (`§10.60`): raised to `text-sm`. Measured
                // cost +16px at 390, +8px at 1280 -- same line count at
                // both sizes, just taller.
                <p class="text-sm text-base-content/70 mt-1">
                    {t(MessageKey::SprintAssignmentHelperText)}
                </p>
            </div>
        </section>
    });

    // Phase C PR1: parent-aware breadcrumb.
    // For sub-issues, insert the parent issue as a link
    // between the project and the current issue. The user
    // sees "Projects / FooProject / Parent Title / This sub-
    // issue" and can navigate up either to the project or to
    // the parent.
    let breadcrumb_items = {
        let mut items = vec![
            super::breadcrumb::BreadcrumbItem::link(
                t(MessageKey::ProjectsSectionName),
                "/projects",
            ),
            super::breadcrumb::BreadcrumbItem::link(
                project_name_for_breadcrumb,
                project_href_for_breadcrumb.clone(),
            ),
        ];
        if let Some(parent) = &parent_issue {
            let parent_href = format!("/projects/{}/issues/{}", project.id, parent.id);
            items.push(super::breadcrumb::BreadcrumbItem::link(
                parent.title.clone(),
                parent_href,
            ));
        }
        items.push(super::breadcrumb::BreadcrumbItem::current(
            issue_title_for_breadcrumb,
        ));
        items
    };

    view! {
        <AppShell title=title user=user flash=flash unread_count=unread_count>
            <div class="max-w-3xl mx-auto">
                {super::breadcrumb::render_breadcrumb(breadcrumb_items)}
                {super::breadcrumb::render_back_link(
                    NavSection::Issues,
                    project_href_for_breadcrumb,
                )}
                {body}
                {move_card}
                {sub_issues_card}
                {comments_card}
                {sprint_card}
            </div>
        </AppShell>
    }
}

#[component]
fn IssueEditForm(
    submit_action: String,
    issue: Issue,
    issue_href: String,
    priorities: Vec<Priority>,
    statuses: Vec<IssueStatus>,
    assignees: Vec<AssigneeOption>,
    workload: Vec<UserLoad>,
) -> impl IntoView {
    let current_status = issue.status.as_str();
    let current_priority = issue.priority.as_str();
    let current_effort = issue.effort;
    let current_assignee_id = issue.assignee_id.clone();
    let title_value = issue.title.clone();
    let description = issue.description.clone();
    // CAL-001 (RFC 002): `datetime-local` wants `YYYY-MM-DDTHH:MM`.
    // Empty string when unset renders an empty input, not "0000-...".
    let planned_start_value = issue
        .planned_start_at
        .map(|d| d.format("%Y-%m-%dT%H:%M").to_string())
        .unwrap_or_default();
    let planned_end_value = issue
        .planned_end_at
        .map(|d| d.format("%Y-%m-%dT%H:%M").to_string())
        .unwrap_or_default();
    // RFC3339 captured at render time. The handler verifies
    // this against the issue's current `updated_at` per
    // peisear-feature-spec-v2.1 §21.4 and rejects with 409 if
    // someone else has saved an edit between this render and
    // the form submission.
    let client_updated_at = issue.updated_at.to_rfc3339();

    view! {
        <div class="card bg-base-100 border border-base-300 shadow-sm">
            <form method="post" action=submit_action class="card-body gap-3">
                // Optimistic-lock guard. If a concurrent edit
                // lands first, this stale value triggers the
                // 409 conflict path. See §21.4.
                <input type="hidden" name="client_updated_at" value=client_updated_at/>

                <label class="form-control w-full">
                    <div class="label py-1"><span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Title })}</span></div>
                    <input type="text" name="title" required=true maxlength="200"
                           value=title_value
                           class=grow("input input-bordered input-sm w-full")/>
                </label>

                <label class="form-control w-full">
                    <div class="label py-1"><span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Description })}</span></div>
                    // `TYPE-003`: raised to `text-sm`, same reasoning
                    // as the new-issue form's own description field.
                    // This box is `rows="8"`, not `6` -- measured
                    // separately: box height +32px (not +24px),
                    // matching the larger row count at the same
                    // 16px->20px line-height ratio; the same ~14%
                    // characters-per-line cost applies, independent of
                    // row count.
                    <textarea name="description" rows="8" maxlength="10000"
                              class=grow("textarea textarea-bordered textarea-sm w-full font-mono text-sm")>
                        {description}
                    </textarea>
                </label>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <label class="form-control w-full">
                        <div class="label py-1"><span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Status })}</span></div>
                        <select name="status" class=grow("select select-bordered select-sm w-full")>
                            {statuses.into_iter().map(|s| {
                                let selected = s.as_str() == current_status;
                                let label = t(MessageKey::IssueStatusName { label: s.to_i18n_label() });
                                view! {
                                    <option value=s.as_str() selected=selected>{label}</option>
                                }
                            }).collect_view()}
                        </select>
                    </label>

                    <label class="form-control w-full">
                        <div class="label py-1"><span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Priority })}</span></div>
                        <select name="priority" class=grow("select select-bordered select-sm w-full")>
                            {priorities.into_iter().map(|p| {
                                let selected = p.as_str() == current_priority;
                                let label = t(MessageKey::PriorityName { label: p.to_i18n_label() });
                                view! {
                                    <option value=p.as_str() selected=selected>{label}</option>
                                }
                            }).collect_view()}
                        </select>
                    </label>

                    <label class="form-control w-full">
                        <div class="label py-1">
                            <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::EffortPoints })}</span>
                            // `TYPE-003`: the third of the three
                            // `StoryPointsHint` sites -- see the
                            // new-issue form's own comment.
                            <span class="label-text-alt text-sm opacity-70">{t(MessageKey::StoryPointsHint)}</span>
                        </div>
                        <select name="effort" class=grow("select select-bordered select-sm w-full")>
                            <option value="" selected=current_effort.is_none()>{t(MessageKey::NoValuePlaceholder)}</option>
                            {peisear_core::EFFORT_PRESETS.iter().map(|n| {
                                let selected = current_effort == Some(*n);
                                view! {
                                    <option value=n.to_string() selected=selected>{n.to_string()}</option>
                                }
                            }).collect_view()}
                            // If the issue has a non-preset effort value, render
                            // an extra <option> so the form preserves it instead
                            // of silently coercing it to "—" on save.
                            {match current_effort {
                                Some(n) if !peisear_core::EFFORT_PRESETS.contains(&n) => {
                                    Some(view! {
                                        <option value=n.to_string() selected=true>
                                            {n.to_string()}
                                        </option>
                                    })
                                }
                                _ => None,
                            }}
                        </select>
                    </label>

                    <label class="form-control w-full">
                        <div class="label py-1">
                            <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::Assignee })}</span>
                        </div>
                        <select name="assignee_id" class=grow("select select-bordered select-sm w-full")>
                            <option value="" selected=current_assignee_id.is_none()>{t(MessageKey::NoValuePlaceholder)}</option>
                            {assignees.into_iter().map(|a| {
                                let selected = current_assignee_id.as_deref() == Some(a.id.as_str());
                                view! {
                                    <option value=a.id selected=selected>{a.display_name}</option>
                                }
                            }).collect_view()}
                        </select>
                    </label>
                    <label class="form-control w-full">
                        <div class="label py-1">
                            <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::PlannedStartDate })}</span>
                        </div>
                        <input type="datetime-local" name="planned_start_at"
                               value=planned_start_value
                               class=grow("input input-bordered input-sm w-full")/>
                    </label>

                    <label class="form-control w-full">
                        <div class="label py-1">
                            <span class="label-text text-sm">{t(MessageKey::FieldLabel { field: Field::PlannedEndDate })}</span>
                        </div>
                        <input type="datetime-local" name="planned_end_at"
                               value=planned_end_value
                               class=grow("input input-bordered input-sm w-full")/>
                    </label>
                </div>

                <WorkloadHint workload=workload/>

                <div class="card-actions justify-end mt-2">
                    <a href=issue_href class=grow("btn btn-ghost btn-sm")>{t(MessageKey::CancelButton)}</a>
                    <button type="submit" class=grow("btn btn-primary btn-sm")>{t(MessageKey::SaveButton)}</button>
                </div>
            </form>
        </div>
    }
}

#[component]
fn IssueView(
    issue: Issue,
    assignees: Vec<AssigneeOption>,
    edit_href: String,
    delete_href: String,
    status_form_action: String,
    /// `PERM-002` (`RFC 035` §3): gates `edit_href`/`delete_href` and
    /// the status form; the issue, its description, and its status
    /// as a *value* render regardless.
    can_write: bool,
) -> impl IntoView {
    let pri_class = format!("badge badge-sm {}", issue.priority.badge_class());
    let created = issue.created_at.format("%Y-%m-%d %H:%M").to_string();
    let updated = issue.updated_at.format("%Y-%m-%d %H:%M").to_string();
    let status_client_updated_at = issue.updated_at.to_rfc3339();
    let current_status = issue.status;
    let status_readonly_label = t(MessageKey::IssueStatusName {
        label: current_status.to_i18n_label(),
    });
    let status_readonly_class = format!(
        "badge badge-sm {}",
        match current_status {
            IssueStatus::Open => "badge-ghost",
            IssueStatus::InProgress => "badge-primary",
            IssueStatus::Done => "badge-success",
        }
    );
    let has_desc = !issue.description.is_empty();
    let description = issue.description.clone();
    let assignee_node = issue.assignee_id.as_ref().map(|aid| {
        let name = assignee_label(aid, &assignees).to_string();
        view! {
            // `LAYOUT-011` shape C (`components.rs`): a badge is `inline-flex`, so it
            // takes its width from the name's min-content. Measured: `min-w-0` and
            // `max-w-full` each leave 53px/18px of overflow; `wrap-anywhere` clears
            // it; and it needs `h-auto` (the badge's fixed 1rem height would let
            // a wrapped name spill out of the pill); without vertical padding a one-line badge is the same 1rem as before.
            <span class="badge badge-sm badge-ghost wrap-anywhere h-auto" title=t(MessageKey::FieldLabel { field: Field::Assignee })>
                {name}
            </span>
        }
    });

    view! {
        // `LAYOUT-009` (`§10.27`): same header shape as sprint detail's,
        // same fix. `shrink-0` on the actions below stays — with
        // `flex-wrap` it is what makes them drop whole rather than
        // squeeze, and the 44px floor forbids squeezing them.
        <div class="flex flex-wrap items-start justify-between gap-3 mb-3">
            // `LAYOUT-004` shape A — see the "two shapes, two remedies"
            // note in `components.rs`. The flex item here is the `<h1>`
            // itself (confirmed by injection, not assumed): without
            // `min-w-0` an unbreakable run in the title sets its
            // min-content width and pushes Edit/Delete off the page.
            <h1 class="text-xl font-semibold tracking-tight min-w-0 break-words">{issue.title}</h1>
            // `PERM-002` (`RFC 035` §3): a refused actor sees neither
            // link into a form the route would refuse to accept.
            {can_write.then(|| view! {
                <div class="flex gap-2 shrink-0">
                    <a href=edit_href.clone() class=grow("btn btn-ghost btn-sm")>{t(MessageKey::EditWord)}</a>
                    // `CLR-001`: `text-error` dropped. This page's own
                    // background is `base-200` (confirmed by render, not
                    // assumed `base-100`), so the real move is 2.50:1 ->
                    // 14.01:1 (series `064` README §1's own table), not
                    // the headline 3.08:1/17.21:1 figure measured against
                    // `base-100`. This link only reaches the confirmation
                    // interstitial (`confirmation.rs`), which already
                    // carries the warning properly: a solid `btn-error`
                    // at 6.83:1. The colour on the way in was decoration
                    // failing contrast while the step that commits was
                    // already correct. Hover/focus: same `.btn-ghost`/
                    // `.btn:focus-visible` reasoning as `layout.rs:417`'s
                    // own comment -- the measured hover composite on this
                    // page's own `base-200` background reads 14.05:1.
                    <a href=delete_href class=grow("btn btn-ghost btn-sm")>
                        {t(MessageKey::DeleteButton)}
                    </a>
                </div>
            })}
        </div>

        // `STATUS-001` (RFC 004a step 1): status segment control.
        // Three mutually-exclusive segments (Open / In Progress /
        // Done), with the current status highlighted. A real
        // `<form>` posting the clicked segment's status — no click
        // handler, no script, works with scripting disabled
        // (`DEC-021`, umbrella requirement 0). Step 2 (in-place
        // update, undo toast) is its own handoff.
        //
        // Visually: the active segment uses `btn-primary` so it
        // stands out against the inactive `btn-ghost` siblings.
        //
        // Accessibility: the wrapping div carries `role="group"` +
        // `aria-label`, and each segment is a button with
        // `aria-pressed` reflecting whether it matches the current
        // status — unchanged from the display-only version. Screen
        // readers announce "Open, pressed; In Progress, not
        // pressed; Done, not pressed" so the segmented semantics
        // carry through. `tabindex="-1"` and `cursor-default` are
        // gone: clicking a segment is no longer a no-op, so nothing
        // should say it is.
        // `class="js-status-form"` and the two `data-*` attributes are
        // `dm.js`'s hook (`STATUS-002`) — see the identical note on the
        // list view's per-row form.
        {if can_write {
            view! {
                <form method="post" action=status_form_action
                      class="js-status-form"
                      data-project-id=issue.project_id.clone()
                      data-issue-id=issue.id.clone()>
                    <input type="hidden" name="client_updated_at" value=status_client_updated_at/>
                    <div class="join mb-3" role="group" aria-label=t(MessageKey::IssueStatusAriaLabel)>
                        {IssueStatus::all().into_iter().map(|s| {
                            let is_current = s == current_status;
                            let pressed = if is_current { "true" } else { "false" };
                            let cls = grow(if is_current {
                                "join-item btn btn-sm btn-primary"
                            } else {
                                "join-item btn btn-sm btn-ghost"
                            });
                            let label = t(MessageKey::IssueStatusName { label: s.to_i18n_label() });
                            view! {
                                <button type="submit"
                                        name="status"
                                        value=s.as_str()
                                        class=cls
                                        aria-pressed=pressed>
                                    {label}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </form>
            }.into_any()
        } else {
            // `PERM-002`: "its status as a *value*" must still
            // render with the form hidden.
            view! {
                <div class="mb-3">
                    <span class=status_readonly_class>{status_readonly_label}</span>
                </div>
            }.into_any()
        }}

        // Same ids, same pattern as the board/list surfaces' regions
        // (see `ProjectDetailPage`) — `dm.js` announces into them on an
        // in-place status change (`STATUS-002`), polite on success,
        // assertive on conflict/unavailable (`QA-011` §2,
        // `NFR-A11Y-008`).
        <div id="status-announcements" role="status" class="text-sm text-base-content/70 mb-2 empty:hidden"></div>
        <div id="status-announcements-assertive" role="alert" class="text-sm text-base-content/70 mb-2 empty:hidden"></div>
        {render_status_enhancement_assets()}

        // `TYPE-003` (`§10.60`): raised to `text-sm`. Unlike the
        // board card's own metadata row (which carries the same shape
        // but measured zero cost), this row holds more content
        // (priority, effort, assignee, two dot separators, created and
        // updated dates) and the extra height moves: a real new
        // wrapped line, confirmed directly -- 3 lines -> 4 at 390 in
        // one fixture (height +6px there), and up to +32px at 390 with
        // longer assignee/date text in a second, richer fixture; at
        // 1280 it stayed flat in the simpler case and gained one line
        // (+2px) in the richer one. Accepted rather than hidden: the
        // range is real and content-dependent, not a single clean
        // number, and every item in this row is information a reader
        // of their own issue is expected to want.
        <div class="flex flex-wrap items-center gap-2 text-sm text-base-content/70 mb-4">
            <span class=pri_class>{t(MessageKey::PriorityName { label: issue.priority.to_i18n_label() })}</span>
            {issue.effort.map(|e| {
                let label = t(MessageKey::PointsValue { points: e });
                view! {
                    <span class="badge badge-sm badge-outline" title=t(MessageKey::EffortEstimateTooltip)>
                        {label}
                    </span>
                }
            })}
            {assignee_node}
            <span>"·"</span>
            <span>{t(MessageKey::CreatedAt { formatted: created })}</span>
            <span>"·"</span>
            <span>{t(MessageKey::UpdatedAt { formatted: updated })}</span>
        </div>

        <div class="card bg-base-100 border border-base-300 shadow-sm">
            <div class="card-body">
                {if has_desc {
                    view! {
                        <pre class="whitespace-pre-wrap break-words font-sans text-sm leading-relaxed">
                            {description}
                        </pre>
                    }.into_any()
                } else {
                    view! {
                        <p class="text-sm italic text-base-content/70">{t(MessageKey::NoDescriptionProvided)}</p>
                    }.into_any()
                }}
            </div>
        </div>
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_project_detail(
    user: CurrentUser,
    project: Project,
    columns: Vec<Column>,
    view_mode: String,
    all_issues: Vec<Issue>,
    assignees: Vec<AssigneeOption>,
    workload: Vec<UserLoad>,
    health: ProjectHealthReport,
    flash: Option<String>,
    // Phase A Step 3 (v2.1 §4.4): the currently-active filter
    // and sort, computed by the handler from URL params merged
    // with server-saved defaults. Empty string means "no
    // constraint" — the UI dropdown shows that as the default
    // option.
    active_status: String,
    active_assignee: String,
    active_sort: String,
    unread_count: i64,
    // `PERM-002` (`RFC 035` §3): whether this actor may write this
    // project's content, computed by the handler via the same
    // helper `PERM-001`'s route-level check applies — this route is
    // a plain read, reachable by anyone who can see the project.
    can_write: bool,
) -> Html<String> {
    super::render_to_html(move || {
        view! {
            <ProjectDetailPage
                user=user
                project=project
                columns=columns
                view_mode=view_mode
                all_issues=all_issues
                assignees=assignees
                workload=workload
                health=health
                flash=flash
                active_status=active_status
                active_assignee=active_assignee
                active_sort=active_sort
                unread_count=unread_count
                can_write=can_write
            />
        }
    })
}

/// `HLT-001` (RFC 008 §1, §2.4): the basis route's page. Renders
/// exactly the issue set a caller (`handlers::issues::health_
/// indicator_basis`) already resolved and access-checked — no
/// further filtering or authorization happens here.
pub fn render_health_indicator_basis(
    user: CurrentUser,
    project: Project,
    kind: peisear_core::project_health::IndicatorKind,
    issues: Vec<Issue>,
    unread_count: i64,
) -> Html<String> {
    super::render_to_html(move || {
        view! {
            <HealthIndicatorBasisPage user=user project=project kind=kind issues=issues unread_count=unread_count/>
        }
    })
}

#[component]
fn HealthIndicatorBasisPage(
    user: CurrentUser,
    project: Project,
    kind: peisear_core::project_health::IndicatorKind,
    issues: Vec<Issue>,
    unread_count: i64,
) -> impl IntoView {
    let title = t(MessageKey::IndicatorBasisPageTitle {
        label: kind.to_i18n_label(),
    });
    let back_link = format!("/projects/{}", project.id);
    let table_aria = t(MessageKey::IndicatorBasisAriaLabel {
        label: kind.to_i18n_label(),
    });
    let has = !issues.is_empty();
    let rows = issues
        .into_iter()
        .map(|issue| {
            let href = format!("/projects/{}/issues/{}", project.id, issue.id);
            let status_label = t(MessageKey::IssueStatusName {
                label: issue.status.to_i18n_label(),
            });
            let status_class = match issue.status {
                IssueStatus::Done => "badge badge-xs badge-outline",
                IssueStatus::InProgress => "badge badge-xs badge-primary",
                IssueStatus::Open => "badge badge-xs badge-ghost",
            };
            view! {
                <tr>
                    <td><a href=href class=grow("link link-hover inline-flex items-center")>{issue.title}</a></td>
                    <td><span class=status_class>{status_label}</span></td>
                </tr>
            }
        })
        .collect_view();

    view! {
        <AppShell title=title.clone() user=user flash=None unread_count=unread_count>
            <div class="max-w-2xl mx-auto">
                <div class="breadcrumbs text-sm mb-2"><ul>
                    <li><a href="/projects" class=grow_text("")>{t(MessageKey::ProjectsSectionName)}</a></li>
                    <li><a href=back_link class=grow_text("")>{project.name}</a></li>
                    <li>{title.clone()}</li>
                </ul></div>

                <h1 class="text-xl font-semibold mb-4">{title}</h1>

                {(!has).then(|| view! {
                    <p class="text-sm text-base-content/70 italic">
                        {t(MessageKey::IndicatorBasisEmptyMessage)}
                    </p>
                })}
                {has.then(|| view! {
                    <div class="overflow-x-auto">
                        <table class="table table-sm" aria-label=table_aria>
                            <thead><tr>
                                <th>{t(MessageKey::FieldLabel { field: Field::Title })}</th>
                                <th>{t(MessageKey::FieldLabel { field: Field::Status })}</th>
                            </tr></thead>
                            <tbody>{rows}</tbody>
                        </table>
                    </div>
                })}
            </div>
        </AppShell>
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_issue_new(
    user: CurrentUser,
    project: Project,
    priorities: Vec<Priority>,
    statuses: Vec<IssueStatus>,
    assignees: Vec<AssigneeOption>,
    workload: Vec<UserLoad>,
    flash: Option<String>,
    unread_count: i64,
) -> Html<String> {
    super::render_to_html(move || {
        view! {
            <IssueNewPage
                user=user
                project=project
                priorities=priorities
                statuses=statuses
                assignees=assignees
                workload=workload
                flash=flash
                unread_count=unread_count
            />
        }
    })
}

/// Render the sub-issue creation form (Phase C PR1). Wrapper
/// around [`SubIssueNewPage`] that supplies the priority and
/// status enum lists from `peisear_core` defaults — handlers
/// don't need to know about those.
pub fn render_new_sub_issue_form(
    user: CurrentUser,
    project: Project,
    parent: Issue,
    assignees: Vec<AssigneeOption>,
    unread_count: i64,
) -> Html<String> {
    super::render_to_html(move || {
        view! {
            <SubIssueNewPage
                user=user
                project=project
                parent=parent
                priorities=Priority::all().to_vec()
                statuses=IssueStatus::all().to_vec()
                assignees=assignees
                flash=None
                unread_count=unread_count
            />
        }
    })
}

/// Everything the issue detail page needs to render, grouped so
/// `render_issue_detail` takes one parameter instead of thirteen
/// (`clippy::too_many_arguments`, DEV-008). Internal to this crate —
/// callers are handlers in the same crate, so it stays `pub(crate)`
/// rather than exported.
pub(crate) struct IssueDetailView {
    pub user: CurrentUser,
    pub project: Project,
    pub issue: Issue,
    pub priorities: Vec<Priority>,
    pub statuses: Vec<IssueStatus>,
    pub assignees: Vec<AssigneeOption>,
    pub workload: Vec<UserLoad>,
    /// Sprints in the project's team that the user can pick
    /// from. Empty vec when the project is personal (no team)
    /// or the team has no `planned`/`active` sprints.
    pub sprint_options: Vec<(String, String)>,
    /// The sprint id this issue is currently in, if any.
    pub current_sprint_id: Option<String>,
    /// Sub-issues of this issue (Phase C PR1). Always empty for
    /// sub-issues themselves (one-level rule); may be empty for
    /// top-level issues that haven't been broken down yet.
    pub sub_issues: Vec<Issue>,
    /// The parent issue if this row is a sub-issue. Used for
    /// breadcrumb context.
    pub parent_issue: Option<Issue>,
    pub flash: Option<String>,
    pub editing: bool,
    /// `CAL-004`: the move control's day options and the calendar
    /// state a Move returns to. Built by the handler (the same
    /// "shape data before handing it to a renderer" split
    /// `handlers::calendar` already follows) so this component only
    /// lays out what it's given.
    pub move_context: ScheduleMoveContext,
    pub unread_count: i64,
    /// `PERM-002` (`RFC 035` §3): whether this actor may write this
    /// project's content, computed by the handler via the same
    /// helper `PERM-001`'s route-level check applies. Always `true`
    /// in edit mode (the route already proved it); detail mode
    /// passes the actual value, since it is reachable by anyone who
    /// can read the project.
    pub can_write: bool,
    /// `COM-002` (`RFC 034` §2.3): the conversation, oldest first,
    /// from `issue_comments::list_for_issue`. The author's display
    /// name is resolved by the handler (the same "shape data before
    /// handing it to a renderer" split `move_context` above already
    /// follows), not looked up here.
    pub comments: Vec<CommentView>,
    /// The comment form's textarea value. Empty on an ordinary visit;
    /// carries the submitted body back when a refusal re-renders this
    /// page (`RFC 034` `§7.4`'s form contract — a refusal must
    /// preserve what the user typed).
    pub comment_draft: String,
    /// Set only when a comment submission was just refused.
    pub comment_error: Option<String>,
}

/// One rendered comment. `author_display_name` and `body` are both
/// user data; `created_at` is formatted at render time, the same
/// convention `IssueView`'s own `created`/`updated` locals use.
/// `id` and `author_id` (`COM-003`) are plain structural data, not
/// shown directly -- `id` builds the per-comment delete route, and
/// `author_id` is what the renderer compares against the current
/// user's own id to decide whether that control renders at all
/// (`§4`: thread the comparison from data the page already has, no
/// storage call inside the component).
pub struct CommentView {
    pub id: String,
    pub author_id: String,
    pub author_display_name: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub body: String,
    /// `QST-001`/`QST-003`: `"asked"`, `"answered"`, `"withdrawn"`,
    /// or `None` for a comment that was never asked as a question —
    /// passed through from `issue_comments::IssueComment` unchanged,
    /// the same plain mapping every other field here already is.
    pub question_state: Option<String>,
}

/// See `IssueDetailView::move_context`. `CAL-005`: the target day is
/// a native date input, not bounded to any window — this struct now
/// carries only the return trip's own state (`FR-NAV-005`), the one
/// job this context always had that survives.
pub struct ScheduleMoveContext {
    /// Normalised `CalendarView::as_str()` value, carried as a hidden
    /// field so the POST rebuilds the exact return URL (`FR-NAV-005`)
    /// rather than accepting one as input.
    pub return_view: String,
    /// Normalised `YYYY-MM-DD` anchor, same reason.
    pub return_date: String,
    /// `"personal"` or `"project"` — which calendar surface to
    /// return to.
    pub return_surface: String,
}

pub(crate) fn render_issue_detail(view: IssueDetailView) -> Html<String> {
    super::render_to_html(move || {
        view! {
            <IssueDetailPage
                user=view.user
                project=view.project
                issue=view.issue
                priorities=view.priorities
                statuses=view.statuses
                assignees=view.assignees
                workload=view.workload
                sprint_options=view.sprint_options
                current_sprint_id=view.current_sprint_id
                sub_issues=view.sub_issues
                parent_issue=view.parent_issue
                flash=view.flash
                editing=view.editing
                move_context=view.move_context
                unread_count=view.unread_count
                can_write=view.can_write
                comments=view.comments
                comment_draft=view.comment_draft
                comment_error=view.comment_error
            />
        }
    })
}

#[cfg(test)]
mod health_headline_tests;
