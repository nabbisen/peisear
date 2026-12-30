//! The message key. Every user-visible string in peisear is, or will
//! be, a [`MessageKey`] variant plus typed parameters — never a
//! positional `{0}` and never prose composed inline at the call site
//! (`RFC 006` requirement 7; no concatenation, per the handoff).
//!
//! Seeded here with a small, real set of `AppError`/validation
//! messages (`peisear-web/src/error.rs`, `handlers/settings.rs`,
//! `handlers/issues.rs` as of 0.20.0) — the shortest, least ambiguous
//! copy in the system, per the handoff's guidance not to attempt
//! breadth in this unit. Converting the real call sites to use this
//! crate is out of scope here; that is handoff 4e.

/// The entity kinds `check_optimistic_lock` and its callers name in
/// conflict messages. Matches the documented set in
/// `peisear-web/src/error.rs`'s `OptimisticLockConflict` doc comment.
/// A closed, system-controlled vocabulary — not user data — so it is
/// exhaustively enumerable, unlike an issue title or display name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityKind {
    Issue,
    Project,
    Sprint,
    Team,
    CapacityPeriod,
    TeamMembership,
}

impl EntityKind {
    pub fn all() -> [EntityKind; 6] {
        [
            EntityKind::Issue,
            EntityKind::Project,
            EntityKind::Sprint,
            EntityKind::Team,
            EntityKind::CapacityPeriod,
            EntityKind::TeamMembership,
        ]
    }
}

/// A named form field. Closed and system-controlled for the same
/// reason as [`EntityKind`] — the field itself is a fixed property of
/// the form, not something a user typed.
///
/// `I18N-001` seeded this for validation messages
/// (`FieldRequired`/`FieldMustBePositiveInteger`) only; `I18N-005b`
/// widens it to standalone field labels
/// ([`MessageKey::FieldLabel`]) — a table row heading and a
/// validation message naming the same field are the same word
/// ("Effort" either way), so one enum renders both rather than two
/// enums risking the word drifting between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    EffortPoints,
    CapacityPoints,
    CloseDate,
    Title,
    Description,
    Status,
    Priority,
    Assignee,
    Name,
    /// `I18N-005c`: sprint start/end date, reused between the new-sprint
    /// and edit-sprint forms.
    StartDate,
    EndDate,
    /// A sprint's goal field, same two-form reuse as `StartDate`.
    Goal,
    /// A team member's role, reused between the invite form and the
    /// member table's column heading.
    Role,
    /// Reused between the invite-member form and the member table's
    /// column heading.
    Email,
    /// `PLAN-001`: the sprint plan page's backlog filter has no
    /// existing `Project` field to reuse — every prior project-scoped
    /// surface is nested under one project's own URL and never needed
    /// to name "project" as a filter facet the way a team-wide
    /// backlog does.
    Project,
    /// `CAL-001` (RFC 002): the issue edit form's two new
    /// `datetime-local` inputs. Distinct from `StartDate`/`EndDate`
    /// (which render bare "Start date"/"End date" for sprints)
    /// because the migration's trigger `RAISE` text and its
    /// `MessageKey` must agree word-for-word with these labels
    /// (handoff §2.3) — `"planned start date"`/`"planned end date"`
    /// are substrings of the labels below, not just conceptually
    /// related to them.
    PlannedStartDate,
    PlannedEndDate,
    /// `CAL-004`: the move control's day `<select>` — distinct from
    /// `PlannedStartDate` because this field never carries a time, only
    /// a day; the server computes both new timestamps from it (RFC
    /// 0015 §5's clause: nothing for a keyboard user to reconstruct).
    MoveTargetDate,
}

impl Field {
    pub fn all() -> [Field; 18] {
        [
            Field::EffortPoints,
            Field::CapacityPoints,
            Field::CloseDate,
            Field::Title,
            Field::Description,
            Field::Status,
            Field::Priority,
            Field::Assignee,
            Field::Name,
            Field::StartDate,
            Field::EndDate,
            Field::Goal,
            Field::Role,
            Field::Email,
            Field::Project,
            Field::PlannedStartDate,
            Field::PlannedEndDate,
            Field::MoveTargetDate,
        ]
    }
}

/// Which project-health indicator a message is about. Mirrors
/// `peisear_core::project_health::IndicatorKind` in shape — six
/// variants, same order — but is a distinct type, deliberately not
/// reused from `peisear-core`.
///
/// `peisear-i18n` is a leaf crate with no workspace dependencies
/// (`I18N-001` §4.1); `peisear-core` depends on it, never the
/// reverse (`I18N-002` §5.1). If this crate imported
/// `peisear_core::IndicatorKind` directly it would create exactly
/// the cycle that design forbids. `peisear-core`'s `summarize` and
/// `human_explanation`/`format_value` construct a value of *this*
/// type from their own `IndicatorKind` at the call site (see
/// `IndicatorKind::to_i18n_label` in `peisear-core`) when building a
/// `MessageKey`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndicatorLabel {
    Throughput,
    Staleness,
    Activity,
    BusFactor,
    LongStale,
    WipCompliance,
}

impl IndicatorLabel {
    pub fn all() -> [IndicatorLabel; 6] {
        [
            IndicatorLabel::Throughput,
            IndicatorLabel::Staleness,
            IndicatorLabel::Activity,
            IndicatorLabel::BusFactor,
            IndicatorLabel::LongStale,
            IndicatorLabel::WipCompliance,
        ]
    }
}

/// A destination `render_back_link` can name — our own copy, never user
/// data. The original `render_back_link(label: impl Into<String>, ...)` let
/// every caller pass a raw string, so "Projects" and "sprints" — the same
/// construct, the same screen family — drifted to different capitalisation
/// without the guard ever seeing either one. Shaped like [`IndicatorLabel`]
/// rather than kept as an open `String`: a `String` parameter carries user
/// data only, and a back-link's own words ("projects", "issues", "sprints")
/// are never that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavSection {
    Projects,
    Issues,
    Sprints,
    Teams,
}

impl NavSection {
    pub fn all() -> [NavSection; 4] {
        [
            NavSection::Projects,
            NavSection::Issues,
            NavSection::Sprints,
            NavSection::Teams,
        ]
    }
}

/// Which word `peisear_core::IssueStatus` renders as. Mirrors
/// `IssueStatus` in shape (three variants, same order) but is a
/// distinct type, for the same leaf-crate/no-cycle reason
/// [`IndicatorLabel`] is distinct from `IndicatorKind` — see that
/// type's doc comment. `IssueStatus::to_i18n_label` (`peisear-core`,
/// `I18N-005b`) is the conversion at the boundary; the absorbed
/// `IssueStatus::label()` this replaces is documented there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueStatusLabel {
    Open,
    InProgress,
    Done,
}

impl IssueStatusLabel {
    pub fn all() -> [IssueStatusLabel; 3] {
        [
            IssueStatusLabel::Open,
            IssueStatusLabel::InProgress,
            IssueStatusLabel::Done,
        ]
    }
}

/// Which word `peisear_core::Priority` renders as. See
/// [`IssueStatusLabel`]'s doc comment — same shape, same reason,
/// same handoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriorityLabel {
    Low,
    Medium,
    High,
    Urgent,
}

impl PriorityLabel {
    pub fn all() -> [PriorityLabel; 4] {
        [
            PriorityLabel::Low,
            PriorityLabel::Medium,
            PriorityLabel::High,
            PriorityLabel::Urgent,
        ]
    }
}

/// Which word `peisear_core::sprints::SprintStatus` renders as. See
/// [`IssueStatusLabel`]'s doc comment — same shape, same reason.
/// `SprintStatus::to_i18n_label` (`peisear-core`, `I18N-005c`) is the
/// conversion at the boundary, absorbing `SprintStatus::human_name()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SprintStatusLabel {
    Planned,
    Active,
    Completed,
}

impl SprintStatusLabel {
    pub fn all() -> [SprintStatusLabel; 3] {
        [
            SprintStatusLabel::Planned,
            SprintStatusLabel::Active,
            SprintStatusLabel::Completed,
        ]
    }
}

/// Which word `peisear_core::teams::TeamRole` renders as. See
/// [`IssueStatusLabel`]'s doc comment. `TeamRole::to_i18n_label`
/// (`peisear-core`, `I18N-005c`) absorbs `TeamRole::human_name()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamRoleLabel {
    Admin,
    Member,
    Viewer,
}

impl TeamRoleLabel {
    pub fn all() -> [TeamRoleLabel; 3] {
        [
            TeamRoleLabel::Admin,
            TeamRoleLabel::Member,
            TeamRoleLabel::Viewer,
        ]
    }
}

/// Which phrase `peisear_core::user_burnout::DriftDirection` renders
/// as. See [`IssueStatusLabel`]'s doc comment. `DriftDirection::to_i18n_label`
/// (`peisear-core`, `I18N-005d`) absorbs two local `match` statements
/// in `me.rs` — a short chip word and a longer "trending ..." phrase,
/// both keyed off this one enum via two different `MessageKey`s
/// ([`MessageKey::DriftDirectionWord`], the trend phrase composed
/// inline in [`MessageKey::DriftAriaLabel`]'s render arm).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriftDirectionLabel {
    Up,
    Down,
    Steady,
}

impl DriftDirectionLabel {
    pub fn all() -> [DriftDirectionLabel; 3] {
        [
            DriftDirectionLabel::Up,
            DriftDirectionLabel::Down,
            DriftDirectionLabel::Steady,
        ]
    }
}

/// Which word `peisear_core::notifications::kind::human_name` (a
/// free function over string constants, not a Rust enum — the
/// storage layer needs a comma-separated string, per that module's
/// own doc comment) renders as. `I18N-005d` absorbs the function;
/// unlike the enum-backed `*Label` types above, the string-id ->
/// label mapping lives in `peisear-web` (the boundary crossing
/// `peisear-core`'s `to_i18n_label()` methods normally do, but
/// `peisear-i18n` cannot depend on `peisear-core` to provide one, and
/// turning `kind`/`channel` into real enums would be an unrelated,
/// broader storage-layer refactor this handoff doesn't touch).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationKindLabel {
    BurnoutOverload,
    BurnoutStalled,
    ProjectTrendDecline,
}

impl NotificationKindLabel {
    pub fn all() -> [NotificationKindLabel; 3] {
        [
            NotificationKindLabel::BurnoutOverload,
            NotificationKindLabel::BurnoutStalled,
            NotificationKindLabel::ProjectTrendDecline,
        ]
    }
}

/// See [`NotificationKindLabel`]'s doc comment — same shape, same
/// reason, absorbing `peisear_core::notifications::channel::human_name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationChannelLabel {
    InApp,
    Email,
    Webhook,
}

impl NotificationChannelLabel {
    pub fn all() -> [NotificationChannelLabel; 3] {
        [
            NotificationChannelLabel::InApp,
            NotificationChannelLabel::Email,
            NotificationChannelLabel::Webhook,
        ]
    }
}

/// Which word `peisear_core::DisplayHealthState::to_i18n_label`
/// renders as. `I18N-006` §3: `glyph()` used to return this as its
/// second tuple element (`(symbol, word)`) alongside the non-language
/// symbol; the symbol stays in `peisear-core`, the word comes here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStateLabel {
    Insufficient,
    Good,
    Watch,
}

impl HealthStateLabel {
    pub fn all() -> [HealthStateLabel; 3] {
        [
            HealthStateLabel::Insufficient,
            HealthStateLabel::Good,
            HealthStateLabel::Watch,
        ]
    }
}

/// `CAL-002`'s three calendar view modes. Closed system vocabulary
/// (the URL's `?view=` parameter, not user data), same shape as
/// `HealthStateLabel` above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarViewLabel {
    Day,
    Week,
    Month,
}

impl CalendarViewLabel {
    pub fn all() -> [CalendarViewLabel; 3] {
        [
            CalendarViewLabel::Day,
            CalendarViewLabel::Week,
            CalendarViewLabel::Month,
        ]
    }
}

/// Which word `components/issues.rs::render_trend_chip` renders for
/// a non-flat `peisear_core::project_health::Trend`. `Trend::Flat`
/// has no delta and a different sentence shape ("roughly flat" vs.
/// "up/down by N points"), so it is not a third variant here --
/// `MessageKey::TrendLabelFlat`/`TrendAriaFlat` cover it directly
/// (`I18N-007` §2 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrendDirectionLabel {
    Up,
    Down,
}

impl TrendDirectionLabel {
    pub fn all() -> [TrendDirectionLabel; 2] {
        [TrendDirectionLabel::Up, TrendDirectionLabel::Down]
    }
}

