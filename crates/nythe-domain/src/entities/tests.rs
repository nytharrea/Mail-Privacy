use super::*;
use crate::models::{Alias, AliasStats};
use serde_json::{json, Value};

#[test]
fn normalize_api_base_url_handles_web_hosts_and_custom_servers() {
    assert_eq!(normalize_api_base_url(""), DEFAULT_API_BASE_URL);
    assert_eq!(
        normalize_api_base_url("https://mailx.net/"),
        "https://api.mailx.net"
    );
    assert_eq!(
        normalize_api_base_url("https://app.mailx.net"),
        "https://api.mailx.net"
    );
    assert_eq!(
        normalize_api_base_url("https://selfhost.example.org/"),
        "https://selfhost.example.org"
    );
    assert!(is_default_api_base_url(""));
    assert!(is_default_api_base_url("https://mailx.net"));
    assert!(is_default_api_base_url("https://api.mailx.net/"));
    assert!(!is_default_api_base_url("https://selfhost.example.org"));
}

#[test]
fn rule_payload_clears_values_for_boolean_conditions_and_flag_actions() {
    let conds = vec![
        RuleCondition {
            condition_type: "has_attachments".into(),
            match_type: "contains".into(),
            values: vec!["should_drop".into()],
        },
        RuleCondition {
            condition_type: "sender".into(),
            match_type: "ends_with".into(),
            values: vec!["@newsletter.test".into()],
        },
    ];
    let acts = vec![
        RuleAction {
            action_type: "block".into(),
            value: "ignored".into(),
        },
        RuleAction {
            action_type: "replace_subject".into(),
            value: "  [Blocked]  ".into(),
        },
    ];
    let json_str =
        build_rule_payload_json("Newsletters", "or", &conds, &acts, true, false, false, true)
            .unwrap();
    let val: Value = serde_json::from_str(&json_str).unwrap();
    assert_eq!(val["operator"], "OR");
    assert_eq!(val["conditions"][0]["match"], "");
    assert_eq!(val["conditions"][0]["values"].as_array().unwrap().len(), 0);
    assert_eq!(val["actions"][0]["value"], "");
    assert_eq!(val["actions"][1]["value"], "[Blocked]");
}

#[test]
fn reorder_rule_ids_swaps_adjacent_items_safely() {
    let make = |id: &str, order: i32| Rule {
        id: id.into(),
        created_at: String::new(),
        name: id.into(),
        order,
        operator: "AND".into(),
        conditions: Vec::new(),
        actions: Vec::new(),
        forwards: true,
        replies: false,
        sends: false,
        active: true,
        applied: 0,
        last_applied_at: String::new(),
        invalid_recipients: false,
    };
    let rules = vec![make("r1", 1), make("r2", 2), make("r3", 3)];
    assert_eq!(reorder_rule_ids(&rules, "r1", true), None);
    assert_eq!(reorder_rule_ids(&rules, "r3", false), None);
    assert_eq!(
        reorder_rule_ids(&rules, "r2", true),
        Some(vec!["r2".into(), "r1".into(), "r3".into()])
    );
    assert_eq!(
        reorder_rule_ids(&rules, "r2", false),
        Some(vec!["r1".into(), "r3".into(), "r2".into()])
    );
}

#[test]
fn merge_defaults_includes_verified_enabled_custom_domains_only() {
    let raw = json!({
        "domain": "zeropost.net",
        "domains": ["mailx.net", "zeropost.net"],
        "custom_domains": [
            {"name": "ok.example", "enabled": true, "mx_verified_at": "2026-01-01T00:00:00Z"},
            {"name": "unverified.example", "enabled": true, "mx_verified_at": null},
            {"name": "disabled.example", "enabled": false, "mx_verified_at": "2026-01-01T00:00:00Z"}
        ],
        "recipient": "me@example.com",
        "recipients": ["me@example.com", "alt@example.com"],
        "alias_format": "random",
        "block_trackers": true,
        "list_unsubscribe_behaviour": 3
    });
    let merged = merge_defaults_from_json(&AccountDefaults::default(), &raw);
    assert_eq!(merged.default_domain, "zeropost.net");
    assert!(merged.available_domains.contains(&"ok.example".to_string()));
    assert!(!merged
        .available_domains
        .contains(&"unverified.example".to_string()));
    assert!(!merged
        .available_domains
        .contains(&"disabled.example".to_string()));
    assert_eq!(merged.default_format, "random");
    assert!(merged.block_trackers);
    assert_eq!(merged.unsubscribe_behaviour, 3);
}

