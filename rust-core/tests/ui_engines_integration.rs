//! End-to-end integration tests for the Rust-owned UI design, geometry, chart,
//! WebAuthn, deep-link, form validator, and screen schema engines exposed via UniFFI.

#![cfg(feature = "uniffi")]

use nythe_core::uniffi_api::{
    DailyTelemetryPoint, OverviewSnapshot, Route, Sheet, SubscriptionBanner, TrackerFindingRecord,
    TrackersReportResult,
};
use nythe_core::uniffi_records::{
    AccessKeyRecord, AccountDefaultsRecord, AliasDetailRecord, BlocklistRecord, CustomDomainRecord,
    DiagnosticLogRecord, PasskeyRecord, RecipientRecord, RuleActionRecord, RuleConditionRecord,
    RuleRecord, SecurityPostureCheckRecord, SecurityPostureRecord, ThemePreferencesRecord,
    UserAccountRecord,
};
use nythe_core::uniffi_ui::{
    uniffi_accent_palette_catalog, uniffi_active_standard_alias_names,
    uniffi_app_icon_palette_catalog, uniffi_brand_emblem_geometry,
    uniffi_can_submit_account_deletion, uniffi_can_submit_backup_password,
    uniffi_can_submit_custom_domain, uniffi_can_submit_password_change,
    uniffi_can_submit_password_reset, uniffi_chart_hit_index, uniffi_classify_passkey_error,
    uniffi_core_fifty_one_icon_keys, uniffi_derive_user_initials, uniffi_extract_digits_clamped,
    uniffi_extract_reverse_send_target_email, uniffi_extract_webauthn_options, uniffi_icon_catalog,
    uniffi_icon_spec, uniffi_is_valid_email_input, uniffi_is_valid_six_digit_otp,
    uniffi_parse_incoming_launch_intent, uniffi_parse_watched_alias_ids_json,
    uniffi_plan_sheet_open, uniffi_plan_tab_entry_sync, uniffi_present_account_sheet_schema,
    uniffi_present_alias_status, uniffi_present_alias_watch_notification,
    uniffi_present_blocklist_meta, uniffi_present_command_hub, uniffi_present_custom_domain_cards,
    uniffi_present_diagnostic_card, uniffi_present_diagnostics_header_rows,
    uniffi_present_manage_alias_sheet, uniffi_present_overview_view,
    uniffi_present_quick_create_card, uniffi_present_recipients_screen,
    uniffi_present_rule_action_input_label, uniffi_present_rule_card,
    uniffi_present_rule_sim_verdict, uniffi_present_settings_schema, uniffi_present_step_up_prompt,
    uniffi_present_trackers_report_view, uniffi_project_alias_search_index,
    uniffi_relay_chart_layout, uniffi_resolve_auth_base_url, uniffi_resolve_theme_tokens,
    uniffi_sanitize_wildcard_local_part, uniffi_splash_choreography, uniffi_toggle_csv_item,
    uniffi_totp_otpauth_uri, uniffi_typography_scale, uniffi_update_watched_alias_state,
    uniffi_validate_rule_draft, uniffi_wcag_contrast_ratio,
};

fn sample_alias(id: &str, name: &str, enabled: bool, wildcard: bool) -> AliasDetailRecord {
    let (local_part, domain_part) = name
        .split_once('@')
        .map(|(l, d)| (l.to_string(), d.to_string()))
        .unwrap_or_else(|| (name.to_string(), "mailx.net".to_string()));
    AliasDetailRecord {
        id: id.into(),
        name: name.into(),
        local_part,
        domain_part,
        description: "Finance".into(),
        recipients: "ops@nythe.dev".into(),
        from_name: String::new(),
        enabled,
        pinned: true,
        wildcard,
        origin: 0,
        paused_until: String::new(),
        created_at: "2026-11-01T10:00:00Z".into(),
        updated_at: "2026-11-10T12:00:00Z".into(),
        deleted_at: String::new(),
        forwards: 15,
        blocks: 2,
        replies: 1,
        sends: 1,
        is_custom_domain: false,
        is_domain_verified: Some(true),
        is_domain_enabled: true,
    }
}

