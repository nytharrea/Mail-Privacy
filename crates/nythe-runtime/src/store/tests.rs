use super::*;
use crate::workflows::write_cached_aliases;
use nythe_domain::models::AliasStats;
use std::sync::Mutex;

#[derive(Default)]
struct TestKv(Mutex<HashMap<String, String>>);

impl KeyValueStore for TestKv {
    fn get_string(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.0.lock().unwrap().get(key).cloned())
    }
    fn put_string(&self, key: &str, value: &str) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .insert(key.to_string(), value.to_string());
        Ok(())
    }
    fn delete_key(&self, key: &str) -> Result<(), String> {
        self.0.lock().unwrap().remove(key);
        Ok(())
    }
}

fn make_alias(id: &str, name: &str, enabled: bool) -> Alias {
    Alias {
        id: id.into(),
        created_at: Some("2026-11-01T10:00:00Z".into()),
        updated_at: None,
        deleted_at: None,
        name: name.into(),
        enabled,
        description: "Test".into(),
        recipients: "me@example.com".into(),
        from_name: String::new(),
        wildcard: false,
        origin: 0,
        pinned: false,
        paused_until: None,
        stats: AliasStats {
            forwards: 10,
            blocks: 3,
            replies: 1,
            sends: 0,
        },
        is_custom_domain: false,
        is_domain_verified: Some(true),
        is_domain_enabled: true,
    }
}

#[test]
fn hydrate_from_store_restores_session_theme_defaults_and_aliases() {
    let kv = TestKv::default();
    kv.put_string(KEY_BEARER_TOKEN, "cookie:session_xyz")
        .unwrap();
    kv.put_string(KEY_ACCOUNT_EMAIL, "ops@example.com").unwrap();
    kv.put_string(KEY_DEFAULT_DOMAIN, "zeropost.net").unwrap();
    kv.put_string(KEY_BLOCK_TRACKERS, "true").unwrap();
    kv.put_string(KEY_AMOLED_DARK, "true").unwrap();
    write_cached_aliases(&kv, &[make_alias("a1", "quiet@zeropost.net", true)]).unwrap();

    let mut store = AppStore::new();
    let snap = store.hydrate_from_store(&kv);
    assert!(snap.shell.authenticated);
    assert!(snap.is_web_session);
    assert_eq!(snap.shell.capability, SessionCapability::FullWeb);
    assert_eq!(snap.account_email, "ops@example.com");
    assert_eq!(snap.defaults.default_domain, "zeropost.net");
    assert!(snap.defaults.block_trackers);
    assert!(snap.theme.amoled_dark_enabled);
    assert_eq!(snap.aliases.len(), 1);
    assert_eq!(snap.alias_page.total, 1);
    assert_eq!(snap.overview.active_aliases, 1);
}

#[test]
fn filter_chip_transition_signals_refetch_when_crossing_deleted_boundary() {
    let mut store = AppStore::new();
    let (snap1, refetch1) = store.select_filter_chip("pinned".into());
    assert!(!refetch1);
    assert!(snap1.filter.is_custom_filter_active);

    let (_, refetch2) = store.select_filter_chip("deleted".into());
    assert!(refetch2);

    let (snap3, refetch3) = store.reset_filter_options();
    assert!(refetch3);
    assert!(!snap3.filter.is_custom_filter_active);
}

