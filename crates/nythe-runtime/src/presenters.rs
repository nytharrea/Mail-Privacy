//! Pure typed presentation, formatting, DNS setup, PGP inspection, bounce diagnosis,
//! rule simulation, TOTP preview, and security posture calculators owned by Rust.
//!
//! Compose screens render these views directly without parsing raw JSON or duplicating
//! catalogs, formatters, or cryptographic inspection logic in Kotlin.

use nythe_domain::catalog::{
    action_label, build_rule_catalog, condition_label, format_alias_type_label,
    format_iso_date_short, match_label, unsubscribe_label,
};
use nythe_domain::entities::{AccountDefaults, DnsConfig, Recipient, Rule, UserAccount};
use nythe_domain::models::CustomDomain;
use nythe_security::dns_security::{
    build_dns_setup_template, format_totp_backup_codes_document, inspect_pgp_public_key_armor,
    validate_custom_domain_hostname,
};
use nythe_security::mta_diagnostics::analyze_mta_diagnostic_log;
use nythe_security::pgp_inspector::parse_openpgp_armored_public_key;
use nythe_security::rules_engine::{
    evaluate_rule, NytheRuleSpec, RuleActionSpec, RuleConditionSpec, SimulatedEmailContext,
};
use nythe_security::totp_engine::generate_totp_code_at;
use nythe_utils::utils::{
    encode_nato_phonetic, encode_qr_matrix, generate_random_suffix, generate_reverse_alias,
    generate_wildcard_on_the_fly, validate_access_key,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogItemView {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsubscribeOptionView {
    pub code: i32,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleCatalogView {
    pub condition_types: Vec<CatalogItemView>,
    pub boolean_condition_types: Vec<String>,
    pub match_types: Vec<CatalogItemView>,
    pub action_types: Vec<CatalogItemView>,
    pub text_value_actions: Vec<String>,
    pub unsubscribe_behaviours: Vec<UnsubscribeOptionView>,
}

pub fn rule_catalog_view() -> RuleCatalogView {
    let spec = build_rule_catalog();
    RuleCatalogView {
        condition_types: spec
            .condition_types
            .into_iter()
            .map(|e| CatalogItemView {
                key: e.key,
                label: e.label,
            })
            .collect(),
        boolean_condition_types: spec.boolean_condition_types,
        match_types: spec
            .match_types
            .into_iter()
            .map(|e| CatalogItemView {
                key: e.key,
                label: e.label,
            })
            .collect(),
        action_types: spec
            .action_types
            .into_iter()
            .map(|e| CatalogItemView {
                key: e.key,
                label: e.label,
            })
            .collect(),
        text_value_actions: spec.text_value_actions,
        unsubscribe_behaviours: spec
            .unsubscribe_behaviours
            .into_iter()
            .map(|(code, label)| UnsubscribeOptionView { code, label })
            .collect(),
    }
}

pub fn lookup_condition_label(key: &str) -> String {
    condition_label(key)
}

pub fn lookup_match_label(key: &str) -> String {
    match_label(key)
}

pub fn lookup_action_label(key: &str) -> String {
    action_label(key)
}

pub fn lookup_unsubscribe_label(code: i32) -> String {
    unsubscribe_label(code)
}

pub fn present_iso_date_short(raw: &str) -> String {
    format_iso_date_short(raw)
}

pub fn present_alias_type_label(format_key: &str) -> String {
    format_alias_type_label(format_key)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneticPairView {
    pub symbol: String,
    pub word: String,
}

pub fn present_nato_phonetic(email: &str) -> Vec<PhoneticPairView> {
    encode_nato_phonetic(email)
        .into_iter()
        .map(|t| PhoneticPairView {
            symbol: t.symbol,
            word: t.word,
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsRecordCardView {
    pub record_type: String,
    pub host: String,
    pub value: String,
    pub priority_label: String,
    pub purpose: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsSetupCardListView {
    pub domain: String,
    pub is_valid_hostname: bool,
    pub validation_error: Option<String>,
    pub records: Vec<DnsRecordCardView>,
}

pub fn present_dns_setup_cards(domain_name: &str, config: &DnsConfig) -> DnsSetupCardListView {
    let validation_error = validate_custom_domain_hostname(domain_name).err();
    let tpl = build_dns_setup_template(
        domain_name,
        &config.verify,
        &config.domain,
        &config.mx_hosts,
        &config.dkim_selectors,
    );
    DnsSetupCardListView {
        domain: tpl.domain,
        is_valid_hostname: tpl.is_valid_hostname,
        validation_error,
        records: tpl
            .records
            .into_iter()
            .map(|r| DnsRecordCardView {
                record_type: r.record_type,
                host: r.host,
                value: r.value,
                priority_label: r
                    .priority
                    .map(|p| format!("Priority {p}"))
                    .unwrap_or_default(),
                purpose: r.purpose,
            })
            .collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PgpInspectionView {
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

pub fn present_pgp_inspection(armored_key: &str) -> PgpInspectionView {
    let armor_hint = inspect_pgp_public_key_armor(armored_key);
    match parse_openpgp_armored_public_key(armored_key) {
        Ok(report) => PgpInspectionView {
            ok: true,
            valid_armor: report.valid_armor,
            crc24_verified: report.crc24_verified,
            primary_algorithm_name: report.primary_algorithm_name,
            key_type_hint: armor_hint.key_type_hint,
            creation_timestamp_unix: report.creation_timestamp_unix,
            user_ids: report.user_ids,
            subkey_count: report.subkey_count as u32,
            signature_count: report.signature_count as u32,
            packet_count: report.packets.len() as u32,
            error: None,
        },
        Err(err) => PgpInspectionView {
            ok: false,
            valid_armor: armor_hint.is_valid_armor,
            crc24_verified: false,
            primary_algorithm_name: String::new(),
            key_type_hint: armor_hint.key_type_hint,
            creation_timestamp_unix: 0,
            user_ids: Vec::new(),
            subkey_count: 0,
            signature_count: 0,
            packet_count: 0,
            error: Some(err),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MtaBounceView {
    pub smtp_code: String,
    pub enhanced_status: String,
    pub classification: String,
    pub is_permanent_failure: bool,
    pub root_cause_summary: String,
    pub recommended_action: String,
}

pub fn present_mta_bounce_analysis(
    _log_type: &str,
    status_text: &str,
    message_text: &str,
    remote_mta: &str,
    raw_bounce: &str,
) -> MtaBounceView {
    let combined = if raw_bounce.trim().is_empty() {
        message_text.to_string()
    } else {
        format!("{message_text} {raw_bounce}")
    };
    let r = analyze_mta_diagnostic_log(status_text, &combined, remote_mta);
    MtaBounceView {
        smtp_code: r.smtp_code,
        enhanced_status: r.enhanced_status,
        classification: r.classification,
        is_permanent_failure: r.is_permanent_failure,
        root_cause_summary: r.root_cause_summary,
        recommended_action: r.recommended_action,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSimulationInput {
    pub sender_email: String,
    pub sender_name: String,
    pub subject: String,
    pub alias_email: String,
    pub alias_description: String,
    pub is_mailing_list: bool,
    pub has_attachments: bool,
    pub alias_is_wildcard: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSimulationView {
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

pub fn present_rule_simulation(rule: &Rule, input: &RuleSimulationInput) -> RuleSimulationView {
    let spec = NytheRuleSpec {
        id: rule.id.clone(),
        name: rule.name.clone(),
        order: rule.order,
        operator: rule.operator.clone(),
        conditions: rule
            .conditions
            .iter()
            .map(|c| RuleConditionSpec {
                r#type: c.condition_type.clone(),
                r#match: c.match_type.clone(),
                values: c.values.clone(),
            })
            .collect(),
        actions: rule
            .actions
            .iter()
            .map(|a| RuleActionSpec {
                r#type: a.action_type.clone(),
                value: a.value.clone(),
            })
            .collect(),
        forwards: rule.forwards,
        replies: rule.replies,
        sends: rule.sends,
        active: rule.active,
    };
    let ctx = SimulatedEmailContext {
        sender_email: input.sender_email.clone(),
        sender_name: input.sender_name.clone(),
        subject: input.subject.clone(),
        alias_email: input.alias_email.clone(),
        alias_description: input.alias_description.clone(),
        is_mailing_list: input.is_mailing_list,
        has_attachments: input.has_attachments,
        alias_is_wildcard: input.alias_is_wildcard,
    };
    let outcome = evaluate_rule(&spec, &ctx);
    let mut effects = Vec::new();
    if outcome.should_block {
        effects.push("Block email delivery".to_string());
    }
    if outcome.should_deactivate_alias {
        effects.push("Deactivate alias".to_string());
    }
    if outcome.should_remove_attachments {
        effects.push("Strip attachments".to_string());
    }
    if outcome.should_disable_encryption {
        effects.push("Disable PGP encryption".to_string());
    }
    if let Some(show) = outcome.banner_override {
        effects.push(if show {
            "Show relay banner".to_string()
        } else {
            "Hide relay banner".to_string()
        });
    }
    if let Some(subj) = &outcome.subject_replacement {
        effects.push(format!("Replace subject -> \"{subj}\""));
    }
    if let Some(dn) = &outcome.display_name_override {
        effects.push(format!("Override sender name -> \"{dn}\""));
    }
    if !outcome.forward_to_override.is_empty() {
        effects.push(format!(
            "Forward to: {}",
            outcome.forward_to_override.join(", ")
        ));
    }
    if outcome.stop_processing {
        effects.push("Stop processing further rules".to_string());
    }

    RuleSimulationView {
        matched: outcome.matched,
        matched_conditions: outcome.matched_conditions as u32,
        total_conditions: outcome.total_conditions as u32,
        should_block: outcome.should_block,
        should_deactivate_alias: outcome.should_deactivate_alias,
        should_remove_attachments: outcome.should_remove_attachments,
        should_disable_encryption: outcome.should_disable_encryption,
        banner_override: outcome.banner_override,
        subject_replacement: outcome.subject_replacement,
        display_name_override: outcome.display_name_override,
        forward_to_override: outcome.forward_to_override,
        stop_processing: outcome.stop_processing,
        effect_summaries: effects,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotpLivePreview {
    pub valid: bool,
    pub code: String,
    pub remaining_secs: u32,
    pub error: Option<String>,
}

pub fn present_totp_preview(secret_base32: &str, unix_secs: i64) -> TotpLivePreview {
    let ts = unix_secs.max(0) as u64;
    let remaining = (30 - (ts % 30)) as u32;
    match generate_totp_code_at(secret_base32, ts, 30, 6) {
        Ok(code) => TotpLivePreview {
            valid: true,
            code,
            remaining_secs: remaining,
            error: None,
        },
        Err(err) => TotpLivePreview {
            valid: false,
            code: String::new(),
            remaining_secs: remaining,
            error: Some(err),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrixView {
    pub ok: bool,
    pub width: u32,
    pub rows: Vec<String>,
    pub error: Option<String>,
}

pub fn present_qr_matrix(payload: &str) -> QrMatrixView {
    match encode_qr_matrix(payload) {
        Ok(m) => QrMatrixView {
            ok: true,
            width: m.width as u32,
            rows: m.rows,
            error: None,
        },
        Err(err) => QrMatrixView {
            ok: false,
            width: 0,
            rows: Vec::new(),
            error: Some(err),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputedAddressView {
    pub ok: bool,
    pub address: String,
    pub error: Option<String>,
}

pub fn present_reverse_alias(alias_email: &str, target_email: &str) -> ComputedAddressView {
    match generate_reverse_alias(alias_email, target_email) {
        Ok(address) => ComputedAddressView {
            ok: true,
            address,
            error: None,
        },
        Err(err) => ComputedAddressView {
            ok: false,
            address: String::new(),
            error: Some(err),
        },
    }
}

pub fn present_wildcard_address(wildcard_alias: &str, prefix: &str) -> ComputedAddressView {
    match generate_wildcard_on_the_fly(wildcard_alias, prefix) {
        Ok(address) => ComputedAddressView {
            ok: true,
            address,
            error: None,
        },
        Err(err) => ComputedAddressView {
            ok: false,
            address: String::new(),
            error: Some(err),
        },
    }
}

pub fn present_random_suffix(length: u32) -> String {
    generate_random_suffix(length as usize)
}

pub fn present_validate_access_key(access_key: &str) -> Option<String> {
    validate_access_key(access_key).err()
}

pub fn present_totp_backup_codes_doc(account_email: &str, raw_codes: &str) -> String {
    format_totp_backup_codes_document(account_email, raw_codes)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityPostureCheck {
    pub key: String,
    pub label: String,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityPostureView {
    pub score_pct: u8,
    pub passed_count: u32,
    pub total_count: u32,
    pub headline: String,
    pub checks: Vec<SecurityPostureCheck>,
}

pub fn compute_security_posture(
    account: &UserAccount,
    defaults: &AccountDefaults,
    recipients: &[Recipient],
    custom_domains: &[CustomDomain],
    passkey_count: usize,
) -> SecurityPostureView {
    let pgp_active = recipients.iter().any(|r| r.pgp_enabled && r.has_pgp_key());
    let has_verified_domain = custom_domains.iter().any(|d| {
        d.owner_verified_at
            .as_deref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
            && d.mx_verified_at
                .as_deref()
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false)
    });

    let checks = vec![
        SecurityPostureCheck {
            key: "totp".into(),
            label: "2FA Authenticator".into(),
            passed: account.totp_enabled,
        },
        SecurityPostureCheck {
            key: "passkey".into(),
            label: "Hardware Passkey".into(),
            passed: passkey_count > 0,
        },
        SecurityPostureCheck {
            key: "trackers".into(),
            label: "Tracker Pixel Blocking".into(),
            passed: defaults.block_trackers,
        },
        SecurityPostureCheck {
            key: "pgp".into(),
            label: "OpenPGP Encryption".into(),
            passed: pgp_active,
        },
        SecurityPostureCheck {
            key: "header".into(),
            label: "Header Stripping".into(),
            passed: defaults.remove_header,
        },
        SecurityPostureCheck {
            key: "domain".into(),
            label: "Verified Custom Domain".into(),
            passed: has_verified_domain,
        },
    ];
    let total = checks.len() as u32;
    let passed = checks.iter().filter(|c| c.passed).count() as u32;
    let score_pct = ((passed * 100 + total / 2) / total.max(1)).min(100) as u8;
    let headline = match score_pct {
        80..=100 => "Hardened".to_string(),
        50..=79 => "Protected".to_string(),
        _ => "Baseline".to_string(),
    };
    SecurityPostureView {
        score_pct,
        passed_count: passed,
        total_count: total,
        headline,
        checks,
    }
}

/// Formats an integer with ASCII thousands separators (e.g., `12345` -> `"12,345"`).
pub fn format_grouped_int(value: i64) -> String {
    let neg = value < 0;
    let digits = value.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + usize::from(neg));
    if neg {
        out.push('-');
    }
    let len = digits.len();
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActivityRingSegment {
    pub kind: String,
    pub start_angle: f32,
    pub sweep_angle: f32,
    pub weight: f32,
}

/// Computes normalized arc angles and bar weights for the alias activity donut & telemetry bar.
pub fn compute_activity_ring_segments(
    forwards: i32,
    replies: i32,
    sends: i32,
    blocks: i32,
) -> Vec<ActivityRingSegment> {
    let raw = [
        ("forwards", forwards.max(0) as f32),
        ("replies", replies.max(0) as f32),
        ("sends", sends.max(0) as f32),
        ("blocks", blocks.max(0) as f32),
    ];
    let active: Vec<(&str, f32)> = raw.into_iter().filter(|(_, v)| *v > 0.0).collect();
    if active.is_empty() {
        return Vec::new();
    }
    let total: f32 = active.iter().map(|(_, v)| *v).sum::<f32>().max(1.0);
    if active.len() == 1 {
        return vec![ActivityRingSegment {
            kind: active[0].0.to_string(),
            start_angle: -90.0,
            sweep_angle: 360.0,
            weight: 1.0,
        }];
    }
    let floored: Vec<(&str, f32, f32)> = active
        .into_iter()
        .map(|(kind, amount)| {
            let weight = amount / total;
            let sweep = (weight * 360.0).max(10.0);
            (kind, weight, sweep)
        })
        .collect();
    let sweep_sum: f32 = floored.iter().map(|(_, _, s)| *s).sum::<f32>().max(1.0);
    let scale = 360.0 / sweep_sum;
    let mut cursor = -90.0_f32;
    floored
        .into_iter()
        .map(|(kind, weight, sweep)| {
            let normalized = sweep * scale;
            let seg = ActivityRingSegment {
                kind: kind.to_string(),
                start_angle: cursor,
                sweep_angle: normalized,
                weight,
            };
            cursor += normalized;
            seg
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nythe_domain::entities::{RuleAction, RuleCondition};

    #[test]
    fn rule_catalog_and_labels_cover_all_entries() {
        let cat = rule_catalog_view();
        assert!(cat.condition_types.iter().any(|c| c.key == "destination"));
        assert_eq!(lookup_condition_label("sender"), "Sender email address");
        assert_eq!(lookup_match_label("contains"), "contains");
        assert_eq!(lookup_action_label("block"), "Block the email");
        assert!(lookup_unsubscribe_label(0).contains("Unsubscribe"));
        assert_eq!(lookup_condition_label("unknown_key"), "unknown_key");
    }

    #[test]
    fn dns_setup_cards_include_verification_mx_spf_dmarc_and_dkim() {
        let cfg = DnsConfig {
            verify: "tok123".into(),
            ..DnsConfig::default()
        };
        let cards = present_dns_setup_cards("mail.example.org", &cfg);
        assert!(cards.is_valid_hostname);
        assert!(cards.validation_error.is_none());
        assert!(cards
            .records
            .iter()
            .any(|r| r.record_type == "TXT" && r.value.contains("tok123")));
        assert!(cards
            .records
            .iter()
            .any(|r| r.record_type == "MX" && r.priority_label == "Priority 10"));
        assert!(cards.records.iter().any(|r| r.record_type == "CNAME"));

        let bad = present_dns_setup_cards("not a host!!", &cfg);
        assert!(!bad.is_valid_hostname);
        assert!(bad.validation_error.is_some());
    }

    #[test]
    fn rule_simulation_produces_human_readable_effects() {
        let rule = Rule {
            id: "r1".into(),
            created_at: String::new(),
            name: "Block promo".into(),
            order: 1,
            operator: "AND".into(),
            conditions: vec![RuleCondition {
                condition_type: "subject".into(),
                match_type: "contains".into(),
                values: vec!["SALE".into()],
            }],
            actions: vec![
                RuleAction {
                    action_type: "block".into(),
                    value: String::new(),
                },
                RuleAction {
                    action_type: "stop".into(),
                    value: String::new(),
                },
            ],
            forwards: true,
            replies: false,
            sends: false,
            active: true,
            applied: 0,
            last_applied_at: String::new(),
            invalid_recipients: false,
        };
        let sim = present_rule_simulation(
            &rule,
            &RuleSimulationInput {
                sender_email: "promo@shop.test".into(),
                sender_name: "Shop".into(),
                subject: "Flash SALE today".into(),
                alias_email: "shop@mailx.net".into(),
                alias_description: "Shopping".into(),
                is_mailing_list: true,
                has_attachments: false,
                alias_is_wildcard: false,
            },
        );
        assert!(sim.matched);
        assert!(sim.should_block);
        assert!(sim.stop_processing);
        assert_eq!(sim.effect_summaries.len(), 2);
    }

    #[test]
    fn security_posture_scores_baseline_protected_and_hardened() {
        let baseline = compute_security_posture(
            &UserAccount::default(),
            &AccountDefaults::default(),
            &[],
            &[],
            0,
        );
        assert_eq!(baseline.passed_count, 0);
        assert_eq!(baseline.headline, "Baseline");

        let account = UserAccount {
            totp_enabled: true,
            ..UserAccount::default()
        };
        let defaults = AccountDefaults {
            block_trackers: true,
            remove_header: true,
            ..AccountDefaults::default()
        };
        let posture = compute_security_posture(&account, &defaults, &[], &[], 1);
        assert_eq!(posture.passed_count, 4);
        assert_eq!(posture.total_count, 6);
        assert_eq!(posture.headline, "Protected");

        let pgp_rec = Recipient {
            id: "r1".into(),
            created_at: String::new(),
            email: "me@example.com".into(),
            is_active: true,
            pgp_key:
                "-----BEGIN PGP PUBLIC KEY BLOCK-----\nAAA\n-----END PGP PUBLIC KEY BLOCK-----"
                    .into(),
            pgp_enabled: true,
            pgp_inline: false,
        };
        let verified_dom = CustomDomain {
            id: "d1".into(),
            created_at: None,
            name: "priv.example".into(),
            description: String::new(),
            recipient: String::new(),
            from_name: String::new(),
            enabled: true,
            catch_all: false,
            create_alias: false,
            owner_verified_at: Some("2026-01-01".into()),
            mx_verified_at: Some("2026-01-01".into()),
            send_verified_at: Some("2026-01-01".into()),
        };
        let hardened =
            compute_security_posture(&account, &defaults, &[pgp_rec], &[verified_dom], 1);
        assert_eq!(hardened.score_pct, 100);
        assert_eq!(hardened.headline, "Hardened");
    }

    #[test]
    fn reverse_alias_wildcard_nato_qr_bounce_and_totp_presenters_work() {
        let rev = present_reverse_alias("alias@mailx.net", "bob@example.com");
        assert!(rev.ok);
        assert!(rev.address.contains("bob=example.com"));
        assert!(!present_reverse_alias("invalid", "bob@example.com").ok);

        let wc = present_wildcard_address("*.abc12345@mailx.net", "shop");
        assert!(wc.ok);
        assert_eq!(wc.address, "shop.abc12345@mailx.net");

        let pairs = present_nato_phonetic("a@1");
        assert_eq!(pairs.len(), 3);
        assert_eq!(pairs[0].word, "Alpha");

        let totp = present_totp_preview("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ", 59);
        assert!(totp.valid);
        assert_eq!(totp.code, "287082");
        assert_eq!(totp.remaining_secs, 1);

        let qr = present_qr_matrix("otpauth://totp/Nythe:ops@example.com?secret=GEZDGNBV");
        assert!(qr.ok);
        assert!(qr.width >= 21);

        let bounce = present_mta_bounce_analysis(
            "bounce",
            "bounced",
            "550 5.1.1 User unknown in virtual mailbox table",
            "mx.recipient.test",
            "",
        );
        assert!(bounce.is_permanent_failure);
        assert_eq!(bounce.smtp_code, "550");

        assert_eq!(present_random_suffix(8).len(), 8);
        assert!(present_validate_access_key("").is_some());
        let doc = present_totp_backup_codes_doc("ops@example.com", "AAAA-BBBB\nCCCC-DDDD");
        assert!(doc.contains("ops@example.com"));
        assert!(!present_pgp_inspection("not a key").ok);
    }

    #[test]
    fn grouped_int_and_activity_ring_segments_compute_accurately() {
        assert_eq!(format_grouped_int(0), "0");
        assert_eq!(format_grouped_int(999), "999");
        assert_eq!(format_grouped_int(1_234), "1,234");
        assert_eq!(format_grouped_int(12_345_678), "12,345,678");
        assert_eq!(format_grouped_int(-42_000), "-42,000");

        assert!(compute_activity_ring_segments(0, 0, 0, 0).is_empty());

        let single = compute_activity_ring_segments(10, 0, 0, 0);
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].kind, "forwards");
        assert!((single[0].sweep_angle - 360.0).abs() < 0.01);

        let multi = compute_activity_ring_segments(50, 25, 15, 10);
        assert_eq!(multi.len(), 4);
        assert!((multi[0].weight - 0.50).abs() < 0.001);
        assert!((multi[1].weight - 0.25).abs() < 0.001);
        assert!((multi[3].sweep_angle - 36.0).abs() < 0.01);
    }
}
