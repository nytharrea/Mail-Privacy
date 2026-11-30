use nythe_runtime::skeleton;
use std::fmt;

fn json_ok<T: serde::Serialize>(data: T) -> String {
    serde_json::to_string(&serde_json::json!({
        "ok": true,
        "data": data,
    }))
    .unwrap_or_else(|_| r#"{"ok":false,"error":"Serialization error"}"#.to_string())
}

fn json_err(err: impl fmt::Display) -> String {
    serde_json::to_string(&serde_json::json!({
        "ok": false,
        "error": err.to_string(),
    }))
    .unwrap_or_else(|_| r#"{"ok":false,"error":"Serialization error"}"#.to_string())
}

#[uniffi::export]
pub fn uniffi_detect_alias_watch_events(
    previous_aliases_json: String,
    current_aliases_json: String,
    watched_ids_json: String,
) -> String {
    let previous: serde_json::Value = match serde_json::from_str(&previous_aliases_json) {
        Ok(value) => value,
        Err(error) => return json_err(error),
    };
    let current: serde_json::Value = match serde_json::from_str(&current_aliases_json) {
        Ok(value) => value,
        Err(error) => return json_err(error),
    };
    let watched: Vec<String> = match serde_json::from_str(&watched_ids_json) {
        Ok(value) => value,
        Err(error) => return json_err(error),
    };
    match nythe_domain::alias_watch::detect_alias_watch_events(&previous, &current, &watched) {
        Ok(events) => json_ok(events),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_validate_access_key(access_key: String) -> String {
    match nythe_utils::utils::validate_access_key(&access_key) {
        Ok(()) => json_ok(true),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_encode_nato_phonetic(email: String) -> String {
    json_ok(nythe_utils::utils::encode_nato_phonetic(&email))
}

#[uniffi::export]
pub fn uniffi_generate_random_suffix(length: i32) -> String {
    json_ok(nythe_utils::utils::generate_random_suffix(
        length.max(0) as usize
    ))
}

#[uniffi::export]
pub fn uniffi_format_aliases_csv(aliases_json: String) -> String {
    match skeleton::format_aliases_csv_export(&aliases_json) {
        Ok(csv) => json_ok(csv),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_get_skeleton_info() -> String {
    json_ok(skeleton::get_skeleton_info())
}

#[uniffi::export]
pub fn uniffi_simulate_rule(rule_json: String, email_context_json: String) -> String {
    match skeleton::simulate_rule_evaluation(&rule_json, &email_context_json) {
        Ok(res) => json_ok(res),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_generate_totp_token(base32_secret: String, unix_seconds: i64) -> String {
    let secs = unix_seconds.max(0) as u64;
    match skeleton::generate_totp_token(&base32_secret, secs) {
        Ok(res) => json_ok(res),
        Err(error) => json_err(error),
    }
}
