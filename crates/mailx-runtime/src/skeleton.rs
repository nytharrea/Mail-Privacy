use mailx_domain::alias_engine::{compute_dashboard_metrics, row_for, AliasRow};
use mailx_domain::models::{
    Alias, AliasRequest, CsvImportPlan, CustomDomain, DailyStatPoint, SkeletonInfo,
    SubscriptionBanner, TelemetrySummary,
};
use mailx_domain::telemetry::{
    aggregate_user_stats_json, empty_seven_day_points, parse_subscription_banner_json,
};
use std::sync::{OnceLock, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
pub struct MailxSkeletonRuntime {
    pub last_alias_count: usize,
    pub last_sync_epoch_secs: u64,
}

static SKELETON_RUNTIME: OnceLock<RwLock<MailxSkeletonRuntime>> = OnceLock::new();

fn runtime_state() -> &'static RwLock<MailxSkeletonRuntime> {
    SKELETON_RUNTIME.get_or_init(|| RwLock::new(MailxSkeletonRuntime::default()))
}

pub fn get_skeleton_info() -> SkeletonInfo {
    SkeletonInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        engine: "Mailx Rust Native Application Runtime".to_string(),
        page_alignment_kb: 16,
        zeroize_memory_drop: true,
        ui_design_system: "Jetpack Compose Material 3 (Carbon Slate v3)".to_string(),
        icon_system: "Mailx Line (Pure VectorDrawable icons)".to_string(),
    }
}

pub fn filter_and_sort_aliases(
    aliases_json: &str,
    search_query: &str,
    selected_chip: &str,
    sort_field: &str,
    sort_descending: bool,
    pinned_first: bool,
) -> Result<Vec<serde_json::Value>, String> {
    let trimmed = aliases_json.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let raw_items: Vec<serde_json::Value> =
        serde_json::from_str(trimmed).map_err(|e| format!("Invalid aliases JSON array: {}", e))?;

    if let Ok(mut rt) = runtime_state().write() {
        rt.last_alias_count = raw_items.len();
        rt.last_sync_epoch_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
    }

    let spec = mailx_domain::alias_engine::AliasQuerySpec {
        chip_key: selected_chip.to_string(),
        search_query: search_query.to_string(),
        sort_field: sort_field.to_string(),
        sort_descending,
        pinned_first,
    };

    let mut filtered: Vec<(Alias, serde_json::Value)> = Vec::with_capacity(raw_items.len());
    for val in raw_items {
        let parsed: Alias = match serde_json::from_value(val.clone()) {
            Ok(a) => a,
            Err(_) => continue,
        };
        if mailx_domain::alias_engine::matches_chip_filter(&parsed, &spec.chip_key)
            && mailx_domain::alias_engine::matches_search_query(&parsed, &spec.search_query)
        {
            filtered.push((parsed, val));
        }
    }

    filtered.sort_by(|(a, _), (b, _)| mailx_domain::alias_engine::compare_aliases(a, b, &spec));
    Ok(filtered.into_iter().map(|(_, v)| v).collect())
}

fn anchor_epoch_days(reference_epoch_secs: i64) -> i64 {
    let now_secs = if reference_epoch_secs > 0 {
        reference_epoch_secs
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(1_794_960_000)
    };
    now_secs.div_euclid(86_400)
}

/// Computes the 7-day telemetry summary using the single canonical 0-indexed
/// `ivpn/mailx` `MessageType` parser in `mailx_domain::telemetry`.
pub fn compute_seven_day_telemetry(
    raw_stats_json: &str,
    aliases_json: &str,
    reference_epoch_secs: i64,
) -> Result<TelemetrySummary, String> {
    let aliases: Vec<Alias> = if aliases_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(aliases_json).unwrap_or_default()
    };
    Ok(compute_seven_day_telemetry_for_aliases(
        raw_stats_json,
        &aliases,
        reference_epoch_secs,
    ))
}

