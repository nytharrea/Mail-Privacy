//! Lock-free network wrappers around `Mutex<AppStore>`.
//!
//! Every function here performs HTTP I/O **outside** the `AppStore` mutex so
//! slow or failing requests never block unrelated user actions (local settings,
//! switches, health checks, or optimistic mutations).

use super::{ActionOutcome, AppStore, PasskeyBeginOutcome};
use crate::workflows::KeyValueStore;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[cfg(feature = "network")]
use super::STEP_UP_REQUIRED_CODE;
#[cfg(feature = "network")]
use crate::skeleton::format_aliases_csv_export;
#[cfg(feature = "network")]
use crate::workflows::{write_cached_aliases, KEY_ACCOUNT_EMAIL};
#[cfg(feature = "network")]
use nythe_domain::entities::{
    apply_optimistic_alias_pin, apply_optimistic_alias_toggle, build_alias_update_request,
    AccessKey, Announcement, BlocklistItem, DiagnosticLog, DnsConfig, PasskeyCredential, Recipient,
    Rule,
};
#[cfg(feature = "network")]
use nythe_domain::models::{Alias, CustomDomain};
#[cfg(feature = "network")]
use serde_json::{json, Value};
#[cfg(feature = "network")]
use std::collections::HashSet;

fn lock_store(store: &Mutex<AppStore>) -> MutexGuard<'_, AppStore> {
    store.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn sync_server_defaults(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let res = client.fetch_defaults();
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(def) => {
                if let Ok(val) = serde_json::to_value(&def) {
                    s.apply_defaults_value(kv, &val);
                }
                s.ok_outcome(None, String::new())
            }
            Err(e) => s.err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).sync_server_defaults(kv)
    }
}

pub fn update_default_setting(
    mutex: &Mutex<AppStore>,
    kv: &dyn KeyValueStore,
    action: &str,
    params_json: &str,
) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let res = nythe_application::controller::execute_controller_action(
            &client,
            action,
            params_json,
        );
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(_) => {
                let params: Value =
                    serde_json::from_str(params_json).unwrap_or_else(|_| json!({}));
                match action {
                    "set_default_domain" => {
                        if let Some(v) = params.get("domain").and_then(Value::as_str) {
                            s.defaults.default_domain = v.trim().to_string();
                        }
                    }
                    "set_default_recipient" => {
                        if let Some(v) = params.get("recipient").and_then(Value::as_str) {
                            s.defaults.default_recipient = v.trim().to_string();
                        }
                    }
                    "set_alias_format" => {
                        if let Some(v) = params.get("alias_format").and_then(Value::as_str) {
                            s.defaults.default_format = v.trim().to_string();
                        }
                    }
                    "set_from_name" => {
                        if let Some(v) = params.get("from_name").and_then(Value::as_str) {
                            s.defaults.default_from_name = v.trim().to_string();
                        }
                    }
                    "set_remove_header" => {
                        if let Some(v) = params.get("remove_header").and_then(Value::as_bool) {
                            s.defaults.remove_header = v;
                        }
                    }
                    "set_block_trackers" => {
                        if let Some(v) = params.get("block_trackers").and_then(Value::as_bool) {
                            s.defaults.block_trackers = v;
                        }
                    }
                    "set_unsubscribe_behaviour" => {
                        if let Some(v) = params
                            .get("list_unsubscribe_behaviour")
                            .and_then(Value::as_i64)
                        {
                            s.defaults.unsubscribe_behaviour = v as i32;
                        }
                    }
                    "set_log_issues" => {
                        if let Some(v) = params.get("log_issues").and_then(Value::as_bool) {
                            s.defaults.log_issues = v;
                        }
                    }
                    _ => {}
                }
                s.persist_defaults(kv);
                s.bump();
                s.ok_outcome(Some("Setting updated".into()), String::new())
            }
            Err(e) => s.err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).update_default_setting(kv, action, params_json)
    }
}