/// One message this crate can render, in every shipped locale.
///
/// A key enum, not a string constant and not a `HashMap<&str, &str>`:
/// a `match` over this type that omits a variant fails to compile,
/// which is what makes a missing rendering a compile-time error
/// (`RFC 006` requirement 2) rather than a runtime fallback to the
/// key name.
///
/// `Clone`, not `Copy`: `I18N-005b` converts project/issue surfaces
/// where issue titles, project names, and display names are
/// genuinely open user data (`RFC 006` D4), so several variants now
/// carry `String` parameters
/// ([`MessageKey::WorkloadTitle`], [`MessageKey::MoveIssueAriaLabel`],
/// [`MessageKey::SubIssueAriaLabel`], the page-title keys,
/// [`MessageKey::CreatedAt`]/[`MessageKey::UpdatedAt`]).
/// `I18N-005a` removed and re-added this derive once already
/// (`BackToLabel` turned out to be carrying our own copy, not user
/// data); this crossing is the real one `RFC 006` D3 anticipated,
/// kept accurate to the variant set as it stands rather than
/// guarded against in advance.
///
/// `PartialEq`, not `Eq`: `I18N-005d` adds `f64` fields (pace and
/// drift figures — genuinely numeric display data, not enumerable
/// closed vocabulary), and `f64` has no `Eq` impl. No code in this
/// crate or its consumers compares `MessageKey` values for equality
/// today (`Debug` and `Clone` cover every real use); `PartialEq` is
/// kept for parity with the rest of the crate's derive conventions,
/// not because something depends on it.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageKey {
    /// `AppError::Forbidden`'s public message.
    Forbidden,
    /// `AppError::NotFound`'s public message.
    NotFound,
    /// `AppError::Internal`'s public message — no internal detail
    /// leaks into this rendering; that stays in the `tracing::error!`
    /// call at the point the error is constructed.
    InternalError,
    /// `AppError::ServiceUnavailable`'s public message (`ISO-003`,
    /// `RFC 031` `§6`): contention prevented a guarded transaction
    /// from completing — the database itself did not fail, so this is
    /// deliberately distinct wording from [`Self::InternalError`],
    /// telling the user the request is retryable rather than broken.
    ServiceUnavailableMessage,
    /// `AppError::OptimisticLockConflict`'s public message.
    OptimisticLockConflict {
        entity: EntityKind,
    },
    /// `check_optimistic_lock`'s parse-failure message. Shared by the
    /// issue, project, sprint and capacity form paths, so it cannot
    /// name "the board" the way the original wording did — a
    /// capacity-period edit has no board, and the board-specific
    /// sentence stays only where the board is the actual context.
    /// Entity-neutral since 0.20.0.
    LockValueUnreadable,
    /// A named field is required and was left blank.
    FieldRequired {
        field: Field,
    },
    /// A named field must be a positive integer.
    FieldMustBePositiveInteger {
        field: Field,
    },
    /// A named field must be a `YYYY-MM-DD` date. `I18N-005e`: reused
    /// between `sprints.rs`'s start/end date validation (`Field::StartDate`/
    /// `Field::EndDate`, matching `I18N-005c`'s field-label wording exactly).
    FieldMustBeDateFormat {
        field: Field,
    },
    /// A named field must be a `YYYY-MM-DDTHH:MM` datetime —
    /// `CAL-001`, the issue edit form's two `datetime-local` plan-date
    /// inputs. A sibling of `FieldMustBeDateFormat`, not a reuse of
    /// it: the format token differs (the input type is
    /// `datetime-local`, not `date`), and conflating them would
    /// render the wrong format string for whichever field didn't
    /// match.
    FieldMustBeDatetimeFormat {
        field: Field,
    },
    /// The `status` form field didn't parse to a known `IssueStatus`.
    InvalidStatus,
    /// The `priority` form field didn't parse to a known `Priority`.
    InvalidPriority,

    // ---- I18N-004: peisear_core::project_health::IndicatorKind ----
    /// The indicator's own name, e.g. "Throughput", "Bus factor" —
    /// what `IndicatorKind::label()` returned before this handoff
    /// absorbed it. `I18N-002` introduced `IndicatorLabel` for use
    /// as a parameter *inside* `summarize`'s sentences, but left
    /// `label()` itself in `peisear-core` holding the same six
    /// strings with nothing keeping the two in sync (`I18N-002`
    /// review §1.4) — the standalone chip label and the sentence
    /// parameter now share one rendering (`en.rs`'s `indicator_label`
    /// helper), so there is exactly one place these strings live.
    IndicatorName {
        label: IndicatorLabel,
    },

    // ---- I18N-002: peisear_core::project_health::format_value ----
    /// No value to show for this indicator (the raw counts it would
    /// divide by are zero). Shared across every indicator's
    /// zero-denominator case — genuinely the same message, not
    /// several concepts collapsed into one.
    IndicatorValueUnavailable,
    IndicatorValueThroughput {
        done: i64,
        total: i64,
    },
    IndicatorValueStaleness {
        days: i64,
    },
    IndicatorValueActivity {
        count: i64,
    },
    /// `active_assignees <= 1`. See `ISSUE-006` finding 2 — the
    /// sibling `IndicatorExplanationBusFactorSolo` message built
    /// from this value is grammatically broken, preserved verbatim
    /// pending that ruling. This value key itself ("solo") is not
    /// the defect; the explanation template that embeds it is.
    IndicatorValueBusFactorSolo,
    IndicatorValueBusFactor {
        pct: i64,
    },
    IndicatorValueLongStale {
        stale: i64,
        in_flight: i64,
    },
    /// `wip_violators == 0`. Never actually reachable from
    /// `human_explanation` (that state classifies as `Good`, which
    /// short-circuits before an explanation is built) — included
    /// for completeness of `format_value`'s own value set, which
    /// `indicator_row` renders regardless of state.
    IndicatorValueWipAllWithin,
    IndicatorValueWipOver {
        count: i64,
    },

    // ---- I18N-002: peisear_core::project_health::Indicator::human_explanation ----
    IndicatorExplanationThroughput {
        done: i64,
        total: i64,
    },
    IndicatorExplanationStaleness {
        days: i64,
    },
    IndicatorExplanationActivity {
        count: i64,
    },
    /// **`I18N-004` fix for `ISSUE-006` finding 2.** Was "solo of in-flight
    /// work is concentrated on one person." — a percentage-shaped template
    /// fed the non-percentage value "solo". Now its own plainly factual
    /// sentence: no evaluation, no implied fault, no directive ("consider
    /// spreading the load" would be a "you should" in disguise, which §1.7
    /// prohibits).
    IndicatorExplanationBusFactorSolo,
    IndicatorExplanationBusFactor {
        pct: i64,
    },
    IndicatorExplanationLongStale {
        stale: i64,
        in_flight: i64,
    },
    /// **`I18N-004` fix for `ISSUE-006` finding 3.** Was "N over of
    /// active assignees are over their WIP limit." — doubled and
    /// awkward. Now takes the count as a typed parameter rather than
    /// embedding a pre-formatted "N over" string, which is what
    /// produced the doubling in the first place. Reproduced live
    /// before this fix, per the ruling — see `I18N-004`'s review
    /// request.
    IndicatorExplanationWipCompliance {
        count: i64,
    },

    // ---- I18N-002/004: peisear_core::project_health::summarize ----
    HealthSummaryHealthy,
    /// **`I18N-004`**: the only two reachable shapes since the `ISSUE-006`
    /// finding 1 fix — `summarize` now selects between these based on the
    /// clamped `DisplayHealthState`, which has no `Concern` variant to
    /// select on. What was `HealthSummaryOneConcern` (removed) and this
    /// variant now render identically ("worth a glance") for a
    /// `Concern`-tier lead indicator, same as a `Watch`-tier one — no new
    /// wording is needed; the `Watch` sentences already exist and already
    /// read correctly.
    HealthSummaryOneWatch {
        label: IndicatorLabel,
    },
    /// **`I18N-004`**: see [`MessageKey::HealthSummaryOneWatch`]'s
    /// doc comment — what was `HealthSummaryConcernPlusOne` (removed)
    /// now renders through this variant too.
    HealthSummaryTwoWatch {
        first: IndicatorLabel,
        second: IndicatorLabel,
    },

    // ---- I18N-002: peisear_core::user_burnout::summarize ----
    BurnoutSummarySteady,
    /// The source function built this by joining 0–2 independent
    /// clauses with `"; "` at runtime — string concatenation, which
    /// `RFC 006` requirement 7 and the `I18N-001` handoff both
    /// prohibit precisely because a guard cannot see through it. The
    /// four reachable combinations are enumerated as four distinct
    /// keys instead: `BurnoutSummarySteady` (neither), this one
    /// (overload only), `BurnoutSummaryStalledOnly` (stalled only),
    /// `BurnoutSummaryBoth` (both) — the same replacement pattern
    /// `I18N-001` used for `HashMap`-style lookups: one concrete
    /// message per reachable shape, not a template assembled from
    /// parts.
    BurnoutSummaryOverloadOnly {
        days: i64,
    },
    BurnoutSummaryStalledOnly {
        days: i64,
    },
    BurnoutSummaryBoth {
        overload_days: i64,
        stalled_days: i64,
    },

    // ---- I18N-003: peisear_notify::edge notification title/body ----
    /// `edge::detect_burnout_overload_edge`'s notification title.
    NotificationBurnoutOverloadTitle,
    /// `edge::detect_burnout_overload_edge`'s notification body.
    /// Corrected from `/me` to `/today` during relocation — `/me`
    /// was renamed in 0.17.0 (`FR-NAV-002`); the old path still
    /// works via a 308 redirect, but user-facing copy shouldn't send
    /// people through a compatibility redirect (`I18N-003` §4). This
    /// is the one deliberate wording change in this handoff; every
    /// other relocated string is byte-identical to its 0.20.0 source.
    NotificationBurnoutOverloadBody {
        streak_snapshots: i64,
    },
    /// `edge::detect_burnout_stalled_edge`'s notification title.
    NotificationBurnoutStalledTitle,
    /// `edge::detect_burnout_stalled_edge`'s notification body. Same
    /// `/me` → `/today` correction as
    /// [`MessageKey::NotificationBurnoutOverloadBody`].
    NotificationBurnoutStalledBody {
        stalled_days: i64,
    },

    // ---- I18N-005a: components/{layout,breadcrumb,error_page} ----
    /// The application's name, standing alone (the navbar brand
    /// link). Also spelled out in full inside composed page titles
    /// such as [`MessageKey::ErrorPageTitle`] — those are each a
    /// single complete message in their own right, not this key
    /// concatenated with a page name at the call site (`RFC 006`
    /// requirement 7).
    AppBrandName,
    /// Navbar bell `aria-label` when there are no unread
    /// notifications. See [`MessageKey::NavBellLabelUnread`] for the
    /// other reachable shape — kept as two keys, not one key with a
    /// zero-count branch, matching the
    /// [`MessageKey::BurnoutSummarySteady`] precedent.
    NavBellLabelNone,
    NavBellLabelUnread {
        count: i64,
    },
    /// The bell badge's own visible number, separate from its
    /// `aria-label`. Capped display ("99+") above 99 is a rendering
    /// concern, not a second message — same shape as
    /// [`MessageKey::IndicatorValueActivity`], a bare count with no
    /// surrounding words.
    NavBellCount {
        count: i64,
    },
    NavSearchFormLabel,
    NavSearchPlaceholder,
    NavSearchQueryLabel,
    NavSearchSuggestionsLabel,
    /// `A11Y-006`: the layout's skip link, before the navbar in the
    /// DOM, `href="#main"`. Visually hidden until focused —
    /// `NFR-A11Y-011`'s remedy, the only one of its three options
    /// that works without scripting.
    SkipToMainContent,
    /// Standalone nav-link words, each reused at more than one call
    /// site (navbar dropdown item; `NavLinkToday` is also
    /// `render_breadcrumb`'s hard-coded leading entry). Flat
    /// variants rather than an enum-parameterised one: unlike
    /// [`EntityKind`]/[`Field`]/[`IndicatorLabel`], no larger
    /// sentence template ever embeds "which destination" as a
    /// parameter — each word only ever stands alone.
    NavLinkToday,
    NavLinkTeams,
    NavLinkInbox,
    NavLinkSettings,
    /// `NAV-001`: the primary navigation's own named entry for
    /// Projects, independent of [`MessageKey::AppBrandName`] — a logo
    /// is a convention, not a label, and `FR-NAV-001` requires the
    /// destination be visibly named.
    NavLinkProjects,
    /// `NAV-001`: the visible label paired with the search input,
    /// since an unlabelled `placeholder` disappears the moment a
    /// reader types and a `hidden sm:block` input exposes nothing at
    /// all below that width.
    NavLinkSearch,
    /// `NAV-001`: the word on the single control the five primary
    /// entries collapse behind below the navbar's own threshold —
    /// never the reader's own username, which is what the account
    /// menu already uses and is the exact confusion this round
    /// removes from the five destinations this requirement names.
    NavMenuLabel,
    NavSignOut,
    /// `SES-001` (`RFC 024` §5 item 1): the semantic a reader could
    /// be surprised by, stated where the action is taken rather than
    /// discovered on another device — signing out here ends every
    /// session this account holds, not just this one.
    SignOutEndsAllSessionsHint,
    /// `NAV-001`: the primary navigation's own wrapping `<nav>`
    /// `aria-label` -- there are now two `<nav>` landmarks on every
    /// authenticated page (this one, [`MessageKey::BreadcrumbNavLabel`]
    /// below it), so each needs its own name.
    NavPrimaryLabel,
    /// `render_breadcrumb`'s wrapping `<nav>` `aria-label`.
    BreadcrumbNavLabel,
    /// `render_back_link`'s "Back to {section}" — used for both the
    /// link's `aria-label` and its visible text, so the two can
    /// never drift (`I18N-005a` replaces the source's direct
    /// literal-plus-interpolation `"Back to " {label}` in the view
    /// with a render of this key, matching the fixed prefix in the
    /// `aria-label`, which already went through `format!`).
    /// [`NavSection`], not a `String`: see that type's doc comment —
    /// the original `String` version let two call sites' copy
    /// ("Projects", "sprints") drift to different capitalisation
    /// outside the guard's reach.
    BackToSection {
        section: NavSection,
    },
    /// `ErrorPage`'s `<title>`. One complete string, not
    /// [`MessageKey::AppBrandName`] concatenated with "Error" at the
    /// call site.
    ErrorPageTitle,
    ErrorPageGoHomeLink,

    // ---- I18N-005b: components/{issues,projects} ----
    /// `IssueStatus`'s word ("Open"/"In Progress"/"Done"), absorbing
    /// `IssueStatus::label()` — see that method's doc comment
    /// (`peisear-core`).
    IssueStatusName {
        label: IssueStatusLabel,
    },
    /// `Priority`'s word, absorbing `Priority::label()`. See
    /// [`MessageKey::IssueStatusName`].
    PriorityName {
        label: PriorityLabel,
    },
    /// A form field's name, standing alone — a table column heading,
    /// a `<label>` body, or an attribute `title`. Reuses [`Field`],
    /// widened by this handoff from validation-only to this use too;
    /// see that type's doc comment for why one enum renders both
    /// rather than risking the same word (e.g. "Effort") drifting
    /// between a validation sentence and a field label.
    FieldLabel {
        field: Field,
    },
    /// "Projects" — the section name, reused identically as a breadcrumb
    /// link and as the `/projects` list page's `<h1>`. Distinct from
    /// [`MessageKey::BackToSection`]'s lowercase "projects": same
    /// destination, different grammatical context, not coupled — nothing
    /// ties the two keys together, so renaming one leaves the other with the
    /// old word. Both are in the message table, which is the property that
    /// matters: a copy review sees them side by side. This is the second
    /// instance of that pattern, now on record rather than rediscovered.
    ProjectsSectionName,
    /// The board/list view-toggle buttons on the project detail page.
    ViewToggleBoard,
    ViewToggleList,
    /// "Edit", standing alone — a button and a breadcrumb node reuse
    /// this identically. Distinct from
    /// [`MessageKey::EditProjectHeading`]'s "Edit project", a
    /// different, longer phrase.
    EditWord,
    CancelButton,
    SaveButton,
    DeleteButton,
    /// "—" — the shared "nothing set" placeholder for an optional
    /// select or a table cell with no value (effort, assignee).
    /// Eight identical occurrences across `issues.rs` folded into
    /// one key rather than eight copies of the same glyph.
    NoValuePlaceholder,
    /// "story points", the hint text beside the Effort field.
    StoryPointsHint,
    /// "{points} pt" — a bare quantity with a unit suffix, the same
    /// shape as [`MessageKey::IndicatorValueWipOver`]. Covers both
    /// workload chips (a user's total in-flight points) and an
    /// issue's own effort badge — same unit, same word, same
    /// template; nothing about either use case changes what "pt"
    /// means.
    PointsValue {
        points: i64,
    },
    /// `HealthStrip`'s early-return when a project has no issues yet.
    /// Not part of I18N-002/I18N-004's already-converted health
    /// explanation/summary/indicator-label surface — this specific
    /// string was never touched by either.
    HealthEmptyMessage,
    /// `HealthStrip`'s wrapping `<section>` `aria-label`.
    ProjectHealthSectionLabel,
    HealthHeading,
    /// `HealthStrip`'s `<details>` `<summary>` text.
    IndicatorsSummaryLabel,
    WorkloadHeading,
    /// `VIEW-001` round 2: `WorkloadStrip`'s own collapsed-by-default
    /// `<details>` `<summary>` text — the one line a reader sees
    /// before expanding it. Static rather than data-driven, unlike
    /// `HealthStrip`'s own headline: the strip's data is inherently
    /// per-person, and a derived one-line "state" sentence about the
    /// whole team's workload would have to either name a count
    /// (a score by another name, the thing this round was told not to
    /// invent) or single out one person (not what the strip's
    /// per-person-load design, `NFR-PRIV-002`, is for). The neutral
    /// case is the only case here, by necessity, not merely the
    /// common one.
    WorkloadSummaryLabel,
    /// The workload strip's link to `/settings` for setting one's own
    /// capacity.
    WorkloadSetCapacityLink,
    /// `WorkloadStrip`'s per-chip `title` attribute. `display_name`
    /// is user data (per `RFC 006` D4); `in_flight_issues` is a
    /// count. Replaces a `format!` that composed our copy directly
    /// with a user's display name at the call site.
    WorkloadTitle {
        display_name: String,
        in_flight_issues: i64,
    },
    /// `WorkloadHint`'s inline label, distinct from
    /// [`MessageKey::WorkloadHeading`] by trailing punctuation and
    /// context (a compact inline hint under a form, not a section
    /// heading).
    WorkloadHintLabel,
    /// `BoardView`'s empty-column hint.
    EmptyBoardHint,
    /// The keyboard status-change button's `aria-label`
    /// (`FR-DM-002`). `issue_title` is user data; `target` is the
    /// destination status, a closed set — kept typed rather than a
    /// pre-rendered `String` so the word itself has exactly one
    /// source (`IssueStatusName`'s rendering), same reasoning as
    /// [`MessageKey::SubIssueAriaLabel`].
    MoveIssueAriaLabel {
        issue_title: String,
        target: IssueStatusLabel,
    },
    /// The filter/sort toolbar's `aria-label`.
    FilterSortAriaLabel,
    AllStatusesOption,
    AnyoneOption,
    UnassignedOption,
    SortByFieldLabel,
    SortDefaultOption,
    SortRecentlyCreatedOption,
    SortRecentlyUpdatedOption,
    ApplyButton,
    /// "Reset"'s `aria-label`, explaining what the link does beyond
    /// what its short visible text says.
    ResetFilterAriaLabel,
    ResetLink,
    /// The list view's "Updated" table column heading. Distinct from
    /// [`MessageKey::UpdatedAt`]'s "Updated {value}" — a bare heading
    /// noun versus a sentence fragment naming a value, different
    /// grammatical shapes needing separate keys.
    UpdatedColumnHeading,
    EmptyIssueListMessage,
    /// The board card's and issue-view's effort badge tooltip.
    /// Distinct from [`MessageKey::FieldLabel`]`(Field::EffortPoints)`
    /// ("Effort" alone) — this is the longer phrase "Effort
    /// estimate", not a reuse of the shorter field-label word.
    EffortEstimateTooltip,
    /// `project.name` is user data. Composes the same way
    /// [`MessageKey::ErrorPageTitle`]'s sibling keys do — one
    /// complete title string per page, not a brand-name key
    /// concatenated with a page name at the call site.
    ProjectDetailPageTitle {
        project_name: String,
    },
    /// See [`MessageKey::ProjectDetailPageTitle`].
    IssueNewPageTitle {
        project_name: String,
    },
    /// "New issue", reused identically as a button, a breadcrumb
    /// node, and an `<h1>`.
    NewIssueLabel,
    NewIssueTitlePlaceholder,
    NewIssueDescriptionPlaceholder,
    CreateIssueButton,
    SubIssueNewPageTitle {
        parent_title: String,
    },
    /// "New sub-issue", reused as a breadcrumb node and an `<h1>`.
    NewSubIssueLabel,
    SubIssueNewPageIntro,
    NewSubIssueTitlePlaceholder,
    NewSubIssueDescriptionPlaceholder,
    CreateSubIssueButton,
    IssueDetailPageTitle {
        issue_title: String,
        project_name: String,
    },
    /// "Sub-issues", reused as a section `aria-label` and its
    /// heading.
    SubIssuesLabel,
    /// "+ Add sub-issue" — the leading "+" is part of the link's
    /// accessible name (not a decorative glyph behind
    /// `aria-hidden`, unlike `I18N-005a`'s "●"/"←"), so it stays part
    /// of this one string rather than being split out.
    AddSubIssueLink,
    SubIssuesEmptyMessage,
    /// A sub-issue list row's `aria-label`. `title` is user data;
    /// `status` is the closed-set status word, kept typed for the
    /// same reason as [`MessageKey::MoveIssueAriaLabel`].
    SubIssueAriaLabel {
        title: String,
        status: IssueStatusLabel,
    },
    SprintAssignmentLabel,
    SprintFieldLabel,
    SprintSelectAriaLabel,
    NoSprintOption,
    SprintAssignmentHelperText,
    /// The issue detail page's status segmented control's
    /// `aria-label` (`FR-ISS-005`). `STATUS-001`: the control is a
    /// real form now, not read-only; the group label didn't need to
    /// change with it.
    IssueStatusAriaLabel,
    /// `STATUS-001`: the issue list's per-row status control needs
    /// its own group label, since every row would otherwise share
    /// [`MessageKey::IssueStatusAriaLabel`]'s generic text — a
    /// screen reader stepping through the list couldn't tell one
    /// row's group from another's. `issue_title` is genuine user
    /// data, same pattern as [`MessageKey::MoveIssueAriaLabel`].
    IssueStatusGroupAriaLabel {
        issue_title: String,
    },
    NoDescriptionProvided,
    /// "Created {formatted}". `formatted` is an already-formatted
    /// timestamp string (data, not copy) — replaces a source that
    /// composed the literal prefix and the value as two adjacent
    /// text nodes directly in the view, the same concatenation shape
    /// `I18N-005a`'s `BackToLabel` correction closed for back-links.
    CreatedAt {
        formatted: String,
    },
    /// "Updated {formatted}". See [`MessageKey::CreatedAt`]; also
    /// reused by `ProjectCard`.
    UpdatedAt {
        formatted: String,
    },
    ProjectsListPageTitle,
    ProjectsSubheading,
    /// "New project", reused as a button and an `<h1>`.
    NewProjectLabel,
    ProjectsEmptyMessage,
    CreateFirstProjectButton,
    /// `ProjectCard`'s empty-description placeholder. Distinct
    /// wording from [`MessageKey::NoDescriptionProvided`] — both
    /// existed independently before conversion; converting
    /// byte-identically preserves the mismatch rather than
    /// silently reconciling it (not this handoff's call to make).
    NoDescriptionShort,
    ProjectNewPageTitle,
    /// `ProjectNewPage`'s breadcrumb terminal node.
    NewBreadcrumbWord,
    ProjectNamePlaceholder,
    ProjectDescriptionPlaceholder,
    TeamFieldLabel,
    OptionalHint,
    PersonalNoTeamOption,
    TeamHelperText,
    /// `ProjectNewPage`'s submit button. Distinct wording from
    /// [`MessageKey::CreateFirstProjectButton`]'s "Create your first
    /// project" — the empty-state CTA and the form's own submit
    /// button are separately authored strings, converted
    /// byte-identically rather than reconciled.
    CreateProjectButton,
    ProjectEditPageTitle {
        project_name: String,
    },
    EditProjectHeading,
    DeleteProjectHeading,
    DeleteProjectWarning,
    /// `handlers/issues.rs`'s post-delete flash banner, reached via
    /// a `?flash=Issue+deleted` redirect query parameter.
    IssueDeletedFlash,
    /// `handlers/projects.rs`'s post-delete flash banner.
    ProjectDeletedFlash,

    // ---- I18N-005c: components/{sprints,teams} ----
    /// `SprintStatus`'s word ("Planned"/"Active"/"Completed"),
    /// absorbing `SprintStatus::human_name()` — see that method's doc
    /// comment (`peisear-core`).
    SprintStatusName {
        label: SprintStatusLabel,
    },
    /// `TeamRole`'s word, absorbing `TeamRole::human_name()`. See
    /// [`MessageKey::SprintStatusName`].
    TeamRoleName {
        label: TeamRoleLabel,
    },
    NewSprintLink,
    SprintsPageTitle {
        team_name: String,
    },
    /// "Sprints", reused as a breadcrumb node, an `<h1>`, and the
    /// team-detail page's link into the sprints list.
    SprintsSectionName,
    SprintsListAriaLabel,
    /// A sprint card's summary line for a completed sprint. The
    /// sibling of [`MessageKey::CaptionWordCarriedOver`]'s lowercase,
    /// mid-sentence use — this is the whole-sentence context
    /// `FLAGGED ITEM #2` (the survey) found first. All three
    /// `SprintCardSummary*` variants are separate keys, one per
    /// reachable `SprintStatus`, rather than one key with a status
    /// parameter — the three sentences share no common template, only
    /// a family resemblance.
    SprintCardSummaryCompleted {
        completed_points: i64,
        committed_points: i64,
        carried_over_points: i64,
    },
    SprintCardSummaryActive {
        completed_points: i64,
        committed_points: i64,
        in_flight_points: i64,
    },
    SprintCardSummaryPlanned {
        committed_points: i64,
        committed_count: i64,
    },
    /// A sprint card's `aria-label`. `name` and `dates` are data
    /// (user text, a formatted range); `status` is the typed
    /// [`SprintStatusLabel`] rather than a pre-rendered `String`. The
    /// original shape passed `status`/`summary` as already-rendered
    /// `String`s composed from [`MessageKey::SprintStatusName`]/the
    /// `SprintCardSummary*` keys above, reasoning that wasn't the
    /// `BackToLabel` mistake (every fragment did come from the
    /// table). It was still wrong: runtime string concatenation
    /// assembles the sentence outside any single render arm, so no
    /// guard check ever sees the whole — the assembled-sentence half
    /// of the concatenation prohibition, not the raw-literal half.
    /// The four count fields below are the same typed data
    /// `SprintCardSummary*` render from; this key's own render arm
    /// composes the summary clause once, matching on `status`,
    /// rather than receiving someone else's pre-rendered output.
    SprintCardAriaLabel {
        name: String,
        status: SprintStatusLabel,
        dates: String,
        completed_points: i64,
        committed_points: i64,
        carried_over_points: i64,
        committed_count: i64,
    },
    /// The velocity bar chart's per-bar-group `aria-label`. `name` is
    /// user data; the two counts are data.
    VelocityBarAriaLabel {
        name: String,
        completed_points: i64,
        carried_over_points: i64,
    },
    /// Two complete sentences, not a shared prefix plus a conditional
    /// continuation — matches the `BurnoutSummary` precedent of one
    /// key per reachable shape rather than splicing fragments in the
    /// view.
    SprintsEmptyMessageAdmin,
    SprintsEmptyMessageNonAdmin,
    SprintsOptionalNote,
    CompletedWorkHeading,
    RecentCompletedSprintsAriaLabel,
    /// Velocity chart caption, split at its existing `<strong>`
    /// boundaries — five plain-text keys plus two shared
    /// emphasised-word keys, rendered in the same relative positions
    /// the source's literal text nodes held. Not concatenation of a
    /// template with a value (rule 1's concern): every piece is our
    /// own copy, split only where the view already split it for
    /// visual emphasis or (`QA-017` round 2) suppression.
    VelocityCaptionLead,
    /// "completed", lowercase and mid-sentence — shared between the
    /// velocity and burndown captions, which both emphasise this
    /// exact word. Distinct from
    /// [`MessageKey::CompletedStatLabel`]'s standalone, title-case
    /// use (same word, different grammatical context, same
    /// non-coupling [`MessageKey::ProjectsSectionName`] already notes
    /// for "Projects"/"projects").
    CaptionWordCompleted,
    VelocityCaptionMiddle,
    /// "carried over", lowercase and mid-sentence. Distinct from
    /// [`MessageKey::CarriedOverHeading`]'s standalone, title-case
    /// use.
    CaptionWordCarriedOver,
    /// " (light)." — closes the "completed (filled) and carried over
    /// (light)" sentence. Always renders regardless of
    /// [`MessageKey::VelocityCaptionMedianSentence`]'s suppression:
    /// it describes the bars, which are never gated.
    VelocityCaptionCarriedOverClose,
    /// "The dotted line is the median completed across these
    /// sprints." — `QA-017` round 2 (`NFR-PRIV-007`, RFC 005 §7):
    /// split out of what was one `VelocityCaptionTail` key so this
    /// sentence alone can gate on `show_median`, the same predicate
    /// that gates the `<line>` it describes. The architect's QA-017
    /// review corrected the original handoff's §4 reading: gating
    /// *this* key is not the copy trap `NFR-PRIV-007` guards
    /// against, because a sentence describing a line, appearing
    /// exactly when the line appears, discloses nothing the line's
    /// own presence does not — the trap is copy that lets a reader
    /// infer *why* the line is gone, and this key never speaks to
    /// that.
    VelocityCaptionMedianSentence,
    /// "Numbers describe what happened — they don't grade it." — the
    /// product's sustainability-not-surveillance line. Always
    /// renders, independent of `show_median`: unlike
    /// [`MessageKey::VelocityCaptionMedianSentence`], it describes no
    /// specific chart element, so gating it on the same predicate
    /// would silently drop a commitment that has nothing to do with
    /// contributor count.
    VelocityCaptionClosingNote,

    // ---- HLT-002 (RFC 008 §5): chart equivalence -- summaries and
    // ---- tabular equivalents for both charts. ----
    /// Shared `<details><summary>` label for both charts' tabular
    /// equivalents — same generic-across-uses reasoning as
    /// [`MessageKey::IndicatorBasisLinkText`] (`HLT-001`).
    ChartTableSummaryLabel,
    /// The velocity summary's first sentence — the completed-points
    /// figure per sprint, in bar order (left to right), not sorted.
    /// This is the same data the bars already show; stating it as
    /// text discloses nothing new (`QA-017`'s suppression is the
    /// *median*, not the per-sprint totals — `aggregate_privacy`'s
    /// `one_contributor_velocity_bars_present_median_absent` already
    /// establishes the bars themselves are never gated). `points_list`
    /// is formatted data (a comma-joined number list), not composed
    /// prose — same shape as [`MessageKey::SprintCardAriaLabel`]'s
    /// `dates: String`.
    VelocitySummaryPointsList {
        points_list: String,
        sprint_count: i64,
    },
    /// The velocity summary's second, optional sentence — the exact
    /// figure the median line/table row disclose. Gated on
    /// `show_median` at the call site, the same predicate the line
    /// and the table's median row use — §3.3's rule stated for prose:
    /// "a velocity summary must not state the median when the median
    /// is suppressed."
    VelocitySummaryMedianClause {
        median: i64,
    },
    /// `<table>` `aria-label` for the velocity chart's tabular
    /// equivalent. Never gated — the table renders whenever the bars
    /// do (§3.2: the chart stays; only its median row is withheld).
    VelocityTableAriaLabel,
    /// Column header for the velocity table's sprint-name column.
    VelocityTableSprintHeader,
    /// The velocity table's median row label — bare "Median", the
    /// standalone table-header-word context. Distinct from
    /// [`MessageKey::MedianLabel`], which composes "median {n}" for
    /// the SVG reference line's own text node; the table needs a
    /// plain header word instead, same non-coupling as
    /// [`MessageKey::CaptionWordCompleted`] vs.
    /// [`MessageKey::CompletedStatLabel`]. Reused nowhere else, but
    /// gated the same way the row itself is (§3.2) — this key is
    /// never rendered on its own.
    MedianRowLabel,
    /// Rewritten per §1: the previous bare label named the chart's
    /// *type* ("Bar chart of recent sprint outcomes"), which is an
    /// accessible name, not the summary `NFR-A11Y-003` asks for.
    /// `min_completed`/`max_completed` come from the same sorted list
    /// used for the median, computed *before* the median itself, and
    /// deliberately exclude it — naming the median here would make
    /// this label a §3.2 case (§6), so the range is stated instead.
    BarChartAriaLabel {
        sprint_count: i64,
        min_completed: i64,
        max_completed: i64,
    },
    MedianLabel {
        median: i64,
    },
    /// "New sprint", reused as the page `<title>` and the `<h1>`.
    NewSprintLabel,
    SprintNamePlaceholder,
    GoalFieldPlaceholder,
    /// "The sprint will be created in " — split at the source's
    /// `<strong>` boundary around "planned", same shape as the
    /// velocity/burndown captions.
    SprintPlannedNoticeLead,
    /// "planned", lowercase and mid-sentence. Deliberately **not**
    /// [`MessageKey::SprintStatusName`]`(SprintStatusLabel::Planned)`
    /// reused — that renders "Planned" (title case, standalone badge
    /// use); this is the same non-coupling as
    /// [`MessageKey::CaptionWordCompleted`].
    CaptionWordPlanned,
    SprintPlannedNoticeTail,
    CreateSprintButton,
    /// "Start sprint", identical text reused for both the button's
    /// `aria-label` and its visible label.
    StartSprintLabel,
    /// See [`MessageKey::StartSprintLabel`].
    CompleteSprintLabel,
    /// See [`MessageKey::StartSprintLabel`]. The button that returns a completed
    /// sprint to active (`DEC-053`, `SPRINT-004`): a plain `POST` form beside the
    /// sprint's other lifecycle actions. No confirmation dialog -- it is
    /// reversible; completing the sprint again undoes it.
    ReopenSprintLabel,
    /// The heading of the summary card on a **completed** sprint's page
    /// (`DEC-054`): those figures are what the sprint reported when it
    /// completed, captured then, and stay as they were however its issues move
    /// afterwards. The list below them is *current* membership; the two headings
    /// say which is which (RFC 013, decision 2).
    SummaryAtCompletionHeading,
    /// The heading of the issue list on a **completed** sprint's page: what is
    /// in the sprint now, which is not what it reported. See
    /// [`MessageKey::SummaryAtCompletionHeading`].
    IssuesInSprintNowHeading,
    /// "Goal: " — deliberately **not** combined with the goal value into one
    /// `"Goal: {goal}"` key the way
    /// [`MessageKey::CreatedAt`]/[`MessageKey::UpdatedAt`] combine their
    /// prefix and value: the source wraps only this prefix in its own
    /// `opacity-60` span, styled distinctly from the value that follows it —
    /// combining would either lose that styling split or extend it to the
    /// value too, a visible change this handoff isn't authorised to make.
    /// Unlike the "Back to " defect [`MessageKey::BackToSection`]'s own doc
    /// comment describes, this prefix is a complete, closed, guard-covered
    /// string in its own right — no user data flows through this key, so
    /// nothing here can carry copy the guard can't see.
    GoalFieldPrefixLabel,
    /// "Summary", reused for both a section `aria-label` and its
    /// `<h2>`.
    SummaryHeading,
    /// Reused between the sprint-detail summary card's stat heading
    /// and the burndown chart's legend — same word, same meaning, in
    /// two places on the same page.
    CommittedStatLabel,
    CompletedStatLabel,
    InFlightStatLabel,
    /// "Carried over", the standalone stat-card heading. See
    /// [`MessageKey::CaptionWordCarriedOver`] for the lowercase,
    /// mid-sentence sibling this is deliberately not coupled to.
    CarriedOverHeading,
    /// "pt", the bare unit suffix rendered as its own DOM node next
    /// to a raw number (not composed via `format!` the way
    /// [`MessageKey::PointsValue`] is) — the sprint summary card's
    /// four stat tiles all share this shape.
    PointsUnitSuffix,
    /// "{count} issues" — reused across the summary card's four stat
    /// tiles.
    IssuesCountText {
        count: i64,
    },
    BurndownHeading,
    BurndownSectionAriaLabel,
    BurndownCaptionLead,
    /// "committed", lowercase and mid-sentence, burndown caption only
    /// — distinct from [`MessageKey::CommittedStatLabel`]'s
    /// standalone use, same non-coupling reasoning as
    /// [`MessageKey::CaptionWordCompleted`].
    CaptionWordCommitted,
    BurndownCaptionMiddle,
    BurndownCaptionTail,
    /// `first_label`/`last_label` are formatted dates (data);
    /// `max_val` is a count (data).
    BurndownChartAriaLabel {
        first_label: String,
        last_label: String,
        max_val: i64,
    },
    /// The burndown's textual summary — §3.3: it states the
    /// trajectory the chart plots, so it lives inside `render_burndown`
    /// and inherits `show_trajectory`'s gate the same way the table
    /// does (§3.1); there is no separate predicate to keep in sync.
    /// All eight fields are read from the same `Vec<BurndownPoint>`
    /// the lines plot — first/last day and each line's first/last
    /// cumulative value, plus `gap`, the two latest values' difference
    /// (the same "in flight" quantity the caption names without a
    /// number).
    BurndownSummary {
        day_count: i64,
        first_label: String,
        last_label: String,
        first_committed: i64,
        last_committed: i64,
        first_completed: i64,
        last_completed: i64,
        gap: i64,
    },
    /// `<table>` `aria-label` for the burndown's tabular equivalent.
    /// Lives, and is gated, exactly where the summary above is (§3.1).
    BurndownTableAriaLabel,
    /// Column header for the burndown table's date column. No
    /// existing `Field` variant fits a bare "Date" column heading —
    /// this is a table-column word, not a form field.
    BurndownTableDateHeader,
    IssuesInSprintAriaLabel,
    IssuesHeading,
    NoIssuesInSprintMessage,
    SprintIssuesAriaLabel,
    EditSprintPageTitle {
        sprint_name: String,
    },
    EditSprintHeading,

    // ---- PLAN-001: the sprint planning page (RFC 001) ----
    SprintPlanPageTitle {
        sprint_name: String,
    },
    /// The breadcrumb's terminal word on the plan page, following
    /// [`MessageKey::EditWord`]'s pattern of one bare word per
    /// action-page breadcrumb.
    SprintPlanBreadcrumbWord,
    BacklogHeading,
    SprintItemsHeading,
    BacklogFilterAriaLabel,
    AllPrioritiesOption,
    AllProjectsOption,
    /// The `"→ Sprint"` move button. Literal per RFC 001's own HTML
    /// sketch — a directional glyph plus a short word, not a sentence,
    /// so it doesn't need `Field`-style parameterisation.
    MoveToSprintButton,
    MoveToBacklogButton,
    /// Per-row `aria-label`, RFC 001 §17.4's (title, points, column)
    /// triple for a backlog row. `points` stays a bare `i64` rather
    /// than a boxed [`MessageKey::PointsValue`] — the triple reads as
    /// one sentence a screen reader speaks whole, and `PointsValue`'s
    /// "{n} pt" would nest awkwardly inside it.
    BacklogRowAriaLabel {
        title: String,
        points: i64,
    },
    SprintItemRowAriaLabel {
        title: String,
        points: i64,
    },
    /// The plan page's header stat: `"committed: {n} pt"`, same
    /// invariant-singular unit word as [`MessageKey::PointsUnitSuffix`]
    /// and [`MessageKey::PointsValue`] everywhere else in the product.
    /// A single key rather than composed from those two — this line
    /// reads as "committed: " prefixed onto a value, not a stat-card
    /// label paired with a value, so it doesn't fit the detail page's
    /// composition shape.
    CommittedTotalLabel {
        committed_points: i64,
    },
    NoBacklogIssuesMessage,
    NoSprintItemsInPlanMessage,
    /// Server-side guard on `plan_add`/`plan_remove`: requirement 8
    /// says an active or completed sprint's plan page renders with no
    /// move buttons, and this is the backend half of that — a forged
    /// POST bypassing the missing button must still fail, the same
    /// defense-in-depth posture this crate already applies elsewhere
    /// (`CannotAssignToCompletedSprintMessage`'s sibling, but this one
    /// also covers active — see `PLAN-001`'s handler doc comment for
    /// why active is included too).
    SprintPlanNotEditableMessage,

    // ---- PLAN-002: drag between the backlog and the sprint (RFC
    // ---- 004c, D-4) ----
    /// `plan.js`'s "moved to" announcement, added-to-sprint direction.
    /// Distinct from [`MessageKey::MoveToSprintButton`] (a button
    /// label, not an announcement) and from
    /// [`MessageKey::StatusChangedAnnouncement`] (a status change, not
    /// a sprint assignment) — its own key because this copy island
    /// deliberately carries no `outcomes` block (handoff §3.5): there
    /// is no lock to conflict over, so this island's message space is
    /// smaller than `dm.js`'s or `board.js`'s and does not compose
    /// from theirs.
    PlanMovedToSprintAnnouncement,
    /// `plan.js`'s "moved to" announcement, removed-to-backlog
    /// direction.
    PlanMovedToBacklogAnnouncement,
    /// The one message this island needs beyond the three it reuses
    /// ([`MessageKey::UndoButtonLabel`],
    /// [`MessageKey::NoBacklogIssuesMessage`],
    /// [`MessageKey::NoSprintItemsInPlanMessage`]): an undo that did
    /// not apply. `plan.js`'s undo has no form to fall back to
    /// (`dm.js`'s rule, carried over unchanged — handoff §4), so every
    /// undo failure ends in announce + reload, never a resubmit; this
    /// is what gets announced.
    PlanUndoUnavailableMessage,

    NewTeamLink,
    TeamsEmptyIntro,
    TeamsEmptyCta,
    YourTeamsAriaLabel,
    /// `team_name` is user data; `role` is the closed-set role word,
    /// kept typed for the same reason as
    /// [`MessageKey::MoveIssueAriaLabel`] (`I18N-005b`).
    TeamRoleAriaLabel {
        team_name: String,
        role: TeamRoleLabel,
    },
    /// "New team", reused as the page `<title>` and the `<h1>`.
    NewTeamLabel,
    TeamNamePlaceholder,
    SlugFieldLabel,
    OptionalAutoDerivedHint,
    SlugPlaceholder,
    SlugHelperText,
    TeamDescriptionPlaceholder,
    NewTeamIntro,
    CreateTeamButton,
    EditTeamSettingsAriaLabel,
    /// "Settings", reused as the team-detail page's settings link and
    /// the edit-page breadcrumb — the same bare word
    /// [`MessageKey::NavLinkSettings`] (`I18N-005a`) already renders
    /// for the global settings link. Same word, context-free at the
    /// call site (the surrounding page tells the reader which
    /// settings); reused rather than duplicated.
    InviteMemberSummary,
    ByEmailHint,
    EmailPlaceholderExample,
    AddButton,
    InviteHelperText,
    /// "Members", reused for a section `aria-label` and its `<h2>`.
    MembersHeading,
    TeamMembersAriaLabel,
    JoinedColumnHeading,
    /// `TeamDetailPage`'s `FR-TEAM-005` privacy footnote. Converted
    /// byte-identically from the current source — see the review
    /// request for the discrepancy found between this text and the
    /// handoff's quoted paraphrase of the requirement, escalated
    /// rather than resolved by editing either one.
    TeamPrivacyFootnote,
    DetachFromTeamAriaLabel,
    DetachButton,
    TeamProjectsAriaLabel,
    NoProjectsInTeamMessage,
    ChangeRoleAriaLabel,
    LeaveTeamAriaLabel,
    LeaveButton,
    RemoveMemberAriaLabel,
    RemoveButton,
    /// "(you)", the self-identifying suffix next to a member's name
    /// in the members table.
    YouSuffix,
    EditTeamPageTitle {
        team_name: String,
    },
    TeamSettingsHeading,
    SlugFixedNotice,
    SprintCreatedFlash,
    SprintUpdatedFlash,
    SprintStartedFlash,
    SprintCompletedFlash,
    /// See [`MessageKey::SprintCompletedFlash`]: the flash on a successful reopen
    /// (`SPRINT-004`/`SPRINT-005`), matching `start` and `complete`.
    SprintReopenedFlash,
    SprintDeletedFlash,
    SprintAssignmentSavedFlash,
    TeamCreatedFlash,
    MemberAddedFlash,
    RoleUpdatedFlash,
    /// The demotion-path last-admin guard. Distinct wording from
    /// [`MessageKey::LastAdminRemovalError`] — both share a stem but
    /// diverge after it, describing the specific action each guards;
    /// converted as two keys rather than unified, matching the
    /// "no rewording" rule.
    LastAdminDemotionError,
    LastAdminRemovalError,
    YouLeftTeamFlash,
    MemberRemovedFlash,
    TeamUpdatedFlash,
    ProjectDetachedFlash,
    /// `email` is the user-typed search input, echoed back — genuine
    /// user data, per `RFC 006` D4.
    NoUserWithEmailFound {
        email: String,
    },

    // ---- I18N-005d: components/me ----
    /// A coarse estimation-skew value. `days_per_point` is data
    /// (the filtering that decides whether to show it at all —
    /// finite, positive, not near-zero — stays in `peisear-web`;
    /// this key only renders an already-decided-worth-showing
    /// value).
    PaceValue {
        days_per_point: f64,
    },
    ReadFirstOverloadTitle,
    ReadFirstOverloadBody {
        overload_streak_days: i64,
        window_days: i64,
    },
    ReadFirstStalledTitle,
    ReadFirstStalledBody {
        stalled_assigned_max_days: i64,
    },
    ReadFirstWipTitle,
    ReadFirstWipBody {
        current_wip: i64,
        effective_wip_limit: i64,
    },
    ReadFirstLongStaleTitle,
    /// The "issue"/"issues" pluralisation happens inside this key's
    /// own render arm, not as a separate `String` parameter — a
    /// word this crate authors is never data, so it can't cross the
    /// boundary as a `String` (rule 1), and it isn't reused by any
    /// other template (rule 3 doesn't call for an enum either).
    ReadFirstLongStaleBody {
        long_stale_count: i64,
    },
    /// `NAME-001`: `/today`'s own page title and `<h1>`, deliberately
    /// rendering the same text as [`MessageKey::NavLinkToday`] —
    /// `NFR-A11Y-012`'s "a destination answers to the navigation's own
    /// word," satisfied for the one entry point that didn't. Kept as a
    /// separate variant rather than reused directly: the two answer
    /// different questions (a nav word vs. a page's own name) that
    /// happen to agree today, the same non-coupling
    /// [`MessageKey::SettingsLinkWord`]'s own doc comment draws for a
    /// different pair.
    PersonalDashboardTitle,
    NothingToShowMessage,
    /// `FR-PER-001`/`NFR-PRIV-001`: `/today`'s privacy claim.
    /// `display_name` is genuine user data. Asserted byte-exact by
    /// `personal_dashboard_privacy_subtitle_renders_byte_identically`
    /// per `I18N-005d` §7's explicit requirement.
    PersonalDashboardSubtitle {
        display_name: String,
    },
    ReadFirstAriaLabel,
    RightNowHeading,
    WipChipLabel,
    LoadChipLabel,
    LoadChipTooltip,
    PeriodHintTooltip,
    ThisPeriodHint,
    RhythmAriaLabel,
    RhythmSummaryLabel,
    ThroughputTooltip,
    ThroughputChipLabel,
    LongStaleChipLabel,
    PaceTooltip,
    PaceChipLabel,
    WhatDoTheseMeanLabel,
    /// The glossary's `<strong>"WIP"</strong>` term reuses
    /// [`MessageKey::WipChipLabel`]; this is only the definition clause that
    /// follows it, split at the existing `<strong>` boundary. Sanctioned
    /// composition, distinct from `RFC 006` §D6's own prohibition on
    /// assembling a sentence from another message's rendered text: markup
    /// requires this split, and each resulting fragment is independently
    /// meaningful on its own — composing to save keys, or threading one
    /// key's output into another's parameter, is not sanctioned by the
    /// same reasoning.
    WipGlossaryDefinition,
    LoadGlossaryDefinition,
    ThroughputGlossaryDefinition {
        window_days: i64,
    },
    LongStaleGlossaryDefinition {
        window_days: i64,
    },
    PaceGlossaryDefinition,
    /// Reused as the section `aria-label`, the section `<h2>`, and
    /// the glossary's `<strong>"Sustainability"</strong>` term — the
    /// identical word, standalone role, in three places.
    SustainabilityHeading,
    SustainabilityGlossaryDefinition,
    /// Reused as the `<h3>` and the glossary's
    /// `<strong>"Patterns"</strong>` term.
    PatternsSubheading,
    PatternsGlossaryDefinition,
    OverloadStreakChipLabel,
    OldestStalledChipLabel,
    PatternsDisclaimer,
    /// The panel-level privacy note. Deliberately not unified with
    /// [`MessageKey::PersonalDashboardSubtitle`]'s "Visible only to
    /// you." — different sentence, different wording, both genuine.
    SustainabilityPrivacyNote,
    OverloadStreakValue {
        overload_streak_days: i64,
        window_days: i64,
    },
    StalledDaysValue {
        stalled_assigned_max_days: i64,
    },
    /// `is_watch` is the two-value collapse `me.rs`'s own
    /// `chip_classes` closure already performs locally (`Watch` vs.
    /// `Good`/`Insufficient` collapsed to "watch"/"steady") — not
    /// sourced from `DisplayHealthState::glyph()` (that function is
    /// `I18N-006`'s still-undispatched gap; see the review request's
    /// finding). A `bool` rather than a two-value enum: this word
    /// choice isn't a `peisear-core` domain concept with a name of
    /// its own, just a local presentation collapse, reused across
    /// exactly these two templates.
    OverloadStreakAriaLabel {
        overload_streak_days: i64,
        is_watch: bool,
    },
    StalledAriaLabel {
        stalled_assigned_max_days: i64,
        is_watch: bool,
    },
    /// The 28-day window is `user_burnout::DRIFT_WINDOW_DAYS`,
    /// hardcoded in the source as a literal rather than
    /// interpolated — converted as-is (`I18N-005d` "convert it, do
    /// not improve it"), not switched to a parameter.
    DriftInsufficientDataAriaLabel,
    PaceDriftChipLabel,
    /// "need more data" — reused by both the drift and switching
    /// insufficient-data chips.
    NeedMoreDataLabel,
    /// The chip's own short word ("longer per point" / "shorter per
    /// point" / "steady"). See [`MessageKey::DriftAriaLabel`] for the
    /// longer "trending ..." phrase built from the same
    /// [`DriftDirectionLabel`].
    DriftDirectionWord {
        direction: DriftDirectionLabel,
    },
    DriftValueLine {
        recent_median_days_per_point: f64,
        older_median_days_per_point: f64,
    },
    /// Composes the full sentence — including the long "trending
    /// ..." phrase — from typed data in this one render arm: not a
    /// pre-rendered `String` threaded in from
    /// [`MessageKey::DriftDirectionWord`] or
    /// [`MessageKey::DriftValueLine`] (see
    /// [`MessageKey::SprintCardAriaLabel`]'s own doc comment for why
    /// that shape is wrong).
    DriftAriaLabel {
        recent_median_days_per_point: f64,
        older_median_days_per_point: f64,
        window_days: i64,
        direction: DriftDirectionLabel,
    },
    /// The 14-day window is `user_burnout::SWITCHING_WINDOW_DAYS`,
    /// same "converted as-is" note as
    /// [`MessageKey::DriftInsufficientDataAriaLabel`].
    SwitchingInsufficientDataAriaLabel,
    SwitchingChipLabel,
    SwitchingMedianValue {
        median: f64,
    },
    SwitchingSampleLine {
        total_events_observed: i64,
        window_days: i64,
    },
    /// `COPY-001` §2 fix: originally embedded
    /// [`MessageKey::SwitchingMedianValue`]'s own " / active day"
    /// suffix into a template that appended "pickups per active
    /// day", so a screen reader heard "per active day" twice — found
    /// at `I18N-005d`, correctly left unreworded there under the
    /// no-rewording rule, and ruled a real defect here. Now formats
    /// the median number itself (`switching_median_number`, the same
    /// one-decimal rule `switching_median_text` uses for the chip)
    /// with no suffix, composed from the typed `median: f64` in this
    /// arm rather than a pre-rendered `String`.
    SwitchingAriaLabel {
        median: f64,
        total_events_observed: i64,
        window_days: i64,
    },

    // ---- I18N-005d: components/settings ----
    /// Merges what was two sentences at the call site (a static
    /// lead plus a `format!`-composed hint) into one key taking the
    /// raw `default_wip_limit: i64`, avoiding the
    /// pre-rendered-`String`-as-parameter shape
    /// [`MessageKey::SprintCardAriaLabel`]'s own doc comment corrects
    /// elsewhere.
    WipLimitExplanation {
        default_wip_limit: i64,
    },
    NoCapacitySetTodayLabel,
    ConflictLabel,
    /// `SCR-22`'s overlap-rejection guidance, split at the existing
    /// `<em>"Close on date"</em>` boundary — sanctioned composition,
    /// the same shape [`MessageKey::WipGlossaryDefinition`]'s own doc
    /// comment explains. [`MessageKey::CloseOnDateActionWord`] is the
    /// emphasised middle fragment.
    CapacityOverlapGuidanceLead,
    CloseOnDateActionWord,
    CapacityOverlapGuidanceTail,
    /// Reused as the page `<title>`, the breadcrumb leaf, and the
    /// `<h1>` — identical word, three standalone-heading roles.
    SettingsSectionName,
    /// `display_name` is genuine user data.
    SettingsSubtitle {
        display_name: String,
    },
    CapacitySectionAriaLabel,
    WorkloadCapacityHeading,
    CapacityExplanationParagraph,
    /// Composes "Effective capacity today: ..." from the raw
    /// `Option<i64>` in one arm, rather than embedding the
    /// pre-rendered `effective_label` `String` the component used to
    /// build separately (the same class of fix
    /// [`MessageKey::SprintCardAriaLabel`]'s own doc comment
    /// explains).
    EffectiveCapacityTodayAriaLabel {
        points: Option<i64>,
    },
    EffectiveTodayLabel,
    CapacityRowsTableAriaLabel,
    /// Reused: the table column heading and both forms' field label
    /// (add-row and edit-row) all say bare "Points".
    PointsColumnHeading,
    /// Reused: the table column heading and the edit-row form's
    /// field label both say bare "From".
    FromColumnHeading,
    /// The add-row form's field label spells out the format —
    /// different text from [`MessageKey::FromColumnHeading`], not
    /// unified.
    FromDateFieldLabel,
    ToColumnHeading,
    ToDateFieldLabel,
    /// Reused: the table column heading and both forms' field label.
    NoteColumnHeading,
    ActionsColumnHeading,
    AddCapacityRowSummary,
    AddCapacityRowFormAriaLabel,
    PointsPlaceholderExample,
    NoteFieldPlaceholder,
    AddRowButton,
    CapacityOverlapHelperText,
    /// Reused as the section `aria-label`, the section `<h2>`, and
    /// the WIP-limit form field's own label — identical word, three
    /// standalone roles.
    WipLimitLabel,
    InProgressIssuesHint,
    /// `from`/`to` are formatted dates or [`MessageKey::NoValuePlaceholder`]'s
    /// "—" — formatted data, not copy, the same carve-out
    /// [`MessageKey::SprintCardAriaLabel`]'s own `dates: String`
    /// field uses.
    CapacityRowAriaLabel {
        points: i64,
        from: String,
        to: String,
    },
    CloseOnDateSummary,
    CloseThisRowAriaLabel,
    CloseOnLabel,
    CloseButton,
    EditRowAriaLabel,
    RemoveThisRowAriaLabel,

    // ---- PWD-001 (RFC 025): components/settings.rs, the password-
    // ---- change section. `§2` names one copy site; `§5`/the series
    // ---- README delegate the exact wording to the implementer, for
    // ---- the architect to review. ----
    ChangePasswordSectionAriaLabel,
    ChangePasswordHeading,
    /// `RFC 025` `§5`'s one copy site: stated beside the control and
    /// before it is used, not discovered on another device —
    /// `RFC 024 §5`'s own rule, which `0.71.0` already established for
    /// the sign-out control one card above this one.
    ChangePasswordEndsOtherSessionsHint,
    CurrentPasswordFieldLabel,
    NewPasswordFieldLabel,
    ConfirmNewPasswordFieldLabel,
    ChangePasswordButton,

    // ---- I18N-005d: components/{notification_preferences,notifications} ----
    EmailNotificationsHeading,
    FirstTimeEmailPromptAriaLabel,
    EmailOptInPromptBody,
    EmailOptInYesButton,
    EmailOptInNoButton,
    EmailOptInOnStatus,
    EmailOptInOffStatus,
    NotificationPreferencesPageTitle,
    /// Reused as this page's breadcrumb leaf and `<h1>`, and as
    /// `/inbox`'s own page `<title>`/`<h1>` — identical word across
    /// both pages, same standalone-heading role.
    NotificationsSectionName,
    SilenceAllAriaLabel,
    SilenceAllButton,
    DefaultsInAppLead,
    PerKindDeliverySummary,
    ClickToExpandHint,
    NotificationKindsTableAriaLabel,
    KindColumnHeading,
    MinSeverityColumnHeading,
    ChannelStubDisclaimer,
    SavePreferencesButton,
    NotificationKindPreferencesAriaLabel {
        kind: NotificationKindLabel,
    },
    InAppForKindAriaLabel {
        kind: NotificationKindLabel,
    },
    EmailForKindAriaLabel {
        kind: NotificationKindLabel,
    },
    WebhookForKindAriaLabel {
        kind: NotificationKindLabel,
    },
    MinSeverityForKindAriaLabel {
        kind: NotificationKindLabel,
    },
    AllSeverityOption,
    WatchOnlySeverityOption,
    /// Absorbs `peisear_core::notifications::kind::human_name` — see
    /// [`NotificationKindLabel`]'s doc comment. Also reused as the
    /// per-kind row's visible label.
    NotificationKindName {
        kind: NotificationKindLabel,
    },
    /// Absorbs `peisear_core::notifications::channel::human_name` —
    /// see [`NotificationChannelLabel`]'s doc comment. Reused as the
    /// preferences table's In-app/Email/Webhook column headings
    /// (identical words) and the inbox row's "Sent via ..." list.
    NotificationChannelName {
        channel: NotificationChannelLabel,
    },
    NoNotificationsYetStatus,
    UnreadOfTotalStatus {
        unread_count: i64,
        total: i64,
    },
    AllReadStatus {
        total: i64,
    },
    MarkAllReadAriaLabel,
    MarkAllReadButton,
    InboxEmptyMessage,
    /// Split around the `<a href="/settings/notifications">` link —
    /// sanctioned composition, the same shape
    /// [`MessageKey::WipGlossaryDefinition`]'s own doc comment
    /// explains. [`MessageKey::SettingsLinkWord`] is the link text.
    InboxEmptyFooterLead,
    /// Lowercase "settings" as the inline link text — distinct from
    /// [`MessageKey::SettingsSectionName`]'s capitalised standalone
    /// heading, same non-coupling as `NavLinkToday` vs. the lowercase
    /// back-link "today" (`I18N-005a`).
    SettingsLinkWord,
    InboxEmptyFooterTail,
    NotificationListAriaLabel,
    /// Reused as the unread badge's own `aria-label` and as the
    /// composed row `aria-label`'s internal word choice (with
    /// [`MessageKey::ReadWord`]) — one word, two render sites.
    UnreadWord,
    ReadWord,
    /// `is_unread` drives the internal `Unread`/`Read` word choice
    /// (via [`MessageKey::UnreadWord`]/[`MessageKey::ReadWord`],
    /// rendered inline in this arm rather than threaded in as a
    /// pre-rendered `String`). `title` is genuine user data;
    /// `timestamp` is formatted data, not copy.
    NotificationRowAriaLabel {
        is_unread: bool,
        title: String,
        kind: NotificationKindLabel,
        timestamp: String,
    },
    SentViaPrefix,
    ViewContextLinkLabel,
    MarkAsReadAriaLabel,
    MarkReadButton,

    // ---- INBOX-001: the silence-resume banner and the email
    // ---- opt-in prompt's move to /inbox (RFC 003 D1, D2) ----
    SilenceResumeBannerAriaLabel,
    SilenceResumeBannerMessage,
    ResumeNotificationsAriaLabel,
    ResumeNotificationsButton,

    // ---- I18N-005d: components/search ----
    /// Reused as the page `<title>` (empty-query case), the submit
    /// button, and the search form's own `aria-label` — identical
    /// word, three standalone roles.
    SearchWord,
    /// `q` is genuine user data (the search query, echoed back).
    SearchPageTitleWithQuery {
        q: String,
    },
    SearchFieldLabel,
    SearchPlaceholder,
    ResultsForHeadingPrefix,
    /// `SCR-24`'s blank-query guidance — copy, must survive
    /// conversion intact per `I18N-005d` §5.
    NoQueryGuidanceMessage,
    OpenIssuesSectionName,
    NoMatchesInCategoryMessage,
    PreviousPageLink,
    NextPageLink,
    /// `SRC-002`: shown in place of [`MessageKey::NextPageLink`] at
    /// `page == MAX_PAGE` when more matches exist beyond it — a cap
    /// is honest when the reader is told it is a cap, rather than
    /// shown a `Next` link that silently returns the same page.
    MoreMatchesBeyondLastPageMessage,
    ProjectHitTypeLabel,
    /// `project_name` is genuine user data.
    OpenIssueHitTypePrefix {
        project_name: String,
    },
    /// `INBOX-001`, RFC 003 D3: the sub-issue result's caption.
    /// Keeps [`MessageKey::OpenIssueHitTypePrefix`]'s "Open issue
    /// · " family intact (review correction, round 1 — the two
    /// captions must announce the same hit type) and appends the
    /// parent as a path segment, `project / parent`; the row's own
    /// title (bold, rendered separately) supplies the RFC's third
    /// element, "Project / Parent title / Sub-issue title"'s last
    /// segment. Both fields are genuine user data.
    SubIssueHitTypePrefix {
        project_name: String,
        parent_title: String,
    },

    // ---- I18N-005d: handlers/{settings,notification_preferences,notifications} ----
    WipLimitSavedFlash,
    CapacityRowAddedFlash,
    CapacityRowUpdatedFlash,
    CapacityRowRemovedFlash,
    RowClosedFlash,
    PreferencesSavedFlash,
    AllNotificationsSilencedFlash,
    MarkedAsReadFlash {
        count: i64,
    },

    // ---- I18N-005e: error.rs (ApiAppError — the AppError-side keys
    // ---- Forbidden/NotFound/InternalError/OptimisticLockConflict/
    // ---- LockValueUnreadable were already seeded by I18N-001 and are
    // ---- wired into AppError::public_message() by this handoff, not
    // ---- re-declared here) ----
    /// `ApiAppError::Unauthorized`'s JSON `message` field. Distinct
    /// wording from [`MessageKey::Forbidden`] ("permission denied") —
    /// the API surface writes a fuller sentence for its JSON
    /// consumers; not unified, since the two are genuinely different
    /// text for different response shapes (HTML body word vs. JSON
    /// message sentence).
    ApiUnauthorizedMessage,
    ApiForbiddenMessage,
    ApiNotFoundMessage,
    /// `ApiAppError::ServiceUnavailable`'s JSON `message` field
    /// (`ISO-003`), the `/api/*` sibling of
    /// [`Self::ServiceUnavailableMessage`] — kept as its own key per
    /// the same no-rewording rule the other `Api*Message` keys above
    /// already follow, not because the two sentences must differ.
    ApiServiceUnavailableMessage,
    /// `ApiAppError::OptimisticLockConflict`'s JSON `message` field.
    /// Shorter than [`MessageKey::OptimisticLockConflict`]'s HTML
    /// wording ("Reload and re-apply your change." vs. "Please
    /// reload the page and re-apply your change so you don't
    /// overwrite their work.") — genuinely different text in the
    /// current source, kept as two keys per the no-rewording rule.
    ApiOptimisticLockConflictMessage {
        entity: EntityKind,
    },

    // ---- I18N-005e: components/auth.rs, handlers/auth.rs ----
    LoginPageTitle,
    RegisterPageTitle,
    SignInTaglineText,
    RegisterTaglineText,
    /// "Sign in" — reused as the login form's submit button and the
    /// register page's footer link back to `/login`.
    SignInWord,
    CreateAccountButton,
    PasswordFieldLabel,
    DisplayNameFieldLabel,
    PasswordMinLengthHint,
    /// `PWD-001` (`RFC 025` §2): the one password-length rule in this
    /// product. Until this round it was a raw string literal on
    /// `RegisterForm::password`'s own `#[validate(length(...))]`
    /// attribute, invisible to `peisear_i18n` entirely. Both
    /// `RegisterForm::password` and
    /// `handlers::settings::ChangePasswordForm::new_password` now
    /// validate through the one shared function
    /// (`handlers::auth::validate_password_strength`) that returns
    /// this key's text, so the rule has exactly one place to drift
    /// from — the RFC's own "if the two could drift, say so" is
    /// answered by making drift structurally impossible rather than
    /// flagged.
    PasswordLengthMessage,
    NoAccountPrompt,
    CreateOneLinkWord,
    AlreadyHaveAccountPrompt,
    /// `FR-AUTH-002`: a failed login must not disclose which field
    /// was wrong. `handlers/auth.rs::login_submit` already converges
    /// unknown-account and wrong-password onto this single message
    /// through one code path (verified, not just converted
    /// faithfully) — asserted indistinguishable by
    /// `login_failure_message_is_identical_for_unknown_account_and_wrong_password`
    /// per `I18N-005e` §7's explicit requirement. Converting this
    /// must not split it into per-field keys, however tempting the
    /// symmetry (`I18N-005e` §3/§9).
    InvalidCredentialsMessage,
    EmailAlreadyExistsMessage,
    /// `SES-001` (`RFC 024` §5 item 2): where the consequence lands.
    /// A revoked credential used to produce a bare `/login` redirect
    /// with nothing distinguishing it from an ordinary expiry or from
    /// never having signed in — this is the flash that tells the
    /// *other* device which one happened. Carries copy only, never
    /// anything about the user (`error.rs`'s own redirect never
    /// writes an identifier or an email into the query string).
    SessionRevokedFlash,
    /// `handlers.rs::format_validation`'s fallback when a `validator`
    /// error fires without a custom `message` — reachable only
    /// defensively today (every derive rule in this codebase
    /// currently supplies a `message`), but user-facing.
    InvalidInputFallbackMessage,

    // ---- I18N-005e: handlers/issues.rs ----
    InvalidAssigneeMessage,
    /// Used by both `new_sub_issue_form` (GET, form-render-time) and
    /// `create_sub_issue` (POST, submission-time). A distinct, shorter
    /// `SubIssueCannotNestShortMessage` existed at the POST site until
    /// `COPY-001` §3 unified them: external design §10.4 rule 4 says
    /// an error describes what happened *and* what would resolve it,
    /// the long form does both and the short form is the same
    /// rejection with the resolution removed, and both sites are a
    /// full-width error surface with room for the longer sentence.
    /// Not a preference for longer copy — a user just told they can't
    /// do something needs to know what they can do instead.
    SubIssueCannotNestLongMessage,

    // ---- I18N-005e: handlers/sprints.rs ----
    SprintNameRequiredMessage,
    SubIssueFollowsParentSprintMessage,
    SprintsPersonalProjectMessage,
    SprintProjectTeamMismatchMessage,
    CannotAssignToCompletedSprintMessage,

    // ---- I18N-005e: handlers/teams.rs ----
    TeamNameRequiredMessage,
    SlugDerivationFailedMessage,
    InvalidRoleMessage,

    // ---- I18N-005e: handlers/settings.rs ----
    /// "Capacity points are required." — kept as its own literal
    /// rather than routed through [`MessageKey::FieldRequired`]
    /// (`Field::CapacityPoints` renders "Capacity points", and
    /// `FieldRequired`'s template is "{field} is required." — the
    /// grammatical number doesn't match: "Capacity points *are*
    /// required.", not "*is*". Reusing the generic template would
    /// silently reword the sentence.
    CapacityPointsRequiredMessage,
    WipLimitMustBePositiveIntegerMessage,
    PeriodStartMustBeDateFormatMessage,
    PeriodEndMustBeDateFormatMessage,

    // ---- PWD-001 (RFC 025): handlers/settings.rs, password change ----
    /// `RFC 025` `§4.1` step 2/`PWD-001` `§3` step 3: the neutral
    /// framing `FR-AUTH-002` established for login, carried to this
    /// context's own single credential field rather than reused
    /// verbatim — `FR-AUTH-002`'s own text names "email or password",
    /// which this form has no email field to make sense of.
    CurrentPasswordIncorrectMessage,
    NewPasswordConfirmationMismatchMessage,
    /// `RFC 025` `§4.1` step 4: the one thing a user needs to be told
    /// — not only that the write succeeded, but what it just did
    /// everywhere else they were signed in.
    PasswordChangedFlash,

    // ---- I18N-006: peisear-core/src/lib.rs ----
    /// The six indicator explanation sentences. Replaces
    /// `IndicatorKind::description()`, removed entirely (`I18N-006`
    /// §4) — reuses [`IndicatorLabel`], the same closed-set enum
    /// [`MessageKey::IndicatorName`] already keys off of.
    IndicatorDescription {
        label: IndicatorLabel,
    },
    /// `me.rs`'s WIP chip aria-label. Was `format!("WIP: {} of {}
    /// ({}).", current_wip, effective_wip_limit, wip_aria)` where
    /// `wip_aria` came from `glyph()`'s removed second element —
    /// left unconverted by `I18N-005d` specifically because of that
    /// dependency; `glyph()`'s split (`I18N-006` §3) unblocks it.
    WipAriaLabel {
        current_wip: i64,
        effective_wip_limit: i64,
        state: HealthStateLabel,
    },
    /// `me.rs`'s long-stale chip aria-label. Same `glyph()`
    /// dependency and history as [`MessageKey::WipAriaLabel`].
    LongStaleAriaLabel {
        long_stale_count: i64,
        state: HealthStateLabel,
    },
    /// `HealthStrip`'s composite-score chip aria-label
    /// (`components/issues.rs::composite_row`).
    CompositeAriaLabel {
        state: HealthStateLabel,
    },
    /// `HealthStrip`'s per-indicator chip aria-label
    /// (`components/issues.rs::indicator_row`) — composes the name,
    /// value, state word and description into one sentence. The
    /// value is a boxed `MessageKey` (`ind.value_display`, already
    /// typed since `I18N-002`) rendered recursively in the same
    /// `en.rs` arm, not threaded in as a pre-rendered `String` —
    /// the composition rule this release has enforced since
    /// `I18N-005c` §3 applies here too, even though the value is
    /// itself a message rather than raw data.
    IndicatorAriaLabel {
        label: IndicatorLabel,
        value: Box<MessageKey>,
        state: HealthStateLabel,
    },

    // ---- HLT-001 (RFC 008 §1, §4): the basis route and the
    // ---- calculation disclosure. ----
    /// Visible text of the basis link on an indicator's explanation
    /// row. Plain and identical across all five linked indicators —
    /// the *accessible name* is what must distinguish them
    /// ([`MessageKey::IndicatorBasisLinkAriaLabel`]), matching the
    /// precedent `board_keyboard`'s `each_status_control_has_a_
    /// distinguishing_accessible_name` set for a control repeated
    /// per row.
    IndicatorBasisLinkText,
    /// Accessible name for the basis link — the indicator's own
    /// name, so six identical-looking links each announce which
    /// one they are.
    IndicatorBasisLinkAriaLabel {
        label: IndicatorLabel,
    },
    /// `<title>`/`<h1>` of the basis route's page.
    IndicatorBasisPageTitle {
        label: IndicatorLabel,
    },
    /// `aria-label` for the basis route's issue table.
    IndicatorBasisAriaLabel {
        label: IndicatorLabel,
    },
    /// Shown on the basis route if the set is empty at the moment
    /// it's visited — the indicator's state can move between the
    /// explanation row rendering the link and the link being
    /// followed (an issue closed, reassigned, or deleted in
    /// between); a live route reflects the live set rather than
    /// the state at link-render time, so "nothing here right now"
    /// is a legitimate, honest answer, not a bug.
    IndicatorBasisEmptyMessage,
    /// Summary text of the calculation disclosure — generic across
    /// all six indicators, same reasoning as
    /// [`MessageKey::IndicatorBasisLinkText`].
    IndicatorCalculationSummaryLabel,
    /// Throughput's thresholds, read from `peisear-core`'s
    /// `THROUGHPUT_GOOD_PCT`/`THROUGHPUT_WATCH_PCT` — not retyped.
    IndicatorCalculationThroughput {
        good_pct: i64,
        watch_pct: i64,
    },
    /// Staleness's thresholds, from `STALENESS_WATCH_DAYS`/
    /// `STALENESS_CONCERN_DAYS`.
    IndicatorCalculationStaleness {
        watch_days: i64,
        concern_days: i64,
    },
    /// Activity's thresholds, from `ACTIVITY_GOOD_COUNT`/
    /// `ACTIVITY_WATCH_COUNT`/`ACTIVITY_WINDOW_DAYS`.
    IndicatorCalculationActivity {
        good_count: i64,
        watch_count: i64,
        window_days: i64,
    },
    /// Bus factor's thresholds, from `BUS_FACTOR_WATCH_PCT`/
    /// `BUS_FACTOR_CONCERN_PCT`/`BUS_FACTOR_SOLO_ASSIGNEES`.
    IndicatorCalculationBusFactor {
        watch_pct: i64,
        concern_pct: i64,
    },
    /// Long-stale's thresholds, from `LONG_STALE_WATCH_PCT`/
    /// `LONG_STALE_CONCERN_PCT`/`LONG_STALE_THRESHOLD_DAYS`.
    IndicatorCalculationLongStale {
        watch_pct: i64,
        concern_pct: i64,
        window_days: i64,
    },
    /// WIP compliance's thresholds, from `WIP_COMPLIANCE_WATCH_PCT`/
    /// `WIP_COMPLIANCE_CONCERN_PCT`. States the threshold and the
    /// current *count* the way the explanation sentence already
    /// does — never a member's identity (RFC 008 §2).
    IndicatorCalculationWipCompliance {
        watch_pct: i64,
        concern_pct: i64,
    },

    // ---- I18N-006: peisear-storage/src/user_capacities.rs ----
    /// `insert`'s pre-check before the schema `CHECK` constraint.
    /// `COPY-001` §4 fix: used to name the raw field identifiers
    /// (`period_start`/`period_end`) rather than a phrase a user
    /// reads, found at `I18N-006` and correctly left unreworded
    /// there under no-rewording. The normative replacement `COPY-001`
    /// specified assumed the capacity-row form's inputs are labelled
    /// "Start date"/"End date"; they are actually
    /// [`MessageKey::FromDateFieldLabel`]/[`MessageKey::ToDateFieldLabel`]
    /// ("From (YYYY-MM-DD)"/"To (YYYY-MM-DD)") — matched to the
    /// actual labels instead of the assumed ones, per that handoff's
    /// own instruction to do exactly that and report it, which this
    /// comment and the review request both do.
    PeriodStartMustPrecedeEndMessage,
    /// `insert` and `update`'s overlap-conflict message — identical
    /// at both call sites, so one key. `period_start`/`period_end`
    /// carry the conflicting row's already-formatted dates (or "—"
    /// for open-ended), not copy.
    CapacityPeriodOverlapMessage {
        row_id: String,
        period_start: String,
        period_end: String,
        points: i64,
    },

    // ---- I18N-006: peisear-storage/src/sprints.rs ----
    /// `insert` and `update`'s date-order check — identical wording
    /// at both call sites, so one key.
    SprintEndDateMustBeOnOrAfterStartMessage,
    SprintAlreadyActiveMessage,
    SprintCannotRestartCompletedMessage,
    /// `start`'s single-active-sprint-per-team conflict.
    /// `sprint_name` is the other sprint's name — genuine data, not
    /// copy.
    OtherSprintActiveInTeamMessage {
        sprint_name: String,
    },
    SprintNotStartedYetMessage,
    SprintAlreadyCompletedMessage,
    /// Reopen's wrong-state refusal, as `start` and `complete` each have their
    /// own (`SprintAlreadyActiveMessage`, `SprintNotStartedYetMessage`).
    SprintNotCompletedMessage,
    /// `QA-002` item 1: `handlers::sprints::{delete_confirm,
    /// delete_sprint}`'s refusal for an `Active` sprint — a state
    /// constraint (`400`), not an authorisation failure. Names the
    /// way out (complete it first) rather than only refusing, same
    /// register as `SprintAlreadyCompletedMessage` above.
    SprintActiveCannotBeDeletedMessage,

    // ---- I18N-006: peisear-storage/src/teams.rs ----
    TeamSlugCannotBeEmptyMessage,
    /// `slug` is the caller-proposed value that collided — genuine
    /// data, not copy.
    TeamSlugAlreadyExistsMessage {
        slug: String,
    },
    /// `user_id` renders the raw id rather than a display name,
    /// because storage has no name to hand at this boundary —
    /// found, not introduced; converted as-is under no-rewording.
    UserAlreadyTeamMemberMessage {
        user_id: String,
    },

    // ---- I18N-006: peisear-storage/src/issues.rs (translate_trigger_error) ----
    /// The four trigger messages from migration 0015, unchanged
    /// (`DEC-011` — the wording is still decided once, in the
    /// migration, not here) — and `0015` itself is now frozen
    /// byte-for-byte at its `0.53.0` content (`DIA-001` round 2):
    /// `sqlx` refuses to re-run a migration whose checksum has
    /// changed against a database that already applied it, which a
    /// round 1 attempt to edit this very sentence in place
    /// demonstrated by breaking every 0.53.0 install. The code
    /// `translate_trigger_error` actually matches on lives in a later
    /// migration, `0022_trigger_error_codes.sql`, which drops and
    /// re-creates these same four triggers carrying a bracketed
    /// `[E_CODE]` prefix ahead of the identical sentence — so "the
    /// needle" describes `0022`'s own `RAISE` text, not `0015`'s,
    /// even though the rendered text below still matches `0015`'s
    /// sentence verbatim (by convention now, not by the live trigger's
    /// own text being the same string this function reads).
    SubIssueCannotHaveSubIssueMessage,
    SubIssueMustShareProjectMessage,
    IssueCannotBeOwnParentMessage,
    CannotDemoteIssueWithSubIssuesMessage,
    /// Migration `0016`'s trigger text (`CAL-001` §2.3), frozen at its
    /// `0.53.0` content the same way and for the same reason as the
    /// four above, its own coded replacement also living in `0022` —
    /// but not their register. The sub-issue fragments above (lowercase, no
    /// period) are grandfathered under no-rewording, not a house
    /// style to extend; register should follow the surface the user
    /// reads, not the mechanism (trigger vs. Rust check) that
    /// produced the message. The
    /// semantic sibling is `SprintEndDateMustBeOnOrAfterStartMessage`
    /// ("Sprint end date must be on or after start date.") — this
    /// key matches its capitalised, terminal-period register. Names
    /// no database column — matches the issue edit form's
    /// `Field::PlannedStartDate`/`Field::PlannedEndDate` labels
    /// word-for-word rather than `planned_start_at`/`planned_end_at`.
    IssuePlannedEndBeforeStartMessage,

    // ---- I18N-006: handlers/api_users.rs (BurnoutSignal.label) ----
    /// `code: "overload_streak"`.
    OverloadStreakSignalMessage {
        overload_streak_days: i64,
        window_days: i64,
    },
    /// `code: "stalled_assigned"`.
    StalledAssignedSignalMessage {
        stalled_assigned_max_days: i64,
    },
    /// `code: "estimation_drift"`, `DriftDirection::Up`. Distinct
    /// wording from [`MessageKey::DriftValueLine`]'s "up"/"down"
    /// phrasing elsewhere — found, not unified, joining `I18N-005d`'s
    /// "per active day" duplication in the queue for a copy pass.
    EstimationDriftUpSignalMessage,
    /// `code: "estimation_drift"`, `DriftDirection::Down`.
    EstimationDriftDownSignalMessage,
    /// `code: "cognitive_switching"`. Distinct wording from
    /// [`MessageKey::SwitchingMedianValue`]'s "per active day"
    /// phrasing — same found-not-unified disposition as the drift
    /// pair above.
    CognitiveSwitchingSignalMessage {
        switches_per_day_median: f64,
    },

    // ---- I18N-007: components/issues.rs (render_trend_chip) ----
    /// `Trend::Flat`'s chip word.
    TrendLabelFlat,
    /// `Trend::Up`/`Down`'s chip word -- `delta` is data (the point
    /// figure), the sign is implied by `direction`.
    TrendLabel {
        direction: TrendDirectionLabel,
        delta: u8,
    },
    /// `Trend::Flat`'s aria/title sentence.
    TrendAriaFlat,
    /// `Trend::Up`/`Down`'s aria/title sentence.
    TrendAriaLabel {
        direction: TrendDirectionLabel,
        delta: u8,
    },

    // ---- I18N-007: components/issues.rs (composite_row) ----
    CompositeLabel,

    // ---- I18N-007: components/sprints.rs (burndown legend) ----
    /// Deliberately NOT [`MessageKey::CaptionWordCommitted`] /
    /// [`MessageKey::CaptionWordCompleted`] (`I18N-005c`), which
    /// render lowercase ("committed"/"completed") for the caption
    /// directly below this legend. Reusing them here would force a
    /// casing compromise on one side or the other -- the fifth
    /// instance of the inflection question this release has hit.
    /// Recorded, not bent: own keys here rather than a forced
    /// casing match.
    BurndownLegendCommitted,
    BurndownLegendCompleted,

    // ---- I18N-007: components/me.rs ----
    CurrentLoadSectionLabel,
    /// `load_text` when the user has a capacity figure set.
    LoadWithCapacityValue {
        in_flight_points: i64,
        capacity_points: i64,
    },
    /// `load_text` when the user has no capacity figure set.
    LoadNoCapacityValue {
        in_flight_points: i64,
    },
    RecentThroughputValue {
        recent_done_count: i64,
        window_days: i64,
    },

    // ---- CAL-001 (RFC 002): calendar privacy footers ----
    // Nothing renders these yet — CAL-002 wires them into a page.
    // They exist here, with a byte-identity test, because `CAL-001`
    // §2.1/§2.2 settles the wording (and the two-normative-texts
    // discrepancy) before anything is built, not after.
    /// Project-axis footer. External design §10.3's text, which
    /// handoff §2.1 rules normative over RFC 002 must-have 9's own
    /// (shorter, truncated) quoted version of the same string — the
    /// third sentence here is the only place the per-member privacy
    /// guarantee is actually stated to the user.
    ProjectCalendarPrivacyFootnote,
    /// Personal-axis footer. Spec §16.4; both documents agree on
    /// this one.
    PersonalCalendarPrivacyFootnote,

    // ---- CAL-002 (RFC 002): the two calendar surfaces ----
    PersonalCalendarPageTitle,
    ProjectCalendarPageTitle {
        project_name: String,
    },
    /// Breadcrumb terminal word, same one-word-per-action-page
    /// pattern as `SprintPlanBreadcrumbWord`.
    CalendarBreadcrumbWord,
    CalendarViewName {
        view: CalendarViewLabel,
    },
    /// A calendar day cell's `aria-label` — RFC 002 §Accessibility's
    /// *"May 3, 2 issues scheduled"* shape, composed as one key
    /// (§D6 rule 7) rather than assembled from a pre-formatted date
    /// string. `month`/`day` are plain integers, not a `chrono` type
    /// or a pre-rendered "May 3" — `peisear-i18n` has no workspace
    /// dependencies (`I18N-001` §4.1), so the month-name lookup and
    /// the sentence shape both live in `en.rs`, where a future locale
    /// could render the date differently.
    ///
    /// **`count` was never inflected until `GRAM-002`** (`CAL-002`
    /// §2.2 read "every count uninflected, including `WorkloadTitle`"
    /// as a deliberate limit, since general inflection is a locale
    /// problem `RFC 006` leaves unsolved). `GRAM-002`'s own
    /// `en.rs::counted` is not that: a private, English-only helper,
    /// not a public plural-rules mechanism, which is exactly the
    /// distinction `RFC 006` left room for. This key now renders
    /// through it, same as `WorkloadTitle`. `PointsValue` stays
    /// uninflected correctly, not by the same limit: `"pt"` is a unit
    /// abbreviation with no plural form to get wrong, the same reason
    /// `counted()`'s own doc comment gives for skipping it.
    CalendarCellAriaLabel {
        month: u32,
        day: u32,
        count: i64,
    },
    /// The crowding chip's `aria-label`. Carries the state word only
    /// — never a count, a ratio, or the threshold itself (`§16.6`,
    /// `CAL-002` §2.3): the chip signals *that* a day is crowded, not
    /// *how* crowded, and a number here would be exactly the fill
    /// rate that requirement prohibits.
    CrowdingChipAriaLabel {
        state: HealthStateLabel,
    },
    /// Both axes, `CAL-002` §2.5: CAL-001 recorded the UTC-only
    /// limitation in `Issue::planned_start_at`'s doc comment, where a
    /// future maintainer reads it; this is where a *user* first sees
    /// it, since it's the first surface that renders a planned time
    /// rather than just storing one.
    CalendarUtcNote,
    /// The project-axis sprint band's `aria-label`. `sprint_name` is
    /// user data (already visible on the sprint's own detail page);
    /// naming it here discloses nothing new.
    SprintBandAriaLabel {
        sprint_name: String,
    },
    /// Shared by both axes' empty state — no issues with a planned
    /// date overlap the visible window.
    NoPlannedIssuesMessage,
    /// The `<form method="get">` wrapping the view-mode switcher,
    /// same role `BacklogFilterAriaLabel` plays on the sprint plan
    /// page.
    CalendarViewSwitcherAriaLabel,
    /// Month view's per-cell overflow indicator when more than three
    /// blocks land on one day. One key rather than a `format!` at the
    /// call site (§D6 rule 7) — `count` is the number *not* shown,
    /// not a quantity §16.6 constrains (it's a UI overflow indicator,
    /// unrelated to the crowding chip's own no-quantity rule).
    CalendarMoreIssuesLabel {
        count: i64,
    },

    // ---- CONF-001: the confirmation interstitial (RFC 010) ----
    /// The interstitial's heading, shared across all four in-scope
    /// deletes. `entity_name` is the specific project/issue/sprint
    /// name — requirement 5: name the entity, not "this item".
    ConfirmDeleteHeading {
        entity_name: String,
    },
    /// Generic irreversibility note. Used for the childless-issue
    /// delete interstitial (`QA-006`: an issue with sub-issues gets
    /// [`MessageKey::ConfirmDeleteIssueCascadeNote`] instead, naming
    /// the cascade), and as the fallback consequence text for a
    /// sprint in a status the delete control never actually reaches
    /// (`Active` — the UI offers no delete affordance for it; see
    /// `handlers::sprints::delete_confirm`).
    ConfirmDeleteCannotBeUndoneNote,
    /// The project delete interstitial's consequence line —
    /// requirement 5's cascade note: the project's issues go with
    /// it, and there is no undo.
    ConfirmDeleteProjectCascadeNote,
    ConfirmDeleteSprintPlannedNote,
    ConfirmDeleteSprintCompletedNote,

    // ---- STATUS-002: the fetch-based enhancement over STATUS-001's
    // ---- forms (RFC 004a step 2) ----
    /// The in-place update's and undo's shared announcement.
    /// `dm.js` fires this into the aria-live region on every
    /// successful AJAX status change, in either direction — undo
    /// is just a change to the previous status, so it reuses this
    /// same key rather than a separate "reverted" phrasing.
    /// Rendered into a JSON island rather than written inside
    /// `dm.js` itself: `prose_scan` covers `components/` and
    /// `handlers/` only, so a string baked into a `.js` file is
    /// outside its reach (§6).
    StatusChangedAnnouncement {
        status: IssueStatusLabel,
    },
    /// The undo toast's button label.
    UndoButtonLabel,
    /// Undo's 409 case (§5): someone else changed the issue inside
    /// the 5-second window. No retry, no force — announce this and
    /// reload, the same posture `board.js` takes on conflict.
    StatusChangeUndoConflictMessage,
    /// Undo's non-409 failure case — a network rejection, a non-2xx
    /// response, or a malformed body. Conflated with
    /// [`MessageKey::StatusChangeUndoConflictMessage`] in the first
    /// round, telling the user someone else changed the issue when
    /// nobody did. `board.js` already draws this distinction
    /// (`CONFLICT_MESSAGE` vs. `UNAVAILABLE_MESSAGE`); this is that
    /// same split for undo.
    StatusChangeUndoUnavailableMessage,
    /// Undo's `unconfirmed` case — a `2xx` response whose body
    /// carries no usable `updated_at`. The
    /// mutation's outcome is genuinely unknown, not failed: the
    /// server returned success, just not confirmation. Deliberately
    /// **not** [`MessageKey::StatusChangeUndoUnavailableMessage`]
    /// reused — that key asserts *"this change could not be
    /// completed"*, which the code cannot support here (it may well
    /// have completed) and this product does not assert what it does
    /// not know (`NFR-LANG-002`, `FR-HLT-005`/`006`).
    StatusChangeUndoUnconfirmedMessage,

    // ---- BOARD-001: the three sentences that lived in board.js
    // ---- (RFC 004b / D-2), moved here byte-exact per the handoff's
    // ---- explicit instruction -- this is a location change, not a
    // ---- copy pass. ----
    /// No lock value on the dragged card — the page is stale
    /// relative to the current build. `board.js` announces this and
    /// does not send a request that would be rejected anyway.
    BoardReloadMessage,
    /// A drag's `409`: another member changed the issue first.
    /// `board.js` reverts the card and reloads after announcing this.
    BoardConflictMessage,
    /// A drag's non-`409` failure — network rejection or any other
    /// non-2xx response. `board.js` reverts the card without
    /// reloading.
    BoardUnavailableMessage,
    /// A drag's `unconfirmed` case — same reasoning as
    /// [`MessageKey::StatusChangeUndoUnconfirmedMessage`]:
    /// [`MessageKey::BoardUnavailableMessage`]'s *"…The card has been
    /// returned to its previous column"* is false here for a
    /// two-fold reason — the mutation may have applied, and the
    /// reload this outcome triggers can show the card in its new
    /// column moments later, directly contradicting the announcement.
    BoardUnconfirmedMessage,

    // ---- QA-006: the optimistic-lock audit (RFC 005 §2) ----
    /// The issue delete interstitial's consequence line when the
    /// issue has sub-issues — `issues.parent_issue_id` is declared
    /// `ON DELETE CASCADE`, confirmed firing by
    /// `sub_issues::deleting_a_parent_issue_cascades_to_its_sub_issues`
    /// before this copy was written, per the handoff's explicit
    /// instruction. `sub_issue_count` is always `>= 1` — the
    /// childless case renders [`MessageKey::ConfirmDeleteCannotBeUndoneNote`]
    /// instead. No existing "N sub-issues" phrasing was found to
    /// match (the handoff's `FR-SUB-006` reference does not appear
    /// anywhere else in this tree — reported, not silently worked
    /// around); this wording is original.
    ConfirmDeleteIssueCascadeNote {
        sub_issue_count: i64,
    },

    // ---- CAL-003: drag a day-view block to reschedule it (RFC
    // ---- 004d D-3) ----
    /// `calendar.js`'s success announcement, both for the initial
    /// drag and for undo — undoing *is* a reschedule (back to the
    /// original values), so it earns the identical phrasing rather
    /// than a second key. `time_label` is the server-formatted text
    /// (`components::calendar::time_label_for`, e.g. `"09:00–10:30"`)
    /// the schedule-change response already computed — rendered here,
    /// server-side, rather than composed in JavaScript from a raw
    /// value the client would otherwise have to assemble into a
    /// sentence itself (§3.6's principle, extended to the
    /// announcement the same way it already applies to the label).
    CalendarRescheduledAnnouncement {
        time_label: String,
    },
    /// `calendar.js`'s `409` case: someone else changed the issue
    /// between page load and the drop. No retry, no force — announce
    /// this and reload, the same posture `board.js` takes on
    /// conflict, and mandatory here per the handoff §3.5 ("a 409 in
    /// particular must end in a reload").
    CalendarRescheduleConflictMessage,
    /// `calendar.js`'s non-`409` failure case — a network rejection
    /// or any other non-2xx response. The block has already been
    /// reverted to its pre-drag position by the time this is shown.
    CalendarRescheduleUnavailableMessage,
    /// `calendar.js`'s `unconfirmed` case — a `2xx` response whose
    /// body carries no usable `updated_at`/`time_label`. Deliberately
    /// **not** [`MessageKey::CalendarRescheduleUnavailableMessage`]
    /// reused: that key asserts the change *failed*, which cannot be
    /// supported here (it may well have applied) — same reasoning as
    /// [`MessageKey::StatusChangeUndoUnconfirmedMessage`]
    /// (`NFR-LANG-002`, `FR-HLT-005`/`006`).
    CalendarRescheduleUnconfirmedMessage,

    // ---- CAL-004: a move control for the keyboard (RFC 015, `DEC-059`) ----
    /// The move control's own heading on the issue page — kept
    /// distinct from the edit form's "Planned start/end date" labels
    /// (`Field::PlannedStartDate`/`PlannedEndDate`) because the two
    /// controls answer different questions: the edit form *sets* two
    /// absolute timestamps, this *moves* the existing span to a
    /// different day. Labelling it for what it preserves (handoff
    /// §2.3) is what keeps the two from reading as two answers to one
    /// question.
    ScheduleMoveHeading,
    /// One sentence under the heading, naming what a Move keeps —
    /// the length of the scheduled span — so a reader does not have
    /// to infer it from the day `<select>` alone.
    ScheduleMoveHelperText,
    /// The move control's submit button.
    ScheduleMoveButton,
    /// `PERM-002` (`RFC 035` §3): the move *value* for an actor the
    /// move *control* is hidden from — the schedule stays visible,
    /// only the form that changes it does not render. `formatted` is
    /// an already-formatted date (data, not copy), the same shape
    /// [`MessageKey::CreatedAt`] uses.
    ScheduleReadOnlyLabel {
        formatted: String,
    },
    /// Defensive: the move route reached for an issue with no
    /// `planned_start_at` to shift from. Not reachable through the
    /// rendered page — the control only renders when the issue has
    /// one — but a hand-built request can still reach the handler,
    /// which must fail with its own honest message rather than a
    /// generic one.
    IssueHasNoScheduledStartMessage,
    /// `CAL-006`: the Move control's own confirmation, carried as a
    /// one-shot calendar flash. A successful Move can take its
    /// subject out of the window the user lands back on entirely (the
    /// day view's window is one day), so the redirect must say what
    /// happened rather than let the block's disappearance read as a
    /// deletion. Names **the day it moved to**, not that the length
    /// was kept — the user asked for a move, and the length not
    /// changing is the control's own promise, not news worth a
    /// second clause.
    CalendarMovedToFlash {
        date_label: String,
    },
    /// `COM-002` (`RFC 034` §2.3): the conversation section's own
    /// heading, reused as its `aria-label` the same way
    /// [`MessageKey::SubIssuesLabel`] is.
    CommentsSectionHeading,
    /// Shown in place of the list when an issue has no comments yet.
    CommentsEmptyMessage,
    /// One comment's own `aria-label`. `author` is user data (a
    /// display name); `instant` is an already-formatted timestamp
    /// (data, the same shape [`MessageKey::ScheduleReadOnlyLabel`]'s
    /// `formatted` field uses).
    CommentAriaLabel {
        author: String,
        instant: String,
    },
    /// The comment form's textarea label.
    CommentBodyFieldLabel,
    /// The comment form's submit control.
    PostCommentButton,
    /// `FR-COM-001`: an empty or whitespace-only body is refused.
    CommentBodyRequiredMessage,
    /// `FR-COM-001`: the 10,000-character limit the description field
    /// already carries (`RFC 034` §7.1 / `§7.4`'s form contract —
    /// the refusal must preserve what the user typed, handled by the
    /// handler re-rendering the page rather than by this message).
    CommentBodyTooLongMessage,
    /// `COM-003` (`RFC 034` §4.2): the comment delete interstitial's
    /// consequence line. Not
    /// [`MessageKey::ConfirmDeleteCannotBeUndoneNote`] alone --
    /// `§2`'s own instruction is to say what is lost, and what is
    /// lost here is the row itself: no tombstone, no "deleted by"
    /// marker (`COM-001`'s own doc comment on `issue_comments.rs`).
    ConfirmDeleteCommentNote,
    /// The comment delete interstitial's own per-comment accessible
    /// name, parallel to [`MessageKey::CommentAriaLabel`]: several
    /// `btn-ghost` links on one page all read "Delete" to a sighted
    /// user by their position, which a screen reader does not have.
    DeleteCommentAriaLabel {
        author: String,
        instant: String,
    },
    /// `COM-003`'s success flash, same shape as
    /// [`MessageKey::IssueDeletedFlash`].
    CommentDeletedFlash,
    /// `QST-003` (`RFC 050` D5): the badge on a comment whose
    /// `question_state` is `"asked"` — never the word *closed*, and
    /// never any wording that reads as appraisal of the asker or the
    /// issue (`requirements.md` `§1.5`).
    QuestionAskedLabel,
    /// The badge for `"answered"`. Distinguishable from
    /// [`MessageKey::QuestionWithdrawnLabel`] by wording, not colour
    /// alone (`NFR-A11Y-*`).
    QuestionAnsweredLabel,
    /// The badge for `"withdrawn"`.
    QuestionWithdrawnLabel,
    /// The comment form's own checkbox: "ask this as a question",
    /// the one explicit action `RFC 050 D3` requires at creation —
    /// nothing infers it from the body's own text.
    AskQuestionCheckboxLabel,
    /// The control that moves an asked question to answered.
    AnswerQuestionButton,
    /// The control that moves an asked question to withdrawn.
    WithdrawQuestionButton,
    /// Parallel to [`MessageKey::DeleteCommentAriaLabel`]: several
    /// per-comment "Answer" controls on one page all read the same
    /// word to a sighted user by position, which a screen reader
    /// does not have.
    AnswerQuestionAriaLabel {
        author: String,
        instant: String,
    },
    /// Parallel to [`MessageKey::AnswerQuestionAriaLabel`], for the
    /// withdraw control.
    WithdrawQuestionAriaLabel {
        author: String,
        instant: String,
    },
}

