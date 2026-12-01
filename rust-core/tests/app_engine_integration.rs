#![cfg(feature = "uniffi")]

//! End-to-end integration tests exercising the public UniFFI facade (`NytheAppEngine`,
//! `SecureStorePort`, encrypted backup codec, headless workflows,
//! rule simulation, DNS setup cards, trackers decoding, and typed presenters).

use nythe_core::secure_store_port::{SecureStorePort, SecureStorePortError};
use nythe_core::uniffi_api::{AppEvent, Route, SessionCapability, Sheet};
use nythe_core::uniffi_records::{
    AliasCreateDraftRecord, AliasDetailRecord, BackupCodecException, BackupPrefValueRecord,
    DnsConfigRecord, RuleActionRecord, RuleConditionRecord, RuleRecord, RuleSimulationInputRecord,
};
use nythe_core::uniffi_store::{
    uniffi_action_label, uniffi_activity_ring_segments, uniffi_alias_filter_chip_counts,
    uniffi_alias_filter_chips, uniffi_alias_format_catalog, uniffi_analyze_bounce,
    uniffi_build_alias_create_json, uniffi_build_settings_backup_json, uniffi_condition_label,
    uniffi_decrypt_backup_container, uniffi_dns_setup_cards, uniffi_encrypt_backup_container,
    uniffi_evaluate_password_length, uniffi_format_alias_type_label, uniffi_format_grouped_int,
    uniffi_format_iso_date_short, uniffi_format_totp_backup_codes, uniffi_inspect_pgp_key,
    uniffi_match_label, uniffi_nato_phonetic_pairs, uniffi_normalize_api_base_url,
    uniffi_plan_settings_backup_restore, uniffi_qr_matrix, uniffi_random_suffix,
    uniffi_read_pinned_aliases_widget, uniffi_read_privacy_stats_widget,
    uniffi_read_quick_tile_state, uniffi_read_quick_widget_state,
    uniffi_read_reverse_alias_bootstrap, uniffi_reverse_alias, uniffi_rule_catalog,
    uniffi_rule_quick_templates, uniffi_run_quick_alias_workflow, uniffi_simulate_rule_typed,
    uniffi_totp_preview, uniffi_unsubscribe_label, uniffi_validate_access_key_error,
    uniffi_validate_wildcard_suffix, uniffi_wildcard_address, NytheAppEngine,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct MemoryPort(Mutex<HashMap<String, Vec<u8>>>);

impl MemoryPort {
    fn seed(&self, key: &str, value: &str) {
        self.0
            .lock()
            .unwrap()
            .insert(key.to_string(), value.as_bytes().to_vec());
    }

    fn read_utf8(&self, key: &str) -> Option<String> {
        self.0
            .lock()
            .unwrap()
            .get(key)
            .and_then(|b| String::from_utf8(b.clone()).ok())
    }
}

impl SecureStorePort for MemoryPort {
    fn get(&self, key: String) -> Result<Option<Vec<u8>>, SecureStorePortError> {
        Ok(self.0.lock().unwrap().get(&key).cloned())
    }

    fn put(&self, key: String, value: Vec<u8>) -> Result<(), SecureStorePortError> {
        self.0.lock().unwrap().insert(key, value);
        Ok(())
    }

    fn delete(&self, key: String) -> Result<(), SecureStorePortError> {
        self.0.lock().unwrap().remove(&key);
        Ok(())
    }
}

fn sample_aliases_json() -> &'static str {
    r#"[
        {
            "id": "a_pinned",
            "name": "github.vault@zeropost.net",
            "description": "GitHub",
            "recipients": "ops@example.com",
            "from_name": "Ops",
            "enabled": true,
            "pinned": true,
            "wildcard": false,
            "origin": 0,
            "created_at": "2026-10-01T12:00:00Z",
            "stats": {"forwards": 42, "blocks": 3, "replies": 2, "sends": 1}
        },
        {
            "id": "a_wildcard",
            "name": "*.shop1234@zeropost.net",
            "description": "Shopping wildcard",
            "recipients": "ops@example.com",
            "enabled": true,
            "pinned": false,
            "wildcard": true,
            "origin": 0,
            "created_at": "2026-10-02T08:30:00Z",
            "stats": {"forwards": 5, "blocks": 12, "replies": 0, "sends": 0}
        },
        {
            "id": "a_disabled",
            "name": "legacy@zeropost.net",
            "description": "Old account",
            "recipients": "ops@example.com",
            "enabled": false,
            "pinned": false,
            "wildcard": false,
            "origin": 1,
            "created_at": "2026-09-01T00:00:00Z",
            "stats": {"forwards": 1, "blocks": 0, "replies": 0, "sends": 0}
        }
    ]"#
}

