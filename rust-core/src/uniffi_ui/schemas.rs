use super::{
    account_record_to_domain, alias_record_to_domain, defaults_record_to_domain,
    theme_record_to_domain,
};
use crate::uniffi_api::{
    AliasChip, AliasKind, AliasOrigin, AliasRow, Route, Sheet, TrackersReportResult,
};
use crate::uniffi_records::{
    AccessKeyRecord, AccountDefaultsRecord, AliasDetailRecord, CustomDomainRecord, PasskeyRecord,
    ThemePreferencesRecord, UserAccountRecord,
};
use nythe_domain::{entities, models, tracker_db};
use nythe_runtime::ui_schemas;

// ── 8. Data-Driven Settings, Command Hub & Manage Alias Schemas ──

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ActionRowSchemaRecord {
    pub action_key: String,
    pub title: String,
    pub description: String,
    pub start_icon_key: String,
    pub end_icon_key: Option<String>,
    pub icon_tone: String,
    pub accent_tone: Option<String>,
    pub trailing_badge: Option<String>,
    pub is_switch: bool,
    pub switch_checked: bool,
    pub enabled: bool,
}

impl From<ui_schemas::ActionRowSchema> for ActionRowSchemaRecord {
    fn from(r: ui_schemas::ActionRowSchema) -> Self {
        Self {
            action_key: r.action_key,
            title: r.title,
            description: r.description,
            start_icon_key: r.start_icon_key,
            end_icon_key: r.end_icon_key,
            icon_tone: r.icon_tone,
            accent_tone: r.accent_tone,
            trailing_badge: r.trailing_badge,
            is_switch: r.is_switch,
            switch_checked: r.switch_checked,
            enabled: r.enabled,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SettingsSectionSchemaRecord {
    pub key: String,
    pub title: String,
    pub action_text: Option<String>,
    pub lite_banner: Option<String>,
    pub rows: Vec<ActionRowSchemaRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SettingsScreenSchemaRecord {
    pub appearance_switches: Vec<ActionRowSchemaRecord>,
    pub sections: Vec<SettingsSectionSchemaRecord>,
    pub sign_out_row: ActionRowSchemaRecord,
    pub footer_line: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CommandHubSchemaRecord {
    pub subtitle: String,
    pub account_title: String,
    pub account_subtitle: String,
    pub rows: Vec<ActionRowSchemaRecord>,
    pub footer_line: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ManageAliasSheetSchemaRecord {
    pub status_pill_text: Option<String>,
    pub status_pill_tone: String,
    pub control_rows: Vec<ActionRowSchemaRecord>,
    pub metadata_rows: Vec<ActionRowSchemaRecord>,
    pub danger_rows: Vec<ActionRowSchemaRecord>,
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_present_settings_schema(
    defaults: AccountDefaultsRecord,
    theme: ThemePreferencesRecord,
    is_web_session: bool,
    supports_dynamic_color: bool,
    biometric_enabled: bool,
    block_screenshots_enabled: bool,
    alias_search_enabled: bool,
    base_url: String,
) -> SettingsScreenSchemaRecord {
    let s = ui_schemas::present_settings_schema(
        &defaults_record_to_domain(defaults),
        &theme_record_to_domain(theme),
        is_web_session,
        supports_dynamic_color,
        biometric_enabled,
        block_screenshots_enabled,
        alias_search_enabled,
        &base_url,
    );
    SettingsScreenSchemaRecord {
        appearance_switches: s.appearance_switches.into_iter().map(Into::into).collect(),
        sections: s
            .sections
            .into_iter()
            .map(|sec| SettingsSectionSchemaRecord {
                key: sec.key,
                title: sec.title,
                action_text: sec.action_text,
                lite_banner: sec.lite_banner,
                rows: sec.rows.into_iter().map(Into::into).collect(),
            })
            .collect(),
        sign_out_row: s.sign_out_row.into(),
        footer_line: s.footer_line,
    }
}

#[uniffi::export]
pub fn uniffi_present_command_hub(
    base_url: String,
    version_name: String,
    is_web_session: bool,
    defaults: AccountDefaultsRecord,
    account: UserAccountRecord,
    alias_count: u32,
) -> CommandHubSchemaRecord {
    let h = ui_schemas::present_command_hub(
        &base_url,
        &version_name,
        is_web_session,
        &defaults_record_to_domain(defaults),
        &account_record_to_domain(account),
        alias_count,
    );
    CommandHubSchemaRecord {
        subtitle: h.subtitle,
        account_title: h.account_title,
        account_subtitle: h.account_subtitle,
        rows: h.rows.into_iter().map(Into::into).collect(),
        footer_line: h.footer_line,
    }
}

#[uniffi::export]
pub fn uniffi_present_manage_alias_sheet(
    alias: AliasDetailRecord,
    is_web_session: bool,
    watched: bool,
) -> ManageAliasSheetSchemaRecord {
    let m = ui_schemas::present_manage_alias_sheet(
        &alias_record_to_domain(alias),
        is_web_session,
        watched,
    );
    ManageAliasSheetSchemaRecord {
        status_pill_text: m.status_pill_text,
        status_pill_tone: m.status_pill_tone,
        control_rows: m.control_rows.into_iter().map(Into::into).collect(),
        metadata_rows: m.metadata_rows.into_iter().map(Into::into).collect(),
        danger_rows: m.danger_rows.into_iter().map(Into::into).collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StatusPillSchemaRecord {
    pub label: String,
    pub tone: String,
}

impl From<ui_schemas::StatusPillSchema> for StatusPillSchemaRecord {
    fn from(p: ui_schemas::StatusPillSchema) -> Self {
        Self {
            label: p.label,
            tone: p.tone,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CredentialCardSchemaRecord {
    pub id: String,
    pub title: String,
    pub id_line: String,
    pub meta_line: String,
    pub delete_prompt: String,
}

impl From<ui_schemas::CredentialCardSchema> for CredentialCardSchemaRecord {
    fn from(c: ui_schemas::CredentialCardSchema) -> Self {
        Self {
            id: c.id,
            title: c.title,
            id_line: c.id_line,
            meta_line: c.meta_line,
            delete_prompt: c.delete_prompt,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AccountSheetSchemaRecord {
    pub subtitle: String,
    pub sub_badge: String,
    pub sub_valid_until_line: Option<String>,
    pub primary_email_line: Option<String>,
    pub account_id_line: Option<String>,
    pub credentials_rows: Vec<ActionRowSchemaRecord>,
    pub totp_status_label: String,
    pub totp_action_label: String,
    pub totp_tone: String,
    pub passkey_cards: Vec<CredentialCardSchemaRecord>,
    pub access_key_cards: Vec<CredentialCardSchemaRecord>,
    pub csv_rows: Vec<ActionRowSchemaRecord>,
    pub danger_row: ActionRowSchemaRecord,
}

#[uniffi::export]
pub fn uniffi_present_account_sheet_schema(
    account: UserAccountRecord,
    access_keys: Vec<AccessKeyRecord>,
    passkeys: Vec<PasskeyRecord>,
    alias_count: u32,
) -> AccountSheetSchemaRecord {
    let dom_keys: Vec<entities::AccessKey> = access_keys
        .into_iter()
        .map(|k| entities::AccessKey {
            id: k.id,
            created_at: k.created_at,
            expires_at: k.expires_at,
            name: k.name,
        })
        .collect();
    let dom_pks: Vec<entities::PasskeyCredential> = passkeys
        .into_iter()
        .map(|p| entities::PasskeyCredential {
            id: p.id,
            created_at: p.created_at,
        })
        .collect();
    let s = ui_schemas::present_account_sheet_schema(
        &account_record_to_domain(account),
        &dom_keys,
        &dom_pks,
        alias_count,
    );
    AccountSheetSchemaRecord {
        subtitle: s.subtitle,
        sub_badge: s.sub_badge,
        sub_valid_until_line: s.sub_valid_until_line,
        primary_email_line: s.primary_email_line,
        account_id_line: s.account_id_line,
        credentials_rows: s.credentials_rows.into_iter().map(Into::into).collect(),
        totp_status_label: s.totp_status_label,
        totp_action_label: s.totp_action_label,
        totp_tone: s.totp_tone,
        passkey_cards: s.passkey_cards.into_iter().map(Into::into).collect(),
        access_key_cards: s.access_key_cards.into_iter().map(Into::into).collect(),
        csv_rows: s.csv_rows.into_iter().map(Into::into).collect(),
        danger_row: s.danger_row.into(),
    }
}

#[uniffi::export]
pub fn uniffi_present_diagnostics_header_rows(
    log_issues_enabled: bool,
    server_health_status: String,
) -> Vec<ActionRowSchemaRecord> {
    ui_schemas::present_diagnostics_header_rows(log_issues_enabled, &server_health_status)
        .into_iter()
        .map(Into::into)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CustomDomainCardSchemaRecord {
    pub id: String,
    pub icon_tone: String,
    pub dns_pills: Vec<StatusPillSchemaRecord>,
}

#[uniffi::export]
pub fn uniffi_present_custom_domain_cards(
    domains: Vec<CustomDomainRecord>,
) -> Vec<CustomDomainCardSchemaRecord> {
    let doms: Vec<models::CustomDomain> = domains
        .into_iter()
        .map(|d| models::CustomDomain {
            id: d.id,
            created_at: (!d.created_at.is_empty()).then_some(d.created_at),
            name: d.name,
            description: d.description,
            recipient: d.recipient,
            from_name: d.from_name,
            enabled: d.enabled,
            catch_all: d.catch_all,
            create_alias: d.create_alias,
            owner_verified_at: (!d.owner_verified_at.is_empty()).then_some(d.owner_verified_at),
            mx_verified_at: (!d.mx_verified_at.is_empty()).then_some(d.mx_verified_at),
            send_verified_at: (!d.send_verified_at.is_empty()).then_some(d.send_verified_at),
        })
        .collect();
    ui_schemas::present_custom_domain_cards(&doms)
        .into_iter()
        .map(|c| CustomDomainCardSchemaRecord {
            id: c.id,
            icon_tone: c.icon_tone,
            dns_pills: c.dns_pills.into_iter().map(Into::into).collect(),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TrackerFindingCardSchemaRecord {
    pub title: String,
    pub badge: String,
    pub tone: String,
    pub meta_line: String,
    pub technical_summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TrackersReportViewSchemaRecord {
    pub headline: String,
    pub summary_pills: Vec<StatusPillSchemaRecord>,
    pub items: Vec<TrackerFindingCardSchemaRecord>,
}

#[uniffi::export]
pub fn uniffi_present_trackers_report_view(
    report: TrackersReportResult,
) -> TrackersReportViewSchemaRecord {
    let findings: Vec<tracker_db::EnrichedTrackerFinding> = report
        .findings
        .into_iter()
        .map(|f| tracker_db::EnrichedTrackerFinding {
            domain: f.domain,
            element: f.element,
            element_label: f.element_label,
            reason: f.reason,
            reason_label: f.reason_label,
            vendor_name: f.vendor_name,
            category: f.category,
            severity: f.severity,
            technical_summary: f.technical_summary,
        })
        .collect();
    let v = ui_schemas::present_trackers_report_view(
        report.total,
        report.high_severity_count,
        report.pixel_beacon_count,
        report.link_redirect_count,
        &findings,
    );
    TrackersReportViewSchemaRecord {
        headline: v.headline,
        summary_pills: v.summary_pills.into_iter().map(Into::into).collect(),
        items: v
            .items
            .into_iter()
            .map(|i| TrackerFindingCardSchemaRecord {
                title: i.title,
                badge: i.badge,
                tone: i.tone,
                meta_line: i.meta_line,
                technical_summary: i.technical_summary,
            })
            .collect(),
    }
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_plan_tab_entry_sync(
    route: Route,
    authenticated: bool,
    is_web_session: bool,
    has_stats: bool,
    has_recipients: bool,
    has_domains: bool,
    has_rules: bool,
    has_blocklist: bool,
) -> Vec<String> {
    ui_schemas::plan_tab_entry_sync(
        route.into(),
        authenticated,
        is_web_session,
        has_stats,
        has_recipients,
        has_domains,
        has_rules,
        has_blocklist,
    )
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SheetOpenPlanRecord {
    pub allowed: bool,
    pub blocked_toast: Option<String>,
    pub sync_actions: Vec<String>,
}

#[uniffi::export]
pub fn uniffi_plan_sheet_open(
    sheet: Sheet,
    is_web_session: bool,
    has_domains: bool,
) -> SheetOpenPlanRecord {
    let p = ui_schemas::plan_sheet_open(sheet.into(), is_web_session, has_domains);
    SheetOpenPlanRecord {
        allowed: p.allowed,
        blocked_toast: p.blocked_toast,
        sync_actions: p.sync_actions,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StepUpPromptSchemaRecord {
    pub title: String,
    pub subtitle: String,
    pub show_passkey_cta: bool,
    pub show_password_or_divider: bool,
    pub password_button_primary: bool,
}

#[uniffi::export]
pub fn uniffi_present_step_up_prompt(
    action_kind: String,
    target_email: String,
    has_password: bool,
    has_passkeys: bool,
) -> StepUpPromptSchemaRecord {
    let s =
        ui_schemas::present_step_up_prompt(&action_kind, &target_email, has_password, has_passkeys);
    StepUpPromptSchemaRecord {
        title: s.title,
        subtitle: s.subtitle,
        show_passkey_cta: s.show_passkey_cta,
        show_password_or_divider: s.show_password_or_divider,
        password_button_primary: s.password_button_primary,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QuickCreateCardSchemaRecord {
    pub headline: String,
    pub subtitle: String,
    pub show_created_check: bool,
}

#[uniffi::export]
pub fn uniffi_present_quick_create_card(
    can_create_alias: bool,
    is_quick_creating: bool,
    last_quick_created: Option<String>,
    default_subtitle: String,
) -> QuickCreateCardSchemaRecord {
    let q = ui_schemas::present_quick_create_card(
        can_create_alias,
        is_quick_creating,
        last_quick_created.as_deref(),
        &default_subtitle,
    );
    QuickCreateCardSchemaRecord {
        headline: q.headline,
        subtitle: q.subtitle,
        show_created_check: q.show_created_check,
    }
}

#[uniffi::export]
pub fn uniffi_present_rule_action_input_label(action_type: String) -> String {
    ui_schemas::present_rule_action_input_label(&action_type)
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleSimVerdictViewRecord {
    pub tone: String,
    pub headline: String,
    pub detail_line: Option<String>,
}

#[uniffi::export]
pub fn uniffi_present_rule_sim_verdict(
    matched: bool,
    matched_conditions: u32,
    total_conditions: u32,
    effect_summaries: Vec<String>,
    action_count: u32,
) -> RuleSimVerdictViewRecord {
    let v = ui_schemas::present_rule_sim_verdict(
        matched,
        matched_conditions,
        total_conditions,
        &effect_summaries,
        action_count,
    );
    RuleSimVerdictViewRecord {
        tone: v.tone,
        headline: v.headline,
        detail_line: v.detail_line,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasWatchNotificationViewRecord {
    pub title: String,
    pub body: String,
}

#[uniffi::export]
pub fn uniffi_present_alias_watch_notification(
    alias_email: String,
    new_forwards: i32,
) -> AliasWatchNotificationViewRecord {
    let n = ui_schemas::present_alias_watch_notification(&alias_email, new_forwards);
    AliasWatchNotificationViewRecord {
        title: n.title,
        body: n.body,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasCardPresentationRecord {
    pub local: String,
    pub domain: String,
    pub description: String,
    pub forwards: i32,
    pub blocks: i32,
    pub is_enabled: bool,
    pub is_pinned: bool,
    pub is_deleted: bool,
    pub is_wildcard: bool,
    pub dot_argb: u32,
    pub inline_tag: Option<String>,
    pub inline_tone: String,
    pub show_second_line: bool,
    pub copy_content_desc: String,
}

#[uniffi::export]
pub fn uniffi_present_alias_card(
    alias: AliasDetailRecord,
    alias_row: Option<AliasRow>,
    is_dark: bool,
) -> AliasCardPresentationRecord {
    let is_wildcard = alias_row
        .as_ref()
        .map(|r| r.kind == AliasKind::Wildcard)
        .unwrap_or(alias.wildcard);
    let is_inbound = alias_row
        .as_ref()
        .map(|r| r.origin == AliasOrigin::Inbound)
        .unwrap_or(alias.origin == 1);
    let local = alias_row
        .as_ref()
        .filter(|r| !r.local.is_empty())
        .map(|r| r.local.clone())
        .unwrap_or_else(|| alias.local_part.clone());
    let domain = alias_row
        .as_ref()
        .filter(|r| !r.domain.is_empty())
        .map(|r| r.domain.clone())
        .unwrap_or_else(|| alias.domain_part.clone());
    let description = alias_row
        .as_ref()
        .map(|r| r.description.trim().to_string())
        .unwrap_or_else(|| alias.description.trim().to_string());
    let forwards = alias_row
        .as_ref()
        .map(|r| r.forwards as i32)
        .unwrap_or(alias.forwards);
    let blocks = alias_row
        .as_ref()
        .map(|r| r.blocks as i32)
        .unwrap_or(alias.blocks);
    let is_enabled = alias_row
        .as_ref()
        .map(|r| r.enabled)
        .unwrap_or(alias.enabled);
    let is_pinned = alias_row.as_ref().map(|r| r.pinned).unwrap_or(alias.pinned);
    let is_deleted = alias_row
        .as_ref()
        .map(|r| r.deleted)
        .unwrap_or(!alias.deleted_at.trim().is_empty());
    let (chip_kind, paused_days) = match alias_row.as_ref().and_then(|r| r.chip.as_ref()) {
        Some(AliasChip::Deleted) => ("deleted", 0u32),
        Some(AliasChip::BrokenDomain) => ("broken_domain", 0u32),
        Some(AliasChip::HighSpam) => ("high_spam", 0u32),
        Some(AliasChip::Paused { days_left }) => ("paused", *days_left),
        Some(AliasChip::Disabled) => ("disabled", 0u32),
        Some(AliasChip::Wildcard) => ("wildcard", 0u32),
        None => ("", 0u32),
    };
    let status = nythe_runtime::screen_presenters::present_alias_status(
        is_enabled,
        is_wildcard,
        is_inbound,
        is_deleted,
        chip_kind,
        paused_days,
        is_dark,
    );
    let show_second_line = (is_pinned && !is_deleted)
        || !description.is_empty()
        || status.inline_tag.is_some()
        || forwards > 0
        || blocks > 0;
    let copy_content_desc = if is_wildcard {
        format!("Generate from {}", alias.name)
    } else {
        format!("Copy {}", alias.name)
    };
    AliasCardPresentationRecord {
        local,
        domain,
        description,
        forwards,
        blocks,
        is_enabled,
        is_pinned,
        is_deleted,
        is_wildcard,
        dot_argb: status.dot_argb,
        inline_tag: status.inline_tag,
        inline_tone: status.inline_tone,
        show_second_line,
        copy_content_desc,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasesTabPresentationRecord {
    pub pinned_ids: Vec<String>,
    pub regular_ids: Vec<String>,
    pub all_section_title: String,
    pub empty_title: String,
    pub empty_subtitle: String,
}

#[uniffi::export]
pub fn uniffi_filter_chip_dot_tone(key: String) -> Option<String> {
    match key.as_str() {
        "pinned_only" => Some("primary".to_string()),
        "high_spam" => Some("paused".to_string()),
        _ => None,
    }
}

#[uniffi::export]
pub fn uniffi_present_aliases_tab(
    aliases: Vec<AliasDetailRecord>,
    search_query: String,
    is_custom_filter: bool,
) -> AliasesTabPresentationRecord {
    let mut pinned_ids = Vec::new();
    let mut regular_ids = Vec::new();
    for a in aliases {
        if a.pinned {
            pinned_ids.push(a.id);
        } else {
            regular_ids.push(a.id);
        }
    }
    let trimmed_q = search_query.trim();
    let all_section_title = if is_custom_filter || !trimmed_q.is_empty() {
        "Filtered Aliases".to_string()
    } else {
        "All Aliases".to_string()
    };
    let empty_title = if !trimmed_q.is_empty() {
        format!("No aliases match \"{trimmed_q}\"")
    } else {
        "No aliases in this view".to_string()
    };
    AliasesTabPresentationRecord {
        pinned_ids,
        regular_ids,
        all_section_title,
        empty_title,
        empty_subtitle: "Create a new alias or switch your active filter chip.".to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PostureMiniChipRecord {
    pub label: String,
    pub passed: bool,
}

#[uniffi::export]
pub fn uniffi_present_posture_mini_chips(
    trackers_blocked: bool,
    pgp_active: bool,
    header_stripped: bool,
) -> Vec<PostureMiniChipRecord> {
    vec![
        PostureMiniChipRecord {
            label: "Trackers".to_string(),
            passed: trackers_blocked,
        },
        PostureMiniChipRecord {
            label: "OpenPGP".to_string(),
            passed: pgp_active,
        },
        PostureMiniChipRecord {
            label: "No Banner".to_string(),
            passed: header_stripped,
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PausePresetRecord {
    pub label: String,
    pub value: i32,
    pub unit: String,
}

#[uniffi::export]
pub fn uniffi_pause_presets() -> Vec<PausePresetRecord> {
    vec![
        PausePresetRecord {
            label: "1 hour".to_string(),
            value: 1,
            unit: "hours".to_string(),
        },
        PausePresetRecord {
            label: "1 day".to_string(),
            value: 1,
            unit: "days".to_string(),
        },
        PausePresetRecord {
            label: "3 days".to_string(),
            value: 3,
            unit: "days".to_string(),
        },
        PausePresetRecord {
            label: "1 week".to_string(),
            value: 1,
            unit: "weeks".to_string(),
        },
    ]
}

#[uniffi::export]
pub fn uniffi_format_pause_duration(value: i32, unit: String) -> String {
    let clamped = value.clamp(1, 10);
    let label = match unit.as_str() {
        "hours" => {
            if clamped == 1 {
                "hour"
            } else {
                "hours"
            }
        }
        "weeks" => {
            if clamped == 1 {
                "week"
            } else {
                "weeks"
            }
        }
        _ => {
            if clamped == 1 {
                "day"
            } else {
                "days"
            }
        }
    };
    format!("{clamped} {label}")
}

#[uniffi::export]
pub fn uniffi_format_settings_footer(base_footer: String, version_name: String) -> String {
    let trimmed = base_footer.trim().trim_end_matches('·').trim();
    let tag = format!("v{}", version_name.trim());
    if trimmed.contains(&tag) {
        trimmed.to_string()
    } else if trimmed.is_empty() {
        tag
    } else {
        format!("{trimmed} · {tag}")
    }
}

#[uniffi::export]
pub fn uniffi_format_theme_studio_summary(
    accent_label: String,
    surface_label: String,
    note_label: String,
) -> String {
    format!("{accent_label} · {surface_label} · {note_label} notes")
}

#[uniffi::export]
pub fn uniffi_format_bounce_headline(classification: String, enhanced_status: String) -> String {
    let status = enhanced_status.trim();
    let suffix = if status.is_empty() { "SMTP" } else { status };
    format!("{} · {suffix}", classification.trim())
}

#[uniffi::export]
pub fn uniffi_format_password_counter(length: u32, min_len: u32, meets_minimum: bool) -> String {
    if meets_minimum {
        format!("{length}/{min_len} ✓")
    } else {
        format!("{length}/{min_len}")
    }
}

#[uniffi::export]
pub fn uniffi_validate_blocklist_entry(item_type: String, value: String) -> bool {
    let v = value.trim();
    if v.is_empty() || v.len() > 255 || v.chars().any(char::is_whitespace) {
        return false;
    }
    if item_type == "domain" {
        !v.contains('@')
            && v.contains('.')
            && !v.starts_with('.')
            && !v.ends_with('.')
            && !v.contains("..")
    } else {
        let Some((local, dom)) = v.split_once('@') else {
            return false;
        };
        !local.is_empty()
            && !dom.is_empty()
            && !dom.contains('@')
            && dom.contains('.')
            && !dom.starts_with('.')
            && !dom.ends_with('.')
    }
}