pub fn compute_seven_day_telemetry_for_aliases(
    raw_stats_json: &str,
    aliases: &[Alias],
    reference_epoch_secs: i64,
) -> TelemetrySummary {
    let today_days = anchor_epoch_days(reference_epoch_secs);
    let metrics = compute_dashboard_metrics(aliases);

    let (server_forwards, server_blocks, server_replies, server_sends, server_aliases, daily) =
        if !raw_stats_json.trim().is_empty() {
            match aggregate_user_stats_json(raw_stats_json, metrics.total_count, Some(today_days)) {
                Ok(agg) => (
                    agg.forwards as i64,
                    agg.blocks as i64,
                    agg.replies as i64,
                    agg.sends as i64,
                    agg.aliases,
                    agg.daily_points,
                ),
                Err(_) => (
                    0,
                    0,
                    0,
                    0,
                    metrics.total_count,
                    empty_seven_day_points(Some(today_days)),
                ),
            }
        } else {
            (
                0,
                0,
                0,
                0,
                metrics.total_count,
                empty_seven_day_points(Some(today_days)),
            )
        };

    let daily_points = daily
        .into_iter()
        .map(|pt| DailyStatPoint {
            date_iso: pt.date_iso,
            label: pt.label,
            forwards: pt.forwards as i64,
            replies: pt.replies as i64,
            sends: pt.sends as i64,
            blocks: pt.blocks as i64,
            fail_bounces: pt.fail_bounces as i64,
        })
        .collect();

    TelemetrySummary {
        forwards: metrics.total_forwards.max(server_forwards),
        blocks: metrics.total_blocks.max(server_blocks),
        replies: metrics.total_replies.max(server_replies),
        sends: metrics.total_sends.max(server_sends),
        aliases: metrics.total_count.max(server_aliases),
        active_aliases: metrics.active_count,
        inactive_aliases: metrics.inactive_count,
        pinned_aliases: metrics.pinned_count,
        wildcard_aliases: metrics.wildcard_count,
        deleted_aliases: metrics.deleted_count,
        daily_points,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
    pub daily_points: Vec<DailyStatPoint>,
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

#[allow(clippy::too_many_arguments)]
pub fn compute_overview_snapshot(
    aliases: &[Alias],
    raw_stats_json: &str,
    raw_subscription_json: &str,
    is_web_session: bool,
    trackers_blocked: bool,
    pgp_active: bool,
    header_stripped: bool,
    now_unix: i64,
) -> OverviewSnapshot {
    let summary = compute_seven_day_telemetry_for_aliases(raw_stats_json, aliases, now_unix);
    let metrics = compute_dashboard_metrics(aliases);
    let subscription_banner = parse_subscription_banner_json(raw_subscription_json);
    let can_create_alias = !matches!(
        subscription_banner,
        SubscriptionBanner::LimitedAccess { .. } | SubscriptionBanner::PendingDelete { .. }
    );

    let forwards_90d = summary.forwards.max(0) as u64;
    let blocks_90d = summary.blocks.max(0) as u64;
    let replies_90d = summary.replies.max(0) as u64;
    let sends_90d = summary.sends.max(0) as u64;
    let outbound_90d = replies_90d.saturating_add(sends_90d);
    let total_events_90d = forwards_90d
        .saturating_add(blocks_90d)
        .saturating_add(outbound_90d);

    let pct = |count: u64| -> u8 {
        count
            .saturating_mul(100)
            .saturating_add(total_events_90d / 2)
            .checked_div(total_events_90d)
            .unwrap_or(0)
            .min(100) as u8
    };
    let delivered_rate_pct = pct(forwards_90d);
    let blocked_rate_pct = pct(blocks_90d);
    let outbound_rate_pct = pct(outbound_90d);

    let mut week_forwards = 0u64;
    let mut week_blocks = 0u64;
    let mut week_replies = 0u64;
    let mut week_sends = 0u64;
    for pt in &summary.daily_points {
        week_forwards = week_forwards.saturating_add(pt.forwards.max(0) as u64);
        week_blocks = week_blocks.saturating_add(pt.blocks.max(0) as u64);
        week_replies = week_replies.saturating_add(pt.replies.max(0) as u64);
        week_sends = week_sends.saturating_add(pt.sends.max(0) as u64);
    }
    let week_total_events = week_forwards
        .saturating_add(week_blocks)
        .saturating_add(week_replies)
        .saturating_add(week_sends);

    let spotlight_rows = metrics
        .spotlight_ids
        .iter()
        .filter_map(|id| aliases.iter().find(|a| &a.id == id))
        .map(|a| row_for(a, now_unix))
        .collect();

    OverviewSnapshot {
        is_web_session,
        total_events_90d,
        forwards_90d,
        blocks_90d,
        replies_90d,
        sends_90d,
        delivered_rate_pct,
        blocked_rate_pct,
        outbound_rate_pct,
        total_aliases: summary.aliases.min(u32::MAX as usize) as u32,
        active_aliases: metrics.active_count.min(u32::MAX as usize) as u32,
        inactive_aliases: metrics.inactive_count.min(u32::MAX as usize) as u32,
        pinned_aliases: metrics.pinned_count.min(u32::MAX as usize) as u32,
        wildcard_aliases: metrics.wildcard_count.min(u32::MAX as usize) as u32,
        high_spam_aliases: metrics.high_spam_count.min(u32::MAX as usize) as u32,
        broken_domain_aliases: metrics.broken_domain_count.min(u32::MAX as usize) as u32,
        daily_points: summary.daily_points,
        week_total_events,
        week_forwards,
        week_blocks,
        week_replies,
        week_sends,
        trackers_blocked,
        pgp_active,
        header_stripped,
        subscription_banner,
        can_create_alias,
        spotlight_rows,
    }
}

pub fn format_aliases_csv_export(aliases_json: &str) -> Result<String, String> {
    let aliases: Vec<Alias> = if aliases_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(aliases_json).map_err(|e| format!("Invalid aliases JSON: {}", e))?
    };

    let mut out = String::from("alias,description,enabled,recipients\n");
    for a in aliases {
        let clean_desc = a.description.replace(',', " ").replace(['\r', '\n'], " ");
        let clean_rec = a.recipients.replace(',', " ").replace(['\r', '\n'], " ");
        out.push_str(&format!(
            "{},{},{},{}\n",
            a.name.trim(),
            clean_desc.trim(),
            a.enabled,
            clean_rec.trim()
        ));
    }
    Ok(out)
}

pub fn parse_aliases_csv_import(
    csv_text: &str,
    custom_domains_json: &str,
    default_recipient: &str,
) -> Result<CsvImportPlan, String> {
    let custom_domains: Vec<CustomDomain> = if custom_domains_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(custom_domains_json).unwrap_or_default()
    };

    let lines: Vec<&str> = csv_text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();

    if lines.is_empty() {
        return Ok(CsvImportPlan {
            requests: Vec::new(),
            skipped: 0,
        });
    }

    let start_idx = if lines[0].to_ascii_lowercase().starts_with("alias,") {
        1
    } else {
        0
    };

    let mut requests = Vec::new();
    let mut skipped = 0usize;

    for line in lines.into_iter().skip(start_idx).take(500) {
        let cols: Vec<&str> = line.split(',').collect();
        if cols.len() < 4 {
            skipped += 1;
            continue;
        }

        let full_alias = cols[0].trim();
        let description = cols[1].trim().to_string();
        let enabled = cols[2].trim().eq_ignore_ascii_case("true");
        let joined_rec = cols[3..]
            .join(",")
            .trim()
            .replace(' ', ",")
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(",");

        let recipients = if joined_rec.is_empty() {
            default_recipient.trim().to_string()
        } else {
            joined_rec
        };

        let Some((local_part, domain_name)) = full_alias.split_once('@') else {
            skipped += 1;
            continue;
        };

        if local_part.trim().is_empty()
            || domain_name.trim().is_empty()
            || recipients.trim().is_empty()
        {
            skipped += 1;
            continue;
        }

        let resolved_domain = custom_domains
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(domain_name.trim()))
            .and_then(|d| {
                if d.id.trim().is_empty() {
                    None
                } else {
                    Some(d.id.clone())
                }
            })
            .unwrap_or_else(|| domain_name.trim().to_string());

        requests.push(AliasRequest {
            description,
            enabled,
            recipients,
            from_name: String::new(),
            format: "custom".to_string(),
            domain: resolved_domain,
            wildcard_local_part: None,
            wildcard_delimiter: None,
            local_part: Some(local_part.trim().to_string()),
        });
    }

    Ok(CsvImportPlan { requests, skipped })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackersReportSnapshot {
    pub total: u32,
    pub high_severity_count: u32,
    pub pixel_beacon_count: u32,
    pub link_redirect_count: u32,
    pub unique_domains: Vec<String>,
    pub findings: Vec<mailx_domain::tracker_db::EnrichedTrackerFinding>,
}

