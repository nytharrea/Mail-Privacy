//! Typed UniFFI boundary.
//!
//! The records, enums and errors below mirror the pure `mailx_runtime` and
//! `mailx_domain` types so that the core crates stay free of FFI dependencies.
//! Every mapping is an exhaustive `match`, so adding a variant on either side
//! fails to compile until the mirror is updated.
use crate::secure_store_port::{SecureStorePort, SecureStorePortError};
use mailx_domain::alias_engine as domain_alias;
use mailx_domain::models as domain_models;
use mailx_domain::tracker_db as domain_tracker;
use mailx_runtime::app_shell as shell;
use mailx_runtime::skeleton;
use mailx_security::secure_store::validate_secure_store_key;
use mailx_utils::SecretString;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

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
pub enum MailxCoreError {
    AuthenticationRequired,
    WebSessionRequired,
    NothingToGoBack,
}

impl fmt::Display for MailxCoreError {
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

impl std::error::Error for MailxCoreError {}

impl From<shell::AppError> for MailxCoreError {
    fn from(error: shell::AppError) -> Self {
        match error {
            shell::AppError::AuthenticationRequired => Self::AuthenticationRequired,
            shell::AppError::WebSessionRequired => Self::WebSessionRequired,
            shell::AppError::NothingToGoBack => Self::NothingToGoBack,
        }
    }
}

/// Process-scoped Rust state owner exposed to Kotlin as a UniFFI object.
const KEY_BASE_URL: &str = "base_url";
const KEY_ACCESS_KEY: &str = "access_key";
const KEY_BEARER_TOKEN: &str = "bearer_token";
const KEY_ACCOUNT_EMAIL: &str = "account_email";
const DEFAULT_API_BASE_URL: &str = "https://api.mailx.net";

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
    fn success<T: serde::Serialize>(data: &T) -> Self {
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

    fn failure(error: impl Into<String>, error_code: Option<i64>) -> Self {
        Self {
            ok: false,
            data_json: String::new(),
            error: Some(error.into()),
            error_code,
        }
    }

    #[cfg(feature = "network")]
    fn from_mailx_error(error: &mailx_network::MailxError) -> Self {
        Self::failure(error.to_string(), error.error_code())
    }
}

#[derive(Clone)]
struct ActiveSession {
    base_url: String,
    access_key: Option<SecretString>,
    bearer_token: SecretString,
    account_email: String,
    #[cfg(feature = "network")]
    client: Option<mailx_network::MailxClient>,
}

impl ActiveSession {
    fn capability(&self) -> shell::SessionCapability {
        if self.bearer_token.expose().starts_with("cookie:") {
            shell::SessionCapability::FullWeb
        } else {
            shell::SessionCapability::AccessKeyLite
        }
    }

