//! Headless Rust workflows for OS surfaces: Home-screen Widgets, Quick Settings Tile,
//! Autofill alias creation, periodic Alias Watch polling, Reverse-Alias quick-send,
//! and local alias search index projection.
//!
//! Android components only pass an attached `KeyValueStore` (backed by Tink/Keystore)
//! and render the typed result into RemoteViews / Tile / Autofill Dataset / Notification.

use mailx_domain::entities::{
    extract_active_standard_alias_names, normalize_api_base_url, prepend_unique_alias,
};
use mailx_domain::models::Alias;
#[cfg(any(feature = "network", test))]
use serde_json::Value;
#[cfg(feature = "network")]
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

pub const KEY_BASE_URL: &str = "base_url";
pub const KEY_ACCESS_KEY: &str = "access_key";
pub const KEY_BEARER_TOKEN: &str = "bearer_token";
pub const KEY_ACCOUNT_EMAIL: &str = "account_email";
pub const KEY_DEFAULT_DOMAIN: &str = "default_domain";
pub const KEY_DEFAULT_RECIPIENT: &str = "default_recipient";
pub const KEY_DEFAULT_FORMAT: &str = "default_format";
pub const KEY_DEFAULT_FROM_NAME: &str = "default_from_name";
pub const KEY_CACHED_ALIASES: &str = "cached_aliases";
pub const KEY_WATCHED_ALIAS_IDS: &str = "watched_alias_ids";
pub const KEY_PREVIOUS_WATCHED_ALIASES: &str = "previous_watched_aliases";
pub const KEY_ALIAS_WATCH_ENABLED: &str = "alias_watch_enabled";
pub const KEY_DARK_MODE: &str = "dark_mode_v3_mode";
pub const KEY_DYNAMIC_COLOR: &str = "dynamic_color_v6_enabled";
pub const KEY_AMOLED_DARK: &str = "amoled_dark_v3_enabled";
pub const KEY_ACCENT_PALETTE: &str = "accent_palette_v3";
pub const KEY_ALIAS_NOTE_COLOR: &str = "alias_note_color_v1";
pub const MAX_WATCHED_ALIASES: usize = 25;

/// Pure-Rust key/value storage abstraction bridged to Android's Keystore/Tink store.
pub trait KeyValueStore: Send + Sync {
    fn get_string(&self, key: &str) -> Result<Option<String>, String>;
    fn put_string(&self, key: &str, value: &str) -> Result<(), String>;
    fn delete_key(&self, key: &str) -> Result<(), String>;
}

pub fn read_str_or(store: &dyn KeyValueStore, key: &str, default: &str) -> String {
    store
        .get_string(key)
        .ok()
        .flatten()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| default.to_string())
}

pub fn read_raw_str(store: &dyn KeyValueStore, key: &str) -> String {
    store.get_string(key).ok().flatten().unwrap_or_default()
}

pub fn read_bool_or(store: &dyn KeyValueStore, key: &str, default: bool) -> bool {
    match store.get_string(key).ok().flatten() {
        Some(raw) => match raw.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => default,
        },
        None => default,
    }
}

pub fn read_i32_or(store: &dyn KeyValueStore, key: &str, default: i32) -> i32 {
    store
        .get_string(key)
        .ok()
        .flatten()
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(default)
}

