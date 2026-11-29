//! Data-driven UI schemas for Settings, Command Hub, Manage Alias Inspector,
//! and Account Summary sheets owned by Rust.
//!
//! Native frontends render these typed sections and rows directly without duplicating
//! static descriptions, web-session capability locks, or state-to-copy branches.

use crate::app_shell::{Route, Sheet};
use nythe_domain::catalog::{format_alias_type_label, format_iso_date_short, unsubscribe_label};
use nythe_domain::entities::{
    AccessKey, AccountDefaults, PasskeyCredential, ThemePreferences, UserAccount,
};
use nythe_domain::models::{Alias, CustomDomain};
use nythe_domain::tracker_db::EnrichedTrackerFinding;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRowSchema {
    pub action_key: String,
    pub title: String,
    pub description: String,
    pub start_icon_key: String,
    pub end_icon_key: Option<String>,
    pub icon_tone: String,
    pub accent_tone: Option<String>,
    pub trailing_badge: Option<String>,
    pub is_switch: bool,
    pub switch_checked: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsSectionSchema {
    pub key: String,
    pub title: String,
    pub action_text: Option<String>,
    pub lite_banner: Option<String>,
    pub rows: Vec<ActionRowSchema>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsScreenSchema {
    pub appearance_switches: Vec<ActionRowSchema>,
    pub sections: Vec<SettingsSectionSchema>,
    pub sign_out_row: ActionRowSchema,
    pub footer_line: String,
}

#[allow(clippy::too_many_arguments)]
pub fn present_settings_schema(
    defaults: &AccountDefaults,
    theme: &ThemePreferences,
    is_web_session: bool,
    supports_dynamic_color: bool,
    biometric_enabled: bool,
    alias_search_enabled: bool,
    base_url: &str,
) -> SettingsScreenSchema {
    let edit_or_lock = if is_web_session { "Edit3" } else { "Lock" };
    let chevron_or_lock = if is_web_session {
        "ChevronRight"
    } else {
        "Lock"
    };

    let mut appearance_switches = vec![ActionRowSchema {
        action_key: "amoled_dark".into(),
        title: "Pure Black Surface (AMOLED)".into(),
        description: "True #000000 OLED background with matte carbon cards".into(),
        start_icon_key: "Contrast".into(),
        end_icon_key: None,
        icon_tone: "primary".into(),
        accent_tone: None,
        trailing_badge: None,
        is_switch: true,
        switch_checked: theme.amoled_dark_enabled,
        enabled: true,
    }];
    if supports_dynamic_color {
        appearance_switches.push(ActionRowSchema {
            action_key: "dynamic_color".into(),
            title: "Dynamic Wallpaper Accents".into(),
            description:
                "Adapt primary accent to Android wallpaper while keeping Carbon Slate surfaces"
                    .into(),
            start_icon_key: "Palette".into(),
            end_icon_key: None,
            icon_tone: "primary".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: true,
            switch_checked: theme.dynamic_color_enabled,
            enabled: true,
        });
    }
    appearance_switches.push(ActionRowSchema {
        action_key: "expressive_motion".into(),
        title: "Expressive Spring Motion".into(),
        description: "Optional spring physics across sheets and navigation".into(),
        start_icon_key: "Sparkles".into(),
        end_icon_key: None,
        icon_tone: "primary".into(),
        accent_tone: None,
        trailing_badge: None,
        is_switch: true,
        switch_checked: theme.expressive_motion_enabled && !theme.reduced_motion_enabled,
        enabled: !theme.reduced_motion_enabled,
    });
    appearance_switches.push(ActionRowSchema {
        action_key: "reduced_motion".into(),
        title: "Reduced Motion".into(),
        description: "Disable non-essential animations and transitions".into(),
        start_icon_key: "MotionOff".into(),
        end_icon_key: None,
        icon_tone: "primary".into(),
        accent_tone: None,
        trailing_badge: None,
        is_switch: true,
        switch_checked: theme.reduced_motion_enabled,
        enabled: true,
    });

    let web_only_msg = "Requires Email or Passkey web session";
    let sections = vec![
        SettingsSectionSchema {
            key: "defaults".into(),
            title: "Server Forwarding Defaults".into(),
            action_text: is_web_session.then(|| "Sync".to_string()),
            lite_banner: (!is_web_session).then(|| {
                "Access Key Lite session: server-side defaults require an Email/Passkey web session."
                    .to_string()
            }),
            rows: vec![
                ActionRowSchema {
                    action_key: "default_domain".into(),
                    title: "Default Domain".into(),
                    description: "Primary domain used when creating new aliases".into(),
                    start_icon_key: "Globe".into(),
                    end_icon_key: Some(edit_or_lock.into()),
                    icon_tone: "relay".into(),
                    accent_tone: None,
                    trailing_badge: Some(format!("@{}", defaults.default_domain)),
                    is_switch: false,
                    switch_checked: false,
                    enabled: is_web_session,
                },
                ActionRowSchema {
                    action_key: "default_recipient".into(),
                    title: "Default Recipient".into(),
                    description: if defaults.default_recipient.trim().is_empty() {
                        "Select default forwarding recipient".into()
                    } else {
                        defaults.default_recipient.clone()
                    },
                    start_icon_key: "Inbox".into(),
                    end_icon_key: Some(edit_or_lock.into()),
                    icon_tone: "forwarded".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: false,
                    switch_checked: false,
                    enabled: is_web_session,
                },
                ActionRowSchema {
                    action_key: "default_format".into(),
                    title: "Default Alias Format".into(),
                    description: format_alias_type_label(&defaults.default_format),
                    start_icon_key: "AtSign".into(),
                    end_icon_key: Some(edit_or_lock.into()),
                    icon_tone: "secondary".into(),
                    accent_tone: None,
                    trailing_badge: Some(defaults.default_format.to_ascii_uppercase()),
                    is_switch: false,
                    switch_checked: false,
                    enabled: is_web_session,
                },
                ActionRowSchema {
                    action_key: "default_from_name".into(),
                    title: "Default Sender Name".into(),
                    description: if defaults.default_from_name.trim().is_empty() {
                        "Uses the alias address when left blank".into()
                    } else {
                        defaults.default_from_name.clone()
                    },
                    start_icon_key: "User".into(),
                    end_icon_key: Some(edit_or_lock.into()),
                    icon_tone: "relay".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: false,
                    switch_checked: false,
                    enabled: is_web_session,
                },
                ActionRowSchema {
                    action_key: "include_relay_header".into(),
                    title: "Include Relay Banner Header".into(),
                    description:
                        "Show 'Sent to <alias> from <sender>' header in forwarded emails".into(),
                    start_icon_key: "Mail".into(),
                    end_icon_key: None,
                    icon_tone: "relay".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: true,
                    switch_checked: !defaults.remove_header,
                    enabled: is_web_session,
                },
                ActionRowSchema {
                    action_key: "block_trackers".into(),
                    title: "Strip Spy Pixels & Trackers".into(),
                    description:
                        "Automatically remove tracking pixels and spy links before forwarding"
                            .into(),
                    start_icon_key: "ShieldCheck".into(),
                    end_icon_key: None,
                    icon_tone: "forwarded".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: true,
                    switch_checked: defaults.block_trackers,
                    enabled: is_web_session,
                },
                ActionRowSchema {
                    action_key: "unsubscribe_behaviour".into(),
                    title: "List-Unsubscribe Action".into(),
                    description: unsubscribe_label(defaults.unsubscribe_behaviour),
                    start_icon_key: "Ban".into(),
                    end_icon_key: Some(edit_or_lock.into()),
                    icon_tone: "paused".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: false,
                    switch_checked: false,
                    enabled: is_web_session,
                },
            ],
        },
        SettingsSectionSchema {
            key: "diagnostics".into(),
            title: "Diagnostics & Delivery Logs".into(),
            action_text: None,
            lite_banner: None,
            rows: vec![
                ActionRowSchema {
                    action_key: "log_issues".into(),
                    title: "Diagnostic Issue Logging".into(),
                    description: if is_web_session {
                        "Record delivery errors, bounces, and rule blocks".into()
                    } else {
                        web_only_msg.into()
                    },
                    start_icon_key: "Bug".into(),
                    end_icon_key: None,
                    icon_tone: "paused".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: true,
                    switch_checked: defaults.log_issues,
                    enabled: is_web_session,
                },
                ActionRowSchema {
                    action_key: "open_diagnostics".into(),
                    title: "Inspect Delivery & Bounce Logs".into(),
                    description: if is_web_session {
                        "View MTA delivery logs, raw bounce files & server health".into()
                    } else {
                        web_only_msg.into()
                    },
                    start_icon_key: "Notes".into(),
                    end_icon_key: Some(chevron_or_lock.into()),
                    icon_tone: "relay".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: false,
                    switch_checked: false,
                    enabled: is_web_session,
                },
            ],
        },
        SettingsSectionSchema {
            key: "account_security".into(),
            title: "Account, Security & Backup".into(),
            action_text: None,
            lite_banner: None,
            rows: vec![
                ActionRowSchema {
                    action_key: "open_account".into(),
                    title: "Account, 2FA, Passkeys & CSV".into(),
                    description: if is_web_session {
                        "Manage TOTP, passkeys, API access keys, and CSV import/export".into()
                    } else {
                        web_only_msg.into()
                    },
                    start_icon_key: "UserCog".into(),
                    end_icon_key: Some(chevron_or_lock.into()),
                    icon_tone: "secondary".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: false,
                    switch_checked: false,
                    enabled: is_web_session,
                },
                ActionRowSchema {
                    action_key: "biometric_lock".into(),
                    title: "App Lock".into(),
                    description: "Require biometrics or device screen lock when reopening Nythe"
                        .into(),
                    start_icon_key: "Lock".into(),
                    end_icon_key: None,
                    icon_tone: "primary".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: true,
                    switch_checked: biometric_enabled,
                    enabled: true,
                },
                ActionRowSchema {
                    action_key: "alias_search".into(),
                    title: "Alias System Search & Shortcuts".into(),
                    description:
                        "Optional: exposes alias addresses to device search and launcher".into(),
                    start_icon_key: "Search".into(),
                    end_icon_key: None,
                    icon_tone: "primary".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: true,
                    switch_checked: alias_search_enabled,
                    enabled: true,
                },
                ActionRowSchema {
                    action_key: "open_backup".into(),
                    title: "Encrypted Settings Backup".into(),
                    description: "Export or restore a password-protected local backup".into(),
                    start_icon_key: "ShieldCheck".into(),
                    end_icon_key: Some("ChevronRight".into()),
                    icon_tone: "primary".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: false,
                    switch_checked: false,
                    enabled: true,
                },
                ActionRowSchema {
                    action_key: "open_announcements".into(),
                    title: "Service Announcements".into(),
                    description: "Instance updates and operational notices".into(),
                    start_icon_key: "Megaphone".into(),
                    end_icon_key: Some("ChevronRight".into()),
                    icon_tone: "relay".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: false,
                    switch_checked: false,
                    enabled: true,
                },
            ],
        },
    ];

    let sign_out_row = ActionRowSchema {
        action_key: "logout".into(),
        title: "Sign Out & Clear Cache".into(),
        description: "Wipe encrypted credentials and local cache from this device".into(),
        start_icon_key: "LogOut".into(),
        end_icon_key: None,
        icon_tone: "error".into(),
        accent_tone: Some("error".into()),
        trailing_badge: None,
        is_switch: false,
        switch_checked: false,
        enabled: true,
    };

    let footer_line = format!(
        "{} · {}",
        if is_web_session {
            "Full Web Session"
        } else {
            "Access Key Lite"
        },
        base_url
    );

    SettingsScreenSchema {
        appearance_switches,
        sections,
        sign_out_row,
        footer_line,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandHubSchema {
    pub subtitle: String,
    pub account_title: String,
    pub account_subtitle: String,
    pub rows: Vec<ActionRowSchema>,
    pub footer_line: String,
}

pub fn present_command_hub(
    base_url: &str,
    version_name: &str,
    is_web_session: bool,
    defaults: &AccountDefaults,
    account: &UserAccount,
    alias_count: u32,
) -> CommandHubSchema {
    let chevron_or_lock = if is_web_session {
        "ChevronRight"
    } else {
        "Lock"
    };
    let subtitle = if is_web_session {
        format!("Full Web Session · {alias_count} aliases")
    } else {
        format!("Access Key Lite · {alias_count} aliases")
    };
    let account_title = if !account.email.trim().is_empty() {
        account.email.clone()
    } else if !defaults.default_recipient.trim().is_empty() {
        defaults.default_recipient.clone()
    } else {
        format!("@{}", defaults.default_domain)
    };
    let account_subtitle = format!(
        "@{} · {}",
        defaults.default_domain,
        if is_web_session {
            account.sub_status.as_str()
        } else {
            "Access Key"
        }
    );
    let rows = vec![
        ActionRowSchema {
            action_key: "reverse_send".into(),
            title: "Send via Reverse Alias".into(),
            description: "Compose outgoing mail from any active alias".into(),
            start_icon_key: "Send".into(),
            end_icon_key: Some("ChevronRight".into()),
            icon_tone: "relay".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
        ActionRowSchema {
            action_key: "trackers".into(),
            title: "Trackers Report Decoder".into(),
            description: "Decode removed email trackers locally in Rust".into(),
            start_icon_key: "ShieldCheck".into(),
            end_icon_key: Some("ChevronRight".into()),
            icon_tone: "forwarded".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
        ActionRowSchema {
            action_key: "diagnostics".into(),
            title: "Delivery & Bounce Logs".into(),
            description: if is_web_session {
                "Server health & RFC-3463 bounce analyzer".into()
            } else {
                "Requires Email or Passkey session".into()
            },
            start_icon_key: "Bug".into(),
            end_icon_key: Some(chevron_or_lock.into()),
            icon_tone: "paused".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: is_web_session,
        },
        ActionRowSchema {
            action_key: "account".into(),
            title: "Account, 2FA, Passkeys & CSV".into(),
            description: if is_web_session {
                "TOTP, passkeys, API keys & CSV backup".into()
            } else {
                "Requires Email or Passkey session".into()
            },
            start_icon_key: "User".into(),
            end_icon_key: Some(chevron_or_lock.into()),
            icon_tone: "on_surface".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: is_web_session,
        },
        ActionRowSchema {
            action_key: "announcements".into(),
            title: "Service Announcements".into(),
            description: "Updates from your relay server".into(),
            start_icon_key: "Megaphone".into(),
            end_icon_key: Some("ChevronRight".into()),
            icon_tone: "relay".into(),
            accent_tone: None,
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
        ActionRowSchema {
            action_key: "logout".into(),
            title: "Sign Out & Clear Cache".into(),
            description: "Wipe local credentials and offline cache".into(),
            start_icon_key: "LogOut".into(),
            end_icon_key: Some("ChevronRight".into()),
            icon_tone: "error".into(),
            accent_tone: Some("error".into()),
            trailing_badge: None,
            is_switch: false,
            switch_checked: false,
            enabled: true,
        },
    ];

    CommandHubSchema {
        subtitle,
        account_title,
        account_subtitle,
        rows,
        footer_line: format!("{base_url} · v{version_name} · Carbon Slate v3"),
    }
}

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
pub struct StatusPillSchema {
    pub label: String,
    pub tone: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialCardSchema {
    pub id: String,
    pub title: String,
    pub id_line: String,
    pub meta_line: String,
    pub delete_prompt: String,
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

#[allow(clippy::too_many_arguments)]
pub fn plan_tab_entry_sync(
    route: Route,
    authenticated: bool,
    is_web_session: bool,
    has_stats: bool,
    has_recipients: bool,
    has_domains: bool,
    has_rules: bool,
    has_blocklist: bool,
) -> Vec<String> {
    if !authenticated || !is_web_session {
        return Vec::new();
    }
    let mut actions = Vec::new();
    match route {
        Route::Home => {
            if !has_stats {
                actions.push("stats".into());
            }
            if !has_recipients {
                actions.push("recipients".into());
            }
            if !has_domains {
                actions.push("domains".into());
            }
            if !has_rules {
                actions.push("rules".into());
            }
        }
        Route::Recipients => {
            if !has_recipients {
                actions.push("recipients".into());
            }
            if !has_domains {
                actions.push("domains".into());
            }
        }
        Route::Rules => {
            if !has_rules {
                actions.push("rules".into());
            }
            if !has_blocklist {
                actions.push("blocklist".into());
            }
            if !has_recipients {
                actions.push("recipients".into());
            }
        }
        Route::Aliases | Route::Settings => {}
    }
    actions
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetOpenPlan {
    pub allowed: bool,
    pub blocked_toast: Option<String>,
    pub sync_actions: Vec<String>,
}

pub fn plan_sheet_open(sheet: Sheet, is_web_session: bool, has_domains: bool) -> SheetOpenPlan {
    let requires_web = matches!(
        sheet,
        Sheet::Diagnostics | Sheet::Account | Sheet::StepUpAuth
    );
    if requires_web && !is_web_session {
        return SheetOpenPlan {
            allowed: false,
            blocked_toast: Some("Sign in with Email or Passkey to unlock this feature".into()),
            sync_actions: Vec::new(),
        };
    }
    let mut sync_actions = Vec::new();
    match sheet {
        Sheet::Diagnostics => sync_actions.push("diagnostics".into()),
        Sheet::Account => sync_actions.push("account".into()),
        Sheet::Announcements => sync_actions.push("announcements".into()),
        Sheet::CreateAlias if is_web_session && !has_domains => sync_actions.push("domains".into()),
        _ => {}
    }
    SheetOpenPlan {
        allowed: true,
        blocked_toast: None,
        sync_actions,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepUpPromptSchema {
    pub title: String,
    pub subtitle: String,
    pub show_passkey_cta: bool,
    pub show_password_or_divider: bool,
    pub password_button_primary: bool,
}

pub fn present_step_up_prompt(
    action_kind: &str,
    target_email: &str,
    has_password: bool,
    has_passkeys: bool,
) -> StepUpPromptSchema {
    let subtitle = match action_kind {
        "change_email" => format!(
            "Confirm your identity to update your primary email to {}.",
            target_email.trim()
        ),
        _ => "Confirm your identity before requesting account deletion.".into(),
    };
    StepUpPromptSchema {
        title: "Verify Your Identity".into(),
        subtitle,
        show_passkey_cta: has_passkeys || !has_password,
        show_password_or_divider: has_password && has_passkeys,
        password_button_primary: has_password && !has_passkeys,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickCreateCardSchema {
    pub headline: String,
    pub subtitle: String,
    pub show_created_check: bool,
}

pub fn present_quick_create_card(
    can_create_alias: bool,
    is_quick_creating: bool,
    last_quick_created: Option<&str>,
    default_subtitle: &str,
) -> QuickCreateCardSchema {
    let created = last_quick_created.filter(|s| !s.trim().is_empty());
    let headline = if !can_create_alias {
        "Alias creation paused"
    } else if is_quick_creating {
        "Creating alias..."
    } else if created.is_some() {
        "Copied to clipboard"
    } else {
        "Quick Create & Copy"
    }
    .to_string();
    QuickCreateCardSchema {
        headline,
        subtitle: created.unwrap_or(default_subtitle).to_string(),
        show_created_check: created.is_some(),
    }
}

pub fn present_rule_action_input_label(action_type: &str) -> String {
    match action_type {
        "replace_subject" => "Replacement Subject (use {subject} for original)".into(),
        "set_display_name" => "Sender Display Name".into(),
        _ => "Alias Description".into(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSimVerdictView {
    pub tone: String,
    pub headline: String,
    pub detail_line: Option<String>,
}

pub fn present_rule_sim_verdict(
    matched: bool,
    matched_conditions: u32,
    total_conditions: u32,
    effect_summaries: &[String],
    action_count: u32,
) -> RuleSimVerdictView {
    let headline = if matched {
        format!("Rule Matched ({matched_conditions}/{total_conditions})")
    } else {
        format!("No Match ({matched_conditions}/{total_conditions})")
    };
    let detail_line = matched.then(|| {
        if effect_summaries.is_empty() {
            format!("Executed: {action_count} rule action(s)")
        } else {
            format!("Executed: {}", effect_summaries.join(" · "))
        }
    });
    RuleSimVerdictView {
        tone: if matched { "forwarded" } else { "paused" }.into(),
        headline,
        detail_line,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasWatchNotificationView {
    pub title: String,
    pub body: String,
}

pub fn present_alias_watch_notification(
    alias_email: &str,
    new_forwards: i32,
) -> AliasWatchNotificationView {
    let email = alias_email.trim();
    let count = new_forwards.max(0);
    let body = if email.is_empty() {
        format!("{count} new forwarded message(s)")
    } else {
        format!("{count} new forwarded message(s) for {email}")
    };
    AliasWatchNotificationView {
        title: "Watched alias activity".into(),
        body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nythe_domain::models::AliasStats;

    #[test]
    fn settings_schema_gates_web_only_rows_in_lite_mode() {
        let defaults = AccountDefaults::default();
        let theme = ThemePreferences::default();

        let web = present_settings_schema(
            &defaults,
            &theme,
            true,
            true,
            true,
            false,
            "https://api.mailx.net",
        );
        assert_eq!(web.appearance_switches.len(), 4);
        assert!(web.sections[0].lite_banner.is_none());
        assert!(web.sections[0].rows.iter().all(|r| r.enabled));

        let lite = present_settings_schema(
            &defaults,
            &theme,
            false,
            false,
            false,
            false,
            "https://api.mailx.net",
        );
        assert_eq!(lite.appearance_switches.len(), 3);
        assert!(lite.sections[0].lite_banner.is_some());
        assert!(lite.sections[0].rows.iter().all(|r| !r.enabled));
        assert!(lite.footer_line.starts_with("Access Key Lite"));
    }

    #[test]
    fn command_hub_and_manage_alias_schemas_build_expected_rows() {
        let defaults = AccountDefaults::default();
        let account = UserAccount {
            email: "ops@nythe.dev".into(),
            ..UserAccount::default()
        };
        let hub = present_command_hub(
            "https://api.mailx.net",
            "0.6.0",
            true,
            &defaults,
            &account,
            12,
        );
        assert_eq!(hub.rows.len(), 6);
        assert_eq!(hub.account_title, "ops@nythe.dev");
        assert!(hub.footer_line.contains("v0.6.0"));

        let alias = Alias {
            id: "a1".into(),
            name: "shop@mailx.net".into(),
            description: "Shopping".into(),
            recipients: "ops@nythe.dev".into(),
            from_name: String::new(),
            enabled: true,
            pinned: false,
            wildcard: false,
            origin: 0,
            paused_until: Some("2026-12-01T10:00:00Z".into()),
            created_at: Some("2026-11-01T08:00:00Z".into()),
            updated_at: Some("2026-11-02T09:00:00Z".into()),
            deleted_at: None,
            stats: AliasStats::default(),
            is_custom_domain: true,
            is_domain_verified: Some(true),
            is_domain_enabled: true,
        };
        let sheet = present_manage_alias_sheet(&alias, true, true);
        assert!(sheet.status_pill_text.unwrap().contains("Paused until"));
        assert_eq!(sheet.control_rows.len(), 4);
        assert_eq!(sheet.metadata_rows.len(), 4);
        assert_eq!(sheet.danger_rows.len(), 2);
    }

    #[test]
    fn account_diagnostics_domains_trackers_and_sync_planners_work() {
        let account = UserAccount {
            id: "acc-1".into(),
            email: "ops@nythe.dev".into(),
            is_active: true,
            totp_enabled: true,
            sub_status: "Pro".into(),
            sub_active_until: "2027-01-01T00:00:00Z".into(),
            ..UserAccount::default()
        };
        let keys = vec![AccessKey {
            id: "k1".into(),
            created_at: "2026-11-01T00:00:00Z".into(),
            expires_at: String::new(),
            name: "Android".into(),
        }];
        let pks = vec![PasskeyCredential {
            id: "p1".into(),
            created_at: "2026-11-02T00:00:00Z".into(),
        }];
        let acc = present_account_sheet_schema(&account, &keys, &pks, 14);
        assert_eq!(acc.sub_badge, "Pro");
        assert!(acc.primary_email_line.unwrap().contains("(Verified)"));
        assert_eq!(acc.credentials_rows.len(), 2);
        assert_eq!(acc.csv_rows.len(), 2);
        assert_eq!(acc.access_key_cards[0].title, "Android");
        assert!(acc.access_key_cards[0]
            .meta_line
            .starts_with("No expiration"));

        let diag = present_diagnostics_header_rows(true, "");
        assert_eq!(diag.len(), 2);
        assert!(diag[1].switch_checked);

        let doms = present_custom_domain_cards(&[CustomDomain {
            id: "d1".into(),
            created_at: None,
            name: "priv.nythe.dev".into(),
            description: String::new(),
            recipient: String::new(),
            from_name: String::new(),
            enabled: true,
            catch_all: false,
            create_alias: false,
            owner_verified_at: Some("2026-11-01T00:00:00Z".into()),
            mx_verified_at: None,
            send_verified_at: Some("2026-11-01T00:00:00Z".into()),
        }]);
        assert_eq!(doms[0].icon_tone, "paused");
        assert_eq!(doms[0].dns_pills[0].label, "TXT ✓");
        assert_eq!(doms[0].dns_pills[1].label, "MX Pending");

        let tr = present_trackers_report_view(
            1,
            1,
            1,
            0,
            &[EnrichedTrackerFinding {
                domain: "track.example".into(),
                element: "img".into(),
                element_label: "Image".into(),
                reason: "pixel".into(),
                reason_label: "1x1 Pixel".into(),
                vendor_name: "SpyCo".into(),
                category: "Analytics".into(),
                severity: "high".into(),
                technical_summary: "1x1 beacon".into(),
            }],
        );
        assert_eq!(tr.headline, "Relay removed 1 tracker before forwarding.");
        assert_eq!(tr.items[0].tone, "error");

        let home_sync =
            plan_tab_entry_sync(Route::Home, true, true, false, false, true, false, true);
        assert_eq!(home_sync, vec!["stats", "recipients", "rules"]);
        assert!(
            plan_tab_entry_sync(Route::Home, true, false, false, false, false, false, false)
                .is_empty()
        );

        let denied = plan_sheet_open(Sheet::Account, false, false);
        assert!(!denied.allowed);
        assert!(denied.blocked_toast.is_some());
        let ok = plan_sheet_open(Sheet::CreateAlias, true, false);
        assert!(ok.allowed);
        assert_eq!(ok.sync_actions, vec!["domains"]);

        let su = present_step_up_prompt("change_email", "new@nythe.dev", true, true);
        assert!(su.subtitle.contains("new@nythe.dev"));
        assert!(su.show_passkey_cta);
        assert!(su.show_password_or_divider);
        assert!(!su.password_button_primary);

        let qc = present_quick_create_card(true, false, Some("x@mailx.net"), "Words · @mailx.net");
        assert_eq!(qc.headline, "Copied to clipboard");
        assert!(qc.show_created_check);

        assert!(present_rule_action_input_label("replace_subject").contains("{subject}"));
        let sim = present_rule_sim_verdict(true, 2, 2, &["Block message".into()], 1);
        assert_eq!(sim.tone, "forwarded");
        assert!(sim.detail_line.unwrap().contains("Block message"));

        let notif = present_alias_watch_notification("shop@mailx.net", 3);
        assert_eq!(notif.body, "3 new forwarded message(s) for shop@mailx.net");
    }
}
