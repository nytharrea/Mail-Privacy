use crate::models::SubscriptionBanner;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Official `ivpn/mailx` `model.MessageType` enum (0-indexed).
/// Reference: `api/internal/model/message.go`:
/// Forward = 0, Block = 1, Reply = 2, Send = 3, FailBounce = 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i64)]
pub enum MessageType {
    Forward = 0,
    Block = 1,
    Reply = 2,
    Send = 3,
    FailBounce = 4,
}

impl MessageType {
    pub fn from_api_code(code: i64) -> Option<Self> {
        match code {
            0 => Some(Self::Forward),
            1 => Some(Self::Block),
            2 => Some(Self::Reply),
            3 => Some(Self::Send),
            4 => Some(Self::FailBounce),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyStatPoint {
    pub date_iso: String,
    pub label: String,
    pub forwards: usize,
    pub blocks: usize,
    pub replies: usize,
    pub sends: usize,
    pub fail_bounces: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AggregatedUserStats {
    pub forwards: usize,
    pub blocks: usize,
    pub replies: usize,
    pub sends: usize,
    pub aliases: usize,
    pub daily_points: Vec<DailyStatPoint>,
}

pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64 + era * 400) as i32;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m, d)
}

pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = year as i64 - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u32;
    let m = month;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i64 - 719468
}

pub fn current_utc_epoch_days() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86_400) as i64)
        .unwrap_or_else(|_| days_from_civil(2026, 11, 17))
}

pub fn format_iso_date_yyyy_mm_dd(year: i32, month: u32, day: u32) -> String {
    format!("{:04}-{:02}-{:02}", year, month, day)
}

pub fn format_short_dd_mm(month: u32, day: u32) -> String {
    format!("{:02}.{:02}", day, month)
}

pub fn extract_iso_date_prefix(raw_timestamp: &str) -> Option<String> {
    let trimmed = raw_timestamp.trim();
    if trimmed.len() < 10 {
        return None;
    }
    let prefix = &trimmed[..10];
    let bytes = prefix.as_bytes();
    if bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[0..4].iter().all(|b| b.is_ascii_digit())
        && bytes[5..7].iter().all(|b| b.is_ascii_digit())
        && bytes[8..10].iter().all(|b| b.is_ascii_digit())
    {
        Some(prefix.to_string())
    } else {
        None
    }
}

pub fn empty_seven_day_points(anchor_epoch_days: Option<i64>) -> Vec<DailyStatPoint> {
    let today_days = anchor_epoch_days.unwrap_or_else(current_utc_epoch_days);
    let mut points = Vec::with_capacity(7);
    for offset in (0..=6).rev() {
        let day_num = today_days - offset;
        let (y, m, d) = civil_from_days(day_num);
        points.push(DailyStatPoint {
            date_iso: format_iso_date_yyyy_mm_dd(y, m, d),
            label: format_short_dd_mm(m, d),
            forwards: 0,
            blocks: 0,
            replies: 0,
            sends: 0,
            fail_bounces: 0,
            total: 0,
        });
    }
    points
}

pub fn aggregate_user_stats_json(
    raw_stats_json: &str,
    fallback_alias_count: usize,
    anchor_epoch_days: Option<i64>,
) -> Result<AggregatedUserStats, String> {
    let root: serde_json::Value = serde_json::from_str(raw_stats_json)
        .map_err(|e| format!("Invalid user stats JSON: {}", e))?;

    let data = root.get("data").unwrap_or(&root);
    let mut daily_points = empty_seven_day_points(anchor_epoch_days);

    if let Some(messages) = data.get("messages").and_then(|v| v.as_array()) {
        for msg in messages {
            let created_at = msg
                .get("created_at")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let Some(msg_type) = msg
                .get("type")
                .and_then(|v| v.as_i64())
                .and_then(MessageType::from_api_code)
            else {
                continue;
            };
            if let Some(day_iso) = extract_iso_date_prefix(created_at) {
                if let Some(point) = daily_points.iter_mut().find(|p| p.date_iso == day_iso) {
                    match msg_type {
                        MessageType::Forward => point.forwards += 1,
                        MessageType::Block => point.blocks += 1,
                        MessageType::Reply => point.replies += 1,
                        MessageType::Send => point.sends += 1,
                        MessageType::FailBounce => point.fail_bounces += 1,
                    }
                    point.total = point.forwards + point.blocks + point.replies + point.sends;
                }
            }
        }
    }

    let forwards = data.get("forwards").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let blocks = data.get("blocks").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let replies = data.get("replies").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let sends = data.get("sends").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let aliases = data
        .get("aliases")
        .and_then(|v| v.as_u64())
        .map(|v| v as usize)
        .unwrap_or(fallback_alias_count);

    Ok(AggregatedUserStats {
        forwards,
        blocks,
        replies,
        sends,
        aliases,
        daily_points,
    })
}