#[test]
fn app_engine_full_web_session_hydration_navigation_filtering_theme_and_logout() {
    let port = Arc::new(MemoryPort::default());
    port.seed("bearer_token", "cookie:web_session_token");
    port.seed("account_email", "ops@example.com");
    port.seed("default_domain", "zeropost.net");
    port.seed("default_recipient", "ops@example.com");
    port.seed("default_format", "words");
    port.seed("block_trackers", "true");
    port.seed("remove_header", "true");
    port.seed("cached_aliases", sample_aliases_json());

    let engine = NytheAppEngine::new();
    engine.attach_secure_store(port.clone());

    let snap = engine.hydrate();
    assert!(snap.shell.authenticated);
    assert!(snap.is_web_session);
    assert_eq!(snap.shell.capability, SessionCapability::FullWeb);
    assert_eq!(snap.aliases.len(), 3);
    assert_eq!(snap.overview.active_aliases, 2);
    assert_eq!(snap.overview.pinned_aliases, 1);
    assert!(snap.overview.trackers_blocked);
    assert!(snap.overview.header_stripped);

    // Hydrates directly on Aliases (start route), then navigates to Overview (Home)
    assert_eq!(snap.shell.route, Route::Aliases);
    assert!(!snap.shell.can_go_back);
    let nav_home = engine.navigate(Route::Home).unwrap();
    assert_eq!(nav_home.shell.route, Route::Home);
    assert!(nav_home.shell.can_go_back);

    let open_acct = engine.open_sheet(Sheet::Account);
    assert!(open_acct.ok);
    assert_eq!(open_acct.snapshot.shell.sheet, Some(Sheet::Account));

    let closed = engine.close_sheet();
    assert_eq!(closed.shell.sheet, None);

    // Filtering & search projection
    let searched = engine.update_search_query("github".into());
    assert_eq!(searched.alias_page.rows.len(), 1);
    assert_eq!(searched.alias_page.rows[0].id, "a_pinned");

    let cleared = engine.update_search_query(String::new());
    assert_eq!(cleared.alias_page.rows.len(), 3);

    let wildcard_chip = engine.select_filter_chip("wildcard_only".into());
    assert!(!wildcard_chip.needs_server_refetch);
    assert_eq!(wildcard_chip.snapshot.alias_page.rows.len(), 1);
    assert_eq!(wildcard_chip.snapshot.alias_page.rows[0].id, "a_wildcard");

    let trash_chip = engine.select_filter_chip("deleted".into());
    assert!(trash_chip.needs_server_refetch);

    let reset = engine.reset_filter_options();
    assert!(reset.needs_server_refetch);
    assert!(!reset.snapshot.filter.is_custom_filter_active);

    // Theme persistence through SecureStorePort
    let themed = engine.update_theme_pref(
        Some(1),
        Some(false),
        Some(true),
        Some("cobalt".into()),
        Some("violet".into()),
        Some("aliases".into()),
        Some("iznik_night".into()),
        Some(true),
        Some(false),
    );
    assert_eq!(themed.theme.dark_mode_mode, 1);
    assert!(themed.theme.amoled_dark_enabled);
    assert_eq!(themed.theme.accent_palette_key, "cobalt");
    assert_eq!(themed.theme.alias_note_color_key, "violet");
    assert_eq!(themed.theme.start_tab_key, "aliases");
    assert_eq!(themed.theme.app_icon_key, "iznik_night");
    assert_eq!(
        port.read_utf8("accent_palette_v3").as_deref(),
        Some("cobalt")
    );
    assert_eq!(
        port.read_utf8("alias_note_color_v1").as_deref(),
        Some("violet")
    );
    assert_eq!(port.read_utf8("start_tab_v1").as_deref(), Some("aliases"));
    assert_eq!(
        port.read_utf8("app_icon_v1").as_deref(),
        Some("iznik_night")
    );

    // CSV export works offline from Rust cache
    let csv = engine.export_aliases_csv();
    assert!(csv.ok);
    assert!(csv.created_text.contains("github.vault@zeropost.net"));
    assert!(csv.created_text.contains("*.shop1234@zeropost.net"));

    // Back returns to Aliases (start route)
    let back = engine.back().unwrap();
    assert_eq!(back.shell.route, Route::Aliases);

    // Logout clears credentials but keeps theme preference
    let out = engine.logout();
    assert!(out.ok);
    assert!(!out.snapshot.shell.authenticated);
    assert!(port.read_utf8("bearer_token").is_none());
    assert_eq!(
        port.read_utf8("accent_palette_v3").as_deref(),
        Some("cobalt")
    );
}

