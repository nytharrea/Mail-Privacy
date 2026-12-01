//! UniFFI bindings for the Rust-owned `NytheAppEngine`, headless OS workflows,
//! encrypted backup codec, and typed presentation helpers.

use crate::secure_store_port::SecureStorePort;
use crate::uniffi_api::{
    AppEvent, AppState, NytheCoreError, Route, Sheet, TrackerFindingRecord, TrackersReportResult,
};
use crate::uniffi_records::{
    ActionOutcomeRecord, ActivityRingSegmentRecord, AliasChipCountRecord, AliasCreateDraftRecord,
    AliasCreatePayloadRecord, AliasDetailRecord, AliasNoteColorRecord, AliasWatchPollRecord,
    AppIconRecord, AppSnapshotRecord, BackupCodecException, BackupPolicyRecord,
    BackupRestorePlanRecord, ComputedAddressRecord, DnsConfigRecord, DnsSetupCardListRecord,
    FilterUpdateRecord, LabeledOptionRecord, MtaBounceRecord, PasskeyBeginRecord,
    PasswordProgressRecord, PgpInspectionRecord, PhoneticPairRecord, PinnedWidgetRowRecord,
    PrivacyStatsWidgetRecord, QrMatrixRecord, QuickAliasWorkflowRecord, QuickTileStateRecord,
    QuickWidgetStateRecord, ReverseAliasBootstrapRecord, RuleActionRecord, RuleCatalogRecord,
    RuleConditionRecord, RuleQuickTemplateRecord, RuleRecord, RuleSimulationInputRecord,
    RuleSimulationRecord, TotpLivePreviewRecord, VaultLockStateRecord, WatchToggleRecord,
    WidgetRefreshRecord,
};
use nythe_domain::entities;
use nythe_runtime::presenters;
use nythe_runtime::skeleton;
use nythe_runtime::store::{detached, AppStore};
use nythe_runtime::workflows::{self, KeyValueStore};
use nythe_security::backup_codec;
use nythe_security::secure_store::validate_secure_store_key;
use serde_json::json;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

struct PortKvAdapter {
    port: Arc<dyn SecureStorePort>,
}

impl KeyValueStore for PortKvAdapter {
    fn get_string(&self, key: &str) -> Result<Option<String>, String> {
        validate_secure_store_key(key).map_err(|e| e.to_string())?;
        match self.port.get(key.to_string()).map_err(|e| e.to_string())? {
            Some(bytes) => String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| "Stored value is not valid UTF-8".to_string()),
            None => Ok(None),
        }
    }

    fn put_string(&self, key: &str, value: &str) -> Result<(), String> {
        validate_secure_store_key(key).map_err(|e| e.to_string())?;
        self.port
            .put(key.to_string(), value.as_bytes().to_vec())
            .map_err(|e| e.to_string())
    }

    fn delete_key(&self, key: &str) -> Result<(), String> {
        validate_secure_store_key(key).map_err(|e| e.to_string())?;
        self.port.delete(key.to_string()).map_err(|e| e.to_string())
    }
}

struct DetachedKv;

impl KeyValueStore for DetachedKv {
    fn get_string(&self, _key: &str) -> Result<Option<String>, String> {
        Err("Secure store is not attached".into())
    }
    fn put_string(&self, _key: &str, _value: &str) -> Result<(), String> {
        Err("Secure store is not attached".into())
    }
    fn delete_key(&self, _key: &str) -> Result<(), String> {
        Err("Secure store is not attached".into())
    }
}

/// Process-scoped Rust Application Engine owning the complete `AppStore` state
/// and executing all business actions through the attached `SecureStorePort`.
#[derive(uniffi::Object)]
pub struct NytheAppEngine {
    store: Mutex<AppStore>,
    kv_port: Mutex<Option<Arc<dyn SecureStorePort>>>,
    snapshot_cache: RwLock<Option<AppSnapshotRecord>>,
}

impl NytheAppEngine {
    fn store_guard(&self) -> MutexGuard<'_, AppStore> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn publish_snapshot(&self, snap: AppSnapshotRecord) -> AppSnapshotRecord {
        *self
            .snapshot_cache
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Some(snap.clone());
        snap
    }

    fn publish_outcome(&self, outcome: ActionOutcomeRecord) -> ActionOutcomeRecord {
        *self
            .snapshot_cache
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Some(outcome.snapshot.clone());
        outcome
    }

    fn kv(&self) -> Box<dyn KeyValueStore> {
        let slot = self.kv_port.lock().unwrap_or_else(PoisonError::into_inner);
        match slot.clone() {
            Some(port) => Box::new(PortKvAdapter { port }),
            None => Box::new(DetachedKv),
        }
    }
}