#[test]
fn parse_rules_sorts_by_order_and_handles_null_fields() {
    let raw = json!([
        {"id": "b", "name": "Second", "order": 2, "last_applied_at": null},
        {"id": "a", "name": "First", "order": 1, "operator": "OR", "conditions": [{"type": "sender", "match": "is", "values": ["x@y.com"]}]}
    ]);
    let rules = Rule::list_from_json_sorted(&raw);
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].id, "a");
    assert_eq!(rules[1].id, "b");
    assert_eq!(rules[1].last_applied_at, "");
}

#[test]
fn alias_create_draft_validates_custom_wildcard_and_standard_formats() {
    assert!(validate_wildcard_suffix("abc123"));
    assert!(validate_wildcard_suffix("a1b2c3d4e5f6"));
    assert!(!validate_wildcard_suffix("short"));
    assert!(!validate_wildcard_suffix("too_long_1234"));
    assert!(!validate_wildcard_suffix("bad-ch!"));

    let custom = AliasCreateDraft {
        selected_domain: "custom.org".into(),
        resolved_domain_param: "dom-123".into(),
        format: "custom".into(),
        custom_local_part: "billing".into(),
        wildcard_delimiter: ".".into(),
        wildcard_local_part: String::new(),
        description: "  Stripe  ".into(),
        from_name: " Ops ".into(),
        recipients: vec!["a@example.com".into(), "b@example.com".into()],
        default_recipient: "fallback@example.com".into(),
    };
    let payload: Value =
        serde_json::from_str(&build_alias_create_json(&custom, "abcd1234").unwrap()).unwrap();
    assert_eq!(payload["domain"], "dom-123");
    assert_eq!(payload["local_part"], "billing");
    assert_eq!(payload["description"], "Stripe");
    assert_eq!(payload["recipients"], "a@example.com,b@example.com");

    let empty_custom = AliasCreateDraft {
        custom_local_part: "   ".into(),
        ..custom.clone()
    };
    assert!(build_alias_create_json(&empty_custom, "abcd1234").is_err());

    let wildcard = AliasCreateDraft {
        format: "wildcard".into(),
        wildcard_delimiter: "+".into(),
        wildcard_local_part: "bad".into(),
        recipients: Vec::new(),
        ..custom
    };
    let wc_payload: Value =
        serde_json::from_str(&build_alias_create_json(&wildcard, "x9y8z7w6").unwrap()).unwrap();
    assert_eq!(wc_payload["wildcard_delimiter"], "+");
    assert_eq!(wc_payload["wildcard_local_part"], "x9y8z7w6");
    assert_eq!(wc_payload["recipients"], "fallback@example.com");
}

#[test]
fn filter_chips_and_format_catalog_match_session_capability() {
    assert_eq!(alias_format_catalog().len(), 5);
    let lite = alias_filter_chips(false);
    let full = alias_filter_chips(true);
    assert!(!lite.iter().any(|c| c.key == "deleted"));
    assert!(full.iter().any(|c| c.key == "deleted"));
}