#[test]
fn app_engine_access_key_lite_gates_web_only_sheets_and_tracks_dispatched_events() {
    let port = Arc::new(MemoryPort::default());
    port.seed("bearer_token", "mx_key_abc123");
    port.seed("access_key", "mx_key_abc123");
    port.seed("default_domain", "mailx.net");

    let engine = NytheAppEngine::new();
    engine.attach_secure_store(port);
    let snap = engine.hydrate();
    assert!(snap.shell.authenticated);
    assert!(!snap.is_web_session);
    assert_eq!(snap.shell.capability, SessionCapability::AccessKeyLite);

    let blocked = engine.open_sheet(Sheet::Diagnostics);
    assert!(!blocked.ok);
    assert!(blocked
        .toast
        .unwrap_or_default()
        .contains("Email or Passkey"));

    let allowed = engine.open_sheet(Sheet::CreateAlias);
    assert!(allowed.ok);
    assert_eq!(allowed.snapshot.shell.sheet, Some(Sheet::CreateAlias));

    let back_state = engine.dispatch_shell(AppEvent::Back).unwrap();
    assert_eq!(back_state.sheet, None);
}

#[test]
fn headless_os_workflows_drive_widgets_tiles_and_reverse_alias_bootstrap() {
    let port = Arc::new(MemoryPort::default());
    assert!(!uniffi_read_quick_widget_state(port.clone(), String::new()).configured);
    assert!(!uniffi_read_quick_tile_state(port.clone()).configured);

    let unauth_quick =
        uniffi_run_quick_alias_workflow(port.clone(), "GitHub".into(), "Widget".into());
    assert!(!unauth_quick.ok);
    assert!(!unauth_quick.configured);

    port.seed("bearer_token", "cookie:tok");
    port.seed("default_domain", "zeropost.net");
    port.seed("dark_mode_v3_mode", "1");
    port.seed("amoled_dark_v3_enabled", "true");
    port.seed("cached_aliases", sample_aliases_json());

    let qw = uniffi_read_quick_widget_state(port.clone(), "Ready".into());
    assert!(qw.configured);
    assert_eq!(qw.title, "@zeropost.net");
    assert_eq!(qw.subtitle, "Ready");

    let tile = uniffi_read_quick_tile_state(port.clone());
    assert!(tile.configured);
    assert_eq!(tile.default_domain, "zeropost.net");

    let stats = uniffi_read_privacy_stats_widget(port.clone());
    assert_eq!(stats.total_aliases, 3);
    assert_eq!(stats.active_aliases, 2);
    assert_eq!(stats.forwards, 48);
    assert_eq!(stats.blocks, 15);

    let pinned = uniffi_read_pinned_aliases_widget(port.clone(), 5);
    assert_eq!(pinned.len(), 2);
    assert!(pinned[0].pinned);
    assert_eq!(pinned[0].name, "github.vault@zeropost.net");

    let boot = uniffi_read_reverse_alias_bootstrap(port);
    assert_eq!(boot.dark_mode_mode, 1);
    assert!(boot.amoled_dark_enabled);
    assert_eq!(
        boot.available_aliases,
        vec!["github.vault@zeropost.net".to_string()]
    );
    assert_eq!(boot.default_alias, "github.vault@zeropost.net");
}

