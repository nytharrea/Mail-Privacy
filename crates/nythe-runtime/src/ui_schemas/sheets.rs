use super::{ActionRowSchema, CredentialCardSchema, StatusPillSchema};
use nythe_domain::catalog::format_iso_date_short;
use nythe_domain::entities::{AccessKey, PasskeyCredential, UserAccount};
use nythe_domain::models::{Alias, CustomDomain};
use nythe_domain::tracker_db::EnrichedTrackerFinding;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManageAliasSheetSchema {
    pub status_pill_text: Option<String>,
    pub status_pill_tone: String,
    pub control_rows: Vec<ActionRowSchema>,
    pub metadata_rows: Vec<ActionRowSchema>,
    pub danger_rows: Vec<ActionRowSchema>,
}

pub fn present_manage_alias_sheet(
    alias: &Alias,
    is_web_session: bool,
    watched: bool,
) -> ManageAliasSheetSchema {
    let deleted_str = alias
        .deleted_at
        .as_ref()
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty() && !s.eq_ignore_ascii_case("null"))
        .unwrap_or("");
    let is_deleted = !deleted_str.is_empty();
    let paused_str = alias
        .paused_until
        .as_deref()
        .filter(|s| !s.trim().is_empty() && !s.eq_ignore_ascii_case("null"))
        .unwrap_or("");
    let is_paused = !paused_str.is_empty();

    let (status_pill_text, status_pill_tone) = if is_deleted {
        (
            Some(format!(
                "In Trash · Deleted {}",
                format_iso_date_short(deleted_str)
            )),
            "muted".to_string(),
        )
    } else if is_paused {
        (
            Some(format!(
                "Paused until {}",
                format_iso_date_short(paused_str)
            )),
            "paused".to_string(),
        )
    } else {
        (None, "none".to_string())
    };

    let mut control_rows = Vec::new();
    if is_deleted {
        control_rows.push(ActionRowSchema {
            action_key: "restore".into(),
            title: "Restore Deleted Alias".into(),
            description: if is_web_session {
                "Restore from Trash and resume forwarding".into()
            } else {
                "Requires Email or Passkey web session".into()
            },
            start_icon_key: "Refresh".into(),
            end_icon_key: None,
            icon_tone: "forwarded".into(),
            accent_tone: Some("forwarded".into()),
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: is_web_session,
        });
        if alias.is_custom_domain {
            control_rows.push(ActionRowSchema {
                action_key: "forget".into(),
                title: "Permanently Forget".into(),
                description: if is_web_session {
                    "Completely erase this custom-domain alias".into()
                } else {
                    "Requires Email or Passkey web session".into()
                },
                start_icon_key: "Trash".into(),
                end_icon_key: None,
                icon_tone: "error".into(),
                accent_tone: Some("error".into()),
                trailing_badge: None,
                is_switch: false,
                switch_checked: false,
                enabled: is_web_session,
            });
        }
    } else {
        control_rows.push(ActionRowSchema {
            action_key: "toggle_enabled".into(),
            title: if alias.enabled {
                "Forwarding Active".into()
            } else {
                "Forwarding Disabled".into()
            },
            description: "Toggle incoming email forwarding for this alias".into(),
            start_icon_key: "CheckCircle".into(),
            end_icon_key: None,
            icon_tone: "forwarded".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: true,
            switch_checked: alias.enabled,
            enabled: true,
        });
        if is_web_session {
            control_rows.push(ActionRowSchema {
                action_key: if is_paused { "unpause" } else { "pause" }.into(),
                title: if is_paused {
                    "Resume Alias".into()
                } else {
                    "Snooze / Pause Temporarily".into()
                },
                description: if is_paused {
                    format!(
                        "Paused until {} · Tap to resume",
                        format_iso_date_short(paused_str)
                    )
                } else {
                    "Pause incoming forwards for 1-10 hours, days, or weeks".into()
                },
                start_icon_key: if is_paused { "Play" } else { "Pause" }.into(),
                end_icon_key: None,
                icon_tone: "paused".into(),
                accent_tone: None,
                trailing_badge: None,
                is_switch: false,
                switch_checked: false,
                enabled: true,
            });
        }
        control_rows.push(ActionRowSchema {
            action_key: "toggle_watch".into(),
            title: "Watch Alias Activity".into(),
            description: "Notify when the forwarded-email counter increases (up to 25 aliases)"
                .into(),
            start_icon_key: "Bell".into(),
            end_icon_key: None,
            icon_tone: "primary".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: true,
            switch_checked: watched,
            enabled: true,
        });
        control_rows.push(ActionRowSchema {
            action_key: "toggle_pinned".into(),
            title: "Pin to Top".into(),
            description: "Keep this alias in Overview Quick Access and at the top of lists".into(),
            start_icon_key: "Pin".into(),
            end_icon_key: None,
            icon_tone: "paused".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: true,
            switch_checked: alias.pinned,
            enabled: true,
        });
    }

    let created = format_iso_date_short(alias.created_at.as_deref().unwrap_or(""));
    let updated = format_iso_date_short(alias.updated_at.as_deref().unwrap_or(""));
    let metadata_rows = vec![
        ActionRowSchema {
            action_key: "edit_description".into(),
            title: "Description / Note".into(),
            description: if alias.description.trim().is_empty() {
                "No description set".into()
            } else {
                alias.description.clone()
            },
            start_icon_key: "Notes".into(),
            end_icon_key: Some("Edit".into()),
            icon_tone: "relay".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
        ActionRowSchema {
            action_key: "edit_recipients".into(),
            title: "Target Recipients".into(),
            description: if alias.recipients.trim().is_empty() {
                "Default account recipient".into()
            } else {
                alias.recipients.clone()
            },
            start_icon_key: "Inbox".into(),
            end_icon_key: Some("Edit".into()),
            icon_tone: "forwarded".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
        ActionRowSchema {
            action_key: "edit_from_name".into(),
            title: "Sender Display Name".into(),
            description: if alias.from_name.trim().is_empty() {
                "Uses alias address".into()
            } else {
                alias.from_name.clone()
            },
            start_icon_key: "User".into(),
            end_icon_key: Some("Edit".into()),
            icon_tone: "secondary".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
        ActionRowSchema {
            action_key: "timestamps".into(),
            title: "Timestamps".into(),
            description: format!("Created {created} · Updated {updated}"),
            start_icon_key: "Clock".into(),
            end_icon_key: None,
            icon_tone: "muted".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
    ];

    let mut danger_rows = Vec::new();
    if !is_deleted {
        danger_rows.push(ActionRowSchema {
            action_key: "delete".into(),
            title: "Move to Trash".into(),
            description: "Reject incoming mail (restorable for 90 days)".into(),
            start_icon_key: "Trash".into(),
            end_icon_key: None,
            icon_tone: "error".into(),
            accent_tone: Some("error".into()),
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        });
        if alias.is_custom_domain && is_web_session {
            danger_rows.push(ActionRowSchema {
                action_key: "forget".into(),
                title: "Permanently Forget".into(),
                description: "Immediately purge this custom-domain alias".into(),
                start_icon_key: "Trash".into(),
                end_icon_key: None,
                icon_tone: "error".into(),
                accent_tone: Some("error".into()),
                trailing_badge: None,
                is_switch: false,
                switch_checked: false,
                enabled: true,
            });
        }
    }

    ManageAliasSheetSchema {
        status_pill_text,
        status_pill_tone,
        control_rows,
        metadata_rows,
        danger_rows,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSheetSchema {
    pub subtitle: String,
    pub sub_badge: String,
    pub sub_valid_until_line: Option<String>,
    pub primary_email_line: Option<String>,
    pub account_id_line: Option<String>,
    pub credentials_rows: Vec<ActionRowSchema>,
    pub totp_status_label: String,
    pub totp_action_label: String,
    pub totp_tone: String,
    pub passkey_cards: Vec<CredentialCardSchema>,
    pub access_key_cards: Vec<CredentialCardSchema>,
    pub csv_rows: Vec<ActionRowSchema>,
    pub danger_row: ActionRowSchema,
}

pub fn present_account_sheet_schema(
    account: &UserAccount,
    access_keys: &[AccessKey],
    passkeys: &[PasskeyCredential],
    alias_count: u32,
) -> AccountSheetSchema {
    let subtitle = if account.email.trim().is_empty() {
        "Subscription, 2FA, passkeys & CSV".into()
    } else {
        account.email.clone()
    };
    let sub_badge = if account.sub_status.trim().is_empty() {
        "Active".into()
    } else {
        account.sub_status.clone()
    };
    let sub_valid_until_line = (!account.sub_active_until.trim().is_empty()).then(|| {
        format!(
            "Valid Until: {}",
            format_iso_date_short(&account.sub_active_until)
        )
    });
    let primary_email_line = (!account.email.trim().is_empty()).then(|| {
        format!(
            "Primary Email: {} ({})",
            account.email,
            if account.is_active {
                "Verified"
            } else {
                "Unverified"
            }
        )
    });
    let account_id_line =
        (!account.id.trim().is_empty()).then(|| format!("Account ID: {}", account.id));

    let credentials_rows = vec![
        ActionRowSchema {
            action_key: "change_email".into(),
            title: "Change Primary Email".into(),
            description: if account.email.trim().is_empty() {
                "Update account email address".into()
            } else {
                account.email.clone()
            },
            start_icon_key: "Mail".into(),
            end_icon_key: Some("Edit".into()),
            icon_tone: "relay".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
        ActionRowSchema {
            action_key: "change_password".into(),
            title: "Change Password".into(),
            description: "Update your account login password".into(),
            start_icon_key: "Lock".into(),
            end_icon_key: Some("Edit".into()),
            icon_tone: "secondary".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
    ];

    let passkey_cards = passkeys
        .iter()
        .map(|pk| CredentialCardSchema {
            id: pk.id.clone(),
            title: "Passkey Credential".into(),
            id_line: format!("ID: {}", pk.id),
            meta_line: format!("Created: {}", format_iso_date_short(&pk.created_at)),
            delete_prompt: format!("Remove passkey credential ({}) from your account?", pk.id),
        })
        .collect();

    let access_key_cards = access_keys
        .iter()
        .map(|k| {
            let label = if k.name.trim().is_empty() {
                k.id.as_str()
            } else {
                k.name.as_str()
            };
            let meta_line = if !k.expires_at.trim().is_empty() {
                format!("Expires: {}", format_iso_date_short(&k.expires_at))
            } else {
                format!(
                    "No expiration · Created: {}",
                    format_iso_date_short(&k.created_at)
                )
            };
            CredentialCardSchema {
                id: k.id.clone(),
                title: k.name.clone(),
                id_line: format!("ID: {}", k.id),
                meta_line,
                delete_prompt: format!(
                    "Delete \"{label}\"? Active sessions using this key will stop immediately."
                ),
            }
        })
        .collect();

    let csv_rows = vec![
        ActionRowSchema {
            action_key: "export_csv".into(),
            title: "Export All Aliases as CSV".into(),
            description: format!("Export {alias_count} aliases with status, recipients, and notes"),
            start_icon_key: "Download".into(),
            end_icon_key: Some("ChevronRight".into()),
            icon_tone: "forwarded".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
        ActionRowSchema {
            action_key: "import_csv".into(),
            title: "Import Aliases from CSV".into(),
            description: "Import CSV rows (alias,description,enabled,recipients)".into(),
            start_icon_key: "Upload".into(),
            end_icon_key: Some("ChevronRight".into()),
            icon_tone: "relay".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
    ];

    let danger_row = ActionRowSchema {
        action_key: "delete_account".into(),
        title: "Delete Account Permanently".into(),
        description: "Permanently delete your account and all aliases".into(),
        start_icon_key: "Trash".into(),
        end_icon_key: None,
        icon_tone: "error".into(),
        accent_tone: Some("error".into()),
        trailing_badge: None,
        is_switch: false,
        switch_checked: false,
        enabled: true,
    };

    AccountSheetSchema {
        subtitle,
        sub_badge,
        sub_valid_until_line,
        primary_email_line,
        account_id_line,
        credentials_rows,
        totp_status_label: if account.totp_enabled {
            "Enabled".into()
        } else {
            "Disabled".into()
        },
        totp_action_label: if account.totp_enabled {
            "Disable".into()
        } else {
            "Enable".into()
        },
        totp_tone: if account.totp_enabled {
            "forwarded".into()
        } else {
            "primary".into()
        },
        passkey_cards,
        access_key_cards,
        csv_rows,
        danger_row,
    }
}

pub fn present_diagnostics_header_rows(
    log_issues_enabled: bool,
    server_health_status: &str,
) -> Vec<ActionRowSchema> {
    vec![
        ActionRowSchema {
            action_key: "check_health".into(),
            title: "Server Health Check (/livez & /readyz)".into(),
            description: if server_health_status.trim().is_empty() {
                "Tap to verify live API connectivity".into()
            } else {
                server_health_status.trim().to_string()
            },
            start_icon_key: "Server".into(),
            end_icon_key: None,
            icon_tone: "relay".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
        ActionRowSchema {
            action_key: "toggle_log_issues".into(),
            title: "Enable Diagnostics Logging".into(),
            description: "Record delivery errors, bounces, and rule-blocked emails".into(),
            start_icon_key: "Bug".into(),
            end_icon_key: None,
            icon_tone: "paused".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: true,
            switch_checked: log_issues_enabled,
            enabled: true,
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomDomainCardSchema {
    pub id: String,
    pub icon_tone: String,
    pub dns_pills: Vec<StatusPillSchema>,
}

pub fn present_custom_domain_cards(domains: &[CustomDomain]) -> Vec<CustomDomainCardSchema> {
    domains
        .iter()
        .map(|d| {
            let is_owner = d
                .owner_verified_at
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty() && !s.eq_ignore_ascii_case("null"));
            let is_mx = d
                .mx_verified_at
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty() && !s.eq_ignore_ascii_case("null"));
            let is_send = d
                .send_verified_at
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty() && !s.eq_ignore_ascii_case("null"));
            let fully = is_owner && is_mx && is_send;
            CustomDomainCardSchema {
                id: d.id.clone(),
                icon_tone: if fully { "forwarded" } else { "paused" }.into(),
                dns_pills: vec![
                    StatusPillSchema {
                        label: if is_owner { "TXT ✓" } else { "TXT Pending" }.into(),
                        tone: if is_owner { "forwarded" } else { "paused" }.into(),
                    },
                    StatusPillSchema {
                        label: if is_mx { "MX ✓" } else { "MX Pending" }.into(),
                        tone: if is_mx { "forwarded" } else { "paused" }.into(),
                    },
                    StatusPillSchema {
                        label: if is_send {
                            "SPF/DKIM ✓"
                        } else {
                            "SPF/DKIM Pending"
                        }
                        .into(),
                        tone: if is_send { "forwarded" } else { "paused" }.into(),
                    },
                ],
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackerFindingCardSchema {
    pub title: String,
    pub badge: String,
    pub tone: String,
    pub meta_line: String,
    pub technical_summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackersReportViewSchema {
    pub headline: String,
    pub summary_pills: Vec<StatusPillSchema>,
    pub items: Vec<TrackerFindingCardSchema>,
}

pub fn present_trackers_report_view(
    total: u32,
    high_severity_count: u32,
    pixel_beacon_count: u32,
    link_redirect_count: u32,
    findings: &[EnrichedTrackerFinding],
) -> TrackersReportViewSchema {
    let noun = if total == 1 { "tracker" } else { "trackers" };
    let headline = format!("Relay removed {total} {noun} before forwarding.");
    let summary_pills = vec![
        StatusPillSchema {
            label: format!("{high_severity_count} High Severity"),
            tone: "error".into(),
        },
        StatusPillSchema {
            label: format!("{pixel_beacon_count} Pixel Beacons"),
            tone: "paused".into(),
        },
        StatusPillSchema {
            label: format!("{link_redirect_count} Redirects"),
            tone: "relay".into(),
        },
    ];
    let items = findings
        .iter()
        .enumerate()
        .map(|(idx, f)| {
            let tone = match f.severity.to_ascii_lowercase().as_str() {
                "high" => "error",
                "medium" => "paused",
                _ => "relay",
            };
            TrackerFindingCardSchema {
                title: format!("{}. {}", idx + 1, f.domain),
                badge: format!("{} · {}", f.severity.to_ascii_uppercase(), f.vendor_name),
                tone: tone.into(),
                meta_line: format!(
                    "Element: {} · Reason: {} · {}",
                    f.element_label, f.reason_label, f.category
                ),
                technical_summary: f.technical_summary.clone(),
            }
        })
        .collect();
    TrackersReportViewSchema {
        headline,
        summary_pills,
        items,
    }
}
