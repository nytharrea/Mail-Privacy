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
pub fn uniffi_generate_reverse_alias(alias_email: String, target_email: String) -> String {
    match nythe_utils::utils::generate_reverse_alias(&alias_email, &target_email) {
        Ok(addr) => json_ok(addr),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_generate_wildcard(wildcard_alias: String, prefix: String) -> String {
    match nythe_utils::utils::generate_wildcard_on_the_fly(&wildcard_alias, &prefix) {
        Ok(addr) => json_ok(addr),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_decode_trackers_report(raw_input: String) -> String {
    match skeleton::decode_and_audit_trackers(&raw_input) {
        Ok(report) => json_ok(report),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_encode_qr_matrix(payload: String) -> String {
    match nythe_utils::utils::encode_qr_matrix(&payload) {
        Ok(matrix) => json_ok(matrix),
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
pub fn uniffi_filter_and_sort_aliases(
    aliases_json: String,
    search_query: String,
    selected_chip: String,
    sort_field: String,
    sort_descending: bool,
    pinned_first: bool,
) -> String {
    let res = skeleton::filter_and_sort_aliases(
        &aliases_json,
        &search_query,
        &selected_chip,
        &sort_field,
        sort_descending,
        pinned_first,
    );
    match res {
        Ok(list) => json_ok(list),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_compute_seven_day_telemetry(
    raw_stats_json: String,
    aliases_json: String,
    reference_epoch_secs: i64,
) -> String {
    let res =
        skeleton::compute_seven_day_telemetry(&raw_stats_json, &aliases_json, reference_epoch_secs);
    match res {
        Ok(summary) => json_ok(summary),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_format_aliases_csv(aliases_json: String) -> String {
    match skeleton::format_aliases_csv_export(&aliases_json) {
        Ok(csv) => json_ok(csv),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_parse_aliases_csv_import(
    csv_text: String,
    custom_domains_json: String,
    default_recipient: String,
) -> String {
    let res =
        skeleton::parse_aliases_csv_import(&csv_text, &custom_domains_json, &default_recipient);
    match res {
        Ok(plan) => json_ok(plan),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_get_skeleton_info() -> String {
    json_ok(skeleton::get_skeleton_info())
}

#[uniffi::export]
pub fn uniffi_inspect_openpgp_key(armored_key: String) -> String {
    json_ok(skeleton::inspect_openpgp_key_armor(&armored_key))
}

#[uniffi::export]
pub fn uniffi_simulate_rule(rule_json: String, email_context_json: String) -> String {
    match skeleton::simulate_rule_evaluation(&rule_json, &email_context_json) {
        Ok(res) => json_ok(res),
        Err(error) => json_err(error),
    }
}

#[uniffi::export]
pub fn uniffi_analyze_mta_bounce(
    log_type: String,
    status_text: String,
    message_text: String,
    remote_mta: String,
    raw_bounce: String,
) -> String {
    let report = skeleton::analyze_mta_bounce_log(
        &log_type,
        &status_text,
        &message_text,
        &remote_mta,
        &raw_bounce,
    );
    json_ok(report)
}

#[uniffi::export]
pub fn uniffi_generate_totp_token(base32_secret: String, unix_seconds: i64) -> String {
    let secs = unix_seconds.max(0) as u64;
    match skeleton::generate_totp_token(&base32_secret, secs) {
        Ok(res) => json_ok(res),
        Err(error) => json_err(error),
    }
}