pub fn check_server_health(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let client = match AppStore::build_public_client(kv) {
            Ok(c) => c,
            Err(err) => return lock_store(mutex).err_outcome(err, None, false, false),
        };
        let res = client.execute_raw_json("GET", "/livez", None);
        let mut s = lock_store(mutex);
        match res {
            Ok(_) => {
                s.server_health_status = "Healthy (200 OK)".to_string();
                s.bump();
                s.ok_outcome(Some("Server is healthy".into()), String::new())
            }
            Err(e) => {
                s.server_health_status = format!("Issue: {e}");
                s.bump();
                s.err_outcome(e.to_string(), e.error_code(), false, false)
            }
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).check_server_health(kv)
    }
}

pub fn fetch_diagnostic_logs(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let res = client.execute_raw_json("GET", "/v1/logs", None);
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(val) => {
                s.diagnostic_logs = DiagnosticLog::list_from_json(&val);
                s.bump();
                s.ok_outcome(None, String::new())
            }
            Err(e) => s.err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).fetch_diagnostic_logs(kv)
    }
}

pub fn fetch_bounce_log_file(
    mutex: &Mutex<AppStore>,
    kv: &dyn KeyValueStore,
    log_id: &str,
) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let path = format!("/v1/log/file/{}", nythe_utils::encode_path_segment(log_id));
        let res = client.execute_raw_json("GET", &path, None);
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let s = lock_store(mutex);
        match res {
            Ok(val) => {
                let text = val
                    .get("text")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| val.to_string());
                s.ok_outcome(None, text)
            }
            Err(e) => s.err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).fetch_bounce_log_file(kv, log_id)
    }
}

pub fn delete_all_diagnostic_logs(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let res = nythe_application::controller::execute_controller_action(
            &client,
            "delete_all_logs",
            "{}",
        );
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(_) => {
                s.diagnostic_logs.clear();
                s.bump();
                s.ok_outcome(Some("Diagnostic logs cleared".into()), String::new())
            }
            Err(e) => s.err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).delete_all_diagnostic_logs(kv)
    }
}

pub fn fetch_user_stats(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let res = client.execute_raw_json("GET", "/v1/user/stats", None);
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(val) => {
                s.raw_stats_json = val.to_string();
                s.bump();
                s.ok_outcome(None, String::new())
            }
            Err(e) => s.err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).fetch_user_stats(kv)
    }
}

pub fn fetch_account_and_subscription(
    mutex: &Mutex<AppStore>,
    kv: &dyn KeyValueStore,
) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let mut current_token = orig;
        let user_res = client.execute_raw_json("GET", "/v1/user", None);
        AppStore::sync_detached_rotation(kv, &client, &current_token);
        if let Some(tok) = client.current_token() {
            current_token = tok;
        }
        let user_val = match user_res {
            Ok(u) => u,
            Err(e) => {
                return lock_store(mutex).err_outcome(e.to_string(), e.error_code(), false, false);
            }
        };
        let sub_val = client.execute_raw_json("GET", "/v1/sub", None).ok();
        AppStore::sync_detached_rotation(kv, &client, &current_token);
        if let Some(tok) = client.current_token() {
            current_token = tok;
        }
        let keys_val = client.execute_raw_json("GET", "/v1/accesskeys", None).ok();
        AppStore::sync_detached_rotation(kv, &client, &current_token);
        if let Some(tok) = client.current_token() {
            current_token = tok;
        }
        let creds_val = client
            .execute_raw_json("GET", "/v1/user/credentials", None)
            .ok();
        AppStore::sync_detached_rotation(kv, &client, &current_token);

        let mut s = lock_store(mutex);
        let fallback = s.account_email.clone();
        s.user_account.apply_user_json(&user_val, &fallback);
        if !s.user_account.email.is_empty() {
            s.account_email = s.user_account.email.clone();
            let _ = kv.put_string(KEY_ACCOUNT_EMAIL, &s.account_email);
        }
        if let Some(sub) = sub_val {
            s.raw_subscription_json = sub.to_string();
            s.user_account.apply_subscription_json(&sub);
        }
        if let Some(keys) = keys_val {
            s.access_keys = AccessKey::list_from_json(&keys);
        }
        if let Some(creds) = creds_val {
            s.passkeys = PasskeyCredential::list_from_json(&creds);
        }
        s.bump();
        s.ok_outcome(None, String::new())
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).fetch_account_and_subscription(kv)
    }
}