pub fn decode_trackers_snapshot(url_or_fragment: &str) -> Result<TrackersReportSnapshot, String> {
    let report = mailx_utils::decode_trackers_report(url_or_fragment)?;
    let audit = mailx_domain::tracker_db::audit_trackers_report(&report);
    Ok(TrackersReportSnapshot {
        total: report.total.min(u32::MAX as usize) as u32,
        high_severity_count: audit.high_severity_count.min(u32::MAX as usize) as u32,
        pixel_beacon_count: audit.pixel_beacon_count.min(u32::MAX as usize) as u32,
        link_redirect_count: audit.link_redirect_count.min(u32::MAX as usize) as u32,
        unique_domains: audit.unique_domains,
        findings: audit.findings,
    })
}

pub fn decode_and_audit_trackers(url_or_fragment: &str) -> Result<serde_json::Value, String> {
    let report = mailx_utils::decode_trackers_report(url_or_fragment)?;
    let audit = mailx_domain::tracker_db::audit_trackers_report(&report);
    Ok(serde_json::json!({
        "total": report.total,
        "trackers": report.trackers,
        "high_severity_count": audit.high_severity_count,
        "pixel_beacon_count": audit.pixel_beacon_count,
        "link_redirect_count": audit.link_redirect_count,
        "unique_domains": audit.unique_domains,
        "enriched_findings": audit.findings
    }))
}

