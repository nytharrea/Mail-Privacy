use crate::app_shell::{Route, Sheet};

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
