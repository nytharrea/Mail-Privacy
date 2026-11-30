use super::ActionRowSchema;
use nythe_domain::catalog::{format_alias_type_label, unsubscribe_label};
use nythe_domain::entities::{AccountDefaults, ThemePreferences, UserAccount};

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
    block_screenshots_enabled: bool,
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
            description: "Adapt primary accent to Android wallpaper while keeping AMOLED surfaces"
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
        action_key: "reduced_motion".into(),
        title: "Reduce Motion".into(),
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
                    action_key: "block_screenshots".into(),
                    title: "Block Screenshots & Recents".into(),
                    description:
                        "Hide app screens in Recents and prevent screenshots (FLAG_SECURE)"
                            .into(),
                    start_icon_key: "Shield".into(),
                    end_icon_key: None,
                    icon_tone: "primary".into(),
                    accent_tone: None,
                    trailing_badge: None,
                    is_switch: true,
                    switch_checked: block_screenshots_enabled,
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