impl MessageKey {
    /// Every key this crate defines, with representative parameter
    /// values — the set a guard needs to walk to check every static
    /// template this crate renders.
    ///
    /// Two different kinds of parameter, two different enumeration
    /// strategies (an evolution from `I18N-001`, which only had the
    /// first kind):
    ///
    /// - **Closed system vocabulary** ([`EntityKind`], [`Field`],
    ///   [`IndicatorLabel`], [`NavSection`], [`IssueStatusLabel`],
    ///   [`PriorityLabel`], [`SprintStatusLabel`], [`TeamRoleLabel`],
    ///   [`DriftDirectionLabel`], [`NotificationKindLabel`],
    ///   [`NotificationChannelLabel`])
    ///   — never open-ended user data, so every value is enumerated.
    ///   This is genuinely "every entry of every locale table" for
    ///   these: the full, finite output space.
    /// - **Open numeric parameters** (`i64` counts, days, percentages
    ///   — `I18N-002`'s new territory) — cannot be exhaustively
    ///   enumerated and don't need to be. The guard cares about the
    ///   *static* vocabulary surrounding a number, not which digits
    ///   appear (a count can't itself contain prohibited vocabulary).
    ///   One representative sample value is enough to exercise each
    ///   template.
    ///
    /// Every closed-enum *value* still appears at least once somewhere
    /// in this list — `IndicatorLabel`'s six values are each exercised
    /// through [`MessageKey::IndicatorName`] (`I18N-004`), so
    /// `HealthSummaryTwoWatch` only needs one illustrative pair rather
    /// than all 36 combinations.
    pub fn all() -> Vec<MessageKey> {
        let mut keys = vec![
            MessageKey::Forbidden,
            MessageKey::NotFound,
            MessageKey::InternalError,
            MessageKey::ServiceUnavailableMessage,
            MessageKey::LockValueUnreadable,
            MessageKey::InvalidStatus,
            MessageKey::InvalidPriority,
            // -- I18N-002: format_value --
            MessageKey::IndicatorValueUnavailable,
            MessageKey::IndicatorValueThroughput { done: 5, total: 7 },
            MessageKey::IndicatorValueStaleness { days: 8 },
            MessageKey::IndicatorValueActivity { count: 12 },
            MessageKey::IndicatorValueBusFactorSolo,
            MessageKey::IndicatorValueBusFactor { pct: 62 },
            MessageKey::IndicatorValueLongStale {
                stale: 3,
                in_flight: 12,
            },
            MessageKey::IndicatorValueWipAllWithin,
            MessageKey::IndicatorValueWipOver { count: 2 },
            // -- I18N-002: human_explanation --
            MessageKey::IndicatorExplanationThroughput { done: 5, total: 7 },
            MessageKey::IndicatorExplanationStaleness { days: 8 },
            MessageKey::IndicatorExplanationActivity { count: 12 },
            MessageKey::IndicatorExplanationBusFactorSolo,
            MessageKey::IndicatorExplanationBusFactor { pct: 62 },
            MessageKey::IndicatorExplanationLongStale {
                stale: 3,
                in_flight: 12,
            },
            MessageKey::IndicatorExplanationWipCompliance { count: 2 },
            // GRAM-002 (§10.59): a singular sample per count-bearing
            // variant, so the next one to disagree with itself
            // announces itself here rather than staying unseen.
            MessageKey::IndicatorExplanationWipCompliance { count: 1 },
            // -- I18N-002/004: project_health::summarize --
            MessageKey::HealthSummaryHealthy,
            MessageKey::HealthSummaryTwoWatch {
                first: IndicatorLabel::Throughput,
                second: IndicatorLabel::Staleness,
            },
            // -- I18N-002: user_burnout::summarize --
            MessageKey::BurnoutSummarySteady,
            MessageKey::BurnoutSummaryOverloadOnly { days: 4 },
            // GRAM-002 (§10.59): a singular sample per count-bearing
            // variant, for each of this group's five.
            MessageKey::BurnoutSummaryOverloadOnly { days: 1 },
            MessageKey::BurnoutSummaryStalledOnly { days: 6 },
            MessageKey::BurnoutSummaryStalledOnly { days: 1 },
            MessageKey::BurnoutSummaryBoth {
                overload_days: 4,
                stalled_days: 6,
            },
            MessageKey::BurnoutSummaryBoth {
                overload_days: 1,
                stalled_days: 1,
            },
            // -- I18N-003: peisear_notify::edge --
            MessageKey::NotificationBurnoutOverloadTitle,
            MessageKey::NotificationBurnoutOverloadBody {
                streak_snapshots: 3,
            },
            MessageKey::NotificationBurnoutOverloadBody {
                streak_snapshots: 1,
            },
            MessageKey::NotificationBurnoutStalledTitle,
            MessageKey::NotificationBurnoutStalledBody { stalled_days: 10 },
            MessageKey::NotificationBurnoutStalledBody { stalled_days: 1 },
            // -- I18N-005a: components/{layout,breadcrumb,error_page} --
            MessageKey::AppBrandName,
            MessageKey::NavBellLabelNone,
            MessageKey::NavBellLabelUnread { count: 3 },
            MessageKey::NavBellCount { count: 3 },
            MessageKey::NavSearchFormLabel,
            MessageKey::NavSearchPlaceholder,
            MessageKey::NavSearchQueryLabel,
            MessageKey::NavSearchSuggestionsLabel,
            MessageKey::SkipToMainContent,
            MessageKey::NavLinkToday,
            MessageKey::NavLinkTeams,
            MessageKey::NavLinkInbox,
            MessageKey::NavLinkSettings,
            MessageKey::NavLinkProjects,
            MessageKey::NavLinkSearch,
            MessageKey::NavMenuLabel,
            MessageKey::NavPrimaryLabel,
            MessageKey::NavSignOut,
            MessageKey::SignOutEndsAllSessionsHint,
            MessageKey::BreadcrumbNavLabel,
            MessageKey::ErrorPageTitle,
            MessageKey::ErrorPageGoHomeLink,
            // -- I18N-005b: components/{issues,projects} --
            MessageKey::ProjectsSectionName,
            MessageKey::ViewToggleBoard,
            MessageKey::ViewToggleList,
            MessageKey::EditWord,
            MessageKey::CancelButton,
            MessageKey::SaveButton,
            MessageKey::DeleteButton,
            MessageKey::NoValuePlaceholder,
            MessageKey::StoryPointsHint,
            MessageKey::PointsValue { points: 3 },
            MessageKey::HealthEmptyMessage,
            MessageKey::ProjectHealthSectionLabel,
            MessageKey::HealthHeading,
            MessageKey::IndicatorsSummaryLabel,
            MessageKey::WorkloadHeading,
            MessageKey::WorkloadSummaryLabel,
            MessageKey::WorkloadSetCapacityLink,
            MessageKey::WorkloadTitle {
                display_name: "Alex Rivera".to_string(),
                in_flight_issues: 4,
            },
            // GRAM-002 (§10.59): a singular sample per count-bearing
            // variant.
            MessageKey::WorkloadTitle {
                display_name: "Alex Rivera".to_string(),
                in_flight_issues: 1,
            },
            MessageKey::WorkloadHintLabel,
            MessageKey::EmptyBoardHint,
            MessageKey::MoveIssueAriaLabel {
                issue_title: "Login error".to_string(),
                target: IssueStatusLabel::InProgress,
            },
            MessageKey::FilterSortAriaLabel,
            MessageKey::AllStatusesOption,
            MessageKey::AnyoneOption,
            MessageKey::UnassignedOption,
            MessageKey::SortByFieldLabel,
            MessageKey::SortDefaultOption,
            MessageKey::SortRecentlyCreatedOption,
            MessageKey::SortRecentlyUpdatedOption,
            MessageKey::ApplyButton,
            MessageKey::ResetFilterAriaLabel,
            MessageKey::ResetLink,
            MessageKey::UpdatedColumnHeading,
            MessageKey::EmptyIssueListMessage,
            MessageKey::EffortEstimateTooltip,
            MessageKey::ProjectDetailPageTitle {
                project_name: "Customer Portal".to_string(),
            },
            MessageKey::IssueNewPageTitle {
                project_name: "Customer Portal".to_string(),
            },
            MessageKey::NewIssueLabel,
            MessageKey::NewIssueTitlePlaceholder,
            MessageKey::NewIssueDescriptionPlaceholder,
            MessageKey::CreateIssueButton,
            MessageKey::SubIssueNewPageTitle {
                parent_title: "Login error".to_string(),
            },
            MessageKey::NewSubIssueLabel,
            MessageKey::SubIssueNewPageIntro,
            MessageKey::NewSubIssueTitlePlaceholder,
            MessageKey::NewSubIssueDescriptionPlaceholder,
            MessageKey::CreateSubIssueButton,
            MessageKey::IssueDetailPageTitle {
                issue_title: "Login error".to_string(),
                project_name: "Customer Portal".to_string(),
            },
            MessageKey::SubIssuesLabel,
            MessageKey::AddSubIssueLink,
            MessageKey::SubIssuesEmptyMessage,
            MessageKey::SubIssueAriaLabel {
                title: "Fix redirect loop".to_string(),
                status: IssueStatusLabel::Open,
            },
            MessageKey::SprintAssignmentLabel,
            MessageKey::SprintFieldLabel,
            MessageKey::SprintSelectAriaLabel,
            MessageKey::NoSprintOption,
            MessageKey::SprintAssignmentHelperText,
            MessageKey::IssueStatusAriaLabel,
            MessageKey::IssueStatusGroupAriaLabel {
                issue_title: "Fix login bug".to_string(),
            },
            MessageKey::NoDescriptionProvided,
            MessageKey::CreatedAt {
                formatted: "2026-08-10 09:00".to_string(),
            },
            MessageKey::UpdatedAt {
                formatted: "2026-08-10 09:00".to_string(),
            },
            MessageKey::ProjectsListPageTitle,
            MessageKey::ProjectsSubheading,
            MessageKey::NewProjectLabel,
            MessageKey::ProjectsEmptyMessage,
            MessageKey::CreateFirstProjectButton,
            MessageKey::NoDescriptionShort,
            MessageKey::ProjectNewPageTitle,
            MessageKey::NewBreadcrumbWord,
            MessageKey::ProjectNamePlaceholder,
            MessageKey::ProjectDescriptionPlaceholder,
            MessageKey::TeamFieldLabel,
            MessageKey::OptionalHint,
            MessageKey::PersonalNoTeamOption,
            MessageKey::TeamHelperText,
            MessageKey::CreateProjectButton,
            MessageKey::ProjectEditPageTitle {
                project_name: "Customer Portal".to_string(),
            },
            MessageKey::EditProjectHeading,
            MessageKey::DeleteProjectHeading,
            MessageKey::DeleteProjectWarning,
            MessageKey::IssueDeletedFlash,
            MessageKey::ProjectDeletedFlash,
            // -- I18N-005c: components/{sprints,teams} --
            MessageKey::NewSprintLink,
            MessageKey::SprintsPageTitle {
                team_name: "Frontend Engineering".to_string(),
            },
            MessageKey::SprintsSectionName,
            MessageKey::SprintsListAriaLabel,
            MessageKey::SprintCardSummaryCompleted {
                completed_points: 8,
                committed_points: 10,
                carried_over_points: 2,
            },
            MessageKey::SprintCardSummaryActive {
                completed_points: 5,
                committed_points: 10,
                in_flight_points: 5,
            },
            MessageKey::SprintCardSummaryPlanned {
                committed_points: 10,
                committed_count: 4,
            },
            // GRAM-002 (§10.59): a singular sample per count-bearing
            // variant.
            MessageKey::SprintCardSummaryPlanned {
                committed_points: 3,
                committed_count: 1,
            },
            MessageKey::SprintCardAriaLabel {
                name: "Sprint 4".to_string(),
                status: SprintStatusLabel::Active,
                dates: "2026-08-01 → 2026-08-14".to_string(),
                completed_points: 5,
                committed_points: 10,
                carried_over_points: 0,
                committed_count: 4,
            },
            MessageKey::VelocityBarAriaLabel {
                name: "Sprint 3".to_string(),
                completed_points: 8,
                carried_over_points: 2,
            },
            MessageKey::SprintsEmptyMessageAdmin,
            MessageKey::SprintsEmptyMessageNonAdmin,
            MessageKey::SprintsOptionalNote,
            MessageKey::CompletedWorkHeading,
            MessageKey::RecentCompletedSprintsAriaLabel,
            MessageKey::VelocityCaptionLead,
            MessageKey::CaptionWordCompleted,
            MessageKey::VelocityCaptionMiddle,
            MessageKey::CaptionWordCarriedOver,
            MessageKey::VelocityCaptionCarriedOverClose,
            MessageKey::VelocityCaptionMedianSentence,
            MessageKey::VelocityCaptionClosingNote,
            // -- HLT-002: chart equivalence --
            MessageKey::ChartTableSummaryLabel,
            MessageKey::VelocitySummaryPointsList {
                points_list: "8, 13, 5, 11, 9".to_string(),
                sprint_count: 5,
            },
            // GRAM-002 (§10.59): a singular sample per count-bearing
            // variant.
            MessageKey::VelocitySummaryPointsList {
                points_list: "8".to_string(),
                sprint_count: 1,
            },
            MessageKey::VelocitySummaryMedianClause { median: 9 },
            MessageKey::VelocityTableAriaLabel,
            MessageKey::VelocityTableSprintHeader,
            MessageKey::MedianRowLabel,
            MessageKey::BarChartAriaLabel {
                sprint_count: 5,
                min_completed: 5,
                max_completed: 13,
            },
            MessageKey::BarChartAriaLabel {
                sprint_count: 1,
                min_completed: 5,
                max_completed: 5,
            },
            MessageKey::MedianLabel { median: 5 },
            MessageKey::NewSprintLabel,
            MessageKey::SprintNamePlaceholder,
            MessageKey::GoalFieldPlaceholder,
            MessageKey::SprintPlannedNoticeLead,
            MessageKey::CaptionWordPlanned,
            MessageKey::SprintPlannedNoticeTail,
            MessageKey::CreateSprintButton,
            MessageKey::StartSprintLabel,
            MessageKey::CompleteSprintLabel,
            MessageKey::ReopenSprintLabel,
            MessageKey::SummaryAtCompletionHeading,
            MessageKey::IssuesInSprintNowHeading,
            MessageKey::GoalFieldPrefixLabel,
            MessageKey::SummaryHeading,
            MessageKey::CommittedStatLabel,
            MessageKey::CompletedStatLabel,
            MessageKey::InFlightStatLabel,
            MessageKey::CarriedOverHeading,
            MessageKey::PointsUnitSuffix,
            MessageKey::IssuesCountText { count: 4 },
            // GRAM-002 (§10.59): a singular sample per count-bearing
            // variant.
            MessageKey::IssuesCountText { count: 1 },
            MessageKey::BurndownHeading,
            MessageKey::BurndownSectionAriaLabel,
            MessageKey::BurndownCaptionLead,
            MessageKey::CaptionWordCommitted,
            MessageKey::BurndownCaptionMiddle,
            MessageKey::BurndownCaptionTail,
            MessageKey::BurndownChartAriaLabel {
                first_label: "08-01".to_string(),
                last_label: "08-14".to_string(),
                max_val: 20,
            },
            MessageKey::BurndownSummary {
                day_count: 14,
                first_label: "08-01".to_string(),
                last_label: "08-14".to_string(),
                first_committed: 10,
                last_committed: 15,
                first_completed: 0,
                last_completed: 8,
                gap: 7,
            },
            // GRAM-002 round 2 (§10.59): a singular sample, so the
            // guard built in this round can see this variant's
            // count-bearing field at 1.
            MessageKey::BurndownSummary {
                day_count: 1,
                first_label: "08-01".to_string(),
                last_label: "08-14".to_string(),
                first_committed: 10,
                last_committed: 15,
                first_completed: 0,
                last_completed: 8,
                gap: 7,
            },
            MessageKey::BurndownTableAriaLabel,
            MessageKey::BurndownTableDateHeader,
            MessageKey::IssuesInSprintAriaLabel,
            MessageKey::IssuesHeading,
            MessageKey::NoIssuesInSprintMessage,
            MessageKey::SprintIssuesAriaLabel,
            MessageKey::EditSprintPageTitle {
                sprint_name: "Sprint 4".to_string(),
            },
            MessageKey::EditSprintHeading,
            MessageKey::SprintPlanPageTitle {
                sprint_name: "Sprint 4".to_string(),
            },
            MessageKey::SprintPlanBreadcrumbWord,
            MessageKey::BacklogHeading,
            MessageKey::SprintItemsHeading,
            MessageKey::BacklogFilterAriaLabel,
            MessageKey::AllPrioritiesOption,
            MessageKey::AllProjectsOption,
            MessageKey::MoveToSprintButton,
            MessageKey::MoveToBacklogButton,
            MessageKey::BacklogRowAriaLabel {
                title: "Fix the login redirect".to_string(),
                points: 5,
            },
            MessageKey::SprintItemRowAriaLabel {
                title: "Fix the login redirect".to_string(),
                points: 5,
            },
            MessageKey::CommittedTotalLabel {
                committed_points: 13,
            },
            MessageKey::NoBacklogIssuesMessage,
            MessageKey::NoSprintItemsInPlanMessage,
            MessageKey::SprintPlanNotEditableMessage,
            MessageKey::PlanMovedToSprintAnnouncement,
            MessageKey::PlanMovedToBacklogAnnouncement,
            MessageKey::PlanUndoUnavailableMessage,
            MessageKey::NewTeamLink,
            MessageKey::TeamsEmptyIntro,
            MessageKey::TeamsEmptyCta,
            MessageKey::YourTeamsAriaLabel,
            MessageKey::TeamRoleAriaLabel {
                team_name: "Frontend Engineering".to_string(),
                role: TeamRoleLabel::Admin,
            },
            MessageKey::NewTeamLabel,
            MessageKey::TeamNamePlaceholder,
            MessageKey::SlugFieldLabel,
            MessageKey::OptionalAutoDerivedHint,
            MessageKey::SlugPlaceholder,
            MessageKey::SlugHelperText,
            MessageKey::TeamDescriptionPlaceholder,
            MessageKey::NewTeamIntro,
            MessageKey::CreateTeamButton,
            MessageKey::EditTeamSettingsAriaLabel,
            MessageKey::InviteMemberSummary,
            MessageKey::ByEmailHint,
            MessageKey::EmailPlaceholderExample,
            MessageKey::AddButton,
            MessageKey::InviteHelperText,
            MessageKey::MembersHeading,
            MessageKey::TeamMembersAriaLabel,
            MessageKey::JoinedColumnHeading,
            MessageKey::TeamPrivacyFootnote,
            MessageKey::DetachFromTeamAriaLabel,
            MessageKey::DetachButton,
            MessageKey::TeamProjectsAriaLabel,
            MessageKey::NoProjectsInTeamMessage,
            MessageKey::ChangeRoleAriaLabel,
            MessageKey::LeaveTeamAriaLabel,
            MessageKey::LeaveButton,
            MessageKey::RemoveMemberAriaLabel,
            MessageKey::RemoveButton,
            MessageKey::YouSuffix,
            MessageKey::EditTeamPageTitle {
                team_name: "Frontend Engineering".to_string(),
            },
            MessageKey::TeamSettingsHeading,
            MessageKey::SlugFixedNotice,
            MessageKey::SprintCreatedFlash,
            MessageKey::SprintUpdatedFlash,
            MessageKey::SprintStartedFlash,
            MessageKey::SprintCompletedFlash,
            MessageKey::SprintReopenedFlash,
            MessageKey::SprintDeletedFlash,
            MessageKey::SprintAssignmentSavedFlash,
            MessageKey::TeamCreatedFlash,
            MessageKey::MemberAddedFlash,
            MessageKey::RoleUpdatedFlash,
            MessageKey::LastAdminDemotionError,
            MessageKey::LastAdminRemovalError,
            MessageKey::YouLeftTeamFlash,
            MessageKey::MemberRemovedFlash,
            MessageKey::TeamUpdatedFlash,
            MessageKey::ProjectDetachedFlash,
            MessageKey::NoUserWithEmailFound {
                email: "alice@example.com".to_string(),
            },
            MessageKey::PaceValue {
                days_per_point: 2.3,
            },
            MessageKey::ReadFirstOverloadTitle,
            MessageKey::ReadFirstOverloadBody {
                overload_streak_days: 3,
                window_days: 5,
            },
            // GRAM-002 round 2 (§10.59): a singular sample, so the
            // guard built in this round can see this variant's
            // count-bearing fields at 1.
            MessageKey::ReadFirstOverloadBody {
                overload_streak_days: 1,
                window_days: 1,
            },
            MessageKey::ReadFirstStalledTitle,
            MessageKey::ReadFirstStalledBody {
                stalled_assigned_max_days: 10,
            },
            MessageKey::ReadFirstStalledBody {
                stalled_assigned_max_days: 1,
            },
            MessageKey::ReadFirstWipTitle,
            MessageKey::ReadFirstWipBody {
                current_wip: 5,
                effective_wip_limit: 3,
            },
            MessageKey::ReadFirstWipBody {
                current_wip: 1,
                effective_wip_limit: 1,
            },
            MessageKey::ReadFirstLongStaleTitle,
            MessageKey::ReadFirstLongStaleBody {
                long_stale_count: 1,
            },
            MessageKey::PersonalDashboardTitle,
            MessageKey::NothingToShowMessage,
            MessageKey::PersonalDashboardSubtitle {
                display_name: "Alex".to_string(),
            },
            MessageKey::ReadFirstAriaLabel,
            MessageKey::RightNowHeading,
            MessageKey::WipChipLabel,
            MessageKey::LoadChipLabel,
            MessageKey::LoadChipTooltip,
            MessageKey::PeriodHintTooltip,
            MessageKey::ThisPeriodHint,
            MessageKey::RhythmAriaLabel,
            MessageKey::RhythmSummaryLabel,
            MessageKey::ThroughputTooltip,
            MessageKey::ThroughputChipLabel,
            MessageKey::LongStaleChipLabel,
            MessageKey::PaceTooltip,
            MessageKey::PaceChipLabel,
            MessageKey::WhatDoTheseMeanLabel,
            MessageKey::WipGlossaryDefinition,
            MessageKey::LoadGlossaryDefinition,
            MessageKey::ThroughputGlossaryDefinition { window_days: 30 },
            // GRAM-002 round 2 (§10.59): a singular sample per
            // count-bearing variant, so the guard built in this round
            // can see it.
            MessageKey::ThroughputGlossaryDefinition { window_days: 1 },
            MessageKey::LongStaleGlossaryDefinition { window_days: 30 },
            MessageKey::LongStaleGlossaryDefinition { window_days: 1 },
            MessageKey::PaceGlossaryDefinition,
            MessageKey::SustainabilityHeading,
            MessageKey::SustainabilityGlossaryDefinition,
            MessageKey::PatternsSubheading,
            MessageKey::PatternsGlossaryDefinition,
            MessageKey::OverloadStreakChipLabel,
            MessageKey::OldestStalledChipLabel,
            MessageKey::PatternsDisclaimer,
            MessageKey::SustainabilityPrivacyNote,
            MessageKey::OverloadStreakValue {
                overload_streak_days: 3,
                window_days: 5,
            },
            MessageKey::StalledDaysValue {
                stalled_assigned_max_days: 10,
            },
            MessageKey::OverloadStreakAriaLabel {
                overload_streak_days: 3,
                is_watch: true,
            },
            // GRAM-002 round 2 (§10.59): a singular sample per
            // count-bearing variant.
            MessageKey::OverloadStreakAriaLabel {
                overload_streak_days: 1,
                is_watch: true,
            },
            MessageKey::StalledAriaLabel {
                stalled_assigned_max_days: 10,
                is_watch: false,
            },
            MessageKey::StalledAriaLabel {
                stalled_assigned_max_days: 1,
                is_watch: false,
            },
            MessageKey::DriftInsufficientDataAriaLabel,
            MessageKey::PaceDriftChipLabel,
            MessageKey::NeedMoreDataLabel,
            MessageKey::DriftValueLine {
                recent_median_days_per_point: 1.5,
                older_median_days_per_point: 1.2,
            },
            MessageKey::SwitchingInsufficientDataAriaLabel,
            MessageKey::SwitchingChipLabel,
            MessageKey::SwitchingMedianValue { median: 4.0 },
            MessageKey::SwitchingSampleLine {
                total_events_observed: 12,
                window_days: 14,
            },
            // GRAM-002 round 2 (§10.59): a singular sample, both
            // count-bearing fields at once, the shape round 1's own
            // BurnoutSummaryBoth sample already used.
            MessageKey::SwitchingSampleLine {
                total_events_observed: 1,
                window_days: 1,
            },
            MessageKey::SwitchingAriaLabel {
                median: 4.3,
                total_events_observed: 12,
                window_days: 14,
            },
            MessageKey::SwitchingAriaLabel {
                median: 4.3,
                total_events_observed: 1,
                window_days: 1,
            },
            MessageKey::WipLimitExplanation {
                default_wip_limit: 3,
            },
            MessageKey::NoCapacitySetTodayLabel,
            MessageKey::ConflictLabel,
            MessageKey::CapacityOverlapGuidanceLead,
            MessageKey::CloseOnDateActionWord,
            MessageKey::CapacityOverlapGuidanceTail,
            MessageKey::SettingsSectionName,
            MessageKey::SettingsSubtitle {
                display_name: "Alex".to_string(),
            },
            MessageKey::CapacitySectionAriaLabel,
            MessageKey::WorkloadCapacityHeading,
            MessageKey::CapacityExplanationParagraph,
            MessageKey::EffectiveCapacityTodayAriaLabel { points: Some(8) },
            MessageKey::EffectiveTodayLabel,
            MessageKey::CapacityRowsTableAriaLabel,
            MessageKey::PointsColumnHeading,
            MessageKey::FromColumnHeading,
            MessageKey::FromDateFieldLabel,
            MessageKey::ToColumnHeading,
            MessageKey::ToDateFieldLabel,
            MessageKey::NoteColumnHeading,
            MessageKey::ActionsColumnHeading,
            MessageKey::AddCapacityRowSummary,
            MessageKey::AddCapacityRowFormAriaLabel,
            MessageKey::PointsPlaceholderExample,
            MessageKey::NoteFieldPlaceholder,
            MessageKey::AddRowButton,
            MessageKey::CapacityOverlapHelperText,
            MessageKey::WipLimitLabel,
            MessageKey::InProgressIssuesHint,
            MessageKey::CapacityRowAriaLabel {
                points: 8,
                from: "2026-08-01".to_string(),
                to: "2026-08-31".to_string(),
            },
            // GRAM-002 (§10.59): a singular sample per count-bearing
            // variant.
            MessageKey::CapacityRowAriaLabel {
                points: 1,
                from: "2026-08-01".to_string(),
                to: "2026-08-31".to_string(),
            },
            MessageKey::CloseOnDateSummary,
            MessageKey::CloseThisRowAriaLabel,
            MessageKey::CloseOnLabel,
            MessageKey::CloseButton,
            MessageKey::EditRowAriaLabel,
            MessageKey::RemoveThisRowAriaLabel,
            MessageKey::ChangePasswordSectionAriaLabel,
            MessageKey::ChangePasswordHeading,
            MessageKey::ChangePasswordEndsOtherSessionsHint,
            MessageKey::CurrentPasswordFieldLabel,
            MessageKey::NewPasswordFieldLabel,
            MessageKey::ConfirmNewPasswordFieldLabel,
            MessageKey::ChangePasswordButton,
            MessageKey::EmailNotificationsHeading,
            MessageKey::FirstTimeEmailPromptAriaLabel,
            MessageKey::EmailOptInPromptBody,
            MessageKey::EmailOptInYesButton,
            MessageKey::EmailOptInNoButton,
            MessageKey::EmailOptInOnStatus,
            MessageKey::EmailOptInOffStatus,
            MessageKey::NotificationPreferencesPageTitle,
            MessageKey::NotificationsSectionName,
            MessageKey::SilenceAllAriaLabel,
            MessageKey::SilenceAllButton,
            MessageKey::DefaultsInAppLead,
            MessageKey::PerKindDeliverySummary,
            MessageKey::ClickToExpandHint,
            MessageKey::NotificationKindsTableAriaLabel,
            MessageKey::KindColumnHeading,
            MessageKey::MinSeverityColumnHeading,
            MessageKey::ChannelStubDisclaimer,
            MessageKey::SavePreferencesButton,
            MessageKey::AllSeverityOption,
            MessageKey::WatchOnlySeverityOption,
            MessageKey::NoNotificationsYetStatus,
            MessageKey::UnreadOfTotalStatus {
                unread_count: 2,
                total: 5,
            },
            MessageKey::AllReadStatus { total: 5 },
            MessageKey::MarkAllReadAriaLabel,
            MessageKey::MarkAllReadButton,
            MessageKey::InboxEmptyMessage,
            MessageKey::InboxEmptyFooterLead,
            MessageKey::SettingsLinkWord,
            MessageKey::InboxEmptyFooterTail,
            MessageKey::NotificationListAriaLabel,
            MessageKey::UnreadWord,
            MessageKey::ReadWord,
            MessageKey::NotificationRowAriaLabel {
                is_unread: true,
                title: "Overload streak".to_string(),
                kind: NotificationKindLabel::BurnoutOverload,
                timestamp: "2026-08-11 09:00 UTC".to_string(),
            },
            MessageKey::SentViaPrefix,
            MessageKey::ViewContextLinkLabel,
            MessageKey::MarkAsReadAriaLabel,
            MessageKey::MarkReadButton,
            MessageKey::SilenceResumeBannerAriaLabel,
            MessageKey::SilenceResumeBannerMessage,
            MessageKey::ResumeNotificationsAriaLabel,
            MessageKey::ResumeNotificationsButton,
            MessageKey::SearchWord,
            MessageKey::SearchPageTitleWithQuery {
                q: "kanban".to_string(),
            },
            MessageKey::SearchFieldLabel,
            MessageKey::SearchPlaceholder,
            MessageKey::ResultsForHeadingPrefix,
            MessageKey::NoQueryGuidanceMessage,
            MessageKey::OpenIssuesSectionName,
            MessageKey::NoMatchesInCategoryMessage,
            MessageKey::PreviousPageLink,
            MessageKey::NextPageLink,
            MessageKey::MoreMatchesBeyondLastPageMessage,
            MessageKey::ProjectHitTypeLabel,
            MessageKey::OpenIssueHitTypePrefix {
                project_name: "Frontend Engineering".to_string(),
            },
            MessageKey::SubIssueHitTypePrefix {
                project_name: "Frontend Engineering".to_string(),
                parent_title: "Fix auth flow".to_string(),
            },
            MessageKey::WipLimitSavedFlash,
            MessageKey::CapacityRowAddedFlash,
            MessageKey::CapacityRowUpdatedFlash,
            MessageKey::CapacityRowRemovedFlash,
            MessageKey::RowClosedFlash,
            MessageKey::PreferencesSavedFlash,
            MessageKey::AllNotificationsSilencedFlash,
            MessageKey::MarkedAsReadFlash { count: 3 },
            MessageKey::ApiUnauthorizedMessage,
            MessageKey::ApiForbiddenMessage,
            MessageKey::ApiNotFoundMessage,
            MessageKey::ApiServiceUnavailableMessage,
            MessageKey::LoginPageTitle,
            MessageKey::RegisterPageTitle,
            MessageKey::SignInTaglineText,
            MessageKey::RegisterTaglineText,
            MessageKey::SignInWord,
            MessageKey::CreateAccountButton,
            MessageKey::PasswordFieldLabel,
            MessageKey::DisplayNameFieldLabel,
            MessageKey::PasswordMinLengthHint,
            MessageKey::PasswordLengthMessage,
            MessageKey::NoAccountPrompt,
            MessageKey::CreateOneLinkWord,
            MessageKey::AlreadyHaveAccountPrompt,
            MessageKey::InvalidCredentialsMessage,
            MessageKey::EmailAlreadyExistsMessage,
            MessageKey::SessionRevokedFlash,
            MessageKey::InvalidInputFallbackMessage,
            MessageKey::InvalidAssigneeMessage,
            MessageKey::SubIssueCannotNestLongMessage,
            MessageKey::SprintNameRequiredMessage,
            MessageKey::SubIssueFollowsParentSprintMessage,
            MessageKey::SprintsPersonalProjectMessage,
            MessageKey::SprintProjectTeamMismatchMessage,
            MessageKey::CannotAssignToCompletedSprintMessage,
            MessageKey::TeamNameRequiredMessage,
            MessageKey::SlugDerivationFailedMessage,
            MessageKey::InvalidRoleMessage,
            MessageKey::CapacityPointsRequiredMessage,
            MessageKey::WipLimitMustBePositiveIntegerMessage,
            MessageKey::PeriodStartMustBeDateFormatMessage,
            MessageKey::PeriodEndMustBeDateFormatMessage,
            MessageKey::CurrentPasswordIncorrectMessage,
            MessageKey::NewPasswordConfirmationMismatchMessage,
            MessageKey::PasswordChangedFlash,
            // -- I18N-006: peisear-core/src/lib.rs --
            MessageKey::WipAriaLabel {
                current_wip: 5,
                effective_wip_limit: 3,
                state: HealthStateLabel::Watch,
            },
            MessageKey::LongStaleAriaLabel {
                long_stale_count: 2,
                state: HealthStateLabel::Watch,
            },
            MessageKey::CompositeAriaLabel {
                state: HealthStateLabel::Good,
            },
            MessageKey::IndicatorAriaLabel {
                label: IndicatorLabel::Throughput,
                value: Box::new(MessageKey::IndicatorValueThroughput { done: 5, total: 7 }),
                state: HealthStateLabel::Good,
            },
            // -- HLT-001: peisear-web basis route / calculation --
            MessageKey::IndicatorBasisLinkText,
            MessageKey::IndicatorBasisLinkAriaLabel {
                label: IndicatorLabel::Throughput,
            },
            MessageKey::IndicatorBasisPageTitle {
                label: IndicatorLabel::Throughput,
            },
            MessageKey::IndicatorBasisAriaLabel {
                label: IndicatorLabel::Throughput,
            },
            MessageKey::IndicatorBasisEmptyMessage,
            MessageKey::IndicatorCalculationSummaryLabel,
            MessageKey::IndicatorCalculationThroughput {
                good_pct: 60,
                watch_pct: 30,
            },
            MessageKey::IndicatorCalculationStaleness {
                watch_days: 14,
                concern_days: 28,
            },
            // GRAM-002 round 2 (§10.59): a singular sample, both
            // count-bearing fields at once (the shape round 1's own
            // BurnoutSummaryBoth sample already used) -- `watch_days`
            // appears twice in this one sentence, `concern_days` once.
            MessageKey::IndicatorCalculationStaleness {
                watch_days: 1,
                concern_days: 1,
            },
            MessageKey::IndicatorCalculationActivity {
                good_count: 5,
                watch_count: 1,
                window_days: 14,
            },
            MessageKey::IndicatorCalculationActivity {
                good_count: 5,
                watch_count: 1,
                window_days: 1,
            },
            MessageKey::IndicatorCalculationBusFactor {
                watch_pct: 60,
                concern_pct: 80,
            },
            MessageKey::IndicatorCalculationLongStale {
                watch_pct: 20,
                concern_pct: 40,
                window_days: 14,
            },
            MessageKey::IndicatorCalculationLongStale {
                watch_pct: 20,
                concern_pct: 40,
                window_days: 1,
            },
            MessageKey::IndicatorCalculationWipCompliance {
                watch_pct: 1,
                concern_pct: 50,
            },
            // -- I18N-006: peisear-storage/src/user_capacities.rs --
            MessageKey::PeriodStartMustPrecedeEndMessage,
            MessageKey::CapacityPeriodOverlapMessage {
                row_id: "row-1".to_string(),
                period_start: "2026-08-01".to_string(),
                period_end: "2026-08-14".to_string(),
                points: 10,
            },
            // -- I18N-006: peisear-storage/src/sprints.rs --
            MessageKey::SprintEndDateMustBeOnOrAfterStartMessage,
            MessageKey::SprintAlreadyActiveMessage,
            MessageKey::SprintCannotRestartCompletedMessage,
            MessageKey::OtherSprintActiveInTeamMessage {
                sprint_name: "Sprint 4".to_string(),
            },
            MessageKey::SprintNotStartedYetMessage,
            MessageKey::SprintAlreadyCompletedMessage,
            MessageKey::SprintNotCompletedMessage,
            MessageKey::SprintActiveCannotBeDeletedMessage,
            // -- I18N-006: peisear-storage/src/teams.rs --
            MessageKey::TeamSlugCannotBeEmptyMessage,
            MessageKey::TeamSlugAlreadyExistsMessage {
                slug: "frontend-engineering".to_string(),
            },
            MessageKey::UserAlreadyTeamMemberMessage {
                user_id: "user-1".to_string(),
            },
            // -- I18N-006: peisear-storage/src/issues.rs (translate_trigger_error) --
            MessageKey::SubIssueCannotHaveSubIssueMessage,
            MessageKey::SubIssueMustShareProjectMessage,
            MessageKey::IssueCannotBeOwnParentMessage,
            MessageKey::CannotDemoteIssueWithSubIssuesMessage,
            MessageKey::IssuePlannedEndBeforeStartMessage,
            // -- I18N-006: handlers/api_users.rs (BurnoutSignal.label) --
            MessageKey::OverloadStreakSignalMessage {
                overload_streak_days: 3,
                window_days: 5,
            },
            // GRAM-002 round 2 (§10.59): a singular sample, both
            // count-bearing fields at once.
            MessageKey::OverloadStreakSignalMessage {
                overload_streak_days: 1,
                window_days: 1,
            },
            MessageKey::StalledAssignedSignalMessage {
                stalled_assigned_max_days: 10,
            },
            MessageKey::StalledAssignedSignalMessage {
                stalled_assigned_max_days: 1,
            },
            MessageKey::EstimationDriftUpSignalMessage,
            MessageKey::EstimationDriftDownSignalMessage,
            MessageKey::CognitiveSwitchingSignalMessage {
                switches_per_day_median: 1.8,
            },
            // -- I18N-007: components/issues.rs (render_trend_chip) --
            MessageKey::TrendLabelFlat,
            MessageKey::TrendAriaFlat,
            // -- I18N-007: components/issues.rs (composite_row) --
            MessageKey::CompositeLabel,
            // -- I18N-007: components/sprints.rs (burndown legend) --
            MessageKey::BurndownLegendCommitted,
            MessageKey::BurndownLegendCompleted,
            // -- I18N-007: components/me.rs --
            MessageKey::CurrentLoadSectionLabel,
            MessageKey::LoadWithCapacityValue {
                in_flight_points: 4,
                capacity_points: 10,
            },
            MessageKey::LoadNoCapacityValue {
                in_flight_points: 4,
            },
            MessageKey::RecentThroughputValue {
                recent_done_count: 2,
                window_days: 14,
            },
            MessageKey::ProjectCalendarPrivacyFootnote,
            MessageKey::PersonalCalendarPrivacyFootnote,
            MessageKey::PersonalCalendarPageTitle,
            MessageKey::ProjectCalendarPageTitle {
                project_name: "Website".to_string(),
            },
            MessageKey::CalendarBreadcrumbWord,
            MessageKey::CalendarCellAriaLabel {
                month: 5,
                day: 3,
                count: 2,
            },
            // GRAM-002 (§10.59): a singular sample per count-bearing
            // variant.
            MessageKey::CalendarCellAriaLabel {
                month: 5,
                day: 3,
                count: 1,
            },
            MessageKey::CalendarUtcNote,
            MessageKey::SprintBandAriaLabel {
                sprint_name: "Sprint 4".to_string(),
            },
            MessageKey::NoPlannedIssuesMessage,
            MessageKey::CalendarViewSwitcherAriaLabel,
            MessageKey::CalendarMoreIssuesLabel { count: 3 },
            MessageKey::ConfirmDeleteHeading {
                entity_name: "Customer Portal".to_string(),
            },
            MessageKey::ConfirmDeleteCannotBeUndoneNote,
            MessageKey::ConfirmDeleteProjectCascadeNote,
            MessageKey::ConfirmDeleteSprintPlannedNote,
            MessageKey::ConfirmDeleteSprintCompletedNote,
            MessageKey::StatusChangedAnnouncement {
                status: IssueStatusLabel::Done,
            },
            MessageKey::UndoButtonLabel,
            MessageKey::StatusChangeUndoConflictMessage,
            MessageKey::StatusChangeUndoUnavailableMessage,
            MessageKey::StatusChangeUndoUnconfirmedMessage,
            MessageKey::BoardReloadMessage,
            MessageKey::BoardConflictMessage,
            MessageKey::BoardUnavailableMessage,
            MessageKey::BoardUnconfirmedMessage,
            // Both the singular and plural templates render different
            // text (`en.rs` branches on `sub_issue_count == 1`), so
            // both need a sample -- one representative value would
            // leave whichever branch it didn't pick unexercised by
            // this guard.
            MessageKey::ConfirmDeleteIssueCascadeNote { sub_issue_count: 1 },
            MessageKey::ConfirmDeleteIssueCascadeNote { sub_issue_count: 2 },
            MessageKey::CalendarRescheduledAnnouncement {
                time_label: "09:00–10:30".to_string(),
            },
            MessageKey::CalendarRescheduleConflictMessage,
            MessageKey::CalendarRescheduleUnavailableMessage,
            MessageKey::CalendarRescheduleUnconfirmedMessage,
            MessageKey::ScheduleMoveHeading,
            MessageKey::ScheduleMoveHelperText,
            MessageKey::ScheduleMoveButton,
            MessageKey::ScheduleReadOnlyLabel {
                formatted: "2026-12-11".to_string(),
            },
            MessageKey::IssueHasNoScheduledStartMessage,
            MessageKey::CalendarMovedToFlash {
                date_label: "Friday, October 10".to_string(),
            },
            MessageKey::CommentsSectionHeading,
            MessageKey::CommentsEmptyMessage,
            MessageKey::CommentAriaLabel {
                author: "Jordan Lee".to_string(),
                instant: "2026-12-11 10:23".to_string(),
            },
            MessageKey::CommentBodyFieldLabel,
            MessageKey::PostCommentButton,
            MessageKey::CommentBodyRequiredMessage,
            MessageKey::CommentBodyTooLongMessage,
            MessageKey::ConfirmDeleteCommentNote,
            MessageKey::DeleteCommentAriaLabel {
                author: "Jordan Lee".to_string(),
                instant: "2026-12-11 10:23".to_string(),
            },
            MessageKey::CommentDeletedFlash,
            MessageKey::QuestionAskedLabel,
            MessageKey::QuestionAnsweredLabel,
            MessageKey::QuestionWithdrawnLabel,
            MessageKey::AskQuestionCheckboxLabel,
            MessageKey::AnswerQuestionButton,
            MessageKey::WithdrawQuestionButton,
            MessageKey::AnswerQuestionAriaLabel {
                author: "Jordan Lee".to_string(),
                instant: "2026-12-11 10:23".to_string(),
            },
            MessageKey::WithdrawQuestionAriaLabel {
                author: "Jordan Lee".to_string(),
                instant: "2026-12-11 10:23".to_string(),
            },
        ];
        keys.extend(
            CalendarViewLabel::all()
                .into_iter()
                .map(|view| MessageKey::CalendarViewName { view }),
        );
        keys.extend(
            HealthStateLabel::all()
                .into_iter()
                .map(|state| MessageKey::CrowdingChipAriaLabel { state }),
        );
        keys.extend(TrendDirectionLabel::all().into_iter().map(|direction| {
            MessageKey::TrendLabel {
                direction,
                delta: 3,
            }
        }));
        keys.extend(TrendDirectionLabel::all().into_iter().map(|direction| {
            MessageKey::TrendAriaLabel {
                direction,
                delta: 3,
            }
        }));
        // GRAM-002 (§10.59): a singular sample per count-bearing
        // variant.
        keys.extend(TrendDirectionLabel::all().into_iter().map(|direction| {
            MessageKey::TrendAriaLabel {
                direction,
                delta: 1,
            }
        }));
        keys.extend(
            EntityKind::all()
                .into_iter()
                .map(|entity| MessageKey::OptimisticLockConflict { entity }),
        );
        keys.extend(
            EntityKind::all()
                .into_iter()
                .map(|entity| MessageKey::ApiOptimisticLockConflictMessage { entity }),
        );
        keys.extend(
            Field::all()
                .into_iter()
                .map(|field| MessageKey::FieldRequired { field }),
        );
        keys.extend(
            Field::all()
                .into_iter()
                .map(|field| MessageKey::FieldMustBeDateFormat { field }),
        );
        keys.extend(
            Field::all()
                .into_iter()
                .map(|field| MessageKey::FieldMustBeDatetimeFormat { field }),
        );
        keys.extend(
            Field::all()
                .into_iter()
                .map(|field| MessageKey::FieldMustBePositiveInteger { field }),
        );
        // Every IndicatorLabel value, exercised through the
        // single-label health-summary key and the standalone name.
        keys.extend(
            IndicatorLabel::all()
                .into_iter()
                .map(|label| MessageKey::HealthSummaryOneWatch { label }),
        );
        keys.extend(
            IndicatorLabel::all()
                .into_iter()
                .map(|label| MessageKey::IndicatorName { label }),
        );
        // Every IndicatorLabel value again, through the description
        // key I18N-006 adds (IndicatorKind::description() absorption).
        keys.extend(
            IndicatorLabel::all()
                .into_iter()
                .map(|label| MessageKey::IndicatorDescription { label }),
        );
        // Every NavSection value, per I18N-005a-review.md §2.
        keys.extend(
            NavSection::all()
                .into_iter()
                .map(|section| MessageKey::BackToSection { section }),
        );
        // Every IssueStatusLabel and PriorityLabel value, per I18N-005b's
        // absorption of IssueStatus::label()/Priority::label().
        keys.extend(
            IssueStatusLabel::all()
                .into_iter()
                .map(|label| MessageKey::IssueStatusName { label }),
        );
        keys.extend(
            PriorityLabel::all()
                .into_iter()
                .map(|label| MessageKey::PriorityName { label }),
        );
        // Every Field value, through the standalone label key
        // I18N-005b adds — FieldRequired/FieldMustBePositiveInteger
        // above already exercise every value through the validation
        // sentences; this exercises the same set through FieldLabel.
        keys.extend(
            Field::all()
                .into_iter()
                .map(|field| MessageKey::FieldLabel { field }),
        );
        // Every SprintStatusLabel and TeamRoleLabel value, per
        // I18N-005c's absorption of
        // SprintStatus::human_name()/TeamRole::human_name().
        keys.extend(
            SprintStatusLabel::all()
                .into_iter()
                .map(|label| MessageKey::SprintStatusName { label }),
        );
        keys.extend(
            TeamRoleLabel::all()
                .into_iter()
                .map(|label| MessageKey::TeamRoleName { label }),
        );
        // Every DriftDirectionLabel value, per I18N-005d's absorption
        // of DriftDirection's two local matches in me.rs.
        keys.extend(
            DriftDirectionLabel::all()
                .into_iter()
                .map(|direction| MessageKey::DriftDirectionWord { direction }),
        );
        keys.extend(DriftDirectionLabel::all().into_iter().map(|direction| {
            MessageKey::DriftAriaLabel {
                recent_median_days_per_point: 1.5,
                older_median_days_per_point: 1.2,
                window_days: 28,
                direction,
            }
        }));
        // GRAM-002 round 2 (§10.59): a singular sample per direction,
        // so the guard built in this round can see this variant's
        // count-bearing field at 1.
        keys.extend(DriftDirectionLabel::all().into_iter().map(|direction| {
            MessageKey::DriftAriaLabel {
                recent_median_days_per_point: 1.5,
                older_median_days_per_point: 1.2,
                window_days: 1,
                direction,
            }
        }));
        // Every NotificationKindLabel and NotificationChannelLabel
        // value, per I18N-005d's absorption of
        // notifications::kind::human_name()/channel::human_name().
        keys.extend(
            NotificationKindLabel::all()
                .into_iter()
                .map(|kind| MessageKey::NotificationKindName { kind }),
        );
        keys.extend(
            NotificationChannelLabel::all()
                .into_iter()
                .map(|channel| MessageKey::NotificationChannelName { channel }),
        );
        // `QA-009` §2: the preferences table's five per-kind aria-label
        // keys, missing from this enumeration since they were added —
        // never rendered through `find_violations` until this handoff.
        keys.extend(
            NotificationKindLabel::all()
                .into_iter()
                .map(|kind| MessageKey::NotificationKindPreferencesAriaLabel { kind }),
        );
        keys.extend(
            NotificationKindLabel::all()
                .into_iter()
                .map(|kind| MessageKey::InAppForKindAriaLabel { kind }),
        );
        keys.extend(
            NotificationKindLabel::all()
                .into_iter()
                .map(|kind| MessageKey::EmailForKindAriaLabel { kind }),
        );
        keys.extend(
            NotificationKindLabel::all()
                .into_iter()
                .map(|kind| MessageKey::WebhookForKindAriaLabel { kind }),
        );
        keys.extend(
            NotificationKindLabel::all()
                .into_iter()
                .map(|kind| MessageKey::MinSeverityForKindAriaLabel { kind }),
        );
        keys
    }
}
