//! Typed UniFFI record and error mirrors for the Rust-owned application store,
//! backup codec, presenters, and headless OS workflows.

use crate::uniffi_api::{AliasPage, AppState, DailyTelemetryPoint, OverviewSnapshot};
use nythe_domain::entities;
use nythe_domain::models;
use nythe_runtime::{presenters, store, workflows};
use nythe_security::backup_codec;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
pub enum BackupCodecException {
    PasswordTooShort,
    InvalidFormat { detail: String },
    AuthenticationFailed,
    CryptoFailure { detail: String },
}

impl fmt::Display for BackupCodecException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PasswordTooShort => {
                f.write_str("Backup password must contain at least 10 characters")
            }
            Self::InvalidFormat { detail } => f.write_str(detail),
            Self::AuthenticationFailed => {
                f.write_str("Backup authentication failed (incorrect password or tampered data)")
            }
            Self::CryptoFailure { detail } => write!(f, "Backup crypto failure: {detail}"),
        }
    }
}

impl std::error::Error for BackupCodecException {}

impl From<backup_codec::BackupCodecError> for BackupCodecException {
    fn from(err: backup_codec::BackupCodecError) -> Self {
        match err {
            backup_codec::BackupCodecError::PasswordTooShort => Self::PasswordTooShort,
            backup_codec::BackupCodecError::InvalidFormat(detail) => Self::InvalidFormat { detail },
            backup_codec::BackupCodecError::AuthenticationFailed => Self::AuthenticationFailed,
            backup_codec::BackupCodecError::CryptoFailure(detail) => Self::CryptoFailure { detail },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BackupPrefValueRecord {
    Text { value: String },
    Bool { value: bool },
    Int { value: i32 },
}

impl From<backup_codec::BackupPrefValue> for BackupPrefValueRecord {
    fn from(v: backup_codec::BackupPrefValue) -> Self {
        match v {
            backup_codec::BackupPrefValue::Text(value) => Self::Text { value },
            backup_codec::BackupPrefValue::Bool(value) => Self::Bool { value },
            backup_codec::BackupPrefValue::Int(value) => Self::Int { value },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BackupPrefEntryRecord {
    pub key: String,
    pub value: BackupPrefValueRecord,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BackupRestorePlanRecord {
    pub entries: Vec<BackupPrefEntryRecord>,
    pub restored_session: bool,
    pub watched_count: u32,
}

impl From<backup_codec::BackupRestorePlan> for BackupRestorePlanRecord {
    fn from(plan: backup_codec::BackupRestorePlan) -> Self {
        Self {
            entries: plan
                .entries
                .into_iter()
                .map(|e| BackupPrefEntryRecord {
                    key: e.key,
                    value: e.value.into(),
                })
                .collect(),
            restored_session: plan.restored_session,
            watched_count: plan.watched_count,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasDetailRecord {
    pub id: String,
    pub name: String,
    pub local_part: String,
    pub domain_part: String,
    pub description: String,
    pub recipients: String,
    pub from_name: String,
    pub enabled: bool,
    pub pinned: bool,
    pub wildcard: bool,
    pub origin: i32,
    pub paused_until: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: String,
    pub forwards: i32,
    pub blocks: i32,
    pub replies: i32,
    pub sends: i32,
    pub is_custom_domain: bool,
    pub is_domain_verified: Option<bool>,
    pub is_domain_enabled: bool,
}

impl From<models::Alias> for AliasDetailRecord {
    fn from(a: models::Alias) -> Self {
        let deleted_at = match &a.deleted_at {
            Some(serde_json::Value::String(s))
                if !s.trim().is_empty() && !s.trim().eq_ignore_ascii_case("null") =>
            {
                s.clone()
            }
            _ => String::new(),
        };
        let (local_part, domain_part) = match a.name.split_once('@') {
            Some((local, domain)) => (local.to_string(), domain.to_string()),
            None => (a.name.clone(), "mailx.net".to_string()),
        };
        Self {
            id: a.id,
            name: a.name,
            local_part,
            domain_part,
            description: a.description,
            recipients: a.recipients,
            from_name: a.from_name,
            enabled: a.enabled,
            pinned: a.pinned,
            wildcard: a.wildcard,
            origin: a.origin,
            paused_until: a.paused_until.unwrap_or_default(),
            created_at: a.created_at.unwrap_or_default(),
            updated_at: a.updated_at.unwrap_or_default(),
            deleted_at,
            forwards: a.stats.forwards.clamp(0, i32::MAX as i64) as i32,
            blocks: a.stats.blocks.clamp(0, i32::MAX as i64) as i32,
            replies: a.stats.replies.clamp(0, i32::MAX as i64) as i32,
            sends: a.stats.sends.clamp(0, i32::MAX as i64) as i32,
            is_custom_domain: a.is_custom_domain,
            is_domain_verified: a.is_domain_verified,
            is_domain_enabled: a.is_domain_enabled,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RecipientRecord {
    pub id: String,
    pub created_at: String,
    pub email: String,
    pub is_active: bool,
    pub pgp_key: String,
    pub pgp_enabled: bool,
    pub pgp_inline: bool,
    pub has_pgp_key: bool,
}

impl From<entities::Recipient> for RecipientRecord {
    fn from(r: entities::Recipient) -> Self {
        let has_pgp_key = r.has_pgp_key();
        Self {
            id: r.id,
            created_at: r.created_at,
            email: r.email,
            is_active: r.is_active,
            pgp_key: r.pgp_key,
            pgp_enabled: r.pgp_enabled,
            pgp_inline: r.pgp_inline,
            has_pgp_key,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CustomDomainRecord {
    pub id: String,
    pub created_at: String,
    pub name: String,
    pub description: String,
    pub recipient: String,
    pub from_name: String,
    pub enabled: bool,
    pub catch_all: bool,
    pub create_alias: bool,
    pub owner_verified_at: String,
    pub mx_verified_at: String,
    pub send_verified_at: String,
    pub is_owner_verified: bool,
    pub is_mx_verified: bool,
    pub is_send_verified: bool,
    pub is_fully_verified: bool,
}

impl From<models::CustomDomain> for CustomDomainRecord {
    fn from(d: models::CustomDomain) -> Self {
        let owner = d.owner_verified_at.unwrap_or_default();
        let mx = d.mx_verified_at.unwrap_or_default();
        let send = d.send_verified_at.unwrap_or_default();
        let is_owner = !owner.trim().is_empty() && !owner.eq_ignore_ascii_case("null");
        let is_mx = !mx.trim().is_empty() && !mx.eq_ignore_ascii_case("null");
        let is_send = !send.trim().is_empty() && !send.eq_ignore_ascii_case("null");
        Self {
            id: d.id,
            created_at: d.created_at.unwrap_or_default(),
            name: d.name,
            description: d.description,
            recipient: d.recipient,
            from_name: d.from_name,
            enabled: d.enabled,
            catch_all: d.catch_all,
            create_alias: d.create_alias,
            owner_verified_at: owner,
            mx_verified_at: mx,
            send_verified_at: send,
            is_owner_verified: is_owner,
            is_mx_verified: is_mx,
            is_send_verified: is_send,
            is_fully_verified: is_owner && is_mx && is_send,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DnsConfigRecord {
    pub verify: String,
    pub domain: String,
    pub dkim_selectors: Vec<String>,
    pub mx_hosts: Vec<String>,
}

impl From<entities::DnsConfig> for DnsConfigRecord {
    fn from(c: entities::DnsConfig) -> Self {
        Self {
            verify: c.verify,
            domain: c.domain,
            dkim_selectors: c.dkim_selectors,
            mx_hosts: c.mx_hosts,
        }
    }
}

impl From<DnsConfigRecord> for entities::DnsConfig {
    fn from(c: DnsConfigRecord) -> Self {
        Self {
            verify: c.verify,
            domain: c.domain,
            dkim_selectors: c.dkim_selectors,
            mx_hosts: c.mx_hosts,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DnsCheckRecord {
    pub name: String,
    pub passed: bool,
    pub error: String,
}

impl From<entities::DnsCheckResult> for DnsCheckRecord {
    fn from(c: entities::DnsCheckResult) -> Self {
        Self {
            name: c.name,
            passed: c.passed,
            error: c.error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DomainDnsCheckGroupRecord {
    pub domain_id: String,
    pub checks: Vec<DnsCheckRecord>,
}

impl From<store::DomainDnsCheckGroup> for DomainDnsCheckGroupRecord {
    fn from(g: store::DomainDnsCheckGroup) -> Self {
        Self {
            domain_id: g.domain_id,
            checks: g.checks.into_iter().map(DnsCheckRecord::from).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct WildcardDomainInfoRecord {
    pub count: i32,
    pub limit: i32,
    pub delimiters_used: Vec<String>,
    pub is_at_limit: bool,
}

impl From<entities::WildcardDomainInfo> for WildcardDomainInfoRecord {
    fn from(w: entities::WildcardDomainInfo) -> Self {
        let is_at_limit = w.is_at_limit();
        Self {
            count: w.count,
            limit: w.limit,
            delimiters_used: w.delimiters_used,
            is_at_limit,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BlocklistRecord {
    pub id: String,
    pub created_at: String,
    pub item_type: String,
    pub value: String,
    pub blocked: i32,
}

impl From<entities::BlocklistItem> for BlocklistRecord {
    fn from(b: entities::BlocklistItem) -> Self {
        Self {
            id: b.id,
            created_at: b.created_at,
            item_type: b.item_type,
            value: b.value,
            blocked: b.blocked,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleConditionRecord {
    pub condition_type: String,
    pub match_type: String,
    pub values: Vec<String>,
}

impl From<entities::RuleCondition> for RuleConditionRecord {
    fn from(c: entities::RuleCondition) -> Self {
        Self {
            condition_type: c.condition_type,
            match_type: c.match_type,
            values: c.values,
        }
    }
}

impl From<RuleConditionRecord> for entities::RuleCondition {
    fn from(c: RuleConditionRecord) -> Self {
        Self {
            condition_type: c.condition_type,
            match_type: c.match_type,
            values: c.values,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleActionRecord {
    pub action_type: String,
    pub value: String,
}

impl From<entities::RuleAction> for RuleActionRecord {
    fn from(a: entities::RuleAction) -> Self {
        Self {
            action_type: a.action_type,
            value: a.value,
        }
    }
}

impl From<RuleActionRecord> for entities::RuleAction {
    fn from(a: RuleActionRecord) -> Self {
        Self {
            action_type: a.action_type,
            value: a.value,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleRecord {
    pub id: String,
    pub created_at: String,
    pub name: String,
    pub order: i32,
    pub operator: String,
    pub conditions: Vec<RuleConditionRecord>,
    pub actions: Vec<RuleActionRecord>,
    pub forwards: bool,
    pub replies: bool,
    pub sends: bool,
    pub active: bool,
    pub applied: i32,
    pub last_applied_at: String,
    pub invalid_recipients: bool,
}

impl From<entities::Rule> for RuleRecord {
    fn from(r: entities::Rule) -> Self {
        Self {
            id: r.id,
            created_at: r.created_at,
            name: r.name,
            order: r.order,
            operator: r.operator,
            conditions: r
                .conditions
                .into_iter()
                .map(RuleConditionRecord::from)
                .collect(),
            actions: r.actions.into_iter().map(RuleActionRecord::from).collect(),
            forwards: r.forwards,
            replies: r.replies,
            sends: r.sends,
            active: r.active,
            applied: r.applied,
            last_applied_at: r.last_applied_at,
            invalid_recipients: r.invalid_recipients,
        }
    }
}

impl From<RuleRecord> for entities::Rule {
    fn from(r: RuleRecord) -> Self {
        Self {
            id: r.id,
            created_at: r.created_at,
            name: r.name,
            order: r.order,
            operator: r.operator,
            conditions: r
                .conditions
                .into_iter()
                .map(entities::RuleCondition::from)
                .collect(),
            actions: r
                .actions
                .into_iter()
                .map(entities::RuleAction::from)
                .collect(),
            forwards: r.forwards,
            replies: r.replies,
            sends: r.sends,
            active: r.active,
            applied: r.applied,
            last_applied_at: r.last_applied_at,
            invalid_recipients: r.invalid_recipients,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DiagnosticLogRecord {
    pub id: String,
    pub created_at: String,
    pub attempted_at: String,
    pub log_type: String,
    pub from: String,
    pub destination: String,
    pub message: String,
    pub status: String,
    pub remote_mta: String,
}

impl From<entities::DiagnosticLog> for DiagnosticLogRecord {
    fn from(l: entities::DiagnosticLog) -> Self {
        Self {
            id: l.id,
            created_at: l.created_at,
            attempted_at: l.attempted_at,
            log_type: l.log_type,
            from: l.from,
            destination: l.destination,
            message: l.message,
            status: l.status,
            remote_mta: l.remote_mta,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AccessKeyRecord {
    pub id: String,
    pub created_at: String,
    pub expires_at: String,
    pub name: String,
}

impl From<entities::AccessKey> for AccessKeyRecord {
    fn from(k: entities::AccessKey) -> Self {
        Self {
            id: k.id,
            created_at: k.created_at,
            expires_at: k.expires_at,
            name: k.name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PasskeyRecord {
    pub id: String,
    pub created_at: String,
}

impl From<entities::PasskeyCredential> for PasskeyRecord {
    fn from(p: entities::PasskeyCredential) -> Self {
        Self {
            id: p.id,
            created_at: p.created_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AnnouncementRecord {
    pub title: String,
    pub body: String,
    pub link: String,
}

impl From<entities::Announcement> for AnnouncementRecord {
    fn from(a: entities::Announcement) -> Self {
        Self {
            title: a.title,
            body: a.body,
            link: a.link,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct UserAccountRecord {
    pub id: String,
    pub created_at: String,
    pub email: String,
    pub is_active: bool,
    pub totp_enabled: bool,
    pub has_password: bool,
    pub sub_status: String,
    pub sub_active_until: String,
    pub sub_tier: String,
    pub totp_setup_secret: String,
    pub totp_setup_uri: String,
    pub totp_backup_codes: String,
    pub newly_created_access_key_token: String,
    pub delete_account_otp: String,
}

impl From<entities::UserAccount> for UserAccountRecord {
    fn from(u: entities::UserAccount) -> Self {
        Self {
            id: u.id,
            created_at: u.created_at,
            email: u.email,
            is_active: u.is_active,
            totp_enabled: u.totp_enabled,
            has_password: u.has_password,
            sub_status: u.sub_status,
            sub_active_until: u.sub_active_until,
            sub_tier: u.sub_tier,
            totp_setup_secret: u.totp_setup_secret,
            totp_setup_uri: u.totp_setup_uri,
            totp_backup_codes: u.totp_backup_codes,
            newly_created_access_key_token: u.newly_created_access_key_token,
            delete_account_otp: u.delete_account_otp,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AccountDefaultsRecord {
    pub default_domain: String,
    pub default_recipient: String,
    pub default_format: String,
    pub default_from_name: String,
    pub available_domains: Vec<String>,
    pub available_recipients: Vec<String>,
    pub block_trackers: bool,
    pub remove_header: bool,
    pub log_issues: bool,
    pub unsubscribe_behaviour: i32,
}

impl From<entities::AccountDefaults> for AccountDefaultsRecord {
    fn from(d: entities::AccountDefaults) -> Self {
        Self {
            default_domain: d.default_domain,
            default_recipient: d.default_recipient,
            default_format: d.default_format,
            default_from_name: d.default_from_name,
            available_domains: d.available_domains,
            available_recipients: d.available_recipients,
            block_trackers: d.block_trackers,
            remove_header: d.remove_header,
            log_issues: d.log_issues,
            unsubscribe_behaviour: d.unsubscribe_behaviour,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ThemePreferencesRecord {
    pub dark_mode_mode: i32,
    pub dynamic_color_enabled: bool,
    pub amoled_dark_enabled: bool,
    pub accent_palette_key: String,
    pub alias_note_color_key: String,
    pub start_tab_key: String,
    pub app_icon_key: String,
    pub expressive_motion_enabled: bool,
    pub reduced_motion_enabled: bool,
}

impl From<entities::ThemePreferences> for ThemePreferencesRecord {
    fn from(t: entities::ThemePreferences) -> Self {
        Self {
            dark_mode_mode: t.dark_mode_mode,
            dynamic_color_enabled: t.dynamic_color_enabled,
            amoled_dark_enabled: t.amoled_dark_enabled,
            accent_palette_key: t.accent_palette_key,
            alias_note_color_key: t.alias_note_color_key,
            start_tab_key: t.start_tab_key,
            app_icon_key: t.app_icon_key,
            expressive_motion_enabled: t.expressive_motion_enabled,
            reduced_motion_enabled: t.reduced_motion_enabled,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AppIconRecord {
    pub key: String,
    pub label: String,
    pub subtitle: String,
    pub bg_argb: u32,
    pub envelope_argb: u32,
    pub left_accent_argb: u32,
    pub slash_argb: u32,
}

impl From<entities::AppIconSpec> for AppIconRecord {
    fn from(s: entities::AppIconSpec) -> Self {
        Self {
            key: s.key,
            label: s.label,
            subtitle: s.subtitle,
            bg_argb: s.bg_argb,
            envelope_argb: s.envelope_argb,
            left_accent_argb: s.left_accent_argb,
            slash_argb: s.slash_argb,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasNoteColorRecord {
    pub key: String,
    pub label: String,
    pub dark_argb: u32,
    pub light_argb: u32,
}

impl From<entities::AliasNoteColorSpec> for AliasNoteColorRecord {
    fn from(s: entities::AliasNoteColorSpec) -> Self {
        Self {
            key: s.key,
            label: s.label,
            dark_argb: s.dark_argb,
            light_argb: s.light_argb,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FilterSnapshotRecord {
    pub search_query: String,
    pub selected_chip: String,
    pub sort_field: String,
    pub sort_descending: bool,
    pub pinned_first: bool,
    pub is_custom_filter_active: bool,
}

impl From<store::FilterSnapshot> for FilterSnapshotRecord {
    fn from(f: store::FilterSnapshot) -> Self {
        Self {
            search_query: f.search_query,
            selected_chip: f.selected_chip,
            sort_field: f.sort_field,
            sort_descending: f.sort_descending,
            pinned_first: f.pinned_first,
            is_custom_filter_active: f.is_custom_filter_active,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct UserStatsRecord {
    pub forwards: i64,
    pub blocks: i64,
    pub replies: i64,
    pub sends: i64,
    pub aliases: i64,
    pub active_aliases: i64,
    pub inactive_aliases: i64,
    pub pinned_aliases: i64,
    pub wildcard_aliases: i64,
    pub deleted_aliases: i64,
    pub daily_points: Vec<DailyTelemetryPoint>,
}

impl From<models::TelemetrySummary> for UserStatsRecord {
    fn from(t: models::TelemetrySummary) -> Self {
        Self {
            forwards: t.forwards,
            blocks: t.blocks,
            replies: t.replies,
            sends: t.sends,
            aliases: i64::try_from(t.aliases).unwrap_or(i64::MAX),
            active_aliases: i64::try_from(t.active_aliases).unwrap_or(i64::MAX),
            inactive_aliases: i64::try_from(t.inactive_aliases).unwrap_or(i64::MAX),
            pinned_aliases: i64::try_from(t.pinned_aliases).unwrap_or(i64::MAX),
            wildcard_aliases: i64::try_from(t.wildcard_aliases).unwrap_or(i64::MAX),
            deleted_aliases: i64::try_from(t.deleted_aliases).unwrap_or(i64::MAX),
            daily_points: t
                .daily_points
                .into_iter()
                .map(DailyTelemetryPoint::from)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SecurityPostureCheckRecord {
    pub key: String,
    pub label: String,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SecurityPostureRecord {
    pub score_pct: u8,
    pub passed_count: u32,
    pub total_count: u32,
    pub headline: String,
    pub checks: Vec<SecurityPostureCheckRecord>,
}

impl From<presenters::SecurityPostureView> for SecurityPostureRecord {
    fn from(p: presenters::SecurityPostureView) -> Self {
        Self {
            score_pct: p.score_pct,
            passed_count: p.passed_count,
            total_count: p.total_count,
            headline: p.headline,
            checks: p
                .checks
                .into_iter()
                .map(|c| SecurityPostureCheckRecord {
                    key: c.key,
                    label: c.label,
                    passed: c.passed,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AppSnapshotRecord {
    pub shell: AppState,
    pub base_url: String,
    pub account_email: String,
    pub is_web_session: bool,
    pub defaults: AccountDefaultsRecord,
    pub theme: ThemePreferencesRecord,
    pub block_screenshots_enabled: bool,
    pub alias_search_enabled: bool,
    pub can_step_up_with_passkey: bool,
    pub filter: FilterSnapshotRecord,
    pub aliases: Vec<AliasDetailRecord>,
    pub alias_page: AliasPage,
    pub overview: OverviewSnapshot,
    pub security_posture: SecurityPostureRecord,
    pub recipients: Vec<RecipientRecord>,
    pub custom_domains: Vec<CustomDomainRecord>,
    pub dns_config: DnsConfigRecord,
    pub dns_checks: Vec<DomainDnsCheckGroupRecord>,
    pub wildcard_info: WildcardDomainInfoRecord,
    pub blocklist: Vec<BlocklistRecord>,
    pub rules: Vec<RuleRecord>,
    pub user_stats: UserStatsRecord,
    pub diagnostic_logs: Vec<DiagnosticLogRecord>,
    pub server_health_status: String,
    pub access_keys: Vec<AccessKeyRecord>,
    pub passkeys: Vec<PasskeyRecord>,
    pub user_account: UserAccountRecord,
    pub announcements: Vec<AnnouncementRecord>,
    pub revision: u64,
}

impl From<store::AppSnapshot> for AppSnapshotRecord {
    fn from(s: store::AppSnapshot) -> Self {
        Self {
            shell: s.shell.into(),
            base_url: s.base_url,
            account_email: s.account_email,
            is_web_session: s.is_web_session,
            defaults: s.defaults.into(),
            theme: s.theme.into(),
            block_screenshots_enabled: s.block_screenshots_enabled,
            alias_search_enabled: s.alias_search_enabled,
            can_step_up_with_passkey: s.can_step_up_with_passkey,
            filter: s.filter.into(),
            aliases: s.aliases.into_iter().map(AliasDetailRecord::from).collect(),
            alias_page: s.alias_page.into(),
            overview: s.overview.into(),
            security_posture: s.security_posture.into(),
            recipients: s
                .recipients
                .into_iter()
                .map(RecipientRecord::from)
                .collect(),
            custom_domains: s
                .custom_domains
                .into_iter()
                .map(CustomDomainRecord::from)
                .collect(),
            dns_config: s.dns_config.into(),
            dns_checks: s
                .dns_checks
                .into_iter()
                .map(DomainDnsCheckGroupRecord::from)
                .collect(),
            wildcard_info: s.wildcard_info.into(),
            blocklist: s.blocklist.into_iter().map(BlocklistRecord::from).collect(),
            rules: s.rules.into_iter().map(RuleRecord::from).collect(),
            user_stats: s.user_stats.into(),
            diagnostic_logs: s
                .diagnostic_logs
                .into_iter()
                .map(DiagnosticLogRecord::from)
                .collect(),
            server_health_status: s.server_health_status,
            access_keys: s
                .access_keys
                .into_iter()
                .map(AccessKeyRecord::from)
                .collect(),
            passkeys: s.passkeys.into_iter().map(PasskeyRecord::from).collect(),
            user_account: s.user_account.into(),
            announcements: s
                .announcements
                .into_iter()
                .map(AnnouncementRecord::from)
                .collect(),
            revision: s.revision,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ActionOutcomeRecord {
    pub ok: bool,
    pub toast: Option<String>,
    pub error: Option<String>,
    pub error_code: Option<i64>,
    pub requires_step_up: bool,
    pub requires_totp: bool,
    pub created_text: String,
    pub snapshot: AppSnapshotRecord,
}

impl From<store::ActionOutcome> for ActionOutcomeRecord {
    fn from(o: store::ActionOutcome) -> Self {
        Self {
            ok: o.ok,
            toast: o.toast,
            error: o.error,
            error_code: o.error_code,
            requires_step_up: o.requires_step_up,
            requires_totp: o.requires_totp,
            created_text: o.created_text,
            snapshot: o.snapshot.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PasskeyBeginRecord {
    pub ok: bool,
    pub options_json: String,
    pub ceremony_cookie: String,
    pub discoverable: bool,
    pub error: Option<String>,
}

impl From<store::PasskeyBeginOutcome> for PasskeyBeginRecord {
    fn from(p: store::PasskeyBeginOutcome) -> Self {
        Self {
            ok: p.ok,
            options_json: p.options_json,
            ceremony_cookie: p.ceremony_cookie,
            discoverable: p.discoverable,
            error: p.error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FilterUpdateRecord {
    pub snapshot: AppSnapshotRecord,
    pub needs_server_refetch: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CatalogItemRecord {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct UnsubscribeOptionRecord {
    pub code: i32,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleCatalogRecord {
    pub condition_types: Vec<CatalogItemRecord>,
    pub boolean_condition_types: Vec<String>,
    pub match_types: Vec<CatalogItemRecord>,
    pub action_types: Vec<CatalogItemRecord>,
    pub text_value_actions: Vec<String>,
    pub unsubscribe_behaviours: Vec<UnsubscribeOptionRecord>,
}

impl From<presenters::RuleCatalogView> for RuleCatalogRecord {
    fn from(c: presenters::RuleCatalogView) -> Self {
        Self {
            condition_types: c
                .condition_types
                .into_iter()
                .map(|x| CatalogItemRecord {
                    key: x.key,
                    label: x.label,
                })
                .collect(),
            boolean_condition_types: c.boolean_condition_types,
            match_types: c
                .match_types
                .into_iter()
                .map(|x| CatalogItemRecord {
                    key: x.key,
                    label: x.label,
                })
                .collect(),
            action_types: c
                .action_types
                .into_iter()
                .map(|x| CatalogItemRecord {
                    key: x.key,
                    label: x.label,
                })
                .collect(),
            text_value_actions: c.text_value_actions,
            unsubscribe_behaviours: c
                .unsubscribe_behaviours
                .into_iter()
                .map(|x| UnsubscribeOptionRecord {
                    code: x.code,
                    label: x.label,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhoneticPairRecord {
    pub symbol: String,
    pub word: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DnsRecordCardRecord {
    pub record_type: String,
    pub host: String,
    pub value: String,
    pub priority_label: String,
    pub purpose: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DnsSetupCardListRecord {
    pub domain: String,
    pub is_valid_hostname: bool,
    pub validation_error: Option<String>,
    pub records: Vec<DnsRecordCardRecord>,
}

impl From<presenters::DnsSetupCardListView> for DnsSetupCardListRecord {
    fn from(v: presenters::DnsSetupCardListView) -> Self {
        Self {
            domain: v.domain,
            is_valid_hostname: v.is_valid_hostname,
            validation_error: v.validation_error,
            records: v
                .records
                .into_iter()
                .map(|r| DnsRecordCardRecord {
                    record_type: r.record_type,
                    host: r.host,
                    value: r.value,
                    priority_label: r.priority_label,
                    purpose: r.purpose,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PgpInspectionRecord {
    pub ok: bool,
    pub valid_armor: bool,
    pub crc24_verified: bool,
    pub primary_algorithm_name: String,
    pub key_type_hint: String,
    pub creation_timestamp_unix: u32,
    pub user_ids: Vec<String>,
    pub subkey_count: u32,
    pub signature_count: u32,
    pub packet_count: u32,
    pub error: Option<String>,
}

impl From<presenters::PgpInspectionView> for PgpInspectionRecord {
    fn from(p: presenters::PgpInspectionView) -> Self {
        Self {
            ok: p.ok,
            valid_armor: p.valid_armor,
            crc24_verified: p.crc24_verified,
            primary_algorithm_name: p.primary_algorithm_name,
            key_type_hint: p.key_type_hint,
            creation_timestamp_unix: p.creation_timestamp_unix,
            user_ids: p.user_ids,
            subkey_count: p.subkey_count,
            signature_count: p.signature_count,
            packet_count: p.packet_count,
            error: p.error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MtaBounceRecord {
    pub smtp_code: String,
    pub enhanced_status: String,
    pub classification: String,
    pub is_permanent_failure: bool,
    pub root_cause_summary: String,
    pub recommended_action: String,
}

impl From<presenters::MtaBounceView> for MtaBounceRecord {
    fn from(b: presenters::MtaBounceView) -> Self {
        Self {
            smtp_code: b.smtp_code,
            enhanced_status: b.enhanced_status,
            classification: b.classification,
            is_permanent_failure: b.is_permanent_failure,
            root_cause_summary: b.root_cause_summary,
            recommended_action: b.recommended_action,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleSimulationInputRecord {
    pub sender_email: String,
    pub sender_name: String,
    pub subject: String,
    pub alias_email: String,
    pub alias_description: String,
    pub is_mailing_list: bool,
    pub has_attachments: bool,
    pub alias_is_wildcard: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleSimulationRecord {
    pub matched: bool,
    pub matched_conditions: u32,
    pub total_conditions: u32,
    pub should_block: bool,
    pub should_deactivate_alias: bool,
    pub should_remove_attachments: bool,
    pub should_disable_encryption: bool,
    pub banner_override: Option<bool>,
    pub subject_replacement: Option<String>,
    pub display_name_override: Option<String>,
    pub forward_to_override: Vec<String>,
    pub stop_processing: bool,
    pub effect_summaries: Vec<String>,
}

impl From<presenters::RuleSimulationView> for RuleSimulationRecord {
    fn from(v: presenters::RuleSimulationView) -> Self {
        Self {
            matched: v.matched,
            matched_conditions: v.matched_conditions,
            total_conditions: v.total_conditions,
            should_block: v.should_block,
            should_deactivate_alias: v.should_deactivate_alias,
            should_remove_attachments: v.should_remove_attachments,
            should_disable_encryption: v.should_disable_encryption,
            banner_override: v.banner_override,
            subject_replacement: v.subject_replacement,
            display_name_override: v.display_name_override,
            forward_to_override: v.forward_to_override,
            stop_processing: v.stop_processing,
            effect_summaries: v.effect_summaries,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TotpLivePreviewRecord {
    pub valid: bool,
    pub code: String,
    pub remaining_secs: u32,
    pub error: Option<String>,
}

impl From<presenters::TotpLivePreview> for TotpLivePreviewRecord {
    fn from(t: presenters::TotpLivePreview) -> Self {
        Self {
            valid: t.valid,
            code: t.code,
            remaining_secs: t.remaining_secs,
            error: t.error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QrMatrixRecord {
    pub ok: bool,
    pub width: u32,
    pub rows: Vec<String>,
    pub error: Option<String>,
}

impl From<presenters::QrMatrixView> for QrMatrixRecord {
    fn from(q: presenters::QrMatrixView) -> Self {
        Self {
            ok: q.ok,
            width: q.width,
            rows: q.rows,
            error: q.error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ComputedAddressRecord {
    pub ok: bool,
    pub address: String,
    pub error: Option<String>,
}

impl From<presenters::ComputedAddressView> for ComputedAddressRecord {
    fn from(a: presenters::ComputedAddressView) -> Self {
        Self {
            ok: a.ok,
            address: a.address,
            error: a.error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct VaultLockStateRecord {
    pub biometric_enabled: bool,
    pub session_configured: bool,
    pub requires_lock: bool,
    pub block_screenshots_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RecipientPickerStateRecord {
    pub verified_emails: Vec<String>,
    pub pending_recipients: Vec<RecipientRecord>,
    pub email_already_exists: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QuickWidgetStateRecord {
    pub configured: bool,
    pub title: String,
    pub subtitle: String,
    pub last_alias: String,
    pub default_domain: String,
}

impl From<workflows::QuickWidgetState> for QuickWidgetStateRecord {
    fn from(w: workflows::QuickWidgetState) -> Self {
        Self {
            configured: w.configured,
            title: w.title,
            subtitle: w.subtitle,
            last_alias: w.last_alias,
            default_domain: w.default_domain,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QuickTileStateRecord {
    pub configured: bool,
    pub default_domain: String,
}

impl From<workflows::QuickTileState> for QuickTileStateRecord {
    fn from(t: workflows::QuickTileState) -> Self {
        Self {
            configured: t.configured,
            default_domain: t.default_domain,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PrivacyStatsWidgetRecord {
    pub configured: bool,
    pub domain_label: String,
    pub summary_label: String,
    pub total_aliases: u32,
    pub active_aliases: u32,
    pub forwards: i64,
    pub blocks: i64,
    pub replies: i64,
    pub sends: i64,
}

impl From<workflows::PrivacyStatsWidgetState> for PrivacyStatsWidgetRecord {
    fn from(p: workflows::PrivacyStatsWidgetState) -> Self {
        Self {
            configured: p.configured,
            domain_label: p.domain_label,
            summary_label: p.summary_label,
            total_aliases: p.total_aliases,
            active_aliases: p.active_aliases,
            forwards: p.forwards,
            blocks: p.blocks,
            replies: p.replies,
            sends: p.sends,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PinnedWidgetRowRecord {
    pub name: String,
    pub meta: String,
    pub pinned: bool,
}

impl From<workflows::PinnedWidgetRow> for PinnedWidgetRowRecord {
    fn from(r: workflows::PinnedWidgetRow) -> Self {
        Self {
            name: r.name,
            meta: r.meta,
            pinned: r.pinned,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ReverseAliasBootstrapRecord {
    pub dark_mode_mode: i32,
    pub dynamic_color_enabled: bool,
    pub amoled_dark_enabled: bool,
    pub accent_palette_key: String,
    pub default_domain: String,
    pub default_alias: String,
    pub available_aliases: Vec<String>,
}

impl From<workflows::ReverseAliasBootstrap> for ReverseAliasBootstrapRecord {
    fn from(b: workflows::ReverseAliasBootstrap) -> Self {
        Self {
            dark_mode_mode: b.dark_mode_mode,
            dynamic_color_enabled: b.dynamic_color_enabled,
            amoled_dark_enabled: b.amoled_dark_enabled,
            accent_palette_key: b.accent_palette_key,
            default_domain: b.default_domain,
            default_alias: b.default_alias,
            available_aliases: b.available_aliases,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QuickAliasWorkflowRecord {
    pub ok: bool,
    pub configured: bool,
    pub alias_name: String,
    pub alias_id: String,
    pub message: String,
    pub error: Option<String>,
}

impl From<workflows::QuickAliasWorkflowOutcome> for QuickAliasWorkflowRecord {
    fn from(o: workflows::QuickAliasWorkflowOutcome) -> Self {
        Self {
            ok: o.ok,
            configured: o.configured,
            alias_name: o.alias_name,
            alias_id: o.alias_id,
            message: o.message,
            error: o.error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct WidgetRefreshRecord {
    pub ok: bool,
    pub configured: bool,
    pub message: String,
}

impl From<workflows::WidgetRefreshOutcome> for WidgetRefreshRecord {
    fn from(o: workflows::WidgetRefreshOutcome) -> Self {
        Self {
            ok: o.ok,
            configured: o.configured,
            message: o.message,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AliasWatchPollStatusRecord {
    Success,
    Retry,
    AuthFailed,
}

impl From<workflows::AliasWatchPollStatus> for AliasWatchPollStatusRecord {
    fn from(s: workflows::AliasWatchPollStatus) -> Self {
        match s {
            workflows::AliasWatchPollStatus::Success => Self::Success,
            workflows::AliasWatchPollStatus::Retry => Self::Retry,
            workflows::AliasWatchPollStatus::AuthFailed => Self::AuthFailed,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasWatchNotificationRecord {
    pub alias_id: String,
    pub alias_email: String,
    pub new_forwards: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasWatchPollRecord {
    pub status: AliasWatchPollStatusRecord,
    pub notifications: Vec<AliasWatchNotificationRecord>,
}

impl From<workflows::AliasWatchPollOutcome> for AliasWatchPollRecord {
    fn from(o: workflows::AliasWatchPollOutcome) -> Self {
        Self {
            status: o.status.into(),
            notifications: o
                .notifications
                .into_iter()
                .map(|n| AliasWatchNotificationRecord {
                    alias_id: n.alias_id,
                    alias_email: n.alias_email,
                    new_forwards: n.new_forwards,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct LabeledOptionRecord {
    pub key: String,
    pub label: String,
}

impl From<entities::LabeledOption> for LabeledOptionRecord {
    fn from(o: entities::LabeledOption) -> Self {
        Self {
            key: o.key,
            label: o.label,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasCreateDraftRecord {
    pub selected_domain: String,
    pub resolved_domain_param: String,
    pub format: String,
    pub custom_local_part: String,
    pub wildcard_delimiter: String,
    pub wildcard_local_part: String,
    pub description: String,
    pub from_name: String,
    pub recipients: Vec<String>,
    pub default_recipient: String,
}

impl From<AliasCreateDraftRecord> for entities::AliasCreateDraft {
    fn from(r: AliasCreateDraftRecord) -> Self {
        Self {
            selected_domain: r.selected_domain,
            resolved_domain_param: r.resolved_domain_param,
            format: r.format,
            custom_local_part: r.custom_local_part,
            wildcard_delimiter: r.wildcard_delimiter,
            wildcard_local_part: r.wildcard_local_part,
            description: r.description,
            from_name: r.from_name,
            recipients: r.recipients,
            default_recipient: r.default_recipient,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasCreatePayloadRecord {
    pub ok: bool,
    pub request_json: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ActivityRingSegmentRecord {
    pub kind: String,
    pub start_angle: f32,
    pub sweep_angle: f32,
    pub weight: f32,
}

impl From<presenters::ActivityRingSegment> for ActivityRingSegmentRecord {
    fn from(s: presenters::ActivityRingSegment) -> Self {
        Self {
            kind: s.kind,
            start_angle: s.start_angle,
            sweep_angle: s.sweep_angle,
            weight: s.weight,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasChipCountRecord {
    pub key: String,
    pub label: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleQuickTemplateRecord {
    pub key: String,
    pub label: String,
    pub name: String,
    pub forwards: bool,
    pub replies: bool,
    pub sends: bool,
    pub operator_and: bool,
    pub condition_field: String,
    pub condition_match: String,
    pub condition_values: String,
    pub action_type: String,
    pub action_value: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct PasswordProgressRecord {
    pub length: u32,
    pub min_len: u32,
    pub meets_minimum: bool,
    pub progress: f32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BackupPolicyRecord {
    pub max_backup_bytes: u64,
    pub min_password_chars: u32,
    pub max_bytes_error: String,
    pub password_too_short_error: String,
    pub invalid_password_error: String,
    pub auth_failed_error: String,
}

impl From<nythe_security::backup_codec::BackupPolicy> for BackupPolicyRecord {
    fn from(p: nythe_security::backup_codec::BackupPolicy) -> Self {
        Self {
            max_backup_bytes: p.max_backup_bytes,
            min_password_chars: p.min_password_chars,
            max_bytes_error: p.max_bytes_error,
            password_too_short_error: p.password_too_short_error,
            invalid_password_error: p.invalid_password_error,
            auth_failed_error: p.auth_failed_error,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct WatchToggleRecord {
    pub updated: bool,
    pub watch_enabled: bool,
}

impl From<nythe_runtime::workflows::WatchToggleOutcome> for WatchToggleRecord {
    fn from(o: nythe_runtime::workflows::WatchToggleOutcome) -> Self {
        Self {
            updated: o.updated,
            watch_enabled: o.watch_enabled,
        }
    }
}
