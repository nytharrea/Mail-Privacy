use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleCatalogSpec {
    pub condition_types: Vec<CatalogEntry>,
    pub boolean_condition_types: Vec<String>,
    pub match_types: Vec<CatalogEntry>,
    pub action_types: Vec<CatalogEntry>,
    pub text_value_actions: Vec<String>,
    pub unsubscribe_behaviours: Vec<(i32, String)>,
}

pub fn build_rule_catalog() -> RuleCatalogSpec {
    RuleCatalogSpec {
        condition_types: vec![
            CatalogEntry {
                key: "sender".to_string(),
                label: "Sender email address".to_string(),
            },
            CatalogEntry {
                key: "sender_domain".to_string(),
                label: "Sender domain".to_string(),
            },
            CatalogEntry {
                key: "sender_name".to_string(),
                label: "Sender display name".to_string(),
            },
            CatalogEntry {
                key: "subject".to_string(),
                label: "Email subject".to_string(),
            },
            CatalogEntry {
                key: "alias".to_string(),
                label: "Alias email address".to_string(),
            },
            CatalogEntry {
                key: "alias_description".to_string(),
                label: "Alias description".to_string(),
            },
            CatalogEntry {
                key: "destination".to_string(),
                label: "Destination email".to_string(),
            },
            CatalogEntry {
                key: "is_mailing_list".to_string(),
                label: "Email is from a mailing list / newsletter".to_string(),
            },
            CatalogEntry {
                key: "has_attachments".to_string(),
                label: "Email has attachments".to_string(),
            },
            CatalogEntry {
                key: "alias_is_wildcard".to_string(),
                label: "Alias is a wildcard alias".to_string(),
            },
        ],
        boolean_condition_types: vec![
            "is_mailing_list".to_string(),
            "has_attachments".to_string(),
            "alias_is_wildcard".to_string(),
        ],
        match_types: vec![
            CatalogEntry {
                key: "is".to_string(),
                label: "is exactly".to_string(),
            },
            CatalogEntry {
                key: "is_not".to_string(),
                label: "is not".to_string(),
            },
            CatalogEntry {
                key: "contains".to_string(),
                label: "contains".to_string(),
            },
            CatalogEntry {
                key: "not_contains".to_string(),
                label: "does not contain".to_string(),
            },
            CatalogEntry {
                key: "starts_with".to_string(),
                label: "starts with".to_string(),
            },
            CatalogEntry {
                key: "not_starts_with".to_string(),
                label: "does not start with".to_string(),
            },
            CatalogEntry {
                key: "ends_with".to_string(),
                label: "ends with".to_string(),
            },
            CatalogEntry {
                key: "not_ends_with".to_string(),
                label: "does not end with".to_string(),
            },
            CatalogEntry {
                key: "regex".to_string(),
                label: "matches regex".to_string(),
            },
            CatalogEntry {
                key: "not_regex".to_string(),
                label: "does not match regex".to_string(),
            },
        ],
        action_types: vec![
            CatalogEntry {
                key: "block".to_string(),
                label: "Block the email".to_string(),
            },
            CatalogEntry {
                key: "blocklist_sender".to_string(),
                label: "Add sender email to the blocklist".to_string(),
            },
            CatalogEntry {
                key: "blocklist_domain".to_string(),
                label: "Add sender domain to the blocklist".to_string(),
            },
            CatalogEntry {
                key: "replace_subject".to_string(),
                label: "Replace the subject with".to_string(),
            },
            CatalogEntry {
                key: "set_display_name".to_string(),
                label: "Set the sender name to".to_string(),
            },
            CatalogEntry {
                key: "forward_to".to_string(),
                label: "Forward to recipient(s)".to_string(),
            },
            CatalogEntry {
                key: "disable_encryption".to_string(),
                label: "Turn off PGP encryption".to_string(),
            },
            CatalogEntry {
                key: "hide_banner".to_string(),
                label: "Hide the relay banner".to_string(),
            },
            CatalogEntry {
                key: "show_banner".to_string(),
                label: "Show the relay banner".to_string(),
            },
            CatalogEntry {
                key: "deactivate_alias".to_string(),
                label: "Deactivate the alias".to_string(),
            },
            CatalogEntry {
                key: "set_alias_description".to_string(),
                label: "Set the alias description to".to_string(),
            },
            CatalogEntry {
                key: "remove_attachments".to_string(),
                label: "Remove attachments".to_string(),
            },
            CatalogEntry {
                key: "stop".to_string(),
                label: "Stop processing more rules".to_string(),
            },
        ],
        text_value_actions: vec![
            "replace_subject".to_string(),
            "set_display_name".to_string(),
            "set_alias_description".to_string(),
        ],
        unsubscribe_behaviours: vec![
            (
                0,
                "Unsubscribe from sender; if that fails, deactivate alias".to_string(),
            ),
            (1, "Deactivate alias".to_string()),
            (2, "Delete alias".to_string()),
            (3, "Block sender email address".to_string()),
            (4, "Block sender domain".to_string()),
        ],
    }
}

