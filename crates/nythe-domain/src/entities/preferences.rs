use crate::models::{Alias, AliasRequest};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;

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
            amoled_dark_enabled: true,
            accent_palette_key: "turkish_turquoise".to_string(),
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
