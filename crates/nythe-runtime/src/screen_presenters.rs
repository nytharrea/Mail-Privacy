//! Screen-level presentation engines, form validators, and domain-to-UI transformers
//! owned by Rust so native frontends (Android Compose, Desktop, CLI) stay pure renderers.

use crate::presenters::{
    format_grouped_int, lookup_action_label, lookup_condition_label, lookup_match_label,
    present_iso_date_short, present_mta_bounce_analysis, CatalogItemView, PgpInspectionView,
    SecurityPostureView,
};
use crate::skeleton::OverviewSnapshot;
use nythe_domain::catalog::{build_rule_catalog, format_iso_date_short};
use nythe_domain::entities::{
    BlocklistItem, DiagnosticLog, Recipient, Rule, RuleAction, RuleCondition,
};
use nythe_domain::models::{Alias, SubscriptionBanner};
use nythe_domain::theme::{
    resolve_semantic_colors, STATUS_ACTIVE_DARK, STATUS_ACTIVE_LIGHT, STATUS_DISABLED_DARK,
    STATUS_DISABLED_LIGHT,
};
use nythe_security::totp_engine::build_totp_otpauth_uri;
use std::collections::{HashMap, HashSet};

// ── Overview Command Center Presenter ──

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverviewBannerView {
    pub visible: bool,
    pub tone: String,
    pub title: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostureCheckTargetView {
    pub key: String,
    pub label: String,
    pub passed: bool,
    pub route_action: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrafficMetricItemView {
    pub label: String,
    pub value: String,
    pub pct_label: Option<String>,
    pub tone: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverviewTileView {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub icon_key: String,
    pub tone: String,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OverviewPresentationView {
    pub banner: OverviewBannerView,
    pub posture_score: u32,
    pub posture_sweep: f32,
    pub posture_tone: String,
    pub posture_headline: String,
    pub posture_subtitle: String,
    pub posture_checks: Vec<PostureCheckTargetView>,
    pub traffic_total_formatted: String,
    pub traffic_window_label: String,
    pub traffic_metrics: Vec<TrafficMetricItemView>,
    pub traffic_is_quiet_week: bool,
    pub fleet_tiles: Vec<OverviewTileView>,
    pub quick_create_subtitle: String,
    pub command_tiles: Vec<OverviewTileView>,
}

fn capitalize_first(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn present_overview_view(
    snapshot: &OverviewSnapshot,
    posture: &SecurityPostureView,
    default_domain: &str,
    default_format: &str,
    recipients_count: u32,
    custom_domains_count: u32,
    rules_count: u32,
    blocklist_count: u32,
    show_90d: bool,
    selected_day_idx: Option<i32>,
) -> OverviewPresentationView {
    let banner = match &snapshot.subscription_banner {
        SubscriptionBanner::GracePeriod { .. } => OverviewBannerView {
            visible: true,
            tone: "paused".into(),
            title: "Subscription in grace period".into(),
            subtitle: "Renew soon to keep creating new aliases.".into(),
        },
        SubscriptionBanner::LimitedAccess { .. } => OverviewBannerView {
            visible: true,
            tone: "error".into(),
            title: "Limited access mode".into(),
            subtitle: "New alias creation is disabled until subscription is renewed.".into(),
        },
        SubscriptionBanner::PendingDelete { .. } => OverviewBannerView {
            visible: true,
            tone: "error".into(),
            title: "Account scheduled for deletion".into(),
            subtitle: "Subscription was terminated. Review account status.".into(),
        },
        SubscriptionBanner::Outage => OverviewBannerView {
            visible: true,
            tone: "paused".into(),
            title: "Subscription sync delayed".into(),
            subtitle: "Billing verification is temporarily delayed; service remains active.".into(),
        },
        SubscriptionBanner::None => OverviewBannerView {
            visible: false,
            tone: "none".into(),
            title: String::new(),
            subtitle: String::new(),
        },
    };

    let score = (posture.score_pct as u32).min(100);
    let posture_tone = if score >= 80 {
        "forwarded"
    } else if score >= 50 {
        "relay"
    } else {
        "paused"
    }
    .to_string();
    let posture_sweep = ((score as f32) / 100.0).clamp(0.04, 1.0);
    let posture_headline = if posture.headline.trim().is_empty() {
        "Baseline".to_string()
    } else {
        posture.headline.clone()
    };
    let posture_subtitle = format!(
        "{} of {} protections active · @{}",
        posture.passed_count, posture.total_count, default_domain
    );
    let posture_checks = posture
        .checks
        .iter()
        .map(|c| {
            let route_action = match c.key.as_str() {
                "totp" | "passkey" => {
                    if snapshot.is_web_session {
                        "account"
                    } else {
                        "switch_web"
                    }
                }
                "trackers" | "header" => "settings",
                "pgp" | "domain" => "recipients",
                _ => "settings",
            }
            .to_string();
            PostureCheckTargetView {
                key: c.key.clone(),
                label: c.label.clone(),
                passed: c.passed,
                route_action,
            }
        })
        .collect();

    let use_90d = show_90d || !snapshot.is_web_session;
    let active_pt = selected_day_idx
        .filter(|i| *i >= 0)
        .and_then(|i| snapshot.daily_points.get(i as usize));
    let headline_total = if use_90d {
        snapshot.total_events_90d
    } else {
        snapshot.week_total_events
    };
    let traffic_window_label = if !snapshot.is_web_session {
        "cached total events".to_string()
    } else if let Some(pt) = active_pt {
        format!("{} · {} fwd · {} blk", pt.date_iso, pt.forwards, pt.blocks)
    } else if show_90d {
        "events in 90 days".to_string()
    } else {
        "events in 7 days".to_string()
    };

    let fwd_val = if use_90d {
        snapshot.forwards_90d
    } else {
        snapshot.week_forwards
    };
    let blk_val = if use_90d {
        snapshot.blocks_90d
    } else {
        snapshot.week_blocks
    };
    let out_val = if use_90d {
        snapshot.replies_90d.saturating_add(snapshot.sends_90d)
    } else {
        snapshot.week_replies.saturating_add(snapshot.week_sends)
    };
    let traffic_metrics = vec![
        TrafficMetricItemView {
            label: "Forwarded".into(),
            value: format_grouped_int(fwd_val as i64),
            pct_label: use_90d.then(|| format!("{}%", snapshot.delivered_rate_pct)),
            tone: "forwarded".into(),
        },
        TrafficMetricItemView {
            label: "Blocked".into(),
            value: format_grouped_int(blk_val as i64),
            pct_label: use_90d.then(|| format!("{}%", snapshot.blocked_rate_pct)),
            tone: "error".into(),
        },
        TrafficMetricItemView {
            label: "Outbound".into(),
            value: format_grouped_int(out_val as i64),
            pct_label: use_90d.then(|| format!("{}%", snapshot.outbound_rate_pct)),
            tone: "relay".into(),
        },
    ];

    let fleet_tiles = vec![
        OverviewTileView {
            key: "active".into(),
            title: "Active".into(),
            subtitle: "Receiving mail".into(),
            value: format_grouped_int(snapshot.active_aliases as i64),
            icon_key: "AtSign".into(),
            tone: "forwarded".into(),
            locked: false,
        },
        OverviewTileView {
            key: "pinned_only".into(),
            title: "Pinned".into(),
            subtitle: "Quick access".into(),
            value: format_grouped_int(snapshot.pinned_aliases as i64),
            icon_key: "Pin".into(),
            tone: "paused".into(),
            locked: false,
        },
        OverviewTileView {
            key: "wildcard_only".into(),
            title: "Wildcard".into(),
            subtitle: "On-the-fly prefix".into(),
            value: format_grouped_int(snapshot.wildcard_aliases as i64),
            icon_key: "Wildcard".into(),
            tone: "relay".into(),
            locked: false,
        },
        OverviewTileView {
            key: "inactive".into(),
            title: "Inactive".into(),
            subtitle: "Silenced & paused".into(),
            value: format_grouped_int(snapshot.inactive_aliases as i64),
            icon_key: "Pause".into(),
            tone: "muted".into(),
            locked: false,
        },
    ];

    let quick_create_subtitle =
        format!("@{} · {}", default_domain, capitalize_first(default_format));
    let command_tiles = vec![
        OverviewTileView {
            key: "trackers".into(),
            title: "Trackers Report".into(),
            subtitle: "Decode spy pixels".into(),
            value: String::new(),
            icon_key: "ShieldCheck".into(),
            tone: "forwarded".into(),
            locked: false,
        },
        OverviewTileView {
            key: "reverse_send".into(),
            title: "Reverse Send".into(),
            subtitle: "Reply from alias".into(),
            value: String::new(),
            icon_key: "Send".into(),
            tone: "relay".into(),
            locked: false,
        },
        OverviewTileView {
            key: "recipients".into(),
            title: "Recipients & DNS".into(),
            subtitle: if snapshot.is_web_session {
                format!("{recipients_count} inbox · {custom_domains_count} domains")
            } else {
                "Requires Web Session".into()
            },
            value: String::new(),
            icon_key: "Inbox".into(),
            tone: "paused".into(),
            locked: !snapshot.is_web_session,
        },
        OverviewTileView {
            key: "rules".into(),
            title: "Rules & Blocklist".into(),
            subtitle: if snapshot.is_web_session {
                format!("{rules_count} rules · {blocklist_count} blocked")
            } else {
                "Requires Web Session".into()
            },
            value: String::new(),
            icon_key: "SlidersHorizontal".into(),
            tone: "secondary".into(),
            locked: !snapshot.is_web_session,
        },
    ];

    OverviewPresentationView {
        banner,
        posture_score: score,
        posture_sweep,
        posture_tone,
        posture_headline,
        posture_subtitle,
        posture_checks,
        traffic_total_formatted: format_grouped_int(headline_total as i64),
        traffic_window_label,
        traffic_metrics,
        traffic_is_quiet_week: snapshot.is_web_session
            && !show_90d
            && snapshot.week_total_events == 0,
        fleet_tiles,
        quick_create_subtitle,
        command_tiles,
    }
}

// ── Rules & Blocklist Presenters + Draft Validator ──

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleCardView {
    pub badge: String,
    pub meta_line: String,
    pub condition_lines: Vec<String>,
    pub action_lines: Vec<String>,
    pub can_move_up: bool,
    pub can_move_down: bool,
    pub default_sim_subject: String,
    pub duplicate_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedRuleDraftView {
    pub valid: bool,
    pub name: String,
    pub operator: String,
    pub conditions: Vec<RuleCondition>,
    pub actions: Vec<RuleAction>,
}

pub fn present_rule_card(
    rule: &Rule,
    index: u32,
    total_rules: u32,
    recipients: &[Recipient],
    available_recipients: &[String],
) -> RuleCardView {
    let cat = build_rule_catalog();
    let bool_types: HashSet<&str> = cat
        .boolean_condition_types
        .iter()
        .map(String::as_str)
        .collect();
    let mut rec_lookup: HashMap<&str, &str> = HashMap::new();
    for r in recipients {
        if !r.id.trim().is_empty() {
            rec_lookup.insert(r.id.as_str(), r.email.as_str());
        }
        if !r.email.trim().is_empty() {
            rec_lookup.insert(r.email.as_str(), r.email.as_str());
        }
    }
    for email in available_recipients {
        rec_lookup.insert(email.as_str(), email.as_str());
    }

    let mut relays = Vec::with_capacity(3);
    if rule.forwards {
        relays.push("Forwards");
    }
    if rule.replies {
        relays.push("Replies");
    }
    if rule.sends {
        relays.push("Sends");
    }
    let meta_line = format!("Applied {}× · {}", rule.applied, relays.join(", "));

    let condition_lines = rule
        .conditions
        .iter()
        .enumerate()
        .map(|(c_idx, cond)| {
            let prefix = if c_idx == 0 {
                "IF"
            } else {
                rule.operator.as_str()
            };
            let mut line = format!("{prefix} {}", lookup_condition_label(&cond.condition_type));
            if !bool_types.contains(cond.condition_type.as_str()) {
                line.push_str(" · ");
                line.push_str(&lookup_match_label(&cond.match_type));
                if !cond.values.is_empty() {
                    line.push_str(&format!(" → \"{}\"", cond.values.join(", ")));
                }
            }
            line
        })
        .collect();

    let action_lines = rule
        .actions
        .iter()
        .map(|act| {
            let display_val = if act.action_type == "forward_to" {
                parse_csv_items(&act.value)
                    .into_iter()
                    .map(|id| {
                        rec_lookup
                            .get(id.as_str())
                            .copied()
                            .unwrap_or(id.as_str())
                            .to_string()
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                act.value.clone()
            };
            let mut line = format!("THEN {}", lookup_action_label(&act.action_type));
            if !display_val.trim().is_empty() && display_val != "true" {
                line.push_str(&format!(" → \"{display_val}\""));
            }
            line
        })
        .collect();

    let default_sim_subject = rule
        .conditions
        .iter()
        .find(|c| c.condition_type == "subject")
        .and_then(|c| c.values.first())
        .cloned()
        .unwrap_or_else(|| "Weekly Promotional Offer".to_string());

    let duplicate_name = if rule.name.trim().is_empty() {
        String::new()
    } else {
        let truncated: String = rule.name.chars().take(43).collect();
        format!("{} (copy)", truncated.trim_end())
    };

    RuleCardView {
        badge: format!("#{}", index + 1),
        meta_line,
        condition_lines,
        action_lines,
        can_move_up: index > 0,
        can_move_down: (index + 1) < total_rules,
        default_sim_subject,
        duplicate_name,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn validate_and_normalize_rule_draft(
    name: &str,
    operator: &str,
    forwards: bool,
    replies: bool,
    sends: bool,
    conditions: &[RuleCondition],
    actions: &[RuleAction],
    stop_processing: bool,
) -> NormalizedRuleDraftView {
    let cat = build_rule_catalog();
    let bool_types: HashSet<&str> = cat
        .boolean_condition_types
        .iter()
        .map(String::as_str)
        .collect();
    let text_types: HashSet<&str> = cat.text_value_actions.iter().map(String::as_str).collect();

    let clean_name = name.trim().to_string();
    let norm_op = if operator.trim().eq_ignore_ascii_case("OR") {
        "OR".to_string()
    } else {
        "AND".to_string()
    };

    let conds_valid = !conditions.is_empty()
        && conditions.iter().all(|c| {
            bool_types.contains(c.condition_type.as_str())
                || c.values.iter().any(|v| !v.trim().is_empty())
        });
    let acts_valid = !actions.is_empty()
        && actions.iter().all(|a| {
            let needs_value = matches!(
                a.action_type.as_str(),
                "replace_subject" | "set_display_name" | "forward_to"
            );
            !needs_value || !a.value.trim().is_empty()
        });
    let valid =
        !clean_name.is_empty() && (forwards || replies || sends) && conds_valid && acts_valid;

    let norm_conditions = conditions
        .iter()
        .map(|c| {
            let is_bool = bool_types.contains(c.condition_type.as_str());
            RuleCondition {
                condition_type: c.condition_type.clone(),
                match_type: if is_bool {
                    String::new()
                } else if c.match_type.trim().is_empty() {
                    "contains".to_string()
                } else {
                    c.match_type.clone()
                },
                values: if is_bool {
                    Vec::new()
                } else {
                    c.values
                        .iter()
                        .map(|v| v.trim().to_string())
                        .filter(|v| !v.is_empty())
                        .collect()
                },
            }
        })
        .collect();

    let mut norm_actions: Vec<RuleAction> = actions
        .iter()
        .map(|a| {
            let needs_val =
                text_types.contains(a.action_type.as_str()) || a.action_type == "forward_to";
            RuleAction {
                action_type: a.action_type.clone(),
                value: if needs_val {
                    a.value.trim().to_string()
                } else {
                    String::new()
                },
            }
        })
        .collect();

    if stop_processing && !norm_actions.iter().any(|a| a.action_type == "stop") {
        norm_actions.push(RuleAction {
            action_type: "stop".to_string(),
            value: String::new(),
        });
    }

    NormalizedRuleDraftView {
        valid,
        name: clean_name,
        operator: norm_op,
        conditions: norm_conditions,
        actions: norm_actions,
    }
}

pub fn present_blocklist_meta(item: &BlocklistItem) -> String {
    let kind = if item.item_type == "domain" {
        "Domain"
    } else {
        "Email Address"
    };
    if item.created_at.trim().is_empty() {
        format!("{kind} · Blocked: {}", item.blocked)
    } else {
        format!(
            "{kind} · Blocked: {} · {}",
            item.blocked,
            format_iso_date_short(&item.created_at)
        )
    }
}

pub fn present_verified_recipients(
    recipients: &[Recipient],
    available_recipients: &[String],
) -> Vec<CatalogItemView> {
    let real: Vec<CatalogItemView> = recipients
        .iter()
        .filter(|r| r.is_active && !r.id.starts_with("fallback_") && !r.id.starts_with("default_"))
        .map(|r| CatalogItemView {
            key: r.id.clone(),
            label: r.email.clone(),
        })
        .collect();
    if !real.is_empty() {
        real
    } else {
        available_recipients
            .iter()
            .map(|e| CatalogItemView {
                key: e.clone(),
                label: e.clone(),
            })
            .collect()
    }
}

// ── Recipients & Domains Presenters ──

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipientCardView {
    pub recipient: Recipient,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedDomainRowView {
    pub domain: String,
    pub title: String,
    pub description: String,
    pub is_selected: bool,
    pub alias_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipientPickerStateView {
    pub verified_emails: Vec<String>,
    pub pending_recipients: Vec<Recipient>,
    pub email_already_exists: bool,
}

pub fn present_recipient_picker_state(
    recipients: &[Recipient],
    available_recipients: &[String],
    new_email: &str,
) -> RecipientPickerStateView {
    let mut seen_lower = std::collections::HashSet::new();
    let mut verified_emails = Vec::new();
    for rec in recipients {
        let trimmed = rec.email.trim();
        if rec.is_active && !trimmed.is_empty() && seen_lower.insert(trimmed.to_ascii_lowercase()) {
            verified_emails.push(trimmed.to_string());
        }
    }
    for email in available_recipients {
        let trimmed = email.trim();
        if !trimmed.is_empty() && seen_lower.insert(trimmed.to_ascii_lowercase()) {
            verified_emails.push(trimmed.to_string());
        }
    }
    let pending_recipients: Vec<Recipient> = recipients
        .iter()
        .filter(|r| !r.is_active && !r.email.trim().is_empty())
        .cloned()
        .collect();

    let trimmed_new = new_email.trim();
    let email_already_exists = !trimmed_new.is_empty()
        && (verified_emails
            .iter()
            .any(|e| e.eq_ignore_ascii_case(trimmed_new))
            || pending_recipients
                .iter()
                .any(|r| r.email.trim().eq_ignore_ascii_case(trimmed_new)));

    RecipientPickerStateView {
        verified_emails,
        pending_recipients,
        email_already_exists,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipientsScreenView {
    pub items: Vec<RecipientCardView>,
    pub shared_domains: Vec<SharedDomainRowView>,
    pub footer_summary: String,
}

#[allow(clippy::too_many_arguments)]
pub fn present_recipients_screen(
    aliases: &[Alias],
    recipients: &[Recipient],
    available_recipients: &[String],
    default_recipient: &str,
    available_domains: &[String],
    default_domain: &str,
    custom_domains_count: u32,
    show_verified_only: bool,
) -> RecipientsScreenView {
    let base: Vec<Recipient> = if recipients.is_empty() {
        available_recipients
            .iter()
            .enumerate()
            .map(|(idx, email)| Recipient {
                id: format!("fallback_{idx}"),
                created_at: String::new(),
                email: email.clone(),
                is_active: true,
                pgp_key: String::new(),
                pgp_enabled: false,
                pgp_inline: false,
            })
            .collect()
    } else {
        recipients.to_vec()
    };

    let filtered: Vec<Recipient> = if show_verified_only {
        base.into_iter().filter(|r| r.is_active).collect()
    } else {
        base
    };

    let items: Vec<RecipientCardView> = filtered
        .iter()
        .map(|rec| {
            let rec_trimmed = rec.email.trim();
            let mut alias_count = 0u32;
            let mut forwards_count = 0i32;
            for alias in aliases {
                let matched = if alias.recipients.trim().is_empty() {
                    default_recipient
                        .split(',')
                        .any(|r| r.trim().eq_ignore_ascii_case(rec_trimmed))
                } else {
                    alias
                        .recipients
                        .split(',')
                        .any(|r| r.trim().eq_ignore_ascii_case(rec_trimmed))
                };
                if matched {
                    alias_count = alias_count.saturating_add(1);
                    let fwd = alias.stats.forwards.clamp(0, i32::MAX as i64) as i32;
                    forwards_count = forwards_count.saturating_add(fwd);
                }
            }
            let is_default = default_recipient.eq_ignore_ascii_case(&rec.email);
            let can_delete = !rec.id.starts_with("fallback_") && !rec.id.starts_with("default_");
            let has_pgp = rec.has_pgp_key();
            let icon_tone = if !rec.is_active {
                "error"
            } else if has_pgp && rec.pgp_enabled {
                "forwarded"
            } else if is_default {
                "primary"
            } else {
                "relay"
            }
            .to_string();
            let pgp_badge = if has_pgp {
                Some(
                    if rec.pgp_enabled {
                        if rec.pgp_inline {
                            "PGP/Inline"
                        } else {
                            "PGP/MIME"
                        }
                    } else {
                        "PGP Added"
                    }
                    .to_string(),
                )
            } else {
                None
            };
            let pgp_badge_tone = if rec.pgp_enabled {
                "relay"
            } else {
                "secondary"
            }
            .to_string();
            let fallback_candidates = filtered
                .iter()
                .filter(|other| other.email != rec.email && other.is_active)
                .map(|other| other.email.clone())
                .collect();

            RecipientCardView {
                recipient: rec.clone(),
                alias_count,
                forwards_count,
                stats_line: format!("{alias_count} aliases • {forwards_count} forwarded"),
                is_default,
                can_delete,
                icon_tone,
                pgp_badge,
                pgp_badge_tone,
                fallback_candidates,
            }
        })
        .collect();

    let shared_domains = available_domains
        .iter()
        .map(|dom| {
            let is_selected = dom == default_domain;
            let cnt = aliases
                .iter()
                .filter(|a| {
                    a.name
                        .split('@')
                        .nth(1)
                        .unwrap_or("mailx.net")
                        .eq_ignore_ascii_case(dom)
                })
                .count() as u32;
            SharedDomainRowView {
                domain: dom.clone(),
                title: format!("@{dom}"),
                description: if is_selected {
                    format!("Active default domain · {cnt} aliases")
                } else {
                    format!("{cnt} aliases · Tap to set as default")
                },
                is_selected,
                alias_count: cnt,
            }
        })
        .collect();

    let footer_summary = format!(
        "{} recipients, {} custom domains, {} available domains.",
        items.len(),
        custom_domains_count,
        available_domains.len()
    );

    RecipientsScreenView {
        items,
        shared_domains,
        footer_summary,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PgpSummaryBannerView {
    pub tone: String,
    pub title: String,
    pub detail: String,
    pub compact_line: String,
}

pub fn present_pgp_summary_banner(info: &PgpInspectionView) -> PgpSummaryBannerView {
    let tone = if info.ok && info.crc24_verified {
        "forwarded"
    } else if info.valid_armor {
        "paused"
    } else {
        "error"
    }
    .to_string();
    let title = if info.ok {
        "Rust RFC-4880 Inspector: Valid OpenPGP Key".to_string()
    } else {
        info.error
            .clone()
            .unwrap_or_else(|| "Invalid OpenPGP Armor".to_string())
    };
    let detail = if info.ok {
        format!(
            "{} · {} subkeys · {} packets",
            info.primary_algorithm_name, info.subkey_count, info.packet_count
        )
    } else {
        info.key_type_hint.clone()
    };
    let compact_line = if info.ok {
        format!(
            "RFC-4880 PGP: {} · {} subkey(s) · CRC24 {}",
            info.primary_algorithm_name,
            info.subkey_count,
            if info.crc24_verified { "OK" } else { "FAIL" }
        )
    } else {
        String::new()
    };
    PgpSummaryBannerView {
        tone,
        title,
        detail,
        compact_line,
    }
}

// ── Diagnostics, Settings, Alias & Utility Presenters ──

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticCardView {
    pub log_type_upper: String,
    pub classification: String,
    pub is_permanent_failure: bool,
    pub formatted_date: String,
    pub route_line: String,
    pub status_mta_line: String,
    pub guidance_line: String,
}

pub fn present_diagnostic_card(log: &DiagnosticLog) -> DiagnosticCardView {
    let bounce = present_mta_bounce_analysis(
        &log.log_type,
        &log.status,
        &log.message,
        &log.remote_mta,
        "",
    );
    let date_raw = if log.attempted_at.trim().is_empty() {
        &log.created_at
    } else {
        &log.attempted_at
    };
    let route_line = if log.from.trim().is_empty() && log.destination.trim().is_empty() {
        String::new()
    } else {
        format!("{} → {}", log.from, log.destination)
    };
    let status_mta_line = if log.remote_mta.trim().is_empty() && log.status.trim().is_empty() {
        String::new()
    } else {
        format!("Status: {} · MTA: {}", log.status, log.remote_mta)
    };
    let guidance_line = if bounce.recommended_action.trim().is_empty() {
        String::new()
    } else if bounce.enhanced_status.trim().is_empty() {
        bounce.recommended_action
    } else {
        format!(
            "RFC-3463 [{}]: {}",
            bounce.enhanced_status, bounce.recommended_action
        )
    };
    DiagnosticCardView {
        log_type_upper: log.log_type.to_ascii_uppercase(),
        classification: if bounce.classification.trim().is_empty() {
            "Diagnostic".to_string()
        } else {
            bounce.classification
        },
        is_permanent_failure: bounce.is_permanent_failure,
        formatted_date: present_iso_date_short(date_raw),
        route_line,
        status_mta_line,
        guidance_line,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasStatusView {
    pub dot_argb: u32,
    pub inline_tag: Option<String>,
    pub inline_tone: String,
}

/// Resolves the canonical status dot ARGB and inline semantic tag for an alias row.
#[allow(clippy::too_many_arguments)]
pub fn present_alias_status(
    enabled: bool,
    wildcard: bool,
    inbound: bool,
    deleted: bool,
    chip_kind: &str,
    chip_days_left: u32,
    is_dark: bool,
) -> AliasStatusView {
    let active_green = if is_dark {
        STATUS_ACTIVE_DARK
    } else {
        STATUS_ACTIVE_LIGHT
    };
    let disabled_red = if is_dark {
        STATUS_DISABLED_DARK
    } else {
        STATUS_DISABLED_LIGHT
    };
    let sem = resolve_semantic_colors(is_dark);
    let outline = if is_dark { 0xFF858D9B } else { 0xFF626A78 };

    if deleted || chip_kind == "deleted" {
        return AliasStatusView {
            dot_argb: outline,
            inline_tag: None,
            inline_tone: "outline".into(),
        };
    }

    match chip_kind {
        "broken_domain" => AliasStatusView {
            dot_argb: disabled_red,
            inline_tag: Some("DNS issue".into()),
            inline_tone: "error".into(),
        },
        "high_spam" => AliasStatusView {
            dot_argb: disabled_red,
            inline_tag: Some("High spam".into()),
            inline_tone: "error".into(),
        },
        "paused" => AliasStatusView {
            dot_argb: sem.paused,
            inline_tag: Some(if chip_days_left == 0 {
                "Paused".into()
            } else {
                format!("Paused {chip_days_left}d")
            }),
            inline_tone: "paused".into(),
        },
        "disabled" => AliasStatusView {
            dot_argb: disabled_red,
            inline_tag: None,
            inline_tone: "error".into(),
        },
        "wildcard" => AliasStatusView {
            dot_argb: if enabled { active_green } else { disabled_red },
            inline_tag: Some("Wildcard".into()),
            inline_tone: "lab".into(),
        },
        _ => {
            if !enabled {
                AliasStatusView {
                    dot_argb: disabled_red,
                    inline_tag: None,
                    inline_tone: "error".into(),
                }
            } else if wildcard {
                AliasStatusView {
                    dot_argb: active_green,
                    inline_tag: Some("Wildcard".into()),
                    inline_tone: "lab".into(),
                }
            } else if inbound {
                AliasStatusView {
                    dot_argb: active_green,
                    inline_tag: Some("Catch-all".into()),
                    inline_tone: "relay".into(),
                }
            } else {
                AliasStatusView {
                    dot_argb: active_green,
                    inline_tag: None,
                    inline_tone: "forwarded".into(),
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsLabelsView {
    pub dark_mode_label: String,
    pub motion_mode_label: String,
    pub mode_summary: String,
    pub session_footer: String,
}

pub fn present_settings_labels(
    dark_mode_mode: i32,
    expressive_motion: bool,
    reduced_motion: bool,
    is_web_session: bool,
    base_url: &str,
) -> SettingsLabelsView {
    let dark_mode_label = match dark_mode_mode {
        1 => "Dark",
        0 => "Light",
        _ => "System",
    }
    .to_string();
    let motion_mode_label = if reduced_motion {
        "Reduced"
    } else if expressive_motion {
        "Spring"
    } else {
        "Standard"
    }
    .to_string();
    let mode_summary = format!("{dark_mode_label} · {motion_mode_label}");
    let session_kind = if is_web_session {
        "Full Web Session"
    } else {
        "Access Key Lite"
    };
    let session_footer = format!("{session_kind} · {base_url}");
    SettingsLabelsView {
        dark_mode_label,
        motion_mode_label,
        mode_summary,
        session_footer,
    }
}

pub fn derive_user_initials(email: &str, default_recipient: &str, default_domain: &str) -> String {
    let source = if !email.trim().is_empty() {
        email.trim()
    } else if !default_recipient.trim().is_empty() {
        default_recipient.trim()
    } else {
        default_domain.trim()
    };
    source.chars().take(2).collect::<String>().to_uppercase()
}

pub fn active_standard_alias_names(aliases: &[Alias]) -> Vec<String> {
    aliases
        .iter()
        .filter(|a| {
            let deleted = a
                .deleted_at
                .as_ref()
                .and_then(|v| v.as_str())
                .map(|s| !s.trim().is_empty() && !s.eq_ignore_ascii_case("null"))
                .unwrap_or(false);
            a.enabled && !a.wildcard && !deleted
        })
        .map(|a| a.name.clone())
        .collect()
}

pub fn sanitize_wildcard_local_part(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_alphanumeric())
        .take(12)
        .collect()
}

pub fn parse_csv_items(csv: &str) -> Vec<String> {
    csv.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn toggle_csv_item(csv: &str, item: &str, keep_at_least_one: bool) -> String {
    let clean = item.trim();
    if clean.is_empty() {
        return parse_csv_items(csv).join(",");
    }
    let mut items = parse_csv_items(csv);
    if let Some(pos) = items.iter().position(|x| x == clean) {
        if !keep_at_least_one || items.len() > 1 {
            items.remove(pos);
        }
    } else {
        items.push(clean.to_string());
    }
    items.join(",")
}

pub fn present_totp_otpauth_uri(existing_uri: &str, account_email: &str, secret: &str) -> String {
    build_totp_otpauth_uri(existing_uri, account_email, secret, "Nythe")
}

pub fn present_dns_record_title(record_type: &str, priority_label: &str, host: &str) -> String {
    if priority_label.trim().is_empty() {
        format!("{record_type} · Host: {host}")
    } else {
        format!("{record_type} ({priority_label}) · Host: {host}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presenters::compute_security_posture;
    use crate::skeleton::compute_overview_snapshot;
    use nythe_domain::entities::{AccountDefaults, UserAccount};
    use nythe_domain::models::AliasStats;

    #[test]
    fn overview_presenter_formats_posture_traffic_fleet_and_tools() {
        let alias = Alias {
            id: "a1".into(),
            name: "quiet@mailx.net".into(),
            description: "Bank".into(),
            recipients: "me@example.com".into(),
            from_name: String::new(),
            enabled: true,
            pinned: true,
            wildcard: false,
            origin: 0,
            paused_until: None,
            created_at: None,
            updated_at: None,
            deleted_at: None,
            stats: AliasStats {
                forwards: 1200,
                blocks: 45,
                replies: 10,
                sends: 5,
            },
            is_custom_domain: false,
            is_domain_verified: Some(true),
            is_domain_enabled: true,
        };
        let snap =
            compute_overview_snapshot(&[alias], "", "", true, true, true, true, 1_794_960_000);
        let posture = compute_security_posture(
            &UserAccount {
                totp_enabled: true,
                ..UserAccount::default()
            },
            &AccountDefaults {
                block_trackers: true,
                remove_header: true,
                ..AccountDefaults::default()
            },
            &[],
            &[],
            1,
        );
        let view = present_overview_view(
            &snap,
            &posture,
            "mailx.net",
            "words",
            2,
            1,
            3,
            4,
            true,
            None,
        );
        assert_eq!(view.posture_tone, "relay");
        assert_eq!(view.traffic_total_formatted, "1,260");
        assert_eq!(view.traffic_window_label, "events in 90 days");
        assert_eq!(view.fleet_tiles.len(), 4);
        assert_eq!(view.command_tiles.len(), 4);
        assert_eq!(view.command_tiles[2].subtitle, "2 inbox · 1 domains");
        assert_eq!(view.quick_create_subtitle, "@mailx.net · Words");
    }

    #[test]
    fn rule_card_and_draft_validator_resolve_recipients_and_normalize() {
        let rec = Recipient {
            id: "rec_1".into(),
            created_at: String::new(),
            email: "me@proton.me".into(),
            is_active: true,
            pgp_key: String::new(),
            pgp_enabled: false,
            pgp_inline: false,
        };
        let rule = Rule {
            id: "r1".into(),
            created_at: String::new(),
            name: "Route VIP".into(),
            order: 0,
            operator: "AND".into(),
            conditions: vec![RuleCondition {
                condition_type: "subject".into(),
                match_type: "contains".into(),
                values: vec!["Invoice".into()],
            }],
            actions: vec![RuleAction {
                action_type: "forward_to".into(),
                value: "rec_1".into(),
            }],
            forwards: true,
            replies: false,
            sends: false,
            active: true,
            applied: 7,
            last_applied_at: String::new(),
            invalid_recipients: false,
        };
        let card = present_rule_card(&rule, 0, 2, &[rec], &[]);
        assert_eq!(card.badge, "#1");
        assert!(card.can_move_down && !card.can_move_up);
        assert!(card.action_lines[0].contains("me@proton.me"));
        assert_eq!(card.default_sim_subject, "Invoice");
        assert_eq!(card.duplicate_name, "Route VIP (copy)");

        let draft = validate_and_normalize_rule_draft(
            " My Rule ",
            "or",
            true,
            false,
            false,
            &[RuleCondition {
                condition_type: "is_mailing_list".into(),
                match_type: "contains".into(),
                values: vec!["ignored".into()],
            }],
            &[RuleAction {
                action_type: "block".into(),
                value: "unused".into(),
            }],
            true,
        );
        assert!(draft.valid);
        assert_eq!(draft.operator, "OR");
        assert!(draft.conditions[0].values.is_empty());
        assert_eq!(draft.actions.len(), 2);
        assert_eq!(draft.actions[1].action_type, "stop");
    }

    #[test]
    fn recipients_screen_and_helpers_work() {
        assert_eq!(derive_user_initials("ops@nythe.dev", "", "mailx.net"), "OP");
        assert_eq!(derive_user_initials("", "", "mailx.net"), "MA");
        assert_eq!(
            sanitize_wildcard_local_part("ab-c_1234567890xyz"),
            "abc123456789"
        );
        assert_eq!(toggle_csv_item("a@x.io,b@x.io", "a@x.io", true), "b@x.io");
        assert_eq!(toggle_csv_item("b@x.io", "b@x.io", true), "b@x.io");
        assert_eq!(toggle_csv_item("b@x.io", "c@x.io", true), "b@x.io,c@x.io");
        assert_eq!(
            present_dns_record_title("MX", "Priority 10", "@"),
            "MX (Priority 10) · Host: @"
        );
        let status = present_alias_status(true, false, false, false, "paused", 3, true);
        assert_eq!(status.inline_tag.as_deref(), Some("Paused 3d"));
    }
}