pub fn fetch_announcements(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let res = client.execute_raw_json("GET", "/v1/announcements", None);
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(val) => {
                s.announcements = Announcement::list_from_json(&val);
                s.bump();
                s.ok_outcome(None, String::new())
            }
            Err(e) => s.err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).fetch_announcements(kv)
    }
}

pub fn fetch_recipients(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let res = client.execute_raw_json("GET", "/v1/recipients", None);
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(val) => {
                s.recipients = Recipient::list_from_json(&val);
                s.bump();
                s.ok_outcome(None, String::new())
            }
            Err(e) => s.err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).fetch_recipients(kv)
    }
}

pub fn fetch_domains(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let mut current_token = orig;
        let res = client.execute_raw_json("GET", "/v1/domains", None);
        AppStore::sync_detached_rotation(kv, &client, &current_token);
        if let Some(tok) = client.current_token() {
            current_token = tok;
        }
        let domains_val = match res {
            Ok(val) => val,
            Err(e) => {
                return lock_store(mutex).err_outcome(e.to_string(), e.error_code(), false, false);
            }
        };
        let cfg_val = client
            .execute_raw_json("GET", "/v1/domains/dns-config", None)
            .ok();
        AppStore::sync_detached_rotation(kv, &client, &current_token);

        let mut s = lock_store(mutex);
        if let Ok(parsed) = serde_json::from_value::<Vec<CustomDomain>>(domains_val) {
            s.custom_domains = parsed;
        }
        if let Some(cfg) = cfg_val {
            s.dns_config = DnsConfig::from_json_value(&cfg);
        }
        s.bump();
        s.ok_outcome(None, String::new())
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).fetch_domains(kv)
    }
}

pub fn fetch_blocklist(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, mut current_token) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let mut all_items: Vec<BlocklistItem> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut total = usize::MAX;

        for page in 1..=50usize {
            let path = format!("/v1/blocklist?page={page}&limit=50");
            let res = client.execute_raw_json("GET", &path, None);
            AppStore::sync_detached_rotation(kv, &client, &current_token);
            if let Some(tok) = client.current_token() {
                current_token = tok;
            }
            match res {
                Ok(val) => {
                    if let Some(t) = val.get("total").and_then(Value::as_u64) {
                        total = t as usize;
                    }
                    let items = val
                        .get("items")
                        .map(BlocklistItem::list_from_json)
                        .unwrap_or_default();
                    if items.is_empty() {
                        break;
                    }
                    let mut added = 0usize;
                    for item in items {
                        if !item.id.is_empty() && seen.insert(item.id.clone()) {
                            all_items.push(item);
                            added += 1;
                        }
                    }
                    if added == 0 || all_items.len() >= total {
                        break;
                    }
                }
                Err(e) => {
                    return lock_store(mutex).err_outcome(
                        e.to_string(),
                        e.error_code(),
                        false,
                        false,
                    );
                }
            }
        }
        let mut s = lock_store(mutex);
        s.blocklist = all_items;
        s.bump();
        s.ok_outcome(None, String::new())
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).fetch_blocklist(kv)
    }
}

pub fn fetch_rules(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let res = client.execute_raw_json("GET", "/v1/rules", None);
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(val) => {
                s.rules = Rule::list_from_json_sorted(&val);
                s.bump();
                s.ok_outcome(None, String::new())
            }
            Err(e) => s.err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).fetch_rules(kv)
    }
}