pub fn inspect_openpgp_key_armor(armored_key: &str) -> serde_json::Value {
    let armor_summary = mailx_security::dns_security::inspect_pgp_public_key_armor(armored_key);
    match mailx_security::pgp_inspector::parse_openpgp_armored_public_key(armored_key) {
        Ok(packet_meta) => serde_json::json!({
            "valid_armor": packet_meta.valid_armor && armor_summary.is_valid_armor,
            "crc24_verified": packet_meta.crc24_verified,
            "algorithm_id": packet_meta.primary_algorithm_id,
            "algorithm_name": packet_meta.primary_algorithm_name,
            "created_timestamp": packet_meta.creation_timestamp_unix,
            "user_ids": packet_meta.user_ids,
            "subkey_count": packet_meta.subkey_count,
            "signature_count": packet_meta.signature_count,
            "packet_count": packet_meta.packets.len(),
            "base64_body_bytes": armor_summary.base64_body_bytes,
            "crc24_checksum": armor_summary.crc24_checksum,
            "summary": format!(
                "{} • {} packet(s) • CRC24 {}",
                packet_meta.primary_algorithm_name,
                packet_meta.packets.len(),
                if packet_meta.crc24_verified { "Verified" } else { "Unverified" }
            )
        }),
        Err(err) => serde_json::json!({
            "valid_armor": armor_summary.is_valid_armor,
            "crc24_verified": false,
            "algorithm_id": 0,
            "algorithm_name": armor_summary.key_type_hint,
            "created_timestamp": 0,
            "user_ids": Vec::<String>::new(),
            "subkey_count": 0,
            "signature_count": 0,
            "packet_count": 0,
            "base64_body_bytes": armor_summary.base64_body_bytes,
            "crc24_checksum": armor_summary.crc24_checksum,
            "summary": err
        }),
    }
}

pub fn simulate_rule_evaluation(
    rule_json: &str,
    email_context_json: &str,
) -> Result<serde_json::Value, String> {
    let rule: mailx_security::rules_engine::MailxRuleSpec =
        serde_json::from_str(rule_json).map_err(|e| format!("Invalid rule JSON: {}", e))?;
    let ctx: mailx_security::rules_engine::SimulatedEmailContext =
        serde_json::from_str(email_context_json)
            .map_err(|e| format!("Invalid simulated email context JSON: {}", e))?;
    let res = mailx_security::rules_engine::evaluate_rule(&rule, &ctx);
    serde_json::to_value(res).map_err(|e| e.to_string())
}