#[uniffi::export]
impl NytheAppEngine {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            store: Mutex::new(AppStore::new()),
            kv_port: Mutex::new(None),
            snapshot_cache: RwLock::new(None),
        })
    }

    pub fn attach_secure_store(&self, port: Arc<dyn SecureStorePort>) {
        *self.kv_port.lock().unwrap_or_else(PoisonError::into_inner) = Some(port);
    }

    pub fn hydrate(&self) -> AppSnapshotRecord {
        let kv = self.kv();
        let snap: AppSnapshotRecord = self.store_guard().hydrate_from_store(kv.as_ref()).into();
        self.publish_snapshot(snap)
    }

    pub fn snapshot(&self) -> AppSnapshotRecord {
        if let Some(cached) = self
            .snapshot_cache
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
        {
            return cached;
        }
        let snap: AppSnapshotRecord = self.store_guard().snapshot().into();
        self.publish_snapshot(snap)
    }

    pub fn dispatch_shell(&self, event: AppEvent) -> Result<AppState, NytheCoreError> {
        let next = self.store_guard().dispatch_shell(event.into())?;
        Ok(next.into())
    }

    pub fn navigate(&self, route: Route) -> Result<AppSnapshotRecord, NytheCoreError> {
        let snap: AppSnapshotRecord = {
            let mut s = self.store_guard();
            s.navigate_to_route(route.into())?;
            s.snapshot().into()
        };
        Ok(self.publish_snapshot(snap))
    }

    pub fn open_sheet(&self, sheet: Sheet) -> ActionOutcomeRecord {
        let mut s = self.store_guard();
        match s.open_sheet_or_reason(sheet.into()) {
            Ok(_) => ActionOutcomeRecord {
                ok: true,
                toast: None,
                error: None,
                error_code: None,
                requires_step_up: false,
                requires_totp: false,
                created_text: String::new(),
                snapshot: s.snapshot().into(),
            },
            Err(msg) => ActionOutcomeRecord {
                ok: false,
                toast: Some(msg.clone()),
                error: Some(msg),
                error_code: None,
                requires_step_up: false,
                requires_totp: false,
                created_text: String::new(),
                snapshot: s.snapshot().into(),
            },
        }
    }

    pub fn close_sheet(&self) -> AppSnapshotRecord {
        let mut s = self.store_guard();
        let _ = s.dispatch_shell(nythe_runtime::app_shell::AppEvent::CloseSheet);
        s.snapshot().into()
    }

    pub fn back(&self) -> Result<AppSnapshotRecord, NytheCoreError> {
        let mut s = self.store_guard();
        s.dispatch_shell(nythe_runtime::app_shell::AppEvent::Back)?;
        Ok(s.snapshot().into())
    }

    pub fn update_search_query(&self, query: String) -> AppSnapshotRecord {
        let snap: AppSnapshotRecord = self.store_guard().update_search_query(query).into();
        self.publish_snapshot(snap)
    }

    pub fn select_filter_chip(&self, chip_key: String) -> FilterUpdateRecord {
        let (snap, needs_server_refetch) = self.store_guard().select_filter_chip(chip_key);
        FilterUpdateRecord {
            snapshot: snap.into(),
            needs_server_refetch,
        }
    }

    pub fn apply_filter_options(
        &self,
        selected_chip: String,
        sort_field: String,
        sort_descending: bool,
        pinned_first: bool,
    ) -> FilterUpdateRecord {
        let (snap, needs_server_refetch) = self.store_guard().apply_filter_options(
            selected_chip,
            sort_field,
            sort_descending,
            pinned_first,
        );
        FilterUpdateRecord {
            snapshot: snap.into(),
            needs_server_refetch,
        }
    }

    pub fn reset_filter_options(&self) -> FilterUpdateRecord {
        let (snap, needs_server_refetch) = self.store_guard().reset_filter_options();
        FilterUpdateRecord {
            snapshot: snap.into(),
            needs_server_refetch,
        }
    }

    pub fn set_block_screenshots(&self, enabled: bool) -> AppSnapshotRecord {
        let kv = self.kv();
        let snap: AppSnapshotRecord = self
            .store_guard()
            .set_block_screenshots(Some(kv.as_ref()), enabled)
            .into();
        self.publish_snapshot(snap)
    }

    pub fn set_alias_search_enabled(&self, enabled: bool) -> AppSnapshotRecord {
        let kv = self.kv();
        let snap: AppSnapshotRecord = self
            .store_guard()
            .set_alias_search_enabled(Some(kv.as_ref()), enabled)
            .into();
        self.publish_snapshot(snap)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_theme_pref(
        &self,
        dark_mode_mode: Option<i32>,
        dynamic_color_enabled: Option<bool>,
        amoled_dark_enabled: Option<bool>,
        accent_palette_key: Option<String>,
        alias_note_color_key: Option<String>,
        start_tab_key: Option<String>,
        app_icon_key: Option<String>,
        expressive_motion_enabled: Option<bool>,
        reduced_motion_enabled: Option<bool>,
    ) -> AppSnapshotRecord {
        let kv = self.kv();
        self.store_guard()
            .update_theme_pref(
                Some(kv.as_ref()),
                dark_mode_mode,
                dynamic_color_enabled,
                amoled_dark_enabled,
                accent_palette_key,
                alias_note_color_key,
                start_tab_key,
                app_icon_key,
                expressive_motion_enabled,
                reduced_motion_enabled,
            )
            .into()
    }

    pub fn login_with_password(
        &self,
        base_url: String,
        email: String,
        password: String,
        otp: String,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .login_with_password(kv.as_ref(), &base_url, &email, &password, &otp)
            .into();
        self.publish_outcome(out)
    }

    pub fn login_with_access_key(
        &self,
        base_url: String,
        access_key: String,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .login_with_access_key(kv.as_ref(), &base_url, &access_key)
            .into();
        self.publish_outcome(out)
    }

    pub fn passkey_login_begin(&self, base_url: String, email: String) -> PasskeyBeginRecord {
        self.store_guard()
            .passkey_login_begin(&base_url, &email)
            .into()
    }

    pub fn passkey_login_finish(
        &self,
        base_url: String,
        ceremony_cookie: String,
        credential_json: String,
        discoverable: bool,
        fallback_email: String,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .passkey_login_finish(
                kv.as_ref(),
                &base_url,
                &ceremony_cookie,
                &credential_json,
                discoverable,
                &fallback_email,
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn passkey_register_begin(&self) -> PasskeyBeginRecord {
        let kv = self.kv();
        detached::passkey_register_begin(&self.store, kv.as_ref()).into()
    }

    pub fn passkey_register_finish(
        &self,
        ceremony_cookie: String,
        credential_json: String,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .passkey_register_finish(kv.as_ref(), &ceremony_cookie, &credential_json)
            .into();
        self.publish_outcome(out)
    }

    pub fn step_up_password(&self, password: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .step_up_password(kv.as_ref(), &password)
            .into();
        self.publish_outcome(out)
    }

    pub fn step_up_passkey_begin(&self) -> PasskeyBeginRecord {
        let kv = self.kv();
        self.store_guard().step_up_passkey_begin(kv.as_ref()).into()
    }

    pub fn step_up_passkey_finish(
        &self,
        ceremony_cookie: String,
        credential_json: String,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .step_up_passkey_finish(kv.as_ref(), &ceremony_cookie, &credential_json)
            .into();
        self.publish_outcome(out)
    }

    pub fn initiate_password_reset(&self, base_url: String, email: String) -> ActionOutcomeRecord {
        let out: ActionOutcomeRecord = self
            .store_guard()
            .initiate_password_reset(&base_url, &email)
            .into();
        self.publish_outcome(out)
    }

    pub fn confirm_password_reset(
        &self,
        base_url: String,
        otp: String,
        new_password: String,
    ) -> ActionOutcomeRecord {
        let out: ActionOutcomeRecord = self
            .store_guard()
            .confirm_password_reset(&base_url, &otp, &new_password)
            .into();
        self.publish_outcome(out)
    }

    pub fn refresh_all_data(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self.store_guard().refresh_all_data(kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn sync_server_defaults(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::sync_server_defaults(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn update_default_setting(
        &self,
        action: String,
        params_json: String,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::update_default_setting(&self.store, kv.as_ref(), &action, &params_json)
                .into();
        self.publish_outcome(out)
    }

    pub fn set_default_domain(&self, domain: String) -> ActionOutcomeRecord {
        self.update_default_setting(
            "set_default_domain".into(),
            json!({ "domain": domain }).to_string(),
        )
    }

    pub fn set_default_recipient(&self, recipient: String) -> ActionOutcomeRecord {
        self.update_default_setting(
            "set_default_recipient".into(),
            json!({ "recipient": recipient }).to_string(),
        )
    }

    pub fn set_default_format(&self, format: String) -> ActionOutcomeRecord {
        self.update_default_setting(
            "set_alias_format".into(),
            json!({ "alias_format": format }).to_string(),
        )
    }

    pub fn set_default_from_name(&self, from_name: String) -> ActionOutcomeRecord {
        self.update_default_setting(
            "set_from_name".into(),
            json!({ "from_name": from_name }).to_string(),
        )
    }

    pub fn set_remove_header(&self, remove_header: bool) -> ActionOutcomeRecord {
        self.update_default_setting(
            "set_remove_header".into(),
            json!({ "remove_header": remove_header }).to_string(),
        )
    }

    pub fn set_block_trackers(&self, block_trackers: bool) -> ActionOutcomeRecord {
        self.update_default_setting(
            "set_block_trackers".into(),
            json!({ "block_trackers": block_trackers }).to_string(),
        )
    }

    pub fn set_unsubscribe_behaviour(&self, behaviour: i32) -> ActionOutcomeRecord {
        self.update_default_setting(
            "set_unsubscribe_behaviour".into(),
            json!({ "list_unsubscribe_behaviour": behaviour }).to_string(),
        )
    }

    pub fn set_log_issues(&self, log_issues: bool) -> ActionOutcomeRecord {
        self.update_default_setting(
            "set_log_issues".into(),
            json!({ "log_issues": log_issues }).to_string(),
        )
    }

    pub fn refresh_aliases(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = detached::refresh_aliases(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn create_quick_alias(&self, description: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .create_quick_alias(kv.as_ref(), &description)
            .into();
        self.publish_outcome(out)
    }

    pub fn create_alias(&self, request_json: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .create_alias(kv.as_ref(), &request_json)
            .into();
        self.publish_outcome(out)
    }

    pub fn toggle_alias_enabled(&self, alias_id: String, enabled: bool) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::toggle_alias_enabled(&self.store, kv.as_ref(), &alias_id, enabled).into();
        self.publish_outcome(out)
    }

    pub fn toggle_alias_pinned(&self, alias_id: String, pinned: bool) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::toggle_alias_pinned(&self.store, kv.as_ref(), &alias_id, pinned).into();
        self.publish_outcome(out)
    }

    pub fn update_alias_metadata(
        &self,
        alias_id: String,
        description: String,
        from_name: String,
        recipients: String,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .update_alias_metadata(
                kv.as_ref(),
                &alias_id,
                &description,
                &from_name,
                &recipients,
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn pause_alias(&self, alias_id: String, value: i32, unit: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::pause_alias(&self.store, kv.as_ref(), &alias_id, value, &unit).into();
        self.publish_outcome(out)
    }

    pub fn unpause_alias(&self, alias_id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::unpause_alias(&self.store, kv.as_ref(), &alias_id).into();
        self.publish_outcome(out)
    }

    pub fn restore_alias(&self, alias_id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .restore_alias(kv.as_ref(), &alias_id)
            .into();
        self.publish_outcome(out)
    }

    pub fn forget_alias(&self, alias_id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .forget_alias(kv.as_ref(), &alias_id)
            .into();
        self.publish_outcome(out)
    }

    pub fn delete_alias(&self, alias_id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .delete_alias(kv.as_ref(), &alias_id)
            .into();
        self.publish_outcome(out)
    }

    pub fn bulk_aliases_action(
        &self,
        action: String,
        ids: Vec<String>,
        flag: bool,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .bulk_aliases_action(kv.as_ref(), &action, &ids, flag)
            .into();
        self.publish_outcome(out)
    }

    pub fn fetch_wildcard_domain_info(&self, domain_param: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .fetch_wildcard_domain_info(kv.as_ref(), &domain_param)
            .into();
        self.publish_outcome(out)
    }

    pub fn fetch_recipients(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = detached::fetch_recipients(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn add_recipient(&self, email: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .mutate_recipient(
                kv.as_ref(),
                "add_recipient",
                &json!({ "email": email.trim() }).to_string(),
                "Recipient added. Check email for OTP.",
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn send_recipient_otp(&self, recipient_id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .mutate_recipient(
                kv.as_ref(),
                "send_recipient_otp",
                &json!({ "recipient_id": recipient_id }).to_string(),
                "Verification code sent",
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn verify_recipient_otp(&self, recipient_id: String, otp: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .mutate_recipient(
                kv.as_ref(),
                "verify_recipient_otp",
                &json!({ "recipient_id": recipient_id, "otp": otp.trim() }).to_string(),
                "Recipient verified",
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn update_recipient_pgp(
        &self,
        recipient_id: String,
        pgp_key: String,
        pgp_enabled: bool,
        pgp_inline: bool,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .mutate_recipient(
                kv.as_ref(),
                "update_recipient_pgp",
                &json!({
                    "id": recipient_id,
                    "pgp_key": pgp_key.trim(),
                    "pgp_enabled": pgp_enabled,
                    "pgp_inline": pgp_inline
                })
                .to_string(),
                "PGP settings saved",
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn delete_recipient(
        &self,
        recipient_id: String,
        fallback_recipients: String,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .mutate_recipient(
                kv.as_ref(),
                "delete_recipient",
                &json!({ "recipient_id": recipient_id, "recipients": fallback_recipients })
                    .to_string(),
                "Recipient deleted",
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn fetch_domains(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = detached::fetch_domains(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn add_custom_domain(&self, domain_name: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .add_custom_domain(kv.as_ref(), &domain_name)
            .into();
        self.publish_outcome(out)
    }

    pub fn verify_domain_dns(&self, domain_id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .verify_domain_dns(kv.as_ref(), &domain_id)
            .into();
        self.publish_outcome(out)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_custom_domain(
        &self,
        id: String,
        description: String,
        recipient: String,
        from_name: String,
        enabled: bool,
        catch_all: bool,
        create_alias: bool,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .mutate_custom_domain(
                kv.as_ref(),
                "update_custom_domain",
                &json!({
                    "id": id,
                    "description": description.trim(),
                    "recipient": recipient.trim(),
                    "from_name": from_name.trim(),
                    "enabled": enabled,
                    "catch_all": catch_all,
                    "create_alias": create_alias
                })
                .to_string(),
                "Domain settings updated",
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn delete_custom_domain(&self, domain_id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .mutate_custom_domain(
                kv.as_ref(),
                "delete_custom_domain",
                &json!({ "domain_id": domain_id }).to_string(),
                "Domain deleted",
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn fetch_blocklist(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = detached::fetch_blocklist(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn add_blocklist_item(&self, item_type: String, value: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .mutate_blocklist(
                kv.as_ref(),
                "add_blocklist_item",
                &json!({ "type": item_type, "value": value.trim() }).to_string(),
                "Added to blocklist",
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn delete_blocklist_item(&self, id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .mutate_blocklist(
                kv.as_ref(),
                "delete_blocklist_item",
                &json!({ "id": id }).to_string(),
                "Removed from blocklist",
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn fetch_rules(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = detached::fetch_rules(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn save_rule(
        &self,
        rule_id: Option<String>,
        name: String,
        operator: String,
        conditions: Vec<RuleConditionRecord>,
        actions: Vec<RuleActionRecord>,
        forwards: bool,
        replies: bool,
        sends: bool,
        active: bool,
    ) -> ActionOutcomeRecord {
        let kv = self.kv();
        let conds: Vec<entities::RuleCondition> = conditions
            .into_iter()
            .map(entities::RuleCondition::from)
            .collect();
        let acts: Vec<entities::RuleAction> = actions
            .into_iter()
            .map(entities::RuleAction::from)
            .collect();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .save_rule(
                kv.as_ref(),
                rule_id.as_deref(),
                &name,
                &operator,
                &conds,
                &acts,
                forwards,
                replies,
                sends,
                active,
            )
            .into();
        self.publish_outcome(out)
    }

    pub fn toggle_rule_active(&self, rule_id: String, active: bool) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .toggle_rule_active(kv.as_ref(), &rule_id, active)
            .into();
        self.publish_outcome(out)
    }

    pub fn move_rule_order(&self, rule_id: String, move_up: bool) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .move_rule_order(kv.as_ref(), &rule_id, move_up)
            .into();
        self.publish_outcome(out)
    }

    pub fn delete_rule(&self, rule_id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self.store_guard().delete_rule(kv.as_ref(), &rule_id).into();
        self.publish_outcome(out)
    }

    pub fn fetch_user_stats(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = detached::fetch_user_stats(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn check_server_health(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::check_server_health(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn fetch_diagnostic_logs(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::fetch_diagnostic_logs(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn fetch_bounce_log_file(&self, log_id: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::fetch_bounce_log_file(&self.store, kv.as_ref(), &log_id).into();
        self.publish_outcome(out)
    }

    pub fn delete_all_diagnostic_logs(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::delete_all_diagnostic_logs(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn fetch_account_and_subscription(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::fetch_account_and_subscription(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn fetch_announcements(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::fetch_announcements(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn account_action(&self, action: String, params_json: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::account_action(&self.store, kv.as_ref(), &action, &params_json).into();
        self.publish_outcome(out)
    }

    pub fn send_account_otp(&self) -> ActionOutcomeRecord {
        self.account_action("send_account_otp".into(), "{}".into())
    }

    pub fn verify_account_otp(&self, otp: String) -> ActionOutcomeRecord {
        self.account_action(
            "verify_account_otp".into(),
            json!({ "otp": otp.trim() }).to_string(),
        )
    }

    pub fn delete_passkey(&self, credential_id: String) -> ActionOutcomeRecord {
        self.account_action(
            "delete_passkey".into(),
            json!({ "credential_id": credential_id }).to_string(),
        )
    }

    pub fn change_password(
        &self,
        old_password: String,
        new_password: String,
    ) -> ActionOutcomeRecord {
        self.account_action(
            "change_password".into(),
            json!({ "old_password": old_password, "password": new_password }).to_string(),
        )
    }

    pub fn change_email_with_stepup(
        &self,
        new_email: String,
        current_password: String,
    ) -> ActionOutcomeRecord {
        self.account_action(
            "change_email_with_stepup".into(),
            json!({ "email": new_email.trim(), "current_password": current_password }).to_string(),
        )
    }

    pub fn initiate_totp(&self) -> ActionOutcomeRecord {
        self.account_action("initiate_totp".into(), "{}".into())
    }

    pub fn confirm_totp(&self, otp: String) -> ActionOutcomeRecord {
        self.account_action(
            "confirm_totp".into(),
            json!({ "otp": otp.trim() }).to_string(),
        )
    }

    pub fn disable_totp(&self, otp: String) -> ActionOutcomeRecord {
        self.account_action(
            "disable_totp".into(),
            json!({ "otp": otp.trim() }).to_string(),
        )
    }

    pub fn create_access_key(&self, name: String, expires_days: i32) -> ActionOutcomeRecord {
        self.account_action(
            "create_access_key".into(),
            json!({ "name": name.trim(), "expires_days": expires_days }).to_string(),
        )
    }

    pub fn delete_access_key(&self, id: String) -> ActionOutcomeRecord {
        self.account_action("delete_access_key".into(), json!({ "id": id }).to_string())
    }

    pub fn request_delete_account_with_stepup(
        &self,
        current_password: String,
    ) -> ActionOutcomeRecord {
        self.account_action(
            "request_delete_account_with_stepup".into(),
            json!({ "current_password": current_password }).to_string(),
        )
    }

    pub fn confirm_delete_account(&self, otp: String) -> ActionOutcomeRecord {
        self.account_action(
            "confirm_delete_account".into(),
            json!({ "otp": otp.trim() }).to_string(),
        )
    }

    pub fn clear_newly_created_access_key_token(&self) -> AppSnapshotRecord {
        self.store_guard()
            .clear_newly_created_access_key_token()
            .into()
    }

    pub fn export_aliases_csv(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord =
            detached::export_aliases_csv(&self.store, kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn import_aliases_csv(&self, csv_text: String) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self
            .store_guard()
            .import_aliases_csv(kv.as_ref(), &csv_text)
            .into();
        self.publish_outcome(out)
    }

    pub fn logout(&self) -> ActionOutcomeRecord {
        let kv = self.kv();
        let out: ActionOutcomeRecord = self.store_guard().logout(kv.as_ref()).into();
        self.publish_outcome(out)
    }

    pub fn decode_trackers_deep_link(&self, raw_url_or_fragment: String) -> TrackersReportResult {
        match skeleton::decode_trackers_snapshot(&raw_url_or_fragment) {
            Ok(snap) => TrackersReportResult {
                ok: true,
                error: None,
                total: snap.total,
                high_severity_count: snap.high_severity_count,
                pixel_beacon_count: snap.pixel_beacon_count,
                link_redirect_count: snap.link_redirect_count,
                unique_domains: snap.unique_domains,
                findings: snap
                    .findings
                    .into_iter()
                    .map(TrackerFindingRecord::from)
                    .collect(),
            },
            Err(err) => TrackersReportResult {
                ok: false,
                error: Some(err),
                total: 0,
                high_severity_count: 0,
                pixel_beacon_count: 0,
                link_redirect_count: 0,
                unique_domains: Vec::new(),
                findings: Vec::new(),
            },
        }
    }
}

// --- Headless OS Workflow UniFFI entrypoints ---

#[uniffi::export]
pub fn uniffi_decode_trackers_deep_link(raw_url_or_fragment: String) -> TrackersReportResult {
    match skeleton::decode_trackers_snapshot(&raw_url_or_fragment) {
        Ok(snap) => TrackersReportResult {
            ok: true,
            error: None,
            total: snap.total,
            high_severity_count: snap.high_severity_count,
            pixel_beacon_count: snap.pixel_beacon_count,
            link_redirect_count: snap.link_redirect_count,
            unique_domains: snap.unique_domains,
            findings: snap
                .findings
                .into_iter()
                .map(TrackerFindingRecord::from)
                .collect(),
        },
        Err(err) => TrackersReportResult {
            ok: false,
            error: Some(err),
            total: 0,
            high_severity_count: 0,
            pixel_beacon_count: 0,
            link_redirect_count: 0,
            unique_domains: Vec::new(),
            findings: Vec::new(),
        },
    }
}

#[uniffi::export]
pub fn uniffi_backup_policy() -> BackupPolicyRecord {
    backup_codec::backup_policy().into()
}

#[uniffi::export]
pub fn uniffi_session_wipe_keys() -> Vec<String> {
    workflows::session_wipe_keys()
}

#[uniffi::export]
pub fn uniffi_max_alias_search_shortcuts() -> u32 {
    workflows::max_alias_search_shortcuts()
}

#[uniffi::export]
pub fn uniffi_default_reverse_alias_bootstrap() -> ReverseAliasBootstrapRecord {
    workflows::default_reverse_alias_bootstrap().into()
}

#[uniffi::export]
pub fn uniffi_fail_closed_vault_lock_state() -> VaultLockStateRecord {
    let v = workflows::fail_closed_vault_lock_state();
    VaultLockStateRecord {
        biometric_enabled: v.biometric_enabled,
        session_configured: v.session_configured,
        requires_lock: v.requires_lock,
        block_screenshots_enabled: v.block_screenshots_enabled,
    }
}

#[uniffi::export]
pub fn uniffi_resolve_dark_mode(mode: i32, system_is_dark: bool) -> bool {
    workflows::resolve_dark_mode(mode, system_is_dark)
}

#[uniffi::export]
pub fn uniffi_default_access_key_expiry_days() -> i32 {
    365
}

#[uniffi::export]
pub fn uniffi_is_web_only_route(route: Route) -> bool {
    matches!(route, Route::Recipients | Route::Rules)
}

#[uniffi::export]
pub fn uniffi_toggle_watched_alias(
    port: Arc<dyn SecureStorePort>,
    alias_id: String,
    watched: bool,
) -> WatchToggleRecord {
    let kv = PortKvAdapter { port };
    workflows::toggle_watched_alias_in_store(&kv, &alias_id, watched).into()
}

#[uniffi::export]
pub fn uniffi_read_vault_lock_state(port: Arc<dyn SecureStorePort>) -> VaultLockStateRecord {
    let kv = PortKvAdapter { port };
    let v = nythe_runtime::workflows::read_vault_lock_state(&kv);
    VaultLockStateRecord {
        biometric_enabled: v.biometric_enabled,
        session_configured: v.session_configured,
        requires_lock: v.requires_lock,
        block_screenshots_enabled: v.block_screenshots_enabled,
    }
}

#[uniffi::export]
pub fn uniffi_read_quick_widget_state(
    port: Arc<dyn SecureStorePort>,
    last_alias_hint: String,
) -> QuickWidgetStateRecord {
    let kv = PortKvAdapter { port };
    workflows::read_quick_widget_state(&kv, &last_alias_hint).into()
}

#[uniffi::export]
pub fn uniffi_read_quick_tile_state(port: Arc<dyn SecureStorePort>) -> QuickTileStateRecord {
    let kv = PortKvAdapter { port };
    workflows::read_quick_tile_state(&kv).into()
}

#[uniffi::export]
pub fn uniffi_read_privacy_stats_widget(
    port: Arc<dyn SecureStorePort>,
) -> PrivacyStatsWidgetRecord {
    let kv = PortKvAdapter { port };
    workflows::read_privacy_stats_widget_state(&kv).into()
}

#[uniffi::export]
pub fn uniffi_read_pinned_aliases_widget(
    port: Arc<dyn SecureStorePort>,
    max_items: u32,
) -> Vec<PinnedWidgetRowRecord> {
    let kv = PortKvAdapter { port };
    workflows::read_pinned_aliases_widget_rows(&kv, max_items as usize)
        .into_iter()
        .map(PinnedWidgetRowRecord::from)
        .collect()
}

#[uniffi::export]
pub fn uniffi_read_reverse_alias_bootstrap(
    port: Arc<dyn SecureStorePort>,
) -> ReverseAliasBootstrapRecord {
    let kv = PortKvAdapter { port };
    workflows::read_reverse_alias_bootstrap(&kv).into()
}

#[uniffi::export]
pub fn uniffi_run_quick_alias_workflow(
    port: Arc<dyn SecureStorePort>,
    description_hint: String,
    source_tag: String,
) -> QuickAliasWorkflowRecord {
    let kv = PortKvAdapter { port };
    workflows::execute_quick_alias_workflow(&kv, &description_hint, &source_tag).into()
}

#[uniffi::export]
pub fn uniffi_run_refresh_stats_widget_workflow(
    port: Arc<dyn SecureStorePort>,
) -> WidgetRefreshRecord {
    let kv = PortKvAdapter { port };
    workflows::execute_refresh_stats_widget_workflow(&kv).into()
}

#[uniffi::export]
pub fn uniffi_run_alias_watch_poll(port: Arc<dyn SecureStorePort>) -> AliasWatchPollRecord {
    let kv = PortKvAdapter { port };
    workflows::execute_alias_watch_poll_workflow(&kv).into()
}

// --- Encrypted Backup Codec & Settings Repository UniFFI entrypoints ---

#[uniffi::export]
pub fn uniffi_encrypt_backup_container(
    payload_json: String,
    password: String,
) -> Result<Vec<u8>, BackupCodecException> {
    backup_codec::encrypt_backup_container(&payload_json, &password).map_err(Into::into)
}

#[uniffi::export]
pub fn uniffi_decrypt_backup_container(
    container: Vec<u8>,
    password: String,
) -> Result<String, BackupCodecException> {
    backup_codec::decrypt_backup_container(&container, &password).map_err(Into::into)
}

#[uniffi::export]
pub fn uniffi_build_settings_backup_json(
    stored_snapshot_json: String,
    include_session: bool,
) -> Result<String, BackupCodecException> {
    backup_codec::build_settings_backup_json(&stored_snapshot_json, include_session)
        .map_err(Into::into)
}

#[uniffi::export]
pub fn uniffi_plan_settings_backup_restore(
    payload_json: String,
    current_snapshot_json: String,
    restore_session: bool,
) -> Result<BackupRestorePlanRecord, BackupCodecException> {
    backup_codec::plan_settings_backup_restore(
        &payload_json,
        &current_snapshot_json,
        restore_session,
    )
    .map(BackupRestorePlanRecord::from)
    .map_err(Into::into)
}

// --- Typed Pure Presentation & Formatter UniFFI entrypoints ---

#[uniffi::export]
pub fn uniffi_rule_catalog() -> RuleCatalogRecord {
    presenters::rule_catalog_view().into()
}

#[uniffi::export]
pub fn uniffi_condition_label(key: String) -> String {
    presenters::lookup_condition_label(&key)
}

#[uniffi::export]
pub fn uniffi_match_label(key: String) -> String {
    presenters::lookup_match_label(&key)
}

#[uniffi::export]
pub fn uniffi_action_label(key: String) -> String {
    presenters::lookup_action_label(&key)
}

#[uniffi::export]
pub fn uniffi_unsubscribe_label(code: i32) -> String {
    presenters::lookup_unsubscribe_label(code)
}

#[uniffi::export]
pub fn uniffi_format_iso_date_short(raw: String) -> String {
    presenters::present_iso_date_short(&raw)
}

#[uniffi::export]
pub fn uniffi_format_alias_type_label(format_key: String) -> String {
    presenters::present_alias_type_label(&format_key)
}

#[uniffi::export]
pub fn uniffi_nato_phonetic_pairs(email: String) -> Vec<PhoneticPairRecord> {
    presenters::present_nato_phonetic(&email)
        .into_iter()
        .map(|p| PhoneticPairRecord {
            symbol: p.symbol,
            word: p.word,
        })
        .collect()
}

#[uniffi::export]
pub fn uniffi_dns_setup_cards(
    domain_name: String,
    dns_config: DnsConfigRecord,
) -> DnsSetupCardListRecord {
    let cfg: entities::DnsConfig = dns_config.into();
    presenters::present_dns_setup_cards(&domain_name, &cfg).into()
}

#[uniffi::export]
pub fn uniffi_inspect_pgp_key(armored_key: String) -> PgpInspectionRecord {
    presenters::present_pgp_inspection(&armored_key).into()
}

#[uniffi::export]
pub fn uniffi_analyze_bounce(
    log_type: String,
    status_text: String,
    message_text: String,
    remote_mta: String,
    raw_bounce: String,
) -> MtaBounceRecord {
    presenters::present_mta_bounce_analysis(
        &log_type,
        &status_text,
        &message_text,
        &remote_mta,
        &raw_bounce,
    )
    .into()
}

#[uniffi::export]
pub fn uniffi_simulate_rule_typed(
    rule: RuleRecord,
    input: RuleSimulationInputRecord,
) -> RuleSimulationRecord {
    let r: entities::Rule = rule.into();
    let i = presenters::RuleSimulationInput {
        sender_email: input.sender_email,
        sender_name: input.sender_name,
        subject: input.subject,
        alias_email: input.alias_email,
        alias_description: input.alias_description,
        is_mailing_list: input.is_mailing_list,
        has_attachments: input.has_attachments,
        alias_is_wildcard: input.alias_is_wildcard,
    };
    presenters::present_rule_simulation(&r, &i).into()
}

#[uniffi::export]
pub fn uniffi_totp_preview(secret_base32: String, unix_secs: i64) -> TotpLivePreviewRecord {
    presenters::present_totp_preview(&secret_base32, unix_secs).into()
}

#[uniffi::export]
pub fn uniffi_qr_matrix(payload: String) -> QrMatrixRecord {
    presenters::present_qr_matrix(&payload).into()
}

#[uniffi::export]
pub fn uniffi_reverse_alias(alias_email: String, target_email: String) -> ComputedAddressRecord {
    presenters::present_reverse_alias(&alias_email, &target_email).into()
}

#[uniffi::export]
pub fn uniffi_wildcard_address(wildcard_alias: String, prefix: String) -> ComputedAddressRecord {
    presenters::present_wildcard_address(&wildcard_alias, &prefix).into()
}

#[uniffi::export]
pub fn uniffi_random_suffix(length: u32) -> String {
    presenters::present_random_suffix(length)
}

#[uniffi::export]
pub fn uniffi_validate_access_key_error(access_key: String) -> Option<String> {
    presenters::present_validate_access_key(&access_key)
}

#[uniffi::export]
pub fn uniffi_format_totp_backup_codes(account_email: String, raw_codes: String) -> String {
    presenters::present_totp_backup_codes_doc(&account_email, &raw_codes)
}

#[uniffi::export]
pub fn uniffi_normalize_api_base_url(raw: String) -> String {
    entities::normalize_api_base_url(&raw)
}

#[uniffi::export]
pub fn uniffi_is_default_api_base_url(raw: String) -> bool {
    entities::is_default_api_base_url(&raw)
}

#[uniffi::export]
pub fn uniffi_alias_format_catalog() -> Vec<LabeledOptionRecord> {
    entities::alias_format_catalog()
        .into_iter()
        .map(Into::into)
        .collect()
}

#[uniffi::export]
pub fn uniffi_alias_filter_chips(is_web_session: bool) -> Vec<LabeledOptionRecord> {
    entities::alias_filter_chips(is_web_session)
        .into_iter()
        .map(Into::into)
        .collect()
}

#[uniffi::export]
pub fn uniffi_validate_wildcard_suffix(raw: String) -> bool {
    entities::validate_wildcard_suffix(&raw)
}

#[uniffi::export]
pub fn uniffi_build_alias_create_json(draft: AliasCreateDraftRecord) -> AliasCreatePayloadRecord {
    let fallback = presenters::present_random_suffix(8);
    match entities::build_alias_create_json(&draft.into(), &fallback) {
        Ok(request_json) => AliasCreatePayloadRecord {
            ok: true,
            request_json,
            error: None,
        },
        Err(msg) => AliasCreatePayloadRecord {
            ok: false,
            request_json: String::new(),
            error: Some(msg),
        },
    }
}

#[uniffi::export]
pub fn uniffi_format_grouped_int(value: i64) -> String {
    presenters::format_grouped_int(value)
}

#[uniffi::export]
pub fn uniffi_activity_ring_segments(
    forwards: i32,
    replies: i32,
    sends: i32,
    blocks: i32,
) -> Vec<ActivityRingSegmentRecord> {
    presenters::compute_activity_ring_segments(forwards, replies, sends, blocks)
        .into_iter()
        .map(Into::into)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secure_store_port::SecureStorePortError;
    use std::collections::HashMap;

    #[derive(Default)]
    struct InMemPort(Mutex<HashMap<String, Vec<u8>>>);

    impl SecureStorePort for InMemPort {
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

    #[test]
    fn app_engine_hydrates_filters_and_runs_workflows_through_secure_store_port() {
        let port = Arc::new(InMemPort::default());
        port.put("bearer_token".into(), b"cookie:tok".to_vec())
            .unwrap();
        port.put("default_domain".into(), b"zeropost.net".to_vec())
            .unwrap();
        port.put(
            "cached_aliases".into(),
            br#"[{"id":"a1","name":"quiet@zeropost.net","enabled":true,"pinned":true,"stats":{"forwards":7,"blocks":2,"replies":0,"sends":0}}]"#
                .to_vec(),
        )
        .unwrap();

        let engine = NytheAppEngine::new();
        engine.attach_secure_store(port.clone());

        let snap = engine.hydrate();
        assert!(snap.shell.authenticated);
        assert!(snap.is_web_session);
        assert_eq!(snap.aliases.len(), 1);
        assert_eq!(snap.overview.active_aliases, 1);

        let updated = engine.update_theme_pref(
            Some(0),
            None,
            Some(true),
            None,
            Some("amber".into()),
            Some("aliases".into()),
            Some("ice_turquoise_red".into()),
            None,
            None,
        );
        assert_eq!(updated.theme.dark_mode_mode, 0);
        assert!(updated.theme.amoled_dark_enabled);
        assert_eq!(updated.theme.alias_note_color_key, "amber");
        assert_eq!(updated.theme.start_tab_key, "aliases");
        assert_eq!(updated.theme.app_icon_key, "ice_turquoise_red");

        let widget = uniffi_read_privacy_stats_widget(port.clone());
        assert_eq!(widget.forwards, 7);
        assert_eq!(widget.active_aliases, 1);

        let pinned = uniffi_read_pinned_aliases_widget(port.clone(), 5);
        assert_eq!(pinned.len(), 1);
        assert!(pinned[0].pinned);

        let boot = uniffi_read_reverse_alias_bootstrap(port);
        assert_eq!(boot.default_alias, "quiet@zeropost.net");
    }

    #[test]
    fn uniffi_presenters_and_backup_exports_round_trip() {
        let cat = uniffi_rule_catalog();
        assert!(!cat.condition_types.is_empty());
        assert_eq!(
            uniffi_format_iso_date_short("2026-11-28T10:20:00Z".into()),
            "28.11.2026 10:20"
        );
        assert_eq!(uniffi_format_grouped_int(42_500), "42,500");
        assert_eq!(uniffi_alias_format_catalog().len(), 5);
        assert_eq!(uniffi_alias_note_color_catalog().len(), 6);
        assert_eq!(uniffi_app_icon_catalog().len(), 5);
        assert_eq!(uniffi_app_icon_catalog()[0].key, "nythe_crimson");
        assert_eq!(uniffi_quick_note_presets().len(), 6);
        assert!(uniffi_validate_wildcard_suffix("abc12345".into()));
        assert_eq!(uniffi_activity_ring_segments(10, 5, 0, 5).len(), 3);

        let payload = uniffi_build_settings_backup_json(
            r#"{"base_url":"https://api.mailx.net","default_domain":"mailx.net","app_icon_v1":"iznik_night"}"#.into(),
            false,
        )
        .unwrap();
        let plan = uniffi_plan_settings_backup_restore(payload, "{}".into(), false).unwrap();
        assert!(!plan.restored_session);
        assert!(plan.entries.iter().any(|e| {
            e.key == "app_icon_v1"
                && matches!(
                    e.value,
                    crate::uniffi_records::BackupPrefValueRecord::Text { ref value }
                        if value == "iznik_night"
                )
        }));
    }
}

#[uniffi::export]
pub fn uniffi_alias_note_color_catalog() -> Vec<AliasNoteColorRecord> {
    entities::alias_note_color_catalog()
        .into_iter()
        .map(Into::into)
        .collect()
}

#[uniffi::export]
pub fn uniffi_app_icon_catalog() -> Vec<AppIconRecord> {
    entities::app_icon_catalog()
        .into_iter()
        .map(Into::into)
        .collect()
}

#[uniffi::export]
pub fn uniffi_quick_note_presets() -> Vec<String> {
    entities::quick_note_presets()
}

#[uniffi::export]
pub fn uniffi_alias_filter_chip_counts(
    is_web_session: bool,
    aliases: Vec<AliasDetailRecord>,
    search_query: String,
) -> Vec<AliasChipCountRecord> {
    let q = search_query.trim().to_ascii_lowercase();
    let matching: Vec<&AliasDetailRecord> = aliases
        .iter()
        .filter(|a| {
            if q.is_empty() {
                true
            } else {
                a.name.to_ascii_lowercase().contains(&q)
                    || a.description.to_ascii_lowercase().contains(&q)
                    || a.recipients.to_ascii_lowercase().contains(&q)
            }
        })
        .collect();

    entities::alias_filter_chips(is_web_session)
        .into_iter()
        .map(|chip| {
            let count = matching
                .iter()
                .filter(|a| match chip.key.as_str() {
                    "deleted" => !a.deleted_at.is_empty(),
                    "pinned_only" => a.deleted_at.is_empty() && a.pinned,
                    "high_spam" => a.deleted_at.is_empty() && a.blocks >= 5,
                    "active" => a.deleted_at.is_empty() && a.enabled,
                    "wildcard_only" => a.deleted_at.is_empty() && a.wildcard,
                    "catch_all" => a.deleted_at.is_empty() && a.origin == 1,
                    "inactive" => a.deleted_at.is_empty() && !a.enabled,
                    _ => a.deleted_at.is_empty(),
                })
                .count() as u32;
            AliasChipCountRecord {
                key: chip.key,
                label: chip.label,
                count,
            }
        })
        .collect()
}

#[uniffi::export]
pub fn uniffi_rule_quick_templates() -> Vec<RuleQuickTemplateRecord> {
    vec![
        RuleQuickTemplateRecord {
            key: "finance_alerts".into(),
            label: "Tag Finance Alerts".into(),
            name: "Tag Finance Alerts".into(),
            forwards: true,
            replies: false,
            sends: false,
            operator_and: true,
            condition_field: "subject".into(),
            condition_match: "contains".into(),
            condition_values: "invoice, statement, payment, security alert".into(),
            action_type: "subject".into(),
            action_value: "[Finance] {{subject}}".into(),
        },
        RuleQuickTemplateRecord {
            key: "strip_wildcard".into(),
            label: "Strip Wildcard Attachments".into(),
            name: "Strip Wildcard Attachments".into(),
            forwards: true,
            replies: false,
            sends: false,
            operator_and: true,
            condition_field: "alias".into(),
            condition_match: "is_wildcard".into(),
            condition_values: String::new(),
            action_type: "remove_attachments".into(),
            action_value: String::new(),
        },
    ]
}

#[uniffi::export]
pub fn uniffi_evaluate_password_length(password: String, min_len: u32) -> PasswordProgressRecord {
    let length = password.chars().count() as u32;
    let target = min_len.max(1);
    let progress = (length as f32 / target as f32).clamp(0.0, 1.0);
    PasswordProgressRecord {
        length,
        min_len: target,
        meets_minimum: length >= target,
        progress,
    }
}
