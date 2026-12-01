//! Complete Rust-owned application state store (`AppStore`) and action executor.
//!
//! `AppStore` owns reactive state, optimistic mutations with rollback, paginated API
//! synchronization, session capability enforcement, step-up `80001` detection, and
//! preference/cache persistence through `KeyValueStore`. Android's ViewModel becomes
//! a thin observer rendering `AppSnapshot`.

mod account;
mod aliases;
mod auth;
pub mod detached;
mod routing;

#[cfg(test)]
mod tests;

use crate::app_shell::{AppError, AppEvent, AppState, Route, SessionCapability, Sheet};
use crate::presenters::{compute_security_posture, SecurityPostureView};
use crate::skeleton::{
    compute_overview_snapshot, compute_seven_day_telemetry_for_aliases, OverviewSnapshot,
};
use crate::workflows::{
    read_bool_or, read_cached_aliases, read_i32_or, read_raw_str, read_str_or, KeyValueStore,
    KEY_ACCENT_PALETTE, KEY_ACCESS_KEY, KEY_ACCOUNT_EMAIL, KEY_ALIAS_NOTE_COLOR,
    KEY_ALIAS_WATCH_ENABLED, KEY_AMOLED_DARK, KEY_APP_ICON, KEY_BASE_URL, KEY_BEARER_TOKEN,
    KEY_CACHED_ALIASES, KEY_DARK_MODE, KEY_DEFAULT_DOMAIN, KEY_DEFAULT_FORMAT,
    KEY_DEFAULT_FROM_NAME, KEY_DEFAULT_RECIPIENT, KEY_DYNAMIC_COLOR, KEY_PREVIOUS_WATCHED_ALIASES,
    KEY_START_TAB, KEY_WATCHED_ALIAS_IDS,
};
use nythe_domain::alias_engine::{build_alias_page, AliasPage, AliasQuerySpec};
#[cfg(feature = "network")]
use nythe_domain::entities::merge_defaults_from_json;
use nythe_domain::entities::{
    normalize_alias_note_color, normalize_api_base_url, normalize_app_icon, normalize_start_tab,
    AccessKey, AccountDefaults, Announcement, BlocklistItem, DiagnosticLog, DnsCheckResult,
    DnsConfig, PasskeyCredential, Recipient, Rule, ThemePreferences, UserAccount,
    WildcardDomainInfo,
};
use nythe_domain::models::{Alias, CustomDomain, TelemetrySummary};
#[cfg(feature = "network")]
use serde_json::Value;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

const KEY_AVAILABLE_DOMAINS: &str = "available_domains";
const KEY_AVAILABLE_RECIPIENTS: &str = "available_recipients";
const KEY_BLOCK_TRACKERS: &str = "block_trackers";
const KEY_REMOVE_HEADER: &str = "remove_header";
const KEY_LOG_ISSUES: &str = "log_issues";
const KEY_UNSUBSCRIBE_BEHAVIOUR: &str = "unsubscribe_behaviour";
const KEY_EXPRESSIVE_MOTION: &str = "expressive_motion_v6_enabled";
const KEY_REDUCED_MOTION: &str = "reduced_motion_v1_enabled";
const KEY_ALIAS_SEARCH_ENABLED: &str = "alias_search_enabled";
pub(super) const STEP_UP_REQUIRED_CODE: i64 = 80001;
pub(super) const TOTP_REQUIRED_CODE: i64 = 70001;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainDnsCheckGroup {
    pub domain_id: String,
    pub checks: Vec<DnsCheckResult>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterSnapshot {
    pub search_query: String,
    pub selected_chip: String,
    pub sort_field: String,
    pub sort_descending: bool,
    pub pinned_first: bool,
    pub is_custom_filter_active: bool,
}

impl Default for FilterSnapshot {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            selected_chip: "active_inactive".to_string(),
            sort_field: "created_at".to_string(),
            sort_descending: true,
            pinned_first: true,
            is_custom_filter_active: false,
        }
    }
}

