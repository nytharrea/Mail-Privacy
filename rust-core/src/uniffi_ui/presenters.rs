use super::{alias_record_to_domain, banner_to_domain, recipient_record_to_domain};
use crate::uniffi_api::OverviewSnapshot;
use crate::uniffi_records::{
    AliasDetailRecord, BlocklistRecord, DiagnosticLogRecord, LabeledOptionRecord,
    PgpInspectionRecord, RecipientPickerStateRecord, RecipientRecord, RuleActionRecord,
    RuleConditionRecord, RuleRecord, SecurityPostureRecord,
};
use nythe_domain::{alias_watch, deep_links, entities, models, validators};
use nythe_runtime::{presenters, screen_presenters, skeleton};
use nythe_security::webauthn;

// ── 6. Screen Presenters & Domain Helpers ──

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct OverviewBannerRecord {
    pub visible: bool,
    pub tone: String,
    pub title: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PostureCheckTargetRecord {
    pub key: String,
    pub label: String,
    pub passed: bool,
    pub route_action: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TrafficMetricItemRecord {
    pub label: String,
    pub value: String,
    pub pct_label: Option<String>,
    pub tone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct OverviewTileRecord {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub icon_key: String,
    pub tone: String,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct OverviewPresentationRecord {
    pub banner: OverviewBannerRecord,
    pub posture_score: u32,
    pub posture_sweep: f32,
    pub posture_tone: String,
    pub posture_headline: String,
    pub posture_subtitle: String,
    pub posture_checks: Vec<PostureCheckTargetRecord>,
    pub traffic_total_formatted: String,
    pub traffic_window_label: String,
    pub traffic_metrics: Vec<TrafficMetricItemRecord>,
    pub traffic_is_quiet_week: bool,
    pub fleet_tiles: Vec<OverviewTileRecord>,
    pub quick_create_subtitle: String,
    pub command_tiles: Vec<OverviewTileRecord>,
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_present_overview_view(
    snapshot: OverviewSnapshot,
    posture: SecurityPostureRecord,
    default_domain: String,
    default_format: String,
    recipients_count: u32,
    custom_domains_count: u32,
    rules_count: u32,
    blocklist_count: u32,
    show_90d: bool,
    selected_day_idx: Option<i32>,
) -> OverviewPresentationRecord {
    let dom_snap = skeleton::OverviewSnapshot {
        is_web_session: snapshot.is_web_session,
        total_events_90d: snapshot.total_events_90d,
        forwards_90d: snapshot.forwards_90d,
        blocks_90d: snapshot.blocks_90d,
        replies_90d: snapshot.replies_90d,
        sends_90d: snapshot.sends_90d,
        delivered_rate_pct: snapshot.delivered_rate_pct,
        blocked_rate_pct: snapshot.blocked_rate_pct,
        outbound_rate_pct: snapshot.outbound_rate_pct,
        total_aliases: snapshot.total_aliases,
        active_aliases: snapshot.active_aliases,
        inactive_aliases: snapshot.inactive_aliases,
        pinned_aliases: snapshot.pinned_aliases,
        wildcard_aliases: snapshot.wildcard_aliases,
        high_spam_aliases: snapshot.high_spam_aliases,
        broken_domain_aliases: snapshot.broken_domain_aliases,
        daily_points: snapshot
            .daily_points
            .into_iter()
            .map(|p| models::DailyStatPoint {
                date_iso: p.date_iso,
                label: p.label,
                forwards: p.forwards,
                replies: p.replies,
                sends: p.sends,
                blocks: p.blocks,
                fail_bounces: p.fail_bounces,
            })
            .collect(),
        week_total_events: snapshot.week_total_events,
        week_forwards: snapshot.week_forwards,
        week_blocks: snapshot.week_blocks,
        week_replies: snapshot.week_replies,
        week_sends: snapshot.week_sends,
        trackers_blocked: snapshot.trackers_blocked,
        pgp_active: snapshot.pgp_active,
        header_stripped: snapshot.header_stripped,
        subscription_banner: banner_to_domain(snapshot.subscription_banner),
        can_create_alias: snapshot.can_create_alias,
        spotlight_rows: Vec::new(),
    };
    let dom_posture = presenters::SecurityPostureView {
        score_pct: posture.score_pct,
        passed_count: posture.passed_count,
        total_count: posture.total_count,
        headline: posture.headline,
        checks: posture
            .checks
            .into_iter()
            .map(|c| presenters::SecurityPostureCheck {
                key: c.key,
                label: c.label,
                passed: c.passed,
            })
            .collect(),
    };
    let v = screen_presenters::present_overview_view(
        &dom_snap,
        &dom_posture,
        &default_domain,
        &default_format,
        recipients_count,
        custom_domains_count,
        rules_count,
        blocklist_count,
        show_90d,
        selected_day_idx,
    );
    OverviewPresentationRecord {
        banner: OverviewBannerRecord {
            visible: v.banner.visible,
            tone: v.banner.tone,
            title: v.banner.title,
            subtitle: v.banner.subtitle,
        },
        posture_score: v.posture_score,
        posture_sweep: v.posture_sweep,
        posture_tone: v.posture_tone,
        posture_headline: v.posture_headline,
        posture_subtitle: v.posture_subtitle,
        posture_checks: v
            .posture_checks
            .into_iter()
            .map(|c| PostureCheckTargetRecord {
                key: c.key,
                label: c.label,
                passed: c.passed,
                route_action: c.route_action,
            })
            .collect(),
        traffic_total_formatted: v.traffic_total_formatted,
        traffic_window_label: v.traffic_window_label,
        traffic_metrics: v
            .traffic_metrics
            .into_iter()
            .map(|m| TrafficMetricItemRecord {
                label: m.label,
                value: m.value,
                pct_label: m.pct_label,
                tone: m.tone,
            })
            .collect(),
        traffic_is_quiet_week: v.traffic_is_quiet_week,
        fleet_tiles: v
            .fleet_tiles
            .into_iter()
            .map(|t| OverviewTileRecord {
                key: t.key,
                title: t.title,
                subtitle: t.subtitle,
                value: t.value,
                icon_key: t.icon_key,
                tone: t.tone,
                locked: t.locked,
            })
            .collect(),
        quick_create_subtitle: v.quick_create_subtitle,
        command_tiles: v
            .command_tiles
            .into_iter()
            .map(|t| OverviewTileRecord {
                key: t.key,
                title: t.title,
                subtitle: t.subtitle,
                value: t.value,
                icon_key: t.icon_key,
                tone: t.tone,
                locked: t.locked,
            })
            .collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleCardViewRecord {
    pub badge: String,
    pub meta_line: String,
    pub condition_lines: Vec<String>,
    pub action_lines: Vec<String>,
    pub can_move_up: bool,
    pub can_move_down: bool,
    pub default_sim_subject: String,
    pub duplicate_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NormalizedRuleDraftRecord {
    pub valid: bool,
    pub name: String,
    pub operator: String,
    pub conditions: Vec<RuleConditionRecord>,
    pub actions: Vec<RuleActionRecord>,
}

#[uniffi::export]
pub fn uniffi_present_rule_card(
    rule: RuleRecord,
    index: u32,
    total_rules: u32,
    recipients: Vec<RecipientRecord>,
    available_recipients: Vec<String>,
) -> RuleCardViewRecord {
    let dom_rule: entities::Rule = rule.into();
    let dom_recs: Vec<entities::Recipient> = recipients
        .into_iter()
        .map(recipient_record_to_domain)
        .collect();
    let v = screen_presenters::present_rule_card(
        &dom_rule,
        index,
        total_rules,
        &dom_recs,
        &available_recipients,
    );
    RuleCardViewRecord {
        badge: v.badge,
        meta_line: v.meta_line,
        condition_lines: v.condition_lines,
        action_lines: v.action_lines,
        can_move_up: v.can_move_up,
        can_move_down: v.can_move_down,
        default_sim_subject: v.default_sim_subject,
        duplicate_name: v.duplicate_name,
    }
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_validate_rule_draft(
    name: String,
    operator: String,
    forwards: bool,
    replies: bool,
    sends: bool,
    conditions: Vec<RuleConditionRecord>,
    actions: Vec<RuleActionRecord>,
    stop_processing: bool,
) -> NormalizedRuleDraftRecord {
    let dom_conds: Vec<entities::RuleCondition> = conditions.into_iter().map(Into::into).collect();
    let dom_acts: Vec<entities::RuleAction> = actions.into_iter().map(Into::into).collect();
    let v = screen_presenters::validate_and_normalize_rule_draft(
        &name,
        &operator,
        forwards,
        replies,
        sends,
        &dom_conds,
        &dom_acts,
        stop_processing,
    );
    NormalizedRuleDraftRecord {
        valid: v.valid,
        name: v.name,
        operator: v.operator,
        conditions: v.conditions.into_iter().map(Into::into).collect(),
        actions: v.actions.into_iter().map(Into::into).collect(),
    }
}

#[uniffi::export]
pub fn uniffi_present_blocklist_meta(item: BlocklistRecord) -> String {
    let dom = entities::BlocklistItem {
        id: item.id,
        created_at: item.created_at,
        item_type: item.item_type,
        value: item.value,
        blocked: item.blocked,
    };
    screen_presenters::present_blocklist_meta(&dom)
}

#[uniffi::export]
pub fn uniffi_present_verified_recipients(
    recipients: Vec<RecipientRecord>,
    available_recipients: Vec<String>,
) -> Vec<LabeledOptionRecord> {
    let dom_recs: Vec<entities::Recipient> = recipients
        .into_iter()
        .map(recipient_record_to_domain)
        .collect();
    screen_presenters::present_verified_recipients(&dom_recs, &available_recipients)
        .into_iter()
        .map(|i| LabeledOptionRecord {
            key: i.key,
            label: i.label,
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RecipientCardRecord {
    pub recipient: RecipientRecord,
    pub alias_count: u32,
    pub forwards_count: i32,
    pub stats_line: String,
    pub is_default: bool,
    pub can_delete: bool,
    pub icon_tone: String,
    pub pgp_badge: Option<String>,
    pub pgp_badge_tone: String,
    pub fallback_candidates: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SharedDomainRowRecord {
    pub domain: String,
    pub title: String,
    pub description: String,
    pub is_selected: bool,
    pub alias_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RecipientsScreenRecord {
    pub items: Vec<RecipientCardRecord>,
    pub shared_domains: Vec<SharedDomainRowRecord>,
    pub footer_summary: String,
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_present_recipient_picker_state(
    recipients: Vec<RecipientRecord>,
    available_recipients: Vec<String>,
    new_email: String,
) -> RecipientPickerStateRecord {
    let domain_recs: Vec<entities::Recipient> = recipients
        .into_iter()
        .map(recipient_record_to_domain)
        .collect();
    let v = screen_presenters::present_recipient_picker_state(
        &domain_recs,
        &available_recipients,
        &new_email,
    );
    RecipientPickerStateRecord {
        verified_emails: v.verified_emails,
        pending_recipients: v
            .pending_recipients
            .into_iter()
            .map(RecipientRecord::from)
            .collect(),
        email_already_exists: v.email_already_exists,
    }
}

#[uniffi::export]
#[allow(clippy::too_many_arguments)]
pub fn uniffi_present_recipients_screen(
    aliases: Vec<AliasDetailRecord>,
    recipients: Vec<RecipientRecord>,
    available_recipients: Vec<String>,
    default_recipient: String,
    available_domains: Vec<String>,
    default_domain: String,
    custom_domains_count: u32,
    show_verified_only: bool,
) -> RecipientsScreenRecord {
    let dom_aliases: Vec<models::Alias> = aliases.into_iter().map(alias_record_to_domain).collect();
    let dom_recs: Vec<entities::Recipient> = recipients
        .into_iter()
        .map(recipient_record_to_domain)
        .collect();
    let v = screen_presenters::present_recipients_screen(
        &dom_aliases,
        &dom_recs,
        &available_recipients,
        &default_recipient,
        &available_domains,
        &default_domain,
        custom_domains_count,
        show_verified_only,
    );
    RecipientsScreenRecord {
        items: v
            .items
            .into_iter()
            .map(|c| RecipientCardRecord {
                recipient: c.recipient.into(),
                alias_count: c.alias_count,
                forwards_count: c.forwards_count,
                stats_line: c.stats_line,
                is_default: c.is_default,
                can_delete: c.can_delete,
                icon_tone: c.icon_tone,
                pgp_badge: c.pgp_badge,
                pgp_badge_tone: c.pgp_badge_tone,
                fallback_candidates: c.fallback_candidates,
            })
            .collect(),
        shared_domains: v
            .shared_domains
            .into_iter()
            .map(|d| SharedDomainRowRecord {
                domain: d.domain,
                title: d.title,
                description: d.description,
                is_selected: d.is_selected,
                alias_count: d.alias_count,
            })
            .collect(),
        footer_summary: v.footer_summary,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PgpSummaryBannerRecord {
    pub tone: String,
    pub title: String,
    pub detail: String,
    pub compact_line: String,
}

#[uniffi::export]
pub fn uniffi_present_pgp_summary(info: PgpInspectionRecord) -> PgpSummaryBannerRecord {
    let v = screen_presenters::present_pgp_summary_banner(&presenters::PgpInspectionView {
        ok: info.ok,
        valid_armor: info.valid_armor,
        crc24_verified: info.crc24_verified,
        primary_algorithm_name: info.primary_algorithm_name,
        key_type_hint: info.key_type_hint,
        creation_timestamp_unix: info.creation_timestamp_unix,
        user_ids: info.user_ids,
        subkey_count: info.subkey_count,
        signature_count: info.signature_count,
        packet_count: info.packet_count,
        error: info.error,
    });
    PgpSummaryBannerRecord {
        tone: v.tone,
        title: v.title,
        detail: v.detail,
        compact_line: v.compact_line,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DiagnosticCardRecord {
    pub log_type_upper: String,
    pub classification: String,
    pub is_permanent_failure: bool,
    pub formatted_date: String,
    pub route_line: String,
    pub status_mta_line: String,
    pub guidance_line: String,
}

#[uniffi::export]
pub fn uniffi_present_diagnostic_card(log: DiagnosticLogRecord) -> DiagnosticCardRecord {
    let dom = entities::DiagnosticLog {
        id: log.id,
        created_at: log.created_at,
        attempted_at: log.attempted_at,
        log_type: log.log_type,
        from: log.from,
        destination: log.destination,
        message: log.message,
        status: log.status,
        remote_mta: log.remote_mta,
    };
    let v = screen_presenters::present_diagnostic_card(&dom);
    DiagnosticCardRecord {
        log_type_upper: v.log_type_upper,
        classification: v.classification,
        is_permanent_failure: v.is_permanent_failure,
        formatted_date: v.formatted_date,
        route_line: v.route_line,
        status_mta_line: v.status_mta_line,
        guidance_line: v.guidance_line,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasStatusRecord {
    pub dot_argb: u32,
    pub inline_tag: Option<String>,
    pub inline_tone: String,
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_present_alias_status(
    enabled: bool,
    wildcard: bool,
    inbound: bool,
    deleted: bool,
    chip_kind: String,
    chip_days_left: u32,
    is_dark: bool,
) -> AliasStatusRecord {
    let v = screen_presenters::present_alias_status(
        enabled,
        wildcard,
        inbound,
        deleted,
        &chip_kind,
        chip_days_left,
        is_dark,
    );
    AliasStatusRecord {
        dot_argb: v.dot_argb,
        inline_tag: v.inline_tag,
        inline_tone: v.inline_tone,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SettingsLabelsRecord {
    pub dark_mode_label: String,
    pub motion_mode_label: String,
    pub mode_summary: String,
    pub session_footer: String,
}

#[uniffi::export]
pub fn uniffi_present_settings_labels(
    dark_mode_mode: i32,
    expressive_motion: bool,
    reduced_motion: bool,
    is_web_session: bool,
    base_url: String,
) -> SettingsLabelsRecord {
    let v = screen_presenters::present_settings_labels(
        dark_mode_mode,
        expressive_motion,
        reduced_motion,
        is_web_session,
        &base_url,
    );
    SettingsLabelsRecord {
        dark_mode_label: v.dark_mode_label,
        motion_mode_label: v.motion_mode_label,
        mode_summary: v.mode_summary,
        session_footer: v.session_footer,
    }
}

#[uniffi::export]
pub fn uniffi_derive_user_initials(
    email: String,
    default_recipient: String,
    default_domain: String,
) -> String {
    screen_presenters::derive_user_initials(&email, &default_recipient, &default_domain)
}

#[uniffi::export]
pub fn uniffi_active_standard_alias_names(aliases: Vec<AliasDetailRecord>) -> Vec<String> {
    let dom: Vec<models::Alias> = aliases.into_iter().map(alias_record_to_domain).collect();
    screen_presenters::active_standard_alias_names(&dom)
}

#[uniffi::export]
pub fn uniffi_sanitize_wildcard_local_part(raw: String) -> String {
    screen_presenters::sanitize_wildcard_local_part(&raw)
}

#[uniffi::export]
pub fn uniffi_parse_csv_items(csv: String) -> Vec<String> {
    screen_presenters::parse_csv_items(&csv)
}

#[uniffi::export]
pub fn uniffi_toggle_csv_item(csv: String, item: String, keep_at_least_one: bool) -> String {
    screen_presenters::toggle_csv_item(&csv, &item, keep_at_least_one)
}

#[uniffi::export]
pub fn uniffi_totp_otpauth_uri(
    existing_uri: String,
    account_email: String,
    secret: String,
) -> String {
    screen_presenters::present_totp_otpauth_uri(&existing_uri, &account_email, &secret)
}

#[uniffi::export]
pub fn uniffi_dns_record_title(
    record_type: String,
    priority_label: String,
    host: String,
) -> String {
    screen_presenters::present_dns_record_title(&record_type, &priority_label, &host)
}

// ── 7. WebAuthn, Deep Links, Search Index, Watch State & Form Validators ──

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct WebAuthnExtractRecord {
    pub ok: bool,
    pub request_json: String,
    pub error: Option<String>,
}

#[uniffi::export]
pub fn uniffi_extract_webauthn_options(raw_json: String) -> WebAuthnExtractRecord {
    match webauthn::extract_and_validate_webauthn_options(&raw_json) {
        Ok(request_json) => WebAuthnExtractRecord {
            ok: true,
            request_json,
            error: None,
        },
        Err(err) => WebAuthnExtractRecord {
            ok: false,
            request_json: String::new(),
            error: Some(err),
        },
    }
}

#[uniffi::export]
pub fn uniffi_classify_passkey_error(
    error_kind: String,
    raw_message: String,
    simple_class_name: String,
) -> String {
    webauthn::classify_passkey_error(&error_kind, &raw_message, &simple_class_name)
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct IncomingIntentRouteRecord {
    pub watched_alias_id: Option<String>,
    pub trackers_report_url: Option<String>,
    pub quick_create_alias: bool,
}

#[uniffi::export]
pub fn uniffi_parse_incoming_launch_intent(
    action: String,
    data_uri: String,
    extra_text: String,
    extra_watched_alias_id: String,
    extra_quick_create: bool,
) -> IncomingIntentRouteRecord {
    let r = deep_links::parse_incoming_launch_intent(
        &action,
        &data_uri,
        &extra_text,
        &extra_watched_alias_id,
        extra_quick_create,
    );
    IncomingIntentRouteRecord {
        watched_alias_id: r.watched_alias_id,
        trackers_report_url: r.trackers_report_url,
        quick_create_alias: r.quick_create_alias,
    }
}

#[uniffi::export]
pub fn uniffi_extract_reverse_send_target_email(
    action: String,
    scheme_specific_part: String,
    process_text: String,
) -> String {
    deep_links::extract_reverse_send_target_email(&action, &scheme_specific_part, &process_text)
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SearchIndexAliasDocRecord {
    pub id: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasShortcutSpecRecord {
    pub shortcut_id: String,
    pub alias_id: String,
    pub short_label: String,
    pub long_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasSearchProjectionRecord {
    pub documents: Vec<SearchIndexAliasDocRecord>,
    pub shortcuts: Vec<AliasShortcutSpecRecord>,
}

#[uniffi::export]
pub fn uniffi_project_alias_search_index(
    aliases: Vec<AliasDetailRecord>,
    max_shortcuts: u32,
) -> AliasSearchProjectionRecord {
    let dom: Vec<models::Alias> = aliases.into_iter().map(alias_record_to_domain).collect();
    let p = deep_links::project_alias_search_index(&dom, max_shortcuts);
    AliasSearchProjectionRecord {
        documents: p
            .documents
            .into_iter()
            .map(|d| SearchIndexAliasDocRecord {
                id: d.id,
                email: d.email,
            })
            .collect(),
        shortcuts: p
            .shortcuts
            .into_iter()
            .map(|s| AliasShortcutSpecRecord {
                shortcut_id: s.shortcut_id,
                alias_id: s.alias_id,
                short_label: s.short_label,
                long_label: s.long_label,
            })
            .collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct WatchedAliasUpdateRecord {
    pub updated: bool,
    pub watched_ids_json: String,
    pub previous_aliases_json: Option<String>,
}

#[uniffi::export]
pub fn uniffi_parse_watched_alias_ids_json(raw_json: String) -> Vec<String> {
    alias_watch::parse_watched_alias_ids_json(&raw_json)
}

#[uniffi::export]
pub fn uniffi_update_watched_alias_state(
    current_ids_json: String,
    previous_aliases_json: String,
    alias_id: String,
    watched: bool,
) -> WatchedAliasUpdateRecord {
    let u = alias_watch::update_watched_alias_state(
        &current_ids_json,
        &previous_aliases_json,
        &alias_id,
        watched,
    );
    WatchedAliasUpdateRecord {
        updated: u.updated,
        watched_ids_json: u.watched_ids_json,
        previous_aliases_json: u.previous_aliases_json,
    }
}

#[uniffi::export]
pub fn uniffi_resolve_auth_base_url(use_custom_server: bool, raw_url: String) -> String {
    validators::resolve_auth_base_url(use_custom_server, &raw_url)
}

#[uniffi::export]
pub fn uniffi_extract_digits_clamped(raw: String, max_len: u32) -> String {
    validators::extract_digits_clamped(&raw, max_len)
}

#[uniffi::export]
pub fn uniffi_is_valid_six_digit_otp(raw: String) -> bool {
    validators::is_valid_six_digit_otp(&raw)
}

#[uniffi::export]
pub fn uniffi_is_valid_email_input(raw: String) -> bool {
    validators::is_valid_email_input(&raw)
}

#[uniffi::export]
pub fn uniffi_can_submit_password_change(old_password: String, new_password: String) -> bool {
    validators::can_submit_password_change(&old_password, &new_password)
}

#[uniffi::export]
pub fn uniffi_can_submit_password_reset(
    step: i32,
    email: String,
    token: String,
    new_password: String,
) -> bool {
    validators::can_submit_password_reset(step, &email, &token, &new_password)
}

#[uniffi::export]
pub fn uniffi_can_submit_account_deletion(
    expected_otp: String,
    has_password: bool,
    current_password: String,
    confirm_code: String,
) -> bool {
    validators::can_submit_account_deletion(
        &expected_otp,
        has_password,
        &current_password,
        &confirm_code,
    )
}

#[uniffi::export]
pub fn uniffi_can_submit_backup_password(password: String, is_restore: bool) -> bool {
    validators::can_submit_backup_password(&password, is_restore)
}

#[uniffi::export]
pub fn uniffi_can_submit_custom_domain(raw: String) -> bool {
    validators::can_submit_custom_domain(&raw)
}