#[test]
fn design_system_icons_themes_brand_and_charts_stay_internally_consistent() {
    let core_keys = uniffi_core_fifty_one_icon_keys();
    assert_eq!(core_keys.len(), 51);
    let catalog = uniffi_icon_catalog();
    assert_eq!(catalog.len(), 74);
    for key in &core_keys {
        assert!(uniffi_icon_spec(key.clone()).is_some(), "missing {key}");
    }

    for accent in uniffi_accent_palette_catalog() {
        for (dark, amoled) in [(true, false), (true, true), (false, false)] {
            let resolved = uniffi_resolve_theme_tokens(dark, amoled, accent.key.clone());
            assert!(
                uniffi_wcag_contrast_ratio(resolved.colors.on_surface, resolved.colors.surface)
                    >= 4.5
            );
            assert!(
                uniffi_wcag_contrast_ratio(resolved.colors.on_primary, resolved.colors.primary)
                    >= 4.5
            );
            assert!(
                uniffi_wcag_contrast_ratio(resolved.semantic.forwarded, resolved.colors.surface)
                    >= 4.5
            );
        }
    }

    let icons = uniffi_app_icon_palette_catalog();
    assert_eq!(icons.len(), 5);
    assert_eq!(icons[0].short_label, "Nythe");
    assert_eq!(icons[0].alias_class_name, "ui.LauncherNythe");

    assert!(uniffi_typography_scale()
        .iter()
        .all(|t| t.font_size_sp >= 12.0));
    assert_eq!(uniffi_brand_emblem_geometry().viewport_size, 108.0);
    assert_eq!(uniffi_splash_choreography().emblem_size_dp, 116.0);

    let pts = vec![
        DailyTelemetryPoint {
            date_iso: "2026-11-23".into(),
            label: "23.11".into(),
            forwards: 5,
            replies: 1,
            sends: 0,
            blocks: 1,
            fail_bounces: 0,
        },
        DailyTelemetryPoint {
            date_iso: "2026-11-24".into(),
            label: "24.11".into(),
            forwards: 10,
            replies: 0,
            sends: 1,
            blocks: 2,
            fail_bounces: 0,
        },
    ];
    let layout = uniffi_relay_chart_layout(pts);
    assert_eq!(layout.max_value, 10);
    assert_eq!(layout.fwd_segments.len(), 1);
    assert_eq!(uniffi_chart_hit_index(120.0, 200.0, 2), Some(1));
}

