use super::{
    clean_opt_string, deserialize_null_default, opt_bool, opt_i32, DEFAULT_SHARED_DOMAINS,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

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

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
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

impl std::fmt::Debug for UserAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redact = |s: &str| if s.is_empty() { "" } else { "[REDACTED]" };
        f.debug_struct("UserAccount")
            .field("id", &self.id)
            .field("created_at", &self.created_at)
            .field("email", &self.email)
            .field("is_active", &self.is_active)
            .field("totp_enabled", &self.totp_enabled)
            .field("has_password", &self.has_password)
            .field("sub_status", &self.sub_status)
            .field("sub_active_until", &self.sub_active_until)
            .field("sub_tier", &self.sub_tier)
            .field("totp_setup_secret", &redact(&self.totp_setup_secret))
            .field("totp_setup_uri", &redact(&self.totp_setup_uri))
            .field("totp_backup_codes", &redact(&self.totp_backup_codes))
            .field(
                "newly_created_access_key_token",
                &redact(&self.newly_created_access_key_token),
            )
            .field("delete_account_otp", &redact(&self.delete_account_otp))
            .finish()
    }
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
