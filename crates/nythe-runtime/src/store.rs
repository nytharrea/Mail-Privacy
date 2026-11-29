//! Complete Rust-owned application state store (`AppStore`) and action executor.
//!
//! `AppStore` owns reactive state, optimistic mutations with rollback, paginated API
//! synchronization, session capability enforcement, step-up `80001` detection, and
//! preference/cache persistence through `KeyValueStore`. Android's ViewModel becomes
//! a thin observer rendering `AppSnapshot`.

use crate::app_shell::{AppError, AppEvent, AppState, Route, SessionCapability, Sheet};
use crate::presenters::{compute_security_posture, SecurityPostureView};
use crate::skeleton::{
    compute_overview_snapshot, compute_seven_day_telemetry_for_aliases, format_aliases_csv_export,
    OverviewSnapshot,
};
#[cfg(any(feature = "network", test))]
use crate::workflows::write_cached_aliases;
use crate::workflows::{
    read_bool_or, read_cached_aliases, read_i32_or, read_raw_str, read_str_or, KeyValueStore,
    KEY_ACCENT_PALETTE, KEY_ACCESS_KEY, KEY_ACCOUNT_EMAIL, KEY_ALIAS_NOTE_COLOR,
    KEY_ALIAS_WATCH_ENABLED, KEY_AMOLED_DARK, KEY_APP_ICON, KEY_BASE_URL, KEY_BEARER_TOKEN,
    KEY_CACHED_ALIASES, KEY_DARK_MODE, KEY_DEFAULT_DOMAIN, KEY_DEFAULT_FORMAT,
    KEY_DEFAULT_FROM_NAME, KEY_DEFAULT_RECIPIENT, KEY_DYNAMIC_COLOR, KEY_PREVIOUS_WATCHED_ALIASES,
    KEY_START_TAB, KEY_WATCHED_ALIAS_IDS,
};
use nythe_domain::alias_engine::{build_alias_page, AliasPage, AliasQuerySpec};
use nythe_domain::entities::{
    apply_optimistic_alias_metadata, apply_optimistic_alias_pin, apply_optimistic_alias_toggle,
    apply_optimistic_bulk_enabled, apply_optimistic_bulk_pinned, build_alias_update_request,
    build_rule_payload_json, normalize_alias_note_color, normalize_api_base_url,
    normalize_app_icon, normalize_start_tab, reorder_rule_ids, AccessKey, AccountDefaults,
    Announcement, BlocklistItem, DiagnosticLog, DnsCheckResult, DnsConfig, PasskeyCredential,
    Recipient, Rule, RuleAction, RuleCondition, ThemePreferences, UserAccount, WildcardDomainInfo,
};
#[cfg(feature = "network")]
use nythe_domain::entities::{
    merge_defaults_from_json, parse_dns_check_results, prepend_unique_alias,
};
use nythe_domain::models::{Alias, CustomDomain, TelemetrySummary};
use nythe_utils::utils::validate_access_key;
use serde_json::json;
#[cfg(feature = "network")]
use serde_json::Value;
use std::collections::HashMap;
#[cfg(feature = "network")]
use std::collections::HashSet;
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
const STEP_UP_REQUIRED_CODE: i64 = 80001;
const TOTP_REQUIRED_CODE: i64 = 70001;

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

    fn bump(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }

    fn ok_outcome(&self, toast: Option<String>, created_text: String) -> ActionOutcome {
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

    fn err_outcome(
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

        self.theme = ThemePreferences {
            dark_mode_mode: read_i32_or(store, KEY_DARK_MODE, 1),
            dynamic_color_enabled: read_bool_or(store, KEY_DYNAMIC_COLOR, false),
            amoled_dark_enabled: read_bool_or(store, KEY_AMOLED_DARK, false),
            accent_palette_key: read_str_or(store, KEY_ACCENT_PALETTE, "monochrome"),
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

    pub fn clear_newly_created_access_key_token(&mut self) -> AppSnapshot {
        self.user_account.newly_created_access_key_token.clear();
        self.bump();
        self.snapshot()
    }

    #[cfg(feature = "network")]
    fn persist_defaults(&self, store: &dyn KeyValueStore) {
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
    fn apply_defaults_value(&mut self, store: &dyn KeyValueStore, data: &Value) {
        self.defaults = merge_defaults_from_json(&self.defaults, data);
        if self.account_email.is_empty() && !self.defaults.default_recipient.is_empty() {
            self.account_email = self.defaults.default_recipient.clone();
            self.user_account.email = self.account_email.clone();
        }
        self.persist_defaults(store);
        self.bump();
    }

    fn reset_after_logout(&mut self, store: &dyn KeyValueStore) {
        for key in [
            KEY_ACCESS_KEY,
            KEY_BEARER_TOKEN,
            KEY_ACCOUNT_EMAIL,
            KEY_CACHED_ALIASES,
            KEY_WATCHED_ALIAS_IDS,
            KEY_PREVIOUS_WATCHED_ALIASES,
            KEY_ALIAS_WATCH_ENABLED,
            KEY_ALIAS_SEARCH_ENABLED,
            KEY_AVAILABLE_DOMAINS,
            KEY_AVAILABLE_RECIPIENTS,
        ] {
            let _ = store.delete_key(key);
        }
        let saved_theme = self.theme.clone();
        let saved_url = self.base_url.clone();
        *self = Self::default();
        self.theme = saved_theme;
        self.base_url = saved_url;
        let _ = self.dispatch_shell(AppEvent::SignOut);
        self.bump();
    }

    #[cfg(feature = "network")]
    fn build_client(
        &self,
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
    fn sync_rotation(
        &self,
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

    pub fn login_with_password(
        &mut self,
        store: &dyn KeyValueStore,
        base_url: &str,
        email: &str,
        password: &str,
        otp: &str,
    ) -> ActionOutcome {
        let clean_email = email.trim();
        let clean_url = normalize_api_base_url(base_url);
        if clean_url.is_empty() {
            return self.err_outcome(
                "Server URL is required (e.g. https://api.example.com)",
                None,
                false,
                false,
            );
        }
        if clean_email.is_empty() || password.is_empty() {
            return self.err_outcome("Email and password are required", None, false, false);
        }
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            let had_otp = !otp.trim().is_empty();
            match client.login_with_credentials(clean_email, password, otp.trim()) {
                Ok(auth) => {
                    let _ = store.put_string(KEY_BASE_URL, &clean_url);
                    let _ = store.put_string(KEY_ACCESS_KEY, "");
                    let _ = store.put_string(KEY_BEARER_TOKEN, &auth.token);
                    let _ = store.put_string(KEY_ACCOUNT_EMAIL, clean_email);
                    self.base_url = clean_url;
                    self.account_email = clean_email.to_string();
                    self.user_account.email = clean_email.to_string();
                    self.is_web_session = auth.token.starts_with("cookie:");
                    let cap = if self.is_web_session {
                        SessionCapability::FullWeb
                    } else {
                        SessionCapability::AccessKeyLite
                    };
                    let _ = self.dispatch_shell(AppEvent::Authenticate(cap));
                    if let Ok(val) = serde_json::to_value(&auth) {
                        self.apply_defaults_value(store, &val);
                    }
                    self.ok_outcome(Some("Signed in to Nythe".into()), String::new())
                }
                Err(e) => {
                    let code = e.error_code();
                    let req_totp = code == Some(TOTP_REQUIRED_CODE) && !had_otp;
                    self.err_outcome(e.to_string(), code, false, req_totp)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, clean_url, otp);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn login_with_access_key(
        &mut self,
        store: &dyn KeyValueStore,
        base_url: &str,
        access_key: &str,
    ) -> ActionOutcome {
        let clean_key = access_key.trim();
        let clean_url = normalize_api_base_url(base_url);
        if clean_url.is_empty() {
            return self.err_outcome(
                "Server URL is required (e.g. https://api.example.com)",
                None,
                false,
                false,
            );
        }
        if let Err(err) = validate_access_key(clean_key) {
            return self.err_outcome(err, None, false, false);
        }
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            match client.authenticate(clean_key) {
                Ok(auth) => {
                    let _ = store.put_string(KEY_BASE_URL, &clean_url);
                    let _ = store.put_string(KEY_ACCESS_KEY, clean_key);
                    let _ = store.put_string(KEY_BEARER_TOKEN, &auth.token);
                    let resolved_email = if !auth.recipient.trim().is_empty() {
                        auth.recipient.trim().to_string()
                    } else {
                        self.account_email.clone()
                    };
                    let _ = store.put_string(KEY_ACCOUNT_EMAIL, &resolved_email);
                    self.base_url = clean_url;
                    self.account_email = resolved_email.clone();
                    self.user_account.email = resolved_email;
                    self.is_web_session = false;
                    let _ = self
                        .dispatch_shell(AppEvent::Authenticate(SessionCapability::AccessKeyLite));
                    if let Ok(val) = serde_json::to_value(&auth) {
                        self.apply_defaults_value(store, &val);
                    }
                    self.ok_outcome(
                        Some("Connected with Access Key (Lite Mode)".into()),
                        String::new(),
                    )
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, clean_url);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn passkey_login_begin(&self, base_url: &str, email: &str) -> PasskeyBeginOutcome {
        let clean_url = normalize_api_base_url(base_url);
        if clean_url.is_empty() {
            return PasskeyBeginOutcome {
                ok: false,
                options_json: String::new(),
                ceremony_cookie: String::new(),
                discoverable: true,
                error: Some("Server URL is required (e.g. https://api.example.com)".into()),
            };
        }
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => {
                    return PasskeyBeginOutcome {
                        ok: false,
                        options_json: String::new(),
                        ceremony_cookie: String::new(),
                        discoverable: true,
                        error: Some(e.to_string()),
                    }
                }
            };
            match client.passkey_login_begin(email.trim()) {
                Ok(val) => PasskeyBeginOutcome {
                    ok: true,
                    options_json: val
                        .get("options")
                        .map(Value::to_string)
                        .unwrap_or_else(|| "{}".to_string()),
                    ceremony_cookie: val
                        .get("ceremony_cookie")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    discoverable: val
                        .get("discoverable")
                        .and_then(Value::as_bool)
                        .unwrap_or(true),
                    error: None,
                },
                Err(e) => PasskeyBeginOutcome {
                    ok: false,
                    options_json: String::new(),
                    ceremony_cookie: String::new(),
                    discoverable: true,
                    error: Some(e.to_string()),
                },
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (clean_url, email);
            PasskeyBeginOutcome {
                ok: false,
                options_json: String::new(),
                ceremony_cookie: String::new(),
                discoverable: true,
                error: Some("Network support is disabled in this build.".into()),
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn passkey_login_finish(
        &mut self,
        store: &dyn KeyValueStore,
        base_url: &str,
        ceremony_cookie: &str,
        credential_json: &str,
        discoverable: bool,
        fallback_email: &str,
    ) -> ActionOutcome {
        let clean_url = normalize_api_base_url(base_url);
        if clean_url.is_empty() {
            return self.err_outcome(
                "Server URL is required (e.g. https://api.example.com)",
                None,
                false,
                false,
            );
        }
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            match client.passkey_login_finish(
                ceremony_cookie,
                credential_json,
                discoverable,
                fallback_email.trim(),
            ) {
                Ok(auth) => {
                    let resolved_email = if auth.recipient.trim().is_empty() {
                        fallback_email.trim().to_string()
                    } else {
                        auth.recipient.trim().to_string()
                    };
                    let _ = store.put_string(KEY_BASE_URL, &clean_url);
                    let _ = store.put_string(KEY_ACCESS_KEY, "");
                    let _ = store.put_string(KEY_BEARER_TOKEN, &auth.token);
                    let _ = store.put_string(KEY_ACCOUNT_EMAIL, &resolved_email);
                    self.base_url = clean_url;
                    self.account_email = resolved_email.clone();
                    self.user_account.email = resolved_email;
                    self.is_web_session = true;
                    let _ = self.dispatch_shell(AppEvent::Authenticate(SessionCapability::FullWeb));
                    if let Ok(val) = serde_json::to_value(&auth) {
                        self.apply_defaults_value(store, &val);
                    }
                    self.ok_outcome(Some("Signed in with Passkey".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (
                store,
                clean_url,
                ceremony_cookie,
                credential_json,
                discoverable,
                fallback_email,
            );
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn passkey_register_begin(&self, store: &dyn KeyValueStore) -> PasskeyBeginOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    return PasskeyBeginOutcome {
                        ok: false,
                        options_json: String::new(),
                        ceremony_cookie: String::new(),
                        discoverable: true,
                        error: Some(err),
                    }
                }
            };
            let res = client.passkey_register_begin();
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => PasskeyBeginOutcome {
                    ok: true,
                    options_json: val
                        .get("options")
                        .map(Value::to_string)
                        .unwrap_or_else(|| "{}".to_string()),
                    ceremony_cookie: val
                        .get("ceremony_cookie")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    discoverable: true,
                    error: None,
                },
                Err(e) => PasskeyBeginOutcome {
                    ok: false,
                    options_json: String::new(),
                    ceremony_cookie: String::new(),
                    discoverable: true,
                    error: Some(e.to_string()),
                },
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            PasskeyBeginOutcome {
                ok: false,
                options_json: String::new(),
                ceremony_cookie: String::new(),
                discoverable: true,
                error: Some("Network support is disabled in this build.".into()),
            }
        }
    }

    pub fn passkey_register_finish(
        &mut self,
        store: &dyn KeyValueStore,
        ceremony_cookie: &str,
        credential_json: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.passkey_register_finish(ceremony_cookie, credential_json);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.fetch_account_and_subscription(store);
                    self.ok_outcome(Some("Passkey registered".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, ceremony_cookie, credential_json);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn step_up_password(&mut self, store: &dyn KeyValueStore, password: &str) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.step_up_password(password);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => self.ok_outcome(Some("Identity verified".into()), String::new()),
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, password);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn step_up_passkey_begin(&self, store: &dyn KeyValueStore) -> PasskeyBeginOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    return PasskeyBeginOutcome {
                        ok: false,
                        options_json: String::new(),
                        ceremony_cookie: String::new(),
                        discoverable: true,
                        error: Some(err),
                    }
                }
            };
            let res = client.step_up_passkey_begin();
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => PasskeyBeginOutcome {
                    ok: true,
                    options_json: val
                        .get("options")
                        .map(Value::to_string)
                        .unwrap_or_else(|| "{}".to_string()),
                    ceremony_cookie: val
                        .get("ceremony_cookie")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    discoverable: true,
                    error: None,
                },
                Err(e) => PasskeyBeginOutcome {
                    ok: false,
                    options_json: String::new(),
                    ceremony_cookie: String::new(),
                    discoverable: true,
                    error: Some(e.to_string()),
                },
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            PasskeyBeginOutcome {
                ok: false,
                options_json: String::new(),
                ceremony_cookie: String::new(),
                discoverable: true,
                error: Some("Network support is disabled in this build.".into()),
            }
        }
    }

    pub fn step_up_passkey_finish(
        &mut self,
        store: &dyn KeyValueStore,
        ceremony_cookie: &str,
        credential_json: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.step_up_passkey_finish(ceremony_cookie, credential_json);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    self.ok_outcome(Some("Identity verified via Passkey".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, ceremony_cookie, credential_json);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn initiate_password_reset(&self, base_url: &str, email: &str) -> ActionOutcome {
        let clean = email.trim();
        let clean_url = normalize_api_base_url(base_url);
        if clean_url.is_empty() {
            return self.err_outcome(
                "Server URL is required (e.g. https://api.example.com)",
                None,
                false,
                false,
            );
        }
        if clean.is_empty() {
            return self.err_outcome("Enter your account email address", None, false, false);
        }
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            let body = json!({ "email": clean }).to_string();
            match client.execute_raw_json("POST", "/v1/initiatepasswordreset", Some(&body)) {
                Ok(_) => self.ok_outcome(
                    Some("Password reset code sent to your email".into()),
                    String::new(),
                ),
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = clean_url;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn confirm_password_reset(
        &self,
        base_url: &str,
        otp: &str,
        new_password: &str,
    ) -> ActionOutcome {
        let clean_url = normalize_api_base_url(base_url);
        if clean_url.is_empty() {
            return self.err_outcome(
                "Server URL is required (e.g. https://api.example.com)",
                None,
                false,
                false,
            );
        }
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            let body = json!({ "otp": otp.trim(), "password": new_password }).to_string();
            match client.execute_raw_json("PUT", "/v1/resetpassword", Some(&body)) {
                Ok(_) => self.ok_outcome(
                    Some("Password reset successful. Sign in with your new password.".into()),
                    String::new(),
                ),
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (clean_url, otp, new_password);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn sync_server_defaults(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.fetch_defaults();
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(def) => {
                    if let Ok(val) = serde_json::to_value(&def) {
                        self.apply_defaults_value(store, &val);
                    }
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn update_default_setting(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                action,
                params_json,
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let params: Value =
                        serde_json::from_str(params_json).unwrap_or_else(|_| json!({}));
                    match action {
                        "set_default_domain" => {
                            if let Some(v) = params.get("domain").and_then(Value::as_str) {
                                self.defaults.default_domain = v.trim().to_string();
                            }
                        }
                        "set_default_recipient" => {
                            if let Some(v) = params.get("recipient").and_then(Value::as_str) {
                                self.defaults.default_recipient = v.trim().to_string();
                            }
                        }
                        "set_alias_format" => {
                            if let Some(v) = params.get("alias_format").and_then(Value::as_str) {
                                self.defaults.default_format = v.trim().to_string();
                            }
                        }
                        "set_from_name" => {
                            if let Some(v) = params.get("from_name").and_then(Value::as_str) {
                                self.defaults.default_from_name = v.trim().to_string();
                            }
                        }
                        "set_remove_header" => {
                            if let Some(v) = params.get("remove_header").and_then(Value::as_bool) {
                                self.defaults.remove_header = v;
                            }
                        }
                        "set_block_trackers" => {
                            if let Some(v) = params.get("block_trackers").and_then(Value::as_bool) {
                                self.defaults.block_trackers = v;
                            }
                        }
                        "set_unsubscribe_behaviour" => {
                            if let Some(v) = params
                                .get("list_unsubscribe_behaviour")
                                .and_then(Value::as_i64)
                            {
                                self.defaults.unsubscribe_behaviour = v as i32;
                            }
                        }
                        "set_log_issues" => {
                            if let Some(v) = params.get("log_issues").and_then(Value::as_bool) {
                                self.defaults.log_issues = v;
                            }
                        }
                        _ => {}
                    }
                    self.persist_defaults(store);
                    self.bump();
                    self.ok_outcome(Some("Setting updated".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, action, params_json);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn refresh_aliases(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, mut current_token) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let want_deleted = self.filter.selected_chip == "deleted";
            let status = if want_deleted {
                "deleted".to_string()
            } else {
                "active_inactive".to_string()
            };

            let mut all_aliases: Vec<Alias> = Vec::new();
            let mut seen: HashSet<String> = HashSet::new();
            let mut total = usize::MAX;

            for page in 1..=50usize {
                let filter = nythe_domain::models::AliasFilter {
                    page,
                    status: status.clone(),
                    ..Default::default()
                };
                let res = client.fetch_aliases(&filter);
                self.sync_rotation(store, &client, &current_token);
                if let Some(tok) = client.current_token() {
                    current_token = tok;
                }
                match res {
                    Ok(list) => {
                        if list.total > 0 {
                            total = list.total;
                        }
                        if list.aliases.is_empty() {
                            break;
                        }
                        let mut added = 0usize;
                        for alias in list.aliases {
                            if !alias.id.is_empty() && seen.insert(alias.id.clone()) {
                                all_aliases.push(alias);
                                added += 1;
                            }
                        }
                        if added == 0 || all_aliases.len() >= total {
                            break;
                        }
                    }
                    Err(e) => {
                        return self.err_outcome(e.to_string(), e.error_code(), false, false);
                    }
                }
            }

            self.aliases = all_aliases;
            if !want_deleted {
                let _ = write_cached_aliases(store, &self.aliases);
            }
            self.bump();
            self.ok_outcome(None, String::new())
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn create_quick_alias(
        &mut self,
        store: &dyn KeyValueStore,
        description: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let mut format = self.defaults.default_format.trim().to_ascii_lowercase();
            if !matches!(format.as_str(), "words" | "random" | "uuid") {
                format = "words".to_string();
            }
            let domain = if self.defaults.default_domain.trim().is_empty() {
                "mailx.net".to_string()
            } else {
                self.defaults.default_domain.trim().to_string()
            };
            let req = nythe_domain::models::AliasRequest {
                description: description.trim().to_string(),
                enabled: true,
                recipients: self.defaults.default_recipient.trim().to_string(),
                from_name: self.defaults.default_from_name.trim().to_string(),
                format,
                domain,
                wildcard_local_part: None,
                wildcard_delimiter: None,
                local_part: None,
            };
            let res = client.create_alias(&req);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(created) => {
                    let name = created.alias.name.clone();
                    prepend_unique_alias(&mut self.aliases, created.alias);
                    let _ = write_cached_aliases(store, &self.aliases);
                    self.bump();
                    self.ok_outcome(Some(format!("Created & copied: {name}")), name)
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, description);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn create_alias(&mut self, store: &dyn KeyValueStore, request_json: &str) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let req: nythe_domain::models::AliasRequest = match serde_json::from_str(request_json) {
                Ok(r) => r,
                Err(e) => return self.err_outcome(e.to_string(), None, false, false),
            };
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.create_alias(&req);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(created) => {
                    let name = created.alias.name.clone();
                    prepend_unique_alias(&mut self.aliases, created.alias);
                    let _ = write_cached_aliases(store, &self.aliases);
                    self.bump();
                    self.ok_outcome(Some(format!("Created alias: {name}")), name)
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, request_json);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn toggle_alias_enabled(
        &mut self,
        store: &dyn KeyValueStore,
        alias_id: &str,
        new_enabled: bool,
    ) -> ActionOutcome {
        let Some(existing) = self.aliases.iter().find(|a| a.id == alias_id).cloned() else {
            return self.err_outcome("Alias not found", None, false, false);
        };
        let req = build_alias_update_request(
            &existing,
            new_enabled,
            &existing.description,
            &existing.from_name,
            &existing.recipients,
        );
        apply_optimistic_alias_toggle(&mut self.aliases, alias_id, new_enabled);
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    apply_optimistic_alias_toggle(&mut self.aliases, alias_id, existing.enabled);
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = client.update_alias(alias_id, &req);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = write_cached_aliases(store, &self.aliases);
                    let msg = if new_enabled {
                        "Alias enabled"
                    } else {
                        "Alias paused"
                    };
                    self.ok_outcome(Some(msg.into()), String::new())
                }
                Err(e) => {
                    apply_optimistic_alias_toggle(&mut self.aliases, alias_id, existing.enabled);
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, req);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn toggle_alias_pinned(
        &mut self,
        store: &dyn KeyValueStore,
        alias_id: &str,
        new_pinned: bool,
    ) -> ActionOutcome {
        let Some(existing) = self.aliases.iter().find(|a| a.id == alias_id).cloned() else {
            return self.err_outcome("Alias not found", None, false, false);
        };
        apply_optimistic_alias_pin(&mut self.aliases, alias_id, new_pinned);
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    apply_optimistic_alias_pin(&mut self.aliases, alias_id, existing.pinned);
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = client.pin_alias(alias_id, new_pinned);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = write_cached_aliases(store, &self.aliases);
                    self.ok_outcome(
                        Some(
                            if new_pinned {
                                "Pinned alias"
                            } else {
                                "Unpinned alias"
                            }
                            .into(),
                        ),
                        String::new(),
                    )
                }
                Err(e) => {
                    apply_optimistic_alias_pin(&mut self.aliases, alias_id, existing.pinned);
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, existing);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn update_alias_metadata(
        &mut self,
        store: &dyn KeyValueStore,
        alias_id: &str,
        description: &str,
        from_name: &str,
        recipients: &str,
    ) -> ActionOutcome {
        let Some(existing) = self.aliases.iter().find(|a| a.id == alias_id).cloned() else {
            return self.err_outcome("Alias not found", None, false, false);
        };
        let req = build_alias_update_request(
            &existing,
            existing.enabled,
            description,
            from_name,
            recipients,
        );
        apply_optimistic_alias_metadata(
            &mut self.aliases,
            alias_id,
            description,
            from_name,
            recipients,
        );
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    apply_optimistic_alias_metadata(
                        &mut self.aliases,
                        alias_id,
                        &existing.description,
                        &existing.from_name,
                        &existing.recipients,
                    );
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = client.update_alias(alias_id, &req);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = write_cached_aliases(store, &self.aliases);
                    self.ok_outcome(Some("Alias updated".into()), String::new())
                }
                Err(e) => {
                    apply_optimistic_alias_metadata(
                        &mut self.aliases,
                        alias_id,
                        &existing.description,
                        &existing.from_name,
                        &existing.recipients,
                    );
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, req);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn pause_alias(
        &mut self,
        store: &dyn KeyValueStore,
        alias_id: &str,
        value: i32,
        unit: &str,
    ) -> ActionOutcome {
        self.run_controller_and_refresh_aliases(
            store,
            "pause_alias",
            &json!({ "alias_id": alias_id, "value": value, "unit": unit }).to_string(),
            &format!("Alias paused for {value} {unit}"),
        )
    }

    pub fn unpause_alias(&mut self, store: &dyn KeyValueStore, alias_id: &str) -> ActionOutcome {
        self.run_controller_and_refresh_aliases(
            store,
            "unpause_alias",
            &json!({ "alias_id": alias_id }).to_string(),
            "Alias resumed",
        )
    }

    pub fn restore_alias(&mut self, store: &dyn KeyValueStore, alias_id: &str) -> ActionOutcome {
        self.run_controller_and_refresh_aliases(
            store,
            "restore_alias",
            &json!({ "alias_id": alias_id }).to_string(),
            "Alias restored",
        )
    }

    pub fn forget_alias(&mut self, store: &dyn KeyValueStore, alias_id: &str) -> ActionOutcome {
        self.run_controller_and_refresh_aliases(
            store,
            "forget_alias",
            &json!({ "alias_id": alias_id }).to_string(),
            "Alias permanently forgotten",
        )
    }

    pub fn delete_alias(&mut self, store: &dyn KeyValueStore, alias_id: &str) -> ActionOutcome {
        let prev = self.aliases.clone();
        self.aliases.retain(|a| a.id != alias_id);
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    self.aliases = prev;
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = client.delete_alias(alias_id);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = write_cached_aliases(store, &self.aliases);
                    self.ok_outcome(Some("Alias deleted".into()), String::new())
                }
                Err(e) => {
                    self.aliases = prev;
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, prev);
            self.ok_outcome(Some("Alias deleted".into()), String::new())
        }
    }

    pub fn bulk_aliases_action(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        ids: &[String],
        flag: bool,
    ) -> ActionOutcome {
        if ids.is_empty() {
            return self.ok_outcome(None, String::new());
        }
        let prev = self.aliases.clone();
        match action {
            "bulk_enable" => apply_optimistic_bulk_enabled(&mut self.aliases, ids, flag),
            "bulk_pin" => apply_optimistic_bulk_pinned(&mut self.aliases, ids, flag),
            "bulk_delete" | "bulk_forget" | "bulk_restore" => {
                self.aliases.retain(|a| !ids.contains(&a.id));
            }
            _ => return self.err_outcome("Unknown bulk alias action", None, false, false),
        }
        self.bump();

        let params = match action {
            "bulk_enable" => json!({ "ids": ids, "enabled": flag }),
            "bulk_pin" => json!({ "ids": ids, "pinned": flag }),
            _ => json!({ "ids": ids }),
        };

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    self.aliases = prev;
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                action,
                &params.to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    if self.filter.selected_chip != "deleted" {
                        let _ = write_cached_aliases(store, &self.aliases);
                    }
                    let count = ids.len();
                    let toast = match action {
                        "bulk_enable" if flag => format!("Enabled {count} aliases"),
                        "bulk_enable" => format!("Paused {count} aliases"),
                        "bulk_pin" if flag => format!("Pinned {count} aliases"),
                        "bulk_pin" => format!("Unpinned {count} aliases"),
                        "bulk_delete" => format!("Deleted {count} aliases"),
                        "bulk_restore" => format!("Restored {count} aliases"),
                        _ => format!("Forgot {count} aliases"),
                    };
                    self.ok_outcome(Some(toast), String::new())
                }
                Err(e) => {
                    self.aliases = prev;
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, params, prev);
            self.ok_outcome(None, String::new())
        }
    }

    fn run_controller_and_refresh_aliases(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
        toast: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                action,
                params_json,
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.refresh_aliases(store);
                    self.ok_outcome(Some(toast.to_string()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, action, params_json, toast);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_wildcard_domain_info(
        &mut self,
        store: &dyn KeyValueStore,
        domain_param: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let clean = domain_param.trim();
            let path = if clean.is_empty() {
                "/v1/aliases/wildcards".to_string()
            } else {
                format!(
                    "/v1/aliases/wildcards?domain={}",
                    nythe_utils::encode_path_segment(clean)
                )
            };
            let res = client.execute_raw_json("GET", &path, None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.wildcard_info = WildcardDomainInfo::from_json_value(&val);
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, domain_param);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_recipients(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/recipients", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.recipients = Recipient::list_from_json(&val);
                    let emails: Vec<String> = self
                        .recipients
                        .iter()
                        .filter(|r| r.is_active && !r.email.trim().is_empty())
                        .map(|r| r.email.clone())
                        .collect();
                    if !emails.is_empty() {
                        self.defaults.available_recipients = emails;
                        self.persist_defaults(store);
                    }
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn mutate_recipient(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
        success_toast: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                action,
                params_json,
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.fetch_recipients(store);
                    self.ok_outcome(Some(success_toast.to_string()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, action, params_json, success_toast);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_domains(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/domains", None);
            self.sync_rotation(store, &client, &orig);
            if let Ok(val) = res {
                if let Ok(parsed) = serde_json::from_value::<Vec<CustomDomain>>(val) {
                    self.custom_domains = parsed;
                }
            }
            if let Ok(cfg_val) = client.execute_raw_json("GET", "/v1/dnsconfig", None) {
                self.sync_rotation(store, &client, &orig);
                self.dns_config = DnsConfig::from_json_value(&cfg_val);
            }
            self.bump();
            self.ok_outcome(None, String::new())
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn add_custom_domain(
        &mut self,
        store: &dyn KeyValueStore,
        domain_name: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let clean = domain_name.trim().to_ascii_lowercase();
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "add_custom_domain",
                &json!({ "name": clean }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let created_id = val
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    let _ = self.fetch_domains(store);
                    self.ok_outcome(Some(format!("Added domain {clean}")), created_id)
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, domain_name);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn verify_domain_dns(
        &mut self,
        store: &dyn KeyValueStore,
        domain_id: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "verify_domain_dns",
                &json!({ "domain_id": domain_id }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let checks = parse_dns_check_results(&val);
                    let passed = checks.iter().filter(|c| c.passed).count();
                    let total = checks.len();
                    self.dns_checks.insert(domain_id.to_string(), checks);
                    let _ = self.fetch_domains(store);
                    self.ok_outcome(
                        Some(format!("DNS check: {passed}/{total} passed")),
                        String::new(),
                    )
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, domain_id);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn mutate_custom_domain(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
        success_toast: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                action,
                params_json,
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.fetch_domains(store);
                    self.ok_outcome(Some(success_toast.to_string()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, action, params_json, success_toast);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_blocklist(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, mut current_token) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let mut all_items: Vec<BlocklistItem> = Vec::new();
            let mut seen: HashSet<String> = HashSet::new();
            let mut total = usize::MAX;

            for page in 1..=50usize {
                let path = format!("/v1/blocklist?page={page}&limit=50");
                let res = client.execute_raw_json("GET", &path, None);
                self.sync_rotation(store, &client, &current_token);
                if let Some(tok) = client.current_token() {
                    current_token = tok;
                }
                match res {
                    Ok(val) => {
                        if let Some(t) = val.get("total").and_then(Value::as_u64) {
                            total = t as usize;
                        }
                        let items = val
                            .get("items")
                            .map(BlocklistItem::list_from_json)
                            .unwrap_or_default();
                        if items.is_empty() {
                            break;
                        }
                        let mut added = 0usize;
                        for item in items {
                            if !item.id.is_empty() && seen.insert(item.id.clone()) {
                                all_items.push(item);
                                added += 1;
                            }
                        }
                        if added == 0 || all_items.len() >= total {
                            break;
                        }
                    }
                    Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
                }
            }
            self.blocklist = all_items;
            self.bump();
            self.ok_outcome(None, String::new())
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn mutate_blocklist(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
        toast: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                action,
                params_json,
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.fetch_blocklist(store);
                    self.ok_outcome(Some(toast.to_string()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, action, params_json, toast);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_rules(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/rules", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.rules = Rule::list_from_json_sorted(&val);
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn save_rule(
        &mut self,
        store: &dyn KeyValueStore,
        rule_id: Option<&str>,
        name: &str,
        operator: &str,
        conditions: &[RuleCondition],
        actions: &[RuleAction],
        forwards: bool,
        replies: bool,
        sends: bool,
        active: bool,
    ) -> ActionOutcome {
        let body = match build_rule_payload_json(
            name, operator, conditions, actions, forwards, replies, sends, active,
        ) {
            Ok(b) => b,
            Err(err) => return self.err_outcome(err, None, false, false),
        };
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let clean_id = rule_id.unwrap_or("").trim();
            let (method, path, toast) = if clean_id.is_empty() {
                ("POST", "/v1/rule".to_string(), "Rule created")
            } else {
                (
                    "PUT",
                    format!("/v1/rule/{}", nythe_utils::encode_path_segment(clean_id)),
                    "Rule updated",
                )
            };
            let res = client.execute_raw_json(method, &path, Some(&body));
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.fetch_rules(store);
                    self.ok_outcome(Some(toast.into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, rule_id, body);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn toggle_rule_active(
        &mut self,
        store: &dyn KeyValueStore,
        rule_id: &str,
        active: bool,
    ) -> ActionOutcome {
        let prev = self.rules.clone();
        if let Some(r) = self.rules.iter_mut().find(|r| r.id == rule_id) {
            r.active = active;
            self.bump();
        }
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    self.rules = prev;
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "toggle_rule_active",
                &json!({ "rule_id": rule_id, "active": active }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => self.ok_outcome(
                    Some(
                        if active {
                            "Rule enabled"
                        } else {
                            "Rule paused"
                        }
                        .into(),
                    ),
                    String::new(),
                ),
                Err(e) => {
                    self.rules = prev;
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, prev);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn move_rule_order(
        &mut self,
        store: &dyn KeyValueStore,
        rule_id: &str,
        move_up: bool,
    ) -> ActionOutcome {
        let Some(new_ids) = reorder_rule_ids(&self.rules, rule_id, move_up) else {
            return self.ok_outcome(None, String::new());
        };
        let prev = self.rules.clone();
        let mut reordered = Vec::with_capacity(new_ids.len());
        for (idx, id) in new_ids.iter().enumerate() {
            if let Some(mut rule) = self.rules.iter().find(|r| &r.id == id).cloned() {
                rule.order = (idx + 1) as i32;
                reordered.push(rule);
            }
        }
        self.rules = reordered;
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    self.rules = prev;
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "reorder_rules",
                &json!({ "ids": new_ids }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => self.ok_outcome(Some("Rule priority updated".into()), String::new()),
                Err(e) => {
                    self.rules = prev;
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, prev);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn delete_rule(&mut self, store: &dyn KeyValueStore, rule_id: &str) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "delete_rule",
                &json!({ "rule_id": rule_id }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.fetch_rules(store);
                    self.ok_outcome(Some("Rule deleted".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, rule_id);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_user_stats(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/stats", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.raw_stats_json = val.to_string();
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn check_server_health(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/livez", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    self.server_health_status = "Healthy (200 OK)".to_string();
                    self.bump();
                    self.ok_outcome(Some("Server is healthy".into()), String::new())
                }
                Err(e) => {
                    self.server_health_status = format!("Issue: {e}");
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_diagnostic_logs(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/logs", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.diagnostic_logs = DiagnosticLog::list_from_json(&val);
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_bounce_log_file(&self, store: &dyn KeyValueStore, log_id: &str) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let path = format!("/v1/logs/{}/file", nythe_utils::encode_path_segment(log_id));
            let res = client.execute_raw_json("GET", &path, None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let text = val
                        .get("text")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .unwrap_or_else(|| val.to_string());
                    self.ok_outcome(None, text)
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, log_id);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn delete_all_diagnostic_logs(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "delete_all_logs",
                "{}",
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    self.diagnostic_logs.clear();
                    self.bump();
                    self.ok_outcome(Some("Diagnostic logs cleared".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_account_and_subscription(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            if let Ok(u) = client.execute_raw_json("GET", "/v1/user", None) {
                self.sync_rotation(store, &client, &orig);
                let fallback = self.account_email.clone();
                self.user_account.apply_user_json(&u, &fallback);
                if !self.user_account.email.is_empty() {
                    self.account_email = self.user_account.email.clone();
                    let _ = store.put_string(KEY_ACCOUNT_EMAIL, &self.account_email);
                }
            }
            if let Ok(s) = client.execute_raw_json("GET", "/v1/subscription", None) {
                self.sync_rotation(store, &client, &orig);
                self.raw_subscription_json = s.to_string();
                self.user_account.apply_subscription_json(&s);
            }
            if let Ok(keys) = client.execute_raw_json("GET", "/v1/accesskeys", None) {
                self.sync_rotation(store, &client, &orig);
                self.access_keys = AccessKey::list_from_json(&keys);
            }
            if let Ok(creds) = client.execute_raw_json("GET", "/v1/user/credentials", None) {
                self.sync_rotation(store, &client, &orig);
                self.passkeys = PasskeyCredential::list_from_json(&creds);
            }
            self.bump();
            self.ok_outcome(None, String::new())
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_announcements(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/announcements", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.announcements = Announcement::list_from_json(&val);
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn account_action(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                action,
                params_json,
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let mut toast = "Done".to_string();
                    match action {
                        "send_account_otp" => toast = "Verification code sent to your email".into(),
                        "verify_account_otp" => {
                            toast = "Account email verified".into();
                            let _ = self.fetch_account_and_subscription(store);
                        }
                        "delete_passkey" => {
                            toast = "Passkey removed".into();
                            let _ = self.fetch_account_and_subscription(store);
                        }
                        "change_password" => toast = "Password updated".into(),
                        "change_email_with_stepup" => {
                            toast = "Email change initiated; check your inbox".into();
                            let _ = self.fetch_account_and_subscription(store);
                        }
                        "initiate_totp" => {
                            self.user_account.totp_setup_secret = val
                                .get("secret")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            self.user_account.totp_setup_uri = val
                                .get("uri")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            self.bump();
                            toast = "2FA setup initialized".into();
                        }
                        "confirm_totp" => {
                            self.user_account.totp_enabled = true;
                            self.user_account.totp_setup_secret.clear();
                            self.user_account.totp_setup_uri.clear();
                            self.user_account.totp_backup_codes = val
                                .get("backup")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            self.bump();
                            toast = "2FA enabled. Save your backup codes.".into();
                        }
                        "disable_totp" => {
                            self.user_account.totp_enabled = false;
                            self.user_account.totp_backup_codes.clear();
                            self.bump();
                            toast = "2FA disabled".into();
                        }
                        "create_access_key" => {
                            self.user_account.newly_created_access_key_token = val
                                .get("token")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            let _ = self.fetch_account_and_subscription(store);
                            toast = "Access key created".into();
                        }
                        "delete_access_key" => {
                            let _ = self.fetch_account_and_subscription(store);
                            toast = "Access key revoked".into();
                        }
                        "request_delete_account_with_stepup" => {
                            self.user_account.delete_account_otp = val
                                .get("otp")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            self.bump();
                            toast = "Deletion confirmation code ready".into();
                        }
                        "confirm_delete_account" => {
                            self.reset_after_logout(store);
                            toast = "Account deleted".into();
                        }
                        _ => {}
                    }
                    self.ok_outcome(Some(toast), String::new())
                }
                Err(e) => {
                    let code = e.error_code();
                    let needs_step_up = code == Some(STEP_UP_REQUIRED_CODE);
                    self.err_outcome(e.to_string(), code, needs_step_up, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (
                store,
                action,
                params_json,
                STEP_UP_REQUIRED_CODE,
                TOTP_REQUIRED_CODE,
            );
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn export_aliases_csv(&self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        if let Ok((client, orig)) = self.build_client(store) {
            let res = client.execute_raw_json("GET", "/v1/aliases/export", None);
            self.sync_rotation(store, &client, &orig);
            if let Ok(val) = res {
                if let Some(csv) = val.get("text").and_then(Value::as_str) {
                    if !csv.trim().is_empty() {
                        return self.ok_outcome(Some("Aliases exported to CSV".into()), csv.into());
                    }
                }
            }
        }
        let _ = store;
        let raw_json = serde_json::to_string(&self.aliases).unwrap_or_else(|_| "[]".into());
        match format_aliases_csv_export(&raw_json) {
            Ok(csv) => self.ok_outcome(Some("Aliases exported from local cache".into()), csv),
            Err(err) => self.err_outcome(err, None, false, false),
        }
    }

    pub fn import_aliases_csv(
        &mut self,
        store: &dyn KeyValueStore,
        csv_text: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.import_aliases_csv(csv_text);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let imported = val.get("count").and_then(Value::as_u64).unwrap_or(0);
                    let skipped = val
                        .get("skipped")
                        .and_then(Value::as_array)
                        .map(|a| a.len())
                        .unwrap_or(0);
                    let _ = self.refresh_aliases(store);
                    self.ok_outcome(
                        Some(format!("Imported {imported} aliases ({skipped} skipped)")),
                        String::new(),
                    )
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, csv_text);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn refresh_all_data(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        let _ = self.sync_server_defaults(store);
        let aliases_res = self.refresh_aliases(store);
        if self.is_web_session {
            let _ = self.fetch_user_stats(store);
            let _ = self.fetch_recipients(store);
            let _ = self.fetch_domains(store);
            let _ = self.fetch_rules(store);
            let _ = self.fetch_blocklist(store);
            let _ = self.fetch_account_and_subscription(store);
            let _ = self.fetch_announcements(store);
        }
        if aliases_res.ok {
            self.ok_outcome(None, String::new())
        } else {
            self.err_outcome(
                aliases_res
                    .error
                    .unwrap_or_else(|| "Sync failed".to_string()),
                aliases_res.error_code,
                false,
                false,
            )
        }
    }

    pub fn logout(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        if let Ok((client, _)) = self.build_client(store) {
            let _ = client.logout();
        }
        self.reset_after_logout(store);
        self.ok_outcome(Some("Signed out".into()), String::new())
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

#[cfg(test)]
mod tests {
    use super::*;
    use nythe_domain::models::AliasStats;
    use std::sync::Mutex;

    #[derive(Default)]
    struct TestKv(Mutex<HashMap<String, String>>);

    impl KeyValueStore for TestKv {
        fn get_string(&self, key: &str) -> Result<Option<String>, String> {
            Ok(self.0.lock().unwrap().get(key).cloned())
        }
        fn put_string(&self, key: &str, value: &str) -> Result<(), String> {
            self.0
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
            Ok(())
        }
        fn delete_key(&self, key: &str) -> Result<(), String> {
            self.0.lock().unwrap().remove(key);
            Ok(())
        }
    }

    fn make_alias(id: &str, name: &str, enabled: bool) -> Alias {
        Alias {
            id: id.into(),
            created_at: Some("2026-11-01T10:00:00Z".into()),
            updated_at: None,
            deleted_at: None,
            name: name.into(),
            enabled,
            description: "Test".into(),
            recipients: "me@example.com".into(),
            from_name: String::new(),
            wildcard: false,
            origin: 0,
            pinned: false,
            paused_until: None,
            stats: AliasStats {
                forwards: 10,
                blocks: 3,
                replies: 1,
                sends: 0,
            },
            is_custom_domain: false,
            is_domain_verified: Some(true),
            is_domain_enabled: true,
        }
    }

    #[test]
    fn hydrate_from_store_restores_session_theme_defaults_and_aliases() {
        let kv = TestKv::default();
        kv.put_string(KEY_BEARER_TOKEN, "cookie:session_xyz")
            .unwrap();
        kv.put_string(KEY_ACCOUNT_EMAIL, "ops@example.com").unwrap();
        kv.put_string(KEY_DEFAULT_DOMAIN, "zeropost.net").unwrap();
        kv.put_string(KEY_BLOCK_TRACKERS, "true").unwrap();
        kv.put_string(KEY_AMOLED_DARK, "true").unwrap();
        write_cached_aliases(&kv, &[make_alias("a1", "quiet@zeropost.net", true)]).unwrap();

        let mut store = AppStore::new();
        let snap = store.hydrate_from_store(&kv);
        assert!(snap.shell.authenticated);
        assert!(snap.is_web_session);
        assert_eq!(snap.shell.capability, SessionCapability::FullWeb);
        assert_eq!(snap.account_email, "ops@example.com");
        assert_eq!(snap.defaults.default_domain, "zeropost.net");
        assert!(snap.defaults.block_trackers);
        assert!(snap.theme.amoled_dark_enabled);
        assert_eq!(snap.aliases.len(), 1);
        assert_eq!(snap.alias_page.total, 1);
        assert_eq!(snap.overview.active_aliases, 1);
    }

    #[test]
    fn filter_chip_transition_signals_refetch_when_crossing_deleted_boundary() {
        let mut store = AppStore::new();
        let (snap1, refetch1) = store.select_filter_chip("pinned".into());
        assert!(!refetch1);
        assert!(snap1.filter.is_custom_filter_active);

        let (_, refetch2) = store.select_filter_chip("deleted".into());
        assert!(refetch2);

        let (snap3, refetch3) = store.reset_filter_options();
        assert!(refetch3);
        assert!(!snap3.filter.is_custom_filter_active);
    }

    #[test]
    fn theme_pref_updates_persist_through_kv_store() {
        let kv = TestKv::default();
        let mut store = AppStore::new();
        let snap = store.update_theme_pref(
            Some(&kv),
            Some(0),
            Some(true),
            Some(true),
            Some("emerald".into()),
            Some("amber".into()),
            Some("aliases".into()),
            Some("turkish_turquoise".into()),
            Some(false),
            Some(true),
        );
        assert_eq!(snap.theme.dark_mode_mode, 0);
        assert!(snap.theme.dynamic_color_enabled);
        assert_eq!(snap.theme.accent_palette_key, "emerald");
        assert_eq!(snap.theme.alias_note_color_key, "amber");
        assert_eq!(snap.theme.start_tab_key, "aliases");
        assert_eq!(snap.theme.app_icon_key, "turkish_turquoise");
        assert!(snap.theme.reduced_motion_enabled);
        assert_eq!(
            kv.get_string(KEY_ACCENT_PALETTE).unwrap().as_deref(),
            Some("emerald")
        );
        assert_eq!(
            kv.get_string(KEY_ALIAS_NOTE_COLOR).unwrap().as_deref(),
            Some("amber")
        );
        assert_eq!(
            kv.get_string(KEY_START_TAB).unwrap().as_deref(),
            Some("aliases")
        );
        assert_eq!(
            kv.get_string(KEY_APP_ICON).unwrap().as_deref(),
            Some("turkish_turquoise")
        );

        // Fresh hydrated store with start_tab_v1 = "aliases" boots straight to Route::Aliases
        // and preserves app_icon_v1.
        kv.put_string(KEY_BEARER_TOKEN, "cookie:boot").unwrap();
        let mut fresh = AppStore::new();
        let booted = fresh.hydrate_from_store(&kv);
        assert_eq!(booted.shell.route, Route::Aliases);
        assert_eq!(booted.theme.app_icon_key, "turkish_turquoise");

        // Unknown/legacy stored app_icon_v1 values safely normalize to the default nythe_crimson icon
        kv.put_string(KEY_APP_ICON, "legacy_vault_shield").unwrap();
        let mut fallback = AppStore::new();
        let hydrated_fallback = fallback.hydrate_from_store(&kv);
        assert_eq!(hydrated_fallback.theme.app_icon_key, "nythe_crimson");

        // Updating with an invalid icon key persists the normalized default rather than garbage
        let normalized = fallback.update_theme_pref(
            Some(&kv),
            None,
            None,
            None,
            None,
            None,
            None,
            Some("  INVALID_ICON  ".into()),
            None,
            None,
        );
        assert_eq!(normalized.theme.app_icon_key, "nythe_crimson");
        assert_eq!(
            kv.get_string(KEY_APP_ICON).unwrap().as_deref(),
            Some("nythe_crimson")
        );
    }

    #[test]
    fn logout_wipes_session_keys_and_preserves_theme() {
        let kv = TestKv::default();
        kv.put_string(KEY_BEARER_TOKEN, "cookie:abc").unwrap();
        kv.put_string(KEY_ACCESS_KEY, "mx_key").unwrap();
        kv.put_string(KEY_DARK_MODE, "0").unwrap();
        let mut store = AppStore::new();
        store.hydrate_from_store(&kv);
        let outcome = store.logout(&kv);
        assert!(outcome.ok);
        assert!(!outcome.snapshot.shell.authenticated);
        assert_eq!(outcome.snapshot.theme.dark_mode_mode, 0);
        assert!(kv.get_string(KEY_BEARER_TOKEN).unwrap().is_none());
        assert!(kv.get_string(KEY_ACCESS_KEY).unwrap().is_none());
    }

    #[test]
    fn csv_export_falls_back_to_local_cache_when_offline() {
        let kv = TestKv::default();
        let mut store = AppStore::new();
        store.set_aliases(vec![make_alias("a1", "quiet@mailx.net", true)]);
        let res = store.export_aliases_csv(&kv);
        assert!(res.ok);
        assert!(res.created_text.contains("quiet@mailx.net"));
    }

    #[test]
    fn access_key_lite_hydration_gates_web_only_sheets_and_routes() {
        let kv = TestKv::default();
        kv.put_string(KEY_BEARER_TOKEN, "mx_live_token_123")
            .unwrap();
        kv.put_string(KEY_ACCESS_KEY, "mx_live_token_123").unwrap();
        kv.put_string(KEY_DEFAULT_DOMAIN, "mailx.net").unwrap();

        let mut store = AppStore::new();
        let snap = store.hydrate_from_store(&kv);
        assert!(snap.shell.authenticated);
        assert!(!snap.is_web_session);
        assert_eq!(snap.shell.capability, SessionCapability::AccessKeyLite);

        let nav_state = store.navigate_to_route(Route::Recipients).unwrap();
        assert_eq!(nav_state.route, Route::Recipients);
        assert!(nav_state.is_current_route_restricted());

        let sheet_err = store.open_sheet_or_reason(Sheet::Account);
        assert!(sheet_err.is_err());
        assert!(sheet_err.unwrap_err().contains("Email or Passkey"));
    }

    #[test]
    fn web_session_navigation_tracks_back_stack_and_filter_navigation() {
        let kv = TestKv::default();
        kv.put_string(KEY_BEARER_TOKEN, "cookie:web_session")
            .unwrap();
        let mut store = AppStore::new();
        store.hydrate_from_store(&kv);

        let s1 = store.navigate_to_route(Route::Home).unwrap();
        assert_eq!(s1.route, Route::Home);
        assert!(s1.can_go_back());

        let s2 = store.navigate_to_route(Route::Settings).unwrap();
        assert_eq!(s2.route, Route::Settings);
        assert!(s2.can_go_back());

        let _ = store.navigate_to_route(Route::Home).unwrap();
        let (snap_filtered, refetch) = store.select_filter_chip("high_spam".into());
        assert!(!refetch);
        assert_eq!(snap_filtered.shell.route, Route::Home);
        assert_eq!(snap_filtered.filter.selected_chip, "high_spam");

        let back = store.dispatch_shell(AppEvent::Back).unwrap();
        assert_eq!(back.route, Route::Aliases);
    }

    #[test]
    fn search_query_and_sort_options_project_alias_page_deterministically() {
        let mut store = AppStore::new();
        let mut a1 = make_alias("a1", "alpha@mailx.net", true);
        a1.description = "Banking".into();
        a1.stats.forwards = 40;
        let mut a2 = make_alias("a2", "zeta@mailx.net", true);
        a2.description = "Shopping".into();
        a2.pinned = true;
        a2.stats.forwards = 2;
        let a3 = make_alias("a3", "paused@mailx.net", false);
        store.set_aliases(vec![a1, a2, a3]);

        let snap_q = store.update_search_query("bank".into());
        assert_eq!(snap_q.alias_page.rows.len(), 1);
        assert_eq!(snap_q.alias_page.rows[0].id, "a1");

        let _ = store.update_search_query(String::new());
        let (snap_sorted, refetch) =
            store.apply_filter_options("active".into(), "forwards".into(), true, false);
        assert!(!refetch);
        assert!(snap_sorted.filter.is_custom_filter_active);
        assert_eq!(snap_sorted.alias_page.rows.len(), 2);
        assert_eq!(snap_sorted.alias_page.rows[0].id, "a1");
        assert_eq!(snap_sorted.alias_page.rows[1].id, "a2");
    }

    #[test]
    fn input_validations_reject_empty_credentials_and_reset_email_offline() {
        let kv = TestKv::default();
        let mut store = AppStore::new();

        let missing_url_login = store.login_with_password(&kv, "  ", "u@example.com", "pw", "");
        assert!(!missing_url_login.ok);
        assert!(missing_url_login.error.unwrap().contains("Server URL"));

        let missing_url_key = store.login_with_access_key(&kv, "", "valid_access_key_1234567890");
        assert!(!missing_url_key.ok);
        assert!(missing_url_key.error.unwrap().contains("Server URL"));

        let missing_url_passkey = store.passkey_login_begin("", "u@example.com");
        assert!(!missing_url_passkey.ok);
        assert!(missing_url_passkey.error.unwrap().contains("Server URL"));

        let empty_login = store.login_with_password(&kv, "https://api.mailx.net", " ", "", "");
        assert!(!empty_login.ok);
        assert!(empty_login.error.is_some());

        let empty_key = store.login_with_access_key(&kv, "https://api.mailx.net", "   ");
        assert!(!empty_key.ok);

        let empty_reset = store.initiate_password_reset("https://api.mailx.net", "  ");
        assert!(!empty_reset.ok);
        assert!(empty_reset.error.unwrap().contains("email"));
    }

    #[test]
    fn hydrate_tolerates_corrupted_cached_json_without_panicking() {
        let kv = TestKv::default();
        kv.put_string(KEY_BEARER_TOKEN, "cookie:valid").unwrap();
        kv.put_string(KEY_CACHED_ALIASES, "not valid json").unwrap();
        kv.put_string(KEY_AVAILABLE_DOMAINS, "broken").unwrap();
        kv.put_string(KEY_DARK_MODE, "not_an_int").unwrap();

        let mut store = AppStore::new();
        let snap = store.hydrate_from_store(&kv);
        assert!(snap.shell.authenticated);
        assert!(snap.aliases.is_empty());
        assert_eq!(snap.defaults.default_domain, "mailx.net");
    }
}