    fn snapshot(&self) -> SessionSnapshot {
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

fn normalize_base_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return DEFAULT_API_BASE_URL.to_string();
    }
    #[cfg(feature = "network")]
    {
        mailx_network::MailxClient::normalize_base_url(trimmed)
    }
    #[cfg(not(feature = "network"))]
    {
        let stripped = trimmed.trim_end_matches('/');
        match stripped.to_ascii_lowercase().as_str() {
            "https://mailx.net" | "https://www.mailx.net" | "https://app.mailx.net" => {
                DEFAULT_API_BASE_URL.to_string()
            }
            _ => stripped.to_string(),
        }
    }
}

fn empty_session_snapshot(base_url: String) -> SessionSnapshot {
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

#[derive(uniffi::Object)]
pub struct MailxCore {
    inner: mailx_runtime::MailxCore,
    secure_store: Mutex<Option<Arc<dyn SecureStorePort>>>,
    session: Mutex<Option<ActiveSession>>,
    aliases_cache: Mutex<Vec<mailx_domain::models::Alias>>,
}

#[uniffi::export]
impl MailxCore {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: mailx_runtime::MailxCore::new(),
            secure_store: Mutex::new(None),
            session: Mutex::new(None),
            aliases_cache: Mutex::new(Vec::new()),
        })
    }

    pub fn set_cached_aliases_json(&self, aliases_json: String) -> u32 {
        let trimmed = aliases_json.trim();
        let parsed: Vec<mailx_domain::models::Alias> = if trimmed.is_empty() {
            Vec::new()
        } else {
            serde_json::from_str(trimmed).unwrap_or_default()
        };
        let count = parsed.len().min(u32::MAX as usize) as u32;
        *self.aliases_slot() = parsed;
        count
    }

    pub fn alias_rows(&self, query: AliasQuery, now_unix: i64) -> AliasPage {
        let guard = self.aliases_slot();
        let spec: domain_alias::AliasQuerySpec = query.into();
        domain_alias::build_alias_page(&guard, &spec, now_unix).into()
    }

    pub fn autofill_suggestions(
        &self,
        query_host_or_package: String,
        now_unix: i64,
    ) -> Vec<AliasRow> {
        let guard = self.aliases_slot();
        domain_alias::resolve_autofill_suggestions(&guard, &query_host_or_package, now_unix, 5)
            .into_iter()
            .map(AliasRow::from)
            .collect()
    }

    pub fn extract_service_label(&self, raw_host_or_package: String) -> String {
        domain_alias::extract_service_label(&raw_host_or_package)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compute_overview_snapshot(
        &self,
        raw_stats_json: String,
        raw_subscription_json: String,
        trackers_blocked: bool,
        pgp_active: bool,
        header_stripped: bool,
        now_unix: i64,
    ) -> OverviewSnapshot {
        let is_web_session = self.session_snapshot().is_web_session;
        let guard = self.aliases_slot();
        skeleton::compute_overview_snapshot(
            &guard,
            &raw_stats_json,
            &raw_subscription_json,
            is_web_session,
            trackers_blocked,
            pgp_active,
            header_stripped,
            now_unix,
        )
        .into()
    }

    pub fn decode_trackers_deep_link(&self, raw_url_or_fragment: String) -> TrackersReportResult {
        match skeleton::decode_trackers_snapshot(&raw_url_or_fragment) {
            Ok(snap) => TrackersReportResult {
                ok: true,
                error: None,
                total: snap.total,
                high_severity_count: snap.high_severity_count,
                pixel_beacon_count: snap.pixel_beacon_count,
                link_redirect_count: snap.link_redirect_count,
                unique_domains: snap.unique_domains,
                findings: snap
                    .findings
                    .into_iter()
                    .map(TrackerFindingRecord::from)
                    .collect(),
            },
            Err(err) => TrackersReportResult {
                ok: false,
                error: Some(err),
                total: 0,
                high_severity_count: 0,
                pixel_beacon_count: 0,
                link_redirect_count: 0,
                unique_domains: Vec::new(),
                findings: Vec::new(),
            },
        }
    }

    pub fn clear_cached_aliases(&self) {
        self.aliases_slot().clear();
    }

    pub fn state(&self) -> AppState {
        self.inner.state().into()
    }

    pub fn dispatch(&self, event: AppEvent) -> Result<AppState, MailxCoreError> {
        let next = self.inner.dispatch(event.into())?;
        Ok(next.into())
    }

    /// Attach the Android Keystore/Tink adapter for this process.
    pub fn attach_secure_store(&self, store: Arc<dyn SecureStorePort>) {
        *self.store_slot() = Some(store);
    }

    pub fn secure_store_get(&self, key: String) -> Result<Option<Vec<u8>>, SecureStorePortError> {
        validate_secure_store_key(&key)?;
        self.attached_store()?.get(key)
    }

    pub fn secure_store_put(
        &self,
        key: String,
        value: Vec<u8>,
    ) -> Result<(), SecureStorePortError> {
        validate_secure_store_key(&key)?;
        self.attached_store()?.put(key, value)
    }

    pub fn secure_store_delete(&self, key: String) -> Result<(), SecureStorePortError> {
        validate_secure_store_key(&key)?;
        self.attached_store()?.delete(key)
    }

    pub fn session_snapshot(&self) -> SessionSnapshot {
        let guard = self.session_slot();
        match guard.as_ref() {
            Some(active) => active.snapshot(),
            None => empty_session_snapshot(DEFAULT_API_BASE_URL.to_string()),
        }
    }

    pub fn restore_session(&self) -> Result<SessionSnapshot, SecureStorePortError> {
        let store = self.attached_store()?;
        let base_url = normalize_base_url(&read_utf8_key(&store, KEY_BASE_URL)?);
        let access_key = read_utf8_key(&store, KEY_ACCESS_KEY)?.trim().to_string();
        let bearer_token = read_utf8_key(&store, KEY_BEARER_TOKEN)?.trim().to_string();
        let account_email = read_utf8_key(&store, KEY_ACCOUNT_EMAIL)?.trim().to_string();

        if bearer_token.is_empty() {
            *self.session_slot() = None;
            let _ = self.inner.dispatch(shell::AppEvent::SignOut);
            return Ok(empty_session_snapshot(base_url));
        }

        let active = ActiveSession {
            base_url,
            access_key: (!access_key.is_empty()).then(|| SecretString::new(access_key)),
            bearer_token: SecretString::new(bearer_token),
            account_email,
            #[cfg(feature = "network")]
            client: None,
        };
        let cap = active.capability();
        let snapshot = active.snapshot();
        *self.session_slot() = Some(active);
        let _ = self.inner.dispatch(shell::AppEvent::Authenticate(cap));
        Ok(snapshot)
    }

    pub fn save_session(
        &self,
        base_url: String,
        access_key: String,
        bearer_token: String,
        account_email: String,
    ) -> Result<SessionSnapshot, SecureStorePortError> {
        let store = self.attached_store()?;
        let normalized_url = normalize_base_url(&base_url);
        let trimmed_key = access_key.trim().to_string();
        let trimmed_token = bearer_token.trim().to_string();
        let trimmed_email = account_email.trim().to_string();

        store.put(KEY_BASE_URL.to_string(), normalized_url.as_bytes().to_vec())?;
        store.put(KEY_ACCESS_KEY.to_string(), trimmed_key.as_bytes().to_vec())?;
        store.put(
            KEY_BEARER_TOKEN.to_string(),
            trimmed_token.as_bytes().to_vec(),
        )?;
        store.put(
            KEY_ACCOUNT_EMAIL.to_string(),
            trimmed_email.as_bytes().to_vec(),
        )?;

        if trimmed_token.is_empty() {
            *self.session_slot() = None;
            let _ = self.inner.dispatch(shell::AppEvent::SignOut);
            return Ok(empty_session_snapshot(normalized_url));
        }

        let active = ActiveSession {
            base_url: normalized_url,
            access_key: (!trimmed_key.is_empty()).then(|| SecretString::new(trimmed_key)),
            bearer_token: SecretString::new(trimmed_token),
            account_email: trimmed_email,
            #[cfg(feature = "network")]
            client: None,
        };
        let cap = active.capability();
        let snapshot = active.snapshot();
        *self.session_slot() = Some(active);
        let _ = self.inner.dispatch(shell::AppEvent::Authenticate(cap));
        Ok(snapshot)
    }

    pub fn rotate_session_token(
        &self,
        expected_token: String,
        new_token: String,
    ) -> Result<bool, SecureStorePortError> {
        let trimmed_new = new_token.trim().to_string();
        if trimmed_new.is_empty() {
            return Ok(false);
        }
        let store = self.attached_store()?;
        let mut guard = self.session_slot();
        let Some(active) = guard.as_mut() else {
            return Ok(false);
        };
        let expected_secret = SecretString::new(expected_token.trim());
        let next_secret = SecretString::new(trimmed_new.clone());
        if active.bearer_token != expected_secret || active.bearer_token == next_secret {
            return Ok(false);
        }
        store.put(KEY_BEARER_TOKEN.to_string(), trimmed_new.into_bytes())?;
        active.bearer_token = next_secret;
        #[cfg(feature = "network")]
        if let Some(client) = &active.client {
            let key = active.access_key.as_ref().map(|k| k.expose().to_string());
            client.set_credentials(key, Some(active.bearer_token.expose().to_string()));
        }
        Ok(true)
    }

    pub fn clear_session(&self) -> Result<SessionSnapshot, SecureStorePortError> {
        let store = self.attached_store()?;
        let base_url = self
            .session_slot()
            .as_ref()
            .map(|s| s.base_url.clone())
            .unwrap_or_else(|| DEFAULT_API_BASE_URL.to_string());
        store.delete(KEY_ACCESS_KEY.to_string())?;
        store.delete(KEY_BEARER_TOKEN.to_string())?;
        store.delete(KEY_ACCOUNT_EMAIL.to_string())?;
        *self.session_slot() = None;
        self.aliases_slot().clear();
        let _ = self.inner.dispatch(shell::AppEvent::SignOut);
        Ok(empty_session_snapshot(base_url))
    }

    pub fn login_with_access_key(&self, base_url: String, access_key: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let client = match mailx_network::MailxClient::new(&base_url, true) {
                Ok(c) => c,
                Err(e) => return ApiCallResult::from_mailx_error(&e),
            };
            let res = match client.authenticate(&access_key) {
                Ok(r) => r,
                Err(e) => return ApiCallResult::from_mailx_error(&e),
            };
            let email = self.session_snapshot().account_email;
            let saved = self.save_session(base_url, access_key, res.token.clone(), email);
            if let Err(e) = saved {
                return ApiCallResult::failure(e.to_string(), None);
            }
            ApiCallResult::success(&res)
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (base_url, access_key);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn login_with_password(
        &self,
        base_url: String,
        email: String,
        password: String,
        otp: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let client = match mailx_network::MailxClient::new(&base_url, true) {
                Ok(c) => c,
                Err(e) => return ApiCallResult::from_mailx_error(&e),
            };
            let res = match client.login_with_credentials(&email, &password, &otp) {
                Ok(r) => r,
                Err(e) => return ApiCallResult::from_mailx_error(&e),
            };
            let saved = self.save_session(base_url, String::new(), res.token.clone(), email);
            if let Err(e) = saved {
                return ApiCallResult::failure(e.to_string(), None);
            }
            ApiCallResult::success(&res)
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (base_url, email, password, otp);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn passkey_login_begin(&self, base_url: String, email: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let client = match mailx_network::MailxClient::new(&base_url, true) {
                Ok(c) => c,
                Err(e) => return ApiCallResult::from_mailx_error(&e),
            };
            match client.passkey_login_begin(&email) {
                Ok(res) => ApiCallResult::success(&res),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (base_url, email);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn passkey_login_finish(
        &self,
        base_url: String,
        ceremony_cookie: String,
        credential_json: String,
        discoverable: bool,
        fallback_email: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let client = match mailx_network::MailxClient::new(&base_url, true) {
                Ok(c) => c,
                Err(e) => return ApiCallResult::from_mailx_error(&e),
            };
            let res = match client.passkey_login_finish(
                &ceremony_cookie,
                &credential_json,
                discoverable,
                &fallback_email,
            ) {
                Ok(r) => r,
                Err(e) => return ApiCallResult::from_mailx_error(&e),
            };
            let email = if res.recipient.trim().is_empty() {
                fallback_email
            } else {
                res.recipient.clone()
            };
            let saved = self.save_session(base_url, String::new(), res.token.clone(), email);
            if let Err(e) = saved {
                return ApiCallResult::failure(e.to_string(), None);
            }
            ApiCallResult::success(&res)
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (
                base_url,
                ceremony_cookie,
                credential_json,
                discoverable,
                fallback_email,
            );
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn passkey_register_begin(&self) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.passkey_register_begin();
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn passkey_register_finish(
        &self,
        ceremony_cookie: String,
        credential_json: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.passkey_register_finish(&ceremony_cookie, &credential_json);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (ceremony_cookie, credential_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn step_up_password(&self, password: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.step_up_password(&password);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = password;
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn step_up_passkey_begin(&self) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.step_up_passkey_begin();
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn step_up_passkey_finish(
        &self,
        ceremony_cookie: String,
        credential_json: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.step_up_passkey_finish(&ceremony_cookie, &credential_json);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (ceremony_cookie, credential_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn execute_controller_action(&self, action: String, params_json: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = mailx_application::controller::execute_controller_action(
                &client,
                &action,
                &params_json,
            );
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (action, params_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn api_request(&self, method: String, path: String, body_json: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let body_opt = if body_json.trim().is_empty() {
                None
            } else {
                Some(body_json.as_str())
            };
            let res = client.execute_raw_json(&method, &path, body_opt);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (method, path, body_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn import_aliases_csv(&self, csv_text: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.import_aliases_csv(&csv_text);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = csv_text;
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn fetch_defaults(&self) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.fetch_defaults();
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn fetch_aliases(
        &self,
        search: String,
        status: String,
        wildcard: String,
        page: u32,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let filter = mailx_domain::models::AliasFilter {
                page: page.max(1) as usize,
                status,
                wildcard,
                search,
                ..Default::default()
            };
            let res = client.fetch_aliases(&filter);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (search, status, wildcard, page);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    /// Creates a real server-backed alias in one call (used by Overview Bento,
    /// Quick Settings Tile, Widget, Launcher Shortcut, and AutofillService) and
    /// immediately updates Rust's in-memory `aliases_cache`.
    pub fn create_quick_alias(
        &self,
        domain: String,
        recipient: String,
        alias_format: String,
        description: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let mut clean_domain = domain.trim().to_string();
            let mut clean_recipient = recipient.trim().to_string();
            let mut clean_format = alias_format.trim().to_ascii_lowercase();
            if clean_domain.is_empty() || clean_recipient.is_empty() || clean_format.is_empty() {
                if let Ok(def) = client.fetch_defaults() {
                    if clean_domain.is_empty() {
                        clean_domain = def.domain;
                    }
                    if clean_recipient.is_empty() {
                        clean_recipient = def.recipient;
                    }
                    if clean_format.is_empty() {
                        clean_format = def.alias_format;
                    }
                }
            }
            if clean_domain.is_empty() {
                clean_domain = "mailx.net".to_string();
            }
            if !matches!(clean_format.as_str(), "words" | "random" | "uuid") {
                clean_format = "words".to_string();
            }
            let req = mailx_domain::models::AliasRequest {
                description: description.trim().to_string(),
                enabled: true,
                recipients: clean_recipient,
                from_name: String::new(),
                format: clean_format,
                domain: clean_domain,
                wildcard_local_part: None,
                wildcard_delimiter: None,
                local_part: None,
            };
            let res = client.create_alias(&req);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => {
                    let mut cache = self.aliases_slot();
                    if !val.alias.id.is_empty() && !cache.iter().any(|a| a.id == val.alias.id) {
                        cache.insert(0, val.alias.clone());
                    }
                    drop(cache);
                    ApiCallResult::success(&val)
                }
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (domain, recipient, alias_format, description);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn create_alias(&self, request_json: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let req: mailx_domain::models::AliasRequest = match serde_json::from_str(&request_json)
            {
                Ok(r) => r,
                Err(e) => return ApiCallResult::failure(e.to_string(), None),
            };
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.create_alias(&req);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => {
                    let mut cache = self.aliases_slot();
                    if !val.alias.id.is_empty() && !cache.iter().any(|a| a.id == val.alias.id) {
                        cache.insert(0, val.alias.clone());
                    }
                    drop(cache);
                    ApiCallResult::success(&val)
                }
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = request_json;
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn update_alias(&self, alias_id: String, request_json: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let req: mailx_domain::models::AliasRequest = match serde_json::from_str(&request_json)
            {
                Ok(r) => r,
                Err(e) => return ApiCallResult::failure(e.to_string(), None),
            };
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.update_alias(&alias_id, &req);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (alias_id, request_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn pin_alias(&self, alias_id: String, pinned: bool) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.pin_alias(&alias_id, pinned);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (alias_id, pinned);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn delete_alias(&self, alias_id: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.delete_alias(&alias_id);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_mailx_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = alias_id;
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn logout_session(&self) -> ApiCallResult {
        #[cfg(feature = "network")]
        if let Ok((client, _)) = self.build_session_client() {
            let _ = client.logout();
        }
        match self.clear_session() {
            Ok(_) => ApiCallResult {
                ok: true,
                data_json: "{}".to_string(),
                error: None,
                error_code: None,
            },
            Err(e) => ApiCallResult::failure(e.to_string(), None),
        }
    }
}

impl MailxCore {
    fn store_slot(&self) -> MutexGuard<'_, Option<Arc<dyn SecureStorePort>>> {
        self.secure_store
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn session_slot(&self) -> MutexGuard<'_, Option<ActiveSession>> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn aliases_slot(&self) -> MutexGuard<'_, Vec<mailx_domain::models::Alias>> {
        self.aliases_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn attached_store(&self) -> Result<Arc<dyn SecureStorePort>, SecureStorePortError> {
        self.store_slot()
            .clone()
            .ok_or(SecureStorePortError::NotAttached)
    }

    #[cfg(feature = "network")]
    fn build_session_client(&self) -> Result<(mailx_network::MailxClient, String), ApiCallResult> {
        if self.session_slot().is_none() && self.store_slot().is_some() {
            if let Err(e) = self.restore_session() {
                return Err(ApiCallResult::failure(e.to_string(), None));
            }
        }
        let mut guard = self.session_slot();
        let active = guard
            .as_mut()
            .ok_or_else(|| ApiCallResult::failure("Authentication is required", Some(401)))?;
        let token = active.bearer_token.expose().to_string();
        if let Some(client) = &active.client {
            return Ok((client.clone(), token));
        }
        let client = mailx_network::MailxClient::new(&active.base_url, true)
            .map_err(|e| ApiCallResult::from_mailx_error(&e))?;
        let key = active.access_key.as_ref().map(|k| k.expose().to_string());
        client.set_credentials(key, Some(token.clone()));
        active.client = Some(client.clone());
        Ok((client, token))
    }

    #[cfg(feature = "network")]
    fn sync_client_rotation(&self, client: &mailx_network::MailxClient, original_token: &str) {
        if let Some(current) = client.current_token() {
            if !current.is_empty() && current != original_token {
                let _ = self.rotate_session_token(original_token.to_string(), current);
            }
        }
    }
}

fn read_utf8_key(
    store: &Arc<dyn SecureStorePort>,
    key: &str,
) -> Result<String, SecureStorePortError> {
    match store.get(key.to_string())? {
        Some(bytes) => String::from_utf8(bytes).map_err(|_| SecureStorePortError::CorruptData),
        None => Ok(String::new()),
    }
}

fn json_ok<T: serde::Serialize>(data: T) -> String {
    serde_json::to_string(&serde_json::json!({
        "ok": true,
        "data": data,
    }))
    .unwrap_or_else(|_| r#"{"ok":false,"error":"Serialization error"}"#.to_string())
}

fn json_err(err: impl fmt::Display) -> String {
    serde_json::to_string(&serde_json::json!({
        "ok": false,
        "error": err.to_string(),
    }))
    .unwrap_or_else(|_| r#"{"ok":false,"error":"Serialization error"}"#.to_string())
}

#[uniffi::export]
pub fn uniffi_detect_alias_watch_events(
    previous_aliases_json: String,
    current_aliases_json: String,
    watched_ids_json: String,
) -> String {
    let previous: serde_json::Value = match serde_json::from_str(&previous_aliases_json) {
        Ok(value) => value,
        Err(error) => return json_err(error),
    };
    let current: serde_json::Value = match serde_json::from_str(&current_aliases_json) {
        Ok(value) => value,
        Err(error) => return json_err(error),
    };
    let watched: Vec<String> = match serde_json::from_str(&watched_ids_json) {
        Ok(value) => value,
        Err(error) => return json_err(error),
    };
    match mailx_domain::alias_watch::detect_alias_watch_events(&previous, &current, &watched) {
        Ok(events) => json_ok(events),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_validate_access_key(access_key: String) -> String {
    match mailx_utils::utils::validate_access_key(&access_key) {
        Ok(()) => json_ok(true),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_generate_reverse_alias(alias_email: String, target_email: String) -> String {
    match mailx_utils::utils::generate_reverse_alias(&alias_email, &target_email) {
        Ok(addr) => json_ok(addr),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_generate_wildcard(wildcard_alias: String, prefix: String) -> String {
    match mailx_utils::utils::generate_wildcard_on_the_fly(&wildcard_alias, &prefix) {
        Ok(addr) => json_ok(addr),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_decode_trackers_report(raw_input: String) -> String {
    match skeleton::decode_and_audit_trackers(&raw_input) {
        Ok(report) => json_ok(report),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_encode_qr_matrix(payload: String) -> String {
    match mailx_utils::utils::encode_qr_matrix(&payload) {
        Ok(matrix) => json_ok(matrix),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_encode_nato_phonetic(email: String) -> String {
    json_ok(mailx_utils::utils::encode_nato_phonetic(&email))
}

#[uniffi::export]
pub fn uniffi_generate_random_suffix(length: i32) -> String {
    json_ok(mailx_utils::utils::generate_random_suffix(
        length.max(0) as usize
    ))
}

#[uniffi::export]
pub fn uniffi_filter_and_sort_aliases(
    aliases_json: String,
    search_query: String,
    selected_chip: String,
    sort_field: String,
    sort_descending: bool,
    pinned_first: bool,
) -> String {
    let res = skeleton::filter_and_sort_aliases(
        &aliases_json,
        &search_query,
        &selected_chip,
        &sort_field,
        sort_descending,
        pinned_first,
    );
    match res {
        Ok(list) => json_ok(list),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_compute_seven_day_telemetry(
    raw_stats_json: String,
    aliases_json: String,
    reference_epoch_secs: i64,
) -> String {
    let res =
        skeleton::compute_seven_day_telemetry(&raw_stats_json, &aliases_json, reference_epoch_secs);
    match res {
        Ok(summary) => json_ok(summary),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_format_aliases_csv(aliases_json: String) -> String {
    match skeleton::format_aliases_csv_export(&aliases_json) {
        Ok(csv) => json_ok(csv),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_parse_aliases_csv_import(
    csv_text: String,
    custom_domains_json: String,
    default_recipient: String,
) -> String {
    let res =
        skeleton::parse_aliases_csv_import(&csv_text, &custom_domains_json, &default_recipient);
    match res {
        Ok(plan) => json_ok(plan),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_get_skeleton_info() -> String {
    json_ok(skeleton::get_skeleton_info())
}

#[uniffi::export]
pub fn uniffi_inspect_openpgp_key(armored_key: String) -> String {
    json_ok(skeleton::inspect_openpgp_key_armor(&armored_key))
}

#[uniffi::export]
pub fn uniffi_simulate_rule(rule_json: String, email_context_json: String) -> String {
    match skeleton::simulate_rule_evaluation(&rule_json, &email_context_json) {
        Ok(res) => json_ok(res),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_analyze_mta_bounce(
    log_type: String,
    status_text: String,
    message_text: String,
    remote_mta: String,
    raw_bounce: String,
) -> String {
    let report = skeleton::analyze_mta_bounce_log(
        &log_type,
        &status_text,
        &message_text,
        &remote_mta,
        &raw_bounce,
    );
    json_ok(report)
}

#[uniffi::export]
pub fn uniffi_generate_totp_token(base32_secret: String, unix_seconds: i64) -> String {
    let secs = unix_seconds.max(0) as u64;
    match skeleton::generate_totp_token(&base32_secret, secs) {
        Ok(res) => json_ok(res),
        Err(error) => json_err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct MemoryStore {
        entries: Mutex<HashMap<String, Vec<u8>>>,
        calls: AtomicUsize,
        fail_with: Mutex<Option<SecureStorePortError>>,
        reenter: Mutex<Option<Arc<MailxCore>>>,
    }

    impl MemoryStore {
        fn begin_call(&self) -> Result<(), SecureStorePortError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if let Some(core) = self.reenter.lock().unwrap().take() {
                core.attach_secure_store(Arc::new(MemoryStore::default()));
            }
            match self.fail_with.lock().unwrap().clone() {
                Some(error) => Err(error),
                None => Ok(()),
            }
        }
    }

    impl SecureStorePort for MemoryStore {
        fn get(&self, key: String) -> Result<Option<Vec<u8>>, SecureStorePortError> {
            self.begin_call()?;
            Ok(self.entries.lock().unwrap().get(&key).cloned())
        }

        fn put(&self, key: String, value: Vec<u8>) -> Result<(), SecureStorePortError> {
            self.begin_call()?;
            self.entries.lock().unwrap().insert(key, value);
            Ok(())
        }

        fn delete(&self, key: String) -> Result<(), SecureStorePortError> {
            self.begin_call()?;
            self.entries.lock().unwrap().remove(&key);
            Ok(())
        }
    }

    #[test]
    fn typed_api_preserves_state_between_calls() {
        let core = MailxCore::new();
        let authenticated = core
            .dispatch(AppEvent::Authenticate {
                capability: SessionCapability::FullWeb,
            })
            .unwrap();
        assert!(authenticated.authenticated);
        assert_eq!(authenticated.capability, SessionCapability::FullWeb);
        assert_eq!(authenticated.revision, 1);

        let aliases = core
            .dispatch(AppEvent::Navigate {
                route: Route::Aliases,
            })
            .unwrap();
        assert_eq!(aliases.route, Route::Aliases);
        assert_eq!(aliases.revision, 2);
        assert!(aliases.can_go_back);
        assert_eq!(core.state(), aliases);
    }

    #[test]
    fn rejected_events_surface_typed_errors_and_keep_state() {
        let core = MailxCore::new();
        assert_eq!(
            core.dispatch(AppEvent::Navigate {
                route: Route::Aliases
            }),
            Err(MailxCoreError::AuthenticationRequired)
        );
        assert_eq!(
            core.dispatch(AppEvent::Back),
            Err(MailxCoreError::NothingToGoBack)
        );
        assert_eq!(core.state().revision, 0);

        core.dispatch(AppEvent::Authenticate {
            capability: SessionCapability::AccessKeyLite,
        })
        .unwrap();
        assert_eq!(
            core.dispatch(AppEvent::OpenSheet {
                sheet: Sheet::Account
            }),
            Err(MailxCoreError::WebSessionRequired)
        );
    }

    #[test]
    fn back_unwinds_sheet_then_route_through_the_boundary() {
        let core = MailxCore::new();
        core.dispatch(AppEvent::Authenticate {
            capability: SessionCapability::FullWeb,
        })
        .unwrap();
        core.dispatch(AppEvent::Navigate {
            route: Route::Settings,
        })
        .unwrap();
        core.dispatch(AppEvent::OpenSheet {
            sheet: Sheet::Account,
        })
        .unwrap();

        let without_sheet = core.dispatch(AppEvent::Back).unwrap();
        assert_eq!(without_sheet.sheet, None);
        assert_eq!(without_sheet.route, Route::Settings);

        let at_home = core.dispatch(AppEvent::Back).unwrap();
        assert_eq!(at_home.route, Route::Home);
        assert!(!at_home.can_go_back);
    }

    #[test]
    fn mirror_enums_round_trip_every_variant() {
        for cap in shell::SessionCapability::ALL {
            assert_eq!(
                shell::SessionCapability::from(SessionCapability::from(cap)),
                cap
            );
        }
        for route in shell::Route::ALL {
            assert_eq!(shell::Route::from(Route::from(route)), route);
        }
        for sheet in shell::Sheet::ALL {
            assert_eq!(shell::Sheet::from(Sheet::from(sheet)), sheet);
        }
    }

    #[test]
    fn mirror_enums_keep_variant_names_in_sync() {
        for route in shell::Route::ALL {
            assert_eq!(format!("{route:?}"), format!("{:?}", Route::from(route)));
        }
        for sheet in shell::Sheet::ALL {
            assert_eq!(format!("{sheet:?}"), format!("{:?}", Sheet::from(sheet)));
        }
    }

    #[test]
    fn events_map_to_the_matching_runtime_events() {
        assert_eq!(
            shell::AppEvent::from(AppEvent::Navigate {
                route: Route::Rules
            }),
            shell::AppEvent::Navigate(shell::Route::Rules)
        );
        assert_eq!(
            shell::AppEvent::from(AppEvent::OpenSheet {
                sheet: Sheet::StepUpAuth
            }),
            shell::AppEvent::OpenSheet(shell::Sheet::StepUpAuth)
        );
        assert_eq!(shell::AppEvent::from(AppEvent::Back), shell::AppEvent::Back);
        assert_eq!(
            shell::AppEvent::from(AppEvent::SignOut),
            shell::AppEvent::SignOut
        );
    }

    #[test]
    fn secure_store_requires_an_attached_adapter() {
        let core = MailxCore::new();
        assert_eq!(
            core.secure_store_get("auth.token".into()),
            Err(SecureStorePortError::NotAttached)
        );
        assert_eq!(
            core.secure_store_put("auth.token".into(), vec![1]),
            Err(SecureStorePortError::NotAttached)
        );
        assert_eq!(
            core.secure_store_delete("auth.token".into()),
            Err(SecureStorePortError::NotAttached)
        );
    }

    #[test]
    fn secure_store_round_trips_through_the_attached_adapter() {
        let core = MailxCore::new();
        core.attach_secure_store(Arc::new(MemoryStore::default()));

        assert_eq!(core.secure_store_get("auth.token".into()), Ok(None));
        core.secure_store_put("auth.token".into(), vec![9, 8, 7])
            .unwrap();
        assert_eq!(
            core.secure_store_get("auth.token".into()),
            Ok(Some(vec![9, 8, 7]))
        );
        core.secure_store_delete("auth.token".into()).unwrap();
        assert_eq!(core.secure_store_get("auth.token".into()), Ok(None));
    }

    #[test]
    fn invalid_keys_never_reach_the_adapter() {
        let store = Arc::new(MemoryStore::default());
        let core = MailxCore::new();
        core.attach_secure_store(store.clone());

        for key in ["", "../token", "a/b", "white space", &"k".repeat(129)] {
            assert_eq!(
                core.secure_store_get(key.to_string()),
                Err(SecureStorePortError::InvalidKey)
            );
            assert_eq!(
                core.secure_store_put(key.to_string(), vec![1]),
                Err(SecureStorePortError::InvalidKey)
            );
            assert_eq!(
                core.secure_store_delete(key.to_string()),
                Err(SecureStorePortError::InvalidKey)
            );
        }
        assert_eq!(store.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn adapter_failures_are_passed_through_unchanged() {
        let store = Arc::new(MemoryStore::default());
        *store.fail_with.lock().unwrap() = Some(SecureStorePortError::Backend {
            detail: "keystore locked".into(),
        });
        let core = MailxCore::new();
        core.attach_secure_store(store);

        assert_eq!(
            core.secure_store_get("auth.token".into()),
            Err(SecureStorePortError::Backend {
                detail: "keystore locked".into()
            })
        );
    }

    #[test]
    fn adapter_may_reenter_the_core_without_deadlock() {
        let core = MailxCore::new();
        let store = Arc::new(MemoryStore::default());
        *store.reenter.lock().unwrap() = Some(core.clone());
        core.attach_secure_store(store.clone());

        assert_eq!(core.secure_store_get("auth.token".into()), Ok(None));
        assert_eq!(store.calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn session_save_restore_and_clear_round_trip_through_secure_store() {
        let store = Arc::new(MemoryStore::default());
        let core = MailxCore::new();
        core.attach_secure_store(store.clone());

        let saved = core
            .save_session(
                "https://mailx.net".into(),
                "ak_test".into(),
                "tok_initial".into(),
                "user@example.com".into(),
            )
            .unwrap();
        assert!(saved.authenticated);
        assert!(!saved.is_web_session);
        assert_eq!(saved.capability, SessionCapability::AccessKeyLite);
        assert_eq!(saved.base_url, DEFAULT_API_BASE_URL);
        assert_eq!(saved.account_email, "user@example.com");
        assert!(core.state().authenticated);
        assert_eq!(core.state().capability, SessionCapability::AccessKeyLite);

        let restarted = MailxCore::new();
        restarted.attach_secure_store(store);
        let restored = restarted.restore_session().unwrap();
        assert_eq!(restored, saved);
        assert!(restarted.state().authenticated);

        let cleared = restarted.clear_session().unwrap();
        assert!(!cleared.authenticated);
        assert!(!restarted.state().authenticated);
        assert_eq!(
            restarted.secure_store_get(KEY_BEARER_TOKEN.into()),
            Ok(None)
        );
    }

    #[test]
    fn session_token_rotation_prevents_stale_token_overwrite() {
        let store = Arc::new(MemoryStore::default());
        let core = MailxCore::new();
        core.attach_secure_store(store);

        core.save_session(
            "https://api.mailx.net".into(),
            String::new(),
            "cookie:sess_1".into(),
            "web@example.com".into(),
        )
        .unwrap();
        assert!(core.session_snapshot().is_web_session);
        assert_eq!(core.state().capability, SessionCapability::FullWeb);

        assert_eq!(
            core.rotate_session_token("cookie:sess_1".into(), "cookie:sess_2".into()),
            Ok(true)
        );
        assert_eq!(
            core.rotate_session_token("cookie:sess_1".into(), "cookie:stale".into()),
            Ok(false)
        );
        assert_eq!(
            core.secure_store_get(KEY_BEARER_TOKEN.into()),
            Ok(Some(b"cookie:sess_2".to_vec()))
        );
    }

    #[test]
    fn session_operations_require_attached_secure_store() {
        let core = MailxCore::new();
        assert_eq!(
            core.restore_session(),
            Err(SecureStorePortError::NotAttached)
        );
        assert_eq!(core.clear_session(), Err(SecureStorePortError::NotAttached));
    }

    #[test]
    fn api_request_requires_active_session() {
        let core = MailxCore::new();
        let res = core.api_request("GET".into(), "/v1/user".into(), String::new());
        assert!(!res.ok);
        assert!(res.error.is_some());
    }

    #[test]
    fn uniffi_local_helpers_return_json_envelopes() {
        let info: serde_json::Value = serde_json::from_str(&uniffi_get_skeleton_info()).unwrap();
        assert_eq!(info["ok"], true);
        let nato: serde_json::Value =
            serde_json::from_str(&uniffi_encode_nato_phonetic("a@b.com".into())).unwrap();
        assert_eq!(nato["ok"], true);
    }

    #[test]
    fn concurrent_token_rotation_only_succeeds_once() {
        use std::sync::Barrier;

        let store = Arc::new(MemoryStore::default());
        let core = MailxCore::new();
        core.attach_secure_store(store);
        core.save_session(
            "https://api.mailx.net".into(),
            "ak_key".into(),
            "tok_initial".into(),
            "user@example.com".into(),
        )
        .unwrap();

        let barrier = Arc::new(Barrier::new(8));
        let handles: Vec<_> = (0..8)
            .map(|idx| {
                let c = core.clone();
                let b = barrier.clone();
                std::thread::spawn(move || {
                    b.wait();
                    let next = format!("tok_winner_{idx}");
                    let rotated = c
                        .rotate_session_token("tok_initial".into(), next.clone())
                        .unwrap();
                    (rotated, next)
                })
            })
            .collect();

        let mut winners = Vec::new();
        for h in handles {
            let (rotated, token) = h.join().unwrap();
            if rotated {
                winners.push(token);
            }
        }
        assert_eq!(winners.len(), 1);
        assert_eq!(
            core.secure_store_get(KEY_BEARER_TOKEN.into()),
            Ok(Some(winners[0].as_bytes().to_vec()))
        );
    }

    #[test]
    fn uniffi_logout_session_clears_state_and_store() {
        let store = Arc::new(MemoryStore::default());
        let core = MailxCore::new();
        core.attach_secure_store(store);
        core.save_session(
            "http://127.0.0.1:1".into(),
            String::new(),
            "cookie:sess".into(),
            "me@example.com".into(),
        )
        .unwrap();
        let res = core.logout_session();
        assert!(res.ok);
        assert!(!core.session_snapshot().authenticated);
        assert!(!core.state().authenticated);
        assert_eq!(core.secure_store_get(KEY_BEARER_TOKEN.into()), Ok(None));
    }

    #[test]
    fn uniffi_rotate_session_token_rejects_empty_and_identical() {
        let store = Arc::new(MemoryStore::default());
        let core = MailxCore::new();
        core.attach_secure_store(store);
        core.save_session(
            "https://api.mailx.net".into(),
            "ak".into(),
            "tok_1".into(),
            "u@example.com".into(),
        )
        .unwrap();
        let blank = core.rotate_session_token("tok_1".into(), "   ".into());
        let same = core.rotate_session_token("tok_1".into(), "tok_1".into());
        assert_eq!(blank, Ok(false));
        assert_eq!(same, Ok(false));
    }

    #[test]
    fn uniffi_local_helpers_handle_invalid_inputs_safely() {
        let bad_key: serde_json::Value =
            serde_json::from_str(&uniffi_validate_access_key("short".into())).unwrap();
        assert_eq!(bad_key["ok"], false);

        let bad_totp: serde_json::Value =
            serde_json::from_str(&uniffi_generate_totp_token("!!!".into(), 1000)).unwrap();
        assert_eq!(bad_totp["ok"], false);

        let bad_watch: serde_json::Value = serde_json::from_str(&uniffi_detect_alias_watch_events(
            "not-json".into(),
            "[]".into(),
            "[]".into(),
        ))
        .unwrap();
        assert_eq!(bad_watch["ok"], false);

        let bad_csv: serde_json::Value =
            serde_json::from_str(&uniffi_format_aliases_csv("not-json".into())).unwrap();
        assert_eq!(bad_csv["ok"], false);
    }

    #[test]
    fn uniffi_local_helpers_and_typed_overview_round_trips() {
        let valid_key = concat!(
            "550e8400-e29b-41d4-a716-446655440000.",
            "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6"
        );
        let key_res: serde_json::Value =
            serde_json::from_str(&uniffi_validate_access_key(valid_key.into())).unwrap();
        assert_eq!(key_res["ok"], true);

        let suffix: serde_json::Value =
            serde_json::from_str(&uniffi_generate_random_suffix(8)).unwrap();
        assert_eq!(suffix["ok"], true);
        assert_eq!(suffix["data"].as_str().unwrap().len(), 8);

        let totp: serde_json::Value =
            serde_json::from_str(&uniffi_generate_totp_token("JBSWY3DPEHPK3PXP".into(), 59))
                .unwrap();
        assert_eq!(totp["ok"], true);

        let core = MailxCore::new();
        let encoded = "eyJuIjoyLCJ0IjpbeyJkIjoidHJhY2suZXhhbXBsZS5jb20iLCJlIjoiaW1nIiwiciI6ImRvbWFpbiJ9LHsiZCI6Im1haWxjaGltcC5jb20iLCJlIjoiaW1nIiwiciI6InRpbnkifV19";
        let trackers =
            core.decode_trackers_deep_link(format!("https://mailx.net/trackers-report#{encoded}"));
        assert!(trackers.ok);
        assert_eq!(trackers.total, 2);
        assert_eq!(trackers.findings.len(), 2);
    }

    #[test]
    fn uniffi_alias_rows_overview_and_autofill_work_end_to_end() {
        let core = MailxCore::new();
        let sample = concat!(
            r#"[{"id":"a1","name":"quiet.haze16@mailx.net","enabled":true,"pinned":true,"#,
            r#""description":"GitHub","stats":{"forwards":12,"blocks":0,"replies":1,"sends":0}},"#,
            r#"{"id":"a2","name":"spam.trap@mailx.net","enabled":true,"pinned":false,"#,
            r#""description":"Forum","stats":{"forwards":2,"blocks":5,"replies":0,"sends":0}}]"#
        );
        assert_eq!(core.set_cached_aliases_json(sample.into()), 2);

        let page = core.alias_rows(
            AliasQuery {
                chip_key: "active_inactive".into(),
                search_query: String::new(),
                sort_field: "forwards".into(),
                sort_descending: true,
                pinned_first: true,
            },
            1_795_700_000,
        );
        assert_eq!(page.total, 2);
        assert_eq!(page.rows[0].id, "a1");
        assert_eq!(page.rows[0].chip, None);
        assert_eq!(page.rows[1].id, "a2");
        assert_eq!(page.rows[1].chip, Some(AliasChip::HighSpam));

        let autofill = core.autofill_suggestions("com.github.android".into(), 1_795_700_000);
        assert_eq!(autofill.len(), 1);
        assert_eq!(autofill[0].id, "a1");
        assert_eq!(
            core.extract_service_label("https://login.stripe.com".into()),
            "stripe"
        );

        let overview = core.compute_overview_snapshot(
            r#"{"forwards":14,"blocks":5,"replies":1,"sends":0,"aliases":2,"messages":[{"created_at":"2026-11-17T12:00:00Z","type":0},{"created_at":"2026-11-17T13:00:00Z","type":1}]}"#.into(),
            r#"{"status":"grace_period","active_until":"2026-12-01T00:00:00Z"}"#.into(),
            true,
            false,
            true,
            1_794_916_800,
        );
        assert_eq!(overview.total_events_90d, 20);
        assert_eq!(overview.week_forwards, 1);
        assert_eq!(overview.week_blocks, 1);
        assert_eq!(overview.high_spam_aliases, 1);
        assert_eq!(
            overview.subscription_banner,
            SubscriptionBanner::GracePeriod {
                active_until: "2026-12-01T00:00:00Z".into()
            }
        );

        core.clear_cached_aliases();
        let empty = core.alias_rows(
            AliasQuery {
                chip_key: "active_inactive".into(),
                search_query: String::new(),
                sort_field: "created_at".into(),
                sort_descending: true,
                pinned_first: true,
            },
            1_795_700_000,
        );
        assert_eq!(empty.total, 0);
    }
}