#[test]
fn entity_parsers_extract_recipients_blocklist_logs_keys_and_account() {
    let recs = Recipient::list_from_json(&json!([
        {"id":"r1","email":"me@example.com","is_active":true,"pgp_key":"-----BEGIN PGP PUBLIC KEY BLOCK-----","pgp_enabled":true,"pgp_inline":false}
    ]));
    assert_eq!(recs.len(), 1);
    assert!(recs[0].has_pgp_key());

    let blk = BlocklistItem::list_from_json(&json!([
        {"id":"b1","type":"domain","value":"spam.test"}
    ]));
    assert_eq!(blk[0].item_type, "domain");
    assert_eq!(blk[0].value, "spam.test");

    let logs = DiagnosticLog::list_from_json(&json!([
        {"id":"l1","log_type":"bounce","status":"550 5.1.1","remote_mta":"mx.test"}
    ]));
    assert_eq!(logs[0].remote_mta, "mx.test");

    let keys = AccessKey::list_from_json(&json!([
        {"id":"k1","name":"Android Phone","created_at":"2026-01-01"}
    ]));
    assert_eq!(keys[0].name, "Android Phone");

    let pks = PasskeyCredential::list_from_json(&json!([{"id":"pk1","created_at":"2026-01-02"}]));
    assert_eq!(pks[0].id, "pk1");

    let anns = Announcement::list_from_json(
        &json!([{"title":"Update","body":"Live","link":"https://mailx.net"}]),
    );
    assert_eq!(anns[0].title, "Update");

    let mut acct = UserAccount::default();
    acct.apply_user_json(
        &json!({"id":"u1","email":"ops@example.com","totp_enabled":true,"has_password":false}),
        "fallback@example.com",
    );
    acct.apply_subscription_json(
        &json!({"status":"active","active_until":"2027-01-01","tier":"Pro"}),
    );
    assert_eq!(acct.email, "ops@example.com");
    assert!(acct.totp_enabled);
    assert!(!acct.has_password);
    assert_eq!(acct.sub_tier, "Pro");

    let aliases = vec![
        Alias {
            id: "1".into(),
            created_at: None,
            updated_at: None,
            deleted_at: None,
            name: "ok@mailx.net".into(),
            enabled: true,
            description: String::new(),
            recipients: String::new(),
            from_name: String::new(),
            wildcard: false,
            origin: 0,
            pinned: false,
            paused_until: None,
            stats: AliasStats::default(),
            is_custom_domain: false,
            is_domain_verified: Some(true),
            is_domain_enabled: true,
        },
        Alias {
            id: "2".into(),
            created_at: None,
            updated_at: None,
            deleted_at: None,
            name: "*@mailx.net".into(),
            enabled: true,
            description: String::new(),
            recipients: String::new(),
            from_name: String::new(),
            wildcard: true,
            origin: 0,
            pinned: false,
            paused_until: None,
            stats: AliasStats::default(),
            is_custom_domain: false,
            is_domain_verified: Some(true),
            is_domain_enabled: true,
        },
    ];
    assert_eq!(
        extract_active_standard_alias_names(&aliases),
        vec!["ok@mailx.net".to_string()]
    );
}

#[test]
fn app_icon_catalog_and_normalizer_match_spec() {
    let cat = app_icon_catalog();
    assert_eq!(cat.len(), 5);
    assert_eq!(cat[0].key, "nythe_crimson");
    assert_eq!(ThemePreferences::default().app_icon_key, "nythe_crimson");
    for spec in &cat {
        assert_eq!(normalize_app_icon(&spec.key), spec.key);
        assert_eq!(normalize_app_icon(&spec.key.to_uppercase()), spec.key);
    }
    assert_eq!(normalize_app_icon("official_crimson"), "nythe_crimson");
    assert_eq!(normalize_app_icon("unknown_legacy"), "nythe_crimson");
    assert_eq!(normalize_app_icon("  "), "nythe_crimson");
}

#[test]
fn app_icon_catalog_meets_wcag_graphical_contrast() {
    fn channel_lin(byte: u8) -> f64 {
        let c = f64::from(byte) / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    fn rel_lum(argb: u32) -> f64 {
        let r = ((argb >> 16) & 0xFF) as u8;
        let g = ((argb >> 8) & 0xFF) as u8;
        let b = (argb & 0xFF) as u8;
        0.2126 * channel_lin(r) + 0.7152 * channel_lin(g) + 0.0722 * channel_lin(b)
    }
    fn contrast(fg: u32, bg: u32) -> f64 {
        let (l1, l2) = (rel_lum(fg), rel_lum(bg));
        (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
    }
    for spec in app_icon_catalog() {
        assert!(contrast(spec.envelope_argb, spec.bg_argb) >= 3.0);
        assert!(contrast(spec.left_accent_argb, spec.bg_argb) >= 3.0);
        assert!(contrast(spec.slash_argb, spec.bg_argb) >= 3.0);
    }
}