#[test]
fn theme_pref_updates_persist_through_kv_store() {
    let kv = TestKv::default();
    let mut store = AppStore::new();
    let snap = store.update_theme_pref(
        Some(&kv),
        Some(0),
        Some(true),
        Some(true),
        Some("emerald".into()),
        Some("amber".into()),
        Some("aliases".into()),
        Some("turkish_turquoise".into()),
        Some(false),
        Some(true),
    );
    assert_eq!(snap.theme.dark_mode_mode, 0);
    assert!(snap.theme.dynamic_color_enabled);
    assert_eq!(snap.theme.accent_palette_key, "emerald");
    assert_eq!(snap.theme.alias_note_color_key, "amber");
    assert_eq!(snap.theme.start_tab_key, "aliases");
    assert_eq!(snap.theme.app_icon_key, "turkish_turquoise");
    assert!(snap.theme.reduced_motion_enabled);
    assert_eq!(
        kv.get_string(KEY_ACCENT_PALETTE).unwrap().as_deref(),
        Some("emerald")
    );
    assert_eq!(
        kv.get_string(KEY_ALIAS_NOTE_COLOR).unwrap().as_deref(),
        Some("amber")
    );
    assert_eq!(
        kv.get_string(KEY_START_TAB).unwrap().as_deref(),
        Some("aliases")
    );
    assert_eq!(
        kv.get_string(KEY_APP_ICON).unwrap().as_deref(),
        Some("turkish_turquoise")
    );

    // Fresh hydrated store with start_tab_v1 = "aliases" boots straight to Route::Aliases
    // and preserves app_icon_v1.
    kv.put_string(KEY_BEARER_TOKEN, "cookie:boot").unwrap();
    let mut fresh = AppStore::new();
    let booted = fresh.hydrate_from_store(&kv);
    assert_eq!(booted.shell.route, Route::Aliases);
    assert_eq!(booted.theme.app_icon_key, "turkish_turquoise");

    // Unknown/legacy stored app_icon_v1 values safely normalize to the default nythe_crimson icon
    kv.put_string(KEY_APP_ICON, "legacy_vault_shield").unwrap();
    let mut fallback = AppStore::new();
    let hydrated_fallback = fallback.hydrate_from_store(&kv);
    assert_eq!(hydrated_fallback.theme.app_icon_key, "nythe_crimson");

    // Updating with an invalid icon key persists the normalized default rather than garbage
    let normalized = fallback.update_theme_pref(
        Some(&kv),
        None,
        None,
        None,
        None,
        None,
        None,
        Some("  INVALID_ICON  ".into()),
        None,
        None,
    );
    assert_eq!(normalized.theme.app_icon_key, "nythe_crimson");
    assert_eq!(
        kv.get_string(KEY_APP_ICON).unwrap().as_deref(),
        Some("nythe_crimson")
    );
}

#[test]
fn logout_wipes_session_keys_and_preserves_theme() {
    let kv = TestKv::default();
    kv.put_string(KEY_BEARER_TOKEN, "cookie:abc").unwrap();
    kv.put_string(KEY_ACCESS_KEY, "mx_key").unwrap();
    kv.put_string(KEY_DARK_MODE, "0").unwrap();
    let mut store = AppStore::new();
    store.hydrate_from_store(&kv);
    let outcome = store.logout(&kv);
    assert!(outcome.ok);
    assert!(!outcome.snapshot.shell.authenticated);
    assert_eq!(outcome.snapshot.theme.dark_mode_mode, 0);
    assert!(kv.get_string(KEY_BEARER_TOKEN).unwrap().is_none());
    assert!(kv.get_string(KEY_ACCESS_KEY).unwrap().is_none());
}

#[test]
fn csv_export_falls_back_to_local_cache_when_offline() {
    let kv = TestKv::default();
    let mut store = AppStore::new();
    store.set_aliases(vec![make_alias("a1", "quiet@mailx.net", true)]);
    let res = store.export_aliases_csv(&kv);
    assert!(res.ok);
    assert!(res.created_text.contains("quiet@mailx.net"));
}

#[test]
fn access_key_lite_hydration_gates_web_only_sheets_and_routes() {
    let kv = TestKv::default();
    kv.put_string(KEY_BEARER_TOKEN, "mx_live_token_123")
        .unwrap();
    kv.put_string(KEY_ACCESS_KEY, "mx_live_token_123").unwrap();
    kv.put_string(KEY_DEFAULT_DOMAIN, "mailx.net").unwrap();

    let mut store = AppStore::new();
    let snap = store.hydrate_from_store(&kv);
    assert!(snap.shell.authenticated);
    assert!(!snap.is_web_session);
    assert_eq!(snap.shell.capability, SessionCapability::AccessKeyLite);

    let nav_state = store.navigate_to_route(Route::Recipients).unwrap();
    assert_eq!(nav_state.route, Route::Recipients);
    assert!(nav_state.is_current_route_restricted());

    let sheet_err = store.open_sheet_or_reason(Sheet::Account);
    assert!(sheet_err.is_err());
    assert!(sheet_err.unwrap_err().contains("Email or Passkey"));
}