#[test]
fn screen_presenters_and_ui_schemas_drive_every_tab_end_to_end() {
    let aliases = vec![
        sample_alias("a1", "bank@mailx.net", true, false),
        sample_alias("a2", "*.abc12345@mailx.net", true, true),
        sample_alias("a3", "paused@mailx.net", false, false),
    ];
    assert_eq!(
        uniffi_active_standard_alias_names(aliases.clone()),
        vec!["bank@mailx.net".to_string()]
    );
    assert_eq!(
        uniffi_derive_user_initials("ops@nythe.dev".into(), "".into(), "mailx.net".into()),
        "OP"
    );

    let overview = OverviewSnapshot {
        is_web_session: true,
        total_events_90d: 100,
        forwards_90d: 80,
        blocks_90d: 10,
        replies_90d: 5,
        sends_90d: 5,
        delivered_rate_pct: 80,
        blocked_rate_pct: 10,
        outbound_rate_pct: 10,
        total_aliases: 3,
        active_aliases: 2,
        inactive_aliases: 1,
        pinned_aliases: 3,
        wildcard_aliases: 1,
        high_spam_aliases: 0,
        broken_domain_aliases: 0,
        daily_points: Vec::new(),
        week_total_events: 0,
        week_forwards: 0,
        week_blocks: 0,
        week_replies: 0,
        week_sends: 0,
        trackers_blocked: true,
        pgp_active: true,
        header_stripped: true,
        subscription_banner: SubscriptionBanner::None,
        can_create_alias: true,
        spotlight_rows: Vec::new(),
    };
    let posture = SecurityPostureRecord {
        score_pct: 83,
        passed_count: 5,
        total_count: 6,
        headline: "Hardened".into(),
        checks: vec![SecurityPostureCheckRecord {
            key: "totp".into(),
            label: "2FA Authenticator".into(),
            passed: true,
        }],
    };
    let ov_view = uniffi_present_overview_view(
        overview,
        posture,
        "mailx.net".into(),
        "words".into(),
        1,
        1,
        2,
        3,
        false,
        None,
    );
    assert_eq!(ov_view.posture_tone, "forwarded");
    assert!(ov_view.traffic_is_quiet_week);
    assert_eq!(ov_view.fleet_tiles.len(), 4);
    assert_eq!(ov_view.command_tiles.len(), 4);

    let rec = RecipientRecord {
        id: "r1".into(),
        created_at: String::new(),
        email: "ops@nythe.dev".into(),
        is_active: true,
        pgp_key: String::new(),
        pgp_enabled: false,
        pgp_inline: false,
        has_pgp_key: false,
    };
    let rec_screen = uniffi_present_recipients_screen(
        aliases.clone(),
        vec![rec.clone()],
        vec!["ops@nythe.dev".into()],
        "ops@nythe.dev".into(),
        vec!["mailx.net".into()],
        "mailx.net".into(),
        0,
        false,
    );
    assert_eq!(rec_screen.items.len(), 1);
    assert_eq!(rec_screen.items[0].alias_count, 3);
    assert_eq!(rec_screen.shared_domains[0].alias_count, 3);

    let rule = RuleRecord {
        id: "ru1".into(),
        created_at: String::new(),
        name: "VIP".into(),
        order: 0,
        operator: "AND".into(),
        conditions: vec![RuleConditionRecord {
            condition_type: "subject".into(),
            match_type: "contains".into(),
            values: vec!["Receipt".into()],
        }],
        actions: vec![RuleActionRecord {
            action_type: "forward_to".into(),
            value: "r1".into(),
        }],
        forwards: true,
        replies: false,
        sends: false,
        active: true,
        applied: 4,
        last_applied_at: String::new(),
        invalid_recipients: false,
    };
    let card = uniffi_present_rule_card(rule, 0, 1, vec![rec], vec![]);
    assert!(card.action_lines[0].contains("ops@nythe.dev"));
    assert!(
        uniffi_validate_rule_draft(
            "Alert".into(),
            "AND".into(),
            true,
            false,
            false,
            vec![RuleConditionRecord {
                condition_type: "has_attachments".into(),
                match_type: "".into(),
                values: vec![],
            }],
            vec![RuleActionRecord {
                action_type: "block".into(),
                value: "".into(),
            }],
            true,
        )
        .valid
    );
    assert!(uniffi_present_blocklist_meta(BlocklistRecord {
        id: "b1".into(),
        created_at: "2026-11-20T12:00:00Z".into(),
        item_type: "domain".into(),
        value: "spam.test".into(),
        blocked: 9,
    })
    .contains("Domain · Blocked: 9"));

    let diag = uniffi_present_diagnostic_card(DiagnosticLogRecord {
        id: "d1".into(),
        created_at: "2026-11-28T10:00:00Z".into(),
        attempted_at: String::new(),
        log_type: "bounced".into(),
        from: "a@b.c".into(),
        destination: "d@e.f".into(),
        message: "550 5.1.1 user unknown".into(),
        status: "550".into(),
        remote_mta: "mx.e.f".into(),
    });
    assert_eq!(diag.log_type_upper, "BOUNCED");
    assert!(diag.is_permanent_failure);

    let defaults = AccountDefaultsRecord {
        default_domain: "mailx.net".into(),
        default_recipient: "ops@nythe.dev".into(),
        default_format: "words".into(),
        default_from_name: String::new(),
        available_domains: vec!["mailx.net".into()],
        available_recipients: vec!["ops@nythe.dev".into()],
        block_trackers: true,
        remove_header: true,
        log_issues: false,
        unsubscribe_behaviour: 0,
    };
    let theme = ThemePreferencesRecord {
        dark_mode_mode: 1,
        dynamic_color_enabled: false,
        amoled_dark_enabled: true,
        accent_palette_key: "monochrome".into(),
        alias_note_color_key: "sky".into(),
        start_tab_key: "aliases".into(),
        app_icon_key: "nythe_crimson".into(),
        expressive_motion_enabled: false,
        reduced_motion_enabled: false,
    };
    let settings = uniffi_present_settings_schema(
        defaults.clone(),
        theme,
        true,
        true,
        true,
        true,
        false,
        "https://api.mailx.net".into(),
    );
    assert_eq!(settings.sections.len(), 3);
    assert_eq!(settings.appearance_switches.len(), 3);

    let account = UserAccountRecord {
        id: "u1".into(),
        created_at: String::new(),
        email: "ops@nythe.dev".into(),
        is_active: true,
        totp_enabled: true,
        has_password: true,
        sub_status: "Active".into(),
        sub_active_until: String::new(),
        sub_tier: "Pro".into(),
        totp_setup_secret: String::new(),
        totp_setup_uri: String::new(),
        totp_backup_codes: String::new(),
        newly_created_access_key_token: String::new(),
        delete_account_otp: String::new(),
    };
    let hub = uniffi_present_command_hub(
        "https://api.mailx.net".into(),
        "0.6.0".into(),
        true,
        defaults,
        account,
        3,
    );
    assert_eq!(hub.rows.len(), 6);

    let manage = uniffi_present_manage_alias_sheet(aliases[0].clone(), true, true);
    assert_eq!(manage.control_rows.len(), 3);
    assert_eq!(manage.metadata_rows.len(), 4);

    let status =
        uniffi_present_alias_status(true, false, false, false, "high_spam".into(), 0, true);
    assert_eq!(status.inline_tag.as_deref(), Some("High spam"));
}

