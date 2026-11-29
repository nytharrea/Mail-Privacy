//! Canonical typed domain entities, tolerant JSON parsers, optimistic mutations,
//! and request payload builders owned by Rust (`nythe-domain`).
//!
//! Kotlin/Compose consumes these models directly across UniFFI instead of duplicating
//! `JSONObject`/`JSONArray` parsing or domain rules in Android code.

use crate::catalog::build_rule_catalog;
use crate::models::{Alias, AliasRequest};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;

pub const DEFAULT_API_BASE_URL: &str = "https://api.mailx.net";
pub const DEFAULT_SHARED_DOMAINS: [&str; 6] = [
    "mailx.net",
    "zeropost.net",
    "mailshift.net",
    "layermail.net",
    "ambox.net",
    "spotsend.com",
];

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    let opt = Option::<T>::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

fn clean_opt_string(obj: &serde_json::Map<String, Value>, key: &str) -> String {
    match obj.get(key) {
        Some(Value::String(s)) => {
            if s.trim().eq_ignore_ascii_case("null") {
                String::new()
            } else {
                s.clone()
            }
        }
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

fn opt_bool(obj: &serde_json::Map<String, Value>, key: &str, default: bool) -> bool {
    obj.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn opt_i32(obj: &serde_json::Map<String, Value>, key: &str, default: i32) -> i32 {
    obj.get(key)
        .and_then(Value::as_i64)
        .map(|v| v as i32)
        .unwrap_or(default)
}

/// Canonical URL normalizer shared by the app, widgets, tile service, and worker.
pub fn normalize_api_base_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    match trimmed.to_ascii_lowercase().as_str() {
        "" | "https://mailx.net" | "https://www.mailx.net" | "https://app.mailx.net" => {
            DEFAULT_API_BASE_URL.to_string()
        }
        _ => trimmed.to_string(),
    }
}

/// Returns `true` when `raw` resolves to the built-in default API endpoint.
pub fn is_default_api_base_url(raw: &str) -> bool {
    normalize_api_base_url(raw).eq_ignore_ascii_case(DEFAULT_API_BASE_URL)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipient {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub created_at: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub email: String,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub pgp_key: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub pgp_enabled: bool,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub pgp_inline: bool,
}

fn default_true() -> bool {
    true
}

impl Recipient {
    pub fn has_pgp_key(&self) -> bool {
        let trimmed = self.pgp_key.trim();
        !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("null")
    }

    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        Some(Self {
            id: clean_opt_string(obj, "id"),
            created_at: clean_opt_string(obj, "created_at"),
            email: clean_opt_string(obj, "email"),
            is_active: opt_bool(obj, "is_active", true),
            pgp_key: clean_opt_string(obj, "pgp_key"),
            pgp_enabled: opt_bool(obj, "pgp_enabled", false),
            pgp_inline: opt_bool(obj, "pgp_inline", false),
        })
    }

    pub fn list_from_json(val: &Value) -> Vec<Self> {
        val.as_array()
            .map(|arr| arr.iter().filter_map(Self::from_json_value).collect())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsConfig {
    pub verify: String,
    pub domain: String,
    pub dkim_selectors: Vec<String>,
    pub mx_hosts: Vec<String>,
}

impl Default for DnsConfig {
    fn default() -> Self {
        Self {
            verify: String::new(),
            domain: "mailx.net".to_string(),
            dkim_selectors: vec!["mx1".into(), "mx2".into(), "mx3".into()],
            mx_hosts: vec!["mx1.mailx.net".into(), "mx2.mailx.net".into()],
        }
    }
}

impl DnsConfig {
    pub fn from_json_value(val: &Value) -> Self {
        let Some(obj) = val.as_object() else {
            return Self::default();
        };
        let dkim: Vec<String> = obj
            .get("dkim_selectors")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let mx: Vec<String> = obj
            .get("mx_hosts")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let domain = clean_opt_string(obj, "domain");
        Self {
            verify: clean_opt_string(obj, "verify"),
            domain: if domain.is_empty() {
                "mailx.net".to_string()
            } else {
                domain
            },
            dkim_selectors: if dkim.is_empty() {
                vec!["mx1".into(), "mx2".into(), "mx3".into()]
            } else {
                dkim
            },
            mx_hosts: if mx.is_empty() {
                vec!["mx1.mailx.net".into(), "mx2.mailx.net".into()]
            } else {
                mx
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsCheckResult {
    pub name: String,
    pub passed: bool,
    pub error: String,
}

pub fn parse_dns_check_results(val: &Value) -> Vec<DnsCheckResult> {
    let arr = val
        .get("checks")
        .and_then(Value::as_array)
        .or_else(|| val.as_array());
    let Some(items) = arr else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let obj = item.as_object()?;
            let name = clean_opt_string(obj, "name");
            let passed = opt_bool(obj, "passed", false);
            let error = clean_opt_string(obj, "error");
            Some(DnsCheckResult {
                name: if name.is_empty() {
                    "DNS Check".to_string()
                } else {
                    name
                },
                passed,
                error,
            })
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WildcardDomainInfo {
    pub count: i32,
    pub limit: i32,
    pub delimiters_used: Vec<String>,
}

impl Default for WildcardDomainInfo {
    fn default() -> Self {
        Self {
            count: 0,
            limit: 2,
            delimiters_used: Vec::new(),
        }
    }
}

impl WildcardDomainInfo {
    pub fn is_at_limit(&self) -> bool {
        self.count >= self.limit
    }

    pub fn from_json_value(val: &Value) -> Self {
        let Some(obj) = val.as_object() else {
            return Self::default();
        };
        let delimiters_used = obj
            .get("delimiters_used")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        Self {
            count: opt_i32(obj, "count", 0),
            limit: opt_i32(obj, "limit", 2).max(1),
            delimiters_used,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocklistItem {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub created_at: String,
    #[serde(
        rename = "type",
        default,
        deserialize_with = "deserialize_null_default"
    )]
    pub item_type: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub value: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub blocked: i32,
}

impl BlocklistItem {
    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        let item_type = clean_opt_string(obj, "type");
        Some(Self {
            id: clean_opt_string(obj, "id"),
            created_at: clean_opt_string(obj, "created_at"),
            item_type: if item_type.is_empty() {
                "email".to_string()
            } else {
                item_type
            },
            value: clean_opt_string(obj, "value"),
            blocked: opt_i32(obj, "blocked", 0),
        })
    }

    pub fn list_from_json(val: &Value) -> Vec<Self> {
        val.as_array()
            .map(|arr| arr.iter().filter_map(Self::from_json_value).collect())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleCondition {
    #[serde(rename = "type")]
    pub condition_type: String,
    #[serde(rename = "match")]
    pub match_type: String,
    pub values: Vec<String>,
}

impl RuleCondition {
    pub fn to_wire_json(&self) -> Value {
        let catalog = build_rule_catalog();
        let is_bool = catalog
            .boolean_condition_types
            .iter()
            .any(|k| k == &self.condition_type);
        if is_bool {
            json!({
                "type": self.condition_type,
                "match": "",
                "values": []
            })
        } else {
            json!({
                "type": self.condition_type,
                "match": self.match_type,
                "values": self.values
            })
        }
    }

    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        let condition_type = clean_opt_string(obj, "type");
        let match_type = clean_opt_string(obj, "match");
        let values = obj
            .get("values")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|v| v.as_str().unwrap_or_default().to_string())
                    .collect()
            })
            .unwrap_or_default();
        Some(Self {
            condition_type: if condition_type.is_empty() {
                "sender".to_string()
            } else {
                condition_type
            },
            match_type: if match_type.is_empty() {
                "contains".to_string()
            } else {
                match_type
            },
            values,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleAction {
    #[serde(rename = "type")]
    pub action_type: String,
    pub value: String,
}

impl RuleAction {
    pub fn to_wire_json(&self) -> Value {
        let catalog = build_rule_catalog();
        let needs_val = catalog
            .text_value_actions
            .iter()
            .any(|k| k == &self.action_type)
            || self.action_type == "forward_to";
        let trimmed = self.value.trim();
        json!({
            "type": self.action_type,
            "value": if needs_val && !trimmed.is_empty() { trimmed } else { "" }
        })
    }

    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        let action_type = clean_opt_string(obj, "type");
        Some(Self {
            action_type: if action_type.is_empty() {
                "block".to_string()
            } else {
                action_type
            },
            value: clean_opt_string(obj, "value"),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub created_at: String,
    pub name: String,
    pub order: i32,
    pub operator: String,
    pub conditions: Vec<RuleCondition>,
    pub actions: Vec<RuleAction>,
    pub forwards: bool,
    pub replies: bool,
    pub sends: bool,
    pub active: bool,
    pub applied: i32,
    pub last_applied_at: String,
    pub invalid_recipients: bool,
}

impl Rule {
    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        let conditions = obj
            .get("conditions")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(RuleCondition::from_json_value)
                    .collect()
            })
            .unwrap_or_default();
        let actions = obj
            .get("actions")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(RuleAction::from_json_value).collect())
            .unwrap_or_default();
        let operator = clean_opt_string(obj, "operator");
        Some(Self {
            id: clean_opt_string(obj, "id"),
            created_at: clean_opt_string(obj, "created_at"),
            name: clean_opt_string(obj, "name"),
            order: opt_i32(obj, "order", 1),
            operator: if operator.is_empty() {
                "AND".to_string()
            } else {
                operator
            },
            conditions,
            actions,
            forwards: opt_bool(obj, "forwards", true),
            replies: opt_bool(obj, "replies", false),
            sends: opt_bool(obj, "sends", false),
            active: opt_bool(obj, "active", true),
            applied: opt_i32(obj, "applied", 0),
            last_applied_at: clean_opt_string(obj, "last_applied_at"),
            invalid_recipients: opt_bool(obj, "invalid_recipients", false),
        })
    }

    pub fn list_from_json_sorted(val: &Value) -> Vec<Self> {
        let mut items: Vec<Self> = val
            .as_array()
            .map(|arr| arr.iter().filter_map(Self::from_json_value).collect())
            .unwrap_or_default();
        items.sort_by_key(|r| r.order);
        items
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticLog {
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

impl DiagnosticLog {
    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        Some(Self {
            id: clean_opt_string(obj, "id"),
            created_at: clean_opt_string(obj, "created_at"),
            attempted_at: clean_opt_string(obj, "attempted_at"),
            log_type: clean_opt_string(obj, "log_type"),
            from: clean_opt_string(obj, "from"),
            destination: clean_opt_string(obj, "destination"),
            message: clean_opt_string(obj, "message"),
            status: clean_opt_string(obj, "status"),
            remote_mta: clean_opt_string(obj, "remote_mta"),
        })
    }

    pub fn list_from_json(val: &Value) -> Vec<Self> {
        val.as_array()
            .map(|arr| arr.iter().filter_map(Self::from_json_value).collect())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessKey {
    pub id: String,
    pub created_at: String,
    pub expires_at: String,
    pub name: String,
}

impl AccessKey {
    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        Some(Self {
            id: clean_opt_string(obj, "id"),
            created_at: clean_opt_string(obj, "created_at"),
            expires_at: clean_opt_string(obj, "expires_at"),
            name: clean_opt_string(obj, "name"),
        })
    }

    pub fn list_from_json(val: &Value) -> Vec<Self> {
        val.as_array()
            .map(|arr| arr.iter().filter_map(Self::from_json_value).collect())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasskeyCredential {
    pub id: String,
    pub created_at: String,
}

impl PasskeyCredential {
    pub fn list_from_json(val: &Value) -> Vec<Self> {
        val.as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| {
                        let obj = v.as_object()?;
                        Some(Self {
                            id: clean_opt_string(obj, "id"),
                            created_at: clean_opt_string(obj, "created_at"),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Announcement {
    pub title: String,
    pub body: String,
    pub link: String,
}

impl Announcement {
    pub fn list_from_json(val: &Value) -> Vec<Self> {
        val.as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| {
                        let obj = v.as_object()?;
                        Some(Self {
                            title: clean_opt_string(obj, "title"),
                            body: clean_opt_string(obj, "body"),
                            link: clean_opt_string(obj, "link"),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserAccount {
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

impl Default for UserAccount {
    fn default() -> Self {
        Self {
            id: String::new(),
            created_at: String::new(),
            email: String::new(),
            is_active: true,
            totp_enabled: false,
            has_password: true,
            sub_status: "Active".to_string(),
            sub_active_until: String::new(),
            sub_tier: "Pro".to_string(),
            totp_setup_secret: String::new(),
            totp_setup_uri: String::new(),
            totp_backup_codes: String::new(),
            newly_created_access_key_token: String::new(),
            delete_account_otp: String::new(),
        }
    }
}

impl UserAccount {
    pub fn apply_user_json(&mut self, val: &Value, fallback_email: &str) {
        let Some(obj) = val.as_object() else {
            return;
        };
        let id = clean_opt_string(obj, "id");
        if !id.is_empty() {
            self.id = id;
        }
        let created = clean_opt_string(obj, "created_at");
        if !created.is_empty() {
            self.created_at = created;
        }
        let em = clean_opt_string(obj, "email");
        self.email = if em.trim().is_empty() {
            fallback_email.trim().to_string()
        } else {
            em
        };
        self.is_active = opt_bool(obj, "is_active", true);
        self.totp_enabled = opt_bool(obj, "totp_enabled", false);
        self.has_password = opt_bool(obj, "has_password", true);
    }

    pub fn apply_subscription_json(&mut self, val: &Value) {
        let Some(obj) = val.as_object() else {
            return;
        };
        let active = opt_bool(obj, "active", true);
        let status_raw = clean_opt_string(obj, "status");
        self.sub_status = if !status_raw.is_empty() {
            status_raw
        } else if active {
            "Active".to_string()
        } else {
            "Inactive".to_string()
        };
        self.sub_active_until = clean_opt_string(obj, "active_until");
        let tier = clean_opt_string(obj, "tier");
        if !tier.is_empty() {
            self.sub_tier = tier;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountDefaults {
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

impl Default for AccountDefaults {
    fn default() -> Self {
        Self {
            default_domain: "mailx.net".to_string(),
            default_recipient: String::new(),
            default_format: "words".to_string(),
            default_from_name: String::new(),
            available_domains: DEFAULT_SHARED_DOMAINS.iter().map(|s| (*s).into()).collect(),
            available_recipients: Vec::new(),
            block_trackers: false,
            remove_header: false,
            log_issues: false,
            unsubscribe_behaviour: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemePreferences {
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

impl Default for ThemePreferences {
    fn default() -> Self {
        Self {
            dark_mode_mode: 1,
            dynamic_color_enabled: false,
            amoled_dark_enabled: false,
            accent_palette_key: "monochrome".to_string(),
            alias_note_color_key: "sky".to_string(),
            start_tab_key: "aliases".to_string(),
            app_icon_key: "nythe_crimson".to_string(),
            expressive_motion_enabled: false,
            reduced_motion_enabled: false,
        }
    }
}

pub fn normalize_start_tab(_raw: &str) -> String {
    "aliases".to_string()
}

/// Normalizes a launcher/brand app icon key to one of the 5 supported palettes
/// (defaulting to `"nythe_crimson"` — Nythe Blue + Turkish Red).
pub fn normalize_app_icon(raw: &str) -> String {
    let clean = raw.trim().to_ascii_lowercase();
    if matches!(
        clean.as_str(),
        "nythe_crimson"
            | "turkish_turquoise"
            | "ice_turquoise_red"
            | "iznik_night"
            | "classic_carbon"
    ) {
        clean
    } else {
        "nythe_crimson".to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppIconSpec {
    pub key: String,
    pub label: String,
    pub subtitle: String,
    pub bg_argb: u32,
    pub envelope_argb: u32,
    pub left_accent_argb: u32,
    pub slash_argb: u32,
}

/// Canonical catalog of the 5 selectable Nythe Material 3 launcher & splash icon palettes.
pub fn app_icon_catalog() -> Vec<AppIconSpec> {
    vec![
        AppIconSpec {
            key: "nythe_crimson".into(),
            label: "Nythe Blue & Red".into(),
            subtitle: "Default · Nythe Blue + Turkish Red".into(),
            bg_argb: 0xFF0B1018,
            envelope_argb: 0xFFEBF2FF,
            left_accent_argb: 0xFF398FE6,
            slash_argb: 0xFFEB2534,
        },
        AppIconSpec {
            key: "turkish_turquoise".into(),
            label: "Turkish Turquoise".into(),
            subtitle: "Vivid Turquoise + Turkish Red".into(),
            bg_argb: 0xFF0B0F13,
            envelope_argb: 0xFF1CD4D4,
            left_accent_argb: 0xFFE31826,
            slash_argb: 0xFFE31826,
        },
        AppIconSpec {
            key: "ice_turquoise_red".into(),
            label: "Ice Turquoise".into(),
            subtitle: "Ice Turquoise + Turkish Red".into(),
            bg_argb: 0xFF0C1014,
            envelope_argb: 0xFF8CEEEB,
            left_accent_argb: 0xFFE61926,
            slash_argb: 0xFFE61926,
        },
        AppIconSpec {
            key: "iznik_night".into(),
            label: "Iznik Night".into(),
            subtitle: "Night Turquoise + 3-Tone Cut".into(),
            bg_argb: 0xFF06292E,
            envelope_argb: 0xFFE9FBF9,
            left_accent_argb: 0xFF26D9D9,
            slash_argb: 0xFFF02835,
        },
        AppIconSpec {
            key: "classic_carbon".into(),
            label: "Classic Carbon".into(),
            subtitle: "Carbon Black + Vermilion".into(),
            bg_argb: 0xFF0F0F0F,
            envelope_argb: 0xFFF5F9FC,
            left_accent_argb: 0xFFFB412C,
            slash_argb: 0xFFFB412C,
        },
    ]
}

/// Curated one-tap service note presets for Add Alias and Quick Note flows.
pub fn quick_note_presets() -> Vec<String> {
    [
        "Shopping",
        "Finance",
        "Social",
        "Work",
        "Newsletter",
        "Travel",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AliasNoteColorSpec {
    pub key: String,
    pub label: String,
    pub dark_argb: u32,
    pub light_argb: u32,
}

/// Canonical curated palette for colored alias descriptions (WCAG-AA verified for dark & light surfaces).
pub fn alias_note_color_catalog() -> Vec<AliasNoteColorSpec> {
    vec![
        AliasNoteColorSpec {
            key: "sky".into(),
            label: "Sky".into(),
            dark_argb: 0xFF7DC3F5,
            light_argb: 0xFF0D5CA8,
        },
        AliasNoteColorSpec {
            key: "amber".into(),
            label: "Amber".into(),
            dark_argb: 0xFFF0C66B,
            light_argb: 0xFF8A5A00,
        },
        AliasNoteColorSpec {
            key: "violet".into(),
            label: "Violet".into(),
            dark_argb: 0xFFBCA6FA,
            light_argb: 0xFF5B40B0,
        },
        AliasNoteColorSpec {
            key: "emerald".into(),
            label: "Emerald".into(),
            dark_argb: 0xFF63CFA2,
            light_argb: 0xFF126E4B,
        },
        AliasNoteColorSpec {
            key: "rose".into(),
            label: "Rose".into(),
            dark_argb: 0xFFF490A4,
            light_argb: 0xFFB61F3B,
        },
        AliasNoteColorSpec {
            key: "copper".into(),
            label: "Copper".into(),
            dark_argb: 0xFFEB9E71,
            light_argb: 0xFFA64818,
        },
    ]
}

/// Normalizes an alias note color key to a supported palette entry (defaulting to `"sky"`).
pub fn normalize_alias_note_color(raw: &str) -> String {
    let clean = raw.trim().to_ascii_lowercase();
    if matches!(
        clean.as_str(),
        "sky" | "amber" | "violet" | "emerald" | "rose" | "copper"
    ) {
        clean
    } else {
        "sky".to_string()
    }
}

/// Validates and builds the canonical wire JSON payload for `POST /v1/rule` or `PUT /v1/rule/{id}`.
#[allow(clippy::too_many_arguments)]
pub fn build_rule_payload_json(
    name: &str,
    operator: &str,
    conditions: &[RuleCondition],
    actions: &[RuleAction],
    forwards: bool,
    replies: bool,
    sends: bool,
    active: bool,
) -> Result<String, String> {
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err("Rule name cannot be empty".into());
    }
    if conditions.is_empty() {
        return Err("Rule must have at least one condition".into());
    }
    if actions.is_empty() {
        return Err("Rule must have at least one action".into());
    }
    let op = match operator.trim().to_ascii_uppercase().as_str() {
        "OR" => "OR",
        _ => "AND",
    };
    let conds: Vec<Value> = conditions.iter().map(RuleCondition::to_wire_json).collect();
    let acts: Vec<Value> = actions.iter().map(RuleAction::to_wire_json).collect();
    let body = json!({
        "name": clean_name,
        "operator": op,
        "conditions": conds,
        "actions": acts,
        "forwards": forwards,
        "replies": replies,
        "sends": sends,
        "active": active,
    });
    serde_json::to_string(&body).map_err(|e| format!("Failed to encode rule payload: {e}"))
}

/// Computes the reordered list of rule IDs when moving `rule_id` up or down by one slot.
pub fn reorder_rule_ids(rules: &[Rule], rule_id: &str, move_up: bool) -> Option<Vec<String>> {
    let idx = rules.iter().position(|r| r.id == rule_id)?;
    let target = if move_up {
        idx.checked_sub(1)?
    } else {
        let next = idx + 1;
        if next >= rules.len() {
            return None;
        }
        next
    };
    let mut ids: Vec<String> = rules.iter().map(|r| r.id.clone()).collect();
    let item = ids.remove(idx);
    ids.insert(target, item);
    Some(ids)
}

/// Builds a full `AliasRequest` for updating an existing alias without losing required server fields.
pub fn build_alias_update_request(
    alias: &Alias,
    enabled: bool,
    description: &str,
    from_name: &str,
    recipients: &str,
) -> AliasRequest {
    let mut req = AliasRequest::from_existing(alias);
    req.enabled = enabled;
    req.description = description.trim().to_string();
    req.from_name = from_name.trim().to_string();
    req.recipients = recipients.trim().to_string();
    req
}

pub fn apply_optimistic_alias_toggle(aliases: &mut [Alias], alias_id: &str, enabled: bool) {
    if let Some(a) = aliases.iter_mut().find(|a| a.id == alias_id) {
        a.enabled = enabled;
    }
}

pub fn apply_optimistic_alias_pin(aliases: &mut [Alias], alias_id: &str, pinned: bool) {
    if let Some(a) = aliases.iter_mut().find(|a| a.id == alias_id) {
        a.pinned = pinned;
    }
}

pub fn apply_optimistic_alias_metadata(
    aliases: &mut [Alias],
    alias_id: &str,
    description: &str,
    from_name: &str,
    recipients: &str,
) {
    if let Some(a) = aliases.iter_mut().find(|a| a.id == alias_id) {
        a.description = description.trim().to_string();
        a.from_name = from_name.trim().to_string();
        a.recipients = recipients.trim().to_string();
    }
}

pub fn apply_optimistic_bulk_enabled(aliases: &mut [Alias], ids: &[String], enabled: bool) {
    let set: HashSet<&str> = ids.iter().map(String::as_str).collect();
    for a in aliases.iter_mut() {
        if set.contains(a.id.as_str()) {
            a.enabled = enabled;
        }
    }
}

pub fn apply_optimistic_bulk_pinned(aliases: &mut [Alias], ids: &[String], pinned: bool) {
    let set: HashSet<&str> = ids.iter().map(String::as_str).collect();
    for a in aliases.iter_mut() {
        if set.contains(a.id.as_str()) {
            a.pinned = pinned;
        }
    }
}

pub fn prepend_unique_alias(aliases: &mut Vec<Alias>, created: Alias) {
    if created.id.is_empty() {
        return;
    }
    aliases.retain(|a| a.id != created.id);
    aliases.insert(0, created);
}

/// Extracts active, non-deleted, non-wildcard alias email addresses (used by reverse-alias send UI).
pub fn extract_active_standard_alias_names(aliases: &[Alias]) -> Vec<String> {
    aliases
        .iter()
        .filter(|a| a.enabled && !a.wildcard && !a.is_deleted() && !a.name.trim().is_empty())
        .map(|a| a.name.clone())
        .collect()
}

/// Merges a `/v1/defaults` or auth JSON response into `AccountDefaults`, keeping verified/enabled
/// custom domains, shared domains, and default recipients ordered and deduplicated.
pub fn merge_defaults_from_json(current: &AccountDefaults, data: &Value) -> AccountDefaults {
    let Some(obj) = data.as_object() else {
        return current.clone();
    };
    let mut next = current.clone();

    let mut domains_ordered: Vec<String> = Vec::new();
    let mut seen_domains: HashSet<String> = HashSet::new();
    let mut push_domain = |d: String| {
        let trimmed = d.trim().to_string();
        if !trimmed.is_empty() && seen_domains.insert(trimmed.to_ascii_lowercase()) {
            domains_ordered.push(trimmed);
        }
    };

    if let Some(arr) = obj.get("domains").and_then(Value::as_array) {
        for item in arr {
            if let Some(s) = item.as_str() {
                push_domain(s.to_string());
            }
        }
    }
    if let Some(arr) = obj.get("custom_domains").and_then(Value::as_array) {
        for item in arr {
            if let Some(cd) = item.as_object() {
                let name = clean_opt_string(cd, "name");
                let enabled = opt_bool(cd, "enabled", true);
                let mx_ver = clean_opt_string(cd, "mx_verified_at");
                if !name.is_empty() && enabled && !mx_ver.is_empty() {
                    push_domain(name);
                }
            }
        }
    }
    let dom = clean_opt_string(obj, "domain");
    if !dom.trim().is_empty() {
        next.default_domain = dom.trim().to_string();
        push_domain(dom);
    }
    if !domains_ordered.is_empty() {
        next.available_domains = domains_ordered;
    }

    let mut recipients_ordered: Vec<String> = Vec::new();
    let mut seen_rec: HashSet<String> = HashSet::new();
    let mut push_rec = |r: String| {
        let trimmed = r.trim().to_string();
        if !trimmed.is_empty() && seen_rec.insert(trimmed.to_ascii_lowercase()) {
            recipients_ordered.push(trimmed);
        }
    };
    if let Some(arr) = obj.get("recipients").and_then(Value::as_array) {
        for item in arr {
            if let Some(s) = item.as_str() {
                push_rec(s.to_string());
            }
        }
    }
    let rec = clean_opt_string(obj, "recipient");
    if !rec.trim().is_empty() {
        next.default_recipient = rec.trim().to_string();
        push_rec(rec);
    }
    if !recipients_ordered.is_empty() {
        next.available_recipients = recipients_ordered;
    }

    let fmt = clean_opt_string(obj, "alias_format");
    if !fmt.trim().is_empty() {
        next.default_format = fmt.trim().to_string();
    }
    if obj.contains_key("from_name") {
        next.default_from_name = clean_opt_string(obj, "from_name");
    }
    if let Some(v) = obj.get("block_trackers").and_then(Value::as_bool) {
        next.block_trackers = v;
    }
    if let Some(v) = obj.get("remove_header").and_then(Value::as_bool) {
        next.remove_header = v;
    }
    if let Some(v) = obj.get("log_issues").and_then(Value::as_bool) {
        next.log_issues = v;
    }
    if let Some(v) = obj
        .get("list_unsubscribe_behaviour")
        .and_then(Value::as_i64)
    {
        next.unsubscribe_behaviour = v as i32;
    }
    next
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabeledOption {
    pub key: String,
    pub label: String,
}

/// Canonical alias generation format options displayed in the Create Alias sheet.
pub fn alias_format_catalog() -> Vec<LabeledOption> {
    vec![
        LabeledOption {
            key: "words".into(),
            label: "Words".into(),
        },
        LabeledOption {
            key: "random".into(),
            label: "Random".into(),
        },
        LabeledOption {
            key: "uuid".into(),
            label: "UUID".into(),
        },
        LabeledOption {
            key: "wildcard".into(),
            label: "Wildcard *".into(),
        },
        LabeledOption {
            key: "custom".into(),
            label: "Custom".into(),
        },
    ]
}

/// Canonical alias filter chips displayed in the Aliases tab.
pub fn alias_filter_chips(is_web_session: bool) -> Vec<LabeledOption> {
    let mut chips = vec![
        LabeledOption {
            key: "active_inactive".into(),
            label: "All".into(),
        },
        LabeledOption {
            key: "pinned_only".into(),
            label: "Pinned".into(),
        },
        LabeledOption {
            key: "high_spam".into(),
            label: "High Spam".into(),
        },
        LabeledOption {
            key: "active".into(),
            label: "Active".into(),
        },
        LabeledOption {
            key: "wildcard_only".into(),
            label: "Wildcard".into(),
        },
        LabeledOption {
            key: "catch_all".into(),
            label: "Catch-all".into(),
        },
        LabeledOption {
            key: "inactive".into(),
            label: "Disabled".into(),
        },
    ];
    if is_web_session {
        chips.push(LabeledOption {
            key: "deleted".into(),
            label: "Trash".into(),
        });
    }
    chips
}

/// Validates a Nythe wildcard suffix (6..=12 ASCII alphanumeric characters).
pub fn validate_wildcard_suffix(raw: &str) -> bool {
    let trimmed = raw.trim();
    (6..=12).contains(&trimmed.len()) && trimmed.bytes().all(|b| b.is_ascii_alphanumeric())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AliasCreateDraft {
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

/// Validates an alias creation draft and serializes the canonical `POST /v1/aliases` JSON body.
pub fn build_alias_create_json(
    draft: &AliasCreateDraft,
    fallback_suffix: &str,
) -> Result<String, String> {
    let format = draft.format.trim().to_ascii_lowercase();
    if !matches!(
        format.as_str(),
        "words" | "random" | "uuid" | "wildcard" | "custom"
    ) {
        return Err(format!("Unsupported alias format: {}", draft.format));
    }

    let domain = if !draft.resolved_domain_param.trim().is_empty() {
        draft.resolved_domain_param.trim().to_string()
    } else if !draft.selected_domain.trim().is_empty() {
        draft.selected_domain.trim().to_string()
    } else {
        "mailx.net".to_string()
    };

    let recipients_joined: String = {
        let cleaned: Vec<&str> = draft
            .recipients
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        if cleaned.is_empty() {
            draft.default_recipient.trim().to_string()
        } else {
            cleaned.join(",")
        }
    };

    let mut obj = serde_json::Map::new();
    obj.insert("description".into(), json!(draft.description.trim()));
    obj.insert("enabled".into(), json!(true));
    obj.insert("recipients".into(), json!(recipients_joined));
    obj.insert("from_name".into(), json!(draft.from_name.trim()));
    obj.insert("format".into(), json!(format));
    obj.insert("domain".into(), json!(domain));

    if format == "custom" {
        let local = draft.custom_local_part.trim();
        if local.is_empty() || local.len() > 64 {
            return Err("Custom local part must be 1-64 characters".into());
        }
        obj.insert("local_part".into(), json!(local));
    } else if format == "wildcard" {
        let delim = if draft.wildcard_delimiter == "+" {
            "+"
        } else {
            "."
        };
        let suffix = if validate_wildcard_suffix(&draft.wildcard_local_part) {
            draft.wildcard_local_part.trim().to_string()
        } else if validate_wildcard_suffix(fallback_suffix) {
            fallback_suffix.trim().to_string()
        } else {
            return Err("Wildcard suffix must be 6-12 alphanumeric characters".into());
        };
        obj.insert("wildcard_delimiter".into(), json!(delim));
        obj.insert("wildcard_local_part".into(), json!(suffix));
    }

    serde_json::to_string(&Value::Object(obj))
        .map_err(|e| format!("Failed to serialize alias create request: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Alias, AliasStats};

    #[test]
    fn normalize_api_base_url_handles_web_hosts_and_custom_servers() {
        assert_eq!(normalize_api_base_url(""), DEFAULT_API_BASE_URL);
        assert_eq!(
            normalize_api_base_url("https://mailx.net/"),
            "https://api.mailx.net"
        );
        assert_eq!(
            normalize_api_base_url("https://app.mailx.net"),
            "https://api.mailx.net"
        );
        assert_eq!(
            normalize_api_base_url("https://selfhost.example.org/"),
            "https://selfhost.example.org"
        );
        assert!(is_default_api_base_url(""));
        assert!(is_default_api_base_url("https://mailx.net"));
        assert!(is_default_api_base_url("https://api.mailx.net/"));
        assert!(!is_default_api_base_url("https://selfhost.example.org"));
    }

    #[test]
    fn rule_payload_clears_values_for_boolean_conditions_and_flag_actions() {
        let conds = vec![
            RuleCondition {
                condition_type: "has_attachments".into(),
                match_type: "contains".into(),
                values: vec!["should_drop".into()],
            },
            RuleCondition {
                condition_type: "sender".into(),
                match_type: "ends_with".into(),
                values: vec!["@newsletter.test".into()],
            },
        ];
        let acts = vec![
            RuleAction {
                action_type: "block".into(),
                value: "ignored".into(),
            },
            RuleAction {
                action_type: "replace_subject".into(),
                value: "  [Blocked]  ".into(),
            },
        ];
        let json_str =
            build_rule_payload_json("Newsletters", "or", &conds, &acts, true, false, false, true)
                .unwrap();
        let val: Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(val["operator"], "OR");
        assert_eq!(val["conditions"][0]["match"], "");
        assert_eq!(val["conditions"][0]["values"].as_array().unwrap().len(), 0);
        assert_eq!(val["actions"][0]["value"], "");
        assert_eq!(val["actions"][1]["value"], "[Blocked]");
    }

    #[test]
    fn reorder_rule_ids_swaps_adjacent_items_safely() {
        let make = |id: &str, order: i32| Rule {
            id: id.into(),
            created_at: String::new(),
            name: id.into(),
            order,
            operator: "AND".into(),
            conditions: Vec::new(),
            actions: Vec::new(),
            forwards: true,
            replies: false,
            sends: false,
            active: true,
            applied: 0,
            last_applied_at: String::new(),
            invalid_recipients: false,
        };
        let rules = vec![make("r1", 1), make("r2", 2), make("r3", 3)];
        assert_eq!(reorder_rule_ids(&rules, "r1", true), None);
        assert_eq!(reorder_rule_ids(&rules, "r3", false), None);
        assert_eq!(
            reorder_rule_ids(&rules, "r2", true),
            Some(vec!["r2".into(), "r1".into(), "r3".into()])
        );
        assert_eq!(
            reorder_rule_ids(&rules, "r2", false),
            Some(vec!["r1".into(), "r3".into(), "r2".into()])
        );
    }

    #[test]
    fn merge_defaults_includes_verified_enabled_custom_domains_only() {
        let raw = json!({
            "domain": "zeropost.net",
            "domains": ["mailx.net", "zeropost.net"],
            "custom_domains": [
                {"name": "ok.example", "enabled": true, "mx_verified_at": "2026-01-01T00:00:00Z"},
                {"name": "unverified.example", "enabled": true, "mx_verified_at": null},
                {"name": "disabled.example", "enabled": false, "mx_verified_at": "2026-01-01T00:00:00Z"}
            ],
            "recipient": "me@example.com",
            "recipients": ["me@example.com", "alt@example.com"],
            "alias_format": "random",
            "block_trackers": true,
            "list_unsubscribe_behaviour": 3
        });
        let merged = merge_defaults_from_json(&AccountDefaults::default(), &raw);
        assert_eq!(merged.default_domain, "zeropost.net");
        assert!(merged.available_domains.contains(&"ok.example".to_string()));
        assert!(!merged
            .available_domains
            .contains(&"unverified.example".to_string()));
        assert!(!merged
            .available_domains
            .contains(&"disabled.example".to_string()));
        assert_eq!(merged.default_format, "random");
        assert!(merged.block_trackers);
        assert_eq!(merged.unsubscribe_behaviour, 3);
    }

    #[test]
    fn parse_rules_sorts_by_order_and_handles_null_fields() {
        let raw = json!([
            {"id": "b", "name": "Second", "order": 2, "last_applied_at": null},
            {"id": "a", "name": "First", "order": 1, "operator": "OR", "conditions": [{"type": "sender", "match": "is", "values": ["x@y.com"]}]}
        ]);
        let rules = Rule::list_from_json_sorted(&raw);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].id, "a");
        assert_eq!(rules[1].id, "b");
        assert_eq!(rules[1].last_applied_at, "");
    }

    #[test]
    fn alias_create_draft_validates_custom_wildcard_and_standard_formats() {
        assert!(validate_wildcard_suffix("abc123"));
        assert!(validate_wildcard_suffix("a1b2c3d4e5f6"));
        assert!(!validate_wildcard_suffix("short"));
        assert!(!validate_wildcard_suffix("too_long_1234"));
        assert!(!validate_wildcard_suffix("bad-ch!"));

        let custom = AliasCreateDraft {
            selected_domain: "custom.org".into(),
            resolved_domain_param: "dom-123".into(),
            format: "custom".into(),
            custom_local_part: "billing".into(),
            wildcard_delimiter: ".".into(),
            wildcard_local_part: String::new(),
            description: "  Stripe  ".into(),
            from_name: " Ops ".into(),
            recipients: vec!["a@example.com".into(), "b@example.com".into()],
            default_recipient: "fallback@example.com".into(),
        };
        let payload: Value =
            serde_json::from_str(&build_alias_create_json(&custom, "abcd1234").unwrap()).unwrap();
        assert_eq!(payload["domain"], "dom-123");
        assert_eq!(payload["local_part"], "billing");
        assert_eq!(payload["description"], "Stripe");
        assert_eq!(payload["recipients"], "a@example.com,b@example.com");

        let empty_custom = AliasCreateDraft {
            custom_local_part: "   ".into(),
            ..custom.clone()
        };
        assert!(build_alias_create_json(&empty_custom, "abcd1234").is_err());

        let wildcard = AliasCreateDraft {
            format: "wildcard".into(),
            wildcard_delimiter: "+".into(),
            wildcard_local_part: "bad".into(),
            recipients: Vec::new(),
            ..custom
        };
        let wc_payload: Value =
            serde_json::from_str(&build_alias_create_json(&wildcard, "x9y8z7w6").unwrap()).unwrap();
        assert_eq!(wc_payload["wildcard_delimiter"], "+");
        assert_eq!(wc_payload["wildcard_local_part"], "x9y8z7w6");
        assert_eq!(wc_payload["recipients"], "fallback@example.com");
    }

    #[test]
    fn filter_chips_and_format_catalog_match_session_capability() {
        assert_eq!(alias_format_catalog().len(), 5);
        let lite = alias_filter_chips(false);
        let full = alias_filter_chips(true);
        assert!(!lite.iter().any(|c| c.key == "deleted"));
        assert!(full.iter().any(|c| c.key == "deleted"));
    }

    #[test]
    fn entity_parsers_extract_recipients_blocklist_logs_keys_and_account() {
        let recs = Recipient::list_from_json(&json!([
            {"id":"r1","email":"me@example.com","is_active":true,"pgp_key":"-----BEGIN PGP PUBLIC KEY BLOCK-----","pgp_enabled":true,"pgp_inline":false}
        ]));
        assert_eq!(recs.len(), 1);
        assert!(recs[0].has_pgp_key());

        let blk = BlocklistItem::list_from_json(&json!([
            {"id":"b1","type":"domain","value":"spam.test"}
        ]));
        assert_eq!(blk[0].item_type, "domain");
        assert_eq!(blk[0].value, "spam.test");

        let logs = DiagnosticLog::list_from_json(&json!([
            {"id":"l1","log_type":"bounce","status":"550 5.1.1","remote_mta":"mx.test"}
        ]));
        assert_eq!(logs[0].remote_mta, "mx.test");

        let keys = AccessKey::list_from_json(&json!([
            {"id":"k1","name":"Android Phone","created_at":"2026-01-01"}
        ]));
        assert_eq!(keys[0].name, "Android Phone");

        let pks =
            PasskeyCredential::list_from_json(&json!([{"id":"pk1","created_at":"2026-01-02"}]));
        assert_eq!(pks[0].id, "pk1");

        let anns = Announcement::list_from_json(
            &json!([{"title":"Update","body":"Live","link":"https://mailx.net"}]),
        );
        assert_eq!(anns[0].title, "Update");

        let mut acct = UserAccount::default();
        acct.apply_user_json(
            &json!({"id":"u1","email":"ops@example.com","totp_enabled":true,"has_password":false}),
            "fallback@example.com",
        );
        acct.apply_subscription_json(
            &json!({"status":"active","active_until":"2027-01-01","tier":"Pro"}),
        );
        assert_eq!(acct.email, "ops@example.com");
        assert!(acct.totp_enabled);
        assert!(!acct.has_password);
        assert_eq!(acct.sub_tier, "Pro");

        let aliases = vec![
            Alias {
                id: "1".into(),
                created_at: None,
                updated_at: None,
                deleted_at: None,
                name: "ok@mailx.net".into(),
                enabled: true,
                description: String::new(),
                recipients: String::new(),
                from_name: String::new(),
                wildcard: false,
                origin: 0,
                pinned: false,
                paused_until: None,
                stats: AliasStats::default(),
                is_custom_domain: false,
                is_domain_verified: Some(true),
                is_domain_enabled: true,
            },
            Alias {
                id: "2".into(),
                created_at: None,
                updated_at: None,
                deleted_at: None,
                name: "*@mailx.net".into(),
                enabled: true,
                description: String::new(),
                recipients: String::new(),
                from_name: String::new(),
                wildcard: true,
                origin: 0,
                pinned: false,
                paused_until: None,
                stats: AliasStats::default(),
                is_custom_domain: false,
                is_domain_verified: Some(true),
                is_domain_enabled: true,
            },
        ];
        assert_eq!(
            extract_active_standard_alias_names(&aliases),
            vec!["ok@mailx.net".to_string()]
        );
    }

    #[test]
    fn app_icon_catalog_and_normalizer_match_spec() {
        let cat = app_icon_catalog();
        assert_eq!(cat.len(), 5);
        assert_eq!(cat[0].key, "nythe_crimson");
        assert_eq!(ThemePreferences::default().app_icon_key, "nythe_crimson");
        for spec in &cat {
            assert_eq!(normalize_app_icon(&spec.key), spec.key);
            assert_eq!(normalize_app_icon(&spec.key.to_uppercase()), spec.key);
        }
        assert_eq!(normalize_app_icon("official_crimson"), "nythe_crimson");
        assert_eq!(normalize_app_icon("unknown_legacy"), "nythe_crimson");
        assert_eq!(normalize_app_icon("  "), "nythe_crimson");
    }

    #[test]
    fn app_icon_catalog_meets_wcag_graphical_contrast() {
        fn channel_lin(byte: u8) -> f64 {
            let c = f64::from(byte) / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        fn rel_lum(argb: u32) -> f64 {
            let r = ((argb >> 16) & 0xFF) as u8;
            let g = ((argb >> 8) & 0xFF) as u8;
            let b = (argb & 0xFF) as u8;
            0.2126 * channel_lin(r) + 0.7152 * channel_lin(g) + 0.0722 * channel_lin(b)
        }
        fn contrast(fg: u32, bg: u32) -> f64 {
            let (l1, l2) = (rel_lum(fg), rel_lum(bg));
            (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
        }
        for spec in app_icon_catalog() {
            assert!(contrast(spec.envelope_argb, spec.bg_argb) >= 3.0);
            assert!(contrast(spec.left_accent_argb, spec.bg_argb) >= 3.0);
            assert!(contrast(spec.slash_argb, spec.bg_argb) >= 3.0);
        }
    }
}