pub fn refresh_aliases(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, mut current_token) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let want_deleted = lock_store(mutex).filter.selected_chip == "deleted";
        let status = if want_deleted {
            "deleted".to_string()
        } else {
            "active_inactive".to_string()
        };

        let mut all_aliases: Vec<Alias> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut total = usize::MAX;

        for page in 1..=50usize {
            let filter = nythe_domain::models::AliasFilter {
                page,
                status: status.clone(),
                ..Default::default()
            };
            let res = client.fetch_aliases(&filter);
            AppStore::sync_detached_rotation(kv, &client, &current_token);
            if let Some(tok) = client.current_token() {
                current_token = tok;
            }
            match res {
                Ok(list) => {
                    if list.total > 0 {
                        total = list.total;
                    }
                    if list.aliases.is_empty() {
                        break;
                    }
                    let mut added = 0usize;
                    for alias in list.aliases {
                        if !alias.id.is_empty() && seen.insert(alias.id.clone()) {
                            all_aliases.push(alias);
                            added += 1;
                        }
                    }
                    if added == 0 || all_aliases.len() >= total {
                        break;
                    }
                }
                Err(e) => {
                    return lock_store(mutex).err_outcome(
                        e.to_string(),
                        e.error_code(),
                        false,
                        false,
                    );
                }
            }
        }

        let mut s = lock_store(mutex);
        s.aliases = all_aliases;
        if !want_deleted {
            let _ = write_cached_aliases(kv, &s.aliases);
        }
        s.bump();
        s.ok_outcome(None, String::new())
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).refresh_aliases(kv)
    }
}

pub fn toggle_alias_enabled(
    mutex: &Mutex<AppStore>,
    kv: &dyn KeyValueStore,
    alias_id: &str,
    new_enabled: bool,
) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (existing, req) = {
            let mut s = lock_store(mutex);
            let Some(existing) = s.aliases.iter().find(|a| a.id == alias_id).cloned() else {
                return s.err_outcome("Alias not found", None, false, false);
            };
            let req = build_alias_update_request(
                &existing,
                new_enabled,
                &existing.description,
                &existing.from_name,
                &existing.recipients,
            );
            apply_optimistic_alias_toggle(&mut s.aliases, alias_id, new_enabled);
            s.bump();
            (existing, req)
        };
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => {
                let mut s = lock_store(mutex);
                apply_optimistic_alias_toggle(&mut s.aliases, alias_id, existing.enabled);
                s.bump();
                return s.err_outcome(err, Some(401), false, false);
            }
        };
        let res = client.update_alias(alias_id, &req);
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(_) => {
                if s.filter.selected_chip != "deleted" {
                    let _ = write_cached_aliases(kv, &s.aliases);
                }
                let msg = if new_enabled {
                    "Alias enabled"
                } else {
                    "Alias paused"
                };
                s.ok_outcome(Some(msg.into()), String::new())
            }
            Err(e) => {
                apply_optimistic_alias_toggle(&mut s.aliases, alias_id, existing.enabled);
                s.bump();
                s.err_outcome(e.to_string(), e.error_code(), false, false)
            }
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).toggle_alias_enabled(kv, alias_id, new_enabled)
    }
}