#[test]
fn encrypted_backup_codec_and_restore_planner_enforce_integrity_and_schema() {
    let snapshot_json = r#"{
        "base_url": "https://api.mailx.net",
        "default_domain": "zeropost.net",
        "default_recipient": "ops@example.com",
        "default_format": "random",
        "block_trackers": true,
        "biometric_enabled": true,
        "alias_search_enabled": true,
        "alias_watch_enabled": true,
        "watched_alias_ids": "[\"a1\"]",
        "bearer_token": "cookie:super_secret"
    }"#;

    let backup_json = uniffi_build_settings_backup_json(snapshot_json.into(), false).unwrap();
    assert!(!backup_json.contains("super_secret"));

    let err_short = uniffi_encrypt_backup_container(backup_json.clone(), "short".into());
    assert!(matches!(
        err_short,
        Err(BackupCodecException::PasswordTooShort)
    ));

    let sealed =
        uniffi_encrypt_backup_container(backup_json.clone(), "nythe-rust-core-backup-pass!".into())
            .unwrap();
    assert_eq!(&sealed[..8], b"NYTHEBKP");

    let wrong = uniffi_decrypt_backup_container(sealed.clone(), "wrong-passphrase-here!!".into());
    assert!(matches!(
        wrong,
        Err(BackupCodecException::AuthenticationFailed)
    ));

    let opened =
        uniffi_decrypt_backup_container(sealed, "nythe-rust-core-backup-pass!".into()).unwrap();
    assert_eq!(opened, backup_json);

    let plan = uniffi_plan_settings_backup_restore(opened, "{}".into(), false).unwrap();
    assert!(!plan.restored_session);
    assert_eq!(plan.watched_count, 1);
    assert!(plan.entries.iter().any(|e| {
        e.key == "default_domain"
            && e.value
                == BackupPrefValueRecord::Text {
                    value: "zeropost.net".into(),
                }
    }));
    // Biometric lock and system search are never auto-enabled on a fresh restore.
    assert!(plan.entries.iter().any(|e| {
        e.key == "biometric_enabled" && e.value == BackupPrefValueRecord::Bool { value: false }
    }));
}