#[test]
fn webauthn_deep_links_validators_and_watch_state_work_across_ffi() {
    let ok = uniffi_extract_webauthn_options(
        r#"{"publicKey":{"rpId":"mailx.net","challenge":"1"}}"#.into(),
    );
    assert!(ok.ok);
    let bad = uniffi_extract_webauthn_options(r#"{"rpId":"https://mailx.net"}"#.into());
    assert!(!bad.ok);
    assert!(uniffi_classify_passkey_error(
        "credential_exception".into(),
        "RP ID mismatch".into(),
        "GetCredentialException".into()
    )
    .contains("app/domain association"));

    let intent = uniffi_parse_incoming_launch_intent(
        "android.intent.action.VIEW".into(),
        "https://mailx.net/trackers-report#eyJ0IjoxfQ".into(),
        "".into(),
        "a1".into(),
        false,
    );
    assert_eq!(intent.watched_alias_id.as_deref(), Some("a1"));
    assert!(intent.trackers_report_url.is_some());
    assert_eq!(
        uniffi_extract_reverse_send_target_email(
            "android.intent.action.SENDTO".into(),
            "bob%2B1@example.org?subject=Hi".into(),
            "".into(),
        ),
        "bob+1@example.org"
    );

    let proj =
        uniffi_project_alias_search_index(vec![sample_alias("a1", "a@mailx.net", true, false)], 4);
    assert_eq!(proj.documents.len(), 1);
    assert_eq!(proj.shortcuts.len(), 1);

    assert_eq!(
        uniffi_resolve_auth_base_url(false, "https://x.io".into()),
        ""
    );
    assert_eq!(
        uniffi_extract_digits_clamped("OTP: 99-88-77!".into(), 6),
        "998877"
    );
    assert!(uniffi_is_valid_six_digit_otp("998877".into()));
    assert!(uniffi_is_valid_email_input("ops@nythe.dev".into()));
    assert!(uniffi_can_submit_password_change(
        "old".into(),
        "newpass123".into()
    ));
    assert!(uniffi_can_submit_password_reset(
        0,
        "ops@nythe.dev".into(),
        "".into(),
        "".into()
    ));
    assert!(uniffi_can_submit_account_deletion(
        "".into(),
        false,
        "".into(),
        "".into()
    ));
    assert!(uniffi_can_submit_backup_password(
        "longpassword".into(),
        false
    ));
    assert!(uniffi_can_submit_custom_domain("priv.nythe.dev".into()));
    assert_eq!(
        uniffi_sanitize_wildcard_local_part("ab-c1234567890z".into()),
        "abc123456789"
    );
    assert_eq!(
        uniffi_toggle_csv_item("a@b.c,d@e.f".into(), "a@b.c".into(), true),
        "d@e.f"
    );
    assert!(
        uniffi_totp_otpauth_uri("".into(), "ops@nythe.dev".into(), "JBSWY3DP".into())
            .starts_with("otpauth://totp/Nythe:")
    );

    let upd = uniffi_update_watched_alias_state("[]".into(), "[]".into(), "a1".into(), true);
    assert!(upd.updated);
    assert_eq!(
        uniffi_parse_watched_alias_ids_json(upd.watched_ids_json),
        vec!["a1".to_string()]
    );

    let acc_schema = uniffi_present_account_sheet_schema(
        UserAccountRecord {
            id: "u1".into(),
            created_at: String::new(),
            email: "ops@nythe.dev".into(),
            is_active: true,
            totp_enabled: true,
            has_password: true,
            sub_status: "Active".into(),
            sub_active_until: "2027-01-01T00:00:00Z".into(),
            sub_tier: "Pro".into(),
            totp_setup_secret: String::new(),
            totp_setup_uri: String::new(),
            totp_backup_codes: String::new(),
            newly_created_access_key_token: String::new(),
            delete_account_otp: String::new(),
        },
        vec![AccessKeyRecord {
            id: "k1".into(),
            created_at: "2026-11-01T00:00:00Z".into(),
            expires_at: String::new(),
            name: "Mobile".into(),
        }],
        vec![PasskeyRecord {
            id: "p1".into(),
            created_at: "2026-11-02T00:00:00Z".into(),
        }],
        5,
    );
    assert_eq!(acc_schema.credentials_rows.len(), 2);
    assert_eq!(acc_schema.csv_rows.len(), 2);
    assert_eq!(acc_schema.access_key_cards.len(), 1);
    assert_eq!(acc_schema.passkey_cards.len(), 1);

    let diag_rows = uniffi_present_diagnostics_header_rows(true, "200 OK".into());
    assert_eq!(diag_rows.len(), 2);
    assert_eq!(diag_rows[0].description, "200 OK");

    let dom_cards = uniffi_present_custom_domain_cards(vec![CustomDomainRecord {
        id: "d1".into(),
        created_at: String::new(),
        name: "priv.nythe.dev".into(),
        description: String::new(),
        recipient: String::new(),
        from_name: String::new(),
        enabled: true,
        catch_all: false,
        create_alias: false,
        owner_verified_at: "2026-11-01T00:00:00Z".into(),
        mx_verified_at: "2026-11-01T00:00:00Z".into(),
        send_verified_at: "2026-11-01T00:00:00Z".into(),
        is_owner_verified: true,
        is_mx_verified: true,
        is_send_verified: true,
        is_fully_verified: true,
    }]);
    assert_eq!(dom_cards[0].icon_tone, "forwarded");
    assert_eq!(dom_cards[0].dns_pills.len(), 3);

    let tr_view = uniffi_present_trackers_report_view(TrackersReportResult {
        ok: true,
        error: None,
        total: 1,
        high_severity_count: 1,
        pixel_beacon_count: 1,
        link_redirect_count: 0,
        unique_domains: vec!["px.example".into()],
        findings: vec![TrackerFindingRecord {
            domain: "px.example".into(),
            element: "img".into(),
            element_label: "Image".into(),
            reason: "pixel".into(),
            reason_label: "Pixel".into(),
            vendor_name: "Spy".into(),
            category: "Tracking".into(),
            severity: "high".into(),
            technical_summary: "1x1".into(),
        }],
    });
    assert_eq!(tr_view.summary_pills.len(), 3);
    assert_eq!(tr_view.items[0].tone, "error");

    assert_eq!(
        uniffi_plan_tab_entry_sync(
            Route::Recipients,
            true,
            true,
            true,
            false,
            false,
            true,
            true
        ),
        vec!["recipients".to_string(), "domains".to_string()]
    );
    let plan = uniffi_plan_sheet_open(Sheet::Diagnostics, false, false);
    assert!(!plan.allowed);
    assert!(plan.blocked_toast.is_some());

    let su =
        uniffi_present_step_up_prompt("change_email".into(), "ops@nythe.dev".into(), true, false);
    assert!(su.password_button_primary);
    let qc = uniffi_present_quick_create_card(true, false, None, "Words · @mailx.net".into());
    assert_eq!(qc.headline, "Quick Create & Copy");
    assert_eq!(
        uniffi_present_rule_action_input_label("set_display_name".into()),
        "Sender Display Name"
    );
    let sim = uniffi_present_rule_sim_verdict(false, 0, 2, vec![], 1);
    assert_eq!(sim.tone, "paused");
    assert!(sim.detail_line.is_none());
    let notif = uniffi_present_alias_watch_notification("a@mailx.net".into(), 2);
    assert_eq!(notif.title, "Watched alias activity");
}