pub fn toggle_alias_pinned(
    mutex: &Mutex<AppStore>,
    kv: &dyn KeyValueStore,
    alias_id: &str,
    new_pinned: bool,
) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let existing = {
            let mut s = lock_store(mutex);
            let Some(existing) = s.aliases.iter().find(|a| a.id == alias_id).cloned() else {
                return s.err_outcome("Alias not found", None, false, false);
            };
            apply_optimistic_alias_pin(&mut s.aliases, alias_id, new_pinned);
            s.bump();
            existing
        };
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => {
                let mut s = lock_store(mutex);
                apply_optimistic_alias_pin(&mut s.aliases, alias_id, existing.pinned);
                s.bump();
                return s.err_outcome(err, Some(401), false, false);
            }
        };
        let res = client.pin_alias(alias_id, new_pinned);
        AppStore::sync_detached_rotation(kv, &client, &orig);
        let mut s = lock_store(mutex);
        match res {
            Ok(_) => {
                if s.filter.selected_chip != "deleted" {
                    let _ = write_cached_aliases(kv, &s.aliases);
                }
                let msg = if new_pinned {
                    "Pinned alias"
                } else {
                    "Unpinned alias"
                };
                s.ok_outcome(Some(msg.into()), String::new())
            }
            Err(e) => {
                apply_optimistic_alias_pin(&mut s.aliases, alias_id, existing.pinned);
                s.bump();
                s.err_outcome(e.to_string(), e.error_code(), false, false)
            }
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).toggle_alias_pinned(kv, alias_id, new_pinned)
    }
}

pub fn pause_alias(
    mutex: &Mutex<AppStore>,
    kv: &dyn KeyValueStore,
    alias_id: &str,
    value: i32,
    unit: &str,
) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let params = json!({ "alias_id": alias_id, "value": value, "unit": unit }).to_string();
        let res = nythe_application::controller::execute_controller_action(
            &client,
            "pause_alias",
            &params,
        );
        AppStore::sync_detached_rotation(kv, &client, &orig);
        match res {
            Ok(_) => {
                let _ = refresh_aliases(mutex, kv);
                lock_store(mutex).ok_outcome(Some("Alias paused".into()), String::new())
            }
            Err(e) => lock_store(mutex).err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).pause_alias(kv, alias_id, value, unit)
    }
}

pub fn unpause_alias(
    mutex: &Mutex<AppStore>,
    kv: &dyn KeyValueStore,
    alias_id: &str,
) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let params = json!({ "alias_id": alias_id }).to_string();
        let res = nythe_application::controller::execute_controller_action(
            &client,
            "unpause_alias",
            &params,
        );
        AppStore::sync_detached_rotation(kv, &client, &orig);
        match res {
            Ok(_) => {
                let _ = refresh_aliases(mutex, kv);
                lock_store(mutex).ok_outcome(Some("Alias resumed".into()), String::new())
            }
            Err(e) => lock_store(mutex).err_outcome(e.to_string(), e.error_code(), false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).unpause_alias(kv, alias_id)
    }
}

pub fn export_aliases_csv(mutex: &Mutex<AppStore>, kv: &dyn KeyValueStore) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        if let Ok((client, orig)) = AppStore::build_detached_client(kv) {
            let res = client.execute_raw_json("GET", "/v1/aliases/export", None);
            AppStore::sync_detached_rotation(kv, &client, &orig);
            if let Ok(val) = res {
                if let Some(csv) = val.get("text").and_then(Value::as_str) {
                    if !csv.trim().is_empty() {
                        return lock_store(mutex)
                            .ok_outcome(Some("Aliases exported to CSV".into()), csv.into());
                    }
                }
            }
        }
        let s = lock_store(mutex);
        let raw_json = serde_json::to_string(&s.aliases).unwrap_or_else(|_| "[]".into());
        match format_aliases_csv_export(&raw_json) {
            Ok(csv) => s.ok_outcome(Some("Aliases exported from local cache".into()), csv),
            Err(err) => s.err_outcome(err, None, false, false),
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).export_aliases_csv(kv)
    }
}