pub fn format_iso_date_short(raw: &str) -> String {
    let clean = raw.trim();
    if clean.is_empty() || clean.eq_ignore_ascii_case("null") {
        return "Unknown".to_string();
    }
    let (date_part, rest) = clean.split_once('T').unwrap_or((clean, ""));
    let time_part: String = rest.chars().take(5).collect();
    let parts: Vec<&str> = date_part.split('-').collect();
    if parts.len() == 3 {
        let formatted_date = format!("{}.{}.{}", parts[2], parts[1], parts[0]);
        if !time_part.is_empty() {
            format!("{} {}", formatted_date, time_part)
        } else {
            formatted_date
        }
    } else {
        clean.chars().take(16).collect()
    }
}

pub fn format_alias_type_label(format_key: &str) -> String {
    match format_key.trim().to_ascii_lowercase().as_str() {
        "words" => "Words (e.g. quiet.haze16)".to_string(),
        "random" => "Random (e.g. uf1h0xi)".to_string(),
        "uuid" => "UUID".to_string(),
        "wildcard" => "Wildcard (*)".to_string(),
        "custom" => "Custom".to_string(),
        other => other.to_string(),
    }
}

pub fn validate_pgp_armored_key(raw_key: &str) -> Result<bool, String> {
    let trimmed = raw_key.trim();
    if trimmed.is_empty() {
        return Ok(false);
    }
    if !trimmed.contains("-----BEGIN PGP PUBLIC KEY BLOCK-----")
        || !trimmed.contains("-----END PGP PUBLIC KEY BLOCK-----")
    {
        return Err(
            "PGP key must be ASCII-armored with BEGIN/END PGP PUBLIC KEY BLOCK headers."
                .to_string(),
        );
    }
    Ok(true)
}

pub fn condition_label(key: &str) -> String {
    build_rule_catalog()
        .condition_types
        .into_iter()
        .find(|e| e.key == key)
        .map(|e| e.label)
        .unwrap_or_else(|| key.to_string())
}

pub fn match_label(key: &str) -> String {
    build_rule_catalog()
        .match_types
        .into_iter()
        .find(|e| e.key == key)
        .map(|e| e.label)
        .unwrap_or_else(|| key.to_string())
}

pub fn action_label(key: &str) -> String {
    build_rule_catalog()
        .action_types
        .into_iter()
        .find(|e| e.key == key)
        .map(|e| e.label)
        .unwrap_or_else(|| key.to_string())
}

pub fn unsubscribe_label(code: i32) -> String {
    let items = build_rule_catalog().unsubscribe_behaviours;
    items
        .iter()
        .find(|(c, _)| *c == code)
        .or_else(|| items.first())
        .map(|(_, l)| l.clone())
        .unwrap_or_default()
}

pub fn access_key_expiry_options() -> Vec<(i32, String)> {
    vec![
        (7, "1 week".to_string()),
        (30, "1 month".to_string()),
        (90, "3 months".to_string()),
        (180, "6 months".to_string()),
        (365, "1 year".to_string()),
    ]
}

pub fn alias_sort_options() -> Vec<CatalogEntry> {
    vec![
        CatalogEntry {
            key: "created_at".into(),
            label: "Date Created".into(),
        },
        CatalogEntry {
            key: "updated_at".into(),
            label: "Date Updated".into(),
        },
        CatalogEntry {
            key: "name".into(),
            label: "Email Address (A-Z)".into(),
        },
        CatalogEntry {
            key: "forwards".into(),
            label: "Forwarded Count".into(),
        },
        CatalogEntry {
            key: "blocks".into(),
            label: "Blocked Count".into(),
        },
        CatalogEntry {
            key: "replies".into(),
            label: "Replied Count".into(),
        },
        CatalogEntry {
            key: "sends".into(),
            label: "Sent Count".into(),
        },
    ]
}

pub fn alias_filter_dialog_options() -> Vec<CatalogEntry> {
    vec![
        CatalogEntry {
            key: "active_inactive".into(),
            label: "All".into(),
        },
        CatalogEntry {
            key: "active".into(),
            label: "Active".into(),
        },
        CatalogEntry {
            key: "inactive".into(),
            label: "Disabled".into(),
        },
        CatalogEntry {
            key: "pinned_only".into(),
            label: "Pinned".into(),
        },
        CatalogEntry {
            key: "wildcard_only".into(),
            label: "Wildcard (*)".into(),
        },
        CatalogEntry {
            key: "high_spam".into(),
            label: "High Spam".into(),
        },
        CatalogEntry {
            key: "catch_all".into(),
            label: "Catch-all".into(),
        },
        CatalogEntry {
            key: "deleted".into(),
            label: "Trash".into(),
        },
    ]
}

