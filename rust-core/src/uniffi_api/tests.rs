use super::*;
use crate::secure_store_port::{SecureStorePort, SecureStorePortError};
use nythe_runtime::app_shell as shell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct MemoryStore {
    entries: Mutex<HashMap<String, Vec<u8>>>,
    calls: AtomicUsize,
    fail_with: Mutex<Option<SecureStorePortError>>,
    reenter: Mutex<Option<Arc<NytheCore>>>,
}

impl MemoryStore {
    fn begin_call(&self) -> Result<(), SecureStorePortError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(core) = self.reenter.lock().unwrap().take() {
            core.attach_secure_store(Arc::new(MemoryStore::default()));
        }
        match self.fail_with.lock().unwrap().clone() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

impl SecureStorePort for MemoryStore {
    fn get(&self, key: String) -> Result<Option<Vec<u8>>, SecureStorePortError> {
        self.begin_call()?;
        Ok(self.entries.lock().unwrap().get(&key).cloned())
    }

    fn put(&self, key: String, value: Vec<u8>) -> Result<(), SecureStorePortError> {
        self.begin_call()?;
        self.entries.lock().unwrap().insert(key, value);
        Ok(())
    }

    fn delete(&self, key: String) -> Result<(), SecureStorePortError> {
        self.begin_call()?;
        self.entries.lock().unwrap().remove(&key);
        Ok(())
    }
}

#[test]
fn typed_api_preserves_state_between_calls() {
    let core = NytheCore::new();
    let authenticated = core
        .dispatch(AppEvent::Authenticate {
            capability: SessionCapability::FullWeb,
        })
        .unwrap();
    assert!(authenticated.authenticated);
    assert_eq!(authenticated.capability, SessionCapability::FullWeb);
    assert_eq!(authenticated.revision, 1);

    let overview = core
        .dispatch(AppEvent::Navigate { route: Route::Home })
        .unwrap();
    assert_eq!(overview.route, Route::Home);
    assert_eq!(overview.revision, 2);
    assert!(overview.can_go_back);
    assert_eq!(core.state(), overview);
}

#[test]
fn rejected_events_surface_typed_errors_and_keep_state() {
    let core = NytheCore::new();
    assert_eq!(
        core.dispatch(AppEvent::Navigate {
            route: Route::Aliases
        }),
        Err(NytheCoreError::AuthenticationRequired)
    );
    assert_eq!(
        core.dispatch(AppEvent::Back),
        Err(NytheCoreError::NothingToGoBack)
    );
    assert_eq!(core.state().revision, 0);

    core.dispatch(AppEvent::Authenticate {
        capability: SessionCapability::AccessKeyLite,
    })
    .unwrap();
    assert_eq!(
        core.dispatch(AppEvent::OpenSheet {
            sheet: Sheet::Account
        }),
        Err(NytheCoreError::WebSessionRequired)
    );
}

#[test]
fn back_unwinds_sheet_then_route_through_the_boundary() {
    let core = NytheCore::new();
    core.dispatch(AppEvent::Authenticate {
        capability: SessionCapability::FullWeb,
    })
    .unwrap();
    core.dispatch(AppEvent::Navigate {
        route: Route::Settings,
    })
    .unwrap();
    core.dispatch(AppEvent::OpenSheet {
        sheet: Sheet::Account,
    })
    .unwrap();

    let without_sheet = core.dispatch(AppEvent::Back).unwrap();
    assert_eq!(without_sheet.sheet, None);
    assert_eq!(without_sheet.route, Route::Settings);

    let at_start = core.dispatch(AppEvent::Back).unwrap();
    assert_eq!(at_start.route, Route::Aliases);
    assert!(!at_start.can_go_back);
}

#[test]
fn mirror_enums_round_trip_every_variant() {
    for cap in shell::SessionCapability::ALL {
        assert_eq!(
            shell::SessionCapability::from(SessionCapability::from(cap)),
            cap
        );
    }
    for route in shell::Route::ALL {
        assert_eq!(shell::Route::from(Route::from(route)), route);
    }
    for sheet in shell::Sheet::ALL {
        assert_eq!(shell::Sheet::from(Sheet::from(sheet)), sheet);
    }
}

#[test]
fn mirror_enums_keep_variant_names_in_sync() {
    for route in shell::Route::ALL {
        assert_eq!(format!("{route:?}"), format!("{:?}", Route::from(route)));
    }
    for sheet in shell::Sheet::ALL {
        assert_eq!(format!("{sheet:?}"), format!("{:?}", Sheet::from(sheet)));
    }
}

#[test]
fn events_map_to_the_matching_runtime_events() {
    assert_eq!(
        shell::AppEvent::from(AppEvent::Navigate {
            route: Route::Rules
        }),
        shell::AppEvent::Navigate(shell::Route::Rules)
    );
    assert_eq!(
        shell::AppEvent::from(AppEvent::OpenSheet {
            sheet: Sheet::StepUpAuth
        }),
        shell::AppEvent::OpenSheet(shell::Sheet::StepUpAuth)
    );
    assert_eq!(shell::AppEvent::from(AppEvent::Back), shell::AppEvent::Back);
    assert_eq!(
        shell::AppEvent::from(AppEvent::SignOut),
        shell::AppEvent::SignOut
    );
}

#[test]
fn secure_store_requires_an_attached_adapter() {
    let core = NytheCore::new();
    assert_eq!(
        core.secure_store_get("auth.token".into()),
        Err(SecureStorePortError::NotAttached)
    );
    assert_eq!(
        core.secure_store_put("auth.token".into(), vec![1]),
        Err(SecureStorePortError::NotAttached)
    );
    assert_eq!(
        core.secure_store_delete("auth.token".into()),
        Err(SecureStorePortError::NotAttached)
    );
}

#[test]
fn secure_store_round_trips_through_the_attached_adapter() {
    let core = NytheCore::new();
    core.attach_secure_store(Arc::new(MemoryStore::default()));

    assert_eq!(core.secure_store_get("auth.token".into()), Ok(None));
    core.secure_store_put("auth.token".into(), vec![9, 8, 7])
        .unwrap();
    assert_eq!(
        core.secure_store_get("auth.token".into()),
        Ok(Some(vec![9, 8, 7]))
    );
    core.secure_store_delete("auth.token".into()).unwrap();
    assert_eq!(core.secure_store_get("auth.token".into()), Ok(None));
}

#[test]
fn invalid_keys_never_reach_the_adapter() {
    let store = Arc::new(MemoryStore::default());
    let core = NytheCore::new();
    core.attach_secure_store(store.clone());

    for key in ["", "../token", "a/b", "white space", &"k".repeat(129)] {
        assert_eq!(
            core.secure_store_get(key.to_string()),
            Err(SecureStorePortError::InvalidKey)
        );
        assert_eq!(
            core.secure_store_put(key.to_string(), vec![1]),
            Err(SecureStorePortError::InvalidKey)
        );
        assert_eq!(
            core.secure_store_delete(key.to_string()),
            Err(SecureStorePortError::InvalidKey)
        );
    }
    assert_eq!(store.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn adapter_failures_are_passed_through_unchanged() {
    let store = Arc::new(MemoryStore::default());
    *store.fail_with.lock().unwrap() = Some(SecureStorePortError::Backend {
        detail: "keystore locked".into(),
    });
    let core = NytheCore::new();
    core.attach_secure_store(store);

    assert_eq!(
        core.secure_store_get("auth.token".into()),
        Err(SecureStorePortError::Backend {
            detail: "keystore locked".into()
        })
    );
}

#[test]
fn adapter_may_reenter_the_core_without_deadlock() {
    let core = NytheCore::new();
    let store = Arc::new(MemoryStore::default());
    *store.reenter.lock().unwrap() = Some(core.clone());
    core.attach_secure_store(store.clone());

    assert_eq!(core.secure_store_get("auth.token".into()), Ok(None));
    assert_eq!(store.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn session_save_restore_and_clear_round_trip_through_secure_store() {
    let store = Arc::new(MemoryStore::default());
    let core = NytheCore::new();
    core.attach_secure_store(store.clone());

    let saved = core
        .save_session(
            "https://mailx.net".into(),
            "ak_test".into(),
            "tok_initial".into(),
            "user@example.com".into(),
        )
        .unwrap();
    assert!(saved.authenticated);
    assert!(!saved.is_web_session);
    assert_eq!(saved.capability, SessionCapability::AccessKeyLite);
    assert_eq!(saved.base_url, "https://api.mailx.net");
    assert_eq!(saved.account_email, "user@example.com");
    assert!(core.state().authenticated);
    assert_eq!(core.state().capability, SessionCapability::AccessKeyLite);

    let restarted = NytheCore::new();
    restarted.attach_secure_store(store);
    let restored = restarted.restore_session().unwrap();
    assert_eq!(restored, saved);
    assert!(restarted.state().authenticated);

    let cleared = restarted.clear_session().unwrap();
    assert!(!cleared.authenticated);
    assert!(!restarted.state().authenticated);
    assert_eq!(
        restarted.secure_store_get(KEY_BEARER_TOKEN.into()),
        Ok(None)
    );
}

#[test]
fn session_token_rotation_prevents_stale_token_overwrite() {
    let store = Arc::new(MemoryStore::default());
    let core = NytheCore::new();
    core.attach_secure_store(store);

    core.save_session(
        "https://api.mailx.net".into(),
        String::new(),
        "cookie:sess_1".into(),
        "web@example.com".into(),
    )
    .unwrap();
    assert!(core.session_snapshot().is_web_session);
    assert_eq!(core.state().capability, SessionCapability::FullWeb);

    assert_eq!(
        core.rotate_session_token("cookie:sess_1".into(), "cookie:sess_2".into()),
        Ok(true)
    );
    assert_eq!(
        core.rotate_session_token("cookie:sess_1".into(), "cookie:stale".into()),
        Ok(false)
    );
    assert_eq!(
        core.secure_store_get(KEY_BEARER_TOKEN.into()),
        Ok(Some(b"cookie:sess_2".to_vec()))
    );
}

#[test]
fn session_operations_require_attached_secure_store() {
    let core = NytheCore::new();
    assert_eq!(
        core.restore_session(),
        Err(SecureStorePortError::NotAttached)
    );
    assert_eq!(core.clear_session(), Err(SecureStorePortError::NotAttached));
}

#[test]
fn api_request_requires_active_session() {
    let core = NytheCore::new();
    let res = core.api_request("GET".into(), "/v1/user".into(), String::new());
    assert!(!res.ok);
    assert!(res.error.is_some());
}

#[test]
fn uniffi_local_helpers_return_json_envelopes() {
    let info: serde_json::Value = serde_json::from_str(&uniffi_get_skeleton_info()).unwrap();
    assert_eq!(info["ok"], true);
    let nato: serde_json::Value =
        serde_json::from_str(&uniffi_encode_nato_phonetic("a@b.com".into())).unwrap();
    assert_eq!(nato["ok"], true);
}

#[test]
fn concurrent_token_rotation_only_succeeds_once() {
    use std::sync::Barrier;

    let store = Arc::new(MemoryStore::default());
    let core = NytheCore::new();
    core.attach_secure_store(store);
    core.save_session(
        "https://api.mailx.net".into(),
        "ak_key".into(),
        "tok_initial".into(),
        "user@example.com".into(),
    )
    .unwrap();

    let barrier = Arc::new(Barrier::new(8));
    let handles: Vec<_> = (0..8)
        .map(|idx| {
            let c = core.clone();
            let b = barrier.clone();
            std::thread::spawn(move || {
                b.wait();
                let next = format!("tok_winner_{idx}");
                let rotated = c
                    .rotate_session_token("tok_initial".into(), next.clone())
                    .unwrap();
                (rotated, next)
            })
        })
        .collect();

    let mut winners = Vec::new();
    for h in handles {
        let (rotated, token) = h.join().unwrap();
        if rotated {
            winners.push(token);
        }
    }
    assert_eq!(winners.len(), 1);
    assert_eq!(
        core.secure_store_get(KEY_BEARER_TOKEN.into()),
        Ok(Some(winners[0].as_bytes().to_vec()))
    );
}

#[test]
fn uniffi_logout_session_clears_state_and_store() {
    let store = Arc::new(MemoryStore::default());
    let core = NytheCore::new();
    core.attach_secure_store(store);
    core.save_session(
        "http://127.0.0.1:1".into(),
        String::new(),
        "cookie:sess".into(),
        "me@example.com".into(),
    )
    .unwrap();
    let res = core.logout_session();
    assert!(res.ok);
    assert!(!core.session_snapshot().authenticated);
    assert!(!core.state().authenticated);
    assert_eq!(core.secure_store_get(KEY_BEARER_TOKEN.into()), Ok(None));
}

#[test]
fn uniffi_rotate_session_token_rejects_empty_and_identical() {
    let store = Arc::new(MemoryStore::default());
    let core = NytheCore::new();
    core.attach_secure_store(store);
    core.save_session(
        "https://api.mailx.net".into(),
        "ak".into(),
        "tok_1".into(),
        "u@example.com".into(),
    )
    .unwrap();
    let blank = core.rotate_session_token("tok_1".into(), "   ".into());
    let same = core.rotate_session_token("tok_1".into(), "tok_1".into());
    assert_eq!(blank, Ok(false));
    assert_eq!(same, Ok(false));
}

#[test]
fn uniffi_local_helpers_handle_invalid_inputs_safely() {
    let bad_key: serde_json::Value =
        serde_json::from_str(&uniffi_validate_access_key("short".into())).unwrap();
    assert_eq!(bad_key["ok"], false);

    let bad_totp: serde_json::Value =
        serde_json::from_str(&uniffi_generate_totp_token("!!!".into(), 1000)).unwrap();
    assert_eq!(bad_totp["ok"], false);

    let bad_watch: serde_json::Value = serde_json::from_str(&uniffi_detect_alias_watch_events(
        "not-json".into(),
        "[]".into(),
        "[]".into(),
    ))
    .unwrap();
    assert_eq!(bad_watch["ok"], false);

    let bad_csv: serde_json::Value =
        serde_json::from_str(&uniffi_format_aliases_csv("not-json".into())).unwrap();
    assert_eq!(bad_csv["ok"], false);
}

#[test]
fn uniffi_local_helpers_and_typed_overview_round_trips() {
    let valid_key = concat!(
        "550e8400-e29b-41d4-a716-446655440000.",
        "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6"
    );
    let key_res: serde_json::Value =
        serde_json::from_str(&uniffi_validate_access_key(valid_key.into())).unwrap();
    assert_eq!(key_res["ok"], true);

    let suffix: serde_json::Value =
        serde_json::from_str(&uniffi_generate_random_suffix(8)).unwrap();
    assert_eq!(suffix["ok"], true);
    assert_eq!(suffix["data"].as_str().unwrap().len(), 8);

    let totp: serde_json::Value =
        serde_json::from_str(&uniffi_generate_totp_token("JBSWY3DPEHPK3PXP".into(), 59)).unwrap();
    assert_eq!(totp["ok"], true);

    let core = NytheCore::new();
    let encoded = "eyJuIjoyLCJ0IjpbeyJkIjoidHJhY2suZXhhbXBsZS5jb20iLCJlIjoiaW1nIiwiciI6ImRvbWFpbiJ9LHsiZCI6Im1haWxjaGltcC5jb20iLCJlIjoiaW1nIiwiciI6InRpbnkifV19";
    let trackers =
        core.decode_trackers_deep_link(format!("https://mailx.net/trackers-report#{encoded}"));
    assert!(trackers.ok);
    assert_eq!(trackers.total, 2);
    assert_eq!(trackers.findings.len(), 2);
}

#[test]
fn uniffi_alias_rows_and_overview_work_end_to_end() {
    let core = NytheCore::new();
    let sample = concat!(
        r#"[{"id":"a1","name":"quiet.haze16@mailx.net","enabled":true,"pinned":true,"#,
        r#""description":"GitHub","stats":{"forwards":12,"blocks":0,"replies":1,"sends":0}},"#,
        r#"{"id":"a2","name":"spam.trap@mailx.net","enabled":true,"pinned":false,"#,
        r#""description":"Forum","stats":{"forwards":2,"blocks":5,"replies":0,"sends":0}}]"#
    );
    assert_eq!(core.set_cached_aliases_json(sample.into()), 2);

    let page = core.alias_rows(
        AliasQuery {
            chip_key: "active_inactive".into(),
            search_query: String::new(),
            sort_field: "forwards".into(),
            sort_descending: true,
            pinned_first: true,
        },
        1_795_700_000,
    );
    assert_eq!(page.total, 2);
    assert_eq!(page.rows[0].id, "a1");
    assert_eq!(page.rows[0].chip, None);
    assert_eq!(page.rows[1].id, "a2");
    assert_eq!(page.rows[1].chip, Some(AliasChip::HighSpam));

    let overview = core.compute_overview_snapshot(
        r#"{"forwards":14,"blocks":5,"replies":1,"sends":0,"aliases":2,"messages":[{"created_at":"2026-11-17T12:00:00Z","type":0},{"created_at":"2026-11-17T13:00:00Z","type":1}]}"#.into(),
        r#"{"status":"grace_period","active_until":"2026-12-01T00:00:00Z"}"#.into(),
        true,
        false,
        true,
        1_794_916_800,
    );
    assert_eq!(overview.total_events_90d, 20);
    assert_eq!(overview.week_forwards, 1);
    assert_eq!(overview.week_blocks, 1);
    assert_eq!(overview.high_spam_aliases, 1);
    assert_eq!(
        overview.subscription_banner,
        SubscriptionBanner::GracePeriod {
            active_until: "2026-12-01T00:00:00Z".into()
        }
    );

    core.clear_cached_aliases();
    let empty = core.alias_rows(
        AliasQuery {
            chip_key: "active_inactive".into(),
            search_query: String::new(),
            sort_field: "created_at".into(),
            sort_descending: true,
            pinned_first: true,
        },
        1_795_700_000,
    );
    assert_eq!(empty.total, 0);
}
