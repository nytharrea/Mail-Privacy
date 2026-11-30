use super::*;
use crate::app_shell::{Route, Sheet};
use nythe_domain::entities::{
    AccessKey, AccountDefaults, PasskeyCredential, ThemePreferences, UserAccount,
};
use nythe_domain::models::AliasStats;
use nythe_domain::models::{Alias, CustomDomain};
use nythe_domain::tracker_db::EnrichedTrackerFinding;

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
        true,
        false,
        "https://api.mailx.net",
    );
    assert_eq!(web.appearance_switches.len(), 3);
    assert!(web.sections[0].lite_banner.is_none());
    assert!(web.sections[0].rows.iter().all(|r| r.enabled));

    let lite = present_settings_schema(
        &defaults,
        &theme,
        false,
        false,
        false,
        true,
        false,
        "https://api.mailx.net",
    );
    assert_eq!(lite.appearance_switches.len(), 2);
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

    let home_sync = plan_tab_entry_sync(Route::Home, true, true, false, false, true, false, true);
    assert_eq!(home_sync, vec!["stats", "recipients", "rules"]);
    assert!(
        plan_tab_entry_sync(Route::Home, true, false, false, false, false, false, false).is_empty()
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