#[test]
fn web_session_navigation_tracks_back_stack_and_filter_navigation() {
    let kv = TestKv::default();
    kv.put_string(KEY_BEARER_TOKEN, "cookie:web_session")
        .unwrap();
    let mut store = AppStore::new();
    store.hydrate_from_store(&kv);

    let s1 = store.navigate_to_route(Route::Home).unwrap();
    assert_eq!(s1.route, Route::Home);
    assert!(s1.can_go_back());

    let s2 = store.navigate_to_route(Route::Settings).unwrap();
    assert_eq!(s2.route, Route::Settings);
    assert!(s2.can_go_back());

    let _ = store.navigate_to_route(Route::Home).unwrap();
    let (snap_filtered, refetch) = store.select_filter_chip("high_spam".into());
    assert!(!refetch);
    assert_eq!(snap_filtered.shell.route, Route::Home);
    assert_eq!(snap_filtered.filter.selected_chip, "high_spam");

    let back = store.dispatch_shell(AppEvent::Back).unwrap();
    assert_eq!(back.route, Route::Aliases);
}

#[test]
fn search_query_and_sort_options_project_alias_page_deterministically() {
    let mut store = AppStore::new();
    let mut a1 = make_alias("a1", "alpha@mailx.net", true);
    a1.description = "Banking".into();
    a1.stats.forwards = 40;
    let mut a2 = make_alias("a2", "zeta@mailx.net", true);
    a2.description = "Shopping".into();
    a2.pinned = true;
    a2.stats.forwards = 2;
    let a3 = make_alias("a3", "paused@mailx.net", false);
    store.set_aliases(vec![a1, a2, a3]);

    let snap_q = store.update_search_query("bank".into());
    assert_eq!(snap_q.alias_page.rows.len(), 1);
    assert_eq!(snap_q.alias_page.rows[0].id, "a1");

    let _ = store.update_search_query(String::new());
    let (snap_sorted, refetch) =
        store.apply_filter_options("active".into(), "forwards".into(), true, false);
    assert!(!refetch);
    assert!(snap_sorted.filter.is_custom_filter_active);
    assert_eq!(snap_sorted.alias_page.rows.len(), 2);
    assert_eq!(snap_sorted.alias_page.rows[0].id, "a1");
    assert_eq!(snap_sorted.alias_page.rows[1].id, "a2");
}

#[test]
fn input_validations_reject_empty_credentials_and_reset_email_offline() {
    let kv = TestKv::default();
    let mut store = AppStore::new();

    let empty_login = store.login_with_password(&kv, "", " ", "", "");
    assert!(!empty_login.ok);
    assert!(empty_login.error.is_some());

    let empty_key = store.login_with_access_key(&kv, "", "   ");
    assert!(!empty_key.ok);

    let empty_reset = store.initiate_password_reset("", "  ");
    assert!(!empty_reset.ok);
    assert!(empty_reset.error.unwrap().contains("email"));
}

#[test]
fn hydrate_tolerates_corrupted_cached_json_without_panicking() {
    let kv = TestKv::default();
    kv.put_string(KEY_BEARER_TOKEN, "cookie:valid").unwrap();
    kv.put_string(KEY_CACHED_ALIASES, "not valid json").unwrap();
    kv.put_string(KEY_AVAILABLE_DOMAINS, "broken").unwrap();
    kv.put_string(KEY_DARK_MODE, "not_an_int").unwrap();

    let mut store = AppStore::new();
    let snap = store.hydrate_from_store(&kv);
    assert!(snap.shell.authenticated);
    assert!(snap.aliases.is_empty());
    assert_eq!(snap.defaults.default_domain, "mailx.net");
}