pub fn analyze_mta_bounce_log(
    _log_type: &str,
    status_text: &str,
    message_text: &str,
    remote_mta: &str,
    raw_bounce: &str,
) -> serde_json::Value {
    let combined_msg = if raw_bounce.trim().is_empty() {
        message_text.to_string()
    } else {
        format!("{} {}", message_text, raw_bounce)
    };
    let analysis = mailx_security::mta_diagnostics::analyze_mta_diagnostic_log(
        status_text,
        &combined_msg,
        remote_mta,
    );
    serde_json::to_value(analysis).unwrap_or_else(|_| serde_json::json!({}))
}

pub fn generate_totp_token(
    base32_secret: &str,
    unix_seconds: u64,
) -> Result<serde_json::Value, String> {
    let ts = if unix_seconds > 0 {
        unix_seconds
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    };
    let snap = mailx_security::totp_engine::generate_totp_code_at(base32_secret, ts, 30, 6)?;
    serde_json::to_value(snap).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rust_skeleton_filter_and_sort() {
        let sample = r#"[
            {"id":"1","name":"beta@mailx.net","enabled":true,"pinned":false,"wildcard":false,"description":"Shopping","recipients":"me@proton.me","stats":{"forwards":5,"blocks":1,"replies":0,"sends":0},"created_at":"2026-11-10T10:00:00Z"},
            {"id":"2","name":"alpha@mailx.net","enabled":true,"pinned":true,"wildcard":false,"description":"Work","recipients":"me@proton.me","stats":{"forwards":2,"blocks":0,"replies":1,"sends":0},"created_at":"2026-11-09T10:00:00Z"},
            {"id":"3","name":"*.wild@mailx.net","enabled":false,"pinned":false,"wildcard":true,"description":"Wild","recipients":"me@proton.me","stats":{"forwards":12,"blocks":4,"replies":0,"sends":0},"created_at":"2026-11-11T10:00:00Z"}
        ]"#;

        let all_pinned_first =
            filter_and_sort_aliases(sample, "", "active_inactive", "forwards", true, true).unwrap();
        assert_eq!(all_pinned_first.len(), 3);
        assert_eq!(all_pinned_first[0]["id"], "2");
        assert_eq!(all_pinned_first[1]["id"], "3");

        let only_wildcard =
            filter_and_sort_aliases(sample, "", "wildcard_only", "name", false, false).unwrap();
        assert_eq!(only_wildcard.len(), 1);
        assert_eq!(only_wildcard[0]["id"], "3");
    }

    #[test]
    fn test_rust_skeleton_seven_day_telemetry_zero_indexed() {
        // Official ivpn/mailx 0-indexed MessageType:
        // 0 = Forward, 1 = Block, 2 = Reply, 3 = Send, 4 = FailBounce
        let stats_json = r#"{"forwards":10,"blocks":3,"replies":1,"sends":2,"aliases":2,"messages":[
            {"created_at":"2026-11-17T12:00:00Z","type":0},
            {"created_at":"2026-11-17T12:15:00Z","type":0},
            {"created_at":"2026-11-17T13:00:00Z","type":1},
            {"created_at":"2026-11-17T14:00:00Z","type":2},
            {"created_at":"2026-11-17T15:00:00Z","type":3},
            {"created_at":"2026-11-17T16:00:00Z","type":4}
        ]}"#;
        let aliases_json = r#"[{"id":"1","name":"a@mailx.net","enabled":true,"pinned":true,"wildcard":false,"stats":{"forwards":12,"blocks":3,"replies":1,"sends":2}}]"#;
        let summary = compute_seven_day_telemetry(stats_json, aliases_json, 1_794_916_800).unwrap();
        assert_eq!(summary.forwards, 12);
        assert_eq!(summary.blocks, 3);
        assert_eq!(summary.active_aliases, 1);
        assert_eq!(summary.pinned_aliases, 1);
        assert_eq!(summary.daily_points.len(), 7);
        let last = summary.daily_points.last().unwrap();
        assert_eq!(last.date_iso, "2026-11-17");
        assert_eq!(last.forwards, 2);
        assert_eq!(last.blocks, 1);
        assert_eq!(last.replies, 1);
        assert_eq!(last.sends, 1);
        assert_eq!(last.fail_bounces, 1);
    }

    #[test]
    fn test_compute_overview_snapshot_combines_stats_sub_and_spotlight() {
        let aliases: Vec<Alias> = serde_json::from_str(
            r#"[
                {"id":"1","name":"github@mailx.net","description":"GitHub","enabled":true,"pinned":true,"wildcard":false,"stats":{"forwards":80,"blocks":10,"replies":5,"sends":5}},
                {"id":"2","name":"spam@mailx.net","description":"Forum","enabled":true,"pinned":false,"wildcard":false,"stats":{"forwards":2,"blocks":8,"replies":0,"sends":0}}
            ]"#,
        )
        .unwrap();
        let stats_json = r#"{"forwards":82,"blocks":18,"replies":5,"sends":5,"aliases":2,"messages":[{"created_at":"2026-11-17T12:00:00Z","type":0},{"created_at":"2026-11-17T13:00:00Z","type":1}]}"#;
        let sub_json = r#"{"status":"limited_access","active_until":"2026-11-10T00:00:00Z"}"#;

        let snap = compute_overview_snapshot(
            &aliases,
            stats_json,
            sub_json,
            true,
            true,
            true,
            true,
            1_794_916_800,
        );
        assert_eq!(snap.total_events_90d, 110);
        assert_eq!(snap.week_forwards, 1);
        assert_eq!(snap.week_blocks, 1);
        assert_eq!(snap.week_total_events, 2);
        assert_eq!(snap.high_spam_aliases, 1);
        assert!(!snap.can_create_alias);
        assert_eq!(
            snap.subscription_banner,
            SubscriptionBanner::LimitedAccess {
                active_until: "2026-11-10T00:00:00Z".into()
            }
        );
        assert_eq!(snap.spotlight_rows.len(), 2);
        assert_eq!(snap.spotlight_rows[0].id, "1");
    }

    #[test]
    fn test_rust_skeleton_csv_export_and_import() {
        let aliases_json = r#"[{"id":"1","name":"shop@mydomain.com","description":"Online, Shop","enabled":true,"recipients":"me@proton.me"}]"#;
        let csv = format_aliases_csv_export(aliases_json).unwrap();
        assert!(csv.contains("shop@mydomain.com,Online  Shop,true,me@proton.me"));

        let domains_json = r#"[{"id":"dom_123","name":"mydomain.com","enabled":true}]"#;
        let plan = parse_aliases_csv_import(&csv, domains_json, "fallback@proton.me").unwrap();
        assert_eq!(plan.requests.len(), 1);
        assert_eq!(plan.requests[0].domain, "dom_123");
        assert_eq!(plan.requests[0].local_part.as_deref(), Some("shop"));
    }

    #[test]
    fn test_rule_simulation_and_trackers_snapshot() {
        let rule_json = r#"{"id":"r1","name":"Block Spam","operator":"AND","forwards":true,"replies":false,"sends":false,"active":true,"conditions":[{"type":"subject","match":"contains","values":["crypto"]}],"actions":[{"type":"block","value":""}]}"#;
        let email_ctx = r#"{"sender":"promo@spam.io","sender_name":"Spam","subject":"Free Crypto Giveaway","alias":"a@mailx.net","alias_description":"","destination":"me@proton.me","is_mailing_list":true,"has_attachments":false,"alias_is_wildcard":false,"relay_type":"forwards"}"#;
        let sim = simulate_rule_evaluation(rule_json, email_ctx).unwrap();
        assert_eq!(sim["matched"], true);
        assert_eq!(sim["should_block"], true);

        let encoded = "eyJuIjoyLCJ0IjpbeyJkIjoidHJhY2suZXhhbXBsZS5jb20iLCJlIjoiaW1nIiwiciI6ImRvbWFpbiJ9LHsiZCI6Im1haWxjaGltcC5jb20iLCJlIjoiaW1nIiwiciI6InRpbnkifV19";
        let snap =
            decode_trackers_snapshot(&format!("https://mailx.net/trackers-report#{encoded}"))
                .unwrap();
        assert_eq!(snap.total, 2);
        assert_eq!(snap.findings.len(), 2);
    }
}
