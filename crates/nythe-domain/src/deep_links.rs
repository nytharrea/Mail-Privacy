//! Deep-link, incoming OS intent, RFC 6068 `mailto:` extraction, and device search /
//! launcher shortcut projection owned by Rust.

use crate::models::Alias;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncomingIntentRoute {
    pub watched_alias_id: Option<String>,
    pub trackers_report_url: Option<String>,
    pub quick_create_alias: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchIndexAliasDoc {
    pub id: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AliasShortcutSpec {
    pub shortcut_id: String,
    pub alias_id: String,
    pub short_label: String,
    pub long_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AliasSearchProjection {
    pub documents: Vec<SearchIndexAliasDoc>,
    pub shortcuts: Vec<AliasShortcutSpec>,
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn percent_decode_utf8(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_nibble(bytes[i + 1]), hex_nibble(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| input.to_string())
}

/// Parses incoming OS intents (`ACTION_VIEW`, `ACTION_SEND`, quick-create shortcuts,
/// and watched-alias notifications) into typed Rust route directives.
pub fn parse_incoming_launch_intent(
    action: &str,
    data_uri: &str,
    extra_text: &str,
    extra_watched_alias_id: &str,
    extra_quick_create: bool,
) -> IncomingIntentRoute {
    let watched = extra_watched_alias_id.trim();
    let watched_alias_id = (!watched.is_empty()).then(|| watched.to_string());

    let quick_create_alias =
        extra_quick_create || action.trim() == "dev.nythe.app.action.QUICK_CREATE_ALIAS";

    let trackers_report_url = match action.trim() {
        "android.intent.action.VIEW" => {
            let clean = data_uri.trim();
            if clean.to_ascii_lowercase().contains("trackers-report") {
                Some(clean.to_string())
            } else {
                None
            }
        }
        "android.intent.action.SEND" => {
            let clean = extra_text.trim();
            if clean.to_ascii_lowercase().contains("trackers-report#") {
                Some(clean.to_string())
            } else {
                None
            }
        }
        _ => None,
    };

    IncomingIntentRoute {
        watched_alias_id,
        trackers_report_url,
        quick_create_alias,
    }
}

/// Extracts a target recipient email from Android `ACTION_SENDTO` (`mailto:...`)
/// or `ACTION_PROCESS_TEXT` intents, decoding RFC 6068 percent-encoding safely.
pub fn extract_reverse_send_target_email(
    action: &str,
    scheme_specific_part: &str,
    process_text: &str,
) -> String {
    match action.trim() {
        "android.intent.action.SENDTO" => {
            let raw = scheme_specific_part
                .split('?')
                .next()
                .unwrap_or("")
                .split(',')
                .next()
                .unwrap_or("")
                .trim();
            percent_decode_utf8(raw).trim().to_string()
        }
        "android.intent.action.PROCESS_TEXT" => {
            let candidate = process_text.trim();
            if candidate.contains('@') && !candidate.chars().any(char::is_whitespace) {
                candidate.to_string()
            } else if candidate.contains('@') {
                candidate
                    .split_whitespace()
                    .find(|tok| tok.contains('@'))
                    .map(|tok| tok.trim_matches(|c: char| matches!(c, '<' | '>' | ',' | ';' | '"')))
                    .unwrap_or("")
                    .to_string()
            } else {
                String::new()
            }
        }
        _ => String::new(),
    }
}

fn is_alias_deleted(alias: &Alias) -> bool {
    alias
        .deleted_at
        .as_ref()
        .and_then(|v| v.as_str())
        .map(|s| !s.trim().is_empty() && !s.eq_ignore_ascii_case("null"))
        .unwrap_or(false)
}

/// Projects cached aliases into device-local AppSearch documents and capped dynamic
/// launcher shortcuts, excluding deleted aliases and disabled shortcuts.
pub fn project_alias_search_index(aliases: &[Alias], max_shortcuts: u32) -> AliasSearchProjection {
    let mut documents = Vec::new();
    let mut shortcuts = Vec::new();
    let cap = max_shortcuts.min(4) as usize;

    for alias in aliases {
        if is_alias_deleted(alias) || alias.id.trim().is_empty() || alias.name.trim().is_empty() {
            continue;
        }
        documents.push(SearchIndexAliasDoc {
            id: alias.id.clone(),
            email: alias.name.clone(),
        });
        if alias.enabled && shortcuts.len() < cap {
            shortcuts.push(AliasShortcutSpec {
                shortcut_id: format!("nythe_alias_{}", alias.id),
                alias_id: alias.id.clone(),
                short_label: alias.name.chars().take(40).collect(),
                long_label: alias.name.chars().take(80).collect(),
            });
        }
    }

    AliasSearchProjection {
        documents,
        shortcuts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::AliasStats;

    #[test]
    fn parses_trackers_quick_create_and_watched_intents() {
        let view = parse_incoming_launch_intent(
            "android.intent.action.VIEW",
            "https://mailx.net/trackers-report#abc123",
            "",
            "",
            false,
        );
        assert_eq!(
            view.trackers_report_url.as_deref(),
            Some("https://mailx.net/trackers-report#abc123")
        );
        assert!(!view.quick_create_alias);

        let send = parse_incoming_launch_intent(
            "android.intent.action.SEND",
            "",
            "https://relay.test/trackers-report#xyz",
            "a-42",
            true,
        );
        assert_eq!(send.watched_alias_id.as_deref(), Some("a-42"));
        assert_eq!(
            send.trackers_report_url.as_deref(),
            Some("https://relay.test/trackers-report#xyz")
        );
        assert!(send.quick_create_alias);

        let quick = parse_incoming_launch_intent(
            "dev.nythe.app.action.QUICK_CREATE_ALIAS",
            "",
            "",
            "",
            false,
        );
        assert!(quick.quick_create_alias);
    }

    #[test]
    fn extracts_mailto_and_process_text_recipients() {
        assert_eq!(
            extract_reverse_send_target_email(
                "android.intent.action.SENDTO",
                "alice%2Btag@example.com?subject=Hi",
                ""
            ),
            "alice+tag@example.com"
        );
        assert_eq!(
            extract_reverse_send_target_email(
                "android.intent.action.PROCESS_TEXT",
                "",
                "Contact <bob@example.org> today"
            ),
            "bob@example.org"
        );
        assert_eq!(
            extract_reverse_send_target_email("android.intent.action.PROCESS_TEXT", "", "no email"),
            ""
        );
    }

    #[test]
    fn percent_decode_does_not_panic_on_multibyte_utf8_after_percent() {
        assert_eq!(percent_decode_utf8("%aé@example.com"), "%aé@example.com");
        assert_eq!(percent_decode_utf8("%é@example.com"), "%é@example.com");
        assert_eq!(
            extract_reverse_send_target_email(
                "android.intent.action.SENDTO",
                "%aé@example.com",
                ""
            ),
            "%aé@example.com"
        );
    }

    #[test]
    fn projects_search_docs_and_caps_shortcuts_excluding_deleted() {
        let mk = |id: &str, name: &str, enabled: bool, deleted: bool| Alias {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            recipients: String::new(),
            from_name: String::new(),
            enabled,
            pinned: false,
            wildcard: false,
            origin: 0,
            paused_until: None,
            created_at: None,
            updated_at: None,
            deleted_at: deleted.then(|| serde_json::Value::String("2026-11-01".into())),
            stats: AliasStats::default(),
            is_custom_domain: false,
            is_domain_verified: Some(true),
            is_domain_enabled: true,
        };
        let proj = project_alias_search_index(
            &[
                mk("1", "a@mailx.net", true, false),
                mk("2", "b@mailx.net", false, false),
                mk("3", "c@mailx.net", true, true),
                mk("4", "d@mailx.net", true, false),
            ],
            10,
        );
        assert_eq!(proj.documents.len(), 3);
        assert_eq!(proj.shortcuts.len(), 2);
        assert_eq!(proj.shortcuts[0].shortcut_id, "nythe_alias_1");
    }
}