#[test]
fn typed_presenters_draft_builders_and_simulators_work_across_ffi() {
    assert_eq!(
        uniffi_normalize_api_base_url("https://app.mailx.net/".into()),
        "https://api.mailx.net"
    );
    assert_eq!(uniffi_alias_format_catalog().len(), 5);
    assert_eq!(uniffi_alias_filter_chips(false).len(), 7);
    assert_eq!(uniffi_alias_filter_chips(true).len(), 8);
    assert!(uniffi_validate_wildcard_suffix("abcd1234".into()));
    assert!(!uniffi_validate_wildcard_suffix("x".into()));

    let draft_res = uniffi_build_alias_create_json(AliasCreateDraftRecord {
        selected_domain: "zeropost.net".into(),
        resolved_domain_param: "zeropost.net".into(),
        format: "wildcard".into(),
        custom_local_part: String::new(),
        wildcard_delimiter: "+".into(),
        wildcard_local_part: "shop9988".into(),
        description: "Shop".into(),
        from_name: String::new(),
        recipients: vec!["ops@example.com".into()],
        default_recipient: "ops@example.com".into(),
    });
    assert!(draft_res.ok);
    assert!(draft_res
        .request_json
        .contains("\"wildcard_delimiter\":\"+\""));

    assert_eq!(uniffi_format_grouped_int(1_250_000), "1,250,000");
    assert_eq!(uniffi_activity_ring_segments(10, 5, 3, 2).len(), 4);
    assert_eq!(
        uniffi_format_iso_date_short("2026-11-29T04:15:00Z".into()),
        "29.11.2026 04:15"
    );
    assert!(!uniffi_format_alias_type_label("words".into()).is_empty());
    assert_eq!(uniffi_random_suffix(10).len(), 10);
    assert!(uniffi_validate_access_key_error(String::new()).is_some());

    let cat = uniffi_rule_catalog();
    assert!(!cat.action_types.is_empty());
    assert!(!uniffi_condition_label("sender".into()).is_empty());
    assert!(!uniffi_match_label("contains".into()).is_empty());
    assert!(!uniffi_action_label("block".into()).is_empty());
    assert!(!uniffi_unsubscribe_label(0).is_empty());

    let sim = uniffi_simulate_rule_typed(
        RuleRecord {
            id: "r1".into(),
            created_at: String::new(),
            name: "Block promo".into(),
            order: 1,
            operator: "AND".into(),
            conditions: vec![RuleConditionRecord {
                condition_type: "subject".into(),
                match_type: "contains".into(),
                values: vec!["PROMO".into()],
            }],
            actions: vec![RuleActionRecord {
                action_type: "block".into(),
                value: String::new(),
            }],
            forwards: true,
            replies: false,
            sends: false,
            active: true,
            applied: 0,
            last_applied_at: String::new(),
            invalid_recipients: false,
        },
        RuleSimulationInputRecord {
            sender_email: "ads@shop.test".into(),
            sender_name: "Shop".into(),
            subject: "Big PROMO".into(),
            alias_email: "shop@zeropost.net".into(),
            alias_description: "Shopping".into(),
            is_mailing_list: true,
            has_attachments: false,
            alias_is_wildcard: false,
        },
    );
    assert!(sim.matched);
    assert!(sim.should_block);

    let dns = uniffi_dns_setup_cards(
        "mail.example.org".into(),
        DnsConfigRecord {
            verify: "verify_tok".into(),
            domain: "mailx.net".into(),
            dkim_selectors: vec!["mx1".into()],
            mx_hosts: vec!["mx1.mailx.net".into()],
        },
    );
    assert!(dns.is_valid_hostname);
    assert!(!dns.records.is_empty());

    assert!(uniffi_reverse_alias("a@mailx.net".into(), "b@example.com".into()).ok);
    assert!(uniffi_wildcard_address("*.abc12345@mailx.net".into(), "news".into()).ok);
    assert_eq!(uniffi_nato_phonetic_pairs("ab".into()).len(), 2);
    assert!(uniffi_totp_preview("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".into(), 59).valid);
    assert!(uniffi_qr_matrix("otpauth://totp/Nythe:test?secret=GEZDGNBV".into()).ok);
    assert!(
        uniffi_format_totp_backup_codes("ops@example.com".into(), "1111-2222".into())
            .contains("1111-2222")
    );
    assert!(
        uniffi_analyze_bounce(
            "bounce".into(),
            "bounced".into(),
            "550 5.1.1 unknown".into(),
            "mx.test".into(),
            String::new()
        )
        .is_permanent_failure
    );
    assert!(!uniffi_inspect_pgp_key("not a key".into()).ok);
}

#[test]
fn chip_counts_rule_templates_and_password_progress_work() {
    let sample = vec![AliasDetailRecord {
        id: "a1".into(),
        name: "shop.amazon@mailx.net".into(),
        local_part: "shop.amazon".into(),
        domain_part: "mailx.net".into(),
        description: "Amazon orders".into(),
        recipients: "me@example.com".into(),
        from_name: String::new(),
        enabled: true,
        pinned: true,
        wildcard: false,
        origin: 0,
        paused_until: String::new(),
        created_at: String::new(),
        updated_at: String::new(),
        deleted_at: String::new(),
        forwards: 4,
        blocks: 6,
        replies: 0,
        sends: 0,
        is_custom_domain: false,
        is_domain_verified: Some(true),
        is_domain_enabled: true,
    }];
    let chips = uniffi_alias_filter_chip_counts(true, sample.clone(), "amazon".into());
    assert_eq!(
        chips.iter().find(|c| c.key == "pinned_only").unwrap().count,
        1
    );
    assert_eq!(
        chips.iter().find(|c| c.key == "high_spam").unwrap().count,
        1
    );
    let empty_chips = uniffi_alias_filter_chip_counts(true, sample, "nomatch".into());
    assert_eq!(
        empty_chips
            .iter()
            .find(|c| c.key == "active")
            .unwrap()
            .count,
        0
    );

    assert_eq!(uniffi_rule_quick_templates().len(), 2);

    let short_pw = uniffi_evaluate_password_length("12345".into(), 10);
    assert!(!short_pw.meets_minimum);
    assert_eq!(short_pw.length, 5);
    let ok_pw = uniffi_evaluate_password_length("1234567890ab".into(), 12);
    assert!(ok_pw.meets_minimum);
}
