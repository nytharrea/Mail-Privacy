//! Canonical typed domain entities, tolerant JSON parsers, optimistic mutations,
//! and request payload builders owned by Rust (`nythe-domain`).
//!
//! Kotlin/Compose consumes these models directly across UniFFI instead of duplicating
//! `JSONObject`/`JSONArray` parsing or domain rules in Android code.

mod account;
mod preferences;
mod rules;

#[cfg(test)]
mod tests;

pub use account::*;
pub use preferences::*;
pub use rules::*;

use serde::{Deserialize, Deserializer};
use serde_json::Value;

pub const DEFAULT_API_BASE_URL: &str = "https://api.mailx.net";
pub const DEFAULT_SHARED_DOMAINS: [&str; 6] = [
    "mailx.net",
    "zeropost.net",
    "mailshift.net",
    "layermail.net",
    "ambox.net",
    "spotsend.com",
];

pub(super) fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    let opt = Option::<T>::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

pub(super) fn clean_opt_string(obj: &serde_json::Map<String, Value>, key: &str) -> String {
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

pub(super) fn opt_bool(obj: &serde_json::Map<String, Value>, key: &str, default: bool) -> bool {
    obj.get(key).and_then(Value::as_bool).unwrap_or(default)
}

pub(super) fn opt_i32(obj: &serde_json::Map<String, Value>, key: &str, default: i32) -> i32 {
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