pub fn read_cached_aliases(store: &dyn KeyValueStore) -> Vec<Alias> {
    let raw = read_raw_str(store, KEY_CACHED_ALIASES);
    if raw.trim().is_empty() {
        return Vec::new();
    }
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn write_cached_aliases(store: &dyn KeyValueStore, aliases: &[Alias]) -> Result<(), String> {
    let encoded = serde_json::to_string(aliases)
        .map_err(|e| format!("Failed to serialize cached aliases: {e}"))?;
    store.put_string(KEY_CACHED_ALIASES, &encoded)
}

pub fn prepend_alias_to_cached_store(
    store: &dyn KeyValueStore,
    created: &Alias,
) -> Result<(), String> {
    let mut aliases = read_cached_aliases(store);
    prepend_unique_alias(&mut aliases, created.clone());
    write_cached_aliases(store, &aliases)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickWidgetState {
    pub configured: bool,
    pub title: String,
    pub subtitle: String,
    pub last_alias: String,
    pub default_domain: String,
}

pub fn read_quick_widget_state(
    store: &dyn KeyValueStore,
    last_alias_hint: &str,
) -> QuickWidgetState {
    let configured = !read_str_or(store, KEY_BEARER_TOKEN, "").is_empty();
    let default_domain = read_str_or(store, KEY_DEFAULT_DOMAIN, "mailx.net");
    let last_alias = if !configured {
        String::new()
    } else if !last_alias_hint.trim().is_empty() {
        last_alias_hint.trim().to_string()
    } else {
        read_cached_aliases(store)
            .into_iter()
            .find(|a| !a.name.trim().is_empty())
            .map(|a| a.name)
            .unwrap_or_default()
    };

    let title = if configured {
        format!("@{default_domain}")
    } else {
        "Mailx".to_string()
    };
    let subtitle = if !configured {
        "Tap to sign in".to_string()
    } else if !last_alias.is_empty() {
        last_alias.clone()
    } else {
        "Tap + to create & copy".to_string()
    };

    QuickWidgetState {
        configured,
        title,
        subtitle,
        last_alias,
        default_domain,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickTileState {
    pub configured: bool,
    pub default_domain: String,
}

pub fn read_quick_tile_state(store: &dyn KeyValueStore) -> QuickTileState {
    QuickTileState {
        configured: !read_str_or(store, KEY_BEARER_TOKEN, "").is_empty(),
        default_domain: read_str_or(store, KEY_DEFAULT_DOMAIN, "mailx.net"),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyStatsWidgetState {
    pub configured: bool,
    pub domain_label: String,
    pub summary_label: String,
    pub total_aliases: u32,
    pub active_aliases: u32,
    pub forwards: i64,
    pub blocks: i64,
    pub replies: i64,
    pub sends: i64,
}

pub fn read_privacy_stats_widget_state(store: &dyn KeyValueStore) -> PrivacyStatsWidgetState {
    let configured = !read_str_or(store, KEY_BEARER_TOKEN, "").is_empty();
    let default_domain = read_str_or(store, KEY_DEFAULT_DOMAIN, "mailx.net");
    let mut total_aliases = 0u32;
    let mut active_aliases = 0u32;
    let mut forwards = 0i64;
    let mut blocks = 0i64;
    let mut replies = 0i64;
    let mut sends = 0i64;

    if configured {
        for alias in read_cached_aliases(store) {
            if !alias.is_deleted() {
                total_aliases = total_aliases.saturating_add(1);
                if alias.enabled {
                    active_aliases = active_aliases.saturating_add(1);
                }
            }
            forwards += alias.stats.forwards;
            blocks += alias.stats.blocks;
            replies += alias.stats.replies;
            sends += alias.stats.sends;
        }
    }

    PrivacyStatsWidgetState {
        configured,
        domain_label: if configured {
            format!("@{default_domain}")
        } else {
            "Mailx".to_string()
        },
        summary_label: if configured {
            format!("{active_aliases} active of {total_aliases} aliases")
        } else {
            "Tap to connect account".to_string()
        },
        total_aliases,
        active_aliases,
        forwards,
        blocks,
        replies,
        sends,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinnedWidgetRow {
    pub name: String,
    pub meta: String,
    pub pinned: bool,
}

pub fn read_pinned_aliases_widget_rows(
    store: &dyn KeyValueStore,
    max_items: usize,
) -> Vec<PinnedWidgetRow> {
    if read_str_or(store, KEY_BEARER_TOKEN, "").is_empty() {
        return Vec::new();
    }
    let mut candidates: Vec<(bool, i64, PinnedWidgetRow)> = read_cached_aliases(store)
        .into_iter()
        .filter(|a| !a.is_deleted() && a.enabled && !a.name.trim().is_empty())
        .map(|a| {
            let desc = a.description.trim();
            let mut meta = String::new();
            if a.pinned {
                meta.push_str("Pinned • ");
            }
            if !desc.is_empty() {
                meta.push_str(desc);
            } else {
                meta.push_str(&format!(
                    "{} fwd • {} blk",
                    a.stats.forwards, a.stats.blocks
                ));
            }
            let activity = a.total_activity();
            (
                a.pinned,
                activity,
                PinnedWidgetRow {
                    name: a.name,
                    meta,
                    pinned: a.pinned,
                },
            )
        })
        .collect();

    candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    candidates
        .into_iter()
        .take(max_items.max(1))
        .map(|(_, _, row)| row)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReverseAliasBootstrap {
    pub dark_mode_mode: i32,
    pub dynamic_color_enabled: bool,
    pub amoled_dark_enabled: bool,
    pub accent_palette_key: String,
    pub default_domain: String,
    pub default_alias: String,
    pub available_aliases: Vec<String>,
}

pub fn read_reverse_alias_bootstrap(store: &dyn KeyValueStore) -> ReverseAliasBootstrap {
    let default_domain = read_str_or(store, KEY_DEFAULT_DOMAIN, "mailx.net");
    let aliases = extract_active_standard_alias_names(&read_cached_aliases(store));
    let default_alias = aliases
        .first()
        .cloned()
        .unwrap_or_else(|| format!("example.alias@{default_domain}"));

    ReverseAliasBootstrap {
        dark_mode_mode: read_i32_or(store, KEY_DARK_MODE, -1),
        dynamic_color_enabled: read_bool_or(store, KEY_DYNAMIC_COLOR, false),
        amoled_dark_enabled: read_bool_or(store, KEY_AMOLED_DARK, false),
        accent_palette_key: read_str_or(store, KEY_ACCENT_PALETTE, "monochrome"),
        default_domain,
        default_alias,
        available_aliases: aliases,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickAliasWorkflowOutcome {
    pub ok: bool,
    pub configured: bool,
    pub alias_name: String,
    pub alias_id: String,
    pub message: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidgetRefreshOutcome {
    pub ok: bool,
    pub configured: bool,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AliasWatchPollStatus {
    Success,
    Retry,
    AuthFailed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasWatchNotification {
    pub alias_id: String,
    pub alias_email: String,
    pub new_forwards: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasWatchPollOutcome {
    pub status: AliasWatchPollStatus,
    pub notifications: Vec<AliasWatchNotification>,
}

fn current_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(feature = "network")]
fn build_workflow_client(
    store: &dyn KeyValueStore,
) -> Result<(mailx_network::MailxClient, String), String> {
    let bearer = read_str_or(store, KEY_BEARER_TOKEN, "");
    if bearer.is_empty() {
        return Err("Not signed in".to_string());
    }
    let base_url = normalize_api_base_url(&read_raw_str(store, KEY_BASE_URL));
    let access_key = read_str_or(store, KEY_ACCESS_KEY, "");
    let client = mailx_network::MailxClient::new(&base_url, true).map_err(|e| e.to_string())?;
    let key_opt = (!access_key.is_empty()).then_some(access_key);
    client.set_credentials(key_opt, Some(bearer.clone()));
    Ok((client, bearer))
}

#[cfg(feature = "network")]
fn persist_rotated_token(
    store: &dyn KeyValueStore,
    client: &mailx_network::MailxClient,
    original_token: &str,
) -> Result<String, String> {
    if let Some(current) = client.current_token() {
        let trimmed = current.trim();
        if !trimmed.is_empty() && trimmed != original_token {
            store.put_string(KEY_BEARER_TOKEN, trimmed)?;
            return Ok(trimmed.to_string());
        }
    }
    Ok(original_token.to_string())
}

/// Returns the cleaned optional description for quick alias creation.
/// Leaves the note blank when no explicit service label (such as a browser Autofill host) is given,
/// so Widget and Quick Settings Tile aliases are created without noisy auto-notes.
pub fn resolve_quick_alias_description(description_hint: &str) -> String {
    description_hint.trim().to_string()
}

/// Executes one-tap alias creation for Widget, Quick Settings Tile, or Autofill:
/// reads session & defaults from secure store, creates alias via Rust HTTP client,
/// persists any rotated session token, prepends alias into `cached_aliases`, and returns result.
pub fn execute_quick_alias_workflow(
    store: &dyn KeyValueStore,
    description_hint: &str,
    _source_tag: &str,
) -> QuickAliasWorkflowOutcome {
    let bearer = read_str_or(store, KEY_BEARER_TOKEN, "");
    if bearer.is_empty() {
        return QuickAliasWorkflowOutcome {
            ok: false,
            configured: false,
            alias_name: String::new(),
            alias_id: String::new(),
            message: "Please sign in to Mailx first".to_string(),
            error: Some("Not signed in".to_string()),
        };
    }

    #[cfg(feature = "network")]
    {
        let (client, orig_token) = match build_workflow_client(store) {
            Ok(pair) => pair,
            Err(err) => {
                return QuickAliasWorkflowOutcome {
                    ok: false,
                    configured: true,
                    alias_name: String::new(),
                    alias_id: String::new(),
                    message: err.clone(),
                    error: Some(err),
                }
            }
        };

        let mut domain = read_str_or(store, KEY_DEFAULT_DOMAIN, "");
        let mut recipient = read_str_or(store, KEY_DEFAULT_RECIPIENT, "");
        let mut format = read_str_or(store, KEY_DEFAULT_FORMAT, "").to_ascii_lowercase();
        let from_name = read_str_or(store, KEY_DEFAULT_FROM_NAME, "");

        if domain.is_empty() || recipient.is_empty() || format.is_empty() {
            if let Ok(def) = client.fetch_defaults() {
                if domain.is_empty() {
                    domain = def.domain;
                }
                if recipient.is_empty() {
                    recipient = def.recipient;
                }
                if format.is_empty() {
                    format = def.alias_format;
                }
            }
        }
        if domain.is_empty() {
            domain = "mailx.net".to_string();
        }
        if !matches!(format.as_str(), "words" | "random" | "uuid") {
            format = "words".to_string();
        }

        let description = resolve_quick_alias_description(description_hint);

        let req = mailx_domain::models::AliasRequest {
            description,
            enabled: true,
            recipients: recipient,
            from_name,
            format,
            domain,
            wildcard_local_part: None,
            wildcard_delimiter: None,
            local_part: None,
        };

        let res = client.create_alias(&req);
        let _ = persist_rotated_token(store, &client, &orig_token);

        match res {
            Ok(created) => {
                let _ = prepend_alias_to_cached_store(store, &created.alias);
                let name = created.alias.name.clone();
                QuickAliasWorkflowOutcome {
                    ok: !name.is_empty(),
                    configured: true,
                    alias_name: name.clone(),
                    alias_id: created.alias.id,
                    message: format!("Created & copied: {name}"),
                    error: None,
                }
            }
            Err(err) => {
                let msg = err.to_string();
                QuickAliasWorkflowOutcome {
                    ok: false,
                    configured: true,
                    alias_name: String::new(),
                    alias_id: String::new(),
                    message: msg.clone(),
                    error: Some(msg),
                }
            }
        }
    }

    #[cfg(not(feature = "network"))]
    {
        let _ = (
            resolve_quick_alias_description(description_hint),
            current_epoch_secs(),
        );
        QuickAliasWorkflowOutcome {
            ok: false,
            configured: true,
            alias_name: String::new(),
            alias_id: String::new(),
            message: "Network support is disabled in this build.".to_string(),
            error: Some("Network support is disabled".to_string()),
        }
    }
}

/// Refreshes cached aliases for PrivacyStats & Pinned widgets from the Mailx API.
pub fn execute_refresh_stats_widget_workflow(store: &dyn KeyValueStore) -> WidgetRefreshOutcome {
    let bearer = read_str_or(store, KEY_BEARER_TOKEN, "");
    if bearer.is_empty() {
        return WidgetRefreshOutcome {
            ok: false,
            configured: false,
            message: "Sign in to Mailx first".to_string(),
        };
    }

    #[cfg(feature = "network")]
    {
        let (client, orig_token) = match build_workflow_client(store) {
            Ok(pair) => pair,
            Err(err) => {
                return WidgetRefreshOutcome {
                    ok: false,
                    configured: true,
                    message: err,
                }
            }
        };
        let filter = mailx_domain::models::AliasFilter {
            page: 1,
            status: "active_inactive".to_string(),
            ..Default::default()
        };
        let res = client.fetch_aliases(&filter);
        let _ = persist_rotated_token(store, &client, &orig_token);
        match res {
            Ok(list) => {
                if let Err(err) = write_cached_aliases(store, &list.aliases) {
                    return WidgetRefreshOutcome {
                        ok: false,
                        configured: true,
                        message: err,
                    };
                }
                WidgetRefreshOutcome {
                    ok: true,
                    configured: true,
                    message: "Mailx stats updated".to_string(),
                }
            }
            Err(err) => WidgetRefreshOutcome {
                ok: false,
                configured: true,
                message: err.to_string(),
            },
        }
    }

    #[cfg(not(feature = "network"))]
    {
        WidgetRefreshOutcome {
            ok: false,
            configured: true,
            message: "Network support is disabled in this build.".to_string(),
        }
    }
}

/// Runs the complete periodic watched-alias check in Rust:
/// paginates up to 100 pages until all watched IDs are found, persists token rotations,
/// computes forward deltas via `detect_alias_watch_events`, and saves the trimmed baseline.
pub fn execute_alias_watch_poll_workflow(store: &dyn KeyValueStore) -> AliasWatchPollOutcome {
    let configured = !read_str_or(store, KEY_BEARER_TOKEN, "").is_empty();
    let watch_enabled = read_bool_or(store, KEY_ALIAS_WATCH_ENABLED, false);
    if !configured || !watch_enabled {
        return AliasWatchPollOutcome {
            status: AliasWatchPollStatus::Success,
            notifications: Vec::new(),
        };
    }

    let watched_raw = read_raw_str(store, KEY_WATCHED_ALIAS_IDS);
    let watched_ids: Vec<String> = serde_json::from_str::<Vec<String>>(&watched_raw)
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .fold(Vec::new(), |mut acc, id| {
            if !acc.contains(&id) && acc.len() < MAX_WATCHED_ALIASES {
                acc.push(id);
            }
            acc
        });

    if watched_ids.is_empty() {
        return AliasWatchPollOutcome {
            status: AliasWatchPollStatus::Success,
            notifications: Vec::new(),
        };
    }

    #[cfg(feature = "network")]
    {
        let (client, mut current_token) = match build_workflow_client(store) {
            Ok(pair) => pair,
            Err(_) => {
                return AliasWatchPollOutcome {
                    status: AliasWatchPollStatus::Retry,
                    notifications: Vec::new(),
                }
            }
        };

        let watched_set: HashSet<&str> = watched_ids.iter().map(String::as_str).collect();
        let mut current_watched: Vec<Value> = Vec::new();
        let mut seen_ids: HashSet<String> = HashSet::new();

        for page in 1..=100usize {
            let filter = mailx_domain::models::AliasFilter {
                page,
                status: "active_inactive".to_string(),
                ..Default::default()
            };
            let res = client.fetch_aliases(&filter);
            if let Ok(next_tok) = persist_rotated_token(store, &client, &current_token) {
                current_token = next_tok;
            }
            let batch = match res {
                Ok(list) => list.aliases,
                Err(err) => {
                    let code = err.error_code().unwrap_or(0);
                    return AliasWatchPollOutcome {
                        status: if code == 401 || code == 403 {
                            AliasWatchPollStatus::AuthFailed
                        } else {
                            AliasWatchPollStatus::Retry
                        },
                        notifications: Vec::new(),
                    };
                }
            };
            if batch.is_empty() {
                break;
            }
            let mut added = 0usize;
            for alias in batch {
                if !alias.id.is_empty() && seen_ids.insert(alias.id.clone()) {
                    if watched_set.contains(alias.id.as_str()) {
                        if let Ok(val) = serde_json::to_value(&alias) {
                            current_watched.push(val);
                        }
                    }
                    added += 1;
                }
            }
            if watched_ids.iter().all(|id| seen_ids.contains(id)) || added == 0 {
                break;
            }
            if page == 100 {
                return AliasWatchPollOutcome {
                    status: AliasWatchPollStatus::Retry,
                    notifications: Vec::new(),
                };
            }
        }

        let prev_raw = read_raw_str(store, KEY_PREVIOUS_WATCHED_ALIASES);
        let prev_val: Value =
            serde_json::from_str(&prev_raw).unwrap_or_else(|_| Value::Array(Vec::new()));
        let current_val = Value::Array(current_watched.clone());

        let events = match mailx_domain::alias_watch::detect_alias_watch_events(
            &prev_val,
            &current_val,
            &watched_ids,
        ) {
            Ok(ev) => ev,
            Err(_) => {
                return AliasWatchPollOutcome {
                    status: AliasWatchPollStatus::Retry,
                    notifications: Vec::new(),
                }
            }
        };

        let mut next_baseline: Vec<Value> = Vec::new();
        if let Some(prev_arr) = prev_val.as_array() {
            for old in prev_arr {
                if let Some(id) = old.get("id").and_then(Value::as_str) {
                    if watched_set.contains(id) && !seen_ids.contains(id) {
                        next_baseline.push(old.clone());
                    }
                }
            }
        }
        next_baseline.extend(current_watched);

        if let Ok(encoded) = serde_json::to_string(&next_baseline) {
            if store
                .put_string(KEY_PREVIOUS_WATCHED_ALIASES, &encoded)
                .is_err()
            {
                return AliasWatchPollOutcome {
                    status: AliasWatchPollStatus::Retry,
                    notifications: Vec::new(),
                };
            }
        }

        AliasWatchPollOutcome {
            status: AliasWatchPollStatus::Success,
            notifications: events
                .into_iter()
                .map(|e| AliasWatchNotification {
                    alias_id: e.alias_id,
                    alias_email: e.alias_email,
                    new_forwards: e.new_forwards,
                })
                .collect(),
        }
    }

    #[cfg(not(feature = "network"))]
    {
        let _ = normalize_api_base_url;
        AliasWatchPollOutcome {
            status: AliasWatchPollStatus::Retry,
            notifications: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutofillSuggestionEntry {
    pub address: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutofillFillPlan {
    pub configured: bool,
    pub service_label: String,
    pub default_domain: String,
    pub suggestions: Vec<AutofillSuggestionEntry>,
    pub create_title: String,
    pub create_subtitle: String,
}

/// Computes the complete Android Autofill fill plan in Rust from the secure store:
/// ranks matching active aliases and formats both existing suggestions and the 1-tap create dataset.
pub fn read_autofill_fill_plan(
    store: &dyn KeyValueStore,
    host_or_package: &str,
    max_suggestions: usize,
) -> AutofillFillPlan {
    let configured = !read_str_or(store, KEY_BEARER_TOKEN, "").is_empty();
    let default_domain = read_str_or(store, KEY_DEFAULT_DOMAIN, "mailx.net");
    if !configured {
        return AutofillFillPlan {
            configured: false,
            service_label: String::new(),
            default_domain,
            suggestions: Vec::new(),
            create_title: String::new(),
            create_subtitle: String::new(),
        };
    }

    let service_label = mailx_domain::alias_engine::extract_service_label(host_or_package);
    let cached = read_cached_aliases(store);
    let ranked = mailx_domain::alias_engine::resolve_autofill_suggestions(
        &cached,
        host_or_package,
        current_epoch_secs() as i64,
        max_suggestions.max(1),
    );
    let suggestions = ranked
        .into_iter()
        .take(max_suggestions.max(1))
        .filter_map(|row| {
            let address = if !row.domain.trim().is_empty() {
                format!("{}@{}", row.local, row.domain)
            } else {
                row.local
            };
            if address.trim().is_empty() {
                return None;
            }
            let subtitle = if !row.description.trim().is_empty() {
                row.description
            } else if row.pinned {
                "Pinned Mailx alias".to_string()
            } else {
                "Mailx alias".to_string()
            };
            Some(AutofillSuggestionEntry { address, subtitle })
        })
        .collect();

    let create_title = if !service_label.trim().is_empty() {
        format!("New Mailx alias for {service_label}")
    } else {
        "Create new Mailx alias".to_string()
    };
    let create_subtitle = format!("Generate on @{default_domain} & fill");

    AutofillFillPlan {
        configured: true,
        service_label,
        default_domain,
        suggestions,
        create_title,
        create_subtitle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mailx_domain::models::AliasStats;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct MemStore(Mutex<HashMap<String, String>>);

    impl MemStore {
        fn set(&self, k: &str, v: &str) {
            self.0.lock().unwrap().insert(k.to_string(), v.to_string());
        }
    }

    impl KeyValueStore for MemStore {
        fn get_string(&self, key: &str) -> Result<Option<String>, String> {
            Ok(self.0.lock().unwrap().get(key).cloned())
        }
        fn put_string(&self, key: &str, value: &str) -> Result<(), String> {
            self.0
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
            Ok(())
        }
        fn delete_key(&self, key: &str) -> Result<(), String> {
            self.0.lock().unwrap().remove(key);
            Ok(())
        }
    }

    fn sample_alias(id: &str, name: &str, pinned: bool, enabled: bool, fwds: i64) -> Alias {
        Alias {
            id: id.into(),
            created_at: None,
            updated_at: None,
            deleted_at: None,
            name: name.into(),
            enabled,
            description: String::new(),
            recipients: "me@example.com".into(),
            from_name: String::new(),
            wildcard: false,
            origin: 0,
            pinned,
            paused_until: None,
            stats: AliasStats {
                forwards: fwds,
                blocks: 2,
                replies: 1,
                sends: 0,
            },
            is_custom_domain: false,
            is_domain_verified: Some(true),
            is_domain_enabled: true,
        }
    }

    #[test]
    fn quick_widget_and_privacy_stats_and_pinned_rows_compute_from_store() {
        let store = MemStore::default();
        assert!(!read_quick_widget_state(&store, "").configured);
        assert_eq!(
            read_privacy_stats_widget_state(&store).domain_label,
            "Mailx"
        );
        assert!(read_pinned_aliases_widget_rows(&store, 12).is_empty());

        store.set(KEY_BEARER_TOKEN, "cookie:abc");
        store.set(KEY_DEFAULT_DOMAIN, "zeropost.net");
        let a1 = sample_alias("1", "one@zeropost.net", false, true, 50);
        let a2 = sample_alias("2", "two@zeropost.net", true, true, 5);
        let mut a3 = sample_alias("3", "del@zeropost.net", false, false, 9);
        a3.deleted_at = Some(Value::String("2026-01-01T00:00:00Z".into()));
        write_cached_aliases(&store, &[a1, a2, a3]).unwrap();

        let quick = read_quick_widget_state(&store, "");
        assert!(quick.configured);
        assert_eq!(quick.title, "@zeropost.net");
        assert_eq!(quick.last_alias, "one@zeropost.net");

        let quick_custom = read_quick_widget_state(&store, "Copied!");
        assert_eq!(quick_custom.subtitle, "Copied!");

        let tile = read_quick_tile_state(&store);
        assert!(tile.configured);
        assert_eq!(tile.default_domain, "zeropost.net");

        let stats = read_privacy_stats_widget_state(&store);
        assert_eq!(stats.total_aliases, 2);
        assert_eq!(stats.active_aliases, 2);
        assert_eq!(stats.forwards, 64);

        let pinned = read_pinned_aliases_widget_rows(&store, 12);
        assert_eq!(pinned.len(), 2);
        assert_eq!(pinned[0].name, "two@zeropost.net");
        assert!(pinned[0].meta.starts_with("Pinned • "));
        assert_eq!(pinned[1].name, "one@zeropost.net");
    }

    #[test]
    fn reverse_alias_bootstrap_filters_out_disabled_and_wildcard() {
        let store = MemStore::default();
        store.set(KEY_DEFAULT_DOMAIN, "mailx.net");
        store.set(KEY_DARK_MODE, "1");
        store.set(KEY_AMOLED_DARK, "true");
        let a1 = sample_alias("1", "good@mailx.net", false, true, 1);
        let mut a2 = sample_alias("2", "*@mailx.net", false, true, 1);
        a2.wildcard = true;
        let a3 = sample_alias("3", "off@mailx.net", false, false, 1);
        write_cached_aliases(&store, &[a1, a2, a3]).unwrap();

        let boot = read_reverse_alias_bootstrap(&store);
        assert_eq!(boot.dark_mode_mode, 1);
        assert!(boot.amoled_dark_enabled);
        assert_eq!(boot.available_aliases, vec!["good@mailx.net".to_string()]);
        assert_eq!(boot.default_alias, "good@mailx.net");
    }

    #[test]
    fn reverse_alias_bootstrap_falls_back_when_no_active_standard_aliases() {
        let store = MemStore::default();
        store.set(KEY_DEFAULT_DOMAIN, "custom.tld");
        let boot = read_reverse_alias_bootstrap(&store);
        assert!(boot.available_aliases.is_empty());
        assert_eq!(boot.default_alias, "example.alias@custom.tld");
    }

    #[test]
    fn prepend_alias_to_cached_store_deduplicates_and_puts_first() {
        let store = MemStore::default();
        let a1 = sample_alias("1", "first@mailx.net", false, true, 0);
        let a2 = sample_alias("2", "second@mailx.net", false, true, 0);
        write_cached_aliases(&store, std::slice::from_ref(&a1)).unwrap();
        prepend_alias_to_cached_store(&store, &a2).unwrap();
        prepend_alias_to_cached_store(&store, &a1).unwrap();
        let list = read_cached_aliases(&store);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, "1");
        assert_eq!(list[1].id, "2");
    }

    #[test]
    fn prepend_alias_recovers_from_corrupt_cached_json() {
        let store = MemStore::default();
        store.set(KEY_CACHED_ALIASES, "{not-an-array");
        let a1 = sample_alias("1", "fresh@mailx.net", false, true, 0);
        prepend_alias_to_cached_store(&store, &a1).unwrap();
        let list = read_cached_aliases(&store);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "fresh@mailx.net");
    }

    #[test]
    fn autofill_fill_plan_handles_unauthenticated_and_ranks_matching_aliases() {
        let store = MemStore::default();
        let empty_plan = read_autofill_fill_plan(&store, "github.com", 3);
        assert!(!empty_plan.configured);
        assert!(empty_plan.suggestions.is_empty());

        store.set(KEY_BEARER_TOKEN, "cookie:ok");
        store.set(KEY_DEFAULT_DOMAIN, "zeropost.net");
        let mut gh = sample_alias("1", "gh.dev@zeropost.net", false, true, 12);
        gh.description = "GitHub account".into();
        let pinned = sample_alias("2", "primary@zeropost.net", true, true, 4);
        write_cached_aliases(&store, &[pinned, gh]).unwrap();

        let plan = read_autofill_fill_plan(&store, "https://github.com/login", 3);
        assert!(plan.configured);
        assert_eq!(plan.default_domain, "zeropost.net");
        assert!(plan.create_title.contains("New Mailx alias"));
        assert_eq!(plan.create_subtitle, "Generate on @zeropost.net & fill");
        assert!(!plan.suggestions.is_empty());
        assert_eq!(plan.suggestions[0].address, "gh.dev@zeropost.net");
        assert_eq!(plan.suggestions[0].subtitle, "GitHub account");
    }

    #[test]
    fn quick_alias_workflow_reports_unconfigured_without_bearer_token() {
        let store = MemStore::default();
        let out = execute_quick_alias_workflow(&store, "GitHub", "Autofill");
        assert!(!out.ok);
        assert!(!out.configured);
        assert!(out.error.is_some());
        assert_eq!(resolve_quick_alias_description(""), "");
        assert_eq!(resolve_quick_alias_description("   "), "");
        assert_eq!(resolve_quick_alias_description("  GitHub  "), "GitHub");
    }
}
