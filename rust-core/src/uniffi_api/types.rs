use nythe_domain::alias_engine as domain_alias;
use nythe_domain::models as domain_models;
use nythe_domain::tracker_db as domain_tracker;
use nythe_runtime::app_shell as shell;
use nythe_runtime::skeleton;
use nythe_utils::SecretString;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SessionCapability {
    FullWeb,
    AccessKeyLite,
}

impl From<shell::SessionCapability> for SessionCapability {
    fn from(cap: shell::SessionCapability) -> Self {
        match cap {
            shell::SessionCapability::FullWeb => Self::FullWeb,
            shell::SessionCapability::AccessKeyLite => Self::AccessKeyLite,
        }
    }
}

impl From<SessionCapability> for shell::SessionCapability {
    fn from(cap: SessionCapability) -> Self {
        match cap {
            SessionCapability::FullWeb => Self::FullWeb,
            SessionCapability::AccessKeyLite => Self::AccessKeyLite,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Route {
    Home,
    Aliases,
    Recipients,
    Rules,
    Settings,
}

impl From<shell::Route> for Route {
    fn from(route: shell::Route) -> Self {
        match route {
            shell::Route::Home => Self::Home,
            shell::Route::Aliases => Self::Aliases,
            shell::Route::Recipients => Self::Recipients,
            shell::Route::Rules => Self::Rules,
            shell::Route::Settings => Self::Settings,
        }
    }
}

impl From<Route> for shell::Route {
    fn from(route: Route) -> Self {
        match route {
            Route::Home => Self::Home,
            Route::Aliases => Self::Aliases,
            Route::Recipients => Self::Recipients,
            Route::Rules => Self::Rules,
            Route::Settings => Self::Settings,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Sheet {
    CreateAlias,
    FilterOptions,
    ProfileMenu,
    Diagnostics,
    Account,
    Announcements,
    TrackersReport,
    ManageAlias,
    WildcardGen,
    ReverseSend,
    StepUpAuth,
    ConfirmDelete,
    ConfirmLogout,
}

impl From<shell::Sheet> for Sheet {
    fn from(sheet: shell::Sheet) -> Self {
        match sheet {
            shell::Sheet::CreateAlias => Self::CreateAlias,
            shell::Sheet::FilterOptions => Self::FilterOptions,
            shell::Sheet::ProfileMenu => Self::ProfileMenu,
            shell::Sheet::Diagnostics => Self::Diagnostics,
            shell::Sheet::Account => Self::Account,
            shell::Sheet::Announcements => Self::Announcements,
            shell::Sheet::TrackersReport => Self::TrackersReport,
            shell::Sheet::ManageAlias => Self::ManageAlias,
            shell::Sheet::WildcardGen => Self::WildcardGen,
            shell::Sheet::ReverseSend => Self::ReverseSend,
            shell::Sheet::StepUpAuth => Self::StepUpAuth,
            shell::Sheet::ConfirmDelete => Self::ConfirmDelete,
            shell::Sheet::ConfirmLogout => Self::ConfirmLogout,
        }
    }
}

impl From<Sheet> for shell::Sheet {
    fn from(sheet: Sheet) -> Self {
        match sheet {
            Sheet::CreateAlias => Self::CreateAlias,
            Sheet::FilterOptions => Self::FilterOptions,
            Sheet::ProfileMenu => Self::ProfileMenu,
            Sheet::Diagnostics => Self::Diagnostics,
            Sheet::Account => Self::Account,
            Sheet::Announcements => Self::Announcements,
            Sheet::TrackersReport => Self::TrackersReport,
            Sheet::ManageAlias => Self::ManageAlias,
            Sheet::WildcardGen => Self::WildcardGen,
            Sheet::ReverseSend => Self::ReverseSend,
            Sheet::StepUpAuth => Self::StepUpAuth,
            Sheet::ConfirmDelete => Self::ConfirmDelete,
            Sheet::ConfirmLogout => Self::ConfirmLogout,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct AppState {
    pub route: Route,
    pub sheet: Option<Sheet>,
    pub authenticated: bool,
    pub capability: SessionCapability,
    pub is_current_route_restricted: bool,
    pub can_go_back: bool,
    pub revision: u64,
}

impl From<shell::AppState> for AppState {
    fn from(state: shell::AppState) -> Self {
        Self {
            route: state.route.into(),
            sheet: state.sheet.map(Sheet::from),
            authenticated: state.authenticated,
            capability: state.capability.into(),
            is_current_route_restricted: state.is_current_route_restricted(),
            can_go_back: state.can_go_back(),
            revision: state.revision,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AppEvent {
    Authenticate { capability: SessionCapability },
    SignOut,
    Navigate { route: Route },
    OpenSheet { sheet: Sheet },
    CloseSheet,
    Back,
}

impl From<AppEvent> for shell::AppEvent {
    fn from(event: AppEvent) -> Self {
        match event {
            AppEvent::Authenticate { capability } => Self::Authenticate(capability.into()),
            AppEvent::SignOut => Self::SignOut,
            AppEvent::Navigate { route } => Self::Navigate(route.into()),
            AppEvent::OpenSheet { sheet } => Self::OpenSheet(sheet.into()),
            AppEvent::CloseSheet => Self::CloseSheet,
            AppEvent::Back => Self::Back,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Error)]
pub enum NytheCoreError {
    AuthenticationRequired,
    WebSessionRequired,
    NothingToGoBack,
}

impl fmt::Display for NytheCoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AuthenticationRequired => f.write_str("Authentication is required"),
            Self::WebSessionRequired => {
                f.write_str("This feature requires a full Email or Passkey session")
            }
            Self::NothingToGoBack => f.write_str("There is nothing to go back to"),
        }
    }
}

impl std::error::Error for NytheCoreError {}

impl From<shell::AppError> for NytheCoreError {
    fn from(error: shell::AppError) -> Self {
        match error {
            shell::AppError::AuthenticationRequired => Self::AuthenticationRequired,
            shell::AppError::WebSessionRequired => Self::WebSessionRequired,
            shell::AppError::NothingToGoBack => Self::NothingToGoBack,
        }
    }
}

/// Process-scoped Rust state owner exposed to Kotlin as a UniFFI object.
pub(super) const KEY_BASE_URL: &str = "base_url";
pub(super) const KEY_ACCESS_KEY: &str = "access_key";
pub(super) const KEY_BEARER_TOKEN: &str = "bearer_token";
pub(super) const KEY_ACCOUNT_EMAIL: &str = "account_email";
pub(super) const DEFAULT_API_BASE_URL: &str = "https://api.mailx.net";

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SessionSnapshot {
    pub authenticated: bool,
    pub is_web_session: bool,
    pub capability: SessionCapability,
    pub has_access_key: bool,
    pub base_url: String,
    pub account_email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ApiCallResult {
    pub ok: bool,
    pub data_json: String,
    pub error: Option<String>,
    pub error_code: Option<i64>,
}

impl ApiCallResult {
    #[cfg(feature = "network")]
    pub(super) fn success<T: serde::Serialize>(data: &T) -> Self {
        match serde_json::to_string(data) {
            Ok(data_json) => Self {
                ok: true,
                data_json,
                error: None,
                error_code: None,
            },
            Err(err) => Self::failure(err.to_string(), None),
        }
    }

    pub(super) fn failure(error: impl Into<String>, error_code: Option<i64>) -> Self {
        Self {
            ok: false,
            data_json: String::new(),
            error: Some(error.into()),
            error_code,
        }
    }

    #[cfg(feature = "network")]
    pub(super) fn from_nythe_error(error: &nythe_network::NytheError) -> Self {
        Self::failure(error.to_string(), error.error_code())
    }
}

#[derive(Clone)]
pub(super) struct ActiveSession {
    pub(super) base_url: String,
    pub(super) access_key: Option<SecretString>,
    pub(super) bearer_token: SecretString,
    pub(super) account_email: String,
    #[cfg(feature = "network")]
    pub(super) client: Option<nythe_network::NytheClient>,
}

impl ActiveSession {
    pub(super) fn capability(&self) -> shell::SessionCapability {
        if self.bearer_token.expose().starts_with("cookie:") {
            shell::SessionCapability::FullWeb
        } else {
            shell::SessionCapability::AccessKeyLite
        }
    }

    pub(super) fn snapshot(&self) -> SessionSnapshot {
        let token = self.bearer_token.expose();
        let is_web = token.starts_with("cookie:");
        SessionSnapshot {
            authenticated: !token.is_empty(),
            is_web_session: is_web,
            capability: if is_web {
                SessionCapability::FullWeb
            } else {
                SessionCapability::AccessKeyLite
            },
            has_access_key: self.access_key.is_some(),
            base_url: self.base_url.clone(),
            account_email: self.account_email.clone(),
        }
    }
}

pub(super) fn normalize_base_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return DEFAULT_API_BASE_URL.to_string();
    }
    #[cfg(feature = "network")]
    {
        nythe_network::NytheClient::normalize_base_url(trimmed)
    }
    #[cfg(not(feature = "network"))]
    {
        let stripped = trimmed.trim_end_matches('/');
        match stripped.to_ascii_lowercase().as_str() {
            "https://mailx.net" | "https://www.mailx.net" | "https://app.mailx.net" => {
                "https://api.mailx.net".to_string()
            }
            _ => stripped.to_string(),
        }
    }
}

pub(super) fn empty_session_snapshot(base_url: String) -> SessionSnapshot {
    SessionSnapshot {
        authenticated: false,
        is_web_session: false,
        capability: SessionCapability::FullWeb,
        has_access_key: false,
        base_url,
        account_email: String::new(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AliasOrigin {
    Manual,
    Inbound,
    Import,
}

impl From<domain_alias::AliasOrigin> for AliasOrigin {
    fn from(origin: domain_alias::AliasOrigin) -> Self {
        match origin {
            domain_alias::AliasOrigin::Manual => Self::Manual,
            domain_alias::AliasOrigin::Inbound => Self::Inbound,
            domain_alias::AliasOrigin::Import => Self::Import,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AliasChip {
    Deleted,
    BrokenDomain,
    HighSpam,
    Paused { days_left: u32 },
    Disabled,
    Wildcard,
}

impl From<domain_alias::AliasChip> for AliasChip {
    fn from(chip: domain_alias::AliasChip) -> Self {
        match chip {
            domain_alias::AliasChip::Deleted => Self::Deleted,
            domain_alias::AliasChip::BrokenDomain => Self::BrokenDomain,
            domain_alias::AliasChip::HighSpam => Self::HighSpam,
            domain_alias::AliasChip::Paused { days_left } => Self::Paused { days_left },
            domain_alias::AliasChip::Disabled => Self::Disabled,
            domain_alias::AliasChip::Wildcard => Self::Wildcard,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AliasKind {
    Standard,
    Wildcard,
}

impl From<domain_alias::AliasKind> for AliasKind {
    fn from(kind: domain_alias::AliasKind) -> Self {
        match kind {
            domain_alias::AliasKind::Standard => Self::Standard,
            domain_alias::AliasKind::Wildcard => Self::Wildcard,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasRow {
    pub id: String,
    pub local: String,
    pub domain: String,
    pub description: String,
    pub kind: AliasKind,
    pub origin: AliasOrigin,
    pub domain_broken: bool,
    pub enabled: bool,
    pub deleted: bool,
    pub chip: Option<AliasChip>,
    pub pinned: bool,
    pub tint: u8,
    pub forwards: u32,
    pub blocks: u32,
    pub replies: u32,
    pub sends: u32,
}

impl From<domain_alias::AliasRow> for AliasRow {
    fn from(row: domain_alias::AliasRow) -> Self {
        Self {
            id: row.id,
            local: row.local,
            domain: row.domain,
            description: row.description,
            kind: row.kind.into(),
            origin: row.origin.into(),
            domain_broken: row.domain_broken,
            enabled: row.enabled,
            deleted: row.deleted,
            chip: row.chip.map(AliasChip::from),
            pinned: row.pinned,
            tint: row.tint,
            forwards: row.forwards,
            blocks: row.blocks,
            replies: row.replies,
            sends: row.sends,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasQuery {
    pub chip_key: String,
    pub search_query: String,
    pub sort_field: String,
    pub sort_descending: bool,
    pub pinned_first: bool,
}

impl From<AliasQuery> for domain_alias::AliasQuerySpec {
    fn from(query: AliasQuery) -> Self {
        Self {
            chip_key: query.chip_key,
            search_query: query.search_query,
            sort_field: query.sort_field,
            sort_descending: query.sort_descending,
            pinned_first: query.pinned_first,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasPage {
    pub rows: Vec<AliasRow>,
    pub total: u32,
}

impl From<domain_alias::AliasPage> for AliasPage {
    fn from(page: domain_alias::AliasPage) -> Self {
        Self {
            rows: page.rows.into_iter().map(AliasRow::from).collect(),
            total: page.total,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum SubscriptionBanner {
    None,
    GracePeriod { active_until: String },
    LimitedAccess { active_until: String },
    PendingDelete { terminated_at: String },
    Outage,
}

impl From<domain_models::SubscriptionBanner> for SubscriptionBanner {
    fn from(banner: domain_models::SubscriptionBanner) -> Self {
        match banner {
            domain_models::SubscriptionBanner::None => Self::None,
            domain_models::SubscriptionBanner::GracePeriod { active_until } => {
                Self::GracePeriod { active_until }
            }
            domain_models::SubscriptionBanner::LimitedAccess { active_until } => {
                Self::LimitedAccess { active_until }
            }
            domain_models::SubscriptionBanner::PendingDelete { terminated_at } => {
                Self::PendingDelete { terminated_at }
            }
            domain_models::SubscriptionBanner::Outage => Self::Outage,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DailyTelemetryPoint {
    pub date_iso: String,
    pub label: String,
    pub forwards: i64,
    pub blocks: i64,
    pub replies: i64,
    pub sends: i64,
    pub fail_bounces: i64,
}

impl From<domain_models::DailyStatPoint> for DailyTelemetryPoint {
    fn from(pt: domain_models::DailyStatPoint) -> Self {
        Self {
            date_iso: pt.date_iso,
            label: pt.label,
            forwards: pt.forwards,
            blocks: pt.blocks,
            replies: pt.replies,
            sends: pt.sends,
            fail_bounces: pt.fail_bounces,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct OverviewSnapshot {
    pub is_web_session: bool,
    pub total_events_90d: u64,
    pub forwards_90d: u64,
    pub blocks_90d: u64,
    pub replies_90d: u64,
    pub sends_90d: u64,
    pub delivered_rate_pct: u8,
    pub blocked_rate_pct: u8,
    pub outbound_rate_pct: u8,
    pub total_aliases: u32,
    pub active_aliases: u32,
    pub inactive_aliases: u32,
    pub pinned_aliases: u32,
    pub wildcard_aliases: u32,
    pub high_spam_aliases: u32,
    pub broken_domain_aliases: u32,
    pub daily_points: Vec<DailyTelemetryPoint>,
    pub week_total_events: u64,
    pub week_forwards: u64,
    pub week_blocks: u64,
    pub week_replies: u64,
    pub week_sends: u64,
    pub trackers_blocked: bool,
    pub pgp_active: bool,
    pub header_stripped: bool,
    pub subscription_banner: SubscriptionBanner,
    pub can_create_alias: bool,
    pub spotlight_rows: Vec<AliasRow>,
}

impl From<skeleton::OverviewSnapshot> for OverviewSnapshot {
    fn from(snap: skeleton::OverviewSnapshot) -> Self {
        Self {
            is_web_session: snap.is_web_session,
            total_events_90d: snap.total_events_90d,
            forwards_90d: snap.forwards_90d,
            blocks_90d: snap.blocks_90d,
            replies_90d: snap.replies_90d,
            sends_90d: snap.sends_90d,
            delivered_rate_pct: snap.delivered_rate_pct,
            blocked_rate_pct: snap.blocked_rate_pct,
            outbound_rate_pct: snap.outbound_rate_pct,
            total_aliases: snap.total_aliases,
            active_aliases: snap.active_aliases,
            inactive_aliases: snap.inactive_aliases,
            pinned_aliases: snap.pinned_aliases,
            wildcard_aliases: snap.wildcard_aliases,
            high_spam_aliases: snap.high_spam_aliases,
            broken_domain_aliases: snap.broken_domain_aliases,
            daily_points: snap
                .daily_points
                .into_iter()
                .map(DailyTelemetryPoint::from)
                .collect(),
            week_total_events: snap.week_total_events,
            week_forwards: snap.week_forwards,
            week_blocks: snap.week_blocks,
            week_replies: snap.week_replies,
            week_sends: snap.week_sends,
            trackers_blocked: snap.trackers_blocked,
            pgp_active: snap.pgp_active,
            header_stripped: snap.header_stripped,
            subscription_banner: snap.subscription_banner.into(),
            can_create_alias: snap.can_create_alias,
            spotlight_rows: snap
                .spotlight_rows
                .into_iter()
                .map(AliasRow::from)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TrackerFindingRecord {
    pub domain: String,
    pub element: String,
    pub element_label: String,
    pub reason: String,
    pub reason_label: String,
    pub vendor_name: String,
    pub category: String,
    pub severity: String,
    pub technical_summary: String,
}

impl From<domain_tracker::EnrichedTrackerFinding> for TrackerFindingRecord {
    fn from(f: domain_tracker::EnrichedTrackerFinding) -> Self {
        Self {
            domain: f.domain,
            element: f.element,
            element_label: f.element_label,
            reason: f.reason,
            reason_label: f.reason_label,
            vendor_name: f.vendor_name,
            category: f.category,
            severity: f.severity,
            technical_summary: f.technical_summary,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TrackersReportResult {
    pub ok: bool,
    pub error: Option<String>,
    pub total: u32,
    pub high_severity_count: u32,
    pub pixel_beacon_count: u32,
    pub link_redirect_count: u32,
    pub unique_domains: Vec<String>,
    pub findings: Vec<TrackerFindingRecord>,
}