impl FilterSnapshot {
    fn recompute_custom_flag(&mut self) {
        self.is_custom_filter_active = self.selected_chip != "active_inactive"
            || self.sort_field != "created_at"
            || !self.sort_descending
            || !self.pinned_first;
    }

    fn as_query_spec(&self) -> AliasQuerySpec {
        AliasQuerySpec {
            chip_key: self.selected_chip.clone(),
            search_query: self.search_query.clone(),
            sort_field: self.sort_field.clone(),
            sort_descending: self.sort_descending,
            pinned_first: self.pinned_first,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSnapshot {
    pub shell: AppState,
    pub base_url: String,
    pub account_email: String,
    pub is_web_session: bool,
    pub defaults: AccountDefaults,
    pub theme: ThemePreferences,
    pub block_screenshots_enabled: bool,
    pub alias_search_enabled: bool,
    pub can_step_up_with_passkey: bool,
    pub filter: FilterSnapshot,
    pub aliases: Vec<Alias>,
    pub alias_page: AliasPage,
    pub overview: OverviewSnapshot,
    pub security_posture: SecurityPostureView,
    pub recipients: Vec<Recipient>,
    pub custom_domains: Vec<CustomDomain>,
    pub dns_config: DnsConfig,
    pub dns_checks: Vec<DomainDnsCheckGroup>,
    pub wildcard_info: WildcardDomainInfo,
    pub blocklist: Vec<BlocklistItem>,
    pub rules: Vec<Rule>,
    pub user_stats: TelemetrySummary,
    pub diagnostic_logs: Vec<DiagnosticLog>,
    pub server_health_status: String,
    pub access_keys: Vec<AccessKey>,
    pub passkeys: Vec<PasskeyCredential>,
    pub user_account: UserAccount,
    pub announcements: Vec<Announcement>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionOutcome {
    pub ok: bool,
    pub toast: Option<String>,
    pub error: Option<String>,
    pub error_code: Option<i64>,
    pub requires_step_up: bool,
    pub requires_totp: bool,
    pub created_text: String,
    pub snapshot: AppSnapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasskeyBeginOutcome {
    pub ok: bool,
    pub options_json: String,
    pub ceremony_cookie: String,
    pub discoverable: bool,
    pub error: Option<String>,
}

fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub struct AppStore {
    shell: AppState,
    base_url: String,
    account_email: String,
    is_web_session: bool,
    defaults: AccountDefaults,
    theme: ThemePreferences,
    block_screenshots_enabled: bool,
    alias_search_enabled: bool,
    filter: FilterSnapshot,
    aliases: Vec<Alias>,
    raw_stats_json: String,
    raw_subscription_json: String,
    recipients: Vec<Recipient>,
    custom_domains: Vec<CustomDomain>,
    dns_config: DnsConfig,
    dns_checks: HashMap<String, Vec<DnsCheckResult>>,
    wildcard_info: WildcardDomainInfo,
    blocklist: Vec<BlocklistItem>,
    rules: Vec<Rule>,
    diagnostic_logs: Vec<DiagnosticLog>,
    server_health_status: String,
    access_keys: Vec<AccessKey>,
    passkeys: Vec<PasskeyCredential>,
    user_account: UserAccount,
    announcements: Vec<Announcement>,
    revision: u64,
}

impl Default for AppStore {
    fn default() -> Self {
        Self {
            shell: AppState::default(),
            base_url: normalize_api_base_url(""),
            account_email: String::new(),
            is_web_session: false,
            defaults: AccountDefaults::default(),
            theme: ThemePreferences::default(),
            block_screenshots_enabled: true,
            alias_search_enabled: false,
            filter: FilterSnapshot::default(),
            aliases: Vec::new(),
            raw_stats_json: String::new(),
            raw_subscription_json: String::new(),
            recipients: Vec::new(),
            custom_domains: Vec::new(),
            dns_config: DnsConfig::default(),
            dns_checks: HashMap::new(),
            wildcard_info: WildcardDomainInfo::default(),
            blocklist: Vec::new(),
            rules: Vec::new(),
            diagnostic_logs: Vec::new(),
            server_health_status: "Not checked".to_string(),
            access_keys: Vec::new(),
            passkeys: Vec::new(),
            user_account: UserAccount::default(),
            announcements: Vec::new(),
            revision: 0,
        }
    }
}

impl AppStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn shell_state(&self) -> AppState {
        self.shell
    }

    pub fn dispatch_shell(&mut self, event: AppEvent) -> Result<AppState, AppError> {
        let next = self.shell.reduce(event)?;
        self.shell = next;
        self.bump();
        Ok(next)
    }

    pub fn set_aliases(&mut self, aliases: Vec<Alias>) {
        self.aliases = aliases;
        self.bump();
    }

    pub fn aliases(&self) -> &[Alias] {
        &self.aliases
    }

    pub fn snapshot(&self) -> AppSnapshot {
        let now = now_unix_secs();
        let alias_page = build_alias_page(&self.aliases, &self.filter.as_query_spec(), now);
        let pgp_active = self
            .recipients
            .iter()
            .any(|r| r.pgp_enabled && r.has_pgp_key());
        let overview = compute_overview_snapshot(
            &self.aliases,
            &self.raw_stats_json,
            &self.raw_subscription_json,
            self.is_web_session,
            self.defaults.block_trackers,
            pgp_active,
            self.defaults.remove_header,
            now,
        );
        let user_stats =
            compute_seven_day_telemetry_for_aliases(&self.raw_stats_json, &self.aliases, now);
        let security_posture = compute_security_posture(
            &self.user_account,
            &self.defaults,
            &self.recipients,
            &self.custom_domains,
            self.passkeys.len(),
        );
        let mut dns_checks: Vec<DomainDnsCheckGroup> = self
            .dns_checks
            .iter()
            .map(|(k, v)| DomainDnsCheckGroup {
                domain_id: k.clone(),
                checks: v.clone(),
            })
            .collect();
        dns_checks.sort_by(|a, b| a.domain_id.cmp(&b.domain_id));

        AppSnapshot {
            shell: self.shell,
            base_url: self.base_url.clone(),
            account_email: self.account_email.clone(),
            is_web_session: self.is_web_session,
            defaults: self.defaults.clone(),
            theme: self.theme.clone(),
            block_screenshots_enabled: self.block_screenshots_enabled,
            alias_search_enabled: self.alias_search_enabled,
            can_step_up_with_passkey: !self.passkeys.is_empty() || !self.user_account.has_password,
            filter: self.filter.clone(),
            aliases: self.aliases.clone(),
            alias_page,
            overview,
            security_posture,
            recipients: self.recipients.clone(),
            custom_domains: self.custom_domains.clone(),
            dns_config: self.dns_config.clone(),
            dns_checks,
            wildcard_info: self.wildcard_info.clone(),
            blocklist: self.blocklist.clone(),
            rules: self.rules.clone(),
            user_stats,
            diagnostic_logs: self.diagnostic_logs.clone(),
            server_health_status: self.server_health_status.clone(),
            access_keys: self.access_keys.clone(),
            passkeys: self.passkeys.clone(),
            user_account: self.user_account.clone(),
            announcements: self.announcements.clone(),
            revision: self.revision,
        }
    }

    pub(super) fn bump(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }

    pub(super) fn ok_outcome(&self, toast: Option<String>, created_text: String) -> ActionOutcome {
        ActionOutcome {
            ok: true,
            toast,
            error: None,
            error_code: None,
            requires_step_up: false,
            requires_totp: false,
            created_text,
            snapshot: self.snapshot(),
        }
    }

    pub(super) fn err_outcome(
        &self,
        error: impl Into<String>,
        error_code: Option<i64>,
        requires_step_up: bool,
        requires_totp: bool,
    ) -> ActionOutcome {
        ActionOutcome {
            ok: false,
            toast: None,
            error: Some(error.into()),
            error_code,
            requires_step_up,
            requires_totp,
            created_text: String::new(),
            snapshot: self.snapshot(),
        }
    }

    /// Hydrates full application state from the attached encrypted `KeyValueStore`.
    pub fn hydrate_from_store(&mut self, store: &dyn KeyValueStore) -> AppSnapshot {
        let base_url = normalize_api_base_url(&read_raw_str(store, KEY_BASE_URL));
        let bearer = read_str_or(store, KEY_BEARER_TOKEN, "");
        let account_email = read_str_or(store, KEY_ACCOUNT_EMAIL, "");
        let authenticated = !bearer.is_empty();
        let is_web_session = bearer.starts_with("cookie:");

        self.base_url = base_url;
        self.is_web_session = is_web_session;

        let domains_csv = read_raw_str(store, KEY_AVAILABLE_DOMAINS);
        let available_domains: Vec<String> = if domains_csv.trim().is_empty() {
            AccountDefaults::default().available_domains
        } else {
            domains_csv
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        };
        let recipients_csv = read_raw_str(store, KEY_AVAILABLE_RECIPIENTS);
        let available_recipients: Vec<String> = recipients_csv
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        self.defaults = AccountDefaults {
            default_domain: read_str_or(store, KEY_DEFAULT_DOMAIN, "mailx.net"),
            default_recipient: read_str_or(store, KEY_DEFAULT_RECIPIENT, ""),
            default_format: read_str_or(store, KEY_DEFAULT_FORMAT, "words"),
            default_from_name: read_raw_str(store, KEY_DEFAULT_FROM_NAME),
            available_domains: if available_domains.is_empty() {
                AccountDefaults::default().available_domains
            } else {
                available_domains
            },
            available_recipients,
            block_trackers: read_bool_or(store, KEY_BLOCK_TRACKERS, false),
            remove_header: read_bool_or(store, KEY_REMOVE_HEADER, false),
            log_issues: read_bool_or(store, KEY_LOG_ISSUES, false),
            unsubscribe_behaviour: read_i32_or(store, KEY_UNSUBSCRIBE_BEHAVIOUR, 0),
        };

        let resolved_email = if !account_email.is_empty() {
            account_email
        } else {
            self.defaults.default_recipient.clone()
        };
        self.account_email = resolved_email.clone();
        if self.user_account.email.is_empty() && !resolved_email.is_empty() {
            self.user_account.email = resolved_email;
        }

        self.block_screenshots_enabled =
            read_bool_or(store, crate::workflows::KEY_BLOCK_SCREENSHOTS, true);
        self.alias_search_enabled = read_bool_or(store, KEY_ALIAS_SEARCH_ENABLED, false);
        self.theme = ThemePreferences {
            dark_mode_mode: read_i32_or(store, KEY_DARK_MODE, 1),
            dynamic_color_enabled: read_bool_or(store, KEY_DYNAMIC_COLOR, false),
            amoled_dark_enabled: read_bool_or(store, KEY_AMOLED_DARK, true),
            accent_palette_key: read_str_or(store, KEY_ACCENT_PALETTE, "turkish_turquoise"),
            alias_note_color_key: normalize_alias_note_color(&read_str_or(
                store,
                KEY_ALIAS_NOTE_COLOR,
                "sky",
            )),
            start_tab_key: normalize_start_tab(&read_str_or(store, KEY_START_TAB, "aliases")),
            app_icon_key: normalize_app_icon(&read_str_or(store, KEY_APP_ICON, "nythe_crimson")),
            expressive_motion_enabled: read_bool_or(store, KEY_EXPRESSIVE_MOTION, false),
            reduced_motion_enabled: read_bool_or(store, KEY_REDUCED_MOTION, false),
        };

        if authenticated {
            let cap = if is_web_session {
                SessionCapability::FullWeb
            } else {
                SessionCapability::AccessKeyLite
            };
            let _ = self.dispatch_shell(AppEvent::Authenticate(cap));
            let cached = read_cached_aliases(store);
            if !cached.is_empty() {
                self.aliases = cached;
            }
        } else {
            let _ = self.dispatch_shell(AppEvent::SignOut);
            self.aliases.clear();
        }
        self.bump();
        self.snapshot()
    }

    pub fn update_search_query(&mut self, query: String) -> AppSnapshot {
        self.filter.search_query = query;
        self.bump();
        self.snapshot()
    }

    /// Returns `(snapshot, needs_server_refetch)` when switching between deleted/active alias scopes.
    pub fn select_filter_chip(&mut self, chip_key: String) -> (AppSnapshot, bool) {
        let was_deleted = self.filter.selected_chip == "deleted";
        let now_deleted = chip_key == "deleted";
        self.filter.selected_chip = chip_key;
        self.filter.recompute_custom_flag();
        self.bump();
        (self.snapshot(), was_deleted != now_deleted)
    }

    pub fn apply_filter_options(
        &mut self,
        selected_chip: String,
        sort_field: String,
        sort_descending: bool,
        pinned_first: bool,
    ) -> (AppSnapshot, bool) {
        let was_deleted = self.filter.selected_chip == "deleted";
        let now_deleted = selected_chip == "deleted";
        self.filter.selected_chip = selected_chip;
        self.filter.sort_field = sort_field;
        self.filter.sort_descending = sort_descending;
        self.filter.pinned_first = pinned_first;
        self.filter.recompute_custom_flag();
        self.bump();
        (self.snapshot(), was_deleted != now_deleted)
    }

    pub fn reset_filter_options(&mut self) -> (AppSnapshot, bool) {
        let was_deleted = self.filter.selected_chip == "deleted";
        let search = self.filter.search_query.clone();
        self.filter = FilterSnapshot {
            search_query: search,
            ..FilterSnapshot::default()
        };
        self.bump();
        (self.snapshot(), was_deleted)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_theme_pref(
        &mut self,
        store: Option<&dyn KeyValueStore>,
        dark_mode_mode: Option<i32>,
        dynamic_color_enabled: Option<bool>,
        amoled_dark_enabled: Option<bool>,
        accent_palette_key: Option<String>,
        alias_note_color_key: Option<String>,
        start_tab_key: Option<String>,
        app_icon_key: Option<String>,
        expressive_motion_enabled: Option<bool>,
        reduced_motion_enabled: Option<bool>,
    ) -> AppSnapshot {
        let explicit_dynamic = dynamic_color_enabled.is_some();
        let explicit_accent = accent_palette_key.is_some();
        if let Some(v) = dark_mode_mode {
            self.theme.dark_mode_mode = v;
            if let Some(s) = store {
                let _ = s.put_string(KEY_DARK_MODE, &v.to_string());
            }
        }
        if let Some(v) = dynamic_color_enabled {
            self.theme.dynamic_color_enabled = v;
            if let Some(s) = store {
                let _ = s.put_string(KEY_DYNAMIC_COLOR, if v { "true" } else { "false" });
            }
        }
        if let Some(v) = amoled_dark_enabled {
            self.theme.amoled_dark_enabled = v;
            if let Some(s) = store {
                let _ = s.put_string(KEY_AMOLED_DARK, if v { "true" } else { "false" });
            }
        }
        if let Some(v) = accent_palette_key {
            self.theme.accent_palette_key = v.clone();
            if let Some(s) = store {
                let _ = s.put_string(KEY_ACCENT_PALETTE, &v);
            }
        }
        if let Some(v) = alias_note_color_key {
            let norm = normalize_alias_note_color(&v);
            self.theme.alias_note_color_key = norm.clone();
            if let Some(s) = store {
                let _ = s.put_string(KEY_ALIAS_NOTE_COLOR, &norm);
            }
        }
        if let Some(v) = start_tab_key {
            let norm = normalize_start_tab(&v);
            self.theme.start_tab_key = norm.clone();
            if let Some(s) = store {
                let _ = s.put_string(KEY_START_TAB, &norm);
            }
        }
        if let Some(v) = app_icon_key {
            let norm = normalize_app_icon(&v);
            self.theme.app_icon_key = norm.clone();
            if let Some(s) = store {
                let _ = s.put_string(KEY_APP_ICON, &norm);
            }
            if !explicit_dynamic {
                self.theme.dynamic_color_enabled = false;
                if let Some(s) = store {
                    let _ = s.put_string(KEY_DYNAMIC_COLOR, "false");
                }
            }
            if !explicit_accent {
                let coupled_accent = nythe_domain::theme::accent_palette_for_app_icon(&norm);
                self.theme.accent_palette_key = coupled_accent.to_string();
                if let Some(s) = store {
                    let _ = s.put_string(KEY_ACCENT_PALETTE, coupled_accent);
                }
            }
        }
        if let Some(v) = expressive_motion_enabled {
            self.theme.expressive_motion_enabled = v;
            if let Some(s) = store {
                let _ = s.put_string(KEY_EXPRESSIVE_MOTION, if v { "true" } else { "false" });
            }
        }
        if let Some(v) = reduced_motion_enabled {
            self.theme.reduced_motion_enabled = v;
            if let Some(s) = store {
                let _ = s.put_string(KEY_REDUCED_MOTION, if v { "true" } else { "false" });
            }
        }
        self.bump();
        self.snapshot()
    }

    pub fn set_block_screenshots(
        &mut self,
        store: Option<&dyn KeyValueStore>,
        enabled: bool,
    ) -> AppSnapshot {
        self.block_screenshots_enabled = enabled;
        if let Some(s) = store {
            let _ = s.put_string(
                crate::workflows::KEY_BLOCK_SCREENSHOTS,
                if enabled { "true" } else { "false" },
            );
        }
        self.bump();
        self.snapshot()
    }

    pub fn set_alias_search_enabled(
        &mut self,
        store: Option<&dyn KeyValueStore>,
        enabled: bool,
    ) -> AppSnapshot {
        self.alias_search_enabled = enabled;
        if let Some(s) = store {
            let _ = s.put_string(
                KEY_ALIAS_SEARCH_ENABLED,
                if enabled { "true" } else { "false" },
            );
        }
        self.bump();
        self.snapshot()
    }

    pub fn clear_newly_created_access_key_token(&mut self) -> AppSnapshot {
        self.user_account.newly_created_access_key_token.clear();
        self.bump();
        self.snapshot()
    }

    #[cfg(feature = "network")]
    pub(super) fn persist_defaults(&self, store: &dyn KeyValueStore) {
        let _ = store.put_string(KEY_DEFAULT_DOMAIN, &self.defaults.default_domain);
        let _ = store.put_string(KEY_DEFAULT_RECIPIENT, &self.defaults.default_recipient);
        let _ = store.put_string(KEY_DEFAULT_FORMAT, &self.defaults.default_format);
        let _ = store.put_string(KEY_DEFAULT_FROM_NAME, &self.defaults.default_from_name);
        let _ = store.put_string(
            KEY_AVAILABLE_DOMAINS,
            &self.defaults.available_domains.join(","),
        );
        let _ = store.put_string(
            KEY_AVAILABLE_RECIPIENTS,
            &self.defaults.available_recipients.join(","),
        );
        let _ = store.put_string(
            KEY_BLOCK_TRACKERS,
            if self.defaults.block_trackers {
                "true"
            } else {
                "false"
            },
        );
        let _ = store.put_string(
            KEY_REMOVE_HEADER,
            if self.defaults.remove_header {
                "true"
            } else {
                "false"
            },
        );
        let _ = store.put_string(
            KEY_LOG_ISSUES,
            if self.defaults.log_issues {
                "true"
            } else {
                "false"
            },
        );
        let _ = store.put_string(
            KEY_UNSUBSCRIBE_BEHAVIOUR,
            &self.defaults.unsubscribe_behaviour.to_string(),
        );
    }

    #[cfg(feature = "network")]
    pub(super) fn apply_defaults_value(&mut self, store: &dyn KeyValueStore, data: &Value) {
        self.defaults = merge_defaults_from_json(&self.defaults, data);
        if self.account_email.is_empty() && !self.defaults.default_recipient.is_empty() {
            self.account_email = self.defaults.default_recipient.clone();
            self.user_account.email = self.account_email.clone();
        }
        self.persist_defaults(store);
        self.bump();
    }

    pub(super) fn reset_after_logout(&mut self, store: &dyn KeyValueStore) {
        for key in [
            KEY_ACCESS_KEY,
            KEY_BEARER_TOKEN,
            KEY_ACCOUNT_EMAIL,
            KEY_CACHED_ALIASES,
            KEY_WATCHED_ALIAS_IDS,
            KEY_PREVIOUS_WATCHED_ALIASES,
            KEY_ALIAS_WATCH_ENABLED,
            KEY_ALIAS_SEARCH_ENABLED,
            crate::workflows::KEY_WIDGET_LAST_ALIAS,
            KEY_AVAILABLE_DOMAINS,
            KEY_AVAILABLE_RECIPIENTS,
            KEY_DEFAULT_DOMAIN,
            KEY_DEFAULT_RECIPIENT,
            KEY_DEFAULT_FORMAT,
            KEY_DEFAULT_FROM_NAME,
            KEY_BLOCK_TRACKERS,
            KEY_REMOVE_HEADER,
            KEY_LOG_ISSUES,
            KEY_UNSUBSCRIBE_BEHAVIOUR,
        ] {
            let _ = store.delete_key(key);
        }
        let saved_theme = self.theme.clone();
        let saved_url = self.base_url.clone();
        let saved_block_screenshots = self.block_screenshots_enabled;
        *self = Self::default();
        self.theme = saved_theme;
        self.base_url = saved_url;
        self.block_screenshots_enabled = saved_block_screenshots;
        let _ = self.dispatch_shell(AppEvent::SignOut);
        self.bump();
    }

    #[cfg(feature = "network")]
    pub(super) fn build_detached_client(
        store: &dyn KeyValueStore,
    ) -> Result<(nythe_network::NytheClient, String), String> {
        let bearer = read_str_or(store, KEY_BEARER_TOKEN, "");
        if bearer.is_empty() {
            return Err("Authentication is required".to_string());
        }
        let base_url = normalize_api_base_url(&read_raw_str(store, KEY_BASE_URL));
        let access_key = read_str_or(store, KEY_ACCESS_KEY, "");
        let client = nythe_network::NytheClient::new(&base_url, true).map_err(|e| e.to_string())?;
        let key_opt = (!access_key.is_empty()).then_some(access_key);
        client.set_credentials(key_opt, Some(bearer.clone()));
        Ok((client, bearer))
    }

    #[cfg(feature = "network")]
    pub(super) fn build_public_client(
        store: &dyn KeyValueStore,
    ) -> Result<nythe_network::NytheClient, String> {
        let base_url = normalize_api_base_url(&read_raw_str(store, KEY_BASE_URL));
        nythe_network::NytheClient::new(&base_url, true).map_err(|e| e.to_string())
    }

    #[cfg(feature = "network")]
    pub(super) fn sync_detached_rotation(
        store: &dyn KeyValueStore,
        client: &nythe_network::NytheClient,
        orig: &str,
    ) {
        if let Some(current) = client.current_token() {
            let trimmed = current.trim();
            if !trimmed.is_empty() && trimmed != orig {
                let _ = store.put_string(KEY_BEARER_TOKEN, trimmed);
            }
        }
    }

    #[cfg(feature = "network")]
    pub(super) fn build_client(
        &self,
        store: &dyn KeyValueStore,
    ) -> Result<(nythe_network::NytheClient, String), String> {
        Self::build_detached_client(store)
    }

    #[cfg(feature = "network")]
    pub(super) fn sync_rotation(
        &self,
        store: &dyn KeyValueStore,
        client: &nythe_network::NytheClient,
        orig: &str,
    ) {
        Self::sync_detached_rotation(store, client, orig);
    }

    pub fn open_sheet_or_reason(&mut self, sheet: Sheet) -> Result<AppState, String> {
        self.dispatch_shell(AppEvent::OpenSheet(sheet))
            .map_err(|e| match e {
                AppError::WebSessionRequired => {
                    "Sign in with Email or Passkey to unlock this feature".to_string()
                }
                other => other.to_string(),
            })
    }

    pub fn navigate_to_route(&mut self, route: Route) -> Result<AppState, AppError> {
        self.dispatch_shell(AppEvent::Navigate(route))
    }
}