/// Parses `GET /v1/sub` into a typed `SubscriptionBanner` matching upstream
/// `ivpn/mailx/api/internal/model/subscription.go`.
pub fn parse_subscription_banner_json(raw_sub_json: &str) -> SubscriptionBanner {
    let trimmed = raw_sub_json.trim();
    if trimmed.is_empty() {
        return SubscriptionBanner::None;
    }
    let Ok(root) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return SubscriptionBanner::None;
    };
    let data = root.get("data").unwrap_or(&root);
    let status = data
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let outage = data
        .get("outage")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let terminated = data
        .get("terminated")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let active_until = data
        .get("active_until")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let terminated_at = data
        .get("terminated_at")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if terminated || status == "pending_delete" {
        return SubscriptionBanner::PendingDelete { terminated_at };
    }
    if status == "limited_access" {
        return SubscriptionBanner::LimitedAccess { active_until };
    }
    if outage {
        return SubscriptionBanner::Outage;
    }
    if status == "grace_period" {
        return SubscriptionBanner::GracePeriod { active_until };
    }
    SubscriptionBanner::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_civil_calendar_roundtrip() {
        let days = days_from_civil(2026, 11, 17);
        let (y, m, d) = civil_from_days(days);
        assert_eq!((y, m, d), (2026, 11, 17));
    }

    #[test]
    fn test_aggregate_user_stats_uses_upstream_zero_indexed_message_types() {
        let anchor = days_from_civil(2026, 11, 17);
        // Official ivpn/mailx model/message.go:
        // 0=Forward, 1=Block, 2=Reply, 3=Send, 4=FailBounce
        let sample = r#"{
            "forwards": 42,
            "blocks": 9,
            "replies": 4,
            "sends": 2,
            "aliases": 15,
            "messages": [
                {"created_at": "2026-11-17T08:30:00Z", "type": 0},
                {"created_at": "2026-11-17T08:45:00Z", "type": 0},
                {"created_at": "2026-11-17T09:15:00Z", "type": 1},
                {"created_at": "2026-11-17T10:00:00Z", "type": 2},
                {"created_at": "2026-11-17T11:00:00Z", "type": 3},
                {"created_at": "2026-11-17T12:00:00Z", "type": 4},
                {"created_at": "2026-11-17T13:00:00Z", "type": 99},
                {"created_at": "2026-11-17T14:00:00Z"},
                {"created_at": "2026-11-16T19:00:00Z", "type": 2}
            ]
        }"#;
        let stats = aggregate_user_stats_json(sample, 10, Some(anchor)).unwrap();
        assert_eq!(stats.forwards, 42);
        assert_eq!(stats.blocks, 9);
        assert_eq!(stats.replies, 4);
        assert_eq!(stats.sends, 2);
        assert_eq!(stats.daily_points.len(), 7);

        let today = stats.daily_points.last().unwrap();
        assert_eq!(today.date_iso, "2026-11-17");
        assert_eq!(today.label, "17.11");
        assert_eq!(today.forwards, 2);
        assert_eq!(today.blocks, 1);
        assert_eq!(today.replies, 1);
        assert_eq!(today.sends, 1);
        assert_eq!(today.fail_bounces, 1);
        assert_eq!(today.total, 5);

        let yesterday = &stats.daily_points[5];
        assert_eq!(yesterday.date_iso, "2026-11-16");
        assert_eq!(yesterday.replies, 1);
        assert_eq!(yesterday.forwards, 0);
        assert_eq!(yesterday.blocks, 0);
    }

    #[test]
    fn test_parse_subscription_banner_variants() {
        assert_eq!(
            parse_subscription_banner_json(
                r#"{"status":"active","outage":false,"terminated":false}"#
            ),
            SubscriptionBanner::None
        );
        assert_eq!(
            parse_subscription_banner_json(
                r#"{"status":"grace_period","active_until":"2026-12-01T00:00:00Z"}"#
            ),
            SubscriptionBanner::GracePeriod {
                active_until: "2026-12-01T00:00:00Z".into()
            }
        );
        assert_eq!(
            parse_subscription_banner_json(
                r#"{"status":"limited_access","active_until":"2026-11-20T00:00:00Z"}"#
            ),
            SubscriptionBanner::LimitedAccess {
                active_until: "2026-11-20T00:00:00Z".into()
            }
        );
        assert_eq!(
            parse_subscription_banner_json(r#"{"status":"active","outage":true}"#),
            SubscriptionBanner::Outage
        );
        assert_eq!(
            parse_subscription_banner_json(
                r#"{"status":"pending_delete","terminated":true,"terminated_at":"2026-11-25T00:00:00Z"}"#
            ),
            SubscriptionBanner::PendingDelete {
                terminated_at: "2026-11-25T00:00:00Z".into()
            }
        );
    }
}