pub fn passkey_register_begin(
    mutex: &Mutex<AppStore>,
    kv: &dyn KeyValueStore,
) -> PasskeyBeginOutcome {
    #[cfg(feature = "network")]
    {
        let _ = mutex;
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => {
                return PasskeyBeginOutcome {
                    ok: false,
                    error: Some(err),
                    options_json: String::new(),
                    ceremony_cookie: String::new(),
                    discoverable: false,
                };
            }
        };
        let res = client.passkey_register_begin();
        AppStore::sync_detached_rotation(kv, &client, &orig);
        match res {
            Ok(val) => PasskeyBeginOutcome {
                ok: true,
                error: None,
                options_json: val
                    .get("options")
                    .map(Value::to_string)
                    .unwrap_or_else(|| "{}".to_string()),
                ceremony_cookie: val
                    .get("ceremony_cookie")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                discoverable: true,
            },
            Err(e) => PasskeyBeginOutcome {
                ok: false,
                error: Some(e.to_string()),
                options_json: String::new(),
                ceremony_cookie: String::new(),
                discoverable: true,
            },
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).passkey_register_begin(kv)
    }
}

pub fn account_action(
    mutex: &Mutex<AppStore>,
    kv: &dyn KeyValueStore,
    action: &str,
    params_json: &str,
) -> ActionOutcome {
    #[cfg(feature = "network")]
    {
        let (client, orig) = match AppStore::build_detached_client(kv) {
            Ok(pair) => pair,
            Err(err) => return lock_store(mutex).err_outcome(err, Some(401), false, false),
        };
        let res = nythe_application::controller::execute_controller_action(
            &client,
            action,
            params_json,
        );
        AppStore::sync_detached_rotation(kv, &client, &orig);
        match res {
            Ok(val) => {
                let mut needs_account_refresh = false;
                let toast = {
                    let mut s = lock_store(mutex);
                    let mut toast = "Done".to_string();
                    match action {
                        "send_account_otp" => {
                            toast = "Verification code sent to your email".into();
                        }
                        "verify_account_otp" => {
                            toast = "Account email verified".into();
                            needs_account_refresh = true;
                        }
                        "delete_passkey" => {
                            toast = "Passkey removed".into();
                            needs_account_refresh = true;
                        }
                        "change_password" => toast = "Password updated".into(),
                        "change_email_with_stepup" => {
                            toast = "Email change initiated; check your inbox".into();
                            needs_account_refresh = true;
                        }
                        "initiate_totp" => {
                            s.user_account.totp_setup_secret = val
                                .get("secret")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            s.user_account.totp_setup_uri = val
                                .get("uri")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            s.bump();
                            toast = "2FA setup initialized".into();
                        }
                        "confirm_totp" => {
                            s.user_account.totp_enabled = true;
                            s.user_account.totp_setup_secret.clear();
                            s.user_account.totp_setup_uri.clear();
                            s.user_account.totp_backup_codes = val
                                .get("backup")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            s.bump();
                            toast = "2FA enabled. Save your backup codes.".into();
                        }
                        "disable_totp" => {
                            s.user_account.totp_enabled = false;
                            s.user_account.totp_backup_codes.clear();
                            s.bump();
                            toast = "2FA disabled".into();
                        }
                        "create_access_key" => {
                            s.user_account.newly_created_access_key_token = val
                                .get("token")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            s.bump();
                            needs_account_refresh = true;
                            toast = "Access key created".into();
                        }
                        "delete_access_key" => {
                            needs_account_refresh = true;
                            toast = "Access key revoked".into();
                        }
                        "request_delete_account_with_stepup" => {
                            s.user_account.delete_account_otp = val
                                .get("otp")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            s.bump();
                            toast = "Deletion confirmation code ready".into();
                        }
                        "confirm_delete_account" => {
                            s.reset_after_logout(kv);
                            toast = "Account deleted".into();
                        }
                        _ => {}
                    }
                    toast
                };
                if needs_account_refresh {
                    let _ = fetch_account_and_subscription(mutex, kv);
                }
                lock_store(mutex).ok_outcome(Some(toast), String::new())
            }
            Err(e) => {
                let code = e.error_code();
                let needs_step_up = code == Some(STEP_UP_REQUIRED_CODE);
                lock_store(mutex).err_outcome(e.to_string(), code, needs_step_up, false)
            }
        }
    }
    #[cfg(not(feature = "network"))]
    {
        lock_store(mutex).account_action(kv, action, params_json)
    }
}