pub fn pause_duration_units() -> Vec<CatalogEntry> {
    vec![
        CatalogEntry {
            key: "hours".into(),
            label: "Hours".into(),
        },
        CatalogEntry {
            key: "days".into(),
            label: "Days".into(),
        },
        CatalogEntry {
            key: "weeks".into(),
            label: "Weeks".into(),
        },
    ]
}

pub fn dark_mode_options() -> Vec<(i32, String)> {
    vec![
        (1, "Dark".to_string()),
        (-1, "System".to_string()),
        (0, "Light".to_string()),
    ]
}

pub fn default_alias_format_options() -> Vec<CatalogEntry> {
    ["words", "random", "uuid"]
        .into_iter()
        .map(|k| CatalogEntry {
            key: k.to_string(),
            label: format_alias_type_label(k),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleTemplateConditionSpec {
    pub condition_type: String,
    pub match_type: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleTemplateActionSpec {
    pub action_type: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleTemplateSpec {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub rule_name: String,
    pub operator: String,
    pub conditions: Vec<RuleTemplateConditionSpec>,
    pub actions: Vec<RuleTemplateActionSpec>,
}

/// Curated 1-tap privacy rule templates displayed in contextual empty states.
pub fn privacy_rule_templates() -> Vec<RuleTemplateSpec> {
    vec![
        RuleTemplateSpec {
            key: "block_marketing_newsletters".into(),
            title: "Block Marketing Newsletters".into(),
            subtitle: "Mailing list messages → Block automatically".into(),
            rule_name: "Block Marketing Newsletters".into(),
            operator: "AND".into(),
            conditions: vec![RuleTemplateConditionSpec {
                condition_type: "is_mailing_list".into(),
                match_type: String::new(),
                values: Vec::new(),
            }],
            actions: vec![RuleTemplateActionSpec {
                action_type: "block".into(),
                value: String::new(),
            }],
        },
        RuleTemplateSpec {
            key: "strip_wildcard_attachments".into(),
            title: "Strip Wildcard Attachments".into(),
            subtitle: "Wildcard alias + attachments → Remove attachments".into(),
            rule_name: "Strip Wildcard Attachments".into(),
            operator: "AND".into(),
            conditions: vec![
                RuleTemplateConditionSpec {
                    condition_type: "alias_is_wildcard".into(),
                    match_type: String::new(),
                    values: Vec::new(),
                },
                RuleTemplateConditionSpec {
                    condition_type: "has_attachments".into(),
                    match_type: String::new(),
                    values: Vec::new(),
                },
            ],
            actions: vec![RuleTemplateActionSpec {
                action_type: "remove_attachments".into(),
                value: String::new(),
            }],
        },
        RuleTemplateSpec {
            key: "tag_finance_alerts".into(),
            title: "Tag Finance & Bank Alerts".into(),
            subtitle: "Invoice/statement/payment subject → Tag subject".into(),
            rule_name: "Tag Finance Alerts".into(),
            operator: "AND".into(),
            conditions: vec![RuleTemplateConditionSpec {
                condition_type: "subject".into(),
                match_type: "contains".into(),
                values: vec![
                    "invoice".into(),
                    "statement".into(),
                    "payment".into(),
                    "security alert".into(),
                ],
            }],
            actions: vec![RuleTemplateActionSpec {
                action_type: "replace_subject".into(),
                value: "[Finance] Alert".into(),
            }],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_iso_date_short() {
        assert_eq!(
            format_iso_date_short("2026-11-17T16:26:45Z"),
            "17.11.2026 16:26"
        );
        assert_eq!(format_iso_date_short("null"), "Unknown");
    }

    #[test]
    fn test_validate_pgp_armored_key() {
        let valid = "-----BEGIN PGP PUBLIC KEY BLOCK-----\nabc\n-----END PGP PUBLIC KEY BLOCK-----";
        assert_eq!(validate_pgp_armored_key(valid), Ok(true));
        assert!(validate_pgp_armored_key("invalid key").is_err());
    }

    #[test]
    fn test_ui_option_catalogs_are_complete() {
        assert_eq!(access_key_expiry_options().len(), 5);
        assert_eq!(alias_sort_options().len(), 7);
        assert_eq!(alias_filter_dialog_options().len(), 8);
        assert_eq!(pause_duration_units().len(), 3);
        assert_eq!(dark_mode_options().len(), 3);
        assert_eq!(default_alias_format_options().len(), 3);
        let templates = privacy_rule_templates();
        assert_eq!(templates.len(), 3);
        let catalog = build_rule_catalog();
        for tpl in &templates {
            assert!(!tpl.conditions.is_empty());
            assert!(!tpl.actions.is_empty());
            for c in &tpl.conditions {
                assert!(catalog
                    .condition_types
                    .iter()
                    .any(|e| e.key == c.condition_type));
            }
            for a in &tpl.actions {
                assert!(catalog.action_types.iter().any(|e| e.key == a.action_type));
            }
        }
    }
}
